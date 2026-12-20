# Записи 654001–655000

[По модулям](README.md) · [Предыдущий том](symbols-0654.md) · [Следующий том](symbols-0656.md)

<a id="sym-654001"></a>

## UOptimusGroomGuidesReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 154 · function

```
void UOptimusGroomGuidesReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 154–164

```
156 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
161 Объявляет — FString TemplateFile;
162 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
163 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-654002"></a>

## UOptimusGroomGuidesReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 166 · function

```
UComputeDataProvider * UOptimusGroomGuidesReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 166–171

```
168 Объявляет — UOptimusGroomGuidesReadDataProvider* Provider = NewObject<UOptimusGroomGuidesReadDataProvider>();
169 Записывает в Provider->MeshComponent значение Cast<UMeshComponent>(InBinding)
170 Возвращает Provider
```

<a id="sym-654003"></a>

## UOptimusGroomGuidesReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 173 · function

```
FComputeDataProviderRenderProxy * UOptimusGroomGuidesReadDataProvider::GetRenderProxy()
```

AST · строки 173–176

```
175 Возвращает new FOptimusGroomGuidesReadDataProviderProxy(MeshComponent)
```

<a id="sym-654004"></a>

## FOptimusGroomGuidesReadDataProviderProxy::FOptimusGroomGuidesReadDataProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 178 · function

```
FOptimusGroomGuidesReadDataProviderProxy::FOptimusGroomGuidesReadDataProviderProxy(UMeshComponent * MeshComponent)
```

AST · строки 178–183

```
180 Объявляет — TArray<const UGroomComponent*> GroomComponents;
181 Вызывает UE::Groom::Private::GatherGroomComponents(MeshComponent, GroomComponents)
182 Вызывает UE::Groom::Private::GroomComponentsToInstances(GroomComponents, GroupInstances)
```

<a id="sym-654005"></a>

## FOptimusGroomGuidesReadDataProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 185 · function

```
bool FOptimusGroomGuidesReadDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 185–201

```
187 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
189   Возвращает false
191 Если (InValidationData.NumInvocations != GroupInstances.Num())
193   Возвращает false
195 Если (!UE::Groom::Private::HaveGuidesInstanceResources(GroupInstances) || !UE::Groom::Private::HaveGuidesSkinnedResources(GroupInstances))
197   Возвращает false
200 Возвращает true
```

<a id="sym-654006"></a>

## FOptimusGroomGuidesReadPermutationIds::FOptimusGroomGuidesReadPermutationIds

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 207 · function

```
FOptimusGroomGuidesReadPermutationIds::FOptimusGroomGuidesReadPermutationIds(FComputeKernelPermutationVector const & PermutationVector)
```

AST · строки 207–212

```
209 Объявляет — static FString Name(TEXT("ENABLE_SKINNED_TRANSFORM"));
210 Объявляет — static uint32 Hash = GetTypeHash(Name);
211 Записывает в EnableSkinnedTransform значение PermutationVector.GetPermutationBits(Name, Hash, 1)
```

<a id="sym-654007"></a>

## FOptimusGroomGuidesReadDataProviderProxy::GatherPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 215 · function

```
void FOptimusGroomGuidesReadDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 215–228

```
217 Объявляет — const FOptimusGroomGuidesReadPermutationIds PermutationIds(InOutPermutationData.PermutationVector);
219 Объявляет — int32 InvocationIndex = 0;
220 Перебор — for (const FHairGroupInstance* GroupInstance : GroupInstances)
222   Если (GroupInstance)
224     Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с ((GroupInstance->BindingType == EHairBindingType::Skinning) ? PermutationIds.EnableSkinnedTransform : 0)
226   Операция — ++InvocationIndex
```

<a id="sym-654008"></a>

## FOptimusGroomGuidesReadDataProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 230 · function

```
void FOptimusGroomGuidesReadDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 230–269

```
232 Вызывает InstanceResources.Reset()
233 Вызывает BindingResources.Reset()
235 Объявляет — int32 InvocationIndex = 0;
236 Перебор — for (const FHairGroupInstance* GroupInstance : GroupInstances)
238   Если (GroupInstance)
241     Объявляет — FInstanceResources& Resource = InstanceResources.AddDefaulted_GetRef();
243     Записывает в Resource.PointRestPositions значение RegisterAsSRV(GraphBuilder, GroupInstance->Guides.RestResource->PositionBuffer)
244     Записывает в Resource.CurvePointOffsets значение RegisterAsSRV(GraphBuilder, GroupInstance->Guides.RestResource->CurveBuffer)
245     Записывает в Resource.PointCurveIndices значение RegisterAsSRV(GraphBuilder, GroupInstance->Guides.RestResource->PointToCurveBuffer)
246     Записывает в Resource.CurveMapping значение RegisterAsSRV(GraphBuilder, GroupInstance->Guides.RestResource->CurveMappingBuffer)
247     Записывает в Resource.PointMapping значение RegisterAsSRV(GraphBuilder, GroupInstance->Guides.RestResource->PointMappingBuffer)
250     Объявляет — FBindingResources& Resource = BindingResources.AddDefaulted_GetRef();
251     Если (GroupInstance->BindingType == EHairBindingType::Skinning)
253       Объявляет — FHairStrandsLODRestRootResource* RestLODDatas = GroupInstance->Guides.RestRootResource->LODs[GroupInstance->HairGroupPublicData->MeshLODIndex];
254       Объявляет — FHairStrandsLODDeformedRootResource* DeformedLODDatas = GroupInstance->Guides.DeformedRootResource->LODs[GroupInstance->HairGroupPublicData->MeshLODIndex];
256       Записывает в Resource.CurveTriangleIndices значение RegisterAsSRV(GraphBuilder, RestLODDatas->RootToUniqueTriangleIndexBuffer)
257       Записывает в Resource.TriangleRestPositions значение RegisterAsSRV(GraphBuilder, RestLODDatas->RestUniqueTrianglePositionBuffer)
258       Записывает в Resource.TriangleDeformedPositions значение RegisterAsSRV(GraphBuilder, DeformedLODDatas->GetDeformedUniqueTrianglePositionBuffer(FHairStrandsLODDeformedRootResource::Current))
259       Записывает в Resource.CurveBarycentricCoordinates значение RegisterAsSRV(GraphBuilder, RestLODDatas->RootBarycentricBuffer)
262     Записывает в Resource.ObjectDeformedTransform значение FMatrix44f(GroupInstance->GetCurrentLocalToWorld().ToMatrixWithScale().GetTransposed())
263     Записывает в Resource.ObjectRestTransform значение FMatrix44f(GroupInstance->GetRestLocalToWorld().ToMatrixWithScale().GetTransposed())
267   Операция — ++InvocationIndex
```

<a id="sym-654009"></a>

## FOptimusGroomGuidesReadDataProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.cpp, строка 271 · function

```
void FOptimusGroomGuidesReadDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 271–331

```
273 Вызывает check(InDispatchData.NumInvocations == GroupInstances.Num())
274 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
276 Объявляет — uint32 BasePointIndex = 0;
277 Объявляет — uint32 BaseCurveIndex = 0;
278 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
280   Если (const FHairGroupInstance* GroupInstance = GroupInstances[InvocationIndex])
282     Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
284     Записывает в Parameters.PointCount значение GroupInstance->Guides.RestResource->GetPointCount()
285     Записывает в Parameters.CurveCount значение GroupInstance->Guides.RestResource->GetCurveCount()
288     Записывает в Parameters.BasePointIndex значение BasePointIndex
289     Обновляет BasePointIndex операцией += с Parameters.PointCount
290     Записывает в Parameters.BaseCurveIndex значение BaseCurveIndex
291     Обновляет BaseCurveIndex операцией += с Parameters.CurveCount
293     Записывает в Parameters.ObjectIndex значение InvocationIndex
294     Записывает в Parameters.RestPositionOffset значение FVector3f(GroupInstance->Guides.RestResource->GetPositionOffset())
297     Объявляет — FInstanceResources& Resource = InstanceResources[InvocationIndex];
298     Записывает в Parameters.PointRestPositions значение Resource.PointRestPositions
299     Записывает в Parameters.CurvePointOffsets значение Resource.CurvePointOffsets
300     Записывает в Parameters.PointCurveIndices значение Resource.PointCurveIndices
301     Записывает в Parameters.CurveMapping значение Resource.CurveMapping
302     Записывает в Parameters.PointMapping значение Resource.PointMapping
306     Объявляет — FBindingResources& Resource = BindingResources[InvocationIndex];
307     Если (GroupInstance->BindingType == EHairBindingType::Skinning)
309       Записывает в Parameters.CurveTriangleIndices значение Resource.CurveTriangleIndices
310       Записывает в Parameters.CurveBarycentricCoordinates значение Resource.CurveBarycentricCoordinates
311       Записывает в Parameters.TriangleRestPositions значение Resource.TriangleRestPositions
312       Записывает в Parameters.TriangleDeformedPositions значение Resource.TriangleDeformedPositions
315     Записывает в Parameters.ObjectDeformedTransform значение Resource.ObjectDeformedTransform
316     Записывает в Parameters.ObjectRestTransform значение Resource.ObjectRestTransform
322 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
324   Если (const FHairGroupInstance* GroupInstance = GroupInstances[InvocationIndex])
326     Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
327     Записывает в Parameters.TotalPointCount значение BasePointIndex
328     Записывает в Parameters.TotalCurveCount значение BaseCurveIndex
```

<a id="sym-654010"></a>

## UOptimusGroomGuidesReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 27 · prototype

```
FString UOptimusGroomGuidesReadDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653993)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-654011"></a>

## UOptimusGroomGuidesReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 28 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomGuidesReadDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653994)

<a id="sym-654012"></a>

## UOptimusGroomGuidesReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 29 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomGuidesReadDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653995)

<a id="sym-654013"></a>

## UOptimusGroomGuidesReadDataInterface::GetClassName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 33 · function

```
TCHAR const * UOptimusGroomGuidesReadDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "GroomGuidesRead". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("GroomGuidesRead")
```

<a id="sym-654014"></a>

## UOptimusGroomGuidesReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 34 · prototype

```
void UOptimusGroomGuidesReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653997)

<a id="sym-654015"></a>

## UOptimusGroomGuidesReadDataInterface::GetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 35 · prototype

```
void UOptimusGroomGuidesReadDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-654016"></a>

## UOptimusGroomGuidesReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 36 · prototype

```
TCHAR const * UOptimusGroomGuidesReadDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0654.md#sym-653999)

<a id="sym-654017"></a>

## UOptimusGroomGuidesReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 37 · prototype

```
void UOptimusGroomGuidesReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0654.md#sym-653996)

<a id="sym-654018"></a>

## UOptimusGroomGuidesReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 38 · prototype

```
void UOptimusGroomGuidesReadDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0654.md#sym-654000)

<a id="sym-654019"></a>

## UOptimusGroomGuidesReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 39 · prototype

```
void UOptimusGroomGuidesReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654001)

<a id="sym-654020"></a>

## UOptimusGroomGuidesReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 40 · prototype

```
UComputeDataProvider * UOptimusGroomGuidesReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654002)

<a id="sym-654021"></a>

## UOptimusGroomGuidesReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 60 · prototype

```
FComputeDataProviderRenderProxy * UOptimusGroomGuidesReadDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0655.md#sym-654003)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-654022"></a>

## FOptimusGroomGuidesReadDataProviderProxy::FOptimusGroomGuidesReadDataProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 67 · prototype

```
FOptimusGroomGuidesReadDataProviderProxy::FOptimusGroomGuidesReadDataProviderProxy(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0655.md#sym-654004)

<a id="sym-654023"></a>

## FOptimusGroomGuidesReadDataProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 70 · prototype

```
bool FOptimusGroomGuidesReadDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654005)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-654024"></a>

## FOptimusGroomGuidesReadDataProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 71 · prototype

```
void FOptimusGroomGuidesReadDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654008)

<a id="sym-654025"></a>

## FOptimusGroomGuidesReadDataProviderProxy::GatherPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 72 · prototype

```
void FOptimusGroomGuidesReadDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654007)

<a id="sym-654026"></a>

## FOptimusGroomGuidesReadDataProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesRead.h, строка 73 · prototype

```
void FOptimusGroomGuidesReadDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654009)

<a id="sym-654027"></a>

## UOptimusGroomGuidesWriteDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 19 · function

```
FString UOptimusGroomGuidesWriteDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Write Groom Guides". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TEXT("Write Groom Guides")
```

<a id="sym-654028"></a>

## UOptimusGroomGuidesWriteDataInterface::GetCategory

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 24 · function

```
FName UOptimusGroomGuidesWriteDataInterface::GetCategory() const
```

AST · строки 24–27

```
26 Возвращает CategoryName::OutputDataInterfaces
```

<a id="sym-654029"></a>

## UOptimusGroomGuidesWriteDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 29 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomGuidesWriteDataInterface::GetPinDefinitions() const
```

AST · строки 29–39

```
31 Объявляет — static const FName GuidesPoints(UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Points);
33 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
36 Вызывает Defs.Add({ "PointDeformedPosition", "WritePointDeformedPosition", GuidesPoints, "ReadNumPoints", true, "PointDeformedPosition" })
38 Возвращает Defs
```

<a id="sym-654030"></a>

## UOptimusGroomGuidesWriteDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 41 · function

```
TSubclassOf<UActorComponent> UOptimusGroomGuidesWriteDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает UMeshComponent::StaticClass()
```

<a id="sym-654031"></a>

## UOptimusGroomGuidesWriteDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 46 · function

```
void UOptimusGroomGuidesWriteDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 46–51

```
48 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumPoints")) .AddReturnType(EShaderFundamentalType::Uint)
```

<a id="sym-654032"></a>

## UOptimusGroomGuidesWriteDataInterface::GetSupportedOutputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 53 · function

```
void UOptimusGroomGuidesWriteDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 53–59

```
55 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WritePointDeformedPosition")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 3)
```

<a id="sym-654033"></a>

## SHADER_PARAMETER

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 62 · function

```
FOptimusGroomGuidesWriteParameters, SHADER_PARAMETER(uint32,RegisteredIndex)
```

Границы Ctags · строки 62–74

```
73 Вызывает InOutBuilder.AddNestedStruct<FOptimusGroomGuidesWriteParameters>(UID)
```

<a id="sym-654034"></a>

## UOptimusGroomGuidesWriteDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 78 · function

```
TCHAR const * UOptimusGroomGuidesWriteDataInterface::GetShaderVirtualPath() const
```

AST · строки 78–81

```
80 Возвращает TemplateFilePath
```

<a id="sym-654035"></a>

## UOptimusGroomGuidesWriteDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 83 · function

```
void UOptimusGroomGuidesWriteDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 83–86

```
85 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-654036"></a>

## UOptimusGroomGuidesWriteDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 88 · function

```
void UOptimusGroomGuidesWriteDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 88–98

```
90 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
95 Объявляет — FString TemplateFile;
96 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
97 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-654037"></a>

## UOptimusGroomGuidesWriteDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 100 · function

```
UComputeDataProvider * UOptimusGroomGuidesWriteDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 100–106

```
102 Объявляет — UOptimusGroomGuidesWriteDataProvider* Provider = NewObject<UOptimusGroomGuidesWriteDataProvider>();
103 Записывает в Provider->MeshComponent значение Cast<UMeshComponent>(InBinding)
104 Записывает в Provider->OutputMask значение InOutputMask
105 Возвращает Provider
```

<a id="sym-654038"></a>

## UOptimusGroomGuidesWriteDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 108 · function

```
FComputeDataProviderRenderProxy * UOptimusGroomGuidesWriteDataProvider::GetRenderProxy()
```

AST · строки 108–111

```
110 Возвращает new FOptimusGroomGuidesWriteProviderProxy(MeshComponent, OutputMask)
```

<a id="sym-654039"></a>

## FOptimusGroomGuidesWriteProviderProxy::FOptimusGroomGuidesWriteProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 113 · function

```
FOptimusGroomGuidesWriteProviderProxy::FOptimusGroomGuidesWriteProviderProxy(UMeshComponent * MeshComponent,uint64 InOutputMask)
```

AST · строки 113–117

```
115 Записывает в OutputMask значение InOutputMask
116 Вызывает UE::Groom::Private::GatherGroupInstances(MeshComponent, GroupInstances)
```

<a id="sym-654040"></a>

## FOptimusGroomGuidesWriteProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 119 · function

```
bool FOptimusGroomGuidesWriteProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 119–134

```
121 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
123   Возвращает false
125 Если (InValidationData.NumInvocations != GroupInstances.Num())
127   Возвращает false
129 Если (!UE::Groom::Private::HaveGuidesInstanceResources(GroupInstances))
131   Возвращает false
133 Возвращает true
```

<a id="sym-654041"></a>

## FOptimusGroomGuidesWriteProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 136 · function

```
void FOptimusGroomGuidesWriteProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 136–152

```
138 Вызывает InstanceResources.Reset()
139 Перебор — for (const FHairGroupInstance* GroupInstance : GroupInstances)
141   Если (GroupInstance)
143     Объявляет — FInstanceResources& Resource = InstanceResources.AddDefaulted_GetRef();
145     Записывает в Resource.DeformedPositionOffset значение Register(GraphBuilder, GroupInstance->Guides.DeformedResource->GetPositionOffsetBuffer(FHairStrandsDeformedResource::EFrameType::Current), ERDGImportedBufferFlags::CreateSRV).SRV
146     Записывает в Resource.PointRestPositions значение Register(GraphBuilder, GroupInstance->Guides.RestResource->PositionBuffer, ERDGImportedBufferFlags::CreateSRV).SRV
147     Записывает в Resource.PointDeformedPositions значение Register(GraphBuilder, GroupInstance->Guides.DeformedResource->GetDeformerBuffer(GraphBuilder), ERDGImportedBufferFlags::CreateUAV).UAV
```

<a id="sym-654042"></a>

## FOptimusGroomGuidesWriteProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.cpp, строка 154 · function

```
void FOptimusGroomGuidesWriteProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 154–185

```
156 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
158 Объявляет — uint32 BasePointIndex = 0;
159 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
161   Если (const FHairGroupInstance* GroupInstance = GroupInstances[InvocationIndex])
163     Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
164     Объявляет — FInstanceResources& Resource = InstanceResources[InvocationIndex];
166     Записывает в Parameters.PointCount значение GroupInstance->Guides.RestResource->GetPointCount()
167     Записывает в Parameters.BasePointIndex значение BasePointIndex
168     Обновляет BasePointIndex операцией += с Parameters.PointCount
169     Записывает в Parameters.RegisteredIndex значение GroupInstance->RegisteredIndex
171     Записывает в Parameters.DeformedPositionOffset значение Resource.DeformedPositionOffset
172     Записывает в Parameters.PointRestPositions значение Resource.PointRestPositions
173     Записывает в Parameters.PointDeformedPositions значение Resource.PointDeformedPositions
177 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
179   Если (const FHairGroupInstance* GroupInstance = GroupInstances[InvocationIndex])
181     Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
182     Записывает в Parameters.TotalPointCount значение BasePointIndex
```

<a id="sym-654043"></a>

## UOptimusGroomGuidesWriteDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 25 · prototype

```
FString UOptimusGroomGuidesWriteDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654027)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-654044"></a>

## UOptimusGroomGuidesWriteDataInterface::GetCategory

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 26 · prototype

```
FName UOptimusGroomGuidesWriteDataInterface::GetCategory() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654028)

<a id="sym-654045"></a>

## UOptimusGroomGuidesWriteDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 27 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomGuidesWriteDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654029)

<a id="sym-654046"></a>

## UOptimusGroomGuidesWriteDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 28 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomGuidesWriteDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654030)

<a id="sym-654047"></a>

## UOptimusGroomGuidesWriteDataInterface::GetClassName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 32 · function

```
TCHAR const * UOptimusGroomGuidesWriteDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "GroomGuidesWrite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("GroomGuidesWrite")
```

<a id="sym-654048"></a>

## UOptimusGroomGuidesWriteDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 33 · prototype

```
void UOptimusGroomGuidesWriteDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654031)

<a id="sym-654049"></a>

## UOptimusGroomGuidesWriteDataInterface::GetSupportedOutputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 34 · prototype

```
void UOptimusGroomGuidesWriteDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654032)

<a id="sym-654050"></a>

## UOptimusGroomGuidesWriteDataInterface::GetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 35 · prototype

```
void UOptimusGroomGuidesWriteDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-654051"></a>

## UOptimusGroomGuidesWriteDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 36 · prototype

```
TCHAR const * UOptimusGroomGuidesWriteDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654034)

<a id="sym-654052"></a>

## UOptimusGroomGuidesWriteDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 37 · prototype

```
void UOptimusGroomGuidesWriteDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654035)

<a id="sym-654053"></a>

## UOptimusGroomGuidesWriteDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 38 · prototype

```
void UOptimusGroomGuidesWriteDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654036)

<a id="sym-654054"></a>

## UOptimusGroomGuidesWriteDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 39 · prototype

```
UComputeDataProvider * UOptimusGroomGuidesWriteDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654037)

<a id="sym-654055"></a>

## UOptimusGroomGuidesWriteDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 61 · prototype

```
FComputeDataProviderRenderProxy * UOptimusGroomGuidesWriteDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0655.md#sym-654038)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-654056"></a>

## FOptimusGroomGuidesWriteProviderProxy::FOptimusGroomGuidesWriteProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 68 · prototype

```
FOptimusGroomGuidesWriteProviderProxy::FOptimusGroomGuidesWriteProviderProxy(UMeshComponent * MeshComponent,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0655.md#sym-654039)

<a id="sym-654057"></a>

## FOptimusGroomGuidesWriteProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 71 · prototype

```
bool FOptimusGroomGuidesWriteProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654040)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-654058"></a>

## FOptimusGroomGuidesWriteProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 72 · prototype

```
void FOptimusGroomGuidesWriteProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654041)

<a id="sym-654059"></a>

## FOptimusGroomGuidesWriteProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomGuidesWrite.h, строка 73 · prototype

```
void FOptimusGroomGuidesWriteProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654042)

<a id="sym-654060"></a>

## UE::Groom::Private::HasDeformationEnabledOrHasMeshDeformer

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 18 · function

```
bool UE::Groom::Private::HasDeformationEnabledOrHasMeshDeformer(const UGroomComponent * GroomComponent,const int32 GroupIndex)
```

Возвращает результат GroomComponent->IsDeformationEnable с аргументами GroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает GroomComponent->IsDeformationEnable(GroupIndex)
```

<a id="sym-654061"></a>

## UE::Groom::Private::GetGroupSkelMesh

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 23 · function

```
USkeletalMeshComponent * UE::Groom::Private::GetGroupSkelMesh(const UGroomComponent * GroomComponent,const int32 GroupIndex,int32 & MeshLOD)
```

Границы Ctags · строки 23–47

```
25 Если (GroomComponent)
27   Объявляет — TArray<UActorComponent*> ActorComponents;
28   Если (AActor* RootActor = GroomComponent->GetAttachmentRootActor())
30     Вызывает RootActor->GetComponents(USkeletalMeshComponent::StaticClass(), ActorComponents)
32   Перебор — for (UActorComponent* ActorComponent : ActorComponents)
34     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(ActorComponent))
36       Если (GroomComponent->GroomAsset && (SkeletalMeshComponent->GetSkeletalMeshAsset() == GroomComponent->GroomAsset->GetDataflowSettings().GetSkeletalMesh(GroupIndex)))
39         Записывает в MeshLOD значение GroomComponent->GroomAsset->GetDataflowSettings().GetMeshLOD(GroupIndex)
40         Возвращает SkeletalMeshComponent
45 Записывает в MeshLOD значение INDEX_NONE
46 Возвращает nullptr
```

<a id="sym-654062"></a>

## UE::Groom::Private::GroomComponentsToInstances

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 49 · function

```
void UE::Groom::Private::GroomComponentsToInstances(const TArray<const UGroomComponent * > & GroomComponents,TArray<TRefCountPtr<const FHairGroupInstance>> & GroupInstances)
```

AST · строки 49–67

```
51 Вызывает GroupInstances.Reset()
52 Перебор — for (const UGroomComponent* GroomComponent : GroomComponents)
54   Если (GroomComponent)
56     Объявляет — const uint32 NumGroups = GroomComponent->GetGroupCount();
57     Цикл — for (uint32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
59       Если (HasDeformationEnabledOrHasMeshDeformer(GroomComponent, GroupIndex) && GroomComponent->GetGroupInstance(GroupIndex))
61         Объявляет — const TRefCountPtr<const FHairGroupInstance> GroupInstance(GroomComponent->GetGroupInstance(GroupIndex));
62         Вызывает GroupInstances.Add(GroupInstance)
```

<a id="sym-654063"></a>

## UE::Groom::Private::GroomComponentsToSkelmeshes

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 68 · function

```
void UE::Groom::Private::GroomComponentsToSkelmeshes(const TArray<const UGroomComponent * > & GroomComponents,TArray<const FSkeletalMeshObject * > & SkeletalMeshes,TArray<FMatrix44f> & SkeletalTransforms,TArray<TArray<FMatrix44f>> & BonesRefToLocals,TArray<TArray<FMatrix44f>> & BindTransforms,TArray<TRefCountPtr<const FHairGroupInstance>> & GroupInstances)
```

AST · строки 68–135

```
71 Вызывает SkeletalMeshes.Reset()
72 Вызывает SkeletalTransforms.Reset()
73 Вызывает BonesRefToLocals.Reset()
74 Вызывает BindTransforms.Reset()
75 Вызывает GroupInstances.Reset()
77 Объявляет — TArray<FTransform> BonesTransforms;
78 Объявляет — TArray<FMatrix44f> RefToLocals;
79 Объявляет — TArray<FMatrix44f> RefBases;
80 Объявляет — int32 MeshLOD = INDEX_NONE;
82 Перебор — for (const UGroomComponent* GroomComponent : GroomComponents)
84   Если (GroomComponent)
86     Объявляет — const uint32 NumGroups = GroomComponent->GetGroupCount();
87     Цикл — for (uint32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
89       Если (GroomComponent->IsDeformationEnable(GroupIndex) && GroomComponent->GetGroupInstance(GroupIndex))
91         Если (USkeletalMeshComponent* SkelMesh = GetGroupSkelMesh(GroomComponent, GroupIndex, MeshLOD))
93           Если (USkinnedAsset* SkinnedAsset = SkelMesh->GetSkinnedAsset())
95             Объявляет — const FSkeletalMeshRenderData* const RenderData = SkinnedAsset->GetResourceForRendering();
96             Если (RenderData && RenderData->LODRenderData.IsValidIndex(MeshLOD))
99               Объявляет — TArray<FBoneIndexType> GuidesBones = RenderData->LODRenderData[MeshLOD].ActiveBoneIndices;
102               Объявляет — const TArray<FMatrix44f>* RefBasesInvMatrix = &SkelMesh->GetSkinnedAsset()->GetRefBasesInvMatrix();
105               Вызывает BonesTransforms.Init(FTransform::Identity, RefBasesInvMatrix->Num())
107               Вызывает SkelMesh->GetSkinnedAsset()->FillComponentSpaceTransforms( SkelMesh->GetBoneSpaceTransforms(), GuidesBones, BonesTransforms)
111               Вызывает RefToLocals.Init(FMatrix44f::Identity, RefBasesInvMatrix->Num())
112               Вызывает RefBases.Init(FMatrix44f::Identity, RefBasesInvMatrix->Num())
114               Цикл — for (int32 BoneIndex = 0; BoneIndex < RefToLocals.Num(); ++BoneIndex)
116                 Записывает в RefToLocals[BoneIndex] значение (*RefBasesInvMatrix)[BoneIndex] * (FMatrix44f)BonesTransforms[BoneIndex].ToMatrixWithScale()
117                 Записывает в RefBases[BoneIndex] значение (*RefBasesInvMatrix)[BoneIndex].Inverse()
120               Объявляет — const FTransform& BonesTransform = SkelMesh->GetComponentTransform();
121               Объявляет — const FTransform& GroupTransform = GroomComponent->GetGroupInstance(GroupIndex)->GetCurrentLocalToWorld();
123               Вызывает SkeletalTransforms.Add(FMatrix44f(BonesTransform.ToMatrixWithScale() * GroupTransform.ToInverseMatrixWithScale()))
124               Вызывает BonesRefToLocals.Add(RefToLocals)
125               Вызывает BindTransforms.Add(RefBases)
126               Вызывает SkeletalMeshes.Add(SkelMesh->MeshObject)
127               Вызывает GroupInstances.Add(TRefCountPtr<const FHairGroupInstance>(GroomComponent->GetGroupInstance(GroupIndex)))
```

<a id="sym-654064"></a>

## UE::Groom::Private::GatherGroomComponents

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 137 · function

```
void UE::Groom::Private::GatherGroomComponents(const UActorComponent * ActorComponent,TArray<const UGroomComponent * > & GroomComponents)
```

AST · строки 137–151

```
139 Вызывает GroomComponents.Reset()
140 Если (const UGroomComponent* GroomComponent = Cast<UGroomComponent>(ActorComponent))
142   Вызывает GroomComponents.Add(GroomComponent)
144 Иначе
144   Если (const UGroomSolverComponent* GroomSolver = Cast<UGroomSolverComponent>(ActorComponent))
146     Перебор — for (const TObjectPtr<UGroomComponent>& SolverGroom : GroomSolver->GetGroomComponents())
148       Вызывает GroomComponents.Add(SolverGroom)
```

<a id="sym-654065"></a>

## UE::Groom::Private::GatherGroupInstances

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 153 · function

```
void UE::Groom::Private::GatherGroupInstances(const UActorComponent * ActorComponent,TArray<TRefCountPtr<const FHairGroupInstance>> & GroupInstances)
```

AST · строки 153–159

```
155 Объявляет — TArray<const UGroomComponent*> GroomComponents;
156 Вызывает GatherGroomComponents(ActorComponent, GroomComponents)
158 Вызывает GroomComponentsToInstances(GroomComponents, GroupInstances)
```

<a id="sym-654066"></a>

## UE::Groom::Private::GatherGroupSkelmeshes

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 161 · function

```
void UE::Groom::Private::GatherGroupSkelmeshes(const UActorComponent * ActorComponent,TArray<const FSkeletalMeshObject * > & SkeletalMeshes,TArray<FMatrix44f> & SkeletalTransforms,TArray<TArray<FMatrix44f>> & BonesRefToLocals,TArray<TArray<FMatrix44f>> & BindTransforms,TArray<TRefCountPtr<const FHairGroupInstance>> & GroupInstances)
```

AST · строки 161–168

```
164 Объявляет — TArray<const UGroomComponent*> GroomComponents;
165 Вызывает GatherGroomComponents(ActorComponent, GroomComponents)
167 Вызывает GroomComponentsToSkelmeshes(GroomComponents, SkeletalMeshes, SkeletalTransforms, BonesRefToLocals, BindTransforms, GroupInstances)
```

<a id="sym-654067"></a>

## UE::Groom::Private::HaveValidInstanceResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 171 · function

```
bool UE::Groom::Private::HaveValidInstanceResources(const DataType & InstanceData)
```

AST · строки 171–182

```
173 Если (InstanceData.RestResource && InstanceData.DeformedResource)
175   Если (InstanceData.RestResource->IsInitialized() && InstanceData.RestResource->bIsInitialized && InstanceData.DeformedResource->IsInitialized() && InstanceData.DeformedResource->bIsInitialized)
178     Возвращает true
181 Возвращает false
```

<a id="sym-654068"></a>

## UE::Groom::Private::HaveGuidesInstanceResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 184 · function

```
bool UE::Groom::Private::HaveGuidesInstanceResources(const TArray<TRefCountPtr<const FHairGroupInstance>> & GroupInstances)
```

AST · строки 184–194

```
186 Перебор — for(TRefCountPtr<const FHairGroupInstance> GroupInstance : GroupInstances)
188   Если (!GroupInstance || (GroupInstance && !HaveValidInstanceResources(GroupInstance->Guides)))
190     Возвращает false
193 Возвращает true
```

<a id="sym-654069"></a>

## UE::Groom::Private::HaveStrandsInstanceResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 196 · function

```
bool UE::Groom::Private::HaveStrandsInstanceResources(const TArray<TRefCountPtr<const FHairGroupInstance>> & GroupInstances)
```

AST · строки 196–206

```
198 Перебор — for(TRefCountPtr<const FHairGroupInstance> GroupInstance : GroupInstances)
200   Если (!GroupInstance || (GroupInstance && !HaveValidInstanceResources(GroupInstance->Strands)))
202     Возвращает false
205 Возвращает true
```

<a id="sym-654070"></a>

## UE::Groom::Private::HaveValidSkinnedResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 209 · function

```
bool UE::Groom::Private::HaveValidSkinnedResources(const DataType & SkinnedData,const int32 LODIndex)
```

AST · строки 209–223

```
211 Если (SkinnedData.HasValidRootData() && (SkinnedData.RestRootResource->GetRootCount() > 0) && (SkinnedData.RestRootResource->LODs.Num() == SkinnedData.DeformedRootResource->LODs.Num()))
214   Если (SkinnedData.RestRootResource->LODs.IsValidIndex(LODIndex))
216     Объявляет — FHairStrandsLODRestRootResource* RestLODDatas = SkinnedData.RestRootResource->LODs[LODIndex];
217     Объявляет — FHairStrandsLODDeformedRootResource* DeformedLODDatas = SkinnedData.DeformedRootResource->LODs[LODIndex];
219     Возвращает (RestLODDatas && RestLODDatas->IsValid() && DeformedLODDatas && DeformedLODDatas->IsValid())
222 Возвращает false
```

<a id="sym-654071"></a>

## UE::Groom::Private::HaveGuidesSkinnedResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 225 · function

```
bool UE::Groom::Private::HaveGuidesSkinnedResources(const TArray<TRefCountPtr<const FHairGroupInstance>> & GroupInstances)
```

AST · строки 225–245

```
227 Перебор — for(TRefCountPtr<const FHairGroupInstance> GroupInstance : GroupInstances)
229   Если (GroupInstance && GroupInstance->HairGroupPublicData)
231     Если (GroupInstance->BindingType == EHairBindingType::Skinning)
233       Если (!HaveValidSkinnedResources(GroupInstance->Guides, GroupInstance->HairGroupPublicData->MeshLODIndex ))
235         Возвращает false
239   Иначе
241     Возвращает false
244 Возвращает true
```

<a id="sym-654072"></a>

## UE::Groom::Private::HaveStrandsSkinnedResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 247 · function

```
bool UE::Groom::Private::HaveStrandsSkinnedResources(const TArray<TRefCountPtr<const FHairGroupInstance>> & GroupInstances)
```

AST · строки 247–267

```
249 Перебор — for(TRefCountPtr<const FHairGroupInstance> GroupInstance : GroupInstances)
251   Если (GroupInstance && GroupInstance->HairGroupPublicData)
253     Если (GroupInstance->BindingType == EHairBindingType::Skinning)
255       Если (!HaveValidSkinnedResources(GroupInstance->Strands, GroupInstance->HairGroupPublicData->MeshLODIndex ))
257         Возвращает false
261   Иначе
263     Возвращает false
266 Возвращает true
```

<a id="sym-654073"></a>

## UE::Groom::Private::GetGroomGroupElementOffsets

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 269 · function

```
void UE::Groom::Private::GetGroomGroupElementOffsets(const UGroomComponent * GroomComponent,const FName DomainName,TArray<int32> & GroupOffsets,const bool bSourceElements=false)
```

AST · строки 269–337

```
271 Если (GroomComponent)
273   Объявляет — const uint32 NumGroups = GroomComponent->GetGroupCount();
274   Объявляет — int32 MeshLOD = INDEX_NONE;
276   Вызывает GroupOffsets.Init(0, NumGroups+1)
277   Объявляет — int32 NumElements = 0;
278   Цикл — for (uint32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
280     Записывает в GroupOffsets[GroupIndex] значение NumElements
282     Если (DomainName == UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Objects || DomainName == UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Objects)
285       Операция — NumElements++
287     Если (const USkeletalMeshComponent* SkelMesh = GetGroupSkelMesh(GroomComponent,GroupIndex, MeshLOD))
289       Если (SkelMesh->MeshObject)
291         Если (DomainName == UOptimusGroomAssetComponentSource::FMeshesExecutionDomains::Bones)
293           Обновляет NumElements операцией += с SkelMesh->MeshObject->GetReferenceToLocalMatrices().Num()
295         Иначе
295           Если (DomainName == UOptimusGroomAssetComponentSource::FMeshesExecutionDomains::Vertices)
297             Обновляет NumElements операцией += с 0
301     Если (const TObjectPtr<UGroomAsset> GroomAsset = GroomComponent->GroomAsset)
303       Если (GroomAsset->GetHairGroupsPlatformData().IsValidIndex(GroupIndex))
305         Объявляет — const FHairGroupPlatformData& GroupData = GroomAsset->GetHairGroupsPlatformData()[GroupIndex];
306         Если (DomainName == UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Curves)
308           Обновляет NumElements операцией += с bSourceElements ? GroupData.Strands.BulkData.GetNumSourceCurves() : GroupData.Strands.BulkData.GetNumCurves()
310         Иначе
310           Если (DomainName == UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Edges)
312             Обновляет NumElements операцией += с bSourceElements ? GroupData.Strands.BulkData.GetNumSourcePoints() - GroupData.Strands.BulkData.GetNumSourceCurves() : GroupData.Strands.BulkData.GetNumPoints() - GroupData.Strands.BulkData.GetNumCurves()
315           Иначе
315             Если (DomainName == UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Points)
317               Обновляет NumElements операцией += с bSourceElements ? GroupData.Strands.BulkData.GetNumSourcePoints() : GroupData.Strands.BulkData.GetNumPoints()
319             Иначе
319               Если (DomainName == UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Curves)
321                 Обновляет NumElements операцией += с bSourceElements ? GroupData.Guides.BulkData.GetNumSourceCurves() : GroupData.Guides.BulkData.GetNumCurves()
323               Иначе
323                 Если (DomainName == UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Edges)
325                   Обновляет NumElements операцией += с bSourceElements ? GroupData.Guides.BulkData.GetNumSourcePoints() - GroupData.Guides.BulkData.GetNumSourceCurves() : GroupData.Guides.BulkData.GetNumPoints() - GroupData.Guides.BulkData.GetNumCurves()
328                 Иначе
328                   Если (DomainName == UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Points)
330                     Обновляет NumElements операцией += с bSourceElements ? GroupData.Guides.BulkData.GetNumSourcePoints() : GroupData.Guides.BulkData.GetNumPoints()
335   Записывает в GroupOffsets[NumGroups] значение NumElements
```

<a id="sym-654074"></a>

## UE::Groom::Private::GetGroomInvocationElementCounts

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 339 · function

```
int32 UE::Groom::Private::GetGroomInvocationElementCounts(const TArray<const UGroomComponent * > & GroomComponents,const FName DomainName,TArray<int32> & InvocationCounts,const bool bSourceElements=false)
```

AST · строки 339–362

```
341 Объявляет — TArray<int32> GroupOffsets;
342 Объявляет — int32 TotalCount = 0;
343 Вызывает InvocationCounts.Reset()
344 Перебор — for(const UGroomComponent* GroomComponent : GroomComponents)
346   Если (GroomComponent)
348     Вызывает GetGroomGroupElementOffsets(GroomComponent, DomainName, GroupOffsets, bSourceElements)
350     Объявляет — const uint32 NumGroups = GroomComponent->GetGroupCount();
351     Цикл — for (uint32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
353       Если (HasDeformationEnabledOrHasMeshDeformer(GroomComponent, GroupIndex) && GroomComponent->GetGroupInstance(GroupIndex))
355         Вызывает InvocationCounts.Add(GroupOffsets[GroupIndex+1]-GroupOffsets[GroupIndex])
356         Обновляет TotalCount операцией += с InvocationCounts.Last()
361 Возвращает TotalCount
```

<a id="sym-654075"></a>

## UE::Groom::Private::FillCollisionOverlappingComponents

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 364 · function

```
int32 UE::Groom::Private::FillCollisionOverlappingComponents(const TSet<TObjectPtr<UGroomComponent>> & GroomComponents,const TMap<TObjectPtr<UMeshComponent>,int32> & CollisionComponents,TArray<TPair<TObjectPtr<UMeshComponent>,int32>> & OverlappingComponents)
```

AST · строки 364–393

```
367 Вызывает OverlappingComponents.Reset()
368 Перебор — for(const TPair<TObjectPtr<UMeshComponent>, int32>& CollisionComponent : CollisionComponents)
370   Если (CollisionComponent.Key)
372     Объявляет — const FBoxSphereBounds CollisionBounds = CollisionComponent.Key->GetLocalBounds().TransformBy(CollisionComponent.Key->GetComponentTransform());
373     Перебор — for(const UGroomComponent* GroomComponent : GroomComponents)
375       Если (GroomComponent)
377         Объявляет — const uint32 NumGroups = GroomComponent->GetGroupCount();
378         Цикл — for (uint32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
380           Если (TRefCountPtr<const FHairGroupInstance> GroupInstance = TRefCountPtr<const FHairGroupInstance>(GroomComponent->GetGroupInstance(GroupIndex)))
382             Если (FBoxSphereBounds::BoxesIntersect(GroupInstance->GetBounds(), CollisionBounds))
384               Вызывает OverlappingComponents.Add(CollisionComponent)
392 Возвращает OverlappingComponents.Num()
```

<a id="sym-654076"></a>

## UE::Groom::Private::GetCollisionNumInvocations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 395 · function

```
int32 UE::Groom::Private::GetCollisionNumInvocations(const TArray<TPair<TObjectPtr<UMeshComponent>,int32>> & CollisionComponents)
```

AST · строки 395–434

```
397 Объявляет — int32 NumInvocations = 0;
399 Перебор — for(const TPair<TObjectPtr<UMeshComponent>, int32>& CollisionComponent : CollisionComponents)
401   Если (CollisionComponent.Key)
403     Если (const USkinnedMeshComponent* SkinnedMeshComponent = Cast<const USkinnedMeshComponent>(CollisionComponent.Key))
405       Если (SkinnedMeshComponent->MeshObject)
407         Объявляет — const FSkeletalMeshRenderData& MeshRenderData = SkinnedMeshComponent->MeshObject->GetSkeletalMeshRenderData();
409         Объявляет — const int32 ValidLod = SkinnedMeshComponent->GetPredictedLODLevel();
410         Если (MeshRenderData.LODRenderData.IsValidIndex(ValidLod))
412           Обновляет NumInvocations операцией += с MeshRenderData.LODRenderData[ValidLod].RenderSections.Num()
417     Иначе
417       Если (const UStaticMeshComponent* StaticMeshComponent = Cast<const UStaticMeshComponent>(CollisionComponent.Key))
419         Если (StaticMeshComponent->GetStaticMesh())
421           Если (const FStaticMeshRenderData* MeshRenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData())
423             Объявляет — const int32 ValidLod = MeshRenderData->GetCurrentFirstLODIdx(0);
424             Если (MeshRenderData->LODResources.IsValidIndex(ValidLod))
426               Обновляет NumInvocations операцией += с MeshRenderData->LODResources[ValidLod].Sections.Num()
433 Возвращает NumInvocations
```

<a id="sym-654077"></a>

## UE::Groom::Private::GetCollisionInvocationElementCounts

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 436 · function

```
int32 UE::Groom::Private::GetCollisionInvocationElementCounts(const TArray<TPair<TObjectPtr<UMeshComponent>,int32>> & CollisionComponents,const FName DomainName,TArray<int32> & InvocationCounts)
```

AST · строки 436–505

```
438 Вызывает InvocationCounts.Reset()
439 Объявляет — int32 TotalCount = 0;
440 Перебор — for(const TPair<TObjectPtr<UMeshComponent>, int32>& CollisionComponent : CollisionComponents)
442   Если (CollisionComponent.Key)
444     Если (const USkinnedMeshComponent* SkinnedMeshComponent = Cast<const USkinnedMeshComponent>(CollisionComponent.Key))
446       Если (SkinnedMeshComponent->MeshObject)
448         Объявляет — const FSkeletalMeshRenderData& MeshRenderData = SkinnedMeshComponent->MeshObject->GetSkeletalMeshRenderData();
450         Объявляет — const int32 ValidLod = SkinnedMeshComponent->GetPredictedLODLevel();
451         Если (MeshRenderData.LODRenderData.IsValidIndex(ValidLod))
453           Объявляет — const FSkeletalMeshLODRenderData& LodRenderData = MeshRenderData.LODRenderData[ValidLod];
455           Объявляет — const int32 NumSections = LodRenderData.RenderSections.Num();
456           Цикл — for(int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
458             Если (DomainName == UOptimusGroomCollisionComponentSource::FCollisionExecutionDomains::Vertices)
460               Вызывает InvocationCounts.Add(LodRenderData.RenderSections[SectionIndex].NumVertices)
461               Обновляет TotalCount операцией += с InvocationCounts.Last()
463             Иначе
463               Если (DomainName == UOptimusGroomCollisionComponentSource::FCollisionExecutionDomains::Triangles)
465                 Вызывает InvocationCounts.Add(LodRenderData.RenderSections[SectionIndex].NumTriangles)
466                 Обновляет TotalCount операцией += с InvocationCounts.Last()
473     Иначе
473       Если (const UStaticMeshComponent* StaticMeshComponent = Cast<const UStaticMeshComponent>(CollisionComponent.Key))
475         Если (StaticMeshComponent->GetStaticMesh())
477           Если (const FStaticMeshRenderData* MeshRenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData())
479             Объявляет — const int32 ValidLod = MeshRenderData->GetCurrentFirstLODIdx(0);
480             Если (MeshRenderData->LODResources.IsValidIndex(ValidLod))
482               Объявляет — const FStaticMeshLODResources& LodRenderData = MeshRenderData->LODResources[ValidLod];
484               Объявляет — const int32 NumSections = LodRenderData.Sections.Num();
485               Цикл — for(int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
487                 Если (DomainName == UOptimusGroomCollisionComponentSource::FCollisionExecutionDomains::Vertices)
489                   Вызывает InvocationCounts.Add(LodRenderData.Sections[SectionIndex].MaxVertexIndex - LodRenderData.Sections[SectionIndex].MinVertexIndex)
490                   Обновляет TotalCount операцией += с InvocationCounts.Last()
492                 Иначе
492                   Если (DomainName == UOptimusGroomCollisionComponentSource::FCollisionExecutionDomains::Triangles)
494                     Вызывает InvocationCounts.Add(LodRenderData.Sections[SectionIndex].NumTriangles)
495                     Обновляет TotalCount операцией += с InvocationCounts.Last()
504 Возвращает TotalCount
```

<a id="sym-654078"></a>

## UE::Groom::Private::GetGroomInvocationElementGroups

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomInterfaceUtils.h, строка 514 · function

```
void UE::Groom::Private::GetGroomInvocationElementGroups(const TArray<const UGroomComponent * > & GroomComponents,const FName DomainName,TArray<TPair<UGroomAsset *,FGroupElements>> & InvocationGroups,const bool bSourceElements=false)
```

AST · строки 514–537

```
516 Вызывает InvocationGroups.Reset()
517 Перебор — for(const UGroomComponent* GroomComponent : GroomComponents)
519   Если (GroomComponent)
521     Объявляет — FGroupElements GroupData;
522     Вызывает GetGroomGroupElementOffsets(GroomComponent, DomainName, GroupData.GroupOffsets, bSourceElements)
524     Объявляет — const uint32 NumGroups = GroomComponent->GetGroupCount();
525     Цикл — for (uint32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
527       Если (HasDeformationEnabledOrHasMeshDeformer(GroomComponent, GroupIndex) && GroomComponent->GetGroupInstance(GroupIndex))
529         Вызывает GroupData.GroupIndices.Add(GroupIndex)
530         Вызывает GroupData.GroupInstances.Add(GroomComponent->GetGroupInstance(GroupIndex))
533     Вызывает InvocationGroups.Add(MakeTuple(GroomComponent->GroomAsset, GroupData))
```

<a id="sym-654079"></a>

## UOptimusGroomMeshesReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 18 · function

```
FString UOptimusGroomMeshesReadDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Groom Meshes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает TEXT("Groom Meshes")
```

<a id="sym-654080"></a>

## UOptimusGroomMeshesReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 23 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomMeshesReadDataInterface::GetPinDefinitions() const
```

AST · строки 23–35

```
25 Объявляет — static const FName MeshesBones(UOptimusGroomAssetComponentSource::FMeshesExecutionDomains::Bones);
27 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
30 Вызывает Defs.Add({ "NumMeshesBones", "ReadNumBones", false, "NumMeshesBones" })
31 Вызывает Defs.Add({ "BoneTransformMatrix", "ReadBoneTransformMatrix", MeshesBones, "ReadNumBones", true, "BoneTransformMatrix" })
32 Вызывает Defs.Add({ "BindTransformMatrix", "ReadBindTransformMatrix", MeshesBones, "ReadNumBones", true, "BindTransformMatrix" })
34 Возвращает Defs
```

<a id="sym-654081"></a>

## UOptimusGroomMeshesReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 37 · function

```
TSubclassOf<UActorComponent> UOptimusGroomMeshesReadDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает UMeshComponent::StaticClass()
```

<a id="sym-654082"></a>

## UOptimusGroomMeshesReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 42 · function

```
void UOptimusGroomMeshesReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 42–43

```
43 Пустое тело функции.
```

<a id="sym-654083"></a>

## UOptimusGroomMeshesReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 45 · function

```
void UOptimusGroomMeshesReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 45–60

```
47 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumBones")) .AddReturnType(EShaderFundamentalType::Uint)
51 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadBoneTransformMatrix")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint)
56 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadBindTransformMatrix")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-654084"></a>

## SHADER_PARAMETER

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 63 · function

```
FOptimusGroomMeshesReadParameters, SHADER_PARAMETER(uint32,NumBones)
```

Границы Ctags · строки 63–70

```
69 Вызывает InOutBuilder.AddNestedStruct<FOptimusGroomMeshesReadParameters>(UID)
```

<a id="sym-654085"></a>

## UOptimusGroomMeshesReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 74 · function

```
TCHAR const * UOptimusGroomMeshesReadDataInterface::GetShaderVirtualPath() const
```

AST · строки 74–77

```
76 Возвращает TemplateFilePath
```

<a id="sym-654086"></a>

## UOptimusGroomMeshesReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 79 · function

```
void UOptimusGroomMeshesReadDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 79–82

```
81 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-654087"></a>

## UOptimusGroomMeshesReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 84 · function

```
void UOptimusGroomMeshesReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 84–94

```
86 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
91 Объявляет — FString TemplateFile;
92 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
93 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-654088"></a>

## UOptimusGroomMeshesReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 96 · function

```
UComputeDataProvider * UOptimusGroomMeshesReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 96–101

```
98 Объявляет — UOptimusGroomMeshesReadDataProvider* Provider = NewObject<UOptimusGroomMeshesReadDataProvider>();
99 Записывает в Provider->MeshComponent значение Cast<UMeshComponent>(InBinding)
100 Возвращает Provider
```

<a id="sym-654089"></a>

## UOptimusGroomMeshesReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 103 · function

```
FComputeDataProviderRenderProxy * UOptimusGroomMeshesReadDataProvider::GetRenderProxy()
```

AST · строки 103–106

```
105 Возвращает new FOptimusGroomMeshesReadDataProviderProxy(MeshComponent)
```

<a id="sym-654090"></a>

## FOptimusGroomMeshesReadDataProviderProxy::FOptimusGroomMeshesReadDataProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 108 · function

```
FOptimusGroomMeshesReadDataProviderProxy::FOptimusGroomMeshesReadDataProviderProxy(UMeshComponent * MeshComponent)
```

Передаёт управление UE::Groom::Private::GatherGroupSkelmeshes с аргументами MeshComponent, SkeletalMeshObjects, SkeletalMeshTransforms, BonesRefToLocals, BindTransforms, GroupInstances. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает UE::Groom::Private::GatherGroupSkelmeshes(MeshComponent, SkeletalMeshObjects, SkeletalMeshTransforms, BonesRefToLocals, BindTransforms, GroupInstances)
```

<a id="sym-654091"></a>

## FOptimusGroomMeshesReadDataProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 113 · function

```
bool FOptimusGroomMeshesReadDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 113–125

```
115 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
117   Возвращает false
119 Если (InValidationData.NumInvocations != SkeletalMeshObjects.Num())
121   Возвращает false
124 Возвращает true
```

<a id="sym-654092"></a>

## CreateInternalBuffers

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 127 · function

```
void CreateInternalBuffers(const FSkeletalMeshObject * SkeletalMeshObject,const FMatrix44f & SkeletalMeshTransform,const TArray<FMatrix44f> & BoneRefToLocals,const TArray<FMatrix44f> & BindTransforms,const FHairGroupInstance * GroupInstance,FRDGBuilder & GraphBuilder,TArray<FRDGBufferSRVRef> & AttributeResources)
```

AST · строки 127–184

```
130 Если (SkeletalMeshObject && GroupInstance)
132   Объявляет — const FString BufferName("Hair.Deformer.Strands.BoneTransformMatrices");
133   Если (FHairStrandsDeformedResource* DeformedResource = GroupInstance->Strands.DeformedResource)
135     Объявляет — FRDGBufferRef TransientBuffer = nullptr;
136     Объявляет — FRDGExternalBuffer* ExternalBuffer = DeformedResource->ExternalBuffers.Find(BufferName);
137     Если (ExternalBuffer)
139       Если (!GraphBuilder.FindExternalBuffer(ExternalBuffer->Buffer))
141         Записывает в TransientBuffer значение GraphBuilder.RegisterExternalBuffer(ExternalBuffer->Buffer)
144     Иначе
146       Записывает в TransientBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc( sizeof(FVector4f), BoneRefToLocals.Num() * 3 * 2), *BufferName)
148       Записывает в ExternalBuffer значение &DeformedResource->ExternalBuffers.Add(BufferName)
150       Записывает в ExternalBuffer->Buffer значение GraphBuilder.ConvertToExternalBuffer(TransientBuffer)
152     Если (TransientBuffer)
154       Объявляет — const int32 NumBones = BoneRefToLocals.Num();
156       Объявляет — TArray<FVector4f> BoneVectors;
157       Вызывает BoneVectors.Init(FVector4f::Zero(), NumBones * 3 * 2)
160       Объявляет — int32 VectorIndex = 0;
161       Цикл — for(int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
163         Объявляет — const FMatrix44f LocalMatrix = BoneRefToLocals[BoneIndex] * SkeletalMeshTransform;
164         Вызывает LocalMatrix.To3x4MatrixTranspose(static_cast<float*>(&BoneVectors[VectorIndex].X))
166         Обновляет VectorIndex операцией += с 3
170       Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
172         Объявляет — const FMatrix44f LocalMatrix = BindTransforms[BoneIndex] * SkeletalMeshTransform;
173         Вызывает LocalMatrix.To3x4MatrixTranspose(static_cast<float*>(&BoneVectors[VectorIndex].X))
175         Обновляет VectorIndex операцией += с 3
178       Вызывает GraphBuilder.QueueBufferUpload(TransientBuffer, BoneVectors.GetData(), sizeof(FVector4f) * BoneVectors.Num(), ERDGInitialDataFlags::None)
181     Вызывает AttributeResources.Add(RegisterAsSRV(GraphBuilder,*ExternalBuffer))
```

<a id="sym-654093"></a>

## FOptimusGroomMeshesReadDataProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 186 · function

```
void FOptimusGroomMeshesReadDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 186–198

```
188 Если (!FallbackStructuredSRV)
188   Записывает в FallbackStructuredSRV значение GraphBuilder.CreateSRV(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, 16u))
190 Вызывает BoneMatricesResources.Reset()
192 Объявляет — int32 SkelIndex = 0;
193 Перебор — for (const FSkeletalMeshObject* SkeletalMeshObject : SkeletalMeshObjects)
195   Вызывает CreateInternalBuffers(SkeletalMeshObject, SkeletalMeshTransforms[SkelIndex], BonesRefToLocals[SkelIndex], BindTransforms[SkelIndex], GroupInstances[SkelIndex], GraphBuilder, BoneMatricesResources)
196   Операция — ++SkelIndex
```

<a id="sym-654094"></a>

## FOptimusGroomMeshesReadDataProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.cpp, строка 200 · function

```
void FOptimusGroomMeshesReadDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 200–219

```
202 Вызывает check(InDispatchData.NumInvocations == SkeletalMeshObjects.Num())
203 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
205 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
207   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
208   Если (const FSkeletalMeshObject* SkeletalMeshObject = SkeletalMeshObjects[InvocationIndex])
210     Записывает в Parameters.NumBones значение BonesRefToLocals[InvocationIndex].Num()
211     Записывает в Parameters.BoneTransformMatrices значение BoneMatricesResources[InvocationIndex]
213   Иначе
215     Записывает в Parameters.NumBones значение 0
216     Записывает в Parameters.BoneTransformMatrices значение FallbackStructuredSRV
```

<a id="sym-654095"></a>

## UOptimusGroomMeshesReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 28 · prototype

```
FString UOptimusGroomMeshesReadDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654079)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-654096"></a>

## UOptimusGroomMeshesReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 29 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomMeshesReadDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654080)

<a id="sym-654097"></a>

## UOptimusGroomMeshesReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 30 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomMeshesReadDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654081)

<a id="sym-654098"></a>

## UOptimusGroomMeshesReadDataInterface::GetClassName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 34 · function

```
TCHAR const * UOptimusGroomMeshesReadDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "GroomMeshesRead". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TEXT("GroomMeshesRead")
```

<a id="sym-654099"></a>

## UOptimusGroomMeshesReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 35 · prototype

```
void UOptimusGroomMeshesReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654083)

<a id="sym-654100"></a>

## UOptimusGroomMeshesReadDataInterface::GetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 36 · prototype

```
void UOptimusGroomMeshesReadDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-654101"></a>

## UOptimusGroomMeshesReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 37 · prototype

```
TCHAR const * UOptimusGroomMeshesReadDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654085)

<a id="sym-654102"></a>

## UOptimusGroomMeshesReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 38 · prototype

```
void UOptimusGroomMeshesReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654082)

<a id="sym-654103"></a>

## UOptimusGroomMeshesReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 39 · prototype

```
void UOptimusGroomMeshesReadDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654086)

<a id="sym-654104"></a>

## UOptimusGroomMeshesReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 40 · prototype

```
void UOptimusGroomMeshesReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654087)

<a id="sym-654105"></a>

## UOptimusGroomMeshesReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 41 · prototype

```
UComputeDataProvider * UOptimusGroomMeshesReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654088)

<a id="sym-654106"></a>

## UOptimusGroomMeshesReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 61 · prototype

```
FComputeDataProviderRenderProxy * UOptimusGroomMeshesReadDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0655.md#sym-654089)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-654107"></a>

## FOptimusGroomMeshesReadDataProviderProxy::FOptimusGroomMeshesReadDataProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 68 · prototype

```
FOptimusGroomMeshesReadDataProviderProxy::FOptimusGroomMeshesReadDataProviderProxy(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0655.md#sym-654090)

<a id="sym-654108"></a>

## FOptimusGroomMeshesReadDataProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 71 · prototype

```
bool FOptimusGroomMeshesReadDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654091)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-654109"></a>

## FOptimusGroomMeshesReadDataProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 72 · prototype

```
void FOptimusGroomMeshesReadDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654093)

<a id="sym-654110"></a>

## FOptimusGroomMeshesReadDataProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomMeshesRead.h, строка 73 · prototype

```
void FOptimusGroomMeshesReadDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654094)

<a id="sym-654111"></a>

## UOptimusGroomSolverReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 26 · function

```
FString UOptimusGroomSolverReadDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Groom Solver". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает TEXT("Groom Solver")
```

<a id="sym-654112"></a>

## UOptimusGroomSolverReadDataInterface::GetResetSimulationTriggerName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 31 · function

```
FName UOptimusGroomSolverReadDataInterface::GetResetSimulationTriggerName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UOptimusGroomSolverReadDataInterface, ResetSimulationTrigger. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает GET_MEMBER_NAME_CHECKED(UOptimusGroomSolverReadDataInterface, ResetSimulationTrigger)
```

<a id="sym-654113"></a>

## UOptimusGroomSolverReadDataInterface::GetPropertyPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 36 · function

```
TArray<FOptimusCDIPropertyPinDefinition> UOptimusGroomSolverReadDataInterface::GetPropertyPinDefinitions() const
```

AST · строки 36–47

```
38 Объявляет — TArray<FOptimusCDIPropertyPinDefinition> PropertyPinDefinitions;
40 Объявляет — const FOptimusDataTypeHandle NameType = FOptimusDataTypeRegistry::Get().FindType(*FNameProperty::StaticClass());
42 Вызывает PropertyPinDefinitions.Add( {GetResetSimulationTriggerName(), NameType} )
46 Возвращает PropertyPinDefinitions
```

<a id="sym-654114"></a>

## UOptimusGroomSolverReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 49 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomSolverReadDataInterface::GetPinDefinitions() const
```

AST · строки 49–88

```
51 Объявляет — static const FName SolverObjects(UOptimusGroomSolverComponentSource::FSolverExecutionDomains::Objects);
52 Объявляет — static const FName SolverPoints(UOptimusGroomSolverComponentSource::FSolverExecutionDomains::Points);
53 Объявляет — static const FName SolverCurves(UOptimusGroomSolverComponentSource::FSolverExecutionDomains::Curves);
55 Объявляет — static const FName DynamicPoints(UOptimusGroomSolverComponentSource::FDynamicExecutionDomains::Points);
56 Объявляет — static const FName DynamicCurves(UOptimusGroomSolverComponentSource::FDynamicExecutionDomains::Curves);
57 Объявляет — static const FName KinematicPoints(UOptimusGroomSolverComponentSource::FKinematicExecutionDomains::Points);
58 Объявляет — static const FName KinematicCurves(UOptimusGroomSolverComponentSource::FKinematicExecutionDomains::Curves);
60 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
62 Вызывает Defs.Add({ "NumSolverPoints", "ReadNumSolverPoints", true, "NumSolverPoints" })
63 Вызывает Defs.Add({ "NumSolverCurves", "ReadNumSolverCurves", true, "NumSolverCurves" })
64 Вызывает Defs.Add({ "NumSolverObjects", "ReadNumSolverObjects", true, "NumSolverObjects" })
65 Вызывает Defs.Add({ "NumDynamicPoints", "ReadNumDynamicPoints", true, "NumDynamicPoints" })
66 Вызывает Defs.Add({ "NumDynamicCurves", "ReadNumDynamicCurves", true, "NumDynamicCurves" })
67 Вызывает Defs.Add({ "NumKinematicPoints", "ReadNumKinematicPoints", true, "NumKinematicPoints" })
68 Вызывает Defs.Add({ "NumKinematicCurves", "ReadNumKinematicCurves", true, "NumKinematicCurves" })
69 Вызывает Defs.Add({ "BoundingBoxMin", "ReadBoundingBoxMin", true, "BoundingBoxMin" })
70 Вызывает Defs.Add({ "BoundingBoxMax", "ReadBoundingBoxMax", true, "BoundingBoxMax" })
71 Вызывает Defs.Add({ "ObjectPointOffset", "ReadObjectPointOffset", SolverObjects, "ReadNumSolverObjects", true, "ObjectPointOffset" })
72 Вызывает Defs.Add({ "ObjectNumPoints", "ReadObjectNumPoints", SolverObjects, "ReadNumSolverObjects", true, "ObjectNumPoints" })
73 Вызывает Defs.Add({ "ObjectCurveOffset", "ReadObjectCurveOffset", SolverObjects, "ReadNumSolverObjects", true, "ObjectCurveOffset" })
74 Вызывает Defs.Add({ "ObjectNumCurves", "ReadObjectNumCurves", SolverObjects, "ReadNumSolverObjects", true, "ObjectNumCurves" })
75 Вызывает Defs.Add({ "PointObjectIndex", "ReadPointObjectIndex", SolverPoints, "ReadNumSolverPoints", true, "PointObjectIndex" })
76 Вызывает Defs.Add({ "CurveObjectIndex", "ReadCurveObjectIndex", SolverCurves, "ReadNumSolverCurves", true, "CurveObjectIndex" })
77 Вызывает Defs.Add({ "DynamicPointIndex", "ReadDynamicPointIndex", DynamicPoints, "ReadNumDynamicPoints", true, "DynamicPointIndex" })
78 Вызывает Defs.Add({ "DynamicCurveIndex", "ReadDynamicCurveIndex", DynamicCurves, "ReadNumDynamicCurves", true, "DynamicCurveIndex" })
79 Вызывает Defs.Add({ "KinematicPointIndex", "ReadKinematicPointIndex", KinematicPoints, "ReadNumKinematicPoints", true, "KinematicPointIndex" })
80 Вызывает Defs.Add({ "KinematicCurveIndex", "ReadKinematicCurveIndex", KinematicCurves, "ReadNumKinematicCurves", true, "KinematicCurveIndex" })
81 Вызывает Defs.Add({ "ObjectDistanceLod", "ReadObjectDistanceLod", SolverObjects, "ReadObjectDistanceLod", true, "ObjectDistanceLod" })
83 Ветка препроцессора — #ifdef RAYTRACING_SOLVER_BINDING
84   Вызывает Defs.Add({ "WorldAccelerationStructure", "ReadWorldAccelerationStructure", false, "WorldAccelerationStructure" })
87 Возвращает Defs
```

<a id="sym-654115"></a>

## UOptimusGroomSolverReadDataInterface::RegisterTypes

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 90 · function

```
void UOptimusGroomSolverReadDataInterface::RegisterTypes()
```

AST · строки 90–102

```
92 Ветка препроцессора — #ifdef RAYTRACING_SOLVER_BINDING
93   Вызывает FOptimusDataTypeRegistry::Get().RegisterType( FName("FAccelerationStructure"), FText::FromString(TEXT("FAccelerationStructure")), FShaderValueType::Get(FName("FAccelerationStructure"), { FShaderValueType::FStructElement(FName("ValidTLAS"), FShaderValueType::Get(EShaderFundamentalType::Int)) }), FName("FAccelerationStructure"), nullptr, FLinearColor(0.3f, 0.7f, 0.4f, 1.0f), EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
```

<a id="sym-654116"></a>

## UOptimusGroomSolverReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 104 · function

```
TSubclassOf<UActorComponent> UOptimusGroomSolverReadDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UGroomSolverComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает UGroomSolverComponent::StaticClass()
```

<a id="sym-654117"></a>

## UOptimusGroomSolverReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 109 · function

```
void UOptimusGroomSolverReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-654118"></a>

## UOptimusGroomSolverReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 113 · function

```
void UOptimusGroomSolverReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 113–217

```
115 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumSolverPoints")) .AddReturnType(EShaderFundamentalType::Uint)
119 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumSolverCurves")) .AddReturnType(EShaderFundamentalType::Uint)
123 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumSolverObjects")) .AddReturnType(EShaderFundamentalType::Uint)
127 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumDynamicPoints")) .AddReturnType(EShaderFundamentalType::Uint)
131 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumDynamicCurves")) .AddReturnType(EShaderFundamentalType::Uint)
135 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumKinematicPoints")) .AddReturnType(EShaderFundamentalType::Uint)
139 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumKinematicCurves")) .AddReturnType(EShaderFundamentalType::Uint)
143 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadBoundingBoxMin")) .AddReturnType(EShaderFundamentalType::Float,3)
147 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadBoundingBoxMax")) .AddReturnType(EShaderFundamentalType::Float,3)
151 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadObjectPointOffset")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
156 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadObjectCurveOffset")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
161 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadObjectNumPoints")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
166 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadObjectNumCurves")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
171 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointObjectIndex")) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Uint)
176 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadCurveObjectIndex")) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Uint)
181 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadDynamicPointIndex")) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Uint)
186 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadDynamicCurveIndex")) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Uint)
191 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadKinematicPointIndex")) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Uint)
196 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadKinematicCurveIndex")) .AddReturnType(EShaderFundamentalType::Int) .AddParam(EShaderFundamentalType::Uint)
201 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadObjectDistanceLod")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
206 Ветка препроцессора — #ifdef RAYTRACING_SOLVER_BINDING
207   Если (FOptimusDataTypeHandle DataType = FOptimusDataTypeRegistry::Get().FindType(FName("FAccelerationStructure")))
209     Объявляет — FShaderValueTypeHandle AccelerationStructureType = DataType->ShaderValueType;
211     Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadWorldAccelerationStructure")) .AddReturnType(AccelerationStructureType)
```

<a id="sym-654119"></a>

## SHADER_PARAMETER

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 220 · function

```
FOptimusGroomSolverReadParameters, SHADER_PARAMETER(uint32,NumSolverPoints)
```

Границы Ctags · строки 220–248

```
247 Вызывает InOutBuilder.AddNestedStruct<FOptimusGroomSolverReadParameters>(UID)
```

<a id="sym-654120"></a>

## UOptimusGroomSolverReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 252 · function

```
TCHAR const * UOptimusGroomSolverReadDataInterface::GetShaderVirtualPath() const
```

AST · строки 252–255

```
254 Возвращает TemplateFilePath
```

<a id="sym-654121"></a>

## UOptimusGroomSolverReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 257 · function

```
void UOptimusGroomSolverReadDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 257–260

```
259 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-654122"></a>

## UOptimusGroomSolverReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 262 · function

```
void UOptimusGroomSolverReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 262–272

```
264 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
269 Объявляет — FString TemplateFile;
270 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
271 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-654123"></a>

## UOptimusGroomSolverReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 274 · function

```
UComputeDataProvider * UOptimusGroomSolverReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 274–280

```
276 Объявляет — UOptimusGroomSolverReadDataProvider* Provider = NewObject<UOptimusGroomSolverReadDataProvider>();
277 Записывает в Provider->SolverComponent значение Cast<UGroomSolverComponent>(InBinding)
278 Записывает в Provider->WeakDataInterface значение this
279 Возвращает Provider
```

<a id="sym-654124"></a>

## UOptimusGroomSolverReadDataProvider::SetDeformerInstance

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 282 · function

```
void UOptimusGroomSolverReadDataProvider::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

Выполняет присваивание DeformerInstance из InInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–285

```
284 Записывает в DeformerInstance значение InInstance
```

<a id="sym-654125"></a>

## UOptimusGroomSolverReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 287 · function

```
FComputeDataProviderRenderProxy * UOptimusGroomSolverReadDataProvider::GetRenderProxy()
```

AST · строки 287–334

```
289 Объявляет — static constexpr int32 MaxResetCount = 4;
290 Объявляет — bool bResetSimulationTrigger = false;
291 Если (const UOptimusGroomSolverReadDataInterface* DataInterface = WeakDataInterface.Get())
293   Объявляет — FOptimusValueContainerStruct ValueContainer = DeformerInstance->GetDataInterfacePropertyOverride( DataInterface, UOptimusGroomSolverReadDataInterface::GetResetSimulationTriggerName() );
299   Объявляет — TValueOrError<FName, EPropertyBagResult> Value = ValueContainer.Value.GetValueName(FOptimusValueContainerStruct::ValuePropertyName);
300   Если (Value.HasValue())
302     Объявляет — const FName& ResetSimulationGraphName = Value.GetValue();
304     Объявляет — TArray<const UGroomComponent*> GroomComponents;
305     Вызывает UE::Groom::Private::GatherGroomComponents(SolverComponent, GroomComponents)
307     Перебор — for(const UGroomComponent* GroomComponent : GroomComponents)
309       Если (GroomComponent->bResetSimulation)
311         Записывает в bResetSimulationCount значение 0
312         Выходит из ближайшего цикла или switch — break;
315     Если (bResetSimulationCount > 0)
317       Объявляет — TArray<TRefCountPtr<const FHairGroupInstance>> GroupInstances;
318       Вызывает UE::Groom::Private::GroomComponentsToInstances(GroomComponents, GroupInstances)
320       Если (!UE::Groom::Private::HaveGuidesInstanceResources(GroupInstances) || !UE::Groom::Private::HaveGuidesSkinnedResources(GroupInstances))
322         Записывает в bResetSimulationCount значение 0
325     Записывает в bResetSimulationTrigger значение (bResetSimulationCount < MaxResetCount)
326     Если (bResetSimulationTrigger)
328       Вызывает DeformerInstance->EnqueueTriggerGraph(ResetSimulationGraphName)
329       Операция — bResetSimulationCount++
333 Возвращает new FOptimusGroomSolverReadDataProviderProxy(SolverComponent, bResetSimulationTrigger)
```

<a id="sym-654126"></a>

## FOptimusGroomSolverReadDataProviderProxy::FOptimusGroomSolverReadDataProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 336 · function

```
FOptimusGroomSolverReadDataProviderProxy::FOptimusGroomSolverReadDataProviderProxy(UGroomSolverComponent * SolverComponent,const bool bResetSimulation)
```

AST · строки 336–355

```
338 Объявляет — TArray<const UGroomComponent*> GroomComponents;
339 Вызывает UE::Groom::Private::GatherGroomComponents(SolverComponent, GroomComponents)
341 Вызывает UE::Groom::Private::GroomComponentsToInstances(GroomComponents, GroupInstances)
343 Вызывает UE::Groom::Private::GetGroomInvocationElementCounts(GroomComponents, UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Points, PointsCounts)
346 Вызывает UE::Groom::Private::GetGroomInvocationElementCounts(GroomComponents, UOptimusGroomAssetComponentSource::FGuidesExecutionDomains::Curves, CurvesCounts)
349 Записывает в SolverSettings значение SolverComponent->GetSolverSettings()
350 Записывает в bResetSimulationTrigger значение bResetSimulation
352 Ветка препроцессора — #ifdef RAYTRACING_SOLVER_BINDING
353   Записывает в SceneInterface значение SolverComponent->GetScene()
```

<a id="sym-654127"></a>

## FOptimusGroomSolverReadDataProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 357 · function

```
bool FOptimusGroomSolverReadDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 357–373

```
359 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
361   Возвращает false
363 Если (!UE::Groom::Private::HaveGuidesInstanceResources(GroupInstances) || !UE::Groom::Private::HaveGuidesSkinnedResources(GroupInstances))
365   Возвращает false
367 Если (bResetSimulationTrigger)
369   Возвращает false
372 Возвращает true
```

<a id="sym-654128"></a>

## FOptimusGroomSolverReadDataProviderProxy::GatherPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 375 · function

```
void FOptimusGroomSolverReadDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 375–377

```
376 Пустое тело функции.
```

<a id="sym-654129"></a>

## FillElementsData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 379 · function

```
void FillElementsData(const TArray<int32> & ElementsCounts,TArray<uint32> & ObjectOffsets,TArray<uint32> & ObjectCounts,TArray<int32> & ElementObjects,int32 & NumElements)
```

AST · строки 379–406

```
382 Объявляет — const uint32 NumObjects = ElementsCounts.Num();
384 Вызывает ObjectOffsets.Init(0, NumObjects+1)
385 Вызывает ObjectCounts.Init(0, NumObjects)
386 Объявляет — uint32 ElementOffset = 0;
387 Цикл — for (uint32 ObjectIndex = 0; ObjectIndex < NumObjects; ++ObjectIndex)
389   Записывает в ObjectCounts[ObjectIndex] значение static_cast<uint32>(ElementsCounts[ObjectIndex])
390   Записывает в ObjectOffsets[ObjectIndex] значение ElementOffset
391   Обновляет ElementOffset операцией += с ElementsCounts[ObjectIndex]
394 Записывает в ObjectOffsets[NumObjects] значение ElementOffset
395 Записывает в NumElements значение ElementOffset
397 Вызывает ElementObjects.Init(INDEX_NONE, NumElements)
398 Цикл — for (uint32 ObjectIndex = 0; ObjectIndex < NumObjects; ++ObjectIndex)
400   Цикл — for(uint32 ElementIndex = ObjectOffsets[ObjectIndex], ElementEnd = ObjectOffsets[ObjectIndex] + ObjectCounts[ObjectIndex]; ElementIndex < ElementEnd; ++ElementIndex)
403     Записывает в ElementObjects[ElementIndex] значение ObjectIndex
```

<a id="sym-654130"></a>

## FOptimusGroomSolverReadDataProviderProxy::CreateInternalBuffers

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 408 · function

```
void FOptimusGroomSolverReadDataProviderProxy::CreateInternalBuffers(FRDGBuilder & GraphBuilder)
```

AST · строки 408–479

```
410 Объявляет — TArray<uint32> ObjectPointOffsets;
411 Объявляет — TArray<uint32> ObjectNumPoints;
412 Объявляет — TArray<int32> PointObjectIndices;
414 Вызывает FillElementsData(PointsCounts, ObjectPointOffsets, ObjectNumPoints, PointObjectIndices, NumPoints)
417 Объявляет — FString BufferName = FString("Hair.Deformer.ObjectPointOffsets");
418 Записывает в ObjectPointOffsetsBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), ObjectPointOffsets.Num()), *BufferName)
419 Записывает в ObjectPointOffsetsResource значение GraphBuilder.CreateSRV(ObjectPointOffsetsBuffer)
420 Вызывает GraphBuilder.QueueBufferUpload(ObjectPointOffsetsBuffer, ObjectPointOffsets.GetData(), sizeof(uint32) * ObjectPointOffsets.Num(), ERDGInitialDataFlags::None)
422 Записывает в BufferName значение FString("Hair.Deformer.ObjectNumPoints")
423 Записывает в ObjectNumPointsBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), ObjectNumPoints.Num()), *BufferName)
424 Записывает в ObjectNumPointsResource значение GraphBuilder.CreateSRV(ObjectNumPointsBuffer)
425 Вызывает GraphBuilder.QueueBufferUpload(ObjectNumPointsBuffer, ObjectNumPoints.GetData(), sizeof(uint32) * ObjectNumPoints.Num(), ERDGInitialDataFlags::None)
427 Записывает в BufferName значение FString("Hair.Deformer.PointObjectIndices")
428 Записывает в PointObjectIndicesBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(int32), PointObjectIndices.Num()), *BufferName)
429 Записывает в PointObjectIndicesResource значение GraphBuilder.CreateSRV(PointObjectIndicesBuffer)
430 Вызывает GraphBuilder.QueueBufferUpload(PointObjectIndicesBuffer, PointObjectIndices.GetData(), sizeof(int32) * PointObjectIndices.Num(), ERDGInitialDataFlags::None)
432 Записывает в BufferName значение FString("Hair.Deformer.DynamicPointIndices")
433 Записывает в DynamicPointIndicesBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(int32), SolverSettings.PointDynamicIndices.Num()), *BufferName)
434 Записывает в DynamicPointIndicesResource значение GraphBuilder.CreateSRV(DynamicPointIndicesBuffer)
435 Вызывает GraphBuilder.QueueBufferUpload(DynamicPointIndicesBuffer, SolverSettings.PointDynamicIndices.GetData(), sizeof(int32) * SolverSettings.PointDynamicIndices.Num(), ERDGInitialDataFlags::None)
437 Записывает в BufferName значение FString("Hair.Deformer.KinematicPointIndices")
438 Записывает в KinematicPointIndicesBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(int32), SolverSettings.PointKinematicIndices.Num()), *BufferName)
439 Записывает в KinematicPointIndicesResource значение GraphBuilder.CreateSRV(KinematicPointIndicesBuffer)
440 Вызывает GraphBuilder.QueueBufferUpload(KinematicPointIndicesBuffer, SolverSettings.PointKinematicIndices.GetData(), sizeof(int32) * SolverSettings.PointKinematicIndices.Num(), ERDGInitialDataFlags::None)
442 Объявляет — TArray<uint32> ObjectCurveOffsets;
443 Объявляет — TArray<uint32> ObjectNumCurves;
444 Объявляет — TArray<int32> CurveObjectIndices;
446 Вызывает FillElementsData(CurvesCounts, ObjectCurveOffsets, ObjectNumCurves, CurveObjectIndices, NumCurves)
449 Записывает в BufferName значение FString("Hair.Deformer.ObjectCurveOffsets")
450 Записывает в ObjectCurveOffsetsBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), ObjectCurveOffsets.Num()), *BufferName)
451 Записывает в ObjectCurveOffsetsResource значение GraphBuilder.CreateSRV(ObjectCurveOffsetsBuffer)
452 Вызывает GraphBuilder.QueueBufferUpload(ObjectCurveOffsetsBuffer, ObjectCurveOffsets.GetData(), sizeof(uint32) * ObjectCurveOffsets.Num(), ERDGInitialDataFlags::None)
454 Записывает в BufferName значение FString("Hair.Deformer.ObjectNumCurves")
455 Записывает в ObjectNumCurvesBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), ObjectNumCurves.Num()), *BufferName)
456 Записывает в ObjectNumCurvesResource значение GraphBuilder.CreateSRV(ObjectNumCurvesBuffer)
457 Вызывает GraphBuilder.QueueBufferUpload(ObjectNumCurvesBuffer, ObjectNumCurves.GetData(), sizeof(uint32) * ObjectNumCurves.Num(), ERDGInitialDataFlags::None)
459 Записывает в BufferName значение FString("Hair.Deformer.CurveObjectIndices")
460 Записывает в CurveObjectIndicesBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(int32), CurveObjectIndices.Num()), *BufferName)
461 Записывает в CurveObjectIndicesResource значение GraphBuilder.CreateSRV(CurveObjectIndicesBuffer)
462 Вызывает GraphBuilder.QueueBufferUpload(CurveObjectIndicesBuffer, CurveObjectIndices.GetData(), sizeof(int32) * CurveObjectIndices.Num(), ERDGInitialDataFlags::None)
464 Записывает в BufferName значение FString("Hair.Deformer.DynamicCurveIndices")
465 Записывает в DynamicCurveIndicesBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(int32), SolverSettings.CurveDynamicIndices.Num()), *BufferName)
466 Записывает в DynamicCurveIndicesResource значение GraphBuilder.CreateSRV(DynamicCurveIndicesBuffer)
467 Вызывает GraphBuilder.QueueBufferUpload(DynamicCurveIndicesBuffer, SolverSettings.CurveDynamicIndices.GetData(), sizeof(int32) * SolverSettings.CurveDynamicIndices.Num(), ERDGInitialDataFlags::None)
469 Записывает в BufferName значение FString("Hair.Deformer.KinematicCurveIndices")
470 Записывает в KinematicCurveIndicesBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(int32), SolverSettings.CurveKinematicIndices.Num()), *BufferName)
471 Записывает в KinematicCurveIndicesResource значение GraphBuilder.CreateSRV(KinematicCurveIndicesBuffer)
472 Вызывает GraphBuilder.QueueBufferUpload(KinematicCurveIndicesBuffer, SolverSettings.CurveKinematicIndices.GetData(), sizeof(int32) * SolverSettings.CurveKinematicIndices.Num(), ERDGInitialDataFlags::None)
474 Записывает в BufferName значение FString("Hair.Deformer.ObjectDistanceLods")
475 Записывает в ObjectDistanceLodsBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), SolverSettings.ObjectDistanceLods.Num()), *BufferName)
476 Записывает в ObjectDistanceLodsResource значение GraphBuilder.CreateSRV(ObjectDistanceLodsBuffer)
477 Вызывает GraphBuilder.QueueBufferUpload(ObjectDistanceLodsBuffer, SolverSettings.ObjectDistanceLods.GetData(), sizeof(uint32) * SolverSettings.ObjectDistanceLods.Num(), ERDGInitialDataFlags::None)
```

<a id="sym-654131"></a>

## FOptimusGroomSolverReadDataProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 481 · function

```
void FOptimusGroomSolverReadDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 481–494

```
483 Вызывает CreateInternalBuffers(GraphBuilder)
485 Ветка препроцессора — #ifdef RAYTRACING_SOLVER_BINDING
486   Если (SceneInterface)
488     Если (const FScene* RenderScene = SceneInterface->GetRenderScene())
490       Записывает в AccelerationStructure значение RenderScene->RayTracingScene.CreateLayerViewRHI(GraphBuilder.RHICmdList, ERayTracingSceneLayer::Base)
```

<a id="sym-654132"></a>

## FOptimusGroomSolverReadDataProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.cpp, строка 496 · function

```
void FOptimusGroomSolverReadDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 496–544

```
498 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
499 Вызывает check(!ParameterArray.IsEmpty())
501 Объявляет — FBox BoundingBox(ForceInitToZero);
502 Перебор — for(const FHairGroupInstance* GroupInstance : GroupInstances)
504   Обновляет BoundingBox операцией += с GroupInstance->GetBounds().GetBox()
507 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
509   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
511   Записывает в Parameters.NumSolverPoints значение NumPoints
512   Записывает в Parameters.NumSolverCurves значение NumCurves
513   Записывает в Parameters.NumSolverObjects значение GroupInstances.Num()
515   Записывает в Parameters.BoundingBoxMin значение FVector3f(BoundingBox.Min)
516   Записывает в Parameters.BoundingBoxMax значение FVector3f(BoundingBox.Max)
518   Записывает в Parameters.NumDynamicPoints значение SolverSettings.PointDynamicIndices.Num()
519   Записывает в Parameters.NumDynamicCurves значение SolverSettings.CurveDynamicIndices.Num()
520   Записывает в Parameters.NumKinematicPoints значение SolverSettings.PointKinematicIndices.Num()
521   Записывает в Parameters.NumKinematicCurves значение SolverSettings.CurveKinematicIndices.Num()
523   Записывает в Parameters.ObjectPointOffsets значение ObjectPointOffsetsResource
524   Записывает в Parameters.ObjectCurveOffsets значение ObjectCurveOffsetsResource
526   Записывает в Parameters.ObjectNumPoints значение ObjectNumPointsResource
527   Записывает в Parameters.ObjectNumCurves значение ObjectNumCurvesResource
529   Записывает в Parameters.PointObjectIndices значение PointObjectIndicesResource
530   Записывает в Parameters.CurveObjectIndices значение CurveObjectIndicesResource
532   Записывает в Parameters.DynamicPointIndices значение DynamicPointIndicesResource
533   Записывает в Parameters.DynamicCurveIndices значение DynamicCurveIndicesResource
535   Записывает в Parameters.KinematicPointIndices значение KinematicPointIndicesResource
536   Записывает в Parameters.KinematicCurveIndices значение KinematicCurveIndicesResource
538   Записывает в Parameters.ObjectDistanceLods значение ObjectDistanceLodsResource
540   Ветка препроцессора — #ifdef RAYTRACING_SOLVER_BINDING
541     Записывает в Parameters.WorldAccelerationStructure значение AccelerationStructure
```

<a id="sym-654133"></a>

## UOptimusGroomSolverReadDataInterface::GetResetSimulationTriggerName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 31 · prototype

```
FName UOptimusGroomSolverReadDataInterface::GetResetSimulationTriggerName()
```

[Разбор связанной реализации](symbols-0655.md#sym-654112)

<a id="sym-654134"></a>

## UOptimusGroomSolverReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 34 · prototype

```
FString UOptimusGroomSolverReadDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654111)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-654135"></a>

## UOptimusGroomSolverReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 35 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomSolverReadDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654114)

<a id="sym-654136"></a>

## UOptimusGroomSolverReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 36 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomSolverReadDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654116)

<a id="sym-654137"></a>

## UOptimusGroomSolverReadDataInterface::GetPropertyPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 37 · prototype

```
TArray<FOptimusCDIPropertyPinDefinition> UOptimusGroomSolverReadDataInterface::GetPropertyPinDefinitions() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654113)

<a id="sym-654138"></a>

## UOptimusGroomSolverReadDataInterface::RegisterTypes

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 38 · prototype

```
void UOptimusGroomSolverReadDataInterface::RegisterTypes()
```

[Разбор связанной реализации](symbols-0655.md#sym-654115)

<a id="sym-654139"></a>

## UOptimusGroomSolverReadDataInterface::GetClassName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 42 · function

```
TCHAR const * UOptimusGroomSolverReadDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "GroomSolverRead". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("GroomSolverRead")
```

<a id="sym-654140"></a>

## UOptimusGroomSolverReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 43 · prototype

```
void UOptimusGroomSolverReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654118)

<a id="sym-654141"></a>

## UOptimusGroomSolverReadDataInterface::GetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 44 · prototype

```
void UOptimusGroomSolverReadDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-654142"></a>

## UOptimusGroomSolverReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 45 · prototype

```
TCHAR const * UOptimusGroomSolverReadDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654120)

<a id="sym-654143"></a>

## UOptimusGroomSolverReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 46 · prototype

```
void UOptimusGroomSolverReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654117)

<a id="sym-654144"></a>

## UOptimusGroomSolverReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 47 · prototype

```
void UOptimusGroomSolverReadDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654121)

<a id="sym-654145"></a>

## UOptimusGroomSolverReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 48 · prototype

```
void UOptimusGroomSolverReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654122)

<a id="sym-654146"></a>

## UOptimusGroomSolverReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 49 · prototype

```
UComputeDataProvider * UOptimusGroomSolverReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654123)

<a id="sym-654147"></a>

## UOptimusGroomSolverReadDataInterface::CanSupportUnifiedDispatch

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 50 · function

```
bool UOptimusGroomSolverReadDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-654148"></a>

## UOptimusGroomSolverReadDataProvider::SetDeformerInstance

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 70 · prototype

```
void UOptimusGroomSolverReadDataProvider::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

[Разбор связанной реализации](symbols-0655.md#sym-654124)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-654149"></a>

## UOptimusGroomSolverReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 77 · prototype

```
FComputeDataProviderRenderProxy * UOptimusGroomSolverReadDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0655.md#sym-654125)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-654150"></a>

## FOptimusGroomSolverReadDataProviderProxy::FOptimusGroomSolverReadDataProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 94 · prototype

```
FOptimusGroomSolverReadDataProviderProxy::FOptimusGroomSolverReadDataProviderProxy(UGroomSolverComponent * SolverComponent,const bool bResetSimulation)
```

[Разбор связанной реализации](symbols-0655.md#sym-654126)

<a id="sym-654151"></a>

## FOptimusGroomSolverReadDataProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 97 · prototype

```
bool FOptimusGroomSolverReadDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654127)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-654152"></a>

## FOptimusGroomSolverReadDataProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 98 · prototype

```
void FOptimusGroomSolverReadDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654131)

<a id="sym-654153"></a>

## FOptimusGroomSolverReadDataProviderProxy::GatherPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 99 · prototype

```
void FOptimusGroomSolverReadDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654128)

<a id="sym-654154"></a>

## FOptimusGroomSolverReadDataProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 100 · prototype

```
void FOptimusGroomSolverReadDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654132)

<a id="sym-654155"></a>

## FOptimusGroomSolverReadDataProviderProxy::CreateInternalBuffers

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomSolverRead.h, строка 107 · prototype

```
void FOptimusGroomSolverReadDataProviderProxy::CreateInternalBuffers(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0655.md#sym-654130)

Комментарий исходника

```
Create internal buffers
```

<a id="sym-654156"></a>

## UOptimusGroomStrandsReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 21 · function

```
FString UOptimusGroomStrandsReadDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Groom Strands". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("Groom Strands")
```

<a id="sym-654157"></a>

## UOptimusGroomStrandsReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 26 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomStrandsReadDataInterface::GetPinDefinitions() const
```

AST · строки 26–63

```
28 Объявляет — static const FName StrandsPoints(UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Points);
29 Объявляет — static const FName StrandsCurves(UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Curves);
31 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
32 Вызывает Defs.Add({ "NumControlPoints", "ReadNumPoints", false, {"NumStrandsPoints"} })
33 Вызывает Defs.Add({ "NumCurves", "ReadNumCurves", false, {"NumStrandsCurves"} })
36 Вызывает Defs.Add({ "Position", "ReadPointRestPosition", StrandsPoints, "ReadNumPoints", false, "PointRestPosition" })
37 Вызывает Defs.Add({ "CurveOffsetPoint", "ReadCurvePointOffset", StrandsCurves, "ReadNumCurves", false, "CurvePointOffset" })
38 Вызывает Defs.Add({ "CurveNumPoint", "ReadCurveNumPoints", StrandsCurves, "ReadNumCurves", false, "CurveNumPoints" })
39 Вызывает Defs.Add({ "PointCurveIndex", "ReadPointCurveIndex", StrandsPoints, "ReadNumPoints", false, "PointCurveIndex" })
40 Вызывает Defs.Add({ "CurveRestTransform", "ReadCurveRestTransform", StrandsCurves, "ReadNumCurves", false, "CurveRestTransform" })
41 Вызывает Defs.Add({ "CurveDeformedTransform", "ReadCurveDeformedTransform", StrandsCurves, "ReadNumCurves", true, "CurveDeformedTransform" })
42 Вызывает Defs.Add({ "CurveSourceIndex", "ReadCurveSourceIndex", StrandsCurves, "ReadNumCurves", true, "CurveSourceIndex" })
43 Вызывает Defs.Add({ "PointSourceIndex", "ReadPointSourceIndex", StrandsPoints, "ReadNumPoints", true, "PointSourceIndex" })
46 Вызывает Defs.Add({ "GuideIndex", "ReadPointGuideIndices", StrandsPoints, "ReadNumPoints", false, "PointGuideIndices" })
47 Вызывает Defs.Add({ "PointGuideWeights", "ReadPointGuideWeights", StrandsPoints, "ReadNumPoints", false, "PointGuideWeights" })
50 Вызывает Defs.Add({ "CoordU", "ReadPointCoordU", StrandsPoints, "ReadNumPoints", false, "PointCurveCoordU" })
51 Вызывает Defs.Add({ "Length", "ReadPointLength", StrandsPoints, "ReadNumPoints", false, "PointCurveLength" })
54 Вызывает Defs.Add({ "Radius", "ReadPointRadius", StrandsPoints, "ReadNumPoints", true, "PointMaterialRadius" })
55 Вызывает Defs.Add({ "RootUV", "ReadPointRootUV", StrandsPoints, "ReadNumPoints", true, "PointMaterialRootUV" })
56 Вызывает Defs.Add({ "Seed", "ReadPointSeed", StrandsPoints, "ReadNumPoints", true, "PointMaterialSeed" })
57 Вызывает Defs.Add({ "ClumpId", "ReadPointClumpId", StrandsPoints, "ReadNumPoints", true, "PointMaterialClumpId" })
58 Вызывает Defs.Add({ "Color", "ReadPointColor", StrandsPoints, "ReadNumPoints", true, "PointMaterialColor" })
59 Вызывает Defs.Add({ "Roughness", "ReadPointRoughness", StrandsPoints, "ReadNumPoints", true, "PointMaterialRoughness" })
60 Вызывает Defs.Add({ "AO", "ReadPointAO", StrandsPoints, "ReadNumPoints", true, "PointMaterialAO" })
62 Возвращает Defs
```

<a id="sym-654158"></a>

## UOptimusGroomStrandsReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 65 · function

```
TSubclassOf<UActorComponent> UOptimusGroomStrandsReadDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает UMeshComponent::StaticClass()
```

<a id="sym-654159"></a>

## UOptimusGroomStrandsReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 70 · function

```
void UOptimusGroomStrandsReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 70–175

```
72 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumPoints")) .AddReturnType(EShaderFundamentalType::Uint)
76 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumCurves")) .AddReturnType(EShaderFundamentalType::Uint)
80 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointRestPosition")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint)
85 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointRadius")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint)
90 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointCoordU")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint)
95 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointLength")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint)
100 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointRootUV")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint)
105 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointSeed")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint)
110 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointClumpId")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
115 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointColor")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint)
120 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointRoughness")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint)
125 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointAO")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint)
130 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadCurvePointOffset")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
135 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadCurveNumPoints")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
140 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointGuideIndices")) .AddReturnType(EShaderFundamentalType::Int, 2) .AddParam(EShaderFundamentalType::Uint)
145 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointGuideWeights")) .AddReturnType(EShaderFundamentalType::Float, 2) .AddParam(EShaderFundamentalType::Uint)
150 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointCurveIndex")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
155 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadCurveRestTransform")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint)
160 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadCurveDeformedTransform")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint)
165 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadCurveSourceIndex")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
170 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPointSourceIndex")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-654160"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 178 · function

```
FOptimusGroomStrandsReadParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FHairStrandsInstanceCommonParameters,Common)
```

Границы Ctags · строки 178–197

```
196 Вызывает InOutBuilder.AddNestedStruct<FOptimusGroomStrandsReadParameters>(UID)
```

<a id="sym-654161"></a>

## UOptimusGroomStrandsReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 201 · function

```
TCHAR const * UOptimusGroomStrandsReadDataInterface::GetShaderVirtualPath() const
```

AST · строки 201–204

```
203 Возвращает TemplateFilePath
```

<a id="sym-654162"></a>

## UOptimusGroomStrandsReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 206 · function

```
void UOptimusGroomStrandsReadDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 206–209

```
208 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-654163"></a>

## UOptimusGroomStrandsReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 211 · function

```
void UOptimusGroomStrandsReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 211–214

```
213 Вызывает OutPermutationVector.AddPermutation(TEXT("ENABLE_SKINNED_TRANSFORM"), 2)
```

<a id="sym-654164"></a>

## UOptimusGroomStrandsReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 216 · function

```
void UOptimusGroomStrandsReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 216–226

```
218 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
223 Объявляет — FString TemplateFile;
224 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
225 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-654165"></a>

## UOptimusGroomStrandsReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 228 · function

```
UComputeDataProvider * UOptimusGroomStrandsReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 228–233

```
230 Объявляет — UOptimusGroomStrandsReadDataProvider* Provider = NewObject<UOptimusGroomStrandsReadDataProvider>();
231 Записывает в Provider->MeshComponent значение Cast<UMeshComponent>(InBinding)
232 Возвращает Provider
```

<a id="sym-654166"></a>

## UOptimusGroomStrandsReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 235 · function

```
FComputeDataProviderRenderProxy * UOptimusGroomStrandsReadDataProvider::GetRenderProxy()
```

AST · строки 235–238

```
237 Возвращает new FOptimusGroomStrandsReadProviderProxy(MeshComponent)
```

<a id="sym-654167"></a>

## FOptimusGroomStrandsReadProviderProxy::FOptimusGroomStrandsReadProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 240 · function

```
FOptimusGroomStrandsReadProviderProxy::FOptimusGroomStrandsReadProviderProxy(UMeshComponent * MeshComponent)
```

Передаёт управление UE::Groom::Private::GatherGroupInstances с аргументами MeshComponent, GroupInstances. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает UE::Groom::Private::GatherGroupInstances(MeshComponent, GroupInstances)
```

<a id="sym-654168"></a>

## FOptimusGroomStrandsReadProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 245 · function

```
bool FOptimusGroomStrandsReadProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 245–261

```
247 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
249   Возвращает false
251 Если (InValidationData.NumInvocations != GroupInstances.Num())
253   Возвращает false
255 Если (!UE::Groom::Private::HaveStrandsInstanceResources(GroupInstances) || !UE::Groom::Private::HaveStrandsSkinnedResources(GroupInstances))
257   Возвращает false
260 Возвращает true
```

<a id="sym-654169"></a>

## FOptimusGroomStrandsReadPermutationIds::FOptimusGroomStrandsReadPermutationIds

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 267 · function

```
FOptimusGroomStrandsReadPermutationIds::FOptimusGroomStrandsReadPermutationIds(FComputeKernelPermutationVector const & PermutationVector)
```

AST · строки 267–272

```
269 Объявляет — static FString Name(TEXT("ENABLE_SKINNED_TRANSFORM"));
270 Объявляет — static uint32 Hash = GetTypeHash(Name);
271 Записывает в EnableSkinnedTransform значение PermutationVector.GetPermutationBits(Name, Hash, 1)
```

<a id="sym-654170"></a>

## FOptimusGroomStrandsReadProviderProxy::GatherPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 275 · function

```
void FOptimusGroomStrandsReadProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 275–288

```
277 Объявляет — const FOptimusGroomStrandsReadPermutationIds PermutationIds(InOutPermutationData.PermutationVector);
279 Объявляет — int32 InvocationIndex = 0;
280 Перебор — for (const FHairGroupInstance* GroupInstance : GroupInstances)
282   Если (GroupInstance)
284     Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с ((GroupInstance->BindingType == EHairBindingType::Skinning) ? PermutationIds.EnableSkinnedTransform : 0)
286   Операция — ++InvocationIndex
```

<a id="sym-654171"></a>

## FOptimusGroomStrandsReadProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 290 · function

```
void FOptimusGroomStrandsReadProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 290–339

```
292 Если (!FallbackByteAddressSRV)
292   Записывает в FallbackByteAddressSRV значение GraphBuilder.CreateSRV(GSystemTextures.GetDefaultByteAddressBuffer(GraphBuilder, 16u))
294 Вызывает GroupResources.Reset()
295 Вызывает GroupInterpolations.Reset()
296 Вызывает BindingResources.Reset()
298 Перебор — for (const FHairGroupInstance* GroupInstance : GroupInstances)
300   Если (GroupInstance)
303     Объявляет — FHairStrandsInstanceResourceParameters& Resource = GroupResources.AddDefaulted_GetRef();
304     Записывает в Resource.PositionBuffer значение RegisterAsSRV(GraphBuilder, GroupInstance->Strands.RestResource->PositionBuffer)
305     Записывает в Resource.PositionOffsetBuffer значение RegisterAsSRV(GraphBuilder, GroupInstance->Strands.RestResource->PositionOffsetBuffer)
306     Записывает в Resource.CurveBuffer значение RegisterAsSRV(GraphBuilder, GroupInstance->Strands.RestResource->CurveBuffer)
307     Записывает в Resource.PointToCurveBuffer значение RegisterAsSRV(GraphBuilder, GroupInstance->Strands.RestResource->PointToCurveBuffer)
308     Записывает в Resource.CurveAttributeBuffer значение RegisterAsSRV(GraphBuilder, GroupInstance->Strands.RestResource->CurveAttributeBuffer)
309     Записывает в Resource.PointAttributeBuffer значение RegisterAsSRV(GraphBuilder, GroupInstance->Strands.RestResource->PointAttributeBuffer)
310     Записывает в Resource.CurveMappingBuffer значение RegisterAsSRV(GraphBuilder, GroupInstance->Strands.RestResource->CurveMappingBuffer)
311     Записывает в Resource.PointMappingBuffer значение RegisterAsSRV(GraphBuilder, GroupInstance->Strands.RestResource->PointMappingBuffer)
315     Объявляет — FHairStrandsInstanceInterpolationParameters& Resource = GroupInterpolations.AddDefaulted_GetRef();
316     Записывает в Resource.CurveInterpolationBuffer значение GroupInstance->Strands.InterpolationResource ? RegisterAsSRV(GraphBuilder, GroupInstance->Strands.InterpolationResource->CurveInterpolationBuffer) : nullptr
317     Записывает в Resource.PointInterpolationBuffer значение GroupInstance->Strands.InterpolationResource ? RegisterAsSRV(GraphBuilder, GroupInstance->Strands.InterpolationResource->PointInterpolationBuffer) : nullptr
320     Объявляет — FBindingResources& Resource = BindingResources.AddDefaulted_GetRef();
321     Если (GroupInstance->BindingType == EHairBindingType::Skinning)
323       Объявляет — FHairStrandsLODRestRootResource* RestLODDatas = GroupInstance->Strands.RestRootResource->LODs[GroupInstance->HairGroupPublicData->MeshLODIndex];
324       Объявляет — FHairStrandsLODDeformedRootResource* DeformedLODDatas = GroupInstance->Strands.DeformedRootResource->LODs[GroupInstance->HairGroupPublicData->MeshLODIndex];
326       Записывает в Resource.CurveTriangleIndices значение RegisterAsSRV(GraphBuilder, RestLODDatas->RootToUniqueTriangleIndexBuffer)
327       Записывает в Resource.TriangleRestPositions значение RegisterAsSRV(GraphBuilder, RestLODDatas->RestUniqueTrianglePositionBuffer)
328       Записывает в Resource.TriangleDeformedPositions значение RegisterAsSRV(GraphBuilder, DeformedLODDatas->GetDeformedUniqueTrianglePositionBuffer(FHairStrandsLODDeformedRootResource::Current))
329       Записывает в Resource.CurveBarycentricCoordinates значение RegisterAsSRV(GraphBuilder, RestLODDatas->RootBarycentricBuffer)
331     Иначе
333       Записывает в Resource.RigidDeformedTransform значение FMatrix44f(GroupInstance->Debug.RigidCurrentLocalToWorld.ToMatrixWithScale())
334       Записывает в Resource.RigidRestTransform значение FMatrix44f(GroupInstance->Debug.RigidRestLocalToWorld.ToMatrixWithScale())
```

<a id="sym-654172"></a>

## FOptimusGroomStrandsReadProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.cpp, строка 341 · function

```
void FOptimusGroomStrandsReadProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 341–403

```
343 Вызывает check(InDispatchData.NumInvocations == GroupInstances.Num())
344 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
346 Объявляет — uint32 BasePointIndex = 0;
347 Объявляет — uint32 BaseCurveIndex = 0;
348 Объявляет — uint32 BaseGuidePointIndex = 0;
349 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
351   Если (const FHairGroupInstance* GroupInstance = GroupInstances[InvocationIndex])
353     Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
355     Объявляет — const FHairGroupPublicData::FVertexFactoryInput VFInput = ComputeHairStrandsVertexInputData(GroupInstance, EGroomViewMode::None);
356     Записывает в Parameters.Common значение VFInput.Strands.Common
359     Записывает в Parameters.BasePointIndex значение BasePointIndex
360     Обновляет BasePointIndex операцией += с Parameters.Common.PointCount
361     Записывает в Parameters.BaseCurveIndex значение BaseCurveIndex
362     Обновляет BaseCurveIndex операцией += с Parameters.Common.CurveCount
364     Записывает в Parameters.BaseGuidePointIndex значение BaseGuidePointIndex
365     Обновляет BaseGuidePointIndex операцией += с GroupInstance->Guides.RestResource->GetPointCount()
367     Записывает в Parameters.Resources значение GroupResources[InvocationIndex]
369     Если (GroupInterpolations[InvocationIndex].CurveInterpolationBuffer != nullptr)
371       Записывает в Parameters.Interpolation значение GroupInterpolations[InvocationIndex]
373     Иначе
375       Записывает в Parameters.Interpolation.CurveInterpolationBuffer значение FallbackByteAddressSRV
376       Записывает в Parameters.Interpolation.PointInterpolationBuffer значение FallbackByteAddressSRV
378     Объявляет — FBindingResources& Resource = BindingResources[InvocationIndex];
379     Если (GroupInstance->BindingType == EHairBindingType::Skinning)
381       Записывает в Parameters.CurveTriangleIndices значение Resource.CurveTriangleIndices
382       Записывает в Parameters.CurveBarycentricCoordinates значение Resource.CurveBarycentricCoordinates
383       Записывает в Parameters.TriangleRestPositions значение Resource.TriangleRestPositions
384       Записывает в Parameters.TriangleDeformedPositions значение Resource.TriangleDeformedPositions
386     Иначе
388       Записывает в Parameters.RigidDeformedTransform значение Resource.RigidDeformedTransform
389       Записывает в Parameters.RigidRestTransform значение Resource.RigidRestTransform
394 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
396   Если (const FHairGroupInstance* GroupInstance = GroupInstances[InvocationIndex])
398     Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
399     Записывает в Parameters.TotalPointCount значение BasePointIndex
400     Записывает в Parameters.TotalCurveCount значение BaseCurveIndex
```

<a id="sym-654173"></a>

## UOptimusGroomStrandsReadDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 24 · prototype

```
FString UOptimusGroomStrandsReadDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654156)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-654174"></a>

## UOptimusGroomStrandsReadDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 25 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomStrandsReadDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654157)

<a id="sym-654175"></a>

## UOptimusGroomStrandsReadDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 26 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomStrandsReadDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654158)

<a id="sym-654176"></a>

## UOptimusGroomStrandsReadDataInterface::GetClassName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 30 · function

```
TCHAR const * UOptimusGroomStrandsReadDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "GroomStrandsRead". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("GroomStrandsRead")
```

<a id="sym-654177"></a>

## UOptimusGroomStrandsReadDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 31 · prototype

```
void UOptimusGroomStrandsReadDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654159)

<a id="sym-654178"></a>

## UOptimusGroomStrandsReadDataInterface::GetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 32 · prototype

```
void UOptimusGroomStrandsReadDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-654179"></a>

## UOptimusGroomStrandsReadDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 33 · prototype

```
TCHAR const * UOptimusGroomStrandsReadDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654161)

<a id="sym-654180"></a>

## UOptimusGroomStrandsReadDataInterface::GetPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 34 · prototype

```
void UOptimusGroomStrandsReadDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654163)

<a id="sym-654181"></a>

## UOptimusGroomStrandsReadDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 35 · prototype

```
void UOptimusGroomStrandsReadDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654162)

<a id="sym-654182"></a>

## UOptimusGroomStrandsReadDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 36 · prototype

```
void UOptimusGroomStrandsReadDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654164)

<a id="sym-654183"></a>

## UOptimusGroomStrandsReadDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 37 · prototype

```
UComputeDataProvider * UOptimusGroomStrandsReadDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654165)

<a id="sym-654184"></a>

## UOptimusGroomStrandsReadDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 56 · prototype

```
FComputeDataProviderRenderProxy * UOptimusGroomStrandsReadDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0655.md#sym-654166)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-654185"></a>

## FOptimusGroomStrandsReadProviderProxy::FOptimusGroomStrandsReadProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 63 · prototype

```
FOptimusGroomStrandsReadProviderProxy::FOptimusGroomStrandsReadProviderProxy(UMeshComponent * InGroomComponent)
```

[Разбор связанной реализации](symbols-0655.md#sym-654167)

<a id="sym-654186"></a>

## FOptimusGroomStrandsReadProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 66 · prototype

```
bool FOptimusGroomStrandsReadProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654168)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-654187"></a>

## FOptimusGroomStrandsReadProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 67 · prototype

```
void FOptimusGroomStrandsReadProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654171)

<a id="sym-654188"></a>

## FOptimusGroomStrandsReadProviderProxy::GatherPermutations

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 68 · prototype

```
void FOptimusGroomStrandsReadProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654170)

<a id="sym-654189"></a>

## FOptimusGroomStrandsReadProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsRead.h, строка 69 · prototype

```
void FOptimusGroomStrandsReadProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654172)

<a id="sym-654190"></a>

## UOptimusGroomStrandsWriteDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 20 · function

```
FString UOptimusGroomStrandsWriteDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Write Groom Strands". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TEXT("Write Groom Strands")
```

<a id="sym-654191"></a>

## UOptimusGroomStrandsWriteDataInterface::GetCategory

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 25 · function

```
FName UOptimusGroomStrandsWriteDataInterface::GetCategory() const
```

AST · строки 25–28

```
27 Возвращает CategoryName::OutputDataInterfaces
```

<a id="sym-654192"></a>

## UOptimusGroomStrandsWriteDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 30 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomStrandsWriteDataInterface::GetPinDefinitions() const
```

AST · строки 30–51

```
32 Объявляет — static const FName StrandsPoints(UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Points);
33 Объявляет — static const FName StrandsCurves(UOptimusGroomAssetComponentSource::FStrandsExecutionDomains::Curves);
35 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
38 Вызывает Defs.Add({ "Position", "WritePointDeformedPosition", StrandsPoints, "ReadNumPoints", true, "PointDeformedPosition" })
39 Вызывает Defs.Add({ "PositionAndRadius", "WritePointPositionRadius", StrandsPoints, "ReadNumPoints", true, "PointPositionRadius" })
42 Вызывает Defs.Add({ "Radius", "WritePointRadius", StrandsPoints, "ReadNumPoints", true, "PointMaterialRadius" })
43 Вызывает Defs.Add({ "RootUV", "WriteCurveRootUV", StrandsCurves, "ReadNumCurves", true, "CurveMaterialRootUV" })
44 Вызывает Defs.Add({ "Seed", "WriteCurveSeed", StrandsCurves, "ReadNumCurves", true, "CurveMaterialSeed" })
45 Вызывает Defs.Add({ "ClumpId", "WriteCurveClumpId", StrandsCurves, "ReadNumCurves", true, "CurveMaterialClumpId" })
46 Вызывает Defs.Add({ "Color", "WritePointColor", StrandsPoints, "ReadNumPoints", true, "PointMaterialColor" })
47 Вызывает Defs.Add({ "Roughness", "WritePointRoughness", StrandsPoints, "ReadNumPoints", true, "PointMaterialRoughness" })
48 Вызывает Defs.Add({ "AO", "WritePointAO", StrandsPoints, "ReadNumPoints", true, "PointMaterialAO" })
50 Возвращает Defs
```

<a id="sym-654193"></a>

## UOptimusGroomStrandsWriteDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 53 · function

```
TSubclassOf<UActorComponent> UOptimusGroomStrandsWriteDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает UMeshComponent::StaticClass()
```

<a id="sym-654194"></a>

## UOptimusGroomStrandsWriteDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 58 · function

```
void UOptimusGroomStrandsWriteDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 58–67

```
60 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumPoints")) .AddReturnType(EShaderFundamentalType::Uint)
64 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumCurves")) .AddReturnType(EShaderFundamentalType::Uint)
```

<a id="sym-654195"></a>

## UOptimusGroomStrandsWriteDataInterface::GetSupportedOutputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 69 · function

```
void UOptimusGroomStrandsWriteDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 69–115

```
71 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WritePointDeformedPosition")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 3)
76 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WritePointRadius")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float)
81 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WritePointPositionRadius")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 4)
86 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteCurveRootUV")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 2)
91 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteCurveSeed")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float)
96 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteCurveClumpId")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float)
101 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WritePointColor")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float, 3)
106 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WritePointRoughness")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float)
111 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WritePointAO")) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Float)
```

<a id="sym-654196"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 118 · function

```
FOptimusGroomStrandsWriteParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FHairStrandsInstanceCommonParameters,Common)
```

Границы Ctags · строки 118–133

```
132 Вызывает InOutBuilder.AddNestedStruct<FOptimusGroomStrandsWriteParameters>(UID)
```

<a id="sym-654197"></a>

## UOptimusGroomStrandsWriteDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 137 · function

```
TCHAR const * UOptimusGroomStrandsWriteDataInterface::GetShaderVirtualPath() const
```

AST · строки 137–140

```
139 Возвращает TemplateFilePath
```

<a id="sym-654198"></a>

## UOptimusGroomStrandsWriteDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 142 · function

```
void UOptimusGroomStrandsWriteDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 142–145

```
144 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-654199"></a>

## UOptimusGroomStrandsWriteDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 147 · function

```
void UOptimusGroomStrandsWriteDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 147–157

```
149 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
154 Объявляет — FString TemplateFile;
155 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
156 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-654200"></a>

## UOptimusGroomStrandsWriteDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 159 · function

```
UComputeDataProvider * UOptimusGroomStrandsWriteDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 159–165

```
161 Объявляет — UOptimusGroomStrandsWriteDataProvider* Provider = NewObject<UOptimusGroomStrandsWriteDataProvider>();
162 Записывает в Provider->MeshComponent значение Cast<UMeshComponent>(InBinding)
163 Записывает в Provider->OutputMask значение InOutputMask
164 Возвращает Provider
```

<a id="sym-654201"></a>

## UOptimusGroomStrandsWriteDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 167 · function

```
FComputeDataProviderRenderProxy * UOptimusGroomStrandsWriteDataProvider::GetRenderProxy()
```

AST · строки 167–170

```
169 Возвращает new FOptimusGroomStrandsWriteProviderProxy(MeshComponent, OutputMask)
```

<a id="sym-654202"></a>

## FOptimusGroomStrandsWriteProviderProxy::FOptimusGroomStrandsWriteProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 172 · function

```
FOptimusGroomStrandsWriteProviderProxy::FOptimusGroomStrandsWriteProviderProxy(UMeshComponent * MeshComponent,uint64 InOutputMask)
```

AST · строки 172–178

```
174 Записывает в OutputMask значение InOutputMask
176 Объявляет — TArray<const UGroomComponent*> GroomComponents;
177 Вызывает UE::Groom::Private::GatherGroupInstances(MeshComponent, GroupInstances)
```

<a id="sym-654203"></a>

## FOptimusGroomStrandsWriteProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 180 · function

```
bool FOptimusGroomStrandsWriteProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 180–196

```
182 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
184   Возвращает false
186 Если (InValidationData.NumInvocations != GroupInstances.Num())
188   Возвращает false
190 Если (!UE::Groom::Private::HaveStrandsInstanceResources(GroupInstances))
192   Возвращает false
195 Возвращает true
```

<a id="sym-654204"></a>

## FOptimusGroomStrandsWriteProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 198 · function

```
void FOptimusGroomStrandsWriteProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 198–255

```
200 Если (!FallbackPositionBufferSRV)
200   Записывает в FallbackPositionBufferSRV значение GraphBuilder.CreateSRV(GSystemTextures.GetDefaultByteAddressBuffer(GraphBuilder, 16u))
201 Если (!FallbackPositionBufferUAV)
201   Записывает в FallbackPositionBufferUAV значение GraphBuilder.CreateUAV(GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateByteAddressDesc(16u), TEXT("Groom.Deformer.FallbackDeformedPositionBuffer")), ERDGUnorderedAccessViewFlags::SkipBarrier)
202 Если (!FallbackAttributeBufferUAV)
202   Записывает в FallbackAttributeBufferUAV значение GraphBuilder.CreateUAV(GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateByteAddressDesc(16u), TEXT("Groom.Deformer.FallbackDeformedAttributeBuffer")), ERDGUnorderedAccessViewFlags::SkipBarrier)
204 Перебор — for (const FHairGroupInstance* GroupInstance : GroupInstances)
206   Если (GroupInstance)
208     Объявляет — FDispatchResources& Resource = GroupResources.AddDefaulted_GetRef();
211     Если ((OutputMask & 0x7) && GroupInstance->Strands.RestResource && GroupInstance->Strands.DeformedResource)
213       Записывает в Resource.DeformedPositionOffset значение Register(GraphBuilder, GroupInstance->Strands.RestResource->PositionOffsetBuffer, ERDGImportedBufferFlags::CreateSRV).SRV
214       Записывает в Resource.PointRestPositions значение Register(GraphBuilder, GroupInstance->Strands.RestResource->PositionBuffer, ERDGImportedBufferFlags::CreateSRV).SRV
215       Записывает в Resource.OutPointDeformedPositions значение Register(GraphBuilder, GroupInstance->Strands.DeformedResource->GetDeformerBuffer(GraphBuilder), ERDGImportedBufferFlags::CreateUAV).UAV
219     Если (GroupInstance->Strands.RestResource && GroupInstance->Strands.DeformedResource)
222       Если (OutputMask & 0x38)
224         Объявляет — FRDGExternalBuffer OutCurveAttributeBufferExt = GroupInstance->Strands.DeformedResource->GetDeformerCurveAttributeBuffer(GraphBuilder);
225         Если (OutCurveAttributeBufferExt.Buffer)
227           Объявляет — FRDGImportedBuffer DstCurveAttributeBuffer = Register(GraphBuilder, OutCurveAttributeBufferExt, ERDGImportedBufferFlags::CreateUAV);
228           Объявляет — FRDGImportedBuffer SrcCurveAttributeBuffer = Register(GraphBuilder, GroupInstance->Strands.RestResource->CurveAttributeBuffer, ERDGImportedBufferFlags::None);
229           Если (SrcCurveAttributeBuffer.Buffer)
231             Вызывает AddCopyBufferPass(GraphBuilder, DstCurveAttributeBuffer.Buffer, SrcCurveAttributeBuffer.Buffer)
233           Записывает в Resource.OutCurveAttributeBuffer значение DstCurveAttributeBuffer.UAV
238       Если (OutputMask & 0x1c0)
240         Объявляет — FRDGExternalBuffer OutPointAttributeBufferExt = GroupInstance->Strands.DeformedResource->GetDeformerPointAttributeBuffer(GraphBuilder);
241         Если (OutPointAttributeBufferExt.Buffer)
243           Объявляет — FRDGImportedBuffer DstPointAttributeBuffer = Register(GraphBuilder, OutPointAttributeBufferExt, ERDGImportedBufferFlags::CreateUAV);
244           Объявляет — FRDGImportedBuffer SrcPointAttributeBuffer = Register(GraphBuilder, GroupInstance->Strands.RestResource->PointAttributeBuffer, ERDGImportedBufferFlags::None);
245           Если (SrcPointAttributeBuffer.Buffer)
247             Вызывает AddCopyBufferPass(GraphBuilder, DstPointAttributeBuffer.Buffer, SrcPointAttributeBuffer.Buffer)
249           Записывает в Resource.OutPointAttributeBuffer значение DstPointAttributeBuffer.UAV
```

<a id="sym-654205"></a>

## FOptimusGroomStrandsWriteProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.cpp, строка 257 · function

```
void FOptimusGroomStrandsWriteProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 257–299

```
259 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
261 Объявляет — uint32 BasePointIndex = 0;
262 Объявляет — uint32 BaseCurveIndex = 0;
263 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
265   Если (const FHairGroupInstance* GroupInstance = GroupInstances[InvocationIndex])
267     Объявляет — FDispatchResources& Resource = GroupResources[InvocationIndex];
269     Объявляет — const bool bValid = Resource.OutPointDeformedPositions != nullptr && Resource.PointRestPositions != nullptr && Resource.DeformedPositionOffset != nullptr;
270     Объявляет — const FHairGroupPublicData::FVertexFactoryInput VFInput = ComputeHairStrandsVertexInputData(GroupInstance, EGroomViewMode::None);
272     Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
274     Записывает в Parameters.Common значение VFInput.Strands.Common
277     Записывает в Parameters.BasePointIndex значение BasePointIndex
278     Обновляет BasePointIndex операцией += с Parameters.Common.PointCount
279     Записывает в Parameters.BaseCurveIndex значение BaseCurveIndex
280     Обновляет BaseCurveIndex операцией += с Parameters.Common.CurveCount
282     Записывает в Parameters.DeformedPositionOffset значение bValid ? Resource.DeformedPositionOffset : FallbackPositionBufferSRV
283     Записывает в Parameters.PointRestPositions значение bValid ? Resource.PointRestPositions : FallbackPositionBufferSRV
284     Записывает в Parameters.OutPointDeformedPositions значение bValid ? Resource.OutPointDeformedPositions : FallbackPositionBufferUAV
285     Записывает в Parameters.OutPointAttributeBuffer значение bValid ? Resource.OutPointAttributeBuffer : FallbackAttributeBufferUAV
286     Записывает в Parameters.OutCurveAttributeBuffer значение bValid ? Resource.OutCurveAttributeBuffer : FallbackAttributeBufferUAV
290 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
292   Если (const FHairGroupInstance* GroupInstance = GroupInstances[InvocationIndex])
294     Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
295     Записывает в Parameters.TotalPointCount значение BasePointIndex
296     Записывает в Parameters.TotalCurveCount значение BaseCurveIndex
```

<a id="sym-654206"></a>

## UOptimusGroomStrandsWriteDataInterface::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 26 · prototype

```
FString UOptimusGroomStrandsWriteDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654190)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-654207"></a>

## UOptimusGroomStrandsWriteDataInterface::GetCategory

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 27 · prototype

```
FName UOptimusGroomStrandsWriteDataInterface::GetCategory() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654191)

<a id="sym-654208"></a>

## UOptimusGroomStrandsWriteDataInterface::GetPinDefinitions

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 28 · prototype

```
TArray<FOptimusCDIPinDefinition> UOptimusGroomStrandsWriteDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654192)

<a id="sym-654209"></a>

## UOptimusGroomStrandsWriteDataInterface::GetRequiredComponentClass

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 29 · prototype

```
TSubclassOf<UActorComponent> UOptimusGroomStrandsWriteDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654193)

<a id="sym-654210"></a>

## UOptimusGroomStrandsWriteDataInterface::GetClassName

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 33 · function

```
TCHAR const * UOptimusGroomStrandsWriteDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "GroomStrandsWrite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("GroomStrandsWrite")
```

<a id="sym-654211"></a>

## UOptimusGroomStrandsWriteDataInterface::GetSupportedInputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 34 · prototype

```
void UOptimusGroomStrandsWriteDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654194)

<a id="sym-654212"></a>

## UOptimusGroomStrandsWriteDataInterface::GetSupportedOutputs

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 35 · prototype

```
void UOptimusGroomStrandsWriteDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654195)

<a id="sym-654213"></a>

## UOptimusGroomStrandsWriteDataInterface::GetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 36 · prototype

```
void UOptimusGroomStrandsWriteDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-654214"></a>

## UOptimusGroomStrandsWriteDataInterface::GetShaderVirtualPath

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 37 · prototype

```
TCHAR const * UOptimusGroomStrandsWriteDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654197)

<a id="sym-654215"></a>

## UOptimusGroomStrandsWriteDataInterface::GetShaderHash

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 38 · prototype

```
void UOptimusGroomStrandsWriteDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654198)

<a id="sym-654216"></a>

## UOptimusGroomStrandsWriteDataInterface::GetHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 39 · prototype

```
void UOptimusGroomStrandsWriteDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654199)

<a id="sym-654217"></a>

## UOptimusGroomStrandsWriteDataInterface::CreateDataProvider

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 40 · prototype

```
UComputeDataProvider * UOptimusGroomStrandsWriteDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654200)

<a id="sym-654218"></a>

## UOptimusGroomStrandsWriteDataProvider::GetRenderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 62 · prototype

```
FComputeDataProviderRenderProxy * UOptimusGroomStrandsWriteDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0655.md#sym-654201)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-654219"></a>

## FOptimusGroomStrandsWriteProviderProxy::FOptimusGroomStrandsWriteProviderProxy

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 69 · prototype

```
FOptimusGroomStrandsWriteProviderProxy::FOptimusGroomStrandsWriteProviderProxy(UMeshComponent * MeshComponent,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0655.md#sym-654202)

<a id="sym-654220"></a>

## FOptimusGroomStrandsWriteProviderProxy::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 72 · prototype

```
bool FOptimusGroomStrandsWriteProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654203)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-654221"></a>

## FOptimusGroomStrandsWriteProviderProxy::AllocateResources

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 73 · prototype

```
void FOptimusGroomStrandsWriteProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654204)

<a id="sym-654222"></a>

## FOptimusGroomStrandsWriteProviderProxy::GatherDispatchData

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/DeformerGroomStrandsWrite.h, строка 74 · prototype

```
void FOptimusGroomStrandsWriteProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654205)

<a id="sym-654223"></a>

## FHairStrandsDeformerModule::StartupModule

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/HairStrandsDeformerModule.cpp, строка 15 · prototype

```
void FHairStrandsDeformerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0655.md#sym-654225)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-654224"></a>

## FHairStrandsDeformerModule::ShutdownModule

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/HairStrandsDeformerModule.cpp, строка 16 · prototype

```
void FHairStrandsDeformerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0655.md#sym-654226)

<a id="sym-654225"></a>

## FHairStrandsDeformerModule::StartupModule

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/HairStrandsDeformerModule.cpp, строка 20 · function

```
void FHairStrandsDeformerModule::StartupModule()
```

AST · строки 20–23

```
21 Пустое тело функции.
```

<a id="sym-654226"></a>

## FHairStrandsDeformerModule::ShutdownModule

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/HairStrandsDeformerModule.cpp, строка 25 · function

```
void FHairStrandsDeformerModule::ShutdownModule()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-654227"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/Private/HairStrandsDeformerModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FHairStrandsDeformerModule,HairStrandsDeformer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-654228"></a>

## UAssetDefinition_GroomAsset::GetAssetColor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 53 · function

```
FLinearColor UAssetDefinition_GroomAsset::GetAssetColor() const
```

AST · строки 53–56

```
55 Возвращает FColor::White
```

<a id="sym-654229"></a>

## UAssetDefinition_GroomAsset::LoadThumbnailInfo

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 58 · function

```
UThumbnailInfo * UAssetDefinition_GroomAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

AST · строки 58–61

```
60 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-654230"></a>

## UAssetDefinition_GroomAsset::OpenAssets

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 63 · function

```
EAssetCommandResult UAssetDefinition_GroomAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 63–156

```
66 Перебор — for (UGroomAsset* GroomAsset : OpenArgs.LoadObjects<UGroomAsset>())
68   Если (GroomAsset != nullptr)
70     Если (!GroomAsset->GetOnCreateGroomDataflow().IsBound())
72       Вызывает GroomAsset->GetOnCreateGroomDataflow().AddLambda( [](UGroomAsset* GroomAsset) { if (UE::Groom::BuildGroomDataflowAsset(GroomAsset)) { if (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { // note : we cannot use CloseAllEditorsForAsset for the Dataflow Editor , the persona based editor seem to have an issue with calling this // and will crash if because of an order of destruction issue with the toolkit. the path to solve it is unclear and may be risky // As an alternative let's not reload the dataflow editor and leverage the in place dataflow asset change feature that already exists bool bDataflowEditorAlreadyOpened = false; TArray<IAssetEditorInstance*> EditorInstances = AssetEditorSubsystem->FindEditorsForAssetAndSubObjects(GroomAsset); for (IAssetEditorInstance* EditorInstance : EditorInstances) { if (EditorInstance->GetEditorName() != "DataflowEditor") { EditorInstance->CloseWindow(EAssetEditorCloseReason::CloseAllEditorsForAsset); } else if (!bDataflowEditorAlreadyOpened && EditorInstance->GetEditorName() == "DataflowEditor") { if (FDataflowEditorToolkit* DataflowEditorToolkit = static_cast<FDataflowEditorToolkit*>(EditorInstance)) { DataflowEditorToolkit->OnDataflowAssetChanged(); } bDataflowEditorAlreadyOpened = true; } AssetEditorSubsystem->OnAssetEditorRequestClose().Broadcast(GroomAsset, EAssetEditorCloseReason::CloseAllEditorsForAsset); } if (!bDataflowEditorAlreadyOpened) { // Open a new editor to be able to edit the groom asset with dataflow AssetEditorSubsystem->OpenEditorForAsset(GroomAsset); } } } } )
111     Если (!GroomAsset->GetDataflowSettings().GetDataflowAsset())
113       Объявляет — TSharedRef<FGroomCustomAssetEditorToolkit> NewCustomAssetEditor(new FGroomCustomAssetEditorToolkit());
114       Вызывает NewCustomAssetEditor->InitCustomAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, GroomAsset)
116     Иначе
118       Объявляет — UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
119       Объявляет — UDataflowEditor* const AssetEditor = NewObject<UDataflowEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
120       Вызывает AssetEditor->RegisterToolCategories({"General"})
122       Объявляет — const TSubclassOf<AActor> ActorClass = StaticLoadClass(AActor::StaticClass(), nullptr, TEXT("/HairStrands/BP_PreviewGroom.BP_PreviewGroom_C"), nullptr, LOAD_None, nullptr);
125       Объявляет — UMaterial* HairMaterial = Cast<UMaterial>(StaticLoadObject(UMaterial::StaticClass(),nullptr, TEXT("/HairStrands/Materials/HairDataflowMaterial.HairDataflowMaterial"), nullptr, LOAD_None, nullptr));
128       Записывает в GroomAsset->GetDataflowSettings().GetDataflowAsset()->Material значение HairMaterial
129       Вызывает AssetEditor->Initialize({ GroomAsset}, ActorClass)
131       Объявляет — auto ResetDataflowSimulation = [GroomAsset]() { if (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { TArray<IAssetEditorInstance*> EditorInstances = AssetEditorSubsystem->FindEditorsForAssetAndSubObjects(GroomAsset); for (IAssetEditorInstance* EditorInstance : EditorInstances) { if (EditorInstance->GetEditorName() == "DataflowEditor") { if (FDataflowEditorToolkit* DataflowEditorToolkit = static_cast<FDataflowEditorToolkit*>(EditorInstance)) { DataflowEditorToolkit->ResetDataflowSimulation(); } } } } };
149       Вызывает GroomAsset->GetOnGroomAssetResourcesChanged().AddLambda(ResetDataflowSimulation)
150       Вызывает GroomAsset->GetOnGroomAssetChanged().AddLambda(ResetDataflowSimulation)
155 Возвращает EAssetCommandResult::Handled
```

<a id="sym-654231"></a>

## UAssetDefinition_GroomAsset::OpenAssets::__anonba1f08e40102

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 74 · function

```
UAssetDefinition_GroomAsset::OpenAssets::__anonba1f08e40102(UGroomAsset* GroomAsset)
```

Лямбда AST · строки 74–109

```
73 Захват лямбды — []
75 Если (UE::Groom::BuildGroomDataflowAsset(GroomAsset))
77   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
82     Объявляет — bool bDataflowEditorAlreadyOpened = false;
84     Объявляет — TArray<IAssetEditorInstance*> EditorInstances = AssetEditorSubsystem->FindEditorsForAssetAndSubObjects(GroomAsset);
85     Перебор — for (IAssetEditorInstance* EditorInstance : EditorInstances)
87       Если (EditorInstance->GetEditorName() != "DataflowEditor")
89         Вызывает EditorInstance->CloseWindow(EAssetEditorCloseReason::CloseAllEditorsForAsset)
91       Иначе
91         Если (!bDataflowEditorAlreadyOpened && EditorInstance->GetEditorName() == "DataflowEditor")
93           Если (FDataflowEditorToolkit* DataflowEditorToolkit = static_cast<FDataflowEditorToolkit*>(EditorInstance))
95             Вызывает DataflowEditorToolkit->OnDataflowAssetChanged()
97           Записывает в bDataflowEditorAlreadyOpened значение true
99       Вызывает AssetEditorSubsystem->OnAssetEditorRequestClose().Broadcast(GroomAsset, EAssetEditorCloseReason::CloseAllEditorsForAsset)
102     Если (!bDataflowEditorAlreadyOpened)
105       Вызывает AssetEditorSubsystem->OpenEditorForAsset(GroomAsset)
```

<a id="sym-654232"></a>

## UAssetDefinition_GroomAsset::OpenAssets::__anonba1f08e40202

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 132 · function

```
UAssetDefinition_GroomAsset::OpenAssets::__anonba1f08e40202()
```

Лямбда AST · строки 132–147

```
131 Захват лямбды — [GroomAsset]
133 Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
135   Объявляет — TArray<IAssetEditorInstance*> EditorInstances = AssetEditorSubsystem->FindEditorsForAssetAndSubObjects(GroomAsset);
136   Перебор — for (IAssetEditorInstance* EditorInstance : EditorInstances)
138     Если (EditorInstance->GetEditorName() == "DataflowEditor")
140       Если (FDataflowEditorToolkit* DataflowEditorToolkit = static_cast<FDataflowEditorToolkit*>(EditorInstance))
142         Вызывает DataflowEditorToolkit->ResetDataflowSimulation()
```

<a id="sym-654233"></a>

## UAssetDefinition_GroomAsset::GetResolvedSourceFilePaths

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 158 · function

```
void UAssetDefinition_GroomAsset::GetResolvedSourceFilePaths(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFilePaths) const
```

AST · строки 158–168

```
160 Перебор — for (UObject* Asset : TypeAssets)
162   Объявляет — const UGroomAsset* GroomAsset = CastChecked<UGroomAsset>(Asset);
163   Если (GroomAsset && GroomAsset->AssetImportData)
165     Вызывает GroomAsset->AssetImportData->ExtractFilenames(OutSourceFilePaths)
```

<a id="sym-654234"></a>

## MenuExtension_GroomAsset::CanRebuild

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 175 · function

```
bool MenuExtension_GroomAsset::CanRebuild(const FToolMenuContext & InContext)
```

AST · строки 175–186

```
177 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
178 Перебор — for (UGroomAsset* GroomAsset : CBContext->LoadSelectedObjects<UGroomAsset>())
180   Если (GroomAsset && GroomAsset->IsValid() && GroomAsset->CanRebuildFromDescription())
182     Возвращает true
185 Возвращает false
```

<a id="sym-654235"></a>

## MenuExtension_GroomAsset::ExecuteRebuild

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 188 · function

```
void MenuExtension_GroomAsset::ExecuteRebuild(const FToolMenuContext & InContext)
```

AST · строки 188–257

```
190 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
191 Перебор — for (UGroomAsset* GroomAsset : CBContext->LoadSelectedObjects<UGroomAsset>())
193   Если (GroomAsset && GroomAsset->IsValid() && GroomAsset->CanRebuildFromDescription() && GroomAsset->AssetImportData)
195     Объявляет — UGroomAssetImportData* GroomAssetImportData = Cast<UGroomAssetImportData>(GroomAsset->AssetImportData);
196     Если (GroomAssetImportData && GroomAssetImportData->ImportOptions)
198       Объявляет — FString Filename(GroomAssetImportData->GetFirstFilename());
201       Объявляет — UGroomImportOptions* CurrentOptions = DuplicateObject<UGroomImportOptions>(GroomAssetImportData->ImportOptions, nullptr);
203       Объявляет — const uint32 GroupCount = GroomAsset->GetNumHairGroups();
204       Объявляет — UGroomHairGroupsPreview* GroupsPreview = NewObject<UGroomHairGroupsPreview>();
206       Объявляет — FHairDescription HairDescription = GroomAsset->GetHairDescription();
207       Объявляет — FHairDescriptionGroups HairDescriptionGroups;
208       Вызывает FGroomBuilder::BuildHairDescriptionGroups(HairDescription, HairDescriptionGroups)
210       Цикл — for (uint32 GroupIndex = 0; GroupIndex < GroupCount; GroupIndex++)
212         Объявляет — FGroomHairGroupPreview& OutGroup = GroupsPreview->Groups.AddDefaulted_GetRef();
213         Записывает в OutGroup.GroupIndex значение GroupIndex
214         Записывает в OutGroup.GroupID значение GroomAsset->GetHairGroupsInfo()[GroupIndex].GroupID
215         Записывает в OutGroup.GroupName значение GroomAsset->GetHairGroupsInfo()[GroupIndex].GroupName
216         Записывает в OutGroup.CurveCount значение GroomAsset->GetHairGroupsPlatformData()[GroupIndex].Strands.BulkData.GetNumCurves()
217         Записывает в OutGroup.GuideCount значение GroomAsset->GetHairGroupsPlatformData()[GroupIndex].Guides.BulkData.GetNumCurves()
218         Записывает в OutGroup.Attributes значение HairDescriptionGroups.HairGroups[GroupIndex].GetHairAttributes()
219         Записывает в OutGroup.AttributeFlags значение HairDescriptionGroups.HairGroups[GroupIndex].GetHairAttributeFlags()
220         Записывает в OutGroup.InterpolationSettings значение GroomAsset->GetHairGroupsInterpolation()[GroupIndex]
223       Объявляет — TSharedPtr<SGroomImportOptionsWindow> GroomOptionWindow = SGroomImportOptionsWindow::DisplayRebuildOptions(CurrentOptions, GroupsPreview, nullptr/*GroupsMapping*/, Filename);
225       Если (!GroomOptionWindow->ShouldImport())
227         Переходит к следующей итерации — continue;
231       Объявляет — bool bEnableRigging = false;
232       Цикл — for (uint32 GroupIndex = 0; GroupIndex < GroupCount; ++GroupIndex)
234         Записывает в GroomAsset->GetHairGroupsInterpolation()[GroupIndex] значение GroupsPreview->Groups[GroupIndex].InterpolationSettings
235         Обновляет bEnableRigging операцией |= с GroomAsset->GetHairGroupsInterpolation()[GroupIndex].InterpolationSettings.GuideType == EGroomGuideType::Rigged
238       Объявляет — bool bSucceeded = GroomAsset->CacheDerivedDatas();
239       Если (bSucceeded)
241         Если (bEnableRigging)
243           Вызывает GroomAsset->SetRiggedSkeletalMesh(FGroomDeformerBuilder::CreateSkeletalMesh(GroomAsset))
246         Вызывает CurrentOptions->Rename(nullptr, GroomAssetImportData)
247         Перебор — for (const FGroomHairGroupPreview& GroupPreview : GroupsPreview->Groups)
249           Записывает в CurrentOptions->InterpolationSettings[GroupPreview.GroupIndex] значение GroupPreview.InterpolationSettings
251         Записывает в GroomAssetImportData->ImportOptions значение CurrentOptions
252         Вызывает GroomAsset->MarkPackageDirty()
```

<a id="sym-654236"></a>

## MenuExtension_GroomAsset::CanCreateBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 262 · function

```
bool MenuExtension_GroomAsset::CanCreateBindingAsset(const FToolMenuContext & InContext)
```

AST · строки 262–273

```
264 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
265 Перебор — for (const FAssetData& SelectedAsset : CBContext->SelectedAssets)
267   Если (SelectedAsset.IsValid())
269     Возвращает true
272 Возвращает false
```

<a id="sym-654237"></a>

## MenuExtension_GroomAsset::ExecuteCreateBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 275 · function

```
void MenuExtension_GroomAsset::ExecuteCreateBindingAsset(const FToolMenuContext & InContext)
```

AST · строки 275–352

```
277 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
278 Перебор — for (UGroomAsset* GroomAsset : CBContext->LoadSelectedObjects<UGroomAsset>())
280   Если (GroomAsset && GroomAsset->IsValid())
283     Объявляет — UGroomCreateBindingOptions* CurrentOptions = NewObject<UGroomCreateBindingOptions>();
284     Если (CurrentOptions)
286       Записывает в CurrentOptions->GroomAsset значение GroomAsset
288     Объявляет — TSharedPtr<SGroomCreateBindingOptionsWindow> GroomOptionWindow = SGroomCreateBindingOptionsWindow::DisplayCreateBindingOptions(CurrentOptions);
290     Если (!GroomOptionWindow->ShouldCreate())
292       Переходит к следующей итерации — continue;
294     Иначе
294       Если (CurrentOptions && ((CurrentOptions->GroomBindingType == EGroomBindingMeshType::SkeletalMesh && CurrentOptions->TargetSkeletalMesh) || (CurrentOptions->GroomBindingType == EGroomBindingMeshType::GeometryCache && CurrentOptions->TargetGeometryCache)))
298         Вызывает GroomAsset->ConditionalPostLoad()
300         Объявляет — UGroomBindingAsset* BindingAsset = nullptr;
301         Если (CurrentOptions->GroomBindingType == EGroomBindingMeshType::SkeletalMesh)
303           Вызывает CurrentOptions->TargetSkeletalMesh->ConditionalPostLoad()
304           Если (CurrentOptions->SourceSkeletalMesh)
306             Вызывает CurrentOptions->SourceSkeletalMesh->ConditionalPostLoad()
308           Записывает в BindingAsset значение FHairStrandsCore::CreateGroomBindingAsset(CurrentOptions->GroomBindingType, GroomAsset, CurrentOptions->SourceSkeletalMesh, CurrentOptions->TargetSkeletalMesh, CurrentOptions->NumInterpolationPoints, CurrentOptions->MatchingSection, CurrentOptions->TargetBindingAttribute)
310         Иначе
312           Вызывает CurrentOptions->TargetGeometryCache->ConditionalPostLoad()
313           Если (CurrentOptions->SourceGeometryCache)
315             Вызывает CurrentOptions->SourceGeometryCache->ConditionalPostLoad()
317           Записывает в BindingAsset значение FHairStrandsCore::CreateGroomBindingAsset(CurrentOptions->GroomBindingType, GroomAsset, CurrentOptions->SourceGeometryCache, CurrentOptions->TargetGeometryCache, CurrentOptions->NumInterpolationPoints, CurrentOptions->MatchingSection, CurrentOptions->TargetBindingAttribute)
320         Если (BindingAsset)
322           Вызывает BindingAsset->Build()
323           Ветка препроцессора — #if WITH_EDITOR
324             Вызывает FAssetCompilingManager::Get().FinishCompilationForObjects({BindingAsset})
326           Если (BindingAsset->IsValid())
328             Объявляет — TArray<UObject*> CreatedObjects;
329             Вызывает CreatedObjects.Add(BindingAsset)
331             Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
332             Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(CreatedObjects)
333             Ветка препроцессора — #if WITH_EDITOR
334               Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(CreatedObjects)
337           Иначе
339             Объявляет — FNotificationInfo Info(LOCTEXT("FailedToCreateBinding", "Failed to create groom binding. See Output Log for details"));
340             Записывает в Info.ExpireDuration значение 5.0f
341             Вызывает FSlateNotificationManager::Get().AddNotification(Info)
343             Если (ObjectTools::DeleteSingleObject(BindingAsset))
345               Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-654238"></a>

## MenuExtension_GroomAsset::CanCreateFollicleTexture

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 357 · function

```
bool MenuExtension_GroomAsset::CanCreateFollicleTexture(const FToolMenuContext & InContext)
```

AST · строки 357–368

```
359 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
360 Перебор — for (const FAssetData& SelectedAsset : CBContext->SelectedAssets)
362   Если (SelectedAsset.IsValid())
364     Возвращает true
367 Возвращает false
```

<a id="sym-654239"></a>

## MenuExtension_GroomAsset::ExecuteCreateFollicleTexture

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 370 · function

```
void MenuExtension_GroomAsset::ExecuteCreateFollicleTexture(const FToolMenuContext & InContext)
```

AST · строки 370–430

```
372 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
373 Объявляет — TArray<UGroomAsset*> GroomAssets = CBContext->LoadSelectedObjects<UGroomAsset>();
374 Если (GroomAssets.Num() == 0)
376   Завершает вызов без значения
380 Объявляет — UGroomCreateFollicleMaskOptions* CurrentOptions = NewObject<UGroomCreateFollicleMaskOptions>();
381 Если (!CurrentOptions)
383   Завершает вызов без значения
386 Перебор — for (UGroomAsset* GroomAsset : GroomAssets)
388   Если (GroomAsset && GroomAsset->IsValid())
390     Объявляет — FFollicleMaskOptions& Items = CurrentOptions->Grooms.AddDefaulted_GetRef();
390     Операция — ;
391     Записывает в Items.Groom значение GroomAsset
392     Записывает в Items.Channel значение EFollicleMaskChannel::R
396 Если (CurrentOptions->Grooms.Num() == 0)
398   Завершает вызов без значения
401 Объявляет — TSharedPtr<SGroomCreateFollicleMaskOptionsWindow> GroomOptionWindow = SGroomCreateFollicleMaskOptionsWindow::DisplayCreateFollicleMaskOptions(CurrentOptions);
403 Если (!GroomOptionWindow->ShouldCreate())
405   Завершает вызов без значения
407 Иначе
409   Объявляет — TArray<FFollicleInfo> Infos;
410   Перебор — for (FFollicleMaskOptions& Option : CurrentOptions->Grooms)
412     Если (Option.Groom)
414       Вызывает Option.Groom->ConditionalPostLoad()
416       Объявляет — FFollicleInfo& Info = Infos.AddDefaulted_GetRef();
417       Записывает в Info.GroomAsset значение Option.Groom
418       Записывает в Info.Channel значение FFollicleInfo::EChannel(uint8(Option.Channel))
419       Записывает в Info.KernelSizeInPixels значение FMath::Max(2, CurrentOptions->RootRadius)
423   Объявляет — const uint32 Resolution = FMath::RoundUpToPowerOfTwo(CurrentOptions->Resolution);
424   Объявляет — UTexture2D* FollicleTexture = FGroomTextureBuilder::CreateGroomFollicleMaskTexture(CurrentOptions->Grooms[0].Groom, Resolution);
425   Если (FollicleTexture)
427     Вызывает FGroomTextureBuilder::BuildFollicleTexture(Infos, FollicleTexture, false)
```

<a id="sym-654240"></a>

## MenuExtension_GroomAsset::CanCreateStrandsTextures

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 435 · function

```
bool MenuExtension_GroomAsset::CanCreateStrandsTextures(const FToolMenuContext & InContext)
```

AST · строки 435–446

```
437 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
438 Перебор — for (const FAssetData& SelectedAsset : CBContext->SelectedAssets)
440   Если (SelectedAsset.IsValid())
442     Возвращает true
445 Возвращает false
```

<a id="sym-654241"></a>

## MenuExtension_GroomAsset::ExecuteCreateStrandsTextures

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 448 · function

```
void MenuExtension_GroomAsset::ExecuteCreateStrandsTextures(const FToolMenuContext & InContext)
```

AST · строки 448–587

```
450 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
451 Объявляет — TArray<UGroomAsset*> GroomAssets = CBContext->LoadSelectedObjects<UGroomAsset>();
452 Если (GroomAssets.Num() == 0)
454   Завершает вызов без значения
458 Перебор — for (UGroomAsset* GroomAsset : GroomAssets)
460   Если (GroomAsset && GroomAsset->IsValid())
462     Объявляет — UGroomCreateStrandsTexturesOptions* CurrentOptions = nullptr;
463     Объявляет — UGroomAssetImportData* GroomAssetImportData = Cast<UGroomAssetImportData>(GroomAsset->AssetImportData);
464     Если (GroomAssetImportData)
467       Если (GroomAssetImportData->HairStrandsTexturesOptions)
469         Записывает в CurrentOptions значение DuplicateObject<UGroomCreateStrandsTexturesOptions>(GroomAssetImportData->HairStrandsTexturesOptions, nullptr)
472     Иначе
475       Записывает в GroomAssetImportData значение NewObject<UGroomAssetImportData>()
476       Вызывает GroomAssetImportData->Rename(nullptr, GroomAsset)
477       Записывает в GroomAssetImportData->SourceData значение GroomAsset->AssetImportData->SourceData
480       Объявляет — const uint32 GroupCount = GroomAsset->GetNumHairGroups();
481       Записывает в GroomAssetImportData->ImportOptions значение NewObject<UGroomImportOptions>()
482       Вызывает GroomAssetImportData->ImportOptions->Rename(nullptr, GroomAssetImportData)
483       Вызывает GroomAssetImportData->ImportOptions->InterpolationSettings.SetNum(GroupCount)
484       Цикл — for (uint32 GroupIndex = 0; GroupIndex < GroupCount; ++GroupIndex)
486         Записывает в GroomAssetImportData->ImportOptions->InterpolationSettings[GroupIndex] значение GroomAsset->GetHairGroupsInterpolation()[GroupIndex]
490     Если (CurrentOptions == nullptr)
492       Записывает в CurrentOptions значение NewObject<UGroomCreateStrandsTexturesOptions>()
495     Объявляет — TSharedPtr<SGroomCreateStrandsTexturesOptionsWindow> GroomOptionWindow = SGroomCreateStrandsTexturesOptionsWindow::DisplayCreateStrandsTexturesOptions(CurrentOptions);
496     Если (!GroomOptionWindow->ShouldCreate())
498       Завершает вызов без значения
500     Иначе
502       Вызывает GroomAsset->ConditionalPostLoad()
505       Если (!GroomAsset->HasDebugData())
507         Вызывает GroomAsset->CreateDebugData()
510       Объявляет — float SignDirection = 1;
511       Объявляет — float MaxDistance = CurrentOptions->TraceDistance;
512       Выбор ветви — switch (CurrentOptions->TraceType)
514         Ветка EStrandsTexturesTraceType::TraceOuside
514           Записывает в SignDirection значение 1
514           Выходит из ближайшего цикла или switch — break;
515         Ветка EStrandsTexturesTraceType::TraceInside
515           Записывает в SignDirection значение -1
515           Выходит из ближайшего цикла или switch — break;
516         Ветка EStrandsTexturesTraceType::TraceBidirectional
516           Записывает в SignDirection значение 0
516           Обновляет MaxDistance операцией *= с 2
516           Выходит из ближайшего цикла или switch — break;
519       Объявляет — UStaticMesh* StaticMesh = nullptr;
520       Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
521       Выбор ветви — switch (CurrentOptions->MeshType)
523         Ветка EStrandsTexturesMeshType::Static
523           Записывает в StaticMesh значение CurrentOptions->StaticMesh
523           Выходит из ближайшего цикла или switch — break;
524         Ветка EStrandsTexturesMeshType::Skeletal
524           Записывает в SkeletalMesh значение CurrentOptions->SkeletalMesh
524           Выходит из ближайшего цикла или switch — break;
526       Если (SkeletalMesh == nullptr && StaticMesh == nullptr)
528         Завершает вызов без значения
531       Объявляет — FStrandsTexturesInfo Info;
532       Записывает в Info.Layout значение CurrentOptions->Layout
533       Записывает в Info.GroomAsset значение GroomAsset
534       Записывает в Info.TracingDirection значение SignDirection
535       Записывает в Info.MaxTracingDistance значение MaxDistance
536       Записывает в Info.Resolution значение FMath::RoundUpToPowerOfTwo(FMath::Max(256, CurrentOptions->Resolution))
537       Записывает в Info.LODIndex значение FMath::Max(0, CurrentOptions->LODIndex)
538       Записывает в Info.SectionIndex значение FMath::Max(0, CurrentOptions->SectionIndex)
539       Записывает в Info.UVChannelIndex значение FMath::Max(0, CurrentOptions->UVChannelIndex)
540       Записывает в Info.SkeletalMesh значение SkeletalMesh
541       Записывает в Info.StaticMesh значение StaticMesh
542       Записывает в Info.Dilation значение FMath::Clamp(CurrentOptions->Dilation, 0, 64)
543       Если (CurrentOptions->GroupIndex.Num())
545         Записывает в Info.GroupIndices значение CurrentOptions->GroupIndex
547       Иначе
549         Цикл — for (int32 GroupIndex = 0; GroupIndex < GroomAsset->GetNumHairGroups(); ++GroupIndex)
551           Вызывает Info.GroupIndices.Add(GroupIndex)
555       Объявляет — FStrandsTexturesOutput Output;
556       Объявляет — const uint32 TextureCount = GetHairTextureLayoutTextureCount(Info.Layout);
557       Если (CurrentOptions->GeneratedTextures.Num() != TextureCount)
559         Записывает в Output значение FGroomTextureBuilder::CreateGroomStrandsTexturesTexture(GroomAsset, Info.Resolution, Info.Layout)
560         Записывает в CurrentOptions->GeneratedTextures значение Output.Textures
562       Иначе
564         Записывает в Output.Textures значение CurrentOptions->GeneratedTextures
567       Если (Output.IsValid())
569         Вызывает FGroomTextureBuilder::BuildStrandsTextures(Info, Output)
572         Если (GroomAssetImportData)
574           Если (!GroomAssetImportData->HairStrandsTexturesOptions || GroomAssetImportData->HairStrandsTexturesOptions != CurrentOptions)
577             Вызывает CurrentOptions->Rename(nullptr, GroomAssetImportData)
578             Записывает в GroomAssetImportData->HairStrandsTexturesOptions значение CurrentOptions
579             Записывает в GroomAsset->AssetImportData значение GroomAssetImportData
580             Вызывает GroomAsset->MarkPackageDirty()
```

<a id="sym-654242"></a>

## MenuExtension_GroomAsset::__anonba1f08e40302

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 592 · function

```
MenuExtension_GroomAsset::__anonba1f08e40302
```

Лямбда AST · строки 592–646

```
592 Захват лямбды — []
593 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UGroomAsset::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("RebuildGroomAsset", "Rebuild Groom Asset"); const TAttribute<FText> ToolTip = LOCTEXT("RebuildGroomTooltip", "Rebuild the groom with new build settings"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteRebuild); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanRebuild); InSection.AddMenuEntry("GroomAsset_RebuildGroom", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("CreateBindingAsset", "Create Binding Asset"); const TAttribute<FText> ToolTip = LOCTEXT("CreateBindingAssetTooltip", "Create a binding asset between a skeletal mesh and a groom asset"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateBindingAsset); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanCreateBindingAsset); InSection.AddMenuEntry("GroomAsset_CreateBindingAsset", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("CreateFollicleTexture", "Create Follicle Texture"); const TAttribute<FText> ToolTip = LOCTEXT("CreateFollicleTextureTooltip", "Create a follicle texture for the selected groom assets"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateFollicleTexture); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanCreateFollicleTexture); InSection.AddMenuEntry("GroomAsset_CreateFollicleTexture", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("CreateStrandsTextures", "Create Strands Textures"); const TAttribute<FText> ToolTip = LOCTEXT("CreateStrandsTexturesTooltip", "Create projected strands textures onto meshes"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateStrandsTextures); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanCreateStrandsTextures); InSection.AddMenuEntry("GroomAsset_CreateStrandsTextures", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-654243"></a>

## MenuExtension_GroomAsset::__anonba1f08e40302::__anonba1f08e40402

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 594 · function

```
MenuExtension_GroomAsset::__anonba1f08e40302::__anonba1f08e40402()
```

Лямбда AST · строки 594–645

```
593 Захват лямбды — []
595 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
596 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UGroomAsset::StaticClass());
598 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
599 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("RebuildGroomAsset", "Rebuild Groom Asset"); const TAttribute<FText> ToolTip = LOCTEXT("RebuildGroomTooltip", "Rebuild the groom with new build settings"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteRebuild); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanRebuild); InSection.AddMenuEntry("GroomAsset_RebuildGroom", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("CreateBindingAsset", "Create Binding Asset"); const TAttribute<FText> ToolTip = LOCTEXT("CreateBindingAssetTooltip", "Create a binding asset between a skeletal mesh and a groom asset"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateBindingAsset); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanCreateBindingAsset); InSection.AddMenuEntry("GroomAsset_CreateBindingAsset", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("CreateFollicleTexture", "Create Follicle Texture"); const TAttribute<FText> ToolTip = LOCTEXT("CreateFollicleTextureTooltip", "Create a follicle texture for the selected groom assets"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateFollicleTexture); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanCreateFollicleTexture); InSection.AddMenuEntry("GroomAsset_CreateFollicleTexture", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("CreateStrandsTextures", "Create Strands Textures"); const TAttribute<FText> ToolTip = LOCTEXT("CreateStrandsTexturesTooltip", "Create projected strands textures onto meshes"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateStrandsTextures); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanCreateStrandsTextures); InSection.AddMenuEntry("GroomAsset_CreateStrandsTextures", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-654244"></a>

## MenuExtension_GroomAsset::__anonba1f08e40302::__anonba1f08e40402::__anonba1f08e40502

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActions.cpp, строка 600 · function

```
MenuExtension_GroomAsset::__anonba1f08e40302::__anonba1f08e40402::__anonba1f08e40502(FToolMenuSection& InSection)
```

Лямбда AST · строки 600–644

```
599 Захват лямбды — []
602 Объявляет — const TAttribute<FText> Label = LOCTEXT("RebuildGroomAsset", "Rebuild Groom Asset");
603 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("RebuildGroomTooltip", "Rebuild the groom with new build settings");
604 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions");
606 Объявляет — FToolUIAction UIAction;
607 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteRebuild)
608 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanRebuild)
609 Вызывает InSection.AddMenuEntry("GroomAsset_RebuildGroom", Label, ToolTip, Icon, UIAction)
613 Объявляет — const TAttribute<FText> Label = LOCTEXT("CreateBindingAsset", "Create Binding Asset");
614 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("CreateBindingAssetTooltip", "Create a binding asset between a skeletal mesh and a groom asset");
615 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions");
617 Объявляет — FToolUIAction UIAction;
618 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateBindingAsset)
619 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanCreateBindingAsset)
620 Вызывает InSection.AddMenuEntry("GroomAsset_CreateBindingAsset", Label, ToolTip, Icon, UIAction)
624 Объявляет — const TAttribute<FText> Label = LOCTEXT("CreateFollicleTexture", "Create Follicle Texture");
625 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("CreateFollicleTextureTooltip", "Create a follicle texture for the selected groom assets");
626 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions");
628 Объявляет — FToolUIAction UIAction;
629 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateFollicleTexture)
630 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanCreateFollicleTexture)
631 Вызывает InSection.AddMenuEntry("GroomAsset_CreateFollicleTexture", Label, ToolTip, Icon, UIAction)
635 Объявляет — const TAttribute<FText> Label = LOCTEXT("CreateStrandsTextures", "Create Strands Textures");
636 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("CreateStrandsTexturesTooltip", "Create projected strands textures onto meshes");
637 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions");
639 Объявляет — FToolUIAction UIAction;
640 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateStrandsTextures)
641 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanCreateStrandsTextures)
642 Вызывает InSection.AddMenuEntry("GroomAsset_CreateStrandsTextures", Label, ToolTip, Icon, UIAction)
```

<a id="sym-654245"></a>

## UGroomActorFactory::UGroomActorFactory

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActorFactory.cpp, строка 12 · function

```
UGroomActorFactory::UGroomActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в DisplayName значение LOCTEXT("DefaultName", "Groom")
16 Записывает в NewActorClass значение AGroomActor::StaticClass()
17 Записывает в bUseSurfaceOrientation значение false
18 Записывает в bShowInEditorQuickMenu значение true
```

<a id="sym-654246"></a>

## UGroomActorFactory::CanCreateActorFrom

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActorFactory.cpp, строка 21 · function

```
bool UGroomActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 21–30

```
23 Если ( !AssetData.IsValid() || !AssetData.IsInstanceOf( UGroomAsset::StaticClass() ) )
25   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoGroomAsset", "A valid groom asset must be specified.")
26   Возвращает false
29 Возвращает true
```

<a id="sym-654247"></a>

## UGroomActorFactory::PostSpawnActor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActorFactory.cpp, строка 32 · function

```
void UGroomActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 32–47

```
34 Вызывает Super::PostSpawnActor(Asset, NewActor)
36 Объявляет — UGroomAsset* GroomAsset = CastChecked<UGroomAsset>(Asset);
39 Объявляет — AGroomActor* GroomActor = CastChecked<AGroomActor>( NewActor );
40 Объявляет — UGroomComponent* GroomComponent = GroomActor->GetGroomComponent();
41 Вызывает check(GroomComponent)
43 Вызывает GroomComponent->UnregisterComponent()
44 Вызывает GroomComponent->SetGroomAsset(GroomAsset)
45 Вызывает GroomComponent->PostLoad()
46 Вызывает GroomComponent->RegisterComponent()
```

<a id="sym-654248"></a>

## UGroomActorFactory::GetAssetFromActorInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActorFactory.cpp, строка 49 · function

```
UObject * UGroomActorFactory::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 49–56

```
51 Вызывает check(Instance->IsA(NewActorClass))
52 Объявляет — AGroomActor* SMA = CastChecked<AGroomActor>(Instance);
54 Вызывает check(SMA->GetGroomComponent())
55 Возвращает SMA->GetGroomComponent()->GroomAsset
```

<a id="sym-654249"></a>

## UGroomActorFactory::AlignObjectToSurfaceNormal

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomActorFactory.cpp, строка 58 · function

```
FQuat UGroomActorFactory::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

AST · строки 58–61

```
60 Возвращает FindActorAlignmentRotation(ActorRotation, FVector(0.f, 0.f, 1.f), InSurfaceNormal)
```

<a id="sym-654250"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 71 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGroomAssetDetails,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-654251"></a>

## GetHairAttributeLocText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 73 · prototype

```
FText GetHairAttributeLocText(EHairAttribute In,uint32 InFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-654252"></a>

## MakeHairStrandsAttributeInfoGrid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 77 · function

```
TSharedRef<SUniformGridPanel> MakeHairStrandsAttributeInfoGrid(const FSlateFontInfo & DetailFontInfo,const uint32 InAttributes,const uint32 InAttributeFlags)
```

AST · строки 77–101

```
79 Объявляет — TSharedRef<SUniformGridPanel> Grid = SNew(SUniformGridPanel).SlotPadding(2.0f);
81 Объявляет — const FLinearColor AttributeColor = FLinearColor(FColor::Yellow);
83 Объявляет — uint32 SlotIndex = 0;
84 Цикл — for (uint32 AttributeIt = 0, AttributeCount = uint32(EHairAttribute::Count); AttributeIt<AttributeCount; ++AttributeIt)
86   Объявляет — const EHairAttribute Attribute = (EHairAttribute)AttributeIt;
87   Если (HasHairAttribute(InAttributes, Attribute))
89     Операция — Grid->AddSlot(0, SlotIndex++) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .ColorAndOpacity(AttributeColor) .Text(GetHairAttributeLocText(Attribute, InAttributeFlags)) ]
100 Возвращает Grid
```

<a id="sym-654253"></a>

## MakeHairStrandsCurveInfoGrid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 105 · function

```
TSharedRef<SUniformGridPanel> MakeHairStrandsCurveInfoGrid(const FSlateFontInfo & DetailFontInfo,const FHairStrandsBulkData::FHeader & InHeader)
```

AST · строки 105–170

```
107 Объявляет — TSharedRef<SUniformGridPanel> Grid = SNew(SUniformGridPanel).SlotPadding(2.0f);
110 Операция — Grid->AddSlot(0, 1) // x, y .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_CPPerCurve", "Pt/Curve")) ]
117 Операция — Grid->AddSlot(1, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_MinCPPerCurveText", "Min")) ]
124 Операция — Grid->AddSlot(2, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_MaxCPPerCurveText", "Max")) ]
131 Операция — Grid->AddSlot(3, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_AvgCPPerCurveText", "Avg")) ]
140 Операция — Grid->AddSlot(0, 2) // x, y .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText()) ]
147 Операция — Grid->AddSlot(1, 2) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(InHeader.MinPointPerCurve)) ]
154 Операция — Grid->AddSlot(2, 2) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(InHeader.MaxPointPerCurve)) ]
161 Операция — Grid->AddSlot(3, 2) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(InHeader.AvgPointPerCurve)) ]
169 Возвращает Grid
```

<a id="sym-654254"></a>

## AddHairStrandsCurveWarning

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 172 · function

```
void AddHairStrandsCurveWarning(IDetailChildrenBuilder & ChildrenBuilder,const FSlateFontInfo & DetailFontInfo,const FHairStrandsBulkData::FHeader & InHeader)
```

AST · строки 172–200

```
175 Объявляет — const FLinearColor ErrorColor = FLinearColor(FColor::Red);
176 Если (InHeader.Flags & uint32(FHairStrandsBulkData::DataFlags_HasTrimmedCurve))
178   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairStrandsCurveWarning_Curve", "HairStrandsCurveWarning")) .ValueContent() .HAlign(HAlign_Fill) [ SNew(STextBlock) .Font(DetailFontInfo) .ColorAndOpacity(ErrorColor) .Text(LOCTEXT("HairInfo_TrimmedCurve", "Group has > 4M curves")) ]
188 Если (InHeader.Flags & uint32(FHairStrandsBulkData::DataFlags_HasTrimmedPoint))
190   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairStrandsCurveWarning_Point", "HairStrandsPointWarning")) .ValueContent() .HAlign(HAlign_Fill) [ SNew(STextBlock) .Font(DetailFontInfo) .ColorAndOpacity(ErrorColor) .Text(LOCTEXT("HairInfo_TrimmedPoint", "Group has curve with >255 points.")) ]
```

<a id="sym-654255"></a>

## MakeHairStrandsLODInfoGrid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 204 · function

```
TSharedRef<SUniformGridPanel> MakeHairStrandsLODInfoGrid(const FSlateFontInfo & DetailFontInfo,const FHairLODInfo & LODInfo)
```

AST · строки 204–242

```
206 Объявляет — TSharedRef<SUniformGridPanel> Grid = SNew(SUniformGridPanel).SlotPadding(2.0f);
209 Операция — Grid->AddSlot(1, 0) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_CurveLOD", "Curves")) ]
217 Операция — Grid->AddSlot(2, 0) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_PointLOD", "Points")) ]
226 Операция — Grid->AddSlot(1, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(LODInfo.CurveCount)) ]
233 Операция — Grid->AddSlot(2, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(LODInfo.PointCount)) ]
241 Возвращает Grid
```

<a id="sym-654256"></a>

## MakeHairStrandsInfoGrid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 246 · function

```
TSharedRef<SUniformGridPanel> MakeHairStrandsInfoGrid(const FSlateFontInfo & DetailFontInfo,FHairGroupInfoWithVisibility & CurrentAsset,float MaxRadius)
```

AST · строки 246–337

```
248 Объявляет — TSharedRef<SUniformGridPanel> Grid = SNew(SUniformGridPanel).SlotPadding(2.0f);
251 Операция — Grid->AddSlot(1, 0) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_Curves", "Curves")) ]
259 Операция — Grid->AddSlot(2, 0) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_Points", "Points")) ]
268 Операция — Grid->AddSlot(0, 1) // x, y .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_Strands", "Strands")) ]
275 Операция — Grid->AddSlot(1, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(CurrentAsset.NumCurves)) ]
282 Операция — Grid->AddSlot(2, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(CurrentAsset.NumCurveVertices)) ]
291 Операция — Grid->AddSlot(0, 2) // x, y .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_Guides", "Guides")) ]
298 Операция — Grid->AddSlot(1, 2) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(CurrentAsset.NumGuides)) ]
305 Операция — Grid->AddSlot(2, 2) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(CurrentAsset.NumGuideVertices)) ]
314 Операция — Grid->AddSlot(0, 3) // x, y .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_Width", "Max. Width")) ]
321 Операция — Grid->AddSlot(1, 3) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText()) ]
328 Операция — Grid->AddSlot(2, 3) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(MaxRadius*2.0f)) ]
336 Возвращает Grid
```

<a id="sym-654257"></a>

## MakeHairCardsInfoGrid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 342 · function

```
TSharedRef<SUniformGridPanel> MakeHairCardsInfoGrid(const FSlateFontInfo & DetailFontInfo,FHairGroupCardsInfo & CardsInfo)
```

AST · строки 342–380

```
344 Объявляет — TSharedRef<SUniformGridPanel> Grid = SNew(SUniformGridPanel).SlotPadding(2.0f);
347 Операция — Grid->AddSlot(0, 0) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairCardsInfo_Curves", "Cards")) ]
355 Операция — Grid->AddSlot(1, 0) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairCardsInfo_Vertices", "Vertices")) ]
364 Операция — Grid->AddSlot(0, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(CardsInfo.NumCards)) ]
371 Операция — Grid->AddSlot(1, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(CardsInfo.NumCardVertices)) ]
379 Возвращает Grid
```

<a id="sym-654258"></a>

## IsValidLODGroup

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 385 · function

```
bool IsValidLODGroup(UGroomAsset * InAsset,int32 InGroupIndex,int32 InLODIndex)
```

AST · строки 385–388

```
387 Возвращает InAsset->GetHairGroupsLOD().IsValidIndex(InGroupIndex) && InAsset->GetHairGroupsLOD()[InGroupIndex].LODs.IsValidIndex(InLODIndex)
```

<a id="sym-654259"></a>

## CopyLODToJson

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 390 · function

```
void CopyLODToJson(UGroomAsset * InAsset,int32 InGroupIndex,int32 InLODIndex,TSharedRef<FJsonObject> OutRootJsonObject)
```

AST · строки 390–396

```
392 Если (IsValidLODGroup(InAsset, InGroupIndex, InLODIndex))
394   Вызывает FJsonObjectConverter::UStructToJsonObject(FHairLODSettings::StaticStruct(), &InAsset->GetHairGroupsLOD()[InGroupIndex].LODs[InLODIndex], OutRootJsonObject, 0, 0)
```

<a id="sym-654260"></a>

## PasteLODFromJson

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 398 · function

```
void PasteLODFromJson(UGroomAsset * InAsset,int32 InGroupIndex,int32 InLODIndex,TSharedRef<FJsonObject> InRootJsonObject)
```

AST · строки 398–404

```
400 Если (IsValidLODGroup(InAsset, InGroupIndex, InLODIndex))
402   Вызывает FJsonObjectConverter::JsonObjectToUStruct(InRootJsonObject, FHairLODSettings::StaticStruct(), &InAsset->GetHairGroupsLOD()[InGroupIndex].LODs[InLODIndex], 0, 0)
```

<a id="sym-654261"></a>

## FGroomRenderingDetails::OnCopyLODItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 406 · function

```
void FGroomRenderingDetails::OnCopyLODItem(int32 InGroupIndex,int32 InLODIndex)
```

AST · строки 406–423

```
408 Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
410 Вызывает CopyLODToJson(GroomAsset, InGroupIndex, InLODIndex, RootJsonObject)
412 Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
413 Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
415 Объявляет — FString CopyStr;
416 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
417 Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
419 Если (!CopyStr.IsEmpty())
421   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-654262"></a>

## FGroomRenderingDetails::OnCanCopyLODItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 425 · function

```
bool FGroomRenderingDetails::OnCanCopyLODItem(int32 InGroupIndex,int32 InLODIndex) const
```

Возвращает результат IsValidLODGroup с аргументами GroomAsset, InGroupIndex, InLODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает IsValidLODGroup(GroomAsset, InGroupIndex, InLODIndex)
```

<a id="sym-654263"></a>

## FGroomRenderingDetails::OnPasteLODItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 430 · function

```
void FGroomRenderingDetails::OnPasteLODItem(int32 InGroupIndex,int32 InLODIndex)
```

AST · строки 430–453

```
432 Объявляет — FString PastedText;
433 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
435 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
436 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
437 Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
439 Если (RootJsonObject.IsValid())
441   Объявляет — FProperty* Property = FHairGroupsLOD::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FHairGroupsLOD, LODs));
442   Если (Property)
444     Вызывает GroomAsset->PreEditChange(Property)
446     Объявляет — FScopedTransaction Transaction(LOCTEXT("GroomAssetChangedPasteLOD", "GroomAsset editor: Pasted LOD"));
447     Вызывает GroomAsset->Modify()
448     Вызывает PasteLODFromJson(GroomAsset, InGroupIndex, InLODIndex, RootJsonObject.ToSharedRef())
450     Вызывает CallPostEditChange(Property)
```

<a id="sym-654264"></a>

## IsValidGroup

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 458 · function

```
bool IsValidGroup(UGroomAsset * InAsset,int32 InIndex,EMaterialPanelType InType)
```

AST · строки 458–471

```
460 Выбор ветви — switch (InType)
462   Ветка EMaterialPanelType::Strands
462     Возвращает InAsset->GetHairGroupsRendering().IsValidIndex(InIndex)
463   Ветка EMaterialPanelType::Cards
463     Возвращает InAsset->GetHairGroupsCards().IsValidIndex(InIndex)
464   Ветка EMaterialPanelType::Meshes
464     Возвращает InAsset->GetHairGroupsMeshes().IsValidIndex(InIndex)
465   Ветка EMaterialPanelType::Physics
465     Возвращает InAsset->GetHairGroupsPhysics().IsValidIndex(InIndex)
466   Ветка EMaterialPanelType::Interpolation
466     Возвращает InAsset->GetHairGroupsInterpolation().IsValidIndex(InIndex)
467   Ветка EMaterialPanelType::LODs
467     Возвращает InAsset->GetHairGroupsLOD().IsValidIndex(InIndex)
469 Возвращает false
```

<a id="sym-654265"></a>

## CopyGroupToJson

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 472 · function

```
void CopyGroupToJson(UGroomAsset * InAsset,int32 InIndex,EMaterialPanelType InType,TSharedRef<FJsonObject> OutRootJsonObject)
```

AST · строки 472–485

```
474 Если (!IsValidGroup(InAsset, InIndex, InType))
474   Завершает вызов без значения
476 Выбор ветви — switch (InType)
478   Ветка EMaterialPanelType::Strands
478     Вызывает FJsonObjectConverter::UStructToJsonObject(FHairGroupsRendering::StaticStruct(), &InAsset->GetHairGroupsRendering()[InIndex], OutRootJsonObject, 0, 0)
478     Выходит из ближайшего цикла или switch — break;
479   Ветка EMaterialPanelType::Cards
479     Вызывает FJsonObjectConverter::UStructToJsonObject(FHairGroupsCardsSourceDescription::StaticStruct(), &InAsset->GetHairGroupsCards()[InIndex], OutRootJsonObject, 0, 0)
479     Выходит из ближайшего цикла или switch — break;
480   Ветка EMaterialPanelType::Meshes
480     Вызывает FJsonObjectConverter::UStructToJsonObject(FHairGroupsMeshesSourceDescription::StaticStruct(), &InAsset->GetHairGroupsMeshes()[InIndex], OutRootJsonObject, 0, 0)
480     Выходит из ближайшего цикла или switch — break;
481   Ветка EMaterialPanelType::Physics
481     Вызывает FJsonObjectConverter::UStructToJsonObject(FHairGroupsPhysics::StaticStruct(), &InAsset->GetHairGroupsPhysics()[InIndex], OutRootJsonObject, 0, 0)
481     Выходит из ближайшего цикла или switch — break;
482   Ветка EMaterialPanelType::Interpolation
482     Вызывает FJsonObjectConverter::UStructToJsonObject(FHairGroupsInterpolation::StaticStruct(), &InAsset->GetHairGroupsInterpolation()[InIndex], OutRootJsonObject, 0, 0)
482     Выходит из ближайшего цикла или switch — break;
483   Ветка EMaterialPanelType::LODs
483     Вызывает FJsonObjectConverter::UStructToJsonObject(FHairGroupsLOD::StaticStruct(), &InAsset->GetHairGroupsLOD()[InIndex], OutRootJsonObject, 0, 0)
483     Выходит из ближайшего цикла или switch — break;
484 Операция — ;
```

<a id="sym-654266"></a>

## PasteGroupFromJson

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 487 · function

```
void PasteGroupFromJson(UGroomAsset * InAsset,int32 InIndex,EMaterialPanelType InType,TSharedRef<FJsonObject> InRootJsonObject)
```

AST · строки 487–500

```
489 Если (!IsValidGroup(InAsset, InIndex, InType))
489   Завершает вызов без значения
491 Выбор ветви — switch (InType)
493   Ветка EMaterialPanelType::Strands
493     Вызывает FJsonObjectConverter::JsonObjectToUStruct(InRootJsonObject, FHairGroupsRendering::StaticStruct(), &InAsset->GetHairGroupsRendering()[InIndex], 0, 0)
493     Выходит из ближайшего цикла или switch — break;
494   Ветка EMaterialPanelType::Cards
494     Вызывает FJsonObjectConverter::JsonObjectToUStruct(InRootJsonObject, FHairGroupsCardsSourceDescription::StaticStruct(), &InAsset->GetHairGroupsCards()[InIndex], 0, 0)
494     Выходит из ближайшего цикла или switch — break;
495   Ветка EMaterialPanelType::Meshes
495     Вызывает FJsonObjectConverter::JsonObjectToUStruct(InRootJsonObject, FHairGroupsMeshesSourceDescription::StaticStruct(), &InAsset->GetHairGroupsMeshes()[InIndex], 0, 0)
495     Выходит из ближайшего цикла или switch — break;
496   Ветка EMaterialPanelType::Physics
496     Вызывает FJsonObjectConverter::JsonObjectToUStruct(InRootJsonObject, FHairGroupsPhysics::StaticStruct(), &InAsset->GetHairGroupsPhysics()[InIndex], 0, 0)
496     Выходит из ближайшего цикла или switch — break;
497   Ветка EMaterialPanelType::Interpolation
497     Вызывает FJsonObjectConverter::JsonObjectToUStruct(InRootJsonObject, FHairGroupsInterpolation::StaticStruct(), &InAsset->GetHairGroupsInterpolation()[InIndex], 0, 0)
497     Выходит из ближайшего цикла или switch — break;
498   Ветка EMaterialPanelType::LODs
498     Вызывает FJsonObjectConverter::JsonObjectToUStruct(InRootJsonObject, FHairGroupsLOD::StaticStruct(), &InAsset->GetHairGroupsLOD()[InIndex], 0, 0)
498     Выходит из ближайшего цикла или switch — break;
499 Операция — ;
```

<a id="sym-654267"></a>

## GetGroupPropertyFromType

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 502 · function

```
FProperty * GetGroupPropertyFromType(EMaterialPanelType InType)
```

AST · строки 502–514

```
504 Выбор ветви — switch (InType)
506   Ветка EMaterialPanelType::Strands
506     Возвращает UGroomAsset::StaticClass()->FindPropertyByName(UGroomAsset::GetHairGroupsRenderingMemberName())
507   Ветка EMaterialPanelType::Cards
507     Возвращает UGroomAsset::StaticClass()->FindPropertyByName(UGroomAsset::GetHairGroupsCardsMemberName())
508   Ветка EMaterialPanelType::Meshes
508     Возвращает UGroomAsset::StaticClass()->FindPropertyByName(UGroomAsset::GetHairGroupsMeshesMemberName())
509   Ветка EMaterialPanelType::Physics
509     Возвращает UGroomAsset::StaticClass()->FindPropertyByName(UGroomAsset::GetHairGroupsPhysicsMemberName())
510   Ветка EMaterialPanelType::Interpolation
510     Возвращает UGroomAsset::StaticClass()->FindPropertyByName(UGroomAsset::GetHairGroupsInterpolationMemberName())
511   Ветка EMaterialPanelType::LODs
511     Возвращает UGroomAsset::StaticClass()->FindPropertyByName(UGroomAsset::GetHairGroupsLODMemberName())
512 Операция — ;
513 Возвращает nullptr
```

<a id="sym-654268"></a>

## FGroomRenderingDetails::OnCopyGroupItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 516 · function

```
void FGroomRenderingDetails::OnCopyGroupItem(int32 CurrentSlot,EMaterialPanelType InType)
```

AST · строки 516–533

```
518 Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
520 Вызывает CopyGroupToJson(GroomAsset, CurrentSlot, PanelType, RootJsonObject)
522 Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
523 Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
525 Объявляет — FString CopyStr;
526 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
527 Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
529 Если (!CopyStr.IsEmpty())
531   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-654269"></a>

## FGroomRenderingDetails::OnCanCopyGroupItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 535 · function

```
bool FGroomRenderingDetails::OnCanCopyGroupItem(int32 CurrentSlot,EMaterialPanelType InType) const
```

Возвращает результат IsValidGroup с аргументами GroomAsset, CurrentSlot, InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–538

```
537 Возвращает IsValidGroup(GroomAsset, CurrentSlot, InType)
```

<a id="sym-654270"></a>

## FGroomRenderingDetails::OnPasteGroupItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 540 · function

```
void FGroomRenderingDetails::OnPasteGroupItem(int32 CurrentSlot,EMaterialPanelType InType)
```

AST · строки 540–561

```
542 Объявляет — FString PastedText;
543 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
545 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
546 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
547 Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
549 Если (RootJsonObject.IsValid())
551   Если (FProperty* Property = GetGroupPropertyFromType(PanelType))
553     Вызывает GroomAsset->PreEditChange(Property)
555     Объявляет — FScopedTransaction Transaction(LOCTEXT("GroomAssetChangedPasteGroup", "GroomAsset editor: Pasted group"));
556     Вызывает GroomAsset->Modify()
557     Вызывает PasteGroupFromJson(GroomAsset, CurrentSlot, InType, RootJsonObject.ToSharedRef())
558     Вызывает CallPostEditChange(Property)
```

<a id="sym-654271"></a>

## FGroomRenderingDetails::CallPostEditChange

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 563 · function

```
void FGroomRenderingDetails::CallPostEditChange(FProperty * PropertyChanged)
```

AST · строки 563–576

```
565 Если (PropertyChanged)
567   Объявляет — FPropertyChangedEvent PropertyUpdateStruct(PropertyChanged);
568   Вызывает GroomAsset->PostEditChangeProperty(PropertyUpdateStruct)
570 Иначе
572   Вызывает GroomAsset->Modify()
573   Вызывает GroomAsset->PostEditChange()
575 Вызывает GroomDetailLayout->ForceRefreshDetails()
```

<a id="sym-654272"></a>

## FGroomRenderingDetails::FGroomRenderingDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 581 · function

```
FGroomRenderingDetails::FGroomRenderingDetails(IGroomCustomAssetEditorToolkit * InToolkit,EMaterialPanelType Type)
```

AST · строки 581–590

```
583 Если (InToolkit)
585   Записывает в GroomAsset значение InToolkit->GetCustomAsset()
586   Записывает в Toolkit значение InToolkit
588 Записывает в bDeleteWarningConsumed значение false
589 Записывает в PanelType значение Type
```

<a id="sym-654273"></a>

## FGroomRenderingDetails::~FGroomRenderingDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 592 · function

```
FGroomRenderingDetails::~FGroomRenderingDetails()
```

AST · строки 592–595

```
593 Пустое тело функции.
```

<a id="sym-654274"></a>

## FGroomRenderingDetails::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 597 · function

```
TSharedRef<IDetailCustomization> FGroomRenderingDetails::MakeInstance(IGroomCustomAssetEditorToolkit * InToolkit,EMaterialPanelType Type)
```

AST · строки 597–600

```
599 Возвращает MakeShareable(new FGroomRenderingDetails(InToolkit, Type))
```

<a id="sym-654275"></a>

## GetCategoryName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 602 · function

```
FName GetCategoryName(EMaterialPanelType Type)
```

AST · строки 602–616

```
604 Выбор ветви — switch (Type)
606   Ветка EMaterialPanelType::Strands
606     Возвращает FName(TEXT("Strands"))
607   Ветка EMaterialPanelType::Cards
607     Возвращает FName(TEXT("Cards"))
608   Ветка EMaterialPanelType::Meshes
608     Возвращает FName(TEXT("Meshes"))
609   Ветка EMaterialPanelType::Interpolation
609     Возвращает FName(TEXT("Interpolation"))
610   Ветка EMaterialPanelType::LODs
610     Возвращает FName(TEXT("LODs"))
611   Ветка EMaterialPanelType::Physics
611     Возвращает FName(TEXT("Physics"))
612   Ветка EMaterialPanelType::Bindings
612     Возвращает FName(TEXT("Bindings"))
613   Ветка EMaterialPanelType::Dataflow
613     Возвращает FName(TEXT("Dataflow"))
615 Возвращает FName(TEXT("Unknown"))
```

<a id="sym-654276"></a>

## FGroomRenderingDetails::ApplyChanges

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 618 · function

```
void FGroomRenderingDetails::ApplyChanges()
```

Передаёт управление GroomDetailLayout->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 618–621

```
620 Вызывает GroomDetailLayout->ForceRefreshDetails()
```

<a id="sym-654277"></a>

## FGroomRenderingDetails::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 623 · function

```
void FGroomRenderingDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 623–647

```
625 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DetailLayout.GetSelectedObjects();
626 Вызывает check(SelectedObjects.Num() <= 1)
628 Объявляет — FName CategoryName = GetCategoryName(PanelType);
629 Записывает в GroomDetailLayout значение &DetailLayout
630 Если (SelectedObjects.Num() > 0)
632   Если (UGroomAsset* LocalGroomAsset = Cast<UGroomAsset>(SelectedObjects[0].Get()))
634     Записывает в GroomAsset значение LocalGroomAsset
636     Объявляет — IDetailCategoryBuilder& HairGroupCategory = DetailLayout.EditCategory(CategoryName, FText::GetEmpty(), ECategoryPriority::TypeSpecific);
637     Вызывает CustomizeStrandsGroupProperties(DetailLayout, HairGroupCategory)
639   Иначе
639     Если (UGroomBindingAssetList* LocalGroomBindingList = Cast<UGroomBindingAssetList>(SelectedObjects[0].Get()))
641       Записывает в GroomBindingAssetList значение LocalGroomBindingList
643       Объявляет — IDetailCategoryBuilder& HairGroupCategory = DetailLayout.EditCategory(CategoryName, FText::GetEmpty(), ECategoryPriority::TypeSpecific);
644       Вызывает CustomizeStrandsGroupProperties(DetailLayout, HairGroupCategory)
```

<a id="sym-654278"></a>

## FGroomRenderingDetails::AddNewGroupButton

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 652 · function

```
void FGroomRenderingDetails::AddNewGroupButton(IDetailCategoryBuilder & FilesCategory,FProperty * Property,const FText & HeaderText)
```

AST · строки 652–682

```
655 Операция — FilesCategory.AddCustomRow(FText::FromString(TEXT("AddGroup"))) .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 2.f, 10.f, 2.f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(HeaderText) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FGroomRenderingDetails::OnAddGroup, Property) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] ] ]
```

<a id="sym-654279"></a>

## AddLODModeProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 684 · function

```
void AddLODModeProperties(const IDetailLayoutBuilder & DetailLayout,IDetailCategoryBuilder & FilesCategory)
```

AST · строки 684–691

```
686 Объявляет — const TSharedRef<IPropertyHandle> LODModeProperty = DetailLayout.GetProperty(UGroomAsset::GetLODModeMemberName(), UGroomAsset::StaticClass());
687 Объявляет — const TSharedRef<IPropertyHandle> LODBiasProperty = DetailLayout.GetProperty(UGroomAsset::GetAutoLODBiasMemberName(), UGroomAsset::StaticClass());
689 Вызывает FilesCategory.AddProperty(LODModeProperty)
690 Вызывает FilesCategory.AddProperty(LODBiasProperty)
```

<a id="sym-654280"></a>

## FGroomRenderingDetails::CustomizeStrandsGroupProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 693 · function

```
void FGroomRenderingDetails::CustomizeStrandsGroupProperties(IDetailLayoutBuilder & DetailLayout,IDetailCategoryBuilder & FilesCategory)
```

AST · строки 693–950

```
695 Выбор ветви — switch (PanelType)
697   Ветка EMaterialPanelType::Cards
699     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInterpolationMemberName(), UGroomAsset::StaticClass()))
700     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsRenderingMemberName(), UGroomAsset::StaticClass()))
701     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsPhysicsMemberName(), UGroomAsset::StaticClass()))
703     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMeshesMemberName(), UGroomAsset::StaticClass()))
704     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMaterialsMemberName(), UGroomAsset::StaticClass()))
705     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsLODMemberName(), UGroomAsset::StaticClass()))
706     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInfoMemberName(), UGroomAsset::StaticClass()))
707     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableGlobalInterpolationMemberName(), UGroomAsset::StaticClass()))
708     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableSimulationCacheMemberName(), UGroomAsset::StaticClass()))
709     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairInterpolationTypeMemberName(), UGroomAsset::StaticClass()))
710     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetMinLODMemberName(), UGroomAsset::StaticClass()))
711     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDisableBelowMinLodStrippingMemberName(), UGroomAsset::StaticClass()))
712     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetRiggedSkeletalMeshMemberName(), UGroomAsset::StaticClass()))
713     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetLODModeMemberName(), UGroomAsset::StaticClass()))
714     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetAutoLODBiasMemberName(), UGroomAsset::StaticClass()))
715     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDataflowSettingsMemberName(), UGroomAsset::StaticClass()))
716     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDataflowSettingsMemberName(), UGroomAsset::StaticClass()))
717     Вызывает DetailLayout.HideCategory(UGroomAsset::GetDataflowBuilderCategoryName())
719     Выходит из ближайшего цикла или switch — break;
720   Ветка EMaterialPanelType::Meshes
722     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInterpolationMemberName(), UGroomAsset::StaticClass()))
723     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsRenderingMemberName(), UGroomAsset::StaticClass()))
724     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsPhysicsMemberName(), UGroomAsset::StaticClass()))
725     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsCardsMemberName(), UGroomAsset::StaticClass()))
727     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMaterialsMemberName(), UGroomAsset::StaticClass()))
728     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsLODMemberName(), UGroomAsset::StaticClass()))
729     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInfoMemberName(), UGroomAsset::StaticClass()))
730     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableGlobalInterpolationMemberName(), UGroomAsset::StaticClass()))
731     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableSimulationCacheMemberName(), UGroomAsset::StaticClass()))
732     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairInterpolationTypeMemberName(), UGroomAsset::StaticClass()))
733     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetMinLODMemberName(), UGroomAsset::StaticClass()))
734     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDisableBelowMinLodStrippingMemberName(), UGroomAsset::StaticClass()))
735     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetRiggedSkeletalMeshMemberName(), UGroomAsset::StaticClass()))
736     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetLODModeMemberName(), UGroomAsset::StaticClass()))
737     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetAutoLODBiasMemberName(), UGroomAsset::StaticClass()))
738     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDataflowSettingsMemberName(), UGroomAsset::StaticClass()))
739     Вызывает DetailLayout.HideCategory(UGroomAsset::GetDataflowBuilderCategoryName())
741     Выходит из ближайшего цикла или switch — break;
742   Ветка EMaterialPanelType::Strands
744     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInterpolationMemberName(), UGroomAsset::StaticClass()))
746     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsPhysicsMemberName(), UGroomAsset::StaticClass()))
747     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsCardsMemberName(), UGroomAsset::StaticClass()))
748     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMeshesMemberName(), UGroomAsset::StaticClass()))
749     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMaterialsMemberName(), UGroomAsset::StaticClass()))
750     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsLODMemberName(), UGroomAsset::StaticClass()))
751     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInfoMemberName(), UGroomAsset::StaticClass()))
752     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableGlobalInterpolationMemberName(), UGroomAsset::StaticClass()))
753     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableSimulationCacheMemberName(), UGroomAsset::StaticClass()))
754     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairInterpolationTypeMemberName(), UGroomAsset::StaticClass()))
755     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetMinLODMemberName(), UGroomAsset::StaticClass()))
756     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDisableBelowMinLodStrippingMemberName(), UGroomAsset::StaticClass()))
757     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetRiggedSkeletalMeshMemberName(), UGroomAsset::StaticClass()))
758     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetLODModeMemberName(), UGroomAsset::StaticClass()))
759     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetAutoLODBiasMemberName(), UGroomAsset::StaticClass()))
760     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDataflowSettingsMemberName(), UGroomAsset::StaticClass()))
761     Вызывает DetailLayout.HideCategory(UGroomAsset::GetDataflowBuilderCategoryName())
763     Выходит из ближайшего цикла или switch — break;
764   Ветка EMaterialPanelType::Physics
766     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInterpolationMemberName(), UGroomAsset::StaticClass()))
767     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsRenderingMemberName(), UGroomAsset::StaticClass()))
769     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsCardsMemberName(), UGroomAsset::StaticClass()))
770     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMeshesMemberName(), UGroomAsset::StaticClass()))
771     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMaterialsMemberName(), UGroomAsset::StaticClass()))
772     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsLODMemberName(), UGroomAsset::StaticClass()))
773     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInfoMemberName(), UGroomAsset::StaticClass()))
774     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableGlobalInterpolationMemberName(), UGroomAsset::StaticClass()))
775     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableSimulationCacheMemberName(), UGroomAsset::StaticClass()))
776     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairInterpolationTypeMemberName(), UGroomAsset::StaticClass()))
777     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetMinLODMemberName(), UGroomAsset::StaticClass()))
778     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDisableBelowMinLodStrippingMemberName(), UGroomAsset::StaticClass()))
779     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetRiggedSkeletalMeshMemberName(), UGroomAsset::StaticClass()))
780     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetLODModeMemberName(), UGroomAsset::StaticClass()))
781     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetAutoLODBiasMemberName(), UGroomAsset::StaticClass()))
782     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDataflowSettingsMemberName(), UGroomAsset::StaticClass()))
783     Вызывает DetailLayout.HideCategory(UGroomAsset::GetDataflowBuilderCategoryName())
785     Выходит из ближайшего цикла или switch — break;
786   Ветка EMaterialPanelType::Interpolation
789     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsRenderingMemberName(), UGroomAsset::StaticClass()))
790     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsPhysicsMemberName(), UGroomAsset::StaticClass()))
791     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsCardsMemberName(), UGroomAsset::StaticClass()))
792     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMeshesMemberName(), UGroomAsset::StaticClass()))
793     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMaterialsMemberName(), UGroomAsset::StaticClass()))
794     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsLODMemberName(), UGroomAsset::StaticClass()))
795     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInfoMemberName(), UGroomAsset::StaticClass()))
799     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetMinLODMemberName(), UGroomAsset::StaticClass()))
800     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDisableBelowMinLodStrippingMemberName(), UGroomAsset::StaticClass()))
802     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetLODModeMemberName(), UGroomAsset::StaticClass()))
803     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetAutoLODBiasMemberName(), UGroomAsset::StaticClass()))
804     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDataflowSettingsMemberName(), UGroomAsset::StaticClass()))
805     Вызывает DetailLayout.HideCategory(UGroomAsset::GetDataflowBuilderCategoryName())
807     Выходит из ближайшего цикла или switch — break;
808   Ветка EMaterialPanelType::LODs
810     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInterpolationMemberName(), UGroomAsset::StaticClass()))
811     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsRenderingMemberName(), UGroomAsset::StaticClass()))
812     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsPhysicsMemberName(), UGroomAsset::StaticClass()))
813     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsCardsMemberName(), UGroomAsset::StaticClass()))
814     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMeshesMemberName(), UGroomAsset::StaticClass()))
815     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMaterialsMemberName(), UGroomAsset::StaticClass()))
817     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInfoMemberName(), UGroomAsset::StaticClass()))
818     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableGlobalInterpolationMemberName(), UGroomAsset::StaticClass()))
819     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableSimulationCacheMemberName(), UGroomAsset::StaticClass()))
820     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairInterpolationTypeMemberName(), UGroomAsset::StaticClass()))
823     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetRiggedSkeletalMeshMemberName(), UGroomAsset::StaticClass()))
826     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDataflowSettingsMemberName(), UGroomAsset::StaticClass()))
827     Вызывает DetailLayout.HideCategory(UGroomAsset::GetDataflowBuilderCategoryName())
829     Выходит из ближайшего цикла или switch — break;
830   Ветка EMaterialPanelType::Dataflow
832     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInterpolationMemberName(), UGroomAsset::StaticClass()))
833     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsRenderingMemberName(), UGroomAsset::StaticClass()))
834     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsPhysicsMemberName(), UGroomAsset::StaticClass()))
835     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsCardsMemberName(), UGroomAsset::StaticClass()))
836     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMeshesMemberName(), UGroomAsset::StaticClass()))
837     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMaterialsMemberName(), UGroomAsset::StaticClass()))
838     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsLODMemberName(), UGroomAsset::StaticClass()))
839     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInfoMemberName(), UGroomAsset::StaticClass()))
840     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableGlobalInterpolationMemberName(), UGroomAsset::StaticClass()))
841     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableSimulationCacheMemberName(), UGroomAsset::StaticClass()))
842     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairInterpolationTypeMemberName(), UGroomAsset::StaticClass()))
843     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetMinLODMemberName(), UGroomAsset::StaticClass()))
844     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDisableBelowMinLodStrippingMemberName(), UGroomAsset::StaticClass()))
845     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetRiggedSkeletalMeshMemberName(), UGroomAsset::StaticClass()))
846     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetLODModeMemberName(), UGroomAsset::StaticClass()))
847     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetAutoLODBiasMemberName(), UGroomAsset::StaticClass()))
851     Выходит из ближайшего цикла или switch — break;
854 Выбор ветви — switch (PanelType)
856   Ветка EMaterialPanelType::Cards
858     Объявляет — TSharedRef<IPropertyHandle> Property = DetailLayout.GetProperty(UGroomAsset::GetHairGroupsCardsMemberName(), UGroomAsset::StaticClass());
859     Вызывает AddNewGroupButton(FilesCategory, Property->GetProperty(), FText::FromString(TEXT("Add Card asset")))
860     Если (Property->IsValidHandle())
862       Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShareable(new FDetailArrayBuilder(Property, false, false, false));
863       Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FGroomRenderingDetails::OnGenerateElementForHairGroup, &DetailLayout))
864       Вызывает PropertyBuilder->SetDisplayName(FText::FromString(TEXT("Cards assets")))
865       Вызывает FilesCategory.AddCustomBuilder(PropertyBuilder, false)
868     Выходит из ближайшего цикла или switch — break;
869   Ветка EMaterialPanelType::Meshes
871     Объявляет — TSharedRef<IPropertyHandle> Property = DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMeshesMemberName(), UGroomAsset::StaticClass());
872     Вызывает AddNewGroupButton(FilesCategory, Property->GetProperty(), FText::FromString(TEXT("Add Mesh asset")))
873     Если (Property->IsValidHandle())
875       Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShareable(new FDetailArrayBuilder(Property, false, false, false));
876       Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FGroomRenderingDetails::OnGenerateElementForHairGroup, &DetailLayout))
877       Вызывает PropertyBuilder->SetDisplayName(FText::FromString(TEXT("Meshes assets")))
878       Вызывает FilesCategory.AddCustomBuilder(PropertyBuilder, false)
881     Выходит из ближайшего цикла или switch — break;
882   Ветка EMaterialPanelType::Strands
884     Объявляет — TSharedRef<IPropertyHandle> Property = DetailLayout.GetProperty(UGroomAsset::GetHairGroupsRenderingMemberName(), UGroomAsset::StaticClass());
885     Если (Property->IsValidHandle())
887       Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShareable(new FDetailArrayBuilder(Property, false, false, false));
888       Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FGroomRenderingDetails::OnGenerateElementForHairGroup, &DetailLayout))
889       Вызывает PropertyBuilder->SetDisplayName(FText::FromString(TEXT("Strands Groups")))
890       Вызывает FilesCategory.AddCustomBuilder(PropertyBuilder, false)
893     Выходит из ближайшего цикла или switch — break;
894   Ветка EMaterialPanelType::Physics
896     Объявляет — TSharedRef<IPropertyHandle> Property = DetailLayout.GetProperty(UGroomAsset::GetHairGroupsPhysicsMemberName(), UGroomAsset::StaticClass());
897     Если (Property->IsValidHandle())
899       Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShareable(new FDetailArrayBuilder(Property, false, false, false));
900       Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FGroomRenderingDetails::OnGenerateElementForHairGroup, &DetailLayout))
901       Вызывает PropertyBuilder->SetDisplayName(FText::FromString(TEXT("Physics Groups")))
902       Вызывает FilesCategory.AddCustomBuilder(PropertyBuilder, false)
905     Выходит из ближайшего цикла или switch — break;
906   Ветка EMaterialPanelType::Interpolation
908     Объявляет — TSharedRef<IPropertyHandle> Property = DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInterpolationMemberName(), UGroomAsset::StaticClass());
909     Если (Property->IsValidHandle())
911       Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShareable(new FDetailArrayBuilder(Property, false, false, false));
912       Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FGroomRenderingDetails::OnGenerateElementForHairGroup, &DetailLayout))
913       Вызывает PropertyBuilder->SetDisplayName(FText::FromString(TEXT("Interpolation Groups")))
914       Вызывает FilesCategory.AddCustomBuilder(PropertyBuilder, false)
917     Выходит из ближайшего цикла или switch — break;
918   Ветка EMaterialPanelType::LODs
920     Объявляет — TSharedRef<IPropertyHandle> Property = DetailLayout.GetProperty(UGroomAsset::GetHairGroupsLODMemberName(), UGroomAsset::StaticClass());
921     Вызывает AddLODModeProperties(DetailLayout, FilesCategory)
922     Если (Property->IsValidHandle())
924       Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShareable(new FDetailArrayBuilder(Property, false, false, false));
925       Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FGroomRenderingDetails::OnGenerateElementForHairGroup, &DetailLayout))
926       Вызывает PropertyBuilder->SetDisplayName(FText::FromString(TEXT("LOD Groups")))
927       Вызывает FilesCategory.AddCustomBuilder(PropertyBuilder, false)
930     Выходит из ближайшего цикла или switch — break;
931   Ветка EMaterialPanelType::Bindings
933     Объявляет — TSharedRef<IPropertyHandle> Property = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGroomBindingAssetList, Bindings), UGroomBindingAssetList::StaticClass());
934     Если (Property->IsValidHandle())
936       Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShareable(new FDetailArrayBuilder(Property, false, false, false));
937       Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FGroomRenderingDetails::OnGenerateElementForBindingAsset, &DetailLayout))
938       Вызывает PropertyBuilder->SetDisplayName(FText::FromString(TEXT("Bindings")))
939       Вызывает FilesCategory.AddCustomBuilder(PropertyBuilder, false)
942     Выходит из ближайшего цикла или switch — break;
943   Ветка EMaterialPanelType::Dataflow
945     Вызывает FilesCategory.AddProperty(DetailLayout.GetProperty(FGroomDataflowSettings::GetDataflowAssetMemberName(), UGroomAsset::StaticClass()))
946     Вызывает FilesCategory.AddProperty(DetailLayout.GetProperty(FGroomDataflowSettings::GetDataflowTerminalMemberName(), UGroomAsset::StaticClass()))
948     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-654281"></a>

## FGroomRenderingDetails::OnAddGroup

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 952 · function

```
FReply FGroomRenderingDetails::OnAddGroup(FProperty * Property)
```

AST · строки 952–993

```
954 Вызывает check(GroomAsset)
955 Выбор ветви — switch (PanelType)
957   Ветка EMaterialPanelType::Cards
959     Объявляет — FScopedTransaction Transaction(FText::FromString(TEXT("AddCardsGroup")));
960     Вызывает GroomAsset->GetHairGroupsCards().AddDefaulted()
962     Объявляет — const int32 LODCount = GroomAsset->GetHairGroupsCards().Num();
963     Если (LODCount > 1)
965       Объявляет — const FHairGroupsCardsSourceDescription& Prev = GroomAsset->GetHairGroupsCards()[LODCount - 2];
966       Объявляет — FHairGroupsCardsSourceDescription& Current = GroomAsset->GetHairGroupsCards()[LODCount - 1];
968       Записывает в Current.GroupIndex значение Prev.GroupIndex
969       Записывает в Current.LODIndex значение FMath::Min(Prev.LODIndex + 1, 7)
971     Иначе
973       Объявляет — FHairGroupsCardsSourceDescription& Current = GroomAsset->GetHairGroupsCards()[LODCount - 1];
974       Записывает в Current.LODIndex значение 0
977     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ArrayAdd);
978     Вызывает GroomAsset->PostEditChangeProperty(PropertyChangedEvent)
980     Выходит из ближайшего цикла или switch — break;
981   Ветка EMaterialPanelType::Meshes
983     Объявляет — FScopedTransaction Transaction(FText::FromString(TEXT("AddMeshesGroup")));
984     Вызывает GroomAsset->GetHairGroupsMeshes().AddDefaulted()
986     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ArrayAdd);
987     Вызывает GroomAsset->PostEditChangeProperty(PropertyChangedEvent)
989     Выходит из ближайшего цикла или switch — break;
992 Возвращает FReply::Handled()
```

<a id="sym-654282"></a>

## FGroomRenderingDetails::OnSelectBinding

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 995 · function

```
FReply FGroomRenderingDetails::OnSelectBinding(int32 BindingIndex,FProperty * Property)
```

AST · строки 995–1004

```
997 Вызывает check(GroomBindingAssetList)
1000 Записывает в BindingIndex значение Toolkit->GetActiveBindingIndex() == BindingIndex ? -1 : BindingIndex
1001 Вызывает Toolkit->PreviewBinding(BindingIndex)
1002 Вызывает ApplyChanges()
1003 Возвращает FReply::Handled()
```

<a id="sym-654283"></a>

## FGroomRenderingDetails::GetMaterialSlotName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1006 · function

```
FName & FGroomRenderingDetails::GetMaterialSlotName(int32 GroupIndex)
```

Границы Ctags · строки 1006–1018

```
1008 Вызывает check(GroomAsset)
1009 Выбор ветви — switch (PanelType)
1011   Ветка EMaterialPanelType::Cards
1011     Возвращает GroomAsset->GetHairGroupsCards()[GroupIndex].MaterialSlotName
1012   Ветка EMaterialPanelType::Meshes
1012     Возвращает GroomAsset->GetHairGroupsMeshes()[GroupIndex].MaterialSlotName
1013   Ветка EMaterialPanelType::Strands
1013     Возвращает GroomAsset->GetHairGroupsRendering()[GroupIndex].MaterialSlotName
1016 Объявляет — static FName Default;
1017 Возвращает Default
```

<a id="sym-654284"></a>

## FGroomRenderingDetails::GetMaterialSlotName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1020 · function

```
const FName & FGroomRenderingDetails::GetMaterialSlotName(int32 GroupIndex) const
```

Границы Ctags · строки 1020–1032

```
1022 Объявляет — static const FName Default(TEXT("Invalid"));
1023 Вызывает check(GroomAsset)
1024 Выбор ветви — switch (PanelType)
1026   Ветка EMaterialPanelType::Cards
1026     Возвращает GroupIndex < GroomAsset->GetHairGroupsCards().Num() ? GroomAsset->GetHairGroupsCards()[GroupIndex].MaterialSlotName : Default
1027   Ветка EMaterialPanelType::Meshes
1027     Возвращает GroupIndex < GroomAsset->GetHairGroupsMeshes().Num() ? GroomAsset->GetHairGroupsMeshes()[GroupIndex].MaterialSlotName : Default
1028   Ветка EMaterialPanelType::Strands
1028     Возвращает GroupIndex < GroomAsset->GetHairGroupsRendering().Num() ? GroomAsset->GetHairGroupsRendering()[GroupIndex].MaterialSlotName : Default
1031 Возвращает Default
```

<a id="sym-654285"></a>

## FGroomRenderingDetails::GetGroupCount

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1034 · function

```
int32 FGroomRenderingDetails::GetGroupCount() const
```

AST · строки 1034–1048

```
1036 Вызывает check(GroomAsset)
1037 Выбор ветви — switch (PanelType)
1039   Ветка EMaterialPanelType::Cards
1039     Возвращает GroomAsset->GetHairGroupsCards().Num()
1040   Ветка EMaterialPanelType::Meshes
1040     Возвращает GroomAsset->GetHairGroupsMeshes().Num()
1041   Ветка EMaterialPanelType::Strands
1041     Возвращает GroomAsset->GetHairGroupsRendering().Num()
1042   Ветка EMaterialPanelType::Physics
1042     Возвращает GroomAsset->GetHairGroupsPhysics().Num()
1043   Ветка EMaterialPanelType::Interpolation
1043     Возвращает GroomAsset->GetHairGroupsInterpolation().Num()
1044   Ветка EMaterialPanelType::LODs
1044     Возвращает GroomAsset->GetHairGroupsLOD().Num()
1047 Возвращает 0
```

<a id="sym-654286"></a>

## FGroomRenderingDetails::OnRemoveGroupClicked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1050 · function

```
FReply FGroomRenderingDetails::OnRemoveGroupClicked(int32 GroupIndex,FProperty * Property)
```

AST · строки 1050–1082

```
1052 Вызывает check(GroomAsset)
1053 Выбор ветви — switch (PanelType)
1055   Ветка EMaterialPanelType::Cards
1057     Если (GroupIndex < GroomAsset->GetHairGroupsCards().Num())
1059       Объявляет — FScopedTransaction Transaction(FText::FromString(TEXT("RemoveCardsGroup")));
1060       Вызывает GroomAsset->GetHairGroupsCards().RemoveAt(GroupIndex)
1062       Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ArrayRemove);
1063       Вызывает GroomAsset->PostEditChangeProperty(PropertyChangedEvent)
1066     Выходит из ближайшего цикла или switch — break;
1067   Ветка EMaterialPanelType::Meshes
1069     Если (GroupIndex < GroomAsset->GetHairGroupsMeshes().Num())
1071       Объявляет — FScopedTransaction Transaction(FText::FromString(TEXT("RemoveMeshesGroup")));
1072       Вызывает GroomAsset->GetHairGroupsMeshes().RemoveAt(GroupIndex)
1074       Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ArrayRemove);
1075       Вызывает GroomAsset->PostEditChangeProperty(PropertyChangedEvent)
1078     Выходит из ближайшего цикла или switch — break;
1081 Возвращает FReply::Handled()
```

<a id="sym-654287"></a>

## FGroomRenderingDetails::SetMaterialSlot

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1084 · function

```
void FGroomRenderingDetails::SetMaterialSlot(int32 GroupIndex,int32 MaterialIndex)
```

AST · строки 1084–1102

```
1086 Если (!GroomAsset || GroupIndex < 0)
1088   Завершает вызов без значения
1091 Объявляет — int32 GroupCount = GetGroupCount();
1092 Если (MaterialIndex == INDEX_NONE)
1094   Записывает в GetMaterialSlotName(GroupIndex) значение NAME_None
1096 Иначе
1096   Если (GroupIndex < GroupCount && MaterialIndex >= 0 && MaterialIndex < GroomAsset->GetHairGroupsMaterials().Num())
1098     Записывает в GetMaterialSlotName(GroupIndex) значение GroomAsset->GetHairGroupsMaterials()[MaterialIndex].SlotName
1101 Вызывает GroomAsset->MarkMaterialsHasChanged()
```

<a id="sym-654288"></a>

## FGroomRenderingDetails::OnGenerateStrandsMaterialMenuPicker

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1104 · function

```
TSharedRef<SWidget> FGroomRenderingDetails::OnGenerateStrandsMaterialMenuPicker(int32 GroupIndex)
```

AST · строки 1104–1135

```
1106 Если (GroomAsset == nullptr)
1108   Возвращает SNullWidget::NullWidget
1111 Объявляет — const int32 MaterialCount = GroomAsset->GetHairGroupsMaterials().Num();
1112 Если (MaterialCount == 0)
1114   Возвращает SNullWidget::NullWidget
1116 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
1120 Объявляет — int32 MaterialIt = INDEX_NONE;
1121 Объявляет — FText DefaultString = FText::FromString(TEXT("Default"));
1122 Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &FGroomRenderingDetails::SetMaterialSlot, GroupIndex, MaterialIt));
1123 Вызывает MenuBuilder.AddMenuEntry(DefaultString, FText::GetEmpty(), FSlateIcon(), Action)
1127 Цикл — for (int32 MaterialIt = 0; MaterialIt < MaterialCount; ++MaterialIt)
1129   Объявляет — FText MaterialString = FText::FromString(FString::FromInt(MaterialIt) + TEXT(" - ") + GroomAsset->GetHairGroupsMaterials()[MaterialIt].SlotName.ToString());
1130   Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &FGroomRenderingDetails::SetMaterialSlot, GroupIndex, MaterialIt));
1131   Вызывает MenuBuilder.AddMenuEntry(MaterialString, FText::GetEmpty(), FSlateIcon(), Action)
1134 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-654289"></a>

## FGroomRenderingDetails::GetStrandsMaterialName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1137 · function

```
FText FGroomRenderingDetails::GetStrandsMaterialName(int32 GroupIndex) const
```

AST · строки 1137–1147

```
1139 Объявляет — const FName& MaterialSlotName = GetMaterialSlotName(GroupIndex);
1140 Объявляет — const int32 MaterialIndex = GroomAsset->GetMaterialIndex(MaterialSlotName);
1141 Объявляет — FText MaterialString = FText::FromString(TEXT("Default"));
1142 Если (MaterialIndex != INDEX_NONE)
1144   Записывает в MaterialString значение FText::FromString(FString::FromInt(MaterialIndex) + TEXT(" - ") + GroomAsset->GetHairGroupsMaterials()[MaterialIndex].SlotName.ToString())
1146 Возвращает MaterialString
```

<a id="sym-654290"></a>

## FGroomRenderingDetails::OnGenerateStrandsMaterialPicker

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1149 · function

```
TSharedRef<SWidget> FGroomRenderingDetails::OnGenerateStrandsMaterialPicker(int32 GroupIndex,IDetailLayoutBuilder * DetailLayoutBuilder)
```

AST · строки 1149–1152

```
1151 Возвращает CreateMaterialSwatch(DetailLayoutBuilder->GetThumbnailPool(), GroupIndex)
```

<a id="sym-654291"></a>

## FGroomRenderingDetails::IsStrandsMaterialPickerEnabled

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1154 · function

```
bool FGroomRenderingDetails::IsStrandsMaterialPickerEnabled(int32 GroupIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1154–1157

```
1156 Возвращает true
```

<a id="sym-654292"></a>

## AssignIfDifferent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1161 · function

```
bool AssignIfDifferent(T & Dest,const T & Src,bool bSetValue)
```

AST · строки 1161–1169

```
1163 Объявляет — const bool bHasChanged = Dest != Src;
1164 Если (bHasChanged && bSetValue)
1166   Записывает в Dest значение Src
1168 Возвращает bHasChanged
```

<a id="sym-654293"></a>

## FGroomRenderingDetails::CommonResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1175 · function

```
bool FGroomRenderingDetails::CommonResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex,int32 LODIndex,bool bSetValue)
```

AST · строки 1175–1344

```
1177 Объявляет — bool bHasChanged = false;
1178 Если (ChildHandle == nullptr || GroomAsset == nullptr || GroupIndex < 0)
1180   Возвращает bHasChanged
1183 Объявляет — FName PropertyName = ChildHandle->GetProperty()->GetFName();
1187 Объявляет — const bool bIsCardDescIndexValid = GroupIndex < GroomAsset->GetHairGroupsCards().Num();
1188 Объявляет — const bool bIsMeshDescIndexValid = GroupIndex < GroomAsset->GetHairGroupsMeshes().Num();
1189 Объявляет — const bool bIsGroupIndexValid = GroupIndex < GroomAsset->GetNumHairGroups();
1192 Если (bIsGroupIndexValid)
1195   Объявляет — FHairGeometrySettings Default;
1196   Вызывает HAIR_RESET1(GetHairGroupsRendering(), FHairGeometrySettings, GeometrySettings, HairWidth)
1197   Вызывает HAIR_RESET1(GetHairGroupsRendering(), FHairGeometrySettings, GeometrySettings, HairRootScale)
1198   Вызывает HAIR_RESET1(GetHairGroupsRendering(), FHairGeometrySettings, GeometrySettings, HairTipScale)
1202   Объявляет — FHairShadowSettings Default;
1203   Вызывает HAIR_RESET1(GetHairGroupsRendering(), FHairShadowSettings, ShadowSettings, bVoxelize)
1204   Вызывает HAIR_RESET1(GetHairGroupsRendering(), FHairShadowSettings, ShadowSettings, bUseHairRaytracingGeometry)
1205   Вызывает HAIR_RESET1(GetHairGroupsRendering(), FHairShadowSettings, ShadowSettings, HairRaytracingRadiusScale)
1206   Вызывает HAIR_RESET1(GetHairGroupsRendering(), FHairShadowSettings, ShadowSettings, HairRaytracingRadiusScale)
1210   Объявляет — FHairAdvancedRenderingSettings Default;
1211   Вызывает HAIR_RESET1(GetHairGroupsRendering(), FHairAdvancedRenderingSettings, AdvancedSettings, bScatterSceneLighting)
1212   Вызывает HAIR_RESET1(GetHairGroupsRendering(), FHairAdvancedRenderingSettings, AdvancedSettings, bUseStableRasterization)
1217 Если (bIsGroupIndexValid)
1220   Объявляет — FHairDecimationSettings Default;
1221   Вызывает HAIR_RESET1(GetHairGroupsInterpolation(), FHairDecimationSettings, DecimationSettings, CurveDecimation)
1222   Вызывает HAIR_RESET1(GetHairGroupsInterpolation(), FHairDecimationSettings, DecimationSettings, VertexDecimation)
1226   Объявляет — FHairInterpolationSettings Default;
1227   Вызывает HAIR_RESET1(GetHairGroupsInterpolation(), FHairInterpolationSettings, InterpolationSettings, GuideType)
1228   Вызывает HAIR_RESET1(GetHairGroupsInterpolation(), FHairInterpolationSettings, InterpolationSettings, HairToGuideDensity)
1229   Вызывает HAIR_RESET1(GetHairGroupsInterpolation(), FHairInterpolationSettings, InterpolationSettings, bRandomizeGuide)
1230   Вызывает HAIR_RESET1(GetHairGroupsInterpolation(), FHairInterpolationSettings, InterpolationSettings, bUseUniqueGuide)
1231   Вызывает HAIR_RESET1(GetHairGroupsInterpolation(), FHairInterpolationSettings, InterpolationSettings, RiggedGuideNumCurves)
1232   Вызывает HAIR_RESET1(GetHairGroupsInterpolation(), FHairInterpolationSettings, InterpolationSettings, RiggedGuideNumPoints)
1237 Если (bIsGroupIndexValid)
1239   Если (LODIndex>=0 && LODIndex < GroomAsset->GetHairGroupsLOD()[GroupIndex].LODs.Num())
1241     Объявляет — FHairLODSettings Default;
1242     Вызывает HAIR_RESET1(GetHairGroupsLOD(), FHairLODSettings, LODs[LODIndex], CurveDecimation)
1243     Вызывает HAIR_RESET1(GetHairGroupsLOD(), FHairLODSettings, LODs[LODIndex], VertexDecimation)
1244     Вызывает HAIR_RESET1(GetHairGroupsLOD(), FHairLODSettings, LODs[LODIndex], AngularThreshold)
1245     Вызывает HAIR_RESET1(GetHairGroupsLOD(), FHairLODSettings, LODs[LODIndex], ScreenSize)
1246     Вызывает HAIR_RESET1(GetHairGroupsLOD(), FHairLODSettings, LODs[LODIndex], ThicknessScale)
1247     Вызывает HAIR_RESET1(GetHairGroupsLOD(), FHairLODSettings, LODs[LODIndex], GeometryType)
1252 Если (bIsCardDescIndexValid)
1255   Объявляет — FHairGroupCardsTextures Default;
1256   Вызывает HAIR_RESET1(GetHairGroupsCards(), FHairGroupCardsTextures, Textures, Layout)
1257   Вызывает HAIR_RESET1(GetHairGroupsCards(), FHairGroupCardsTextures, Textures, Textures)
1262 Если (bIsMeshDescIndexValid)
1265   Объявляет — FHairGroupsMeshesSourceDescription Default;
1266   Вызывает HAIR_RESET0(GetHairGroupsMeshes(), FHairGroupsMeshesSourceDescription, ImportedMesh)
1267   Вызывает HAIR_RESET0(GetHairGroupsMeshes(), FHairGroupsMeshesSourceDescription, GroupIndex)
1268   Вызывает HAIR_RESET0(GetHairGroupsMeshes(), FHairGroupsMeshesSourceDescription, LODIndex)
1272   Объявляет — FHairGroupCardsTextures Default;
1273   Вызывает HAIR_RESET1(GetHairGroupsMeshes(), FHairGroupCardsTextures, Textures, Layout)
1274   Вызывает HAIR_RESET1(GetHairGroupsMeshes(), FHairGroupCardsTextures, Textures, Textures)
1279 Если (bIsGroupIndexValid)
1282   Объявляет — FHairSolverSettings Default;
1283   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairSolverSettings, SolverSettings, EnableSimulation)
1284   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairSolverSettings, SolverSettings, NiagaraSolver)
1285   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairSolverSettings, SolverSettings, CustomSystem)
1286   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairSolverSettings, SolverSettings, SubSteps)
1287   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairSolverSettings, SolverSettings, IterationCount)
1291   Объявляет — FHairExternalForces Default;
1292   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairExternalForces, ExternalForces, GravityVector)
1293   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairExternalForces, ExternalForces, AirDrag)
1294   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairExternalForces, ExternalForces, AirVelocity)
1298   Объявляет — FHairBendConstraint Default;
1299   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairBendConstraint, MaterialConstraints, BendConstraint, SolveBend)
1300   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairBendConstraint, MaterialConstraints, BendConstraint, ProjectBend)
1301   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairBendConstraint, MaterialConstraints, BendConstraint, BendDamping)
1302   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairBendConstraint, MaterialConstraints, BendConstraint, BendStiffness)
1307   Объявляет — FHairStretchConstraint Default;
1308   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairStretchConstraint, MaterialConstraints, StretchConstraint, SolveStretch)
1309   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairStretchConstraint, MaterialConstraints, StretchConstraint, ProjectStretch)
1310   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairStretchConstraint, MaterialConstraints, StretchConstraint, StretchDamping)
1311   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairStretchConstraint, MaterialConstraints, StretchConstraint, StretchStiffness)
1316   Объявляет — FHairCollisionConstraint Default;
1317   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairCollisionConstraint, MaterialConstraints, CollisionConstraint, SolveCollision)
1318   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairCollisionConstraint, MaterialConstraints, CollisionConstraint, ProjectCollision)
1319   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairCollisionConstraint, MaterialConstraints, CollisionConstraint, StaticFriction)
1320   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairCollisionConstraint, MaterialConstraints, CollisionConstraint, KineticFriction)
1321   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairCollisionConstraint, MaterialConstraints, CollisionConstraint, StrandsViscosity)
1322   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairCollisionConstraint, MaterialConstraints, CollisionConstraint, GridDimension)
1323   Вызывает HAIR_RESET2(GetHairGroupsPhysics(), FHairCollisionConstraint, MaterialConstraints, CollisionConstraint, CollisionRadius)
1329   Объявляет — FHairStrandsParameters Default;
1330   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairStrandsParameters, StrandsParameters, StrandsSize)
1331   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairStrandsParameters, StrandsParameters, StrandsDensity)
1332   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairStrandsParameters, StrandsParameters, StrandsSmoothing)
1333   Вызывает HAIR_RESET1(GetHairGroupsPhysics(), FHairStrandsParameters, StrandsParameters, StrandsThickness)
1338 Если (bSetValue && bHasChanged)
1340   Объявляет — FPropertyChangedEvent PropertyChangedEvent(ChildHandle->GetProperty(), EPropertyChangeType::ValueSet);
1341   Вызывает GroomAsset->PostEditChangeProperty(PropertyChangedEvent)
1343 Возвращает bHasChanged
```

<a id="sym-654294"></a>

## FGroomRenderingDetails::ShouldResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1346 · function

```
bool FGroomRenderingDetails::ShouldResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex,int32 LODIndex)
```

Возвращает результат CommonResetToDefault с аргументами ChildHandle, GroupIndex, LODIndex, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1346–1349

```
1348 Возвращает CommonResetToDefault(ChildHandle, GroupIndex, LODIndex, false)
```

<a id="sym-654295"></a>

## FGroomRenderingDetails::ResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1351 · function

```
void FGroomRenderingDetails::ResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex,int32 LODIndex)
```

Передаёт управление CommonResetToDefault с аргументами ChildHandle, GroupIndex, LODIndex, true. Сам вызов записан как отдельная инструкция.

AST · строки 1351–1354

```
1353 Вызывает CommonResetToDefault(ChildHandle, GroupIndex, LODIndex, true)
```

<a id="sym-654296"></a>

## FGroomRenderingDetails::AddPropertyWithCustomReset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1356 · function

```
IDetailPropertyRow & FGroomRenderingDetails::AddPropertyWithCustomReset(TSharedPtr<IPropertyHandle> & PropertyHandle,IDetailChildrenBuilder & Builder,int32 GroupIndex,int32 LODIndex)
```

Границы Ctags · строки 1356–1362

```
1358 Объявляет — FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateSP(this, &FGroomRenderingDetails::ShouldResetToDefault, GroupIndex, LODIndex);
1359 Объявляет — FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateSP(this, &FGroomRenderingDetails::ResetToDefault, GroupIndex, LODIndex);
1360 Объявляет — FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
1361 Возвращает Builder.AddProperty(PropertyHandle.ToSharedRef()).OverrideResetToDefault(ResetOverride)
```

<a id="sym-654297"></a>

## FGroomRenderingDetails::ExpandStructForLOD

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1364 · function

```
void FGroomRenderingDetails::ExpandStructForLOD(TSharedRef<IPropertyHandle> & PropertyHandle,IDetailChildrenBuilder & ChildrenBuilder,int32 GroupIndex,int32 LODIndex,bool bOverrideReset)
```

AST · строки 1364–1404

```
1366 Объявляет — uint32 ChildrenCount = 0;
1367 Вызывает PropertyHandle->GetNumChildren(ChildrenCount)
1368 Цикл — for (uint32 ChildIt = 0; ChildIt < ChildrenCount; ++ChildIt)
1370   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIt);
1371   Объявляет — const FName ChildPropertyName = ChildHandle->GetProperty()->GetFName();
1373   Объявляет — const bool bIsManualLODStrandsProperties = (ChildPropertyName == GET_MEMBER_NAME_CHECKED(FHairLODSettings, CurveDecimation) || ChildPropertyName == GET_MEMBER_NAME_CHECKED(FHairLODSettings, VertexDecimation) || ChildPropertyName == GET_MEMBER_NAME_CHECKED(FHairLODSettings, AngularThreshold) || ChildPropertyName == GET_MEMBER_NAME_CHECKED(FHairLODSettings, ThicknessScale));
1378   Объявляет — const bool bIsScreenSize = ChildPropertyName == GET_MEMBER_NAME_CHECKED(FHairLODSettings, ScreenSize);
1381   Если (GroomAsset->GetGeometryType(GroupIndex, LODIndex) != EGroomGeometryType::Strands && bIsManualLODStrandsProperties)
1383     Переходит к следующей итерации — continue;
1387   Объявляет — const bool bAutoLOD = GroomAsset->GetLODMode() == EGroomLODMode::Auto;
1388   Объявляет — const bool bIsVisible = bAutoLOD ? !bIsManualLODStrandsProperties && !bIsScreenSize : true;
1390   Если (bOverrideReset)
1392     Объявляет — FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateSP(this, &FGroomRenderingDetails::ShouldResetToDefault, GroupIndex, LODIndex);
1393     Объявляет — FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateSP(this, &FGroomRenderingDetails::ResetToDefault, GroupIndex, LODIndex);
1394     Объявляет — FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
1395     Объявляет — IDetailPropertyRow& Row = ChildrenBuilder.AddProperty(ChildHandle.ToSharedRef()).OverrideResetToDefault(ResetOverride);
1396     Вызывает Row.IsEnabled(bIsVisible)
1398   Иначе
1400     Объявляет — IDetailPropertyRow& Row = ChildrenBuilder.AddProperty(ChildHandle.ToSharedRef());
1401     Вызывает Row.IsEnabled(bIsVisible)
```

<a id="sym-654298"></a>

## FGroomRenderingDetails::ExpandStruct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1406 · function

```
void FGroomRenderingDetails::ExpandStruct(TSharedPtr<IPropertyHandle> & PropertyHandle,IDetailChildrenBuilder & ChildrenBuilder,int32 GroupIndex,int32 LODIndex,bool bOverrideReset)
```

AST · строки 1406–1426

```
1409 Объявляет — uint32 ChildrenCount = 0;
1410 Вызывает PropertyHandle->GetNumChildren(ChildrenCount)
1411 Цикл — for (uint32 ChildIt = 0; ChildIt < ChildrenCount; ++ChildIt)
1413   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIt);
1414   Если (bOverrideReset)
1416     Объявляет — FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateSP(this, &FGroomRenderingDetails::ShouldResetToDefault, GroupIndex, LODIndex);
1417     Объявляет — FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateSP(this, &FGroomRenderingDetails::ResetToDefault, GroupIndex, LODIndex);
1418     Объявляет — FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
1419     Вызывает ChildrenBuilder.AddProperty(ChildHandle.ToSharedRef()).OverrideResetToDefault(ResetOverride)
1421   Иначе
1423     Вызывает ChildrenBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-654299"></a>

## FGroomRenderingDetails::ExpandStruct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1428 · function

```
void FGroomRenderingDetails::ExpandStruct(TSharedRef<IPropertyHandle> & PropertyHandle,IDetailChildrenBuilder & ChildrenBuilder,int32 GroupIndex,int32 LODIndex,bool bOverrideReset)
```

AST · строки 1428–1447

```
1430 Объявляет — uint32 ChildrenCount = 0;
1431 Вызывает PropertyHandle->GetNumChildren(ChildrenCount)
1432 Цикл — for (uint32 ChildIt = 0; ChildIt < ChildrenCount; ++ChildIt)
1434   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIt);
1435   Если (bOverrideReset)
1437     Объявляет — FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateSP(this, &FGroomRenderingDetails::ShouldResetToDefault, GroupIndex, LODIndex);
1438     Объявляет — FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateSP(this, &FGroomRenderingDetails::ResetToDefault, GroupIndex, LODIndex);
1439     Объявляет — FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
1440     Вызывает ChildrenBuilder.AddProperty(ChildHandle.ToSharedRef()).OverrideResetToDefault(ResetOverride)
1442   Иначе
1444     Вызывает ChildrenBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-654300"></a>

## FGroomRenderingDetails::AddPropertySeparator

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1449 · function

```
void FGroomRenderingDetails::AddPropertySeparator(FName PropertyName,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 1449–1483

```
1451 Объявляет — static const FSlateBrush* GenericBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
1452 Объявляет — float OtherMargin = 0.0f;
1453 Объявляет — float RightMargin = 10.0f;
1454 Объявляет — const FLinearColor SeparatorColor(0.05f, 0.05f,0.05f);
1455 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Hair_Separator", "Separator")) .WholeRowContent() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(GenericBrush) .ColorAndOpacity(SeparatorColor) ] + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(RightMargin, OtherMargin, RightMargin, OtherMargin) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor(0.9f, 0.9f,0.9f)) .Text(FText::FromName(PropertyName)) ] ] ]
```

<a id="sym-654301"></a>

## FGroomRenderingDetails::OnRemoveLODClicked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1485 · function

```
FReply FGroomRenderingDetails::OnRemoveLODClicked(int32 GroupIndex,int32 LODIndex,FProperty * Property)
```

AST · строки 1485–1498

```
1487 Вызывает check(GroomAsset)
1488 Если (GroupIndex < GroomAsset->GetHairGroupsLOD().Num() && LODIndex >= 0 && LODIndex < GroomAsset->GetHairGroupsLOD()[GroupIndex].LODs.Num() && GroomAsset->GetHairGroupsLOD()[GroupIndex].LODs.Num() > 1)
1490   Объявляет — FScopedTransaction Transaction(FText::FromString(TEXT("RemoveLOD")));
1492   Вызывает GroomAsset->GetHairGroupsLOD()[GroupIndex].LODs.RemoveAt(LODIndex)
1494   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ArrayRemove);
1495   Вызывает GroomAsset->PostEditChangeProperty(PropertyChangedEvent)
1497 Возвращает FReply::Handled()
```

<a id="sym-654302"></a>

## FGroomRenderingDetails::OnAddLODClicked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1500 · function

```
FReply FGroomRenderingDetails::OnAddLODClicked(int32 GroupIndex,FProperty * Property)
```

AST · строки 1500–1526

```
1502 Объявляет — const int32 MaxLODCount = 8;
1503 Если (GroupIndex < GroomAsset->GetHairGroupsLOD().Num() && GroomAsset->GetHairGroupsLOD()[GroupIndex].LODs.Num() < MaxLODCount)
1505   Объявляет — FScopedTransaction Transaction(FText::FromString(TEXT("AddLOD")));
1507   Вызывает GroomAsset->GetHairGroupsLOD()[GroupIndex].LODs.AddDefaulted()
1508   Объявляет — const int32 LODCount = GroomAsset->GetHairGroupsLOD()[GroupIndex].LODs.Num();
1509   Если (LODCount > 1)
1511     Объявляет — const FHairLODSettings& PrevLODSettings = GroomAsset->GetHairGroupsLOD()[GroupIndex].LODs[LODCount-2];
1512     Объявляет — FHairLODSettings& LODSettings = GroomAsset->GetHairGroupsLOD()[GroupIndex].LODs[LODCount-1];
1515     Записывает в LODSettings.VertexDecimation значение PrevLODSettings.VertexDecimation * 0.5f
1516     Записывает в LODSettings.AngularThreshold значение PrevLODSettings.AngularThreshold * 2.f
1517     Записывает в LODSettings.CurveDecimation значение PrevLODSettings.CurveDecimation * 0.5f
1518     Записывает в LODSettings.ScreenSize значение PrevLODSettings.ScreenSize * 0.5f
1519     Записывает в LODSettings.GeometryType значение PrevLODSettings.GeometryType
1522   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ArrayAdd);
1523   Вызывает GroomAsset->PostEditChangeProperty(PropertyChangedEvent)
1525 Возвращает FReply::Handled()
```

<a id="sym-654303"></a>

## FGroomRenderingDetails::OnGenerateCardDataUsingPlugin

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1528 · function

```
FReply FGroomRenderingDetails::OnGenerateCardDataUsingPlugin(int32 GroupIndex)
```

AST · строки 1528–1553

```
1530 Если (GroomAsset && GroomAsset->GetHairGroupsCards().IsValidIndex(GroupIndex))
1532   Объявляет — TArray<IHairCardGenerator*> HairCardGeneratorPlugins = IModularFeatures::Get().GetModularFeatureImplementations<IHairCardGenerator>(IHairCardGenerator::ModularFeatureName);
1533   Если (HairCardGeneratorPlugins.Num() > 0)
1535     Вызывает UE_CLOGF(HairCardGeneratorPlugins.Num() > 1, LogGroomAssetDetails, Warning, "There are more than one available hair-card generator options. Defaulting to the first one found.")
1537     Объявляет — const FScopedTransaction Transaction(LOCTEXT("GenerateHairCardsTransaction", "Generate hair cards."));
1540     Объявляет — FHairGroupsCardsSourceDescription HairCardsCopy = GroomAsset->GetHairGroupsCards()[GroupIndex];
1542     Записывает в HairCardsCopy.Textures значение FHairGroupCardsTextures()
1544     Объявляет — const bool bSuccess = HairCardGeneratorPlugins[0]->GenerateHairCardsForLOD(GroomAsset, HairCardsCopy);
1545     Если (bSuccess)
1547       Вызывает GroomAsset->Modify()
1548       Записывает в GroomAsset->GetHairGroupsCards()[GroupIndex] значение HairCardsCopy
1552 Возвращает FReply::Handled()
```

<a id="sym-654304"></a>

## FGroomRenderingDetails::OnGenerateElementForLODs

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1555 · function

```
void FGroomRenderingDetails::OnGenerateElementForLODs(TSharedRef<IPropertyHandle> StructProperty,int32 LODIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout,int32 GroupIndex)
```

AST · строки 1555–1628

```
1557 Объявляет — const FSlateFontInfo DetailFontInfo = IDetailLayoutBuilder::GetDetailFont();
1558 Объявляет — FProperty* Property = StructProperty->GetProperty();
1560 Объявляет — const FLinearColor LODColorBlock = GetHairGroupDebugColor(GroupIndex) * 0.25f;
1561 Объявляет — const FLinearColor LODNameColor(FLinearColor::White);
1562 Объявляет — static const FSlateBrush* GenericBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
1563 Объявляет — float OtherMargin = 2.0f;
1566 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairInfo_Separator", "Separator")) .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FGroomRenderingDetails::OnCopyLODItem, GroupIndex, LODIndex), FCanExecuteAction::CreateSP(this, &FGroomRenderingDetails::OnCanCopyLODItem, GroupIndex, LODIndex))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FGroomRenderingDetails::OnPasteLODItem, GroupIndex, LODIndex))) .WholeRowContent() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(GenericBrush) .ColorAndOpacity(LODColorBlock) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(OtherMargin) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(LODNameColor) .Text(FText::Format(LOCTEXT("LOD", "LOD {0}"), FText::AsNumber(LODIndex))) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FGroomRenderingDetails::OnRemoveLODClicked, GroupIndex, LODIndex, Property) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ] ] ]
1612 Объявляет — const FHairStrandsClusterBulkData& ClusterBulkData = GroomAsset->GetHairGroupsPlatformData()[GroupIndex].Strands.ClusterBulkData;
1613 Если (ClusterBulkData.IsValid() && LODIndex < ClusterBulkData.Header.LODInfos.Num())
1615   Объявляет — const FHairLODInfo& LODInfo = ClusterBulkData.Header.LODInfos[LODIndex];
1617   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairStrandsLODInfo_Array", "HairStrandsLODInfo")) .ValueContent() .HAlign(HAlign_Fill) [ MakeHairStrandsLODInfoGrid(DetailFontInfo, LODInfo) ]
1626 Вызывает StructProperty->SetPropertyDisplayName(LOCTEXT("LODProperties", "LOD Properties"))
1627 Вызывает ExpandStructForLOD(StructProperty, ChildrenBuilder, GroupIndex, LODIndex, true)
```

<a id="sym-654305"></a>

## FGroomRenderingDetails::MakeGroupNameButtonCustomization

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1630 · function

```
TSharedRef<SWidget> FGroomRenderingDetails::MakeGroupNameButtonCustomization(int32 GroupIndex,FProperty * Property)
```

AST · строки 1630–1673

```
1632 Выбор ветви — switch (PanelType)
1634   Ветка EMaterialPanelType::LODs
1636     Возвращает SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FGroomRenderingDetails::OnAddLODClicked, GroupIndex, Property) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ]
1646   Ветка EMaterialPanelType::Cards
1648     Возвращает SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FGroomRenderingDetails::OnRemoveGroupClicked, GroupIndex, Property) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ]
1658   Ветка EMaterialPanelType::Meshes
1660     Возвращает SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FGroomRenderingDetails::OnRemoveGroupClicked, GroupIndex, Property) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ]
1672 Возвращает SNullWidget::NullWidget
```

<a id="sym-654306"></a>

## GetGroupName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1675 · function

```
FName GetGroupName(const UGroomAsset * GroomAsset,int32 GroupIndex)
```

AST · строки 1675–1682

```
1677 Если (GroomAsset && GroupIndex >= 0 && GroupIndex < GroomAsset->GetHairGroupsInfo().Num())
1679   Возвращает GroomAsset->GetHairGroupsInfo()[GroupIndex].GroupName
1681 Возвращает NAME_None
```

<a id="sym-654307"></a>

## GetGroupNameWidget

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1684 · function

```
TSharedRef<SWidget> GetGroupNameWidget(const UGroomAsset * GroomAsset,int32 GroupIndex,const FLinearColor & GroupColor)
```

AST · строки 1684–1701

```
1686 Объявляет — FName GroupName = GetGroupName(GroomAsset, GroupIndex);
1687 Если (GroupName != NAME_None)
1689   Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(GroupColor) .Text(FText::Format(LOCTEXT("GroupWithName", "Group ID {0} - {1}"), FText::AsNumber(GroupIndex), FText::FromName(GroupName)))
1694 Иначе
1696   Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(GroupColor) .Text(FText::Format(LOCTEXT("GroupWithoutName", "Group ID {0}"), FText::AsNumber(GroupIndex)))
```

<a id="sym-654308"></a>

## FGroomRenderingDetails::MakeGroupNameCustomization

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1703 · function

```
TSharedRef<SWidget> FGroomRenderingDetails::MakeGroupNameCustomization(int32 GroupIndex,const FLinearColor & GroupTextColor)
```

AST · строки 1703–1726

```
1705 Выбор ветви — switch (PanelType)
1707   Ветка EMaterialPanelType::Cards
1709     Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(GroupTextColor) .Text(FText::Format(LOCTEXT("Cards", "Cards {0} "), FText::AsNumber(GroupIndex)))
1714   Ветка EMaterialPanelType::Meshes
1716     Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(GroupTextColor) .Text(FText::Format(LOCTEXT("Meshes", "Meshes {0} "), FText::AsNumber(GroupIndex)))
1721   Ветка default
1723     Возвращает GetGroupNameWidget(GroomAsset, GroupIndex, GroupTextColor)
```

<a id="sym-654309"></a>

## FGroomRenderingDetails::OnGenerateElementForHairGroup

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1729 · function

```
void FGroomRenderingDetails::OnGenerateElementForHairGroup(TSharedRef<IPropertyHandle> StructProperty,int32 GroupIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

AST · строки 1729–2088

```
1731 Объявляет — const FSlateFontInfo DetailFontInfo = IDetailLayoutBuilder::GetDetailFont();
1732 Объявляет — const FLinearColor GroupColorBlock = GetHairGroupDebugColor(GroupIndex) * 0.75f;
1733 Объявляет — const FLinearColor GroupNameColor(FLinearColor::White);
1735 Объявляет — FProperty* Property = StructProperty->GetProperty();
1737 Объявляет — static const FSlateBrush* GenericBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
1739 Объявляет — float OtherMargin = 2.0f;
1740 Объявляет — float RightMargin = 2.0f;
1741 Если (PanelType != EMaterialPanelType::LODs && PanelType != EMaterialPanelType::Cards && PanelType != EMaterialPanelType::Meshes)
1743   Записывает в RightMargin значение 10.0f
1746 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairInfo_Separator", "Separator")) .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FGroomRenderingDetails::OnCopyGroupItem, GroupIndex, PanelType), FCanExecuteAction::CreateSP(this, &FGroomRenderingDetails::OnCanCopyGroupItem, GroupIndex, PanelType))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FGroomRenderingDetails::OnPasteGroupItem, GroupIndex, PanelType))) .WholeRowContent() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(GenericBrush) .ColorAndOpacity(GroupColorBlock) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(OtherMargin, OtherMargin, RightMargin, OtherMargin) [ MakeGroupNameCustomization(GroupIndex, GroupNameColor) ] + SHorizontalBox::Slot() .AutoWidth() [ MakeGroupNameButtonCustomization(GroupIndex, Property) ] ] ]
1780 Если (GroomAsset != nullptr && GroupIndex>=0 && GroupIndex < GroomAsset->GetHairGroupsInfo().Num() && (PanelType == EMaterialPanelType::Strands || PanelType == EMaterialPanelType::Interpolation))
1782   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairStrandsInfo_Array", "HairStrandsInfo")) .ValueContent() .HAlign(HAlign_Fill) [ MakeHairStrandsInfoGrid(DetailFontInfo, GroomAsset->GetHairGroupsInfo()[GroupIndex], GroomAsset->GetHairGroupsPlatformData()[GroupIndex].Strands.BulkData.Header.MaxRadius) ]
1788   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairStrandsCurveInfo_Array", "HairStrandsCurveInfo")) .ValueContent() .HAlign(HAlign_Fill) [ MakeHairStrandsCurveInfoGrid(DetailFontInfo, GroomAsset->GetHairGroupsPlatformData()[GroupIndex].Strands.BulkData.Header) ]
1794   Вызывает AddHairStrandsCurveWarning(ChildrenBuilder, DetailFontInfo, GroomAsset->GetHairGroupsPlatformData()[GroupIndex].Strands.BulkData.Header)
1795   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairStrandsAttributeInfo_Array", "HairStrandsAttributeInfo")) .ValueContent() .HAlign(HAlign_Fill) [ MakeHairStrandsAttributeInfoGrid(DetailFontInfo, GroomAsset->GetHairGroupsPlatformData()[GroupIndex].Strands.BulkData.Header.ImportedAttributes, GroomAsset->GetHairGroupsPlatformData()[GroupIndex].Strands.BulkData.Header.ImportedAttributeFlags) ]
1803 Если (GroomAsset != nullptr && GroupIndex >= 0 && GroupIndex < GroomAsset->GetHairGroupsCards().Num() && (PanelType == EMaterialPanelType::Cards))
1805   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairCardsInfo_Array", "HairCardsInfo")) .ValueContent() .HAlign(HAlign_Fill) [ MakeHairCardsInfoGrid(DetailFontInfo, GroomAsset->GetHairGroupsCards()[GroupIndex].CardsInfo) ]
1815 Если (PanelType == EMaterialPanelType::Strands || PanelType == EMaterialPanelType::Cards || PanelType == EMaterialPanelType::Meshes)
1817   Объявляет — FResetToDefaultOverride ResetToDefaultOverride = FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FGroomRenderingDetails::GetReplaceVisibility), FResetToDefaultHandler::CreateSP(this, &FGroomRenderingDetails::OnResetToBaseClicked) );
1822   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairGroup_Material", "Material")) .OverrideResetToDefault(ResetToDefaultOverride) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("HairRenderingGroup_Label_Material", "Material")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(this, &FGroomRenderingDetails::IsStrandsMaterialPickerEnabled, GroupIndex) ] .ValueContent() .MinDesiredWidth(250.f) .MaxDesiredWidth(0.0f) // no maximum [ OnGenerateStrandsMaterialPicker(GroupIndex, DetailLayout) ]
1840 Вызывает StructProperty->SetPropertyDisplayName(LOCTEXT("GroupProperties", "Properties"))
1842 Объявляет — uint32 ChildrenCount = 0;
1843 Вызывает StructProperty->GetNumChildren(ChildrenCount)
1844 Цикл — for (uint32 ChildIt = 0; ChildIt < ChildrenCount; ++ChildIt)
1846   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructProperty->GetChildHandle(ChildIt);
1847   Объявляет — FName PropertyName = ChildHandle->GetProperty()->GetFName();
1849   Выбор ветви — switch (PanelType)
1851     Ветка EMaterialPanelType::Strands
1853       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsRendering, GeometrySettings) || PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsRendering, ShadowSettings) || PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsRendering, AdvancedSettings))
1857         Вызывает ExpandStruct(ChildHandle, ChildrenBuilder, GroupIndex, -1, true)
1859       Иначе
1861         Вызывает ChildrenBuilder.AddProperty(ChildHandle.ToSharedRef())
1864       Выходит из ближайшего цикла или switch — break;
1865     Ветка EMaterialPanelType::Cards
1867       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsCardsSourceDescription, CardsInfo))
1871       Иначе
1871         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsCardsSourceDescription, Textures))
1873           Объявляет — EHairTextureLayout LayoutType = EHairTextureLayout::Layout0;
1874           Если (GroomAsset != nullptr && GroomAsset->GetHairGroupsCards().IsValidIndex(GroupIndex))
1876             Записывает в LayoutType значение GroomAsset->GetHairGroupsCards()[GroupIndex].Textures.Layout
1879           Объявляет — IDetailGroup& TextureGroup = ChildrenBuilder.AddGroup(TEXT("HairCardsTextures"), LOCTEXT("HairCardsTextures", "Textures"));
1882           Вызывает TextureGroup.AddPropertyRow(ChildHandle->GetChildHandle(0).ToSharedRef())
1885           Объявляет — const uint32 TextureCount = GroomAsset->GetHairGroupsCards()[GroupIndex].Textures.Textures.Num();
1886           Объявляет — TSharedPtr<IPropertyHandle> TextureArrayHandle = ChildHandle->GetChildHandle(1);
1887           Цикл — for (uint32 TextureIt = 0; TextureIt < TextureCount; ++TextureIt)
1889             Вызывает TextureGroup.AddPropertyRow(TextureArrayHandle->GetChildHandle(TextureIt).ToSharedRef()).DisplayName(FTextStringHelper::CreateFromBuffer(GetHairTextureLayoutTextureName(LayoutType, TextureIt, true /*bDetail*/)))
1893         Иначе
1895           Объявляет — IDetailPropertyRow& PropertyRow = AddPropertyWithCustomReset(ChildHandle, ChildrenBuilder, GroupIndex, -1);
1897           Если (PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsCardsSourceDescription, ImportedMesh))
1899             Объявляет — TSharedPtr<SWidget> NameWidget;
1900             Объявляет — TSharedPtr<SWidget> ValueWidget;
1901             Объявляет — FDetailWidgetRow Row;
1902             Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
1904             Объявляет — TArray<IHairCardGenerator*> HairCardGeneratorPlugins = IModularFeatures::Get().GetModularFeatureImplementations<IHairCardGenerator>(IHairCardGenerator::ModularFeatureName);
1905             Объявляет — bool bHasProceduralGenerationPlugin = HairCardGeneratorPlugins.Num() > 0;
1906             Объявляет — TAttribute<EVisibility> ProceduralPropertyVisibility = TAttribute<EVisibility>::CreateLambda([bHasProceduralGenerationPlugin]() { return bHasProceduralGenerationPlugin ? EVisibility::Visible : EVisibility::Collapsed; } );
1912             Объявляет — const FSlateBrush* Brush = nullptr;
1913             Если (const ISlateStyle* AppStyle = Toolkit->GetSlateStyle())
1915               Записывает в Brush значение AppStyle->GetBrush("GroomEditor.GroomCardGenerator")
1917             Иначе
1919               Записывает в Brush значение FAppStyle::GetBrush("ContentBrowser.AssetActions.ReimportAsset")
1922             Объявляет — TSharedRef<SHorizontalBox> ProceduralGenButtons = SNew(SHorizontalBox).Visibility(ProceduralPropertyVisibility);
1923             Если (bHasProceduralGenerationPlugin)
1925               Объявляет — FText RegenToolTipText = LOCTEXT("GenerateNewCardsTooltip", "Generate new card assets (meshes and textures) using the current procedural settings. NOTE: This will overwrite preexisting card assets for this LOD.");
1926               Операция — ProceduralGenButtons->AddSlot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 4.0f) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "Button") .ToolTipText(RegenToolTipText) .OnClicked(this, &FGroomRenderingDetails::OnGenerateCardDataUsingPlugin, GroupIndex) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(-1.0f, 2.0f, 2.0f, 2.0f) [ SNew(SImage) .Image(Brush) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(2.0f, 2.0f, -1.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("GenerateNewCardsButtonText","Generate Hair Cards")) ] ] ]
1961             Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ ValueWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ ProceduralGenButtons ] ]
1983       Выходит из ближайшего цикла или switch — break;
1984     Ветка EMaterialPanelType::Meshes
1986       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsMeshesSourceDescription, Textures))
1988         Объявляет — EHairTextureLayout LayoutType = EHairTextureLayout::Layout0;
1989         Если (GroomAsset != nullptr && GroomAsset->GetHairGroupsMeshes().IsValidIndex(GroupIndex))
1991           Записывает в LayoutType значение GroomAsset->GetHairGroupsMeshes()[GroupIndex].Textures.Layout
1994         Объявляет — IDetailGroup& TextureGroup = ChildrenBuilder.AddGroup(TEXT("HairMeshesTextures"), LOCTEXT("HairMeshesTextures", "Textures"));
1997         Вызывает TextureGroup.AddPropertyRow(ChildHandle->GetChildHandle(0).ToSharedRef())
2000         Объявляет — const uint32 TextureCount = GroomAsset->GetHairGroupsMeshes()[GroupIndex].Textures.Textures.Num();
2001         Объявляет — TSharedPtr<IPropertyHandle> TextureArrayHandle = ChildHandle->GetChildHandle(1);
2002         Цикл — for (uint32 TextureIt = 0; TextureIt < TextureCount; ++TextureIt)
2004           Вызывает TextureGroup.AddPropertyRow(TextureArrayHandle->GetChildHandle(TextureIt).ToSharedRef()).DisplayName(FTextStringHelper::CreateFromBuffer(GetHairTextureLayoutTextureName(LayoutType, TextureIt, true /*bDetail*/)))
2008       Иначе
2010         Вызывает AddPropertyWithCustomReset(ChildHandle, ChildrenBuilder, GroupIndex, -1)
2013       Выходит из ближайшего цикла или switch — break;
2014     Ветка EMaterialPanelType::Interpolation
2016       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsInterpolation, DecimationSettings) || PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsInterpolation, InterpolationSettings))
2019         Вызывает ExpandStruct(ChildHandle, ChildrenBuilder, GroupIndex, -1, true)
2021       Иначе
2023         Вызывает AddPropertyWithCustomReset(ChildHandle, ChildrenBuilder, GroupIndex, -1)
2026       Выходит из ближайшего цикла или switch — break;
2027     Ветка EMaterialPanelType::LODs
2029       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsLOD, LODs))
2032         Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShareable(new FDetailArrayBuilder(ChildHandle.ToSharedRef(), false, false, false));
2033         Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FGroomRenderingDetails::OnGenerateElementForLODs, DetailLayout, GroupIndex))
2034         Вызывает PropertyBuilder->SetDisplayName(FText::FromString(TEXT("LODs")))
2035         Вызывает ChildrenBuilder.AddCustomBuilder(PropertyBuilder)
2037       Иначе
2039         Вызывает AddPropertyWithCustomReset(ChildHandle, ChildrenBuilder, GroupIndex, -1)
2042       Выходит из ближайшего цикла или switch — break;
2043     Ветка EMaterialPanelType::Physics
2045       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsPhysics, SolverSettings) || PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsPhysics, ExternalForces) || PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsPhysics, StrandsParameters))
2049         Вызывает AddPropertySeparator(PropertyName, ChildrenBuilder)
2050         Вызывает ExpandStruct(ChildHandle, ChildrenBuilder, GroupIndex, -1, true)
2052       Иначе
2052         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FHairGroupsPhysics, MaterialConstraints))
2055           Объявляет — uint32 SubChildrenCount = 0;
2056           Вызывает ChildHandle->GetNumChildren(SubChildrenCount)
2057           Цикл — for (uint32 SubChildIt = 0; SubChildIt < SubChildrenCount; ++SubChildIt)
2059             Объявляет — TSharedPtr<IPropertyHandle> SubChildHandle = ChildHandle->GetChildHandle(SubChildIt);
2060             Вызывает AddPropertySeparator(SubChildHandle->GetProperty()->GetFName(), ChildrenBuilder)
2061             Вызывает ExpandStruct(SubChildHandle, ChildrenBuilder, GroupIndex, -1, true)
2064         Иначе
2066           Вызывает AddPropertyWithCustomReset(ChildHandle, ChildrenBuilder, GroupIndex, -1)
2069       Выходит из ближайшего цикла или switch — break;
2070     Ветка EMaterialPanelType::Bindings
2072       Вызывает AddPropertyWithCustomReset(ChildHandle, ChildrenBuilder, GroupIndex, -1)
2074       Выходит из ближайшего цикла или switch — break;
2075     Ветка EMaterialPanelType::Dataflow
2077       Вызывает AddPropertyWithCustomReset(ChildHandle, ChildrenBuilder, GroupIndex, -1)
2079       Выходит из ближайшего цикла или switch — break;
2080     Ветка default
2082       Вызывает ChildrenBuilder.AddProperty(ChildHandle.ToSharedRef())
2084       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-654310"></a>

## FGroomRenderingDetails::OnGenerateElementForHairGroup::__anon1ee0ba590102

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 1907 · function

```
FGroomRenderingDetails::OnGenerateElementForHairGroup::__anon1ee0ba590102()
```

Лямбда AST · строки 1907–1909

```
1906 Захват лямбды — [bHasProceduralGenerationPlugin]
1908 Возвращает bHasProceduralGenerationPlugin ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-654311"></a>

## FGroomRenderingDetails::OnGroomLODTypeChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 2090 · function

```
void FGroomRenderingDetails::OnGroomLODTypeChanged()
```

Передаёт управление GroomDetailLayout->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2090–2093

```
2092 Вызывает GroomDetailLayout->ForceRefreshDetails()
```

<a id="sym-654312"></a>

## FGroomRenderingDetails::OnGroomTextureLayoutChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 2095 · function

```
void FGroomRenderingDetails::OnGroomTextureLayoutChanged()
```

Передаёт управление GroomDetailLayout->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2095–2098

```
2097 Вызывает GroomDetailLayout->ForceRefreshDetails()
```

<a id="sym-654313"></a>

## FGroomRenderingDetails::OnGenerateElementForBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 2101 · function

```
void FGroomRenderingDetails::OnGenerateElementForBindingAsset(TSharedRef<IPropertyHandle> StructProperty,int32 BindingIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

AST · строки 2101–2127

```
2103 Объявляет — FProperty* Property = StructProperty->GetProperty();
2104 Вызывает ChildrenBuilder.AddProperty(StructProperty)
2106 Объявляет — const FLinearColor Color = BindingIndex == Toolkit->GetActiveBindingIndex() ? FLinearColor::White : FLinearColor(0.1f, 0.1f, 0.1f, 1.f);
2108 Операция — ChildrenBuilder.AddCustomRow(FText::FromString(TEXT("Preview"))) .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FGroomRenderingDetails::OnSelectBinding, BindingIndex, Property) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Visible")) .ColorAndOpacity(Color) ] ] ]
```

<a id="sym-654314"></a>

## FGroomRenderingDetails::OnSetObject

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 2130 · function

```
void FGroomRenderingDetails::OnSetObject(const FAssetData & AssetData)
```

AST · строки 2130–2133

```
2131 Пустое тело функции.
```

<a id="sym-654315"></a>

## FGroomRenderingDetails::OnGetObjectPath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 2135 · function

```
FString FGroomRenderingDetails::OnGetObjectPath(int32 GroupIndex) const
```

AST · строки 2135–2174

```
2137 Если (!GroomAsset || GroupIndex < 0)
2138   Возвращает FString()
2140 Объявляет — int32 MaterialIndex = INDEX_NONE;
2141 Вызывает check(GroomAsset)
2142 Выбор ветви — switch (PanelType)
2144   Ветка EMaterialPanelType::Cards
2146     Если (GroupIndex < GroomAsset->GetHairGroupsCards().Num())
2148       Записывает в MaterialIndex значение GroomAsset->GetMaterialIndex(GroomAsset->GetHairGroupsCards()[GroupIndex].MaterialSlotName)
2151     Выходит из ближайшего цикла или switch — break;
2152   Ветка EMaterialPanelType::Meshes
2154     Если (GroupIndex < GroomAsset->GetHairGroupsMeshes().Num())
2156       Записывает в MaterialIndex значение GroomAsset->GetMaterialIndex(GroomAsset->GetHairGroupsMeshes()[GroupIndex].MaterialSlotName)
2159     Выходит из ближайшего цикла или switch — break;
2160   Ветка EMaterialPanelType::Strands
2162     Если (GroupIndex < GroomAsset->GetHairGroupsRendering().Num())
2164       Записывает в MaterialIndex значение GroomAsset->GetMaterialIndex(GroomAsset->GetHairGroupsRendering()[GroupIndex].MaterialSlotName)
2167     Выходит из ближайшего цикла или switch — break;
2170 Если (MaterialIndex == INDEX_NONE)
2171   Возвращает FString()
2173 Возвращает GroomAsset->GetHairGroupsMaterials()[MaterialIndex].Material->GetPathName()
```

<a id="sym-654316"></a>

## FGroomRenderingDetails::GetReplaceVisibility

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 2179 · function

```
bool FGroomRenderingDetails::GetReplaceVisibility(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2179–2182

```
2181 Возвращает false
```

<a id="sym-654317"></a>

## FGroomRenderingDetails::OnResetToBaseClicked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 2187 · function

```
void FGroomRenderingDetails::OnResetToBaseClicked(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 2187–2190

```
2188 Пустое тело функции.
```

<a id="sym-654318"></a>

## FGroomRenderingDetails::CreateMaterialSwatch

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.cpp, строка 2192 · function

```
TSharedRef<SWidget> FGroomRenderingDetails::CreateMaterialSwatch(const TSharedPtr<FAssetThumbnailPool> & ThumbnailPool,int32 GroupIndex)
```

AST · строки 2192–2238

```
2194 Объявляет — FIntPoint ThumbnailSize(64, 64);
2196 Объявляет — const bool bDisplayCompactSize = false;
2197 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding( 0.0f ) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew( SObjectPropertyEntryBox ) .EnableContentPicker(false) .DisplayUseSelected(false) .ObjectPath(this, &FGroomRenderingDetails::OnGetObjectPath, GroupIndex) .AllowedClass(UMaterialInterface::StaticClass()) .OnObjectChanged(this, &FGroomRenderingDetails::OnSetObject) .ThumbnailPool(ThumbnailPool) .DisplayCompactSize(bDisplayCompactSize) //.OwnerAssetDataArray(OwnerAssetDataArray) .CustomContentSlot() [ SNew(SComboButton) .IsEnabled(this, &FGroomRenderingDetails::IsStrandsMaterialPickerEnabled, GroupIndex) .OnGetMenuContent(this, &FGroomRenderingDetails::OnGenerateStrandsMaterialMenuPicker, GroupIndex) .VAlign(VAlign_Center) .ContentPadding(2) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FGroomRenderingDetails::GetStrandsMaterialName, GroupIndex) ] ] ] ] ]
```

<a id="sym-654319"></a>

## FGroomRenderingDetails::FGroomRenderingDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 43 · prototype

```
FGroomRenderingDetails::FGroomRenderingDetails(IGroomCustomAssetEditorToolkit * InToolkit,EMaterialPanelType Type)
```

[Разбор связанной реализации](symbols-0655.md#sym-654272)

<a id="sym-654320"></a>

## FGroomRenderingDetails::~FGroomRenderingDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 44 · prototype

```
FGroomRenderingDetails::~FGroomRenderingDetails()
```

[Разбор связанной реализации](symbols-0655.md#sym-654273)

<a id="sym-654321"></a>

## FGroomRenderingDetails::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 47 · prototype

```
TSharedRef<IDetailCustomization> FGroomRenderingDetails::MakeInstance(IGroomCustomAssetEditorToolkit * InToolkit,EMaterialPanelType Type)
```

[Разбор связанной реализации](symbols-0655.md#sym-654274)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-654322"></a>

## FGroomRenderingDetails::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 50 · prototype

```
void FGroomRenderingDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0655.md#sym-654277)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-654323"></a>

## FGroomRenderingDetails::GetMaterialSlotName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 54 · prototype

```
FName & FGroomRenderingDetails::GetMaterialSlotName(int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654283)

<a id="sym-654324"></a>

## FGroomRenderingDetails::GetMaterialSlotName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 55 · prototype

```
const FName & FGroomRenderingDetails::GetMaterialSlotName(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654284)

<a id="sym-654325"></a>

## FGroomRenderingDetails::GetGroupCount

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 56 · prototype

```
int32 FGroomRenderingDetails::GetGroupCount() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654285)

<a id="sym-654326"></a>

## FGroomRenderingDetails::AddNewGroupButton

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 58 · prototype

```
void FGroomRenderingDetails::AddNewGroupButton(IDetailCategoryBuilder & StrandsGroupFilesCategory,FProperty * Property,const FText & HeaderText)
```

[Разбор связанной реализации](symbols-0655.md#sym-654278)

<a id="sym-654327"></a>

## FGroomRenderingDetails::ApplyChanges

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 60 · prototype

```
void FGroomRenderingDetails::ApplyChanges()
```

[Разбор связанной реализации](symbols-0655.md#sym-654276)

<a id="sym-654328"></a>

## FGroomRenderingDetails::SetMaterialSlot

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 61 · prototype

```
void FGroomRenderingDetails::SetMaterialSlot(int32 GroupIndex,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654287)

<a id="sym-654329"></a>

## FGroomRenderingDetails::OnGenerateStrandsMaterialMenuPicker

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 62 · prototype

```
TSharedRef<SWidget> FGroomRenderingDetails::OnGenerateStrandsMaterialMenuPicker(int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654288)

<a id="sym-654330"></a>

## FGroomRenderingDetails::GetStrandsMaterialName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 63 · prototype

```
FText FGroomRenderingDetails::GetStrandsMaterialName(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654289)

<a id="sym-654331"></a>

## FGroomRenderingDetails::OnGenerateStrandsMaterialPicker

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 64 · prototype

```
TSharedRef<SWidget> FGroomRenderingDetails::OnGenerateStrandsMaterialPicker(int32 GroupIndex,IDetailLayoutBuilder * DetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-0655.md#sym-654290)

<a id="sym-654332"></a>

## FGroomRenderingDetails::IsStrandsMaterialPickerEnabled

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 65 · prototype

```
bool FGroomRenderingDetails::IsStrandsMaterialPickerEnabled(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654291)

<a id="sym-654333"></a>

## FGroomRenderingDetails::CustomizeStrandsGroupProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 68 · prototype

```
void FGroomRenderingDetails::CustomizeStrandsGroupProperties(IDetailLayoutBuilder & DetailLayout,IDetailCategoryBuilder & StrandsGroupFilesCategory)
```

[Разбор связанной реализации](symbols-0655.md#sym-654280)

Комментарий исходника

```
Custom widget for material slot
```

<a id="sym-654334"></a>

## FGroomRenderingDetails::OnGenerateElementForHairGroup

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 69 · prototype

```
void FGroomRenderingDetails::OnGenerateElementForHairGroup(TSharedRef<IPropertyHandle> StructProperty,int32 GroupIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

[Разбор связанной реализации](symbols-0655.md#sym-654309)

<a id="sym-654335"></a>

## FGroomRenderingDetails::OnGenerateElementForLODs

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 70 · prototype

```
void FGroomRenderingDetails::OnGenerateElementForLODs(TSharedRef<IPropertyHandle> StructProperty,int32 LODIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout,int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654304)

<a id="sym-654336"></a>

## FGroomRenderingDetails::OnGenerateElementForBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 71 · prototype

```
void FGroomRenderingDetails::OnGenerateElementForBindingAsset(TSharedRef<IPropertyHandle> StructProperty,int32 BindingIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

[Разбор связанной реализации](symbols-0655.md#sym-654313)

<a id="sym-654337"></a>

## FGroomRenderingDetails::OnSetObject

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 74 · prototype

```
void FGroomRenderingDetails::OnSetObject(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654314)

Комментарий исходника

```
Display custom thumbnail for material
```

<a id="sym-654338"></a>

## FGroomRenderingDetails::OnGetObjectPath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 75 · prototype

```
FString FGroomRenderingDetails::OnGetObjectPath(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654315)

<a id="sym-654339"></a>

## FGroomRenderingDetails::GetReplaceVisibility

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 76 · prototype

```
bool FGroomRenderingDetails::GetReplaceVisibility(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654316)

<a id="sym-654340"></a>

## FGroomRenderingDetails::OnResetToBaseClicked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 77 · prototype

```
void FGroomRenderingDetails::OnResetToBaseClicked(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0655.md#sym-654317)

<a id="sym-654341"></a>

## FGroomRenderingDetails::CreateMaterialSwatch

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 78 · prototype

```
TSharedRef<SWidget> FGroomRenderingDetails::CreateMaterialSwatch(const TSharedPtr<FAssetThumbnailPool> & ThumbnailPool,int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654318)

<a id="sym-654342"></a>

## FGroomRenderingDetails::MakeGroupNameCustomization

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 80 · prototype

```
TSharedRef<SWidget> FGroomRenderingDetails::MakeGroupNameCustomization(int32 GroupIndex,const FLinearColor & GroupColor)
```

[Разбор связанной реализации](symbols-0655.md#sym-654308)

<a id="sym-654343"></a>

## FGroomRenderingDetails::MakeGroupNameButtonCustomization

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 81 · prototype

```
TSharedRef<SWidget> FGroomRenderingDetails::MakeGroupNameButtonCustomization(int32 GroupIndex,FProperty * Property)
```

[Разбор связанной реализации](symbols-0655.md#sym-654305)

<a id="sym-654344"></a>

## FGroomRenderingDetails::OnRemoveLODClicked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 83 · prototype

```
FReply FGroomRenderingDetails::OnRemoveLODClicked(int32 GroupIndex,int32 LODIndex,FProperty * Property)
```

[Разбор связанной реализации](symbols-0655.md#sym-654301)

<a id="sym-654345"></a>

## FGroomRenderingDetails::OnAddLODClicked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 84 · prototype

```
FReply FGroomRenderingDetails::OnAddLODClicked(int32 GroupIndex,FProperty * Property)
```

[Разбор связанной реализации](symbols-0655.md#sym-654302)

<a id="sym-654346"></a>

## FGroomRenderingDetails::OnRemoveGroupClicked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 85 · prototype

```
FReply FGroomRenderingDetails::OnRemoveGroupClicked(int32 GroupIndex,FProperty * Property)
```

[Разбор связанной реализации](symbols-0655.md#sym-654286)

<a id="sym-654347"></a>

## FGroomRenderingDetails::OnAddGroup

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 86 · prototype

```
FReply FGroomRenderingDetails::OnAddGroup(FProperty * Property)
```

[Разбор связанной реализации](symbols-0655.md#sym-654281)

<a id="sym-654348"></a>

## FGroomRenderingDetails::OnRefreshCards

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 87 · prototype

```
FReply FGroomRenderingDetails::OnRefreshCards(int32 GroupIndex,FProperty * Property)
```

Реализация для этой записи пока не установлена.

<a id="sym-654349"></a>

## FGroomRenderingDetails::OnSaveCards

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 88 · prototype

```
FReply FGroomRenderingDetails::OnSaveCards(int32 GroupIndex,FProperty * Property)
```

Реализация для этой записи пока не установлена.

<a id="sym-654350"></a>

## FGroomRenderingDetails::OnGenerateCardDataUsingPlugin

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 89 · prototype

```
FReply FGroomRenderingDetails::OnGenerateCardDataUsingPlugin(int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654303)

<a id="sym-654351"></a>

## FGroomRenderingDetails::OnSelectBinding

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 90 · prototype

```
FReply FGroomRenderingDetails::OnSelectBinding(int32 BindingIndex,FProperty * Property)
```

[Разбор связанной реализации](symbols-0655.md#sym-654282)

<a id="sym-654352"></a>

## FGroomRenderingDetails::OnGroomLODTypeChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 91 · prototype

```
void FGroomRenderingDetails::OnGroomLODTypeChanged()
```

[Разбор связанной реализации](symbols-0655.md#sym-654311)

<a id="sym-654353"></a>

## FGroomRenderingDetails::OnGroomTextureLayoutChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 92 · prototype

```
void FGroomRenderingDetails::OnGroomTextureLayoutChanged()
```

[Разбор связанной реализации](symbols-0655.md#sym-654312)

<a id="sym-654354"></a>

## FGroomRenderingDetails::AddPropertySeparator

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 94 · prototype

```
void FGroomRenderingDetails::AddPropertySeparator(FName PropertyName,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0655.md#sym-654300)

<a id="sym-654355"></a>

## FGroomRenderingDetails::ExpandStructForLOD

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 95 · prototype

```
void FGroomRenderingDetails::ExpandStructForLOD(TSharedRef<IPropertyHandle> & PropertyHandle,IDetailChildrenBuilder & ChildrenBuilder,int32 GroupIndex,int32 LODIndex,bool bOverrideReset)
```

[Разбор связанной реализации](symbols-0655.md#sym-654297)

<a id="sym-654356"></a>

## FGroomRenderingDetails::ExpandStruct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 96 · prototype

```
void FGroomRenderingDetails::ExpandStruct(TSharedPtr<IPropertyHandle> & PropertyHandle,IDetailChildrenBuilder & ChildrenBuilder,int32 GroupIndex,int32 LODIndex,bool bOverrideReset)
```

[Разбор связанной реализации](symbols-0655.md#sym-654298)

<a id="sym-654357"></a>

## FGroomRenderingDetails::ExpandStruct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 97 · prototype

```
void FGroomRenderingDetails::ExpandStruct(TSharedRef<IPropertyHandle> & PropertyHandle,IDetailChildrenBuilder & ChildrenBuilder,int32 GroupIndex,int32 LODIndex,bool bOverrideReset)
```

[Разбор связанной реализации](symbols-0655.md#sym-654299)

<a id="sym-654358"></a>

## FGroomRenderingDetails::AddPropertyWithCustomReset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 98 · prototype

```
IDetailPropertyRow & FGroomRenderingDetails::AddPropertyWithCustomReset(TSharedPtr<IPropertyHandle> & PropertyHandle,IDetailChildrenBuilder & Builder,int32 GroupIndex,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654296)

<a id="sym-654359"></a>

## FGroomRenderingDetails::CommonResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 100 · prototype

```
bool FGroomRenderingDetails::CommonResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex,int32 LODIndex,bool bSetValue)
```

[Разбор связанной реализации](symbols-0655.md#sym-654293)

<a id="sym-654360"></a>

## FGroomRenderingDetails::ShouldResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 101 · prototype

```
bool FGroomRenderingDetails::ShouldResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex,int32 LODInex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654294)

<a id="sym-654361"></a>

## FGroomRenderingDetails::ResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 102 · prototype

```
void FGroomRenderingDetails::ResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654295)

<a id="sym-654362"></a>

## FGroomRenderingDetails::OnCopyGroupItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 110 · prototype

```
void FGroomRenderingDetails::OnCopyGroupItem(int32 CurrentSlot,EMaterialPanelType InType)
```

[Разбор связанной реализации](symbols-0655.md#sym-654268)

Комментарий исходника

```
Copy/Paste group
```

<a id="sym-654363"></a>

## FGroomRenderingDetails::OnCanCopyGroupItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 111 · prototype

```
bool FGroomRenderingDetails::OnCanCopyGroupItem(int32 CurrentSlot,EMaterialPanelType InType) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654269)

<a id="sym-654364"></a>

## FGroomRenderingDetails::OnPasteGroupItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 112 · prototype

```
void FGroomRenderingDetails::OnPasteGroupItem(int32 CurrentSlot,EMaterialPanelType InType)
```

[Разбор связанной реализации](symbols-0655.md#sym-654270)

<a id="sym-654365"></a>

## FGroomRenderingDetails::OnCopyLODItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 115 · prototype

```
void FGroomRenderingDetails::OnCopyLODItem(int32 CurrentSlot,int32 InLODIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654261)

Комментарий исходника

```
Copy/Paste LOD
```

<a id="sym-654366"></a>

## FGroomRenderingDetails::OnCanCopyLODItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 116 · prototype

```
bool FGroomRenderingDetails::OnCanCopyLODItem(int32 CurrentSlot,int32 InLODIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654262)

<a id="sym-654367"></a>

## FGroomRenderingDetails::OnPasteLODItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 117 · prototype

```
void FGroomRenderingDetails::OnPasteLODItem(int32 CurrentSlot,int32 InLODIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654263)

<a id="sym-654368"></a>

## FGroomRenderingDetails::CallPostEditChange

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetDetails.h, строка 119 · prototype

```
void FGroomRenderingDetails::CallPostEditChange(FProperty * PropertyChanged=nullptr)
```

[Разбор связанной реализации](symbols-0655.md#sym-654271)

<a id="sym-654369"></a>

## UGroomAssetThumbnailRenderer::CanVisualizeAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailRenderer.cpp, строка 14 · function

```
bool UGroomAssetThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 14–21

```
16 Если (UGroomAsset* GroomAsset = Cast<UGroomAsset>(Object))
18   Возвращает GroomAsset->IsValid()
20 Возвращает false
```

<a id="sym-654370"></a>

## UGroomAssetThumbnailRenderer::Draw

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailRenderer.cpp, строка 23 · function

```
void UGroomAssetThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 23–52

```
25 Если (UGroomAsset* GroomAsset = Cast<UGroomAsset>(Object); GroomAsset && GroomAsset->IsValid())
27   Если (!ThumbnailScene.IsValid() || !ensure(ThumbnailScene->GetWorld()))
29     Если (ThumbnailScene.IsValid())
31       Вызывает FlushRenderingCommands()
32       Вызывает ThumbnailScene.Reset()
35     Записывает в ThumbnailScene значение MakeUnique<FGroomAssetThumbnailScene>()
38   Вызывает ThumbnailScene->SetGroomAsset(GroomAsset)
39   Вызывает ThumbnailScene->GetScene()->UpdateSpeedTreeWind(0.0)
41   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
45   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
46   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
47   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
49   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
50   Вызывает ThumbnailScene->CleanupSceneAfterThumbnailRender()
```

<a id="sym-654371"></a>

## UGroomAssetThumbnailRenderer::BeginDestroy

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailRenderer.cpp, строка 54 · function

```
void UGroomAssetThumbnailRenderer::BeginDestroy()
```

AST · строки 54–58

```
56 Вызывает ThumbnailScene.Reset()
57 Вызывает Super::BeginDestroy()
```

<a id="sym-654372"></a>

## UGroomAssetThumbnailRenderer::CanVisualizeAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailRenderer.h, строка 19 · prototype

```
bool UGroomAssetThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0655.md#sym-654369)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-654373"></a>

## UGroomAssetThumbnailRenderer::Draw

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailRenderer.h, строка 20 · prototype

```
void UGroomAssetThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0655.md#sym-654370)

<a id="sym-654374"></a>

## UGroomAssetThumbnailRenderer::BeginDestroy

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailRenderer.h, строка 24 · prototype

```
void UGroomAssetThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0655.md#sym-654371)

Комментарий исходника

```
UObject implementation
```

<a id="sym-654375"></a>

## FGroomAssetThumbnailScene::FGroomAssetThumbnailScene

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailScene.cpp, строка 11 · function

```
FGroomAssetThumbnailScene::FGroomAssetThumbnailScene()
```

AST · строки 11–26

```
12 Инициализирует — :FThumbnailPreviewScene()
14 Записывает в bForceAllUsedMipsResident значение false
18 Объявляет — FActorSpawnParameters SpawnInfo;
19 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
20 Записывает в SpawnInfo.bNoFail значение true
21 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
22 Записывает в PreviewActor значение GetWorld()->SpawnActor<AGroomActor>(SpawnInfo)
23 Вызывает PreviewActor->GetRootComponent()->SetCanEverAffectNavigation(false)
24 Вызывает PreviewActor->GetRootComponent()->SetMobility(EComponentMobility::Movable)
25 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-654376"></a>

## FGroomAssetThumbnailScene::SetGroomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailScene.cpp, строка 28 · function

```
void FGroomAssetThumbnailScene::SetGroomAsset(UGroomAsset * GroomAsset)
```

AST · строки 28–44

```
30 Вызывает PreviewActor->GetGroomComponent()->SetGroomAsset(GroomAsset)
32 Если (ensure(GroomAsset))
34   Вызывает PreviewActor->SetActorLocation(FVector(0, 0, 0), false)
35   Вызывает PreviewActor->GetGroomComponent()->UpdateBounds()
37   Объявляет — const FBoxSphereBounds GroomAssetBounds = PreviewActor->GetGroomComponent()->Bounds;
39   Объявляет — const float BoundsZOffset = GetBoundsZOffset(GroomAssetBounds);
40   Вызывает PreviewActor->SetActorLocation(-GroomAssetBounds.Origin + FVector(0, 0, BoundsZOffset), false)
43 Вызывает PreviewActor->GetGroomComponent()->MarkRenderStateDirty()
```

<a id="sym-654377"></a>

## FGroomAssetThumbnailScene::CleanupSceneAfterThumbnailRender

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailScene.cpp, строка 46 · function

```
void FGroomAssetThumbnailScene::CleanupSceneAfterThumbnailRender()
```

AST · строки 46–50

```
48 Вызывает PreviewActor->GetGroomComponent()->SetGroomAsset(nullptr)
49 Вызывает PreviewActor->GetGroomComponent()->MarkRenderStateDirty()
```

<a id="sym-654378"></a>

## FGroomAssetThumbnailScene::GetViewMatrixParameters

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailScene.cpp, строка 52 · function

```
void FGroomAssetThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 52–84

```
54 Вызывает check(PreviewActor)
55 Вызывает check(PreviewActor->GetGroomComponent())
56 Вызывает check(PreviewActor->GetGroomComponent()->GroomAsset)
58 Объявляет — const FBoxSphereBounds GroomAssetBounds = PreviewActor->GetGroomComponent()->Bounds;
59 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(!FMath::IsNearlyZero(InFOVDegrees, SMALL_NUMBER) ? InFOVDegrees : 5.0f) * 0.5f;
62 Объявляет — const float HalfMeshSize = static_cast<float>(GroomAssetBounds.SphereRadius * 1.15);
63 Объявляет — const float BoundsZOffset = GetBoundsZOffset(GroomAssetBounds);
64 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
66 Объявляет — USceneThumbnailInfo* ThumbnailInfo = nullptr;
67 Если (USceneThumbnailInfo* GroomThumbnailInfo = Cast<USceneThumbnailInfo>(PreviewActor->GetGroomComponent()->GroomAsset->ThumbnailInfo))
69   Записывает в ThumbnailInfo значение GroomThumbnailInfo
70   Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0)
72     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
75 Иначе
77   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
80 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
81 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
82 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
83 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-654379"></a>

## FGroomAssetThumbnailScene::FGroomAssetThumbnailScene

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailScene.h, строка 13 · prototype

```
FGroomAssetThumbnailScene::FGroomAssetThumbnailScene()
```

[Разбор связанной реализации](symbols-0655.md#sym-654375)

Комментарий исходника

```
Constructor
```

<a id="sym-654380"></a>

## FGroomAssetThumbnailScene::SetGroomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailScene.h, строка 16 · prototype

```
void FGroomAssetThumbnailScene::SetGroomAsset(UGroomAsset * GroomAsset)
```

[Разбор связанной реализации](symbols-0655.md#sym-654376)

Комментарий исходника

```
Sets the groom asset to use in the next CreateView()
```

<a id="sym-654381"></a>

## FGroomAssetThumbnailScene::CleanupSceneAfterThumbnailRender

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailScene.h, строка 19 · prototype

```
void FGroomAssetThumbnailScene::CleanupSceneAfterThumbnailRender()
```

[Разбор связанной реализации](symbols-0655.md#sym-654377)

<a id="sym-654382"></a>

## FGroomAssetThumbnailScene::GetViewMatrixParameters

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomAssetThumbnailScene.h, строка 22 · prototype

```
void FGroomAssetThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654378)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-654383"></a>

## UAssetDefinition_GroomBindingAsset::GetAssetColor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingActions.cpp, строка 21 · function

```
FLinearColor UAssetDefinition_GroomBindingAsset::GetAssetColor() const
```

AST · строки 21–24

```
23 Возвращает FColor::White
```

<a id="sym-654384"></a>

## UAssetDefinition_GroomBindingAsset::LoadThumbnailInfo

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingActions.cpp, строка 26 · function

```
UThumbnailInfo * UAssetDefinition_GroomBindingAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

AST · строки 26–29

```
28 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-654385"></a>

## MenuExtension_GroomBindingAsset::ExecuteRebuildBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingActions.cpp, строка 34 · function

```
void MenuExtension_GroomBindingAsset::ExecuteRebuildBindingAsset(const FToolMenuContext & InContext)
```

AST · строки 34–64

```
36 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
38   Перебор — for (UGroomBindingAsset* BindingAsset : Context->LoadSelectedObjects<UGroomBindingAsset>())
40     Если (BindingAsset->GetGroom() && BindingAsset->HasValidTarget())
42       Вызывает BindingAsset->GetGroom()->ConditionalPostLoad()
43       Если (BindingAsset->GetGroomBindingType() == EGroomBindingMeshType::SkeletalMesh)
45         Вызывает BindingAsset->GetTargetSkeletalMesh()->ConditionalPostLoad()
46         Если (BindingAsset->GetSourceSkeletalMesh())
48           Вызывает BindingAsset->GetSourceSkeletalMesh()->ConditionalPostLoad()
51       Иначе
53         Вызывает BindingAsset->GetTargetGeometryCache()->ConditionalPostLoad()
54         Если (BindingAsset->GetSourceGeometryCache())
56           Вызывает BindingAsset->GetSourceGeometryCache()->ConditionalPostLoad()
59       Вызывает BindingAsset->BeginCacheDerivedDatas()
60       Вызывает BindingAsset->GetOutermost()->MarkPackageDirty()
```

<a id="sym-654386"></a>

## MenuExtension_GroomBindingAsset::GroomBindingRebuildAction

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingActions.cpp, строка 66 · function

```
void MenuExtension_GroomBindingAsset::GroomBindingRebuildAction(FToolMenuSection & InSection)
```

AST · строки 66–75

```
68 Объявляет — const TAttribute<FText> Label = LOCTEXT("RebuildGroomBinding", "Rebuild");
69 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("RebuildGroomBindingTooltip", "Rebuild the groom binding");
70 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions");
72 Объявляет — FToolUIAction UIAction;
73 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteRebuildBindingAsset)
74 Вызывает InSection.AddMenuEntry("GroomBinding_Rebuild", Label, ToolTip, Icon, UIAction)
```

<a id="sym-654387"></a>

## MenuExtension_GroomBindingAsset::__anon9c856e1f0102

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingActions.cpp, строка 80 · function

```
MenuExtension_GroomBindingAsset::__anon9c856e1f0102
```

Лямбда AST · строки 80–92

```
80 Захват лямбды — []
81 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UGroomBindingAsset::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { GroomBindingRebuildAction(InSection); })); }))
```

<a id="sym-654388"></a>

## MenuExtension_GroomBindingAsset::__anon9c856e1f0102::__anon9c856e1f0202

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingActions.cpp, строка 82 · function

```
MenuExtension_GroomBindingAsset::__anon9c856e1f0102::__anon9c856e1f0202()
```

Лямбда AST · строки 82–91

```
81 Захват лямбды — []
83 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
84 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UGroomBindingAsset::StaticClass());
86 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
87 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { GroomBindingRebuildAction(InSection); }))
```

<a id="sym-654389"></a>

## MenuExtension_GroomBindingAsset::__anon9c856e1f0102::__anon9c856e1f0202::__anon9c856e1f0302

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingActions.cpp, строка 88 · function

```
MenuExtension_GroomBindingAsset::__anon9c856e1f0102::__anon9c856e1f0202::__anon9c856e1f0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — []
89 Вызывает GroomBindingRebuildAction(InSection)
```

<a id="sym-654390"></a>

## UGroomBindingAssetThumbnailRenderer::CanVisualizeAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailRenderer.cpp, строка 16 · function

```
bool UGroomBindingAssetThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 16–52

```
18 Если (UGroomBindingAsset* GroomBindingAsset = Cast<UGroomBindingAsset>(Object); GroomBindingAsset->bIsValid)
20   Если (!GroomBindingAsset->GetGroom() || !GroomBindingAsset->GetGroom()->IsValid())
22     Вызывает ThumbnailTools::CacheEmptyThumbnail(Object->GetFullName(), Object->GetPackage())
23     Возвращает false
26   Объявляет — EGroomBindingMeshType BindingType = GroomBindingAsset->GetGroomBindingType();
27   Выбор ветви — switch (BindingType)
30     Ветка EGroomBindingMeshType::SkeletalMesh
32       Если (USkeletalMesh* TargetSkeletalMesh = GroomBindingAsset->GetTargetSkeletalMesh())
34         Возвращает true
36       Выходит из ближайшего цикла или switch — break;
38     Ветка EGroomBindingMeshType::GeometryCache
40       Если (UGeometryCache* TargetGeometryCache = GroomBindingAsset->GetTargetGeometryCache())
42         Возвращает true
44       Выходит из ближайшего цикла или switch — break;
46     Ветка default
47       Выходит из ближайшего цикла или switch — break;
51 Возвращает false
```

<a id="sym-654391"></a>

## UGroomBindingAssetThumbnailRenderer::Draw

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailRenderer.cpp, строка 54 · function

```
void UGroomBindingAssetThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 54–82

```
56 Если (UGroomBindingAsset* GroomBindingAsset = Cast<UGroomBindingAsset>(Object); GroomBindingAsset->bIsValid)
58   Если (!ThumbnailScene.IsValid() || !ensure(ThumbnailScene->GetWorld()))
60     Если (ThumbnailScene)
62       Вызывает FlushRenderingCommands()
63       Вызывает ThumbnailScene.Reset()
65     Записывает в ThumbnailScene значение MakeUnique<FGroomBindingAssetThumbnailScene>()
68   Вызывает ThumbnailScene->SetGroomBindingAsset(GroomBindingAsset)
69   Вызывает ThumbnailScene->GetScene()->UpdateSpeedTreeWind(0.0)
71   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
75   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
76   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
77   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
79   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
80   Вызывает ThumbnailScene->CleanupSceneAfterThumbnailRender()
```

<a id="sym-654392"></a>

## UGroomBindingAssetThumbnailRenderer::BeginDestroy

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailRenderer.cpp, строка 84 · function

```
void UGroomBindingAssetThumbnailRenderer::BeginDestroy()
```

AST · строки 84–88

```
86 Вызывает ThumbnailScene.Reset()
87 Вызывает Super::BeginDestroy()
```

<a id="sym-654393"></a>

## UGroomBindingAssetThumbnailRenderer::CanVisualizeAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailRenderer.h, строка 20 · prototype

```
bool UGroomBindingAssetThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0655.md#sym-654390)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-654394"></a>

## UGroomBindingAssetThumbnailRenderer::Draw

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailRenderer.h, строка 22 · prototype

```
void UGroomBindingAssetThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0655.md#sym-654391)

<a id="sym-654395"></a>

## UGroomBindingAssetThumbnailRenderer::BeginDestroy

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailRenderer.h, строка 26 · prototype

```
void UGroomBindingAssetThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0655.md#sym-654392)

Комментарий исходника

```
UObject implementation
```

<a id="sym-654396"></a>

## GroomBindingAssetThumbnailScene::Private::SpawnActorInThumbnailScene

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.cpp, строка 21 · function

```
ActorClassType * GroomBindingAssetThumbnailScene::Private::SpawnActorInThumbnailScene(FGroomBindingAssetThumbnailScene & ThumbnailScene)
```

AST · строки 21–32

```
23 Объявляет — FActorSpawnParameters SpawnInfo;
24 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
25 Записывает в SpawnInfo.bNoFail значение true
26 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
27 Объявляет — ActorClassType* SpawnedActor = ThumbnailScene.GetWorld()->SpawnActor<ActorClassType>(SpawnInfo);
28 Вызывает SpawnedActor->GetRootComponent()->SetCanEverAffectNavigation(false)
29 Вызывает SpawnedActor->GetRootComponent()->SetMobility(EComponentMobility::Movable)
30 Вызывает SpawnedActor->SetActorEnableCollision(false)
31 Возвращает SpawnedActor
```

<a id="sym-654397"></a>

## FGroomBindingAssetThumbnailScene::FGroomBindingAssetThumbnailScene

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.cpp, строка 35 · function

```
FGroomBindingAssetThumbnailScene::FGroomBindingAssetThumbnailScene()
```

AST · строки 35–46

```
36 Инициализирует — :FThumbnailPreviewScene()
38 Объявляет — using namespace GroomBindingAssetThumbnailScene::Private;
40 Записывает в bForceAllUsedMipsResident значение false
42 Записывает в PreviewGroomActor значение SpawnActorInThumbnailScene<AGroomActor>(*this)
43 Записывает в PreviewSkeletalMeshActor значение SpawnActorInThumbnailScene<ASkeletalMeshActor>(*this)
44 Записывает в PreviewGeometryCacheActor значение SpawnActorInThumbnailScene<AGeometryCacheActor>(*this)
```

<a id="sym-654398"></a>

## FGroomBindingAssetThumbnailScene::SetGroomBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.cpp, строка 48 · function

```
void FGroomBindingAssetThumbnailScene::SetGroomBindingAsset(UGroomBindingAsset * GroomBindingAsset)
```

AST · строки 48–103

```
50 Объявляет — using namespace GroomBindingAssetThumbnailScene::Private;
51 Если (ensure(GroomBindingAsset))
53   Записывает в CachedBindingAsset значение GroomBindingAsset
54   Объявляет — UGroomAsset* GroomAsset = GroomBindingAsset->GetGroom();
55   Вызывает PreviewGroomActor->GetGroomComponent()->SetGroomAsset(GroomAsset)
57   Объявляет — EGroomBindingMeshType BindingType = GroomBindingAsset->GetGroomBindingType();
58   Выбор ветви — switch (BindingType)
61     Ветка EGroomBindingMeshType::SkeletalMesh
63       Если (USkeletalMesh* TargetSkeletalMesh = GroomBindingAsset->GetTargetSkeletalMesh())
65         Вызывает PreviewSkeletalMeshActor->GetSkeletalMeshComponent()->SetSkeletalMesh(TargetSkeletalMesh)
66         Записывает в PreviewRootActor значение PreviewSkeletalMeshActor
69       Выходит из ближайшего цикла или switch — break;
71     Ветка EGroomBindingMeshType::GeometryCache
73       Если (UGeometryCache* TargetGeometryCache = GroomBindingAsset->GetTargetGeometryCache())
75         Вызывает PreviewGeometryCacheActor->GetGeometryCacheComponent()->SetGeometryCache(TargetGeometryCache)
76         Записывает в PreviewRootActor значение PreviewGeometryCacheActor
78       Выходит из ближайшего цикла или switch — break;
80     Ветка default
81       Выходит из ближайшего цикла или switch — break;
84   Если (PreviewRootActor != nullptr)
86     Вызывает PreviewGroomActor->AttachToActor(PreviewRootActor, FAttachmentTransformRules::SnapToTargetIncludingScale)
87     Вызывает PreviewGroomActor->GetGroomComponent()->UpdateBounds()
89   Иначе
91     Записывает в PreviewRootActor значение PreviewGroomActor
94   Вызывает PreviewRootActor->SetActorLocation(FVector::ZeroVector, false)
95   Вызывает PreviewRootActor->GetRootComponent()->UpdateBounds()
97   Вызывает PreviewGroomActor->GetGroomComponent()->MarkRenderStateDirty()
98   Если (PreviewRootActor != PreviewGroomActor)
100     Вызывает PreviewRootActor->GetRootComponent()->MarkRenderStateDirty()
```

<a id="sym-654399"></a>

## FGroomBindingAssetThumbnailScene::CleanupSceneAfterThumbnailRender

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.cpp, строка 105 · function

```
void FGroomBindingAssetThumbnailScene::CleanupSceneAfterThumbnailRender()
```

AST · строки 105–125

```
107 Если (PreviewRootActor != nullptr && PreviewGroomActor != PreviewRootActor)
109   Вызывает PreviewGroomActor->DetachFromActor(FDetachmentTransformRules::KeepRelativeTransform)
112 Записывает в PreviewRootActor значение nullptr
114 Вызывает PreviewGroomActor->GetGroomComponent()->SetGroomAsset(nullptr)
115 Вызывает PreviewGroomActor->GetGroomComponent()->MarkRenderStateDirty()
117 Вызывает PreviewSkeletalMeshActor->GetSkeletalMeshComponent()->SetSkeletalMesh(nullptr)
118 Вызывает PreviewSkeletalMeshActor->GetSkeletalMeshComponent()->EmptyOverrideMaterials()
119 Вызывает PreviewSkeletalMeshActor->GetSkeletalMeshComponent()->MarkRenderStateDirty()
121 Вызывает PreviewGeometryCacheActor->GetGeometryCacheComponent()->SetGeometryCache(nullptr)
122 Вызывает PreviewGeometryCacheActor->GetGeometryCacheComponent()->MarkRenderStateDirty()
124 Вызывает CachedBindingAsset.Reset()
```

<a id="sym-654400"></a>

## FGroomBindingAssetThumbnailScene::GetViewMatrixParameters

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.cpp, строка 127 · function

```
void FGroomBindingAssetThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 127–164

```
129 Вызывает check(PreviewGroomActor)
130 Вызывает check(PreviewGroomActor->GetGroomComponent())
131 Вызывает check(PreviewGroomActor->GetGroomComponent()->GroomAsset)
133 Вызывает check(PreviewRootActor)
134 Вызывает check(PreviewRootActor->GetRootComponent())
137 Объявляет — const FBoxSphereBounds PreviewBounds = PreviewRootActor->GetRootComponent()->Bounds;
139 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(!FMath::IsNearlyZero(InFOVDegrees, SMALL_NUMBER) ? InFOVDegrees : 5.0f) * 0.5f;
141 Объявляет — const float HalfMeshSize = static_cast<float>(PreviewBounds.SphereRadius * 1.15);
142 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewBounds);
143 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
145 Записывает в OutOrigin значение -PreviewBounds.Origin
147 Объявляет — USceneThumbnailInfo* ThumbnailInfo = nullptr;
148 Если (CachedBindingAsset.IsValid())
150   Если (USceneThumbnailInfo* BindingAssetThumbnailInfo = Cast<USceneThumbnailInfo>(CachedBindingAsset.Get()->ThumbnailInfo))
152     Записывает в ThumbnailInfo значение BindingAssetThumbnailInfo
156 Если (ThumbnailInfo == nullptr)
158   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
161 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
162 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
163 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-654401"></a>

## FGroomBindingAssetThumbnailScene::ShouldClampOrbitZoom

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.cpp, строка 166 · function

```
bool FGroomBindingAssetThumbnailScene::ShouldClampOrbitZoom() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–169

```
168 Возвращает false
```

<a id="sym-654402"></a>

## FGroomBindingAssetThumbnailScene::FGroomBindingAssetThumbnailScene

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.h, строка 18 · prototype

```
FGroomBindingAssetThumbnailScene::FGroomBindingAssetThumbnailScene()
```

[Разбор связанной реализации](symbols-0655.md#sym-654397)

Комментарий исходника

```
Constructor
```

<a id="sym-654403"></a>

## FGroomBindingAssetThumbnailScene::SetGroomBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.h, строка 21 · prototype

```
void FGroomBindingAssetThumbnailScene::SetGroomBindingAsset(UGroomBindingAsset * GroomBindingAsset)
```

[Разбор связанной реализации](symbols-0655.md#sym-654398)

Комментарий исходника

```
Sets the groom binding to use in the next CreateView()
```

<a id="sym-654404"></a>

## FGroomBindingAssetThumbnailScene::CleanupSceneAfterThumbnailRender

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.h, строка 24 · prototype

```
void FGroomBindingAssetThumbnailScene::CleanupSceneAfterThumbnailRender()
```

[Разбор связанной реализации](symbols-0655.md#sym-654399)

Комментарий исходника

```
Sets the groom binding to use in the next CreateView()
```

<a id="sym-654405"></a>

## FGroomBindingAssetThumbnailScene::GetViewMatrixParameters

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.h, строка 28 · prototype

```
void FGroomBindingAssetThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654400)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-654406"></a>

## FGroomBindingAssetThumbnailScene::ShouldClampOrbitZoom

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingAssetThumbnailScene.h, строка 30 · prototype

```
bool FGroomBindingAssetThumbnailScene::ShouldClampOrbitZoom() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654401)

<a id="sym-654407"></a>

## GetCutomizeDetailObject

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 20 · function

```
T * GetCutomizeDetailObject(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 20–31

```
22 Объявляет — T* Out = nullptr;
24 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = LayoutBuilder.GetSelectedObjects();
25 Вызывает check(SelectedObjects.Num() <= 1)
26 Если (SelectedObjects.Num() > 0)
28   Записывает в Out значение Cast<T>(SelectedObjects[0].Get())
30 Возвращает Out
```

<a id="sym-654408"></a>

## GetSkelMeshAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 33 · function

```
TArray<FName> GetSkelMeshAttributes(USkeletalMesh * SkeletalMesh)
```

AST · строки 33–50

```
35 Объявляет — TArray<FName> Out;
36 Если (SkeletalMesh)
38   Если (FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(0/*LODIndex*/))
40     Перебор — for (const FSkeletalMeshVertexAttributeInfo& Attribute : LODInfo->VertexAttributes)
42       Если (Attribute.IsEnabledForRender())
44         Вызывает Out.Add(Attribute.Name)
49 Возвращает Out
```

<a id="sym-654409"></a>

## AddBindingAttributeSelection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 53 · function

```
void AddBindingAttributeSelection(IDetailLayoutBuilder & LayoutBuilder,TSharedRef<IPropertyHandle> InBindingAttributeProperty,UObject * InObject,FGroomBindingAttributeSelection * In,EGroomBindingMeshType InBindingType,USkeletalMesh * InTargetSkeletalMesh)
```

AST · строки 53–125

```
61 Если (In && InBindingAttributeProperty->IsValidHandle())
63   Записывает в In->SelectedBindingAttribute значение 0
64   Вызывает In->BindingAttributeNames.Empty()
65   Вызывает In->BindingAttributeNames.Add(TEXT("No Attribute"))
66   Если (InBindingType == EGroomBindingMeshType::SkeletalMesh)
68     Вызывает In->BindingAttributeNames.Append(GetSkelMeshAttributes(InTargetSkeletalMesh))
71   Объявляет — IDetailPropertyRow& PropertyRow = LayoutBuilder.AddPropertyToCategory(InBindingAttributeProperty);
72   Объявляет — FDetailWidgetRow& WidgetRow = PropertyRow.CustomWidget();
74   Объявляет — TSharedPtr<SWidget> NameWidget;
75   Объявляет — TSharedPtr<SWidget> ValueWidget;
76   Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, WidgetRow)
78   Объявляет — TSharedRef<SComboBox<FName>> AttributeComboBox = SNew(SComboBox<FName>) .OptionsSource(&In->BindingAttributeNames) .OnSelectionChanged_Lambda([InObject, In, InBindingAttributeProperty](FName NewSelection, ESelectInfo::Type SelectInfo) { In->SelectedBindingAttribute = In->BindingAttributeNames.Find(NewSelection); if (UGroomBindingAsset* BindingAsset = Cast<UGroomBindingAsset>(InObject)) { if (In->BindingAttributeNames.IsValidIndex(In->SelectedBindingAttribute)) { BindingAsset->SetTargetBindingAttribute(In->BindingAttributeNames[In->SelectedBindingAttribute]); } } else if (UGroomCreateBindingOptions* BindingOptions = Cast<UGroomCreateBindingOptions>(InObject)) { if (In->BindingAttributeNames.IsValidIndex(In->SelectedBindingAttribute)) { BindingOptions->TargetBindingAttribute = In->BindingAttributeNames[In->SelectedBindingAttribute]; } } FPropertyChangedEvent PropertyUpdate(InBindingAttributeProperty->GetProperty()); InObject->PostEditChangeProperty(PropertyUpdate); }) .OnGenerateWidget_Lambda([In](FName Item) { return SNew(STextBlock).Text(FText::FromName(Item)); }) .Content() [ SNew(STextBlock) .Text_Lambda([In] { FName SelectedName = In->BindingAttributeNames.IsValidIndex(In->SelectedBindingAttribute) ? In->BindingAttributeNames[In->SelectedBindingAttribute] : NAME_None; return FText::FromName(SelectedName); }) ];
116   Операция — WidgetRow.NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ AttributeComboBox ]
```

<a id="sym-654410"></a>

## AddBindingAttributeSelection::__anon8b121f4d0102

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 81 · function

```
AddBindingAttributeSelection::__anon8b121f4d0102(FName NewSelection, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 81–101

```
80 Захват лямбды — [InObject, In, InBindingAttributeProperty]
82 Записывает в In->SelectedBindingAttribute значение In->BindingAttributeNames.Find(NewSelection)
84 Если (UGroomBindingAsset* BindingAsset = Cast<UGroomBindingAsset>(InObject))
86   Если (In->BindingAttributeNames.IsValidIndex(In->SelectedBindingAttribute))
88     Вызывает BindingAsset->SetTargetBindingAttribute(In->BindingAttributeNames[In->SelectedBindingAttribute])
91 Иначе
91   Если (UGroomCreateBindingOptions* BindingOptions = Cast<UGroomCreateBindingOptions>(InObject))
93     Если (In->BindingAttributeNames.IsValidIndex(In->SelectedBindingAttribute))
95       Записывает в BindingOptions->TargetBindingAttribute значение In->BindingAttributeNames[In->SelectedBindingAttribute]
99 Объявляет — FPropertyChangedEvent PropertyUpdate(InBindingAttributeProperty->GetProperty());
100 Вызывает InObject->PostEditChangeProperty(PropertyUpdate)
```

<a id="sym-654411"></a>

## AddBindingAttributeSelection::__anon8b121f4d0202

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 103 · function

```
AddBindingAttributeSelection::__anon8b121f4d0202(FName Item)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [In]
104 Возвращает SNew(STextBlock).Text(FText::FromName(Item))
```

<a id="sym-654412"></a>

## AddBindingAttributeSelection::__anon8b121f4d0302

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 110 · function

```
AddBindingAttributeSelection::__anon8b121f4d0302
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [In]
111 Объявляет — FName SelectedName = In->BindingAttributeNames.IsValidIndex(In->SelectedBindingAttribute) ? In->BindingAttributeNames[In->SelectedBindingAttribute] : NAME_None;
112 Возвращает FText::FromName(SelectedName)
```

<a id="sym-654413"></a>

## RefreshLayoutOnValueChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 127 · function

```
void RefreshLayoutOnValueChanged(IDetailLayoutBuilder & LayoutBuilder,TSharedRef<IPropertyHandle> Property)
```

AST · строки 127–133

```
129 Вызывает Property->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&LayoutBuilder]() { LayoutBuilder.ForceRefreshDetails(); }))
```

<a id="sym-654414"></a>

## RefreshLayoutOnValueChanged::__anon8b121f4d0402

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 130 · function

```
RefreshLayoutOnValueChanged::__anon8b121f4d0402()
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [&LayoutBuilder]
131 Вызывает LayoutBuilder.ForceRefreshDetails()
```

<a id="sym-654415"></a>

## FGroomBindingDetailsCustomization::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 138 · function

```
void FGroomBindingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 138–165

```
140 Объявляет — UGroomBindingAsset* Asset = GetCutomizeDetailObject<UGroomBindingAsset>(LayoutBuilder);
143 Если (Asset->GetGroomBindingType() == EGroomBindingMeshType::SkeletalMesh)
145   Вызывает LayoutBuilder.HideProperty(UGroomBindingAsset::GetSourceGeometryCacheMemberName())
146   Вызывает LayoutBuilder.HideProperty(UGroomBindingAsset::GetTargetGeometryCacheMemberName())
148 Иначе
150   Вызывает LayoutBuilder.HideProperty(UGroomBindingAsset::GetSourceSkeletalMeshMemberName())
151   Вызывает LayoutBuilder.HideProperty(UGroomBindingAsset::GetTargetSkeletalMeshMemberName())
155 Объявляет — TSharedRef<IPropertyHandle> GroomBindingType = LayoutBuilder.GetProperty(UGroomBindingAsset::GetGroomBindingTypeMemberName());
156 Вызывает RefreshLayoutOnValueChanged(LayoutBuilder, GroomBindingType)
159 Объявляет — TSharedRef<IPropertyHandle> TargetSkeletalMesh = LayoutBuilder.GetProperty(UGroomBindingAsset::GetTargetSkeletalMeshMemberName());
160 Вызывает RefreshLayoutOnValueChanged(LayoutBuilder, TargetSkeletalMesh)
163 Объявляет — TSharedRef<IPropertyHandle> TargetBindingAttribute = LayoutBuilder.GetProperty(UGroomBindingAsset::GetTargetBindingAttributeMemberName());
164 Вызывает AddBindingAttributeSelection(LayoutBuilder, TargetBindingAttribute, Asset, &BindingAttributeSelection, Asset->GetGroomBindingType(), Asset->GetTargetSkeletalMesh())
```

<a id="sym-654416"></a>

## FGroomBindingDetailsCustomization::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 167 · function

```
TSharedRef<IDetailCustomization> FGroomBindingDetailsCustomization::MakeInstance()
```

AST · строки 167–170

```
169 Возвращает MakeShared<FGroomBindingDetailsCustomization>()
```

<a id="sym-654417"></a>

## FGroomCreateBindingDetailsCustomization::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 175 · function

```
void FGroomCreateBindingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 175–202

```
177 Объявляет — UGroomCreateBindingOptions* Options = GetCutomizeDetailObject<UGroomCreateBindingOptions>(LayoutBuilder);
180 Если (Options->GroomBindingType == EGroomBindingMeshType::SkeletalMesh)
182   Вызывает LayoutBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, SourceGeometryCache))
183   Вызывает LayoutBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, TargetGeometryCache))
185 Иначе
187   Вызывает LayoutBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, SourceSkeletalMesh))
188   Вызывает LayoutBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, TargetSkeletalMesh))
192 Объявляет — TSharedRef<IPropertyHandle> GroomBindingType = LayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, GroomBindingType));
193 Вызывает RefreshLayoutOnValueChanged(LayoutBuilder, GroomBindingType)
196 Объявляет — TSharedRef<IPropertyHandle> TargetSkeletalMesh = LayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, TargetSkeletalMesh));
197 Вызывает RefreshLayoutOnValueChanged(LayoutBuilder, TargetSkeletalMesh)
200 Объявляет — TSharedRef<IPropertyHandle> TargetBindingAttribute = LayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, TargetBindingAttribute));
201 Вызывает AddBindingAttributeSelection(LayoutBuilder, TargetBindingAttribute, Options, &BindingAttributeSelection, Options->GroomBindingType, Options->TargetSkeletalMesh)
```

<a id="sym-654418"></a>

## FGroomCreateBindingDetailsCustomization::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 204 · function

```
TSharedRef<IDetailCustomization> FGroomCreateBindingDetailsCustomization::MakeInstance()
```

AST · строки 204–207

```
206 Возвращает MakeShared<FGroomCreateBindingDetailsCustomization>()
```

<a id="sym-654419"></a>

## FGroomHairGroomRemappingDetailsCustomization::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 212 · function

```
void FGroomHairGroomRemappingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 212–230

```
214 Объявляет — UGroomHairGroupsMapping* Mapping = GetCutomizeDetailObject<UGroomHairGroupsMapping>(LayoutBuilder);
216 Вызывает LayoutBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UGroomHairGroupsMapping, OldToNewGroupIndexMapping))
217 Вызывает LayoutBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UGroomHairGroupsMapping, NewToOldGroupIndexMapping))
218 Вызывает LayoutBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UGroomHairGroupsMapping, OldGroupNames))
220 Объявляет — TSharedRef<IPropertyHandle> Property = LayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UGroomHairGroupsMapping, NewGroupNames), UGroomHairGroupsMapping::StaticClass());
221 Если (Property->IsValidHandle())
223   Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShareable(new FDetailArrayBuilder(Property, false, false, false));
224   Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset, &LayoutBuilder, Mapping))
226   Объявляет — FName CategoryName = FName(TEXT("GroupMapping"));
227   Объявляет — IDetailCategoryBuilder& GroupMappingCategory = LayoutBuilder.EditCategory(CategoryName, FText::GetEmpty(), ECategoryPriority::TypeSpecific);
228   Вызывает GroupMappingCategory.AddCustomBuilder(PropertyBuilder, false)
```

<a id="sym-654420"></a>

## FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 232 · function

```
void FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset(TSharedRef<IPropertyHandle> StructProperty,int32 InNewGroupIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout,UGroomHairGroupsMapping * InMapping)
```

AST · строки 232–280

```
234 Объявляет — FProperty* Property = StructProperty->GetProperty();
235 Объявляет — const FLinearColor Color = FLinearColor::White;
236 Операция — ChildrenBuilder.AddCustomRow(FText::FromString(TEXT("Preview"))) .NameContent() [ SNew(STextBlock) .Text(FText::FromName(InMapping->NewGroupNames[InNewGroupIndex])) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&InMapping->GetOldGroupNames()) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InItem) { return SNew(STextBlock) .Text(FText::FromString(*InItem)); }) .OnSelectionChanged_Lambda([InNewGroupIndex, InMapping](TSharedPtr<FString> InItem, ESelectInfo::Type SelectInfo) { FName Item = FName(*InItem); int32 OldGroupIndex = 0; for (FName OldName : InMapping->OldGroupNames) { if (OldName == Item) { break; } ++OldGroupIndex; } InMapping->SetIndex(InNewGroupIndex, OldGroupIndex); }) [ SNew(STextBlock) .Text_Lambda([InNewGroupIndex, InMapping] { FText OldText = FText::FromString(TEXT("Default")); int32 OldIndex = InMapping->NewToOldGroupIndexMapping[InNewGroupIndex]; if (InMapping->OldGroupNames.IsValidIndex(OldIndex)) { OldText = FText::FromName(InMapping->OldGroupNames[OldIndex]); } return OldText; }) ] ]
```

<a id="sym-654421"></a>

## FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset::__anon8b121f4d0502

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 248 · function

```
FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset::__anon8b121f4d0502(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 248–251

```
247 Захват лямбды — []
249 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem))
```

<a id="sym-654422"></a>

## FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset::__anon8b121f4d0602

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 253 · function

```
FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset::__anon8b121f4d0602(TSharedPtr<FString> InItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 253–265

```
252 Захват лямбды — [InNewGroupIndex, InMapping]
254 Объявляет — FName Item = FName(*InItem);
255 Объявляет — int32 OldGroupIndex = 0;
256 Перебор — for (FName OldName : InMapping->OldGroupNames)
258   Если (OldName == Item)
260     Выходит из ближайшего цикла или switch — break;
262   Операция — ++OldGroupIndex
264 Вызывает InMapping->SetIndex(InNewGroupIndex, OldGroupIndex)
```

<a id="sym-654423"></a>

## FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset::__anon8b121f4d0702

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 269 · function

```
FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset::__anon8b121f4d0702
```

Лямбда AST · строки 269–277

```
268 Захват лямбды — [InNewGroupIndex, InMapping]
270 Объявляет — FText OldText = FText::FromString(TEXT("Default"));
271 Объявляет — int32 OldIndex = InMapping->NewToOldGroupIndexMapping[InNewGroupIndex];
272 Если (InMapping->OldGroupNames.IsValidIndex(OldIndex))
274   Записывает в OldText значение FText::FromName(InMapping->OldGroupNames[OldIndex])
276 Возвращает OldText
```

<a id="sym-654424"></a>

## FGroomHairGroomRemappingDetailsCustomization::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.cpp, строка 282 · function

```
TSharedRef<IDetailCustomization> FGroomHairGroomRemappingDetailsCustomization::MakeInstance()
```

AST · строки 282–285

```
284 Возвращает MakeShared<FGroomHairGroomRemappingDetailsCustomization>()
```

<a id="sym-654425"></a>

## FGroomBindingDetailsCustomization::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.h, строка 21 · prototype

```
void FGroomBindingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-0655.md#sym-654415)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-654426"></a>

## FGroomBindingDetailsCustomization::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FGroomBindingDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0655.md#sym-654416)

Комментарий исходника

```
End IDetailCustomization interface
```

<a id="sym-654427"></a>

## FGroomCreateBindingDetailsCustomization::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.h, строка 31 · prototype

```
void FGroomCreateBindingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-0655.md#sym-654417)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-654428"></a>

## FGroomCreateBindingDetailsCustomization::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.h, строка 33 · prototype

```
TSharedRef<IDetailCustomization> FGroomCreateBindingDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0655.md#sym-654418)

Комментарий исходника

```
End IDetailCustomization interface
```

<a id="sym-654429"></a>

## FGroomHairGroomRemappingDetailsCustomization::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.h, строка 41 · prototype

```
void FGroomHairGroomRemappingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-0655.md#sym-654419)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-654430"></a>

## FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.h, строка 42 · prototype

```
void FGroomHairGroomRemappingDetailsCustomization::OnGenerateElementForBindingAsset(TSharedRef<IPropertyHandle> StructProperty,int32 InIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout,UGroomHairGroupsMapping * InMapping)
```

[Разбор связанной реализации](symbols-0655.md#sym-654420)

<a id="sym-654431"></a>

## FGroomHairGroomRemappingDetailsCustomization::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingDetailsCustomization.h, строка 44 · prototype

```
TSharedRef<IDetailCustomization> FGroomHairGroomRemappingDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0655.md#sym-654424)

Комментарий исходника

```
End IDetailCustomization interface
```

<a id="sym-654432"></a>

## UGroomBindingFactory::UGroomBindingFactory

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingFactory.cpp, строка 8 · function

```
UGroomBindingFactory::UGroomBindingFactory()
```

AST · строки 8–16

```
10 Записывает в SupportedClass значение UGroomBindingAsset::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
14 Записывает в bText значение false
15 Записывает в bEditorImport значение true
```

<a id="sym-654433"></a>

## UGroomBindingFactory::FactoryCreateNew

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomBindingFactory.cpp, строка 18 · function

```
UObject * UGroomBindingFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 18–28

```
20 Объявляет — UGroomBindingAsset* GroomBinding = NewObject<UGroomBindingAsset>(InParent, InName, Flags | RF_Transactional);
21 Вызывает GroomBinding->SetGroom(nullptr)
22 Вызывает GroomBinding->SetTargetSkeletalMesh(nullptr)
23 Вызывает GroomBinding->SetSourceSkeletalMesh(nullptr)
24 Вызывает GroomBinding->SetNumInterpolationPoints(100)
25 Вызывает GroomBinding->SetMatchingSection(0)
27 Возвращает GroomBinding
```

<a id="sym-654434"></a>

## UAssetDefinition_GroomCacheAsset::GetAssetColor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheActions.cpp, строка 9 · function

```
FLinearColor UAssetDefinition_GroomCacheAsset::GetAssetColor() const
```

AST · строки 9–12

```
11 Возвращает FColor::White
```

<a id="sym-654435"></a>

## UAssetDefinition_GroomCacheAsset::GetResolvedSourceFilePaths

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheActions.cpp, строка 14 · function

```
void UAssetDefinition_GroomCacheAsset::GetResolvedSourceFilePaths(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFilePaths) const
```

AST · строки 14–24

```
16 Перебор — for (UObject* Asset : TypeAssets)
18   Объявляет — const UGroomCache* GroomCache = Cast<UGroomCache>(Asset);
19   Если (GroomCache && GroomCache->AssetImportData)
21     Вызывает GroomCache->AssetImportData->ExtractFilenames(OutSourceFilePaths)
```

<a id="sym-654436"></a>

## FGroomCacheImportSettingsCustomization::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImportSettingsCustomization.cpp, строка 8 · function

```
TSharedRef<IPropertyTypeCustomization> FGroomCacheImportSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGroomCacheImportSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает MakeShareable(new FGroomCacheImportSettingsCustomization)
```

<a id="sym-654437"></a>

## FGroomCacheImportSettingsCustomization::CustomizeChildren

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImportSettingsCustomization.cpp, строка 13 · function

```
void FGroomCacheImportSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 13–46

```
15 Объявляет — TArray<void*> StructPtrs;
16 Вызывает StructPropertyHandle->AccessRawData(StructPtrs)
17 Если (StructPtrs.Num() == 1)
19   Записывает в Settings значение (FGroomCacheImportSettings*)StructPtrs[0]
22 Объявляет — uint32 NumChildren;
23 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
24 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
26   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
28   Объявляет — int32 VisibleType = 0;
29   Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FGroomCacheImportSettings, GroomAsset))
32     Записывает в VisibleType значение 1
34   Иначе
34     Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FGroomCacheImportSettings, ImportType) || ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FGroomCacheImportSettings, FrameStart) || ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FGroomCacheImportSettings, FrameEnd) || ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FGroomCacheImportSettings, bSkipEmptyFrames))
40       Записывает в VisibleType значение 2
43   Объявляет — IDetailPropertyRow& Property = StructBuilder.AddProperty(ChildHandle);
44   Вызывает Property.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FGroomCacheImportSettingsCustomization::ArePropertiesVisible, VisibleType)))
```

<a id="sym-654438"></a>

## FGroomCacheImportSettingsCustomization::ArePropertiesVisible

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImportSettingsCustomization.cpp, строка 48 · function

```
EVisibility FGroomCacheImportSettingsCustomization::ArePropertiesVisible(const int32 VisibleType) const
```

AST · строки 48–61

```
50 Если (VisibleType == 1 && Settings)
54   Возвращает Settings->bImportGroomAsset || !Settings->bImportGroomCache ? EVisibility::Collapsed : EVisibility::Visible
56 Иначе
56   Если (VisibleType == 2 && Settings)
58     Возвращает !Settings->bImportGroomCache ? EVisibility::Collapsed : EVisibility::Visible
60 Возвращает EVisibility::Visible
```

<a id="sym-654439"></a>

## FGroomCacheImportSettingsCustomization::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImportSettingsCustomization.h, строка 11 · prototype

```
TSharedRef<IPropertyTypeCustomization> FGroomCacheImportSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0655.md#sym-654436)

<a id="sym-654440"></a>

## FGroomCacheImportSettingsCustomization::FGroomCacheImportSettingsCustomization

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImportSettingsCustomization.h, строка 13 · function

```
FGroomCacheImportSettingsCustomization::FGroomCacheImportSettingsCustomization()
```

AST · строки 13–13

```
13 Инициализирует — : Settings(nullptr)
13 Пустое тело функции.
```

<a id="sym-654441"></a>

## FGroomCacheImportSettingsCustomization::CustomizeHeader

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImportSettingsCustomization.h, строка 16 · function

```
void FGroomCacheImportSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-654442"></a>

## FGroomCacheImportSettingsCustomization::CustomizeChildren

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImportSettingsCustomization.h, строка 17 · prototype

```
void FGroomCacheImportSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0655.md#sym-654437)

<a id="sym-654443"></a>

## FGroomCacheImportSettingsCustomization::ArePropertiesVisible

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImportSettingsCustomization.h, строка 21 · prototype

```
EVisibility FGroomCacheImportSettingsCustomization::ArePropertiesVisible(const int32 VisibleType) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654438)

<a id="sym-654444"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImporter.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGroomCacheImporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-654445"></a>

## CreateGroomCache

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImporter.cpp, строка 21 · function

```
UGroomCache * CreateGroomCache(EGroomCacheType Type,UObject * & InParent,const FString & ObjectName,const EObjectFlags Flags)
```

AST · строки 21–93

```
24 Объявляет — UPackage* Package = nullptr;
25 Объявляет — FString SanitizedObjectName = ObjectName;
26 Если (InParent != GetTransientPackage())
29   Объявляет — FString NewPackageName = InParent->GetOutermost()->GetName();
30   Если (!NewPackageName.EndsWith(ObjectName))
33     Если (NewPackageName.EndsWith("_strands_cache"))
35       Вызывает NewPackageName.RemoveFromEnd("_strands_cache")
37     Иначе
37       Если (NewPackageName.EndsWith("_guides_cache"))
39         Вызывает NewPackageName.RemoveFromEnd("_guides_cache")
43     Обновляет NewPackageName операцией += с TEXT("_") + ObjectName
46   Записывает в NewPackageName значение UPackageTools::SanitizePackageName(NewPackageName)
49   Записывает в Package значение CreatePackage(*NewPackageName)
51   Объявляет — FString CompoundObjectName = FPackageName::GetShortName(NewPackageName);
52   Записывает в SanitizedObjectName значение ObjectTools::SanitizeObjectName(CompoundObjectName)
54   Объявляет — UGroomCache* ExistingTypedObject = FindObject<UGroomCache>(Package, *SanitizedObjectName);
55   Объявляет — UObject* ExistingObject = FindObject<UObject>(Package, *SanitizedObjectName);
57   Если (ExistingTypedObject != nullptr)
59     Вызывает ExistingTypedObject->PreEditChange(nullptr)
60     Возвращает ExistingTypedObject
62   Иначе
62     Если (ExistingObject != nullptr)
66       Объявляет — const bool bDeleteSucceeded = ObjectTools::DeleteSingleObject(ExistingObject);
68       Если (bDeleteSucceeded)
71         Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
74         Записывает в Package значение CreatePackage(*NewPackageName)
75         Записывает в InParent значение Package
77       Иначе
80         Возвращает nullptr
84 Иначе
86   Записывает в Package значение GetTransientPackage()
89 Объявляет — UGroomCache* GroomCache = NewObject<UGroomCache>(Package, FName(*SanitizedObjectName), Flags | RF_Public);
90 Вызывает GroomCache->Initialize(Type)
92 Возвращает GroomCache
```

<a id="sym-654446"></a>

## FGroomCacheImporter::ProcessToGroomCache

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImporter.cpp, строка 95 · function

```
UGroomCache * FGroomCacheImporter::ProcessToGroomCache(FGroomCacheProcessor & Processor,const FGroomAnimationInfo & AnimInfo,FHairImportContext & ImportContext,const FString & ObjectNameSuffix)
```

AST · строки 95–104

```
97 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGroomCacheImporter::ProcessToGroomCache)
98 Если (UGroomCache* GroomCache = CreateGroomCache(Processor.GetType(), ImportContext.Parent, ObjectNameSuffix, ImportContext.Flags))
100   Вызывает UE::Groom::BuildGroomCache(Processor, AnimInfo, GroomCache)
101   Возвращает GroomCache
103 Возвращает nullptr
```

<a id="sym-654447"></a>

## FGroomCacheImporter::ImportGroomCache

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImporter.cpp, строка 106 · function

```
TArray<UGroomCache * > FGroomCacheImporter::ImportGroomCache(const FString & SourceFilename,TSharedPtr<IGroomTranslator> Translator,const FGroomAnimationInfo & AnimInfo,FHairImportContext & HairImportContext,UGroomAsset * GroomAssetForCache,EGroomCacheImportType ImportType)
```

AST с фрагментами · строки 106–269

```
108 Объявляет — bool bSuccess = true;
109 Объявляет — bool bGuidesOnly = false;
111 Объявляет — const bool bImportStrandsCache = (EnumHasAnyFlags(ImportType, EGroomCacheImportType::Strands));
112 Объявляет — const bool bImportGuidesCache = (EnumHasAnyFlags(ImportType, EGroomCacheImportType::Guides));
114 Объявляет — FGroomCacheProcessor StrandsProcessor(EGroomCacheType::Strands, AnimInfo.Attributes);
115 Объявляет — FGroomCacheProcessor GuidesProcessor(EGroomCacheType::Guides, AnimInfo.Attributes);
116 Если (Translator->BeginTranslation(SourceFilename))
119   Объявляет — const int32 NumFrames = AnimInfo.NumFrames + 1;
120   Объявляет — FScopedSlowTask SlowTask(NumFrames, LOCTEXT("ImportGroomCache", "Importing GroomCache frames"));
121   Вызывает SlowTask.MakeDialog()
123   Объявляет — const TArray<FHairGroupPlatformData>& GroupPlatformData = GroomAssetForCache->GetHairGroupsPlatformData();
126   Цикл — for (int32 FrameIndex = AnimInfo.StartFrame; FrameIndex < AnimInfo.EndFrame + 1; ++FrameIndex)
128     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGroomCacheImporter::ImportGroomCache::OneFrame)
130     Объявляет — const uint32 CurrentFrame = FrameIndex - AnimInfo.StartFrame;
132     Объявляет — FTextBuilder TextBuilder;
133     Вызывает TextBuilder.AppendLineFormat(LOCTEXT("ImportGroomCacheFrame", "Importing GroomCache frame {0} of {1}"), FText::AsNumber(CurrentFrame), FText::AsNumber(NumFrames))
134     Вызывает SlowTask.EnterProgressFrame(1.f, TextBuilder.ToText())
136     Объявляет — FHairDescription FrameHairDescription;
137     Если (Translator->Translate(FrameIndex * AnimInfo.SecondsPerFrame, FrameHairDescription, HairImportContext.ImportOptions->ConversionSettings))
139       Объявляет — FHairDescriptionGroups HairDescriptionGroups;
142       Если (!FGroomBuilder::BuildHairDescriptionGroups(FrameHairDescription, HairDescriptionGroups, false /*bAllowAddEndControlPoint*/))
144         Записывает в bSuccess значение false
145         Выходит из ближайшего цикла или switch — break;
148       Объявляет — const uint32 GroupCount = HairDescriptionGroups.HairGroups.Num();
150       Если (GroupCount != GroupPlatformData.Num())
152         Записывает в bSuccess значение false
153         Вызывает UE_LOGF(LogGroomCacheImporter, Warning, "GroomCache does not have the same number of groups as the static groom (%d instead of %d). Aborting GroomCache import.", GroupCount, GroupPlatformData.Num())
155         Выходит из ближайшего цикла или switch — break;
158       Объявляет — TArray<FHairGroupInfoWithVisibility> HairGroupsInfo = GroomAssetForCache->GetHairGroupsInfo();
159       Объявляет — TArray<FGroomCacheInputData> CacheInputDatas;
160       Вызывает CacheInputDatas.SetNum(GroupCount)
161       Цикл — for (uint32 GroupIndex = 0; GroupIndex < GroupCount; ++GroupIndex)
163         Вызывает FGroomBuilder::BuildData( HairDescriptionGroups.HairGroups[GroupIndex], GroomAssetForCache->GetHairGroupsInterpolation()[GroupIndex], HairGroupsInfo[GroupIndex], CacheInputDatas[GroupIndex].Strands, CacheInputDatas[GroupIndex].Guides)
172       Цикл — for (uint32 GroupIndex = 0; GroupIndex < GroupCount; ++GroupIndex)
174         Если (bImportStrandsCache)
180           Объявляет — const bool bHasExtraPoint = GroupPlatformData[GroupIndex].Strands.BulkData.HasFlags(FHairStrandsBulkData::DataFlags_HasExtraEndingPoint);
181           Объявляет — const uint32 ExtraControlPointCount = bHasExtraPoint ? CacheInputDatas[GroupIndex].Strands.GetNumCurves() : 0u;
183           Объявляет — const bool bCurveCountMatch = CacheInputDatas[GroupIndex].Strands.GetNumCurves() == GroupPlatformData[GroupIndex].Strands.BulkData.GetNumCurves();
184           Объявляет — const bool bPointCountMatch = CacheInputDatas[GroupIndex].Strands.GetNumPoints() + ExtraControlPointCount == GroupPlatformData[GroupIndex].Strands.BulkData.GetNumPoints();
186           Если (!bCurveCountMatch || !bPointCountMatch)
188             Записывает в bSuccess значение false
189             Операция — UE_LOG(LogGroomCacheImporter, Warning, TEXT("GroomCache frame %d does not have the same number of curves (%u) \
								or vertices (%u) for the strands as the static groom (%u and %u respectively). Aborting GroomCache import."), FrameIndex, CacheInputDatas[GroupIndex].Strands.GetNumCurves(), CacheInputDatas[GroupIndex].Strands.GetNumPoints(), GroupPlatformData[GroupIndex].Strands.BulkData.GetNumCurves(), GroupPlatformData[GroupIndex].Strands.BulkData.GetNumPoints()
193             Выходит из ближайшего цикла или switch — break;
197         Если (bImportGuidesCache)
199           Если (CacheInputDatas[GroupIndex].Strands.GetNumPoints() == 0)
201             Записывает в bGuidesOnly значение true
204           Объявляет — const bool bHasExtraPoint = GroupPlatformData[GroupIndex].Guides.BulkData.HasFlags(FHairStrandsBulkData::DataFlags_HasExtraEndingPoint);
205           Объявляет — const uint32 ExtraControlPointCount = bHasExtraPoint ? CacheInputDatas[GroupIndex].Guides.GetNumCurves() : 0u;
207           Объявляет — const bool bCurveCountMatch = CacheInputDatas[GroupIndex].Guides.GetNumCurves() == GroupPlatformData[GroupIndex].Guides.BulkData.GetNumCurves();
208           Объявляет — const bool bPointCountMatch = CacheInputDatas[GroupIndex].Guides.GetNumPoints() + ExtraControlPointCount == GroupPlatformData[GroupIndex].Guides.BulkData.GetNumPoints();
210           Если (!bCurveCountMatch || !bPointCountMatch)
212             Записывает в bSuccess значение false
213             Операция — UE_LOG(LogGroomCacheImporter, Warning, TEXT("GroomCache frame %d does not have the same number of curves (%u) \
								or vertices (%u) for the guides as the static groom (%u and %u respectively). Aborting GroomCache import."), FrameIndex, CacheInputDatas[GroupIndex].Guides.GetNumCurves(), CacheInputDatas[GroupIndex].Guides.GetNumPoints(), GroupPlatformData[GroupIndex].Guides.BulkData.GetNumCurves(), GroupPlatformData[GroupIndex].Guides.BulkData.GetNumPoints()
217             Выходит из ближайшего цикла или switch — break;
222       Если (!bSuccess)
224         Выходит из ближайшего цикла или switch — break;
228       Если (bImportStrandsCache && !bGuidesOnly)
230         Вызывает StrandsProcessor.AddGroomSample(MoveTemp(CacheInputDatas))
233       Если (bImportGuidesCache)
235         Вызывает GuidesProcessor.AddGroomSample(MoveTemp(CacheInputDatas))
240 Иначе
242   Записывает в bSuccess значение false
244 Вызывает Translator->EndTranslation()
246 Объявляет — TArray<UGroomCache*> GroomCaches;
247 Если (bSuccess)
250   Если (bImportStrandsCache && !bGuidesOnly)
252     Объявляет — UGroomCache* GroomCache = ProcessToGroomCache(StrandsProcessor, AnimInfo, HairImportContext, "strands_cache");
253     Если (GroomCache)
255       Вызывает GroomCaches.Add(GroomCache)
259   Если (bImportGuidesCache)
261     Объявляет — UGroomCache* GroomCache = ProcessToGroomCache(GuidesProcessor, AnimInfo, HairImportContext, "guides_cache");
262     Если (GroomCache)
264       Вызывает GroomCaches.Add(GroomCache)
268 Возвращает GroomCaches
```

<a id="sym-654448"></a>

## FGroomCacheImporter::SetupImportSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImporter.cpp, строка 271 · function

```
void FGroomCacheImporter::SetupImportSettings(FGroomCacheImportSettings & ImportSettings,const FGroomAnimationInfo & AnimInfo)
```

AST · строки 271–284

```
275 Записывает в ImportSettings.bImportGroomCache значение ImportSettings.bImportGroomCache && AnimInfo.IsValid()
277 Если (ImportSettings.bImportGroomCache)
279   Если (ImportSettings.FrameEnd == 0)
281     Записывает в ImportSettings.FrameEnd значение AnimInfo.EndFrame
```

<a id="sym-654449"></a>

## FGroomCacheImporter::ApplyImportSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheImporter.cpp, строка 286 · function

```
void FGroomCacheImporter::ApplyImportSettings(FGroomCacheImportSettings & ImportSettings,FGroomAnimationInfo & AnimInfo)
```

AST · строки 286–334

```
290 Если (ImportSettings.bImportGroomCache)
292   Если (ImportSettings.bSkipEmptyFrames)
295     Если (ImportSettings.FrameStart > AnimInfo.StartFrame)
297       Записывает в AnimInfo.StartFrame значение ImportSettings.FrameStart
299     Иначе
301       Записывает в ImportSettings.FrameStart значение AnimInfo.StartFrame
304   Иначе
307     Записывает в AnimInfo.StartFrame значение ImportSettings.FrameStart
310   Если (ImportSettings.FrameEnd == 0)
313     Записывает в ImportSettings.FrameEnd значение AnimInfo.EndFrame
315   Иначе
318     Записывает в AnimInfo.EndFrame значение ImportSettings.FrameEnd
322   Если (ImportSettings.FrameEnd <= ImportSettings.FrameStart)
324     Записывает в ImportSettings.FrameEnd значение ImportSettings.FrameStart + 1
325     Записывает в AnimInfo.EndFrame значение ImportSettings.FrameStart + 1
329   Записывает в AnimInfo.NumFrames значение FMath::Max(AnimInfo.EndFrame - AnimInfo.StartFrame, 1)
332   Записывает в AnimInfo.Duration значение AnimInfo.NumFrames * AnimInfo.SecondsPerFrame
```

<a id="sym-654450"></a>

## AcquireGroomComponentFromObjectGuid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 26 · function

```
UGroomComponent * AcquireGroomComponentFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

AST · строки 26–46

```
28 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(Guid) : nullptr;
30 Если (AActor* Actor = Cast<AActor>(BoundObject))
32   Перебор — for (UActorComponent* Component : Actor->GetComponents())
34     Если (UGroomComponent* GroomComp = Cast<UGroomComponent>(Component))
36       Возвращает GroomComp
40 Иначе
40   Если (UGroomComponent* GroomComp = Cast<UGroomComponent>(BoundObject))
42     Возвращает GroomComp
45 Возвращает nullptr
```

<a id="sym-654451"></a>

## FGroomCacheSection::FGroomCacheSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 48 · function

```
FGroomCacheSection::FGroomCacheSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 48–53

```
49 Инициализирует — : Section(*CastChecked<UMovieSceneGroomCacheSection>(&InSection)) , Sequencer(InSequencer) , InitialFirstLoopStartOffsetDuringResize(0) , InitialStartTimeDuringResize(0)
53 Пустое тело функции.
```

<a id="sym-654452"></a>

## FGroomCacheSection::GetSectionObject

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 55 · function

```
UMovieSceneSection * FGroomCacheSection::GetSectionObject()
```

Применяет унарный оператор & к Section и возвращает результат.

AST · строки 55–58

```
57 Возвращает &Section
```

<a id="sym-654453"></a>

## FGroomCacheSection::GetSectionTitle

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 60 · function

```
FText FGroomCacheSection::GetSectionTitle() const
```

AST · строки 60–68

```
62 Если (Section.Params.GroomCache != nullptr)
64   Возвращает FText::FromString(Section.Params.GroomCache->GetName())
67 Возвращает LOCTEXT("NoGroomCacheSection", "No GroomCache")
```

<a id="sym-654454"></a>

## FGroomCacheSection::GetSectionHeight

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 70 · function

```
float FGroomCacheSection::GetSectionHeight() const
```

AST · строки 70–73

```
72 Возвращает (float)GroomCacheEditorConstants::AnimationTrackHeight
```

<a id="sym-654455"></a>

## FGroomCacheSection::OnPaintSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 75 · function

```
int32 FGroomCacheSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 75–179

```
77 Объявляет — using namespace UE::Sequencer;
79 Объявляет — const ESlateDrawEffect DrawEffects = Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
81 Объявляет — const FTimeToPixel& TimeToPixelConverter = Painter.GetTimeConverter();
83 Объявляет — int32 LayerId = Painter.PaintSectionBackground();
85 Объявляет — static const FSlateBrush* GenericDivider = FAppStyle::GetBrush("Sequencer.GenericDivider");
87 Если (!Section.HasStartFrame() || !Section.HasEndFrame())
89   Возвращает LayerId
92 Объявляет — FFrameRate TickResolution = TimeToPixelConverter.GetTickResolution();
95 Объявляет — const float AnimPlayRate = FMath::IsNearlyZero(Section.Params.PlayRate) ? 1.0f : Section.Params.PlayRate;
96 Объявляет — const float Duration = Section.Params.GetSequenceLength();
97 Объявляет — const float SeqLength = Duration - TickResolution.AsSeconds(Section.Params.StartFrameOffset + Section.Params.EndFrameOffset) / AnimPlayRate;
98 Объявляет — const float FirstLoopSeqLength = SeqLength - TickResolution.AsSeconds(Section.Params.FirstLoopStartFrameOffset) / AnimPlayRate;
100 Если (!FMath::IsNearlyZero(SeqLength, KINDA_SMALL_NUMBER) && SeqLength > 0)
102   Объявляет — float MaxOffset = Section.GetRange().Size<FFrameTime>() / TickResolution;
103   Объявляет — float OffsetTime = FirstLoopSeqLength;
104   Объявляет — float StartTime = Section.GetInclusiveStartFrame() / TickResolution;
106   Цикл с условием — while (OffsetTime < MaxOffset)
108     Объявляет — float OffsetPixel = TimeToPixelConverter.SecondsToPixel(StartTime + OffsetTime) - TimeToPixelConverter.SecondsToPixel(StartTime);
110     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId, Painter.SectionGeometry.MakeChild( FVector2D(2.f, Painter.SectionGeometry.Size.Y - 2.f), FSlateLayoutTransform(FVector2D(OffsetPixel, 1.f)) ).ToPaintGeometry(), GenericDivider, DrawEffects )
121     Обновляет OffsetTime операцией += с SeqLength
125 Объявляет — TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
126 Если (Painter.bIsSelected && SequencerPtr.IsValid())
128   Объявляет — FFrameTime CurrentTime = SequencerPtr->GetLocalTime().Time;
129   Если (Section.GetRange().Contains(CurrentTime.FrameNumber) && Section.Params.GroomCache != nullptr)
131     Объявляет — const float Time = TimeToPixelConverter.FrameToPixel(CurrentTime);
133     Объявляет — UGroomCache* GroomCache = Section.Params.GroomCache;
136     Объявляет — const float AnimTime = Section.MapTimeToAnimation(Duration, CurrentTime, TickResolution);
137     Объявляет — int32 FrameTime = GroomCache->GetFrameNumberAtTime(AnimTime, false);
138     Объявляет — FString FrameString = FString::FromInt(FrameTime);
140     Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
141     Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
142     Объявляет — FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
145     Объявляет — static const float TextOffsetPx = 10.f;
146     Объявляет — bool bDrawLeft = (Painter.SectionGeometry.Size.X - Time) < (TextSize.X + 22.f) - TextOffsetPx;
147     Объявляет — float TextPosition = bDrawLeft ? Time - TextSize.X - TextOffsetPx : Time + TextOffsetPx;
149     Объявляет — const float MajorTickHeight = 9.0f;
150     Объявляет — FVector2D TextOffset(TextPosition, Painter.SectionGeometry.Size.Y - (MajorTickHeight + TextSize.Y));
152     Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
153     Объявляет — const FVector2D BoxPadding = FVector2D(4.0f, 2.0f);
156     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId + 5, Painter.SectionGeometry.ToPaintGeometry(TextSize + 2.0f * BoxPadding, FSlateLayoutTransform(TextOffset - BoxPadding)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
165     Вызывает FSlateDrawElement::MakeText( Painter.DrawElements, LayerId + 6, Painter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, DrawEffects, DrawColor )
178 Возвращает LayerId
```

<a id="sym-654456"></a>

## FGroomCacheSection::BeginResizeSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 181 · function

```
void FGroomCacheSection::BeginResizeSection()
```

AST · строки 181–185

```
183 Записывает в InitialFirstLoopStartOffsetDuringResize значение Section.Params.FirstLoopStartFrameOffset
184 Записывает в InitialStartTimeDuringResize значение Section.HasStartFrame() ? Section.GetInclusiveStartFrame() : 0
```

<a id="sym-654457"></a>

## FGroomCacheSection::ResizeSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 187 · function

```
void FGroomCacheSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

AST · строки 187–215

```
190 Если (ResizeMode == SSRM_LeadingEdge)
192   Объявляет — FFrameRate FrameRate = Section.GetTypedOuter<UMovieScene>()->GetTickResolution();
193   Объявляет — FFrameNumber StartOffset = FrameRate.AsFrameNumber((ResizeTime - InitialStartTimeDuringResize) / FrameRate * Section.Params.PlayRate);
195   Обновляет StartOffset операцией += с InitialFirstLoopStartOffsetDuringResize
197   Если (StartOffset < 0)
200     Записывает в ResizeTime значение ResizeTime - StartOffset
202     Записывает в StartOffset значение FFrameNumber(0)
204   Иначе
207     Объявляет — const FFrameNumber SeqLength = FrameRate.AsFrameNumber(Section.Params.GetSequenceLength()) - Section.Params.StartFrameOffset - Section.Params.EndFrameOffset;
208     Записывает в StartOffset значение StartOffset % SeqLength
211   Записывает в Section.Params.FirstLoopStartFrameOffset значение StartOffset
214 Вызывает ISequencerSection::ResizeSection(ResizeMode, ResizeTime)
```

<a id="sym-654458"></a>

## FGroomCacheSection::BeginSlipSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 217 · function

```
void FGroomCacheSection::BeginSlipSection()
```

Передаёт управление BeginResizeSection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает BeginResizeSection()
```

<a id="sym-654459"></a>

## FGroomCacheSection::SlipSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 222 · function

```
void FGroomCacheSection::SlipSection(FFrameNumber SlipTime)
```

AST · строки 222–246

```
224 Объявляет — FFrameRate FrameRate = Section.GetTypedOuter<UMovieScene>()->GetTickResolution();
225 Объявляет — FFrameNumber StartOffset = FrameRate.AsFrameNumber((SlipTime - InitialStartTimeDuringResize) / FrameRate * Section.Params.PlayRate);
227 Обновляет StartOffset операцией += с InitialFirstLoopStartOffsetDuringResize
229 Если (StartOffset < 0)
232   Записывает в SlipTime значение SlipTime - StartOffset
234   Записывает в StartOffset значение FFrameNumber(0)
236 Иначе
239   Объявляет — const FFrameNumber SeqLength = FrameRate.AsFrameNumber(Section.Params.GetSequenceLength()) - Section.Params.StartFrameOffset - Section.Params.EndFrameOffset;
240   Записывает в StartOffset значение StartOffset % SeqLength
243 Записывает в Section.Params.FirstLoopStartFrameOffset значение StartOffset
245 Вызывает ISequencerSection::SlipSection(SlipTime)
```

<a id="sym-654460"></a>

## FGroomCacheSection::BeginDilateSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 248 · function

```
void FGroomCacheSection::BeginDilateSection()
```

Выполняет присваивание Section.PreviousPlayRate из Section.Params.PlayRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–251

```
250 Записывает в Section.PreviousPlayRate значение Section.Params.PlayRate
```

<a id="sym-654461"></a>

## FGroomCacheSection::DilateSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 252 · function

```
void FGroomCacheSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

AST · строки 252–256

```
254 Записывает в Section.Params.PlayRate значение Section.PreviousPlayRate / DilationFactor
255 Вызывает Section.SetRange(NewRange)
```

<a id="sym-654462"></a>

## FGroomCacheTrackEditor::FGroomCacheTrackEditor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 258 · function

```
FGroomCacheTrackEditor::FGroomCacheTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 258–260

```
259 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
260 Пустое тело функции.
```

<a id="sym-654463"></a>

## FGroomCacheTrackEditor::CreateTrackEditor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 262 · function

```
TSharedRef<ISequencerTrackEditor> FGroomCacheTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 262–265

```
264 Возвращает MakeShareable(new FGroomCacheTrackEditor(InSequencer))
```

<a id="sym-654464"></a>

## FGroomCacheTrackEditor::SupportsSequence

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 267 · function

```
bool FGroomCacheTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 267–277

```
269 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneGroomCacheTrack::StaticClass()) : ETrackSupport::Default;
271 Если (TrackSupported == ETrackSupport::NotSupported)
273   Возвращает false
276 Возвращает (InSequence && InSequence->IsA(ULevelSequence::StaticClass())) || TrackSupported == ETrackSupport::Supported
```

<a id="sym-654465"></a>

## FGroomCacheTrackEditor::SupportsType

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 279 · function

```
bool FGroomCacheTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 279–282

```
281 Возвращает Type == UMovieSceneGroomCacheTrack::StaticClass()
```

<a id="sym-654466"></a>

## FGroomCacheTrackEditor::MakeSectionInterface

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 284 · function

```
TSharedRef<ISequencerSection> FGroomCacheTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 284–289

```
286 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
288 Возвращает MakeShareable(new FGroomCacheSection(SectionObject, GetSequencer()))
```

<a id="sym-654467"></a>

## FGroomCacheTrackEditor::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 291 · function

```
FText FGroomCacheTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "GroomCacheTrackEditor_DisplayName", "Groom". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает LOCTEXT("GroomCacheTrackEditor_DisplayName", "Groom")
```

<a id="sym-654468"></a>

## FGroomCacheTrackEditor::BuildObjectBindingTrackMenu

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 296 · function

```
void FGroomCacheTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 296–316

```
298 Если (ObjectClass->IsChildOf(UGroomComponent::StaticClass()) || ObjectClass->IsChildOf(AActor::StaticClass()))
300   Объявляет — UGroomComponent* GroomComp = AcquireGroomComponentFromObjectGuid(ObjectBindings[0], GetSequencer());
302   Если (GroomComp)
304     Объявляет — UMovieSceneTrack* Track = nullptr;
306     Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "AddGroomCache", "Groom Cache"), NSLOCTEXT("Sequencer", "AddGroomCacheTooltip", "Adds a Groom Cache track."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FGroomCacheTrackEditor::BuildGroomCacheTrack, ObjectBindings, Track) ) )
```

<a id="sym-654469"></a>

## FGroomCacheTrackEditor::BuildGroomCacheTrack

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 318 · function

```
void FGroomCacheTrackEditor::BuildGroomCacheTrack(TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track)
```

AST · строки 318–341

```
320 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
322 Если (SequencerPtr.IsValid())
324   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddGroomCache_Transaction", "Add Groom Cache"));
326   Перебор — for (FGuid ObjectBinding : ObjectBindings)
328     Если (ObjectBinding.IsValid())
330       Объявляет — UObject* Object = SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding);
332       Объявляет — UGroomComponent* GroomComp = AcquireGroomComponentFromObjectGuid(ObjectBinding, GetSequencer());
334       Если (Object && GroomComp)
336         Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FGroomCacheTrackEditor::AddKeyInternal, Object, GroomComp, Track))
```

<a id="sym-654470"></a>

## FGroomCacheTrackEditor::AddKeyInternal

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 343 · function

```
FKeyPropertyResult FGroomCacheTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,UGroomComponent * GroomComp,UMovieSceneTrack * Track)
```

AST · строки 343–373

```
345 Объявляет — FKeyPropertyResult KeyPropertyResult;
347 Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
348 Объявляет — FGuid ObjectHandle = HandleResult.Handle;
349 Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
350 Если (ObjectHandle.IsValid())
352   Если (!Track)
354     Записывает в Track значение AddTrack(GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene(), ObjectHandle, UMovieSceneGroomCacheTrack::StaticClass(), NAME_None)
355     Записывает в KeyPropertyResult.bTrackCreated значение true
358   Если (ensure(Track))
360     Вызывает Track->Modify()
362     Объявляет — UMovieSceneSection* NewSection = Cast<UMovieSceneGroomCacheTrack>(Track)->AddNewAnimation(KeyTime, GroomComp);
363     Записывает в KeyPropertyResult.bTrackModified значение true
364     Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
366     Вызывает GetSequencer()->EmptySelection()
367     Вызывает GetSequencer()->SelectSection(NewSection)
368     Вызывает GetSequencer()->ThrobSectionSelection()
372 Возвращает KeyPropertyResult
```

<a id="sym-654471"></a>

## FGroomCacheTrackEditor::BuildOutlinerEditWidget

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 375 · function

```
TSharedPtr<SWidget> FGroomCacheTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 375–402

```
377 Объявляет — UGroomComponent* GroomComp = AcquireGroomComponentFromObjectGuid(ObjectBinding, GetSequencer());
379 Если (GroomComp)
381   Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencer();
383   Объявляет — auto SubMenuCallback = [this, ObjectBinding, Track]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); TArray<FGuid> ObjectBindings; ObjectBindings.Add(ObjectBinding); BuildGroomCacheTrack(ObjectBindings, Track); return MenuBuilder.MakeWidget(); };
395   Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("GroomCacheText", "Groom Cache"), FOnGetContent::CreateLambda(SubMenuCallback), Params.ViewModel)
397 Иначе
399   Возвращает TSharedPtr<SWidget>()
```

<a id="sym-654472"></a>

## FGroomCacheTrackEditor::BuildOutlinerEditWidget::__anone01344230102

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 384 · function

```
TSharedRef<SWidget> FGroomCacheTrackEditor::BuildOutlinerEditWidget::__anone01344230102()
```

Лямбда AST · строки 384–393

```
383 Захват лямбды — [this, ObjectBinding, Track]
385 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
387 Объявляет — TArray<FGuid> ObjectBindings;
388 Вызывает ObjectBindings.Add(ObjectBinding)
390 Вызывает BuildGroomCacheTrack(ObjectBindings, Track)
392 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-654473"></a>

## FGroomCacheTrackEditor::GetIconBrush

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.cpp, строка 404 · function

```
const FSlateBrush * FGroomCacheTrackEditor::GetIconBrush() const
```

AST · строки 404–407

```
406 Возвращает FSlateIconFinder::FindIconForClass(UGroomComponent::StaticClass()).GetIcon()
```

<a id="sym-654474"></a>

## FGroomCacheTrackEditor::FGroomCacheTrackEditor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 21 · prototype

```
FGroomCacheTrackEditor::FGroomCacheTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0655.md#sym-654462)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-654475"></a>

## FGroomCacheTrackEditor::~FGroomCacheTrackEditor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 24 · prototype

```
FGroomCacheTrackEditor::~FGroomCacheTrackEditor()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-654476"></a>

## FGroomCacheTrackEditor::CreateTrackEditor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 32 · prototype

```
TSharedRef<ISequencerTrackEditor> FGroomCacheTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0655.md#sym-654463)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-654477"></a>

## FGroomCacheTrackEditor::GetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 37 · prototype

```
FText FGroomCacheTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654467)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-654478"></a>

## FGroomCacheTrackEditor::BuildObjectBindingTrackMenu

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 38 · prototype

```
void FGroomCacheTrackEditor::BuildObjectBindingTrackMenu(class FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0655.md#sym-654468)

<a id="sym-654479"></a>

## FGroomCacheTrackEditor::MakeSectionInterface

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 39 · prototype

```
TSharedRef<ISequencerSection> FGroomCacheTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0655.md#sym-654466)

<a id="sym-654480"></a>

## FGroomCacheTrackEditor::SupportsSequence

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 40 · prototype

```
bool FGroomCacheTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654464)

<a id="sym-654481"></a>

## FGroomCacheTrackEditor::SupportsType

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 41 · prototype

```
bool FGroomCacheTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654465)

<a id="sym-654482"></a>

## FGroomCacheTrackEditor::BuildOutlinerEditWidget

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 42 · prototype

```
TSharedPtr<SWidget> FGroomCacheTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0655.md#sym-654471)

<a id="sym-654483"></a>

## FGroomCacheTrackEditor::GetIconBrush

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 43 · prototype

```
const FSlateBrush * FGroomCacheTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654473)

<a id="sym-654484"></a>

## FGroomCacheTrackEditor::BuildGroomCacheTrack

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 47 · prototype

```
void FGroomCacheTrackEditor::BuildGroomCacheTrack(TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0655.md#sym-654469)

<a id="sym-654485"></a>

## FGroomCacheTrackEditor::AddKeyInternal

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 50 · prototype

```
FKeyPropertyResult FGroomCacheTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,class UGroomComponent * GroomComp,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0655.md#sym-654470)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey
```

<a id="sym-654486"></a>

## FGroomCacheSection::FGroomCacheSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 62 · prototype

```
FGroomCacheSection::FGroomCacheSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0655.md#sym-654451)

Комментарий исходника

```
Constructor.
```

<a id="sym-654487"></a>

## FGroomCacheSection::~FGroomCacheSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 65 · prototype

```
FGroomCacheSection::~FGroomCacheSection()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-654488"></a>

## FGroomCacheSection::GetSectionObject

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 71 · prototype

```
UMovieSceneSection * FGroomCacheSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-0655.md#sym-654452)

<a id="sym-654489"></a>

## FGroomCacheSection::GetSectionTitle

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 72 · prototype

```
FText FGroomCacheSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654453)

<a id="sym-654490"></a>

## FGroomCacheSection::GetSectionHeight

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 73 · prototype

```
float FGroomCacheSection::GetSectionHeight() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654454)

<a id="sym-654491"></a>

## FGroomCacheSection::OnPaintSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 74 · prototype

```
int32 FGroomCacheSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654455)

<a id="sym-654492"></a>

## FGroomCacheSection::BeginResizeSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 75 · prototype

```
void FGroomCacheSection::BeginResizeSection()
```

[Разбор связанной реализации](symbols-0655.md#sym-654456)

<a id="sym-654493"></a>

## FGroomCacheSection::ResizeSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 76 · prototype

```
void FGroomCacheSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

[Разбор связанной реализации](symbols-0655.md#sym-654457)

<a id="sym-654494"></a>

## FGroomCacheSection::BeginSlipSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 77 · prototype

```
void FGroomCacheSection::BeginSlipSection()
```

[Разбор связанной реализации](symbols-0655.md#sym-654458)

<a id="sym-654495"></a>

## FGroomCacheSection::SlipSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 78 · prototype

```
void FGroomCacheSection::SlipSection(FFrameNumber SlipTime)
```

[Разбор связанной реализации](symbols-0655.md#sym-654459)

<a id="sym-654496"></a>

## FGroomCacheSection::BeginDilateSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 79 · prototype

```
void FGroomCacheSection::BeginDilateSection()
```

[Разбор связанной реализации](symbols-0655.md#sym-654460)

<a id="sym-654497"></a>

## FGroomCacheSection::DilateSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCacheTrackEditor.h, строка 80 · prototype

```
void FGroomCacheSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

[Разбор связанной реализации](symbols-0655.md#sym-654461)

<a id="sym-654498"></a>

## FGroomComponentDetailsCustomization::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 40 · function

```
TSharedRef<IDetailCustomization> FGroomComponentDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGroomComponentDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает MakeShareable(new FGroomComponentDetailsCustomization)
```

<a id="sym-654499"></a>

## FGroomComponentDetailsCustomization::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 45 · function

```
void FGroomComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 45–88

```
47 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout.GetSelectedObjects();
48 Записывает в MyDetailLayout значение nullptr
50 Объявляет — FNotifyHook* NotifyHook = DetailLayout.GetPropertyUtilities()->GetNotifyHook();
52 Объявляет — bool bEditingActor = false;
54 Объявляет — UGroomComponent* GroomComponent = nullptr;
55 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex)
57   Объявляет — UObject* TestObject = SelectedObjects[ObjectIndex].Get();
58   Если (AActor* CurrentActor = Cast<AActor>(TestObject))
60     Если (UGroomComponent* CurrentComponent = CurrentActor->FindComponentByClass<UGroomComponent>())
62       Записывает в bEditingActor значение true
63       Записывает в GroomComponent значение CurrentComponent
64       Выходит из ближайшего цикла или switch — break;
67   Иначе
67     Если (UGroomComponent* TestComponent = Cast<UGroomComponent>(TestObject))
69       Записывает в GroomComponent значение TestComponent
70       Выходит из ближайшего цикла или switch — break;
73 Записывает в GroomComponentPtr значение GroomComponent
75 Если (GroomComponentPtr.IsValid())
78   Вызывает GroomComponentPtr->UpdateHairGroupsDesc()
81   Объявляет — TSharedRef<IPropertyHandle> GroomAssetHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGroomComponent, GroomAsset));
82   Объявляет — FSimpleDelegate OnGroomAssetChangedDelegate = FSimpleDelegate::CreateSP(this, &FGroomComponentDetailsCustomization::OnGroomAssetChanged, &DetailLayout);
83   Вызывает GroomAssetHandle->SetOnPropertyValueChanged(OnGroomAssetChangedDelegate)
86 Объявляет — IDetailCategoryBuilder& HairGroupCategory = DetailLayout.EditCategory("GroomGroupsDesc", FText::GetEmpty(), ECategoryPriority::TypeSpecific);
87 Вызывает CustomizeDescGroupProperties(DetailLayout, HairGroupCategory)
```

<a id="sym-654500"></a>

## FGroomComponentDetailsCustomization::CustomizeDescGroupProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 90 · function

```
void FGroomComponentDetailsCustomization::CustomizeDescGroupProperties(IDetailLayoutBuilder & DetailLayout,IDetailCategoryBuilder & StrandsGroupFilesCategory)
```

AST · строки 90–100

```
92 Объявляет — TSharedRef<IPropertyHandle> GroupDescAssetsProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGroomComponent, GroomGroupsDesc), UGroomComponent::StaticClass());
93 Если (GroupDescAssetsProperty->IsValidHandle())
95   Объявляет — TSharedRef<FDetailArrayBuilder> GroupDescPropertyBuilder = MakeShareable(new FDetailArrayBuilder(GroupDescAssetsProperty, false, false, false));
96   Вызывает GroupDescPropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FGroomComponentDetailsCustomization::OnGenerateElementForHairGroup, &DetailLayout))
97   Вызывает GroupDescPropertyBuilder->SetDisplayName(FText::FromString(TEXT("Hair Groups")))
98   Вызывает StrandsGroupFilesCategory.AddCustomBuilder(GroupDescPropertyBuilder, false)
```

<a id="sym-654501"></a>

## AssignIfDifferentHairComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 103 · function

```
bool AssignIfDifferentHairComponent(T & Dest,const T & Src,bool bSetValue)
```

AST · строки 103–111

```
105 Объявляет — const bool bHasChanged = Dest != Src;
106 Если (bHasChanged && bSetValue)
108   Записывает в Dest значение Src
110 Возвращает bHasChanged
```

<a id="sym-654502"></a>

## FGroomComponentDetailsCustomization::CommonResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 114 · function

```
bool FGroomComponentDetailsCustomization::CommonResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex,bool bSetValue)
```

AST · строки 114–143

```
116 Объявляет — bool bHasChanged = false;
117 Если (ChildHandle == nullptr || GroomComponentPtr == nullptr || GroupIndex < 0 || GroupIndex >= GroomComponentPtr->GroomGroupsDesc.Num())
119   Возвращает bHasChanged
122 Объявляет — FName PropertyName = ChildHandle->GetProperty()->GetFName();
124 Объявляет — FHairGroupDesc Default;
125 Вызывает HAIR_RESET_COMPONENT(HairWidth)
126 Вызывает HAIR_RESET_COMPONENT(HairRootScale)
127 Вызывает HAIR_RESET_COMPONENT(HairTipScale)
128 Вызывает HAIR_RESET_COMPONENT(HairLengthScale)
129 Вызывает HAIR_RESET_COMPONENT(HairShadowDensity)
130 Вызывает HAIR_RESET_COMPONENT(HairRaytracingRadiusScale)
131 Вызывает HAIR_RESET_COMPONENT(bUseHairRaytracingGeometry)
132 Вызывает HAIR_RESET_COMPONENT(bUseStableRasterization)
133 Вызывает HAIR_RESET_COMPONENT(bScatterSceneLighting)
134 Вызывает HAIR_RESET_COMPONENT(LODBias)
136 Если (bSetValue && bHasChanged)
138   Объявляет — FScopedTransaction ScopedTransaction(NSLOCTEXT("UnrealEd", "PropertyWindowResetToDefault", "Reset to Default"));
139   Вызывает GroomComponentPtr->UpdateHairGroupsDescAndInvalidateRenderState()
142 Возвращает bHasChanged
```

<a id="sym-654503"></a>

## FGroomComponentDetailsCustomization::ShouldResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 145 · function

```
bool FGroomComponentDetailsCustomization::ShouldResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex)
```

Возвращает результат CommonResetToDefault с аргументами ChildHandle, GroupIndex, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает CommonResetToDefault(ChildHandle, GroupIndex, false)
```

<a id="sym-654504"></a>

## FGroomComponentDetailsCustomization::ResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 150 · function

```
void FGroomComponentDetailsCustomization::ResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex)
```

Передаёт управление CommonResetToDefault с аргументами ChildHandle, GroupIndex, true. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает CommonResetToDefault(ChildHandle, GroupIndex, true)
```

<a id="sym-654505"></a>

## FGroomComponentDetailsCustomization::AddPropertyWithCustomReset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 155 · function

```
void FGroomComponentDetailsCustomization::AddPropertyWithCustomReset(TSharedPtr<IPropertyHandle> & PropertyHandle,IDetailChildrenBuilder & Builder,int32 GroupIndex)
```

AST · строки 155–161

```
157 Объявляет — FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateSP(this, &FGroomComponentDetailsCustomization::ShouldResetToDefault, GroupIndex);
158 Объявляет — FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateSP(this, &FGroomComponentDetailsCustomization::ResetToDefault, GroupIndex);
159 Объявляет — FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
160 Вызывает Builder.AddProperty(PropertyHandle.ToSharedRef()).OverrideResetToDefault(ResetOverride)
```

<a id="sym-654506"></a>

## MakeHairInfoGrid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 163 · function

```
TSharedRef<SUniformGridPanel> MakeHairInfoGrid(const FSlateFontInfo & DetailFontInfo,const FHairGroupInfo & Infos)
```

AST · строки 163–216

```
165 Объявляет — TSharedRef<SUniformGridPanel> Grid = SNew(SUniformGridPanel).SlotPadding(2.0f);
168 Операция — Grid->AddSlot(0, 0) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_Curves", "Curves")) ]
176 Операция — Grid->AddSlot(1, 0) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_Guides", "Guides")) ]
184 Операция — Grid->AddSlot(2, 0) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(LOCTEXT("HairInfo_Length", "Max. Length")) ]
193 Операция — Grid->AddSlot(0, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(Infos.NumCurves)) ]
200 Операция — Grid->AddSlot(1, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(Infos.NumGuides)) ]
207 Операция — Grid->AddSlot(2, 1) // x, y .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailFontInfo) .Text(FText::AsNumber(Infos.MaxCurveLength)) ]
215 Возвращает Grid
```

<a id="sym-654507"></a>

## GetGroupNameWidget

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 219 · prototype

```
TSharedRef<SWidget> GetGroupNameWidget(const UGroomAsset * GroomAsset,int32 GroupIndex,const FLinearColor & GroupColor)
```

Комментарий исходника

```
Hair group custom display
```

<a id="sym-654508"></a>

## FGroomComponentDetailsCustomization::OnGenerateElementForHairGroup

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 220 · function

```
void FGroomComponentDetailsCustomization::OnGenerateElementForHairGroup(TSharedRef<IPropertyHandle> StructProperty,int32 GroupIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

AST · строки 220–278

```
222 Объявляет — const FSlateFontInfo DetailFontInfo = IDetailLayoutBuilder::GetDetailFont();
224 Объявляет — static const FSlateBrush* GenericBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
225 Объявляет — float OtherMargin = 2.0f;
226 Объявляет — float RightMargin = 10.0f;
228 Объявляет — const FLinearColor GroupColorBlock = GetHairGroupDebugColor(GroupIndex) * 0.75f;
230 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairInfo_Separator", "Separator")) .WholeRowContent() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(GenericBrush) .ColorAndOpacity(GroupColorBlock) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(OtherMargin, OtherMargin, RightMargin, OtherMargin) [ GetGroupNameWidget(GroomComponentPtr.IsValid() ? GroomComponentPtr->GroomAsset : nullptr, GroupIndex, FLinearColor::White) ] ] ]
256 Если (GroomComponentPtr != nullptr && GroupIndex>=0 && GroupIndex < GroomComponentPtr->GroomGroupsDesc.Num())
258   Объявляет — FHairGroupInfo Infos;
259   Если (GroomComponentPtr->GroomAsset && GroupIndex < GroomComponentPtr->GroomAsset->GetHairGroupsInfo().Num())
261     Записывает в Infos значение GroomComponentPtr->GroomAsset->GetHairGroupsInfo()[GroupIndex]
263   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HairInfo_Separator", "Separator")) .ValueContent() .HAlign(HAlign_Fill) [ MakeHairInfoGrid(DetailFontInfo, Infos) ]
271 Объявляет — uint32 ChildrenCount = 0;
272 Вызывает StructProperty->GetNumChildren(ChildrenCount)
273 Цикл — for (uint32 ChildIt = 0; ChildIt < ChildrenCount; ++ChildIt)
275   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructProperty->GetChildHandle(ChildIt);
276   Вызывает AddPropertyWithCustomReset(ChildHandle, ChildrenBuilder, GroupIndex)
```

<a id="sym-654509"></a>

## FGroomComponentDetailsCustomization::OnGroomAssetChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.cpp, строка 280 · function

```
void FGroomComponentDetailsCustomization::OnGroomAssetChanged(IDetailLayoutBuilder * LayoutBuilder)
```

Передаёт управление LayoutBuilder->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает LayoutBuilder->ForceRefreshDetails()
```

<a id="sym-654510"></a>

## FGroomComponentDetailsCustomization::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FGroomComponentDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0655.md#sym-654498)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-654511"></a>

## FGroomComponentDetailsCustomization::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.h, строка 26 · prototype

```
void FGroomComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0655.md#sym-654499)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-654512"></a>

## FGroomComponentDetailsCustomization::CustomizeDescGroupProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.h, строка 33 · prototype

```
void FGroomComponentDetailsCustomization::CustomizeDescGroupProperties(IDetailLayoutBuilder & DetailLayout,IDetailCategoryBuilder & StrandsGroupFilesCategory)
```

[Разбор связанной реализации](symbols-0655.md#sym-654500)

<a id="sym-654513"></a>

## FGroomComponentDetailsCustomization::OnGenerateElementForHairGroup

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.h, строка 34 · prototype

```
void FGroomComponentDetailsCustomization::OnGenerateElementForHairGroup(TSharedRef<IPropertyHandle> StructProperty,int32 GroupIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

[Разбор связанной реализации](symbols-0655.md#sym-654508)

<a id="sym-654514"></a>

## FGroomComponentDetailsCustomization::CommonResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.h, строка 36 · prototype

```
bool FGroomComponentDetailsCustomization::CommonResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex,bool bSetValue)
```

[Разбор связанной реализации](symbols-0655.md#sym-654502)

<a id="sym-654515"></a>

## FGroomComponentDetailsCustomization::ShouldResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.h, строка 37 · prototype

```
bool FGroomComponentDetailsCustomization::ShouldResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654503)

<a id="sym-654516"></a>

## FGroomComponentDetailsCustomization::ResetToDefault

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.h, строка 38 · prototype

```
void FGroomComponentDetailsCustomization::ResetToDefault(TSharedPtr<IPropertyHandle> ChildHandle,int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654504)

<a id="sym-654517"></a>

## FGroomComponentDetailsCustomization::AddPropertyWithCustomReset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.h, строка 39 · prototype

```
void FGroomComponentDetailsCustomization::AddPropertyWithCustomReset(TSharedPtr<IPropertyHandle> & PropertyHandle,IDetailChildrenBuilder & Builder,int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654505)

<a id="sym-654518"></a>

## FGroomComponentDetailsCustomization::OnGroomAssetChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomComponentDetailsCustomization.h, строка 40 · prototype

```
void FGroomComponentDetailsCustomization::OnGroomAssetChanged(IDetailLayoutBuilder * LayoutBuilder)
```

[Разбор связанной реализации](symbols-0655.md#sym-654509)

<a id="sym-654519"></a>

## SGroomCreateBindingOptionsWindow::Construct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.cpp, строка 26 · function

```
void SGroomCreateBindingOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 26–161

```
28 Записывает в BindingOptions значение InArgs._BindingOptions
29 Записывает в WidgetWindow значение InArgs._WidgetWindow
31 Объявляет — const FSlateFontInfo AttributeFont = FAppStyle::GetFontStyle("CurveEd.InfoFont");
32 Объявляет — const FSlateFontInfo AttributeResultFont = FAppStyle::GetFontStyle("CurveEd.InfoFont");
33 Объявляет — const FLinearColor AttributeColor(0.0f, 0.80f, 0.0f);
34 Объявляет — const FText TrueText = LOCTEXT("GroomBindingOptionsWindow_AttributeTrue", "True");
35 Объявляет — const FText FalseText = LOCTEXT("GroomBindingOptionsWindow_AttributeFalse", "False");
37 Объявляет — bool bHasRootUV = false;
38 Объявляет — FText HasRootUVText = FalseText;
39 Объявляет — FLinearColor ValidationColor(1, 1, 1);
42 Вызывает BindingOptions->GroomAsset->ConditionalPostLoad()
43 Если (UGroomAsset* GroomAsset = BindingOptions->GroomAsset.Get())
45   Объявляет — const FHairDescription HairDescription = GroomAsset->GetHairDescription();
46   Записывает в bHasRootUV значение HairDescription.HasAttribute(EHairAttribute::RootUV)
49 Если (bHasRootUV)
51   Записывает в HasRootUVText значение TrueText
52   Если (FProperty* TransferProperty = FindFProperty<FProperty>(BindingOptions->GetClass(), GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, SourceSkeletalMesh)))
52     Вызывает TransferProperty->SetMetaData(TEXT("Category"), TEXT("Conversion"))
53   Если (FProperty* TransferProperty = FindFProperty<FProperty>(BindingOptions->GetClass(), GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, MatchingSection)))
53     Вызывает TransferProperty->SetMetaData(TEXT("Category"), TEXT("Conversion"))
55 Иначе
57   Если (FProperty* TransferProperty = FindFProperty<FProperty>(BindingOptions->GetClass(), GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, SourceSkeletalMesh)))
57     Вызывает TransferProperty->SetMetaData(TEXT("Category"), TEXT("Hidden"))
58   Если (FProperty* TransferProperty = FindFProperty<FProperty>(BindingOptions->GetClass(), GET_MEMBER_NAME_CHECKED(UGroomCreateBindingOptions, MatchingSection)))
58     Вызывает TransferProperty->SetMetaData(TEXT("Category"), TEXT("Hidden"))
61 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
62 Объявляет — FDetailsViewArgs DetailsViewArgs;
63 Записывает в DetailsViewArgs.bAllowSearch значение false
64 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
65 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
66 Вызывает DetailsView->SetObject(BindingOptions)
68 Операция — this->ChildSlot [ SNew(SVerticalBox) // Root UV + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(AttributeFont) .Text(LOCTEXT("GroomOptionsWindow_HasRootUV", "Root UV: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(AttributeResultFont) .Text(HasRootUVText) .ColorAndOpacity(AttributeColor) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("CurrentFile", "Current File: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .Padding(2) .MaxHeight(500.0f) [ DetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(InArgs._ButtonLabel) .IsEnabled(this, &SGroomCreateBindingOptionsWindow::CanCreateBinding) .OnClicked(this, &SGroomCreateBindingOptionsWindow::OnCreateBinding) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SGroomCreateBindingOptionsWindow::OnCancel) ] ] ]
```

<a id="sym-654520"></a>

## SGroomCreateBindingOptionsWindow::CanCreateBinding

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.cpp, строка 163 · function

```
bool SGroomCreateBindingOptionsWindow::CanCreateBinding() const
```

AST · строки 163–167

```
165 Возвращает (BindingOptions->GroomBindingType == EGroomBindingMeshType::SkeletalMesh && BindingOptions->TargetSkeletalMesh != nullptr) || (BindingOptions->GroomBindingType == EGroomBindingMeshType::GeometryCache && BindingOptions->TargetGeometryCache != nullptr)
```

<a id="sym-654521"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.cpp, строка 177 · prototype

```
ENUM_CLASS_FLAGS(EGroomBindingOptionsVisibility)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-654522"></a>

## DisplayOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.cpp, строка 179 · function

```
TSharedPtr<SGroomCreateBindingOptionsWindow> DisplayOptions(UGroomCreateBindingOptions * BindingOptions,EGroomBindingOptionsVisibility VisibilityFlag,FText WindowTitle,FText InButtonLabel)
```

AST · строки 179–207

```
181 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .SizingRule(ESizingRule::Autosized);
185 Объявляет — TSharedPtr<SGroomCreateBindingOptionsWindow> OptionsWindow;
187 Вызывает Window->SetContent ( SAssignNew(OptionsWindow, SGroomCreateBindingOptionsWindow) .BindingOptions(BindingOptions) .WidgetWindow(Window) // .FullPath(FText::FromString(FileName)) .ButtonLabel(InButtonLabel) )
196 Объявляет — TSharedPtr<SWindow> ParentWindow;
198 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
200   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
201   Записывает в ParentWindow значение MainFrame.GetParentWindow()
204 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
206 Возвращает OptionsWindow
```

<a id="sym-654523"></a>

## SGroomCreateBindingOptionsWindow::DisplayCreateBindingOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.cpp, строка 209 · function

```
TSharedPtr<SGroomCreateBindingOptionsWindow> SGroomCreateBindingOptionsWindow::DisplayCreateBindingOptions(UGroomCreateBindingOptions * BindingOptions)
```

AST · строки 209–212

```
211 Возвращает DisplayOptions(BindingOptions, EGroomBindingOptionsVisibility::BuildOptions, LOCTEXT("GroomBindingRebuildWindowTitle", "Groom Binding Options"), LOCTEXT("Build", "Create"))
```

<a id="sym-654524"></a>

## SGroomCreateBindingOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.h, строка 18 · function

```
SGroomCreateBindingOptionsWindow::SLATE_BEGIN_ARGS(SGroomCreateBindingOptionsWindow)
```

AST · строки 18–23

```
19 Инициализирует — : _BindingOptions(nullptr) , _WidgetWindow() , _FullPath() , _ButtonLabel()
23 Пустое тело функции.
```

<a id="sym-654525"></a>

## SGroomCreateBindingOptionsWindow::Construct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.h, строка 32 · prototype

```
void SGroomCreateBindingOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0655.md#sym-654519)

<a id="sym-654526"></a>

## SGroomCreateBindingOptionsWindow::SupportsKeyboardFocus

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.h, строка 33 · function

```
bool SGroomCreateBindingOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-654527"></a>

## SGroomCreateBindingOptionsWindow::DisplayCreateBindingOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.h, строка 35 · prototype

```
TSharedPtr<SGroomCreateBindingOptionsWindow> SGroomCreateBindingOptionsWindow::DisplayCreateBindingOptions(UGroomCreateBindingOptions * BindingOptions)
```

[Разбор связанной реализации](symbols-0655.md#sym-654523)

<a id="sym-654528"></a>

## SGroomCreateBindingOptionsWindow::OnCreateBinding

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.h, строка 37 · function

```
FReply SGroomCreateBindingOptionsWindow::OnCreateBinding()
```

AST · строки 37–45

```
39 Записывает в bShouldCreate значение true
40 Если (WidgetWindow.IsValid())
42   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
44 Возвращает FReply::Handled()
```

<a id="sym-654529"></a>

## SGroomCreateBindingOptionsWindow::OnCancel

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.h, строка 47 · function

```
FReply SGroomCreateBindingOptionsWindow::OnCancel()
```

AST · строки 47–55

```
49 Записывает в bShouldCreate значение false
50 Если (WidgetWindow.IsValid())
52   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
54 Возвращает FReply::Handled()
```

<a id="sym-654530"></a>

## SGroomCreateBindingOptionsWindow::OnKeyDown

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.h, строка 57 · function

```
FReply SGroomCreateBindingOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 57–65

```
59 Если (InKeyEvent.GetKey() == EKeys::Escape)
61   Возвращает OnCancel()
64 Возвращает FReply::Unhandled()
```

<a id="sym-654531"></a>

## SGroomCreateBindingOptionsWindow::ShouldCreate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.h, строка 67 · function

```
bool SGroomCreateBindingOptionsWindow::ShouldCreate() const
```

AST · строки 67–70

```
69 Возвращает bShouldCreate
```

<a id="sym-654532"></a>

## SGroomCreateBindingOptionsWindow::SGroomCreateBindingOptionsWindow

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.h, строка 72 · function

```
SGroomCreateBindingOptionsWindow::SGroomCreateBindingOptionsWindow()
```

AST · строки 72–75

```
73 Инициализирует — : BindingOptions(nullptr) , bShouldCreate(false)
75 Пустое тело функции.
```

<a id="sym-654533"></a>

## SGroomCreateBindingOptionsWindow::CanCreateBinding

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateBindingOptionsWindow.h, строка 79 · prototype

```
bool SGroomCreateBindingOptionsWindow::CanCreateBinding() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654520)

<a id="sym-654534"></a>

## SGroomCreateFollicleMaskOptionsWindow::Construct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.cpp, строка 28 · function

```
void SGroomCreateFollicleMaskOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 28–103

```
30 Записывает в FollicleMaskOptions значение InArgs._FollicleMaskOptions
31 Записывает в WidgetWindow значение InArgs._WidgetWindow
33 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
34 Объявляет — FDetailsViewArgs DetailsViewArgs;
35 Записывает в DetailsViewArgs.bAllowSearch значение false
36 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
37 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
38 Вызывает DetailsView->SetObject(FollicleMaskOptions)
40 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("CurrentFile", "Current File: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .Padding(2) .MaxHeight(500.0f) [ DetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(InArgs._ButtonLabel) .IsEnabled(this, &SGroomCreateFollicleMaskOptionsWindow::CanCreateFollicleMask) .OnClicked(this, &SGroomCreateFollicleMaskOptionsWindow::OnCreateFollicleMask) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SGroomCreateFollicleMaskOptionsWindow::OnCancel) ] ] ]
```

<a id="sym-654535"></a>

## SGroomCreateFollicleMaskOptionsWindow::CanCreateFollicleMask

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.cpp, строка 105 · function

```
bool SGroomCreateFollicleMaskOptionsWindow::CanCreateFollicleMask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–108

```
107 Возвращает true
```

<a id="sym-654536"></a>

## DisplayOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.cpp, строка 110 · function

```
TSharedPtr<SGroomCreateFollicleMaskOptionsWindow> DisplayOptions(UGroomCreateFollicleMaskOptions * FollicleMaskOptions,FText WindowTitle,FText InButtonLabel)
```

AST · строки 110–138

```
112 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .SizingRule(ESizingRule::Autosized);
116 Объявляет — TSharedPtr<SGroomCreateFollicleMaskOptionsWindow> OptionsWindow;
118 Вызывает Window->SetContent ( SAssignNew(OptionsWindow, SGroomCreateFollicleMaskOptionsWindow) .FollicleMaskOptions(FollicleMaskOptions) .WidgetWindow(Window) // .FullPath(FText::FromString(FileName)) .ButtonLabel(InButtonLabel) )
127 Объявляет — TSharedPtr<SWindow> ParentWindow;
129 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
131   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
132   Записывает в ParentWindow значение MainFrame.GetParentWindow()
135 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
137 Возвращает OptionsWindow
```

<a id="sym-654537"></a>

## SGroomCreateFollicleMaskOptionsWindow::DisplayCreateFollicleMaskOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.cpp, строка 140 · function

```
TSharedPtr<SGroomCreateFollicleMaskOptionsWindow> SGroomCreateFollicleMaskOptionsWindow::DisplayCreateFollicleMaskOptions(UGroomCreateFollicleMaskOptions * FollicleMaskOptions)
```

AST · строки 140–143

```
142 Возвращает DisplayOptions(FollicleMaskOptions, LOCTEXT("GroomFollicleMaskWindowTitle", "Groom Follicle Mask Options"), LOCTEXT("Build", "Create"))
```

<a id="sym-654538"></a>

## SGroomCreateFollicleMaskOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.h, строка 18 · function

```
SGroomCreateFollicleMaskOptionsWindow::SLATE_BEGIN_ARGS(SGroomCreateFollicleMaskOptionsWindow)
```

AST · строки 18–23

```
19 Инициализирует — : _FollicleMaskOptions(nullptr) , _WidgetWindow() , _FullPath() , _ButtonLabel()
23 Пустое тело функции.
```

<a id="sym-654539"></a>

## SGroomCreateFollicleMaskOptionsWindow::Construct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.h, строка 32 · prototype

```
void SGroomCreateFollicleMaskOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0655.md#sym-654534)

<a id="sym-654540"></a>

## SGroomCreateFollicleMaskOptionsWindow::SupportsKeyboardFocus

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.h, строка 33 · function

```
bool SGroomCreateFollicleMaskOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-654541"></a>

## SGroomCreateFollicleMaskOptionsWindow::DisplayCreateFollicleMaskOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.h, строка 35 · prototype

```
TSharedPtr<SGroomCreateFollicleMaskOptionsWindow> SGroomCreateFollicleMaskOptionsWindow::DisplayCreateFollicleMaskOptions(UGroomCreateFollicleMaskOptions * FollicleMaskOptions)
```

[Разбор связанной реализации](symbols-0655.md#sym-654537)

<a id="sym-654542"></a>

## SGroomCreateFollicleMaskOptionsWindow::OnCreateFollicleMask

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.h, строка 37 · function

```
FReply SGroomCreateFollicleMaskOptionsWindow::OnCreateFollicleMask()
```

AST · строки 37–45

```
39 Записывает в bShouldCreate значение true
40 Если (WidgetWindow.IsValid())
42   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
44 Возвращает FReply::Handled()
```

<a id="sym-654543"></a>

## SGroomCreateFollicleMaskOptionsWindow::OnCancel

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.h, строка 47 · function

```
FReply SGroomCreateFollicleMaskOptionsWindow::OnCancel()
```

AST · строки 47–55

```
49 Записывает в bShouldCreate значение false
50 Если (WidgetWindow.IsValid())
52   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
54 Возвращает FReply::Handled()
```

<a id="sym-654544"></a>

## SGroomCreateFollicleMaskOptionsWindow::OnKeyDown

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.h, строка 57 · function

```
FReply SGroomCreateFollicleMaskOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 57–65

```
59 Если (InKeyEvent.GetKey() == EKeys::Escape)
61   Возвращает OnCancel()
64 Возвращает FReply::Unhandled()
```

<a id="sym-654545"></a>

## SGroomCreateFollicleMaskOptionsWindow::ShouldCreate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.h, строка 67 · function

```
bool SGroomCreateFollicleMaskOptionsWindow::ShouldCreate() const
```

AST · строки 67–70

```
69 Возвращает bShouldCreate
```

<a id="sym-654546"></a>

## SGroomCreateFollicleMaskOptionsWindow::SGroomCreateFollicleMaskOptionsWindow

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.h, строка 72 · function

```
SGroomCreateFollicleMaskOptionsWindow::SGroomCreateFollicleMaskOptionsWindow()
```

AST · строки 72–75

```
73 Инициализирует — : FollicleMaskOptions(nullptr) , bShouldCreate(false)
75 Пустое тело функции.
```

<a id="sym-654547"></a>

## SGroomCreateFollicleMaskOptionsWindow::CanCreateFollicleMask

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateFollicleMaskOptionsWindow.h, строка 79 · prototype

```
bool SGroomCreateFollicleMaskOptionsWindow::CanCreateFollicleMask() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654535)

<a id="sym-654548"></a>

## SGroomCreateStrandsTexturesOptionsWindow::Construct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.cpp, строка 28 · function

```
void SGroomCreateStrandsTexturesOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 28–103

```
30 Записывает в StrandsTexturesOptions значение InArgs._StrandsTexturesOptions
31 Записывает в WidgetWindow значение InArgs._WidgetWindow
33 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
34 Объявляет — FDetailsViewArgs DetailsViewArgs;
35 Записывает в DetailsViewArgs.bAllowSearch значение false
36 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
37 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
38 Вызывает DetailsView->SetObject(StrandsTexturesOptions)
40 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("CurrentFile", "Current File: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .Padding(2) .MaxHeight(500.0f) [ DetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(InArgs._ButtonLabel) .IsEnabled(this, &SGroomCreateStrandsTexturesOptionsWindow::CanCreateStrandsTextures) .OnClicked(this, &SGroomCreateStrandsTexturesOptionsWindow::OnCreateStrandsTextures) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SGroomCreateStrandsTexturesOptionsWindow::OnCancel) ] ] ]
```

<a id="sym-654549"></a>

## SGroomCreateStrandsTexturesOptionsWindow::CanCreateStrandsTextures

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.cpp, строка 105 · function

```
bool SGroomCreateStrandsTexturesOptionsWindow::CanCreateStrandsTextures() const
```

AST · строки 105–110

```
107 Возвращает StrandsTexturesOptions && ((StrandsTexturesOptions->SkeletalMesh && StrandsTexturesOptions->MeshType == EStrandsTexturesMeshType::Skeletal) || (StrandsTexturesOptions->StaticMesh && StrandsTexturesOptions->MeshType == EStrandsTexturesMeshType::Static))
```

<a id="sym-654550"></a>

## DisplayOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.cpp, строка 112 · function

```
TSharedPtr<SGroomCreateStrandsTexturesOptionsWindow> DisplayOptions(UGroomCreateStrandsTexturesOptions * StrandsTexturesOptions,FText WindowTitle,FText InButtonLabel)
```

AST · строки 112–139

```
114 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .SizingRule(ESizingRule::Autosized);
118 Объявляет — TSharedPtr<SGroomCreateStrandsTexturesOptionsWindow> OptionsWindow;
120 Вызывает Window->SetContent ( SAssignNew(OptionsWindow, SGroomCreateStrandsTexturesOptionsWindow) .StrandsTexturesOptions(StrandsTexturesOptions) .WidgetWindow(Window) .ButtonLabel(InButtonLabel) )
128 Объявляет — TSharedPtr<SWindow> ParentWindow;
130 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
132   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
133   Записывает в ParentWindow значение MainFrame.GetParentWindow()
136 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
138 Возвращает OptionsWindow
```

<a id="sym-654551"></a>

## SGroomCreateStrandsTexturesOptionsWindow::DisplayCreateStrandsTexturesOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.cpp, строка 141 · function

```
TSharedPtr<SGroomCreateStrandsTexturesOptionsWindow> SGroomCreateStrandsTexturesOptionsWindow::DisplayCreateStrandsTexturesOptions(UGroomCreateStrandsTexturesOptions * StrandsTexturesOptions)
```

AST · строки 141–144

```
143 Возвращает DisplayOptions(StrandsTexturesOptions, LOCTEXT("GroomStrandsTexturesWindowTitle", "Groom Strands Textures Options"), LOCTEXT("Build", "Create"))
```

<a id="sym-654552"></a>

## SGroomCreateStrandsTexturesOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.h, строка 19 · function

```
SGroomCreateStrandsTexturesOptionsWindow::SLATE_BEGIN_ARGS(SGroomCreateStrandsTexturesOptionsWindow)
```

AST · строки 19–24

```
20 Инициализирует — : _StrandsTexturesOptions(nullptr) , _WidgetWindow() , _FullPath() , _ButtonLabel()
24 Пустое тело функции.
```

<a id="sym-654553"></a>

## SGroomCreateStrandsTexturesOptionsWindow::Construct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.h, строка 33 · prototype

```
void SGroomCreateStrandsTexturesOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0655.md#sym-654548)

<a id="sym-654554"></a>

## SGroomCreateStrandsTexturesOptionsWindow::SupportsKeyboardFocus

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.h, строка 34 · function

```
bool SGroomCreateStrandsTexturesOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-654555"></a>

## SGroomCreateStrandsTexturesOptionsWindow::DisplayCreateStrandsTexturesOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.h, строка 36 · prototype

```
TSharedPtr<SGroomCreateStrandsTexturesOptionsWindow> SGroomCreateStrandsTexturesOptionsWindow::DisplayCreateStrandsTexturesOptions(UGroomCreateStrandsTexturesOptions * StrandsTexturesOptions)
```

[Разбор связанной реализации](symbols-0655.md#sym-654551)

<a id="sym-654556"></a>

## SGroomCreateStrandsTexturesOptionsWindow::OnCreateStrandsTextures

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.h, строка 38 · function

```
FReply SGroomCreateStrandsTexturesOptionsWindow::OnCreateStrandsTextures()
```

AST · строки 38–46

```
40 Записывает в bShouldCreate значение true
41 Если (WidgetWindow.IsValid())
43   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
45 Возвращает FReply::Handled()
```

<a id="sym-654557"></a>

## SGroomCreateStrandsTexturesOptionsWindow::OnCancel

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.h, строка 48 · function

```
FReply SGroomCreateStrandsTexturesOptionsWindow::OnCancel()
```

AST · строки 48–56

```
50 Записывает в bShouldCreate значение false
51 Если (WidgetWindow.IsValid())
53   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
55 Возвращает FReply::Handled()
```

<a id="sym-654558"></a>

## SGroomCreateStrandsTexturesOptionsWindow::OnKeyDown

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.h, строка 58 · function

```
FReply SGroomCreateStrandsTexturesOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 58–66

```
60 Если (InKeyEvent.GetKey() == EKeys::Escape)
62   Возвращает OnCancel()
65 Возвращает FReply::Unhandled()
```

<a id="sym-654559"></a>

## SGroomCreateStrandsTexturesOptionsWindow::ShouldCreate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.h, строка 68 · function

```
bool SGroomCreateStrandsTexturesOptionsWindow::ShouldCreate() const
```

AST · строки 68–71

```
70 Возвращает bShouldCreate
```

<a id="sym-654560"></a>

## SGroomCreateStrandsTexturesOptionsWindow::SGroomCreateStrandsTexturesOptionsWindow

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.h, строка 73 · function

```
SGroomCreateStrandsTexturesOptionsWindow::SGroomCreateStrandsTexturesOptionsWindow()
```

AST · строки 73–76

```
74 Инициализирует — : StrandsTexturesOptions(nullptr) , bShouldCreate(false)
76 Пустое тело функции.
```

<a id="sym-654561"></a>

## SGroomCreateStrandsTexturesOptionsWindow::CanCreateStrandsTextures

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCreateStrandsTexturesOptionsWindow.h, строка 80 · prototype

```
bool SGroomCreateStrandsTexturesOptionsWindow::CanCreateStrandsTextures() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654549)

<a id="sym-654562"></a>

## FGroomCustomAssetEditorToolkit::RegisterTabSpawners

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 49 · function

```
void FGroomCustomAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 49–116

```
51 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenuGroomEditor", "Hair Strands Asset Editor"))
53 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
55 Вызывает InTabManager->RegisterTabSpawner(TabId_Viewport, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnViewportTab)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Render"))
60 Вызывает InTabManager->RegisterTabSpawner(TabId_LODProperties, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_LODProperties)) .SetDisplayName(LOCTEXT("LODPropertiesTab", "LOD")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.LOD"))
65 Вызывает InTabManager->RegisterTabSpawner(TabId_InterpolationProperties, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_InterpolationProperties)) .SetDisplayName(LOCTEXT("InterpolationPropertiesTab", "Interpolation")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Blueprint"))
70 Вызывает InTabManager->RegisterTabSpawner(TabId_RenderingProperties, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_RenderingProperties)) .SetDisplayName(LOCTEXT("RenderingPropertiesTab", "Strands")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.CurveBase"))
75 Вызывает InTabManager->RegisterTabSpawner(TabId_PhysicsProperties, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_PhysicsProperties)) .SetDisplayName(LOCTEXT("PhysicsPropertiesTab", "Physics")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "CollisionAnalyzer.TabIcon"))
80 Вызывает InTabManager->RegisterTabSpawner(TabId_CardsProperties, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_CardsProperties)) .SetDisplayName(LOCTEXT("CardsPropertiesTab", "Cards")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ConvertToStaticMesh"))
85 Вызывает InTabManager->RegisterTabSpawner(TabId_MeshesProperties, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_MeshesProperties)) .SetDisplayName(LOCTEXT("MeshesPropertiesTab", "Meshes")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ConvertToStaticMesh"))
90 Вызывает InTabManager->RegisterTabSpawner(TabId_MaterialProperties, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_MaterialProperties)) .SetDisplayName(LOCTEXT("MaterialPropertiesTab", "Material")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material"))
95 Вызывает InTabManager->RegisterTabSpawner(TabId_DataflowProperties, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_DataflowProperties)) .SetDisplayName(LOCTEXT("DataflowPropertiesTab", "Dataflow")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FName("DataflowEditorStyle"), "ClassIcon.Dataflow"))
100 Ветка препроцессора — #if GROOMEDITOR_ENABLE_COMPONENT_PANEL
101   Вызывает InTabManager->RegisterTabSpawner(TabId_PreviewGroomComponent, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_PreviewGroomComponent)) .SetDisplayName(LOCTEXT("PreviewGroomComponentTab", "Preview Component")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
107 Вызывает InTabManager->RegisterTabSpawner(TabId_BindingProperties, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_BindingProperties)) .SetDisplayName(LOCTEXT("BindingPropertiesTab", "Binding")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.SkeletalMesh"))
112 Вызывает InTabManager->RegisterTabSpawner(TabId_PreviewSceneProperties, FOnSpawnTab::CreateSP(this, &FGroomCustomAssetEditorToolkit::SpawnTab_PreviewSettings)) .SetDisplayName(LOCTEXT("PreviewSettingsTab", "Preview Scene Settings")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-654563"></a>

## FGroomCustomAssetEditorToolkit::UnregisterTabSpawners

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 118 · function

```
void FGroomCustomAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 118–136

```
120 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
122 Вызывает InTabManager->UnregisterTabSpawner(TabId_Viewport)
123 Вызывает InTabManager->UnregisterTabSpawner(TabId_LODProperties)
124 Вызывает InTabManager->UnregisterTabSpawner(TabId_InterpolationProperties)
125 Вызывает InTabManager->UnregisterTabSpawner(TabId_RenderingProperties)
126 Вызывает InTabManager->UnregisterTabSpawner(TabId_CardsProperties)
127 Вызывает InTabManager->UnregisterTabSpawner(TabId_MeshesProperties)
128 Вызывает InTabManager->UnregisterTabSpawner(TabId_MaterialProperties)
129 Вызывает InTabManager->UnregisterTabSpawner(TabId_PhysicsProperties)
130 Ветка препроцессора — #if GROOMEDITOR_ENABLE_COMPONENT_PANEL
131   Вызывает InTabManager->UnregisterTabSpawner(TabId_PreviewGroomComponent)
133 Вызывает InTabManager->UnregisterTabSpawner(TabId_BindingProperties)
134 Вызывает InTabManager->UnregisterTabSpawner(TabId_PreviewSceneProperties)
135 Вызывает InTabManager->UnregisterTabSpawner(TabId_DataflowProperties)
```

<a id="sym-654564"></a>

## FGroomCustomAssetEditorToolkit::DocPropChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 138 · function

```
void FGroomCustomAssetEditorToolkit::DocPropChanged(UObject * InObject,FPropertyChangedEvent & Property)
```

AST · строки 138–170

```
140 Если (!GroomAsset.Get())
142   Завершает вызов без значения
144 Ветка препроцессора — #if 0 //TODO
145   Объявляет — UGroomDocument *Doc = FGroomDataIO::GetDocumentForAsset(GroomAsset.Get());
147   Если (Doc != nullptr && InObject==Doc)
149     Если (Property.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UGroomDocument, GroomTarget))
151       Объявляет — FObjectProperty* prop = CastField<FObjectProperty>(Property.Property);
152       Объявляет — UStaticMesh *AsStaticMesh = Cast<UStaticMesh>(prop->GetPropertyValue_InContainer(InObject));
153       Объявляет — USkeletalMesh *AsSkeletalMesh = Cast<USkeletalMesh>(prop->GetPropertyValue_InContainer(InObject));
155       Если (AsStaticMesh)
157         Вызывает OnStaticGroomTargetChanged(AsStaticMesh)
158       Иначе
158         Если (AsSkeletalMesh)
160           Вызывает OnSkeletalGroomTargetChanged(AsSkeletalMesh)
162         Иначе
164           Вызывает OnSkeletalGroomTargetChanged(nullptr)
165           Вызывает OnSkeletalGroomTargetChanged(nullptr)
```

<a id="sym-654565"></a>

## FGroomCustomAssetEditorToolkit::OnSkeletalGroomTargetChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 172 · function

```
void FGroomCustomAssetEditorToolkit::OnSkeletalGroomTargetChanged(USkeletalMesh * NewTarget)
```

AST · строки 172–179

```
174 Если (PreviewSkeletalMeshComponent != nullptr)
176   Вызывает PreviewSkeletalMeshComponent->SetSkeletalMesh(NewTarget)
177   Вызывает PreviewSkeletalMeshComponent->SetVisibility(NewTarget != nullptr)
```

<a id="sym-654566"></a>

## FGroomCustomAssetEditorToolkit::OnShouldFilterAnimAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 181 · function

```
bool FGroomCustomAssetEditorToolkit::OnShouldFilterAnimAsset(const FAssetData & AssetData)
```

AST · строки 181–193

```
184 Если (PreviewSkeletalMeshComponent != nullptr)
186   Объявляет — USkeleton* Skeleton = PreviewSkeletalMeshComponent->GetSkeletalMeshAsset()->GetSkeleton();
187   Если (Skeleton && Skeleton->IsCompatibleForEditor(AssetData))
189     Возвращает false
192 Возвращает true
```

<a id="sym-654567"></a>

## FGroomCustomAssetEditorToolkit::OnObjectChangedAnimAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 195 · function

```
void FGroomCustomAssetEditorToolkit::OnObjectChangedAnimAsset(const FAssetData & AssetData)
```

AST · строки 195–206

```
197 Если (UAnimationAsset* AnimationAsset = Cast<UAnimationAsset>(AssetData.GetAsset()))
199   Если (PreviewSkeletalMeshComponent != nullptr)
201     Записывает в PreviewSkeletalAnimationAsset значение AnimationAsset
202     Вызывает PreviewSkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
203     Вызывает PreviewSkeletalMeshComponent->PlayAnimation(AnimationAsset, true)
```

<a id="sym-654568"></a>

## FGroomCustomAssetEditorToolkit::GetCurrentAnimAssetPath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 208 · function

```
FString FGroomCustomAssetEditorToolkit::GetCurrentAnimAssetPath() const
```

AST · строки 208–215

```
210 Если (PreviewSkeletalAnimationAsset != nullptr)
212   Возвращает PreviewSkeletalAnimationAsset->GetPathName()
214 Возвращает FString()
```

<a id="sym-654569"></a>

## FGroomCustomAssetEditorToolkit::OnIsEnabledAnimAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 217 · function

```
bool FGroomCustomAssetEditorToolkit::OnIsEnabledAnimAsset()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–220

```
219 Возвращает true
```

<a id="sym-654570"></a>

## FGroomCustomAssetEditorToolkit::ExtendToolbar

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 222 · function

```
void FGroomCustomAssetEditorToolkit::ExtendToolbar()
```

AST · строки 222–292

```
225 Операция — struct Local { static TSharedRef<SWidget> FillSimulationOptionsMenu(FGroomCustomAssetEditorToolkit* Toolkit) { FMenuBuilder MenuBuilder(true, Toolkit->GetToolkitCommands()); MenuBuilder.AddMenuEntry( FGroomEditorCommands::Get().PlaySimulation ); MenuBuilder.AddMenuEntry( FGroomEditorCommands::Get().PauseSimulation ); MenuBuilder.AddMenuEntry( FGroomEditorCommands::Get().ResetSimulation ); return MenuBuilder.MakeWidget(); } static TSharedRef<SWidget> FillAnimationOptionsMenu(FGroomCustomAssetEditorToolkit* Toolkit) { FMenuBuilder MenuBuilder(true, Toolkit->GetToolkitCommands()); MenuBuilder.AddMenuEntry(FGroomEditorCommands::Get().PlayAnimation); MenuBuilder.AddMenuEntry(FGroomEditorCommands::Get().StopAnimation); return MenuBuilder.MakeWidget(); } static void FillToolbar(FToolBarBuilder& ToolbarBuilder, FGroomCustomAssetEditorToolkit* Toolkit) { ToolbarBuilder.BeginSection( "Animation" ); { FSlateIcon PlayIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Toolbar.Play"); FSlateIcon StopIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Toolbar.Stop"); ToolbarBuilder.AddToolBarButton(FGroomEditorCommands::Get().PlayAnimation, NAME_None, TAttribute<FText>(FText()), TAttribute<FText>(), TAttribute<FSlateIcon>(PlayIcon)); ToolbarBuilder.AddToolBarButton(FGroomEditorCommands::Get().StopAnimation, NAME_None, TAttribute<FText>(FText()), TAttribute<FText>(), TAttribute<FSlateIcon>(StopIcon)); TAttribute<FText> AnimWidgetText(LOCTEXT("AnimationOptions", "Animation")); FIntPoint ThumbnailOverride = FIntPoint(64, 64); TSharedRef<SWidget> PropWidget = SNew(SObjectPropertyEntryBox) .ThumbnailPool(Toolkit->ThumbnailPool) .ObjectPath(Toolkit, &FGroomCustomAssetEditorToolkit::GetCurrentAnimAssetPath) .AllowedClass(UAnimationAsset::StaticClass()) .AllowClear(true) .DisplayBrowse(false) .DisplayUseSelected(false) .DisplayThumbnail(true) .DisplayCompactSize(true) .ThumbnailSizeOverride(ThumbnailOverride) .OnObjectChanged(FOnAssetSelected::CreateSP(Toolkit, &FGroomCustomAssetEditorToolkit::OnObjectChangedAnimAsset)) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateSP(Toolkit, &FGroomCustomAssetEditorToolkit::OnShouldFilterAnimAsset)) .OnIsEnabled(FOnIsEnabled::CreateSP(Toolkit, &FGroomCustomAssetEditorToolkit::OnIsEnabledAnimAsset)); ToolbarBuilder.AddToolBarWidget(PropWidget); } ToolbarBuilder.EndSection(); } }
280 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
282 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, this) )
289 Вызывает AddToolbarExtender(ToolbarExtender)
291 Объявляет — FGroomEditor& GroomEditorModule = FModuleManager::LoadModuleChecked<FGroomEditor>("HairStrandsEditor");
```

<a id="sym-654571"></a>

## FGroomCustomAssetEditorToolkit::ExtendToolbar::Local::FillSimulationOptionsMenu

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 227 · function

```
TSharedRef<SWidget> FGroomCustomAssetEditorToolkit::ExtendToolbar::Local::FillSimulationOptionsMenu(FGroomCustomAssetEditorToolkit * Toolkit)
```

AST · строки 227–236

```
229 Объявляет — FMenuBuilder MenuBuilder(true, Toolkit->GetToolkitCommands());
231 Вызывает MenuBuilder.AddMenuEntry( FGroomEditorCommands::Get().PlaySimulation )
232 Вызывает MenuBuilder.AddMenuEntry( FGroomEditorCommands::Get().PauseSimulation )
233 Вызывает MenuBuilder.AddMenuEntry( FGroomEditorCommands::Get().ResetSimulation )
235 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-654572"></a>

## FGroomCustomAssetEditorToolkit::ExtendToolbar::Local::FillAnimationOptionsMenu

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 238 · function

```
TSharedRef<SWidget> FGroomCustomAssetEditorToolkit::ExtendToolbar::Local::FillAnimationOptionsMenu(FGroomCustomAssetEditorToolkit * Toolkit)
```

AST · строки 238–246

```
240 Объявляет — FMenuBuilder MenuBuilder(true, Toolkit->GetToolkitCommands());
242 Вызывает MenuBuilder.AddMenuEntry(FGroomEditorCommands::Get().PlayAnimation)
243 Вызывает MenuBuilder.AddMenuEntry(FGroomEditorCommands::Get().StopAnimation)
245 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-654573"></a>

## FGroomCustomAssetEditorToolkit::ExtendToolbar::Local::FillToolbar

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 248 · function

```
void FGroomCustomAssetEditorToolkit::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,FGroomCustomAssetEditorToolkit * Toolkit)
```

AST · строки 248–277

```
250 Вызывает ToolbarBuilder.BeginSection( "Animation" )
252 Объявляет — FSlateIcon PlayIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Toolbar.Play");
253 Объявляет — FSlateIcon StopIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Toolbar.Stop");
254 Вызывает ToolbarBuilder.AddToolBarButton(FGroomEditorCommands::Get().PlayAnimation, NAME_None, TAttribute<FText>(FText()), TAttribute<FText>(), TAttribute<FSlateIcon>(PlayIcon))
255 Вызывает ToolbarBuilder.AddToolBarButton(FGroomEditorCommands::Get().StopAnimation, NAME_None, TAttribute<FText>(FText()), TAttribute<FText>(), TAttribute<FSlateIcon>(StopIcon))
257 Объявляет — TAttribute<FText> AnimWidgetText(LOCTEXT("AnimationOptions", "Animation"));
259 Объявляет — FIntPoint ThumbnailOverride = FIntPoint(64, 64);
261 Объявляет — TSharedRef<SWidget> PropWidget = SNew(SObjectPropertyEntryBox) .ThumbnailPool(Toolkit->ThumbnailPool) .ObjectPath(Toolkit, &FGroomCustomAssetEditorToolkit::GetCurrentAnimAssetPath) .AllowedClass(UAnimationAsset::StaticClass()) .AllowClear(true) .DisplayBrowse(false) .DisplayUseSelected(false) .DisplayThumbnail(true) .DisplayCompactSize(true) .ThumbnailSizeOverride(ThumbnailOverride) .OnObjectChanged(FOnAssetSelected::CreateSP(Toolkit, &FGroomCustomAssetEditorToolkit::OnObjectChangedAnimAsset)) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateSP(Toolkit, &FGroomCustomAssetEditorToolkit::OnShouldFilterAnimAsset)) .OnIsEnabled(FOnIsEnabled::CreateSP(Toolkit, &FGroomCustomAssetEditorToolkit::OnIsEnabledAnimAsset));
274 Вызывает ToolbarBuilder.AddToolBarWidget(PropWidget)
276 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-654574"></a>

## FGroomCustomAssetEditorToolkit::InitPreviewComponents

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 294 · function

```
void FGroomCustomAssetEditorToolkit::InitPreviewComponents()
```

AST · строки 294–316

```
296 Вызывает check(GroomAsset!=nullptr)
298 Вызывает check(PreviewGroomComponent == nullptr)
299 Вызывает check(PreviewSkeletalMeshComponent == nullptr)
301 Ветка препроцессора — #if 0 //TODO
302   Объявляет — UGroomDocument *Doc = FGroomDataIO::GetDocumentForAsset(GroomAsset);
305   Вызывает FGroomDataIO::UpdateDocumentFromGroomAsset(GroomAsset.Get(), Doc)
308 Объявляет — const bool bHasValidBindingAsset = GroomBindingAsset.IsValid();
309 Записывает в PreviewGroomComponent значение NewObject<UGroomComponent>(GetTransientPackage(), NAME_None, RF_Transient)
310 Записывает в PreviewGroomComponent->CastShadow значение 1
311 Записывает в PreviewGroomComponent->bCastDynamicShadow значение 1
312 Вызывает PreviewGroomComponent->SetPreviewMode(true)
313 Вызывает PreviewGroomComponent->SetGroomAsset(GroomAsset.Get())
314 Вызывает PreviewGroomComponent->Activate(true)
315 Вызывает PreviewBinding(ActiveGroomBindingIndex)
```

<a id="sym-654575"></a>

## FGroomCustomAssetEditorToolkit::OnClose

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 318 · function

```
void FGroomCustomAssetEditorToolkit::OnClose()
```

AST · строки 318–363

```
321 Если (GroomAsset.IsValid() && PropertyListenDelegatesResourceChanged.Num() > 0)
323   Если (PropertyListenDelegatesResourceChanged.Num() > 0)
325     Перебор — for (FDelegateHandle Handle : PropertyListenDelegatesResourceChanged)
327       Если (Handle.IsValid())
329         Вызывает GroomAsset->GetOnGroomAssetResourcesChanged().Remove(Handle)
332     Вызывает PropertyListenDelegatesResourceChanged.Empty()
334   Если (PropertyListenDelegatesAssetChanged.Num() > 0)
336     Перебор — for (FDelegateHandle Handle : PropertyListenDelegatesAssetChanged)
338       Если (Handle.IsValid())
340         Вызывает GroomAsset->GetOnGroomAssetChanged().Remove(Handle)
343     Вызывает PropertyListenDelegatesAssetChanged.Empty()
347 Вызывает PropertiesTab.Reset()
348 Вызывает ViewportTab.Reset()
350 Вызывает DetailView_LODProperties.Reset()
351 Вызывает DetailView_InterpolationProperties.Reset()
352 Вызывает DetailView_RenderingProperties.Reset()
353 Вызывает DetailView_PhysicsProperties.Reset()
354 Вызывает DetailView_CardsProperties.Reset()
355 Вызывает DetailView_MeshesProperties.Reset()
356 Вызывает DetailView_MaterialProperties.Reset()
357 Ветка препроцессора — #if GROOMEDITOR_ENABLE_COMPONENT_PANEL
358   Вызывает DetailView_PreviewGroomComponent.Reset()
360 Вызывает DetailView_BindingProperties.Reset()
361 Вызывает DetailView_PreviewSceneProperties.Reset()
362 Вызывает DetailView_DataflowProperties.Reset()
```

<a id="sym-654576"></a>

## ListAllBindingAssets

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 365 · function

```
void ListAllBindingAssets(const UGroomAsset * InGroomAsset,TWeakObjectPtr<UGroomBindingAssetList> & Out)
```

AST · строки 365–426

```
367 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
368 Объявляет — TArray<FAssetData> BindingAssetData;
372 Объявляет — const FName GroomAssetProperty = UGroomBindingAsset::GetGroomMemberName();
373 Объявляет — FString GroomAssetName = FAssetData(InGroomAsset).GetExportTextName();
374 Объявляет — FARFilter Filter;
375 Вызывает Filter.ClassPaths.Add(UGroomBindingAsset::StaticClass()->GetClassPathName())
376 Вызывает Filter.TagsAndValues.Add(GroomAssetProperty, GroomAssetName)
377 Вызывает AssetRegistryModule.Get().GetAssets(Filter, BindingAssetData)
379 Перебор — for (FAssetData& Asset : BindingAssetData)
381   Если (UGroomBindingAsset* Binding = (UGroomBindingAsset*)Asset.GetAsset(/*bLoad*/))
383     Если (Binding->GetGroom() == InGroomAsset)
385       Вызывает Out->Bindings.Add(Binding)
392 Если (BindingAssetData.Num() == 0)
394   Объявляет — FARFilter Filter;
395   Вызывает Filter.ClassPaths.Add(UGroomBindingAsset::StaticClass()->GetClassPathName())
396   Вызывает AssetRegistryModule.Get().GetAssets(Filter, BindingAssetData)
400   Перебор — for (FAssetData& Asset : BindingAssetData)
402     Объявляет — UGroomBindingAsset* Binding = (UGroomBindingAsset*)Asset.FastGetAsset(false /*bLoad*/);
403     Если (Binding)
405       Если (Binding->GetGroom() == InGroomAsset)
407         Вызывает Out->Bindings.Add(Binding)
410     Иначе
413       Объявляет — const FString BindingAssetName = Asset.AssetName.GetPlainNameString();
414       Объявляет — const FString GroomAssetName = InGroomAsset->GetName();
415       Если (TCString<TCHAR>::Strfind(*BindingAssetName, *GroomAssetName, true))
417         Записывает в Binding значение (UGroomBindingAsset*)Asset.GetAsset(/*bLoad*/)
418         Если (Binding->GetGroom() == InGroomAsset)
420           Вызывает Out->Bindings.Add(Binding)
```

<a id="sym-654577"></a>

## GetFirstCompatibleAnimAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 428 · function

```
UAnimationAsset * GetFirstCompatibleAnimAsset(const USkeletalMeshComponent * InComponent)
```

AST · строки 428–460

```
430 Если (!InComponent)
432   Возвращает nullptr
435 Объявляет — USkeleton* InSkeleton = InComponent->GetSkeletalMeshAsset()->GetSkeleton();
436 Если (!InSkeleton)
438   Возвращает nullptr
441 Объявляет — const FString SkeletonString = FAssetData(InSkeleton).GetExportTextName();
443 Объявляет — FARFilter Filter;
444 Вызывает Filter.ClassPaths.Add(UAnimationAsset::StaticClass()->GetClassPathName())
447 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
448 Объявляет — TArray<FAssetData> AnimAssetData;
449 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AnimAssetData)
452 Перебор — for (FAssetData& Asset : AnimAssetData)
454   Если (InSkeleton->IsCompatibleForEditor(Asset))
456     Возвращает (UAnimationAsset*)Asset.GetAsset()
459 Возвращает nullptr
```

<a id="sym-654578"></a>

## FGroomCustomAssetEditorToolkit::InitCustomAssetEditor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 462 · function

```
void FGroomCustomAssetEditorToolkit::InitCustomAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UGroomAsset * InCustomAsset)
```

AST с фрагментами · строки 462–721

```
464 Записывает в PreviewGroomComponent значение nullptr
465 Записывает в PreviewSkeletalMeshComponent значение nullptr
466 Записывает в PreviewSkeletalAnimationAsset значение nullptr
467 Записывает в GroomBindingAssetList значение nullptr
469 Записывает в ViewportTab значение SNew(SGroomEditorViewport)
470 Записывает в ThumbnailPool значение MakeShared<FAssetThumbnailPool>(64)
471 Записывает в GroomEditorStyle значение MakeShareable(new FGroomEditorStyle())
474 Ветка препроцессора — #if 0
475   Если (GroomBindingAssetList->Bindings.Num() > 0)
477     Записывает в ActiveGroomBindingIndex значение 0
478     Записывает в GroomBindingAsset значение GroomBindingAssetList->Bindings[ActiveGroomBindingIndex]
480   Фрагмент с неоднозначным синтаксисом — else
483 Записывает в ActiveGroomBindingIndex значение -1
485 Вызывает SetCustomAsset(InCustomAsset)
486 Вызывает InitPreviewComponents()
488 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
490 Объявляет — FDetailsViewArgs DetailsViewArgs;
491 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
493 Записывает в DetailView_LODProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
494 Записывает в DetailView_InterpolationProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
495 Записывает в DetailView_RenderingProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
496 Записывает в DetailView_PhysicsProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
497 Записывает в DetailView_CardsProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
498 Записывает в DetailView_MeshesProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
499 Записывает в DetailView_MaterialProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
500 Ветка препроцессора — #if GROOMEDITOR_ENABLE_COMPONENT_PANEL
501   Записывает в DetailView_PreviewGroomComponent значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
503 Записывает в DetailView_BindingProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
504 Записывает в DetailView_PreviewSceneProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
505 Записывает в DetailView_DataflowProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
508 Вызывает DetailView_CardsProperties->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FGroomRenderingDetails::MakeInstance, (IGroomCustomAssetEditorToolkit*)this, EMaterialPanelType::Cards))
509 Вызывает DetailView_MeshesProperties->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FGroomRenderingDetails::MakeInstance, (IGroomCustomAssetEditorToolkit*)this, EMaterialPanelType::Meshes))
510 Вызывает DetailView_RenderingProperties->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FGroomRenderingDetails::MakeInstance, (IGroomCustomAssetEditorToolkit*)this, EMaterialPanelType::Strands))
511 Вызывает DetailView_InterpolationProperties->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FGroomRenderingDetails::MakeInstance, (IGroomCustomAssetEditorToolkit*)this, EMaterialPanelType::Interpolation))
512 Вызывает DetailView_PhysicsProperties->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FGroomRenderingDetails::MakeInstance, (IGroomCustomAssetEditorToolkit*)this, EMaterialPanelType::Physics))
513 Вызывает DetailView_LODProperties->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FGroomRenderingDetails::MakeInstance, (IGroomCustomAssetEditorToolkit*)this, EMaterialPanelType::LODs))
514 Вызывает DetailView_MaterialProperties->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FGroomMaterialDetails::MakeInstance, (IGroomCustomAssetEditorToolkit*)this))
515 Вызывает DetailView_BindingProperties->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FGroomRenderingDetails::MakeInstance, (IGroomCustomAssetEditorToolkit*)this, EMaterialPanelType::Bindings))
516 Вызывает DetailView_DataflowProperties->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FGroomRenderingDetails::MakeInstance, (IGroomCustomAssetEditorToolkit*)this, EMaterialPanelType::Dataflow))
518 Объявляет — SEditorViewport::FArguments args;
521 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_GroomAssetEditor_Layout_v15b") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(true) ->AddTab(TabId_Viewport, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(TabId_LODProperties, ETabState::OpenedTab) ->AddTab(TabId_InterpolationProperties, ETabState::OpenedTab) ->AddTab(TabId_RenderingProperties, ETabState::OpenedTab) ->AddTab(TabId_CardsProperties, ETabState::OpenedTab) ->AddTab(TabId_MeshesProperties, ETabState::OpenedTab) ->AddTab(TabId_MaterialProperties, ETabState::OpenedTab) ->AddTab(TabId_PhysicsProperties, ETabState::OpenedTab) #if GROOMEDITOR_ENABLE_COMPONENT_PANEL ->AddTab(TabId_PreviewGroomComponent, ETabState::OpenedTab) #endif ->AddTab(TabId_BindingProperties, ETabState::OpenedTab) ->AddTab(TabId_PreviewSceneProperties, ETabState::OpenedTab) ->AddTab(TabId_DataflowProperties, ETabState::OpenedTab) ) ) );
559 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
560 Объявляет — const bool bCreateDefaultToolbar = true;
562 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FGroomEditor::GroomEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, (UObject*)InCustomAsset)
571 Записывает в bIsTabManagerInitialized значение true
577 Объявляет — TSharedPtr<SDockTab> BindingTab = TabManager->FindExistingLiveTab(TabId_BindingProperties);
578 Если (BindingTab && BindingTab->IsActive())
580   Вызывает InitializeBindingAssetTabContent()
584 Объявляет — FProperty* P0 = FindFProperty<FProperty>(GroomAsset->GetClass(), UGroomAsset::GetHairGroupsInterpolationMemberName());
585 Объявляет — FProperty* P1 = FindFProperty<FProperty>(GroomAsset->GetClass(), UGroomAsset::GetHairGroupsRenderingMemberName());
586 Объявляет — FProperty* P2 = FindFProperty<FProperty>(GroomAsset->GetClass(), UGroomAsset::GetHairGroupsPhysicsMemberName());
587 Объявляет — FProperty* P3 = FindFProperty<FProperty>(GroomAsset->GetClass(), UGroomAsset::GetHairGroupsCardsMemberName());
588 Объявляет — FProperty* P4 = FindFProperty<FProperty>(GroomAsset->GetClass(), UGroomAsset::GetHairGroupsLODMemberName());
589 Объявляет — FProperty* P5 = FindFProperty<FProperty>(GroomAsset->GetClass(), UGroomAsset::GetHairGroupsMeshesMemberName());
590 Объявляет — FProperty* P6 = FindFProperty<FProperty>(GroomAsset->GetClass(), UGroomAsset::GetHairGroupsMaterialsMemberName());
591 Объявляет — FProperty* P7 = FindFProperty<FProperty>(GroomAsset->GetClass(), UGroomAsset::GetHairGroupsInfoMemberName());
592 Объявляет — FProperty* P9 = FindFProperty<FProperty>(GroomAsset->GetClass(), GET_MEMBER_NAME_CHECKED(UGroomAsset, AssetUserData));
593 Объявляет — FProperty* P10 = FindFProperty<FProperty>(GroomAsset->GetClass(), UGroomAsset::GetDataflowSettingsMemberName());
595 Вызывает P7->SetMetaData(TEXT("Category"), TEXT("Hidden"))
596 Вызывает P0->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
597 Вызывает P1->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
598 Вызывает P2->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
599 Вызывает P3->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
600 Вызывает P4->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
601 Вызывает P5->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
602 Вызывает P6->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
603 Вызывает P7->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
604 Вызывает P9->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
605 Вызывает P10->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
608 Вызывает P0->SetMetaData(TEXT("DisplayName"), TEXT("Interpolation"))
609 Вызывает P1->SetMetaData(TEXT("DisplayName"), TEXT("Strands"))
610 Вызывает P2->SetMetaData(TEXT("DisplayName"), TEXT("Physics"))
611 Вызывает P3->SetMetaData(TEXT("DisplayName"), TEXT("Cards"))
612 Вызывает P4->SetMetaData(TEXT("DisplayName"), TEXT("LOD"))
613 Вызывает P5->SetMetaData(TEXT("DisplayName"), TEXT("Meshes"))
614 Вызывает P6->SetMetaData(TEXT("DisplayName"), TEXT("Materials"))
615 Вызывает P7->SetMetaData(TEXT("DisplayName"), TEXT("Info"))
616 Вызывает P10->SetMetaData(TEXT("DisplayName"), TEXT("Dataflow"))
619 Если (DetailView_InterpolationProperties.IsValid())
621   Вызывает DetailView_InterpolationProperties->SetObject(Cast<UObject>(GroomAsset))
624 Если (DetailView_RenderingProperties.IsValid())
626   Вызывает DetailView_RenderingProperties->SetObject(Cast<UObject>(GroomAsset))
629 Если (DetailView_PhysicsProperties.IsValid())
631   Вызывает DetailView_PhysicsProperties->SetObject(Cast<UObject>(GroomAsset))
634 Если (DetailView_DataflowProperties.IsValid())
636   Вызывает DetailView_DataflowProperties->SetObject(Cast<UObject>(GroomAsset))
639 Если (DetailView_CardsProperties.IsValid())
641   Вызывает DetailView_CardsProperties->SetObject(Cast<UObject>(GroomAsset))
644 Если (DetailView_MeshesProperties.IsValid())
646   Вызывает DetailView_MeshesProperties->SetObject(Cast<UObject>(GroomAsset))
649 Если (DetailView_LODProperties.IsValid())
651   Вызывает DetailView_LODProperties->SetObject(Cast<UObject>(GroomAsset))
654 Если (DetailView_MaterialProperties.IsValid())
656   Вызывает DetailView_MaterialProperties->SetObject(Cast<UObject>(GroomAsset))
659 Ветка препроцессора — #if GROOMEDITOR_ENABLE_COMPONENT_PANEL
660   Если (DetailView_PreviewGroomComponent.IsValid())
662     Вызывает DetailView_PreviewGroomComponent->SetObject(PreviewGroomComponent.Get())
665 Если (DetailView_BindingProperties.IsValid())
667   Вызывает DetailView_BindingProperties->SetObject(Cast<UObject>(GroomBindingAssetList))
670 Если (DetailView_PreviewSceneProperties.IsValid())
672   Вызывает DetailView_PreviewSceneProperties->SetObject(Cast<UObject>(GroomAsset))
675 Вызывает ExtendToolbar()
676 Вызывает RegenerateMenusAndToolbars()
678 Объявляет — const TSharedRef<FUICommandList>& CommandList = GetToolkitCommands();
680 Вызывает CommandList->MapAction(FGroomEditorCommands::Get().ResetSimulation, FExecuteAction::CreateSP(this, &FGroomCustomAssetEditorToolkit::OnResetSimulation), FCanExecuteAction::CreateSP(this, &FGroomCustomAssetEditorToolkit::CanResetSimulation))
684 Вызывает CommandList->MapAction(FGroomEditorCommands::Get().PauseSimulation, FExecuteAction::CreateSP(this, &FGroomCustomAssetEditorToolkit::OnPauseSimulation), FCanExecuteAction::CreateSP(this, &FGroomCustomAssetEditorToolkit::CanResetSimulation))
688 Вызывает CommandList->MapAction(FGroomEditorCommands::Get().PlaySimulation, FExecuteAction::CreateSP(this, &FGroomCustomAssetEditorToolkit::OnPlaySimulation), FCanExecuteAction::CreateSP(this, &FGroomCustomAssetEditorToolkit::CanPlaySimulation))
692 Вызывает CommandList->MapAction(FGroomEditorCommands::Get().PlayAnimation, FExecuteAction::CreateSP(this, &FGroomCustomAssetEditorToolkit::OnPlayAnimation), FCanExecuteAction::CreateSP(this, &FGroomCustomAssetEditorToolkit::CanPlayAnimation))
696 Вызывает CommandList->MapAction(FGroomEditorCommands::Get().StopAnimation, FExecuteAction::CreateSP(this, &FGroomCustomAssetEditorToolkit::OnStopAnimation), FCanExecuteAction::CreateSP(this, &FGroomCustomAssetEditorToolkit::CanStopAnimation))
701 Если (GroomAsset.IsValid())
703   Объявляет — FGroomCustomAssetEditorToolkit* LocalToolKit = this;
704   Объявляет — auto InvalidateDetailViews = [LocalToolKit]() { if (LocalToolKit->DetailView_LODProperties) { LocalToolKit->DetailView_LODProperties->ForceRefresh(); } if (LocalToolKit->DetailView_InterpolationProperties) { LocalToolKit->DetailView_InterpolationProperties->ForceRefresh(); } if (LocalToolKit->DetailView_RenderingProperties) { LocalToolKit->DetailView_RenderingProperties->ForceRefresh(); } if (LocalToolKit->DetailView_PhysicsProperties) { LocalToolKit->DetailView_PhysicsProperties->ForceRefresh(); } if (LocalToolKit->DetailView_CardsProperties) { LocalToolKit->DetailView_CardsProperties->ForceRefresh(); } if (LocalToolKit->DetailView_MeshesProperties) { LocalToolKit->DetailView_MeshesProperties->ForceRefresh(); } if (LocalToolKit->DetailView_MaterialProperties) { LocalToolKit->DetailView_MaterialProperties->ForceRefresh(); } if (LocalToolKit->DetailView_BindingProperties) { LocalToolKit->DetailView_BindingProperties->ForceRefresh(); } if (LocalToolKit->DetailView_PreviewSceneProperties) { LocalToolKit->DetailView_PreviewSceneProperties->ForceRefresh(); } if (LocalToolKit->DetailView_DataflowProperties) { LocalToolKit->DetailView_DataflowProperties->ForceRefresh(); } };
718   Вызывает PropertyListenDelegatesResourceChanged.Add(GroomAsset->GetOnGroomAssetResourcesChanged().AddLambda(InvalidateDetailViews))
719   Вызывает PropertyListenDelegatesAssetChanged.Add(GroomAsset->GetOnGroomAssetChanged().AddLambda(InvalidateDetailViews))
```

<a id="sym-654579"></a>

## FGroomCustomAssetEditorToolkit::InitCustomAssetEditor::__anon3a7d1ffb0102

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 705 · function

```
FGroomCustomAssetEditorToolkit::InitCustomAssetEditor::__anon3a7d1ffb0102()
```

Лямбда AST · строки 705–716

```
704 Захват лямбды — [LocalToolKit]
706 Если (LocalToolKit->DetailView_LODProperties)
706   Вызывает LocalToolKit->DetailView_LODProperties->ForceRefresh()
707 Если (LocalToolKit->DetailView_InterpolationProperties)
707   Вызывает LocalToolKit->DetailView_InterpolationProperties->ForceRefresh()
708 Если (LocalToolKit->DetailView_RenderingProperties)
708   Вызывает LocalToolKit->DetailView_RenderingProperties->ForceRefresh()
709 Если (LocalToolKit->DetailView_PhysicsProperties)
709   Вызывает LocalToolKit->DetailView_PhysicsProperties->ForceRefresh()
710 Если (LocalToolKit->DetailView_CardsProperties)
710   Вызывает LocalToolKit->DetailView_CardsProperties->ForceRefresh()
711 Если (LocalToolKit->DetailView_MeshesProperties)
711   Вызывает LocalToolKit->DetailView_MeshesProperties->ForceRefresh()
712 Если (LocalToolKit->DetailView_MaterialProperties)
712   Вызывает LocalToolKit->DetailView_MaterialProperties->ForceRefresh()
713 Если (LocalToolKit->DetailView_BindingProperties)
713   Вызывает LocalToolKit->DetailView_BindingProperties->ForceRefresh()
714 Если (LocalToolKit->DetailView_PreviewSceneProperties)
714   Вызывает LocalToolKit->DetailView_PreviewSceneProperties->ForceRefresh()
715 Если (LocalToolKit->DetailView_DataflowProperties)
715   Вызывает LocalToolKit->DetailView_DataflowProperties->ForceRefresh()
```

<a id="sym-654580"></a>

## FGroomCustomAssetEditorToolkit::OnPlaySimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 726 · function

```
void FGroomCustomAssetEditorToolkit::OnPlaySimulation()
```

AST · строки 726–732

```
727 Пустое тело функции.
```

<a id="sym-654581"></a>

## FGroomCustomAssetEditorToolkit::CanPlaySimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 733 · function

```
bool FGroomCustomAssetEditorToolkit::CanPlaySimulation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 733–736

```
735 Возвращает true
```

<a id="sym-654582"></a>

## FGroomCustomAssetEditorToolkit::OnPauseSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 738 · function

```
void FGroomCustomAssetEditorToolkit::OnPauseSimulation()
```

AST · строки 738–744

```
739 Пустое тело функции.
```

<a id="sym-654583"></a>

## FGroomCustomAssetEditorToolkit::CanPauseSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 746 · function

```
bool FGroomCustomAssetEditorToolkit::CanPauseSimulation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 746–749

```
748 Возвращает true
```

<a id="sym-654584"></a>

## FGroomCustomAssetEditorToolkit::OnResetSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 751 · function

```
void FGroomCustomAssetEditorToolkit::OnResetSimulation()
```

AST · строки 751–757

```
752 Пустое тело функции.
```

<a id="sym-654585"></a>

## FGroomCustomAssetEditorToolkit::CanResetSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 759 · function

```
bool FGroomCustomAssetEditorToolkit::CanResetSimulation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 759–762

```
761 Возвращает true
```

<a id="sym-654586"></a>

## FGroomCustomAssetEditorToolkit::OnPlayAnimation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 767 · function

```
void FGroomCustomAssetEditorToolkit::OnPlayAnimation()
```

AST · строки 767–773

```
769 Если (PreviewSkeletalMeshComponent != nullptr && PreviewSkeletalAnimationAsset != nullptr)
771   Вызывает PreviewSkeletalMeshComponent->PlayAnimation(PreviewSkeletalAnimationAsset.Get(), true)
```

<a id="sym-654587"></a>

## FGroomCustomAssetEditorToolkit::CanPlayAnimation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 775 · function

```
bool FGroomCustomAssetEditorToolkit::CanPlayAnimation() const
```

AST · строки 775–778

```
777 Возвращает PreviewSkeletalMeshComponent != nullptr && PreviewSkeletalAnimationAsset != nullptr && !PreviewSkeletalMeshComponent->IsPlaying()
```

<a id="sym-654588"></a>

## FGroomCustomAssetEditorToolkit::OnStopAnimation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 780 · function

```
void FGroomCustomAssetEditorToolkit::OnStopAnimation()
```

AST · строки 780–786

```
782 Если (PreviewSkeletalMeshComponent.Get())
784   Вызывает PreviewSkeletalMeshComponent->Stop()
```

<a id="sym-654589"></a>

## FGroomCustomAssetEditorToolkit::CanStopAnimation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 788 · function

```
bool FGroomCustomAssetEditorToolkit::CanStopAnimation() const
```

AST · строки 788–791

```
790 Возвращает PreviewSkeletalMeshComponent != nullptr && PreviewSkeletalMeshComponent->IsPlaying()
```

<a id="sym-654590"></a>

## FGroomCustomAssetEditorToolkit::FGroomCustomAssetEditorToolkit

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 796 · function

```
FGroomCustomAssetEditorToolkit::FGroomCustomAssetEditorToolkit()
```

AST · строки 796–802

```
798 Записывает в GroomAsset значение nullptr
799 Записывает в PreviewGroomComponent значение nullptr
800 Записывает в PreviewSkeletalMeshComponent значение nullptr
801 Записывает в PreviewSkeletalAnimationAsset значение nullptr
```

<a id="sym-654591"></a>

## FGroomCustomAssetEditorToolkit::~FGroomCustomAssetEditorToolkit

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 804 · function

```
FGroomCustomAssetEditorToolkit::~FGroomCustomAssetEditorToolkit()
```

AST · строки 804–807

```
805 Пустое тело функции.
```

<a id="sym-654592"></a>

## FGroomCustomAssetEditorToolkit::GetToolkitName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 809 · function

```
FText FGroomCustomAssetEditorToolkit::GetToolkitName() const
```

AST · строки 809–812

```
811 Возвращает FText::FromString(GroomAsset->GetName())
```

<a id="sym-654593"></a>

## FGroomCustomAssetEditorToolkit::GetToolkitFName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 814 · function

```
FName FGroomCustomAssetEditorToolkit::GetToolkitFName() const
```

AST · строки 814–817

```
816 Возвращает ToolkitFName
```

<a id="sym-654594"></a>

## FGroomCustomAssetEditorToolkit::GetBaseToolkitName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 819 · function

```
FText FGroomCustomAssetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Groom Asset Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает LOCTEXT("AppLabel", "Groom Asset Editor")
```

<a id="sym-654595"></a>

## FGroomCustomAssetEditorToolkit::GetToolkitToolTipText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 824 · function

```
FText FGroomCustomAssetEditorToolkit::GetToolkitToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "ToolTip", "Groom Asset Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–827

```
826 Возвращает LOCTEXT("ToolTip", "Groom Asset Editor")
```

<a id="sym-654596"></a>

## FGroomCustomAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 829 · function

```
FString FGroomCustomAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 829–832

```
831 Возвращает LOCTEXT("WorldCentricTabPrefix", "AnimationDatabase ").ToString()
```

<a id="sym-654597"></a>

## FGroomCustomAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 834 · function

```
FLinearColor FGroomCustomAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 834–837

```
836 Возвращает FColor::Red
```

<a id="sym-654598"></a>

## FGroomCustomAssetEditorToolkit::GetCustomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 839 · function

```
UGroomAsset * FGroomCustomAssetEditorToolkit::GetCustomAsset() const
```

Возвращает результат GroomAsset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает GroomAsset.Get()
```

<a id="sym-654599"></a>

## FGroomCustomAssetEditorToolkit::SetCustomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 844 · function

```
void FGroomCustomAssetEditorToolkit::SetCustomAsset(UGroomAsset * InCustomAsset)
```

Выполняет присваивание GroomAsset из InCustomAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 844–847

```
846 Записывает в GroomAsset значение InCustomAsset
```

<a id="sym-654600"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_CardsProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 849 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_CardsProperties(const FSpawnTabArgs & Args)
```

AST · строки 849–859

```
851 Вызывает check(Args.GetTabId() == TabId_CardsProperties)
853 Возвращает SNew(SDockTab) .Label(LOCTEXT("CardsPropertiesTab", "Cards")) .TabColorScale(GetTabColorScale()) [ DetailView_CardsProperties.ToSharedRef() ]
```

<a id="sym-654601"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_MeshesProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 861 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_MeshesProperties(const FSpawnTabArgs & Args)
```

AST · строки 861–871

```
863 Вызывает check(Args.GetTabId() == TabId_MeshesProperties)
865 Возвращает SNew(SDockTab) .Label(LOCTEXT("MeshesPropertiesTab", "Meshes")) .TabColorScale(GetTabColorScale()) [ DetailView_MeshesProperties.ToSharedRef() ]
```

<a id="sym-654602"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_MaterialProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 873 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_MaterialProperties(const FSpawnTabArgs & Args)
```

AST · строки 873–883

```
875 Вызывает check(Args.GetTabId() == TabId_MaterialProperties)
877 Возвращает SNew(SDockTab) .Label(LOCTEXT("MaterialPropertiesTab", "Material")) .TabColorScale(GetTabColorScale()) [ DetailView_MaterialProperties.ToSharedRef() ]
```

<a id="sym-654603"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_PhysicsProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 885 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_PhysicsProperties(const FSpawnTabArgs & Args)
```

AST · строки 885–895

```
887 Вызывает check(Args.GetTabId() == TabId_PhysicsProperties)
889 Возвращает SNew(SDockTab) .Label(LOCTEXT("PhysicsPropertiesTab", "Physics")) .TabColorScale(GetTabColorScale()) [ DetailView_PhysicsProperties.ToSharedRef() ]
```

<a id="sym-654604"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_DataflowProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 897 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_DataflowProperties(const FSpawnTabArgs & Args)
```

AST · строки 897–907

```
899 Вызывает check(Args.GetTabId() == TabId_DataflowProperties)
901 Возвращает SNew(SDockTab) .Label(LOCTEXT("DataflowPropertiesTab", "Dataflow")) .TabColorScale(GetTabColorScale()) [ DetailView_DataflowProperties.ToSharedRef() ]
```

<a id="sym-654605"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_RenderingProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 909 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_RenderingProperties(const FSpawnTabArgs & Args)
```

AST · строки 909–919

```
911 Вызывает check(Args.GetTabId() == TabId_RenderingProperties)
913 Возвращает SNew(SDockTab) .Label(LOCTEXT("RenderingPropertiesTab", "Strands")) .TabColorScale(GetTabColorScale()) [ DetailView_RenderingProperties.ToSharedRef() ]
```

<a id="sym-654606"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_InterpolationProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 921 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_InterpolationProperties(const FSpawnTabArgs & Args)
```

AST · строки 921–931

```
923 Вызывает check(Args.GetTabId() == TabId_InterpolationProperties)
925 Возвращает SNew(SDockTab) .Label(LOCTEXT("InterpolationPropertiesTab", "Interpolation")) .TabColorScale(GetTabColorScale()) [ DetailView_InterpolationProperties.ToSharedRef() ]
```

<a id="sym-654607"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_LODProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 933 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_LODProperties(const FSpawnTabArgs & Args)
```

AST · строки 933–943

```
935 Вызывает check(Args.GetTabId() == TabId_LODProperties)
937 Возвращает SNew(SDockTab) .Label(LOCTEXT("LODPropertiesTab", "LOD")) .TabColorScale(GetTabColorScale()) [ DetailView_LODProperties.ToSharedRef() ]
```

<a id="sym-654608"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_PreviewGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 945 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_PreviewGroomComponent(const FSpawnTabArgs & Args)
```

AST · строки 945–955

```
947 Вызывает check(Args.GetTabId() == TabId_PreviewGroomComponent)
949 Возвращает SNew(SDockTab) .Label(LOCTEXT("GroomComponentTab", "Component")) .TabColorScale(GetTabColorScale()) [ DetailView_PreviewGroomComponent.ToSharedRef() ]
```

<a id="sym-654609"></a>

## FGroomCustomAssetEditorToolkit::InitializeBindingAssetTabContent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 957 · function

```
void FGroomCustomAssetEditorToolkit::InitializeBindingAssetTabContent()
```

AST · строки 957–967

```
959 Объявляет — UGroomAsset* LocalGroomAsset = GetCustomAsset();
960 Если (GroomBindingAssetList == nullptr && LocalGroomAsset)
962   Записывает в GroomBindingAssetList значение NewObject<UGroomBindingAssetList>(GetTransientPackage(), NAME_None, RF_Transient)
963   Вызывает ListAllBindingAssets(LocalGroomAsset, GroomBindingAssetList)
964   Вызывает DetailView_BindingProperties->SetObject(Cast<UObject>(GroomBindingAssetList))
965   Вызывает DetailView_BindingProperties->ForceRefresh()
```

<a id="sym-654610"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_BindingProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 969 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_BindingProperties(const FSpawnTabArgs & Args)
```

AST · строки 969–993

```
971 Вызывает check(Args.GetTabId() == TabId_BindingProperties)
973 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("BindingPropertiesTab", "Binding")) .TabColorScale(GetTabColorScale()) [ DetailView_BindingProperties.ToSharedRef() ];
980 Если (bIsTabManagerInitialized)
982   Вызывает InitializeBindingAssetTabContent()
984 Иначе
986   Вызывает DockTab->SetOnTabActivated(SDockTab::FOnTabActivatedCallback::CreateLambda([this](TSharedRef<SDockTab> Input, ETabActivationCause) { InitializeBindingAssetTabContent(); }))
992 Возвращает DockTab
```

<a id="sym-654611"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_BindingProperties::__anon3a7d1ffb0202

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 987 · function

```
FGroomCustomAssetEditorToolkit::SpawnTab_BindingProperties::__anon3a7d1ffb0202(TSharedRef<SDockTab> Input, ETabActivationCause)
```

Лямбда AST · строки 987–989

```
986 Захват лямбды — [this]
988 Вызывает InitializeBindingAssetTabContent()
```

<a id="sym-654612"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_PreviewSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 995 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 995–1017

```
997 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>(TEXT("AdvancedPreviewScene"));
999 Объявляет — TSharedRef<SWidget> PreviewSceneSettingsWidget = SNullWidget::NullWidget;
1000 Объявляет — TSharedPtr<class FAdvancedPreviewScene> PreviewScene = ViewportTab->GetAdvancedPreviewScene();
1001 Если (PreviewScene.IsValid())
1003   Записывает в PreviewSceneSettingsWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(PreviewScene.ToSharedRef())
1006 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) [ SNew(SBox) [ PreviewSceneSettingsWidget ] ];
1016 Возвращает SpawnedTab
```

<a id="sym-654613"></a>

## FGroomCustomAssetEditorToolkit::GetPreview_GroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 1019 · function

```
UGroomComponent * FGroomCustomAssetEditorToolkit::GetPreview_GroomComponent() const
```

Возвращает результат PreviewGroomComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1022

```
1021 Возвращает PreviewGroomComponent.Get()
```

<a id="sym-654614"></a>

## FGroomCustomAssetEditorToolkit::GetPreview_SkeletalMeshComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 1024 · function

```
USkeletalMeshComponent * FGroomCustomAssetEditorToolkit::GetPreview_SkeletalMeshComponent() const
```

Возвращает результат PreviewSkeletalMeshComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1024–1027

```
1026 Возвращает PreviewSkeletalMeshComponent.Get()
```

<a id="sym-654615"></a>

## FGroomCustomAssetEditorToolkit::SpawnViewportTab

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 1029 · function

```
TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnViewportTab(const FSpawnTabArgs & Args)
```

AST · строки 1029–1043

```
1031 Вызывает check(Args.GetTabId() == TabId_Viewport)
1032 Вызывает check(GetPreview_GroomComponent())
1034 Вызывает ViewportTab->SetSkeletalMeshComponent(GetPreview_SkeletalMeshComponent())
1035 Вызывает ViewportTab->SetGroomComponent(GetPreview_GroomComponent())
1037 Возвращает SNew(SDockTab) .Label(LOCTEXT("RenderTitle", "Render")) .TabColorScale(GetTabColorScale()) [ ViewportTab.ToSharedRef() ]
```

<a id="sym-654616"></a>

## FGroomCustomAssetEditorToolkit::PreviewBinding

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 1045 · function

```
void FGroomCustomAssetEditorToolkit::PreviewBinding(int32 BindingIndex)
```

AST · строки 1045–1077

```
1047 Если (BindingIndex >= 0 && GroomBindingAssetList.Get() && BindingIndex < GroomBindingAssetList->Bindings.Num())
1049   Записывает в GroomBindingAsset значение GroomBindingAssetList->Bindings[BindingIndex]
1051 Иначе
1053   Записывает в GroomBindingAsset значение nullptr
1056 Если (GroomBindingAsset.Get())
1058   Записывает в PreviewSkeletalMeshComponent значение NewObject<USkeletalMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient)
1059   Вызывает PreviewSkeletalMeshComponent->SetSkeletalMesh(GroomBindingAsset->GetTargetSkeletalMesh())
1060   Вызывает PreviewSkeletalMeshComponent->SetVisibility(true)
1061   Вызывает PreviewSkeletalMeshComponent->Activate(true)
1062   Вызывает PreviewGroomComponent->AttachToComponent(PreviewSkeletalMeshComponent.Get(), FAttachmentTransformRules::KeepRelativeTransform)
1063   Вызывает PreviewGroomComponent->SetGroomAsset(GroomAsset.Get(), GroomBindingAsset.Get())
1064   Записывает в PreviewSkeletalAnimationAsset значение GetFirstCompatibleAnimAsset(PreviewSkeletalMeshComponent.Get())
1065   Записывает в ActiveGroomBindingIndex значение BindingIndex
1067 Иначе
1069   Вызывает PreviewGroomComponent->SetBindingAsset(nullptr)
1070   Вызывает PreviewGroomComponent->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
1071   Записывает в PreviewSkeletalMeshComponent значение nullptr
1072   Записывает в PreviewSkeletalAnimationAsset значение nullptr
1073   Записывает в ActiveGroomBindingIndex значение -1
1076 Вызывает ViewportTab->SetSkeletalMeshComponent(GetPreview_SkeletalMeshComponent())
```

<a id="sym-654617"></a>

## FGroomCustomAssetEditorToolkit::GetActiveBindingIndex

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 1079 · function

```
int32 FGroomCustomAssetEditorToolkit::GetActiveBindingIndex() const
```

AST · строки 1079–1082

```
1081 Возвращает ActiveGroomBindingIndex
```

<a id="sym-654618"></a>

## FGroomCustomAssetEditorToolkit::GetSlateStyle

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomCustomAssetEditorToolkit.cpp, строка 1084 · function

```
FGroomEditorStyle * FGroomCustomAssetEditorToolkit::GetSlateStyle() const
```

Возвращает результат GroomEditorStyle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1087

```
1086 Возвращает GroomEditorStyle.Get()
```

<a id="sym-654619"></a>

## FGroomEditorCommands::FGroomEditorCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomEditorCommands.cpp, строка 10 · function

```
FGroomEditorCommands::FGroomEditorCommands()
```

AST · строки 10–18

```
10 Инициализирует — : TCommands<FGroomEditorCommands>( "GroomEditorCommands", // Context name for fast lookup NSLOCTEXT("Contexts", "GroomEditorMode", "Groom Tools"), // Localized context name for displaying NAME_None, // Parent FGroomEditorStyle::GetStyleName() // Icon Style Set )
17 Пустое тело функции.
```

<a id="sym-654620"></a>

## FGroomEditorCommands::RegisterCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomEditorCommands.cpp, строка 20 · function

```
void FGroomEditorCommands::RegisterCommands()
```

AST · строки 20–30

```
22 Вызывает UI_COMMAND(BeginHairPlaceTool, "HairPlace","Start the Hair Placement Tool", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(Simulate, "Simulate", "Start simulating Hair", EUserInterfaceActionType::Button, FInputChord(EKeys::S, EModifierKey::Alt))
24 Вызывает UI_COMMAND(ResetSimulation, "Reset", "Reset the running hair simulation", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(PauseSimulation, "Pause", "Pause the running hair simulation", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(PlaySimulation, "Play", "Play the hair simulation", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(PlayAnimation, "Play", "Play animation", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(StopAnimation, "Stop", "Stop animation", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-654621"></a>

## FGroomViewportLODCommands::FGroomViewportLODCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomEditorCommands.cpp, строка 38 · function

```
FGroomViewportLODCommands::FGroomViewportLODCommands()
```

AST · строки 38–46

```
38 Инициализирует — : TCommands<FGroomViewportLODCommands>( TEXT("GroomViewportLODCmd"), // Context name for fast lookup NSLOCTEXT("Contexts", "GroomViewportLODCmd", "Groom Viewport LOD Command"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
45 Пустое тело функции.
```

<a id="sym-654622"></a>

## FGroomViewportLODCommands::RegisterCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomEditorCommands.cpp, строка 48 · function

```
void FGroomViewportLODCommands::RegisterCommands()
```

AST · строки 48–52

```
50 Вызывает UI_COMMAND(LODAuto, "LOD Auto", "Automatically select LOD", EUserInterfaceActionType::RadioButton, FInputChord())
51 Вызывает UI_COMMAND(LOD0, "LOD 0", "Force select LOD 0", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-654623"></a>

## UGroomEditorMode::UGroomEditorMode

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomEditorMode.cpp, строка 15 · function

```
UGroomEditorMode::UGroomEditorMode()
```

AST · строки 15–22

```
17 Записывает в Info значение FEditorModeInfo( EM_GroomEditorModeId, LOCTEXT("GroomEditorMode", "Groom Editor"), FSlateIcon(), false)
```

<a id="sym-654624"></a>

## UGroomEditorMode::AllowWidgetMove

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomEditorMode.cpp, строка 24 · function

```
bool UGroomEditorMode::AllowWidgetMove()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-654625"></a>

## UGroomEditorMode::Enter

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomEditorMode.cpp, строка 29 · function

```
void UGroomEditorMode::Enter()
```

AST · строки 29–79

```
31 Вызывает Super::Enter()
33 Объявляет — const FGroomEditorCommands& ToolManagerCommands = FGroomEditorCommands::Get();
34 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
47 Ветка препроцессора — #ifdef TOOLED_ENABLE_VIEWPORT_INTERACTION
51   Объявляет — UEditorWorldExtensionCollection* ExtensionCollection = GEditor->GetEditorWorldExtensionsManager()->GetEditorWorldExtensions(GetWorld());
52   Вызывает check(ExtensionCollection != nullptr)
53   Записывает в this->ViewportWorldInteraction значение NewObject<UViewportWorldInteraction>(ExtensionCollection)
54   Вызывает ExtensionCollection->AddExtension(this->ViewportWorldInteraction)
56   Вызывает check(ViewportWorldInteraction != nullptr)
59   Вызывает this->ViewportWorldInteraction->SetUseInputPreprocessor(true)
60   Вызывает this->ViewportWorldInteraction->SetGizmoHandleType(EGizmoHandleTypes::All)
64   Объявляет — const TSharedRef< ILevelEditor >& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor").GetFirstLevelEditor().ToSharedRef();
67   Объявляет — TSharedPtr<FEditorViewportClient> ViewportClient;
69   Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = LevelEditor->GetActiveViewportInterface();
70   Если (ActiveLevelViewport.IsValid())
72     Записывает в ViewportClient значение StaticCastSharedRef<SLevelViewport>(ActiveLevelViewport->AsWidget())->GetViewportClient()
76   Вызывает this->ViewportWorldInteraction->SetDefaultOptionalViewportClient(ViewportClient)
```

<a id="sym-654626"></a>

## UGroomEditorMode::Exit

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomEditorMode.cpp, строка 81 · function

```
void UGroomEditorMode::Exit()
```

AST · строки 81–111

```
83 Ветка препроцессора — #ifdef TOOLED_ENABLE_VIEWPORT_INTERACTION
87   Если (IViewportInteractionModule::IsAvailable())
89     Если (ViewportWorldInteraction != nullptr)
91       Вызывает ViewportWorldInteraction->ReleaseMouseCursorInteractor()
94       Вызывает ViewportWorldInteraction->SetTransformGizmoVisible(true)
99       Объявляет — UEditorWorldExtensionCollection* ExtensionCollection = GEditor->GetEditorWorldExtensionsManager()->GetEditorWorldExtensions(GetWorld());
100       Если (ExtensionCollection != nullptr)
102         Вызывает ExtensionCollection->RemoveExtension(ViewportWorldInteraction)
105       Записывает в ViewportWorldInteraction значение nullptr
110 Вызывает Super::Exit()
```

<a id="sym-654627"></a>

## UGroomFactory::UGroomFactory

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomFactory.cpp, строка 9 · function

```
UGroomFactory::UGroomFactory()
```

AST · строки 9–17

```
11 Записывает в SupportedClass значение UGroomAsset::StaticClass()
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
15 Записывает в bText значение false
16 Записывает в bEditorImport значение true
```

<a id="sym-654628"></a>

## UGroomFactory::FactoryCreateNew

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomFactory.cpp, строка 19 · function

```
UObject * UGroomFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–39

```
21 Объявляет — UGroomAsset* Groom = NewObject<UGroomAsset>(InParent, InName, Flags | RF_Transactional);
24 Вызывает Groom->SetNumGroup(1)
25 Записывает в Groom->GetHairGroupsLOD()[0].LODs[0].GeometryType значение EGroomGeometryType::Cards
26 Записывает в Groom->GetHairGroupsInterpolation()[0].InterpolationSettings.bUseUniqueGuide значение true
29 Вызывает Groom->GetHairGroupsPlatformData()[0].Cards.LODs.SetNum(1)
30 Вызывает Groom->GetHairGroupsPlatformData()[0].Meshes.LODs.SetNum(1)
32 Вызывает Groom->UpdateHairGroupsInfo()
33 Вызывает Groom->UpdateCachedSettings()
34 Вызывает Groom->InitResources()
36 Вызывает UE::Groom::BuildGroomDataflowAsset(Groom)
38 Возвращает Groom
```

<a id="sym-654629"></a>

## UGroomFactory::GetDefaultNewAssetName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomFactory.cpp, строка 41 · function

```
FString UGroomFactory::GetDefaultNewAssetName() const
```

AST · строки 41–44

```
43 Возвращает FString(TEXT("GA_NewGroomAsset"))
```

<a id="sym-654630"></a>

## GetGroomImportStatus

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 24 · function

```
FGroomImportStatus GetGroomImportStatus(UGroomHairGroupsPreview * InDescription,UGroomCacheImportOptions * InGroomCacheImportOptions,UGroomHairGroupsMapping * InGroupMapping)
```

AST · строки 24–145

```
26 Объявляет — FGroomImportStatus Out;
27 Записывает в Out.Status значение EHairDescriptionStatus::None
28 Если (!InDescription)
30   Вызывает EnumAddFlags(Out.Status, EHairDescriptionStatus::Unknown)
31   Возвращает Out
34 Объявляет — const bool bImportGroomAsset = !InGroomCacheImportOptions || InGroomCacheImportOptions->ImportSettings.bImportGroomAsset;
35 Объявляет — const bool bImportGroomCache = InGroomCacheImportOptions && InGroomCacheImportOptions->ImportSettings.bImportGroomCache;
36 Если (!bImportGroomAsset && !bImportGroomCache)
38   Вызывает EnumAddFlags(Out.Status, EHairDescriptionStatus::Unknown)
39   Возвращает Out
42 Если (InDescription->Groups.Num() == 0)
44   Вызывает EnumAddFlags(Out.Status, EHairDescriptionStatus::NoGroup)
45   Возвращает Out
50 Объявляет — bool bGuidesOnly = false;
51 Перебор — for (const FGroomHairGroupPreview& Group : InDescription->Groups)
53   Если (Group.CurveCount == 0)
55     Вызывает EnumAddFlags(Out.Status, EHairDescriptionStatus::NoCurve)
56     Если (Group.GuideCount > 0)
58       Записывает в bGuidesOnly значение true
60     Выходит из ближайшего цикла или switch — break;
65 Перебор — for (const FGroomHairGroupPreview& Group : InDescription->Groups)
67   Если (Group.Flags & uint32(EHairGroupInfoFlags::HasTrimmedCurve))
69     Вызывает EnumAddFlags(Out.Status, EHairDescriptionStatus::CurveLimit)
71   Если (Group.Flags & uint32(EHairGroupInfoFlags::HasTrimmedPoint))
73     Вызывает EnumAddFlags(Out.Status, EHairDescriptionStatus::PointLimit)
75   Если (Group.Flags & uint32(EHairGroupInfoFlags::HasInvalidPoint))
77     Вызывает EnumAddFlags(Out.Status, EHairDescriptionStatus::InvalidPoint)
81 Если (InGroupMapping && !InGroupMapping->HasValidMapping())
83   Вызывает EnumAddFlags(Out.Status, EHairDescriptionStatus::InvalidGroupMapping)
86 Если (!bImportGroomCache)
88   Вызывает EnumAddFlags(Out.Status, EHairDescriptionStatus::GroomValid)
89   Возвращает Out
93 Записывает в Out.bImportGroomAssetState значение InGroomCacheImportOptions->ImportSettings.bImportGroomAsset
94 Записывает в Out.bImportGroomCacheState значение InGroomCacheImportOptions->ImportSettings.bImportGroomCache
95 Записывает в Out.GroomAsset значение InGroomCacheImportOptions->ImportSettings.GroomAsset
97 Если (!InGroomCacheImportOptions->ImportSettings.bImportGroomAsset)
100   Объявляет — UGroomAsset* GroomAssetForCache = Cast<UGroomAsset>(InGroomCacheImportOptions->ImportSettings.GroomAsset.TryLoad());
101   Если (!GroomAssetForCache)
104     Вызывает EnumAddFlags(Out.Status, bGuidesOnly ? EHairDescriptionStatus::GuidesOnly : EHairDescriptionStatus::GroomCache)
105     Возвращает Out
108   Объявляет — const TArray<FHairGroupPlatformData>& GroomHairGroupsData = GroomAssetForCache->GetHairGroupsPlatformData();
109   Если (GroomHairGroupsData.Num() != InDescription->Groups.Num())
111     Вызывает EnumAddFlags(Out.Status, bGuidesOnly ? EHairDescriptionStatus::GuidesOnlyIncompatible : EHairDescriptionStatus::GroomCacheIncompatible)
112     Возвращает Out
115   Цикл — for (int32 Index = 0; Index < GroomHairGroupsData.Num(); ++Index)
118     Если (!bGuidesOnly && InDescription->Groups[Index].CurveCount != GroomHairGroupsData[Index].Strands.BulkData.GetNumCurves())
120       Вызывает EnumAddFlags(Out.Status, EHairDescriptionStatus::GroomCacheIncompatible)
121       Выходит из ближайшего цикла или switch — break;
127     Если (InDescription->Groups[Index].GuideCount > 0 && InDescription->Groups[Index].GuideCount != GroomHairGroupsData[Index].Guides.BulkData.GetNumCurves())
130       Вызывает EnumAddFlags(Out.Status, bGuidesOnly ? EHairDescriptionStatus::GuidesOnlyIncompatible : EHairDescriptionStatus::GroomCacheIncompatible)
131       Выходит из ближайшего цикла или switch — break;
135   Вызывает EnumAddFlags(Out.Status, bGuidesOnly ? EHairDescriptionStatus::GuidesOnlyCompatible : EHairDescriptionStatus::GroomCacheCompatible)
137 Иначе
141   Вызывает EnumAddFlags(Out.Status, bGuidesOnly ? EHairDescriptionStatus::GuidesOnly : EHairDescriptionStatus::GroomValid)
144 Возвращает Out
```

<a id="sym-654631"></a>

## SGroomImportOptionsWindow::UpdateStatus

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 147 · function

```
void SGroomImportOptionsWindow::UpdateStatus(UGroomHairGroupsPreview * Description) const
```

AST · строки 147–157

```
149 Записывает в ImportStatus значение GetGroomImportStatus(Description, GroomCacheImportOptions, GroupsMapping)
152 Если (EnumHasAnyFlags(ImportStatus.Status, EHairDescriptionStatus::NoCurve) && EnumHasAnyFlags(ImportStatus.Status, EHairDescriptionStatus::GuidesOnlyCompatible))
155   Вызывает EnumRemoveFlags(ImportStatus.Status, EHairDescriptionStatus::NoCurve)
```

<a id="sym-654632"></a>

## GetGroomImportStatusText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 159 · function

```
FText GetGroomImportStatusText(FGroomImportStatus In,bool bAddPrefix)
```

AST · строки 159–184

```
161 Объявляет — FString Out;
162 Если (bAddPrefix)
164   Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::Error))
164     Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText0", "Error\n").ToString()
165   Иначе
165     Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::Warning))
165       Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText1", "Warning\n").ToString()
166     Иначе
166       Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::Valid))
166         Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText2", "Valid\n").ToString()
169 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::NoCurve))
169   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText3", "Some groups have 0 curves.\n").ToString()
170 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::NoGroup))
170   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText4", "The groom does not contain any group.\n").ToString()
171 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::GroomCache))
171   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText5", "A compatible groom asset must be provided to import the groom cache.\n").ToString()
172 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::GroomCacheCompatible))
172   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText6", "The groom cache is compatible with the groom asset provided.\n").ToString()
173 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::GroomCacheIncompatible))
173   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText7", "The groom cache is incompatible with the groom asset provided.\n").ToString()
174 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::GuidesOnly))
174   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText8", "Only guides were detected. A compatible groom asset must be provided.\n").ToString()
175 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::GuidesOnlyCompatible))
175   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText9", "Only guides were detected. The groom asset provided is compatible.\n").ToString()
176 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::GuidesOnlyIncompatible))
176   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText10", "Only guides were detected. The groom asset provided is incompatible.\n").ToString()
177 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::CurveLimit))
177   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText11", "At least one group contains more curves than allowed limit (Max:4M). Curves beyond that limit will be trimmed.\n").ToString()
177   Операция — static_assert(HAIR_MAX_NUM_CURVE_PER_GROUP == 4194303);
178 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::PointLimit))
178   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText12", "At least one group contains more control points per curve than the allowed limit (Max:255). Control points beyond that limit will be trimmed.\n").ToString()
178   Операция — static_assert(HAIR_MAX_NUM_POINT_PER_CURVE == 255);
179 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::InvalidPoint))
179   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText13", "At least one group contains a curve with invalid points. These curves will be trimmed from the asset.\n").ToString()
180 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::InvalidGroupMapping))
180   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText15", "No mapping found using group names.\n").ToString()
181 Если (EnumHasAnyFlags(In.Status, EHairDescriptionStatus::Unknown))
181   Обновляет Out операцией += с LOCTEXT("GroomOptionsWindow_ValidationText14", "Unknown\n").ToString()
183 Возвращает FText::FromString(Out)
```

<a id="sym-654633"></a>

## SGroomImportOptionsWindow::GetStatusText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 186 · function

```
FText SGroomImportOptionsWindow::GetStatusText() const
```

Возвращает результат GetGroomImportStatusText с аргументами ImportStatus, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает GetGroomImportStatusText(ImportStatus, true)
```

<a id="sym-654634"></a>

## SGroomImportOptionsWindow::GetStatusColor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 191 · function

```
FSlateColor SGroomImportOptionsWindow::GetStatusColor() const
```

AST · строки 191–198

```
193 Если (EnumHasAnyFlags(ImportStatus.Status, EHairDescriptionStatus::Error))
193   Возвращает FLinearColor(0.80f, 0, 0, 1)
194 Если (EnumHasAnyFlags(ImportStatus.Status, EHairDescriptionStatus::Warning))
194   Возвращает FLinearColor(0.80f, 0.80f, 0, 1)
195 Если (EnumHasAnyFlags(ImportStatus.Status, EHairDescriptionStatus::Valid))
195   Возвращает FLinearColor(0, 0.80f, 0, 1)
197 Возвращает FLinearColor(1, 1, 1)
```

<a id="sym-654635"></a>

## AddAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 200 · function

```
void AddAttribute(SVerticalBox::FScopedWidgetSlotArguments & Slot,FText AttributeLegend)
```

AST · строки 200–226

```
202 Объявляет — const FLinearColor AttributeColor(0.72f, 0.72f, 0.20f);
203 Объявляет — const FSlateFontInfo AttributeFont = FAppStyle::GetFontStyle("CurveEd.InfoFont");
204 Объявляет — const FSlateFontInfo AttributeResultFont = FAppStyle::GetFontStyle("CurveEd.InfoFont");
206 Операция — Slot .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10, 0, 0, 0) [ SNew(STextBlock) .Font(AttributeFont) .Text(AttributeLegend) .ColorAndOpacity(AttributeColor) ] ] ]
```

<a id="sym-654636"></a>

## AddGroupRemappingNoFoundMessage

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 228 · function

```
void AddGroupRemappingNoFoundMessage(SVerticalBox::FScopedWidgetSlotArguments & Slot,UGroomHairGroupsMapping * InMapping)
```

AST · строки 228–257

```
230 Объявляет — const FLinearColor AttributeColor(0.0f, 0.72f, 0.0f);
231 Объявляет — const FSlateFontInfo AttributeFont = FAppStyle::GetFontStyle("CurveEd.InfoFont");
232 Объявляет — const FSlateFontInfo AttributeResultFont = FAppStyle::GetFontStyle("CurveEd.InfoFont");
234 Объявляет — FText MessageText = LOCTEXT("GroomGroupMapping_NotFound", "No mapping found using group names. Edit the mapping manually or use default values.");
235 Объявляет — FLinearColor MessageColor = FLinearColor::Red;
237 Операция — Slot .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10, 0, 0, 0) [ SNew(STextBlock) .Font(AttributeFont) .Text(MessageText) .ColorAndOpacity(MessageColor) ] ] ]
```

<a id="sym-654637"></a>

## GetHairAttributeLocText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 259 · function

```
FText GetHairAttributeLocText(EHairAttribute In,uint32 InFlags)
```

AST · строки 259–276

```
262 Операция — static_assert(uint32(EHairAttribute::Count) == 8);
264 Выбор ветви — switch (In)
266   Ветка EHairAttribute::Width
266     Возвращает LOCTEXT("GroomOptionsWindow_HasWidth", "Width")
267   Ветка EHairAttribute::RootUV
267     Возвращает HasHairAttributeFlags(InFlags, EHairAttributeFlags::HasRootUDIM) ? LOCTEXT("GroomOptionsWindow_HasRootUDIM", "Root UV (UDIM)") : LOCTEXT("GroomOptionsWindow_HasRootUV", "Root UV")
268   Ветка EHairAttribute::ClumpID
268     Возвращает HasHairAttributeFlags(InFlags, EHairAttributeFlags::HasMultipleClumpIDs) ? LOCTEXT("GroomOptionsWindow_HasClumpIDs", "Clump IDs (3)") : LOCTEXT("GroomOptionsWindow_HasClumpID", "Clump ID")
269   Ветка EHairAttribute::StrandID
269     Возвращает LOCTEXT("GroomOptionsWindow_HasStrandID", "Strand ID")
270   Ветка EHairAttribute::PrecomputedGuideWeights
270     Возвращает LOCTEXT("GroomOptionsWindow_HasPercomputedGuideWeights", "Pre-Computed Guide Weights")
271   Ветка EHairAttribute::Color
271     Возвращает LOCTEXT("GroomOptionsWindow_HasColor", "Color")
272   Ветка EHairAttribute::Roughness
272     Возвращает LOCTEXT("GroomOptionsWindow_HasRoughness", "Roughness")
273   Ветка EHairAttribute::AO
273     Возвращает LOCTEXT("GroomOptionsWindow_HasAO", "AO")
275 Возвращает FText::GetEmpty()
```

<a id="sym-654638"></a>

## SGroomImportOptionsWindow::AddImportButtons

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 278 · function

```
TSharedRef<SWidget> SGroomImportOptionsWindow::AddImportButtons(FText InMainButtonLabel,bool bShowImportAllButton)
```

AST · строки 278–329

```
280 Если (bShowImportAllButton)
282   Возвращает SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(InMainButtonLabel) .IsEnabled(this, &SGroomImportOptionsWindow::CanImport) .OnClicked(this, &SGroomImportOptionsWindow::OnImport) ] + SUniformGridPanel::Slot(1, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("GroomOptionWindow_ImportAll", "Import All")) .ToolTipText(LOCTEXT("GroomOptionWindow_ImportAll_ToolTip", "Import all files with these same settings")) .IsEnabled(this, &SGroomImportOptionsWindow::CanImport) .OnClicked(this, &SGroomImportOptionsWindow::OnImportAll) ] + SUniformGridPanel::Slot(2, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("GroomOptionWindow_Cancel", "Cancel")) .OnClicked(this, &SGroomImportOptionsWindow::OnCancel) ]
309 Иначе
311   Возвращает SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(InMainButtonLabel) .IsEnabled(this, &SGroomImportOptionsWindow::CanImport) .OnClicked(this, &SGroomImportOptionsWindow::OnImport) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("GroomOptionWindow_Cancel", "Cancel")) .OnClicked(this, &SGroomImportOptionsWindow::OnCancel) ]
```

<a id="sym-654639"></a>

## SGroomImportOptionsWindow::Construct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 331 · function

```
void SGroomImportOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 331–526

```
333 Записывает в ImportOptions значение InArgs._ImportOptions
334 Записывает в GroomCacheImportOptions значение InArgs._GroomCacheImportOptions
335 Записывает в GroupsPreview значение InArgs._GroupsPreview
336 Записывает в GroupsMapping значение InArgs._GroupsMapping
337 Записывает в WidgetWindow значение InArgs._WidgetWindow
339 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
340 Объявляет — FDetailsViewArgs DetailsViewArgs;
341 Записывает в DetailsViewArgs.bAllowSearch значение false
342 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
344 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
345 Вызывает DetailsView->SetObject(ImportOptions)
347 Записывает в DetailsView2 значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
348 Вызывает DetailsView2->SetObject(GroupsPreview)
350 Записывает в DetailsView3 значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
351 Вызывает DetailsView3->SetObject(GroupsMapping)
353 Записывает в GroomCacheDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
354 Вызывает GroomCacheDetailsView->SetObject(GroomCacheImportOptions)
356 Записывает в ImportStatus.Status значение EHairDescriptionStatus::None
357 Вызывает UpdateStatus(GroupsPreview)
360 Объявляет — uint32 Attributes = 0;
361 Объявляет — uint32 AttributeFlags = 0;
362 Перебор — for (const FGroomHairGroupPreview& Group : GroupsPreview->Groups)
364   Обновляет Attributes операцией |= с Group.Attributes
365   Обновляет AttributeFlags операцией |= с Group.AttributeFlags
368 Объявляет — FText bHasAttributeText = LOCTEXT("GroomOptionsWindow_HasAttributeNone", "None");
369 Объявляет — FLinearColor bHasAttributeColor = FLinearColor(0.80f, 0, 0, 1);
370 Если (Attributes != 0)
372   Записывает в bHasAttributeText значение LOCTEXT("GroomOptionsWindow_HasAttributeValid", "Valid")
373   Записывает в bHasAttributeColor значение FLinearColor(0, 0.80f, 0, 1)
376 Объявляет — auto VerticalSlot = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("CurrentFile", "Current File: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("GroomOptionsWindow_StatusFile", "Status File: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SGroomImportOptionsWindow::GetStatusText))) .ColorAndOpacity(TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &SGroomImportOptionsWindow::GetStatusColor))) ] ] ] // Insert title of for the attributes +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("GroomOptionsWindow_Attribute", "Attributes: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(bHasAttributeText) .ColorAndOpacity(bHasAttributeColor) ] ] ] // All optional attribute will be inserted here // The widget are inserted at the end of this function + SVerticalBox::Slot() .Padding(2) .MaxHeight(500.0f) [ DetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ GroomCacheDetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ DetailsView2->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ DetailsView3->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ AddImportButtons(InArgs._ButtonLabel, InArgs._bShowImportAllButton) ];
505 Объявляет — uint32 AttributeSlotIndex = 3;
506 Цикл — for (uint32 AttributeIt = 0; AttributeIt < uint32(EHairAttribute::Count); ++AttributeIt)
508   Объявляет — const EHairAttribute AttributeType = (EHairAttribute)AttributeIt;
509   Если (HasHairAttribute(Attributes, AttributeType))
511     Объявляет — SVerticalBox::FScopedWidgetSlotArguments SlotArg = VerticalSlot->InsertSlot(AttributeSlotIndex++);
512     Вызывает AddAttribute(SlotArg, GetHairAttributeLocText(AttributeType, AttributeFlags))
516 Если (GroupsMapping && !GroupsMapping->HasValidMapping())
518   Объявляет — SVerticalBox::FScopedWidgetSlotArguments SlotArg = VerticalSlot->InsertSlot(AttributeSlotIndex++);
519   Вызывает AddGroupRemappingNoFoundMessage(SlotArg, GroupsMapping)
522 Операция — this->ChildSlot [ VerticalSlot ]
```

<a id="sym-654640"></a>

## SGroomImportOptionsWindow::CanImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 528 · function

```
bool SGroomImportOptionsWindow::CanImport() const
```

AST · строки 528–544

```
530 Объявляет — bool bNeedUpdate = ImportStatus.Status == EHairDescriptionStatus::None;
531 Если (GroomCacheImportOptions)
533   Обновляет bNeedUpdate операцией |= с ImportStatus.bImportGroomAssetState != GroomCacheImportOptions->ImportSettings.bImportGroomAsset
534   Обновляет bNeedUpdate операцией |= с ImportStatus.bImportGroomCacheState != GroomCacheImportOptions->ImportSettings.bImportGroomCache
535   Обновляет bNeedUpdate операцией |= с ImportStatus.GroomAsset != GroomCacheImportOptions->ImportSettings.GroomAsset
538 Если (bNeedUpdate)
540   Вызывает UpdateStatus(GroupsPreview)
543 Возвращает EnumHasAnyFlags(ImportStatus.Status, EHairDescriptionStatus::Valid | EHairDescriptionStatus::Warning)
```

<a id="sym-654641"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 554 · prototype

```
ENUM_CLASS_FLAGS(EGroomOptionsVisibility)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-654642"></a>

## DisplayOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 556 · function

```
TSharedPtr<SGroomImportOptionsWindow> DisplayOptions(UGroomImportOptions * ImportOptions,UGroomCacheImportOptions * GroomCacheImportOptions,UGroomHairGroupsPreview * GroupsPreview,UGroomHairGroupsMapping * GroupsMapping,const FString & FilePath,EGroomOptionsVisibility VisibilityFlag,FText WindowTitle,FText InButtonLabel,bool bInShowImportAllButton)
```

AST · строки 556–615

```
567 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .SizingRule(ESizingRule::Autosized);
571 Объявляет — TSharedPtr<SGroomImportOptionsWindow> OptionsWindow;
573 Объявляет — FProperty* ConversionOptionsProperty = FindFProperty<FProperty>(ImportOptions->GetClass(), GET_MEMBER_NAME_CHECKED(UGroomImportOptions, ConversionSettings));
574 Если (ConversionOptionsProperty)
576   Если (EnumHasAnyFlags(VisibilityFlag, EGroomOptionsVisibility::ConversionOptions))
578     Вызывает ConversionOptionsProperty->SetMetaData(TEXT("ShowOnlyInnerProperties"), TEXT("1"))
579     Вызывает ConversionOptionsProperty->SetMetaData(TEXT("Category"), TEXT("Conversion"))
581   Иначе
585     Вызывает ConversionOptionsProperty->RemoveMetaData(TEXT("ShowOnlyInnerProperties"))
586     Вызывает ConversionOptionsProperty->SetMetaData(TEXT("Category"), TEXT("Hidden"))
590 Объявляет — FString FileName = FPaths::GetCleanFilename(FilePath);
591 Вызывает Window->SetContent ( SAssignNew(OptionsWindow, SGroomImportOptionsWindow) .ImportOptions(ImportOptions) .GroomCacheImportOptions(GroomCacheImportOptions) .GroupsPreview(GroupsPreview) .GroupsMapping(GroupsMapping) .WidgetWindow(Window) .FullPath(FText::FromString(FileName)) .ButtonLabel(InButtonLabel) .bShowImportAllButton(bInShowImportAllButton) )
604 Объявляет — TSharedPtr<SWindow> ParentWindow;
606 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
608   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
609   Записывает в ParentWindow значение MainFrame.GetParentWindow()
612 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
614 Возвращает OptionsWindow
```

<a id="sym-654643"></a>

## SGroomImportOptionsWindow::DisplayImportOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 617 · function

```
TSharedPtr<SGroomImportOptionsWindow> SGroomImportOptionsWindow::DisplayImportOptions(UGroomImportOptions * ImportOptions,UGroomCacheImportOptions * GroomCacheImportOptions,UGroomHairGroupsPreview * GroupsPreview,UGroomHairGroupsMapping * GroupsMapping,const FString & FilePath,bool bShowImportAllButton)
```

AST · строки 617–622

```
620 Объявляет — UGroomCacheImportOptions* GroomCacheOptions = GroomCacheImportOptions && GroomCacheImportOptions->ImportSettings.bImportGroomCache ? GroomCacheImportOptions : nullptr;
621 Возвращает DisplayOptions(ImportOptions, GroomCacheOptions, GroupsPreview, GroupsMapping, FilePath, EGroomOptionsVisibility::All, LOCTEXT("GroomImportWindowTitle", "Groom Import Options"), LOCTEXT("Import", "Import"), bShowImportAllButton)
```

<a id="sym-654644"></a>

## SGroomImportOptionsWindow::DisplayRebuildOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.cpp, строка 624 · function

```
TSharedPtr<SGroomImportOptionsWindow> SGroomImportOptionsWindow::DisplayRebuildOptions(UGroomImportOptions * ImportOptions,UGroomHairGroupsPreview * GroupsPreview,UGroomHairGroupsMapping * GroupsMapping,const FString & FilePath)
```

AST · строки 624–627

```
626 Возвращает DisplayOptions(ImportOptions, nullptr, GroupsPreview, GroupsMapping, FilePath, EGroomOptionsVisibility::BuildOptions, LOCTEXT("GroomRebuildWindowTitle ", "Groom Build Options"), LOCTEXT("Build", "Build"), false /*bShowImportAllButton*/)
```

<a id="sym-654645"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 44 · prototype

```
ENUM_CLASS_FLAGS(EHairDescriptionStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-654646"></a>

## GetGroomImportStatus

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 54 · prototype

```
FGroomImportStatus GetGroomImportStatus(UGroomHairGroupsPreview * InDescription,UGroomCacheImportOptions * InGroomCacheImportOptions,UGroomHairGroupsMapping * InGroupMapping)
```

[Разбор связанной реализации](symbols-0655.md#sym-654630)

<a id="sym-654647"></a>

## GetGroomImportStatusText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 55 · prototype

```
FText GetGroomImportStatusText(FGroomImportStatus In,bool bAddPrefix)
```

[Разбор связанной реализации](symbols-0655.md#sym-654632)

<a id="sym-654648"></a>

## SGroomImportOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 60 · function

```
SGroomImportOptionsWindow::SLATE_BEGIN_ARGS(SGroomImportOptionsWindow)
```

AST · строки 60–69

```
61 Инициализирует — : _ImportOptions(nullptr) , _GroomCacheImportOptions(nullptr) , _GroupsPreview(nullptr) , _GroupsMapping(nullptr) , _WidgetWindow() , _FullPath() , _ButtonLabel() , _bShowImportAllButton(false)
69 Пустое тело функции.
```

<a id="sym-654649"></a>

## SGroomImportOptionsWindow::Construct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 82 · prototype

```
void SGroomImportOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0655.md#sym-654639)

<a id="sym-654650"></a>

## SGroomImportOptionsWindow::SupportsKeyboardFocus

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 83 · function

```
bool SGroomImportOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–83

```
83 Возвращает true
```

<a id="sym-654651"></a>

## SGroomImportOptionsWindow::DisplayImportOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 85 · prototype

```
TSharedPtr<SGroomImportOptionsWindow> SGroomImportOptionsWindow::DisplayImportOptions(UGroomImportOptions * ImportOptions,UGroomCacheImportOptions * GroomCacheImportOptions,UGroomHairGroupsPreview * GroupsPreview,UGroomHairGroupsMapping * GroupsMapping,const FString & FilePath,bool bShowImportAllButton)
```

[Разбор связанной реализации](symbols-0655.md#sym-654643)

<a id="sym-654652"></a>

## SGroomImportOptionsWindow::DisplayRebuildOptions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 93 · prototype

```
TSharedPtr<SGroomImportOptionsWindow> SGroomImportOptionsWindow::DisplayRebuildOptions(UGroomImportOptions * ImportOptions,UGroomHairGroupsPreview * GroupsPreview,UGroomHairGroupsMapping * GroupsMapping,const FString & FilePath)
```

[Разбор связанной реализации](symbols-0655.md#sym-654644)

<a id="sym-654653"></a>

## SGroomImportOptionsWindow::OnImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 99 · function

```
FReply SGroomImportOptionsWindow::OnImport()
```

AST · строки 99–108

```
101 Записывает в bShouldImport значение true
102 Записывает в bShouldImportAll значение false
103 Если (WidgetWindow.IsValid())
105   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
107 Возвращает FReply::Handled()
```

<a id="sym-654654"></a>

## SGroomImportOptionsWindow::OnImportAll

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 110 · function

```
FReply SGroomImportOptionsWindow::OnImportAll()
```

AST · строки 110–119

```
112 Записывает в bShouldImport значение true
113 Записывает в bShouldImportAll значение true
114 Если (WidgetWindow.IsValid())
116   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
118 Возвращает FReply::Handled()
```

<a id="sym-654655"></a>

## SGroomImportOptionsWindow::OnCancel

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 121 · function

```
FReply SGroomImportOptionsWindow::OnCancel()
```

AST · строки 121–130

```
123 Записывает в bShouldImport значение false
124 Записывает в bShouldImportAll значение false
125 Если (WidgetWindow.IsValid())
127   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
129 Возвращает FReply::Handled()
```

<a id="sym-654656"></a>

## SGroomImportOptionsWindow::OnKeyDown

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 132 · function

```
FReply SGroomImportOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 132–140

```
134 Если (InKeyEvent.GetKey() == EKeys::Escape)
136   Возвращает OnCancel()
139 Возвращает FReply::Unhandled()
```

<a id="sym-654657"></a>

## SGroomImportOptionsWindow::ShouldImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 142 · function

```
bool SGroomImportOptionsWindow::ShouldImport() const
```

AST · строки 142–145

```
144 Возвращает bShouldImport
```

<a id="sym-654658"></a>

## SGroomImportOptionsWindow::ShouldImportAll

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 147 · function

```
bool SGroomImportOptionsWindow::ShouldImportAll() const
```

AST · строки 147–150

```
149 Возвращает bShouldImportAll
```

<a id="sym-654659"></a>

## SGroomImportOptionsWindow::SGroomImportOptionsWindow

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 152 · function

```
SGroomImportOptionsWindow::SGroomImportOptionsWindow()
```

AST · строки 152–157

```
153 Инициализирует — : ImportOptions(nullptr) , GroomCacheImportOptions(nullptr) , GroupsPreview(nullptr) , GroupsMapping(nullptr)
157 Пустое тело функции.
```

<a id="sym-654660"></a>

## SGroomImportOptionsWindow::CanImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 161 · prototype

```
bool SGroomImportOptionsWindow::CanImport() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654640)

<a id="sym-654661"></a>

## SGroomImportOptionsWindow::UpdateStatus

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 162 · prototype

```
void SGroomImportOptionsWindow::UpdateStatus(UGroomHairGroupsPreview * Description) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654631)

<a id="sym-654662"></a>

## SGroomImportOptionsWindow::GetStatusText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 163 · prototype

```
FText SGroomImportOptionsWindow::GetStatusText() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654633)

<a id="sym-654663"></a>

## SGroomImportOptionsWindow::GetStatusColor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 164 · prototype

```
FSlateColor SGroomImportOptionsWindow::GetStatusColor() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654634)

<a id="sym-654664"></a>

## SGroomImportOptionsWindow::AddImportButtons

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomImportOptionsWindow.h, строка 165 · prototype

```
TSharedRef<SWidget> SGroomImportOptionsWindow::AddImportButtons(FText InMainButtonLabel,bool bShowImportAllButton)
```

[Разбор связанной реализации](symbols-0655.md#sym-654638)

<a id="sym-654665"></a>

## FGroomMaterialDetails::FGroomMaterialDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 68 · function

```
FGroomMaterialDetails::FGroomMaterialDetails(IGroomCustomAssetEditorToolkit * InToolkit)
```

AST · строки 68–76

```
69 Инициализирует — : GroomDetailLayout(nullptr)
71 Если (InToolkit)
73   Записывает в GroomAsset значение InToolkit->GetCustomAsset()
75 Записывает в bDeleteWarningConsumed значение false
```

<a id="sym-654666"></a>

## FGroomMaterialDetails::~FGroomMaterialDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 78 · function

```
FGroomMaterialDetails::~FGroomMaterialDetails()
```

AST · строки 78–81

```
79 Пустое тело функции.
```

<a id="sym-654667"></a>

## FGroomMaterialDetails::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 83 · function

```
TSharedRef<IDetailCustomization> FGroomMaterialDetails::MakeInstance(IGroomCustomAssetEditorToolkit * InToolkit)
```

AST · строки 83–86

```
85 Возвращает MakeShareable(new FGroomMaterialDetails(InToolkit))
```

<a id="sym-654668"></a>

## FGroomMaterialDetails::OnCopyMaterialList

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 88 · function

```
void FGroomMaterialDetails::OnCopyMaterialList()
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-654669"></a>

## FGroomMaterialDetails::OnPasteMaterialList

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 92 · function

```
void FGroomMaterialDetails::OnPasteMaterialList()
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-654670"></a>

## FGroomMaterialDetails::OnCanCopyMaterialList

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 96 · function

```
bool FGroomMaterialDetails::OnCanCopyMaterialList() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-654671"></a>

## FGroomMaterialDetails::AddMaterials

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 101 · function

```
void FGroomMaterialDetails::AddMaterials(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 101–182

```
103 Если (!GroomAsset)
105   Завершает вызов без значения
110 Объявляет — FString MaterialCategoryName = FString(TEXT("Material Slots"));
111 Объявляет — IDetailCategoryBuilder& MaterialCategory = DetailLayout.EditCategory(*MaterialCategoryName, FText::GetEmpty(), ECategoryPriority::Important);
112 Операция — MaterialCategory.AddCustomRow(LOCTEXT("AddLODLevelCategories_MaterialArrayOperationAdd", "Materials Operation Add Material Slot")) .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FGroomMaterialDetails::OnCopyMaterialList), FCanExecuteAction::CreateSP(this, &FGroomMaterialDetails::OnCanCopyMaterialList))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FGroomMaterialDetails::OnPasteMaterialList))) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("AddLODLevelCategories_MaterialArrayOperations", "Material Slots")) ] .ValueContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FGroomMaterialDetails::GetMaterialArrayText) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, 1.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .Text(LOCTEXT("AddLODLevelCategories_MaterialArrayOpAdd", "Add Material Slot")) .ToolTipText(LOCTEXT("AddLODLevelCategories_MaterialArrayOpAdd_Tooltip", "Add Material Slot at the end of the Material slot array. Those Material slots can be used to override a LODs section, (not the base LOD)")) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .OnClicked(this, &FGroomMaterialDetails::AddMaterialSlot) .IsEnabled(true) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
164 Объявляет — FMaterialListDelegates MaterialListDelegates;
166 Вызывает MaterialListDelegates.OnGetMaterials.BindSP(this, &FGroomMaterialDetails::OnGetMaterialsForArray, 0)
167 Вызывает MaterialListDelegates.OnMaterialChanged.BindSP(this, &FGroomMaterialDetails::OnMaterialArrayChanged, 0)
168 Вызывает MaterialListDelegates.OnGenerateCustomNameWidgets.BindSP(this, &FGroomMaterialDetails::OnGenerateCustomNameWidgetsForMaterialArray)
169 Вызывает MaterialListDelegates.OnGenerateCustomMaterialWidgets.BindSP(this, &FGroomMaterialDetails::OnGenerateCustomMaterialWidgetsForMaterialArray, 0)
170 Вызывает MaterialListDelegates.OnMaterialListDirty.BindSP(this, &FGroomMaterialDetails::OnMaterialListDirty)
172 Вызывает MaterialListDelegates.OnCopyMaterialItem.BindSP(this, &FGroomMaterialDetails::OnCopyMaterialItem)
173 Вызывает MaterialListDelegates.OnCanCopyMaterialItem.BindSP(this, &FGroomMaterialDetails::OnCanCopyMaterialItem)
174 Вызывает MaterialListDelegates.OnPasteMaterialItem.BindSP(this, &FGroomMaterialDetails::OnPasteMaterialItem)
177 Объявляет — TArray<FAssetData> MaterialListOwner;
178 Вызывает MaterialListOwner.Add(GroomAsset)
179 Вызывает MaterialCategory.AddCustomBuilder(MakeShareable(new FMaterialList(MaterialCategory.GetParentLayout(), MaterialListDelegates, MaterialListOwner, false, true)))
```

<a id="sym-654672"></a>

## FGroomMaterialDetails::OnCopyMaterialItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 184 · function

```
void FGroomMaterialDetails::OnCopyMaterialItem(int32 CurrentSlot)
```

AST · строки 184–209

```
186 Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
188 Если (GroomAsset->GetHairGroupsMaterials().IsValidIndex(CurrentSlot))
190   Объявляет — const FHairGroupsMaterial& Material = GroomAsset->GetHairGroupsMaterials()[CurrentSlot];
192   Объявляет — FStaticMaterial TmpMaterial;
193   Записывает в TmpMaterial.MaterialInterface значение Material.Material
194   Записывает в TmpMaterial.MaterialSlotName значение Material.SlotName
195   Вызывает FJsonObjectConverter::UStructToJsonObject(FStaticMaterial::StaticStruct(), &TmpMaterial, RootJsonObject, 0, 0)
198 Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
199 Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
201 Объявляет — FString CopyStr;
202 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
203 Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
205 Если (!CopyStr.IsEmpty())
207   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-654673"></a>

## FGroomMaterialDetails::OnCanCopyMaterialItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 211 · function

```
bool FGroomMaterialDetails::OnCanCopyMaterialItem(int32 CurrentSlot) const
```

AST · строки 211–214

```
213 Возвращает GroomAsset->GetHairGroupsMaterials().IsValidIndex(CurrentSlot)
```

<a id="sym-654674"></a>

## FGroomMaterialDetails::OnPasteMaterialItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 216 · function

```
void FGroomMaterialDetails::OnPasteMaterialItem(int32 CurrentSlot)
```

AST · строки 216–245

```
218 Объявляет — FString PastedText;
219 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
221 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
222 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
223 Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
225 Если (RootJsonObject.IsValid())
227   Объявляет — FProperty* Property = UGroomAsset::StaticClass()->FindPropertyByName(UGroomAsset::GetHairGroupsMaterialsMemberName());
228   Вызывает check(Property != nullptr)
230   Вызывает GroomAsset->PreEditChange(Property)
232   Объявляет — FScopedTransaction Transaction(LOCTEXT("GroomAssetChangedPasteMaterialItem", "GroomAsset editor: Pasted material item"));
233   Вызывает GroomAsset->Modify()
235   Если (GroomAsset->GetHairGroupsMaterials().IsValidIndex(CurrentSlot))
237     Объявляет — FStaticMaterial TmpMaterial;
238     Вызывает FJsonObjectConverter::JsonObjectToUStruct(RootJsonObject.ToSharedRef(), FStaticMaterial::StaticStruct(), &TmpMaterial, 0, 0)
239     Записывает в GroomAsset->GetHairGroupsMaterials()[CurrentSlot].Material значение TmpMaterial.MaterialInterface
240     Записывает в GroomAsset->GetHairGroupsMaterials()[CurrentSlot].SlotName значение TmpMaterial.MaterialSlotName
243   Вызывает CallPostEditChange(Property)
```

<a id="sym-654675"></a>

## FGroomMaterialDetails::CallPostEditChange

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 247 · function

```
void FGroomMaterialDetails::CallPostEditChange(FProperty * PropertyChanged)
```

AST · строки 247–260

```
249 Если (PropertyChanged)
251   Объявляет — FPropertyChangedEvent PropertyUpdateStruct(PropertyChanged);
252   Вызывает GroomAsset->PostEditChangeProperty(PropertyUpdateStruct)
254 Иначе
256   Вызывает GroomAsset->Modify()
257   Вызывает GroomAsset->PostEditChange()
259 Вызывает GroomDetailLayout->ForceRefreshDetails()
```

<a id="sym-654676"></a>

## FGroomMaterialDetails::ApplyChanges

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 262 · function

```
void FGroomMaterialDetails::ApplyChanges()
```

Передаёт управление GroomDetailLayout->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает GroomDetailLayout->ForceRefreshDetails()
```

<a id="sym-654677"></a>

## FGroomMaterialDetails::GetMaterialSlotNameText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 267 · function

```
FText FGroomMaterialDetails::GetMaterialSlotNameText(int32 MaterialIndex) const
```

AST · строки 267–275

```
269 Если (IsMaterialValid(MaterialIndex))
271   Возвращает FText::FromName(GroomAsset->GetHairGroupsMaterials()[MaterialIndex].SlotName)
274 Возвращает LOCTEXT("HairMaterial_InvalidIndex", "Invalid Material Index")
```

<a id="sym-654678"></a>

## FGroomMaterialDetails::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 277 · function

```
void FGroomMaterialDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 277–308

```
279 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DetailLayout.GetSelectedObjects();
280 Вызывает check(SelectedObjects.Num()<=1)
282 Записывает в GroomAsset значение SelectedObjects.Num() > 0 ? Cast<UGroomAsset>(SelectedObjects[0].Get()) : nullptr
286 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInterpolationMemberName(), UGroomAsset::StaticClass()))
287 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsRenderingMemberName(), UGroomAsset::StaticClass()))
288 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsPhysicsMemberName(), UGroomAsset::StaticClass()))
289 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsCardsMemberName(), UGroomAsset::StaticClass()))
290 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMeshesMemberName(), UGroomAsset::StaticClass()))
291 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsMaterialsMemberName(), UGroomAsset::StaticClass()))
292 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsLODMemberName(), UGroomAsset::StaticClass()))
293 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairGroupsInfoMemberName(), UGroomAsset::StaticClass()))
294 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableGlobalInterpolationMemberName(), UGroomAsset::StaticClass()))
295 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetHairInterpolationTypeMemberName(), UGroomAsset::StaticClass()))
296 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetAutoLODBiasMemberName(), UGroomAsset::StaticClass()))
297 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDisableBelowMinLodStrippingMemberName(), UGroomAsset::StaticClass()))
298 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetMinLODMemberName(), UGroomAsset::StaticClass()))
299 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetLODModeMemberName(), UGroomAsset::StaticClass()))
300 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetEnableSimulationCacheMemberName(), UGroomAsset::StaticClass()))
301 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetRiggedSkeletalMeshMemberName(), UGroomAsset::StaticClass()))
302 Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(UGroomAsset::GetDataflowSettingsMemberName(), UGroomAsset::StaticClass()))
303 Вызывает DetailLayout.HideCategory(UGroomAsset::GetDataflowBuilderCategoryName())
306 Записывает в GroomDetailLayout значение &DetailLayout
307 Вызывает AddMaterials(DetailLayout)
```

<a id="sym-654679"></a>

## FGroomMaterialDetails::OnGetMaterialsForArray

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 310 · function

```
void FGroomMaterialDetails::OnGetMaterialsForArray(class IMaterialListBuilder & OutMaterials,int32 LODIndex)
```

AST · строки 310–319

```
312 Если (!GroomAsset)
313   Завершает вызов без значения
315 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < GroomAsset->GetHairGroupsMaterials().Num(); ++MaterialIndex)
317   Вызывает OutMaterials.AddMaterial(MaterialIndex, GroomAsset->GetHairGroupsMaterials()[MaterialIndex].Material, true)
```

<a id="sym-654680"></a>

## FGroomMaterialDetails::OnMaterialArrayChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 321 · function

```
void FGroomMaterialDetails::OnMaterialArrayChanged(UMaterialInterface * NewMaterial,UMaterialInterface * PrevMaterial,int32 SlotIndex,bool bReplaceAll,int32 LODIndex)
```

AST с фрагментами · строки 321–397

```
323 Если (!GroomAsset)
324   Завершает вызов без значения
327 Объявляет — bool bMadeTransaction = false;
329 Объявляет — FProperty* MaterialProperty = FindFProperty<FProperty>(UGroomAsset::StaticClass(), "HairGroupsMaterials");
330 Вызывает check(MaterialProperty)
331 Вызывает GroomAsset->PreEditChange(MaterialProperty)
332 Вызывает check(GroomAsset->GetHairGroupsMaterials().Num() > SlotIndex)
334 Если (NewMaterial != PrevMaterial)
336   Вызывает GEditor->BeginTransaction(LOCTEXT("GroomEditorMaterialChanged", "Groom editor: material changed"))
337   Записывает в bMadeTransaction значение true
338   Вызывает GroomAsset->Modify()
339   Записывает в GroomAsset->GetHairGroupsMaterials()[SlotIndex].Material значение NewMaterial
342   Если (NewMaterial != nullptr && GroomAsset->GetHairGroupsMaterials()[SlotIndex].SlotName == NAME_None)
344     Если (GroomAsset->GetHairGroupsMaterials()[SlotIndex].SlotName == NAME_None)
346       Записывает в GroomAsset->GetHairGroupsMaterials()[SlotIndex].SlotName значение NewMaterial->GetFName()
350     Если (GroomAsset->GetHairGroupsMaterials()[SlotIndex].SlotName == NAME_None)
352       Объявляет — UGroomAsset* LocalGroomAsset = GroomAsset;
353       Объявляет — auto IsMaterialNameUnique = [&LocalGroomAsset, SlotIndex](const FName TestName) { for (int32 MaterialIndex = 0; MaterialIndex < LocalGroomAsset->GetHairGroupsMaterials().Num(); ++MaterialIndex) { if (MaterialIndex == SlotIndex) { continue; } if (LocalGroomAsset->GetHairGroupsMaterials()[MaterialIndex].SlotName == TestName) { return false; } } return true; };
368       Объявляет — int32 MatchNameCounter = 0;
370       Объявляет — bool bUniqueName = false;
371       Объявляет — FString MaterialSlotName = NewMaterial->GetName();
372       Цикл с условием — while (!bUniqueName)
374         Записывает в bUniqueName значение true
375         Если (!IsMaterialNameUnique(FName(*MaterialSlotName)))
377           Записывает в bUniqueName значение false
378           Операция — MatchNameCounter++
379           Записывает в MaterialSlotName значение NewMaterial->GetName() + TEXT("_") + FString::FromInt(MatchNameCounter)
382       Записывает в GroomAsset->GetHairGroupsMaterials()[SlotIndex].SlotName значение FName(*MaterialSlotName)
387 Объявляет — FPropertyChangedEvent PropertyChangedEvent(MaterialProperty);
388 Вызывает GroomAsset->PostEditChangeProperty(PropertyChangedEvent)
390 Если (bMadeTransaction)
393   Вызывает GEditor->EndTransaction()
395   Вызывает GUnrealEd->RedrawLevelEditingViewports()
```

<a id="sym-654681"></a>

## FGroomMaterialDetails::OnMaterialArrayChanged::__anoneb8ff4280102

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 354 · function

```
FGroomMaterialDetails::OnMaterialArrayChanged::__anoneb8ff4280102(const FName TestName)
```

Лямбда AST · строки 354–367

```
353 Захват лямбды — [&LocalGroomAsset, SlotIndex]
355 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < LocalGroomAsset->GetHairGroupsMaterials().Num(); ++MaterialIndex)
357   Если (MaterialIndex == SlotIndex)
359     Переходит к следующей итерации — continue;
361   Если (LocalGroomAsset->GetHairGroupsMaterials()[MaterialIndex].SlotName == TestName)
363     Возвращает false
366 Возвращает true
```

<a id="sym-654682"></a>

## FGroomMaterialDetails::AddMaterialSlot

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 399 · function

```
FReply FGroomMaterialDetails::AddMaterialSlot()
```

AST · строки 399–436

```
401 Если (!GroomAsset)
403   Возвращает FReply::Handled()
406 Объявляет — FScopedTransaction Transaction(LOCTEXT("PersonaAddMaterialSlotTransaction", "Persona editor: Add material slot"));
407 Вызывает GroomAsset->Modify()
408 Объявляет — FHairGroupsMaterial NewMaterial;
409 Записывает в NewMaterial.SlotName значение FName(TEXT("Material"))
412 Объявляет — FName SlotName = NewMaterial.SlotName;
413 Объявляет — uint32 UniqueId = 0;
414 Объявляет — bool bHasUniqueName = true;
415 Тело цикла — do
417   Записывает в bHasUniqueName значение true
418   Перебор — for (const FHairGroupsMaterial& Group : GroomAsset->GetHairGroupsMaterials())
420     Если (Group.SlotName == SlotName)
422       Записывает в bHasUniqueName значение false
423       Объявляет — FString NewSlotName = NewMaterial.SlotName.ToString() + FString::FromInt(++UniqueId);
424       Записывает в SlotName значение FName(*NewSlotName)
425       Выходит из ближайшего цикла или switch — break;
415 Условие продолжения — (!bHasUniqueName)
431 Записывает в NewMaterial.SlotName значение SlotName
432 Вызывает GroomAsset->GetHairGroupsMaterials().Add(NewMaterial)
433 Вызывает GroomAsset->PostEditChange()
435 Возвращает FReply::Handled()
```

<a id="sym-654683"></a>

## FGroomMaterialDetails::GetMaterialArrayText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 438 · function

```
FText FGroomMaterialDetails::GetMaterialArrayText() const
```

AST · строки 438–448

```
440 Объявляет — FString MaterialArrayText = TEXT(" Material Slots");
441 Объявляет — int32 SlotNumber = 0;
442 Если (GroomAsset)
444   Записывает в SlotNumber значение GroomAsset->GetHairGroupsMaterials().Num()
446 Записывает в MaterialArrayText значение FString::FromInt(SlotNumber) + MaterialArrayText
447 Возвращает FText::FromString(MaterialArrayText)
```

<a id="sym-654684"></a>

## FGroomMaterialDetails::GetMaterialNameText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 450 · function

```
FText FGroomMaterialDetails::GetMaterialNameText(int32 MaterialIndex) const
```

AST · строки 450–457

```
452 Если (IsMaterialValid(MaterialIndex))
454   Возвращает FText::FromName(GroomAsset->GetHairGroupsMaterials()[MaterialIndex].SlotName)
456 Возвращает FText::FromName(NAME_None)
```

<a id="sym-654685"></a>

## FGroomMaterialDetails::OnMaterialNameCommitted

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 459 · function

```
void FGroomMaterialDetails::OnMaterialNameCommitted(const FText & InValue,ETextCommit::Type CommitType,int32 MaterialIndex)
```

AST · строки 459–499

```
461 Объявляет — FName NewSlotName = FName(*(InValue.ToString()));
462 Если (IsMaterialValid(MaterialIndex) && NewSlotName != GroomAsset->GetHairGroupsMaterials()[MaterialIndex].SlotName)
464   Объявляет — FScopedTransaction ScopeTransaction(LOCTEXT("PersonaMaterialSlotNameChanged", "Persona editor: Material slot name change"));
466   Объявляет — FProperty* ChangedProperty = FindFProperty<FProperty>(UGroomAsset::StaticClass(), "HairGroupsMaterials");
467   Вызывает check(ChangedProperty)
468   Вызывает GroomAsset->PreEditChange(ChangedProperty)
471   Объявляет — FName PreviousSlotName = GroomAsset->GetHairGroupsMaterials()[MaterialIndex].SlotName;
472   Перебор — for (FHairGroupsRendering& Group : GroomAsset->GetHairGroupsRendering())
474     Если (PreviousSlotName == Group.MaterialSlotName)
476       Записывает в Group.MaterialSlotName значение NewSlotName
479   Перебор — for (FHairGroupsCardsSourceDescription& Group : GroomAsset->GetHairGroupsCards())
481     Если (PreviousSlotName == Group.MaterialSlotName)
483       Записывает в Group.MaterialSlotName значение NewSlotName
486   Перебор — for (FHairGroupsMeshesSourceDescription& Group : GroomAsset->GetHairGroupsMeshes())
488     Если (PreviousSlotName == Group.MaterialSlotName)
490       Записывает в Group.MaterialSlotName значение NewSlotName
494   Записывает в GroomAsset->GetHairGroupsMaterials()[MaterialIndex].SlotName значение NewSlotName
496   Объявляет — FPropertyChangedEvent PropertyUpdateStruct(ChangedProperty);
497   Вызывает GroomAsset->PostEditChangeProperty(PropertyUpdateStruct)
```

<a id="sym-654686"></a>

## FGroomMaterialDetails::OnGenerateCustomNameWidgetsForMaterialArray

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 501 · function

```
TSharedRef<SWidget> FGroomMaterialDetails::OnGenerateCustomNameWidgetsForMaterialArray(UMaterialInterface * Material,int32 MaterialIndex)
```

Возвращает результат SNew с аргументами SVerticalBox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает SNew(SVerticalBox)
```

<a id="sym-654687"></a>

## FGroomMaterialDetails::OnGenerateCustomMaterialWidgetsForMaterialArray

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 506 · function

```
TSharedRef<SWidget> FGroomMaterialDetails::OnGenerateCustomMaterialWidgetsForMaterialArray(UMaterialInterface * Material,int32 MaterialIndex,int32 LODIndex)
```

AST · строки 506–516

```
508 Объявляет — bool bMaterialIsUsed = GroomAsset && GroomAsset->IsMaterialUsed(MaterialIndex);
510 Возвращает SNew(SMaterialSlotWidget, MaterialIndex, bMaterialIsUsed) .MaterialName(this, &FGroomMaterialDetails::GetMaterialNameText, MaterialIndex) .OnMaterialNameCommitted(this, &FGroomMaterialDetails::OnMaterialNameCommitted, MaterialIndex) .CanDeleteMaterialSlot(this, &FGroomMaterialDetails::CanDeleteMaterialSlot, MaterialIndex) .OnDeleteMaterialSlot(this, &FGroomMaterialDetails::OnDeleteMaterialSlot, MaterialIndex)
```

<a id="sym-654688"></a>

## FGroomMaterialDetails::IsMaterialValid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 518 · function

```
bool FGroomMaterialDetails::IsMaterialValid(int32 MaterialIndex) const
```

AST · строки 518–521

```
520 Возвращает GroomAsset && MaterialIndex >= 0 && MaterialIndex < GroomAsset->GetHairGroupsMaterials().Num()
```

<a id="sym-654689"></a>

## FGroomMaterialDetails::CanDeleteMaterialSlot

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 523 · function

```
bool FGroomMaterialDetails::CanDeleteMaterialSlot(int32 MaterialIndex) const
```

AST · строки 523–531

```
525 Если (!GroomAsset)
527   Возвращает false
530 Возвращает !GroomAsset->IsMaterialUsed(MaterialIndex)
```

<a id="sym-654690"></a>

## FGroomMaterialDetails::OnDeleteMaterialSlot

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 533 · function

```
void FGroomMaterialDetails::OnDeleteMaterialSlot(int32 MaterialIndex)
```

AST · строки 533–553

```
535 Если (!GroomAsset || !CanDeleteMaterialSlot(MaterialIndex))
537   Завершает вызов без значения
540 Если (!bDeleteWarningConsumed)
542   Объявляет — EAppReturnType::Type Answer = FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("FPersonaMeshDetails_DeleteMaterialSlot", "WARNING - Deleting a material slot can break the game play blueprint or the game play code. All indexes after the delete slot will change"));
543   Если (Answer == EAppReturnType::Cancel)
545     Завершает вызов без значения
547   Записывает в bDeleteWarningConsumed значение true
549 Вызывает GroomAsset->GetHairGroupsMaterials().RemoveAt(MaterialIndex)
551 Объявляет — FScopedTransaction Transaction(LOCTEXT("PersonaOnDeleteMaterialSlotTransaction", "Persona editor: Delete material slot"));
552 Вызывает GroomAsset->Modify()
```

<a id="sym-654691"></a>

## FGroomMaterialDetails::OnMaterialListDirty

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 555 · function

```
bool FGroomMaterialDetails::OnMaterialListDirty()
```

AST · строки 555–559

```
557 Объявляет — bool ForceMaterialListRefresh = false;
558 Возвращает ForceMaterialListRefresh
```

<a id="sym-654692"></a>

## FGroomMaterialDetails::OnGenerateCustomNameWidgetsForSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 561 · function

```
TSharedRef<SWidget> FGroomMaterialDetails::OnGenerateCustomNameWidgetsForSection(int32 LodIndex,int32 SectionIndex)
```

AST · строки 561–569

```
563 Объявляет — bool IsSectionChunked = false;
564 Объявляет — TSharedRef<SVerticalBox> SectionWidget = SNew(SVerticalBox);
565 Вызывает SectionWidget->AddSlot() .AutoHeight() .Padding(0, 2, 0, 0)
568 Возвращает SectionWidget
```

<a id="sym-654693"></a>

## FGroomMaterialDetails::OnGenerateCustomSectionWidgetsForSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 571 · function

```
TSharedRef<SWidget> FGroomMaterialDetails::OnGenerateCustomSectionWidgetsForSection(int32 LODIndex,int32 SectionIndex)
```

AST · строки 571–578

```
573 Объявляет — TSharedRef<SVerticalBox> SectionWidget = SNew(SVerticalBox);
574 Вызывает SectionWidget->AddSlot() .AutoHeight() .Padding(0, 2, 0, 0)
577 Возвращает SectionWidget
```

<a id="sym-654694"></a>

## FGroomMaterialDetails::ShowEnabledSectionDetail

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 580 · function

```
EVisibility FGroomMaterialDetails::ShowEnabledSectionDetail(int32 LodIndex,int32 SectionIndex) const
```

AST · строки 580–583

```
582 Возвращает EVisibility::All
```

<a id="sym-654695"></a>

## FGroomMaterialDetails::ShowDisabledSectionDetail

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 585 · function

```
EVisibility FGroomMaterialDetails::ShowDisabledSectionDetail(int32 LodIndex,int32 SectionIndex) const
```

AST · строки 585–588

```
587 Возвращает EVisibility::All
```

<a id="sym-654696"></a>

## FGroomMaterialDetails::OnMaterialSelectedChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 590 · function

```
void FGroomMaterialDetails::OnMaterialSelectedChanged(ECheckBoxState NewState,int32 MaterialIndex)
```

AST · строки 590–593

```
591 Пустое тело функции.
```

<a id="sym-654697"></a>

## FGroomMaterialDetails::IsIsolateMaterialEnabled

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 595 · function

```
ECheckBoxState FGroomMaterialDetails::IsIsolateMaterialEnabled(int32 MaterialIndex) const
```

AST · строки 595–599

```
597 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
598 Возвращает State
```

<a id="sym-654698"></a>

## FGroomMaterialDetails::OnMaterialIsolatedChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 601 · function

```
void FGroomMaterialDetails::OnMaterialIsolatedChanged(ECheckBoxState NewState,int32 MaterialIndex)
```

AST · строки 601–604

```
602 Пустое тело функции.
```

<a id="sym-654699"></a>

## FGroomMaterialDetails::IsSectionSelected

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 606 · function

```
ECheckBoxState FGroomMaterialDetails::IsSectionSelected(int32 SectionIndex) const
```

AST · строки 606–610

```
608 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
609 Возвращает State
```

<a id="sym-654700"></a>

## FGroomMaterialDetails::OnSectionSelectedChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 612 · function

```
void FGroomMaterialDetails::OnSectionSelectedChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 612–615

```
613 Пустое тело функции.
```

<a id="sym-654701"></a>

## FGroomMaterialDetails::IsIsolateSectionEnabled

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 617 · function

```
ECheckBoxState FGroomMaterialDetails::IsIsolateSectionEnabled(int32 SectionIndex) const
```

AST · строки 617–621

```
619 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
620 Возвращает State
```

<a id="sym-654702"></a>

## FGroomMaterialDetails::OnSectionIsolatedChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.cpp, строка 623 · function

```
void FGroomMaterialDetails::OnSectionIsolatedChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 623–626

```
624 Пустое тело функции.
```

<a id="sym-654703"></a>

## FGroomMaterialDetails::FGroomMaterialDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 25 · prototype

```
FGroomMaterialDetails::FGroomMaterialDetails(IGroomCustomAssetEditorToolkit * InToolkit)
```

[Разбор связанной реализации](symbols-0655.md#sym-654665)

<a id="sym-654704"></a>

## FGroomMaterialDetails::~FGroomMaterialDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 26 · prototype

```
FGroomMaterialDetails::~FGroomMaterialDetails()
```

[Разбор связанной реализации](symbols-0655.md#sym-654666)

<a id="sym-654705"></a>

## FGroomMaterialDetails::MakeInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 29 · prototype

```
TSharedRef<IDetailCustomization> FGroomMaterialDetails::MakeInstance(IGroomCustomAssetEditorToolkit * InToolkit)
```

[Разбор связанной реализации](symbols-0655.md#sym-654667)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-654706"></a>

## FGroomMaterialDetails::CustomizeDetails

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 32 · prototype

```
void FGroomMaterialDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0655.md#sym-654678)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-654707"></a>

## FGroomMaterialDetails::AddMaterialSlot

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 36 · prototype

```
FReply FGroomMaterialDetails::AddMaterialSlot()
```

[Разбор связанной реализации](symbols-0655.md#sym-654682)

<a id="sym-654708"></a>

## FGroomMaterialDetails::GetMaterialArrayText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 38 · prototype

```
FText FGroomMaterialDetails::GetMaterialArrayText() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654683)

<a id="sym-654709"></a>

## FGroomMaterialDetails::IsMaterialValid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 39 · prototype

```
bool FGroomMaterialDetails::IsMaterialValid(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654688)

<a id="sym-654710"></a>

## FGroomMaterialDetails::OnGetMaterialsForArray

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 46 · prototype

```
void FGroomMaterialDetails::OnGetMaterialsForArray(class IMaterialListBuilder & OutMaterials,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654679)

Комментарий исходника

```
Called by the material list widget when we need to get new materials for the list

@param OutMaterials	Handle to a material list builder that materials should be added to
```

<a id="sym-654711"></a>

## FGroomMaterialDetails::OnMaterialArrayChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 56 · prototype

```
void FGroomMaterialDetails::OnMaterialArrayChanged(UMaterialInterface * NewMaterial,UMaterialInterface * PrevMaterial,int32 SlotIndex,bool bReplaceAll,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654680)

Комментарий исходника

```
Called when a user drags a new material over a list item to replace it

@param NewMaterial	The material that should replace the existing material
@param PrevMaterial	The material that should be replaced
@param SlotIndex		The index of the slot on the component where materials should be replaces
@param bReplaceAll	If true all materials in the slot should be replaced not just ones using PrevMaterial
```

<a id="sym-654712"></a>

## FGroomMaterialDetails::OnGenerateCustomNameWidgetsForSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 64 · prototype

```
TSharedRef<SWidget> FGroomMaterialDetails::OnGenerateCustomNameWidgetsForSection(int32 LodIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654692)

Комментарий исходника

```
Called by the material list widget on generating each name widget

@param Material		The material that is being displayed
@param SlotIndex		The index of the material slot
```

<a id="sym-654713"></a>

## FGroomMaterialDetails::OnGenerateCustomSectionWidgetsForSection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 72 · prototype

```
TSharedRef<SWidget> FGroomMaterialDetails::OnGenerateCustomSectionWidgetsForSection(int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654693)

Комментарий исходника

```
Called by the material list widget on generating each thumbnail widget

@param Material		The material that is being displayed
@param SlotIndex		The index of the material slot
```

<a id="sym-654714"></a>

## FGroomMaterialDetails::ShowEnabledSectionDetail

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 74 · prototype

```
EVisibility FGroomMaterialDetails::ShowEnabledSectionDetail(int32 LodIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654694)

<a id="sym-654715"></a>

## FGroomMaterialDetails::ShowDisabledSectionDetail

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 75 · prototype

```
EVisibility FGroomMaterialDetails::ShowDisabledSectionDetail(int32 LodIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654695)

<a id="sym-654716"></a>

## FGroomMaterialDetails::GetMaterialNameText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 77 · prototype

```
FText FGroomMaterialDetails::GetMaterialNameText(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654684)

<a id="sym-654717"></a>

## FGroomMaterialDetails::OnMaterialNameCommitted

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 78 · prototype

```
void FGroomMaterialDetails::OnMaterialNameCommitted(const FText & InValue,ETextCommit::Type CommitType,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654685)

<a id="sym-654718"></a>

## FGroomMaterialDetails::OnGenerateCustomNameWidgetsForMaterialArray

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 86 · prototype

```
TSharedRef<SWidget> FGroomMaterialDetails::OnGenerateCustomNameWidgetsForMaterialArray(UMaterialInterface * Material,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654686)

Комментарий исходника

```
Called by the material list widget on generating name side content

@param Material		The material that is being displayed
@param MaterialIndex	The index of the material slot
```

<a id="sym-654719"></a>

## FGroomMaterialDetails::OnGenerateCustomMaterialWidgetsForMaterialArray

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 94 · prototype

```
TSharedRef<SWidget> FGroomMaterialDetails::OnGenerateCustomMaterialWidgetsForMaterialArray(UMaterialInterface * Material,int32 MaterialIndex,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654687)

Комментарий исходника

```
Called by the material list widget on generating each thumbnail widget

@param Material		The material that is being displayed
@param MaterialIndex	The index of the material slot
```

<a id="sym-654720"></a>

## FGroomMaterialDetails::OnMaterialListDirty

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 97 · prototype

```
bool FGroomMaterialDetails::OnMaterialListDirty()
```

[Разбор связанной реализации](symbols-0655.md#sym-654691)

Комментарий исходника

```
If the material list is dirty this function will return true
```

<a id="sym-654721"></a>

## FGroomMaterialDetails::CanDeleteMaterialSlot

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 99 · prototype

```
bool FGroomMaterialDetails::CanDeleteMaterialSlot(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654689)

<a id="sym-654722"></a>

## FGroomMaterialDetails::OnDeleteMaterialSlot

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 101 · prototype

```
void FGroomMaterialDetails::OnDeleteMaterialSlot(int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654690)

<a id="sym-654723"></a>

## FGroomMaterialDetails::OnMaterialSelectedChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 108 · prototype

```
void FGroomMaterialDetails::OnMaterialSelectedChanged(ECheckBoxState NewState,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654696)

Комментарий исходника

```
Handler for changing highlight status on a material

@param MaterialIndex	The material index that is being selected
```

<a id="sym-654724"></a>

## FGroomMaterialDetails::IsIsolateMaterialEnabled

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 115 · prototype

```
ECheckBoxState FGroomMaterialDetails::IsIsolateMaterialEnabled(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654697)

Комментарий исходника

```
Handler for check box display based on whether the material is isolated

@param MaterialIndex	The material index that is being isolate
```

<a id="sym-654725"></a>

## FGroomMaterialDetails::OnMaterialIsolatedChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 122 · prototype

```
void FGroomMaterialDetails::OnMaterialIsolatedChanged(ECheckBoxState NewState,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654698)

Комментарий исходника

```
Handler for changing isolated status on a material

@param MaterialIndex	The material index that is being isolate
```

<a id="sym-654726"></a>

## FGroomMaterialDetails::IsSectionSelected

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 130 · prototype

```
ECheckBoxState FGroomMaterialDetails::IsSectionSelected(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654699)

Комментарий исходника

```
Handler for check box display based on whether the material is highlighted

@param SectionIndex	The material section that is being tested
```

<a id="sym-654727"></a>

## FGroomMaterialDetails::OnSectionSelectedChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 137 · prototype

```
void FGroomMaterialDetails::OnSectionSelectedChanged(ECheckBoxState NewState,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654700)

Комментарий исходника

```
Handler for changing highlight status on a material

@param SectionIndex	The material section that is being tested
```

<a id="sym-654728"></a>

## FGroomMaterialDetails::IsIsolateSectionEnabled

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 144 · prototype

```
ECheckBoxState FGroomMaterialDetails::IsIsolateSectionEnabled(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654701)

Комментарий исходника

```
Handler for check box display based on whether the material is isolated

@param SectionIndex	The material section that is being tested
```

<a id="sym-654729"></a>

## FGroomMaterialDetails::OnSectionIsolatedChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 151 · prototype

```
void FGroomMaterialDetails::OnSectionIsolatedChanged(ECheckBoxState NewState,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654702)

Комментарий исходника

```
Handler for changing isolated status on a material

@param SectionIndex	The material section that is being tested
```

<a id="sym-654730"></a>

## FGroomMaterialDetails::AddMaterials

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 154 · prototype

```
void FGroomMaterialDetails::AddMaterials(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0655.md#sym-654671)

Комментарий исходника

```
Creates the UI for Current LOD panel
```

<a id="sym-654731"></a>

## FGroomMaterialDetails::GetMaterialSlotNameText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 156 · prototype

```
FText FGroomMaterialDetails::GetMaterialSlotNameText(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654677)

<a id="sym-654732"></a>

## FGroomMaterialDetails::OnCopyMaterialList

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 158 · prototype

```
void FGroomMaterialDetails::OnCopyMaterialList()
```

[Разбор связанной реализации](symbols-0655.md#sym-654668)

<a id="sym-654733"></a>

## FGroomMaterialDetails::OnCanCopyMaterialList

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 159 · prototype

```
bool FGroomMaterialDetails::OnCanCopyMaterialList() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654670)

<a id="sym-654734"></a>

## FGroomMaterialDetails::OnPasteMaterialList

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 160 · prototype

```
void FGroomMaterialDetails::OnPasteMaterialList()
```

[Разбор связанной реализации](symbols-0655.md#sym-654669)

<a id="sym-654735"></a>

## FGroomMaterialDetails::OnCopyMaterialItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 162 · prototype

```
void FGroomMaterialDetails::OnCopyMaterialItem(int32 CurrentSlot)
```

[Разбор связанной реализации](symbols-0655.md#sym-654672)

<a id="sym-654736"></a>

## FGroomMaterialDetails::OnCanCopyMaterialItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 163 · prototype

```
bool FGroomMaterialDetails::OnCanCopyMaterialItem(int32 CurrentSlot) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654673)

<a id="sym-654737"></a>

## FGroomMaterialDetails::OnPasteMaterialItem

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 164 · prototype

```
void FGroomMaterialDetails::OnPasteMaterialItem(int32 CurrentSlot)
```

[Разбор связанной реализации](symbols-0655.md#sym-654674)

<a id="sym-654738"></a>

## FGroomMaterialDetails::ApplyChanges

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 166 · prototype

```
void FGroomMaterialDetails::ApplyChanges()
```

[Разбор связанной реализации](symbols-0655.md#sym-654676)

<a id="sym-654739"></a>

## FGroomMaterialDetails::CallPostEditChange

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/GroomMaterialDetails.h, строка 169 · prototype

```
void FGroomMaterialDetails::CallPostEditChange(FProperty * PropertyChanged=nullptr)
```

[Разбор связанной реализации](symbols-0655.md#sym-654675)

<a id="sym-654740"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 43 · prototype

```
IMPLEMENT_MODULE(FGroomEditor,HairStrandsEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-654741"></a>

## LLM_DEFINE_TAG

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 47 · prototype

```
LLM_DEFINE_TAG(GroomEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-654742"></a>

## CreateFilename

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 55 · function

```
void CreateFilename(const FString & InAssetName,const FString & Suffix,FString & OutPackageName,FString & OutAssetName)
```

AST · строки 55–60

```
58 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
59 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(InAssetName, Suffix, OutPackageName, OutAssetName)
```

<a id="sym-654743"></a>

## RegisterAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 62 · function

```
void RegisterAsset(UObject * Out)
```

Передаёт управление FAssetRegistryModule::AssetCreated с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает FAssetRegistryModule::AssetCreated(Out)
```

<a id="sym-654744"></a>

## SaveAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 67 · function

```
void SaveAsset(UObject * Object)
```

AST · строки 67–78

```
69 Объявляет — UPackage* Package = Object->GetOutermost();
70 Вызывает Object->MarkPackageDirty()
71 Вызывает FAssetRegistryModule::AssetCreated(Object)
73 Объявляет — TArray<UPackage*> PackagesToSave;
74 Вызывает PackagesToSave.Add(Package)
75 Объявляет — bool bCheckDirty = true;
76 Объявляет — bool bPromptToSave = false;
77 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave)
```

<a id="sym-654745"></a>

## FGroomEditor::StartupModule

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 82 · function

```
void FGroomEditor::StartupModule()
```

AST с фрагментами · строки 82–165

```
84 Вызывает LLM_SCOPE_BYTAG(GroomEditor)
86 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FGroomEditor::RegisterMenus))
89 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FGroomEditor::OnPostEngineInit)
90 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FGroomEditor::OnPreExit)
92 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
95 Если (!StyleSet.IsValid())
97   Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
98   Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
99   Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
100   Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
101   Объявляет — FString HairStrandsContent = IPluginManager::Get().FindPlugin(TEXT("HairStrands"))->GetBaseDir() + "/Content";
103   Записывает в StyleSet значение MakeShared<FSlateStyleSet>("Groom")
104   Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
105   Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
107   Вызывает StyleSet->Set("ClassIcon.GroomComponent", new FSlateImageBrush(HairStrandsContent + "/Icons/S_Groom_16.png", Icon16x16))
108   Вызывает StyleSet->Set("ClassThumbnail.GroomComponent", new FSlateImageBrush(HairStrandsContent + "/Icons/S_Groom_64.png", Icon64x64))
110   Вызывает StyleSet->Set("ClassIcon.GroomActor", new FSlateImageBrush(HairStrandsContent + "/Icons/S_Groom_16.png", Icon16x16))
111   Вызывает StyleSet->Set("ClassThumbnail.GroomActor", new FSlateImageBrush(HairStrandsContent + "/Icons/S_Groom_64.png", Icon64x64))
113   Вызывает StyleSet->Set("ClassIcon.GroomAsset", new FSlateImageBrush(HairStrandsContent + "/Icons/S_Groom_16.png", Icon16x16))
114   Вызывает StyleSet->Set("ClassThumbnail.GroomAsset", new FSlateImageBrush(HairStrandsContent + "/Icons/S_Groom_64.png", Icon64x64))
116   Вызывает StyleSet->Set("ClassIcon.GroomBindingAsset", new FSlateImageBrush(HairStrandsContent + "/Icons/S_GroomBinding_16.png", Icon16x16))
117   Вызывает StyleSet->Set("ClassThumbnail.GroomBindingAsset", new FSlateImageBrush(HairStrandsContent + "/Icons/S_GroomBinding_64.png", Icon64x64))
119   Вызывает StyleSet->Set("GroomEditor.SimulationOptions", new FSlateImageBrush(HairStrandsContent + "/Icons/S_SimulationOptions_40x.png", Icon40x40))
120   Вызывает StyleSet->Set("GroomEditor.SimulationOptions.Small", new FSlateImageBrush(HairStrandsContent + "/Icons/S_SimulationOptions_40x.png", Icon20x20))
122   Вызывает StyleSet->Set("ClassIcon.GroomCache", new FSlateImageBrush(HairStrandsContent + "/Icons/S_GroomCache_64.png", Icon16x16))
123   Вызывает StyleSet->Set("ClassThumbnail.GroomCache", new FSlateImageBrush(HairStrandsContent + "/Icons/S_GroomCache_64.png", Icon64x64))
125   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
128   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
129   Вызывает PropertyModule.RegisterCustomClassLayout(UGroomComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FGroomComponentDetailsCustomization::MakeInstance))
130   Вызывает PropertyModule.RegisterCustomClassLayout(UGroomBindingAsset::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FGroomBindingDetailsCustomization::MakeInstance))
131   Вызывает PropertyModule.RegisterCustomClassLayout(UGroomCreateBindingOptions::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FGroomCreateBindingDetailsCustomization::MakeInstance))
132   Вызывает PropertyModule.RegisterCustomClassLayout(UGroomHairGroupsMapping::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FGroomHairGroomRemappingDetailsCustomization::MakeInstance))
133   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FGroomCacheImportSettings::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGroomCacheImportSettingsCustomization::MakeInstance))
136 Вызывает FGroomEditorCommands::Register()
140 Объявляет — FHairAssetHelper Helper;
141 Записывает в Helper.CreateFilename значение CreateFilename
142 Записывает в Helper.RegisterAsset значение RegisterAsset
143 Записывает в Helper.SaveAsset значение SaveAsset
144 Вызывает FHairStrandsCore::RegisterAssetHelper(Helper)
146 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
147 Записывает в TrackEditorBindingHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FGroomCacheTrackEditor::CreateTrackEditor))
149 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
150 Если (SettingsModule != nullptr)
152   Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "Groom", LOCTEXT("GroomPluginSettingsName", "Groom"), LOCTEXT("GroomPluginSettingsDescription", "Configure the Groom plug-in."), GetMutableDefault<UGroomPluginSettings>() );
159 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UGroomAsset::StaticClass(), UGroomAssetThumbnailRenderer::StaticClass())
160 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UGroomBindingAsset::StaticClass(), UGroomBindingAssetThumbnailRenderer::StaticClass())
162 Вызывает UE::Groom::RegisterGroomDataflowTemplatePath(TEXT("/HairStrands/Dataflow/Templates"))
164 Записывает в DataflowMenusHandle значение UE::DataflowAssetDefinitionHelpers::RegisterDataflowAssetMenus(UGroomAsset::StaticClass())
```

<a id="sym-654746"></a>

## FGroomEditor::ShutdownModule

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 167 · function

```
void FGroomEditor::ShutdownModule()
```

AST · строки 167–214

```
169 Вызывает UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus(DataflowMenusHandle)
171 Вызывает UToolMenus::UnRegisterStartupCallback(this)
172 Вызывает UToolMenus::UnregisterOwner(UE_MODULE_NAME)
174 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
175 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
177 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
178 Если (SettingsModule != nullptr)
180   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Groom")
183 Объявляет — ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer");
184 Если (SequencerModulePtr)
186   Вызывает SequencerModulePtr->UnRegisterTrackEditor(TrackEditorBindingHandle)
189 Если (UObjectInitialized())
191   Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
192   Если (PropertyModule)
194     Вызывает PropertyModule->UnregisterCustomClassLayout(UGroomComponent::StaticClass()->GetFName())
195     Вызывает PropertyModule->UnregisterCustomClassLayout(UGroomBindingAsset::StaticClass()->GetFName())
196     Вызывает PropertyModule->UnregisterCustomClassLayout(UGroomCreateBindingOptions::StaticClass()->GetFName())
197     Вызывает PropertyModule->UnregisterCustomClassLayout(UGroomHairGroupsMapping::StaticClass()->GetFName())
198     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FGroomCacheImportSettings::StaticStruct()->GetFName())
201   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UGroomAsset::StaticClass())
202   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UGroomBindingAsset::StaticClass())
205 Если (StyleSet.IsValid())
207   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
208   Вызывает ensure(StyleSet.IsUnique())
209   Вызывает StyleSet.Reset()
212 Вызывает UE::Groom::UnregisterGroomDataflowTemplate("SelectNoDataflowTemplate")
213 Вызывает UE::Groom::UnregisterGroomDataflowTemplatePath(TEXT("/HairStrands/Dataflow/Templates"))
```

<a id="sym-654747"></a>

## FGroomEditor::RegisterMenus

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 216 · function

```
void FGroomEditor::RegisterMenus()
```

AST · строки 216–219

```
217 Пустое тело функции.
```

<a id="sym-654748"></a>

## FGroomEditor::GetHairTranslators

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 221 · function

```
TArray<TSharedPtr<IGroomTranslator>> FGroomEditor::GetHairTranslators()
```

AST · строки 221–230

```
223 Объявляет — TArray<TSharedPtr<IGroomTranslator>> Translators;
224 Перебор — for (TFunction<TSharedPtr<IGroomTranslator>()>& SpawnTranslator : TranslatorSpawners)
226   Вызывает Translators.Add(SpawnTranslator())
229 Возвращает Translators
```

<a id="sym-654749"></a>

## FGroomEditor::OnPostEngineInit

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 232 · function

```
void FGroomEditor::OnPostEngineInit()
```

AST · строки 232–240

```
235 Если (GEditor)
237   Объявляет — UEditorEngine* EditorEngine = CastChecked<UEditorEngine>(GEngine);
238   Записывает в PreviewPlatformChangedHandle значение EditorEngine->OnPreviewShaderPlatformChanged().AddRaw(this, &FGroomEditor::OnPreviewPlatformChanged)
```

<a id="sym-654750"></a>

## FGroomEditor::OnPreExit

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 242 · function

```
void FGroomEditor::OnPreExit()
```

AST · строки 242–248

```
244 Если (GEditor)
246   Вызывает CastChecked<UEditorEngine>(GEngine)->OnPreviewShaderPlatformChanged().Remove(PreviewPlatformChangedHandle)
```

<a id="sym-654751"></a>

## FGroomEditor::OnPreviewPlatformChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsEditor.cpp, строка 250 · function

```
void FGroomEditor::OnPreviewPlatformChanged(EShaderPlatform NewShaderPlatform)
```

AST · строки 250–261

```
252 Ветка препроцессора — #if WITH_EDITOR
253   Цикл — for (TObjectIterator<UGroomComponent> It; It; ++It)
255     Если (UGroomComponent* Component = *It)
257       Вызывает Component->HandlePlatformPreviewChanged(NewShaderPlatform)
```

<a id="sym-654752"></a>

## UE::Groom::FGroomDataflowTemplateManager::GetInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 41 · function

```
FGroomDataflowTemplateManager & UE::Groom::FGroomDataflowTemplateManager::GetInstance()
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FGroomDataflowTemplateManager TemplateManager;
44 Возвращает TemplateManager
```

<a id="sym-654753"></a>

## UE::Groom::FGroomDataflowTemplateManager::BuildDataflowTemplateButtons

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 48 · function

```
TArray<SMessageDialog::FButton> UE::Groom::FGroomDataflowTemplateManager::BuildDataflowTemplateButtons(TFunction<void (FString)> OnButtonClicked) const
```

AST · строки 48–69

```
50 Объявляет — TArray<SMessageDialog::FButton> DataflowButtons;
51 Вызывает DataflowButtons.Reserve(TemplateData.Num())
53 Объявляет — TArray<FGroomDataflowTemplateData> OutAllTemplateData;
54 Вызывает GetFixedAndDynamicallyLoadedTemplateData(OutAllTemplateData)
56 Перебор — for(const FGroomDataflowTemplateData& DataflowTemplate : OutAllTemplateData)
58   Объявляет — const FString DataflowTitleID = DataflowTemplate.TemplateName + FString("Title");
59   Объявляет — const FString DataflowTooltipID = DataflowTemplate.TemplateName + FString("Tooltip");
60   Вызывает DataflowButtons.Add( SMessageDialog::FButton(FText::AsLocalizable_Advanced(TEXT(LOCTEXT_NAMESPACE), *DataflowTitleID, *DataflowTemplate.TemplateTitle)) .SetToolTipText(FText::AsLocalizable_Advanced(TEXT(LOCTEXT_NAMESPACE), *DataflowTooltipID, *DataflowTemplate.TemplateTooltip)) .SetPrimary(DataflowTemplate.bIsPrimaryTemplate) .SetOnClicked(FSimpleDelegate::CreateLambda(OnButtonClicked, DataflowTemplate.TemplatePath)) )
68 Возвращает DataflowButtons
```

<a id="sym-654754"></a>

## UE::Groom::FGroomDataflowTemplateManager::GetDataflowTemplatePath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 72 · function

```
FString UE::Groom::FGroomDataflowTemplateManager::GetDataflowTemplatePath(const int32 TemplateIndex) const
```

AST · строки 72–75

```
74 Возвращает TemplateData.IsValidIndex(TemplateIndex) ? TemplateData[TemplateIndex].TemplatePath : ""
```

<a id="sym-654755"></a>

## UE::Groom::FGroomDataflowTemplateManager::AddDataflowTemplateData

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 78 · function

```
void UE::Groom::FGroomDataflowTemplateManager::AddDataflowTemplateData(const FGroomDataflowTemplateData & DataflowTemplate)
```

Передаёт управление TemplateData.Add с аргументами DataflowTemplate. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает TemplateData.Add(DataflowTemplate)
```

<a id="sym-654756"></a>

## UE::Groom::FGroomDataflowTemplateManager::RemoveDataflowTemplateData

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 84 · function

```
void UE::Groom::FGroomDataflowTemplateManager::RemoveDataflowTemplateData(const FString & TemplateName)
```

AST · строки 84–93

```
86 Цикл — for(int32 TemplateIndex = TemplateData.Num()-1; TemplateIndex >= 0; --TemplateIndex)
88   Если (TemplateData[TemplateIndex].TemplateName == TemplateName)
90     Вызывает TemplateData.RemoveAt(TemplateIndex)
```

<a id="sym-654757"></a>

## UE::Groom::FGroomDataflowTemplateManager::AddDataflowTemplatePath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 95 · function

```
void UE::Groom::FGroomDataflowTemplateManager::AddDataflowTemplatePath(const FString & DataflowTemplatePath)
```

Передаёт управление DynamicallyLoadedTemplatePaths.Add с аргументами DataflowTemplatePath. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает DynamicallyLoadedTemplatePaths.Add(DataflowTemplatePath)
```

<a id="sym-654758"></a>

## UE::Groom::FGroomDataflowTemplateManager::RemoveDataflowTemplatePath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 100 · function

```
void UE::Groom::FGroomDataflowTemplateManager::RemoveDataflowTemplatePath(const FString & DataflowTemplatePath)
```

Передаёт управление DynamicallyLoadedTemplatePaths.Remove с аргументами DataflowTemplatePath. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает DynamicallyLoadedTemplatePaths.Remove(DataflowTemplatePath)
```

<a id="sym-654759"></a>

## UE::Groom::FGroomDataflowTemplateManager::GetFixedAndDynamicallyLoadedTemplateData

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 105 · function

```
void UE::Groom::FGroomDataflowTemplateManager::GetFixedAndDynamicallyLoadedTemplateData(TArray<FGroomDataflowTemplateData> & OutAllTemplateData) const
```

AST · строки 105–139

```
108 Записывает в OutAllTemplateData значение TemplateData
110 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
113 Объявляет — TArray<FAssetData> AssetDataArray;
114 Перебор — for (const FString& TemplatePath : DynamicallyLoadedTemplatePaths)
116   Вызывает AssetDataArray.Reset()
117   Вызывает AssetRegistryModule.Get().GetAssetsByPath(FName(TemplatePath), AssetDataArray, /*bRecursive*/true, /*bIncludeOnlyOnDiskAssets*/true)
119   Перебор — for (const FAssetData& AssetData : AssetDataArray)
121     Объявляет — const FString AssetNameStr = AssetData.AssetName.ToString() .Replace(TEXT("DF_Groom"), TEXT("")) .Replace(TEXT("Template"), TEXT("")) ;
128     Объявляет — UE::Groom::FGroomDataflowTemplateData LoadedTemplateData { .TemplateName = AssetNameStr, .TemplateTitle = AssetNameStr, .TemplateTooltip = FString::Format(TEXT("Use {0} Dataflow Template"), { AssetData.AssetName.ToString() }), .TemplatePath = AssetData.GetObjectPathString(), .bIsPrimaryTemplate = false, };
136     Вызывает OutAllTemplateData.Emplace(MoveTemp(LoadedTemplateData))
```

<a id="sym-654760"></a>

## UE::Groom::BuildGroomDataflowTemplateButtons

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 147 · function

```
TArray<SMessageDialog::FButton> UE::Groom::BuildGroomDataflowTemplateButtons(TFunction<void (FString)> OnButtonClicked)
```

AST · строки 147–150

```
149 Возвращает FGroomDataflowTemplateManager::GetInstance().BuildDataflowTemplateButtons(OnButtonClicked)
```

<a id="sym-654761"></a>

## UE::Groom::RegisterGroomDataflowTemplate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 152 · function

```
void UE::Groom::RegisterGroomDataflowTemplate(const FGroomDataflowTemplateData & DataflowTemplate)
```

AST · строки 152–163

```
154 Вызывает FGroomDataflowTemplateManager::GetInstance().AddDataflowTemplateData(DataflowTemplate)
155 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( UGroomAsset::StaticClass(), { .AssetPath = FSoftObjectPath(DataflowTemplate.TemplatePath), .DisplayName = FText::FromString(DataflowTemplate.TemplateTitle), .Tooltip = FText::FromString(DataflowTemplate.TemplateTooltip), .Icon = FSlateIcon("Groom", "ClassThumbnail.GroomAsset") })
```

<a id="sym-654762"></a>

## UE::Groom::UnregisterGroomDataflowTemplate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 165 · function

```
void UE::Groom::UnregisterGroomDataflowTemplate(const FString & TemplateName)
```

AST · строки 165–168

```
167 Вызывает FGroomDataflowTemplateManager::GetInstance().RemoveDataflowTemplateData(TemplateName)
```

<a id="sym-654763"></a>

## UE::Groom::RegisterGroomDataflowTemplatePath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 170 · function

```
void UE::Groom::RegisterGroomDataflowTemplatePath(const FString & DataflowTemplatePath)
```

AST · строки 170–175

```
172 Вызывает FGroomDataflowTemplateManager::GetInstance().AddDataflowTemplatePath(DataflowTemplatePath)
173 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateFolder(UGroomAsset::StaticClass(), { DataflowTemplatePath, FSlateIcon("Groom", "ClassThumbnail.GroomAsset") })
```

<a id="sym-654764"></a>

## UE::Groom::UnregisterGroomDataflowTemplatePath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 177 · function

```
void UE::Groom::UnregisterGroomDataflowTemplatePath(const FString & DataflowTemplatePath)
```

AST · строки 177–180

```
179 Вызывает FGroomDataflowTemplateManager::GetInstance().RemoveDataflowTemplatePath(DataflowTemplatePath)
```

<a id="sym-654765"></a>

## UE::Groom::BuildGroomDataflowAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 182 · function

```
bool UE::Groom::BuildGroomDataflowAsset(UGroomAsset * GroomAsset)
```

Возвращает результат UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker с аргументами GroomAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker(GroomAsset)
```

<a id="sym-654766"></a>

## UHairStrandsFactory::UHairStrandsFactory

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 188 · function

```
UHairStrandsFactory::UHairStrandsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 188–207

```
189 Инициализирует — : Super(ObjectInitializer)
191 Записывает в SupportedClass значение UGroomAsset::StaticClass()
192 Записывает в bCreateNew значение false
193 Записывает в bEditAfterNew значение false
194 Записывает в bEditorImport значение true
197 Обновляет ImportPriority операцией += с 1
200 Если (!HasAnyFlags(RF_ClassDefaultObject))
202   Записывает в ImportOptions значение NewObject<UGroomImportOptions>()
203   Записывает в GroomCacheImportOptions значение NewObject<UGroomCacheImportOptions>()
205   Вызывает InitTranslators()
```

<a id="sym-654767"></a>

## UHairStrandsFactory::InitTranslators

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 209 · function

```
void UHairStrandsFactory::InitTranslators()
```

AST · строки 209–218

```
211 Вызывает Formats.Reset()
213 Записывает в Translators значение FGroomEditor::Get().GetHairTranslators()
214 Перебор — for (TSharedPtr<IGroomTranslator> Translator : Translators)
216   Вызывает Formats.Add(Translator->GetSupportedFormat())
```

<a id="sym-654768"></a>

## UHairStrandsFactory::GetSupportedFileExtensions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 220 · function

```
void UHairStrandsFactory::GetSupportedFileExtensions(TArray<FString> & OutExtensions) const
```

AST · строки 220–230

```
222 Если (HasAnyFlags(RF_ClassDefaultObject) && Formats.Num() == 0)
225   Объявляет — UHairStrandsFactory* Factory = const_cast<UHairStrandsFactory*>(this);
226   Вызывает Factory->InitTranslators()
229 Вызывает Super::GetSupportedFileExtensions(OutExtensions)
```

<a id="sym-654769"></a>

## UHairStrandsFactory::FactoryCreateFile

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 232 · function

```
UObject * UHairStrandsFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 232–433

```
235 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHairStrandsFactory::FactoryCreateFile)
237 Записывает в bOutOperationCanceled значение false
239 Объявляет — const bool bIsUnattended = (IsAutomatedImport() || FApp::IsUnattended() || IsRunningCommandlet() || GIsRunningUnattendedScript);
243 Объявляет — const bool ShowImportDialog = !bIsUnattended && !bImportAll;
246 Объявляет — TSharedPtr<IGroomTranslator> SelectedTranslator = GetTranslator(Filename);
247 Если (!SelectedTranslator.IsValid())
249   Возвращает nullptr
253 Если (AssetImportTask)
255   Если (UGroomImportOptions* GroomOptions = Cast<UGroomImportOptions>(AssetImportTask->Options))
257     Записывает в ImportOptions значение GroomOptions
260   Если (UGroomCacheImportOptions* CacheOptions = Cast<UGroomCacheImportOptions>(AssetImportTask->Options))
262     Записывает в GroomCacheImportOptions значение CacheOptions
264   Иначе
266     Записывает в GroomCacheImportOptions->ImportSettings.bImportGroomCache значение false
270 Объявляет — bool bGuidesOnly = false;
271 Объявляет — FGroomAnimationInfo AnimInfo;
274 Объявляет — FHairDescriptionGroups OutDescription;
276 Объявляет — FScopedSlowTask Progress((float)1, LOCTEXT("ImportHairAssetForPreview", "Importing hair asset for preview..."), true);
277 Вызывает Progress.MakeDialog(true)
279 Объявляет — FHairDescription HairDescription;
280 Если (!SelectedTranslator->Translate(Filename, HairDescription, ImportOptions->ConversionSettings, &AnimInfo))
282   Возвращает nullptr
285 Вызывает FGroomBuilder::BuildHairDescriptionGroups(HairDescription, OutDescription)
289 Объявляет — const uint32 GroupCount = OutDescription.HairGroups.Num();
290 Если (GroupCount != uint32(ImportOptions->InterpolationSettings.Num()))
292   Вызывает ImportOptions->InterpolationSettings.Init(FHairGroupsInterpolation(), GroupCount)
297 Объявляет — UGroomHairGroupsPreview* GroupsPreview = NewObject<UGroomHairGroupsPreview>();
299 Перебор — for (const FHairDescriptionGroup& Group : OutDescription.HairGroups)
301   Объявляет — FGroomHairGroupPreview& OutGroup = GroupsPreview->Groups.AddDefaulted_GetRef();
302   Записывает в OutGroup.GroupName значение Group.Info.GroupName
303   Записывает в OutGroup.GroupID значение Group.Info.GroupID
304   Записывает в OutGroup.GroupIndex значение Group.Info.GroupIndex
305   Записывает в OutGroup.CurveCount значение Group.Info.NumCurves
306   Записывает в OutGroup.GuideCount значение Group.Info.NumGuides
307   Записывает в OutGroup.Attributes значение Group.GetHairAttributes()
308   Записывает в OutGroup.AttributeFlags значение Group.GetHairAttributeFlags()
309   Записывает в OutGroup.Flags значение Group.Info.Flags
310   Обновляет bGuidesOnly операцией |= с (OutGroup.CurveCount == 0 && OutGroup.GuideCount > 0)
312   Если (OutGroup.GroupIndex < OutDescription.HairGroups.Num())
314     Записывает в OutGroup.InterpolationSettings значение ImportOptions->InterpolationSettings[OutGroup.GroupIndex]
319 Вызывает FGroomCacheImporter::SetupImportSettings(GroomCacheImportOptions->ImportSettings, AnimInfo)
321 Если (bGuidesOnly)
324   Записывает в GroomCacheImportOptions->ImportSettings.bImportGroomAsset значение false
327   Записывает в GroomCacheImportOptions->ImportSettings.ImportType значение EGroomCacheImportType::Guides
331 Если (ShowImportDialog)
334   Объявляет — TSharedPtr<SGroomImportOptionsWindow> GroomOptionWindow = SGroomImportOptionsWindow::DisplayImportOptions(ImportOptions, GroomCacheImportOptions, GroupsPreview, nullptr/*GroupsMapping*/, Filename, true /*bShowImportAllButton*/);
336   Если (!GroomOptionWindow->ShouldImport())
338     Записывает в bOutOperationCanceled значение true
339     Возвращает nullptr
342   Если (GroomOptionWindow->ShouldImportAll())
344     Записывает в bImportAll значение true
348   Перебор — for (const FGroomHairGroupPreview& GroupPreview : GroupsPreview->Groups)
350     Если (GroupPreview.GroupIndex < OutDescription.HairGroups.Num())
352       Записывает в ImportOptions->InterpolationSettings[GroupPreview.GroupIndex] значение GroupPreview.InterpolationSettings
355   Вызывает ImportOptions->SaveConfig()
359 Вызывает FGroomCacheImporter::ApplyImportSettings(GroomCacheImportOptions->ImportSettings, AnimInfo)
361 Объявляет — FScopedSlowTask Progress((float) 1, LOCTEXT("ImportHairAsset", "Importing hair asset..."), true);
362 Вызывает Progress.MakeDialog(true)
364 Объявляет — FHairDescription HairDescription;
365 Если (!SelectedTranslator->Translate(Filename, HairDescription, ImportOptions->ConversionSettings))
367   Возвращает nullptr
370 Объявляет — UObject* CurrentAsset = nullptr;
371 Объявляет — UGroomAsset* GroomAssetForCache = nullptr;
372 Объявляет — FHairImportContext HairImportContext(ImportOptions, InParent, InClass, InName, Flags);
373 Если (GroomCacheImportOptions->ImportSettings.bImportGroomAsset && !bGuidesOnly)
377   Объявляет — UGroomAsset* ExistingAsset = FindObject<UGroomAsset>(InParent, *InName.ToString());
378   Если (ExistingAsset)
380     Вызывает ExistingAsset->SetNumGroup(0)
383   Объявляет — UGroomAsset* ImportedAsset = FHairStrandsImporter::ImportHair(HairImportContext, HairDescription, ExistingAsset);
384   Если (ImportedAsset)
387     Если (!ImportedAsset->AssetImportData || !ImportedAsset->AssetImportData->IsA<UGroomAssetImportData>())
389       Записывает в ImportedAsset->AssetImportData значение NewObject<UGroomAssetImportData>(ImportedAsset)
391     Вызывает ImportedAsset->AssetImportData->Update(Filename)
393     Объявляет — UGroomAssetImportData* GroomAssetImportData = Cast<UGroomAssetImportData>(ImportedAsset->AssetImportData);
394     Записывает в GroomAssetImportData->ImportOptions значение DuplicateObject<UGroomImportOptions>(ImportOptions, GroomAssetImportData)
396     Записывает в GroomAssetForCache значение ImportedAsset
397     Записывает в CurrentAsset значение ImportedAsset
400 Иначе
402   Записывает в GroomAssetForCache значение Cast<UGroomAsset>(GroomCacheImportOptions->ImportSettings.GroomAsset.TryLoad())
405 Если (GroomCacheImportOptions->ImportSettings.bImportGroomCache && GroomAssetForCache)
407   Если (GroomCacheImportOptions->ImportSettings.bOverrideConversionSettings)
409     Записывает в HairImportContext.ImportOptions->ConversionSettings значение GroomCacheImportOptions->ImportSettings.ConversionSettings
411   Объявляет — TArray<UGroomCache*> GroomCaches = FGroomCacheImporter::ImportGroomCache(Filename, SelectedTranslator, AnimInfo, HairImportContext, GroomAssetForCache, GroomCacheImportOptions->ImportSettings.ImportType);
414   Перебор — for (UGroomCache* GroomCache : GroomCaches)
416     Если (!GroomCache->AssetImportData || !GroomCache->AssetImportData->IsA<UGroomCacheImportData>())
418       Объявляет — UGroomCacheImportData* ImportData = NewObject<UGroomCacheImportData>(GroomCache);
419       Записывает в ImportData->Settings значение GroomCacheImportOptions->ImportSettings
420       Записывает в GroomCache->AssetImportData значение ImportData
422     Вызывает GroomCache->AssetImportData->Update(Filename)
426   Если (!CurrentAsset && GroomCaches.Num() > 0)
428     Записывает в CurrentAsset значение GroomCaches[0]
432 Возвращает CurrentAsset
```

<a id="sym-654770"></a>

## UHairStrandsFactory::FactoryCanImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 435 · function

```
bool UHairStrandsFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 435–445

```
437 Перебор — for (TSharedPtr<IGroomTranslator> Translator : Translators)
439   Если (Translator->CanTranslate(Filename))
441     Возвращает true
444 Возвращает false
```

<a id="sym-654771"></a>

## UHairStrandsFactory::GetTranslator

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 447 · function

```
TSharedPtr<IGroomTranslator> UHairStrandsFactory::GetTranslator(const FString & Filename)
```

AST · строки 447–458

```
449 Объявляет — FString Extension = FPaths::GetExtension(Filename);
450 Перебор — for (TSharedPtr<IGroomTranslator> Translator : Translators)
452   Если (Translator->IsFileExtensionSupported(Extension))
454     Возвращает Translator
457 Возвращает {}
```

<a id="sym-654772"></a>

## UHairStrandsFactory::CleanUp

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsFactory.cpp, строка 461 · function

```
void UHairStrandsFactory::CleanUp()
```

AST · строки 461–465

```
463 Записывает в bImportAll значение false
464 Вызывает Super::CleanUp()
```

<a id="sym-654773"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsImporter.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHairImporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-654774"></a>

## GetHairGroupSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsImporter.cpp, строка 29 · function

```
TArray<FHairGroupSettings> GetHairGroupSettings(const UGroomAsset * In)
```

AST · строки 29–44

```
31 Объявляет — TArray<FHairGroupSettings> Out;
32 Цикл — for (uint32 GroupIndex = 0, GroupCount = In->GetNumHairGroups(); GroupIndex < GroupCount; ++GroupIndex)
34   Объявляет — FHairGroupSettings& OutGroup = Out.AddDefaulted_GetRef();
35   Записывает в OutGroup.Info значение In->GetHairGroupsInfo()[GroupIndex]
36   Записывает в OutGroup.Rendering значение In->GetHairGroupsRendering()[GroupIndex]
37   Записывает в OutGroup.Physics значение In->GetHairGroupsPhysics()[GroupIndex]
38   Записывает в OutGroup.Interpolation значение In->GetHairGroupsInterpolation()[GroupIndex]
39   Записывает в OutGroup.LOD значение In->GetHairGroupsLOD()[GroupIndex]
40   Записывает в OutGroup.EffectiveLODBias значение In->GetEffectiveLODBias()[GroupIndex]
41   Вызывает check(GroupIndex == OutGroup.Info.GroupIndex)
43 Возвращает Out
```

<a id="sym-654775"></a>

## SetHairGroupSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsImporter.cpp, строка 47 · function

```
void SetHairGroupSettings(UGroomAsset * OutAsset,const TArray<FHairGroupSettings> & InSettings,const TArray<int32> & OldToNewGroupIndexMapping)
```

AST · строки 47–71

```
49 Цикл — for (uint32 GroupIndex = 0, GroupCount = OutAsset->GetNumHairGroups(); GroupIndex < GroupCount; ++GroupIndex)
51   Объявляет — const FHairGroupSettings& Settings = InSettings[GroupIndex];
52   Записывает в OutAsset->GetHairGroupsInfo()[GroupIndex] значение Settings.Info
53   Записывает в OutAsset->GetHairGroupsRendering()[GroupIndex] значение Settings.Rendering
54   Записывает в OutAsset->GetHairGroupsPhysics()[GroupIndex] значение Settings.Physics
55   Записывает в OutAsset->GetHairGroupsInterpolation()[GroupIndex] значение Settings.Interpolation
56   Записывает в OutAsset->GetHairGroupsLOD()[GroupIndex] значение Settings.LOD
57   Записывает в OutAsset->GetEffectiveLODBias()[GroupIndex] значение Settings.EffectiveLODBias
61 Перебор — for (FHairGroupsCardsSourceDescription& Desc : OutAsset->GetHairGroupsCards())
63   Записывает в Desc.GroupIndex значение OldToNewGroupIndexMapping[Desc.GroupIndex]
67 Перебор — for (FHairGroupsMeshesSourceDescription& Desc : OutAsset->GetHairGroupsMeshes())
69   Записывает в Desc.GroupIndex значение OldToNewGroupIndexMapping[Desc.GroupIndex]
```

<a id="sym-654776"></a>

## RemapHairGroupSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsImporter.cpp, строка 74 · function

```
void RemapHairGroupSettings(const TArray<int32> & NewToOldGroupIndexMapping,const TArray<FHairGroupSettings> InOldSettings,const FHairDescriptionGroups & InNewHairDescriptionGroups,const TArray<FHairGroupsInterpolation> InNewImportedInterpolationSettings,TArray<FHairGroupSettings> & OutNewSettings)
```

AST · строки 74–107

```
81 Объявляет — const FHairGroupsLOD DefaultLOD = FHairGroupsLOD::GetDefault();
83 Вызывает OutNewSettings.SetNum(InNewHairDescriptionGroups.HairGroups.Num())
84 Перебор — for (const FHairDescriptionGroup& NewGroupDesc : InNewHairDescriptionGroups.HairGroups)
86   Объявляет — FHairGroupSettings& NewGroup = OutNewSettings[NewGroupDesc.Info.GroupIndex];
88   Объявляет — const int32 OldGroupIndex = NewToOldGroupIndexMapping[NewGroupDesc.Info.GroupIndex];
89   Если (InOldSettings.IsValidIndex(OldGroupIndex))
91     Записывает в NewGroup значение InOldSettings[OldGroupIndex]
93   Иначе
95     Записывает в NewGroup.LOD значение DefaultLOD
100   Записывает в NewGroup.Info.GroupIndex значение NewGroupDesc.Info.GroupIndex
101   Записывает в NewGroup.Info.GroupID значение NewGroupDesc.Info.GroupID
102   Записывает в NewGroup.Info.GroupName значение NewGroupDesc.Info.GroupName
105   Записывает в NewGroup.Interpolation значение InNewImportedInterpolationSettings[NewGroupDesc.Info.GroupIndex]
```

<a id="sym-654777"></a>

## RemapHairGroupInteprolationSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsImporter.cpp, строка 109 · function

```
void RemapHairGroupInteprolationSettings(const UGroomAsset * InOldGroomAsset,const FHairDescriptionGroups & InNewHairDescriptionGroups,const UGroomHairGroupsMapping * InGroupsMapping,TArray<FHairGroupsInterpolation> & OutNewInterpolationSettings)
```

AST · строки 109–141

```
117 Объявляет — const uint32 NewGroupCount = InNewHairDescriptionGroups.HairGroups.Num();
118 Вызывает OutNewInterpolationSettings.Init(FHairGroupsInterpolation(), NewGroupCount)
120 Объявляет — const bool bUseGroupRemapping = GHairStrandsReimportGroupRemapping > 0;
121 Если (InGroupsMapping && bUseGroupRemapping)
123   Объявляет — const TArray<FHairGroupSettings> OldSettings = GetHairGroupSettings(InOldGroomAsset);
124   Перебор — for (const FHairDescriptionGroup& NewGroupDesc : InNewHairDescriptionGroups.HairGroups)
126     Объявляет — const int32 OldGroupIndex = InGroupsMapping->NewToOldGroupIndexMapping[NewGroupDesc.Info.GroupIndex];
127     Если (OldSettings.IsValidIndex(OldGroupIndex))
129       Записывает в OutNewInterpolationSettings[NewGroupDesc.Info.GroupIndex] значение OldSettings[OldGroupIndex].Interpolation
133 Иначе
136   Цикл — for (uint32 GroupIndex = 0; GroupIndex < NewGroupCount; ++GroupIndex)
138     Записывает в OutNewInterpolationSettings[GroupIndex] значение InOldGroomAsset->GetHairGroupsInterpolation()[GroupIndex]
```

<a id="sym-654778"></a>

## FHairImportContext::FHairImportContext

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsImporter.cpp, строка 145 · function

```
FHairImportContext::FHairImportContext(UGroomImportOptions * InImportOptions,UObject * InParent,UClass * InClass,FName InName,EObjectFlags InFlags)
```

AST · строки 145–152

```
146 Инициализирует — : ImportOptions(InImportOptions) , Parent(InParent) , Class(InClass) , Name(InName) , Flags(InFlags)
151 Пустое тело функции.
```

<a id="sym-654779"></a>

## FHairStrandsImporter::ImportHair

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/HairStrandsImporter.cpp, строка 154 · function

```
UGroomAsset * FHairStrandsImporter::ImportHair(const FHairImportContext & ImportContext,FHairDescription & NewHairDescription,UGroomAsset * OldExistingHair,const UGroomHairGroupsMapping * InGroupsMapping)
```

AST · строки 154–237

```
156 Объявляет — const uint32 GroupCount = ImportContext.ImportOptions->InterpolationSettings.Num();
157 Объявляет — UGroomAsset* OutHairAsset = nullptr;
158 Если (OldExistingHair)
160   Записывает в OutHairAsset значение OldExistingHair
162 Иначе
164   Записывает в OutHairAsset значение NewObject<UGroomAsset>(ImportContext.Parent, ImportContext.Class, ImportContext.Name, ImportContext.Flags)
165   Если (!OutHairAsset)
167     Вызывает UE_LOGF(LogHairImporter, Warning, "Failed to import hair: Could not allocate memory to create asset.")
168     Возвращает nullptr
172 Объявляет — const bool bUseGroupRemapping = GHairStrandsReimportGroupRemapping > 0;
173 Если (OldExistingHair && OldExistingHair->CanRebuildFromDescription() && bUseGroupRemapping)
175   Объявляет — FHairDescriptionGroups NewHairDescriptionGroups;
176   Вызывает FGroomBuilder::BuildHairDescriptionGroups(NewHairDescription, NewHairDescriptionGroups)
179   Объявляет — TArray<int32> OldToNewGroupIndexMapping;
180   Объявляет — TArray<int32> NewToOldGroupIndexMapping;
181   Если (InGroupsMapping)
183     Записывает в OldToNewGroupIndexMapping значение InGroupsMapping->OldToNewGroupIndexMapping
184     Записывает в NewToOldGroupIndexMapping значение InGroupsMapping->NewToOldGroupIndexMapping
186   Иначе
188     Вызывает UGroomHairGroupsMapping::RemapHairDescriptionGroups(OldExistingHair->GetHairDescriptionGroups(), NewHairDescriptionGroups, OldToNewGroupIndexMapping)
189     Вызывает UGroomHairGroupsMapping::RemapHairDescriptionGroups(NewHairDescriptionGroups, OldExistingHair->GetHairDescriptionGroups(), NewToOldGroupIndexMapping)
193   Объявляет — TArray<FHairGroupSettings> NewSettings;
194   Вызывает RemapHairGroupSettings( NewToOldGroupIndexMapping, GetHairGroupSettings(OldExistingHair), NewHairDescriptionGroups, ImportContext.ImportOptions->InterpolationSettings, // New interpolation settings, already remapped NewSettings)
202   Вызывает OutHairAsset->ClearNumGroup(GroupCount)
203   Вызывает SetHairGroupSettings(OutHairAsset, NewSettings, OldToNewGroupIndexMapping)
205 Иначе
207   Вызывает OutHairAsset->SetNumGroup(GroupCount)
210   Цикл — for (uint32 GroupIndex = 0; GroupIndex < GroupCount; ++GroupIndex)
213     Объявляет — const FHairGroupsInterpolation& InterpolationSettings = ImportContext.ImportOptions->InterpolationSettings[GroupIndex];
214     Записывает в OutHairAsset->GetHairGroupsInterpolation()[GroupIndex] значение InterpolationSettings
219 Вызывает check(OutHairAsset->AreGroupsValid())
220 Вызывает check(uint32(OutHairAsset->GetNumHairGroups()) == GroupCount)
222 Вызывает OutHairAsset->CommitHairDescription(MoveTemp(NewHairDescription), EHairDescriptionType::Source)
224 Объявляет — const bool bSucceeded = OutHairAsset->CacheDerivedDatas();
225 Если (!bSucceeded)
228   Если (OutHairAsset != OldExistingHair)
230     Вызывает OutHairAsset->ClearFlags(RF_Standalone)
231     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
233   Возвращает nullptr
236 Возвращает OutHairAsset
```

<a id="sym-654780"></a>

## UReimportGroomCacheFactory::UReimportGroomCacheFactory

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportGroomCacheFactory.cpp, строка 10 · function

```
UReimportGroomCacheFactory::UReimportGroomCacheFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bEditorImport значение false
16 Обновляет ImportPriority операцией -= с 2
```

<a id="sym-654781"></a>

## UReimportGroomCacheFactory::FactoryCanImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportGroomCacheFactory.cpp, строка 19 · function

```
bool UReimportGroomCacheFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–24

```
23 Возвращает false
```

<a id="sym-654782"></a>

## UReimportGroomCacheFactory::GetPriority

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportGroomCacheFactory.cpp, строка 26 · function

```
int32 UReimportGroomCacheFactory::GetPriority() const
```

AST · строки 26–29

```
28 Возвращает ImportPriority
```

<a id="sym-654783"></a>

## UReimportGroomCacheFactory::CanReimport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportGroomCacheFactory.cpp, строка 31 · function

```
bool UReimportGroomCacheFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 31–55

```
34 Если (HasAnyFlags(RF_ClassDefaultObject) && Formats.Num() == 0)
36   Вызывает InitTranslators()
39 Объявляет — UAssetImportData* ImportData = nullptr;
40 Если (UGroomCache* GroomCache = Cast<UGroomCache>(Obj))
42   Записывает в ImportData значение GroomCache->AssetImportData
45 Если (ImportData)
47   Если (GetTranslator(ImportData->GetFirstFilename()).IsValid())
49     Вызывает ImportData->ExtractFilenames(OutFilenames)
50     Возвращает true
54 Возвращает false
```

<a id="sym-654784"></a>

## UReimportGroomCacheFactory::SetReimportPaths

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportGroomCacheFactory.cpp, строка 57 · function

```
void UReimportGroomCacheFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 57–64

```
59 Объявляет — UGroomCache* Asset = Cast<UGroomCache>(Obj);
60 Если (Asset && Asset->AssetImportData && ensure(NewReimportPaths.Num() == 1))
62   Вызывает Asset->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-654785"></a>

## UReimportGroomCacheFactory::Reimport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportGroomCacheFactory.cpp, строка 66 · function

```
EReimportResult::Type UReimportGroomCacheFactory::Reimport(UObject * Obj)
```

AST · строки 66–71

```
69 Объявляет — UReimportHairStrandsFactory* ReimportFactory = UReimportHairStrandsFactory::StaticClass()->GetDefaultObject<UReimportHairStrandsFactory>();
70 Возвращает ReimportFactory->Reimport(Obj)
```

<a id="sym-654786"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogReimportHairStrandsFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-654787"></a>

## UReimportHairStrandsFactory::UReimportHairStrandsFactory

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 30 · function

```
UReimportHairStrandsFactory::UReimportHairStrandsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–39

```
31 Инициализирует — : Super(ObjectInitializer)
34 Записывает в SupportedClass значение UGroomCache::StaticClass()
35 Записывает в bEditorImport значение true
38 Обновляет ImportPriority операцией -= с 1
```

<a id="sym-654788"></a>

## UReimportHairStrandsFactory::FactoryCanImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 41 · function

```
bool UReimportHairStrandsFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-654789"></a>

## UReimportHairStrandsFactory::GetPriority

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 46 · function

```
int32 UReimportHairStrandsFactory::GetPriority() const
```

AST · строки 46–49

```
48 Возвращает ImportPriority
```

<a id="sym-654790"></a>

## UReimportHairStrandsFactory::CanReimport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 51 · function

```
bool UReimportHairStrandsFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 51–75

```
54 Если (HasAnyFlags(RF_ClassDefaultObject) && Formats.Num() == 0)
56   Вызывает InitTranslators()
59 Объявляет — UAssetImportData* ImportData = nullptr;
60 Если (UGroomAsset* HairAsset = Cast<UGroomAsset>(Obj))
62   Записывает в ImportData значение HairAsset->AssetImportData
65 Если (ImportData)
67   Если (GetTranslator(ImportData->GetFirstFilename()).IsValid())
69     Вызывает ImportData->ExtractFilenames(OutFilenames)
70     Возвращает true
74 Возвращает false
```

<a id="sym-654791"></a>

## UReimportHairStrandsFactory::SetReimportPaths

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 77 · function

```
void UReimportHairStrandsFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 77–84

```
79 Объявляет — UGroomAsset* Asset = Cast<UGroomAsset>(Obj);
80 Если (Asset && Asset->AssetImportData && ensure(NewReimportPaths.Num() == 1))
82   Вызывает Asset->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-654792"></a>

## ReimportGroomAssetHelpers::FindGroomCacheImportSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 89 · function

```
void ReimportGroomAssetHelpers::FindGroomCacheImportSettings(UGroomAsset * HairAsset,FGroomCacheImportSettings & Settings)
```

AST · строки 89–132

```
92 Объявляет — FString GroomAssetPath = HairAsset->GetPathName();
93 Объявляет — FString Path = FPackageName::GetLongPackagePath(GroomAssetPath);
94 Объявляет — FString ObjectName = FPackageName::GetShortName(GroomAssetPath);
96 Объявляет — FString PackageName;
97 Объявляет — FString AssetName;
98 Вызывает ObjectName.Split(TEXT("."), &PackageName, &AssetName)
101 Объявляет — FString StrandsCache = AssetName + TEXT("_strands_cache");
102 Объявляет — FString GroomCacheName = FString::Printf(TEXT("%s.%s"), *StrandsCache, *StrandsCache);
103 Объявляет — FString GroomCachePath = FString::Printf(TEXT("%s/%s"), *Path, *GroomCacheName);
104 Объявляет — UGroomCache* GroomCache = nullptr;
105 Объявляет — UPackage* Package = LoadPackage(nullptr, *GroomCachePath, LOAD_None);
106 Если (Package)
108   Записывает в GroomCache значение FindObject<UGroomCache>(Package, *StrandsCache)
112 Если (!GroomCache)
114   Объявляет — FString GuidesCache = AssetName + TEXT("_guides_cache");
115   Записывает в GroomCacheName значение FString::Printf(TEXT("%s.%s"), *GuidesCache, *GuidesCache)
116   Записывает в GroomCachePath значение FString::Printf(TEXT("%s/%s"), *Path, *GroomCacheName)
117   Записывает в Package значение LoadPackage(nullptr, *GroomCachePath, LOAD_None)
118   Если (Package)
120     Записывает в GroomCache значение FindObject<UGroomCache>(Package, *GuidesCache)
124 Если (GroomCache)
126   Объявляет — UGroomCacheImportData* GroomCacheImportData = Cast<UGroomCacheImportData>(GroomCache->AssetImportData);
127   Если (GroomCacheImportData)
129     Записывает в Settings значение GroomCacheImportData->Settings
```

<a id="sym-654793"></a>

## ReimportGroomAssetHelpers::ReimportGroom

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 134 · function

```
UGroomAsset * ReimportGroomAssetHelpers::ReimportGroom(const FString & SourceFilename,FMD5Hash & FileHash,TSharedPtr<IGroomTranslator> Translator,FHairImportContext & HairImportContext,FHairDescription & HairDescription,UGroomAsset * HairAsset,const FGroomCacheImportSettings & Settings,const UGroomHairGroupsMapping * InGroupsMapping)
```

AST · строки 134–173

```
136 Если (Settings.bImportGroomAsset)
138   Объявляет — UGroomAsset* ReimportedHair = FHairStrandsImporter::ImportHair(HairImportContext, HairDescription, HairAsset, InGroupsMapping);
139   Если (ReimportedHair)
142     Объявляет — UGroomAssetImportData* GroomAssetImportData = Cast<UGroomAssetImportData>(HairAsset->AssetImportData);
143     Если (GroomAssetImportData)
145       Вызывает HairImportContext.ImportOptions->Rename(nullptr, GroomAssetImportData)
146       Записывает в GroomAssetImportData->ImportOptions значение HairImportContext.ImportOptions
149       Вызывает GroomAssetImportData->Update(SourceFilename)
150       Записывает в FileHash значение GroomAssetImportData->GetSourceData().SourceFiles[0].FileHash
153     Если (HairAsset->GetOuter())
155       Вызывает HairAsset->GetOuter()->MarkPackageDirty()
157     Иначе
159       Вызывает HairAsset->MarkPackageDirty()
162   Иначе
164     Вызывает UE_LOGF(LogReimportHairStrandsFactory, Error, "Failed to reimport groom asset.")
167   Возвращает ReimportedHair
169 Иначе
171   Возвращает Cast<UGroomAsset>(Settings.GroomAsset.TryLoad())
```

<a id="sym-654794"></a>

## ReimportGroomCacheHelpers::FindAssociatedGroom

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 179 · function

```
UGroomAsset * ReimportGroomCacheHelpers::FindAssociatedGroom(UGroomCache * SourceGroomCache,const FGroomCacheImportSettings & Settings)
```

AST · строки 179–220

```
181 Объявляет — UGroomAsset* HairAsset = nullptr;
184 Если (Settings.bImportGroomAsset)
188   Объявляет — FString GroomCachePath = SourceGroomCache->GetPathName();
190   Объявляет — FString Path = FPackageName::GetLongPackagePath(GroomCachePath);
191   Объявляет — FString ObjectName = FPackageName::GetShortName(GroomCachePath);
193   Объявляет — FString PackageName;
194   Объявляет — FString AssetName;
195   Если (ObjectName.Split(TEXT("."), &PackageName, &AssetName))
197     Если (SourceGroomCache->GetType() == EGroomCacheType::Strands)
199       Вызывает AssetName.RemoveFromEnd("_strands_cache")
201     Иначе
201       Если (SourceGroomCache->GetType() == EGroomCacheType::Guides)
203         Вызывает AssetName.RemoveFromEnd("_guides_cache")
207   Объявляет — FString HairAssetPath = FString::Printf(TEXT("%s/%s.%s"), *Path, *AssetName, *AssetName);
208   Объявляет — UPackage* Package = LoadPackage(nullptr, *HairAssetPath, LOAD_None);
209   Если (Package)
211     Объявляет — FString HairAssetName = FString::Printf(TEXT("%s.%s"), *AssetName, *AssetName);
212     Записывает в HairAsset значение FindObject<UGroomAsset>(Package, *AssetName)
215 Иначе
215   Если (Settings.GroomAsset.IsValid())
217     Записывает в HairAsset значение Cast<UGroomAsset>(Settings.GroomAsset.TryLoad())
219 Возвращает HairAsset
```

<a id="sym-654795"></a>

## ReimportGroomCacheHelpers::ReimportGroomCaches

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 222 · function

```
void ReimportGroomCacheHelpers::ReimportGroomCaches(const FString & SourceFilename,FMD5Hash & FileHash,TSharedPtr<IGroomTranslator> Translator,FHairImportContext & HairImportContext,FGroomAnimationInfo & AnimInfo,UGroomAsset * GroomAsset,const FGroomCacheImportSettings & Settings,UGroomCache * SourceGroomCache)
```

AST · строки 222–259

```
224 Если (Settings.bImportGroomCache && GroomAsset)
228   Если (SourceGroomCache)
230     Записывает в HairImportContext.Parent значение SourceGroomCache
232   Если (Settings.bOverrideConversionSettings)
234     Записывает в HairImportContext.ImportOptions->ConversionSettings значение Settings.ConversionSettings
236   Объявляет — TArray<UGroomCache*> GroomCaches = FGroomCacheImporter::ImportGroomCache(SourceFilename, Translator, AnimInfo, HairImportContext, GroomAsset, Settings.ImportType);
239   Перебор — for (UGroomCache* GroomCache : GroomCaches)
241     Если (!GroomCache->AssetImportData || !GroomCache->AssetImportData->IsA<UGroomCacheImportData>())
243       Записывает в GroomCache->AssetImportData значение NewObject<UGroomCacheImportData>(GroomCache)
245     Объявляет — UGroomCacheImportData* ImportData = Cast<UGroomCacheImportData>(GroomCache->AssetImportData);
246     Записывает в ImportData->Settings значение Settings
248     Если (FileHash.IsValid())
250       Вызывает GroomCache->AssetImportData->Update(SourceFilename, &FileHash)
252     Иначе
254       Вызывает GroomCache->AssetImportData->Update(SourceFilename)
255       Записывает в FileHash значение GroomCache->AssetImportData->GetSourceData().SourceFiles[0].FileHash
```

<a id="sym-654796"></a>

## RemapHairGroupInteprolationSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 262 · prototype

```
void RemapHairGroupInteprolationSettings(const UGroomAsset * InOldGroomAsset,const FHairDescriptionGroups & InNewHairDescriptionGroups,const UGroomHairGroupsMapping * InGroupsMapping,TArray<FHairGroupsInterpolation> & OutNewInterpolationSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-654797"></a>

## UReimportHairStrandsFactory::Reimport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/ReimportHairStrandsFactory.cpp, строка 268 · function

```
EReimportResult::Type UReimportHairStrandsFactory::Reimport(UObject * Obj)
```

AST · строки 268–454

```
272 Объявляет — UGroomAsset* HairAsset = Cast<UGroomAsset>(Obj);
273 Объявляет — UGroomCache* SourceGroomCache = nullptr;
274 Объявляет — UGroomCacheImportOptions* GroomCacheReimportOptions = NewObject<UGroomCacheImportOptions>();
275 Если (!HairAsset)
278   Записывает в SourceGroomCache значение Cast<UGroomCache>(Obj)
279   Если (!SourceGroomCache)
281     Вызывает UE_LOGF(LogReimportHairStrandsFactory, Error, " Not the correct asset type to reimport.")
282     Возвращает EReimportResult::Failed
285   Объявляет — UGroomCacheImportData* GroomCacheImportData = Cast<UGroomCacheImportData>(SourceGroomCache->AssetImportData);
286   Если (!GroomCacheImportData)
288     Вызывает UE_LOGF(LogReimportHairStrandsFactory, Error, "Asset import data missing.")
289     Возвращает EReimportResult::Failed
292   Записывает в CurrentFilename значение SourceGroomCache->AssetImportData->GetFirstFilename()
295   Записывает в GroomCacheReimportOptions->ImportSettings значение GroomCacheImportData->Settings
297   Записывает в HairAsset значение ReimportGroomCacheHelpers::FindAssociatedGroom(SourceGroomCache, GroomCacheImportData->Settings)
298   Если (!HairAsset)
301     Вызывает UE_LOGF(LogReimportHairStrandsFactory, Error, "Associated groom asset missing.")
302     Возвращает EReimportResult::Failed
305 Иначе
305   Если (!HairAsset->AssetImportData)
307     Вызывает UE_LOGF(LogReimportHairStrandsFactory, Error, "Asset import data missing.")
308     Возвращает EReimportResult::Failed
310   Иначе
312     Записывает в CurrentFilename значение HairAsset->AssetImportData->GetFirstFilename()
316     Вызывает ReimportGroomAssetHelpers::FindGroomCacheImportSettings(HairAsset, GroomCacheReimportOptions->ImportSettings)
319 Объявляет — UGroomAssetImportData* GroomAssetImportData = Cast<UGroomAssetImportData>(HairAsset->AssetImportData);
320 Объявляет — UGroomImportOptions* GroomReimportOptions = nullptr;
321 Если (GroomAssetImportData)
324   Записывает в GroomReimportOptions значение DuplicateObject<UGroomImportOptions>(GroomAssetImportData->ImportOptions, nullptr)
326 Иначе
329   Записывает в GroomAssetImportData значение NewObject<UGroomAssetImportData>(HairAsset)
330   Записывает в HairAsset->AssetImportData значение GroomAssetImportData
333 Если (!GroomReimportOptions)
336   Записывает в GroomReimportOptions значение NewObject<UGroomImportOptions>()
339 Объявляет — TSharedPtr<IGroomTranslator> SelectedTranslator = GetTranslator(CurrentFilename);
340 Если (!SelectedTranslator.IsValid())
342   Вызывает UE_LOGF(LogReimportHairStrandsFactory, Error, "File format not supported.")
343   Возвращает EReimportResult::Failed
346 Объявляет — FGroomAnimationInfo AnimInfo;
348 Объявляет — UGroomHairGroupsMapping* GroupsMapping = NewObject<UGroomHairGroupsMapping>();
351 Объявляет — FHairDescriptionGroups OutDescription;
353 Объявляет — FScopedSlowTask Progress((float)1, LOCTEXT("ReimportHairAsset", "Reimporting hair asset for preview..."), true);
354 Вызывает Progress.MakeDialog(true)
356 Объявляет — FHairDescription HairDescription;
357 Если (!SelectedTranslator->Translate(CurrentFilename, HairDescription, GroomReimportOptions->ConversionSettings, &AnimInfo))
359   Вызывает UE_LOGF(LogReimportHairStrandsFactory, Error, "Error translating file %ls.", *CurrentFilename)
360   Возвращает EReimportResult::Failed
363 Вызывает FGroomBuilder::BuildHairDescriptionGroups(HairDescription, OutDescription)
366 Вызывает GroupsMapping->Map(HairAsset->GetHairDescriptionGroups(), OutDescription)
369 Вызывает RemapHairGroupInteprolationSettings(HairAsset, OutDescription, GroupsMapping, GroomReimportOptions->InterpolationSettings)
372 Вызывает FGroomCacheImporter::SetupImportSettings(GroomCacheReimportOptions->ImportSettings, AnimInfo)
377 Объявляет — UGroomHairGroupsPreview* GroupsPreview = NewObject<UGroomHairGroupsPreview>();
379 Перебор — for (const FHairDescriptionGroup& Group : OutDescription.HairGroups)
381   Объявляет — FGroomHairGroupPreview& OutGroup = GroupsPreview->Groups.AddDefaulted_GetRef();
382   Записывает в OutGroup.GroupName значение Group.Info.GroupName
383   Записывает в OutGroup.GroupID значение Group.Info.GroupID
384   Записывает в OutGroup.GroupIndex значение Group.Info.GroupIndex
385   Записывает в OutGroup.CurveCount значение Group.Info.NumCurves
386   Записывает в OutGroup.GuideCount значение Group.Info.NumGuides
387   Записывает в OutGroup.Attributes значение Group.GetHairAttributes()
388   Записывает в OutGroup.AttributeFlags значение Group.GetHairAttributeFlags()
389   Записывает в OutGroup.Flags значение Group.Info.Flags
390   Если (OutGroup.GroupIndex < OutDescription.HairGroups.Num())
392     Записывает в OutGroup.InterpolationSettings значение GroomReimportOptions->InterpolationSettings[OutGroup.GroupIndex]
398 Объявляет — const bool IsUnattended = IsAutomatedImport() || FApp::IsUnattended() || IsRunningCommandlet() || GIsRunningUnattendedScript;
399 Объявляет — const bool ShowImportDialogAtReimport = (GetDefault<UEditorPerProjectUserSettings>()->bShowImportDialogAtReimport || bForceShowDialog) && !IsUnattended;
400 Если (ShowImportDialogAtReimport)
403   Объявляет — TSharedPtr<SGroomImportOptionsWindow> GroomOptionWindow = SGroomImportOptionsWindow::DisplayImportOptions(GroomReimportOptions, GroomCacheReimportOptions, GroupsPreview, GroupsMapping, CurrentFilename, false /*bShowImportAllButton*/);
405   Если (!GroomOptionWindow->ShouldImport())
407     Возвращает EReimportResult::Cancelled
411   Перебор — for (const FGroomHairGroupPreview& GroupPreview : GroupsPreview->Groups)
413     Если (GroupPreview.GroupIndex < OutDescription.HairGroups.Num())
415       Записывает в GroomReimportOptions->InterpolationSettings[GroupPreview.GroupIndex] значение GroupPreview.InterpolationSettings
419 Иначе
421   Объявляет — FGroomImportStatus ImportStatus = GetGroomImportStatus(GroupsPreview, nullptr /*GroomCacheImportOptions*/, GroupsMapping);
424   Если (EnumHasAnyFlags(ImportStatus.Status, EHairDescriptionStatus::Error))
426     Вызывает UE_LOGF(LogReimportHairStrandsFactory, Error, "Error during groom reimport (file %ls) : %ls", *CurrentFilename, *GetGroomImportStatusText(ImportStatus, false /*bAddPrefix*/).ToString())
427     Возвращает EReimportResult::Failed
429   Иначе
429     Если (EnumHasAnyFlags(ImportStatus.Status, EHairDescriptionStatus::Warning))
431       Вызывает UE_LOGF(LogReimportHairStrandsFactory, Warning, "Warning during groom reimport (file %ls) : %ls", *CurrentFilename, *GetGroomImportStatusText(ImportStatus, false /*bAddPrefix*/).ToString())
436 Вызывает FGroomCacheImporter::ApplyImportSettings(GroomCacheReimportOptions->ImportSettings, AnimInfo)
438 Объявляет — FHairDescription HairDescription;
439 Если (!SelectedTranslator->Translate(CurrentFilename, HairDescription, GroomReimportOptions->ConversionSettings))
441   Вызывает UE_LOGF(LogReimportHairStrandsFactory, Error, "Error translating file %ls.", *CurrentFilename)
442   Возвращает EReimportResult::Failed
446 Объявляет — FMD5Hash ReimportedFileHash;
447 Объявляет — FHairImportContext HairImportContext(GroomReimportOptions, HairAsset, nullptr, FName(), EObjectFlags::RF_Public | EObjectFlags::RF_Standalone | EObjectFlags::RF_Transactional);
448 Объявляет — UGroomAsset* AssociatedGroomAsset = ReimportGroomAssetHelpers::ReimportGroom(CurrentFilename, ReimportedFileHash, SelectedTranslator, HairImportContext, HairDescription, HairAsset, GroomCacheReimportOptions->ImportSettings, GroupsMapping);
451 Вызывает ReimportGroomCacheHelpers::ReimportGroomCaches(CurrentFilename, ReimportedFileHash, SelectedTranslator, HairImportContext, AnimInfo, AssociatedGroomAsset, GroomCacheReimportOptions->ImportSettings, SourceGroomCache)
453 Возвращает EReimportResult::Succeeded
```

<a id="sym-654798"></a>

## FGroomEditorViewportClient::FGroomEditorViewportClient

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 42 · prototype

```
FGroomEditorViewportClient::FGroomEditorViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SGroomEditorViewport> & InGroomEditorViewport)
```

[Разбор связанной реализации](symbols-0655.md#sym-654808)

<a id="sym-654799"></a>

## FGroomEditorViewportClient::GetBackgroundColor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 46 · prototype

```
FLinearColor FGroomEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654812)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-654800"></a>

## FGroomEditorViewportClient::Tick

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 47 · prototype

```
void FGroomEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0655.md#sym-654810)

<a id="sym-654801"></a>

## FGroomEditorViewportClient::Draw

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 48 · prototype

```
void FGroomEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0655.md#sym-654811)

<a id="sym-654802"></a>

## FGroomEditorViewportClient::ShouldOrbitCamera

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 49 · function

```
bool FGroomEditorViewportClient::ShouldOrbitCamera() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–51

```
50 Возвращает true
```

<a id="sym-654803"></a>

## FGroomEditorViewportClient::CalcSceneView

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 52 · prototype

```
FSceneView * FGroomEditorViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0655.md#sym-654813)

<a id="sym-654804"></a>

## FGroomEditorViewportClient::CanSetWidgetMode

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 53 · function

```
bool FGroomEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-654805"></a>

## FGroomEditorViewportClient::CanCycleWidgetMode

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 54 · function

```
bool FGroomEditorViewportClient::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-654806"></a>

## FGroomEditorViewportClient::SetShowGrid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 56 · prototype

```
void FGroomEditorViewportClient::SetShowGrid(bool bShowGrid)
```

[Разбор связанной реализации](symbols-0655.md#sym-654814)

<a id="sym-654807"></a>

## FGroomEditorViewportClient::SetIsSimulateInEditorViewport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 58 · prototype

```
void FGroomEditorViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

[Разбор связанной реализации](symbols-0655.md#sym-654815)

<a id="sym-654808"></a>

## FGroomEditorViewportClient::FGroomEditorViewportClient

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 63 · function

```
FGroomEditorViewportClient::FGroomEditorViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SGroomEditorViewport> & InGroomEditorViewport)
```

AST · строки 63–97

```
64 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InGroomEditorViewport))
66 Записывает в GroomEditorViewportPtr значение InGroomEditorViewport
69 Записывает в DrawHelper.bDrawPivot значение false
70 Записывает в DrawHelper.bDrawWorldBox значение false
71 Записывает в DrawHelper.bDrawKillZ значение false
72 Записывает в DrawHelper.bDrawGrid значение false
73 Записывает в DrawHelper.GridColorAxis значение FColor(80,80,80)
74 Записывает в DrawHelper.GridColorMajor значение FColor(72,72,72)
75 Записывает в DrawHelper.GridColorMinor значение FColor(64,64,64)
76 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
77 Вызывает ShowWidget(false)
79 Вызывает SetViewMode(VMI_Lit)
81 Вызывает EngineShowFlags.DisableAdvancedFeatures()
82 Вызывает EngineShowFlags.SetSnap(0)
83 Вызывает EngineShowFlags.SetTemporalAA(true)
84 Вызывает EngineShowFlags.SetShaderPrint(true)
86 Вызывает OverrideNearClipPlane(1.0f)
89 Вызывает SetIsSimulateInEditorViewport(true)
91 Объявляет — UEditorPerProjectUserSettings* PerProjectSettings = GetMutableDefault<UEditorPerProjectUserSettings>();
92 Объявляет — UAssetViewerSettings* DefaultSettings = UAssetViewerSettings::Get();
93 Записывает в PerProjectSettings->AssetViewerProfileIndex значение DefaultSettings->Profiles.IsValidIndex(PerProjectSettings->AssetViewerProfileIndex) ? PerProjectSettings->AssetViewerProfileIndex : 0
95 Объявляет — FAdvancedPreviewScene* PreviewSceneCasted = static_cast<FAdvancedPreviewScene*>(PreviewScene);
96 Вызывает PreviewSceneCasted->SetProfileIndex(PerProjectSettings->AssetViewerProfileIndex)
```

<a id="sym-654809"></a>

## FGroomEditorViewportClient::~FGroomEditorViewportClient

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 99 · function

```
FGroomEditorViewportClient::~FGroomEditorViewportClient()
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-654810"></a>

## FGroomEditorViewportClient::Tick

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 103 · function

```
void FGroomEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 103–109

```
105 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
108 Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-654811"></a>

## FGroomEditorViewportClient::Draw

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 111 · function

```
void FGroomEditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 111–115

```
113 Объявляет — TSharedPtr<SGroomEditorViewport> GroomEditorViewport = GroomEditorViewportPtr.Pin();
114 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
```

<a id="sym-654812"></a>

## FGroomEditorViewportClient::GetBackgroundColor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 117 · function

```
FLinearColor FGroomEditorViewportClient::GetBackgroundColor() const
```

AST · строки 117–121

```
119 Объявляет — FLinearColor BackgroundColor = FLinearColor::Black;
120 Возвращает BackgroundColor
```

<a id="sym-654813"></a>

## FGroomEditorViewportClient::CalcSceneView

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 123 · function

```
FSceneView * FGroomEditorViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex)
```

AST · строки 123–130

```
125 Объявляет — FSceneView* SceneView = FEditorViewportClient::CalcSceneView(ViewFamily);
126 Объявляет — FFinalPostProcessSettings::FCubemapEntry& CubemapEntry = *new(SceneView->FinalPostProcessSettings.ContributingCubemaps) FFinalPostProcessSettings::FCubemapEntry;
127 Записывает в CubemapEntry.AmbientCubemap значение GUnrealEd->GetThumbnailManager()->AmbientCubemap
128 Записывает в CubemapEntry.AmbientCubemapTintMulScaleValue значение FLinearColor::White
129 Возвращает SceneView
```

<a id="sym-654814"></a>

## FGroomEditorViewportClient::SetShowGrid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 132 · function

```
void FGroomEditorViewportClient::SetShowGrid(bool bShowGrid)
```

Выполняет присваивание DrawHelper.bDrawGrid из bShowGrid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в DrawHelper.bDrawGrid значение bShowGrid
```

<a id="sym-654815"></a>

## FGroomEditorViewportClient::SetIsSimulateInEditorViewport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 137 · function

```
void FGroomEditorViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

Выполняет присваивание bIsSimulateInEditorViewport из bInIsSimulateInEditorViewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в bIsSimulateInEditorViewport значение bInIsSimulateInEditorViewport
```

<a id="sym-654816"></a>

## SGroomEditorViewport::Construct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 144 · function

```
void SGroomEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 144–159

```
146 Записывает в bShowGrid значение true
147 Записывает в GroomComponent значение nullptr
148 Записывает в StaticGroomTarget значение nullptr
149 Записывает в SkeletalGroomTarget значение nullptr
151 Записывает в AdvancedPreviewScene значение MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues()))
152 Вызывает AdvancedPreviewScene->SetFloorVisibility(false)
154 Вызывает FGroomViewportLODCommands::Register()
156 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() )
158 Вызывает UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(AdvancedPreviewScene, Client)
```

<a id="sym-654817"></a>

## SGroomEditorViewport::AddReferencedObjects

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 161 · function

```
void SGroomEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 161–172

```
163 Если (GroomComponent != nullptr)
165   Вызывает Collector.AddReferencedObject(GroomComponent)
168 Если (StaticGroomTarget != nullptr)
170   Вызывает Collector.AddReferencedObject(StaticGroomTarget)
```

<a id="sym-654818"></a>

## SGroomEditorViewport::Tick

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 174 · function

```
void SGroomEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SEditorViewport::Tick с аргументами  AllottedGeometry, InCurrentTime, InDeltaTime . Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает SEditorViewport::Tick( AllottedGeometry, InCurrentTime, InDeltaTime )
```

<a id="sym-654819"></a>

## SGroomEditorViewport::IsVisible

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 179 · function

```
bool SGroomEditorViewport::IsVisible() const
```

AST · строки 179–182

```
181 Возвращает ViewportWidget.IsValid() && (!ParentTab.IsValid() || ParentTab.Pin()->IsForeground()) && SEditorViewport::IsVisible()
```

<a id="sym-654820"></a>

## SGroomEditorViewport::BindCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 184 · function

```
void SGroomEditorViewport::BindCommands()
```

AST · строки 184–207

```
186 Вызывает SEditorViewport::BindCommands()
188 Объявляет — const FGroomViewportLODCommands& ViewportLODMenuCommands = FGroomViewportLODCommands::Get();
191 Вызывает CommandList->MapAction( ViewportLODMenuCommands.LODAuto, FExecuteAction::CreateSP(this, &SGroomEditorViewport::SetLODLevel, -1), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SGroomEditorViewport::IsLODSelected, -1))
198 Вызывает CommandList->MapAction( ViewportLODMenuCommands.LOD0, FExecuteAction::CreateSP(this, &SGroomEditorViewport::SetLODLevel, 0), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SGroomEditorViewport::IsLODSelected, 0))
205 Объявляет — const FGroomVisualizationMenuCommands& GroomCommands = FGroomVisualizationMenuCommands::Get();
206 Вызывает GroomCommands.BindCommands(*CommandList, SystemViewportClient)
```

<a id="sym-654821"></a>

## SGroomEditorViewport::RefreshViewport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 209 · function

```
void SGroomEditorViewport::RefreshViewport()
```

Передаёт управление SceneViewport->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–213

```
212 Вызывает SceneViewport->Invalidate()
```

<a id="sym-654822"></a>

## SGroomEditorViewport::SetLODLevel

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 215 · function

```
void SGroomEditorViewport::SetLODLevel(int32 LODIndex)
```

AST · строки 215–222

```
217 Если (GroomComponent)
219   Вызывает GroomComponent->SetForcedLOD(LODIndex)
220   Вызывает RefreshViewport()
```

<a id="sym-654823"></a>

## SGroomEditorViewport::IsLODSelected

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 224 · function

```
bool SGroomEditorViewport::IsLODSelected(int32 InLODSelection) const
```

AST · строки 224–231

```
226 Если (GroomComponent)
228   Возвращает GroomComponent->GetForcedLOD() == InLODSelection
230 Возвращает false
```

<a id="sym-654824"></a>

## SGroomEditorViewport::GetCurrentLOD

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 233 · function

```
int32 SGroomEditorViewport::GetCurrentLOD() const
```

AST · строки 233–240

```
235 Если (GroomComponent)
237   Возвращает GroomComponent->GetForcedLOD()
239 Возвращает -1
```

<a id="sym-654825"></a>

## SGroomEditorViewport::GetLODCount

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 242 · function

```
int32 SGroomEditorViewport::GetLODCount() const
```

AST · строки 242–249

```
244 Если (GroomComponent)
246   Возвращает GroomComponent->GetNumLODs()
248 Возвращает -1
```

<a id="sym-654826"></a>

## SGroomEditorViewport::FillLODCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 251 · function

```
void SGroomEditorViewport::FillLODCommands(TArray<TSharedPtr<FUICommandInfo>> & Commands)
```

AST · строки 251–255

```
253 Вызывает Commands.Add(FGroomViewportLODCommands::Get().LODAuto)
254 Вызывает Commands.Add(FGroomViewportLODCommands::Get().LOD0)
```

<a id="sym-654827"></a>

## SGroomEditorViewport::OnFocusViewportToSelection

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 257 · function

```
void SGroomEditorViewport::OnFocusViewportToSelection()
```

AST · строки 257–263

```
259 Если (GroomComponent)
261   Вызывает SystemViewportClient->FocusViewportOnBox(GroomComponent->Bounds.GetBox())
```

<a id="sym-654828"></a>

## SGroomEditorViewport::TogglePreviewGrid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 265 · function

```
void SGroomEditorViewport::TogglePreviewGrid()
```

AST · строки 265–269

```
267 Записывает в bShowGrid значение !bShowGrid
268 Вызывает SystemViewportClient->SetShowGrid(bShowGrid)
```

<a id="sym-654829"></a>

## SGroomEditorViewport::IsTogglePreviewGridChecked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 271 · function

```
bool SGroomEditorViewport::IsTogglePreviewGridChecked() const
```

AST · строки 271–274

```
273 Возвращает bShowGrid
```

<a id="sym-654830"></a>

## SGroomEditorViewport::SetStaticMeshComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 276 · function

```
void SGroomEditorViewport::SetStaticMeshComponent(UStaticMeshComponent * Target)
```

AST · строки 276–288

```
278 Если (StaticGroomTarget != nullptr)
280   Вызывает AdvancedPreviewScene->RemoveComponent(StaticGroomTarget)
282 Записывает в StaticGroomTarget значение Target
284 Если (StaticGroomTarget != nullptr)
286   Вызывает AdvancedPreviewScene->AddComponent(StaticGroomTarget, StaticGroomTarget->GetRelativeTransform())
```

<a id="sym-654831"></a>

## SGroomEditorViewport::SetSkeletalMeshComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 290 · function

```
void SGroomEditorViewport::SetSkeletalMeshComponent(USkeletalMeshComponent * Target)
```

AST · строки 290–302

```
292 Если (SkeletalGroomTarget != nullptr)
294   Вызывает AdvancedPreviewScene->RemoveComponent(SkeletalGroomTarget)
296 Записывает в SkeletalGroomTarget значение Target
298 Если (SkeletalGroomTarget != nullptr)
300   Вызывает AdvancedPreviewScene->AddComponent(SkeletalGroomTarget, SkeletalGroomTarget->GetRelativeTransform())
```

<a id="sym-654832"></a>

## SGroomEditorViewport::SetGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 304 · function

```
void SGroomEditorViewport::SetGroomComponent(UGroomComponent * InGroomComponent)
```

AST · строки 304–324

```
306 Если (GroomComponent != nullptr)
308   Вызывает AdvancedPreviewScene->RemoveComponent(GroomComponent)
310 Записывает в GroomComponent значение InGroomComponent
312 Если (GroomComponent != nullptr)
314   Вызывает GroomComponent->PostLoad()
315   Вызывает AdvancedPreviewScene->AddComponent(GroomComponent, GroomComponent->GetRelativeTransform())
318 Если (GroomComponent != nullptr && SystemViewportClient)
320   Вызывает SystemViewportClient->FocusViewportOnBox(GroomComponent->Bounds.GetBox())
323 Вызывает RefreshViewport()
```

<a id="sym-654833"></a>

## SGroomEditorViewport::MakeEditorViewportClient

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 326 · function

```
TSharedRef<FEditorViewportClient> SGroomEditorViewport::MakeEditorViewportClient()
```

AST · строки 326–339

```
328 Записывает в SystemViewportClient значение MakeShareable(new FGroomEditorViewportClient(*AdvancedPreviewScene.Get(), SharedThis(this)))
330 Вызывает SystemViewportClient->SetViewLocation( FVector::ZeroVector )
331 Вызывает SystemViewportClient->SetViewRotation( FRotator::ZeroRotator )
332 Вызывает SystemViewportClient->SetViewLocationForOrbiting( FVector::ZeroVector )
333 Записывает в SystemViewportClient->bSetListenerPosition значение false
335 Вызывает SystemViewportClient->SetRealtime( true )
336 Вызывает SystemViewportClient->VisibilityDelegate.BindSP( this, &SGroomEditorViewport::IsVisible )
338 Возвращает SystemViewportClient.ToSharedRef()
```

<a id="sym-654834"></a>

## SGroomEditorViewport::BuildViewportToolbar

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 341 · function

```
TSharedPtr<SWidget> SGroomEditorViewport::BuildViewportToolbar()
```

AST · строки 341–413

```
343 Объявляет — const FName ViewportToolbarName = "GroomEditor.ViewportToolbar";
345 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
347   Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->RegisterMenu(ViewportToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
348   Записывает в ToolMenu->StyleName значение "ViewportToolbar"
350   Вызывает ToolMenu->AddSection("Left")
352   Объявляет — FToolMenuSection& RightSection = ToolMenu->AddSection("Right");
353   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
356   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu())
360   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
361   Объявляет — UToolMenu* ViewMenu = UToolMenus::Get()->ExtendMenu(UToolMenus::JoinMenuPaths(ViewportToolbarName, "ViewModes"));
362   Объявляет — FToolMenuSection& GroomViewSection = ViewMenu->FindOrAddSection("Groom", LOCTEXT("GroomViewSectionName", "Groom"));
364   Вызывает GroomViewSection.AddDynamicEntry("GroomDynamicViewModes", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { const UUnrealEdViewportToolbarContext* ToolbarContext = Section.Context.FindContext<UUnrealEdViewportToolbarContext>(); if (!ToolbarContext || !ToolbarContext->Viewport.IsValid()) { return; } FToolMenuEntry Entry = FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItemForGroomEditor(ToolbarContext->Viewport); Entry.SetShowInToolbarTopLevel(true); // Customize the top-level menu to include the option to return to lit Entry.ToolBarData.ComboButtonContextMenuGenerator.NewMenuLegacy.BindLambda([](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().LitMode, NAME_None, UViewModeUtils::GetViewModeDisplayName(VMI_Lit)); MenuBuilder.AddSeparator(); FGroomVisualizationMenuCommands::BuildVisualisationSubMenuForGroomEditor(MenuBuilder); }); Section.AddEntry(Entry); }))
390   Вызывает RightSection.AddDynamicEntry("DynamicLOD", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { if (const UUnrealEdViewportToolbarContext* Context = Section.FindContext<UUnrealEdViewportToolbarContext>()) { const TWeakPtr<SGroomEditorViewport> GroomViewport = StaticCastWeakPtr<SGroomEditorViewport>(Context->Viewport); Section.AddEntry(UE::UnrealEd::CreatePreviewLODSelectionSubmenu(GroomViewport)); } }))
400   Вызывает RightSection.AddEntry(UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu())
401   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
404 Объявляет — FToolMenuContext ViewportToolbarContext;
405 Вызывает ViewportToolbarContext.AppendCommandList(GetCommandList())
406 Вызывает ViewportToolbarContext.AddExtender(GetExtenders())
408 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
410 Вызывает ViewportToolbarContext.AddObject(ContextObject)
412 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext)
```

<a id="sym-654835"></a>

## SGroomEditorViewport::BuildViewportToolbar::__anonf3e4f1f30102

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 365 · function

```
SGroomEditorViewport::BuildViewportToolbar::__anonf3e4f1f30102(FToolMenuSection& Section)
```

Лямбда AST · строки 365–385

```
364 Захват лямбды — []
366 Объявляет — const UUnrealEdViewportToolbarContext* ToolbarContext = Section.Context.FindContext<UUnrealEdViewportToolbarContext>();
367 Если (!ToolbarContext || !ToolbarContext->Viewport.IsValid())
369   Завершает вызов без значения
372 Объявляет — FToolMenuEntry Entry = FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItemForGroomEditor(ToolbarContext->Viewport);
374 Вызывает Entry.SetShowInToolbarTopLevel(true)
377 Вызывает Entry.ToolBarData.ComboButtonContextMenuGenerator.NewMenuLegacy.BindLambda([](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().LitMode, NAME_None, UViewModeUtils::GetViewModeDisplayName(VMI_Lit)); MenuBuilder.AddSeparator(); FGroomVisualizationMenuCommands::BuildVisualisationSubMenuForGroomEditor(MenuBuilder); })
384 Вызывает Section.AddEntry(Entry)
```

<a id="sym-654836"></a>

## SGroomEditorViewport::BuildViewportToolbar::__anonf3e4f1f30102::__anonf3e4f1f30202

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 378 · function

```
SGroomEditorViewport::BuildViewportToolbar::__anonf3e4f1f30102::__anonf3e4f1f30202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 378–382

```
377 Захват лямбды — []
379 Вызывает MenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().LitMode, NAME_None, UViewModeUtils::GetViewModeDisplayName(VMI_Lit))
380 Вызывает MenuBuilder.AddSeparator()
381 Вызывает FGroomVisualizationMenuCommands::BuildVisualisationSubMenuForGroomEditor(MenuBuilder)
```

<a id="sym-654837"></a>

## SGroomEditorViewport::BuildViewportToolbar::__anonf3e4f1f30302

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 391 · function

```
SGroomEditorViewport::BuildViewportToolbar::__anonf3e4f1f30302(FToolMenuSection& Section)
```

Лямбда AST · строки 391–397

```
390 Захват лямбды — []
392 Если (const UUnrealEdViewportToolbarContext* Context = Section.FindContext<UUnrealEdViewportToolbarContext>())
394   Объявляет — const TWeakPtr<SGroomEditorViewport> GroomViewport = StaticCastWeakPtr<SGroomEditorViewport>(Context->Viewport);
395   Вызывает Section.AddEntry(UE::UnrealEd::CreatePreviewLODSelectionSubmenu(GroomViewport))
```

<a id="sym-654838"></a>

## SGroomEditorViewport::CreatePreviewProfileController

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 415 · function

```
TSharedPtr<IPreviewProfileController> SGroomEditorViewport::CreatePreviewProfileController()
```

AST · строки 415–418

```
417 Возвращает MakeShared<FPreviewProfileController>()
```

<a id="sym-654839"></a>

## SGroomEditorViewport::OnGetViewportContentVisibility

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 420 · function

```
EVisibility SGroomEditorViewport::OnGetViewportContentVisibility() const
```

AST · строки 420–428

```
422 Объявляет — EVisibility BaseVisibility = SEditorViewport::OnGetViewportContentVisibility();
423 Если (BaseVisibility != EVisibility::Visible)
425   Возвращает BaseVisibility
427 Возвращает IsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-654840"></a>

## SGroomEditorViewport::GetViewportWidget

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 430 · function

```
TSharedRef<class SEditorViewport> SGroomEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает SharedThis(this)
```

<a id="sym-654841"></a>

## SGroomEditorViewport::GetExtenders

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 435 · function

```
TSharedPtr<FExtender> SGroomEditorViewport::GetExtenders() const
```

AST · строки 435–439

```
437 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
438 Возвращает Result
```

<a id="sym-654842"></a>

## SGroomEditorViewport::OnFloatingButtonClicked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Private/Widgets/SGroomEditorViewport.cpp, строка 441 · function

```
void SGroomEditorViewport::OnFloatingButtonClicked()
```

AST · строки 441–444

```
442 Пустое тело функции.
```

<a id="sym-654843"></a>

## UAssetDefinition_GroomAsset::GetAssetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActions.h, строка 18 · function

```
FText UAssetDefinition_GroomAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_Groom", "Groom Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_Groom", "Groom Asset")
```

<a id="sym-654844"></a>

## UAssetDefinition_GroomAsset::GetAssetColor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActions.h, строка 23 · prototype

```
FLinearColor UAssetDefinition_GroomAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654228)

<a id="sym-654845"></a>

## UAssetDefinition_GroomAsset::GetAssetClass

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActions.h, строка 25 · function

```
TSoftClassPtr<UObject> UAssetDefinition_GroomAsset::GetAssetClass() const
```

Возвращает результат UGroomAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UGroomAsset::StaticClass()
```

<a id="sym-654846"></a>

## UAssetDefinition_GroomAsset::CanImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActions.h, строка 30 · function

```
bool UAssetDefinition_GroomAsset::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-654847"></a>

## UAssetDefinition_GroomAsset::GetAssetCategories

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActions.h, строка 35 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_GroomAsset::GetAssetCategories() const
```

AST · строки 35–42

```
37 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Physics, NSLOCTEXT("AssetDefinition", "AssetDefinition_GroomSubMenu", "Other"), ECategoryMenuType::Section) };
41 Возвращает Categories
```

<a id="sym-654848"></a>

## UAssetDefinition_GroomAsset::LoadThumbnailInfo

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActions.h, строка 44 · prototype

```
UThumbnailInfo * UAssetDefinition_GroomAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654229)

<a id="sym-654849"></a>

## UAssetDefinition_GroomAsset::OpenAssets

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActions.h, строка 46 · prototype

```
EAssetCommandResult UAssetDefinition_GroomAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654230)

<a id="sym-654850"></a>

## UAssetDefinition_GroomAsset::GetResolvedSourceFilePaths

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActions.h, строка 49 · prototype

```
void UAssetDefinition_GroomAsset::GetResolvedSourceFilePaths(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFilePaths) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654233)

<a id="sym-654851"></a>

## UGroomActorFactory::CanCreateActorFrom

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActorFactory.h, строка 20 · prototype

```
bool UGroomActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0655.md#sym-654246)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-654852"></a>

## UGroomActorFactory::PostSpawnActor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActorFactory.h, строка 21 · prototype

```
void UGroomActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0655.md#sym-654247)

<a id="sym-654853"></a>

## UGroomActorFactory::GetAssetFromActorInstance

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActorFactory.h, строка 22 · prototype

```
UObject * UGroomActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0655.md#sym-654248)

<a id="sym-654854"></a>

## UGroomActorFactory::AlignObjectToSurfaceNormal

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomActorFactory.h, строка 23 · prototype

```
FQuat UGroomActorFactory::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654249)

<a id="sym-654855"></a>

## UAssetDefinition_GroomBindingAsset::GetAssetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomBindingActions.h, строка 18 · function

```
FText UAssetDefinition_GroomBindingAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_GroomBinding", "GroomBinding". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_GroomBinding", "GroomBinding")
```

<a id="sym-654856"></a>

## UAssetDefinition_GroomBindingAsset::GetAssetColor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomBindingActions.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_GroomBindingAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654383)

<a id="sym-654857"></a>

## UAssetDefinition_GroomBindingAsset::GetAssetClass

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomBindingActions.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_GroomBindingAsset::GetAssetClass() const
```

Возвращает результат UGroomBindingAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UGroomBindingAsset::StaticClass()
```

<a id="sym-654858"></a>

## UAssetDefinition_GroomBindingAsset::GetAssetCategories

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomBindingActions.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_GroomBindingAsset::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { EAssetCategoryPaths::Misc };
24 Возвращает Categories
```

<a id="sym-654859"></a>

## UAssetDefinition_GroomBindingAsset::LoadThumbnailInfo

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomBindingActions.h, строка 27 · prototype

```
UThumbnailInfo * UAssetDefinition_GroomBindingAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654384)

<a id="sym-654860"></a>

## UGroomBindingFactory::UGroomBindingFactory

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomBindingFactory.h, строка 17 · prototype

```
UGroomBindingFactory::UGroomBindingFactory()
```

[Разбор связанной реализации](symbols-0655.md#sym-654432)

<a id="sym-654861"></a>

## UGroomBindingFactory::ShouldShowInNewMenu

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomBindingFactory.h, строка 20 · function

```
bool UGroomBindingFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-654862"></a>

## UGroomBindingFactory::FactoryCreateNew

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomBindingFactory.h, строка 21 · prototype

```
UObject * UGroomBindingFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0655.md#sym-654433)

<a id="sym-654863"></a>

## UAssetDefinition_GroomCacheAsset::GetAssetDisplayName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCacheActions.h, строка 18 · function

```
FText UAssetDefinition_GroomCacheAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_GroomCache", "Groom Cache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_GroomCache", "Groom Cache")
```

<a id="sym-654864"></a>

## UAssetDefinition_GroomCacheAsset::GetAssetColor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCacheActions.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_GroomCacheAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654434)

<a id="sym-654865"></a>

## UAssetDefinition_GroomCacheAsset::GetAssetClass

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCacheActions.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_GroomCacheAsset::GetAssetClass() const
```

Возвращает результат UGroomCache::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UGroomCache::StaticClass()
```

<a id="sym-654866"></a>

## UAssetDefinition_GroomCacheAsset::CanImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCacheActions.h, строка 21 · function

```
bool UAssetDefinition_GroomCacheAsset::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-654867"></a>

## UAssetDefinition_GroomCacheAsset::GetAssetCategories

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCacheActions.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_GroomCacheAsset::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const auto Categories = { EAssetCategoryPaths::Misc };
25 Возвращает Categories
```

<a id="sym-654868"></a>

## UAssetDefinition_GroomCacheAsset::GetResolvedSourceFilePaths

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCacheActions.h, строка 29 · prototype

```
void UAssetDefinition_GroomCacheAsset::GetResolvedSourceFilePaths(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFilePaths) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654435)

<a id="sym-654869"></a>

## FGroomCacheImporter::ImportGroomCache

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCacheImporter.h, строка 20 · prototype

```
UE_API TArray<UGroomCache * > FGroomCacheImporter::ImportGroomCache(const FString & SourceFilename,TSharedPtr<IGroomTranslator> Translator,const FGroomAnimationInfo & InAnimInfo,FHairImportContext & HairImportContext,UGroomAsset * GroomAssetForCache,EGroomCacheImportType ImportType)
```

[Разбор связанной реализации](symbols-0655.md#sym-654447)

<a id="sym-654870"></a>

## FGroomCacheImporter::SetupImportSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCacheImporter.h, строка 21 · prototype

```
UE_API void FGroomCacheImporter::SetupImportSettings(struct FGroomCacheImportSettings & ImportSettings,const FGroomAnimationInfo & AnimInfo)
```

[Разбор связанной реализации](symbols-0655.md#sym-654448)

<a id="sym-654871"></a>

## FGroomCacheImporter::ApplyImportSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCacheImporter.h, строка 22 · prototype

```
UE_API void FGroomCacheImporter::ApplyImportSettings(struct FGroomCacheImportSettings & ImportSettings,FGroomAnimationInfo & AnimInfo)
```

[Разбор связанной реализации](symbols-0655.md#sym-654449)

<a id="sym-654872"></a>

## FGroomCacheImporter::ProcessToGroomCache

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCacheImporter.h, строка 23 · prototype

```
UE_API UGroomCache * FGroomCacheImporter::ProcessToGroomCache(FGroomCacheProcessor & Processor,const FGroomAnimationInfo & AnimInfo,FHairImportContext & ImportContext,const FString & ObjectNameSuffix)
```

[Разбор связанной реализации](symbols-0655.md#sym-654446)

<a id="sym-654873"></a>

## IGroomCustomAssetEditorToolkit::GetCustomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 34 · prototype

```
UGroomAsset * IGroomCustomAssetEditorToolkit::GetCustomAsset() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-654874"></a>

## IGroomCustomAssetEditorToolkit::SetCustomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 37 · prototype

```
void IGroomCustomAssetEditorToolkit::SetCustomAsset(UGroomAsset * InCustomAsset)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-654875"></a>

## IGroomCustomAssetEditorToolkit::PreviewBinding

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 40 · prototype

```
void IGroomCustomAssetEditorToolkit::PreviewBinding(int32 BindingIndex)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-654876"></a>

## IGroomCustomAssetEditorToolkit::GetActiveBindingIndex

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 42 · prototype

```
int32 IGroomCustomAssetEditorToolkit::GetActiveBindingIndex() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-654877"></a>

## IGroomCustomAssetEditorToolkit::GetSlateStyle

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 44 · function

```
FGroomEditorStyle * IGroomCustomAssetEditorToolkit::GetSlateStyle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–44

```
44 Возвращает nullptr
```

<a id="sym-654878"></a>

## FGroomCustomAssetEditorToolkit::RegisterTabSpawners

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 51 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0655.md#sym-654562)

<a id="sym-654879"></a>

## FGroomCustomAssetEditorToolkit::UnregisterTabSpawners

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 52 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0655.md#sym-654563)

<a id="sym-654880"></a>

## FGroomCustomAssetEditorToolkit::InitCustomAssetEditor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 61 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::InitCustomAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UGroomAsset * InCustomAsset)
```

[Разбор связанной реализации](symbols-0655.md#sym-654578)

Комментарий исходника

```
Edits the specified asset object

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	InCustomAsset			The Custom Asset to Edit
```

<a id="sym-654881"></a>

## FGroomCustomAssetEditorToolkit::FGroomCustomAssetEditorToolkit

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 63 · prototype

```
UE_API FGroomCustomAssetEditorToolkit::FGroomCustomAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0655.md#sym-654590)

<a id="sym-654882"></a>

## FGroomCustomAssetEditorToolkit::~FGroomCustomAssetEditorToolkit

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 66 · prototype

```
UE_API FGroomCustomAssetEditorToolkit::~FGroomCustomAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0655.md#sym-654591)

Комментарий исходника

```
Destructor
```

<a id="sym-654883"></a>

## FGroomCustomAssetEditorToolkit::GetToolkitFName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 69 · prototype

```
UE_API FName FGroomCustomAssetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654593)

Комментарий исходника

```
Begin IToolkit interface
```

<a id="sym-654884"></a>

## FGroomCustomAssetEditorToolkit::GetBaseToolkitName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 70 · prototype

```
UE_API FText FGroomCustomAssetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654594)

<a id="sym-654885"></a>

## FGroomCustomAssetEditorToolkit::GetToolkitName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 71 · prototype

```
UE_API FText FGroomCustomAssetEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654592)

<a id="sym-654886"></a>

## FGroomCustomAssetEditorToolkit::GetToolkitToolTipText

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 72 · prototype

```
UE_API FText FGroomCustomAssetEditorToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654595)

<a id="sym-654887"></a>

## FGroomCustomAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 73 · prototype

```
UE_API FString FGroomCustomAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654596)

<a id="sym-654888"></a>

## FGroomCustomAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 74 · prototype

```
UE_API FLinearColor FGroomCustomAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654597)

<a id="sym-654889"></a>

## FGroomCustomAssetEditorToolkit::IsPrimaryEditor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 75 · function

```
bool FGroomCustomAssetEditorToolkit::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-654890"></a>

## FGroomCustomAssetEditorToolkit::OnClose

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 76 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0655.md#sym-654575)

<a id="sym-654891"></a>

## FGroomCustomAssetEditorToolkit::GetCustomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 80 · prototype

```
UE_API UGroomAsset * FGroomCustomAssetEditorToolkit::GetCustomAsset() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654598)

Комментарий исходника

```
Retrieves the current custom asset.
```

<a id="sym-654892"></a>

## FGroomCustomAssetEditorToolkit::SetCustomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 83 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::SetCustomAsset(UGroomAsset * InCustomAsset)
```

[Разбор связанной реализации](symbols-0655.md#sym-654599)

Комментарий исходника

```
Set the current custom asset.
```

<a id="sym-654893"></a>

## FGroomCustomAssetEditorToolkit::PreviewBinding

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 86 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::PreviewBinding(int32 BindingIndex)
```

[Разбор связанной реализации](symbols-0655.md#sym-654616)

Комментарий исходника

```
Set preview of a particular binding.
```

<a id="sym-654894"></a>

## FGroomCustomAssetEditorToolkit::GetActiveBindingIndex

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 89 · prototype

```
UE_API int32 FGroomCustomAssetEditorToolkit::GetActiveBindingIndex() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654617)

Комментарий исходника

```
Return the index of the active binding.
```

<a id="sym-654895"></a>

## FGroomCustomAssetEditorToolkit::GetSlateStyle

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 92 · prototype

```
UE_API FGroomEditorStyle * FGroomCustomAssetEditorToolkit::GetSlateStyle() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654618)

Комментарий исходника

```
Return groom editor style.
```

<a id="sym-654896"></a>

## FGroomCustomAssetEditorToolkit::OnPlaySimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 97 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::OnPlaySimulation()
```

[Разбор связанной реализации](symbols-0655.md#sym-654580)

Комментарий исходника

```
called when The Play simulation button is pressed
```

<a id="sym-654897"></a>

## FGroomCustomAssetEditorToolkit::CanPlaySimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 98 · prototype

```
UE_API bool FGroomCustomAssetEditorToolkit::CanPlaySimulation() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654581)

<a id="sym-654898"></a>

## FGroomCustomAssetEditorToolkit::OnPauseSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 101 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::OnPauseSimulation()
```

[Разбор связанной реализации](symbols-0655.md#sym-654582)

Комментарий исходника

```
Called when the pause simulation button is pressed
```

<a id="sym-654899"></a>

## FGroomCustomAssetEditorToolkit::CanPauseSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 102 · prototype

```
UE_API bool FGroomCustomAssetEditorToolkit::CanPauseSimulation() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654583)

<a id="sym-654900"></a>

## FGroomCustomAssetEditorToolkit::OnResetSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 105 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::OnResetSimulation()
```

[Разбор связанной реализации](symbols-0655.md#sym-654584)

Комментарий исходника

```
Called when the reset simulation button is pressed
```

<a id="sym-654901"></a>

## FGroomCustomAssetEditorToolkit::CanResetSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 106 · prototype

```
UE_API bool FGroomCustomAssetEditorToolkit::CanResetSimulation() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654585)

<a id="sym-654902"></a>

## FGroomCustomAssetEditorToolkit::OnPlayAnimation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 109 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::OnPlayAnimation()
```

[Разбор связанной реализации](symbols-0655.md#sym-654586)

Комментарий исходника

```
Called when the play animation button is pressed
```

<a id="sym-654903"></a>

## FGroomCustomAssetEditorToolkit::CanPlayAnimation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 110 · prototype

```
UE_API bool FGroomCustomAssetEditorToolkit::CanPlayAnimation() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654587)

<a id="sym-654904"></a>

## FGroomCustomAssetEditorToolkit::OnStopAnimation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 113 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::OnStopAnimation()
```

[Разбор связанной реализации](symbols-0655.md#sym-654588)

Комментарий исходника

```
Called when the stop animation button is pressed
```

<a id="sym-654905"></a>

## FGroomCustomAssetEditorToolkit::CanStopAnimation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 114 · prototype

```
UE_API bool FGroomCustomAssetEditorToolkit::CanStopAnimation() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654589)

<a id="sym-654906"></a>

## FGroomCustomAssetEditorToolkit::ExtendToolbar

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 117 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0655.md#sym-654570)

Комментарий исходника

```
Add buttons to to the toolbar
```

<a id="sym-654907"></a>

## FGroomCustomAssetEditorToolkit::DocPropChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 120 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::DocPropChanged(UObject *,FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-0655.md#sym-654564)

Комментарий исходника

```
THis should be called when the properties of the Document are changed
```

<a id="sym-654908"></a>

## FGroomCustomAssetEditorToolkit::OnSkeletalGroomTargetChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 123 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::OnSkeletalGroomTargetChanged(USkeletalMesh * NewTarget)
```

[Разбор связанной реализации](symbols-0655.md#sym-654565)

Комментарий исходника

```
THis is called when the groom target object changes and needs updating
```

<a id="sym-654909"></a>

## FGroomCustomAssetEditorToolkit::OnShouldFilterAnimAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 126 · prototype

```
UE_API bool FGroomCustomAssetEditorToolkit::OnShouldFilterAnimAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654566)

Комментарий исходника

```
Return true if the animation asset should be filtered out (not compatible with the preview skel. mesh)
```

<a id="sym-654910"></a>

## FGroomCustomAssetEditorToolkit::OnObjectChangedAnimAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 127 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::OnObjectChangedAnimAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0655.md#sym-654567)

<a id="sym-654911"></a>

## FGroomCustomAssetEditorToolkit::OnIsEnabledAnimAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 128 · prototype

```
UE_API bool FGroomCustomAssetEditorToolkit::OnIsEnabledAnimAsset()
```

[Разбор связанной реализации](symbols-0655.md#sym-654569)

<a id="sym-654912"></a>

## FGroomCustomAssetEditorToolkit::GetCurrentAnimAssetPath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 129 · prototype

```
UE_API FString FGroomCustomAssetEditorToolkit::GetCurrentAnimAssetPath() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654568)

<a id="sym-654913"></a>

## FGroomCustomAssetEditorToolkit::InitPreviewComponents

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 132 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::InitPreviewComponents()
```

[Разбор связанной реализации](symbols-0655.md#sym-654574)

Комментарий исходника

```
create the custom components we need
```

<a id="sym-654914"></a>

## FGroomCustomAssetEditorToolkit::InitializeBindingAssetTabContent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 135 · prototype

```
UE_API void FGroomCustomAssetEditorToolkit::InitializeBindingAssetTabContent()
```

[Разбор связанной реализации](symbols-0655.md#sym-654609)

Комментарий исходника

```
Initialized the content of the binding tab
```

<a id="sym-654915"></a>

## FGroomCustomAssetEditorToolkit::GetPreview_GroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 138 · prototype

```
UE_API UGroomComponent * FGroomCustomAssetEditorToolkit::GetPreview_GroomComponent() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654613)

Комментарий исходника

```
return a pointer to the groom preview component
```

<a id="sym-654916"></a>

## FGroomCustomAssetEditorToolkit::GetPreview_SkeletalMeshComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 139 · prototype

```
UE_API USkeletalMeshComponent * FGroomCustomAssetEditorToolkit::GetPreview_SkeletalMeshComponent() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654614)

<a id="sym-654917"></a>

## FGroomCustomAssetEditorToolkit::SpawnViewportTab

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 141 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnViewportTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654615)

<a id="sym-654918"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_LODProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 143 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_LODProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654607)

<a id="sym-654919"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_InterpolationProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 144 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_InterpolationProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654606)

<a id="sym-654920"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_RenderingProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 145 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_RenderingProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654605)

<a id="sym-654921"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_CardsProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 146 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_CardsProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654600)

<a id="sym-654922"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_MeshesProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 147 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_MeshesProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654601)

<a id="sym-654923"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_MaterialProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 148 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_MaterialProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654602)

<a id="sym-654924"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_PhysicsProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 149 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_PhysicsProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654603)

<a id="sym-654925"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_PreviewGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 150 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_PreviewGroomComponent(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654608)

<a id="sym-654926"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_BindingProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 151 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_BindingProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654610)

<a id="sym-654927"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_PreviewSettings

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 152 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654612)

<a id="sym-654928"></a>

## FGroomCustomAssetEditorToolkit::SpawnTab_DataflowProperties

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomCustomAssetEditorToolkit.h, строка 153 · prototype

```
UE_API TSharedRef<SDockTab> FGroomCustomAssetEditorToolkit::SpawnTab_DataflowProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0655.md#sym-654604)

<a id="sym-654929"></a>

## FGroomEditorCommands::FGroomEditorCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorCommands.h, строка 13 · prototype

```
FGroomEditorCommands::FGroomEditorCommands()
```

[Разбор связанной реализации](symbols-0655.md#sym-654619)

<a id="sym-654930"></a>

## FGroomEditorCommands::RegisterCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorCommands.h, строка 26 · prototype

```
void FGroomEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0655.md#sym-654620)

<a id="sym-654931"></a>

## FGroomViewportLODCommands::FGroomViewportLODCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorCommands.h, строка 33 · prototype

```
FGroomViewportLODCommands::FGroomViewportLODCommands()
```

[Разбор связанной реализации](symbols-0655.md#sym-654621)

<a id="sym-654932"></a>

## FGroomViewportLODCommands::RegisterCommands

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorCommands.h, строка 38 · prototype

```
void FGroomViewportLODCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0655.md#sym-654622)

<a id="sym-654933"></a>

## UGroomEditorMode::UGroomEditorMode

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorMode.h, строка 17 · prototype

```
UGroomEditorMode::UGroomEditorMode()
```

[Разбор связанной реализации](symbols-0655.md#sym-654623)

<a id="sym-654934"></a>

## UGroomEditorMode::AllowWidgetMove

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorMode.h, строка 25 · prototype

```
bool UGroomEditorMode::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-0655.md#sym-654624)

Комментарий исходника

```
these disable the standard gizmo, which is probably want we want in
these tools as we can't hit-test the standard gizmo...
```

<a id="sym-654935"></a>

## UGroomEditorMode::RequiresLegacyViewportInteractions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorMode.h, строка 27 · function

```
bool UGroomEditorMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-654936"></a>

## UGroomEditorMode::Enter

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorMode.h, строка 34 · prototype

```
void UGroomEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0655.md#sym-654625)

Комментарий исходника

```
called when we "start" this editor mode (ie switch to this tab)
```

<a id="sym-654937"></a>

## UGroomEditorMode::Exit

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorMode.h, строка 37 · prototype

```
void UGroomEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0655.md#sym-654626)

Комментарий исходника

```
called when we "end" this editor mode (ie switch to another tab)
```

<a id="sym-654938"></a>

## FGroomEditorStyle::FGroomEditorStyle

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorStyle.h, строка 21 · function

```
FGroomEditorStyle::FGroomEditorStyle()
```

AST · строки 21–43

```
22 Инициализирует — : FSlateStyleSet(GetStyleName())
24 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
25 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
26 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
28 Объявляет — const FString BaseDir = IPluginManager::Get().FindPlugin(TEXT("HairStrands"))->GetBaseDir();
29 Вызывает SetContentRoot(BaseDir / TEXT("Content/Icons"))
32 Вызывает Set("Icon16x16.GroomAsset", new IMAGE_BRUSH("S_Groom_16", Icon16x16))
33 Вызывает Set("ClassThumbnail.GroomAsset", new IMAGE_BRUSH("S_Groom_64", Icon40x40))
35 Вызывает Set("GroomEditor.SimulationOptions", new IMAGE_BRUSH("S_SimulationOptions_40x", Icon40x40))
36 Вызывает Set("GroomEditor.SimulationOptions.Small", new IMAGE_BRUSH("S_SimulationOptions_40x", Icon20x20))
37 Вызывает Set("GroomEditor.GroomCardGenerator", new IMAGE_BRUSH_SVG("S_GroomCardGenerator", Icon16x16))
39 Если (FSlateStyleRegistry::FindSlateStyle(GetStyleName()) == nullptr)
41   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-654939"></a>

## FGroomEditorStyle::GetStyleName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorStyle.h, строка 46 · function

```
FName FGroomEditorStyle::GetStyleName()
```

AST · строки 46–50

```
48 Объявляет — static FName StyleSetName(TEXT("GroomEditorStyle"));
49 Возвращает StyleSetName
```

<a id="sym-654940"></a>

## FGroomEditorStyle::~FGroomEditorStyle

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomEditorStyle.h, строка 53 · function

```
FGroomEditorStyle::~FGroomEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-654941"></a>

## UGroomFactory::UGroomFactory

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomFactory.h, строка 17 · prototype

```
UGroomFactory::UGroomFactory()
```

[Разбор связанной реализации](symbols-0655.md#sym-654627)

<a id="sym-654942"></a>

## UGroomFactory::FactoryCreateNew

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomFactory.h, строка 20 · prototype

```
UObject * UGroomFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0655.md#sym-654628)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-654943"></a>

## UGroomFactory::GetDefaultNewAssetName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/GroomFactory.h, строка 21 · prototype

```
FString UGroomFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654629)

<a id="sym-654944"></a>

## FGroomEditor::StartupModule

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 28 · prototype

```
UE_API void FGroomEditor::StartupModule()
```

[Разбор связанной реализации](symbols-0655.md#sym-654745)

<a id="sym-654945"></a>

## FGroomEditor::ShutdownModule

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 29 · prototype

```
UE_API void FGroomEditor::ShutdownModule()
```

[Разбор связанной реализации](symbols-0655.md#sym-654746)

<a id="sym-654946"></a>

## FGroomEditor::SupportsDynamicReloading

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 30 · function

```
bool FGroomEditor::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-654947"></a>

## FGroomEditor::OnPostEngineInit

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 32 · prototype

```
UE_API void FGroomEditor::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0655.md#sym-654749)

<a id="sym-654948"></a>

## FGroomEditor::OnPreviewPlatformChanged

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 33 · prototype

```
UE_API void FGroomEditor::OnPreviewPlatformChanged(EShaderPlatform NewShaderPlatform)
```

[Разбор связанной реализации](symbols-0655.md#sym-654751)

<a id="sym-654949"></a>

## FGroomEditor::OnPreExit

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 34 · prototype

```
UE_API void FGroomEditor::OnPreExit()
```

[Разбор связанной реализации](symbols-0655.md#sym-654750)

<a id="sym-654950"></a>

## FGroomEditor::Get

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 36 · function

```
FGroomEditor & FGroomEditor::Get()
```

Границы Ctags · строки 36–40

```
38 Вызывает LLM_SCOPE_BYTAG(GroomEditor)
39 Возвращает FModuleManager::LoadModuleChecked<FGroomEditor>(HAIRSTRANDSEDITOR_MODULE_NAME)
```

<a id="sym-654951"></a>

## FGroomEditor::RegisterHairTranslator

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 44 · function

```
void FGroomEditor::RegisterHairTranslator()
```

AST · строки 44–50

```
46 Вызывает TranslatorSpawners.Add([] { return MakeShared<TranslatorType>(); })
```

<a id="sym-654952"></a>

## FGroomEditor::RegisterHairTranslator::__anon3b0a65620102

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 47 · function

```
FGroomEditor::RegisterHairTranslator::__anon3b0a65620102
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Возвращает MakeShared<TranslatorType>()
```

<a id="sym-654953"></a>

## FGroomEditor::GetHairTranslators

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 53 · prototype

```
UE_API TArray<TSharedPtr<IGroomTranslator>> FGroomEditor::GetHairTranslators()
```

[Разбор связанной реализации](symbols-0655.md#sym-654748)

Комментарий исходника

```
Get new instances of HairStrandsTranslators
```

<a id="sym-654954"></a>

## FGroomEditor::RegisterMenus

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsEditor.h, строка 56 · prototype

```
UE_API void FGroomEditor::RegisterMenus()
```

[Разбор связанной реализации](symbols-0655.md#sym-654747)

<a id="sym-654955"></a>

## UE::Groom::BuildGroomDataflowTemplateButtons

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 35 · prototype

```
TArray<SMessageDialog::FButton> UE::Groom::BuildGroomDataflowTemplateButtons(TFunction<void (FString)> OnButtonClicked)
```

[Разбор связанной реализации](symbols-0655.md#sym-654760)

Комментарий исходника

```
Build dataflow template buttons
```

<a id="sym-654956"></a>

## UE::Groom::RegisterGroomDataflowTemplate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 38 · prototype

```
void UE::Groom::RegisterGroomDataflowTemplate(const FGroomDataflowTemplateData & DataflowTemplate)
```

[Разбор связанной реализации](symbols-0655.md#sym-654761)

Комментарий исходника

```
Register dataflow template to the manager
```

<a id="sym-654957"></a>

## UE::Groom::UnregisterGroomDataflowTemplate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 41 · prototype

```
void UE::Groom::UnregisterGroomDataflowTemplate(const FString & TemplateName)
```

[Разбор связанной реализации](symbols-0655.md#sym-654762)

Комментарий исходника

```
Unregister dataflow template to the manager
```

<a id="sym-654958"></a>

## UE::Groom::RegisterGroomDataflowTemplatePath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 44 · prototype

```
void UE::Groom::RegisterGroomDataflowTemplatePath(const FString & DataflowTemplatePath)
```

[Разбор связанной реализации](symbols-0655.md#sym-654763)

Комментарий исходника

```
Register a dataflow template path to the manager. this will be used to dynamically load template from it whenever the list of templates is requested
```

<a id="sym-654959"></a>

## UE::Groom::UnregisterGroomDataflowTemplatePath

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 47 · prototype

```
void UE::Groom::UnregisterGroomDataflowTemplatePath(const FString & DataflowTemplatePath)
```

[Разбор связанной реализации](symbols-0655.md#sym-654764)

Комментарий исходника

```
Unregister a dataflow template path from the manager
```

<a id="sym-654960"></a>

## UE::Groom::BuildGroomDataflowAsset

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 50 · prototype

```
bool UE::Groom::BuildGroomDataflowAsset(UGroomAsset * GroomAsset)
```

[Разбор связанной реализации](symbols-0655.md#sym-654765)

Комментарий исходника

```
Build groom dataflow asset from templates
```

<a id="sym-654961"></a>

## UHairStrandsFactory::UHairStrandsFactory

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 63 · prototype

```
UHairStrandsFactory::UHairStrandsFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0655.md#sym-654766)

<a id="sym-654962"></a>

## UHairStrandsFactory::FactoryCreateFile

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 66 · prototype

```
UObject * UHairStrandsFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0655.md#sym-654769)

Комментарий исходника

```
~ Begin UFactory interface
```

<a id="sym-654963"></a>

## UHairStrandsFactory::FactoryCanImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 68 · prototype

```
bool UHairStrandsFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0655.md#sym-654770)

<a id="sym-654964"></a>

## UHairStrandsFactory::GetSupportedFileExtensions

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 69 · prototype

```
void UHairStrandsFactory::GetSupportedFileExtensions(TArray<FString> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0655.md#sym-654768)

<a id="sym-654965"></a>

## UHairStrandsFactory::CleanUp

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 70 · prototype

```
void UHairStrandsFactory::CleanUp()
```

[Разбор связанной реализации](symbols-0655.md#sym-654772)

<a id="sym-654966"></a>

## UHairStrandsFactory::InitTranslators

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 74 · prototype

```
void UHairStrandsFactory::InitTranslators()
```

[Разбор связанной реализации](symbols-0655.md#sym-654767)

<a id="sym-654967"></a>

## UHairStrandsFactory::GetTranslator

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsFactory.h, строка 76 · prototype

```
TSharedPtr<IGroomTranslator> UHairStrandsFactory::GetTranslator(const FString & Filename)
```

[Разбор связанной реализации](symbols-0655.md#sym-654771)

<a id="sym-654968"></a>

## FHairImportContext::FHairImportContext

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsImporter.h, строка 17 · prototype

```
UE_API FHairImportContext::FHairImportContext(UGroomImportOptions * InImportOptions,UObject * InParent=nullptr,UClass * InClass=nullptr,FName InName=FName (),EObjectFlags InFlags=EObjectFlags::RF_NoFlags)
```

[Разбор связанной реализации](symbols-0655.md#sym-654778)

<a id="sym-654969"></a>

## FHairStrandsImporter::ImportHair

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsImporter.h, строка 28 · prototype

```
UE_API UGroomAsset * FHairStrandsImporter::ImportHair(const FHairImportContext & ImportContext,FHairDescription & HairDescription,UGroomAsset * ExistingHair=nullptr,const UGroomHairGroupsMapping * GroupsMapping=nullptr)
```

[Разбор связанной реализации](symbols-0655.md#sym-654779)

<a id="sym-654970"></a>

## IGroomTranslator::~IGroomTranslator

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsTranslator.h, строка 10 · prototype

```
IGroomTranslator::~IGroomTranslator()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-654971"></a>

## IGroomTranslator::Translate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsTranslator.h, строка 13 · prototype

```
bool IGroomTranslator::Translate(const FString & FilePath,FHairDescription & OutHairDescription,const struct FGroomConversionSettings & ConversionSettings)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-654972"></a>

## IGroomTranslator::CanTranslate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsTranslator.h, строка 16 · prototype

```
bool IGroomTranslator::CanTranslate(const FString & FilePath)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-654973"></a>

## IGroomTranslator::IsFileExtensionSupported

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsTranslator.h, строка 19 · prototype

```
bool IGroomTranslator::IsFileExtensionSupported(const FString & FileExtension) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-654974"></a>

## IGroomTranslator::GetSupportedFormat

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsTranslator.h, строка 22 · prototype

```
FString IGroomTranslator::GetSupportedFormat() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-654975"></a>

## IGroomTranslator::Translate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsTranslator.h, строка 25 · function

```
bool IGroomTranslator::Translate(const FString & FilePath,FHairDescription & OutHairDescription,const struct FGroomConversionSettings & ConversionSettings,struct FGroomAnimationInfo * OutAnimInfo)
```

Возвращает результат Translate с аргументами FilePath, OutHairDescription, ConversionSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Translate(FilePath, OutHairDescription, ConversionSettings)
```

<a id="sym-654976"></a>

## IGroomTranslator::BeginTranslation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsTranslator.h, строка 31 · function

```
bool IGroomTranslator::BeginTranslation(const FString & FilePath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-654977"></a>

## IGroomTranslator::Translate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsTranslator.h, строка 35 · function

```
bool IGroomTranslator::Translate(uint32 FrameIndex,FHairDescription & OutHairDescription,const struct FGroomConversionSettings & ConversionSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-654978"></a>

## IGroomTranslator::Translate

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsTranslator.h, строка 38 · function

```
bool IGroomTranslator::Translate(float FrameTime,FHairDescription & OutHairDescription,const struct FGroomConversionSettings & ConversionSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-654979"></a>

## IGroomTranslator::EndTranslation

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/HairStrandsTranslator.h, строка 41 · function

```
void IGroomTranslator::EndTranslation()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-654980"></a>

## UReimportGroomCacheFactory::FactoryCanImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/ReimportGroomCacheFactory.h, строка 17 · prototype

```
bool UReimportGroomCacheFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0655.md#sym-654781)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-654981"></a>

## UReimportGroomCacheFactory::GetPriority

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/ReimportGroomCacheFactory.h, строка 21 · prototype

```
int32 UReimportGroomCacheFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654782)

Комментарий исходника

```
~ FReimportHandler Interface
```

<a id="sym-654982"></a>

## UReimportGroomCacheFactory::CanReimport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/ReimportGroomCacheFactory.h, строка 22 · prototype

```
bool UReimportGroomCacheFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0655.md#sym-654783)

<a id="sym-654983"></a>

## UReimportGroomCacheFactory::SetReimportPaths

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/ReimportGroomCacheFactory.h, строка 23 · prototype

```
void UReimportGroomCacheFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0655.md#sym-654784)

<a id="sym-654984"></a>

## UReimportGroomCacheFactory::Reimport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/ReimportGroomCacheFactory.h, строка 24 · prototype

```
EReimportResult::Type UReimportGroomCacheFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0655.md#sym-654785)

<a id="sym-654985"></a>

## UReimportHairStrandsFactory::FactoryCanImport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/ReimportHairStrandsFactory.h, строка 17 · prototype

```
bool UReimportHairStrandsFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0655.md#sym-654788)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-654986"></a>

## UReimportHairStrandsFactory::GetPriority

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/ReimportHairStrandsFactory.h, строка 21 · prototype

```
int32 UReimportHairStrandsFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654789)

Комментарий исходника

```
~ FReimportHandler interface
```

<a id="sym-654987"></a>

## UReimportHairStrandsFactory::CanReimport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/ReimportHairStrandsFactory.h, строка 22 · prototype

```
bool UReimportHairStrandsFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0655.md#sym-654790)

<a id="sym-654988"></a>

## UReimportHairStrandsFactory::SetReimportPaths

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/ReimportHairStrandsFactory.h, строка 23 · prototype

```
void UReimportHairStrandsFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0655.md#sym-654791)

<a id="sym-654989"></a>

## UReimportHairStrandsFactory::Reimport

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/ReimportHairStrandsFactory.h, строка 24 · prototype

```
EReimportResult::Type UReimportHairStrandsFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0655.md#sym-654797)

<a id="sym-654990"></a>

## SGroomEditorViewport::Construct

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 29 · prototype

```
void SGroomEditorViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0655.md#sym-654816)

<a id="sym-654991"></a>

## SGroomEditorViewport::AddReferencedObjects

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 31 · prototype

```
void SGroomEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0655.md#sym-654817)

<a id="sym-654992"></a>

## SGroomEditorViewport::GetReferencerName

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 32 · function

```
FString SGroomEditorViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SGroomEditorViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TEXT("SGroomEditorViewport")
```

<a id="sym-654993"></a>

## SGroomEditorViewport::Tick

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 37 · prototype

```
void SGroomEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0655.md#sym-654818)

<a id="sym-654994"></a>

## SGroomEditorViewport::TogglePreviewGrid

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 40 · prototype

```
void SGroomEditorViewport::TogglePreviewGrid()
```

[Разбор связанной реализации](symbols-0655.md#sym-654828)

Комментарий исходника

```
Event handlers
```

<a id="sym-654995"></a>

## SGroomEditorViewport::IsTogglePreviewGridChecked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 41 · prototype

```
bool SGroomEditorViewport::IsTogglePreviewGridChecked() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654829)

<a id="sym-654996"></a>

## SGroomEditorViewport::GetViewportWidget

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 44 · prototype

```
TSharedRef<class SEditorViewport> SGroomEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0655.md#sym-654840)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-654997"></a>

## SGroomEditorViewport::GetExtenders

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 45 · prototype

```
TSharedPtr<FExtender> SGroomEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0655.md#sym-654841)

<a id="sym-654998"></a>

## SGroomEditorViewport::OnFloatingButtonClicked

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 46 · prototype

```
void SGroomEditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0655.md#sym-654842)

<a id="sym-654999"></a>

## SGroomEditorViewport::SetGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 50 · prototype

```
void SGroomEditorViewport::SetGroomComponent(UGroomComponent * GroomComponent)
```

[Разбор связанной реализации](symbols-0655.md#sym-654832)

Комментарий исходника

```
Set the component to preview
```

<a id="sym-655000"></a>

## SGroomEditorViewport::SetStaticMeshComponent

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/Public/Widgets/SGroomEditorViewport.h, строка 53 · prototype

```
void SGroomEditorViewport::SetStaticMeshComponent(UStaticMeshComponent * StaticGroomTarget)
```

[Разбор связанной реализации](symbols-0655.md#sym-654830)

Комментарий исходника

```
set the mesh on which we are grooming
```


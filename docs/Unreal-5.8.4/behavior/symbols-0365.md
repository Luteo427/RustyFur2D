# Записи 364001–365000

[По модулям](README.md) · [Предыдущий том](symbols-0364.md) · [Следующий том](symbols-0366.md)

<a id="sym-364001"></a>

## FNiagaraDataInterfaceProxyRenderTargetVolumeProxy::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 57 · prototype

```
void FNiagaraDataInterfaceProxyRenderTargetVolumeProxy::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371742)

<a id="sym-364002"></a>

## UNiagaraDataInterfaceRenderTargetVolume::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 70 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371709)

<a id="sym-364003"></a>

## UNiagaraDataInterfaceRenderTargetVolume::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 74 · function

```
bool UNiagaraDataInterfaceRenderTargetVolume::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-364004"></a>

## UNiagaraDataInterfaceRenderTargetVolume::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 76 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371711)

<a id="sym-364005"></a>

## UNiagaraDataInterfaceRenderTargetVolume::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 78 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371712)

<a id="sym-364006"></a>

## UNiagaraDataInterfaceRenderTargetVolume::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 80 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371713)

<a id="sym-364007"></a>

## UNiagaraDataInterfaceRenderTargetVolume::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 81 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371714)

<a id="sym-364008"></a>

## UNiagaraDataInterfaceRenderTargetVolume::ShouldCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 85 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::ShouldCompile(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371715)

<a id="sym-364009"></a>

## UNiagaraDataInterfaceRenderTargetVolume::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 88 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371716)

<a id="sym-364010"></a>

## UNiagaraDataInterfaceRenderTargetVolume::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 89 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371717)

<a id="sym-364011"></a>

## UNiagaraDataInterfaceRenderTargetVolume::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 90 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371718)

<a id="sym-364012"></a>

## UNiagaraDataInterfaceRenderTargetVolume::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 92 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371719)

<a id="sym-364013"></a>

## UNiagaraDataInterfaceRenderTargetVolume::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 93 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371720)

<a id="sym-364014"></a>

## UNiagaraDataInterfaceRenderTargetVolume::GetGpuDispatchType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 96 · function

```
ENiagaraGpuDispatchType UNiagaraDataInterfaceRenderTargetVolume::GetGpuDispatchType() const
```

AST · строки 96–96

```
96 Возвращает ENiagaraGpuDispatchType::ThreeD
```

<a id="sym-364015"></a>

## UNiagaraDataInterfaceRenderTargetVolume::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 99 · function

```
void UNiagaraDataInterfaceRenderTargetVolume::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-364016"></a>

## UNiagaraDataInterfaceRenderTargetVolume::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 100 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371721)

<a id="sym-364017"></a>

## UNiagaraDataInterfaceRenderTargetVolume::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 101 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371722)

<a id="sym-364018"></a>

## UNiagaraDataInterfaceRenderTargetVolume::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 102 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371738)

<a id="sym-364019"></a>

## UNiagaraDataInterfaceRenderTargetVolume::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 103 · function

```
int32 UNiagaraDataInterfaceRenderTargetVolume::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FRenderTargetVolumeRWInstanceData_GameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает sizeof(FRenderTargetVolumeRWInstanceData_GameThread)
```

<a id="sym-364020"></a>

## UNiagaraDataInterfaceRenderTargetVolume::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 104 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371739)

<a id="sym-364021"></a>

## UNiagaraDataInterfaceRenderTargetVolume::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 105 · function

```
bool UNiagaraDataInterfaceRenderTargetVolume::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-364022"></a>

## UNiagaraDataInterfaceRenderTargetVolume::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 106 · function

```
bool UNiagaraDataInterfaceRenderTargetVolume::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-364023"></a>

## UNiagaraDataInterfaceRenderTargetVolume::CanExposeVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 108 · function

```
bool UNiagaraDataInterfaceRenderTargetVolume::CanExposeVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–108

```
108 Возвращает true
```

<a id="sym-364024"></a>

## UNiagaraDataInterfaceRenderTargetVolume::GetExposedVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 109 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::GetExposedVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371724)

<a id="sym-364025"></a>

## UNiagaraDataInterfaceRenderTargetVolume::GetExposedVariableValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 110 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::GetExposedVariableValue(const FNiagaraVariableBase & InVariable,void * InPerInstanceData,FNiagaraSystemInstance * InSystemInstance,void * OutData) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371725)

<a id="sym-364026"></a>

## UNiagaraDataInterfaceRenderTargetVolume::SimCacheBeginWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 114 · prototype

```
UObject * UNiagaraDataInterfaceRenderTargetVolume::SimCacheBeginWrite(UObject * SimCache,FNiagaraSystemInstance * NiagaraSystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371726)

Комментарий исходника

```
~ INiagaraSimCacheCustomStorageInterface interface BEGIN
```

<a id="sym-364027"></a>

## UNiagaraDataInterfaceRenderTargetVolume::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 115 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::SimCacheWriteFrame(UObject * StorageObject,int FrameIndex,FNiagaraSystemInstance * SystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371727)

<a id="sym-364028"></a>

## UNiagaraDataInterfaceRenderTargetVolume::SimCacheEndWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 116 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::SimCacheEndWrite(UObject * StorageObject) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371729)

<a id="sym-364029"></a>

## UNiagaraDataInterfaceRenderTargetVolume::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 117 · prototype

```
bool UNiagaraDataInterfaceRenderTargetVolume::SimCacheReadFrame(const FNiagaraSimCacheDataInterfaceReadContext & ReadContext)
```

[Разбор связанной реализации](symbols-0372.md#sym-371730)

<a id="sym-364030"></a>

## UNiagaraDataInterfaceRenderTargetVolume::VMGetSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 120 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::VMGetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371735)

<a id="sym-364031"></a>

## UNiagaraDataInterfaceRenderTargetVolume::VMSetSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 121 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::VMSetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371734)

<a id="sym-364032"></a>

## UNiagaraDataInterfaceRenderTargetVolume::VMGetNumMipLevels

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 122 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::VMGetNumMipLevels(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371736)

<a id="sym-364033"></a>

## UNiagaraDataInterfaceRenderTargetVolume::VMSetFormat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 123 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::VMSetFormat(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371737)

<a id="sym-364034"></a>

## UNiagaraDataInterfaceRenderTargetVolume::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 157 · prototype

```
void UNiagaraDataInterfaceRenderTargetVolume::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371710)

<a id="sym-364035"></a>

## FSkeletalMeshSkinningDataUsage::FSkeletalMeshSkinningDataUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 33 · function

```
FSkeletalMeshSkinningDataUsage::FSkeletalMeshSkinningDataUsage()
```

AST · строки 33–37

```
34 Инициализирует — : LODIndex(INDEX_NONE) , bUsesBoneMatrices(false) , bUsesPreSkinnedVerts(false)
37 Пустое тело функции.
```

<a id="sym-364036"></a>

## FSkeletalMeshSkinningDataUsage::FSkeletalMeshSkinningDataUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 39 · function

```
FSkeletalMeshSkinningDataUsage::FSkeletalMeshSkinningDataUsage(int32 InLODIndex,bool bInUsesBoneMatrices,bool bInUsesPreSkinnedVerts)
```

AST · строки 39–43

```
40 Инициализирует — : LODIndex(InLODIndex) , bUsesBoneMatrices(bInUsesBoneMatrices) , bUsesPreSkinnedVerts(bInUsesPreSkinnedVerts)
43 Пустое тело функции.
```

<a id="sym-364037"></a>

## FSkeletalMeshSkinningDataUsage::NeedBoneMatrices

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 45 · function

```
bool FSkeletalMeshSkinningDataUsage::NeedBoneMatrices() const
```

AST · строки 45–45

```
45 Возвращает bUsesBoneMatrices || bUsesPreSkinnedVerts
```

<a id="sym-364038"></a>

## FSkeletalMeshSkinningDataUsage::NeedPreSkinnedVerts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 46 · function

```
bool FSkeletalMeshSkinningDataUsage::NeedPreSkinnedVerts() const
```

AST · строки 46–46

```
46 Возвращает bUsesPreSkinnedVerts
```

<a id="sym-364039"></a>

## FSkeletalMeshSkinningDataUsage::GetLODIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 47 · function

```
int32 FSkeletalMeshSkinningDataUsage::GetLODIndex() const
```

AST · строки 47–47

```
47 Возвращает LODIndex
```

<a id="sym-364040"></a>

## FSkeletalMeshSkinningDataHandle::FSkeletalMeshSkinningDataHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 56 · prototype

```
FSkeletalMeshSkinningDataHandle::FSkeletalMeshSkinningDataHandle()
```

[Разбор связанной реализации](symbols-0372.md#sym-371845)

<a id="sym-364041"></a>

## FSkeletalMeshSkinningDataHandle::FSkeletalMeshSkinningDataHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 57 · prototype

```
FSkeletalMeshSkinningDataHandle::FSkeletalMeshSkinningDataHandle(FSkeletalMeshSkinningDataUsage InUsage,const TSharedPtr<struct FSkeletalMeshSkinningData> & InSkinningData,bool bNeedsDataImmediately)
```

[Разбор связанной реализации](symbols-0372.md#sym-371846)

<a id="sym-364042"></a>

## FSkeletalMeshSkinningDataHandle::FSkeletalMeshSkinningDataHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 58 · prototype

```
FSkeletalMeshSkinningDataHandle::FSkeletalMeshSkinningDataHandle(const FSkeletalMeshSkinningDataHandle & Other)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-364043"></a>

## FSkeletalMeshSkinningDataHandle::FSkeletalMeshSkinningDataHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 59 · prototype

```
FSkeletalMeshSkinningDataHandle::FSkeletalMeshSkinningDataHandle(FSkeletalMeshSkinningDataHandle && Other)
```

[Разбор связанной реализации](symbols-0372.md#sym-371848)

<a id="sym-364044"></a>

## FSkeletalMeshSkinningDataHandle::~FSkeletalMeshSkinningDataHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 60 · prototype

```
FSkeletalMeshSkinningDataHandle::~FSkeletalMeshSkinningDataHandle()
```

[Разбор связанной реализации](symbols-0372.md#sym-371847)

<a id="sym-364045"></a>

## FSkeletalMeshSkinningDataHandle::operator =

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 62 · prototype

```
FSkeletalMeshSkinningDataHandle & FSkeletalMeshSkinningDataHandle::operator =(const FSkeletalMeshSkinningDataHandle & Other)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-364046"></a>

## FSkeletalMeshSkinningDataHandle::operator =

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 63 · prototype

```
FSkeletalMeshSkinningDataHandle & FSkeletalMeshSkinningDataHandle::operator =(FSkeletalMeshSkinningDataHandle && Other)
```

[Разбор связанной реализации](symbols-0372.md#sym-371849)

<a id="sym-364047"></a>

## FSkeletalMeshSkinningData::FSkeletalMeshSkinningData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 71 · function

```
FSkeletalMeshSkinningData::FSkeletalMeshSkinningData(TWeakObjectPtr<USkinnedMeshComponent> InWeakMeshComponent)
```

AST · строки 71–78

```
72 Инициализирует — : WeakMeshComponent(InWeakMeshComponent) , DeltaSeconds(.0333f) , CurrIndex(0) , BoneMatrixUsers(0) , TotalPreSkinnedVertsUsers(0) , bForceDataRefresh(false)
78 Пустое тело функции.
```

<a id="sym-364048"></a>

## FSkeletalMeshSkinningData::RegisterUser

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 80 · prototype

```
void FSkeletalMeshSkinningData::RegisterUser(FSkeletalMeshSkinningDataUsage Usage,bool bNeedsDataImmediately)
```

[Разбор связанной реализации](symbols-0372.md#sym-371851)

<a id="sym-364049"></a>

## FSkeletalMeshSkinningData::UnregisterUser

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 81 · prototype

```
void FSkeletalMeshSkinningData::UnregisterUser(FSkeletalMeshSkinningDataUsage Usage)
```

[Разбор связанной реализации](symbols-0372.md#sym-371852)

<a id="sym-364050"></a>

## FSkeletalMeshSkinningData::IsUsed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 82 · prototype

```
bool FSkeletalMeshSkinningData::IsUsed() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371853)

<a id="sym-364051"></a>

## FSkeletalMeshSkinningData::ForceDataRefresh

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 83 · prototype

```
void FSkeletalMeshSkinningData::ForceDataRefresh()
```

[Разбор связанной реализации](symbols-0372.md#sym-371850)

<a id="sym-364052"></a>

## FSkeletalMeshSkinningData::GetWeakMeshComponent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 85 · function

```
TWeakObjectPtr<USkinnedMeshComponent> FSkeletalMeshSkinningData::GetWeakMeshComponent() const
```

AST · строки 85–85

```
85 Возвращает WeakMeshComponent
```

<a id="sym-364053"></a>

## FSkeletalMeshSkinningData::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 87 · prototype

```
bool FSkeletalMeshSkinningData::Tick(float InDeltaSeconds,bool bRequirePreskin=true)
```

[Разбор связанной реализации](symbols-0372.md#sym-371855)

<a id="sym-364054"></a>

## FSkeletalMeshSkinningData::EnterRead

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 89 · function

```
void FSkeletalMeshSkinningData::EnterRead()
```

Передаёт управление RWGuard.ReadLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает RWGuard.ReadLock()
```

<a id="sym-364055"></a>

## FSkeletalMeshSkinningData::ExitRead

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 94 · function

```
void FSkeletalMeshSkinningData::ExitRead()
```

Передаёт управление RWGuard.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает RWGuard.ReadUnlock()
```

<a id="sym-364056"></a>

## FSkeletalMeshSkinningData::GetBoneCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 99 · function

```
int32 FSkeletalMeshSkinningData::GetBoneCount(bool RequiresPrevious) const
```

AST · строки 99–108

```
101 Объявляет — int32 BoneCount = CurrComponentTransforms().Num();
102 Если (RequiresPrevious)
104   Записывает в BoneCount значение FMath::Min(BoneCount, PrevComponentTransforms().Num())
107 Возвращает BoneCount
```

<a id="sym-364057"></a>

## FSkeletalMeshSkinningData::GetPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 110 · function

```
FVector3f FSkeletalMeshSkinningData::GetPosition(int32 LODIndex,int32 VertexIndex) const
```

AST · строки 110–113

```
112 Возвращает LODData.IsValidIndex(LODIndex) ? LODData[LODIndex].SkinnedCPUPositions[CurrIndex][VertexIndex] : FVector3f::ZeroVector
```

<a id="sym-364058"></a>

## FSkeletalMeshSkinningData::GetPreviousPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 115 · function

```
FVector3f FSkeletalMeshSkinningData::GetPreviousPosition(int32 LODIndex,int32 VertexIndex) const
```

AST · строки 115–118

```
117 Возвращает LODData.IsValidIndex(LODIndex) ? LODData[LODIndex].SkinnedCPUPositions[CurrIndex ^ 1][VertexIndex] : FVector3f::ZeroVector
```

<a id="sym-364059"></a>

## FSkeletalMeshSkinningData::GetTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 120 · function

```
void FSkeletalMeshSkinningData::GetTangentBasis(int32 LODIndex,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

AST · строки 120–126

```
122 Объявляет — const bool bValidLOD = LODData.IsValidIndex(LODIndex);
123 Записывает в OutTangentX значение bValidLOD ? LODData[LODIndex].SkinnedTangentBasis[CurrIndex][(VertexIndex * 3) + 0] : FVector3f(1.0f, 0.0f, 0.0f)
124 Записывает в OutTangentY значение bValidLOD ? LODData[LODIndex].SkinnedTangentBasis[CurrIndex][(VertexIndex * 3) + 1] : FVector3f(0.0f, 1.0f, 0.0f)
125 Записывает в OutTangentZ значение bValidLOD ? LODData[LODIndex].SkinnedTangentBasis[CurrIndex][(VertexIndex * 3) + 2] : FVector3f(0.0f, 0.0f, 1.0f)
```

<a id="sym-364060"></a>

## FSkeletalMeshSkinningData::GetPreviousTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 128 · function

```
void FSkeletalMeshSkinningData::GetPreviousTangentBasis(int32 LODIndex,int32 VertexIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

AST · строки 128–134

```
130 Объявляет — const bool bValidLOD = LODData.IsValidIndex(LODIndex);
131 Записывает в OutTangentX значение bValidLOD ? LODData[LODIndex].SkinnedTangentBasis[CurrIndex ^ 1][(VertexIndex * 3) + 0] : FVector3f(1.0f, 0.0f, 0.0f)
132 Записывает в OutTangentY значение bValidLOD ? LODData[LODIndex].SkinnedTangentBasis[CurrIndex ^ 1][(VertexIndex * 3) + 1] : FVector3f(0.0f, 1.0f, 0.0f)
133 Записывает в OutTangentZ значение bValidLOD ? LODData[LODIndex].SkinnedTangentBasis[CurrIndex ^ 1][(VertexIndex * 3) + 2] : FVector3f(0.0f, 0.0f, 1.0f)
```

<a id="sym-364061"></a>

## FSkeletalMeshSkinningData::CurrSkinnedPositions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 137 · function

```
TArray<FVector3f> & FSkeletalMeshSkinningData::CurrSkinnedPositions(int32 LODIndex)
```

Границы Ctags · строки 137–140

```
139 Возвращает LODData[LODIndex].SkinnedCPUPositions[CurrIndex]
```

<a id="sym-364062"></a>

## FSkeletalMeshSkinningData::PrevSkinnedPositions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 142 · function

```
TArray<FVector3f> & FSkeletalMeshSkinningData::PrevSkinnedPositions(int32 LODIndex)
```

Границы Ctags · строки 142–145

```
144 Возвращает LODData[LODIndex].SkinnedCPUPositions[CurrIndex ^ 1]
```

<a id="sym-364063"></a>

## FSkeletalMeshSkinningData::CurrSkinnedTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 147 · function

```
TArray<FVector3f> & FSkeletalMeshSkinningData::CurrSkinnedTangentBasis(int32 LODIndex)
```

Границы Ctags · строки 147–150

```
149 Возвращает LODData[LODIndex].SkinnedTangentBasis[CurrIndex]
```

<a id="sym-364064"></a>

## FSkeletalMeshSkinningData::PrevSkinnedTangentBasis

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 152 · function

```
TArray<FVector3f> & FSkeletalMeshSkinningData::PrevSkinnedTangentBasis(int32 LODIndex)
```

Границы Ctags · строки 152–155

```
154 Возвращает LODData[LODIndex].SkinnedTangentBasis[CurrIndex ^ 1]
```

<a id="sym-364065"></a>

## FSkeletalMeshSkinningData::CurrBoneRefToLocals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 158 · function

```
TArray<FMatrix44f> & FSkeletalMeshSkinningData::CurrBoneRefToLocals()
```

Возвращает результат индексирования BoneRefToLocals значением CurrIndex. Проверка допустимости индекса внутри оператора [] зависит от типа BoneRefToLocals.

Границы Ctags · строки 158–161

```
160 Возвращает BoneRefToLocals[CurrIndex]
```

<a id="sym-364066"></a>

## FSkeletalMeshSkinningData::CurrBoneRefToLocals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 163 · function

```
const TArray<FMatrix44f> & FSkeletalMeshSkinningData::CurrBoneRefToLocals() const
```

Возвращает результат индексирования BoneRefToLocals значением CurrIndex. Проверка допустимости индекса внутри оператора [] зависит от типа BoneRefToLocals.

Границы Ctags · строки 163–166

```
165 Возвращает BoneRefToLocals[CurrIndex]
```

<a id="sym-364067"></a>

## FSkeletalMeshSkinningData::PrevBoneRefToLocals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 168 · function

```
TArray<FMatrix44f> & FSkeletalMeshSkinningData::PrevBoneRefToLocals()
```

Границы Ctags · строки 168–171

```
170 Возвращает BoneRefToLocals[CurrIndex ^ 1]
```

<a id="sym-364068"></a>

## FSkeletalMeshSkinningData::PrevBoneRefToLocals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 173 · function

```
const TArray<FMatrix44f> & FSkeletalMeshSkinningData::PrevBoneRefToLocals() const
```

Границы Ctags · строки 173–176

```
175 Возвращает BoneRefToLocals[CurrIndex ^ 1]
```

<a id="sym-364069"></a>

## FSkeletalMeshSkinningData::CurrComponentTransforms

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 178 · function

```
TArray<FTransform3f> & FSkeletalMeshSkinningData::CurrComponentTransforms()
```

Возвращает результат индексирования ComponentTransforms значением CurrIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ComponentTransforms.

Границы Ctags · строки 178–181

```
180 Возвращает ComponentTransforms[CurrIndex]
```

<a id="sym-364070"></a>

## FSkeletalMeshSkinningData::CurrComponentTransforms

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 183 · function

```
const TArray<FTransform3f> & FSkeletalMeshSkinningData::CurrComponentTransforms() const
```

Возвращает результат индексирования ComponentTransforms значением CurrIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ComponentTransforms.

Границы Ctags · строки 183–186

```
185 Возвращает ComponentTransforms[CurrIndex]
```

<a id="sym-364071"></a>

## FSkeletalMeshSkinningData::PrevComponentTransforms

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 188 · function

```
TArray<FTransform3f> & FSkeletalMeshSkinningData::PrevComponentTransforms()
```

Границы Ctags · строки 188–191

```
190 Возвращает ComponentTransforms[CurrIndex ^ 1]
```

<a id="sym-364072"></a>

## FSkeletalMeshSkinningData::PrevComponentTransforms

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 193 · function

```
const TArray<FTransform3f> & FSkeletalMeshSkinningData::PrevComponentTransforms() const
```

Границы Ctags · строки 193–196

```
195 Возвращает ComponentTransforms[CurrIndex ^ 1]
```

<a id="sym-364073"></a>

## FSkeletalMeshSkinningData::NeedPreSkinnedVerts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 198 · function

```
bool FSkeletalMeshSkinningData::NeedPreSkinnedVerts() const
```

Результат определяет оператор > для левого операнда TotalPreSkinnedVertsUsers и правого операнда 0.

AST · строки 198–201

```
200 Возвращает TotalPreSkinnedVertsUsers > 0
```

<a id="sym-364074"></a>

## FSkeletalMeshSkinningData::UpdateBoneTransforms

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 208 · prototype

```
void FSkeletalMeshSkinningData::UpdateBoneTransforms()
```

[Разбор связанной реализации](symbols-0372.md#sym-371854)

<a id="sym-364075"></a>

## FSkeletalMeshConnectivityUsage::FSkeletalMeshConnectivityUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 250 · prototype

```
FSkeletalMeshConnectivityUsage::FSkeletalMeshConnectivityUsage()
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-364076"></a>

## FSkeletalMeshConnectivityUsage::FSkeletalMeshConnectivityUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 251 · function

```
FSkeletalMeshConnectivityUsage::FSkeletalMeshConnectivityUsage(bool InRequiresCpuAccess,bool InRequiresGpuAccess)
```

AST · строки 251–254

```
252 Инициализирует — : RequiresCpuAccess(InRequiresCpuAccess) , RequiresGpuAccess(InRequiresGpuAccess)
254 Пустое тело функции.
```

<a id="sym-364077"></a>

## FSkeletalMeshConnectivityUsage::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 256 · function

```
bool FSkeletalMeshConnectivityUsage::IsValid() const
```

AST · строки 256–256

```
256 Возвращает RequiresCpuAccess || RequiresGpuAccess
```

<a id="sym-364078"></a>

## FSkeletalMeshConnectivityHandle::FSkeletalMeshConnectivityHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 264 · prototype

```
FSkeletalMeshConnectivityHandle::FSkeletalMeshConnectivityHandle()
```

[Разбор связанной реализации](symbols-0372.md#sym-371930)

<a id="sym-364079"></a>

## FSkeletalMeshConnectivityHandle::FSkeletalMeshConnectivityHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 265 · prototype

```
FSkeletalMeshConnectivityHandle::FSkeletalMeshConnectivityHandle(FSkeletalMeshConnectivityUsage InUsage,const TSharedPtr<struct FSkeletalMeshConnectivity> & InConnectivityData,bool bNeedsDataImmediately)
```

[Разбор связанной реализации](symbols-0372.md#sym-371931)

<a id="sym-364080"></a>

## FSkeletalMeshConnectivityHandle::FSkeletalMeshConnectivityHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 266 · prototype

```
FSkeletalMeshConnectivityHandle::FSkeletalMeshConnectivityHandle(const FSkeletalMeshConnectivityHandle & Other)
```

Явное объявление · строки 266–266

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-364081"></a>

## FSkeletalMeshConnectivityHandle::FSkeletalMeshConnectivityHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 267 · prototype

```
FSkeletalMeshConnectivityHandle::FSkeletalMeshConnectivityHandle(FSkeletalMeshConnectivityHandle && Other)
```

[Разбор связанной реализации](symbols-0372.md#sym-371933)

<a id="sym-364082"></a>

## FSkeletalMeshConnectivityHandle::~FSkeletalMeshConnectivityHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 268 · prototype

```
FSkeletalMeshConnectivityHandle::~FSkeletalMeshConnectivityHandle()
```

[Разбор связанной реализации](symbols-0372.md#sym-371932)

<a id="sym-364083"></a>

## FSkeletalMeshConnectivityHandle::operator =

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 270 · prototype

```
FSkeletalMeshConnectivityHandle & FSkeletalMeshConnectivityHandle::operator =(const FSkeletalMeshConnectivityHandle & Other)
```

Явное объявление · строки 270–270

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-364084"></a>

## FSkeletalMeshConnectivityHandle::operator =

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 271 · prototype

```
FSkeletalMeshConnectivityHandle & FSkeletalMeshConnectivityHandle::operator =(FSkeletalMeshConnectivityHandle && Other)
```

[Разбор связанной реализации](symbols-0372.md#sym-371934)

<a id="sym-364085"></a>

## FSkeletalMeshConnectivityHandle::operator bool

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 272 · prototype

```
FSkeletalMeshConnectivityHandle::operator bool() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371935)

<a id="sym-364086"></a>

## FSkeletalMeshConnectivityHandle::GetAdjacentTriangleIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 276 · prototype

```
int32 FSkeletalMeshConnectivityHandle::GetAdjacentTriangleIndex(int32 VertexIndex,int32 AdjacencyIndex) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371936)

<a id="sym-364087"></a>

## FSkeletalMeshConnectivityHandle::GetProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 278 · prototype

```
const FSkeletalMeshConnectivityProxy * FSkeletalMeshConnectivityHandle::GetProxy() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371937)

<a id="sym-364088"></a>

## FSkeletalMeshConnectivityHandle::PinAndInvalidateHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 280 · prototype

```
void FSkeletalMeshConnectivityHandle::PinAndInvalidateHandle()
```

[Разбор связанной реализации](symbols-0372.md#sym-371938)

<a id="sym-364089"></a>

## FNDI_SkeletalMesh_GeneratedData::GetCachedSkinningData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 298 · prototype

```
FSkeletalMeshSkinningDataHandle FNDI_SkeletalMesh_GeneratedData::GetCachedSkinningData(TWeakObjectPtr<USkinnedMeshComponent> InComponent,FSkeletalMeshSkinningDataUsage Usage,bool bNeedsDataImmediately)
```

[Разбор связанной реализации](symbols-0372.md#sym-371856)

<a id="sym-364090"></a>

## FNDI_SkeletalMesh_GeneratedData::GetCachedUvMapping

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 299 · prototype

```
FSkeletalMeshUvMappingHandle FNDI_SkeletalMesh_GeneratedData::GetCachedUvMapping(TWeakObjectPtr<USkinnedAsset> InMeshObject,int32 InLodIndex,int32 InUvSetIndex,FMeshUvMappingUsage Usage,bool bNeedsDataImmediately)
```

[Разбор связанной реализации](symbols-0372.md#sym-371859)

<a id="sym-364091"></a>

## FNDI_SkeletalMesh_GeneratedData::GetCachedConnectivity

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 300 · prototype

```
FSkeletalMeshConnectivityHandle FNDI_SkeletalMesh_GeneratedData::GetCachedConnectivity(TWeakObjectPtr<USkinnedAsset> InMeshObject,int32 InLodIndex,FSkeletalMeshConnectivityUsage Usage,bool bNeedsDataImmediately)
```

[Разбор связанной реализации](symbols-0372.md#sym-371861)

<a id="sym-364092"></a>

## FNDI_SkeletalMesh_GeneratedData::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 302 · prototype

```
void FNDI_SkeletalMesh_GeneratedData::Tick(ETickingGroup TickGroup,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371857)

<a id="sym-364093"></a>

## FNDI_SkeletalMesh_GeneratedData::GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 304 · function

```
TypeHash FNDI_SkeletalMesh_GeneratedData::GetTypeHash()
```

AST · строки 304–308

```
306 Объявляет — static const TypeHash Hash = FCrc::Strihash_DEPRECATED(TEXT("FNDI_SkeletalMesh_GeneratedData"));
307 Возвращает Hash
```

<a id="sym-364094"></a>

## FSkeletalMeshSamplingRegionAreaWeightedSampler::FSkeletalMeshSamplingRegionAreaWeightedSampler

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 384 · prototype

```
FSkeletalMeshSamplingRegionAreaWeightedSampler::FSkeletalMeshSamplingRegionAreaWeightedSampler()
```

[Разбор связанной реализации](symbols-0372.md#sym-371842)

<a id="sym-364095"></a>

## FSkeletalMeshSamplingRegionAreaWeightedSampler::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 385 · prototype

```
void FSkeletalMeshSamplingRegionAreaWeightedSampler::Init(FNDISkeletalMesh_InstanceData * InOwner)
```

[Разбор связанной реализации](symbols-0372.md#sym-371843)

<a id="sym-364096"></a>

## FSkeletalMeshSamplingRegionAreaWeightedSampler::GetWeights

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 386 · prototype

```
float FSkeletalMeshSamplingRegionAreaWeightedSampler::GetWeights(TArray<float> & OutWeights)
```

[Разбор связанной реализации](symbols-0372.md#sym-371844)

<a id="sym-364097"></a>

## FSkeletalMeshSamplingRegionAreaWeightedSampler::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 388 · function

```
bool FSkeletalMeshSamplingRegionAreaWeightedSampler::IsValid()
```

Результат определяет оператор > для левого операнда TotalWeight и правого операнда 0.0f.

AST · строки 388–388

```
388 Возвращает TotalWeight > 0.0f
```

<a id="sym-364098"></a>

## FSkeletalMeshSamplingRegionAreaWeightedSampler::GetEntries

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 390 · function

```
int32 FSkeletalMeshSamplingRegionAreaWeightedSampler::GetEntries() const
```

Возвращает результат Alias.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает Alias.Num()
```

<a id="sym-364099"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::Initialise

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 406 · prototype

```
void FSkeletalMeshGpuSpawnStaticBuffers::Initialise(struct FNDISkeletalMesh_InstanceData * InstData,int32 InLODIndex,const FSkeletalMeshLODRenderData & SkeletalMeshLODRenderData,const FSkeletalMeshSamplingLODBuiltData * SkeletalMeshSamplingLODBuiltData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371864)

<a id="sym-364100"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::InitRHI

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 408 · prototype

```
void FSkeletalMeshGpuSpawnStaticBuffers::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0372.md#sym-371865)

<a id="sym-364101"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::ReleaseRHI

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 409 · prototype

```
void FSkeletalMeshGpuSpawnStaticBuffers::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0372.md#sym-371866)

<a id="sym-364102"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetFriendlyName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 411 · function

```
FString FSkeletalMeshGpuSpawnStaticBuffers::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FSkeletalMeshGpuSpawnStaticBuffers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–411

```
411 Возвращает TEXT("FSkeletalMeshGpuSpawnStaticBuffers")
```

<a id="sym-364103"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetSceneComponent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 413 · function

```
USceneComponent * FSkeletalMeshGpuSpawnStaticBuffers::GetSceneComponent() const
```

Возвращает результат WeakSceneComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–413

```
413 Возвращает WeakSceneComponent.Get()
```

<a id="sym-364104"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetLODIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 415 · function

```
int32 FSkeletalMeshGpuSpawnStaticBuffers::GetLODIndex() const
```

AST · строки 415–415

```
415 Возвращает LODIndex
```

<a id="sym-364105"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetBufferTriangleUniformSamplerProbAliasSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 417 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetBufferTriangleUniformSamplerProbAliasSRV() const
```

AST · строки 417–417

```
417 Возвращает BufferTriangleUniformSamplerProbAliasSRV
```

<a id="sym-364106"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetBufferTriangleMatricesOffsetSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 418 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetBufferTriangleMatricesOffsetSRV() const
```

AST · строки 418–418

```
418 Возвращает BufferTriangleMatricesOffsetSRV
```

<a id="sym-364107"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetTriangleCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 419 · function

```
uint32 FSkeletalMeshGpuSpawnStaticBuffers::GetTriangleCount() const
```

AST · строки 419–419

```
419 Возвращает TriangleCount
```

<a id="sym-364108"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetVertexCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 420 · function

```
uint32 FSkeletalMeshGpuSpawnStaticBuffers::GetVertexCount() const
```

AST · строки 420–420

```
420 Возвращает VertexCount
```

<a id="sym-364109"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::IsSamplingRegionsAllAreaWeighted

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 422 · function

```
bool FSkeletalMeshGpuSpawnStaticBuffers::IsSamplingRegionsAllAreaWeighted() const
```

AST · строки 422–422

```
422 Возвращает bSamplingRegionsAllAreaWeighted
```

<a id="sym-364110"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::IsUseGpuUniformlyDistributedSampling

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 423 · function

```
bool FSkeletalMeshGpuSpawnStaticBuffers::IsUseGpuUniformlyDistributedSampling() const
```

AST · строки 423–423

```
423 Возвращает bUseGpuUniformlyDistributedSampling
```

<a id="sym-364111"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetNumSamplingRegionTriangles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 424 · function

```
int32 FSkeletalMeshGpuSpawnStaticBuffers::GetNumSamplingRegionTriangles() const
```

AST · строки 424–424

```
424 Возвращает NumSamplingRegionTriangles
```

<a id="sym-364112"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetNumSamplingRegionVertices

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 425 · function

```
int32 FSkeletalMeshGpuSpawnStaticBuffers::GetNumSamplingRegionVertices() const
```

AST · строки 425–425

```
425 Возвращает NumSamplingRegionVertices
```

<a id="sym-364113"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetSampleRegionsProbAliasSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 426 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetSampleRegionsProbAliasSRV() const
```

AST · строки 426–426

```
426 Возвращает SampleRegionsProbAliasSRV
```

<a id="sym-364114"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetSampleRegionsTriangleIndicesSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 427 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetSampleRegionsTriangleIndicesSRV() const
```

AST · строки 427–427

```
427 Возвращает SampleRegionsTriangleIndicesSRV
```

<a id="sym-364115"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetSampleRegionsVerticesSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 428 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetSampleRegionsVerticesSRV() const
```

AST · строки 428–428

```
428 Возвращает SampleRegionsVerticesSRV
```

<a id="sym-364116"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::IsMeshValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 430 · function

```
bool FSkeletalMeshGpuSpawnStaticBuffers::IsMeshValid() const
```

AST · строки 430–430

```
430 Возвращает bMeshValid
```

<a id="sym-364117"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::HasMeshColors

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 431 · function

```
bool FSkeletalMeshGpuSpawnStaticBuffers::HasMeshColors() const
```

AST · строки 431–431

```
431 Возвращает bHasMeshColors
```

<a id="sym-364118"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetBufferPositionSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 433 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetBufferPositionSRV() const
```

AST · строки 433–433

```
433 Возвращает MeshVertexBufferSRV
```

<a id="sym-364119"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetBufferIndexSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 434 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetBufferIndexSRV() const
```

AST · строки 434–434

```
434 Возвращает MeshIndexBufferSRV
```

<a id="sym-364120"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetBufferTangentSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 435 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetBufferTangentSRV() const
```

AST · строки 435–435

```
435 Возвращает MeshTangentBufferSRV
```

<a id="sym-364121"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetBufferTexCoordSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 436 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetBufferTexCoordSRV() const
```

AST · строки 436–436

```
436 Возвращает MeshTexCoordBufferSRV
```

<a id="sym-364122"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetBufferColorSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 437 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetBufferColorSRV() const
```

AST · строки 437–437

```
437 Возвращает MeshColorBufferSRV
```

<a id="sym-364123"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetNumTexCoord

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 439 · function

```
uint32 FSkeletalMeshGpuSpawnStaticBuffers::GetNumTexCoord() const
```

AST · строки 439–439

```
439 Возвращает NumTexCoord
```

<a id="sym-364124"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetNumWeights

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 440 · function

```
uint32 FSkeletalMeshGpuSpawnStaticBuffers::GetNumWeights() const
```

AST · строки 440–440

```
440 Возвращает NumWeights
```

<a id="sym-364125"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetNumFilteredBones

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 442 · function

```
int32 FSkeletalMeshGpuSpawnStaticBuffers::GetNumFilteredBones() const
```

AST · строки 442–442

```
442 Возвращает NumFilteredBones
```

<a id="sym-364126"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetNumUnfilteredBones

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 443 · function

```
int32 FSkeletalMeshGpuSpawnStaticBuffers::GetNumUnfilteredBones() const
```

AST · строки 443–443

```
443 Возвращает NumUnfilteredBones
```

<a id="sym-364127"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetExcludedBoneIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 444 · function

```
int32 FSkeletalMeshGpuSpawnStaticBuffers::GetExcludedBoneIndex() const
```

AST · строки 444–444

```
444 Возвращает ExcludedBoneIndex
```

<a id="sym-364128"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetFilteredAndUnfilteredBonesSRV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 445 · function

```
FRHIShaderResourceView * FSkeletalMeshGpuSpawnStaticBuffers::GetFilteredAndUnfilteredBonesSRV() const
```

AST · строки 445–445

```
445 Возвращает FilteredAndUnfilteredBonesSRV
```

<a id="sym-364129"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetNumFilteredSockets

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 447 · function

```
int32 FSkeletalMeshGpuSpawnStaticBuffers::GetNumFilteredSockets() const
```

AST · строки 447–447

```
447 Возвращает NumFilteredSockets
```

<a id="sym-364130"></a>

## FSkeletalMeshGpuSpawnStaticBuffers::GetFilteredSocketBoneOffset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 448 · function

```
int32 FSkeletalMeshGpuSpawnStaticBuffers::GetFilteredSocketBoneOffset() const
```

AST · строки 448–448

```
448 Возвращает FilteredSocketBoneOffset
```

<a id="sym-364131"></a>

## FSkeletalMeshGpuDynamicBufferProxy::FSkeletalMeshGpuDynamicBufferProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 517 · prototype

```
FSkeletalMeshGpuDynamicBufferProxy::FSkeletalMeshGpuDynamicBufferProxy()
```

Явное объявление · строки 517–517

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-364132"></a>

## FSkeletalMeshGpuDynamicBufferProxy::~FSkeletalMeshGpuDynamicBufferProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 518 · prototype

```
FSkeletalMeshGpuDynamicBufferProxy::~FSkeletalMeshGpuDynamicBufferProxy()
```

Явное объявление · строки 518–518

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-364133"></a>

## FSkeletalMeshGpuDynamicBufferProxy::Initialise

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 520 · prototype

```
void FSkeletalMeshGpuDynamicBufferProxy::Initialise(const FReferenceSkeleton & RefSkel,const FSkeletalMeshLODRenderData & SkeletalMeshLODRenderData,uint32 InSamplingSocketCount)
```

[Разбор связанной реализации](symbols-0372.md#sym-371867)

<a id="sym-364134"></a>

## FSkeletalMeshGpuDynamicBufferProxy::InitRHI

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 522 · prototype

```
void FSkeletalMeshGpuDynamicBufferProxy::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0372.md#sym-371868)

<a id="sym-364135"></a>

## FSkeletalMeshGpuDynamicBufferProxy::ReleaseRHI

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 523 · prototype

```
void FSkeletalMeshGpuDynamicBufferProxy::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0372.md#sym-371869)

<a id="sym-364136"></a>

## FSkeletalMeshGpuDynamicBufferProxy::NewFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 525 · prototype

```
void FSkeletalMeshGpuDynamicBufferProxy::NewFrame(const FNDISkeletalMesh_InstanceData * InstanceData,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0372.md#sym-371870)

<a id="sym-364137"></a>

## FSkeletalMeshGpuDynamicBufferProxy::DoesBoneDataExist

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 527 · function

```
bool FSkeletalMeshGpuDynamicBufferProxy::DoesBoneDataExist() const
```

AST · строки 527–527

```
527 Возвращает bBoneGpuBufferValid
```

<a id="sym-364138"></a>

## FSkeletalMeshGpuDynamicBufferProxy::GetNumBones

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 529 · function

```
int32 FSkeletalMeshGpuDynamicBufferProxy::GetNumBones() const
```

AST · строки 529–529

```
529 Возвращает (int32)SamplingBoneCount
```

<a id="sym-364139"></a>

## FSkeletalMeshGpuDynamicBufferProxy::GetRWBufferBone

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 541 · function

```
FSkeletalBuffer & FSkeletalMeshGpuDynamicBufferProxy::GetRWBufferBone()
```

Границы Ctags · строки 541–541

```
541 Возвращает RWBufferBones[CurrentBoneBufferId % 2]
```

<a id="sym-364140"></a>

## FSkeletalMeshGpuDynamicBufferProxy::GetRWBufferPrevBone

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 542 · function

```
FSkeletalBuffer & FSkeletalMeshGpuDynamicBufferProxy::GetRWBufferPrevBone()
```

Границы Ctags · строки 542–542

```
542 Возвращает bPrevBoneGpuBufferValid ? RWBufferBones[(CurrentBoneBufferId + 1) % 2] : GetRWBufferBone()
```

<a id="sym-364141"></a>

## FSkeletalMeshGpuDynamicBufferProxy::GetSectionBufferNumElements

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 544 · function

```
uint32 FSkeletalMeshGpuDynamicBufferProxy::GetSectionBufferNumElements() const
```

AST · строки 544–544

```
544 Возвращает SectionBoneCount
```

<a id="sym-364142"></a>

## FSkeletalMeshGpuDynamicBufferProxy::GetSamplingBufferNumElements

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 545 · function

```
uint32 FSkeletalMeshGpuDynamicBufferProxy::GetSamplingBufferNumElements() const
```

AST · строки 545–545

```
545 Возвращает SamplingBoneCount + SamplingSocketCount
```

<a id="sym-364143"></a>

## FNDISkeletalMesh_InstanceData::FCachedSocketInfo::FCachedSocketInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 622 · function

```
FNDISkeletalMesh_InstanceData::FCachedSocketInfo::FCachedSocketInfo()
```

AST · строки 622–622

```
622 Инициализирует — : BoneIdx(INDEX_NONE)
622 Пустое тело функции.
```

<a id="sym-364144"></a>

## FNDISkeletalMesh_InstanceData::ResetRequired

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 671 · prototype

```
bool FNDISkeletalMesh_InstanceData::ResetRequired(UNiagaraDataInterfaceSkeletalMesh * Interface,FNiagaraSystemInstance * SystemInstance) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371881)

<a id="sym-364145"></a>

## FNDISkeletalMesh_InstanceData::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 673 · prototype

```
bool FNDISkeletalMesh_InstanceData::Init(UNiagaraDataInterfaceSkeletalMesh * Interface,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371880)

<a id="sym-364146"></a>

## FNDISkeletalMesh_InstanceData::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 674 · prototype

```
bool FNDISkeletalMesh_InstanceData::Tick(UNiagaraDataInterfaceSkeletalMesh * Interface,FNiagaraSystemInstance * SystemInstance,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371882)

<a id="sym-364147"></a>

## FNDISkeletalMesh_InstanceData::Release

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 675 · prototype

```
void FNDISkeletalMesh_InstanceData::Release()
```

[Разбор связанной реализации](symbols-0372.md#sym-371886)

<a id="sym-364148"></a>

## FNDISkeletalMesh_InstanceData::GetLODIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 677 · function

```
int32 FNDISkeletalMesh_InstanceData::GetLODIndex() const
```

AST · строки 677–677

```
677 Возвращает CachedLODIdx
```

<a id="sym-364149"></a>

## FNDISkeletalMesh_InstanceData::GetSkinWeights

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 679 · function

```
const FSkinWeightVertexBuffer * FNDISkeletalMesh_InstanceData::GetSkinWeights() const
```

AST · строки 679–687

```
681 Объявляет — USkinnedMeshComponent* SkinnedComponent = Cast<USkinnedMeshComponent>(WeakSceneComponent.Get());
682 Если (SkinnedComponent != nullptr && SkinnedComponent->GetSkinnedAsset() != nullptr)
684   Возвращает SkinnedComponent->GetSkinWeightBuffer(CachedLODIdx)
686 Возвращает CachedLODData ? &CachedLODData->SkinWeightVertexBuffer : nullptr
```

<a id="sym-364150"></a>

## FNDISkeletalMesh_InstanceData::CalculateComponentTransform

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 689 · prototype

```
FTransform FNDISkeletalMesh_InstanceData::CalculateComponentTransform(FNiagaraSystemInstance * SystemInstance) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371883)

<a id="sym-364151"></a>

## FNDISkeletalMesh_InstanceData::UpdateFilteredSocketTransforms

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 690 · prototype

```
void FNDISkeletalMesh_InstanceData::UpdateFilteredSocketTransforms()
```

[Разбор связанной реализации](symbols-0372.md#sym-371884)

<a id="sym-364152"></a>

## FNDISkeletalMesh_InstanceData::GetFilteredSocketsWriteBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 691 · function

```
TArray<FTransform3f> & FNDISkeletalMesh_InstanceData::GetFilteredSocketsWriteBuffer()
```

Возвращает результат индексирования FilteredSocketTransforms значением FilteredSocketTransformsIndex. Проверка допустимости индекса внутри оператора [] зависит от типа FilteredSocketTransforms.

Границы Ctags · строки 691–691

```
691 Возвращает FilteredSocketTransforms[FilteredSocketTransformsIndex]
```

<a id="sym-364153"></a>

## FNDISkeletalMesh_InstanceData::GetFilteredSocketsCurrBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 692 · function

```
const TArray<FTransform3f> & FNDISkeletalMesh_InstanceData::GetFilteredSocketsCurrBuffer() const
```

Возвращает результат индексирования FilteredSocketTransforms значением FilteredSocketTransformsIndex. Проверка допустимости индекса внутри оператора [] зависит от типа FilteredSocketTransforms.

Границы Ctags · строки 692–692

```
692 Возвращает FilteredSocketTransforms[FilteredSocketTransformsIndex]
```

<a id="sym-364154"></a>

## FNDISkeletalMesh_InstanceData::GetFilteredSocketsPrevBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 693 · function

```
const TArray<FTransform3f> & FNDISkeletalMesh_InstanceData::GetFilteredSocketsPrevBuffer() const
```

Границы Ctags · строки 693–693

```
693 Возвращает FilteredSocketTransforms[(FilteredSocketTransformsIndex + 1) % FilteredSocketTransforms.Num()]
```

<a id="sym-364155"></a>

## FNDISkeletalMesh_InstanceData::HasColorData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 695 · prototype

```
bool FNDISkeletalMesh_InstanceData::HasColorData()
```

[Разбор связанной реализации](symbols-0372.md#sym-371885)

<a id="sym-364156"></a>

## UNiagaraDataInterfaceSkeletalMesh::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 798 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371889)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-364157"></a>

## UNiagaraDataInterfaceSkeletalMesh::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 799 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::PostLoad()
```

[Разбор связанной реализации](symbols-0372.md#sym-371890)

<a id="sym-364158"></a>

## UNiagaraDataInterfaceSkeletalMesh::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 801 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0372.md#sym-371891)

<a id="sym-364159"></a>

## UNiagaraDataInterfaceSkeletalMesh::CanEditChange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 802 · prototype

```
bool UNiagaraDataInterfaceSkeletalMesh::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371892)

<a id="sym-364160"></a>

## UNiagaraDataInterfaceSkeletalMesh::CanBeInCluster

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 804 · function

```
bool UNiagaraDataInterfaceSkeletalMesh::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 804–804

```
804 Возвращает false
```

<a id="sym-364161"></a>

## UNiagaraDataInterfaceSkeletalMesh::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 809 · prototype

```
bool UNiagaraDataInterfaceSkeletalMesh::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371897)

Комментарий исходника

```
~ UNiagaraDataInterface interface
```

<a id="sym-364162"></a>

## UNiagaraDataInterfaceSkeletalMesh::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 810 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371898)

<a id="sym-364163"></a>

## UNiagaraDataInterfaceSkeletalMesh::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 811 · prototype

```
bool UNiagaraDataInterfaceSkeletalMesh::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371900)

<a id="sym-364164"></a>

## UNiagaraDataInterfaceSkeletalMesh::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 812 · function

```
int32 UNiagaraDataInterfaceSkeletalMesh::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDISkeletalMesh_InstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–812

```
812 Возвращает sizeof(FNDISkeletalMesh_InstanceData)
```

<a id="sym-364165"></a>

## UNiagaraDataInterfaceSkeletalMesh::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 813 · function

```
bool UNiagaraDataInterfaceSkeletalMesh::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 813–813

```
813 Возвращает true
```

<a id="sym-364166"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 815 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371894)

<a id="sym-364167"></a>

## UNiagaraDataInterfaceSkeletalMesh::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 816 · prototype

```
bool UNiagaraDataInterfaceSkeletalMesh::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371896)

<a id="sym-364168"></a>

## UNiagaraDataInterfaceSkeletalMesh::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 817 · function

```
bool UNiagaraDataInterfaceSkeletalMesh::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 817–817

```
817 Возвращает true
```

<a id="sym-364169"></a>

## UNiagaraDataInterfaceSkeletalMesh::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 819 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371901)

<a id="sym-364170"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 822 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFeedback(UNiagaraSystem * Asset,UNiagaraComponent * Component,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & Warnings,TArray<FNiagaraDataInterfaceFeedback> & Info)
```

[Разбор связанной реализации](symbols-0372.md#sym-371902)

<a id="sym-364171"></a>

## UNiagaraDataInterfaceSkeletalMesh::ValidateFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 824 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::ValidateFunction(const FNiagaraFunctionSignature & Function,TArray<FText> & OutValidationErrors)
```

[Разбор связанной реализации](symbols-0372.md#sym-371908)

<a id="sym-364172"></a>

## UNiagaraDataInterfaceSkeletalMesh::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 826 · function

```
bool UNiagaraDataInterfaceSkeletalMesh::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 826–826

```
826 Возвращает true
```

<a id="sym-364173"></a>

## UNiagaraDataInterfaceSkeletalMesh::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 827 · prototype

```
ETickingGroup UNiagaraDataInterfaceSkeletalMesh::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371925)

<a id="sym-364174"></a>

## UNiagaraDataInterfaceSkeletalMesh::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 830 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::ModifyCompilationEnvironment(EShaderPlatform ShaderPlatform,struct FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371910)

<a id="sym-364175"></a>

## UNiagaraDataInterfaceSkeletalMesh::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 833 · prototype

```
bool UNiagaraDataInterfaceSkeletalMesh::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371909)

<a id="sym-364176"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 834 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371911)

<a id="sym-364177"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 835 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371912)

<a id="sym-364178"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 836 · prototype

```
bool UNiagaraDataInterfaceSkeletalMesh::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371913)

<a id="sym-364179"></a>

## UNiagaraDataInterfaceSkeletalMesh::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 837 · prototype

```
bool UNiagaraDataInterfaceSkeletalMesh::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371914)

<a id="sym-364180"></a>

## UNiagaraDataInterfaceSkeletalMesh::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 839 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371915)

<a id="sym-364181"></a>

## UNiagaraDataInterfaceSkeletalMesh::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 840 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371916)

<a id="sym-364182"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetSkinnedMesh

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 844 · prototype

```
USkinnedAsset * UNiagaraDataInterfaceSkeletalMesh::GetSkinnedMesh(FNiagaraSystemInstance * SystemInstance,USceneComponent * AttachComponent,TWeakObjectPtr<USceneComponent> & SceneComponent,USkinnedMeshComponent * & FoundSkinnedComponent,FNDISkeletalMesh_InstanceData * InstData)
```

[Разбор связанной реализации](symbols-0372.md#sym-371875)

Комментарий исходника

```
This overload is for use when initializing per-instance data. It possibly uses the SystemInstance and instance data to initialize a user binding
```

<a id="sym-364183"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetSkinnedMesh

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 846 · prototype

```
USkinnedAsset * UNiagaraDataInterfaceSkeletalMesh::GetSkinnedMesh(UNiagaraComponent * Component)
```

[Разбор связанной реализации](symbols-0372.md#sym-371879)

Комментарий исходника

```
Finds the skeletal mesh based on settings of the DI and the hierarchy of the object provided
```

<a id="sym-364184"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetSourceComponent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 848 · function

```
USkinnedMeshComponent * UNiagaraDataInterfaceSkeletalMesh::GetSourceComponent() const
```

AST · строки 848–848

```
848 Возвращает SourceComponent
```

<a id="sym-364185"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetSourceActor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 849 · function

```
AActor * UNiagaraDataInterfaceSkeletalMesh::GetSourceActor() const
```

Возвращает результат SoftSourceActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–849

```
849 Возвращает SoftSourceActor.Get()
```

<a id="sym-364186"></a>

## UNiagaraDataInterfaceSkeletalMesh::CalculateLODIndexAndSamplingRegions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 851 · prototype

```
int32 UNiagaraDataInterfaceSkeletalMesh::CalculateLODIndexAndSamplingRegions(USkinnedAsset * SkinnedMesh,TArray<int32> & OutSamplingRegionIndices,bool & OutAllRegionsAreAreaWeighting) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371926)

<a id="sym-364187"></a>

## UNiagaraDataInterfaceSkeletalMesh::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 853 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371874)

<a id="sym-364188"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 857 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371893)

<a id="sym-364189"></a>

## UNiagaraDataInterfaceSkeletalMesh::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 860 · prototype

```
bool UNiagaraDataInterfaceSkeletalMesh::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371895)

<a id="sym-364190"></a>

## UNiagaraDataInterfaceSkeletalMesh::UnbindSourceDelegates

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 863 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::UnbindSourceDelegates()
```

[Разбор связанной реализации](symbols-0372.md#sym-371918)

Комментарий исходника

```
Bind/unbind delegates to release references to the source actor & component.
```

<a id="sym-364191"></a>

## UNiagaraDataInterfaceSkeletalMesh::BindSourceDelegates

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 864 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::BindSourceDelegates()
```

[Разбор связанной реализации](symbols-0372.md#sym-371917)

<a id="sym-364192"></a>

## UNiagaraDataInterfaceSkeletalMesh::OnSourceEndPlay

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 867 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::OnSourceEndPlay(AActor * InSource,EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0372.md#sym-371919)

<a id="sym-364193"></a>

## UNiagaraDataInterfaceSkeletalMesh::VMGetPreSkinnedLocalBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 871 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::VMGetPreSkinnedLocalBounds(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371927)

Комментарий исходника

```

Misc Functions
```

<a id="sym-364194"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleSamplingFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 878 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleSamplingFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369248)

<a id="sym-364195"></a>

## UNiagaraDataInterfaceSkeletalMesh::BindTriangleSamplingFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 880 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::BindTriangleSamplingFunction(const FVMExternalFunctionBindingInfo & BindingInfo,FNDISkeletalMesh_InstanceData * InstData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0370.md#sym-369249)

<a id="sym-364196"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 883 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369269)

<a id="sym-364197"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 886 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369277)

<a id="sym-364198"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriCoord

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 889 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::RandomTriCoord(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369258)

<a id="sym-364199"></a>

## UNiagaraDataInterfaceSkeletalMesh::IsValidTriCoord

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 892 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::IsValidTriCoord(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369259)

<a id="sym-364200"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 894 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369287)

<a id="sym-364201"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleIndices

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 895 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleIndices(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369288)

<a id="sym-364202"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordSkinnedData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 898 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordSkinnedData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369289)

<a id="sym-364203"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordSkinnedDataFallback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 901 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordSkinnedDataFallback(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369290)

<a id="sym-364204"></a>

## UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 904 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::VMGetSkinnedTriangleVertexData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369291)

<a id="sym-364205"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordColor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 906 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordColor(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369278)

<a id="sym-364206"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordColorFallback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 908 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordColorFallback(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369279)

<a id="sym-364207"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriCoordUV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 911 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriCoordUV(FVectorVMExternalFunctionContext & Context)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0370.md#sym-369280) · [вариант 2](symbols-0370.md#sym-369281)

<a id="sym-364208"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordAtUV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 914 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordAtUV(FVectorVMExternalFunctionContext & Context)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0370.md#sym-369282) · [вариант 2](symbols-0370.md#sym-369283)

<a id="sym-364209"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordInAabb

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 917 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleCoordInAabb(FVectorVMExternalFunctionContext & Context)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0370.md#sym-369284) · [вариант 2](symbols-0370.md#sym-369285)

<a id="sym-364210"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 921 · prototype

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomTriIndex(FNDIRandomHelper & RandHelper,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 InstanceIndex)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0370.md#sym-369251) · [вариант 2](symbols-0370.md#sym-369252) · [вариант 3](symbols-0370.md#sym-369253) · [вариант 4](symbols-0370.md#sym-369254) · [вариант 5](symbols-0370.md#sym-369255) · [вариант 6](symbols-0370.md#sym-369256) · [вариант 7](symbols-0370.md#sym-369257)

<a id="sym-364211"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomTriangle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 923 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::RandomTriangle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369260)

<a id="sym-364212"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetTriangleCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 924 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetTriangleCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369261)

<a id="sym-364213"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 927 · prototype

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0370.md#sym-369262) · [вариант 2](symbols-0370.md#sym-369263) · [вариант 3](symbols-0370.md#sym-369264) · [вариант 4](symbols-0370.md#sym-369265) · [вариант 5](symbols-0370.md#sym-369266) · [вариант 6](symbols-0370.md#sym-369267) · [вариант 7](symbols-0370.md#sym-369268)

<a id="sym-364214"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 930 · prototype

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredTriangleAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIdx)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0370.md#sym-369270) · [вариант 2](symbols-0370.md#sym-369271) · [вариант 3](symbols-0370.md#sym-369272) · [вариант 4](symbols-0370.md#sym-369273) · [вариант 5](symbols-0370.md#sym-369274) · [вариант 6](symbols-0370.md#sym-369275) · [вариант 7](symbols-0370.md#sym-369276)

<a id="sym-364215"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexSamplingFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 940 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexSamplingFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369305)

<a id="sym-364216"></a>

## UNiagaraDataInterfaceSkeletalMesh::BindVertexSamplingFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 942 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::BindVertexSamplingFunction(const FVMExternalFunctionBindingInfo & BindingInfo,FNDISkeletalMesh_InstanceData * InstData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0370.md#sym-369306)

<a id="sym-364217"></a>

## UNiagaraDataInterfaceSkeletalMesh::IsValidVertex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 944 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::IsValidVertex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369307)

<a id="sym-364218"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomVertex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 945 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::RandomVertex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369308)

<a id="sym-364219"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 946 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369309)

<a id="sym-364220"></a>

## UNiagaraDataInterfaceSkeletalMesh::IsValidFilteredVertex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 949 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::IsValidFilteredVertex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369315)

<a id="sym-364221"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 951 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369314)

<a id="sym-364222"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 953 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369320)

<a id="sym-364223"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 955 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369325)

<a id="sym-364224"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 958 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369331)

<a id="sym-364225"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexSkinnedData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 961 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexSkinnedData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369332)

<a id="sym-364226"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexColor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 963 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexColor(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369326)

<a id="sym-364227"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexColorFallback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 965 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexColorFallback(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369327)

<a id="sym-364228"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetVertexUV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 968 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetVertexUV(FVectorVMExternalFunctionContext & Context)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0370.md#sym-369328) · [вариант 2](symbols-0370.md#sym-369329)

<a id="sym-364229"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 972 · prototype

```
int32 UNiagaraDataInterfaceSkeletalMesh::RandomFilteredVertIndex(FNDIRandomHelper & RandHelper,int32 Instance,FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0370.md#sym-369310) · [вариант 2](symbols-0370.md#sym-369311) · [вариант 3](symbols-0370.md#sym-369312) · [вариант 4](symbols-0370.md#sym-369313)

<a id="sym-364230"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 975 · prototype

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexCount(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0370.md#sym-369316) · [вариант 2](symbols-0370.md#sym-369317) · [вариант 3](symbols-0370.md#sym-369318) · [вариант 4](symbols-0370.md#sym-369319)

<a id="sym-364231"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 978 · prototype

```
int32 UNiagaraDataInterfaceSkeletalMesh::GetFilteredVertexAt(FSkeletalMeshAccessorHelper & Accessor,FNDISkeletalMesh_InstanceData * InstData,int32 FilteredIdx)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0370.md#sym-369321) · [вариант 2](symbols-0370.md#sym-369322) · [вариант 3](symbols-0370.md#sym-369323) · [вариант 4](symbols-0370.md#sym-369324)

<a id="sym-364232"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetSkeletonSamplingFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 988 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetSkeletonSamplingFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369215)

<a id="sym-364233"></a>

## UNiagaraDataInterfaceSkeletalMesh::BindSkeletonSamplingFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 990 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::BindSkeletonSamplingFunction(const FVMExternalFunctionBindingInfo & BindingInfo,FNDISkeletalMesh_InstanceData * InstData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0370.md#sym-369216)

<a id="sym-364234"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetSkinnedBoneData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 993 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetSkinnedBoneData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369228)

<a id="sym-364235"></a>

## UNiagaraDataInterfaceSkeletalMesh::IsValidBone

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 995 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::IsValidBone(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369223)

<a id="sym-364236"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomBone

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 996 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::RandomBone(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369224)

<a id="sym-364237"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetBoneCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 997 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetBoneCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369225)

<a id="sym-364238"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetParentBone

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 998 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetParentBone(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369226)

<a id="sym-364239"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredBoneCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1000 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredBoneCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369217)

<a id="sym-364240"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredBoneAt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1001 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredBoneAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369218)

<a id="sym-364241"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredBone

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1002 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::RandomFilteredBone(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369219)

<a id="sym-364242"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetUnfilteredBoneCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1004 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetUnfilteredBoneCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369220)

<a id="sym-364243"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetUnfilteredBoneAt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1005 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetUnfilteredBoneAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369221)

<a id="sym-364244"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomUnfilteredBone

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1006 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::RandomUnfilteredBone(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369222)

<a id="sym-364245"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1008 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369229)

<a id="sym-364246"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketBoneAt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1009 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketBoneAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369230)

<a id="sym-364247"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketTransform

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1010 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketTransform(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369231)

<a id="sym-364248"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredSocket

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1011 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::RandomFilteredSocket(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369232)

<a id="sym-364249"></a>

## UNiagaraDataInterfaceSkeletalMesh::RandomFilteredSocketOrBone

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1013 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::RandomFilteredSocketOrBone(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369233)

<a id="sym-364250"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketOrBoneCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1014 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketOrBoneCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369234)

<a id="sym-364251"></a>

## UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketOrBoneBoneAt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1015 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::GetFilteredSocketOrBoneBoneAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369235)

<a id="sym-364252"></a>

## UNiagaraDataInterfaceSkeletalMesh::SetSourceComponentFromBlueprints

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1019 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::SetSourceComponentFromBlueprints(USkinnedMeshComponent * ComponentToUse)
```

[Разбор связанной реализации](symbols-0372.md#sym-371920)

<a id="sym-364253"></a>

## UNiagaraDataInterfaceSkeletalMesh::SetSamplingRegionsFromBlueprints

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1020 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::SetSamplingRegionsFromBlueprints(const TArray<FName> & InSamplingRegions)
```

[Разбор связанной реализации](symbols-0372.md#sym-371921)

<a id="sym-364254"></a>

## UNiagaraDataInterfaceSkeletalMesh::SetFilteredBonesFromBlueprints

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1021 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::SetFilteredBonesFromBlueprints(const TArray<FName> & InFilteredBones)
```

[Разбор связанной реализации](symbols-0372.md#sym-371922)

<a id="sym-364255"></a>

## UNiagaraDataInterfaceSkeletalMesh::SetFilteredSocketsFromBlueprints

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1022 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::SetFilteredSocketsFromBlueprints(const TArray<FName> & InFilteredSockets)
```

[Разбор связанной реализации](symbols-0372.md#sym-371923)

<a id="sym-364256"></a>

## UNiagaraDataInterfaceSkeletalMesh::SetWholeMeshLODFromBlueprints

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1023 · prototype

```
void UNiagaraDataInterfaceSkeletalMesh::SetWholeMeshLODFromBlueprints(int32 MeshLODLevel)
```

[Разбор связанной реализации](symbols-0372.md#sym-371924)

<a id="sym-364257"></a>

## FNiagaraDataInterfaceProxySkeletalMesh::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1133 · function

```
int32 FNiagaraDataInterfaceProxySkeletalMesh::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNiagaraDISkeletalMeshPassedDataToRT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1133–1136

```
1135 Возвращает sizeof(FNiagaraDISkeletalMeshPassedDataToRT)
```

<a id="sym-364258"></a>

## FNiagaraDataInterfaceProxySkeletalMesh::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSkeletalMesh.h, строка 1138 · prototype

```
void FNiagaraDataInterfaceProxySkeletalMesh::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371873)

<a id="sym-364259"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 41 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371986)

Комментарий исходника

```
UObject Interface
```

<a id="sym-364260"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 42 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::PostLoad()
```

[Разбор связанной реализации](symbols-0372.md#sym-371987)

<a id="sym-364261"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 43 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0372.md#sym-371988)

<a id="sym-364262"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 47 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371990)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-364263"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 48 · function

```
bool UNiagaraDataInterfaceSparseVolumeTexture::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 48–48

```
48 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-364264"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 50 · prototype

```
int32 UNiagaraDataInterfaceSparseVolumeTexture::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371991)

<a id="sym-364265"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 51 · prototype

```
bool UNiagaraDataInterfaceSparseVolumeTexture::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371992)

<a id="sym-364266"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 52 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371993)

<a id="sym-364267"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 54 · function

```
bool UNiagaraDataInterfaceSparseVolumeTexture::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-364268"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 55 · prototype

```
bool UNiagaraDataInterfaceSparseVolumeTexture::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371995)

<a id="sym-364269"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 58 · prototype

```
bool UNiagaraDataInterfaceSparseVolumeTexture::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371997)

<a id="sym-364270"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 62 · prototype

```
bool UNiagaraDataInterfaceSparseVolumeTexture::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371998)

<a id="sym-364271"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 63 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371999)

<a id="sym-364272"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 64 · prototype

```
bool UNiagaraDataInterfaceSparseVolumeTexture::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-372000)

<a id="sym-364273"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 65 · prototype

```
bool UNiagaraDataInterfaceSparseVolumeTexture::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0373.md#sym-372001)

<a id="sym-364274"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 67 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372002)

<a id="sym-364275"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 68 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372003)

<a id="sym-364276"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::VMGetTextureDimensions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 70 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::VMGetTextureDimensions(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372004)

<a id="sym-364277"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::VMGetNumMipLevels

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 71 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::VMGetNumMipLevels(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372005)

<a id="sym-364278"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::VMRequestSparseVolumeTextureFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 72 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::VMRequestSparseVolumeTextureFrame(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372006)

<a id="sym-364279"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::VMGetNumFrames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 73 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::VMGetNumFrames(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372007)

<a id="sym-364280"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::SetTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 75 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::SetTexture(USparseVolumeTexture * InSparseVolumeTexture)
```

[Разбор связанной реализации](symbols-0373.md#sym-372008)

<a id="sym-364281"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 79 · prototype

```
void UNiagaraDataInterfaceSparseVolumeTexture::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371989)

<a id="sym-364282"></a>

## UNiagaraDataInterfaceSparseVolumeTexture::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSparseVolumeTexture.h, строка 81 · prototype

```
bool UNiagaraDataInterfaceSparseVolumeTexture::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372009)

<a id="sym-364283"></a>

## FNDISpline_InstanceData_RenderThread::~FNDISpline_InstanceData_RenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 35 · function

```
FNDISpline_InstanceData_RenderThread::~FNDISpline_InstanceData_RenderThread()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Reset()
```

<a id="sym-364284"></a>

## FNDISpline_InstanceData_RenderThread::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 57 · prototype

```
void FNDISpline_InstanceData_RenderThread::Reset()
```

[Разбор связанной реализации](symbols-0373.md#sym-372010)

<a id="sym-364285"></a>

## FNiagaraDataInterfaceProxySpline::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 63 · function

```
void FNiagaraDataInterfaceProxySpline::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-364286"></a>

## FNiagaraDataInterfaceProxySpline::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 64 · function

```
int32 FNiagaraDataInterfaceProxySpline::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 64–64

```
64 Возвращает 0
```

<a id="sym-364287"></a>

## FNiagaraDataInterfaceSplineLUT::BuildLUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 92 · prototype

```
void FNiagaraDataInterfaceSplineLUT::BuildLUT(const FSplineCurves & SplineCurves,int32 NumSteps)
```

[Разбор связанной реализации](symbols-0373.md#sym-372045)

<a id="sym-364288"></a>

## FNiagaraDataInterfaceSplineLUT::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 93 · prototype

```
void FNiagaraDataInterfaceSplineLUT::Reset()
```

[Разбор связанной реализации](symbols-0373.md#sym-372046)

<a id="sym-364289"></a>

## FNiagaraDataInterfaceSplineLUT::FindNeighborKeys

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 95 · prototype

```
void FNiagaraDataInterfaceSplineLUT::FindNeighborKeys(float InDistance,int32 & PrevKey,int32 & NextKey,float & Alpha) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372047)

<a id="sym-364290"></a>

## FNDISpline_InstanceData::GetSplineLength

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 126 · prototype

```
float FNDISpline_InstanceData::GetSplineLength() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372048) · [вариант 2](symbols-0373.md#sym-372049)

<a id="sym-364291"></a>

## FNDISpline_InstanceData::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 128 · prototype

```
bool FNDISpline_InstanceData::IsValid() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372050)

<a id="sym-364292"></a>

## FNDISpline_InstanceData::GetLocationAtDistanceAlongSpline

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 134 · prototype

```
FVector FNDISpline_InstanceData::GetLocationAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372051)

<a id="sym-364293"></a>

## FNDISpline_InstanceData::GetQuaternionAtDistanceAlongSpline

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 136 · prototype

```
FQuat FNDISpline_InstanceData::GetQuaternionAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372052)

<a id="sym-364294"></a>

## FNDISpline_InstanceData::GetDirectionAtDistanceAlongSpline

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 138 · prototype

```
FVector FNDISpline_InstanceData::GetDirectionAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372068)

<a id="sym-364295"></a>

## FNDISpline_InstanceData::GetTangentAtDistanceAlongSpline

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 140 · prototype

```
FVector FNDISpline_InstanceData::GetTangentAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372067)

<a id="sym-364296"></a>

## FNDISpline_InstanceData::GetUpVectorAtDistanceAlongSpline

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 142 · prototype

```
FVector FNDISpline_InstanceData::GetUpVectorAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372053)

<a id="sym-364297"></a>

## FNDISpline_InstanceData::GetRightVectorAtDistanceAlongSpline

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 144 · prototype

```
FVector FNDISpline_InstanceData::GetRightVectorAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372054)

<a id="sym-364298"></a>

## FNDISpline_InstanceData::GetFinalKeyTime

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 147 · prototype

```
float FNDISpline_InstanceData::GetFinalKeyTime() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372069) · [вариант 2](symbols-0373.md#sym-372070)

<a id="sym-364299"></a>

## FNDISpline_InstanceData::FindInputKeyClosestToWorldLocation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 150 · prototype

```
float FNDISpline_InstanceData::FindInputKeyClosestToWorldLocation(const FVector & WorldLocation) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372071)

<a id="sym-364300"></a>

## FNDISpline_InstanceData::ConvertDistanceToKey

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 154 · prototype

```
float FNDISpline_InstanceData::ConvertDistanceToKey(float InDistance) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372055) · [вариант 2](symbols-0373.md#sym-372056)

<a id="sym-364301"></a>

## FNDISpline_InstanceData::EvaluatePosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 157 · prototype

```
FVector FNDISpline_InstanceData::EvaluatePosition(float InKey) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372057) · [вариант 2](symbols-0373.md#sym-372058)

<a id="sym-364302"></a>

## FNDISpline_InstanceData::EvaluateScale

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 160 · prototype

```
FVector FNDISpline_InstanceData::EvaluateScale(float InKey) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372059) · [вариант 2](symbols-0373.md#sym-372060)

<a id="sym-364303"></a>

## FNDISpline_InstanceData::EvaluateRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 163 · prototype

```
FQuat FNDISpline_InstanceData::EvaluateRotation(float InKey) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372061) · [вариант 2](symbols-0373.md#sym-372062)

<a id="sym-364304"></a>

## FNDISpline_InstanceData::EvaluateFindNearestPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 166 · prototype

```
float FNDISpline_InstanceData::EvaluateFindNearestPosition(FVector InPosition) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372065) · [вариант 2](symbols-0373.md#sym-372066)

<a id="sym-364305"></a>

## FNDISpline_InstanceData::EvaluateDerivativePosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 169 · prototype

```
FVector FNDISpline_InstanceData::EvaluateDerivativePosition(float InKey) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372063) · [вариант 2](symbols-0373.md#sym-372064)

<a id="sym-364306"></a>

## UNiagaraDataInterfaceSpline::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 204 · prototype

```
void UNiagaraDataInterfaceSpline::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372013)

Комментарий исходника

```
UObject Interface
```

<a id="sym-364307"></a>

## UNiagaraDataInterfaceSpline::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 205 · prototype

```
void UNiagaraDataInterfaceSpline::PostLoad()
```

[Разбор связанной реализации](symbols-0373.md#sym-372014)

<a id="sym-364308"></a>

## UNiagaraDataInterfaceSpline::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 209 · prototype

```
bool UNiagaraDataInterfaceSpline::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372039)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-364309"></a>

## UNiagaraDataInterfaceSpline::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 210 · prototype

```
void UNiagaraDataInterfaceSpline::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372040)

<a id="sym-364310"></a>

## UNiagaraDataInterfaceSpline::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 211 · prototype

```
bool UNiagaraDataInterfaceSpline::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0373.md#sym-372043)

<a id="sym-364311"></a>

## UNiagaraDataInterfaceSpline::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 212 · prototype

```
int32 UNiagaraDataInterfaceSpline::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372038)

<a id="sym-364312"></a>

## UNiagaraDataInterfaceSpline::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 213 · prototype

```
void UNiagaraDataInterfaceSpline::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0373.md#sym-372024)

<a id="sym-364313"></a>

## UNiagaraDataInterfaceSpline::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 214 · prototype

```
bool UNiagaraDataInterfaceSpline::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372033)

<a id="sym-364314"></a>

## UNiagaraDataInterfaceSpline::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 215 · function

```
bool UNiagaraDataInterfaceSpline::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 215–215

```
215 Возвращает true
```

<a id="sym-364315"></a>

## UNiagaraDataInterfaceSpline::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 216 · function

```
bool UNiagaraDataInterfaceSpline::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–216

```
216 Возвращает true
```

<a id="sym-364316"></a>

## UNiagaraDataInterfaceSpline::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 218 · prototype

```
void UNiagaraDataInterfaceSpline::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372034)

<a id="sym-364317"></a>

## UNiagaraDataInterfaceSpline::ResolveSplineComponent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 222 · prototype

```
USplineComponent * UNiagaraDataInterfaceSpline::ResolveSplineComponent(FNiagaraSystemInstance * SystemInstance,FNDISpline_InstanceData * InstanceData) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372042)

<a id="sym-364318"></a>

## UNiagaraDataInterfaceSpline::SampleSplinePositionByUnitDistance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 225 · prototype

```
void UNiagaraDataInterfaceSpline::SampleSplinePositionByUnitDistance(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372072)

<a id="sym-364319"></a>

## UNiagaraDataInterfaceSpline::SampleSplineRotationByUnitDistance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 227 · prototype

```
void UNiagaraDataInterfaceSpline::SampleSplineRotationByUnitDistance(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372073)

<a id="sym-364320"></a>

## UNiagaraDataInterfaceSpline::SampleSplineUpVectorByUnitDistance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 229 · prototype

```
void UNiagaraDataInterfaceSpline::SampleSplineUpVectorByUnitDistance(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372074)

<a id="sym-364321"></a>

## UNiagaraDataInterfaceSpline::SampleSplineRightVectorByUnitDistance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 231 · prototype

```
void UNiagaraDataInterfaceSpline::SampleSplineRightVectorByUnitDistance(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372075)

<a id="sym-364322"></a>

## UNiagaraDataInterfaceSpline::SampleSplineDirectionByUnitDistance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 233 · prototype

```
void UNiagaraDataInterfaceSpline::SampleSplineDirectionByUnitDistance(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372077)

<a id="sym-364323"></a>

## UNiagaraDataInterfaceSpline::SampleSplineTangentByUnitDistance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 235 · prototype

```
void UNiagaraDataInterfaceSpline::SampleSplineTangentByUnitDistance(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372076)

<a id="sym-364324"></a>

## UNiagaraDataInterfaceSpline::FindClosestUnitDistanceFromPositionWS

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 237 · prototype

```
void UNiagaraDataInterfaceSpline::FindClosestUnitDistanceFromPositionWS(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372079)

<a id="sym-364325"></a>

## UNiagaraDataInterfaceSpline::GetLocalToWorld

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 239 · prototype

```
void UNiagaraDataInterfaceSpline::GetLocalToWorld(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372080)

<a id="sym-364326"></a>

## UNiagaraDataInterfaceSpline::GetLocalToWorldInverseTransposed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 240 · prototype

```
void UNiagaraDataInterfaceSpline::GetLocalToWorldInverseTransposed(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372081)

<a id="sym-364327"></a>

## UNiagaraDataInterfaceSpline::VMGetSplineLength

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 242 · prototype

```
void UNiagaraDataInterfaceSpline::VMGetSplineLength(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372082)

<a id="sym-364328"></a>

## UNiagaraDataInterfaceSpline::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 244 · function

```
int32 UNiagaraDataInterfaceSpline::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 244–247

```
246 Возвращает 0
```

<a id="sym-364329"></a>

## UNiagaraDataInterfaceSpline::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 251 · prototype

```
void UNiagaraDataInterfaceSpline::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372015)

<a id="sym-364330"></a>

## UNiagaraDataInterfaceSpline::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 253 · prototype

```
bool UNiagaraDataInterfaceSpline::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372025)

<a id="sym-364331"></a>

## UNiagaraDataInterfaceSpline::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 256 · prototype

```
bool UNiagaraDataInterfaceSpline::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0373.md#sym-372026)

<a id="sym-364332"></a>

## UNiagaraDataInterfaceSpline::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 257 · prototype

```
void UNiagaraDataInterfaceSpline::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372027)

<a id="sym-364333"></a>

## UNiagaraDataInterfaceSpline::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 258 · prototype

```
void UNiagaraDataInterfaceSpline::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372028)

<a id="sym-364334"></a>

## UNiagaraDataInterfaceSpline::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 260 · prototype

```
bool UNiagaraDataInterfaceSpline::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372029)

<a id="sym-364335"></a>

## UNiagaraDataInterfaceSpline::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 262 · prototype

```
bool UNiagaraDataInterfaceSpline::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372030)

<a id="sym-364336"></a>

## UNiagaraDataInterfaceSpline::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 264 · prototype

```
void UNiagaraDataInterfaceSpline::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372031)

<a id="sym-364337"></a>

## UNiagaraDataInterfaceSpline::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 265 · prototype

```
void UNiagaraDataInterfaceSpline::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372032)

<a id="sym-364338"></a>

## UNiagaraDataInterfaceSpline::WriteTransform

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpline.h, строка 269 · prototype

```
void UNiagaraDataInterfaceSpline::WriteTransform(const FMatrix44f & ToWrite,FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372078)

<a id="sym-364339"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::GetSpriteRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 19 · function

```
UNiagaraSpriteRendererProperties * UNiagaraDataInterfaceSpriteRendererInfo::GetSpriteRenderer() const
```

AST · строки 19–19

```
19 Возвращает SpriteRenderer
```

<a id="sym-364340"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 22 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372088)

Комментарий исходника

```
UObject Interface
```

<a id="sym-364341"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 23 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::PostLoad()
```

[Разбор связанной реализации](symbols-0373.md#sym-372089)

<a id="sym-364342"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 24 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::BeginDestroy()
```

[Разбор связанной реализации](symbols-0373.md#sym-372090)

<a id="sym-364343"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 26 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0373.md#sym-372091)

<a id="sym-364344"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 27 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0373.md#sym-372092)

<a id="sym-364345"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::OnSpriteRendererChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 31 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::OnSpriteRendererChanged(UNiagaraSpriteRendererProperties * NewSpriteRenderer)
```

[Разбор связанной реализации](symbols-0373.md#sym-372093)

<a id="sym-364346"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 34 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0373.md#sym-372096)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-364347"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 35 · prototype

```
bool UNiagaraDataInterfaceSpriteRendererInfo::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372097)

<a id="sym-364348"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 37 · prototype

```
bool UNiagaraDataInterfaceSpriteRendererInfo::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372098)

<a id="sym-364349"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 38 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372099)

<a id="sym-364350"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 39 · prototype

```
bool UNiagaraDataInterfaceSpriteRendererInfo::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372100)

<a id="sym-364351"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 41 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372101)

<a id="sym-364352"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 42 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372102)

<a id="sym-364353"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 44 · function

```
bool UNiagaraDataInterfaceSpriteRendererInfo::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-364354"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 46 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

[Разбор связанной реализации](symbols-0373.md#sym-372103)

<a id="sym-364355"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 52 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372095)

<a id="sym-364356"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 54 · prototype

```
bool UNiagaraDataInterfaceSpriteRendererInfo::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372106)

<a id="sym-364357"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::PushToRenderThreadImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 55 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::PushToRenderThreadImpl()
```

[Разбор связанной реализации](symbols-0373.md#sym-372107)

<a id="sym-364358"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::VMIsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 57 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::VMIsValid(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372108)

<a id="sym-364359"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::VMGetSourceMode

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 58 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::VMGetSourceMode(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372109)

<a id="sym-364360"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::VMGetAlignment

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 59 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::VMGetAlignment(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372110)

<a id="sym-364361"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::VMGetFacingMode

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 60 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::VMGetFacingMode(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372111)

<a id="sym-364362"></a>

## UNiagaraDataInterfaceSpriteRendererInfo::VMGetSubUVDetails

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceSpriteRendererInfo.h, строка 61 · prototype

```
void UNiagaraDataInterfaceSpriteRendererInfo::VMGetSubUVDetails(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372112)

<a id="sym-364363"></a>

## UNiagaraDataInterfaceTexture::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 31 · prototype

```
void UNiagaraDataInterfaceTexture::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372139)

Комментарий исходника

```
UObject Interface
```

<a id="sym-364364"></a>

## UNiagaraDataInterfaceTexture::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 32 · prototype

```
void UNiagaraDataInterfaceTexture::PostLoad()
```

[Разбор связанной реализации](symbols-0373.md#sym-372140)

<a id="sym-364365"></a>

## UNiagaraDataInterfaceTexture::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 33 · prototype

```
void UNiagaraDataInterfaceTexture::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0373.md#sym-372141)

<a id="sym-364366"></a>

## UNiagaraDataInterfaceTexture::CanBeInCluster

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 34 · function

```
bool UNiagaraDataInterfaceTexture::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-364367"></a>

## UNiagaraDataInterfaceTexture::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 38 · prototype

```
void UNiagaraDataInterfaceTexture::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0373.md#sym-372145)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-364368"></a>

## UNiagaraDataInterfaceTexture::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 39 · function

```
bool UNiagaraDataInterfaceTexture::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 39–39

```
39 Возвращает Target==ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-364369"></a>

## UNiagaraDataInterfaceTexture::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 41 · prototype

```
int32 UNiagaraDataInterfaceTexture::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372146)

<a id="sym-364370"></a>

## UNiagaraDataInterfaceTexture::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 42 · prototype

```
bool UNiagaraDataInterfaceTexture::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372147)

<a id="sym-364371"></a>

## UNiagaraDataInterfaceTexture::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 43 · prototype

```
void UNiagaraDataInterfaceTexture::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372148)

<a id="sym-364372"></a>

## UNiagaraDataInterfaceTexture::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 45 · function

```
bool UNiagaraDataInterfaceTexture::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-364373"></a>

## UNiagaraDataInterfaceTexture::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 46 · prototype

```
bool UNiagaraDataInterfaceTexture::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0373.md#sym-372150)

<a id="sym-364374"></a>

## UNiagaraDataInterfaceTexture::VMSampleTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 49 · prototype

```
void UNiagaraDataInterfaceTexture::VMSampleTexture(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372152)

<a id="sym-364375"></a>

## UNiagaraDataInterfaceTexture::VMSamplePseudoVolumeTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 50 · prototype

```
void UNiagaraDataInterfaceTexture::VMSamplePseudoVolumeTexture(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372153)

<a id="sym-364376"></a>

## UNiagaraDataInterfaceTexture::VMGetTextureDimensions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 51 · prototype

```
void UNiagaraDataInterfaceTexture::VMGetTextureDimensions(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372154)

<a id="sym-364377"></a>

## UNiagaraDataInterfaceTexture::VMGetNumMipLevels

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 52 · prototype

```
void UNiagaraDataInterfaceTexture::VMGetNumMipLevels(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372155)

<a id="sym-364378"></a>

## UNiagaraDataInterfaceTexture::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 54 · prototype

```
bool UNiagaraDataInterfaceTexture::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372143)

<a id="sym-364379"></a>

## UNiagaraDataInterfaceTexture::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 58 · prototype

```
bool UNiagaraDataInterfaceTexture::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372156)

<a id="sym-364380"></a>

## UNiagaraDataInterfaceTexture::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 59 · prototype

```
void UNiagaraDataInterfaceTexture::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372157)

<a id="sym-364381"></a>

## UNiagaraDataInterfaceTexture::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 60 · prototype

```
bool UNiagaraDataInterfaceTexture::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372158)

<a id="sym-364382"></a>

## UNiagaraDataInterfaceTexture::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 61 · prototype

```
bool UNiagaraDataInterfaceTexture::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0373.md#sym-372159)

<a id="sym-364383"></a>

## UNiagaraDataInterfaceTexture::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 63 · prototype

```
void UNiagaraDataInterfaceTexture::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372160)

<a id="sym-364384"></a>

## UNiagaraDataInterfaceTexture::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 64 · prototype

```
void UNiagaraDataInterfaceTexture::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372161)

<a id="sym-364385"></a>

## UNiagaraDataInterfaceTexture::SetTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 66 · prototype

```
void UNiagaraDataInterfaceTexture::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0373.md#sym-372162)

<a id="sym-364386"></a>

## UNiagaraDataInterfaceTexture::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 70 · prototype

```
void UNiagaraDataInterfaceTexture::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372144)

<a id="sym-364387"></a>

## UNiagaraDataInterfaceTexture::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceTexture.h, строка 72 · prototype

```
bool UNiagaraDataInterfaceTexture::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372142)

<a id="sym-364388"></a>

## UNiagaraDataInterfaceVector2DCurve::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 41 · prototype

```
void UNiagaraDataInterfaceVector2DCurve::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372164)

Комментарий исходника

```
UObject Interface
```

<a id="sym-364389"></a>

## UNiagaraDataInterfaceVector2DCurve::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 42 · prototype

```
void UNiagaraDataInterfaceVector2DCurve::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0373.md#sym-372165)

<a id="sym-364390"></a>

## UNiagaraDataInterfaceVector2DCurve::UpdateTimeRanges

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 45 · prototype

```
void UNiagaraDataInterfaceVector2DCurve::UpdateTimeRanges()
```

[Разбор связанной реализации](symbols-0373.md#sym-372166)

<a id="sym-364391"></a>

## UNiagaraDataInterfaceVector2DCurve::BuildLUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 46 · prototype

```
TArray<float> UNiagaraDataInterfaceVector2DCurve::BuildLUT(int32 NumEntries) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372167)

<a id="sym-364392"></a>

## UNiagaraDataInterfaceVector2DCurve::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 48 · prototype

```
bool UNiagaraDataInterfaceVector2DCurve::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372169)

<a id="sym-364393"></a>

## UNiagaraDataInterfaceVector2DCurve::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 50 · prototype

```
void UNiagaraDataInterfaceVector2DCurve::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0373.md#sym-372174)

<a id="sym-364394"></a>

## UNiagaraDataInterfaceVector2DCurve::SampleCurve

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 53 · prototype

```
void UNiagaraDataInterfaceVector2DCurve::SampleCurve(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372177)

<a id="sym-364395"></a>

## UNiagaraDataInterfaceVector2DCurve::GetCurveData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 56 · prototype

```
void UNiagaraDataInterfaceVector2DCurve::GetCurveData(TArray<FCurveData> & OutCurveData)
```

[Разбор связанной реализации](symbols-0373.md#sym-372170)

Комментарий исходника

```
~ UNiagaraDataInterfaceCurveBase interface
```

<a id="sym-364396"></a>

## UNiagaraDataInterfaceVector2DCurve::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 59 · prototype

```
bool UNiagaraDataInterfaceVector2DCurve::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372172)

<a id="sym-364397"></a>

## UNiagaraDataInterfaceVector2DCurve::GetCurveNumElems

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 62 · function

```
int32 UNiagaraDataInterfaceVector2DCurve::GetCurveNumElems() const
```

AST · строки 62–62

```
62 Возвращает CurveLUTNumElems
```

<a id="sym-364398"></a>

## UNiagaraDataInterfaceVector2DCurve::GetCurveSampleFunctionName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 64 · function

```
FName UNiagaraDataInterfaceVector2DCurve::GetCurveSampleFunctionName() const
```

AST · строки 64–64

```
64 Возвращает SampleCurveName
```

<a id="sym-364399"></a>

## UNiagaraDataInterfaceVector2DCurve::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 69 · prototype

```
void UNiagaraDataInterfaceVector2DCurve::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372171)

<a id="sym-364400"></a>

## UNiagaraDataInterfaceVector2DCurve::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 71 · prototype

```
bool UNiagaraDataInterfaceVector2DCurve::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372168)

<a id="sym-364401"></a>

## UNiagaraDataInterfaceVector2DCurve::SampleCurveInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector2DCurve.h, строка 75 · prototype

```
FVector2f UNiagaraDataInterfaceVector2DCurve::SampleCurveInternal(float X)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372175) · [вариант 2](symbols-0373.md#sym-372176)

<a id="sym-364402"></a>

## UNiagaraDataInterfaceVector4Curve::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 56 · prototype

```
void UNiagaraDataInterfaceVector4Curve::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372179)

Комментарий исходника

```
UObject Interface
```

<a id="sym-364403"></a>

## UNiagaraDataInterfaceVector4Curve::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 57 · prototype

```
void UNiagaraDataInterfaceVector4Curve::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0373.md#sym-372180)

<a id="sym-364404"></a>

## UNiagaraDataInterfaceVector4Curve::UpdateTimeRanges

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 60 · prototype

```
void UNiagaraDataInterfaceVector4Curve::UpdateTimeRanges()
```

[Разбор связанной реализации](symbols-0373.md#sym-372181)

<a id="sym-364405"></a>

## UNiagaraDataInterfaceVector4Curve::BuildLUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 61 · prototype

```
TArray<float> UNiagaraDataInterfaceVector4Curve::BuildLUT(int32 NumEntries) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372182)

<a id="sym-364406"></a>

## UNiagaraDataInterfaceVector4Curve::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 63 · prototype

```
void UNiagaraDataInterfaceVector4Curve::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0373.md#sym-372189)

<a id="sym-364407"></a>

## UNiagaraDataInterfaceVector4Curve::SampleCurve

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 66 · prototype

```
void UNiagaraDataInterfaceVector4Curve::SampleCurve(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372192)

<a id="sym-364408"></a>

## UNiagaraDataInterfaceVector4Curve::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 68 · prototype

```
bool UNiagaraDataInterfaceVector4Curve::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372184)

<a id="sym-364409"></a>

## UNiagaraDataInterfaceVector4Curve::GetCurveData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 71 · prototype

```
void UNiagaraDataInterfaceVector4Curve::GetCurveData(TArray<FCurveData> & OutCurveData)
```

[Разбор связанной реализации](symbols-0373.md#sym-372185)

Комментарий исходника

```
~ UNiagaraDataInterfaceCurveBase interface
```

<a id="sym-364410"></a>

## UNiagaraDataInterfaceVector4Curve::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 73 · prototype

```
bool UNiagaraDataInterfaceVector4Curve::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372187)

<a id="sym-364411"></a>

## UNiagaraDataInterfaceVector4Curve::GetCurveNumElems

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 76 · function

```
int32 UNiagaraDataInterfaceVector4Curve::GetCurveNumElems() const
```

AST · строки 76–76

```
76 Возвращает CurveLUTNumElems
```

<a id="sym-364412"></a>

## UNiagaraDataInterfaceVector4Curve::GetCurveSampleFunctionName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 78 · function

```
FName UNiagaraDataInterfaceVector4Curve::GetCurveSampleFunctionName() const
```

AST · строки 78–78

```
78 Возвращает SampleCurveName
```

<a id="sym-364413"></a>

## UNiagaraDataInterfaceVector4Curve::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 83 · prototype

```
void UNiagaraDataInterfaceVector4Curve::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372186)

<a id="sym-364414"></a>

## UNiagaraDataInterfaceVector4Curve::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 85 · prototype

```
bool UNiagaraDataInterfaceVector4Curve::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372183)

<a id="sym-364415"></a>

## UNiagaraDataInterfaceVector4Curve::SampleCurveInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVector4Curve.h, строка 89 · prototype

```
FVector4f UNiagaraDataInterfaceVector4Curve::SampleCurveInternal(float X)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372190) · [вариант 2](symbols-0373.md#sym-372191)

<a id="sym-364416"></a>

## UNiagaraDataInterfaceVectorCurve::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 51 · prototype

```
void UNiagaraDataInterfaceVectorCurve::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372194)

Комментарий исходника

```
UObject Interface
```

<a id="sym-364417"></a>

## UNiagaraDataInterfaceVectorCurve::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 52 · prototype

```
void UNiagaraDataInterfaceVectorCurve::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0373.md#sym-372195)

<a id="sym-364418"></a>

## UNiagaraDataInterfaceVectorCurve::UpdateTimeRanges

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 55 · prototype

```
void UNiagaraDataInterfaceVectorCurve::UpdateTimeRanges()
```

[Разбор связанной реализации](symbols-0373.md#sym-372196)

<a id="sym-364419"></a>

## UNiagaraDataInterfaceVectorCurve::BuildLUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 56 · prototype

```
TArray<float> UNiagaraDataInterfaceVectorCurve::BuildLUT(int32 NumEntries) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372197)

<a id="sym-364420"></a>

## UNiagaraDataInterfaceVectorCurve::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 58 · prototype

```
void UNiagaraDataInterfaceVectorCurve::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0373.md#sym-372205)

<a id="sym-364421"></a>

## UNiagaraDataInterfaceVectorCurve::SampleCurve

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 61 · prototype

```
void UNiagaraDataInterfaceVectorCurve::SampleCurve(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372208)

<a id="sym-364422"></a>

## UNiagaraDataInterfaceVectorCurve::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 63 · prototype

```
bool UNiagaraDataInterfaceVectorCurve::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372199)

<a id="sym-364423"></a>

## UNiagaraDataInterfaceVectorCurve::GetCurveData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 66 · prototype

```
void UNiagaraDataInterfaceVectorCurve::GetCurveData(TArray<FCurveData> & OutCurveData)
```

[Разбор связанной реализации](symbols-0373.md#sym-372200)

Комментарий исходника

```
~ UNiagaraDataInterfaceCurveBase interface
```

<a id="sym-364424"></a>

## UNiagaraDataInterfaceVectorCurve::GetCurveNumElems

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 68 · function

```
int32 UNiagaraDataInterfaceVectorCurve::GetCurveNumElems() const
```

AST · строки 68–68

```
68 Возвращает CurveLUTNumElems
```

<a id="sym-364425"></a>

## UNiagaraDataInterfaceVectorCurve::GetCurveSampleFunctionName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 70 · function

```
FName UNiagaraDataInterfaceVectorCurve::GetCurveSampleFunctionName() const
```

AST · строки 70–70

```
70 Возвращает SampleCurveName
```

<a id="sym-364426"></a>

## UNiagaraDataInterfaceVectorCurve::SyncCurvesToAsset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 74 · prototype

```
void UNiagaraDataInterfaceVectorCurve::SyncCurvesToAsset()
```

[Разбор связанной реализации](symbols-0373.md#sym-372202)

<a id="sym-364427"></a>

## UNiagaraDataInterfaceVectorCurve::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 75 · prototype

```
bool UNiagaraDataInterfaceVectorCurve::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372203)

<a id="sym-364428"></a>

## UNiagaraDataInterfaceVectorCurve::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 80 · prototype

```
void UNiagaraDataInterfaceVectorCurve::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372201)

<a id="sym-364429"></a>

## UNiagaraDataInterfaceVectorCurve::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 82 · prototype

```
bool UNiagaraDataInterfaceVectorCurve::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372198)

<a id="sym-364430"></a>

## UNiagaraDataInterfaceVectorCurve::SampleCurveInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorCurve.h, строка 86 · prototype

```
FVector3f UNiagaraDataInterfaceVectorCurve::SampleCurveInternal(float X)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0373.md#sym-372206) · [вариант 2](symbols-0373.md#sym-372207)

<a id="sym-364431"></a>

## UNiagaraDataInterfaceVectorField::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 16 · prototype

```
FShaderParameters, UNiagaraDataInterfaceVectorField::SHADER_PARAMETER(FVector3f,TilingAxes)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-364432"></a>

## UNiagaraDataInterfaceVectorField::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 38 · prototype

```
void UNiagaraDataInterfaceVectorField::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372213)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-364433"></a>

## UNiagaraDataInterfaceVectorField::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 39 · prototype

```
void UNiagaraDataInterfaceVectorField::PostLoad()
```

[Разбор связанной реализации](symbols-0373.md#sym-372212)

<a id="sym-364434"></a>

## UNiagaraDataInterfaceVectorField::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 41 · prototype

```
void UNiagaraDataInterfaceVectorField::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0373.md#sym-372211)

<a id="sym-364435"></a>

## UNiagaraDataInterfaceVectorField::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 42 · prototype

```
void UNiagaraDataInterfaceVectorField::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0373.md#sym-372210)

<a id="sym-364436"></a>

## UNiagaraDataInterfaceVectorField::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 48 · prototype

```
void UNiagaraDataInterfaceVectorField::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0373.md#sym-372217)

Комментарий исходника

```
~ UNiagaraDataInterface interface
VM functionality
```

<a id="sym-364437"></a>

## UNiagaraDataInterfaceVectorField::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 49 · prototype

```
bool UNiagaraDataInterfaceVectorField::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372218)

<a id="sym-364438"></a>

## UNiagaraDataInterfaceVectorField::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 50 · prototype

```
bool UNiagaraDataInterfaceVectorField::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372219)

<a id="sym-364439"></a>

## UNiagaraDataInterfaceVectorField::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 54 · prototype

```
void UNiagaraDataInterfaceVectorField::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

[Разбор связанной реализации](symbols-0373.md#sym-372220)

Комментарий исходника

```
Editor functionality
```

<a id="sym-364440"></a>

## UNiagaraDataInterfaceVectorField::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 60 · prototype

```
bool UNiagaraDataInterfaceVectorField::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372223)

<a id="sym-364441"></a>

## UNiagaraDataInterfaceVectorField::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 61 · prototype

```
void UNiagaraDataInterfaceVectorField::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372224)

<a id="sym-364442"></a>

## UNiagaraDataInterfaceVectorField::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 62 · prototype

```
bool UNiagaraDataInterfaceVectorField::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372225)

<a id="sym-364443"></a>

## UNiagaraDataInterfaceVectorField::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 64 · prototype

```
void UNiagaraDataInterfaceVectorField::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372226)

<a id="sym-364444"></a>

## UNiagaraDataInterfaceVectorField::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 65 · prototype

```
void UNiagaraDataInterfaceVectorField::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372227)

<a id="sym-364445"></a>

## UNiagaraDataInterfaceVectorField::GetFieldDimensions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 69 · prototype

```
void UNiagaraDataInterfaceVectorField::GetFieldDimensions(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372229)

Комментарий исходника

```
VM functions
```

<a id="sym-364446"></a>

## UNiagaraDataInterfaceVectorField::GetFieldBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 70 · prototype

```
void UNiagaraDataInterfaceVectorField::GetFieldBounds(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372230)

<a id="sym-364447"></a>

## UNiagaraDataInterfaceVectorField::GetFieldTilingAxes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 71 · prototype

```
void UNiagaraDataInterfaceVectorField::GetFieldTilingAxes(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372228)

<a id="sym-364448"></a>

## UNiagaraDataInterfaceVectorField::SampleVectorField

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 72 · prototype

```
void UNiagaraDataInterfaceVectorField::SampleVectorField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372231)

<a id="sym-364449"></a>

## UNiagaraDataInterfaceVectorField::LoadVectorField

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 73 · prototype

```
void UNiagaraDataInterfaceVectorField::LoadVectorField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372232)

<a id="sym-364450"></a>

## UNiagaraDataInterfaceVectorField::GetTilingAxes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 76 · prototype

```
FVector UNiagaraDataInterfaceVectorField::GetTilingAxes() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372233)

<a id="sym-364451"></a>

## UNiagaraDataInterfaceVectorField::GetDimensions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 77 · prototype

```
FVector UNiagaraDataInterfaceVectorField::GetDimensions() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372234)

<a id="sym-364452"></a>

## UNiagaraDataInterfaceVectorField::GetMinBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 78 · prototype

```
FVector UNiagaraDataInterfaceVectorField::GetMinBounds() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372235)

<a id="sym-364453"></a>

## UNiagaraDataInterfaceVectorField::GetMaxBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 79 · prototype

```
FVector UNiagaraDataInterfaceVectorField::GetMaxBounds() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372236)

<a id="sym-364454"></a>

## UNiagaraDataInterfaceVectorField::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 83 · prototype

```
void UNiagaraDataInterfaceVectorField::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372214)

<a id="sym-364455"></a>

## UNiagaraDataInterfaceVectorField::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 85 · prototype

```
bool UNiagaraDataInterfaceVectorField::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372237)

<a id="sym-364456"></a>

## UNiagaraDataInterfaceVectorField::PushToRenderThreadImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 88 · prototype

```
void UNiagaraDataInterfaceVectorField::PushToRenderThreadImpl()
```

[Разбор связанной реализации](symbols-0373.md#sym-372238)

<a id="sym-364457"></a>

## FNiagaraDataInterfaceProxyVectorField::GetTilingAxes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 101 · function

```
FVector FNiagaraDataInterfaceProxyVectorField::GetTilingAxes() const
```

AST · строки 101–104

```
103 Возвращает FVector(float(bTileX), float(bTileY), float(bTileZ))
```

<a id="sym-364458"></a>

## FNiagaraDataInterfaceProxyVectorField::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 106 · function

```
void FNiagaraDataInterfaceProxyVectorField::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает check(false)
```

<a id="sym-364459"></a>

## FNiagaraDataInterfaceProxyVectorField::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVectorField.h, строка 107 · function

```
int32 FNiagaraDataInterfaceProxyVectorField::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 107–110

```
109 Возвращает 0
```

<a id="sym-364460"></a>

## UNiagaraDataInterfaceVirtualTextureSample::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 35 · prototype

```
void UNiagaraDataInterfaceVirtualTextureSample::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372243)

Комментарий исходника

```
UObject Interface
```

<a id="sym-364461"></a>

## UNiagaraDataInterfaceVirtualTextureSample::CanBeInCluster

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 36 · function

```
bool UNiagaraDataInterfaceVirtualTextureSample::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-364462"></a>

## UNiagaraDataInterfaceVirtualTextureSample::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 40 · prototype

```
void UNiagaraDataInterfaceVirtualTextureSample::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0373.md#sym-372247)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-364463"></a>

## UNiagaraDataInterfaceVirtualTextureSample::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 41 · function

```
bool UNiagaraDataInterfaceVirtualTextureSample::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 41–41

```
41 Возвращает Target==ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-364464"></a>

## UNiagaraDataInterfaceVirtualTextureSample::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 43 · prototype

```
int32 UNiagaraDataInterfaceVirtualTextureSample::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372248)

<a id="sym-364465"></a>

## UNiagaraDataInterfaceVirtualTextureSample::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 44 · prototype

```
bool UNiagaraDataInterfaceVirtualTextureSample::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372249)

<a id="sym-364466"></a>

## UNiagaraDataInterfaceVirtualTextureSample::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 45 · prototype

```
void UNiagaraDataInterfaceVirtualTextureSample::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372250)

<a id="sym-364467"></a>

## UNiagaraDataInterfaceVirtualTextureSample::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 47 · function

```
bool UNiagaraDataInterfaceVirtualTextureSample::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-364468"></a>

## UNiagaraDataInterfaceVirtualTextureSample::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 48 · prototype

```
bool UNiagaraDataInterfaceVirtualTextureSample::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0373.md#sym-372252)

<a id="sym-364469"></a>

## UNiagaraDataInterfaceVirtualTextureSample::VMGetTextureDimensions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 51 · prototype

```
void UNiagaraDataInterfaceVirtualTextureSample::VMGetTextureDimensions(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372255)

<a id="sym-364470"></a>

## UNiagaraDataInterfaceVirtualTextureSample::VMGetNumMipLevels

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 52 · prototype

```
void UNiagaraDataInterfaceVirtualTextureSample::VMGetNumMipLevels(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372256)

<a id="sym-364471"></a>

## UNiagaraDataInterfaceVirtualTextureSample::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 54 · prototype

```
bool UNiagaraDataInterfaceVirtualTextureSample::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372245)

<a id="sym-364472"></a>

## UNiagaraDataInterfaceVirtualTextureSample::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 58 · prototype

```
bool UNiagaraDataInterfaceVirtualTextureSample::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372257)

<a id="sym-364473"></a>

## UNiagaraDataInterfaceVirtualTextureSample::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 59 · prototype

```
void UNiagaraDataInterfaceVirtualTextureSample::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372258)

<a id="sym-364474"></a>

## UNiagaraDataInterfaceVirtualTextureSample::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 60 · prototype

```
bool UNiagaraDataInterfaceVirtualTextureSample::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372259)

<a id="sym-364475"></a>

## UNiagaraDataInterfaceVirtualTextureSample::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 62 · prototype

```
void UNiagaraDataInterfaceVirtualTextureSample::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372260)

<a id="sym-364476"></a>

## UNiagaraDataInterfaceVirtualTextureSample::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 63 · prototype

```
void UNiagaraDataInterfaceVirtualTextureSample::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372261)

<a id="sym-364477"></a>

## UNiagaraDataInterfaceVirtualTextureSample::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 67 · prototype

```
void UNiagaraDataInterfaceVirtualTextureSample::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372246)

<a id="sym-364478"></a>

## UNiagaraDataInterfaceVirtualTextureSample::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVirtualTextureSample.h, строка 69 · prototype

```
bool UNiagaraDataInterfaceVirtualTextureSample::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372244)

<a id="sym-364479"></a>

## UNiagaraDataInterfaceVolumeCache::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 31 · prototype

```
void UNiagaraDataInterfaceVolumeCache::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372266)

<a id="sym-364480"></a>

## UNiagaraDataInterfaceVolumeCache::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 34 · function

```
bool UNiagaraDataInterfaceVolumeCache::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-364481"></a>

## UNiagaraDataInterfaceVolumeCache::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 36 · prototype

```
bool UNiagaraDataInterfaceVolumeCache::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372267)

<a id="sym-364482"></a>

## UNiagaraDataInterfaceVolumeCache::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 37 · prototype

```
int32 UNiagaraDataInterfaceVolumeCache::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372268)

<a id="sym-364483"></a>

## UNiagaraDataInterfaceVolumeCache::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 38 · prototype

```
bool UNiagaraDataInterfaceVolumeCache::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372270)

<a id="sym-364484"></a>

## UNiagaraDataInterfaceVolumeCache::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 39 · prototype

```
bool UNiagaraDataInterfaceVolumeCache::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0373.md#sym-372285)

<a id="sym-364485"></a>

## UNiagaraDataInterfaceVolumeCache::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 40 · function

```
bool UNiagaraDataInterfaceVolumeCache::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-364486"></a>

## UNiagaraDataInterfaceVolumeCache::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 41 · prototype

```
void UNiagaraDataInterfaceVolumeCache::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0373.md#sym-372284)

<a id="sym-364487"></a>

## UNiagaraDataInterfaceVolumeCache::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 42 · prototype

```
void UNiagaraDataInterfaceVolumeCache::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372272)

<a id="sym-364488"></a>

## UNiagaraDataInterfaceVolumeCache::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 44 · prototype

```
void UNiagaraDataInterfaceVolumeCache::ProvidePerInstanceDataForRenderThread(void * InDataFromGT,void * InInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372275)

<a id="sym-364489"></a>

## UNiagaraDataInterfaceVolumeCache::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 47 · prototype

```
bool UNiagaraDataInterfaceVolumeCache::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372286)

<a id="sym-364490"></a>

## UNiagaraDataInterfaceVolumeCache::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 48 · prototype

```
void UNiagaraDataInterfaceVolumeCache::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372287)

<a id="sym-364491"></a>

## UNiagaraDataInterfaceVolumeCache::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 49 · prototype

```
bool UNiagaraDataInterfaceVolumeCache::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372288)

<a id="sym-364492"></a>

## UNiagaraDataInterfaceVolumeCache::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 52 · prototype

```
void UNiagaraDataInterfaceVolumeCache::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372289)

<a id="sym-364493"></a>

## UNiagaraDataInterfaceVolumeCache::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 53 · prototype

```
void UNiagaraDataInterfaceVolumeCache::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372290)

<a id="sym-364494"></a>

## UNiagaraDataInterfaceVolumeCache::SetFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 55 · prototype

```
void UNiagaraDataInterfaceVolumeCache::SetFrame(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372277)

<a id="sym-364495"></a>

## UNiagaraDataInterfaceVolumeCache::ReadFile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 56 · prototype

```
void UNiagaraDataInterfaceVolumeCache::ReadFile(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372278)

<a id="sym-364496"></a>

## UNiagaraDataInterfaceVolumeCache::GetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 57 · prototype

```
void UNiagaraDataInterfaceVolumeCache::GetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372279)

<a id="sym-364497"></a>

## UNiagaraDataInterfaceVolumeCache::GetAssetPath

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 59 · prototype

```
FString UNiagaraDataInterfaceVolumeCache::GetAssetPath(FString PathFormat,int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372280)

<a id="sym-364498"></a>

## UNiagaraDataInterfaceVolumeCache::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 64 · prototype

```
void UNiagaraDataInterfaceVolumeCache::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372276)

<a id="sym-364499"></a>

## UNiagaraDataInterfaceVolumeCache::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeCache.h, строка 66 · prototype

```
bool UNiagaraDataInterfaceVolumeCache::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372269)

<a id="sym-364500"></a>

## UNiagaraDataInterfaceVolumeTexture::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 32 · prototype

```
void UNiagaraDataInterfaceVolumeTexture::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372295)

Комментарий исходника

```
UObject Interface
```

<a id="sym-364501"></a>

## UNiagaraDataInterfaceVolumeTexture::CanBeInCluster

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 33 · function

```
bool UNiagaraDataInterfaceVolumeTexture::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-364502"></a>

## UNiagaraDataInterfaceVolumeTexture::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 37 · prototype

```
void UNiagaraDataInterfaceVolumeTexture::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-364503"></a>

## UNiagaraDataInterfaceVolumeTexture::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 38 · function

```
bool UNiagaraDataInterfaceVolumeTexture::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 38–38

```
38 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-364504"></a>

## UNiagaraDataInterfaceVolumeTexture::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 40 · prototype

```
int32 UNiagaraDataInterfaceVolumeTexture::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372300)

<a id="sym-364505"></a>

## UNiagaraDataInterfaceVolumeTexture::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 41 · prototype

```
bool UNiagaraDataInterfaceVolumeTexture::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372301)

<a id="sym-364506"></a>

## UNiagaraDataInterfaceVolumeTexture::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 42 · prototype

```
void UNiagaraDataInterfaceVolumeTexture::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372302)

<a id="sym-364507"></a>

## UNiagaraDataInterfaceVolumeTexture::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 44 · function

```
bool UNiagaraDataInterfaceVolumeTexture::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-364508"></a>

## UNiagaraDataInterfaceVolumeTexture::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 45 · prototype

```
bool UNiagaraDataInterfaceVolumeTexture::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0373.md#sym-372304)

<a id="sym-364509"></a>

## UNiagaraDataInterfaceVolumeTexture::SampleVolumeTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 48 · prototype

```
void UNiagaraDataInterfaceVolumeTexture::SampleVolumeTexture(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372307)

<a id="sym-364510"></a>

## UNiagaraDataInterfaceVolumeTexture::GetTextureDimensions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 49 · prototype

```
void UNiagaraDataInterfaceVolumeTexture::GetTextureDimensions(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0373.md#sym-372306)

<a id="sym-364511"></a>

## UNiagaraDataInterfaceVolumeTexture::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 51 · prototype

```
bool UNiagaraDataInterfaceVolumeTexture::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372297)

<a id="sym-364512"></a>

## UNiagaraDataInterfaceVolumeTexture::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 55 · prototype

```
bool UNiagaraDataInterfaceVolumeTexture::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372308)

<a id="sym-364513"></a>

## UNiagaraDataInterfaceVolumeTexture::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 56 · prototype

```
void UNiagaraDataInterfaceVolumeTexture::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372309)

<a id="sym-364514"></a>

## UNiagaraDataInterfaceVolumeTexture::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 57 · prototype

```
bool UNiagaraDataInterfaceVolumeTexture::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0373.md#sym-372310)

<a id="sym-364515"></a>

## UNiagaraDataInterfaceVolumeTexture::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 59 · prototype

```
void UNiagaraDataInterfaceVolumeTexture::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372311)

<a id="sym-364516"></a>

## UNiagaraDataInterfaceVolumeTexture::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 60 · prototype

```
void UNiagaraDataInterfaceVolumeTexture::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372312)

<a id="sym-364517"></a>

## UNiagaraDataInterfaceVolumeTexture::SetTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 62 · prototype

```
void UNiagaraDataInterfaceVolumeTexture::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0373.md#sym-372313)

<a id="sym-364518"></a>

## UNiagaraDataInterfaceVolumeTexture::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 66 · prototype

```
void UNiagaraDataInterfaceVolumeTexture::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372298)

<a id="sym-364519"></a>

## UNiagaraDataInterfaceVolumeTexture::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceVolumeTexture.h, строка 68 · prototype

```
bool UNiagaraDataInterfaceVolumeTexture::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372296)

<a id="sym-364520"></a>

## FNiagaraSharedObject::FNiagaraSharedObject

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 24 · function

```
FNiagaraSharedObject::FNiagaraSharedObject()
```

AST · строки 24–26

```
25 Инициализирует — : ReadRefCount(0)
26 Пустое тело функции.
```

<a id="sym-364521"></a>

## FNiagaraSharedObject::Destroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 29 · prototype

```
void FNiagaraSharedObject::Destroy()
```

[Разбор связанной реализации](symbols-0373.md#sym-372354)

Комментарий исходника

```
The owner of this object is now done with it but it may still be in use by others, possibly on other threads. Add to the deletion queue so it can be safely freed when it's no longer in use.
```

<a id="sym-364522"></a>

## FNiagaraSharedObject::FlushDeletionList

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 30 · prototype

```
void FNiagaraSharedObject::FlushDeletionList()
```

[Разбор связанной реализации](symbols-0373.md#sym-372355)

<a id="sym-364523"></a>

## FNiagaraSharedObject::IsInUse

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 32 · function

```
bool FNiagaraSharedObject::IsInUse() const
```

AST · строки 32–32

```
32 Возвращает ReadRefCount.Load() != 0
```

<a id="sym-364524"></a>

## FNiagaraSharedObject::IsBeingRead

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 33 · function

```
bool FNiagaraSharedObject::IsBeingRead() const
```

AST · строки 33–33

```
33 Возвращает ReadRefCount.Load() > 0
```

<a id="sym-364525"></a>

## FNiagaraSharedObject::IsBeingWritten

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 34 · function

```
bool FNiagaraSharedObject::IsBeingWritten() const
```

AST · строки 34–34

```
34 Возвращает ReadRefCount.Load() == INDEX_NONE
```

<a id="sym-364526"></a>

## FNiagaraSharedObject::AddRef

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 36 · function

```
void FNiagaraSharedObject::AddRef()
```

AST · строки 36–40

```
38 Вызывает check(!IsBeingWritten())
39 Операция — ReadRefCount++
```

<a id="sym-364527"></a>

## FNiagaraSharedObject::Release

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 42 · function

```
void FNiagaraSharedObject::Release()
```

AST · строки 42–46

```
44 Вызывает check(IsBeingRead())
45 Операция — ReadRefCount--
```

<a id="sym-364528"></a>

## FNiagaraSharedObject::TryLock

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 48 · function

```
bool FNiagaraSharedObject::TryLock()
```

AST · строки 48–54

```
52 Объявляет — int32 Expected = 0;
53 Возвращает ReadRefCount.CompareExchange(Expected, INDEX_NONE)
```

<a id="sym-364529"></a>

## FNiagaraSharedObject::Unlock

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 57 · function

```
void FNiagaraSharedObject::Unlock()
```

AST · строки 57–61

```
59 Объявляет — int32 Expected = INDEX_NONE;
60 Вызывает ensureAlwaysMsgf(ReadRefCount.CompareExchange(Expected, 0), TEXT("Trying to release a write lock on a Niagara shared object that is not locked for write."))
```

<a id="sym-364530"></a>

## FNiagaraSharedObject::UnlockForRead

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 64 · function

```
TRefCountPtr<FNiagaraSharedObject> FNiagaraSharedObject::UnlockForRead()
```

AST · строки 64–69

```
66 Объявляет — int32 Expected = INDEX_NONE;
67 Вызывает ensureAlwaysMsgf(ReadRefCount.CompareExchange(Expected, 1), TEXT("Trying to release a write lock on a Niagara shared object that is not locked for write."))
68 Возвращает TRefCountPtr<FNiagaraSharedObject>(this, false)
```

<a id="sym-364531"></a>

## FNiagaraSharedObject::~FNiagaraSharedObject

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 82 · prototype

```
FNiagaraSharedObject::~FNiagaraSharedObject()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-364532"></a>

## FNiagaraDataBuffer::~FNiagaraDataBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 92 · prototype

```
FNiagaraDataBuffer::~FNiagaraDataBuffer()
```

[Разбор связанной реализации](symbols-0373.md#sym-372379)

<a id="sym-364533"></a>

## FNiagaraDataBuffer::UnlockForRead

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 95 · function

```
TRefCountPtr<FNiagaraDataBuffer> FNiagaraDataBuffer::UnlockForRead()
```

AST · строки 95–100

```
97 Объявляет — int32 Expected = INDEX_NONE;
98 Вызывает ensureAlwaysMsgf(ReadRefCount.CompareExchange(Expected, 1), TEXT("Trying to release a write lock on a Niagara shared object that is not locked for write."))
99 Возвращает TRefCountPtr<FNiagaraDataBuffer>(this, false)
```

<a id="sym-364534"></a>

## FNiagaraDataBuffer::FNiagaraDataBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 102 · prototype

```
FNiagaraDataBuffer::FNiagaraDataBuffer(FNiagaraDataSet * InOwner)
```

[Разбор связанной реализации](symbols-0373.md#sym-372378)

<a id="sym-364535"></a>

## FNiagaraDataBuffer::Allocate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 103 · prototype

```
void FNiagaraDataBuffer::Allocate(uint32 NumInstances,bool bMaintainExisting=false)
```

[Разбор связанной реализации](symbols-0373.md#sym-372383)

<a id="sym-364536"></a>

## FNiagaraDataBuffer::ReleaseCPU

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 104 · prototype

```
void FNiagaraDataBuffer::ReleaseCPU()
```

[Разбор связанной реализации](symbols-0373.md#sym-372384)

<a id="sym-364537"></a>

## FNiagaraDataBuffer::AllocateGPU

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 106 · prototype

```
void FNiagaraDataBuffer::AllocateGPU(FRHICommandListBase & RHICmdList,uint32 InNumInstances,ERHIFeatureLevel::Type FeatureLevel,const TCHAR * DebugSimName)
```

[Разбор связанной реализации](symbols-0373.md#sym-372385)

<a id="sym-364538"></a>

## FNiagaraDataBuffer::SwapGPU

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 107 · prototype

```
void FNiagaraDataBuffer::SwapGPU(FNiagaraDataBuffer * BufferToSwap)
```

[Разбор связанной реализации](symbols-0373.md#sym-372386)

<a id="sym-364539"></a>

## FNiagaraDataBuffer::ReleaseGPU

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 108 · prototype

```
void FNiagaraDataBuffer::ReleaseGPU()
```

[Разбор связанной реализации](symbols-0373.md#sym-372387)

<a id="sym-364540"></a>

## FNiagaraDataBuffer::SwapInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 110 · prototype

```
void FNiagaraDataBuffer::SwapInstances(uint32 OldIndex,uint32 NewIndex)
```

[Разбор связанной реализации](symbols-0373.md#sym-372388)

<a id="sym-364541"></a>

## FNiagaraDataBuffer::KillInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 111 · prototype

```
void FNiagaraDataBuffer::KillInstance(uint32 InstanceIdx)
```

[Разбор связанной реализации](symbols-0373.md#sym-372389)

<a id="sym-364542"></a>

## FNiagaraDataBuffer::CopyTo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 112 · prototype

```
void FNiagaraDataBuffer::CopyTo(FNiagaraDataBuffer & DestBuffer,int32 SrcStartIdx,int32 DestStartIdx,int32 NumInstances) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372391)

<a id="sym-364543"></a>

## FNiagaraDataBuffer::CopyToUnrelated

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 113 · prototype

```
void FNiagaraDataBuffer::CopyToUnrelated(FNiagaraDataBuffer & DestBuffer,int32 SrcStartIdx,int32 DestStartIdx,int32 NumInstances) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372390)

<a id="sym-364544"></a>

## FNiagaraDataBuffer::GPUCopyFrom

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 114 · prototype

```
void FNiagaraDataBuffer::GPUCopyFrom(const float * GPUReadBackFloat,const int * GPUReadBackInt,const FFloat16 * GPUReadBackHalf,int32 StartIdx,int32 NumInstances,uint32 InSrcFloatStride,uint32 InSrcIntStride,uint32 InSrcHalfStride)
```

[Разбор связанной реализации](symbols-0373.md#sym-372392)

<a id="sym-364545"></a>

## FNiagaraDataBuffer::PushCPUBuffersToGPU

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 115 · prototype

```
void FNiagaraDataBuffer::PushCPUBuffersToGPU(const TArray<FNiagaraDataBufferRef> & SourceBuffers,bool bReleaseRef,FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,const TCHAR * DebugSimName,bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0373.md#sym-372393)

<a id="sym-364546"></a>

## FNiagaraDataBuffer::TransferGPUToCPUImmediate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 116 · prototype

```
void FNiagaraDataBuffer::TransferGPUToCPUImmediate(FRHICommandListImmediate & RHICmdList,FNiagaraGpuComputeDispatchInterface * ComputeInterface,FNiagaraDataBuffer * CPUBuffer) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372394)

<a id="sym-364547"></a>

## FNiagaraDataBuffer::Dump

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 117 · prototype

```
void FNiagaraDataBuffer::Dump(int32 StartIndex,int32 NumInstances,const FString & Label,const FName & SortParameterKey=FName ()) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372395)

<a id="sym-364548"></a>

## FNiagaraDataBuffer::ReadRegisterTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 119 · function

```
TArrayView<uint8 const * RESTRICT const> FNiagaraDataBuffer::ReadRegisterTable() const
```

AST с фрагментами · строки 119–119

```
119 Возвращает TArrayView<uint8 const* RESTRICT const>(RegisterTable)
```

<a id="sym-364549"></a>

## FNiagaraDataBuffer::EditRegisterTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 120 · function

```
TArrayView<uint8 * RESTRICT const> FNiagaraDataBuffer::EditRegisterTable() const
```

AST с фрагментами · строки 120–120

```
120 Возвращает TArrayView<uint8* RESTRICT const>(RegisterTable)
```

<a id="sym-364550"></a>

## FNiagaraDataBuffer::GetRegisterTypeOffsets

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 123 · function

```
const RegisterTypeOffsetType & FNiagaraDataBuffer::GetRegisterTypeOffsets()
```

Границы Ctags · строки 123–123

```
123 Возвращает RegisterTypeOffsets
```

<a id="sym-364551"></a>

## FNiagaraDataBuffer::GetFloatBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 125 · function

```
const TArray<uint8> & FNiagaraDataBuffer::GetFloatBuffer() const
```

Границы Ctags · строки 125–125

```
125 Возвращает FloatData
```

<a id="sym-364552"></a>

## FNiagaraDataBuffer::GetInt32Buffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 126 · function

```
const TArray<uint8> & FNiagaraDataBuffer::GetInt32Buffer() const
```

Границы Ctags · строки 126–126

```
126 Возвращает Int32Data
```

<a id="sym-364553"></a>

## FNiagaraDataBuffer::GetHalfBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 127 · function

```
const TArray<uint8> & FNiagaraDataBuffer::GetHalfBuffer() const
```

Границы Ctags · строки 127–127

```
127 Возвращает HalfData
```

<a id="sym-364554"></a>

## FNiagaraDataBuffer::GetComponentPtrFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 129 · function

```
const uint8 * FNiagaraDataBuffer::GetComponentPtrFloat(uint32 ComponentIdx) const
```

AST · строки 129–129

```
129 Возвращает FloatData.GetData() + FloatStride * ComponentIdx
```

<a id="sym-364555"></a>

## FNiagaraDataBuffer::GetComponentPtrInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 130 · function

```
const uint8 * FNiagaraDataBuffer::GetComponentPtrInt32(uint32 ComponentIdx) const
```

AST · строки 130–130

```
130 Возвращает Int32Data.GetData() + Int32Stride * ComponentIdx
```

<a id="sym-364556"></a>

## FNiagaraDataBuffer::GetComponentPtrHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 131 · function

```
const uint8 * FNiagaraDataBuffer::GetComponentPtrHalf(uint32 ComponentIdx) const
```

AST · строки 131–131

```
131 Возвращает HalfData.GetData() + HalfStride * ComponentIdx
```

<a id="sym-364557"></a>

## FNiagaraDataBuffer::GetComponentPtrFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 132 · function

```
uint8 * FNiagaraDataBuffer::GetComponentPtrFloat(uint32 ComponentIdx)
```

AST · строки 132–132

```
132 Возвращает FloatData.GetData() + FloatStride * ComponentIdx
```

<a id="sym-364558"></a>

## FNiagaraDataBuffer::GetComponentPtrInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 133 · function

```
uint8 * FNiagaraDataBuffer::GetComponentPtrInt32(uint32 ComponentIdx)
```

AST · строки 133–133

```
133 Возвращает Int32Data.GetData() + Int32Stride * ComponentIdx
```

<a id="sym-364559"></a>

## FNiagaraDataBuffer::GetComponentPtrHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 134 · function

```
uint8 * FNiagaraDataBuffer::GetComponentPtrHalf(uint32 ComponentIdx)
```

AST · строки 134–134

```
134 Возвращает HalfData.GetData() + HalfStride * ComponentIdx
```

<a id="sym-364560"></a>

## FNiagaraDataBuffer::GetInstancePtrFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 136 · function

```
float * FNiagaraDataBuffer::GetInstancePtrFloat(uint32 ComponentIdx,uint32 InstanceIdx)
```

AST · строки 136–136

```
136 Возвращает (float*)(GetComponentPtrFloat(ComponentIdx)) + InstanceIdx
```

<a id="sym-364561"></a>

## FNiagaraDataBuffer::GetInstancePtrInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 137 · function

```
int32 * FNiagaraDataBuffer::GetInstancePtrInt32(uint32 ComponentIdx,uint32 InstanceIdx)
```

AST · строки 137–137

```
137 Возвращает (int32*)(GetComponentPtrInt32(ComponentIdx)) + InstanceIdx
```

<a id="sym-364562"></a>

## FNiagaraDataBuffer::GetInstancePtrHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 138 · function

```
FFloat16 * FNiagaraDataBuffer::GetInstancePtrHalf(uint32 ComponentIdx,uint32 InstanceIdx)
```

AST · строки 138–138

```
138 Возвращает (FFloat16*)(GetComponentPtrHalf(ComponentIdx)) + InstanceIdx
```

<a id="sym-364563"></a>

## FNiagaraDataBuffer::GetInstancePtrFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 140 · function

```
const float * FNiagaraDataBuffer::GetInstancePtrFloat(uint32 ComponentIdx,uint32 InstanceIdx) const
```

AST · строки 140–140

```
140 Возвращает (float*)(GetComponentPtrFloat(ComponentIdx)) + InstanceIdx
```

<a id="sym-364564"></a>

## FNiagaraDataBuffer::GetInstancePtrInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 141 · function

```
const int32 * FNiagaraDataBuffer::GetInstancePtrInt32(uint32 ComponentIdx,uint32 InstanceIdx) const
```

AST · строки 141–141

```
141 Возвращает (int32*)(GetComponentPtrInt32(ComponentIdx)) + InstanceIdx
```

<a id="sym-364565"></a>

## FNiagaraDataBuffer::GetInstancePtrHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 142 · function

```
const FFloat16 * FNiagaraDataBuffer::GetInstancePtrHalf(uint32 ComponentIdx,uint32 InstanceIdx) const
```

AST · строки 142–142

```
142 Возвращает (FFloat16*)(GetComponentPtrHalf(ComponentIdx)) + InstanceIdx
```

<a id="sym-364566"></a>

## FNiagaraDataBuffer::GetComponentPtrFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 144 · function

```
uint8 * FNiagaraDataBuffer::GetComponentPtrFloat(float * BasePtr,uint32 ComponentIdx) const
```

AST · строки 144–144

```
144 Возвращает (uint8*)BasePtr + FloatStride * ComponentIdx
```

<a id="sym-364567"></a>

## FNiagaraDataBuffer::GetComponentPtrInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 145 · function

```
uint8 * FNiagaraDataBuffer::GetComponentPtrInt32(int * BasePtr,uint32 ComponentIdx) const
```

AST · строки 145–145

```
145 Возвращает (uint8*)BasePtr + Int32Stride * ComponentIdx
```

<a id="sym-364568"></a>

## FNiagaraDataBuffer::GetComponentPtrHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 146 · function

```
uint8 * FNiagaraDataBuffer::GetComponentPtrHalf(FFloat16 * BasePtr,uint32 ComponentIdx) const
```

AST · строки 146–146

```
146 Возвращает (uint8*)(BasePtr) + HalfStride * ComponentIdx
```

<a id="sym-364569"></a>

## FNiagaraDataBuffer::GetInstancePtrFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 148 · function

```
float * FNiagaraDataBuffer::GetInstancePtrFloat(float * BasePtr,uint32 ComponentIdx,uint32 InstanceIdx) const
```

AST · строки 148–148

```
148 Возвращает (float*)GetComponentPtrFloat(BasePtr, ComponentIdx) + InstanceIdx
```

<a id="sym-364570"></a>

## FNiagaraDataBuffer::GetInstancePtrInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 149 · function

```
int32 * FNiagaraDataBuffer::GetInstancePtrInt32(int * BasePtr,uint32 ComponentIdx,uint32 InstanceIdx) const
```

AST · строки 149–149

```
149 Возвращает (int32*)GetComponentPtrInt32(BasePtr, ComponentIdx) + InstanceIdx
```

<a id="sym-364571"></a>

## FNiagaraDataBuffer::GetInstancePtrHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 150 · function

```
FFloat16 * FNiagaraDataBuffer::GetInstancePtrHalf(FFloat16 * BasePtr,uint32 ComponentIdx,uint32 InstanceIdx) const
```

AST · строки 150–150

```
150 Возвращает (FFloat16*)GetComponentPtrHalf(BasePtr, ComponentIdx) + InstanceIdx
```

<a id="sym-364572"></a>

## FNiagaraDataBuffer::GetNumInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 152 · function

```
uint32 FNiagaraDataBuffer::GetNumInstances() const
```

AST · строки 152–152

```
152 Возвращает NumInstances
```

<a id="sym-364573"></a>

## FNiagaraDataBuffer::GetNumInstancesAllocated

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 153 · function

```
uint32 FNiagaraDataBuffer::GetNumInstancesAllocated() const
```

AST · строки 153–153

```
153 Возвращает NumInstancesAllocated
```

<a id="sym-364574"></a>

## FNiagaraDataBuffer::GetNumSpawnedInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 154 · function

```
uint32 FNiagaraDataBuffer::GetNumSpawnedInstances() const
```

AST · строки 154–154

```
154 Возвращает NumSpawnedInstances
```

<a id="sym-364575"></a>

## FNiagaraDataBuffer::SetNumInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 156 · function

```
void FNiagaraDataBuffer::SetNumInstances(uint32 InNumInstances)
```

AST · строки 156–156

```
156 Вызывает check(InNumInstances <= NumInstancesAllocated)
156 Записывает в NumInstances значение InNumInstances
```

<a id="sym-364576"></a>

## FNiagaraDataBuffer::SetNumSpawnedInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 157 · function

```
void FNiagaraDataBuffer::SetNumSpawnedInstances(uint32 InNumSpawnedInstances)
```

Выполняет присваивание NumSpawnedInstances из InNumSpawnedInstances. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–157

```
157 Записывает в NumSpawnedInstances значение InNumSpawnedInstances
```

<a id="sym-364577"></a>

## FNiagaraDataBuffer::SetGPUDataReadyStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 159 · function

```
void FNiagaraDataBuffer::SetGPUDataReadyStage(ENiagaraGpuComputeTickStage::Type InReadyStage)
```

Выполняет присваивание GPUDataReadyStage из InReadyStage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–159

```
159 Записывает в GPUDataReadyStage значение InReadyStage
```

<a id="sym-364578"></a>

## FNiagaraDataBuffer::GetGPUDataReadyStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 160 · function

```
ENiagaraGpuComputeTickStage::Type FNiagaraDataBuffer::GetGPUDataReadyStage() const
```

AST · строки 160–160

```
160 Возвращает GPUDataReadyStage
```

<a id="sym-364579"></a>

## FNiagaraDataBuffer::GetGPUBufferFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 161 · function

```
FRWBuffer & FNiagaraDataBuffer::GetGPUBufferFloat()
```

Границы Ctags · строки 161–161

```
161 Возвращает GPUBufferFloat
```

<a id="sym-364580"></a>

## FNiagaraDataBuffer::GetGPUBufferInt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 162 · function

```
FRWBuffer & FNiagaraDataBuffer::GetGPUBufferInt()
```

Границы Ctags · строки 162–162

```
162 Возвращает GPUBufferInt
```

<a id="sym-364581"></a>

## FNiagaraDataBuffer::GetGPUBufferHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 163 · function

```
FRWBuffer & FNiagaraDataBuffer::GetGPUBufferHalf()
```

Границы Ctags · строки 163–163

```
163 Возвращает GPUBufferHalf
```

<a id="sym-364582"></a>

## FNiagaraDataBuffer::GetGPUInstanceCountBufferOffset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 164 · function

```
uint32 FNiagaraDataBuffer::GetGPUInstanceCountBufferOffset() const
```

AST · строки 164–164

```
164 Возвращает GPUInstanceCountBufferOffset
```

<a id="sym-364583"></a>

## FNiagaraDataBuffer::GetGPUIDToIndexTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 165 · function

```
FRWBuffer & FNiagaraDataBuffer::GetGPUIDToIndexTable()
```

Границы Ctags · строки 165–165

```
165 Возвращает GPUIDToIndexTable
```

<a id="sym-364584"></a>

## FNiagaraDataBuffer::SetGPUInstanceCountBufferOffset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 167 · function

```
void FNiagaraDataBuffer::SetGPUInstanceCountBufferOffset(uint32 Offset)
```

Выполняет присваивание GPUInstanceCountBufferOffset из Offset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в GPUInstanceCountBufferOffset значение Offset
```

<a id="sym-364585"></a>

## FNiagaraDataBuffer::GetSafeComponentBufferSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 169 · function

```
int32 FNiagaraDataBuffer::GetSafeComponentBufferSize() const
```

AST · строки 169–169

```
169 Возвращает GetSafeComponentBufferSize(GetNumInstancesAllocated())
```

<a id="sym-364586"></a>

## FNiagaraDataBuffer::GetFloatStride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 170 · function

```
uint32 FNiagaraDataBuffer::GetFloatStride() const
```

AST · строки 170–170

```
170 Возвращает FloatStride
```

<a id="sym-364587"></a>

## FNiagaraDataBuffer::GetInt32Stride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 171 · function

```
uint32 FNiagaraDataBuffer::GetInt32Stride() const
```

AST · строки 171–171

```
171 Возвращает Int32Stride
```

<a id="sym-364588"></a>

## FNiagaraDataBuffer::GetHalfStride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 172 · function

```
uint32 FNiagaraDataBuffer::GetHalfStride() const
```

AST · строки 172–172

```
172 Возвращает HalfStride
```

<a id="sym-364589"></a>

## FNiagaraDataBuffer::GetIDAcquireTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 174 · function

```
uint32 FNiagaraDataBuffer::GetIDAcquireTag() const
```

AST · строки 174–174

```
174 Возвращает IDAcquireTag
```

<a id="sym-364590"></a>

## FNiagaraDataBuffer::SetIDAcquireTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 175 · function

```
void FNiagaraDataBuffer::SetIDAcquireTag(uint32 InTag)
```

Выполняет присваивание IDAcquireTag из InTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в IDAcquireTag значение InTag
```

<a id="sym-364591"></a>

## FNiagaraDataBuffer::GetOwner

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 177 · function

```
FNiagaraDataSet * FNiagaraDataBuffer::GetOwner() const
```

AST · строки 177–177

```
177 Возвращает Owner
```

<a id="sym-364592"></a>

## FNiagaraDataBuffer::TransferInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 179 · prototype

```
int32 FNiagaraDataBuffer::TransferInstance(FNiagaraDataBuffer & SourceBuffer,int32 InstanceIndex,bool bRemoveFromSource=true)
```

[Разбор связанной реализации](symbols-0373.md#sym-372380)

<a id="sym-364593"></a>

## FNiagaraDataBuffer::CheckForNaNs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 181 · prototype

```
bool FNiagaraDataBuffer::CheckForNaNs() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372381)

<a id="sym-364594"></a>

## FNiagaraDataBuffer::GetIDTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 183 · function

```
TArray<int32> & FNiagaraDataBuffer::GetIDTable()
```

Границы Ctags · строки 183–183

```
183 Возвращает IDToIndexTable
```

<a id="sym-364595"></a>

## FNiagaraDataBuffer::GetIDTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 184 · function

```
const TArray<int32> & FNiagaraDataBuffer::GetIDTable() const
```

Границы Ctags · строки 184–184

```
184 Возвращает IDToIndexTable
```

<a id="sym-364596"></a>

## FNiagaraDataBuffer::ClearGPUInstanceCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 186 · function

```
void FNiagaraDataBuffer::ClearGPUInstanceCount()
```

Выполняет присваивание GPUInstanceCountBufferOffset из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–186

```
186 Записывает в GPUInstanceCountBufferOffset значение INDEX_NONE
```

<a id="sym-364597"></a>

## FNiagaraDataBuffer::BuildRegisterTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 188 · prototype

```
void FNiagaraDataBuffer::BuildRegisterTable()
```

[Разбор связанной реализации](symbols-0373.md#sym-372399)

<a id="sym-364598"></a>

## FNiagaraDataBuffer::ZeroCPUBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 190 · prototype

```
void FNiagaraDataBuffer::ZeroCPUBuffers()
```

[Разбор связанной реализации](symbols-0373.md#sym-372382)

<a id="sym-364599"></a>

## FNiagaraDataBuffer::GetAllocationSizeBytes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 193 · function

```
int32 FNiagaraDataBuffer::GetAllocationSizeBytes() const
```

AST · строки 193–193

```
193 Возвращает AllocationSizeBytes
```

<a id="sym-364600"></a>

## FNiagaraDataBuffer::CheckUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 198 · prototype

```
void FNiagaraDataBuffer::CheckUsage(bool bReadOnly) const
```

[Разбор связанной реализации](symbols-0365.md#sym-364666)

<a id="sym-364601"></a>

## FNiagaraDataBuffer::GetSafeComponentBufferSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 200 · function

```
int32 FNiagaraDataBuffer::GetSafeComponentBufferSize(int32 RequiredSize) const
```

AST · строки 200–205

```
204 Возвращает Align(RequiredSize, VECTOR_WIDTH_BYTES) + VECTOR_WIDTH_BYTES
```

<a id="sym-364602"></a>

## FNiagaraDataSet::FNiagaraDataSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 274 · prototype

```
FNiagaraDataSet::FNiagaraDataSet()
```

[Разбор связанной реализации](symbols-0373.md#sym-372358)

<a id="sym-364603"></a>

## FNiagaraDataSet::~FNiagaraDataSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 275 · prototype

```
FNiagaraDataSet::~FNiagaraDataSet()
```

[Разбор связанной реализации](symbols-0373.md#sym-372359)

<a id="sym-364604"></a>

## FNiagaraDataSet::operator =

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 276 · prototype

```
FNiagaraDataSet & FNiagaraDataSet::operator =(const FNiagaraDataSet &)
```

Явное объявление · строки 276–276

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-364605"></a>

## FNiagaraDataSet::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 279 · prototype

```
void FNiagaraDataSet::Init(const FNiagaraDataSetCompiledData * InDataSetCompiledData,int32 DefaultNumBuffers=0)
```

[Разбор связанной реализации](symbols-0373.md#sym-372360)

Комментарий исходника

```
Initialize the data set with the compiled data
```

<a id="sym-364606"></a>

## FNiagaraDataSet::ResetBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 282 · prototype

```
void FNiagaraDataSet::ResetBuffers()
```

[Разбор связанной реализации](symbols-0373.md#sym-372362)

Комментарий исходника

```
Resets current data but leaves variable/layout information etc intact.
```

<a id="sym-364607"></a>

## FNiagaraDataSet::AllocateBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 285 · prototype

```
FNiagaraDataBuffer & FNiagaraDataSet::AllocateBuffer()
```

[Разбор связанной реализации](symbols-0373.md#sym-372365)

Комментарий исходника

```
Allocates a new buffer from this data set, or reuses an unused one.
```

<a id="sym-364608"></a>

## FNiagaraDataSet::BeginSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 288 · prototype

```
FNiagaraDataBuffer & FNiagaraDataSet::BeginSimulate(bool bResetDestinationData=true)
```

[Разбор связанной реализации](symbols-0373.md#sym-372366)

Комментарий исходника

```
Begins a new simulation pass and grabs a destination buffer. Returns the new destination data buffer.
```

<a id="sym-364609"></a>

## FNiagaraDataSet::EndSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 291 · prototype

```
void FNiagaraDataSet::EndSimulate(bool SetCurrentData=true)
```

[Разбор связанной реализации](symbols-0373.md#sym-372367)

Комментарий исходника

```
Ends a simulation pass and sets the current simulation state.
```

<a id="sym-364610"></a>

## FNiagaraDataSet::SetCurrentData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 294 · prototype

```
void FNiagaraDataSet::SetCurrentData(FNiagaraDataBuffer * CurrentData)
```

[Разбор связанной реализации](symbols-0373.md#sym-372368)

Комментарий исходника

```
Set current data directly, you can not call this while inside a BeginSimulate block
```

<a id="sym-364611"></a>

## FNiagaraDataSet::Allocate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 297 · prototype

```
void FNiagaraDataSet::Allocate(int32 NumInstances,bool bMaintainExisting=false)
```

[Разбор связанной реализации](symbols-0373.md#sym-372369)

Комментарий исходника

```
Allocates space for NumInstances in the current destination buffer.
```

<a id="sym-364612"></a>

## FNiagaraDataSet::GetSizeBytes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 300 · prototype

```
int64 FNiagaraDataSet::GetSizeBytes() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372370)

Комментарий исходника

```
Returns size in bytes for all data buffers currently allocated by this dataset.
```

<a id="sym-364613"></a>

## FNiagaraDataSet::IsInitialized

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 302 · function

```
bool FNiagaraDataSet::IsInitialized() const
```

AST · строки 302–302

```
302 Возвращает bInitialized
```

<a id="sym-364614"></a>

## FNiagaraDataSet::GetSimTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 303 · function

```
ENiagaraSimTarget FNiagaraDataSet::GetSimTarget() const
```

AST · строки 303–303

```
303 Возвращает CompiledData->SimTarget
```

<a id="sym-364615"></a>

## FNiagaraDataSet::GetID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 304 · function

```
FNiagaraDataSetID FNiagaraDataSet::GetID() const
```

AST · строки 304–304

```
304 Возвращает CompiledData->ID
```

<a id="sym-364616"></a>

## FNiagaraDataSet::RequiresPersistentIDs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 305 · function

```
bool FNiagaraDataSet::RequiresPersistentIDs() const
```

AST · строки 305–305

```
305 Возвращает CompiledData->bRequiresPersistentIDs
```

<a id="sym-364617"></a>

## FNiagaraDataSet::GetFreeIDTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 307 · function

```
TArray<int32> & FNiagaraDataSet::GetFreeIDTable()
```

Границы Ctags · строки 307–307

```
307 Возвращает FreeIDsTable
```

<a id="sym-364618"></a>

## FNiagaraDataSet::GetSpawnedIDsTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 308 · function

```
TArray<int32> & FNiagaraDataSet::GetSpawnedIDsTable()
```

Границы Ctags · строки 308–308

```
308 Возвращает SpawnedIDsTable
```

<a id="sym-364619"></a>

## FNiagaraDataSet::GetFreeIDTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 309 · function

```
const TArray<int32> & FNiagaraDataSet::GetFreeIDTable() const
```

Границы Ctags · строки 309–309

```
309 Возвращает FreeIDsTable
```

<a id="sym-364620"></a>

## FNiagaraDataSet::GetSpawnedIDsTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 310 · function

```
const TArray<int32> & FNiagaraDataSet::GetSpawnedIDsTable() const
```

Границы Ctags · строки 310–310

```
310 Возвращает SpawnedIDsTable
```

<a id="sym-364621"></a>

## FNiagaraDataSet::GetNumFreeIDsPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 311 · function

```
int32 * FNiagaraDataSet::GetNumFreeIDsPtr()
```

Применяет унарный оператор & к NumFreeIDs и возвращает результат.

AST · строки 311–311

```
311 Возвращает &NumFreeIDs
```

<a id="sym-364622"></a>

## FNiagaraDataSet::GetMaxUsedIDPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 312 · function

```
int32 * FNiagaraDataSet::GetMaxUsedIDPtr()
```

Применяет унарный оператор & к MaxUsedID и возвращает результат.

AST · строки 312–312

```
312 Возвращает &MaxUsedID
```

<a id="sym-364623"></a>

## FNiagaraDataSet::GetIDAcquireTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 313 · function

```
int32 FNiagaraDataSet::GetIDAcquireTag() const
```

AST · строки 313–313

```
313 Возвращает IDAcquireTag
```

<a id="sym-364624"></a>

## FNiagaraDataSet::SetIDAcquireTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 314 · function

```
void FNiagaraDataSet::SetIDAcquireTag(int32 InTag)
```

Выполняет присваивание IDAcquireTag из InTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 314–314

```
314 Записывает в IDAcquireTag значение InTag
```

<a id="sym-364625"></a>

## FNiagaraDataSet::GetGPUFreeIDs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 315 · function

```
FRWBuffer & FNiagaraDataSet::GetGPUFreeIDs()
```

Границы Ctags · строки 315–315

```
315 Возвращает GPUFreeIDs
```

<a id="sym-364626"></a>

## FNiagaraDataSet::GetGPUNumAllocatedIDs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 316 · function

```
uint32 FNiagaraDataSet::GetGPUNumAllocatedIDs() const
```

AST · строки 316–316

```
316 Возвращает GPUNumAllocatedIDs
```

<a id="sym-364627"></a>

## FNiagaraDataSet::GetVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 318 · function

```
const TArray<FNiagaraVariableBase> & FNiagaraDataSet::GetVariables() const
```

Границы Ctags · строки 318–318

```
318 Возвращает CompiledData->Variables
```

<a id="sym-364628"></a>

## FNiagaraDataSet::GetNumVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 319 · function

```
uint32 FNiagaraDataSet::GetNumVariables() const
```

Возвращает результат CompiledData->Variables.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает CompiledData->Variables.Num()
```

<a id="sym-364629"></a>

## FNiagaraDataSet::HasVariable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 320 · function

```
bool FNiagaraDataSet::HasVariable(const FNiagaraVariableBase & Var) const
```

Возвращает результат CompiledData->Variables.Contains с аргументами Var. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает CompiledData->Variables.Contains(Var)
```

<a id="sym-364630"></a>

## FNiagaraDataSet::HasVariable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 321 · function

```
bool FNiagaraDataSet::HasVariable(const FName & Name) const
```

AST · строки 321–321

```
321 Возвращает CompiledData->Variables.FindByPredicate([&](const FNiagaraVariableBase& VarInfo) { return VarInfo.GetName() == Name; }) != nullptr
```

<a id="sym-364631"></a>

## FNiagaraDataSet::HasVariable::__anonc6ceb8f30102

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 321 · function

```
FNiagaraDataSet::HasVariable::__anonc6ceb8f30102(const FNiagaraVariableBase& VarInfo)
```

Лямбда AST · строки 321–321

```
321 Захват лямбды — [&]
321 Возвращает VarInfo.GetName() == Name
```

<a id="sym-364632"></a>

## FNiagaraDataSet::GetNumFloatComponents

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 322 · function

```
uint32 FNiagaraDataSet::GetNumFloatComponents() const
```

AST · строки 322–322

```
322 Возвращает CompiledData->TotalFloatComponents
```

<a id="sym-364633"></a>

## FNiagaraDataSet::GetNumInt32Components

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 323 · function

```
uint32 FNiagaraDataSet::GetNumInt32Components() const
```

AST · строки 323–323

```
323 Возвращает CompiledData->TotalInt32Components
```

<a id="sym-364634"></a>

## FNiagaraDataSet::GetNumHalfComponents

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 324 · function

```
uint32 FNiagaraDataSet::GetNumHalfComponents() const
```

AST · строки 324–324

```
324 Возвращает CompiledData->TotalHalfComponents
```

<a id="sym-364635"></a>

## FNiagaraDataSet::GetVariableLayouts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 326 · function

```
const TArray<FNiagaraVariableLayoutInfo> & FNiagaraDataSet::GetVariableLayouts() const
```

Границы Ctags · строки 326–326

```
326 Возвращает CompiledData->VariableLayouts
```

<a id="sym-364636"></a>

## FNiagaraDataSet::GetVariableLayout

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 327 · prototype

```
const FNiagaraVariableLayoutInfo * FNiagaraDataSet::GetVariableLayout(const FNiagaraVariableBase & Var) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372374)

<a id="sym-364637"></a>

## FNiagaraDataSet::GetVariableComponentOffsets

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 328 · prototype

```
bool FNiagaraDataSet::GetVariableComponentOffsets(const FNiagaraVariableBase & Var,int32 & FloatStart,int32 & IntStart,int32 & HalfStart) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372375)

<a id="sym-364638"></a>

## FNiagaraDataSet::CopyTo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 330 · prototype

```
void FNiagaraDataSet::CopyTo(FNiagaraDataSet & Other,int32 StartIdx=0,int32 NumInstances=INDEX_NONE,bool bResetOther=true) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372376)

<a id="sym-364639"></a>

## FNiagaraDataSet::CopyFromGPUReadback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 332 · prototype

```
void FNiagaraDataSet::CopyFromGPUReadback(const float * GPUReadBackFloat,const int * GPUReadBackInt,const FFloat16 * GPUReadBackHalf,int32 StartIdx=0,int32 NumInstances=INDEX_NONE,uint32 FloatStride=0,uint32 IntStride=0,uint32 HalfStride=0)
```

[Разбор связанной реализации](symbols-0373.md#sym-372377)

<a id="sym-364640"></a>

## FNiagaraDataSet::CheckForNaNs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 334 · prototype

```
void FNiagaraDataSet::CheckForNaNs() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372371)

<a id="sym-364641"></a>

## FNiagaraDataSet::Dump

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 336 · prototype

```
void FNiagaraDataSet::Dump(int32 StartIndex,int32 NumInstances,const FString & Label,const FName & SortParameterKey=FName ()) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372372)

<a id="sym-364642"></a>

## FNiagaraDataSet::IsCurrentDataValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 338 · function

```
bool FNiagaraDataSet::IsCurrentDataValid() const
```

Результат определяет оператор != для левого операнда CurrentData и правого операнда nullptr.

AST · строки 338–338

```
338 Возвращает CurrentData != nullptr
```

<a id="sym-364643"></a>

## FNiagaraDataSet::GetCurrentData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 339 · function

```
FNiagaraDataBuffer * FNiagaraDataSet::GetCurrentData() const
```

AST · строки 339–339

```
339 Возвращает CurrentData
```

<a id="sym-364644"></a>

## FNiagaraDataSet::GetDestinationData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 340 · function

```
FNiagaraDataBuffer * FNiagaraDataSet::GetDestinationData() const
```

AST · строки 340–340

```
340 Возвращает DestinationData
```

<a id="sym-364645"></a>

## FNiagaraDataSet::GetCurrentDataChecked

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 342 · function

```
FNiagaraDataBuffer & FNiagaraDataSet::GetCurrentDataChecked() const
```

Границы Ctags · строки 342–346

```
344 Вызывает check(CurrentData)
345 Возвращает *CurrentData
```

<a id="sym-364646"></a>

## FNiagaraDataSet::GetDestinationDataChecked

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 348 · function

```
FNiagaraDataBuffer & FNiagaraDataSet::GetDestinationDataChecked() const
```

Границы Ctags · строки 348–352

```
350 Вызывает check(DestinationData)
351 Возвращает *DestinationData
```

<a id="sym-364647"></a>

## FNiagaraDataSet::AllocateGPUFreeIDs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 354 · prototype

```
void FNiagaraDataSet::AllocateGPUFreeIDs(uint32 InNumInstances,FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,const TCHAR * DebugSimName)
```

[Разбор связанной реализации](symbols-0373.md#sym-372373)

<a id="sym-364648"></a>

## FNiagaraDataSet::SetMaxInstanceCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 356 · function

```
void FNiagaraDataSet::SetMaxInstanceCount(uint32 InMaxInstanceCount)
```

Выполняет присваивание MaxInstanceCount из InMaxInstanceCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–356

```
356 Записывает в MaxInstanceCount значение InMaxInstanceCount
```

<a id="sym-364649"></a>

## FNiagaraDataSet::SetMaxAllocationCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 357 · function

```
void FNiagaraDataSet::SetMaxAllocationCount(uint32 InMaxAllocationCount)
```

Выполняет присваивание MaxAllocationCount из InMaxAllocationCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–357

```
357 Записывает в MaxAllocationCount значение InMaxAllocationCount
```

<a id="sym-364650"></a>

## FNiagaraDataSet::GetMaxInstanceCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 358 · function

```
uint32 FNiagaraDataSet::GetMaxInstanceCount() const
```

AST · строки 358–358

```
358 Возвращает MaxInstanceCount
```

<a id="sym-364651"></a>

## FNiagaraDataSet::GetMaxAllocationCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 359 · function

```
uint32 FNiagaraDataSet::GetMaxAllocationCount() const
```

AST · строки 359–359

```
359 Возвращает MaxAllocationCount
```

<a id="sym-364652"></a>

## FNiagaraDataSet::GetCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 361 · function

```
const FNiagaraDataSetCompiledData & FNiagaraDataSet::GetCompiledData() const
```

Границы Ctags · строки 361–361

```
361 Вызывает check(CompiledData.Get() != nullptr)
361 Возвращает *CompiledData.Get()
```

<a id="sym-364653"></a>

## FNiagaraDataSet::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 366 · prototype

```
void FNiagaraDataSet::Reset()
```

[Разбор связанной реализации](symbols-0373.md#sym-372361)

<a id="sym-364654"></a>

## FNiagaraDataSet::ResetBuffersInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 368 · prototype

```
void FNiagaraDataSet::ResetBuffersInternal()
```

[Разбор связанной реализации](symbols-0373.md#sym-372364)

<a id="sym-364655"></a>

## FNiagaraDataSet::CheckCorrectThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 370 · function

```
void FNiagaraDataSet::CheckCorrectThread() const
```

AST · строки 370–380

```
374 Ветка препроцессора — #if DO_GUARD_SLOW
375   Объявляет — ENiagaraSimTarget SimTarget = GetSimTarget();
376   Объявляет — bool CPUSimOK = (SimTarget == ENiagaraSimTarget::CPUSim && !IsInRenderingThread());
377   Объявляет — bool GPUSimOK = (SimTarget == ENiagaraSimTarget::GPUComputeSim && IsInRenderingThread());
378   Вызывает checkfSlow(!GIsThreadedRendering || CPUSimOK || GPUSimOK, TEXT("NiagaraDataSet function being called on incorrect thread."))
```

<a id="sym-364656"></a>

## FNiagaraDataVariableIterator::FNiagaraDataVariableIterator

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 439 · function

```
FNiagaraDataVariableIterator::FNiagaraDataVariableIterator(const FNiagaraDataBuffer * InData,uint32 StartIdx=0)
```

AST · строки 439–444

```
440 Инициализирует — : Data(InData) , CurrIdx(StartIdx)
443 Вызывает FNiagaraVariable::ConvertFromBaseArray(Data->GetOwner()->GetVariables(), Variables)
```

<a id="sym-364657"></a>

## FNiagaraDataVariableIterator::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 446 · function

```
void FNiagaraDataVariableIterator::Get()
```

AST · строки 446–480

```
448 Объявляет — const TArray<FNiagaraVariableLayoutInfo>& VarLayouts = Data->GetOwner()->GetVariableLayouts();
449 Цикл — for (int32 VarIdx = 0; VarIdx < Variables.Num(); ++VarIdx)
451   Объявляет — FNiagaraVariable& Var = Variables[VarIdx];
452   Объявляет — const FNiagaraVariableLayoutInfo& Layout = VarLayouts[VarIdx];
453   Вызывает Var.AllocateData()
454   Объявляет — const uint8* ValuePtr = Var.GetData();
456   Цикл — for (uint32 CompIdx = 0; CompIdx < Layout.GetNumFloatComponents(); ++CompIdx)
458     Объявляет — uint32 CompBufferOffset = Layout.GetFloatComponentStart() + CompIdx;
459     Объявляет — const float* Src = Data->GetInstancePtrFloat(CompBufferOffset, CurrIdx);
460     Объявляет — float* Dst = (float*)(ValuePtr + Layout.LayoutInfo.GetFloatComponentByteOffset(CompIdx));
461     Записывает в *Dst значение *Src
464   Цикл — for (uint32 CompIdx = 0; CompIdx < Layout.GetNumInt32Components(); ++CompIdx)
466     Объявляет — uint32 CompBufferOffset = Layout.GetInt32ComponentStart() + CompIdx;
467     Объявляет — const int32* Src = Data->GetInstancePtrInt32(CompBufferOffset, CurrIdx);
468     Объявляет — int32* Dst = (int32*)(ValuePtr + Layout.LayoutInfo.GetInt32ComponentByteOffset(CompIdx));
469     Записывает в *Dst значение *Src
472   Цикл — for (uint32 CompIdx = 0; CompIdx < Layout.GetNumHalfComponents(); ++CompIdx)
474     Объявляет — uint32 CompBufferOffset = Layout.GetHalfComponentStart() + CompIdx;
475     Объявляет — const FFloat16* Src = Data->GetInstancePtrHalf(CompBufferOffset, CurrIdx);
476     Объявляет — FFloat16* Dst = (FFloat16*)(ValuePtr + Layout.LayoutInfo.GetHalfComponentByteOffset(CompIdx));
477     Записывает в *Dst значение *Src
```

<a id="sym-364658"></a>

## FNiagaraDataVariableIterator::Advance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 482 · function

```
void FNiagaraDataVariableIterator::Advance()
```

AST · строки 482–482

```
482 Операция — ++CurrIdx
```

<a id="sym-364659"></a>

## FNiagaraDataVariableIterator::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 483 · function

```
bool FNiagaraDataVariableIterator::IsValid() const
```

AST · строки 483–483

```
483 Возвращает Data && CurrIdx < Data->GetNumInstances()
```

<a id="sym-364660"></a>

## FNiagaraDataVariableIterator::GetCurrIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 484 · function

```
uint32 FNiagaraDataVariableIterator::GetCurrIndex() const
```

AST · строки 484–484

```
484 Возвращает CurrIdx
```

<a id="sym-364661"></a>

## FNiagaraDataVariableIterator::GetVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 485 · function

```
const TArray<FNiagaraVariable> & FNiagaraDataVariableIterator::GetVariables() const
```

Границы Ctags · строки 485–485

```
485 Возвращает Variables
```

<a id="sym-364662"></a>

## FScopedNiagaraDataSetGPUReadback::FScopedNiagaraDataSetGPUReadback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 503 · function

```
FScopedNiagaraDataSetGPUReadback::FScopedNiagaraDataSetGPUReadback()
```

AST · строки 503–503

```
503 Пустое тело функции.
```

<a id="sym-364663"></a>

## FScopedNiagaraDataSetGPUReadback::~FScopedNiagaraDataSetGPUReadback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 504 · function

```
FScopedNiagaraDataSetGPUReadback::~FScopedNiagaraDataSetGPUReadback()
```

AST · строки 504–511

```
506 Если (DataBuffer != nullptr)
508   Вызывает DataBuffer->FloatData.Empty()
509   Вызывает DataBuffer->Int32Data.Empty()
```

<a id="sym-364664"></a>

## FScopedNiagaraDataSetGPUReadback::ReadbackData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 513 · prototype

```
void FScopedNiagaraDataSetGPUReadback::ReadbackData(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface,FNiagaraDataSet * InDataSet)
```

[Разбор связанной реализации](symbols-0373.md#sym-372397)

<a id="sym-364665"></a>

## FScopedNiagaraDataSetGPUReadback::GetNumInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 514 · function

```
uint32 FScopedNiagaraDataSetGPUReadback::GetNumInstances() const
```

AST · строки 514–514

```
514 Вызывает check(DataSet != nullptr)
514 Возвращает NumInstances
```

<a id="sym-364666"></a>

## FNiagaraDataBuffer::CheckUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 526 · function

```
void FNiagaraDataBuffer::CheckUsage(bool bReadOnly) const
```

AST · строки 526–536

```
528 Вызывает checkSlow(Owner)
532 Вызывает checkSlow( (Owner->GetSimTarget() == ENiagaraSimTarget::CPUSim && (IsInGameThread() || bReadOnly || !GIsThreadedRendering || !IsInRenderingThread())) || (Owner->GetSimTarget() == ENiagaraSimTarget::GPUComputeSim && IsInParallelRenderingThread()) )
```

<a id="sym-364667"></a>

## NiagaraDataSetPrivate::GetCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 540 · function

```
const FNiagaraDataSetCompiledData & NiagaraDataSetPrivate::GetCompiledData(const FNiagaraDataSet & DataSet)
```

Возвращает результат DataSet.GetCompiledData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 540–543

```
542 Возвращает DataSet.GetCompiledData()
```

<a id="sym-364668"></a>

## NiagaraDataSetPrivate::GetCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 545 · function

```
const FNiagaraDataSetCompiledData & NiagaraDataSetPrivate::GetCompiledData(const FNiagaraDataBuffer * DataBuffer)
```

Границы Ctags · строки 545–548

```
547 Возвращает DataBuffer->GetOwner()->GetCompiledData()
```

<a id="sym-364669"></a>

## NiagaraDataSetPrivate::GetCurrentData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 550 · function

```
FNiagaraDataBuffer * NiagaraDataSetPrivate::GetCurrentData(const FNiagaraDataSet & DataSet)
```

Возвращает результат DataSet.GetCurrentData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает DataSet.GetCurrentData()
```

<a id="sym-364670"></a>

## NiagaraDataSetPrivate::GetDestinationData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 555 · function

```
FNiagaraDataBuffer * NiagaraDataSetPrivate::GetDestinationData(const FNiagaraDataSet & DataSet)
```

Возвращает результат DataSet.GetDestinationData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает DataSet.GetDestinationData()
```

<a id="sym-364671"></a>

## NiagaraDataSetPrivate::GetComponentPtrFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 560 · function

```
uint8 * NiagaraDataSetPrivate::GetComponentPtrFloat(FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

Возвращает результат DataBuffer->GetComponentPtrFloat с аргументами ComponentIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает DataBuffer->GetComponentPtrFloat(ComponentIdx)
```

<a id="sym-364672"></a>

## NiagaraDataSetPrivate::GetComponentPtrHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 565 · function

```
uint8 * NiagaraDataSetPrivate::GetComponentPtrHalf(FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

Возвращает результат DataBuffer->GetComponentPtrHalf с аргументами ComponentIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает DataBuffer->GetComponentPtrHalf(ComponentIdx)
```

<a id="sym-364673"></a>

## NiagaraDataSetPrivate::GetComponentPtrInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 570 · function

```
uint8 * NiagaraDataSetPrivate::GetComponentPtrInt32(FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

Возвращает результат DataBuffer->GetComponentPtrInt32 с аргументами ComponentIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает DataBuffer->GetComponentPtrInt32(ComponentIdx)
```

<a id="sym-364674"></a>

## NiagaraDataSetPrivate::GetComponentPtrFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 575 · function

```
const uint8 * NiagaraDataSetPrivate::GetComponentPtrFloat(const FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

Возвращает результат DataBuffer->GetComponentPtrFloat с аргументами ComponentIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает DataBuffer->GetComponentPtrFloat(ComponentIdx)
```

<a id="sym-364675"></a>

## NiagaraDataSetPrivate::GetComponentPtrHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 580 · function

```
const uint8 * NiagaraDataSetPrivate::GetComponentPtrHalf(const FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

Возвращает результат DataBuffer->GetComponentPtrHalf с аргументами ComponentIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает DataBuffer->GetComponentPtrHalf(ComponentIdx)
```

<a id="sym-364676"></a>

## NiagaraDataSetPrivate::GetComponentPtrInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 585 · function

```
const uint8 * NiagaraDataSetPrivate::GetComponentPtrInt32(const FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

Возвращает результат DataBuffer->GetComponentPtrInt32 с аргументами ComponentIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает DataBuffer->GetComponentPtrInt32(ComponentIdx)
```

<a id="sym-364677"></a>

## NiagaraDataSetPrivate::GetNumInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 590 · function

```
uint32 NiagaraDataSetPrivate::GetNumInstances(const FNiagaraDataBuffer * DataBuffer)
```

Возвращает результат DataBuffer->GetNumInstances без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает DataBuffer->GetNumInstances()
```

<a id="sym-364678"></a>

## NiagaraDataSetPrivate::GetComponentStride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSet.h, строка 595 · function

```
uint32 NiagaraDataSetPrivate::GetComponentStride(const FNiagaraDataBuffer * DataBuffer)
```

AST · строки 595–598

```
597 Возвращает DataBuffer->GetFloatStride() / sizeof(float)
```

<a id="sym-364679"></a>

## NiagaraDataSetPrivate::GetCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 16 · prototype

```
const FNiagaraDataSetCompiledData & NiagaraDataSetPrivate::GetCompiledData(const FNiagaraDataSet & DataSet)
```

[Разбор связанной реализации](symbols-0365.md#sym-364667)

<a id="sym-364680"></a>

## NiagaraDataSetPrivate::GetCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 17 · prototype

```
const FNiagaraDataSetCompiledData & NiagaraDataSetPrivate::GetCompiledData(const FNiagaraDataBuffer * DataBuffer)
```

[Разбор связанной реализации](symbols-0365.md#sym-364668)

<a id="sym-364681"></a>

## NiagaraDataSetPrivate::GetCurrentData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 18 · prototype

```
FNiagaraDataBuffer * NiagaraDataSetPrivate::GetCurrentData(const FNiagaraDataSet & DataSet)
```

[Разбор связанной реализации](symbols-0365.md#sym-364669)

<a id="sym-364682"></a>

## NiagaraDataSetPrivate::GetDestinationData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 19 · prototype

```
FNiagaraDataBuffer * NiagaraDataSetPrivate::GetDestinationData(const FNiagaraDataSet & DataSet)
```

[Разбор связанной реализации](symbols-0365.md#sym-364670)

<a id="sym-364683"></a>

## NiagaraDataSetPrivate::GetComponentPtrFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 20 · prototype

```
uint8 * NiagaraDataSetPrivate::GetComponentPtrFloat(FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

[Разбор связанной реализации](symbols-0365.md#sym-364671)

<a id="sym-364684"></a>

## NiagaraDataSetPrivate::GetComponentPtrHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 21 · prototype

```
uint8 * NiagaraDataSetPrivate::GetComponentPtrHalf(FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

[Разбор связанной реализации](symbols-0365.md#sym-364672)

<a id="sym-364685"></a>

## NiagaraDataSetPrivate::GetComponentPtrInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 22 · prototype

```
uint8 * NiagaraDataSetPrivate::GetComponentPtrInt32(FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

[Разбор связанной реализации](symbols-0365.md#sym-364673)

<a id="sym-364686"></a>

## NiagaraDataSetPrivate::GetComponentPtrFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 23 · prototype

```
const uint8 * NiagaraDataSetPrivate::GetComponentPtrFloat(const FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

[Разбор связанной реализации](symbols-0365.md#sym-364674)

<a id="sym-364687"></a>

## NiagaraDataSetPrivate::GetComponentPtrHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 24 · prototype

```
const uint8 * NiagaraDataSetPrivate::GetComponentPtrHalf(const FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

[Разбор связанной реализации](symbols-0365.md#sym-364675)

<a id="sym-364688"></a>

## NiagaraDataSetPrivate::GetComponentPtrInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 25 · prototype

```
const uint8 * NiagaraDataSetPrivate::GetComponentPtrInt32(const FNiagaraDataBuffer * DataBuffer,uint32 ComponentIdx)
```

[Разбор связанной реализации](symbols-0365.md#sym-364676)

<a id="sym-364689"></a>

## NiagaraDataSetPrivate::GetNumInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 26 · prototype

```
uint32 NiagaraDataSetPrivate::GetNumInstances(const FNiagaraDataBuffer * DataBuffer)
```

[Разбор связанной реализации](symbols-0365.md#sym-364677)

<a id="sym-364690"></a>

## NiagaraDataSetPrivate::GetComponentStride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 27 · prototype

```
uint32 NiagaraDataSetPrivate::GetComponentStride(const FNiagaraDataBuffer * DataBuffer)
```

[Разбор связанной реализации](symbols-0365.md#sym-364678)

<a id="sym-364691"></a>

## FNiagaraDataSetAccessor::FNiagaraDataSetAccessor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 34 · function

```
FNiagaraDataSetAccessor::FNiagaraDataSetAccessor()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-364692"></a>

## FNiagaraDataSetAccessor::FNiagaraDataSetAccessor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 35 · function

```
FNiagaraDataSetAccessor::FNiagaraDataSetAccessor(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 35–35

```
35 Вызывает FNiagaraDataSetAccessorTypeInfo<TType>::TAccessorBaseClass::Init(NiagaraDataSetPrivate::GetCompiledData(DataSet), VariableName)
```

<a id="sym-364693"></a>

## FNiagaraDataSetAccessor::FNiagaraDataSetAccessor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 36 · function

```
FNiagaraDataSetAccessor::FNiagaraDataSetAccessor(const FNiagaraDataBuffer * DataBuffer,const FName VariableName)
```

AST · строки 36–36

```
36 Вызывает FNiagaraDataSetAccessorTypeInfo<TType>::TAccessorBaseClass::Init(NiagaraDataSetPrivate::GetCompiledData(DataBuffer), VariableName)
```

<a id="sym-364694"></a>

## FNiagaraDataSetAccessor::FNiagaraDataSetAccessor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 37 · function

```
FNiagaraDataSetAccessor::FNiagaraDataSetAccessor(const FNiagaraDataSetCompiledData & DataSetCompiledData,const FName VariableName)
```

AST · строки 37–37

```
37 Вызывает FNiagaraDataSetAccessorTypeInfo<TType>::TAccessorBaseClass::Init(DataSetCompiledData, VariableName)
```

<a id="sym-364695"></a>

## FNiagaraDataSetReaderFloat::FNiagaraDataSetReaderFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 49 · function

```
FNiagaraDataSetReaderFloat::FNiagaraDataSetReaderFloat()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-364696"></a>

## FNiagaraDataSetReaderFloat::FNiagaraDataSetReaderFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 51 · function

```
FNiagaraDataSetReaderFloat::FNiagaraDataSetReaderFloat(const FNiagaraDataBuffer * DataBuffer,bool bInIsFloat,int32 ComponentIndex)
```

AST · строки 51–65

```
52 Инициализирует — : bIsFloat(bInIsFloat)
54 Объявляет — using namespace NiagaraDataSetPrivate;
55 Если (DataBuffer != nullptr && ComponentIndex != INDEX_NONE)
57   Вызывает checkf(bInIsFloat || bSupportsHalf, TEXT("Must be float if we do not support halfs, how has this happened?"))
58   Записывает в bIsValid значение true
59   Цикл — for (int i = 0; i < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements; ++i)
61     Записывает в ComponentData[i] значение bIsFloat ? GetComponentPtrFloat(DataBuffer, ComponentIndex + i) : GetComponentPtrHalf(DataBuffer, ComponentIndex + i)
63   Записывает в NumInstances значение GetNumInstances(DataBuffer)
```

<a id="sym-364697"></a>

## FNiagaraDataSetReaderFloat::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 67 · function

```
bool FNiagaraDataSetReaderFloat::IsValid() const
```

AST · строки 67–67

```
67 Возвращает bIsValid
```

<a id="sym-364698"></a>

## FNiagaraDataSetReaderFloat::operator []

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 69 · function

```
TType FNiagaraDataSetReaderFloat::operator [](int32 Index) const
```

Возвращает результат Get с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Get(Index)
```

<a id="sym-364699"></a>

## FNiagaraDataSetReaderFloat::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 74 · function

```
TType FNiagaraDataSetReaderFloat::Get(int Index) const
```

AST · строки 74–93

```
76 Вызывает check(bIsValid && Index <= NumInstances)
77 Объявляет — TType Value;
78 Если (!bSupportsHalf || bIsFloat)
80   Цикл — for (int i = 0; i < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements; ++i)
82     Записывает в reinterpret_cast<float*>(&Value)[i] значение reinterpret_cast<const float*>(ComponentData[i])[Index]
85 Иначе
87   Цикл — for (int i = 0; i < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements; ++i)
89     Записывает в reinterpret_cast<float*>(&Value)[i] значение FPlatformMath::LoadHalf(&reinterpret_cast<const uint16*>(ComponentData[i])[Index])
92 Возвращает Value
```

<a id="sym-364700"></a>

## FNiagaraDataSetReaderFloat::GetSafe

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 95 · function

```
TType FNiagaraDataSetReaderFloat::GetSafe(int Index,const TType & Default) const
```

AST · строки 95–102

```
97 Если (bIsValid && (Index < NumInstances))
99   Возвращает Get(Index)
101 Возвращает Default
```

<a id="sym-364701"></a>

## FNiagaraDataSetReaderFloat::GetMaxElement

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 104 · function

```
float FNiagaraDataSetReaderFloat::GetMaxElement(int32 ElementIndex) const
```

AST · строки 104–126

```
106 Вызывает check(IsValid())
107 Вызывает check(ElementIndex < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements)
108 Если (!bSupportsHalf || bIsFloat)
110   Объявляет — float MaxValue = -FLT_MAX;
111   Цикл — for (int i = 0; i < NumInstances; ++i)
113     Записывает в MaxValue значение FMath::Max(MaxValue, reinterpret_cast<const float*>(ComponentData[ElementIndex])[i])
115   Возвращает MaxValue
117 Иначе
119   Объявляет — int16 MaxValue = static_cast<int16>(0xfc00u);
120   Цикл — for (int i = 0; i < NumInstances; ++i)
122     Записывает в MaxValue значение FMath::Max(MaxValue, reinterpret_cast<const int16*>(ComponentData[ElementIndex])[i])
124   Возвращает FPlatformMath::LoadHalf((uint16*)&MaxValue)
```

<a id="sym-364702"></a>

## FNiagaraDataSetReaderFloat::GetMinMaxElement

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 128 · function

```
void FNiagaraDataSetReaderFloat::GetMinMaxElement(int32 ElementIndex,float & MinValueOut,float & MaxValueOut) const
```

AST · строки 128–156

```
130 Вызывает check(IsValid())
131 Вызывает check(ElementIndex < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements)
132 Если (!bSupportsHalf || bIsFloat)
134   Объявляет — float MinValue = FLT_MAX;
135   Объявляет — float MaxValue = -FLT_MAX;
136   Цикл — for (int i = 0; i < NumInstances; ++i)
138     Записывает в MinValue значение FMath::Min(MinValue, reinterpret_cast<const float*>(ComponentData[ElementIndex])[i])
139     Записывает в MaxValue значение FMath::Max(MaxValue, reinterpret_cast<const float*>(ComponentData[ElementIndex])[i])
141   Записывает в MinValueOut значение MinValue
142   Записывает в MaxValueOut значение MaxValue
144 Иначе
146   Объявляет — int16 MinValue = static_cast<int16>(0x7c00u);
147   Объявляет — int16 MaxValue = static_cast<int16>(0xfc00u);
148   Цикл — for (int i = 0; i < NumInstances; ++i)
150     Записывает в MinValue значение FMath::Min(MinValue, reinterpret_cast<const int16*>(ComponentData[ElementIndex])[i])
151     Записывает в MaxValue значение FMath::Max(MaxValue, reinterpret_cast<const int16*>(ComponentData[ElementIndex])[i])
153   Записывает в MinValueOut значение FPlatformMath::LoadHalf((uint16*)&MinValue)
154   Записывает в MaxValueOut значение FPlatformMath::LoadHalf((uint16*)&MaxValue)
```

<a id="sym-364703"></a>

## FNiagaraDataSetReaderFloat::GetMax

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 158 · function

```
TType FNiagaraDataSetReaderFloat::GetMax() const
```

AST · строки 158–166

```
160 Объявляет — TType Value;
161 Цикл — for (int i = 0; i < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements; ++i)
163   Записывает в reinterpret_cast<float*>(&Value)[i] значение GetMaxElement(i)
165 Возвращает Value
```

<a id="sym-364704"></a>

## FNiagaraDataSetReaderFloat::GetMinMax

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 168 · function

```
void FNiagaraDataSetReaderFloat::GetMinMax(TType & Min,TType & Max) const
```

AST · строки 168–174

```
170 Цикл — for (int i = 0; i < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements; ++i)
172   Вызывает GetMinMaxElement(i, reinterpret_cast<float*>(&Min)[i], reinterpret_cast<float*>(&Max)[i])
```

<a id="sym-364705"></a>

## FNiagaraDataSetAccessorFloat::FNiagaraDataSetAccessorFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 192 · function

```
FNiagaraDataSetAccessorFloat::FNiagaraDataSetAccessorFloat()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-364706"></a>

## FNiagaraDataSetAccessorFloat::FNiagaraDataSetAccessorFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 193 · function

```
FNiagaraDataSetAccessorFloat::FNiagaraDataSetAccessorFloat(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 193–193

```
193 Вызывает Init(NiagaraDataSetPrivate::GetCompiledData(DataSet), VariableName)
```

<a id="sym-364707"></a>

## FNiagaraDataSetAccessorFloat::FNiagaraDataSetAccessorFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 194 · function

```
FNiagaraDataSetAccessorFloat::FNiagaraDataSetAccessorFloat(const FNiagaraDataBuffer * DataBuffer,const FName VariableName)
```

AST · строки 194–194

```
194 Вызывает Init(NiagaraDataSetPrivate::GetCompiledData(DataBuffer), VariableName)
```

<a id="sym-364708"></a>

## FNiagaraDataSetAccessorFloat::FNiagaraDataSetAccessorFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 195 · function

```
FNiagaraDataSetAccessorFloat::FNiagaraDataSetAccessorFloat(const FNiagaraDataSetCompiledData & DataSetCompiledData,const FName VariableName)
```

Передаёт управление Init с аргументами DataSetCompiledData, VariableName. Сам вызов записан как отдельная инструкция.

AST · строки 195–195

```
195 Вызывает Init(DataSetCompiledData, VariableName)
```

<a id="sym-364709"></a>

## FNiagaraDataSetAccessorFloat::FNiagaraDataSetAccessorFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 196 · function

```
FNiagaraDataSetAccessorFloat::FNiagaraDataSetAccessorFloat(const FNiagaraDataSetCompiledData * DataSetCompiledData,const FName VariableName)
```

Передаёт управление Init с аргументами DataSetCompiledData, VariableName. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает Init(DataSetCompiledData, VariableName)
```

<a id="sym-364710"></a>

## FNiagaraDataSetAccessorFloat::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 197 · function

```
void FNiagaraDataSetAccessorFloat::Init(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 197–197

```
197 Вызывает Init(NiagaraDataSetPrivate::GetCompiledData(DataSet), VariableName)
```

<a id="sym-364711"></a>

## FNiagaraDataSetAccessorFloat::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 199 · function

```
void FNiagaraDataSetAccessorFloat::Init(const FNiagaraDataSetCompiledData * DataSetCompiledData,const FName VariableName)
```

AST · строки 199–210

```
201 Если (DataSetCompiledData != nullptr)
203   Вызывает Init(*DataSetCompiledData, VariableName)
205 Иначе
207   Записывает в bIsFloat значение true
208   Записывает в ComponentIndex значение INDEX_NONE
```

<a id="sym-364712"></a>

## FNiagaraDataSetAccessorFloat::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 212 · function

```
void FNiagaraDataSetAccessorFloat::Init(const FNiagaraDataSetCompiledData & DataSetCompiledData,const FName VariableName)
```

AST · строки 212–244

```
214 Записывает в ComponentIndex значение INDEX_NONE
216 Объявляет — const int32 FloatVariableIndex = DataSetCompiledData.Variables.IndexOfByPredicate(FNiagaraVariableMatch(FNiagaraDataSetAccessorTypeInfo<TType>::GetFloatType(), VariableName));
217 Если (FloatVariableIndex != INDEX_NONE)
219   Записывает в bIsFloat значение true
220   Записывает в ComponentIndex значение DataSetCompiledData.VariableLayouts[FloatVariableIndex].GetFloatComponentStart()
221   Завершает вызов без значения
224 Если (FNiagaraDataSetAccessorTypeInfo<TType>::bSupportsAlternateType)
226   Объявляет — const int32 AlternateVariableIndex = DataSetCompiledData.Variables.IndexOfByPredicate(FNiagaraVariableMatch(FNiagaraDataSetAccessorTypeInfo<TType>::GetAlternateType(), VariableName));
227   Если (AlternateVariableIndex != INDEX_NONE)
229     Записывает в bIsFloat значение true
230     Записывает в ComponentIndex значение DataSetCompiledData.VariableLayouts[AlternateVariableIndex].GetFloatComponentStart()
231     Завершает вызов без значения
235 Если (FNiagaraDataSetAccessorTypeInfo<TType>::bSupportsHalf)
237   Объявляет — const int32 HalfVariableIndex = DataSetCompiledData.Variables.IndexOfByPredicate(FNiagaraVariableMatch(FNiagaraDataSetAccessorTypeInfo<TType>::GetHalfType(), VariableName));
238   Если (HalfVariableIndex != INDEX_NONE)
240     Записывает в bIsFloat значение false
241     Записывает в ComponentIndex значение DataSetCompiledData.VariableLayouts[HalfVariableIndex].GetHalfComponentStart()
```

<a id="sym-364713"></a>

## FNiagaraDataSetAccessorFloat::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 246 · function

```
bool FNiagaraDataSetAccessorFloat::IsValid() const
```

Результат определяет оператор != для левого операнда ComponentIndex и правого операнда INDEX_NONE.

AST · строки 246–246

```
246 Возвращает ComponentIndex != INDEX_NONE
```

<a id="sym-364714"></a>

## FNiagaraDataSetAccessorFloat::CreateReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 248 · function

```
FNiagaraDataSetReaderFloat<TType> FNiagaraDataSetAccessorFloat::CreateReader(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 248–248

```
248 Возвращает FNiagaraDataSetAccessorFloat<TType>(DataSet, VariableName).GetReader(DataSet)
```

<a id="sym-364715"></a>

## FNiagaraDataSetAccessorFloat::CreateReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 249 · function

```
FNiagaraDataSetReaderFloat<TType> FNiagaraDataSetAccessorFloat::CreateReader(const FNiagaraDataBuffer * DataBuffer,const FName VariableName)
```

AST · строки 249–249

```
249 Возвращает FNiagaraDataSetAccessorFloat<TType>(DataBuffer, VariableName).GetReader(DataBuffer)
```

<a id="sym-364716"></a>

## FNiagaraDataSetAccessorFloat::GetReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 252 · function

```
FNiagaraDataSetReaderFloat<TType> FNiagaraDataSetAccessorFloat::GetReader(const FNiagaraDataSet & DataSet) const
```

AST · строки 252–252

```
252 Возвращает FNiagaraDataSetReaderFloat<TType>(NiagaraDataSetPrivate::GetCurrentData(DataSet), bIsFloat, ComponentIndex)
```

<a id="sym-364717"></a>

## FNiagaraDataSetAccessorFloat::GetReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 253 · function

```
FNiagaraDataSetReaderFloat<TType> FNiagaraDataSetAccessorFloat::GetReader(const FNiagaraDataBuffer * Data) const
```

AST · строки 253–253

```
253 Возвращает FNiagaraDataSetReaderFloat<TType>(Data, bIsFloat, ComponentIndex)
```

<a id="sym-364718"></a>

## FNiagaraDataSetAccessorTypeInfo::GetFloatType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 269 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetFloatType()
```

Возвращает результат FNiagaraTypeDefinition::GetFloatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 269–269

```
269 Возвращает FNiagaraTypeDefinition::GetFloatDef()
```

<a id="sym-364719"></a>

## FNiagaraDataSetAccessorTypeInfo::GetHalfType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 270 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetHalfType()
```

Возвращает результат FNiagaraTypeDefinition::GetHalfDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 270–270

```
270 Возвращает FNiagaraTypeDefinition::GetHalfDef()
```

<a id="sym-364720"></a>

## FNiagaraDataSetAccessorTypeInfo::GetAlternateType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 271 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetAlternateType()
```

Возвращает результат FNiagaraTypeDefinition::GetFloatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 271–271

```
271 Возвращает FNiagaraTypeDefinition::GetFloatDef()
```

<a id="sym-364721"></a>

## FNiagaraDataSetAccessorTypeInfo::GetFloatType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 282 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetFloatType()
```

Возвращает результат FNiagaraTypeDefinition::GetVec2Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 282–282

```
282 Возвращает FNiagaraTypeDefinition::GetVec2Def()
```

<a id="sym-364722"></a>

## FNiagaraDataSetAccessorTypeInfo::GetHalfType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 283 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetHalfType()
```

Возвращает результат FNiagaraTypeDefinition::GetHalfVec2Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 283–283

```
283 Возвращает FNiagaraTypeDefinition::GetHalfVec2Def()
```

<a id="sym-364723"></a>

## FNiagaraDataSetAccessorTypeInfo::GetAlternateType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 284 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetAlternateType()
```

Возвращает результат FNiagaraTypeDefinition::GetVec2Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 284–284

```
284 Возвращает FNiagaraTypeDefinition::GetVec2Def()
```

<a id="sym-364724"></a>

## FNiagaraDataSetAccessorTypeInfo::GetFloatType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 295 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetFloatType()
```

Возвращает результат FNiagaraTypeDefinition::GetVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 295–295

```
295 Возвращает FNiagaraTypeDefinition::GetVec3Def()
```

<a id="sym-364725"></a>

## FNiagaraDataSetAccessorTypeInfo::GetHalfType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 296 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetHalfType()
```

Возвращает результат FNiagaraTypeDefinition::GetHalfVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 296–296

```
296 Возвращает FNiagaraTypeDefinition::GetHalfVec3Def()
```

<a id="sym-364726"></a>

## FNiagaraDataSetAccessorTypeInfo::GetAlternateType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 297 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetAlternateType()
```

Возвращает результат FNiagaraTypeDefinition::GetVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 297–297

```
297 Возвращает FNiagaraTypeDefinition::GetVec3Def()
```

<a id="sym-364727"></a>

## FNiagaraDataSetAccessorTypeInfo::GetFloatType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 308 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetFloatType()
```

Возвращает результат FNiagaraTypeDefinition::GetPositionDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 308–308

```
308 Возвращает FNiagaraTypeDefinition::GetPositionDef()
```

<a id="sym-364728"></a>

## FNiagaraDataSetAccessorTypeInfo::GetHalfType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 309 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetHalfType()
```

Возвращает результат FNiagaraTypeDefinition::GetHalfVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 309–309

```
309 Возвращает FNiagaraTypeDefinition::GetHalfVec3Def()
```

<a id="sym-364729"></a>

## FNiagaraDataSetAccessorTypeInfo::GetAlternateType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 310 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetAlternateType()
```

Возвращает результат FNiagaraTypeDefinition::GetVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 310–310

```
310 Возвращает FNiagaraTypeDefinition::GetVec3Def()
```

<a id="sym-364730"></a>

## FNiagaraDataSetAccessorTypeInfo::GetFloatType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 321 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetFloatType()
```

Возвращает результат FNiagaraTypeDefinition::GetVec4Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 321–321

```
321 Возвращает FNiagaraTypeDefinition::GetVec4Def()
```

<a id="sym-364731"></a>

## FNiagaraDataSetAccessorTypeInfo::GetHalfType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 322 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetHalfType()
```

Возвращает результат FNiagaraTypeDefinition::GetHalfVec4Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 322–322

```
322 Возвращает FNiagaraTypeDefinition::GetHalfVec4Def()
```

<a id="sym-364732"></a>

## FNiagaraDataSetAccessorTypeInfo::GetAlternateType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 323 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetAlternateType()
```

Возвращает результат FNiagaraTypeDefinition::GetVec4Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 323–323

```
323 Возвращает FNiagaraTypeDefinition::GetVec4Def()
```

<a id="sym-364733"></a>

## FNiagaraDataSetAccessorTypeInfo::GetFloatType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 334 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetFloatType()
```

Возвращает результат FNiagaraTypeDefinition::GetColorDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 334–334

```
334 Возвращает FNiagaraTypeDefinition::GetColorDef()
```

<a id="sym-364734"></a>

## FNiagaraDataSetAccessorTypeInfo::GetHalfType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 335 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetHalfType()
```

Возвращает результат FNiagaraTypeDefinition::GetHalfVec4Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 335–335

```
335 Возвращает FNiagaraTypeDefinition::GetHalfVec4Def()
```

<a id="sym-364735"></a>

## FNiagaraDataSetAccessorTypeInfo::GetAlternateType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 336 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetAlternateType()
```

Возвращает результат FNiagaraTypeDefinition::GetColorDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 336–336

```
336 Возвращает FNiagaraTypeDefinition::GetColorDef()
```

<a id="sym-364736"></a>

## FNiagaraDataSetAccessorTypeInfo::GetFloatType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 347 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetFloatType()
```

Возвращает результат FNiagaraTypeDefinition::GetQuatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 347–347

```
347 Возвращает FNiagaraTypeDefinition::GetQuatDef()
```

<a id="sym-364737"></a>

## FNiagaraDataSetAccessorTypeInfo::GetHalfType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 348 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetHalfType()
```

Возвращает результат FNiagaraTypeDefinition::GetHalfVec4Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 348–348

```
348 Возвращает FNiagaraTypeDefinition::GetHalfVec4Def()
```

<a id="sym-364738"></a>

## FNiagaraDataSetAccessorTypeInfo::GetAlternateType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 349 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetAlternateType()
```

Возвращает результат FNiagaraTypeDefinition::GetQuatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 349–349

```
349 Возвращает FNiagaraTypeDefinition::GetQuatDef()
```

<a id="sym-364739"></a>

## FNiagaraDataSetReaderInt32::FNiagaraDataSetReaderInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 358 · function

```
FNiagaraDataSetReaderInt32::FNiagaraDataSetReaderInt32()
```

AST · строки 358–358

```
358 Пустое тело функции.
```

<a id="sym-364740"></a>

## FNiagaraDataSetReaderInt32::FNiagaraDataSetReaderInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 360 · function

```
FNiagaraDataSetReaderInt32::FNiagaraDataSetReaderInt32(const FNiagaraDataBuffer * DataBuffer,int32 ComponentIndex)
```

AST · строки 360–372

```
362 Объявляет — using namespace NiagaraDataSetPrivate;
363 Если (DataBuffer != nullptr && ComponentIndex != INDEX_NONE)
365   Записывает в bIsValid значение true
366   Цикл — for (int i = 0; i < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements; ++i)
368     Записывает в ComponentData[i] значение GetComponentPtrInt32(DataBuffer, ComponentIndex + i)
370   Записывает в NumInstances значение GetNumInstances(DataBuffer)
```

<a id="sym-364741"></a>

## FNiagaraDataSetReaderInt32::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 374 · function

```
bool FNiagaraDataSetReaderInt32::IsValid() const
```

AST · строки 374–374

```
374 Возвращает bIsValid
```

<a id="sym-364742"></a>

## FNiagaraDataSetReaderInt32::operator []

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 376 · function

```
TType FNiagaraDataSetReaderInt32::operator [](int32 Index) const
```

Возвращает результат Get с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает Get(Index)
```

<a id="sym-364743"></a>

## FNiagaraDataSetReaderInt32::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 381 · function

```
TType FNiagaraDataSetReaderInt32::Get(int Index) const
```

AST · строки 381–390

```
383 Вызывает check(bIsValid && Index <= NumInstances)
384 Объявляет — TType Value;
385 Цикл — for (int i = 0; i < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements; ++i)
387   Записывает в reinterpret_cast<int32*>(&Value)[i] значение reinterpret_cast<const int32*>(ComponentData[i])[Index]
389 Возвращает Value
```

<a id="sym-364744"></a>

## FNiagaraDataSetReaderInt32::GetSafe

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 392 · function

```
TType FNiagaraDataSetReaderInt32::GetSafe(int Index,const TType & Default) const
```

AST · строки 392–399

```
394 Если (bIsValid && (Index < NumInstances))
396   Возвращает Get(Index)
398 Возвращает Default
```

<a id="sym-364745"></a>

## FNiagaraDataSetWriterInt32::FNiagaraDataSetWriterInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 410 · function

```
FNiagaraDataSetWriterInt32::FNiagaraDataSetWriterInt32()
```

AST · строки 410–410

```
410 Пустое тело функции.
```

<a id="sym-364746"></a>

## FNiagaraDataSetWriterInt32::FNiagaraDataSetWriterInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 412 · function

```
FNiagaraDataSetWriterInt32::FNiagaraDataSetWriterInt32(FNiagaraDataBuffer * DataBuffer,int32 ComponentIndex)
```

AST · строки 412–424

```
414 Объявляет — using namespace NiagaraDataSetPrivate;
415 Если (DataBuffer != nullptr && ComponentIndex != INDEX_NONE)
417   Записывает в bIsValid значение true
418   Цикл — for (int i = 0; i < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements; ++i)
420     Записывает в ComponentData[i] значение GetComponentPtrInt32(DataBuffer, ComponentIndex + i)
422   Записывает в NumInstances значение GetNumInstances(DataBuffer)
```

<a id="sym-364747"></a>

## FNiagaraDataSetWriterInt32::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 426 · function

```
bool FNiagaraDataSetWriterInt32::IsValid() const
```

AST · строки 426–426

```
426 Возвращает bIsValid
```

<a id="sym-364748"></a>

## FNiagaraDataSetWriterInt32::Set

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 428 · function

```
void FNiagaraDataSetWriterInt32::Set(int Index,const TType & Value)
```

AST · строки 428–435

```
430 Вызывает check(bIsValid && Index <= NumInstances)
431 Цикл — for (int i = 0; i < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements; ++i)
433   Записывает в reinterpret_cast<int32*>(ComponentData[i])[Index] значение reinterpret_cast<const int32*>(&Value)[i]
```

<a id="sym-364749"></a>

## FNiagaraDataSetWriterInt32::SetSafe

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 437 · function

```
void FNiagaraDataSetWriterInt32::SetSafe(int Index,const TType & Value)
```

AST · строки 437–446

```
439 Если (bIsValid && Index <= NumInstances)
441   Цикл — for (int i = 0; i < FNiagaraDataSetAccessorTypeInfo<TType>::NumElements; ++i)
443     Записывает в reinterpret_cast<int32*>(ComponentData[i])[Index] значение reinterpret_cast<const int32*>(&Value)[i]
```

<a id="sym-364750"></a>

## FNiagaraDataSetAccessorInt32::FNiagaraDataSetAccessorInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 462 · function

```
FNiagaraDataSetAccessorInt32::FNiagaraDataSetAccessorInt32()
```

AST · строки 462–462

```
462 Пустое тело функции.
```

<a id="sym-364751"></a>

## FNiagaraDataSetAccessorInt32::FNiagaraDataSetAccessorInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 463 · function

```
FNiagaraDataSetAccessorInt32::FNiagaraDataSetAccessorInt32(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 463–463

```
463 Вызывает Init(NiagaraDataSetPrivate::GetCompiledData(DataSet), VariableName)
```

<a id="sym-364752"></a>

## FNiagaraDataSetAccessorInt32::FNiagaraDataSetAccessorInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 464 · function

```
FNiagaraDataSetAccessorInt32::FNiagaraDataSetAccessorInt32(const FNiagaraDataBuffer * DataBuffer,const FName VariableName)
```

AST · строки 464–464

```
464 Вызывает Init(NiagaraDataSetPrivate::GetCompiledData(DataBuffer), VariableName)
```

<a id="sym-364753"></a>

## FNiagaraDataSetAccessorInt32::FNiagaraDataSetAccessorInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 465 · function

```
FNiagaraDataSetAccessorInt32::FNiagaraDataSetAccessorInt32(const FNiagaraDataSetCompiledData & DataSetCompiledData,const FName VariableName)
```

Передаёт управление Init с аргументами DataSetCompiledData, VariableName. Сам вызов записан как отдельная инструкция.

AST · строки 465–465

```
465 Вызывает Init(DataSetCompiledData, VariableName)
```

<a id="sym-364754"></a>

## FNiagaraDataSetAccessorInt32::FNiagaraDataSetAccessorInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 466 · function

```
FNiagaraDataSetAccessorInt32::FNiagaraDataSetAccessorInt32(const FNiagaraDataSetCompiledData * DataSetCompiledData,const FName VariableName)
```

Передаёт управление Init с аргументами DataSetCompiledData, VariableName. Сам вызов записан как отдельная инструкция.

AST · строки 466–466

```
466 Вызывает Init(DataSetCompiledData, VariableName)
```

<a id="sym-364755"></a>

## FNiagaraDataSetAccessorInt32::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 467 · function

```
void FNiagaraDataSetAccessorInt32::Init(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 467–467

```
467 Вызывает Init(NiagaraDataSetPrivate::GetCompiledData(DataSet), VariableName)
```

<a id="sym-364756"></a>

## FNiagaraDataSetAccessorInt32::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 469 · function

```
void FNiagaraDataSetAccessorInt32::Init(const FNiagaraDataSetCompiledData * DataSetCompiledData,const FName VariableName)
```

AST · строки 469–479

```
471 Если (DataSetCompiledData != nullptr)
473   Вызывает Init(*DataSetCompiledData, VariableName)
475 Иначе
477   Записывает в ComponentIndex значение INDEX_NONE
```

<a id="sym-364757"></a>

## FNiagaraDataSetAccessorInt32::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 481 · function

```
void FNiagaraDataSetAccessorInt32::Init(const FNiagaraDataSetCompiledData & DataSetCompiledData,const FName VariableName)
```

AST · строки 481–490

```
483 Записывает в ComponentIndex значение INDEX_NONE
485 Объявляет — const int32 VariableIndex = DataSetCompiledData.Variables.IndexOfByPredicate(FNiagaraVariableMatch(FNiagaraDataSetAccessorTypeInfo<TType>::GetIntType(), VariableName));
486 Если (VariableIndex != INDEX_NONE)
488   Записывает в ComponentIndex значение DataSetCompiledData.VariableLayouts[VariableIndex].GetInt32ComponentStart()
```

<a id="sym-364758"></a>

## FNiagaraDataSetAccessorInt32::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 492 · function

```
bool FNiagaraDataSetAccessorInt32::IsValid() const
```

Результат определяет оператор != для левого операнда ComponentIndex и правого операнда INDEX_NONE.

AST · строки 492–492

```
492 Возвращает ComponentIndex != INDEX_NONE
```

<a id="sym-364759"></a>

## FNiagaraDataSetAccessorInt32::CreateReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 494 · function

```
FNiagaraDataSetReaderInt32<TType> FNiagaraDataSetAccessorInt32::CreateReader(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 494–494

```
494 Возвращает FNiagaraDataSetAccessorInt32<TType>(DataSet, VariableName).GetReader(DataSet)
```

<a id="sym-364760"></a>

## FNiagaraDataSetAccessorInt32::CreateReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 495 · function

```
FNiagaraDataSetReaderInt32<TType> FNiagaraDataSetAccessorInt32::CreateReader(const FNiagaraDataBuffer * Data,const FName VariableName)
```

AST · строки 495–495

```
495 Возвращает FNiagaraDataSetAccessorInt32<TType>(Data, VariableName).GetReader(Data)
```

<a id="sym-364761"></a>

## FNiagaraDataSetAccessorInt32::CreateWriter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 496 · function

```
FNiagaraDataSetWriterInt32<TType> FNiagaraDataSetAccessorInt32::CreateWriter(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 496–496

```
496 Возвращает FNiagaraDataSetAccessorInt32<TType>(DataSet, VariableName).GetWriter(DataSet)
```

<a id="sym-364762"></a>

## FNiagaraDataSetAccessorInt32::GetReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 498 · function

```
FNiagaraDataSetReaderInt32<TType> FNiagaraDataSetAccessorInt32::GetReader(const FNiagaraDataSet & DataSet) const
```

AST · строки 498–498

```
498 Возвращает FNiagaraDataSetReaderInt32<TType>(NiagaraDataSetPrivate::GetCurrentData(DataSet), ComponentIndex)
```

<a id="sym-364763"></a>

## FNiagaraDataSetAccessorInt32::GetReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 499 · function

```
FNiagaraDataSetReaderInt32<TType> FNiagaraDataSetAccessorInt32::GetReader(const FNiagaraDataBuffer * Data) const
```

AST · строки 499–499

```
499 Возвращает FNiagaraDataSetReaderInt32<TType>(Data, ComponentIndex)
```

<a id="sym-364764"></a>

## FNiagaraDataSetAccessorInt32::GetWriter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 500 · function

```
FNiagaraDataSetWriterInt32<TType> FNiagaraDataSetAccessorInt32::GetWriter(const FNiagaraDataSet & DataSet) const
```

AST · строки 500–500

```
500 Возвращает FNiagaraDataSetWriterInt32<TType>(NiagaraDataSetPrivate::GetDestinationData(DataSet), ComponentIndex)
```

<a id="sym-364765"></a>

## FNiagaraDataSetAccessorTypeInfo::GetIntType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 512 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetIntType()
```

Возвращает результат FNiagaraTypeDefinition::GetIntDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 512–512

```
512 Возвращает FNiagaraTypeDefinition::GetIntDef()
```

<a id="sym-364766"></a>

## FNiagaraDataSetAccessorTypeInfo::GetIntType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 521 · function

```
const FNiagaraTypeDefinition & FNiagaraDataSetAccessorTypeInfo::GetIntType()
```

Возвращает результат FNiagaraTypeDefinition::GetBoolDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 521–521

```
521 Возвращает FNiagaraTypeDefinition::GetBoolDef()
```

<a id="sym-364767"></a>

## FNiagaraDataSetAccessorTypeInfo::GetIntType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 530 · function

```
FNiagaraTypeDefinition FNiagaraDataSetAccessorTypeInfo::GetIntType()
```

AST · строки 530–530

```
530 Возвращает FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetExecutionStateEnum())
```

<a id="sym-364768"></a>

## FNiagaraDataSetReaderStruct::FNiagaraDataSetReaderStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 540 · function

```
FNiagaraDataSetReaderStruct::FNiagaraDataSetReaderStruct()
```

AST · строки 540–540

```
540 Пустое тело функции.
```

<a id="sym-364769"></a>

## FNiagaraDataSetReaderStruct::FNiagaraDataSetReaderStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 542 · function

```
FNiagaraDataSetReaderStruct::FNiagaraDataSetReaderStruct(const FNiagaraDataBuffer * DataBuffer,int32 FloatComponentIndex,int32 Int32ComponentIndex)
```

AST · строки 542–554

```
544 Записывает в bIsValid значение DataBuffer != nullptr
545 Обновляет bIsValid операцией &= с (FNiagaraDataSetAccessorTypeInfo<TType>::NumFloatComponents == 0) || (FloatComponentIndex != INDEX_NONE)
546 Обновляет bIsValid операцией &= с (FNiagaraDataSetAccessorTypeInfo<TType>::NumInt32Components == 0) || (Int32ComponentIndex != INDEX_NONE)
547 Если (bIsValid)
549   Записывает в FloatComponents значение FNiagaraDataSetAccessorTypeInfo<TType>::NumFloatComponents > 0 ? reinterpret_cast<const float*>(NiagaraDataSetPrivate::GetComponentPtrFloat(DataBuffer, FloatComponentIndex)) : nullptr
550   Записывает в Int32Components значение FNiagaraDataSetAccessorTypeInfo<TType>::NumInt32Components > 0 ? reinterpret_cast<const int32*>(NiagaraDataSetPrivate::GetComponentPtrInt32(DataBuffer, Int32ComponentIndex)) : nullptr
551   Записывает в NumInstances значение NiagaraDataSetPrivate::GetNumInstances(DataBuffer)
552   Записывает в ComponentStride значение NiagaraDataSetPrivate::GetComponentStride(DataBuffer)
```

<a id="sym-364770"></a>

## FNiagaraDataSetReaderStruct::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 556 · function

```
bool FNiagaraDataSetReaderStruct::IsValid() const
```

AST · строки 556–556

```
556 Возвращает bIsValid
```

<a id="sym-364771"></a>

## FNiagaraDataSetReaderStruct::operator []

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 558 · function

```
TType FNiagaraDataSetReaderStruct::operator [](int32 Index) const
```

Возвращает результат Get с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает Get(Index)
```

<a id="sym-364772"></a>

## FNiagaraDataSetReaderStruct::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 563 · function

```
TType FNiagaraDataSetReaderStruct::Get(int Index) const
```

AST · строки 563–567

```
565 Вызывает check(bIsValid && Index <= NumInstances)
566 Возвращает FNiagaraDataSetAccessorTypeInfo<TType>::ReadStruct(Index, FloatComponents, Int32Components, ComponentStride)
```

<a id="sym-364773"></a>

## FNiagaraDataSetReaderStruct::GetSafe

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 569 · function

```
TType FNiagaraDataSetReaderStruct::GetSafe(int Index,const TType & Default) const
```

AST · строки 569–576

```
571 Если (bIsValid && (Index < NumInstances))
573   Возвращает Get(Index)
575 Возвращает Default
```

<a id="sym-364774"></a>

## FNiagaraDataSetReaderStruct::GetNumInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 578 · function

```
int32 FNiagaraDataSetReaderStruct::GetNumInstances() const
```

AST · строки 578–578

```
578 Возвращает NumInstances
```

<a id="sym-364775"></a>

## FNiagaraDataSetAccessorStruct::FNiagaraDataSetAccessorStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 595 · function

```
FNiagaraDataSetAccessorStruct::FNiagaraDataSetAccessorStruct()
```

AST · строки 595–595

```
595 Пустое тело функции.
```

<a id="sym-364776"></a>

## FNiagaraDataSetAccessorStruct::FNiagaraDataSetAccessorStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 596 · function

```
FNiagaraDataSetAccessorStruct::FNiagaraDataSetAccessorStruct(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 596–596

```
596 Вызывает Init(NiagaraDataSetPrivate::GetCompiledData(DataSet), VariableName)
```

<a id="sym-364777"></a>

## FNiagaraDataSetAccessorStruct::FNiagaraDataSetAccessorStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 597 · function

```
FNiagaraDataSetAccessorStruct::FNiagaraDataSetAccessorStruct(const FNiagaraDataSetCompiledData & DataSetCompiledData,const FName VariableName)
```

Передаёт управление Init с аргументами DataSetCompiledData, VariableName. Сам вызов записан как отдельная инструкция.

AST · строки 597–597

```
597 Вызывает Init(DataSetCompiledData, VariableName)
```

<a id="sym-364778"></a>

## FNiagaraDataSetAccessorStruct::FNiagaraDataSetAccessorStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 598 · function

```
FNiagaraDataSetAccessorStruct::FNiagaraDataSetAccessorStruct(const FNiagaraDataSetCompiledData * DataSetCompiledData,const FName VariableName)
```

Передаёт управление Init с аргументами DataSetCompiledData, VariableName. Сам вызов записан как отдельная инструкция.

AST · строки 598–598

```
598 Вызывает Init(DataSetCompiledData, VariableName)
```

<a id="sym-364779"></a>

## FNiagaraDataSetAccessorStruct::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 599 · function

```
void FNiagaraDataSetAccessorStruct::Init(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 599–599

```
599 Вызывает Init(NiagaraDataSetPrivate::GetCompiledData(DataSet), VariableName)
```

<a id="sym-364780"></a>

## FNiagaraDataSetAccessorStruct::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 601 · function

```
void FNiagaraDataSetAccessorStruct::Init(const FNiagaraDataSetCompiledData * DataSetCompiledData,const FName VariableName)
```

AST · строки 601–613

```
603 Если (DataSetCompiledData != nullptr)
605   Вызывает Init(*DataSetCompiledData, VariableName)
607 Иначе
609   Записывает в bIsValid значение false
610   Записывает в FloatComponentIndex значение INDEX_NONE
611   Записывает в Int32ComponentIndex значение INDEX_NONE
```

<a id="sym-364781"></a>

## FNiagaraDataSetAccessorStruct::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 615 · function

```
void FNiagaraDataSetAccessorStruct::Init(const FNiagaraDataSetCompiledData & DataSetCompiledData,const FName VariableName)
```

AST · строки 615–628

```
617 Записывает в bIsValid значение false
619 Объявляет — const int32 VariableIndex = DataSetCompiledData.Variables.IndexOfByPredicate(FNiagaraVariableMatch(FNiagaraDataSetAccessorTypeInfo<TType>::GetStructType(), VariableName));
620 Если (VariableIndex != INDEX_NONE)
622   Объявляет — const FNiagaraVariableLayoutInfo& VariableLayout = DataSetCompiledData.VariableLayouts[VariableIndex];
623   Вызывает ensure(VariableLayout.GetNumHalfComponents() == 0)
624   Записывает в bIsValid значение VariableLayout.GetNumHalfComponents() == 0
625   Записывает в FloatComponentIndex значение VariableLayout.GetFloatComponentStart()
626   Записывает в Int32ComponentIndex значение VariableLayout.GetInt32ComponentStart()
```

<a id="sym-364782"></a>

## FNiagaraDataSetAccessorStruct::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 630 · function

```
bool FNiagaraDataSetAccessorStruct::IsValid() const
```

AST · строки 630–630

```
630 Возвращает bIsValid
```

<a id="sym-364783"></a>

## FNiagaraDataSetAccessorStruct::CreateReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 632 · function

```
FNiagaraDataSetReaderStruct<TType> FNiagaraDataSetAccessorStruct::CreateReader(const FNiagaraDataSet & DataSet,const FName VariableName)
```

AST · строки 632–632

```
632 Возвращает FNiagaraDataSetAccessorStruct<TType>(DataSet, VariableName).GetReader(DataSet)
```

<a id="sym-364784"></a>

## FNiagaraDataSetAccessorStruct::GetReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 635 · function

```
FNiagaraDataSetReaderStruct<TType> FNiagaraDataSetAccessorStruct::GetReader(const FNiagaraDataSet & DataSet) const
```

AST · строки 635–635

```
635 Возвращает FNiagaraDataSetReaderStruct<TType>(NiagaraDataSetPrivate::GetCurrentData(DataSet), FloatComponentIndex, Int32ComponentIndex)
```

<a id="sym-364785"></a>

## FNiagaraDataSetAccessorStruct::GetReader

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 638 · function

```
FNiagaraDataSetReaderStruct<TType> FNiagaraDataSetAccessorStruct::GetReader(const FNiagaraDataBuffer * DataBuffer) const
```

AST · строки 638–638

```
638 Возвращает FNiagaraDataSetReaderStruct<TType>(DataBuffer, FloatComponentIndex, Int32ComponentIndex)
```

<a id="sym-364786"></a>

## FNiagaraDataSetAccessorTypeInfo::GetStructType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 652 · function

```
FNiagaraTypeDefinition FNiagaraDataSetAccessorTypeInfo::GetStructType()
```

AST · строки 652–652

```
652 Возвращает FNiagaraTypeDefinition(FNiagaraSpawnInfo::StaticStruct())
```

<a id="sym-364787"></a>

## FNiagaraDataSetAccessorTypeInfo::ReadStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 654 · function

```
FNiagaraSpawnInfo FNiagaraDataSetAccessorTypeInfo::ReadStruct(int32 InstanceIndex,const float * FloatComponents,const int32 * Int32Components,int32 ComponentStride)
```

AST · строки 654–662

```
656 Объявляет — FNiagaraSpawnInfo SpawnInfo;
657 Записывает в SpawnInfo.Count значение Int32Components[(ComponentStride * 0) + InstanceIndex]
658 Записывает в SpawnInfo.InterpStartDt значение FloatComponents[(ComponentStride * 0) + InstanceIndex]
659 Записывает в SpawnInfo.IntervalDt значение FloatComponents[(ComponentStride * 1) + InstanceIndex]
660 Записывает в SpawnInfo.SpawnGroup значение Int32Components[(ComponentStride * 1) + InstanceIndex]
661 Возвращает SpawnInfo
```

<a id="sym-364788"></a>

## FNiagaraDataSetAccessorTypeInfo::GetStructType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 672 · function

```
FNiagaraTypeDefinition FNiagaraDataSetAccessorTypeInfo::GetStructType()
```

AST · строки 672–672

```
672 Возвращает FNiagaraTypeDefinition(FNiagaraID::StaticStruct())
```

<a id="sym-364789"></a>

## FNiagaraDataSetAccessorTypeInfo::ReadStruct

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetAccessor.h, строка 674 · function

```
FNiagaraID FNiagaraDataSetAccessorTypeInfo::ReadStruct(int32 InstanceIndex,const float * FloatComponents,const int32 * Int32Components,int32 ComponentStride)
```

AST · строки 674–680

```
676 Объявляет — FNiagaraID NiagaraID;
677 Записывает в NiagaraID.Index значение Int32Components[(ComponentStride * 0) + InstanceIndex]
678 Записывает в NiagaraID.AcquireTag значение Int32Components[(ComponentStride * 1) + InstanceIndex]
679 Возвращает NiagaraID
```

<a id="sym-364790"></a>

## FNiagaraVariableLayoutInfo::GetFloatComponentStart

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 27 · function

```
uint32 FNiagaraVariableLayoutInfo::GetFloatComponentStart() const
```

AST · строки 27–27

```
27 Возвращает FloatComponentStart
```

<a id="sym-364791"></a>

## FNiagaraVariableLayoutInfo::GetInt32ComponentStart

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 28 · function

```
uint32 FNiagaraVariableLayoutInfo::GetInt32ComponentStart() const
```

AST · строки 28–28

```
28 Возвращает Int32ComponentStart
```

<a id="sym-364792"></a>

## FNiagaraVariableLayoutInfo::GetHalfComponentStart

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 29 · function

```
uint32 FNiagaraVariableLayoutInfo::GetHalfComponentStart() const
```

AST · строки 29–29

```
29 Возвращает HalfComponentStart
```

<a id="sym-364793"></a>

## FNiagaraVariableLayoutInfo::SetFloatComponentStart

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 31 · function

```
void FNiagaraVariableLayoutInfo::SetFloatComponentStart(uint32 Offset)
```

AST · строки 31–31

```
31 Вызывает check(Offset <= TNumericLimits<uint16>::Max())
31 Записывает в FloatComponentStart значение static_cast<uint16>(Offset)
```

<a id="sym-364794"></a>

## FNiagaraVariableLayoutInfo::SetInt32ComponentStart

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 32 · function

```
void FNiagaraVariableLayoutInfo::SetInt32ComponentStart(uint32 Offset)
```

AST · строки 32–32

```
32 Вызывает check(Offset <= TNumericLimits<uint16>::Max())
32 Записывает в Int32ComponentStart значение static_cast<uint16>(Offset)
```

<a id="sym-364795"></a>

## FNiagaraVariableLayoutInfo::SetHalfComponentStart

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 33 · function

```
void FNiagaraVariableLayoutInfo::SetHalfComponentStart(uint32 Offset)
```

AST · строки 33–33

```
33 Вызывает check(Offset <= TNumericLimits<uint16>::Max())
33 Записывает в HalfComponentStart значение static_cast<uint16>(Offset)
```

<a id="sym-364796"></a>

## FNiagaraVariableLayoutInfo::GetNumFloatComponents

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 35 · function

```
uint32 FNiagaraVariableLayoutInfo::GetNumFloatComponents() const
```

Возвращает результат LayoutInfo.GetNumFloatComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает LayoutInfo.GetNumFloatComponents()
```

<a id="sym-364797"></a>

## FNiagaraVariableLayoutInfo::GetNumInt32Components

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 36 · function

```
uint32 FNiagaraVariableLayoutInfo::GetNumInt32Components() const
```

Возвращает результат LayoutInfo.GetNumInt32Components без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает LayoutInfo.GetNumInt32Components()
```

<a id="sym-364798"></a>

## FNiagaraVariableLayoutInfo::GetNumHalfComponents

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 37 · function

```
uint32 FNiagaraVariableLayoutInfo::GetNumHalfComponents() const
```

Возвращает результат LayoutInfo.GetNumHalfComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает LayoutInfo.GetNumHalfComponents()
```

<a id="sym-364799"></a>

## FNiagaraDataSetCompiledData::FNiagaraDataSetCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 79 · prototype

```
FNiagaraDataSetCompiledData::FNiagaraDataSetCompiledData()
```

[Разбор связанной реализации](symbols-0373.md#sym-372402)

<a id="sym-364800"></a>

## FNiagaraDataSetCompiledData::FindVariableLayoutInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 80 · prototype

```
const FNiagaraVariableLayoutInfo * FNiagaraDataSetCompiledData::FindVariableLayoutInfo(const FNiagaraVariableBase & VariableDef) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372400)

<a id="sym-364801"></a>

## FNiagaraDataSetCompiledData::BuildLayout

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 81 · prototype

```
void FNiagaraDataSetCompiledData::BuildLayout()
```

[Разбор связанной реализации](symbols-0373.md#sym-372401)

<a id="sym-364802"></a>

## FNiagaraDataSetCompiledData::Empty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 82 · prototype

```
void FNiagaraDataSetCompiledData::Empty()
```

[Разбор связанной реализации](symbols-0373.md#sym-372403)

<a id="sym-364803"></a>

## FNiagaraDataSetCompiledData::GetLayoutHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 86 · function

```
uint32 FNiagaraDataSetCompiledData::GetLayoutHash() const
```

AST · строки 86–97

```
88 Если (CachedLayoutHash == INDEX_NONE)
90   Записывает в CachedLayoutHash значение 0
91   Перебор — for(const FNiagaraVariableBase& Var : Variables)
93     Записывает в CachedLayoutHash значение HashCombine(CachedLayoutHash, GetTypeHash(Var))
96 Возвращает CachedLayoutHash
```

<a id="sym-364804"></a>

## FNiagaraDataSetCompiledData::CheckHashConflict

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetCompiledData.h, строка 99 · function

```
bool FNiagaraDataSetCompiledData::CheckHashConflict(const FNiagaraDataSetCompiledData & Other) const
```

AST · строки 99–107

```
102 Если (GetLayoutHash() == Other.GetLayoutHash())
104   Возвращает Variables != Other.Variables
106 Возвращает false
```

<a id="sym-364805"></a>

## FNiagaraDataSetDebugAccessor::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetDebugAccessor.h, строка 11 · prototype

```
bool FNiagaraDataSetDebugAccessor::Init(const FNiagaraDataSetCompiledData & CompiledData,FName InVariableName)
```

[Разбор связанной реализации](symbols-0373.md#sym-372404)

<a id="sym-364806"></a>

## FNiagaraDataSetDebugAccessor::ReadFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetDebugAccessor.h, строка 13 · prototype

```
float FNiagaraDataSetDebugAccessor::ReadFloat(const FNiagaraDataBuffer * DataBuffer,uint32 Instance,uint32 Component) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372405)

<a id="sym-364807"></a>

## FNiagaraDataSetDebugAccessor::ReadHalf

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetDebugAccessor.h, строка 14 · prototype

```
float FNiagaraDataSetDebugAccessor::ReadHalf(const FNiagaraDataBuffer * DataBuffer,uint32 Instance,uint32 Component) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372406)

<a id="sym-364808"></a>

## FNiagaraDataSetDebugAccessor::ReadInt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetDebugAccessor.h, строка 15 · prototype

```
int32 FNiagaraDataSetDebugAccessor::ReadInt(const FNiagaraDataBuffer * DataBuffer,uint32 Instance,uint32 Component) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372407)

<a id="sym-364809"></a>

## FNiagaraDataSetDebugAccessor::StringAppend

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetDebugAccessor.h, строка 19 · function

```
void FNiagaraDataSetDebugAccessor::StringAppend(TString & StringType,const FNiagaraDataBuffer * DataBuffer,uint32 Instance) const
```

AST · строки 19–65

```
21 Если (bIsEnum)
23   Объявляет — const int32 Value = ReadInt(DataBuffer, Instance, 0);
24   Вызывает StringType.Appendf(TEXT("%d (%s)"), Value, *NiagaraType.GetEnum()->GetDisplayNameTextByValue(Value).ToString())
26 Иначе
26   Если (bIsBool)
28     Объявляет — const TCHAR* TrueText = TEXT("true");
29     Объявляет — const TCHAR* FalseText = TEXT("false");
30     Вызывает StringType.Append(ReadInt(DataBuffer, Instance, 0) == FNiagaraBool::True ? TrueText : FalseText)
32   Иначе
34     Объявляет — bool bNeedsComma = false;
35     Цикл — for (uint32 iComponent=0; iComponent < NumComponentsInt32; ++iComponent)
37       Если (bNeedsComma)
39         Вызывает StringType.Append(TEXT(", "))
41       Записывает в bNeedsComma значение true
42       Вызывает StringType.Appendf(TEXT("%d"), ReadInt(DataBuffer, Instance, iComponent))
45     Цикл — for (uint32 iComponent=0; iComponent < NumComponentsFloat; ++iComponent)
47       Если (bNeedsComma)
49         Вызывает StringType.Append(TEXT(", "))
51       Записывает в bNeedsComma значение true
52       Вызывает StringType.Appendf(TEXT("%.2f"), ReadFloat(DataBuffer, Instance, iComponent))
55     Цикл — for (uint32 iComponent=0; iComponent < NumComponentsHalf; ++iComponent)
57       Если (bNeedsComma)
59         Вызывает StringType.Append(TEXT(", "))
61       Записывает в bNeedsComma значение true
62       Вызывает StringType.Appendf(TEXT("%.2f"), ReadHalf(DataBuffer, Instance, iComponent))
```

<a id="sym-364810"></a>

## FNiagaraDataSetDebugAccessor::GetName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetDebugAccessor.h, строка 67 · function

```
FName FNiagaraDataSetDebugAccessor::GetName() const
```

AST · строки 67–67

```
67 Возвращает VariableName
```

<a id="sym-364811"></a>

## FNiagaraDataSetDebugAccessor::IsEnum

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetDebugAccessor.h, строка 68 · function

```
bool FNiagaraDataSetDebugAccessor::IsEnum() const
```

AST · строки 68–68

```
68 Возвращает bIsEnum
```

<a id="sym-364812"></a>

## FNiagaraDataSetDebugAccessor::IsBool

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetDebugAccessor.h, строка 69 · function

```
bool FNiagaraDataSetDebugAccessor::IsBool() const
```

AST · строки 69–69

```
69 Возвращает bIsBool
```

<a id="sym-364813"></a>

## FNiagaraDataSetDebugAccessor::ValidateDataBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetDebugAccessor.h, строка 71 · prototype

```
bool FNiagaraDataSetDebugAccessor::ValidateDataBuffer(const FNiagaraDataSetCompiledData & CompiledData,const FNiagaraDataBuffer * DataBuffer,uint32 iInstance,TFunction<void (const FNiagaraVariableBase &,int32)> ErrorCallback)
```

[Разбор связанной реализации](symbols-0373.md#sym-372408)

<a id="sym-364814"></a>

## FNiagaraDataSetDebugAccessor::ValidateDataBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataSetDebugAccessor.h, строка 72 · prototype

```
bool FNiagaraDataSetDebugAccessor::ValidateDataBuffer(const FNiagaraDataSetCompiledData & CompiledData,const FNiagaraDataBuffer * DataBuffer,TFunction<void (const FNiagaraVariableBase &,uint32,int32)> ErrorCallback)
```

[Разбор связанной реализации](symbols-0373.md#sym-372409)

<a id="sym-364815"></a>

## FNiagaraLinearRamp::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 77 · prototype

```
FNiagaraLinearRamp::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-364816"></a>

## FNiagaraLinearRamp::Evaluate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 91 · function

```
float FNiagaraLinearRamp::Evaluate(float X) const
```

AST · строки 91–104

```
93 Если (X <= StartX)
95   Возвращает StartY
97 Иначе
97   Если (X >= EndX)
99     Возвращает EndY
102 Объявляет — float Alpha = (X - StartX) / (EndX - StartX);
103 Возвращает FMath::Lerp(StartY, EndY, Alpha)
```

<a id="sym-364817"></a>

## FNiagaraLinearRamp::FNiagaraLinearRamp

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 106 · function

```
FNiagaraLinearRamp::FNiagaraLinearRamp(float InStartX=0.0f,float InStartY=0.0f,float InEndX=1.0f,float InEndY=1.0f)
```

AST · строки 106–111

```
107 Инициализирует — : StartX(InStartX) , StartY(InStartY) , EndX(InEndX) , EndY(InEndY)
111 Пустое тело функции.
```

<a id="sym-364818"></a>

## FNiagaraGlobalBudgetScaling::FNiagaraGlobalBudgetScaling

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 119 · prototype

```
GENERATED_USTRUCT_BODY () FNiagaraGlobalBudgetScaling::FNiagaraGlobalBudgetScaling()
```

Реализация для этой записи пока не установлена.

<a id="sym-364819"></a>

## FNiagaraSystemVisibilityCullingSettings::FNiagaraSystemVisibilityCullingSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 160 · prototype

```
GENERATED_USTRUCT_BODY () FNiagaraSystemVisibilityCullingSettings::FNiagaraSystemVisibilityCullingSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-364820"></a>

## FNiagaraSystemScalabilitySettings::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 192 · prototype

```
FNiagaraSystemScalabilitySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-364821"></a>

## FNiagaraSystemScalabilitySettings::FNiagaraSystemScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 256 · prototype

```
FNiagaraSystemScalabilitySettings::FNiagaraSystemScalabilitySettings()
```

[Разбор связанной реализации](symbols-0373.md#sym-372730)

<a id="sym-364822"></a>

## FNiagaraSystemScalabilitySettings::Clear

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 258 · prototype

```
void FNiagaraSystemScalabilitySettings::Clear()
```

[Разбор связанной реализации](symbols-0373.md#sym-372731)

<a id="sym-364823"></a>

## FNiagaraSystemScalabilitySettings::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 259 · prototype

```
void FNiagaraSystemScalabilitySettings::PostLoad(int32 Version)
```

[Разбор связанной реализации](symbols-0373.md#sym-372732)

<a id="sym-364824"></a>

## FNiagaraSystemScalabilitySettingsArray::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 266 · prototype

```
FNiagaraSystemScalabilitySettingsArray::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-364825"></a>

## FNiagaraSystemScalabilityOverride::FNiagaraSystemScalabilityOverride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 277 · prototype

```
GENERATED_USTRUCT_BODY () FNiagaraSystemScalabilityOverride::FNiagaraSystemScalabilityOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-364826"></a>

## FNiagaraEmitterScalabilitySettings::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 303 · prototype

```
FNiagaraEmitterScalabilitySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-364827"></a>

## FNiagaraEmitterScalabilitySettings::FNiagaraEmitterScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 317 · prototype

```
FNiagaraEmitterScalabilitySettings::FNiagaraEmitterScalabilitySettings()
```

[Разбор связанной реализации](symbols-0373.md#sym-372733)

<a id="sym-364828"></a>

## FNiagaraEmitterScalabilitySettings::Clear

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 318 · prototype

```
void FNiagaraEmitterScalabilitySettings::Clear()
```

[Разбор связанной реализации](symbols-0373.md#sym-372734)

<a id="sym-364829"></a>

## FNiagaraEmitterScalabilitySettingsArray::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 325 · prototype

```
FNiagaraEmitterScalabilitySettingsArray::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-364830"></a>

## FNiagaraEmitterScalabilityOverride::FNiagaraEmitterScalabilityOverride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 336 · prototype

```
GENERATED_USTRUCT_BODY () FNiagaraEmitterScalabilityOverride::FNiagaraEmitterScalabilityOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-364831"></a>

## FNiagaraEmitterScalabilityOverrides::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 347 · prototype

```
FNiagaraEmitterScalabilityOverrides::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-364832"></a>

## UNiagaraSignificanceHandler::CalculateSignificance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 371 · prototype

```
void UNiagaraSignificanceHandler::CalculateSignificance(TConstArrayView<UNiagaraComponent * > Components,TArrayView<FNiagaraScalabilityState> OutState,TConstArrayView<FNiagaraScalabilitySystemData> SystemData,TArray<int32> & OutIndices)
```

Явное объявление · строки 371–371

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-364833"></a>

## UNiagaraSignificanceHandlerDistance::CalculateSignificance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 381 · prototype

```
void UNiagaraSignificanceHandlerDistance::CalculateSignificance(TConstArrayView<UNiagaraComponent * > Components,TArrayView<FNiagaraScalabilityState> OutState,TConstArrayView<FNiagaraScalabilitySystemData> SystemData,TArray<int32> & OutIndices)
```

[Разбор связанной реализации](symbols-0373.md#sym-372736)

<a id="sym-364834"></a>

## UNiagaraSignificanceHandlerAge::CalculateSignificance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 391 · prototype

```
void UNiagaraSignificanceHandlerAge::CalculateSignificance(TConstArrayView<UNiagaraComponent * > Components,TArrayView<FNiagaraScalabilityState> OutState,TConstArrayView<FNiagaraScalabilitySystemData> SystemData,TArray<int32> & OutIndices)
```

[Разбор связанной реализации](symbols-0373.md#sym-372737)

<a id="sym-364835"></a>

## UNiagaraEffectType::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 409 · prototype

```
void UNiagaraEffectType::BeginDestroy()
```

[Разбор связанной реализации](symbols-0373.md#sym-372714)

Комментарий исходника

```
UObject Interface
```

<a id="sym-364836"></a>

## UNiagaraEffectType::IsReadyForFinishDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 410 · prototype

```
bool UNiagaraEffectType::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0373.md#sym-372715)

<a id="sym-364837"></a>

## UNiagaraEffectType::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 411 · prototype

```
void UNiagaraEffectType::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0373.md#sym-372716)

<a id="sym-364838"></a>

## UNiagaraEffectType::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 412 · prototype

```
void UNiagaraEffectType::PostLoad()
```

[Разбор связанной реализации](symbols-0373.md#sym-372717)

<a id="sym-364839"></a>

## UNiagaraEffectType::DeclareConstructClasses

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 414 · prototype

```
void UNiagaraEffectType::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0373.md#sym-372719)

<a id="sym-364840"></a>

## UNiagaraEffectType::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 417 · prototype

```
void UNiagaraEffectType::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0373.md#sym-372724)

<a id="sym-364841"></a>

## UNiagaraEffectType::GetSystemScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 468 · function

```
const FNiagaraSystemScalabilitySettingsArray & UNiagaraEffectType::GetSystemScalabilitySettings() const
```

Границы Ctags · строки 468–468

```
468 Возвращает SystemScalabilitySettings
```

<a id="sym-364842"></a>

## UNiagaraEffectType::GetEmitterScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 469 · function

```
const FNiagaraEmitterScalabilitySettingsArray & UNiagaraEffectType::GetEmitterScalabilitySettings() const
```

Границы Ctags · строки 469–469

```
469 Возвращает EmitterScalabilitySettings
```

<a id="sym-364843"></a>

## UNiagaraEffectType::GetActiveSystemScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 471 · prototype

```
const FNiagaraSystemScalabilitySettings & UNiagaraEffectType::GetActiveSystemScalabilitySettings() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372720)

<a id="sym-364844"></a>

## UNiagaraEffectType::GetActiveEmitterScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 472 · prototype

```
const FNiagaraEmitterScalabilitySettings & UNiagaraEffectType::GetActiveEmitterScalabilitySettings() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372721)

<a id="sym-364845"></a>

## UNiagaraEffectType::GetSignificanceHandler

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 474 · function

```
UNiagaraSignificanceHandler * UNiagaraEffectType::GetSignificanceHandler() const
```

AST · строки 474–474

```
474 Возвращает SignificanceHandler
```

<a id="sym-364846"></a>

## UNiagaraEffectType::GetPerfBaselineController

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 483 · function

```
UNiagaraBaselineController * UNiagaraEffectType::GetPerfBaselineController()
```

AST · строки 483–483

```
483 Возвращает PerformanceBaselineController
```

<a id="sym-364847"></a>

## UNiagaraEffectType::GetPerfBaselineStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 484 · function

```
FNiagaraPerfBaselineStats & UNiagaraEffectType::GetPerfBaselineStats() const
```

Границы Ctags · строки 484–484

```
484 Возвращает PerfBaselineStats
```

<a id="sym-364848"></a>

## UNiagaraEffectType::IsPerfBaselineValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 485 · function

```
bool UNiagaraEffectType::IsPerfBaselineValid() const
```

Результат определяет оператор == для левого операнда PerfBaselineVersion и правого операнда CurrentPerfBaselineVersion.

AST · строки 485–485

```
485 Возвращает PerfBaselineVersion == CurrentPerfBaselineVersion
```

<a id="sym-364849"></a>

## UNiagaraEffectType::UpdatePerfBaselineStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 486 · prototype

```
void UNiagaraEffectType::UpdatePerfBaselineStats(FNiagaraPerfBaselineStats & NewBaselineStats)
```

[Разбор связанной реализации](symbols-0373.md#sym-372725)

<a id="sym-364850"></a>

## UNiagaraEffectType::InvalidatePerfBaseline

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 488 · prototype

```
void UNiagaraEffectType::InvalidatePerfBaseline()
```

[Разбор связанной реализации](symbols-0373.md#sym-372726)

<a id="sym-364851"></a>

## UNiagaraEffectType::SpawnBaselineActor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 490 · prototype

```
void UNiagaraEffectType::SpawnBaselineActor(UWorld * World)
```

[Разбор связанной реализации](symbols-0373.md#sym-372739)

<a id="sym-364852"></a>

## UNiagaraEffectType::ForEachPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 494 · prototype

```
void UNiagaraEffectType::ForEachPlatformSet(TAction Func)
```

[Разбор связанной реализации](symbols-0365.md#sym-364858)

Комментарий исходника

```
Performs the passed action for all FNiagaraPlatformSets in this system.
```

<a id="sym-364853"></a>

## UNiagaraEffectType::FindReadinessSettingsProfile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 496 · prototype

```
const FNiagaraReadinessSettingsProfile * UNiagaraEffectType::FindReadinessSettingsProfile(FGameplayTag Profile=FGameplayTag ()) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372722)

<a id="sym-364854"></a>

## UNiagaraEffectType::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 519 · prototype

```
UNiagaraEffectType::DECLARE_DELEGATE_OneParam(FGeneratePerfBaselines,TArray<UNiagaraEffectType * > &)
```

Явное объявление · строки 519–519

```
Объявляет одноадресный делегат. Аргументы объявления — (FGeneratePerfBaselines,TArray<UNiagaraEffectType * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-364855"></a>

## UNiagaraEffectType::OnGeneratePerfBaselines

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 524 · function

```
FGeneratePerfBaselines & UNiagaraEffectType::OnGeneratePerfBaselines()
```

Границы Ctags · строки 524–524

```
524 Возвращает GeneratePerfBaselinesDelegate
```

<a id="sym-364856"></a>

## UNiagaraEffectType::GeneratePerfBaselines

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 525 · prototype

```
void UNiagaraEffectType::GeneratePerfBaselines()
```

[Разбор связанной реализации](symbols-0373.md#sym-372738)

<a id="sym-364857"></a>

## UNiagaraEffectType::PopulatePerfStatNames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 529 · prototype

```
void UNiagaraEffectType::PopulatePerfStatNames()
```

[Разбор связанной реализации](symbols-0373.md#sym-372723)

<a id="sym-364858"></a>

## UNiagaraEffectType::ForEachPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 542 · function

```
void UNiagaraEffectType::ForEachPlatformSet(TAction Func)
```

AST · строки 542–553

```
544 Перебор — for (FNiagaraSystemScalabilitySettings& Setting : SystemScalabilitySettings.Settings)
546   Вызывает Func(Setting.Platforms)
549 Перебор — for (FNiagaraEmitterScalabilitySettings& Setting : EmitterScalabilitySettings.Settings)
551   Вызывает Func(Setting.Platforms)
```

<a id="sym-364859"></a>

## FParticlePerfStatsListener_EffectType::FParticlePerfStatsListener_EffectType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 562 · function

```
FParticlePerfStatsListener_EffectType::FParticlePerfStatsListener_EffectType()
```

AST · строки 562–563

```
563 Пустое тело функции.
```

<a id="sym-364860"></a>

## FParticlePerfStatsListener_EffectType::~FParticlePerfStatsListener_EffectType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 565 · prototype

```
FParticlePerfStatsListener_EffectType::~FParticlePerfStatsListener_EffectType()
```

Явное объявление · строки 565–565

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-364861"></a>

## FParticlePerfStatsListener_EffectType::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 567 · prototype

```
bool FParticlePerfStatsListener_EffectType::Tick()
```

[Разбор связанной реализации](symbols-0373.md#sym-372741)

<a id="sym-364862"></a>

## FParticlePerfStatsListener_EffectType::TickRT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 568 · prototype

```
void FParticlePerfStatsListener_EffectType::TickRT()
```

[Разбор связанной реализации](symbols-0373.md#sym-372743)

<a id="sym-364863"></a>

## FParticlePerfStatsListener_EffectType::NeedsWorldStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 571 · function

```
bool FParticlePerfStatsListener_EffectType::NeedsWorldStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 571–571

```
571 Возвращает false
```

<a id="sym-364864"></a>

## FParticlePerfStatsListener_EffectType::NeedsSystemStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 572 · function

```
bool FParticlePerfStatsListener_EffectType::NeedsSystemStats() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 572–572

```
572 Возвращает true
```

<a id="sym-364865"></a>

## FParticlePerfStatsListener_EffectType::NeedsComponentStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEffectType.h, строка 573 · function

```
bool FParticlePerfStatsListener_EffectType::NeedsComponentStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 573–573

```
573 Возвращает false
```

<a id="sym-364866"></a>

## FNiagaraEventReceiverProperties::FNiagaraEventReceiverProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 45 · function

```
FNiagaraEventReceiverProperties::FNiagaraEventReceiverProperties()
```

AST · строки 45–51

```
46 Инициализирует — : Name(NAME_None) , SourceEventGenerator(NAME_None) , SourceEmitter(NAME_None)
49 Пустое тело функции.
```

<a id="sym-364867"></a>

## FNiagaraEventReceiverProperties::FNiagaraEventReceiverProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 53 · function

```
FNiagaraEventReceiverProperties::FNiagaraEventReceiverProperties(FName InName,FName InEventGenerator,FName InSourceEmitter)
```

AST · строки 53–59

```
54 Инициализирует — : Name(InName) , SourceEventGenerator(InEventGenerator) , SourceEmitter(InSourceEmitter)
57 Пустое тело функции.
```

<a id="sym-364868"></a>

## FNiagaraEventGeneratorProperties::FNiagaraEventGeneratorProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 82 · prototype

```
FNiagaraEventGeneratorProperties::FNiagaraEventGeneratorProperties()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-364869"></a>

## FNiagaraEventGeneratorProperties::FNiagaraEventGeneratorProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 84 · function

```
FNiagaraEventGeneratorProperties::FNiagaraEventGeneratorProperties(FNiagaraDataSetProperties & Props,FName InEventGenerator)
```

AST · строки 84–91

```
85 Инициализирует — : ID(Props.ID.Name)
87 Записывает в DataSetCompiledData.Variables значение Props.Variables
88 Записывает в DataSetCompiledData.ID значение Props.ID
89 Записывает в DataSetCompiledData.SimTarget значение ENiagaraSimTarget::CPUSim
90 Вызывает DataSetCompiledData.BuildLayout()
```

<a id="sym-364870"></a>

## FNiagaraEmitterScriptProperties::FNiagaraEmitterScriptProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 141 · function

```
FNiagaraEmitterScriptProperties::FNiagaraEmitterScriptProperties()
```

AST · строки 141–144

```
141 Инициализирует — : Script(nullptr)
142 Пустое тело функции.
```

<a id="sym-364871"></a>

## FNiagaraEmitterScriptProperties::InitDataSetAccess

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 157 · prototype

```
void FNiagaraEmitterScriptProperties::InitDataSetAccess()
```

[Разбор связанной реализации](symbols-0373.md#sym-372747)

<a id="sym-364872"></a>

## FNiagaraEventScriptProperties::FNiagaraEventScriptProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 165 · function

```
FNiagaraEventScriptProperties::FNiagaraEventScriptProperties()
```

AST · строки 165–173

```
165 Инициализирует — : FNiagaraEmitterScriptProperties()
167 Записывает в ExecutionMode значение EScriptExecutionMode::EveryParticle
168 Записывает в SpawnNumber значение 0
169 Записывает в MaxEventsPerFrame значение 0
170 Записывает в bRandomSpawnNumber значение false
171 Записывает в MinSpawnNumber значение 0
172 Записывает в UpdateAttributeInitialValues значение true
```

<a id="sym-364873"></a>

## FNiagaraDetailsLevelScaleOverrides::FNiagaraDetailsLevelScaleOverrides

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 214 · prototype

```
FNiagaraDetailsLevelScaleOverrides::FNiagaraDetailsLevelScaleOverrides()
```

[Разбор связанной реализации](symbols-0373.md#sym-372746)

<a id="sym-364874"></a>

## FMemoryRuntimeEstimation::FMemoryRuntimeEstimation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 234 · prototype

```
FMemoryRuntimeEstimation::FMemoryRuntimeEstimation()
```

[Разбор связанной реализации](symbols-0373.md#sym-372886)

<a id="sym-364875"></a>

## FMemoryRuntimeEstimation::FMemoryRuntimeEstimation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 235 · function

```
FMemoryRuntimeEstimation::FMemoryRuntimeEstimation(const FMemoryRuntimeEstimation & Other)
```

AST · строки 235–235

```
235 Записывает в *this значение Other
```

<a id="sym-364876"></a>

## FMemoryRuntimeEstimation::operator =

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 237 · function

```
FMemoryRuntimeEstimation & FMemoryRuntimeEstimation::operator =(const FMemoryRuntimeEstimation & Other)
```

Границы Ctags · строки 237–244

```
239 Записывает в EstimationCriticalSection значение Other.EstimationCriticalSection
240 Записывает в RuntimeAllocations значение Other.RuntimeAllocations
241 Вызывает SetIsEstimationDirty(Other.GetIsEstimationDirty())
242 Записывает в AllocationEstimate значение Other.AllocationEstimate
243 Возвращает *this
```

<a id="sym-364877"></a>

## FMemoryRuntimeEstimation::SetIsEstimationDirty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 246 · function

```
void FMemoryRuntimeEstimation::SetIsEstimationDirty(bool bIsDirty)
```

AST с фрагментами · строки 246–251

```
248 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS IsEstimationDirty.store(bIsDirty, std::memory_order_relaxed);
250 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-364878"></a>

## FMemoryRuntimeEstimation::GetIsEstimationDirty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 253 · function

```
bool FMemoryRuntimeEstimation::GetIsEstimationDirty() const
```

AST с фрагментами · строки 253–258

```
255 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return IsEstimationDirty.load(std::memory_order_relaxed);
257 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-364879"></a>

## FMemoryRuntimeEstimation::GetCriticalSection

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 260 · prototype

```
FCriticalSection * FMemoryRuntimeEstimation::GetCriticalSection()
```

[Разбор связанной реализации](symbols-0373.md#sym-372887)

<a id="sym-364880"></a>

## FVersionedNiagaraEmitterData::FVersionedNiagaraEmitterData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 272 · prototype

```
FVersionedNiagaraEmitterData::FVersionedNiagaraEmitterData()
```

[Разбор связанной реализации](symbols-0373.md#sym-372857)

<a id="sym-364881"></a>

## FVersionedNiagaraEmitterData::CopyFrom

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 414 · prototype

```
void FVersionedNiagaraEmitterData::CopyFrom(const FVersionedNiagaraEmitterData & Source)
```

[Разбор связанной реализации](symbols-0373.md#sym-372750)

<a id="sym-364882"></a>

## FVersionedNiagaraEmitterData::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 415 · prototype

```
void FVersionedNiagaraEmitterData::PostLoad(UNiagaraEmitter & Emitter,int32 NiagaraVer)
```

[Разбор связанной реализации](symbols-0373.md#sym-372768)

<a id="sym-364883"></a>

## FVersionedNiagaraEmitterData::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 417 · prototype

```
void FVersionedNiagaraEmitterData::PostInitProperties(UNiagaraEmitter * Outer)
```

[Разбор связанной реализации](symbols-0373.md#sym-372752)

<a id="sym-364884"></a>

## FVersionedNiagaraEmitterData::UsesCollection

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 418 · prototype

```
bool FVersionedNiagaraEmitterData::UsesCollection(const UNiagaraParameterCollection * Collection) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372753)

<a id="sym-364885"></a>

## FVersionedNiagaraEmitterData::UsesScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 419 · prototype

```
bool FVersionedNiagaraEmitterData::UsesScript(const UNiagaraScript * Script) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372754)

<a id="sym-364886"></a>

## FVersionedNiagaraEmitterData::IsReadyToRun

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 420 · prototype

```
bool FVersionedNiagaraEmitterData::IsReadyToRun() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372797)

<a id="sym-364887"></a>

## FVersionedNiagaraEmitterData::GetRenderers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 421 · function

```
const TArray<UNiagaraRendererProperties * > & FVersionedNiagaraEmitterData::GetRenderers() const
```

Границы Ctags · строки 421–421

```
421 Возвращает RendererProperties
```

<a id="sym-364888"></a>

## FVersionedNiagaraEmitterData::GetRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 422 · function

```
UNiagaraRendererProperties * FVersionedNiagaraEmitterData::GetRenderer(int32 RendererIndex) const
```

AST · строки 422–422

```
422 Возвращает RendererProperties.IsValidIndex(RendererIndex) ? RendererProperties[RendererIndex] : nullptr
```

<a id="sym-364889"></a>

## FVersionedNiagaraEmitterData::GetScripts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 423 · prototype

```
void FVersionedNiagaraEmitterData::GetScripts(TArray<UNiagaraScript * > & OutScripts,bool bCompilableOnly=true,bool bEnabledOnly=false) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372798)

<a id="sym-364890"></a>

## FVersionedNiagaraEmitterData::GetScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 424 · prototype

```
UNiagaraScript * FVersionedNiagaraEmitterData::GetScript(ENiagaraScriptUsage Usage,FGuid UsageId) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372799)

<a id="sym-364891"></a>

## FVersionedNiagaraEmitterData::GetGPUComputeScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 425 · function

```
UNiagaraScript * FVersionedNiagaraEmitterData::GetGPUComputeScript()
```

AST · строки 425–425

```
425 Возвращает GPUComputeScript
```

<a id="sym-364892"></a>

## FVersionedNiagaraEmitterData::GetGPUComputeScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 426 · function

```
const UNiagaraScript * FVersionedNiagaraEmitterData::GetGPUComputeScript() const
```

AST · строки 426–426

```
426 Возвращает GPUComputeScript
```

<a id="sym-364893"></a>

## FVersionedNiagaraEmitterData::GetEventHandlers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 427 · function

```
const TArray<FNiagaraEventScriptProperties> & FVersionedNiagaraEmitterData::GetEventHandlers() const
```

Границы Ctags · строки 427–427

```
427 Возвращает EventHandlerScriptProps
```

<a id="sym-364894"></a>

## FVersionedNiagaraEmitterData::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 428 · prototype

```
void FVersionedNiagaraEmitterData::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData,const UNiagaraEmitter & Emitter,const FGuid & EmitterHandleId)
```

[Разбор связанной реализации](symbols-0373.md#sym-372800)

<a id="sym-364895"></a>

## FVersionedNiagaraEmitterData::CacheFromShaderCompiled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 429 · prototype

```
void FVersionedNiagaraEmitterData::CacheFromShaderCompiled()
```

[Разбор связанной реализации](symbols-0373.md#sym-372807)

<a id="sym-364896"></a>

## FVersionedNiagaraEmitterData::IsAllowedToExecute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 430 · function

```
bool FVersionedNiagaraEmitterData::IsAllowedToExecute() const
```

AST · строки 430–430

```
430 Возвращает bIsAllowedToExecute
```

<a id="sym-364897"></a>

## FVersionedNiagaraEmitterData::UsesInterpolatedSpawning

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 431 · prototype

```
bool FVersionedNiagaraEmitterData::UsesInterpolatedSpawning() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372808)

<a id="sym-364898"></a>

## FVersionedNiagaraEmitterData::PrecacheComputePSOs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 433 · prototype

```
FGraphEventArray FVersionedNiagaraEmitterData::PrecacheComputePSOs(const UNiagaraEmitter & NiagaraEmitter)
```

[Разбор связанной реализации](symbols-0373.md#sym-372891)

<a id="sym-364899"></a>

## FVersionedNiagaraEmitterData::DidPSOPrecacheFail

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 434 · function

```
bool FVersionedNiagaraEmitterData::DidPSOPrecacheFail() const
```

Результат определяет оператор == для левого операнда PSOPrecacheResult и правого операнда EPSOPrecacheResult::NotSupported.

AST · строки 434–434

```
434 Возвращает PSOPrecacheResult == EPSOPrecacheResult::NotSupported
```

<a id="sym-364900"></a>

## FVersionedNiagaraEmitterData::RequiresViewUniformBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 436 · function

```
bool FVersionedNiagaraEmitterData::RequiresViewUniformBuffer() const
```

AST · строки 436–436

```
436 Возвращает bRequiresViewUniformBuffer
```

<a id="sym-364901"></a>

## FVersionedNiagaraEmitterData::NeedsPartialDepthTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 437 · function

```
bool FVersionedNiagaraEmitterData::NeedsPartialDepthTexture() const
```

AST · строки 437–437

```
437 Возвращает bNeedsPartialDepthTexture
```

<a id="sym-364902"></a>

## FVersionedNiagaraEmitterData::GetMaxInstanceCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 438 · function

```
uint32 FVersionedNiagaraEmitterData::GetMaxInstanceCount() const
```

AST · строки 438–438

```
438 Возвращает MaxInstanceCount
```

<a id="sym-364903"></a>

## FVersionedNiagaraEmitterData::GetMaxAllocationCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 439 · function

```
uint32 FVersionedNiagaraEmitterData::GetMaxAllocationCount() const
```

AST · строки 439–439

```
439 Возвращает MaxAllocationCount
```

<a id="sym-364904"></a>

## FVersionedNiagaraEmitterData::GetBoundsCalculators

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 440 · function

```
TConstArrayView<TSharedPtr<FNiagaraBoundsCalculator>> FVersionedNiagaraEmitterData::GetBoundsCalculators() const
```

Возвращает результат MakeArrayView с аргументами BoundsCalculators. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–440

```
440 Возвращает MakeArrayView(BoundsCalculators)
```

<a id="sym-364905"></a>

## FVersionedNiagaraEmitterData::RequiresPersistentIDs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 441 · prototype

```
bool FVersionedNiagaraEmitterData::RequiresPersistentIDs() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372813)

<a id="sym-364906"></a>

## FVersionedNiagaraEmitterData::GetSimulationStages

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 442 · function

```
const TArray<UNiagaraSimulationStageBase * > & FVersionedNiagaraEmitterData::GetSimulationStages() const
```

Границы Ctags · строки 442–442

```
442 Возвращает SimulationStages
```

<a id="sym-364907"></a>

## FVersionedNiagaraEmitterData::GetSimStageExcecutionData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 443 · function

```
FNiagaraSimStageExecutionDataPtr FVersionedNiagaraEmitterData::GetSimStageExcecutionData() const
```

AST · строки 443–443

```
443 Возвращает SimStageExecutionData
```

<a id="sym-364908"></a>

## FVersionedNiagaraEmitterData::GetScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 444 · function

```
const FNiagaraEmitterScalabilitySettings & FVersionedNiagaraEmitterData::GetScalabilitySettings() const
```

Границы Ctags · строки 444–444

```
444 Возвращает CurrentScalabilitySettings
```

<a id="sym-364909"></a>

## FVersionedNiagaraEmitterData::GetCurrentOverrideSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 445 · prototype

```
const FNiagaraEmitterScalabilityOverride & FVersionedNiagaraEmitterData::GetCurrentOverrideSettings() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372811)

<a id="sym-364910"></a>

## FVersionedNiagaraEmitterData::GetSimulationStageById

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 446 · prototype

```
UNiagaraSimulationStageBase * FVersionedNiagaraEmitterData::GetSimulationStageById(FGuid ScriptUsageId) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372868)

<a id="sym-364911"></a>

## FVersionedNiagaraEmitterData::BuildParameterStoreRendererBindings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 447 · prototype

```
bool FVersionedNiagaraEmitterData::BuildParameterStoreRendererBindings(FNiagaraParameterStore & ParameterStore) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372804)

<a id="sym-364912"></a>

## FVersionedNiagaraEmitterData::RebuildRendererBindings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 448 · prototype

```
void FVersionedNiagaraEmitterData::RebuildRendererBindings(const UNiagaraEmitter & Emitter)
```

[Разбор связанной реализации](symbols-0373.md#sym-372805)

<a id="sym-364913"></a>

## FVersionedNiagaraEmitterData::GetDefaultFixedBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 449 · function

```
FBox FVersionedNiagaraEmitterData::GetDefaultFixedBounds()
```

AST · строки 449–449

```
449 Возвращает FBox(FVector(-100), FVector(100))
```

<a id="sym-364914"></a>

## FVersionedNiagaraEmitterData::GetParent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 451 · prototype

```
FVersionedNiagaraEmitter FVersionedNiagaraEmitterData::GetParent() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372897)

<a id="sym-364915"></a>

## FVersionedNiagaraEmitterData::GetParentAtLastMerge

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 452 · prototype

```
FVersionedNiagaraEmitter FVersionedNiagaraEmitterData::GetParentAtLastMerge() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372898)

<a id="sym-364916"></a>

## FVersionedNiagaraEmitterData::RemoveParent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 453 · prototype

```
void FVersionedNiagaraEmitterData::RemoveParent()
```

[Разбор связанной реализации](symbols-0373.md#sym-372899)

<a id="sym-364917"></a>

## FVersionedNiagaraEmitterData::Reparent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 454 · prototype

```
void FVersionedNiagaraEmitterData::Reparent(const FVersionedNiagaraEmitter & InParent)
```

[Разбор связанной реализации](symbols-0373.md#sym-372901)

<a id="sym-364918"></a>

## FVersionedNiagaraEmitterData::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 456 · prototype

```
bool FVersionedNiagaraEmitterData::IsValid() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372796)

<a id="sym-364919"></a>

## FVersionedNiagaraEmitterData::UpdateDebugName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 457 · prototype

```
void FVersionedNiagaraEmitterData::UpdateDebugName(const UNiagaraEmitter & Emitter,const FNiagaraDataSetCompiledData * CompiledData)
```

[Разбор связанной реализации](symbols-0373.md#sym-372803)

<a id="sym-364920"></a>

## FVersionedNiagaraEmitterData::SyncEmitterAlias

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 458 · prototype

```
void FVersionedNiagaraEmitterData::SyncEmitterAlias(const FString & InOldName,const UNiagaraEmitter & InEmitter)
```

[Разбор связанной реализации](symbols-0373.md#sym-372860)

<a id="sym-364921"></a>

## FVersionedNiagaraEmitterData::ForEachRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 461 · prototype

```
void FVersionedNiagaraEmitterData::ForEachRenderer(TAction Func) const
```

[Разбор связанной реализации](symbols-0366.md#sym-365040)

<a id="sym-364922"></a>

## FVersionedNiagaraEmitterData::ForEachEnabledRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 464 · prototype

```
void FVersionedNiagaraEmitterData::ForEachEnabledRenderer(TAction Func) const
```

[Разбор связанной реализации](symbols-0366.md#sym-365041)

<a id="sym-364923"></a>

## FVersionedNiagaraEmitterData::ForEachEnabledRendererWithIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 467 · prototype

```
void FVersionedNiagaraEmitterData::ForEachEnabledRendererWithIndex(TAction Func) const
```

[Разбор связанной реализации](symbols-0366.md#sym-365042)

<a id="sym-364924"></a>

## FVersionedNiagaraEmitterData::ForEachScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 470 · prototype

```
void FVersionedNiagaraEmitterData::ForEachScript(TAction Func) const
```

[Разбор связанной реализации](symbols-0366.md#sym-365043)

<a id="sym-364925"></a>

## FVersionedNiagaraEmitterData::ForEachPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 475 · prototype

```
void FVersionedNiagaraEmitterData::ForEachPlatformSet(const UNiagaraSystem & OwningSystem,const FGuid & EmitterHandleId,TAction Func)
```

[Разбор связанной реализации](symbols-0366.md#sym-365103)

Комментарий исходника

```
Performs the passed action for all platform sets in this emitter.
Include NiagaraEmitterImpl.h to be able to call this function
```

<a id="sym-364926"></a>

## FVersionedNiagaraEmitterData::IsAllowedByScalability

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 478 · prototype

```
bool FVersionedNiagaraEmitterData::IsAllowedByScalability() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372812)

Комментарий исходника

```
Returns true if this emitter's platform filter allows it on this platform and quality level.
```

<a id="sym-364927"></a>

## FVersionedNiagaraEmitterData::GetMaxParticleCountEstimate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 481 · prototype

```
int32 FVersionedNiagaraEmitterData::GetMaxParticleCountEstimate()
```

[Разбор связанной реализации](symbols-0373.md#sym-372885)

Комментарий исходника

```
Returns the number of max expected particles for memory allocations.
```

<a id="sym-364928"></a>

## FVersionedNiagaraEmitterData::IsEventGeneratorShared

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 484 · prototype

```
bool FVersionedNiagaraEmitterData::IsEventGeneratorShared(FName EventGeneratorId) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372873)

Комментарий исходника

```
Gets whether or not the supplied event generator id matches an event generator which is shared between the particle spawn and update scrips.
```

<a id="sym-364929"></a>

## FVersionedNiagaraEmitterData::AddRuntimeAllocation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 487 · prototype

```
int32 FVersionedNiagaraEmitterData::AddRuntimeAllocation(uint64 ReporterHandle,int32 AllocationCount)
```

[Разбор связанной реализации](symbols-0373.md#sym-372884)

Комментарий исходника

```
This is used by the emitter instances to report runtime allocations to reduce reallocation in future simulation runs.
```

<a id="sym-364930"></a>

## FVersionedNiagaraEmitterData::ClearRuntimeAllocationEstimate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 488 · prototype

```
void FVersionedNiagaraEmitterData::ClearRuntimeAllocationEstimate(uint64 ReportHandle=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0373.md#sym-372883)

<a id="sym-364931"></a>

## FVersionedNiagaraEmitterData::GetEventHandlerByIdUnsafe

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 492 · prototype

```
FNiagaraEventScriptProperties * FVersionedNiagaraEmitterData::GetEventHandlerByIdUnsafe(FGuid ScriptUsageId)
```

[Разбор связанной реализации](symbols-0373.md#sym-372864)

Комментарий исходника

```
Gets a pointer to an event handler by script usage id.  This method is potentially unsafe because modifications to
the event handler array can make this pointer become invalid without warning.
```

<a id="sym-364932"></a>

## FVersionedNiagaraEmitterData::AreAllScriptAndSourcesSynchronized

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 526 · prototype

```
bool FVersionedNiagaraEmitterData::AreAllScriptAndSourcesSynchronized() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372818)

<a id="sym-364933"></a>

## FVersionedNiagaraEmitterData::InvalidateCompileResults

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 527 · prototype

```
void FVersionedNiagaraEmitterData::InvalidateCompileResults()
```

[Разбор связанной реализации](symbols-0373.md#sym-372821)

<a id="sym-364934"></a>

## FVersionedNiagaraEmitterData::IsSynchronizedWithParent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 528 · prototype

```
bool FVersionedNiagaraEmitterData::IsSynchronizedWithParent() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372757)

<a id="sym-364935"></a>

## FVersionedNiagaraEmitterData::UsesEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 529 · prototype

```
bool FVersionedNiagaraEmitterData::UsesEmitter(const UNiagaraEmitter & InEmitter) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372759)

<a id="sym-364936"></a>

## FVersionedNiagaraEmitterData::GatherStaticVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 530 · prototype

```
void FVersionedNiagaraEmitterData::GatherStaticVariables(TArray<FNiagaraVariable> & OutVars) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372760)

<a id="sym-364937"></a>

## FVersionedNiagaraEmitterData::GetEditorData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 532 · prototype

```
UNiagaraEditorDataBase * FVersionedNiagaraEmitterData::GetEditorData() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372815)

<a id="sym-364938"></a>

## FVersionedNiagaraEmitterData::GetEditorParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 533 · prototype

```
UNiagaraEditorParametersAdapterBase * FVersionedNiagaraEmitterData::GetEditorParameters()
```

[Разбор связанной реализации](symbols-0373.md#sym-372816)

<a id="sym-364939"></a>

## FVersionedNiagaraEmitterData::GetStatData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 537 · function

```
FNiagaraStatDatabase & FVersionedNiagaraEmitterData::GetStatData()
```

Границы Ctags · строки 537–537

```
537 Возвращает StatDatabase
```

<a id="sym-364940"></a>

## FVersionedNiagaraEmitterData::GetDebugSimName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 541 · function

```
const TCHAR * FVersionedNiagaraEmitterData::GetDebugSimName() const
```

AST · строки 541–541

```
541 Возвращает *DebugSimName
```

<a id="sym-364941"></a>

## FVersionedNiagaraEmitterData::GetDebugSimName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 543 · function

```
const TCHAR * FVersionedNiagaraEmitterData::GetDebugSimName() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–543

```
543 Возвращает TEXT("")
```

<a id="sym-364942"></a>

## FVersionedNiagaraEmitterData::GatherCompiledParticleAttributes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 546 · prototype

```
void FVersionedNiagaraEmitterData::GatherCompiledParticleAttributes(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372825)

<a id="sym-364943"></a>

## FVersionedNiagaraEmitterData::EnsureScriptsPostLoaded

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 615 · prototype

```
void FVersionedNiagaraEmitterData::EnsureScriptsPostLoaded()
```

[Разбор связанной реализации](symbols-0373.md#sym-372765)

<a id="sym-364944"></a>

## FVersionedNiagaraEmitterData::OnPostCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 616 · prototype

```
void FVersionedNiagaraEmitterData::OnPostCompile(const UNiagaraEmitter & InEmitter)
```

[Разбор связанной реализации](symbols-0373.md#sym-372823)

<a id="sym-364945"></a>

## FVersionedNiagaraEmitterData::IsValidInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 620 · prototype

```
bool FVersionedNiagaraEmitterData::IsValidInternal() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372794)

<a id="sym-364946"></a>

## FVersionedNiagaraEmitterData::IsReadyToRunInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 621 · prototype

```
bool FVersionedNiagaraEmitterData::IsReadyToRunInternal() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372795)

<a id="sym-364947"></a>

## UNiagaraEmitter::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 643 · prototype

```
UNiagaraEmitter::DECLARE_MULTICAST_DELEGATE(FOnPropertiesChanged)
```

Явное объявление · строки 643–643

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertiesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-364948"></a>

## UNiagaraEmitter::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 644 · prototype

```
UNiagaraEmitter::DECLARE_MULTICAST_DELEGATE(FOnSimStagesChanged)
```

Явное объявление · строки 644–644

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSimStagesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-364949"></a>

## UNiagaraEmitter::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 645 · prototype

```
UNiagaraEmitter::DECLARE_MULTICAST_DELEGATE(FOnEventHandlersChanged)
```

Явное объявление · строки 645–645

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEventHandlersChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-364950"></a>

## UNiagaraEmitter::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 646 · prototype

```
UNiagaraEmitter::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEmitterCompiled,FVersionedNiagaraEmitter)
```

Явное объявление · строки 646–646

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEmitterCompiled,FVersionedNiagaraEmitter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-364951"></a>

## UNiagaraEmitter::CreateWithParentAndOwner

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 657 · prototype

```
UNiagaraEmitter * UNiagaraEmitter::CreateWithParentAndOwner(FVersionedNiagaraEmitter InParentEmitter,UObject * InOwner,FName InName,EObjectFlags FlagMask)
```

[Разбор связанной реализации](symbols-0373.md#sym-372776)

Комментарий исходника

```
Creates a new emitter with the supplied emitter as a parent emitter and the supplied system as its owner.
```

<a id="sym-364952"></a>

## UNiagaraEmitter::CreateAsDuplicate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 660 · prototype

```
UNiagaraEmitter * UNiagaraEmitter::CreateAsDuplicate(const UNiagaraEmitter & InEmitterToDuplicate,FName InDuplicateName,UNiagaraSystem & InDuplicateOwnerSystem)
```

[Разбор связанной реализации](symbols-0373.md#sym-372777)

Комментарий исходника

```
Creates a new emitter by duplicating an existing emitter. The new emitter will reference the same parent emitter if one is available.
```

<a id="sym-364953"></a>

## UNiagaraEmitter::PostRename

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 663 · prototype

```
void UNiagaraEmitter::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0373.md#sym-372779)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-364954"></a>

## UNiagaraEmitter::PostDuplicate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 664 · prototype

```
void UNiagaraEmitter::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0373.md#sym-372778)

<a id="sym-364955"></a>

## UNiagaraEmitter::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 665 · prototype

```
void UNiagaraEmitter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0373.md#sym-372780)

<a id="sym-364956"></a>

## UNiagaraEmitter::PreSave

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 669 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PRAGMA_ENABLE_DEPRECATION_WARNINGS void UNiagaraEmitter::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0373.md#sym-372782)

<a id="sym-364957"></a>

## UNiagaraEmitter::PostEditChangeVersionedProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 670 · prototype

```
void UNiagaraEmitter::PostEditChangeVersionedProperty(FPropertyChangedEvent & PropertyChangedEvent,const FGuid & Version)
```

[Разбор связанной реализации](symbols-0373.md#sym-372781)

<a id="sym-364958"></a>

## UNiagaraEmitter::OnPropertiesChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 671 · prototype

```
FOnPropertiesChanged & UNiagaraEmitter::OnPropertiesChanged()
```

[Разбор связанной реализации](symbols-0373.md#sym-372783)

<a id="sym-364959"></a>

## UNiagaraEmitter::OnSimStagesChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 672 · prototype

```
FOnSimStagesChanged & UNiagaraEmitter::OnSimStagesChanged()
```

[Разбор связанной реализации](symbols-0373.md#sym-372784)

<a id="sym-364960"></a>

## UNiagaraEmitter::OnEventHandlersChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 673 · prototype

```
FOnSimStagesChanged & UNiagaraEmitter::OnEventHandlersChanged()
```

[Разбор связанной реализации](symbols-0373.md#sym-372785)

<a id="sym-364961"></a>

## UNiagaraEmitter::RebindNotifications

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 676 · prototype

```
void UNiagaraEmitter::RebindNotifications()
```

[Разбор связанной реализации](symbols-0373.md#sym-372824)

Комментарий исходника

```
Helper method for binding the notifications needed for proper editor integration.
```

<a id="sym-364962"></a>

## UNiagaraEmitter::NeedsLoadForTargetPlatform

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 678 · prototype

```
bool UNiagaraEmitter::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372774)

<a id="sym-364963"></a>

## UNiagaraEmitter::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 679 · prototype

```
void UNiagaraEmitter::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0373.md#sym-372764)

<a id="sym-364964"></a>

## UNiagaraEmitter::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 680 · prototype

```
void UNiagaraEmitter::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372749)

<a id="sym-364965"></a>

## UNiagaraEmitter::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 681 · prototype

```
void UNiagaraEmitter::PostLoad()
```

[Разбор связанной реализации](symbols-0373.md#sym-372766)

<a id="sym-364966"></a>

## UNiagaraEmitter::DeclareConstructClasses

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 683 · prototype

```
void UNiagaraEmitter::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0373.md#sym-372767)

<a id="sym-364967"></a>

## UNiagaraEmitter::IsEditorOnly

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 685 · prototype

```
bool UNiagaraEmitter::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372770)

<a id="sym-364968"></a>

## UNiagaraEmitter::GetAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 686 · prototype

```
void UNiagaraEmitter::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372772)

<a id="sym-364969"></a>

## UNiagaraEmitter::GetAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 688 · prototype

```
void UNiagaraEmitter::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372771)

<a id="sym-364970"></a>

## UNiagaraEmitter::GetResolvedDIBinding

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 692 · prototype

```
FNiagaraVariableBase UNiagaraEmitter::GetResolvedDIBinding(const FNiagaraVariableBase & InVariable) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372826)

Комментарий исходника

```
Begin UNiagaraEmitterBase Interface
```

<a id="sym-364971"></a>

## UNiagaraEmitter::CanObtainParticleAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 693 · prototype

```
bool UNiagaraEmitter::CanObtainParticleAttribute(const FNiagaraVariableBase & InVar,const FGuid & EmitterVersion,FNiagaraTypeDefinition & OutBoundType) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372827)

<a id="sym-364972"></a>

## UNiagaraEmitter::CanObtainEmitterAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 694 · prototype

```
bool UNiagaraEmitter::CanObtainEmitterAttribute(const FNiagaraVariableBase & InVarWithUniqueNameNamespace,FNiagaraTypeDefinition & OutBoundType) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372828)

<a id="sym-364973"></a>

## UNiagaraEmitter::OnUniqueEmitterNameChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 697 · prototype

```
void UNiagaraEmitter::OnUniqueEmitterNameChanged(const FString & OldName)
```

[Разбор связанной реализации](symbols-0373.md#sym-372775)

<a id="sym-364974"></a>

## UNiagaraEmitter::HandleVariableRenamed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 701 · prototype

```
void UNiagaraEmitter::HandleVariableRenamed(const FNiagaraVariable & InOldVariable,const FNiagaraVariable & InNewVariable,bool bUpdateContexts,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372786)

<a id="sym-364975"></a>

## UNiagaraEmitter::HandleVariableRemoved

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 702 · prototype

```
void UNiagaraEmitter::HandleVariableRemoved(const FNiagaraVariable & InOldVariable,bool bUpdateContexts,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372787)

<a id="sym-364976"></a>

## UNiagaraEmitter::GetParameterDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 708 · function

```
const TArray<FParameterDefinitionsSubscription> & UNiagaraEmitter::GetParameterDefinitionsSubscriptions() const
```

Границы Ctags · строки 708–708

```
708 Возвращает ParameterDefinitionsSubscriptions
```

<a id="sym-364977"></a>

## UNiagaraEmitter::GetParameterDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 709 · function

```
TArray<FParameterDefinitionsSubscription> & UNiagaraEmitter::GetParameterDefinitionsSubscriptions()
```

Границы Ctags · строки 709–709

```
709 Возвращает ParameterDefinitionsSubscriptions
```

<a id="sym-364978"></a>

## UNiagaraEmitter::GetAllSourceScripts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 712 · prototype

```
TArray<UNiagaraScriptSourceBase * > UNiagaraEmitter::GetAllSourceScripts()
```

[Разбор связанной реализации](symbols-0373.md#sym-372788)

Комментарий исходника

```
Get all UNiagaraScriptSourceBase of this subscriber.
```

<a id="sym-364979"></a>

## UNiagaraEmitter::GetSourceObjectPathName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 715 · prototype

```
FString UNiagaraEmitter::GetSourceObjectPathName() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372789)

Комментарий исходника

```
Get the path to the UObject of this subscriber.
```

<a id="sym-364980"></a>

## UNiagaraEmitter::GetEditorOnlyParametersAdapters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 718 · prototype

```
TArray<UNiagaraEditorParametersAdapterBase * > UNiagaraEmitter::GetEditorOnlyParametersAdapters()
```

[Разбор связанной реализации](symbols-0373.md#sym-372790)

Комментарий исходника

```
Get All adapters to editor only script vars owned directly by this subscriber.
```

<a id="sym-364981"></a>

## UNiagaraEmitter::GetCachedTraversalData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 722 · prototype

```
const TSharedPtr<FNiagaraGraphCachedDataBase,ESPMode::ThreadSafe> & UNiagaraEmitter::GetCachedTraversalData(const FGuid & EmitterVersion) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372791)

Комментарий исходника

```
Get the cached parameter map traversal for this emitter.
```

<a id="sym-364982"></a>

## UNiagaraEmitter::InvalidateCachedTraversalData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 723 · prototype

```
void UNiagaraEmitter::InvalidateCachedTraversalData(const FGuid & EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372792)

<a id="sym-364983"></a>

## UNiagaraEmitter::IsEnabledOnPlatform

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 726 · prototype

```
bool UNiagaraEmitter::IsEnabledOnPlatform(const FString & PlatformName) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372793)

<a id="sym-364984"></a>

## UNiagaraEmitter::GetLatestEmitterData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 729 · prototype

```
FVersionedNiagaraEmitterData * UNiagaraEmitter::GetLatestEmitterData()
```

[Разбор связанной реализации](symbols-0373.md#sym-372829)

Комментарий исходника

```
Returns the emitter data for latest exposed version.
```

<a id="sym-364985"></a>

## UNiagaraEmitter::GetLatestEmitterData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 730 · prototype

```
const FVersionedNiagaraEmitterData * UNiagaraEmitter::GetLatestEmitterData() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372830)

<a id="sym-364986"></a>

## UNiagaraEmitter::GetEmitterData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 733 · prototype

```
FVersionedNiagaraEmitterData * UNiagaraEmitter::GetEmitterData(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0373.md#sym-372832)

Комментарий исходника

```
Returns the emitter data for a specific version or nullptr if no such version is found. For the null-Guid it returns the exposed version.
```

<a id="sym-364987"></a>

## UNiagaraEmitter::GetEmitterData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 734 · prototype

```
const FVersionedNiagaraEmitterData * UNiagaraEmitter::GetEmitterData(const FGuid & VersionGuid) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372831)

<a id="sym-364988"></a>

## UNiagaraEmitter::GetAllAvailableVersions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 737 · prototype

```
TArray<FNiagaraAssetVersion> UNiagaraEmitter::GetAllAvailableVersions() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372833)

Комментарий исходника

```
Returns all available versions for this emitter.
```

<a id="sym-364989"></a>

## UNiagaraEmitter::ForEachVersionData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 740 · prototype

```
void UNiagaraEmitter::ForEachVersionData(TAction Func) const
```

[Разбор связанной реализации](symbols-0366.md#sym-365038)

<a id="sym-364990"></a>

## UNiagaraEmitter::ForEachVersionData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 743 · prototype

```
void UNiagaraEmitter::ForEachVersionData(TAction Func)
```

[Разбор связанной реализации](symbols-0366.md#sym-365039)

<a id="sym-364991"></a>

## UNiagaraEmitter::GetVersionDataAccessor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 745 · prototype

```
TSharedPtr<FNiagaraVersionDataAccessor> UNiagaraEmitter::GetVersionDataAccessor(const FGuid & Version)
```

[Разбор связанной реализации](symbols-0373.md#sym-372844)

<a id="sym-364992"></a>

## UNiagaraEmitter::IsVersioningEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 748 · function

```
bool UNiagaraEmitter::IsVersioningEnabled() const
```

AST · строки 748–748

```
748 Возвращает bVersioningEnabled
```

<a id="sym-364993"></a>

## UNiagaraEmitter::GetExposedVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 751 · prototype

```
FNiagaraAssetVersion UNiagaraEmitter::GetExposedVersion() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372845)

Комментарий исходника

```
Returns the version of the exposed version data (i.e. the version used when adding an emitter to a system)
```

<a id="sym-364994"></a>

## UNiagaraEmitter::FindVersionData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 754 · prototype

```
FNiagaraAssetVersion const * UNiagaraEmitter::FindVersionData(const FGuid & VersionGuid) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372846)

Комментарий исходника

```
Returns the version data for the given guid, if it exists. Otherwise returns nullptr.
```

<a id="sym-364995"></a>

## UNiagaraEmitter::AddNewVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 757 · prototype

```
FGuid UNiagaraEmitter::AddNewVersion(int32 MajorVersion,int32 MinorVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372850)

Комментарий исходника

```
Creates a new data entry for the given version number. The version must be > 1.0 and must not collide with an already existing version. The data will be a copy of the previous minor version.
```

<a id="sym-364996"></a>

## UNiagaraEmitter::DeleteVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 760 · prototype

```
void UNiagaraEmitter::DeleteVersion(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0373.md#sym-372852)

Комментарий исходника

```
Deletes the version data for an existing version. The exposed version cannot be deleted and will result in an error. Does nothing if the guid does not exist in the version data.
```

<a id="sym-364997"></a>

## UNiagaraEmitter::ExposeVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 763 · prototype

```
void UNiagaraEmitter::ExposeVersion(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0373.md#sym-372853)

Комментарий исходника

```
Changes the exposed version. Does nothing if the guid does not exist in the version data.
```

<a id="sym-364998"></a>

## UNiagaraEmitter::EnableVersioning

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 766 · prototype

```
void UNiagaraEmitter::EnableVersioning()
```

[Разбор связанной реализации](symbols-0373.md#sym-372854)

Комментарий исходника

```
Enables versioning for this emitter asset.
```

<a id="sym-364999"></a>

## UNiagaraEmitter::DisableVersioning

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 769 · prototype

```
void UNiagaraEmitter::DisableVersioning(const FGuid & VersionGuidToUse)
```

[Разбор связанной реализации](symbols-0373.md#sym-372855)

Комментарий исходника

```
Disables versioning and keeps only the data from the given version guid. Note that this breaks ALL references from existing assets and should only be used when creating a copy of an emitter, as the effect is very destructive.
```

<a id="sym-365000"></a>

## UNiagaraEmitter::CheckVersionDataAvailable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 772 · prototype

```
void UNiagaraEmitter::CheckVersionDataAvailable()
```

[Разбор связанной реализации](symbols-0373.md#sym-372856)

Комментарий исходника

```
Makes sure that the default version data is available and fixes old emitter assets.
```


# Записи 1366001–1367000

[По модулям](README.md) · [Предыдущий том](symbols-1366.md) · [Следующий том](symbols-1368.md)

<a id="sym-1366001"></a>

## FStreamingAnimationData::UpdateStreamingStatus

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 73 · prototype

```
bool FStreamingAnimationData::UpdateStreamingStatus()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315619)

Комментарий исходника

```
Updates the streaming status of the animation and performs finalization when appropriate. The function returns
true while there are pending requests in flight and updating needs to continue.

@return					true if there are requests in flight, false otherwise
```

<a id="sym-1366002"></a>

## FStreamingAnimationData::HasPendingRequests

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 82 · prototype

```
bool FStreamingAnimationData::HasPendingRequests(TArray<uint32> & IndicesToLoad,TArray<uint32> & IndicesToFree) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315620)

Комментарий исходника

```
Checks whether the requested chunk indices differ from those loaded

@param IndicesToLoad		List of chunk indices that should be loaded
@param IndicesToFree		List of chunk indices that should be freed
@return Whether any changes to loaded chunks are required
```

<a id="sym-1366003"></a>

## FStreamingAnimationData::BeginPendingRequests

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 87 · prototype

```
void FStreamingAnimationData::BeginPendingRequests(const TArray<uint32> & IndicesToLoad,const TArray<uint32> & IndicesToFree)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315621)

Комментарий исходника

```
Kicks off any pending requests
```

<a id="sym-1366004"></a>

## FStreamingAnimationData::BlockTillAllRequestsFinished

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 95 · prototype

```
bool FStreamingAnimationData::BlockTillAllRequestsFinished(float TimeLimit=0.0f)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315623)

Комментарий исходника

```
Blocks till all pending requests are fulfilled.

@param TimeLimit		Optional time limit for processing, in seconds. Specifying 0 means infinite time limit.
@return				Return true if there are no requests left in flight, false if the time limit was reached before they were finished.
```

<a id="sym-1366005"></a>

## FStreamingAnimationData::GetMemorySize

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 98 · prototype

```
SIZE_T FStreamingAnimationData::GetMemorySize() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315627)

Комментарий исходника

```
Return the number of bytes used
```

<a id="sym-1366006"></a>

## FStreamingAnimationData::FStreamingAnimationData

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 102 · prototype

```
FStreamingAnimationData::FStreamingAnimationData(const FStreamingAnimationData & that)
```

Комментарий исходника

```
Don't allow copy construction as it could free shared memory
```

<a id="sym-1366007"></a>

## FStreamingAnimationData::operator =

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 103 · prototype

```
FStreamingAnimationData & FStreamingAnimationData::operator =(FStreamingAnimationData const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1366008"></a>

## FStreamingAnimationData::AddNewLoadedChunk

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 106 · prototype

```
FLoadedAnimationChunk & FStreamingAnimationData::AddNewLoadedChunk(uint32 ChunkIndex,FCompressedAnimSequence * ExistingData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315624)

Комментарий исходника

```
Creates a new chunk, returns the chunk index
```

<a id="sym-1366009"></a>

## FStreamingAnimationData::FreeLoadedChunk

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 107 · prototype

```
void FStreamingAnimationData::FreeLoadedChunk(FLoadedAnimationChunk & LoadedChunk)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315625)

<a id="sym-1366010"></a>

## FStreamingAnimationData::ResetRequestedChunks

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 108 · prototype

```
void FStreamingAnimationData::ResetRequestedChunks()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315626)

<a id="sym-1366011"></a>

## FAnimationStreamingManager::FAnimationStreamingManager

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 137 · prototype

```
FAnimationStreamingManager::FAnimationStreamingManager()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315628)

Комментарий исходника

```
Constructor, initializing all members
```

<a id="sym-1366012"></a>

## FAnimationStreamingManager::~FAnimationStreamingManager

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 139 · prototype

```
FAnimationStreamingManager::~FAnimationStreamingManager()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315629)

<a id="sym-1366013"></a>

## FAnimationStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 142 · prototype

```
void FAnimationStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything=false)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315633)

Комментарий исходника

```
IStreamingManager interface
```

<a id="sym-1366014"></a>

## FAnimationStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 143 · prototype

```
int32 FAnimationStreamingManager::BlockTillAllRequestsFinished(float TimeLimit=0.0f,bool bLogResults=false)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315634)

<a id="sym-1366015"></a>

## FAnimationStreamingManager::CancelForcedResources

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 144 · prototype

```
void FAnimationStreamingManager::CancelForcedResources()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315635)

<a id="sym-1366016"></a>

## FAnimationStreamingManager::NotifyLevelChange

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 145 · prototype

```
void FAnimationStreamingManager::NotifyLevelChange()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315636)

<a id="sym-1366017"></a>

## FAnimationStreamingManager::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 146 · prototype

```
void FAnimationStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315637)

<a id="sym-1366018"></a>

## FAnimationStreamingManager::AddLevel

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 147 · prototype

```
void FAnimationStreamingManager::AddLevel(class ULevel * Level)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315638)

<a id="sym-1366019"></a>

## FAnimationStreamingManager::RemoveLevel

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 148 · prototype

```
void FAnimationStreamingManager::RemoveLevel(class ULevel * Level)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315639)

<a id="sym-1366020"></a>

## FAnimationStreamingManager::NotifyLevelOffset

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 149 · prototype

```
void FAnimationStreamingManager::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315640)

<a id="sym-1366021"></a>

## FAnimationStreamingManager::AddStreamingAnim

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 153 · prototype

```
void FAnimationStreamingManager::AddStreamingAnim(UAnimStreamable * Anim)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315641)

Комментарий исходника

```
IAnimationStreamingManager interface
```

<a id="sym-1366022"></a>

## FAnimationStreamingManager::RemoveStreamingAnim

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 154 · prototype

```
bool FAnimationStreamingManager::RemoveStreamingAnim(UAnimStreamable * Anim)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315642)

<a id="sym-1366023"></a>

## FAnimationStreamingManager::GetMemorySizeForAnim

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 155 · prototype

```
SIZE_T FAnimationStreamingManager::GetMemorySizeForAnim(const UAnimStreamable * Anim)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315632)

<a id="sym-1366024"></a>

## FAnimationStreamingManager::GetLoadedChunk

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 156 · prototype

```
const FCompressedAnimSequence * FAnimationStreamingManager::GetLoadedChunk(const UAnimStreamable * Anim,uint32 ChunkIndex,bool bTrackAsRequested) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315643)

<a id="sym-1366025"></a>

## FAnimationStreamingManager::OnAsyncFileCallback

Source/Runtime/Engine/Public/Animation/AnimationStreaming.h, строка 160 · prototype

```
void FAnimationStreamingManager::OnAsyncFileCallback(FStreamingAnimationData * StreamingAnimData,int32 ChunkIndex,int64 ReadSize,IBulkDataIORequest * ReadRequest,bool bWasCancelled)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315630)

Комментарий исходника

```
Called when an async callback is made on an async loading animation chunk request.
```

<a id="sym-1366026"></a>

## UE::Anim::CBlendableAttribute::Requires

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 28 · prototype

```
decltype(Val.Multiply (.5f),Val.Accumulate (Val,1.f,(EAdditiveAnimationType)0),Val.MakeAdditive (Val),Val.Interpolate (Val,0.5f)) UE::Anim::CBlendableAttribute::Requires(T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1366027"></a>

## UE::Anim::CNormalizedAttribute::Requires

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 40 · prototype

```
decltype(Val.Normalize ()) UE::Anim::CNormalizedAttribute::Requires(T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1366028"></a>

## UE::Anim::AttributeTypes::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 47 · prototype

```
UE::Anim::AttributeTypes::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAttributeTypesChanged,const UScriptStruct *,bool)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAttributeTypesChanged,const UScriptStruct *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1366029"></a>

## UE::Anim::AttributeTypes::RegisterNonBlendableType

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 56 · prototype

```
bool UE::Anim::AttributeTypes::RegisterNonBlendableType(const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315719)

Комментарий исходника

```
Register user defined structs as non-blendable animation attribute
```

<a id="sym-1366030"></a>

## UE::Anim::AttributeTypes::UnregisterType

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 59 · prototype

```
void UE::Anim::AttributeTypes::UnregisterType(const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315720)

Комментарий исходника

```
Unregisters a specific attribute type and deletes its associated blend operator
```

<a id="sym-1366031"></a>

## UE::Anim::AttributeTypes::LazyInitialize

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 63 · function

```
void UE::Anim::AttributeTypes::LazyInitialize()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1366032"></a>

## UE::Anim::AttributeTypes::GetOnAttributeTypesChanged

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 65 · function

```
FOnAttributeTypesChanged & UE::Anim::AttributeTypes::GetOnAttributeTypesChanged()
```

Границы Ctags · строки 65–65

```
65 Возвращает OnAttributeTypesChangedDelegate
```

<a id="sym-1366033"></a>

## UE::Anim::AttributeTypes::RegisterTypeWithOperator

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 69 · function

```
void UE::Anim::AttributeTypes::RegisterTypeWithOperator(OperatorArgs &&...args)
```

AST · строки 69–81

```
71 Операция — static_assert(TAttributeTypeTraits<AttributeType>::WithCustomBlendOperator, "Attribute type does not require a custom blend operation");
72 Объявляет — UScriptStruct* ScriptStruct = AttributeType::StaticStruct();
74 Вызывает AttributeTypes::RegisteredTypes.Add(ScriptStruct)
75 Вызывает AttributeTypes::Operators.Add(MakeUnique<OperatorType>(Forward<OperatorArgs>(args)...))
77 Если (!UE::Anim::TAttributeTypeTraits<AttributeType>::StepInterpolate)
79   Вызывает AttributeTypes::InterpolatableTypes.Add(ScriptStruct)
```

<a id="sym-1366034"></a>

## UE::Anim::AttributeTypes::RegisterType

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 85 · function

```
void UE::Anim::AttributeTypes::RegisterType()
```

AST · строки 85–108

```
87 Операция — static_assert(!TAttributeTypeTraits<AttributeType>::WithCustomBlendOperator, "Attribute type requires a custom blend operation");
89 Объявляет — UScriptStruct* ScriptStruct = AttributeType::StaticStruct();
90 Вызывает AttributeTypes::RegisteredTypes.Add(ScriptStruct)
92 Если (UE::Anim::TAttributeTypeTraits<AttributeType>::IsBlendable)
94   Операция — static_assert(TModels_V<CBlendableAttribute, AttributeType>, "Missing function implementations required for Attribute blending");
96   Если (UE::Anim::TAttributeTypeTraits<AttributeType>::RequiresNormalization)
98     Операция — static_assert(TModels_V<CNormalizedAttribute, AttributeType>, "Missing function implementations required for Attribute normalization");
101   Если (!UE::Anim::TAttributeTypeTraits<AttributeType>::StepInterpolate)
103     Вызывает AttributeTypes::InterpolatableTypes.Add(ScriptStruct)
107 Вызывает AttributeTypes::Operators.Add(MakeUnique<TAttributeBlendOperator<AttributeType>>())
```

<a id="sym-1366035"></a>

## UE::Anim::AttributeTypes::UnregisterType

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 112 · function

```
void UE::Anim::AttributeTypes::UnregisterType()
```

AST · строки 112–124

```
114 Если (UObjectInitialized())
116   Объявляет — UScriptStruct* ScriptStruct = AttributeType::StaticStruct();
117   Объявляет — const int32 Index = AttributeTypes::RegisteredTypes.IndexOfByKey(ScriptStruct);
118   Если (Index != INDEX_NONE)
120     Вызывает AttributeTypes::RegisteredTypes.RemoveAtSwap(Index)
121     Вызывает AttributeTypes::Operators.RemoveAtSwap(Index)
```

<a id="sym-1366036"></a>

## UE::Anim::AttributeTypes::GetTypeOperator

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 127 · function

```
const IAttributeBlendOperator * UE::Anim::AttributeTypes::GetTypeOperator(TWeakObjectPtr<const UScriptStruct> WeakStruct)
```

AST · строки 127–133

```
129 Объявляет — const int32 Index = AttributeTypes::RegisteredTypes.IndexOfByKey(WeakStruct);
130 Вызывает ensure(WeakStruct.IsValid())
131 Вызывает checkf(Index != INDEX_NONE, TEXT("Missing operator for attribute, type %s was not registered previously"), *WeakStruct->GetName())
132 Возвращает AttributeTypes::Operators[Index].Get()
```

<a id="sym-1366037"></a>

## UE::Anim::AttributeTypes::CanInterpolateType

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 136 · function

```
bool UE::Anim::AttributeTypes::CanInterpolateType(TWeakObjectPtr<const UScriptStruct> WeakStruct)
```

Возвращает результат AttributeTypes::InterpolatableTypes.Contains с аргументами WeakStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает AttributeTypes::InterpolatableTypes.Contains(WeakStruct)
```

<a id="sym-1366038"></a>

## UE::Anim::AttributeTypes::IsTypeRegistered

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 142 · function

```
bool UE::Anim::AttributeTypes::IsTypeRegistered(const UScriptStruct * ScriptStruct)
```

Возвращает результат AttributeTypes::RegisteredTypes.Contains с аргументами ScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает AttributeTypes::RegisteredTypes.Contains(ScriptStruct)
```

<a id="sym-1366039"></a>

## UE::Anim::AttributeTypes::GetRegisteredTypes

Source/Runtime/Engine/Public/Animation/AttributeTypes.h, строка 148 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> & UE::Anim::AttributeTypes::GetRegisteredTypes()
```

Границы Ctags · строки 148–151

```
150 Возвращает AttributeTypes::RegisteredTypes
```

<a id="sym-1366040"></a>

## UE::Anim::TAttributeContainerAccessor::GetValues

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 48 · function

```
TArray<TWrappedAttribute<InAllocator>> & UE::Anim::TAttributeContainerAccessor::GetValues(TAttributeContainer<BoneIndexType,InAllocator> & Attributes,int32 TypeIndex)
```

Возвращает результат Attributes.GetValuesInternal с аргументами TypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–48

```
48 Возвращает Attributes.GetValuesInternal(TypeIndex)
```

<a id="sym-1366041"></a>

## UE::Anim::TAttributeContainerAccessor::GetKeys

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 49 · function

```
TArray<FAttributeId> & UE::Anim::TAttributeContainerAccessor::GetKeys(TAttributeContainer<BoneIndexType,InAllocator> & Attributes,int32 TypeIndex)
```

Возвращает результат Attributes.GetKeysInternal с аргументами TypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–49

```
49 Возвращает Attributes.GetKeysInternal(TypeIndex)
```

<a id="sym-1366042"></a>

## UE::Anim::Attributes::GetAttributeValue

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 60 · prototype

```
void UE::Anim::Attributes::GetAttributeValue(FStackAttributeContainer & OutAttributes,const FCompactPoseBoneIndex & PoseBoneIndex,const FAnimatedBoneAttribute & Attribute,const FAnimExtractContext & ExtractionContext)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315721)

<a id="sym-1366043"></a>

## UE::Anim::Attributes::GetAttributeValue

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 62 · prototype

```
void UE::Anim::Attributes::GetAttributeValue(FStackAttributeContainer & OutAttributes,const FCompactPoseBoneIndex & PoseBoneIndex,const FAnimatedBoneAttribute & Attribute,double CurrentTime)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315722)

<a id="sym-1366044"></a>

## UE::Anim::Attributes::BlendAttributes

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 66 · prototype

```
void UE::Anim::Attributes::BlendAttributes(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const float> SourceWeights,FStackAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315723)

Комментарий исходника

```
Blend custom attribute values from N set of inputs
```

<a id="sym-1366045"></a>

## UE::Anim::Attributes::BlendAttributes

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 69 · prototype

```
void UE::Anim::Attributes::BlendAttributes(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const TArrayView<const float> SourceWeights,FStackAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315724)

Комментарий исходника

```
Blend custom attribute values from N set of inputs (ptr-values)
```

<a id="sym-1366046"></a>

## UE::Anim::Attributes::BlendAttributes

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 72 · prototype

```
void UE::Anim::Attributes::BlendAttributes(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const float> SourceWeights,const TArrayView<const int32> SourceWeightsIndices,FStackAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315725)

Комментарий исходника

```
Blend custom attribute values from N set of inputs, using input weight remapping
```

<a id="sym-1366047"></a>

## UE::Anim::Attributes::BlendAttributesPerBone

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 75 · prototype

```
void UE::Anim::Attributes::BlendAttributesPerBone(const FStackAttributeContainer & SourceAttributes1,const FStackAttributeContainer & SourceAttributes2,const TArrayView<const float> WeightsOfSource2,FStackAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315732)

Комментарий исходника

```
Blend custom attribute values from 2 inputs, using per-bone weights
```

<a id="sym-1366048"></a>

## UE::Anim::Attributes::BlendAttributesPerBone

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 78 · prototype

```
void UE::Anim::Attributes::BlendAttributesPerBone(TArrayView<const FStackAttributeContainer> SourceAttributes,TArrayView<const int32> PerBoneInterpolationIndices,TArrayView<const FBlendSampleData> BlendSampleDataCache,FStackAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315733)

Комментарий исходника

```
Blend custom attribute values from N set of inputs, using N number of blend samples
```

<a id="sym-1366049"></a>

## UE::Anim::Attributes::BlendAttributesPerBone

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 81 · prototype

```
void UE::Anim::Attributes::BlendAttributesPerBone(TArrayView<const FStackAttributeContainer> SourceAttributes,TArrayView<const int32> PerBoneInterpolationIndices,TArrayView<const FBlendSampleData> BlendSampleDataCache,TArrayView<const int32> BlendSampleDataCacheIndices,FStackAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315734)

Комментарий исходника

```
Blend custom attribute values from N set of inputs, using N number of blend samples
```

<a id="sym-1366050"></a>

## UE::Anim::Attributes::BlendAttributesPerBoneFilter

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 84 · prototype

```
void UE::Anim::Attributes::BlendAttributesPerBoneFilter(const FStackAttributeContainer & BaseAttributes,const TArrayView<const FStackAttributeContainer> BlendAttributes,const TConstArrayView<FPerBoneBlendWeight> BoneBlendWeights,FStackAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315735)

Комментарий исходника

```
Blend custom attribute values from N set of inputs, using bone filter pose weights
```

<a id="sym-1366051"></a>

## UE::Anim::Attributes::OverrideAttributes

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 87 · prototype

```
void UE::Anim::Attributes::OverrideAttributes(const FStackAttributeContainer & SourceAttributes,FStackAttributeContainer & OutAttributes,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315726)

Комментарий исходника

```
Add any new or override existing custom attributes
```

<a id="sym-1366052"></a>

## UE::Anim::Attributes::AccumulateAttributes

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 90 · prototype

```
void UE::Anim::Attributes::AccumulateAttributes(const FStackAttributeContainer & SourceAttributes,FStackAttributeContainer & OutAttributes,float Weight,EAdditiveAnimationType AdditiveType)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315727)

Комментарий исходника

```
Add any new or accumulate with existing custom attributes
```

<a id="sym-1366053"></a>

## UE::Anim::Attributes::AccumulateAttributesWithOverrideWeights

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 93 · prototype

```
void UE::Anim::Attributes::AccumulateAttributesWithOverrideWeights(const FStackAttributeContainer & SourceAttributes,FStackAttributeContainer & OutAttributes,const TMap<FAttributeId,float> & AttributeWeightOverrides,float Weight,EAdditiveAnimationType AdditiveType)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315728)

Комментарий исходника

```
Add any new or accumulate with existing custom attributes with optional per attribute weight overrides
```

<a id="sym-1366054"></a>

## UE::Anim::Attributes::ConvertToAdditive

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 96 · prototype

```
void UE::Anim::Attributes::ConvertToAdditive(const FStackAttributeContainer & BaseAttributes,FStackAttributeContainer & OutAdditiveAttributes)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315729)

Комментарий исходника

```
Add (negated) any new or subtract from existing custom attributes
```

<a id="sym-1366055"></a>

## UE::Anim::Attributes::CopyAndRemapAttributes

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 99 · prototype

```
void UE::Anim::Attributes::CopyAndRemapAttributes(const FMeshAttributeContainer & SourceAttributes,FStackAttributeContainer & OutAttributes,const TMap<int32,int32> & BoneMapToSource,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315730)

Комментарий исходника

```
Copy attributes from source, and remap the bone indices according to BoneMapToSource
```

<a id="sym-1366056"></a>

## UE::Anim::Attributes::InterpolateAttributes

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 102 · prototype

```
void UE::Anim::Attributes::InterpolateAttributes(FMeshAttributeContainer & FromAttributes,const FMeshAttributeContainer & ToAttributes,float Alpha)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315731)

Комментарий исходника

```
Interpolates between two sets of attributes
```

<a id="sym-1366057"></a>

## UE::Anim::Attributes::MirrorAttributes

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 105 · prototype

```
void UE::Anim::Attributes::MirrorAttributes(FStackAttributeContainer & Attributes,const UMirrorDataTable & MirrorDataTable,const TArray<FCompactPoseBoneIndex> & CompactPoseMirrorBones)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315737)

Комментарий исходника

```
Mirror (swap) attributes with the specified MirrorDataTable. Attributes are swapped using the bone mapping such that bones which are mirrored swap attributes
```

<a id="sym-1366058"></a>

## UE::Anim::Attributes::MirrorAttributes

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 108 · prototype

```
void UE::Anim::Attributes::MirrorAttributes(FStackAttributeContainer & Attributes,const UMirrorDataTable & MirrorDataTable)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315736)

<a id="sym-1366059"></a>

## UE::Anim::Attributes::GetAttributeBlendType

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 111 · prototype

```
ECustomAttributeBlendType UE::Anim::Attributes::GetAttributeBlendType(const FName & InName)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315741)

Комментарий исходника

```
Helper functionality to retrieve the correct blend type (from UAnimationSettings) for the provided attribute name
```

<a id="sym-1366060"></a>

## UE::Anim::Attributes::GetAttributeBlendType

Source/Runtime/Engine/Public/Animation/AttributesRuntime.h, строка 114 · prototype

```
ECustomAttributeBlendType UE::Anim::Attributes::GetAttributeBlendType(const FAttributeId & Info)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315742)

Комментарий исходника

```
Helper functionality to retrieve the correct blend type (from UAnimationSettings) for the provided attribute info
```

<a id="sym-1366061"></a>

## FBoneReference::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 15 · prototype

```
FBoneReference::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1366062"></a>

## FBoneReference::FBoneReference

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 31 · function

```
FBoneReference::FBoneReference()
```

AST · строки 31–37

```
32 Инициализирует — : BoneName(NAME_None) , BoneIndex(INDEX_NONE) , bUseSkeletonIndex(false) , CachedCompactPoseIndex(INDEX_NONE)
36 Пустое тело функции.
```

<a id="sym-1366063"></a>

## FBoneReference::FBoneReference

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 39 · function

```
FBoneReference::FBoneReference(const FName & InBoneName)
```

AST · строки 39–45

```
40 Инициализирует — : BoneName(InBoneName) , BoneIndex(INDEX_NONE) , bUseSkeletonIndex(false) , CachedCompactPoseIndex(INDEX_NONE)
44 Пустое тело функции.
```

<a id="sym-1366064"></a>

## FBoneReference::operator ==

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 47 · function

```
bool FBoneReference::operator ==(const FBoneReference & Other) const
```

Результат определяет оператор == для левого операнда BoneName и правого операнда Other.BoneName.

AST · строки 47–50

```
49 Возвращает BoneName == Other.BoneName
```

<a id="sym-1366065"></a>

## FBoneReference::operator !=

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 52 · function

```
bool FBoneReference::operator !=(const FBoneReference & Other) const
```

Результат определяет оператор != для левого операнда BoneName и правого операнда Other.BoneName.

AST · строки 52–55

```
54 Возвращает BoneName != Other.BoneName
```

<a id="sym-1366066"></a>

## FBoneReference::Initialize

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 58 · prototype

```
bool FBoneReference::Initialize(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316001)

Комментарий исходника

```
Initialize Bone Reference, return TRUE if success, otherwise, return false *
```

<a id="sym-1366067"></a>

## FBoneReference::Initialize

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 63 · prototype

```
bool FBoneReference::Initialize(const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316002)

Комментарий исходника

```
only used by blendspace 'PerBoneBlend'. This is skeleton indices since the input is skeleton
@note, if you use this function, it won't work with GetCompactPoseIndex, GetMeshPoseIndex;
it triggers ensure in those functions
```

<a id="sym-1366068"></a>

## FBoneReference::Reset

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 66 · function

```
void FBoneReference::Reset()
```

AST · строки 66–70

```
68 Записывает в BoneName значение NAME_None
69 Вызывает InvalidateCachedBoneIndex()
```

<a id="sym-1366069"></a>

## FBoneReference::HasValidSetup

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 73 · function

```
bool FBoneReference::HasValidSetup() const
```

AST · строки 73–76

```
75 Возвращает (BoneIndex != INDEX_NONE)
```

<a id="sym-1366070"></a>

## FBoneReference::IsValidToEvaluate

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 79 · prototype

```
bool FBoneReference::IsValidToEvaluate(const FBoneContainer & RequiredBones) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316003)

Комментарий исходника

```
return true if has valid index, and required bones contain it *
```

<a id="sym-1366071"></a>

## FBoneReference::IsValidToEvaluate

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 81 · function

```
bool FBoneReference::IsValidToEvaluate() const
```

AST · строки 81–84

```
83 Возвращает (!bUseSkeletonIndex && CachedCompactPoseIndex != INDEX_NONE)
```

<a id="sym-1366072"></a>

## FBoneReference::InvalidateCachedBoneIndex

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 86 · function

```
void FBoneReference::InvalidateCachedBoneIndex()
```

AST · строки 86–90

```
88 Записывает в BoneIndex значение INDEX_NONE
89 Записывает в CachedCompactPoseIndex значение FCompactPoseBoneIndex(INDEX_NONE)
```

<a id="sym-1366073"></a>

## FBoneReference::GetSkeletonPoseIndex

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 92 · prototype

```
FSkeletonPoseBoneIndex FBoneReference::GetSkeletonPoseIndex(const FBoneContainer & RequiredBones) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316004)

<a id="sym-1366074"></a>

## FBoneReference::GetMeshPoseIndex

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 94 · prototype

```
FMeshPoseBoneIndex FBoneReference::GetMeshPoseIndex(const FBoneContainer & RequiredBones) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316005)

<a id="sym-1366075"></a>

## FBoneReference::GetCompactPoseIndex

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 96 · prototype

```
FCompactPoseBoneIndex FBoneReference::GetCompactPoseIndex(const FBoneContainer & RequiredBones) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316006)

<a id="sym-1366076"></a>

## FBoneReference::Serialize

Source/Runtime/Engine/Public/Animation/BoneReference.h, строка 101 · prototype

```
bool FBoneReference::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316008)

<a id="sym-1366077"></a>

## FSocketReference::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 23 · prototype

```
FSocketReference::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1366078"></a>

## FSocketReference::FSocketReference

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 38 · function

```
FSocketReference::FSocketReference()
```

AST · строки 38–42

```
39 Инициализирует — : CachedSocketMeshBoneIndex(INDEX_NONE) , CachedSocketCompactBoneIndex(INDEX_NONE)
41 Пустое тело функции.
```

<a id="sym-1366079"></a>

## FSocketReference::FSocketReference

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 44 · function

```
FSocketReference::FSocketReference(const FName & InSocketName)
```

AST · строки 44–49

```
45 Инициализирует — : SocketName(InSocketName) , CachedSocketMeshBoneIndex(INDEX_NONE) , CachedSocketCompactBoneIndex(INDEX_NONE)
48 Пустое тело функции.
```

<a id="sym-1366080"></a>

## FSocketReference::InitializeSocketInfo

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 51 · prototype

```
void FSocketReference::InitializeSocketInfo(const FAnimInstanceProxy * InAnimInstanceProxy)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316009)

<a id="sym-1366081"></a>

## FSocketReference::InitialzeCompactBoneIndex

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 52 · prototype

```
void FSocketReference::InitialzeCompactBoneIndex(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316010)

<a id="sym-1366082"></a>

## FSocketReference::HasValidSetup

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 57 · function

```
bool FSocketReference::HasValidSetup() const
```

AST · строки 57–60

```
59 Возвращает (CachedSocketMeshBoneIndex.IsValid())
```

<a id="sym-1366083"></a>

## FSocketReference::IsValidToEvaluate

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 62 · function

```
bool FSocketReference::IsValidToEvaluate() const
```

AST · строки 62–65

```
64 Возвращает (CachedSocketCompactBoneIndex.IsValid())
```

<a id="sym-1366084"></a>

## FSocketReference::GetCachedSocketCompactBoneIndex

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 67 · function

```
FCompactPoseBoneIndex FSocketReference::GetCachedSocketCompactBoneIndex() const
```

AST · строки 67–70

```
69 Возвращает CachedSocketCompactBoneIndex
```

<a id="sym-1366085"></a>

## FSocketReference::GetAnimatedSocketTransform

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 73 · function

```
FTransform FSocketReference::GetAnimatedSocketTransform(struct FCSPose<poseType> & InPose) const
```

AST · строки 73–83

```
76 Если (CachedSocketCompactBoneIndex.IsValid())
78   Объявляет — FTransform BoneTransform = InPose.GetComponentSpaceTransform(CachedSocketCompactBoneIndex);
79   Возвращает CachedSocketLocalTransform * BoneTransform
82 Возвращает FTransform::Identity
```

<a id="sym-1366086"></a>

## FSocketReference::InvalidateCachedBoneIndex

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 85 · function

```
void FSocketReference::InvalidateCachedBoneIndex()
```

AST · строки 85–89

```
87 Записывает в CachedSocketMeshBoneIndex значение FMeshPoseBoneIndex(INDEX_NONE)
88 Записывает в CachedSocketCompactBoneIndex значение FCompactPoseBoneIndex(INDEX_NONE)
```

<a id="sym-1366087"></a>

## FBoneSocketTarget::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 95 · prototype

```
FBoneSocketTarget::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1366088"></a>

## FBoneSocketTarget::FBoneSocketTarget

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 106 · function

```
FBoneSocketTarget::FBoneSocketTarget(FName InName=NAME_None,bool bInUseSocket=false)
```

AST · строки 106–118

```
108 Записывает в bUseSocket значение bInUseSocket
110 Если (bUseSocket)
112   Записывает в SocketReference.SocketName значение InName
114 Иначе
116   Записывает в BoneReference.BoneName значение InName
```

<a id="sym-1366089"></a>

## FBoneSocketTarget::InitializeBoneReferences

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 120 · function

```
void FBoneSocketTarget::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST · строки 120–132

```
122 Если (bUseSocket)
124   Вызывает SocketReference.InitialzeCompactBoneIndex(RequiredBones)
125   Вызывает BoneReference.InvalidateCachedBoneIndex()
127 Иначе
129   Вызывает BoneReference.Initialize(RequiredBones)
130   Вызывает SocketReference.InvalidateCachedBoneIndex()
```

<a id="sym-1366090"></a>

## FBoneSocketTarget::Initialize

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 135 · function

```
void FBoneSocketTarget::Initialize(const FAnimInstanceProxy * InAnimInstanceProxy)
```

AST · строки 135–141

```
137 Если (bUseSocket)
139   Вызывает SocketReference.InitializeSocketInfo(InAnimInstanceProxy)
```

<a id="sym-1366091"></a>

## FBoneSocketTarget::HasValidSetup

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 145 · function

```
bool FBoneSocketTarget::HasValidSetup() const
```

AST · строки 145–153

```
147 Если (bUseSocket)
149   Возвращает SocketReference.HasValidSetup()
152 Возвращает BoneReference.BoneIndex != INDEX_NONE
```

<a id="sym-1366092"></a>

## FBoneSocketTarget::HasTargetSetup

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 155 · function

```
bool FBoneSocketTarget::HasTargetSetup() const
```

AST · строки 155–163

```
157 Если (bUseSocket)
159   Возвращает (SocketReference.SocketName != NAME_None)
162 Возвращает (BoneReference.BoneName != NAME_None)
```

<a id="sym-1366093"></a>

## FBoneSocketTarget::GetTargetSetup

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 165 · function

```
FName FBoneSocketTarget::GetTargetSetup() const
```

AST · строки 165–173

```
167 Если (bUseSocket)
169   Возвращает (SocketReference.SocketName)
172 Возвращает (BoneReference.BoneName)
```

<a id="sym-1366094"></a>

## FBoneSocketTarget::IsValidToEvaluate

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 176 · function

```
bool FBoneSocketTarget::IsValidToEvaluate(const FBoneContainer & RequiredBones) const
```

AST · строки 176–184

```
178 Если (bUseSocket)
180   Возвращает SocketReference.IsValidToEvaluate()
183 Возвращает BoneReference.IsValidToEvaluate(RequiredBones)
```

<a id="sym-1366095"></a>

## FBoneSocketTarget::GetCompactPoseBoneIndex

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 188 · function

```
FCompactPoseBoneIndex FBoneSocketTarget::GetCompactPoseBoneIndex() const
```

AST · строки 188–196

```
190 Если (bUseSocket)
192   Возвращает SocketReference.GetCachedSocketCompactBoneIndex()
195 Возвращает BoneReference.CachedCompactPoseIndex
```

<a id="sym-1366096"></a>

## FBoneSocketTarget::GetTargetTransform

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 200 · function

```
FTransform FBoneSocketTarget::GetTargetTransform(const FVector & TargetOffset,FCSPose<poseType> & InPose,const FTransform & InComponentToWorld) const
```

AST · строки 200–252

```
202 Объявляет — FTransform OutTargetTransform;
204 Объявляет — auto SetComponentSpaceOffset = [](const FVector& InTargetOffset, const FTransform& LocalInComponentToWorld, FTransform& LocalOutTargetTransform) { LocalOutTargetTransform.SetIdentity(); FVector CSTargetOffset = LocalInComponentToWorld.InverseTransformPosition(InTargetOffset); LocalOutTargetTransform.SetLocation(CSTargetOffset); };
211 Если (bUseSocket)
214   Если (SocketReference.IsValidToEvaluate())
216     Объявляет — FTransform SocketTransformInCS = SocketReference.GetAnimatedSocketTransform(InPose);
218     Объявляет — FVector CSTargetOffset = SocketTransformInCS.TransformPosition(TargetOffset);
219     Записывает в OutTargetTransform значение SocketTransformInCS
220     Вызывает OutTargetTransform.SetLocation(CSTargetOffset)
222   Иначе
225     Вызывает SetComponentSpaceOffset(TargetOffset, InComponentToWorld, OutTargetTransform)
229 Иначе
229   Если (BoneReference.HasValidSetup())
231     Если (BoneReference.IsValidToEvaluate() && InPose.GetPose().IsValid() && ensureMsgf(InPose.GetPose().IsValidIndex(BoneReference.CachedCompactPoseIndex), TEXT("Invalid Cached Pose : Name %s(Bone Index (%d), Cached (%d))"), *BoneReference.BoneName.ToString(), BoneReference.BoneIndex, BoneReference.CachedCompactPoseIndex.GetInt()))
235       Записывает в OutTargetTransform значение InPose.GetComponentSpaceTransform(BoneReference.CachedCompactPoseIndex)
236       Объявляет — FVector CSTargetOffset = OutTargetTransform.TransformPosition(TargetOffset);
237       Вызывает OutTargetTransform.SetLocation(CSTargetOffset)
239     Иначе
242       Вызывает SetComponentSpaceOffset(TargetOffset, InComponentToWorld, OutTargetTransform)
245   Иначе
248     Вызывает SetComponentSpaceOffset(TargetOffset, InComponentToWorld, OutTargetTransform)
251 Возвращает OutTargetTransform
```

<a id="sym-1366097"></a>

## FBoneSocketTarget::GetTargetTransform::__anond31c736c0102

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 205 · function

```
FBoneSocketTarget::GetTargetTransform::__anond31c736c0102(const FVector& InTargetOffset, const FTransform& LocalInComponentToWorld, FTransform& LocalOutTargetTransform)
```

Лямбда AST · строки 205–209

```
204 Захват лямбды — []
206 Вызывает LocalOutTargetTransform.SetIdentity()
207 Объявляет — FVector CSTargetOffset = LocalInComponentToWorld.InverseTransformPosition(InTargetOffset);
208 Вызывает LocalOutTargetTransform.SetLocation(CSTargetOffset)
```

<a id="sym-1366098"></a>

## FBoneSocketTarget::GetTargetTransform

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 255 · function

```
FTransform FBoneSocketTarget::GetTargetTransform(const FTransform & TargetOffset,FCSPose<poseType> & InPose,const FTransform & InComponentToWorld) const
```

AST · строки 255–296

```
257 Объявляет — FTransform OutTargetTransform;
259 Объявляет — auto SetComponentSpaceOffset = [](const FTransform& InTargetOffset, const FTransform& LocalInComponentToWorld, FTransform& LocalOutTargetTransform) { LocalOutTargetTransform = InTargetOffset.GetRelativeTransform(LocalInComponentToWorld); };
264 Если (bUseSocket)
267   Если (SocketReference.IsValidToEvaluate())
269     Записывает в OutTargetTransform значение TargetOffset * SocketReference.GetAnimatedSocketTransform(InPose)
271   Иначе
273     Вызывает SetComponentSpaceOffset(TargetOffset, InComponentToWorld, OutTargetTransform)
277 Иначе
277   Если (BoneReference.HasValidSetup())
279     Если (BoneReference.IsValidToEvaluate() && InPose.GetPose().IsValid() && ensureMsgf(InPose.GetPose().IsValidIndex(BoneReference.CachedCompactPoseIndex), TEXT("Invalid Cached Pose : Name %s(Bone Index (%d), Cached (%d))"), *BoneReference.BoneName.ToString(), BoneReference.BoneIndex, BoneReference.CachedCompactPoseIndex.GetInt()))
283       Записывает в OutTargetTransform значение TargetOffset * InPose.GetComponentSpaceTransform(BoneReference.CachedCompactPoseIndex)
285     Иначе
287       Вызывает SetComponentSpaceOffset(TargetOffset, InComponentToWorld, OutTargetTransform)
290   Иначе
292     Вызывает SetComponentSpaceOffset(TargetOffset, InComponentToWorld, OutTargetTransform)
295 Возвращает OutTargetTransform
```

<a id="sym-1366099"></a>

## FBoneSocketTarget::GetTargetTransform::__anond31c736c0202

Source/Runtime/Engine/Public/Animation/BoneSocketReference.h, строка 260 · function

```
FBoneSocketTarget::GetTargetTransform::__anond31c736c0202(const FTransform& InTargetOffset, const FTransform& LocalInComponentToWorld, FTransform& LocalOutTargetTransform)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — []
261 Записывает в LocalOutTargetTransform значение InTargetOffset.GetRelativeTransform(LocalInComponentToWorld)
```

<a id="sym-1366100"></a>

## FCachedAnimStateData::FCachedAnimStateData

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 20 · function

```
GENERATED_USTRUCT_BODY () FCachedAnimStateData::FCachedAnimStateData()
```

AST · строки 20–24

```
21 Инициализирует — : MachineIndex(INDEX_NONE) , StateIndex(INDEX_NONE) , bInitialized(false)
24 Пустое тело функции.
```

<a id="sym-1366101"></a>

## FCachedAnimStateData::IsValid

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 35 · prototype

```
bool FCachedAnimStateData::IsValid(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316011)

Комментарий исходника

```
Did it find a matching StateMachine and State in the AnimGraph?
```

<a id="sym-1366102"></a>

## FCachedAnimStateData::IsMachineRelevant

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 38 · prototype

```
float FCachedAnimStateData::IsMachineRelevant(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316012)

Комментарий исходника

```
Is the State Machine relevant? (Has any weight)
```

<a id="sym-1366103"></a>

## FCachedAnimStateData::GetGlobalWeight

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 41 · prototype

```
float FCachedAnimStateData::GetGlobalWeight(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316014)

Комментарий исходника

```
Global weight of state in AnimGraph
```

<a id="sym-1366104"></a>

## FCachedAnimStateData::GetWeight

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 44 · prototype

```
float FCachedAnimStateData::GetWeight(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316013)

Комментарий исходника

```
Local weight of state inside of state machine.
```

<a id="sym-1366105"></a>

## FCachedAnimStateData::IsFullWeight

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 47 · prototype

```
bool FCachedAnimStateData::IsFullWeight(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316015)

Комментарий исходника

```
Is State Full Weight?
```

<a id="sym-1366106"></a>

## FCachedAnimStateData::IsRelevant

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 50 · prototype

```
bool FCachedAnimStateData::IsRelevant(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316016)

Комментарий исходника

```
Is State relevant?
```

<a id="sym-1366107"></a>

## FCachedAnimStateData::IsActiveState

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 53 · prototype

```
bool FCachedAnimStateData::IsActiveState(class UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316017)

Комментарий исходника

```
Is State active?
```

<a id="sym-1366108"></a>

## FCachedAnimStateData::WasAnimNotifyStateActive

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 55 · prototype

```
bool FCachedAnimStateData::WasAnimNotifyStateActive(UAnimInstance & InAnimInstance,TSubclassOf<UAnimNotifyState> AnimNotifyStateType) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316018)

<a id="sym-1366109"></a>

## FCachedAnimStateArray::FCachedAnimStateArray

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 68 · function

```
GENERATED_USTRUCT_BODY () FCachedAnimStateArray::FCachedAnimStateArray()
```

AST · строки 68–72

```
69 Инициализирует — : bCheckedValidity(false) , bCachedIsValid(true) , bHasMultipleStateMachineEntries(false)
72 Пустое тело функции.
```

<a id="sym-1366110"></a>

## FCachedAnimStateArray::GetTotalWeight

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 79 · prototype

```
float FCachedAnimStateArray::GetTotalWeight(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316020)

Комментарий исходника

```
Returns the total local weight of all states. If the definition contains more than on state machine, the result can be larger than 1
```

<a id="sym-1366111"></a>

## FCachedAnimStateArray::IsFullWeight

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 80 · prototype

```
bool FCachedAnimStateArray::IsFullWeight(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316021)

<a id="sym-1366112"></a>

## FCachedAnimStateArray::IsRelevant

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 81 · prototype

```
bool FCachedAnimStateArray::IsRelevant(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316022)

<a id="sym-1366113"></a>

## FCachedAnimStateArray::IsValid

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 84 · prototype

```
bool FCachedAnimStateArray::IsValid(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316019)

<a id="sym-1366114"></a>

## FCachedAnimAssetPlayerData::FCachedAnimAssetPlayerData

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 95 · function

```
GENERATED_USTRUCT_BODY () FCachedAnimAssetPlayerData::FCachedAnimAssetPlayerData()
```

AST · строки 95–98

```
96 Инициализирует — : Index(INDEX_NONE) , bInitialized(false)
98 Пустое тело функции.
```

<a id="sym-1366115"></a>

## FCachedAnimAssetPlayerData::GetAssetPlayerTime

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 108 · prototype

```
float FCachedAnimAssetPlayerData::GetAssetPlayerTime(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316024)

<a id="sym-1366116"></a>

## FCachedAnimAssetPlayerData::GetAssetPlayerTimeRatio

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 110 · prototype

```
float FCachedAnimAssetPlayerData::GetAssetPlayerTimeRatio(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316025)

<a id="sym-1366117"></a>

## FCachedAnimAssetPlayerData::CacheIndices

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 113 · prototype

```
void FCachedAnimAssetPlayerData::CacheIndices(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316023)

<a id="sym-1366118"></a>

## FCachedAnimRelevancyData::FCachedAnimRelevancyData

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 124 · function

```
GENERATED_USTRUCT_BODY () FCachedAnimRelevancyData::FCachedAnimRelevancyData()
```

AST · строки 124–128

```
125 Инициализирует — : MachineIndex(INDEX_NONE) , StateIndex(INDEX_NONE) , bInitialized(false)
128 Пустое тело функции.
```

<a id="sym-1366119"></a>

## FCachedAnimRelevancyData::GetRelevantAnimTime

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 138 · prototype

```
float FCachedAnimRelevancyData::GetRelevantAnimTime(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316027)

<a id="sym-1366120"></a>

## FCachedAnimRelevancyData::GetRelevantAnimTimeFraction

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 139 · prototype

```
float FCachedAnimRelevancyData::GetRelevantAnimTimeFraction(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316028)

<a id="sym-1366121"></a>

## FCachedAnimRelevancyData::GetRelevantAnimTimeRemaining

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 140 · prototype

```
float FCachedAnimRelevancyData::GetRelevantAnimTimeRemaining(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316029)

<a id="sym-1366122"></a>

## FCachedAnimRelevancyData::GetRelevantAnimTimeRemainingFraction

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 141 · prototype

```
float FCachedAnimRelevancyData::GetRelevantAnimTimeRemainingFraction(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316030)

<a id="sym-1366123"></a>

## FCachedAnimRelevancyData::CacheIndices

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 144 · prototype

```
void FCachedAnimRelevancyData::CacheIndices(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316026)

<a id="sym-1366124"></a>

## FCachedAnimTransitionData::FCachedAnimTransitionData

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 157 · function

```
GENERATED_USTRUCT_BODY () FCachedAnimTransitionData::FCachedAnimTransitionData()
```

AST · строки 157–161

```
158 Инициализирует — : MachineIndex(INDEX_NONE) , TransitionIndex(INDEX_NONE) , bInitialized(false)
161 Пустое тело функции.
```

<a id="sym-1366125"></a>

## FCachedAnimTransitionData::GetCrossfadeDuration

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 175 · prototype

```
float FCachedAnimTransitionData::GetCrossfadeDuration(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316032)

<a id="sym-1366126"></a>

## FCachedAnimTransitionData::GetTimeElapsed

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 176 · prototype

```
float FCachedAnimTransitionData::GetTimeElapsed(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316033)

<a id="sym-1366127"></a>

## FCachedAnimTransitionData::GetTimeElapsedFraction

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 177 · prototype

```
float FCachedAnimTransitionData::GetTimeElapsedFraction(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316034)

<a id="sym-1366128"></a>

## FCachedAnimTransitionData::CacheIndices

Source/Runtime/Engine/Public/Animation/CachedAnimData.h, строка 180 · prototype

```
void FCachedAnimTransitionData::CacheIndices(UAnimInstance & InAnimInstance) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316031)

<a id="sym-1366129"></a>

## UCachedAnimDataLibrary::StateMachine_IsStateRelevant

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 24 · prototype

```
bool UCachedAnimDataLibrary::StateMachine_IsStateRelevant(UAnimInstance * InAnimInstance,const FCachedAnimStateData & CachedAnimStateData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316036)

Комментарий исходника

```
Returns whether a state is relevant (specified in the provided FCachedAnimStateData)
```

<a id="sym-1366130"></a>

## UCachedAnimDataLibrary::StateMachine_GetLocalWeight

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 28 · prototype

```
float UCachedAnimDataLibrary::StateMachine_GetLocalWeight(UAnimInstance * InAnimInstance,const FCachedAnimStateData & CachedAnimStateData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316037)

Комментарий исходника

```
Returns the weight of a state, relative to its state machine (specified in the provided FCachedAnimStateData)
```

<a id="sym-1366131"></a>

## UCachedAnimDataLibrary::StateMachine_GetGlobalWeight

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 32 · prototype

```
float UCachedAnimDataLibrary::StateMachine_GetGlobalWeight(UAnimInstance * InAnimInstance,const FCachedAnimStateData & CachedAnimStateData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316038)

Комментарий исходника

```
Returns the weight of a state, relative to the graph (specified in the provided FCachedAnimStateData)
```

<a id="sym-1366132"></a>

## UCachedAnimDataLibrary::StateMachine_GetTotalWeight

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 38 · prototype

```
float UCachedAnimDataLibrary::StateMachine_GetTotalWeight(UAnimInstance * InAnimInstance,const FCachedAnimStateArray & CachedAnimStateArray)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316039)

Комментарий исходника

```
Returns the summed weight of a state or states, relative to their state machine (specified in the provided FCachedAnimStateArray)
```

<a id="sym-1366133"></a>

## UCachedAnimDataLibrary::StateMachine_IsFullWeight

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 42 · prototype

```
bool UCachedAnimDataLibrary::StateMachine_IsFullWeight(UAnimInstance * InAnimInstance,const FCachedAnimStateArray & CachedAnimStateArray)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316040)

Комментарий исходника

```
Returns true when the weight of the input state (or summed weight for multiple input states) is 1.0 of greater (specified in the provided FCachedAnimStateArray)
```

<a id="sym-1366134"></a>

## UCachedAnimDataLibrary::StateMachine_IsRelevant

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 46 · prototype

```
bool UCachedAnimDataLibrary::StateMachine_IsRelevant(UAnimInstance * InAnimInstance,const FCachedAnimStateArray & CachedAnimStateArray)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316041)

Комментарий исходника

```
Returns true when the input state, or states, have any weight (specified in the provided FCachedAnimStateArray)
```

<a id="sym-1366135"></a>

## UCachedAnimDataLibrary::StateMachine_GetAssetPlayerTime

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 52 · prototype

```
float UCachedAnimDataLibrary::StateMachine_GetAssetPlayerTime(UAnimInstance * InAnimInstance,const FCachedAnimAssetPlayerData & CachedAnimAssetPlayerData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316042)

Комментарий исходника

```
Gets the accumulated time, in seconds, of the asset player in the specified state. Assumes only one player in the state (specified in the provided FCachedAnimAssetPlayerData)
```

<a id="sym-1366136"></a>

## UCachedAnimDataLibrary::StateMachine_GetAssetPlayerTimeRatio

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 56 · prototype

```
float UCachedAnimDataLibrary::StateMachine_GetAssetPlayerTimeRatio(UAnimInstance * InAnimInstance,const FCachedAnimAssetPlayerData & CachedAnimAssetPlayerData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316043)

Комментарий исходника

```
Gets the accumulated time, as a fraction, of the asset player in the specified state. Assumes only one player in the state (specified in the provided FCachedAnimAssetPlayerData)
```

<a id="sym-1366137"></a>

## UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTime

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 62 · prototype

```
float UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTime(UAnimInstance * InAnimInstance,const FCachedAnimRelevancyData & CachedAnimRelevancyData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316044)

Комментарий исходника

```
Gets the accumulated time, in seconds, of the most relevant asset player in the specified state (specified in the provided FCachedAnimRelevancyData)
```

<a id="sym-1366138"></a>

## UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTimeRemaining

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 66 · prototype

```
float UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTimeRemaining(UAnimInstance * InAnimInstance,const FCachedAnimRelevancyData & CachedAnimRelevancyData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316045)

Комментарий исходника

```
Gets the time to the end of the asset, in seconds, of the most relevant asset player in the specified state (specified in the provided FCachedAnimRelevancyData)
```

<a id="sym-1366139"></a>

## UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTimeRemainingFraction

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 70 · prototype

```
float UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTimeRemainingFraction(UAnimInstance * InAnimInstance,const FCachedAnimRelevancyData & CachedAnimRelevancyData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316046)

Комментарий исходника

```
Gets the time to the end of the asset, as a fraction, of the most relevant asset player in the specified state (specified in the provided FCachedAnimRelevancyData)
```

<a id="sym-1366140"></a>

## UCachedAnimDataLibrary::StateMachine_GetCrossfadeDuration

Source/Runtime/Engine/Public/Animation/CachedAnimDataLibrary.h, строка 76 · prototype

```
float UCachedAnimDataLibrary::StateMachine_GetCrossfadeDuration(UAnimInstance * InAnimInstance,const FCachedAnimTransitionData & CachedAnimTransitionData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316047)

Комментарий исходника

```
Gets the crossfade duration of the transition between the two input states. If multiple transition rules exist, the first will be returned (specified in the provided FCachedAnimTransitionData)
```

<a id="sym-1366141"></a>

## FExposedValueCopyRecord::FExposedValueCopyRecord

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 28 · prototype

```
FExposedValueCopyRecord::FExposedValueCopyRecord()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366142"></a>

## FExposedValueCopyRecord::FExposedValueCopyRecord

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 30 · function

```
FExposedValueCopyRecord::FExposedValueCopyRecord(int32 InCopyIndex,EPostCopyOperation InPostCopyOperation,bool bInOnlyUpdateWhenActive)
```

AST · строки 30–35

```
31 Инициализирует — : CopyIndex(InCopyIndex) , PostCopyOperation(InPostCopyOperation) , bOnlyUpdateWhenActive(bInOnlyUpdateWhenActive)
34 Пустое тело функции.
```

<a id="sym-1366143"></a>

## FExposedValueHandler::FExposedValueHandler

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 55 · prototype

```
FExposedValueHandler::FExposedValueHandler()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366144"></a>

## FExposedValueHandler::ClassInitialization

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 72 · prototype

```
void FExposedValueHandler::ClassInitialization(TArray<FExposedValueHandler> & Handlers,UClass * InClass)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316055)

<a id="sym-1366145"></a>

## FExposedValueHandler::Initialize

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 75 · prototype

```
void FExposedValueHandler::Initialize(UClass * InClass,const FPropertyAccessLibrary & InPropertyAccessLibrary)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316056)

<a id="sym-1366146"></a>

## FExposedValueHandler::Execute

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 78 · prototype

```
void FExposedValueHandler::Execute(const FAnimationBaseContext & Context) const
```

Комментарий исходника

```
Execute the handler
```

<a id="sym-1366147"></a>

## FExposedValueHandler::GetHandlerStruct

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 81 · function

```
const UScriptStruct * FExposedValueHandler::GetHandlerStruct() const
```

AST · строки 81–81

```
81 Возвращает HandlerStruct
```

<a id="sym-1366148"></a>

## FExposedValueHandler::GetHandler

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 84 · function

```
const FAnimNodeExposedValueHandler * FExposedValueHandler::GetHandler() const
```

AST · строки 84–84

```
84 Возвращает Handler
```

<a id="sym-1366149"></a>

## FAnimNodeExposedValueHandler::~FAnimNodeExposedValueHandler

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 101 · prototype

```
FAnimNodeExposedValueHandler::~FAnimNodeExposedValueHandler()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366150"></a>

## FAnimNodeExposedValueHandler::Initialize

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 104 · function

```
void FAnimNodeExposedValueHandler::Initialize(const UClass * InClass)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1366151"></a>

## FAnimNodeExposedValueHandler::Execute

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 107 · function

```
void FAnimNodeExposedValueHandler::Execute(const FAnimationBaseContext & InContext) const
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1366152"></a>

## FAnimNodeExposedValueHandler_Base::Initialize

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 118 · prototype

```
void FAnimNodeExposedValueHandler_Base::Initialize(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316058)

Комментарий исходника

```
FAnimNodeExposedValueHandler interface
```

<a id="sym-1366153"></a>

## FAnimNodeExposedValueHandler_Base::Execute

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 119 · prototype

```
void FAnimNodeExposedValueHandler_Base::Execute(const FAnimationBaseContext & InContext) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316059)

<a id="sym-1366154"></a>

## FAnimNodeExposedValueHandler_PropertyAccess::Initialize

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 138 · prototype

```
void FAnimNodeExposedValueHandler_PropertyAccess::Initialize(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316060)

Комментарий исходника

```
FAnimNodeExposedValueHandler interface
```

<a id="sym-1366155"></a>

## FAnimNodeExposedValueHandler_PropertyAccess::Execute

Source/Runtime/Engine/Public/Animation/ExposedValueHandler.h, строка 139 · prototype

```
void FAnimNodeExposedValueHandler_PropertyAccess::Execute(const FAnimationBaseContext & InContext) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316061)

<a id="sym-1366156"></a>

## UE::Anim::IAnimSequenceCompilingManager::FinishCompilation

Source/Runtime/Engine/Public/Animation/IAnimationSequenceCompiler.h, строка 16 · prototype

```
void UE::Anim::IAnimSequenceCompilingManager::FinishCompilation(TArrayView<UAnimSequence * const> InAnimSequences)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315563)

Комментарий исходника

```
Ensures that, in case of any, compilation tasks for the provided Animation Sequences has been completed
```

<a id="sym-1366157"></a>

## UMeshDeformerCollection::GetMeshDeformers

Source/Runtime/Engine/Public/Animation/MeshDeformerCollection.h, строка 29 · prototype

```
TArray<TSoftObjectPtr<UMeshDeformer>> UMeshDeformerCollection::GetMeshDeformers() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316094)

<a id="sym-1366158"></a>

## UMeshDeformerCollection::GetMeshDeformers_Internal

Source/Runtime/Engine/Public/Animation/MeshDeformerCollection.h, строка 32 · prototype

```
void UMeshDeformerCollection::GetMeshDeformers_Internal(TSet<TObjectPtr<const UMeshDeformerCollection>> & InOutVisitedCollection,TArray<TSoftObjectPtr<UMeshDeformer>> & InOutMeshDeformers) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316095)

<a id="sym-1366159"></a>

## FMeshDeformerGeometryReadbackRequest::~FMeshDeformerGeometryReadbackRequest

Source/Runtime/Engine/Public/Animation/MeshDeformerGeometryReadback.h, строка 22 · prototype

```
UE_API FMeshDeformerGeometryReadbackRequest::~FMeshDeformerGeometryReadbackRequest()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316100)

<a id="sym-1366160"></a>

## UE::Anim::FAnimNotifyMirrorContext::FAnimNotifyMirrorContext

Source/Runtime/Engine/Public/Animation/MirrorSyncScope.h, строка 17 · function

```
UE::Anim::FAnimNotifyMirrorContext::FAnimNotifyMirrorContext()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1366161"></a>

## UE::Anim::FAnimNotifyMirrorContext::FAnimNotifyMirrorContext

Source/Runtime/Engine/Public/Animation/MirrorSyncScope.h, строка 18 · function

```
UE::Anim::FAnimNotifyMirrorContext::FAnimNotifyMirrorContext(const UMirrorDataTable * MirrorDataTable)
```

AST · строки 18–18

```
18 Инициализирует — : MirrorTable(MirrorDataTable)
18 Записывает в bAnimationMirrored значение MirrorDataTable != nullptr
```

<a id="sym-1366162"></a>

## UE::Anim::FMirrorSyncScope::FMirrorSyncScope

Source/Runtime/Engine/Public/Animation/MirrorSyncScope.h, строка 29 · prototype

```
UE::Anim::FMirrorSyncScope::FMirrorSyncScope(const FAnimationBaseContext & InContext,const UMirrorDataTable * InMirrorDataTable)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316136)

<a id="sym-1366163"></a>

## UE::Anim::FMirrorSyncScope::~FMirrorSyncScope

Source/Runtime/Engine/Public/Animation/MirrorSyncScope.h, строка 30 · prototype

```
UE::Anim::FMirrorSyncScope::~FMirrorSyncScope()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316138)

<a id="sym-1366164"></a>

## UE::Anim::FMirrorSyncScope::GetMirrorScopeDepth

Source/Runtime/Engine/Public/Animation/MirrorSyncScope.h, строка 31 · prototype

```
int32 UE::Anim::FMirrorSyncScope::GetMirrorScopeDepth() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316139)

<a id="sym-1366165"></a>

## UE::Anim::FMirrorSyncScope::MakeUniqueEventContextData

Source/Runtime/Engine/Public/Animation/MirrorSyncScope.h, строка 32 · prototype

```
TUniquePtr<const IAnimNotifyEventContextDataInterface> UE::Anim::FMirrorSyncScope::MakeUniqueEventContextData() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316140)

<a id="sym-1366166"></a>

## FTrajectorySample::Lerp

Source/Runtime/Engine/Public/Animation/MotionTrajectoryTypes.h, строка 29 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTrajectorySample FTrajectorySample::Lerp(const FTrajectorySample & Sample,float Alpha) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316143)

Комментарий исходника

```
Linear interpolation of all parameters of two trajectory samples
```

<a id="sym-1366167"></a>

## FTrajectorySample::SmoothInterp

Source/Runtime/Engine/Public/Animation/MotionTrajectoryTypes.h, строка 32 · prototype

```
FTrajectorySample FTrajectorySample::SmoothInterp(const FTrajectorySample & PrevSample,const FTrajectorySample & Sample,const FTrajectorySample & NextSample,float Alpha) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316144)

Комментарий исходника

```
Centripetal Catmull–Rom spline interpolation of all parameters of two trajectory samples
```

<a id="sym-1366168"></a>

## FTrajectorySample::PrependOffset

Source/Runtime/Engine/Public/Animation/MotionTrajectoryTypes.h, строка 40 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FTrajectorySample::PrependOffset(const FTransform DeltaTransform,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316145)

Комментарий исходника

```
Concatenates DeltaTransform before the current transform is applied and shifts the accumulated time by
DeltaSeconds
```

<a id="sym-1366169"></a>

## FTrajectorySample::TransformReferenceFrame

Source/Runtime/Engine/Public/Animation/MotionTrajectoryTypes.h, строка 42 · prototype

```
void FTrajectorySample::TransformReferenceFrame(const FTransform DeltaTransform)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316146)

<a id="sym-1366170"></a>

## FTrajectorySample::IsZeroSample

Source/Runtime/Engine/Public/Animation/MotionTrajectoryTypes.h, строка 45 · prototype

```
bool FTrajectorySample::IsZeroSample() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316142)

Комментарий исходника

```
Determines if all sample properties are zeroed
```

<a id="sym-1366171"></a>

## UE::Anim::TNamedValueArray::Add

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 48 · function

```
void UE::Anim::TNamedValueArray::Add(ArgTypes &&...Args)
```

AST · строки 48–54

```
50 Вызывает Elements.Emplace(Forward<ArgTypes>(Args)...)
51 Записывает в bSorted значение false
53 Вызывает CheckDuplicates()
```

<a id="sym-1366172"></a>

## UE::Anim::TNamedValueArray::AppendNames

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 62 · function

```
void UE::Anim::TNamedValueArray::AppendNames(TConstArrayView<FName> InNameArray)
```

AST · строки 62–72

```
64 Вызывает Elements.Reserve(Elements.Num() + InNameArray.Num())
65 Перебор — for(const FName& Name : InNameArray)
67   Вызывает Elements.Emplace(Name)
69 Записывает в bSorted значение false
71 Вызывает CheckDuplicates()
```

<a id="sym-1366173"></a>

## UE::Anim::TNamedValueArray::AppendNames

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 80 · function

```
void UE::Anim::TNamedValueArray::AppendNames(std::initializer_list<const FName> InInputArgs)
```

AST · строки 80–90

```
82 Вызывает Elements.Reserve(Elements.Num() + InInputArgs.size())
83 Перебор — for(const FName& Name : InInputArgs)
85   Вызывает Elements.Emplace(Name)
87 Записывает в bSorted значение false
89 Вызывает CheckDuplicates()
```

<a id="sym-1366174"></a>

## UE::Anim::TNamedValueArray::Empty

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 93 · function

```
void UE::Anim::TNamedValueArray::Empty()
```

AST · строки 93–97

```
95 Вызывает Elements.Reset()
96 Записывает в bSorted значение false
```

<a id="sym-1366175"></a>

## UE::Anim::TNamedValueArray::Reserve

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 100 · function

```
void UE::Anim::TNamedValueArray::Reserve(int32 InNumElements)
```

Передаёт управление Elements.Reserve с аргументами InNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Elements.Reserve(InNumElements)
```

<a id="sym-1366176"></a>

## UE::Anim::TNamedValueArray::HasElement

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 111 · function

```
bool UE::Anim::TNamedValueArray::HasElement(FName InName) const
```

AST · строки 111–114

```
113 Возвращает Find(InName) != nullptr
```

<a id="sym-1366177"></a>

## UE::Anim::TNamedValueArray::ForEachElement

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 121 · function

```
void UE::Anim::TNamedValueArray::ForEachElement(PredicateType InPredicate) const
```

AST · строки 121–127

```
123 Перебор — for(const ElementType& Element : Elements)
125   Вызывает InPredicate(Element)
```

<a id="sym-1366178"></a>

## UE::Anim::TNamedValueArray::Num

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 130 · function

```
int32 UE::Anim::TNamedValueArray::Num() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает Elements.Num()
```

<a id="sym-1366179"></a>

## UE::Anim::TNamedValueArray::Max

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 136 · function

```
int32 UE::Anim::TNamedValueArray::Max() const
```

Возвращает результат Elements.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает Elements.Max()
```

<a id="sym-1366180"></a>

## UE::Anim::TNamedValueArray::Shrink

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 142 · function

```
void UE::Anim::TNamedValueArray::Shrink()
```

Возвращает результат Elements.Shrink без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Elements.Shrink()
```

<a id="sym-1366181"></a>

## UE::Anim::TNamedValueArray::FElementSortPredicate::operator ()

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 151 · function

```
bool UE::Anim::TNamedValueArray::FElementSortPredicate::operator ()(const ElementType & InElement0,const ElementType & InElement1) const
```

Возвращает результат InElement0.Name.FastLess с аргументами InElement1.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает InElement0.Name.FastLess(InElement1.Name)
```

<a id="sym-1366182"></a>

## UE::Anim::TNamedValueArray::SortElementsIfRequired

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 158 · function

```
void UE::Anim::TNamedValueArray::SortElementsIfRequired() const
```

AST · строки 158–167

```
160 Если (!bSorted)
162   Вызывает CURVE_PROFILE_CYCLE_COUNTER(SortElementsIfRequired)
164   Вызывает Algo::Sort(Elements, FElementSortPredicate())
165   Записывает в bSorted значение true
```

<a id="sym-1366183"></a>

## UE::Anim::TNamedValueArray::CheckSorted

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 170 · function

```
void UE::Anim::TNamedValueArray::CheckSorted() const
```

AST · строки 170–178

```
172 Ветка препроцессора — #if DO_ANIM_NAMED_VALUE_SORTING_CHECKS
173   Если (bSorted)
175     Вызывает check(Algo::IsSorted(Elements, FElementSortPredicate()))
```

<a id="sym-1366184"></a>

## UE::Anim::TNamedValueArray::CheckDuplicates

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 181 · function

```
void UE::Anim::TNamedValueArray::CheckDuplicates() const
```

AST · строки 181–195

```
183 Ветка препроцессора — #if DO_ANIM_NAMED_VALUE_DUPLICATE_CHECKS
184   Цикл — for(int32 Index0 = 0; Index0 < Elements.Num(); ++Index0)
186     Цикл — for(int32 Index1 = 0; Index1 < Elements.Num(); ++Index1)
188       Если (Index0 != Index1 && Elements[Index0].Name == Elements[Index1].Name)
190         Вызывает checkf(false, TEXT("Duplicate curve entry found: %s"), *Elements[Index0].Name.ToString())
```

<a id="sym-1366185"></a>

## UE::Anim::TNamedValueArray::IndexOf

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 198 · function

```
int32 UE::Anim::TNamedValueArray::IndexOf(FName InName) const
```

AST · строки 198–203

```
200 Вызывает SortElementsIfRequired()
202 Возвращает Algo::BinarySearchBy(Elements, ElementType(InName), &ElementType::Name, FElementSortPredicate())
```

<a id="sym-1366186"></a>

## UE::Anim::TNamedValueArray::Find

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 206 · function

```
const ElementType * UE::Anim::TNamedValueArray::Find(FName InName) const
```

AST · строки 206–214

```
208 Объявляет — const int32 ElementIndex = IndexOf(InName);
209 Если (ElementIndex != INDEX_NONE)
211   Возвращает &Elements[ElementIndex]
213 Возвращает nullptr
```

<a id="sym-1366187"></a>

## UE::Anim::TNamedValueArray::Find

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 217 · function

```
ElementType * UE::Anim::TNamedValueArray::Find(FName InName)
```

AST · строки 217–225

```
219 Объявляет — const int32 ElementIndex = IndexOf(InName);
220 Если (ElementIndex != INDEX_NONE)
222   Возвращает &Elements[ElementIndex]
224 Возвращает nullptr
```

<a id="sym-1366188"></a>

## UE::Anim::FNamedValueArrayUtils::Union

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 261 · function

```
void UE::Anim::FNamedValueArrayUtils::Union(TNamedValueArray<AllocatorTypeResult,ElementTypeResult> & InOutValueArray0,const TNamedValueArray<AllocatorTypeParam,ElementTypeParam> & InValueArray1,PredicateType InPredicate)
```

AST с фрагментами · строки 261–390

```
263 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FNamedValueArrayUtils_Union2Params)
266 Вызывает check((void*)&InOutValueArray0 != (void*)&InValueArray1)
268 Объявляет — const int32 NumElements0 = InOutValueArray0.Num();
269 Объявляет — const int32 NumElements1 = InValueArray1.Num();
272 Если (NumElements1 == 0)
274   Вызывает InOutValueArray0.SortElementsIfRequired()
275   Объявляет — ElementTypeParam DefaultElement;
276   Перебор — for (auto& Element : InOutValueArray0.Elements)
278     Записывает в DefaultElement.Name значение Element.Name
279     Вызывает InPredicate(Element, DefaultElement, UE::Anim::ENamedValueUnionFlags::ValidArg0)
281   Завершает вызов без значения
285 Вызывает InOutValueArray0.SortElementsIfRequired()
286 Вызывает InValueArray1.SortElementsIfRequired()
292 Объявляет — int32 ReserveSize = FMath::Max(NumElements0, NumElements1);
293 Обновляет ReserveSize операцией += с ReserveSize / 2
294 Вызывает InOutValueArray0.Reserve(ReserveSize)
297 Операция — ElementTypeResult* RESTRICT ElementPtr0 = InOutValueArray0.Elements.GetData()
298 Объявляет — const ElementTypeParam* RESTRICT ElementPtr1 = InValueArray1.Elements.GetData();
300 Объявляет — const ElementTypeResult* RESTRICT ElementEndPtr0 = ElementPtr0 + NumElements0;
301 Объявляет — const ElementTypeParam* RESTRICT ElementEndPtr1 = ElementPtr1 + NumElements1;
304 Объявляет — ElementTypeParam DefaultElement;
307 Объявляет — bool bIsDone = ElementPtr0 == ElementEndPtr0 || ElementPtr1 == ElementEndPtr1;
310 Цикл с условием — while (!bIsDone)
312   Если (ElementPtr0->Name == ElementPtr1->Name)
315     Вызывает InPredicate(*ElementPtr0, *ElementPtr1, UE::Anim::ENamedValueUnionFlags::BothArgsValid)
317     Операция — ++ElementPtr0
318     Операция — ++ElementPtr1
320     Записывает в bIsDone значение ElementPtr0 == ElementEndPtr0 || ElementPtr1 == ElementEndPtr1
322   Иначе
322     Если (ElementPtr0->Name.FastLess(ElementPtr1->Name))
325       Записывает в DefaultElement.Name значение ElementPtr0->Name
327       Вызывает InPredicate(*ElementPtr0, DefaultElement, UE::Anim::ENamedValueUnionFlags::ValidArg0)
329       Операция — ++ElementPtr0
331       Записывает в bIsDone значение ElementPtr0 == ElementEndPtr0
333     Иначе
336       Объявляет — const int32 ElementIndex0 = UE_PTRDIFF_TO_INT32(ElementPtr0 - InOutValueArray0.Elements.GetData());
337       Вызывает InOutValueArray0.Elements.InsertUninitialized(ElementIndex0)
340       Записывает в ElementPtr0 значение InOutValueArray0.Elements.GetData() + ElementIndex0
341       Записывает в ElementEndPtr0 значение InOutValueArray0.Elements.GetData() + InOutValueArray0.Elements.Num()
344       Операция — new(ElementPtr0) ElementTypeResult()
345       Записывает в ElementPtr0->Name значение ElementPtr1->Name
347       Вызывает InPredicate(*ElementPtr0, *ElementPtr1, UE::Anim::ENamedValueUnionFlags::ValidArg1)
349       Операция — ++ElementPtr0
350       Операция — ++ElementPtr1
352       Записывает в bIsDone значение ElementPtr1 == ElementEndPtr1
357 Если (ElementPtr0 < ElementEndPtr0)
360   Цикл — for (; ElementPtr0 < ElementEndPtr0; ++ElementPtr0)
362     Записывает в DefaultElement.Name значение ElementPtr0->Name
364     Вызывает InPredicate(*ElementPtr0, DefaultElement, UE::Anim::ENamedValueUnionFlags::ValidArg0)
367 Иначе
367   Если (ElementPtr1 < ElementEndPtr1)
370     Объявляет — const int32 NumResults = InOutValueArray0.Elements.Num();
371     Объявляет — const int32 NumNewElements = static_cast<int32>(ElementEndPtr1 - ElementPtr1);
372     Вызывает InOutValueArray0.Elements.Reserve(NumResults + NumNewElements)
373     Вызывает InOutValueArray0.Elements.AddUninitialized(NumNewElements)
376     Записывает в ElementPtr0 значение InOutValueArray0.Elements.GetData() + NumResults
377     Записывает в ElementEndPtr0 значение ElementPtr0 + NumNewElements
379     Цикл — for (; ElementPtr1 < ElementEndPtr1; ++ElementPtr0, ++ElementPtr1)
382       Операция — new(ElementPtr0) ElementTypeResult()
383       Записывает в ElementPtr0->Name значение ElementPtr1->Name
385       Вызывает InPredicate(*ElementPtr0, *ElementPtr1, UE::Anim::ENamedValueUnionFlags::ValidArg1)
389 Вызывает InOutValueArray0.CheckSorted()
```

<a id="sym-1366189"></a>

## UE::Anim::FNamedValueArrayUtils::Union

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 399 · function

```
void UE::Anim::FNamedValueArrayUtils::Union(TNamedValueArray<AllocatorTypeResult,ElementType> & InOutValueArray0,const TNamedValueArray<AllocatorTypeParam,ElementType> & InValueArray1)
```

AST · строки 399–416

```
402 Если (InOutValueArray0.Num() == 0 && InValueArray1.Num() > 0)
404   Записывает в InOutValueArray0.Elements значение InValueArray1.Elements
405   Записывает в InOutValueArray0.bSorted значение InValueArray1.bSorted
406   Завершает вызов без значения
409 Вызывает Union(InOutValueArray0, InValueArray1, [](ElementType& Element0, const ElementType& Element1, UE::Anim::ENamedValueUnionFlags InFlags) { if(EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { Element0 = Element1; } })
```

<a id="sym-1366190"></a>

## UE::Anim::FNamedValueArrayUtils::Union::__anoncdc61a110102

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 410 · function

```
UE::Anim::FNamedValueArrayUtils::Union::__anoncdc61a110102(ElementType& Element0, const ElementType& Element1, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 410–415

```
409 Захват лямбды — []
411 Если (EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
413   Записывает в Element0 значение Element1
```

<a id="sym-1366191"></a>

## UE::Anim::FNamedValueArrayUtils::Union

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 424 · function

```
void UE::Anim::FNamedValueArrayUtils::Union(TNamedValueArray<AllocatorTypeResult,ElementTypeResult> & OutResultValueArray,const TNamedValueArray<AllocatorType0,ElementType0> & InValueArray0,const TNamedValueArray<AllocatorType1,ElementType1> & InValueArray1,PredicateType InPredicate)
```

AST с фрагментами · строки 424–568

```
430 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FNamedValueArrayUtils_Union3Params)
433 Вызывает check((void*)&OutResultValueArray != (void*)&InValueArray0)
434 Вызывает check((void*)&OutResultValueArray != (void*)&InValueArray1)
435 Вызывает check((void*)&InValueArray0 != (void*)&InValueArray1)
438 Вызывает OutResultValueArray.Elements.Reset()
440 Объявляет — const int32 NumElements0 = InValueArray0.Num();
441 Объявляет — const int32 NumElements1 = InValueArray1.Num();
444 Вызывает InValueArray0.SortElementsIfRequired()
445 Вызывает InValueArray1.SortElementsIfRequired()
451 Объявляет — int32 ReserveSize = FMath::Max(NumElements0, NumElements1);
452 Обновляет ReserveSize операцией += с ReserveSize / 2
453 Вызывает OutResultValueArray.Reserve(ReserveSize)
456 Объявляет — const ElementType0* RESTRICT ElementPtr0 = InValueArray0.Elements.GetData();
457 Объявляет — const ElementType1* RESTRICT ElementPtr1 = InValueArray1.Elements.GetData();
459 Объявляет — const ElementType0* RESTRICT ElementEndPtr0 = ElementPtr0 + NumElements0;
460 Объявляет — const ElementType1* RESTRICT ElementEndPtr1 = ElementPtr1 + NumElements1;
463 Объявляет — ElementType0 DefaultElement0;
464 Объявляет — ElementType1 DefaultElement1;
467 Объявляет — bool bIsDone = ElementPtr0 == ElementEndPtr0 || ElementPtr1 == ElementEndPtr1;
470 Цикл с условием — while (!bIsDone)
472   Объявляет — ElementTypeResult NewResultElement;
474   Если (ElementPtr0->Name == ElementPtr1->Name)
477     Записывает в NewResultElement.Name значение ElementPtr0->Name
479     Вызывает InPredicate(NewResultElement, *ElementPtr0, *ElementPtr1, UE::Anim::ENamedValueUnionFlags::BothArgsValid)
481     Операция — ++ElementPtr0
482     Операция — ++ElementPtr1
484     Записывает в bIsDone значение ElementPtr0 == ElementEndPtr0 || ElementPtr1 == ElementEndPtr1
486   Иначе
486     Если (ElementPtr0->Name.FastLess(ElementPtr1->Name))
489       Записывает в NewResultElement.Name значение ElementPtr0->Name
492       Записывает в DefaultElement1.Name значение ElementPtr0->Name
494       Вызывает InPredicate(NewResultElement, *ElementPtr0, DefaultElement1, UE::Anim::ENamedValueUnionFlags::ValidArg0)
496       Операция — ++ElementPtr0
498       Записывает в bIsDone значение ElementPtr0 == ElementEndPtr0
500     Иначе
503       Записывает в NewResultElement.Name значение ElementPtr1->Name
506       Записывает в DefaultElement0.Name значение ElementPtr1->Name
508       Вызывает InPredicate(NewResultElement, DefaultElement0, *ElementPtr1, UE::Anim::ENamedValueUnionFlags::ValidArg1)
510       Операция — ++ElementPtr1
512       Записывает в bIsDone значение ElementPtr1 == ElementEndPtr1
515   Вызывает OutResultValueArray.Elements.Add(MoveTemp(NewResultElement))
519 Если (ElementPtr0 < ElementEndPtr0)
522   Объявляет — const int32 NumResults = OutResultValueArray.Elements.Num();
523   Объявляет — const int32 NumNewElements = (ElementEndPtr0 - ElementPtr0);
524   Вызывает OutResultValueArray.Elements.Reserve(NumResults + NumNewElements)
525   Вызывает OutResultValueArray.Elements.AddUninitialized(NumNewElements)
527   Операция — ElementTypeResult* RESTRICT ResultElementPtr = OutResultValueArray.Elements.GetData() + NumResults
529   Цикл — for (; ElementPtr0 < ElementEndPtr0; ++ResultElementPtr, ++ElementPtr0)
532     Записывает в DefaultElement1.Name значение ElementPtr0->Name
535     Операция — new(ResultElementPtr) ElementTypeResult()
536     Записывает в ResultElementPtr->Name значение ElementPtr0->Name
538     Вызывает InPredicate(*ResultElementPtr, *ElementPtr0, DefaultElement1, UE::Anim::ENamedValueUnionFlags::ValidArg0)
541 Иначе
541   Если (ElementPtr1 < ElementEndPtr1)
544     Объявляет — const int32 NumResults = OutResultValueArray.Elements.Num();
545     Объявляет — const int32 NumNewElements = (ElementEndPtr1 - ElementPtr1);
546     Вызывает OutResultValueArray.Elements.Reserve(NumResults + NumNewElements)
547     Вызывает OutResultValueArray.Elements.AddUninitialized(NumNewElements)
549     Операция — ElementTypeResult* RESTRICT ResultElementPtr = OutResultValueArray.Elements.GetData() + NumResults
551     Цикл — for (; ElementPtr1 < ElementEndPtr1; ++ResultElementPtr, ++ElementPtr1)
554       Записывает в DefaultElement0.Name значение ElementPtr1->Name
557       Операция — new(ResultElementPtr) ElementTypeResult()
558       Записывает в ResultElementPtr->Name значение ElementPtr1->Name
560       Вызывает InPredicate(*ResultElementPtr, DefaultElement0, *ElementPtr1, UE::Anim::ENamedValueUnionFlags::ValidArg1)
565 Записывает в OutResultValueArray.bSorted значение true
567 Вызывает OutResultValueArray.CheckSorted()
```

<a id="sym-1366192"></a>

## UE::Anim::FNamedValueArrayUtils::Union

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 573 · function

```
void UE::Anim::FNamedValueArrayUtils::Union(const TNamedValueArray<AllocatorType0,ElementType0> & InValueArray0,const TNamedValueArray<AllocatorType1,ElementType1> & InValueArray1,PredicateType InPredicate)
```

AST с фрагментами · строки 573–652

```
575 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FNamedValueArrayUtils_UnionPredicate)
578 Вызывает checkSlow((void*)&InValueArray0 != (void*)&InValueArray1)
581 Вызывает InValueArray0.SortElementsIfRequired()
582 Вызывает InValueArray1.SortElementsIfRequired()
584 Объявляет — const int32 NumElements0 = InValueArray0.Num();
585 Объявляет — const int32 NumElements1 = InValueArray1.Num();
587 Объявляет — int32 ElementIndex0 = 0;
588 Объявляет — int32 ElementIndex1 = 0;
591 Цикл с условием — while(true)
593   Если (ElementIndex0 == NumElements0 && ElementIndex1 < NumElements1)
596     Цикл — for( ; ElementIndex1 < NumElements1; ++ElementIndex1)
598       Объявляет — const ElementType1* RESTRICT Element1 = &InValueArray1.Elements[ElementIndex1];
599       Объявляет — ElementType0 DefaultElement0;
600       Записывает в DefaultElement0.Name значение Element1->Name
602       Вызывает InPredicate(DefaultElement0, *Element1, UE::Anim::ENamedValueUnionFlags::ValidArg1)
604     Выходит из ближайшего цикла или switch — break;
606   Иначе
606     Если (ElementIndex1 == NumElements1 && ElementIndex0 < NumElements0)
609       Цикл — for( ; ElementIndex0 < NumElements0; ++ElementIndex0)
611         Объявляет — const ElementType0* RESTRICT Element0 = &InValueArray0.Elements[ElementIndex0];
612         Объявляет — ElementType1 DefaultElement1;
613         Записывает в DefaultElement1.Name значение Element0->Name
615         Вызывает InPredicate(*Element0, DefaultElement1, UE::Anim::ENamedValueUnionFlags::ValidArg0)
617       Выходит из ближайшего цикла или switch — break;
619     Иначе
619       Если (ElementIndex0 == NumElements0 && ElementIndex1 == NumElements1)
622         Выходит из ближайшего цикла или switch — break;
625   Объявляет — const ElementType0* RESTRICT Element0 = &InValueArray0.Elements[ElementIndex0];
626   Объявляет — const ElementType1* RESTRICT Element1 = &InValueArray1.Elements[ElementIndex1];
628   Если (Element0->Name == Element1->Name)
631     Вызывает InPredicate(*Element0, *Element1, UE::Anim::ENamedValueUnionFlags::BothArgsValid)
632     Операция — ++ElementIndex0
633     Операция — ++ElementIndex1
635   Иначе
635     Если (Element0->Name.FastLess(Element1->Name))
638       Объявляет — ElementType1 DefaultElement1;
639       Записывает в DefaultElement1.Name значение Element0->Name
640       Вызывает InPredicate(*Element0, DefaultElement1, UE::Anim::ENamedValueUnionFlags::ValidArg0)
641       Операция — ++ElementIndex0
643     Иначе
646       Объявляет — ElementType0 DefaultElement0;
647       Записывает в DefaultElement0.Name значение Element1->Name
648       Вызывает InPredicate(DefaultElement0, *Element1, UE::Anim::ENamedValueUnionFlags::ValidArg1)
649       Операция — ++ElementIndex1
```

<a id="sym-1366193"></a>

## UE::Anim::FNamedValueArrayUtils::Intersection

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 659 · function

```
void UE::Anim::FNamedValueArrayUtils::Intersection(const TNamedValueArray<AllocatorType0,ElementType0> & InNamedValues0,const TNamedValueArray<AllocatorType1,ElementType1> & InNamedValues1,ValuePredicateType InValuePredicate)
```

AST с фрагментами · строки 659–716

```
661 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FNamedValueArrayUtils_Intersection)
664 Вызывает checkSlow((void*)&InNamedValues0 != (void*)&InNamedValues1)
667 Вызывает InNamedValues0.SortElementsIfRequired()
668 Вызывает InNamedValues1.SortElementsIfRequired()
670 Объявляет — const int32 NumElements0 = InNamedValues0.Num();
671 Объявляет — const int32 NumElements1 = InNamedValues1.Num();
674 Объявляет — int32 ElementIndex0 = 0;
675 Объявляет — int32 ElementIndex1 = 0;
677 Цикл с условием — while(true)
679   Если (ElementIndex0 == NumElements0 && ElementIndex1 < NumElements1)
682     Выходит из ближайшего цикла или switch — break;
684   Иначе
684     Если (ElementIndex1 == NumElements1 && ElementIndex0 < NumElements0)
687       Выходит из ближайшего цикла или switch — break;
689     Иначе
689       Если (ElementIndex0 == NumElements0 && ElementIndex1 == NumElements1)
692         Выходит из ближайшего цикла или switch — break;
695   Объявляет — const ElementType0* RESTRICT Element0 = &InNamedValues0.Elements[ElementIndex0];
696   Объявляет — const ElementType1* RESTRICT Element1 = &InNamedValues1.Elements[ElementIndex1];
698   Если (Element0->Name == Element1->Name)
701     Вызывает InValuePredicate(*Element0, *Element1)
702     Операция — ++ElementIndex0
703     Операция — ++ElementIndex1
705   Иначе
705     Если (Element0->Name.FastLess(Element1->Name))
708       Операция — ++ElementIndex0
710     Иначе
713       Операция — ++ElementIndex1
```

<a id="sym-1366194"></a>

## UE::Anim::FNamedValueArrayUtils::Subtraction

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 723 · function

```
void UE::Anim::FNamedValueArrayUtils::Subtraction(const TNamedValueArray<AllocatorType0,ElementType0> & InNamedValues0,const TNamedValueArray<AllocatorType1,ElementType1> & InNamedValues1,ValuePredicateType InValuePredicate)
```

AST с фрагментами · строки 723–787

```
725 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FNamedValueArrayUtils_Subtraction)
728 Вызывает checkSlow((void*)&InNamedValues0 != (void*)&InNamedValues1)
731 Вызывает InNamedValues0.SortElementsIfRequired()
732 Вызывает InNamedValues1.SortElementsIfRequired()
734 Объявляет — const int32 NumElements0 = InNamedValues0.Num();
735 Объявляет — const int32 NumElements1 = InNamedValues1.Num();
738 Объявляет — int32 ElementIndex0 = 0;
739 Объявляет — int32 ElementIndex1 = 0;
741 Цикл с условием — while (true)
743   Если (ElementIndex0 == NumElements0 && ElementIndex1 < NumElements1)
746     Выходит из ближайшего цикла или switch — break;
748   Иначе
748     Если (ElementIndex1 == NumElements1 && ElementIndex0 < NumElements0)
751       Выходит из ближайшего цикла или switch — break;
753     Иначе
753       Если (ElementIndex0 == NumElements0 && ElementIndex1 == NumElements1)
756         Выходит из ближайшего цикла или switch — break;
759   Объявляет — const ElementType0* RESTRICT Element0 = &InNamedValues0.Elements[ElementIndex0];
760   Объявляет — const ElementType1* RESTRICT Element1 = &InNamedValues1.Elements[ElementIndex1];
762   Если (Element0->Name == Element1->Name)
765     Операция — ++ElementIndex0
766     Операция — ++ElementIndex1
768   Иначе
768     Если (Element0->Name.FastLess(Element1->Name))
771       Вызывает InValuePredicate(*Element0)
772       Операция — ++ElementIndex0
774     Иначе
777       Операция — ++ElementIndex1
782 Цикл с условием — while (ElementIndex0 < NumElements0)
784   Вызывает InValuePredicate(InNamedValues0.Elements[ElementIndex0])
785   Операция — ++ElementIndex0
```

<a id="sym-1366195"></a>

## UE::Anim::FNamedValueArrayUtils::RemoveByPredicate

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 793 · function

```
void UE::Anim::FNamedValueArrayUtils::RemoveByPredicate(TNamedValueArray<AllocatorType0,ElementType0> & InOutValueArray0,const TNamedValueArray<AllocatorType1,ElementType1> & InValueArray1,PredicateType InPredicate)
```

AST с фрагментами · строки 793–837

```
795 Вызывает CURVE_PROFILE_CYCLE_COUNTER(FNamedValueArrayUtils_RemoveByPredicate)
797 Вызывает checkSlow((void*)&InOutValueArray0 != (void*)&InValueArray1)
800 Вызывает InOutValueArray0.SortElementsIfRequired()
801 Вызывает InValueArray1.SortElementsIfRequired()
804 Объявляет — int32 ElementIndex0 = 0;
805 Объявляет — int32 ElementIndex1 = 0;
807 Цикл с условием — while(ElementIndex0 < InOutValueArray0.Num() && ElementIndex1 < InValueArray1.Num())
809   Объявляет — const ElementType0* RESTRICT Element0 = &InOutValueArray0.Elements[ElementIndex0];
810   Объявляет — const ElementType1* RESTRICT Element1 = &InValueArray1.Elements[ElementIndex1];
812   Если (Element0->Name == Element1->Name)
815     Если (InPredicate(*Element0, *Element1))
817       Вызывает InOutValueArray0.Elements.RemoveAt(ElementIndex0, EAllowShrinking::No)
818       Операция — ++ElementIndex1
820     Иначе
822       Операция — ++ElementIndex0
823       Операция — ++ElementIndex1
826   Иначе
826     Если (Element0->Name.FastLess(Element1->Name))
828       Операция — ++ElementIndex0
830     Иначе
832       Операция — ++ElementIndex1
836 Вызывает InOutValueArray0.CheckSorted()
```

<a id="sym-1366196"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Animation/NamedValueArray.h, строка 842 · prototype

```
ENUM_CLASS_FLAGS(UE::Anim::ENamedValueUnionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1366197"></a>

## UNodeMappingContainer::GetSourceAssetSoftObjectPtr

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 43 · function

```
const TSoftObjectPtr<UObject> & UNodeMappingContainer::GetSourceAssetSoftObjectPtr() const
```

Границы Ctags · строки 43–43

```
43 Возвращает SourceAsset
```

<a id="sym-1366198"></a>

## UNodeMappingContainer::GetTargetAssetSoftObjectPtr

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 44 · function

```
const TSoftObjectPtr<UObject> & UNodeMappingContainer::GetTargetAssetSoftObjectPtr() const
```

Границы Ctags · строки 44–44

```
44 Возвращает TargetAsset
```

<a id="sym-1366199"></a>

## UNodeMappingContainer::GetDisplayName

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 47 · prototype

```
FString UNodeMappingContainer::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316152)

<a id="sym-1366200"></a>

## UNodeMappingContainer::GetSourceItems

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 50 · function

```
const TMap<FName,FNodeItem> & UNodeMappingContainer::GetSourceItems() const
```

Границы Ctags · строки 50–50

```
50 Возвращает SourceItems
```

<a id="sym-1366201"></a>

## UNodeMappingContainer::GetTargetItems

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 51 · function

```
const TMap<FName,FNodeItem> & UNodeMappingContainer::GetTargetItems() const
```

Границы Ctags · строки 51–51

```
51 Возвращает TargetItems
```

<a id="sym-1366202"></a>

## UNodeMappingContainer::RefreshDataFromAssets

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 54 · prototype

```
void UNodeMappingContainer::RefreshDataFromAssets()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316154)

Комментарий исходника

```
update data from assets
```

<a id="sym-1366203"></a>

## UNodeMappingContainer::SetSourceAsset

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 57 · prototype

```
void UNodeMappingContainer::SetSourceAsset(UObject * InSourceAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316155)

Комментарий исходника

```
Asset setters
```

<a id="sym-1366204"></a>

## UNodeMappingContainer::SetTargetAsset

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 58 · prototype

```
void UNodeMappingContainer::SetTargetAsset(UObject * InTargetAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316156)

<a id="sym-1366205"></a>

## UNodeMappingContainer::GetSourceAsset

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 61 · prototype

```
UObject * UNodeMappingContainer::GetSourceAsset()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316150)

Комментарий исходника

```
Asset getters
```

<a id="sym-1366206"></a>

## UNodeMappingContainer::GetTargetAsset

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 62 · prototype

```
UObject * UNodeMappingContainer::GetTargetAsset()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316151)

<a id="sym-1366207"></a>

## UNodeMappingContainer::AddMapping

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 65 · prototype

```
void UNodeMappingContainer::AddMapping(const FName & InSourceNode,const FName & InTargetNode)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316148)

Комментарий исходника

```
Add/delete mapping
```

<a id="sym-1366208"></a>

## UNodeMappingContainer::DeleteMapping

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 66 · prototype

```
void UNodeMappingContainer::DeleteMapping(const FName & InSourceNode)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316149)

<a id="sym-1366209"></a>

## UNodeMappingContainer::GetNodeMappingTable

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 69 · function

```
const TMap<FName,FName> & UNodeMappingContainer::GetNodeMappingTable() const
```

Границы Ctags · строки 69–69

```
69 Возвращает SourceToTarget
```

<a id="sym-1366210"></a>

## UNodeMappingContainer::AddDefaultMapping

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 73 · prototype

```
void UNodeMappingContainer::AddDefaultMapping()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316158)

Комментарий исходника

```
this just maps between source to target by name if same
note this will override source setting if exists before
```

<a id="sym-1366211"></a>

## UNodeMappingContainer::GetTargetToSourceMappingTable

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 78 · prototype

```
void UNodeMappingContainer::GetTargetToSourceMappingTable(TMap<FName,FName> & OutMappingTable) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316159)

Комментарий исходника

```
get reverse node mapping table { target, source }
```

<a id="sym-1366212"></a>

## UNodeMappingContainer::DoesContainMapping

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 81 · function

```
bool UNodeMappingContainer::DoesContainMapping(const FName & SourceNode) const
```

Возвращает результат SourceToTarget.Contains с аргументами SourceNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает SourceToTarget.Contains(SourceNode)
```

<a id="sym-1366213"></a>

## UNodeMappingContainer::GetSourceToTargetTransform

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 87 · function

```
FTransform UNodeMappingContainer::GetSourceToTargetTransform(const FName & SourceNode) const
```

AST · строки 87–103

```
89 Объявляет — const FName* TargetNode = SourceToTarget.Find(SourceNode);
90 Если (TargetNode)
92   Объявляет — const FNodeItem* Target = TargetItems.Find(*TargetNode);
93   Объявляет — const FNodeItem* Source = SourceItems.Find(SourceNode);
94   Если (Target && Source)
96     Объявляет — FTransform Result = Target->Transform.GetRelativeTransform(Source->Transform);
97     Вызывает Result.NormalizeRotation()
98     Возвращает Result
102 Возвращает FTransform::Identity
```

<a id="sym-1366214"></a>

## UNodeMappingContainer::SetAsset

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 108 · prototype

```
void UNodeMappingContainer::SetAsset(UObject * InAsset,TMap<FName,FNodeItem> & OutItems)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316153)

Комментарий исходника

```
internal utility function set OutItems by InAsset
```

<a id="sym-1366215"></a>

## UNodeMappingContainer::ValidateMapping

Source/Runtime/Engine/Public/Animation/NodeMappingContainer.h, строка 110 · prototype

```
void UNodeMappingContainer::ValidateMapping()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316157)

Комментарий исходника

```
Validate SourceToTarget mapping is still valid with SourceItems and TargetItems
```

<a id="sym-1366216"></a>

## FNodeItem::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/NodeMappingProviderInterface.h, строка 15 · prototype

```
FNodeItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1366217"></a>

## FNodeItem::FNodeItem

Source/Runtime/Engine/Public/Animation/NodeMappingProviderInterface.h, строка 25 · function

```
FNodeItem::FNodeItem(FName InParentName=NAME_None,const FTransform & InTransform=FTransform::Identity)
```

AST · строки 25–29

```
26 Инициализирует — : ParentName(InParentName) , Transform(InTransform)
28 Пустое тело функции.
```

<a id="sym-1366218"></a>

## INodeMappingProviderInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Public/Animation/NodeMappingProviderInterface.h, строка 47 · prototype

```
INodeMappingProviderInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1366219"></a>

## FPoseSnapshot::FPoseSnapshot

Source/Runtime/Engine/Public/Animation/PoseSnapshot.h, строка 15 · function

```
FPoseSnapshot::FPoseSnapshot()
```

AST · строки 15–17

```
16 Инициализирует — : bIsValid(false)
17 Пустое тело функции.
```

<a id="sym-1366220"></a>

## FPoseSnapshot::Reset

Source/Runtime/Engine/Public/Animation/PoseSnapshot.h, строка 19 · function

```
void FPoseSnapshot::Reset()
```

AST · строки 19–26

```
21 Вызывает LocalTransforms.Reset()
22 Вызывает BoneNames.Reset()
23 Записывает в SkeletalMeshName значение NAME_None
24 Записывает в SnapshotName значение NAME_None
25 Записывает в bIsValid значение false
```

<a id="sym-1366221"></a>

## IPreviewCollectionInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Public/Animation/PreviewCollectionInterface.h, строка 23 · function

```
IPreviewCollectionInterface::GENERATED_IINTERFACE_BODY()
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 23–26

```
26 Возвращает nullptr
```

<a id="sym-1366222"></a>

## IPreviewCollectionInterface::GetPreviewSkeletalMeshes

Source/Runtime/Engine/Public/Animation/PreviewCollectionInterface.h, строка 28 · prototype

```
void IPreviewCollectionInterface::GetPreviewSkeletalMeshes(TArray<USkeletalMesh * > & OutList,TArray<TSubclassOf<UAnimInstance>> & OutAnimBP) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366223"></a>

## FSkeletalMeshVertexAttributeInfo::IsEnabledForRender

Source/Runtime/Engine/Public/Animation/SkeletalMeshVertexAttribute.h, строка 45 · prototype

```
bool FSkeletalMeshVertexAttributeInfo::IsEnabledForRender() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316358)

Комментарий исходника

```
Returns true if this attribute is enabled for rendering on this platform
```

<a id="sym-1366224"></a>

## FSkeletalMeshVertexAttributeRenderData::~FSkeletalMeshVertexAttributeRenderData

Source/Runtime/Engine/Public/Animation/SkeletalMeshVertexAttribute.h, строка 71 · prototype

```
FSkeletalMeshVertexAttributeRenderData::~FSkeletalMeshVertexAttributeRenderData()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316360)

<a id="sym-1366225"></a>

## FSkeletalMeshVertexAttributeRenderData::AddAttribute

Source/Runtime/Engine/Public/Animation/SkeletalMeshVertexAttribute.h, строка 73 · prototype

```
bool FSkeletalMeshVertexAttributeRenderData::AddAttribute(const FName InName,const ESkeletalMeshVertexAttributeDataType InDataType,const int32 InNumVertices,const int32 InComponentCount,const TArray<float> & InValues)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316361)

<a id="sym-1366226"></a>

## FSkeletalMeshVertexAttributeRenderData::GetAttributeBuffer

Source/Runtime/Engine/Public/Animation/SkeletalMeshVertexAttribute.h, строка 81 · prototype

```
FSkeletalMeshAttributeVertexBuffer * FSkeletalMeshVertexAttributeRenderData::GetAttributeBuffer(FName InName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316362)

<a id="sym-1366227"></a>

## FSkeletalMeshVertexAttributeRenderData::InitResources

Source/Runtime/Engine/Public/Animation/SkeletalMeshVertexAttribute.h, строка 83 · prototype

```
void FSkeletalMeshVertexAttributeRenderData::InitResources()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316363)

<a id="sym-1366228"></a>

## FSkeletalMeshVertexAttributeRenderData::ReleaseResources

Source/Runtime/Engine/Public/Animation/SkeletalMeshVertexAttribute.h, строка 84 · prototype

```
void FSkeletalMeshVertexAttributeRenderData::ReleaseResources()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316364)

<a id="sym-1366229"></a>

## FSkeletalMeshVertexAttributeRenderData::CleanUp

Source/Runtime/Engine/Public/Animation/SkeletalMeshVertexAttribute.h, строка 85 · prototype

```
void FSkeletalMeshVertexAttributeRenderData::CleanUp()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316365)

<a id="sym-1366230"></a>

## FSkeletalMeshVertexAttributeRenderData::GetResourceSize

Source/Runtime/Engine/Public/Animation/SkeletalMeshVertexAttribute.h, строка 86 · prototype

```
int32 FSkeletalMeshVertexAttributeRenderData::GetResourceSize() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316366)

<a id="sym-1366231"></a>

## FSkeletalMeshVertexAttributeRenderData::Serialize

Source/Runtime/Engine/Public/Animation/SkeletalMeshVertexAttribute.h, строка 89 · prototype

```
void FSkeletalMeshVertexAttributeRenderData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316367)

Комментарий исходника

```
void SerializeMetaData(FArchive& Ar);
```

<a id="sym-1366232"></a>

## operator <<

Source/Runtime/Engine/Public/Animation/SkeletalMeshVertexAttribute.h, строка 91 · function

```
FArchive & operator <<(FArchive & Ar,FSkeletalMeshVertexAttributeRenderData & RenderData)
```

Границы Ctags · строки 91–95

```
93 Вызывает RenderData.Serialize(Ar)
94 Возвращает Ar
```

<a id="sym-1366233"></a>

## FSkeletonRemapping::FSkeletonRemapping

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 12 · prototype

```
FSkeletonRemapping::FSkeletonRemapping()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366234"></a>

## FSkeletonRemapping::FSkeletonRemapping

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 13 · prototype

```
FSkeletonRemapping::FSkeletonRemapping(const USkeleton * InSourceSkeleton,const USkeleton * InTargetSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316493)

<a id="sym-1366235"></a>

## FSkeletonRemapping::GetSourceSkeleton

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 15 · function

```
const TWeakObjectPtr<const USkeleton> & FSkeletonRemapping::GetSourceSkeleton() const
```

Границы Ctags · строки 15–15

```
15 Возвращает SourceSkeleton
```

<a id="sym-1366236"></a>

## FSkeletonRemapping::GetTargetSkeleton

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 16 · function

```
const TWeakObjectPtr<const USkeleton> & FSkeletonRemapping::GetTargetSkeleton() const
```

Границы Ctags · строки 16–16

```
16 Возвращает TargetSkeleton
```

<a id="sym-1366237"></a>

## FSkeletonRemapping::ComposeWith

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 25 · prototype

```
void FSkeletonRemapping::ComposeWith(const FSkeletonRemapping & OtherSkeletonRemapping)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316496)

Комментарий исходника

```
Compose this remapping with another remapping in place.  The other remapping's source skeleton must match
this remapping's target skeleton.  The result will map from this remapping's source skeleton to the other
remapping's target skeleton

@param	OtherSkeletonRemapping		Skeleton remapping to compose into this remapping
```

<a id="sym-1366238"></a>

## FSkeletonRemapping::GetTargetSkeletonBoneIndex

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 33 · function

```
int32 FSkeletonRemapping::GetTargetSkeletonBoneIndex(int32 SourceSkeletonBoneIndex) const
```

AST · строки 33–38

```
35 Возвращает (SourceToTargetBoneIndexes.IsValidIndex(SourceSkeletonBoneIndex)) ? SourceToTargetBoneIndexes[SourceSkeletonBoneIndex] : INDEX_NONE
```

<a id="sym-1366239"></a>

## FSkeletonRemapping::GetSourceSkeletonBoneIndex

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 46 · function

```
int32 FSkeletonRemapping::GetSourceSkeletonBoneIndex(int32 TargetSkeletonBoneIndex) const
```

AST · строки 46–51

```
48 Возвращает (TargetToSourceBoneIndexes.IsValidIndex(TargetSkeletonBoneIndex)) ? TargetToSourceBoneIndexes[TargetSkeletonBoneIndex] : INDEX_NONE
```

<a id="sym-1366240"></a>

## FSkeletonRemapping::RetargetBoneTransformToTargetSkeleton

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 61 · function

```
FTransform FSkeletonRemapping::RetargetBoneTransformToTargetSkeleton(int32 TargetSkeletonBoneIndex,const FTransform & SourceTransform) const
```

AST · строки 61–67

```
63 Возвращает FTransform( RetargetBoneRotationToTargetSkeleton(TargetSkeletonBoneIndex, SourceTransform.GetRotation()), RetargetBoneTranslationToTargetSkeleton(TargetSkeletonBoneIndex, SourceTransform.GetTranslation()), SourceTransform.GetScale3D())
```

<a id="sym-1366241"></a>

## FSkeletonRemapping::RetargetBoneTranslationToTargetSkeleton

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 77 · function

```
FVector FSkeletonRemapping::RetargetBoneTranslationToTargetSkeleton(int32 TargetSkeletonBoneIndex,const FVector & SourceTranslation) const
```

AST · строки 77–82

```
80 Объявляет — const TTuple<FQuat, FQuat>& QQ = RetargetingTable[TargetSkeletonBoneIndex];
81 Возвращает QQ.Get<0>().RotateVector(SourceTranslation)
```

<a id="sym-1366242"></a>

## FSkeletonRemapping::RetargetBoneRotationToTargetSkeleton

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 92 · function

```
FQuat FSkeletonRemapping::RetargetBoneRotationToTargetSkeleton(int32 TargetSkeletonBoneIndex,const FQuat & SourceRotation) const
```

AST · строки 92–97

```
95 Объявляет — const TTuple<FQuat, FQuat>& QQ = RetargetingTable[TargetSkeletonBoneIndex];
96 Возвращает QQ.Get<0>() * SourceRotation * QQ.Get<1>()
```

<a id="sym-1366243"></a>

## FSkeletonRemapping::RetargetAdditiveTransformToTargetSkeleton

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 107 · function

```
FTransform FSkeletonRemapping::RetargetAdditiveTransformToTargetSkeleton(int32 TargetSkeletonBoneIndex,const FTransform & SourceTransform) const
```

AST · строки 107–113

```
109 Возвращает FTransform( RetargetAdditiveRotationToTargetSkeleton(TargetSkeletonBoneIndex, SourceTransform.GetRotation()), RetargetAdditiveTranslationToTargetSkeleton(TargetSkeletonBoneIndex, SourceTransform.GetTranslation()), SourceTransform.GetScale3D())
```

<a id="sym-1366244"></a>

## FSkeletonRemapping::RetargetAdditiveTranslationToTargetSkeleton

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 123 · function

```
FVector FSkeletonRemapping::RetargetAdditiveTranslationToTargetSkeleton(int32 TargetSkeletonBoneIndex,const FVector & SourceTranslation) const
```

AST · строки 123–128

```
126 Объявляет — const TTuple<FQuat, FQuat>& QQ = RetargetingTable[TargetSkeletonBoneIndex];
127 Возвращает QQ.Get<0>().RotateVector(SourceTranslation)
```

<a id="sym-1366245"></a>

## FSkeletonRemapping::RetargetAdditiveRotationToTargetSkeleton

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 138 · function

```
FQuat FSkeletonRemapping::RetargetAdditiveRotationToTargetSkeleton(int32 TargetSkeletonBoneIndex,const FQuat & SourceRotation) const
```

AST · строки 138–143

```
141 Объявляет — const TTuple<FQuat, FQuat>& QQ = RetargetingTable[TargetSkeletonBoneIndex];
142 Возвращает QQ.Get<0>() * SourceRotation * QQ.Get<0>().Inverse()
```

<a id="sym-1366246"></a>

## FSkeletonRemapping::GetSourceToTargetCurveMapping

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 146 · prototype

```
const TArray<SmartName::UID_Type> & FSkeletonRemapping::GetSourceToTargetCurveMapping() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316497)

<a id="sym-1366247"></a>

## FSkeletonRemapping::RegenerateMapping

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 149 · prototype

```
void FSkeletonRemapping::RegenerateMapping()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316494)

Комментарий исходника

```
Refreshes the mapping. Empties mapping arrays and regenerates them against the stored skeletons.
```

<a id="sym-1366248"></a>

## FSkeletonRemapping::GenerateCurveMapping

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 152 · function

```
void FSkeletonRemapping::GenerateCurveMapping()
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1366249"></a>

## FSkeletonRemapping::RequiresReferencePoseRetarget

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 155 · function

```
bool FSkeletonRemapping::RequiresReferencePoseRetarget() const
```

AST · строки 155–158

```
157 Возвращает RetargetingTable.Num() > 0
```

<a id="sym-1366250"></a>

## FSkeletonRemapping::IsValid

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 161 · function

```
bool FSkeletonRemapping::IsValid() const
```

AST · строки 161–164

```
163 Возвращает SourceSkeleton.IsValid() && TargetSkeleton.IsValid()
```

<a id="sym-1366251"></a>

## FSkeletonRemapping::GetRetargetingQuaternions

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 172 · function

```
const TTuple<FQuat,FQuat> & FSkeletonRemapping::GetRetargetingQuaternions(int32 TargetSkeletonBoneIndex) const
```

Возвращает результат индексирования RetargetingTable значением TargetSkeletonBoneIndex. Проверка допустимости индекса внутри оператора [] зависит от типа RetargetingTable.

Границы Ctags · строки 172–175

```
174 Возвращает RetargetingTable[TargetSkeletonBoneIndex]
```

<a id="sym-1366252"></a>

## FSkeletonRemapping::GenerateMapping

Source/Runtime/Engine/Public/Animation/SkeletonRemapping.h, строка 179 · prototype

```
void FSkeletonRemapping::GenerateMapping()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316495)

Комментарий исходника

```
Internal helper function - performs mapping generation
```

<a id="sym-1366253"></a>

## UE::Anim::FSkeletonRemappingRegistry::Get

Source/Runtime/Engine/Public/Animation/SkeletonRemappingRegistry.h, строка 25 · prototype

```
FSkeletonRemappingRegistry & UE::Anim::FSkeletonRemappingRegistry::Get()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316499)

Комментарий исходника

```
Access the global registry
```

<a id="sym-1366254"></a>

## UE::Anim::FSkeletonRemappingRegistry::GetRemapping

Source/Runtime/Engine/Public/Animation/SkeletonRemappingRegistry.h, строка 30 · prototype

```
const FSkeletonRemapping & UE::Anim::FSkeletonRemappingRegistry::GetRemapping(const USkeleton * InSourceSkeleton,const USkeleton * InTargetSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316502)

Комментарий исходника

```
Get a mapping between a source and target skeleton, built on demand
Remapping is only valid locally to this call and could be free'd later (they are stored as shared ptrs)
Do not assume ownership of the mapping after this call.
```

<a id="sym-1366255"></a>

## UE::Anim::FSkeletonRemappingRegistry::RefreshMappings

Source/Runtime/Engine/Public/Animation/SkeletonRemappingRegistry.h, строка 33 · prototype

```
void UE::Anim::FSkeletonRemappingRegistry::RefreshMappings(const USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316503)

Комментарий исходника

```
Refresh any existing mappings that the supplied skeleton is used with
```

<a id="sym-1366256"></a>

## UE::Anim::FSkeletonRemappingRegistry::Init

Source/Runtime/Engine/Public/Animation/SkeletonRemappingRegistry.h, строка 41 · prototype

```
void UE::Anim::FSkeletonRemappingRegistry::Init()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316500)

Комментарий исходника

```
Initialize the global registry
```

<a id="sym-1366257"></a>

## UE::Anim::FSkeletonRemappingRegistry::Destroy

Source/Runtime/Engine/Public/Animation/SkeletonRemappingRegistry.h, строка 44 · prototype

```
void UE::Anim::FSkeletonRemappingRegistry::Destroy()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316501)

Комментарий исходника

```
Shutdown the global registry
```

<a id="sym-1366258"></a>

## operator ==

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 42 · function

```
bool operator ==(const FSetProfileRequest & A,const FSetProfileRequest & B)
```

AST · строки 42–45

```
44 Возвращает A.ProfileStack == B.ProfileStack && A.WeakSkeletalMesh == B.WeakSkeletalMesh && A.IdentifyingObject == B.IdentifyingObject
```

<a id="sym-1366259"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 47 · function

```
uint32 GetTypeHash(FSetProfileRequest A)
```

AST · строки 47–50

```
49 Возвращает HashCombine(GetTypeHash(A.ProfileStack), GetTypeHash(A.WeakSkeletalMesh))
```

<a id="sym-1366260"></a>

## FSkinWeightProfileManagerAsyncTask::FSkinWeightProfileManagerAsyncTask

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 59 · function

```
FSkinWeightProfileManagerAsyncTask::FSkinWeightProfileManagerAsyncTask(FSkinWeightProfileManager * InOwner)
```

AST · строки 59–63

```
60 Инициализирует — : Owner(InOwner)
61 Пустое тело функции.
```

<a id="sym-1366261"></a>

## FSkinWeightProfileManagerAsyncTask::GetStatId

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 65 · function

```
TStatId FSkinWeightProfileManagerAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSkinWeightProfileManagerAsyncTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSkinWeightProfileManagerAsyncTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1366262"></a>

## FSkinWeightProfileManagerAsyncTask::GetDesiredThread

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 70 · prototype

```
ENamedThreads::Type FSkinWeightProfileManagerAsyncTask::GetDesiredThread()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316533)

<a id="sym-1366263"></a>

## FSkinWeightProfileManagerAsyncTask::GetSubsequentsMode

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 71 · function

```
ESubsequentsMode::Type FSkinWeightProfileManagerAsyncTask::GetSubsequentsMode()
```

AST · строки 71–71

```
71 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1366264"></a>

## FSkinWeightProfileManagerAsyncTask::DoTask

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 72 · prototype

```
void FSkinWeightProfileManagerAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316534)

<a id="sym-1366265"></a>

## FSkinWeightProfileManagerTickFunction::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 78 · prototype

```
FSkinWeightProfileManagerTickFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1366266"></a>

## FSkinWeightProfileManagerTickFunction::DiagnosticMessage

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 82 · prototype

```
FString FSkinWeightProfileManagerTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316531)

<a id="sym-1366267"></a>

## FSkinWeightProfileManagerTickFunction::DiagnosticContext

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 83 · prototype

```
FName FSkinWeightProfileManagerTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316532)

<a id="sym-1366268"></a>

## FSkinWeightProfileManager::OnWorldInit

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 104 · prototype

```
void FSkinWeightProfileManager::OnWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316506)

<a id="sym-1366269"></a>

## FSkinWeightProfileManager::OnWorldCleanup

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 105 · prototype

```
void FSkinWeightProfileManager::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316507)

<a id="sym-1366270"></a>

## FSkinWeightProfileManager::OnPreWorldFinishDestroy

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 106 · prototype

```
void FSkinWeightProfileManager::OnPreWorldFinishDestroy(UWorld * World)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316508)

<a id="sym-1366271"></a>

## FSkinWeightProfileManager::OnWorldBeginTearDown

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 107 · prototype

```
void FSkinWeightProfileManager::OnWorldBeginTearDown(UWorld * World)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316509)

<a id="sym-1366272"></a>

## FSkinWeightProfileManager::OnStartup

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 110 · prototype

```
void FSkinWeightProfileManager::OnStartup()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316513)

<a id="sym-1366273"></a>

## FSkinWeightProfileManager::OnShutdown

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 111 · prototype

```
void FSkinWeightProfileManager::OnShutdown()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316514)

<a id="sym-1366274"></a>

## FSkinWeightProfileManager::Get

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 112 · prototype

```
FSkinWeightProfileManager * FSkinWeightProfileManager::Get(UWorld * World)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316510)

<a id="sym-1366275"></a>

## FSkinWeightProfileManager::AllowCPU

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 113 · prototype

```
bool FSkinWeightProfileManager::AllowCPU()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316511)

<a id="sym-1366276"></a>

## FSkinWeightProfileManager::HandleDelayedLoads

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 114 · prototype

```
bool FSkinWeightProfileManager::HandleDelayedLoads()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316512)

<a id="sym-1366277"></a>

## FSkinWeightProfileManager::FSkinWeightProfileManager

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 116 · prototype

```
FSkinWeightProfileManager::FSkinWeightProfileManager(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316505)

<a id="sym-1366278"></a>

## FSkinWeightProfileManager::RequestSkinWeightProfileStack

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 118 · prototype

```
void FSkinWeightProfileManager::RequestSkinWeightProfileStack(FSkinWeightProfileStack InProfileStack,USkinnedAsset * SkinnedAsset,UObject * Requester,FRequestFinished & Callback,int32 LODIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316515)

<a id="sym-1366279"></a>

## FSkinWeightProfileManager::CancelSkinWeightProfileRequest

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 119 · prototype

```
void FSkinWeightProfileManager::CancelSkinWeightProfileRequest(UObject * Requester)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316516)

<a id="sym-1366280"></a>

## FSkinWeightProfileManager::DoTick

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 121 · prototype

```
void FSkinWeightProfileManager::DoTick(float DeltaTime,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316517)

<a id="sym-1366281"></a>

## FSkinWeightProfileManager::RegisterStreamOutProtection_AsyncSafe

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 125 · prototype

```
void FSkinWeightProfileManager::RegisterStreamOutProtection_AsyncSafe(USkinnedAsset * SkinnedAsset)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316519)

Комментарий исходника

```
Track an asset for which TryRegisterStreamOutProtectedAsset succeeded.
 Safe to call from the async task
```

<a id="sym-1366282"></a>

## FSkinWeightProfileManager::CleanupRequest

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 127 · prototype

```
void FSkinWeightProfileManager::CleanupRequest(const FSetProfileRequest & Request)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316524)

<a id="sym-1366283"></a>

## FSkinWeightProfileManager::ShouldIgnoreLOD

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 128 · prototype

```
bool FSkinWeightProfileManager::ShouldIgnoreLOD(const FSkinWeightProfilesData & SkinWeightProfilesData,const USkeletalMesh & SkeletalMesh,int32 NumResidentLODsRequired) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316525)

<a id="sym-1366284"></a>

## FSkinWeightProfileManager::ShouldSkipTick

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 129 · prototype

```
bool FSkinWeightProfileManager::ShouldSkipTick() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316526)

<a id="sym-1366285"></a>

## FSkinWeightProfileManager::ConvertLODIndexToCount

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 130 · prototype

```
int32 FSkinWeightProfileManager::ConvertLODIndexToCount(const USkeletalMesh & SkeletalMesh,int32 Index) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316527)

<a id="sym-1366286"></a>

## FSkinWeightProfileManager::TickReleaseStreamOutProtection_GameThread

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 133 · prototype

```
void FSkinWeightProfileManager::TickReleaseStreamOutProtection_GameThread()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316520)

Комментарий исходника

```
Walk ProtectedMeshes and unregister any whose readback is past the danger window.
```

<a id="sym-1366287"></a>

## FSkinWeightProfileManager::IsTickableWhenPaused

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 150 · prototype

```
bool FSkinWeightProfileManager::IsTickableWhenPaused() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316528)

<a id="sym-1366288"></a>

## FSkinWeightProfileManager::IsTickableInEditor

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 151 · prototype

```
bool FSkinWeightProfileManager::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316529)

<a id="sym-1366289"></a>

## FSkinWeightProfileManager::Tick

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 152 · prototype

```
void FSkinWeightProfileManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316521)

<a id="sym-1366290"></a>

## FSkinWeightProfileManager::IsTickable

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 153 · prototype

```
bool FSkinWeightProfileManager::IsTickable() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316522)

<a id="sym-1366291"></a>

## FSkinWeightProfileManager::GetStatId

Source/Runtime/Engine/Public/Animation/SkinWeightProfileManager.h, строка 154 · prototype

```
TStatId FSkinWeightProfileManager::GetStatId() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316523)

<a id="sym-1366292"></a>

## FTransformTrajectorySample::Lerp

Source/Runtime/Engine/Public/Animation/TrajectoryTypes.h, строка 31 · prototype

```
UE_API FTransformTrajectorySample FTransformTrajectorySample::Lerp(const FTransformTrajectorySample & Other,float Alpha) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316553)

<a id="sym-1366293"></a>

## FTransformTrajectorySample::SetTransform

Source/Runtime/Engine/Public/Animation/TrajectoryTypes.h, строка 32 · prototype

```
UE_API void FTransformTrajectorySample::SetTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316554)

<a id="sym-1366294"></a>

## FTransformTrajectorySample::GetTransform

Source/Runtime/Engine/Public/Animation/TrajectoryTypes.h, строка 33 · function

```
FTransform FTransformTrajectorySample::GetTransform() const
```

Возвращает результат FTransform с аргументами Facing, Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FTransform(Facing, Position)
```

<a id="sym-1366295"></a>

## operator <<

Source/Runtime/Engine/Public/Animation/TrajectoryTypes.h, строка 35 · prototype

```
FArchive & operator <<(FArchive & Ar,FTransformTrajectorySample & Sample)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316555)

<a id="sym-1366296"></a>

## FTransformTrajectory::GetSampleAtTime

Source/Runtime/Engine/Public/Animation/TrajectoryTypes.h, строка 54 · prototype

```
UE_API FTransformTrajectorySample FTransformTrajectory::GetSampleAtTime(float Time,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316556)

<a id="sym-1366297"></a>

## operator <<

Source/Runtime/Engine/Public/Animation/TrajectoryTypes.h, строка 56 · prototype

```
FArchive & operator <<(FArchive & Ar,FTransformTrajectory & Trajectory)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316561)

<a id="sym-1366298"></a>

## UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory

Source/Runtime/Engine/Public/Animation/TrajectoryTypes.h, строка 69 · prototype

```
void UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory(const FTransformTrajectory & Trajectory,const UWorld * World,const float DebugThickness=0.f,float HeightOffset=0.f)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316558)

<a id="sym-1366299"></a>

## UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory

Source/Runtime/Engine/Public/Animation/TrajectoryTypes.h, строка 72 · prototype

```
void UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory(const FTransformTrajectory & Trajectory,FAnimInstanceProxy & AnimInstanceProxy,const float DebugThickness=0.f,float HeightOffset=0.f,int MaxHistorySamples=-1,int MaxPredictionSamples=-1)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316559)

<a id="sym-1366300"></a>

## UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory

Source/Runtime/Engine/Public/Animation/TrajectoryTypes.h, строка 73 · prototype

```
void UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory(const FTransformTrajectory & Trajectory,const UObject * Owner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const float DebugThickness=0.f,float HeightOffset=0.f,bool bDisplayVelocity=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316560)

<a id="sym-1366301"></a>

## FTransformProviderRenderProxy::~FTransformProviderRenderProxy

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 21 · prototype

```
FTransformProviderRenderProxy::~FTransformProviderRenderProxy()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366302"></a>

## FTransformProviderRenderProxy::CreateRenderThreadResources

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 23 · prototype

```
void FTransformProviderRenderProxy::CreateRenderThreadResources(FSceneInterface & Scene,FRHICommandListBase & RHICmdList)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366303"></a>

## FTransformProviderRenderProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 25 · prototype

```
void FTransformProviderRenderProxy::DestroyRenderThreadResources()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366304"></a>

## UTransformProviderData::IsEnabled

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 34 · function

```
bool UTransformProviderData::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–37

```
36 Возвращает true
```

<a id="sym-1366305"></a>

## UTransformProviderData::IsGpuOnly

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 45 · function

```
bool UTransformProviderData::IsGpuOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-1366306"></a>

## UTransformProviderData::GetTransformProviderID

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 50 · function

```
const FGuid & UTransformProviderData::GetTransformProviderID() const
```

Границы Ctags · строки 50–54

```
52 Объявляет — static FGuid InvalidID(0, 0, 0, 0);
53 Возвращает InvalidID
```

<a id="sym-1366307"></a>

## UTransformProviderData::GetUniqueAnimationCount

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 56 · function

```
uint32 UTransformProviderData::GetUniqueAnimationCount() const
```

AST · строки 56–59

```
58 Возвращает 1u
```

<a id="sym-1366308"></a>

## UTransformProviderData::UsesSkeletonBatching

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 61 · function

```
bool UTransformProviderData::UsesSkeletonBatching() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–64

```
63 Возвращает false
```

<a id="sym-1366309"></a>

## UTransformProviderData::HasAnimationBounds

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 66 · function

```
bool UTransformProviderData::HasAnimationBounds() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–69

```
68 Возвращает false
```

<a id="sym-1366310"></a>

## UTransformProviderData::GetAnimationBounds

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 71 · function

```
bool UTransformProviderData::GetAnimationBounds(uint32 AnimationIndex,FRenderBounds & OutBounds) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-1366311"></a>

## UTransformProviderData::GetSkinningDataOffset

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 76 · function

```
uint32 UTransformProviderData::GetSkinningDataOffset(int32 InstanceIndex,const FTransform & ComponentTransform,const FSkinnedMeshInstanceData & InstanceData) const
```

AST · строки 76–79

```
78 Возвращает 0u
```

<a id="sym-1366312"></a>

## UTransformProviderData::IsCompiling

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 81 · function

```
bool UTransformProviderData::IsCompiling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–84

```
83 Возвращает false
```

<a id="sym-1366313"></a>

## UTransformProviderData::CreateRenderProxy

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 86 · function

```
FTransformProviderRenderProxy * UTransformProviderData::CreateRenderProxy(FInstancedSkinningSceneExtensionProxy * ExtensionSceneProxy) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 86–89

```
88 Возвращает nullptr
```

<a id="sym-1366314"></a>

## UTransformProviderData::SubmitChanges

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 91 · function

```
void UTransformProviderData::SubmitChanges()
```

AST · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-1366315"></a>

## UTransformProviderData::GetRootTransformProvider

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 95 · function

```
UTransformProviderData * UTransformProviderData::GetRootTransformProvider()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 95–98

```
97 Возвращает this
```

<a id="sym-1366316"></a>

## UTransformProviderData::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 101 · function

```
void UTransformProviderData::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1366317"></a>

## UTransformProviderData::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Public/Animation/TransformProviderData.h, строка 105 · function

```
bool UTransformProviderData::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–108

```
107 Возвращает true
```

<a id="sym-1366318"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/AnimationCompression.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimationCompression,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1366319"></a>

## AnimationCompressionUtils::UnalignedRead

Source/Runtime/Engine/Public/AnimationCompression.h, строка 44 · function

```
ValueType AnimationCompressionUtils::UnalignedRead(const void * Ptr)
```

AST · строки 44–56

```
46 Ветка препроцессора — #if PLATFORM_SUPPORTS_UNALIGNED_LOADS
47   Возвращает *reinterpret_cast<const ValueType*>(Ptr)
48   Ветка препроцессора — #else
52     Объявляет — ValueType Result;
53     Вызывает memcpy(&Result, Ptr, sizeof(ValueType))
54     Возвращает Result
```

<a id="sym-1366320"></a>

## AnimationCompressionUtils::Interpolate

Source/Runtime/Engine/Public/AnimationCompression.h, строка 63 · function

```
T AnimationCompressionUtils::Interpolate(const T & A,const T & B,float Alpha)
```

AST · строки 63–68

```
66 Вызывает check(0)
67 Возвращает 0
```

<a id="sym-1366321"></a>

## AnimationCompressionUtils::Interpolate

Source/Runtime/Engine/Public/AnimationCompression.h, строка 71 · function

```
FVector3f AnimationCompressionUtils::Interpolate(const FVector3f & A,const FVector3f & B,float Alpha)
```

Возвращает результат FMath::Lerp с аргументами A, B, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FMath::Lerp(A, B, Alpha)
```

<a id="sym-1366322"></a>

## AnimationCompressionUtils::Interpolate

Source/Runtime/Engine/Public/AnimationCompression.h, строка 75 · function

```
FVector3d AnimationCompressionUtils::Interpolate(const FVector3d & A,const FVector3d & B,float Alpha)
```

Возвращает результат FMath::Lerp с аргументами A, B, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FMath::Lerp(A, B, Alpha)
```

<a id="sym-1366323"></a>

## AnimationCompressionUtils::Interpolate

Source/Runtime/Engine/Public/AnimationCompression.h, строка 81 · function

```
FQuat4d AnimationCompressionUtils::Interpolate(const FQuat4d & A,const FQuat4d & B,float Alpha)
```

AST · строки 81–87

```
83 Объявляет — FQuat4d result = FQuat4d::FastLerp(A, B, Alpha);
84 Вызывает result.Normalize()
86 Возвращает result
```

<a id="sym-1366324"></a>

## AnimationCompressionUtils::Interpolate

Source/Runtime/Engine/Public/AnimationCompression.h, строка 88 · function

```
FQuat4f AnimationCompressionUtils::Interpolate(const FQuat4f & A,const FQuat4f & B,float Alpha)
```

AST · строки 88–93

```
90 Объявляет — FQuat4f result = FQuat4f::FastLerp(A, B, Alpha);
91 Вызывает result.Normalize()
92 Возвращает result
```

<a id="sym-1366325"></a>

## FQuatFixed48NoW::FQuatFixed48NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 103 · function

```
FQuatFixed48NoW::FQuatFixed48NoW()
```

AST · строки 103–104

```
104 Пустое тело функции.
```

<a id="sym-1366326"></a>

## FQuatFixed48NoW::FQuatFixed48NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 106 · function

```
FQuatFixed48NoW::FQuatFixed48NoW(const FQuat4f & Quat)
```

Передаёт управление FromQuat с аргументами  Quat . Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает FromQuat( Quat )
```

<a id="sym-1366327"></a>

## FQuatFixed48NoW::FromQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 111 · function

```
void FQuatFixed48NoW::FromQuat(const FQuat4f & Quat)
```

AST · строки 111–126

```
113 Объявляет — FQuat4f Temp( Quat );
114 Если ( Temp.W < 0.f )
116   Записывает в Temp.X значение -Temp.X
117   Записывает в Temp.Y значение -Temp.Y
118   Записывает в Temp.Z значение -Temp.Z
119   Записывает в Temp.W значение -Temp.W
121 Вызывает Temp.Normalize()
123 Записывает в X значение (uint16)((int32)(Temp.X * Quant16BitFactor) + Quant16BitOffs)
124 Записывает в Y значение (uint16)((int32)(Temp.Y * Quant16BitFactor) + Quant16BitOffs)
125 Записывает в Z значение (uint16)((int32)(Temp.Z * Quant16BitFactor) + Quant16BitOffs)
```

<a id="sym-1366328"></a>

## FQuatFixed48NoW::ToQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 128 · function

```
void FQuatFixed48NoW::ToQuat(FQuat4f & Out) const
```

AST · строки 128–139

```
130 Объявляет — const float FX = ((int32)X - (int32)Quant16BitOffs) / Quant16BitDiv;
131 Объявляет — const float FY = ((int32)Y - (int32)Quant16BitOffs) / Quant16BitDiv;
132 Объявляет — const float FZ = ((int32)Z - (int32)Quant16BitOffs) / Quant16BitDiv;
133 Объявляет — const float WSquared = 1.f - FX*FX - FY*FY - FZ*FZ;
135 Записывает в Out.X значение FX
136 Записывает в Out.Y значение FY
137 Записывает в Out.Z значение FZ
138 Записывает в Out.W значение WSquared > 0.f ? FMath::Sqrt( WSquared ) : 0.f
```

<a id="sym-1366329"></a>

## operator <<

Source/Runtime/Engine/Public/AnimationCompression.h, строка 141 · function

```
FArchive & operator <<(FArchive & Ar,FQuatFixed48NoW & Quat)
```

Границы Ctags · строки 141–147

```
143 Операция — Ar << Quat.X
144 Операция — Ar << Quat.Y
145 Операция — Ar << Quat.Z
146 Возвращает Ar
```

<a id="sym-1366330"></a>

## FQuatFixed32NoW::FQuatFixed32NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 155 · function

```
FQuatFixed32NoW::FQuatFixed32NoW()
```

AST · строки 155–156

```
156 Пустое тело функции.
```

<a id="sym-1366331"></a>

## FQuatFixed32NoW::FQuatFixed32NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 158 · function

```
FQuatFixed32NoW::FQuatFixed32NoW(const FQuat4f & Quat)
```

Передаёт управление FromQuat с аргументами  Quat . Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает FromQuat( Quat )
```

<a id="sym-1366332"></a>

## FQuatFixed32NoW::FromQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 163 · function

```
void FQuatFixed32NoW::FromQuat(const FQuat4f & Quat)
```

AST · строки 163–183

```
165 Объявляет — FQuat4f Temp( Quat );
166 Если ( Temp.W < 0.f )
168   Записывает в Temp.X значение -Temp.X
169   Записывает в Temp.Y значение -Temp.Y
170   Записывает в Temp.Z значение -Temp.Z
171   Записывает в Temp.W значение -Temp.W
173 Вызывает Temp.Normalize()
175 Объявляет — const uint32 PackedX = (int32)(Temp.X * Quant11BitFactor) + Quant11BitOffs;
176 Объявляет — const uint32 PackedY = (int32)(Temp.Y * Quant11BitFactor) + Quant11BitOffs;
177 Объявляет — const uint32 PackedZ = (int32)(Temp.Z * Quant10BitFactor) + Quant10BitOffs;
180 Объявляет — const uint32 XShift = 21;
181 Объявляет — const uint32 YShift = 10;
182 Записывает в Packed значение (PackedX << XShift) | (PackedY << YShift) | (PackedZ)
```

<a id="sym-1366333"></a>

## FQuatFixed32NoW::ToQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 186 · function

```
FQuat4f FQuatFixed32NoW::ToQuat(const uint32 * PackedValue)
```

AST · строки 186–205

```
188 Объявляет — const uint32 XShift = 21;
189 Объявляет — const uint32 YShift = 10;
190 Объявляет — const uint32 ZMask = 0x000003ff;
191 Объявляет — const uint32 YMask = 0x001ffc00;
192 Объявляет — const uint32 XMask = 0xffe00000;
194 Объявляет — const uint32 Packed = bIsDataAligned ? *PackedValue : AnimationCompressionUtils::UnalignedRead<uint32>(PackedValue);
195 Объявляет — const uint32 UnpackedX = Packed >> XShift;
196 Объявляет — const uint32 UnpackedY = (Packed & YMask) >> YShift;
197 Объявляет — const uint32 UnpackedZ = (Packed & ZMask);
199 Объявляет — const float X = ((int32)UnpackedX - (int32)Quant11BitOffs) / Quant11BitDiv;
200 Объявляет — const float Y = ((int32)UnpackedY - (int32)Quant11BitOffs) / Quant11BitDiv;
201 Объявляет — const float Z = ((int32)UnpackedZ - (int32)Quant10BitOffs) / Quant10BitDiv;
202 Объявляет — const float WSquared = 1.f - X*X - Y*Y - Z*Z;
204 Возвращает FQuat4f(X, Y, Z, WSquared > 0.f ? FMath::Sqrt(WSquared) : 0.f)
```

<a id="sym-1366334"></a>

## FQuatFixed32NoW::ToQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 207 · function

```
void FQuatFixed32NoW::ToQuat(FQuat4f & Out) const
```

AST · строки 207–210

```
209 Записывает в Out значение ToQuat<true>(&Packed)
```

<a id="sym-1366335"></a>

## operator <<

Source/Runtime/Engine/Public/AnimationCompression.h, строка 212 · function

```
FArchive & operator <<(FArchive & Ar,FQuatFixed32NoW & Quat)
```

Границы Ctags · строки 212–216

```
214 Операция — Ar << Quat.Packed
215 Возвращает Ar
```

<a id="sym-1366336"></a>

## FQuatFloat96NoW::FQuatFloat96NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 235 · function

```
FQuatFloat96NoW::FQuatFloat96NoW()
```

AST · строки 235–236

```
236 Пустое тело функции.
```

<a id="sym-1366337"></a>

## FQuatFloat96NoW::FQuatFloat96NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 238 · function

```
FQuatFloat96NoW::FQuatFloat96NoW(const FQuat4f & Quat)
```

Передаёт управление FromQuat с аргументами  Quat . Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает FromQuat( Quat )
```

<a id="sym-1366338"></a>

## FQuatFloat96NoW::FQuatFloat96NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 243 · function

```
FQuatFloat96NoW::FQuatFloat96NoW(float InX,float InY,float InZ)
```

AST · строки 243–247

```
244 Инициализирует — : X( InX ) , Y( InY ) , Z( InZ )
247 Пустое тело функции.
```

<a id="sym-1366339"></a>

## FQuatFloat96NoW::FromQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 249 · function

```
void FQuatFloat96NoW::FromQuat(const FQuat4f & Quat)
```

AST · строки 249–263

```
251 Объявляет — FQuat4f Temp( Quat );
252 Если ( Temp.W < 0.f )
254   Записывает в Temp.X значение -Temp.X
255   Записывает в Temp.Y значение -Temp.Y
256   Записывает в Temp.Z значение -Temp.Z
257   Записывает в Temp.W значение -Temp.W
259 Вызывает Temp.Normalize()
260 Записывает в X значение UE_REAL_TO_FLOAT(Temp.X)
261 Записывает в Y значение UE_REAL_TO_FLOAT(Temp.Y)
262 Записывает в Z значение UE_REAL_TO_FLOAT(Temp.Z)
```

<a id="sym-1366340"></a>

## FQuatFloat96NoW::ToQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 266 · function

```
FQuat4f FQuatFloat96NoW::ToQuat(const float * Values)
```

AST · строки 266–274

```
268 Объявляет — const float X = bIsDataAligned ? *Values++ : AnimationCompressionUtils::UnalignedRead<float>(Values++);
269 Объявляет — const float Y = bIsDataAligned ? *Values++ : AnimationCompressionUtils::UnalignedRead<float>(Values++);
270 Объявляет — const float Z = bIsDataAligned ? *Values++ : AnimationCompressionUtils::UnalignedRead<float>(Values++);
271 Объявляет — const float WSquared = 1.f - X*X - Y*Y - Z*Z;
273 Возвращает FQuat4f(X, Y, Z, WSquared > 0.f ? FMath::Sqrt(WSquared) : 0.f)
```

<a id="sym-1366341"></a>

## FQuatFloat96NoW::ToQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 276 · function

```
void FQuatFloat96NoW::ToQuat(FQuat4f & Out) const
```

AST с фрагментами · строки 276–281

```
278 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Out = ToQuat<true>(XYZ);
280 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1366342"></a>

## operator <<

Source/Runtime/Engine/Public/AnimationCompression.h, строка 283 · function

```
FArchive & operator <<(FArchive & Ar,FQuatFloat96NoW & Quat)
```

Границы Ctags · строки 283–289

```
285 Операция — Ar << Quat.X
286 Операция — Ar << Quat.Y
287 Операция — Ar << Quat.Z
288 Возвращает Ar
```

<a id="sym-1366343"></a>

## FVectorFixed48::FVectorFixed48

Source/Runtime/Engine/Public/AnimationCompression.h, строка 301 · function

```
FVectorFixed48::FVectorFixed48()
```

AST · строки 301–302

```
302 Пустое тело функции.
```

<a id="sym-1366344"></a>

## FVectorFixed48::FVectorFixed48

Source/Runtime/Engine/Public/AnimationCompression.h, строка 304 · function

```
FVectorFixed48::FVectorFixed48(const FVector3f & Vec)
```

Передаёт управление FromVector с аргументами  Vec . Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает FromVector( Vec )
```

<a id="sym-1366345"></a>

## FVectorFixed48::FromVector

Source/Runtime/Engine/Public/AnimationCompression.h, строка 309 · function

```
void FVectorFixed48::FromVector(const FVector3f & Vec)
```

AST · строки 309–316

```
311 Объявляет — FVector3f Temp( Vec / 128.0f );
313 Записывает в X значение (uint16)((int32)(Temp.X * Quant16BitFactor) + Quant16BitOffs)
314 Записывает в Y значение (uint16)((int32)(Temp.Y * Quant16BitFactor) + Quant16BitOffs)
315 Записывает в Z значение (uint16)((int32)(Temp.Z * Quant16BitFactor) + Quant16BitOffs)
```

<a id="sym-1366346"></a>

## FVectorFixed48::ToVector

Source/Runtime/Engine/Public/AnimationCompression.h, строка 318 · function

```
void FVectorFixed48::ToVector(FVector3f & Out) const
```

AST · строки 318–327

```
320 Объявляет — const float FX = ((int32)X - (int32)Quant16BitOffs) / Quant16BitDiv;
321 Объявляет — const float FY = ((int32)Y - (int32)Quant16BitOffs) / Quant16BitDiv;
322 Объявляет — const float FZ = ((int32)Z - (int32)Quant16BitOffs) / Quant16BitDiv;
324 Записывает в Out.X значение FX * 128.0f
325 Записывает в Out.Y значение FY * 128.0f
326 Записывает в Out.Z значение FZ * 128.0f
```

<a id="sym-1366347"></a>

## operator <<

Source/Runtime/Engine/Public/AnimationCompression.h, строка 329 · function

```
FArchive & operator <<(FArchive & Ar,FVectorFixed48 & Vec)
```

Границы Ctags · строки 329–335

```
331 Операция — Ar << Vec.X
332 Операция — Ar << Vec.Y
333 Операция — Ar << Vec.Z
334 Возвращает Ar
```

<a id="sym-1366348"></a>

## FVectorIntervalFixed32NoW::FVectorIntervalFixed32NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 343 · function

```
FVectorIntervalFixed32NoW::FVectorIntervalFixed32NoW()
```

AST · строки 343–344

```
344 Пустое тело функции.
```

<a id="sym-1366349"></a>

## FVectorIntervalFixed32NoW::FVectorIntervalFixed32NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 346 · function

```
FVectorIntervalFixed32NoW::FVectorIntervalFixed32NoW(const FVector3f & Value,const float * Mins,const float * Ranges)
```

Передаёт управление FromVector с аргументами  Value, Mins, Ranges . Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает FromVector( Value, Mins, Ranges )
```

<a id="sym-1366350"></a>

## FVectorIntervalFixed32NoW::FromVector

Source/Runtime/Engine/Public/AnimationCompression.h, строка 351 · function

```
void FVectorIntervalFixed32NoW::FromVector(const FVector3f & Value,const float * Mins,const float * Ranges)
```

AST · строки 351–367

```
353 Объявляет — FVector3f Temp( Value );
355 Обновляет Temp.X операцией -= с Mins[0]
356 Обновляет Temp.Y операцией -= с Mins[1]
357 Обновляет Temp.Z операцией -= с Mins[2]
359 Объявляет — const uint32 PackedX = (int32)((Temp.X / Ranges[0]) * Quant10BitFactor ) + Quant10BitOffs;
360 Объявляет — const uint32 PackedY = (int32)((Temp.Y / Ranges[1]) * Quant11BitFactor ) + Quant11BitOffs;
361 Объявляет — const uint32 PackedZ = (int32)((Temp.Z / Ranges[2]) * Quant11BitFactor ) + Quant11BitOffs;
364 Объявляет — const uint32 ZShift = 21;
365 Объявляет — const uint32 YShift = 10;
366 Записывает в Packed значение (PackedZ << ZShift) | (PackedY << YShift) | (PackedX)
```

<a id="sym-1366351"></a>

## FVectorIntervalFixed32NoW::ToVector

Source/Runtime/Engine/Public/AnimationCompression.h, строка 370 · function

```
FVector3f FVectorIntervalFixed32NoW::ToVector(const float * Mins,const float * Ranges,const uint32 * PackedValue)
```

AST · строки 370–388

```
372 Объявляет — const uint32 ZShift = 21;
373 Объявляет — const uint32 YShift = 10;
374 Объявляет — const uint32 XMask = 0x000003ff;
375 Объявляет — const uint32 YMask = 0x001ffc00;
376 Объявляет — const uint32 ZMask = 0xffe00000;
378 Объявляет — const uint32 Packed = bIsDataAligned ? *PackedValue : AnimationCompressionUtils::UnalignedRead<uint32>(PackedValue);
379 Объявляет — const uint32 UnpackedZ = Packed >> ZShift;
380 Объявляет — const uint32 UnpackedY = (Packed & YMask) >> YShift;
381 Объявляет — const uint32 UnpackedX = (Packed & XMask);
383 Объявляет — const float X = ((((int32)UnpackedX - (int32)Quant10BitOffs) / Quant10BitDiv) * Ranges[0] + Mins[0]);
384 Объявляет — const float Y = ((((int32)UnpackedY - (int32)Quant11BitOffs) / Quant11BitDiv) * Ranges[1] + Mins[1]);
385 Объявляет — const float Z = ((((int32)UnpackedZ - (int32)Quant11BitOffs) / Quant11BitDiv) * Ranges[2] + Mins[2]);
387 Возвращает FVector3f(X, Y, Z)
```

<a id="sym-1366352"></a>

## FVectorIntervalFixed32NoW::ToVector

Source/Runtime/Engine/Public/AnimationCompression.h, строка 390 · function

```
void FVectorIntervalFixed32NoW::ToVector(FVector3f & Out,const float * Mins,const float * Ranges) const
```

AST · строки 390–393

```
392 Записывает в Out значение ToVector<true>(Mins, Ranges, &Packed)
```

<a id="sym-1366353"></a>

## operator <<

Source/Runtime/Engine/Public/AnimationCompression.h, строка 395 · function

```
FArchive & operator <<(FArchive & Ar,FVectorIntervalFixed32NoW & Value)
```

Границы Ctags · строки 395–399

```
397 Операция — Ar << Value.Packed
398 Возвращает Ar
```

<a id="sym-1366354"></a>

## FQuatIntervalFixed32NoW::FQuatIntervalFixed32NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 408 · function

```
FQuatIntervalFixed32NoW::FQuatIntervalFixed32NoW()
```

AST · строки 408–409

```
409 Пустое тело функции.
```

<a id="sym-1366355"></a>

## FQuatIntervalFixed32NoW::FQuatIntervalFixed32NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 411 · function

```
FQuatIntervalFixed32NoW::FQuatIntervalFixed32NoW(const FQuat4f & Quat,const float * Mins,const float * Ranges)
```

Передаёт управление FromQuat с аргументами  Quat, Mins, Ranges . Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает FromQuat( Quat, Mins, Ranges )
```

<a id="sym-1366356"></a>

## FQuatIntervalFixed32NoW::FromQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 416 · function

```
void FQuatIntervalFixed32NoW::FromQuat(const FQuat4f & Quat,const float * Mins,const float * Ranges)
```

AST · строки 416–440

```
418 Объявляет — FQuat4f Temp( Quat );
419 Если ( Temp.W < 0.f )
421   Записывает в Temp.X значение -Temp.X
422   Записывает в Temp.Y значение -Temp.Y
423   Записывает в Temp.Z значение -Temp.Z
424   Записывает в Temp.W значение -Temp.W
426 Вызывает Temp.Normalize()
428 Обновляет Temp.X операцией -= с Mins[0]
429 Обновляет Temp.Y операцией -= с Mins[1]
430 Обновляет Temp.Z операцией -= с Mins[2]
432 Объявляет — const uint32 PackedX = (int32)((Temp.X / Ranges[0]) * Quant11BitFactor ) + Quant11BitOffs;
433 Объявляет — const uint32 PackedY = (int32)((Temp.Y / Ranges[1]) * Quant11BitFactor ) + Quant11BitOffs;
434 Объявляет — const uint32 PackedZ = (int32)((Temp.Z / Ranges[2]) * Quant10BitFactor ) + Quant10BitOffs;
437 Объявляет — const uint32 XShift = 21;
438 Объявляет — const uint32 YShift = 10;
439 Записывает в Packed значение (PackedX << XShift) | (PackedY << YShift) | (PackedZ)
```

<a id="sym-1366357"></a>

## FQuatIntervalFixed32NoW::ToQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 443 · function

```
FQuat4f FQuatIntervalFixed32NoW::ToQuat(const float * Mins,const float * Ranges,const uint32 * PackedValue)
```

AST · строки 443–462

```
445 Объявляет — const uint32 XShift = 21;
446 Объявляет — const uint32 YShift = 10;
447 Объявляет — const uint32 ZMask = 0x000003ff;
448 Объявляет — const uint32 YMask = 0x001ffc00;
449 Объявляет — const uint32 XMask = 0xffe00000;
451 Объявляет — const uint32 Packed = bIsDataAligned ? *PackedValue : AnimationCompressionUtils::UnalignedRead<uint32>(PackedValue);
452 Объявляет — const uint32 UnpackedX = Packed >> XShift;
453 Объявляет — const uint32 UnpackedY = (Packed & YMask) >> YShift;
454 Объявляет — const uint32 UnpackedZ = (Packed & ZMask);
456 Объявляет — const float X = ((((int32)UnpackedX - (int32)Quant11BitOffs) / Quant11BitDiv) * Ranges[0] + Mins[0]);
457 Объявляет — const float Y = ((((int32)UnpackedY - (int32)Quant11BitOffs) / Quant11BitDiv) * Ranges[1] + Mins[1]);
458 Объявляет — const float Z = ((((int32)UnpackedZ - (int32)Quant10BitOffs) / Quant10BitDiv) * Ranges[2] + Mins[2]);
459 Объявляет — const float WSquared = 1.f - X*X - Y*Y - Z*Z;
461 Возвращает FQuat4f(X, Y, Z, WSquared > 0.f ? FMath::Sqrt(WSquared) : 0.f)
```

<a id="sym-1366358"></a>

## FQuatIntervalFixed32NoW::ToQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 464 · function

```
void FQuatIntervalFixed32NoW::ToQuat(FQuat4f & Out,const float * Mins,const float * Ranges) const
```

AST · строки 464–467

```
466 Записывает в Out значение ToQuat<true>(Mins, Ranges, &Packed)
```

<a id="sym-1366359"></a>

## operator <<

Source/Runtime/Engine/Public/AnimationCompression.h, строка 469 · function

```
FArchive & operator <<(FArchive & Ar,FQuatIntervalFixed32NoW & Quat)
```

Границы Ctags · строки 469–473

```
471 Операция — Ar << Quat.Packed
472 Возвращает Ar
```

<a id="sym-1366360"></a>

## FQuatFloat32NoW::FQuatFloat32NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 481 · function

```
FQuatFloat32NoW::FQuatFloat32NoW()
```

AST · строки 481–482

```
482 Пустое тело функции.
```

<a id="sym-1366361"></a>

## FQuatFloat32NoW::FQuatFloat32NoW

Source/Runtime/Engine/Public/AnimationCompression.h, строка 484 · function

```
FQuatFloat32NoW::FQuatFloat32NoW(const FQuat4f & Quat)
```

Передаёт управление FromQuat с аргументами  Quat . Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает FromQuat( Quat )
```

<a id="sym-1366362"></a>

## FQuatFloat32NoW::FromQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 489 · function

```
void FQuatFloat32NoW::FromQuat(const FQuat4f & Quat)
```

AST · строки 489–512

```
491 Объявляет — FQuat4f Temp( Quat );
492 Если ( Temp.W < 0.f )
494   Записывает в Temp.X значение -Temp.X
495   Записывает в Temp.Y значение -Temp.Y
496   Записывает в Temp.Z значение -Temp.Z
497   Записывает в Temp.W значение -Temp.W
499 Вызывает Temp.Normalize()
501 Объявляет — TFloatPacker<3, 7, true> Packer7e3;
502 Объявляет — TFloatPacker<3, 6, true> Packer6e3;
504 Объявляет — const uint32 PackedX = Packer7e3.Encode( Temp.X );
505 Объявляет — const uint32 PackedY = Packer7e3.Encode( Temp.Y );
506 Объявляет — const uint32 PackedZ = Packer6e3.Encode( Temp.Z );
509 Объявляет — const uint32 XShift = 21;
510 Объявляет — const uint32 YShift = 10;
511 Записывает в Packed значение (PackedX << XShift) | (PackedY << YShift) | (PackedZ)
```

<a id="sym-1366363"></a>

## FQuatFloat32NoW::ToQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 515 · function

```
FQuat4f FQuatFloat32NoW::ToQuat(const uint32 * PackedValue)
```

AST · строки 515–537

```
517 Объявляет — const uint32 XShift = 21;
518 Объявляет — const uint32 YShift = 10;
519 Объявляет — const uint32 ZMask = 0x000003ff;
520 Объявляет — const uint32 YMask = 0x001ffc00;
521 Объявляет — const uint32 XMask = 0xffe00000;
523 Объявляет — const uint32 Packed = bIsDataAligned ? *PackedValue : AnimationCompressionUtils::UnalignedRead<uint32>(PackedValue);
524 Объявляет — const uint32 UnpackedX = Packed >> XShift;
525 Объявляет — const uint32 UnpackedY = (Packed & YMask) >> YShift;
526 Объявляет — const uint32 UnpackedZ = (Packed & ZMask);
528 Объявляет — TFloatPacker<3, 7, true> Packer7e3;
529 Объявляет — TFloatPacker<3, 6, true> Packer6e3;
531 Объявляет — const float X = Packer7e3.Decode(UnpackedX);
532 Объявляет — const float Y = Packer7e3.Decode(UnpackedY);
533 Объявляет — const float Z = Packer6e3.Decode(UnpackedZ);
534 Объявляет — const float WSquared = 1.f - X*X - Y*Y - Z*Z;
536 Возвращает FQuat4f(X, Y, Z, WSquared > 0.f ? FMath::Sqrt(WSquared) : 0.f)
```

<a id="sym-1366364"></a>

## FQuatFloat32NoW::ToQuat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 539 · function

```
void FQuatFloat32NoW::ToQuat(FQuat4f & Out) const
```

AST · строки 539–542

```
541 Записывает в Out значение ToQuat<true>(&Packed)
```

<a id="sym-1366365"></a>

## operator <<

Source/Runtime/Engine/Public/AnimationCompression.h, строка 544 · function

```
FArchive & operator <<(FArchive & Ar,FQuatFloat32NoW & Quat)
```

Границы Ctags · строки 544–548

```
546 Операция — Ar << Quat.Packed
547 Возвращает Ar
```

<a id="sym-1366366"></a>

## DecompressRotation

Source/Runtime/Engine/Public/AnimationCompression.h, строка 566 · function

```
void DecompressRotation(FQuat4f & Out,const uint8 * RESTRICT TopOfStream,const uint8 * RESTRICT KeyData)
```

AST с фрагментами · строки 566–611

```
569 Если ( FORMAT == ACF_None )
573   Объявляет — const float* Keys = (const float*)KeyData;
574   Объявляет — const float X = bIsDataAligned ? Keys[0] : AnimationCompressionUtils::UnalignedRead<float>(&Keys[0]);
575   Объявляет — const float Y = bIsDataAligned ? Keys[1] : AnimationCompressionUtils::UnalignedRead<float>(&Keys[1]);
576   Объявляет — const float Z = bIsDataAligned ? Keys[2] : AnimationCompressionUtils::UnalignedRead<float>(&Keys[2]);
577   Объявляет — const float W = bIsDataAligned ? Keys[3] : AnimationCompressionUtils::UnalignedRead<float>(&Keys[3]);
578   Записывает в Out значение FQuat4f(X, Y, Z, W)
580 Иначе
580   Если ( FORMAT == ACF_Float96NoW )
582     Записывает в Out значение FQuatFloat96NoW::ToQuat<bIsDataAligned>((const float*)KeyData)
584   Иначе
584     Если ( FORMAT == ACF_Fixed32NoW )
586       Записывает в Out значение FQuatFixed32NoW::ToQuat<bIsDataAligned>((const uint32*)KeyData)
588     Иначе
588       Если ( FORMAT == ACF_Fixed48NoW )
590         Вызывает ((FQuatFixed48NoW*)KeyData)->ToQuat( Out )
592       Иначе
592         Если ( FORMAT == ACF_IntervalFixed32NoW )
594           Объявляет — const float* RESTRICT Mins = (float*)TopOfStream;
595           Объявляет — const float* RESTRICT Ranges = (float*)(TopOfStream+sizeof(float)*3);
596           Записывает в Out значение FQuatIntervalFixed32NoW::ToQuat<bIsDataAligned>(Mins, Ranges, (const uint32*)KeyData)
598         Иначе
598           Если ( FORMAT == ACF_Float32NoW )
600             Записывает в Out значение FQuatFloat32NoW::ToQuat<bIsDataAligned>((const uint32*)KeyData)
602           Иначе
602             Если ( FORMAT == ACF_Identity )
604               Записывает в Out значение FQuat4f::Identity
606             Иначе
608               Вызывает UE_LOGF(LogAnimation, Fatal, "%i: unknown or unsupported animation compression format", (int32)FORMAT )
609               Записывает в Out значение FQuat4f::Identity
```

<a id="sym-1366367"></a>

## DecompressTranslation

Source/Runtime/Engine/Public/AnimationCompression.h, строка 622 · function

```
void DecompressTranslation(FVector3f & Out,const uint8 * RESTRICT TopOfStream,const uint8 * RESTRICT KeyData)
```

AST с фрагментами · строки 622–648

```
624 Если ( (FORMAT == ACF_None) || (FORMAT == ACF_Float96NoW) )
626   Записывает в Out значение bIsDataAligned ? *((FVector3f*)KeyData) : AnimationCompressionUtils::UnalignedRead<FVector3f>(KeyData)
628 Иначе
628   Если ( FORMAT == ACF_IntervalFixed32NoW )
630     Объявляет — const float* RESTRICT Mins = (float*)TopOfStream;
631     Объявляет — const float* RESTRICT Ranges = (float*)(TopOfStream+sizeof(float)*3);
632     Записывает в Out значение FVectorIntervalFixed32NoW::ToVector<bIsDataAligned>(Mins, Ranges, (const uint32*)KeyData)
634   Иначе
634     Если ( FORMAT == ACF_Identity )
636       Записывает в Out значение FVector3f::ZeroVector
638     Иначе
638       Если ( FORMAT == ACF_Fixed48NoW )
640         Вызывает ((FVectorFixed48*)KeyData)->ToVector( Out )
642       Иначе
644         Вызывает UE_LOGF(LogAnimation, Fatal, "%i: unknown or unsupported animation compression format", (int32)FORMAT )
646         Записывает в Out значение FVector3f::ZeroVector
```

<a id="sym-1366368"></a>

## DecompressScale

Source/Runtime/Engine/Public/AnimationCompression.h, строка 659 · function

```
void DecompressScale(FVector3f & Out,const uint8 * RESTRICT TopOfStream,const uint8 * RESTRICT KeyData)
```

AST с фрагментами · строки 659–685

```
661 Если ( (FORMAT == ACF_None) || (FORMAT == ACF_Float96NoW) )
663   Записывает в Out значение bIsDataAligned ? *((FVector3f*)KeyData) : AnimationCompressionUtils::UnalignedRead<FVector3f>(KeyData)
665 Иначе
665   Если ( FORMAT == ACF_IntervalFixed32NoW )
667     Объявляет — const float* RESTRICT Mins = (float*)TopOfStream;
668     Объявляет — const float* RESTRICT Ranges = (float*)(TopOfStream+sizeof(float)*3);
669     Записывает в Out значение FVectorIntervalFixed32NoW::ToVector<bIsDataAligned>(Mins, Ranges, (const uint32*)KeyData)
671   Иначе
671     Если ( FORMAT == ACF_Identity )
673       Записывает в Out значение FVector3f::ZeroVector
675     Иначе
675       Если ( FORMAT == ACF_Fixed48NoW )
677         Вызывает ((FVectorFixed48*)KeyData)->ToVector( Out )
679       Иначе
681         Вызывает UE_LOGF(LogAnimation, Fatal, "%i: unknown or unsupported animation compression format", (int32)FORMAT )
683         Записывает в Out значение FVector3f::ZeroVector
```

<a id="sym-1366369"></a>

## FAnimationCompression_PerTrackUtils::CompressFixed16

Source/Runtime/Engine/Public/AnimationCompression.h, строка 709 · function

```
uint16 FAnimationCompression_PerTrackUtils::CompressFixed16(float Value,int32 Log2MaxValue=0)
```

AST · строки 709–714

```
711 Объявляет — const int32 QuantOffset = (1 << (15 - Log2MaxValue)) - 1;
712 Объявляет — const float QuantFactor = (float)(QuantOffset >> Log2MaxValue);
713 Возвращает (uint16)((int32)(Value * QuantFactor) + QuantOffset)
```

<a id="sym-1366370"></a>

## FAnimationCompression_PerTrackUtils::DecompressFixed16

Source/Runtime/Engine/Public/AnimationCompression.h, строка 725 · function

```
float FAnimationCompression_PerTrackUtils::DecompressFixed16(uint16 Value)
```

AST · строки 725–731

```
727 Объявляет — const int32 QuantOffset = (1 << (15 - Log2MaxValue)) - 1;
728 Объявляет — const float InvQuantFactor = 1.0f / (float)(QuantOffset >> Log2MaxValue);
730 Возвращает ((int32)Value - QuantOffset) * InvQuantFactor
```

<a id="sym-1366371"></a>

## FAnimationCompression_PerTrackUtils::MakeHeader

Source/Runtime/Engine/Public/AnimationCompression.h, строка 740 · function

```
int32 FAnimationCompression_PerTrackUtils::MakeHeader(const int32 NumKeys,const int32 KeyFormat,const int32 KeyFlags,bool bReallyNeedsFrameTable)
```

AST · строки 740–743

```
742 Возвращает (NumKeys & 0x00FFFFFF) | ((KeyFormat & 0xF) << 28) | ((KeyFlags & 0x7) << 24) | ((bReallyNeedsFrameTable & 0x1) << 27)
```

<a id="sym-1366372"></a>

## FAnimationCompression_PerTrackUtils::GetKeyCountFromHeader

Source/Runtime/Engine/Public/AnimationCompression.h, строка 751 · function

```
int32 FAnimationCompression_PerTrackUtils::GetKeyCountFromHeader(int32 Header)
```

AST · строки 751–754

```
753 Возвращает Header & 0x00FFFFFF
```

<a id="sym-1366373"></a>

## FAnimationCompression_PerTrackUtils::GetAllSizesFromFormat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 762 · function

```
void FAnimationCompression_PerTrackUtils::GetAllSizesFromFormat(int32 KeyFormat,int32 FormatFlags,int32 & KeyComponentCount,int32 & KeyComponentSize,int32 & FixedComponentCount,int32 & FixedComponentSize)
```

AST с фрагментами · строки 762–787

```
766 Объявляет — extern ENGINE_API const int32 CompressedRotationStrides[ACF_MAX];
767 Объявляет — extern ENGINE_API const uint8 PerTrackNumComponentTable[ACF_MAX * 8];
771 Записывает в KeyComponentSize значение CompressedRotationStrides[KeyFormat]
772 Записывает в FixedComponentSize значение sizeof(float)
774 Объявляет — const int32 ComponentLookup = PerTrackNumComponentTable[(FormatFlags & 0x7) | (KeyFormat << 3)];
776 Если (KeyFormat != ACF_IntervalFixed32NoW)
778   Записывает в FixedComponentCount значение 0
779   Записывает в KeyComponentCount значение ComponentLookup
781 Иначе
784   Записывает в FixedComponentCount значение ComponentLookup
785   Записывает в KeyComponentCount значение 1
```

<a id="sym-1366374"></a>

## FAnimationCompression_PerTrackUtils::GetByteSizesFromFormat

Source/Runtime/Engine/Public/AnimationCompression.h, строка 789 · function

```
void FAnimationCompression_PerTrackUtils::GetByteSizesFromFormat(int32 KeyFormat,int32 FormatFlags,int32 & BytesPerKey,int32 & FixedBytes)
```

AST · строки 789–800

```
791 Объявляет — int32 FixedComponentSize = 0;
792 Объявляет — int32 FixedComponentCount = 0;
793 Объявляет — int32 KeyComponentSize = 0;
794 Объявляет — int32 KeyComponentCount = 0;
796 Вызывает GetAllSizesFromFormat(KeyFormat, FormatFlags, /*OUT*/ KeyComponentCount, /*OUT*/ KeyComponentSize, /*OUT*/ FixedComponentCount, /*OUT*/ FixedComponentSize)
798 Записывает в BytesPerKey значение KeyComponentCount * KeyComponentSize
799 Записывает в FixedBytes значение FixedComponentCount * FixedComponentSize
```

<a id="sym-1366375"></a>

## FAnimationCompression_PerTrackUtils::DecomposeHeader

Source/Runtime/Engine/Public/AnimationCompression.h, строка 809 · function

```
void FAnimationCompression_PerTrackUtils::DecomposeHeader(int32 Header,int32 & KeyFormat,int32 & NumKeys,int32 & FormatFlags)
```

AST · строки 809–814

```
811 Записывает в NumKeys значение Header & 0x00FFFFFF
812 Записывает в FormatFlags значение (Header >> 24) & 0x0F
813 Записывает в KeyFormat значение (Header >> 28) & 0x0F
```

<a id="sym-1366376"></a>

## FAnimationCompression_PerTrackUtils::DecomposeHeader

Source/Runtime/Engine/Public/AnimationCompression.h, строка 827 · function

```
void FAnimationCompression_PerTrackUtils::DecomposeHeader(int32 Header,int32 & KeyFormat,int32 & NumKeys,int32 & FormatFlags,int32 & BytesPerKey,int32 & FixedBytes)
```

AST · строки 827–835

```
829 Записывает в NumKeys значение Header & 0x00FFFFFF
830 Записывает в FormatFlags значение (Header >> 24) & 0x0F
831 Записывает в KeyFormat значение (Header >> 28) & 0x0F
834 Вызывает GetByteSizesFromFormat(KeyFormat, FormatFlags, /*OUT*/ BytesPerKey, /*OUT*/ FixedBytes)
```

<a id="sym-1366377"></a>

## FAnimationCompression_PerTrackUtils::DecompressTranslation

Source/Runtime/Engine/Public/AnimationCompression.h, строка 839 · function

```
void FAnimationCompression_PerTrackUtils::DecompressTranslation(int32 Format,int32 FormatFlags,FVector3f & Out,const uint8 * RESTRICT TopOfStream,const uint8 * RESTRICT KeyData)
```

AST с фрагментами · строки 839–945

```
841 Если ( Format == ACF_Float96NoW )
844   Если ( (FormatFlags & 7) == 0 )
846     Записывает в Out значение bIsDataAligned ? *((FVector3f*)KeyData) : AnimationCompressionUtils::UnalignedRead<FVector3f>(KeyData)
849   Иначе
851     Объявляет — const float* RESTRICT TypedKeyData = (const float*)KeyData;
852     Если (FormatFlags & 1)
854       Записывает в Out.X значение bIsDataAligned ? *TypedKeyData++ : AnimationCompressionUtils::UnalignedRead<float>(TypedKeyData++)
856     Иначе
858       Записывает в Out.X значение 0.0f
861     Если (FormatFlags & 2)
863       Записывает в Out.Y значение bIsDataAligned ? *TypedKeyData++ : AnimationCompressionUtils::UnalignedRead<float>(TypedKeyData++)
865     Иначе
867       Записывает в Out.Y значение 0.0f
870     Если (FormatFlags & 4)
872       Записывает в Out.Z значение bIsDataAligned ? *TypedKeyData++ : AnimationCompressionUtils::UnalignedRead<float>(TypedKeyData++)
874     Иначе
876       Записывает в Out.Z значение 0.0f
880 Иначе
880   Если (Format == ACF_IntervalFixed32NoW)
882     Объявляет — const float* RESTRICT SourceBounds = (float*)TopOfStream;
884     Объявляет — float Mins[3] = {0.0f, 0.0f, 0.0f};
885     Объявляет — float Ranges[3] = {0.0f, 0.0f, 0.0f};
887     Если (FormatFlags & 1)
889       Записывает в Mins[0] значение *SourceBounds++
890       Записывает в Ranges[0] значение *SourceBounds++
892     Если (FormatFlags & 2)
894       Записывает в Mins[1] значение *SourceBounds++
895       Записывает в Ranges[1] значение *SourceBounds++
897     Если (FormatFlags & 4)
899       Записывает в Mins[2] значение *SourceBounds++
900       Записывает в Ranges[2] значение *SourceBounds++
903     Записывает в Out значение FVectorIntervalFixed32NoW::ToVector<bIsDataAligned>(Mins, Ranges, (const uint32*)KeyData)
905   Иначе
905     Если (Format == ACF_Fixed48NoW)
907       Объявляет — const uint16* RESTRICT TypedKeyData = (const uint16*)KeyData;
908       Если (FormatFlags & 1)
910         Записывает в Out.X значение FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(*TypedKeyData++)
912       Иначе
914         Записывает в Out.X значение 0.0f
917       Если (FormatFlags & 2)
919         Записывает в Out.Y значение FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(*TypedKeyData++)
921       Иначе
923         Записывает в Out.Y значение 0.0f
926       Если (FormatFlags & 4)
928         Записывает в Out.Z значение FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(*TypedKeyData++)
930       Иначе
932         Записывает в Out.Z значение 0.0f
935     Иначе
935       Если ( Format == ACF_Identity )
937         Записывает в Out значение FVector3f::ZeroVector
939       Иначе
941         Вызывает UE_LOGF(LogAnimation, Fatal, "%i: unknown or unsupported animation compression format", (int32)Format )
943         Записывает в Out значение FVector3f::ZeroVector
```

<a id="sym-1366378"></a>

## FAnimationCompression_PerTrackUtils::DecompressRotation

Source/Runtime/Engine/Public/AnimationCompression.h, строка 949 · function

```
void FAnimationCompression_PerTrackUtils::DecompressRotation(int32 Format,int32 FormatFlags,FQuat4f & Out,const uint8 * RESTRICT TopOfStream,const uint8 * RESTRICT KeyData)
```

AST с фрагментами · строки 949–1018

```
951 Если (Format == ACF_Fixed48NoW)
953   Объявляет — const uint16* RESTRICT TypedKeyData = (const uint16*)KeyData;
955   Объявляет — const float Xa = (FormatFlags & 1) ? (float)(bIsDataAligned ? (*TypedKeyData++) : AnimationCompressionUtils::UnalignedRead<uint16>(TypedKeyData++)) : 32767.0f;
956   Объявляет — const float Ya = (FormatFlags & 2) ? (float)(bIsDataAligned ? (*TypedKeyData++) : AnimationCompressionUtils::UnalignedRead<uint16>(TypedKeyData++)) : 32767.0f;
957   Объявляет — const float Za = (FormatFlags & 4) ? (float)(bIsDataAligned ? (*TypedKeyData++) : AnimationCompressionUtils::UnalignedRead<uint16>(TypedKeyData++)) : 32767.0f;
959   Объявляет — const float X = (Xa - 32767.0f) * 3.0518509475997192297128208258309e-5f;
960   Объявляет — const float XX = X*X;
961   Объявляет — const float Y = (Ya - 32767.0f) * 3.0518509475997192297128208258309e-5f;
962   Объявляет — const float YY = Y*Y;
963   Объявляет — const float Z = (Za - 32767.0f) * 3.0518509475997192297128208258309e-5f;
964   Объявляет — const float ZZ = Z*Z;
966   Объявляет — const float WSquared = 1.0f - XX - YY - ZZ;
968   Объявляет — const float W = FMath::FloatSelect(WSquared, FMath::Sqrt(WSquared), 0.0f);
970   Записывает в Out значение FQuat4f(X, Y, Z, W)
972 Иначе
972   Если (Format == ACF_Float96NoW)
974     Записывает в Out значение FQuatFloat96NoW::ToQuat<bIsDataAligned>((const float*)KeyData)
976   Иначе
976     Если ( Format == ACF_IntervalFixed32NoW )
978       Объявляет — const float* RESTRICT SourceBounds = (float*)TopOfStream;
980       Объявляет — float Mins[3] = {0.0f, 0.0f, 0.0f};
981       Объявляет — float Ranges[3] = {0.0f, 0.0f, 0.0f};
983       Если (FormatFlags & 1)
985         Записывает в Mins[0] значение *SourceBounds++
986         Записывает в Ranges[0] значение *SourceBounds++
988       Если (FormatFlags & 2)
990         Записывает в Mins[1] значение *SourceBounds++
991         Записывает в Ranges[1] значение *SourceBounds++
993       Если (FormatFlags & 4)
995         Записывает в Mins[2] значение *SourceBounds++
996         Записывает в Ranges[2] значение *SourceBounds++
999       Записывает в Out значение FQuatIntervalFixed32NoW::ToQuat<bIsDataAligned>(Mins, Ranges, (const uint32*)KeyData)
1001     Иначе
1001       Если ( Format == ACF_Float32NoW )
1003         Записывает в Out значение FQuatFloat32NoW::ToQuat<bIsDataAligned>((const uint32*)KeyData)
1005       Иначе
1005         Если (Format == ACF_Fixed32NoW)
1007           Записывает в Out значение FQuatFixed32NoW::ToQuat<bIsDataAligned>((const uint32*)KeyData)
1009         Иначе
1009           Если ( Format == ACF_Identity )
1011             Записывает в Out значение FQuat4f::Identity
1013           Иначе
1015             Вызывает UE_LOGF(LogAnimation, Fatal, "%i: unknown or unsupported animation compression format", (int32)Format )
1016             Записывает в Out значение FQuat4f::Identity
```

<a id="sym-1366379"></a>

## FAnimationCompression_PerTrackUtils::DecompressScale

Source/Runtime/Engine/Public/AnimationCompression.h, строка 1022 · function

```
void FAnimationCompression_PerTrackUtils::DecompressScale(int32 Format,int32 FormatFlags,FVector3f & Out,const uint8 * RESTRICT TopOfStream,const uint8 * RESTRICT KeyData)
```

AST с фрагментами · строки 1022–1128

```
1024 Если ( Format == ACF_Float96NoW )
1027   Если ( (FormatFlags & 7) == 0 )
1029     Записывает в Out значение bIsDataAligned ? *((FVector3f*)KeyData) : AnimationCompressionUtils::UnalignedRead<FVector3f>(KeyData)
1032   Иначе
1034     Объявляет — const float* RESTRICT TypedKeyData = (const float*)KeyData;
1035     Если (FormatFlags & 1)
1037       Записывает в Out.X значение bIsDataAligned ? *TypedKeyData++ : AnimationCompressionUtils::UnalignedRead<float>(TypedKeyData++)
1039     Иначе
1041       Записывает в Out.X значение 0.0f
1044     Если (FormatFlags & 2)
1046       Записывает в Out.Y значение bIsDataAligned ? *TypedKeyData++ : AnimationCompressionUtils::UnalignedRead<float>(TypedKeyData++)
1048     Иначе
1050       Записывает в Out.Y значение 0.0f
1053     Если (FormatFlags & 4)
1055       Записывает в Out.Z значение bIsDataAligned ? *TypedKeyData++ : AnimationCompressionUtils::UnalignedRead<float>(TypedKeyData++)
1057     Иначе
1059       Записывает в Out.Z значение 0.0f
1063 Иначе
1063   Если (Format == ACF_IntervalFixed32NoW)
1065     Объявляет — const float* RESTRICT SourceBounds = (float*)TopOfStream;
1067     Объявляет — float Mins[3] = {0.0f, 0.0f, 0.0f};
1068     Объявляет — float Ranges[3] = {0.0f, 0.0f, 0.0f};
1070     Если (FormatFlags & 1)
1072       Записывает в Mins[0] значение *SourceBounds++
1073       Записывает в Ranges[0] значение *SourceBounds++
1075     Если (FormatFlags & 2)
1077       Записывает в Mins[1] значение *SourceBounds++
1078       Записывает в Ranges[1] значение *SourceBounds++
1080     Если (FormatFlags & 4)
1082       Записывает в Mins[2] значение *SourceBounds++
1083       Записывает в Ranges[2] значение *SourceBounds++
1086     Записывает в Out значение FVectorIntervalFixed32NoW::ToVector<bIsDataAligned>(Mins, Ranges, (const uint32*)KeyData)
1088   Иначе
1088     Если (Format == ACF_Fixed48NoW)
1090       Объявляет — const uint16* RESTRICT TypedKeyData = (const uint16*)KeyData;
1091       Если (FormatFlags & 1)
1093         Записывает в Out.X значение FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(*TypedKeyData++)
1095       Иначе
1097         Записывает в Out.X значение 0.0f
1100       Если (FormatFlags & 2)
1102         Записывает в Out.Y значение FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(*TypedKeyData++)
1104       Иначе
1106         Записывает в Out.Y значение 0.0f
1109       Если (FormatFlags & 4)
1111         Записывает в Out.Z значение FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(*TypedKeyData++)
1113       Иначе
1115         Записывает в Out.Z значение 0.0f
1118     Иначе
1118       Если ( Format == ACF_Identity )
1120         Записывает в Out значение FVector3f::ZeroVector
1122       Иначе
1124         Вызывает UE_LOGF(LogAnimation, Fatal, "%i: unknown or unsupported animation compression format", (int32)Format )
1126         Записывает в Out значение FVector3f::ZeroVector
```

<a id="sym-1366380"></a>

## FAnimationCompression_PerTrackUtils::DecompressFixed16

Source/Runtime/Engine/Public/AnimationCompression.h, строка 1132 · function

```
float FAnimationCompression_PerTrackUtils::DecompressFixed16(uint16 Value)
```

Границы Ctags · строки 1132–1135

```
1134 Возвращает ((int32)Value - 32767) * 3.0518509475997192297128208258309e-5f
```

<a id="sym-1366381"></a>

## BlendTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 48 · prototype

```
void BlendTransform(const FTransform & Source,FTransform & Dest,const float BlendWeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1366382"></a>

## BlendTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 51 · function

```
void BlendTransform(const FTransform & Source,FTransform & Dest,const float BlendWeight)
```

AST · строки 51–55

```
53 Объявляет — const ScalarRegister VBlendWeight(BlendWeight);
54 Записывает в Dest значение Source * VBlendWeight
```

<a id="sym-1366383"></a>

## BlendTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 58 · function

```
void BlendTransform(const FTransform & Source,FTransform & Dest,const float BlendWeight)
```

AST · строки 58–62

```
60 Объявляет — const ScalarRegister VBlendWeight(BlendWeight);
61 Вызывает Dest.AccumulateWithShortestRotation(Source, VBlendWeight)
```

<a id="sym-1366384"></a>

## BlendCurves

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 64 · prototype

```
void BlendCurves(const TArrayView<const FBlendedCurve> SourceCurves,const TArrayView<const float> SourceWeights,FBlendedCurve & OutCurve)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315461)

<a id="sym-1366385"></a>

## BlendCurves

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 65 · prototype

```
void BlendCurves(const TArrayView<const FBlendedCurve * const> SourceCurves,const TArrayView<const float> SourceWeights,FBlendedCurve & OutCurve)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315460)

<a id="sym-1366386"></a>

## BlendCurves

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 66 · prototype

```
void BlendCurves(const TArrayView<const FBlendedCurve * const> SourceCurves,const TArrayView<const float> SourceWeights,FBlendedCurve & OutCurve,ECurveBlendOption::Type BlendOption)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315462)

<a id="sym-1366387"></a>

## IInterpolationIndexProvider::~IInterpolationIndexProvider

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 76 · prototype

```
IInterpolationIndexProvider::~IInterpolationIndexProvider()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366388"></a>

## IInterpolationIndexProvider::FPerBoneInterpolationData::~FPerBoneInterpolationData

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 80 · prototype

```
IInterpolationIndexProvider::FPerBoneInterpolationData::~FPerBoneInterpolationData()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366389"></a>

## IInterpolationIndexProvider::GetPerBoneInterpolationData

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 85 · function

```
TSharedPtr<FPerBoneInterpolationData> IInterpolationIndexProvider::GetPerBoneInterpolationData(const USkeleton * Skeleton) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 85–85

```
85 Возвращает nullptr
```

<a id="sym-1366390"></a>

## IInterpolationIndexProvider::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 88 · prototype

```
int32 IInterpolationIndexProvider::GetPerBoneInterpolationIndex(int32 BoneIndex,const FBoneContainer & RequiredBones,const FPerBoneInterpolationData * Data) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315561)

<a id="sym-1366391"></a>

## IInterpolationIndexProvider::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 94 · prototype

```
int32 IInterpolationIndexProvider::GetPerBoneInterpolationIndex(const FCompactPoseBoneIndex & InCompactPoseBoneIndex,const FBoneContainer & RequiredBones,const FPerBoneInterpolationData * Data) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366392"></a>

## IInterpolationIndexProvider::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 99 · prototype

```
int32 IInterpolationIndexProvider::GetPerBoneInterpolationIndex(const FSkeletonPoseBoneIndex InSkeletonBoneIndex,const USkeleton * TargetSkeleton,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366393"></a>

## FAnimationRuntimeRetargetBoneTransformContext::FAnimationRuntimeRetargetBoneTransformContext

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 110 · function

```
FAnimationRuntimeRetargetBoneTransformContext::FAnimationRuntimeRetargetBoneTransformContext()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1366394"></a>

## FAnimationRuntimeRetargetBoneTransformContext::~FAnimationRuntimeRetargetBoneTransformContext

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 111 · function

```
FAnimationRuntimeRetargetBoneTransformContext::~FAnimationRuntimeRetargetBoneTransformContext()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1366395"></a>

## FAnimationRuntimeRetargetBoneTransformContext::GetSkeleton

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 114 · prototype

```
const USkeleton * FAnimationRuntimeRetargetBoneTransformContext::GetSkeleton(bool bEvenIfUnreachable=false) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366396"></a>

## FAnimationRuntimeRetargetBoneTransformContext::GetSkeletonBoneIndex

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 120 · prototype

```
int32 FAnimationRuntimeRetargetBoneTransformContext::GetSkeletonBoneIndex(const int32 & InContextBoneIndex) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366397"></a>

## FAnimationRuntimeRetargetBoneTransformContext::GetNumBonesInContext

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 125 · prototype

```
int32 FAnimationRuntimeRetargetBoneTransformContext::GetNumBonesInContext() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366398"></a>

## FAnimationRuntimeRetargetBoneTransformContext::IsRetargetingDisabled

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 130 · prototype

```
bool FAnimationRuntimeRetargetBoneTransformContext::IsRetargetingDisabled() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366399"></a>

## FAnimationRuntimeRetargetBoneTransformContext::GetRefPoseTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 136 · prototype

```
const FTransform & FAnimationRuntimeRetargetBoneTransformContext::GetRefPoseTransform(const int32 & InContextBoneIndex) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366400"></a>

## FAnimationRuntimeRetargetBoneTransformContext::GetRetargetSourceCachedData

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 142 · prototype

```
const FRetargetSourceCachedData & FAnimationRuntimeRetargetBoneTransformContext::GetRetargetSourceCachedData(const FName & InSourceName,const FSkeletonRemapping & InRemapping,const TArray<FTransform> & InRetargetTransforms) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366401"></a>

## FBoneContainerRetargetBoneTransformContext::FBoneContainerRetargetBoneTransformContext

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 153 · function

```
FBoneContainerRetargetBoneTransformContext::FBoneContainerRetargetBoneTransformContext(const FBoneContainer & InBoneContainer)
```

AST · строки 153–156

```
154 Инициализирует — : BoneContainer(InBoneContainer)
155 Пустое тело функции.
```

<a id="sym-1366402"></a>

## FBoneContainerRetargetBoneTransformContext::GetSkeleton

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 158 · function

```
const USkeleton * FBoneContainerRetargetBoneTransformContext::GetSkeleton(bool bEvenIfUnreachable=false) const
```

Возвращает результат BoneContainer.GetSkeletonAsset с аргументами bEvenIfUnreachable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает BoneContainer.GetSkeletonAsset(bEvenIfUnreachable)
```

<a id="sym-1366403"></a>

## FBoneContainerRetargetBoneTransformContext::GetSkeletonBoneIndex

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 163 · function

```
int32 FBoneContainerRetargetBoneTransformContext::GetSkeletonBoneIndex(const int32 & InContextBoneIndex) const
```

AST · строки 163–166

```
165 Возвращает BoneContainer.GetSkeletonIndex(FCompactPoseBoneIndex(InContextBoneIndex))
```

<a id="sym-1366404"></a>

## FBoneContainerRetargetBoneTransformContext::GetNumBonesInContext

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 168 · function

```
int32 FBoneContainerRetargetBoneTransformContext::GetNumBonesInContext() const
```

Возвращает результат BoneContainer.GetCompactPoseNumBones без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает BoneContainer.GetCompactPoseNumBones()
```

<a id="sym-1366405"></a>

## FBoneContainerRetargetBoneTransformContext::IsRetargetingDisabled

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 173 · function

```
bool FBoneContainerRetargetBoneTransformContext::IsRetargetingDisabled() const
```

Возвращает результат BoneContainer.GetDisableRetargeting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает BoneContainer.GetDisableRetargeting()
```

<a id="sym-1366406"></a>

## FBoneContainerRetargetBoneTransformContext::GetRefPoseTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 178 · function

```
const FTransform & FBoneContainerRetargetBoneTransformContext::GetRefPoseTransform(const int32 & InContextBoneIndex) const
```

Границы Ctags · строки 178–181

```
180 Возвращает BoneContainer.GetRefPoseTransform(FCompactPoseBoneIndex(InContextBoneIndex))
```

<a id="sym-1366407"></a>

## FBoneContainerRetargetBoneTransformContext::GetRetargetSourceCachedData

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 183 · function

```
const FRetargetSourceCachedData & FBoneContainerRetargetBoneTransformContext::GetRetargetSourceCachedData(const FName & InSourceName,const FSkeletonRemapping & InRemapping,const TArray<FTransform> & InRetargetTransforms) const
```

Возвращает результат BoneContainer.GetRetargetSourceCachedData с аргументами InSourceName, InRemapping, InRetargetTransforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183–186

```
185 Возвращает BoneContainer.GetRetargetSourceCachedData(InSourceName, InRemapping, InRetargetTransforms)
```

<a id="sym-1366408"></a>

## FAnimationRuntime::NormalizeRotations

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 198 · prototype

```
void FAnimationRuntime::NormalizeRotations(const FBoneContainer & RequiredBones,FTransformArrayA2 & Atoms)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315452)

<a id="sym-1366409"></a>

## FAnimationRuntime::NormalizeRotations

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 199 · prototype

```
void FAnimationRuntime::NormalizeRotations(FTransformArrayA2 & Atoms)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315453)

<a id="sym-1366410"></a>

## FAnimationRuntime::InitializeTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 201 · prototype

```
void FAnimationRuntime::InitializeTransform(const FBoneContainer & RequiredBones,FTransformArrayA2 & Atoms)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315454)

<a id="sym-1366411"></a>

## FAnimationRuntime::ContainsNaN

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 203 · prototype

```
bool FAnimationRuntime::ContainsNaN(TArray<FBoneIndexType> & RequiredBoneIndices,FA2Pose & Pose)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315537)

<a id="sym-1366412"></a>

## FAnimationRuntime::BlendPosesTogether

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 216 · prototype

```
void FAnimationRuntime::BlendPosesTogether(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const float> SourceWeights,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315463)

Комментарий исходника

```
Blends together a set of poses, each with a given weight.
This function is lightweight, it does not cull out nearly zero weights or check to make sure weights sum to 1.0, the caller should take care of that if needed.

The blend is done by taking a weighted sum of each atom, and re-normalizing the quaternion part at the end, not using SLERP.
This allows n-way blends, and makes the code much faster, though the angular velocity will not be constant across the blend.

@param	ResultPose		Output pose of relative bone transforms.
```

<a id="sym-1366413"></a>

## FAnimationRuntime::BlendPosesTogether

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 223 · prototype

```
void FAnimationRuntime::BlendPosesTogether(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,TArrayView<const float> SourceWeights,FAnimationPoseData & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315464)

<a id="sym-1366414"></a>

## FAnimationRuntime::BlendPosesTogether

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 242 · prototype

```
void FAnimationRuntime::BlendPosesTogether(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const float> SourceWeights,TArrayView<const int32> SourceWeightsIndices,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315465)

Комментарий исходника

```
Blends together a set of poses, each with a given weight.
This function is lightweight, it does not cull out nearly zero weights or check to make sure weights sum to 1.0, the caller should take care of that if needed.

The blend is done by taking a weighted sum of each atom, and re-normalizing the quaternion part at the end, not using SLERP.
This allows n-way blends, and makes the code much faster, though the angular velocity will not be constant across the blend.

SourceWeightsIndices is used to index SourceWeights, to prevent caller having to supply an ordered weights array 

@param	ResultPose		Output pose of relative bone transforms.
```

<a id="sym-1366415"></a>

## FAnimationRuntime::BlendPosesTogether

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 250 · prototype

```
void FAnimationRuntime::BlendPosesTogether(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,TArrayView<const float> SourceWeights,TArrayView<const int32> SourceWeightsIndices,FAnimationPoseData & OutPoseData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315466)

<a id="sym-1366416"></a>

## FAnimationRuntime::BlendPosesTogetherIndirect

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 269 · prototype

```
void FAnimationRuntime::BlendPosesTogetherIndirect(TArrayView<const FCompactPose * const> SourcePoses,TArrayView<const FBlendedCurve * const> SourceCurves,TArrayView<const float> SourceWeights,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

Комментарий исходника

```
Blends together a set of poses, each with a given weight.
This function is lightweight, it does not cull out nearly zero weights or check to make sure weights sum to 1.0, the caller should take care of that if needed.

The blend is done by taking a weighted sum of each atom, and re-normalizing the quaternion part at the end, not using SLERP.
This allows n-way blends, and makes the code much faster, though the angular velocity will not be constant across the blend.

@param	ResultPose		Output pose of relative bone transforms.
```

<a id="sym-1366417"></a>

## FAnimationRuntime::BlendPosesTogetherIndirect

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 276 · prototype

```
void FAnimationRuntime::BlendPosesTogetherIndirect(TArrayView<const FCompactPose * const> SourcePoses,TArrayView<const FBlendedCurve * const> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer * const> SourceAttributes,TArrayView<const float> SourceWeights,FAnimationPoseData & OutPoseData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315468)

<a id="sym-1366418"></a>

## FAnimationRuntime::BlendTwoPosesTogether

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 292 · prototype

```
void FAnimationRuntime::BlendTwoPosesTogether(const FCompactPose & SourcePose1,const FCompactPose & SourcePose2,const FBlendedCurve & SourceCurve1,const FBlendedCurve & SourceCurve2,const float WeightOfPose1,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315469)

Комментарий исходника

```
Blends together two poses.
This function is lightweight

The blend is done by taking a weighted sum of each atom, and re-normalizing the quaternion part at the end, not using SLERP.

@param	ResultPose		Output pose of relative bone transforms.
```

<a id="sym-1366419"></a>

## FAnimationRuntime::BlendTwoPosesTogether

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 301 · prototype

```
void FAnimationRuntime::BlendTwoPosesTogether(const FAnimationPoseData & SourcePoseOneData,const FAnimationPoseData & SourcePoseTwoData,const float WeightOfPoseOne,FAnimationPoseData & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315470)

<a id="sym-1366420"></a>

## FAnimationRuntime::BlendTwoPosesTogetherInPlace

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 312 · prototype

```
void FAnimationRuntime::BlendTwoPosesTogetherInPlace(FAnimationPoseData & InOutPoseOneData,const FAnimationPoseData & SourcePoseTwoData,const float WeightOfPoseOne)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315471)

Комментарий исходника

```
Blends two poses together where the first pose is already in the output buffer (in-place).
The first pose is scaled by WeightOfPoseOne, then the second pose is accumulated with (1 - WeightOfPoseOne).
This avoids one pose allocation compared to BlendTwoPosesTogether.
```

<a id="sym-1366421"></a>

## FAnimationRuntime::BlendTwoPosesTogetherPerBone

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 326 · prototype

```
void FAnimationRuntime::BlendTwoPosesTogetherPerBone(const FCompactPose & SourcePose1,const FCompactPose & SourcePose2,const FBlendedCurve & SourceCurve1,const FBlendedCurve & SourceCurve2,const TArray<float> & WeightsOfSource2,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315473)

Комментарий исходника

```
Blends together a set of poses, each with a given weight.
This function is for BlendSpace per bone blending. BlendSampleDataCache contains the weight information

This blends in local space

@param	ResultPose		Output pose of relative bone transforms.
```

<a id="sym-1366422"></a>

## FAnimationRuntime::BlendTwoPosesTogetherPerBone

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 335 · prototype

```
void FAnimationRuntime::BlendTwoPosesTogetherPerBone(const FAnimationPoseData & SourcePoseOneData,const FAnimationPoseData & SourcePoseTwoData,const TArray<float> & WeightsOfSource2,FAnimationPoseData & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315474)

<a id="sym-1366423"></a>

## FAnimationRuntime::BlendTwoPosesTogetherPerBone

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 341 · prototype

```
void FAnimationRuntime::BlendTwoPosesTogetherPerBone(const FCompactPose & SourcePoseOneData,const FCompactPose & SourcePoseTwoData,const TArray<float> & WeightsOfSource2,FCompactPose & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315472)

<a id="sym-1366424"></a>

## FAnimationRuntime::BlendPosesTogetherPerBone

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 356 · prototype

```
void FAnimationRuntime::BlendPosesTogetherPerBone(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,const IInterpolationIndexProvider * InterpolationIndexProvider,TArrayView<const FBlendSampleData> BlendSampleDataCache,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315477)

Комментарий исходника

```
Blends together a set of poses, each with a given weight.
This function is for BlendSpace per bone blending. BlendSampleDataCache contains the weight information

This blends in local space

@param	ResultPose		Output pose of relative bone transforms.
```

<a id="sym-1366425"></a>

## FAnimationRuntime::BlendPosesTogetherPerBone

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 364 · prototype

```
void FAnimationRuntime::BlendPosesTogetherPerBone(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,const IInterpolationIndexProvider * InterpolationIndexProvider,TArrayView<const FBlendSampleData> BlendSampleDataCache,FAnimationPoseData & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315478)

<a id="sym-1366426"></a>

## FAnimationRuntime::BlendPosesTogetherPerBoneRemapped

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 372 · prototype

```
void FAnimationRuntime::BlendPosesTogetherPerBoneRemapped(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,const IInterpolationIndexProvider * InterpolationIndexProvider,TArrayView<const FBlendSampleData> BlendSampleDataCache,TArrayView<const int32> BlendSampleDataCacheIndices,const FSkeletonRemapping & SkeletonRemapping,FAnimationPoseData & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315481)

<a id="sym-1366427"></a>

## FAnimationRuntime::BlendPosesTogetherPerBone

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 393 · prototype

```
void FAnimationRuntime::BlendPosesTogetherPerBone(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,const IInterpolationIndexProvider * InterpolationIndexProvider,TArrayView<const FBlendSampleData> BlendSampleDataCache,TArrayView<const int32> BlendSampleDataCacheIndices,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315479)

Комментарий исходника

```
Blends together a set of poses, each with a given weight.
This function is for BlendSpace per bone blending. BlendSampleDataCache contains the weight information 
and is indexed using BlendSampleDataCacheIndices, to prevent caller having to supply an ordered array 

This blends in local space

@param	ResultPose		Output pose of relative bone transforms.
```

<a id="sym-1366428"></a>

## FAnimationRuntime::BlendPosesTogetherPerBone

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 402 · prototype

```
void FAnimationRuntime::BlendPosesTogetherPerBone(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,const IInterpolationIndexProvider * InterpolationIndexProvider,TArrayView<const FBlendSampleData> BlendSampleDataCache,TArrayView<const int32> BlendSampleDataCacheIndices,FAnimationPoseData & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315480)

<a id="sym-1366429"></a>

## FAnimationRuntime::BlendPosesTogetherPerBoneInMeshSpace

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 423 · prototype

```
void FAnimationRuntime::BlendPosesTogetherPerBoneInMeshSpace(TArrayView<FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,const UBlendSpace * BlendSpace,TArrayView<const FBlendSampleData> BlendSampleDataCache,FCompactPose & OutResultPose,FBlendedCurve & OutResultCurve)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315482)

Комментарий исходника

```
Blends together a set of local space (not mesh space) poses, each with a given weight.
This function is for BlendSpace per bone blending. BlendSampleDataCache contains the
weight information

This blends the rotations in mesh space, so is performance intensive as it requires a
conversion from joint rotations into mesh space, then the blend, then a conversion back.

@param OutResultPose Output blended pose of relative bone transforms.
@param OutResultCurve Output blended curves
```

<a id="sym-1366430"></a>

## FAnimationRuntime::BlendPosesTogetherPerBoneInMeshSpace

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 441 · prototype

```
void FAnimationRuntime::BlendPosesTogetherPerBoneInMeshSpace(TArrayView<FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,const UBlendSpace * BlendSpace,TArrayView<const FBlendSampleData> BlendSampleDataCache,FAnimationPoseData & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315483)

Комментарий исходника

```
Blends together a set of local space (not mesh space) poses, each with a given weight.
This function is for BlendSpace per bone blending. BlendSampleDataCache contains the 
weight information

This blends the rotations in mesh space, so is performance intensive as it requires a 
conversion from joint rotations into mesh space, then the blend, then a conversion back.

@param OutAnimationPoseData Output pose, curves and attributes.
```

<a id="sym-1366431"></a>

## FAnimationRuntime::BlendPosesPerBoneFilter

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 471 · prototype

```
void FAnimationRuntime::BlendPosesPerBoneFilter(FCompactPose & BasePose,const TConstArrayView<FCompactPose> BlendPoses,FBlendedCurve & BaseCurve,const TConstArrayView<FBlendedCurve> BlendedCurves,UE::Anim::FStackAttributeContainer & BaseAttributes,const TArrayView<UE::Anim::FStackAttributeContainer> BlendAttributes,FAnimationPoseData & OutAnimationPoseData,const TArrayView<FPerBoneBlendWeight> BoneBlendWeights,EBlendPosesPerBoneFilterFlags BlendFlags,enum ECurveBlendOption::Type CurveBlendOption)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315521)

Комментарий исходника

```
Blend Poses per bone weights : The BasePoses + BlendPoses(SourceIndex) * Blend Weights(BoneIndex)
Please note BlendWeights are array, so you can define per bone base
This supports multi per bone blending, but only one pose as blend at a time per track
PerBoneBlendWeights.Num() == Atoms.Num()

@note : This optionally blends rotation and/or scale in mesh space. Translation is always in local space.

I had multiple debates about having PerBoneBlendWeights array(for memory reasons),
but it so much simplifies multiple purpose for this function instead of searching bonenames or
having multiple bone names with multiple weights, and filtering through which one is correct one
I assume all those things should be determined before coming here and this only cares about weights
```

<a id="sym-1366432"></a>

## FAnimationRuntime::UpdateDesiredBoneWeight

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 483 · prototype

```
void FAnimationRuntime::UpdateDesiredBoneWeight(const TArrayView<FPerBoneBlendWeight> SrcBoneBlendWeights,TArrayView<FPerBoneBlendWeight> TargetBoneBlendWeights,const TArrayView<float> BlendWeights)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315519)

<a id="sym-1366433"></a>

## FAnimationRuntime::CreateMaskWeights

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 494 · prototype

```
void FAnimationRuntime::CreateMaskWeights(TArray<FPerBoneBlendWeight> & BoneBlendWeights,const TArray<FInputBlendPose> & BlendFilters,const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315528)

Комментарий исходника

```
Create Mask Weight for skeleton joints, not per mesh or per required bones
 You'll have to filter properly with correct mesh joint or required bones
 The depth should not change based on LOD or mesh or skeleton
They still should contain same depth
```

<a id="sym-1366434"></a>

## FAnimationRuntime::CreateMaskWeights

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 503 · prototype

```
void FAnimationRuntime::CreateMaskWeights(TArray<FPerBoneBlendWeight> & BoneBlendWeights,const TArray<class UBlendProfile * > & BlendMasks,const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315529)

Комментарий исходника

```
Create Mask Weight for skeleton joints, not per mesh or per required bones
 Individual alphas are read from a BlendProfile using a BlendMask mode
```

<a id="sym-1366435"></a>

## FAnimationRuntime::CombineWithAdditiveAnimations

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 508 · prototype

```
void FAnimationRuntime::CombineWithAdditiveAnimations(int32 NumAdditivePoses,const FTransformArrayA2 ** SourceAdditivePoses,const float * SourceAdditiveWeights,const FBoneContainer & RequiredBones,FTransformArrayA2 & Atoms)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315489)

<a id="sym-1366436"></a>

## FAnimationRuntime::GetComponentSpaceRefPose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 516 · prototype

```
FTransform FAnimationRuntime::GetComponentSpaceRefPose(const FCompactPoseBoneIndex & CompactPoseBoneIndex,const FBoneContainer & BoneContainer)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315514)

Комментарий исходника

```
Get Reference Component Space Transform
```

<a id="sym-1366437"></a>

## FAnimationRuntime::FillWithRefPose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 519 · prototype

```
void FAnimationRuntime::FillWithRefPose(TArray<FTransform> & OutAtoms,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315515)

Комментарий исходника

```
Fill ref pose *
```

<a id="sym-1366438"></a>

## FAnimationRuntime::ConvertPoseToMeshSpace

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 522 · prototype

```
void FAnimationRuntime::ConvertPoseToMeshSpace(const TArray<FTransform> & LocalTransforms,TArray<FTransform> & MeshSpaceTransforms,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315516)

Комментарий исходника

```
Convert LocalTransforms into MeshSpaceTransforms over RequiredBones.
```

<a id="sym-1366439"></a>

## FAnimationRuntime::ConvertPoseToAdditive

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 525 · prototype

```
void FAnimationRuntime::ConvertPoseToAdditive(FCompactPose & TargetPose,const FCompactPose & BasePose)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315491)

Комментарий исходника

```
Convert TargetPose into an AdditivePose, by doing TargetPose = TargetPose - BasePose
```

<a id="sym-1366440"></a>

## FAnimationRuntime::ConvertTransformToAdditive

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 528 · prototype

```
void FAnimationRuntime::ConvertTransformToAdditive(FTransform & TargetTrasnform,const FTransform & BaseTransform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315490)

Комментарий исходника

```
convert transform to additive
```

<a id="sym-1366441"></a>

## FAnimationRuntime::ConvertPoseToMeshRotation

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 531 · prototype

```
void FAnimationRuntime::ConvertPoseToMeshRotation(FCompactPose & LocalPose)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315492)

Комментарий исходника

```
Convert LocalPose into MeshSpaceRotations. Rotations are NOT normalized.
```

<a id="sym-1366442"></a>

## FAnimationRuntime::ConvertMeshRotationPoseToLocalSpace

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 534 · prototype

```
void FAnimationRuntime::ConvertMeshRotationPoseToLocalSpace(FCompactPose & Pose)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315493)

Комментарий исходника

```
Convert a MeshSpaceRotation pose to Local Space. Rotations are NOT normalized.
```

<a id="sym-1366443"></a>

## FAnimationRuntime::AccumulateAdditivePose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 538 · prototype

```
void FAnimationRuntime::AccumulateAdditivePose(FCompactPose & BasePose,const FCompactPose & AdditivePose,FBlendedCurve & BaseCurve,const FBlendedCurve & AdditiveCurve,float Weight,enum EAdditiveAnimationType AdditiveType)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315494)

Комментарий исходника

```
Accumulate Additive Pose based on AdditiveType
```

<a id="sym-1366444"></a>

## FAnimationRuntime::AccumulateAdditivePose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 540 · prototype

```
void FAnimationRuntime::AccumulateAdditivePose(FAnimationPoseData & BaseAnimationPoseData,const FAnimationPoseData & AdditiveAnimationPoseData,float Weight,enum EAdditiveAnimationType AdditiveType)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315500)

<a id="sym-1366445"></a>

## FAnimationRuntime::AccumulateLocalSpaceAdditivePoseInternal

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 544 · prototype

```
void FAnimationRuntime::AccumulateLocalSpaceAdditivePoseInternal(FCompactPose & BasePose,const FCompactPose & AdditivePose,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315501)

Комментарий исходника

```
Accumulates weighted AdditivePose to BasePose. Rotations are NOT normalized.
```

<a id="sym-1366446"></a>

## FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPoseInternal

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 547 · prototype

```
void FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPoseInternal(FCompactPose & BasePose,const FCompactPose & MeshSpaceRotationAdditive,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315502)

Комментарий исходника

```
Accumulate a MeshSpaceRotation Additive pose to a local pose. Rotations are NOT normalized
```

<a id="sym-1366447"></a>

## FAnimationRuntime::AccumulateRootSpaceAdditivePoseInternal

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 550 · prototype

```
void FAnimationRuntime::AccumulateRootSpaceAdditivePoseInternal(FCompactPose & BasePose,const FCompactPose & RootSpaceAdditivePose,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315503)

Комментарий исходника

```
Accumulate a RootSpaceRotation Additive pose to a local pose. Rotations are NOT normalized
```

<a id="sym-1366448"></a>

## FAnimationRuntime::AccumulateLocalSpaceAdditivePose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 556 · prototype

```
void FAnimationRuntime::AccumulateLocalSpaceAdditivePose(FCompactPose & BasePose,const FCompactPose & AdditivePose,FBlendedCurve & BaseCurve,const FBlendedCurve & AdditiveCurve,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315495)

Комментарий исходника

```
Accumulates weighted AdditivePose to BasePose. Rotations are NOT normalized.
```

<a id="sym-1366449"></a>

## FAnimationRuntime::AccumulateLocalSpaceAdditivePose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 558 · prototype

```
void FAnimationRuntime::AccumulateLocalSpaceAdditivePose(FAnimationPoseData & BaseAnimationPoseData,const FAnimationPoseData & AdditiveAnimationPoseData,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315496)

<a id="sym-1366450"></a>

## FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 562 · prototype

```
void FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose(FCompactPose & BasePose,const FCompactPose & MeshSpaceRotationAdditive,FBlendedCurve & BaseCurve,const FBlendedCurve & AdditiveCurve,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315497)

Комментарий исходника

```
Accumulate a MeshSpaceRotation Additive pose to a local pose. Rotations are NOT normalized
```

<a id="sym-1366451"></a>

## FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 564 · prototype

```
void FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose(FAnimationPoseData & BaseAnimationPoseData,const FAnimationPoseData & MeshSpaceRotationAdditiveAnimationPoseData,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315498)

<a id="sym-1366452"></a>

## FAnimationRuntime::AccumulateRootSpaceRotationAdditiveToLocalPose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 566 · prototype

```
void FAnimationRuntime::AccumulateRootSpaceRotationAdditiveToLocalPose(FAnimationPoseData & BaseAnimationPoseData,const FAnimationPoseData & MeshSpaceRotationAdditiveAnimationPoseData,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315499)

<a id="sym-1366453"></a>

## FAnimationRuntime::LerpPoses

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 569 · prototype

```
void FAnimationRuntime::LerpPoses(FCompactPose & PoseA,const FCompactPose & PoseB,FBlendedCurve & CurveA,const FBlendedCurve & CurveB,float Alpha)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315484)

Комментарий исходника

```
Lerp for FCompactPose. Stores results in PoseA. Performs PoseA = Lerp(PoseA, PoseB, Alpha);
```

<a id="sym-1366454"></a>

## FAnimationRuntime::LerpPosesPerBone

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 574 · prototype

```
void FAnimationRuntime::LerpPosesPerBone(FCompactPose & PoseA,const FCompactPose & PoseB,FBlendedCurve & CurveA,const FBlendedCurve & CurveB,float Alpha,const TArray<float> & PerBoneWeights)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315485)

Комментарий исходника

```
Lerp for FCompactPose. Stores results in PoseA. 
For each bone performs BoneA[i] = Lerp(BoneA[i], BoneB[i], Alpha * PerBoneWeights[i]);
```

<a id="sym-1366455"></a>

## FAnimationRuntime::LerpPosesWithBoneIndexList

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 579 · prototype

```
void FAnimationRuntime::LerpPosesWithBoneIndexList(FCompactPose & PoseA,const FCompactPose & PoseB,FBlendedCurve & CurveA,const FBlendedCurve & CurveB,float Alpha,const TArray<FCompactPoseBoneIndex> & BoneIndices)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315486)

Комментарий исходника

```
Lerp for FCompactPose. Stores results in PoseA. Performs PoseA = Lerp(PoseA, PoseB, Alpha);
on reduced set of bones defined in BoneIndices list.
```

<a id="sym-1366456"></a>

## FAnimationRuntime::LerpBoneTransforms

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 587 · prototype

```
void FAnimationRuntime::LerpBoneTransforms(TArray<FTransform> & A,const TArray<FTransform> & B,float Alpha,const TArray<FBoneIndexType> & RequiredBonesArray)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315487)

Комментарий исходника

```
Lerp for BoneTransforms. Stores results in A. Performs A = Lerp(A, B, Alpha);
@param A : In/Out transform array.
@param B : B In transform array.
@param Alpha : Alpha.
@param RequiredBonesArray : Array of bone indices.
```

<a id="sym-1366457"></a>

## FAnimationRuntime::BlendTransformsByWeight

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 595 · prototype

```
void FAnimationRuntime::BlendTransformsByWeight(FTransform & OutTransform,const TArray<FTransform> & Transforms,const TArray<float> & Weights)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315488)

Комментарий исходника

```
Blend Array of Transforms by weight

@param OutTransform : result
```

<a id="sym-1366458"></a>

## FAnimationRuntime::MirrorCurves

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 605 · prototype

```
void FAnimationRuntime::MirrorCurves(FBlendedCurve & Curves,const UMirrorDataTable & MirrorDataTable)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315504)

Комментарий исходника

```
Mirror (swap) curves with the specified MirrorDataTable.
Partial mirroring is supported,  and curves with two entries (Right->Left and Left->Right) will be swapped while 
curves with a single entry will be overwritten

@param	Curves			The Curves which are swapped
@param	MirrorDataTable	A UMirrorDataTable specifying which curves to swap
```

<a id="sym-1366459"></a>

## FAnimationRuntime::MirrorVector

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 613 · prototype

```
FVector FAnimationRuntime::MirrorVector(const FVector & V,EAxis::Type MirrorAxis)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315505)

Комментарий исходника

```
Mirror a vector across the specified mirror axis 
@param	V			The vector to mirror
@param	MirrorAxis	The axis to mirror across
@return				The vector mirrored across the specified axis
```

<a id="sym-1366460"></a>

## FAnimationRuntime::MirrorQuat

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 621 · prototype

```
FQuat FAnimationRuntime::MirrorQuat(const FQuat & Q,EAxis::Type MirrorAxis)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315506)

Комментарий исходника

```
Mirror a quaternion across the specified mirror axis 
@param	Q			The quaternion to mirror
@param	MirrorAxis	The axis to mirror across
@return				The quaternion mirrored across the specified axis
```

<a id="sym-1366461"></a>

## FAnimationRuntime::MirrorPose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 631 · prototype

```
void FAnimationRuntime::MirrorPose(FCompactPose & Pose,const UMirrorDataTable & MirrorDataTable)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315509)

Комментарий исходника

```
Mirror a pose with the specified MirrorDataTable.  
This method computes the required compact mirror pose and component space reference rotations each call
and should not be used for repeated calculations

@param	Pose			The pose which is mirrored in place
@param	MirrorDataTable	A UMirrorDataTable for the same Skeleton as the Pose
```

<a id="sym-1366462"></a>

## FAnimationRuntime::MirrorPose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 640 · prototype

```
void FAnimationRuntime::MirrorPose(FCompactPose & Pose,EAxis::Type MirrorAxis,const TArray<FCompactPoseBoneIndex> & CompactPoseMirrorBones,const TCustomBoneIndexArray<FQuat,FCompactPoseBoneIndex> & ComponentSpaceRefRotations)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315507)

Комментарий исходника

```
Mirror Pose using cached mirror bones and components space arrays.   

@param	Pose						The pose which is mirrored in place
@param	MirrorAxis					The axis that all bones are mirrored across 
@param	CompactPoseMirrorBones		Compact array of bone indices. Each index contains the bone to mirror or -1 to indicate mirroring should not apply to that bone.
@param	ComponentSpaceRefRotations	Compoenent space rotations of the reference pose for each bone.
```

<a id="sym-1366463"></a>

## FAnimationRuntime::AdvanceTime

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 648 · prototype

```
ETypeAdvanceAnim FAnimationRuntime::AdvanceTime(const bool bAllowLooping,const float MoveDelta,float & InOutTime,const float EndTime)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315510)

Комментарий исходника

```
Advance CurrentTime to CurrentTime + MoveDelta. 
It will handle wrapping if bAllowLooping is true

return ETypeAdvanceAnim type
```

<a id="sym-1366464"></a>

## FAnimationRuntime::TickBlendWeight

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 650 · prototype

```
void FAnimationRuntime::TickBlendWeight(float DeltaTime,float DesiredWeight,float & Weight,float & BlendTime)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315536)

<a id="sym-1366465"></a>

## FAnimationRuntime::ApplyWeightToTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 655 · prototype

```
void FAnimationRuntime::ApplyWeightToTransform(const FBoneContainer & RequiredBones,FTransformArrayA2 & Atoms,float Weight)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315511)

Комментарий исходника

```
Apply Weight to the Transform 
Atoms = Weight * Atoms at the end
```

<a id="sym-1366466"></a>

## FAnimationRuntime::GetKeyIndicesFromTime

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 665 · prototype

```
void FAnimationRuntime::GetKeyIndicesFromTime(int32 & OutKeyIndex1,int32 & OutKeyIndex2,float & OutAlpha,const double Time,const int32 NumKeys,const double SequenceLength,double FramesPerSecond=-1.0)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315512)

Комментарий исходника

```
Get Key Indices (start/end with alpha from start) with input parameter Time, NumKeys
from % from StartKeyIndex, meaning (CurrentKeyIndex(float)-StartKeyIndex)/(EndKeyIndex-StartKeyIndex)
by this Start-End, it will be between 0-(NumKeys-1), not number of Pos/Rot key tracks 
The FramesPerSecond parameter must be the sample rate of the animation data, for example 30.
If the FramesPerSecond parameter is set to 0 or negative, it will automatically calculate the FramesPerSecond based on the sequence length and number of frames.
The reason why you can provide a FramesPerSecond value is because this can be slightly more accurate than calculating it, in case super high precision is needed.
```

<a id="sym-1366467"></a>

## FAnimationRuntime::GetKeyIndicesFromTime

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 668 · prototype

```
void FAnimationRuntime::GetKeyIndicesFromTime(int32 & OutKeyIndex1,int32 & OutKeyIndex2,float & OutAlpha,const double Time,const FFrameRate & FrameRate,const int32 NumberOfKeys)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315513)

Комментарий исходника

```
Get KeyIndices using FFrameRate::AsFrameTime to calculate the keys and alpha value *
```

<a id="sym-1366468"></a>

## FAnimationRuntime::EnsureParentsPresent

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 675 · prototype

```
void FAnimationRuntime::EnsureParentsPresent(TArray<FBoneIndexType> & BoneIndices,const FReferenceSkeleton & RefSkeleton)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315517)

Комментарий исходника

```
Utility for taking an array of bone indices and ensuring that all parents are present 
(ie. all bones between those in the array and the root are present). 
Note that this must ensure the invariant that parent occur before children in BoneIndices.
```

<a id="sym-1366469"></a>

## FAnimationRuntime::ExcludeBonesWithNoParents

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 677 · prototype

```
void FAnimationRuntime::ExcludeBonesWithNoParents(const TArray<int32> & BoneIndices,const FReferenceSkeleton & RefSkeleton,TArray<int32> & FilteredRequiredBones)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315518)

<a id="sym-1366470"></a>

## FAnimationRuntime::ConvertCSTransformToBoneSpace

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 687 · prototype

```
void FAnimationRuntime::ConvertCSTransformToBoneSpace(const FTransform & ComponentTransform,FCSPose<FCompactPose> & MeshBases,FTransform & InOutCSBoneTM,FCompactPoseBoneIndex BoneIndex,EBoneControlSpace Space)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315530)

Комментарий исходника

```
Convert a ComponentSpace FTransform to specified bone space. 
@param	ComponentTransform	The transform of the component. Only used if Space == BCS_WorldSpace
@param	MeshBases			The pose to use when transforming
@param	InOutCSBoneTM		The component space transform to convert
@param	BoneIndex			The bone index of the transform
@param	Space				The space to convert the input transform into.
```

<a id="sym-1366471"></a>

## FAnimationRuntime::ConvertBoneSpaceTransformToCS

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 697 · prototype

```
void FAnimationRuntime::ConvertBoneSpaceTransformToCS(const FTransform & ComponentTransform,FCSPose<FCompactPose> & MeshBases,FTransform & InOutBoneSpaceTM,FCompactPoseBoneIndex BoneIndex,EBoneControlSpace Space)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315531)

Комментарий исходника

```
Convert a FTransform in a specified bone space to ComponentSpace.
@param	ComponentTransform	The transform of the component. Only used if Space == BCS_WorldSpace
@param	MeshBases			The pose to use when transforming
@param	InOutBoneSpaceTM	The bone transform to convert
@param	BoneIndex			The bone index of the transform
@param	Space				The space that the transform is in.
```

<a id="sym-1366472"></a>

## FAnimationRuntime::GetSpaceTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 700 · prototype

```
FTransform FAnimationRuntime::GetSpaceTransform(FA2Pose & Pose,int32 Index)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315532)

Комментарий исходника

```
FA2Pose/FA2CSPose Interfaces for template functions
```

<a id="sym-1366473"></a>

## FAnimationRuntime::GetSpaceTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 701 · prototype

```
FTransform FAnimationRuntime::GetSpaceTransform(FA2CSPose & Pose,int32 Index)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315533)

<a id="sym-1366474"></a>

## FAnimationRuntime::SetSpaceTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 702 · prototype

```
void FAnimationRuntime::SetSpaceTransform(FA2Pose & Pose,int32 Index,FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315534)

<a id="sym-1366475"></a>

## FAnimationRuntime::SetSpaceTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 703 · prototype

```
void FAnimationRuntime::SetSpaceTransform(FA2CSPose & Pose,int32 Index,FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315535)

<a id="sym-1366476"></a>

## FAnimationRuntime::GetComponentSpaceTransformRefPose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 705 · prototype

```
FTransform FAnimationRuntime::GetComponentSpaceTransformRefPose(const FReferenceSkeleton & RefSkeleton,int32 BoneIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315539)

Комментарий исходника

```
space bases
```

<a id="sym-1366477"></a>

## FAnimationRuntime::GetComponentSpaceTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 706 · prototype

```
FTransform FAnimationRuntime::GetComponentSpaceTransform(const FReferenceSkeleton & RefSkeleton,const TArrayView<const FTransform> & BoneSpaceTransforms,int32 BoneIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315538)

<a id="sym-1366478"></a>

## FAnimationRuntime::FillUpComponentSpaceTransforms

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 707 · prototype

```
void FAnimationRuntime::FillUpComponentSpaceTransforms(const FReferenceSkeleton & RefSkeleton,const TArrayView<const FTransform> & BoneSpaceTransforms,TArray<FTransform> & ComponentSpaceTransforms)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315541)

<a id="sym-1366479"></a>

## FAnimationRuntime::MakeSkeletonRefPoseFromMesh

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 708 · prototype

```
void FAnimationRuntime::MakeSkeletonRefPoseFromMesh(const USkeletalMesh * InMesh,const USkeleton * InSkeleton,TArray<FTransform> & OutBoneBuffer)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315542)

<a id="sym-1366480"></a>

## FAnimationRuntime::GetBoneTranslationRetargetingMode

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 723 · prototype

```
EBoneTranslationRetargetingMode::Type FAnimationRuntime::GetBoneTranslationRetargetingMode(const bool bUseSourceRetargetModes,const int32 SourceSkeletonBoneIndex,const int32 TargetSkeletonBoneIndex,const USkeleton * SourceSkeleton,const USkeleton * TargetSkeleton,const bool bDisableRetargeting)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315547)

Комментарий исходника

```
Get the translational retargeting mode for a given bone on the target skeleton when sampling a given source animation.
If bUseSourceRetargetModes is set to true, and SourceSkeletonBoneIndex is INDEX_NONE, then the target bone and target skeleton are used instead.
If bUseSourceRetargetModes is set to false, the SourceSkeleton and SourceSkeletonBoneIndex values are ignored and we get the retarget mode directly from the target skeleton using the target bone index.

@param	bUseSourceRetargetModes		Set to true when you wish to extract the retarget mode from the source skeleton instead of the target skeleton.
@param	SourceSkeletonBoneIndex		The skeleton bone index of the bone on the source skeleton to get the retarget mode from.
@param	TargetSkeletonBoneIndex		The target bone index of the bone on the target skeleton to get the retarget mode from.
@param	SourceSkeleton				A pointer to the skeleton of the source (the animation's skeleton for example).
@param	TargetSkeleton				A pointer to the target skeleton, which is the skeleton to apply transforms to.
@param	bDisableRetargeting			Is translational retargeting disabled?
@return	The retargeting mode for the specific bone.
```

<a id="sym-1366481"></a>

## FAnimationRuntime::GetComponentSpaceTransformWithCache

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 735 · prototype

```
const FTransform & FAnimationRuntime::GetComponentSpaceTransformWithCache(const FReferenceSkeleton & InRefSkeleton,const TArray<FTransform> & InBoneSpaceTransforms,int32 BoneIndex,TArray<FTransform> & CachedTransforms,TArray<bool> & CachedTransformReady)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315540)

Комментарий исходника

```
Calculate the component-space bone transform for the specified bone. This is similar to GetComponentSpaceTransform(), but uses a cached array of 
transforms to prevent re-calculations when requesting transforms for multiple bones with shared parents. This is only likely to be more efficient than
FillUpComponentSpaceTransforms if you only need a relatively small number of bone transforms.
@param	InRefSkeleton			The bone hierarchy
@param	InBoneSpaceTransforms	Bone-space transforms for all bones in the hierarchy
@param	BoneIndex				We calculate the component-space transform of this bone
@param	CachedTransforms		An array of transforms which holds the transforms of any bones whose transforms have been previously calculated. Should be initialized with CachedTransforms.SetNumUninitialized(BoneSpaceTransforms.Num()) before first use.
@param	CachedTransformReady	An array of flags indicating which bone transforms have been cached. Should be initialized with CachedTransformReady.SetNumZeroed(BoneSpaceTransforms.Num()) before first use.
```

<a id="sym-1366482"></a>

## FAnimationRuntime::FillUpComponentSpaceTransformsRefPose

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 738 · prototype

```
void FAnimationRuntime::FillUpComponentSpaceTransformsRefPose(const USkeleton * Skeleton,TArray<FTransform> & ComponentSpaceTransforms)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315543)

<a id="sym-1366483"></a>

## FAnimationRuntime::IsFullWeight

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 742 · function

```
bool FAnimationRuntime::IsFullWeight(float Weight)
```

Возвращает результат FAnimWeight::IsFullWeight с аргументами Weight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–742

```
742 Возвращает FAnimWeight::IsFullWeight(Weight)
```

<a id="sym-1366484"></a>

## FAnimationRuntime::HasWeight

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 743 · function

```
bool FAnimationRuntime::HasWeight(float Weight)
```

Возвращает результат FAnimWeight::IsRelevant с аргументами Weight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–743

```
743 Возвращает FAnimWeight::IsRelevant(Weight)
```

<a id="sym-1366485"></a>

## FAnimationRuntime::AppendActiveMorphTargets

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 748 · prototype

```
void FAnimationRuntime::AppendActiveMorphTargets(const USkeletalMesh * InSkeletalMesh,const TMap<FName,float> & InMorphCurveAnims,FMorphTargetWeightMap & InOutActiveMorphTargets,TArray<float> & InOutMorphTargetWeights)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315544)

Комментарий исходника

```
Combine CurveKeys (that reference morph targets by name) and ActiveAnims (that reference morphs by reference) into the ActiveMorphTargets array.
```

<a id="sym-1366486"></a>

## FAnimationRuntime::RetargetBoneTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 760 · prototype

```
void FAnimationRuntime::RetargetBoneTransform(const USkeleton * SourceSkeleton,const FName & RetargetSource,FTransform & BoneTransform,const int32 SkeletonBoneIndex,const FCompactPoseBoneIndex & BoneIndex,const FBoneContainer & RequiredBones,const bool bIsBakedAdditive)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315546)

Комментарий исходника

```
Retarget a single bone transform, to apply right after extraction.

@param	SourceSkeleton		Skeleton from which this is retargeting
@param	RetargetSource		Retarget Source for the retargeting
@param	BoneTransform		BoneTransform to read/write from
@param	SkeletonBoneIndex	Source Bone Index in SourceSkeleton
@param	BoneIndex			Target Bone Index in Bone Transform array
@param	RequiredBones		BoneContainer to which this is retargeting
```

<a id="sym-1366487"></a>

## FAnimationRuntime::RetargetBoneTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 761 · prototype

```
void FAnimationRuntime::RetargetBoneTransform(const USkeleton * SourceSkeleton,const FName & SourceName,const TArray<FTransform> & RetargetTransforms,FTransform & BoneTransform,const int32 SkeletonBoneIndex,const FCompactPoseBoneIndex & BoneIndex,const FBoneContainer & RequiredBones,const bool bIsBakedAdditive)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315548)

<a id="sym-1366488"></a>

## FAnimationRuntime::RetargetBoneTransform

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 762 · prototype

```
void FAnimationRuntime::RetargetBoneTransform(const USkeleton * SourceSkeleton,const FName & SourceName,const TArray<FTransform> & RetargetTransforms,FTransform & BoneTransform,const int32 SkeletonBoneIndex,const FCompactPoseBoneIndex & BoneIndex,const FAnimationRuntimeRetargetBoneTransformContext * InContext,const bool bIsBakedAdditive)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315549)

<a id="sym-1366489"></a>

## FAnimationRuntime::GetStringDistance

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 770 · prototype

```
int32 FAnimationRuntime::GetStringDistance(const FString & First,const FString & Second)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315545)

Комментарий исходника

```
Calculate distance how close two strings are. 
By close, it calculates how many operations to transform First to Second 
The return value is [0-MaxLengthString(First, Second)]
0 means it's identical, Max means it's completely different
```

<a id="sym-1366490"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/AnimationRuntime.h, строка 773 · prototype

```
ENUM_CLASS_FLAGS(FAnimationRuntime::EBlendPosesPerBoneFilterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1366491"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/AnimationUtils.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimNotify,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1366492"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/AnimationUtils.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimMontage,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1366493"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/AnimationUtils.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimMarkerSync,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1366494"></a>

## FAnimationUtils::BuildComponentSpaceTransform

Source/Runtime/Engine/Public/AnimationUtils.h, строка 61 · prototype

```
void FAnimationUtils::BuildComponentSpaceTransform(FTransform & OutTransform,int32 BoneIndex,const TArray<FTransform> & BoneSpaceTransforms,const TArray<FBoneData> & BoneData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315645)

Комментарий исходника

```
Builds the local-to-component matrix for the specified bone.
```

<a id="sym-1366495"></a>

## FAnimationUtils::BuildSkeletonMetaData

Source/Runtime/Engine/Public/AnimationUtils.h, строка 66 · prototype

```
void FAnimationUtils::BuildSkeletonMetaData(USkeleton * Skeleton,TArray<FBoneData> & OutBoneData)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315644)

<a id="sym-1366496"></a>

## FAnimationUtils::GetAnimTrackIndexForSkeletonBone

Source/Runtime/Engine/Public/AnimationUtils.h, строка 68 · prototype

```
int32 FAnimationUtils::GetAnimTrackIndexForSkeletonBone(const int32 InSkeletonBoneIndex,const TArray<FTrackToSkeletonMap> & TrackToSkelMap)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315646)

<a id="sym-1366497"></a>

## FAnimationUtils::ComputeCompressionError

Source/Runtime/Engine/Public/AnimationUtils.h, строка 80 · prototype

```
void FAnimationUtils::ComputeCompressionError(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & CompressedData,AnimationErrorStats & ErrorStats)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315648)

Комментарий исходника

```
Utility function to measure the accuracy of a compressed animation. Each end-effector is checked for 
world-space movement as a result of compression.

@param	AnimSet		The animset to calculate compression error for.
@param	BoneData	BoneData array describing the hierarchy of the animated skeleton
@param	ErrorStats	Output structure containing the final compression error values
@return				None.
```

<a id="sym-1366498"></a>

## FAnimationUtils::GetForcedRecompressionSetting

Source/Runtime/Engine/Public/AnimationUtils.h, строка 89 · prototype

```
bool FAnimationUtils::GetForcedRecompressionSetting()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315649)

Комментарий исходника

```
Determines the current setting for recompressing all animations upon load. The default value 
is False, but may be overridden by an optional field in the base engine INI file. 

@return				true if the engine settings request that all animations be recompiled
```

<a id="sym-1366499"></a>

## FAnimationUtils::GetDefaultAnimSequenceOuter

Source/Runtime/Engine/Public/AnimationUtils.h, строка 96 · prototype

```
UObject * FAnimationUtils::GetDefaultAnimSequenceOuter(UAnimSet * InAnimSet,bool bCreateIfNotFound)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315651)

Комментарий исходника

```
Get default Outer for AnimSequences contained in this AnimSet.
 The intent is to use that when Constructing new AnimSequences to put into that set.
 The Outer will be Package.<AnimSetName>_Group.
 @param bCreateIfNotFound if true, Group will be created. This is only in the editor.
```

<a id="sym-1366500"></a>

## FAnimationUtils::GetAnimationKeyFormatString

Source/Runtime/Engine/Public/AnimationUtils.h, строка 104 · prototype

```
FString FAnimationUtils::GetAnimationKeyFormatString(enum AnimationKeyFormat InFormat)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315653)

Комментарий исходника

```
Converts an animation codec format into a human readable string

@param	InFormat	The format to convert into a string
@return				The format as a string
```

<a id="sym-1366501"></a>

## FAnimationUtils::GetAnimationCompressionFormatString

Source/Runtime/Engine/Public/AnimationUtils.h, строка 112 · prototype

```
FString FAnimationUtils::GetAnimationCompressionFormatString(enum AnimationCompressionFormat InFormat)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315652)

Комментарий исходника

```
Converts an animation compression type into a human readable string

@param	InFormat	The compression format to convert into a string
@return				The format as a string
```

<a id="sym-1366502"></a>

## FAnimationUtils::CalculateTrackHeights

Source/Runtime/Engine/Public/AnimationUtils.h, строка 125 · prototype

```
void FAnimationUtils::CalculateTrackHeights(const FCompressibleAnimData & CompressibleAnimData,int NumTracks,TArray<int32> & TrackHeights)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1491](symbols-1314.md#sym-1313097)

<a id="sym-1366503"></a>

## FAnimationUtils::HasUniformKeySpacing

Source/Runtime/Engine/Public/AnimationUtils.h, строка 138 · prototype

```
bool FAnimationUtils::HasUniformKeySpacing(int32 NumFrames,const TArray<float> & Times)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315655)

Комментарий исходника

```
Checks a set of key times to see if the spacing is uniform or non-uniform.
Note: If there are as many times as frames, they are automatically assumed to be uniformly spaced.
Note: If there are two or fewer times, they are automatically assumed to be uniformly spaced.

@param NumFrames		The number of frames in the source animation data
@param Times			The array of key times

@return				true if the keys are uniformly spaced (or one of the trivial conditions is detected).  false if any key spacing is greater than 1e-4 off.
```

<a id="sym-1366504"></a>

## FAnimationUtils::TallyErrorsFromPerturbation

Source/Runtime/Engine/Public/AnimationUtils.h, строка 145 · prototype

```
void FAnimationUtils::TallyErrorsFromPerturbation(const FCompressibleAnimData & CompressibleAnimData,int32 NumTracks,const FVector & PositionNudge,const FQuat & RotationNudge,const FVector & ScaleNudge,TArray<FAnimPerturbationError> & InducedErrors)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315662)

<a id="sym-1366505"></a>

## FAnimationUtils::PreloadCompressionSettings

Source/Runtime/Engine/Public/AnimationUtils.h, строка 154 · prototype

```
void FAnimationUtils::PreloadCompressionSettings()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315666)

Комментарий исходника

```
Preload the bone, curve and recorder compression settings
```

<a id="sym-1366506"></a>

## FAnimationUtils::GetDefaultAnimationBoneCompressionSettings

Source/Runtime/Engine/Public/AnimationUtils.h, строка 158 · prototype

```
UAnimBoneCompressionSettings * FAnimationUtils::GetDefaultAnimationBoneCompressionSettings()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315667)

Комментарий исходника

```
Returns the default animation bone compression settings, can never by null.
```

<a id="sym-1366507"></a>

## FAnimationUtils::GetDefaultAnimationRecorderBoneCompressionSettings

Source/Runtime/Engine/Public/AnimationUtils.h, строка 161 · prototype

```
UAnimBoneCompressionSettings * FAnimationUtils::GetDefaultAnimationRecorderBoneCompressionSettings()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315668)

Комментарий исходника

```
Returns the default animation bone compression settings for the FAnimRecorder, can never by null.
```

<a id="sym-1366508"></a>

## FAnimationUtils::GetDefaultAnimationCurveCompressionSettings

Source/Runtime/Engine/Public/AnimationUtils.h, строка 164 · prototype

```
UAnimCurveCompressionSettings * FAnimationUtils::GetDefaultAnimationCurveCompressionSettings()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315669)

Комментарий исходника

```
Returns the default animation curve compression settings, can never by null.
```

<a id="sym-1366509"></a>

## FAnimationUtils::GetDefaultVariableFrameStrippingSettings

Source/Runtime/Engine/Public/AnimationUtils.h, строка 167 · prototype

```
UVariableFrameStrippingSettings * FAnimationUtils::GetDefaultVariableFrameStrippingSettings()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315670)

Комментарий исходника

```
Returns the default animation variable frame stripping settings, can never by null.
```

<a id="sym-1366510"></a>

## FAnimationUtils::EnsureAnimSequenceLoaded

Source/Runtime/Engine/Public/AnimationUtils.h, строка 170 · prototype

```
void FAnimationUtils::EnsureAnimSequenceLoaded(UAnimSequence & AnimSeq)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315671)

Комментарий исходника

```
Makes sure that the animation sequence and all its dependencies required for compression are loaded.
```

<a id="sym-1366511"></a>

## FAnimationUtils::ExtractTransformForFrameFromTrackSafe

Source/Runtime/Engine/Public/AnimationUtils.h, строка 173 · prototype

```
void FAnimationUtils::ExtractTransformForFrameFromTrackSafe(const FRawAnimSequenceTrack & RawTrack,int32 Frame,FTransform & OutAtom)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315672)

Комментарий исходника

```
Extract specific frame from raw track and place in OutAtom (return identity if track is malformed)
```

<a id="sym-1366512"></a>

## FAnimationUtils::ExtractTransformForFrameFromTrack

Source/Runtime/Engine/Public/AnimationUtils.h, строка 176 · prototype

```
void FAnimationUtils::ExtractTransformForFrameFromTrack(const FRawAnimSequenceTrack & RawTrack,int32 Frame,FTransform & OutAtom)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315673)

Комментарий исходника

```
Extract specific frame from raw track and place in OutAtom
```

<a id="sym-1366513"></a>

## FAnimationUtils::ExtractTransformFromTrack

Source/Runtime/Engine/Public/AnimationUtils.h, строка 179 · prototype

```
void FAnimationUtils::ExtractTransformFromTrack(float Time,int32 NumFrames,float SequenceLength,const struct FRawAnimSequenceTrack & RawTrack,EAnimInterpolationType Interpolation,FTransform & OutAtom)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315674)

<a id="sym-1366514"></a>

## FAnimationUtils::ExtractTransformFromTrack

Source/Runtime/Engine/Public/AnimationUtils.h, строка 181 · prototype

```
void FAnimationUtils::ExtractTransformFromTrack(const struct FRawAnimSequenceTrack & RawTrack,double Time,int32 NumFrames,double SequenceLength,EAnimInterpolationType Interpolation,FTransform & OutAtom)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315675)

<a id="sym-1366515"></a>

## FAnimationUtils::ExtractTransformFromCompressionData

Source/Runtime/Engine/Public/AnimationUtils.h, строка 185 · prototype

```
void FAnimationUtils::ExtractTransformFromCompressionData(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & CompressedAnimData,float Time,int32 TrackIndex,bool bUseRawData,FTransform & OutBoneTransform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315676)

<a id="sym-1366516"></a>

## FAnimationUtils::ExtractTransformFromCompressionData

Source/Runtime/Engine/Public/AnimationUtils.h, строка 187 · prototype

```
void FAnimationUtils::ExtractTransformFromCompressionData(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & CompressedAnimData,double Time,int32 TrackIndex,bool bUseRawData,FTransform & OutBoneTransform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315677)

<a id="sym-1366517"></a>

## FAnimationUtils::CompressAnimBones

Source/Runtime/Engine/Public/AnimationUtils.h, строка 195 · prototype

```
bool FAnimationUtils::CompressAnimBones(FCompressibleAnimData & AnimSeq,FCompressibleAnimDataResult & Target)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315678)

Комментарий исходника

```
Compresses the animation bones within a sequence with the chosen settings.
Note: This modifies the sequence.

@return		Returns true on success, false it we fail to compress
```

<a id="sym-1366518"></a>

## FAnimationUtils::CompressAnimCurves

Source/Runtime/Engine/Public/AnimationUtils.h, строка 203 · prototype

```
bool FAnimationUtils::CompressAnimCurves(FCompressibleAnimData & AnimSeq,FCompressedAnimSequence & Target)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315679)

Комментарий исходника

```
Compresses the animation curves within a sequence with the chosen settings.
Note: This modifies the sequence.

@return		Returns true on success, false it we fail to compress
```

<a id="sym-1366519"></a>

## FAssetCompileData::FAssetCompileData

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 30 · function

```
FAssetCompileData::FAssetCompileData()
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-1366520"></a>

## FAssetCompileData::FAssetCompileData

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 33 · function

```
FAssetCompileData::FAssetCompileData(const TWeakObjectPtr<UObject> & InAsset)
```

AST · строки 33–36

```
34 Инициализирует — : Asset(InAsset)
35 Пустое тело функции.
```

<a id="sym-1366521"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 39 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FAssetPostCompileEvent,const TArray<FAssetCompileData> &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1366522"></a>

## FAssetCompilingManager::Get

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 44 · prototype

```
FAssetCompilingManager & FAssetCompilingManager::Get()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316646)

<a id="sym-1366523"></a>

## FAssetCompilingManager::RegisterManager

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 49 · prototype

```
bool FAssetCompilingManager::RegisterManager(IAssetCompilingManager * InAssetCompilingManager)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316637)

Комментарий исходника

```
Register an asset compiling manager.
```

<a id="sym-1366524"></a>

## FAssetCompilingManager::UnregisterManager

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 54 · prototype

```
bool FAssetCompilingManager::UnregisterManager(IAssetCompilingManager * InAssetCompilingManager)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316640)

Комментарий исходника

```
Unregister an asset compiling manager.
```

<a id="sym-1366525"></a>

## FAssetCompilingManager::GetRegisteredManagers

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 59 · prototype

```
TArrayView<IAssetCompilingManager * const> FAssetCompilingManager::GetRegisteredManagers() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316630)

Комментарий исходника

```
Register the list of registered managers.
```

<a id="sym-1366526"></a>

## FAssetCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 64 · prototype

```
int32 FAssetCompilingManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316641)

Комментарий исходника

```
Returns the number of remaining compilations.
```

<a id="sym-1366527"></a>

## FAssetCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 69 · prototype

```
void FAssetCompilingManager::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316642)

Комментарий исходника

```
Blocks until completion of all assets.
```

<a id="sym-1366528"></a>

## FAssetCompilingManager::FinishCompilationForObjects

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 74 · prototype

```
void FAssetCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316643)

Комментарий исходника

```
Finish compilation of the requested objects.
```

<a id="sym-1366529"></a>

## FAssetCompilingManager::MarkCompilationAsCanceled

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 82 · prototype

```
void FAssetCompilingManager::MarkCompilationAsCanceled(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316644)

Комментарий исходника

```
Mark compilation of the provided objects as canceled.
This is a hint that the compilations are no longer needed and may leave the objects in a bad state.
There is no guarantee that anything will be canceled, but if supported, it might remove heavy CPU work earlier.
If you need to make sure that any activity is done on these objects, a call to FinishCompilationForObjects is still required.
```

<a id="sym-1366530"></a>

## FAssetCompilingManager::Shutdown

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 87 · prototype

```
void FAssetCompilingManager::Shutdown()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316645)

Комментарий исходника

```
Cancel any pending work and blocks until it is safe to shut down.
```

<a id="sym-1366531"></a>

## FAssetCompilingManager::GetThreadPool

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 92 · prototype

```
FQueuedThreadPool * FAssetCompilingManager::GetThreadPool() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316633)

Комментарий исходника

```
Returns the thread-pool where asset compilation should be scheduled.
```

<a id="sym-1366532"></a>

## FAssetCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 97 · prototype

```
void FAssetCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316647)

Комментарий исходника

```
Called once per frame, fetches completed tasks and applies them to the scene.
```

<a id="sym-1366533"></a>

## FAssetCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 102 · prototype

```
void FAssetCompilingManager::ProcessAsyncTasks(const AssetCompilation::FProcessAsyncTaskParams & Params)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316648)

Комментарий исходника

```
Called once per frame, fetches completed tasks and applies them to the scene.
```

<a id="sym-1366534"></a>

## FAssetCompilingManager::OnAssetPostCompileEvent

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 107 · function

```
FAssetPostCompileEvent & FAssetCompilingManager::OnAssetPostCompileEvent()
```

Границы Ctags · строки 107–107

```
107 Возвращает AssetPostCompileEvent
```

<a id="sym-1366535"></a>

## FAssetCompilingManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 115 · prototype

```
FAssetCompilingManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FPackageScopeEvent,UPackage *,bool)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FPackageScopeEvent,UPackage *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1366536"></a>

## FAssetCompilingManager::OnPackageScopeEvent

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 116 · function

```
FPackageScopeEvent & FAssetCompilingManager::OnPackageScopeEvent()
```

Границы Ctags · строки 116–116

```
116 Возвращает PackageScopeEvent
```

<a id="sym-1366537"></a>

## FAssetCompilingManager::FAssetCompilingManager

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 119 · prototype

```
FAssetCompilingManager::FAssetCompilingManager()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316631)

<a id="sym-1366538"></a>

## FAssetCompilingManager::~FAssetCompilingManager

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 120 · prototype

```
FAssetCompilingManager::~FAssetCompilingManager()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316632)

<a id="sym-1366539"></a>

## FAssetCompilingManager::UpdateNumRemainingAssets

Source/Runtime/Engine/Public/AssetCompilingManager.h, строка 124 · prototype

```
void FAssetCompilingManager::UpdateNumRemainingAssets()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316649)

Комментарий исходника

```
Take some action whenever the number of remaining asset changes.
```

<a id="sym-1366540"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAsyncCompilation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1366541"></a>

## FAsyncCompilationNotification::FAsyncCompilationNotification

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 16 · function

```
FAsyncCompilationNotification::FAsyncCompilationNotification(FTextFormat InAssetNameFormat)
```

AST · строки 16–19

```
17 Инициализирует — : AssetNameFormat(InAssetNameFormat)
18 Пустое тело функции.
```

<a id="sym-1366542"></a>

## FAsyncCompilationNotification::Update

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 21 · prototype

```
void FAsyncCompilationNotification::Update(int32 NumJobs)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316956)

<a id="sym-1366543"></a>

## AsyncCompilationHelpers::ICompilable::~ICompilable

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 36 · prototype

```
AsyncCompilationHelpers::ICompilable::~ICompilable()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366544"></a>

## AsyncCompilationHelpers::ICompilable::Reschedule

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 41 · prototype

```
void AsyncCompilationHelpers::ICompilable::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366545"></a>

## AsyncCompilationHelpers::ICompilable::WaitCompletionWithTimeout

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 48 · prototype

```
bool AsyncCompilationHelpers::ICompilable::WaitCompletionWithTimeout(float TimeLimitSeconds)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366546"></a>

## AsyncCompilationHelpers::ICompilable::GetName

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 49 · prototype

```
FName AsyncCompilationHelpers::ICompilable::GetName()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366547"></a>

## AsyncCompilationHelpers::TCompilableAsyncTask::GetAsyncTask

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 55 · prototype

```
AsyncTaskType * AsyncCompilationHelpers::TCompilableAsyncTask::GetAsyncTask()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366548"></a>

## AsyncCompilationHelpers::TCompilableAsyncTask::Reschedule

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 57 · function

```
void AsyncCompilationHelpers::TCompilableAsyncTask::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

AST · строки 57–63

```
59 Если (AsyncTaskType* AsyncTask = GetAsyncTask())
61   Вызывает AsyncTask->Reschedule(InThreadPool, InPriority)
```

<a id="sym-1366549"></a>

## AsyncCompilationHelpers::TCompilableAsyncTask::WaitCompletionWithTimeout

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 65 · function

```
bool AsyncCompilationHelpers::TCompilableAsyncTask::WaitCompletionWithTimeout(float TimeLimitSeconds)
```

AST · строки 65–72

```
67 Если (AsyncTaskType* AsyncTask = GetAsyncTask())
69   Возвращает AsyncTask->WaitCompletionWithTimeout(TimeLimitSeconds)
71 Возвращает true
```

<a id="sym-1366550"></a>

## AsyncCompilationHelpers::FinishCompilation

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 75 · prototype

```
void AsyncCompilationHelpers::FinishCompilation(TFunctionRef<ICompilable & (int32 Index)> Getter,int32 Num,const FText & AssetType,const FLogCategoryBase & LogCategory,TFunctionRef<void (ICompilable *)> PostCompileSingle)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316960)

<a id="sym-1366551"></a>

## AsyncCompilationHelpers::FAsyncCompilationStandardCVars::FAsyncCompilationStandardCVars

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 95 · prototype

```
AsyncCompilationHelpers::FAsyncCompilationStandardCVars::FAsyncCompilationStandardCVars(const TCHAR * AssetType,const TCHAR * AssetTypePluralLowerCase,const FConsoleCommandDelegate & FinishAllCommand)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316970)

<a id="sym-1366552"></a>

## AsyncCompilationHelpers::EnsureInitializedCVars

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 98 · prototype

```
void AsyncCompilationHelpers::EnsureInitializedCVars(const TCHAR * InName,TAutoConsoleVariable<int32> & InCVarAsyncCompilation,TAutoConsoleVariable<int32> & InCVarAsyncCompilationMaxConcurrency,FName ExperimentalSettingsName=NAME_None)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316962)

<a id="sym-1366553"></a>

## AsyncCompilationHelpers::BindThreadPoolToCVar

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 104 · prototype

```
void AsyncCompilationHelpers::BindThreadPoolToCVar(FQueuedThreadPoolWrapper * InThreadPoolWrapper,TAutoConsoleVariable<int32> & InCVarAsyncCompilation,TAutoConsoleVariable<int32> & InCVarAsyncCompilationResume,TAutoConsoleVariable<int32> & InCVarAsyncCompilationMaxConcurrency)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316966)

<a id="sym-1366554"></a>

## AsyncCompilationHelpers::SaveStallStack

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 111 · prototype

```
void AsyncCompilationHelpers::SaveStallStack(uint64 Cycles)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316971)

<a id="sym-1366555"></a>

## AsyncCompilationHelpers::DumpStallStacks

Source/Runtime/Engine/Public/AsyncCompilationHelpers.h, строка 112 · prototype

```
void AsyncCompilationHelpers::DumpStallStacks()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316972)

<a id="sym-1366556"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/Audio.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudio,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1366557"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/Audio.h, строка 27 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioDebug,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Special log category used for temporary programmer debugging code of audio
```

<a id="sym-1366558"></a>

## FNotifyBufferFinishedHooks::AddNotify

Source/Runtime/Engine/Public/Audio.h, строка 90 · prototype

```
void FNotifyBufferFinishedHooks::AddNotify(USoundNode * NotifyNode,UPTRINT WaveInstanceHash)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317055)

<a id="sym-1366559"></a>

## FNotifyBufferFinishedHooks::GetHashForNode

Source/Runtime/Engine/Public/Audio.h, строка 91 · prototype

```
UPTRINT FNotifyBufferFinishedHooks::GetHashForNode(USoundNode * NotifyNode) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317056)

<a id="sym-1366560"></a>

## FNotifyBufferFinishedHooks::AddReferencedObjects

Source/Runtime/Engine/Public/Audio.h, строка 92 · prototype

```
void FNotifyBufferFinishedHooks::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317058)

<a id="sym-1366561"></a>

## FNotifyBufferFinishedHooks::DispatchNotifies

Source/Runtime/Engine/Public/Audio.h, строка 93 · prototype

```
void FNotifyBufferFinishedHooks::DispatchNotifies(FWaveInstance * WaveInstance,const bool bStopped)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317057)

<a id="sym-1366562"></a>

## FNotifyBufferFinishedHooks::FNotifyBufferDetails::FNotifyBufferDetails

Source/Runtime/Engine/Public/Audio.h, строка 104 · function

```
FNotifyBufferFinishedHooks::FNotifyBufferDetails::FNotifyBufferDetails()
```

AST · строки 104–108

```
105 Инициализирует — : NotifyNode(nullptr) , NotifyNodeWaveInstanceHash(0)
107 Пустое тело функции.
```

<a id="sym-1366563"></a>

## FNotifyBufferFinishedHooks::FNotifyBufferDetails::FNotifyBufferDetails

Source/Runtime/Engine/Public/Audio.h, строка 110 · function

```
FNotifyBufferFinishedHooks::FNotifyBufferDetails::FNotifyBufferDetails(USoundNode * InNotifyNode,UPTRINT InHash)
```

AST · строки 110–114

```
111 Инициализирует — : NotifyNode(InNotifyNode) , NotifyNodeWaveInstanceHash(InHash)
113 Пустое тело функции.
```

<a id="sym-1366564"></a>

## IsAudioPluginEnabled

Source/Runtime/Engine/Public/Audio.h, строка 122 · prototype

```
bool IsAudioPluginEnabled(EAudioPlugin PluginType)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317018)

Комментарий исходника

```
Queries if a plugin of the given type is enabled.
```

<a id="sym-1366565"></a>

## GetAudioPluginCustomSettingsClass

Source/Runtime/Engine/Public/Audio.h, строка 123 · prototype

```
UClass * GetAudioPluginCustomSettingsClass(EAudioPlugin PluginType)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317019)

<a id="sym-1366566"></a>

## IsSpatializationCVarEnabled

Source/Runtime/Engine/Public/Audio.h, строка 126 · prototype

```
bool IsSpatializationCVarEnabled()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317020)

Комментарий исходника

```
accessor for our Spatialization enabled CVar.
```

<a id="sym-1366567"></a>

## ISourceBufferListener::~ISourceBufferListener

Source/Runtime/Engine/Public/Audio.h, строка 134 · prototype

```
ISourceBufferListener::~ISourceBufferListener()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366568"></a>

## ISourceBufferListener::OnNewBuffer

Source/Runtime/Engine/Public/Audio.h, строка 144 · prototype

```
void ISourceBufferListener::OnNewBuffer(const FOnNewBufferParams &)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366569"></a>

## ISourceBufferListener::OnSourceReleased

Source/Runtime/Engine/Public/Audio.h, строка 145 · prototype

```
void ISourceBufferListener::OnSourceReleased(const int32 InSourceId)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366570"></a>

## FWaveInstance::FWaveInstance

Source/Runtime/Engine/Public/Audio.h, строка 416 · prototype

```
FWaveInstance::FWaveInstance(const UPTRINT InWaveInstanceHash,FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317062)

Комментарий исходника

```
Constructor, initializing all member variables.
```

<a id="sym-1366571"></a>

## FWaveInstance::FWaveInstance

Source/Runtime/Engine/Public/Audio.h, строка 418 · prototype

```
FWaveInstance::FWaveInstance(FWaveInstance &&)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317060)

<a id="sym-1366572"></a>

## FWaveInstance::operator =

Source/Runtime/Engine/Public/Audio.h, строка 419 · prototype

```
FWaveInstance & FWaveInstance::operator =(FWaveInstance &&)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317061)

<a id="sym-1366573"></a>

## FWaveInstance::StopWithoutNotification

Source/Runtime/Engine/Public/Audio.h, строка 422 · prototype

```
void FWaveInstance::StopWithoutNotification()
```

Комментарий исходника

```
Stops the wave instance without notifying NotifyWaveInstanceFinishedHook.
```

<a id="sym-1366574"></a>

## FWaveInstance::NotifyFinished

Source/Runtime/Engine/Public/Audio.h, строка 425 · prototype

```
void FWaveInstance::NotifyFinished(const bool bStopped=false)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317064)

Комментарий исходника

```
Notifies the wave instance that the current playback buffer has finished.
```

<a id="sym-1366575"></a>

## FWaveInstance::AddReferencedObjects

Source/Runtime/Engine/Public/Audio.h, строка 431 · prototype

```
void FWaveInstance::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317067)

Комментарий исходника

```
Function used by the GC.
```

<a id="sym-1366576"></a>

## FWaveInstance::ShouldStopDueToMaxConcurrency

Source/Runtime/Engine/Public/Audio.h, строка 434 · prototype

```
bool FWaveInstance::ShouldStopDueToMaxConcurrency() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317078)

Комментарий исходника

```
Returns the actual volume the wave instance will play at
```

<a id="sym-1366577"></a>

## FWaveInstance::SetVolume

Source/Runtime/Engine/Public/Audio.h, строка 437 · function

```
void FWaveInstance::SetVolume(const float InVolume)
```

Выполняет присваивание Volume из InVolume. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 437–437

```
437 Записывает в Volume значение InVolume
```

<a id="sym-1366578"></a>

## FWaveInstance::SetDistanceAttenuation

Source/Runtime/Engine/Public/Audio.h, строка 438 · function

```
void FWaveInstance::SetDistanceAttenuation(const float InDistanceAttenuation)
```

Выполняет присваивание DistanceAttenuation из InDistanceAttenuation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 438–438

```
438 Записывает в DistanceAttenuation значение InDistanceAttenuation
```

<a id="sym-1366579"></a>

## FWaveInstance::SetOcclusionAttenuation

Source/Runtime/Engine/Public/Audio.h, строка 439 · function

```
void FWaveInstance::SetOcclusionAttenuation(const float InOcclusionAttenuation)
```

Выполняет присваивание OcclusionAttenuation из InOcclusionAttenuation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 439–439

```
439 Записывает в OcclusionAttenuation значение InOcclusionAttenuation
```

<a id="sym-1366580"></a>

## FWaveInstance::SetPitch

Source/Runtime/Engine/Public/Audio.h, строка 440 · function

```
void FWaveInstance::SetPitch(const float InPitch)
```

Выполняет присваивание Pitch из InPitch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 440–440

```
440 Записывает в Pitch значение InPitch
```

<a id="sym-1366581"></a>

## FWaveInstance::SetVolumeMultiplier

Source/Runtime/Engine/Public/Audio.h, строка 441 · function

```
void FWaveInstance::SetVolumeMultiplier(const float InVolumeMultiplier)
```

Выполняет присваивание VolumeMultiplier из InVolumeMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 441–441

```
441 Записывает в VolumeMultiplier значение InVolumeMultiplier
```

<a id="sym-1366582"></a>

## FWaveInstance::SetStopping

Source/Runtime/Engine/Public/Audio.h, строка 443 · function

```
void FWaveInstance::SetStopping(const bool bInIsStopping)
```

Выполняет присваивание bIsStopping из bInIsStopping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 443–443

```
443 Записывает в bIsStopping значение bInIsStopping
```

<a id="sym-1366583"></a>

## FWaveInstance::IsStopping

Source/Runtime/Engine/Public/Audio.h, строка 444 · function

```
bool FWaveInstance::IsStopping() const
```

AST · строки 444–444

```
444 Возвращает bIsStopping
```

<a id="sym-1366584"></a>

## FWaveInstance::IsPlaying

Source/Runtime/Engine/Public/Audio.h, строка 449 · prototype

```
bool FWaveInstance::IsPlaying() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317063)

Комментарий исходника

```
Returns whether or not the WaveInstance is actively playing sound or set to
play when silent.
```

<a id="sym-1366585"></a>

## FWaveInstance::GetVolumeMultiplier

Source/Runtime/Engine/Public/Audio.h, строка 452 · function

```
float FWaveInstance::GetVolumeMultiplier() const
```

AST · строки 452–452

```
452 Возвращает VolumeMultiplier
```

<a id="sym-1366586"></a>

## FWaveInstance::GetActualVolume

Source/Runtime/Engine/Public/Audio.h, строка 455 · prototype

```
float FWaveInstance::GetActualVolume() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317070)

Комментарий исходника

```
Returns the actual volume the wave instance will play at, including all gain stages.
```

<a id="sym-1366587"></a>

## FWaveInstance::GetVolumeWithDistanceAndOcclusionAttenuation

Source/Runtime/Engine/Public/Audio.h, строка 458 · prototype

```
float FWaveInstance::GetVolumeWithDistanceAndOcclusionAttenuation() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317075)

Комментарий исходника

```
Returns the volume of the sound including distance attenuation.
```

<a id="sym-1366588"></a>

## FWaveInstance::GetDistanceAndOcclusionAttenuation

Source/Runtime/Engine/Public/Audio.h, строка 461 · prototype

```
float FWaveInstance::GetDistanceAndOcclusionAttenuation() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317071)

Комментарий исходника

```
Returns the combined distance and occlusion attenuation of the source voice.
```

<a id="sym-1366589"></a>

## FWaveInstance::GetDistanceAttenuation

Source/Runtime/Engine/Public/Audio.h, строка 464 · prototype

```
float FWaveInstance::GetDistanceAttenuation() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317072)

Комментарий исходника

```
Returns the distance attenuation of the source voice
```

<a id="sym-1366590"></a>

## FWaveInstance::GetOcclusionAttenuation

Source/Runtime/Engine/Public/Audio.h, строка 467 · prototype

```
float FWaveInstance::GetOcclusionAttenuation() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317073)

Комментарий исходника

```
Returns the occlusion attenuation of the source voice
```

<a id="sym-1366591"></a>

## FWaveInstance::GetDynamicVolume

Source/Runtime/Engine/Public/Audio.h, строка 470 · prototype

```
float FWaveInstance::GetDynamicVolume() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317074)

Комментарий исходника

```
Returns the dynamic volume of the sound
```

<a id="sym-1366592"></a>

## FWaveInstance::GetPitch

Source/Runtime/Engine/Public/Audio.h, строка 473 · prototype

```
float FWaveInstance::GetPitch() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317076)

Комментарий исходника

```
Returns the pitch of the wave instance
```

<a id="sym-1366593"></a>

## FWaveInstance::GetVolume

Source/Runtime/Engine/Public/Audio.h, строка 476 · prototype

```
float FWaveInstance::GetVolume() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317077)

Комментарий исходника

```
Returns the volume of the wave instance (ignoring application muting)
```

<a id="sym-1366594"></a>

## FWaveInstance::GetVolumeWeightedPriority

Source/Runtime/Engine/Public/Audio.h, строка 479 · prototype

```
float FWaveInstance::GetVolumeWeightedPriority() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317079)

Комментарий исходника

```
Returns the weighted priority of the wave instance.
```

<a id="sym-1366595"></a>

## FWaveInstance::IsSeekable

Source/Runtime/Engine/Public/Audio.h, строка 481 · prototype

```
bool FWaveInstance::IsSeekable() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317080)

<a id="sym-1366596"></a>

## FWaveInstance::IsStreaming

Source/Runtime/Engine/Public/Audio.h, строка 484 · prototype

```
bool FWaveInstance::IsStreaming() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317081)

Комментарий исходника

```
Checks whether wave is streaming and streaming is supported
```

<a id="sym-1366597"></a>

## FWaveInstance::GetName

Source/Runtime/Engine/Public/Audio.h, строка 487 · prototype

```
FString FWaveInstance::GetName() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317083)

Комментарий исходника

```
Returns the name of the contained USoundWave
```

<a id="sym-1366598"></a>

## FWaveInstance::SetEnvelopeValue

Source/Runtime/Engine/Public/Audio.h, строка 490 · function

```
void FWaveInstance::SetEnvelopeValue(const float InEnvelopeValue)
```

Выполняет присваивание EnvelopValue из InEnvelopeValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 490–490

```
490 Записывает в EnvelopValue значение InEnvelopeValue
```

<a id="sym-1366599"></a>

## FWaveInstance::GetEnvelopeValue

Source/Runtime/Engine/Public/Audio.h, строка 493 · function

```
float FWaveInstance::GetEnvelopeValue() const
```

AST · строки 493–493

```
493 Возвращает EnvelopValue
```

<a id="sym-1366600"></a>

## FWaveInstance::SetUseSpatialization

Source/Runtime/Engine/Public/Audio.h, строка 496 · function

```
void FWaveInstance::SetUseSpatialization(const bool InUseSpatialization)
```

Выполняет присваивание bUseSpatialization из InUseSpatialization. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 496–496

```
496 Записывает в bUseSpatialization значение InUseSpatialization
```

<a id="sym-1366601"></a>

## FWaveInstance::GetUseSpatialization

Source/Runtime/Engine/Public/Audio.h, строка 499 · prototype

```
bool FWaveInstance::GetUseSpatialization() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317082)

Комментарий исходника

```
Whether this wave will be spatialized, which controls 3D effects like panning
```

<a id="sym-1366602"></a>

## FWaveInstance::SetSpatializationIsExternalSend

Source/Runtime/Engine/Public/Audio.h, строка 502 · function

```
void FWaveInstance::SetSpatializationIsExternalSend(const bool InSpatializationIsExternalSend)
```

Выполняет присваивание bSpatializationIsExternalSend из InSpatializationIsExternalSend. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 502–502

```
502 Записывает в bSpatializationIsExternalSend значение InSpatializationIsExternalSend
```

<a id="sym-1366603"></a>

## FWaveInstance::GetSpatializationIsExternalSend

Source/Runtime/Engine/Public/Audio.h, строка 505 · function

```
bool FWaveInstance::GetSpatializationIsExternalSend() const
```

AST · строки 505–505

```
505 Возвращает bSpatializationIsExternalSend
```

<a id="sym-1366604"></a>

## FWaveInstance::GetPlayOrder

Source/Runtime/Engine/Public/Audio.h, строка 507 · function

```
uint32 FWaveInstance::GetPlayOrder() const
```

AST · строки 507–507

```
507 Возвращает PlayOrder
```

<a id="sym-1366605"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Audio.h, строка 509 · function

```
uint32 GetTypeHash(FWaveInstance * A)
```

AST · строки 509–509

```
509 Возвращает A->PlayOrder
```

<a id="sym-1366606"></a>

## FWaveInstance::SetRelativeRenderCost

Source/Runtime/Engine/Public/Audio.h, строка 512 · function

```
void FWaveInstance::SetRelativeRenderCost(float InRelativeRenderCost)
```

Выполняет присваивание RelativeRenderCost из InRelativeRenderCost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 512–512

```
512 Записывает в RelativeRenderCost значение InRelativeRenderCost
```

<a id="sym-1366607"></a>

## FWaveInstance::GetRelativeRenderCost

Source/Runtime/Engine/Public/Audio.h, строка 515 · function

```
float FWaveInstance::GetRelativeRenderCost() const
```

AST · строки 515–515

```
515 Возвращает RelativeRenderCost
```

<a id="sym-1366608"></a>

## FWaveInstance::GetEffectiveModulationValue

Source/Runtime/Engine/Public/Audio.h, строка 517 · prototype

```
float FWaveInstance::GetEffectiveModulationValue(const EModulationDestination InDestination) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317021)

<a id="sym-1366609"></a>

## FWaveInstance::GetEffectiveModulationSettings

Source/Runtime/Engine/Public/Audio.h, строка 519 · prototype

```
FSoundModulationDestinationSettings FWaveInstance::GetEffectiveModulationSettings(const EModulationDestination InDestination) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317022)

<a id="sym-1366610"></a>

## FWaveInstance::GetParameterBasedOnDestination

Source/Runtime/Engine/Public/Audio.h, строка 522 · prototype

```
Audio::FModulationParameter FWaveInstance::GetParameterBasedOnDestination(const EModulationDestination InDestination)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317023)

<a id="sym-1366611"></a>

## FWaveInstance::CalculateInheritedModulationSettingsAndValue

Source/Runtime/Engine/Public/Audio.h, строка 526 · prototype

```
void FWaveInstance::CalculateInheritedModulationSettingsAndValue(const EModulationDestination InDestination,FSoundModulationDestinationSettings & InOutSettings,float & OutValue) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317024)

Комментарий исходника

```
This function calculates the effective modulation settings and current value, based on the currently configured modulation routing settings
(e.g. it will use inherited modulators if that destination's routing is set to Inherit).
```

<a id="sym-1366612"></a>

## FSoundBuffer::FSoundBuffer

Source/Runtime/Engine/Public/Audio.h, строка 536 · function

```
FSoundBuffer::FSoundBuffer(class FAudioDevice * InAudioDevice)
```

AST · строки 536–543

```
537 Инициализирует — : ResourceID(0) , NumChannels(0) , bAllocationInPermanentPool(false) , AudioDevice(InAudioDevice)
541 Пустое тело функции.
```

<a id="sym-1366613"></a>

## FSoundBuffer::~FSoundBuffer

Source/Runtime/Engine/Public/Audio.h, строка 545 · prototype

```
FSoundBuffer::~FSoundBuffer()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317027)

<a id="sym-1366614"></a>

## FSoundBuffer::GetSize

Source/Runtime/Engine/Public/Audio.h, строка 547 · prototype

```
int32 FSoundBuffer::GetSize()
```

Явное объявление · строки 547–547

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1366615"></a>

## FSoundBuffer::Describe

Source/Runtime/Engine/Public/Audio.h, строка 554 · prototype

```
FString FSoundBuffer::Describe(bool bUseLongName)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317030)

Комментарий исходника

```
Describe the buffer (platform can override to add to the description, but should call the base class version)

@param bUseLongNames If TRUE, this will print out the full path of the sound resource, otherwise, it will show just the object name
```

<a id="sym-1366616"></a>

## FSoundBuffer::GetSoundClassName

Source/Runtime/Engine/Public/Audio.h, строка 559 · prototype

```
FName FSoundBuffer::GetSoundClassName()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317028)

Комментарий исходника

```
Return the name of the sound class for this buffer
```

<a id="sym-1366617"></a>

## FSoundBuffer::GetChannelsDesc

Source/Runtime/Engine/Public/Audio.h, строка 564 · prototype

```
FString FSoundBuffer::GetChannelsDesc()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317029)

Комментарий исходника

```
Turn the number of channels into a string description
```

<a id="sym-1366618"></a>

## FSoundBuffer::ReadCompressedInfo

Source/Runtime/Engine/Public/Audio.h, строка 569 · function

```
bool FSoundBuffer::ReadCompressedInfo(USoundWave * SoundWave)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 569–569

```
569 Возвращает true
```

<a id="sym-1366619"></a>

## FSoundBuffer::ReadCompressedData

Source/Runtime/Engine/Public/Audio.h, строка 572 · function

```
bool FSoundBuffer::ReadCompressedData(uint8 * Destination,int32 NumFramesToDecode,bool bLooping)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 572–572

```
572 Возвращает true
```

<a id="sym-1366620"></a>

## FSoundBuffer::Seek

Source/Runtime/Engine/Public/Audio.h, строка 575 · function

```
void FSoundBuffer::Seek(const float SeekTime)
```

AST · строки 575–575

```
575 Пустое тело функции.
```

<a id="sym-1366621"></a>

## FSoundBuffer::GetCurrentChunkIndex

Source/Runtime/Engine/Public/Audio.h, строка 580 · function

```
int32 FSoundBuffer::GetCurrentChunkIndex() const
```

AST · строки 580–580

```
580 Возвращает -1
```

<a id="sym-1366622"></a>

## FSoundBuffer::GetCurrentChunkOffset

Source/Runtime/Engine/Public/Audio.h, строка 585 · function

```
int32 FSoundBuffer::GetCurrentChunkOffset() const
```

AST · строки 585–585

```
585 Возвращает -1
```

<a id="sym-1366623"></a>

## FSoundBuffer::IsRealTimeSourceReady

Source/Runtime/Engine/Public/Audio.h, строка 588 · function

```
bool FSoundBuffer::IsRealTimeSourceReady()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 588–588

```
588 Возвращает true
```

<a id="sym-1366624"></a>

## FSoundBuffer::EnsureRealtimeTaskCompletion

Source/Runtime/Engine/Public/Audio.h, строка 591 · function

```
void FSoundBuffer::EnsureRealtimeTaskCompletion()
```

AST · строки 591–591

```
591 Пустое тело функции.
```

<a id="sym-1366625"></a>

## FSoundSource::FSoundSource

Source/Runtime/Engine/Public/Audio.h, строка 613 · function

```
FSoundSource::FSoundSource(FAudioDevice * InAudioDevice)
```

AST · строки 613–639

```
614 Инициализирует — : AudioDevice(InAudioDevice) , WaveInstance(nullptr) , LFEBleed(0.5f) , LPFFrequency(MAX_FILTER_FREQUENCY) , HPFFrequency(MIN_FILTER_FREQUENCY) , PlaybackTime(0.0f) , Pitch(1.0f) , LastUpdate(0) , LastHeardUpdate(0) , TickCount(0) , LeftChannelSourceLocation(0) , RightChannelSourceLocation(0) , NumFramesPlayed(0) , NumTotalFrames(1) , StartFrame(0) , VoiceId(-1) , Playing(false) , bReverbApplied(false) , bIsPausedByGame(false) , bIsManuallyPaused(false) , Paused(false) , bInitialized(true) // Note: this is defaulted to true since not all platforms need to deal with async initialization. , bIsPreviewSound(false) , bIsVirtual(false)
638 Пустое тело функции.
```

<a id="sym-1366626"></a>

## FSoundSource::~FSoundSource

Source/Runtime/Engine/Public/Audio.h, строка 642 · prototype

```
FSoundSource::~FSoundSource()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317031)

Комментарий исходника

```
Destructor
```

<a id="sym-1366627"></a>

## FSoundSource::PrepareForInitialization

Source/Runtime/Engine/Public/Audio.h, строка 645 · function

```
bool FSoundSource::PrepareForInitialization(FWaveInstance * InWaveInstance)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 645–645

```
645 Возвращает true
```

<a id="sym-1366628"></a>

## FSoundSource::IsPreparedToInit

Source/Runtime/Engine/Public/Audio.h, строка 648 · function

```
bool FSoundSource::IsPreparedToInit()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 648–648

```
648 Возвращает true
```

<a id="sym-1366629"></a>

## FSoundSource::Init

Source/Runtime/Engine/Public/Audio.h, строка 651 · prototype

```
bool FSoundSource::Init(FWaveInstance * InWaveInstance)
```

Явное объявление · строки 651–651

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366630"></a>

## FSoundSource::IsInitialized

Source/Runtime/Engine/Public/Audio.h, строка 654 · function

```
bool FSoundSource::IsInitialized() const
```

AST · строки 654–654

```
654 Возвращает bInitialized
```

<a id="sym-1366631"></a>

## FSoundSource::Update

Source/Runtime/Engine/Public/Audio.h, строка 657 · prototype

```
void FSoundSource::Update()
```

Явное объявление · строки 657–657

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366632"></a>

## FSoundSource::Play

Source/Runtime/Engine/Public/Audio.h, строка 660 · prototype

```
void FSoundSource::Play()
```

Явное объявление · строки 660–660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366633"></a>

## FSoundSource::Stop

Source/Runtime/Engine/Public/Audio.h, строка 663 · prototype

```
void FSoundSource::Stop()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317033)

Комментарий исходника

```
Stops the sound source.
```

<a id="sym-1366634"></a>

## FSoundSource::StopNow

Source/Runtime/Engine/Public/Audio.h, строка 665 · function

```
void FSoundSource::StopNow()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 665–665

```
665 Вызывает Stop()
```

<a id="sym-1366635"></a>

## FSoundSource::IsStopping

Source/Runtime/Engine/Public/Audio.h, строка 668 · function

```
bool FSoundSource::IsStopping()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 668–668

```
668 Возвращает false
```

<a id="sym-1366636"></a>

## FSoundSource::IsFinished

Source/Runtime/Engine/Public/Audio.h, строка 671 · prototype

```
bool FSoundSource::IsFinished()
```

Явное объявление · строки 671–671

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366637"></a>

## FSoundSource::SetPauseByGame

Source/Runtime/Engine/Public/Audio.h, строка 674 · prototype

```
void FSoundSource::SetPauseByGame(bool bInIsPauseByGame)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317034)

Комментарий исходника

```
Pause the source from game pause
```

<a id="sym-1366638"></a>

## FSoundSource::SetPauseManually

Source/Runtime/Engine/Public/Audio.h, строка 677 · prototype

```
void FSoundSource::SetPauseManually(bool bInIsPauseManually)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317035)

Комментарий исходника

```
Pause the source manually
```

<a id="sym-1366639"></a>

## FSoundSource::Describe

Source/Runtime/Engine/Public/Audio.h, строка 680 · prototype

```
FString FSoundSource::Describe(bool bUseLongName)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317032)

Комментарий исходника

```
Returns a string describing the source (subclass can override, but it should call the base and append).
```

<a id="sym-1366640"></a>

## FSoundSource::IsGameOnly

Source/Runtime/Engine/Public/Audio.h, строка 683 · prototype

```
bool FSoundSource::IsGameOnly() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317037)

Комментарий исходника

```
Returns source is an in-game only. Will pause when in UI.
```

<a id="sym-1366641"></a>

## FSoundSource::GetWaveInstance

Source/Runtime/Engine/Public/Audio.h, строка 686 · function

```
const FWaveInstance * FSoundSource::GetWaveInstance() const
```

AST · строки 686–686

```
686 Возвращает WaveInstance
```

<a id="sym-1366642"></a>

## FSoundSource::IsPlaying

Source/Runtime/Engine/Public/Audio.h, строка 689 · function

```
bool FSoundSource::IsPlaying() const
```

AST · строки 689–689

```
689 Возвращает Playing
```

<a id="sym-1366643"></a>

## FSoundSource::IsPaused

Source/Runtime/Engine/Public/Audio.h, строка 692 · function

```
bool FSoundSource::IsPaused() const
```

AST · строки 692–692

```
692 Возвращает Paused
```

<a id="sym-1366644"></a>

## FSoundSource::IsPausedByGame

Source/Runtime/Engine/Public/Audio.h, строка 695 · function

```
bool FSoundSource::IsPausedByGame() const
```

AST · строки 695–695

```
695 Возвращает bIsPausedByGame
```

<a id="sym-1366645"></a>

## FSoundSource::IsPausedManually

Source/Runtime/Engine/Public/Audio.h, строка 697 · function

```
bool FSoundSource::IsPausedManually() const
```

AST · строки 697–697

```
697 Возвращает bIsManuallyPaused
```

<a id="sym-1366646"></a>

## FSoundSource::IsReverbApplied

Source/Runtime/Engine/Public/Audio.h, строка 700 · function

```
bool FSoundSource::IsReverbApplied() const
```

AST · строки 700–700

```
700 Возвращает bReverbApplied
```

<a id="sym-1366647"></a>

## FSoundSource::SetReverbApplied

Source/Runtime/Engine/Public/Audio.h, строка 703 · prototype

```
bool FSoundSource::SetReverbApplied(bool bHardwareAvailable)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317038)

Комментарий исходника

```
Set the bReverbApplied variable.
```

<a id="sym-1366648"></a>

## FSoundSource::SetLFEBleed

Source/Runtime/Engine/Public/Audio.h, строка 706 · prototype

```
float FSoundSource::SetLFEBleed()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317039)

Комментарий исходника

```
Updates and sets the LFEBleed variable.
```

<a id="sym-1366649"></a>

## FSoundSource::SetFilterFrequency

Source/Runtime/Engine/Public/Audio.h, строка 709 · prototype

```
void FSoundSource::SetFilterFrequency()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317040)

Комментарий исходника

```
Updates the FilterFrequency value.
```

<a id="sym-1366650"></a>

## FSoundSource::UpdateStereoEmitterPositions

Source/Runtime/Engine/Public/Audio.h, строка 712 · prototype

```
void FSoundSource::UpdateStereoEmitterPositions()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317041)

Комментарий исходника

```
Updates the stereo emitter positions of this voice.
```

<a id="sym-1366651"></a>

## FSoundSource::GetSpatializationParams

Source/Runtime/Engine/Public/Audio.h, строка 715 · prototype

```
FSpatializationParams FSoundSource::GetSpatializationParams()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317043)

Комментарий исходника

```
Gets parameters necessary for computing 3d spatialization of sources.
```

<a id="sym-1366652"></a>

## FSoundSource::GetBuffer

Source/Runtime/Engine/Public/Audio.h, строка 719 · function

```
const FSoundBuffer * FSoundSource::GetBuffer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 719–719

```
719 Возвращает nullptr
```

<a id="sym-1366653"></a>

## FSoundSource::GetNumChannels

Source/Runtime/Engine/Public/Audio.h, строка 721 · function

```
int32 FSoundSource::GetNumChannels() const
```

AST · строки 721–721

```
721 Возвращает NumChannels
```

<a id="sym-1366654"></a>

## FSoundSource::InitializeSourceEffects

Source/Runtime/Engine/Public/Audio.h, строка 724 · function

```
void FSoundSource::InitializeSourceEffects(uint32 InEffectVoiceId)
```

AST · строки 724–726

```
725 Пустое тело функции.
```

<a id="sym-1366655"></a>

## FSoundSource::SetVirtual

Source/Runtime/Engine/Public/Audio.h, строка 729 · function

```
void FSoundSource::SetVirtual()
```

Выполняет присваивание bIsVirtual из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 729–732

```
731 Записывает в bIsVirtual значение true
```

<a id="sym-1366656"></a>

## FSoundSource::GetPlaybackPercent

Source/Runtime/Engine/Public/Audio.h, строка 735 · prototype

```
float FSoundSource::GetPlaybackPercent() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317046)

Комментарий исходника

```
Returns the source's playback percent.
```

<a id="sym-1366657"></a>

## FSoundSource::GetSourceSampleRate

Source/Runtime/Engine/Public/Audio.h, строка 738 · prototype

```
float FSoundSource::GetSourceSampleRate() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317047)

Комментарий исходника

```
Returns the sample (frame) rate of the audio played by the sound source.
```

<a id="sym-1366658"></a>

## FSoundSource::GetNumFramesPlayed

Source/Runtime/Engine/Public/Audio.h, строка 741 · prototype

```
int64 FSoundSource::GetNumFramesPlayed() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317048)

Комментарий исходника

```
Returns the number of frames (Samples / NumChannels) played by the sound source.
```

<a id="sym-1366659"></a>

## FSoundSource::GetNumTotalFrames

Source/Runtime/Engine/Public/Audio.h, строка 744 · prototype

```
int32 FSoundSource::GetNumTotalFrames() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317049)

Комментарий исходника

```
Returns the total number of frames of audio for the sound wave.
```

<a id="sym-1366660"></a>

## FSoundSource::GetStartFrame

Source/Runtime/Engine/Public/Audio.h, строка 747 · prototype

```
int32 FSoundSource::GetStartFrame() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317050)

Комментарий исходника

```
Returns the frame index on which the sound source began playback.
```

<a id="sym-1366661"></a>

## FSoundSource::GetEnvelopeValue

Source/Runtime/Engine/Public/Audio.h, строка 750 · function

```
float FSoundSource::GetEnvelopeValue() const
```

AST · строки 750–750

```
750 Возвращает 0.0f
```

<a id="sym-1366662"></a>

## FSoundSource::GetRelativeRenderCost

Source/Runtime/Engine/Public/Audio.h, строка 753 · function

```
float FSoundSource::GetRelativeRenderCost() const
```

AST · строки 753–753

```
753 Возвращает 1.0f
```

<a id="sym-1366663"></a>

## FSoundSource::GetChannelLocations

Source/Runtime/Engine/Public/Audio.h, строка 755 · prototype

```
void FSoundSource::GetChannelLocations(FVector & Left,FVector & Right) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317051)

<a id="sym-1366664"></a>

## FSoundSource::NotifyPlaybackData

Source/Runtime/Engine/Public/Audio.h, строка 757 · prototype

```
void FSoundSource::NotifyPlaybackData()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317052)

<a id="sym-1366665"></a>

## FSoundSource::InitCommon

Source/Runtime/Engine/Public/Audio.h, строка 762 · prototype

```
void FSoundSource::InitCommon()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317044)

Комментарий исходника

```
Initializes common data for all sound source types.
```

<a id="sym-1366666"></a>

## FSoundSource::UpdateCommon

Source/Runtime/Engine/Public/Audio.h, строка 765 · prototype

```
void FSoundSource::UpdateCommon()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317045)

Комментарий исходника

```
Updates common data for all sound source types.
```

<a id="sym-1366667"></a>

## FSoundSource::Pause

Source/Runtime/Engine/Public/Audio.h, строка 768 · prototype

```
void FSoundSource::Pause()
```

Явное объявление · строки 768–768

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366668"></a>

## FSoundSource::UpdatePause

Source/Runtime/Engine/Public/Audio.h, строка 771 · prototype

```
void FSoundSource::UpdatePause()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317036)

Комментарий исходника

```
Updates this source's pause state
```

<a id="sym-1366669"></a>

## FSoundSource::GetDebugVolume

Source/Runtime/Engine/Public/Audio.h, строка 774 · prototype

```
float FSoundSource::GetDebugVolume(const float InVolume)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317042)

Комментарий исходника

```
Returns the volume of the sound source after evaluating debug commands
```

<a id="sym-1366670"></a>

## FWaveModInfo::FWaveModInfo

Source/Runtime/Engine/Public/Audio.h, строка 962 · function

```
FWaveModInfo::FWaveModInfo()
```

AST · строки 962–964

```
963 Пустое тело функции.
```

<a id="sym-1366671"></a>

## FWaveModInfo::Pad16Bit

Source/Runtime/Engine/Public/Audio.h, строка 967 · function

```
uint32 FWaveModInfo::Pad16Bit(uint32 InDW)
```

AST · строки 967–970

```
969 Возвращает ((InDW + 1)& ~1)
```

<a id="sym-1366672"></a>

## FWaveModInfo::GetRequiredWaveChunkIds

Source/Runtime/Engine/Public/Audio.h, строка 973 · prototype

```
const TArray<uint32> & FWaveModInfo::GetRequiredWaveChunkIds()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317085)

Комментарий исходника

```
Wave Chunk Id utils
```

<a id="sym-1366673"></a>

## FWaveModInfo::GetOptionalWaveChunkIds

Source/Runtime/Engine/Public/Audio.h, строка 974 · prototype

```
const TArray<uint32> & FWaveModInfo::GetOptionalWaveChunkIds()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317086)

<a id="sym-1366674"></a>

## FWaveModInfo::GetChunkId

Source/Runtime/Engine/Public/Audio.h, строка 975 · prototype

```
const uint32 FWaveModInfo::GetChunkId(const char ChunkID[4])
```

[Разбор связанной реализации](symbols-1318.md#sym-1317087)

<a id="sym-1366675"></a>

## FWaveModInfo::ReadWaveInfo

Source/Runtime/Engine/Public/Audio.h, строка 979 · prototype

```
bool FWaveModInfo::ReadWaveInfo(const uint8 * WaveData,int32 WaveDataSize,FString * ErrorMessage=NULL,bool InHeaderDataOnly=false,void ** OutFormatHeader=NULL)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317090)

Комментарий исходника

```
Read headers and load all info pointers in WaveModInfo.
Returns 0 if invalid data encountered.
```

<a id="sym-1366676"></a>

## FWaveModInfo::ReadWaveHeader

Source/Runtime/Engine/Public/Audio.h, строка 984 · prototype

```
bool FWaveModInfo::ReadWaveHeader(const uint8 * RawWaveData,int32 Size,int32 Offset)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317091)

Комментарий исходника

```
Read a wave file header from bulkdata
```

<a id="sym-1366677"></a>

## FWaveModInfo::ReportImportFailure

Source/Runtime/Engine/Public/Audio.h, строка 986 · prototype

```
void FWaveModInfo::ReportImportFailure() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317092)

<a id="sym-1366678"></a>

## FWaveModInfo::GetNumSamples

Source/Runtime/Engine/Public/Audio.h, строка 989 · prototype

```
uint32 FWaveModInfo::GetNumSamples() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317093)

Комментарий исходника

```
Return total number of samples
```

<a id="sym-1366679"></a>

## FWaveModInfo::IsFormatSupported

Source/Runtime/Engine/Public/Audio.h, строка 992 · prototype

```
bool FWaveModInfo::IsFormatSupported() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317094)

Комментарий исходника

```
Return whether file format is supported for import
```

<a id="sym-1366680"></a>

## FWaveModInfo::IsFormatUncompressed

Source/Runtime/Engine/Public/Audio.h, строка 994 · prototype

```
bool FWaveModInfo::IsFormatUncompressed() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317095)

Комментарий исходника

```
Return whether file format contains uncompressed PCM data
```

<a id="sym-1366681"></a>

## SerializeWaveFile

Source/Runtime/Engine/Public/Audio.h, строка 999 · prototype

```
void SerializeWaveFile(TArray<uint8> & OutWaveFileData,const uint8 * InPCMData,const int32 NumBytes,const int32 NumChannels,const int32 SampleRate)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317098)

Комментарий исходника

```
Utility to serialize raw PCM data into a wave file.
```

<a id="sym-1366682"></a>

## SetCompressedAudioFormatsToBuild

Source/Runtime/Engine/Public/Audio.h, строка 1006 · prototype

```
void SetCompressedAudioFormatsToBuild(const TCHAR * Platform=NULL)
```

Комментарий исходника

```
Brings loaded sounds up to date for the given platforms (or all platforms), and also sets persistent variables to cover any newly loaded ones.

@param	Platform				Name of platform to cook for, or NULL if all platforms
```

<a id="sym-1366683"></a>

## GetCompressedAudioFormatsToBuild

Source/Runtime/Engine/Public/Audio.h, строка 1013 · prototype

```
const TArray<FName> & GetCompressedAudioFormatsToBuild()
```

Комментарий исходника

```
Brings loaded sounds up to date for the given platforms (or all platforms), and also sets persistent variables to cover any newly loaded ones.

@param	Platform				Name of platform to cook for, or NULL if all platforms
```

<a id="sym-1366684"></a>

## FAudioAddressPattern::FindPatternTerminatorIndex

Source/Runtime/Engine/Public/Audio/AudioAddressPattern.h, строка 9 · prototype

```
int32 FAudioAddressPattern::FindPatternTerminatorIndex(const FString & Pattern,int32 PatternIter,TCHAR Terminator)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317104)

<a id="sym-1366685"></a>

## FAudioAddressPattern::GetInvalidChars

Source/Runtime/Engine/Public/Audio/AudioAddressPattern.h, строка 11 · prototype

```
const TArray<TCHAR> & FAudioAddressPattern::GetInvalidChars()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317105)

<a id="sym-1366686"></a>

## FAudioAddressPattern::GetPatternChars

Source/Runtime/Engine/Public/Audio/AudioAddressPattern.h, строка 12 · prototype

```
const TArray<TCHAR> & FAudioAddressPattern::GetPatternChars()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317106)

<a id="sym-1366687"></a>

## FAudioAddressPattern::BracePatternMatches

Source/Runtime/Engine/Public/Audio/AudioAddressPattern.h, строка 15 · prototype

```
bool FAudioAddressPattern::BracePatternMatches(const FString & Pattern,int32 PatternStartIndex,int32 PatternEndIndex,const FString & Part,int32 & PartIter)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317102)

<a id="sym-1366688"></a>

## FAudioAddressPattern::BracketPatternMatches

Source/Runtime/Engine/Public/Audio/AudioAddressPattern.h, строка 16 · prototype

```
bool FAudioAddressPattern::BracketPatternMatches(const FString & Pattern,int32 PatternStartIndex,int32 PatternEndIndex,TCHAR MatchChar)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317103)

<a id="sym-1366689"></a>

## FAudioAddressPattern::IsValidPatternPart

Source/Runtime/Engine/Public/Audio/AudioAddressPattern.h, строка 17 · prototype

```
bool FAudioAddressPattern::IsValidPatternPart(const FString & Part)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317107)

<a id="sym-1366690"></a>

## FAudioAddressPattern::IsValidPattern

Source/Runtime/Engine/Public/Audio/AudioAddressPattern.h, строка 18 · prototype

```
bool FAudioAddressPattern::IsValidPattern(const TArray<FString> & InContainers,const FString & InMethod)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317108)

<a id="sym-1366691"></a>

## FAudioAddressPattern::IsValidPath

Source/Runtime/Engine/Public/Audio/AudioAddressPattern.h, строка 19 · prototype

```
bool FAudioAddressPattern::IsValidPath(const FString & Path,bool bInvalidateSeparator)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317109)

<a id="sym-1366692"></a>

## FAudioAddressPattern::PartsMatch

Source/Runtime/Engine/Public/Audio/AudioAddressPattern.h, строка 20 · prototype

```
bool FAudioAddressPattern::PartsMatch(const FString & Pattern,const FString & Part)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317110)

<a id="sym-1366693"></a>

## FAudioAddressPattern::WildPatternMatches

Source/Runtime/Engine/Public/Audio/AudioAddressPattern.h, строка 21 · prototype

```
bool FAudioAddressPattern::WildPatternMatches(const FString & Pattern,int32 & PatternIter,const FString & Part,int32 & PartIter)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317111)

<a id="sym-1366694"></a>

## Audio::ShortEnumString

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 12 · function

```
const TCHAR * Audio::ShortEnumString(const TCHAR * InString)
```

AST · строки 12–19

```
14 Если (const TCHAR* DoubleColon = FCString::Strstr(InString, TEXT("::")))
16   Возвращает DoubleColon + 2
18 Возвращает InString
```

<a id="sym-1366695"></a>

## Audio::MatchesLogFilter

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 22 · function

```
bool Audio::MatchesLogFilter(const TCHAR * InName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-1366696"></a>

## Audio::MatchesLogFilter

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 24 · prototype

```
bool Audio::MatchesLogFilter(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317177)

<a id="sym-1366697"></a>

## Audio::MatchesLogFilter

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 27 · function

```
bool Audio::MatchesLogFilter(const FName & InName)
```

AST · строки 27–34

```
29 Ветка препроцессора — #if UE_BUILD_SHIPPING
30   Возвращает false
31   Ветка препроцессора — #else
32     Возвращает MatchesLogFilter(*InName.ToString())
```

<a id="sym-1366698"></a>

## Audio::FAudioDebugger::FAudioDebugger

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 72 · prototype

```
Audio::FAudioDebugger::FAudioDebugger()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317208)

<a id="sym-1366699"></a>

## Audio::FAudioDebugger::FDebugNames::FDebugNames

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 90 · function

```
Audio::FAudioDebugger::FDebugNames::FDebugNames()
```

AST · строки 90–92

```
91 Инициализирует — : bDebugSoundName(false)
92 Пустое тело функции.
```

<a id="sym-1366700"></a>

## Audio::FAudioDebugger::DrawDebugInfo

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 95 · prototype

```
void Audio::FAudioDebugger::DrawDebugInfo(const FSoundSource & SoundSource)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317232)

<a id="sym-1366701"></a>

## Audio::FAudioDebugger::DrawDebugInfo

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 96 · prototype

```
void Audio::FAudioDebugger::DrawDebugInfo(const FActiveSound & ActiveSound,const TArray<FWaveInstance * > & ThisSoundsWaveInstances,const float DeltaTime)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317234)

<a id="sym-1366702"></a>

## Audio::FAudioDebugger::DrawDebugInfo

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 97 · prototype

```
void Audio::FAudioDebugger::DrawDebugInfo(UWorld & World,const TArray<FListener> & Listeners)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317236)

<a id="sym-1366703"></a>

## Audio::FAudioDebugger::DrawDebugInfo

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 98 · prototype

```
void Audio::FAudioDebugger::DrawDebugInfo(const FAudioVirtualLoop & VirtualLoop)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317238)

<a id="sym-1366704"></a>

## Audio::FAudioDebugger::DrawDebugStats

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 99 · prototype

```
int32 Audio::FAudioDebugger::DrawDebugStats(UWorld & World,FViewport * Viewport,FCanvas * Canvas,int32 Y)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317240)

<a id="sym-1366705"></a>

## Audio::FAudioDebugger::DrawDebugStatsEnabled

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 100 · prototype

```
bool Audio::FAudioDebugger::DrawDebugStatsEnabled()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317241)

<a id="sym-1366706"></a>

## Audio::FAudioDebugger::PostStatModulatorHelp

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 101 · prototype

```
bool Audio::FAudioDebugger::PostStatModulatorHelp(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317271)

<a id="sym-1366707"></a>

## Audio::FAudioDebugger::RenderStatCues

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 102 · prototype

```
int32 Audio::FAudioDebugger::RenderStatCues(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317247)

<a id="sym-1366708"></a>

## Audio::FAudioDebugger::RenderStatMixes

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 103 · prototype

```
int32 Audio::FAudioDebugger::RenderStatMixes(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317248)

<a id="sym-1366709"></a>

## Audio::FAudioDebugger::RenderStatModulators

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 104 · prototype

```
int32 Audio::FAudioDebugger::RenderStatModulators(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317249)

<a id="sym-1366710"></a>

## Audio::FAudioDebugger::RenderStatReverb

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 105 · prototype

```
int32 Audio::FAudioDebugger::RenderStatReverb(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317250)

<a id="sym-1366711"></a>

## Audio::FAudioDebugger::RenderStatSounds

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 106 · prototype

```
int32 Audio::FAudioDebugger::RenderStatSounds(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317251)

<a id="sym-1366712"></a>

## Audio::FAudioDebugger::RenderStatWaves

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 107 · prototype

```
int32 Audio::FAudioDebugger::RenderStatWaves(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317259)

<a id="sym-1366713"></a>

## Audio::FAudioDebugger::RenderStatStreaming

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 108 · prototype

```
int32 Audio::FAudioDebugger::RenderStatStreaming(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317261)

<a id="sym-1366714"></a>

## Audio::FAudioDebugger::RemoveDevice

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 109 · prototype

```
void Audio::FAudioDebugger::RemoveDevice(const FAudioDevice & AudioDevice)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317262)

<a id="sym-1366715"></a>

## Audio::FAudioDebugger::ResolveDesiredStats

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 110 · prototype

```
void Audio::FAudioDebugger::ResolveDesiredStats(FViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317245)

<a id="sym-1366716"></a>

## Audio::FAudioDebugger::SendUpdateResultsToGameThread

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 111 · prototype

```
void Audio::FAudioDebugger::SendUpdateResultsToGameThread(const FAudioDevice & AudioDevice,const int32 FirstActiveIndex)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317272)

<a id="sym-1366717"></a>

## Audio::FAudioDebugger::UpdateAudibleInactiveSounds

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 112 · prototype

```
void Audio::FAudioDebugger::UpdateAudibleInactiveSounds(const uint32 FirstIndex,const TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317274)

<a id="sym-1366718"></a>

## Audio::FAudioDebugger::LogSubtitle

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 113 · prototype

```
void Audio::FAudioDebugger::LogSubtitle(const TCHAR * InCmd,USoundWave & InSoundWave)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317293)

<a id="sym-1366719"></a>

## Audio::FAudioDebugger::ClearStats

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 114 · prototype

```
void Audio::FAudioDebugger::ClearStats(const FName StatsToToggle,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317263)

<a id="sym-1366720"></a>

## Audio::FAudioDebugger::SetStats

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 115 · prototype

```
void Audio::FAudioDebugger::SetStats(const TSet<FName> & StatsToToggle,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317267)

<a id="sym-1366721"></a>

## Audio::FAudioDebugger::IsVirtualLoopVisualizeEnabled

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 117 · prototype

```
bool Audio::FAudioDebugger::IsVirtualLoopVisualizeEnabled()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317212)

<a id="sym-1366722"></a>

## Audio::FAudioDebugger::ClearMutesAndSolos

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 119 · prototype

```
void Audio::FAudioDebugger::ClearMutesAndSolos()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317275)

<a id="sym-1366723"></a>

## Audio::FAudioDebugger::IsMuteOrSoloActive

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 120 · prototype

```
bool Audio::FAudioDebugger::IsMuteOrSoloActive() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317277)

<a id="sym-1366724"></a>

## Audio::FAudioDebugger::IsSubmixMuteOrSoloActive

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 121 · prototype

```
bool Audio::FAudioDebugger::IsSubmixMuteOrSoloActive() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317278)

<a id="sym-1366725"></a>

## Audio::FAudioDebugger::DumpActiveSounds

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 122 · prototype

```
void Audio::FAudioDebugger::DumpActiveSounds() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317243)

<a id="sym-1366726"></a>

## Audio::FAudioDebugger::IsVisualizeDebug3dEnabled

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 124 · prototype

```
bool Audio::FAudioDebugger::IsVisualizeDebug3dEnabled() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317210)

<a id="sym-1366727"></a>

## Audio::FAudioDebugger::ToggleVisualizeDebug3dEnabled

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 125 · prototype

```
void Audio::FAudioDebugger::ToggleVisualizeDebug3dEnabled()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317211)

<a id="sym-1366728"></a>

## Audio::FAudioDebugger::OnBeginPIE

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 128 · prototype

```
void Audio::FAudioDebugger::OnBeginPIE()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317213)

<a id="sym-1366729"></a>

## Audio::FAudioDebugger::OnEndPIE

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 129 · prototype

```
void Audio::FAudioDebugger::OnEndPIE()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317214)

<a id="sym-1366730"></a>

## Audio::FAudioDebugger::QuerySoloMuteSoundClass

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 133 · prototype

```
void Audio::FAudioDebugger::QuerySoloMuteSoundClass(const FString & Name,bool & bOutIsSoloed,bool & bOutIsMuted,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317215)

Комментарий исходника

```
Evaluate Mute/Solos
```

<a id="sym-1366731"></a>

## Audio::FAudioDebugger::QuerySoloMuteSoundWave

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 134 · prototype

```
void Audio::FAudioDebugger::QuerySoloMuteSoundWave(const FString & Name,bool & bOutIsSoloed,bool & bOutIsMuted,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317216)

<a id="sym-1366732"></a>

## Audio::FAudioDebugger::QuerySoloMuteSoundCue

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 135 · prototype

```
void Audio::FAudioDebugger::QuerySoloMuteSoundCue(const FString & Name,bool & bOutIsSoloed,bool & bOutIsMuted,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317217)

<a id="sym-1366733"></a>

## Audio::FAudioDebugger::QuerySoloMuteSubmix

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 136 · prototype

```
void Audio::FAudioDebugger::QuerySoloMuteSubmix(const FString & Name,bool & bOutIsSoloed,bool & bOutIsMuted,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317218)

<a id="sym-1366734"></a>

## Audio::FAudioDebugger::IsSoloSoundClass

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 139 · function

```
bool Audio::FAudioDebugger::IsSoloSoundClass(FName InName) const
```

Возвращает результат DebugNames.SoloSoundClass.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает DebugNames.SoloSoundClass.Contains(InName)
```

<a id="sym-1366735"></a>

## Audio::FAudioDebugger::IsSoloSoundWave

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 140 · function

```
bool Audio::FAudioDebugger::IsSoloSoundWave(FName InName) const
```

Возвращает результат DebugNames.SoloSoundWave.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает DebugNames.SoloSoundWave.Contains(InName)
```

<a id="sym-1366736"></a>

## Audio::FAudioDebugger::IsSoloSoundCue

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 141 · function

```
bool Audio::FAudioDebugger::IsSoloSoundCue(FName InName) const
```

Возвращает результат DebugNames.SoloSoundCue.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает DebugNames.SoloSoundCue.Contains(InName)
```

<a id="sym-1366737"></a>

## Audio::FAudioDebugger::IsSoloSubmix

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 142 · function

```
bool Audio::FAudioDebugger::IsSoloSubmix(FName InName) const
```

Возвращает результат DebugNames.SoloSubmix.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает DebugNames.SoloSubmix.Contains(InName)
```

<a id="sym-1366738"></a>

## Audio::FAudioDebugger::IsMuteSoundClass

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 143 · function

```
bool Audio::FAudioDebugger::IsMuteSoundClass(FName InName) const
```

Возвращает результат DebugNames.MuteSoundClass.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает DebugNames.MuteSoundClass.Contains(InName)
```

<a id="sym-1366739"></a>

## Audio::FAudioDebugger::IsMuteSoundWave

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 144 · function

```
bool Audio::FAudioDebugger::IsMuteSoundWave(FName InName) const
```

Возвращает результат DebugNames.MuteSoundWave.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает DebugNames.MuteSoundWave.Contains(InName)
```

<a id="sym-1366740"></a>

## Audio::FAudioDebugger::IsMuteSoundCue

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 145 · function

```
bool Audio::FAudioDebugger::IsMuteSoundCue(FName InName) const
```

Возвращает результат DebugNames.MuteSoundCue.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает DebugNames.MuteSoundCue.Contains(InName)
```

<a id="sym-1366741"></a>

## Audio::FAudioDebugger::IsMuteSubmix

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 146 · function

```
bool Audio::FAudioDebugger::IsMuteSubmix(FName InName) const
```

Возвращает результат DebugNames.MuteSubmix.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает DebugNames.MuteSubmix.Contains(InName)
```

<a id="sym-1366742"></a>

## Audio::FAudioDebugger::ToggleSoloSoundClass

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 149 · function

```
void Audio::FAudioDebugger::ToggleSoloSoundClass(FName InName,bool bExclusive=false)
```

Передаёт управление ToggleNameArray с аргументами InName, DebugNames.SoloSoundClass, bExclusive. Сам вызов записан как отдельная инструкция.

AST · строки 149–149

```
149 Вызывает ToggleNameArray(InName, DebugNames.SoloSoundClass, bExclusive)
```

<a id="sym-1366743"></a>

## Audio::FAudioDebugger::ToggleSoloSoundWave

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 150 · function

```
void Audio::FAudioDebugger::ToggleSoloSoundWave(FName InName,bool bExclusive=false)
```

Передаёт управление ToggleNameArray с аргументами InName, DebugNames.SoloSoundWave, bExclusive. Сам вызов записан как отдельная инструкция.

AST · строки 150–150

```
150 Вызывает ToggleNameArray(InName, DebugNames.SoloSoundWave, bExclusive)
```

<a id="sym-1366744"></a>

## Audio::FAudioDebugger::ToggleSoloSoundCue

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 151 · function

```
void Audio::FAudioDebugger::ToggleSoloSoundCue(FName InName,bool bExclusive=false)
```

Передаёт управление ToggleNameArray с аргументами InName, DebugNames.SoloSoundCue, bExclusive. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает ToggleNameArray(InName, DebugNames.SoloSoundCue, bExclusive)
```

<a id="sym-1366745"></a>

## Audio::FAudioDebugger::ToggleMuteSoundClass

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 152 · function

```
void Audio::FAudioDebugger::ToggleMuteSoundClass(FName InName,bool bExclusive=false)
```

Передаёт управление ToggleNameArray с аргументами InName, DebugNames.MuteSoundClass, bExclusive. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает ToggleNameArray(InName, DebugNames.MuteSoundClass, bExclusive)
```

<a id="sym-1366746"></a>

## Audio::FAudioDebugger::ToggleMuteSoundWave

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 153 · function

```
void Audio::FAudioDebugger::ToggleMuteSoundWave(FName InName,bool bExclusive=false)
```

Передаёт управление ToggleNameArray с аргументами InName, DebugNames.MuteSoundWave, bExclusive. Сам вызов записан как отдельная инструкция.

AST · строки 153–153

```
153 Вызывает ToggleNameArray(InName, DebugNames.MuteSoundWave, bExclusive)
```

<a id="sym-1366747"></a>

## Audio::FAudioDebugger::ToggleMuteSoundCue

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 154 · function

```
void Audio::FAudioDebugger::ToggleMuteSoundCue(FName InName,bool bExclusive=false)
```

Передаёт управление ToggleNameArray с аргументами InName, DebugNames.MuteSoundCue, bExclusive. Сам вызов записан как отдельная инструкция.

AST · строки 154–154

```
154 Вызывает ToggleNameArray(InName, DebugNames.MuteSoundCue, bExclusive)
```

<a id="sym-1366748"></a>

## Audio::FAudioDebugger::SetMuteSoundCue

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 157 · function

```
void Audio::FAudioDebugger::SetMuteSoundCue(FName InName,bool bInOnOff)
```

Передаёт управление SetNameArray с аргументами InName, DebugNames.MuteSoundCue, bInOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 157–157

```
157 Вызывает SetNameArray(InName, DebugNames.MuteSoundCue, bInOnOff)
```

<a id="sym-1366749"></a>

## Audio::FAudioDebugger::SetMuteSoundWave

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 158 · function

```
void Audio::FAudioDebugger::SetMuteSoundWave(FName InName,bool bInOnOff)
```

Передаёт управление SetNameArray с аргументами InName, DebugNames.MuteSoundWave, bInOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 158–158

```
158 Вызывает SetNameArray(InName, DebugNames.MuteSoundWave, bInOnOff)
```

<a id="sym-1366750"></a>

## Audio::FAudioDebugger::SetSoloSoundCue

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 159 · function

```
void Audio::FAudioDebugger::SetSoloSoundCue(FName InName,bool bInOnOff)
```

Передаёт управление SetNameArray с аргументами InName, DebugNames.SoloSoundCue, bInOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 159–159

```
159 Вызывает SetNameArray(InName, DebugNames.SoloSoundCue, bInOnOff)
```

<a id="sym-1366751"></a>

## Audio::FAudioDebugger::SetSoloSoundWave

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 160 · function

```
void Audio::FAudioDebugger::SetSoloSoundWave(FName InName,bool bInOnOff)
```

Передаёт управление SetNameArray с аргументами InName, DebugNames.SoloSoundWave, bInOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 160–160

```
160 Вызывает SetNameArray(InName, DebugNames.SoloSoundWave, bInOnOff)
```

<a id="sym-1366752"></a>

## Audio::FAudioDebugger::ToggleSoloSubmixChain

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 166 · prototype

```
void Audio::FAudioDebugger::ToggleSoloSubmixChain(const FName InSubmixName)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317279)

Комментарий исходника

```
Submix chain solo/mute. (game thread)
Recomputes the solo chain by walking the USoundSubmix hierarchy from explicitly soloed submixes.
Submixes linked to explicitly soloed submixes in the USoundSubmix hierarchy are implicitly soloed.
Explicitly-muted submixes are excluded from the implicit-solo chain.
```

<a id="sym-1366753"></a>

## Audio::FAudioDebugger::SetSoloSubmixChain

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 167 · prototype

```
void Audio::FAudioDebugger::SetSoloSubmixChain(const FName InSubmixName,const bool bInSolo)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317280)

<a id="sym-1366754"></a>

## Audio::FAudioDebugger::ToggleMuteSubmix

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 169 · prototype

```
void Audio::FAudioDebugger::ToggleMuteSubmix(const FName InSubmixName)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317281)

<a id="sym-1366755"></a>

## Audio::FAudioDebugger::SetMuteSubmix

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 170 · prototype

```
void Audio::FAudioDebugger::SetMuteSubmix(const FName InSubmixName,const bool bInMute)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317282)

<a id="sym-1366756"></a>

## Audio::FAudioDebugger::ClearSubmixMuteSoloState

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 172 · prototype

```
void Audio::FAudioDebugger::ClearSubmixMuteSoloState()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317283)

<a id="sym-1366757"></a>

## Audio::FAudioDebugger::IsSubmixExplicitlySoloed

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 173 · prototype

```
bool Audio::FAudioDebugger::IsSubmixExplicitlySoloed(const FName InSubmixName) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317285)

<a id="sym-1366758"></a>

## Audio::FAudioDebugger::IsSubmixExplicitlyMuted

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 174 · prototype

```
bool Audio::FAudioDebugger::IsSubmixExplicitlyMuted(const FName InSubmixName) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317286)

<a id="sym-1366759"></a>

## Audio::FAudioDebugger::SetAudioMixerDebugSound

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 176 · prototype

```
void Audio::FAudioDebugger::SetAudioMixerDebugSound(const TCHAR * SoundName)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317223)

<a id="sym-1366760"></a>

## Audio::FAudioDebugger::SetAudioDebugSound

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 177 · prototype

```
void Audio::FAudioDebugger::SetAudioDebugSound(const TCHAR * SoundName)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317225)

<a id="sym-1366761"></a>

## Audio::FAudioDebugger::GetAudioMixerDebugSoundName

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 179 · prototype

```
const FString & Audio::FAudioDebugger::GetAudioMixerDebugSoundName() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317227)

<a id="sym-1366762"></a>

## Audio::FAudioDebugger::GetAudioDebugSound

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 180 · prototype

```
bool Audio::FAudioDebugger::GetAudioDebugSound(FString & OutDebugSound)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317228)

<a id="sym-1366763"></a>

## Audio::FAudioDebugger::DrawDebugStatsInternal

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 183 · prototype

```
int32 Audio::FAudioDebugger::DrawDebugStatsInternal(UWorld & World,FViewport & Viewport,FCanvas * Canvas,int32 InY)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317242)

<a id="sym-1366764"></a>

## Audio::FAudioDebugger::SetNameArray

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 184 · prototype

```
void Audio::FAudioDebugger::SetNameArray(FName InName,TArray<FName> & InNameArray,bool bOnOff)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317219)

<a id="sym-1366765"></a>

## Audio::FAudioDebugger::ToggleNameArray

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 185 · prototype

```
void Audio::FAudioDebugger::ToggleNameArray(FName InName,TArray<FName> & NameArray,bool bExclusive)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317221)

<a id="sym-1366766"></a>

## Audio::FAudioDebugger::ExecuteCmdOnAudioThread

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 186 · prototype

```
void Audio::FAudioDebugger::ExecuteCmdOnAudioThread(TFunction<void ()> Cmd)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317229)

<a id="sym-1366767"></a>

## Audio::FAudioDebugger::GetDebugSoloMuteStateX

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 188 · prototype

```
void Audio::FAudioDebugger::GetDebugSoloMuteStateX(const FString & Name,const TArray<FName> & Solos,const TArray<FName> & Mutes,bool & bOutIsSoloed,bool & bOutIsMuted,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317230)

<a id="sym-1366768"></a>

## Audio::FAudioDebugger::ClearStats

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 192 · prototype

```
void Audio::FAudioDebugger::ClearStats(FDeviceId DeviceId,FName StatsToClear)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317265)

<a id="sym-1366769"></a>

## Audio::FAudioDebugger::SetStats

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 194 · prototype

```
void Audio::FAudioDebugger::SetStats(FDeviceId DeviceId,const TSet<FName> & StatsToSet)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317269)

<a id="sym-1366770"></a>

## Audio::FAudioDebugger::ToggleStats

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 196 · prototype

```
bool Audio::FAudioDebugger::ToggleStats(UWorld * World,const TSet<FName> & StatToToggle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1366771"></a>

## Audio::FAudioDebugger::ToggleStats

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 197 · prototype

```
void Audio::FAudioDebugger::ToggleStats(FDeviceId DeviceId,const TSet<FName> & StatsToToggle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1366772"></a>

## Audio::FAudioDebugger::RefreshComputedSubmixMuteSoloChain

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 199 · prototype

```
void Audio::FAudioDebugger::RefreshComputedSubmixMuteSoloChain()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317288)

<a id="sym-1366773"></a>

## Audio::FAudioDebugger::ProcessExplicitlySoloedSubmixChains

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 200 · prototype

```
void Audio::FAudioDebugger::ProcessExplicitlySoloedSubmixChains(const TObjectPtr<USoundSubmix> & InMainSubmix,const TObjectPtr<USoundSubmix> & InBaseDefaultSubmix,TSet<FName> & OutComputedSoloNames)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317290)

<a id="sym-1366774"></a>

## Audio::FAudioDebugger::ProcessExplicitlySoloedMainSubmixChains

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 201 · prototype

```
void Audio::FAudioDebugger::ProcessExplicitlySoloedMainSubmixChains(const TObjectPtr<USoundSubmix> & InMainSubmix,const TObjectPtr<USoundSubmix> & InBaseDefaultSubmix,TSet<FName> & OutComputedSoloNames)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317291)

<a id="sym-1366775"></a>

## Audio::FAudioDebugger::AddImplicitSolosFromHierarchy

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 202 · prototype

```
void Audio::FAudioDebugger::AddImplicitSolosFromHierarchy(const TObjectPtr<USoundSubmix> & InSubmix,const TObjectPtr<USoundSubmix> & InMainSubmix,const TObjectPtr<USoundSubmix> & InBaseDefaultSubmix,TSet<FName> & OutComputedSoloNames)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317292)

<a id="sym-1366776"></a>

## Audio::FAudioDebugger::CollectSubmixHierarchyNames

Source/Runtime/Engine/Public/Audio/AudioDebug.h, строка 203 · prototype

```
void Audio::FAudioDebugger::CollectSubmixHierarchyNames(const TObjectPtr<USoundSubmix> & InSubmix,const TObjectPtr<USoundSubmix> & InMainSubmix,const TObjectPtr<USoundSubmix> & InBaseDefaultSubmix,TSet<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317287)

<a id="sym-1366777"></a>

## Audio::FTabularRenderHelper::FTabularRenderHelper

Source/Runtime/Engine/Public/Audio/AudioDebugDraw.h, строка 14 · prototype

```
Audio::FTabularRenderHelper::FTabularRenderHelper()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366778"></a>

## Audio::FTabularRenderHelper::Draw

Source/Runtime/Engine/Public/Audio/AudioDebugDraw.h, строка 16 · function

```
void Audio::FTabularRenderHelper::Draw(FCanvas * Canvas,int32 X,int32 Y) const
```

AST · строки 16–21

```
18 Вызывает DrawHeaders(Canvas,X,Y, HeaderColor)
19 Обновляет Y операцией += с Font->GetMaxCharHeight()
20 Вызывает DrawRows(Canvas,X,Y, RowColor)
```

<a id="sym-1366779"></a>

## Audio::FTabularRenderHelper::AddRow

Source/Runtime/Engine/Public/Audio/AudioDebugDraw.h, строка 24 · function

```
void Audio::FTabularRenderHelper::AddRow(const TArray<FItem> & Items)
```

AST · строки 24–34

```
26 Цикл — for(int32 i = 0; i < Items.Num(); ++i)
28   Если (Cols.IsValidIndex(i))
30     Вызывает Cols[i].Items.Add(Items[i].Text)
31     Вызывает Cols[i].Colors.Add(Items[i].Color)
```

<a id="sym-1366780"></a>

## Audio::FTabularRenderHelper::AddCol

Source/Runtime/Engine/Public/Audio/AudioDebugDraw.h, строка 35 · function

```
void Audio::FTabularRenderHelper::AddCol(FString Text,int32 WidthInChars=0)
```

AST · строки 35–42

```
37 Записывает в WidthInChars значение !WidthInChars ? Text.Len() : WidthInChars
38 Записывает в Text значение Text.LeftPad(WidthInChars)
39 Объявляет — int32 X,Y;
40 Вызывает StringSize(Font, X, Y, *Text)
41 Вызывает Cols.Add({Text, X})
```

<a id="sym-1366781"></a>

## Audio::FTabularRenderHelper::RightJustify

Source/Runtime/Engine/Public/Audio/AudioDebugDraw.h, строка 56 · function

```
void Audio::FTabularRenderHelper::RightJustify(FCanvas * Canvas,const int32 X,const int32 Y,const int32 InterColumnOffset,TCHAR const * Text,FLinearColor const & Color) const
```

AST · строки 56–61

```
58 Объявляет — int32 SizeX, SizeY;
59 Вызывает StringSize(Font, SizeX, SizeY, Text)
60 Вызывает Canvas->DrawShadowedString(X + InterColumnOffset - SizeX, Y, Text, Font, Color)
```

<a id="sym-1366782"></a>

## Audio::FTabularRenderHelper::DrawHeaders

Source/Runtime/Engine/Public/Audio/AudioDebugDraw.h, строка 62 · function

```
void Audio::FTabularRenderHelper::DrawHeaders(FCanvas * Canvas,int32 X,int32 Y,const FLinearColor & Color) const
```

AST · строки 62–69

```
64 Перебор — for (const FCol& i : Cols)
66   Вызывает RightJustify(Canvas,X,Y,i.Width,*i.Header, Color)
67   Обновляет X операцией += с i.Width
```

<a id="sym-1366783"></a>

## Audio::FTabularRenderHelper::DrawRows

Source/Runtime/Engine/Public/Audio/AudioDebugDraw.h, строка 70 · function

```
void Audio::FTabularRenderHelper::DrawRows(FCanvas * Canvas,const int32 InX,const int32 InY,const FLinearColor & Color) const
```

AST · строки 70–88

```
72 Объявляет — int32 Line=0;
73 Объявляет — const int32 MaxY = Canvas->GetParentCanvasSize().Y;
74 Цикл — for (int32 Y=InY; Y < MaxY; Y+=Font->GetMaxCharHeight(), ++Line)
77   Объявляет — int32 X=InX;
78   Перебор — for (const FCol& i : Cols)
80     Объявляет — const FLinearColor C = i.Colors.IsValidIndex(Line) ? i.Colors[Line] : Color;
81     Если (i.Items.IsValidIndex(Line))
83       Вызывает RightJustify(Canvas,X,Y,i.Width,*i.Items[Line], C)
85     Обновляет X операцией += с i.Width
```

<a id="sym-1366784"></a>

## IAudioPanelWidgetInterface::GetEditorName

Source/Runtime/Engine/Public/Audio/AudioPanelWidgetInterface.h, строка 25 · prototype

```
FText IAudioPanelWidgetInterface::GetEditorName()
```

Явное объявление · строки 25–25

```
25 Объявляет событие IAudioPanelWidgetInterface::GetEditorName для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1366785"></a>

## IAudioPanelWidgetInterface::GetIconBrushName

Source/Runtime/Engine/Public/Audio/AudioPanelWidgetInterface.h, строка 28 · prototype

```
FName IAudioPanelWidgetInterface::GetIconBrushName()
```

Явное объявление · строки 28–28

```
28 Объявляет событие IAudioPanelWidgetInterface::GetIconBrushName для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1366786"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/Audio/AudioTimingLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioTiming,Error,Error)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Dial back the compiled verbosity in shipping
```

<a id="sym-1366787"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/Audio/AudioTimingLog.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioTiming,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1366788"></a>

## Audio::Trace::Util::GetSoundBaseAssetName

Source/Runtime/Engine/Public/Audio/AudioTraceUtil.h, строка 16 · prototype

```
FString Audio::Trace::Util::GetSoundBaseAssetName(const TObjectPtr<UClass> SoundClass)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317115)

<a id="sym-1366789"></a>

## Audio::Trace::Util::GetAudioComponentName

Source/Runtime/Engine/Public/Audio/AudioTraceUtil.h, строка 17 · prototype

```
FString Audio::Trace::Util::GetAudioComponentName(const FActiveSound & InActiveSound)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317114)

<a id="sym-1366790"></a>

## Audio::Trace::Util::GetOwnerActorLabel

Source/Runtime/Engine/Public/Audio/AudioTraceUtil.h, строка 18 · prototype

```
FString Audio::Trace::Util::GetOwnerActorLabel(const FActiveSound & InActiveSound)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317116)

<a id="sym-1366791"></a>

## Audio::Trace::Util::GetOwnerActorIconName

Source/Runtime/Engine/Public/Audio/AudioTraceUtil.h, строка 19 · prototype

```
FName Audio::Trace::Util::GetOwnerActorIconName(const FActiveSound & InActiveSound)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317117)

<a id="sym-1366792"></a>

## Audio::Trace::Util::GetSoundObjectPointer

Source/Runtime/Engine/Public/Audio/AudioTraceUtil.h, строка 20 · prototype

```
TObjectPtr<UObject> Audio::Trace::Util::GetSoundObjectPointer(const FActiveSound & InActiveSound)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317118)

<a id="sym-1366793"></a>

## Audio::Trace::EventLog::SendActiveSoundEvent

Source/Runtime/Engine/Public/Audio/AudioTraceUtil.h, строка 27 · prototype

```
void Audio::Trace::EventLog::SendActiveSoundEvent(const FActiveSound & InActiveSound,const FString & Event)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317119)

Комментарий исходника

```
Add an entry to the Audio Insights Event Log that related to an Active Sound
Event may be customized to post custom event types to the Event Log
```

<a id="sym-1366794"></a>

## Audio::Trace::EventLog::SendEvent

Source/Runtime/Engine/Public/Audio/AudioTraceUtil.h, строка 30 · prototype

```
void Audio::Trace::EventLog::SendEvent(const Audio::FDeviceId AudioDeviceID,const FString & Event,const uint32 AudioObjectID=INDEX_NONE,const FString & AssetPath=FString (),const FString & ActorLabel=FString (),const FString & ActorIconName=FString (),const FString & SoundClassName=FString (),const FString & AudioComponentName=FString ())
```

[Разбор связанной реализации](symbols-1318.md#sym-1317120)

Комментарий исходника

```
Add an entry to the Audio Insights Event Log
```

<a id="sym-1366795"></a>

## UAudioWidgetSubsystem::GetBlueprintAssetData

Source/Runtime/Engine/Public/Audio/AudioWidgetSubsystem.h, строка 30 · prototype

```
const TArray<FAssetData> UAudioWidgetSubsystem::GetBlueprintAssetData(UClass * InInterfaceClass)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317122)

<a id="sym-1366796"></a>

## UAudioWidgetSubsystem::ImplementsInterface

Source/Runtime/Engine/Public/Audio/AudioWidgetSubsystem.h, строка 31 · prototype

```
bool UAudioWidgetSubsystem::ImplementsInterface(const FAssetData & InAssetData,UClass * InInterfaceClass)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317124)

<a id="sym-1366797"></a>

## UAudioWidgetSubsystem::CreateUserWidgets

Source/Runtime/Engine/Public/Audio/AudioWidgetSubsystem.h, строка 35 · prototype

```
TArray<UUserWidget * > UAudioWidgetSubsystem::CreateUserWidgets(UWorld & InWorld,TSubclassOf<UInterface> InWidgetInterface,TFunction<bool (UUserWidget *)> FilterFunction=TFunction<bool (UUserWidget *)> (),TFunction<bool (UBlueprint *)> BlueprintFilterFunction=TFunction<bool (UBlueprint *)> ()) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317121)

Комментарий исходника

```
Returns user widgets that implement a widget interface of the given subclass and optionally, filters and returns only those which pass the provided filter function.
```

<a id="sym-1366798"></a>

## ISoundHandleOwner::~ISoundHandleOwner

Source/Runtime/Engine/Public/Audio/ISoundHandleOwner.h, строка 15 · prototype

```
ISoundHandleOwner::~ISoundHandleOwner()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366799"></a>

## ISoundHandleOwner::CreateSoundHandle

Source/Runtime/Engine/Public/Audio/ISoundHandleOwner.h, строка 17 · function

```
Audio::EResult ISoundHandleOwner::CreateSoundHandle(USoundBase * Sound,Audio::FSoundHandleID & OutSoundHandleID)
```

AST · строки 17–34

```
19 Если (Sound)
21   Перебор — for(ISoundHandleSystem* Interface : ISoundHandleSystem::GetRegisteredInterfaces())
23     Записывает в OutSoundHandleID значение Interface->CreateSoundHandle(Sound, this)
24     Возвращает Audio::EResult::Success
27 Иначе
29   Вызывает UE_LOGF(LogAudio, Warning, "Couldn't create Sound Handle because we didn't pass through a valid sound!")
32 Вызывает UE_LOGF(LogAudio, Warning, "Couldn't create Sound Handle because we couldn't find any ISoundHandleSystems!")
33 Возвращает Audio::EResult::Failure
```

<a id="sym-1366800"></a>

## ISoundHandleOwner::OnSoundHandleRemoved

Source/Runtime/Engine/Public/Audio/ISoundHandleOwner.h, строка 40 · function

```
void ISoundHandleOwner::OnSoundHandleRemoved()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1366801"></a>

## ISoundHandleSystem::GetModularFeatureName

Source/Runtime/Engine/Public/Audio/ISoundHandleSystem.h, строка 32 · function

```
FName ISoundHandleSystem::GetModularFeatureName()
```

AST · строки 32–36

```
34 Объявляет — static FName FeatureName = FName("SoundHandles");
35 Возвращает FeatureName
```

<a id="sym-1366802"></a>

## ISoundHandleSystem::~ISoundHandleSystem

Source/Runtime/Engine/Public/Audio/ISoundHandleSystem.h, строка 38 · prototype

```
ISoundHandleSystem::~ISoundHandleSystem()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366803"></a>

## ISoundHandleSystem::CreateSoundHandle

Source/Runtime/Engine/Public/Audio/ISoundHandleSystem.h, строка 48 · function

```
Audio::FSoundHandleID ISoundHandleSystem::CreateSoundHandle(USoundBase * Sound,ISoundHandleOwner * Owner)
```

AST · строки 48–48

```
48 Возвращает INDEX_NONE
```

<a id="sym-1366804"></a>

## ISoundHandleSystem::SetTransform

Source/Runtime/Engine/Public/Audio/ISoundHandleSystem.h, строка 56 · function

```
void ISoundHandleSystem::SetTransform(Audio::FSoundHandleID ID,const FTransform & Transform)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1366805"></a>

## ISoundHandleSystem::Play

Source/Runtime/Engine/Public/Audio/ISoundHandleSystem.h, строка 63 · function

```
Audio::EResult ISoundHandleSystem::Play(Audio::FSoundHandleID ID)
```

AST · строки 63–63

```
63 Возвращает Audio::EResult::NotImplemented
```

<a id="sym-1366806"></a>

## ISoundHandleSystem::Stop

Source/Runtime/Engine/Public/Audio/ISoundHandleSystem.h, строка 70 · function

```
void ISoundHandleSystem::Stop(Audio::FSoundHandleID ID)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1366807"></a>

## ISoundHandleSystem::GetRegisteredInterfaces

Source/Runtime/Engine/Public/Audio/ISoundHandleSystem.h, строка 72 · function

```
TArray<ISoundHandleSystem * > ISoundHandleSystem::GetRegisteredInterfaces()
```

AST · строки 72–79

```
75 Вызывает IModularFeatures::Get().LockModularFeatureList()
76 Объявляет — TArray<ISoundHandleSystem*> RegisteredInterfaces = IModularFeatures::Get().GetModularFeatureImplementations<ISoundHandleSystem>(GetModularFeatureName());
77 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
78 Возвращает RegisteredInterfaces
```

<a id="sym-1366808"></a>

## ISoundEffectPresetWidgetInterface::GetClass

Source/Runtime/Engine/Public/Audio/SoundEffectPresetWidgetInterface.h, строка 30 · prototype

```
TSubclassOf<USoundEffectPreset> ISoundEffectPresetWidgetInterface::GetClass()
```

Явное объявление · строки 30–30

```
30 Объявляет событие ISoundEffectPresetWidgetInterface::GetClass для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1366809"></a>

## ISoundEffectPresetWidgetInterface::OnConstructed

Source/Runtime/Engine/Public/Audio/SoundEffectPresetWidgetInterface.h, строка 34 · prototype

```
void ISoundEffectPresetWidgetInterface::OnConstructed(USoundEffectPreset * Preset)
```

Явное объявление · строки 34–34

```
34 Объявляет событие ISoundEffectPresetWidgetInterface::OnConstructed для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1366810"></a>

## ISoundEffectPresetWidgetInterface::OnPropertyChanged

Source/Runtime/Engine/Public/Audio/SoundEffectPresetWidgetInterface.h, строка 38 · prototype

```
void ISoundEffectPresetWidgetInterface::OnPropertyChanged(USoundEffectPreset * Preset,FName PropertyName)
```

Явное объявление · строки 38–38

```
38 Объявляет событие ISoundEffectPresetWidgetInterface::OnPropertyChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1366811"></a>

## ISoundParameterControllerInterface::ResetParameters

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 30 · prototype

```
void ISoundParameterControllerInterface::ResetParameters()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317126)

Комментарий исходника

```
IAudioParameterControllerInterface
```

<a id="sym-1366812"></a>

## ISoundParameterControllerInterface::SetTriggerParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 32 · prototype

```
void ISoundParameterControllerInterface::SetTriggerParameter(FName InName)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317128)

<a id="sym-1366813"></a>

## ISoundParameterControllerInterface::SetBoolParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 33 · prototype

```
void ISoundParameterControllerInterface::SetBoolParameter(FName InName,bool InBool)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317130)

<a id="sym-1366814"></a>

## ISoundParameterControllerInterface::SetBoolArrayParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 34 · prototype

```
void ISoundParameterControllerInterface::SetBoolArrayParameter(FName InName,const TArray<bool> & InValue)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317131)

<a id="sym-1366815"></a>

## ISoundParameterControllerInterface::SetIntParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 35 · prototype

```
void ISoundParameterControllerInterface::SetIntParameter(FName InName,int32 InInt)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317132)

<a id="sym-1366816"></a>

## ISoundParameterControllerInterface::SetIntArrayParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 36 · prototype

```
void ISoundParameterControllerInterface::SetIntArrayParameter(FName InName,const TArray<int32> & InValue)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317133)

<a id="sym-1366817"></a>

## ISoundParameterControllerInterface::SetFloatParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 37 · prototype

```
void ISoundParameterControllerInterface::SetFloatParameter(FName InName,float InFloat)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317134)

<a id="sym-1366818"></a>

## ISoundParameterControllerInterface::SetFloatArrayParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 38 · prototype

```
void ISoundParameterControllerInterface::SetFloatArrayParameter(FName InName,const TArray<float> & InValue)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317135)

<a id="sym-1366819"></a>

## ISoundParameterControllerInterface::SetStringParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 39 · prototype

```
void ISoundParameterControllerInterface::SetStringParameter(FName InName,const FString & InValue)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317136)

<a id="sym-1366820"></a>

## ISoundParameterControllerInterface::SetStringArrayParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 40 · prototype

```
void ISoundParameterControllerInterface::SetStringArrayParameter(FName InName,const TArray<FString> & InValue)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317137)

<a id="sym-1366821"></a>

## ISoundParameterControllerInterface::SetObjectParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 41 · prototype

```
void ISoundParameterControllerInterface::SetObjectParameter(FName InName,UObject * InValue)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317138)

<a id="sym-1366822"></a>

## ISoundParameterControllerInterface::SetObjectArrayParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 42 · prototype

```
void ISoundParameterControllerInterface::SetObjectArrayParameter(FName InName,const TArray<UObject * > & InValue)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317139)

<a id="sym-1366823"></a>

## ISoundParameterControllerInterface::SetParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 44 · prototype

```
void ISoundParameterControllerInterface::SetParameter(FAudioParameter && InValue)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317140)

<a id="sym-1366824"></a>

## ISoundParameterControllerInterface::SetParameters

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 45 · prototype

```
void ISoundParameterControllerInterface::SetParameters(TArray<FAudioParameter> && InValues)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317141)

<a id="sym-1366825"></a>

## ISoundParameterControllerInterface::SetParameters_Blueprint

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 46 · prototype

```
void ISoundParameterControllerInterface::SetParameters_Blueprint(const TArray<FAudioParameter> & InValues)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317143)

<a id="sym-1366826"></a>

## ISoundParameterControllerInterface::GetAudioDevice

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 49 · prototype

```
FAudioDevice * ISoundParameterControllerInterface::GetAudioDevice() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366827"></a>

## ISoundParameterControllerInterface::GetInstanceOwnerID

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 52 · prototype

```
uint64 ISoundParameterControllerInterface::GetInstanceOwnerID() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366828"></a>

## ISoundParameterControllerInterface::GetInstanceParameters

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 55 · prototype

```
TArray<FAudioParameter> & ISoundParameterControllerInterface::GetInstanceParameters()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366829"></a>

## ISoundParameterControllerInterface::GetSound

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 58 · prototype

```
USoundBase * ISoundParameterControllerInterface::GetSound()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366830"></a>

## ISoundParameterControllerInterface::IsPlaying

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 60 · prototype

```
bool ISoundParameterControllerInterface::IsPlaying() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366831"></a>

## ISoundParameterControllerInterface::GetDisableParameterUpdatesWhilePlaying

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 62 · prototype

```
bool ISoundParameterControllerInterface::GetDisableParameterUpdatesWhilePlaying() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366832"></a>

## UAudioParameterConversionStatics::BooleanToAudioParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 72 · prototype

```
FAudioParameter UAudioParameterConversionStatics::BooleanToAudioParameter(FName Name,bool Bool)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317144)

<a id="sym-1366833"></a>

## UAudioParameterConversionStatics::FloatToAudioParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 75 · prototype

```
FAudioParameter UAudioParameterConversionStatics::FloatToAudioParameter(FName Name,float Float)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317145)

<a id="sym-1366834"></a>

## UAudioParameterConversionStatics::IntegerToAudioParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 78 · prototype

```
FAudioParameter UAudioParameterConversionStatics::IntegerToAudioParameter(FName Name,int32 Integer)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317146)

<a id="sym-1366835"></a>

## UAudioParameterConversionStatics::StringToAudioParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 81 · prototype

```
FAudioParameter UAudioParameterConversionStatics::StringToAudioParameter(FName Name,FString String)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317147)

<a id="sym-1366836"></a>

## UAudioParameterConversionStatics::ObjectToAudioParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 84 · prototype

```
FAudioParameter UAudioParameterConversionStatics::ObjectToAudioParameter(FName Name,UObject * Object)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317148)

<a id="sym-1366837"></a>

## UAudioParameterConversionStatics::BooleanArrayToAudioParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 87 · prototype

```
FAudioParameter UAudioParameterConversionStatics::BooleanArrayToAudioParameter(FName Name,TArray<bool> Bools)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317149)

<a id="sym-1366838"></a>

## UAudioParameterConversionStatics::FloatArrayToAudioParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 90 · prototype

```
FAudioParameter UAudioParameterConversionStatics::FloatArrayToAudioParameter(FName Name,TArray<float> Floats)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317150)

<a id="sym-1366839"></a>

## UAudioParameterConversionStatics::IntegerArrayToAudioParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 93 · prototype

```
FAudioParameter UAudioParameterConversionStatics::IntegerArrayToAudioParameter(FName Name,TArray<int32> Integers)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317151)

<a id="sym-1366840"></a>

## UAudioParameterConversionStatics::StringArrayToAudioParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 96 · prototype

```
FAudioParameter UAudioParameterConversionStatics::StringArrayToAudioParameter(FName Name,TArray<FString> Strings)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317152)

<a id="sym-1366841"></a>

## UAudioParameterConversionStatics::ObjectArrayToAudioParameter

Source/Runtime/Engine/Public/Audio/SoundParameterControllerInterface.h, строка 99 · prototype

```
FAudioParameter UAudioParameterConversionStatics::ObjectArrayToAudioParameter(FName Name,TArray<UObject * > Objects)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317153)

<a id="sym-1366842"></a>

## ISoundSubmixWidgetInterface::OnConstructed

Source/Runtime/Engine/Public/Audio/SoundSubmixWidgetInterface.h, строка 25 · prototype

```
void ISoundSubmixWidgetInterface::OnConstructed(USoundSubmixBase * SoundSubmix)
```

Явное объявление · строки 25–25

```
25 Объявляет событие ISoundSubmixWidgetInterface::OnConstructed для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1366843"></a>

## Audio::Analytics::RecordEvent_Usage

Source/Runtime/Engine/Public/AudioAnalytics.h, строка 18 · function

```
void Audio::Analytics::RecordEvent_Usage(FString && InEventName,const TArray<FAnalyticsEventAttribute> & InEventAttributes=TArray<FAnalyticsEventAttribute> ())
```

AST · строки 18–26

```
20 Ветка препроцессора — #ifdef UE_AUDIO_ENABLE_ANALYTICS
21   Если (FEngineAnalytics::IsAvailable())
23     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Audio.Usage.") + MoveTemp(InEventName), InEventAttributes)
```

<a id="sym-1366844"></a>

## FPlatformCompressionUtilities::GetCompressionDurationForCurrentPlatform

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 13 · prototype

```
float FPlatformCompressionUtilities::GetCompressionDurationForCurrentPlatform()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317173)

Комментарий исходника

```
Returns the Duration Threshold for the current platform if it is overridden, -1.0f otherwise.
```

<a id="sym-1366845"></a>

## FPlatformCompressionUtilities::GetTargetSampleRateForPlatform

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 16 · prototype

```
float FPlatformCompressionUtilities::GetTargetSampleRateForPlatform(ESoundwaveSampleRateSettings InSampleRateLevel=ESoundwaveSampleRateSettings::High)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317174)

Комментарий исходника

```
Returns the sample rate for a given platform,
```

<a id="sym-1366846"></a>

## FPlatformCompressionUtilities::GetMaxPreloadedBranchesForCurrentPlatform

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 18 · prototype

```
int32 FPlatformCompressionUtilities::GetMaxPreloadedBranchesForCurrentPlatform()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317175)

<a id="sym-1366847"></a>

## FPlatformCompressionUtilities::GetQualityIndexOverrideForCurrentPlatform

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 20 · prototype

```
int32 FPlatformCompressionUtilities::GetQualityIndexOverrideForCurrentPlatform()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317176)

<a id="sym-1366848"></a>

## FPlatformCompressionUtilities::RecacheCookOverrides

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 22 · prototype

```
void FPlatformCompressionUtilities::RecacheCookOverrides()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317168)

<a id="sym-1366849"></a>

## FPlatformCompressionUtilities::GetCookOverrides

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 25 · prototype

```
const FPlatformAudioCookOverrides * FPlatformCompressionUtilities::GetCookOverrides(const TCHAR * PlatformName=nullptr,bool bForceRecache=false)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317169)

Комментарий исходника

```
null platformname means to use current platform
```

<a id="sym-1366850"></a>

## FPlatformCompressionUtilities::IsCurrentPlatformUsingStreamCaching

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 28 · function

```
bool FPlatformCompressionUtilities::IsCurrentPlatformUsingStreamCaching()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-1366851"></a>

## FPlatformCompressionUtilities::GetStreamCachingSettingsForCurrentPlatform

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 31 · prototype

```
const FAudioStreamCachingSettings & FPlatformCompressionUtilities::GetStreamCachingSettingsForCurrentPlatform()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317170)

Комментарий исходника

```
null platformname means to use current platform
```

<a id="sym-1366852"></a>

## FPlatformCompressionUtilities::BuildCachedStreamingManagerParams

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 34 · prototype

```
FCachedAudioStreamingManagerParams FPlatformCompressionUtilities::BuildCachedStreamingManagerParams()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317171)

Комментарий исходника

```
This is used at runtime to initialize FCachedAudioStreamingManager.
```

<a id="sym-1366853"></a>

## FPlatformCompressionUtilities::GetMaxChunkSizeForCookOverrides

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 37 · prototype

```
uint32 FPlatformCompressionUtilities::GetMaxChunkSizeForCookOverrides(const FPlatformAudioCookOverrides * InCompressionOverrides)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317172)

Комментарий исходника

```
This is used at runtime in BuildCachedStreamingManagerParams, as well as cooktime in FStreamedAudioCacheDerivedDataWorker::BuildStreamedAudio to split compressed audio.
```

<a id="sym-1366854"></a>

## FPlatformCompressionUtilities::AppendHash

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 40 · function

```
void FPlatformCompressionUtilities::AppendHash(FString & OutString,const TCHAR * InName,const HashType & InValueToHash)
```

AST · строки 40–43

```
42 Обновляет OutString операцией += с FString::Printf(TEXT("%s_%s_"), InName, ToCStr(LexToString(InValueToHash)))
```

<a id="sym-1366855"></a>

## FPlatformCompressionUtilities::GetRuntimeCompressionOverridesForCurrentPlatform

Source/Runtime/Engine/Public/AudioCompressionSettingsUtils.h, строка 46 · prototype

```
const FPlatformRuntimeAudioCompressionOverrides * FPlatformCompressionUtilities::GetRuntimeCompressionOverridesForCurrentPlatform()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1318.md#sym-1317160) · [вариант 2](symbols-1318.md#sym-1317161) · [вариант 3](symbols-1318.md#sym-1317162)

<a id="sym-1366856"></a>

## ICompressedAudioInfo::ICompressedAudioInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 34 · prototype

```
ICompressedAudioInfo::ICompressedAudioInfo()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317304)

<a id="sym-1366857"></a>

## ICompressedAudioInfo::~ICompressedAudioInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 39 · prototype

```
ICompressedAudioInfo::~ICompressedAudioInfo()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317305)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1366858"></a>

## ICompressedAudioInfo::ReadCompressedInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 48 · prototype

```
bool ICompressedAudioInfo::ReadCompressedInfo(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,struct FSoundQualityInfo * QualityInfo)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366859"></a>

## ICompressedAudioInfo::ReadCompressedData

Source/Runtime/Engine/Public/AudioDecompress.h, строка 59 · prototype

```
bool ICompressedAudioInfo::ReadCompressedData(uint8 * Destination,bool bLooping,uint32 BufferSize)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366860"></a>

## ICompressedAudioInfo::SeekToTime

Source/Runtime/Engine/Public/AudioDecompress.h, строка 64 · prototype

```
void ICompressedAudioInfo::SeekToTime(const float SeekTime)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366861"></a>

## ICompressedAudioInfo::SeekToFrame

Source/Runtime/Engine/Public/AudioDecompress.h, строка 69 · prototype

```
void ICompressedAudioInfo::SeekToFrame(const uint32 Frame)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366862"></a>

## ICompressedAudioInfo::ExpandFile

Source/Runtime/Engine/Public/AudioDecompress.h, строка 74 · prototype

```
void ICompressedAudioInfo::ExpandFile(uint8 * DstBuffer,struct FSoundQualityInfo * QualityInfo)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366863"></a>

## ICompressedAudioInfo::EnableHalfRate

Source/Runtime/Engine/Public/AudioDecompress.h, строка 81 · prototype

```
void ICompressedAudioInfo::EnableHalfRate(bool HalfRate)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366864"></a>

## ICompressedAudioInfo::GetSourceBufferSize

Source/Runtime/Engine/Public/AudioDecompress.h, строка 86 · prototype

```
uint32 ICompressedAudioInfo::GetSourceBufferSize() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366865"></a>

## ICompressedAudioInfo::UsesVorbisChannelOrdering

Source/Runtime/Engine/Public/AudioDecompress.h, строка 92 · prototype

```
bool ICompressedAudioInfo::UsesVorbisChannelOrdering() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366866"></a>

## ICompressedAudioInfo::GetStreamBufferSize

Source/Runtime/Engine/Public/AudioDecompress.h, строка 97 · prototype

```
int ICompressedAudioInfo::GetStreamBufferSize() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366867"></a>

## ICompressedAudioInfo::IsStreamedCompressedInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 103 · function

```
bool ICompressedAudioInfo::IsStreamedCompressedInfo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-1366868"></a>

## ICompressedAudioInfo::SupportsStreaming

Source/Runtime/Engine/Public/AudioDecompress.h, строка 112 · function

```
bool ICompressedAudioInfo::SupportsStreaming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-1366869"></a>

## ICompressedAudioInfo::ReleaseStreamChunk

Source/Runtime/Engine/Public/AudioDecompress.h, строка 120 · function

```
bool ICompressedAudioInfo::ReleaseStreamChunk(bool bBlockUntilReleased)
```

AST · строки 120–125

```
123 Вызывает checkNoEntry()
124 Возвращает false
```

<a id="sym-1366870"></a>

## ICompressedAudioInfo::StreamCompressedInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 133 · prototype

```
bool ICompressedAudioInfo::StreamCompressedInfo(USoundWave * Wave,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317323)

Комментарий исходника

```
Streams the header information of a compressed format

@param	Wave			Wave that will be read from to retrieve necessary chunk
@param	QualityInfo		Quality Info (to be filled out)
```

<a id="sym-1366871"></a>

## ICompressedAudioInfo::StreamCompressedInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 134 · prototype

```
bool ICompressedAudioInfo::StreamCompressedInfo(const TSharedRef<const FSoundWaveData> & Wave,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317325)

<a id="sym-1366872"></a>

## ICompressedAudioInfo::StreamCompressedInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 137 · prototype

```
bool ICompressedAudioInfo::StreamCompressedInfo(const FSoundWaveProxyPtr & Wave,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317324)

<a id="sym-1366873"></a>

## ICompressedAudioInfo::HasError

Source/Runtime/Engine/Public/AudioDecompress.h, строка 142 · prototype

```
bool ICompressedAudioInfo::HasError() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317306)

Комментарий исходника

```
Returns true if a non-recoverable error has occurred.
```

<a id="sym-1366874"></a>

## ICompressedAudioInfo::StreamCompressedInfoInternal

Source/Runtime/Engine/Public/AudioDecompress.h, строка 146 · prototype

```
bool ICompressedAudioInfo::StreamCompressedInfoInternal(const TSharedRef<const FSoundWaveData> & InWaveData,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317307)

Комментарий исходника

```
Internal override implemented by subclasses.
```

<a id="sym-1366875"></a>

## ICompressedAudioInfo::StreamCompressedInfoInternal

Source/Runtime/Engine/Public/AudioDecompress.h, строка 149 · function

```
bool ICompressedAudioInfo::StreamCompressedInfoInternal(const TSharedPtr<const FSoundWaveProxy> & InWaveProxy,struct FSoundQualityInfo * QualityInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–149

```
149 Возвращает false
```

<a id="sym-1366876"></a>

## ICompressedAudioInfo::StreamCompressedData

Source/Runtime/Engine/Public/AudioDecompress.h, строка 164 · function

```
bool ICompressedAudioInfo::StreamCompressedData(uint8 * Destination,bool bLooping,uint32 BufferSize,int32 & OutNumBytesStreamed)
```

AST · строки 164–164

```
164 Записывает в OutNumBytesStreamed значение -1
164 Возвращает false
```

<a id="sym-1366877"></a>

## ICompressedAudioInfo::GetCurrentChunkIndex

Source/Runtime/Engine/Public/AudioDecompress.h, строка 169 · function

```
int32 ICompressedAudioInfo::GetCurrentChunkIndex() const
```

AST · строки 169–169

```
169 Возвращает -1
```

<a id="sym-1366878"></a>

## ICompressedAudioInfo::GetCurrentChunkOffset

Source/Runtime/Engine/Public/AudioDecompress.h, строка 174 · function

```
int32 ICompressedAudioInfo::GetCurrentChunkOffset() const
```

AST · строки 174–174

```
174 Возвращает -1
```

<a id="sym-1366879"></a>

## ICompressedAudioInfo::GetStreamingSoundWaveData

Source/Runtime/Engine/Public/AudioDecompress.h, строка 177 · function

```
const TSharedPtr<const FSoundWaveData> & ICompressedAudioInfo::GetStreamingSoundWaveData() const
```

Границы Ctags · строки 177–177

```
177 Возвращает StreamingSoundWaveData
```

<a id="sym-1366880"></a>

## ICompressedAudioInfo::GetStreamingSoundWave

Source/Runtime/Engine/Public/AudioDecompress.h, строка 180 · function

```
const FSoundWaveProxyPtr & ICompressedAudioInfo::GetStreamingSoundWave() const
```

Границы Ctags · строки 180–180

```
180 Объявляет — static const FSoundWaveProxyPtr EmptyProxy;
180 Возвращает EmptyProxy
```

<a id="sym-1366881"></a>

## ICompressedAudioInfo::ConformDecodeSize

Source/Runtime/Engine/Public/AudioDecompress.h, строка 183 · prototype

```
int32 ICompressedAudioInfo::ConformDecodeSize(int32 InMaxDesiredDecodeSizeInFrames)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317294)

Комментарий исходника

```
Return a conformed decode size that best matches all codecs.
```

<a id="sym-1366882"></a>

## ICompressedAudioInfo::WantsFilteredLogging

Source/Runtime/Engine/Public/AudioDecompress.h, строка 191 · function

```
bool ICompressedAudioInfo::WantsFilteredLogging() const
```

AST · строки 191–198

```
193 Ветка препроцессора — #if UE_BUILD_SHIPPING
194   Возвращает false
195   Ветка препроцессора — #else
196     Возвращает bWantsFilteredLogging
```

<a id="sym-1366883"></a>

## FDecodeResult::FDecodeResult

Source/Runtime/Engine/Public/AudioDecompress.h, строка 216 · function

```
FDecodeResult::FDecodeResult()
```

AST · строки 216–220

```
217 Инициализирует — : NumCompressedBytesConsumed(INDEX_NONE) , NumPcmBytesProduced(INDEX_NONE) , NumAudioFramesProduced(INDEX_NONE)
220 Пустое тело функции.
```

<a id="sym-1366884"></a>

## IStreamedCompressedInfo::IStreamedCompressedInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 231 · prototype

```
IStreamedCompressedInfo::IStreamedCompressedInfo()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317295)

<a id="sym-1366885"></a>

## IStreamedCompressedInfo::~IStreamedCompressedInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 232 · prototype

```
IStreamedCompressedInfo::~IStreamedCompressedInfo()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317296)

<a id="sym-1366886"></a>

## IStreamedCompressedInfo::ReadCompressedInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 235 · prototype

```
bool IStreamedCompressedInfo::ReadCompressedInfo(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317298)

Комментарий исходника

```
~ Begin ICompressedInfo Interface
```

<a id="sym-1366887"></a>

## IStreamedCompressedInfo::ReadCompressedData

Source/Runtime/Engine/Public/AudioDecompress.h, строка 236 · prototype

```
bool IStreamedCompressedInfo::ReadCompressedData(uint8 * Destination,bool bLooping,uint32 BufferSize)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317299)

<a id="sym-1366888"></a>

## IStreamedCompressedInfo::SeekToTime

Source/Runtime/Engine/Public/AudioDecompress.h, строка 237 · prototype

```
void IStreamedCompressedInfo::SeekToTime(const float SeekTime)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317300)

<a id="sym-1366889"></a>

## IStreamedCompressedInfo::SeekToFrame

Source/Runtime/Engine/Public/AudioDecompress.h, строка 238 · prototype

```
void IStreamedCompressedInfo::SeekToFrame(const uint32 SeekFrame)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317301)

<a id="sym-1366890"></a>

## IStreamedCompressedInfo::ExpandFile

Source/Runtime/Engine/Public/AudioDecompress.h, строка 239 · prototype

```
void IStreamedCompressedInfo::ExpandFile(uint8 * DstBuffer,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317302)

<a id="sym-1366891"></a>

## IStreamedCompressedInfo::EnableHalfRate

Source/Runtime/Engine/Public/AudioDecompress.h, строка 240 · function

```
void IStreamedCompressedInfo::EnableHalfRate(bool HalfRate)
```

Границы Ctags · строки 240–240

```
240 Пустое тело функции.
```

<a id="sym-1366892"></a>

## IStreamedCompressedInfo::GetSourceBufferSize

Source/Runtime/Engine/Public/AudioDecompress.h, строка 241 · function

```
uint32 IStreamedCompressedInfo::GetSourceBufferSize() const
```

AST · строки 241–241

```
241 Возвращает SrcBufferDataSize
```

<a id="sym-1366893"></a>

## IStreamedCompressedInfo::UsesVorbisChannelOrdering

Source/Runtime/Engine/Public/AudioDecompress.h, строка 242 · function

```
bool IStreamedCompressedInfo::UsesVorbisChannelOrdering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 242–242

```
242 Возвращает false
```

<a id="sym-1366894"></a>

## IStreamedCompressedInfo::GetStreamBufferSize

Source/Runtime/Engine/Public/AudioDecompress.h, строка 243 · function

```
int IStreamedCompressedInfo::GetStreamBufferSize() const
```

AST · строки 243–243

```
243 Возвращает MONO_PCM_BUFFER_SIZE
```

<a id="sym-1366895"></a>

## IStreamedCompressedInfo::SupportsStreaming

Source/Runtime/Engine/Public/AudioDecompress.h, строка 244 · function

```
bool IStreamedCompressedInfo::SupportsStreaming() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 244–244

```
244 Возвращает true
```

<a id="sym-1366896"></a>

## IStreamedCompressedInfo::StreamCompressedInfoInternal

Source/Runtime/Engine/Public/AudioDecompress.h, строка 245 · prototype

```
bool IStreamedCompressedInfo::StreamCompressedInfoInternal(const TSharedRef<const FSoundWaveData> & InWaveData,FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317303)

<a id="sym-1366897"></a>

## IStreamedCompressedInfo::StreamCompressedData

Source/Runtime/Engine/Public/AudioDecompress.h, строка 246 · prototype

```
bool IStreamedCompressedInfo::StreamCompressedData(uint8 * Destination,bool bLooping,uint32 BufferSize,int32 & OutNumBytesStreamed)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317308)

<a id="sym-1366898"></a>

## IStreamedCompressedInfo::GetCurrentChunkIndex

Source/Runtime/Engine/Public/AudioDecompress.h, строка 247 · function

```
int32 IStreamedCompressedInfo::GetCurrentChunkIndex() const
```

AST · строки 247–247

```
247 Возвращает CurrentChunkIndex
```

<a id="sym-1366899"></a>

## IStreamedCompressedInfo::GetCurrentChunkOffset

Source/Runtime/Engine/Public/AudioDecompress.h, строка 248 · function

```
int32 IStreamedCompressedInfo::GetCurrentChunkOffset() const
```

AST · строки 248–248

```
248 Возвращает SrcBufferOffset
```

<a id="sym-1366900"></a>

## IStreamedCompressedInfo::IsStreamedCompressedInfo

Source/Runtime/Engine/Public/AudioDecompress.h, строка 249 · function

```
bool IStreamedCompressedInfo::IsStreamedCompressedInfo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–249

```
249 Возвращает true
```

<a id="sym-1366901"></a>

## IStreamedCompressedInfo::ParseHeader

Source/Runtime/Engine/Public/AudioDecompress.h, строка 253 · prototype

```
bool IStreamedCompressedInfo::ParseHeader(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,FSoundQualityInfo * QualityInfo)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366902"></a>

## IStreamedCompressedInfo::CreateDecoder

Source/Runtime/Engine/Public/AudioDecompress.h, строка 256 · prototype

```
bool IStreamedCompressedInfo::CreateDecoder()
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366903"></a>

## IStreamedCompressedInfo::Decode

Source/Runtime/Engine/Public/AudioDecompress.h, строка 259 · prototype

```
FDecodeResult IStreamedCompressedInfo::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366904"></a>

## IStreamedCompressedInfo::PrepareToLoop

Source/Runtime/Engine/Public/AudioDecompress.h, строка 262 · function

```
void IStreamedCompressedInfo::PrepareToLoop()
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-1366905"></a>

## IStreamedCompressedInfo::GetFrameSize

Source/Runtime/Engine/Public/AudioDecompress.h, строка 265 · prototype

```
int32 IStreamedCompressedInfo::GetFrameSize()
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366906"></a>

## IStreamedCompressedInfo::GetMaxFrameSizeSamples

Source/Runtime/Engine/Public/AudioDecompress.h, строка 268 · prototype

```
uint32 IStreamedCompressedInfo::GetMaxFrameSizeSamples() const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366907"></a>

## IStreamedCompressedInfo::GetStreamSeekBlockIndex

Source/Runtime/Engine/Public/AudioDecompress.h, строка 270 · function

```
int32 IStreamedCompressedInfo::GetStreamSeekBlockIndex() const
```

AST · строки 270–270

```
270 Возвращает StreamSeekBlockIndex
```

<a id="sym-1366908"></a>

## IStreamedCompressedInfo::GetStreamSeekBlockOffset

Source/Runtime/Engine/Public/AudioDecompress.h, строка 271 · function

```
int32 IStreamedCompressedInfo::GetStreamSeekBlockOffset() const
```

AST · строки 271–271

```
271 Возвращает StreamSeekBlockOffset
```

<a id="sym-1366909"></a>

## IStreamedCompressedInfo::Read

Source/Runtime/Engine/Public/AudioDecompress.h, строка 275 · prototype

```
uint32 IStreamedCompressedInfo::Read(void * Outbuffer,uint32 DataSize)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317297)

Комментарий исходника

```
Reads from the internal source audio buffer stream of the given data size.
```

<a id="sym-1366910"></a>

## IStreamedCompressedInfo::DecompressToPCMBuffer

Source/Runtime/Engine/Public/AudioDecompress.h, строка 283 · prototype

```
int32 IStreamedCompressedInfo::DecompressToPCMBuffer(uint16 FrameSize)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317309)

Комментарий исходника

```
Decompresses a frame of data to PCM buffer

@param FrameSize Size of the frame in bytes
@return The number of audio frames that were decompressed (< 0 indicates error)
```

<a id="sym-1366911"></a>

## IStreamedCompressedInfo::IncrementCurrentSampleCount

Source/Runtime/Engine/Public/AudioDecompress.h, строка 291 · prototype

```
uint32 IStreamedCompressedInfo::IncrementCurrentSampleCount(uint32 NewSamples)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317310)

Комментарий исходника

```
Adds to the count of samples that have currently been decoded

@param NewSamples	How many samples have been decoded
@return How many samples were actually part of the true sample count
```

<a id="sym-1366912"></a>

## IStreamedCompressedInfo::WriteFromDecodedPCM

Source/Runtime/Engine/Public/AudioDecompress.h, строка 300 · prototype

```
uint32 IStreamedCompressedInfo::WriteFromDecodedPCM(uint8 * Destination,uint32 BufferSize)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317311)

Комментарий исходника

```
Writes data from decoded PCM buffer, taking into account whether some PCM has been written before

@param Destination	Where to place the decoded sound
@param BufferSize	Size of the destination buffer in bytes
@return				How many bytes were written
```

<a id="sym-1366913"></a>

## IStreamedCompressedInfo::ZeroBuffer

Source/Runtime/Engine/Public/AudioDecompress.h, строка 309 · prototype

```
uint32 IStreamedCompressedInfo::ZeroBuffer(uint8 * Destination,uint32 BufferSize)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317313)

Комментарий исходника

```
Zeroes the contents of a buffer

@param Destination	Buffer to zero
@param BufferSize	Size of the destination buffer in bytes
@return				How many bytes were zeroed
```

<a id="sym-1366914"></a>

## IStreamedCompressedInfo::GetLoadedChunk

Source/Runtime/Engine/Public/AudioDecompress.h, строка 318 · prototype

```
const uint8 * IStreamedCompressedInfo::GetLoadedChunk(const TSharedRef<const FSoundWaveData> & InSoundWaveData,uint32 ChunkIndex,uint32 & OutChunkSize)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317316)

Комментарий исходника

```
Helper function for getting a chunk of compressed audio.
@param InSoundWave Pointer to the soundwave to get compressed audio from.
@param ChunkIndex the index of the chunk to get from InSoundWave.
@param[out] OutChunkSize the size of the chunk.
@return a pointer to the chunk if it's loaded, nullptr otherwise.
```

<a id="sym-1366915"></a>

## IStreamedCompressedInfo::GetLoadedChunk

Source/Runtime/Engine/Public/AudioDecompress.h, строка 321 · prototype

```
const uint8 * IStreamedCompressedInfo::GetLoadedChunk(const FSoundWaveProxyPtr & InSoundWave,uint32 ChunkIndex,uint32 & OutChunkSize)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317317)

<a id="sym-1366916"></a>

## IStreamedCompressedInfo::RetainNextChunkInSequence

Source/Runtime/Engine/Public/AudioDecompress.h, строка 323 · prototype

```
void IStreamedCompressedInfo::RetainNextChunkInSequence(const TSharedRef<const FSoundWaveData> & InSoundWaveData,const uint32 InChunkIndex)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317314)

<a id="sym-1366917"></a>

## IStreamedCompressedInfo::RetainNextChunkInSequence

Source/Runtime/Engine/Public/AudioDecompress.h, строка 326 · prototype

```
void IStreamedCompressedInfo::RetainNextChunkInSequence(const FSoundWaveProxyPtr & InSoundWave,const uint32 InChunkIndex)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317315)

<a id="sym-1366918"></a>

## IStreamedCompressedInfo::GetCurrentSeekTable

Source/Runtime/Engine/Public/AudioDecompress.h, строка 332 · prototype

```
const FStreamedAudioChunkSeekTable & IStreamedCompressedInfo::GetCurrentSeekTable() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317319)

Комментарий исходника

```
Gets the current chunks seektable instance (or creates one)
@return the currently loaded chunk seektable
```

<a id="sym-1366919"></a>

## IStreamedCompressedInfo::GetCurrentSeekTable

Source/Runtime/Engine/Public/AudioDecompress.h, строка 333 · prototype

```
FStreamedAudioChunkSeekTable & IStreamedCompressedInfo::GetCurrentSeekTable()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317318)

<a id="sym-1366920"></a>

## IStreamedCompressedInfo::SeekToDecodedPCMFrame

Source/Runtime/Engine/Public/AudioDecompress.h, строка 393 · prototype

```
bool IStreamedCompressedInfo::SeekToDecodedPCMFrame(uint32 InTargetAudioFrame)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317312)

Комментарий исходника

```
Attempts a seek to the frame by consuming decoded PCM data. Returns true
if future seeks should no longer be attempted.
```

<a id="sym-1366921"></a>

## IAudioInfoFactory::~IAudioInfoFactory

Source/Runtime/Engine/Public/AudioDecompress.h, строка 398 · prototype

```
IAudioInfoFactory::~IAudioInfoFactory()
```

Явное объявление · строки 398–398

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366922"></a>

## IAudioInfoFactory::Create

Source/Runtime/Engine/Public/AudioDecompress.h, строка 399 · prototype

```
ICompressedAudioInfo * IAudioInfoFactory::Create()
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366923"></a>

## IAudioInfoFactory::IsSeekingSupported

Source/Runtime/Engine/Public/AudioDecompress.h, строка 416 · prototype

```
bool IAudioInfoFactory::IsSeekingSupported(const bool bIsStreaming) const
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366924"></a>

## IAudioInfoFactoryRegistry::Get

Source/Runtime/Engine/Public/AudioDecompress.h, строка 420 · prototype

```
IAudioInfoFactoryRegistry & IAudioInfoFactoryRegistry::Get()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317326)

<a id="sym-1366925"></a>

## IAudioInfoFactoryRegistry::~IAudioInfoFactoryRegistry

Source/Runtime/Engine/Public/AudioDecompress.h, строка 421 · prototype

```
IAudioInfoFactoryRegistry::~IAudioInfoFactoryRegistry()
```

Явное объявление · строки 421–421

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1366926"></a>

## IAudioInfoFactoryRegistry::Register

Source/Runtime/Engine/Public/AudioDecompress.h, строка 422 · prototype

```
void IAudioInfoFactoryRegistry::Register(IAudioInfoFactory *,FName)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366927"></a>

## IAudioInfoFactoryRegistry::Unregister

Source/Runtime/Engine/Public/AudioDecompress.h, строка 423 · prototype

```
void IAudioInfoFactoryRegistry::Unregister(IAudioInfoFactory *,FName)
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366928"></a>

## IAudioInfoFactoryRegistry::Find

Source/Runtime/Engine/Public/AudioDecompress.h, строка 424 · prototype

```
IAudioInfoFactory * IAudioInfoFactoryRegistry::Find(FName InName) const
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366929"></a>

## IAudioInfoFactoryRegistry::Create

Source/Runtime/Engine/Public/AudioDecompress.h, строка 425 · prototype

```
ICompressedAudioInfo * IAudioInfoFactoryRegistry::Create(FName InName,FName InAssetName=NAME_None) const
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366930"></a>

## IAudioInfoFactoryRegistry::RegisterOverride

Source/Runtime/Engine/Public/AudioDecompress.h, строка 428 · prototype

```
UE_EXPERIMENTAL (5.8,"Decoder overriding is experimental and the API may be changed or removed")void IAudioInfoFactoryRegistry::RegisterOverride(IAudioDecoderOverride * Override)
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366931"></a>

## IAudioInfoFactoryRegistry::UnregisterOverride

Source/Runtime/Engine/Public/AudioDecompress.h, строка 430 · prototype

```
UE_EXPERIMENTAL (5.8,"Decoder overriding is experimental and the API may be changed or removed")void IAudioInfoFactoryRegistry::UnregisterOverride(IAudioDecoderOverride * Override)
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366932"></a>

## FSimpleAudioInfoFactory::FSimpleAudioInfoFactory

Source/Runtime/Engine/Public/AudioDecompress.h, строка 442 · function

```
FSimpleAudioInfoFactory::FSimpleAudioInfoFactory(const TFunction<ICompressedAudioInfo * ()> & InLambda,const FName & InFormatName,const FCapabilities InCaps={})
```

AST · строки 442–446

```
443 Инициализирует — : CreateLambda(InLambda), FormatName(InFormatName), Capabilities(InCaps)
445 Вызывает IAudioInfoFactoryRegistry::Get().Register(this, FormatName)
```

<a id="sym-1366933"></a>

## FSimpleAudioInfoFactory::~FSimpleAudioInfoFactory

Source/Runtime/Engine/Public/AudioDecompress.h, строка 447 · function

```
FSimpleAudioInfoFactory::~FSimpleAudioInfoFactory()
```

AST · строки 447–450

```
449 Вызывает IAudioInfoFactoryRegistry::Get().Unregister(this, FormatName)
```

<a id="sym-1366934"></a>

## FSimpleAudioInfoFactory::Create

Source/Runtime/Engine/Public/AudioDecompress.h, строка 451 · function

```
ICompressedAudioInfo * FSimpleAudioInfoFactory::Create()
```

Возвращает результат CreateLambda без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает CreateLambda()
```

<a id="sym-1366935"></a>

## FSimpleAudioInfoFactory::IsSeekingSupported

Source/Runtime/Engine/Public/AudioDecompress.h, строка 458 · function

```
bool FSimpleAudioInfoFactory::IsSeekingSupported(const bool bIsStreaming) const
```

Выбирает возвращаемое выражение по условию bIsStreaming. При истинном условии вычисляется Capabilities.bSupportsSeekableStreaming, при ложном — Capabilities.bSupportsSeeking.

AST · строки 458–463

```
460 Возвращает bIsStreaming ? Capabilities.bSupportsSeekableStreaming : Capabilities.bSupportsSeeking
```

<a id="sym-1366936"></a>

## FAsyncAudioDecompressWorker::FAsyncAudioDecompressWorker

Source/Runtime/Engine/Public/AudioDecompress.h, строка 487 · prototype

```
FAsyncAudioDecompressWorker::FAsyncAudioDecompressWorker(USoundWave * InWave,int32 InNumPrecacheFrames,FAudioDevice * InAudioDevice=nullptr)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317320)

Комментарий исходника

```
Async decompression of audio data

@param	InWave		Wave data to decompress
```

<a id="sym-1366937"></a>

## FAsyncAudioDecompressWorker::DoWork

Source/Runtime/Engine/Public/AudioDecompress.h, строка 492 · prototype

```
void FAsyncAudioDecompressWorker::DoWork()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317321)

Комментарий исходника

```
Performs the async audio decompression
```

<a id="sym-1366938"></a>

## FAsyncAudioDecompressWorker::GetStatId

Source/Runtime/Engine/Public/AudioDecompress.h, строка 494 · function

```
TStatId FAsyncAudioDecompressWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncAudioDecompressWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncAudioDecompressWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1366939"></a>

## FAsyncRealtimeAudioTaskWorker::FAsyncRealtimeAudioTaskWorker

Source/Runtime/Engine/Public/AudioDecompress.h, строка 530 · function

```
FAsyncRealtimeAudioTaskWorker::FAsyncRealtimeAudioTaskWorker(T * InAudioBuffer,USoundWave * InWaveData)
```

AST · строки 530–544

```
531 Инициализирует — : AudioBuffer(InAudioBuffer) , WaveData(InWaveData) , AudioData(nullptr) , NumPrecacheFrames(0) , MaxSamples(0) , BytesWritten(0) , TaskType(ERealtimeAudioTaskType::CompressedInfo) , bSkipFirstBuffer(false) , bLoopingMode(false) , bLooped(false)
542 Вызывает check(AudioBuffer)
543 Вызывает check(WaveData)
```

<a id="sym-1366940"></a>

## FAsyncRealtimeAudioTaskWorker::FAsyncRealtimeAudioTaskWorker

Source/Runtime/Engine/Public/AudioDecompress.h, строка 546 · function

```
FAsyncRealtimeAudioTaskWorker::FAsyncRealtimeAudioTaskWorker(T * InAudioBuffer,uint8 * InAudioData,int32 InNumPrecacheFrames,bool bInLoopingMode,bool bInSkipFirstBuffer)
```

AST · строки 546–557

```
547 Инициализирует — : AudioBuffer(InAudioBuffer) , AudioData(InAudioData) , NumPrecacheFrames(InNumPrecacheFrames) , TaskType(ERealtimeAudioTaskType::Decompress) , bSkipFirstBuffer(bInSkipFirstBuffer) , bLoopingMode(bInLoopingMode) , bLooped(false)
555 Вызывает check(AudioBuffer)
556 Вызывает check(AudioData)
```

<a id="sym-1366941"></a>

## FAsyncRealtimeAudioTaskWorker::FAsyncRealtimeAudioTaskWorker

Source/Runtime/Engine/Public/AudioDecompress.h, строка 559 · function

```
FAsyncRealtimeAudioTaskWorker::FAsyncRealtimeAudioTaskWorker(USoundWave * InWaveData,uint8 * InAudioData,int32 InMaxSamples)
```

AST · строки 559–569

```
560 Инициализирует — : WaveData(InWaveData) , AudioData(InAudioData) , NumPrecacheFrames(0) , MaxSamples(InMaxSamples) , BytesWritten(0) , TaskType(ERealtimeAudioTaskType::Procedural)
567 Вызывает check(WaveData)
568 Вызывает check(AudioData)
```

<a id="sym-1366942"></a>

## FAsyncRealtimeAudioTaskWorker::DoWork

Source/Runtime/Engine/Public/AudioDecompress.h, строка 571 · function

```
void FAsyncRealtimeAudioTaskWorker::DoWork()
```

AST · строки 571–603

```
573 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
575 Выбор ветви — switch(TaskType)
577   Ветка ERealtimeAudioTaskType::CompressedInfo
578     Вызывает AudioBuffer->ReadCompressedInfo(WaveData)
579     Выходит из ближайшего цикла или switch — break;
581   Ветка ERealtimeAudioTaskType::Decompress
582     Если (bSkipFirstBuffer)
584       Ветка препроцессора — #if PLATFORM_ANDROID
586         Вызывает AudioBuffer->ReadCompressedData((uint8*)AudioData, NumPrecacheFrames, bLoopingMode )
587         Ветка препроцессора — #else
589           Вызывает AudioBuffer->ReadCompressedData((uint8*)AudioData, NumPrecacheFrames, bLoopingMode)
590           Вызывает AudioBuffer->ReadCompressedData((uint8*)AudioData, NumPrecacheFrames, bLoopingMode)
593     Записывает в bLooped значение AudioBuffer->ReadCompressedData((uint8*)AudioData, MONO_PCM_BUFFER_SAMPLES, bLoopingMode)
594     Выходит из ближайшего цикла или switch — break;
596   Ветка ERealtimeAudioTaskType::Procedural
597     Записывает в BytesWritten значение WaveData->GeneratePCMData((uint8*)AudioData, MaxSamples)
598     Выходит из ближайшего цикла или switch — break;
600   Ветка default
601     Вызывает check(false)
```

<a id="sym-1366943"></a>

## FAsyncRealtimeAudioTaskWorker::GetStatId

Source/Runtime/Engine/Public/AudioDecompress.h, строка 605 · function

```
TStatId FAsyncRealtimeAudioTaskWorker::GetStatId() const
```

AST · строки 605–615

```
607 Если (TaskType == ERealtimeAudioTaskType::Procedural)
609   Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncRealtimeAudioProceduralWorker, STATGROUP_ThreadPoolAsyncTasks)
611 Иначе
613   Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncRealtimeAudioDecompressWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1366944"></a>

## FAsyncRealtimeAudioTaskWorker::GetTaskType

Source/Runtime/Engine/Public/AudioDecompress.h, строка 617 · function

```
ERealtimeAudioTaskType FAsyncRealtimeAudioTaskWorker::GetTaskType() const
```

AST · строки 617–620

```
619 Возвращает TaskType
```

<a id="sym-1366945"></a>

## FAsyncRealtimeAudioTaskWorker::GetBufferLooped

Source/Runtime/Engine/Public/AudioDecompress.h, строка 622 · function

```
bool FAsyncRealtimeAudioTaskWorker::GetBufferLooped() const
```

AST · строки 622–626

```
624 Вызывает check(TaskType == ERealtimeAudioTaskType::Decompress)
625 Возвращает bLooped
```

<a id="sym-1366946"></a>

## FAsyncRealtimeAudioTaskWorker::GetBytesWritten

Source/Runtime/Engine/Public/AudioDecompress.h, строка 628 · function

```
int32 FAsyncRealtimeAudioTaskWorker::GetBytesWritten() const
```

AST · строки 628–632

```
630 Вызывает check(TaskType == ERealtimeAudioTaskType::Procedural)
631 Возвращает BytesWritten
```

<a id="sym-1366947"></a>

## ShouldUseBackgroundPoolFor_FAsyncRealtimeAudioTask

Source/Runtime/Engine/Public/AudioDecompress.h, строка 635 · prototype

```
bool ShouldUseBackgroundPoolFor_FAsyncRealtimeAudioTask()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317322)

<a id="sym-1366948"></a>

## FAsyncRealtimeAudioTaskProxy::FAsyncRealtimeAudioTaskProxy

Source/Runtime/Engine/Public/AudioDecompress.h, строка 641 · function

```
FAsyncRealtimeAudioTaskProxy::FAsyncRealtimeAudioTaskProxy(T * InAudioBuffer,USoundWave * InWaveData)
```

AST · строки 641–644

```
643 Записывает в Task значение new FAsyncTask<FAsyncRealtimeAudioTaskWorker<T>>(InAudioBuffer, InWaveData)
```

<a id="sym-1366949"></a>

## FAsyncRealtimeAudioTaskProxy::FAsyncRealtimeAudioTaskProxy

Source/Runtime/Engine/Public/AudioDecompress.h, строка 646 · function

```
FAsyncRealtimeAudioTaskProxy::FAsyncRealtimeAudioTaskProxy(T * InAudioBuffer,uint8 * InAudioData,int32 InNumFramesToDecode,bool bInLoopingMode,bool bInSkipFirstBuffer)
```

AST · строки 646–649

```
648 Записывает в Task значение new FAsyncTask<FAsyncRealtimeAudioTaskWorker<T>>(InAudioBuffer, InAudioData, InNumFramesToDecode, bInLoopingMode, bInSkipFirstBuffer)
```

<a id="sym-1366950"></a>

## FAsyncRealtimeAudioTaskProxy::FAsyncRealtimeAudioTaskProxy

Source/Runtime/Engine/Public/AudioDecompress.h, строка 650 · function

```
FAsyncRealtimeAudioTaskProxy::FAsyncRealtimeAudioTaskProxy(USoundWave * InWaveData,uint8 * InAudioData,int32 InMaxSamples)
```

AST · строки 650–653

```
652 Записывает в Task значение new FAsyncTask<FAsyncRealtimeAudioTaskWorker<T>>(InWaveData, InAudioData, InMaxSamples)
```

<a id="sym-1366951"></a>

## FAsyncRealtimeAudioTaskProxy::~FAsyncRealtimeAudioTaskProxy

Source/Runtime/Engine/Public/AudioDecompress.h, строка 655 · function

```
FAsyncRealtimeAudioTaskProxy::~FAsyncRealtimeAudioTaskProxy()
```

AST · строки 655–659

```
657 Вызывает check(IsDone())
658 Операция — delete Task
```

<a id="sym-1366952"></a>

## FAsyncRealtimeAudioTaskProxy::IsDone

Source/Runtime/Engine/Public/AudioDecompress.h, строка 661 · function

```
bool FAsyncRealtimeAudioTaskProxy::IsDone()
```

AST · строки 661–665

```
663 Объявляет — FScopeLock Lock(&CritSect);
664 Возвращает Task->IsDone()
```

<a id="sym-1366953"></a>

## FAsyncRealtimeAudioTaskProxy::EnsureCompletion

Source/Runtime/Engine/Public/AudioDecompress.h, строка 667 · function

```
void FAsyncRealtimeAudioTaskProxy::EnsureCompletion(bool bDoWorkOnThisThreadIfNotStarted=true)
```

AST · строки 667–676

```
669 Объявляет — FScopeLock Lock(&CritSect);
671 Если (!bDoWorkOnThisThreadIfNotStarted)
673   Вызывает Task->Cancel()
675 Вызывает Task->EnsureCompletion(bDoWorkOnThisThreadIfNotStarted)
```

<a id="sym-1366954"></a>

## FAsyncRealtimeAudioTaskProxy::StartBackgroundTask

Source/Runtime/Engine/Public/AudioDecompress.h, строка 678 · function

```
void FAsyncRealtimeAudioTaskProxy::StartBackgroundTask()
```

AST · строки 678–683

```
680 Объявляет — FScopeLock Lock(&CritSect);
681 Объявляет — const bool bUseBackground = ShouldUseBackgroundPoolFor_FAsyncRealtimeAudioTask() && (Task->GetTask().GetTaskType() != ERealtimeAudioTaskType::Procedural);
682 Вызывает Task->StartBackgroundTask(bUseBackground ? GBackgroundPriorityThreadPool : GThreadPool)
```

<a id="sym-1366955"></a>

## FAsyncRealtimeAudioTaskProxy::GetTask

Source/Runtime/Engine/Public/AudioDecompress.h, строка 685 · function

```
FAsyncRealtimeAudioTaskWorker<T> & FAsyncRealtimeAudioTaskProxy::GetTask()
```

Границы Ctags · строки 685–689

```
687 Объявляет — FScopeLock Lock(&CritSect);
688 Возвращает Task->GetTask()
```

<a id="sym-1366956"></a>

## FAudioCookOutputs::GetId

Source/Runtime/Engine/Public/AudioDerivedData.h, строка 30 · function

```
uint32 FAudioCookOutputs::GetId()
```

AST · строки 30–34

```
33 Возвращает ((uint32)'O' << 16 | (uint32)'C' << 8 | (uint32)'A')
```

<a id="sym-1366957"></a>

## FAudioCookOutputs::GetVersion

Source/Runtime/Engine/Public/AudioDerivedData.h, строка 40 · prototype

```
int32 FAudioCookOutputs::GetVersion()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317394)

Комментарий исходника

```
Gets the current Version expected. Any other versions would be an error.
@return int32 Version.
```

<a id="sym-1366958"></a>

## FAudioCookOutputs::Serialize

Source/Runtime/Engine/Public/AudioDerivedData.h, строка 47 · prototype

```
bool FAudioCookOutputs::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317395)

Комментарий исходника

```
Serializer (read/write)
@param Ar Reader/Writer Archive.
@return True if successfully read/written, false otherwise.
```

<a id="sym-1366959"></a>

## FDerivedAudioDataCompressor::FDerivedAudioDataCompressor

Source/Runtime/Engine/Public/AudioDerivedData.h, строка 86 · prototype

```
FDerivedAudioDataCompressor::FDerivedAudioDataCompressor(USoundWave * InSoundNode,FName InBaseFormat,FName InHashedFormat,const FPlatformAudioCookOverrides * InCompressionOverrides,const ITargetPlatform * InTargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317396)

<a id="sym-1366960"></a>

## FDerivedAudioDataCompressor::GetPluginName

Source/Runtime/Engine/Public/AudioDerivedData.h, строка 88 · function

```
const TCHAR * FDerivedAudioDataCompressor::GetPluginName() const
```

Возвращает результат TEXT с аргументами "Audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает TEXT("Audio")
```

<a id="sym-1366961"></a>

## FDerivedAudioDataCompressor::GetVersionString

Source/Runtime/Engine/Public/AudioDerivedData.h, строка 93 · prototype

```
const TCHAR * FDerivedAudioDataCompressor::GetVersionString() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317397)

<a id="sym-1366962"></a>

## FDerivedAudioDataCompressor::GetPluginSpecificCacheKeySuffix

Source/Runtime/Engine/Public/AudioDerivedData.h, строка 95 · prototype

```
FString FDerivedAudioDataCompressor::GetPluginSpecificCacheKeySuffix() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317398)

<a id="sym-1366963"></a>

## FDerivedAudioDataCompressor::IsBuildThreadsafe

Source/Runtime/Engine/Public/AudioDerivedData.h, строка 97 · prototype

```
bool FDerivedAudioDataCompressor::IsBuildThreadsafe() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317399)

<a id="sym-1366964"></a>

## FDerivedAudioDataCompressor::Build

Source/Runtime/Engine/Public/AudioDerivedData.h, строка 99 · prototype

```
bool FDerivedAudioDataCompressor::Build(TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317400)

<a id="sym-1366965"></a>

## FDerivedAudioDataCompressor::GetDebugContextString

Source/Runtime/Engine/Public/AudioDerivedData.h, строка 101 · prototype

```
FString FDerivedAudioDataCompressor::GetDebugContextString() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317401)

<a id="sym-1366966"></a>

## Audio::CreateSoundAssetDecoder

Source/Runtime/Engine/Public/AudioDevice.h, строка 77 · prototype

```
ICompressedAudioInfo * Audio::CreateSoundAssetDecoder(const FName & InRuntimeFormat)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317415)

Комментарий исходника

```
Returns a decoder for the sound assets's given compression type. Will return nullptr if the compression type is platform-dependent.
```

<a id="sym-1366967"></a>

## Audio::GetTransmitterID

Source/Runtime/Engine/Public/AudioDevice.h, строка 80 · prototype

```
uint64 Audio::GetTransmitterID(uint64 ComponentID,UPTRINT WaveInstanceHash,uint32 PlayOrder)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317416)

Комментарий исходника

```
Creates an ID for use by Parameter Transmitters that can differentiate between multiple voices playing on the same Audio Component.
```

<a id="sym-1366968"></a>

## ESoundMixState::GetString

Source/Runtime/Engine/Public/AudioDevice.h, строка 128 · function

```
const TCHAR * ESoundMixState::GetString(ESoundMixState::Type InType)
```

AST · строки 128–139

```
130 Выбор ветви — switch (InType)
132   Ветка ESoundMixState::Inactive
132     Возвращает TEXT("Inactive")
133   Ветка ESoundMixState::FadingIn
133     Возвращает TEXT("FadingIn")
134   Ветка ESoundMixState::Active
134     Возвращает TEXT("Active")
135   Ветка ESoundMixState::FadingOut
135     Возвращает TEXT("FadingOut")
136   Ветка ESoundMixState::AwaitingRemoval
136     Возвращает TEXT("AwaitingRemoval")
137   Ветка default
137     Возвращает TEXT("unknown")
```

<a id="sym-1366969"></a>

## FListener::GetUp

Source/Runtime/Engine/Public/AudioDevice.h, строка 189 · function

```
FVector FListener::GetUp() const
```

Возвращает результат Transform.GetUnitAxis с аргументами EAxis::Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает Transform.GetUnitAxis(EAxis::Z)
```

<a id="sym-1366970"></a>

## FListener::GetFront

Source/Runtime/Engine/Public/AudioDevice.h, строка 190 · function

```
FVector FListener::GetFront() const
```

Возвращает результат Transform.GetUnitAxis с аргументами EAxis::Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает Transform.GetUnitAxis(EAxis::Y)
```

<a id="sym-1366971"></a>

## FListener::GetRight

Source/Runtime/Engine/Public/AudioDevice.h, строка 191 · function

```
FVector FListener::GetRight() const
```

Возвращает результат Transform.GetUnitAxis с аргументами EAxis::X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает Transform.GetUnitAxis(EAxis::X)
```

<a id="sym-1366972"></a>

## FListener::GetPosition

Source/Runtime/Engine/Public/AudioDevice.h, строка 196 · prototype

```
FVector FListener::GetPosition(bool bAllowOverride) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317530)

Комментарий исходника

```
Gets the position of the listener
```

<a id="sym-1366973"></a>

## FListener::Interpolate

Source/Runtime/Engine/Public/AudioDevice.h, строка 201 · prototype

```
float FListener::Interpolate(const double EndTime)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317531)

Комментарий исходника

```
Works out the interp value between source and end
```

<a id="sym-1366974"></a>

## FListener::UpdateCurrentInteriorSettings

Source/Runtime/Engine/Public/AudioDevice.h, строка 206 · prototype

```
void FListener::UpdateCurrentInteriorSettings()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317532)

Комментарий исходника

```
Gets the current state of the interior settings for the listener
```

<a id="sym-1366975"></a>

## FListener::ApplyInteriorSettings

Source/Runtime/Engine/Public/AudioDevice.h, строка 211 · prototype

```
void FListener::ApplyInteriorSettings(uint32 AudioVolumeID,const FInteriorSettings & Settings)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317534)

Комментарий исходника

```
Apply the interior settings to ambient sounds
```

<a id="sym-1366976"></a>

## FListener::FListener

Source/Runtime/Engine/Public/AudioDevice.h, строка 213 · function

```
FListener::FListener(FAudioDevice * InAudioDevice)
```

AST · строки 213–231

```
214 Инициализирует — : Transform(FTransform::Identity) , Velocity(ForceInit) , AttenuationOverride(ForceInit) , bUseAttenuationOverride(false) , AudioVolumeID(0) , ListenerIndex(0) , InteriorStartTime(0.0) , InteriorEndTime(0.0) , ExteriorEndTime(0.0) , InteriorLPFEndTime(0.0) , ExteriorLPFEndTime(0.0) , InteriorVolumeInterp(0.f) , InteriorLPFInterp(0.f) , ExteriorVolumeInterp(0.f) , ExteriorLPFInterp(0.f) , AudioDevice(InAudioDevice)
230 Пустое тело функции.
```

<a id="sym-1366977"></a>

## FListener::FListener

Source/Runtime/Engine/Public/AudioDevice.h, строка 234 · prototype

```
FListener::FListener()
```

Реализация для этой записи пока не установлена.

<a id="sym-1366978"></a>

## FListenerProxy::GetPosition

Source/Runtime/Engine/Public/AudioDevice.h, строка 256 · prototype

```
FVector FListenerProxy::GetPosition(bool bAllowOverride) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317535)

Комментарий исходника

```
Gets the position of the listener proxy
```

<a id="sym-1366979"></a>

## FListenerProxy::FListenerProxy

Source/Runtime/Engine/Public/AudioDevice.h, строка 258 · function

```
FListenerProxy::FListenerProxy()
```

AST · строки 258–261

```
259 Инициализирует — : bUseAttenuationOverride(false)
260 Пустое тело функции.
```

<a id="sym-1366980"></a>

## FListenerProxy::FListenerProxy

Source/Runtime/Engine/Public/AudioDevice.h, строка 263 · function

```
FListenerProxy::FListenerProxy(const FListener & Listener)
```

AST · строки 263–269

```
264 Инициализирует — : Transform(Listener.Transform) , AttenuationOverride(Listener.AttenuationOverride) , bUseAttenuationOverride(Listener.bUseAttenuationOverride) , WorldID(Listener.WorldID)
268 Пустое тело функции.
```

<a id="sym-1366981"></a>

## FAudioClassInfo::FAudioClassInfo

Source/Runtime/Engine/Public/AudioDevice.h, строка 282 · function

```
FAudioClassInfo::FAudioClassInfo()
```

AST · строки 282–288

```
283 Инициализирует — : NumResident(0) , SizeResident(0) , NumRealTime(0) , SizeRealTime(0)
287 Пустое тело функции.
```

<a id="sym-1366982"></a>

## FSoundMixClassOverride::FSoundMixClassOverride

Source/Runtime/Engine/Public/AudioDevice.h, строка 316 · function

```
FSoundMixClassOverride::FSoundMixClassOverride()
```

AST · строки 316–325

```
317 Инициализирует — : VolumeOverride(1.0f) , PitchOverride(1.0f) , FadeInTime(0.0f) , bOverrideApplied(false) , bOverrideChanged(false) , bIsClearing(false) , bIsCleared(false)
324 Пустое тело функции.
```

<a id="sym-1366983"></a>

## FActivatedReverb::FActivatedReverb

Source/Runtime/Engine/Public/AudioDevice.h, строка 336 · function

```
FActivatedReverb::FActivatedReverb()
```

AST · строки 336–339

```
337 Инициализирует — : Priority(0.f)
338 Пустое тело функции.
```

<a id="sym-1366984"></a>

## FAttenuationListenerData::Create

Source/Runtime/Engine/Public/AudioDevice.h, строка 358 · prototype

```
FAttenuationListenerData FAttenuationListenerData::Create(const FAudioDevice & AudioDevice,int32 ListenerIndex,const FTransform & InSoundTransform,const FSoundAttenuationSettings & InAttenuationSettings)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317417)

Комментарий исходника

```
Computes and returns some geometry related to the listener and the given sound transform.
```

<a id="sym-1366985"></a>

## FAttenuationListenerData::FAttenuationListenerData

Source/Runtime/Engine/Public/AudioDevice.h, строка 361 · function

```
FAttenuationListenerData::FAttenuationListenerData(const FTransform & InListenerTransform,const FTransform & InSoundTransform,const FSoundAttenuationSettings & InAttenuationSettings)
```

AST · строки 361–370

```
362 Инициализирует — : ListenerToSoundDir(FVector::ZeroVector) , AttenuationDistance(0.0f) , ListenerToSoundDistance(0.0f) , ListenerToSoundDistanceForPanning(0.0f) , ListenerTransform(InListenerTransform) , SoundTransform(InSoundTransform) , AttenuationSettings(&InAttenuationSettings)
369 Пустое тело функции.
```

<a id="sym-1366986"></a>

## FGlobalFocusSettings::FGlobalFocusSettings

Source/Runtime/Engine/Public/AudioDevice.h, строка 387 · function

```
FGlobalFocusSettings::FGlobalFocusSettings()
```

AST · строки 387–397

```
388 Инициализирует — : FocusAzimuthScale(1.0f) , NonFocusAzimuthScale(1.0f) , FocusDistanceScale(1.0f) , NonFocusDistanceScale(1.0f) , FocusVolumeScale(1.0f) , NonFocusVolumeScale(1.0f) , FocusPriorityScale(1.0f) , NonFocusPriorityScale(1.0f)
396 Пустое тело функции.
```

<a id="sym-1366987"></a>

## IDeviceChangedListener::OnDeviceRemoved

Source/Runtime/Engine/Public/AudioDevice.h, строка 404 · prototype

```
void IDeviceChangedListener::OnDeviceRemoved(FString DeviceID)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366988"></a>

## IDeviceChangedListener::OnDefaultDeviceChanged

Source/Runtime/Engine/Public/AudioDevice.h, строка 405 · prototype

```
void IDeviceChangedListener::OnDefaultDeviceChanged()
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1366989"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/AudioDevice.h, строка 413 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAudioDevicePreRender,const FAudioDeviceRenderInfo &)
```

Явное объявление · строки 413–413

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioDevicePreRender,const FAudioDeviceRenderInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1366990"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/AudioDevice.h, строка 414 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAudioDevicePostRender,const FAudioDeviceRenderInfo &)
```

Явное объявление · строки 414–414

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioDevicePostRender,const FAudioDeviceRenderInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1366991"></a>

## FAudioDevice::Exec

Source/Runtime/Engine/Public/AudioDevice.h, строка 422 · prototype

```
bool FAudioDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317502)

<a id="sym-1366992"></a>

## FAudioDevice::GetTestComponent

Source/Runtime/Engine/Public/AudioDevice.h, строка 427 · prototype

```
UAudioComponent * FAudioDevice::GetTestComponent(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317453)

<a id="sym-1366993"></a>

## FAudioDevice::StopTestComponent

Source/Runtime/Engine/Public/AudioDevice.h, строка 428 · prototype

```
void FAudioDevice::StopTestComponent()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317454)

<a id="sym-1366994"></a>

## FAudioDevice::HandleDumpSoundInfoCommand

Source/Runtime/Engine/Public/AudioDevice.h, строка 434 · prototype

```
bool FAudioDevice::HandleDumpSoundInfoCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317460)

Комментарий исходника

```
Exec command handlers
```

<a id="sym-1366995"></a>

## FAudioDevice::HandleListWavesCommand

Source/Runtime/Engine/Public/AudioDevice.h, строка 438 · prototype

```
bool FAudioDevice::HandleListWavesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317456)

Комментарий исходника

```
Lists all the playing waveinstances and their associated source
```

<a id="sym-1366996"></a>

## FAudioDevice::HandleListSoundClassesCommand

Source/Runtime/Engine/Public/AudioDevice.h, строка 442 · prototype

```
bool FAudioDevice::HandleListSoundClassesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317458)

Комментарий исходника

```
Lists a summary of loaded sound collated by class
```

<a id="sym-1366997"></a>

## FAudioDevice::HandleShowSoundClassHierarchyCommand

Source/Runtime/Engine/Public/AudioDevice.h, строка 446 · prototype

```
bool FAudioDevice::HandleShowSoundClassHierarchyCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317455)

Комментарий исходника

```
shows sound class hierarchy
```

<a id="sym-1366998"></a>

## FAudioDevice::HandleListSoundClassVolumesCommand

Source/Runtime/Engine/Public/AudioDevice.h, строка 447 · prototype

```
bool FAudioDevice::HandleListSoundClassVolumesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317461)

<a id="sym-1366999"></a>

## FAudioDevice::HandleListAudioComponentsCommand

Source/Runtime/Engine/Public/AudioDevice.h, строка 448 · prototype

```
bool FAudioDevice::HandleListAudioComponentsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317462)

<a id="sym-1367000"></a>

## FAudioDevice::HandleListSoundDurationsCommand

Source/Runtime/Engine/Public/AudioDevice.h, строка 449 · prototype

```
bool FAudioDevice::HandleListSoundDurationsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317463)


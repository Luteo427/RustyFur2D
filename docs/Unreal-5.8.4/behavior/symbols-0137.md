# Записи 136001–137000

[По модулям](README.md) · [Предыдущий том](symbols-0136.md) · [Следующий том](symbols-0138.md)

<a id="sym-136001"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetWeightsFromActiveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 94 · prototype

```
void FDataflowCollectionAddScalarVertexPropertyNode::GetWeightsFromActiveSnapshot(const FManagedArrayCollection & Collection,FName TargetGroupName,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135035)

<a id="sym-136002"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetWeightsFromSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 95 · prototype

```
void FDataflowCollectionAddScalarVertexPropertyNode::GetWeightsFromSnapshot(const FManagedArrayCollection & Collection,const FDataflowToolNodeSnapshot & Snapshot,FName TargetGroupName,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135036)

<a id="sym-136003"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::StoreWeightsInSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 96 · prototype

```
void FDataflowCollectionAddScalarVertexPropertyNode::StoreWeightsInSnapshot(const FManagedArrayCollection & Collection,TConstArrayView<float> InValues,FName TargetGroupName,FDataflowToolNodeSnapshot & OutSnapshot) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135037)

<a id="sym-136004"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::ComputeFinalWeights

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 99 · prototype

```
void FDataflowCollectionAddScalarVertexPropertyNode::ComputeFinalWeights(TConstArrayView<float> InputWeights,TConstArrayView<float> StoredWeights,TArrayView<float> FinalWeights) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135033)

Комментарий исходника

```
use the input and stored weights and process final weights based on the selected override type
```

<a id="sym-136005"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::ComputeWeightsToStore

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 105 · prototype

```
void FDataflowCollectionAddScalarVertexPropertyNode::ComputeWeightsToStore(TConstArrayView<float> InputWeights,TConstArrayView<float> FinalWeights,TConstArrayView<int32> WeightIndices,TArrayView<float> WeightsToStore)
```

[Разбор связанной реализации](symbols-0136.md#sym-135031)

Комментарий исходника

```
Compute weights to store from the final weights, input weights and the selected override type
Only processed the indices contained in WeightIndices, if non-empty
```

<a id="sym-136006"></a>

## FMakeAttributeKeyDataflowNode::FMakeAttributeKeyDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAttributeKeyNodes.h, строка 31 · function

```
FMakeAttributeKeyDataflowNode::FMakeAttributeKeyDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 31–37

```
32 Инициализирует — : FDataflowNode(InParam, InGuid)
34 Вызывает RegisterInputConnection(&GroupIn)
35 Вызывает RegisterInputConnection(&AttributeIn)
36 Вызывает RegisterOutputConnection(&AttributeKeyOut)
```

<a id="sym-136007"></a>

## FMakeAttributeKeyDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAttributeKeyNodes.h, строка 39 · prototype

```
void FMakeAttributeKeyDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135040)

<a id="sym-136008"></a>

## FBreakAttributeKeyDataflowNode::FBreakAttributeKeyDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAttributeKeyNodes.h, строка 61 · function

```
FBreakAttributeKeyDataflowNode::FBreakAttributeKeyDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 61–67

```
62 Инициализирует — : FDataflowNode(InParam, InGuid)
64 Вызывает RegisterInputConnection(&AttributeKeyIn)
65 Вызывает RegisterOutputConnection(&AttributeOut)
66 Вызывает RegisterOutputConnection(&GroupOut)
```

<a id="sym-136009"></a>

## FBreakAttributeKeyDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAttributeKeyNodes.h, строка 69 · prototype

```
void FBreakAttributeKeyDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135041)

<a id="sym-136010"></a>

## UE::Dataflow::DataflowCollectionAttributeKeyNodes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAttributeKeyNodes.h, строка 74 · prototype

```
void UE::Dataflow::DataflowCollectionAttributeKeyNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135039)

<a id="sym-136011"></a>

## FDataflowCollectionEditSkeletonBonesNode::ValidateSkeletalMeshes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkeletonBonesNode.h, строка 42 · function

```
void FDataflowCollectionEditSkeletonBonesNode::ValidateSkeletalMeshes()
```

Выполняет присваивание bValidSkeletalMeshes из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в bValidSkeletalMeshes значение true
```

<a id="sym-136012"></a>

## FDataflowCollectionEditSkeletonBonesNode::UpdateToolSkeleton

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkeletonBonesNode.h, строка 50 · prototype

```
TObjectPtr<USkeleton> FDataflowCollectionEditSkeletonBonesNode::UpdateToolSkeleton(UE::Dataflow::FContext & Context)
```

[Разбор связанной реализации](symbols-0136.md#sym-135053)

Комментарий исходника

```
Update the tool skeleton
```

<a id="sym-136013"></a>

## FDataflowCollectionEditSkeletonBonesNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkeletonBonesNode.h, строка 53 · prototype

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowCollectionEditSkeletonBonesNode::GetRenderParametersImpl() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135051)

Комментарий исходника

```
~ Begin FDataflowPrimitiveNode interface
```

<a id="sym-136014"></a>

## FDataflowCollectionEditSkeletonBonesNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkeletonBonesNode.h, строка 54 · prototype

```
void FDataflowCollectionEditSkeletonBonesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135054)

<a id="sym-136015"></a>

## FDataflowCollectionEditSkeletonBonesNode::AddPrimitiveComponents

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkeletonBonesNode.h, строка 55 · prototype

```
void FDataflowCollectionEditSkeletonBonesNode::AddPrimitiveComponents(UE::Dataflow::FContext & Context,const TSharedPtr<const FManagedArrayCollection> RenderCollection,TObjectPtr<UObject> NodeOwner,TObjectPtr<AActor> RootActor,TArray<TObjectPtr<UPrimitiveComponent>> & PrimitiveComponents)
```

[Разбор связанной реализации](symbols-0136.md#sym-135052)

<a id="sym-136016"></a>

## FDataflowCollectionEditSkeletonBonesNode::OnInvalidate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkeletonBonesNode.h, строка 57 · prototype

```
void FDataflowCollectionEditSkeletonBonesNode::OnInvalidate()
```

[Разбор связанной реализации](symbols-0136.md#sym-135055)

<a id="sym-136017"></a>

## FDataflowCollectionEditSkeletonBonesNode::CanDebugDraw

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkeletonBonesNode.h, строка 59 · function

```
bool FDataflowCollectionEditSkeletonBonesNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-136018"></a>

## FDataflowCollectionEditSkeletonBonesNode::CanDebugDrawViewMode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkeletonBonesNode.h, строка 60 · prototype

```
bool FDataflowCollectionEditSkeletonBonesNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135058)

<a id="sym-136019"></a>

## FDataflowCollectionEditSkeletonBonesNode::DebugDraw

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkeletonBonesNode.h, строка 61 · prototype

```
void FDataflowCollectionEditSkeletonBonesNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135056)

<a id="sym-136020"></a>

## FDataflowVertexSkinWeightData::Num

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 48 · prototype

```
int32 FDataflowVertexSkinWeightData::Num() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135065)

<a id="sym-136021"></a>

## FDataflowVertexSkinWeightData::SetNum

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 49 · prototype

```
void FDataflowVertexSkinWeightData::SetNum(int32 VertexNum)
```

[Разбор связанной реализации](symbols-0136.md#sym-135066)

<a id="sym-136022"></a>

## FDataflowVertexSkinWeightData::Reset

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 50 · prototype

```
void FDataflowVertexSkinWeightData::Reset()
```

[Разбор связанной реализации](symbols-0136.md#sym-135067)

<a id="sym-136023"></a>

## FDataflowVertexSkinWeightData::FromArrays

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 52 · prototype

```
void FDataflowVertexSkinWeightData::FromArrays(int32 VertexIndex,const TArray<int32> & InIndices,const TArray<float> & InWeights)
```

[Разбор связанной реализации](symbols-0136.md#sym-135063)

<a id="sym-136024"></a>

## FDataflowVertexSkinWeightData::ToArrays

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 53 · prototype

```
void FDataflowVertexSkinWeightData::ToArrays(int32 VertexIndex,TArray<int32> & OutIndices,TArray<float> & OutWeights) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135064)

<a id="sym-136025"></a>

## FDataflowVertexSkinWeightData::Serialize

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 55 · prototype

```
bool FDataflowVertexSkinWeightData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0136.md#sym-135068)

<a id="sym-136026"></a>

## FDataflowCollectionEditSkinWeightsNode::FDataflowCollectionEditSkinWeightsNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 86 · prototype

```
UE_API FDataflowCollectionEditSkinWeightsNode::FDataflowCollectionEditSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135070)

<a id="sym-136027"></a>

## FDataflowCollectionEditSkinWeightsNode::ReportVertexWeights

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 137 · prototype

```
UE_API void FDataflowCollectionEditSkinWeightsNode::ReportVertexWeights(UE::Dataflow::FContext & Context,const TArray<TArray<int32>> & SetupIndices,const TArray<TArray<float>> & SetupWeights,const TArray<TArray<int32>> & FinalIndices,const TArray<TArray<float>> & FinalWeights)
```

[Разбор связанной реализации](symbols-0136.md#sym-135078)

Комментарий исходника

```
Report the vertex weights back onto the property ones
```

<a id="sym-136028"></a>

## FDataflowCollectionEditSkinWeightsNode::ExtractVertexWeights

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 140 · prototype

```
UE_API void FDataflowCollectionEditSkinWeightsNode::ExtractVertexWeights(UE::Dataflow::FContext & Context,const TArray<TArray<int32>> & SetupIndices,const TArray<TArray<float>> & SetupWeights,TArrayView<TArray<int32>> FinalIndices,TArrayView<TArray<float>> FinalWeights) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135079)

Комментарий исходника

```
Extract the vertex weights back from the property ones
```

<a id="sym-136029"></a>

## FDataflowCollectionEditSkinWeightsNode::FillAttributeWeights

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 143 · prototype

```
UE_API bool FDataflowCollectionEditSkinWeightsNode::FillAttributeWeights(const FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & IndicesAttributeKey,const FCollectionAttributeKey & WeightsAttributeKey,TArray<TArray<int32>> & AttributeIndices,TArray<TArray<float>> & AttributeWeights)
```

[Разбор связанной реализации](symbols-0136.md#sym-135082)

Комментарий исходника

```
Fill the weight attribute values from the collection
```

<a id="sym-136030"></a>

## FDataflowCollectionEditSkinWeightsNode::GetAttributeWeights

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 147 · prototype

```
UE_API bool FDataflowCollectionEditSkinWeightsNode::GetAttributeWeights(FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & InBoneIndicesKey,const FCollectionAttributeKey & InBoneWeightsKey,TArray<TArray<int32>> & AttributeIndices,TArray<TArray<float>> & AttributeWeights,const bool bCanCompressSkinWeights)
```

[Разбор связанной реализации](symbols-0136.md#sym-135081)

Комментарий исходника

```
Get the weight attribute values and add them if not there
```

<a id="sym-136031"></a>

## FDataflowCollectionEditSkinWeightsNode::SetAttributeWeights

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 152 · prototype

```
UE_API bool FDataflowCollectionEditSkinWeightsNode::SetAttributeWeights(FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & InBoneIndicesKey,const FCollectionAttributeKey & InBoneWeightsKey,const TArray<TArray<int32>> & AttributeIndices,const TArray<TArray<float>> & AttributeWeights)
```

[Разбор связанной реализации](symbols-0136.md#sym-135080)

Комментарий исходника

```
Set back the attribute values into the collection
```

<a id="sym-136032"></a>

## FDataflowCollectionEditSkinWeightsNode::GetBoneIndicesKey

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 157 · prototype

```
UE_API FCollectionAttributeKey FDataflowCollectionEditSkinWeightsNode::GetBoneIndicesKey(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135083)

Комментарий исходника

```
Get the weights attribute key to retrieve/set the weight values
```

<a id="sym-136033"></a>

## FDataflowCollectionEditSkinWeightsNode::GetBoneWeightsKey

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 160 · prototype

```
UE_API FCollectionAttributeKey FDataflowCollectionEditSkinWeightsNode::GetBoneWeightsKey(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135084)

Комментарий исходника

```
Get the weights attribute key to retrieve/set the weight values
```

<a id="sym-136034"></a>

## FDataflowCollectionEditSkinWeightsNode::GetDebugDrawSkeleton

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 162 · function

```
TRefCountPtr<FDataflowDebugDrawSkeletonObject> FDataflowCollectionEditSkinWeightsNode::GetDebugDrawSkeleton() const
```

AST · строки 162–162

```
162 Возвращает SkeletonObject
```

<a id="sym-136035"></a>

## FDataflowCollectionEditSkinWeightsNode::ValidateSkeletalMeshes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 165 · function

```
void FDataflowCollectionEditSkinWeightsNode::ValidateSkeletalMeshes()
```

Выполняет присваивание bValidSkeletalMeshes из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в bValidSkeletalMeshes значение true
```

<a id="sym-136036"></a>

## FDataflowCollectionEditSkinWeightsNode::GetSkeletalMeshOffset

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 168 · prototype

```
UE_API int32 FDataflowCollectionEditSkinWeightsNode::GetSkeletalMeshOffset(const TObjectPtr<USkeletalMesh> & SkeletalMesh) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135089)

Комментарий исходника

```
Return the collection offset given a skeletal mesh
```

<a id="sym-136037"></a>

## FDataflowCollectionEditSkinWeightsNode::MakeEditNodeToolChange

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 171 · prototype

```
UE_API TUniquePtr<class FToolCommandChange> FDataflowCollectionEditSkinWeightsNode::MakeEditNodeToolChange()
```

[Разбор связанной реализации](symbols-0136.md#sym-135095)

<a id="sym-136038"></a>

## FDataflowCollectionEditSkinWeightsNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 176 · prototype

```
UE_API TArray<UE::Dataflow::FRenderingParameter> FDataflowCollectionEditSkinWeightsNode::GetRenderParametersImpl() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135072)

Комментарий исходника

```
~ Begin FDataflowPrimitiveNode interface
```

<a id="sym-136039"></a>

## FDataflowCollectionEditSkinWeightsNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 177 · prototype

```
UE_API void FDataflowCollectionEditSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135076)

<a id="sym-136040"></a>

## FDataflowCollectionEditSkinWeightsNode::OnPropertyChanged

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 178 · prototype

```
UE_API void FDataflowCollectionEditSkinWeightsNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0136.md#sym-135075)

<a id="sym-136041"></a>

## FDataflowCollectionEditSkinWeightsNode::AddPrimitiveComponents

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 179 · prototype

```
UE_API void FDataflowCollectionEditSkinWeightsNode::AddPrimitiveComponents(UE::Dataflow::FContext & Context,const TSharedPtr<const FManagedArrayCollection> RenderCollection,TObjectPtr<UObject> NodeOwner,TObjectPtr<AActor> RootActor,TArray<TObjectPtr<UPrimitiveComponent>> & PrimitiveComponents)
```

[Разбор связанной реализации](symbols-0136.md#sym-135073)

<a id="sym-136042"></a>

## FDataflowCollectionEditSkinWeightsNode::OnInvalidate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 181 · prototype

```
UE_API void FDataflowCollectionEditSkinWeightsNode::OnInvalidate()
```

[Разбор связанной реализации](symbols-0136.md#sym-135085)

<a id="sym-136043"></a>

## FDataflowCollectionEditSkinWeightsNode::CanDebugDraw

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 183 · function

```
bool FDataflowCollectionEditSkinWeightsNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 183–183

```
183 Возвращает true
```

<a id="sym-136044"></a>

## FDataflowCollectionEditSkinWeightsNode::CanDebugDrawViewMode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 184 · prototype

```
UE_API bool FDataflowCollectionEditSkinWeightsNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135088)

<a id="sym-136045"></a>

## FDataflowCollectionEditSkinWeightsNode::DebugDraw

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 185 · prototype

```
UE_API void FDataflowCollectionEditSkinWeightsNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135086)

<a id="sym-136046"></a>

## FDataflowCollectionEditSkinWeightsNode::PostSerialize

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 191 · prototype

```
void FDataflowCollectionEditSkinWeightsNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0136.md#sym-135071)

<a id="sym-136047"></a>

## FDataflowCollectionEditSkinWeightsNode::ComputeInputRefSkeletonHashFromInput

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionEditSkinWeightsNode.h, строка 193 · prototype

```
int32 FDataflowCollectionEditSkinWeightsNode::ComputeInputRefSkeletonHashFromInput(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135077)

<a id="sym-136048"></a>

## FDataflowPrimitiveNode::FDataflowPrimitiveNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowPrimitiveNode.h, строка 18 · function

```
FDataflowPrimitiveNode::FDataflowPrimitiveNode()
```

AST · строки 18–19

```
19 Инициализирует — : Super()
19 Пустое тело функции.
```

<a id="sym-136049"></a>

## FDataflowPrimitiveNode::FDataflowPrimitiveNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowPrimitiveNode.h, строка 21 · function

```
FDataflowPrimitiveNode::FDataflowPrimitiveNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 21–23

```
22 Инициализирует — : Super(Param,InGuid)
22 Пустое тело функции.
```

<a id="sym-136050"></a>

## FDataflowPrimitiveNode::~FDataflowPrimitiveNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowPrimitiveNode.h, строка 26 · prototype

```
FDataflowPrimitiveNode::~FDataflowPrimitiveNode()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136051"></a>

## FDataflowPrimitiveNode::StaticType

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowPrimitiveNode.h, строка 28 · function

```
FName FDataflowPrimitiveNode::StaticType()
```

Возвращает результат FName с аргументами "FDataflowPrimitiveNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FName("FDataflowPrimitiveNode")
```

<a id="sym-136052"></a>

## FDataflowPrimitiveNode::IsA

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowPrimitiveNode.h, строка 30 · function

```
bool FDataflowPrimitiveNode::IsA(FName InType) const
```

AST · строки 30–34

```
32 Возвращает InType.ToString().Equals(StaticType().ToString()) || Super::IsA(InType)
```

<a id="sym-136053"></a>

## FDataflowPrimitiveNode::HasRenderCollectionPrimitives

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowPrimitiveNode.h, строка 36 · function

```
bool FDataflowPrimitiveNode::HasRenderCollectionPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-136054"></a>

## FDataflowPrimitiveNode::AddPrimitiveComponents

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowPrimitiveNode.h, строка 42 · function

```
void FDataflowPrimitiveNode::AddPrimitiveComponents(UE::Dataflow::FContext & Context,const TSharedPtr<const FManagedArrayCollection> RenderCollection,TObjectPtr<UObject> NodeOwner,TObjectPtr<AActor> RootActor,TArray<TObjectPtr<UPrimitiveComponent>> & PrimitiveComponents)
```

AST · строки 42–43

```
43 Пустое тело функции.
```

<a id="sym-136055"></a>

## FDataflowSelectionToolNodeData::DeselectVertices

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 19 · prototype

```
UE_API void FDataflowSelectionToolNodeData::DeselectVertices(TConstArrayView<int32> Vertices)
```

[Разбор связанной реализации](symbols-0136.md#sym-135264)

<a id="sym-136056"></a>

## FDataflowSelectionToolNodeData::DeselectVertices

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 20 · prototype

```
UE_API void FDataflowSelectionToolNodeData::DeselectVertices(const TSet<int32> & Vertices)
```

[Разбор связанной реализации](symbols-0136.md#sym-135265)

<a id="sym-136057"></a>

## FDataflowSelectionToolNodeData::DeselectAllVertices

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 21 · prototype

```
UE_API void FDataflowSelectionToolNodeData::DeselectAllVertices()
```

[Разбор связанной реализации](symbols-0136.md#sym-135266)

<a id="sym-136058"></a>

## FDataflowSelectionToolNodeData::SelectVertices

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 22 · prototype

```
UE_API void FDataflowSelectionToolNodeData::SelectVertices(TConstArrayView<int32> Vertices)
```

[Разбор связанной реализации](symbols-0136.md#sym-135267)

<a id="sym-136059"></a>

## FDataflowSelectionToolNodeData::SelectVertices

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 23 · prototype

```
UE_API void FDataflowSelectionToolNodeData::SelectVertices(const TSet<int32> & Vertices)
```

[Разбор связанной реализации](symbols-0136.md#sym-135268)

<a id="sym-136060"></a>

## FDataflowSelectionToolNodeData::GetSelectedVertices

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 25 · prototype

```
UE_API void FDataflowSelectionToolNodeData::GetSelectedVertices(TSet<int32> & OutSelection) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135269)

<a id="sym-136061"></a>

## FDataflowSelectionToolNodeData::GetVertexSelection

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 27 · prototype

```
UE_API const FDataflowVertexSelection & FDataflowSelectionToolNodeData::GetVertexSelection() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135270)

<a id="sym-136062"></a>

## FDataflowSelectionToolNodeData::Init

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 30 · prototype

```
void FDataflowSelectionToolNodeData::Init(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0136.md#sym-135271)

<a id="sym-136063"></a>

## FDataflowSelectionToolNodeData::LoadFromSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 31 · prototype

```
void FDataflowSelectionToolNodeData::LoadFromSnapshot(const FDataflowToolNodeSnapshot & InSnapshot)
```

[Разбор связанной реализации](symbols-0136.md#sym-135272)

<a id="sym-136064"></a>

## FDataflowSelectionToolNodeData::SaveToSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 32 · prototype

```
void FDataflowSelectionToolNodeData::SaveToSnapshot(FDataflowToolNodeSnapshot & OutSnapshot) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135273)

<a id="sym-136065"></a>

## FDataflowSelectionToolNode::FDataflowSelectionToolNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 50 · prototype

```
FDataflowSelectionToolNode::FDataflowSelectionToolNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135274)

<a id="sym-136066"></a>

## FDataflowSelectionToolNode::LoadData

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 52 · prototype

```
UE_API void FDataflowSelectionToolNode::LoadData(UE::Dataflow::FContext & Context,FDataflowSelectionToolNodeData & OutData) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135275)

<a id="sym-136067"></a>

## FDataflowSelectionToolNode::SaveData

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 53 · prototype

```
UE_API void FDataflowSelectionToolNode::SaveData(const FDataflowSelectionToolNodeData & InData)
```

[Разбор связанной реализации](symbols-0136.md#sym-135276)

<a id="sym-136068"></a>

## FDataflowSelectionToolNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 64 · prototype

```
void FDataflowSelectionToolNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135277)

<a id="sym-136069"></a>

## UE::Dataflow::RegisterSelectionToolNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSelectionToolNode.h, строка 69 · prototype

```
void UE::Dataflow::RegisterSelectionToolNode()
```

[Разбор связанной реализации](symbols-0136.md#sym-135263)

<a id="sym-136070"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowSkeletalMeshNodes,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-136071"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDataflowBoneSelectionChangedNotifyDelegate,const TArray<FName> &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FDataflowBoneSelectionChangedNotifyDelegate,const TArray<FName> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-136072"></a>

## FDataflowDebugDrawSkeletonObject::FDataflowDebugDrawSkeletonObject

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 27 · function

```
FDataflowDebugDrawSkeletonObject::FDataflowDebugDrawSkeletonObject(IDataflowDebugDrawInterface::FDataflowElementsType & InDataflowElements,const FReferenceSkeleton & InReferenceSkeleton,const bool bBonesVisible=true)
```

AST · строки 27–29

```
27 Инициализирует — : FDataflowDebugDrawBaseObject(InDataflowElements), ReferenceSkeleton(InReferenceSkeleton), bBonesVisible(bBonesVisible)
29 Пустое тело функции.
```

<a id="sym-136073"></a>

## FDataflowDebugDrawSkeletonObject::PopulateDataflowElements

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 32 · prototype

```
UE_API void FDataflowDebugDrawSkeletonObject::PopulateDataflowElements()
```

[Разбор связанной реализации](symbols-0136.md#sym-135281)

Комментарий исходника

```
Populate dataflow elements
```

<a id="sym-136074"></a>

## FDataflowDebugDrawSkeletonObject::DrawDataflowElements

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 35 · prototype

```
UE_API void FDataflowDebugDrawSkeletonObject::DrawDataflowElements(FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0136.md#sym-135283)

Комментарий исходника

```
Debug draw dataflow element
```

<a id="sym-136075"></a>

## FDataflowDebugDrawSkeletonObject::ComputeBoundingBox

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 38 · prototype

```
UE_API FBox FDataflowDebugDrawSkeletonObject::ComputeBoundingBox() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135282)

Комментарий исходника

```
Compute the dataflow elements bounding box
```

<a id="sym-136076"></a>

## FDataflowDebugDrawSkeletonObject::OverrideBoneTransforms

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 41 · prototype

```
UE_API void FDataflowDebugDrawSkeletonObject::OverrideBoneTransforms(const TArray<FTransform> & InBoneTransforms)
```

[Разбор связанной реализации](symbols-0136.md#sym-135279)

Комментарий исходника

```
override the bone transforms
```

<a id="sym-136077"></a>

## FDataflowDebugDrawSkeletonObject::GetReferenceSkeleton

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 43 · prototype

```
UE_API const FReferenceSkeleton & FDataflowDebugDrawSkeletonObject::GetReferenceSkeleton() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135280)

<a id="sym-136078"></a>

## FGetSkeletalMeshDataflowNode::FGetSkeletalMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 76 · function

```
FGetSkeletalMeshDataflowNode::FGetSkeletalMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 76–80

```
77 Инициализирует — : FDataflowNode(InParam, InGuid)
79 Вызывает RegisterOutputConnection(&SkeletalMesh)
```

<a id="sym-136079"></a>

## FGetSkeletalMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 82 · prototype

```
UE_API void FGetSkeletalMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135285)

<a id="sym-136080"></a>

## FGetSkeletalMeshDataflowNode::SupportsAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 85 · prototype

```
UE_API bool FGetSkeletalMeshDataflowNode::SupportsAssetProperty(UObject * Asset) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135286)

<a id="sym-136081"></a>

## FGetSkeletalMeshDataflowNode::SetAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 86 · prototype

```
UE_API void FGetSkeletalMeshDataflowNode::SetAssetProperty(UObject * Asset)
```

[Разбор связанной реализации](symbols-0136.md#sym-135287)

<a id="sym-136082"></a>

## FGetSkeletalMeshDataflowNode::CanDebugDraw

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 89 · function

```
bool FGetSkeletalMeshDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-136083"></a>

## FGetSkeletalMeshDataflowNode::CanDebugDrawViewMode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 90 · prototype

```
UE_API bool FGetSkeletalMeshDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135289)

<a id="sym-136084"></a>

## FGetSkeletalMeshDataflowNode::DebugDraw

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 91 · prototype

```
UE_API void FGetSkeletalMeshDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135288)

<a id="sym-136085"></a>

## FGetSkeletonDataflowNode::FGetSkeletonDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 111 · function

```
FGetSkeletonDataflowNode::FGetSkeletonDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 111–115

```
112 Инициализирует — : FDataflowNode(InParam, InGuid)
114 Вызывает RegisterOutputConnection(&Skeleton)
```

<a id="sym-136086"></a>

## FGetSkeletonDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 117 · prototype

```
UE_API void FGetSkeletonDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135290)

<a id="sym-136087"></a>

## FGetSkeletonDataflowNode::SupportsAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 120 · prototype

```
UE_API bool FGetSkeletonDataflowNode::SupportsAssetProperty(UObject * Asset) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135291)

<a id="sym-136088"></a>

## FGetSkeletonDataflowNode::SetAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 121 · prototype

```
UE_API void FGetSkeletonDataflowNode::SetAssetProperty(UObject * Asset)
```

[Разбор связанной реализации](symbols-0136.md#sym-135292)

<a id="sym-136089"></a>

## FGetSkeletonDataflowNode::CanDebugDraw

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 124 · function

```
bool FGetSkeletonDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-136090"></a>

## FGetSkeletonDataflowNode::CanDebugDrawViewMode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 125 · prototype

```
UE_API bool FGetSkeletonDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135294)

<a id="sym-136091"></a>

## FGetSkeletonDataflowNode::DebugDraw

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 126 · prototype

```
UE_API void FGetSkeletonDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135293)

<a id="sym-136092"></a>

## FSkeletalMeshBoneDataflowNode::FSkeletalMeshBoneDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 152 · function

```
FSkeletalMeshBoneDataflowNode::FSkeletalMeshBoneDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 152–157

```
153 Инициализирует — : FDataflowNode(InParam, InGuid)
155 Вызывает RegisterInputConnection(&SkeletalMesh)
156 Вызывает RegisterOutputConnection(&BoneIndexOut)
```

<a id="sym-136093"></a>

## FSkeletalMeshBoneDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 160 · prototype

```
UE_API void FSkeletalMeshBoneDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135295)

<a id="sym-136094"></a>

## FSkeletalMeshReferenceTransformDataflowNode::FSkeletalMeshReferenceTransformDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 181 · function

```
FSkeletalMeshReferenceTransformDataflowNode::FSkeletalMeshReferenceTransformDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 181–187

```
182 Инициализирует — : FDataflowNode(InParam, InGuid)
184 Вызывает RegisterInputConnection(&SkeletalMeshIn)
185 Вызывает RegisterInputConnection(&BoneIndexIn)
186 Вызывает RegisterOutputConnection(&TransformOut)
```

<a id="sym-136095"></a>

## FSkeletalMeshReferenceTransformDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 190 · prototype

```
UE_API void FSkeletalMeshReferenceTransformDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135296)

<a id="sym-136096"></a>

## FGetPhysicsAssetFromSkeletalMeshDataflowNode::FGetPhysicsAssetFromSkeletalMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 209 · function

```
FGetPhysicsAssetFromSkeletalMeshDataflowNode::FGetPhysicsAssetFromSkeletalMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 209–214

```
210 Инициализирует — : FDataflowNode(InParam, InGuid)
212 Вызывает RegisterInputConnection(&SkeletalMesh)
213 Вызывает RegisterOutputConnection(&PhysicsAsset)
```

<a id="sym-136097"></a>

## FGetPhysicsAssetFromSkeletalMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 217 · prototype

```
void FGetPhysicsAssetFromSkeletalMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135297)

<a id="sym-136098"></a>

## UE::Dataflow::RegisterSkeletalMeshNodes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowSkeletalMeshNodes.h, строка 222 · prototype

```
void UE::Dataflow::RegisterSkeletalMeshNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135278)

<a id="sym-136099"></a>

## FDataflowToolNodeSnapshot::GetAllocatedSize

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 27 · prototype

```
uint64 FDataflowToolNodeSnapshot::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135360)

Комментарий исходника

```
Returns the approximate amount of memory taken by the snapshot in bytes
```

<a id="sym-136100"></a>

## FDataflowToolNodeSnapshot::GetDate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 29 · function

```
const FDateTime & FDataflowToolNodeSnapshot::GetDate() const
```

Границы Ctags · строки 29–29

```
29 Возвращает Date
```

<a id="sym-136101"></a>

## FDataflowToolNodeSnapshot::IsLocked

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 30 · function

```
bool FDataflowToolNodeSnapshot::IsLocked() const
```

AST · строки 30–30

```
30 Возвращает bLocked
```

<a id="sym-136102"></a>

## FDataflowToolNodeSnapshotSet::GetSnapshots

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 62 · prototype

```
UE_API TConstArrayView<FDataflowToolNodeSnapshot> FDataflowToolNodeSnapshotSet::GetSnapshots() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135362)

<a id="sym-136103"></a>

## FDataflowToolNodeSnapshotSet::GetActiveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 63 · prototype

```
UE_API const FDataflowToolNodeSnapshot * FDataflowToolNodeSnapshotSet::GetActiveSnapshot() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135363)

<a id="sym-136104"></a>

## FDataflowToolNodeSnapshotSet::AddSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 65 · prototype

```
UE_API FDataflowToolNodeSnapshot & FDataflowToolNodeSnapshotSet::AddSnapshot(bool bNotify=false)
```

[Разбор связанной реализации](symbols-0136.md#sym-135365)

<a id="sym-136105"></a>

## FDataflowToolNodeSnapshotSet::SetActiveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 66 · prototype

```
UE_API void FDataflowToolNodeSnapshotSet::SetActiveSnapshot(int32 ActiveIndex,bool bNotify=false)
```

[Разбор связанной реализации](symbols-0136.md#sym-135364)

<a id="sym-136106"></a>

## FDataflowToolNodeSnapshotSet::RemoveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 67 · prototype

```
UE_API bool FDataflowToolNodeSnapshotSet::RemoveSnapshot(int32 Index,bool bNotify=false)
```

[Разбор связанной реализации](symbols-0136.md#sym-135366)

<a id="sym-136107"></a>

## FDataflowToolNodeSnapshotSet::FindOldestUnlockedSnapShot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 68 · prototype

```
UE_API int32 FDataflowToolNodeSnapshotSet::FindOldestUnlockedSnapShot()
```

[Разбор связанной реализации](symbols-0136.md#sym-135367)

<a id="sym-136108"></a>

## FDataflowToolNodeSnapshotSet::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 70 · prototype

```
FDataflowToolNodeSnapshotSet::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSnapshotSetChanged,FDataflowToolNodeSnapshotSet &)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSnapshotSetChanged,FDataflowToolNodeSnapshotSet &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-136109"></a>

## FDataflowToolNodeSnapshotSet::NotifyChanged

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 74 · prototype

```
void FDataflowToolNodeSnapshotSet::NotifyChanged()
```

[Разбор связанной реализации](symbols-0136.md#sym-135361)

<a id="sym-136110"></a>

## FDataflowToolNode::FDataflowToolNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 91 · prototype

```
GENERATED_USTRUCT_BODY () FDataflowToolNode::FDataflowToolNode()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136111"></a>

## FDataflowToolNode::FDataflowToolNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 93 · prototype

```
UE_API FDataflowToolNode::FDataflowToolNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135368)

<a id="sym-136112"></a>

## FDataflowToolNode::~FDataflowToolNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 94 · prototype

```
UE_API FDataflowToolNode::~FDataflowToolNode()
```

[Разбор связанной реализации](symbols-0136.md#sym-135369)

<a id="sym-136113"></a>

## FDataflowToolNode::GetSnapshots

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 97 · prototype

```
UE_API TConstArrayView<FDataflowToolNodeSnapshot> FDataflowToolNode::GetSnapshots() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135376)

<a id="sym-136114"></a>

## FDataflowToolNode::GetActiveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 98 · prototype

```
UE_API const FDataflowToolNodeSnapshot * FDataflowToolNode::GetActiveSnapshot() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135377)

<a id="sym-136115"></a>

## FDataflowToolNode::AddSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 101 · prototype

```
UE_API FDataflowToolNodeSnapshot & FDataflowToolNode::AddSnapshot()
```

[Разбор связанной реализации](symbols-0136.md#sym-135373)

<a id="sym-136116"></a>

## FDataflowToolNode::RemoveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 102 · prototype

```
UE_API bool FDataflowToolNode::RemoveSnapshot(int32 Index)
```

[Разбор связанной реализации](symbols-0136.md#sym-135374)

<a id="sym-136117"></a>

## FDataflowToolNode::FindOldestUnlockedSnapShot

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 103 · prototype

```
UE_API int32 FDataflowToolNode::FindOldestUnlockedSnapShot()
```

Реализация для этой записи пока не установлена.

<a id="sym-136118"></a>

## FDataflowToolNode::FSnapshotToolChange::FSnapshotToolChange

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 108 · prototype

```
UE_API FDataflowToolNode::FSnapshotToolChange::FSnapshotToolChange(FDataflowToolNode & Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-136119"></a>

## FDataflowToolNode::FSnapshotToolChange::ToString

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 111 · prototype

```
UE_API FString FDataflowToolNode::FSnapshotToolChange::ToString() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135379)

<a id="sym-136120"></a>

## FDataflowToolNode::FSnapshotToolChange::Apply

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 112 · prototype

```
UE_API void FDataflowToolNode::FSnapshotToolChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0136.md#sym-135380)

<a id="sym-136121"></a>

## FDataflowToolNode::FSnapshotToolChange::Revert

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 113 · prototype

```
UE_API void FDataflowToolNode::FSnapshotToolChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0136.md#sym-135381)

<a id="sym-136122"></a>

## FDataflowToolNode::FSnapshotToolChange::SwapApplyRevert

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 115 · prototype

```
UE_API void FDataflowToolNode::FSnapshotToolChange::SwapApplyRevert(UObject * Object,FDataflowToolNode & Node)
```

[Разбор связанной реализации](symbols-0136.md#sym-135382)

<a id="sym-136123"></a>

## FDataflowToolNode::SwapSnapshots

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 123 · prototype

```
UE_API void FDataflowToolNode::SwapSnapshots(FDataflowToolNodeSnapshotSet & InOutSnapshots)
```

[Разбор связанной реализации](symbols-0136.md#sym-135375)

<a id="sym-136124"></a>

## FDataflowToolNode::RegisterNotifyChanged

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 125 · prototype

```
void FDataflowToolNode::RegisterNotifyChanged()
```

[Разбор связанной реализации](symbols-0136.md#sym-135370)

<a id="sym-136125"></a>

## FDataflowToolNode::UnregisterNotifyChanged

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 126 · prototype

```
void FDataflowToolNode::UnregisterNotifyChanged()
```

[Разбор связанной реализации](symbols-0136.md#sym-135371)

<a id="sym-136126"></a>

## FDataflowToolNode::OnSnapshotSetChanged

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowToolNode.h, строка 128 · prototype

```
void FDataflowToolNode::OnSnapshotSetChanged(FDataflowToolNodeSnapshotSet & Set)
```

[Разбор связанной реализации](symbols-0136.md#sym-135372)

<a id="sym-136127"></a>

## FDataflowVertexAttributeEditableNode::FDataflowVertexAttributeEditableNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexAttributeEditableNode.h, строка 19 · function

```
GENERATED_USTRUCT_BODY () FDataflowVertexAttributeEditableNode::FDataflowVertexAttributeEditableNode()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-136128"></a>

## FDataflowVertexAttributeEditableNode::FDataflowVertexAttributeEditableNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexAttributeEditableNode.h, строка 21 · prototype

```
UE_API FDataflowVertexAttributeEditableNode::FDataflowVertexAttributeEditableNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135389)

<a id="sym-136129"></a>

## FDataflowVertexAttributeEditableNode::MakeEditNodeToolChange

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexAttributeEditableNode.h, строка 25 · prototype

```
UE_API TUniquePtr<class FToolCommandChange> FDataflowVertexAttributeEditableNode::MakeEditNodeToolChange()
```

[Разбор связанной реализации](symbols-0136.md#sym-135392)

<a id="sym-136130"></a>

## FDataflowVertexAttributeEditableNode::GetSupportedViewModes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexAttributeEditableNode.h, строка 28 · function

```
void FDataflowVertexAttributeEditableNode::GetSupportedViewModes(UE::Dataflow::FContext & Context,TArray<FName> & OutViewModeNames) const
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает ensure(false)
```

<a id="sym-136131"></a>

## FDataflowVertexAttributeEditableNode::GetVertexAttributeValues

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexAttributeEditableNode.h, строка 31 · function

```
void FDataflowVertexAttributeEditableNode::GetVertexAttributeValues(UE::Dataflow::FContext & Context,TArray<float> & OutValues) const
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает ensure(false)
```

<a id="sym-136132"></a>

## FDataflowVertexAttributeEditableNode::SetVertexAttributeValues

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexAttributeEditableNode.h, строка 34 · function

```
void FDataflowVertexAttributeEditableNode::SetVertexAttributeValues(UE::Dataflow::FContext & Context,const TArray<float> & InValues,const TArray<int32> & InWeightIndices)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает ensure(false)
```

<a id="sym-136133"></a>

## FDataflowVertexAttributeEditableNode::GetExtraVertexMapping

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexAttributeEditableNode.h, строка 37 · prototype

```
UE_API void FDataflowVertexAttributeEditableNode::GetExtraVertexMapping(UE::Dataflow::FContext & Context,FName SelectedViewMode,TArray<int32> & OutMappingToWeight,TArray<TArray<int32>> & OutMappingFromWeight) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135390)

Комментарий исходника

```
Provide a extra indirection vertex mapping - optional will return empty by default
```

<a id="sym-136134"></a>

## IDataflowAddScalarVertexPropertyCallbacks::~IDataflowAddScalarVertexPropertyCallbacks

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 32 · prototype

```
IDataflowAddScalarVertexPropertyCallbacks::~IDataflowAddScalarVertexPropertyCallbacks()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136135"></a>

## IDataflowAddScalarVertexPropertyCallbacks::GetName

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 33 · prototype

```
FName IDataflowAddScalarVertexPropertyCallbacks::GetName() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-136136"></a>

## IDataflowAddScalarVertexPropertyCallbacks::GetTargetGroupNames

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 34 · prototype

```
TArray<FName> IDataflowAddScalarVertexPropertyCallbacks::GetTargetGroupNames() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-136137"></a>

## IDataflowAddScalarVertexPropertyCallbacks::GetTargetGroupInfos

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 35 · function

```
void IDataflowAddScalarVertexPropertyCallbacks::GetTargetGroupInfos(TArray<FTargetGroupInfo> & OutInfos) const
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-136138"></a>

## IDataflowAddScalarVertexPropertyCallbacks::GetRenderingParameters

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 36 · prototype

```
TArray<UE::Dataflow::FRenderingParameter> IDataflowAddScalarVertexPropertyCallbacks::GetRenderingParameters() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-136139"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::Get

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 48 · prototype

```
UE_API FDataflowAddScalarVertexPropertyCallbackRegistry & FDataflowAddScalarVertexPropertyCallbackRegistry::Get()
```

[Разбор связанной реализации](symbols-0136.md#sym-135398)

<a id="sym-136140"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::RegisterCallbacks

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 50 · prototype

```
UE_API void FDataflowAddScalarVertexPropertyCallbackRegistry::RegisterCallbacks(TUniquePtr<IDataflowAddScalarVertexPropertyCallbacks> && Callbacks)
```

[Разбор связанной реализации](symbols-0136.md#sym-135399)

<a id="sym-136141"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::DeregisterCallbacks

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 52 · prototype

```
UE_API void FDataflowAddScalarVertexPropertyCallbackRegistry::DeregisterCallbacks(const FName & CallbacksName)
```

[Разбор связанной реализации](symbols-0136.md#sym-135400)

<a id="sym-136142"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::GetTargetGroupNames

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 54 · prototype

```
UE_API TArray<FName> FDataflowAddScalarVertexPropertyCallbackRegistry::GetTargetGroupNames() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135401)

<a id="sym-136143"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::GetTargetGroupInfo

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 56 · prototype

```
UE_API FTargetGroupInfo FDataflowAddScalarVertexPropertyCallbackRegistry::GetTargetGroupInfo(FName TargetGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135402)

<a id="sym-136144"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::GetRenderingParameters

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 58 · prototype

```
UE_API TArray<UE::Dataflow::FRenderingParameter> FDataflowAddScalarVertexPropertyCallbackRegistry::GetRenderingParameters() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135403)

<a id="sym-136145"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::GetRenderingParameters

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 60 · prototype

```
UE_API TArray<UE::Dataflow::FRenderingParameter> FDataflowAddScalarVertexPropertyCallbackRegistry::GetRenderingParameters(const FName & TargetGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135404)

<a id="sym-136146"></a>

## FScalarVertexPropertyGroup::GENERATED_USTRUCT_BODY

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowVertexPropertyGroup.h, строка 74 · prototype

```
FScalarVertexPropertyGroup::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-136147"></a>

## FDataflowFloatSamplerBase::~FDataflowFloatSamplerBase

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 22 · prototype

```
FDataflowFloatSamplerBase::~FDataflowFloatSamplerBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136148"></a>

## FDataflowFloatSamplerBase::Sample

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 23 · function

```
void FDataflowFloatSamplerBase::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

Границы Ctags · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-136149"></a>

## FDataflowFloatSamplerBase::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 24 · function

```
FBox FDataflowFloatSamplerBase::GetRenderBounds() const
```

Возвращает результат FBox с аргументами EForceInit::ForceInitToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FBox(EForceInit::ForceInitToZero)
```

<a id="sym-136150"></a>

## FDataflowFloatSampler::FDataflowFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 33 · prototype

```
FDataflowFloatSampler::FDataflowFloatSampler()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136151"></a>

## FDataflowFloatSampler::FDataflowFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 34 · prototype

```
FDataflowFloatSampler::FDataflowFloatSampler(const FDataflowFloatSampler &)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136152"></a>

## FDataflowFloatSampler::operator =

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 35 · prototype

```
FDataflowFloatSampler & FDataflowFloatSampler::operator =(const FDataflowFloatSampler &)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-136153"></a>

## FDataflowFloatSampler::FDataflowFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 36 · prototype

```
UE_API FDataflowFloatSampler::FDataflowFloatSampler(const TSharedPtr<const FDataflowFloatSamplerBase> & InImpl)
```

[Разбор связанной реализации](symbols-0136.md#sym-135775)

<a id="sym-136154"></a>

## FDataflowFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 38 · prototype

```
UE_API void FDataflowFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135776)

<a id="sym-136155"></a>

## FDataflowFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 39 · prototype

```
UE_API FBox FDataflowFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135777)

<a id="sym-136156"></a>

## FDataflowFloatSampler::GetImpl

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 41 · function

```
const TSharedPtr<const FDataflowFloatSamplerBase> & FDataflowFloatSampler::GetImpl() const
```

Границы Ctags · строки 41–41

```
41 Возвращает Impl
```

<a id="sym-136157"></a>

## FDataflowVectorSamplerBase::~FDataflowVectorSamplerBase

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 57 · prototype

```
FDataflowVectorSamplerBase::~FDataflowVectorSamplerBase()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136158"></a>

## FDataflowVectorSamplerBase::Sample

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 58 · function

```
void FDataflowVectorSamplerBase::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

Границы Ctags · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-136159"></a>

## FDataflowVectorSamplerBase::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 59 · function

```
FBox FDataflowVectorSamplerBase::GetRenderBounds() const
```

Возвращает результат FBox с аргументами EForceInit::ForceInitToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает FBox(EForceInit::ForceInitToZero)
```

<a id="sym-136160"></a>

## FDataflowVectorSampler::FDataflowVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 68 · prototype

```
FDataflowVectorSampler::FDataflowVectorSampler()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136161"></a>

## FDataflowVectorSampler::FDataflowVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 69 · prototype

```
FDataflowVectorSampler::FDataflowVectorSampler(const FDataflowVectorSampler &)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136162"></a>

## FDataflowVectorSampler::operator =

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 70 · prototype

```
FDataflowVectorSampler & FDataflowVectorSampler::operator =(const FDataflowVectorSampler &)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-136163"></a>

## FDataflowVectorSampler::FDataflowVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 71 · prototype

```
UE_API FDataflowVectorSampler::FDataflowVectorSampler(const TSharedPtr<const FDataflowVectorSamplerBase> & InImpl)
```

[Разбор связанной реализации](symbols-0136.md#sym-135778)

<a id="sym-136164"></a>

## FDataflowVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 73 · prototype

```
UE_API void FDataflowVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135779)

<a id="sym-136165"></a>

## FDataflowVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 74 · prototype

```
UE_API FBox FDataflowVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135780)

<a id="sym-136166"></a>

## FDataflowVectorSampler::GetImpl

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 76 · function

```
const TSharedPtr<const FDataflowVectorSamplerBase> & FDataflowVectorSampler::GetImpl() const
```

Границы Ctags · строки 76–76

```
76 Возвращает Impl
```

<a id="sym-136167"></a>

## FDataflowSamplerTypesStorage::FDataflowSamplerTypesStorage

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 89 · prototype

```
FDataflowSamplerTypesStorage::FDataflowSamplerTypesStorage()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136168"></a>

## FDataflowSamplerTypesStorage::FDataflowSamplerTypesStorage

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 90 · prototype

```
FDataflowSamplerTypesStorage::FDataflowSamplerTypesStorage(const FDataflowSamplerTypesStorage & Other)
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136169"></a>

## FDataflowSamplerTypesStorage::operator =

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 91 · prototype

```
FDataflowSamplerTypesStorage & FDataflowSamplerTypesStorage::operator =(const FDataflowSamplerTypesStorage & Other)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-136170"></a>

## FDataflowSamplerTypesStorage::FDataflowSamplerTypesStorage

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 92 · prototype

```
FDataflowSamplerTypesStorage::FDataflowSamplerTypesStorage(FDataflowSamplerTypesStorage && Other)
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136171"></a>

## FDataflowSamplerTypesStorage::operator =

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 93 · prototype

```
FDataflowSamplerTypesStorage & FDataflowSamplerTypesStorage::operator =(FDataflowSamplerTypesStorage && Other)
```

Явное объявление · строки 93–93

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-136172"></a>

## FDataflowSamplerTypesStorage::FDataflowSamplerTypesStorage

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 94 · function

```
FDataflowSamplerTypesStorage::FDataflowSamplerTypesStorage(const FDataflowFloatSampler & Sampler)
```

AST · строки 94–97

```
95 Инициализирует — : Storage(TInPlaceType<FDataflowFloatSampler>(), Sampler)
96 Пустое тело функции.
```

<a id="sym-136173"></a>

## FDataflowSamplerTypesStorage::FDataflowSamplerTypesStorage

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 98 · function

```
FDataflowSamplerTypesStorage::FDataflowSamplerTypesStorage(const FDataflowVectorSampler & Sampler)
```

AST · строки 98–101

```
99 Инициализирует — : Storage(TInPlaceType<FDataflowVectorSampler>(), Sampler)
100 Пустое тело функции.
```

<a id="sym-136174"></a>

## FDataflowSamplerTypesStorage::TryGet

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 104 · function

```
const T * FDataflowSamplerTypesStorage::TryGet() const
```

AST · строки 104–107

```
106 Возвращает Storage.TryGet<T>()
```

<a id="sym-136175"></a>

## FDataflowConverter::From

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 118 · function

```
void FDataflowConverter::From(const TFromType & From,FDataflowSamplerTypesStorage & To)
```

AST · строки 118–121

```
120 Записывает в To значение TFromType(From)
```

<a id="sym-136176"></a>

## FDataflowConverter::To

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 123 · function

```
void FDataflowConverter::To(const FDataflowSamplerTypesStorage & From,TToType & To)
```

AST · строки 123–129

```
125 Если (const TToType* Ptr = From.TryGet<TToType>())
127   Записывает в To значение *Ptr
```

<a id="sym-136177"></a>

## UE::Dataflow::RegisterSamplerTypes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 159 · prototype

```
void UE::Dataflow::RegisterSamplerTypes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135773)

<a id="sym-136178"></a>

## UE::Dataflow::RegisterSamplerNodes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/SamplerNodes/DataflowSamplerTypes.h, строка 166 · prototype

```
void UE::Dataflow::RegisterSamplerNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135774)

<a id="sym-136179"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.h, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowMeshAttributesTransferNode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-136180"></a>

## FDataflowAttributeProxy::~FDataflowAttributeProxy

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.h, строка 35 · prototype

```
FDataflowAttributeProxy::~FDataflowAttributeProxy()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136181"></a>

## FTransferMeshAttributesDataflowNode::FTransferMeshAttributesDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.h, строка 163 · prototype

```
FTransferMeshAttributesDataflowNode::FTransferMeshAttributesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

Реализация для этой записи пока не установлена.

<a id="sym-136182"></a>

## FTransferMeshAttributesDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.h, строка 188 · prototype

```
void FTransferMeshAttributesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Комментарий исходника

```
Reads Mesh and SourceMesh from Context, transfer proxies and writes the modified mesh back as the node's output.
```

<a id="sym-136183"></a>

## FTransferMeshAttributesDataflowNode::TransferProxies

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.h, строка 196 · prototype

```
void FTransferMeshAttributesDataflowNode::TransferProxies(UE::Dataflow::FContext & Context,const UE::Geometry::FDynamicMesh3 & InSrcDynaMesh,UE::Geometry::FDynamicMesh3 & InOutDstDynaMesh) const
```

Комментарий исходника

```
Constructs an FTransferAttributes operator from InSrcDynaMesh and InOutDstDynaMesh then invokes TransferAttributesToMesh.
@param Context          Dataflow context, forwarded to BuildProxies for any context-dependent lookups.
@param InSrcDynaMesh    Source dynamic mesh to sample attributes from.
@param InOutDstDynaMesh Destination dynamic mesh to receive the transferred attributes.
```

<a id="sym-136184"></a>

## FTransferMeshAttributesDataflowNode::BuildProxies

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.h, строка 207 · prototype

```
void FTransferMeshAttributesDataflowNode::BuildProxies(UE::Geometry::FTransferAttributes & TransferAttributes,const UE::Geometry::FDynamicMeshAttributeSet * SrcAttributes,UE::Geometry::FDynamicMeshAttributeSet * DstAttributes) const
```

Комментарий исходника

```
Converts the AttributeProxies array into concrete geometry proxy objects (FSkinWeightsProxy, FMorphTargetProxy, etc.).
@param TransferAttributes  The operator to populate with proxy objects.
@param SrcAttributes       Attribute set of the source dynamic mesh, used to look up source layers.
@param DstAttributes       Attribute set of the destination dynamic mesh.
```

<a id="sym-136185"></a>

## FTransferMeshAttributesDataflowNode::AddAllAttributes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.h, строка 213 · prototype

```
void FTransferMeshAttributesDataflowNode::AddAllAttributes(UE::Dataflow::FContext & Context)
```

Комментарий исходника

```
Adds all available proxies for transfer.
```

<a id="sym-136186"></a>

## FTransferMeshAttributesDataflowNode::RemoveAllAttributes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.h, строка 216 · prototype

```
void FTransferMeshAttributesDataflowNode::RemoveAllAttributes(UE::Dataflow::FContext & Context)
```

Комментарий исходника

```
Removes all proxies.
```

<a id="sym-136187"></a>

## FTransferMeshAttributesDataflowNode::GetProxies

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.h, строка 225 · function

```
TArray<const ProxyType * > FTransferMeshAttributesDataflowNode::GetProxies() const
```

AST · строки 225–236

```
227 Объявляет — TArray<const ProxyType*> TypedProxies;
228 Перебор — for (const FInstancedStruct& Proxy: AttributeProxies)
230   Если (const ProxyType* TypedProxy = Proxy.GetPtr<ProxyType>())
232     Вызывает TypedProxies.Add(TypedProxy)
235 Возвращает TypedProxies
```

<a id="sym-136188"></a>

## UE::Geometry::FSkinWeightsProxy::FSkinWeightsProxyOptions::FSkinWeightsProxyOptions

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 56 · function

```
UE::Geometry::FSkinWeightsProxy::FSkinWeightsProxyOptions::FSkinWeightsProxyOptions()
```

AST · строки 56–59

```
57 Инициализирует — : MaxNumInfluences(AnimationCore::MaxInlineBoneWeightCount) , bNormalizeToOne(true)
59 Пустое тело функции.
```

<a id="sym-136189"></a>

## UE::Geometry::FSkinWeightsProxy::FSkinWeightsProxy

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 86 · function

```
UE::Geometry::FSkinWeightsProxy::FSkinWeightsProxy(const FDynamicMeshVertexSkinWeightsAttribute * InAttribute,const FName InDstName,const FSkinWeightsProxyOptions & InOptions=FSkinWeightsProxyOptions ())
```

AST · строки 86–95

```
90 Инициализирует — : SrcAttribute(InAttribute) , DstName(InDstName) , Options(InOptions)
94 Вызывает check(SrcAttribute)
```

<a id="sym-136190"></a>

## UE::Geometry::FSkinWeightsProxy::GetOrCreateDestAttribute

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 104 · function

```
bool UE::Geometry::FSkinWeightsProxy::GetOrCreateDestAttribute(FDynamicMesh3 & InDstMesh)
```

AST · строки 104–114

```
106 Объявляет — FDynamicMeshAttributeSet* DstAttributes = InDstMesh.Attributes();
107 Записывает в DstAttribute значение DstAttributes->GetSkinWeightsAttribute(DstName)
108 Если (!DstAttribute)
110   Записывает в DstAttribute значение new FDynamicMeshVertexSkinWeightsAttribute(&InDstMesh)
111   Вызывает DstAttributes->AttachSkinWeightsAttribute(DstName, DstAttribute)
113 Возвращает DstAttribute != nullptr
```

<a id="sym-136191"></a>

## UE::Geometry::FSkinWeightsProxy::Transfer

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 125 · function

```
void UE::Geometry::FSkinWeightsProxy::Transfer(const int32 VertexID,const FIndex3i & Triangle,const FVector3f & BaryWeights) const
```

AST · строки 125–192

```
127 Объявляет — using namespace AnimationCore;
129 Объявляет — FBoneWeights Weight1, Weight2, Weight3;
130 Вызывает SrcAttribute->GetValue(Triangle[0], Weight1)
131 Вызывает SrcAttribute->GetValue(Triangle[1], Weight2)
132 Вызывает SrcAttribute->GetValue(Triangle[2], Weight3)
134 Объявляет — FBoneWeightsSettings BlendSettings;
135 Вызывает BlendSettings.SetNormalizeType(Options.bNormalizeToOne ? EBoneWeightNormalizeType::Always : EBoneWeightNormalizeType::None)
136 Вызывает BlendSettings.SetBlendZeroInfluence(true)
137 Вызывает BlendSettings.SetMaxWeightCount(Options.MaxNumInfluences)
139 Объявляет — FBoneWeights Weights = FBoneWeights::Blend(Weight1, Weight2, Weight3, BaryWeights[0], BaryWeights[1], BaryWeights[2], BlendSettings);
143 Вызывает Weights.Renormalize(BlendSettings)
146 Если (!Options.SourceIndexToBone.IsEmpty() && !Options.TargetBoneToIndex.IsEmpty())
148   Объявляет — FBoneWeightsSettings BoneSettings;
149   Вызывает BoneSettings.SetNormalizeType(EBoneWeightNormalizeType::None)
151   Объявляет — FBoneWeights MappedWeights;
153   Цикл — for (int32 WeightIdx = 0; WeightIdx < Weights.Num(); ++WeightIdx)
155     Объявляет — const FBoneWeight& BoneWeight = Weights[WeightIdx];
157     Объявляет — FBoneIndexType FromIdx = BoneWeight.GetBoneIndex();
158     Объявляет — uint16 FromWeight = BoneWeight.GetRawWeight();
160     Вызывает checkSlow(FromIdx < Options.SourceIndexToBone.Num())
161     Если (FromIdx < Options.SourceIndexToBone.Num())
163       Объявляет — FName BoneName = Options.SourceIndexToBone[FromIdx];
164       Если (Options.TargetBoneToIndex.Contains(BoneName))
166         Объявляет — FBoneIndexType ToIdx = Options.TargetBoneToIndex[BoneName];
167         Объявляет — FBoneWeight MappedBoneWeight(ToIdx, FromWeight);
168         Вызывает MappedWeights.SetBoneWeight(MappedBoneWeight, BoneSettings)
170       Иначе
172         Вызывает UE_LOGF(LogGeometry, Error, "FTransferBoneWeights: Bone name %ls does not exist in the target mesh.", *BoneName.ToString())
177   Если (MappedWeights.Num() == 0)
180     Вызывает MappedWeights.SetBoneWeight(FBoneWeight(0, 1.0f), FBoneWeightsSettings())
182   Иначе
182     Если (Weights.Num() != MappedWeights.Num() && Options.bNormalizeToOne)
185       Вызывает MappedWeights.Renormalize(FBoneWeightsSettings())
188   Записывает в Weights значение MappedWeights
191 Вызывает DstAttribute->SetValue(VertexID, Weights)
```

<a id="sym-136192"></a>

## UE::Geometry::FMorphTargetProxy::FMorphTargetProxy

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 218 · function

```
UE::Geometry::FMorphTargetProxy::FMorphTargetProxy(const FDynamicMeshMorphTargetAttribute * InAttribute,const FName InDstName)
```

AST · строки 218–223

```
219 Инициализирует — : SrcAttribute(InAttribute) , DstName(InDstName)
222 Вызывает check(SrcAttribute)
```

<a id="sym-136193"></a>

## UE::Geometry::FMorphTargetProxy::GetOrCreateDestAttribute

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 231 · function

```
bool UE::Geometry::FMorphTargetProxy::GetOrCreateDestAttribute(FDynamicMesh3 & InDstMesh)
```

AST · строки 231–241

```
233 Объявляет — FDynamicMeshAttributeSet* DstAttributes = InDstMesh.Attributes();
234 Записывает в DstAttribute значение DstAttributes->GetMorphTargetAttribute(DstName)
235 Если (!DstAttribute)
237   Записывает в DstAttribute значение new FDynamicMeshMorphTargetAttribute(&InDstMesh)
238   Вызывает DstAttributes->AttachMorphTargetAttribute(DstName, DstAttribute)
240 Возвращает DstAttribute != nullptr
```

<a id="sym-136194"></a>

## UE::Geometry::FMorphTargetProxy::Transfer

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 252 · function

```
void UE::Geometry::FMorphTargetProxy::Transfer(const int32 VertexID,const FIndex3i & Triangle,const FVector3f & BaryWeights) const
```

AST · строки 252–266

```
254 Объявляет — FVector3f Delta1, Delta2, Delta3;
255 Вызывает SrcAttribute->GetValue(Triangle[0], Delta1)
256 Вызывает SrcAttribute->GetValue(Triangle[1], Delta2)
257 Вызывает SrcAttribute->GetValue(Triangle[2], Delta3)
259 Объявляет — const float Alpha = BaryWeights[0], Beta = BaryWeights[1], Theta = BaryWeights[2];
260 Объявляет — const FVector3f Delta( Alpha * Delta1[0] + Beta * Delta2[0] + Theta * Delta3[0], Alpha * Delta1[1] + Beta * Delta2[1] + Theta * Delta3[1], Alpha * Delta1[2] + Beta * Delta2[2] + Theta * Delta3[2]);
265 Вызывает DstAttribute->SetValue(VertexID, Delta)
```

<a id="sym-136195"></a>

## UE::Geometry::FPolygroupProxy::FPolygroupProxy

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 301 · function

```
UE::Geometry::FPolygroupProxy::FPolygroupProxy(const FDynamicMeshPolygroupAttribute * InAttribute,const FName InDstName)
```

AST · строки 301–306

```
302 Инициализирует — : SrcAttribute(InAttribute) , DstName(InDstName)
305 Вызывает check(SrcAttribute)
```

<a id="sym-136196"></a>

## UE::Geometry::FPolygroupProxy::GetOrCreateDestAttribute

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 314 · function

```
bool UE::Geometry::FPolygroupProxy::GetOrCreateDestAttribute(FDynamicMesh3 & InDstMesh)
```

AST · строки 314–326

```
316 Объявляет — FDynamicMeshAttributeSet* DstAttributes = InDstMesh.Attributes();
317 Записывает в DstAttribute значение FindPolygroupLayerByName(InDstMesh, DstName)
318 Если (!DstAttribute)
320   Объявляет — int32 TargetLayerIdx = DstAttributes->NumPolygroupLayers();
321   Вызывает DstAttributes->SetNumPolygroupLayers(TargetLayerIdx + 1)
322   Записывает в DstAttribute значение DstAttributes->GetPolygroupLayer(TargetLayerIdx)
323   Вызывает DstAttribute->SetName(DstName)
325 Возвращает DstAttribute != nullptr
```

<a id="sym-136197"></a>

## UE::Geometry::FPolygroupProxy::Transfer

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 335 · function

```
void UE::Geometry::FPolygroupProxy::Transfer(const int32 SrcTriangleID,const int32 DstTriangleID) const
```

AST · строки 335–338

```
337 Вызывает DstAttribute->SetValue(DstTriangleID, SrcAttribute->GetValue(SrcTriangleID))
```

<a id="sym-136198"></a>

## UE::Geometry::FTriangleLabelProxy::FTriangleLabelProxy

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 362 · function

```
UE::Geometry::FTriangleLabelProxy::FTriangleLabelProxy(const FDynamicMeshTriangleLabelAttribute * InAttribute,const FName InDstName)
```

AST · строки 362–367

```
363 Инициализирует — : SrcAttribute(InAttribute) , DstName(InDstName)
366 Вызывает check(SrcAttribute)
```

<a id="sym-136199"></a>

## UE::Geometry::FTriangleLabelProxy::GetOrCreateDestAttribute

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 375 · function

```
bool UE::Geometry::FTriangleLabelProxy::GetOrCreateDestAttribute(FDynamicMesh3 & InDstMesh)
```

AST · строки 375–385

```
377 Объявляет — FDynamicMeshAttributeSet* DstAttributes = InDstMesh.Attributes();
378 Записывает в DstAttribute значение DstAttributes->FindTriangleLabelAttribute(DstName)
379 Если (!DstAttribute)
381   Записывает в DstAttribute значение new FDynamicMeshTriangleLabelAttribute(&InDstMesh)
382   Вызывает DstAttributes->AttachTriangleLabelAttribute(DstName, DstAttribute)
384 Возвращает DstAttribute != nullptr
```

<a id="sym-136200"></a>

## UE::Geometry::FTriangleLabelProxy::Transfer

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 394 · function

```
void UE::Geometry::FTriangleLabelProxy::Transfer(const int32 SrcTriangleID,const int32 DstTriangleID) const
```

AST · строки 394–397

```
396 Вызывает DstAttribute->SetValue(DstTriangleID, SrcAttribute->GetValue(SrcTriangleID))
```

<a id="sym-136201"></a>

## UE::Geometry::FTransferAttributes::FTransferAttributes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 440 · prototype

```
UE::Geometry::FTransferAttributes::FTransferAttributes(const FDynamicMesh3 * InSourceMesh,const FDynamicMeshAABBTree3 * InSourceBVH=nullptr)
```

[Разбор связанной реализации](symbols-0136.md#sym-135962)

Комментарий исходника

```
Constructs the operator with a mandatory source mesh and an optional pre-built BVH.
Providing a BVH is an optimization when the same source mesh is used for multiple targets.

@param InSourceMesh  The mesh whose attributes will be sampled. Must outlive this object.
@param InSourceBVH   Optional pre-built spatial acceleration structure for InSourceMesh.
                     If null, an internal BVH is constructed on the first transfer call.
```

<a id="sym-136202"></a>

## UE::Geometry::FTransferAttributes::~FTransferAttributes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 442 · prototype

```
UE::Geometry::FTransferAttributes::~FTransferAttributes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135963)

<a id="sym-136203"></a>

## UE::Geometry::FTransferAttributes::Validate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 448 · prototype

```
EOperationValidationResult UE::Geometry::FTransferAttributes::Validate()
```

[Разбор связанной реализации](symbols-0136.md#sym-135965)

Комментарий исходника

```
Validates that all required inputs are set before running the transfer.
@return EOperationValidationResult::Ok if the operator is ready to run.
```

<a id="sym-136204"></a>

## UE::Geometry::FTransferAttributes::TransferAttributesToMesh

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 457 · prototype

```
bool UE::Geometry::FTransferAttributes::TransferAttributesToMesh(FDynamicMesh3 & InOutTargetMesh)
```

[Разбор связанной реализации](symbols-0136.md#sym-135971)

Комментарий исходника

```
Executes the configured attribute transfer, writing results into InOutTargetMesh.
All registered vertex and triangle proxies are applied in order.

@param InOutTargetMesh  The mesh to receive the transferred attributes.
@return true on success, false if the operation was cancelled or an error occurred.
```

<a id="sym-136205"></a>

## UE::Geometry::FTransferAttributes::AddVertexProxy

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 465 · function

```
void UE::Geometry::FTransferAttributes::AddVertexProxy(ArgTypes &&...Args)
```

AST · строки 465–468

```
467 Вызывает VertexProxies.Emplace(FVertexProxy(TInPlaceType<T>(), Forward<ArgTypes>(Args)...))
```

<a id="sym-136206"></a>

## UE::Geometry::FTransferAttributes::AddTriangleProxy

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 477 · function

```
void UE::Geometry::FTransferAttributes::AddTriangleProxy(ArgTypes &&...Args)
```

AST · строки 477–480

```
479 Вызывает TriangleProxies.Emplace(FTriangleProxy(TInPlaceType<T>(), Forward<ArgTypes>(Args)...))
```

<a id="sym-136207"></a>

## UE::Geometry::FTransferAttributes::GetClosestSample

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 589 · prototype

```
FClosestSample UE::Geometry::FTransferAttributes::GetClosestSample(const FVector3d & InPoint,const FVector3f & InNormal=FVector3f::Zero ()) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135972)

Комментарий исходника

```
Returns the closest point on the source mesh surface to InPoint, filtered by InNormal when NormalThreshold >= 0.
The result triangle ID is set to InvalidID when no match satisfies the configured constraints.

@param InPoint   Query point in world space.
@param InNormal  Query normal used for the normal-angle filter. Pass FVector3f::Zero() to skip normal filtering.
@return FClosestSample with the enclosing triangle ID and barycentric coordinates, or InvalidID if no match.
```

<a id="sym-136208"></a>

## UE::Geometry::FTransferAttributes::Cancelled

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 592 · prototype

```
bool UE::Geometry::FTransferAttributes::Cancelled()
```

[Разбор связанной реализации](symbols-0136.md#sym-135964)

Комментарий исходника

```
@return if true, abort the computation.
```

<a id="sym-136209"></a>

## UE::Geometry::FTransferAttributes::FindClosestPointOnSourceSurface

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 600 · prototype

```
bool UE::Geometry::FTransferAttributes::FindClosestPointOnSourceSurface(const FVector3d & InPoint,const FTransformSRT3d & InToWorld,int32 & OutTriID,FVector3d & OutBary) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135973)

Комментарий исходника

```
Find the closest point on the surface of the source mesh and return the ID of the triangle containing it and its
barycentric coordinates.

@return true if point is found, false otherwise
```

<a id="sym-136210"></a>

## UE::Geometry::FTransferAttributes::TransferUsingClosestPoint

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 610 · prototype

```
bool UE::Geometry::FTransferAttributes::TransferUsingClosestPoint(FDynamicMesh3 & InOutTargetMesh,const TUniquePtr<FMeshNormals> & InTargetMeshNormals)
```

[Разбор связанной реализации](symbols-0136.md#sym-135979)

Комментарий исходника

```
Drives the full closest-point transfer: processes both vertex proxies and triangle proxies.
Called internally by TransferAttributesToMesh when TransferMethod == ClosestPointOnSurface.

@param InOutTargetMesh          Mesh being modified.
@param InTargetMeshNormals      Per-vertex normals for the target mesh, used for normal-angle filtering.
@return false if the operation was cancelled, true otherwise.
```

<a id="sym-136211"></a>

## UE::Geometry::FTransferAttributes::TransferVerticesUsingClosestPoint

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 620 · prototype

```
int32 UE::Geometry::FTransferAttributes::TransferVerticesUsingClosestPoint(FDynamicMesh3 & InOutTargetMesh,const TUniquePtr<FMeshNormals> & InTargetMeshNormals)
```

[Разбор связанной реализации](symbols-0136.md#sym-135980)

Комментарий исходника

```
Iterates over target vertices (or TargetVerticesSubset), finds the closest source surface point for each,
and dispatches to all registered vertex proxies.

@param InOutTargetMesh          Mesh being modified; vertex attributes are written here.
@param InTargetMeshNormals      Per-vertex normals for the target mesh used in normal filtering.
@return Number of target vertices that were successfully matched to a source surface point.
```

<a id="sym-136212"></a>

## UE::Geometry::FTransferAttributes::TransferTrianglesUsingClosestPoint

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/Transfer/TransferAttributes.h, строка 629 · prototype

```
int32 UE::Geometry::FTransferAttributes::TransferTrianglesUsingClosestPoint(FDynamicMesh3 & InOutTargetMesh)
```

[Разбор связанной реализации](symbols-0136.md#sym-135985)

Комментарий исходника

```
Iterates over target triangles (or TargetTrianglesSubset), finds the closest source triangle for each,
and dispatches to all registered triangle proxies.

@param InOutTargetMesh  Mesh being modified; triangle attributes are written here.
@return Number of target triangles that were successfully matched to a source triangle.
```

<a id="sym-136213"></a>

## FDataflowBoolVolume::FDataflowBoolVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowBoolVolume.h, строка 26 · function

```
FDataflowBoolVolume::FDataflowBoolVolume()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-136214"></a>

## FDataflowBoolVolume::~FDataflowBoolVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowBoolVolume.h, строка 27 · function

```
FDataflowBoolVolume::~FDataflowBoolVolume()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-136215"></a>

## FDataflowBoolVolume::GetBoolVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowBoolVolume.h, строка 29 · prototype

```
TSharedPtr<const UE::DataflowVolume::Private::FDataflowBoolVolumeImpl> FDataflowBoolVolume::GetBoolVolumeImpl() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136281)

<a id="sym-136216"></a>

## FDataflowBoolVolume::GetBoolVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowBoolVolume.h, строка 30 · prototype

```
TSharedPtr<UE::DataflowVolume::Private::FDataflowBoolVolumeImpl> FDataflowBoolVolume::GetBoolVolumeImpl()
```

[Разбор связанной реализации](symbols-0137.md#sym-136282)

<a id="sym-136217"></a>

## FDataflowBoolVolume::GetVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowBoolVolume.h, строка 32 · prototype

```
FVector FDataflowBoolVolume::GetVoxelSize() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136283)

<a id="sym-136218"></a>

## FDataflowBoolVolume::FDataflowBoolVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowBoolVolume.h, строка 35 · prototype

```
FDataflowBoolVolume::FDataflowBoolVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowBoolVolumeImpl> InBoolVolume)
```

[Разбор связанной реализации](symbols-0137.md#sym-136280)

<a id="sym-136219"></a>

## FDataflowFloatVectorVolume::FDataflowFloatVectorVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 32 · function

```
FDataflowFloatVectorVolume::FDataflowFloatVectorVolume()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-136220"></a>

## FDataflowFloatVectorVolume::~FDataflowFloatVectorVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 33 · function

```
FDataflowFloatVectorVolume::~FDataflowFloatVectorVolume()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-136221"></a>

## FDataflowFloatVectorVolume::GetFloatVectorVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 35 · prototype

```
TSharedPtr<const UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl> FDataflowFloatVectorVolume::GetFloatVectorVolumeImpl() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136300)

<a id="sym-136222"></a>

## FDataflowFloatVectorVolume::GetFloatVectorVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 36 · prototype

```
TSharedPtr<UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl> FDataflowFloatVectorVolume::GetFloatVectorVolumeImpl()
```

[Разбор связанной реализации](symbols-0137.md#sym-136301)

<a id="sym-136223"></a>

## FDataflowFloatVectorVolume::GetVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 38 · prototype

```
FVector FDataflowFloatVectorVolume::GetVoxelSize() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136304)

<a id="sym-136224"></a>

## FDataflowFloatVectorVolume::GetVectorType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 39 · prototype

```
FString FDataflowFloatVectorVolume::GetVectorType() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136302)

<a id="sym-136225"></a>

## FDataflowFloatVectorVolume::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 41 · prototype

```
void FDataflowFloatVectorVolume::VolumeSample(const TArray<FVector> & InPoints,TArray<FVector> & OutValues) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136303)

<a id="sym-136226"></a>

## FDataflowFloatVectorVolume::ComputeDivergence

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 43 · prototype

```
FDataflowFloatVolume FDataflowFloatVectorVolume::ComputeDivergence(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume=nullptr) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136305)

<a id="sym-136227"></a>

## FDataflowFloatVectorVolume::ComputeMagnitude

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 44 · prototype

```
FDataflowFloatVolume FDataflowFloatVectorVolume::ComputeMagnitude(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume=nullptr) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136306)

<a id="sym-136228"></a>

## FDataflowFloatVectorVolume::ComputeCurl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 45 · prototype

```
FDataflowFloatVectorVolume FDataflowFloatVectorVolume::ComputeCurl(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume=nullptr) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136307)

<a id="sym-136229"></a>

## FDataflowFloatVectorVolume::ComputeNormalize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 46 · prototype

```
FDataflowFloatVectorVolume FDataflowFloatVectorVolume::ComputeNormalize(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume=nullptr) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136308)

<a id="sym-136230"></a>

## FDataflowFloatVectorVolume::FDataflowFloatVectorVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVectorVolume.h, строка 49 · prototype

```
FDataflowFloatVectorVolume::FDataflowFloatVectorVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl> InFloatVectorVolume)
```

[Разбор связанной реализации](symbols-0137.md#sym-136299)

<a id="sym-136231"></a>

## FDataflowFloatVolume::FDataflowFloatVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 31 · function

```
FDataflowFloatVolume::FDataflowFloatVolume()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-136232"></a>

## FDataflowFloatVolume::~FDataflowFloatVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 32 · function

```
FDataflowFloatVolume::~FDataflowFloatVolume()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-136233"></a>

## FDataflowFloatVolume::GetFloatVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 34 · prototype

```
TSharedPtr<const UE::DataflowVolume::Private::FDataflowFloatVolumeImpl> FDataflowFloatVolume::GetFloatVolumeImpl() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136337)

<a id="sym-136234"></a>

## FDataflowFloatVolume::GetFloatVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 35 · prototype

```
TSharedPtr<UE::DataflowVolume::Private::FDataflowFloatVolumeImpl> FDataflowFloatVolume::GetFloatVolumeImpl()
```

[Разбор связанной реализации](symbols-0137.md#sym-136338)

<a id="sym-136235"></a>

## FDataflowFloatVolume::GetVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 37 · prototype

```
FVector FDataflowFloatVolume::GetVoxelSize() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136339)

<a id="sym-136236"></a>

## FDataflowFloatVolume::CreateSphereSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 40 · prototype

```
FDataflowFloatVolume FDataflowFloatVolume::CreateSphereSDF(const float InVoxelSize,const float InRadius,const FVector & InCenter)
```

[Разбор связанной реализации](symbols-0137.md#sym-136340)

Комментарий исходника

```
Create a sphere SDF
```

<a id="sym-136237"></a>

## FDataflowFloatVolume::CreateCubeSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 43 · prototype

```
FDataflowFloatVolume FDataflowFloatVolume::CreateCubeSDF(const float InScale,const FVector & InCenter,const float InVoxelSize)
```

[Разбор связанной реализации](symbols-0137.md#sym-136341)

Комментарий исходника

```
Create a cube SDF
```

<a id="sym-136238"></a>

## FDataflowFloatVolume::CreatePlatonicSolidSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 46 · prototype

```
FDataflowFloatVolume FDataflowFloatVolume::CreatePlatonicSolidSDF(const int32 InFaceCount,const float InScale,const FVector & InCenter,const float InVoxelSize)
```

[Разбор связанной реализации](symbols-0137.md#sym-136342)

Комментарий исходника

```
Create different types of solid SDF
```

<a id="sym-136239"></a>

## FDataflowFloatVolume::CreateVolumeFromMeshDescription

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 49 · prototype

```
FDataflowFloatVolume FDataflowFloatVolume::CreateVolumeFromMeshDescription(const FMeshDescription & InMeshDescription,const FTransform & InTransform,const float InVoxelSize,const FDataflowVolume & InReferenceGrid,const EDataflowVolumeOutputType InOutputType,const FString & InGridName,const bool InUseWorldSpaceUnits,const float InExteriorBand,const float InInteriorBand,const int32 InExteriorBandVoxels,const int32 InInteriorBandVoxels,const bool bFillInterior,const bool bPreserveHoles,const float InIsoValue,FDataflowIntVolume & OutFaceIndexVolume)
```

[Разбор связанной реализации](symbols-0137.md#sym-136343)

Комментарий исходника

```
Create a volume from MeshDescription
```

<a id="sym-136240"></a>

## FDataflowFloatVolume::VolumeToSpheres

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 67 · prototype

```
void FDataflowFloatVolume::VolumeToSpheres(const int32 InMinSphereCount,const int32 InMaxSphereCount,const bool InOverlapping,const float InMinRadius,const float InMaxRadius,const float InIsoValue,const int32 InInstanceCount,TArray<FVector> & OutSphereCenters,TArray<float> & OutSphereRadii) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136344)

Комментарий исходника

```
Compute sphere packing in an SDF volume using original algorithm
```

<a id="sym-136241"></a>

## FDataflowFloatVolume::VolumeToSpheresImproved

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 79 · prototype

```
void FDataflowFloatVolume::VolumeToSpheresImproved(const int32 InMinSphereCount,const int32 InMaxSphereCount,const bool InOverlapping,const float InMinRadius,const float InMaxRadius,const float InIsoValue,const int32 InInstanceCount,const int32 InRandomSeed,const EDataflowVolumeScatterType InScatterType,const float InSpread,const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,TArray<FVector> & OutSphereCenters,TArray<float> & OutSphereRadii) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136345)

Комментарий исходника

```
Compute sphere packing in an SDF volume using improved algorithm
```

<a id="sym-136242"></a>

## FDataflowFloatVolume::CovertSDFToFogVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 96 · prototype

```
FDataflowFloatVolume FDataflowFloatVolume::CovertSDFToFogVolume(const bool InPruneTolerance,const float InTolerance,const bool InFloodFillOutput,const bool InActivateInteriror) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136346)

Комментарий исходника

```
Convert SDF to Fog Volume
```

<a id="sym-136243"></a>

## FDataflowFloatVolume::CovertFogVolumeToSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 99 · prototype

```
FDataflowFloatVolume FDataflowFloatVolume::CovertFogVolumeToSDF(const float InFogIsoValue,const bool InPruneTolerance,const float InTolerance,const bool InFloodFillOutput,const bool InActivateInteriror) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136347)

Комментарий исходника

```
Convert SDF to Fog Volume
```

<a id="sym-136244"></a>

## FDataflowFloatVolume::ConvertVolumeToMeshDescription

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 107 · prototype

```
void FDataflowFloatVolume::ConvertVolumeToMeshDescription(const float InIsoValue,const float InAdaptivity,FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136348)

Комментарий исходника

```
Convert volume to MeshDescription
```

<a id="sym-136245"></a>

## FDataflowFloatVolume::UniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 110 · prototype

```
void FDataflowFloatVolume::UniformVolumeScatter(const int32 InMinNumberOfPoints,const int32 InMaxNumberOfPoints,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136349)

Комментарий исходника

```
Compute uniform point scatter in an SDF volume
```

<a id="sym-136246"></a>

## FDataflowFloatVolume::DenseUniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 119 · prototype

```
void FDataflowFloatVolume::DenseUniformVolumeScatter(const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136350)

Комментарий исходника

```
Compute dense uniform point scatter in an SDF volume
```

<a id="sym-136247"></a>

## FDataflowFloatVolume::NonUniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 128 · prototype

```
void FDataflowFloatVolume::NonUniformVolumeScatter(const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136351)

Комментарий исходника

```
Compute a non uniform point scatter in an SDF volume
```

<a id="sym-136248"></a>

## FDataflowFloatVolume::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 137 · prototype

```
void FDataflowFloatVolume::VolumeSample(const TArray<FVector> & InPoints,TArray<float> & OutValues) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136352)

Комментарий исходника

```
Sample a volume
```

<a id="sym-136249"></a>

## FDataflowFloatVolume::ComputeGradient

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 140 · prototype

```
FDataflowFloatVectorVolume FDataflowFloatVolume::ComputeGradient(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume=nullptr) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136353)

Комментарий исходника

```
Compute gradient
```

<a id="sym-136250"></a>

## FDataflowFloatVolume::ComputeCurvature

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 143 · prototype

```
FDataflowFloatVolume FDataflowFloatVolume::ComputeCurvature(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume=nullptr) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136354)

Комментарий исходника

```
Compute curvature
```

<a id="sym-136251"></a>

## FDataflowFloatVolume::ComputeLaplacian

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 146 · prototype

```
FDataflowFloatVolume FDataflowFloatVolume::ComputeLaplacian(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume=nullptr) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136355)

Комментарий исходника

```
Compute Laplacian
```

<a id="sym-136252"></a>

## FDataflowFloatVolume::ComputeClosestPoint

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 149 · prototype

```
FDataflowFloatVectorVolume FDataflowFloatVolume::ComputeClosestPoint(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume=nullptr) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136356)

Комментарий исходника

```
Compute ClosestPoint
```

<a id="sym-136253"></a>

## FDataflowFloatVolume::VolumeCombine

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 152 · prototype

```
FDataflowFloatVolume FDataflowFloatVolume::VolumeCombine(const FDataflowFloatVolume & InVolumeB,const EDataflowVolumeSDFCombineOperation InOperation,const float InMultiplierA,const float InMultiplierB,const EDataflowVolumeSDFCombineResample InResample,const EDataflowVolumeSDFCombineInterpolation InInterpolation,const bool InPruneDegenerateTiles,const float InPruneTol) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136357)

Комментарий исходника

```
Combine SDF volumes
```

<a id="sym-136254"></a>

## FDataflowFloatVolume::VolumeToSpheresWithRelaxation

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 163 · prototype

```
void FDataflowFloatVolume::VolumeToSpheresWithRelaxation(const int32 InPointCount,const int32 InScatterRandomSeed,const float InMinRadius,const float InMaxRadius,const int32 InRandomSeed,const float InIsoValue,const float InSpread,const bool InRemoveSpheres,const bool InApplyRelaxation,const int32 InSteps,const float InStepScalar,const bool InCorrectAgainstSurface,const float InDistanceThreshold,TArray<FSphere> & OutSpheres) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136358)

Комментарий исходника

```
Compute sphere packing in an SDF volume with relaxation
```

<a id="sym-136255"></a>

## FDataflowFloatVolume::FDataflowFloatVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowFloatVolume.h, строка 183 · prototype

```
FDataflowFloatVolume::FDataflowFloatVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowFloatVolumeImpl> InFloatVolume)
```

[Разбор связанной реализации](symbols-0137.md#sym-136336)

<a id="sym-136256"></a>

## FDataflowIntVolume::FDataflowIntVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowIntVolume.h, строка 26 · function

```
FDataflowIntVolume::FDataflowIntVolume()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-136257"></a>

## FDataflowIntVolume::~FDataflowIntVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowIntVolume.h, строка 27 · function

```
FDataflowIntVolume::~FDataflowIntVolume()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-136258"></a>

## FDataflowIntVolume::GetIntVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowIntVolume.h, строка 29 · prototype

```
TSharedPtr<const UE::DataflowVolume::Private::FDataflowIntVolumeImpl> FDataflowIntVolume::GetIntVolumeImpl() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136422)

<a id="sym-136259"></a>

## FDataflowIntVolume::GetIntVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowIntVolume.h, строка 30 · prototype

```
TSharedPtr<UE::DataflowVolume::Private::FDataflowIntVolumeImpl> FDataflowIntVolume::GetIntVolumeImpl()
```

[Разбор связанной реализации](symbols-0137.md#sym-136423)

<a id="sym-136260"></a>

## FDataflowIntVolume::GetVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowIntVolume.h, строка 32 · prototype

```
FVector FDataflowIntVolume::GetVoxelSize() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136425)

<a id="sym-136261"></a>

## FDataflowIntVolume::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowIntVolume.h, строка 35 · prototype

```
void FDataflowIntVolume::VolumeSample(const TArray<FVector> & InPoints,TArray<int32> & OutValues) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136426)

Комментарий исходника

```
Sample a volume
```

<a id="sym-136262"></a>

## FDataflowIntVolume::FDataflowIntVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowIntVolume.h, строка 40 · prototype

```
FDataflowIntVolume::FDataflowIntVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowIntVolumeImpl> InIntVolume)
```

[Разбор связанной реализации](symbols-0137.md#sym-136421)

<a id="sym-136263"></a>

## FDataflowIntVolume::SetIntVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowIntVolume.h, строка 42 · prototype

```
void FDataflowIntVolume::SetIntVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowIntVolumeImpl> InIntVolume)
```

[Разбор связанной реализации](symbols-0137.md#sym-136424)

<a id="sym-136264"></a>

## FDataflowVolume::FDataflowVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 23 · function

```
FDataflowVolume::FDataflowVolume()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-136265"></a>

## FDataflowVolume::~FDataflowVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 24 · function

```
FDataflowVolume::~FDataflowVolume()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-136266"></a>

## FDataflowVolume::GetNumActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 26 · prototype

```
int32 FDataflowVolume::GetNumActiveVoxels(const float InIsovalue,bool bInteriorMaskOnly=false) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136446)

<a id="sym-136267"></a>

## FDataflowVolume::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 27 · prototype

```
void FDataflowVolume::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly=false) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136447)

<a id="sym-136268"></a>

## FDataflowVolume::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 28 · prototype

```
FBox FDataflowVolume::GetVolumeBoundingBox() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136448)

<a id="sym-136269"></a>

## FDataflowVolume::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 30 · prototype

```
bool FDataflowVolume::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136449)

<a id="sym-136270"></a>

## FDataflowVolume::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 33 · prototype

```
FString FDataflowVolume::VolumeInfo() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136445)

Комментарий исходника

```
Prints Volume info into string
```

<a id="sym-136271"></a>

## FDataflowVolume::GetType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 34 · function

```
FName FDataflowVolume::GetType() const
```

AST · строки 34–34

```
34 Возвращает Type
```

<a id="sym-136272"></a>

## FDataflowVolume::Cast

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 62 · function

```
T * FDataflowVolume::Cast()
```

AST · строки 62–73

```
64 Если (std::is_base_of_v<FDataflowVolume, T>)
66   Если (Type == T::TypeName)
68     Возвращает static_cast<T*>(this)
72 Возвращает nullptr
```

<a id="sym-136273"></a>

## FDataflowVolume::Cast

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 76 · function

```
const T * FDataflowVolume::Cast() const
```

AST · строки 76–87

```
78 Если (std::is_base_of_v<FDataflowVolume, T>)
80   Если (Type == T::TypeName)
82     Возвращает static_cast<const T*>(this)
86 Возвращает nullptr
```

<a id="sym-136274"></a>

## FDataflowVolume::GetVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 89 · function

```
TSharedPtr<const UE::DataflowVolume::Private::FDataflowVolumeImpl> FDataflowVolume::GetVolume() const
```

AST · строки 89–89

```
89 Возвращает Volume
```

<a id="sym-136275"></a>

## FDataflowVolume::FDataflowVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolume.h, строка 92 · prototype

```
FDataflowVolume::FDataflowVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowVolumeImpl> InVolume,const FName InType)
```

[Разбор связанной реализации](symbols-0137.md#sym-136444)

<a id="sym-136276"></a>

## FDataflowVolumeTypes::GENERATED_USTRUCT_BODY

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolumeAnyType.h, строка 30 · prototype

```
FDataflowVolumeTypes::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-136277"></a>

## FDataflowConverter::From

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolumeAnyType.h, строка 40 · function

```
void FDataflowConverter::From(const TFromType & From,FDataflowVolume & To)
```

Выполняет присваивание To из From. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в To значение From
```

<a id="sym-136278"></a>

## FDataflowConverter::To

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolumeAnyType.h, строка 46 · function

```
void FDataflowConverter::To(const FDataflowVolume & From,TToType & To)
```

AST · строки 46–52

```
48 Если (const TToType& Typed = From.Cast<TToType>())
50   Записывает в To значение Typed
```

<a id="sym-136279"></a>

## UE::Dataflow::RegisterVolumeAnyTypes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Internal/Dataflow/DataflowVolumeAnyType.h, строка 57 · prototype

```
void UE::Dataflow::RegisterVolumeAnyTypes()
```

[Разбор связанной реализации](symbols-0137.md#sym-136457)

<a id="sym-136280"></a>

## FDataflowBoolVolume::FDataflowBoolVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolume.cpp, строка 10 · function

```
FDataflowBoolVolume::FDataflowBoolVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowBoolVolumeImpl> InBoolVolume)
```

AST · строки 10–14

```
11 Инициализирует — : FDataflowVolume(InBoolVolume, FDataflowBoolVolume::TypeName)
13 Операция — static_assert(sizeof(FDataflowVolume) == sizeof(*this));
```

<a id="sym-136281"></a>

## FDataflowBoolVolume::GetBoolVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolume.cpp, строка 18 · function

```
TSharedPtr<const UE::DataflowVolume::Private::FDataflowBoolVolumeImpl> FDataflowBoolVolume::GetBoolVolumeImpl() const
```

AST · строки 18–21

```
20 Возвращает StaticCastSharedPtr<const UE::DataflowVolume::Private::FDataflowBoolVolumeImpl>(Volume)
```

<a id="sym-136282"></a>

## FDataflowBoolVolume::GetBoolVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolume.cpp, строка 25 · function

```
TSharedPtr<UE::DataflowVolume::Private::FDataflowBoolVolumeImpl> FDataflowBoolVolume::GetBoolVolumeImpl()
```

AST · строки 25–28

```
27 Возвращает StaticCastSharedPtr<UE::DataflowVolume::Private::FDataflowBoolVolumeImpl>(Volume)
```

<a id="sym-136283"></a>

## FDataflowBoolVolume::GetVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolume.cpp, строка 32 · function

```
FVector FDataflowBoolVolume::GetVoxelSize() const
```

AST · строки 32–42

```
34 Объявляет — using namespace UE::DataflowVolume::Private;
36 Если (TSharedPtr<const FDataflowBoolVolumeImpl> BoolVolumeImpl = GetBoolVolumeImpl())
38   Возвращает BoolVolumeImpl->GetVoxelSize()
41 Возвращает {}
```

<a id="sym-136284"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::SetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.cpp, строка 13 · function

```
void UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::SetGrid(const openvdb::BoolGrid::Ptr & InBoolGrid,const FString & InGridName)
```

AST · строки 13–18

```
15 Вызывает FDataflowVolumeImpl::SetGrid(InBoolGrid, InGridName)
17 Записывает в BoolGrid значение InBoolGrid
```

<a id="sym-136285"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.cpp, строка 22 · function

```
openvdb::BoolGrid::Ptr UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetGrid() const
```

AST · строки 22–25

```
24 Возвращает BoolGrid
```

<a id="sym-136286"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetGridType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.cpp, строка 29 · function

```
FString UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetGridType() const
```

AST · строки 29–38

```
31 Если (BoolGrid)
33   Объявляет — std::string GridType = BoolGrid->gridType();
34   Возвращает FString(GridType.c_str())
37 Возвращает {}
```

<a id="sym-136287"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.cpp, строка 42 · function

```
FString UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::VolumeInfo() const
```

AST · строки 42–58

```
44 Объявляет — FString BaseString = FDataflowVolumeImpl::VolumeInfo();
46 Объявляет — FString OutputStr;
47 Вызывает OutputStr.Appendf(TEXT("\n----------------------------------------\n"))
48 Обновляет OutputStr операцией += с BaseString
50 Объявляет — FString GridType = this->GetGridType();
52 Вызывает OutputStr.Appendf(TEXT("Type: %s\n"), *GridType)
55 Вызывает OutputStr.Appendf(TEXT("----------------------------------------\n"))
57 Возвращает OutputStr
```

<a id="sym-136288"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.cpp, строка 62 · function

```
void UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly) const
```

AST · строки 62–68

```
64 Если (BoolGrid)
66   Вызывает UE::DataflowVolumeUtils::GetActiveVoxels<openvdb::BoolGrid>(BoolGrid, InIsovalue, OutActiveVoxels, bInteriorMaskOnly)
```

<a id="sym-136289"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.cpp, строка 72 · function

```
FBox UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetVolumeBoundingBox() const
```

Возвращает результат this->GetActiveVoxelBoundingBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает this->GetActiveVoxelBoundingBox()
```

<a id="sym-136290"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.cpp, строка 79 · function

```
bool UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

AST · строки 79–124

```
81 Если (InVolumeTexture == nullptr)
83   Возвращает false
86 Объявляет — const EPixelFormat PixelFormat = EPixelFormat::PF_R16F;
88 Если (BoolGrid && !BoolGrid->empty())
90   Объявляет — openvdb::Coord ActiveVoxelDim = BoolGrid->evalActiveVoxelDim();
91   Объявляет — openvdb::CoordBBox Bbox = BoolGrid->evalActiveVoxelBoundingBox();
92   Объявляет — const int32 XMin = Bbox.min().x();
93   Объявляет — const int32 YMin = Bbox.min().y();
94   Объявляет — const int32 ZMin = Bbox.min().z();
96   Объявляет — openvdb::BoolGrid::Accessor Accessor = BoolGrid->getAccessor();
98   Объявляет — auto QueryVoxel = [&Accessor, &XMin, &YMin, &ZMin](int32 PosX, int32 PosY, int32 PosZ, void* Value) { openvdb::Coord Coord(PosX + XMin, PosY + YMin, PosZ + ZMin); FFloat16* const Voxel = static_cast<FFloat16*>(Value); if (Accessor.isValueOn(Coord)) { Voxel[0].Set((float)Accessor.getValue(Coord)); } else { Voxel[0].Set(0.f); } };
113   Объявляет — const bool bSuccess = InVolumeTexture->UpdateSourceFromFunction(QueryVoxel, ActiveVoxelDim[0], ActiveVoxelDim[1], ActiveVoxelDim[2], TSF_R16F);
115   Если (!bSuccess)
117     Возвращает false
120   Возвращает true
123 Возвращает false
```

<a id="sym-136291"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::CreateVolumeTexture::__anon478333560102

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.cpp, строка 99 · function

```
UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::CreateVolumeTexture::__anon478333560102(int32 PosX, int32 PosY, int32 PosZ, void* Value)
```

Лямбда AST · строки 99–111

```
98 Захват лямбды — [&Accessor, &XMin, &YMin, &ZMin]
100 Объявляет — openvdb::Coord Coord(PosX + XMin, PosY + YMin, PosZ + ZMin);
101 Объявляет — FFloat16* const Voxel = static_cast<FFloat16*>(Value);
103 Если (Accessor.isValueOn(Coord))
105   Вызывает Voxel[0].Set((float)Accessor.getValue(Coord))
107 Иначе
109   Вызывает Voxel[0].Set(0.f)
```

<a id="sym-136292"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.h, строка 20 · prototype

```
void UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly=false) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136288)

Комментарий исходника

```
Virtual functions
```

<a id="sym-136293"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.h, строка 21 · prototype

```
FBox UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetVolumeBoundingBox() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136289)

<a id="sym-136294"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.h, строка 22 · prototype

```
bool UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136290)

<a id="sym-136295"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.h, строка 24 · prototype

```
openvdb::BoolGrid::Ptr UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetGrid() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136285)

<a id="sym-136296"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::SetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.h, строка 25 · prototype

```
void UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::SetGrid(const openvdb::BoolGrid::Ptr & InBoolGrid,const FString & InGridName="")
```

[Разбор связанной реализации](symbols-0137.md#sym-136284)

<a id="sym-136297"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetGridType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.h, строка 26 · prototype

```
FString UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::GetGridType() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136286)

<a id="sym-136298"></a>

## UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowBoolVolumeImpl.h, строка 27 · prototype

```
FString UE::DataflowVolume::Private::FDataflowBoolVolumeImpl::VolumeInfo() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136287)

<a id="sym-136299"></a>

## FDataflowFloatVectorVolume::FDataflowFloatVectorVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolume.cpp, строка 14 · function

```
FDataflowFloatVectorVolume::FDataflowFloatVectorVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl> InFloatVectorVolume)
```

AST · строки 14–18

```
15 Инициализирует — : FDataflowVolume(InFloatVectorVolume, FDataflowFloatVectorVolume::TypeName)
17 Операция — static_assert(sizeof(FDataflowVolume) == sizeof(*this));
```

<a id="sym-136300"></a>

## FDataflowFloatVectorVolume::GetFloatVectorVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolume.cpp, строка 22 · function

```
TSharedPtr<const UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl> FDataflowFloatVectorVolume::GetFloatVectorVolumeImpl() const
```

AST · строки 22–25

```
24 Возвращает StaticCastSharedPtr<const UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl>(Volume)
```

<a id="sym-136301"></a>

## FDataflowFloatVectorVolume::GetFloatVectorVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolume.cpp, строка 29 · function

```
TSharedPtr<UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl> FDataflowFloatVectorVolume::GetFloatVectorVolumeImpl()
```

AST · строки 29–32

```
31 Возвращает StaticCastSharedPtr<UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl>(Volume)
```

<a id="sym-136302"></a>

## FDataflowFloatVectorVolume::GetVectorType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolume.cpp, строка 36 · function

```
FString FDataflowFloatVectorVolume::GetVectorType() const
```

AST · строки 36–39

```
38 Возвращает GetFloatVectorVolumeImpl()->GetVectorType()
```

<a id="sym-136303"></a>

## FDataflowFloatVectorVolume::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolume.cpp, строка 43 · function

```
void FDataflowFloatVectorVolume::VolumeSample(const TArray<FVector> & InPoints,TArray<FVector> & OutValues) const
```

AST · строки 43–51

```
45 Объявляет — using namespace UE::DataflowVolume::Private;
47 Если (TSharedPtr<const FDataflowFloatVectorVolumeImpl> FloatVectorVolumeImpl = GetFloatVectorVolumeImpl())
49   Вызывает FloatVectorVolumeImpl->VolumeSample(InPoints, OutValues)
```

<a id="sym-136304"></a>

## FDataflowFloatVectorVolume::GetVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolume.cpp, строка 55 · function

```
FVector FDataflowFloatVectorVolume::GetVoxelSize() const
```

AST · строки 55–65

```
57 Объявляет — using namespace UE::DataflowVolume::Private;
59 Если (TSharedPtr<const FDataflowFloatVectorVolumeImpl> FloatVectorVolumeImpl = GetFloatVectorVolumeImpl())
61   Возвращает FloatVectorVolumeImpl->GetVoxelSize()
64 Возвращает {}
```

<a id="sym-136305"></a>

## FDataflowFloatVectorVolume::ComputeDivergence

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolume.cpp, строка 69 · function

```
FDataflowFloatVolume FDataflowFloatVectorVolume::ComputeDivergence(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume) const
```

AST · строки 69–84

```
71 Объявляет — using namespace UE::DataflowVolume::Private;
73 Если (TSharedPtr<const FDataflowFloatVectorVolumeImpl> FloatVectorVolumeImpl = GetFloatVectorVolumeImpl())
75   Если (TSharedPtr<const FDataflowBoolVolumeImpl> MaskVolumeImpl = MaskVolume ? MaskVolume->GetBoolVolumeImpl() : MakeShared<FDataflowBoolVolumeImpl>())
77     Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> DivergenceVolume = FloatVectorVolumeImpl->ComputeDivergence(OutputName, CustomName, MaskVolumeImpl);
79     Возвращает FDataflowFloatVolume(DivergenceVolume)
83 Возвращает FDataflowFloatVolume()
```

<a id="sym-136306"></a>

## FDataflowFloatVectorVolume::ComputeMagnitude

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolume.cpp, строка 88 · function

```
FDataflowFloatVolume FDataflowFloatVectorVolume::ComputeMagnitude(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume) const
```

AST · строки 88–102

```
90 Объявляет — using namespace UE::DataflowVolume::Private;
92 Если (TSharedPtr<const FDataflowFloatVectorVolumeImpl> FloatVectorVolumeImpl = GetFloatVectorVolumeImpl())
94   Если (TSharedPtr<const FDataflowBoolVolumeImpl> MaskVolumeImpl = MaskVolume ? MaskVolume->GetBoolVolumeImpl() : MakeShared<FDataflowBoolVolumeImpl>())
96     Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> LengthVolume = FloatVectorVolumeImpl->ComputeMagnitude(OutputName, CustomName, MaskVolumeImpl);
97     Возвращает FDataflowFloatVolume(LengthVolume)
101 Возвращает FDataflowFloatVolume()
```

<a id="sym-136307"></a>

## FDataflowFloatVectorVolume::ComputeCurl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolume.cpp, строка 106 · function

```
FDataflowFloatVectorVolume FDataflowFloatVectorVolume::ComputeCurl(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume) const
```

AST · строки 106–120

```
108 Объявляет — using namespace UE::DataflowVolume::Private;
110 Если (TSharedPtr<const FDataflowFloatVectorVolumeImpl> FloatVectorVolumeImpl = GetFloatVectorVolumeImpl())
112   Если (TSharedPtr<const FDataflowBoolVolumeImpl> MaskVolumeImpl = MaskVolume ? MaskVolume->GetBoolVolumeImpl() : MakeShared<FDataflowBoolVolumeImpl>())
114     Объявляет — TSharedPtr<FDataflowFloatVectorVolumeImpl> CurlVolume = FloatVectorVolumeImpl->ComputeCurl(OutputName, CustomName, MaskVolumeImpl);
115     Возвращает FDataflowFloatVectorVolume(CurlVolume)
119 Возвращает FDataflowFloatVectorVolume()
```

<a id="sym-136308"></a>

## FDataflowFloatVectorVolume::ComputeNormalize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolume.cpp, строка 124 · function

```
FDataflowFloatVectorVolume FDataflowFloatVectorVolume::ComputeNormalize(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume) const
```

AST · строки 124–138

```
126 Объявляет — using namespace UE::DataflowVolume::Private;
128 Если (TSharedPtr<const FDataflowFloatVectorVolumeImpl> FloatVectorVolumeImpl = GetFloatVectorVolumeImpl())
130   Если (TSharedPtr<const FDataflowBoolVolumeImpl> MaskVolumeImpl = MaskVolume ? MaskVolume->GetBoolVolumeImpl() : MakeShared<FDataflowBoolVolumeImpl>())
132     Объявляет — TSharedPtr<FDataflowFloatVectorVolumeImpl> NormalVolume = FloatVectorVolumeImpl->ComputeNormalize(OutputName, CustomName, MaskVolumeImpl);
133     Возвращает FDataflowFloatVectorVolume(NormalVolume)
137 Возвращает FDataflowFloatVectorVolume()
```

<a id="sym-136309"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::SetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 14 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::SetGrid(const openvdb::VectorGrid::Ptr & InFloatVectorGrid,const openvdb::VecType InVecType,const FString & InGridName)
```

AST · строки 14–20

```
16 Вызывает FDataflowVolumeImpl::SetGrid(InFloatVectorGrid, InGridName)
18 Записывает в FloatVectorGrid значение InFloatVectorGrid
19 Вызывает FloatVectorGrid->setVectorType(InVecType)
```

<a id="sym-136310"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 24 · function

```
openvdb::VectorGrid::Ptr UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetGrid() const
```

AST · строки 24–27

```
26 Возвращает FloatVectorGrid
```

<a id="sym-136311"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetGridType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 31 · function

```
FString UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetGridType() const
```

AST · строки 31–40

```
33 Если (FloatVectorGrid)
35   Объявляет — std::string GridType = FloatVectorGrid->gridType();
36   Возвращает FString(GridType.c_str())
39 Возвращает {}
```

<a id="sym-136312"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetVectorType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 64 · function

```
FString UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetVectorType() const
```

AST · строки 64–94

```
66 Если (FloatVectorGrid)
68   Объявляет — FString VectorType;
69   Выбор ветви — switch (FloatVectorGrid->getVectorType())
70     Ветка openvdb::VEC_INVARIANT
71       Записывает в VectorType значение TEXT("Invariant")
72       Выходит из ближайшего цикла или switch — break;
73     Ветка openvdb::VEC_COVARIANT
74       Записывает в VectorType значение TEXT("Covariant")
75       Выходит из ближайшего цикла или switch — break;
76     Ветка openvdb::VEC_COVARIANT_NORMALIZE
77       Записывает в VectorType значение TEXT("Covariant Normalize")
78       Выходит из ближайшего цикла или switch — break;
79     Ветка openvdb::VEC_CONTRAVARIANT_RELATIVE
80       Записывает в VectorType значение TEXT("Contravariant Relative")
81       Выходит из ближайшего цикла или switch — break;
82     Ветка openvdb::VEC_CONTRAVARIANT_ABSOLUTE
83       Записывает в VectorType значение TEXT("Contravariant Absolute")
84       Выходит из ближайшего цикла или switch — break;
86     Ветка default
87       Выходит из ближайшего цикла или switch — break;
90   Возвращает VectorType
93 Возвращает {}
```

<a id="sym-136313"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 98 · function

```
FString UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::VolumeInfo() const
```

AST · строки 98–116

```
100 Объявляет — FString BaseString = FDataflowVolumeImpl::VolumeInfo();
102 Объявляет — FString OutputStr;
103 Вызывает OutputStr.Appendf(TEXT("\n----------------------------------------\n"))
104 Обновляет OutputStr операцией += с BaseString
106 Объявляет — FString GridType = this->GetGridType();
107 Объявляет — FString VectorType = this->GetVectorType();
109 Вызывает OutputStr.Appendf(TEXT("Type: %s\nVector Type: %s\n"), *GridType, *VectorType)
113 Вызывает OutputStr.Appendf(TEXT("----------------------------------------\n"))
115 Возвращает OutputStr
```

<a id="sym-136314"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 120 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::VolumeSample(const TArray<FVector> & InPoints,TArray<FVector> & OutValues) const
```

AST · строки 120–144

```
124 Объявляет — using namespace openvdb;
126 Если (this->FloatVectorGrid->empty())
128   Завершает вызов без значения
131 Объявляет — openvdb::VectorGrid::ConstAccessor Accessor = this->FloatVectorGrid->getConstAccessor();
133 Объявляет — openvdb::tools::GridSampler<openvdb::VectorGrid::ConstAccessor, openvdb::tools::BoxSampler> fastSampler(Accessor, this->FloatVectorGrid->transform());
136 Объявляет — int32 Idx = 0;
137 Перебор — for (const FVector& Point : InPoints)
139   Объявляет — openvdb::Vec3f SampledValue = fastSampler.wsSample(openvdb::Vec3R(Point.X, Point.Y, Point.Z));
140   Записывает в OutValues[Idx++] значение FVector(SampledValue.x(), SampledValue.y(), SampledValue.z())
143 Завершает вызов без значения
```

<a id="sym-136315"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 148 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly) const
```

AST · строки 148–154

```
150 Если (FloatVectorGrid)
152   Вызывает UE::DataflowVolumeUtils::GetActiveVoxels<openvdb::VectorGrid>(FloatVectorGrid, InIsovalue, OutActiveVoxels, bInteriorMaskOnly)
```

<a id="sym-136316"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 158 · function

```
FBox UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetVolumeBoundingBox() const
```

Возвращает результат this->GetActiveVoxelBoundingBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает this->GetActiveVoxelBoundingBox()
```

<a id="sym-136317"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeDivergence

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 165 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeDivergence(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

AST · строки 165–216

```
167 Объявляет — using namespace openvdb;
169 Объявляет — constexpr openvdb::GridClass GridClass = openvdb::GRID_UNKNOWN;
170 Объявляет — const FString GridName = "Divergence";
172 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> FloatVolumeImpl = MakeShared<FDataflowFloatVolumeImpl>();
174 Если (this->FloatVectorGrid->empty())
176   Вызывает FloatVolumeImpl->SetGrid(openvdb::FloatGrid::Ptr(), GridClass, GridName)
177   Возвращает FloatVolumeImpl
180 Объявляет — FString NewGridName;
181 Если (OutputName == EDataflowVolumeAnalysisOutputName::AppendOperationName)
183   Объявляет — const FString CurrentGridName(this->FloatVectorGrid->getName().c_str());
184   Записывает в NewGridName значение CurrentGridName + "_" + GridName
186 Иначе
186   Если (OutputName == EDataflowVolumeAnalysisOutputName::CustomName)
188     Записывает в NewGridName значение CustomName
194 Объявляет — openvdb::FloatGrid::Ptr DivergenceGrid;
196 Если (InMaskVolumeImpl->GetGrid())
198   Объявляет — openvdb::BoolGrid RegionMask;
200   Вызывает RegionMask.setTransform(this->FloatVectorGrid->transform().copy())
202   Вызывает openvdb::tools::resampleToMatch<openvdb::tools::PointSampler>(*InMaskVolumeImpl->GetGrid().get(), RegionMask)
204   Объявляет — openvdb::tools::Divergence<openvdb::VectorGrid, openvdb::BoolGrid> DivergenceTool(*this->FloatVectorGrid.get(), RegionMask);
205   Записывает в DivergenceGrid значение DivergenceTool.process(/*threaded*/true)
207 Иначе
209   Объявляет — openvdb::tools::Divergence<openvdb::VectorGrid> DivergenceTool(*this->FloatVectorGrid.get());
210   Записывает в DivergenceGrid значение DivergenceTool.process(/*threaded*/true)
213 Вызывает FloatVolumeImpl->SetGrid(DivergenceGrid, GridClass, NewGridName)
215 Возвращает FloatVolumeImpl
```

<a id="sym-136318"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeMagnitude

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 220 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeMagnitude(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

AST · строки 220–270

```
222 Объявляет — using namespace openvdb;
224 Объявляет — constexpr openvdb::GridClass GridClass = openvdb::GRID_UNKNOWN;
225 Объявляет — const FString GridName = "Magnitude";
227 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> FloatVolumeImpl = MakeShared<FDataflowFloatVolumeImpl>();
229 Если (this->FloatVectorGrid->empty())
231   Вызывает FloatVolumeImpl->SetGrid(openvdb::FloatGrid::Ptr(), GridClass, GridName)
232   Возвращает FloatVolumeImpl
235 Объявляет — FString NewGridName;
236 Если (OutputName == EDataflowVolumeAnalysisOutputName::AppendOperationName)
238   Объявляет — const FString CurrentGridName(this->FloatVectorGrid->getName().c_str());
239   Записывает в NewGridName значение CurrentGridName + "_" + GridName
241 Иначе
241   Если (OutputName == EDataflowVolumeAnalysisOutputName::CustomName)
243     Записывает в NewGridName значение CustomName
249 Объявляет — openvdb::FloatGrid::Ptr MagnitudeGrid;
250 Если (InMaskVolumeImpl->GetGrid())
252   Объявляет — openvdb::BoolGrid RegionMask;
254   Вызывает RegionMask.setTransform(this->FloatVectorGrid->transform().copy())
256   Вызывает openvdb::tools::resampleToMatch<openvdb::tools::PointSampler>(*InMaskVolumeImpl->GetGrid().get(), RegionMask)
258   Объявляет — openvdb::tools::Magnitude <openvdb::VectorGrid, openvdb::BoolGrid> MagnitudeTool(*this->FloatVectorGrid.get(), RegionMask);
259   Записывает в MagnitudeGrid значение MagnitudeTool.process(/*threaded*/true)
261 Иначе
263   Объявляет — openvdb::tools::Magnitude <openvdb::VectorGrid> MagnitudeTool(*this->FloatVectorGrid.get());
264   Записывает в MagnitudeGrid значение MagnitudeTool.process(/*threaded*/true)
267 Вызывает FloatVolumeImpl->SetGrid(MagnitudeGrid, GridClass, NewGridName)
269 Возвращает FloatVolumeImpl
```

<a id="sym-136319"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeCurl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 274 · function

```
TSharedPtr<FDataflowFloatVectorVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeCurl(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

AST · строки 274–325

```
276 Объявляет — using namespace openvdb;
278 Объявляет — constexpr openvdb::VecType VectorGridType = openvdb::VEC_COVARIANT;
279 Объявляет — const FString GridName = "Curl";
281 Объявляет — TSharedPtr<FDataflowFloatVectorVolumeImpl> FloatVectorVolumeImpl = MakeShared<FDataflowFloatVectorVolumeImpl>();
283 Если (this->FloatVectorGrid->empty())
285   Вызывает FloatVectorVolumeImpl->SetGrid(openvdb::VectorGrid::Ptr(), VectorGridType, GridName)
286   Возвращает FloatVectorVolumeImpl
289 Объявляет — FString NewGridName;
290 Если (OutputName == EDataflowVolumeAnalysisOutputName::AppendOperationName)
292   Объявляет — const FString CurrentGridName(this->FloatVectorGrid->getName().c_str());
293   Записывает в NewGridName значение CurrentGridName + "_" + GridName
295 Иначе
295   Если (OutputName == EDataflowVolumeAnalysisOutputName::CustomName)
297     Записывает в NewGridName значение CustomName
303 Объявляет — openvdb::VectorGrid::Ptr CurlVectorGrid;
305 Если (InMaskVolumeImpl->GetGrid())
307   Объявляет — openvdb::BoolGrid RegionMask;
309   Вызывает RegionMask.setTransform(this->FloatVectorGrid->transform().copy())
311   Вызывает openvdb::tools::resampleToMatch<openvdb::tools::PointSampler>(*InMaskVolumeImpl->GetGrid().get(), RegionMask)
313   Объявляет — openvdb::tools::Curl<openvdb::VectorGrid, openvdb::BoolGrid> CurlTool(*this->FloatVectorGrid.get(), RegionMask);
314   Записывает в CurlVectorGrid значение CurlTool.process(/*threaded*/true)
316 Иначе
318   Объявляет — openvdb::tools::Curl<openvdb::VectorGrid> CurlTool(*this->FloatVectorGrid.get());
319   Записывает в CurlVectorGrid значение CurlTool.process(/*threaded*/true)
322 Вызывает FloatVectorVolumeImpl->SetGrid(CurlVectorGrid, VectorGridType, NewGridName)
324 Возвращает FloatVectorVolumeImpl
```

<a id="sym-136320"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeNormalize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 329 · function

```
TSharedPtr<FDataflowFloatVectorVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeNormalize(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

AST · строки 329–379

```
331 Объявляет — using namespace openvdb;
333 Объявляет — constexpr openvdb::VecType VectorGridType = openvdb::VEC_COVARIANT;
334 Объявляет — const FString GridName = "Normalize";
336 Объявляет — TSharedPtr<FDataflowFloatVectorVolumeImpl> FloatVectorVolumeImpl = MakeShared<FDataflowFloatVectorVolumeImpl>();
338 Если (FloatVectorGrid->empty())
340   Вызывает FloatVectorVolumeImpl->SetGrid(openvdb::VectorGrid::Ptr(), VectorGridType, GridName)
341   Возвращает FloatVectorVolumeImpl
344 Объявляет — FString NewGridName;
345 Если (OutputName == EDataflowVolumeAnalysisOutputName::AppendOperationName)
347   Объявляет — const FString CurrentGridName(this->FloatVectorGrid->getName().c_str());
348   Записывает в NewGridName значение CurrentGridName + "_" + "GridName"
350 Иначе
350   Если (OutputName == EDataflowVolumeAnalysisOutputName::CustomName)
352     Записывает в NewGridName значение CustomName
358 Объявляет — openvdb::VectorGrid::Ptr NormalVectorGrid;
359 Если (InMaskVolumeImpl->GetGrid())
361   Объявляет — openvdb::BoolGrid RegionMask;
363   Вызывает RegionMask.setTransform(this->FloatVectorGrid->transform().copy())
365   Вызывает openvdb::tools::resampleToMatch<openvdb::tools::PointSampler>(*InMaskVolumeImpl->GetGrid().get(), RegionMask)
367   Объявляет — openvdb::tools::Normalize<openvdb::VectorGrid, openvdb::BoolGrid> NormalizeTool(*this->FloatVectorGrid.get(), RegionMask);
368   Записывает в NormalVectorGrid значение NormalizeTool.process(/*threaded*/true)
370 Иначе
372   Объявляет — openvdb::tools::Normalize<openvdb::VectorGrid> NormalizeTool(*this->FloatVectorGrid.get());
373   Записывает в NormalVectorGrid значение NormalizeTool.process(/*threaded*/true)
376 Вызывает FloatVectorVolumeImpl->SetGrid(NormalVectorGrid, VectorGridType, NewGridName)
378 Возвращает FloatVectorVolumeImpl
```

<a id="sym-136321"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 383 · function

```
bool UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

AST · строки 383–434

```
385 Если (InVolumeTexture == nullptr)
387   Возвращает false
390 Объявляет — const EPixelFormat PixelFormat = EPixelFormat::PF_FloatRGB;
392 Если (!FloatVectorGrid->empty())
394   Объявляет — openvdb::Coord ActiveVoxelDim = FloatVectorGrid->evalActiveVoxelDim();
395   Объявляет — openvdb::CoordBBox Bbox = FloatVectorGrid->evalActiveVoxelBoundingBox();
396   Объявляет — const int32 XMin = Bbox.min().x();
397   Объявляет — const int32 YMin = Bbox.min().y();
398   Объявляет — const int32 ZMin = Bbox.min().z();
400   Объявляет — openvdb::VectorGrid::Accessor Accessor = FloatVectorGrid->getAccessor();
402   Объявляет — auto QueryVoxel = [&Accessor, &XMin, &YMin, &ZMin](int32 PosX, int32 PosY, int32 PosZ, void* Value) { openvdb::Coord Coord(PosX + XMin, PosY + YMin, PosZ + ZMin); FFloat16* const Voxel = static_cast<FFloat16*>(Value); if (Accessor.isValueOn(Coord)) { Voxel[0].Set(Accessor.getValue(Coord).x()); Voxel[1].Set(Accessor.getValue(Coord).y()); Voxel[2].Set(Accessor.getValue(Coord).z()); Voxel[3].Set(1.f); } else { Voxel[0].Set(0.f); Voxel[1].Set(0.f); Voxel[2].Set(0.f); Voxel[3].Set(0.f); } };
423   Объявляет — const bool bSuccess = InVolumeTexture->UpdateSourceFromFunction(QueryVoxel, ActiveVoxelDim[0], ActiveVoxelDim[1], ActiveVoxelDim[2], TSF_RGBA16F);
425   Если (!bSuccess)
427     Возвращает false
430   Возвращает true
433 Возвращает false
```

<a id="sym-136322"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::CreateVolumeTexture::__anon1fb13fd30102

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.cpp, строка 403 · function

```
UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::CreateVolumeTexture::__anon1fb13fd30102(int32 PosX, int32 PosY, int32 PosZ, void* Value)
```

Лямбда AST · строки 403–421

```
402 Захват лямбды — [&Accessor, &XMin, &YMin, &ZMin]
404 Объявляет — openvdb::Coord Coord(PosX + XMin, PosY + YMin, PosZ + ZMin);
405 Объявляет — FFloat16* const Voxel = static_cast<FFloat16*>(Value);
407 Если (Accessor.isValueOn(Coord))
409   Вызывает Voxel[0].Set(Accessor.getValue(Coord).x())
410   Вызывает Voxel[1].Set(Accessor.getValue(Coord).y())
411   Вызывает Voxel[2].Set(Accessor.getValue(Coord).z())
412   Вызывает Voxel[3].Set(1.f)
414 Иначе
416   Вызывает Voxel[0].Set(0.f)
417   Вызывает Voxel[1].Set(0.f)
418   Вызывает Voxel[2].Set(0.f)
419   Вызывает Voxel[3].Set(0.f)
```

<a id="sym-136323"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 26 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly=false) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136315)

Комментарий исходника

```
Virtual functions
```

<a id="sym-136324"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 27 · prototype

```
FBox UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetVolumeBoundingBox() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136316)

<a id="sym-136325"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 28 · prototype

```
bool UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136321)

<a id="sym-136326"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::SetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 30 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::SetGrid(const openvdb::VectorGrid::Ptr & InFloatVectorGrid,const openvdb::VecType InVecType,const FString & InGridName="Gradient")
```

[Разбор связанной реализации](symbols-0137.md#sym-136309)

<a id="sym-136327"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 32 · prototype

```
openvdb::VectorGrid::Ptr UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetGrid() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136310)

<a id="sym-136328"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetGridType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 34 · prototype

```
FString UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetGridType() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136311)

<a id="sym-136329"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetVectorType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 36 · prototype

```
FString UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::GetVectorType() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136312)

<a id="sym-136330"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 38 · prototype

```
FString UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::VolumeInfo() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136313)

<a id="sym-136331"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 40 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::VolumeSample(const TArray<FVector> & InPoints,TArray<FVector> & OutValues) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136314)

<a id="sym-136332"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeDivergence

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 42 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeDivergence(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136317)

<a id="sym-136333"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeMagnitude

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 43 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeMagnitude(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136318)

<a id="sym-136334"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeCurl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 44 · prototype

```
TSharedPtr<FDataflowFloatVectorVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeCurl(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136319)

<a id="sym-136335"></a>

## UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeNormalize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVectorVolumeImpl.h, строка 45 · prototype

```
TSharedPtr<FDataflowFloatVectorVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVectorVolumeImpl::ComputeNormalize(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136320)

<a id="sym-136336"></a>

## FDataflowFloatVolume::FDataflowFloatVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 18 · function

```
FDataflowFloatVolume::FDataflowFloatVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowFloatVolumeImpl> InFloatVolume)
```

AST · строки 18–22

```
19 Инициализирует — : FDataflowVolume(InFloatVolume, FDataflowFloatVolume::TypeName)
21 Операция — static_assert(sizeof(FDataflowVolume) == sizeof(*this));
```

<a id="sym-136337"></a>

## FDataflowFloatVolume::GetFloatVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 26 · function

```
TSharedPtr<const UE::DataflowVolume::Private::FDataflowFloatVolumeImpl> FDataflowFloatVolume::GetFloatVolumeImpl() const
```

AST · строки 26–29

```
28 Возвращает StaticCastSharedPtr<const UE::DataflowVolume::Private::FDataflowFloatVolumeImpl>(Volume)
```

<a id="sym-136338"></a>

## FDataflowFloatVolume::GetFloatVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 33 · function

```
TSharedPtr<UE::DataflowVolume::Private::FDataflowFloatVolumeImpl> FDataflowFloatVolume::GetFloatVolumeImpl()
```

AST · строки 33–36

```
35 Возвращает StaticCastSharedPtr<UE::DataflowVolume::Private::FDataflowFloatVolumeImpl>(Volume)
```

<a id="sym-136339"></a>

## FDataflowFloatVolume::GetVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 40 · function

```
FVector FDataflowFloatVolume::GetVoxelSize() const
```

AST · строки 40–50

```
42 Объявляет — using namespace UE::DataflowVolume::Private;
44 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
46   Возвращает FloatVolumeImpl->GetVoxelSize()
49 Возвращает {}
```

<a id="sym-136340"></a>

## FDataflowFloatVolume::CreateSphereSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 54 · function

```
FDataflowFloatVolume FDataflowFloatVolume::CreateSphereSDF(const float InVoxelSize,const float InRadius,const FVector & InCenter)
```

AST · строки 54–63

```
59 Объявляет — using namespace UE::DataflowVolume::Private;
61 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> VolumeImpl = FDataflowFloatVolumeImpl::CreateSphereSDF(InVoxelSize, InRadius, InCenter);
62 Возвращает FDataflowFloatVolume(VolumeImpl)
```

<a id="sym-136341"></a>

## FDataflowFloatVolume::CreateCubeSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 67 · function

```
FDataflowFloatVolume FDataflowFloatVolume::CreateCubeSDF(const float InScale,const FVector & InCenter,const float InVoxelSize)
```

AST · строки 67–76

```
72 Объявляет — using namespace UE::DataflowVolume::Private;
74 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> VolumeImpl = FDataflowFloatVolumeImpl::CreateCubeSDF(InScale, InCenter, InVoxelSize);
75 Возвращает FDataflowFloatVolume(VolumeImpl)
```

<a id="sym-136342"></a>

## FDataflowFloatVolume::CreatePlatonicSolidSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 80 · function

```
FDataflowFloatVolume FDataflowFloatVolume::CreatePlatonicSolidSDF(const int32 InFaceCount,const float InScale,const FVector & InCenter,const float InVoxelSize)
```

AST · строки 80–89

```
85 Объявляет — using namespace UE::DataflowVolume::Private;
87 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> VolumeImpl = FDataflowFloatVolumeImpl::CreatePlatonicSolidSDF(InFaceCount, InScale, InCenter, InVoxelSize);
88 Возвращает FDataflowFloatVolume(VolumeImpl)
```

<a id="sym-136343"></a>

## FDataflowFloatVolume::CreateVolumeFromMeshDescription

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 93 · function

```
FDataflowFloatVolume FDataflowFloatVolume::CreateVolumeFromMeshDescription(const FMeshDescription & InMeshDescription,const FTransform & InTransform,const float InVoxelSize,const FDataflowVolume & InReferenceVolume,const EDataflowVolumeOutputType InOutputType,const FString & InGridName,const bool InUseWorldSpaceUnits,const float InExteriorBand,const float InInteriorBand,const int32 InExteriorBandVoxels,const int32 InInteriorBandVoxels,const bool bFillInterior,const bool bPreserveHoles,const float InIsoValue,FDataflowIntVolume & OutFaceIndexVolume)
```

AST · строки 93–134

```
110 Объявляет — using namespace UE::DataflowVolume::Private;
112 Объявляет — TSharedPtr<FDataflowIntVolumeImpl> FaceIndexVolumeImpl;
114 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> VolumeImpl = FDataflowFloatVolumeImpl::CreateVolumeFromMeshDescription( InMeshDescription, InTransform, InVoxelSize, InReferenceVolume.GetVolume(), InOutputType, InGridName, InUseWorldSpaceUnits, InExteriorBand, InInteriorBand, InExteriorBandVoxels, InInteriorBandVoxels, bFillInterior, bPreserveHoles, InIsoValue, FaceIndexVolumeImpl);
131 Вызывает OutFaceIndexVolume.SetIntVolume(FaceIndexVolumeImpl)
133 Возвращает FDataflowFloatVolume(VolumeImpl)
```

<a id="sym-136344"></a>

## FDataflowFloatVolume::VolumeToSpheres

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 138 · function

```
void FDataflowFloatVolume::VolumeToSpheres(const int32 InMinSphereCount,const int32 InMaxSphereCount,const bool InOverlapping,const float InMinRadius,const float InMaxRadius,const float InIsoValue,const int32 InInstanceCount,TArray<FVector> & OutSphereCenters,TArray<float> & OutSphereRadii) const
```

AST · строки 138–164

```
149 Объявляет — using namespace UE::DataflowVolume::Private;
151 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
153   Вызывает FloatVolumeImpl->VolumeToSpheres( InMinSphereCount, InMaxSphereCount, InOverlapping, InMinRadius, InMaxRadius, InIsoValue, InInstanceCount, OutSphereCenters, OutSphereRadii)
```

<a id="sym-136345"></a>

## FDataflowFloatVolume::VolumeToSpheresImproved

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 168 · function

```
void FDataflowFloatVolume::VolumeToSpheresImproved(const int32 InMinSphereCount,const int32 InMaxSphereCount,const bool InOverlapping,const float InMinRadius,const float InMaxRadius,const float InIsoValue,const int32 InInstanceCount,const int32 InRandomSeed,const EDataflowVolumeScatterType InScatterType,const float InSpread,const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,TArray<FVector> & OutSphereCenters,TArray<float> & OutSphereRadii) const
```

AST · строки 168–204

```
184 Объявляет — using namespace UE::DataflowVolume::Private;
186 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
188   Вызывает FloatVolumeImpl->VolumeToSpheresImproved( InMinSphereCount, InMaxSphereCount, InOverlapping, InMinRadius, InMaxRadius, InIsoValue, InInstanceCount, InRandomSeed, InScatterType, InSpread, InMinNumberOfPointsPerVoxel, InMaxNumberOfPointsPerVoxel, OutSphereCenters, OutSphereRadii)
```

<a id="sym-136346"></a>

## FDataflowFloatVolume::CovertSDFToFogVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 208 · function

```
FDataflowFloatVolume FDataflowFloatVolume::CovertSDFToFogVolume(const bool InPruneTolerance,const float InTolerance,const bool InFloodFillOutput,const bool InActivateInterior) const
```

AST · строки 208–227

```
214 Объявляет — using namespace UE::DataflowVolume::Private;
215 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> ResultSDF;
217 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
219   Записывает в ResultSDF значение FloatVolumeImpl->CovertSDFToFogVolume( InPruneTolerance, InTolerance, InFloodFillOutput, InActivateInterior)
226 Возвращает FDataflowFloatVolume(ResultSDF)
```

<a id="sym-136347"></a>

## FDataflowFloatVolume::CovertFogVolumeToSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 231 · function

```
FDataflowFloatVolume FDataflowFloatVolume::CovertFogVolumeToSDF(const float InFogIsoValue,const bool InPruneTolerance,const float InTolerance,const bool InFloodFillOutput,const bool InActivateInterior) const
```

AST · строки 231–252

```
238 Объявляет — using namespace UE::DataflowVolume::Private;
239 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> ResultSDF;
241 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
243   Записывает в ResultSDF значение FloatVolumeImpl->CovertFogVolumeToSDF( InFogIsoValue, InPruneTolerance, InTolerance, InFloodFillOutput, InActivateInterior)
251 Возвращает FDataflowFloatVolume(ResultSDF)
```

<a id="sym-136348"></a>

## FDataflowFloatVolume::ConvertVolumeToMeshDescription

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 256 · function

```
void FDataflowFloatVolume::ConvertVolumeToMeshDescription(const float InIsoValue,const float InAdaptivity,FMeshDescription & OutMeshDescription) const
```

AST · строки 256–268

```
261 Объявляет — using namespace UE::DataflowVolume::Private;
262 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> ResultSDF;
264 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
266   Вызывает FloatVolumeImpl->ConvertVolumeToMeshDescription(InIsoValue, InAdaptivity, OutMeshDescription)
```

<a id="sym-136349"></a>

## FDataflowFloatVolume::UniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 272 · function

```
void FDataflowFloatVolume::UniformVolumeScatter(const int32 InMinNumberOfPoints,const int32 InMaxNumberOfPoints,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

AST · строки 272–292

```
280 Объявляет — using namespace UE::DataflowVolume::Private;
282 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
284   Вызывает FloatVolumeImpl->UniformVolumeScatter( InMinNumberOfPoints, InMaxNumberOfPoints, InRandomSeed, InIsoValue, InSpread, OutPoints)
```

<a id="sym-136350"></a>

## FDataflowFloatVolume::DenseUniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 296 · function

```
void FDataflowFloatVolume::DenseUniformVolumeScatter(const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

AST · строки 296–316

```
304 Объявляет — using namespace UE::DataflowVolume::Private;
306 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
308   Вызывает FloatVolumeImpl->DenseUniformVolumeScatter( InMinNumberOfPointsPerVoxel, InMaxNumberOfPointsPerVoxel, InRandomSeed, InIsoValue, InSpread, OutPoints)
```

<a id="sym-136351"></a>

## FDataflowFloatVolume::NonUniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 320 · function

```
void FDataflowFloatVolume::NonUniformVolumeScatter(const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

AST · строки 320–340

```
328 Объявляет — using namespace UE::DataflowVolume::Private;
330 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
332   Вызывает FloatVolumeImpl->NonUniformVolumeScatter( InMinNumberOfPointsPerVoxel, InMaxNumberOfPointsPerVoxel, InRandomSeed, InIsoValue, InSpread, OutPoints)
```

<a id="sym-136352"></a>

## FDataflowFloatVolume::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 344 · function

```
void FDataflowFloatVolume::VolumeSample(const TArray<FVector> & InPoints,TArray<float> & OutValues) const
```

AST · строки 344–354

```
348 Объявляет — using namespace UE::DataflowVolume::Private;
350 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
352   Вызывает FloatVolumeImpl->VolumeSample(InPoints, OutValues)
```

<a id="sym-136353"></a>

## FDataflowFloatVolume::ComputeGradient

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 358 · function

```
FDataflowFloatVectorVolume FDataflowFloatVolume::ComputeGradient(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume) const
```

AST · строки 358–372

```
360 Объявляет — using namespace UE::DataflowVolume::Private;
362 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
364   Если (TSharedPtr<const FDataflowBoolVolumeImpl> MaskVolumeImpl = MaskVolume ? MaskVolume->GetBoolVolumeImpl() : MakeShared<FDataflowBoolVolumeImpl>())
366     Объявляет — TSharedPtr<FDataflowFloatVectorVolumeImpl> GradientVolume = FloatVolumeImpl->ComputeGradient(OutputName, CustomName, MaskVolumeImpl);
367     Возвращает FDataflowFloatVectorVolume(GradientVolume)
371 Возвращает FDataflowFloatVectorVolume()
```

<a id="sym-136354"></a>

## FDataflowFloatVolume::ComputeCurvature

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 376 · function

```
FDataflowFloatVolume FDataflowFloatVolume::ComputeCurvature(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume) const
```

AST · строки 376–390

```
378 Объявляет — using namespace UE::DataflowVolume::Private;
380 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
382   Если (TSharedPtr<const FDataflowBoolVolumeImpl> MaskVolumeImpl = MaskVolume ? MaskVolume->GetBoolVolumeImpl() : MakeShared<FDataflowBoolVolumeImpl>())
384     Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> CurvatureVolume = FloatVolumeImpl->ComputeCurvature(OutputName, CustomName, MaskVolumeImpl);
385     Возвращает FDataflowFloatVolume(CurvatureVolume)
389 Возвращает FDataflowFloatVolume()
```

<a id="sym-136355"></a>

## FDataflowFloatVolume::ComputeLaplacian

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 394 · function

```
FDataflowFloatVolume FDataflowFloatVolume::ComputeLaplacian(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume) const
```

AST · строки 394–408

```
396 Объявляет — using namespace UE::DataflowVolume::Private;
398 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
400   Если (TSharedPtr<const FDataflowBoolVolumeImpl> MaskVolumeImpl = MaskVolume ? MaskVolume->GetBoolVolumeImpl() : MakeShared<FDataflowBoolVolumeImpl>())
402     Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> LaplacianVolume = FloatVolumeImpl->ComputeLaplacian(OutputName, CustomName, MaskVolumeImpl);
403     Возвращает FDataflowFloatVolume(LaplacianVolume)
407 Возвращает FDataflowFloatVolume()
```

<a id="sym-136356"></a>

## FDataflowFloatVolume::ComputeClosestPoint

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 412 · function

```
FDataflowFloatVectorVolume FDataflowFloatVolume::ComputeClosestPoint(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,const FDataflowBoolVolume * MaskVolume) const
```

AST · строки 412–426

```
414 Объявляет — using namespace UE::DataflowVolume::Private;
416 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
418   Если (TSharedPtr<const FDataflowBoolVolumeImpl> MaskVolumeImpl = MaskVolume ? MaskVolume->GetBoolVolumeImpl() : MakeShared<FDataflowBoolVolumeImpl>())
420     Объявляет — TSharedPtr<FDataflowFloatVectorVolumeImpl> ClosestPointVolume = FloatVolumeImpl->ComputeClosestPoint(OutputName, CustomName, MaskVolumeImpl);
421     Возвращает FDataflowFloatVectorVolume(ClosestPointVolume)
425 Возвращает FDataflowFloatVectorVolume()
```

<a id="sym-136357"></a>

## FDataflowFloatVolume::VolumeCombine

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 430 · function

```
FDataflowFloatVolume FDataflowFloatVolume::VolumeCombine(const FDataflowFloatVolume & InVolumeB,const EDataflowVolumeSDFCombineOperation InOperation,const float InMultiplierA,const float InMultiplierB,const EDataflowVolumeSDFCombineResample InResample,const EDataflowVolumeSDFCombineInterpolation InInterpolation,const bool InPruneDegenerateTiles,const float InPruneTol) const
```

AST · строки 430–461

```
440 Объявляет — using namespace UE::DataflowVolume::Private;
442 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeAImpl = GetFloatVolumeImpl())
444   Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeBImpl = InVolumeB.GetFloatVolumeImpl())
446     Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> ResultVolumeImpl = FloatVolumeAImpl->VolumeCombine( FloatVolumeBImpl, InOperation, InMultiplierA, InMultiplierB, InResample, InInterpolation, InPruneDegenerateTiles, InPruneTol);
456     Возвращает FDataflowFloatVolume(ResultVolumeImpl)
460 Возвращает FDataflowFloatVolume()
```

<a id="sym-136358"></a>

## FDataflowFloatVolume::VolumeToSpheresWithRelaxation

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolume.cpp, строка 465 · function

```
void FDataflowFloatVolume::VolumeToSpheresWithRelaxation(const int32 InPointCount,const int32 InScatterRandomSeed,const float InMinRadius,const float InMaxRadius,const int32 InRandomSeed,const float InIsoValue,const float InSpread,const bool InRemoveSpheres,const bool InApplyRelaxation,const int32 InSteps,const float InStepScalar,const bool InCorrectAgainstSurface,const float InDistanceThreshold,TArray<FSphere> & OutSpheres) const
```

AST · строки 465–501

```
481 Объявляет — using namespace UE::DataflowVolume::Private;
483 Если (TSharedPtr<const FDataflowFloatVolumeImpl> FloatVolumeImpl = GetFloatVolumeImpl())
485   Вызывает FloatVolumeImpl->VolumeToSpheresWithRelaxation( InPointCount, InScatterRandomSeed, InMinRadius, InMaxRadius, InRandomSeed, InIsoValue, InSpread, InRemoveSpheres, InApplyRelaxation, InSteps, InStepScalar, InCorrectAgainstSurface, InDistanceThreshold, OutSpheres)
```

<a id="sym-136359"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 19 · function

```
openvdb::FloatGrid::Ptr UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGrid() const
```

AST · строки 19–22

```
21 Возвращает FloatGrid
```

<a id="sym-136360"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::SetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 26 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::SetGrid(const openvdb::FloatGrid::Ptr & InFloatGrid,const openvdb::GridClass InGridClass,const FString & InGridName)
```

AST · строки 26–32

```
28 Вызывает FDataflowVolumeImpl::SetGrid(InFloatGrid, InGridName)
30 Записывает в FloatGrid значение InFloatGrid
31 Вызывает FloatGrid->setGridClass(InGridClass)
```

<a id="sym-136361"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGridType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 36 · function

```
FString UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGridType() const
```

AST · строки 36–45

```
38 Если (FloatGrid)
40   Объявляет — std::string GridType = FloatGrid->gridType();
41   Возвращает FString(GridType.c_str())
44 Возвращает {}
```

<a id="sym-136362"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGridClass

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 49 · function

```
FString UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGridClass() const
```

AST · строки 49–76

```
51 Если (FloatGrid)
53   Объявляет — FString GridClass;
54   Выбор ветви — switch (FloatGrid->getGridClass())
55     Ветка openvdb::GRID_UNKNOWN
56       Записывает в GridClass значение TEXT("Unknown Grid Class")
57       Выходит из ближайшего цикла или switch — break;
58     Ветка openvdb::GRID_LEVEL_SET
59       Записывает в GridClass значение TEXT("Level Set")
60       Выходит из ближайшего цикла или switch — break;
61     Ветка openvdb::GRID_FOG_VOLUME
62       Записывает в GridClass значение TEXT("Fog Volume")
63       Выходит из ближайшего цикла или switch — break;
64     Ветка openvdb::GRID_STAGGERED
65       Записывает в GridClass значение TEXT("Staggered Vector Field")
66       Выходит из ближайшего цикла или switch — break;
68     Ветка default
69       Выходит из ближайшего цикла или switch — break;
72   Возвращает GridClass
75 Возвращает {}
```

<a id="sym-136363"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 80 · function

```
FString UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeInfo() const
```

AST · строки 80–95

```
82 Объявляет — FString BaseString = FDataflowVolumeImpl::VolumeInfo();
84 Объявляет — FString OutputStr;
85 Обновляет OutputStr операцией += с BaseString
87 Объявляет — FString GridClass = this->GetGridClass();
88 Объявляет — FString GridType = this->GetGridType();
90 Вызывает OutputStr.Appendf(TEXT("Class: %s\nType: %s\n"), *GridClass, *GridType)
94 Возвращает OutputStr
```

<a id="sym-136364"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateSphereSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 99 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateSphereSDF(const float InVoxelSize,const float InRadius,const FVector & InCenter)
```

AST · строки 99–118

```
104 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> SDFImpl = MakeShared<FDataflowFloatVolumeImpl>();
107 Объявляет — openvdb::FloatGrid::Ptr SphereGrid = openvdb::tools::createLevelSetSphere<openvdb::FloatGrid>( /*radius=*/InRadius, /*center=*/openvdb::Vec3f((float)InCenter.X, (float)InCenter.Y, (float)InCenter.Z), /*voxel size=*/InVoxelSize);
112 Вызывает SphereGrid->insertMeta("radius", openvdb::FloatMetadata(InRadius))
113 Вызывает SphereGrid->insertMeta("center", openvdb::Vec3SMetadata(openvdb::Vec3s((float)InCenter.X, (float)InCenter.Y, (float)InCenter.Z)))
115 Вызывает SDFImpl->SetGrid(SphereGrid, openvdb::GRID_LEVEL_SET)
117 Возвращает SDFImpl
```

<a id="sym-136365"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateCubeSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 122 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateCubeSDF(const float InScale,const FVector & InCenter,const float InVoxelSize)
```

AST · строки 122–137

```
124 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> SDFImpl = MakeShared<FDataflowFloatVolumeImpl>();
126 Объявляет — const openvdb::Vec3f CenterVec = openvdb::Vec3f(InCenter.X, InCenter.Y, InCenter.Z);
129 Объявляет — openvdb::FloatGrid::Ptr BoxGrid = openvdb::tools::createLevelSetCube<openvdb::FloatGrid>( /*scale of the cube in world units*/InScale, /*center of the cube in world units*/CenterVec, /*voxel size in world units*/InVoxelSize);
134 Вызывает SDFImpl->SetGrid(BoxGrid, openvdb::GRID_LEVEL_SET)
136 Возвращает SDFImpl
```

<a id="sym-136366"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreatePlatonicSolidSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 141 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreatePlatonicSolidSDF(const int32 InFaceCount,const float InScale,const FVector & InCenter,const float InVoxelSize)
```

AST · строки 141–161

```
146 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> SDFImpl = MakeShared<FDataflowFloatVolumeImpl>();
149 Объявляет — const openvdb::Vec3f CenterVec = openvdb::Vec3f(InCenter.X, InCenter.Y, InCenter.Z);
150 Объявляет — openvdb::FloatGrid::Ptr PlatonicGrid = openvdb::tools::createLevelSetPlatonic<openvdb::FloatGrid>( /*number of faces of the platonic solid, i.e. 4, 6, 8, 12 or 20*/InFaceCount, /*scale of the platonic solid in world units*/InScale, /*center of the platonic solid in world units*/CenterVec, /*voxel size in world units*/InVoxelSize);
156 Объявляет — openvdb::math::Transform GridTransform = PlatonicGrid->transform();
158 Вызывает SDFImpl->SetGrid(PlatonicGrid, openvdb::GRID_LEVEL_SET)
160 Возвращает SDFImpl
```

<a id="sym-136367"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeFromMeshDescription

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 165 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeFromMeshDescription(const FMeshDescription & InMeshDescription,const FTransform & InTransform,const float InVoxelSize,const TSharedPtr<const FDataflowVolumeImpl> & InReferenceVolumeImpl,const EDataflowVolumeOutputType InOutputType,const FString & InGridName,const bool InUseWorldSpaceUnits,const float InExteriorBand,const float InInteriorBand,const int32 InExteriorBandVoxels,const int32 InInteriorBandVoxels,const bool bFillInterior,const bool bPreserveHoles,const float InIsoValue,TSharedPtr<FDataflowIntVolumeImpl> & OutFaceIndexVolume)
```

AST · строки 165–302

```
182 Объявляет — using namespace UE::DataflowVolume::Private;
184 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> FloatVolumeImpl = MakeShared<FDataflowFloatVolumeImpl>();
187 Объявляет — float VoxelSize = InVoxelSize;
190 Если (InReferenceVolumeImpl.IsValid() && InReferenceVolumeImpl->IsGridEmpty())
194 Объявляет — UE::DataflowVolumeUtils::FPlacedMesh PlacedMesh(&InMeshDescription, InTransform);
196 Объявляет — FMatrix LocalToVoxel = FMatrix::Identity;
197 Записывает в LocalToVoxel.M[0][0] значение InVoxelSize
198 Записывает в LocalToVoxel.M[1][1] значение InVoxelSize
199 Записывает в LocalToVoxel.M[2][2] значение InVoxelSize
201 Объявляет — FVector AverageTranslation = FVector(0.0);
203 Объявляет — auto TransformGenerator = [&LocalToVoxel, &AverageTranslation](const UE::DataflowVolumeUtils::FPlacedMesh& PlacedMesh)->openvdb::Mat4R { FTransform MeshXForm = PlacedMesh.Transform; MeshXForm.AddToTranslation(-AverageTranslation); FMatrix TransformMatrix = MeshXForm.ToMatrixWithScale().Inverse(); TransformMatrix = LocalToVoxel * TransformMatrix; double* data = &TransformMatrix.M[0][0]; openvdb::Mat4R VDBMatDouble(data); // NB: rounding errors in the inverse may have resulted in error in this col. // openvdb explicitly checks this matrix row to insure the transform is affine and will throw VDBMatDouble.setCol(3, openvdb::Vec4R(0, 0, 0, 1)); return VDBMatDouble; };
218 Объявляет — openvdb::Mat4R XFormA = TransformGenerator(PlacedMesh);
219 Объявляет — openvdb::math::Transform::Ptr VDBXForm = openvdb::math::Transform::createLinearTransform(XFormA);
222 Объявляет — UE::DataflowVolumeUtils::FMeshDescriptionAdapter Adapter(InMeshDescription, *VDBXForm);
225 Объявляет — openvdb::math::Transform::Ptr TargetXForm = openvdb::math::Transform::createLinearTransform(InVoxelSize);
228 Если (VoxelSize < 1e-5)
230   Вызывает FloatVolumeImpl->SetGrid(openvdb::FloatGrid::Ptr(), openvdb::GRID_LEVEL_SET)
232   Возвращает FloatVolumeImpl
236 Объявляет — float ExteriorBand = 0.f;
237 Объявляет — float InteriorBand = FLT_MAX;
239 Если (InUseWorldSpaceUnits)
241   Записывает в ExteriorBand значение InExteriorBand / VoxelSize
243 Иначе
245   Записывает в ExteriorBand значение InExteriorBandVoxels
248 Если (!bFillInterior)
250   Если (InUseWorldSpaceUnits)
252     Записывает в InteriorBand значение InInteriorBand / VoxelSize
254   Иначе
256     Записывает в InteriorBand значение InInteriorBandVoxels
262 Объявляет — UE::DataflowVolumeUtils::FInterrupter NullInterrupter;
265 Объявляет — openvdb::Int32Grid::Ptr FaceIndexGrid;
266 Вызывает FaceIndexGrid.reset(new openvdb::Int32Grid(0))
269 Объявляет — openvdb::FloatGrid::Ptr ResultGrid;
271 Объявляет — openvdb::GridClass Class = openvdb::GridClass::GRID_UNKNOWN;
272 Если (InOutputType == EDataflowVolumeOutputType::SDF)
274   Объявляет — int32 Flags = 0;
275   Записывает в ResultGrid значение openvdb::tools::meshToVolume<openvdb::FloatGrid>(NullInterrupter, Adapter, *TargetXForm, ExteriorBand, InteriorBand, Flags, FaceIndexGrid.get())
276   Записывает в Class значение openvdb::GRID_LEVEL_SET
278 Иначе
278   Если (InOutputType == EDataflowVolumeOutputType::USDF)
280     Объявляет — int32 Flags = openvdb::tools::UNSIGNED_DISTANCE_FIELD;
281     Записывает в ResultGrid значение openvdb::tools::meshToVolume<openvdb::FloatGrid>(NullInterrupter, Adapter, *TargetXForm, ExteriorBand, InteriorBand, Flags, FaceIndexGrid.get())
282     Записывает в Class значение openvdb::GRID_LEVEL_SET
284   Иначе
284     Если (InOutputType == EDataflowVolumeOutputType::FogVolume)
286       Объявляет — int32 Flags = 0;
287       Записывает в ResultGrid значение openvdb::tools::meshToVolume<openvdb::FloatGrid>(NullInterrupter, Adapter, *TargetXForm, ExteriorBand, InteriorBand, Flags, FaceIndexGrid.get())
288       Вызывает openvdb::tools::sdfToFogVolume(*ResultGrid)
289       Записывает в Class значение openvdb::GRID_FOG_VOLUME
293 Вызывает FloatVolumeImpl->SetGrid(ResultGrid, Class, InGridName)
295 Записывает в OutFaceIndexVolume значение MakeShared<FDataflowIntVolumeImpl>()
296 Если (OutFaceIndexVolume)
298   Вызывает OutFaceIndexVolume->SetGrid(FaceIndexGrid, "FaceIndex")
301 Возвращает FloatVolumeImpl
```

<a id="sym-136368"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeFromMeshDescription::__anon2faf74200102

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 204 · function

```
openvdb::Mat4R UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeFromMeshDescription::__anon2faf74200102(const UE::DataflowVolumeUtils::FPlacedMesh& PlacedMesh)
```

Лямбда AST · строки 204–216

```
203 Захват лямбды — [&LocalToVoxel, &AverageTranslation]
205 Объявляет — FTransform MeshXForm = PlacedMesh.Transform;
206 Вызывает MeshXForm.AddToTranslation(-AverageTranslation)
207 Объявляет — FMatrix TransformMatrix = MeshXForm.ToMatrixWithScale().Inverse();
209 Записывает в TransformMatrix значение LocalToVoxel * TransformMatrix
210 Объявляет — double* data = &TransformMatrix.M[0][0];
211 Объявляет — openvdb::Mat4R VDBMatDouble(data);
214 Вызывает VDBMatDouble.setCol(3, openvdb::Vec4R(0, 0, 0, 1))
215 Возвращает VDBMatDouble
```

<a id="sym-136369"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheres

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 306 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheres(const int32 InMinSphereCount,const int32 InMaxSphereCount,const bool InOverlapping,const float InMinRadius,float InMaxRadius,const float InIsoValue,const int32 InInstanceCount,TArray<FVector> & OutSphereCenters,TArray<float> & OutSphereRadii) const
```

AST · строки 306–340

```
316 Если (FloatGrid)
318   Объявляет — openvdb::FloatGrid::ConstPtr GridPtr = openvdb::gridConstPtrCast<openvdb::FloatGrid>(FloatGrid);
320   Объявляет — std::vector<openvdb::Vec4s> Spheres;
321   Объявляет — const openvdb::Vec2i SphereCount(InMinSphereCount, InMaxSphereCount);
322   Если (InMaxRadius <= InMinRadius)
324     Записывает в InMaxRadius значение InMinRadius + (float)1e-5
327   Вызывает openvdb::tools::fillWithSpheres(*GridPtr, Spheres, SphereCount, InOverlapping, InMinRadius, InMaxRadius, InIsoValue, InInstanceCount)
330   Объявляет — const int32 NumSpheres = Spheres.size();
331   Вызывает OutSphereCenters.AddUninitialized(NumSpheres)
332   Вызывает OutSphereRadii.AddUninitialized(NumSpheres)
334   Цикл — for (int32 Idx = 0; Idx < NumSpheres; ++Idx)
336     Записывает в OutSphereCenters[Idx] значение FVector(Spheres[Idx].x(), Spheres[Idx].y(), Spheres[Idx].z())
337     Записывает в OutSphereRadii[Idx] значение Spheres[Idx].w()
```

<a id="sym-136370"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheresImproved

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 344 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheresImproved(const int32 InMinSphereCount,const int32 InMaxSphereCount,const bool InOverlapping,const float InMinRadius,float InMaxRadius,const float InIsoValue,const int32 InInstanceCount,const int32 InRandomSeed,const EDataflowVolumeScatterType InScatterType,const float InSpread,const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,TArray<FVector> & OutSphereCenters,TArray<float> & OutSphereRadii) const
```

AST · строки 344–384

```
359 Если (FloatGrid)
361   Объявляет — openvdb::FloatGrid::ConstPtr GridPtr = openvdb::gridConstPtrCast<openvdb::FloatGrid>(FloatGrid);
363   Объявляет — std::vector<openvdb::Vec4s> Spheres;
364   Объявляет — const openvdb::Vec2i SphereCount(InMinSphereCount, InMaxSphereCount);
365   Если (InMaxRadius <= InMinRadius)
367     Записывает в InMaxRadius значение InMinRadius + (float)1e-5
370   Вызывает FillWithSpheres(*GridPtr, Spheres, SphereCount, InOverlapping, InMinRadius, InMaxRadius, InIsoValue, InInstanceCount, InRandomSeed, InScatterType, InSpread, InMinNumberOfPointsPerVoxel, InMaxNumberOfPointsPerVoxel)
374   Объявляет — const int32 NumSpheres = Spheres.size();
375   Вызывает OutSphereCenters.AddUninitialized(NumSpheres)
376   Вызывает OutSphereRadii.AddUninitialized(NumSpheres)
378   Цикл — for (int32 Idx = 0; Idx < NumSpheres; ++Idx)
380     Записывает в OutSphereCenters[Idx] значение FVector(Spheres[Idx].x(), Spheres[Idx].y(), Spheres[Idx].z())
381     Записывает в OutSphereRadii[Idx] значение Spheres[Idx].w()
```

<a id="sym-136371"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertSDFToFogVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 388 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertSDFToFogVolume(const bool InPruneTolerance,const float InTolerance,const bool InFloodFillOutput,const bool InActivateInteriror) const
```

AST · строки 388–403

```
394 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> VolumeImpl = MakeShared<FDataflowFloatVolumeImpl>();
396 Объявляет — openvdb::FloatGrid::Ptr ResultGrid = this->FloatGrid;
399 Вызывает openvdb::tools::sdfToFogVolume(*ResultGrid)
400 Вызывает VolumeImpl->SetGrid(ResultGrid, openvdb::GRID_FOG_VOLUME, "FogVolume")
402 Возвращает VolumeImpl
```

<a id="sym-136372"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertFogVolumeToSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 407 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertFogVolumeToSDF(const float InFogIsoValue,const bool InPruneTolerance,const float InTolerance,const bool InFloodFillOutput,const bool InActivateInteriror) const
```

AST · строки 407–474

```
414 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> VolumeImpl = MakeShared<FDataflowFloatVolumeImpl>();
416 Объявляет — openvdb::FloatGrid::Ptr ResultGrid = this->FloatGrid;
472 Вызывает VolumeImpl->SetGrid(ResultGrid, openvdb::GRID_FOG_VOLUME, "FogVolume")
473 Возвращает VolumeImpl
```

<a id="sym-136373"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertSDFToCollection

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 478 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertSDFToCollection(const float InIsoValue,const float InAdaptivity,FManagedArrayCollection & OutCollection) const
```

AST · строки 478–494

```
483 Объявляет — openvdb::FloatGrid::Ptr ResultGrid;
486 Объявляет — openvdb::tools::VolumeToMesh Mesher(InIsoValue, InAdaptivity);
487 Вызывает Mesher(*this->FloatGrid)
489 Объявляет — const int32 NumPoints = Mesher.pointListSize();
490 Объявляет — const int32 NumPolys = Mesher.polygonPoolListSize();
492 Объявляет — openvdb::tools::PointList& Points = Mesher.pointList();
493 Объявляет — openvdb::tools::PolygonPoolList& Polys = Mesher.polygonPoolList();
```

<a id="sym-136374"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ConvertVolumeToMeshDescription

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 498 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ConvertVolumeToMeshDescription(const float InIsoValue,const float InAdaptivity,FMeshDescription & OutMeshDescription) const
```

AST · строки 498–513

```
503 Объявляет — openvdb::FloatGrid::Ptr ResultGrid;
505 Объявляет — UE::DataflowVolumeUtils::FMixedPolyMesh TempMixedPolyMesh;
506 Объявляет — UE::DataflowVolumeUtils::FAOSMesh AOSMeshedVolume;
508 Вызывает openvdb::tools::volumeToMesh(*this->FloatGrid, TempMixedPolyMesh.Points, TempMixedPolyMesh.Triangles, TempMixedPolyMesh.Quads, InIsoValue, InAdaptivity)
510 Вызывает UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh(TempMixedPolyMesh, AOSMeshedVolume)
512 Вызывает ConvertMesh(AOSMeshedVolume, OutMeshDescription)
```

<a id="sym-136375"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 518 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly) const
```

AST · строки 518–524

```
520 Если (FloatGrid)
522   Вызывает UE::DataflowVolumeUtils::GetActiveVoxels<openvdb::FloatGrid>(FloatGrid, InIsovalue, OutActiveVoxels, bInteriorMaskOnly)
```

<a id="sym-136376"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 528 · function

```
FBox UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetVolumeBoundingBox() const
```

Возвращает результат this->GetActiveVoxelBoundingBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает this->GetActiveVoxelBoundingBox()
```

<a id="sym-136377"></a>

## UE::DataflowVolume::Private::GetVolumeForScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 539 · function

```
openvdb::Grid<BoolTreeT>::Ptr UE::DataflowVolume::Private::GetVolumeForScatter(const openvdb::FloatGrid::Ptr & InFloatGrid,const float InIsoValue)
```

AST с фрагментами · строки 539–616

```
543 Объявляет — using namespace openvdb;
545 Объявляет — openvdb::FloatGrid::Ptr gridPtr = InFloatGrid->copy();
547 Объявляет — float Isovalue = 0.0f;
549 Если (gridPtr->getGridClass() == GRID_LEVEL_SET)
556   Записывает в Isovalue значение std::min(InIsoValue, static_cast<float>(gridPtr->background() - math::Tolerance<float>::value()))
559 Иначе
559   Если (gridPtr->getGridClass() == GRID_FOG_VOLUME)
564     Записывает в Isovalue значение math::Clamp(InIsoValue, math::Tolerance<float>::value(), 1.f)
567 Объявляет — int32 numVoxels = gridPtr->activeVoxelCount();
568 Если (numVoxels < 10000)
570   Объявляет — const double scale = 1.0 / math::Cbrt(2.0 * 10000.0 / double(numVoxels));
571   Объявляет — auto scaledXform = gridPtr->transform().copy();
572   Вызывает scaledXform->preScale(scale)
574   Объявляет — auto newGridPtr = openvdb::tools::levelSetRebuild(*gridPtr, Isovalue, LEVEL_SET_HALF_WIDTH, LEVEL_SET_HALF_WIDTH, scaledXform.get());
577   Объявляет — const int32 newNumVoxels = newGridPtr->activeVoxelCount();
578   Если (newNumVoxels > numVoxels)
580     Записывает в gridPtr значение newGridPtr
581     Записывает в numVoxels значение newNumVoxels
590 Объявляет — const TreeT& tree = gridPtr->tree();
591 Объявляет — math::Transform transform = gridPtr->transform();
594 Объявляет — typename Grid<BoolTreeT>::Ptr InteriorMaskPtr;
596 Если (gridPtr->getGridClass() == GRID_LEVEL_SET)
597   Записывает в InteriorMaskPtr значение tools::sdfInteriorMask(*gridPtr, Isovalue)
599 Иначе
602   Записывает в InteriorMaskPtr значение typename Grid<BoolTreeT>::Ptr(Grid<BoolTreeT>::create(false))
603   Вызывает InteriorMaskPtr->setTransform(transform.copy())
604   Вызывает InteriorMaskPtr->tree().topologyUnion(tree)
608 Объявляет — auto& maskTree = InteriorMaskPtr->tree();
609 Объявляет — auto copyOfTree = StaticPtrCast<BoolTreeT>(maskTree.copy());
610 Вызывает tools::erodeActiveValues(maskTree, /*iterations=*/1, tools::NN_FACE, tools::IGNORE_TILES)
611 Вызывает tools::pruneInactive(maskTree)
612 Если (maskTree.empty())
612   Вызывает InteriorMaskPtr->setTree(copyOfTree)
615 Возвращает InteriorMaskPtr
```

<a id="sym-136378"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::UniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 620 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::UniformVolumeScatter(const int32 InMinNumberOfPoints,const int32 InMaxNumberOfPoints,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

AST · строки 620–664

```
628 Объявляет — using namespace openvdb;
630 Вызывает OutPoints.Empty()
632 Если (this->FloatGrid->empty() || !(this->FloatGrid->getGridClass() == GRID_LEVEL_SET || this->FloatGrid->getGridClass() == GRID_FOG_VOLUME))
635   Завершает вызов без значения
638 Объявляет — openvdb::Grid<BoolTreeT>::Ptr InteriorMaskPtr = GetVolumeForScatter(this->FloatGrid, InIsoValue);
640 Объявляет — FRandomStream RandStream(InRandomSeed);
641 Объявляет — int32 NumPoints = InMinNumberOfPoints;
642 Если (InMaxNumberOfPoints > InMinNumberOfPoints)
644   Записывает в NumPoints значение RandStream.RandRange(InMinNumberOfPoints, InMaxNumberOfPoints)
647 Операция — using RandGen = std::mersenne_twister_engine<uint32_t, 32, 351, 175, 19, 0xccab8ee7, 11, 0xffffffff, 7, 0x31b6ab00, 15, 0xffe50000, 17, 1812433253>;
649 Объявляет — RandGen MTRand(/*seed=*/InRandomSeed);
651 Объявляет — std::vector<Vec3R> InstancePoints;
652 Вызывает InstancePoints.reserve(NumPoints)
653 Объявляет — tools::v2s_internal::PointAccessor PointAcc(InstancePoints);
655 Объявляет — tools::UniformPointScatter<tools::v2s_internal::PointAccessor, RandGen> UniformScatter(PointAcc, Index64(NumPoints), MTRand, double(InSpread));
656 Вызывает UniformScatter(*InteriorMaskPtr)
658 Цикл — for (std::vector<Vec3R>::iterator It = InstancePoints.begin(); It != InstancePoints.end(); It++)
660   Объявляет — const FVector Position = FVector(It->x(), It->y(), It->z());
661   Вызывает OutPoints.Add(Position)
663 Завершает вызов без значения
```

<a id="sym-136379"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::DenseUniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 668 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::DenseUniformVolumeScatter(const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

AST · строки 668–712

```
676 Объявляет — using namespace openvdb;
678 Вызывает OutPoints.Empty()
680 Если (this->FloatGrid->empty() || !(this->FloatGrid->getGridClass() == GRID_LEVEL_SET || this->FloatGrid->getGridClass() == GRID_FOG_VOLUME))
683   Завершает вызов без значения
686 Объявляет — openvdb::Grid<BoolTreeT>::Ptr InteriorMaskPtr = GetVolumeForScatter(this->FloatGrid, InIsoValue);
688 Объявляет — FRandomStream RandStream(InRandomSeed);
689 Объявляет — float NumPointsPerVoxel = InMinNumberOfPointsPerVoxel;
690 Если (InMaxNumberOfPointsPerVoxel > InMinNumberOfPointsPerVoxel)
692   Записывает в NumPointsPerVoxel значение RandStream.FRandRange(InMinNumberOfPointsPerVoxel, InMaxNumberOfPointsPerVoxel)
695 Операция — using RandGen = std::mersenne_twister_engine<uint32_t, 32, 351, 175, 19, 0xccab8ee7, 11, 0xffffffff, 7, 0x31b6ab00, 15, 0xffe50000, 17, 1812433253>;
697 Объявляет — RandGen MTRand(/*seed=*/InRandomSeed);
699 Объявляет — std::vector<Vec3R> InstancePoints;
701 Объявляет — tools::v2s_internal::PointAccessor PointAcc(InstancePoints);
703 Объявляет — tools::DenseUniformPointScatter<tools::v2s_internal::PointAccessor, RandGen> DenseUniformScatter(PointAcc, NumPointsPerVoxel, MTRand, double(InSpread));
704 Вызывает DenseUniformScatter(*InteriorMaskPtr)
706 Цикл — for (std::vector<Vec3R>::iterator It = InstancePoints.begin(); It != InstancePoints.end(); It++)
708   Объявляет — const FVector Position = FVector(It->x(), It->y(), It->z());
709   Вызывает OutPoints.Add(Position)
711 Завершает вызов без значения
```

<a id="sym-136380"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::NonUniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 716 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::NonUniformVolumeScatter(const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

AST · строки 716–760

```
724 Объявляет — using namespace openvdb;
726 Вызывает OutPoints.Empty()
728 Если (this->FloatGrid->empty() || !(this->FloatGrid->getGridClass() == GRID_LEVEL_SET || this->FloatGrid->getGridClass() == GRID_FOG_VOLUME))
731   Завершает вызов без значения
734 Объявляет — openvdb::Grid<BoolTreeT>::Ptr InteriorMaskPtr = GetVolumeForScatter(this->FloatGrid, InIsoValue);
736 Объявляет — FRandomStream RandStream(InRandomSeed);
737 Объявляет — float NumPointsPerVoxel = InMinNumberOfPointsPerVoxel;
738 Если (InMaxNumberOfPointsPerVoxel > InMinNumberOfPointsPerVoxel)
740   Записывает в NumPointsPerVoxel значение RandStream.FRandRange(InMinNumberOfPointsPerVoxel, InMaxNumberOfPointsPerVoxel)
743 Операция — using RandGen = std::mersenne_twister_engine<uint32_t, 32, 351, 175, 19, 0xccab8ee7, 11, 0xffffffff, 7, 0x31b6ab00, 15, 0xffe50000, 17, 1812433253>;
745 Объявляет — RandGen MTRand(/*seed=*/InRandomSeed);
747 Объявляет — std::vector<Vec3R> InstancePoints;
749 Объявляет — tools::v2s_internal::PointAccessor PointAcc(InstancePoints);
751 Объявляет — tools::NonUniformPointScatter<tools::v2s_internal::PointAccessor, RandGen> NonUniformScatter(PointAcc, NumPointsPerVoxel, MTRand, double(InSpread));
752 Вызывает NonUniformScatter(*InteriorMaskPtr)
754 Цикл — for (std::vector<Vec3R>::iterator It = InstancePoints.begin(); It != InstancePoints.end(); It++)
756   Объявляет — const FVector Position = FVector(It->x(), It->y(), It->z());
757   Вызывает OutPoints.Add(Position)
759 Завершает вызов без значения
```

<a id="sym-136381"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 764 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeSample(const TArray<FVector> & InPoints,TArray<float> & OutValues) const
```

AST · строки 764–786

```
766 Объявляет — using namespace openvdb;
768 Если (this->FloatGrid->empty() || !(this->FloatGrid->getGridClass() == GRID_LEVEL_SET || this->FloatGrid->getGridClass() == GRID_FOG_VOLUME))
771   Завершает вызов без значения
774 Объявляет — openvdb::FloatGrid::ConstAccessor Accessor = this->FloatGrid->getConstAccessor();
776 Объявляет — openvdb::tools::GridSampler<openvdb::FloatGrid::ConstAccessor, openvdb::tools::BoxSampler> fastSampler(Accessor, this->FloatGrid->transform());
779 Объявляет — int32 Idx = 0;
780 Перебор — for (const FVector& Point : InPoints)
782   Записывает в OutValues[Idx++] значение fastSampler.wsSample(openvdb::Vec3R(Point.X, Point.Y, Point.Z))
785 Завершает вызов без значения
```

<a id="sym-136382"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeGradient

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 790 · function

```
TSharedPtr<FDataflowFloatVectorVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeGradient(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

AST · строки 790–841

```
792 Объявляет — using namespace openvdb;
794 Объявляет — constexpr openvdb::VecType VectorGridType = openvdb::VEC_COVARIANT;
795 Объявляет — const FString GridName = "Gradient";
797 Объявляет — TSharedPtr<FDataflowFloatVectorVolumeImpl> FloatVectorVolumeImpl = MakeShared<FDataflowFloatVectorVolumeImpl>();
799 Если (this->FloatGrid->empty())
801   Вызывает FloatVectorVolumeImpl->SetGrid(openvdb::VectorGrid::Ptr(), VectorGridType, GridName)
802   Возвращает FloatVectorVolumeImpl
805 Объявляет — FString NewGridName;
806 Если (OutputName == EDataflowVolumeAnalysisOutputName::AppendOperationName)
808   Объявляет — const FString CurrentGridName(this->FloatGrid->getName().c_str());
809   Записывает в NewGridName значение CurrentGridName + "_" + GridName
811 Иначе
811   Если (OutputName == EDataflowVolumeAnalysisOutputName::CustomName)
813     Записывает в NewGridName значение CustomName
819 Объявляет — openvdb::VectorGrid::Ptr GradientVectorGrid;
821 Если (InMaskVolumeImpl->GetGrid())
823   Объявляет — openvdb::BoolGrid RegionMask;
825   Вызывает RegionMask.setTransform(this->FloatGrid->transform().copy())
827   Вызывает openvdb::tools::resampleToMatch<openvdb::tools::PointSampler>(*InMaskVolumeImpl->GetGrid().get(), RegionMask)
829   Объявляет — openvdb::tools::Gradient<openvdb::FloatGrid, openvdb::BoolGrid> GradientTool(*this->FloatGrid.get(), RegionMask);
830   Записывает в GradientVectorGrid значение GradientTool.process(/*threaded*/true)
832 Иначе
834   Объявляет — openvdb::tools::Gradient<openvdb::FloatGrid> GradientTool(*this->FloatGrid.get());
835   Записывает в GradientVectorGrid значение GradientTool.process(/*threaded*/true)
838 Вызывает FloatVectorVolumeImpl->SetGrid(GradientVectorGrid, VectorGridType, NewGridName)
840 Возвращает FloatVectorVolumeImpl
```

<a id="sym-136383"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeCurvature

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 845 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeCurvature(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

AST · строки 845–896

```
847 Объявляет — using namespace openvdb;
849 Объявляет — constexpr openvdb::GridClass GridClass = openvdb::GRID_UNKNOWN;
850 Объявляет — const FString GridName = "Curvature";
852 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> FloatVolumeImpl = MakeShared<FDataflowFloatVolumeImpl>();
854 Если (this->FloatGrid->empty())
856   Вызывает FloatVolumeImpl->SetGrid(openvdb::FloatGrid::Ptr(), GridClass, GridName)
857   Возвращает FloatVolumeImpl
860 Объявляет — FString NewGridName;
861 Если (OutputName == EDataflowVolumeAnalysisOutputName::AppendOperationName)
863   Объявляет — const FString CurrentGridName(this->FloatGrid->getName().c_str());
864   Записывает в NewGridName значение CurrentGridName + "_" + GridName
866 Иначе
866   Если (OutputName == EDataflowVolumeAnalysisOutputName::CustomName)
868     Записывает в NewGridName значение CustomName
874 Объявляет — openvdb::FloatGrid::Ptr CurvatureGrid;
876 Если (InMaskVolumeImpl->GetGrid())
878   Объявляет — openvdb::BoolGrid RegionMask;
880   Вызывает RegionMask.setTransform(this->FloatGrid->transform().copy())
882   Вызывает openvdb::tools::resampleToMatch<openvdb::tools::PointSampler>(*InMaskVolumeImpl->GetGrid().get(), RegionMask)
884   Объявляет — openvdb::tools::MeanCurvature<openvdb::FloatGrid, openvdb::BoolGrid> CurvatureTool(*this->FloatGrid.get(), RegionMask);
885   Записывает в CurvatureGrid значение CurvatureTool.process(/*threaded*/true)
887 Иначе
889   Объявляет — openvdb::tools::MeanCurvature<openvdb::FloatGrid> CurvatureTool(*this->FloatGrid.get());
890   Записывает в CurvatureGrid значение CurvatureTool.process(/*threaded*/true)
893 Вызывает FloatVolumeImpl->SetGrid(CurvatureGrid, GridClass, NewGridName)
895 Возвращает FloatVolumeImpl
```

<a id="sym-136384"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeLaplacian

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 900 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeLaplacian(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

AST · строки 900–951

```
902 Объявляет — using namespace openvdb;
904 Объявляет — constexpr openvdb::GridClass GridClass = openvdb::GRID_UNKNOWN;
905 Объявляет — const FString GridName = "Laplacian";
907 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> FloatVolumeImpl = MakeShared<FDataflowFloatVolumeImpl>();
909 Если (this->FloatGrid->empty())
911   Вызывает FloatVolumeImpl->SetGrid(openvdb::FloatGrid::Ptr(), GridClass, GridName)
912   Возвращает FloatVolumeImpl
915 Объявляет — FString NewGridName;
916 Если (OutputName == EDataflowVolumeAnalysisOutputName::AppendOperationName)
918   Объявляет — const FString CurrentGridName(this->FloatGrid->getName().c_str());
919   Записывает в NewGridName значение CurrentGridName + "_" + GridName
921 Иначе
921   Если (OutputName == EDataflowVolumeAnalysisOutputName::CustomName)
923     Записывает в NewGridName значение CustomName
929 Объявляет — openvdb::FloatGrid::Ptr LaplacianGrid;
931 Если (InMaskVolumeImpl->GetGrid())
933   Объявляет — openvdb::BoolGrid RegionMask;
935   Вызывает RegionMask.setTransform(this->FloatGrid->transform().copy())
937   Вызывает openvdb::tools::resampleToMatch<openvdb::tools::PointSampler>(*InMaskVolumeImpl->GetGrid().get(), RegionMask)
939   Объявляет — openvdb::tools::Laplacian<openvdb::FloatGrid, openvdb::BoolGrid> LaplacianTool(*this->FloatGrid.get(), RegionMask);
940   Записывает в LaplacianGrid значение LaplacianTool.process(/*threaded*/true)
942 Иначе
944   Объявляет — openvdb::tools::Laplacian<openvdb::FloatGrid> LaplacianTool(*this->FloatGrid.get());
945   Записывает в LaplacianGrid значение LaplacianTool.process(/*threaded*/true)
948 Вызывает FloatVolumeImpl->SetGrid(LaplacianGrid, GridClass, NewGridName)
950 Возвращает FloatVolumeImpl
```

<a id="sym-136385"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeClosestPoint

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 955 · function

```
TSharedPtr<FDataflowFloatVectorVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeClosestPoint(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

AST · строки 955–1007

```
957 Объявляет — using namespace openvdb;
959 Объявляет — constexpr openvdb::VecType VectorGridType = openvdb::VEC_CONTRAVARIANT_ABSOLUTE;
960 Объявляет — const FString GridName = "ClosestPoint";
962 Объявляет — TSharedPtr<FDataflowFloatVectorVolumeImpl> FloatVectorVolumeImpl = MakeShared<FDataflowFloatVectorVolumeImpl>();
964 Если (this->FloatGrid->empty())
966   Вызывает FloatVectorVolumeImpl->SetGrid(openvdb::VectorGrid::Ptr(), VectorGridType, GridName)
967   Возвращает FloatVectorVolumeImpl
970 Объявляет — FString NewGridName;
971 Если (OutputName == EDataflowVolumeAnalysisOutputName::AppendOperationName)
973   Объявляет — const FString CurrentGridName(this->FloatGrid->getName().c_str());
974   Записывает в NewGridName значение CurrentGridName + "_" + GridName
976 Иначе
976   Если (OutputName == EDataflowVolumeAnalysisOutputName::CustomName)
978     Записывает в NewGridName значение CustomName
985 Объявляет — openvdb::VectorGrid::Ptr CptVectorGrid;
987 Если (InMaskVolumeImpl->GetGrid())
989   Объявляет — openvdb::BoolGrid RegionMask;
991   Вызывает RegionMask.setTransform(this->FloatGrid->transform().copy())
993   Вызывает openvdb::tools::resampleToMatch<openvdb::tools::PointSampler>(*InMaskVolumeImpl->GetGrid().get(), RegionMask)
995   Объявляет — openvdb::tools::Cpt<openvdb::FloatGrid, openvdb::BoolGrid> CptTool(*this->FloatGrid.get(), RegionMask);
996   Записывает в CptVectorGrid значение CptTool.process(/*threaded*/true)
998 Иначе
1000   Объявляет — openvdb::tools::Cpt<openvdb::FloatGrid> CptTool(*this->FloatGrid.get());
1001   Записывает в CptVectorGrid значение CptTool.process(/*threaded*/true)
1004 Вызывает FloatVectorVolumeImpl->SetGrid(CptVectorGrid, VectorGridType, NewGridName)
1006 Возвращает FloatVectorVolumeImpl
```

<a id="sym-136386"></a>

## UE::DataflowVolume::Private::Op::Op

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 1015 · function

```
UE::DataflowVolume::Private::Op::Op(float InFrac,float InOffset)
```

AST · строки 1015–1015

```
1015 Инициализирует — : Frac(InFrac), Offset(InOffset)
1015 Пустое тело функции.
```

<a id="sym-136387"></a>

## UE::DataflowVolume::Private::Op::operator ()

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 1017 · function

```
void UE::DataflowVolume::Private::Op::operator ()(const openvdb::FloatGrid::ValueOnIter & iter) const
```

Передаёт управление iter.setValue с аргументами *iter * Frac + Offset. Сам вызов записан как отдельная инструкция.

AST · строки 1017–1020

```
1019 Вызывает iter.setValue(*iter * Frac + Offset)
```

<a id="sym-136388"></a>

## UE::DataflowVolume::Private::Combine

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 1023 · function

```
void UE::DataflowVolume::Private::Combine(const float InScale,const float InOffset,const openvdb::FloatGrid::Ptr & InGrid,openvdb::FloatGrid::Ptr & OutGrid)
```

AST · строки 1023–1037

```
1025 Если (FMath::IsNearlyZero(InScale - 1.f, 1e-6) && FMath::IsNearlyZero(InOffset, 1e-6))
1027   Записывает в OutGrid значение InGrid->deepCopy()
1029 Иначе
1031   Записывает в OutGrid значение openvdb::FloatGrid::create(*InGrid)
1033   Объявляет — float BackgroundValue = InScale * InGrid->background() + InOffset;
1034   Вызывает openvdb::tools::changeBackground(OutGrid->tree(), BackgroundValue)
1035   Вызывает openvdb::tools::foreach(OutGrid->beginValueOn(), Op(InScale, InOffset))
```

<a id="sym-136389"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeCombine

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 1163 · function

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeCombine(TSharedPtr<const FDataflowFloatVolumeImpl> InVolumeBImpl,const EDataflowVolumeSDFCombineOperation InOperation,const float InMultiplierA,const float InMultiplierB,const EDataflowVolumeSDFCombineResample InResample,const EDataflowVolumeSDFCombineInterpolation InInterpolation,const bool InPruneDegenerateTiles,const float InPruneTol) const
```

AST · строки 1163–1221

```
1173 Объявляет — constexpr openvdb::GridClass GridClass = openvdb::GRID_UNKNOWN;
1175 Объявляет — using namespace openvdb;
1177 Объявляет — TSharedPtr<FDataflowFloatVolumeImpl> FloatVolumeImpl = MakeShared<FDataflowFloatVolumeImpl>();
1179 Если (this->FloatGrid->empty() || InVolumeBImpl->FloatGrid->empty())
1181   Вызывает FloatVolumeImpl->SetGrid(openvdb::FloatGrid::Ptr(), GridClass, "Combine")
1182   Возвращает FloatVolumeImpl
1188 Объявляет — openvdb::FloatGrid::Ptr ResultGrid, TempGrid;
1190 Выбор ветви — switch (InOperation)
1191   Ветка EDataflowVolumeSDFCombineOperation::SDFIntersect
1192     Вызывает Combine(InMultiplierA, 0.f, this->FloatGrid, ResultGrid)
1193     Вызывает Combine(InMultiplierB, 0.f, InVolumeBImpl->FloatGrid, TempGrid)
1194     Вызывает openvdb::tools::csgIntersection(*ResultGrid, *TempGrid, /*prune*/true)
1196     Выходит из ближайшего цикла или switch — break;
1198   Ветка EDataflowVolumeSDFCombineOperation::SDFUnion
1199     Вызывает Combine(InMultiplierA, 0.f, this->FloatGrid, ResultGrid)
1200     Вызывает Combine(InMultiplierB, 0.f, InVolumeBImpl->FloatGrid, TempGrid)
1201     Вызывает openvdb::tools::csgUnion(*ResultGrid, *TempGrid, /*prune*/true)
1203     Выходит из ближайшего цикла или switch — break;
1205   Ветка EDataflowVolumeSDFCombineOperation::SDFDifference
1206     Вызывает Combine(InMultiplierA, 0.f, this->FloatGrid, ResultGrid)
1207     Вызывает Combine(InMultiplierB, 0.f, InVolumeBImpl->FloatGrid, TempGrid)
1208     Вызывает openvdb::tools::csgDifference(*ResultGrid, *TempGrid, /*prune*/true)
1210     Выходит из ближайшего цикла или switch — break;
1212   Ветка default
1213     Выходит из ближайшего цикла или switch — break;
1216 Вызывает openvdb::tools::prune(ResultGrid->tree(), InPruneTol)
1218 Вызывает FloatVolumeImpl->SetGrid(ResultGrid, openvdb::GRID_LEVEL_SET)
1220 Возвращает FloatVolumeImpl
```

<a id="sym-136390"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 1225 · function

```
bool UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

AST · строки 1225–1270

```
1227 Если (InVolumeTexture == nullptr)
1229   Возвращает false
1232 Объявляет — const EPixelFormat PixelFormat = EPixelFormat::PF_R16F;
1234 Если (!FloatGrid->empty())
1236   Объявляет — openvdb::Coord ActiveVoxelDim = FloatGrid->evalActiveVoxelDim();
1237   Объявляет — openvdb::CoordBBox Bbox = FloatGrid->evalActiveVoxelBoundingBox();
1238   Объявляет — const int32 XMin = Bbox.min().x();
1239   Объявляет — const int32 YMin = Bbox.min().y();
1240   Объявляет — const int32 ZMin = Bbox.min().z();
1242   Объявляет — openvdb::FloatGrid::Accessor Accessor = FloatGrid->getAccessor();
1244   Объявляет — auto QueryVoxel = [&Accessor, &XMin, &YMin, &ZMin](int32 PosX, int32 PosY, int32 PosZ, void* Value) { openvdb::Coord Coord(PosX + XMin, PosY + YMin, PosZ + ZMin); FFloat16* const Voxel = static_cast<FFloat16*>(Value); if (Accessor.isValueOn(Coord)) { Voxel[0].Set(Accessor.getValue(Coord)); } else { Voxel[0].Set(0.f); } };
1259   Объявляет — const bool bSuccess = InVolumeTexture->UpdateSourceFromFunction(QueryVoxel, ActiveVoxelDim[0], ActiveVoxelDim[1], ActiveVoxelDim[2], TSF_R16F);
1261   Если (!bSuccess)
1263     Возвращает false
1266   Возвращает true
1269 Возвращает false
```

<a id="sym-136391"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeTexture::__anon2faf74200202

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 1245 · function

```
UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeTexture::__anon2faf74200202(int32 PosX, int32 PosY, int32 PosZ, void* Value)
```

Лямбда AST · строки 1245–1257

```
1244 Захват лямбды — [&Accessor, &XMin, &YMin, &ZMin]
1246 Объявляет — openvdb::Coord Coord(PosX + XMin, PosY + YMin, PosZ + ZMin);
1247 Объявляет — FFloat16* const Voxel = static_cast<FFloat16*>(Value);
1249 Если (Accessor.isValueOn(Coord))
1251   Вызывает Voxel[0].Set(Accessor.getValue(Coord))
1253 Иначе
1255   Вызывает Voxel[0].Set(0.f)
```

<a id="sym-136392"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheresWithRelaxation

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.cpp, строка 1274 · function

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheresWithRelaxation(const int32 InPointCount,const int32 InScatterRandomSeed,const float InMinRadius,const float InMaxRadius,const int32 InRandomSeed,const float InIsoValue,const float InSpread,const bool InRemoveSpheres,const bool InApplyRelaxation,const int32 InSteps,const float InStepScalar,const bool InCorrectAgainstSurface,const float InDistanceThreshold,TArray<FSphere> & OutSpheres) const
```

AST · строки 1274–1308

```
1290 Если (FloatGrid)
1292   Объявляет — openvdb::FloatGrid::ConstPtr GridPtr = openvdb::gridConstPtrCast<openvdb::FloatGrid>(FloatGrid);
1294   Объявляет — std::vector<openvdb::Vec4s> Spheres;
1296   Вызывает VolumeToSpheresWithRelaxationProc(*GridPtr, Spheres, InPointCount, InScatterRandomSeed, InMinRadius, InMaxRadius, InRandomSeed, InIsoValue, InSpread, InRemoveSpheres, InApplyRelaxation, InSteps, InStepScalar, InCorrectAgainstSurface, InDistanceThreshold)
1300   Объявляет — const int32 NumSpheres = Spheres.size();
1301   Вызывает OutSpheres.SetNum(NumSpheres)
1303   Цикл — for (int32 Idx = 0; Idx < NumSpheres; ++Idx)
1305     Записывает в OutSpheres[Idx] значение FSphere(FVector(Spheres[Idx].x(), Spheres[Idx].y(), Spheres[Idx].z()), Spheres[Idx].w())
```

<a id="sym-136393"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 32 · prototype

```
FString UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeInfo() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136363)

Комментарий исходника

```
Virtual functions
```

<a id="sym-136394"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 33 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly=false) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136375)

<a id="sym-136395"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 34 · prototype

```
FBox UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetVolumeBoundingBox() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136376)

<a id="sym-136396"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 35 · prototype

```
bool UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136390)

<a id="sym-136397"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 37 · prototype

```
openvdb::FloatGrid::Ptr UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGrid() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136359)

<a id="sym-136398"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::SetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 39 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::SetGrid(const openvdb::FloatGrid::Ptr & InFloatGrid,const openvdb::GridClass InGridClass,const FString & InGridName=TEXT ("LevelSet"))
```

[Разбор связанной реализации](symbols-0137.md#sym-136360)

<a id="sym-136399"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGridType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 41 · prototype

```
FString UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGridType() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136361)

<a id="sym-136400"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGridClass

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 43 · prototype

```
FString UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::GetGridClass() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136362)

<a id="sym-136401"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateSphereSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 45 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateSphereSDF(const float InVoxelSize,const float InRadius,const FVector & InCenter)
```

[Разбор связанной реализации](symbols-0137.md#sym-136364)

<a id="sym-136402"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateCubeSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 50 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateCubeSDF(const float InScale,const FVector & InCenter,const float InVoxelSize)
```

[Разбор связанной реализации](symbols-0137.md#sym-136365)

<a id="sym-136403"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreatePlatonicSolidSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 55 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreatePlatonicSolidSDF(const int32 InFaceCount,const float InScale,const FVector & InCenter,const float InVoxelSize)
```

[Разбор связанной реализации](symbols-0137.md#sym-136366)

<a id="sym-136404"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeFromMeshDescription

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 61 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CreateVolumeFromMeshDescription(const FMeshDescription & InMeshDescription,const FTransform & InTransform,const float InVoxelSize,const TSharedPtr<const FDataflowVolumeImpl> & InReferenceVolumeImpl,const EDataflowVolumeOutputType InOutputType,const FString & InGridName,const bool InUseWorldSpaceUnits,const float InExteriorBand,const float InInteriorBand,const int32 InExteriorBandVoxels,const int32 InInteriorBandVoxels,const bool bFillInterior,const bool bPreserveHoles,const float InIsoValue,TSharedPtr<FDataflowIntVolumeImpl> & OutFaceIndexVolume)
```

[Разбор связанной реализации](symbols-0137.md#sym-136367)

<a id="sym-136405"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheres

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 78 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheres(const int32 InMinSphereCount,const int32 InMaxSphereCount,const bool InOverlapping,const float InMinRadius,float InMaxRadius,const float InIsoValue,const int32 InInstanceCount,TArray<FVector> & OutSphereCenters,TArray<float> & OutSphereRadii) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136369)

<a id="sym-136406"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheresImproved

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 88 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheresImproved(const int32 InMinSphereCount,const int32 InMaxSphereCount,const bool InOverlapping,const float InMinRadius,float InMaxRadius,const float InIsoValue,const int32 InInstanceCount,const int32 InRandomSeed,const EDataflowVolumeScatterType InScatterType,const float InSpread,const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,TArray<FVector> & OutSphereCenters,TArray<float> & OutSphereRadii) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136370)

<a id="sym-136407"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertSDFToFogVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 103 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertSDFToFogVolume(const bool InPruneTolerance,const float InTolerance,const bool InFloodFillOutput,const bool InActivateInteriror) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136371)

<a id="sym-136408"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertFogVolumeToSDF

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 109 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertFogVolumeToSDF(const float InFogIsoValue,const bool InPruneTolerance,const float InTolerance,const bool InFloodFillOutput,const bool InActivateInteriror) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136372)

<a id="sym-136409"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertSDFToCollection

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 116 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::CovertSDFToCollection(const float InIsoValue,const float InAdaptivity,FManagedArrayCollection & OutCollection) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136373)

<a id="sym-136410"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ConvertVolumeToMeshDescription

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 118 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ConvertVolumeToMeshDescription(const float InIsoValue,const float InAdaptivity,FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136374)

<a id="sym-136411"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::UniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 120 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::UniformVolumeScatter(const int32 InMinNumberOfPoints,const int32 InMaxNumberOfPoints,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136378)

<a id="sym-136412"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::DenseUniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 128 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::DenseUniformVolumeScatter(const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136379)

<a id="sym-136413"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::NonUniformVolumeScatter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 136 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::NonUniformVolumeScatter(const float InMinNumberOfPointsPerVoxel,const float InMaxNumberOfPointsPerVoxel,const int32 InRandomSeed,const float InIsoValue,const float InSpread,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136380)

<a id="sym-136414"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 144 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeSample(const TArray<FVector> & InPoints,TArray<float> & OutValues) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136381)

<a id="sym-136415"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeGradient

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 146 · prototype

```
TSharedPtr<FDataflowFloatVectorVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeGradient(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136382)

<a id="sym-136416"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeCurvature

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 147 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeCurvature(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136383)

<a id="sym-136417"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeLaplacian

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 148 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeLaplacian(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136384)

<a id="sym-136418"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeClosestPoint

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 149 · prototype

```
TSharedPtr<FDataflowFloatVectorVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::ComputeClosestPoint(const EDataflowVolumeAnalysisOutputName OutputName,const FString & CustomName,TSharedPtr<const FDataflowBoolVolumeImpl> InMaskVolumeImpl) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136385)

<a id="sym-136419"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeCombine

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 151 · prototype

```
TSharedPtr<FDataflowFloatVolumeImpl> UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeCombine(TSharedPtr<const FDataflowFloatVolumeImpl> InVolumeBImpl,const EDataflowVolumeSDFCombineOperation InOperation,const float InMultiplierA,const float InMultiplierB,const EDataflowVolumeSDFCombineResample InResample,const EDataflowVolumeSDFCombineInterpolation InInterpolation,const bool InPruneDegenerateTiles,const float InPruneTol) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136389)

<a id="sym-136420"></a>

## UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheresWithRelaxation

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowFloatVolumeImpl.h, строка 161 · prototype

```
void UE::DataflowVolume::Private::FDataflowFloatVolumeImpl::VolumeToSpheresWithRelaxation(const int32 InPointCount,const int32 InScatterRandomSeed,const float InMinRadius,const float InMaxRadius,const int32 InRandomSeed,const float InIsoValue,const float InSpread,const bool InRemoveSpheres,const bool InApplyRelaxation,const int32 InSteps,const float InStepScalar,const bool InCorrectAgainstSurface,const float InDistanceThreshold,TArray<FSphere> & OutSpheres) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136392)

<a id="sym-136421"></a>

## FDataflowIntVolume::FDataflowIntVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolume.cpp, строка 13 · function

```
FDataflowIntVolume::FDataflowIntVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowIntVolumeImpl> InIntVolume)
```

AST · строки 13–17

```
14 Инициализирует — : FDataflowVolume(InIntVolume, FDataflowIntVolume::TypeName)
16 Операция — static_assert(sizeof(FDataflowVolume) == sizeof(*this));
```

<a id="sym-136422"></a>

## FDataflowIntVolume::GetIntVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolume.cpp, строка 21 · function

```
TSharedPtr<const UE::DataflowVolume::Private::FDataflowIntVolumeImpl> FDataflowIntVolume::GetIntVolumeImpl() const
```

AST · строки 21–24

```
23 Возвращает StaticCastSharedPtr<const UE::DataflowVolume::Private::FDataflowIntVolumeImpl>(Volume)
```

<a id="sym-136423"></a>

## FDataflowIntVolume::GetIntVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolume.cpp, строка 28 · function

```
TSharedPtr<UE::DataflowVolume::Private::FDataflowIntVolumeImpl> FDataflowIntVolume::GetIntVolumeImpl()
```

AST · строки 28–31

```
30 Возвращает StaticCastSharedPtr<UE::DataflowVolume::Private::FDataflowIntVolumeImpl>(Volume)
```

<a id="sym-136424"></a>

## FDataflowIntVolume::SetIntVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolume.cpp, строка 35 · function

```
void FDataflowIntVolume::SetIntVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowIntVolumeImpl> InIntVolume)
```

Выполняет присваивание Volume из InIntVolume. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Volume значение InIntVolume
```

<a id="sym-136425"></a>

## FDataflowIntVolume::GetVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolume.cpp, строка 42 · function

```
FVector FDataflowIntVolume::GetVoxelSize() const
```

AST · строки 42–52

```
44 Объявляет — using namespace UE::DataflowVolume::Private;
46 Если (TSharedPtr<const FDataflowIntVolumeImpl> IntVolume = GetIntVolumeImpl())
48   Возвращает IntVolume->GetVoxelSize()
51 Возвращает {}
```

<a id="sym-136426"></a>

## FDataflowIntVolume::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolume.cpp, строка 56 · function

```
void FDataflowIntVolume::VolumeSample(const TArray<FVector> & InPoints,TArray<int32> & OutValues) const
```

AST · строки 56–68

```
60 Объявляет — using namespace UE::DataflowVolume::Private;
62 Если (TSharedPtr<const FDataflowIntVolumeImpl> IntVolume = GetIntVolumeImpl())
64   Вызывает IntVolume->VolumeSample( InPoints, OutValues)
```

<a id="sym-136427"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::SetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.cpp, строка 14 · function

```
void UE::DataflowVolume::Private::FDataflowIntVolumeImpl::SetGrid(const openvdb::Int32Grid::Ptr & InIntGrid,const FString & InGridName)
```

AST · строки 14–19

```
16 Вызывает FDataflowVolumeImpl::SetGrid(InIntGrid, InGridName)
18 Записывает в IntGrid значение InIntGrid
```

<a id="sym-136428"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.cpp, строка 23 · function

```
openvdb::Int32Grid::Ptr UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetGrid() const
```

AST · строки 23–26

```
25 Возвращает IntGrid
```

<a id="sym-136429"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetGridType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.cpp, строка 30 · function

```
FString UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetGridType() const
```

AST · строки 30–39

```
32 Если (IntGrid)
34   Объявляет — std::string GridType = IntGrid->gridType();
35   Возвращает FString(GridType.c_str())
38 Возвращает {}
```

<a id="sym-136430"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.cpp, строка 43 · function

```
FString UE::DataflowVolume::Private::FDataflowIntVolumeImpl::VolumeInfo() const
```

AST · строки 43–59

```
45 Объявляет — FString BaseString = FDataflowVolumeImpl::VolumeInfo();
47 Объявляет — FString OutputStr;
48 Вызывает OutputStr.Appendf(TEXT("\n----------------------------------------\n"))
49 Обновляет OutputStr операцией += с BaseString
51 Объявляет — FString GridType = this->GetGridType();
53 Вызывает OutputStr.Appendf(TEXT("Type: %s\n"), *GridType)
56 Вызывает OutputStr.Appendf(TEXT("----------------------------------------\n"))
58 Возвращает OutputStr
```

<a id="sym-136431"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.cpp, строка 63 · function

```
void UE::DataflowVolume::Private::FDataflowIntVolumeImpl::VolumeSample(const TArray<FVector> & InPoints,TArray<int32> & OutValues) const
```

AST · строки 63–84

```
65 Объявляет — using namespace openvdb;
67 Если (this->IntGrid->empty())
69   Завершает вызов без значения
72 Объявляет — openvdb::Int32Grid::ConstAccessor Accessor = this->IntGrid->getConstAccessor();
74 Объявляет — openvdb::tools::GridSampler<openvdb::Int32Grid::ConstAccessor, openvdb::tools::BoxSampler> fastSampler(Accessor, this->IntGrid->transform());
77 Объявляет — int32 Idx = 0;
78 Перебор — for (const FVector& Point : InPoints)
80   Записывает в OutValues[Idx++] значение fastSampler.wsSample(openvdb::Vec3R(Point.X, Point.Y, Point.Z))
83 Завершает вызов без значения
```

<a id="sym-136432"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.cpp, строка 88 · function

```
void UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly) const
```

AST · строки 88–94

```
90 Если (IntGrid)
92   Вызывает UE::DataflowVolumeUtils::GetActiveVoxels<openvdb::Int32Grid>(IntGrid, InIsovalue, OutActiveVoxels, bInteriorMaskOnly)
```

<a id="sym-136433"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.cpp, строка 98 · function

```
FBox UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetVolumeBoundingBox() const
```

Возвращает результат this->GetActiveVoxelBoundingBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает this->GetActiveVoxelBoundingBox()
```

<a id="sym-136434"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.cpp, строка 105 · function

```
bool UE::DataflowVolume::Private::FDataflowIntVolumeImpl::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

AST · строки 105–150

```
107 Если (InVolumeTexture == nullptr)
109   Возвращает false
112 Объявляет — const EPixelFormat PixelFormat = EPixelFormat::PF_R16F;
114 Если (!IntGrid->empty())
116   Объявляет — openvdb::Coord ActiveVoxelDim = IntGrid->evalActiveVoxelDim();
117   Объявляет — openvdb::CoordBBox Bbox = IntGrid->evalActiveVoxelBoundingBox();
118   Объявляет — const int32 XMin = Bbox.min().x();
119   Объявляет — const int32 YMin = Bbox.min().y();
120   Объявляет — const int32 ZMin = Bbox.min().z();
122   Объявляет — openvdb::Int32Grid::Accessor Accessor = IntGrid->getAccessor();
124   Объявляет — auto QueryVoxel = [&Accessor, &XMin, &YMin, &ZMin](int32 PosX, int32 PosY, int32 PosZ, void* Value) { openvdb::Coord Coord(PosX + XMin, PosY + YMin, PosZ + ZMin); FFloat16* const Voxel = static_cast<FFloat16*>(Value); if (Accessor.isValueOn(Coord)) { Voxel[0].Set(Accessor.getValue(Coord)); } else { Voxel[0].Set(0.f); } };
139   Объявляет — const bool bSuccess = InVolumeTexture->UpdateSourceFromFunction(QueryVoxel, ActiveVoxelDim[0], ActiveVoxelDim[1], ActiveVoxelDim[2], TSF_R16F);
141   Если (!bSuccess)
143     Возвращает false
146   Возвращает true
149 Возвращает false
```

<a id="sym-136435"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::CreateVolumeTexture::__anond98108f50102

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.cpp, строка 125 · function

```
UE::DataflowVolume::Private::FDataflowIntVolumeImpl::CreateVolumeTexture::__anond98108f50102(int32 PosX, int32 PosY, int32 PosZ, void* Value)
```

Лямбда AST · строки 125–137

```
124 Захват лямбды — [&Accessor, &XMin, &YMin, &ZMin]
126 Объявляет — openvdb::Coord Coord(PosX + XMin, PosY + YMin, PosZ + ZMin);
127 Объявляет — FFloat16* const Voxel = static_cast<FFloat16*>(Value);
129 Если (Accessor.isValueOn(Coord))
131   Вызывает Voxel[0].Set(Accessor.getValue(Coord))
133 Иначе
135   Вызывает Voxel[0].Set(0.f)
```

<a id="sym-136436"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.h, строка 21 · prototype

```
FString UE::DataflowVolume::Private::FDataflowIntVolumeImpl::VolumeInfo() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136430)

Комментарий исходника

```
Virtual functions
```

<a id="sym-136437"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.h, строка 22 · prototype

```
void UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly=false) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136432)

<a id="sym-136438"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.h, строка 23 · prototype

```
FBox UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetVolumeBoundingBox() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136433)

<a id="sym-136439"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.h, строка 24 · prototype

```
bool UE::DataflowVolume::Private::FDataflowIntVolumeImpl::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136434)

<a id="sym-136440"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.h, строка 26 · prototype

```
openvdb::Int32Grid::Ptr UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetGrid() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136428)

<a id="sym-136441"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::SetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.h, строка 28 · prototype

```
void UE::DataflowVolume::Private::FDataflowIntVolumeImpl::SetGrid(const openvdb::Int32Grid::Ptr & InIntGrid,const FString & InGridName="")
```

[Разбор связанной реализации](symbols-0137.md#sym-136427)

<a id="sym-136442"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetGridType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.h, строка 30 · prototype

```
FString UE::DataflowVolume::Private::FDataflowIntVolumeImpl::GetGridType() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136429)

<a id="sym-136443"></a>

## UE::DataflowVolume::Private::FDataflowIntVolumeImpl::VolumeSample

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowIntVolumeImpl.h, строка 32 · prototype

```
void UE::DataflowVolume::Private::FDataflowIntVolumeImpl::VolumeSample(const TArray<FVector> & InPoints,TArray<int32> & OutValues) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136431)

<a id="sym-136444"></a>

## FDataflowVolume::FDataflowVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolume.cpp, строка 10 · function

```
FDataflowVolume::FDataflowVolume(TSharedPtr<UE::DataflowVolume::Private::FDataflowVolumeImpl> InVolume,const FName InType)
```

AST · строки 10–13

```
11 Инициализирует — : Volume(InVolume) , Type(InType)
13 Пустое тело функции.
```

<a id="sym-136445"></a>

## FDataflowVolume::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolume.cpp, строка 17 · function

```
FString FDataflowVolume::VolumeInfo() const
```

AST · строки 17–25

```
19 Если (Volume)
21   Возвращает Volume->VolumeInfo()
24 Возвращает {}
```

<a id="sym-136446"></a>

## FDataflowVolume::GetNumActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolume.cpp, строка 29 · function

```
int32 FDataflowVolume::GetNumActiveVoxels(const float InIsovalue,bool bInteriorMaskOnly) const
```

AST · строки 29–40

```
31 Если (Volume)
33   Объявляет — TArray<FBox> OutActiveVoxels;
34   Вызывает Volume->GetActiveVoxels(InIsovalue, OutActiveVoxels, bInteriorMaskOnly)
36   Возвращает OutActiveVoxels.Num()
39 Возвращает 0
```

<a id="sym-136447"></a>

## FDataflowVolume::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolume.cpp, строка 44 · function

```
void FDataflowVolume::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly) const
```

AST · строки 44–50

```
46 Если (Volume)
48   Вызывает Volume->GetActiveVoxels(InIsovalue, OutActiveVoxels, bInteriorMaskOnly)
```

<a id="sym-136448"></a>

## FDataflowVolume::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolume.cpp, строка 54 · function

```
FBox FDataflowVolume::GetVolumeBoundingBox() const
```

AST · строки 54–62

```
56 Если (Volume)
58   Возвращает Volume->GetVolumeBoundingBox()
61 Возвращает {}
```

<a id="sym-136449"></a>

## FDataflowVolume::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolume.cpp, строка 66 · function

```
bool FDataflowVolume::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

AST · строки 66–74

```
68 Если (Volume)
70   Возвращает Volume->CreateVolumeTexture(InVolumeTexture)
73 Возвращает false
```

<a id="sym-136450"></a>

## FillWithSpheres

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeAlgo.h, строка 37 · function

```
void FillWithSpheres(const GridT & grid,std::vector<openvdb::Vec4s> & spheres,const openvdb::Vec2i & sphereCount,bool overlapping,float minRadius,float maxRadius,float isovalue,int instanceCount,int32 InRandomSeed,EDataflowVolumeScatterType InScatterType,float InSpread,float InMinNumberOfPointsPerVoxel,float InMaxNumberOfPointsPerVoxel,InterrupterT * interrupter=nullptr)
```

AST с фрагментами · строки 37–259

```
53 Вызывает spheres.clear()
55 Если (grid.empty())
55   Завершает вызов без значения
57 Объявляет — const int minSphereCount = sphereCount[0], maxSphereCount = sphereCount[1];
60 Если ((minSphereCount > maxSphereCount) || (maxSphereCount < 1))
61   Вызывает OPENVDB_LOG_WARN("fillWithSpheres: minimum sphere count (" << minSphereCount << ") exceeds maximum count (" << maxSphereCount << ")")
63   Завершает вызов без значения
65 Вызывает spheres.reserve(maxSphereCount)
67 Объявляет — auto gridPtr = grid.copy();
69 Если (gridPtr->getGridClass() == openvdb::GRID_LEVEL_SET)
75   Записывает в isovalue значение std::min(isovalue, static_cast<float>(gridPtr->background() - openvdb::math::Tolerance<float>::value()))
78 Иначе
78   Если (gridPtr->getGridClass() == openvdb::GRID_FOG_VOLUME)
82     Записывает в isovalue значение openvdb::math::Clamp(isovalue, openvdb::math::Tolerance<float>::value(), 1.f)
87 Объявляет — auto numVoxels = gridPtr->activeVoxelCount();
88 Если (numVoxels < 10000)
89   Объявляет — const auto scale = 1.0 / openvdb::math::Cbrt(2.0 * 10000.0 / double(numVoxels));
90   Объявляет — auto scaledXform = gridPtr->transform().copy();
91   Вызывает scaledXform->preScale(scale)
93   Объявляет — auto newGridPtr = openvdb::tools::levelSetRebuild(*gridPtr, isovalue, openvdb::LEVEL_SET_HALF_WIDTH, openvdb::LEVEL_SET_HALF_WIDTH, scaledXform.get(), interrupter);
96   Объявляет — const auto newNumVoxels = newGridPtr->activeVoxelCount();
97   Если (newNumVoxels > numVoxels)
98     Вызывает OPENVDB_LOG_DEBUG_RUNTIME("fillWithSpheres: resampled input grid from " << numVoxels << " voxel" << (numVoxels == 1 ? "" : "s") << " to " << newNumVoxels << " voxel" << (newNumVoxels == 1 ? "" : "s"))
101     Записывает в gridPtr значение newGridPtr
102     Записывает в numVoxels значение newNumVoxels
106 Объявляет — const bool addNarrowBandPoints = (numVoxels < 10000);
107 Объявляет — int instances = std::max(instanceCount, maxSphereCount);
109 Операция — using TreeT = typename GridT::TreeType;
110 Операция — using BoolTreeT = typename TreeT::template ValueConverter<bool>::Type;
111 Операция — using Int16TreeT = typename TreeT::template ValueConverter<openvdb::Int16>::Type;
113 Операция — using RandGen = std::mersenne_twister_engine<uint32_t, 32, 351, 175, 19, 0xccab8ee7, 11, 0xffffffff, 7, 0x31b6ab00, 15, 0xffe50000, 17, 1812433253>;
115 Объявляет — RandGen mtRand(InRandomSeed);
117 Объявляет — const TreeT& tree = gridPtr->tree();
118 Объявляет — openvdb::math::Transform transform = gridPtr->transform();
120 Объявляет — std::vector<openvdb::Vec3R> instancePoints;
123 Объявляет — typename openvdb::Grid<BoolTreeT>::Ptr interiorMaskPtr;
124 Если (gridPtr->getGridClass() == openvdb::GRID_LEVEL_SET)
125   Записывает в interiorMaskPtr значение openvdb::tools::sdfInteriorMask(*gridPtr, isovalue)
127 Иначе
129   Записывает в interiorMaskPtr значение typename openvdb::Grid<BoolTreeT>::Ptr(openvdb::Grid<BoolTreeT>::create(false))
130   Вызывает interiorMaskPtr->setTransform(transform.copy())
131   Вызывает interiorMaskPtr->tree().topologyUnion(tree)
134 Если (interrupter && interrupter->wasInterrupted())
134   Завершает вызов без значения
139 Если (!addNarrowBandPoints || (minSphereCount <= 0))
140   Вызывает openvdb::tools::erodeActiveValues(interiorMaskPtr->tree(), 1, openvdb::tools::NN_FACE, openvdb::tools::IGNORE_TILES)
141   Вызывает openvdb::tools::pruneInactive(interiorMaskPtr->tree())
143 Иначе
144   Объявляет — auto& maskTree = interiorMaskPtr->tree();
145   Объявляет — auto copyOfTree = openvdb::StaticPtrCast<BoolTreeT>(maskTree.copy());
146   Вызывает openvdb::tools::erodeActiveValues(maskTree, 1, openvdb::tools::NN_FACE, openvdb::tools::IGNORE_TILES)
147   Вызывает openvdb::tools::pruneInactive(maskTree)
148   Если (maskTree.empty())
148     Вызывает interiorMaskPtr->setTree(copyOfTree)
152 Вызывает instancePoints.reserve(instances)
153 Объявляет — openvdb::tools::v2s_internal::PointAccessor ptnAcc(instancePoints);
155 Объявляет — const auto scatterCount = openvdb::Index64(addNarrowBandPoints ? (instances / 2) : instances);
157 Объявляет — FRandomStream RandStream(InRandomSeed);
158 Объявляет — float NumPointsPerVoxel = InMinNumberOfPointsPerVoxel;
159 Если (InMaxNumberOfPointsPerVoxel > InMinNumberOfPointsPerVoxel)
161   Записывает в NumPointsPerVoxel значение RandStream.FRandRange(InMinNumberOfPointsPerVoxel, InMaxNumberOfPointsPerVoxel)
164 Если (InScatterType == EDataflowVolumeScatterType::Uniform)
166   Объявляет — openvdb::tools::UniformPointScatter<openvdb::tools::v2s_internal::PointAccessor, RandGen, InterrupterT> UniformScatter( ptnAcc, scatterCount, mtRand, double(InSpread), interrupter);
168   Вызывает UniformScatter(*interiorMaskPtr)
170 Иначе
170   Если (InScatterType == EDataflowVolumeScatterType::DenseUniform)
172     Объявляет — openvdb::tools::DenseUniformPointScatter<openvdb::tools::v2s_internal::PointAccessor, RandGen, InterrupterT> DenseUniformScatter( ptnAcc, NumPointsPerVoxel, mtRand, double(InSpread), interrupter);
174     Вызывает DenseUniformScatter(*interiorMaskPtr)
176   Иначе
176     Если (InScatterType == EDataflowVolumeScatterType::NonUniform)
178       Объявляет — openvdb::tools::NonUniformPointScatter<openvdb::tools::v2s_internal::PointAccessor, RandGen, InterrupterT> NonUniformScatter( ptnAcc, NumPointsPerVoxel, mtRand, double(InSpread), interrupter);
180       Вызывает NonUniformScatter(*interiorMaskPtr)
184 Если (interrupter && interrupter->wasInterrupted())
184   Завершает вызов без значения
186 Объявляет — auto csp = openvdb::tools::ClosestSurfacePoint<GridT>::create(*gridPtr, isovalue, interrupter);
187 Если (!csp)
187   Завершает вызов без значения
190 Если (instancePoints.size() < size_t(instances))
191   Объявляет — const Int16TreeT& signTree = csp->signTree();
192   Цикл — for (auto leafIt = signTree.cbeginLeaf(); leafIt; ++leafIt)
193     Цикл — for (auto it = leafIt->cbeginValueOn(); it; ++it)
194       Объявляет — const int flags = int(it.getValue());
195       Если (!(openvdb::tools::volume_to_mesh_internal::EDGES & flags) && (openvdb::tools::volume_to_mesh_internal::INSIDE & flags))
198         Вызывает instancePoints.push_back(transform.indexToWorld(it.getCoord()))
200       Если (instancePoints.size() == size_t(instances))
200         Выходит из ближайшего цикла или switch — break;
202     Если (instancePoints.size() == size_t(instances))
202       Выходит из ближайшего цикла или switch — break;
206 Если (interrupter && interrupter->wasInterrupted())
206   Завершает вызов без значения
210 Объявляет — std::vector<float> instanceRadius;
211 Если (!csp->search(instancePoints, instanceRadius))
211   Завершает вызов без значения
213 Записывает в minRadius значение float(minRadius * transform.voxelSize()[0])
214 Записывает в maxRadius значение float(maxRadius * transform.voxelSize()[0])
216 Объявляет — float largestRadius = 0.0;
217 Объявляет — int largestRadiusIdx = 0;
218 Цикл — for (size_t n = 0, N = instancePoints.size(); n < N; ++n)
220   Если (instanceRadius[n] > maxRadius)
222     Записывает в instanceRadius[n] значение maxRadius
225   Если (instanceRadius[n] > largestRadius)
227     Записывает в largestRadius значение instanceRadius[n]
228     Записывает в largestRadiusIdx значение int(n)
232 Объявляет — std::vector<unsigned char> instanceMask(instancePoints.size(), 0);
235 Цикл — for (size_t s = 0, S = std::min(size_t(maxSphereCount), instancePoints.size()); s < S; ++s)
237   Если (interrupter && interrupter->wasInterrupted())
237     Завершает вызов без значения
239   Записывает в largestRadius значение std::min(maxRadius, largestRadius)
241   Если ((int(s) >= minSphereCount) && (largestRadius < minRadius))
241     Выходит из ближайшего цикла или switch — break;
243   Объявляет — const openvdb::Vec4s sphere( float(instancePoints[largestRadiusIdx].x()), float(instancePoints[largestRadiusIdx].y()), float(instancePoints[largestRadiusIdx].z()), largestRadius);
249   Вызывает spheres.push_back(sphere)
250   Записывает в instanceMask[largestRadiusIdx] значение 1
252   Объявляет — openvdb::tools::v2s_internal::UpdatePoints op( sphere, instancePoints, instanceRadius, instanceMask, overlapping);
254   Вызывает op.run()
256   Записывает в largestRadius значение op.radius()
257   Записывает в largestRadiusIdx значение op.index()
```

<a id="sym-136451"></a>

## DataflowVolumeToSpheres::Private::ToVector

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeAlgo.h, строка 265 · function

```
FVector DataflowVolumeToSpheres::Private::ToVector(const openvdb::Vec3R & InPoint)
```

AST · строки 265–268

```
267 Возвращает FVector(InPoint.x(), InPoint.y(), InPoint.z())
```

<a id="sym-136452"></a>

## DataflowVolumeToSpheres::Private::ToPoint

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeAlgo.h, строка 270 · function

```
openvdb::Vec3R DataflowVolumeToSpheres::Private::ToPoint(const FVector & InVector)
```

Возвращает результат openvdb::Vec3R с аргументами InVector.X, InVector.Y, InVector.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает openvdb::Vec3R(InVector.X, InVector.Y, InVector.Z)
```

<a id="sym-136453"></a>

## DataflowVolumeToSpheres::Private::IsSphereContainedInSphere

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeAlgo.h, строка 275 · function

```
bool DataflowVolumeToSpheres::Private::IsSphereContainedInSphere(const FVector & InCenterA,const FVector & InCenterB,const float InRadiusA,const float InRadiusB)
```

AST · строки 275–291

```
280 Если (InRadiusA > InRadiusB)
282   Объявляет — float Distance = (InCenterA - InCenterB).Length();
284   Если (Distance <= (InRadiusA - InRadiusB))
286     Возвращает true
290 Возвращает false
```

<a id="sym-136454"></a>

## DataflowVolumeToSpheres::Private::ComputeDisplacement

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeAlgo.h, строка 293 · function

```
void DataflowVolumeToSpheres::Private::ComputeDisplacement(const FVector & InCenterA,const FVector & InCenterB,const float InRadiusA,const float InRadiusB,const float InStepScalar,FVector & OutDisplacementA,FVector & OutDisplacementB)
```

AST · строки 293–319

```
301 Вызывает OutDisplacementA.Set(0.f, 0.f, 0.f)
302 Вызывает OutDisplacementB.Set(0.f, 0.f, 0.f)
304 Объявляет — FVector Diff = InCenterB - InCenterA;
305 Объявляет — float Distance = Diff.Length();
307 Если (Distance > UE_SMALL_NUMBER)
309   Если (Distance <= (InRadiusA + InRadiusB) && InRadiusA > UE_SMALL_NUMBER && InRadiusB > UE_SMALL_NUMBER)
311     Объявляет — float Delta = InRadiusA + InRadiusB - Distance;
313     Вызывает Diff.Normalize()
315     Записывает в OutDisplacementA значение -Diff * InStepScalar * Delta * InRadiusB / (InRadiusA + InRadiusB)
316     Записывает в OutDisplacementB значение Diff * InStepScalar * Delta * InRadiusA / (InRadiusA + InRadiusB)
```

<a id="sym-136455"></a>

## DataflowVolumeToSpheres::Private::ComputeDisplacementAgainsSurface

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeAlgo.h, строка 321 · function

```
bool DataflowVolumeToSpheres::Private::ComputeDisplacementAgainsSurface(const FVector & InCenter,const float InRadius,const float InDistanceThreshold,const auto & InCsp,const openvdb::FloatGrid::ConstAccessor & InAccessor,const auto & InTransform,FVector & OutDisplacement)
```

AST · строки 321–381

```
329 Вызывает OutDisplacement.Set(0.f, 0.f, 0.f)
332 Объявляет — std::vector<openvdb::Vec3R> Points;
334 Вызывает Points.push_back(DataflowVolumeToSpheres::Private::ToPoint(InCenter))
336 Объявляет — std::vector<float> Distances;
338 Если (!InCsp->searchAndReplace(Points, Distances))
340   Возвращает false
343 Объявляет — FVector ClosestPoint = ToVector(Points[0]);
346 Объявляет — openvdb::tools::GridSampler<openvdb::FloatGrid::ConstAccessor, openvdb::tools::BoxSampler> fastSampler(InAccessor, InTransform);
349 Объявляет — float Phi = fastSampler.wsSample(DataflowVolumeToSpheres::Private::ToPoint(InCenter));
351 Объявляет — FVector Gradient = ClosestPoint - InCenter;
354 Если (Gradient.Length() < UE_SMALL_NUMBER)
356   Возвращает true
360 Если (Phi < 0.f)
362   Если (Gradient.Length() < InRadius && Gradient.Length() > UE_SMALL_NUMBER)
364     Объявляет — float Delta = InRadius - Gradient.Length();
365     Если (Delta > InDistanceThreshold)
367       Вызывает Gradient.Normalize()
368       Записывает в OutDisplacement значение -Gradient * (Delta - InDistanceThreshold)
372 Иначе
374   Объявляет — float Delta = Gradient.Length() + InRadius - InDistanceThreshold;
376   Вызывает Gradient.Normalize()
377   Записывает в OutDisplacement значение Gradient * Delta
380 Возвращает true
```

<a id="sym-136456"></a>

## VolumeToSpheresWithRelaxationProc

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeAlgo.h, строка 385 · function

```
void VolumeToSpheresWithRelaxationProc(const GridT & InGrid,std::vector<openvdb::Vec4s> & OutSpheres,int32 InPointCount,const int32 InScatterRandomSeed,const float InMinRadius,const float InMaxRadius,const int32 InRandomSeed,float InIsovalue,float InSpread,bool InRemoveSpheres,bool InApplyRelaxation,int32 InSteps,float InStepScalar,bool InCorrectAgainstSurface,float InDistanceThreshold,InterrupterT * InInterrupter=nullptr)
```

AST с фрагментами · строки 385–650

```
403 Вызывает OutSpheres.clear()
405 Если (InGrid.empty())
405   Завершает вызов без значения
407 Объявляет — auto gridPtr = InGrid.copy();
409 Если (gridPtr->getGridClass() == openvdb::GRID_LEVEL_SET)
415   Записывает в InIsovalue значение std::min(InIsovalue, static_cast<float>(gridPtr->background() - openvdb::math::Tolerance<float>::value()))
418 Иначе
418   Если (gridPtr->getGridClass() == openvdb::GRID_FOG_VOLUME)
422     Записывает в InIsovalue значение openvdb::math::Clamp(InIsovalue, openvdb::math::Tolerance<float>::value(), 1.f)
427 Объявляет — auto numVoxels = gridPtr->activeVoxelCount();
429 Если (!numVoxels)
429   Завершает вызов без значения
431 Если (numVoxels < 10000)
432   Объявляет — const auto scale = 1.0 / openvdb::math::Cbrt(2.0 * 10000.0 / double(numVoxels));
433   Объявляет — auto scaledXform = gridPtr->transform().copy();
434   Вызывает scaledXform->preScale(scale)
436   Объявляет — auto newGridPtr = openvdb::tools::levelSetRebuild(*gridPtr, InIsovalue, openvdb::LEVEL_SET_HALF_WIDTH, openvdb::LEVEL_SET_HALF_WIDTH, scaledXform.get(), InInterrupter);
439   Объявляет — const auto newNumVoxels = newGridPtr->activeVoxelCount();
440   Если (newNumVoxels > numVoxels)
441     Вызывает OPENVDB_LOG_DEBUG_RUNTIME("fillWithSpheres: resampled input grid from " << numVoxels << " voxel" << (numVoxels == 1 ? "" : "s") << " to " << newNumVoxels << " voxel" << (newNumVoxels == 1 ? "" : "s"))
444     Записывает в gridPtr значение newGridPtr
445     Записывает в numVoxels значение newNumVoxels
449 Объявляет — const bool addNarrowBandPoints = (numVoxels < 10000);
450 Объявляет — int instances = InPointCount;
452 Операция — using TreeT = typename GridT::TreeType;
453 Операция — using BoolTreeT = typename TreeT::template ValueConverter<bool>::Type;
454 Операция — using Int16TreeT = typename TreeT::template ValueConverter<openvdb::Int16>::Type;
456 Операция — using RandGen = std::mersenne_twister_engine<uint32_t, 32, 351, 175, 19, 0xccab8ee7, 11, 0xffffffff, 7, 0x31b6ab00, 15, 0xffe50000, 17, 1812433253>;
458 Объявляет — RandGen mtRand(InScatterRandomSeed);
460 Объявляет — const TreeT& tree = gridPtr->tree();
461 Объявляет — openvdb::math::Transform transform = gridPtr->transform();
463 Объявляет — std::vector<openvdb::Vec3R> instancePoints;
466 Объявляет — typename openvdb::Grid<BoolTreeT>::Ptr interiorMaskPtr;
467 Если (gridPtr->getGridClass() == openvdb::GRID_LEVEL_SET)
468   Записывает в interiorMaskPtr значение openvdb::tools::sdfInteriorMask(*gridPtr, InIsovalue)
470 Иначе
472   Записывает в interiorMaskPtr значение typename openvdb::Grid<BoolTreeT>::Ptr(openvdb::Grid<BoolTreeT>::create(false))
473   Вызывает interiorMaskPtr->setTransform(transform.copy())
474   Вызывает interiorMaskPtr->tree().topologyUnion(tree)
477 Если (InInterrupter && InInterrupter->wasInterrupted())
477   Завершает вызов без значения
482 Если (!addNarrowBandPoints)
483   Вызывает openvdb::tools::erodeActiveValues(interiorMaskPtr->tree(), 1, openvdb::tools::NN_FACE, openvdb::tools::IGNORE_TILES)
484   Вызывает openvdb::tools::pruneInactive(interiorMaskPtr->tree())
486 Иначе
487   Объявляет — auto& maskTree = interiorMaskPtr->tree();
488   Объявляет — auto copyOfTree = openvdb::StaticPtrCast<BoolTreeT>(maskTree.copy());
489   Вызывает openvdb::tools::erodeActiveValues(maskTree, 1, openvdb::tools::NN_FACE, openvdb::tools::IGNORE_TILES)
490   Вызывает openvdb::tools::pruneInactive(maskTree)
491   Если (maskTree.empty())
491     Вызывает interiorMaskPtr->setTree(copyOfTree)
495 Вызывает instancePoints.reserve(instances)
496 Объявляет — openvdb::tools::v2s_internal::PointAccessor ptnAcc(instancePoints);
498 Объявляет — const auto scatterCount = openvdb::Index64(InPointCount);
500 Объявляет — openvdb::tools::UniformPointScatter<openvdb::tools::v2s_internal::PointAccessor, RandGen, InterrupterT> UniformScatter( ptnAcc, scatterCount, mtRand, double(InSpread), InInterrupter);
502 Вызывает UniformScatter(*interiorMaskPtr)
504 Записывает в InPointCount значение UniformScatter.getPointCount()
507 Если (InInterrupter && InInterrupter->wasInterrupted())
507   Завершает вызов без значения
510 Объявляет — TArray<float> InstanceRadius;
511 Вызывает InstanceRadius.SetNumUninitialized(InPointCount)
513 Объявляет — FRandomStream RandStream(InRandomSeed);
515 Цикл — for (int32 Idx = 0; Idx < InPointCount; ++Idx)
517   Записывает в InstanceRadius[Idx] значение RandStream.FRandRange(InMinRadius, InMaxRadius)
521 Объявляет — TArray<bool> ValidSphere;
522 Вызывает ValidSphere.Init(true, InPointCount)
524 Если (InRemoveSpheres)
526   Цикл — for (int32 Idx = 0; Idx < InPointCount; ++Idx)
528     Если (!ValidSphere[Idx])
528       Переходит к следующей итерации — continue;
530     Цикл — for (int32 IdxOther = Idx + 1; IdxOther < InPointCount; ++IdxOther)
532       Если (!ValidSphere[IdxOther])
532         Переходит к следующей итерации — continue;
534       Если (DataflowVolumeToSpheres::Private::IsSphereContainedInSphere(DataflowVolumeToSpheres::Private::ToVector(instancePoints[Idx]), DataflowVolumeToSpheres::Private::ToVector(instancePoints[IdxOther]), InstanceRadius[Idx], InstanceRadius[IdxOther]))
539         Записывает в ValidSphere[IdxOther] значение false
546 Если (InApplyRelaxation)
549   Объявляет — auto csp = openvdb::tools::ClosestSurfacePoint<GridT>::create(*gridPtr, InIsovalue, InInterrupter);
550   Если (!csp)
550     Завершает вызов без значения
553   Объявляет — openvdb::FloatGrid::ConstAccessor Accessor = gridPtr->getConstAccessor();
555   Цикл — for (int32 Idx_Step = 0; Idx_Step < InSteps; ++Idx_Step)
557     Цикл — for (int32 Idx = 0; Idx < InPointCount; ++Idx)
559       Если (!ValidSphere[Idx])
559         Переходит к следующей итерации — continue;
561       Цикл — for (int32 IdxOther = Idx + 1; IdxOther < InPointCount; ++IdxOther)
563         Если (!ValidSphere[IdxOther])
563           Переходит к следующей итерации — continue;
566         Объявляет — FVector DisplacementA, DisplacementB;
568         Вызывает DataflowVolumeToSpheres::Private::ComputeDisplacement(DataflowVolumeToSpheres::Private::ToVector(instancePoints[Idx]), DataflowVolumeToSpheres::Private::ToVector(instancePoints[IdxOther]), InstanceRadius[Idx], InstanceRadius[IdxOther], InStepScalar, DisplacementA, DisplacementB)
577         Обновляет instancePoints[Idx].x() операцией += с DisplacementA.X
578         Обновляет instancePoints[Idx].y() операцией += с DisplacementA.Y
579         Обновляет instancePoints[Idx].z() операцией += с DisplacementA.Z
581         Обновляет instancePoints[IdxOther].x() операцией += с DisplacementB.X
582         Обновляет instancePoints[IdxOther].y() операцией += с DisplacementB.Y
583         Обновляет instancePoints[IdxOther].z() операцией += с DisplacementB.Z
585         Если (InCorrectAgainstSurface)
588           Объявляет — FVector Displacement;
590           Если (DataflowVolumeToSpheres::Private::ComputeDisplacementAgainsSurface(DataflowVolumeToSpheres::Private::ToVector(instancePoints[Idx]), InstanceRadius[Idx], InDistanceThreshold, csp, Accessor, gridPtr->transform(), Displacement))
599             Обновляет instancePoints[Idx].x() операцией += с Displacement.X
600             Обновляет instancePoints[Idx].y() операцией += с Displacement.Y
601             Обновляет instancePoints[Idx].z() операцией += с Displacement.Z
604           Если (DataflowVolumeToSpheres::Private::ComputeDisplacementAgainsSurface(DataflowVolumeToSpheres::Private::ToVector(instancePoints[IdxOther]), InstanceRadius[IdxOther], InDistanceThreshold, csp, Accessor, gridPtr->transform(), Displacement))
614             Обновляет instancePoints[IdxOther].x() операцией += с Displacement.X
615             Обновляет instancePoints[IdxOther].y() операцией += с Displacement.Y
616             Обновляет instancePoints[IdxOther].z() операцией += с Displacement.Z
625 Объявляет — int32 NumValidSpheres = 0;
627 Цикл — for (int32 Idx = 0; Idx < InPointCount; ++Idx)
629   Если (ValidSphere[Idx])
631     Операция — NumValidSpheres++
635 Вызывает OutSpheres.reserve(NumValidSpheres)
637 Цикл — for (int32 Idx = 0; Idx < InPointCount; ++Idx)
639   Если (ValidSphere[Idx])
641     Объявляет — const openvdb::Vec4s sphere( float(instancePoints[Idx].x()), float(instancePoints[Idx].y()), float(instancePoints[Idx].z()), InstanceRadius[Idx]);
647     Вызывает OutSpheres.push_back(sphere)
```

<a id="sym-136457"></a>

## UE::Dataflow::RegisterVolumeAnyTypes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeAnyType.cpp, строка 8 · function

```
void UE::Dataflow::RegisterVolumeAnyTypes()
```

Передаёт управление UE_DATAFLOW_REGISTER_ANYTYPE с аргументами FDataflowVolumeTypes. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowVolumeTypes)
```

<a id="sym-136458"></a>

## IDataflowVolumeCoreModule::StartupModule

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeCoreModule.cpp, строка 13 · function

```
void IDataflowVolumeCoreModule::StartupModule()
```

Передаёт управление openvdb::initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–17

```
16 Вызывает openvdb::initialize()
```

<a id="sym-136459"></a>

## IDataflowVolumeCoreModule::ShutdownModule

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeCoreModule.cpp, строка 20 · function

```
void IDataflowVolumeCoreModule::ShutdownModule()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-136460"></a>

## IDataflowVolumeCoreModule::StartupModule

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeCoreModule.h, строка 21 · prototype

```
void IDataflowVolumeCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0137.md#sym-136458)

<a id="sym-136461"></a>

## IDataflowVolumeCoreModule::ShutdownModule

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeCoreModule.h, строка 23 · prototype

```
void IDataflowVolumeCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0137.md#sym-136459)

<a id="sym-136462"></a>

## IDataflowVolumeCoreModule::SupportsDynamicReloading

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeCoreModule.h, строка 25 · function

```
bool IDataflowVolumeCoreModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-136463"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::IsGridEmpty

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.cpp, строка 12 · function

```
bool UE::DataflowVolume::Private::FDataflowVolumeImpl::IsGridEmpty() const
```

AST · строки 12–20

```
14 Если (BaseGrid)
16   Возвращает BaseGrid->empty()
19 Возвращает false
```

<a id="sym-136464"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.cpp, строка 22 · function

```
FVector UE::DataflowVolume::Private::FDataflowVolumeImpl::GetVoxelSize() const
```

AST · строки 22–31

```
24 Если (BaseGrid)
26   Объявляет — openvdb::Vec3d VoxelSize = BaseGrid->voxelSize();
27   Возвращает FVector(VoxelSize.x(), VoxelSize.y(), VoxelSize.z())
30 Возвращает FVector(0)
```

<a id="sym-136465"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetGridName

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.cpp, строка 33 · function

```
FString UE::DataflowVolume::Private::FDataflowVolumeImpl::GetGridName() const
```

AST · строки 33–42

```
35 Если (BaseGrid)
37   Объявляет — std::string GridName = BaseGrid->getName();
38   Возвращает FString(GridName.c_str())
41 Возвращает {}
```

<a id="sym-136466"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.cpp, строка 44 · function

```
int32 UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelCount() const
```

AST · строки 44–53

```
46 Если (BaseGrid)
48   Объявляет — openvdb::Index64 ActiveVoxelCount = BaseGrid->activeVoxelCount();
49   Возвращает (int32)ActiveVoxelCount
52 Возвращает 0
```

<a id="sym-136467"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelDim

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.cpp, строка 55 · function

```
FIntVector3 UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelDim() const
```

AST · строки 55–66

```
57 Если (BaseGrid)
59   Возвращает FIntVector3( BaseGrid->evalActiveVoxelDim().x(), BaseGrid->evalActiveVoxelDim().y(), BaseGrid->evalActiveVoxelDim().z())
65 Возвращает {}
```

<a id="sym-136468"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.cpp, строка 68 · function

```
FBox UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelBoundingBox() const
```

AST · строки 68–82

```
70 Если (BaseGrid)
72   Объявляет — openvdb::CoordBBox BBox = BaseGrid->evalActiveVoxelBoundingBox();
73   Объявляет — openvdb::BBoxd BBoxInWorldSpace = BaseGrid->transform().indexToWorld(BBox);
75   Объявляет — FVector Min(BBoxInWorldSpace.min().x(), BBoxInWorldSpace.min().y(), BBoxInWorldSpace.min().z());
76   Объявляет — FVector Max(BBoxInWorldSpace.max().x(), BBoxInWorldSpace.max().y(), BBoxInWorldSpace.max().z());
78   Возвращает FBox(Min, Max)
81 Возвращает {}
```

<a id="sym-136469"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetGridTransform

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.cpp, строка 84 · function

```
FTransform UE::DataflowVolume::Private::FDataflowVolumeImpl::GetGridTransform() const
```

AST · строки 84–106

```
86 Если (BaseGrid)
88   Объявляет — openvdb::math::Transform GridTransform = BaseGrid->transform();
89   Объявляет — openvdb::Mat4R xform = GridTransform.baseMap()->getAffineMap()->getMat4();
91   Объявляет — FMatrix Matrix = FMatrix::Identity;
93   Цикл — for (int32 IdxRow = 0; IdxRow < 4; ++IdxRow)
95     Цикл — for (int32 IdxCol = 0; IdxCol < 4; ++IdxCol)
97       Записывает в Matrix.M[IdxCol][IdxRow] значение xform[IdxCol][IdxRow]
101   Объявляет — FTransform Transform(Matrix);
102   Возвращает Transform
105 Возвращает {}
```

<a id="sym-136470"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.cpp, строка 108 · function

```
FString UE::DataflowVolume::Private::FDataflowVolumeImpl::VolumeInfo() const
```

AST · строки 108–130

```
110 Объявляет — FString GridName = this->GetGridName();
111 Объявляет — FIntVector3 GridDimensions = this->GetActiveVoxelDim();
112 Объявляет — int32 ActiveVoxels = this->GetActiveVoxelCount();
113 Объявляет — FVector VoxelSize = this->GetVoxelSize();
114 Объявляет — FBox BoundingBox = this->GetActiveVoxelBoundingBox();
115 Объявляет — FTransform Transform = this->GetGridTransform();
117 Объявляет — FString OutputStr;
118 Вызывает OutputStr.Appendf(TEXT("Grid Name: %s\nDimensions: [%d,%d,%d]\nActive Voxels: %s\nVoxel Size: %.3f\nBounding Box: [%3.2f,%3.2f,%3.2f][%3.2f,%3.2f,%3.2f]\nTransform: %3.2f,%3.2f,%3.2f|%3.2f,%3.2f,%3.2f|%3.2f,%3.2f,%3.2f\n"), *GridName, GridDimensions.X, GridDimensions.Y, GridDimensions.Z, *FString::FormatAsNumber(ActiveVoxels), VoxelSize.X, BoundingBox.Min.X, BoundingBox.Min.Y, BoundingBox.Min.Z, BoundingBox.Max.X, BoundingBox.Max.Y, BoundingBox.Max.Z, Transform.GetTranslation().X, Transform.GetTranslation().Y, Transform.GetTranslation().Z, Transform.GetRotation().Euler().X, Transform.GetRotation().Euler().Y, Transform.GetRotation().Euler().Z, Transform.GetScale3D().X, Transform.GetScale3D().Y, Transform.GetScale3D().Z)
129 Возвращает OutputStr
```

<a id="sym-136471"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::SetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.cpp, строка 132 · function

```
void UE::DataflowVolume::Private::FDataflowVolumeImpl::SetGrid(const openvdb::GridBase::Ptr & InGrid,const FString & InGridName)
```

AST · строки 132–140

```
134 Записывает в BaseGrid значение InGrid
136 Объявляет — std::string GridNameString(TCHAR_TO_UTF8(*InGridName));
137 Вызывает BaseGrid->setName(GridNameString)
139 Вызывает BaseGrid->setCreator("UE5_Dataflow")
```

<a id="sym-136472"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::IsGridEmpty

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 22 · prototype

```
bool UE::DataflowVolume::Private::FDataflowVolumeImpl::IsGridEmpty() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136463)

<a id="sym-136473"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 24 · prototype

```
FVector UE::DataflowVolume::Private::FDataflowVolumeImpl::GetVoxelSize() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136464)

<a id="sym-136474"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetGridName

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 26 · prototype

```
FString UE::DataflowVolume::Private::FDataflowVolumeImpl::GetGridName() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136465)

<a id="sym-136475"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 28 · prototype

```
int32 UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelCount() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136466)

<a id="sym-136476"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 30 · prototype

```
void UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxels(const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly=false) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-136477"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetVolumeBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 32 · prototype

```
FBox UE::DataflowVolume::Private::FDataflowVolumeImpl::GetVolumeBoundingBox() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-136478"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelDim

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 34 · prototype

```
FIntVector3 UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelDim() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136467)

<a id="sym-136479"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 36 · prototype

```
FBox UE::DataflowVolume::Private::FDataflowVolumeImpl::GetActiveVoxelBoundingBox() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136468)

<a id="sym-136480"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::GetGridTransform

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 38 · prototype

```
FTransform UE::DataflowVolume::Private::FDataflowVolumeImpl::GetGridTransform() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136469)

<a id="sym-136481"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::VolumeInfo

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 40 · prototype

```
FString UE::DataflowVolume::Private::FDataflowVolumeImpl::VolumeInfo() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136470)

<a id="sym-136482"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::~FDataflowVolumeImpl

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 42 · function

```
UE::DataflowVolume::Private::FDataflowVolumeImpl::~FDataflowVolumeImpl()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-136483"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::CreateVolumeTexture

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 44 · prototype

```
bool UE::DataflowVolume::Private::FDataflowVolumeImpl::CreateVolumeTexture(UVolumeTexture * InVolumeTexture) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-136484"></a>

## UE::DataflowVolume::Private::FDataflowVolumeImpl::SetGrid

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeImpl.h, строка 47 · prototype

```
void UE::DataflowVolume::Private::FDataflowVolumeImpl::SetGrid(const openvdb::GridBase::Ptr & InGrid,const FString & InGridName)
```

[Разбор связанной реализации](symbols-0137.md#sym-136471)

<a id="sym-136485"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::FMeshDescriptionAdapter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 11 · function

```
UE::DataflowVolumeUtils::FMeshDescriptionAdapter::FMeshDescriptionAdapter(const FMeshDescription & InRawMesh,const openvdb::math::Transform & InTransform)
```

AST · строки 11–15

```
11 Инициализирует — : RawMesh(&InRawMesh), Transform(InTransform)
14 Вызывает InitializeCacheData()
```

<a id="sym-136486"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::FMeshDescriptionAdapter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 17 · function

```
UE::DataflowVolumeUtils::FMeshDescriptionAdapter::FMeshDescriptionAdapter(const FMeshDescriptionAdapter & other)
```

AST · строки 17–21

```
18 Инициализирует — : RawMesh(other.RawMesh), Transform(other.Transform)
20 Вызывает InitializeCacheData()
```

<a id="sym-136487"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::InitializeCacheData

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 23 · function

```
void UE::DataflowVolumeUtils::FMeshDescriptionAdapter::InitializeCacheData()
```

AST · строки 23–38

```
25 Записывает в VertexPositions значение RawMesh->GetVertexPositions()
26 Записывает в TriangleCount значение RawMesh->Triangles().Num()
28 Вызывает IndexBuffer.Reserve(TriangleCount * 3)
30 Перебор — for (const FTriangleID TriangleID : RawMesh->Triangles().GetElementIDs())
32   Вызывает IndexBuffer.Add(RawMesh->GetTriangleVertexInstance(TriangleID, 0))
33   Вызывает IndexBuffer.Add(RawMesh->GetTriangleVertexInstance(TriangleID, 1))
34   Вызывает IndexBuffer.Add(RawMesh->GetTriangleVertexInstance(TriangleID, 2))
```

<a id="sym-136488"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::polygonCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 40 · function

```
size_t UE::DataflowVolumeUtils::FMeshDescriptionAdapter::polygonCount() const
```

Возвращает результат size_t с аргументами TriangleCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает size_t(TriangleCount)
```

<a id="sym-136489"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::pointCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 45 · function

```
size_t UE::DataflowVolumeUtils::FMeshDescriptionAdapter::pointCount() const
```

AST · строки 45–48

```
47 Возвращает size_t(RawMesh->Vertices().Num())
```

<a id="sym-136490"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::getIndexSpacePoint

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 50 · function

```
void UE::DataflowVolumeUtils::FMeshDescriptionAdapter::getIndexSpacePoint(size_t FaceNumber,size_t CornerNumber,openvdb::Vec3d & pos) const
```

AST · строки 50–60

```
53 Объявляет — const FVertexInstanceID VertexInstanceID = IndexBuffer[FaceNumber * 3 + CornerNumber];
55 Объявляет — const FVertexID VertexID = RawMesh->GetVertexInstanceVertex(VertexInstanceID);
58 Объявляет — FVector3f Position = VertexPositions[VertexID];
59 Записывает в pos значение Transform.worldToIndex(openvdb::Vec3d(Position.X, Position.Y, Position.Z))
```

<a id="sym-136491"></a>

## UE::DataflowVolumeUtils::ResetStaticMeshDescription

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 62 · function

```
void UE::DataflowVolumeUtils::ResetStaticMeshDescription(FMeshDescription & MeshDecription)
```

AST · строки 62–67

```
64 Вызывает MeshDecription.Empty()
65 Объявляет — FStaticMeshAttributes Attributes(MeshDecription);
66 Вызывает Attributes.Register()
```

<a id="sym-136492"></a>

## UE::DataflowVolumeUtils::AOSMeshToRawMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 69 · function

```
void UE::DataflowVolumeUtils::AOSMeshToRawMesh(const FAOSMesh & AOSMesh,FMeshDescription & OutRawMesh)
```

AST · строки 69–158

```
72 Вызывает ResetStaticMeshDescription(OutRawMesh)
74 Объявляет — FStaticMeshAttributes Attributes(OutRawMesh);
75 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
76 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
77 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
78 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
79 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
80 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
81 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
82 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
84 Объявляет — const uint32 DstNumPositions = AOSMesh.GetNumVertexes();
85 Объявляет — const uint32 DstNumIndexes = AOSMesh.GetNumIndexes();
87 Если (VertexInstanceUVs.GetNumChannels() < 1)
89   Вызывает VertexInstanceUVs.SetNumChannels(1)
92 Объявляет — FPolygonGroupID PolygonGroupID = INDEX_NONE;
93 Если (OutRawMesh.PolygonGroups().Num() == 0)
95   Записывает в PolygonGroupID значение OutRawMesh.CreatePolygonGroup()
96   Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение FName(*FString::Printf(TEXT("ProxyLOD_Material_%d"), FMath::Rand()))
98 Иначе
100   Записывает в PolygonGroupID значение OutRawMesh.PolygonGroups().GetFirstValidID()
103 Вызывает checkSlow(DstNumIndexes % 3 == 0)
105 Объявляет — TMap<int32, FVertexID> VertexIDMap;
106 Вызывает VertexIDMap.Reserve(DstNumPositions)
108 Объявляет — const auto& AOSVertexes = AOSMesh.Vertexes;
109 Цикл — for (uint32 i = 0, I = DstNumPositions; i < I; ++i)
111   Объявляет — const FVector3f& Position = AOSVertexes[i].GetPos();
112   Объявляет — const FVertexID NewVertexID = OutRawMesh.CreateVertex();
113   Записывает в VertexPositions[NewVertexID] значение Position
114   Вызывает VertexIDMap.Add(i, NewVertexID)
117 Вызывает checkSlow(VertexPositions.GetNumElements() == DstNumPositions)
120 Объявляет — const uint32* AOSIndexes = AOSMesh.Indexes;
123 Объявляет — auto CreateTriangle = [&OutRawMesh, PolygonGroupID, &VertexInstanceNormals, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceColors, &VertexInstanceUVs, &EdgeHardnesses](const FVertexID TriangleIndex[3], const FVector3f Normals[3]) { TArray<FVertexInstanceID> VertexInstanceIDs; VertexInstanceIDs.SetNum(3); for (int32 Corner = 0; Corner < 3; ++Corner) { VertexInstanceIDs[Corner] = OutRawMesh.CreateVertexInstance(TriangleIndex[Corner]); VertexInstanceTangents[VertexInstanceIDs[Corner]] = FVector3f(1, 0, 0); VertexInstanceNormals[VertexInstanceIDs[Corner]] = Normals[Corner]; VertexInstanceBinormalSigns[VertexInstanceIDs[Corner]] = GetBasisDeterminantSign((FVector)VertexInstanceTangents[VertexInstanceIDs[Corner]].GetSafeNormal(), (FVector)(VertexInstanceNormals[VertexInstanceIDs[Corner]] ^ VertexInstanceTangents[VertexInstanceIDs[Corner]]).GetSafeNormal(), (FVector)VertexInstanceNormals[VertexInstanceIDs[Corner]].GetSafeNormal()); VertexInstanceColors[VertexInstanceIDs[Corner]] = FVector4f(1.0f); VertexInstanceUVs.Set(VertexInstanceIDs[Corner], 0, FVector2f(0.0f, 0.0f)); } // Insert a polygon into the mesh OutRawMesh.CreatePolygon(PolygonGroupID, VertexInstanceIDs); };
144 Объявляет — uint32 IndexStop = DstNumIndexes / 3;
145 Цикл — for (uint32 t = 0, T = IndexStop; t < T; ++t)
147   Объявляет — FVertexID VertexIndexes[3];
148   Объявляет — FVector3f Normals[3];
149   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
151     Записывает в VertexIndexes[Corner] значение VertexIDMap[AOSIndexes[(t * 3) + Corner]]
152     Объявляет — const auto& AOSVertex = AOSMesh.Vertexes[AOSIndexes[(t * 3) + Corner]];
153     Записывает в Normals[Corner] значение AOSVertex.Normal
155   Вызывает CreateTriangle(VertexIndexes, Normals)
```

<a id="sym-136493"></a>

## UE::DataflowVolumeUtils::AOSMeshToRawMesh::__anonb8d354e90102

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 124 · function

```
UE::DataflowVolumeUtils::AOSMeshToRawMesh::__anonb8d354e90102(const FVertexID TriangleIndex[3], const FVector3f Normals[3])
```

Лямбда AST · строки 124–141

```
123 Захват лямбды — [&OutRawMesh, PolygonGroupID, &VertexInstanceNormals, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceColors, &VertexInstanceUVs, &EdgeHardnesses]
125 Объявляет — TArray<FVertexInstanceID> VertexInstanceIDs;
126 Вызывает VertexInstanceIDs.SetNum(3)
127 Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
129   Записывает в VertexInstanceIDs[Corner] значение OutRawMesh.CreateVertexInstance(TriangleIndex[Corner])
130   Записывает в VertexInstanceTangents[VertexInstanceIDs[Corner]] значение FVector3f(1, 0, 0)
131   Записывает в VertexInstanceNormals[VertexInstanceIDs[Corner]] значение Normals[Corner]
132   Записывает в VertexInstanceBinormalSigns[VertexInstanceIDs[Corner]] значение GetBasisDeterminantSign((FVector)VertexInstanceTangents[VertexInstanceIDs[Corner]].GetSafeNormal(), (FVector)(VertexInstanceNormals[VertexInstanceIDs[Corner]] ^ VertexInstanceTangents[VertexInstanceIDs[Corner]]).GetSafeNormal(), (FVector)VertexInstanceNormals[VertexInstanceIDs[Corner]].GetSafeNormal())
135   Записывает в VertexInstanceColors[VertexInstanceIDs[Corner]] значение FVector4f(1.0f)
136   Вызывает VertexInstanceUVs.Set(VertexInstanceIDs[Corner], 0, FVector2f(0.0f, 0.0f))
140 Вызывает OutRawMesh.CreatePolygon(PolygonGroupID, VertexInstanceIDs)
```

<a id="sym-136494"></a>

## UE::DataflowVolumeUtils::ConvertMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 160 · function

```
void UE::DataflowVolumeUtils::ConvertMesh(const FAOSMesh & InMesh,FMeshDescription & OutMesh)
```

Передаёт управление AOSMeshToRawMesh с аргументами InMesh, OutMesh. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает AOSMeshToRawMesh(InMesh, OutMesh)
```

<a id="sym-136495"></a>

## UE::DataflowVolumeUtils::CreateMatrixFromTransformAndVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 167 · function

```
FMatrix UE::DataflowVolumeUtils::CreateMatrixFromTransformAndVoxelSize(const FVector InTranslation,const FVector InRotation,const FVector InScale,const float InVoxelSize)
```

AST · строки 167–185

```
173 Объявляет — const FQuat Rotation = FQuat(FRotator(InRotation.Y, InRotation.Z, InRotation.X));
174 Объявляет — FTransform MeshXForm(Rotation, InTranslation, InScale);
176 Объявляет — FMatrix LocalToVoxel = FMatrix::Identity;
177 Записывает в LocalToVoxel.M[0][0] значение InVoxelSize
178 Записывает в LocalToVoxel.M[1][1] значение InVoxelSize
179 Записывает в LocalToVoxel.M[2][2] значение InVoxelSize
181 Объявляет — FMatrix TransformMatrix = MeshXForm.ToMatrixWithScale().Inverse();
182 Записывает в TransformMatrix значение LocalToVoxel * TransformMatrix
184 Возвращает TransformMatrix
```

<a id="sym-136496"></a>

## UE::DataflowVolumeUtils::ConvertMatrixToVDBMatrix

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.cpp, строка 187 · function

```
openvdb::Mat4R UE::DataflowVolumeUtils::ConvertMatrixToVDBMatrix(FMatrix & InMatrix)
```

AST · строки 187–197

```
189 Объявляет — double* data = &InMatrix.M[0][0];
190 Объявляет — openvdb::Mat4R VDBMatDouble(data);
194 Вызывает VDBMatDouble.setCol(3, openvdb::Vec4R(0, 0, 0, 1))
196 Возвращает VDBMatDouble
```

<a id="sym-136497"></a>

## UE::DataflowVolumeUtils::FPlacedMesh::FPlacedMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 36 · function

```
UE::DataflowVolumeUtils::FPlacedMesh::FPlacedMesh()
```

AST · строки 36–38

```
37 Инициализирует — : Mesh(nullptr)
38 Пустое тело функции.
```

<a id="sym-136498"></a>

## UE::DataflowVolumeUtils::FPlacedMesh::FPlacedMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 40 · function

```
UE::DataflowVolumeUtils::FPlacedMesh::FPlacedMesh(const FMeshDescription * MeshIn,const FTransform & TransformIn=FTransform::Identity)
```

AST · строки 40–42

```
41 Инициализирует — : Mesh(MeshIn), Transform(TransformIn)
42 Пустое тело функции.
```

<a id="sym-136499"></a>

## UE::DataflowVolumeUtils::FPlacedMesh::FPlacedMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 44 · function

```
UE::DataflowVolumeUtils::FPlacedMesh::FPlacedMesh(const FPlacedMesh & other)
```

AST · строки 44–47

```
45 Инициализирует — : Mesh(other.Mesh) , Transform(other.Transform)
47 Пустое тело функции.
```

<a id="sym-136500"></a>

## UE::DataflowVolumeUtils::FPlacedMesh::operator =

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 49 · function

```
FPlacedMesh & UE::DataflowVolumeUtils::FPlacedMesh::operator =(const FPlacedMesh & other)
```

Границы Ctags · строки 49–54

```
51 Записывает в Mesh значение other.Mesh
52 Записывает в Transform значение other.Transform
53 Возвращает *this
```

<a id="sym-136501"></a>

## UE::DataflowVolumeUtils::FInterrupter::FInterrupter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 63 · prototype

```
UE::DataflowVolumeUtils::FInterrupter::FInterrupter()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136502"></a>

## UE::DataflowVolumeUtils::FInterrupter::~FInterrupter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 64 · prototype

```
UE::DataflowVolumeUtils::FInterrupter::~FInterrupter()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136503"></a>

## UE::DataflowVolumeUtils::FInterrupter::start

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 66 · function

```
void UE::DataflowVolumeUtils::FInterrupter::start(const char * name=nullptr)
```

AST · строки 66–66

```
66 Операция — (void)name
```

<a id="sym-136504"></a>

## UE::DataflowVolumeUtils::FInterrupter::end

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 67 · function

```
void UE::DataflowVolumeUtils::FInterrupter::end()
```

Границы Ctags · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-136505"></a>

## UE::DataflowVolumeUtils::FInterrupter::wasInterrupted

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 68 · function

```
bool UE::DataflowVolumeUtils::FInterrupter::wasInterrupted(int percent=-1)
```

AST · строки 68–68

```
68 Операция — (void)percent
68 Возвращает false
```

<a id="sym-136506"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::FMeshDescriptionAdapter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 81 · prototype

```
UE::DataflowVolumeUtils::FMeshDescriptionAdapter::FMeshDescriptionAdapter(const FMeshDescription & InRawMesh,const openvdb::math::Transform & InTransform)
```

[Разбор связанной реализации](symbols-0137.md#sym-136485)

Комментарий исходника

```
Constructor
```

<a id="sym-136507"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::FMeshDescriptionAdapter

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 82 · prototype

```
UE::DataflowVolumeUtils::FMeshDescriptionAdapter::FMeshDescriptionAdapter(const FMeshDescriptionAdapter & other)
```

[Разбор связанной реализации](symbols-0137.md#sym-136486)

<a id="sym-136508"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::polygonCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 85 · prototype

```
size_t UE::DataflowVolumeUtils::FMeshDescriptionAdapter::polygonCount() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136488)

Комментарий исходника

```
Total number of polygons
```

<a id="sym-136509"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::pointCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 88 · prototype

```
size_t UE::DataflowVolumeUtils::FMeshDescriptionAdapter::pointCount() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136489)

Комментарий исходника

```
Total number of points (vertex locations)
```

<a id="sym-136510"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::vertexCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 91 · function

```
size_t UE::DataflowVolumeUtils::FMeshDescriptionAdapter::vertexCount(size_t n) const
```

AST · строки 91–91

```
91 Возвращает 3
```

<a id="sym-136511"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::getIndexSpacePoint

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 94 · prototype

```
void UE::DataflowVolumeUtils::FMeshDescriptionAdapter::getIndexSpacePoint(size_t FaceNumber,size_t CornerNumber,openvdb::Vec3d & pos) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136490)

Комментарий исходника

```
Return position pos in local grid index space for polygon n and vertex v
```

<a id="sym-136512"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::GetTransform

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 99 · function

```
const openvdb::math::Transform & UE::DataflowVolumeUtils::FMeshDescriptionAdapter::GetTransform() const
```

Границы Ctags · строки 99–102

```
101 Возвращает Transform
```

<a id="sym-136513"></a>

## UE::DataflowVolumeUtils::FMeshDescriptionAdapter::InitializeCacheData

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 113 · prototype

```
void UE::DataflowVolumeUtils::FMeshDescriptionAdapter::InitializeCacheData()
```

[Разбор связанной реализации](symbols-0137.md#sym-136487)

Комментарий исходника

```

Cache data
```

<a id="sym-136514"></a>

## UE::DataflowVolumeUtils::FMixedPolyMesh::polygonCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 144 · function

```
size_t UE::DataflowVolumeUtils::FMixedPolyMesh::polygonCount() const
```

AST · строки 144–147

```
146 Возвращает Quads.size() + Triangles.size()
```

<a id="sym-136515"></a>

## UE::DataflowVolumeUtils::FMixedPolyMesh::pointCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 150 · function

```
size_t UE::DataflowVolumeUtils::FMixedPolyMesh::pointCount() const
```

Возвращает результат Points.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Points.size()
```

<a id="sym-136516"></a>

## UE::DataflowVolumeUtils::FMixedPolyMesh::vertexCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 156 · function

```
size_t UE::DataflowVolumeUtils::FMixedPolyMesh::vertexCount(size_t n) const
```

AST · строки 156–159

```
158 Возвращает PolygonIsQuad(n) ? 4 : 3
```

<a id="sym-136517"></a>

## UE::DataflowVolumeUtils::FMixedPolyMesh::getIndexSpacePoint

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 162 · function

```
void UE::DataflowVolumeUtils::FMixedPolyMesh::getIndexSpacePoint(size_t n,size_t v,openvdb::Vec3d & pos) const
```

AST · строки 162–174

```
164 Если (PolygonIsQuad(n))
166   Записывает в pos значение Points[Quads[GetQuadIndex(n)][v]]
168 Иначе
170   Записывает в pos значение Points[Triangles[GetTriangleIndex(n)][v]]
173 Записывает в pos значение Transform.worldToIndex(pos)
```

<a id="sym-136518"></a>

## UE::DataflowVolumeUtils::FMixedPolyMesh::PolygonIsQuad

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 178 · function

```
bool UE::DataflowVolumeUtils::FMixedPolyMesh::PolygonIsQuad(size_t n) const
```

AST · строки 178–181

```
180 Возвращает n < Quads.size()
```

<a id="sym-136519"></a>

## UE::DataflowVolumeUtils::FMixedPolyMesh::PolygonIsTriangle

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 183 · function

```
bool UE::DataflowVolumeUtils::FMixedPolyMesh::PolygonIsTriangle(size_t n) const
```

AST · строки 183–186

```
185 Возвращает n >= Triangles.size()
```

<a id="sym-136520"></a>

## UE::DataflowVolumeUtils::FMixedPolyMesh::GetQuadIndex

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 188 · function

```
size_t UE::DataflowVolumeUtils::FMixedPolyMesh::GetQuadIndex(size_t n) const
```

AST · строки 188–191

```
190 Возвращает n
```

<a id="sym-136521"></a>

## UE::DataflowVolumeUtils::FMixedPolyMesh::GetTriangleIndex

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 193 · function

```
size_t UE::DataflowVolumeUtils::FMixedPolyMesh::GetTriangleIndex(size_t n) const
```

AST · строки 193–196

```
195 Возвращает n - Quads.size()
```

<a id="sym-136522"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::FPositionNormalVertex

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 210 · function

```
UE::DataflowVolumeUtils::FPositionNormalVertex::FPositionNormalVertex()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-136523"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::NumAttributes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 222 · function

```
uint32 UE::DataflowVolumeUtils::FPositionNormalVertex::NumAttributes()
```

AST · строки 222–226

```
225 Возвращает (sizeof(VertType) - sizeof(uint32) - sizeof(FVector3f)) / sizeof(float)
```

<a id="sym-136524"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::GetMaterialIndex

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 229 · function

```
uint32 UE::DataflowVolumeUtils::FPositionNormalVertex::GetMaterialIndex() const
```

AST · строки 229–229

```
229 Возвращает MaterialIndex
```

<a id="sym-136525"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::GetPos

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 230 · function

```
FVector3f & UE::DataflowVolumeUtils::FPositionNormalVertex::GetPos()
```

Границы Ctags · строки 230–230

```
230 Возвращает Position
```

<a id="sym-136526"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::GetPos

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 231 · function

```
const FVector3f & UE::DataflowVolumeUtils::FPositionNormalVertex::GetPos() const
```

Границы Ctags · строки 231–231

```
231 Возвращает Position
```

<a id="sym-136527"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::GetAttributes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 232 · function

```
float * UE::DataflowVolumeUtils::FPositionNormalVertex::GetAttributes()
```

AST · строки 232–232

```
232 Возвращает (float*)&Normal
```

<a id="sym-136528"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::GetAttributes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 233 · function

```
const float * UE::DataflowVolumeUtils::FPositionNormalVertex::GetAttributes() const
```

AST · строки 233–233

```
233 Возвращает (const float*)&Normal
```

<a id="sym-136529"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::Correct

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 236 · function

```
void UE::DataflowVolumeUtils::FPositionNormalVertex::Correct()
```

Передаёт управление Normal.Normalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–236

```
236 Вызывает Normal.Normalize()
```

<a id="sym-136530"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::operator ==

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 239 · function

```
bool UE::DataflowVolumeUtils::FPositionNormalVertex::operator ==(const VertType & OtherVert) const
```

AST · строки 239–250

```
241 Объявляет — bool Result = true;
242 Если (MaterialIndex != OtherVert.MaterialIndex || Position != OtherVert.Position || Normal != OtherVert.Normal)
246   Записывает в Result значение false
249 Возвращает Result
```

<a id="sym-136531"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::operator !=

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 251 · function

```
bool UE::DataflowVolumeUtils::FPositionNormalVertex::operator !=(const VertType & OtherVert)
```

AST · строки 251–254

```
253 Возвращает !(*this == OtherVert)
```

<a id="sym-136532"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::operator +

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 259 · function

```
VertType UE::DataflowVolumeUtils::FPositionNormalVertex::operator +(const VertType & OtherVert) const
```

AST · строки 259–267

```
261 Объявляет — VertType Result(*this);
263 Обновляет Result.Position операцией += с OtherVert.Position
264 Обновляет Result.Normal операцией += с OtherVert.Normal
266 Возвращает Result
```

<a id="sym-136533"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::operator -

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 270 · function

```
VertType UE::DataflowVolumeUtils::FPositionNormalVertex::operator -(const VertType & OtherVert) const
```

AST · строки 270–278

```
272 Объявляет — VertType Result(*this);
274 Обновляет Result.Position операцией -= с OtherVert.Position
275 Обновляет Result.Normal операцией -= с OtherVert.Normal
277 Возвращает Result
```

<a id="sym-136534"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::operator *

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 281 · function

```
VertType UE::DataflowVolumeUtils::FPositionNormalVertex::operator *(const float Scalar) const
```

AST · строки 281–288

```
283 Объявляет — VertType Result(*this);
284 Обновляет Result.Position операцией *= с Scalar
285 Обновляет Result.Normal операцией *= с Scalar
287 Возвращает Result
```

<a id="sym-136535"></a>

## UE::DataflowVolumeUtils::FPositionNormalVertex::operator /

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 291 · function

```
VertType UE::DataflowVolumeUtils::FPositionNormalVertex::operator /(const float Scalar) const
```

AST · строки 291–295

```
293 Объявляет — float ia = 1.0f / Scalar;
294 Возвращает (*this) * ia
```

<a id="sym-136536"></a>

## UE::DataflowVolumeUtils::TAOSMesh::TAOSMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 310 · prototype

```
UE::DataflowVolumeUtils::TAOSMesh::TAOSMesh()
```

[Разбор связанной реализации](symbols-0137.md#sym-136552)

<a id="sym-136537"></a>

## UE::DataflowVolumeUtils::TAOSMesh::TAOSMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 311 · prototype

```
UE::DataflowVolumeUtils::TAOSMesh::TAOSMesh(int32 VertCount,int32 FaceCount)
```

[Разбор связанной реализации](symbols-0137.md#sym-136553)

<a id="sym-136538"></a>

## UE::DataflowVolumeUtils::TAOSMesh::~TAOSMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 313 · prototype

```
UE::DataflowVolumeUtils::TAOSMesh::~TAOSMesh()
```

[Разбор связанной реализации](symbols-0137.md#sym-136554)

<a id="sym-136539"></a>

## UE::DataflowVolumeUtils::TAOSMesh::Empty

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 316 · prototype

```
void UE::DataflowVolumeUtils::TAOSMesh::Empty()
```

[Разбор связанной реализации](symbols-0137.md#sym-136555)

Комментарий исходника

```
reset the mesh to size zero, deleting content.
```

<a id="sym-136540"></a>

## UE::DataflowVolumeUtils::TAOSMesh::Resize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 319 · prototype

```
void UE::DataflowVolumeUtils::TAOSMesh::Resize(int32 VertCount,int32 FaceCount)
```

[Разбор связанной реализации](symbols-0137.md#sym-136556)

Комментарий исходника

```
resize the mesh, deleting the current content.
```

<a id="sym-136541"></a>

## UE::DataflowVolumeUtils::TAOSMesh::SetVertexAndIndexCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 322 · prototype

```
void UE::DataflowVolumeUtils::TAOSMesh::SetVertexAndIndexCount(uint32 VertCount,uint32 IndexCount)
```

[Разбор связанной реализации](symbols-0137.md#sym-136557)

Комментарий исходника

```
set the real vertex & index count after duplicate removal
```

<a id="sym-136542"></a>

## UE::DataflowVolumeUtils::TAOSMesh::Swap

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 325 · prototype

```
void UE::DataflowVolumeUtils::TAOSMesh::Swap(TAOSMesh & other)
```

[Разбор связанной реализации](symbols-0137.md#sym-136558)

Комментарий исходника

```
Swap content with an existing mesh of the same type.
```

<a id="sym-136543"></a>

## UE::DataflowVolumeUtils::TAOSMesh::GetFace

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 329 · prototype

```
openvdb::Vec3I UE::DataflowVolumeUtils::TAOSMesh::GetFace(int32 FaceNumber) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136559)

Комментарий исходника

```
Get the indices that correspond to this face.
```

<a id="sym-136544"></a>

## UE::DataflowVolumeUtils::TAOSMesh::GetPosArray

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 332 · prototype

```
void UE::DataflowVolumeUtils::TAOSMesh::GetPosArray(std::vector<FVector3f> & PosArray) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136560)

Комментарий исходника

```
Get an array of positions only.
```

<a id="sym-136545"></a>

## UE::DataflowVolumeUtils::TAOSMesh::ComputeDegenerateTriCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 336 · prototype

```
int32 UE::DataflowVolumeUtils::TAOSMesh::ComputeDegenerateTriCount() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136562)

Комментарий исходника

```
This method is for testing only.  Not designed for perf.
```

<a id="sym-136546"></a>

## UE::DataflowVolumeUtils::TAOSMesh::IsEmpty

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 339 · function

```
bool UE::DataflowVolumeUtils::TAOSMesh::IsEmpty() const
```

AST · строки 339–339

```
339 Возвращает (NumVertexes == 0 || NumIndexes == 0)
```

<a id="sym-136547"></a>

## UE::DataflowVolumeUtils::TAOSMesh::GetNumVertexes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 340 · function

```
uint32 UE::DataflowVolumeUtils::TAOSMesh::GetNumVertexes() const
```

AST · строки 340–340

```
340 Возвращает NumVertexes
```

<a id="sym-136548"></a>

## UE::DataflowVolumeUtils::TAOSMesh::GetNumIndexes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 341 · function

```
uint32 UE::DataflowVolumeUtils::TAOSMesh::GetNumIndexes() const
```

AST · строки 341–341

```
341 Возвращает NumIndexes
```

<a id="sym-136549"></a>

## UE::DataflowVolumeUtils::TAOSMesh::TAOSMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 352 · prototype

```
UE::DataflowVolumeUtils::TAOSMesh::TAOSMesh(const TAOSMesh & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-136550"></a>

## UE::DataflowVolumeUtils::Parallel_For

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 368 · function

```
void UE::DataflowVolumeUtils::Parallel_For(const RangeType & Range,const FunctorType & Functor,const bool bParallel=true)
```

AST с фрагментами · строки 368–386

```
370 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::Parallel_For)
371 Если (bParallel)
374   Вызывает tbb::parallel_for(Range, [&Functor](const RangeType& Range) { // #TODO Investigate why Insights stops working when used //TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::Parallel_For) Functor(Range); })
382 Иначе
384   Вызывает Functor(Range)
```

<a id="sym-136551"></a>

## UE::DataflowVolumeUtils::Parallel_For::__anon16082fce0202

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 376 · function

```
UE::DataflowVolumeUtils::Parallel_For::__anon16082fce0202(const RangeType& Range)
```

Лямбда AST · строки 376–380

```
375 Захват лямбды — [&Functor]
379 Вызывает Functor(Range)
```

<a id="sym-136552"></a>

## UE::DataflowVolumeUtils::TAOSMesh::TAOSMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 392 · function

```
UE::DataflowVolumeUtils::TAOSMesh::TAOSMesh()
```

AST · строки 392–397

```
392 Инициализирует — : Vertexes(NULL), Indexes(NULL), NumVertexes(0), NumIndexes(0)
397 Пустое тело функции.
```

<a id="sym-136553"></a>

## UE::DataflowVolumeUtils::TAOSMesh::TAOSMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 400 · function

```
UE::DataflowVolumeUtils::TAOSMesh::TAOSMesh(int32 VertCount,int32 FaceCount)
```

AST · строки 400–407

```
400 Инициализирует — : Vertexes(NULL), Indexes(NULL), NumVertexes(0), NumIndexes(0)
406 Вызывает this->Resize(VertCount, FaceCount)
```

<a id="sym-136554"></a>

## UE::DataflowVolumeUtils::TAOSMesh::~TAOSMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 410 · function

```
UE::DataflowVolumeUtils::TAOSMesh::~TAOSMesh()
```

Передаёт управление this->Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает this->Empty()
```

<a id="sym-136555"></a>

## UE::DataflowVolumeUtils::TAOSMesh::Empty

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 416 · function

```
void UE::DataflowVolumeUtils::TAOSMesh::Empty()
```

AST · строки 416–425

```
418 Если (Vertexes)
418   Операция — delete[] Vertexes
419 Если (Indexes)
419   Операция — delete[] Indexes
421 Записывает в Vertexes значение NULL
422 Записывает в Indexes значение NULL
423 Записывает в NumVertexes значение 0
424 Записывает в NumIndexes значение 0
```

<a id="sym-136556"></a>

## UE::DataflowVolumeUtils::TAOSMesh::Resize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 428 · function

```
void UE::DataflowVolumeUtils::TAOSMesh::Resize(int32 VertCount,int32 FaceCount)
```

AST · строки 428–443

```
430 Вызывает check(VertCount > -1)
430 Вызывает check(FaceCount > -1)
432 Вызывает this->Empty()
434 Если (FaceCount > 0 && VertCount > 0)
436   Записывает в NumVertexes значение VertCount
437   Записывает в NumIndexes значение FaceCount * 3
439   Записывает в Vertexes значение new VertexType[VertCount]
440   Записывает в Indexes значение new uint32[NumIndexes]
```

<a id="sym-136557"></a>

## UE::DataflowVolumeUtils::TAOSMesh::SetVertexAndIndexCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 446 · function

```
void UE::DataflowVolumeUtils::TAOSMesh::SetVertexAndIndexCount(uint32 VertCount,uint32 IndexCount)
```

AST · строки 446–453

```
448 Вызывает check(VertCount <= NumVertexes)
449 Вызывает check(IndexCount <= NumIndexes)
451 Записывает в NumVertexes значение VertCount
452 Записывает в NumIndexes значение IndexCount
```

<a id="sym-136558"></a>

## UE::DataflowVolumeUtils::TAOSMesh::Swap

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 456 · function

```
void UE::DataflowVolumeUtils::TAOSMesh::Swap(TAOSMesh & other)
```

AST · строки 456–483

```
460 Объявляет — uint32 Tmp = other.NumVertexes;
461 Записывает в other.NumVertexes значение NumVertexes
462 Записывает в NumVertexes значение Tmp
464 Записывает в Tmp значение other.NumIndexes
465 Записывает в other.NumIndexes значение NumIndexes
466 Записывает в NumIndexes значение Tmp
471 Объявляет — VertexType* TmpVp = other.Vertexes;
472 Записывает в other.Vertexes значение Vertexes
473 Записывает в Vertexes значение TmpVp
478 Объявляет — uint32* TmpIdp = other.Indexes;
479 Записывает в other.Indexes значение Indexes
480 Записывает в Indexes значение TmpIdp
```

<a id="sym-136559"></a>

## UE::DataflowVolumeUtils::TAOSMesh::GetFace

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 486 · function

```
openvdb::Vec3I UE::DataflowVolumeUtils::TAOSMesh::GetFace(int32 FaceNumber) const
```

AST · строки 486–492

```
488 Вызывает check(FaceNumber > -1)
488 Вызывает check(uint32(FaceNumber * 3) < NumIndexes)
490 Объявляет — uint32 offset = FaceNumber * 3;
491 Возвращает openvdb::Vec3I(Indexes[offset], Indexes[offset + 1], Indexes[offset + 2])
```

<a id="sym-136560"></a>

## UE::DataflowVolumeUtils::TAOSMesh::GetPosArray

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 495 · function

```
void UE::DataflowVolumeUtils::TAOSMesh::GetPosArray(std::vector<FVector3f> & PosArray) const
```

AST · строки 495–512

```
498 Вызывает PosArray.resize(NumVertexes)
501 Вызывает Parallel_For(FUIntRange(0, NumVertexes), [this, &PosArray](const FUIntRange& Range) { FVector3f* Pos = PosArray.data(); FPositionNormalVertex* VertexArray = this->Vertexes; for (uint32 r = Range.begin(), R = Range.end(); r < R; ++r) { Pos[r] = VertexArray[r].GetPos(); } })
```

<a id="sym-136561"></a>

## UE::DataflowVolumeUtils::TAOSMesh::GetPosArray::__anon16082fce0302

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 502 · function

```
UE::DataflowVolumeUtils::TAOSMesh::GetPosArray::__anon16082fce0302(const FUIntRange& Range)
```

Лямбда AST · строки 502–511

```
501 Захват лямбды — [this, &PosArray]
503 Объявляет — FVector3f* Pos = PosArray.data();
504 Объявляет — FPositionNormalVertex* VertexArray = this->Vertexes;
507 Цикл — for (uint32 r = Range.begin(), R = Range.end(); r < R; ++r)
509   Записывает в Pos[r] значение VertexArray[r].GetPos()
```

<a id="sym-136562"></a>

## UE::DataflowVolumeUtils::TAOSMesh::ComputeDegenerateTriCount

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 515 · function

```
int32 UE::DataflowVolumeUtils::TAOSMesh::ComputeDegenerateTriCount() const
```

AST · строки 515–534

```
517 Объявляет — int32 DegenerateTriCount = 0;
518 Объявляет — uint32 NumTris = GetNumIndexes() / 3;
519 Цикл — for (uint32 i = 0; i < NumTris; ++i)
521   Объявляет — uint32 Offset = i * 3;
522   Объявляет — uint32 Idx[3] = { Indexes[Offset], Indexes[Offset + 1], Indexes[Offset + 2] };
523   Объявляет — FVector Tri[3] = { Vertexes[Idx[0]].GetPos(), Vertexes[Idx[1]].GetPos(), Vertexes[Idx[2]].GetPos() };
525   Объявляет — const FVector NormalDir = (Tri[2] - Tri[0]) ^ (Tri[1] - Tri[0]);
527   Если (NormalDir.SizeSquared() == 0.0f)
529     Операция — DegenerateTriCount++
533 Возвращает DegenerateTriCount
```

<a id="sym-136563"></a>

## UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 550 · prototype

```
void UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh(const FMixedPolyMesh & InMesh,TAOSMesh<T> & OutMesh,const bool bClockWise=true)
```

[Разбор связанной реализации](symbols-0137.md#sym-136564)

Комментарий исходника

```
Convert a mixed triangle and quad mesh to a triangle mesh type by splitting quads.
No new vertices are created.

NB: This does not attempt to add any additional attributes to the result.  Will
    need to separately compute vertex normals if desired.

@param InMesh   Mesh with a mixture of quads and triangles.
@param OutMesh  Triangle Mesh.
@param bClockWise how to order the verts in a triangle
```

<a id="sym-136564"></a>

## UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 554 · function

```
void UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh(const FMixedPolyMesh & MixedPolyMesh,TAOSMesh<T> & DstAOSMesh,bool bClockWise)
```

AST · строки 554–655

```
558 Объявляет — const uint32 DstNumVerts = MixedPolyMesh.Points.size();
560 Объявляет — const uint32 NumQuads = MixedPolyMesh.Quads.size();
563 Объявляет — const uint32 DstNumTris = 2 * NumQuads + MixedPolyMesh.Triangles.size();
566 Объявляет — const uint32 DstNumIndexes = 3 * DstNumTris;
570 Вызывает DstAOSMesh.Resize(DstNumVerts, DstNumTris)
576 Вызывает Parallel_For(FUIntRange(0, DstNumVerts), [&MixedPolyMesh, &DstAOSMesh](const FUIntRange& Range) { for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i) { const openvdb::Vec3s& Point = MixedPolyMesh.Points[i]; DstAOSMesh.Vertexes[i].Position = FVector3f(Point[0], Point[1], Point[2]); DstAOSMesh.Vertexes[i].MaterialIndex = 0; } })
594 Вызывает Parallel_For(FUIntRange(0, NumQuads), [&MixedPolyMesh, &DstAOSMesh, bClockWise](const FUIntRange& Range) { uint32* Indices = DstAOSMesh.Indexes; for (uint32 q = Range.begin(), Q = Range.end(); q < Q; ++q) { const uint32 Offset = q * 6; const openvdb::Vec4I& Quad = MixedPolyMesh.Quads[q]; // add as two triangles if (bClockWise) { // first triangle Indices[Offset] = Quad[0]; Indices[Offset + 1] = Quad[1]; Indices[Offset + 2] = Quad[2]; // second triangle Indices[Offset + 3] = Quad[2]; Indices[Offset + 4] = Quad[3]; Indices[Offset + 5] = Quad[0]; } else { // first triangle Indices[Offset] = Quad[0]; Indices[Offset + 1] = Quad[3]; Indices[Offset + 2] = Quad[2]; // second triangle Indices[Offset + 3] = Quad[2]; Indices[Offset + 4] = Quad[1]; Indices[Offset + 5] = Quad[0]; } } })
631 Вызывает Parallel_For(FUIntRange(0, MixedPolyMesh.Triangles.size()), [&MixedPolyMesh, &DstAOSMesh, NumQuads, bClockWise](const FUIntRange& Range) { uint32* Indices = DstAOSMesh.Indexes; for (uint32 t = Range.begin(), EndT = Range.end(); t < EndT; ++t) { const uint32 Offset = NumQuads * 6 + t * 3; const openvdb::Vec3I& Tri = MixedPolyMesh.Triangles[t]; // add the triangle if (bClockWise) { Indices[Offset] = Tri[0]; Indices[Offset + 1] = Tri[1]; Indices[Offset + 2] = Tri[2]; } else { Indices[Offset] = Tri[2]; Indices[Offset + 1] = Tri[1]; Indices[Offset + 2] = Tri[0]; } } })
```

<a id="sym-136565"></a>

## UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh::__anon16082fce0402

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 578 · function

```
UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh::__anon16082fce0402(const FUIntRange& Range)
```

Лямбда AST · строки 578–585

```
577 Захват лямбды — [&MixedPolyMesh, &DstAOSMesh]
579 Цикл — for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i)
581   Объявляет — const openvdb::Vec3s& Point = MixedPolyMesh.Points[i];
582   Записывает в DstAOSMesh.Vertexes[i].Position значение FVector3f(Point[0], Point[1], Point[2])
583   Записывает в DstAOSMesh.Vertexes[i].MaterialIndex значение 0
```

<a id="sym-136566"></a>

## UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh::__anon16082fce0502

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 596 · function

```
UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh::__anon16082fce0502(const FUIntRange& Range)
```

Лямбда AST · строки 596–628

```
595 Захват лямбды — [&MixedPolyMesh, &DstAOSMesh, bClockWise]
597 Объявляет — uint32* Indices = DstAOSMesh.Indexes;
598 Цикл — for (uint32 q = Range.begin(), Q = Range.end(); q < Q; ++q)
600   Объявляет — const uint32 Offset = q * 6;
601   Объявляет — const openvdb::Vec4I& Quad = MixedPolyMesh.Quads[q];
603   Если (bClockWise)
606     Записывает в Indices[Offset] значение Quad[0]
607     Записывает в Indices[Offset + 1] значение Quad[1]
608     Записывает в Indices[Offset + 2] значение Quad[2]
610     Записывает в Indices[Offset + 3] значение Quad[2]
611     Записывает в Indices[Offset + 4] значение Quad[3]
612     Записывает в Indices[Offset + 5] значение Quad[0]
614   Иначе
617     Записывает в Indices[Offset] значение Quad[0]
618     Записывает в Indices[Offset + 1] значение Quad[3]
619     Записывает в Indices[Offset + 2] значение Quad[2]
622     Записывает в Indices[Offset + 3] значение Quad[2]
623     Записывает в Indices[Offset + 4] значение Quad[1]
624     Записывает в Indices[Offset + 5] значение Quad[0]
```

<a id="sym-136567"></a>

## UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh::__anon16082fce0602

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 633 · function

```
UE::DataflowVolumeUtils::MixedPolyMeshToAOSMesh::__anon16082fce0602(const FUIntRange& Range)
```

Лямбда AST · строки 633–653

```
632 Захват лямбды — [&MixedPolyMesh, &DstAOSMesh, NumQuads, bClockWise]
634 Объявляет — uint32* Indices = DstAOSMesh.Indexes;
635 Цикл — for (uint32 t = Range.begin(), EndT = Range.end(); t < EndT; ++t)
637   Объявляет — const uint32 Offset = NumQuads * 6 + t * 3;
638   Объявляет — const openvdb::Vec3I& Tri = MixedPolyMesh.Triangles[t];
640   Если (bClockWise)
642     Записывает в Indices[Offset] значение Tri[0]
643     Записывает в Indices[Offset + 1] значение Tri[1]
644     Записывает в Indices[Offset + 2] значение Tri[2]
646   Иначе
648     Записывает в Indices[Offset] значение Tri[2]
649     Записывает в Indices[Offset + 1] значение Tri[1]
650     Записывает в Indices[Offset + 2] значение Tri[0]
```

<a id="sym-136568"></a>

## UE::DataflowVolumeUtils::ConvertMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 670 · prototype

```
void UE::DataflowVolumeUtils::ConvertMesh(const FAOSMesh & InMesh,FMeshDescription & OutMesh)
```

[Разбор связанной реализации](symbols-0137.md#sym-136494)

Комментарий исходника

```
Common interface to convert between various triangle-based mesh types.

The conversions will maintain geometry and connectivity, but different mesh types support
different attribute types and possibly different frequenceies even when the same attribute types
exist on both mesh types ( e.g. FMeshDescription has per-wedge data while FVertexDataMesh has per-vertex attributes).

@param InMesh   Source Mesh to convert.
@param OutMesh  The result of the mesh conversion.  Any data already stored in OutMesh will be lost.
```

<a id="sym-136569"></a>

## UE::DataflowVolumeUtils::AOSMeshToRawMesh

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 685 · prototype

```
void UE::DataflowVolumeUtils::AOSMeshToRawMesh(const FAOSMesh & InMesh,FMeshDescription & OutMesh)
```

[Разбор связанной реализации](symbols-0137.md#sym-136492)

Комментарий исходника

```
Convert the simplifier-friendly array-of-structs mesh to a struct of arrays FMeshDescription.

NB: This copies the AOSVertex normal to the wedge FMeshDescription::Tangentz.
    But additional FMeshDescription attributes, including tangent/bitangent are given default values.

@param InMesh   Source Mesh to convert.
@param OutMesh  The result of the mesh conversion.  Any data already stored in OutMesh will be lost.
```

<a id="sym-136570"></a>

## UE::DataflowVolumeUtils::CreateMatrixFromTransformAndVoxelSize

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 690 · prototype

```
FMatrix UE::DataflowVolumeUtils::CreateMatrixFromTransformAndVoxelSize(const FVector InTranslation,const FVector InRotation,const FVector InScale,const float InVoxelSize)
```

[Разбор связанной реализации](symbols-0137.md#sym-136495)

Комментарий исходника

```
Create a world-to-index-space transform matrix from transform and voxelSize
```

<a id="sym-136571"></a>

## UE::DataflowVolumeUtils::ConvertMatrixToVDBMatrix

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 699 · prototype

```
openvdb::Mat4R UE::DataflowVolumeUtils::ConvertMatrixToVDBMatrix(FMatrix & InMatrix)
```

[Разбор связанной реализации](symbols-0137.md#sym-136496)

Комментарий исходника

```
Convert a FMatrix to openvdb::Mat4R
```

<a id="sym-136572"></a>

## UE::DataflowVolumeUtils::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 702 · function

```
void UE::DataflowVolumeUtils::GetActiveVoxels(const typename GridType::Ptr & InGridPtr,TArray<FBox> & OutActiveVoxels)
```

AST · строки 702–730

```
704 Операция — using IterT = typename GridType::ValueOnCIter;
706 Объявляет — openvdb::math::Transform Transform = InGridPtr->transform();
708 Если (!InGridPtr->tree().empty())
710   Цикл — for (IterT iter = InGridPtr->cbeginValueOn(); iter.test(); ++iter)
712     Если (iter.isVoxelValue())
714       Объявляет — openvdb::CoordBBox BBox;
715       Вызывает iter.getBoundingBox(BBox)
717       Объявляет — const openvdb::Vec3d BBoxMin(BBox.min().x() - 0.5, BBox.min().y() - 0.5, BBox.min().z() - 0.5);
718       Объявляет — const openvdb::Vec3d BBoxMax(BBox.max().x() + 0.5, BBox.max().y() + 0.5, BBox.max().z() + 0.5);
720       Объявляет — const openvdb::Vec3d BBoxMinWS = Transform.indexToWorld(BBoxMin);
721       Объявляет — const openvdb::Vec3d BBoxMaxWS = Transform.indexToWorld(BBoxMax);
723       Объявляет — FVector Min(BBoxMinWS.x(), BBoxMinWS.y(), BBoxMinWS.z());
724       Объявляет — FVector Max(BBoxMaxWS.x(), BBoxMaxWS.y(), BBoxMaxWS.z());
726       Вызывает OutActiveVoxels.Add(FBox(Min, Max))
```

<a id="sym-136573"></a>

## UE::DataflowVolumeUtils::GetActiveVoxels

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 736 · function

```
void UE::DataflowVolumeUtils::GetActiveVoxels(const typename GridType::Ptr & InGridPtr,const float InIsovalue,TArray<FBox> & OutActiveVoxels,bool bInteriorMaskOnly=false)
```

AST · строки 736–762

```
738 Если (!InGridPtr->tree().empty())
740   Если (bInteriorMaskOnly)
743     Объявляет — auto interiorMaskPtr = [&InGridPtr, &InIsovalue] { if constexpr (std::is_same_v<GridType, openvdb::FloatGrid>) { return openvdb::tools::sdfInteriorMask(*InGridPtr, InIsovalue); } else { return openvdb::tools::interiorMask(*InGridPtr, InIsovalue); } } ();
755     Вызывает GetActiveVoxels<openvdb::BoolGrid>(interiorMaskPtr, OutActiveVoxels)
757   Иначе
759     Вызывает GetActiveVoxels<GridType>(InGridPtr, OutActiveVoxels)
```

<a id="sym-136574"></a>

## UE::DataflowVolumeUtils::GetActiveVoxels::__anon16082fce0702

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/Private/Dataflow/DataflowVolumeUtils.h, строка 744 · function

```
UE::DataflowVolumeUtils::GetActiveVoxels::__anon16082fce0702
```

Лямбда AST · строки 744–753

```
743 Захват лямбды — [&InGridPtr, &InIsovalue]
745 Если (std::is_same_v<GridType, openvdb::FloatGrid>)
747   Возвращает openvdb::tools::sdfInteriorMask(*InGridPtr, InIsovalue)
749 Иначе
751   Возвращает openvdb::tools::interiorMask(*InGridPtr, InIsovalue)
```

<a id="sym-136575"></a>

## UE::Dataflow::RegisterVolumeColors

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodeAndPinTypeColors.cpp, строка 10 · function

```
void UE::Dataflow::RegisterVolumeColors()
```

AST · строки 10–22

```
12 Объявляет — static const FLinearColor CDefaultNodeBodyTintColor = FLinearColor(0.f, 0.f, 0.f, 0.5f);
13 Объявляет — static const float CDefaultWireThickness = 1.5f;
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Volume", FLinearColor(0.273f, 0.172f, 1.f), CDefaultNodeBodyTintColor)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowFloatVolume", FLinearColor(.263f, 0.412f, 0.9f, 1.0f), CDefaultWireThickness)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowIntVolume", FLinearColor(.363f, 0.512f, 0.9f, 1.0f), CDefaultWireThickness)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowVectorVolume", FLinearColor(.463f, 0.612f, 0.9f, 1.0f), CDefaultWireThickness)
```

<a id="sym-136576"></a>

## UE::Dataflow::RegisterVolumeColors

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodeAndPinTypeColors.h, строка 7 · prototype

```
void UE::Dataflow::RegisterVolumeColors()
```

[Разбор связанной реализации](symbols-0137.md#sym-136575)

<a id="sym-136577"></a>

## UE::Dataflow::RegisterVolumeNodes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 21 · function

```
void UE::Dataflow::RegisterVolumeNodes()
```

AST · строки 21–52

```
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeSDFSphereDataflowNode)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeSDFCubeDataflowNode)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeSDFPlatonicSolidDataflowNode)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVolumeInfoDataflowNode)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVolumeAnalysisDataflowNode)
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVolumeCombineDataflowNode)
32 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCollectionToVolumeDataflowNode)
33 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVolumeToSpheresDataflowNode)
34 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVolumeToSpheresDataflowNode_v2)
35 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertVolumeDataflowNode)
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUniformVolumeScatterDataflowNode)
39 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDenseUniformVolumeScatterDataflowNode)
40 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FNonUniformVolumeScatterDataflowNode)
43 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVolumeSampleToPointsDataflowNode)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVolumeSliceDataflowNode)
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVolumeTextureTerminalNode)
51 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVolumeToSpheresWithRelaxationDataflowNode)
```

<a id="sym-136578"></a>

## FMakeSDFSphereDataflowNode::FMakeSDFSphereDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 57 · function

```
FMakeSDFSphereDataflowNode::FMakeSDFSphereDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 57–69

```
58 Инициализирует — : FDataflowNode(InParam, InGuid)
60 Вызывает RegisterInputConnection(&VoxelSize)
61 Вызывает RegisterInputConnection(&Radius).SetCanHidePin(true).SetPinIsHidden(true)
62 Вызывает RegisterInputConnection(&Center).SetCanHidePin(true).SetPinIsHidden(true)
63 Вызывает RegisterOutputConnection(&FloatVolume)
65 Записывает в DebugDrawRenderSettings.RenderType значение EDataflowDebugDrawRenderType::Wireframe
66 Записывает в DebugDrawRenderSettings.bTranslucent значение false
67 Записывает в DebugDrawRenderSettings.Color значение FLinearColor::Green
68 Записывает в DebugDrawRenderSettings.LineWidthMultiplier значение 1.5f
```

<a id="sym-136579"></a>

## FMakeSDFSphereDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 71 · function

```
void FMakeSDFSphereDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 71–83

```
73 Если (Out->IsA(&FloatVolume))
75   Объявляет — const float InVoxelSize = GetValue(Context, &VoxelSize);
76   Объявляет — const float InRadius = GetValue(Context, &Radius);
77   Объявляет — const FVector InCenter = GetValue(Context, &Center);
79   Объявляет — FDataflowFloatVolume OutFloatVolume = FDataflowFloatVolume::CreateSphereSDF(InVoxelSize, InRadius, InCenter);
81   Вызывает SetValue(Context, OutFloatVolume, &FloatVolume)
```

<a id="sym-136580"></a>

## FMakeSDFCubeDataflowNode::FMakeSDFCubeDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 87 · function

```
FMakeSDFCubeDataflowNode::FMakeSDFCubeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 87–99

```
88 Инициализирует — : FDataflowNode(InParam, InGuid)
90 Вызывает RegisterInputConnection(&Scale).SetCanHidePin(true).SetPinIsHidden(true)
91 Вызывает RegisterInputConnection(&Center).SetCanHidePin(true).SetPinIsHidden(true)
92 Вызывает RegisterInputConnection(&VoxelSize).SetCanHidePin(true).SetPinIsHidden(true)
93 Вызывает RegisterOutputConnection(&FloatVolume)
95 Записывает в DebugDrawRenderSettings.RenderType значение EDataflowDebugDrawRenderType::Wireframe
96 Записывает в DebugDrawRenderSettings.bTranslucent значение false
97 Записывает в DebugDrawRenderSettings.Color значение FLinearColor::Green
98 Записывает в DebugDrawRenderSettings.LineWidthMultiplier значение 1.5f
```

<a id="sym-136581"></a>

## FMakeSDFCubeDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 101 · function

```
void FMakeSDFCubeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 101–116

```
103 Если (Out->IsA(&FloatVolume))
105   Объявляет — const float InScale = GetValue(Context, &Scale);
106   Объявляет — const FVector InCenter = GetValue(Context, &Center);
107   Объявляет — const float InVoxelSize = GetValue(Context, &VoxelSize);
109   Объявляет — FDataflowFloatVolume OutFloatVolume = FDataflowFloatVolume::CreateCubeSDF( InScale, InCenter, InVoxelSize);
114   Вызывает SetValue(Context, OutFloatVolume, &FloatVolume)
```

<a id="sym-136582"></a>

## FMakeSDFPlatonicSolidDataflowNode::FMakeSDFPlatonicSolidDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 120 · function

```
FMakeSDFPlatonicSolidDataflowNode::FMakeSDFPlatonicSolidDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 120–132

```
121 Инициализирует — : FDataflowNode(InParam, InGuid)
123 Вызывает RegisterInputConnection(&Scale).SetCanHidePin(true).SetPinIsHidden(true)
124 Вызывает RegisterInputConnection(&Center).SetCanHidePin(true).SetPinIsHidden(true)
125 Вызывает RegisterInputConnection(&VoxelSize).SetCanHidePin(true).SetPinIsHidden(true)
126 Вызывает RegisterOutputConnection(&FloatVolume)
128 Записывает в DebugDrawRenderSettings.RenderType значение EDataflowDebugDrawRenderType::Wireframe
129 Записывает в DebugDrawRenderSettings.bTranslucent значение false
130 Записывает в DebugDrawRenderSettings.Color значение FLinearColor::Green
131 Записывает в DebugDrawRenderSettings.LineWidthMultiplier значение 1.5f
```

<a id="sym-136583"></a>

## FMakeSDFPlatonicSolidDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 134 · function

```
void FMakeSDFPlatonicSolidDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 134–172

```
136 Если (Out->IsA(&FloatVolume))
138   Объявляет — int32 FaceCount = 0;
139   Выбор ветви — switch (PlatonicSolidType)
141     Ветка EDataflowVolumePlatonicSolidType::Tetrahedron
142       Записывает в FaceCount значение 4
143       Выходит из ближайшего цикла или switch — break;
144     Ветка EDataflowVolumePlatonicSolidType::Cube
145       Записывает в FaceCount значение 6
146       Выходит из ближайшего цикла или switch — break;
147     Ветка EDataflowVolumePlatonicSolidType::Octahedron
148       Записывает в FaceCount значение 8
149       Выходит из ближайшего цикла или switch — break;
150     Ветка EDataflowVolumePlatonicSolidType::Dodecahedron
151       Записывает в FaceCount значение 12
152       Выходит из ближайшего цикла или switch — break;
153     Ветка EDataflowVolumePlatonicSolidType::Icosahedron
154       Записывает в FaceCount значение 20
155       Выходит из ближайшего цикла или switch — break;
156     Ветка default
157       Выходит из ближайшего цикла или switch — break;
160   Объявляет — const float InScale = GetValue(Context, &Scale);
161   Объявляет — const FVector InCenter = GetValue(Context, &Center);
162   Объявляет — const float InVoxelSize = GetValue(Context, &VoxelSize);
164   Объявляет — FDataflowFloatVolume OutFloatVolume = FDataflowFloatVolume::CreatePlatonicSolidSDF( FaceCount, InScale, InCenter, InVoxelSize);
170   Вызывает SetValue(Context, OutFloatVolume, &FloatVolume)
```

<a id="sym-136584"></a>

## FVolumeInfoDataflowNode::FVolumeInfoDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 176 · function

```
FVolumeInfoDataflowNode::FVolumeInfoDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 176–181

```
177 Инициализирует — : FDataflowNode(InParam, InGuid)
179 Вызывает RegisterInputConnection(&FloatVolume)
180 Вызывает RegisterOutputConnection(&String)
```

<a id="sym-136585"></a>

## FVolumeInfoDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 183 · function

```
void FVolumeInfoDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 183–193

```
185 Если (Out->IsA(&String))
187   Объявляет — const FDataflowFloatVolume& InFloatVolume = GetValue(Context, &FloatVolume);
189   Объявляет — FString OutString = InFloatVolume.VolumeInfo();
191   Вызывает SetValue(Context, MoveTemp(OutString), &String)
```

<a id="sym-136586"></a>

## FCollectionToVolumeDataflowNode::FCollectionToVolumeDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 197 · function

```
FCollectionToVolumeDataflowNode::FCollectionToVolumeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 197–211

```
198 Инициализирует — : FDataflowNode(InParam, InGuid)
200 Вызывает RegisterInputConnection(&Collection)
201 Вызывает RegisterInputConnection(&ReferenceVolume).SetCanHidePin(true).SetPinIsHidden(true)
202 Вызывает RegisterInputConnection(&VoxelSize).SetCanHidePin(true).SetPinIsHidden(true)
203 Вызывает RegisterInputConnection(&IsoValue).SetCanHidePin(true).SetPinIsHidden(true)
204 Вызывает RegisterOutputConnection(&FloatVolume)
205 Вызывает RegisterOutputConnection(&FaceIndexVolume)
207 Записывает в DebugDrawRenderSettings.RenderType значение EDataflowDebugDrawRenderType::Shaded
208 Записывает в DebugDrawRenderSettings.bTranslucent значение false
209 Записывает в DebugDrawRenderSettings.Color значение FLinearColor::Green
210 Записывает в DebugDrawRenderSettings.LineWidthMultiplier значение 1.5f
```

<a id="sym-136587"></a>

## FCollectionToVolumeDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 213 · function

```
void FCollectionToVolumeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 213–278

```
215 Если (Out->IsA(&FloatVolume) || Out->IsA(&FaceIndexVolume))
217   Если (IsConnected(&Collection))
219     Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
220     Объявляет — const float InVoxelSize = GetValue(Context, &VoxelSize);
223     Объявляет — FDataflowVolume InReferenceVolume = GetValue(Context, &ReferenceVolume);
225     Если (InCollection.NumElements(FGeometryCollection::TransformGroup) > 0)
227       Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
229         Объявляет — const TManagedArray<FTransform3f>& BoneTransforms = InCollection.GetAttribute<FTransform3f>("Transform", FGeometryCollection::TransformGroup);
231         Объявляет — TArray<int32> TransformIndices;
232         Вызывает TransformIndices.AddUninitialized(BoneTransforms.Num())
234         Объявляет — int32 Idx = 0;
235         Перебор — for (int32& TransformIdx : TransformIndices)
237           Записывает в TransformIdx значение Idx++
240         Объявляет — FMeshDescription MeshDescription;
241         Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
242         Вызывает Attributes.Register()
244         Объявляет — FTransform TransformOut;
246         Вызывает ConvertToMeshDescription(MeshDescription, TransformOut, /*bCenterPivot*/true, *GeomCollection, BoneTransforms, TransformIndices)
248         Объявляет — FDataflowIntVolume OutFaceIndexVolume;
250         Объявляет — FDataflowFloatVolume OutVolume = FDataflowFloatVolume::CreateVolumeFromMeshDescription( MeshDescription, TransformOut, InVoxelSize, InReferenceVolume, OutputType, GridName, bUseWorldSpaceUnits, ExteriorBand, InteriorBand, ExteriorBandVoxels, InteriorBandVoxels, bFillInterior, bPreserveHoles, IsoValue, OutFaceIndexVolume);
267         Вызывает SetValue(Context, OutVolume, &FloatVolume)
268         Вызывает SetValue(Context, OutFaceIndexVolume, &FaceIndexVolume)
270         Завершает вызов без значения
275   Вызывает SetValue(Context, FDataflowFloatVolume(), &FloatVolume)
276   Вызывает SetValue(Context, FDataflowIntVolume(), &FaceIndexVolume)
```

<a id="sym-136588"></a>

## FVolumeToSpheresDataflowNode::FVolumeToSpheresDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 282 · function

```
FVolumeToSpheresDataflowNode::FVolumeToSpheresDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 282–294

```
283 Инициализирует — : FDataflowNode(InParam, InGuid)
285 Вызывает RegisterInputConnection(&FloatVolume)
286 Вызывает RegisterInputConnection(&MinSphereCount).SetCanHidePin(true).SetPinIsHidden(true)
287 Вызывает RegisterInputConnection(&MaxSphereCount).SetCanHidePin(true).SetPinIsHidden(true)
288 Вызывает RegisterInputConnection(&MinRadius).SetCanHidePin(true).SetPinIsHidden(true)
289 Вызывает RegisterInputConnection(&MaxRadius).SetCanHidePin(true).SetPinIsHidden(true)
290 Вызывает RegisterInputConnection(&IsoValue).SetCanHidePin(true).SetPinIsHidden(true)
291 Вызывает RegisterInputConnection(&InstanceCount).SetCanHidePin(true).SetPinIsHidden(true)
292 Вызывает RegisterOutputConnection(&Collection)
293 Вызывает RegisterOutputConnection(&Spheres)
```

<a id="sym-136589"></a>

## FVolumeToSpheresDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 296 · function

```
void FVolumeToSpheresDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 296–382

```
298 Если (Out->IsA(&Collection) || Out->IsA(&Spheres))
300   Если (IsConnected(&FloatVolume))
302     Объявляет — const FDataflowFloatVolume& InFloatVolume = GetValue(Context, &FloatVolume);
303     Объявляет — const int32 InMinSphereCount = GetValue(Context, &MinSphereCount);
304     Объявляет — const int32 InMaxSphereCount = GetValue(Context, &MaxSphereCount);
305     Объявляет — const float InMinRadius = GetValue(Context, &MinRadius);
306     Объявляет — const float InMaxRadius = GetValue(Context, &MaxRadius);
307     Объявляет — const float InIsoValue = GetValue(Context, &IsoValue);
308     Объявляет — const int32 InInstanceCount = GetValue(Context, &InstanceCount);
310     Объявляет — TArray<FVector> OutSphereCenters;
311     Объявляет — TArray<float> OutSphereRadii;
314     Вызывает InFloatVolume.VolumeToSpheres( InMinSphereCount, InMaxSphereCount, bOverlapping, InMinRadius, InMaxRadius, InIsoValue, InInstanceCount, OutSphereCenters, OutSphereRadii)
326     Объявляет — FManagedArrayCollection OutCollection;
328     Объявляет — const int32 NumSpheresFromSDF = OutSphereCenters.Num();
330     Если (NumSpheresFromSDF > 0)
333       Объявляет — static const FName SpheresGroup = "Spheres";
335       Объявляет — const int32 NumTransforms = OutCollection.NumElements(FGeometryCollection::TransformGroup);
336       Объявляет — const int32 NumSpheres = OutCollection.NumElements(SpheresGroup);
338       Вызывает OutCollection.AddElements(1, FGeometryCollection::TransformGroup)
339       Вызывает OutCollection.AddElements(NumSpheresFromSDF, SpheresGroup)
341       Объявляет — TManagedArray<FTransform>& Transform = OutCollection.AddAttribute<FTransform>("Transform", FGeometryCollection::TransformGroup);
342       Объявляет — TManagedArray<FString>& BoneName = OutCollection.AddAttribute<FString>("BoneName", FGeometryCollection::TransformGroup);
343       Объявляет — TManagedArray<FLinearColor>& BoneColor = OutCollection.AddAttribute<FLinearColor>("BoneColor", FGeometryCollection::TransformGroup);
344       Объявляет — TManagedArray<int32>& Parent = OutCollection.AddAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
345       Объявляет — TManagedArray<TSet<int32>>& Children = OutCollection.AddAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
346       Объявляет — TManagedArray<int32>& TransformToSphereIndex = OutCollection.AddAttribute<int32>("TransformToSphereIndex", FGeometryCollection::TransformGroup);
347       Объявляет — TManagedArray<int32>& BoneMap = OutCollection.AddAttribute<int32>("BoneMap", SpheresGroup);
348       Объявляет — TManagedArray<int32>& TransformIndex = OutCollection.AddAttribute<int32>("TransformIndex", SpheresGroup);
349       Объявляет — TManagedArray<FVector3f>& Center = OutCollection.AddAttribute<FVector3f>("Center", SpheresGroup);
350       Объявляет — TManagedArray<float>& Radius = OutCollection.AddAttribute<float>("Radius", SpheresGroup);
352       Записывает в Transform[NumTransforms] значение FTransform::Identity
353       Записывает в BoneName[NumTransforms] значение FString(TEXT("Spheres"))
354       Записывает в BoneColor[NumTransforms] значение FLinearColor(0.02f, 0.01f, 0.1f, 1.0f)
355       Записывает в Parent[NumTransforms] значение -1
356       Записывает в Children[NumTransforms] значение TSet<int32>()
357       Записывает в TransformToSphereIndex[NumTransforms] значение NumSpheres
359       Объявляет — TArray<FSphere> OutSpheres;
359       Вызывает OutSpheres.AddUninitialized(NumSpheresFromSDF)
361       Цикл — for (int32 Idx = 0; Idx < NumSpheresFromSDF; ++Idx)
363         Записывает в Center[NumSpheres + Idx] значение (FVector3f)OutSphereCenters[Idx]
364         Записывает в Radius[NumSpheres + Idx] значение OutSphereRadii[Idx]
366         Записывает в OutSpheres[Idx].Center значение OutSphereCenters[Idx]
367         Записывает в OutSpheres[Idx].W значение OutSphereRadii[Idx]
370       Записывает в TransformIndex[NumSpheres] значение NumTransforms
372       Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
373       Вызывает SetValue(Context, MoveTemp(OutSpheres), &Spheres)
375       Завершает вызов без значения
379   Вызывает SetValue(Context, FManagedArrayCollection(), &Collection)
380   Вызывает SetValue(Context, TArray<FSphere>(), &Spheres)
```

<a id="sym-136590"></a>

## FVolumeToSpheresDataflowNode_v2::FVolumeToSpheresDataflowNode_v2

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 386 · function

```
FVolumeToSpheresDataflowNode_v2::FVolumeToSpheresDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 386–402

```
387 Инициализирует — : FDataflowNode(InParam, InGuid)
389 Вызывает RegisterInputConnection(&FloatVolume)
390 Вызывает RegisterInputConnection(&MinSphereCount).SetCanHidePin(true).SetPinIsHidden(true)
391 Вызывает RegisterInputConnection(&MaxSphereCount).SetCanHidePin(true).SetPinIsHidden(true)
392 Вызывает RegisterInputConnection(&MinRadius).SetCanHidePin(true).SetPinIsHidden(true)
393 Вызывает RegisterInputConnection(&MaxRadius).SetCanHidePin(true).SetPinIsHidden(true)
394 Вызывает RegisterInputConnection(&IsoValue).SetCanHidePin(true).SetPinIsHidden(true)
395 Вызывает RegisterInputConnection(&InstanceCount).SetCanHidePin(true).SetPinIsHidden(true)
396 Вызывает RegisterInputConnection(&RandomSeed).SetCanHidePin(true).SetPinIsHidden(true)
397 Вызывает RegisterInputConnection(&Spread).SetCanHidePin(true).SetPinIsHidden(true)
398 Вызывает RegisterInputConnection(&MinNumberOfPointsPerVoxel).SetCanHidePin(true).SetPinIsHidden(true)
399 Вызывает RegisterInputConnection(&MaxNumberOfPointsPerVoxel).SetCanHidePin(true).SetPinIsHidden(true)
400 Вызывает RegisterOutputConnection(&Collection)
401 Вызывает RegisterOutputConnection(&Spheres)
```

<a id="sym-136591"></a>

## FVolumeToSpheresDataflowNode_v2::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 404 · function

```
void FVolumeToSpheresDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 404–499

```
406 Если (Out->IsA(&Collection) || Out->IsA(&Spheres))
408   Если (IsConnected(&FloatVolume))
410     Объявляет — const FDataflowFloatVolume& InFloatVolume = GetValue(Context, &FloatVolume);
411     Объявляет — const int32 InMinSphereCount = GetValue(Context, &MinSphereCount);
412     Объявляет — const int32 InMaxSphereCount = GetValue(Context, &MaxSphereCount);
413     Объявляет — const float InMinRadius = GetValue(Context, &MinRadius);
414     Объявляет — const float InMaxRadius = GetValue(Context, &MaxRadius);
415     Объявляет — const float InIsoValue = GetValue(Context, &IsoValue);
416     Объявляет — const int32 InInstanceCount = GetValue(Context, &InstanceCount);
417     Объявляет — const int32 InRandomSeed = GetValue(Context, &RandomSeed);
418     Объявляет — const float InSpread = GetValue(Context, &Spread);
419     Объявляет — const float InMinNumberOfPointsPerVoxel = GetValue(Context, &MinNumberOfPointsPerVoxel);
420     Объявляет — const float InMaxNumberOfPointsPerVoxel = GetValue(Context, &MaxNumberOfPointsPerVoxel);
422     Объявляет — TArray<FVector> OutSphereCenters;
423     Объявляет — TArray<float> OutSphereRadii;
426     Вызывает InFloatVolume.VolumeToSpheresImproved( InMinSphereCount, InMaxSphereCount, bOverlapping, InMinRadius, InMaxRadius, InIsoValue, InInstanceCount, InRandomSeed, ScatterType, InSpread, InMinNumberOfPointsPerVoxel, InMaxNumberOfPointsPerVoxel, OutSphereCenters, OutSphereRadii)
443     Объявляет — FManagedArrayCollection OutCollection;
445     Объявляет — const int32 NumSpheresFromSDF = OutSphereCenters.Num();
447     Если (NumSpheresFromSDF > 0)
450       Объявляет — static const FName SpheresGroup = "Spheres";
452       Объявляет — const int32 NumTransforms = OutCollection.NumElements(FGeometryCollection::TransformGroup);
453       Объявляет — const int32 NumSpheres = OutCollection.NumElements(SpheresGroup);
455       Вызывает OutCollection.AddElements(1, FGeometryCollection::TransformGroup)
456       Вызывает OutCollection.AddElements(NumSpheresFromSDF, SpheresGroup)
458       Объявляет — TManagedArray<FTransform>& Transform = OutCollection.AddAttribute<FTransform>("Transform", FGeometryCollection::TransformGroup);
459       Объявляет — TManagedArray<FString>& BoneName = OutCollection.AddAttribute<FString>("BoneName", FGeometryCollection::TransformGroup);
460       Объявляет — TManagedArray<FLinearColor>& BoneColor = OutCollection.AddAttribute<FLinearColor>("BoneColor", FGeometryCollection::TransformGroup);
461       Объявляет — TManagedArray<int32>& Parent = OutCollection.AddAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
462       Объявляет — TManagedArray<TSet<int32>>& Children = OutCollection.AddAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
463       Объявляет — TManagedArray<int32>& TransformToSphereIndex = OutCollection.AddAttribute<int32>("TransformToSphereIndex", FGeometryCollection::TransformGroup);
464       Объявляет — TManagedArray<int32>& BoneMap = OutCollection.AddAttribute<int32>("BoneMap", SpheresGroup);
465       Объявляет — TManagedArray<int32>& TransformIndex = OutCollection.AddAttribute<int32>("TransformIndex", SpheresGroup);
466       Объявляет — TManagedArray<FVector3f>& Center = OutCollection.AddAttribute<FVector3f>("Center", SpheresGroup);
467       Объявляет — TManagedArray<float>& Radius = OutCollection.AddAttribute<float>("Radius", SpheresGroup);
469       Записывает в Transform[NumTransforms] значение FTransform::Identity
470       Записывает в BoneName[NumTransforms] значение FString(TEXT("Spheres"))
471       Записывает в BoneColor[NumTransforms] значение FLinearColor(0.02f, 0.01f, 0.1f, 1.0f)
472       Записывает в Parent[NumTransforms] значение -1
473       Записывает в Children[NumTransforms] значение TSet<int32>()
474       Записывает в TransformToSphereIndex[NumTransforms] значение NumSpheres
476       Объявляет — TArray<FSphere> OutSpheres;
476       Вызывает OutSpheres.AddUninitialized(NumSpheresFromSDF)
478       Цикл — for (int32 Idx = 0; Idx < NumSpheresFromSDF; ++Idx)
480         Записывает в Center[NumSpheres + Idx] значение (FVector3f)OutSphereCenters[Idx]
481         Записывает в Radius[NumSpheres + Idx] значение OutSphereRadii[Idx]
483         Записывает в OutSpheres[Idx].Center значение OutSphereCenters[Idx]
484         Записывает в OutSpheres[Idx].W значение OutSphereRadii[Idx]
487       Записывает в TransformIndex[NumSpheres] значение NumTransforms
489       Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
490       Вызывает SetValue(Context, MoveTemp(OutSpheres), &Spheres)
492       Завершает вызов без значения
496   Вызывает SetValue(Context, FManagedArrayCollection(), &Collection)
497   Вызывает SetValue(Context, TArray<FSphere>(), &Spheres)
```

<a id="sym-136592"></a>

## FConvertVolumeDataflowNode::FConvertVolumeDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 503 · function

```
FConvertVolumeDataflowNode::FConvertVolumeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 503–514

```
504 Инициализирует — : FDataflowNode(InParam, InGuid)
506 Вызывает RegisterInputConnection(&FloatVolume)
507 Вызывает RegisterOutputConnection(&Collection)
508 Вызывает RegisterOutputConnection(&FloatVolume, &FloatVolume)
510 Записывает в DebugDrawRenderSettings.RenderType значение EDataflowDebugDrawRenderType::Shaded
511 Записывает в DebugDrawRenderSettings.bTranslucent значение false
512 Записывает в DebugDrawRenderSettings.Color значение FLinearColor::Green
513 Записывает в DebugDrawRenderSettings.LineWidthMultiplier значение 1.5f
```

<a id="sym-136593"></a>

## FConvertVolumeDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 516 · function

```
void FConvertVolumeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 516–606

```
518 Если (Out->IsA(&FloatVolume))
520   Если (IsConnected(&FloatVolume))
522     Если (ConvertTo == EDataflowVolumeConvertSDFTo::Volume)
524       Объявляет — const FDataflowFloatVolume& InFloatVolume = GetValue(Context, &FloatVolume);
526       Если (!(GridClass == EDataflowVolumeConvertSDFGridClass::NoChange && GridType == EDataflowVolumeConvertSDFGridType::NoChange))
529         Если (GridClass == EDataflowVolumeConvertSDFGridClass::SDFToFog)
531           Объявляет — FDataflowFloatVolume OutVolume = InFloatVolume.CovertSDFToFogVolume( bPruneTolerance, Tolerance, bFloodFillOutput, bActivateInteriror);
537           Вызывает SetValue(Context, MoveTemp(OutVolume), &FloatVolume)
539         Иначе
539           Если (GridClass == EDataflowVolumeConvertSDFGridClass::FogToSDF)
541             Объявляет — FDataflowFloatVolume OutVolume = InFloatVolume.CovertFogVolumeToSDF( FogIsoValue, bPruneTolerance, Tolerance, bFloodFillOutput, bActivateInteriror);
548             Вызывает SetValue(Context, MoveTemp(OutVolume), &FloatVolume)
551       Иначе
553         Вызывает SafeForwardInput(Context, &FloatVolume, &FloatVolume)
556       Вызывает SetValue(Context, FManagedArrayCollection(), &Collection)
558     Иначе
558       Если (ConvertTo == EDataflowVolumeConvertSDFTo::Collection)
560         Вызывает SetValue(Context, FDataflowFloatVolume(), &FloatVolume)
563     Завершает вызов без значения
566   Вызывает SetValue(Context, FDataflowFloatVolume(), &FloatVolume)
568 Иначе
568   Если (Out->IsA(&Collection))
570     Если (IsConnected(&FloatVolume))
572       Если (ConvertTo == EDataflowVolumeConvertSDFTo::Collection)
575         Объявляет — const FDataflowFloatVolume& InFloatVolume = GetValue(Context, &FloatVolume);
577         Объявляет — FMeshDescription OutMeshDescription;
579         Вызывает InFloatVolume.ConvertVolumeToMeshDescription( IsoValue, Adaptivity, OutMeshDescription)
584         Объявляет — FManagedArrayCollection OutCollection = FManagedArrayCollection();
586         Если (OutMeshDescription.Vertices().Num() > 0)
589           Объявляет — FGeometryCollection NewGeometryCollection = FGeometryCollection();
590           Вызывает FGeometryCollectionEngineConversion::AppendMeshDescription(&OutMeshDescription, FString(TEXT("TEST")), 0, FTransform().Identity, &NewGeometryCollection)
592           Вызывает NewGeometryCollection.CopyTo(&OutCollection)
595         Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
596         Вызывает SafeForwardInput(Context, &FloatVolume, &FloatVolume)
598         Завершает вызов без значения
600       Иначе
600         Если (ConvertTo == EDataflowVolumeConvertSDFTo::Volume)
602           Вызывает SetValue(Context, FManagedArrayCollection(), &Collection)
```

<a id="sym-136594"></a>

## FUniformVolumeScatterDataflowNode::FUniformVolumeScatterDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 610 · function

```
FUniformVolumeScatterDataflowNode::FUniformVolumeScatterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 610–620

```
611 Инициализирует — : FDataflowNode(InParam, InGuid)
613 Вызывает RegisterInputConnection(&FloatVolume)
614 Вызывает RegisterInputConnection(&MinNumberOfPoints).SetCanHidePin(true).SetPinIsHidden(true)
615 Вызывает RegisterInputConnection(&MaxNumberOfPoints).SetCanHidePin(true).SetPinIsHidden(true)
616 Вызывает RegisterInputConnection(&RandomSeed).SetCanHidePin(true).SetPinIsHidden(true)
617 Вызывает RegisterInputConnection(&IsoValue).SetCanHidePin(true).SetPinIsHidden(true)
618 Вызывает RegisterInputConnection(&Spread).SetCanHidePin(true).SetPinIsHidden(true)
619 Вызывает RegisterOutputConnection(&Points)
```

<a id="sym-136595"></a>

## FUniformVolumeScatterDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 622 · function

```
void FUniformVolumeScatterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 622–653

```
624 Если (Out->IsA(&Points))
626   Если (IsConnected(&FloatVolume))
628     Объявляет — const FDataflowFloatVolume& InFloatVolume = GetValue(Context, &FloatVolume);
629     Объявляет — const int32 InMinNumberOfPoints = GetValue(Context, &MinNumberOfPoints);
630     Объявляет — const int32 InMaxNumberOfPoints = GetValue(Context, &MaxNumberOfPoints);
631     Объявляет — const int32 InRandomSeed = GetValue(Context, &RandomSeed);
632     Объявляет — const float InIsoValue = GetValue(Context, &IsoValue);
633     Объявляет — const float InSpread = GetValue(Context, &Spread);
635     Объявляет — TArray<FVector> OutPoints;
638     Вызывает InFloatVolume.UniformVolumeScatter( InMinNumberOfPoints, InMaxNumberOfPoints, InRandomSeed, InIsoValue, InSpread, OutPoints)
646     Вызывает SetValue(Context, MoveTemp(OutPoints), &Points)
648     Завершает вызов без значения
651   Вызывает SetValue(Context, TArray<FVector>(), &Points)
```

<a id="sym-136596"></a>

## FDenseUniformVolumeScatterDataflowNode::FDenseUniformVolumeScatterDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 657 · function

```
FDenseUniformVolumeScatterDataflowNode::FDenseUniformVolumeScatterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 657–667

```
658 Инициализирует — : FDataflowNode(InParam, InGuid)
660 Вызывает RegisterInputConnection(&FloatVolume)
661 Вызывает RegisterInputConnection(&MinNumberOfPointsPerVoxel).SetCanHidePin(true).SetPinIsHidden(true)
662 Вызывает RegisterInputConnection(&MaxNumberOfPointsPerVoxel).SetCanHidePin(true).SetPinIsHidden(true)
663 Вызывает RegisterInputConnection(&RandomSeed).SetCanHidePin(true).SetPinIsHidden(true)
664 Вызывает RegisterInputConnection(&IsoValue).SetCanHidePin(true).SetPinIsHidden(true)
665 Вызывает RegisterInputConnection(&Spread).SetCanHidePin(true).SetPinIsHidden(true)
666 Вызывает RegisterOutputConnection(&Points)
```

<a id="sym-136597"></a>

## FDenseUniformVolumeScatterDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 669 · function

```
void FDenseUniformVolumeScatterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 669–700

```
671 Если (Out->IsA(&Points))
673   Если (IsConnected(&FloatVolume))
675     Объявляет — const FDataflowFloatVolume& InFloatVolume = GetValue(Context, &FloatVolume);
676     Объявляет — const float InMinNumberOfPointsPerVoxel = GetValue(Context, &MinNumberOfPointsPerVoxel);
677     Объявляет — const float InMaxNumberOfPointsPerVoxel = GetValue(Context, &MaxNumberOfPointsPerVoxel);
678     Объявляет — const int32 InRandomSeed = GetValue(Context, &RandomSeed);
679     Объявляет — const float InIsoValue = GetValue(Context, &IsoValue);
680     Объявляет — const float InSpread = GetValue(Context, &Spread);
682     Объявляет — TArray<FVector> OutPoints;
685     Вызывает InFloatVolume.DenseUniformVolumeScatter( InMinNumberOfPointsPerVoxel, InMaxNumberOfPointsPerVoxel, InRandomSeed, InIsoValue, InSpread, OutPoints)
693     Вызывает SetValue(Context, MoveTemp(OutPoints), &Points)
695     Завершает вызов без значения
698   Вызывает SetValue(Context, TArray<FVector>(), &Points)
```

<a id="sym-136598"></a>

## FNonUniformVolumeScatterDataflowNode::FNonUniformVolumeScatterDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 704 · function

```
FNonUniformVolumeScatterDataflowNode::FNonUniformVolumeScatterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 704–714

```
705 Инициализирует — : FDataflowNode(InParam, InGuid)
707 Вызывает RegisterInputConnection(&FloatVolume)
708 Вызывает RegisterInputConnection(&MinNumberOfPointsPerVoxel).SetCanHidePin(true).SetPinIsHidden(true)
709 Вызывает RegisterInputConnection(&MaxNumberOfPointsPerVoxel).SetCanHidePin(true).SetPinIsHidden(true)
710 Вызывает RegisterInputConnection(&RandomSeed).SetCanHidePin(true).SetPinIsHidden(true)
711 Вызывает RegisterInputConnection(&IsoValue).SetCanHidePin(true).SetPinIsHidden(true)
712 Вызывает RegisterInputConnection(&Spread).SetCanHidePin(true).SetPinIsHidden(true)
713 Вызывает RegisterOutputConnection(&Points)
```

<a id="sym-136599"></a>

## FNonUniformVolumeScatterDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 716 · function

```
void FNonUniformVolumeScatterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 716–747

```
718 Если (Out->IsA(&Points))
720   Если (IsConnected(&FloatVolume))
722     Объявляет — const FDataflowFloatVolume& InFloatVolume = GetValue(Context, &FloatVolume);
723     Объявляет — const float InMinNumberOfPointsPerVoxel = GetValue(Context, &MinNumberOfPointsPerVoxel);
724     Объявляет — const float InMaxNumberOfPointsPerVoxel = GetValue(Context, &MaxNumberOfPointsPerVoxel);
725     Объявляет — const int32 InRandomSeed = GetValue(Context, &RandomSeed);
726     Объявляет — const float InIsoValue = GetValue(Context, &IsoValue);
727     Объявляет — const float InSpread = GetValue(Context, &Spread);
729     Объявляет — TArray<FVector> OutPoints;
732     Вызывает InFloatVolume.NonUniformVolumeScatter( InMinNumberOfPointsPerVoxel, InMaxNumberOfPointsPerVoxel, InRandomSeed, InIsoValue, InSpread, OutPoints)
740     Вызывает SetValue(Context, MoveTemp(OutPoints), &Points)
742     Завершает вызов без значения
745   Вызывает SetValue(Context, TArray<FVector>(), &Points)
```

<a id="sym-136600"></a>

## FVolumeSampleToPointsDataflowNode::FVolumeSampleToPointsDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 751 · function

```
FVolumeSampleToPointsDataflowNode::FVolumeSampleToPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 751–760

```
752 Инициализирует — : FDataflowNode(InParam, InGuid)
754 Вызывает RegisterInputConnection(&Volume)
755 Вызывает RegisterInputConnection(&SamplePoints)
756 Вызывает RegisterOutputConnection(&OutArray)
757 Вызывает RegisterOutputConnection(&PointsCollection)
759 Вызывает SetOutTypeFromSampleType()
```

<a id="sym-136601"></a>

## FVolumeSampleToPointsDataflowNode::SetOutTypeFromSampleType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 762 · function

```
void FVolumeSampleToPointsDataflowNode::SetOutTypeFromSampleType()
```

AST · строки 762–792

```
764 Если (FDataflowOutput* Output = FindOutput(&OutArray))
766   Если (!Output->IsConnected())
768     Вызывает Output->UnlockType()
770     Выбор ветви — switch (SampleType)
772       Ветка EDataflowVolumeSampleType::Float
773         Вызывает SetOutputConcreteType<TArray<float>>(&OutArray)
774         Выходит из ближайшего цикла или switch — break;
775       Ветка EDataflowVolumeSampleType::Int
776         Вызывает SetOutputConcreteType<TArray<int32>>(&OutArray)
777         Выходит из ближайшего цикла или switch — break;
778       Ветка EDataflowVolumeSampleType::FloatVector
779         Вызывает SetOutputConcreteType<TArray<FVector>>(&OutArray)
780         Выходит из ближайшего цикла или switch — break;
781       Ветка default
782         Выходит из ближайшего цикла или switch — break;
785     Вызывает Output->LockType()
787   Иначе
789     Вызывает ensure(false)
```

<a id="sym-136602"></a>

## FVolumeSampleToPointsDataflowNode::OnPropertyChanged

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 794 · function

```
void FVolumeSampleToPointsDataflowNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 794–800

```
796 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FVolumeSampleToPointsDataflowNode, SampleType))
798   Вызывает SetOutTypeFromSampleType()
```

<a id="sym-136603"></a>

## FVolumeSampleToPointsDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 802 · function

```
void FVolumeSampleToPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 802–925

```
804 Если (Out->IsA(&OutArray) || Out->IsA(&PointsCollection))
806   Объявляет — const FDataflowOutput* OutArrayOutput = FindOutput(&OutArray);
808   Если (IsConnected(&Volume) && IsConnected(&SamplePoints))
811     Объявляет — const FDataflowVolume& InVolume = GetValue(Context, &Volume);
812     Объявляет — const TArray<FVector4>& InSamplePoints = GetValue(Context, &SamplePoints);
814     Объявляет — FManagedArrayCollection OutPointsCollection = FManagedArrayCollection();
815     Вызывает OutPointsCollection.AddGroup(FGeometryCollection::VerticesGroup)
817     Объявляет — const int32 NumPoints = InSamplePoints.Num();
818     Объявляет — TArray<FVector> Points;
819     Вызывает Points.AddUninitialized(NumPoints)
821     Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
823       Записывает в Points[Idx] значение FVector(InSamplePoints[Idx])
826     Объявляет — GeometryCollection::Facades::FPointsCollectionFacade PointsCollectionFacade(OutPointsCollection);
828     Если (SampleType == EDataflowVolumeSampleType::Float)
830       Если (const FDataflowFloatVolume* InFloatVolume = InVolume.Cast<FDataflowFloatVolume>())
832         Объявляет — TArray<float> OutValues;
833         Вызывает OutValues.AddUninitialized(NumPoints)
835         Вызывает InFloatVolume->VolumeSample(Points, OutValues)
837         Вызывает PointsCollectionFacade.AddPointsWithFloatAttribute(Points, FName(*Attribute), OutValues)
839         Вызывает SetValue(Context, MoveTemp(OutPointsCollection), &PointsCollection)
841         Если (OutArrayOutput)
843           Вызывает OutArrayOutput->SetValue<TArray<float>>(MoveTemp(OutValues), Context)
846         Завершает вызов без значения
848       Иначе
853     Иначе
853       Если (SampleType == EDataflowVolumeSampleType::Int)
856         Если (const FDataflowIntVolume* InIntVolume = InVolume.Cast<FDataflowIntVolume>())
858           Объявляет — TArray<int32> OutValues;
859           Вызывает OutValues.AddUninitialized(Points.Num())
861           Вызывает InIntVolume->VolumeSample(Points, OutValues)
863           Вызывает PointsCollectionFacade.AddPointsWithIntAttribute(Points, FName(*Attribute), OutValues)
865           Вызывает SetValue(Context, MoveTemp(OutPointsCollection), &PointsCollection)
867           Если (OutArrayOutput)
869             Вызывает OutArrayOutput->SetValue<TArray<int32>>(MoveTemp(OutValues), Context)
872           Завершает вызов без значения
874         Иначе
879       Иначе
879         Если (SampleType == EDataflowVolumeSampleType::FloatVector)
882           Если (const FDataflowFloatVectorVolume* InFloatVectorVolume = InVolume.Cast<FDataflowFloatVectorVolume>())
884             Объявляет — TArray<FVector> OutValues;
885             Вызывает OutValues.AddUninitialized(Points.Num())
887             Вызывает InFloatVectorVolume->VolumeSample(Points, OutValues)
889             Вызывает PointsCollectionFacade.AddPointsWithVectorAttribute(Points, FName(*Attribute), OutValues)
891             Вызывает SetValue(Context, MoveTemp(OutPointsCollection), &PointsCollection)
893             Если (OutArrayOutput)
895               Вызывает OutArrayOutput->SetValue<TArray<FVector>>(MoveTemp(OutValues), Context)
898             Завершает вызов без значения
900           Иначе
907   Если (OutArrayOutput)
909     Если (SampleType == EDataflowVolumeSampleType::Float)
911       Вызывает OutArrayOutput->SetValue<TArray<float>>(TArray<float>(), Context)
913     Иначе
913       Если (SampleType == EDataflowVolumeSampleType::Int)
915         Вызывает OutArrayOutput->SetValue<TArray<int32>>(TArray<int32>(), Context)
917       Иначе
917         Если (SampleType == EDataflowVolumeSampleType::FloatVector)
919           Вызывает OutArrayOutput->SetValue<TArray<FVector>>(TArray<FVector>(), Context)
922     Вызывает SetValue(Context, FManagedArrayCollection(), &PointsCollection)
```

<a id="sym-136604"></a>

## UE::Dataflow::Volume::AdjustBoundingBox

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 931 · function

```
void UE::Dataflow::Volume::AdjustBoundingBox(FBox & VolumeBoundingBox,FVector & Extent,const float VoxelSize,const float Scale)
```

AST · строки 931–948

```
934 Объявляет — const FVector NewMin = VolumeBoundingBox.GetCenter() - (VolumeBoundingBox.GetCenter() - VolumeBoundingBox.Min) * Scale;
935 Объявляет — const FVector NewMax = VolumeBoundingBox.GetCenter() + (VolumeBoundingBox.Max - VolumeBoundingBox.GetCenter()) * Scale;
937 Записывает в VolumeBoundingBox.Min значение NewMin
938 Записывает в VolumeBoundingBox.Max значение NewMax
940 Записывает в Extent значение 2.f * VolumeBoundingBox.GetExtent()
942 Объявляет — float X = Extent.X / VoxelSize;
942 Записывает в Extent.X значение ceil(X) * VoxelSize
943 Объявляет — float Y = Extent.Y / VoxelSize;
943 Записывает в Extent.Y значение ceil(Y) * VoxelSize
944 Объявляет — float Z = Extent.Z / VoxelSize;
944 Записывает в Extent.Z значение ceil(Z) * VoxelSize
946 Записывает в VolumeBoundingBox.Min значение VolumeBoundingBox.GetCenter() - 0.5f * Extent
947 Записывает в VolumeBoundingBox.Max значение VolumeBoundingBox.GetCenter() + 0.5f * Extent
```

<a id="sym-136605"></a>

## UE::Dataflow::Volume::GetSlicePoints

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 950 · function

```
TArray<FVector> UE::Dataflow::Volume::GetSlicePoints(const FBox & VolumeBoundingBox,const EDataflowVolumeSlicePlane Plane,const float VoxelSize,const float Offset)
```

AST · строки 950–1022

```
955 Объявляет — TArray<FVector> Points;
956 Объявляет — int32 NumPoints;
958 Объявляет — FVector Extent = 2.f * VolumeBoundingBox.GetExtent();
960 Объявляет — FVector Min = VolumeBoundingBox.Min;
961 Объявляет — FVector Max = VolumeBoundingBox.Max;
963 Если (Plane == EDataflowVolumeSlicePlane::XYPlane)
965   Объявляет — const int32 NumPointsX = int32(Extent.X / VoxelSize);
966   Объявляет — const int32 NumPointsY = int32(Extent.Y / VoxelSize);
967   Записывает в NumPoints значение NumPointsX * NumPointsY
969   Вызывает Points.AddUninitialized(NumPoints)
971   Объявляет — int32 Idx = 0;
972   Цикл — for (int32 IdxX = 0; IdxX < NumPointsX; ++IdxX)
974     Цикл — for (int32 IdxY = 0; IdxY < NumPointsY; ++IdxY)
976       Записывает в Points[Idx].X значение Min.X + float(IdxX) * VoxelSize
977       Записывает в Points[Idx].Y значение Min.Y + float(IdxY) * VoxelSize
978       Записывает в Points[Idx++].Z значение Max.Z - .5f * (1.f - Offset) * (Max.Z - Min.Z)
982 Иначе
982   Если (Plane == EDataflowVolumeSlicePlane::YZPlane)
984     Объявляет — const int32 NumPointsY = int32(Extent.Y / VoxelSize);
985     Объявляет — const int32 NumPointsZ = int32(Extent.Z / VoxelSize);
986     Записывает в NumPoints значение NumPointsY * NumPointsZ
988     Вызывает Points.AddUninitialized(NumPoints)
990     Объявляет — int32 Idx = 0;
991     Цикл — for (int32 IdxY = 0; IdxY < NumPointsY; ++IdxY)
993       Цикл — for (int32 IdxZ = 0; IdxZ < NumPointsZ; ++IdxZ)
995         Записывает в Points[Idx].X значение Max.X - .5f * (1.f - Offset) * (Max.X - Min.X)
996         Записывает в Points[Idx].Y значение Min.Y + float(IdxY) * VoxelSize
997         Записывает в Points[Idx++].Z значение Min.Z + float(IdxZ) * VoxelSize
1001   Иначе
1001     Если (Plane == EDataflowVolumeSlicePlane::ZXPlane)
1003       Объявляет — const int32 NumPointsZ = int32(Extent.Z / VoxelSize);
1004       Объявляет — const int32 NumPointsX = int32(Extent.X / VoxelSize);
1005       Записывает в NumPoints значение NumPointsZ * NumPointsX
1007       Вызывает Points.AddUninitialized(NumPoints)
1009       Объявляет — int32 Idx = 0;
1010       Цикл — for (int32 IdxZ = 0; IdxZ < NumPointsZ; ++IdxZ)
1012         Цикл — for (int32 IdxX = 0; IdxX < NumPointsX; ++IdxX)
1014           Записывает в Points[Idx].X значение Min.X + float(IdxX) * VoxelSize
1015           Записывает в Points[Idx].Y значение Max.Y - .5f * (1.f - Offset) * (Max.Y - Min.Y)
1016           Записывает в Points[Idx++].Z значение Min.Z + float(IdxZ) * VoxelSize
1021 Возвращает Points
```

<a id="sym-136606"></a>

## UE::Dataflow::Volume::GetInfraRedColorSpectrum

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1024 · function

```
TArray<FLinearColor> UE::Dataflow::Volume::GetInfraRedColorSpectrum()
```

AST · строки 1024–1039

```
1026 Объявляет — const int32 NumColors = 7;
1027 Объявляет — TArray<FLinearColor> Spectrum;
1028 Вызывает Spectrum.AddUninitialized(NumColors)
1030 Записывает в Spectrum[6] значение FLinearColor::Red
1031 Записывает в Spectrum[5] значение FLinearColor(FColor(255, 128, 0, 1))
1032 Записывает в Spectrum[4] значение FLinearColor::Yellow
1033 Записывает в Spectrum[3] значение FLinearColor::Green
1034 Записывает в Spectrum[2] значение FLinearColor::Blue
1035 Записывает в Spectrum[1] значение FLinearColor(FColor(64, 0, 128, 1))
1036 Записывает в Spectrum[0] значение FLinearColor(FColor(128, 0, 128, 1))
1038 Возвращает Spectrum
```

<a id="sym-136607"></a>

## FVolumeSliceDataflowNode::FVolumeSliceDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1042 · function

```
FVolumeSliceDataflowNode::FVolumeSliceDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 1042–1074

```
1043 Инициализирует — : FDataflowNode(InParam, InGuid)
1045 Объявляет — static const FName TypeDependencyGroup("Main");
1046 Вызывает RegisterInputConnection(&Volume) .SetTypeDependencyGroup(TypeDependencyGroup)
1048 Вызывает RegisterOutputConnection(&Volume, &Volume) .SetTypeDependencyGroup(TypeDependencyGroup)
1052 Объявляет — const int32 NumColors = 7;
1053 Объявляет — TArray<FLinearColor> Spectrum;
1054 Вызывает Spectrum.AddUninitialized(NumColors)
1056 Записывает в Spectrum[6] значение FLinearColor::Red
1057 Записывает в Spectrum[5] значение FLinearColor(FColor(255, 128, 0, 1))
1058 Записывает в Spectrum[4] значение FLinearColor::Yellow
1059 Записывает в Spectrum[3] значение FLinearColor::Green
1060 Записывает в Spectrum[2] значение FLinearColor::Blue
1061 Записывает в Spectrum[1] значение FLinearColor(FColor(64, 0, 128, 1))
1062 Записывает в Spectrum[0] значение FLinearColor(FColor(128, 0, 128, 1))
1064 Цикл — for (int32 Idx = 0; Idx < NumColors; ++Idx)
1066   Вызывает LinearColorRamp.GetCurves()[0].CurveToEdit->AddKey((float)Idx * 1.f / ((float)NumColors - 1.f), Spectrum[Idx].R)
1067   Вызывает LinearColorRamp.GetCurves()[1].CurveToEdit->AddKey((float)Idx * 1.f / ((float)NumColors - 1.f), Spectrum[Idx].G)
1068   Вызывает LinearColorRamp.GetCurves()[2].CurveToEdit->AddKey((float)Idx * 1.f / ((float)NumColors - 1.f), Spectrum[Idx].B)
1070 Вызывает LinearColorRamp.GetCurves()[3].CurveToEdit->AddKey(0.f, 1.f)
1073 Вызывает LinearColorRamp.OnColorCurveChangedDelegate.AddRaw(this, &FVolumeSliceDataflowNode::OnColorCurveChanged)
```

<a id="sym-136608"></a>

## FVolumeSliceDataflowNode::OnColorCurveChanged

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1076 · function

```
void FVolumeSliceDataflowNode::OnColorCurveChanged(TArray<FRichCurve * > Curves)
```

Передаёт управление Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1076–1079

```
1078 Вызывает Invalidate()
```

<a id="sym-136609"></a>

## FVolumeSliceDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1081 · function

```
void FVolumeSliceDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1081–1087

```
1083 Если (Out->IsA(&Volume))
1085   Вызывает ForwardInput(Context, &Volume, &Volume)
```

<a id="sym-136610"></a>

## FVolumeSliceDataflowNode::OnPropertyChanged

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1089 · function

```
void FVolumeSliceDataflowNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1089–1163

```
1091 Ветка препроцессора — #if WITH_EDITOR
1092   Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
1094   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FVolumeSliceDataflowNode, ColorRampType))
1096     Объявляет — TArray<FLinearColor> Spectrum;
1097     Объявляет — int32 NumColors = 0;
1099     Если (ColorRampType == EDataflowVolumeSliceRamp::InfraRed)
1101       Записывает в NumColors значение 7
1102       Вызывает Spectrum.AddUninitialized(NumColors)
1104       Записывает в Spectrum[0] значение FLinearColor(FColor(128, 0, 128, 1))
1105       Записывает в Spectrum[1] значение FLinearColor(FColor(64, 0, 128, 1))
1106       Записывает в Spectrum[2] значение FLinearColor::Blue
1107       Записывает в Spectrum[3] значение FLinearColor::Green
1108       Записывает в Spectrum[4] значение FLinearColor::Yellow
1109       Записывает в Spectrum[5] значение FLinearColor(FColor(255, 128, 0, 1))
1110       Записывает в Spectrum[6] значение FLinearColor::Red
1112     Иначе
1112       Если (ColorRampType == EDataflowVolumeSliceRamp::WhiteToRed)
1114         Записывает в NumColors значение 2
1115         Вызывает Spectrum.AddUninitialized(NumColors)
1117         Записывает в Spectrum[0] значение FLinearColor::White
1118         Записывает в Spectrum[1] значение FLinearColor::Red
1120       Иначе
1120         Если (ColorRampType == EDataflowVolumeSliceRamp::BlackBody)
1122           Записывает в NumColors значение 4
1123           Вызывает Spectrum.AddUninitialized(NumColors)
1125           Записывает в Spectrum[0] значение FLinearColor::White
1126           Записывает в Spectrum[1] значение FLinearColor::Yellow
1127           Записывает в Spectrum[2] значение FLinearColor::Red
1128           Записывает в Spectrum[3] значение FLinearColor::Black
1130         Иначе
1130           Если (ColorRampType == EDataflowVolumeSliceRamp::Grayscale)
1132             Записывает в NumColors значение 2
1133             Вызывает Spectrum.AddUninitialized(NumColors)
1135             Записывает в Spectrum[0] значение FLinearColor::Black
1136             Записывает в Spectrum[1] значение FLinearColor::White
1138           Иначе
1138             Если (ColorRampType == EDataflowVolumeSliceRamp::Custom)
1140               Записывает в NumColors значение 2
1141               Вызывает Spectrum.AddUninitialized(NumColors)
1143               Записывает в Spectrum[0] значение FLinearColor::Red
1144               Записывает в Spectrum[1] значение FLinearColor::Blue
1148     Цикл — for (int32 Idx = 0; Idx < 4; ++Idx)
1150       Вызывает LinearColorRamp.GetCurves()[Idx].CurveToEdit->Reset()
1153     Цикл — for (int32 Idx = 0; Idx < NumColors; ++Idx)
1155       Вызывает LinearColorRamp.GetCurves()[0].CurveToEdit->AddKey((float)Idx * 1.f / ((float)NumColors - 1.f), Spectrum[Idx].R)
1156       Вызывает LinearColorRamp.GetCurves()[1].CurveToEdit->AddKey((float)Idx * 1.f / ((float)NumColors - 1.f), Spectrum[Idx].G)
1157       Вызывает LinearColorRamp.GetCurves()[2].CurveToEdit->AddKey((float)Idx * 1.f / ((float)NumColors - 1.f), Spectrum[Idx].B)
1159     Вызывает LinearColorRamp.GetCurves()[3].CurveToEdit->AddKey(0.f, 1.f)
```

<a id="sym-136611"></a>

## FVolumeSliceDataflowNode::CanDebugDrawViewMode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1166 · function

```
bool FVolumeSliceDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Результат определяет оператор == для левого операнда ViewModeName и правого операнда UE::Dataflow::FDataflowConstruction3DViewMode::Name.

AST · строки 1166–1169

```
1168 Возвращает ViewModeName == UE::Dataflow::FDataflowConstruction3DViewMode::Name
```

<a id="sym-136612"></a>

## FVolumeSliceDataflowNode::DebugDraw

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1171 · function

```
void FVolumeSliceDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 1171–1264

```
1173 Объявляет — using namespace UE::Dataflow::Overlay;
1175 Если (DebugDrawParameters.bNodeIsSelected || DebugDrawParameters.bNodeIsPinned)
1177   Если (IsConnected(&Volume))
1179     Если (bVisualize)
1181       Объявляет — const FDataflowVolume& InVolume = GetValue(Context, &Volume);
1182       Если (const FDataflowFloatVolume* InFloatVolume = InVolume.Cast<FDataflowFloatVolume>())
1184         Объявляет — const float VoxelSize = InFloatVolume->GetVoxelSize()[0];
1185         Объявляет — FBox VolumeBoundingBox = InFloatVolume->GetVolumeBoundingBox();
1187         Объявляет — FVector Extent;
1188         Вызывает UE::Dataflow::Volume::AdjustBoundingBox(VolumeBoundingBox, Extent, VoxelSize, BoundingBoxScale)
1190         Объявляет — TArray<FVector> SamplePoints = UE::Dataflow::Volume::GetSlicePoints(VolumeBoundingBox, Plane, VoxelSize, Offset);
1193         Объявляет — TArray<float> SampledValues;
1194         Вызывает SampledValues.AddUninitialized(SamplePoints.Num())
1196         Вызывает InFloatVolume->VolumeSample(SamplePoints, SampledValues)
1198         Вызывает DataflowRenderingInterface.SetWorldPriority()
1201         Вызывает DataflowRenderingInterface.SetColor(FLinearColor::Gray)
1202         Вызывает DataflowRenderingInterface.DrawBox(0.5 * Extent, FQuat::Identity, VolumeBoundingBox.GetCenter(), 1.f)
1204         Цикл — for (int32 Idx = 0; Idx < SamplePoints.Num(); ++Idx)
1206           Объявляет — const float SampledValue = FMath::Clamp(SampledValues[Idx], Range.X, Range.Y);
1208           Объявляет — float Progress = ((Range.Y - Range.X) != 0) ? (1.f - (Range.Y - SampledValue) / (Range.Y - Range.X)) : 0.0f;
1211           Если (bInvertColorRamp)
1213             Записывает в Progress значение 1.f - Progress
1215           Объявляет — const FLinearColor Color = LinearColorRamp.GetLinearColorValue(Progress);
1217           Вызывает DataflowRenderingInterface.SetColor(Color)
1218           Вызывает DataflowRenderingInterface.DrawPoint(SamplePoints[Idx])
1221       Иначе
1221         Если (const FDataflowFloatVectorVolume* InFloatVectorVolume = InVolume.Cast<FDataflowFloatVectorVolume>())
1223           Объявляет — const float VoxelSize = InFloatVectorVolume->GetVoxelSize()[0];
1224           Объявляет — FBox VolumeBoundingBox = InFloatVectorVolume->GetVolumeBoundingBox();
1226           Объявляет — FVector Extent;
1227           Вызывает UE::Dataflow::Volume::AdjustBoundingBox(VolumeBoundingBox, Extent, VoxelSize, BoundingBoxScale)
1229           Объявляет — TArray<FVector> SamplePoints = UE::Dataflow::Volume::GetSlicePoints(VolumeBoundingBox, Plane, VoxelSize, Offset);
1232           Объявляет — TArray<FVector> SampledValues;
1233           Вызывает SampledValues.AddUninitialized(SamplePoints.Num())
1235           Вызывает InFloatVectorVolume->VolumeSample(SamplePoints, SampledValues)
1237           Вызывает DataflowRenderingInterface.SetWorldPriority()
1238           Вызывает DataflowRenderingInterface.SetPointSize(PointScale)
1239           Вызывает DataflowRenderingInterface.SetLineWidth(LineWidth)
1242           Вызывает DataflowRenderingInterface.SetColor(FLinearColor::Gray)
1243           Вызывает DataflowRenderingInterface.DrawBox(0.5 * Extent, FQuat::Identity, VolumeBoundingBox.GetCenter(), 1.f)
1246           Если (InFloatVectorVolume->GetVectorType() == "Covariant")
1248             Цикл — for (int32 Idx = 0; Idx < SamplePoints.Num(); ++Idx)
1250               Если (SampledValues[Idx].Length() > MinLength)
1252                 Вызывает DataflowRenderingInterface.SetColor(VectorColor)
1253                 Вызывает DataflowRenderingInterface.DrawLine(SamplePoints[Idx], SamplePoints[Idx] + VectorScale * SampledValues[Idx])
1255                 Вызывает DataflowRenderingInterface.SetColor(PointColor)
1256                 Вызывает DataflowRenderingInterface.DrawPoint(SamplePoints[Idx])
```

<a id="sym-136613"></a>

## FVolumeAnalysisDataflowNode::FVolumeAnalysisDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1269 · function

```
FVolumeAnalysisDataflowNode::FVolumeAnalysisDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 1269–1278

```
1270 Инициализирует — : FDataflowNode(InParam, InGuid)
1272 Вызывает RegisterInputConnection(&Volume)
1273 Вызывает RegisterInputConnection(&MaskVolume)
1274 Вызывает RegisterOutputConnection(&OutVolume)
1275 Вызывает RegisterOutputConnection(&MaskVolume, &MaskVolume)
1277 Вызывает SetOutTypeFromOperator()
```

<a id="sym-136614"></a>

## FVolumeAnalysisDataflowNode::SetOutTypeFromOperator

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1280 · function

```
void FVolumeAnalysisDataflowNode::SetOutTypeFromOperator()
```

AST · строки 1280–1310

```
1282 Если (FDataflowOutput* Output = FindOutput(&OutVolume))
1284   Если (!Output->IsConnected())
1286     Вызывает Output->UnlockType()
1288     Если (Operator == EDataflowVolumeAnalysisOperator::Gradient || Operator == EDataflowVolumeAnalysisOperator::ClosestPoint || Operator == EDataflowVolumeAnalysisOperator::Curl || Operator == EDataflowVolumeAnalysisOperator::Normalize)
1293       Вызывает SetOutputConcreteType<FDataflowFloatVectorVolume>(&OutVolume)
1295     Иначе
1295       Если (Operator == EDataflowVolumeAnalysisOperator::Curvature || Operator == EDataflowVolumeAnalysisOperator::Laplacian || Operator == EDataflowVolumeAnalysisOperator::Divergence || Operator == EDataflowVolumeAnalysisOperator::Magnitude)
1300         Вызывает SetOutputConcreteType<FDataflowFloatVolume>(&OutVolume)
1303     Вызывает Output->LockType()
1305   Иначе
1307     Вызывает ensure(false)
```

<a id="sym-136615"></a>

## FVolumeAnalysisDataflowNode::OnPropertyChanged

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1312 · function

```
void FVolumeAnalysisDataflowNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1312–1318

```
1314 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FVolumeAnalysisDataflowNode, Operator))
1316   Вызывает SetOutTypeFromOperator()
```

<a id="sym-136616"></a>

## FVolumeAnalysisDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1320 · function

```
void FVolumeAnalysisDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1320–1438

```
1322 Если (Out->IsA(&OutVolume))
1324   Объявляет — const FDataflowOutput* VolumeOutput = FindOutput(&OutVolume);
1326   Если (VolumeOutput)
1328     Если (IsConnected(&Volume))
1330       Объявляет — FDataflowBoolVolume* InMaskVolumePtr = nullptr;
1331       Если (IsConnected(&MaskVolume))
1333         Объявляет — FDataflowBoolVolume InMaskVolume = GetValue(Context, &MaskVolume);
1334         Записывает в InMaskVolumePtr значение &InMaskVolume
1337       Объявляет — const FDataflowVolume& InVolume = GetValue(Context, &Volume);
1338       Если (InVolume.GetNumActiveVoxels(0.f, false))
1340         Если (const FDataflowFloatVolume* InFloatVolume = InVolume.Cast<FDataflowFloatVolume>())
1343           Если (Operator == EDataflowVolumeAnalysisOperator::Gradient)
1345             Объявляет — FDataflowFloatVectorVolume GradientVolume = InFloatVolume->ComputeGradient(OutputName, CustomName, InMaskVolumePtr);
1346             Вызывает VolumeOutput->SetValue<FDataflowFloatVectorVolume>(MoveTemp(GradientVolume), Context)
1348             Завершает вызов без значения
1351           Иначе
1351             Если (Operator == EDataflowVolumeAnalysisOperator::Curvature)
1353               Объявляет — FDataflowFloatVolume CurvatureVolume = InFloatVolume->ComputeCurvature(OutputName, CustomName, InMaskVolumePtr);
1354               Вызывает VolumeOutput->SetValue<FDataflowFloatVolume>(MoveTemp(CurvatureVolume), Context)
1356               Завершает вызов без значения
1359             Иначе
1359               Если (Operator == EDataflowVolumeAnalysisOperator::Laplacian)
1361                 Объявляет — FDataflowFloatVolume LaplacianVolume = InFloatVolume->ComputeLaplacian(OutputName, CustomName, InMaskVolumePtr);
1362                 Вызывает VolumeOutput->SetValue<FDataflowFloatVolume>(MoveTemp(LaplacianVolume), Context)
1364                 Завершает вызов без значения
1367               Иначе
1367                 Если (Operator == EDataflowVolumeAnalysisOperator::ClosestPoint)
1369                   Объявляет — FDataflowFloatVectorVolume ClosestPointVolume = InFloatVolume->ComputeClosestPoint(OutputName, CustomName, InMaskVolumePtr);
1370                   Вызывает VolumeOutput->SetValue<FDataflowFloatVectorVolume>(MoveTemp(ClosestPointVolume), Context)
1372                   Завершает вызов без значения
1375         Иначе
1375           Если (const FDataflowFloatVectorVolume* InFloatVectorVolume = InVolume.Cast<FDataflowFloatVectorVolume>())
1378             Если (Operator == EDataflowVolumeAnalysisOperator::Divergence)
1380               Объявляет — FDataflowFloatVolume DivergenceVolume = InFloatVectorVolume->ComputeDivergence(OutputName, CustomName);
1382               Вызывает VolumeOutput->SetValue<FDataflowFloatVolume>(MoveTemp(DivergenceVolume), Context)
1384               Завершает вызов без значения
1387             Иначе
1387               Если (Operator == EDataflowVolumeAnalysisOperator::Curl)
1389                 Объявляет — FDataflowFloatVectorVolume CurlVolume = InFloatVectorVolume->ComputeCurl(OutputName, CustomName);
1391                 Вызывает VolumeOutput->SetValue<FDataflowFloatVectorVolume>(MoveTemp(CurlVolume), Context)
1393                 Завершает вызов без значения
1396               Иначе
1396                 Если (Operator == EDataflowVolumeAnalysisOperator::Magnitude)
1398                   Объявляет — FDataflowFloatVolume LengthVolume = InFloatVectorVolume->ComputeMagnitude(OutputName, CustomName);
1399                   Вызывает VolumeOutput->SetValue<FDataflowFloatVolume>(MoveTemp(LengthVolume), Context)
1401                   Завершает вызов без значения
1404                 Иначе
1404                   Если (Operator == EDataflowVolumeAnalysisOperator::Normalize)
1406                     Объявляет — FDataflowFloatVectorVolume NormalVolume = InFloatVectorVolume->ComputeNormalize(OutputName, CustomName);
1407                     Вызывает VolumeOutput->SetValue<FDataflowFloatVectorVolume>(MoveTemp(NormalVolume), Context)
1409                     Завершает вызов без значения
1415     Если (Operator == EDataflowVolumeAnalysisOperator::Gradient || Operator == EDataflowVolumeAnalysisOperator::ClosestPoint || Operator == EDataflowVolumeAnalysisOperator::Curl || Operator == EDataflowVolumeAnalysisOperator::Normalize)
1420       Вызывает VolumeOutput->SetValue<FDataflowFloatVectorVolume>(FDataflowFloatVectorVolume(), Context)
1422     Иначе
1422       Если (Operator == EDataflowVolumeAnalysisOperator::Curvature || Operator == EDataflowVolumeAnalysisOperator::Laplacian || Operator == EDataflowVolumeAnalysisOperator::Divergence || Operator == EDataflowVolumeAnalysisOperator::Magnitude)
1427         Вызывает VolumeOutput->SetValue<FDataflowFloatVolume>(FDataflowFloatVolume(), Context)
1431 Иначе
1431   Если (Out->IsA(&MaskVolume))
1433     Если (IsConnected(&MaskVolume))
1435       Вызывает SafeForwardInput(Context, &MaskVolume, &MaskVolume)
```

<a id="sym-136617"></a>

## FVolumeCombineDataflowNode::FVolumeCombineDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1442 · function

```
FVolumeCombineDataflowNode::FVolumeCombineDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 1442–1455

```
1443 Инициализирует — : FDataflowNode(InParam, InGuid)
1445 Вызывает RegisterInputConnection(&FloatVolumeA)
1446 Вызывает RegisterInputConnection(&FloatVolumeB)
1447 Вызывает RegisterInputConnection(&MultiplierA).SetCanHidePin(true).SetPinIsHidden(true)
1448 Вызывает RegisterInputConnection(&MultiplierB).SetCanHidePin(true).SetPinIsHidden(true)
1449 Вызывает RegisterOutputConnection(&FloatVolume)
1451 Записывает в DebugDrawRenderSettings.RenderType значение EDataflowDebugDrawRenderType::Wireframe
1452 Записывает в DebugDrawRenderSettings.bTranslucent значение false
1453 Записывает в DebugDrawRenderSettings.Color значение FLinearColor(FColor::Cyan)
1454 Записывает в DebugDrawRenderSettings.LineWidthMultiplier значение 1.5f
```

<a id="sym-136618"></a>

## FVolumeCombineDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1457 · function

```
void FVolumeCombineDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1457–1491

```
1459 Если (Out->IsA(&FloatVolume))
1461   Если (IsConnected(&FloatVolumeA) && IsConnected(&FloatVolumeB))
1463     Объявляет — FDataflowFloatVolume InFloatVolumeA = GetValue(Context, &FloatVolumeA);
1464     Объявляет — FDataflowFloatVolume InFloatVolumeB = GetValue(Context, &FloatVolumeB);
1466     Если (bFlipInputs)
1468       Записывает в InFloatVolumeA значение GetValue(Context, &FloatVolumeB)
1469       Записывает в InFloatVolumeB значение GetValue(Context, &FloatVolumeA)
1472     Объявляет — const float InMultiplierA = GetValue(Context, &MultiplierA);
1473     Объявляет — const float InMultiplierB = GetValue(Context, &MultiplierB);
1475     Объявляет — FDataflowFloatVolume OutVolume = InFloatVolumeA.VolumeCombine( InFloatVolumeB, Operation, InMultiplierA, InMultiplierB, Resample, Interpolation, bPruneDegenerateTiles, PruneTol);
1485     Вызывает SetValue(Context, MoveTemp(OutVolume), &FloatVolume)
1486     Завершает вызов без значения
1489   Вызывает SetValue(Context, FDataflowFloatVolume(), &FloatVolume)
```

<a id="sym-136619"></a>

## DataflowVolumeNodes::Private::UpdateVolumeTextureFromVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1497 · function

```
void DataflowVolumeNodes::Private::UpdateVolumeTextureFromVolume(UVolumeTexture * InVolumeTexture,const FDataflowVolume & InVolume)
```

AST · строки 1497–1515

```
1499 Если (!InVolumeTexture)
1501   Завершает вызов без значения
1504 Ветка препроцессора — #if WITH_EDITOR
1505   Вызывает InVolumeTexture->PreEditChange(nullptr)
1507   Если (!InVolume.CreateVolumeTexture(InVolumeTexture))
1509     Завершает вызов без значения
1511   Вызывает InVolumeTexture->UpdateResource()
1513   Вызывает InVolumeTexture->PostEditChange()
```

<a id="sym-136620"></a>

## FVolumeTextureTerminalNode::FVolumeTextureTerminalNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1518 · function

```
FVolumeTextureTerminalNode::FVolumeTextureTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 1518–1530

```
1519 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
1521 Объявляет — static const FName MainTypeGroup("Main");
1523 Вызывает RegisterInputConnection(&Volume) .SetTypeDependencyGroup(MainTypeGroup)
1526 Вызывает RegisterInputConnection(&VolumeTextureAsset)
1528 Вызывает RegisterOutputConnection(&Volume, &Volume) .SetTypeDependencyGroup(MainTypeGroup)
```

<a id="sym-136621"></a>

## FVolumeTextureTerminalNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1532 · function

```
void FVolumeTextureTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

Передаёт управление ForwardInput с аргументами Context, &Volume, &Volume. Сам вызов записан как отдельная инструкция.

AST · строки 1532–1535

```
1534 Вызывает ForwardInput(Context, &Volume, &Volume)
```

<a id="sym-136622"></a>

## FVolumeTextureTerminalNode::SetAssetValue

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1538 · function

```
void FVolumeTextureTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 1538–1559

```
1540 Объявляет — UVolumeTexture* AssetToSet = Cast<UVolumeTexture>(Asset.Get());
1541 Если (!AssetToSet)
1543   Записывает в AssetToSet значение GetValue(Context, &VolumeTextureAsset)
1546 Если (AssetToSet)
1548   Объявляет — const FDataflowVolume& InVolume = GetValue(Context, &Volume);
1550   Если (InVolume.GetNumActiveVoxels(0.f, false) > 0)
1552     Вызывает DataflowVolumeNodes::Private::UpdateVolumeTextureFromVolume(AssetToSet, InVolume)
1554   Иначе
1556     Вызывает Context.Warning(TEXT("Volume doesn't contain data, VolumeTexture will be empty."))
```

<a id="sym-136623"></a>

## FVolumeToSpheresWithRelaxationDataflowNode::FVolumeToSpheresWithRelaxationDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1563 · function

```
FVolumeToSpheresWithRelaxationDataflowNode::FVolumeToSpheresWithRelaxationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 1563–1578

```
1564 Инициализирует — : FDataflowNode(InParam, InGuid)
1566 Вызывает RegisterInputConnection(&FloatVolume)
1567 Вызывает RegisterInputConnection(&PointCount).SetCanHidePin(true).SetPinIsHidden(true)
1568 Вызывает RegisterInputConnection(&ScatterRandomSeed).SetCanHidePin(true).SetPinIsHidden(true)
1569 Вызывает RegisterInputConnection(&Spread).SetCanHidePin(true).SetPinIsHidden(true)
1570 Вызывает RegisterInputConnection(&MinRadius).SetCanHidePin(true).SetPinIsHidden(true)
1571 Вызывает RegisterInputConnection(&MaxRadius).SetCanHidePin(true).SetPinIsHidden(true)
1572 Вызывает RegisterInputConnection(&RandomSeed).SetCanHidePin(true).SetPinIsHidden(true)
1573 Вызывает RegisterInputConnection(&IsoValue).SetCanHidePin(true).SetPinIsHidden(true)
1574 Вызывает RegisterInputConnection(&Steps).SetCanHidePin(true).SetPinIsHidden(true)
1575 Вызывает RegisterInputConnection(&StepScalar).SetCanHidePin(true).SetPinIsHidden(true)
1576 Вызывает RegisterInputConnection(&DistanceThreshold).SetCanHidePin(true).SetPinIsHidden(true)
1577 Вызывает RegisterOutputConnection(&Spheres)
```

<a id="sym-136624"></a>

## FVolumeToSpheresWithRelaxationDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.cpp, строка 1580 · function

```
void FVolumeToSpheresWithRelaxationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1580–1620

```
1582 Если (Out->IsA(&Spheres))
1584   Объявляет — TArray<FSphere> OutSpheres;
1586   Если (IsConnected(&FloatVolume))
1588     Объявляет — const FDataflowFloatVolume& InFloatVolume = GetValue(Context, &FloatVolume);
1589     Объявляет — const int32 InPointCount = GetValue(Context, &PointCount);
1590     Объявляет — const int32 InScatterRandomSeed = GetValue(Context, &ScatterRandomSeed);
1591     Объявляет — const float InSpread = GetValue(Context, &Spread);
1592     Объявляет — const float InMinRadius = GetValue(Context, &MinRadius);
1593     Объявляет — const float InMaxRadius = GetValue(Context, &MaxRadius);
1594     Объявляет — const int32 InRandomSeed = GetValue(Context, &RandomSeed);
1595     Объявляет — const float InIsoValue = GetValue(Context, &IsoValue);
1596     Объявляет — const int32 InSteps = GetValue(Context, &Steps);
1597     Объявляет — const float InStepScalar = GetValue(Context, &StepScalar);
1598     Объявляет — const float InDistanceThreshold = GetValue(Context, &DistanceThreshold);
1601     Вызывает InFloatVolume.VolumeToSpheresWithRelaxation( InPointCount, InScatterRandomSeed, InMinRadius, InMaxRadius, InRandomSeed, InIsoValue, InSpread, bRemoveEmbededSpheres, bApplyRelaxation, InSteps, InStepScalar, bCorrectAgainstSurface, InDistanceThreshold, OutSpheres)
1618   Вызывает SetValue(Context, MoveTemp(OutSpheres), &Spheres)
```

<a id="sym-136625"></a>

## FMakeSDFSphereDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 56 · prototype

```
void FMakeSDFSphereDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136579)

<a id="sym-136626"></a>

## FMakeSDFSphereDataflowNode::FMakeSDFSphereDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 59 · prototype

```
FMakeSDFSphereDataflowNode::FMakeSDFSphereDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136578)

<a id="sym-136627"></a>

## FMakeSDFCubeDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 99 · prototype

```
void FMakeSDFCubeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136581)

<a id="sym-136628"></a>

## FMakeSDFCubeDataflowNode::FMakeSDFCubeDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 102 · prototype

```
FMakeSDFCubeDataflowNode::FMakeSDFCubeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136580)

<a id="sym-136629"></a>

## FMakeSDFPlatonicSolidDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 146 · prototype

```
void FMakeSDFPlatonicSolidDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136583)

<a id="sym-136630"></a>

## FMakeSDFPlatonicSolidDataflowNode::FMakeSDFPlatonicSolidDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 149 · prototype

```
FMakeSDFPlatonicSolidDataflowNode::FMakeSDFPlatonicSolidDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136582)

<a id="sym-136631"></a>

## FVolumeInfoDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 171 · prototype

```
void FVolumeInfoDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136585)

<a id="sym-136632"></a>

## FVolumeInfoDataflowNode::FVolumeInfoDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 174 · prototype

```
FVolumeInfoDataflowNode::FVolumeInfoDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136584)

<a id="sym-136633"></a>

## FCollectionToVolumeDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 263 · prototype

```
void FCollectionToVolumeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136587)

<a id="sym-136634"></a>

## FCollectionToVolumeDataflowNode::FCollectionToVolumeDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 266 · prototype

```
FCollectionToVolumeDataflowNode::FCollectionToVolumeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136586)

<a id="sym-136635"></a>

## FVolumeToSpheresDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 325 · prototype

```
void FVolumeToSpheresDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136589)

<a id="sym-136636"></a>

## FVolumeToSpheresDataflowNode::FVolumeToSpheresDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 328 · prototype

```
FVolumeToSpheresDataflowNode::FVolumeToSpheresDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136588)

<a id="sym-136637"></a>

## FVolumeToSpheresDataflowNode_v2::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 405 · prototype

```
void FVolumeToSpheresDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136591)

<a id="sym-136638"></a>

## FVolumeToSpheresDataflowNode_v2::FVolumeToSpheresDataflowNode_v2

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 408 · prototype

```
FVolumeToSpheresDataflowNode_v2::FVolumeToSpheresDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136590)

<a id="sym-136639"></a>

## FConvertVolumeDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 470 · prototype

```
void FConvertVolumeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136593)

<a id="sym-136640"></a>

## FConvertVolumeDataflowNode::FConvertVolumeDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 473 · prototype

```
FConvertVolumeDataflowNode::FConvertVolumeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136592)

<a id="sym-136641"></a>

## FUniformVolumeScatterDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 519 · prototype

```
void FUniformVolumeScatterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136595)

<a id="sym-136642"></a>

## FUniformVolumeScatterDataflowNode::FUniformVolumeScatterDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 522 · prototype

```
FUniformVolumeScatterDataflowNode::FUniformVolumeScatterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136594)

<a id="sym-136643"></a>

## FDenseUniformVolumeScatterDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 572 · prototype

```
void FDenseUniformVolumeScatterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136597)

<a id="sym-136644"></a>

## FDenseUniformVolumeScatterDataflowNode::FDenseUniformVolumeScatterDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 575 · prototype

```
FDenseUniformVolumeScatterDataflowNode::FDenseUniformVolumeScatterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136596)

<a id="sym-136645"></a>

## FNonUniformVolumeScatterDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 626 · prototype

```
void FNonUniformVolumeScatterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136599)

<a id="sym-136646"></a>

## FNonUniformVolumeScatterDataflowNode::FNonUniformVolumeScatterDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 629 · prototype

```
FNonUniformVolumeScatterDataflowNode::FNonUniformVolumeScatterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136598)

<a id="sym-136647"></a>

## FVolumeSampleToPointsDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 668 · prototype

```
void FVolumeSampleToPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136603)

<a id="sym-136648"></a>

## FVolumeSampleToPointsDataflowNode::FVolumeSampleToPointsDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 671 · prototype

```
FVolumeSampleToPointsDataflowNode::FVolumeSampleToPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136600)

<a id="sym-136649"></a>

## FVolumeSampleToPointsDataflowNode::SetOutTypeFromSampleType

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 673 · prototype

```
void FVolumeSampleToPointsDataflowNode::SetOutTypeFromSampleType()
```

[Разбор связанной реализации](symbols-0137.md#sym-136601)

<a id="sym-136650"></a>

## FVolumeSampleToPointsDataflowNode::OnPropertyChanged

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 674 · prototype

```
void FVolumeSampleToPointsDataflowNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0137.md#sym-136602)

<a id="sym-136651"></a>

## FVolumeSliceDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 743 · prototype

```
void FVolumeSliceDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136609)

<a id="sym-136652"></a>

## FVolumeSliceDataflowNode::OnPropertyChanged

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 744 · prototype

```
void FVolumeSliceDataflowNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0137.md#sym-136610)

<a id="sym-136653"></a>

## FVolumeSliceDataflowNode::CanDebugDraw

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 747 · function

```
bool FVolumeSliceDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 747–750

```
749 Возвращает true
```

<a id="sym-136654"></a>

## FVolumeSliceDataflowNode::CanDebugDrawViewMode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 751 · prototype

```
bool FVolumeSliceDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136611)

<a id="sym-136655"></a>

## FVolumeSliceDataflowNode::DebugDraw

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 752 · prototype

```
void FVolumeSliceDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136612)

<a id="sym-136656"></a>

## FVolumeSliceDataflowNode::OnColorCurveChanged

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 755 · prototype

```
void FVolumeSliceDataflowNode::OnColorCurveChanged(TArray<FRichCurve * > Curves)
```

[Разбор связанной реализации](symbols-0137.md#sym-136608)

<a id="sym-136657"></a>

## FVolumeSliceDataflowNode::FVolumeSliceDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 757 · prototype

```
FVolumeSliceDataflowNode::FVolumeSliceDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136607)

<a id="sym-136658"></a>

## FVolumeAnalysisDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 794 · prototype

```
void FVolumeAnalysisDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136616)

<a id="sym-136659"></a>

## FVolumeAnalysisDataflowNode::FVolumeAnalysisDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 797 · prototype

```
FVolumeAnalysisDataflowNode::FVolumeAnalysisDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136613)

<a id="sym-136660"></a>

## FVolumeAnalysisDataflowNode::SetOutTypeFromOperator

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 799 · prototype

```
void FVolumeAnalysisDataflowNode::SetOutTypeFromOperator()
```

[Разбор связанной реализации](symbols-0137.md#sym-136614)

<a id="sym-136661"></a>

## FVolumeAnalysisDataflowNode::OnPropertyChanged

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 800 · prototype

```
void FVolumeAnalysisDataflowNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0137.md#sym-136615)

<a id="sym-136662"></a>

## FVolumeCombineDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 862 · prototype

```
void FVolumeCombineDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136618)

<a id="sym-136663"></a>

## FVolumeCombineDataflowNode::FVolumeCombineDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 865 · prototype

```
FVolumeCombineDataflowNode::FVolumeCombineDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136617)

<a id="sym-136664"></a>

## FVolumeTextureTerminalNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 884 · prototype

```
void FVolumeTextureTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136621)

<a id="sym-136665"></a>

## FVolumeTextureTerminalNode::SetAssetValue

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 885 · prototype

```
void FVolumeTextureTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136622)

<a id="sym-136666"></a>

## FVolumeTextureTerminalNode::FVolumeTextureTerminalNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 888 · prototype

```
FVolumeTextureTerminalNode::FVolumeTextureTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136620)

<a id="sym-136667"></a>

## FVolumeToSpheresWithRelaxationDataflowNode::Evaluate

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 963 · prototype

```
void FVolumeToSpheresWithRelaxationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136624)

<a id="sym-136668"></a>

## FVolumeToSpheresWithRelaxationDataflowNode::FVolumeToSpheresWithRelaxationDataflowNode

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 966 · prototype

```
FVolumeToSpheresWithRelaxationDataflowNode::FVolumeToSpheresWithRelaxationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0137.md#sym-136623)

<a id="sym-136669"></a>

## UE::Dataflow::RegisterVolumeNodes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodes.h, строка 971 · prototype

```
void UE::Dataflow::RegisterVolumeNodes()
```

[Разбор связанной реализации](symbols-0137.md#sym-136577)

<a id="sym-136670"></a>

## IDataflowVolumetricPlugin::StartupModule

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodesPlugin.cpp, строка 14 · function

```
void IDataflowVolumetricPlugin::StartupModule()
```

AST · строки 14–27

```
17 Вызывает UE::Dataflow::RegisterVolumeAnyTypes()
19 Вызывает UE::Dataflow::RegisterVolumeNodes()
21 Вызывает UE::Dataflow::RegisterVolumeColors()
24 Вызывает UE::Dataflow::Private::RegisterVolumeRenderableTypes()
26 Вызывает FModuleManager::Get().LoadModule("DataflowVolumeCore")
```

<a id="sym-136671"></a>

## IDataflowVolumetricPlugin::ShutdownModule

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodesPlugin.cpp, строка 29 · function

```
void IDataflowVolumetricPlugin::ShutdownModule()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-136672"></a>

## IDataflowVolumetricPlugin::StartupModule

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodesPlugin.h, строка 15 · prototype

```
void IDataflowVolumetricPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0137.md#sym-136670)

<a id="sym-136673"></a>

## IDataflowVolumetricPlugin::ShutdownModule

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeNodesPlugin.h, строка 16 · prototype

```
void IDataflowVolumetricPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0137.md#sym-136671)

<a id="sym-136674"></a>

## UDataflowVolumeRenderSettings::UDataflowVolumeRenderSettings

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 28 · function

```
UDataflowVolumeRenderSettings::UDataflowVolumeRenderSettings()
```

AST · строки 28–33

```
30 Записывает в ColorSettings.bWireframe значение false
31 Записывает в ColorSettings.Transparency значение 0.6f
32 Записывает в ColorSettings.Color значение FLinearColor(FVector(0.624f, 0.465f, 0.776f))
```

<a id="sym-136675"></a>

## UE::Dataflow::Private::FVolumeSurfaceRenderableType::GetVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 41 · prototype

```
const FDataflowVolume & UE::Dataflow::Private::FVolumeSurfaceRenderableType::GetVolume(const FRenderableTypeInstance & Instance) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-136676"></a>

## UE::Dataflow::Private::FVolumeSurfaceRenderableType::GetComponentName

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 42 · prototype

```
const FName UE::Dataflow::Private::FVolumeSurfaceRenderableType::GetComponentName() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-136677"></a>

## UE::Dataflow::Private::FVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 44 · prototype

```
UE::Dataflow::Private::FVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-136678"></a>

## UE::Dataflow::Private::FVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 45 · prototype

```
UE::Dataflow::Private::FVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-136679"></a>

## UE::Dataflow::Private::FVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 46 · prototype

```
UE::Dataflow::Private::FVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowVolumeRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-136680"></a>

## UE::Dataflow::Private::FVolumeSurfaceRenderableType::GetPrimitiveComponents

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 48 · function

```
void UE::Dataflow::Private::FVolumeSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 48–126

```
50 Объявляет — UStaticMesh* BoxMesh = UE::Dataflow::RenderGeometry::GetDataflowBox();
51 Если (BoxMesh)
53   Объявляет — const FDataflowVolume& Volume = GetVolume(Instance);
55   Объявляет — const UDataflowVolumeRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowVolumeRenderSettings>();
56   Если (Settings)
58     Объявляет — TArray<FBox> BoxArray;
59     Вызывает Volume.GetActiveVoxels(Settings->IsoValue, BoxArray, true)
61     Если (BoxArray.Num())
63       Объявляет — const FName BoxArrayComponentName = GetComponentName();
64       Объявляет — const int32 NumBoxes = BoxArray.Num();
66       Объявляет — UInstancedStaticMeshComponent* ISMComponent = OutComponents.AddNewComponent<UInstancedStaticMeshComponent>(BoxArrayComponentName);
67       Если (ISMComponent)
69         Вызывает ISMComponent->PreAllocateInstancesMemory(NumBoxes)
70         Вызывает ISMComponent->SetStaticMesh(BoxMesh)
72         Вызывает ISMComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
74         Объявляет — FBox ComponentBoundingBox;
75         Перебор — for (const FBox& Box : BoxArray)
77           Обновляет ComponentBoundingBox операцией += с Box
79           Объявляет — FTransform BoxTransform;
80           Вызывает BoxTransform.SetTranslation(Box.GetCenter())
81           Вызывает BoxTransform.SetScale3D(Settings->VoxelScale * Box.GetExtent() / 50.f)
83           Вызывает ISMComponent->AddInstance(BoxTransform)
86         Вызывает ISMComponent->SetNumCustomDataFloats(3)
88         Объявляет — UMaterialInterface* Material = Settings->ColorSettings.bWireframe ? UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial() : UE::Dataflow::RenderMaterial::GetDataflowColorMaterial();
91         Если (Material)
93           Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(Material, ISMComponent);
94           Если (MaterialInstance)
96             Вызывает ISMComponent->SetMaterial(0, MaterialInstance)
98             Вызывает MaterialInstance->SetScalarParameterValue(FName("Transparency"), Settings->ColorSettings.Transparency)
100             Объявляет — TArray<float> Colors;
101             Вызывает Colors.Init(1.0, BoxArray.Num() * 3)
103             Объявляет — int32 Idx = 0;
104             Перебор — for (const FBox& Box : BoxArray)
106               Объявляет — FLinearColor Color = UE::Dataflow::Rendering::GetColor(Idx, ComponentBoundingBox, Box.GetCenter(), 2.0 * Box.GetExtent().GetMax(), Settings->ColorSettings);
112               Записывает в Colors[3 * Idx + 0] значение Color.R
113               Записывает в Colors[3 * Idx + 1] значение Color.G
114               Записывает в Colors[3 * Idx + 2] значение Color.B
116               Операция — Idx++
119             Вызывает ISMComponent->SetCustomData(0, BoxArray.Num() - 1, Colors)
```

<a id="sym-136681"></a>

## UE::Dataflow::Private::FFloatVolumeSurfaceRenderableType::GetVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 131 · function

```
const FDataflowVolume & UE::Dataflow::Private::FFloatVolumeSurfaceRenderableType::GetVolume(const FRenderableTypeInstance & Instance) const
```

Границы Ctags · строки 131–136

```
133 Объявляет — static FDataflowFloatVolume Default;
135 Возвращает GetFloatVolume(Instance, Default)
```

<a id="sym-136682"></a>

## UE::Dataflow::Private::FFloatVolumeSurfaceRenderableType::GetComponentName

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 138 · function

```
const FName UE::Dataflow::Private::FFloatVolumeSurfaceRenderableType::GetComponentName() const
```

AST · строки 138–143

```
140 Объявляет — static FName ComponentName = FName("FloatVolume");
142 Возвращает ComponentName
```

<a id="sym-136683"></a>

## UE::Dataflow::Private::FFloatVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 145 · prototype

```
UE::Dataflow::Private::FFloatVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FDataflowFloatVolume,FloatVolume)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-136684"></a>

## UE::Dataflow::Private::FIntVolumeSurfaceRenderableType::GetVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 150 · function

```
const FDataflowVolume & UE::Dataflow::Private::FIntVolumeSurfaceRenderableType::GetVolume(const FRenderableTypeInstance & Instance) const
```

Границы Ctags · строки 150–155

```
152 Объявляет — static FDataflowIntVolume Default;
154 Возвращает GetIntVolume(Instance, Default)
```

<a id="sym-136685"></a>

## UE::Dataflow::Private::FIntVolumeSurfaceRenderableType::GetComponentName

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 157 · function

```
const FName UE::Dataflow::Private::FIntVolumeSurfaceRenderableType::GetComponentName() const
```

AST · строки 157–162

```
159 Объявляет — static FName ComponentName = FName("IntVolume");
161 Возвращает ComponentName
```

<a id="sym-136686"></a>

## UE::Dataflow::Private::FIntVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 164 · prototype

```
UE::Dataflow::Private::FIntVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FDataflowIntVolume,IntVolume)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-136687"></a>

## UE::Dataflow::Private::FBoolVolumeSurfaceRenderableType::GetVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 169 · function

```
const FDataflowVolume & UE::Dataflow::Private::FBoolVolumeSurfaceRenderableType::GetVolume(const FRenderableTypeInstance & Instance) const
```

Границы Ctags · строки 169–174

```
171 Объявляет — static FDataflowBoolVolume Default;
173 Возвращает GetBoolVolume(Instance, Default)
```

<a id="sym-136688"></a>

## UE::Dataflow::Private::FBoolVolumeSurfaceRenderableType::GetComponentName

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 176 · function

```
const FName UE::Dataflow::Private::FBoolVolumeSurfaceRenderableType::GetComponentName() const
```

AST · строки 176–181

```
178 Объявляет — static FName ComponentName = FName("BoolVolume");
180 Возвращает ComponentName
```

<a id="sym-136689"></a>

## UE::Dataflow::Private::FBoolVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 183 · prototype

```
UE::Dataflow::Private::FBoolVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FDataflowBoolVolume,BoolVolume)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-136690"></a>

## UE::Dataflow::Private::FFloatVectorVolumeSurfaceRenderableType::GetVolume

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 188 · function

```
const FDataflowVolume & UE::Dataflow::Private::FFloatVectorVolumeSurfaceRenderableType::GetVolume(const FRenderableTypeInstance & Instance) const
```

Границы Ctags · строки 188–193

```
190 Объявляет — static FDataflowFloatVectorVolume Default;
192 Возвращает GetFloatVectorVolume(Instance, Default)
```

<a id="sym-136691"></a>

## UE::Dataflow::Private::FFloatVectorVolumeSurfaceRenderableType::GetComponentName

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 195 · function

```
const FName UE::Dataflow::Private::FFloatVectorVolumeSurfaceRenderableType::GetComponentName() const
```

AST · строки 195–200

```
197 Объявляет — static FName ComponentName = FName("FloatVectorVolume");
199 Возвращает ComponentName
```

<a id="sym-136692"></a>

## UE::Dataflow::Private::FFloatVectorVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 202 · prototype

```
UE::Dataflow::Private::FFloatVectorVolumeSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FDataflowFloatVectorVolume,FloatVectorVolume)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-136693"></a>

## UE::Dataflow::Private::RegisterVolumeRenderableTypes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.cpp, строка 207 · function

```
void UE::Dataflow::Private::RegisterVolumeRenderableTypes()
```

AST · строки 207–213

```
209 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FFloatVolumeSurfaceRenderableType)
210 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FIntVolumeSurfaceRenderableType)
211 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FBoolVolumeSurfaceRenderableType)
212 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FFloatVectorVolumeSurfaceRenderableType)
```

<a id="sym-136694"></a>

## UDataflowVolumeRenderSettings::UDataflowVolumeRenderSettings

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.h, строка 16 · prototype

```
UDataflowVolumeRenderSettings::UDataflowVolumeRenderSettings()
```

[Разбор связанной реализации](symbols-0137.md#sym-136674)

<a id="sym-136695"></a>

## UE::Dataflow::Private::RegisterVolumeRenderableTypes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/Private/Dataflow/DataflowVolumeRenderableType.h, строка 32 · prototype

```
void UE::Dataflow::Private::RegisterVolumeRenderableTypes()
```

[Разбор связанной реализации](symbols-0137.md#sym-136693)

<a id="sym-136696"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDerivedDataBuildController,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-136697"></a>

## FDerivedDataBuildControllerModule::FDerivedDataBuildControllerModule

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 30 · prototype

```
FDerivedDataBuildControllerModule::FDerivedDataBuildControllerModule()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136698"></a>

## FDerivedDataBuildControllerModule::~FDerivedDataBuildControllerModule

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 31 · prototype

```
FDerivedDataBuildControllerModule::~FDerivedDataBuildControllerModule()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-136699"></a>

## FDerivedDataBuildControllerModule::StartupModule

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 35 · prototype

```
void FDerivedDataBuildControllerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0137.md#sym-136715)

<a id="sym-136700"></a>

## FDerivedDataBuildControllerModule::ShutdownModule

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 36 · prototype

```
void FDerivedDataBuildControllerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0137.md#sym-136716)

<a id="sym-136701"></a>

## FDerivedDataBuildControllerModule::SupportsLocalWorkers

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 40 · function

```
bool FDerivedDataBuildControllerModule::SupportsLocalWorkers()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-136702"></a>

## FDerivedDataBuildControllerModule::SupportsVirtualFiles

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 41 · function

```
bool FDerivedDataBuildControllerModule::SupportsVirtualFiles() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-136703"></a>

## FDerivedDataBuildControllerModule::GetMaxNumLocalWorkers

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 43 · function

```
int32 FDerivedDataBuildControllerModule::GetMaxNumLocalWorkers() const
```

AST · строки 43–43

```
43 Возвращает MaxNumLocalWorkers
```

<a id="sym-136704"></a>

## FDerivedDataBuildControllerModule::SetMaxLocalWorkers

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 44 · function

```
void FDerivedDataBuildControllerModule::SetMaxLocalWorkers(int32 InMaxNumLocalWorkers)
```

Выполняет присваивание MaxNumLocalWorkers из InMaxNumLocalWorkers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в MaxNumLocalWorkers значение InMaxNumLocalWorkers
```

<a id="sym-136705"></a>

## FDerivedDataBuildControllerModule::InitializeController

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 46 · prototype

```
void FDerivedDataBuildControllerModule::InitializeController()
```

[Разбор связанной реализации](symbols-0137.md#sym-136717)

<a id="sym-136706"></a>

## FDerivedDataBuildControllerModule::IsSupported

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 47 · prototype

```
bool FDerivedDataBuildControllerModule::IsSupported()
```

[Разбор связанной реализации](symbols-0137.md#sym-136714)

<a id="sym-136707"></a>

## FDerivedDataBuildControllerModule::GetName

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 49 · function

```
const FString FDerivedDataBuildControllerModule::GetName()
```

AST · строки 49–49

```
49 Возвращает "Derived Data Build Controller"
```

<a id="sym-136708"></a>

## FDerivedDataBuildControllerModule::CreateUniqueFilePath

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 51 · prototype

```
FString FDerivedDataBuildControllerModule::CreateUniqueFilePath()
```

[Разбор связанной реализации](symbols-0137.md#sym-136718)

<a id="sym-136709"></a>

## FDerivedDataBuildControllerModule::PollStats

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 52 · prototype

```
bool FDerivedDataBuildControllerModule::PollStats(FDistributedBuildStats & OutStats)
```

[Разбор связанной реализации](symbols-0137.md#sym-136721)

<a id="sym-136710"></a>

## FDerivedDataBuildControllerModule::EnqueueTask

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 53 · prototype

```
TFuture<FDistributedBuildTaskResult> FDerivedDataBuildControllerModule::EnqueueTask(const FTaskCommandData & CommandData)
```

[Разбор связанной реализации](symbols-0137.md#sym-136719)

<a id="sym-136711"></a>

## FDerivedDataBuildControllerModule::GetFunctionName

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 55 · function

```
const UE::FUtf8SharedString & FDerivedDataBuildControllerModule::GetFunctionName()
```

Границы Ctags · строки 55–59

```
57 Объявляет — static const UE::FUtf8SharedString Name(ANSITEXTVIEW("CompileShaderJobs"));
58 Возвращает Name
```

<a id="sym-136712"></a>

## IMPLEMENT_MODULE

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 70 · prototype

```
IMPLEMENT_MODULE(FDerivedDataBuildControllerModule,DerivedDataBuildController)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-136713"></a>

## IsDerivedDataBuildControllerEnabled

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 77 · function

```
bool IsDerivedDataBuildControllerEnabled()
```

AST · строки 77–91

```
79 Если (FParse::Param(FCommandLine::Get(), TEXT("NoDDBShaderCompile")) || FParse::Param(FCommandLine::Get(), TEXT("NoShaderWorker")))
82   Возвращает false
85 Если (FParse::Param(FCommandLine::Get(), TEXT("DDBShaderCompile")))
87   Возвращает true
90 Возвращает false
```

<a id="sym-136714"></a>

## FDerivedDataBuildControllerModule::IsSupported

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 93 · function

```
bool FDerivedDataBuildControllerModule::IsSupported()
```

AST · строки 93–100

```
95 Если (!bControllerInitialized)
97   Записывает в bSupported значение IsDerivedDataBuildControllerEnabled() && FPlatformProcess::SupportsMultithreading()
99 Возвращает bSupported
```

<a id="sym-136715"></a>

## FDerivedDataBuildControllerModule::StartupModule

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 102 · function

```
void FDerivedDataBuildControllerModule::StartupModule()
```

AST · строки 102–105

```
104 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureType(), this)
```

<a id="sym-136716"></a>

## FDerivedDataBuildControllerModule::ShutdownModule

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 107 · function

```
void FDerivedDataBuildControllerModule::ShutdownModule()
```

AST · строки 107–116

```
109 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureType(), this)
111 Если (bControllerInitialized)
113   Вызывает Session.Reset()
114   Записывает в bControllerInitialized значение false
```

<a id="sym-136717"></a>

## FDerivedDataBuildControllerModule::InitializeController

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 118 · function

```
void FDerivedDataBuildControllerModule::InitializeController()
```

AST · строки 118–133

```
120 Объявляет — using namespace UE;
121 Объявляет — using namespace UE::DerivedData;
123 Если (ensureAlwaysMsgf(!bControllerInitialized, TEXT("Multiple initialization of Derived Data Build controller!")))
125   Если (IsSupported())
127     Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("DerivedDataCache"))
128     Записывает в Session значение UE::DerivedData::GetBuild().CreateSession(TEXTVIEW("DerivedDataBuildControllerModule"))
131   Записывает в bControllerInitialized значение true
```

<a id="sym-136718"></a>

## FDerivedDataBuildControllerModule::CreateUniqueFilePath

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 135 · function

```
FString FDerivedDataBuildControllerModule::CreateUniqueFilePath()
```

AST · строки 135–141

```
138 Объявляет — static const FString WorkingDirectory = FPaths::Combine(FPlatformProcess::UserTempDir(), TEXT("DerivedDataBuild"), FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensLower));
139 Объявляет — static int32 NextFileID = 0;
140 Возвращает FPaths::Combine(WorkingDirectory, FString::Printf(TEXT("%d.tmp"), NextFileID++))
```

<a id="sym-136719"></a>

## FDerivedDataBuildControllerModule::EnqueueTask

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 143 · function

```
TFuture<FDistributedBuildTaskResult> FDerivedDataBuildControllerModule::EnqueueTask(const FTaskCommandData & CommandData)
```

AST · строки 143–205

```
145 Объявляет — using namespace UE;
146 Объявляет — using namespace UE::DerivedData;
148 Вызывает check(bSupported)
150 Объявляет — const FSharedString Name(CommandData.Description);
152 Объявляет — IBuild& Build = GetBuild();
153 Объявляет — FBuildActionBuilder ActionBuilder = Build.CreateAction(Name, GetFunctionName());
154 Объявляет — FBuildInputsBuilder InputsBuilder = Build.CreateInputs(Name);
157 Объявляет — const FCompressedBuffer Input = FCompressedBuffer::Compress(FSharedBuffer::MakeView(CommandData.InputFileData));
158 Вызывает ActionBuilder.AddInput(ANSITEXTVIEW("Input"), Input.GetRawHash(), Input.GetRawSize())
159 Вызывает InputsBuilder.AddInput(ANSITEXTVIEW("Input"), Input)
162 Цикл — for (int32 ViewIndex = 0, ViewCount = CommandData.SourceData.Num(); ViewIndex < ViewCount; ++ViewIndex)
164   Объявляет — const FCompressedBuffer Input = FCompressedBuffer::Compress(FSharedBuffer::MakeView(CommandData.SourceData[ViewIndex]), ECompressedBufferCompressor::NotSet, ECompressedBufferCompressionLevel::None);
166   Объявляет — TAnsiStringBuilder<32> InputName(InPlace, ANSITEXTVIEW("Virtual"), ViewIndex);
167   Вызывает ActionBuilder.AddInput(InputName, Input.GetRawHash(), Input.GetRawSize())
168   Вызывает InputsBuilder.AddInput(InputName, Input)
171 Объявляет — TPromise<FDistributedBuildTaskResult> Promise;
172 Объявляет — TFuture<FDistributedBuildTaskResult> Future = Promise.GetFuture();
174 Объявляет — FRequestOwner Owner(EPriority::Normal);
175 Вызывает Owner.KeepAlive()
176 Вызывает Session.Get().Build(ActionBuilder.Build(), InputsBuilder.Build(), EBuildPolicy::Build, Owner, [Promise = MoveTemp(Promise)](FBuildCompleteParams&& Params) mutable { FDistributedBuildTaskResult Result; Result.bCompleted = Params.Status != EStatus::Canceled; static const FValueId OutputId = FValueId::FromName(ANSITEXTVIEW("Output")); if (const FValueWithId& Value = Params.Output.GetValue(OutputId)) { TArray<uint8> OutputData; if (const FCompressedBuffer& CompressedData = Value.GetData()) { const uint64 RawSize = CompressedData.GetRawSize(); if (RawSize <= MAX_int32) { OutputData.SetNumUninitialized((int32)RawSize); if (CompressedData.TryDecompressTo(OutputData)) { Result.OutputData = MoveTemp(OutputData); } } } } Result.ReturnCode = Result.OutputData.IsEmpty() ? 1 : 0; Promise.SetValue(MoveTemp(Result)); })
204 Возвращает MoveTemp(Future)
```

<a id="sym-136720"></a>

## FDerivedDataBuildControllerModule::EnqueueTask::__anon143dc6280102

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 178 · function

```
FDerivedDataBuildControllerModule::EnqueueTask::__anon143dc6280102(FBuildCompleteParams&& Params)
```

Лямбда AST · строки 178–202

```
177 Захват лямбды — [Promise = MoveTemp(Promise)]
179 Объявляет — FDistributedBuildTaskResult Result;
180 Записывает в Result.bCompleted значение Params.Status != EStatus::Canceled
182 Объявляет — static const FValueId OutputId = FValueId::FromName(ANSITEXTVIEW("Output"));
183 Если (const FValueWithId& Value = Params.Output.GetValue(OutputId))
185   Объявляет — TArray<uint8> OutputData;
186   Если (const FCompressedBuffer& CompressedData = Value.GetData())
188     Объявляет — const uint64 RawSize = CompressedData.GetRawSize();
189     Если (RawSize <= MAX_int32)
191       Вызывает OutputData.SetNumUninitialized((int32)RawSize)
192       Если (CompressedData.TryDecompressTo(OutputData))
194         Записывает в Result.OutputData значение MoveTemp(OutputData)
200 Записывает в Result.ReturnCode значение Result.OutputData.IsEmpty() ? 1 : 0
201 Вызывает Promise.SetValue(MoveTemp(Result))
```

<a id="sym-136721"></a>

## FDerivedDataBuildControllerModule::PollStats

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 207 · function

```
bool FDerivedDataBuildControllerModule::PollStats(FDistributedBuildStats & OutStats)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–210

```
209 Возвращает false
```

<a id="sym-136722"></a>

## FCompileShaderJobsBuildFunction::GetName

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 215 · function

```
const UE::FUtf8SharedString & FCompileShaderJobsBuildFunction::GetName() const
```

Возвращает результат FDerivedDataBuildControllerModule::GetFunctionName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 215–218

```
217 Возвращает FDerivedDataBuildControllerModule::GetFunctionName()
```

<a id="sym-136723"></a>

## FCompileShaderJobsBuildFunction::GetVersion

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 220 · function

```
FGuid FCompileShaderJobsBuildFunction::GetVersion() const
```

AST · строки 220–227

```
225 Объявляет — static const FGuid Version(TEXT("83027356-2cf7-41ca-aba5-c81ab0ff2129"));
226 Возвращает Version
```

<a id="sym-136724"></a>

## FCompileShaderJobsBuildFunction::Configure

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 229 · function

```
void FCompileShaderJobsBuildFunction::Configure(UE::DerivedData::FBuildConfigContext & Context) const
```

Передаёт управление Context.SetBuildPolicyMask с аргументами ~UE::DerivedData::EBuildPolicy::BuildLocal. Сам вызов записан как отдельная инструкция.

AST · строки 229–235

```
234 Вызывает Context.SetBuildPolicyMask(~UE::DerivedData::EBuildPolicy::BuildLocal)
```

<a id="sym-136725"></a>

## FCompileShaderJobsBuildFunction::Build

Plugins/DerivedDataBuildController/Source/Private/DerivedDataBuildControllerModule.cpp, строка 237 · function

```
void FCompileShaderJobsBuildFunction::Build(UE::DerivedData::FBuildContext & Context) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает checkNoEntry()
```

<a id="sym-136726"></a>

## FAdditiveAnimationInstance::FAdditiveAnimationInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AdditiveAnimationInstance.cpp, строка 8 · function

```
FAdditiveAnimationInstance::FAdditiveAnimationInstance()
```

AST · строки 8–10

```
8 Инициализирует — : SkeletalMeshComponent(nullptr), AdditiveInstance(nullptr), AdditiveAnimationSequence(nullptr), BaseComponent(nullptr), bLoopingState(false)
9 Пустое тело функции.
```

<a id="sym-136727"></a>

## FAdditiveAnimationInstance::Initialise

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AdditiveAnimationInstance.cpp, строка 12 · function

```
void FAdditiveAnimationInstance::Initialise(USkeletalMeshComponent * InSkeletalMeshComponent,UClass * InAnimationBPClass)
```

AST · строки 12–27

```
14 Если (InSkeletalMeshComponent)
16   Записывает в SkeletalMeshComponent значение InSkeletalMeshComponent
17   Если (InAnimationBPClass)
19     Вызывает SkeletalMeshComponent->SetAnimInstanceClass(InAnimationBPClass)
20     Записывает в AdditiveInstance значение Cast<UAnimSharingAdditiveInstance>(SkeletalMeshComponent->GetAnimInstance())
23   Вызывает SkeletalMeshComponent->SetComponentTickEnabled(false)
24   Вызывает SkeletalMeshComponent->SetForcedLOD(1)
25   Записывает в SkeletalMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
```

<a id="sym-136728"></a>

## FAdditiveAnimationInstance::Setup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AdditiveAnimationInstance.cpp, строка 29 · function

```
void FAdditiveAnimationInstance::Setup(USkeletalMeshComponent * InBaseComponent,UAnimSequence * InAnimSequence)
```

AST · строки 29–42

```
31 Вызывает UAnimationSharingManager::SetDebugMaterial(SkeletalMeshComponent, 1)
32 Вызывает SkeletalMeshComponent->SetComponentTickEnabled(true)
33 Если (AdditiveInstance)
35   Записывает в AdditiveInstance->BaseComponent значение BaseComponent = InBaseComponent
36   Записывает в AdditiveInstance->AdditiveAnimation значение AdditiveAnimationSequence = InAnimSequence
37   Записывает в AdditiveInstance->Alpha значение 1.0f
38   Записывает в AdditiveInstance->bStateBool значение bLoopingState = true
40   Вызывает SkeletalMeshComponent->AddTickPrerequisiteComponent(BaseComponent)
```

<a id="sym-136729"></a>

## FAdditiveAnimationInstance::UpdateBaseComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AdditiveAnimationInstance.cpp, строка 44 · function

```
void FAdditiveAnimationInstance::UpdateBaseComponent(USkeletalMeshComponent * InBaseComponent)
```

AST · строки 44–52

```
46 Если (AdditiveInstance)
48   Вызывает SkeletalMeshComponent->RemoveTickPrerequisiteComponent(BaseComponent)
49   Записывает в AdditiveInstance->BaseComponent значение BaseComponent = InBaseComponent
50   Вызывает SkeletalMeshComponent->AddTickPrerequisiteComponent(BaseComponent)
```

<a id="sym-136730"></a>

## FAdditiveAnimationInstance::Stop

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AdditiveAnimationInstance.cpp, строка 54 · function

```
void FAdditiveAnimationInstance::Stop()
```

AST · строки 54–62

```
56 Если (AdditiveInstance)
58   Вызывает UAnimationSharingManager::SetDebugMaterial(SkeletalMeshComponent, 0)
59   Вызывает SkeletalMeshComponent->SetComponentTickEnabled(false)
60   Вызывает SkeletalMeshComponent->RemoveTickPrerequisiteComponent(BaseComponent)
```

<a id="sym-136731"></a>

## FAdditiveAnimationInstance::Start

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AdditiveAnimationInstance.cpp, строка 64 · function

```
void FAdditiveAnimationInstance::Start()
```

AST · строки 64–70

```
66 Если (AdditiveInstance)
68   Записывает в AdditiveInstance->bStateBool значение bLoopingState = false
```

<a id="sym-136732"></a>

## FAdditiveAnimationInstance::GetBaseComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AdditiveAnimationInstance.cpp, строка 72 · function

```
USkeletalMeshComponent * FAdditiveAnimationInstance::GetBaseComponent() const
```

AST · строки 72–75

```
74 Возвращает BaseComponent
```

<a id="sym-136733"></a>

## FAdditiveAnimationInstance::GetComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AdditiveAnimationInstance.cpp, строка 77 · function

```
USkeletalMeshComponent * FAdditiveAnimationInstance::GetComponent() const
```

AST · строки 77–80

```
79 Возвращает SkeletalMeshComponent
```

<a id="sym-136734"></a>

## UAnimSharingStateInstance::UAnimSharingStateInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingInstances.cpp, строка 8 · function

```
UAnimSharingStateInstance::UAnimSharingStateInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer), AnimationToPlay(nullptr), PermutationTimeOffset(0.f), PlayRate(1.f), StateIndex(INDEX_NONE), ComponentIndex(INDEX_NONE), Instance(nullptr)
10 Пустое тело функции.
```

<a id="sym-136735"></a>

## UAnimSharingStateInstance::GetInstancedActors

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingInstances.cpp, строка 14 · function

```
void UAnimSharingStateInstance::GetInstancedActors(TArray<class AActor * > & Actors)
```

AST · строки 14–37

```
16 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GetInstancedActors)
17 Если (Instance && Instance->PerStateData.IsValidIndex(StateIndex))
19   Объявляет — FPerStateData& StateData = Instance->PerStateData[StateIndex];
20   Если (StateData.Components.IsValidIndex(ComponentIndex))
22     Объявляет — USkeletalMeshComponent* Component = StateData.Components[ComponentIndex];
23     Объявляет — const TArray<TWeakObjectPtr<USkinnedMeshComponent>>& FollowerComponents = Component->GetFollowerPoseComponents();
25     Вызывает Algo::TransformIf(FollowerComponents, Actors, [&Actors](const TWeakObjectPtr<USkinnedMeshComponent>& WeakPtr) { // Needs to be valid and unique return WeakPtr.IsValid() && !Actors.Contains(WeakPtr->GetOwner()); }, [](const TWeakObjectPtr<USkinnedMeshComponent>& WeakPtr) { return WeakPtr->GetOwner(); })
```

<a id="sym-136736"></a>

## UAnimSharingStateInstance::GetInstancedActors::__anon2fa7c5300102

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingInstances.cpp, строка 27 · function

```
UAnimSharingStateInstance::GetInstancedActors::__anon2fa7c5300102(const TWeakObjectPtr<USkinnedMeshComponent>& WeakPtr)
```

Лямбда AST · строки 27–30

```
26 Захват лямбды — [&Actors]
29 Возвращает WeakPtr.IsValid() && !Actors.Contains(WeakPtr->GetOwner())
```

<a id="sym-136737"></a>

## UAnimSharingStateInstance::GetInstancedActors::__anon2fa7c5300202

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingInstances.cpp, строка 32 · function

```
UAnimSharingStateInstance::GetInstancedActors::__anon2fa7c5300202(const TWeakObjectPtr<USkinnedMeshComponent>& WeakPtr)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — []
33 Возвращает WeakPtr->GetOwner()
```

<a id="sym-136738"></a>

## UAnimSharingTransitionInstance::UAnimSharingTransitionInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingInstances.cpp, строка 39 · function

```
UAnimSharingTransitionInstance::UAnimSharingTransitionInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 39–42

```
40 Инициализирует — : Super(ObjectInitializer), FromComponent(nullptr), ToComponent(nullptr), BlendTime(.5f), bBlendBool(false)
41 Пустое тело функции.
```

<a id="sym-136739"></a>

## UAnimSharingAdditiveInstance::UAnimSharingAdditiveInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingInstances.cpp, строка 44 · function

```
UAnimSharingAdditiveInstance::UAnimSharingAdditiveInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 44–47

```
45 Инициализирует — : Super(ObjectInitializer)
46 Пустое тело функции.
```

<a id="sym-136740"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimationSharing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-136741"></a>

## __anonba0e61030102

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 74 · function

```
__anonba0e61030102(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 74–91

```
73 Захват лямбды — []
75 Если (Args.Num() != 0)
77   Объявляет — const bool bShouldBeEnabled = Args[0].ToBool();
78   Если (!bShouldBeEnabled && GAnimationSharingEnabled && World)
81     Объявляет — UAnimationSharingManager* Manager = FAnimSharingModule::Get(World);
82     Если (Manager)
84       Вызывает Manager->ClearActorData()
88   Записывает в GAnimationSharingEnabled значение bShouldBeEnabled
89   Вызывает UE_LOGF(LogAnimationSharing, Log, "Animation Sharing System - %ls", GAnimationSharingEnabled ? TEXT("Enabled") : TEXT("Disabled"))
```

<a id="sym-136742"></a>

## __anonba0e61030202

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 100 · function

```
__anonba0e61030202(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 100–111

```
99 Захват лямбды — []
101 Объявляет — const bool bShouldBeVisible = !GLeaderComponentsVisible;
104 Объявляет — UAnimationSharingManager* Manager = FAnimSharingModule::Get(World);
105 Если (Manager)
107   Вызывает Manager->SetLeaderComponentsVisibility(bShouldBeVisible)
110 Записывает в GLeaderComponentsVisible значение bShouldBeVisible
```

<a id="sym-136743"></a>

## UAnimationSharingManager::BeginDestroy

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 137 · function

```
void UAnimationSharingManager::BeginDestroy()
```

AST · строки 137–148

```
139 Вызывает Super::BeginDestroy()
141 Вызывает PerSkeletonData.Empty()
142 Вызывает AnimationSharingSetups.Empty()
143 Вызывает Skeletons.Empty()
146 Вызывает TickFunction.UnRegisterTickFunction()
147 Записывает в TickFunction.Manager значение nullptr
```

<a id="sym-136744"></a>

## UAnimationSharingManager::GetWorld

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 150 · function

```
UWorld * UAnimationSharingManager::GetWorld() const
```

AST · строки 150–153

```
152 Возвращает Cast<UWorld>(GetOuter())
```

<a id="sym-136745"></a>

## UAnimationSharingManager::GetAnimationSharingManager

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 155 · function

```
UAnimationSharingManager * UAnimationSharingManager::GetAnimationSharingManager(UObject * WorldContextObject)
```

AST · строки 155–163

```
157 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
159   Возвращает GetManagerForWorld(World)
162 Возвращает nullptr
```

<a id="sym-136746"></a>

## UAnimationSharingManager::GetManagerForWorld

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 165 · function

```
UAnimationSharingManager * UAnimationSharingManager::GetManagerForWorld(UWorld * InWorld)
```

Возвращает результат FAnimSharingModule::Get с аргументами InWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает FAnimSharingModule::Get(InWorld)
```

<a id="sym-136747"></a>

## FTickAnimationSharingFunction::ExecuteTick

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 170 · function

```
void FTickAnimationSharingFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 170–176

```
172 Если (ensure(Manager))
174   Вызывает Manager->Tick(DeltaTime)
```

<a id="sym-136748"></a>

## FTickAnimationSharingFunction::DiagnosticMessage

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 178 · function

```
FString FTickAnimationSharingFunction::DiagnosticMessage()
```

Возвращает результат TEXT с аргументами "FTickAnimationSharingFunction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает TEXT("FTickAnimationSharingFunction")
```

<a id="sym-136749"></a>

## FTickAnimationSharingFunction::DiagnosticContext

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 183 · function

```
FName FTickAnimationSharingFunction::DiagnosticContext(bool bDetailed)
```

AST · строки 183–186

```
185 Возвращает FName(TEXT("TickAnimationSharing"))
```

<a id="sym-136750"></a>

## UAnimationSharingManager::GetTickFunction

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 189 · function

```
FTickAnimationSharingFunction & UAnimationSharingManager::GetTickFunction()
```

Границы Ctags · строки 189–192

```
191 Возвращает TickFunction
```

<a id="sym-136751"></a>

## UAnimationSharingManager::Initialise

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 194 · function

```
void UAnimationSharingManager::Initialise(const UAnimationSharingSetup * InSetup)
```

AST · строки 194–216

```
196 Записывает в TickFunction.Manager значение this
197 Вызывает TickFunction.RegisterTickFunction(GetWorld()->PersistentLevel)
200 Ветка препроцессора — #if DEBUG_MATERIALS
201   Вызывает DebugMaterials.Empty()
203   Объявляет — UMaterialInterface* RedMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/AnimationSharing/AnimSharingRed.AnimSharingRed"));
204   Вызывает DebugMaterials.Add(RedMaterial)
205   Объявляет — UMaterialInterface* GreenMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/AnimationSharing/AnimSharingGreen.AnimSharingGreen"));
206   Вызывает DebugMaterials.Add(GreenMaterial)
207   Объявляет — UMaterialInterface* BlueMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/AnimationSharing/AnimSharingBlue.AnimSharingBlue"));
208   Вызывает DebugMaterials.Add(BlueMaterial)
212 Если (InSetup)
214   Вызывает AddSetup(InSetup)
```

<a id="sym-136752"></a>

## UAnimationSharingManager::AddSetup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 218 · function

```
void UAnimationSharingManager::AddSetup(const UAnimationSharingSetup * InSetup)
```

AST · строки 218–256

```
221 Если (InSetup)
223   Если (!AnimationSharingSetups.Contains(InSetup))
225     Вызывает AnimationSharingSetups.Add(InSetup)
227     Объявляет — FAnimationSharingScalability NewScalabilitySettings = InSetup->ScalabilitySettings;
229     Ветка препроцессора — #if WITH_EDITOR
231       Объявляет — const FName PlatformName = UAnimationSharingManager::GetPlatformName();
232       Записывает в NewScalabilitySettings.UseBlendTransitions значение NewScalabilitySettings.UseBlendTransitions.GetValueForPlatform(PlatformName)
233       Записывает в NewScalabilitySettings.BlendSignificanceValue значение NewScalabilitySettings.BlendSignificanceValue.GetValueForPlatform(PlatformName)
234       Записывает в NewScalabilitySettings.MaximumNumberConcurrentBlends значение NewScalabilitySettings.MaximumNumberConcurrentBlends.GetValueForPlatform(PlatformName)
235       Записывает в NewScalabilitySettings.TickSignificanceValue значение NewScalabilitySettings.TickSignificanceValue.GetValueForPlatform(PlatformName)
236       Записывает в NewScalabilitySettings.RequireCurvesDuringBlends значение NewScalabilitySettings.RequireCurvesDuringBlends.GetValueForPlatform(PlatformName)
239     Перебор — for (const FPerSkeletonAnimationSharingSetup& SkeletonSetup : InSetup->SkeletonSetups)
241       Вызывает SetupPerSkeletonData(SkeletonSetup, InSetup, NewScalabilitySettings)
245     Вызывает FAnimSharingModule::GetOnAnimationSharingManagerSetupAdded().Broadcast(this, GetWorld())
247   Иначе
249     Вызывает UE_LOGF(LogAnimationSharing, Error, "Passed duplicate UAnimationSharingSetup '%ls' to add to AnimationSharingManager!", *InSetup->GetName())
252 Иначе
254   Вызывает UE_LOGF(LogAnimationSharing, Error, "Passed null UAnimationSharingSetup to add to AnimationSharingManager!")
```

<a id="sym-136753"></a>

## UAnimationSharingManager::RemoveSetup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 258 · function

```
void UAnimationSharingManager::RemoveSetup(const UAnimationSharingSetup * InSetup)
```

AST · строки 258–304

```
260 Если (InSetup)
262   Объявляет — const int32 SetupIdx = AnimationSharingSetups.IndexOfByKey(InSetup);
263   Если (SetupIdx != INDEX_NONE)
265     Цикл — for (int32 PerSkeletonDataIdx = 0; PerSkeletonDataIdx < PerSkeletonData.Num() ; ++PerSkeletonDataIdx)
268       Если (PerSkeletonData[PerSkeletonDataIdx]->OwnerSetup == InSetup)
271         Если (PerSkeletonData[PerSkeletonDataIdx]->RegisteredActors.Num() > 0)
273           Вызывает UE_LOGF(LogAnimationSharing, Error, "There are still actors registered to skeleton '%ls' when animation sharing setup '%ls' is being removed.", (Skeletons[PerSkeletonDataIdx]) ? *Skeletons[PerSkeletonDataIdx]->GetName() : TEXT("NULL"), *InSetup->GetName())
278         Вызывает PerSkeletonData[PerSkeletonDataIdx]->UnregisterAllActors()
280         Вызывает PerSkeletonData.RemoveAt(PerSkeletonDataIdx)
281         Вызывает Skeletons.RemoveAt(PerSkeletonDataIdx)
282         Операция — PerSkeletonDataIdx--
286     Вызывает AnimationSharingSetups.Remove(InSetup)
289     Вызывает SkeletonIDToSkeletonIndexMap.Empty(PerSkeletonData.Num())
290     Цикл — for (int32 PerSkeletonDataIdx = 0; PerSkeletonDataIdx < PerSkeletonData.Num(); ++PerSkeletonDataIdx)
292       Вызывает SkeletonIDToSkeletonIndexMap.Add(static_cast<uint8>(PerSkeletonData[PerSkeletonDataIdx]->SkeletonID), static_cast<uint8>(PerSkeletonDataIdx))
295   Иначе
297     Вызывает UE_LOGF(LogAnimationSharing, Error, "Passed UAnimationSharingSetup '%ls' to remove from AnimationSharingManager that was not registered!", *InSetup->GetName())
300 Иначе
302   Вызывает UE_LOGF(LogAnimationSharing, Error, "Passed null UAnimationSharingSetup to remove from AnimationSharingManager!")
```

<a id="sym-136754"></a>

## UAnimationSharingManager::GetScalabilitySettings

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 306 · function

```
const FAnimationSharingScalability & UAnimationSharingManager::GetScalabilitySettings(const UAnimationSharingSetup * InSetup) const
```

Границы Ctags · строки 306–326

```
308 Если (InSetup != nullptr)
310   Объявляет — const TObjectPtr<UAnimSharingInstance>* FirstMatchingSharingInstance = PerSkeletonData.FindByPredicate([InSetup](TObjectPtr<UAnimSharingInstance>& Instance){ return (Instance != nullptr && Instance->OwnerSetup == InSetup); });
314   Если (FirstMatchingSharingInstance != nullptr && *FirstMatchingSharingInstance != nullptr)
316     Возвращает (*FirstMatchingSharingInstance)->ScalabilitySettings
319 Иначе
319   Если (!PerSkeletonData.IsEmpty())
321     Возвращает PerSkeletonData[0]->ScalabilitySettings
325 Возвращает ScalabilitySettings
```

<a id="sym-136755"></a>

## UAnimationSharingManager::GetScalabilitySettings::__anonba0e61030302

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 310 · function

```
UAnimationSharingManager::GetScalabilitySettings::__anonba0e61030302(TObjectPtr<UAnimSharingInstance>& Instance)
```

Лямбда AST · строки 310–312

```
310 Захват лямбды — [InSetup]
311 Возвращает (Instance != nullptr && Instance->OwnerSetup == InSetup)
```

<a id="sym-136756"></a>

## UAnimationSharingManager::CreateAnimSharingInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 328 · function

```
UAnimSharingInstance * UAnimationSharingManager::CreateAnimSharingInstance()
```

AST · строки 328–331

```
330 Возвращает NewObject<UAnimSharingInstance>(this)
```

<a id="sym-136757"></a>

## UAnimationSharingManager::SetupPerSkeletonData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 334 · function

```
void UAnimationSharingManager::SetupPerSkeletonData(const FPerSkeletonAnimationSharingSetup & SkeletonSetup)
```

AST · строки 334–337

```
336 Вызывает SetupPerSkeletonData(SkeletonSetup, nullptr, FAnimationSharingScalability())
```

<a id="sym-136758"></a>

## UAnimationSharingManager::SetupPerSkeletonData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 339 · function

```
void UAnimationSharingManager::SetupPerSkeletonData(const FPerSkeletonAnimationSharingSetup & SkeletonSetup,const UAnimationSharingSetup * SharingSetup,const FAnimationSharingScalability & ScalabilitySettingsForSkeleton)
```

AST · строки 339–393

```
341 Объявляет — const USkeleton* Skeleton = SkeletonSetup.Skeleton;
342 Если (PerSkeletonData.Num() < MaxSkeletonIndex)
344   Объявляет — UAnimationSharingStateProcessor* Processor = SkeletonSetup.StateProcessorClass ? SkeletonSetup.StateProcessorClass->GetDefaultObject<UAnimationSharingStateProcessor>() : nullptr;
345   Объявляет — UEnum* StateEnum = Processor ? Processor->GetAnimationStateEnum() : nullptr;
346   Если (Skeleton && StateEnum && Processor)
348     Объявляет — UAnimSharingInstance* Data = CreateAnimSharingInstance();
350     Если (!Skeletons.Contains(Skeleton))
353       Объявляет — const uint32 SkeletonID = NextSkeletonID++;
354       Если (Data->Setup(this, SkeletonSetup, &ScalabilitySettingsForSkeleton, SkeletonID))
356         Записывает в Data->OwnerSetup значение SharingSetup
357         Вызывает SkeletonIDToSkeletonIndexMap.Add(static_cast<uint8>(SkeletonID), static_cast<uint8>(PerSkeletonData.Num()))
359         Вызывает PerSkeletonData.Add(Data)
360         Вызывает Skeletons.Add(Skeleton)
362       Иначе
364         Вызывает UE_LOGF(LogAnimationSharing, Error, "Errors found when initializing Animation Sharing Data for Skeleton (%ls)!", Skeleton ? *Skeleton->GetName() : TEXT("None"))
368       Если (NextSkeletonID > MaxSkeletonID)
370         Вызывает UE_LOGF(LogAnimationSharing, Error, "Reached max number of skeletons IDs supported by anim sharing manager. Skeleton Id will be rolled over!")
371         Записывает в NextSkeletonID значение 0
374     Иначе
376       Вызывает UE_LOGF(LogAnimationSharing, Error, "Skeleton (%ls) is being registered by sharing setup (%ls) but skeleton was already added previously!", Skeleton ? *Skeleton->GetName() : TEXT("None"), SharingSetup ? *SharingSetup->GetName() : TEXT("None"))
380   Иначе
382     Вызывает UE_LOGF(LogAnimationSharing, Error, "Invalid Skeleton (%ls), State Enum (%ls) or State Processor (%ls)!", Skeleton ? *Skeleton->GetName() : TEXT("None"), StateEnum ? *StateEnum->GetName() : TEXT("None"), Processor ? *Processor->GetName() : TEXT("None"))
388 Иначе
390   Вызывает UE_LOGF(LogAnimationSharing, Error, "Skeleton (%ls) could not be added as reached max number of skeletons supported by anim sharing manager!", Skeleton ? *Skeleton->GetName() : TEXT("None"))
```

<a id="sym-136759"></a>

## UAnimationSharingManager::CreateActorHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 395 · function

```
uint32 UAnimationSharingManager::CreateActorHandle(uint8 SkeletonID,uint32 ActorIndex) const
```

AST · строки 395–399

```
397 Вызывает ensureMsgf(ActorIndex <= 0xFFFFFF, TEXT("Invalid Actor Handle due to overflow"))
398 Возвращает (SkeletonID << 24) | ActorIndex
```

<a id="sym-136760"></a>

## UAnimationSharingManager::GetSkeletonIndexFromHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 401 · function

```
uint8 UAnimationSharingManager::GetSkeletonIndexFromHandle(uint32 InHandle) const
```

AST · строки 401–412

```
403 Объявляет — const uint8 SkeletonID = (InHandle & 0xFF000000) >> 24;
404 Объявляет — const uint8* SkeletonIndex = SkeletonIDToSkeletonIndexMap.Find(SkeletonID);
406 Если (SkeletonIndex)
408   Возвращает *SkeletonIndex
411 Возвращает static_cast<uint8>(MaxSkeletonIndex)
```

<a id="sym-136761"></a>

## UAnimationSharingManager::GetActorIndexFromHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 414 · function

```
uint32 UAnimationSharingManager::GetActorIndexFromHandle(uint32 InHandle) const
```

AST · строки 414–417

```
416 Возвращает (InHandle & 0x00FFFFFF)
```

<a id="sym-136762"></a>

## UAnimationSharingManager::Tick

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 419 · function

```
void UAnimationSharingManager::Tick(float DeltaTime)
```

AST · строки 419–502

```
421 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimationSharing_Tick)
423 Объявляет — const float WorldTime = static_cast<float>(GetWorld()->GetTimeSeconds());
426 Объявляет — int32 TotalNumBlends = 0;
427 Объявляет — int32 TotalNumOnDemands = 0;
428 Объявляет — int32 TotalNumComponents = 0;
429 Объявляет — int32 TotalNumActors = 0;
431 Объявляет — int32 TotalNumRunningStates = 0;
432 Объявляет — int32 TotalNumRunningComponents = 0;
435 Цикл — for (int32 Index = 0; Index < PerSkeletonData.Num(); ++Index)
437   Объявляет — UAnimSharingInstance* Instance = PerSkeletonData[Index];
438   Записывает в Instance->WorldTime значение WorldTime
441   Вызывает Instance->TickBlendInstances()
442   Вызывает Instance->TickOnDemandInstances()
443   Вызывает Instance->TickAdditiveInstances()
446   Вызывает Instance->TickActorStates()
449   Вызывает Instance->KickoffInstances()
451   Ветка препроцессора — #if !UE_BUILD_SHIPPING
452     Если (GAnimationSharingDebugging >= 1)
454       Вызывает Instance->TickDebugInformation()
458   Вызывает Instance->TickAnimationStates()
460   Ветка препроцессора — #if DETAIL_STATS
462     Обновляет TotalNumOnDemands операцией += с Instance->OnDemandInstances.Num()
463     Обновляет TotalNumBlends операцией += с Instance->BlendInstances.Num()
464     Обновляет TotalNumActors операцией += с Instance->PerActorData.Num()
465     Обновляет TotalNumComponents операцией += с Instance->PerComponentData.Num()
467     Перебор — for (FPerStateData& StateData : Instance->PerStateData)
469       Если (StateData.InUseComponentFrameBits.Contains(true))
471         Операция — ++TotalNumRunningStates
474       Цикл — for (int32 ComponentIndex = 0; ComponentIndex < StateData.PreviousInUseComponentFrameBits.Num(); ++ComponentIndex)
476         Если (StateData.PreviousInUseComponentFrameBits[ComponentIndex] == true)
478           Операция — ++TotalNumRunningComponents
485 Ветка препроцессора — #if DETAIL_STATS
486   Вызывает SET_DWORD_STAT(STAT_AnimationSharing_NumOnDemands, TotalNumOnDemands)
487   Вызывает SET_DWORD_STAT(STAT_AnimationSharing_NumBlends, TotalNumBlends)
489   Вызывает SET_DWORD_STAT(STAT_AnimationSharing_NumActors, TotalNumActors)
490   Вызывает SET_DWORD_STAT(STAT_AnimationSharing_NumComponent, TotalNumComponents)
492   Вызывает SET_DWORD_STAT(STAT_AnimationSharing_NumBlends, TotalNumBlends)
495 Ветка препроцессора — #if CSV_STATS
496   Вызывает CSV_CUSTOM_STAT_GLOBAL(NumOnDemands, TotalNumOnDemands, ECsvCustomStatOp::Set)
497   Вызывает CSV_CUSTOM_STAT_GLOBAL(NumBlends, TotalNumBlends, ECsvCustomStatOp::Set)
498   Вызывает CSV_CUSTOM_STAT_GLOBAL(NumRunningStates, TotalNumRunningStates, ECsvCustomStatOp::Set)
499   Вызывает CSV_CUSTOM_STAT_GLOBAL(NumRunningComponents, TotalNumRunningComponents, ECsvCustomStatOp::Set)
```

<a id="sym-136763"></a>

## UAnimationSharingManager::RegisterActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 504 · function

```
bool UAnimationSharingManager::RegisterActor(AActor * InActor,FUpdateActorHandle CallbackDelegate)
```

AST · строки 504–545

```
506 Если (!UAnimationSharingManager::AnimationSharingEnabled())
508   Возвращает false
511 Если (InActor)
513   Объявляет — TArray<USkeletalMeshComponent*, TInlineAllocator<1>> OwnedComponents;
514   Вызывает InActor->GetComponents(OwnedComponents)
515   Вызывает checkf(OwnedComponents.Num(), TEXT("No SkeletalMeshComponents found in actor!"))
517   Объявляет — const USkeleton* UsedSkeleton = [&OwnedComponents]() { const USkeleton* CurrentSkeleton = nullptr; for (USkeletalMeshComponent* SkeletalMeshComponent : OwnedComponents) { const USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset(); const USkeleton* Skeleton = Mesh->GetSkeleton(); if (CurrentSkeleton == nullptr) { CurrentSkeleton = Skeleton; } else if (CurrentSkeleton != Skeleton) { if (!CurrentSkeleton->IsCompatibleMesh(Mesh)) { checkf(false, TEXT("Multiple different skeletons within same actor")); } } } return CurrentSkeleton; }();
541   Возвращает RegisterActorWithSkeleton(InActor, UsedSkeleton, CallbackDelegate)
544 Возвращает false
```

<a id="sym-136764"></a>

## UAnimationSharingManager::RegisterActor::__anonba0e61030402

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 518 · function

```
UAnimationSharingManager::RegisterActor::__anonba0e61030402()
```

Лямбда AST · строки 518–539

```
517 Захват лямбды — [&OwnedComponents]
519 Объявляет — const USkeleton* CurrentSkeleton = nullptr;
520 Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : OwnedComponents)
522   Объявляет — const USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
523   Объявляет — const USkeleton* Skeleton = Mesh->GetSkeleton();
525   Если (CurrentSkeleton == nullptr)
527     Записывает в CurrentSkeleton значение Skeleton
529   Иначе
529     Если (CurrentSkeleton != Skeleton)
531       Если (!CurrentSkeleton->IsCompatibleMesh(Mesh))
533         Вызывает checkf(false, TEXT("Multiple different skeletons within same actor"))
538 Возвращает CurrentSkeleton
```

<a id="sym-136765"></a>

## UAnimationSharingManager::RegisterActorWithSkeleton

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 547 · function

```
bool UAnimationSharingManager::RegisterActorWithSkeleton(AActor * InActor,const USkeleton * SharingSkeleton,FUpdateActorHandle CallbackDelegate)
```

AST · строки 547–615

```
549 Если (!UAnimationSharingManager::AnimationSharingEnabled())
551   Возвращает false
554 Объявляет — const uint32 InstanceIdx = [this, SharingSkeleton]() -> uint32 { uint32 ArrayIndex = Skeletons.IndexOfByPredicate([SharingSkeleton](const USkeleton* Skeleton) { return (Skeleton == SharingSkeleton); }); return ArrayIndex; }();
563 Если (InstanceIdx != INDEX_NONE)
565   Объявляет — TArray<USkeletalMeshComponent*, TInlineAllocator<1>> OwnedComponents;
566   Вызывает InActor->GetComponents(OwnedComponents)
567   Вызывает checkf(OwnedComponents.Num(), TEXT("No SkeletalMeshComponents found in actor!"))
569   Объявляет — UAnimSharingInstance* Data = PerSkeletonData[InstanceIdx];
570   Если (Data->AnimSharingManager != nullptr)
573     Объявляет — const int32 ActorIndex = Data->RegisteredActors.Add(InActor);
575     Объявляет — FPerActorData& ActorData = Data->PerActorData.AddZeroed_GetRef();
576     Записывает в ActorData.BlendInstanceIndex значение ActorData.OnDemandInstanceIndex = ActorData.AdditiveInstanceIndex = INDEX_NONE
577     Записывает в ActorData.SignificanceValue значение Data->SignificanceManager->GetSignificance(InActor)
578     Записывает в ActorData.UpdateActorHandleDelegate значение CallbackDelegate
580     Объявляет — bool bShouldProcess = true;
581     Записывает в ActorData.CurrentState значение ActorData.PreviousState = Data->DetermineStateForActor(ActorIndex, bShouldProcess)
583     Перебор — for (USkeletalMeshComponent* Component : OwnedComponents)
585       Объявляет — FPerComponentData& ComponentData = Data->PerComponentData.AddZeroed_GetRef();
586       Записывает в ComponentData.ActorIndex значение ActorIndex
587       Записывает в ComponentData.WeakComponent значение Component
589       Вызывает Component->SetComponentTickEnabled(false)
590       Записывает в Component->PrimaryComponentTick.bCanEverTick значение false
591       Записывает в Component->bIgnoreLeaderPoseComponentLOD значение true
593       Вызывает ActorData.ComponentIndices.Add(Data->PerComponentData.Num() - 1)
596     Вызывает Data->SetupFollowerComponent(ActorData.CurrentState, ActorIndex)
598     Если (Data->PerStateData[ActorData.CurrentState].bIsOnDemand && ActorData.OnDemandInstanceIndex != INDEX_NONE)
601       Записывает в Data->OnDemandInstances[ActorData.OnDemandInstanceIndex].bActive значение true
602       Записывает в Data->OnDemandInstances[ActorData.OnDemandInstanceIndex].StartTime значение Data->WorldTime
606     Объявляет — const int32 ActorHandle = CreateActorHandle(IntCastChecked<uint8>(Data->SkeletonID), ActorIndex);
608     Вызывает ActorData.UpdateActorHandleDelegate.ExecuteIfBound(ActorHandle)
610     Возвращает true
614 Возвращает false
```

<a id="sym-136766"></a>

## UAnimationSharingManager::RegisterActorWithSkeleton::__anonba0e61030502

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 555 · function

```
uint32 UAnimationSharingManager::RegisterActorWithSkeleton::__anonba0e61030502()
```

Лямбда AST · строки 555–561

```
554 Захват лямбды — [this, SharingSkeleton]
556 Объявляет — uint32 ArrayIndex = Skeletons.IndexOfByPredicate([SharingSkeleton](const USkeleton* Skeleton) { return (Skeleton == SharingSkeleton); });
560 Возвращает ArrayIndex
```

<a id="sym-136767"></a>

## UAnimationSharingManager::RegisterActorWithSkeleton::__anonba0e61030502::__anonba0e61030602

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 557 · function

```
UAnimationSharingManager::RegisterActorWithSkeleton::__anonba0e61030502::__anonba0e61030602(const USkeleton* Skeleton)
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — [SharingSkeleton]
558 Возвращает (Skeleton == SharingSkeleton)
```

<a id="sym-136768"></a>

## UAnimationSharingManager::RegisterActorWithSkeletonBP

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 617 · function

```
bool UAnimationSharingManager::RegisterActorWithSkeletonBP(AActor * InActor,const USkeleton * SharingSkeleton)
```

AST · строки 617–620

```
619 Возвращает RegisterActorWithSkeleton(InActor, SharingSkeleton, FUpdateActorHandle::CreateLambda([](int32 A) {}))
```

<a id="sym-136769"></a>

## UAnimationSharingManager::RegisterActorWithSkeletonBP::__anonba0e61030702

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 619 · function

```
UAnimationSharingManager::RegisterActorWithSkeletonBP::__anonba0e61030702(int32 A)
```

Лямбда AST · строки 619–619

```
619 Захват лямбды — []
619 Пустое тело функции.
```

<a id="sym-136770"></a>

## UAnimationSharingManager::UnregisterActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 622 · function

```
bool UAnimationSharingManager::UnregisterActor(AActor * InActor)
```

AST · строки 622–714

```
624 Если (!UAnimationSharingManager::AnimationSharingEnabled())
626   Возвращает false
629 Объявляет — int32 UnregisterCounter = 0;
630 Цикл — for (int32 SkeletonIndex = 0; SkeletonIndex < PerSkeletonData.Num(); ++SkeletonIndex)
632   Объявляет — UAnimSharingInstance* SkeletonData = PerSkeletonData[SkeletonIndex];
633   Объявляет — const int32 ActorIndex = SkeletonData->RegisteredActors.IndexOfByKey(InActor);
635   Если (ActorIndex != INDEX_NONE )
637     Объявляет — const FPerActorData& ActorData = SkeletonData->PerActorData[ActorIndex];
639     Объявляет — const bool bNeedsSwap = SkeletonData->PerActorData.Num() > 1 && ActorIndex != SkeletonData->PerActorData.Num() - 1;
641     Перебор — for (int32 ComponentIndex : ActorData.ComponentIndices)
643       Если (USkeletalMeshComponent* Component = SkeletonData->GetComponent(SkeletonData->PerComponentData[ComponentIndex]))
645         Вызывает Component->SetLeaderPoseComponent(nullptr, true)
646         Записывает в Component->PrimaryComponentTick.bCanEverTick значение true
647         Вызывает Component->SetComponentTickEnabled(true)
649       Вызывает SkeletonData->RemoveComponent(ComponentIndex)
652     Объявляет — const int32 SwapIndex = SkeletonData->PerActorData.Num() - 1;
655     Перебор — for (FBlendInstance& Instance : SkeletonData->BlendInstances)
657       Вызывает Instance.ActorIndices.Remove(ActorIndex)
660       Объявляет — const uint32 SwapActorIndex = bNeedsSwap ? Instance.ActorIndices.IndexOfByKey(SwapIndex) : INDEX_NONE;
661       Если (SwapActorIndex != INDEX_NONE)
663         Записывает в Instance.ActorIndices[SwapActorIndex] значение ActorIndex
668     Перебор — for (FOnDemandInstance& Instance : SkeletonData->OnDemandInstances)
670       Вызывает Instance.ActorIndices.Remove(ActorIndex)
673       Объявляет — const uint32 SwapActorIndex = bNeedsSwap ? Instance.ActorIndices.IndexOfByKey(SwapIndex) : INDEX_NONE;
674       Если (SwapActorIndex != INDEX_NONE)
676         Записывает в Instance.ActorIndices[SwapActorIndex] значение ActorIndex
681     Перебор — for (FAdditiveInstance& Instance : SkeletonData->AdditiveInstances)
683       Если (Instance.ActorIndex == ActorIndex)
685         Записывает в Instance.ActorIndex значение INDEX_NONE
687       Иначе
687         Если (bNeedsSwap && Instance.ActorIndex == SwapIndex)
689           Записывает в Instance.ActorIndex значение ActorIndex
693     Если (bNeedsSwap)
696       Перебор — for (uint32 ComponentIndex : SkeletonData->PerActorData[SwapIndex].ComponentIndices)
698         Записывает в SkeletonData->PerComponentData[ComponentIndex].ActorIndex значение ActorIndex
702       Вызывает SkeletonData->PerActorData[SwapIndex].UpdateActorHandleDelegate.ExecuteIfBound(CreateActorHandle(IntCastChecked<uint8>(SkeletonData->SkeletonID), ActorIndex))
705     Вызывает SkeletonData->PerActorData.RemoveAtSwap(ActorIndex, EAllowShrinking::No)
706     Вызывает SkeletonData->RegisteredActors.RemoveAtSwap(ActorIndex, EAllowShrinking::No)
708     Операция — UnregisterCounter++
713 Возвращает UnregisterCounter > 0
```

<a id="sym-136771"></a>

## UAnimationSharingManager::UpdateSignificanceForActorHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 716 · function

```
void UAnimationSharingManager::UpdateSignificanceForActorHandle(uint32 InHandle,float InValue)
```

AST · строки 716–723

```
719 Если (FPerActorData* ActorData = GetActorDataByHandle(InHandle))
721   Записывает в ActorData->SignificanceValue значение InValue
```

<a id="sym-136772"></a>

## UAnimationSharingManager::GetActorDataByHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 725 · function

```
FPerActorData * UAnimationSharingManager::GetActorDataByHandle(uint32 InHandle)
```

AST · строки 725–751

```
727 Объявляет — FPerActorData* ActorDataPtr = nullptr;
729 Если (InHandle == InvalidActorHandle)
731   Возвращает ActorDataPtr
734 Объявляет — uint8 SkeletonIndex = GetSkeletonIndexFromHandle(InHandle);
736 Если (SkeletonIndex == MaxSkeletonIndex)
738   Возвращает ActorDataPtr
741 Объявляет — uint32 ActorIndex = GetActorIndexFromHandle(InHandle);
742 Если (PerSkeletonData.IsValidIndex(SkeletonIndex))
744   Если (PerSkeletonData[SkeletonIndex]->PerActorData.IsValidIndex(ActorIndex))
746     Записывает в ActorDataPtr значение &PerSkeletonData[SkeletonIndex]->PerActorData[ActorIndex]
750 Возвращает ActorDataPtr
```

<a id="sym-136773"></a>

## UAnimationSharingManager::ClearActorData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 753 · function

```
void UAnimationSharingManager::ClearActorData()
```

AST · строки 753–762

```
755 Вызывает UnregisterAllActors()
757 Перебор — for (UAnimSharingInstance* Data : PerSkeletonData)
759   Вызывает Data->BlendInstances.Empty()
760   Вызывает Data->OnDemandInstances.Empty()
```

<a id="sym-136774"></a>

## UAnimationSharingManager::UnregisterAllActors

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 764 · function

```
void UAnimationSharingManager::UnregisterAllActors()
```

AST · строки 764–770

```
766 Перебор — for (UAnimSharingInstance* Data : PerSkeletonData)
768   Вызывает Data->UnregisterAllActors()
```

<a id="sym-136775"></a>

## UAnimationSharingManager::SetLeaderComponentsVisibility

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 772 · function

```
void UAnimationSharingManager::SetLeaderComponentsVisibility(bool bVisible)
```

AST · строки 772–800

```
774 Перебор — for (UAnimSharingInstance* Data : PerSkeletonData)
776   Перебор — for (FPerStateData& StateData : Data->PerStateData)
778     Перебор — for (USkeletalMeshComponent* Component : StateData.Components)
780       Вызывает Component->SetVisibility(bVisible)
784   Перебор — for (FTransitionBlendInstance* Instance : Data->BlendInstanceStack.AvailableInstances)
786     Если (USceneComponent* Component = Instance->GetComponent())
788       Вызывает Component->SetVisibility(bVisible)
792   Перебор — for (FTransitionBlendInstance* Instance : Data->BlendInstanceStack.InUseInstances)
794     Если (USceneComponent* Component = Instance->GetComponent())
796       Вызывает Component->SetVisibility(bVisible)
```

<a id="sym-136776"></a>

## UAnimationSharingManager::AnimationSharingEnabled

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 802 · function

```
bool UAnimationSharingManager::AnimationSharingEnabled()
```

Результат определяет оператор == для левого операнда GAnimationSharingEnabled и правого операнда 1.

AST · строки 802–805

```
804 Возвращает GAnimationSharingEnabled == 1
```

<a id="sym-136777"></a>

## UAnimationSharingManager::CreateAnimationSharingManager

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 807 · function

```
bool UAnimationSharingManager::CreateAnimationSharingManager(UObject * WorldContextObject,const UAnimationSharingSetup * Setup)
```

AST · строки 807–815

```
809 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
811   Возвращает FAnimSharingModule::CreateAnimationSharingManager(World, Setup)
814 Возвращает false
```

<a id="sym-136778"></a>

## UAnimationSharingManager::SetDebugMaterial

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 817 · function

```
void UAnimationSharingManager::SetDebugMaterial(USkeletalMeshComponent * Component,uint8 State)
```

AST · строки 817–829

```
819 Ветка препроцессора — #if DEBUG_MATERIALS
820   Если (GAnimationSharingDebugging >= 1 && GAnimationSharingDisableDebugMaterials == 0 && DebugMaterials.IsValidIndex(State))
822     Объявляет — const int32 NumMaterials = Component->GetNumMaterials();
823     Цикл — for (int32 Index = 0; Index < NumMaterials; ++Index)
825       Вызывает Component->SetMaterial(Index, DebugMaterials[State])
```

<a id="sym-136779"></a>

## UAnimationSharingManager::SetDebugMaterialForActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 831 · function

```
void UAnimationSharingManager::SetDebugMaterialForActor(UAnimSharingInstance * Data,uint32 ActorIndex,uint8 State)
```

AST · строки 831–842

```
833 Ветка препроцессора — #if DEBUG_MATERIALS
834   Перебор — for (uint32 ComponentIndex : Data->PerActorData[ActorIndex].ComponentIndices)
836     Если (USkeletalMeshComponent* Component = Data->GetComponent(Data->PerComponentData[ComponentIndex]))
838       Вызывает SetDebugMaterial(Component, State)
```

<a id="sym-136780"></a>

## UAnimationSharingManager::GetPlatformName

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 845 · function

```
FName UAnimationSharingManager::GetPlatformName()
```

AST · строки 845–855

```
847 Объявляет — const FString PlatformString = CVarAnimSharing_PreviewScalabilityPlatform.GetValueOnAnyThread();
848 Если (PlatformString.IsEmpty())
850   Возвращает FName(FPlatformProperties::IniPlatformName())
853 Объявляет — FName PlatformNameFromString(*PlatformString);
854 Возвращает PlatformNameFromString
```

<a id="sym-136781"></a>

## UAnimSharingInstance::GetComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 858 · function

```
USkeletalMeshComponent * UAnimSharingInstance::GetComponent(const FPerComponentData & Component)
```

AST · строки 858–868

```
860 Если (Component.WeakComponent.IsValid())
862   Возвращает Component.WeakComponent.Get()
865 Вызывает UE_LOGF(LogAnimationSharing, Warning, "Stale SkeletalMeshComponent\n\tActor Index: %i\n\tActor: %ls", Component.ActorIndex, RegisteredActors[Component.ActorIndex].Get() ? *RegisteredActors[Component.ActorIndex]->GetName() : TEXT("None"))
867 Возвращает nullptr
```

<a id="sym-136782"></a>

## UAnimSharingInstance::BeginDestroy

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 870 · function

```
void UAnimSharingInstance::BeginDestroy()
```

AST · строки 870–894

```
872 Вызывает Super::BeginDestroy()
874 Вызывает UnregisterAllActors()
876 Если (UWorld* World = GetWorld())
878   Если (SharingActor)
880     Вызывает World->DestroyActor(SharingActor)
884 Вызывает PerStateData.Empty()
885 Записывает в StateProcessor значение nullptr
886 Записывает в StateEnum значение nullptr
887 Записывает в OwnerSetup значение nullptr
888 Вызывает BlendInstances.Empty()
889 Вызывает OnDemandInstances.Empty()
890 Вызывает AdditiveInstances.Empty()
891 Вызывает UsedAnimationSequences.Empty()
892 Записывает в SignificanceManager значение nullptr
893 Записывает в AnimSharingManager значение nullptr
```

<a id="sym-136783"></a>

## UAnimSharingInstance::UnregisterAllActors

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 896 · function

```
void UAnimSharingInstance::UnregisterAllActors()
```

AST · строки 896–923

```
898 Цикл — for (int32 ActorIndex = 0; ActorIndex < RegisteredActors.Num(); ++ActorIndex)
900   Объявляет — AActor* RegisteredActor = RegisteredActors[ActorIndex];
901   Если (RegisteredActor)
903     Объявляет — FPerActorData& ActorData = PerActorData[ActorIndex];
904     Перебор — for (int32 ComponentIndex : ActorData.ComponentIndices)
906       Если (USkeletalMeshComponent* Component = GetComponent(PerComponentData[ComponentIndex]))
908         Вызывает Component->SetLeaderPoseComponent(nullptr, true)
909         Записывает в Component->PrimaryComponentTick.bCanEverTick значение true
910         Вызывает Component->SetComponentTickEnabled(true)
911         Записывает в Component->bRecentlyRendered значение false
914     Вызывает ActorData.ComponentIndices.Empty()
916     Вызывает ActorData.UpdateActorHandleDelegate.ExecuteIfBound(UAnimationSharingManager::GetInvalidActorHandle())
920 Вызывает PerActorData.Empty()
921 Вызывает PerComponentData.Empty()
922 Вызывает RegisteredActors.Empty()
```

<a id="sym-136784"></a>

## UAnimSharingInstance::DetermineStateForActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 925 · function

```
uint8 UAnimSharingInstance::DetermineStateForActor(uint32 ActorIndex,bool & bShouldProcess)
```

AST · строки 925–939

```
927 Объявляет — const FPerActorData& ActorData = PerActorData[ActorIndex];
928 Объявляет — int32 State = 0;
929 Если (bNativeStateProcessor)
931   Вызывает StateProcessor->ProcessActorState_Implementation(State, RegisteredActors[ActorIndex], ActorData.CurrentState, ActorData.OnDemandInstanceIndex != INDEX_NONE ? OnDemandInstances[ActorData.OnDemandInstanceIndex].State : INDEX_NONE, bShouldProcess)
933 Иначе
935   Вызывает StateProcessor->ProcessActorState(State, RegisteredActors[ActorIndex], ActorData.CurrentState, ActorData.OnDemandInstanceIndex != INDEX_NONE ? OnDemandInstances[ActorData.OnDemandInstanceIndex].State : INDEX_NONE, bShouldProcess)
938 Возвращает FMath::Max((uint8)0, IntCastChecked<uint8>(State))
```

<a id="sym-136785"></a>

## UAnimSharingInstance::Setup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 941 · function

```
bool UAnimSharingInstance::Setup(UAnimationSharingManager * AnimationSharingManager,const FPerSkeletonAnimationSharingSetup & SkeletonSetup,const FAnimationSharingScalability * InScalabilitySettings,uint32 InSkeletonID)
```

AST · строки 941–1035

```
943 Объявляет — USkeletalMesh* SkeletalMesh = SkeletonSetup.SkeletalMesh;
945 Если (UAnimationSharingStateProcessor* Processor = SkeletonSetup.StateProcessorClass.GetDefaultObject())
947   Записывает в StateProcessor значение Processor
948   Записывает в bNativeStateProcessor значение SkeletonSetup.StateProcessorClass->HasAnyClassFlags(CLASS_Native)
951 Объявляет — bool bErrors = false;
953 Если (SkeletalMesh && StateProcessor)
955   Записывает в SkeletonID значение InSkeletonID
957   Записывает в SkeletalMeshBounds значение SkeletalMesh->GetBounds().BoxExtent * 2
958   Записывает в ScalabilitySettings значение *InScalabilitySettings
959   Записывает в StateEnum значение StateProcessor->GetAnimationStateEnum()
960   Объявляет — const uint32 NumStates = StateEnum->NumEnums();
961   Вызывает PerStateData.AddDefaulted(NumStates)
963   Объявляет — UWorld* World = GetWorld();
964   Записывает в SharingActor значение World->SpawnActor<AActor>()
966   Записывает в SharingActor->bReplayRewindable значение true
967   Записывает в SignificanceManager значение USignificanceManager::Get<USignificanceManager>(World)
968   Записывает в AnimSharingManager значение AnimationSharingManager
971   Записывает в NumSetups значение 0
972   Перебор — for (const FAnimationStateEntry& StateEntry : SkeletonSetup.AnimationStates)
974     Объявляет — const uint8 StateValue = StateEntry.State;
975     Объявляет — const uint32 StateIndex = StateEnum->GetIndexByValue(StateValue);
977     Если (!PerStateData.FindByPredicate([StateValue](const FPerStateData& State) { return State.StateEnumValue == StateValue; }))
979       Объявляет — FPerStateData& StateData = PerStateData[StateIndex];
980       Записывает в StateData.StateEnumValue значение StateValue
981       Вызывает SetupState(StateData, StateEntry, SkeletalMesh, SkeletonSetup, SkeletonID)
984       Если (StateData.Components.Num() == 0)
986         Вызывает UE_LOGF(LogAnimationSharing, Error, "No Components available for State %ls", *StateEnum->GetDisplayNameTextByValue(StateValue).ToString())
987         Записывает в bErrors значение true
990     Иначе
992       Вызывает UE_LOGF(LogAnimationSharing, Error, "Duplicate entries in Animation Setup for State %ls", *StateEnum->GetDisplayNameTextByValue(StateValue).ToString())
993       Записывает в bErrors значение true
997   Если (bErrors)
999     Вызывает PerStateData.Empty()
1003   Если (!bErrors && ScalabilitySettings.UseBlendTransitions.Default)
1005     Объявляет — const uint32 TotalNumberOfBlendActorsRequired = ScalabilitySettings.MaximumNumberConcurrentBlends.Default;
1006     Объявляет — const float ZOffset = static_cast<float>((double)SkeletonID * SkeletalMeshBounds.Z * 2.0);
1007     Цикл — for (uint32 BlendIndex = 0; BlendIndex < TotalNumberOfBlendActorsRequired; ++BlendIndex)
1009       Объявляет — const FVector SpawnLocation(BlendIndex * SkeletalMeshBounds.X, 0.f, ZOffset + SkeletalMeshBounds.Z);
1010       Объявляет — const FName BlendComponentName(*(SkeletalMesh->GetName() + TEXT("_BlendComponent") + FString::FromInt(BlendIndex)));
1011       Объявляет — USkeletalMeshComponent* BlendComponent = NewObject<USkeletalMeshComponent>(SharingActor, BlendComponentName);
1012       Вызывает BlendComponent->RegisterComponent()
1013       Вызывает BlendComponent->SetRelativeLocation(SpawnLocation)
1014       Вызывает BlendComponent->SetSkeletalMesh(SkeletalMesh)
1015       Вызывает BlendComponent->SetVisibility(GLeaderComponentsVisible == 1)
1016       Записывает в BlendComponent->bEnableMaterialParameterCaching значение SkeletonSetup.bEnableMaterialParameterCaching
1018       Записывает в BlendComponent->bPropagateCurvesToFollowers значение ScalabilitySettings.RequireCurvesDuringBlends.Default
1020       Вызывает BlendComponent->PrimaryComponentTick.AddPrerequisite(AnimSharingManager, AnimSharingManager->GetTickFunction())
1022       Объявляет — FTransitionBlendInstance* BlendActor = new FTransitionBlendInstance();
1023       Вызывает BlendActor->Initialise(BlendComponent, SkeletonSetup.BlendAnimBlueprint.Get())
1024       Вызывает BlendInstanceStack.AddInstance(BlendActor)
1028 Иначе
1030   Вызывает UE_LOGF(LogAnimationSharing, Error, "Invalid Skeletal Mesh or State Processing Class")
1031   Записывает в bErrors значение true
1034 Возвращает !bErrors
```

<a id="sym-136786"></a>

## UAnimSharingInstance::Setup::__anonba0e61030802

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 977 · function

```
UAnimSharingInstance::Setup::__anonba0e61030802(const FPerStateData& State)
```

Лямбда AST · строки 977–977

```
977 Захват лямбды — [StateValue]
977 Возвращает State.StateEnumValue == StateValue
```

<a id="sym-136787"></a>

## UAnimSharingInstance::SetupState

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1037 · function

```
void UAnimSharingInstance::SetupState(FPerStateData & StateData,const FAnimationStateEntry & StateEntry,USkeletalMesh * SkeletalMesh,const FPerSkeletonAnimationSharingSetup & SkeletonSetup,uint32 InSkeletonID)
```

AST · строки 1037–1240

```
1040 Объявляет — const float ZOffset = static_cast<float>((double)SkeletonID * SkeletalMeshBounds.Z * 2.0);
1043 Записывает в StateData.bIsOnDemand значение StateEntry.bOnDemand
1044 Записывает в StateData.bIsAdditive значение StateEntry.bAdditive
1045 Записывает в StateData.AdditiveAnimationSequence значение (StateEntry.bAdditive && StateEntry.AnimationSetups.IsValidIndex(0)) ? ToRawPtr(StateEntry.AnimationSetups[0].AnimSequence) : nullptr
1048 Если (StateData.AdditiveAnimationSequence)
1050   Вызывает UsedAnimationSequences.Add(StateData.AdditiveAnimationSequence)
1053 Записывает в StateData.BlendTime значение StateEntry.BlendTime
1054 Записывает в StateData.bReturnToPreviousState значение StateEntry.bReturnToPreviousState
1055 Записывает в StateData.bShouldForwardToState значение StateEntry.bSetNextState
1056 Записывает в StateData.ForwardStateValue значение StateEntry.NextState
1057 Записывает в StateData.bShouldRandomizeOnDemandAnims значение StateEntry.bRandomizeOnDemandAnims
1059 Объявляет — int32 MaximumNumberOfConcurrentInstances = StateEntry.MaximumNumberOfConcurrentInstances.Default;
1060 Ветка препроцессора — #if WITH_EDITOR
1061   Объявляет — const FName PlatformName = UAnimationSharingManager::GetPlatformName();
1062   Записывает в MaximumNumberOfConcurrentInstances значение StateEntry.MaximumNumberOfConcurrentInstances.GetValueForPlatform(PlatformName)
1066 Объявляет — const int32 NumInstancesPerSetup = [MaximumNumberOfConcurrentInstances, &StateEntry]() { int32 TotalEnabled = 0; for (const FAnimationSetup& AnimationSetup : StateEntry.AnimationSetups) { bool bEnabled = AnimationSetup.Enabled.Default; #if WITH_EDITOR const FName PlatformName = UAnimationSharingManager::GetPlatformName(); bEnabled = AnimationSetup.Enabled.GetValueForPlatform(PlatformName); #endif TotalEnabled += bEnabled ? 1 : 0; } return (TotalEnabled > 0) ? FMath::CeilToInt((float)MaximumNumberOfConcurrentInstances / (float)TotalEnabled) : 0; }();
1082 Объявляет — UWorld* World = GetWorld();
1084 Объявляет — TArray<USkeletalMeshComponent*>& Components = StateData.Components;
1085 Цикл — for (int32 SetupIndex = 0; SetupIndex < StateEntry.AnimationSetups.Num(); ++SetupIndex)
1087   Объявляет — const FAnimationSetup& AnimationSetup = StateEntry.AnimationSetups[SetupIndex];
1089   Объявляет — UClass* AnimBPClass = AnimationSetup.AnimBlueprint.Get();
1090   Объявляет — UAnimSequence* AnimSequence = AnimationSetup.AnimSequence;
1092   Если (AnimBPClass == nullptr && AnimSequence == nullptr)
1094     Вызывает UE_LOGF(LogAnimationSharing, Error, "Animation setup entry for state %ls without either a valid Animation Blueprint Class or Animation Sequence", StateEnum ? *StateEnum->GetName() : TEXT("None"))
1095     Переходит к следующей итерации — continue;
1098   Объявляет — bool bEnabled = AnimationSetup.Enabled.Default;
1099   Ветка препроцессора — #if WITH_EDITOR
1100     Записывает в bEnabled значение AnimationSetup.Enabled.GetValueForPlatform(PlatformName)
1104   Если (bEnabled && (AnimBPClass || AnimSequence))
1106     Объявляет — int32 NumRandomizedInstances = AnimationSetup.NumRandomizedInstances.Default;
1107     Ветка препроцессора — #if WITH_EDITOR
1108       Записывает в NumRandomizedInstances значение AnimationSetup.NumRandomizedInstances.GetValueForPlatform(PlatformName)
1110     Объявляет — const uint32 NumInstances = StateEntry.bOnDemand ? NumInstancesPerSetup : FGenericPlatformMath::Max(NumRandomizedInstances, 1);
1111     Цикл — for (uint32 InstanceIndex = 0; InstanceIndex < NumInstances; ++InstanceIndex)
1113       Если (!StateData.bIsAdditive)
1115         Объявляет — const FName StateComponentName(*(SkeletalMesh->GetName() + TEXT("_") + StateEnum->GetNameStringByIndex(StateEntry.State) + FString::FromInt(SetupIndex) + FString::FromInt(InstanceIndex)));
1116         Объявляет — USkeletalMeshComponent* Component = NewObject<USkeletalMeshComponent>(SharingActor, StateComponentName);
1117         Вызывает Component->RegisterComponent()
1119         Вызывает Component->SetRelativeLocation(FVector(NumSetups * SkeletalMeshBounds.X, 0.f, ZOffset))
1121         Вызывает Component->SetSkeletalMesh(SkeletalMesh)
1122         Записывает в Component->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
1124         Вызывает Component->SetForcedLOD(1)
1125         Вызывает Component->SetVisibility(GLeaderComponentsVisible == 1)
1126         Записывает в Component->bPropagateCurvesToFollowers значение StateEntry.bRequiresCurves
1127         Записывает в Component->bEnableMaterialParameterCaching значение SkeletonSetup.bEnableMaterialParameterCaching
1129         Если (AnimBPClass != nullptr && AnimSequence != nullptr && !StateEntry.bOnDemand)
1131           Вызывает Component->SetAnimInstanceClass(AnimBPClass)
1132           Если (UAnimSharingStateInstance* AnimInstance = Cast<UAnimSharingStateInstance>(Component->GetAnimInstance()))
1134             Записывает в AnimInstance->AnimationToPlay значение AnimSequence
1135             Если (InstanceIndex > 0)
1137               Объявляет — const float Steps = (AnimSequence->GetPlayLength() * 0.9f) / static_cast<float>(NumInstances);
1138               Объявляет — const float StartTimeOffset = Steps * static_cast<float>(InstanceIndex);
1139               Записывает в AnimInstance->PermutationTimeOffset значение StartTimeOffset
1142             Записывает в AnimInstance->PlayRate значение StateData.bIsOnDemand ? 0.f : 1.0f
1144             Записывает в AnimInstance->Instance значение this
1145             Записывает в AnimInstance->StateIndex значение StateEntry.State
1146             Записывает в AnimInstance->ComponentIndex значение IntCastChecked<uint8>(Components.Num())
1149             Вызывает StateData.AnimationLengths.Add(AnimSequence->GetPlayLength())
1151             Вызывает AnimInstance->InitializeAnimation(false)
1154         Иначе
1154           Если (AnimSequence != nullptr)
1156             Вызывает Component->PlayAnimation(AnimSequence, true)
1159             Если (StateData.bIsOnDemand)
1161               Вызывает Component->Stop()
1163             Иначе
1165               Если (InstanceIndex > 0)
1167                 Объявляет — const float Steps = (AnimSequence->GetPlayLength() * 0.9f) / static_cast<float>(NumInstances);
1168                 Объявляет — const float StartTimeOffset = Steps * static_cast<float>(InstanceIndex);
1169                 Вызывает Component->SetPosition(StartTimeOffset, false)
1174             Вызывает StateData.AnimationLengths.Add(AnimSequence->GetPlayLength())
1178         Вызывает UAnimationSharingManager::SetDebugMaterial(Component, 0)
1180         Вызывает Component->PrimaryComponentTick.AddPrerequisite(AnimSharingManager, AnimSharingManager->GetTickFunction())
1181         Вызывает Components.Add(Component)
1183       Иначе
1185         Объявляет — const FVector SpawnLocation(FVector(NumSetups * SkeletalMeshBounds.X, 0.f, ZOffset));
1186         Объявляет — const FName AdditiveComponentName(*(SkeletalMesh->GetName() + TEXT("_") + StateEnum->GetNameStringByIndex(StateEntry.State) + FString::FromInt(InstanceIndex)));
1187         Объявляет — USkeletalMeshComponent* AdditiveComponent = NewObject<USkeletalMeshComponent>(SharingActor, AdditiveComponentName);
1188         Вызывает AdditiveComponent->RegisterComponent()
1189         Вызывает AdditiveComponent->SetRelativeLocation(SpawnLocation)
1190         Вызывает AdditiveComponent->SetSkeletalMesh(SkeletalMesh)
1192         Вызывает AdditiveComponent->SetForcedLOD(1)
1193         Вызывает AdditiveComponent->SetVisibility(GLeaderComponentsVisible == 1)
1194         Записывает в AdditiveComponent->bEnableMaterialParameterCaching значение SkeletonSetup.bEnableMaterialParameterCaching
1196         Вызывает AdditiveComponent->PrimaryComponentTick.AddPrerequisite(AnimSharingManager, AnimSharingManager->GetTickFunction())
1198         Объявляет — FAdditiveAnimationInstance* AdditiveInstance = new FAdditiveAnimationInstance();
1199         Вызывает AdditiveInstance->Initialise(AdditiveComponent, SkeletonSetup.AdditiveAnimBlueprint.Get())
1200         Вызывает StateData.AdditiveInstanceStack.AddInstance(AdditiveInstance)
1203         Вызывает StateData.AnimationLengths.Add(AnimSequence->GetPlayLength())
1204         Вызывает Components.Add(AdditiveComponent)
1207       Операция — ++NumSetups
1212 Объявляет — float TotalLength = 0.f;
1213 Перебор — for (float Length : StateData.AnimationLengths)
1215   Обновляет TotalLength операцией += с Length
1217 Объявляет — const float AverageLength = (StateData.AnimationLengths.Num() > 0) ? TotalLength / FMath::Min((float)StateData.AnimationLengths.Num(), 1.f) : 0.f;
1218 Записывает в StateData.WiggleTime значение AverageLength * StateEntry.WiggleTimePercentage
1221 Если (StateData.bIsOnDemand && !StateData.bIsAdditive && StateEntry.AnimationSetups.Num() > 1)
1223   Объявляет — TArray<USkeletalMeshComponent*> RandomizedComponents;
1224   Цикл с условием — while (Components.Num() > 0)
1226     Объявляет — const int32 RandomIndex = FMath::RandRange(0, Components.Num() - 1);
1227     Вызывает RandomizedComponents.Add(Components[RandomIndex])
1228     Вызывает Components.RemoveAt(RandomIndex, 1)
1231   Записывает в Components значение RandomizedComponents
1235 Вызывает StateData.InUseComponentFrameBits.Init(false, Components.Num())
1237 Вызывает StateData.PreviousInUseComponentFrameBits.Init(true, Components.Num())
1239 Вызывает StateData.FollowerTickRequiredFrameBits.Init(false, Components.Num())
```

<a id="sym-136788"></a>

## UAnimSharingInstance::SetupState::__anonba0e61030902

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1067 · function

```
UAnimSharingInstance::SetupState::__anonba0e61030902()
```

Лямбда AST · строки 1067–1080

```
1066 Захват лямбды — [MaximumNumberOfConcurrentInstances, &StateEntry]
1068 Объявляет — int32 TotalEnabled = 0;
1069 Перебор — for (const FAnimationSetup& AnimationSetup : StateEntry.AnimationSetups)
1071   Объявляет — bool bEnabled = AnimationSetup.Enabled.Default;
1072   Ветка препроцессора — #if WITH_EDITOR
1073     Объявляет — const FName PlatformName = UAnimationSharingManager::GetPlatformName();
1074     Записывает в bEnabled значение AnimationSetup.Enabled.GetValueForPlatform(PlatformName)
1076   Обновляет TotalEnabled операцией += с bEnabled ? 1 : 0
1079 Возвращает (TotalEnabled > 0) ? FMath::CeilToInt((float)MaximumNumberOfConcurrentInstances / (float)TotalEnabled) : 0
```

<a id="sym-136789"></a>

## UAnimSharingInstance::GetAnimAssetNameAndData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1243 · function

```
void UAnimSharingInstance::GetAnimAssetNameAndData(const uint32 StateIdx,const uint32 CompIdx,FString & AnimAssetName,float & AnimTime,float & AnimLength) const
```

AST · строки 1243–1290

```
1245 Если (PerStateData[StateIdx].Components.IsValidIndex(CompIdx))
1247   Объявляет — USkeletalMeshComponent* Comp = PerStateData[StateIdx].Components[CompIdx];
1248   Объявляет — const EAnimationMode::Type AnimMode = Comp->GetAnimationMode();
1249   Выбор ветви — switch (AnimMode)
1251     Ветка EAnimationMode::AnimationSingleNode
1253       Если (UAnimSingleNodeInstance* SingleNodeAnimInstance = Comp->GetSingleNodeInstance())
1255         Если (UAnimationAsset* AnimAsset = SingleNodeAnimInstance->GetAnimationAsset())
1257           Записывает в AnimAssetName значение AnimAsset->GetName()
1259         Записывает в AnimTime значение SingleNodeAnimInstance->GetCurrentTime()
1260         Записывает в AnimLength значение SingleNodeAnimInstance->GetLength()
1263       Выходит из ближайшего цикла или switch — break;
1265     Ветка EAnimationMode::AnimationBlueprint
1267       Если (UAnimInstance* AnimInstance = Comp->GetAnimInstance())
1269         Записывает в AnimAssetName значение AnimInstance->GetName()
1271         Объявляет — static FName AnimGraphName(TEXT("AnimGraph"));
1272         Объявляет — TArray<const FAnimNode_AssetPlayerRelevancyBase*> PlayerArray = AnimInstance->GetInstanceRelevantAssetPlayers(AnimGraphName);
1273         Если (PlayerArray.Num() > 0)
1275           Если (UAnimationAsset* AnimAsset = PlayerArray[0]->GetAnimAsset())
1277             Записывает в AnimAssetName значение AnimAsset->GetName()
1279           Записывает в AnimTime значение PlayerArray[0]->GetCurrentAssetTime()
1280           Записывает в AnimLength значение PlayerArray[0]->GetCurrentAssetLength()
1284       Выходит из ближайшего цикла или switch — break;
1286     Ветка default
1287       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-136790"></a>

## UAnimSharingInstance::GetDebugStateString

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1292 · function

```
FString UAnimSharingInstance::GetDebugStateString(uint8 State,const uint32 CompIdx,uint32 OnDemandInstanceIndex) const
```

AST · строки 1292–1316

```
1294 Если (OnDemandInstanceIndex != INDEX_NONE && OnDemandInstances.IsValidIndex(OnDemandInstanceIndex))
1296   Объявляет — const FOnDemandInstance& OnDemandInstance = OnDemandInstances[OnDemandInstanceIndex];
1297   Объявляет — const uint32 OnDemandStateIdx = OnDemandInstance.State;
1298   Объявляет — const uint32 OnDemandCompIdx = OnDemandInstance.UsedPerStateComponentIndex;
1300   Объявляет — FString OnDemandAnimName;
1301   Объявляет — float OnDemandAnimTime = 0.0f;
1302   Объявляет — float OnDemandAnimLength = 0.0f;
1303   Вызывает GetAnimAssetNameAndData(OnDemandStateIdx, OnDemandCompIdx, OnDemandAnimName, OnDemandAnimTime, OnDemandAnimLength)
1305   Возвращает FString::Printf(TEXT("On Demand [%i] Anim %s [%.2f / %.2f] {%d}"), OnDemandInstanceIndex, *OnDemandAnimName, OnDemandAnimTime, OnDemandAnimLength, OnDemandCompIdx)
1307 Иначе
1309   Объявляет — FString AnimName;
1310   Объявляет — float AnimTime = 0.0f;
1311   Объявляет — float AnimLength = 0.0f;
1312   Вызывает GetAnimAssetNameAndData(State, CompIdx, AnimName, AnimTime, AnimLength)
1314   Возвращает FString::Printf(TEXT("%s [%.2f / %.2f] {%d}"), *AnimName, AnimTime, AnimLength, CompIdx)
```

<a id="sym-136791"></a>

## UAnimSharingInstance::TickDebugInformation

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1319 · function

```
void UAnimSharingInstance::TickDebugInformation()
```

AST · строки 1319–1440

```
1321 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1322   Ветка препроцессора — #if UE_BUILD_DEVELOPMENT
1323     Если (GLeaderComponentsVisible && GAnimationSharingDebugging >= 2)
1325       Перебор — for (const FPerStateData& StateData : PerStateData)
1327         Цикл — for (int32 Index = 0; Index < StateData.InUseComponentFrameBits.Num(); ++Index)
1329           Объявляет — const FString ComponentString = FString::Printf(TEXT("[%s]\n In Use %s - Required %s"), *StateEnum->GetDisplayNameTextByValue(StateData.StateEnumValue).ToString(), StateData.InUseComponentFrameBits[Index] ? TEXT("True") : TEXT("False"), StateData.FollowerTickRequiredFrameBits[Index] ? TEXT("True") : TEXT("False"));
1330           Вызывает DrawDebugString(GetWorld(), StateData.Components[Index]->GetComponentLocation() + FVector(0,0,StateData.Components[Index]->Bounds.BoxExtent.Z), ComponentString, nullptr, FColor::White, 0.016f, false)
1336   Цикл — for (int32 ActorIndex = 0; ActorIndex < RegisteredActors.Num(); ++ActorIndex)
1339     Объявляет — AActor* Actor = RegisteredActors[ActorIndex];
1340     Если (Actor)
1342       Объявляет — const FPerActorData& ActorData = PerActorData[ActorIndex];
1344       Ветка препроцессора — #if UE_BUILD_DEVELOPMENT
1345         Объявляет — const uint8 State = ActorData.CurrentState;
1347         Объявляет — const FColor DebugColor = [&ActorData]() { const uint32 BlendInstanceIndex = ActorData.BlendInstanceIndex; const uint32 DemandInstanceIndex = ActorData.OnDemandInstanceIndex; /** Colors match debug material colors */ if (ActorData.bBlending && BlendInstanceIndex != INDEX_NONE) { return FColor::Blue; } else if (ActorData.bRunningOnDemand && DemandInstanceIndex != INDEX_NONE) { return FColor::Red; } return FColor::Green; }();
1365         Объявляет — const FString StateString = [this, &ActorData, State]() -> FString { /** Check whether or not we are currently blending */ const uint32 BlendInstanceIndex = ActorData.BlendInstanceIndex; if (BlendInstanceIndex != INDEX_NONE && BlendInstances.IsValidIndex(BlendInstanceIndex)) { const float TimeLeft = BlendInstances[BlendInstanceIndex].BlendTime - static_cast<float>(GetWorld()->GetTimeSeconds() - BlendInstances[BlendInstanceIndex].EndTime); return FString::Printf(TEXT("Blending states - %s to %s [%1.3f] (%i)"), *StateEnum->GetDisplayNameTextByValue(BlendInstances[BlendInstanceIndex].StateFrom).ToString(), *StateEnum->GetDisplayNameTextByValue(BlendInstances[BlendInstanceIndex].StateTo).ToString(), TimeLeft, ActorData.BlendInstanceIndex); } /** Check if we are part of an on-demand instance */ const uint32 DemandInstanceIndex = ActorData.OnDemandInstanceIndex; if (DemandInstanceIndex != INDEX_NONE && OnDemandInstances.IsValidIndex(DemandInstanceIndex)) { return FString::Printf(TEXT("On demand state - %s [%i]"), *StateEnum->GetDisplayNameTextByValue(State).ToString(), ActorData.OnDemandInstanceIndex); } /** Otherwise we should just be part of a state */ return FString::Printf(TEXT("State - %s %1.2f"), *StateEnum->GetDisplayNameTextByValue(State).ToString(), ActorData.SignificanceValue); }();
1386         Объявляет — const FString FullStateString = [this, &ActorData, State]() { /** Check whether or not we are currently blending */ const uint32 BlendInstanceIndex = ActorData.BlendInstanceIndex; if (BlendInstanceIndex != INDEX_NONE && BlendInstances.IsValidIndex(BlendInstanceIndex)) { const FBlendInstance& BlendInstance = BlendInstances[BlendInstanceIndex]; uint8 StateFrom = BlendInstance.StateFrom; uint8 StateTo = BlendInstance.StateTo; const float TimeLeft = BlendInstances[BlendInstanceIndex].EndTime - static_cast<float>(GetWorld()->GetTimeSeconds()); return FString::Printf(TEXT("Blending states - %s to %s [%1.3f] (%i)\n  From: %s\n  To: %s"), *StateEnum->GetDisplayNameTextByValue(StateFrom).ToString(), *StateEnum->GetDisplayNameTextByValue(StateTo).ToString(), TimeLeft, ActorData.BlendInstanceIndex, *GetDebugStateString(StateFrom, BlendInstance.FromPermutationIndex, BlendInstance.FromOnDemandInstanceIndex), *GetDebugStateString(StateTo, BlendInstance.ToPermutationIndex, BlendInstance.ToOnDemandInstanceIndex) ); } else { /** Otherwise we should just be part of a state */ return FString::Printf(TEXT("State - %s Sig %1.2f\n  %s"), *StateEnum->GetDisplayNameTextByValue(State).ToString(), ActorData.SignificanceValue, *GetDebugStateString(State, ActorData.PermutationIndex, ActorData.OnDemandInstanceIndex)); } }();
1414         Вызывает DrawDebugString(GetWorld(), FVector(0.f, 0.f, 100.f), (GAnimationSharingDebugging >= 3) ? FullStateString : StateString, Actor, GAnimationSharingDisableDebugMaterials ? FColor::Green : DebugColor, 0.016f, false, GAnimationSharingDebugFontScale)
1417       Если (GAnimationSharingDebugging >= 2)
1419         Объявляет — const FString OnScreenString = FString::Printf(TEXT("%s\n\tState %s [%i]\n\t%s\n\tBlending %i On-Demand %i"), *Actor->GetName(), *StateEnum->GetDisplayNameTextByValue(ActorData.CurrentState).ToString(), ActorData.PermutationIndex, *StateEnum->GetDisplayNameTextByValue(ActorData.PreviousState).ToString(), ActorData.bBlending, ActorData.bRunningOnDemand);
1421         Вызывает GEngine->AddOnScreenDebugMessage(1337, 1, FColor::White, OnScreenString)
1423         Объявляет — USkinnedMeshComponent* LeaderComponent = nullptr;
1424         Если (USkeletalMeshComponent* Component = GetComponent(PerComponentData[ActorData.ComponentIndices[0]]))
1426           Записывает в LeaderComponent значение Component->LeaderPoseComponent.Get()
1428         Ветка препроцессора — #if UE_BUILD_DEVELOPMENT
1429           Если (LeaderComponent != nullptr)
1431             Вызывает DrawDebugLine(GetWorld(), Actor->GetActorLocation(), LeaderComponent->GetComponentLocation(), FColor::Magenta)
```

<a id="sym-136792"></a>

## UAnimSharingInstance::TickDebugInformation::__anonba0e61030a02

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1348 · function

```
UAnimSharingInstance::TickDebugInformation::__anonba0e61030a02()
```

Лямбда AST · строки 1348–1363

```
1347 Захват лямбды — [&ActorData]
1349 Объявляет — const uint32 BlendInstanceIndex = ActorData.BlendInstanceIndex;
1350 Объявляет — const uint32 DemandInstanceIndex = ActorData.OnDemandInstanceIndex;
1353 Если (ActorData.bBlending && BlendInstanceIndex != INDEX_NONE)
1355   Возвращает FColor::Blue
1357 Иначе
1357   Если (ActorData.bRunningOnDemand && DemandInstanceIndex != INDEX_NONE)
1359     Возвращает FColor::Red
1362 Возвращает FColor::Green
```

<a id="sym-136793"></a>

## UAnimSharingInstance::TickDebugInformation::__anonba0e61030b02

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1366 · function

```
FString UAnimSharingInstance::TickDebugInformation::__anonba0e61030b02()
```

Лямбда AST · строки 1366–1384

```
1365 Захват лямбды — [this, &ActorData, State]
1368 Объявляет — const uint32 BlendInstanceIndex = ActorData.BlendInstanceIndex;
1369 Если (BlendInstanceIndex != INDEX_NONE && BlendInstances.IsValidIndex(BlendInstanceIndex))
1371   Объявляет — const float TimeLeft = BlendInstances[BlendInstanceIndex].BlendTime - static_cast<float>(GetWorld()->GetTimeSeconds() - BlendInstances[BlendInstanceIndex].EndTime);
1372   Возвращает FString::Printf(TEXT("Blending states - %s to %s [%1.3f] (%i)"), *StateEnum->GetDisplayNameTextByValue(BlendInstances[BlendInstanceIndex].StateFrom).ToString(), *StateEnum->GetDisplayNameTextByValue(BlendInstances[BlendInstanceIndex].StateTo).ToString(), TimeLeft, ActorData.BlendInstanceIndex)
1376 Объявляет — const uint32 DemandInstanceIndex = ActorData.OnDemandInstanceIndex;
1377 Если (DemandInstanceIndex != INDEX_NONE && OnDemandInstances.IsValidIndex(DemandInstanceIndex))
1379   Возвращает FString::Printf(TEXT("On demand state - %s [%i]"), *StateEnum->GetDisplayNameTextByValue(State).ToString(), ActorData.OnDemandInstanceIndex)
1383 Возвращает FString::Printf(TEXT("State - %s %1.2f"), *StateEnum->GetDisplayNameTextByValue(State).ToString(), ActorData.SignificanceValue)
```

<a id="sym-136794"></a>

## UAnimSharingInstance::TickDebugInformation::__anonba0e61030c02

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1387 · function

```
UAnimSharingInstance::TickDebugInformation::__anonba0e61030c02()
```

Лямбда AST · строки 1387–1411

```
1386 Захват лямбды — [this, &ActorData, State]
1389 Объявляет — const uint32 BlendInstanceIndex = ActorData.BlendInstanceIndex;
1390 Если (BlendInstanceIndex != INDEX_NONE && BlendInstances.IsValidIndex(BlendInstanceIndex))
1392   Объявляет — const FBlendInstance& BlendInstance = BlendInstances[BlendInstanceIndex];
1393   Объявляет — uint8 StateFrom = BlendInstance.StateFrom;
1394   Объявляет — uint8 StateTo = BlendInstance.StateTo;
1395   Объявляет — const float TimeLeft = BlendInstances[BlendInstanceIndex].EndTime - static_cast<float>(GetWorld()->GetTimeSeconds());
1397   Возвращает FString::Printf(TEXT("Blending states - %s to %s [%1.3f] (%i)\n  From: %s\n  To: %s"), *StateEnum->GetDisplayNameTextByValue(StateFrom).ToString(), *StateEnum->GetDisplayNameTextByValue(StateTo).ToString(), TimeLeft, ActorData.BlendInstanceIndex, *GetDebugStateString(StateFrom, BlendInstance.FromPermutationIndex, BlendInstance.FromOnDemandInstanceIndex), *GetDebugStateString(StateTo, BlendInstance.ToPermutationIndex, BlendInstance.ToOnDemandInstanceIndex) )
1405 Иначе
1408   Возвращает FString::Printf(TEXT("State - %s Sig %1.2f\n  %s"), *StateEnum->GetDisplayNameTextByValue(State).ToString(), ActorData.SignificanceValue, *GetDebugStateString(State, ActorData.PermutationIndex, ActorData.OnDemandInstanceIndex))
```

<a id="sym-136795"></a>

## UAnimSharingInstance::TickOnDemandInstances

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1442 · function

```
void UAnimSharingInstance::TickOnDemandInstances()
```

AST · строки 1442–1622

```
1444 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimationSharing_UpdateOnDemands)
1445 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < OnDemandInstances.Num(); ++ InstanceIndex)
1447   Объявляет — FOnDemandInstance& Instance = OnDemandInstances[InstanceIndex];
1448   Вызывает checkf(Instance.bActive, TEXT("Container should be active at this point"))
1451   Вызывает SetComponentUsage(true, Instance.State, Instance.UsedPerStateComponentIndex)
1453   Объявляет — const bool bShouldTick = DoAnyActorsRequireTicking(Instance);
1454   Если (bShouldTick)
1457     Вызывает SetComponentTick(Instance.State, Instance.UsedPerStateComponentIndex)
1461   Если (Instance.EndTime <= WorldTime)
1464     Вызывает SetComponentUsage(false, Instance.State, Instance.UsedPerStateComponentIndex)
1466     Ветка препроцессора — #if LOG_STATES
1467       Вызывает UE_LOGF(LogAnimationSharing, Log, "Finished on demand [%i] %ls", InstanceIndex, *StateEnum->GetDisplayNameTextByValue(Instance.State).ToString())
1469     Объявляет — auto SetActorState = [this, &Instance](uint32 ActorIndex, uint8 NewState) { if (Instance.BlendToPermutationIndex != INDEX_NONE) { SetPermutationFollowerComponent(NewState, ActorIndex, Instance.BlendToPermutationIndex); } else { SetupFollowerComponent(NewState, ActorIndex); // If we are setting up a follower to an on-demand state that is not in use yet it needs to create a new On Demand Instance which will not be kicked-off yet, so do that directly. if (PerStateData[NewState].bIsOnDemand) { const int32 OnDemandInstanceIndex = PerActorData[ActorIndex].OnDemandInstanceIndex; if (OnDemandInstanceIndex != INDEX_NONE) { FOnDemandInstance& NewOnDemandInstance = OnDemandInstances[OnDemandInstanceIndex]; if (!NewOnDemandInstance.bActive) { NewOnDemandInstance.bActive = true; NewOnDemandInstance.StartTime = WorldTime; } } } } // Set actor states PerActorData[ActorIndex].PreviousState = PerActorData[ActorIndex].CurrentState; PerActorData[ActorIndex].CurrentState = NewState; };
1502     Перебор — for (uint32 ActorIndex : Instance.ActorIndices)
1504       Объявляет — const uint8 CurrentState = PerActorData[ActorIndex].CurrentState;
1506       Если (Instance.bReturnToPreviousState)
1511         Объявляет — const uint8 PreviousActorState = PerActorData[ActorIndex].PreviousState;
1512         Вызывает SetActorState(ActorIndex, PreviousActorState)
1513         Ветка препроцессора — #if LOG_STATES
1514           Вызывает UE_LOGF(LogAnimationSharing, Log, "Returning [%i] to %ls", ActorIndex, *StateEnum->GetDisplayNameTextByValue(PreviousActorState).ToString())
1518       Иначе
1518         Если (Instance.ForwardState != (uint8)INDEX_NONE)
1521           Вызывает SetActorState(ActorIndex, Instance.ForwardState)
1522           Ветка препроцессора — #if LOG_STATES
1523             Вызывает UE_LOGF(LogAnimationSharing, Log, "Forwarding [%i] to %ls", ActorIndex, *StateEnum->GetDisplayNameTextByValue(Instance.ForwardState).ToString())
1527         Иначе
1527           Если (CurrentState != Instance.State)
1530             Если (!PerStateData[CurrentState].bIsOnDemand || !Instance.bBlendActive)
1532               Вызывает SetActorState(ActorIndex, CurrentState)
1534               Вызывает UAnimationSharingManager::SetDebugMaterialForActor(this, ActorIndex, 1)
1535               Ветка препроцессора — #if LOG_STATES
1536                 Вызывает UE_LOGF(LogAnimationSharing, Log, "Setting [%i] to %ls", ActorIndex, *StateEnum->GetDisplayNameTextByValue(CurrentState).ToString())
1540           Иначе
1543             Ветка препроцессора — #if LOG_STATES
1544               Вызывает UE_LOGF(LogAnimationSharing, Log, "TODO-ing [%i]", ActorIndex)
1550     Перебор — for (uint32 ActorIndex : Instance.ActorIndices)
1552       Объявляет — const bool bPartOfOtherOnDemand = PerActorData[ActorIndex].OnDemandInstanceIndex != InstanceIndex;
1555       Записывает в PerActorData[ActorIndex].OnDemandInstanceIndex значение INDEX_NONE
1556       Записывает в PerActorData[ActorIndex].bRunningOnDemand значение false
1560     Вызывает RemoveOnDemandInstance(InstanceIndex)
1563     Операция — --InstanceIndex
1565   Иначе
1565     Если (!Instance.bBlendActive && Instance.StartBlendTime <= WorldTime)
1567       Перебор — for (uint32 ActorIndex : Instance.ActorIndices)
1570         Объявляет — const bool bShouldBlend = ScalabilitySettings.UseBlendTransitions.Default && PerActorData[ActorIndex].SignificanceValue >= ScalabilitySettings.BlendSignificanceValue.Default;
1573         Объявляет — const uint8 BlendToState = [this, &Instance, bShouldBlend, ActorIndex]() -> uint8 { if (bShouldBlend) { bool bShouldProcess; const uint32 DeterminedState = DetermineStateForActor(ActorIndex, bShouldProcess); const uint32 CurrentState = PerActorData[ActorIndex].CurrentState != DeterminedState ? DeterminedState : PerActorData[ActorIndex].CurrentState; if (Instance.bReturnToPreviousState) { // Setup blend from on-demand animation into next state animation return PerActorData[ActorIndex].PreviousState; } else if (Instance.ForwardState != (uint8)INDEX_NONE) { // Blend into the forward state return Instance.ForwardState; } else if (PerActorData[ActorIndex].CurrentState != Instance.State) { // Blend to the actor's current state return PerActorData[ActorIndex].CurrentState; } } return INDEX_NONE; }();
1601         Если (BlendToState != (uint8)INDEX_NONE)
1603           Объявляет — const uint32 BlendIndex = SetupBlendFromOnDemand(BlendToState, InstanceIndex, ActorIndex);
1605           Если (BlendIndex != INDEX_NONE)
1608             Записывает в Instance.BlendToPermutationIndex значение BlendInstances[BlendIndex].ToPermutationIndex
1610             Записывает в PerActorData[ActorIndex].BlendInstanceIndex значение BlendIndex
1611             Ветка препроцессора — #if LOG_STATES
1612               Вызывает UE_LOGF(LogAnimationSharing, Log, "Blending [%i] out from %ls to %ls", ActorIndex, *StateEnum->GetDisplayNameTextByValue(Instance.State).ToString(), *StateEnum->GetDisplayNameTextByValue(BlendToState).ToString())
1618         Обновляет Instance.bBlendActive операцией |= с bShouldBlend
```

<a id="sym-136796"></a>

## UAnimSharingInstance::TickOnDemandInstances::__anonba0e61030d02

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1470 · function

```
UAnimSharingInstance::TickOnDemandInstances::__anonba0e61030d02(uint32 ActorIndex, uint8 NewState)
```

Лямбда AST · строки 1470–1498

```
1469 Захват лямбды — [this, &Instance]
1471 Если (Instance.BlendToPermutationIndex != INDEX_NONE)
1473   Вызывает SetPermutationFollowerComponent(NewState, ActorIndex, Instance.BlendToPermutationIndex)
1475 Иначе
1477   Вызывает SetupFollowerComponent(NewState, ActorIndex)
1480   Если (PerStateData[NewState].bIsOnDemand)
1482     Объявляет — const int32 OnDemandInstanceIndex = PerActorData[ActorIndex].OnDemandInstanceIndex;
1483     Если (OnDemandInstanceIndex != INDEX_NONE)
1485       Объявляет — FOnDemandInstance& NewOnDemandInstance = OnDemandInstances[OnDemandInstanceIndex];
1486       Если (!NewOnDemandInstance.bActive)
1488         Записывает в NewOnDemandInstance.bActive значение true
1489         Записывает в NewOnDemandInstance.StartTime значение WorldTime
1496 Записывает в PerActorData[ActorIndex].PreviousState значение PerActorData[ActorIndex].CurrentState
1497 Записывает в PerActorData[ActorIndex].CurrentState значение NewState
```

<a id="sym-136797"></a>

## UAnimSharingInstance::TickOnDemandInstances::__anonba0e61030e02

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1574 · function

```
uint8 UAnimSharingInstance::TickOnDemandInstances::__anonba0e61030e02()
```

Лямбда AST · строки 1574–1598

```
1573 Захват лямбды — [this, &Instance, bShouldBlend, ActorIndex]
1575 Если (bShouldBlend)
1577   Объявляет — bool bShouldProcess;
1578   Объявляет — const uint32 DeterminedState = DetermineStateForActor(ActorIndex, bShouldProcess);
1579   Объявляет — const uint32 CurrentState = PerActorData[ActorIndex].CurrentState != DeterminedState ? DeterminedState : PerActorData[ActorIndex].CurrentState;
1581   Если (Instance.bReturnToPreviousState)
1584     Возвращает PerActorData[ActorIndex].PreviousState
1586   Иначе
1586     Если (Instance.ForwardState != (uint8)INDEX_NONE)
1589       Возвращает Instance.ForwardState
1591     Иначе
1591       Если (PerActorData[ActorIndex].CurrentState != Instance.State)
1594         Возвращает PerActorData[ActorIndex].CurrentState
1597 Возвращает INDEX_NONE
```

<a id="sym-136798"></a>

## UAnimSharingInstance::TickAdditiveInstances

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1624 · function

```
void UAnimSharingInstance::TickAdditiveInstances()
```

AST · строки 1624–1665

```
1626 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimationSharing_UpdateAdditives)
1628 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < AdditiveInstances.Num(); ++InstanceIndex)
1630   Объявляет — FAdditiveInstance& Instance = AdditiveInstances[InstanceIndex];
1631   Вызывает SetComponentUsage(true, Instance.State, Instance.UsedPerStateComponentIndex)
1632   Вызывает SetComponentTick(Instance.State, Instance.UsedPerStateComponentIndex)
1634   Если (Instance.bActive)
1636     Объявляет — const float WorldTimeSeconds = static_cast<float>(GetWorld()->GetTimeSeconds());
1637     Если (WorldTimeSeconds >= Instance.EndTime)
1640       Если (PerActorData.IsValidIndex(Instance.ActorIndex))
1642         Записывает в PerActorData[Instance.ActorIndex].bRunningAdditive значение false
1643         Записывает в PerActorData[Instance.ActorIndex].AdditiveInstanceIndex значение INDEX_NONE
1646         Вызывает SetLeaderComponentForActor(Instance.ActorIndex, Instance.AdditiveAnimationInstance->GetBaseComponent())
1648       Вызывает FreeAdditiveInstance(Instance.State, Instance.AdditiveAnimationInstance)
1649       Вызывает RemoveAdditiveInstance(InstanceIndex)
1650       Операция — --InstanceIndex
1652       Вызывает SetComponentUsage(false, Instance.State, Instance.UsedPerStateComponentIndex)
1655   Иначе
1657     Записывает в Instance.bActive значение true
1658     Вызывает Instance.AdditiveAnimationInstance->Start()
1659     Если (Instance.ActorIndex != INDEX_NONE)
1661       Вызывает SetLeaderComponentForActor(Instance.ActorIndex, Instance.AdditiveAnimationInstance->GetComponent())
```

<a id="sym-136799"></a>

## UAnimSharingInstance::TickActorStates

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1667 · function

```
void UAnimSharingInstance::TickActorStates()
```

AST · строки 1667–1872

```
1669 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimationSharing_TickActorStates)
1671 Цикл — for (int32 ActorIndex = 0; ActorIndex < RegisteredActors.Num(); ++ActorIndex)
1674   Объявляет — const AActor* Actor = RegisteredActors[ActorIndex];
1675   Если (Actor)
1677     Объявляет — FPerActorData& ActorData = PerActorData[ActorIndex];
1678     Вызывает checkf(ActorData.ComponentIndices.Num(), TEXT("Registered Actor without SkeletalMeshComponents"))
1681     Записывает в ActorData.bRequiresTick значение ActorData.SignificanceValue >= ScalabilitySettings.TickSignificanceValue.Default
1682     Перебор — for (int32 ComponentIndex : ActorData.ComponentIndices)
1684       Если (USkeletalMeshComponent* Component = GetComponent(PerComponentData[ComponentIndex]))
1686         Если (Component->GetLastRenderTime() > (WorldTime - 1.f))
1688           Записывает в Component->bRecentlyRendered значение true
1689           Записывает в ActorData.bRequiresTick значение true
1695     Объявляет — uint8& PreviousState = ActorData.CurrentState;
1696     Объявляет — bool bShouldProcess = false;
1697     Объявляет — const uint8 CurrentState = DetermineStateForActor(ActorIndex, bShouldProcess);
1700     Объявляет — const bool bShouldBlend = ScalabilitySettings.UseBlendTransitions.Default && ActorData.SignificanceValue >= ScalabilitySettings.BlendSignificanceValue.Default;
1703     Если (CurrentState != PreviousState)
1706       Объявляет — const bool bShouldNotProcess = ActorData.bRunningOnDemand && !PerStateData[CurrentState].bIsOnDemand;
1708       Объявляет — auto UpdateState = [&ActorData, ActorIndex, CurrentState, PreviousState]() { #if LOG_STATES UE_LOGF(LogAnimationSharing, Log, "Setting %i state to %i previous %i | %i", ActorIndex, CurrentState, PreviousState, ActorData.PermutationIndex); #endif ActorData.PreviousState = PreviousState; ActorData.CurrentState = CurrentState; };
1718       Если (!bShouldProcess || bShouldNotProcess)
1720         Вызывает UpdateState()
1721         Ветка препроцессора — #if LOG_STATES
1722           Вызывает UE_LOGF(LogAnimationSharing, Log, "Changing state to %ls from %ls while running on demand %i (%i)", *StateEnum->GetDisplayNameTextByValue(CurrentState).ToString(), *StateEnum->GetDisplayNameTextByValue(ActorData.PreviousState).ToString(), ActorIndex, ActorData.PermutationIndex)
1726       Иначе
1726         Если (PerStateData[CurrentState].bIsAdditive)
1728           Если (!ActorData.bRunningAdditive)
1730             Объявляет — USkeletalMeshComponent* BaseComponent = nullptr;
1731             Если (ActorData.bBlending)
1734               Если (BlendInstances.IsValidIndex(ActorData.BlendInstanceIndex))
1736                 Записывает в BaseComponent значение BlendInstances[ActorData.BlendInstanceIndex].TransitionBlendInstance->GetComponent()
1740             Иначе
1740               Если (ActorData.bRunningOnDemand)
1743                 Если (OnDemandInstances.IsValidIndex(ActorData.OnDemandInstanceIndex))
1745                   Объявляет — const FOnDemandInstance& RunningOnDemandInstance = OnDemandInstances[ActorData.OnDemandInstanceIndex];
1746                   Записывает в BaseComponent значение PerStateData[RunningOnDemandInstance.State].Components[RunningOnDemandInstance.UsedPerStateComponentIndex]
1750               Иначе
1750                 Если (PerStateData[PreviousState].Components.IsValidIndex(ActorData.PermutationIndex))
1753                   Записывает в BaseComponent значение PerStateData[PreviousState].Components[ActorData.PermutationIndex]
1757             Если (BaseComponent)
1759               Объявляет — const uint32 AdditiveInstanceIndex = SetupAdditiveInstance(CurrentState, BaseComponent);
1760               Если (AdditiveInstanceIndex != INDEX_NONE)
1762                 Записывает в ActorData.bRunningAdditive значение true
1763                 Записывает в ActorData.AdditiveInstanceIndex значение AdditiveInstanceIndex
1764                 Записывает в AdditiveInstances[AdditiveInstanceIndex].ActorIndex значение ActorIndex
1767             Иначе
1769               Вызывает UE_LOGF(LogAnimationSharing, Warning, "Failed to setup additive state %ls for %i. OnDemand %i %i. Blend %i %i. State %i %i", *StateEnum->GetDisplayNameTextByValue(CurrentState).ToString(), ActorIndex, ActorData.bRunningOnDemand, ActorData.OnDemandInstanceIndex, ActorData.bBlending, ActorData.BlendInstanceIndex, PreviousState, ActorData.PermutationIndex)
1774         Иначе
1774           Если (PerStateData[CurrentState].bIsOnDemand)
1777             Объявляет — const bool bSetupInstance = (!ActorData.bRunningOnDemand || (ActorData.bRunningOnDemand && OnDemandInstances[ActorData.OnDemandInstanceIndex].State != CurrentState));
1778             Объявляет — const uint32 OnDemandIndex = bSetupInstance ? SetupOnDemandInstance(CurrentState) : INDEX_NONE;
1780             Если (OnDemandIndex != INDEX_NONE)
1783               Вызывает RemoveFromCurrentBlend(ActorIndex)
1784               Вызывает RemoveFromCurrentOnDemand(ActorIndex)
1786               Объявляет — bool bShouldSwitch = true;
1787               Если (bShouldBlend && !FMath::IsNearlyZero(PerStateData[CurrentState].BlendTime))
1789                 Если (ActorData.bRunningOnDemand)
1792                   Объявляет — const uint32 BlendInstanceIndex = SetupBlendBetweenOnDemands(IntCastChecked<uint8>(ActorData.OnDemandInstanceIndex), OnDemandIndex, ActorIndex);
1793                   Записывает в ActorData.BlendInstanceIndex значение BlendInstanceIndex
1795                 Иначе
1798                   Объявляет — const uint32 BlendInstanceIndex = SetupBlendToOnDemand(PreviousState, OnDemandIndex, ActorIndex);
1799                   Записывает в ActorData.BlendInstanceIndex значение BlendInstanceIndex
1803                 Записывает в bShouldSwitch значение (ActorData.BlendInstanceIndex == INDEX_NONE)
1806               Если (bShouldSwitch)
1809                 Вызывает SwitchBetweenOnDemands(ActorData.OnDemandInstanceIndex, OnDemandIndex, ActorIndex)
1813               Вызывает OnDemandInstances[OnDemandIndex].ActorIndices.Add(ActorIndex)
1815               Записывает в ActorData.OnDemandInstanceIndex значение OnDemandIndex
1816               Записывает в ActorData.bRunningOnDemand значение true
1818               Вызывает UpdateState()
1822           Иначе
1825             Объявляет — bool bShouldSwitch = true;
1826             Если (bShouldBlend)
1828               Объявляет — const uint32 BlendInstanceIndex = SetupBlend(PreviousState, CurrentState, ActorIndex);
1829               Записывает в ActorData.BlendInstanceIndex значение BlendInstanceIndex
1831               Записывает в bShouldSwitch значение (ActorData.BlendInstanceIndex == INDEX_NONE)
1832               Ветка препроцессора — #if LOG_STATES
1833                 Вызывает UE_LOGF(LogAnimationSharing, Log, "Changing state to %ls from %ls with blend %i", *StateEnum->GetDisplayNameTextByValue(CurrentState).ToString(), *StateEnum->GetDisplayNameTextByValue(PreviousState).ToString(), ActorIndex)
1837             Если (bShouldSwitch)
1839               Вызывает SetupFollowerComponent(CurrentState, ActorIndex)
1840               Ветка препроцессора — #if LOG_STATES
1841                 Вызывает UE_LOGF(LogAnimationSharing, Log, "Changing state to %ls from %ls %i", *StateEnum->GetDisplayNameTextByValue(CurrentState).ToString(), *StateEnum->GetDisplayNameTextByValue(PreviousState).ToString(), ActorIndex)
1845             Вызывает UpdateState()
1849     Иначе
1849       Если (!ActorData.bRunningOnDemand && !ActorData.bBlending)
1851         Ветка препроцессора — #if LOG_STATES
1852           Если (!PerStateData[ActorData.CurrentState].Components.IsValidIndex(ActorData.PermutationIndex))
1854             Вызывает UE_LOGF(LogAnimationSharing, Log, "Invalid permutation for actor %i is out of range of %i for state %ls by actor %i", ActorData.PermutationIndex, PerStateData[ActorData.CurrentState].Components.Num(), *StateEnum->GetDisplayNameTextByValue(ActorData.CurrentState).ToString(), ActorIndex)
1856           Иначе
1856             Если (!PerStateData[ActorData.CurrentState].Components[ActorData.PermutationIndex]->IsComponentTickEnabled())
1858               Вызывает UE_LOGF(LogAnimationSharing, Log, "Component not active %i for state %ls by actor %i", ActorData.PermutationIndex, *StateEnum->GetDisplayNameTextByValue(ActorData.CurrentState).ToString(), ActorIndex)
1862         Вызывает SetComponentUsage(true, ActorData.CurrentState, ActorData.PermutationIndex)
1866     Если (ActorData.bRequiresTick)
1868       Вызывает SetComponentTick(ActorData.CurrentState, ActorData.PermutationIndex)
```

<a id="sym-136800"></a>

## UAnimSharingInstance::TickActorStates::__anonba0e61030f02

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1709 · function

```
UAnimSharingInstance::TickActorStates::__anonba0e61030f02()
```

Лямбда AST · строки 1709–1715

```
1708 Захват лямбды — [&ActorData, ActorIndex, CurrentState, PreviousState]
1710 Ветка препроцессора — #if LOG_STATES
1711   Вызывает UE_LOGF(LogAnimationSharing, Log, "Setting %i state to %i previous %i | %i", ActorIndex, CurrentState, PreviousState, ActorData.PermutationIndex)
1713 Записывает в ActorData.PreviousState значение PreviousState
1714 Записывает в ActorData.CurrentState значение CurrentState
```

<a id="sym-136801"></a>

## UAnimSharingInstance::RemoveFromCurrentBlend

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1874 · function

```
void UAnimSharingInstance::RemoveFromCurrentBlend(int32 ActorIndex)
```

AST · строки 1874–1883

```
1876 Если (PerActorData[ActorIndex].bBlending && PerActorData[ActorIndex].BlendInstanceIndex != INDEX_NONE && BlendInstances.IsValidIndex(PerActorData[ActorIndex].BlendInstanceIndex))
1878   Объявляет — FBlendInstance& OldBlendInstance = BlendInstances[PerActorData[ActorIndex].BlendInstanceIndex];
1879   Вызывает SetLeaderComponentForActor(ActorIndex, OldBlendInstance.TransitionBlendInstance->GetToComponent())
1880   Вызывает OldBlendInstance.ActorIndices.Remove(ActorIndex)
1881   Записывает в PerActorData[ActorIndex].BlendInstanceIndex значение INDEX_NONE
```

<a id="sym-136802"></a>

## UAnimSharingInstance::RemoveFromCurrentOnDemand

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1885 · function

```
void UAnimSharingInstance::RemoveFromCurrentOnDemand(int32 ActorIndex)
```

AST · строки 1885–1891

```
1887 Если (PerActorData[ActorIndex].bRunningOnDemand && PerActorData[ActorIndex].OnDemandInstanceIndex != INDEX_NONE && OnDemandInstances.IsValidIndex(PerActorData[ActorIndex].OnDemandInstanceIndex))
1889   Вызывает OnDemandInstances[PerActorData[ActorIndex].OnDemandInstanceIndex].ActorIndices.Remove(ActorIndex)
```

<a id="sym-136803"></a>

## UAnimSharingInstance::TickBlendInstances

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 1893 · function

```
void UAnimSharingInstance::TickBlendInstances()
```

AST · строки 1893–2014

```
1895 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimationSharing_UpdateBlends)
1896 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < BlendInstances.Num(); ++InstanceIndex)
1898   Объявляет — FBlendInstance& Instance = BlendInstances[InstanceIndex];
1899   Вызывает checkf(Instance.bActive, TEXT("Blends should be active at this point"))
1902   Если (Instance.EndTime <= WorldTime)
1904     Ветка препроцессора — #if LOG_STATES
1905       Вызывает UE_LOGF(LogAnimationSharing, Log, "Finished blend %ls from %ls [%i]", *StateEnum->GetDisplayNameTextByValue(Instance.StateTo).ToString(), *StateEnum->GetDisplayNameTextByValue(Instance.StateFrom).ToString(), InstanceIndex)
1909     Объявляет — const bool bToStateIsOnDemand = PerStateData[Instance.StateTo].bIsOnDemand;
1910     Объявляет — const bool bFromStateIsOnDemand = PerStateData[Instance.StateFrom].bIsOnDemand;
1913     Если (bToStateIsOnDemand)
1915       Перебор — for (uint32 ActorIndex : Instance.ActorIndices)
1917         Вызывает SetLeaderComponentForActor(ActorIndex, Instance.TransitionBlendInstance->GetToComponent())
1918         Записывает в PerActorData[ActorIndex].PermutationIndex значение 0
1919         Ветка препроцессора — #if LOG_STATES
1920           Вызывает UE_LOGF(LogAnimationSharing, Log, "Setting %i to on-demand component %i [%i]", ActorIndex, Instance.ToOnDemandInstanceIndex, InstanceIndex)
1923         Перебор — for (uint32 ComponentIndex : PerActorData[ActorIndex].ComponentIndices)
1925           Если (USkeletalMeshComponent* Component = GetComponent(PerComponentData[ComponentIndex]))
1927             Вызывает UAnimationSharingManager::SetDebugMaterial(Component, 0)
1934     Иначе
1934       Если (!bFromStateIsOnDemand)
1936         Перебор — for (uint32 ActorIndex : Instance.ActorIndices)
1938           Если (PerActorData[ActorIndex].CurrentState == Instance.StateTo)
1940             Ветка препроцессора — #if LOG_STATES
1941               Вызывает UE_LOGF(LogAnimationSharing, Log, "Setting %i to state %i | %i [%i]", ActorIndex, Instance.StateTo, Instance.ToPermutationIndex, InstanceIndex)
1943             Вызывает SetPermutationFollowerComponent(Instance.StateTo, ActorIndex, Instance.ToPermutationIndex)
1944             Ветка препроцессора — #if !UE_BUILD_SHIPPING
1945               Перебор — for (uint32 ComponentIndex : PerActorData[ActorIndex].ComponentIndices)
1947                 Если (USkeletalMeshComponent* Component = GetComponent(PerComponentData[ComponentIndex]))
1949                   Вызывает UAnimationSharingManager::SetDebugMaterial(Component, 1)
1959     Вызывает FreeBlendInstance(Instance.TransitionBlendInstance)
1962     Перебор — for (uint32 ActorIndex : Instance.ActorIndices)
1964       Записывает в PerActorData[ActorIndex].BlendInstanceIndex значение INDEX_NONE
1965       Записывает в PerActorData[ActorIndex].bBlending значение false
1969     Вызывает RemoveBlendInstance(InstanceIndex)
1970     Операция — --InstanceIndex
1972   Иначе
1975     Если (!Instance.bBlendStarted)
1977       Перебор — for (uint32 ActorIndex : Instance.ActorIndices)
1979         Вызывает SetLeaderComponentForActor(ActorIndex, Instance.TransitionBlendInstance->GetComponent())
1981         Перебор — for (uint32 ComponentIndex : PerActorData[ActorIndex].ComponentIndices)
1983           Если (USkeletalMeshComponent* Component = GetComponent(PerComponentData[ComponentIndex]))
1985             Вызывает UAnimationSharingManager::SetDebugMaterial(Component, 2)
1990       Записывает в Instance.bBlendStarted значение true
1993     Объявляет — const bool bShouldTick = DoAnyActorsRequireTicking(Instance);
1995     Если (!PerStateData[Instance.StateFrom].bIsOnDemand)
1997       Вызывает SetComponentUsage(true, Instance.StateFrom, Instance.FromPermutationIndex)
1998       Если (bShouldTick)
2000         Вызывает SetComponentTick(Instance.StateFrom, Instance.FromPermutationIndex)
2004     Если (!PerStateData[Instance.StateTo].bIsOnDemand)
2006       Вызывает SetComponentUsage(true, Instance.StateTo, Instance.ToPermutationIndex)
2007       Если (bShouldTick)
2009         Вызывает SetComponentTick(Instance.StateTo, Instance.ToPermutationIndex)
```

<a id="sym-136804"></a>

## UAnimSharingInstance::TickAnimationStates

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2016 · function

```
void UAnimSharingInstance::TickAnimationStates()
```

AST · строки 2016–2061

```
2018 Перебор — for (FPerStateData& StateData : PerStateData)
2020   Цикл — for (int32 Index = 0; Index < StateData.Components.Num(); ++Index)
2022     Объявляет — const bool bPreviousState = StateData.PreviousInUseComponentFrameBits[Index];
2023     Объявляет — const bool bCurrentState = StateData.InUseComponentFrameBits[Index];
2025     Объявляет — const bool bShouldTick = StateData.FollowerTickRequiredFrameBits[Index];
2027     Если (bCurrentState != bPreviousState)
2029       Если (bCurrentState)
2032         Вызывает UAnimationSharingManager::SetDebugMaterial(StateData.Components[Index], 1)
2033         Вызывает StateData.Components[Index]->SetComponentTickEnabled(true)
2035       Иначе
2038         Вызывает UAnimationSharingManager::SetDebugMaterial(StateData.Components[Index], 0)
2039         Вызывает StateData.Components[Index]->SetComponentTickEnabled(false)
2042     Иначе
2042       Если (!bCurrentState && StateData.Components[Index]->IsComponentTickEnabled())
2045         Вызывает UAnimationSharingManager::SetDebugMaterial(StateData.Components[Index], 0)
2046         Вызывает StateData.Components[Index]->SetComponentTickEnabled(false)
2049     Записывает в StateData.Components[Index]->bRecentlyRendered значение bShouldTick
2050     Записывает в StateData.Components[Index]->VisibilityBasedAnimTickOption значение bShouldTick ? EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones : EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered
2054   Записывает в StateData.PreviousInUseComponentFrameBits значение StateData.InUseComponentFrameBits
2055   Вызывает StateData.InUseComponentFrameBits.Init(false, StateData.PreviousInUseComponentFrameBits.Num())
2056   Вызывает StateData.FollowerTickRequiredFrameBits.Init(false, StateData.FollowerTickRequiredFrameBits.Num())
2059   Записывает в StateData.CurrentFrameOnDemandIndex значение INDEX_NONE
```

<a id="sym-136805"></a>

## UAnimSharingInstance::SetComponentUsage

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2063 · function

```
void UAnimSharingInstance::SetComponentUsage(bool bUsage,uint8 StateIndex,uint32 ComponentIndex)
```

AST · строки 2063–2077

```
2066 Ветка препроцессора — #if LOG_STATES
2067   Если (!PerStateData[StateIndex].InUseComponentFrameBits.IsValidIndex(ComponentIndex))
2069     Вызывает UE_LOGF(LogAnimationSharing, Log, "Invalid set component usage %i is out of range of %i for state %ls by component %i", ComponentIndex, PerStateData[StateIndex].Components.Num(), *StateEnum->GetDisplayNameTextByValue(StateIndex).ToString(), ComponentIndex)
2073 Если (PerStateData.IsValidIndex(StateIndex) && PerStateData[StateIndex].InUseComponentFrameBits.IsValidIndex(ComponentIndex))
2075   Записывает в PerStateData[StateIndex].InUseComponentFrameBits[ComponentIndex] значение bUsage
```

<a id="sym-136806"></a>

## UAnimSharingInstance::SetComponentTick

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2079 · function

```
void UAnimSharingInstance::SetComponentTick(uint8 StateIndex,uint32 ComponentIndex)
```

AST · строки 2079–2085

```
2081 Если (PerStateData[StateIndex].FollowerTickRequiredFrameBits.IsValidIndex(ComponentIndex))
2083   Записывает в PerStateData[StateIndex].FollowerTickRequiredFrameBits[ComponentIndex] значение true
```

<a id="sym-136807"></a>

## UAnimSharingInstance::FreeBlendInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2087 · function

```
void UAnimSharingInstance::FreeBlendInstance(FTransitionBlendInstance * Instance)
```

AST · строки 2087–2091

```
2089 Вызывает Instance->Stop()
2090 Вызывает BlendInstanceStack.FreeInstance(Instance)
```

<a id="sym-136808"></a>

## UAnimSharingInstance::FreeAdditiveInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2093 · function

```
void UAnimSharingInstance::FreeAdditiveInstance(uint8 StateIndex,FAdditiveAnimationInstance * Instance)
```

AST · строки 2093–2098

```
2095 Вызывает Instance->Stop()
2097 Вызывает PerStateData[StateIndex].AdditiveInstanceStack.FreeInstance(Instance)
```

<a id="sym-136809"></a>

## UAnimSharingInstance::SetLeaderComponentForActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2100 · function

```
void UAnimSharingInstance::SetLeaderComponentForActor(uint32 ActorIndex,USkeletalMeshComponent * Component)
```

AST · строки 2100–2129

```
2103 Если (Component)
2105   Вызывает Component->SetComponentTickEnabled(true)
2108 Объявляет — const FPerActorData& ActorData = PerActorData[ActorIndex];
2110 Если (ActorData.bRunningAdditive && AdditiveInstances.IsValidIndex(ActorData.AdditiveInstanceIndex) && AdditiveInstances[ActorData.AdditiveInstanceIndex].AdditiveAnimationInstance->GetComponent() != Component)
2112   Ветка препроцессора — #if LOG_STATES
2113     Вызывает UE_LOGF(LogAnimationSharing, Log, "Updating additive instance base component %ls for %i", *StateEnum->GetDisplayNameTextByValue(AdditiveInstances[ActorData.AdditiveInstanceIndex].State).ToString(), ActorIndex)
2116   Записывает в AdditiveInstances[ActorData.AdditiveInstanceIndex].BaseComponent значение Component
2117   Вызывает AdditiveInstances[ActorData.AdditiveInstanceIndex].AdditiveAnimationInstance->UpdateBaseComponent(Component)
2119   Завершает вызов без значения
2122 Перебор — for (uint32 ComponentIndex : ActorData.ComponentIndices)
2124   Если (USkeletalMeshComponent* ActorComponent = GetComponent(PerComponentData[ComponentIndex]))
2126     Вызывает ActorComponent->SetLeaderPoseComponent(Component, true)
```

<a id="sym-136810"></a>

## UAnimSharingInstance::SetupFollowerComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2131 · function

```
void UAnimSharingInstance::SetupFollowerComponent(uint8 CurrentState,uint32 ActorIndex)
```

AST · строки 2131–2163

```
2133 Объявляет — const FPerStateData& StateData = PerStateData[CurrentState];
2135 Если (StateData.Components.Num() == 0)
2137   Вызывает UE_LOGF(LogAnimationSharing, Warning, "No Leader Components available for state %ls, make sure to set up an Animation Sequence/Blueprint ", *StateEnum->GetDisplayNameTextByValue(CurrentState).ToString())
2138   Завершает вызов без значения
2141 Если (!StateData.bIsOnDemand)
2143   Объявляет — const uint32 PermutationIndex = DeterminePermutationIndex(ActorIndex, CurrentState);
2144   Вызывает SetPermutationFollowerComponent(CurrentState, ActorIndex, PermutationIndex)
2146 Иначе
2148   Объявляет — const uint32 OnDemandInstanceIndex = SetupOnDemandInstance(CurrentState);
2150   Если (OnDemandInstanceIndex != INDEX_NONE)
2152     Объявляет — USkeletalMeshComponent* LeaderComponent = StateData.Components[OnDemandInstances[OnDemandInstanceIndex].UsedPerStateComponentIndex];
2153     Вызывает SetLeaderComponentForActor(ActorIndex, LeaderComponent)
2154     Вызывает OnDemandInstances[OnDemandInstanceIndex].ActorIndices.Add(ActorIndex)
2156     Записывает в PerActorData[ActorIndex].OnDemandInstanceIndex значение OnDemandInstanceIndex
2157     Записывает в PerActorData[ActorIndex].bRunningOnDemand значение true
2160     Записывает в PerActorData[ActorIndex].PermutationIndex значение 0
```

<a id="sym-136811"></a>

## UAnimSharingInstance::SetPermutationFollowerComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2165 · function

```
void UAnimSharingInstance::SetPermutationFollowerComponent(uint8 StateIndex,uint32 ActorIndex,uint32 PermutationIndex)
```

AST · строки 2165–2181

```
2167 Объявляет — const FPerStateData& StateData = PerStateData[StateIndex];
2170 Записывает в PermutationIndex значение FMath::Min((uint32)StateData.Components.Num() - 1, PermutationIndex)
2171 Ветка препроцессора — #if LOG_STATES
2172   Если (!StateData.Components.IsValidIndex(PermutationIndex))
2174     Вызывает UE_LOGF(LogAnimationSharing, Log, "Invalid set component usage %i is out of range of %i for state %ls by actor %i", PermutationIndex, StateData.Components.Num(), *StateEnum->GetDisplayNameTextByValue(StateIndex).ToString(), ActorIndex)
2178 Вызывает SetLeaderComponentForActor(ActorIndex, StateData.Components[PermutationIndex])
2179 Записывает в PerActorData[ActorIndex].PermutationIndex значение IntCastChecked<uint8>(PermutationIndex)
2180 Вызывает UAnimationSharingManager::SetDebugMaterial(StateData.Components[PermutationIndex], 1)
```

<a id="sym-136812"></a>

## UAnimSharingInstance::DeterminePermutationIndex

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2183 · function

```
uint32 UAnimSharingInstance::DeterminePermutationIndex(uint32 ActorIndex,uint8 State) const
```

AST · строки 2183–2193

```
2185 Объявляет — const FPerStateData& StateData = PerStateData[State];
2186 Объявляет — const TArray<USkeletalMeshComponent*>& Components = StateData.Components;
2189 Объявляет — const uint32 PermutationIndex = FMath::RandHelper(Components.Num());
2190 Вызывает checkf(Components.IsValidIndex(PermutationIndex), TEXT("Not enough LeaderComponents initialised!"))
2192 Возвращает PermutationIndex
```

<a id="sym-136813"></a>

## UAnimSharingInstance::SetupBlend

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2195 · function

```
uint32 UAnimSharingInstance::SetupBlend(uint8 FromState,uint8 ToState,uint32 ActorIndex)
```

AST · строки 2195–2241

```
2197 Объявляет — const bool bConcurrentBlendsReached = !BlendInstanceStack.InstanceAvailable();
2198 Объявляет — const bool bOnDemand = PerStateData[ToState].bIsOnDemand;
2200 Объявляет — uint32 BlendInstanceIndex = INDEX_NONE;
2201 Если (!bConcurrentBlendsReached)
2203   Записывает в BlendInstanceIndex значение BlendInstances.IndexOfByPredicate([this, FromState, ToState, bOnDemand, ActorIndex](const FBlendInstance& Instance) { return (!Instance.bActive && // The instance should not have started yet Instance.StateFrom == FromState && // It should be blending from the same state Instance.StateTo == ToState && // It should be blending to the same state Instance.bOnDemand == bOnDemand && // It should match whether or not it is an on-demand state QQQ is this needed? Instance.FromPermutationIndex == PerActorData[ActorIndex].PermutationIndex); // It should be blending from the same permutation inside of the state })
2212   Объявляет — FBlendInstance* BlendInstance = BlendInstanceIndex != INDEX_NONE ? &BlendInstances[BlendInstanceIndex] : nullptr;
2214   Если (!BlendInstance)
2216     Записывает в BlendInstance значение &BlendInstances.AddDefaulted_GetRef()
2217     Записывает в BlendInstanceIndex значение BlendInstances.Num() - 1
2218     Записывает в BlendInstance->bActive значение false
2219     Записывает в BlendInstance->FromOnDemandInstanceIndex значение BlendInstance->ToOnDemandInstanceIndex = INDEX_NONE
2220     Записывает в BlendInstance->StateFrom значение FromState
2221     Записывает в BlendInstance->StateTo значение ToState
2222     Записывает в BlendInstance->BlendTime значение CalculateBlendTime( ToState)
2223     Записывает в BlendInstance->bOnDemand значение bOnDemand
2224     Записывает в BlendInstance->EndTime значение static_cast<float>(GetWorld()->GetTimeSeconds()) + BlendInstance->BlendTime
2225     Записывает в BlendInstance->TransitionBlendInstance значение BlendInstanceStack.GetInstance()
2227     Вызывает BlendInstance->TransitionBlendInstance->GetComponent()->SetComponentTickEnabled(true)
2230     Записывает в BlendInstance->FromPermutationIndex значение PerActorData[ActorIndex].PermutationIndex
2231     Записывает в BlendInstance->ToPermutationIndex значение DeterminePermutationIndex( ActorIndex, ToState)
2234   Вызывает checkf(BlendInstance, TEXT("Unable to create blendcontainer"))
2236   Вызывает BlendInstance->ActorIndices.Add(ActorIndex)
2237   Записывает в PerActorData[ActorIndex].bBlending значение true
2240 Возвращает BlendInstanceIndex
```

<a id="sym-136814"></a>

## UAnimSharingInstance::SetupBlend::__anonba0e61031002

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2204 · function

```
UAnimSharingInstance::SetupBlend::__anonba0e61031002(const FBlendInstance& Instance)
```

Лямбда AST · строки 2204–2210

```
2203 Захват лямбды — [this, FromState, ToState, bOnDemand, ActorIndex]
2205 Возвращает (!Instance.bActive && // The instance should not have started yet Instance.StateFrom == FromState && // It should be blending from the same state Instance.StateTo == ToState && // It should be blending to the same state Instance.bOnDemand == bOnDemand && // It should match whether or not it is an on-demand state QQQ is this needed? Instance.FromPermutationIndex == PerActorData[ActorIndex].PermutationIndex)
```

<a id="sym-136815"></a>

## UAnimSharingInstance::SetupBlendFromOnDemand

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2243 · function

```
uint32 UAnimSharingInstance::SetupBlendFromOnDemand(uint8 ToState,uint32 OnDemandInstanceIndex,uint32 ActorIndex)
```

AST · строки 2243–2254

```
2245 Объявляет — const uint8 FromState = OnDemandInstances[OnDemandInstanceIndex].State;
2246 Объявляет — const uint32 BlendInstanceIndex = SetupBlend(FromState, ToState, ActorIndex);
2248 Если (BlendInstanceIndex != INDEX_NONE)
2250   Записывает в BlendInstances[BlendInstanceIndex].FromOnDemandInstanceIndex значение OnDemandInstanceIndex
2253 Возвращает BlendInstanceIndex
```

<a id="sym-136816"></a>

## UAnimSharingInstance::SetupBlendBetweenOnDemands

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2256 · function

```
uint32 UAnimSharingInstance::SetupBlendBetweenOnDemands(uint8 FromOnDemandInstanceIndex,uint32 ToOnDemandInstanceIndex,uint32 ActorIndex)
```

AST · строки 2256–2269

```
2258 Объявляет — const uint8 FromState = OnDemandInstances[FromOnDemandInstanceIndex].State;
2259 Объявляет — const uint8 ToState = OnDemandInstances[ToOnDemandInstanceIndex].State;
2260 Объявляет — const uint32 BlendInstanceIndex = SetupBlend(FromState, ToState, ActorIndex);
2262 Если (BlendInstanceIndex != INDEX_NONE)
2264   Записывает в BlendInstances[BlendInstanceIndex].FromOnDemandInstanceIndex значение FromOnDemandInstanceIndex
2265   Записывает в BlendInstances[BlendInstanceIndex].ToOnDemandInstanceIndex значение ToOnDemandInstanceIndex
2268 Возвращает BlendInstanceIndex
```

<a id="sym-136817"></a>

## UAnimSharingInstance::SetupBlendToOnDemand

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2271 · function

```
uint32 UAnimSharingInstance::SetupBlendToOnDemand(uint8 FromState,uint32 ToOnDemandInstanceIndex,uint32 ActorIndex)
```

AST · строки 2271–2282

```
2273 Объявляет — const uint8 ToState = OnDemandInstances[ToOnDemandInstanceIndex].State;
2274 Объявляет — const uint32 BlendInstanceIndex = SetupBlend(FromState, ToState, ActorIndex);
2276 Если (BlendInstanceIndex != INDEX_NONE)
2278   Записывает в BlendInstances[BlendInstanceIndex].ToOnDemandInstanceIndex значение ToOnDemandInstanceIndex
2281 Возвращает BlendInstanceIndex
```

<a id="sym-136818"></a>

## UAnimSharingInstance::SwitchBetweenOnDemands

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2284 · function

```
void UAnimSharingInstance::SwitchBetweenOnDemands(uint32 FromOnDemandInstanceIndex,uint32 ToOnDemandInstanceIndex,uint32 ActorIndex)
```

AST · строки 2284–2297

```
2287 Если (FromOnDemandInstanceIndex != INDEX_NONE)
2289   Вызывает OnDemandInstances[FromOnDemandInstanceIndex].ActorIndices.Remove(ActorIndex)
2292 Объявляет — const FOnDemandInstance& Instance = OnDemandInstances[ToOnDemandInstanceIndex];
2293 Объявляет — const uint32 ComponentIndex = Instance.UsedPerStateComponentIndex;
2294 Объявляет — const uint32 StateIndex = Instance.State;
2295 Записывает в PerActorData[ActorIndex].PermutationIndex значение 0
2296 Вызывает SetLeaderComponentForActor(ActorIndex, PerStateData[StateIndex].Components[ComponentIndex])
```

<a id="sym-136819"></a>

## UAnimSharingInstance::SetupOnDemandInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2299 · function

```
uint32 UAnimSharingInstance::SetupOnDemandInstance(uint8 StateIndex)
```

AST · строки 2299–2417

```
2301 Объявляет — uint32 InstanceIndex = INDEX_NONE;
2303 Объявляет — FPerStateData& StateData = PerStateData[StateIndex];
2304 Если (StateData.CurrentFrameOnDemandIndex != INDEX_NONE && OnDemandInstances.IsValidIndex(StateData.CurrentFrameOnDemandIndex))
2306   Записывает в InstanceIndex значение StateData.CurrentFrameOnDemandIndex
2308 Иначе
2311   Если (StateData.Components.Num())
2313     Объявляет — auto FindRandomAvailableIndex = [&StateData]() -> uint32 { TBitArray<>& ComponentFrameBits = StateData.InUseComponentFrameBits; TArray<uint32> ZeroBitIndices; ZeroBitIndices.Reserve(ComponentFrameBits.Num()); for (int32 Index = 0; Index < ComponentFrameBits.Num(); ++Index) { if (ComponentFrameBits[Index] == 0) { ZeroBitIndices.Add(Index); } } if (ZeroBitIndices.Num() > 0) { const uint32 RandomIndex = FMath::RandHelper(ZeroBitIndices.Num()); ComponentFrameBits[ZeroBitIndices[RandomIndex]] = 1; return ZeroBitIndices[RandomIndex]; } // No available components this frame. return INDEX_NONE; };
2338     Объявляет — const uint32 AvailableIndex = StateData.bShouldRandomizeOnDemandAnims && StateData.InUseComponentFrameBits.Num() > 1 ? FindRandomAvailableIndex() : StateData.InUseComponentFrameBits.FindAndSetFirstZeroBit();
2340     Если (AvailableIndex != INDEX_NONE)
2342       Объявляет — FOnDemandInstance& Instance = OnDemandInstances.AddDefaulted_GetRef();
2343       Записывает в InstanceIndex значение OnDemandInstances.Num() - 1
2344       Записывает в StateData.CurrentFrameOnDemandIndex значение InstanceIndex
2346       Записывает в Instance.bActive значение 0
2347       Записывает в Instance.bBlendActive значение 0
2348       Записывает в Instance.State значение StateIndex
2349       Записывает в Instance.ForwardState значение StateData.bShouldForwardToState ? StateData.ForwardStateValue : INDEX_NONE
2350       Записывает в Instance.UsedPerStateComponentIndex значение AvailableIndex
2351       Записывает в Instance.bReturnToPreviousState значение StateData.bReturnToPreviousState
2352       Записывает в Instance.StartTime значение 0.f
2353       Записывает в Instance.BlendToPermutationIndex значение INDEX_NONE
2355       Объявляет — const float WorldTimeSeconds = static_cast<float>(GetWorld()->GetTimeSeconds());
2356       Записывает в Instance.EndTime значение WorldTimeSeconds + StateData.AnimationLengths[AvailableIndex]
2357       Записывает в Instance.StartBlendTime значение Instance.EndTime - CalculateBlendTime(StateIndex)
2359       Объявляет — USkeletalMeshComponent* FreeComponent = StateData.Components[AvailableIndex];
2361       Вызывает UAnimationSharingManager::SetDebugMaterial(FreeComponent, 1)
2363       Вызывает FreeComponent->SetComponentTickEnabled(true)
2364       Вызывает FreeComponent->SetPosition(0.f, false)
2365       Вызывает FreeComponent->Play(false)
2366       Ветка препроцессора — #if LOG_STATES
2367         Вызывает UE_LOGF(LogAnimationSharing, Log, "Setup on demand state %ls %i", *StateEnum->GetDisplayNameTextByValue(StateIndex).ToString(), InstanceIndex)
2370     Иначе
2373       Объявляет — const float MaxStartTime = WorldTime - PerStateData[StateIndex].WiggleTime;
2374       Объявляет — float WiggleStartTime = TNumericLimits<float>::Max();
2375       Объявляет — float NonWiggleStartTime = TNumericLimits<float>::Max();
2376       Объявляет — int32 WiggleIndex = INDEX_NONE;
2377       Объявляет — int32 NonWiggleIndex = INDEX_NONE;
2378       Цикл — for (int32 RunningInstanceIndex = 0; RunningInstanceIndex < OnDemandInstances.Num(); ++RunningInstanceIndex)
2380         Объявляет — FOnDemandInstance& Instance = OnDemandInstances[RunningInstanceIndex];
2382         Если (Instance.State == StateIndex)
2384           Если (Instance.StartTime <= MaxStartTime && Instance.StartTime < WiggleStartTime)
2386             Записывает в WiggleStartTime значение Instance.StartTime
2387             Записывает в WiggleIndex значение RunningInstanceIndex
2389           Иначе
2389             Если (Instance.StartTime < NonWiggleStartTime)
2391               Записывает в NonWiggleStartTime значение Instance.StartTime
2392               Записывает в NonWiggleIndex значение RunningInstanceIndex
2398       Если (WiggleIndex != INDEX_NONE)
2400         Записывает в InstanceIndex значение WiggleIndex
2403       Иначе
2403         Если (NonWiggleIndex != INDEX_NONE)
2405           Записывает в InstanceIndex значение NonWiggleIndex
2407         Иначе
2410           Вызывает UE_LOGF(LogAnimationSharing, Warning, "No more on demand components available")
2416 Возвращает InstanceIndex
```

<a id="sym-136820"></a>

## UAnimSharingInstance::SetupOnDemandInstance::__anonba0e61031102

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2314 · function

```
uint32 UAnimSharingInstance::SetupOnDemandInstance::__anonba0e61031102()
```

Лямбда AST · строки 2314–2336

```
2313 Захват лямбды — [&StateData]
2315 Объявляет — TBitArray<>& ComponentFrameBits = StateData.InUseComponentFrameBits;
2316 Объявляет — TArray<uint32> ZeroBitIndices;
2317 Вызывает ZeroBitIndices.Reserve(ComponentFrameBits.Num())
2319 Цикл — for (int32 Index = 0; Index < ComponentFrameBits.Num(); ++Index)
2321   Если (ComponentFrameBits[Index] == 0)
2323     Вызывает ZeroBitIndices.Add(Index)
2327 Если (ZeroBitIndices.Num() > 0)
2329   Объявляет — const uint32 RandomIndex = FMath::RandHelper(ZeroBitIndices.Num());
2330   Записывает в ComponentFrameBits[ZeroBitIndices[RandomIndex]] значение 1
2331   Возвращает ZeroBitIndices[RandomIndex]
2335 Возвращает INDEX_NONE
```

<a id="sym-136821"></a>

## UAnimSharingInstance::SetupAdditiveInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2419 · function

```
uint32 UAnimSharingInstance::SetupAdditiveInstance(uint8 StateIndex,USkeletalMeshComponent * InBaseComponent)
```

AST · строки 2419–2444

```
2421 Объявляет — uint32 InstanceIndex = INDEX_NONE;
2423 Объявляет — FPerStateData& StateData = PerStateData[StateIndex];
2424 Если (StateData.AdditiveInstanceStack.InstanceAvailable())
2426   Объявляет — FAdditiveAnimationInstance* AnimationInstance = StateData.AdditiveInstanceStack.GetInstance();
2427   Объявляет — FAdditiveInstance& Instance = AdditiveInstances.AddDefaulted_GetRef();
2428   Записывает в Instance.bActive значение false
2429   Записывает в Instance.AdditiveAnimationInstance значение AnimationInstance
2430   Записывает в Instance.BaseComponent значение InBaseComponent
2431   Объявляет — const float WorldTimeSeconds = static_cast<float>(GetWorld()->GetTimeSeconds());
2432   Записывает в Instance.EndTime значение WorldTimeSeconds + StateData.AdditiveAnimationSequence->GetPlayLength()
2433   Записывает в Instance.State значение StateIndex
2434   Записывает в Instance.UsedPerStateComponentIndex значение PerStateData[StateIndex].Components.IndexOfByKey(AnimationInstance->GetComponent())
2436   Записывает в InstanceIndex значение AdditiveInstances.Num() - 1
2437   Вызывает AnimationInstance->Setup(Instance.BaseComponent, StateData.AdditiveAnimationSequence)
2439   Вызывает SetComponentUsage(true, Instance.State, Instance.UsedPerStateComponentIndex)
2440   Вызывает SetComponentTick(Instance.State, Instance.UsedPerStateComponentIndex)
2443 Возвращает InstanceIndex
```

<a id="sym-136822"></a>

## UAnimSharingInstance::KickoffInstances

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2446 · function

```
void UAnimSharingInstance::KickoffInstances()
```

AST · строки 2446–2508

```
2448 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimationSharing_KickoffInstances)
2449 Перебор — for (FBlendInstance& BlendInstance : BlendInstances)
2451   Если (!BlendInstance.bActive)
2453     Записывает в BlendInstance.bBlendStarted значение false
2455     Объявляет — FString ActorIndicesString;
2456     Перебор — for (uint32 ActorIndex : BlendInstance.ActorIndices)
2458       Если (ActorIndex != BlendInstance.ActorIndices.Last())
2460         Обновляет ActorIndicesString операцией += с FString::Printf(TEXT("%i, "), ActorIndex)
2462       Иначе
2464         Обновляет ActorIndicesString операцией += с FString::Printf(TEXT("%i"), ActorIndex)
2467     Ветка препроцессора — #if LOG_STATES
2468       Вызывает UE_LOGF(LogAnimationSharing, Log, "Starting blend from %ls to %ls [%ls]", *StateEnum->GetDisplayNameTextByValue(BlendInstance.StateFrom).ToString(), *StateEnum->GetDisplayNameTextByValue(BlendInstance.StateTo).ToString(), *ActorIndicesString)
2472     Записывает в BlendInstance.FromPermutationIndex значение FMath::Min((uint32)PerStateData[BlendInstance.StateFrom].Components.Num() - 1, BlendInstance.FromPermutationIndex)
2473     Записывает в BlendInstance.ToPermutationIndex значение FMath::Min((uint32)PerStateData[BlendInstance.StateTo].Components.Num() - 1, BlendInstance.ToPermutationIndex)
2475     Объявляет — USkeletalMeshComponent* From = PerStateData[BlendInstance.StateFrom].Components[BlendInstance.FromPermutationIndex];
2476     Объявляет — USkeletalMeshComponent* To = PerStateData[BlendInstance.StateTo].Components[BlendInstance.ToPermutationIndex];
2478     Если (PerStateData[BlendInstance.StateTo].bIsOnDemand && (BlendInstance.ToOnDemandInstanceIndex != INDEX_NONE))
2480       Записывает в To значение PerStateData[BlendInstance.StateTo].Components[OnDemandInstances[BlendInstance.ToOnDemandInstanceIndex].UsedPerStateComponentIndex]
2483     Если (PerStateData[BlendInstance.StateFrom].bIsOnDemand && (BlendInstance.FromOnDemandInstanceIndex != INDEX_NONE))
2485       Объявляет — const uint32 UsedComponentIndex = OnDemandInstances[BlendInstance.FromOnDemandInstanceIndex].UsedPerStateComponentIndex;
2486       Записывает в From значение PerStateData[BlendInstance.StateFrom].Components[UsedComponentIndex]
2489     Перебор — for (uint32 ActorIndex : BlendInstance.ActorIndices)
2491       Записывает в PerActorData[ActorIndex].PermutationIndex значение IntCastChecked<uint8>(BlendInstance.ToPermutationIndex)
2492       Записывает в PerActorData[ActorIndex].bBlending значение true
2495     Вызывает BlendInstance.TransitionBlendInstance->Setup(From, To, BlendInstance.BlendTime)
2496     Записывает в BlendInstance.bActive значение true
2500 Перебор — for (FOnDemandInstance& OnDemandInstance : OnDemandInstances)
2502   Если (!OnDemandInstance.bActive)
2504     Записывает в OnDemandInstance.bActive значение true
2505     Записывает в OnDemandInstance.StartTime значение WorldTime
```

<a id="sym-136823"></a>

## UAnimSharingInstance::CalculateBlendTime

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2510 · function

```
float UAnimSharingInstance::CalculateBlendTime(uint8 StateIndex) const
```

AST · строки 2510–2514

```
2512 Вызывает checkf(PerStateData.IsValidIndex(StateIndex), TEXT("Invalid State index"))
2513 Возвращает PerStateData[StateIndex].BlendTime
```

<a id="sym-136824"></a>

## UAnimSharingInstance::RemoveComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2516 · function

```
void UAnimSharingInstance::RemoveComponent(int32 ComponentIndex)
```

AST · строки 2516–2535

```
2518 Если (PerComponentData.Num() > 1 && ComponentIndex != PerComponentData.Num() - 1)
2521   Объявляет — const uint32 SwapIndex = PerComponentData.Num() - 1;
2524   Объявляет — const uint32 SwapActorIndex = PerComponentData[SwapIndex].ActorIndex;
2527   Объявляет — const uint32 ActorDataComponentIndex = PerActorData[SwapActorIndex].ComponentIndices.IndexOfByKey(SwapIndex);
2528   Если (ActorDataComponentIndex != INDEX_NONE)
2530     Записывает в PerActorData[SwapActorIndex].ComponentIndices[ActorDataComponentIndex] значение ComponentIndex
2534 Вызывает PerComponentData.RemoveAtSwap(ComponentIndex, EAllowShrinking::No)
```

<a id="sym-136825"></a>

## UAnimSharingInstance::RemoveBlendInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2537 · function

```
void UAnimSharingInstance::RemoveBlendInstance(int32 InstanceIndex)
```

AST · строки 2537–2554

```
2539 Объявляет — FBlendInstance& Instance = BlendInstances[InstanceIndex];
2542 Объявляет — const uint32 SwapIndex = BlendInstances.Num() - 1;
2543 Если (BlendInstances.Num() > 1 && InstanceIndex != SwapIndex)
2545   Объявляет — FBlendInstance& SwapInstance = BlendInstances[SwapIndex];
2547   Перебор — for (uint32 ActorIndex : SwapInstance.ActorIndices)
2549     Записывает в PerActorData[ActorIndex].BlendInstanceIndex значение InstanceIndex
2553 Вызывает BlendInstances.RemoveAtSwap(InstanceIndex, EAllowShrinking::No)
```

<a id="sym-136826"></a>

## UAnimSharingInstance::RemoveOnDemandInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2556 · function

```
void UAnimSharingInstance::RemoveOnDemandInstance(int32 InstanceIndex)
```

AST · строки 2556–2582

```
2558 Объявляет — const FOnDemandInstance& Instance = OnDemandInstances[InstanceIndex];
2561 Объявляет — const uint32 SwapIndex = OnDemandInstances.Num() - 1;
2562 Если (OnDemandInstances.Num() > 1 && InstanceIndex != SwapIndex)
2564   Объявляет — const FOnDemandInstance& SwapInstance = OnDemandInstances[SwapIndex];
2566   Перебор — for (uint32 ActorIndex : SwapInstance.ActorIndices)
2569     Объявляет — const bool bPartOfOtherOnDemand = PerActorData[ActorIndex].OnDemandInstanceIndex != InstanceIndex;
2571     Объявляет — const bool bShouldUpdateIndex = !bPartOfOtherOnDemand || (PerActorData[ActorIndex].OnDemandInstanceIndex == SwapIndex);
2573     Если (bShouldUpdateIndex)
2575       Записывает в PerActorData[ActorIndex].OnDemandInstanceIndex значение InstanceIndex
2581 Вызывает OnDemandInstances.RemoveAtSwap(InstanceIndex, EAllowShrinking::No)
```

<a id="sym-136827"></a>

## UAnimSharingInstance::RemoveAdditiveInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2584 · function

```
void UAnimSharingInstance::RemoveAdditiveInstance(int32 InstanceIndex)
```

AST · строки 2584–2601

```
2586 Объявляет — FAdditiveInstance& Instance = AdditiveInstances[InstanceIndex];
2589 Объявляет — const uint32 SwapIndex = AdditiveInstances.Num() - 1;
2590 Если (AdditiveInstances.Num() > 1 && InstanceIndex != SwapIndex)
2592   Объявляет — FAdditiveInstance& SwapInstance = AdditiveInstances[SwapIndex];
2594   Если (SwapInstance.ActorIndex != INDEX_NONE)
2596     Записывает в PerActorData[SwapInstance.ActorIndex].AdditiveInstanceIndex значение InstanceIndex
2600 Вызывает AdditiveInstances.RemoveAtSwap(InstanceIndex, EAllowShrinking::No)
```

<a id="sym-136828"></a>

## UAnimationSharingManager::CheckDataForActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2603 · function

```
bool UAnimationSharingManager::CheckDataForActor(AActor * InActor) const
```

AST · строки 2603–2656

```
2605 Объявляет — int32 PerSkeletonDataIdx = INDEX_NONE;
2606 Объявляет — int32 RegisteredActorsIdx = INDEX_NONE;
2608 Цикл — for (int32 SkeletonIndex = 0; SkeletonIndex < PerSkeletonData.Num(); ++SkeletonIndex)
2610   Объявляет — const UAnimSharingInstance* SkeletonData = PerSkeletonData[SkeletonIndex];
2611   Объявляет — const int32 ActorIndex = SkeletonData->RegisteredActors.IndexOfByKey(InActor);
2613   Если (ActorIndex != INDEX_NONE)
2615     Записывает в PerSkeletonDataIdx значение SkeletonIndex
2616     Записывает в RegisteredActorsIdx значение ActorIndex
2617     Выходит из ближайшего цикла или switch — break;
2621 Если (PerSkeletonDataIdx == INDEX_NONE)
2623   Вызывает UE_LOGF(LogAnimationSharing, Warning, "CheckActorData Failed! Reason: Actor %ls is not registered. PerSkeletonData Num: %d", *GetNameSafe(InActor), PerSkeletonData.Num())
2625   Возвращает false
2628 Объявляет — const UAnimSharingInstance* SkeletonData = PerSkeletonData[PerSkeletonDataIdx];
2629 Если (!SkeletonData->PerActorData.IsValidIndex(RegisteredActorsIdx))
2631   Вызывает UE_LOGF(LogAnimationSharing, Warning, "CheckActorData Failed! Reason: ActorIndex '%d' for '%ls' is not a valid index in PerActorData. SkeletonDataIdx: %d", RegisteredActorsIdx, *GetNameSafe(InActor), PerSkeletonDataIdx)
2633   Возвращает false
2636 Объявляет — const FPerActorData& ActorData = SkeletonData->PerActorData[RegisteredActorsIdx];
2637 Если (ActorData.ComponentIndices.Num() == 0)
2639   Вызывает UE_LOGF(LogAnimationSharing, Warning, "CheckActorData Failed! Reason: ComponentIndices for '%ls' is empty. SkeletonDataIdx: %d ActorDataIdx: %d", *GetNameSafe(InActor), PerSkeletonDataIdx, RegisteredActorsIdx)
2641   Возвращает false
2644 Перебор — for (int32 ComponentIndex : ActorData.ComponentIndices)
2646   Если (!SkeletonData->PerComponentData.IsValidIndex(ComponentIndex))
2648     Вызывает UE_LOGF(LogAnimationSharing, Warning, "CheckActorData Failed! Reason: ComponentIndex '%d' for '%ls' is not a valid index in PerComponentData. PerComponentData.Num: %d", ComponentIndex, *GetNameSafe(InActor), SkeletonData->PerComponentData.Num())
2651     Возвращает false
2655 Возвращает true
```

<a id="sym-136829"></a>

## UAnimationSharingManager::LogData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2658 · function

```
void UAnimationSharingManager::LogData() const
```

AST · строки 2658–2692

```
2660 Вызывает UE_LOGF(LogAnimationSharing, Log, "PerSkeletonData Num: %d", PerSkeletonData.Num())
2661 Цикл — for (int32 SkeletonIndex = 0; SkeletonIndex < PerSkeletonData.Num(); ++SkeletonIndex)
2663   Если (const UAnimSharingInstance* SkeletonData = PerSkeletonData[SkeletonIndex])
2665     Вызывает UE_LOGF(LogAnimationSharing, Log, "\t RegisteredActors Num: %d", SkeletonData->RegisteredActors.Num())
2666     Цикл — for (int32 Idx = 0; Idx < SkeletonData->RegisteredActors.Num(); Idx++)
2668       Вызывает UE_LOGF(LogAnimationSharing, Log, "\t\t Idx: %d Actor: %ls", Idx, *GetNameSafe(SkeletonData->RegisteredActors[Idx]))
2671     Вызывает UE_LOGF(LogAnimationSharing, Log, "\t PerActorData Num: %d", SkeletonData->PerActorData.Num())
2672     Цикл — for (int32 Idx = 0; Idx < SkeletonData->PerActorData.Num(); Idx++)
2674       Объявляет — const FPerActorData& ActorData = SkeletonData->PerActorData[Idx];
2675       Объявляет — const FString ComponentIndicesStr = FString::JoinBy(ActorData.ComponentIndices, TEXT(", "), [](uint32 Item) { return FString::FromInt(Item); });
2677       Вызывает UE_LOGF(LogAnimationSharing, Log, "\t\t Idx: %d CurrState: %d PrevState: %d PermutationIdx: %d ComponentIndices: %ls", Idx, ActorData.CurrentState, ActorData.PreviousState, ActorData.PermutationIndex, *ComponentIndicesStr)
2681     Вызывает UE_LOGF(LogAnimationSharing, Log, "\t PerComponentData Num: %d", SkeletonData->PerComponentData.Num())
2682     Цикл — for (int32 Idx = 0; Idx < SkeletonData->PerComponentData.Num(); Idx++)
2684       Объявляет — const FPerComponentData& PerComponentData = SkeletonData->PerComponentData[Idx];
2685       Объявляет — const USkeletalMeshComponent* SkelMeshComp = PerComponentData.WeakComponent.Get();
2687       Вызывает UE_LOGF(LogAnimationSharing, Log, "\t\t Idx: %d Comp: %ls CompOwner: %ls ActorIndex: %d", Idx, *GetNameSafe(SkelMeshComp), *GetNameSafe(SkelMeshComp ? SkelMeshComp->GetOwner() : nullptr), PerComponentData.ActorIndex)
```

<a id="sym-136830"></a>

## UAnimationSharingManager::LogData::__anonba0e61031202

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingManager.cpp, строка 2675 · function

```
UAnimationSharingManager::LogData::__anonba0e61031202(uint32 Item)
```

Лямбда AST · строки 2675–2675

```
2675 Захват лямбды — []
2675 Возвращает FString::FromInt(Item)
```

<a id="sym-136831"></a>

## IMPLEMENT_MODULE

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FAnimSharingModule,AnimationSharing)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-136832"></a>

## FAnimSharingModule::StartupModule

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingModule.cpp, строка 13 · function

```
void FAnimSharingModule::StartupModule()
```

Передаёт управление FWorldDelegates::OnPostWorldCleanup.AddStatic с аргументами &FAnimSharingModule::OnWorldCleanup. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FWorldDelegates::OnPostWorldCleanup.AddStatic(&FAnimSharingModule::OnWorldCleanup)
```

<a id="sym-136833"></a>

## FAnimSharingModule::AddReferencedObjects

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingModule.cpp, строка 18 · function

```
void FAnimSharingModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 18–31

```
20 Перебор — for (auto& WorldAnimSharingManagerPair : WorldAnimSharingManagers)
22   Вызывает Collector.AddReferencedObject(WorldAnimSharingManagerPair.Value, WorldAnimSharingManagerPair.Key)
25 Ветка препроцессора — #if DEBUG_MATERIALS
26   Перебор — for (auto& Material : UAnimationSharingManager::DebugMaterials)
28     Вызывает Collector.AddReferencedObject(Material)
```

<a id="sym-136834"></a>

## FAnimSharingModule::CreateAnimationSharingManager

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingModule.cpp, строка 33 · function

```
bool FAnimSharingModule::CreateAnimationSharingManager(UWorld * InWorld,const UAnimationSharingSetup * Setup)
```

AST · строки 33–42

```
35 Возвращает CreateAnimationSharingManager(InWorld, [Setup] (UWorld* InWorld) { UAnimationSharingManager* Manager = NewObject<UAnimationSharingManager>(InWorld); Manager->Initialise(Setup); return Manager; } )
```

<a id="sym-136835"></a>

## FAnimSharingModule::CreateAnimationSharingManager::__anon57f91b0e0102

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingModule.cpp, строка 36 · function

```
FAnimSharingModule::CreateAnimationSharingManager::__anon57f91b0e0102(UWorld* InWorld)
```

Лямбда AST · строки 36–40

```
35 Захват лямбды — [Setup]
37 Объявляет — UAnimationSharingManager* Manager = NewObject<UAnimationSharingManager>(InWorld);
38 Вызывает Manager->Initialise(Setup)
39 Возвращает Manager
```

<a id="sym-136836"></a>

## FAnimSharingModule::CreateAnimationSharingManager

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingModule.cpp, строка 44 · function

```
bool FAnimSharingModule::CreateAnimationSharingManager(UWorld * InWorld,FCreateAnimationSharingManagerFunc CreateAnimationSharingManagerFunc)
```

AST · строки 44–57

```
46 Если (InWorld && InWorld->IsGameWorld() && CreateAnimationSharingManagerFunc && UAnimationSharingManager::AnimationSharingEnabled() && !WorldAnimSharingManagers.Contains(InWorld))
48   Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Initializing Animation Sharing"))
49   Объявляет — UAnimationSharingManager* Manager = CreateAnimationSharingManagerFunc(InWorld);
50   Вызывает WorldAnimSharingManagers.Add(InWorld, Manager)
51   Вызывает OnAnimationSharingManagerCreated.Broadcast(Manager, InWorld)
53   Возвращает true
56 Возвращает false
```

<a id="sym-136837"></a>

## FAnimSharingModule::OnWorldCleanup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingModule.cpp, строка 59 · function

```
void FAnimSharingModule::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

Передаёт управление WorldAnimSharingManagers.Remove с аргументами World. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает WorldAnimSharingManagers.Remove(World)
```

<a id="sym-136838"></a>

## UAnimationSharingSetup::UAnimationSharingSetup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/AnimationSharingSetup.cpp, строка 7 · function

```
UAnimationSharingSetup::UAnimationSharingSetup(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-136839"></a>

## FTransitionBlendInstance::FTransitionBlendInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/TransitionBlendInstance.cpp, строка 7 · function

```
FTransitionBlendInstance::FTransitionBlendInstance()
```

AST · строки 7–7

```
7 Инициализирует — : SkeletalMeshComponent(nullptr), TransitionInstance(nullptr), FromComponent(nullptr), ToComponent(nullptr), BlendTime(0.f), bBlendState(false)
7 Пустое тело функции.
```

<a id="sym-136840"></a>

## FTransitionBlendInstance::Initialise

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/TransitionBlendInstance.cpp, строка 9 · function

```
void FTransitionBlendInstance::Initialise(USkeletalMeshComponent * InSkeletalMeshComponent,UClass * InAnimationBPClass)
```

AST · строки 9–25

```
11 Если (InSkeletalMeshComponent)
13   Записывает в SkeletalMeshComponent значение InSkeletalMeshComponent
14   Если (InAnimationBPClass)
16     Вызывает SkeletalMeshComponent->SetAnimInstanceClass(InAnimationBPClass)
17     Записывает в TransitionInstance значение Cast<UAnimSharingTransitionInstance>(SkeletalMeshComponent->GetAnimInstance())
20   Вызывает SkeletalMeshComponent->SetComponentTickEnabled(false)
22   Вызывает SkeletalMeshComponent->SetForcedLOD(1)
23   Записывает в SkeletalMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
```

<a id="sym-136841"></a>

## FTransitionBlendInstance::Setup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/TransitionBlendInstance.cpp, строка 27 · function

```
void FTransitionBlendInstance::Setup(USkeletalMeshComponent * InFromComponent,USkeletalMeshComponent * InToComponent,float InBlendTime)
```

AST · строки 27–51

```
29 Вызывает UAnimationSharingManager::SetDebugMaterial(SkeletalMeshComponent, 1)
30 Вызывает SkeletalMeshComponent->SetComponentTickEnabled(true)
31 Записывает в BlendTime значение InBlendTime
32 Если (TransitionInstance)
34   Если (TransitionInstance->bBlendBool)
36     Записывает в TransitionInstance->FromComponent значение FromComponent = InFromComponent
37     Записывает в TransitionInstance->ToComponent значение ToComponent = InToComponent
39   Иначе
41     Записывает в TransitionInstance->FromComponent значение FromComponent = InToComponent
42     Записывает в TransitionInstance->ToComponent значение ToComponent = InFromComponent
45   Записывает в TransitionInstance->BlendTime значение InBlendTime
46   Записывает в TransitionInstance->bBlendBool значение bBlendState = !TransitionInstance->bBlendBool
48   Вызывает SkeletalMeshComponent->AddTickPrerequisiteComponent(FromComponent)
49   Вызывает SkeletalMeshComponent->AddTickPrerequisiteComponent(ToComponent)
```

<a id="sym-136842"></a>

## FTransitionBlendInstance::Stop

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/TransitionBlendInstance.cpp, строка 53 · function

```
void FTransitionBlendInstance::Stop()
```

AST · строки 53–62

```
55 Если (TransitionInstance)
57   Вызывает UAnimationSharingManager::SetDebugMaterial(SkeletalMeshComponent, 0)
58   Вызывает SkeletalMeshComponent->SetComponentTickEnabled(false)
59   Вызывает SkeletalMeshComponent->RemoveTickPrerequisiteComponent(FromComponent)
60   Вызывает SkeletalMeshComponent->RemoveTickPrerequisiteComponent(ToComponent)
```

<a id="sym-136843"></a>

## FTransitionBlendInstance::GetComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/TransitionBlendInstance.cpp, строка 64 · function

```
USkeletalMeshComponent * FTransitionBlendInstance::GetComponent() const
```

AST · строки 64–67

```
66 Возвращает SkeletalMeshComponent
```

<a id="sym-136844"></a>

## FTransitionBlendInstance::GetToComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/TransitionBlendInstance.cpp, строка 69 · function

```
USkeletalMeshComponent * FTransitionBlendInstance::GetToComponent() const
```

AST · строки 69–72

```
71 Возвращает bBlendState == false ? ToComponent : FromComponent
```

<a id="sym-136845"></a>

## FTransitionBlendInstance::GetFromComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Private/TransitionBlendInstance.cpp, строка 74 · function

```
USkeletalMeshComponent * FTransitionBlendInstance::GetFromComponent() const
```

AST · строки 74–77

```
76 Возвращает bBlendState == false ? FromComponent : ToComponent
```

<a id="sym-136846"></a>

## FAdditiveAnimationInstance::FAdditiveAnimationInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AdditiveAnimationInstance.h, строка 17 · prototype

```
UE_API FAdditiveAnimationInstance::FAdditiveAnimationInstance()
```

[Разбор связанной реализации](symbols-0137.md#sym-136726)

<a id="sym-136847"></a>

## FAdditiveAnimationInstance::Initialise

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AdditiveAnimationInstance.h, строка 19 · prototype

```
UE_API void FAdditiveAnimationInstance::Initialise(USkeletalMeshComponent * InSkeletalMeshComponent,UClass * InAnimationBP)
```

[Разбор связанной реализации](symbols-0137.md#sym-136727)

<a id="sym-136848"></a>

## FAdditiveAnimationInstance::Setup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AdditiveAnimationInstance.h, строка 20 · prototype

```
UE_API void FAdditiveAnimationInstance::Setup(USkeletalMeshComponent * InBaseComponent,UAnimSequence * InAnimSequence)
```

[Разбор связанной реализации](symbols-0137.md#sym-136728)

<a id="sym-136849"></a>

## FAdditiveAnimationInstance::UpdateBaseComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AdditiveAnimationInstance.h, строка 21 · prototype

```
UE_API void FAdditiveAnimationInstance::UpdateBaseComponent(USkeletalMeshComponent * InBaseComponent)
```

[Разбор связанной реализации](symbols-0137.md#sym-136729)

<a id="sym-136850"></a>

## FAdditiveAnimationInstance::Stop

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AdditiveAnimationInstance.h, строка 22 · prototype

```
UE_API void FAdditiveAnimationInstance::Stop()
```

[Разбор связанной реализации](symbols-0137.md#sym-136730)

<a id="sym-136851"></a>

## FAdditiveAnimationInstance::Start

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AdditiveAnimationInstance.h, строка 23 · prototype

```
UE_API void FAdditiveAnimationInstance::Start()
```

[Разбор связанной реализации](symbols-0137.md#sym-136731)

<a id="sym-136852"></a>

## FAdditiveAnimationInstance::GetComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AdditiveAnimationInstance.h, строка 25 · prototype

```
UE_API USkeletalMeshComponent * FAdditiveAnimationInstance::GetComponent() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136733)

<a id="sym-136853"></a>

## FAdditiveAnimationInstance::GetBaseComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AdditiveAnimationInstance.h, строка 26 · prototype

```
UE_API USkeletalMeshComponent * FAdditiveAnimationInstance::GetBaseComponent() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136732)

<a id="sym-136854"></a>

## UAnimSharingStateInstance::GetInstancedActors

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingInstances.h, строка 33 · prototype

```
UE_API void UAnimSharingStateInstance::GetInstancedActors(TArray<class AActor * > & Actors)
```

[Разбор связанной реализации](symbols-0137.md#sym-136735)

<a id="sym-136855"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimationSharing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-136856"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FUpdateActorHandle,int32)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FUpdateActorHandle,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-136857"></a>

## FInstanceStack::~FInstanceStack

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 124 · function

```
FInstanceStack::~FInstanceStack()
```

AST · строки 124–137

```
126 Перебор — for (InstanceType* Instance : AvailableInstances)
128   Операция — delete Instance
130 Вызывает AvailableInstances.Empty()
132 Перебор — for (InstanceType* Instance : InUseInstances)
134   Операция — delete Instance
136 Вызывает InUseInstances.Empty()
```

<a id="sym-136858"></a>

## FInstanceStack::InstanceAvailable

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 141 · function

```
bool FInstanceStack::InstanceAvailable() const
```

AST · строки 141–144

```
143 Возвращает AvailableInstances.Num() != 0
```

<a id="sym-136859"></a>

## FInstanceStack::GetInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 147 · function

```
InstanceType * FInstanceStack::GetInstance()
```

AST · строки 147–157

```
149 Объявляет — InstanceType* Instance = nullptr;
150 Если (AvailableInstances.Num())
152   Записывает в Instance значение AvailableInstances.Pop(EAllowShrinking::No)
153   Вызывает InUseInstances.Add(Instance)
156 Возвращает Instance
```

<a id="sym-136860"></a>

## FInstanceStack::FreeInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 160 · function

```
void FInstanceStack::FreeInstance(InstanceType * Instance)
```

AST · строки 160–164

```
162 Вызывает AvailableInstances.Add(Instance)
163 Вызывает InUseInstances.RemoveSwap(Instance)
```

<a id="sym-136861"></a>

## FInstanceStack::AddInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 167 · function

```
void FInstanceStack::AddInstance(InstanceType * Instance)
```

Передаёт управление AvailableInstances.Add с аргументами Instance. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает AvailableInstances.Add(Instance)
```

<a id="sym-136862"></a>

## FPerStateData::FPerStateData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 179 · function

```
FPerStateData::FPerStateData()
```

AST · строки 179–179

```
179 Инициализирует — : bIsOnDemand(false), bIsAdditive(false), bShouldRandomizeOnDemandAnims(false), BlendTime(0.f), CurrentFrameOnDemandIndex(INDEX_NONE), StateEnumValue(INDEX_NONE), AdditiveAnimationSequence(nullptr)
179 Пустое тело функции.
```

<a id="sym-136863"></a>

## UAnimSharingInstance::BeginDestroy

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 286 · prototype

```
UE_API void UAnimSharingInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-0137.md#sym-136782)

Комментарий исходника

```
Begin UObject overrides
```

<a id="sym-136864"></a>

## UAnimSharingInstance::UnregisterAllActors

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 290 · prototype

```
UE_API void UAnimSharingInstance::UnregisterAllActors()
```

[Разбор связанной реализации](symbols-0137.md#sym-136783)

Комментарий исходника

```
unregister all actors associated with this sharing instance
```

<a id="sym-136865"></a>

## UAnimSharingInstance::DetermineStateForActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 293 · prototype

```
UE_API uint8 UAnimSharingInstance::DetermineStateForActor(uint32 ActorIndex,bool & bShouldProcess)
```

[Разбор связанной реализации](symbols-0137.md#sym-136784)

Комментарий исходника

```
This uses the StateProcessor to determine the state index the actor is currently in
```

<a id="sym-136866"></a>

## UAnimSharingInstance::Setup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 296 · prototype

```
UE_API bool UAnimSharingInstance::Setup(UAnimationSharingManager * AnimationSharingManager,const FPerSkeletonAnimationSharingSetup & SkeletonSetup,const FAnimationSharingScalability * InScalabilitySettings,uint32 InSkeletonID)
```

[Разбор связанной реализации](symbols-0137.md#sym-136785)

Комментарий исходника

```
Initial set up of all animation sharing data and states
```

<a id="sym-136867"></a>

## UAnimSharingInstance::SetupState

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 299 · prototype

```
UE_API void UAnimSharingInstance::SetupState(FPerStateData & StateData,const FAnimationStateEntry & StateEntry,USkeletalMesh * SkeletalMesh,const FPerSkeletonAnimationSharingSetup & SkeletonSetup,uint32 InSkeletonID)
```

[Разбор связанной реализации](symbols-0137.md#sym-136787)

Комментарий исходника

```
Populates data for a state setup
```

<a id="sym-136868"></a>

## UAnimSharingInstance::SetupBlend

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 303 · prototype

```
UE_API uint32 UAnimSharingInstance::SetupBlend(uint8 FromState,uint8 ToState,uint32 ActorIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136813)

Комментарий исходника

```
Retrieves a blend instance, this could either mean reusing an already in progress one or a brand new one (if available according to scalability settings)
returns whether or not the setup was successful
```

<a id="sym-136869"></a>

## UAnimSharingInstance::SetupBlendFromOnDemand

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 306 · prototype

```
UE_API uint32 UAnimSharingInstance::SetupBlendFromOnDemand(uint8 ToState,uint32 OnDemandInstanceIndex,uint32 ActorIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136815)

Комментарий исходника

```
Retrieves a blend instance, and sets up a blend from a currently running On-Demand instance to ToState
```

<a id="sym-136870"></a>

## UAnimSharingInstance::SetupBlendBetweenOnDemands

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 309 · prototype

```
UE_API uint32 UAnimSharingInstance::SetupBlendBetweenOnDemands(uint8 FromOnDemandInstanceIndex,uint32 ToOnDemandInstanceIndex,uint32 ActorIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136816)

Комментарий исходника

```
Retrieves a blend instance, and sets up a blend between a currently running On-Demand instance and another one which was started this frame
```

<a id="sym-136871"></a>

## UAnimSharingInstance::SetupBlendToOnDemand

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 312 · prototype

```
UE_API uint32 UAnimSharingInstance::SetupBlendToOnDemand(uint8 FromState,uint32 ToOnDemandInstanceIndex,uint32 ActorIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136817)

Комментарий исходника

```
Retrieves a blend instance, and setups up a blend to an On-Demand instance from a regular animation state
```

<a id="sym-136872"></a>

## UAnimSharingInstance::SwitchBetweenOnDemands

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 315 · prototype

```
UE_API void UAnimSharingInstance::SwitchBetweenOnDemands(uint32 FromOnDemandInstanceIndex,uint32 ToOnDemandInstanceIndex,uint32 ActorIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136818)

Комментарий исходника

```
Switches between on-demand instances directly, without blending
```

<a id="sym-136873"></a>

## UAnimSharingInstance::SetupOnDemandInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 319 · prototype

```
UE_API uint32 UAnimSharingInstance::SetupOnDemandInstance(uint8 StateIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136819)

Комментарий исходника

```
Retrieves a blend instance, this could either mean reusing an already in progress one or a brand new one (if available according to scalability settings)
returns an index into OnDemandInstances array or INDEX_NONE if unable to setup an instance
```

<a id="sym-136874"></a>

## UAnimSharingInstance::SetupAdditiveInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 323 · function

```
uint32 UAnimSharingInstance::SetupAdditiveInstance(uint8 StateIndex,uint8 FromState,uint8 StateComponentIndex)
```

AST · строки 323–323

```
323 Возвращает INDEX_NONE
```

<a id="sym-136875"></a>

## UAnimSharingInstance::SetupAdditiveInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 324 · prototype

```
UE_API uint32 UAnimSharingInstance::SetupAdditiveInstance(uint8 StateIndex,USkeletalMeshComponent * InBaseComponent)
```

[Разбор связанной реализации](symbols-0137.md#sym-136821)

<a id="sym-136876"></a>

## UAnimSharingInstance::CalculateBlendTime

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 327 · prototype

```
UE_API float UAnimSharingInstance::CalculateBlendTime(uint8 StateIndex) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136823)

Комментарий исходника

```
Retrieves the blend-time for this specific state
```

<a id="sym-136877"></a>

## UAnimSharingInstance::KickoffInstances

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 330 · prototype

```
UE_API void UAnimSharingInstance::KickoffInstances()
```

[Разбор связанной реализации](symbols-0137.md#sym-136822)

Комментарий исходника

```
Kicks off the blend and on-demand instances at the end of the current frame tick, this sets up the blend instance with the correct components to blend between
```

<a id="sym-136878"></a>

## UAnimSharingInstance::TickBlendInstances

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 333 · prototype

```
UE_API void UAnimSharingInstance::TickBlendInstances()
```

[Разбор связанной реализации](symbols-0137.md#sym-136803)

Комментарий исходника

```
Ticks all currently running blend instances, checks whether or not the blend is finished and forwards the actor/components to the correct animation state
```

<a id="sym-136879"></a>

## UAnimSharingInstance::TickOnDemandInstances

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 336 · prototype

```
UE_API void UAnimSharingInstance::TickOnDemandInstances()
```

[Разбор связанной реализации](symbols-0137.md#sym-136795)

Комментарий исходника

```
Ticks all currently running on-demand instances, this checks whether or not the animation has finished or if we have to start blending out of the state already
```

<a id="sym-136880"></a>

## UAnimSharingInstance::DoAnyActorsRequireTicking

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 339 · function

```
bool UAnimSharingInstance::DoAnyActorsRequireTicking(const InstanceType & Instance)
```

AST · строки 339–352

```
341 Объявляет — bool bShouldTick = false;
342 Перебор — for (uint32 ActorIndex : Instance.ActorIndices)
344   Если (PerActorData[ActorIndex].bRequiresTick)
346     Записывает в bShouldTick значение true
347     Выходит из ближайшего цикла или switch — break;
351 Возвращает bShouldTick
```

<a id="sym-136881"></a>

## UAnimSharingInstance::TickAdditiveInstances

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 355 · prototype

```
UE_API void UAnimSharingInstance::TickAdditiveInstances()
```

[Разбор связанной реализации](symbols-0137.md#sym-136798)

Комментарий исходника

```
Ticks all currently running additive animation instances, this checks whether or not it has finished yet and sets the base-component as the leader component when it has
```

<a id="sym-136882"></a>

## UAnimSharingInstance::TickActorStates

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 358 · prototype

```
UE_API void UAnimSharingInstance::TickActorStates()
```

[Разбор связанной реализации](symbols-0137.md#sym-136799)

Комментарий исходника

```
Ticks all Actor Data entries and determines their current state, if changed since last tick it will alter their animation accordingly
```

<a id="sym-136883"></a>

## UAnimSharingInstance::TickDebugInformation

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 361 · prototype

```
UE_API void UAnimSharingInstance::TickDebugInformation()
```

[Разбор связанной реализации](symbols-0137.md#sym-136791)

Комментарий исходника

```
Ticks various types of debugging data / drawing (not active in shipping build)
```

<a id="sym-136884"></a>

## UAnimSharingInstance::TickAnimationStates

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 364 · prototype

```
UE_API void UAnimSharingInstance::TickAnimationStates()
```

[Разбор связанной реализации](symbols-0137.md#sym-136804)

Комментарий исходника

```
Ticks all unique animation states, this checks which components are currently used and turns of those which currently don't have any followerss
```

<a id="sym-136885"></a>

## UAnimSharingInstance::RemoveBlendInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 367 · prototype

```
UE_API void UAnimSharingInstance::RemoveBlendInstance(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136825)

Комментарий исходника

```
Removal functions which also make sure that indices of other data-structres are correctly remapped
```

<a id="sym-136886"></a>

## UAnimSharingInstance::RemoveOnDemandInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 368 · prototype

```
UE_API void UAnimSharingInstance::RemoveOnDemandInstance(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136826)

<a id="sym-136887"></a>

## UAnimSharingInstance::RemoveAdditiveInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 369 · prototype

```
UE_API void UAnimSharingInstance::RemoveAdditiveInstance(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136827)

<a id="sym-136888"></a>

## UAnimSharingInstance::RemoveComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 370 · prototype

```
UE_API void UAnimSharingInstance::RemoveComponent(int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136824)

<a id="sym-136889"></a>

## UAnimSharingInstance::RemoveFromCurrentBlend

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 373 · prototype

```
UE_API void UAnimSharingInstance::RemoveFromCurrentBlend(int32 ActorIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136801)

Комментарий исходника

```
Removal functions which also make sure the actor is set to the correct leader pose component
```

<a id="sym-136890"></a>

## UAnimSharingInstance::RemoveFromCurrentOnDemand

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 374 · prototype

```
UE_API void UAnimSharingInstance::RemoveFromCurrentOnDemand(int32 ActorIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136802)

<a id="sym-136891"></a>

## UAnimSharingInstance::FreeBlendInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 377 · prototype

```
UE_API void UAnimSharingInstance::FreeBlendInstance(FTransitionBlendInstance * Instance)
```

[Разбор связанной реализации](symbols-0137.md#sym-136807)

Комментарий исходника

```
Frees up a Blend instance and resets its state
```

<a id="sym-136892"></a>

## UAnimSharingInstance::FreeAdditiveInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 380 · prototype

```
UE_API void UAnimSharingInstance::FreeAdditiveInstance(uint8 StateIndex,FAdditiveAnimationInstance * Instance)
```

[Разбор связанной реализации](symbols-0137.md#sym-136808)

Комментарий исходника

```
Frees up an Additive Animation instance and resets it state
```

<a id="sym-136893"></a>

## UAnimSharingInstance::SetLeaderComponentForActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 383 · prototype

```
UE_API void UAnimSharingInstance::SetLeaderComponentForActor(uint32 ActorIndex,USkeletalMeshComponent * Component)
```

[Разбор связанной реализации](symbols-0137.md#sym-136809)

Комментарий исходника

```
Sets up all components of an actor to be followers of Component
```

<a id="sym-136894"></a>

## UAnimSharingInstance::SetMasterComponentForActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 386 · function

```
void UAnimSharingInstance::SetMasterComponentForActor(uint32 ActorIndex,USkeletalMeshComponent * Component)
```

Передаёт управление SetLeaderComponentForActor с аргументами ActorIndex, Component. Сам вызов записан как отдельная инструкция.

AST · строки 386–386

```
386 Вызывает SetLeaderComponentForActor(ActorIndex, Component)
```

<a id="sym-136895"></a>

## UAnimSharingInstance::SetupFollowerComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 389 · prototype

```
UE_API void UAnimSharingInstance::SetupFollowerComponent(uint8 CurrentState,uint32 ActorIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136810)

Комментарий исходника

```
Sets up the correct LeaderPoseComponent for the passed in Component and State indices
```

<a id="sym-136896"></a>

## UAnimSharingInstance::SetupSlaveComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 392 · function

```
void UAnimSharingInstance::SetupSlaveComponent(uint8 CurrentState,uint32 ActorIndex)
```

Передаёт управление SetupFollowerComponent с аргументами CurrentState, ActorIndex. Сам вызов записан как отдельная инструкция.

AST · строки 392–392

```
392 Вызывает SetupFollowerComponent(CurrentState, ActorIndex)
```

<a id="sym-136897"></a>

## UAnimSharingInstance::SetPermutationFollowerComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 395 · prototype

```
UE_API void UAnimSharingInstance::SetPermutationFollowerComponent(uint8 StateIndex,uint32 ActorIndex,uint32 PermutationIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136811)

Комментарий исходника

```
Sets up the correct LeaderPoseComponent according to the state and permutation indices
```

<a id="sym-136898"></a>

## UAnimSharingInstance::SetPermutationSlaveComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 398 · function

```
void UAnimSharingInstance::SetPermutationSlaveComponent(uint8 StateIndex,uint32 ActorIndex,uint32 PermutationIndex)
```

Передаёт управление SetPermutationFollowerComponent с аргументами StateIndex, ActorIndex, PermutationIndex. Сам вызов записан как отдельная инструкция.

AST · строки 398–398

```
398 Вызывает SetPermutationFollowerComponent(StateIndex, ActorIndex, PermutationIndex)
```

<a id="sym-136899"></a>

## UAnimSharingInstance::DeterminePermutationIndex

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 401 · prototype

```
UE_API uint32 UAnimSharingInstance::DeterminePermutationIndex(uint32 ActorIndex,uint8 State) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136812)

Комментарий исходника

```
Determines a permutation index for the given actor and state
```

<a id="sym-136900"></a>

## UAnimSharingInstance::SetComponentUsage

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 404 · prototype

```
UE_API void UAnimSharingInstance::SetComponentUsage(bool bUsage,uint8 StateIndex,uint32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136805)

Комментарий исходника

```
Marks the component as either used/not-used, this is used to disable ticking of components which are not in use
```

<a id="sym-136901"></a>

## UAnimSharingInstance::SetComponentTick

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 407 · prototype

```
UE_API void UAnimSharingInstance::SetComponentTick(uint8 StateIndex,uint32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0137.md#sym-136806)

Комментарий исходника

```
Sets the whether or not any of the follower components are visible
```

<a id="sym-136902"></a>

## UAnimSharingInstance::GetComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 410 · prototype

```
UE_API USkeletalMeshComponent * UAnimSharingInstance::GetComponent(const FPerComponentData & ComponentData)
```

[Разбор связанной реализации](symbols-0137.md#sym-136781)

Комментарий исходника

```
Retrieves USkeletalMeshComponent with validation of reachability
```

<a id="sym-136903"></a>

## UAnimSharingInstance::GetAnimAssetNameAndData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 477 · prototype

```
UE_API void UAnimSharingInstance::GetAnimAssetNameAndData(const uint32 StateIdx,const uint32 CompIdx,FString & AnimAssetName,float & AnimTime,float & AnimLength) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136789)

<a id="sym-136904"></a>

## UAnimSharingInstance::GetDebugStateString

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 478 · prototype

```
UE_API FString UAnimSharingInstance::GetDebugStateString(uint8 State,const uint32 CompIdx,uint32 OnDemandInstanceIndex) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136790)

<a id="sym-136905"></a>

## FTickAnimationSharingFunction::FTickAnimationSharingFunction

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 488 · function

```
GENERATED_USTRUCT_BODY () FTickAnimationSharingFunction::FTickAnimationSharingFunction()
```

AST · строки 488–488

```
488 Инициализирует — : Manager(nullptr)
488 Пустое тело функции.
```

<a id="sym-136906"></a>

## FTickAnimationSharingFunction::ExecuteTick

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 491 · prototype

```
void FTickAnimationSharingFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0137.md#sym-136747)

Комментарий исходника

```
Begin FTickFunction overrides
```

<a id="sym-136907"></a>

## FTickAnimationSharingFunction::DiagnosticMessage

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 492 · prototype

```
FString FTickAnimationSharingFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0137.md#sym-136748)

<a id="sym-136908"></a>

## FTickAnimationSharingFunction::DiagnosticContext

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 493 · prototype

```
FName FTickAnimationSharingFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-0137.md#sym-136749)

<a id="sym-136909"></a>

## UAnimationSharingManager::BeginDestroy

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 516 · prototype

```
UE_API void UAnimationSharingManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-0137.md#sym-136743)

Комментарий исходника

```
Begin UObject overrides
```

<a id="sym-136910"></a>

## UAnimationSharingManager::GetWorld

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 517 · prototype

```
UE_API UWorld * UAnimationSharingManager::GetWorld() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136744)

<a id="sym-136911"></a>

## UAnimationSharingManager::GetAnimationSharingManager

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 522 · prototype

```
UE_API UAnimationSharingManager * UAnimationSharingManager::GetAnimationSharingManager(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0137.md#sym-136745)

Комментарий исходника

```
Returns the AnimationSharing Manager, nullptr if none was set up
```

<a id="sym-136912"></a>

## UAnimationSharingManager::CreateAnimationSharingManager

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 526 · prototype

```
UE_API bool UAnimationSharingManager::CreateAnimationSharingManager(UObject * WorldContextObject,const UAnimationSharingSetup * Setup)
```

[Разбор связанной реализации](symbols-0137.md#sym-136777)

Комментарий исходника

```
Create an Animation Sharing Manager using the provided Setup
```

<a id="sym-136913"></a>

## UAnimationSharingManager::RegisterActorWithSkeletonBP

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 530 · prototype

```
UE_API bool UAnimationSharingManager::RegisterActorWithSkeletonBP(AActor * InActor,const USkeleton * SharingSkeleton)
```

[Разбор связанной реализации](symbols-0137.md#sym-136768)

Комментарий исходника

```
Register an Actor with this Animation Sharing manager, according to the SharingSkeleton
```

<a id="sym-136914"></a>

## UAnimationSharingManager::AnimationSharingEnabled

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 534 · prototype

```
UE_API bool UAnimationSharingManager::AnimationSharingEnabled()
```

[Разбор связанной реализации](symbols-0137.md#sym-136776)

Комментарий исходника

```
Returns whether or not the animation sharing is enabled
```

<a id="sym-136915"></a>

## UAnimationSharingManager::GetManagerForWorld

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 537 · prototype

```
UE_API UAnimationSharingManager * UAnimationSharingManager::GetManagerForWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0137.md#sym-136746)

Комментарий исходника

```
Returns the AnimationSharing Manager for a specific UWorld, nullptr if none was set up
```

<a id="sym-136916"></a>

## UAnimationSharingManager::RegisterActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 540 · prototype

```
UE_API bool UAnimationSharingManager::RegisterActor(AActor * InActor,FUpdateActorHandle Delegate)
```

[Разбор связанной реализации](symbols-0137.md#sym-136763)

Комментарий исходника

```
Registers actor with the animation sharing system
```

<a id="sym-136917"></a>

## UAnimationSharingManager::RegisterActorWithSkeleton

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 543 · prototype

```
UE_API bool UAnimationSharingManager::RegisterActorWithSkeleton(AActor * InActor,const USkeleton * SharingSkeleton,FUpdateActorHandle Delegate)
```

[Разбор связанной реализации](symbols-0137.md#sym-136765)

Комментарий исходника

```
Registers actor with the animation sharing system according to the SharingSkeleton's sharing setup (if available)
```

<a id="sym-136918"></a>

## UAnimationSharingManager::UnregisterActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 546 · prototype

```
UE_API bool UAnimationSharingManager::UnregisterActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0137.md#sym-136770)

Комментарий исходника

```
Unregisters actor with the animation sharing system
```

<a id="sym-136919"></a>

## UAnimationSharingManager::UpdateSignificanceForActorHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 549 · prototype

```
UE_API void UAnimationSharingManager::UpdateSignificanceForActorHandle(uint32 InHandle,float InValue)
```

[Разбор связанной реализации](symbols-0137.md#sym-136771)

Комментарий исходника

```
Update cached significance for registered actor
```

<a id="sym-136920"></a>

## UAnimationSharingManager::ClearActorData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 552 · prototype

```
UE_API void UAnimationSharingManager::ClearActorData()
```

[Разбор связанной реализации](symbols-0137.md#sym-136773)

Комментарий исходника

```
Ensures all actor data is cleared
```

<a id="sym-136921"></a>

## UAnimationSharingManager::UnregisterAllActors

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 555 · prototype

```
UE_API void UAnimationSharingManager::UnregisterAllActors()
```

[Разбор связанной реализации](symbols-0137.md#sym-136774)

Комментарий исходника

```
Ensures all currently registered actors are removed
```

<a id="sym-136922"></a>

## UAnimationSharingManager::SetLeaderComponentsVisibility

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 558 · prototype

```
UE_API void UAnimationSharingManager::SetLeaderComponentsVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0137.md#sym-136775)

Комментарий исходника

```
Sets the visibility of currently used Leader Pose Components
```

<a id="sym-136923"></a>

## UAnimationSharingManager::SetMasterComponentsVisibility

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 561 · function

```
void UAnimationSharingManager::SetMasterComponentsVisibility(bool bVisible)
```

Передаёт управление SetLeaderComponentsVisibility с аргументами bVisible. Сам вызов записан как отдельная инструкция.

AST · строки 561–561

```
561 Вызывает SetLeaderComponentsVisibility(bVisible)
```

<a id="sym-136924"></a>

## UAnimationSharingManager::Initialise

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 564 · prototype

```
UE_API void UAnimationSharingManager::Initialise(const UAnimationSharingSetup * InSetup)
```

[Разбор связанной реализации](symbols-0137.md#sym-136751)

Комментарий исходника

```
Initialize sharing data structures
```

<a id="sym-136925"></a>

## UAnimationSharingManager::AddSetup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 567 · prototype

```
UE_API void UAnimationSharingManager::AddSetup(const UAnimationSharingSetup * InSetup)
```

[Разбор связанной реализации](symbols-0137.md#sym-136752)

Комментарий исходника

```
Add an animation sharing setup to the manager
```

<a id="sym-136926"></a>

## UAnimationSharingManager::RemoveSetup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 570 · prototype

```
UE_API void UAnimationSharingManager::RemoveSetup(const UAnimationSharingSetup * InSetup)
```

[Разбор связанной реализации](symbols-0137.md#sym-136753)

Комментарий исходника

```
Remove an animation sharing setup from the manager
```

<a id="sym-136927"></a>

## UAnimationSharingManager::GetScalabilitySettings

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 573 · prototype

```
UE_API const FAnimationSharingScalability & UAnimationSharingManager::GetScalabilitySettings(const UAnimationSharingSetup * InSetup=nullptr) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136754)

Комментарий исходника

```
Returns current scalability settings, with optional setup parameter to return scalability settings specific to an animation sharing setup
```

<a id="sym-136928"></a>

## UAnimationSharingManager::Tick

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 575 · prototype

```
UE_API void UAnimationSharingManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0137.md#sym-136762)

<a id="sym-136929"></a>

## UAnimationSharingManager::GetTickFunction

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 576 · prototype

```
UE_API FTickAnimationSharingFunction & UAnimationSharingManager::GetTickFunction()
```

[Разбор связанной реализации](symbols-0137.md#sym-136750)

<a id="sym-136930"></a>

## UAnimationSharingManager::CheckDataForActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 579 · prototype

```
UE_API bool UAnimationSharingManager::CheckDataForActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136828)

Комментарий исходника

```
Checks whether the supplied actor is registered and all its data is valid
```

<a id="sym-136931"></a>

## UAnimationSharingManager::LogData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 582 · prototype

```
UE_API void UAnimationSharingManager::LogData() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136829)

Комментарий исходника

```
Log out internal data
```

<a id="sym-136932"></a>

## UAnimationSharingManager::GetInvalidActorHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 584 · function

```
uint32 UAnimationSharingManager::GetInvalidActorHandle()
```

AST · строки 584–584

```
584 Возвращает InvalidActorHandle
```

<a id="sym-136933"></a>

## UAnimationSharingManager::SetupPerSkeletonData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 590 · prototype

```
UE_API void UAnimationSharingManager::SetupPerSkeletonData(const FPerSkeletonAnimationSharingSetup & SkeletonSetup)
```

[Разбор связанной реализации](symbols-0137.md#sym-136757)

Комментарий исходника

```
Populates all data required for a Skeleton setup
```

<a id="sym-136934"></a>

## UAnimationSharingManager::SetupPerSkeletonData

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 591 · prototype

```
UE_API void UAnimationSharingManager::SetupPerSkeletonData(const FPerSkeletonAnimationSharingSetup & SkeletonSetup,const UAnimationSharingSetup * SharingSetup,const FAnimationSharingScalability & ScalabilitySettingsForSkeleton)
```

[Разбор связанной реализации](symbols-0137.md#sym-136758)

<a id="sym-136935"></a>

## UAnimationSharingManager::CreateAnimSharingInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 593 · prototype

```
UE_API UAnimSharingInstance * UAnimationSharingManager::CreateAnimSharingInstance()
```

[Разбор связанной реализации](symbols-0137.md#sym-136756)

<a id="sym-136936"></a>

## UAnimationSharingManager::CreateActorHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 596 · prototype

```
UE_API uint32 UAnimationSharingManager::CreateActorHandle(uint8 SkeletonID,uint32 ActorIndex) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136759)

Комментарий исходника

```
Dealing with Actor data and handles
```

<a id="sym-136937"></a>

## UAnimationSharingManager::GetSkeletonIndexFromHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 597 · prototype

```
UE_API uint8 UAnimationSharingManager::GetSkeletonIndexFromHandle(uint32 InHandle) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136760)

<a id="sym-136938"></a>

## UAnimationSharingManager::GetActorIndexFromHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 598 · prototype

```
UE_API uint32 UAnimationSharingManager::GetActorIndexFromHandle(uint32 InHandle) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136761)

<a id="sym-136939"></a>

## UAnimationSharingManager::GetActorDataByHandle

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 599 · prototype

```
UE_API FPerActorData * UAnimationSharingManager::GetActorDataByHandle(uint32 InHandle)
```

[Разбор связанной реализации](symbols-0137.md#sym-136772)

<a id="sym-136940"></a>

## UAnimationSharingManager::SetDebugMaterial

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 635 · prototype

```
UE_API void UAnimationSharingManager::SetDebugMaterial(USkeletalMeshComponent * Component,uint8 State)
```

[Разбор связанной реализации](symbols-0137.md#sym-136778)

<a id="sym-136941"></a>

## UAnimationSharingManager::SetDebugMaterialForActor

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 636 · prototype

```
UE_API void UAnimationSharingManager::SetDebugMaterialForActor(UAnimSharingInstance * Data,uint32 ActorIndex,uint8 State)
```

[Разбор связанной реализации](symbols-0137.md#sym-136779)

<a id="sym-136942"></a>

## UAnimationSharingManager::GetPlatformName

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingManager.h, строка 639 · prototype

```
UE_API FName UAnimationSharingManager::GetPlatformName()
```

[Разбор связанной реализации](symbols-0137.md#sym-136780)

<a id="sym-136943"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAnimationSharingManagerCreated,UAnimationSharingManager *,const UWorld *)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAnimationSharingManagerCreated,UAnimationSharingManager *,const UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-136944"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAnimationSharingManagerSetupAdded,UAnimationSharingManager *,const UWorld *)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAnimationSharingManagerSetupAdded,UAnimationSharingManager *,const UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-136945"></a>

## FAnimSharingModule::StartupModule

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 20 · prototype

```
UE_API void FAnimSharingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0137.md#sym-136832)

Комментарий исходника

```
Begin IModuleInterface overrides
```

<a id="sym-136946"></a>

## FAnimSharingModule::AddReferencedObjects

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 24 · prototype

```
UE_API void FAnimSharingModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0137.md#sym-136833)

Комментарий исходника

```
Begin FGCObject overrides
```

<a id="sym-136947"></a>

## FAnimSharingModule::GetReferencerName

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 25 · function

```
FString FAnimSharingModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAnimSharingModule". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TEXT("FAnimSharingModule")
```

<a id="sym-136948"></a>

## FAnimSharingModule::Get

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 31 · function

```
UAnimationSharingManager * FAnimSharingModule::Get(const UWorld * World)
```

Возвращает результат WorldAnimSharingManagers.FindRef с аргументами World. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–34

```
33 Возвращает WorldAnimSharingManagers.FindRef(World)
```

<a id="sym-136949"></a>

## FAnimSharingModule::GetOnAnimationSharingManagerCreated

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 36 · function

```
FOnAnimationSharingManagerCreated & FAnimSharingModule::GetOnAnimationSharingManagerCreated()
```

Границы Ctags · строки 36–39

```
38 Возвращает OnAnimationSharingManagerCreated
```

<a id="sym-136950"></a>

## FAnimSharingModule::GetOnAnimationSharingManagerSetupAdded

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 41 · function

```
FOnAnimationSharingManagerSetupAdded & FAnimSharingModule::GetOnAnimationSharingManagerSetupAdded()
```

Границы Ctags · строки 41–44

```
43 Возвращает OnAnimationSharingManagerSetupAdded
```

<a id="sym-136951"></a>

## FAnimSharingModule::CreateAnimationSharingManager

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 47 · prototype

```
UE_API bool FAnimSharingModule::CreateAnimationSharingManager(UWorld * InWorld,const UAnimationSharingSetup * Setup)
```

[Разбор связанной реализации](symbols-0137.md#sym-136834)

Комментарий исходника

```
Creates an animation sharing manager for the given UWorld (must be a Game World)
```

<a id="sym-136952"></a>

## FAnimSharingModule::CreateAnimationSharingManager

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 52 · prototype

```
UE_API bool FAnimSharingModule::CreateAnimationSharingManager(UWorld * InWorld,FCreateAnimationSharingManagerFunc CreateAnimationSharingManagerFunc)
```

[Разбор связанной реализации](symbols-0137.md#sym-136836)

<a id="sym-136953"></a>

## FAnimSharingModule::OnWorldCleanup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingModule.h, строка 55 · prototype

```
UE_API void FAnimSharingModule::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0137.md#sym-136837)

<a id="sym-136954"></a>

## FAnimationSetup::FAnimationSetup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 24 · function

```
FAnimationSetup::FAnimationSetup()
```

AST · строки 24–24

```
24 Инициализирует — : AnimSequence(nullptr), AnimBlueprint(nullptr), NumRandomizedInstances(1), Enabled(true)
24 Пустое тело функции.
```

<a id="sym-136955"></a>

## FAnimationStateEntry::FAnimationStateEntry

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 48 · function

```
FAnimationStateEntry::FAnimationStateEntry()
```

AST · строки 48–48

```
48 Инициализирует — : State(0), bOnDemand(false), bRandomizeOnDemandAnims(false), bAdditive(false), BlendTime(0.f), bReturnToPreviousState(false), bSetNextState(false), NextState(0), MaximumNumberOfConcurrentInstances(1), WiggleTimePercentage(0.1f), bRequiresCurves(false)
48 Пустое тело функции.
```

<a id="sym-136956"></a>

## UAnimationSharingStateProcessor::ProcessActorState

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 105 · prototype

```
UE_API void UAnimationSharingStateProcessor::ProcessActorState(int32 & OutState,AActor * InActor,uint8 CurrentState,uint8 OnDemandState,bool & bShouldProcess)
```

Явное объявление · строки 105–105

```
105 Событие UAnimationSharingStateProcessor::ProcessActorState допускает переопределение в Blueprint. Нативная точка реализации — ProcessActorState_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0137.md#sym-136957)

<a id="sym-136957"></a>

## UAnimationSharingStateProcessor::ProcessActorState_Implementation

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 106 · function

```
void UAnimationSharingStateProcessor::ProcessActorState_Implementation(int32 & OutState,AActor * InActor,uint8 CurrentState,uint8 OnDemandState,bool & bShouldProcess)
```

Передаёт управление ProcessActorState_Internal с аргументами OutState, InActor, CurrentState, OnDemandState, bShouldProcess. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает ProcessActorState_Internal(OutState, InActor, CurrentState, OnDemandState, bShouldProcess)
```

<a id="sym-136958"></a>

## UAnimationSharingStateProcessor::GetAnimationStateEnum

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 112 · prototype

```
UE_API UEnum * UAnimationSharingStateProcessor::GetAnimationStateEnum()
```

Явное объявление · строки 112–112

```
112 Событие UAnimationSharingStateProcessor::GetAnimationStateEnum допускает переопределение в Blueprint. Нативная точка реализации — GetAnimationStateEnum_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0137.md#sym-136959)

<a id="sym-136959"></a>

## UAnimationSharingStateProcessor::GetAnimationStateEnum_Implementation

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 113 · function

```
UEnum * UAnimationSharingStateProcessor::GetAnimationStateEnum_Implementation()
```

Возвращает результат GetAnimationStateEnum_Internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает GetAnimationStateEnum_Internal()
```

<a id="sym-136960"></a>

## UAnimationSharingStateProcessor::ProcessActorStates

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 118 · function

```
void UAnimationSharingStateProcessor::ProcessActorStates(TArray<int32> & OutStates,const TArray<AActor * > & InActors,const TArray<uint8> & CurrentStates,const TArray<uint8> & OnDemandStates,TArray<bool> & ShouldProcessFlags)
```

AST · строки 118–124

```
120 Цикл — for (int32 Index = 0; Index < InActors.Num(); ++Index)
122   Вызывает ProcessActorState(OutStates[Index], InActors[Index], CurrentStates[Index], OnDemandStates[Index], ShouldProcessFlags[Index])
```

<a id="sym-136961"></a>

## UAnimationSharingStateProcessor::GetAnimationStateEnum_Internal

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 129 · function

```
UEnum * UAnimationSharingStateProcessor::GetAnimationStateEnum_Internal()
```

Возвращает результат AnimationStateEnum.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает AnimationStateEnum.LoadSynchronous()
```

<a id="sym-136962"></a>

## UAnimationSharingStateProcessor::ProcessActorState_Internal

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 130 · function

```
void UAnimationSharingStateProcessor::ProcessActorState_Internal(int32 & OutState,AActor * InActor,uint8 CurrentState,uint8 OnDemandState,bool & bShouldProcess)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-136963"></a>

## FPerSkeletonAnimationSharingSetup::FPerSkeletonAnimationSharingSetup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 138 · function

```
FPerSkeletonAnimationSharingSetup::FPerSkeletonAnimationSharingSetup()
```

AST · строки 138–138

```
138 Инициализирует — : Skeleton(nullptr), SkeletalMesh(nullptr), BlendAnimBlueprint(nullptr), AdditiveAnimBlueprint(nullptr), StateProcessorClass(nullptr), bEnableMaterialParameterCaching(false)
138 Пустое тело функции.
```

<a id="sym-136964"></a>

## FAnimationSharingScalability::FAnimationSharingScalability

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/AnimationSharingTypes.h, строка 174 · function

```
FAnimationSharingScalability::FAnimationSharingScalability()
```

AST · строки 174–174

```
174 Инициализирует — : UseBlendTransitions(true), BlendSignificanceValue(0.0f), MaximumNumberConcurrentBlends(1)
174 Пустое тело функции.
```

<a id="sym-136965"></a>

## FTransitionBlendInstance::FTransitionBlendInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/TransitionBlendInstance.h, строка 16 · prototype

```
UE_API FTransitionBlendInstance::FTransitionBlendInstance()
```

[Разбор связанной реализации](symbols-0137.md#sym-136839)

<a id="sym-136966"></a>

## FTransitionBlendInstance::Initialise

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/TransitionBlendInstance.h, строка 17 · prototype

```
UE_API void FTransitionBlendInstance::Initialise(USkeletalMeshComponent * InSkeletalMeshComponent,UClass * InAnimationBP)
```

[Разбор связанной реализации](symbols-0137.md#sym-136840)

<a id="sym-136967"></a>

## FTransitionBlendInstance::Setup

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/TransitionBlendInstance.h, строка 18 · prototype

```
UE_API void FTransitionBlendInstance::Setup(USkeletalMeshComponent * InFromComponent,USkeletalMeshComponent * InToComponent,float InBlendTime)
```

[Разбор связанной реализации](symbols-0137.md#sym-136841)

<a id="sym-136968"></a>

## FTransitionBlendInstance::Stop

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/TransitionBlendInstance.h, строка 19 · prototype

```
UE_API void FTransitionBlendInstance::Stop()
```

[Разбор связанной реализации](symbols-0137.md#sym-136842)

<a id="sym-136969"></a>

## FTransitionBlendInstance::GetComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/TransitionBlendInstance.h, строка 21 · prototype

```
UE_API USkeletalMeshComponent * FTransitionBlendInstance::GetComponent() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136843)

<a id="sym-136970"></a>

## FTransitionBlendInstance::GetToComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/TransitionBlendInstance.h, строка 22 · prototype

```
UE_API USkeletalMeshComponent * FTransitionBlendInstance::GetToComponent() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136844)

<a id="sym-136971"></a>

## FTransitionBlendInstance::GetFromComponent

Plugins/Developer/AnimationSharing/Source/AnimationSharing/Public/TransitionBlendInstance.h, строка 23 · prototype

```
UE_API USkeletalMeshComponent * FTransitionBlendInstance::GetFromComponent() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136845)

<a id="sym-136972"></a>

## IMPLEMENT_MODULE

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/AnimationSharingEdModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FAnimSharingEdModule,AnimationSharingEd)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-136973"></a>

## FAnimSharingEdModule::StartupModule

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/AnimationSharingEdModule.cpp, строка 10 · function

```
void FAnimSharingEdModule::StartupModule()
```

AST · строки 10–25

```
12 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
14 Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
15 Записывает в AssetAction значение new FAssetTypeActions_AnimationSharingSetup()
16 Вызывает AssetTools.RegisterAssetTypeActions(MakeShareable(AssetAction))
18 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
20 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("PerSkeletonAnimationSharingSetup", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPerSkeletonAnimationSharingSetupCustomization::MakeInstance))
21 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("AnimationStateEntry", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimationStateEntryCustomization::MakeInstance))
23 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("AnimationSetup", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimationSetupCustomization::MakeInstance))
```

<a id="sym-136974"></a>

## FAnimSharingEdModule::ShutdownModule

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/AnimationSharingEdModule.cpp, строка 27 · function

```
void FAnimSharingEdModule::ShutdownModule()
```

AST · строки 27–42

```
29 Если (UObjectInitialized())
31   Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
32   Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
33   Вызывает AssetTools.UnregisterAssetTypeActions(AssetAction->AsShared())
35   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
37   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("PerSkeletonAnimationSharingSetup")
38   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AnimationStateEntry")
39   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AnimationSetup")
```

<a id="sym-136975"></a>

## UAnimationSharingSetupFactory::UAnimationSharingSetupFactory

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/AnimationSharingSetupFactory.cpp, строка 9 · function

```
UAnimationSharingSetupFactory::UAnimationSharingSetupFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение UAnimationSharingSetup::StaticClass()
13 Записывает в bCreateNew значение true
```

<a id="sym-136976"></a>

## UAnimationSharingSetupFactory::FactoryCreateNew

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/AnimationSharingSetupFactory.cpp, строка 16 · function

```
UObject * UAnimationSharingSetupFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–19

```
18 Возвращает NewObject<UAnimationSharingSetup>(InParent, Class, Name, Flags)
```

<a id="sym-136977"></a>

## UAnimationSharingSetupFactory::GetMenuCategories

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/AnimationSharingSetupFactory.cpp, строка 21 · function

```
uint32 UAnimationSharingSetupFactory::GetMenuCategories() const
```

AST · строки 21–24

```
23 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-136978"></a>

## FPerSkeletonAnimationSharingSetupCustomization::MakeInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 11 · function

```
TSharedRef<IPropertyTypeCustomization> FPerSkeletonAnimationSharingSetupCustomization::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShareable(new FPerSkeletonAnimationSharingSetupCustomization())
```

<a id="sym-136979"></a>

## FPerSkeletonAnimationSharingSetupCustomization::CustomizeHeader

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 16 · function

```
void FPerSkeletonAnimationSharingSetupCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 16–36

```
18 Записывает в SkeletonPropertyHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPerSkeletonAnimationSharingSetup, Skeleton))
19 Если (SkeletonPropertyHandle.IsValid())
21   Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ // Show the name of the asset or actor SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(this, &FPerSkeletonAnimationSharingSetupCustomization::GetSkeletonName) ] ]
```

<a id="sym-136980"></a>

## FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 38 · function

```
void FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 38–112

```
40 Объявляет — uint32 NumChildren;
41 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
43 Объявляет — const TArray<FName> SkeletonDisabledProperties = { GET_MEMBER_NAME_CHECKED(FPerSkeletonAnimationSharingSetup, SkeletalMesh), GET_MEMBER_NAME_CHECKED(FPerSkeletonAnimationSharingSetup, StateProcessorClass), GET_MEMBER_NAME_CHECKED(FPerSkeletonAnimationSharingSetup, BlendAnimBlueprint), GET_MEMBER_NAME_CHECKED(FPerSkeletonAnimationSharingSetup, AdditiveAnimBlueprint) };
51 Объявляет — const TArray<FName> EnumDisabledProperties = { GET_MEMBER_NAME_CHECKED(FPerSkeletonAnimationSharingSetup, AnimationStates) };
56 Объявляет — TSharedPtr<IPropertyHandle> ProcessorProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPerSkeletonAnimationSharingSetup, StateProcessorClass));
59 Объявляет — void* StructPtr = nullptr;
60 Вызывает StructPropertyHandle->GetValueData(StructPtr)
62 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
64   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
65   Объявляет — IDetailPropertyRow& Property = StructBuilder.AddProperty(ChildHandle);
67   Объявляет — const FName& PropertyName = ChildHandle->GetProperty()->GetFName();
70   Если (SkeletonDisabledProperties.Contains(PropertyName))
72     Вызывает Property.IsEnabled(TAttribute<bool>::Create([this]() -> bool { UObject* Object = nullptr; return (SkeletonPropertyHandle->GetValue(Object) == FPropertyAccess::Success) && (Object != nullptr); }))
80   Если (EnumDisabledProperties.Contains(PropertyName))
82     Вызывает Property.IsEnabled(TAttribute<bool>::Create([ProcessorProperty]() -> bool { const UEnum* EnumClass = GetStateEnumClass(ProcessorProperty); return (EnumClass != nullptr); }))
90   Если (StructPtr)
92     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FPerSkeletonAnimationSharingSetup, AdditiveAnimBlueprint))
94       Вызывает Property.IsEnabled(TAttribute<bool>::Create([StructPtr]() -> bool { FPerSkeletonAnimationSharingSetup* SetupStruct = (FPerSkeletonAnimationSharingSetup*)StructPtr; if (SetupStruct) { const bool bContainsAdditive = SetupStruct->AnimationStates.ContainsByPredicate([](FAnimationStateEntry& Entry) -> bool { return Entry.bAdditive; }); return bContainsAdditive; } return false; }))
```

<a id="sym-136981"></a>

## FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren::__anon28fa4aa30102

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 73 · function

```
bool FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren::__anon28fa4aa30102()
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [this]
74 Объявляет — UObject* Object = nullptr;
75 Возвращает (SkeletonPropertyHandle->GetValue(Object) == FPropertyAccess::Success) && (Object != nullptr)
```

<a id="sym-136982"></a>

## FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren::__anon28fa4aa30202

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 83 · function

```
bool FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren::__anon28fa4aa30202()
```

Лямбда AST · строки 83–86

```
82 Захват лямбды — [ProcessorProperty]
84 Объявляет — const UEnum* EnumClass = GetStateEnumClass(ProcessorProperty);
85 Возвращает (EnumClass != nullptr)
```

<a id="sym-136983"></a>

## FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren::__anon28fa4aa30302

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 95 · function

```
bool FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren::__anon28fa4aa30302()
```

Лямбда AST · строки 95–108

```
94 Захват лямбды — [StructPtr]
96 Объявляет — FPerSkeletonAnimationSharingSetup* SetupStruct = (FPerSkeletonAnimationSharingSetup*)StructPtr;
97 Если (SetupStruct)
99   Объявляет — const bool bContainsAdditive = SetupStruct->AnimationStates.ContainsByPredicate([](FAnimationStateEntry& Entry) -> bool { return Entry.bAdditive; });
104   Возвращает bContainsAdditive
107 Возвращает false
```

<a id="sym-136984"></a>

## FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren::__anon28fa4aa30302::__anon28fa4aa30402

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 100 · function

```
bool FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren::__anon28fa4aa30302::__anon28fa4aa30402(FAnimationStateEntry& Entry)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — []
101 Возвращает Entry.bAdditive
```

<a id="sym-136985"></a>

## FPerSkeletonAnimationSharingSetupCustomization::GetSkeletonName

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 114 · function

```
FText FPerSkeletonAnimationSharingSetupCustomization::GetSkeletonName() const
```

AST · строки 114–129

```
116 Объявляет — UObject* SkeletonObject;
117 Объявляет — FPropertyAccess::Result Result = SkeletonPropertyHandle->GetValue(SkeletonObject);
119 Объявляет — FText Name = LOCTEXT("None", "None");
120 Если (Result == FPropertyAccess::Success)
122   Если (SkeletonObject)
124     Записывает в Name значение FText::AsCultureInvariant(SkeletonObject->GetName())
128 Возвращает Name
```

<a id="sym-136986"></a>

## FAnimationStateEntryCustomization::MakeInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 131 · function

```
TSharedRef<IPropertyTypeCustomization> FAnimationStateEntryCustomization::MakeInstance()
```

AST · строки 131–134

```
133 Возвращает MakeShareable(new FAnimationStateEntryCustomization())
```

<a id="sym-136987"></a>

## FAnimationStateEntryCustomization::CustomizeHeader

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 136 · function

```
void FAnimationStateEntryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 136–161

```
138 Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = PropertyHandle->GetParentHandle()->GetParentHandle();
141 Записывает в ProcessorPropertyHandle значение ParentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPerSkeletonAnimationSharingSetup, StateProcessorClass))
143 Записывает в StatePropertyHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimationStateEntry, State))
144 Если (StatePropertyHandle.IsValid())
146   Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ // Show the name of the asset or actor SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(this, &FAnimationStateEntryCustomization::GetStateName, StatePropertyHandle) ] ]
```

<a id="sym-136988"></a>

## FAnimationStateEntryCustomization::CustomizeChildren

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 163 · function

```
void FAnimationStateEntryCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 163–213

```
165 Объявляет — uint32 NumChildren;
166 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
168 Объявляет — const TArray<FName> OnDemandProperties = { GET_MEMBER_NAME_CHECKED(FAnimationStateEntry, bReturnToPreviousState), GET_MEMBER_NAME_CHECKED(FAnimationStateEntry, bSetNextState), GET_MEMBER_NAME_CHECKED(FAnimationStateEntry, NextState), GET_MEMBER_NAME_CHECKED(FAnimationStateEntry, WiggleTimePercentage) };
170 Объявляет — const TArray<FName> EnumProperties = { GET_MEMBER_NAME_CHECKED(FAnimationStateEntry, State), GET_MEMBER_NAME_CHECKED(FAnimationStateEntry, NextState) };
172 Объявляет — TSharedPtr<IPropertyHandle> OnDemandHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimationStateEntry, bOnDemand));
173 Объявляет — TSharedPtr<IPropertyHandle> AdditiveHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimationStateEntry, bAdditive));
175 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
177   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
180   Объявляет — TAttribute<EVisibility> VisibilityAttribute = TAttribute<EVisibility>::Create([OnDemandHandle, AdditiveHandle]() -> EVisibility { if (OnDemandHandle.IsValid() && AdditiveHandle.IsValid()) { bool bOnDemandValue = false; OnDemandHandle->GetValue(bOnDemandValue); bool bAdditiveValue = false; AdditiveHandle->GetValue(bAdditiveValue); return bOnDemandValue && !bAdditiveValue ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Visible; });
196   Если (EnumProperties.Contains(ChildHandle->GetProperty()->GetFName()))
198     Объявляет — FDetailWidgetRow& WidgetRow = CreateEnumSelectionWidget(ChildHandle, StructBuilder);
199     Если (OnDemandProperties.Contains(ChildHandle->GetProperty()->GetFName()))
201       Вызывает WidgetRow.Visibility(VisibilityAttribute)
204   Иначе
206     Объявляет — IDetailPropertyRow& PropertyRow = StructBuilder.AddProperty(ChildHandle);
207     Если (OnDemandProperties.Contains(ChildHandle->GetProperty()->GetFName()))
209       Вызывает PropertyRow.Visibility(VisibilityAttribute)
```

<a id="sym-136989"></a>

## FAnimationStateEntryCustomization::CustomizeChildren::__anon28fa4aa30502

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 181 · function

```
EVisibility FAnimationStateEntryCustomization::CustomizeChildren::__anon28fa4aa30502()
```

Лямбда AST · строки 181–194

```
180 Захват лямбды — [OnDemandHandle, AdditiveHandle]
182 Если (OnDemandHandle.IsValid() && AdditiveHandle.IsValid())
184   Объявляет — bool bOnDemandValue = false;
185   Вызывает OnDemandHandle->GetValue(bOnDemandValue)
187   Объявляет — bool bAdditiveValue = false;
188   Вызывает AdditiveHandle->GetValue(bAdditiveValue)
190   Возвращает bOnDemandValue && !bAdditiveValue ? EVisibility::Visible : EVisibility::Collapsed
193 Возвращает EVisibility::Visible
```

<a id="sym-136990"></a>

## FAnimationStateEntryCustomization::GetStateName

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 215 · function

```
FText FAnimationStateEntryCustomization::GetStateName(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 215–236

```
217 Объявляет — uint8 EnumValue;
218 Объявляет — FPropertyAccess::Result Result = PropertyHandle->GetValue(EnumValue);
220 Объявляет — FText Name = LOCTEXT("None", "None");
221 Если (Result == FPropertyAccess::Success)
223   Если (UEnum* EnumClass = GetStateEnumClass(ProcessorPropertyHandle))
225     Записывает в Name значение EnumClass->GetDisplayNameTextByIndex(EnumValue)
227   Иначе
229     Объявляет — FFormatNamedArguments Args;
230     Вызывает Args.Add(TEXT("EnumIndex"), EnumValue)
231     Записывает в Name значение FText::Format(LOCTEXT("EnumIndexValue", "Enum Index {EnumIndex}"), Args)
235 Возвращает Name
```

<a id="sym-136991"></a>

## FAnimationStateEntryCustomization::CreateEnumSelectionWidget

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 238 · function

```
FDetailWidgetRow & FAnimationStateEntryCustomization::CreateEnumSelectionWidget(TSharedRef<IPropertyHandle> ChildHandle,IDetailChildrenBuilder & StructBuilder)
```

Границы Ctags · строки 238–263

```
240 Вызывает GenerateEnumComboBoxItems()
242 Объявляет — TSharedPtr<FString> CurrentlySelected = GetSelectedEnum(ChildHandle);
244 Объявляет — FDetailWidgetRow& DetailRow = StructBuilder.AddCustomRow(LOCTEXT("EnumStateSearchLabel", "State")) .NameContent() [ ChildHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextComboBox) .OptionsSource(&ComboBoxItems) .InitiallySelectedItem(CurrentlySelected) .OnSelectionChanged(this, &FAnimationStateEntryCustomization::SelectedEnumChanged, ChildHandle) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ];
262 Возвращает DetailRow
```

<a id="sym-136992"></a>

## FAnimationStateEntryCustomization::GetComboBoxSourceItems

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 265 · function

```
const TArray<TSharedPtr<FString>> FAnimationStateEntryCustomization::GetComboBoxSourceItems() const
```

AST · строки 265–279

```
267 Объявляет — TArray<TSharedPtr<FString>> Items;
269 Если (UEnum* EnumClass = GetStateEnumClass(ProcessorPropertyHandle))
271   Объявляет — const int32 NumEnums = EnumClass->NumEnums();
272   Цикл — for (int32 Index = 0; Index < NumEnums; ++Index)
274     Вызывает Items.Add(MakeShareable(new FString(EnumClass->GetDisplayNameTextByIndex(Index).ToString())))
278 Возвращает Items
```

<a id="sym-136993"></a>

## FAnimationStateEntryCustomization::GetSelectedEnum

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 281 · function

```
const TSharedPtr<FString> FAnimationStateEntryCustomization::GetSelectedEnum(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 281–288

```
283 Объявляет — const TSharedPtr<FString>* StringPtr = ComboBoxItems.FindByPredicate([this, PropertyHandle](TSharedPtr<FString> SharedString) { return *SharedString == GetStateName(PropertyHandle).ToString(); });
287 Возвращает StringPtr != nullptr ? *StringPtr : MakeShareable(new FString(GetStateName(PropertyHandle).ToString()))
```

<a id="sym-136994"></a>

## FAnimationStateEntryCustomization::GetSelectedEnum::__anon28fa4aa30602

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 283 · function

```
FAnimationStateEntryCustomization::GetSelectedEnum::__anon28fa4aa30602(TSharedPtr<FString> SharedString)
```

Лямбда AST · строки 283–285

```
283 Захват лямбды — [this, PropertyHandle]
284 Возвращает *SharedString == GetStateName(PropertyHandle).ToString()
```

<a id="sym-136995"></a>

## FAnimationStateEntryCustomization::SelectedEnumChanged

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 290 · function

```
void FAnimationStateEntryCustomization::SelectedEnumChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 290–301

```
292 Если (UEnum* EnumClass = GetStateEnumClass(ProcessorPropertyHandle))
294   Если (Selection && SelectInfo != ESelectInfo::Type::Direct)
296     Объявляет — const uint8 NewEnumValue = IntCastChecked<uint8>(EnumClass->GetValueByIndex(ComboBoxItems.IndexOfByKey(Selection)));
297     Вызывает PropertyHandle->SetValue(NewEnumValue)
```

<a id="sym-136996"></a>

## FAnimationStateEntryCustomization::GenerateEnumComboBoxItems

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 303 · function

```
void FAnimationStateEntryCustomization::GenerateEnumComboBoxItems()
```

AST · строки 303–319

```
305 Если (UEnum* EnumClass = GetStateEnumClass(ProcessorPropertyHandle))
307   Если (EnumClass != CachedComboBoxEnumClass)
309     Вызывает ComboBoxItems.Empty()
310     Объявляет — const int32 NumEnums = EnumClass->NumEnums();
311     Цикл — for (int32 Index = 0; Index < NumEnums; ++Index)
313       Вызывает ComboBoxItems.Add(MakeShareable(new FString(EnumClass->GetDisplayNameTextByIndex(Index).ToString())))
316     Записывает в CachedComboBoxEnumClass значение EnumClass
```

<a id="sym-136997"></a>

## GetStateEnumClass

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 321 · function

```
UEnum * GetStateEnumClass(const TSharedPtr<IPropertyHandle> & InProperty)
```

AST · строки 321–337

```
323 Объявляет — UObject* EnumObject = nullptr;
324 Если (InProperty.IsValid())
326   Объявляет — UObject* ProcessorObject = nullptr;
327   Вызывает InProperty->GetValue(ProcessorObject)
328   Объявляет — UClass* ProcessorClass = Cast<UClass>(ProcessorObject);
329   Если (ProcessorClass)
331     Объявляет — UAnimationSharingStateProcessor* Processor = ProcessorClass->GetDefaultObject<UAnimationSharingStateProcessor>();
332     Возвращает Processor->GetAnimationStateEnum()
336 Возвращает nullptr
```

<a id="sym-136998"></a>

## FAnimationSetupCustomization::MakeInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 339 · function

```
TSharedRef<IPropertyTypeCustomization> FAnimationSetupCustomization::MakeInstance()
```

AST · строки 339–342

```
341 Возвращает MakeShareable(new FAnimationSetupCustomization())
```

<a id="sym-136999"></a>

## FAnimationSetupCustomization::CustomizeHeader

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 344 · function

```
void FAnimationSetupCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 344–379

```
346 Объявляет — const FName AnimSequencePropertyName = GET_MEMBER_NAME_CHECKED(FAnimationSetup, AnimSequence);
347 Записывает в AnimSequencePropertyHandle значение PropertyHandle->GetChildHandle(AnimSequencePropertyName)
349 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ // Show the name of the asset or actor SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text_Lambda([this]() -> FText { if (AnimSequencePropertyHandle.IsValid()) { FText PropertyValueAsName; if (AnimSequencePropertyHandle->GetValueAsFormattedText(PropertyValueAsName) == FPropertyAccess::Success) { return PropertyValueAsName; } } return LOCTEXT("None", "None"); }) ] ]
```

<a id="sym-137000"></a>

## FAnimationSetupCustomization::CustomizeHeader::__anon28fa4aa30702

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 361 · function

```
FText FAnimationSetupCustomization::CustomizeHeader::__anon28fa4aa30702()
```

Лямбда AST · строки 361–372

```
360 Захват лямбды — [this]
362 Если (AnimSequencePropertyHandle.IsValid())
364   Объявляет — FText PropertyValueAsName;
365   Если (AnimSequencePropertyHandle->GetValueAsFormattedText(PropertyValueAsName) == FPropertyAccess::Success)
367     Возвращает PropertyValueAsName
371 Возвращает LOCTEXT("None", "None")
```


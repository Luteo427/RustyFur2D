# Записи 415001–416000

[По модулям](README.md) · [Предыдущий том](symbols-0415.md) · [Следующий том](symbols-0417.md)

<a id="sym-415001"></a>

## UInterchangeMeshBundleNode::IsSkinnedMeshBundle

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 62 · prototype

```
UE_API bool UInterchangeMeshBundleNode::IsSkinnedMeshBundle() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414409)

Комментарий исходника

```
Returns true if this bundle has a valid skeleton dependency, meaning it represents skinned meshes.
```

<a id="sym-415002"></a>

## UInterchangeMeshBundleNode::GetAllMeshNodesAndTransforms

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 66 · prototype

```
UE_API void UInterchangeMeshBundleNode::GetAllMeshNodesAndTransforms(TMap<FString,TArray<FTransform>> & OutMeshNodeToTransforms) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414410)

Комментарий исходника

```
Separate C++ only functions as the signature is not valid for a UFUNCTION
```

<a id="sym-415003"></a>

## UInterchangeMeshBundleNode::SetAllMeshNodesAndTransforms

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 67 · prototype

```
UE_API void UInterchangeMeshBundleNode::SetAllMeshNodesAndTransforms(const TMap<FString,TArray<FTransform>> & InMeshNodeToTransforms)
```

[Разбор связанной реализации](symbols-0415.md#sym-414411)

<a id="sym-415004"></a>

## UInterchangeMeshBundleNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 70 · prototype

```
UInterchangeMeshBundleNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SkeletonDependencyUid)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415005"></a>

## UInterchangeMeshLODContainerNode::UInterchangeMeshLODContainerNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 24 · prototype

```
UE_API UInterchangeMeshLODContainerNode::UInterchangeMeshLODContainerNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414413)

<a id="sym-415006"></a>

## UInterchangeMeshLODContainerNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 26 · prototype

```
UE_API FString UInterchangeMeshLODContainerNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414414)

<a id="sym-415007"></a>

## UInterchangeMeshLODContainerNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 28 · prototype

```
UE_API FName UInterchangeMeshLODContainerNode::GetIconName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414415)

<a id="sym-415008"></a>

## UInterchangeMeshLODContainerNode::Serialize

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 30 · function

```
void UInterchangeMeshLODContainerNode::Serialize(FArchive & Ar)
```

AST · строки 30–38

```
32 Вызывает Super::Serialize(Ar)
34 Если (Ar.IsLoading() && bIsInitialized)
36   Вызывает LODMeshDataPerLODIndices.RebuildCache()
```

<a id="sym-415009"></a>

## UInterchangeMeshLODContainerNode::AddMeshLODNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 43 · prototype

```
UE_API bool UInterchangeMeshLODContainerNode::AddMeshLODNodeUid(const FString & MeshLODNodeUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414416)

Комментарий исходника

```
Deprecated functions
```

<a id="sym-415010"></a>

## UInterchangeMeshLODContainerNode::GetMeshLODNodeUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 47 · prototype

```
UE_API void UInterchangeMeshLODContainerNode::GetMeshLODNodeUids(TArray<FString> & OutMeshLODNodeUid) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414417)

<a id="sym-415011"></a>

## UInterchangeMeshLODContainerNode::RemoveMeshLODNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 51 · prototype

```
UE_API bool UInterchangeMeshLODContainerNode::RemoveMeshLODNodeUid(const FString & MeshLODNodeUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414418)

<a id="sym-415012"></a>

## UInterchangeMeshLODContainerNode::ResetMeshLODNodeUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 54 · prototype

```
UE_API bool UInterchangeMeshLODContainerNode::ResetMeshLODNodeUids()
```

[Разбор связанной реализации](symbols-0415.md#sym-414419)

<a id="sym-415013"></a>

## UInterchangeMeshLODContainerNode::AddMeshForLODIndex

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 57 · prototype

```
UE_API bool UInterchangeMeshLODContainerNode::AddMeshForLODIndex(const int32 LODIndex,const FString & MeshUid,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0415.md#sym-414422)

<a id="sym-415014"></a>

## UInterchangeMeshLODContainerNode::GetLODMeshDataPerLODIndices

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 63 · prototype

```
UE_API void UInterchangeMeshLODContainerNode::GetLODMeshDataPerLODIndices(TMap<int32,TArray<FInterchangeLODMeshData>> & OutLODMeshesPerLODIndices) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414420)

Комментарий исходника

```
Gets all LOD Meshes (MeshUID+Transform) per LOD Indices.
We only use the MeshUid and Transform attributes from FInterchangeLODMeshData.
```

<a id="sym-415015"></a>

## UInterchangeMeshLODContainerNode::GetAllReferencedMeshUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 66 · prototype

```
UE_API void UInterchangeMeshLODContainerNode::GetAllReferencedMeshUids(TSet<FString> & OutMeshUids) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414421)

<a id="sym-415016"></a>

## UInterchangeMeshLODContainerNode::ValidateMorphTargets

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 72 · prototype

```
UE_API void UInterchangeMeshLODContainerNode::ValidateMorphTargets(UInterchangeBaseNodeContainer * NodeContainer,const TMap<int32,TArray<FInterchangeLODMeshData>> & LODMeshesPerLODIndices) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414423)

Комментарий исходника

```
Validates that all MorphTargets used by LOD Index X are present and used by LOD Index X-1.
In case the validation failed we report warning.
```

<a id="sym-415017"></a>

## UInterchangeMeshLODContainerNode::CheckForLODPattern

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 78 · prototype

```
UE_API bool UInterchangeMeshLODContainerNode::CheckForLODPattern(const FString & Candidate,int32 & LODIndex,FString & LODContainerName,FString & ErrorString)
```

[Разбор связанной реализации](symbols-0415.md#sym-414424)

Комментарий исходника

```
Supported LOD Pattern: "LODx_Name", where xx is a number and the Name is the LOD Container/Group's name.
```

<a id="sym-415018"></a>

## UInterchangeMeshLODContainerNode::MakeMeshLODContainerUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshLODContainerNode.h, строка 80 · prototype

```
UE_API FString UInterchangeMeshLODContainerNode::MakeMeshLODContainerUid(const FString & OriginalUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414425)

<a id="sym-415019"></a>

## UE::Interchange::FMeshNodeStaticData::PayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 21 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FMeshNodeStaticData::PayLoadKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414426)

<a id="sym-415020"></a>

## UE::Interchange::FMeshNodeStaticData::PayLoadTypeKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 22 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FMeshNodeStaticData::PayLoadTypeKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414427)

<a id="sym-415021"></a>

## UE::Interchange::FMeshNodeStaticData::IsSkinnedMeshKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 23 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FMeshNodeStaticData::IsSkinnedMeshKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414428)

<a id="sym-415022"></a>

## UE::Interchange::FMeshNodeStaticData::IsMorphTargetKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 24 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FMeshNodeStaticData::IsMorphTargetKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414429)

<a id="sym-415023"></a>

## UE::Interchange::FMeshNodeStaticData::MorphTargetNameKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 25 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FMeshNodeStaticData::MorphTargetNameKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414430)

<a id="sym-415024"></a>

## UE::Interchange::FMeshNodeStaticData::GetSkeletonDependenciesKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 26 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FMeshNodeStaticData::GetSkeletonDependenciesKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414431)

<a id="sym-415025"></a>

## UE::Interchange::FMeshNodeStaticData::GetMorphTargetDependenciesKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 27 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FMeshNodeStaticData::GetMorphTargetDependenciesKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414432)

<a id="sym-415026"></a>

## UE::Interchange::FMeshNodeStaticData::GetSceneInstancesUidsKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 28 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FMeshNodeStaticData::GetSceneInstancesUidsKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414433)

<a id="sym-415027"></a>

## UE::Interchange::FMeshNodeStaticData::GetSlotMaterialDependenciesKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 29 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FMeshNodeStaticData::GetSlotMaterialDependenciesKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414434)

<a id="sym-415028"></a>

## UE::Interchange::FMeshNodeStaticData::GetAssemblyPartDependenciesKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 30 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FMeshNodeStaticData::GetAssemblyPartDependenciesKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414435)

<a id="sym-415029"></a>

## FInterchangeMeshPayLoadKey::FInterchangeMeshPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 63 · function

```
FInterchangeMeshPayLoadKey::FInterchangeMeshPayLoadKey()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-415030"></a>

## FInterchangeMeshPayLoadKey::FInterchangeMeshPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 65 · function

```
FInterchangeMeshPayLoadKey::FInterchangeMeshPayLoadKey(const FString & InUniqueId,const EInterchangeMeshPayLoadType & InType)
```

AST · строки 65–69

```
66 Инициализирует — : UniqueId(InUniqueId) , Type(InType)
68 Пустое тело функции.
```

<a id="sym-415031"></a>

## FInterchangeMeshPayLoadKey::FInterchangeMeshPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 71 · function

```
FInterchangeMeshPayLoadKey::FInterchangeMeshPayLoadKey(const FString & InUniqueId,int32 InFrameNumber)
```

AST · строки 71–76

```
72 Инициализирует — : UniqueId(InUniqueId) , Type(EInterchangeMeshPayLoadType::ANIMATED) , FrameNumber(InFrameNumber)
75 Пустое тело функции.
```

<a id="sym-415032"></a>

## FInterchangeMeshPayLoadKey::operator ==

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 78 · function

```
bool FInterchangeMeshPayLoadKey::operator ==(const FInterchangeMeshPayLoadKey & Other) const
```

AST · строки 78–81

```
80 Возвращает UniqueId.Equals(Other.UniqueId) && Type == Other.Type && FrameNumber == Other.FrameNumber
```

<a id="sym-415033"></a>

## FInterchangeMeshPayLoadKey::GetTransformString

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 84 · function

```
FString FInterchangeMeshPayLoadKey::GetTransformString(const FTransform & Transform)
```

AST · строки 84–90

```
86 Объявляет — const FQuat R(Transform.GetRotation());
87 Объявляет — const FVector TT(Transform.GetTranslation());
88 Объявляет — const FVector S(Transform.GetScale3D());
89 Возвращает FString::Printf(TEXT("%.5f,%.5f,%.5f|%.5f,%.5f,%.5f,%.5f|%.5f,%.5f,%.5f"), TT.X, TT.Y, TT.Z, R.X, R.Y, R.Z, R.W, S.X, S.Y, S.Z)
```

<a id="sym-415034"></a>

## GetTypeHash

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 92 · function

```
uint32 GetTypeHash(const FInterchangeMeshPayLoadKey & InterchangeMeshPayLoadKey)
```

AST · строки 92–95

```
94 Возвращает GetTypeHash(InterchangeMeshPayLoadKey.UniqueId + FString::FromInt(static_cast<int32>(InterchangeMeshPayLoadKey.Type)) + FString::FromInt(InterchangeMeshPayLoadKey.FrameNumber))
```

<a id="sym-415035"></a>

## UInterchangeMeshNode::UInterchangeMeshNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 105 · prototype

```
UE_API UInterchangeMeshNode::UInterchangeMeshNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414436)

<a id="sym-415036"></a>

## UInterchangeMeshNode::GetKeyDisplayName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 108 · prototype

```
UE_API FString UInterchangeMeshNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414437)

<a id="sym-415037"></a>

## UInterchangeMeshNode::GetAttributeCategory

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 110 · prototype

```
UE_API FString UInterchangeMeshNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414438)

<a id="sym-415038"></a>

## UInterchangeMeshNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 116 · prototype

```
UE_API FString UInterchangeMeshNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414439)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-415039"></a>

## UInterchangeMeshNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 121 · prototype

```
UE_API FName UInterchangeMeshNode::GetIconName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414440)

Комментарий исходника

```
Icon names are created by adding "InterchangeIcon_" in front of the specialized type. If there is no special type, the function will return NAME_None, which will use the default icon.
```

<a id="sym-415040"></a>

## UInterchangeMeshNode::Serialize

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 126 · function

```
void UInterchangeMeshNode::Serialize(FArchive & Ar)
```

AST · строки 126–134

```
128 Вызывает Super::Serialize(Ar)
130 Если (Ar.IsLoading() && bIsInitialized)
132   Вызывает SlotMaterialDependencies.RebuildCache()
```

<a id="sym-415041"></a>

## UInterchangeMeshNode::IsSkinnedMesh

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 140 · prototype

```
UE_API bool UInterchangeMeshNode::IsSkinnedMesh() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414441)

Комментарий исходника

```
Return true if this node represents a skinned mesh.
```

<a id="sym-415042"></a>

## UInterchangeMeshNode::SetSkinnedMesh

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 146 · prototype

```
UE_API bool UInterchangeMeshNode::SetSkinnedMesh(const bool bIsSkinnedMesh)
```

[Разбор связанной реализации](symbols-0415.md#sym-414442)

Комментарий исходника

```
Set the IsSkinnedMesh attribute to determine whether this node represents a skinned mesh.
```

<a id="sym-415043"></a>

## UInterchangeMeshNode::IsMorphTarget

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 152 · prototype

```
UE_API bool UInterchangeMeshNode::IsMorphTarget() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414443)

Комментарий исходника

```
Return true if this node represents a morph target.
```

<a id="sym-415044"></a>

## UInterchangeMeshNode::SetMorphTarget

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 158 · prototype

```
UE_API bool UInterchangeMeshNode::SetMorphTarget(const bool bIsMorphTarget)
```

[Разбор связанной реализации](symbols-0415.md#sym-414444)

Комментарий исходника

```
Set the IsMorphTarget attribute to determine whether this node represents a morph target.
```

<a id="sym-415045"></a>

## UInterchangeMeshNode::GetMorphTargetName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 165 · prototype

```
UE_API bool UInterchangeMeshNode::GetMorphTargetName(FString & OutMorphTargetName) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414445)

Комментарий исходника

```
Get the morph target name.
Return true if we successfully retrieved the MorphTargetName attribute.
```

<a id="sym-415046"></a>

## UInterchangeMeshNode::SetMorphTargetName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 171 · prototype

```
UE_API bool UInterchangeMeshNode::SetMorphTargetName(const FString & MorphTargetName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414446)

Комментарий исходника

```
Set the MorphTargetName attribute to determine the name of the morph target.
```

<a id="sym-415047"></a>

## UInterchangeMeshNode::GetPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 173 · prototype

```
UE_API const TOptional<FInterchangeMeshPayLoadKey> UInterchangeMeshNode::GetPayLoadKey() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414447)

<a id="sym-415048"></a>

## UInterchangeMeshNode::SetPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 176 · prototype

```
UE_API void UInterchangeMeshNode::SetPayLoadKey(const FString & PayLoadKey,const EInterchangeMeshPayLoadType & PayLoadType)
```

[Разбор связанной реализации](symbols-0415.md#sym-414448)

<a id="sym-415049"></a>

## UInterchangeMeshNode::GetCustomVertexCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 180 · prototype

```
UE_API bool UInterchangeMeshNode::GetCustomVertexCount(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414449)

Комментарий исходника

```
Query the vertex count of this mesh. Return false if the attribute was not set.
```

<a id="sym-415050"></a>

## UInterchangeMeshNode::SetCustomVertexCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 184 · prototype

```
UE_API bool UInterchangeMeshNode::SetCustomVertexCount(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414450)

Комментарий исходника

```
Set the vertex count of this mesh. Return false if the attribute could not be set.
```

<a id="sym-415051"></a>

## UInterchangeMeshNode::GetCustomPolygonCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 188 · prototype

```
UE_API bool UInterchangeMeshNode::GetCustomPolygonCount(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414451)

Комментарий исходника

```
Query the polygon count of this mesh. Return false if the attribute was not set.
```

<a id="sym-415052"></a>

## UInterchangeMeshNode::SetCustomPolygonCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 192 · prototype

```
UE_API bool UInterchangeMeshNode::SetCustomPolygonCount(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414452)

Комментарий исходника

```
Set the polygon count of this mesh. Return false if the attribute could not be set.
```

<a id="sym-415053"></a>

## UInterchangeMeshNode::GetCustomBoundingBox

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 196 · prototype

```
UE_API bool UInterchangeMeshNode::GetCustomBoundingBox(FBox & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414453)

Комментарий исходника

```
Query the bounding box of this mesh. Return false if the attribute was not set.
```

<a id="sym-415054"></a>

## UInterchangeMeshNode::SetCustomBoundingBox

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 200 · prototype

```
UE_API bool UInterchangeMeshNode::SetCustomBoundingBox(const FBox & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414454)

Комментарий исходника

```
Set the bounding box of this mesh. Return false if the attribute could not be set.
```

<a id="sym-415055"></a>

## UInterchangeMeshNode::GetCustomHasVertexNormal

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 204 · prototype

```
UE_API bool UInterchangeMeshNode::GetCustomHasVertexNormal(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414455)

Комментарий исходника

```
Query whether this mesh has vertex normals. Return false if the attribute was not set.
```

<a id="sym-415056"></a>

## UInterchangeMeshNode::SetCustomHasVertexNormal

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 208 · prototype

```
UE_API bool UInterchangeMeshNode::SetCustomHasVertexNormal(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414456)

Комментарий исходника

```
Set the vertex normal attribute of this mesh. Return false if the attribute could not be set.
```

<a id="sym-415057"></a>

## UInterchangeMeshNode::GetCustomHasVertexBinormal

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 212 · prototype

```
UE_API bool UInterchangeMeshNode::GetCustomHasVertexBinormal(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414457)

Комментарий исходника

```
Query whether this mesh has vertex bi-normals. Return false if the attribute was not set.
```

<a id="sym-415058"></a>

## UInterchangeMeshNode::SetCustomHasVertexBinormal

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 216 · prototype

```
UE_API bool UInterchangeMeshNode::SetCustomHasVertexBinormal(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414458)

Комментарий исходника

```
Set the vertex bi-normal attribute of this mesh. Return false if the attribute could not be set.
```

<a id="sym-415059"></a>

## UInterchangeMeshNode::GetCustomHasVertexTangent

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 220 · prototype

```
UE_API bool UInterchangeMeshNode::GetCustomHasVertexTangent(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414459)

Комментарий исходника

```
Query whether this mesh has vertex tangents. Return false if the attribute was not set.
```

<a id="sym-415060"></a>

## UInterchangeMeshNode::SetCustomHasVertexTangent

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 224 · prototype

```
UE_API bool UInterchangeMeshNode::SetCustomHasVertexTangent(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414460)

Комментарий исходника

```
Set the vertex tangent attribute of this mesh. Return false if the attribute could not be set.
```

<a id="sym-415061"></a>

## UInterchangeMeshNode::GetCustomHasSmoothGroup

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 228 · prototype

```
UE_API bool UInterchangeMeshNode::GetCustomHasSmoothGroup(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414461)

Комментарий исходника

```
Query whether this mesh has smoothing groups. Return false if the attribute was not set.
```

<a id="sym-415062"></a>

## UInterchangeMeshNode::SetCustomHasSmoothGroup

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 232 · prototype

```
UE_API bool UInterchangeMeshNode::SetCustomHasSmoothGroup(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414462)

Комментарий исходника

```
Set the smoothing group attribute of this mesh. Return false if the attribute could not be set.
```

<a id="sym-415063"></a>

## UInterchangeMeshNode::GetCustomHasVertexColor

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 236 · prototype

```
UE_API bool UInterchangeMeshNode::GetCustomHasVertexColor(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414463)

Комментарий исходника

```
Query whether this mesh has vertex colors. Return false if the attribute was not set.
```

<a id="sym-415064"></a>

## UInterchangeMeshNode::SetCustomHasVertexColor

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 240 · prototype

```
UE_API bool UInterchangeMeshNode::SetCustomHasVertexColor(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414464)

Комментарий исходника

```
Set the vertex color attribute of this mesh. Return false if the attribute could not be set.
```

<a id="sym-415065"></a>

## UInterchangeMeshNode::GetCustomUVCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 244 · prototype

```
UE_API bool UInterchangeMeshNode::GetCustomUVCount(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414465)

Комментарий исходника

```
Query the UV count of this mesh. Return false if the attribute was not set.
```

<a id="sym-415066"></a>

## UInterchangeMeshNode::SetCustomUVCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 248 · prototype

```
UE_API bool UInterchangeMeshNode::SetCustomUVCount(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414466)

Комментарий исходника

```
Set the UV count attribute of this mesh. Return false if the attribute could not be set.
```

<a id="sym-415067"></a>

## UInterchangeMeshNode::GetSkeletonDependeciesCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 254 · prototype

```
UE_API int32 UInterchangeMeshNode::GetSkeletonDependeciesCount() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414467)

Комментарий исходника

```
Retrieve the number of skeleton dependencies for this object.
```

<a id="sym-415068"></a>

## UInterchangeMeshNode::GetSkeletonDependencies

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 260 · prototype

```
UE_API void UInterchangeMeshNode::GetSkeletonDependencies(TArray<FString> & OutDependencies) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414468)

Комментарий исходника

```
Retrieve the skeleton dependency for this object.
```

<a id="sym-415069"></a>

## UInterchangeMeshNode::GetSkeletonDependency

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 266 · prototype

```
UE_API void UInterchangeMeshNode::GetSkeletonDependency(const int32 Index,FString & OutDependency) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414469)

Комментарий исходника

```
Retrieve the specified skeleton dependency for this object.
```

<a id="sym-415070"></a>

## UInterchangeMeshNode::SetSkeletonDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 272 · prototype

```
UE_API bool UInterchangeMeshNode::SetSkeletonDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414470)

Комментарий исходника

```
Add the specified skeleton dependency to this object.
```

<a id="sym-415071"></a>

## UInterchangeMeshNode::RemoveSkeletonDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 278 · prototype

```
UE_API bool UInterchangeMeshNode::RemoveSkeletonDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414471)

Комментарий исходника

```
Remove the specified skeleton dependency from this object.
```

<a id="sym-415072"></a>

## UInterchangeMeshNode::GetMorphTargetDependeciesCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 284 · prototype

```
UE_API int32 UInterchangeMeshNode::GetMorphTargetDependeciesCount() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414472)

Комментарий исходника

```
Retrieve the number of morph target dependencies for this object.
```

<a id="sym-415073"></a>

## UInterchangeMeshNode::GetMorphTargetDependencies

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 290 · prototype

```
UE_API void UInterchangeMeshNode::GetMorphTargetDependencies(TArray<FString> & OutDependencies) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414473)

Комментарий исходника

```
Retrieve all morph target dependencies for this object.
```

<a id="sym-415074"></a>

## UInterchangeMeshNode::GetMorphTargetDependency

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 296 · prototype

```
UE_API void UInterchangeMeshNode::GetMorphTargetDependency(const int32 Index,FString & OutDependency) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414474)

Комментарий исходника

```
Retrieve the specified morph target dependency for this object.
```

<a id="sym-415075"></a>

## UInterchangeMeshNode::SetMorphTargetDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 302 · prototype

```
UE_API bool UInterchangeMeshNode::SetMorphTargetDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414475)

Комментарий исходника

```
Add the specified morph target dependency to this object.
```

<a id="sym-415076"></a>

## UInterchangeMeshNode::RemoveMorphTargetDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 308 · prototype

```
UE_API bool UInterchangeMeshNode::RemoveMorphTargetDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414476)

Комментарий исходника

```
Remove the specified morph target dependency from this object.
```

<a id="sym-415077"></a>

## UInterchangeMeshNode::GetSceneInstanceUidsCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 314 · prototype

```
UE_API int32 UInterchangeMeshNode::GetSceneInstanceUidsCount() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414477)

Комментарий исходника

```
Retrieve the number of scene nodes instancing this mesh.
```

<a id="sym-415078"></a>

## UInterchangeMeshNode::GetSceneInstanceUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 320 · prototype

```
UE_API void UInterchangeMeshNode::GetSceneInstanceUids(TArray<FString> & OutDependencies) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414478)

Комментарий исходника

```
Retrieve the asset instances this scene node refers to.
```

<a id="sym-415079"></a>

## UInterchangeMeshNode::GetSceneInstanceUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 326 · prototype

```
UE_API void UInterchangeMeshNode::GetSceneInstanceUid(const int32 Index,FString & OutDependency) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414479)

Комментарий исходника

```
Retrieve the asset instance this scene node refers to.
```

<a id="sym-415080"></a>

## UInterchangeMeshNode::SetSceneInstanceUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 332 · prototype

```
UE_API bool UInterchangeMeshNode::SetSceneInstanceUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414480)

Комментарий исходника

```
Add the specified asset instance this scene node refers to.
```

<a id="sym-415081"></a>

## UInterchangeMeshNode::RemoveSceneInstanceUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 338 · prototype

```
UE_API bool UInterchangeMeshNode::RemoveSceneInstanceUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414481)

Комментарий исходника

```
Remove the specified asset instance this scene node refers to.
```

<a id="sym-415082"></a>

## UInterchangeMeshNode::GetSlotMaterialDependencies

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 344 · prototype

```
UE_API void UInterchangeMeshNode::GetSlotMaterialDependencies(TMap<FString,FString> & OutMaterialDependencies) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414482)

Комментарий исходника

```
Retrieve the correspondence table between slot names and assigned materials for this object.
```

<a id="sym-415083"></a>

## UInterchangeMeshNode::GetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 350 · prototype

```
UE_API bool UInterchangeMeshNode::GetSlotMaterialDependencyUid(const FString & SlotName,FString & OutMaterialDependency) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414483)

Комментарий исходника

```
Retrieve the specified Material dependency for a given slot of this object.
```

<a id="sym-415084"></a>

## UInterchangeMeshNode::SetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 356 · prototype

```
UE_API bool UInterchangeMeshNode::SetSlotMaterialDependencyUid(const FString & SlotName,const FString & MaterialDependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414484)

Комментарий исходника

```
Add the specified Material dependency to a specific slot name of this object.
```

<a id="sym-415085"></a>

## UInterchangeMeshNode::RemoveSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 362 · prototype

```
UE_API bool UInterchangeMeshNode::RemoveSlotMaterialDependencyUid(const FString & SlotName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414485)

Комментарий исходника

```
Remove the Material dependency associated with the given slot name from this object.
```

<a id="sym-415086"></a>

## UInterchangeMeshNode::GetAssemblyPartDependenciesCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 368 · prototype

```
UE_API int32 UInterchangeMeshNode::GetAssemblyPartDependenciesCount() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414486)

Комментарий исходника

```
Retrieve the number of Nanite assembly part dependencies for this object.
```

<a id="sym-415087"></a>

## UInterchangeMeshNode::GetAssemblyPartDependencies

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 374 · prototype

```
UE_API void UInterchangeMeshNode::GetAssemblyPartDependencies(TArray<FString> & OutDependencies) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414487)

Комментарий исходника

```
Retrieve the Nanite assembly part dependencies for this object.
```

<a id="sym-415088"></a>

## UInterchangeMeshNode::GetAssemblyPartDependency

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 380 · prototype

```
UE_API void UInterchangeMeshNode::GetAssemblyPartDependency(const int32 Index,FString & OutDependency) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414488)

Комментарий исходника

```
Retrieve the specified Nanite assembly part dependency for this object.
```

<a id="sym-415089"></a>

## UInterchangeMeshNode::AddAssemblyPartDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 386 · prototype

```
UE_API bool UInterchangeMeshNode::AddAssemblyPartDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414489)

Комментарий исходника

```
Add the specified Nanite assembly part dependency to this object.
```

<a id="sym-415090"></a>

## UInterchangeMeshNode::RemoveAssemblyPartDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 392 · prototype

```
UE_API bool UInterchangeMeshNode::RemoveAssemblyPartDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414490)

Комментарий исходника

```
Remove the specified Nanite assembly part dependency from this object.
```

<a id="sym-415091"></a>

## UInterchangeMeshNode::GetCustomCollisionType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 400 · prototype

```
UE_API bool UInterchangeMeshNode::GetCustomCollisionType(EInterchangeMeshCollision & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414491)

Комментарий исходника

```
Get the type of collision shapes we should generate from this mesh.
Note: This is a separate mechanism from the FBX-style collision shape name prefixes. For now, these
collision shapes will only be used for the static mesh generated from this very same Mesh node
```

<a id="sym-415092"></a>

## UInterchangeMeshNode::SetCustomCollisionType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 404 · prototype

```
UE_API bool UInterchangeMeshNode::SetCustomCollisionType(EInterchangeMeshCollision AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414492)

Комментарий исходника

```
Set the type of collision shapes we should generate from this mesh
```

<a id="sym-415093"></a>

## UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 407 · prototype

```
UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(VertexCount)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415094"></a>

## UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 408 · prototype

```
UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(PolygonCount)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415095"></a>

## UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 409 · prototype

```
UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(BoundingBox)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415096"></a>

## UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 410 · prototype

```
UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(HasVertexNormal)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415097"></a>

## UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 411 · prototype

```
UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(HasVertexBinormal)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415098"></a>

## UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 412 · prototype

```
UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(HasVertexTangent)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415099"></a>

## UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 413 · prototype

```
UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(HasSmoothGroup)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415100"></a>

## UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 414 · prototype

```
UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(HasVertexColor)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415101"></a>

## UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 415 · prototype

```
UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(UVCount)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415102"></a>

## UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 416 · prototype

```
UInterchangeMeshNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(CollisionType)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415103"></a>

## UInterchangeGeometryCacheNode::UInterchangeGeometryCacheNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 433 · prototype

```
UE_API UInterchangeGeometryCacheNode::UInterchangeGeometryCacheNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414493)

<a id="sym-415104"></a>

## UInterchangeGeometryCacheNode::GetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 437 · prototype

```
UE_API bool UInterchangeGeometryCacheNode::GetCustomStartFrame(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414494)

Комментарий исходника

```
Query the start frame of the animated mesh. Return false if the attribute was not set.
```

<a id="sym-415105"></a>

## UInterchangeGeometryCacheNode::SetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 441 · prototype

```
UE_API bool UInterchangeGeometryCacheNode::SetCustomStartFrame(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414495)

Комментарий исходника

```
Set the start frame of the animated mesh. Return false if the attribute could not be set.
```

<a id="sym-415106"></a>

## UInterchangeGeometryCacheNode::GetCustomEndFrame

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 445 · prototype

```
UE_API bool UInterchangeGeometryCacheNode::GetCustomEndFrame(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414496)

Комментарий исходника

```
Query the end frame of the animated mesh. Return false if the attribute was not set.
```

<a id="sym-415107"></a>

## UInterchangeGeometryCacheNode::SetCustomEndFrame

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 449 · prototype

```
UE_API bool UInterchangeGeometryCacheNode::SetCustomEndFrame(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414497)

Комментарий исходника

```
Set the end frame of the animated mesh. Return false if the attribute could not be set.
```

<a id="sym-415108"></a>

## UInterchangeGeometryCacheNode::GetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 453 · prototype

```
UE_API bool UInterchangeGeometryCacheNode::GetCustomFrameRate(double & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414498)

Комментарий исходника

```
Query the frame rate of the animated mesh. Return false if the attribute was not set.
```

<a id="sym-415109"></a>

## UInterchangeGeometryCacheNode::SetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 457 · prototype

```
UE_API bool UInterchangeGeometryCacheNode::SetCustomFrameRate(const double & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414499)

Комментарий исходника

```
Set the frame rate of the animated mesh. Return false if the attribute could not be set.
```

<a id="sym-415110"></a>

## UInterchangeGeometryCacheNode::GetCustomHasConstantTopology

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 461 · prototype

```
UE_API bool UInterchangeGeometryCacheNode::GetCustomHasConstantTopology(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414500)

Комментарий исходника

```
Query whether this animated mesh has constant topoplogy. Return false if the attribute was not set.
```

<a id="sym-415111"></a>

## UInterchangeGeometryCacheNode::SetCustomHasConstantTopology

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 465 · prototype

```
UE_API bool UInterchangeGeometryCacheNode::SetCustomHasConstantTopology(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414501)

Комментарий исходника

```
Set the constant topology attribute of this animated mesh. Return false if the attribute could not be set.
```

<a id="sym-415112"></a>

## UInterchangeGeometryCacheNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 468 · prototype

```
UInterchangeGeometryCacheNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(StartFrame)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415113"></a>

## UInterchangeGeometryCacheNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 469 · prototype

```
UInterchangeGeometryCacheNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(EndFrame)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415114"></a>

## UInterchangeGeometryCacheNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 470 · prototype

```
UInterchangeGeometryCacheNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(FrameRate)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415115"></a>

## UInterchangeGeometryCacheNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshNode.h, строка 471 · prototype

```
UInterchangeGeometryCacheNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(HasConstantTopology)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415116"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeNodesModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInterchangeNodes,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-415117"></a>

## IInterchangeNodesModule::Get

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeNodesModule.h, строка 25 · function

```
IInterchangeNodesModule & IInterchangeNodesModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked< IInterchangeNodesModule >( "InterchangeNodes" )
```

<a id="sym-415118"></a>

## IInterchangeNodesModule::IsAvailable

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeNodesModule.h, строка 35 · function

```
bool IInterchangeNodesModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "InterchangeNodes" )
```

<a id="sym-415119"></a>

## UInterchangeSceneComponentNode::UInterchangeSceneComponentNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 21 · prototype

```
UE_API UInterchangeSceneComponentNode::UInterchangeSceneComponentNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414508)

<a id="sym-415120"></a>

## UInterchangeSceneComponentNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 26 · prototype

```
UE_API FString UInterchangeSceneComponentNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414509)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-415121"></a>

## UInterchangeSceneComponentNode::AddComponentUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 30 · prototype

```
UE_API bool UInterchangeSceneComponentNode::AddComponentUid(const FString & ComponentUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414510)

<a id="sym-415122"></a>

## UInterchangeSceneComponentNode::GetComponentUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 33 · prototype

```
UE_API void UInterchangeSceneComponentNode::GetComponentUids(TArray<FString> & OutComponentUids) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414511)

<a id="sym-415123"></a>

## UInterchangeSceneComponentNode::GetCustomLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 37 · prototype

```
UE_API bool UInterchangeSceneComponentNode::GetCustomLocalTransform(FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414512)

<a id="sym-415124"></a>

## UInterchangeSceneComponentNode::SetCustomLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 40 · prototype

```
UE_API bool UInterchangeSceneComponentNode::SetCustomLocalTransform(const FTransform & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414513)

<a id="sym-415125"></a>

## UInterchangeSceneComponentNode::GetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 44 · prototype

```
UE_API bool UInterchangeSceneComponentNode::GetCustomComponentVisibility(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414514)

<a id="sym-415126"></a>

## UInterchangeSceneComponentNode::SetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 47 · prototype

```
UE_API bool UInterchangeSceneComponentNode::SetCustomComponentVisibility(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414515)

<a id="sym-415127"></a>

## UInterchangeSceneComponentNode::GetParentSceneNodeAndTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 52 · prototype

```
UE_API const UInterchangeSceneNode * UInterchangeSceneComponentNode::GetParentSceneNodeAndTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,FTransform & SceneNodeTransform,bool bForceRecache=false) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414516)

Комментарий исходника

```
Get's the SceneNode that the SceneComponentNode belongs to, also calculates the GlobalTransform within the SceneNode space.
```

<a id="sym-415128"></a>

## UInterchangeInstancedStaticMeshComponentNode::UInterchangeInstancedStaticMeshComponentNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 75 · prototype

```
UE_API UInterchangeInstancedStaticMeshComponentNode::UInterchangeInstancedStaticMeshComponentNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414518)

<a id="sym-415129"></a>

## UInterchangeInstancedStaticMeshComponentNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 80 · prototype

```
UE_API FString UInterchangeInstancedStaticMeshComponentNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414517)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-415130"></a>

## UInterchangeInstancedStaticMeshComponentNode::AddInstanceTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 83 · prototype

```
UE_API void UInterchangeInstancedStaticMeshComponentNode::AddInstanceTransform(const FTransform & InstanceTransform)
```

[Разбор связанной реализации](symbols-0415.md#sym-414519)

<a id="sym-415131"></a>

## UInterchangeInstancedStaticMeshComponentNode::AddInstanceTransforms

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 85 · prototype

```
UE_API void UInterchangeInstancedStaticMeshComponentNode::AddInstanceTransforms(const TArray<FTransform> & InInstanceTransforms)
```

[Разбор связанной реализации](symbols-0415.md#sym-414520)

<a id="sym-415132"></a>

## UInterchangeInstancedStaticMeshComponentNode::GetInstanceTransforms

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 88 · prototype

```
UE_API void UInterchangeInstancedStaticMeshComponentNode::GetInstanceTransforms(TArray<FTransform> & OutInstanceTransforms) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414521)

<a id="sym-415133"></a>

## UInterchangeInstancedStaticMeshComponentNode::GetCustomInstancedAssetUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 92 · prototype

```
UE_API bool UInterchangeInstancedStaticMeshComponentNode::GetCustomInstancedAssetUid(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414522)

Комментарий исходника

```
Get which asset, if any, a scene node is instantiating. Return false if the Attribute was not set previously.
```

<a id="sym-415134"></a>

## UInterchangeInstancedStaticMeshComponentNode::SetCustomInstancedAssetUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneComponentNodes.h, строка 96 · prototype

```
UE_API bool UInterchangeInstancedStaticMeshComponentNode::SetCustomInstancedAssetUid(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414523)

Комментарий исходника

```
Add an asset for this scene node to instantiate.
```

<a id="sym-415135"></a>

## UE::Interchange::FSceneNodeStaticData::GetNodeSpecializeTypeBaseKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 22 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FSceneNodeStaticData::GetNodeSpecializeTypeBaseKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414525)

<a id="sym-415136"></a>

## UE::Interchange::FSceneNodeStaticData::GetMaterialDependencyUidsBaseKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 23 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FSceneNodeStaticData::GetMaterialDependencyUidsBaseKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414526)

<a id="sym-415137"></a>

## UE::Interchange::FSceneNodeStaticData::GetMeshToGlobalBindPoseReferencesString

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 24 · prototype

```
UE_API const FString & UE::Interchange::FSceneNodeStaticData::GetMeshToGlobalBindPoseReferencesString()
```

[Разбор связанной реализации](symbols-0415.md#sym-414530)

<a id="sym-415138"></a>

## UE::Interchange::FSceneNodeStaticData::GetSlotMaterialDependenciesString

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 25 · prototype

```
UE_API const FString & UE::Interchange::FSceneNodeStaticData::GetSlotMaterialDependenciesString()
```

[Разбор связанной реализации](symbols-0415.md#sym-414529)

<a id="sym-415139"></a>

## UE::Interchange::FSceneNodeStaticData::GetMorphTargetCurveWeightsKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 26 · prototype

```
UE_API const FString & UE::Interchange::FSceneNodeStaticData::GetMorphTargetCurveWeightsKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414531)

<a id="sym-415140"></a>

## UE::Interchange::FSceneNodeStaticData::GetLayerNamesKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 27 · prototype

```
UE_API const FString & UE::Interchange::FSceneNodeStaticData::GetLayerNamesKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414532)

<a id="sym-415141"></a>

## UE::Interchange::FSceneNodeStaticData::GetTagsKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 28 · prototype

```
UE_API const FString & UE::Interchange::FSceneNodeStaticData::GetTagsKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414533)

<a id="sym-415142"></a>

## UE::Interchange::FSceneNodeStaticData::GetCurveAnimationTypesKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 29 · prototype

```
UE_API const FString & UE::Interchange::FSceneNodeStaticData::GetCurveAnimationTypesKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414534)

<a id="sym-415143"></a>

## UE::Interchange::FSceneNodeStaticData::GetComponentUidsKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 30 · prototype

```
UE_API const FString & UE::Interchange::FSceneNodeStaticData::GetComponentUidsKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414535)

<a id="sym-415144"></a>

## UE::Interchange::FSceneNodeStaticData::GetJointSpecializeTypeString

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 33 · prototype

```
UE_API const FString & UE::Interchange::FSceneNodeStaticData::GetJointSpecializeTypeString()
```

[Разбор связанной реализации](symbols-0415.md#sym-414527)

<a id="sym-415145"></a>

## UE::Interchange::FSceneNodeStaticData::GetLodGroupSpecializeTypeString

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 36 · prototype

```
UE_API const FString & UE::Interchange::FSceneNodeStaticData::GetLodGroupSpecializeTypeString()
```

[Разбор связанной реализации](symbols-0415.md#sym-414528)

<a id="sym-415146"></a>

## UInterchangeSceneNode::UInterchangeSceneNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 52 · prototype

```
UE_API UInterchangeSceneNode::UInterchangeSceneNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414536)

<a id="sym-415147"></a>

## UInterchangeSceneNode::Serialize

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 57 · function

```
void UInterchangeSceneNode::Serialize(FArchive & Ar)
```

AST · строки 57–65

```
59 Вызывает Super::Serialize(Ar)
61 Если (Ar.IsLoading() && bIsInitialized)
63   Вызывает SlotMaterialDependencies.RebuildCache()
```

<a id="sym-415148"></a>

## UInterchangeSceneNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 70 · prototype

```
UE_API FString UInterchangeSceneNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414537)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-415149"></a>

## UInterchangeSceneNode::GetKeyDisplayName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 73 · prototype

```
UE_API FString UInterchangeSceneNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414538)

<a id="sym-415150"></a>

## UInterchangeSceneNode::GetAttributeCategory

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 75 · prototype

```
UE_API FString UInterchangeSceneNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414539)

<a id="sym-415151"></a>

## UInterchangeSceneNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 80 · prototype

```
UE_API FName UInterchangeSceneNode::GetIconName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414540)

Комментарий исходника

```
Icon names are created by adding "InterchangeIcon_" in front of the specialized type. If there is no special type, the function will return NAME_None, which will use the default icon.
```

<a id="sym-415152"></a>

## UInterchangeSceneNode::IsSpecializedTypeContains

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 83 · prototype

```
UE_API bool UInterchangeSceneNode::IsSpecializedTypeContains(const FString & SpecializedType) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414541)

<a id="sym-415153"></a>

## UInterchangeSceneNode::GetSpecializedTypeCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 87 · prototype

```
UE_API int32 UInterchangeSceneNode::GetSpecializedTypeCount() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414542)

Комментарий исходника

```
Get the specialized type this scene node represents (for example, Joint or LODGroup).
```

<a id="sym-415154"></a>

## UInterchangeSceneNode::GetSpecializedType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 90 · prototype

```
UE_API void UInterchangeSceneNode::GetSpecializedType(const int32 Index,FString & OutSpecializedType) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414543)

<a id="sym-415155"></a>

## UInterchangeSceneNode::GetSpecializedTypes

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 93 · prototype

```
UE_API void UInterchangeSceneNode::GetSpecializedTypes(TArray<FString> & OutSpecializedTypes) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414544)

<a id="sym-415156"></a>

## UInterchangeSceneNode::AddSpecializedType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 96 · prototype

```
UE_API bool UInterchangeSceneNode::AddSpecializedType(const FString & SpecializedType)
```

[Разбор связанной реализации](symbols-0415.md#sym-414545)

<a id="sym-415157"></a>

## UInterchangeSceneNode::RemoveSpecializedType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 99 · prototype

```
UE_API bool UInterchangeSceneNode::RemoveSpecializedType(const FString & SpecializedType)
```

[Разбор связанной реализации](symbols-0415.md#sym-414546)

<a id="sym-415158"></a>

## UInterchangeSceneNode::GetCustomAssetInstanceUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 103 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomAssetInstanceUid(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414558)

Комментарий исходника

```
Get which asset, if any, a scene node is instantiating. Return false if the Attribute was not set previously.
```

<a id="sym-415159"></a>

## UInterchangeSceneNode::SetCustomAssetInstanceUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 107 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomAssetInstanceUid(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414559)

Комментарий исходника

```
Add an asset for this scene node to instantiate.
```

<a id="sym-415160"></a>

## UInterchangeSceneNode::GetCustomLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 115 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomLocalTransform(FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414547)

Комментарий исходника

```
Get the default scene node local transform.
The default transform is the local transform of the node (no bind pose, no time evaluation).
```

<a id="sym-415161"></a>

## UInterchangeSceneNode::SetCustomLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 122 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414548)

Комментарий исходника

```
Set the default scene node local transform.
The default transform is the local transform of the node (no bind pose, no time evaluation).
```

<a id="sym-415162"></a>

## UInterchangeSceneNode::SetCustomLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 125 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue,bool bResetCache)
```

[Разбор связанной реализации](symbols-0415.md#sym-414588)

<a id="sym-415163"></a>

## UInterchangeSceneNode::GetCustomGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 129 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414549)

Комментарий исходника

```
Get the default scene node global transform. This value is computed from the local transforms of all parent scene nodes.
```

<a id="sym-415164"></a>

## UInterchangeSceneNode::GetCustomGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 132 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue,bool bForceRecache) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414589)

<a id="sym-415165"></a>

## UInterchangeSceneNode::GetCustomGeometricTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 137 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomGeometricTransform(FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414550)

Комментарий исходника

```
Get the geometric offset. Any mesh attached to this scene node will be offset using this transform.
```

<a id="sym-415166"></a>

## UInterchangeSceneNode::SetCustomGeometricTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 141 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomGeometricTransform(const FTransform & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414551)

Комментарий исходника

```
Set the geometric offset. Any mesh attached to this scene node will be offset using this transform.
```

<a id="sym-415167"></a>

## UInterchangeSceneNode::GetCustomPivotNodeTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 145 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomPivotNodeTransform(FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414552)

Комментарий исходника

```
Get the node pivot geometric offset.
```

<a id="sym-415168"></a>

## UInterchangeSceneNode::SetCustomPivotNodeTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 149 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomPivotNodeTransform(const FTransform & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414553)

Комментарий исходника

```
Set the node pivot geometric offset.
```

<a id="sym-415169"></a>

## UInterchangeSceneNode::GetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 153 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomComponentVisibility(bool & bOutIsVisible) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414554)

Комментарий исходника

```
Gets whether components spawned from this node should be visible
```

<a id="sym-415170"></a>

## UInterchangeSceneNode::SetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 157 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomComponentVisibility(bool bInIsVisible)
```

[Разбор связанной реализации](symbols-0415.md#sym-414555)

Комментарий исходника

```
Sets whether components spawned from this node should be visible
```

<a id="sym-415171"></a>

## UInterchangeSceneNode::GetCustomActorVisibility

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 161 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomActorVisibility(bool & bOutIsVisible) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414556)

Комментарий исходника

```
Gets whether actors spawned from this node should be visible
```

<a id="sym-415172"></a>

## UInterchangeSceneNode::SetCustomActorVisibility

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 165 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomActorVisibility(bool bInIsVisible)
```

[Разбор связанной реализации](symbols-0415.md#sym-414557)

Комментарий исходника

```
Sets whether actors spawned from this node should be visible
```

<a id="sym-415173"></a>

## UInterchangeSceneNode::ResetAllGlobalTransformCaches

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 168 · prototype

```
UE_API void UInterchangeSceneNode::ResetAllGlobalTransformCaches(const UInterchangeBaseNodeContainer * BaseNodeContainer)
```

[Разбор связанной реализации](symbols-0415.md#sym-414560)

Комментарий исходника

```
This static function ensures all the global transform caches are reset for all the UInterchangeSceneNode nodes in the UInterchangeBaseNodeContainer.
```

<a id="sym-415174"></a>

## UInterchangeSceneNode::ResetGlobalTransformCachesOfNodeAndAllChildren

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 171 · prototype

```
UE_API void UInterchangeSceneNode::ResetGlobalTransformCachesOfNodeAndAllChildren(const UInterchangeBaseNodeContainer * BaseNodeContainer,const UInterchangeBaseNode * ParentNode)
```

[Разбор связанной реализации](symbols-0415.md#sym-414562)

Комментарий исходника

```
This static function ensures all the global transform caches are reset for all the UInterchangeSceneNode nodes children in the UInterchangeBaseNodeContainer.
```

<a id="sym-415175"></a>

## UInterchangeSceneNode::GetSlotMaterialDependencies

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 177 · prototype

```
UE_API void UInterchangeSceneNode::GetSlotMaterialDependencies(TMap<FString,FString> & OutMaterialDependencies) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414566)

Комментарий исходника

```
Retrieve the correspondence table between slot names and assigned materials for this object.
```

<a id="sym-415176"></a>

## UInterchangeSceneNode::GetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 183 · prototype

```
UE_API bool UInterchangeSceneNode::GetSlotMaterialDependencyUid(const FString & SlotName,FString & OutMaterialDependency) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414567)

Комментарий исходника

```
Retrieve the Material dependency for a given slot of this object.
```

<a id="sym-415177"></a>

## UInterchangeSceneNode::SetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 189 · prototype

```
UE_API bool UInterchangeSceneNode::SetSlotMaterialDependencyUid(const FString & SlotName,const FString & MaterialDependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414568)

Комментарий исходника

```
Add the specified Material dependency to a specific slot name of this object.
```

<a id="sym-415178"></a>

## UInterchangeSceneNode::RemoveSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 195 · prototype

```
UE_API bool UInterchangeSceneNode::RemoveSlotMaterialDependencyUid(const FString & SlotName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414569)

Комментарий исходника

```
Remove the Material dependency associated with the given slot name from this object.
```

<a id="sym-415179"></a>

## UInterchangeSceneNode::SetMorphTargetCurveWeight

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 199 · prototype

```
UE_API bool UInterchangeSceneNode::SetMorphTargetCurveWeight(const FString & MorphTargetName,const float & Weight)
```

[Разбор связанной реализации](symbols-0415.md#sym-414570)

Комментарий исходника

```
Set MorphTarget with given weight.
```

<a id="sym-415180"></a>

## UInterchangeSceneNode::GetMorphTargetCurveWeights

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 203 · prototype

```
UE_API void UInterchangeSceneNode::GetMorphTargetCurveWeights(TMap<FString,float> & OutMorphTargetCurveWeights) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414571)

Комментарий исходника

```
Get MorphTargets and their weights.
```

<a id="sym-415181"></a>

## UInterchangeSceneNode::SetCustomAnimationAssetUidToPlay

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 208 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomAnimationAssetUidToPlay(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414572)

Комментарий исходника

```
Set the Animation Asset To Play by this Scene Node. Only relevant for SkeletalMeshActors (that is, SceneNodes that are instantiating Skeletal Meshes).
```

<a id="sym-415182"></a>

## UInterchangeSceneNode::GetCustomAnimationAssetUidToPlay

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 211 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomAnimationAssetUidToPlay(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414573)

Комментарий исходника

```
Get the Animation Asset To Play by this Scene Node.
```

<a id="sym-415183"></a>

## UInterchangeSceneNode::GetLayerNames

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 214 · prototype

```
UE_API void UInterchangeSceneNode::GetLayerNames(TArray<FString> & OutLayerNames) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414574)

Комментарий исходника

```
Gets the LayerNames that this SceneNode (Actor) is supposed to be part of.
```

<a id="sym-415184"></a>

## UInterchangeSceneNode::AddLayerName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 217 · prototype

```
UE_API bool UInterchangeSceneNode::AddLayerName(const FString & LayerName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414575)

Комментарий исходника

```
Add LayerName that this SceneNode (Actor) is supposed to be part of.
```

<a id="sym-415185"></a>

## UInterchangeSceneNode::RemoveLayerName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 220 · prototype

```
UE_API bool UInterchangeSceneNode::RemoveLayerName(const FString & LayerName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414576)

Комментарий исходника

```
Remove LayerName that this SceneNode (Actor) is supposed to be part of.
```

<a id="sym-415186"></a>

## UInterchangeSceneNode::GetTags

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 223 · prototype

```
UE_API void UInterchangeSceneNode::GetTags(TArray<FString> & OutTags) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414577)

Комментарий исходника

```
Gets the Tags that this SceneNode (Actor) is supposed to have.
```

<a id="sym-415187"></a>

## UInterchangeSceneNode::AddTag

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 226 · prototype

```
UE_API bool UInterchangeSceneNode::AddTag(const FString & Tag)
```

[Разбор связанной реализации](symbols-0415.md#sym-414578)

Комментарий исходника

```
Add Tag that this SceneNode (Actor) is supposed to have.
```

<a id="sym-415188"></a>

## UInterchangeSceneNode::RemoveTag

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 229 · prototype

```
UE_API bool UInterchangeSceneNode::RemoveTag(const FString & Tag)
```

[Разбор связанной реализации](symbols-0415.md#sym-414579)

Комментарий исходника

```
Remove Tag that this SceneNode (Actor) is supposed to have.
```

<a id="sym-415189"></a>

## UInterchangeSceneNode::SetAnimationCurveTypeForCurveName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 233 · prototype

```
UE_API bool UInterchangeSceneNode::SetAnimationCurveTypeForCurveName(const FString & CurveName,const EInterchangeAnimationPayLoadType & AnimationCurveType)
```

[Разбор связанной реализации](symbols-0415.md#sym-414580)

Комментарий исходника

```
Sets the Animation Curve Type for the given CurveName (StepCurve or Curve). (Mostly used for tracking Custom Attributes' Animation Types)
```

<a id="sym-415190"></a>

## UInterchangeSceneNode::GetAnimationCurveTypeForCurveName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 237 · prototype

```
UE_API bool UInterchangeSceneNode::GetAnimationCurveTypeForCurveName(const FString & CurveName,EInterchangeAnimationPayLoadType & OutCurveAnimationType) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414581)

Комментарий исходника

```
Gets the Animation Curve Type for the given CurveName.
```

<a id="sym-415191"></a>

## UInterchangeSceneNode::AddComponentUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 240 · prototype

```
UE_API bool UInterchangeSceneNode::AddComponentUid(const FString & ComponentUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414582)

<a id="sym-415192"></a>

## UInterchangeSceneNode::GetComponentUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 243 · prototype

```
UE_API void UInterchangeSceneNode::GetComponentUids(TArray<FString> & OutComponentUids) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414583)

<a id="sym-415193"></a>

## UInterchangeSceneNode::SetCustomIsSceneRoot

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 247 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomIsSceneRoot(const bool & IsSceneRoot)
```

[Разбор связанной реализации](symbols-0415.md#sym-414584)

Комментарий исходника

```
Sets IsSceneRootNode, which indicates if the SceneNode is a Scene Root Node.
```

<a id="sym-415194"></a>

## UInterchangeSceneNode::GetCustomIsSceneRoot

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 251 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomIsSceneRoot(bool & IsSceneRoot) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414585)

Комментарий исходника

```
Gets IsSceneRoot, which indicates if the SceneNode is a Scene Root Node.
```

<a id="sym-415195"></a>

## UInterchangeSceneNode::GetCustomDoNotInstantiateInLevel

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 255 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomDoNotInstantiateInLevel(bool & bOutDoNotInstantiateInLevel) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414586)

Комментарий исходника

```
Gets whether the scene node was part of a Named LOD Group, indicating if it should show up in the scene or not.
```

<a id="sym-415196"></a>

## UInterchangeSceneNode::SetCustomDoNotInstantiateInLevel

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 259 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomDoNotInstantiateInLevel(bool bInDoNotInstantiateInLevel)
```

[Разбор связанной реализации](symbols-0415.md#sym-414587)

Комментарий исходника

```
Sets whether the scene node was part of a Named LOD Group, indicating if it should show up in the scene or not.
```

<a id="sym-415197"></a>

## UInterchangeSceneNode::GetCustomBindPoseLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 267 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomBindPoseLocalTransform(FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414590)

<a id="sym-415198"></a>

## UInterchangeSceneNode::SetCustomBindPoseLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 271 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomBindPoseLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue,bool bResetCache=true)
```

[Разбор связанной реализации](symbols-0415.md#sym-414591)

<a id="sym-415199"></a>

## UInterchangeSceneNode::GetCustomBindPoseGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 275 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomBindPoseGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue,bool bForceRecache=false) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414592)

<a id="sym-415200"></a>

## UInterchangeSceneNode::GetCustomTimeZeroLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 279 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomTimeZeroLocalTransform(FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414593)

<a id="sym-415201"></a>

## UInterchangeSceneNode::SetCustomTimeZeroLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 283 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomTimeZeroLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue,bool bResetCache=true)
```

[Разбор связанной реализации](symbols-0415.md#sym-414594)

<a id="sym-415202"></a>

## UInterchangeSceneNode::GetCustomTimeZeroGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 287 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomTimeZeroGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue,bool bForceRecache=false) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414595)

<a id="sym-415203"></a>

## UInterchangeSceneNode::SetGlobalBindPoseReferenceForMeshUIDs

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 291 · prototype

```
UE_API void UInterchangeSceneNode::SetGlobalBindPoseReferenceForMeshUIDs(const TMap<FString,FMatrix> & GlobalBindPoseReferenceForMeshUIDs)
```

[Разбор связанной реализации](symbols-0415.md#sym-414597)

<a id="sym-415204"></a>

## UInterchangeSceneNode::GetGlobalBindPoseReferenceForMeshUID

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 295 · prototype

```
UE_API bool UInterchangeSceneNode::GetGlobalBindPoseReferenceForMeshUID(const FString & MeshUID,FMatrix & GlobalBindPoseReference) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414596)

<a id="sym-415205"></a>

## UInterchangeSceneNode::SetCustomHasBindPose

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 299 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomHasBindPose(const bool & bHasBindPose)
```

[Разбор связанной реализации](symbols-0415.md#sym-414598)

<a id="sym-415206"></a>

## UInterchangeSceneNode::GetCustomHasBindPose

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 303 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomHasBindPose(bool & bHasBindPose) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414599)

<a id="sym-415207"></a>

## UInterchangeSceneNode::SetCustomGlobalMatrixForT0Rebinding

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 307 · prototype

```
UE_API bool UInterchangeSceneNode::SetCustomGlobalMatrixForT0Rebinding(const FMatrix & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414600)

<a id="sym-415208"></a>

## UInterchangeSceneNode::GetCustomGlobalMatrixForT0Rebinding

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 311 · prototype

```
UE_API bool UInterchangeSceneNode::GetCustomGlobalMatrixForT0Rebinding(FMatrix & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414601)

<a id="sym-415209"></a>

## UInterchangeSceneNode::GetGlobalTransformWithOffsetInternal

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 318 · prototype

```
UE_API bool UInterchangeSceneNode::GetGlobalTransformWithOffsetInternal(const UE::Interchange::FAttributeKey LocalTransformKey,const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & OutAttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414564)

<a id="sym-415210"></a>

## UInterchangeSceneNode::ResetGlobalTransformCacheInternal

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 323 · prototype

```
UE_API void UInterchangeSceneNode::ResetGlobalTransformCacheInternal(const UInterchangeBaseNodeContainer * BaseNodeContainer,const UE::Interchange::FAttributeKey LocalTransformKey) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414563)

<a id="sym-415211"></a>

## UInterchangeSceneNode::GetGlobalTransformInternal

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 326 · prototype

```
UE_API bool UInterchangeSceneNode::GetGlobalTransformInternal(const UE::Interchange::FAttributeKey LocalTransformKey,const UInterchangeBaseNodeContainer * BaseNodeContainer,FTransform & OutAttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414565)

<a id="sym-415212"></a>

## UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 331 · prototype

```
UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(LocalTransform)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
Scene node default local transforms.
```

<a id="sym-415213"></a>

## UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 334 · prototype

```
UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(GeometricTransform)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
A scene node can have a transform apply to the mesh it reference.
```

<a id="sym-415214"></a>

## UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 337 · prototype

```
UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(PivotNodeTransform)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
A scene node can have a pivot transform apply to the mesh it reference (use this pivot only if you are not baking the vertices of the mesh).
```

<a id="sym-415215"></a>

## UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 340 · prototype

```
UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ComponentVisibility)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
A scene node can be invisible, but still be imported. We have two of these to match how you can separately animate actor and component visibility
```

<a id="sym-415216"></a>

## UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 341 · prototype

```
UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ActorVisibility)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415217"></a>

## UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 344 · prototype

```
UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AssetInstanceUid)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
A scene node can reference an asset. Asset can be Mesh, Light, camera...
```

<a id="sym-415218"></a>

## UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 368 · prototype

```
UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AnimationAssetUidToPlay)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
A scene node can reference an animation asset on top of base asset:
```

<a id="sym-415219"></a>

## UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 371 · prototype

```
UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(IsSceneRoot)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
For storing flag in case SceneNode is a Scene Root Node.
```

<a id="sym-415220"></a>

## UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSceneNode.h, строка 374 · prototype

```
UInterchangeSceneNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(DoNotInstantiateInLevel)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
For storing flag in case SceneNode is part of a Named LOD Group.
```

<a id="sym-415221"></a>

## UInterchangeShaderPortsAPI::MakeInputConnectionKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 28 · prototype

```
UE_API FString UInterchangeShaderPortsAPI::MakeInputConnectionKey(const FString & InputName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414602)

Комментарий исходника

```
Makes an attribute key to represent a node being connected to an input (that is, Inputs:InputName:Connect).
```

<a id="sym-415222"></a>

## UInterchangeShaderPortsAPI::MakeInputValueKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 34 · prototype

```
UE_API FString UInterchangeShaderPortsAPI::MakeInputValueKey(const FString & InputName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414603)

Комментарий исходника

```
Makes an attribute key to represent a value being given to an input (that is, Inputs:InputName:Value).
```

<a id="sym-415223"></a>

## UInterchangeShaderPortsAPI::MakeInputParameterKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 41 · prototype

```
UE_API FString UInterchangeShaderPortsAPI::MakeInputParameterKey(const FString & InputName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414604)

Комментарий исходника

```
Makes an attribute key to represent a parameter being given to an input (that is, Inputs:InputName:Parameter).
This is more relevant to Materials, but could be used to differentiate between constant values and parameters.
```

<a id="sym-415224"></a>

## UInterchangeShaderPortsAPI::MakeInputName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 47 · prototype

```
UE_API FString UInterchangeShaderPortsAPI::MakeInputName(const FString & InputKey)
```

[Разбор связанной реализации](symbols-0415.md#sym-414605)

Комментарий исходника

```
From an attribute key associated with an input (that is, Inputs:InputName:Value), retrieves the input name.
```

<a id="sym-415225"></a>

## UInterchangeShaderPortsAPI::IsAnInput

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 53 · prototype

```
UE_API bool UInterchangeShaderPortsAPI::IsAnInput(const FString & AttributeKey)
```

[Разбор связанной реализации](symbols-0415.md#sym-414606)

Комментарий исходника

```
Returns true if the attribute key is associated with an input (starts with "Inputs:").
```

<a id="sym-415226"></a>

## UInterchangeShaderPortsAPI::IsAParameter

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 59 · prototype

```
UE_API bool UInterchangeShaderPortsAPI::IsAParameter(const FString & AttributeKey)
```

[Разбор связанной реализации](symbols-0415.md#sym-414607)

Комментарий исходника

```
Returns true if the attribute key is an input that represents parameters (ends with ":Parameter").
```

<a id="sym-415227"></a>

## UInterchangeShaderPortsAPI::HasInput

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 65 · prototype

```
UE_API bool UInterchangeShaderPortsAPI::HasInput(const UInterchangeBaseNode * InterchangeNode,const FName & InInputName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414608)

Комментарий исходника

```
Checks whether a particular input exists on a given node.
```

<a id="sym-415228"></a>

## UInterchangeShaderPortsAPI::HasParameter

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 71 · prototype

```
UE_API bool UInterchangeShaderPortsAPI::HasParameter(const UInterchangeBaseNode * InterchangeNode,const FName & InInputName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414609)

Комментарий исходника

```
Checks whether a particular input exists as a parameter on a given node.
```

<a id="sym-415229"></a>

## UInterchangeShaderPortsAPI::GatherInputs

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 77 · prototype

```
UE_API void UInterchangeShaderPortsAPI::GatherInputs(const UInterchangeBaseNode * InterchangeNode,TArray<FString> & OutInputNames)
```

[Разбор связанной реализации](symbols-0415.md#sym-414610)

Комментарий исходника

```
Retrieves the names of all the inputs for a given node.
```

<a id="sym-415230"></a>

## UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 87 · prototype

```
UE_API bool UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(UInterchangeBaseNode * InterchangeNode,const FString & InputName,const FString & ExpressionUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414611)

Комментарий исходника

```
Adds an input connection attribute.
@param InterchangeNode	The node to create the input on.
@param InputName			The name to give to the input.
@param ExpressionUid		The unique ID of the node to connect to the input.
@return					True if the input connection was successfully added to the node.
```

<a id="sym-415231"></a>

## UInterchangeShaderPortsAPI::DisconnectInput

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 96 · prototype

```
UE_API bool UInterchangeShaderPortsAPI::DisconnectInput(UInterchangeBaseNode * InterchangeNode,const FString & InputName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414612)

Комментарий исходника

```
Remove an input connection attribute.
@param InterchangeNode	The node to disconnect the input from.
@param InputName			The name of the input to disconnect.
@return					True if the input connection was successfully removed from the node.
```

<a id="sym-415232"></a>

## UInterchangeShaderPortsAPI::DisconnectInputFromOutputNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 107 · prototype

```
UE_API bool UInterchangeShaderPortsAPI::DisconnectInputFromOutputNode(UInterchangeBaseNode * InterchangeNode,const FString & InputName,FString & OutExpressionUid,FString & OutputName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414613)

Комментарий исходника

```
Remove an input connection attribute by also retrieving the node unique id and the output name connected to the given input, if any.
@param InterchangeNode	The node to disconnect the input from.
@param InputName			The name of the input to disconnect.
@param OutExpressionUid  The Uid of the node that was disconnected from the input.
@param OutputName        The name of node output.
@return					True if the input connection was successfully removed from the node.
```

<a id="sym-415233"></a>

## UInterchangeShaderPortsAPI::ConnectOuputToInputByName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 118 · prototype

```
UE_API bool UInterchangeShaderPortsAPI::ConnectOuputToInputByName(UInterchangeBaseNode * InterchangeNode,const FString & InputName,const FString & ExpressionUid,const FString & OutputName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414614)

Комментарий исходника

```
Adds an input connection attribute.
@param InterchangeNode	The node to create the input on.
@param InputName			The name to give to the input.
@param ExpressionUid		The unique ID of the node to connect to the input.
@param OutputName		The name of the output from ExpressionUid to connect to the input.
@return					True if the input connection was successfully added to the node.
```

<a id="sym-415234"></a>

## UInterchangeShaderPortsAPI::ConnectOuputToInput

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 120 · function

```
bool UInterchangeShaderPortsAPI::ConnectOuputToInput(UInterchangeBaseNode * InterchangeNode,const FString & InputName,const FString & ExpressionUid,const FString & OutputName)
```

Возвращает результат ConnectOuputToInputByName с аргументами InterchangeNode, InputName, ExpressionUid, OutputName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает ConnectOuputToInputByName(InterchangeNode, InputName, ExpressionUid, OutputName)
```

<a id="sym-415235"></a>

## UInterchangeShaderPortsAPI::ConnectOuputToInputByIndex

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 136 · prototype

```
UE_API bool UInterchangeShaderPortsAPI::ConnectOuputToInputByIndex(UInterchangeBaseNode * InterchangeNode,const FString & InputName,const FString & ExpressionUid,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0415.md#sym-414615)

Комментарий исходника

```
Adds an input connection attribute.
@param InterchangeNode	The node to create the input on.
@param InputName			The name to give to the input.
@param ExpressionUid		The unique ID of the node to connect to the input.
@param OutputIndex		The index of the output from ExpressionUid to connect to the input.
@return					True if the input connection was successfully added to the node.
OutputIndex is encoded in a string in the following pattern: ExpressionUid:OutputByIndex:FString::FromInt(OutputIndex)
The index should be retrieved using UInterchangeShaderPortsAPI::GetOutputIndexFromName().
```

<a id="sym-415236"></a>

## UInterchangeShaderPortsAPI::GetInputConnection

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 142 · prototype

```
UE_API bool UInterchangeShaderPortsAPI::GetInputConnection(const UInterchangeBaseNode * InterchangeNode,const FString & InputName,FString & OutExpressionUid,FString & OutputName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414617)

Комментарий исходника

```
Retrieves the node unique id and the output name connected to a given input, if any.
```

<a id="sym-415237"></a>

## UInterchangeShaderPortsAPI::GetInputType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 147 · prototype

```
UE_API UE::Interchange::EAttributeTypes UInterchangeShaderPortsAPI::GetInputType(const UInterchangeBaseNode * InterchangeNode,const FString & InputName,bool bIsAParameter=false)
```

[Разбор связанной реализации](symbols-0415.md#sym-414616)

Комментарий исходника

```
For an input with a value, returns the type of the stored value.
```

<a id="sym-415238"></a>

## UInterchangeShaderPortsAPI::GetOutputIndexFromName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 152 · prototype

```
UE_API int32 UInterchangeShaderPortsAPI::GetOutputIndexFromName(const FString & OutputName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414618)

Комментарий исходника

```
Returns INDEX_NONE if OutputName is not an index.
```

<a id="sym-415239"></a>

## UInterchangeShaderNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 174 · prototype

```
UE_API FString UInterchangeShaderNode::MakeNodeUid(const FStringView NodeName,const FStringView ParentNodeUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414619)

Комментарий исходника

```
Build and return a UID name for a shader node.
```

<a id="sym-415240"></a>

## UInterchangeShaderNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 179 · prototype

```
UE_API UInterchangeShaderNode * UInterchangeShaderNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FStringView NodeName,const FStringView ParentNodeUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414620)

Комментарий исходника

```
Creates a new UInterchangeShaderNode and adds it to NodeContainer as a translated node.
```

<a id="sym-415241"></a>

## UInterchangeShaderNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 181 · prototype

```
UE_API FString UInterchangeShaderNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414621)

<a id="sym-415242"></a>

## UInterchangeShaderNode::AddFloatInput

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 191 · prototype

```
UE_API bool UInterchangeShaderNode::AddFloatInput(const FString & InputName,const float & AttributeValue,bool bIsAParameter=false)
```

[Разбор связанной реализации](symbols-0415.md#sym-414622)

Комментарий исходника

```
Set the Float Attribute on the Shader Node. If bIsAParameter is set to true, it would be treated as a ScalarParameter
when the Material Pipeline creates the materials. Otherwise it would be a constant expression in the shader graph.
Note: It is assumed that the input name would be the parameter name when bIsAParameter is true.
```

<a id="sym-415243"></a>

## UInterchangeShaderNode::AddLinearColorInput

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 199 · prototype

```
UE_API bool UInterchangeShaderNode::AddLinearColorInput(const FString & InputName,const FLinearColor & AttributeValue,bool bIsAParameter=false)
```

[Разбор связанной реализации](symbols-0415.md#sym-414623)

Комментарий исходника

```
Set the Linear Color Attribute on the Shader Node. If bIsAParameter is set to true, it would be treated as a VectorParameter
when the Material Pipeline creates the materials. Otherwise it would be a constant 3 vector expression in the shader graph.
Note: It is assumed that the input name would be the parameter name when bIsAParameter is true.
```

<a id="sym-415244"></a>

## UInterchangeShaderNode::AddStringInput

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 207 · prototype

```
UE_API bool UInterchangeShaderNode::AddStringInput(const FString & InputName,const FString & AttributeValue,bool bIsAParameter=false)
```

[Разбор связанной реализации](symbols-0415.md#sym-414624)

Комментарий исходника

```
Set the String Attribute on the Shader Node. If bIsAParameter is set to true, it would be treated as a overridable Texture
or else it should be treated as a LUT Texture.
Note: It is assumed that the input name would be the parameter name when bIsAParameter is true.
```

<a id="sym-415245"></a>

## UInterchangeShaderNode::GetCustomShaderType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 211 · prototype

```
UE_API bool UInterchangeShaderNode::GetCustomShaderType(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414625)

<a id="sym-415246"></a>

## UInterchangeShaderNode::SetCustomShaderType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 218 · prototype

```
UE_API bool UInterchangeShaderNode::SetCustomShaderType(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414626)

Комментарий исходника

```
Sets which type of shader this nodes represents. Can be arbitrary or one of the predefined shader types.
The material pipeline handling the shader node should be aware of the shader type that is being set here.
```

<a id="sym-415247"></a>

## UInterchangeFunctionCallShaderNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 233 · prototype

```
UE_API FString UInterchangeFunctionCallShaderNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414646)

<a id="sym-415248"></a>

## UInterchangeFunctionCallShaderNode::GetCustomMaterialFunction

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 237 · prototype

```
UE_API bool UInterchangeFunctionCallShaderNode::GetCustomMaterialFunction(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414647)

<a id="sym-415249"></a>

## UInterchangeFunctionCallShaderNode::SetCustomMaterialFunction

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 243 · prototype

```
UE_API bool UInterchangeFunctionCallShaderNode::SetCustomMaterialFunction(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414648)

Комментарий исходника

```
Set the unique id of the material function referenced by the function call expression.
```

<a id="sym-415250"></a>

## UInterchangeShaderGraphNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 261 · prototype

```
UE_API FString UInterchangeShaderGraphNode::MakeNodeUid(const FStringView NodeName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414627)

Комментарий исходника

```
Build and return a UID name for a shader graph node.
```

<a id="sym-415251"></a>

## UInterchangeShaderGraphNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 266 · prototype

```
UE_API UInterchangeShaderGraphNode * UInterchangeShaderGraphNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FStringView NodeName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414628)

Комментарий исходника

```
Create a new UInterchangeShaderGraphNode and add it to NodeContainer as a translated node.
```

<a id="sym-415252"></a>

## UInterchangeShaderGraphNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 271 · prototype

```
UE_API FString UInterchangeShaderGraphNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414629)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-415253"></a>

## UInterchangeShaderGraphNode::GetCustomTwoSided

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 275 · prototype

```
UE_API bool UInterchangeShaderGraphNode::GetCustomTwoSided(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414630)

<a id="sym-415254"></a>

## UInterchangeShaderGraphNode::SetCustomTwoSided

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 281 · prototype

```
UE_API bool UInterchangeShaderGraphNode::SetCustomTwoSided(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414631)

Комментарий исходника

```
Set if this shader graph should be rendered two-sided or not. Defaults to off.
```

<a id="sym-415255"></a>

## UInterchangeShaderGraphNode::GetCustomTwoSidedTransmission

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 287 · prototype

```
UE_API bool UInterchangeShaderGraphNode::GetCustomTwoSidedTransmission(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414632)

Комментарий исходника

```
Forces two-sided even for Transmission materials.
```

<a id="sym-415256"></a>

## UInterchangeShaderGraphNode::SetCustomTwoSidedTransmission

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 290 · prototype

```
UE_API bool UInterchangeShaderGraphNode::SetCustomTwoSidedTransmission(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414633)

<a id="sym-415257"></a>

## UInterchangeShaderGraphNode::GetCustomOpacityMaskClipValue

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 293 · prototype

```
UE_API bool UInterchangeShaderGraphNode::GetCustomOpacityMaskClipValue(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414634)

<a id="sym-415258"></a>

## UInterchangeShaderGraphNode::SetCustomOpacityMaskClipValue

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 299 · prototype

```
UE_API bool UInterchangeShaderGraphNode::SetCustomOpacityMaskClipValue(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0415.md#sym-414635)

Комментарий исходника

```
The shader is transparent if its alpha value is lower than the clip value, or opaque if it is higher.
```

<a id="sym-415259"></a>

## UInterchangeShaderGraphNode::GetCustomIsAShaderFunction

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 302 · prototype

```
UE_API bool UInterchangeShaderGraphNode::GetCustomIsAShaderFunction(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414636)

<a id="sym-415260"></a>

## UInterchangeShaderGraphNode::SetCustomIsAShaderFunction

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 308 · prototype

```
UE_API bool UInterchangeShaderGraphNode::SetCustomIsAShaderFunction(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414637)

Комментарий исходника

```
Set whether this shader graph should be considered as a material (false), or a material function (true).
```

<a id="sym-415261"></a>

## UInterchangeShaderGraphNode::GetCustomScreenSpaceReflections

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 311 · prototype

```
UE_API bool UInterchangeShaderGraphNode::GetCustomScreenSpaceReflections(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414638)

<a id="sym-415262"></a>

## UInterchangeShaderGraphNode::SetCustomScreenSpaceReflections

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 314 · prototype

```
UE_API bool UInterchangeShaderGraphNode::SetCustomScreenSpaceReflections(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414639)

<a id="sym-415263"></a>

## UInterchangeShaderGraphNode::GetCustomBlendMode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 320 · prototype

```
UE_API bool UInterchangeShaderGraphNode::GetCustomBlendMode(int & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414640)

Комментарий исходника

```
Set the Blend Mode using EBlendMode to avoid a dependency on the Engine.
```

<a id="sym-415264"></a>

## UInterchangeShaderGraphNode::SetCustomBlendMode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 323 · prototype

```
UE_API bool UInterchangeShaderGraphNode::SetCustomBlendMode(int AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414641)

<a id="sym-415265"></a>

## UInterchangeShaderGraphNode::GetCustomDisplacementCenterMode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 329 · prototype

```
UE_API bool UInterchangeShaderGraphNode::GetCustomDisplacementCenterMode(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414642)

Комментарий исходника

```
Set the center of the displacement
```

<a id="sym-415266"></a>

## UInterchangeShaderGraphNode::SetCustomDisplacementCenterMode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 332 · prototype

```
UE_API bool UInterchangeShaderGraphNode::SetCustomDisplacementCenterMode(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414643)

<a id="sym-415267"></a>

## UInterchangeShaderGraphNode::GetCustomDisplacementMagnitude

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 338 · prototype

```
UE_API bool UInterchangeShaderGraphNode::GetCustomDisplacementMagnitude(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414644)

Комментарий исходника

```
Set the magnitude of the displacement
```

<a id="sym-415268"></a>

## UInterchangeShaderGraphNode::SetCustomDisplacementMagnitude

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeShaderGraphNode.h, строка 341 · prototype

```
UE_API bool UInterchangeShaderGraphNode::SetCustomDisplacementMagnitude(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414645)

<a id="sym-415269"></a>

## UInterchangeSpecularProfileNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSpecularProfileNode.h, строка 21 · prototype

```
UE_API FString UInterchangeSpecularProfileNode::MakeNodeUid(const FStringView & NodeName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414649)

Комментарий исходника

```
Build and return a UID name for a specular profile node.
```

<a id="sym-415270"></a>

## UInterchangeSpecularProfileNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSpecularProfileNode.h, строка 26 · prototype

```
UE_API UInterchangeSpecularProfileNode * UInterchangeSpecularProfileNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FStringView & NodeName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414650)

Комментарий исходника

```
Create a new UInterchangeSpecularProfileNode and add it to NodeContainer as a translated node.
```

<a id="sym-415271"></a>

## UInterchangeSpecularProfileNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSpecularProfileNode.h, строка 33 · prototype

```
UE_API FString UInterchangeSpecularProfileNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414651)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-415272"></a>

## UInterchangeSpecularProfileNode::SetCustomFormat

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSpecularProfileNode.h, строка 37 · prototype

```
UE_API bool UInterchangeSpecularProfileNode::SetCustomFormat(uint8 Format)
```

[Разбор связанной реализации](symbols-0415.md#sym-414652)

Комментарий исходника

```
Set/Get the format based on ESpecularProfileFormat
```

<a id="sym-415273"></a>

## UInterchangeSpecularProfileNode::GetCustomFormat

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSpecularProfileNode.h, строка 40 · prototype

```
UE_API bool UInterchangeSpecularProfileNode::GetCustomFormat(uint8 & Format) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414653)

<a id="sym-415274"></a>

## UInterchangeSpecularProfileNode::GetCustomTexture

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSpecularProfileNode.h, строка 43 · prototype

```
UE_API bool UInterchangeSpecularProfileNode::GetCustomTexture(FString & TextureUid) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414654)

<a id="sym-415275"></a>

## UInterchangeSpecularProfileNode::SetCustomTexture

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeSpecularProfileNode.h, строка 46 · prototype

```
UE_API bool UInterchangeSpecularProfileNode::SetCustomTexture(const FString & TextureUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414655)

<a id="sym-415276"></a>

## UInterchangeTexture2DArrayNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DArrayNode.h, строка 23 · function

```
FString UInterchangeTexture2DArrayNode::GetTypeName() const
```

AST · строки 23–27

```
25 Объявляет — const FString TypeName = TEXT("Texture2DArrayNode");
26 Возвращает TypeName
```

<a id="sym-415277"></a>

## UE::Interchange::FTexture2DNodeStaticData::GetBaseSourceBlocksKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 17 · function

```
const FAttributeKey & UE::Interchange::FTexture2DNodeStaticData::GetBaseSourceBlocksKey()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FAttributeKey StringKey(TEXT("SourceBlocks"));
20 Возвращает StringKey
```

<a id="sym-415278"></a>

## UInterchangeTexture2DNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 35 · prototype

```
FString UInterchangeTexture2DNode::MakeNodeUid(const FStringView NodeName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414656)

Комментарий исходника

```
Build and return a UID name for a texture 2D node.
```

<a id="sym-415279"></a>

## UInterchangeTexture2DNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 40 · prototype

```
UInterchangeTexture2DNode * UInterchangeTexture2DNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FString & TextureNodeUid,const FString & TextureNodeName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414657)

Комментарий исходника

```
Creates a new UInterchangeTexture2DNode and adds it to NodeContainer as a translated node.
```

<a id="sym-415280"></a>

## UInterchangeTexture2DNode::PostInitProperties

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 42 · function

```
void UInterchangeTexture2DNode::PostInitProperties()
```

AST · строки 42–46

```
44 Вызывает Super::PostInitProperties()
45 Вызывает SourceBlocks.Initialize(Attributes.ToSharedRef(), UE::Interchange::FTexture2DNodeStaticData::GetBaseSourceBlocksKey().ToString())
```

<a id="sym-415281"></a>

## UInterchangeTexture2DNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 51 · function

```
FString UInterchangeTexture2DNode::GetTypeName() const
```

AST · строки 51–55

```
53 Объявляет — const FString TypeName = TEXT("Texture2DNode");
54 Возвращает TypeName
```

<a id="sym-415282"></a>

## UInterchangeTexture2DNode::Serialize

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 60 · function

```
void UInterchangeTexture2DNode::Serialize(FArchive & Ar)
```

AST · строки 60–68

```
62 Вызывает Super::Serialize(Ar)
64 Если (Ar.IsLoading() && bIsInitialized)
66   Вызывает SourceBlocks.RebuildCache()
```

<a id="sym-415283"></a>

## UInterchangeTexture2DNode::GetSourceBlocks

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 79 · function

```
TMap<int32,FString> UInterchangeTexture2DNode::GetSourceBlocks() const
```

Возвращает результат SourceBlocks.ToMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает SourceBlocks.ToMap()
```

<a id="sym-415284"></a>

## UInterchangeTexture2DNode::SetSourceBlocks

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 91 · function

```
void UInterchangeTexture2DNode::SetSourceBlocks(TMap<int32,FString> && InSourceBlocks)
```

Выполняет присваивание SourceBlocks из InSourceBlocks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в SourceBlocks значение InSourceBlocks
```

<a id="sym-415285"></a>

## UInterchangeTexture2DNode::SetSourceBlocks

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 104 · function

```
void UInterchangeTexture2DNode::SetSourceBlocks(const TMap<int32,FString> & InSourceBlocks)
```

Выполняет присваивание SourceBlocks из InSourceBlocks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в SourceBlocks значение InSourceBlocks
```

<a id="sym-415286"></a>

## UInterchangeTexture2DNode::SetCustomWrapU

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 119 · function

```
bool UInterchangeTexture2DNode::SetCustomWrapU(const EInterchangeTextureWrapMode & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами WrapU, EInterchangeTextureWrapMode. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(WrapU, EInterchangeTextureWrapMode)
```

<a id="sym-415287"></a>

## UInterchangeTexture2DNode::GetCustomWrapU

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 125 · function

```
bool UInterchangeTexture2DNode::GetCustomWrapU(EInterchangeTextureWrapMode & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами WrapU, EInterchangeTextureWrapMode. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(WrapU, EInterchangeTextureWrapMode)
```

<a id="sym-415288"></a>

## UInterchangeTexture2DNode::SetCustomWrapV

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 131 · function

```
bool UInterchangeTexture2DNode::SetCustomWrapV(const EInterchangeTextureWrapMode & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами WrapV, EInterchangeTextureWrapMode. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(WrapV, EInterchangeTextureWrapMode)
```

<a id="sym-415289"></a>

## UInterchangeTexture2DNode::GetCustomWrapV

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 137 · function

```
bool UInterchangeTexture2DNode::GetCustomWrapV(EInterchangeTextureWrapMode & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами WrapV, EInterchangeTextureWrapMode. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(WrapV, EInterchangeTextureWrapMode)
```

<a id="sym-415290"></a>

## UInterchangeTexture2DNode::SetForceLongLatCubemap

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 143 · function

```
bool UInterchangeTexture2DNode::SetForceLongLatCubemap(const bool & AttributeValue)
```

AST с фрагментами · строки 143–146

```
145 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ForceLongLatCubemap, bool)
145 Операция — ;
```

<a id="sym-415291"></a>

## UInterchangeTexture2DNode::GetForceLongLatCubemap

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 149 · function

```
bool UInterchangeTexture2DNode::GetForceLongLatCubemap(bool & AttributeValue) const
```

AST с фрагментами · строки 149–152

```
151 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ForceLongLatCubemap, bool)
151 Операция — ;
```

<a id="sym-415292"></a>

## UInterchangeTexture2DNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 155 · prototype

```
UInterchangeTexture2DNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(WrapU)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415293"></a>

## UInterchangeTexture2DNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 156 · prototype

```
UInterchangeTexture2DNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(WrapV)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415294"></a>

## UInterchangeTexture2DNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTexture2DNode.h, строка 157 · prototype

```
UInterchangeTexture2DNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ForceLongLatCubemap)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415295"></a>

## UInterchangeTextureBlurNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureBlurNode.h, строка 23 · prototype

```
UE_API FString UInterchangeTextureBlurNode::MakeNodeUid(const FStringView NodeName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414658)

Комментарий исходника

```
Build and return a UID name for a texture 2D node.
```

<a id="sym-415296"></a>

## UInterchangeTextureBlurNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureBlurNode.h, строка 28 · prototype

```
UE_API UInterchangeTextureBlurNode * UInterchangeTextureBlurNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FStringView TextureNodeName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414659)

Комментарий исходника

```
Creates a new UInterchangeTexture2DNode and adds it to NodeContainer as a translated node.
```

<a id="sym-415297"></a>

## UInterchangeTextureBlurNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureBlurNode.h, строка 33 · function

```
FString UInterchangeTextureBlurNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "TextureBlurNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("TextureBlurNode")
```

<a id="sym-415298"></a>

## UInterchangeTextureCubeArrayNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureCubeArrayNode.h, строка 21 · function

```
FString UInterchangeTextureCubeArrayNode::GetTypeName() const
```

AST · строки 21–25

```
23 Объявляет — const FString TypeName = TEXT("TextureCubeArrayNode");
24 Возвращает TypeName
```

<a id="sym-415299"></a>

## UInterchangeTextureCubeNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureCubeNode.h, строка 21 · function

```
FString UInterchangeTextureCubeNode::GetTypeName() const
```

AST · строки 21–25

```
23 Объявляет — const FString TypeName = TEXT("TextureCubeNode");
24 Возвращает TypeName
```

<a id="sym-415300"></a>

## UInterchangeTextureLightProfileNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureLightProfileNode.h, строка 21 · function

```
FString UInterchangeTextureLightProfileNode::GetTypeName() const
```

AST · строки 21–25

```
23 Объявляет — const FString TypeName = TEXT("TextureLightProfileNode");
24 Возвращает TypeName
```

<a id="sym-415301"></a>

## UE::Interchange::FTextureNodeStaticData::PayloadSourceFileKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 17 · function

```
const FAttributeKey & UE::Interchange::FTextureNodeStaticData::PayloadSourceFileKey()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FAttributeKey AttributeKey(TEXT("__PayloadSourceFile__"));
20 Возвращает AttributeKey
```

<a id="sym-415302"></a>

## UInterchangeTextureNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 74 · function

```
FString UInterchangeTextureNode::MakeNodeUid(const FStringView NodeName)
```

AST · строки 74–77

```
76 Возвращает FString(UInterchangeBaseNode::HierarchySeparator) + TEXT("Textures") + FString(UInterchangeBaseNode::HierarchySeparator) + NodeName
```

<a id="sym-415303"></a>

## UInterchangeTextureNode::ExtractNodeUidAndNameFromFilePath

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 82 · prototype

```
bool UInterchangeTextureNode::ExtractNodeUidAndNameFromFilePath(const FStringView TextureFilePath,FString & OutNodeUid,FString & OutNodeName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414660)

Комментарий исходника

```
Utility function to build a unique and deterministic UID and Name for a given texture file path.
```

<a id="sym-415304"></a>

## UInterchangeTextureNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 87 · function

```
FString UInterchangeTextureNode::GetTypeName() const
```

AST · строки 87–91

```
89 Объявляет — const FString TypeName = TEXT("TextureNode");
90 Возвращает TypeName
```

<a id="sym-415305"></a>

## UInterchangeTextureNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 93 · function

```
FName UInterchangeTextureNode::GetIconName() const
```

AST · строки 93–96

```
95 Возвращает FName(TEXT("ClassIcon.Texture2D"))
```

<a id="sym-415306"></a>

## UInterchangeTextureNode::GetKeyDisplayName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 99 · function

```
FString UInterchangeTextureNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 99–107

```
101 Объявляет — FString KeyDisplayName = NodeAttributeKey.ToString();
102 Если (NodeAttributeKey == UE::Interchange::FTextureNodeStaticData::PayloadSourceFileKey())
104   Возвращает KeyDisplayName = TEXT("Payload Source Key")
106 Возвращает Super::GetKeyDisplayName(NodeAttributeKey)
```

<a id="sym-415307"></a>

## UInterchangeTextureNode::GetHash

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 110 · function

```
FGuid UInterchangeTextureNode::GetHash() const
```

Возвращает результат Attributes->GetStorageHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Attributes->GetStorageHash()
```

<a id="sym-415308"></a>

## UInterchangeTextureNode::GetPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 116 · function

```
const TOptional<FString> UInterchangeTextureNode::GetPayLoadKey() const
```

AST · строки 116–135

```
118 Если (!Attributes->ContainAttribute(UE::Interchange::FTextureNodeStaticData::PayloadSourceFileKey()))
120   Возвращает TOptional<FString>()
122 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> AttributeHandle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FTextureNodeStaticData::PayloadSourceFileKey());
123 Если (!AttributeHandle.IsValid())
125   Возвращает TOptional<FString>()
127 Объявляет — FString PayloadKey;
128 Объявляет — UE::Interchange::EAttributeStorageResult Result = AttributeHandle.Get(PayloadKey);
129 Если (!IsAttributeStorageResultSuccess(Result))
131   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeTextureNode.GetPayLoadKey"), UE::Interchange::FTextureNodeStaticData::PayloadSourceFileKey())
132   Возвращает TOptional<FString>()
134 Возвращает TOptional<FString>(PayloadKey)
```

<a id="sym-415309"></a>

## UInterchangeTextureNode::SetPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 138 · function

```
void UInterchangeTextureNode::SetPayLoadKey(const FString & PayloadKey)
```

AST · строки 138–145

```
140 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FTextureNodeStaticData::PayloadSourceFileKey(), PayloadKey);
141 Если (!IsAttributeStorageResultSuccess(Result))
143   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeTextureNode.SetPayLoadKey"), UE::Interchange::FTextureNodeStaticData::PayloadSourceFileKey())
```

<a id="sym-415310"></a>

## UInterchangeTextureNode::GetCustomSRGB

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 148 · function

```
bool UInterchangeTextureNode::GetCustomSRGB(bool & AttributeValue) const
```

AST с фрагментами · строки 148–151

```
150 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SRGB, bool)
150 Операция — ;
```

<a id="sym-415311"></a>

## UInterchangeTextureNode::SetCustomSRGB

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 154 · function

```
bool UInterchangeTextureNode::SetCustomSRGB(const bool & AttributeValue)
```

AST с фрагментами · строки 154–157

```
156 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SRGB, bool)
```

<a id="sym-415312"></a>

## UInterchangeTextureNode::GetCustombFlipGreenChannel

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 160 · function

```
bool UInterchangeTextureNode::GetCustombFlipGreenChannel(bool & AttributeValue) const
```

AST с фрагментами · строки 160–163

```
162 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(bFlipGreenChannel, bool)
162 Операция — ;
```

<a id="sym-415313"></a>

## UInterchangeTextureNode::SetCustombFlipGreenChannel

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 166 · function

```
bool UInterchangeTextureNode::SetCustombFlipGreenChannel(const bool & AttributeValue)
```

AST с фрагментами · строки 166–169

```
168 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(bFlipGreenChannel, bool)
```

<a id="sym-415314"></a>

## UInterchangeTextureNode::GetCustomFilter

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 172 · function

```
bool UInterchangeTextureNode::GetCustomFilter(EInterchangeTextureFilterMode & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Filter, EInterchangeTextureFilterMode. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Filter, EInterchangeTextureFilterMode)
```

<a id="sym-415315"></a>

## UInterchangeTextureNode::SetCustomFilter

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 178 · function

```
bool UInterchangeTextureNode::SetCustomFilter(const EInterchangeTextureFilterMode & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 178–181

```
180 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Filter, EInterchangeTextureFilterMode)
```

<a id="sym-415316"></a>

## UInterchangeTextureNode::GetCustomColorSpace

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 184 · function

```
bool UInterchangeTextureNode::GetCustomColorSpace(EInterchangeTextureColorSpace & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ColorSpace, EInterchangeTextureColorSpace. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ColorSpace, EInterchangeTextureColorSpace)
```

<a id="sym-415317"></a>

## UInterchangeTextureNode::SetCustomColorSpace

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeTextureNode.h, строка 190 · function

```
bool UInterchangeTextureNode::SetCustomColorSpace(const EInterchangeTextureColorSpace & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 190–193

```
192 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ColorSpace, EInterchangeTextureColorSpace)
```

<a id="sym-415318"></a>

## UInterchangeVariantSetNode::UInterchangeVariantSetNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 20 · prototype

```
UE_API UInterchangeVariantSetNode::UInterchangeVariantSetNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414667)

<a id="sym-415319"></a>

## UInterchangeVariantSetNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 23 · function

```
FStringView UInterchangeVariantSetNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "VariantSet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает TEXT("VariantSet")
```

<a id="sym-415320"></a>

## UInterchangeVariantSetNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 31 · function

```
FString UInterchangeVariantSetNode::GetTypeName() const
```

AST · строки 31–35

```
33 Объявляет — const FString TypeName = TEXT("VariantSetNode");
34 Возвращает TypeName
```

<a id="sym-415321"></a>

## UInterchangeVariantSetNode::GetCustomDisplayText

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 41 · prototype

```
UE_API bool UInterchangeVariantSetNode::GetCustomDisplayText(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414668)

Комментарий исходника

```
Retrieve the text that is displayed in the UI for this VariantSet.
```

<a id="sym-415322"></a>

## UInterchangeVariantSetNode::SetCustomDisplayText

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 47 · prototype

```
UE_API bool UInterchangeVariantSetNode::SetCustomDisplayText(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414669)

Комментарий исходника

```
Set the text to be displayed in the UI for this VariantSet.
```

<a id="sym-415323"></a>

## UInterchangeVariantSetNode::GetCustomVariantsPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 53 · prototype

```
UE_API bool UInterchangeVariantSetNode::GetCustomVariantsPayloadKey(FString & PayloadKey) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414670)

Комментарий исходника

```
Get the payload key needed to retrieve the variants for this VariantSet.
```

<a id="sym-415324"></a>

## UInterchangeVariantSetNode::SetCustomVariantsPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 59 · prototype

```
UE_API bool UInterchangeVariantSetNode::SetCustomVariantsPayloadKey(const FString & PayloadKey)
```

[Разбор связанной реализации](symbols-0415.md#sym-414671)

Комментарий исходника

```
Set the payload key needed to retrieve the variants for this VariantSet.
```

<a id="sym-415325"></a>

## UInterchangeVariantSetNode::GetCustomDependencyUidCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 65 · prototype

```
UE_API int32 UInterchangeVariantSetNode::GetCustomDependencyUidCount() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414672)

Комментарий исходника

```
Retrieve the number of translated node's unique IDs for this VariantSet.
```

<a id="sym-415326"></a>

## UInterchangeVariantSetNode::GetCustomDependencyUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 71 · prototype

```
UE_API void UInterchangeVariantSetNode::GetCustomDependencyUids(TArray<FString> & OutDependencyUids) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414673)

Комментарий исходника

```
Retrieve all the translated node's unique IDs for this VariantSet.
```

<a id="sym-415327"></a>

## UInterchangeVariantSetNode::GetCustomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 77 · prototype

```
UE_API void UInterchangeVariantSetNode::GetCustomDependencyUid(const int32 Index,FString & OutDependencyUid) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414674)

Комментарий исходника

```
Retrieve the specified translated node's unique ID for this VariantSet.
```

<a id="sym-415328"></a>

## UInterchangeVariantSetNode::AddCustomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 83 · prototype

```
UE_API bool UInterchangeVariantSetNode::AddCustomDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414675)

Комментарий исходника

```
Add the specified translated node's unique ID to this VariantSet.
```

<a id="sym-415329"></a>

## UInterchangeVariantSetNode::RemoveCustomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 89 · prototype

```
UE_API bool UInterchangeVariantSetNode::RemoveCustomDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414676)

Комментарий исходника

```
Remove the specified translated node's unique ID from this VariantSet.
```

<a id="sym-415330"></a>

## UInterchangeSceneVariantSetsNode::UInterchangeSceneVariantSetsNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 105 · prototype

```
UE_API UInterchangeSceneVariantSetsNode::UInterchangeSceneVariantSetsNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414661)

<a id="sym-415331"></a>

## UInterchangeSceneVariantSetsNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 108 · function

```
FStringView UInterchangeSceneVariantSetsNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "SceneVariantSet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает TEXT("SceneVariantSet")
```

<a id="sym-415332"></a>

## UInterchangeSceneVariantSetsNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 116 · function

```
FString UInterchangeSceneVariantSetsNode::GetTypeName() const
```

AST · строки 116–120

```
118 Объявляет — const FString TypeName = TEXT("SceneVariantSetNode");
119 Возвращает TypeName
```

<a id="sym-415333"></a>

## UInterchangeSceneVariantSetsNode::GetCustomVariantSetUidCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 126 · prototype

```
UE_API int32 UInterchangeSceneVariantSetsNode::GetCustomVariantSetUidCount() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414662)

Комментарий исходника

```
Retrieve the number of VariantSets for this object.
```

<a id="sym-415334"></a>

## UInterchangeSceneVariantSetsNode::GetCustomVariantSetUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 132 · prototype

```
UE_API void UInterchangeSceneVariantSetsNode::GetCustomVariantSetUids(TArray<FString> & OutVariantUids) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414663)

Комментарий исходника

```
Retrieve all the VariantSets' unique ids for this object.
```

<a id="sym-415335"></a>

## UInterchangeSceneVariantSetsNode::GetCustomVariantSetUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 138 · prototype

```
UE_API void UInterchangeSceneVariantSetsNode::GetCustomVariantSetUid(const int32 Index,FString & OutVariantUid) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414664)

Комментарий исходника

```
Retrieve the specified VariantSet's unique id for this object.
```

<a id="sym-415336"></a>

## UInterchangeSceneVariantSetsNode::AddCustomVariantSetUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 144 · prototype

```
UE_API bool UInterchangeSceneVariantSetsNode::AddCustomVariantSetUid(const FString & VariantUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414665)

Комментарий исходника

```
Add the specified VariantSet's unique id to this object.
```

<a id="sym-415337"></a>

## UInterchangeSceneVariantSetsNode::RemoveCustomVariantSetUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVariantSetNode.h, строка 150 · prototype

```
UE_API bool UInterchangeSceneVariantSetsNode::RemoveCustomVariantSetUid(const FString & VariantUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414666)

Комментарий исходника

```
Remove the specified VariantSet's unique id from this object.
```

<a id="sym-415338"></a>

## UE::Interchange::FInterchangeVolumeNodeStaticData::GetCustomGridDependeciesBaseKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 16 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FInterchangeVolumeNodeStaticData::GetCustomGridDependeciesBaseKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414677)

<a id="sym-415339"></a>

## UE::Interchange::FInterchangeVolumeNodeStaticData::GetCustomFrameIndicesInAnimationBaseKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 17 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FInterchangeVolumeNodeStaticData::GetCustomFrameIndicesInAnimationBaseKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414678)

<a id="sym-415340"></a>

## UInterchangeVolumeNode::UInterchangeVolumeNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 31 · prototype

```
UE_API UInterchangeVolumeNode::UInterchangeVolumeNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414679)

<a id="sym-415341"></a>

## UInterchangeVolumeNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 33 · prototype

```
UE_API FString UInterchangeVolumeNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414680)

<a id="sym-415342"></a>

## UInterchangeVolumeNode::GetCustomFileName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 43 · prototype

```
UE_API bool UInterchangeVolumeNode::GetCustomFileName(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414681)

Комментарий исходника

```
Gets the filename of the file with volume data (e.g. "C:/MyFolder/File.vdb").

This is stored on the translated node as well as the source data, as a volume import may discover other
additional files in order to handle animated volume imports.
```

<a id="sym-415343"></a>

## UInterchangeVolumeNode::SetCustomFileName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 52 · prototype

```
UE_API bool UInterchangeVolumeNode::SetCustomFileName(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414682)

Комментарий исходника

```
Sets the filename of the file with volume data (e.g. "C:/MyFolder/File.vdb").

This is stored on the translated node as well as the source data, as a volume import may discover other
additional files in order to handle animated volume imports.
```

<a id="sym-415344"></a>

## UInterchangeVolumeNode::GetCustomGridDependeciesCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 59 · prototype

```
UE_API int32 UInterchangeVolumeNode::GetCustomGridDependeciesCount() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414683)

Комментарий исходника

```
Gets the number of UInterchangeVolumeGridNodes declared as dependencies by this volume node
(in other words, returns the number of volume grids contained in this file)
```

<a id="sym-415345"></a>

## UInterchangeVolumeNode::GetCustomGridDependecies

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 63 · prototype

```
UE_API void UInterchangeVolumeNode::GetCustomGridDependecies(TArray<FString> & OutDependencies) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414684)

Комментарий исходника

```
Gets the Node IDs of UInterchangeVolumeGridNodes declared as dependencies by this volume node
```

<a id="sym-415346"></a>

## UInterchangeVolumeNode::GetCustomGridDependency

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 67 · prototype

```
UE_API void UInterchangeVolumeNode::GetCustomGridDependency(const int32 Index,FString & OutDependency) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414685)

Комментарий исходника

```
Gets the Node ID of an UInterchangeVolumeGridNode dependency
```

<a id="sym-415347"></a>

## UInterchangeVolumeNode::AddCustomGridDependency

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 71 · prototype

```
UE_API bool UInterchangeVolumeNode::AddCustomGridDependency(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414686)

Комментарий исходника

```
Sets the Node ID of an UInterchangeVolumeGridNode dependency
```

<a id="sym-415348"></a>

## UInterchangeVolumeNode::RemoveCustomGridDependency

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 75 · prototype

```
UE_API bool UInterchangeVolumeNode::RemoveCustomGridDependency(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414687)

Комментарий исходника

```
Removes the Node ID of an UInterchangeVolumeGridNode dependency
```

<a id="sym-415349"></a>

## UInterchangeVolumeNode::GetCustomAnimationID

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 82 · prototype

```
UE_API bool UInterchangeVolumeNode::GetCustomAnimationID(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414688)

Комментарий исходника

```
Gets an identifier that is shared by all volume nodes that correspond to the same animation
(i.e. every volume node within the animation will have the same AnimationID)
```

<a id="sym-415350"></a>

## UInterchangeVolumeNode::SetCustomAnimationID

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 89 · prototype

```
UE_API bool UInterchangeVolumeNode::SetCustomAnimationID(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414689)

Комментарий исходника

```
Sets an identifier that is shared by all volume nodes that correspond to the same animation
(i.e. every volume node within the animation will have the same AnimationID)
```

<a id="sym-415351"></a>

## UInterchangeVolumeNode::GetCustomFrameIndicesInAnimation

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 96 · prototype

```
UE_API void UInterchangeVolumeNode::GetCustomFrameIndicesInAnimation(TArray<int32> & OutAnimationIndices) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414690)

Комментарий исходника

```
Get the frame indices for which this volume is displayed within the animation that it belongs to, if any
(e.g. if this had [2, 3] then frames 2 and 3 of the animation with AnimationID should display this volume)
```

<a id="sym-415352"></a>

## UInterchangeVolumeNode::GetCustomFrameIndexInAnimation

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 100 · prototype

```
UE_API void UInterchangeVolumeNode::GetCustomFrameIndexInAnimation(int32 IndexIndex,int32 & OutIndex) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414691)

Комментарий исходника

```
Gets one of the frame indices for which this volume is displayed within the animation that it belongs to, if any
```

<a id="sym-415353"></a>

## UInterchangeVolumeNode::AddCustomFrameIndexInAnimation

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 104 · prototype

```
UE_API bool UInterchangeVolumeNode::AddCustomFrameIndexInAnimation(int32 Index)
```

[Разбор связанной реализации](symbols-0415.md#sym-414692)

Комментарий исходника

```
Adds a frame index for which this volume is displayed within the animation that it belongs to, if any
```

<a id="sym-415354"></a>

## UInterchangeVolumeNode::RemoveCustomFrameIndexInAnimation

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 108 · prototype

```
UE_API bool UInterchangeVolumeNode::RemoveCustomFrameIndexInAnimation(int32 Index)
```

[Разбор связанной реализации](symbols-0415.md#sym-414693)

Комментарий исходника

```
Removes a frame index for which this volume is displayed within the animation that it belongs to, if any
```

<a id="sym-415355"></a>

## UInterchangeVolumeNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 111 · prototype

```
UInterchangeVolumeNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(FileName)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415356"></a>

## UInterchangeVolumeNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 112 · prototype

```
UInterchangeVolumeNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AnimationID)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415357"></a>

## UInterchangeVolumeGridNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 136 · prototype

```
UE_API FString UInterchangeVolumeGridNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414694)

<a id="sym-415358"></a>

## UInterchangeVolumeGridNode::GetCustomElementType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 141 · prototype

```
UE_API bool UInterchangeVolumeGridNode::GetCustomElementType(EVolumeGridElementType & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414695)

Комментарий исходника

```
Gets the datatype of the value of each voxel in the grid
```

<a id="sym-415359"></a>

## UInterchangeVolumeGridNode::SetCustomElementType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 145 · prototype

```
UE_API bool UInterchangeVolumeGridNode::SetCustomElementType(const EVolumeGridElementType & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414696)

Комментарий исходника

```
Sets the datatype of the value of each voxel in the grid
```

<a id="sym-415360"></a>

## UInterchangeVolumeGridNode::GetCustomNumComponents

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 149 · prototype

```
UE_API bool UInterchangeVolumeGridNode::GetCustomNumComponents(int32 & NumComponents) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414697)

Комментарий исходника

```
Gets the number of components of each voxel of the grid (e.g. 3 components for a vector grid)
```

<a id="sym-415361"></a>

## UInterchangeVolumeGridNode::SetCustomNumComponents

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 153 · prototype

```
UE_API bool UInterchangeVolumeGridNode::SetCustomNumComponents(const int32 & NumComponents)
```

[Разбор связанной реализации](symbols-0415.md#sym-414698)

Комментарий исходника

```
Sets the number of components of each voxel of the grid (e.g. 3 components for a vector grid)
```

<a id="sym-415362"></a>

## UInterchangeVolumeGridNode::GetCustomGridTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 157 · prototype

```
UE_API bool UInterchangeVolumeGridNode::GetCustomGridTransform(FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414699)

Комментарий исходника

```
Gets the grid transform contained in the volume file
```

<a id="sym-415363"></a>

## UInterchangeVolumeGridNode::SetCustomGridTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 161 · prototype

```
UE_API bool UInterchangeVolumeGridNode::SetCustomGridTransform(const FTransform & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414700)

Комментарий исходника

```
Sets the grid transform contained in the volume file
```

<a id="sym-415364"></a>

## UInterchangeVolumeGridNode::GetCustomGridActiveAABBMin

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 165 · prototype

```
UE_API bool UInterchangeVolumeGridNode::GetCustomGridActiveAABBMin(FIntVector & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414701)

Комментарий исходника

```
Gets the min X, Y and Z of the grid's active axis-aligned bounding box.
```

<a id="sym-415365"></a>

## UInterchangeVolumeGridNode::SetCustomGridActiveAABBMin

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 169 · prototype

```
UE_API bool UInterchangeVolumeGridNode::SetCustomGridActiveAABBMin(const FIntVector & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414702)

Комментарий исходника

```
Sets the min X, Y and Z of the grid's active axis-aligned bounding box.
```

<a id="sym-415366"></a>

## UInterchangeVolumeGridNode::GetCustomGridActiveAABBMax

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 173 · prototype

```
UE_API bool UInterchangeVolumeGridNode::GetCustomGridActiveAABBMax(FIntVector & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414703)

Комментарий исходника

```
Gets the max X, Y and Z of the grid's active axis-aligned bounding box.
```

<a id="sym-415367"></a>

## UInterchangeVolumeGridNode::SetCustomGridActiveAABBMax

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 177 · prototype

```
UE_API bool UInterchangeVolumeGridNode::SetCustomGridActiveAABBMax(const FIntVector & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414704)

Комментарий исходника

```
Sets the max X, Y and Z of the grid's active axis-aligned bounding box.
```

<a id="sym-415368"></a>

## UInterchangeVolumeGridNode::GetCustomGridActiveDimensions

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 181 · prototype

```
UE_API bool UInterchangeVolumeGridNode::GetCustomGridActiveDimensions(FIntVector & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414705)

Комментарий исходника

```
Gets the size of the grid, in voxels.
```

<a id="sym-415369"></a>

## UInterchangeVolumeGridNode::SetCustomGridActiveDimensions

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 185 · prototype

```
UE_API bool UInterchangeVolumeGridNode::SetCustomGridActiveDimensions(const FIntVector & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414706)

Комментарий исходника

```
Sets the size of the grid, in voxels.
```

<a id="sym-415370"></a>

## UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 188 · prototype

```
UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ElementType)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415371"></a>

## UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 189 · prototype

```
UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(NumComponents)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415372"></a>

## UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 190 · prototype

```
UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(GridTransform)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415373"></a>

## UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 191 · prototype

```
UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(GridActiveAABBMin)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415374"></a>

## UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 192 · prototype

```
UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(GridActiveAABBMax)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415375"></a>

## UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeNode.h, строка 193 · prototype

```
UInterchangeVolumeGridNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(GridActiveDim)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-415376"></a>

## UInterchangeVolumeTextureNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeVolumeTextureNode.h, строка 21 · function

```
FString UInterchangeVolumeTextureNode::GetTypeName() const
```

AST · строки 21–25

```
23 Объявляет — const FString TypeName = TEXT("VolumeTextureNode");
24 Возвращает TypeName
```

<a id="sym-415377"></a>

## UE::Interchange::Private::HashString

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 22 · function

```
FString UE::Interchange::Private::HashString(const FString & String)
```

AST · строки 22–39

```
24 Объявляет — TArray<uint8> TempBytes;
25 Вызывает TempBytes.Reserve(64)
27 Объявляет — FMemoryWriter Ar(TempBytes, /*bIsPersistent=*/ true);
29 Объявляет — FString& NonConst = *const_cast<FString*>(&String);
30 Операция — Ar << NonConst
31 Объявляет — FSHA1 Sha;
32 Вызывает Sha.Update(TempBytes.GetData(), TempBytes.Num() * TempBytes.GetTypeSize())
33 Вызывает Sha.Final()
35 Объявляет — uint32 Hash[5];
36 Вызывает Sha.GetHash((uint8*)Hash)
37 Объявляет — FGuid Guid = FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3]);
38 Возвращает Guid.ToString(EGuidFormats::Base36Encoded)
```

<a id="sym-415378"></a>

## UE::Interchange::FAnimationPayloadData::SerializeBaked

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 41 · function

```
void UE::Interchange::FAnimationPayloadData::SerializeBaked(FArchive & Ar)
```

AST · строки 41–47

```
43 Операция — Ar << BakeFrequency
44 Операция — Ar << RangeStartTime
45 Операция — Ar << RangeEndTime
46 Операция — Ar << Transforms
```

<a id="sym-415379"></a>

## UE::Interchange::FAnimationPayloadData::CalculateDataFor

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 49 · function

```
void UE::Interchange::FAnimationPayloadData::CalculateDataFor(const EInterchangeAnimationPayLoadType & ToType,const FTransform & DefaultTransform)
```

AST · строки 49–146

```
51 Ветка препроцессора — #if WITH_ENGINE
52   Если (PayloadKey.Type == EInterchangeAnimationPayLoadType::CURVE && ToType == EInterchangeAnimationPayLoadType::STEPCURVE)
56     Вызывает StepCurves.Reserve(Curves.Num())
57     Перебор — for (const FRichCurve& RichCurve : Curves)
59       Объявляет — FInterchangeStepCurve& StepCurve = StepCurves.AddDefaulted_GetRef();
60       Объявляет — const int32 KeyCount = RichCurve.GetNumKeys();
61       Вызывает StepCurve.KeyTimes.AddZeroed(KeyCount)
62       Объявляет — TArray<float> KeyValues;
63       Вызывает KeyValues.AddZeroed(KeyCount)
64       Объявляет — int32 KeyIndex = 0;
65       Цикл — for (FKeyHandle KeyHandle = RichCurve.GetFirstKeyHandle(); KeyHandle != FKeyHandle::Invalid(); KeyHandle = RichCurve.GetNextKey(KeyHandle), ++KeyIndex)
67         Записывает в StepCurve.KeyTimes[KeyIndex] значение RichCurve.GetKeyTime(KeyHandle)
68         Записывает в KeyValues[KeyIndex] значение RichCurve.GetKeyValue(KeyHandle)
70       Записывает в StepCurve.FloatKeyValues значение MoveTemp(KeyValues)
72     Записывает в AdditionalSupportedType значение ToType
74   Иначе
74     Если (PayloadKey.Type == EInterchangeAnimationPayLoadType::CURVE && ToType == EInterchangeAnimationPayLoadType::BAKED)
77       Если (Curves.Num() != 9)
79         Завершает вызов без значения
83       Записывает в RangeEndTime значение -FLT_MAX
84       Перебор — for (const FRichCurve& Curve : Curves)
86         Объявляет — const TArray<FRichCurveKey>& CurveKeys = Curve.GetConstRefOfKeys();
87         Перебор — for (const FRichCurveKey& CurveKey : CurveKeys)
89           Если (RangeEndTime < CurveKey.Time)
91             Записывает в RangeEndTime значение CurveKey.Time
95       Если (RangeEndTime < 0)
97         Записывает в RangeEndTime значение 0
100       Объявляет — const double BakeInterval = 1.0 / (BakeFrequency != 0.0 ? BakeFrequency : DEFAULT_SAMPLERATE);
101       Объявляет — const double SequenceLength = FMath::Max<double>(FMath::Max<double>(RangeEndTime - RangeStartTime, BakeInterval), MINIMUM_ANIMATION_LENGTH);
102       Объявляет — int32 BakeKeyCount = FMath::RoundToInt32(SequenceLength * BakeFrequency) + 1;
104       Объявляет — auto EvaluateCurve = [this](const int32& CurveIndex, double CurrentTime, float DefaultValue) { if (Curves[CurveIndex].IsEmpty()) { return DefaultValue; } else { return Curves[CurveIndex].Eval(CurrentTime); } };
116       Объявляет — FVector DefaultTranslation = DefaultTransform.GetTranslation();
117       Объявляет — FVector DefaultEuler = DefaultTransform.GetRotation().Euler();
118       Объявляет — FVector DefaultScale = DefaultTransform.GetScale3D();
120       Объявляет — double CurrentTime = 0;
121       Цикл — for (int32 BakeIndex = 0; BakeIndex < BakeKeyCount; BakeIndex++, CurrentTime += BakeInterval)
123         Объявляет — FVector Translation;
124         Записывает в Translation.X значение EvaluateCurve(0, CurrentTime, DefaultTranslation.X)
125         Записывает в Translation.Y значение EvaluateCurve(1, CurrentTime, DefaultTranslation.Y)
126         Записывает в Translation.Z значение EvaluateCurve(2, CurrentTime, DefaultTranslation.Z)
128         Объявляет — FVector RotationEuler;
129         Записывает в RotationEuler.X значение EvaluateCurve(3, CurrentTime, DefaultEuler.X)
130         Записывает в RotationEuler.Y значение EvaluateCurve(4, CurrentTime, DefaultEuler.Y)
131         Записывает в RotationEuler.Z значение EvaluateCurve(5, CurrentTime, DefaultEuler.Z)
133         Объявляет — FVector Scale3d;
134         Записывает в Scale3d.X значение EvaluateCurve(6, CurrentTime, DefaultScale.X)
135         Записывает в Scale3d.Y значение EvaluateCurve(7, CurrentTime, DefaultScale.Y)
136         Записывает в Scale3d.Z значение EvaluateCurve(8, CurrentTime, DefaultScale.Z)
138         Объявляет — FTransform AnimKeyTransform(FRotator::MakeFromEuler(RotationEuler), Translation, Scale3d);
140         Вызывает Transforms.Add(AnimKeyTransform)
143       Записывает в AdditionalSupportedType значение ToType
```

<a id="sym-415380"></a>

## UE::Interchange::FAnimationPayloadData::CalculateDataFor::__anon39632f6a0102

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 105 · function

```
UE::Interchange::FAnimationPayloadData::CalculateDataFor::__anon39632f6a0102(const int32& CurveIndex, double CurrentTime, float DefaultValue)
```

Лямбда AST · строки 105–114

```
104 Захват лямбды — [this]
106 Если (Curves[CurveIndex].IsEmpty())
108   Возвращает DefaultValue
110 Иначе
112   Возвращает Curves[CurveIndex].Eval(CurrentTime)
```

<a id="sym-415381"></a>

## UE::Interchange::FAnimationPayloadQuery::GetHashString

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 148 · function

```
FString UE::Interchange::FAnimationPayloadQuery::GetHashString() const
```

AST · строки 148–157

```
150 Если (!HashStringCache.IsSet())
152   Объявляет — FString ResultPayloadUniqueId = PayloadKey.UniqueId + FString::FromInt(TimeDescription.GetHash());
153   Записывает в HashStringCache значение Private::HashString(ResultPayloadUniqueId)
156 Возвращает HashStringCache.GetValue()
```

<a id="sym-415382"></a>

## UE::Interchange::FAnimationPayloadQuery::ToJson

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 159 · function

```
FString UE::Interchange::FAnimationPayloadQuery::ToJson() const
```

AST · строки 159–181

```
161 Объявляет — TSharedPtr<FJsonObject> QueryObject = MakeShared<FJsonObject>();
163 Вызывает QueryObject->SetStringField(TEXT("SceneNodeUniqueID"), SceneNodeUniqueID)
165 Вызывает QueryObject->SetStringField(TEXT("PayloadKey.UniqueID"), PayloadKey.UniqueId)
166 Вызывает QueryObject->SetNumberField(TEXT("PayloadKey.Type"), (uint8)PayloadKey.Type)
168 Вызывает QueryObject->SetNumberField(TEXT("TimeDescription.BakeFrequency"), TimeDescription.BakeFrequency)
169 Вызывает QueryObject->SetNumberField(TEXT("TimeDescription.RangeStartSecond"), TimeDescription.RangeStartSecond)
170 Вызывает QueryObject->SetNumberField(TEXT("TimeDescription.RangeStopSecond"), TimeDescription.RangeStopSecond)
172 Объявляет — FString JsonString;
173 Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonString);
174 Если (!FJsonSerializer::Serialize(QueryObject.ToSharedRef(), JsonWriter))
177   Возвращает FString()
180 Возвращает JsonString
```

<a id="sym-415383"></a>

## UE::Interchange::FAnimationPayloadQuery::FromJson

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 183 · function

```
void UE::Interchange::FAnimationPayloadQuery::FromJson(const FString & JsonString)
```

AST · строки 183–206

```
185 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(JsonString);
187 Объявляет — TSharedPtr<FJsonObject> QueryObject;
188 Если (!FJsonSerializer::Deserialize(Reader, QueryObject) || !QueryObject.IsValid())
191   Завершает вызов без значения
194 Вызывает QueryObject->TryGetStringField(TEXT("SceneNodeUniqueID"), SceneNodeUniqueID)
196 Вызывает QueryObject->TryGetStringField(TEXT("PayloadKey.UniqueId"), PayloadKey.UniqueId)
197 Объявляет — uint8 Type;
198 Если (QueryObject->TryGetNumberField(TEXT("PayloadKey.Type"), Type))
200   Записывает в PayloadKey.Type значение EInterchangeAnimationPayLoadType(Type)
203 Вызывает QueryObject->TryGetNumberField(TEXT("TimeDescription.BakeFrequency"), TimeDescription.BakeFrequency)
204 Вызывает QueryObject->TryGetNumberField(TEXT("TimeDescription.RangeStartSecond"), TimeDescription.RangeStartSecond)
205 Вызывает QueryObject->TryGetNumberField(TEXT("TimeDescription.RangeStopSecond"), TimeDescription.RangeStopSecond)
```

<a id="sym-415384"></a>

## UE::Interchange::FAnimationPayloadQuery::ToJson

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 208 · function

```
FString UE::Interchange::FAnimationPayloadQuery::ToJson(const TArray<FAnimationPayloadQuery> & Queries)
```

AST · строки 208–225

```
210 Объявляет — TArray<TSharedPtr<FJsonValue>> QueriesJsonArray;
211 Перебор — for (const FAnimationPayloadQuery& Query : Queries)
214   Вызывает QueriesJsonArray.Add(MakeShared<FJsonValueString>(Query.ToJson()))
217 Объявляет — FString JsonString;
218 Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonString);
219 Если (!FJsonSerializer::Serialize(QueriesJsonArray, JsonWriter))
222   Возвращает FString()
224 Возвращает JsonString
```

<a id="sym-415385"></a>

## UE::Interchange::FAnimationPayloadQuery::FromJson

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 227 · function

```
void UE::Interchange::FAnimationPayloadQuery::FromJson(const FString & JsonString,TArray<FAnimationPayloadQuery> & Queries)
```

AST · строки 227–248

```
229 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(JsonString);
231 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonValueArray;
232 Если (!FJsonSerializer::Deserialize(Reader, JsonValueArray))
235   Завершает вызов без значения
238 Вызывает Queries.Reserve(JsonValueArray.Num())
240 Цикл — for (size_t QueryIndex = 0; QueryIndex < JsonValueArray.Num(); QueryIndex++)
242   Объявляет — FString QueryJsonString = JsonValueArray[QueryIndex]->AsString();
244   Объявляет — FAnimationPayloadQuery Query;
245   Вызывает Query.FromJson(QueryJsonString)
246   Вызывает Queries.Add(Query)
```

<a id="sym-415386"></a>

## FInterchangeCurveKey::ToRichCurveKey

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 252 · function

```
void FInterchangeCurveKey::ToRichCurveKey(FRichCurveKey & RichCurveKey) const
```

AST · строки 252–306

```
254 Записывает в RichCurveKey.Time значение Time
255 Записывает в RichCurveKey.Value значение Value
256 Выбор ветви — switch (InterpMode)
258   Ветка EInterchangeCurveInterpMode::Constant
259     Записывает в RichCurveKey.InterpMode значение ERichCurveInterpMode::RCIM_Constant
260     Выходит из ближайшего цикла или switch — break;
261   Ветка EInterchangeCurveInterpMode::Cubic
262     Записывает в RichCurveKey.InterpMode значение ERichCurveInterpMode::RCIM_Cubic
263     Выходит из ближайшего цикла или switch — break;
264   Ветка EInterchangeCurveInterpMode::Linear
265     Записывает в RichCurveKey.InterpMode значение ERichCurveInterpMode::RCIM_Linear
266     Выходит из ближайшего цикла или switch — break;
267   Ветка default
268     Записывает в RichCurveKey.InterpMode значение ERichCurveInterpMode::RCIM_None
269     Выходит из ближайшего цикла или switch — break;
271 Выбор ветви — switch (TangentMode)
273   Ветка EInterchangeCurveTangentMode::Auto
274     Записывает в RichCurveKey.TangentMode значение ERichCurveTangentMode::RCTM_Auto
275     Выходит из ближайшего цикла или switch — break;
276   Ветка EInterchangeCurveTangentMode::Break
277     Записывает в RichCurveKey.TangentMode значение ERichCurveTangentMode::RCTM_Break
278     Выходит из ближайшего цикла или switch — break;
279   Ветка EInterchangeCurveTangentMode::User
280     Записывает в RichCurveKey.TangentMode значение ERichCurveTangentMode::RCTM_User
281     Выходит из ближайшего цикла или switch — break;
282   Ветка default
283     Записывает в RichCurveKey.TangentMode значение ERichCurveTangentMode::RCTM_None
284     Выходит из ближайшего цикла или switch — break;
286 Выбор ветви — switch (TangentWeightMode)
288   Ветка EInterchangeCurveTangentWeightMode::WeightedArrive
289     Записывает в RichCurveKey.TangentWeightMode значение ERichCurveTangentWeightMode::RCTWM_WeightedArrive
290     Выходит из ближайшего цикла или switch — break;
291   Ветка EInterchangeCurveTangentWeightMode::WeightedBoth
292     Записывает в RichCurveKey.TangentWeightMode значение ERichCurveTangentWeightMode::RCTWM_WeightedBoth
293     Выходит из ближайшего цикла или switch — break;
294   Ветка EInterchangeCurveTangentWeightMode::WeightedLeave
295     Записывает в RichCurveKey.TangentWeightMode значение ERichCurveTangentWeightMode::RCTWM_WeightedLeave
296     Выходит из ближайшего цикла или switch — break;
297   Ветка default
298     Записывает в RichCurveKey.TangentWeightMode значение ERichCurveTangentWeightMode::RCTWM_WeightedNone
299     Выходит из ближайшего цикла или switch — break;
301 Записывает в RichCurveKey.ArriveTangent значение ArriveTangent
302 Записывает в RichCurveKey.ArriveTangentWeight значение ArriveTangentWeight
303 Записывает в RichCurveKey.LeaveTangent значение LeaveTangent
304 Записывает в RichCurveKey.LeaveTangentWeight значение LeaveTangentWeight
```

<a id="sym-415387"></a>

## FInterchangeCurveKey::Serialize

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 309 · function

```
void FInterchangeCurveKey::Serialize(FArchive & Ar)
```

AST · строки 309–320

```
311 Операция — Ar << InterpMode
312 Операция — Ar << TangentMode
313 Операция — Ar << TangentWeightMode
314 Операция — Ar << Time
315 Операция — Ar << Value
316 Операция — Ar << ArriveTangent
317 Операция — Ar << ArriveTangentWeight
318 Операция — Ar << LeaveTangent
319 Операция — Ar << LeaveTangentWeight
```

<a id="sym-415388"></a>

## FInterchangeCurve::ToRichCurve

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 323 · function

```
void FInterchangeCurve::ToRichCurve(FRichCurve & OutRichCurve) const
```

AST · строки 323–332

```
325 Вызывает OutRichCurve.Keys.Reserve(Keys.Num())
326 Перебор — for (const FInterchangeCurveKey& CurveKey : Keys)
328   Объявляет — FKeyHandle RichCurveKeyHandle = OutRichCurve.AddKey(CurveKey.Time, CurveKey.Value);
329   Вызывает CurveKey.ToRichCurveKey(OutRichCurve.GetKey(RichCurveKeyHandle))
331 Вызывает OutRichCurve.AutoSetTangents()
```

<a id="sym-415389"></a>

## FInterchangeCurve::Serialize

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 335 · function

```
void FInterchangeCurve::Serialize(FArchive & Ar)
```

AST · строки 335–338

```
337 Операция — Ar << Keys
```

<a id="sym-415390"></a>

## FInterchangeStepCurve::RemoveRedundantKeys

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 340 · function

```
void FInterchangeStepCurve::RemoveRedundantKeys(float Threshold)
```

AST · строки 340–384

```
342 Объявляет — const int32 KeyCount = KeyTimes.Num();
343 Если (KeyCount < 2)
346   Завершает вызов без значения
349 Если (FloatKeyValues.IsSet())
351   Вызывает InternalRemoveRedundantKey<float>(FloatKeyValues.GetValue(), [Threshold](const float& ValueA, const float& ValueB) { return FMath::IsNearlyEqual(ValueA, ValueB, Threshold); })
356 Иначе
356   Если (IntegerKeyValues.IsSet())
358     Вызывает InternalRemoveRedundantKey<int32>(IntegerKeyValues.GetValue(), [](const int32& ValueA, const int32& ValueB) { return ValueA == ValueB; })
363   Иначе
363     Если (StringKeyValues.IsSet())
365       Вызывает InternalRemoveRedundantKey<FString>(StringKeyValues.GetValue(), [](const FString& ValueA, const FString& ValueB) { return ValueA == ValueB; })
370     Иначе
370       Если (BooleanKeyValues.IsSet())
372         Вызывает InternalRemoveRedundantKey<bool>(BooleanKeyValues.GetValue(), [](bool ValueA, bool ValueB) { return ValueA == ValueB; })
377       Иначе
377         Если (ByteKeyValues.IsSet())
379           Вызывает InternalRemoveRedundantKey<uint8>(ByteKeyValues.GetValue(), [](uint8 ValueA, uint8 ValueB) { return ValueA == ValueB; })
```

<a id="sym-415391"></a>

## FInterchangeStepCurve::RemoveRedundantKeys::__anon39632f6a0202

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 352 · function

```
FInterchangeStepCurve::RemoveRedundantKeys::__anon39632f6a0202(const float& ValueA, const float& ValueB)
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — [Threshold]
353 Возвращает FMath::IsNearlyEqual(ValueA, ValueB, Threshold)
```

<a id="sym-415392"></a>

## FInterchangeStepCurve::RemoveRedundantKeys::__anon39632f6a0302

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 359 · function

```
FInterchangeStepCurve::RemoveRedundantKeys::__anon39632f6a0302(const int32& ValueA, const int32& ValueB)
```

Лямбда AST · строки 359–361

```
358 Захват лямбды — []
360 Возвращает ValueA == ValueB
```

<a id="sym-415393"></a>

## FInterchangeStepCurve::RemoveRedundantKeys::__anon39632f6a0402

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 366 · function

```
FInterchangeStepCurve::RemoveRedundantKeys::__anon39632f6a0402(const FString& ValueA, const FString& ValueB)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — []
367 Возвращает ValueA == ValueB
```

<a id="sym-415394"></a>

## FInterchangeStepCurve::RemoveRedundantKeys::__anon39632f6a0502

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 373 · function

```
FInterchangeStepCurve::RemoveRedundantKeys::__anon39632f6a0502(bool ValueA, bool ValueB)
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — []
374 Возвращает ValueA == ValueB
```

<a id="sym-415395"></a>

## FInterchangeStepCurve::RemoveRedundantKeys::__anon39632f6a0602

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 380 · function

```
FInterchangeStepCurve::RemoveRedundantKeys::__anon39632f6a0602(uint8 ValueA, uint8 ValueB)
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — []
381 Возвращает ValueA == ValueB
```

<a id="sym-415396"></a>

## FInterchangeStepCurve::Serialize

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 386 · function

```
void FInterchangeStepCurve::Serialize(FArchive & Ar)
```

AST · строки 386–394

```
388 Операция — Ar << KeyTimes
389 Операция — Ar << FloatKeyValues
390 Операция — Ar << ByteKeyValues
391 Операция — Ar << BooleanKeyValues
392 Операция — Ar << IntegerKeyValues
393 Операция — Ar << StringKeyValues
```

<a id="sym-415397"></a>

## FInterchangeStepCurve::InternalRemoveRedundantKey

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 397 · function

```
void FInterchangeStepCurve::InternalRemoveRedundantKey(TArray<ValueType> & Values,TFunctionRef<bool (const ValueType & ValueA,const ValueType & ValueB)> CompareFunction)
```

AST · строки 397–427

```
399 Объявляет — const int32 KeyCount = Values.Num();
400 Если (KeyCount == 0)
402   Завершает вызов без значения
405 Объявляет — TArray<float> NewKeyTimes;
406 Вызывает NewKeyTimes.Reserve(KeyCount)
407 Объявляет — TArray<ValueType> NewValues;
408 Вызывает NewValues.Reserve(KeyCount)
409 Объявляет — ValueType LastValue = Values[0];
411 Вызывает NewKeyTimes.Add(KeyTimes[0])
412 Вызывает NewValues.Add(Values[0])
413 Цикл — for (int32 KeyIndex = 1; KeyIndex < KeyCount; ++KeyIndex)
416   Если (!CompareFunction(LastValue, Values[KeyIndex]))
418     Записывает в LastValue значение Values[KeyIndex]
419     Вызывает NewKeyTimes.Add(KeyTimes[KeyIndex])
420     Вызывает NewValues.Add(Values[KeyIndex])
423 Вызывает NewKeyTimes.Shrink()
424 Вызывает NewValues.Shrink()
425 Записывает в KeyTimes значение MoveTemp(NewKeyTimes)
426 Записывает в Values значение MoveTemp(NewValues)
```

<a id="sym-415398"></a>

## FInterchangeStepCurve::InternalRemoveRedundantKey

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 429 · prototype

```
void FInterchangeStepCurve::InternalRemoveRedundantKey(TArray<float> & Values,TFunctionRef<bool (const float & ValueA,const float & ValueB)> CompareFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-415399"></a>

## FInterchangeStepCurve::InternalRemoveRedundantKey

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 430 · prototype

```
void FInterchangeStepCurve::InternalRemoveRedundantKey(TArray<int32> & Values,TFunctionRef<bool (const int32 & ValueA,const int32 & ValueB)> CompareFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-415400"></a>

## FInterchangeStepCurve::InternalRemoveRedundantKey

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonAnimationPayload.cpp, строка 431 · prototype

```
void FInterchangeStepCurve::InternalRemoveRedundantKey(TArray<FString> & Values,TFunctionRef<bool (const FString & ValueA,const FString & ValueB)> CompareFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-415401"></a>

## FInterchangeCommonParserModule::Get

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonParserModule.cpp, строка 9 · function

```
FInterchangeCommonParserModule & FInterchangeCommonParserModule::Get()
```

Границы Ctags · строки 9–12

```
11 Возвращает FModuleManager::LoadModuleChecked< FInterchangeCommonParserModule >(INTERCHANGECOMMONPARSER_MODULE_NAME)
```

<a id="sym-415402"></a>

## FInterchangeCommonParserModule::IsAvailable

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonParserModule.cpp, строка 14 · function

```
bool FInterchangeCommonParserModule::IsAvailable()
```

AST · строки 14–17

```
16 Возвращает FModuleManager::Get().IsModuleLoaded(INTERCHANGECOMMONPARSER_MODULE_NAME)
```

<a id="sym-415403"></a>

## FInterchangeCommonParserModule::StartupModule

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonParserModule.cpp, строка 19 · function

```
void FInterchangeCommonParserModule::StartupModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-415404"></a>

## IMPLEMENT_MODULE

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Private/InterchangeCommonParserModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FInterchangeCommonParserModule,InterchangeCommonParser)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-415405"></a>

## UE::Interchange::Private::HashString

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 22 · prototype

```
FString UE::Interchange::Private::HashString(const FString & String)
```

[Разбор связанной реализации](symbols-0416.md#sym-415377)

<a id="sym-415406"></a>

## UE::Interchange::FAnimationPayloadData::FAnimationPayloadData

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 55 · function

```
UE::Interchange::FAnimationPayloadData::FAnimationPayloadData(const FString & InSceneNodeUID,const FInterchangeAnimationPayLoadKey & InPayloadKey)
```

AST · строки 55–59

```
56 Инициализирует — : SceneNodeUniqueID(InSceneNodeUID) , PayloadKey(InPayloadKey)
58 Пустое тело функции.
```

<a id="sym-415407"></a>

## UE::Interchange::FAnimationPayloadData::SerializeBaked

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 61 · prototype

```
void UE::Interchange::FAnimationPayloadData::SerializeBaked(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0416.md#sym-415378)

<a id="sym-415408"></a>

## UE::Interchange::FAnimationPayloadData::CalculateDataFor

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 64 · prototype

```
void UE::Interchange::FAnimationPayloadData::CalculateDataFor(const EInterchangeAnimationPayLoadType & ToType,const FTransform & DefaultTransform=FTransform ())
```

[Разбор связанной реализации](symbols-0416.md#sym-415379)

Комментарий исходника

```
Conversions:
```

<a id="sym-415409"></a>

## UE::Interchange::FAnimationTimeDescription::FAnimationTimeDescription

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 73 · function

```
UE::Interchange::FAnimationTimeDescription::FAnimationTimeDescription()
```

AST · строки 73–78

```
74 Инициализирует — : BakeFrequency(0) , RangeStartSecond(0) , RangeStopSecond(0)
77 Пустое тело функции.
```

<a id="sym-415410"></a>

## UE::Interchange::FAnimationTimeDescription::FAnimationTimeDescription

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 80 · function

```
UE::Interchange::FAnimationTimeDescription::FAnimationTimeDescription(double InBakeFequency,double InRangeStartSecond,double InRangeStopSecond)
```

AST · строки 80–86

```
81 Инициализирует — : BakeFrequency(InBakeFequency) , RangeStartSecond(InRangeStartSecond) , RangeStopSecond(InRangeStopSecond)
84 Пустое тело функции.
```

<a id="sym-415411"></a>

## UE::Interchange::FAnimationTimeDescription::GetHash

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 88 · function

```
uint32 UE::Interchange::FAnimationTimeDescription::GetHash() const
```

AST · строки 88–91

```
90 Возвращает HashCombine(HashCombine(GetTypeHash(BakeFrequency), GetTypeHash(RangeStartSecond)), GetTypeHash(RangeStopSecond))
```

<a id="sym-415412"></a>

## UE::Interchange::FAnimationPayloadQuery::FAnimationPayloadQuery

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 101 · function

```
UE::Interchange::FAnimationPayloadQuery::FAnimationPayloadQuery()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-415413"></a>

## UE::Interchange::FAnimationPayloadQuery::FAnimationPayloadQuery

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 106 · function

```
UE::Interchange::FAnimationPayloadQuery::FAnimationPayloadQuery(const FString & InSceneNodeUniqueID,const FInterchangeAnimationPayLoadKey & InPayloadKey,double InBakeFequency=0,double InRangeStartSecond=0,double InRangeStopSecond=0)
```

AST · строки 106–112

```
107 Инициализирует — : SceneNodeUniqueID(InSceneNodeUniqueID) , PayloadKey(InPayloadKey) , TimeDescription(InBakeFequency, InRangeStartSecond, InRangeStopSecond)
110 Пустое тело функции.
```

<a id="sym-415414"></a>

## UE::Interchange::FAnimationPayloadQuery::GetHashString

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 114 · prototype

```
FString UE::Interchange::FAnimationPayloadQuery::GetHashString() const
```

[Разбор связанной реализации](symbols-0416.md#sym-415381)

<a id="sym-415415"></a>

## UE::Interchange::FAnimationPayloadQuery::ToJson

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 116 · prototype

```
FString UE::Interchange::FAnimationPayloadQuery::ToJson() const
```

[Разбор связанной реализации](symbols-0416.md#sym-415382)

<a id="sym-415416"></a>

## UE::Interchange::FAnimationPayloadQuery::FromJson

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 117 · prototype

```
void UE::Interchange::FAnimationPayloadQuery::FromJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0416.md#sym-415383)

<a id="sym-415417"></a>

## UE::Interchange::FAnimationPayloadQuery::ToJson

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 119 · prototype

```
FString UE::Interchange::FAnimationPayloadQuery::ToJson(const TArray<FAnimationPayloadQuery> & Queries)
```

[Разбор связанной реализации](symbols-0416.md#sym-415384)

<a id="sym-415418"></a>

## UE::Interchange::FAnimationPayloadQuery::FromJson

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 120 · prototype

```
void UE::Interchange::FAnimationPayloadQuery::FromJson(const FString & JsonString,TArray<FAnimationPayloadQuery> & Queries)
```

[Разбор связанной реализации](symbols-0416.md#sym-415385)

<a id="sym-415419"></a>

## FInterchangeCurveKey::ToRichCurveKey

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 215 · prototype

```
void FInterchangeCurveKey::ToRichCurveKey(FRichCurveKey & OutKey) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415386)

Комментарий исходника

```
Conversion to FRichCurve
```

<a id="sym-415420"></a>

## FInterchangeCurveKey::Serialize

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 218 · prototype

```
void FInterchangeCurveKey::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0416.md#sym-415387)

<a id="sym-415421"></a>

## operator <<

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 220 · function

```
FArchive & operator <<(FArchive & Ar,FInterchangeCurveKey & InterchangeCurveKey)
```

Границы Ctags · строки 220–224

```
222 Вызывает InterchangeCurveKey.Serialize(Ar)
223 Возвращает Ar
```

<a id="sym-415422"></a>

## FInterchangeCurve::ToRichCurve

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 240 · prototype

```
void FInterchangeCurve::ToRichCurve(FRichCurve & OutKey) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415388)

Комментарий исходника

```
Conversion to FRichCurve
```

<a id="sym-415423"></a>

## FInterchangeCurve::Serialize

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 243 · prototype

```
void FInterchangeCurve::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0416.md#sym-415389)

<a id="sym-415424"></a>

## operator <<

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 245 · function

```
FArchive & operator <<(FArchive & Ar,FInterchangeCurve & InterchangeCurve)
```

Границы Ctags · строки 245–249

```
247 Вызывает InterchangeCurve.Serialize(Ar)
248 Возвращает Ar
```

<a id="sym-415425"></a>

## FInterchangeStepCurve::RemoveRedundantKeys

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 268 · prototype

```
void FInterchangeStepCurve::RemoveRedundantKeys(float Threshold)
```

[Разбор связанной реализации](symbols-0416.md#sym-415390)

<a id="sym-415426"></a>

## FInterchangeStepCurve::Serialize

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 270 · prototype

```
void FInterchangeStepCurve::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0416.md#sym-415396)

<a id="sym-415427"></a>

## operator <<

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 272 · function

```
FArchive & operator <<(FArchive & Ar,FInterchangeStepCurve & InterchangeStepCurve)
```

Границы Ctags · строки 272–276

```
274 Вызывает InterchangeStepCurve.Serialize(Ar)
275 Возвращает Ar
```

<a id="sym-415428"></a>

## FInterchangeStepCurve::InternalRemoveRedundantKey

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonAnimationPayload.h, строка 280 · prototype

```
void FInterchangeStepCurve::InternalRemoveRedundantKey(TArray<ValueType> & Values,TFunctionRef<bool (const ValueType & ValueA,const ValueType & ValueB)> CompareFunction)
```

[Разбор связанной реализации](symbols-0416.md#sym-415397)

<a id="sym-415429"></a>

## FInterchangeCommonParserModule::Get

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonParserModule.h, строка 14 · prototype

```
FInterchangeCommonParserModule & FInterchangeCommonParserModule::Get()
```

[Разбор связанной реализации](symbols-0416.md#sym-415401)

<a id="sym-415430"></a>

## FInterchangeCommonParserModule::IsAvailable

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonParserModule.h, строка 15 · prototype

```
bool FInterchangeCommonParserModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0416.md#sym-415402)

<a id="sym-415431"></a>

## FInterchangeCommonParserModule::StartupModule

Plugins/Interchange/Runtime/Source/Parsers/CommonParser/Public/InterchangeCommonParserModule.h, строка 18 · prototype

```
void FInterchangeCommonParserModule::StartupModule()
```

[Разбор связанной реализации](symbols-0416.md#sym-415403)

<a id="sym-415432"></a>

## UE::Interchange::Private::FFbxParser::~FFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 43 · function

```
UE::Interchange::Private::FFbxParser::~FFbxParser()
```

AST · строки 43–47

```
45 Записывает в FbxHelper значение nullptr
46 Вызывает Reset()
```

<a id="sym-415433"></a>

## UE::Interchange::Private::FFbxParser::Reset

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 49 · function

```
void UE::Interchange::Private::FFbxParser::Reset()
```

AST · строки 49–66

```
51 Вызывает PayloadContexts.Reset()
53 Вызывает DESTROY_FBX_OBJECT(SDKImporter)
54 Вызывает DESTROY_FBX_OBJECT(SDKScene)
55 Если (SDKGeometryConverter)
57   Операция — delete SDKGeometryConverter
58   Записывает в SDKGeometryConverter значение nullptr
60 Вызывает DESTROY_FBX_OBJECT(SDKIoSettings)
61 Вызывает DESTROY_FBX_OBJECT(SDKManager)
62 Если (FbxHelper.IsValid())
64   Вызывает FbxHelper->Reset()
```

<a id="sym-415434"></a>

## UE::Interchange::Private::FFbxParser::GetFbxHelper

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 68 · function

```
const TSharedPtr<FFbxHelper> UE::Interchange::Private::FFbxParser::GetFbxHelper()
```

AST · строки 68–76

```
70 Если (!FbxHelper.IsValid())
72   Записывает в FbxHelper значение MakeShared<FFbxHelper>(bKeepFbxNamespace)
74 Вызывает check(FbxHelper.IsValid())
75 Возвращает FbxHelper
```

<a id="sym-415435"></a>

## UE::Interchange::Private::FFbxParser::LoadFbxFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 78 · function

```
bool UE::Interchange::Private::FFbxParser::LoadFbxFile(const FString & Filename,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 78–209

```
80 Записывает в SourceFilename значение Filename
81 Объявляет — int32 SDKMajor, SDKMinor, SDKRevision;
84 Записывает в SDKManager значение FbxManager::Create()
85 Если (!SDKManager)
87   Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
88   Записывает в Message->Text значение LOCTEXT("CannotCreateFBXManager", "Cannot create FBX SDK manager.")
89   Возвращает false
93 Записывает в SDKIoSettings значение FbxIOSettings::Create(SDKManager, IOSROOT)
94 Вызывает SDKIoSettings->SetBoolProp(IMP_FBX_MATERIAL, true)
95 Вызывает SDKIoSettings->SetBoolProp(IMP_FBX_TEXTURE, true)
96 Вызывает SDKIoSettings->SetBoolProp(IMP_FBX_LINK, true)
97 Вызывает SDKIoSettings->SetBoolProp(IMP_FBX_SHAPE, true)
98 Вызывает SDKIoSettings->SetBoolProp(IMP_FBX_GOBO, true)
99 Вызывает SDKIoSettings->SetBoolProp(IMP_FBX_ANIMATION, true)
100 Вызывает SDKIoSettings->SetBoolProp(IMP_SKINS, true)
101 Вызывает SDKIoSettings->SetBoolProp(IMP_DEFORMATION, true)
102 Вызывает SDKIoSettings->SetBoolProp(IMP_FBX_GLOBAL_SETTINGS, true)
103 Вызывает SDKIoSettings->SetBoolProp(IMP_TAKE, true)
104 Вызывает SDKManager->SetIOSettings(SDKIoSettings)
106 Записывает в SDKGeometryConverter значение new FbxGeometryConverter(SDKManager)
109 Записывает в SDKScene значение FbxScene::Create(SDKManager, "My Scene")
110 Если (!SDKScene)
112   Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
113   Записывает в Message->Text значение LOCTEXT("CannotCreateFBXScene", "Cannot create FBX SDK scene.")
114   Возвращает false
118 Записывает в SDKImporter значение FbxImporter::Create(SDKManager, "")
122 Вызывает FbxManager::GetFileFormatVersion(SDKMajor, SDKMinor, SDKRevision)
125 Объявляет — auto ReportOpenError = [this, &Filename]() { FFormatNamedArguments FilenameText { { TEXT("Filename"), FText::FromString(Filename) } }; UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>(); Message->Text = FText::Format(LOCTEXT("CannotOpenFBXFile", "Cannot open FBX file '{Filename}'."), FilenameText); };
135 Объявляет — const bool bImportStatus = SDKImporter->Initialize(TCHAR_TO_UTF8(*Filename));
136 Если (!bImportStatus)
138   Вызывает ReportOpenError()
139   Возвращает false
142 Объявляет — bool bStatus = SDKImporter->Import(SDKScene);
143 Если (!bStatus)
145   Вызывает ReportOpenError()
146   Возвращает false
150 Объявляет — FbxAMatrix AxisConversionInverseMatrix;
151 Вызывает FFbxConvert::ConvertScene(SDKScene, bConvertScene, bForceFrontXAxis, bConvertSceneUnit, FileDetails.AxisDirection, FileDetails.UnitSystem, AxisConversionInverseMatrix, JointOrientationMatrix)
154 Объявляет — FTransform AxisConversionInverseTransform = FFbxConvert::ConvertTransform<FTransform, FVector, FQuat>(AxisConversionInverseMatrix);
155 Объявляет — UInterchangeSourceNode* SourceNode = UInterchangeSourceNode::FindOrCreateUniqueInstance(&NodeContainer);
156 Вызывает SourceNode->SetCustomAxisConversionInverseTransform(AxisConversionInverseTransform)
160 Записывает в FrameRate значение FbxTime::GetFrameRate(SDKScene->GetGlobalSettings().GetTimeMode())
161 Записывает в FileDetails.FrameRate значение FString::Printf(TEXT("%.2f"), FrameRate)
162 Вызывает SourceNode->SetCustomSourceFrameRateNumerator(FrameRate)
163 Объявляет — constexpr double Denominator = 1.0;
164 Вызывает SourceNode->SetCustomSourceFrameRateDenominator(Denominator)
170 Вызывает SourceNode->SetCustomAlignSkeletalMeshInScene(true)
173 Вызывает SourceNode->SetCustomAllowSceneRootAsJoint(false)
176 Объявляет — int32 FileMajor, FileMinor, FileRevision;
177 Вызывает SDKImporter->GetFileVersion(FileMajor, FileMinor, FileRevision)
178 Записывает в FileDetails.FbxFileVersion значение FString::Printf(TEXT("%d.%d.%d"), FileMajor, FileMinor, FileRevision)
181 Записывает в FileDetails.FbxFileCreator значение UTF8_TO_TCHAR(SDKImporter->GetFileHeaderInfo()->mCreator.Buffer())
187 Записывает в bCreatorIsBlender значение FileDetails.FbxFileCreator.StartsWith(TEXT("Blender"))
190 Объявляет — FbxDocumentInfo* DocInfo = SDKImporter->GetSceneInfo();
191 Если (DocInfo)
193   Объявляет — FString LastSavedVendor(UTF8_TO_TCHAR(DocInfo->LastSaved_ApplicationVendor.Get().Buffer()));
194   Объявляет — FString LastSavedAppName(UTF8_TO_TCHAR(DocInfo->LastSaved_ApplicationName.Get().Buffer()));
195   Объявляет — FString LastSavedAppVersion(UTF8_TO_TCHAR(DocInfo->LastSaved_ApplicationVersion.Get().Buffer()));
197   Записывает в FileDetails.ApplicationVendor значение LastSavedVendor
198   Записывает в FileDetails.ApplicationName значение LastSavedAppName
199   Записывает в FileDetails.ApplicationVersion значение LastSavedAppVersion
201 Иначе
203   Записывает в FileDetails.ApplicationVendor значение TEXT("")
204   Записывает в FileDetails.ApplicationName значение TEXT("")
205   Записывает в FileDetails.ApplicationVersion значение TEXT("")
208 Возвращает true
```

<a id="sym-415436"></a>

## UE::Interchange::Private::FFbxParser::LoadFbxFile::__anonb8e3b1f30102

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 126 · function

```
UE::Interchange::Private::FFbxParser::LoadFbxFile::__anonb8e3b1f30102()
```

Лямбда AST · строки 126–133

```
125 Захват лямбды — [this, &Filename]
127 Объявляет — FFormatNamedArguments FilenameText { { TEXT("Filename"), FText::FromString(Filename) } };
131 Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
132 Записывает в Message->Text значение FText::Format(LOCTEXT("CannotOpenFBXFile", "Cannot open FBX file '{Filename}'."), FilenameText)
```

<a id="sym-415437"></a>

## UE::Interchange::Private::FFbxParser::FillContainerWithFbxScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 211 · function

```
void UE::Interchange::Private::FFbxParser::FillContainerWithFbxScene(UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 211–234

```
213 Вызывает CleanupFbxData()
215 Объявляет — FFbxMaterial FbxMaterial(*this);
216 Вызывает FbxMaterial.AddAllTextures(SDKScene, NodeContainer)
217 Вызывает FbxMaterial.AddAllMaterials(SDKScene, NodeContainer)
219 Объявляет — FFbxMesh FbxMesh(*this);
220 Вызывает FbxMesh.AddAllMeshes(SDKScene, SDKGeometryConverter, NodeContainer, PayloadContexts)
222 Объявляет — FFbxLight FbxLight(*this);
223 Вызывает FbxLight.AddAllLights(SDKScene, NodeContainer)
225 Объявляет — FFbxCamera FbxCamera(*this);
226 Вызывает FbxCamera.AddAllCameras(SDKScene, NodeContainer)
228 Объявляет — FFbxScene FbxScene(*this);
229 Вызывает FbxScene.AddHierarchy(SDKScene, NodeContainer, PayloadContexts)
230 Вызывает FbxScene.AddAnimation(SDKScene, NodeContainer, PayloadContexts)
231 Вызывает FbxScene.AddMorphTargetAnimations(SDKScene, NodeContainer, PayloadContexts, FbxMesh.GetMorphTargetAnimationsBuildingData())
233 Вызывает ProcessExtraInformation(NodeContainer)
```

<a id="sym-415438"></a>

## UE::Interchange::Private::FFbxParser::FetchPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 236 · function

```
bool UE::Interchange::Private::FFbxParser::FetchPayloadData(const FString & PayloadKey,const FString & PayloadFilepath)
```

AST · строки 236–251

```
238 Если (!PayloadContexts.Contains(PayloadKey))
240   Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
241   Записывает в Message->Text значение LOCTEXT("CannotRetrievePayload", "Cannot retrieve payload; payload key doesn't have any context.")
242   Возвращает false
247 Объявляет — FScopeLock Lock(&PayloadCriticalSection);
248 Объявляет — TSharedPtr<FPayloadContextBase>& PayloadContext = PayloadContexts.FindChecked(PayloadKey);
249 Возвращает PayloadContext->FetchPayloadToFile(*this, PayloadFilepath)
```

<a id="sym-415439"></a>

## UE::Interchange::Private::FFbxParser::FetchMeshPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 253 · function

```
bool UE::Interchange::Private::FFbxParser::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,const FString & PayloadFilepath)
```

AST · строки 253–268

```
255 Если (!PayloadContexts.Contains(PayloadKey))
257   Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
258   Записывает в Message->Text значение LOCTEXT("CannotRetrievePayload", "Cannot retrieve payload; payload key doesn't have any context.")
259   Возвращает false
264 Объявляет — FScopeLock Lock(&PayloadCriticalSection);
265 Объявляет — TSharedPtr<FPayloadContextBase>& PayloadContext = PayloadContexts.FindChecked(PayloadKey);
266 Возвращает PayloadContext->FetchMeshPayloadToFile(*this, MeshGlobalTransform, PayloadFilepath)
```

<a id="sym-415440"></a>

## UE::Interchange::Private::FFbxParser::FetchMeshPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 271 · function

```
bool UE::Interchange::Private::FFbxParser::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

AST · строки 271–286

```
273 Если (!PayloadContexts.Contains(PayloadKey))
275   Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
276   Записывает в Message->Text значение LOCTEXT("CannotRetrievePayload", "Cannot retrieve payload; payload key doesn't have any context.")
277   Возвращает false
282 Объявляет — FScopeLock Lock(&PayloadCriticalSection);
283 Объявляет — TSharedPtr<FPayloadContextBase>& PayloadContext = PayloadContexts.FindChecked(PayloadKey);
284 Возвращает PayloadContext->FetchMeshPayload(*this, MeshGlobalTransform, OutMeshPayloadData)
```

<a id="sym-415441"></a>

## UE::Interchange::Private::FFbxParser::FetchAnimationBakeTransformPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 289 · function

```
bool UE::Interchange::Private::FFbxParser::FetchAnimationBakeTransformPayload(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries,const FString & ResultFolder,FCriticalSection * ResultPayloadsCriticalSection,TAtomic<int64> & UniqueIdCounter,TMap<FString,FString> & ResultPayloads)
```

AST · строки 289–317

```
292 Объявляет — FScopeLock Lock(&PayloadCriticalSection);
294 Объявляет — TMap<uint32, TArray<const UE::Interchange::FAnimationPayloadQuery*>> PayloadQueriesGrouped;
296 Перебор — for (const UE::Interchange::FAnimationPayloadQuery& PayloadQuery : PayloadQueries)
298   Объявляет — TArray<const UE::Interchange::FAnimationPayloadQuery*>& PayloadQueriesForHash = PayloadQueriesGrouped.FindOrAdd(PayloadQuery.TimeDescription.GetHash());
299   Вызывает PayloadQueriesForHash.Add(&PayloadQuery)
302 Объявляет — TArray<FText> OutErrorMessages;
304 Объявляет — bool bResult = true;
305 Перебор — for (const TPair<uint32, TArray<const UE::Interchange::FAnimationPayloadQuery*>>& Group : PayloadQueriesGrouped)
307   Записывает в bResult значение FFbxAnimation::FetchAnimationBakeTransformPayload(*this, GetSDKScene(), PayloadContexts, Group.Value, ResultFolder, ResultPayloadsCriticalSection, UniqueIdCounter, ResultPayloads, OutErrorMessages) && bResult
310 Перебор — for (const FText& ErrorMessage : OutErrorMessages)
312   Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
313   Записывает в Message->Text значение ErrorMessage
316 Возвращает bResult
```

<a id="sym-415442"></a>

## UE::Interchange::Private::FFbxParser::CleanupFbxData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 319 · function

```
void UE::Interchange::Private::FFbxParser::CleanupFbxData()
```

AST · строки 319–431

```
321 Объявляет — auto ReportAndSetNoName = [this](FbxObject* Object, const FString& ObjectName) { Object->SetName(TCHAR_TO_UTF8(*ObjectName)); if (!GIsAutomationTesting) { UInterchangeResultDisplay_Generic* Message = AddMessage<UInterchangeResultDisplay_Generic>(); Message->Text = FText::Format(LOCTEXT("CleanupFbxData_NoObjectName", "Interchange FBX file Loading: Found object with no name, new object name is '{0}'"), FText::FromString(ObjectName)); } };
335 Объявляет — auto MakeFbxObjectNameUnique = [this](FbxObject* Object, TMap<FString, int32>& Names, bool bUseNCL = true, bool bUseNodeRules = false) { FString NodeName = UTF8_TO_TCHAR(Object->GetName()); FString UniqueNodeName = NodeName; if (!bUseNodeRules) { //Manage namespaces should be done before sanitizing since it relies on the ":" character GetFbxHelper()->ManageNamespaceAndRenameObject(UniqueNodeName, Object); } //Make sure to use the sanitized name to avoid name collisions later on UE::Interchange::SanitizeName(UniqueNodeName); if (int32* Count = Names.Find(UniqueNodeName)) { (*Count)++; if (bUseNodeRules) { //if we are using node rules then its expected to fix the name facing towards Interchange, instead of right in place (in FBX struct). UniqueNodeName = NodeName + (bUseNCL ? TEXT("_ncl_") : TEXT("")) + FString::FromInt(*Count); Object->SetName(TCHAR_TO_UTF8(*UniqueNodeName)); } else { UniqueNodeName += (bUseNCL ? TEXT("_ncl_") : TEXT("")) + FString::FromInt(*Count); Object->SetName(TCHAR_TO_UTF8(*UniqueNodeName)); } if (!GIsAutomationTesting) { UInterchangeResultDisplay_Generic* Message = AddMessage<UInterchangeResultDisplay_Generic>(); Message->Text = FText::Format(LOCTEXT("CleanupFbxData_NodeNameClash", "FBX File Loading: Found name clash, object '{0}' was renamed to '{1}'"), FText::FromString(NodeName), FText::FromString(UniqueNodeName)); } } else { Names.Add(UniqueNodeName, 0); } };
379 Объявляет — TMap<FString, int32> NodeNames;
380 Цикл — for (int32 NodeIndex = 0; NodeIndex < SDKScene->GetNodeCount(); ++NodeIndex)
382   Объявляет — FbxNode* Node = SDKScene->GetNode(NodeIndex);
383   Объявляет — FString NodeName = UTF8_TO_TCHAR(Node->GetName());
384   Объявляет — bool bUseNCL = false;
385   Если (NodeName.IsEmpty())
387     Записывает в bUseNCL значение true
388     Вызывает ReportAndSetNoName(Node, TEXT("Node"))
390   Вызывает MakeFbxObjectNameUnique(Node, NodeNames, bUseNCL, true)
396 Объявляет — TMap<FString, int32> MeshNames;
397 Цикл — for (int32 GeometryIndex = 0; GeometryIndex < SDKScene->GetGeometryCount(); ++GeometryIndex)
399   Объявляет — FbxGeometry* Geometry = SDKScene->GetGeometry(GeometryIndex);
400   Если (Geometry->GetAttributeType() != FbxNodeAttribute::eMesh)
402     Переходит к следующей итерации — continue;
404   Объявляет — FbxMesh* Mesh = static_cast<FbxMesh*>(Geometry);
405   Если (!Mesh)
407     Переходит к следующей итерации — continue;
409   Объявляет — FString MeshName = UTF8_TO_TCHAR(Mesh->GetName());
410   Если (MeshName.IsEmpty())
412     Вызывает ReportAndSetNoName(Mesh, TEXT("Mesh"))
414   Вызывает MakeFbxObjectNameUnique(Mesh, MeshNames)
420 Объявляет — TMap<FString, int32> MaterialNames;
421 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < SDKScene->GetMaterialCount(); ++MaterialIndex)
423   Объявляет — FbxSurfaceMaterial* Material = SDKScene->GetMaterial(MaterialIndex);
424   Объявляет — FString MaterialName = UTF8_TO_TCHAR(Material->GetName());
425   Если (MaterialName.IsEmpty())
427     Вызывает ReportAndSetNoName(Material, TEXT("Material"))
429   Вызывает MakeFbxObjectNameUnique(Material, MaterialNames)
```

<a id="sym-415443"></a>

## UE::Interchange::Private::FFbxParser::CleanupFbxData::__anonb8e3b1f30202

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 322 · function

```
UE::Interchange::Private::FFbxParser::CleanupFbxData::__anonb8e3b1f30202(FbxObject* Object, const FString& ObjectName)
```

Лямбда AST · строки 322–329

```
321 Захват лямбды — [this]
323 Вызывает Object->SetName(TCHAR_TO_UTF8(*ObjectName))
324 Если (!GIsAutomationTesting)
326   Объявляет — UInterchangeResultDisplay_Generic* Message = AddMessage<UInterchangeResultDisplay_Generic>();
327   Записывает в Message->Text значение FText::Format(LOCTEXT("CleanupFbxData_NoObjectName", "Interchange FBX file Loading: Found object with no name, new object name is '{0}'"), FText::FromString(ObjectName))
```

<a id="sym-415444"></a>

## UE::Interchange::Private::FFbxParser::CleanupFbxData::__anonb8e3b1f30302

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 336 · function

```
UE::Interchange::Private::FFbxParser::CleanupFbxData::__anonb8e3b1f30302(FbxObject* Object, TMap<FString, int32>& Names, bool bUseNCL = true, bool bUseNodeRules = false)
```

Лямбда AST · строки 336–374

```
335 Захват лямбды — [this]
337 Объявляет — FString NodeName = UTF8_TO_TCHAR(Object->GetName());
338 Объявляет — FString UniqueNodeName = NodeName;
340 Если (!bUseNodeRules)
343   Вызывает GetFbxHelper()->ManageNamespaceAndRenameObject(UniqueNodeName, Object)
347 Вызывает UE::Interchange::SanitizeName(UniqueNodeName)
349 Если (int32* Count = Names.Find(UniqueNodeName))
351   Операция — (*Count)++
352   Если (bUseNodeRules)
355     Записывает в UniqueNodeName значение NodeName + (bUseNCL ? TEXT("_ncl_") : TEXT("")) + FString::FromInt(*Count)
356     Вызывает Object->SetName(TCHAR_TO_UTF8(*UniqueNodeName))
358   Иначе
360     Обновляет UniqueNodeName операцией += с (bUseNCL ? TEXT("_ncl_") : TEXT("")) + FString::FromInt(*Count)
361     Вызывает Object->SetName(TCHAR_TO_UTF8(*UniqueNodeName))
364   Если (!GIsAutomationTesting)
366     Объявляет — UInterchangeResultDisplay_Generic* Message = AddMessage<UInterchangeResultDisplay_Generic>();
367     Записывает в Message->Text значение FText::Format(LOCTEXT("CleanupFbxData_NodeNameClash", "FBX File Loading: Found name clash, object '{0}' was renamed to '{1}'"), FText::FromString(NodeName), FText::FromString(UniqueNodeName))
370 Иначе
372   Вызывает Names.Add(UniqueNodeName, 0)
```

<a id="sym-415445"></a>

## UE::Interchange::Private::FFbxParser::ProcessExtraInformation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.cpp, строка 433 · function

```
void UE::Interchange::Private::FFbxParser::ProcessExtraInformation(UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 433–461

```
435 Объявляет — UInterchangeSourceNode* SourceNode = UInterchangeSourceNode::FindOrCreateUniqueInstance(&NodeContainer);
437 Вызывает SourceNode->SetExtraInformation(TEXT("File Version"), FileDetails.FbxFileVersion)
438 Вызывает SourceNode->SetExtraInformation(TEXT("File Creator"), FileDetails.FbxFileCreator)
439 Вызывает SourceNode->SetExtraInformation(TEXT("File Units"), FileDetails.UnitSystem)
440 Вызывает SourceNode->SetExtraInformation(TEXT("File Axis Direction"), FileDetails.AxisDirection)
441 Вызывает SourceNode->SetExtraInformation(TEXT("File Frame Rate"), FileDetails.FrameRate)
445 Объявляет — using namespace UE::Interchange;
446 Если (!FileDetails.ApplicationVendor.IsEmpty())
448   Вызывает SourceNode->SetExtraInformation(FSourceNodeExtraInfoStaticData::GetApplicationVendorExtraInfoKey(), FileDetails.ApplicationVendor)
451 Если (!FileDetails.ApplicationName.IsEmpty())
453   Вызывает SourceNode->SetExtraInformation(FSourceNodeExtraInfoStaticData::GetApplicationNameExtraInfoKey(), FileDetails.ApplicationName)
456 Если (!FileDetails.ApplicationVersion.IsEmpty())
458   Вызывает SourceNode->SetExtraInformation(FSourceNodeExtraInfoStaticData::GetApplicationVersionExtraInfoKey(), FileDetails.ApplicationVersion)
```

<a id="sym-415446"></a>

## UE::Interchange::Private::IFbxParser::~IFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 42 · prototype

```
UE::Interchange::Private::IFbxParser::~IFbxParser()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-415447"></a>

## UE::Interchange::Private::IFbxParser::GetName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 44 · prototype

```
const TCHAR * UE::Interchange::Private::IFbxParser::GetName()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-415448"></a>

## UE::Interchange::Private::IFbxParser::IsThreadSafe

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 46 · function

```
bool UE::Interchange::Private::IFbxParser::IsThreadSafe()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-415449"></a>

## UE::Interchange::Private::IFbxParser::SetResultContainer

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 48 · prototype

```
void UE::Interchange::Private::IFbxParser::SetResultContainer(UInterchangeResultsContainer * Result)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-415450"></a>

## UE::Interchange::Private::IFbxParser::SetConvertSettings

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 49 · prototype

```
void UE::Interchange::Private::IFbxParser::SetConvertSettings(const bool InbConvertScene,const bool InbForceFrontXAxis,const bool InbConvertSceneUnit,const bool InbKeepFbxNamespace,const bool InbConsiderClusterBeforePoseForMeshBindPose)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-415451"></a>

## UE::Interchange::Private::IFbxParser::LoadFbxFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 52 · prototype

```
bool UE::Interchange::Private::IFbxParser::LoadFbxFile(const FString & Filename,UInterchangeBaseNodeContainer & NodeContainer)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-415452"></a>

## UE::Interchange::Private::IFbxParser::FillContainerWithFbxScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 55 · prototype

```
void UE::Interchange::Private::IFbxParser::FillContainerWithFbxScene(UInterchangeBaseNodeContainer & NodeContainer)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-415453"></a>

## UE::Interchange::Private::IFbxParser::FetchPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 58 · prototype

```
bool UE::Interchange::Private::IFbxParser::FetchPayloadData(const FString & PayloadKey,const FString & PayloadFilepath)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-415454"></a>

## UE::Interchange::Private::IFbxParser::FetchMeshPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 61 · prototype

```
bool UE::Interchange::Private::IFbxParser::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,const FString & PayloadFilepath)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-415455"></a>

## UE::Interchange::Private::IFbxParser::FetchMeshPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 63 · prototype

```
bool UE::Interchange::Private::IFbxParser::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-415456"></a>

## UE::Interchange::Private::IFbxParser::FetchTexturePayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 64 · function

```
bool UE::Interchange::Private::IFbxParser::FetchTexturePayload(const FString & PayloadKey,TOptional<TArray64<uint8>> & OutTexturePayloadData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-415457"></a>

## UE::Interchange::Private::IFbxParser::FetchAnimationBakeTransformPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 70 · prototype

```
bool UE::Interchange::Private::IFbxParser::FetchAnimationBakeTransformPayload(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries,const FString & ResultFolder,FCriticalSection * ResultPayloadsCriticalSection,TAtomic<int64> & UniqueIdCounter,TMap<FString,FString> & ResultPayloads)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-415458"></a>

## UE::Interchange::Private::IFbxParser::Reset

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 71 · prototype

```
void UE::Interchange::Private::IFbxParser::Reset()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-415459"></a>

## UE::Interchange::Private::FFbxParser::FFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 77 · function

```
UE::Interchange::Private::FFbxParser::FFbxParser(TWeakObjectPtr<UInterchangeResultsContainer> InResultsContainer)
```

AST · строки 77–79

```
78 Инициализирует — : ResultsContainer(InResultsContainer)
79 Пустое тело функции.
```

<a id="sym-415460"></a>

## UE::Interchange::Private::FFbxParser::GetName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 81 · function

```
const TCHAR * UE::Interchange::Private::FFbxParser::GetName()
```

Возвращает результат TEXT с аргументами "FBXSDK". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает TEXT("FBXSDK")
```

<a id="sym-415461"></a>

## UE::Interchange::Private::FFbxParser::~FFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 86 · prototype

```
UE::Interchange::Private::FFbxParser::~FFbxParser()
```

[Разбор связанной реализации](symbols-0416.md#sym-415432)

<a id="sym-415462"></a>

## UE::Interchange::Private::FFbxParser::Reset

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 88 · prototype

```
void UE::Interchange::Private::FFbxParser::Reset()
```

[Разбор связанной реализации](symbols-0416.md#sym-415433)

<a id="sym-415463"></a>

## UE::Interchange::Private::FFbxParser::SetResultContainer

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 90 · function

```
void UE::Interchange::Private::FFbxParser::SetResultContainer(UInterchangeResultsContainer * Result)
```

Выполняет присваивание ResultsContainer из Result. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в ResultsContainer значение Result
```

<a id="sym-415464"></a>

## UE::Interchange::Private::FFbxParser::SetConvertSettings

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 95 · function

```
void UE::Interchange::Private::FFbxParser::SetConvertSettings(const bool InbConvertScene,const bool InbForceFrontXAxis,const bool InbConvertSceneUnit,const bool InbKeepFbxNamespace,const bool InbConsiderClusterBeforePoseForMeshBindPose)
```

AST · строки 95–102

```
97 Записывает в bConvertScene значение InbConvertScene
98 Записывает в bForceFrontXAxis значение InbForceFrontXAxis
99 Записывает в bConvertSceneUnit значение InbConvertSceneUnit
100 Записывает в bKeepFbxNamespace значение InbKeepFbxNamespace
101 Записывает в bConsiderClusterBeforePoseForMeshBindPose значение InbConsiderClusterBeforePoseForMeshBindPose
```

<a id="sym-415465"></a>

## UE::Interchange::Private::FFbxParser::GetFbxHelper

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 105 · prototype

```
const TSharedPtr<FFbxHelper> UE::Interchange::Private::FFbxParser::GetFbxHelper()
```

[Разбор связанной реализации](symbols-0416.md#sym-415434)

Комментарий исходника

```
return the fbx helper for this parser
```

<a id="sym-415466"></a>

## UE::Interchange::Private::FFbxParser::LoadFbxFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 108 · prototype

```
bool UE::Interchange::Private::FFbxParser::LoadFbxFile(const FString & Filename,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415435)

Комментарий исходника

```
Load an fbx file into the fbx sdk, return false if the file could not be load.
```

<a id="sym-415467"></a>

## UE::Interchange::Private::FFbxParser::FillContainerWithFbxScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 111 · prototype

```
void UE::Interchange::Private::FFbxParser::FillContainerWithFbxScene(UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415437)

Комментарий исходника

```
Extract the fbx data from the sdk into our node container
```

<a id="sym-415468"></a>

## UE::Interchange::Private::FFbxParser::FetchPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 114 · prototype

```
bool UE::Interchange::Private::FFbxParser::FetchPayloadData(const FString & PayloadKey,const FString & PayloadFilepath)
```

[Разбор связанной реализации](symbols-0416.md#sym-415438)

Комментарий исходника

```
Extract the fbx data from the sdk into our node container
```

<a id="sym-415469"></a>

## UE::Interchange::Private::FFbxParser::FetchMeshPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 117 · prototype

```
bool UE::Interchange::Private::FFbxParser::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,const FString & PayloadFilepath)
```

[Разбор связанной реализации](symbols-0416.md#sym-415439)

Комментарий исходника

```
Extract the fbx mesh data from the sdk into our node container
```

<a id="sym-415470"></a>

## UE::Interchange::Private::FFbxParser::FetchMeshPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 119 · prototype

```
bool UE::Interchange::Private::FFbxParser::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

[Разбор связанной реализации](symbols-0416.md#sym-415440)

<a id="sym-415471"></a>

## UE::Interchange::Private::FFbxParser::FetchAnimationBakeTransformPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 125 · prototype

```
bool UE::Interchange::Private::FFbxParser::FetchAnimationBakeTransformPayload(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries,const FString & ResultFolder,FCriticalSection * ResultPayloadsCriticalSection,TAtomic<int64> & UniqueIdCounter,TMap<FString,FString> & ResultPayloads)
```

[Разбор связанной реализации](symbols-0416.md#sym-415441)

Комментарий исходника

```
Extract the fbx data from the sdk into our node container
@Param PayloadQueries - Will be grouped based on their TimeDescription Hashes (so that we acquire the same timings in one iteration, avoiding cache rebuilds)
```

<a id="sym-415472"></a>

## UE::Interchange::Private::FFbxParser::AddMessage

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 131 · function

```
T * UE::Interchange::Private::FFbxParser::AddMessage() const
```

AST · строки 131–137

```
133 Вызывает check(ResultsContainer.IsValid())
134 Объявляет — T* Item = ResultsContainer->Add<T>();
135 Записывает в Item->SourceAssetName значение SourceFilename
136 Возвращает Item
```

<a id="sym-415473"></a>

## UE::Interchange::Private::FFbxParser::AddMessage

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 140 · function

```
void UE::Interchange::Private::FFbxParser::AddMessage(UInterchangeResult * Item) const
```

AST · строки 140–145

```
142 Вызывает check(ResultsContainer.IsValid())
143 Вызывает ResultsContainer->Add(Item)
144 Записывает в Item->SourceAssetName значение SourceFilename
```

<a id="sym-415474"></a>

## UE::Interchange::Private::FFbxParser::GetSDKScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 147 · function

```
FbxScene * UE::Interchange::Private::FFbxParser::GetSDKScene()
```

AST · строки 147–147

```
147 Возвращает SDKScene
```

<a id="sym-415475"></a>

## UE::Interchange::Private::FFbxParser::GetFrameRate

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 149 · function

```
double UE::Interchange::Private::FFbxParser::GetFrameRate()
```

AST · строки 149–149

```
149 Возвращает FrameRate
```

<a id="sym-415476"></a>

## UE::Interchange::Private::FFbxParser::IsCreatorBlender

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 151 · function

```
bool UE::Interchange::Private::FFbxParser::IsCreatorBlender()
```

AST · строки 151–151

```
151 Возвращает bCreatorIsBlender
```

<a id="sym-415477"></a>

## UE::Interchange::Private::FFbxParser::GetSourceFilename

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 153 · function

```
const FString & UE::Interchange::Private::FFbxParser::GetSourceFilename() const
```

Границы Ctags · строки 153–153

```
153 Возвращает SourceFilename
```

<a id="sym-415478"></a>

## UE::Interchange::Private::FFbxParser::GetUseFbxClustersForBindPoseMatrices

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 155 · function

```
bool UE::Interchange::Private::FFbxParser::GetUseFbxClustersForBindPoseMatrices() const
```

AST · строки 155–155

```
155 Возвращает bConsiderClusterBeforePoseForMeshBindPose
```

<a id="sym-415479"></a>

## UE::Interchange::Private::FFbxParser::EnsureNodeNameAreValid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 167 · prototype

```
void UE::Interchange::Private::FFbxParser::EnsureNodeNameAreValid(const FString & BaseFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-415480"></a>

## UE::Interchange::Private::FFbxParser::CleanupFbxData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 168 · prototype

```
void UE::Interchange::Private::FFbxParser::CleanupFbxData()
```

[Разбор связанной реализации](symbols-0416.md#sym-415442)

<a id="sym-415481"></a>

## UE::Interchange::Private::FFbxParser::ProcessExtraInformation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAPI.h, строка 169 · prototype

```
void UE::Interchange::Private::FFbxParser::ProcessExtraInformation(UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415445)

<a id="sym-415482"></a>

## UE::Interchange::Private::IsStepCurve

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 30 · function

```
bool UE::Interchange::Private::IsStepCurve(FbxAnimCurveNode * AnimCurveNode)
```

AST · строки 30–57

```
32 Объявляет — const uint32 ChannelCount = AnimCurveNode->GetChannelsCount();
33 Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < ChannelCount; ++ChannelIndex)
35   Объявляет — const uint32 ChannelCurveCount = AnimCurveNode->GetCurveCount(ChannelIndex);
36   Цикл — for (uint32 CurveIndex = 0; CurveIndex < ChannelCurveCount; ++CurveIndex)
38     Если (FbxAnimCurve* CurrentAnimCurve = AnimCurveNode->GetCurve(ChannelIndex, CurveIndex))
40       Объявляет — int32 KeyCount = CurrentAnimCurve->KeyGetCount();
41       Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyCount; ++KeyIndex)
43         Объявляет — FbxAnimCurveKey Key = CurrentAnimCurve->KeyGet(KeyIndex);
45         Объявляет — FbxAnimCurveDef::EInterpolationType KeyInterpMode = Key.GetInterpolation();
47         Если (KeyInterpMode != FbxAnimCurveDef::EInterpolationType::eInterpolationConstant)
49           Возвращает false
56 Возвращает true
```

<a id="sym-415483"></a>

## UE::Interchange::Private::ImportCurve

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 59 · function

```
bool UE::Interchange::Private::ImportCurve(const FbxAnimCurve * SourceFloatCurves,const float ScaleValue,TArray<FInterchangeCurveKey> & DestinationFloatCurve)
```

AST · строки 59–305

```
61 Если (!SourceFloatCurves)
63   Возвращает true
65 Объявляет — const float DefaultCurveWeight = FbxAnimCurveDef::sDEFAULT_WEIGHT;
67 Объявляет — FbxAnimCurve* NonConstSourceFloatCurves = const_cast<FbxAnimCurve*>(SourceFloatCurves);
68 Объявляет — int32 KeyCount = SourceFloatCurves->KeyGetCount();
69 Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyCount; ++KeyIndex)
71   Объявляет — FbxAnimCurveKey Key = SourceFloatCurves->KeyGet(KeyIndex);
72   Объявляет — FbxTime KeyTime = Key.GetTime();
73   Объявляет — const float KeyTimeValue = static_cast<float>(KeyTime.GetSecondDouble());
74   Объявляет — float Value = Key.GetValue() * ScaleValue;
75   Объявляет — FInterchangeCurveKey& InterchangeCurveKey = DestinationFloatCurve.AddDefaulted_GetRef();
76   Записывает в InterchangeCurveKey.Time значение KeyTimeValue
77   Записывает в InterchangeCurveKey.Value значение Value
79   Объявляет — const bool bIncludeOverrides = true;
80   Объявляет — FbxAnimCurveDef::ETangentMode KeyTangentMode = Key.GetTangentMode(bIncludeOverrides);
81   Объявляет — FbxAnimCurveDef::EInterpolationType KeyInterpMode = Key.GetInterpolation();
82   Объявляет — FbxAnimCurveDef::EWeightedMode KeyTangentWeightMode = Key.GetTangentWeightMode();
84   Объявляет — EInterchangeCurveInterpMode NewInterpMode = EInterchangeCurveInterpMode::Linear;
85   Объявляет — EInterchangeCurveTangentMode NewTangentMode = EInterchangeCurveTangentMode::Auto;
86   Объявляет — EInterchangeCurveTangentWeightMode NewTangentWeightMode = EInterchangeCurveTangentWeightMode::WeightedNone;
88   Объявляет — float RightTangent = NonConstSourceFloatCurves->KeyGetRightDerivative(KeyIndex) * ScaleValue;
89   Объявляет — float LeftTangent = NonConstSourceFloatCurves->KeyGetLeftDerivative(KeyIndex) * ScaleValue;
90   Объявляет — float RightTangentWeight = 0.0f;
91   Объявляет — float LeftTangentWeight = 0.0f;
92   Объявляет — bool bLeftWeightActive = false;
93   Объявляет — bool bRightWeightActive = false;
95   Объявляет — const bool bPreviousKeyValid = KeyIndex > 0;
96   Объявляет — const bool bNextKeyValid = KeyIndex < KeyCount - 1;
97   Объявляет — float PreviousValue = 0.0f;
98   Объявляет — float PreviousKeyTimeValue = 0.0f;
99   Объявляет — float NextValue = 0.0f;
100   Объявляет — float NextKeyTimeValue = 0.0f;
101   Если (bPreviousKeyValid)
103     Объявляет — FbxAnimCurveKey PreviousKey = SourceFloatCurves->KeyGet(KeyIndex - 1);
104     Объявляет — FbxTime PreviousKeyTime = PreviousKey.GetTime();
105     Записывает в PreviousKeyTimeValue значение static_cast<float>(PreviousKeyTime.GetSecondDouble())
106     Записывает в PreviousValue значение PreviousKey.GetValue() * ScaleValue
108     Записывает в bLeftWeightActive значение (PreviousKey.GetTangentWeightMode() & FbxAnimCurveDef::eWeightedNextLeft) > 0
109     Если (bLeftWeightActive)
111       Записывает в LeftTangentWeight значение PreviousKey.GetDataFloat(FbxAnimCurveDef::eNextLeftWeight)
114   Если (bNextKeyValid)
116     Объявляет — FbxAnimCurveKey NextKey = SourceFloatCurves->KeyGet(KeyIndex + 1);
117     Объявляет — FbxTime NextKeyTime = NextKey.GetTime();
118     Записывает в NextKeyTimeValue значение static_cast<float>(NextKeyTime.GetSecondDouble())
119     Записывает в NextValue значение NextKey.GetValue() * ScaleValue
121     Записывает в bRightWeightActive значение (KeyTangentWeightMode & FbxAnimCurveDef::eWeightedRight) > 0
122     Если (bRightWeightActive)
126       Записывает в RightTangentWeight значение Key.GetDataFloat(FbxAnimCurveDef::eRightWeight)
131   Объявляет — const bool bTangentGenericClamp = (KeyTangentMode & FbxAnimCurveDef::eTangentGenericClamp);
134   Объявляет — const bool bTangentGenericTimeIndependent = (KeyTangentMode & FbxAnimCurveDef::ETangentMode::eTangentGenericTimeIndependent);
138   Объявляет — const bool bTangentGenericClampProgressive = (KeyTangentMode & FbxAnimCurveDef::ETangentMode::eTangentGenericClampProgressive) == FbxAnimCurveDef::ETangentMode::eTangentGenericClampProgressive;
140   Если (KeyTangentMode & FbxAnimCurveDef::eTangentGenericBreak)
142     Записывает в NewTangentMode значение EInterchangeCurveTangentMode::Break
144   Иначе
144     Если (KeyTangentMode & FbxAnimCurveDef::eTangentUser)
146       Записывает в NewTangentMode значение EInterchangeCurveTangentMode::User
149   Выбор ветви — switch (KeyInterpMode)
151     Ветка FbxAnimCurveDef::eInterpolationConstant
152       Записывает в NewInterpMode значение EInterchangeCurveInterpMode::Constant
153       Выходит из ближайшего цикла или switch — break;
154     Ветка FbxAnimCurveDef::eInterpolationLinear
155       Записывает в NewInterpMode значение EInterchangeCurveInterpMode::Linear
156       Выходит из ближайшего цикла или switch — break;
157     Ветка FbxAnimCurveDef::eInterpolationCubic
158       Записывает в NewInterpMode значение EInterchangeCurveInterpMode::Cubic
161       Объявляет — bool bIsFlatTangent = false;
162       Объявляет — bool bIsComputedTangent = false;
163       Если (bTangentGenericClampProgressive)
165         Если (bPreviousKeyValid && bNextKeyValid)
167           Объявляет — const float PreviousNextHalfDelta = (NextValue - PreviousValue) * 0.5f;
168           Объявляет — const float PreviousNextAverage = PreviousValue + PreviousNextHalfDelta;
170           Записывает в bIsFlatTangent значение FMath::Abs(Value - PreviousNextAverage) >= FMath::Abs(PreviousNextHalfDelta)
172         Иначе
175           Записывает в bIsFlatTangent значение true
178       Иначе
178         Если (bTangentGenericClamp && (bPreviousKeyValid || bNextKeyValid))
180           Если (bPreviousKeyValid && PreviousValue == Value)
182             Записывает в bIsFlatTangent значение true
184           Если (bNextKeyValid)
186             Обновляет bIsFlatTangent операцией |= с Value == NextValue
189         Иначе
189           Если (bTangentGenericTimeIndependent)
192             Если (KeyCount == 1)
194               Записывает в bIsFlatTangent значение true
196             Иначе
199               Записывает в NewTangentMode значение EInterchangeCurveTangentMode::User
203       Если (bIsFlatTangent)
205         Записывает в RightTangent значение 0
206         Записывает в LeftTangent значение 0
208         Записывает в NewTangentMode значение EInterchangeCurveTangentMode::User
212       Выходит из ближайшего цикла или switch — break;
217   Если (NewTangentMode == EInterchangeCurveTangentMode::Auto && (bLeftWeightActive || bRightWeightActive))
220     Записывает в NewTangentMode значение EInterchangeCurveTangentMode::User
221     Записывает в RightTangent значение LeftTangent
224   Если (NewTangentMode != EInterchangeCurveTangentMode::Auto)
226     Объявляет — const bool bEqualTangents = FMath::IsNearlyEqual(LeftTangent, RightTangent);
228     Если (bEqualTangents)
230       Записывает в NewTangentMode значение EInterchangeCurveTangentMode::User
232     Иначе
234       Записывает в NewTangentMode значение EInterchangeCurveTangentMode::Break
239   Если (KeyInterpMode == FbxAnimCurveDef::eInterpolationCubic)
241     Если (bLeftWeightActive && bRightWeightActive)
243       Записывает в NewTangentWeightMode значение EInterchangeCurveTangentWeightMode::WeightedBoth
245     Иначе
245       Если (bLeftWeightActive)
247         Записывает в NewTangentWeightMode значение EInterchangeCurveTangentWeightMode::WeightedArrive
248         Записывает в RightTangentWeight значение DefaultCurveWeight
250       Иначе
250         Если (bRightWeightActive)
252           Записывает в NewTangentWeightMode значение EInterchangeCurveTangentWeightMode::WeightedLeave
253           Записывает в LeftTangentWeight значение DefaultCurveWeight
255         Иначе
257           Записывает в NewTangentWeightMode значение EInterchangeCurveTangentWeightMode::WeightedNone
258           Записывает в LeftTangentWeight значение DefaultCurveWeight
259           Записывает в RightTangentWeight значение DefaultCurveWeight
262     Объявляет — auto ComputeWeightInternal = [](float TimeA, float TimeB, const float TangentSlope, const float TangentWeight) { const float X = TimeA - TimeB; const float Y = TangentSlope * X; return FMath::Sqrt(X * X + Y * Y) * TangentWeight; };
269     Если (!FMath::IsNearlyZero(LeftTangentWeight))
271       Если (bPreviousKeyValid)
273         Записывает в LeftTangentWeight значение ComputeWeightInternal(KeyTimeValue, PreviousKeyTimeValue, LeftTangent, LeftTangentWeight)
275       Иначе
277         Записывает в LeftTangentWeight значение 0.0f
281     Если (!FMath::IsNearlyZero(RightTangentWeight))
283       Если (bNextKeyValid)
285         Записывает в RightTangentWeight значение ComputeWeightInternal(NextKeyTimeValue, KeyTimeValue, RightTangent, RightTangentWeight)
287       Иначе
289         Записывает в RightTangentWeight значение 0.0f
294   Объявляет — const bool bForceDisableTangentRecompute = false;
295   Записывает в InterchangeCurveKey.InterpMode значение NewInterpMode
296   Записывает в InterchangeCurveKey.TangentMode значение NewTangentMode
297   Записывает в InterchangeCurveKey.TangentWeightMode значение NewTangentWeightMode
299   Записывает в InterchangeCurveKey.ArriveTangent значение LeftTangent
300   Записывает в InterchangeCurveKey.LeaveTangent значение RightTangent
301   Записывает в InterchangeCurveKey.ArriveTangentWeight значение LeftTangentWeight
302   Записывает в InterchangeCurveKey.LeaveTangentWeight значение RightTangentWeight
304 Возвращает true
```

<a id="sym-415484"></a>

## UE::Interchange::Private::ImportCurve::__anoncb6647b90102

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 263 · function

```
UE::Interchange::Private::ImportCurve::__anoncb6647b90102(float TimeA, float TimeB, const float TangentSlope, const float TangentWeight)
```

Лямбда AST · строки 263–267

```
262 Захват лямбды — []
264 Объявляет — const float X = TimeA - TimeB;
265 Объявляет — const float Y = TangentSlope * X;
266 Возвращает FMath::Sqrt(X * X + Y * Y) * TangentWeight
```

<a id="sym-415485"></a>

## UE::Interchange::Private::FillStepCurveAttribute

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 308 · function

```
void UE::Interchange::Private::FillStepCurveAttribute(TArray<float> & OutFrameTimes,TArray<AttributeType> & OutFrameValues,const FbxAnimCurve * FbxCurve,TFunctionRef<AttributeType (const FbxAnimCurveKey *,const FbxTime *)> EvaluationFunction)
```

AST · строки 308–332

```
310 Объявляет — const int32 KeyCount = FbxCurve ? FbxCurve->KeyGetCount() : 0;
312 Если (KeyCount > 0)
314   Вызывает OutFrameTimes.Reserve(KeyCount)
315   Вызывает OutFrameValues.Reserve(KeyCount)
316   Объявляет — const FbxTime StartTime = FbxCurve->KeyGet(0).GetTime();
318   Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyCount; ++KeyIndex)
320     Объявляет — FbxAnimCurveKey Key = FbxCurve->KeyGet(KeyIndex);
321     Объявляет — FbxTime KeyTime = Key.GetTime() - StartTime;
323     Вызывает OutFrameTimes.Add(KeyTime.GetSecondDouble())
324     Вызывает OutFrameValues.Add(EvaluationFunction(&Key, &KeyTime))
327 Иначе
329   Вызывает OutFrameTimes.Add(0)
330   Вызывает OutFrameValues.Add(EvaluationFunction(nullptr, nullptr))
```

<a id="sym-415486"></a>

## UE::Interchange::Private::ImportStepCurve

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 335 · function

```
void UE::Interchange::Private::ImportStepCurve(const FbxAnimCurve * SourceCurves,FbxProperty & Property,FInterchangeStepCurve & DestinationCurve)
```

AST · строки 335–366

```
337 Объявляет — TArray<T> StepCurveValues;
338 Вызывает FillStepCurveAttribute<T>(DestinationCurve.KeyTimes, StepCurveValues, SourceCurves, [&Property](const FbxAnimCurveKey* Key, const FbxTime* KeyTime) { if(Key) { return static_cast<T>(Key->GetValue()); } else { return static_cast<T>(Property.Get<T>()); } })
350 Если (std::is_same_v<T, bool>)
352   Записывает в DestinationCurve.BooleanKeyValues значение StepCurveValues
354 Иначе
354   Если (std::is_floating_point_v<T>)
356     Вызывает check(false)
358   Иначе
358     Если (sizeof(T) == sizeof(uint8))
360       Записывает в DestinationCurve.ByteKeyValues значение StepCurveValues
362     Иначе
362       Если (std::is_integral_v<T> && sizeof(T) > sizeof(uint8))
364         Записывает в DestinationCurve.IntegerKeyValues значение StepCurveValues
```

<a id="sym-415487"></a>

## UE::Interchange::Private::ImportStepCurve::__anoncb6647b90202

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 339 · function

```
UE::Interchange::Private::ImportStepCurve::__anoncb6647b90202(const FbxAnimCurveKey* Key, const FbxTime* KeyTime)
```

Лямбда AST · строки 339–348

```
338 Захват лямбды — [&Property]
340 Если (Key)
342   Возвращает static_cast<T>(Key->GetValue())
344 Иначе
346   Возвращает static_cast<T>(Property.Get<T>())
```

<a id="sym-415488"></a>

## UE::Interchange::Private::ImportStringStepCurve

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 368 · function

```
void UE::Interchange::Private::ImportStringStepCurve(const FbxAnimCurve * SourceCurves,FbxProperty & Property,FInterchangeStepCurve & DestinationCurve)
```

AST · строки 368–386

```
370 Объявляет — TArray<FString> StepCurveValues;
371 Вызывает FillStepCurveAttribute<FString>(DestinationCurve.KeyTimes, StepCurveValues, SourceCurves, [&Property](const FbxAnimCurveKey* Key, const FbxTime* KeyTime) { if (KeyTime) { FbxPropertyValue& EvaluatedValue = Property.EvaluateValue(*KeyTime); FbxString StringValue; EvaluatedValue.Get(&StringValue, EFbxType::eFbxString); return FString(UTF8_TO_TCHAR(StringValue)); } else { return FString(UTF8_TO_TCHAR(Property.Get<FbxString>())); } })
385 Записывает в DestinationCurve.StringKeyValues значение StepCurveValues
```

<a id="sym-415489"></a>

## UE::Interchange::Private::ImportStringStepCurve::__anoncb6647b90302

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 372 · function

```
UE::Interchange::Private::ImportStringStepCurve::__anoncb6647b90302(const FbxAnimCurveKey* Key, const FbxTime* KeyTime)
```

Лямбда AST · строки 372–384

```
371 Захват лямбды — [&Property]
373 Если (KeyTime)
375   Объявляет — FbxPropertyValue& EvaluatedValue = Property.EvaluateValue(*KeyTime);
376   Объявляет — FbxString StringValue;
377   Вызывает EvaluatedValue.Get(&StringValue, EFbxType::eFbxString)
378   Возвращает FString(UTF8_TO_TCHAR(StringValue))
380 Иначе
382   Возвращает FString(UTF8_TO_TCHAR(Property.Get<FbxString>()))
```

<a id="sym-415490"></a>

## UE::Interchange::Private::FGetFbxTransformCurvesParameters::FGetFbxTransformCurvesParameters

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 390 · function

```
UE::Interchange::Private::FGetFbxTransformCurvesParameters::FGetFbxTransformCurvesParameters(FbxScene * InSDKScene,FbxNode * InNode)
```

AST · строки 390–396

```
392 Записывает в SDKScene значение InSDKScene
393 Вызывает check(SDKScene)
394 Записывает в Node значение InNode
395 Вызывает check(Node)
```

<a id="sym-415491"></a>

## UE::Interchange::Private::GetFbxTransformCurves

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 404 · function

```
void UE::Interchange::Private::GetFbxTransformCurves(FGetFbxTransformCurvesParameters & Parameters,const int32 & AnimationIndex)
```

AST · строки 404–466

```
406 Если (!ensure(Parameters.SDKScene) || !ensure(Parameters.Node))
408   Завершает вызов без значения
421 Записывает в Parameters.IsNodeAnimated значение false
423 Объявляет — int32 NumAnimations = Parameters.SDKScene->GetSrcObjectCount<FbxAnimStack>();
424 Если (AnimationIndex >= NumAnimations)
426   Завершает вызов без значения
429 Объявляет — int32 NumberOfChannels = 9;
431 Записывает в Parameters.CurrentAnimStack значение (FbxAnimStack*)Parameters.SDKScene->GetSrcObject<FbxAnimStack>(AnimationIndex)
433 Объявляет — int32 NumLayers = Parameters.CurrentAnimStack->GetMemberCount();
434 Цикл — for (int LayerIndex = 0; LayerIndex < NumLayers && !Parameters.IsNodeAnimated; LayerIndex++)
436   Объявляет — FbxAnimLayer* AnimLayer = (FbxAnimLayer*)Parameters.CurrentAnimStack->GetMember(LayerIndex);
438   Объявляет — TArray<FbxAnimCurve*> TransformChannelCurves;
439   Вызывает TransformChannelCurves.Reserve(NumberOfChannels)
442   Вызывает TransformChannelCurves.Add(Parameters.Node->LclTranslation.GetCurve(AnimLayer, FBXSDK_CURVENODE_COMPONENT_X, false))
443   Вызывает TransformChannelCurves.Add(Parameters.Node->LclTranslation.GetCurve(AnimLayer, FBXSDK_CURVENODE_COMPONENT_Y, false))
444   Вызывает TransformChannelCurves.Add(Parameters.Node->LclTranslation.GetCurve(AnimLayer, FBXSDK_CURVENODE_COMPONENT_Z, false))
446   Вызывает TransformChannelCurves.Add(Parameters.Node->LclRotation.GetCurve(AnimLayer, FBXSDK_CURVENODE_COMPONENT_X, false))
447   Вызывает TransformChannelCurves.Add(Parameters.Node->LclRotation.GetCurve(AnimLayer, FBXSDK_CURVENODE_COMPONENT_Y, false))
448   Вызывает TransformChannelCurves.Add(Parameters.Node->LclRotation.GetCurve(AnimLayer, FBXSDK_CURVENODE_COMPONENT_Z, false))
450   Вызывает TransformChannelCurves.Add(Parameters.Node->LclScaling.GetCurve(AnimLayer, FBXSDK_CURVENODE_COMPONENT_X, false))
451   Вызывает TransformChannelCurves.Add(Parameters.Node->LclScaling.GetCurve(AnimLayer, FBXSDK_CURVENODE_COMPONENT_Y, false))
452   Вызывает TransformChannelCurves.Add(Parameters.Node->LclScaling.GetCurve(AnimLayer, FBXSDK_CURVENODE_COMPONENT_Z, false))
454   Если (!Parameters.IsNodeAnimated)
456     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumberOfChannels; ++ChannelIndex)
458       Если (TransformChannelCurves[ChannelIndex])
460         Записывает в Parameters.IsNodeAnimated значение true
461         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-415492"></a>

## UE::Interchange::Private::FAnimationPayloadContext::FetchPayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 468 · function

```
bool UE::Interchange::Private::FAnimationPayloadContext::FetchPayloadToFile(FFbxParser & Parser,const FString & PayloadFilepath)
```

AST · строки 468–479

```
470 Если (AttributeFetchPayloadData.IsSet() || AttributeNodeTransformFetchPayloadData.IsSet())
472   Возвращает InternalFetchCurveNodePayloadToFile(Parser, PayloadFilepath)
474 Иначе
474   Если (MorphTargetFetchPayloadData.IsSet())
476     Возвращает InternalFetchMorphTargetCurvePayloadToFile(Parser, PayloadFilepath)
478 Возвращает false
```

<a id="sym-415493"></a>

## UE::Interchange::Private::FAnimationPayloadContext::FetchAnimationBakeTransformPayloadForTime

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 481 · function

```
bool UE::Interchange::Private::FAnimationPayloadContext::FetchAnimationBakeTransformPayloadForTime(FFbxParser & Parser,const FbxTime Currenttime,FTransform & OutLocalTransform)
```

AST · строки 481–554

```
483 Если (!ensure(NodeTransformFetchPayloadData.IsSet()))
485   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
486   Записывает в Message->Text значение LOCTEXT("NodeTransformFetchPayloadData_NotSet", "Cannot fetch FBX animation transform payload because the FBX FNodeTransformFetchPayloadData is not set.")
487   Возвращает false
490 Объявляет — FNodeTransformFetchPayloadData& FetchPayloadData = NodeTransformFetchPayloadData.GetValue();
491 Если (!ensure(FetchPayloadData.Node))
493   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
494   Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetFbxNodeHierarchyName(FetchPayloadData.Node)
495   Записывает в Message->Text значение LOCTEXT("FBXNodeNull", "Cannot fetch FBX animation transform payload because the FBX node is null.")
496   Возвращает false
499 Объявляет — bool bNanErrorLogged = false;
500 Объявляет — auto LogNanError = [&bNanErrorLogged, &FetchPayloadData, &Parser]() { if (bNanErrorLogged) { return; } UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>(); Message->InterchangeKey = Parser.GetFbxHelper()->GetFbxNodeHierarchyName(FetchPayloadData.Node); Message->Text = LOCTEXT("BoneTransformNan", "Error when fetching FBX animation bake transforms payload, some transform contain NAN."); bNanErrorLogged = true; };
512 Объявляет — FbxNode* ParentNode = FetchPayloadData.Node->GetParent();
513 Если (ParentNode)
515   Объявляет — FbxAMatrix NodeTransform = FetchPayloadData.Node->EvaluateGlobalTransform(Currenttime);
516   Записывает в NodeTransform значение NodeTransform * Parser.JointOrientationMatrix
518   Объявляет — FTransform GlobalTransform = UE::Interchange::Private::FFbxConvert::ConvertTransform<FTransform, FVector, FQuat>(NodeTransform);
519   Если (GlobalTransform.ContainsNaN())
521     Вызывает LogNanError()
522     Вызывает GlobalTransform.SetIdentity()
525   Объявляет — FbxAMatrix ParentTransform = ParentNode->EvaluateGlobalTransform(Currenttime);
526   Если (!FetchPayloadData.bIsRootJoint)
528     Записывает в ParentTransform значение ParentTransform * Parser.JointOrientationMatrix
531   Объявляет — FTransform ParentGlobalTransform = UE::Interchange::Private::FFbxConvert::ConvertTransform<FTransform, FVector, FQuat>(ParentTransform);
532   Если (ParentGlobalTransform.ContainsNaN())
534     Вызывает LogNanError()
535     Вызывает ParentGlobalTransform.SetIdentity()
538   Записывает в OutLocalTransform значение GlobalTransform.GetRelativeTransform(ParentGlobalTransform)
540 Иначе
542   Объявляет — FbxAMatrix LocalMatrix = FetchPayloadData.Node->EvaluateLocalTransform(Currenttime);
544   Объявляет — FbxVector4 NewLocalT = LocalMatrix.GetT();
545   Объявляет — FbxVector4 NewLocalS = LocalMatrix.GetS();
546   Объявляет — FbxQuaternion NewLocalQ = LocalMatrix.GetQ();
548   Вызывает OutLocalTransform.SetTranslation(UE::Interchange::Private::FFbxConvert::ConvertPos<FVector>(NewLocalT))
549   Вызывает OutLocalTransform.SetScale3D(UE::Interchange::Private::FFbxConvert::ConvertScale<FVector>(NewLocalS))
550   Вызывает OutLocalTransform.SetRotation(UE::Interchange::Private::FFbxConvert::ConvertRotToQuat<FQuat>(NewLocalQ))
553 Возвращает true
```

<a id="sym-415494"></a>

## UE::Interchange::Private::FAnimationPayloadContext::FetchAnimationBakeTransformPayloadForTime::__anoncb6647b90402

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 501 · function

```
UE::Interchange::Private::FAnimationPayloadContext::FetchAnimationBakeTransformPayloadForTime::__anoncb6647b90402()
```

Лямбда AST · строки 501–510

```
500 Захват лямбды — [&bNanErrorLogged, &FetchPayloadData, &Parser]
502 Если (bNanErrorLogged)
504   Завершает вызов без значения
506 Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
507 Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetFbxNodeHierarchyName(FetchPayloadData.Node)
508 Записывает в Message->Text значение LOCTEXT("BoneTransformNan", "Error when fetching FBX animation bake transforms payload, some transform contain NAN.")
509 Записывает в bNanErrorLogged значение true
```

<a id="sym-415495"></a>

## UE::Interchange::Private::FAnimationPayloadContext::GetAnimStack

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 556 · function

```
FbxAnimStack * UE::Interchange::Private::FAnimationPayloadContext::GetAnimStack()
```

AST · строки 556–564

```
558 Если (NodeTransformFetchPayloadData.IsSet())
560   Возвращает NodeTransformFetchPayloadData->CurrentAnimStack
563 Возвращает nullptr
```

<a id="sym-415496"></a>

## UE::Interchange::Private::FAnimationPayloadContext::InternalFetchCurveNodePayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 566 · function

```
bool UE::Interchange::Private::FAnimationPayloadContext::InternalFetchCurveNodePayloadToFile(FFbxParser & Parser,const FString & PayloadFilepath)
```

AST · строки 566–760

```
568 Если (AttributeFetchPayloadData.IsSet())
570   Объявляет — FAttributeFetchPayloadData& FetchPayloadData = AttributeFetchPayloadData.GetValue();
571   Если (!ensure(FetchPayloadData.Node != nullptr))
573     Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
574     Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetFbxNodeHierarchyName(FetchPayloadData.Node)
575     Записывает в Message->Text значение LOCTEXT("InternalFetchCurveNodePayloadToFile_FBXNodeNull", "Cannot fetch FBX animation curve payload because the FBX node is null.")
576     Возвращает false
579   Если (!ensure(FetchPayloadData.AnimCurves != nullptr))
581     Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
582     Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetFbxNodeHierarchyName(FetchPayloadData.Node)
583     Записывает в Message->Text значение LOCTEXT("InternalFetchCurveNodePayloadToFile_FBXCurveNull", "Cannot fetch FBX user attribute animation curve payload because the FBX anim curve node is null.")
584     Возвращает false
586   Если (FetchPayloadData.bAttributeTypeIsStepCurveAnimation)
589     Объявляет — TArray<FInterchangeStepCurve> InterchangeStepCurves;
590     Объявляет — const uint32 ChannelCount = FetchPayloadData.AnimCurves->GetChannelsCount();
591     Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < ChannelCount; ++ChannelIndex)
593       Объявляет — const uint32 ChannelCurveCount = FetchPayloadData.AnimCurves->GetCurveCount(ChannelIndex);
594       Цикл — for (uint32 CurveIndex = 0; CurveIndex < ChannelCurveCount; ++CurveIndex)
596         Если (FbxAnimCurve* CurrentAnimCurve = FetchPayloadData.AnimCurves->GetCurve(ChannelIndex, CurveIndex))
598           Выбор ветви — switch (FetchPayloadData.PropertyType)
600             Ветка EFbxType::eFbxBool
601               Вызывает ImportStepCurve<bool>(CurrentAnimCurve, FetchPayloadData.Property, InterchangeStepCurves.AddDefaulted_GetRef())
602             Ветка EFbxType::eFbxChar
603             Ветка EFbxType::eFbxUChar
604             Ветка EFbxType::eFbxEnum
605               Вызывает ImportStepCurve<uint8>(CurrentAnimCurve, FetchPayloadData.Property, InterchangeStepCurves.AddDefaulted_GetRef())
606             Ветка EFbxType::eFbxShort
607             Ветка EFbxType::eFbxUShort
608             Ветка EFbxType::eFbxInt
609             Ветка EFbxType::eFbxUInt
610             Ветка EFbxType::eFbxLongLong
611             Ветка EFbxType::eFbxULongLong
612               Вызывает ImportStepCurve<int32>(CurrentAnimCurve, FetchPayloadData.Property, InterchangeStepCurves.AddDefaulted_GetRef())
613               Выходит из ближайшего цикла или switch — break;
614             Ветка EFbxType::eFbxHalfFloat
615             Ветка EFbxType::eFbxFloat
616             Ветка EFbxType::eFbxDouble
617             Ветка EFbxType::eFbxDouble2
618             Ветка EFbxType::eFbxDouble3
619             Ветка EFbxType::eFbxDouble4
620               Вызывает check(false)
621               Выходит из ближайшего цикла или switch — break;
622             Ветка EFbxType::eFbxString
623               Вызывает ImportStringStepCurve(CurrentAnimCurve, FetchPayloadData.Property, InterchangeStepCurves.AddDefaulted_GetRef())
624               Выходит из ближайшего цикла или switch — break;
630     Объявляет — FLargeMemoryWriter Ar;
631     Операция — Ar << InterchangeStepCurves
632     Объявляет — uint8* ArchiveData = Ar.GetData();
633     Объявляет — int64 ArchiveSize = Ar.TotalSize();
634     Объявляет — TArray64<uint8> Buffer(ArchiveData, ArchiveSize);
635     Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
638   Иначе
641     Объявляет — TArray<FInterchangeCurve> InterchangeCurves;
642     Объявляет — const uint32 ChannelCount = FetchPayloadData.AnimCurves->GetChannelsCount();
643     Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < ChannelCount; ++ChannelIndex)
645       Объявляет — const uint32 ChannelCurveCount = FetchPayloadData.AnimCurves->GetCurveCount(ChannelIndex);
646       Цикл — for (uint32 CurveIndex = 0; CurveIndex < ChannelCurveCount; ++CurveIndex)
648         Если (FbxAnimCurve* CurrentAnimCurve = FetchPayloadData.AnimCurves->GetCurve(ChannelIndex, CurveIndex))
650           Вызывает ImportCurve(CurrentAnimCurve, 1.0f, InterchangeCurves.AddDefaulted_GetRef().Keys)
655     Объявляет — FLargeMemoryWriter Ar;
656     Операция — Ar << InterchangeCurves
657     Объявляет — uint8* ArchiveData = Ar.GetData();
658     Объявляет — int64 ArchiveSize = Ar.TotalSize();
659     Объявляет — TArray64<uint8> Buffer(ArchiveData, ArchiveSize);
660     Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
663   Возвращает true
666 Если (AttributeNodeTransformFetchPayloadData.IsSet())
668   Объявляет — FAttributeNodeTransformFetchPayloadData& FetchPayloadData = AttributeNodeTransformFetchPayloadData.GetValue();
670   Объявляет — TArray<FInterchangeCurve> InterchangeCurves;
672   Объявляет — auto ParseInterchangeCurveCurve = [&InterchangeCurves](FbxAnimCurveNode* AnimCurveNode, const char* pChannelName, float Scale = 1.0f) { bool bInterchangeCurveAdded = false; if (AnimCurveNode) { int ChannelIndex = AnimCurveNode->GetChannelIndex(pChannelName); if (ChannelIndex != -1) { if (FbxAnimCurve* CurrentAnimCurve = AnimCurveNode->GetCurve(ChannelIndex)) { ImportCurve(CurrentAnimCurve, Scale, InterchangeCurves.AddDefaulted_GetRef().Keys); bInterchangeCurveAdded = true; } } } if (!bInterchangeCurveAdded) { InterchangeCurves.AddDefaulted(); } };
694   Объявляет — auto ResetPivotsPrePostRotationsAndSetRotationOrder = [](FbxNode* Node, double FrameRate) { //This function now clears out all pivots, post and pre rotations and set's the
				//RotationOrder to XYZ.
				//Updated per the latest documentation
				//https://help.autodesk.com/view/FBX/2017/ENU/?guid=__files_GUID_C35D98CB_5148_4B46_82D1_51077D8970EE_htm

				if (!ensure(Node))
				{
					return;
				}

				// Activate pivot converting 
				Node->SetPivotState(FbxNode::eSourcePivot, FbxNode::ePivotActive);
				Node->SetPivotState(FbxNode::eDestinationPivot, FbxNode::ePivotActive);

				FbxVector4 Zero(0, 0, 0);

				// We want to set all these to 0 and bake them into the transforms. 
				Node->SetPostRotation(FbxNode::eDestinationPivot, Zero);
				Node->SetPreRotation(FbxNode::eDestinationPivot, Zero);
				Node->SetRotationOffset(FbxNode::eDestinationPivot, Zero);
				Node->SetScalingOffset(FbxNode::eDestinationPivot, Zero);
				Node->SetRotationPivot(FbxNode::eDestinationPivot, Zero);
				Node->SetScalingPivot(FbxNode::eDestinationPivot, Zero);

				Node->SetRotationOrder(FbxNode::eDestinationPivot, eEulerXYZ);
				//When  we support other orders do this.
				//EFbxRotationOrder ro;
				//Node->GetRotationOrder(FbxNode::eSourcePivot, ro);
				//Node->SetRotationOrder(FbxNode::eDestinationPivot, ro);

				//Most DCC's don't have this but 3ds Max does Node->SetGeometricTranslation(FbxNode::eDestinationPivot, Zero); Node->SetGeometricRotation(FbxNode::eDestinationPivot, Zero); Node->SetGeometricScaling(FbxNode::eDestinationPivot, Zero); //NOTE THAT ConvertPivotAnimationRecursive did not seem to work when getting the local transform values!!! Node->ConvertPivotAnimationRecursive(nullptr, FbxNode::eDestinationPivot, FrameRate); };
734   Вызывает ResetPivotsPrePostRotationsAndSetRotationOrder(FetchPayloadData.Node, FetchPayloadData.FrameRate)
736   Вызывает ParseInterchangeCurveCurve(FetchPayloadData.TranlsationCurveNode, FBXSDK_CURVENODE_COMPONENT_X)
737   Вызывает ParseInterchangeCurveCurve(FetchPayloadData.TranlsationCurveNode, FBXSDK_CURVENODE_COMPONENT_Y, -1.0f)
738   Вызывает ParseInterchangeCurveCurve(FetchPayloadData.TranlsationCurveNode, FBXSDK_CURVENODE_COMPONENT_Z)
740   Вызывает ParseInterchangeCurveCurve(FetchPayloadData.RotationCurveNode, FBXSDK_CURVENODE_COMPONENT_X)
741   Вызывает ParseInterchangeCurveCurve(FetchPayloadData.RotationCurveNode, FBXSDK_CURVENODE_COMPONENT_Y, -1.0f)
742   Вызывает ParseInterchangeCurveCurve(FetchPayloadData.RotationCurveNode, FBXSDK_CURVENODE_COMPONENT_Z, -1.0f)
744   Вызывает ParseInterchangeCurveCurve(FetchPayloadData.ScaleCurveNode, FBXSDK_CURVENODE_COMPONENT_X)
745   Вызывает ParseInterchangeCurveCurve(FetchPayloadData.ScaleCurveNode, FBXSDK_CURVENODE_COMPONENT_Y)
746   Вызывает ParseInterchangeCurveCurve(FetchPayloadData.ScaleCurveNode, FBXSDK_CURVENODE_COMPONENT_Z)
749   Объявляет — FLargeMemoryWriter Ar;
750   Операция — Ar << InterchangeCurves
751   Объявляет — uint8* ArchiveData = Ar.GetData();
752   Объявляет — int64 ArchiveSize = Ar.TotalSize();
753   Объявляет — TArray64<uint8> Buffer(ArchiveData, ArchiveSize);
754   Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
757   Возвращает true
759 Возвращает false
```

<a id="sym-415497"></a>

## UE::Interchange::Private::FAnimationPayloadContext::InternalFetchCurveNodePayloadToFile::__anoncb6647b90502

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 673 · function

```
UE::Interchange::Private::FAnimationPayloadContext::InternalFetchCurveNodePayloadToFile::__anoncb6647b90502(FbxAnimCurveNode* AnimCurveNode, const char* pChannelName, float Scale = 1.0f)
```

Лямбда AST · строки 673–692

```
672 Захват лямбды — [&InterchangeCurves]
674 Объявляет — bool bInterchangeCurveAdded = false;
675 Если (AnimCurveNode)
677   Объявляет — int ChannelIndex = AnimCurveNode->GetChannelIndex(pChannelName);
678   Если (ChannelIndex != -1)
680     Если (FbxAnimCurve* CurrentAnimCurve = AnimCurveNode->GetCurve(ChannelIndex))
682       Вызывает ImportCurve(CurrentAnimCurve, Scale, InterchangeCurves.AddDefaulted_GetRef().Keys)
683       Записывает в bInterchangeCurveAdded значение true
688 Если (!bInterchangeCurveAdded)
690   Вызывает InterchangeCurves.AddDefaulted()
```

<a id="sym-415498"></a>

## UE::Interchange::Private::FAnimationPayloadContext::InternalFetchCurveNodePayloadToFile::__anoncb6647b90602

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 695 · function

```
UE::Interchange::Private::FAnimationPayloadContext::InternalFetchCurveNodePayloadToFile::__anoncb6647b90602(FbxNode* Node, double FrameRate)
```

Лямбда AST · строки 695–732

```
694 Захват лямбды — []
701 Если (!ensure(Node))
703   Завершает вызов без значения
707 Вызывает Node->SetPivotState(FbxNode::eSourcePivot, FbxNode::ePivotActive)
708 Вызывает Node->SetPivotState(FbxNode::eDestinationPivot, FbxNode::ePivotActive)
710 Объявляет — FbxVector4 Zero(0, 0, 0);
713 Вызывает Node->SetPostRotation(FbxNode::eDestinationPivot, Zero)
714 Вызывает Node->SetPreRotation(FbxNode::eDestinationPivot, Zero)
715 Вызывает Node->SetRotationOffset(FbxNode::eDestinationPivot, Zero)
716 Вызывает Node->SetScalingOffset(FbxNode::eDestinationPivot, Zero)
717 Вызывает Node->SetRotationPivot(FbxNode::eDestinationPivot, Zero)
718 Вызывает Node->SetScalingPivot(FbxNode::eDestinationPivot, Zero)
720 Вызывает Node->SetRotationOrder(FbxNode::eDestinationPivot, eEulerXYZ)
727 Вызывает Node->SetGeometricTranslation(FbxNode::eDestinationPivot, Zero)
728 Вызывает Node->SetGeometricRotation(FbxNode::eDestinationPivot, Zero)
729 Вызывает Node->SetGeometricScaling(FbxNode::eDestinationPivot, Zero)
731 Вызывает Node->ConvertPivotAnimationRecursive(nullptr, FbxNode::eDestinationPivot, FrameRate)
```

<a id="sym-415499"></a>

## UE::Interchange::Private::FAnimationPayloadContext::InternalFetchMorphTargetCurvePayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 762 · function

```
bool UE::Interchange::Private::FAnimationPayloadContext::InternalFetchMorphTargetCurvePayloadToFile(FFbxParser & Parser,const FString & PayloadFilepath)
```

AST · строки 762–781

```
764 Вызывает check(MorphTargetFetchPayloadData.IsSet())
765 Объявляет — FMorphTargetFetchPayloadData& FetchPayloadData = MorphTargetFetchPayloadData.GetValue();
767 Объявляет — TArray<FInterchangeCurve> InterchangeCurves;
768 Если (InternalFetchMorphTargetCurvePayload(Parser, InterchangeCurves))
770   Объявляет — FLargeMemoryWriter Ar;
771   Операция — Ar << InterchangeCurves
772   Операция — Ar << FetchPayloadData.InbetweenCurveNames
773   Операция — Ar << FetchPayloadData.InbetweenFullWeights
774   Объявляет — uint8* ArchiveData = Ar.GetData();
775   Объявляет — int64 ArchiveSize = Ar.TotalSize();
776   Объявляет — TArray64<uint8> Buffer(ArchiveData, ArchiveSize);
777   Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
778   Возвращает true
780 Возвращает false
```

<a id="sym-415500"></a>

## UE::Interchange::Private::FAnimationPayloadContext::InternalFetchMorphTargetCurvePayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 783 · function

```
bool UE::Interchange::Private::FAnimationPayloadContext::InternalFetchMorphTargetCurvePayload(FFbxParser & Parser,TArray<FInterchangeCurve> & InterchangeCurves)
```

AST · строки 783–809

```
785 Вызывает check(MorphTargetFetchPayloadData.IsSet())
786 Объявляет — FMorphTargetFetchPayloadData& FetchPayloadData = MorphTargetFetchPayloadData.GetValue();
788 Если (!FetchPayloadData.SDKScene)
790   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
791   Записывает в Message->Text значение LOCTEXT("InternalFetchMorphTargetCurvePayloadToFile_FBXSDKSceneNull", "InternalFetchMorphTargetCurvePayloadToFile, fbx sdk is nullptr.")
792   Возвращает false
795 Объявляет — FbxGeometry* Geometry = FetchPayloadData.SDKScene->GetGeometry(FetchPayloadData.GeometryIndex);
797 Если (!Geometry)
799   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
800   Записывает в Message->Text значение LOCTEXT("InternalFetchMorphTargetCurvePayloadToFile_FBXGeometryNull", "Cannot fetch FBX geometry from the scene.")
801   Возвращает false
803 Объявляет — FbxAnimCurve* AnimCurve = Geometry->GetShapeChannel(FetchPayloadData.MorphTargetIndex, FetchPayloadData.ChannelIndex, FetchPayloadData.AnimLayer);
807 Объявляет — constexpr float ScaleCurve = 0.01f;
808 Возвращает ImportCurve(AnimCurve, ScaleCurve, InterchangeCurves.AddDefaulted_GetRef().Keys)
```

<a id="sym-415501"></a>

## UE::Interchange::Private::FFbxAnimation::AddSkeletalTransformAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 811 · function

```
bool UE::Interchange::Private::FFbxAnimation::AddSkeletalTransformAnimation(UInterchangeBaseNodeContainer & NodeContainer,FbxScene * SDKScene,FFbxParser & Parser,FbxNode * Node,UInterchangeSceneNode * SceneNode,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts,UInterchangeSkeletalAnimationTrackNode * SkeletalAnimationTrackNode,const int32 & AnimationIndex,bool bIsRootJoint)
```

AST · строки 811–866

```
821 Объявляет — FGetFbxTransformCurvesParameters Parameters(SDKScene, Node);
822 Вызывает GetFbxTransformCurves(Parameters, AnimationIndex)
823 Если (!Parameters.IsNodeAnimated)
827   Объявляет — FString RootSkeletonNodeUid;
828   Если (SkeletalAnimationTrackNode->GetCustomSkeletonNodeUid(RootSkeletonNodeUid))
830     Объявляет — const UInterchangeSceneNode* ParentNode = Cast<UInterchangeSceneNode>(NodeContainer.GetNode(SceneNode->GetParentUid()));
832     Цикл с условием — while (ParentNode)
834       Если (SkeletalAnimationTrackNode->IsNodeAnimatedWithBakedCurve(ParentNode->GetUniqueID()))
836         Записывает в Parameters.IsNodeAnimated значение true
837         Выходит из ближайшего цикла или switch — break;
839       Если (ParentNode->GetUniqueID().Equals(RootSkeletonNodeUid))
841         Выходит из ближайшего цикла или switch — break;
843       Записывает в ParentNode значение Cast<UInterchangeSceneNode>(NodeContainer.GetNode(ParentNode->GetParentUid()))
848 Если (Parameters.IsNodeAnimated)
850   Объявляет — FString PayLoadKey = Parser.GetFbxHelper()->GetFbxNodeHierarchyName(Node) + TEXT("_") + FString::FromInt(AnimationIndex) + TEXT("_SkeletalAnimationPayloadKey");
851   Если (ensure(!PayloadContexts.Contains(PayLoadKey)))
853     Объявляет — TSharedPtr<FAnimationPayloadContext> AnimPayload = MakeShared<FAnimationPayloadContext>();
854     Объявляет — FNodeTransformFetchPayloadData FetchPayloadData;
855     Записывает в FetchPayloadData.Node значение Node
856     Записывает в FetchPayloadData.CurrentAnimStack значение Parameters.CurrentAnimStack
857     Записывает в FetchPayloadData.bIsRootJoint значение bIsRootJoint
859     Записывает в AnimPayload->NodeTransformFetchPayloadData значение FetchPayloadData
860     Вызывает PayloadContexts.Add(PayLoadKey, AnimPayload)
862   Вызывает SkeletalAnimationTrackNode->SetAnimationPayloadKeyForSceneNodeUid(SceneNode->GetUniqueID(), PayLoadKey, EInterchangeAnimationPayLoadType::BAKED)
865 Возвращает Parameters.IsNodeAnimated
```

<a id="sym-415502"></a>

## UE::Interchange::Private::FFbxAnimation::AddNodeAttributeCurvesAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 868 · function

```
void UE::Interchange::Private::FFbxAnimation::AddNodeAttributeCurvesAnimation(FFbxParser & Parser,FbxNode * Node,FbxProperty & Property,FbxAnimCurveNode * AnimCurveNode,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts,EFbxType PropertyType,TOptional<FString> & OutPayloadKey,TOptional<bool> & OutIsStepCurve)
```

AST · строки 868–895

```
877 Объявляет — const FString PropertyName = Parser.GetFbxHelper()->GetFbxPropertyName(Property);
878 Объявляет — const FString PayLoadKey = Parser.GetFbxHelper()->GetFbxNodeHierarchyName(Node) + PropertyName + TEXT("_AnimationPayloadKey");
879 Если (ensure(!PayloadContexts.Contains(PayLoadKey)))
881   Объявляет — TSharedPtr<FAnimationPayloadContext> AnimPayload = MakeShared<FAnimationPayloadContext>();
882   Объявляет — FAttributeFetchPayloadData FetchPayloadData;
883   Записывает в FetchPayloadData.Node значение Node
884   Записывает в FetchPayloadData.AnimCurves значение AnimCurveNode
887   Записывает в OutIsStepCurve значение !IsFbxPropertyTypeDecimal(PropertyType) && IsStepCurve(AnimCurveNode)
888   Записывает в FetchPayloadData.bAttributeTypeIsStepCurveAnimation значение OutIsStepCurve.GetValue()
889   Записывает в FetchPayloadData.PropertyType значение PropertyType
890   Записывает в FetchPayloadData.Property значение Property
891   Записывает в AnimPayload->AttributeFetchPayloadData значение FetchPayloadData
892   Вызывает PayloadContexts.Add(PayLoadKey, AnimPayload)
893   Записывает в OutPayloadKey значение PayLoadKey
```

<a id="sym-415503"></a>

## UE::Interchange::Private::FFbxAnimation::AddRigidTransformAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 897 · function

```
void UE::Interchange::Private::FFbxAnimation::AddRigidTransformAnimation(FFbxParser & Parser,FbxNode * Node,const int32 & AnimationIndex,FbxAnimCurveNode * TranslationCurveNode,FbxAnimCurveNode * RotationCurveNode,FbxAnimCurveNode * ScaleCurveNode,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts,TOptional<FString> & OutPayloadKey)
```

AST · строки 897–923

```
906 Объявляет — const FString PayloadKeySuffix = FString::Printf(TEXT("_RigidAnimationPayloadKey_%d"), AnimationIndex);
907 Объявляет — const FString PayLoadKey = Parser.GetFbxHelper()->GetFbxNodeHierarchyName(Node) + PayloadKeySuffix;
908 Если (ensure(!PayloadContexts.Contains(PayLoadKey)))
910   Объявляет — TSharedPtr<FAnimationPayloadContext> AnimPayload = MakeShared<FAnimationPayloadContext>();
911   Объявляет — FAttributeNodeTransformFetchPayloadData FetchPayloadData;
912   Записывает в FetchPayloadData.FrameRate значение Parser.GetFrameRate()
913   Записывает в FetchPayloadData.Node значение Node
914   Записывает в FetchPayloadData.TranlsationCurveNode значение TranslationCurveNode
915   Записывает в FetchPayloadData.RotationCurveNode значение RotationCurveNode
916   Записывает в FetchPayloadData.ScaleCurveNode значение ScaleCurveNode
919   Записывает в AnimPayload->AttributeNodeTransformFetchPayloadData значение FetchPayloadData
920   Вызывает PayloadContexts.Add(PayLoadKey, AnimPayload)
921   Записывает в OutPayloadKey значение PayLoadKey
```

<a id="sym-415504"></a>

## UE::Interchange::Private::FFbxAnimation::AddMorphTargetCurvesAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 925 · function

```
void UE::Interchange::Private::FFbxAnimation::AddMorphTargetCurvesAnimation(FbxScene * SDKScene,FFbxParser & Parser,UInterchangeSkeletalAnimationTrackNode * SkeletalAnimationTrackNode,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts,const FMorphTargetAnimationBuildingData & MorphTargetAnimationBuildingData)
```

AST · строки 925–956

```
931 Объявляет — FString PayLoadKey = MorphTargetAnimationBuildingData.MorphTargetNodeUid + TEXT("\\") + (MorphTargetAnimationBuildingData.InterchangeMeshNode ? MorphTargetAnimationBuildingData.InterchangeMeshNode->GetUniqueID() : FString()) //Same shape can be animated on different mesh node + TEXT("\\") + FString::FromInt(MorphTargetAnimationBuildingData.AnimationIndex) + TEXT("\\") + FString::FromInt(MorphTargetAnimationBuildingData.MorphTargetIndex) + TEXT("\\") + FString::FromInt(MorphTargetAnimationBuildingData.ChannelIndex) + TEXT("_CurveAnimationPayloadKey");
938 Если (ensure(!PayloadContexts.Contains(PayLoadKey)))
940   Объявляет — TSharedPtr<FAnimationPayloadContext> AnimPayload = MakeShared<FAnimationPayloadContext>();
941   Объявляет — FMorphTargetFetchPayloadData FetchPayloadData;
942   Записывает в FetchPayloadData.SDKScene значение SDKScene
943   Записывает в FetchPayloadData.GeometryIndex значение MorphTargetAnimationBuildingData.GeometryIndex
944   Записывает в FetchPayloadData.MorphTargetIndex значение MorphTargetAnimationBuildingData.MorphTargetIndex
945   Записывает в FetchPayloadData.ChannelIndex значение MorphTargetAnimationBuildingData.ChannelIndex
946   Записывает в FetchPayloadData.AnimLayer значение MorphTargetAnimationBuildingData.AnimLayer
947   Записывает в FetchPayloadData.InbetweenCurveNames значение MorphTargetAnimationBuildingData.InbetweenCurveNames
948   Записывает в FetchPayloadData.InbetweenFullWeights значение MorphTargetAnimationBuildingData.InbetweenFullWeights
950   Записывает в AnimPayload->MorphTargetFetchPayloadData значение FetchPayloadData
952   Вызывает PayloadContexts.Add(PayLoadKey, AnimPayload)
955 Вызывает SkeletalAnimationTrackNode->SetAnimationPayloadKeyForMorphTargetNodeUid(MorphTargetAnimationBuildingData.MorphTargetNodeUid, PayLoadKey, EInterchangeAnimationPayLoadType::MORPHTARGETCURVE)
```

<a id="sym-415505"></a>

## UE::Interchange::Private::FFbxAnimation::IsFbxPropertyTypeSupported

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 958 · function

```
bool UE::Interchange::Private::FFbxAnimation::IsFbxPropertyTypeSupported(EFbxType PropertyType)
```

AST · строки 958–983

```
960 Выбор ветви — switch (PropertyType)
962   Ветка EFbxType::eFbxBool
963   Ветка EFbxType::eFbxChar
964   Ветка EFbxType::eFbxUChar
965   Ветка EFbxType::eFbxShort
966   Ветка EFbxType::eFbxUShort
967   Ветка EFbxType::eFbxInt
968   Ветка EFbxType::eFbxUInt
969   Ветка EFbxType::eFbxLongLong
970   Ветка EFbxType::eFbxULongLong
971   Ветка EFbxType::eFbxHalfFloat
972   Ветка EFbxType::eFbxFloat
973   Ветка EFbxType::eFbxDouble
974   Ветка EFbxType::eFbxDouble2
975   Ветка EFbxType::eFbxDouble3
976   Ветка EFbxType::eFbxDouble4
977   Ветка EFbxType::eFbxEnum
978   Ветка EFbxType::eFbxString
979     Возвращает true
982 Возвращает false
```

<a id="sym-415506"></a>

## UE::Interchange::Private::FFbxAnimation::IsFbxPropertyTypeDecimal

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 985 · function

```
bool UE::Interchange::Private::FFbxAnimation::IsFbxPropertyTypeDecimal(EFbxType PropertyType)
```

AST · строки 985–999

```
987 Выбор ветви — switch (PropertyType)
989   Ветка EFbxType::eFbxHalfFloat
990   Ветка EFbxType::eFbxFloat
991   Ветка EFbxType::eFbxDouble
992   Ветка EFbxType::eFbxDouble2
993   Ветка EFbxType::eFbxDouble3
994   Ветка EFbxType::eFbxDouble4
995     Возвращает true
998 Возвращает false
```

<a id="sym-415507"></a>

## UE::Interchange::Private::FFbxAnimation::FetchAnimationBakeTransformPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 1002 · function

```
bool UE::Interchange::Private::FFbxAnimation::FetchAnimationBakeTransformPayload(FFbxParser & Parser,FbxScene * SDKScene,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts,const TArray<const UE::Interchange::FAnimationPayloadQuery * > & PayloadQueries,const FString & ResultFolder,FCriticalSection * ResultPayloadsCriticalSection,TAtomic<int64> & UniqueIdCounter,TMap<FString,FString> & ResultPayloads,TArray<FText> & OutErrorMessages)
```

AST · строки 1002–1189

```
1010 Операция — struct FPayloadQueryHelper { const UE::Interchange::FAnimationPayloadQuery* PayloadQuery; TSharedPtr<FPayloadContextBase> PayloadContext; FPayloadQueryHelper(const UE::Interchange::FAnimationPayloadQuery* InPayloadQuery, TSharedPtr<FPayloadContextBase> InPayloadContext) : PayloadQuery(InPayloadQuery) , PayloadContext(InPayloadContext) { } }
1020 Операция — struct FPayloadDataHelper { FString QueryHashString; //Used for payload file name FAnimationPayloadData PayloadData; FPayloadDataHelper(const FString& InHashString, const FString& InSceneNodeUID, const FInterchangeAnimationPayLoadKey& InPayloadKey) : QueryHashString(InHashString) , PayloadData(InSceneNodeUID, InPayloadKey) { } }
1032 Если (PayloadQueries.Num() == 0)
1034   Возвращает true
1039 Объявляет — FAnimationTimeDescription TimeDescription = PayloadQueries[0]->TimeDescription;
1040 Если (!ensure(!FMath::IsNearlyZero(TimeDescription.BakeFrequency)))
1042   Вызывает OutErrorMessages.Add(LOCTEXT("BakeFrequencyZero", "Cannot fetch FBX animation bake transforms payload because the bake frequency is zero."))
1043   Возвращает false
1045 Объявляет — FbxTime StartTime;
1046 Вызывает StartTime.SetSecondDouble(TimeDescription.RangeStartSecond)
1047 Объявляет — FbxTime EndTime;
1048 Вызывает EndTime.SetSecondDouble(TimeDescription.RangeStopSecond)
1049 Если (!ensure(TimeDescription.RangeStopSecond > TimeDescription.RangeStartSecond))
1051   Вызывает OutErrorMessages.Add(LOCTEXT("InvalidRange", "Cannot fetch FBX animation bake transforms payload because the bake range is invalid."))
1052   Возвращает false
1054 Объявляет — const double TimeStepSecond = 1.0 / TimeDescription.BakeFrequency;
1055 Объявляет — FbxTime TimeStep = 0;
1056 Вызывает TimeStep.SetSecondDouble(TimeStepSecond)
1058 Объявляет — const double SequenceLength = FMath::Max<double>(TimeDescription.RangeStopSecond - TimeDescription.RangeStartSecond, TimeStepSecond);
1059 Объявляет — const int32 NumFrame = FMath::RoundToInt32(SequenceLength * TimeDescription.BakeFrequency);
1060 Объявляет — int32 BakeKeyCount = NumFrame + 1;
1062 Вызывает ensure(NumFrame >= 0)
1066 Объявляет — TMap<FbxAnimStack*, TArray<FPayloadQueryHelper>> PayloadQueryHelpers;
1068 Перебор — for (const UE::Interchange::FAnimationPayloadQuery* PayloadQuery : PayloadQueries)
1070   Если (!PayloadContexts.Contains(PayloadQuery->PayloadKey.UniqueId))
1072     Вызывает OutErrorMessages.Add(FText::Format(LOCTEXT("CannotRetrievePayload", "Cannot retrieve payload; payload key['{0}'] doesn't have any context."), FText::FromString(PayloadQuery->PayloadKey.UniqueId)))
1073     Переходит к следующей итерации — continue;
1076   Объявляет — TSharedPtr<FPayloadContextBase> PayloadContext = PayloadContexts.FindChecked(PayloadQuery->PayloadKey.UniqueId);
1078   Объявляет — FbxAnimStack* AnimStack = PayloadContext->GetAnimStack();
1079   Если (!AnimStack)
1081     Переходит к следующей итерации — continue;
1084   Объявляет — FString ResultPayloadUniqueId = PayloadQuery->GetHashString();
1087   Объявляет — FScopeLock Lock(ResultPayloadsCriticalSection);
1089   Если (ResultPayloads.Contains(ResultPayloadUniqueId))
1091     Переходит к следующей итерации — continue;
1095   Объявляет — TArray<FPayloadQueryHelper>& PayloadHelpersPerAnimStack = PayloadQueryHelpers.FindOrAdd(AnimStack);
1096   Вызывает PayloadHelpersPerAnimStack.Add(FPayloadQueryHelper(PayloadQuery, PayloadContexts.FindChecked(PayloadQuery->PayloadKey.UniqueId)))
1101 Перебор — for (TPair<FbxAnimStack*, TArray<FPayloadQueryHelper>>& AnimStackPayloadQueryHelpersPair : PayloadQueryHelpers)
1103   Вызывает SDKScene->SetCurrentAnimationStack(AnimStackPayloadQueryHelpersPair.Key)
1105   Объявляет — TArray<FPayloadQueryHelper>& PayloadQueryHelpersForAnimStack = AnimStackPayloadQueryHelpersPair.Value;
1108   Объявляет — TArray<FPayloadDataHelper> PayloadDataHelpersForAnimStack;
1109   Вызывает PayloadDataHelpersForAnimStack.Empty(PayloadQueryHelpersForAnimStack.Num())
1110   Перебор — for (FPayloadQueryHelper& PayloadQueryHelper : PayloadQueryHelpersForAnimStack)
1112     Объявляет — FPayloadDataHelper PayloadDataHelper(PayloadQueryHelper.PayloadQuery->GetHashString(), PayloadQueryHelper.PayloadQuery->SceneNodeUniqueID, PayloadQueryHelper.PayloadQuery->PayloadKey);
1114     Записывает в PayloadDataHelper.PayloadData.BakeFrequency значение PayloadQueryHelper.PayloadQuery->TimeDescription.BakeFrequency
1115     Записывает в PayloadDataHelper.PayloadData.RangeStartTime значение PayloadQueryHelper.PayloadQuery->TimeDescription.RangeStartSecond
1116     Записывает в PayloadDataHelper.PayloadData.RangeEndTime значение PayloadQueryHelper.PayloadQuery->TimeDescription.RangeStopSecond
1118     Вызывает PayloadDataHelper.PayloadData.Transforms.SetNum(BakeKeyCount)
1120     Вызывает PayloadDataHelpersForAnimStack.Add(PayloadDataHelper)
1125   Объявляет — FbxTime CurrentTime = StartTime;
1126   Цикл — for (size_t FrameIndex = 0; FrameIndex < BakeKeyCount; FrameIndex++, CurrentTime+=TimeStep)
1130     Цикл — for (size_t PayloadDataIndex = 0; PayloadDataIndex < PayloadDataHelpersForAnimStack.Num(); PayloadDataIndex++)
1132       Объявляет — FPayloadQueryHelper& PayloadQueryHelper = PayloadQueryHelpersForAnimStack[PayloadDataIndex];
1133       Объявляет — FPayloadDataHelper& PayloadDataHelper = PayloadDataHelpersForAnimStack[PayloadDataIndex];
1135       Объявляет — FTransform Transform;
1136       Если (PayloadQueryHelper.PayloadContext->FetchAnimationBakeTransformPayloadForTime(Parser, CurrentTime, Transform))
1138         Записывает в PayloadDataHelper.PayloadData.Transforms[FrameIndex] значение Transform
1140       Иначе
1142         Если (FrameIndex == 0)
1144           Записывает в PayloadDataHelper.PayloadData.Transforms[FrameIndex] значение FTransform::Identity
1146         Иначе
1148           Записывает в PayloadDataHelper.PayloadData.Transforms[FrameIndex] значение PayloadDataHelper.PayloadData.Transforms[FrameIndex - 1]
1155   Вызывает ParallelFor(PayloadDataHelpersForAnimStack.Num(), [&PayloadDataHelpersForAnimStack, &ResultPayloads, &ResultPayloadsCriticalSection, &ResultFolder, &UniqueIdCounter](int32 PayloadDataHelperIndex) { FPayloadDataHelper& PayloadDataHelper = PayloadDataHelpersForAnimStack[PayloadDataHelperIndex]; FString QueryHashString = PayloadDataHelper.QueryHashString; //PayloadQuery's GetHashString() FString PayloadFilepathCopy; { FScopeLock Lock(ResultPayloadsCriticalSection); //If we already have extract this mesh, no need to extract again if (ResultPayloads.Contains(QueryHashString)) { return; } FString& PayloadFilepath = ResultPayloads.FindOrAdd(QueryHashString); //To avoid file path with too many character, we hash the payloadKey so we have a deterministic length for the file path. PayloadFilepath = ResultFolder + TEXT("/") + QueryHashString + FString::FromInt(UniqueIdCounter.IncrementExchange()) + TEXT(".payload"); //Copy the map filename key because we are multithreaded and the TMap can be reallocated PayloadFilepathCopy = PayloadFilepath; } FString PayloadFilepath = PayloadFilepathCopy; FLargeMemoryWriter Ar; PayloadDataHelper.PayloadData.SerializeBaked(Ar); uint8* ArchiveData = Ar.GetData(); int64 ArchiveSize = Ar.TotalSize(); TArray64<uint8> Buffer(ArchiveData, ArchiveSize); FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath); })
1188 Возвращает true
```

<a id="sym-415508"></a>

## UE::Interchange::Private::FFbxAnimation::FetchAnimationBakeTransformPayload::FPayloadQueryHelper::FPayloadQueryHelper

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 1014 · function

```
UE::Interchange::Private::FFbxAnimation::FetchAnimationBakeTransformPayload::FPayloadQueryHelper::FPayloadQueryHelper(const UE::Interchange::FAnimationPayloadQuery * InPayloadQuery,TSharedPtr<FPayloadContextBase> InPayloadContext)
```

AST · строки 1014–1018

```
1015 Инициализирует — : PayloadQuery(InPayloadQuery) , PayloadContext(InPayloadContext)
1017 Пустое тело функции.
```

<a id="sym-415509"></a>

## UE::Interchange::Private::FFbxAnimation::FetchAnimationBakeTransformPayload::FPayloadDataHelper::FPayloadDataHelper

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 1024 · function

```
UE::Interchange::Private::FFbxAnimation::FetchAnimationBakeTransformPayload::FPayloadDataHelper::FPayloadDataHelper(const FString & InHashString,const FString & InSceneNodeUID,const FInterchangeAnimationPayLoadKey & InPayloadKey)
```

AST · строки 1024–1028

```
1025 Инициализирует — : QueryHashString(InHashString) , PayloadData(InSceneNodeUID, InPayloadKey)
1027 Пустое тело функции.
```

<a id="sym-415510"></a>

## UE::Interchange::Private::FFbxAnimation::FetchAnimationBakeTransformPayload::__anoncb6647b90702

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.cpp, строка 1156 · function

```
UE::Interchange::Private::FFbxAnimation::FetchAnimationBakeTransformPayload::__anoncb6647b90702(int32 PayloadDataHelperIndex)
```

Лямбда AST · строки 1156–1185

```
1155 Захват лямбды — [&PayloadDataHelpersForAnimStack, &ResultPayloads, &ResultPayloadsCriticalSection, &ResultFolder, &UniqueIdCounter]
1157 Объявляет — FPayloadDataHelper& PayloadDataHelper = PayloadDataHelpersForAnimStack[PayloadDataHelperIndex];
1158 Объявляет — FString QueryHashString = PayloadDataHelper.QueryHashString;
1160 Объявляет — FString PayloadFilepathCopy;
1162 Объявляет — FScopeLock Lock(ResultPayloadsCriticalSection);
1164 Если (ResultPayloads.Contains(QueryHashString))
1166   Завершает вызов без значения
1169 Объявляет — FString& PayloadFilepath = ResultPayloads.FindOrAdd(QueryHashString);
1171 Записывает в PayloadFilepath значение ResultFolder + TEXT("/") + QueryHashString + FString::FromInt(UniqueIdCounter.IncrementExchange()) + TEXT(".payload")
1174 Записывает в PayloadFilepathCopy значение PayloadFilepath
1177 Объявляет — FString PayloadFilepath = PayloadFilepathCopy;
1179 Объявляет — FLargeMemoryWriter Ar;
1180 Вызывает PayloadDataHelper.PayloadData.SerializeBaked(Ar)
1181 Объявляет — uint8* ArchiveData = Ar.GetData();
1182 Объявляет — int64 ArchiveSize = Ar.TotalSize();
1183 Объявляет — TArray64<uint8> Buffer(ArchiveData, ArchiveSize);
1184 Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
```

<a id="sym-415511"></a>

## UE::Interchange::Private::FAnimationPayloadContext::~FAnimationPayloadContext

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 83 · prototype

```
UE::Interchange::Private::FAnimationPayloadContext::~FAnimationPayloadContext()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-415512"></a>

## UE::Interchange::Private::FAnimationPayloadContext::GetPayloadType

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 84 · function

```
FString UE::Interchange::Private::FAnimationPayloadContext::GetPayloadType() const
```

Возвращает результат TEXT с аргументами "TransformAnimation-PayloadContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает TEXT("TransformAnimation-PayloadContext")
```

<a id="sym-415513"></a>

## UE::Interchange::Private::FAnimationPayloadContext::FetchPayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 85 · prototype

```
bool UE::Interchange::Private::FAnimationPayloadContext::FetchPayloadToFile(FFbxParser & Parser,const FString & PayloadFilepath)
```

[Разбор связанной реализации](symbols-0416.md#sym-415492)

<a id="sym-415514"></a>

## UE::Interchange::Private::FAnimationPayloadContext::FetchAnimationBakeTransformPayloadForTime

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 86 · prototype

```
bool UE::Interchange::Private::FAnimationPayloadContext::FetchAnimationBakeTransformPayloadForTime(FFbxParser & Parser,const FbxTime Currenttime,FTransform & Out)
```

[Разбор связанной реализации](symbols-0416.md#sym-415493)

<a id="sym-415515"></a>

## UE::Interchange::Private::FAnimationPayloadContext::GetAnimStack

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 87 · prototype

```
FbxAnimStack * UE::Interchange::Private::FAnimationPayloadContext::GetAnimStack()
```

[Разбор связанной реализации](symbols-0416.md#sym-415495)

<a id="sym-415516"></a>

## UE::Interchange::Private::FAnimationPayloadContext::InternalFetchCurveNodePayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 94 · prototype

```
bool UE::Interchange::Private::FAnimationPayloadContext::InternalFetchCurveNodePayloadToFile(FFbxParser & Parser,const FString & PayloadFilepath)
```

[Разбор связанной реализации](symbols-0416.md#sym-415496)

<a id="sym-415517"></a>

## UE::Interchange::Private::FAnimationPayloadContext::InternalFetchMorphTargetCurvePayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 95 · prototype

```
bool UE::Interchange::Private::FAnimationPayloadContext::InternalFetchMorphTargetCurvePayloadToFile(FFbxParser & Parser,const FString & PayloadFilepath)
```

[Разбор связанной реализации](symbols-0416.md#sym-415499)

<a id="sym-415518"></a>

## UE::Interchange::Private::FAnimationPayloadContext::InternalFetchMorphTargetCurvePayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 96 · prototype

```
bool UE::Interchange::Private::FAnimationPayloadContext::InternalFetchMorphTargetCurvePayload(FFbxParser & Parser,TArray<FInterchangeCurve> & InterchangeCurves)
```

[Разбор связанной реализации](symbols-0416.md#sym-415500)

<a id="sym-415519"></a>

## UE::Interchange::Private::FFbxAnimation::AddSkeletalTransformAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 103 · prototype

```
bool UE::Interchange::Private::FFbxAnimation::AddSkeletalTransformAnimation(UInterchangeBaseNodeContainer & NodeContainer,FbxScene * SDKScene,FFbxParser & Parser,FbxNode * Node,UInterchangeSceneNode * UnrealNode,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts,UInterchangeSkeletalAnimationTrackNode * SkeletalAnimationTrackNode,const int32 & AnimationIndex,bool bIsRootJoint)
```

[Разбор связанной реализации](symbols-0416.md#sym-415501)

Комментарий исходника

```
This function add the payload key if the scene node transform is animated.
```

<a id="sym-415520"></a>

## UE::Interchange::Private::FFbxAnimation::AddNodeAttributeCurvesAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 114 · prototype

```
void UE::Interchange::Private::FFbxAnimation::AddNodeAttributeCurvesAnimation(FFbxParser & Parser,FbxNode * Node,FbxProperty & Property,FbxAnimCurveNode * AnimCurveNode,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts,EFbxType PropertyType,TOptional<FString> & OutPayloadKey,TOptional<bool> & OutIsStepCurve)
```

[Разбор связанной реализации](symbols-0416.md#sym-415502)

Комментарий исходника

```
This function add the payload key for an animated node user attribute.
```

<a id="sym-415521"></a>

## UE::Interchange::Private::FFbxAnimation::AddRigidTransformAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 123 · prototype

```
void UE::Interchange::Private::FFbxAnimation::AddRigidTransformAnimation(FFbxParser & Parser,FbxNode * Node,const int32 & AnimationIndex,FbxAnimCurveNode * TranslationCurveNode,FbxAnimCurveNode * RotationCurveNode,FbxAnimCurveNode * ScaleCurveNode,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts,TOptional<FString> & OutPayloadKey)
```

[Разбор связанной реализации](symbols-0416.md#sym-415503)

<a id="sym-415522"></a>

## UE::Interchange::Private::FFbxAnimation::AddMorphTargetCurvesAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 133 · prototype

```
void UE::Interchange::Private::FFbxAnimation::AddMorphTargetCurvesAnimation(FbxScene * SDKScene,FFbxParser & Parser,UInterchangeSkeletalAnimationTrackNode * SkeletalAnimationTrackNode,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts,const FMorphTargetAnimationBuildingData & MorphTargetAnimationBuildingData)
```

[Разбор связанной реализации](symbols-0416.md#sym-415504)

Комментарий исходника

```
This function add the payload key for an animated curve for morph target.
```

<a id="sym-415523"></a>

## UE::Interchange::Private::FFbxAnimation::IsFbxPropertyTypeSupported

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 139 · prototype

```
bool UE::Interchange::Private::FFbxAnimation::IsFbxPropertyTypeSupported(EFbxType PropertyType)
```

[Разбор связанной реализации](symbols-0416.md#sym-415505)

<a id="sym-415524"></a>

## UE::Interchange::Private::FFbxAnimation::IsFbxPropertyTypeDecimal

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 140 · prototype

```
bool UE::Interchange::Private::FFbxAnimation::IsFbxPropertyTypeDecimal(EFbxType PropertyType)
```

[Разбор связанной реализации](symbols-0416.md#sym-415506)

<a id="sym-415525"></a>

## UE::Interchange::Private::FFbxAnimation::FetchAnimationBakeTransformPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxAnimation.h, строка 143 · prototype

```
bool UE::Interchange::Private::FFbxAnimation::FetchAnimationBakeTransformPayload(FFbxParser & Parser,FbxScene * SDKScene,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts,const TArray<const UE::Interchange::FAnimationPayloadQuery * > & PayloadQueries,const FString & ResultFolder,FCriticalSection * ResultPayloadsCriticalSection,TAtomic<int64> & UniqueIdCounter,TMap<FString,FString> & ResultPayloads,TArray<FText> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0416.md#sym-415507)

Комментарий исходника

```
PayloadQueries arriving here should be of the same start/stop and frequency:
```

<a id="sym-415526"></a>

## UE::Interchange::Private::FillCameraNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxCamera.cpp, строка 22 · function

```
void UE::Interchange::Private::FillCameraNode(UInterchangePhysicalCameraNode * CameraNode,FbxCamera & SourceCamera)
```

AST · строки 22–42

```
24 Если (!CameraNode)
26   Завершает вызов без значения
29 Объявляет — float FocalLength;
30 Если (SourceCamera.GetApertureMode() == FbxCamera::eFocalLength)
32   Записывает в FocalLength значение SourceCamera.FocalLength.Get()
34 Иначе
36   Записывает в FocalLength значение SourceCamera.ComputeFocalLength(SourceCamera.FieldOfView.Get())
39 Вызывает CameraNode->SetCustomFocalLength(FocalLength)
40 Вызывает CameraNode->SetCustomSensorHeight(FUnitConversion::Convert(SourceCamera.GetApertureHeight(), EUnit::Inches, EUnit::Millimeters))
41 Вызывает CameraNode->SetCustomSensorWidth(FUnitConversion::Convert(SourceCamera.GetApertureWidth(), EUnit::Inches, EUnit::Millimeters))
```

<a id="sym-415527"></a>

## UE::Interchange::Private::FFbxCamera::CreateCameraNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxCamera.cpp, строка 44 · function

```
UInterchangePhysicalCameraNode * UE::Interchange::Private::FFbxCamera::CreateCameraNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeUid,const FString & NodeName)
```

AST · строки 44–57

```
46 Объявляет — UInterchangePhysicalCameraNode* CameraNode = NewObject<UInterchangePhysicalCameraNode>(&NodeContainer, NAME_None);
47 Если (!ensure(CameraNode))
49   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
50   Записывает в Message->Text значение LOCTEXT("CannotAllocateNode", "Cannot allocate a node when importing FBX.")
51   Возвращает nullptr
54 Вызывает NodeContainer.SetupNode(CameraNode, NodeUid, NodeName, EInterchangeNodeContainerType::TranslatedAsset)
56 Возвращает CameraNode
```

<a id="sym-415528"></a>

## UE::Interchange::Private::FFbxCamera::AddCamerasRecursively

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxCamera.cpp, строка 59 · function

```
void UE::Interchange::Private::FFbxCamera::AddCamerasRecursively(FbxNode * Node,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 59–87

```
61 Объявляет — int32 AttributeCount = Node->GetNodeAttributeCount();
62 Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeCount; ++AttributeIndex)
64   Объявляет — FbxNodeAttribute* NodeAttribute = Node->GetNodeAttributeByIndex(AttributeIndex);
66   Если (NodeAttribute && NodeAttribute->GetAttributeType() == FbxNodeAttribute::eCamera)
68     Объявляет — FString NodeName = Parser.GetFbxHelper()->GetNodeAttributeName(NodeAttribute, UInterchangePhysicalCameraNode::StaticAssetTypeName());
69     Объявляет — FString NodeUid = Parser.GetFbxHelper()->GetNodeAttributeUniqueID(NodeAttribute, UInterchangePhysicalCameraNode::StaticAssetTypeName());
71     Объявляет — const UInterchangePhysicalCameraNode* CameraNode = Cast<const UInterchangePhysicalCameraNode>(NodeContainer.GetNode(NodeUid));
73     Если (!CameraNode)
75       Объявляет — UInterchangePhysicalCameraNode* NewCameraNode = CreateCameraNode(NodeContainer, NodeUid, NodeName);
76       Вызывает FillCameraNode(NewCameraNode, static_cast<FbxCamera&>(*NodeAttribute))
81 Объявляет — const int32 ChildCount = Node->GetChildCount();
82 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildCount; ++ChildIndex)
84   Объявляет — FbxNode* ChildNode = Node->GetChild(ChildIndex);
85   Вызывает AddCamerasRecursively(ChildNode, NodeContainer)
```

<a id="sym-415529"></a>

## UE::Interchange::Private::FFbxCamera::AddAllCameras

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxCamera.cpp, строка 89 · function

```
void UE::Interchange::Private::FFbxCamera::AddAllCameras(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 89–92

```
91 Вызывает AddCamerasRecursively(SDKScene->GetRootNode(), NodeContainer)
```

<a id="sym-415530"></a>

## UE::Interchange::Private::FFbxCamera::FFbxCamera

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxCamera.h, строка 21 · function

```
UE::Interchange::Private::FFbxCamera::FFbxCamera(FFbxParser & InParser)
```

AST · строки 21–23

```
22 Инициализирует — : Parser(InParser)
23 Пустое тело функции.
```

<a id="sym-415531"></a>

## UE::Interchange::Private::FFbxCamera::AddAllCameras

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxCamera.h, строка 30 · prototype

```
void UE::Interchange::Private::FFbxCamera::AddAllCameras(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415529)

Комментарий исходника

```
Create a UInterchangePhysicalCameraNode and add it to the NodeContainer for all FbxNodeAttributes of type eCamera that the fbx file contains.

@note - Any node that already exist in the NodeContainer will not be created or modified.
```

<a id="sym-415532"></a>

## UE::Interchange::Private::FFbxCamera::CreateCameraNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxCamera.h, строка 33 · prototype

```
UInterchangePhysicalCameraNode * UE::Interchange::Private::FFbxCamera::CreateCameraNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeUID,const FString & NodeName)
```

[Разбор связанной реализации](symbols-0416.md#sym-415527)

<a id="sym-415533"></a>

## UE::Interchange::Private::FFbxCamera::AddCamerasRecursively

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxCamera.h, строка 34 · prototype

```
void UE::Interchange::Private::FFbxCamera::AddCamerasRecursively(FbxNode * Node,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415528)

<a id="sym-415534"></a>

## UE::Interchange::Private::GetFileAxisDirection

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.cpp, строка 16 · function

```
FString UE::Interchange::Private::GetFileAxisDirection(FbxAxisSystem FileAxisSystem)
```

AST · строки 16–56

```
18 Объявляет — FString AxisDirection;
19 Объявляет — int32 Sign = 1;
20 Выбор ветви — switch (FileAxisSystem.GetUpVector(Sign))
22   Ветка FbxAxisSystem::eXAxis
24     Обновляет AxisDirection операцией += с TEXT("X")
26     Выходит из ближайшего цикла или switch — break;
27   Ветка FbxAxisSystem::eYAxis
29     Обновляет AxisDirection операцией += с TEXT("Y")
31     Выходит из ближайшего цикла или switch — break;
32   Ветка FbxAxisSystem::eZAxis
34     Обновляет AxisDirection операцией += с TEXT("Z")
36     Выходит из ближайшего цикла или switch — break;
40 Обновляет AxisDirection операцией += с Sign == 1 ? TEXT("-UP") : TEXT("-DOWN")
42 Выбор ветви — switch (FileAxisSystem.GetCoorSystem())
44   Ветка FbxAxisSystem::eLeftHanded
46     Обновляет AxisDirection операцией += с TEXT(" (LH)")
48     Выходит из ближайшего цикла или switch — break;
49   Ветка FbxAxisSystem::eRightHanded
51     Обновляет AxisDirection операцией += с TEXT(" (RH)")
53     Выходит из ближайшего цикла или switch — break;
55 Возвращает AxisDirection
```

<a id="sym-415535"></a>

## UE::Interchange::Private::FFbxConvert::ConvertScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.cpp, строка 58 · function

```
void UE::Interchange::Private::FFbxConvert::ConvertScene(FbxScene * SDKScene,const bool bConvertScene,const bool bForceFrontXAxis,const bool bConvertSceneUnit,FString & FileSystemDirection,FString & FileUnitSystem,FbxAMatrix & AxisConversionInverseMatrix,FbxAMatrix & JointOrientationMatrix)
```

AST · строки 58–126

```
63 Если (!ensure(SDKScene))
66   Завершает вызов без значения
69 Объявляет — const FbxGlobalSettings& GlobalSettings = SDKScene->GetGlobalSettings();
70 Объявляет — FbxTime::EMode TimeMode = GlobalSettings.GetTimeMode();
72 Объявляет — float FbxFramerate = FbxTime::GetFrameRate(TimeMode);
78 Объявляет — FbxAxisSystem FileAxisSystem = SDKScene->GetGlobalSettings().GetAxisSystem();
79 Записывает в FileSystemDirection значение GetFileAxisDirection(FileAxisSystem)
81 Вызывает AxisConversionInverseMatrix.SetIdentity()
82 Вызывает JointOrientationMatrix.SetIdentity()
84 Если (bConvertScene)
87   Объявляет — FbxAxisSystem::EUpVector UpVector = FbxAxisSystem::EUpVector::eZAxis;
88   Объявляет — FbxAxisSystem::EFrontVector FrontVector = (FbxAxisSystem::EFrontVector)(bForceFrontXAxis ? FbxAxisSystem::eParityEven : -FbxAxisSystem::eParityOdd);
89   Объявляет — FbxAxisSystem::ECoordSystem CoordSystem = FbxAxisSystem::ECoordSystem::eRightHanded;
90   Объявляет — FbxAxisSystem UnrealImportAxis(UpVector, FrontVector, CoordSystem);
92   Если (FileAxisSystem != UnrealImportAxis)
94     Вызывает FbxRootNodeUtility::RemoveAllFbxRoots(SDKScene)
95     Вызывает UnrealImportAxis.ConvertScene(SDKScene)
97     Объявляет — FbxAMatrix SourceMatrix;
98     Вызывает FileAxisSystem.GetMatrix(SourceMatrix)
99     Объявляет — FbxAMatrix UnrealMatrix;
100     Вызывает UnrealImportAxis.GetMatrix(UnrealMatrix)
102     Объявляет — FbxAMatrix AxisConversionMatrix;
103     Записывает в AxisConversionMatrix значение SourceMatrix.Inverse() * UnrealMatrix
104     Записывает в AxisConversionInverseMatrix значение AxisConversionMatrix.Inverse()
106     Если (bForceFrontXAxis)
108       Вызывает JointOrientationMatrix.SetR(FbxVector4(-90.0, -90.0, 0.0))
113 Объявляет — FbxSystemUnit OriginalFileUnitSystem = SDKScene->GetGlobalSettings().GetSystemUnit();
114 Записывает в FileUnitSystem значение FString(UTF8_TO_TCHAR(OriginalFileUnitSystem.GetScaleFactorAsString(false).Buffer()))
116 Если (bConvertSceneUnit)
118   Если (OriginalFileUnitSystem != FbxSystemUnit::cm)
120     Вызывает FbxSystemUnit::cm.ConvertScene(SDKScene)
125 Вызывает SDKScene->GetAnimationEvaluator()->Reset()
```

<a id="sym-415536"></a>

## UE::Interchange::Private::FFbxConvert::AdjustCameraTransform

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.cpp, строка 129 · function

```
FTransform UE::Interchange::Private::FFbxConvert::AdjustCameraTransform(const FTransform & Transform)
```

AST · строки 129–139

```
132 Объявляет — const FRotator AdditionalRotation(0.0f, 0.0f, -90.0f);
133 Объявляет — FTransform CameraTransform = FTransform(AdditionalRotation) * Transform;
136 Вызывает CameraTransform.SetScale3D(FVector::OneVector)
138 Возвращает CameraTransform
```

<a id="sym-415537"></a>

## UE::Interchange::Private::FFbxConvert::AdjustLightTransform

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.cpp, строка 141 · function

```
FTransform UE::Interchange::Private::FFbxConvert::AdjustLightTransform(const FTransform & Transform)
```

AST · строки 141–147

```
144 Объявляет — const FRotator AdditionalRotation(0.0f, 90.0f, 0.0f);
145 Объявляет — FTransform LightTransform = FTransform(AdditionalRotation) * Transform;
146 Возвращает LightTransform
```

<a id="sym-415538"></a>

## UE::Interchange::Private::FFbxConvert::ConvertColor

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.cpp, строка 149 · function

```
FLinearColor UE::Interchange::Private::FFbxConvert::ConvertColor(const FbxDouble3 & Color)
```

AST · строки 149–158

```
151 Объявляет — FLinearColor LinearColor;
152 Записывает в LinearColor.R значение (float)Color[0]
153 Записывает в LinearColor.G значение (float)Color[1]
154 Записывает в LinearColor.B значение (float)Color[2]
155 Записывает в LinearColor.A значение 1.f
157 Возвращает LinearColor
```

<a id="sym-415539"></a>

## UE::Interchange::Private::FFbxConvert::MakeString

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.cpp, строка 163 · function

```
FString UE::Interchange::Private::FFbxConvert::MakeString(const ANSICHAR * Name)
```

AST · строки 163–166

```
165 Возвращает FString(UTF8_TO_TCHAR(Name))
```

<a id="sym-415540"></a>

## UE::Interchange::Private::FFbxConvert::ConvertTransform

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 23 · function

```
TransformType UE::Interchange::Private::FFbxConvert::ConvertTransform(const FbxAMatrix & Matrix)
```

AST · строки 23–32

```
25 Объявляет — TransformType Out;
27 Вызывает Out.SetTranslation(ConvertPos<VectorType>(Matrix.GetT()))
28 Вызывает Out.SetScale3D(ConvertScale<VectorType>(Matrix.GetS()))
29 Вызывает Out.SetRotation(ConvertRotToQuat<QuatType>(Matrix.GetQ()))
31 Возвращает Out
```

<a id="sym-415541"></a>

## UE::Interchange::Private::FFbxConvert::ConvertMatrix

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 36 · function

```
MatrixType UE::Interchange::Private::FFbxConvert::ConvertMatrix(const FbxAMatrix & Matrix)
```

AST · строки 36–61

```
38 Объявляет — MatrixType UEMatrix;
40 Цикл — for (int i = 0; i < 4; ++i)
42   Объявляет — const FbxVector4 Row = Matrix.GetRow(i);
43   Если (i == 1)
45     Записывает в UEMatrix.M[i][0] значение -Row[0]
46     Записывает в UEMatrix.M[i][1] значение Row[1]
47     Записывает в UEMatrix.M[i][2] значение -Row[2]
48     Записывает в UEMatrix.M[i][3] значение -Row[3]
50   Иначе
52     Записывает в UEMatrix.M[i][0] значение Row[0]
53     Записывает в UEMatrix.M[i][1] значение -Row[1]
54     Записывает в UEMatrix.M[i][2] значение Row[2]
55     Записывает в UEMatrix.M[i][3] значение Row[3]
59 Вызывает VerifyFiniteMatrix<MatrixType>(UEMatrix)
60 Возвращает UEMatrix
```

<a id="sym-415542"></a>

## UE::Interchange::Private::FFbxConvert::ConvertMatrix

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 65 · function

```
FbxAMatrix UE::Interchange::Private::FFbxConvert::ConvertMatrix(const MatrixType & UEMatrix)
```

AST · строки 65–90

```
67 Объявляет — FbxAMatrix FbxMatrix;
69 Цикл — for (int i = 0; i < 4; ++i)
71   Объявляет — FbxVector4 Row;
72   Если (i == 1)
74     Записывает в Row[0] значение -UEMatrix.M[i][0]
75     Записывает в Row[1] значение UEMatrix.M[i][1]
76     Записывает в Row[2] значение -UEMatrix.M[i][2]
77     Записывает в Row[3] значение -UEMatrix.M[i][3]
79   Иначе
81     Записывает в Row[0] значение UEMatrix.M[i][0]
82     Записывает в Row[1] значение -UEMatrix.M[i][1]
83     Записывает в Row[2] значение UEMatrix.M[i][2]
84     Записывает в Row[3] значение UEMatrix.M[i][3]
86   Вызывает FbxMatrix.SetRow(i, Row)
89 Возвращает FbxMatrix
```

<a id="sym-415543"></a>

## UE::Interchange::Private::FFbxConvert::ConvertRotToQuat

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 94 · function

```
QuatType UE::Interchange::Private::FFbxConvert::ConvertRotToQuat(FbxQuaternion Quaternion)
```

AST · строки 94–103

```
96 Объявляет — QuatType UnrealQuat;
97 Записывает в UnrealQuat.X значение Quaternion[0]
98 Записывает в UnrealQuat.Y значение -Quaternion[1]
99 Записывает в UnrealQuat.Z значение Quaternion[2]
100 Записывает в UnrealQuat.W значение -Quaternion[3]
101 Вызывает VerifyFiniteQuat<QuatType>(UnrealQuat)
102 Возвращает UnrealQuat
```

<a id="sym-415544"></a>

## UE::Interchange::Private::FFbxConvert::ConvertEuler

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 107 · function

```
RotatorType UE::Interchange::Private::FFbxConvert::ConvertEuler(FbxDouble3 Euler)
```

AST · строки 107–110

```
109 Возвращает RotatorType::MakeFromEuler(VectorType(Euler[0], -Euler[1], Euler[2]))
```

<a id="sym-415545"></a>

## UE::Interchange::Private::FFbxConvert::ConvertScale

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 114 · function

```
VectorType UE::Interchange::Private::FFbxConvert::ConvertScale(FbxVector4 Vector)
```

AST · строки 114–122

```
116 Объявляет — VectorType Out;
117 Записывает в Out[0] значение Vector[0]
118 Записывает в Out[1] значение Vector[1]
119 Записывает в Out[2] значение Vector[2]
120 Вызывает VerifyFiniteVector<VectorType>(Out)
121 Возвращает Out
```

<a id="sym-415546"></a>

## UE::Interchange::Private::FFbxConvert::ConvertRotation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 126 · function

```
RotatorType UE::Interchange::Private::FFbxConvert::ConvertRotation(FbxQuaternion Quaternion)
```

AST · строки 126–130

```
128 Объявляет — RotatorType Out(ConvertRotToQuat<QuatType>(Quaternion));
129 Возвращает Out
```

<a id="sym-415547"></a>

## UE::Interchange::Private::FFbxConvert::ConvertPos

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 134 · function

```
VectorType UE::Interchange::Private::FFbxConvert::ConvertPos(const FbxVector4 & Vector)
```

AST · строки 134–139

```
136 Объявляет — VectorType Pos(Vector[0], -Vector[1], Vector[2]);
137 Вызывает VerifyFiniteVector<VectorType>(Pos)
138 Возвращает Pos
```

<a id="sym-415548"></a>

## UE::Interchange::Private::FFbxConvert::ConvertDir

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 143 · function

```
VectorType UE::Interchange::Private::FFbxConvert::ConvertDir(const FbxVector4 & Vector)
```

AST · строки 143–148

```
145 Объявляет — VectorType Dir(Vector[0], -Vector[1], Vector[2]);
146 Вызывает VerifyFiniteVector<VectorType>(Dir)
147 Возвращает Dir
```

<a id="sym-415549"></a>

## UE::Interchange::Private::FFbxConvert::ConvertColor

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 150 · prototype

```
FLinearColor UE::Interchange::Private::FFbxConvert::ConvertColor(const FbxDouble3 & Color)
```

[Разбор связанной реализации](symbols-0416.md#sym-415538)

<a id="sym-415550"></a>

## UE::Interchange::Private::FFbxConvert::AdjustCameraTransform

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 152 · prototype

```
FTransform UE::Interchange::Private::FFbxConvert::AdjustCameraTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0416.md#sym-415536)

<a id="sym-415551"></a>

## UE::Interchange::Private::FFbxConvert::AdjustLightTransform

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 153 · prototype

```
FTransform UE::Interchange::Private::FFbxConvert::AdjustLightTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0416.md#sym-415537)

<a id="sym-415552"></a>

## UE::Interchange::Private::FFbxConvert::ConvertScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 165 · prototype

```
void UE::Interchange::Private::FFbxConvert::ConvertScene(FbxScene * SDKScene,const bool bConvertScene,const bool bForceFrontXAxis,const bool bConvertSceneUnit,FString & FileSystemDirection,FString & FileUnitSystem,FbxAMatrix & AxisConversionInverseMatrix,FbxAMatrix & JointOrientationMatrix)
```

[Разбор связанной реализации](symbols-0416.md#sym-415535)

Комментарий исходника

```
Convert a fbx scene
```

<a id="sym-415553"></a>

## UE::Interchange::Private::FFbxConvert::MakeString

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 180 · prototype

```
FString UE::Interchange::Private::FFbxConvert::MakeString(const ANSICHAR * Name)
```

[Разбор связанной реализации](symbols-0416.md#sym-415539)

Комментарий исходника

```
Convert UTF8 char to a FString using ANSI_TO_TCHAR macro
```

<a id="sym-415554"></a>

## UE::Interchange::Private::FFbxConvert::VerifyFiniteScalar

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 188 · function

```
void UE::Interchange::Private::FFbxConvert::VerifyFiniteScalar(ScalarType & Value)
```

AST · строки 188–194

```
190 Если (!FMath::IsFinite(Value))
192   Записывает в Value значение 0.0f
```

<a id="sym-415555"></a>

## UE::Interchange::Private::FFbxConvert::VerifyFiniteVector

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 197 · function

```
void UE::Interchange::Private::FFbxConvert::VerifyFiniteVector(VectorType & Value)
```

AST · строки 197–203

```
199 Если (Value.ContainsNaN())
201   Вызывает Value.Set(0.0, 0.0, 0.0)
```

<a id="sym-415556"></a>

## UE::Interchange::Private::FFbxConvert::VerifyFiniteQuat

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 206 · function

```
void UE::Interchange::Private::FFbxConvert::VerifyFiniteQuat(QuatType & Value)
```

AST · строки 206–212

```
208 Если (Value.ContainsNaN())
210   Записывает в Value значение QuatType::Identity
```

<a id="sym-415557"></a>

## UE::Interchange::Private::FFbxConvert::VerifyFiniteMatrix

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxConvert.h, строка 215 · function

```
void UE::Interchange::Private::FFbxConvert::VerifyFiniteMatrix(MatrixType & Value)
```

AST · строки 215–221

```
217 Если (Value.ContainsNaN())
219   Вызывает Value.SetIdentity()
```

<a id="sym-415558"></a>

## UE::Interchange::Private::FFbxHelper::GetMeshName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 21 · function

```
FString UE::Interchange::Private::FFbxHelper::GetMeshName(FbxGeometryBase * Mesh) const
```

AST · строки 21–39

```
23 Если (!Mesh)
25   Возвращает {}
28 Объявляет — FString DefaultPrefix;
29 Если (Mesh->GetAttributeType() == FbxNodeAttribute::eMesh)
31   Записывает в DefaultPrefix значение TEXT("Mesh")
33 Иначе
33   Если (Mesh->GetAttributeType() == FbxNodeAttribute::eShape)
35     Записывает в DefaultPrefix значение TEXT("Shape")
38 Возвращает GetNodeAttributeName(Mesh, DefaultPrefix)
```

<a id="sym-415559"></a>

## UE::Interchange::Private::FFbxHelper::GetMeshUniqueID

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 41 · function

```
FString UE::Interchange::Private::FFbxHelper::GetMeshUniqueID(FbxGeometryBase * Mesh) const
```

AST · строки 41–59

```
43 Если (!Mesh)
45   Возвращает {}
48 Объявляет — FString MeshUniqueID;
49 Если (Mesh->GetAttributeType() == FbxNodeAttribute::eMesh)
51   Записывает в MeshUniqueID значение TEXT("Mesh")
53 Иначе
53   Если (Mesh->GetAttributeType() == FbxNodeAttribute::eShape)
55     Записывает в MeshUniqueID значение TEXT("Shape")
58 Возвращает GetNodeAttributeUniqueID(Mesh, MeshUniqueID)
```

<a id="sym-415560"></a>

## UE::Interchange::Private::FFbxHelper::GetNodeAttributeName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 61 · function

```
FString UE::Interchange::Private::FFbxHelper::GetNodeAttributeName(FbxNodeAttribute * NodeAttribute,const FStringView DefaultNamePrefix) const
```

AST · строки 61–77

```
63 Объявляет — FString NodeAttributeName = FFbxHelper::GetFbxObjectName(NodeAttribute);
64 Если (NodeAttributeName.IsEmpty())
66   Если (NodeAttribute->GetNodeCount() > 0)
68     Записывает в NodeAttributeName значение FString(DefaultNamePrefix) + TEXT("_") + FFbxHelper::GetFbxObjectName(NodeAttribute->GetNode(0))
70   Иначе
72     Объявляет — uint64 UniqueFbxObjectID = NodeAttribute->GetUniqueID();
73     Обновляет NodeAttributeName операцией += с GetUniqueIDString(UniqueFbxObjectID)
76 Возвращает NodeAttributeName
```

<a id="sym-415561"></a>

## UE::Interchange::Private::FFbxHelper::GetNodeAttributeUniqueID

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 79 · function

```
FString UE::Interchange::Private::FFbxHelper::GetNodeAttributeUniqueID(FbxNodeAttribute * NodeAttribute,const FStringView Prefix) const
```

AST · строки 79–104

```
81 Если (!NodeAttribute)
83   Возвращает {}
86 Объявляет — FString NodeAttributeUniqueID = FString(TEXT("\\")) + Prefix + TEXT("\\");
87 Объявляет — FString NodeAttributeName = FFbxHelper::GetFbxObjectName(NodeAttribute);
89 Если (NodeAttributeName.IsEmpty())
91   Если (NodeAttribute->GetNodeCount() > 0)
93     Записывает в NodeAttributeName значение FFbxHelper::GetFbxNodeHierarchyName(NodeAttribute->GetNode(0))
95   Иначе
97     Записывает в NodeAttributeName значение GetNodeAttributeName(NodeAttribute, Prefix)
101 Обновляет NodeAttributeUniqueID операцией += с NodeAttributeName
103 Возвращает NodeAttributeUniqueID
```

<a id="sym-415562"></a>

## UE::Interchange::Private::FFbxHelper::GetFbxPropertyName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 106 · function

```
FString UE::Interchange::Private::FFbxHelper::GetFbxPropertyName(const FbxProperty & Property) const
```

AST · строки 106–112

```
108 Объявляет — FString PropertyName = FFbxConvert::MakeString(Property.GetName());
109 Вызывает UE::Interchange::SanitizeName(PropertyName)
111 Возвращает PropertyName
```

<a id="sym-415563"></a>

## UE::Interchange::Private::FFbxHelper::GetFbxObjectName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 114 · function

```
FString UE::Interchange::Private::FFbxHelper::GetFbxObjectName(const FbxObject * Object,bool bIsJoint) const
```

AST · строки 114–128

```
116 Если (!Object)
118   Возвращает FString()
121 Объявляет — FString ObjName = FFbxConvert::MakeString(Object->GetName());
123 Вызывает ManageNamespace(ObjName)
125 Вызывает UE::Interchange::SanitizeName(ObjName, bIsJoint)
127 Возвращает ObjName
```

<a id="sym-415564"></a>

## UE::Interchange::Private::FFbxHelper::GetFbxNodeHierarchyName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 130 · function

```
FString UE::Interchange::Private::FFbxHelper::GetFbxNodeHierarchyName(const FbxNode * Node) const
```

AST · строки 130–159

```
132 Если (!Node)
134   Возвращает FString()
136 Объявляет — TArray<FString> UniqueIDTokens;
137 Объявляет — const FbxNode* ParentNode = Node;
138 Цикл с условием — while (ParentNode)
143   Объявляет — FString ParentNodeName = FFbxConvert::MakeString(ParentNode->GetName());
144   Вызывает UE::Interchange::SanitizeName(ParentNodeName)
146   Вызывает UniqueIDTokens.Add(ParentNodeName)
147   Записывает в ParentNode значение ParentNode->GetParent()
149 Объявляет — FString UniqueID;
150 Цикл — for (int32 TokenIndex = UniqueIDTokens.Num() - 1; TokenIndex >= 0; TokenIndex--)
152   Обновляет UniqueID операцией += с UniqueIDTokens[TokenIndex]
153   Если (TokenIndex > 0)
155     Обновляет UniqueID операцией += с TEXT(".")
158 Возвращает UniqueID
```

<a id="sym-415565"></a>

## UE::Interchange::Private::FFbxHelper::ManageNamespace

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 161 · function

```
void UE::Interchange::Private::FFbxHelper::ManageNamespace(FString & ObjectName) const
```

AST · строки 161–180

```
163 Если (bKeepFbxNamespace)
165   Если (ObjectName.Contains(TEXT(":")))
167     Вызывает ObjectName.ReplaceInline(TEXT(":"), TEXT("_"))
170 Иначе
173   Объявляет — int32 LastNamespaceTokenIndex = INDEX_NONE;
174   Если (ObjectName.FindLastChar(TEXT(':'), LastNamespaceTokenIndex))
177     Вызывает ObjectName.RightChopInline(LastNamespaceTokenIndex + 1, EAllowShrinking::Yes)
```

<a id="sym-415566"></a>

## UE::Interchange::Private::FFbxHelper::ManageNamespaceAndRenameObject

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 182 · function

```
void UE::Interchange::Private::FFbxHelper::ManageNamespaceAndRenameObject(FString & ObjectName,FbxObject * Object) const
```

AST · строки 182–203

```
184 Если (bKeepFbxNamespace)
186   Если (ObjectName.Contains(TEXT(":")))
188     Вызывает ObjectName.ReplaceInline(TEXT(":"), TEXT("_"))
189     Вызывает Object->SetName(TCHAR_TO_UTF8(*ObjectName))
192 Иначе
195   Объявляет — int32 LastNamespaceTokenIndex = INDEX_NONE;
196   Если (ObjectName.FindLastChar(TEXT(':'), LastNamespaceTokenIndex))
199     Вызывает ObjectName.RightChopInline(LastNamespaceTokenIndex + 1, EAllowShrinking::Yes)
200     Вызывает Object->SetName(TCHAR_TO_UTF8(*ObjectName))
```

<a id="sym-415567"></a>

## UE::Interchange::Private::FFbxHelper::GetUniqueIDString

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 205 · function

```
FString UE::Interchange::Private::FFbxHelper::GetUniqueIDString(const uint64 UniqueID) const
```

AST · строки 205–210

```
207 Объявляет — FStringFormatNamedArguments FormatArguments;
208 Вызывает FormatArguments.Add(TEXT("UniqueID"), UniqueID)
209 Возвращает FString::Format(TEXT("{UniqueID}"), FormatArguments)
```

<a id="sym-415568"></a>

## UE::Interchange::Private::ProcessCustomAttribute

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 212 · function

```
void UE::Interchange::Private::ProcessCustomAttribute(FFbxParser & Parser,UInterchangeBaseNode * UnrealNode,FbxProperty Property,const TOptional<FString> & PayloadKey)
```

AST · строки 212–328

```
214 Объявляет — FString PropertyName = Parser.GetFbxHelper()->GetFbxPropertyName(Property);
216 Выбор ветви — switch (Property.GetPropertyDataType().GetType())
218   Ветка EFbxType::eFbxBool
220     Объявляет — bool PropertyValue = Property.Get<bool>();
221     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
223     Выходит из ближайшего цикла или switch — break;
224   Ветка EFbxType::eFbxChar
226     Объявляет — int8 PropertyValue = Property.Get<int8>();
227     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
229     Выходит из ближайшего цикла или switch — break;
230   Ветка EFbxType::eFbxUChar
232     Объявляет — uint8 PropertyValue = Property.Get<uint8>();
233     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
235     Выходит из ближайшего цикла или switch — break;
236   Ветка EFbxType::eFbxShort
238     Объявляет — int16 PropertyValue = Property.Get<int16>();
239     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
241     Выходит из ближайшего цикла или switch — break;
242   Ветка EFbxType::eFbxUShort
244     Объявляет — uint16 PropertyValue = Property.Get<uint16>();
245     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
247     Выходит из ближайшего цикла или switch — break;
248   Ветка EFbxType::eFbxInt
250     Объявляет — int32 PropertyValue = Property.Get<int32>();
251     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
253     Выходит из ближайшего цикла или switch — break;
254   Ветка EFbxType::eFbxUInt
256     Объявляет — uint32 PropertyValue = Property.Get<uint32>();
257     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
259     Выходит из ближайшего цикла или switch — break;
260   Ветка EFbxType::eFbxLongLong
262     Объявляет — int64 PropertyValue = Property.Get<int64>();
263     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
265     Выходит из ближайшего цикла или switch — break;
266   Ветка EFbxType::eFbxULongLong
268     Объявляет — uint64 PropertyValue = Property.Get<uint64>();
269     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
271     Выходит из ближайшего цикла или switch — break;
272   Ветка EFbxType::eFbxHalfFloat
274     Объявляет — FbxHalfFloat HalfFloat = Property.Get<FbxHalfFloat>();
275     Объявляет — FFloat16 PropertyValue = FFloat16(HalfFloat.value());
276     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
278     Выходит из ближайшего цикла или switch — break;
279   Ветка EFbxType::eFbxFloat
281     Объявляет — float PropertyValue = Property.Get<float>();
282     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
284     Выходит из ближайшего цикла или switch — break;
285   Ветка EFbxType::eFbxDouble
287     Объявляет — double PropertyValue = Property.Get<double>();
288     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
290     Выходит из ближайшего цикла или switch — break;
291   Ветка EFbxType::eFbxDouble2
293     Объявляет — FbxDouble2 Vec = Property.Get<FbxDouble2>();
294     Объявляет — FVector2D PropertyValue = FVector2D(Vec[0], Vec[1]);
295     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
297     Выходит из ближайшего цикла или switch — break;
298   Ветка EFbxType::eFbxDouble3
300     Объявляет — FbxDouble3 Vec = Property.Get<FbxDouble3>();
301     Объявляет — FVector3d PropertyValue = FVector3d(Vec[0], Vec[1], Vec[2]);
302     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
304     Выходит из ближайшего цикла или switch — break;
305   Ветка EFbxType::eFbxDouble4
307     Объявляет — FbxDouble4 Vec = Property.Get<FbxDouble4>();
308     Объявляет — FVector4d PropertyValue = FVector4d(Vec[0], Vec[1], Vec[2], Vec[3]);
309     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
311     Выходит из ближайшего цикла или switch — break;
312   Ветка EFbxType::eFbxEnum
315     Объявляет — FbxEnum EnumValue = Property.Get<FbxEnum>();
316     Объявляет — uint8 PropertyValue = static_cast<uint8>(EnumValue);
317     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
319     Выходит из ближайшего цикла или switch — break;
320   Ветка EFbxType::eFbxString
322     Объявляет — FbxString StringValue = Property.Get<FbxString>();
323     Объявляет — FString PropertyValue = FFbxConvert::MakeString(StringValue.Buffer());
324     Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UnrealNode, PropertyName, PropertyValue, PayloadKey)
326     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-415569"></a>

## UE::Interchange::Private::ProcessCustomAttributes

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.cpp, строка 330 · function

```
void UE::Interchange::Private::ProcessCustomAttributes(FFbxParser & Parser,FbxObject * Object,UInterchangeBaseNode * UnrealNode)
```

AST · строки 330–346

```
332 Объявляет — FbxProperty Property = Object->GetFirstProperty();
335 Цикл с условием — while (Property.IsValid())
337   Объявляет — EFbxType PropertyType = Property.GetPropertyDataType().GetType();
338   Если (Property.GetFlag(FbxPropertyFlags::eUserDefined))
340     Вызывает ProcessCustomAttribute(Parser, UnrealNode, Property)
344   Записывает в Property значение Object->GetNextProperty(Property)
```

<a id="sym-415570"></a>

## UE::Interchange::Private::FPayloadContextBase::~FPayloadContextBase

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 24 · prototype

```
UE::Interchange::Private::FPayloadContextBase::~FPayloadContextBase()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-415571"></a>

## UE::Interchange::Private::FPayloadContextBase::GetPayloadType

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 25 · function

```
FString UE::Interchange::Private::FPayloadContextBase::GetPayloadType() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает FString()
```

<a id="sym-415572"></a>

## UE::Interchange::Private::FPayloadContextBase::FetchPayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 26 · function

```
bool UE::Interchange::Private::FPayloadContextBase::FetchPayloadToFile(FFbxParser & Parser,const FString & PayloadFilepath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-415573"></a>

## UE::Interchange::Private::FPayloadContextBase::FetchMeshPayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 27 · function

```
bool UE::Interchange::Private::FPayloadContextBase::FetchMeshPayloadToFile(FFbxParser & Parser,const FTransform & MeshGlobalTransform,const FString & PayloadFilepath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-415574"></a>

## UE::Interchange::Private::FPayloadContextBase::FetchMeshPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 29 · function

```
bool UE::Interchange::Private::FPayloadContextBase::FetchMeshPayload(FFbxParser & Parser,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-415575"></a>

## UE::Interchange::Private::FPayloadContextBase::FetchAnimationBakeTransformPayloadForTime

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 31 · function

```
bool UE::Interchange::Private::FPayloadContextBase::FetchAnimationBakeTransformPayloadForTime(FFbxParser & Parser,const FbxTime Currenttime,FTransform & Out)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-415576"></a>

## UE::Interchange::Private::FPayloadContextBase::GetAnimStack

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 33 · function

```
FbxAnimStack * UE::Interchange::Private::FPayloadContextBase::GetAnimStack()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–33

```
33 Возвращает nullptr
```

<a id="sym-415577"></a>

## UE::Interchange::Private::FFbxHelper::FFbxHelper

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 39 · function

```
UE::Interchange::Private::FFbxHelper::FFbxHelper(bool bInKeepFbxNamespace)
```

AST · строки 39–42

```
40 Инициализирует — : bKeepFbxNamespace(bInKeepFbxNamespace)
41 Пустое тело функции.
```

<a id="sym-415578"></a>

## UE::Interchange::Private::FFbxHelper::Reset

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 44 · function

```
void UE::Interchange::Private::FFbxHelper::Reset()
```

Передаёт управление MaterialNameClashMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает MaterialNameClashMap.Reset()
```

<a id="sym-415579"></a>

## UE::Interchange::Private::FFbxHelper::GetMeshName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 45 · prototype

```
FString UE::Interchange::Private::FFbxHelper::GetMeshName(FbxGeometryBase * Mesh) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415558)

<a id="sym-415580"></a>

## UE::Interchange::Private::FFbxHelper::GetMeshUniqueID

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 46 · prototype

```
FString UE::Interchange::Private::FFbxHelper::GetMeshUniqueID(FbxGeometryBase * Mesh) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415559)

<a id="sym-415581"></a>

## UE::Interchange::Private::FFbxHelper::GetNodeAttributeName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 48 · prototype

```
FString UE::Interchange::Private::FFbxHelper::GetNodeAttributeName(FbxNodeAttribute * NodeAttribute,const FStringView DefaultNamePrefix) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415560)

<a id="sym-415582"></a>

## UE::Interchange::Private::FFbxHelper::GetNodeAttributeUniqueID

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 49 · prototype

```
FString UE::Interchange::Private::FFbxHelper::GetNodeAttributeUniqueID(FbxNodeAttribute * NodeAttribute,const FStringView Prefix) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415561)

<a id="sym-415583"></a>

## UE::Interchange::Private::FFbxHelper::GetFbxPropertyName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 54 · prototype

```
FString UE::Interchange::Private::FFbxHelper::GetFbxPropertyName(const FbxProperty & Property) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415562)

Комментарий исходника

```
Return the name of an FbxProperty, return empty string if the property is null.
```

<a id="sym-415584"></a>

## UE::Interchange::Private::FFbxHelper::GetFbxObjectName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 59 · prototype

```
FString UE::Interchange::Private::FFbxHelper::GetFbxObjectName(const FbxObject * Object,bool bIsJoint=false) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415563)

Комментарий исходника

```
Return the name of an FbxObject, return empty string if the object is null.
```

<a id="sym-415585"></a>

## UE::Interchange::Private::FFbxHelper::GetFbxNodeHierarchyName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 66 · prototype

```
FString UE::Interchange::Private::FFbxHelper::GetFbxNodeHierarchyName(const FbxNode * Node) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415564)

Комментарий исходника

```
Return a string with the name of all the parent in the hierarchy separate by a dot( . ) from the fbx root node to the specified node.
This is a way to have a valid unique ID for a fbx node that will be the same if the fbx change when we re-import.
Using the fbx sdk int32 uniqueID is not valid anymore if the fbx is re-exported.
```

<a id="sym-415586"></a>

## UE::Interchange::Private::FFbxHelper::ManageNamespace

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 68 · prototype

```
void UE::Interchange::Private::FFbxHelper::ManageNamespace(FString & ObjectName) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415565)

<a id="sym-415587"></a>

## UE::Interchange::Private::FFbxHelper::ManageNamespaceAndRenameObject

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 69 · prototype

```
void UE::Interchange::Private::FFbxHelper::ManageNamespaceAndRenameObject(FString & ObjectName,FbxObject * Object) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415566)

<a id="sym-415588"></a>

## UE::Interchange::Private::FFbxHelper::GetUniqueIDString

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 71 · prototype

```
FString UE::Interchange::Private::FFbxHelper::GetUniqueIDString(const uint64 UniqueID) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415567)

<a id="sym-415589"></a>

## UE::Interchange::Private::ProcessCustomAttribute

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 78 · prototype

```
void UE::Interchange::Private::ProcessCustomAttribute(FFbxParser & Parser,UInterchangeBaseNode * UnrealNode,FbxProperty Property,const TOptional<FString> & PayloadKey=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0416.md#sym-415568)

<a id="sym-415590"></a>

## UE::Interchange::Private::ProcessCustomAttributes

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxHelper.h, строка 81 · prototype

```
void UE::Interchange::Private::ProcessCustomAttributes(FFbxParser & Parser,FbxObject * Object,UInterchangeBaseNode * UnrealNode)
```

[Разбор связанной реализации](symbols-0416.md#sym-415569)

Комментарий исходника

```
Without AnimationProcessing
```

<a id="sym-415591"></a>

## UE::Interchange::Private::FFbxLight::CreateLightNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxLight.cpp, строка 21 · function

```
UInterchangeBaseLightNode * UE::Interchange::Private::FFbxLight::CreateLightNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeUid,const FString & NodeName,const FbxLight & LightAttribute)
```

AST · строки 21–86

```
23 Объявляет — UClass* LightClass;
25 Выбор ветви — switch(LightAttribute.LightType.Get())
27   Ветка FbxLight::ePoint
28   Ветка FbxLight::eVolume
29     Записывает в LightClass значение UInterchangePointLightNode::StaticClass()
30     Выходит из ближайшего цикла или switch — break;
31   Ветка FbxLight::eDirectional
32     Записывает в LightClass значение UInterchangeDirectionalLightNode::StaticClass()
33     Выходит из ближайшего цикла или switch — break;
34   Ветка FbxLight::eSpot
35     Записывает в LightClass значение UInterchangeSpotLightNode::StaticClass()
36     Выходит из ближайшего цикла или switch — break;
37   Ветка FbxLight::eArea
38     Записывает в LightClass значение UInterchangeRectLightNode::StaticClass()
39     Выходит из ближайшего цикла или switch — break;
40   Ветка default
41     Записывает в LightClass значение UInterchangePointLightNode::StaticClass()
42     Выходит из ближайшего цикла или switch — break;
45 Объявляет — UInterchangeBaseLightNode* BaseLightNode = NewObject<UInterchangeBaseLightNode>(&NodeContainer, LightClass, NAME_None);
46 Если (!ensure(BaseLightNode))
48   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
49   Записывает в Message->Text значение LOCTEXT("CannotAllocateNode", "Cannot allocate a node when importing FBX.")
50   Возвращает nullptr
52 Вызывает NodeContainer.SetupNode(BaseLightNode, NodeUid, NodeName, EInterchangeNodeContainerType::TranslatedAsset)
54 Объявляет — const FbxDouble3 LightColor = LightAttribute.Color.Get();
55 Объявляет — const FColor UnrealLightColor(uint8(255.0 * LightColor[0]), uint8(255.0 * LightColor[1]), uint8(255.0 * LightColor[2]));
56 Вызывает BaseLightNode->SetCustomLightColor(UnrealLightColor)
58 Объявляет — const FbxDouble Intensity = LightAttribute.Intensity.Get();
59 Вызывает BaseLightNode->SetCustomIntensity((float)Intensity)
61 Если (UInterchangeLightNode* InterchangeLightNode = Cast<UInterchangeLightNode>(BaseLightNode))
63   Вызывает InterchangeLightNode->SetCustomAttenuationRadius(LightAttribute.DecayStart.Get())
64   Объявляет — const FbxLight::EDecayType Decay = LightAttribute.DecayType.Get();
65   Если (Decay == FbxLight::EDecayType::eNone)
67     Вызывает InterchangeLightNode->SetCustomAttenuationRadius(FBXSDK_FLOAT_MAX)
72 Выбор ветви — switch (LightAttribute.LightType.Get())
74   Ветка FbxLight::eSpot
75     Если (UInterchangeSpotLightNode* SpotLightNode = Cast<UInterchangeSpotLightNode>(BaseLightNode))
77       Вызывает SpotLightNode->SetCustomInnerConeAngle(LightAttribute.InnerAngle.Get())
78       Вызывает SpotLightNode->SetCustomOuterConeAngle(LightAttribute.OuterAngle.Get())
80     Выходит из ближайшего цикла или switch — break;
81   Ветка default
82     Выходит из ближайшего цикла или switch — break;
85 Возвращает BaseLightNode
```

<a id="sym-415592"></a>

## UE::Interchange::Private::FFbxLight::AddLightsRecursively

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxLight.cpp, строка 88 · function

```
void UE::Interchange::Private::FFbxLight::AddLightsRecursively(FbxNode * Node,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 88–115

```
90 Объявляет — int32 AttributeCount = Node->GetNodeAttributeCount();
91 Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeCount; ++AttributeIndex)
93   Объявляет — FbxNodeAttribute* NodeAttribute = Node->GetNodeAttributeByIndex(AttributeIndex);
95   Если (NodeAttribute && NodeAttribute->GetAttributeType() == FbxNodeAttribute::eLight)
97     Объявляет — FString NodeName = Parser.GetFbxHelper()->GetNodeAttributeName(NodeAttribute, UInterchangeBaseLightNode::StaticAssetTypeName());
98     Объявляет — FString NodeUid = Parser.GetFbxHelper()->GetNodeAttributeUniqueID(NodeAttribute, UInterchangeBaseLightNode::StaticAssetTypeName());
100     Объявляет — const UInterchangeBaseLightNode* LightNode = Cast<const UInterchangeBaseLightNode>(NodeContainer.GetNode(NodeUid));
102     Если (!LightNode)
104       Вызывает CreateLightNode(NodeContainer, NodeUid, NodeName, static_cast<FbxLight&>(*NodeAttribute))
109 Объявляет — const int32 ChildCount = Node->GetChildCount();
110 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildCount; ++ChildIndex)
112   Объявляет — FbxNode* ChildNode = Node->GetChild(ChildIndex);
113   Вызывает AddLightsRecursively(ChildNode, NodeContainer)
```

<a id="sym-415593"></a>

## UE::Interchange::Private::FFbxLight::AddAllLights

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxLight.cpp, строка 117 · function

```
void UE::Interchange::Private::FFbxLight::AddAllLights(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 117–120

```
119 Вызывает AddLightsRecursively(SDKScene->GetRootNode(), NodeContainer)
```

<a id="sym-415594"></a>

## UE::Interchange::Private::FFbxLight::FFbxLight

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxLight.h, строка 21 · function

```
UE::Interchange::Private::FFbxLight::FFbxLight(FFbxParser & InParser)
```

AST · строки 21–23

```
22 Инициализирует — : Parser(InParser)
23 Пустое тело функции.
```

<a id="sym-415595"></a>

## UE::Interchange::Private::FFbxLight::AddAllLights

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxLight.h, строка 30 · prototype

```
void UE::Interchange::Private::FFbxLight::AddAllLights(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415593)

Комментарий исходника

```
Create a UInterchangeBaseLightNode and add it to the NodeContainer for all FbxNodeAttributes of type eLight the fbx file contains.

@note - Any node that already exist in the NodeContainer will not be created or modified.
```

<a id="sym-415596"></a>

## UE::Interchange::Private::FFbxLight::CreateLightNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxLight.h, строка 33 · prototype

```
UInterchangeBaseLightNode * UE::Interchange::Private::FFbxLight::CreateLightNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeUID,const FString & NodeName,const FbxLight & LightAttribute)
```

[Разбор связанной реализации](symbols-0416.md#sym-415591)

<a id="sym-415597"></a>

## UE::Interchange::Private::FFbxLight::AddLightsRecursively

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxLight.h, строка 34 · prototype

```
void UE::Interchange::Private::FFbxLight::AddLightsRecursively(FbxNode * Node,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415592)

<a id="sym-415598"></a>

## UE::Interchange::Private::FindTextureFilePath

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 28 · function

```
FString UE::Interchange::Private::FindTextureFilePath(const FFbxParser & Parser,FbxFileTexture & FbxTexture)
```

AST · строки 28–64

```
31 Объявляет — FString AbsoluteTextureFilepath = UTF8_TO_TCHAR(FbxTexture.GetFileName());
32 Вызывает FPaths::NormalizeFilename(AbsoluteTextureFilepath)
33 Если (FPaths::FileExists(AbsoluteTextureFilepath))
35   Возвращает AbsoluteTextureFilepath
38 Объявляет — FString FileBasePath = FPaths::GetPath(Parser.GetSourceFilename());
40 Объявляет — FString RelativeToFileBasePath = FileBasePath / FPaths::GetCleanFilename(AbsoluteTextureFilepath);
41 Вызывает FPaths::NormalizeFilename(RelativeToFileBasePath)
42 Если (FPaths::FileExists(RelativeToFileBasePath))
44   Возвращает RelativeToFileBasePath
48 Объявляет — FString RelativeToFBXTextureFilepath = FileBasePath / UTF8_TO_TCHAR(FbxTexture.GetRelativeFileName());
49 Вызывает FPaths::NormalizeFilename(RelativeToFBXTextureFilepath)
50 Если (FPaths::FileExists(RelativeToFBXTextureFilepath))
52   Возвращает RelativeToFBXTextureFilepath
56 Объявляет — FString AbosluteAsRelativeToFBXTextureFilepath = FileBasePath / UTF8_TO_TCHAR(FbxTexture.GetFileName());
57 Вызывает FPaths::NormalizeFilename(AbosluteAsRelativeToFBXTextureFilepath)
58 Если (FPaths::FileExists(AbosluteAsRelativeToFBXTextureFilepath))
60   Возвращает AbosluteAsRelativeToFBXTextureFilepath
63 Возвращает FString()
```

<a id="sym-415599"></a>

## UE::Interchange::Private::FFbxMaterial::CreateMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 66 · function

```
UInterchangeMaterialInstanceNode * UE::Interchange::Private::FFbxMaterial::CreateMaterialInstanceNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeUID,const FString & NodeName)
```

AST · строки 66–72

```
68 Объявляет — UInterchangeMaterialInstanceNode* MaterialInstanceNode = NewObject<UInterchangeMaterialInstanceNode>(&NodeContainer);
69 Вызывает NodeContainer.SetupNode(MaterialInstanceNode, NodeUID, NodeName, EInterchangeNodeContainerType::TranslatedAsset)
71 Возвращает MaterialInstanceNode
```

<a id="sym-415600"></a>

## UE::Interchange::Private::FFbxMaterial::CreateTexture2DNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 74 · function

```
const UInterchangeTexture2DNode * UE::Interchange::Private::FFbxMaterial::CreateTexture2DNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & TextureFilePath)
```

AST · строки 74–103

```
76 Если (TextureFilePath.IsEmpty())
78   Возвращает nullptr
80 Объявляет — FString NormalizeFilePath = TextureFilePath;
81 Вызывает FPaths::NormalizeFilename(NormalizeFilePath)
82 Если (!FPaths::FileExists(NormalizeFilePath))
84   Возвращает nullptr
87 Объявляет — FString TextureName;
88 Объявляет — FString TextureNodeUid;
90 Вызывает ensure(UInterchangeTextureNode::ExtractNodeUidAndNameFromFilePath(NormalizeFilePath, TextureNodeUid, TextureName))
92 Если (const UInterchangeTexture2DNode* TextureNode = Cast<const UInterchangeTexture2DNode>(NodeContainer.GetNode(TextureNodeUid)))
94   Возвращает TextureNode
97 Объявляет — UInterchangeTexture2DNode* NewTextureNode = UInterchangeTexture2DNode::Create(&NodeContainer, TextureNodeUid, TextureName);
100 Вызывает NewTextureNode->SetPayLoadKey(NormalizeFilePath)
102 Возвращает NewTextureNode
```

<a id="sym-415601"></a>

## UE::Interchange::Private::FFbxMaterial::CreateTexture2DNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 105 · function

```
const UInterchangeTexture2DNode * UE::Interchange::Private::FFbxMaterial::CreateTexture2DNode(FbxFileTexture * FbxTexture,UInterchangeBaseNodeContainer & NodeContainer,UInterchangeMaterialInstanceNode * MaterialInstanceNode)
```

AST · строки 105–129

```
107 Если (!FbxTexture)
109   Возвращает nullptr
112 Объявляет — const FString TextureFilename = FindTextureFilePath(Parser, *FbxTexture);
115 Если (TextureFilename.IsEmpty() || !FPaths::FileExists(TextureFilename))
117   Если (!GIsAutomationTesting)
119     Объявляет — UInterchangeResultTextureDisplay_TextureFileDoNotExist* Message = Parser.AddMessage<UInterchangeResultTextureDisplay_TextureFileDoNotExist>();
120     Записывает в Message->TextureName значение TextureFilename
121     Записывает в Message->MaterialName значение MaterialInstanceNode->GetDisplayLabel()
124   Возвращает nullptr
127 Объявляет — const UInterchangeTexture2DNode* TextureNode = CreateTexture2DNode(NodeContainer, TextureFilename);
128 Возвращает TextureNode
```

<a id="sym-415602"></a>

## UE::Interchange::Private::FFbxMaterial::ConvertValuePropertyToMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 131 · function

```
void UE::Interchange::Private::FFbxMaterial::ConvertValuePropertyToMaterialInstanceNode(UInterchangeMaterialInstanceNode * MaterialInstanceNode,FbxProperty & Property,float Factor,FName InputName,const TVariant<FLinearColor,float> & DefaultValue,bool bInverse)
```

AST · строки 131–159

```
133 Объявляет — using namespace Materials::Standard::Nodes;
135 Объявляет — const FString InputAttributeKey = InputName.ToString();
137 Объявляет — const EFbxType DataType = Property.GetPropertyDataType().GetType();
138 Если (DataType == eFbxDouble || DataType == eFbxFloat || DataType == eFbxInt)
140   Объявляет — const float PropertyValue = Property.Get<float>() * Factor;
141   Вызывает MaterialInstanceNode->AddScalarParameterValue(InputAttributeKey, bInverse ? 1.f - PropertyValue : PropertyValue)
143 Иначе
143   Если (DataType == eFbxDouble3 || DataType == eFbxDouble4)
145     Объявляет — FbxDouble3 Color = DataType == eFbxDouble3 ? Property.Get<FbxDouble3>() : Property.Get<FbxDouble4>();
146     Объявляет — FVector3f FbxValue = FVector3f(Color[0], Color[1], Color[2]) * Factor;
147     Объявляет — FLinearColor PropertyValue = bInverse ? FVector3f::OneVector - FbxValue : FbxValue;
149     Если (DefaultValue.IsType<FLinearColor>())
151       Вызывает MaterialInstanceNode->AddVectorParameterValue(InputAttributeKey, PropertyValue)
153     Иначе
153       Если (DefaultValue.IsType<float>())
156         Вызывает MaterialInstanceNode->AddScalarParameterValue(InputAttributeKey, PropertyValue.R)
```

<a id="sym-415603"></a>

## UE::Interchange::Private::FFbxMaterial::ConvertTexturePropertyToMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 161 · function

```
const UInterchangeTexture2DNode * UE::Interchange::Private::FFbxMaterial::ConvertTexturePropertyToMaterialInstanceNode(UInterchangeBaseNodeContainer & NodeContainer,UInterchangeMaterialInstanceNode * MaterialInstanceNode,FName InputName,FbxFileTexture * FbxTexture)
```

AST · строки 161–180

```
163 Если (const UInterchangeTexture2DNode* TextureNode = CreateTexture2DNode(FbxTexture, NodeContainer, MaterialInstanceNode))
165   Объявляет — const FString TextureMapInput = InputName.ToString() + TEXT("Map");
166   Вызывает MaterialInstanceNode->AddTextureParameterValue(TextureMapInput, TextureNode->GetUniqueID())
167   Вызывает MaterialInstanceNode->AddScalarParameterValue(TextureMapInput + TEXT("Weight"), 1.f)
168   Вызывает MaterialInstanceNode->AddScalarParameterValue(TextureMapInput + TEXT("TilingU"), FbxTexture->GetScaleU())
169   Вызывает MaterialInstanceNode->AddScalarParameterValue(TextureMapInput + TEXT("TilingV"), FbxTexture->GetScaleV())
170   Возвращает TextureNode
173 Если (!GIsAutomationTesting)
175   Объявляет — UInterchangeResultTextureDisplay_TextureFileDoNotExist* Message = Parser.AddMessage<UInterchangeResultTextureDisplay_TextureFileDoNotExist>();
176   Записывает в Message->TextureName значение FbxTexture ? UTF8_TO_TCHAR(FbxTexture->GetFileName()) : TEXT("Undefined")
177   Записывает в Message->MaterialName значение MaterialInstanceNode->GetDisplayLabel()
179 Возвращает nullptr
```

<a id="sym-415604"></a>

## UE::Interchange::Private::FFbxMaterial::ConvertPropertyToMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 182 · function

```
bool UE::Interchange::Private::FFbxMaterial::ConvertPropertyToMaterialInstanceNode(UInterchangeBaseNodeContainer & NodeContainer,UInterchangeMaterialInstanceNode * MaterialInstanceNode,FbxProperty & Property,float Factor,FName InputName,const TVariant<FLinearColor,float> & DefaultValue,bool bInverse)
```

AST · строки 182–193

```
184 Если (Property.GetSrcObjectCount<FbxFileTexture>() == 0)
186   Вызывает ConvertValuePropertyToMaterialInstanceNode(MaterialInstanceNode, Property, Factor, InputName, DefaultValue, bInverse)
187   Возвращает true
191 Объявляет — FbxFileTexture* FbxTexture = Property.GetSrcObject<FbxFileTexture>(0);
192 Возвращает ConvertTexturePropertyToMaterialInstanceNode(NodeContainer, MaterialInstanceNode, InputName, FbxTexture) != nullptr
```

<a id="sym-415605"></a>

## UE::Interchange::Private::DoesTextureHaveAlpha

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 195 · function

```
bool UE::Interchange::Private::DoesTextureHaveAlpha(const FString & TextureFilename)
```

AST · строки 195–224

```
197 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
199 Объявляет — TArray64<uint8> ImageData;
201 Если (!FFileHelper::LoadFileToArray(ImageData, *TextureFilename) || ImageData.IsEmpty())
203   Возвращает false
206 Выбор ветви — switch (ImageWrapperModule.DetectImageFormat(ImageData.GetData(), ImageData.Num()))
208   Ветка EImageFormat::Invalid
210   Ветка EImageFormat::JPEG
211   Ветка EImageFormat::GrayscaleJPEG
212   Ветка EImageFormat::UEJPEG
213   Ветка EImageFormat::GrayscaleUEJPEG
214     Возвращает false
217 Объявляет — FImage LoadedImage;
218 Если (ImageWrapperModule.DecompressImage(ImageData.GetData(), ImageData.Num(), LoadedImage))
220   Возвращает FImageCore::DetectAlphaChannel(LoadedImage)
223 Возвращает false
```

<a id="sym-415606"></a>

## UE::Interchange::Private::FFbxMaterial::AddMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 226 · function

```
const UInterchangeMaterialInstanceNode * UE::Interchange::Private::FFbxMaterial::AddMaterialInstanceNode(FbxSurfaceMaterial * SurfaceMaterial,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 226–436

```
228 Объявляет — using namespace UE::Interchange::Materials;
230 Если (!SurfaceMaterial)
232   Возвращает nullptr
236 Объявляет — FString MaterialName = Parser.GetFbxHelper()->GetFbxObjectName(SurfaceMaterial);
237 Объявляет — FString NodeUid = TEXT("\\Material\\") + MaterialName;
238 Объявляет — const UInterchangeMaterialInstanceNode* ExistingMaterialInstanceNode = Cast<const UInterchangeMaterialInstanceNode>(NodeContainer.GetNode(NodeUid));
239 Если (ExistingMaterialInstanceNode)
241   Возвращает ExistingMaterialInstanceNode
244 Объявляет — FString ShadingModel;
245 Объявляет — FString BumpMaterial;
247 Объявляет — UInterchangeMaterialInstanceNode* MaterialInstanceNode = CreateMaterialInstanceNode(NodeContainer, NodeUid, MaterialName);
248 Если (MaterialInstanceNode == nullptr)
250   Объявляет — FFormatNamedArguments Args { { TEXT("MaterialName"), FText::FromString(MaterialName) } };
254   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
255   Записывает в Message->Text значение FText::Format(LOCTEXT("CannotCreateFBXMaterial", "Cannot create FBX material '{MaterialName}'."), Args)
256   Возвращает nullptr
259 Вызывает ProcessCustomAttributes(Parser, SurfaceMaterial, MaterialInstanceNode)
261 Объявляет — auto ShouldConvertProperty = [](FBXSDK_NAMESPACE::FbxProperty& MaterialProperty) -> bool { bool bShouldConvertProperty = false; if (MaterialProperty.IsValid()) { // FbxProperty::HasDefaultValue(..) can return true while the property has textures attached to it. bShouldConvertProperty = MaterialProperty.GetSrcObjectCount<FBXSDK_NAMESPACE::FbxTexture>() > 0 || !FBXSDK_NAMESPACE::FbxProperty::HasDefaultValue(MaterialProperty); } return bShouldConvertProperty; };
275 Объявляет — auto GetFactor = [&SurfaceMaterial](const char* FactorName) { FBXSDK_NAMESPACE::FbxProperty Property = SurfaceMaterial->FindProperty(FactorName); return Property.IsValid() ? (float)Property.Get<FbxDouble>() : 1.; };
281 Объявляет — auto ConnectInput = [&](FName InputName, const char* FbxPropertyName, float Factor, TVariant<FLinearColor, float>& DefaultValue, bool bInverse) -> bool { FBXSDK_NAMESPACE::FbxProperty MaterialProperty = SurfaceMaterial->FindProperty(FbxPropertyName); if (ShouldConvertProperty(MaterialProperty)) { return ConvertPropertyToMaterialInstanceNode(NodeContainer, MaterialInstanceNode, MaterialProperty, Factor, InputName, DefaultValue, bInverse); } return false; };
292 Объявляет — bool bHasInput = false;
296 Объявляет — const float Factor = GetFactor(FbxSurfaceMaterial::sDiffuseFactor);
297 Объявляет — TVariant<FLinearColor, float> DefaultValue;
298 Вызывает DefaultValue.Set<FLinearColor>(FLinearColor::Black)
299 Обновляет bHasInput операцией |= с ConnectInput(Phong::Parameters::DiffuseColor, FbxSurfaceMaterial::sDiffuse, Factor, DefaultValue, false)
304 Объявляет — const float Factor = GetFactor(FbxSurfaceMaterial::sAmbientFactor);
305 Объявляет — TVariant<FLinearColor, float> DefaultValue;
306 Вызывает DefaultValue.Set<FLinearColor>(FLinearColor::Black)
307 Обновляет bHasInput операцией |= с ConnectInput(Phong::Parameters::AmbientColor, FbxSurfaceMaterial::sAmbient, Factor, DefaultValue, false)
312 Объявляет — const float Factor = GetFactor(FbxSurfaceMaterial::sEmissiveFactor);
313 Объявляет — TVariant<FLinearColor, float> DefaultValue;
314 Вызывает DefaultValue.Set<FLinearColor>(FLinearColor::Black)
315 Обновляет bHasInput операцией |= с ConnectInput(Phong::Parameters::EmissiveColor, FbxSurfaceMaterial::sEmissive, Factor, DefaultValue, false)
320 Объявляет — const float FactorNormal = GetFactor(FbxSurfaceMaterial::sNormalMap);
321 Объявляет — TVariant<FLinearColor, float> DefaultValue;
322 Вызывает DefaultValue.Set<FLinearColor>(FLinearColor{ FVector::UpVector })
323 Объявляет — bool bHasNormal = ConnectInput(Phong::Parameters::Normal, FbxSurfaceMaterial::sNormalMap, FactorNormal, DefaultValue, false);
324 Обновляет bHasInput операцией |= с bHasNormal
325 Если (!bHasNormal)
327   Объявляет — const float FactorBump = GetFactor(FbxSurfaceMaterial::sBumpFactor);
328   Вызывает DefaultValue.Set<float>(0.f)
329   Объявляет — bool bHasBump = ConnectInput(Phong::Parameters::Normal, FbxSurfaceMaterial::sBump, FactorBump, DefaultValue, false);
330   Если (bHasBump)
332     Записывает в BumpMaterial значение TEXT("Bump")
334   Обновляет bHasInput операцией |= с bHasBump
341 Объявляет — FBXSDK_NAMESPACE::FbxProperty MaterialProperty = SurfaceMaterial->FindProperty(FbxSurfaceMaterial::sTransparentColor);
342 Если (ShouldConvertProperty(MaterialProperty))
344   Объявляет — const float Factor = GetFactor(FbxSurfaceMaterial::sTransparencyFactor);
346   Если (MaterialProperty.GetSrcObjectCount<FbxFileTexture>() > 0)
348     Объявляет — TVariant<FLinearColor, float> DefaultValue;
349     Вызывает DefaultValue.Set<float>(0.f)
350     Объявляет — FName InputName = Phong::Parameters::Opacity;
351     Объявляет — EBlendMode BlendMode = EBlendMode::BLEND_Translucent;
354     Если (MaterialProperty.Get<FbxDouble>() == 0.)
356       Записывает в InputName значение Phong::Parameters::OpacityMask
357       Записывает в BlendMode значение EBlendMode::BLEND_Masked
360     Вызывает MaterialInstanceNode->SetCustomBlendMode(BlendMode)
362     Если (MaterialProperty.GetSrcObjectCount<FbxFileTexture>() == 0)
364       Вызывает ConvertValuePropertyToMaterialInstanceNode(MaterialInstanceNode, MaterialProperty, Factor, InputName, DefaultValue, true)
365       Записывает в bHasInput значение true
367     Иначе
369       Объявляет — FbxFileTexture* FbxTexture = MaterialProperty.GetSrcObject<FbxFileTexture>(0);
370       Если (const UInterchangeTexture2DNode* Texture2DNode = ConvertTexturePropertyToMaterialInstanceNode(NodeContainer, MaterialInstanceNode, InputName, FbxTexture))
372         Записывает в bHasInput значение true
375         Если (DoesTextureHaveAlpha(*Texture2DNode->GetPayLoadKey()))
377           Вызывает MaterialInstanceNode->AddScalarParameterValue(TEXT("OpacitySourceChannel"), 1)
382   Иначе
384     Объявляет — const float OpacityScalar = 1.f - Factor;
385     Если (OpacityScalar < 1.f)
387       Вызывает MaterialInstanceNode->SetCustomBlendMode(EBlendMode::BLEND_Translucent)
388       Вызывает MaterialInstanceNode->AddScalarParameterValue(Phong::Parameters::Opacity.ToString(), OpacityScalar)
395 Объявляет — bool bIsPhong = true;
399 Объявляет — const float Factor = GetFactor(FbxSurfaceMaterial::sSpecularFactor);
400 Объявляет — TVariant<FLinearColor, float> DefaultValue;
401 Вызывает DefaultValue.Set<FLinearColor>(FLinearColor::Black)
402 Обновляет bIsPhong операцией &= с ConnectInput(Phong::Parameters::SpecularColor, FbxSurfaceMaterial::sSpecular, Factor, DefaultValue, false)
403 Обновляет bHasInput операцией |= с bIsPhong
408 Объявляет — FBXSDK_NAMESPACE::FbxProperty ShininessProperty = SurfaceMaterial->FindProperty(FbxSurfaceMaterial::sShininess);
409 Если (ShininessProperty.IsValid())
411   Объявляет — TVariant<FLinearColor, float> DefaultValue;
412   Вызывает DefaultValue.Set<float>(20.f)
413   Обновляет bIsPhong операцией |= с ConnectInput(Phong::Parameters::Shininess, FbxSurfaceMaterial::sShininess, 1.f, DefaultValue, false)
414   Обновляет bHasInput операцией |= с bIsPhong
418 Записывает в ShadingModel значение bIsPhong ? TEXT("Phong") : TEXT("Lambert")
419 Объявляет — FString ParentMaterial{ TEXT("FBXLegacy") + ShadingModel + TEXT("SurfaceMaterial") + BumpMaterial };
420 Вызывает MaterialInstanceNode->SetCustomParent(TEXT("/InterchangeAssets/Materials/") + ParentMaterial + TEXT('.') + ParentMaterial)
423 Объявляет — TArray<FString> InputNames;
424 Если (!bHasInput)
426   Объявляет — FLinearColor BaseColor;
427   Записывает в BaseColor.R значение 0.7f
428   Записывает в BaseColor.G значение 0.7f
429   Записывает в BaseColor.B значение 0.7f
431   Объявляет — const FString InputValueKey = Phong::Parameters::DiffuseColor.ToString();
432   Вызывает MaterialInstanceNode->AddVectorParameterValue(InputValueKey, BaseColor)
435 Возвращает MaterialInstanceNode
```

<a id="sym-415607"></a>

## UE::Interchange::Private::FFbxMaterial::AddMaterialInstanceNode::__anon5386a5c80102

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 262 · function

```
bool UE::Interchange::Private::FFbxMaterial::AddMaterialInstanceNode::__anon5386a5c80102(FBXSDK_NAMESPACE::FbxProperty& MaterialProperty)
```

Лямбда AST · строки 262–273

```
261 Захват лямбды — []
263 Объявляет — bool bShouldConvertProperty = false;
265 Если (MaterialProperty.IsValid())
268   Записывает в bShouldConvertProperty значение MaterialProperty.GetSrcObjectCount<FBXSDK_NAMESPACE::FbxTexture>() > 0 || !FBXSDK_NAMESPACE::FbxProperty::HasDefaultValue(MaterialProperty)
272 Возвращает bShouldConvertProperty
```

<a id="sym-415608"></a>

## UE::Interchange::Private::FFbxMaterial::AddMaterialInstanceNode::__anon5386a5c80202

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 276 · function

```
UE::Interchange::Private::FFbxMaterial::AddMaterialInstanceNode::__anon5386a5c80202(const char* FactorName)
```

Лямбда AST · строки 276–279

```
275 Захват лямбды — [&SurfaceMaterial]
277 Объявляет — FBXSDK_NAMESPACE::FbxProperty Property = SurfaceMaterial->FindProperty(FactorName);
278 Возвращает Property.IsValid() ? (float)Property.Get<FbxDouble>() : 1.
```

<a id="sym-415609"></a>

## UE::Interchange::Private::FFbxMaterial::AddMaterialInstanceNode::__anon5386a5c80302

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 282 · function

```
bool UE::Interchange::Private::FFbxMaterial::AddMaterialInstanceNode::__anon5386a5c80302(FName InputName, const char* FbxPropertyName, float Factor, TVariant<FLinearColor, float>& DefaultValue, bool bInverse)
```

Лямбда AST · строки 282–290

```
281 Захват лямбды — [&]
283 Объявляет — FBXSDK_NAMESPACE::FbxProperty MaterialProperty = SurfaceMaterial->FindProperty(FbxPropertyName);
284 Если (ShouldConvertProperty(MaterialProperty))
286   Возвращает ConvertPropertyToMaterialInstanceNode(NodeContainer, MaterialInstanceNode, MaterialProperty, Factor, InputName, DefaultValue, bInverse)
289 Возвращает false
```

<a id="sym-415610"></a>

## UE::Interchange::Private::FFbxMaterial::AddAllTextures

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 438 · function

```
void UE::Interchange::Private::FFbxMaterial::AddAllTextures(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 438–468

```
440 Объявляет — int32 TextureCount = SDKScene->GetSrcObjectCount<FbxFileTexture>();
441 Цикл — for (int32 TextureIndex = 0; TextureIndex < TextureCount; ++TextureIndex)
443   Если (FbxFileTexture* Texture = SDKScene->GetSrcObject<FbxFileTexture>(TextureIndex))
445     Объявляет — const FString TextureFilename = FindTextureFilePath(Parser, *Texture);
448     Если (TextureFilename.IsEmpty() || !FPaths::FileExists(TextureFilename))
450       Если (!GIsAutomationTesting)
452         Объявляет — UInterchangeResultTextureDisplay_TextureFileDoNotExist* Message = Parser.AddMessage<UInterchangeResultTextureDisplay_TextureFileDoNotExist>();
453         Записывает в Message->TextureName значение TextureFilename
454         Вызывает Message->MaterialName.Empty()
456       Переходит к следующей итерации — continue;
460     Объявляет — const FString TextureName = FPaths::GetBaseFilename(TextureFilename);
461     Объявляет — const UInterchangeTexture2DNode* TextureNode = Cast<UInterchangeTexture2DNode>(NodeContainer.GetNode(UInterchangeTextureNode::MakeNodeUid(TextureName)));
462     Если (!TextureNode)
464       Вызывает CreateTexture2DNode(NodeContainer, TextureFilename)
```

<a id="sym-415611"></a>

## UE::Interchange::Private::FFbxMaterial::AddAllNodeMaterials

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 470 · function

```
void UE::Interchange::Private::FFbxMaterial::AddAllNodeMaterials(UInterchangeSceneNode * SceneNode,FbxNode * ParentFbxNode,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 470–491

```
472 Объявляет — int32 MaterialCount = ParentFbxNode->GetMaterialCount();
473 Объявляет — TMap<FbxSurfaceMaterial*, int32> UniqueSlotNames;
474 Вызывает UniqueSlotNames.Reserve(MaterialCount)
475 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialCount; ++MaterialIndex)
477   Если (FbxSurfaceMaterial* SurfaceMaterial = ParentFbxNode->GetMaterial(MaterialIndex))
479     Объявляет — const UInterchangeMaterialInstanceNode* MaterialInstanceNode = AddMaterialInstanceNode(SurfaceMaterial, NodeContainer);
481     Объявляет — int32& SlotMaterialCount = UniqueSlotNames.FindOrAdd(SurfaceMaterial);
482     Объявляет — FString MaterialSlotName = Parser.GetFbxHelper()->GetFbxObjectName(SurfaceMaterial);
483     Если (SlotMaterialCount > 0)
485       Обновляет MaterialSlotName операцией += с TEXT("_Section") + FString::FromInt(SlotMaterialCount)
487     Вызывает SceneNode->SetSlotMaterialDependencyUid(MaterialSlotName, MaterialInstanceNode->GetUniqueID())
488     Операция — SlotMaterialCount++
```

<a id="sym-415612"></a>

## UE::Interchange::Private::FFbxMaterial::AddAllMaterials

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.cpp, строка 493 · function

```
void UE::Interchange::Private::FFbxMaterial::AddAllMaterials(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 493–503

```
495 Объявляет — int32 MaterialCount = SDKScene->GetMaterialCount();
496 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialCount; ++MaterialIndex)
498   Если (FbxSurfaceMaterial* SurfaceMaterial = SDKScene->GetMaterial(MaterialIndex))
500     Вызывает AddMaterialInstanceNode(SurfaceMaterial, NodeContainer)
```

<a id="sym-415613"></a>

## UE::Interchange::Private::FFbxMaterial::FFbxMaterial

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 44 · function

```
UE::Interchange::Private::FFbxMaterial::FFbxMaterial(FFbxParser & InParser)
```

AST · строки 44–46

```
45 Инициализирует — : Parser(InParser)
46 Пустое тело функции.
```

<a id="sym-415614"></a>

## UE::Interchange::Private::FFbxMaterial::AddAllTextures

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 53 · prototype

```
void UE::Interchange::Private::FFbxMaterial::AddAllTextures(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415610)

Комментарий исходника

```
Create a UInterchangeFextureNode and add it to the NodeContainer for each texture of type FbxFileTexture that the FBX file contains.

@note - Any node that already exists in the NodeContainer will not be created or modified.
```

<a id="sym-415615"></a>

## UE::Interchange::Private::FFbxMaterial::AddAllMaterials

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 60 · prototype

```
void UE::Interchange::Private::FFbxMaterial::AddAllMaterials(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415612)

Комментарий исходника

```
Create a UInterchangeMaterialNode and add it to the NodeContainer for each material of type FbxSurfaceMaterial that the FBX file contains.

@note - Any node that already exists in the NodeContainer will not be created or modified.
```

<a id="sym-415616"></a>

## UE::Interchange::Private::FFbxMaterial::AddAllNodeMaterials

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 68 · prototype

```
void UE::Interchange::Private::FFbxMaterial::AddAllNodeMaterials(UInterchangeSceneNode * SceneNode,FbxNode * ParentFbxNode,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415611)

Комментарий исходника

```
Create a UInterchangeMaterialNode and add it to the NodeContainer for each material of type FbxSurfaceMaterial that the FBX ParentFbxNode contains.
Also set the dependencies of the node materials on the Interchange ParentNode.

@note - Any material node that already exists in the NodeContainer will be added as a dependency.
```

<a id="sym-415617"></a>

## UE::Interchange::Private::FFbxMaterial::CreateMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 71 · prototype

```
UInterchangeMaterialInstanceNode * UE::Interchange::Private::FFbxMaterial::CreateMaterialInstanceNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeUID,const FString & NodeName)
```

[Разбор связанной реализации](symbols-0416.md#sym-415599)

<a id="sym-415618"></a>

## UE::Interchange::Private::FFbxMaterial::CreateTexture2DNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 72 · prototype

```
const UInterchangeTexture2DNode * UE::Interchange::Private::FFbxMaterial::CreateTexture2DNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & TextureFilePath)
```

[Разбор связанной реализации](symbols-0416.md#sym-415600)

<a id="sym-415619"></a>

## UE::Interchange::Private::FFbxMaterial::CreateTexture2DNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 73 · prototype

```
const UInterchangeTexture2DNode * UE::Interchange::Private::FFbxMaterial::CreateTexture2DNode(FbxFileTexture * FbxTexture,UInterchangeBaseNodeContainer & NodeContainer,UInterchangeMaterialInstanceNode * MaterialInstanceNode)
```

[Разбор связанной реализации](symbols-0416.md#sym-415601)

<a id="sym-415620"></a>

## UE::Interchange::Private::FFbxMaterial::ConvertPropertyToMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 74 · prototype

```
bool UE::Interchange::Private::FFbxMaterial::ConvertPropertyToMaterialInstanceNode(UInterchangeBaseNodeContainer & NodeContainer,UInterchangeMaterialInstanceNode * MaterialInstanceNode,FbxProperty & Property,float Factor,FName InputName,const TVariant<FLinearColor,float> & DefaultValue,bool bInverse=false)
```

[Разбор связанной реализации](symbols-0416.md#sym-415604)

<a id="sym-415621"></a>

## UE::Interchange::Private::FFbxMaterial::ConvertValuePropertyToMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 76 · prototype

```
void UE::Interchange::Private::FFbxMaterial::ConvertValuePropertyToMaterialInstanceNode(UInterchangeMaterialInstanceNode * MaterialInstanceNode,FbxProperty & Property,float Factor,FName InputName,const TVariant<FLinearColor,float> & DefaultValue,bool bInverse)
```

[Разбор связанной реализации](symbols-0416.md#sym-415602)

<a id="sym-415622"></a>

## UE::Interchange::Private::FFbxMaterial::ConvertTexturePropertyToMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 79 · prototype

```
const UInterchangeTexture2DNode * UE::Interchange::Private::FFbxMaterial::ConvertTexturePropertyToMaterialInstanceNode(UInterchangeBaseNodeContainer & NodeContainer,UInterchangeMaterialInstanceNode * MaterialInstanceNode,FName InputName,FbxFileTexture * FbxTexture)
```

[Разбор связанной реализации](symbols-0416.md#sym-415603)

<a id="sym-415623"></a>

## UE::Interchange::Private::FFbxMaterial::AddMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMaterial.h, строка 84 · prototype

```
const UInterchangeMaterialInstanceNode * UE::Interchange::Private::FFbxMaterial::AddMaterialInstanceNode(FbxSurfaceMaterial * SurfaceMaterial,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415606)

<a id="sym-415624"></a>

## UE::Interchange::Private::GetVertexAttributeFromMeshVertexColor

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 34 · function

```
void UE::Interchange::Private::GetVertexAttributeFromMeshVertexColor(FMeshDescription & MeshDescription,FbxMesh * Mesh)
```

AST · строки 34–256

```
42 Операция — struct FNamedVertexAttribute { FNamedVertexAttribute(FString&& InAttributeName, TArray<float>&& InAttributeValues, const int32 InComponentCount) : AttributeName(InAttributeName) , AttributeValues(InAttributeValues) , ComponentCount(InComponentCount) {} FString AttributeName; TArray<float> AttributeValues; int32 ComponentCount; }
54 Объявляет — int32 ControlPointsCount = Mesh->GetControlPointsCount();
55 Объявляет — int32 TriangleCount = Mesh->GetPolygonCount();
56 Объявляет — int32 MeshLayerCount = Mesh->GetLayerCount();
57 Объявляет — TArray<FNamedVertexAttribute> NamedVertexAttributes;
59 Цикл — for (int32 LayerIndex = 0; LayerIndex < MeshLayerCount; LayerIndex++)
61   Объявляет — FbxLayerElementVertexColor* LayerElementVertexAttribute = Mesh->GetLayer(LayerIndex)->GetVertexColors();
62   Если (!LayerElementVertexAttribute)
64     Переходит к следующей итерации — continue;
68   Объявляет — bool bIsValidAttribute = true;
69   Объявляет — const FbxLayerElementArrayTemplate<FbxColor>& AttributeValues = LayerElementVertexAttribute->GetDirectArray();
70   Цикл — for (int32 Index = 0; Index < AttributeValues.GetCount(); Index++)
73     Объявляет — const FbxColor& Value = AttributeValues.GetAt(Index);
74     Если (Value.mRed != 0.0 || Value.mGreen != 0.0 || Value.mBlue != 0.0)
76       Записывает в bIsValidAttribute значение false
77       Выходит из ближайшего цикла или switch — break;
82   Если (!bIsValidAttribute)
84     Переходит к следующей итерации — continue;
87   Объявляет — const int32 AttributeComponentCount = 1;
88   Объявляет — TArray<float> AttributeComponentValues;
90   Выбор ветви — switch (LayerElementVertexAttribute->GetMappingMode())
92     Ветка FbxLayerElement::eByControlPoint
94       Вызывает AttributeComponentValues.AddZeroed(ControlPointsCount)
96       Если (LayerElementVertexAttribute->GetReferenceMode() == FbxLayerElement::eDirect)
98         Цикл — for (int32 Index = 0; Index < AttributeValues.GetCount(); Index++)
100           Записывает в AttributeComponentValues[Index] значение AttributeValues.GetAt(Index).mAlpha
103       Иначе
105         Объявляет — const FbxLayerElementArrayTemplate<int>& IndexArray = LayerElementVertexAttribute->GetIndexArray();
106         Цикл — for (int32 Index = 0; Index < IndexArray.GetCount(); Index++)
108           Записывает в AttributeComponentValues[Index] значение AttributeValues.GetAt(IndexArray[Index]).mAlpha
112       Выходит из ближайшего цикла или switch — break;
113     Ветка FbxLayerElement::eByPolygonVertex
117       Объявляет — TArray<int32> SharedVertexCount;
118       Вызывает SharedVertexCount.AddZeroed(ControlPointsCount)
119       Вызывает AttributeComponentValues.AddZeroed(ControlPointsCount)
121       Объявляет — const FbxLayerElementArrayTemplate<int>* IndexArray = nullptr;
122       Если (LayerElementVertexAttribute->GetReferenceMode() == FbxLayerElement::eIndexToDirect)
124         Записывает в IndexArray значение &LayerElementVertexAttribute->GetIndexArray()
127       Объявляет — const int* PolygonControlPointIndexes = Mesh->GetPolygonVertices();
129       Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleCount; TriangleIndex++)
131         Цикл — for (int32 InnerIndex = 0; InnerIndex < 3; InnerIndex++)
133           Объявляет — const int32 PolygonVertexIndex = TriangleIndex * 3 + InnerIndex;
133           Операция — ;
134           Объявляет — const int32 PointIndex = PolygonControlPointIndexes[PolygonVertexIndex];
136           Обновляет AttributeComponentValues[PointIndex] операцией += с AttributeValues.GetAt(IndexArray ? IndexArray->GetAt(PolygonVertexIndex) : PolygonVertexIndex).mAlpha
138           Операция — SharedVertexCount[PointIndex]++
142       Цикл — for (int32 PointIndex = 0; PointIndex < ControlPointsCount; PointIndex++)
144         Если (SharedVertexCount[PointIndex] > 1)
146           Обновляет AttributeComponentValues[PointIndex] операцией /= с static_cast<float>(SharedVertexCount[PointIndex])
150       Выходит из ближайшего цикла или switch — break;
151     Ветка default
152       Выходит из ближайшего цикла или switch — break;
155   Если (!AttributeComponentValues.IsEmpty())
157     Объявляет — FString AttributeName(UTF8_TO_TCHAR(LayerElementVertexAttribute->GetName()));
158     Вызывает NamedVertexAttributes.Emplace(MoveTemp(AttributeName), MoveTemp(AttributeComponentValues), AttributeComponentCount)
161 Если (NamedVertexAttributes.Num() > 0)
163   Объявляет — FSkeletalMeshAttributes MeshAttributes(MeshDescription);
164   Вызывает MeshAttributes.Register(true)
165   Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = MeshAttributes.GetVertexPositions();
167   Объявляет — TMap<FString, FName> ValidAttributes;
168   Цикл — for (int32 AttributeIndex = 0; AttributeIndex < NamedVertexAttributes.Num(); AttributeIndex++)
170     Объявляет — const FNamedVertexAttribute& NamedVertexAttribute = NamedVertexAttributes[AttributeIndex];
171     Объявляет — const FString& VertexAttributeName = NamedVertexAttribute.AttributeName;
172     Если (!ensure(NamedVertexAttribute.AttributeValues.Num() == (VertexPositions.GetNumElements() * NamedVertexAttribute.ComponentCount)))
174       Переходит к следующей итерации — continue;
177     Объявляет — EMeshAttributeFlags DefaultAttributeFlags = EMeshAttributeFlags::Mergeable | EMeshAttributeFlags::Lerpable;
179     Объявляет — FName RegisteredName(VertexAttributeName);
183     Если (!ensure(!FSkeletalMeshAttributes::IsReservedAttributeName(RegisteredName)))
185       Переходит к следующей итерации — continue;
188     Выбор ветви — switch (NamedVertexAttribute.ComponentCount)
190       Ветка 1
191         Вызывает MeshDescription.VertexAttributes().RegisterAttribute<float>(RegisteredName, 1, 0.0f, DefaultAttributeFlags)
192         Выходит из ближайшего цикла или switch — break;
193       Ветка 2
194         Вызывает MeshDescription.VertexAttributes().RegisterAttribute<FVector2f>(RegisteredName, 1, FVector2f::Zero(), DefaultAttributeFlags)
195         Выходит из ближайшего цикла или switch — break;
196       Ветка 3
197         Вызывает MeshDescription.VertexAttributes().RegisterAttribute<FVector3f>(RegisteredName, 1, FVector3f::Zero(), DefaultAttributeFlags)
198         Выходит из ближайшего цикла или switch — break;
199       Ветка 4
200         Вызывает MeshDescription.VertexAttributes().RegisterAttribute<FVector4f>(RegisteredName, 1, FVector4f::Zero(), DefaultAttributeFlags)
201         Выходит из ближайшего цикла или switch — break;
202       Ветка default
203         Переходит к следующей итерации — continue;
206     Вызывает ValidAttributes.Add(VertexAttributeName, RegisteredName)
208     Выбор ветви — switch (NamedVertexAttribute.ComponentCount)
210       Ветка 1
212         Объявляет — TVertexAttributesRef<float> AttributeRef = MeshDescription.VertexAttributes().GetAttributesRef<float>(RegisteredName);
213         Цикл — for (int32 Index = 0; Index < NamedVertexAttribute.AttributeValues.Num(); Index++)
215           Вызывает AttributeRef.Set(FVertexID(Index), NamedVertexAttribute.AttributeValues[Index])
217         Выходит из ближайшего цикла или switch — break;
219       Ветка 2
221         Объявляет — TVertexAttributesRef<FVector2f> AttributeRef = MeshDescription.VertexAttributes().GetAttributesRef<FVector2f>(RegisteredName);
222         Цикл — for (int32 Index = 0; Index < NamedVertexAttribute.AttributeValues.Num(); Index += 2)
224           Вызывает AttributeRef.Set(FVertexID(Index / 2), FVector2f(NamedVertexAttribute.AttributeValues[Index], NamedVertexAttribute.AttributeValues[Index + 1]))
227         Выходит из ближайшего цикла или switch — break;
229       Ветка 3
231         Объявляет — TVertexAttributesRef<FVector3f> AttributeRef = MeshDescription.VertexAttributes().GetAttributesRef<FVector3f>(RegisteredName);
232         Цикл — for (int32 Index = 0; Index < NamedVertexAttribute.AttributeValues.Num(); Index += 3)
234           Вызывает AttributeRef.Set(FVertexID(Index / 3), FVector3f(NamedVertexAttribute.AttributeValues[Index], NamedVertexAttribute.AttributeValues[Index + 1], NamedVertexAttribute.AttributeValues[Index + 2]))
237         Выходит из ближайшего цикла или switch — break;
239       Ветка 4
241         Объявляет — TVertexAttributesRef<FVector4f> AttributeRef = MeshDescription.VertexAttributes().GetAttributesRef<FVector4f>(RegisteredName);
242         Цикл — for (int32 Index = 0; Index < NamedVertexAttribute.AttributeValues.Num(); Index += 4)
244           Вызывает AttributeRef.Set(FVertexID(Index / 4), FVector4f( NamedVertexAttribute.AttributeValues[Index], NamedVertexAttribute.AttributeValues[Index + 1], NamedVertexAttribute.AttributeValues[Index + 2], NamedVertexAttribute.AttributeValues[Index + 3]))
249         Выходит из ближайшего цикла или switch — break;
251       Ветка default
252         Вызывает checkNoEntry()
```

<a id="sym-415625"></a>

## UE::Interchange::Private::GetVertexAttributeFromMeshVertexColor::FNamedVertexAttribute::FNamedVertexAttribute

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 44 · function

```
UE::Interchange::Private::GetVertexAttributeFromMeshVertexColor::FNamedVertexAttribute::FNamedVertexAttribute(FString && InAttributeName,TArray<float> && InAttributeValues,const int32 InComponentCount)
```

AST · строки 44–48

```
45 Инициализирует — : AttributeName(InAttributeName) , AttributeValues(InAttributeValues) , ComponentCount(InComponentCount)
48 Пустое тело функции.
```

<a id="sym-415626"></a>

## UE::Interchange::Private::ExtractMeshMaterials

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 258 · function

```
void UE::Interchange::Private::ExtractMeshMaterials(FFbxParser & Parser,FbxMesh * Mesh,FbxNode * MeshNode,TFunction<void (const FString & MaterialName,const FString & MaterialUid,const int32 MeshMaterialIndex)> CollectMaterial)
```

AST · строки 258–317

```
260 Если (!Mesh || !MeshNode)
262   Завершает вызов без значения
266 Объявляет — TArray<int32> MaterialIndexes;
267 Объявляет — int32 PolygonCount = Mesh->GetPolygonCount();
268 Если (FbxGeometryElementMaterial* GeometryElementMaterial = Mesh->GetElementMaterial())
270   Объявляет — FbxLayerElementArrayTemplate<int32>& IndexArray = GeometryElementMaterial->GetIndexArray();
271   Выбор ветви — switch (GeometryElementMaterial->GetMappingMode())
273     Ветка FbxGeometryElement::eByPolygon
275       Если (IndexArray.GetCount() == PolygonCount)
277         Цикл — for (int32 PolygonIndex = 0; PolygonIndex < PolygonCount; ++PolygonIndex)
279           Вызывает MaterialIndexes.AddUnique(IndexArray.GetAt(PolygonIndex))
283       Выходит из ближайшего цикла или switch — break;
285     Ветка FbxGeometryElement::eAllSame
287       Если (IndexArray.GetCount() > 0)
289         Вызывает MaterialIndexes.AddUnique(IndexArray.GetAt(0))
292       Выходит из ближайшего цикла или switch — break;
295 Объявляет — const int32 MaterialCount = MeshNode->GetMaterialCount();
296 Объявляет — TMap<FbxSurfaceMaterial*, int32> UniqueSlotNames;
297 Вызывает UniqueSlotNames.Reserve(MaterialCount)
298 Объявляет — bool bAddAllNodeMaterials = (MaterialIndexes.Num() == 0);
299 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialCount; ++MaterialIndex)
301   Если (FbxSurfaceMaterial* FbxMaterial = MeshNode->GetMaterial(MaterialIndex))
303     Объявляет — int32& SlotMaterialCount = UniqueSlotNames.FindOrAdd(FbxMaterial);
304     Объявляет — FString MaterialName = Parser.GetFbxHelper()->GetFbxObjectName(FbxMaterial);
305     Объявляет — FString MaterialUid = TEXT("\\Material\\") + MaterialName;
306     Если (bAddAllNodeMaterials || MaterialIndexes.Contains(MaterialIndex))
308       Если (SlotMaterialCount > 0)
310         Обновляет MaterialName операцией += с TEXT("_Section") + FString::FromInt(SlotMaterialCount)
312       Операция — SlotMaterialCount++
313       Вызывает CollectMaterial(MaterialName, MaterialUid, MaterialIndex)
```

<a id="sym-415627"></a>

## UE::Interchange::Private::FFBXUVs::FFBXUVs

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 323 · function

```
UE::Interchange::Private::FFBXUVs::FFBXUVs(FMeshDescriptionImporter & InMeshDescriptionImporter,FbxMesh * Mesh)
```

AST · строки 323–390

```
324 Инициализирует — : MeshDescriptionImporter(InMeshDescriptionImporter) , UniqueUVCount(0)
327 Вызывает check(Mesh)
334 Объявляет — int32 LayerCount = Mesh->GetLayerCount();
335 Если (LayerCount > 0)
337   Объявляет — int32 UVLayerIndex;
338   Цикл — for (UVLayerIndex = 0; UVLayerIndex < LayerCount; UVLayerIndex++)
340     Объявляет — FbxLayer* lLayer = Mesh->GetLayer(UVLayerIndex);
341     Объявляет — int UVSetCount = lLayer->GetUVSetCount();
342     Если (UVSetCount)
344       Объявляет — FbxArray<FbxLayerElementUV const*> EleUVs = lLayer->GetUVSets();
345       Цикл — for (int UVIndex = 0; UVIndex < UVSetCount; UVIndex++)
347         Объявляет — FbxLayerElementUV const* ElementUV = EleUVs[UVIndex];
348         Если (ElementUV)
350           Объявляет — const char* UVSetName = ElementUV->GetName();
351           Объявляет — FString LocalUVSetName = UTF8_TO_TCHAR(UVSetName);
352           Если (LocalUVSetName.IsEmpty())
354             Записывает в LocalUVSetName значение TEXT("UVmap_") + FString::FromInt(UVLayerIndex)
357           Вызывает UVSets.AddUnique(LocalUVSetName)
368 Если (UVSets.Num())
370   Цикл — for (int32 ChannelNumIdx = 0; ChannelNumIdx < 4; ChannelNumIdx++)
372     Объявляет — FString ChannelName = FString::Printf(TEXT("UVChannel_%d"), ChannelNumIdx + 1);
373     Объявляет — int32 SetIdx = UVSets.Find(ChannelName);
377     Если (SetIdx != INDEX_NONE && SetIdx != ChannelNumIdx)
381       Цикл — for (int32 ArrSize = UVSets.Num(); ArrSize < ChannelNumIdx + 1; ArrSize++)
383         Вызывает UVSets.Add(FString(TEXT("")))
386       Вызывает UVSets.Swap(SetIdx, ChannelNumIdx)
```

<a id="sym-415628"></a>

## UE::Interchange::Private::FFBXUVs::Phase2

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 392 · function

```
void UE::Interchange::Private::FFBXUVs::Phase2(FbxMesh * Mesh)
```

AST · строки 392–445

```
397 Записывает в UniqueUVCount значение UVSets.Num()
398 Если (UniqueUVCount > 0)
400   Вызывает LayerElementUV.Reserve(UniqueUVCount)
401   Вызывает UVReferenceMode.Reserve(UniqueUVCount)
402   Вызывает UVMappingMode.Reserve(UniqueUVCount)
404 Цикл — for (int32 UVIndex = 0; UVIndex < UniqueUVCount; UVIndex++)
406   Цикл — for (int32 UVLayerIndex = 0, LayerCount = Mesh->GetLayerCount(); UVLayerIndex < LayerCount; UVLayerIndex++)
408     Объявляет — FbxLayer* lLayer = Mesh->GetLayer(UVLayerIndex);
409     Объявляет — int UVSetCount = lLayer->GetUVSetCount();
410     Если (UVSetCount)
412       Объявляет — FbxArray<FbxLayerElementUV const*> EleUVs = lLayer->GetUVSets();
413       Цикл — for (int32 FbxUVIndex = 0; FbxUVIndex < UVSetCount; FbxUVIndex++)
415         Объявляет — FbxLayerElementUV const* ElementUV = EleUVs[FbxUVIndex];
416         Если (ElementUV)
418           Объявляет — const char* UVSetName = ElementUV->GetName();
419           Объявляет — FString LocalUVSetName = UTF8_TO_TCHAR(UVSetName);
420           Если (LocalUVSetName.IsEmpty())
422             Записывает в LocalUVSetName значение TEXT("UVmap_") + FString::FromInt(UVLayerIndex)
424           Если (LocalUVSetName == UVSets[UVIndex])
426             Вызывает LayerElementUV.Add(ElementUV)
427             Вызывает UVReferenceMode.Add(ElementUV->GetReferenceMode())
428             Вызывает UVMappingMode.Add(ElementUV->GetMappingMode())
429             Выходит из ближайшего цикла или switch — break;
436 Записывает в UniqueUVCount значение LayerElementUV.Num()
438 Если (UniqueUVCount > MAX_MESH_TEXTURE_COORDS_MD)
440   Объявляет — UInterchangeResultMeshWarning_TooManyUVs* Message = MeshDescriptionImporter.AddMessage<UInterchangeResultMeshWarning_TooManyUVs>(Mesh);
441   Записывает в Message->ExcessUVs значение UniqueUVCount - MAX_MESH_TEXTURE_COORDS_MD
444 Записывает в UniqueUVCount значение FMath::Min<int32>(UniqueUVCount, MAX_MESH_TEXTURE_COORDS_MD)
```

<a id="sym-415629"></a>

## UE::Interchange::Private::FFBXUVs::ComputeUVIndex

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 448 · function

```
int32 UE::Interchange::Private::FFBXUVs::ComputeUVIndex(int32 UVLayerIndex,int32 lControlPointIndex,int32 FaceCornerIndex) const
```

AST · строки 448–465

```
450 Объявляет — int32 UVMapIndex = (UVMappingMode[UVLayerIndex] == FbxLayerElement::eByControlPoint) ? lControlPointIndex : FaceCornerIndex;
452 Объявляет — int32 Ret;
454 Если (UVReferenceMode[UVLayerIndex] == FbxLayerElement::eDirect)
456   Записывает в Ret значение UVMapIndex
458 Иначе
460   Объявляет — FbxLayerElementArrayTemplate<int>& Array = LayerElementUV[UVLayerIndex]->GetIndexArray();
461   Записывает в Ret значение Array.GetAt(UVMapIndex)
464 Возвращает Ret
```

<a id="sym-415630"></a>

## UE::Interchange::Private::FFBXUVs::Cleanup

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 468 · function

```
void UE::Interchange::Private::FFBXUVs::Cleanup()
```

AST · строки 468–476

```
473 Вызывает LayerElementUV.Empty()
474 Вызывает UVReferenceMode.Empty()
475 Вызывает UVMappingMode.Empty()
```

<a id="sym-415631"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FMeshDescriptionImporter

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 487 · function

```
UE::Interchange::Private::FMeshDescriptionImporter::FMeshDescriptionImporter(FFbxParser & InParser,FMeshDescription * InMeshDescription,FbxScene * InSDKScene,FbxGeometryConverter * InSDKGeometryConverter)
```

AST · строки 487–494

```
488 Инициализирует — : Parser(InParser) , MeshDescription(InMeshDescription) , SDKScene(InSDKScene) , SDKGeometryConverter(InSDKGeometryConverter)
493 Записывает в bInitialized значение ensure(MeshDescription) && ensure(SDKScene) && ensure(SDKGeometryConverter)
```

<a id="sym-415632"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FillStaticMeshDescriptionFromFbxMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 496 · function

```
bool UE::Interchange::Private::FMeshDescriptionImporter::FillStaticMeshDescriptionFromFbxMesh(FbxMesh * Mesh,const FTransform & MeshGlobalTransform)
```

AST · строки 496–504

```
498 Если (!ensure(bInitialized) || !ensure(MeshDescription) || !ensure(Mesh))
500   Возвращает false
502 Объявляет — TArray<FString> UnusedArray;
503 Возвращает FillMeshDescriptionFromFbxMesh(Mesh, MeshGlobalTransform, UnusedArray, EMeshType::Static)
```

<a id="sym-415633"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FillSkinnedMeshDescriptionFromFbxMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 506 · function

```
bool UE::Interchange::Private::FMeshDescriptionImporter::FillSkinnedMeshDescriptionFromFbxMesh(FbxMesh * Mesh,const FTransform & MeshGlobalTransform,TArray<FString> & OutJointUniqueNames)
```

AST · строки 506–514

```
508 Если (!ensure(bInitialized) || !ensure(MeshDescription) || !ensure(Mesh) || !ensure(Mesh->GetDeformerCount() > 0))
510   Возвращает false
513 Возвращает FillMeshDescriptionFromFbxMesh(Mesh, MeshGlobalTransform, OutJointUniqueNames, EMeshType::Skinned)
```

<a id="sym-415634"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxShape

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 516 · function

```
bool UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxShape(FbxShape * Shape,const FTransform & MeshGlobalTransform)
```

AST · строки 516–576

```
519 Если (!ensure(bInitialized) || !ensure(MeshDescription))
521   Возвращает false
523 Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
526 Если (!ensure(Shape))
528   Возвращает false
533 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GatherMorphTargetPoints)
534 Вызывает MeshDescription->SuspendVertexIndexing()
537 Объявляет — FbxAMatrix TotalMatrix = FFbxConvert::ConvertMatrix(MeshGlobalTransform.ToMatrixWithScale());
538 Объявляет — FbxAMatrix TotalMatrixForNormal;
539 Записывает в TotalMatrixForNormal значение TotalMatrix.Inverse()
540 Записывает в TotalMatrixForNormal значение TotalMatrixForNormal.Transpose()
542 Объявляет — FbxGeometryBase* GeoBase = (FbxGeometryBase*)Shape;
544 Объявляет — int32 VertexCount = GeoBase->GetControlPointsCount();
546 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
547 Объявляет — int32 VertexOffset = MeshDescription->Vertices().Num();
549 Вызывает check(VertexOffset == MeshDescription->Vertices().GetArraySize())
551 Объявляет — auto GetFinalPosition = [&TotalMatrix](FbxVector4& FbxPosition) { FbxPosition = TotalMatrix.MultT(FbxPosition); return FFbxConvert::ConvertPos<FVector3f>(FbxPosition); };
557 Вызывает MeshDescription->ReserveNewVertices(VertexCount)
558 Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
560   Объявляет — int32 RealVertexIndex = VertexOffset + VertexIndex;
561   Объявляет — const FVector3f VertexPosition = GetFinalPosition(GeoBase->GetControlPoints()[VertexIndex]);
562   Объявляет — FVertexID AddedVertexId = MeshDescription->CreateVertex();
563   Если (AddedVertexId.GetValue() != RealVertexIndex)
565     Объявляет — UInterchangeResultMeshError_Generic* Message = AddMessage<UInterchangeResultMeshError_Generic>(Shape);
566     Записывает в Message->Text значение LOCTEXT("CantCreateVertex", "Cannot create valid vertex for the mesh '{MeshName}'.")
568     Возвращает false
571   Записывает в VertexPositions[AddedVertexId] значение VertexPosition
573 Вызывает MeshDescription->ResumeVertexIndexing()
575 Возвращает true
```

<a id="sym-415635"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxShape::__anon9eebd7660102

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 552 · function

```
UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxShape::__anon9eebd7660102(FbxVector4& FbxPosition)
```

Лямбда AST · строки 552–555

```
551 Захват лямбды — [&TotalMatrix]
553 Записывает в FbxPosition значение TotalMatrix.MultT(FbxPosition)
554 Возвращает FFbxConvert::ConvertPos<FVector3f>(FbxPosition)
```

<a id="sym-415636"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 578 · function

```
bool UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxMesh(FbxMesh * Mesh,const FTransform & MeshGlobalTransform,TArray<FString> & OutJointUniqueNames,EMeshType MeshType)
```

AST · строки 578–1471

```
580 Если (!ensure(bInitialized) || !ensure(MeshDescription) || !ensure(Mesh))
582   Возвращает false
585 Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
586 Объявляет — constexpr bool bKeepExistingAttribute = true;
587 Вызывает Attributes.Register(bKeepExistingAttribute)
590 Вызывает Attributes.RegisterPolygonObjectNameAttribute()
592 Объявляет — bool bStaticMeshUseSmoothEdgesIfSmoothingInformationIsMissing = true;
594 Ветка препроцессора — #if WITH_ENGINE
596   Объявляет — const UInterchangeProjectSettings* InterchangeProjectSettings = GetDefault<UInterchangeProjectSettings>();
597   Записывает в bStaticMeshUseSmoothEdgesIfSmoothingInformationIsMissing значение InterchangeProjectSettings->bStaticMeshUseSmoothEdgesIfSmoothingInformationIsMissing
601 Объявляет — FbxLayer* BaseLayer = Mesh->GetLayer(0);
602 Если (BaseLayer == NULL)
604   Объявляет — UInterchangeResultMeshError_Generic* Message = AddMessage<UInterchangeResultMeshError_Generic>(Mesh);
605   Записывает в Message->Text значение LOCTEXT("CantGetLayer", "Unable to get FBX base layer for the mesh '{MeshName}'.")
606   Возвращает false
609 Объявляет — FFBXUVs FBXUVs(*this, Mesh);
611 Объявляет — FbxNode* MeshNode = Mesh->GetNodeCount() > 0 ? Mesh->GetNode() : nullptr;
615 Объявляет — const FName MeshNodeName(Parser.GetFbxHelper()->GetFbxObjectName(MeshNode));
621 Объявляет — TArray<FName> MaterialNames;
622 Объявляет — TArray<int32> MaterialRemap;
623 Объявляет — int32 MaterialCount = (MeshNode != nullptr) ? MeshNode->GetMaterialCount() : 1;
624 Если (MeshNode)
626   Вызывает MaterialNames.Reserve(MaterialCount)
627   Вызывает MaterialRemap.Reserve(MaterialCount)
628   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialCount; ++MaterialIndex)
630     Вызывает MaterialRemap.Add(MaterialIndex)
633   Вызывает ExtractMeshMaterials(Parser, Mesh, MeshNode, [&MaterialNames, &MaterialRemap](const FString& MaterialName, const FString& MaterialUid, const int32 MeshMaterialIndex) { MaterialRemap[MeshMaterialIndex] = MaterialNames.Add(*MaterialName); })
637   Записывает в MaterialCount значение MaterialNames.Num()
641 Объявляет — int32 LayerSmoothingCount = Mesh->GetLayerCount(FbxLayerElement::eSmoothing);
642 Если (LayerSmoothingCount == 0 && !GIsAutomationTesting)
644   Объявляет — UInterchangeResultMeshWarning_Generic* Message = AddMessage<UInterchangeResultMeshWarning_Generic>(Mesh);
645   Записывает в Message->Text значение LOCTEXT("MissingSmoothGroup", "No smoothing group information was found for this mesh '{MeshName}' in the FBX file. Please make sure to enable the 'Export Smoothing Groups' option in the FBX Exporter before exporting the file.")
648 Цикл — for (int32 SmoothingLayerIndex = 0; SmoothingLayerIndex < LayerSmoothingCount; SmoothingLayerIndex++)
650   Объявляет — FbxLayerElementSmoothing const* SmoothingInfoTmp = Mesh->GetLayer(SmoothingLayerIndex)->GetSmoothing();
651   Если (SmoothingInfoTmp && SmoothingInfoTmp->GetMappingMode() != FbxLayerElement::eByPolygon)
653     Вызывает SDKGeometryConverter->ComputePolygonSmoothingFromEdgeSmoothing(Mesh, SmoothingLayerIndex)
658 Если (!Mesh->IsTriangleMesh())
661   Объявляет — constexpr bool bReplace = false;
662   Объявляет — FbxNodeAttribute* ConvertedNode = SDKGeometryConverter->Triangulate(Mesh, bReplace);
664   Если (ConvertedNode != NULL && ConvertedNode->GetAttributeType() == FbxNodeAttribute::eMesh)
666     Записывает в Mesh значение (fbxsdk::FbxMesh*)ConvertedNode
668   Иначе
670     Объявляет — UInterchangeResultMeshError_Generic* Message = AddMessage<UInterchangeResultMeshError_Generic>(Mesh);
671     Записывает в Message->Text значение LOCTEXT("TriangulationError", "Unable to triangulate the mesh '{MeshName}'.")
673     Вызывает MeshDescription->Empty()
674     Возвращает false
679 Записывает в BaseLayer значение Mesh->GetLayer(0)
684 Объявляет — bool bSmoothingAvailable = false;
686 Объявляет — FbxLayerElementSmoothing* SmoothingInfo = BaseLayer->GetSmoothing();
687 Объявляет — FbxLayerElement::EReferenceMode SmoothingReferenceMode(FbxLayerElement::eDirect);
688 Объявляет — FbxLayerElement::EMappingMode SmoothingMappingMode(FbxLayerElement::eByEdge);
689 Если (SmoothingInfo)
691   Если (SmoothingInfo->GetMappingMode() == FbxLayerElement::eByPolygon)
694     Цикл — for (int32 SmoothingLayerIndex = 0; SmoothingLayerIndex < LayerSmoothingCount; SmoothingLayerIndex++)
696       Объявляет — FbxLayerElementSmoothing const* SmoothingInfoTmp = Mesh->GetLayer(SmoothingLayerIndex)->GetSmoothing();
697       Если (SmoothingInfoTmp && SmoothingInfoTmp->GetMappingMode() != FbxLayerElement::eByEdge)
699         Вызывает SDKGeometryConverter->ComputeEdgeSmoothingFromPolygonSmoothing(Mesh, SmoothingLayerIndex)
703     Записывает в BaseLayer значение Mesh->GetLayer(0)
704     Записывает в SmoothingInfo значение BaseLayer->GetSmoothing()
707   Если (SmoothingInfo->GetMappingMode() == FbxLayerElement::eByEdge)
709     Записывает в bSmoothingAvailable значение true
712   Записывает в SmoothingReferenceMode значение SmoothingInfo->GetReferenceMode()
713   Записывает в SmoothingMappingMode значение SmoothingInfo->GetMappingMode()
718   Если (MeshType == EMeshType::Skinned)
721     Записывает в BaseLayer значение Mesh->GetLayer(0)
722     Если (BaseLayer)
724       Объявляет — const FbxLayerElementSmoothing* SmoothingLayer = BaseLayer->GetSmoothing();
726       Если (SmoothingLayer)
728         Объявляет — bool bValidSmoothingData = false;
729         Объявляет — FbxLayerElementArrayTemplate<int32>& Array = SmoothingLayer->GetDirectArray();
730         Цикл — for (int32 SmoothingIndex = 0; SmoothingIndex < Array.GetCount(); ++SmoothingIndex)
732           Если (Array[SmoothingIndex] != 0)
734             Записывает в bValidSmoothingData значение true
735             Выходит из ближайшего цикла или switch — break;
739         Если (!bValidSmoothingData && Mesh->GetPolygonVertexCount() > 0)
741           Вызывает SDKGeometryConverter->ComputeEdgeSmoothingFromNormals(Mesh)
742           Записывает в BaseLayer значение Mesh->GetLayer(0)
743           Записывает в SmoothingInfo значение BaseLayer->GetSmoothing()
753 Объявляет — FbxLayerElementMaterial* LayerElementMaterial = BaseLayer->GetMaterials();
754 Объявляет — FbxLayerElement::EMappingMode MaterialMappingMode = LayerElementMaterial ? LayerElementMaterial->GetMappingMode() : FbxLayerElement::eByPolygon;
758 Вызывает FBXUVs.Phase2(Mesh)
763 Объявляет — FbxLayerElementVertexColor* LayerElementVertexColor = BaseLayer->GetVertexColors();
764 Объявляет — FbxLayerElement::EReferenceMode VertexColorReferenceMode(FbxLayerElement::eDirect);
765 Объявляет — FbxLayerElement::EMappingMode VertexColorMappingMode(FbxLayerElement::eByControlPoint);
766 Если (LayerElementVertexColor)
768   Записывает в VertexColorReferenceMode значение LayerElementVertexColor->GetReferenceMode()
769   Записывает в VertexColorMappingMode значение LayerElementVertexColor->GetMappingMode()
775 Объявляет — FbxLayerElementNormal* LayerElementNormal = BaseLayer->GetNormals();
776 Объявляет — FbxLayerElementTangent* LayerElementTangent = BaseLayer->GetTangents();
777 Объявляет — FbxLayerElementBinormal* LayerElementBinormal = BaseLayer->GetBinormals();
780 Объявляет — bool bHasNTBInformation = LayerElementNormal && LayerElementTangent && LayerElementBinormal;
782 Объявляет — FbxLayerElement::EReferenceMode NormalReferenceMode(FbxLayerElement::eDirect);
783 Объявляет — FbxLayerElement::EMappingMode NormalMappingMode(FbxLayerElement::eByControlPoint);
784 Если (LayerElementNormal)
786   Записывает в NormalReferenceMode значение LayerElementNormal->GetReferenceMode()
787   Записывает в NormalMappingMode значение LayerElementNormal->GetMappingMode()
790 Объявляет — FbxLayerElement::EReferenceMode TangentReferenceMode(FbxLayerElement::eDirect);
791 Объявляет — FbxLayerElement::EMappingMode TangentMappingMode(FbxLayerElement::eByControlPoint);
792 Если (LayerElementTangent)
794   Записывает в TangentReferenceMode значение LayerElementTangent->GetReferenceMode()
795   Записывает в TangentMappingMode значение LayerElementTangent->GetMappingMode()
798 Объявляет — FbxLayerElement::EReferenceMode BinormalReferenceMode(FbxLayerElement::eDirect);
799 Объявляет — FbxLayerElement::EMappingMode BinormalMappingMode(FbxLayerElement::eByControlPoint);
800 Если (LayerElementBinormal)
802   Записывает в BinormalReferenceMode значение LayerElementBinormal->GetReferenceMode()
803   Записывает в BinormalMappingMode значение LayerElementBinormal->GetMappingMode()
806 Объявляет — bool bHasNonDegeneratePolygons = false;
808 Вызывает MeshDescription->SuspendVertexInstanceIndexing()
809 Вызывает MeshDescription->SuspendEdgeIndexing()
810 Вызывает MeshDescription->SuspendPolygonIndexing()
811 Вызывает MeshDescription->SuspendPolygonGroupIndexing()
812 Вызывает MeshDescription->SuspendUVIndexing()
814 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Interchange_ImportMeshDescription)
817 Объявляет — FbxAMatrix TotalMatrix = FFbxConvert::ConvertMatrix(MeshGlobalTransform.ToMatrixWithScale());
818 Объявляет — FbxAMatrix TotalMatrixForNormal;
819 Записывает в TotalMatrixForNormal значение TotalMatrix.Inverse()
820 Записывает в TotalMatrixForNormal значение TotalMatrixForNormal.Transpose()
821 Объявляет — int32 PolygonCount = Mesh->GetPolygonCount();
823 Если (PolygonCount == 0)
825   Объявляет — UInterchangeResultMeshError_Generic* Message = AddMessage<UInterchangeResultMeshError_Generic>(Mesh);
826   Записывает в Message->Text значение LOCTEXT("NoPolygons", "No polygons were found in the mesh '{MeshName}'.")
828   Возвращает false
831 Объявляет — int32 VertexCount = Mesh->GetControlPointsCount();
833 Объявляет — bool OddNegativeScale = IsOddNegativeScale(TotalMatrix);
835 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
836 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
837 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
838 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
839 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
840 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
841 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
842 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
843 Объявляет — TPolygonAttributesRef<FName> PolygonObjectNames = Attributes.GetPolygonObjectNames();
845 Объявляет — int32 VertexOffset = MeshDescription->Vertices().Num();
846 Объявляет — int32 VertexInstanceOffset = MeshDescription->VertexInstances().Num();
847 Объявляет — int32 PolygonOffset = MeshDescription->Polygons().Num();
850 Вызывает check(VertexOffset == MeshDescription->Vertices().GetArraySize())
851 Вызывает check(VertexInstanceOffset == MeshDescription->VertexInstances().GetArraySize())
852 Вызывает check(PolygonOffset == MeshDescription->Polygons().GetArraySize())
854 Объявляет — TMap<int32, FPolygonGroupID> PolygonGroupMapping;
857 Цикл — for (int32 FbxMeshMaterialIndex = 0; FbxMeshMaterialIndex < MaterialNames.Num(); ++FbxMeshMaterialIndex)
859   Объявляет — FName MaterialName = MaterialNames[FbxMeshMaterialIndex];
860   Если (!PolygonGroupMapping.Contains(FbxMeshMaterialIndex))
862     Объявляет — FPolygonGroupID ExistingPolygonGroup = INDEX_NONE;
863     Перебор — for (const FPolygonGroupID PolygonGroupID : MeshDescription->PolygonGroups().GetElementIDs())
865       Если (PolygonGroupImportedMaterialSlotNames[PolygonGroupID] == MaterialName)
867         Записывает в ExistingPolygonGroup значение PolygonGroupID
868         Выходит из ближайшего цикла или switch — break;
871     Если (ExistingPolygonGroup == INDEX_NONE)
873       Записывает в ExistingPolygonGroup значение MeshDescription->CreatePolygonGroup()
874       Записывает в PolygonGroupImportedMaterialSlotNames[ExistingPolygonGroup] значение MaterialName
876     Вызывает PolygonGroupMapping.Add(FbxMeshMaterialIndex, ExistingPolygonGroup)
881 Объявляет — int32 ExistingUVCount = VertexInstanceUVs.GetNumChannels();
883 Объявляет — int32 NumUVs = FMath::Max(FBXUVs.UniqueUVCount, ExistingUVCount);
884 Записывает в NumUVs значение FMath::Min<int32>(MAX_MESH_TEXTURE_COORDS_MD, NumUVs)
887 Записывает в NumUVs значение FMath::Max(1, NumUVs)
890 Вызывает VertexInstanceUVs.SetNumChannels(NumUVs)
891 Вызывает MeshDescription->SetNumUVChannels(NumUVs)
893 Объявляет — TArray<int32> UVOffsets;
894 Вызывает UVOffsets.SetNumUninitialized(NumUVs)
895 Цикл — for (int UVChannel = 0; UVChannel < NumUVs; UVChannel++)
897   Записывает в UVOffsets[UVChannel] значение MeshDescription->UVs(UVChannel).GetArraySize()
902 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Interchange_ImportVertices)
903 Вызывает MeshDescription->ReserveNewVertices(VertexCount)
904 Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
906   Объявляет — int32 RealVertexIndex = VertexOffset + VertexIndex;
907   Объявляет — FbxVector4 FbxPosition = Mesh->GetControlPoints()[VertexIndex];
908   Записывает в FbxPosition значение TotalMatrix.MultT(FbxPosition)
909   Объявляет — const FVector3f VertexPosition = FFbxConvert::ConvertPos<FVector3f>(FbxPosition);
911   Объявляет — FVertexID AddedVertexId = MeshDescription->CreateVertex();
912   Записывает в VertexPositions[AddedVertexId] значение VertexPosition
913   Если (AddedVertexId.GetValue() != RealVertexIndex)
915     Объявляет — UInterchangeResultMeshError_Generic* Message = AddMessage<UInterchangeResultMeshError_Generic>(Mesh);
916     Записывает в Message->Text значение LOCTEXT("CannotCreateVertex", "Cannot create valid vertex for mesh '{MeshName}'.")
918     Возвращает false
924 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Interchange_ImportUVs)
926 Цикл — for (int32 UVLayerIndex = 0; UVLayerIndex < FBXUVs.UniqueUVCount; UVLayerIndex++)
928   Вызывает check(FBXUVs.LayerElementUV[UVLayerIndex])
929   Если (FBXUVs.LayerElementUV[UVLayerIndex] != nullptr)
931     Объявляет — int32 UVCount = FBXUVs.LayerElementUV[UVLayerIndex]->GetDirectArray().GetCount();
932     Если (UVCount == 0 && !GIsAutomationTesting)
934       Объявляет — UInterchangeResultMeshWarning_Generic* Message = AddMessage<UInterchangeResultMeshWarning_Generic>(Mesh);
935       Записывает в Message->Text значение LOCTEXT("CreateUVs_UVCorrupted", "Found invalid UVs value when importing mesh '{MeshName}'.")
938     Объявляет — TUVAttributesRef<FVector2f> UVCoordinates = MeshDescription->UVAttributes(UVLayerIndex).GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate);
939     Вызывает MeshDescription->ReserveNewUVs(UVCount, UVLayerIndex)
940     Цикл — for (int32 UVIndex = 0; UVIndex < UVCount; UVIndex++)
942       Объявляет — FUVID UVID = MeshDescription->CreateUV(UVLayerIndex);
943       Объявляет — FbxVector2 UVVector = FBXUVs.LayerElementUV[UVLayerIndex]->GetDirectArray().GetAt(UVIndex);
944       Записывает в UVCoordinates[UVID] значение FVector2f(static_cast<float>(UVVector[0]), 1.0f - static_cast<float>(UVVector[1]))
950 Объявляет — TMap<uint64, int32> RemapEdgeID;
952 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Interchange_ImportEdgeVertices)
953 Вызывает Mesh->BeginGetMeshEdgeVertices()
956 Объявляет — int32 FbxEdgeCount = Mesh->GetMeshEdgeCount();
957 Вызывает RemapEdgeID.Reserve(FbxEdgeCount * 2)
958 Цикл — for (int32 FbxEdgeIndex = 0; FbxEdgeIndex < FbxEdgeCount; ++FbxEdgeIndex)
960   Объявляет — int32 EdgeStartVertexIndex = -1;
961   Объявляет — int32 EdgeEndVertexIndex = -1;
962   Вызывает Mesh->GetMeshEdgeVertices(FbxEdgeIndex, EdgeStartVertexIndex, EdgeEndVertexIndex)
964   Если (EdgeStartVertexIndex == -1 || EdgeEndVertexIndex == -1 || EdgeStartVertexIndex == EdgeEndVertexIndex)
966     Объявляет — UInterchangeResultMeshWarning_Generic* Message = AddMessage<UInterchangeResultMeshWarning_Generic>(Mesh);
967     Записывает в Message->Text значение LOCTEXT("SkippingEdge", "Skipping invalid edge on mesh '{MeshName}'.")
968     Переходит к следующей итерации — continue;
970   Объявляет — FVertexID EdgeVertexStart(EdgeStartVertexIndex + VertexOffset);
971   Вызывает check(MeshDescription->Vertices().IsValid(EdgeVertexStart))
972   Объявляет — FVertexID EdgeVertexEnd(EdgeEndVertexIndex + VertexOffset);
973   Вызывает check(MeshDescription->Vertices().IsValid(EdgeVertexEnd))
974   Объявляет — uint64 CompactedKey = (((uint64)EdgeVertexStart.GetValue()) << 32) | ((uint64)EdgeVertexEnd.GetValue());
975   Вызывает RemapEdgeID.Add(CompactedKey, FbxEdgeIndex)
977   Записывает в CompactedKey значение (((uint64)EdgeVertexEnd.GetValue()) << 32) | ((uint64)EdgeVertexStart.GetValue())
978   Вызывает RemapEdgeID.Add(CompactedKey, FbxEdgeIndex)
981 Вызывает Mesh->EndGetMeshEdgeVertices()
985 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Interchange_ImportPolygons)
989 Объявляет — int32 TotalVertexCount = 0;
990 Цикл — for (int32 PolygonIndex = 0; PolygonIndex < PolygonCount; PolygonIndex++)
992   Обновляет TotalVertexCount операцией += с Mesh->GetPolygonSize(PolygonIndex)
995 Вызывает MeshDescription->ReserveNewPolygons(PolygonCount)
996 Вызывает MeshDescription->ReserveNewVertexInstances(TotalVertexCount)
997 Вызывает MeshDescription->ReserveNewEdges(TotalVertexCount)
1000 Объявляет — bool bBeginGetMeshEdgeIndexForPolygonCalled = false;
1001 Объявляет — bool bBeginGetMeshEdgeIndexForPolygonRequired = true;
1002 Объявляет — int32 CurrentVertexInstanceIndex = 0;
1005 Объявляет — TArray<FVertexInstanceID> CornerInstanceIDs;
1006 Объявляет — TArray<FVertexID> CornerVerticesIDs;
1007 Объявляет — TArray<FVector3f, TInlineAllocator<3>> P;
1009 Объявляет — bool bUnsupportedSmoothingGroupErrorDisplayed = false;
1010 Объявляет — bool bCorruptedMsgDone = false;
1012 Цикл — for (int32 PolygonIndex = 0; PolygonIndex < PolygonCount; PolygonIndex++)
1014   Объявляет — int32 PolygonVertexCount = Mesh->GetPolygonSize(PolygonIndex);
1016   Объявляет — int32 RealPolygonIndex = PolygonOffset + PolygonIndex;
1017   Вызывает CornerInstanceIDs.Reset()
1018   Вызывает CornerInstanceIDs.AddUninitialized(PolygonVertexCount)
1019   Вызывает CornerVerticesIDs.Reset()
1020   Вызывает CornerVerticesIDs.AddUninitialized(PolygonVertexCount)
1021   Цикл — for (int32 CornerIndex = 0; CornerIndex < PolygonVertexCount; CornerIndex++)
1023     Объявляет — int32 VertexInstanceIndex = VertexInstanceOffset + CurrentVertexInstanceIndex + CornerIndex;
1024     Объявляет — int32 RealFbxVertexIndex = CurrentVertexInstanceIndex + CornerIndex;
1025     Объявляет — const FVertexInstanceID VertexInstanceID(VertexInstanceIndex);
1026     Записывает в CornerInstanceIDs[CornerIndex] значение VertexInstanceID
1027     Объявляет — const int32 ControlPointIndex = Mesh->GetPolygonVertex(PolygonIndex, CornerIndex);
1028     Объявляет — const FVertexID VertexID(VertexOffset + ControlPointIndex);
1029     Записывает в CornerVerticesIDs[CornerIndex] значение VertexID
1031     Объявляет — FVertexInstanceID AddedVertexInstanceId = MeshDescription->CreateVertexInstance(VertexID);
1034     Вызывает check(AddedVertexInstanceId == VertexInstanceID)
1036     Если (AddedVertexInstanceId.GetValue() != VertexInstanceIndex)
1038       Объявляет — UInterchangeResultMeshError_Generic* Message = AddMessage<UInterchangeResultMeshError_Generic>(Mesh);
1039       Записывает в Message->Text значение LOCTEXT("CannotCreateVertexInstance", "Cannot create valid vertex instance for the mesh '{MeshName}'.")
1041       Возвращает false
1045     Цикл — for (int32 UVLayerIndex = 0; UVLayerIndex < FBXUVs.UniqueUVCount; UVLayerIndex++)
1047       Объявляет — FVector2D FinalUVVector(0.0f, 0.0f);
1048       Если (FBXUVs.LayerElementUV[UVLayerIndex] != NULL)
1050         Объявляет — int UVMapIndex = (FBXUVs.UVMappingMode[UVLayerIndex] == FbxLayerElement::eByControlPoint) ? ControlPointIndex : RealFbxVertexIndex;
1051         Объявляет — int32 UVIndex = (FBXUVs.UVReferenceMode[UVLayerIndex] == FbxLayerElement::eDirect) ? UVMapIndex : FBXUVs.LayerElementUV[UVLayerIndex]->GetIndexArray().GetAt(UVMapIndex);
1054         Объявляет — FbxVector2 UVVector = FBXUVs.LayerElementUV[UVLayerIndex]->GetDirectArray().GetAt(UVIndex);
1055         Записывает в FinalUVVector.X значение static_cast<float>(UVVector[0])
1056         Записывает в FinalUVVector.Y значение 1.f - static_cast<float>(UVVector[1])
1058       Вызывает VertexInstanceUVs.Set(AddedVertexInstanceId, UVLayerIndex, FVector2f(FinalUVVector))
1062     Если (LayerElementVertexColor)
1064       Объявляет — int32 VertexColorMappingIndex = (VertexColorMappingMode == FbxLayerElement::eByControlPoint) ? Mesh->GetPolygonVertex(PolygonIndex, CornerIndex) : (RealFbxVertexIndex);
1067       Объявляет — int32 VectorColorIndex = (VertexColorReferenceMode == FbxLayerElement::eDirect) ? //-V516 PVS 7.41 bug VertexColorMappingIndex : LayerElementVertexColor->GetIndexArray().GetAt(VertexColorMappingIndex);
1070       Объявляет — FbxColor VertexColor = LayerElementVertexColor->GetDirectArray().GetAt(VectorColorIndex);
1073       Объявляет — FColor VertexInstanceColor( uint8(255.f * FMath::Clamp(VertexColor.mRed, 0.0, 1.0)), uint8(255.f * FMath::Clamp(VertexColor.mGreen, 0.0, 1.0)), uint8(255.f * FMath::Clamp(VertexColor.mBlue,0.0, 1.0)), uint8(255.f * FMath::Clamp(VertexColor.mAlpha, 0.0, 1.0)) );
1079       Записывает в VertexInstanceColors[AddedVertexInstanceId] значение FVector4f(FLinearColor(VertexInstanceColor))
1082     Если (LayerElementNormal)
1085       Объявляет — int NormalMapIndex = (NormalMappingMode == FbxLayerElement::eByControlPoint) ? ControlPointIndex : RealFbxVertexIndex;
1087       Объявляет — int NormalValueIndex = (NormalReferenceMode == FbxLayerElement::eDirect) ? //-V516 PVS 7.41 bug NormalMapIndex : LayerElementNormal->GetIndexArray().GetAt(NormalMapIndex);
1090       Объявляет — FbxVector4 TempValue = LayerElementNormal->GetDirectArray().GetAt(NormalValueIndex);
1091       Записывает в TempValue значение TotalMatrixForNormal.MultT(TempValue)
1092       Объявляет — FVector3f TangentZ = FFbxConvert::ConvertDir<FVector3f>(TempValue);
1093       Записывает в VertexInstanceNormals[AddedVertexInstanceId] значение TangentZ.GetSafeNormal()
1095       Если (bHasNTBInformation)
1097         Объявляет — int TangentMapIndex = (TangentMappingMode == FbxLayerElement::eByControlPoint) ? ControlPointIndex : RealFbxVertexIndex;
1099         Объявляет — int TangentValueIndex = (TangentReferenceMode == FbxLayerElement::eDirect) ? //-V516 PVS 7.41 bug TangentMapIndex : LayerElementTangent->GetIndexArray().GetAt(TangentMapIndex);
1102         Записывает в TempValue значение LayerElementTangent->GetDirectArray().GetAt(TangentValueIndex)
1103         Записывает в TempValue значение TotalMatrixForNormal.MultT(TempValue)
1104         Объявляет — FVector3f TangentX = FFbxConvert::ConvertDir<FVector3f>(TempValue);
1105         Записывает в VertexInstanceTangents[AddedVertexInstanceId] значение TangentX.GetSafeNormal()
1107         Объявляет — int BinormalMapIndex = (BinormalMappingMode == FbxLayerElement::eByControlPoint) ? ControlPointIndex : RealFbxVertexIndex;
1109         Объявляет — int BinormalValueIndex = (BinormalReferenceMode == FbxLayerElement::eDirect) ? //-V516 PVS 7.41 bug BinormalMapIndex : LayerElementBinormal->GetIndexArray().GetAt(BinormalMapIndex);
1112         Записывает в TempValue значение LayerElementBinormal->GetDirectArray().GetAt(BinormalValueIndex)
1113         Записывает в TempValue значение TotalMatrixForNormal.MultT(TempValue)
1114         Объявляет — FVector3f TangentY = -FFbxConvert::ConvertDir<FVector3f>(TempValue);
1115         Записывает в VertexInstanceBinormalSigns[AddedVertexInstanceId] значение FbxGetBasisDeterminantSign(TangentX.GetSafeNormal(), TangentY.GetSafeNormal(), TangentZ.GetSafeNormal())
1122   Если (!bHasNonDegeneratePolygons)
1124     Объявляет — float TriangleComparisonThreshold = THRESH_POINTS_ARE_SAME;
1125     Объявляет — FVector3f VertexPosition[3];
1126     Записывает в VertexPosition[0] значение VertexPositions[CornerVerticesIDs[0]]
1127     Записывает в VertexPosition[1] значение VertexPositions[CornerVerticesIDs[1]]
1128     Записывает в VertexPosition[2] значение VertexPositions[CornerVerticesIDs[2]]
1129     Если (!(VertexPosition[0].Equals(VertexPosition[1], TriangleComparisonThreshold) || VertexPosition[0].Equals(VertexPosition[2], TriangleComparisonThreshold) || VertexPosition[1].Equals(VertexPosition[2], TriangleComparisonThreshold)))
1133       Записывает в bHasNonDegeneratePolygons значение true
1140   Объявляет — int32 MaterialIndex = 0;
1141   Если (MaterialCount > 0)
1143     Если (LayerElementMaterial)
1145       Объявляет — int32 MaterialRemapIndex = 0;
1146       Выбор ветви — switch (MaterialMappingMode)
1149         Ветка FbxLayerElement::eAllSame
1151           Записывает в MaterialRemapIndex значение LayerElementMaterial->GetIndexArray().GetAt(0)
1153           Выходит из ближайшего цикла или switch — break;
1154         Ветка FbxLayerElement::eByPolygon
1156           Записывает в MaterialRemapIndex значение LayerElementMaterial->GetIndexArray().GetAt(PolygonIndex)
1158           Выходит из ближайшего цикла или switch — break;
1162       Записывает в MaterialIndex значение 0
1163       Если (MaterialRemap.IsValidIndex(MaterialRemapIndex))
1165         Записывает в MaterialIndex значение MaterialRemap[MaterialRemapIndex]
1170   Если (MaterialIndex < 0)
1173     Записывает в MaterialIndex значение 0
1176   Цикл с условием — while (MaterialIndex >= MaterialNames.Num())
1178     Объявляет — FString MaterialName = TEXT("Material_") + FString::FromInt(MaterialNames.Num());
1179     Вызывает MaterialNames.Add((*MaterialName))
1183   Вызывает check(MaterialNames.IsValidIndex(MaterialIndex))
1186   Объявляет — FName MaterialName = MaterialNames[MaterialIndex];
1187   Если (!PolygonGroupMapping.Contains(MaterialIndex))
1189     Объявляет — FPolygonGroupID ExistingPolygonGroup = INDEX_NONE;
1190     Перебор — for (const FPolygonGroupID PolygonGroupID : MeshDescription->PolygonGroups().GetElementIDs())
1192       Если (PolygonGroupImportedMaterialSlotNames[PolygonGroupID] == MaterialName)
1194         Записывает в ExistingPolygonGroup значение PolygonGroupID
1195         Выходит из ближайшего цикла или switch — break;
1198     Если (ExistingPolygonGroup == INDEX_NONE)
1200       Записывает в ExistingPolygonGroup значение MeshDescription->CreatePolygonGroup()
1201       Записывает в PolygonGroupImportedMaterialSlotNames[ExistingPolygonGroup] значение MaterialName
1203     Вызывает PolygonGroupMapping.Add(MaterialIndex, ExistingPolygonGroup)
1210   Цикл — for (uint32 PolygonEdgeNumber = 0; PolygonEdgeNumber < (uint32)PolygonVertexCount; ++PolygonEdgeNumber)
1213     Объявляет — uint32 CornerIndices[2];
1214     Записывает в CornerIndices[0] значение (PolygonEdgeNumber + 0) % PolygonVertexCount
1215     Записывает в CornerIndices[1] значение (PolygonEdgeNumber + 1) % PolygonVertexCount
1217     Объявляет — FVertexID EdgeVertexIDs[2];
1218     Записывает в EdgeVertexIDs[0] значение CornerVerticesIDs[CornerIndices[0]]
1219     Записывает в EdgeVertexIDs[1] значение CornerVerticesIDs[CornerIndices[1]]
1221     Объявляет — FEdgeID MatchEdgeId = MeshDescription->GetVertexPairEdge(EdgeVertexIDs[0], EdgeVertexIDs[1]);
1222     Если (MatchEdgeId == INDEX_NONE)
1224       Записывает в MatchEdgeId значение MeshDescription->CreateEdge(EdgeVertexIDs[0], EdgeVertexIDs[1])
1229     Объявляет — int32 EdgeIndex = INDEX_NONE;
1230     Объявляет — uint64 CompactedKey = (((uint64)EdgeVertexIDs[0].GetValue()) << 32) | ((uint64)EdgeVertexIDs[1].GetValue());
1231     Если (RemapEdgeID.Contains(CompactedKey))
1233       Записывает в EdgeIndex значение RemapEdgeID[CompactedKey]
1235     Иначе
1238       Если (bBeginGetMeshEdgeIndexForPolygonRequired)
1243         Если (Mesh->GetMeshEdgeCount() > 0)
1245           Вызывает Mesh->BeginGetMeshEdgeIndexForPolygon()
1246           Записывает в bBeginGetMeshEdgeIndexForPolygonCalled значение true
1248         Записывает в bBeginGetMeshEdgeIndexForPolygonRequired значение false
1251       Записывает в EdgeIndex значение Mesh->GetMeshEdgeIndexForPolygon(PolygonIndex, PolygonEdgeNumber)
1254     Если (!EdgeHardnesses[MatchEdgeId])
1256       Если (bSmoothingAvailable && SmoothingInfo && SmoothingMappingMode == FbxLayerElement::eByEdge)
1258         Объявляет — int32 lSmoothingIndex = (SmoothingReferenceMode == FbxLayerElement::eDirect) ? EdgeIndex : SmoothingInfo->GetIndexArray().GetAt(EdgeIndex);
1260         Объявляет — int32 SmoothingFlag = SmoothingInfo->GetDirectArray().GetAt(lSmoothingIndex);
1261         Записывает в EdgeHardnesses[MatchEdgeId] значение (SmoothingFlag == 0)
1263       Иначе
1265         Если (!bUnsupportedSmoothingGroupErrorDisplayed && SmoothingMappingMode != FbxLayerElement::eByEdge)
1267           Записывает в bUnsupportedSmoothingGroupErrorDisplayed значение true
1268           Объявляет — UInterchangeResultMeshError_Generic* Message = AddMessage<UInterchangeResultMeshError_Generic>(Mesh);
1269           Записывает в Message->Text значение LOCTEXT("Error_UnsupportedSmoothingGroup", "Unsupported Smoothing group mapping mode on mesh '{MeshName}'.")
1272         Записывает в EdgeHardnesses[MatchEdgeId] значение MeshType == EMeshType::Static ? !bStaticMeshUseSmoothEdgesIfSmoothingInformationIsMissing : false
1278   Объявляет — FPolygonGroupID PolygonGroupID = PolygonGroupMapping[MaterialIndex];
1282   Вызывает check(CornerInstanceIDs.Num() == 3)
1283   Вызывает check(PolygonVertexCount == 3)
1284   Объявляет — TArray<FEdgeID> NewEdgeIDs;
1285   Объявляет — const FTriangleID NewTriangleID = MeshDescription->CreateTriangle(PolygonGroupID, CornerInstanceIDs, &NewEdgeIDs);
1286   Вызывает check(NewEdgeIDs.Num() == 0)
1289   Вызывает PolygonObjectNames.Set(MeshDescription->GetTrianglePolygon(NewTriangleID), MeshNodeName)
1291   Цикл — for (int32 UVLayerIndex = 0; UVLayerIndex < FBXUVs.UniqueUVCount; UVLayerIndex++)
1293     Объявляет — FUVID UVIDs[3] = { INDEX_NONE, INDEX_NONE, INDEX_NONE };
1294     Если (FBXUVs.LayerElementUV[UVLayerIndex] != NULL)
1296       Цикл — for (int32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex)
1298         Объявляет — int UVMapIndex = (FBXUVs.UVMappingMode[UVLayerIndex] == FbxLayerElement::eByControlPoint) ? Mesh->GetPolygonVertex(PolygonIndex, VertexIndex) : CurrentVertexInstanceIndex + VertexIndex;
1301         Объявляет — int32 UVIndex = (FBXUVs.UVReferenceMode[UVLayerIndex] == FbxLayerElement::eDirect) ? UVMapIndex : FBXUVs.LayerElementUV[UVLayerIndex]->GetIndexArray().GetAt(UVMapIndex);
1307         Если (UVIndex >= FBXUVs.LayerElementUV[UVLayerIndex]->GetDirectArray().GetCount())
1310           Записывает в UVIndex значение -1
1313         Если (UVIndex != -1)
1315           Записывает в UVIDs[VertexIndex] значение UVIndex + UVOffsets[UVLayerIndex]
1317           Вызывает check(MeshDescription->VertexInstanceAttributes().GetAttribute<FVector2f>(CornerInstanceIDs[VertexIndex], MeshAttribute::VertexInstance::TextureCoordinate, UVLayerIndex) == MeshDescription->UVAttributes(UVLayerIndex).GetAttribute<FVector2f>(UVIndex + UVOffsets[UVLayerIndex], MeshAttribute::UV::UVCoordinate))
1323     Вызывает MeshDescription->SetTriangleUVIndices(NewTriangleID, UVIDs, UVLayerIndex)
1326   Обновляет CurrentVertexInstanceIndex операцией += с PolygonVertexCount
1330 Если (bBeginGetMeshEdgeIndexForPolygonCalled)
1332   Вызывает Mesh->EndGetMeshEdgeIndexForPolygon()
1336 Если (MeshType == EMeshType::Skinned)
1338   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Interchange_ImportSkin)
1339   Объявляет — FSkeletalMeshAttributes SkeletalMeshAttributes(*MeshDescription);
1340   Вызывает SkeletalMeshAttributes.Register(true)
1343   Вызывает GetVertexAttributeFromMeshVertexColor(*MeshDescription, Mesh)
1345   Объявляет — using namespace UE::AnimationCore;
1346   Объявляет — TMap<FVertexID, TArray<FBoneWeight>> RawBoneWeights;
1349   Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = SkeletalMeshAttributes.GetVertexSkinWeights();
1351   Объявляет — FbxSkin* Skin = (FbxSkin*)Mesh->GetDeformer(0, FbxDeformer::eSkin);
1352   Если (!ensure(Skin))
1355     Возвращает false
1357   Объявляет — const int32 ClusterCount = Skin->GetClusterCount();
1358   Объявляет — TArray<FbxNode*> SortedJoints;
1359   Вызывает SortedJoints.Reserve(ClusterCount)
1360   Вызывает OutJointUniqueNames.Reserve(ClusterCount)
1362   Цикл — for (int32 ClusterIndex = 0; ClusterIndex < ClusterCount; ClusterIndex++)
1364     Объявляет — FbxCluster* Cluster = Skin->GetCluster(ClusterIndex);
1368     Если (!Cluster || (FCStringAnsi::Strcmp(Cluster->GetUserDataID(), "Maya_ClusterHint") == 0 && FCStringAnsi::Strcmp(Cluster->GetUserData(), "CompensationCluster") == 0))
1370       Переходит к следующей итерации — continue;
1373     Объявляет — FbxNode* Link = Cluster->GetLink();
1375     Объявляет — int32 BoneIndex = -1;
1376     Если (!SortedJoints.Find(Link, BoneIndex))
1378       Записывает в BoneIndex значение SortedJoints.Add(Link)
1379       Объявляет — FString JointNodeUniqueID = Parser.GetFbxHelper()->GetFbxObjectName(Link, true);
1380       Вызывает OutJointUniqueNames.Add(JointNodeUniqueID)
1384     Объявляет — int32 ControlPointIndicesCount = Cluster->GetControlPointIndicesCount();
1385     Объявляет — int32* ControlPointIndices = Cluster->GetControlPointIndices();
1386     Объявляет — double* Weights = Cluster->GetControlPointWeights();
1389     Цикл — for (int32 ControlPointIndex = 0; ControlPointIndex < ControlPointIndicesCount; ++ControlPointIndex)
1391       Объявляет — FVertexID VertexID(ControlPointIndices[ControlPointIndex] + VertexOffset);
1392       Если (!ensure(MeshDescription->IsVertexValid(VertexID)))
1395         Переходит к следующей итерации — continue;
1397       Объявляет — float Weight = static_cast<float>(Weights[ControlPointIndex]);
1399       Объявляет — TArray<FBoneWeight> *BoneWeights = RawBoneWeights.Find(VertexID);
1400       Если (BoneWeights)
1403         Объявляет — bool bShouldAdd = true;
1404         Цикл — for (int32 WeightIndex = 0; WeightIndex < BoneWeights->Num(); WeightIndex++)
1406           Объявляет — FBoneWeight &BoneWeight = (*BoneWeights)[WeightIndex];
1407           Если (BoneWeight.GetBoneIndex() == BoneIndex)
1409             Если (BoneWeight.GetWeight() < Weight)
1411               Вызывает BoneWeight.SetWeight(Weight)
1413             Записывает в bShouldAdd значение false
1414             Выходит из ближайшего цикла или switch — break;
1417         Если (bShouldAdd)
1419           Вызывает BoneWeights->Add(FBoneWeight(BoneIndex, Weight))
1422       Иначе
1424         Вызывает RawBoneWeights.Add(VertexID).Add(FBoneWeight(BoneIndex, Weight))
1430   Перебор — for (const TTuple<FVertexID, TArray<FBoneWeight>> &Item: RawBoneWeights)
1432     Вызывает VertexSkinWeights.Set(Item.Key, Item.Value)
1436 Вызывает MeshDescription->ResumeVertexInstanceIndexing()
1437 Вызывает MeshDescription->ResumeEdgeIndexing()
1438 Вызывает MeshDescription->ResumePolygonIndexing()
1439 Вызывает MeshDescription->ResumePolygonGroupIndexing()
1440 Вызывает MeshDescription->ResumeUVIndexing()
1443 Объявляет — TArray<FPolygonGroupID> EmptyPolygonGroups;
1444 Перебор — for (const FPolygonGroupID PolygonGroupID : MeshDescription->PolygonGroups().GetElementIDs())
1446   Если (MeshDescription->GetNumPolygonGroupTriangles(PolygonGroupID) == 0)
1448     Вызывает EmptyPolygonGroups.Add(PolygonGroupID)
1451 Если (EmptyPolygonGroups.Num() > 0)
1453   Перебор — for (const FPolygonGroupID PolygonGroupID : EmptyPolygonGroups)
1455     Вызывает MeshDescription->DeletePolygonGroup(PolygonGroupID)
1457   Объявляет — FElementIDRemappings OutRemappings;
1458   Вызывает MeshDescription->Compact(OutRemappings)
1462 Вызывает FBXUVs.Cleanup()
1464 Если (!bHasNonDegeneratePolygons)
1470 Возвращает bHasNonDegeneratePolygons
```

<a id="sym-415637"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxMesh::__anon9eebd7660202

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 634 · function

```
UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxMesh::__anon9eebd7660202(const FString& MaterialName, const FString& MaterialUid, const int32 MeshMaterialIndex)
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — [&MaterialNames, &MaterialRemap]
635 Записывает в MaterialRemap[MeshMaterialIndex] значение MaterialNames.Add(*MaterialName)
```

<a id="sym-415638"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::IsOddNegativeScale

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1473 · function

```
bool UE::Interchange::Private::FMeshDescriptionImporter::IsOddNegativeScale(FbxAMatrix & TotalMatrix)
```

AST · строки 1473–1483

```
1475 Объявляет — FbxVector4 Scale = TotalMatrix.GetS();
1476 Объявляет — int32 NegativeNum = 0;
1478 Если (Scale[0] < 0)
1478   Операция — NegativeNum++
1479 Если (Scale[1] < 0)
1479   Операция — NegativeNum++
1480 Если (Scale[2] < 0)
1480   Операция — NegativeNum++
1482 Возвращает NegativeNum == 1 || NegativeNum == 3
```

<a id="sym-415639"></a>

## UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayloadInternal

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1489 · function

```
bool UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayloadInternal(FFbxParser & Parser,const FTransform & MeshGlobalTransform,FMeshDescription & OutMeshDescription,TArray<FString> & OutJointNames)
```

AST · строки 1489–1545

```
1494 Если (!ensure(SDKScene != nullptr))
1496   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
1497   Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetMeshUniqueID(Mesh)
1498   Записывает в Message->Text значение LOCTEXT("FetchMeshPayloadInternal_FBXSceneNull_Mesh", "Cannot fetch FBX mesh payload because the FBX scene is null.")
1499   Возвращает false
1502 Если (!ensure(Mesh != nullptr))
1504   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
1505   Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetMeshUniqueID(Mesh)
1506   Записывает в Message->Text значение LOCTEXT("FetchMeshPayloadInternal_FBXMeshNull", "Cannot fetch FBX mesh payload because the FBX mesh is null.")
1507   Возвращает false
1510 Если (!ensure(SDKGeometryConverter != nullptr))
1512   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
1513   Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetMeshUniqueID(Mesh)
1514   Записывает в Message->Text значение LOCTEXT("FetchMeshPayloadInternal_FBXConverterNull", "Cannot fetch FBX mesh payload because the FBX geometry converter is null.")
1515   Возвращает false
1518 Если (bIsSkinnedMesh)
1520   Объявляет — FSkeletalMeshAttributes SkeletalMeshAttribute(OutMeshDescription);
1521   Вызывает SkeletalMeshAttribute.Register()
1522   Объявляет — FMeshDescriptionImporter MeshDescriptionImporter(Parser, &OutMeshDescription, SDKScene, SDKGeometryConverter);
1523   Если (!MeshDescriptionImporter.FillSkinnedMeshDescriptionFromFbxMesh(Mesh, MeshGlobalTransform, OutJointNames))
1525     Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
1526     Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetMeshUniqueID(Mesh)
1527     Записывает в Message->Text значение LOCTEXT("SkinnedMeshDescriptionError", "Cannot fetch skinned mesh payload because there was an error when creating the MeshDescription.")
1528     Возвращает false
1531 Иначе
1533   Объявляет — FStaticMeshAttributes StaticMeshAttribute(OutMeshDescription);
1534   Вызывает StaticMeshAttribute.Register()
1535   Объявляет — FMeshDescriptionImporter MeshDescriptionImporter(Parser, &OutMeshDescription, SDKScene, SDKGeometryConverter);
1536   Если (!MeshDescriptionImporter.FillStaticMeshDescriptionFromFbxMesh(Mesh, MeshGlobalTransform))
1538     Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
1539     Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetMeshUniqueID(Mesh)
1540     Записывает в Message->Text значение LOCTEXT("StaticMeshDescriptionError", "Cannot fetch static mesh payload because there was an error when creating the MeshDescription.")
1541     Возвращает false
1544 Возвращает true
```

<a id="sym-415640"></a>

## UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1547 · function

```
bool UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayloadToFile(FFbxParser & Parser,const FTransform & MeshGlobalTransform,const FString & PayloadFilepath)
```

AST · строки 1547–1574

```
1549 Объявляет — FMeshDescription MeshDescription;
1550 Объявляет — TArray<FString> JointNames;
1551 Если (!FetchMeshPayloadInternal(Parser, MeshGlobalTransform, MeshDescription, JointNames))
1553   Возвращает false
1558 Объявляет — FLargeMemoryWriter Ar;
1559 Вызывает MeshDescription.Serialize(Ar)
1561 Операция — Ar << bIsSkinnedMesh
1562 Если (bIsSkinnedMesh)
1565   Операция — Ar << JointNames
1567 Объявляет — uint8* ArchiveData = Ar.GetData();
1568 Объявляет — int64 ArchiveSize = Ar.TotalSize();
1569 Объявляет — TArray64<uint8> Buffer(ArchiveData, ArchiveSize);
1570 Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
1573 Возвращает true
```

<a id="sym-415641"></a>

## UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1576 · function

```
bool UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayload(FFbxParser & Parser,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

AST · строки 1576–1583

```
1578 Если (FetchMeshPayloadInternal(Parser, MeshGlobalTransform, OutMeshPayloadData.MeshDescription, OutMeshPayloadData.JointNames))
1580   Возвращает true
1582 Возвращает false
```

<a id="sym-415642"></a>

## UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayloadInternal

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1588 · function

```
bool UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayloadInternal(FFbxParser & Parser,const FTransform & MeshGlobalTransform,FMeshDescription & OutMorphTargetMeshDescription)
```

AST · строки 1588–1629

```
1592 Если (!ensure(SDKScene != nullptr))
1594   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
1595   Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetMeshUniqueID(Shape)
1596   Записывает в Message->Text значение LOCTEXT("FetchMorphTargetMeshPayloadInternal_FBXSceneNull_Mesh", "Cannot fetch FBX mesh morph shape payload because the FBX scene is null.")
1597   Возвращает false
1600 Если (!ensure(SDKGeometryConverter != nullptr))
1602   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
1603   Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetMeshUniqueID(Shape)
1604   Записывает в Message->Text значение LOCTEXT("FetchMorphTargetMeshPayloadInternal_FBXConverterNull", "Cannot fetch FBX mesh morph shape payload because the FBX geometry converter is null.")
1605   Возвращает false
1608 Если (!ensure(Shape))
1610   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
1611   Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetMeshUniqueID(Shape)
1612   Записывает в Message->Text значение LOCTEXT("FetchMorphTargetMeshPayloadInternal_FBXMeshNull", "Cannot fetch FBX mesh morph shape payload because the FBX shape is null.")
1613   Возвращает false
1617 Объявляет — FStaticMeshAttributes StaticMeshAttribute(OutMorphTargetMeshDescription);
1618 Вызывает StaticMeshAttribute.Register()
1619 Объявляет — FMeshDescriptionImporter MeshDescriptionImporter(Parser, &OutMorphTargetMeshDescription, SDKScene, SDKGeometryConverter);
1620 Если (!MeshDescriptionImporter.FillMeshDescriptionFromFbxShape(Shape, MeshGlobalTransform))
1622   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
1623   Записывает в Message->InterchangeKey значение Parser.GetFbxHelper()->GetMeshUniqueID(Shape)
1624   Записывает в Message->Text значение LOCTEXT("MeshDescriptionMorphTargetError", "Unable to create MeshDescription from FBX morph target.")
1626   Возвращает false
1628 Возвращает true
```

<a id="sym-415643"></a>

## UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1631 · function

```
bool UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayloadToFile(FFbxParser & Parser,const FTransform & MeshGlobalTransform,const FString & PayloadFilepath)
```

AST · строки 1631–1648

```
1633 Объявляет — FMeshDescription MorphTargetMeshDescription;
1634 Если (!FetchMeshPayloadInternal(Parser, MeshGlobalTransform, MorphTargetMeshDescription))
1636   Возвращает false
1640 Объявляет — FLargeMemoryWriter Ar;
1641 Вызывает MorphTargetMeshDescription.Serialize(Ar)
1642 Объявляет — uint8* ArchiveData = Ar.GetData();
1643 Объявляет — int64 ArchiveSize = Ar.TotalSize();
1644 Объявляет — TArray64<uint8> Buffer(ArchiveData, ArchiveSize);
1645 Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
1647 Возвращает true
```

<a id="sym-415644"></a>

## UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1651 · function

```
bool UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayload(FFbxParser & Parser,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

Возвращает результат FetchMeshPayloadInternal с аргументами Parser, MeshGlobalTransform, OutMeshPayloadData.MeshDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1651–1654

```
1653 Возвращает FetchMeshPayloadInternal(Parser, MeshGlobalTransform, OutMeshPayloadData.MeshDescription)
```

<a id="sym-415645"></a>

## UE::Interchange::Private::GetMaterialIndex

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1659 · function

```
void UE::Interchange::Private::GetMaterialIndex(FbxMesh * Mesh,TArray<int32> & MaterialIndexes)
```

AST · строки 1659–1686

```
1661 Объявляет — int32 PolygonCount = Mesh->GetPolygonCount();
1662 Если (FbxGeometryElementMaterial* GeometryElementMaterial = Mesh->GetElementMaterial())
1664   Объявляет — FbxLayerElementArrayTemplate<int32>& IndexArray = GeometryElementMaterial->GetIndexArray();
1665   Вызывает MaterialIndexes.Reset()
1666   Выбор ветви — switch (GeometryElementMaterial->GetMappingMode())
1668     Ветка FbxGeometryElement::eByPolygon
1670       Если (IndexArray.GetCount() == PolygonCount)
1672         Цикл — for (int i = 0; i < PolygonCount; ++i)
1674           Вызывает MaterialIndexes.AddUnique(IndexArray.GetAt(i))
1678       Выходит из ближайшего цикла или switch — break;
1679     Ветка FbxGeometryElement::eAllSame
1681       Вызывает MaterialIndexes.AddUnique(IndexArray.GetAt(0))
1683       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-415646"></a>

## UE::Interchange::Private::FFbxMesh::AddAllMeshes

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1688 · function

```
void UE::Interchange::Private::FFbxMesh::AddAllMeshes(FbxScene * SDKScene,FbxGeometryConverter * SDKGeometryConverter,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts)
```

AST · строки 1688–1998

```
1690 Объявляет — int32 GeometryCount = SDKScene->GetGeometryCount();
1693 Объявляет — TArray<FbxMesh*> ToTriangulateMeshes;
1694 Вызывает ToTriangulateMeshes.Reserve(GeometryCount)
1695 Цикл — for (int32 GeometryIndex = 0; GeometryIndex < GeometryCount; ++GeometryIndex)
1697   Объявляет — FbxGeometry* Geometry = SDKScene->GetGeometry(GeometryIndex);
1698   Если (Geometry->GetAttributeType() != FbxNodeAttribute::eMesh)
1700     Переходит к следующей итерации — continue;
1702   Объявляет — FbxMesh* Mesh = static_cast<FbxMesh*>(Geometry);
1703   Если (!Mesh)
1705     Переходит к следующей итерации — continue;
1707   Если (!Mesh->IsTriangleMesh())
1709     Вызывает ToTriangulateMeshes.Add(Mesh)
1712 Перебор — for (FbxMesh* ToTriangulateMesh : ToTriangulateMeshes)
1715   Объявляет — int32 LayerSmoothingCount = ToTriangulateMesh->GetLayerCount(FbxLayerElement::eSmoothing);
1716   Цикл — for (int32 SmoothingLayerIndex = 0; SmoothingLayerIndex < LayerSmoothingCount; SmoothingLayerIndex++)
1718     Объявляет — FbxLayerElementSmoothing const* SmoothingInfoTmp = ToTriangulateMesh->GetLayer(SmoothingLayerIndex)->GetSmoothing();
1719     Если (SmoothingInfoTmp && SmoothingInfoTmp->GetMappingMode() != FbxLayerElement::eByPolygon)
1721       Вызывает SDKGeometryConverter->ComputePolygonSmoothingFromEdgeSmoothing(ToTriangulateMesh, SmoothingLayerIndex)
1724   Объявляет — const bool bReplace = true;
1725   Вызывает SDKGeometryConverter->Triangulate(ToTriangulateMesh, bReplace)
1729 Записывает в GeometryCount значение SDKScene->GetGeometryCount()
1730 Цикл — for (int32 GeometryIndex = 0; GeometryIndex < GeometryCount; ++GeometryIndex)
1732   Объявляет — FbxGeometry* Geometry = SDKScene->GetGeometry(GeometryIndex);
1733   Если (Geometry->GetAttributeType() != FbxNodeAttribute::eMesh)
1735     Переходит к следующей итерации — continue;
1737   Объявляет — FbxMesh* Mesh = static_cast<FbxMesh*>(Geometry);
1738   Если (!Mesh)
1740     Переходит к следующей итерации — continue;
1743   Объявляет — FString MeshName = Parser.GetFbxHelper()->GetMeshName(Mesh);
1744   Объявляет — FString MeshUniqueID = Parser.GetFbxHelper()->GetMeshUniqueID(Mesh);
1745   Если (!Mesh->IsTriangleMesh())
1748     Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
1749     Записывает в Message->Text значение FText::Format(LOCTEXT("InterchangeFbxSdkMeshTriangulationError", "Fbx sdk is unable to triangulate mesh '{0}': it will be omitted."), FText::FromString(MeshName))
1750     Переходит к следующей итерации — continue;
1753   Объявляет — const UInterchangeMeshNode* ExistingMeshNode = Cast<UInterchangeMeshNode>(NodeContainer.GetNode(MeshUniqueID));
1754   Объявляет — UInterchangeMeshNode* MeshNode = nullptr;
1755   Если (ExistingMeshNode)
1758     Переходит к следующей итерации — continue;
1761   Записывает в MeshNode значение CreateMeshNode(NodeContainer, MeshName, MeshUniqueID)
1763   Вызывает ProcessCustomAttributes(Parser, Mesh, MeshNode)
1765   Если (Geometry->GetDeformerCount(FbxDeformer::eSkin) > 0)
1767     Если (ExtractSkinnedMeshNodeJoints(SDKScene, NodeContainer, Mesh, MeshNode))
1770       Вызывает MeshNode->SetSkinnedMesh(true)
1774   Вызывает Mesh->ComputeBBox()
1775   Объявляет — const int32 MeshVertexCount = Mesh->GetControlPointsCount();
1776   Вызывает MeshNode->SetCustomVertexCount(MeshVertexCount)
1777   Объявляет — const int32 MeshPolygonCount = Mesh->GetPolygonCount();
1778   Вызывает MeshNode->SetCustomPolygonCount(MeshPolygonCount)
1779   Объявляет — const FBox MeshBoundingBox = FBox(FFbxConvert::ConvertPos<FVector>(Mesh->BBoxMin.Get()), FFbxConvert::ConvertPos<FVector>(Mesh->BBoxMax.Get()));
1780   Вызывает MeshNode->SetCustomBoundingBox(MeshBoundingBox)
1781   Объявляет — const bool bMeshHasVertexNormal = Mesh->GetElementNormalCount() > 0;
1782   Вызывает MeshNode->SetCustomHasVertexNormal(bMeshHasVertexNormal)
1783   Объявляет — const bool bMeshHasVertexBinormal = Mesh->GetElementBinormalCount() > 0;
1784   Вызывает MeshNode->SetCustomHasVertexBinormal(bMeshHasVertexBinormal)
1785   Объявляет — const bool bMeshHasVertexTangent = Mesh->GetElementTangentCount() > 0;
1786   Вызывает MeshNode->SetCustomHasVertexTangent(bMeshHasVertexTangent)
1787   Объявляет — const bool bMeshHasSmoothGroup = Mesh->GetElementSmoothingCount() > 0;
1788   Вызывает MeshNode->SetCustomHasSmoothGroup(bMeshHasSmoothGroup)
1789   Объявляет — const bool bMeshHasVertexColor = Mesh->GetElementVertexColorCount() > 0;
1790   Вызывает MeshNode->SetCustomHasVertexColor(bMeshHasVertexColor)
1791   Объявляет — const int32 MeshUVCount = Mesh->GetElementUVCount();
1792   Вызывает MeshNode->SetCustomUVCount(MeshUVCount)
1795   Вызывает ExtractMeshMaterials(Parser, Mesh, Mesh->GetNode(), [&MeshNode](const FString& MaterialName, const FString& MaterialUid, const int32 MeshMaterialIndex) { MeshNode->SetSlotMaterialDependencyUid(MaterialName, MaterialUid); })
1800   Объявляет — FString PayLoadKey = MeshUniqueID;
1801   Если (ensure(!PayloadContexts.Contains(PayLoadKey)))
1803     Объявляет — TSharedPtr<FMeshPayloadContext> GeoPayload = MakeShared<FMeshPayloadContext>();
1804     Записывает в GeoPayload->Mesh значение Mesh
1805     Записывает в GeoPayload->SDKScene значение SDKScene
1806     Записывает в GeoPayload->SDKGeometryConverter значение SDKGeometryConverter
1807     Записывает в GeoPayload->bIsSkinnedMesh значение MeshNode->IsSkinnedMesh()
1808     Вызывает PayloadContexts.Add(PayLoadKey, GeoPayload)
1810   Вызывает MeshNode->SetPayLoadKey(PayLoadKey, MeshNode->IsSkinnedMesh() ? EInterchangeMeshPayLoadType::SKELETAL : EInterchangeMeshPayLoadType::STATIC)
1812   Объявляет — int32 NumAnimations = SDKScene->GetSrcObjectCount<FbxAnimStack>();
1816   Объявляет — TMap<FString, FbxShape*> ShapeNameToFbxShape;
1817   Объявляет — const int32 MorphTargetCount = Geometry->GetDeformerCount(FbxDeformer::eBlendShape);
1819   Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < MorphTargetCount; ++MorphTargetIndex)
1821     Объявляет — FbxBlendShape* MorphTarget = (FbxBlendShape*)Geometry->GetDeformer(MorphTargetIndex, FbxDeformer::eBlendShape);
1822     Объявляет — const int32 MorphTargetChannelCount = MorphTarget->GetBlendShapeChannelCount();
1823     Объявляет — FString MorphTargetName = Parser.GetFbxHelper()->GetFbxObjectName(MorphTarget);
1825     Объявляет — const bool bMightBeBadMAXFile = (MorphTargetName == FString("Morpher"));
1826     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < MorphTargetChannelCount; ++ChannelIndex)
1828       Объявляет — FbxBlendShapeChannel* Channel = MorphTarget->GetBlendShapeChannel(ChannelIndex);
1829       Если (!Channel)
1831         Переходит к следующей итерации — continue;
1834       Объявляет — const int32 CurrentChannelMorphTargetCount = Channel->GetTargetShapeCount();
1835       Если (CurrentChannelMorphTargetCount == 0)
1837         Переходит к следующей итерации — continue;
1840       Объявляет — FString ChannelName = Parser.GetFbxHelper()->GetFbxObjectName(Channel);
1842       Если (ChannelName.StartsWith(MorphTargetName) && (ChannelName.Compare(MorphTargetName, ESearchCase::IgnoreCase) != 0))
1844         Вызывает ChannelName.RightInline(ChannelName.Len() - (MorphTargetName.Len() + 1), EAllowShrinking::No)
1846       Цикл — for (int32 ChannelMorphTargetIndex = 0; ChannelMorphTargetIndex < CurrentChannelMorphTargetCount; ++ChannelMorphTargetIndex)
1848         Объявляет — FbxShape* Shape = Channel->GetTargetShape(ChannelMorphTargetIndex);
1849         Объявляет — FString ShapeName;
1850         Если (CurrentChannelMorphTargetCount > 1)
1852           Записывает в ShapeName значение Parser.GetFbxHelper()->GetFbxObjectName(Shape)
1854         Иначе
1856           Если (bMightBeBadMAXFile)
1858             Записывает в ShapeName значение Parser.GetFbxHelper()->GetFbxObjectName(Shape)
1860           Иначе
1863             Записывает в ShapeName значение ChannelName
1867         Если (ShapeName.IsEmpty())
1869           Записывает в ShapeName значение TEXT("MorphTarget_") + FString::FromInt(ChannelIndex) + TEXT("_") + FString::FromInt(ChannelMorphTargetIndex)
1872         Объявляет — static const FString NameClash = "_ncl_";
1874         Если (ShapeNameToFbxShape.Contains(ShapeName))
1876           Объявляет — int32 UniqueId = 1;
1877           Объявляет — FString UniqueShapeName;
1878           Тело цикла — do
1880             Записывает в UniqueShapeName значение ShapeName + NameClash + FString::FromInt(UniqueId++)
1878           Условие продолжения — (ShapeNameToFbxShape.Contains(UniqueShapeName))
1884           Вызывает UE_LOGF(LogInterchangeFbxParser, Warning, "Duplicate morph target channel name '%ls' found in FBX file. It will be imported as '%ls'.", *ShapeName, *UniqueShapeName)
1888           Записывает в ShapeName значение UniqueShapeName
1890         Вызывает ensure(!ShapeNameToFbxShape.Contains(ShapeName))
1892         Вызывает ShapeNameToFbxShape.Add(ShapeName, Shape)
1893         Объявляет — FString MorphTargetAttributeName = Parser.GetFbxHelper()->GetMeshName(Shape);
1894         Объявляет — FString MorphTargetUniqueID = Parser.GetFbxHelper()->GetMeshUniqueID(Shape);
1895         Объявляет — const UInterchangeMeshNode* ExistingMorphTargetNode = Cast<const UInterchangeMeshNode>(NodeContainer.GetNode(MorphTargetUniqueID));
1896         Если (ExistingMorphTargetNode)
1898           Объявляет — int32 UniqueId = 1;
1899           Цикл с условием — while (ExistingMorphTargetNode)
1901             Записывает в MorphTargetUniqueID значение Parser.GetFbxHelper()->GetMeshUniqueID(Shape) + NameClash + FString::FromInt(UniqueId++)
1902             Записывает в ExistingMorphTargetNode значение Cast<const UInterchangeMeshNode>(NodeContainer.GetNode(MorphTargetUniqueID))
1906         Если (!ExistingMorphTargetNode)
1908           Объявляет — UInterchangeMeshNode* MorphTargetNode = CreateMeshNode(NodeContainer, MorphTargetAttributeName, MorphTargetUniqueID);
1909           Объявляет — const bool bIsMorphTarget = true;
1910           Вызывает MorphTargetNode->SetMorphTarget(bIsMorphTarget)
1911           Вызывает MorphTargetNode->SetMorphTargetName(ShapeName)
1914           Вызывает MeshNode->SetMorphTargetDependencyUid(MorphTargetUniqueID)
1916           Объявляет — FString MorphTargetPayLoadKey = MorphTargetUniqueID;
1917           Если (ensure(!PayloadContexts.Contains(MorphTargetPayLoadKey)))
1919             Объявляет — TSharedPtr<FMorphTargetPayloadContext> GeoPayload = MakeShared<FMorphTargetPayloadContext>();
1920             Записывает в GeoPayload->Shape значение Shape
1921             Записывает в GeoPayload->SDKScene значение SDKScene
1922             Записывает в GeoPayload->SDKGeometryConverter значение SDKGeometryConverter
1923             Вызывает PayloadContexts.Add(MorphTargetPayLoadKey, GeoPayload)
1925           Вызывает MorphTargetNode->SetPayLoadKey(MorphTargetPayLoadKey, EInterchangeMeshPayLoadType::MORPHTARGET)
1929       Объявляет — FbxShape* Shape = Channel->GetTargetShape(0);
1930       Объявляет — FString MorphTargetUniqueID = Parser.GetFbxHelper()->GetMeshUniqueID(Shape);
1931       Цикл — for (int32 AnimationIndex = 0; AnimationIndex < NumAnimations; AnimationIndex++)
1933         Объявляет — FbxAnimStack* AnimStack = (FbxAnimStack*)SDKScene->GetSrcObject<FbxAnimStack>(AnimationIndex);
1934         Если (AnimStack)
1936           Объявляет — FbxAnimLayer* AnimLayer = (FbxAnimLayer*)AnimStack->GetMember(0);
1938           Объявляет — FbxAnimCurve* Curve = Mesh->GetShapeChannel(MorphTargetIndex, ChannelIndex, AnimLayer);
1939           Если (Curve && Curve->KeyGetCount() > 0)
1941             Объявляет — FbxTimeSpan TimeInterval;
1942             Вызывает Curve->GetTimeInterval(TimeInterval)
1943             Если (CurrentChannelMorphTargetCount == 1)
1945               Вызывает MorphTargetAnimationsBuildingData.Add(FMorphTargetAnimationBuildingData(TimeInterval.GetStart().GetSecondDouble() , TimeInterval.GetStop().GetSecondDouble() , MeshNode , GeometryIndex , AnimationIndex , AnimLayer , MorphTargetIndex , ChannelIndex , MorphTargetUniqueID))
1955             Иначе
1957               Объявляет — TArray<FString> InbetweenCurveNames;
1958               Вызывает InbetweenCurveNames.Reserve(CurrentChannelMorphTargetCount)
1962               Вызывает InbetweenCurveNames.Add(ChannelName)
1965               Объявляет — int32 InbetweenCount = CurrentChannelMorphTargetCount - 1;
1967               Объявляет — TArrayView<double> FbxInbetweenFullWeights = { Channel->GetTargetShapeFullWeights(), InbetweenCount };
1969               Объявляет — TArray<float> InbetweenFullWeights;
1970               Вызывает InbetweenFullWeights.Reserve(InbetweenCount)
1972               Вызывает Algo::Transform(FbxInbetweenFullWeights, InbetweenFullWeights, [](double Input) { return Input * 0.01f; })
1975               Цикл — for (int32 InbetweenIndex = 0; InbetweenIndex < InbetweenCount; ++InbetweenIndex)
1977                 Объявляет — FbxShape* InbetweenShape = Channel->GetTargetShape(InbetweenIndex);
1978                 Вызывает InbetweenCurveNames.Add(Parser.GetFbxHelper()->GetFbxObjectName(InbetweenShape))
1980               Вызывает MorphTargetAnimationsBuildingData.Add(FMorphTargetAnimationBuildingData(TimeInterval.GetStart().GetSecondDouble() , TimeInterval.GetStop().GetSecondDouble() , MeshNode , GeometryIndex , AnimationIndex , AnimLayer , MorphTargetIndex , ChannelIndex , MorphTargetUniqueID , InbetweenCurveNames , InbetweenFullWeights))
```

<a id="sym-415647"></a>

## UE::Interchange::Private::FFbxMesh::AddAllMeshes::__anon9eebd7660302

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1796 · function

```
UE::Interchange::Private::FFbxMesh::AddAllMeshes::__anon9eebd7660302(const FString& MaterialName, const FString& MaterialUid, const int32 MeshMaterialIndex)
```

Лямбда AST · строки 1796–1798

```
1795 Захват лямбды — [&MeshNode]
1797 Вызывает MeshNode->SetSlotMaterialDependencyUid(MaterialName, MaterialUid)
```

<a id="sym-415648"></a>

## UE::Interchange::Private::FFbxMesh::AddAllMeshes::__anon9eebd7660402

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 1972 · function

```
UE::Interchange::Private::FFbxMesh::AddAllMeshes::__anon9eebd7660402(double Input)
```

Лямбда AST · строки 1972–1972

```
1972 Захват лямбды — []
1972 Возвращает Input * 0.01f
```

<a id="sym-415649"></a>

## UE::Interchange::Private::AcquireBindPoseMatrix

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 2000 · function

```
bool UE::Interchange::Private::AcquireBindPoseMatrix(FbxPose * CurrentPose,FbxAMatrix & GlobalBindPoseJointMatrix,FbxNode * Joint)
```

AST · строки 2000–2018

```
2002 Если (!CurrentPose || !Joint)
2004   Возвращает false
2007 Объявляет — int32 PoseLinkIndex = CurrentPose->Find(Joint);
2008 Если (PoseLinkIndex >= 0)
2010   Если (!CurrentPose->IsLocalMatrix(PoseLinkIndex))
2012     Объявляет — FbxMatrix NoneAffineMatrix = CurrentPose->GetMatrix(PoseLinkIndex);
2013     Записывает в GlobalBindPoseJointMatrix значение *(FbxAMatrix*)(double*)&NoneAffineMatrix
2014     Возвращает true
2017 Возвращает false
```

<a id="sym-415650"></a>

## UE::Interchange::Private::RetrievePoseFromBindPose

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 2020 · function

```
bool UE::Interchange::Private::RetrievePoseFromBindPose(FbxNode * Joint,FbxAMatrix & GlobalBindPoseJointMatrix)
```

AST · строки 2020–2107

```
2022 Если (!Joint)
2024   Возвращает false
2027 Объявляет — FbxScene* SDKScene = Joint->GetScene();
2028 Если (!SDKScene)
2030   Возвращает false
2033 Объявляет — const int32 PoseCount = SDKScene->GetPoseCount();
2034 Цикл — for (int32 PoseIndex = 0; PoseIndex < PoseCount; PoseIndex++)
2036   Объявляет — FbxPose* CurrentPose = SDKScene->GetPose(PoseIndex);
2039   Если (CurrentPose && CurrentPose->IsBindPose())
2041     Объявляет — FString PoseName = CurrentPose->GetName();
2043     Объявляет — FbxStatus Status;
2045     Объявляет — FbxArray<FbxNode*> pMissingAncestors, pMissingDeformers, pMissingDeformersAncestors, pWrongMatrices;
2047     Если (CurrentPose->IsValidBindPoseVerbose(Joint, pMissingAncestors, pMissingDeformers, pMissingDeformersAncestors, pWrongMatrices, 0.0001, &Status))
2049       Если (AcquireBindPoseMatrix(CurrentPose, GlobalBindPoseJointMatrix, Joint))
2051         Возвращает true
2054     Иначе
2058       Цикл — for (int i = 0; i < pMissingAncestors.GetCount(); i++)
2060         Объявляет — FbxAMatrix mat = pMissingAncestors.GetAt(i)->EvaluateGlobalTransform(FBXSDK_TIME_ZERO);
2061         Вызывает CurrentPose->Add(pMissingAncestors.GetAt(i), mat)
2064       Вызывает pMissingAncestors.Clear()
2065       Вызывает pMissingDeformers.Clear()
2066       Вызывает pMissingDeformersAncestors.Clear()
2067       Вызывает pWrongMatrices.Clear()
2070       Если (CurrentPose->IsValidBindPose(Joint))
2072         Если (AcquireBindPoseMatrix(CurrentPose, GlobalBindPoseJointMatrix, Joint))
2074           Возвращает true
2077       Иначе
2080         Объявляет — FbxNode* ParentNode = Joint->GetParent();
2081         Цикл с условием — while (ParentNode)
2083           Объявляет — FbxNodeAttribute* Attr = ParentNode->GetNodeAttribute();
2084           Если (Attr && Attr->GetAttributeType() == FbxNodeAttribute::eNull)
2087             Выходит из ближайшего цикла или switch — break;
2091           Записывает в ParentNode значение ParentNode->GetParent()
2094         Если (ParentNode && CurrentPose->IsValidBindPose(ParentNode))
2096           Если (AcquireBindPoseMatrix(CurrentPose, GlobalBindPoseJointMatrix, Joint))
2098             Возвращает true
2106 Возвращает false
```

<a id="sym-415651"></a>

## UE::Interchange::Private::FFbxMesh::GetGlobalJointBindPoseTransform

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 2109 · function

```
bool UE::Interchange::Private::FFbxMesh::GetGlobalJointBindPoseTransform(FFbxParser * Parser,FbxScene * SDKScene,FbxNode * Joint,FFbxJointMeshBindPoseGenerator & FbxJointMeshBindPoseGenerator,FbxAMatrix & GlobalBindPoseJointMatrix,TMap<FString,FMatrix> & MeshIdToGlobalBindPoseJointMap,TMap<FString,FMatrix> & MeshIdToGlobalBindPoseReferenceMap,bool & bBadBindPoseMessageDisplay,const bool bIsOriginalJoint,const FbxAMatrix & JointOrientationMatrix)
```

AST · строки 2109–2159

```
2113 Объявляет — FbxManager* SDKManager = SDKScene->GetFbxManager();
2115 Записывает в GlobalBindPoseJointMatrix значение FbxJointMeshBindPoseGenerator.GetBindPoseFbxAMatrix(Joint, GlobalBindPoseJointMatrix)
2116 Записывает в MeshIdToGlobalBindPoseReferenceMap значение FbxJointMeshBindPoseGenerator.GetMeshIdToGlobalBindPoseReferenceMap(Joint)
2117 Записывает в MeshIdToGlobalBindPoseJointMap значение FbxJointMeshBindPoseGenerator.GetMeshIdToGlobalBindPoseJointMap(Joint)
2119 Если (MeshIdToGlobalBindPoseReferenceMap.Num() > 0)
2121   Возвращает true
2125 Если (!(Joint->GetMesh() && Joint->GetMesh()->GetDeformerCount(FbxDeformer::eSkin) > 0))
2127   Возвращает false
2130 Объявляет — bool bRetrieveBindPoseResult = RetrievePoseFromBindPose(Joint, GlobalBindPoseJointMatrix);
2132 Если (!bRetrieveBindPoseResult)
2135   Объявляет — const int32 PoseCount = SDKScene->GetPoseCount();
2136   Цикл — for (int32 PoseIndex = PoseCount - 1; PoseIndex >= 0; --PoseIndex)
2138     Объявляет — FbxPose* CurrentPose = SDKScene->GetPose(PoseIndex);
2141     Если (CurrentPose && CurrentPose->IsBindPose())
2143       Вызывает SDKScene->RemovePose(PoseIndex)
2144       Вызывает CurrentPose->Destroy()
2148   Вызывает SDKManager->CreateMissingBindPoses(SDKScene)
2149   Записывает в bRetrieveBindPoseResult значение RetrievePoseFromBindPose(Joint, GlobalBindPoseJointMatrix)
2153 Если (bRetrieveBindPoseResult && bIsOriginalJoint)
2155   Записывает в GlobalBindPoseJointMatrix значение GlobalBindPoseJointMatrix * JointOrientationMatrix
2158 Возвращает bRetrieveBindPoseResult
```

<a id="sym-415652"></a>

## UE::Interchange::Private::FFbxMesh::ExtractSkinnedMeshNodeJoints

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 2161 · function

```
bool UE::Interchange::Private::FFbxMesh::ExtractSkinnedMeshNodeJoints(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,FbxMesh * Mesh,UInterchangeMeshNode * MeshNode)
```

AST · строки 2161–2204

```
2163 Объявляет — bool bFoundValidJoint = false;
2164 Объявляет — TArray<FString> JointNodeUniqueIDs;
2166 Объявляет — const int32 SkinDeformerCount = Mesh->GetDeformerCount(FbxDeformer::eSkin);
2167 Цикл — for (int32 DeformerIndex = 0; DeformerIndex < SkinDeformerCount; DeformerIndex++)
2169   Объявляет — FbxSkin* Skin = (FbxSkin*)Mesh->GetDeformer(DeformerIndex, FbxDeformer::eSkin);
2170   Если (!ensure(Skin))
2172     Переходит к следующей итерации — continue;
2174   Объявляет — const int32 ClusterCount = Skin->GetClusterCount();
2175   Вызывает JointNodeUniqueIDs.Reserve(JointNodeUniqueIDs.Num() + ClusterCount)
2176   Цикл — for (int32 ClusterIndex = 0; ClusterIndex < ClusterCount; ClusterIndex++)
2178     Объявляет — FbxCluster* Cluster = Skin->GetCluster(ClusterIndex);
2182     Если (!Cluster || (FCStringAnsi::Strcmp(Cluster->GetUserDataID(), "Maya_ClusterHint") == 0 && FCStringAnsi::Strcmp(Cluster->GetUserData(), "CompensationCluster") == 0))
2184       Переходит к следующей итерации — continue;
2186     Объявляет — FbxNode* Link = Cluster->GetLink();
2187     Если (!Link)
2189       Переходит к следующей итерации — continue;
2191     Записывает в bFoundValidJoint значение true
2193     Объявляет — FString JointNodeUniqueID = Parser.GetFbxHelper()->GetFbxNodeHierarchyName(Link);
2196     Если (!JointNodeUniqueIDs.Contains(JointNodeUniqueID))
2198       Вызывает JointNodeUniqueIDs.Add(JointNodeUniqueID)
2199       Вызывает MeshNode->SetSkeletonDependencyUid(JointNodeUniqueID)
2203 Возвращает bFoundValidJoint
```

<a id="sym-415653"></a>

## UE::Interchange::Private::FFbxMesh::CreateMeshNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 2206 · function

```
UInterchangeMeshNode * UE::Interchange::Private::FFbxMesh::CreateMeshNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeName,const FString & NodeUniqueID)
```

AST · строки 2206–2221

```
2208 Объявляет — FString DisplayLabel(NodeName);
2209 Объявляет — FString NodeUid(NodeUniqueID);
2210 Объявляет — UInterchangeMeshNode* MeshNode = NewObject<UInterchangeMeshNode>(&NodeContainer, NAME_None);
2211 Если (!ensure(MeshNode))
2213   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
2214   Записывает в Message->InterchangeKey значение NodeUniqueID
2215   Записывает в Message->Text значение LOCTEXT("NodeAllocationError", "Mesh node allocation failed when importing FBX.")
2216   Возвращает nullptr
2219 Вызывает NodeContainer.SetupNode(MeshNode, NodeUid, DisplayLabel, EInterchangeNodeContainerType::TranslatedAsset)
2220 Возвращает MeshNode
```

<a id="sym-415654"></a>

## UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::FFbxJointMeshBindPoseGenerator

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 2223 · function

```
UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::FFbxJointMeshBindPoseGenerator(FbxScene * SDKScene,FFbxParser & Parser,const bool bConsiderClusterBeforePoseForMeshBindPose)
```

AST · строки 2223–2407

```
2228 Объявляет — TSet<const FbxNode*> ValidationTracker;
2229 Объявляет — TMap<const FbxNode*, FString> JointToGeometryMap;
2230 Объявляет — bool bClusterVsPoseMissmatch = false;
2232 Объявляет — const int32 GeometryCount = SDKScene->GetGeometryCount();
2233 Цикл — for (int32 GeometryIndex = 0; GeometryIndex < GeometryCount; ++GeometryIndex)
2235   Объявляет — FbxGeometry* Geometry = SDKScene->GetGeometry(GeometryIndex);
2236   Если (!ensure(Geometry))
2238     Переходит к следующей итерации — continue;
2240   Объявляет — FString GeometryName = Parser.GetFbxHelper()->GetFbxObjectName(Geometry);
2241   Объявляет — FString MeshUniqueID = Parser.GetFbxHelper()->GetMeshUniqueID(Geometry);
2243   Объявляет — const int32 GeometryDeformerCount = Geometry->GetDeformerCount(FbxDeformer::eSkin);
2244   Цикл — for (int32 GeometryDeformerIndex = 0; GeometryDeformerIndex < GeometryDeformerCount; ++GeometryDeformerIndex)
2246     Объявляет — FbxSkin* Skin = (FbxSkin*)Geometry->GetDeformer(GeometryDeformerIndex, FbxDeformer::eSkin);
2248     Если (!ensure(Skin))
2250       Переходит к следующей итерации — continue;
2252     Объявляет — const int32 ClusterCount = Skin->GetClusterCount();
2253     Цикл — for (int32 ClusterIndex = 0; ClusterIndex < ClusterCount; ClusterIndex++)
2255       Объявляет — FbxCluster* Cluster = Skin->GetCluster(ClusterIndex);
2259       Если (!Cluster || (FCStringAnsi::Strcmp(Cluster->GetUserDataID(), "Maya_ClusterHint") == 0 && FCStringAnsi::Strcmp(Cluster->GetUserData(), "CompensationCluster") == 0))
2261         Переходит к следующей итерации — continue;
2264       Объявляет — FbxNode* Joint = Cluster->GetLink();
2266       Если (!Joint)
2268         Переходит к следующей итерации — continue;
2272       Объявляет — FbxAMatrix BoneBindMatrix_Cluster;
2273       Объявляет — FbxAMatrix MeshBindMatrix_Cluster;
2274       Вызывает Cluster->GetTransformMatrix(MeshBindMatrix_Cluster)
2275       Вызывает Cluster->GetTransformLinkMatrix(BoneBindMatrix_Cluster)
2282       Объявляет — FbxAMatrix BoneBindMatrix_Pose;
2283       Объявляет — FbxAMatrix MeshBindMatrix_Pose;
2284       Объявляет — bool bRetrieveBindPoseResult = RetrievePoseFromBindPose(Joint, BoneBindMatrix_Pose);
2285       Если (!bRetrieveBindPoseResult)
2289         Объявляет — const int32 PoseCount = SDKScene->GetPoseCount();
2290         Цикл — for (int32 PoseIndex = PoseCount - 1; PoseIndex >= 0; --PoseIndex)
2292           Объявляет — FbxPose* CurrentPose = SDKScene->GetPose(PoseIndex);
2295           Если (CurrentPose && CurrentPose->IsBindPose())
2297             Вызывает SDKScene->RemovePose(PoseIndex)
2298             Вызывает CurrentPose->Destroy()
2300             Вызывает ValidationTracker.Reset()
2304         Вызывает SDKScene->GetFbxManager()->CreateMissingBindPoses(SDKScene)
2305         Записывает в bRetrieveBindPoseResult значение RetrievePoseFromBindPose(Joint, BoneBindMatrix_Pose)
2307         Если (!bRetrieveBindPoseResult)
2309           Вызывает Cluster->GetTransformLinkMatrix(BoneBindMatrix_Pose)
2312       Если (!RetrievePoseFromBindPose(Geometry->GetNode(), MeshBindMatrix_Pose))
2314         Вызывает Cluster->GetTransformMatrix(MeshBindMatrix_Pose)
2317       Если (bRetrieveBindPoseResult && !bClusterVsPoseMissmatch)
2320         Объявляет — const FMatrix ClusterMatrix = FFbxConvert::ConvertMatrix<FMatrix>(BoneBindMatrix_Cluster);
2321         Объявляет — const FMatrix PoseMatrix = FFbxConvert::ConvertMatrix<FMatrix>(BoneBindMatrix_Pose);
2323         Если (!ClusterMatrix.Equals(PoseMatrix, KINDA_SMALL_NUMBER))
2325           Записывает в bClusterVsPoseMissmatch значение true
2329       Объявляет — FbxAMatrix MeshBindMatrix;
2330       Объявляет — FbxAMatrix BoneBindMatrix;
2331       Если (bConsiderClusterBeforePoseForMeshBindPose)
2333         Записывает в MeshBindMatrix значение MeshBindMatrix_Cluster
2334         Записывает в BoneBindMatrix значение BoneBindMatrix_Cluster
2336       Иначе
2338         Записывает в MeshBindMatrix значение MeshBindMatrix_Pose
2339         Записывает в BoneBindMatrix значение BoneBindMatrix_Pose
2342       Объявляет — TMap<FString, FMatrix>& MeshIdToGlobalBindPoseJointMap = JointToMeshIdToGlobalBindPoseJointMap.FindOrAdd(Joint);
2343       Вызывает MeshIdToGlobalBindPoseJointMap.Add(MeshUniqueID, FFbxConvert::ConvertMatrix<FMatrix>(BoneBindMatrix))
2345       Объявляет — const FbxAMatrix BindPoseFbxAMatrix = BoneBindMatrix * Parser.JointOrientationMatrix;
2346       Если (!JointToBindPoseMap.Contains(Joint))
2348         Вызывает JointToBindPoseMap.Add(Joint, BindPoseFbxAMatrix)
2349         Вызывает ValidationTracker.Add(Joint)
2350         Вызывает JointToGeometryMap.Add(Joint, GeometryName)
2352       Иначе
2354         Если (ValidationTracker.Contains(Joint))
2357           Объявляет — const FMatrix ExistingMatrix = FFbxConvert::ConvertMatrix<FMatrix>(JointToBindPoseMap[Joint]);
2358           Объявляет — const FMatrix NewMatrix = FFbxConvert::ConvertMatrix<FMatrix>(BindPoseFbxAMatrix);
2360           Если (!NewMatrix.Equals(ExistingMatrix, KINDA_SMALL_NUMBER))
2362             Объявляет — FText JointName = FText::FromString(Parser.GetFbxHelper()->GetFbxObjectName(Joint));
2363             Объявляет — bool bWarningAdded = false;
2364             Если (JointToGeometryMap.Contains(Joint))
2366               Если (GeometryName != JointToGeometryMap[Joint])
2371                 Объявляет — UInterchangeResultWarning_Generic* Message = Parser.AddMessage<UInterchangeResultWarning_Generic>();
2372                 Записывает в Message->Text значение FText::Format(LOCTEXT("FFbxJointMeshBindPoseGenerator_ConflictingBindPoseMatrices", "Imported SkeletalMesh and/or Skeleton might be incorrect.\nConflicting Bind Pose Matrices found for Joint [{0}].\n   Currently using Geometry [{1}] for Bind Pose Matrix [{2}].\n   However Geometry [{3}] stores a differing Bind Pose Matrix [{4}]."), JointName, FText::FromString(JointToGeometryMap[Joint]), FText::FromString(ExistingMatrix.ToString()), FText::FromString(GeometryName), FText::FromString(NewMatrix.ToString()))
2378                 Записывает в bWarningAdded значение true
2382             Если (!bWarningAdded)
2384               Объявляет — UInterchangeResultWarning_Generic* Message = Parser.AddMessage<UInterchangeResultWarning_Generic>();
2385               Записывает в Message->Text значение FText::Format(LOCTEXT("FFbxJointMeshBindPoseGenerator_UnexpectedBindPoseMatrices", "Imported SkeletalMesh and/or Skeleton might be incorrect.\nExpected to have same joint [{0}] node in different clusters to have same Bind Pose matrix!"), FText::FromString(Parser.GetFbxHelper()->GetFbxObjectName(Joint)))
2389         Иначе
2391           Записывает в JointToBindPoseMap[Joint] значение BindPoseFbxAMatrix
2392           Вызывает JointToGeometryMap.Add(Joint, GeometryName)
2396       Объявляет — TMap<FString, FMatrix>& MeshIdToGlobalBindPoseReferenceMap = JointToMeshIdToGlobalBindPoseReferenceMap.FindOrAdd(Joint);
2397       Вызывает MeshIdToGlobalBindPoseReferenceMap.Add(MeshUniqueID, FFbxConvert::ConvertMatrix<FMatrix>(MeshBindMatrix))
2402 Если (bClusterVsPoseMissmatch)
2404   Объявляет — UInterchangeResultWarning_Generic* Message = Parser.AddMessage<UInterchangeResultWarning_Generic>();
2405   Записывает в Message->Text значение LOCTEXT("FFbxJointMeshBindPoseGenerator_NonMatchingBindPoses", "BindPose Matrix generation acquired 2 different Matrices from FbxCluster vs FbxPose.\n If import is incorrect, consider using a different setting for FBX option 'bConsiderClusterBeforePoseForMeshBindPose'.")
```

<a id="sym-415655"></a>

## UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetMeshIdToGlobalBindPoseReferenceMap

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 2409 · function

```
TMap<FString,FMatrix> & UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetMeshIdToGlobalBindPoseReferenceMap(const FbxNode * Joint)
```

Границы Ctags · строки 2409–2421

```
2411 Объявляет — TMap<FString, FMatrix>* MeshIdToGlobalBindPoseReferenceMap = JointToMeshIdToGlobalBindPoseReferenceMap.Find(Joint);
2412 Если (MeshIdToGlobalBindPoseReferenceMap)
2414   Возвращает *MeshIdToGlobalBindPoseReferenceMap
2416 Иначе
2418   Объявляет — static TMap<FString, FMatrix> EmptyMap;
2419   Возвращает EmptyMap
```

<a id="sym-415656"></a>

## UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetMeshIdToGlobalBindPoseJointMap

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 2423 · function

```
TMap<FString,FMatrix> & UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetMeshIdToGlobalBindPoseJointMap(const FbxNode * Joint)
```

Границы Ctags · строки 2423–2435

```
2425 Объявляет — TMap<FString, FMatrix>* MeshIdToGlobalBindPoseJointMap = JointToMeshIdToGlobalBindPoseJointMap.Find(Joint);
2426 Если (MeshIdToGlobalBindPoseJointMap)
2428   Возвращает *MeshIdToGlobalBindPoseJointMap
2430 Иначе
2432   Объявляет — static TMap<FString, FMatrix> EmptyMap;
2433   Возвращает EmptyMap
```

<a id="sym-415657"></a>

## UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetBindPoseFbxAMatrix

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.cpp, строка 2437 · function

```
FbxAMatrix UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetBindPoseFbxAMatrix(const FbxNode * Joint,FbxAMatrix & DefaultValue)
```

AST · строки 2437–2448

```
2439 Объявляет — FbxAMatrix* Matrix = JointToBindPoseMap.Find(Joint);
2440 Если (Matrix)
2442   Возвращает *Matrix
2444 Иначе
2446   Возвращает DefaultValue
```

<a id="sym-415658"></a>

## UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::FFbxJointMeshBindPoseGenerator

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 32 · prototype

```
UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::FFbxJointMeshBindPoseGenerator(FbxScene * SDKScene,FFbxParser & Parser,const bool bConsiderClusterBeforePoseForMeshBindPose)
```

[Разбор связанной реализации](symbols-0416.md#sym-415654)

<a id="sym-415659"></a>

## UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetMeshIdToGlobalBindPoseReferenceMap

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 34 · prototype

```
TMap<FString,FMatrix> & UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetMeshIdToGlobalBindPoseReferenceMap(const FbxNode * Joint)
```

[Разбор связанной реализации](symbols-0416.md#sym-415655)

<a id="sym-415660"></a>

## UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetMeshIdToGlobalBindPoseJointMap

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 35 · prototype

```
TMap<FString,FMatrix> & UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetMeshIdToGlobalBindPoseJointMap(const FbxNode * Joint)
```

[Разбор связанной реализации](symbols-0416.md#sym-415656)

<a id="sym-415661"></a>

## UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetBindPoseFbxAMatrix

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 36 · prototype

```
FbxAMatrix UE::Interchange::Private::FFbxJointMeshBindPoseGenerator::GetBindPoseFbxAMatrix(const FbxNode * Joint,FbxAMatrix & DefaultValue)
```

[Разбор связанной реализации](symbols-0416.md#sym-415657)

<a id="sym-415662"></a>

## UE::Interchange::Private::FMorphTargetAnimationBuildingData::FMorphTargetAnimationBuildingData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 53 · function

```
UE::Interchange::Private::FMorphTargetAnimationBuildingData::FMorphTargetAnimationBuildingData(double InStartTime,double InStopTime,UInterchangeMeshNode * InInterchangeMeshNode,int32 InGeometryIndex,int32 InAnimationIndex,FbxAnimLayer * InAnimLayer,int32 InMorphTargetIndex,int32 InChannelIndex,FString InMorphTargetNodeUid)
```

AST · строки 53–73

```
62 Инициализирует — : StartTime(InStartTime) , StopTime(InStopTime) , InterchangeMeshNode(InInterchangeMeshNode) , GeometryIndex(InGeometryIndex) , AnimationIndex(InAnimationIndex) , AnimLayer(InAnimLayer) , MorphTargetIndex(InMorphTargetIndex) , ChannelIndex(InChannelIndex) , MorphTargetNodeUid(InMorphTargetNodeUid)
71 Пустое тело функции.
```

<a id="sym-415663"></a>

## UE::Interchange::Private::FMorphTargetAnimationBuildingData::FMorphTargetAnimationBuildingData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 75 · function

```
UE::Interchange::Private::FMorphTargetAnimationBuildingData::FMorphTargetAnimationBuildingData(double InStartTime,double InStopTime,UInterchangeMeshNode * InInterchangeMeshNode,int32 InGeometryIndex,int32 InAnimationIndex,FbxAnimLayer * InAnimLayer,int32 InMorphTargetIndex,int32 InChannelIndex,FString InMorphTargetNodeUid,TArray<FString> InInbetweenCurveNames,TArray<float> InInbetweenFullWeights)
```

AST · строки 75–99

```
86 Инициализирует — : StartTime(InStartTime) , StopTime(InStopTime) , InterchangeMeshNode(InInterchangeMeshNode) , GeometryIndex(InGeometryIndex) , AnimationIndex(InAnimationIndex) , AnimLayer(InAnimLayer) , MorphTargetIndex(InMorphTargetIndex) , ChannelIndex(InChannelIndex) , MorphTargetNodeUid(InMorphTargetNodeUid) , InbetweenCurveNames(InInbetweenCurveNames) , InbetweenFullWeights(InInbetweenFullWeights)
97 Пустое тело функции.
```

<a id="sym-415664"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FMeshDescriptionImporter

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 107 · prototype

```
UE::Interchange::Private::FMeshDescriptionImporter::FMeshDescriptionImporter(FFbxParser & InParser,FMeshDescription * InMeshDescription,FbxScene * InSDKScene,FbxGeometryConverter * InSDKGeometryConverter)
```

[Разбор связанной реализации](symbols-0416.md#sym-415631)

<a id="sym-415665"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FillStaticMeshDescriptionFromFbxMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 112 · prototype

```
bool UE::Interchange::Private::FMeshDescriptionImporter::FillStaticMeshDescriptionFromFbxMesh(FbxMesh * Mesh,const FTransform & MeshGlobalTransform)
```

[Разбор связанной реализации](symbols-0416.md#sym-415632)

Комментарий исходника

```
Fill the mesh description using the Mesh parameter.
```

<a id="sym-415666"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FillSkinnedMeshDescriptionFromFbxMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 117 · prototype

```
bool UE::Interchange::Private::FMeshDescriptionImporter::FillSkinnedMeshDescriptionFromFbxMesh(FbxMesh * Mesh,const FTransform & MeshGlobalTransform,TArray<FString> & OutJointUniqueNames)
```

[Разбор связанной реализации](symbols-0416.md#sym-415633)

Комментарий исходника

```
Fill the mesh description using the Mesh parameter, and also fill the OutJointNodeUniqueIDs so the MeshDescription bone Index can be mapped to the correct Interchange joint scene node.
```

<a id="sym-415667"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxShape

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 122 · prototype

```
bool UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxShape(FbxShape * Shape,const FTransform & MeshGlobalTransform)
```

[Разбор связанной реализации](symbols-0416.md#sym-415634)

Комментарий исходника

```
Fill the mesh description using the Shape parameter.
```

<a id="sym-415668"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::AddMessage

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 128 · function

```
T * UE::Interchange::Private::FMeshDescriptionImporter::AddMessage(FbxGeometryBase * FbxNode) const
```

AST · строки 128–134

```
130 Объявляет — T* Item = Parser.AddMessage<T>();
131 Записывает в Item->MeshName значение Parser.GetFbxHelper()->GetMeshName(FbxNode)
132 Записывает в Item->InterchangeKey значение Parser.GetFbxHelper()->GetMeshUniqueID(FbxNode)
133 Возвращает Item
```

<a id="sym-415669"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 145 · prototype

```
bool UE::Interchange::Private::FMeshDescriptionImporter::FillMeshDescriptionFromFbxMesh(FbxMesh * Mesh,const FTransform & MeshGlobalTransform,TArray<FString> & OutJointUniqueNames,EMeshType MeshType)
```

[Разбор связанной реализации](symbols-0416.md#sym-415636)

<a id="sym-415670"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::IsOddNegativeScale

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 146 · prototype

```
bool UE::Interchange::Private::FMeshDescriptionImporter::IsOddNegativeScale(FbxAMatrix & TotalMatrix)
```

[Разбор связанной реализации](symbols-0416.md#sym-415638)

<a id="sym-415671"></a>

## UE::Interchange::Private::FMeshDescriptionImporter::FbxGetBasisDeterminantSign

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 149 · function

```
float UE::Interchange::Private::FMeshDescriptionImporter::FbxGetBasisDeterminantSign(const FVector3f & XAxis,const FVector3f & YAxis,const FVector3f & ZAxis)
```

AST · строки 149–158

```
151 Объявляет — FMatrix44f Basis( FPlane4f(XAxis, 0), FPlane4f(YAxis, 0), FPlane4f(ZAxis, 0), FPlane4f(0, 0, 0, 1) );
157 Возвращает (Basis.Determinant() < 0) ? -1.0f : +1.0f
```

<a id="sym-415672"></a>

## UE::Interchange::Private::FMeshPayloadContext::~FMeshPayloadContext

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 170 · prototype

```
UE::Interchange::Private::FMeshPayloadContext::~FMeshPayloadContext()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-415673"></a>

## UE::Interchange::Private::FMeshPayloadContext::GetPayloadType

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 171 · function

```
FString UE::Interchange::Private::FMeshPayloadContext::GetPayloadType() const
```

Возвращает результат TEXT с аргументами "Mesh-PayloadContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает TEXT("Mesh-PayloadContext")
```

<a id="sym-415674"></a>

## UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 172 · prototype

```
bool UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayloadToFile(FFbxParser & Parser,const FTransform & MeshGlobalTransform,const FString & PayloadFilepath)
```

[Разбор связанной реализации](symbols-0416.md#sym-415640)

<a id="sym-415675"></a>

## UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 174 · prototype

```
bool UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayload(FFbxParser & Parser,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

[Разбор связанной реализации](symbols-0416.md#sym-415641)

<a id="sym-415676"></a>

## UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayloadInternal

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 181 · prototype

```
bool UE::Interchange::Private::FMeshPayloadContext::FetchMeshPayloadInternal(FFbxParser & Parser,const FTransform & MeshGlobalTransform,FMeshDescription & OutMeshDescription,TArray<FString> & OutJointNames)
```

[Разбор связанной реализации](symbols-0416.md#sym-415639)

<a id="sym-415677"></a>

## UE::Interchange::Private::FMorphTargetPayloadContext::~FMorphTargetPayloadContext

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 190 · prototype

```
UE::Interchange::Private::FMorphTargetPayloadContext::~FMorphTargetPayloadContext()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-415678"></a>

## UE::Interchange::Private::FMorphTargetPayloadContext::GetPayloadType

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 191 · function

```
FString UE::Interchange::Private::FMorphTargetPayloadContext::GetPayloadType() const
```

Возвращает результат TEXT с аргументами "MorphTarget-PayloadContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает TEXT("MorphTarget-PayloadContext")
```

<a id="sym-415679"></a>

## UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayloadToFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 192 · prototype

```
bool UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayloadToFile(FFbxParser & Parser,const FTransform & MeshGlobalTransform,const FString & PayloadFilepath)
```

[Разбор связанной реализации](symbols-0416.md#sym-415643)

<a id="sym-415680"></a>

## UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 194 · prototype

```
bool UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayload(FFbxParser & Parser,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

[Разбор связанной реализации](symbols-0416.md#sym-415644)

<a id="sym-415681"></a>

## UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayloadInternal

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 200 · prototype

```
bool UE::Interchange::Private::FMorphTargetPayloadContext::FetchMeshPayloadInternal(FFbxParser & Parser,const FTransform & MeshGlobalTransform,FMeshDescription & OutMeshDescription)
```

[Разбор связанной реализации](symbols-0416.md#sym-415642)

<a id="sym-415682"></a>

## UE::Interchange::Private::FFbxMesh::FFbxMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 208 · function

```
UE::Interchange::Private::FFbxMesh::FFbxMesh(FFbxParser & InParser)
```

AST · строки 208–210

```
209 Инициализирует — : Parser(InParser)
210 Пустое тело функции.
```

<a id="sym-415683"></a>

## UE::Interchange::Private::FFbxMesh::AddAllMeshes

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 212 · prototype

```
void UE::Interchange::Private::FFbxMesh::AddAllMeshes(FbxScene * SDKScene,FbxGeometryConverter * SDKGeometryConverter,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase>> & PayloadContexts)
```

[Разбор связанной реализации](symbols-0416.md#sym-415646)

<a id="sym-415684"></a>

## UE::Interchange::Private::FFbxMesh::GetGlobalJointBindPoseTransform

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 213 · prototype

```
bool UE::Interchange::Private::FFbxMesh::GetGlobalJointBindPoseTransform(FFbxParser * Parser,FbxScene * SDKScene,FbxNode * Joint,FFbxJointMeshBindPoseGenerator & FbxJointMeshBindPoseGenerator,FbxAMatrix & GlobalBindPoseJointMatrix,TMap<FString,FMatrix> & MeshIdToGlobalBindPoseJointMap,TMap<FString,FMatrix> & MeshIdToGlobalBindPoseReferenceMap,bool & bBadBindPoseMessageDisplay,const bool bIsOriginalJoint,const FbxAMatrix & JointOrientationMatrix)
```

[Разбор связанной реализации](symbols-0416.md#sym-415651)

<a id="sym-415685"></a>

## UE::Interchange::Private::FFbxMesh::GetMorphTargetAnimationsBuildingData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 217 · function

```
TArray<FMorphTargetAnimationBuildingData> & UE::Interchange::Private::FFbxMesh::GetMorphTargetAnimationsBuildingData()
```

Границы Ctags · строки 217–217

```
217 Возвращает MorphTargetAnimationsBuildingData
```

<a id="sym-415686"></a>

## UE::Interchange::Private::FFbxMesh::ExtractSkinnedMeshNodeJoints

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 220 · prototype

```
bool UE::Interchange::Private::FFbxMesh::ExtractSkinnedMeshNodeJoints(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,FbxMesh * Mesh,UInterchangeMeshNode * MeshNode)
```

[Разбор связанной реализации](symbols-0416.md#sym-415652)

Комментарий исходника

```
Add joints to the Interchange mesh node joint dependencies. Return false if there is no valid joint (not a valid skinned mesh).
```

<a id="sym-415687"></a>

## UE::Interchange::Private::FFbxMesh::CreateMeshNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxMesh.h, строка 221 · prototype

```
UInterchangeMeshNode * UE::Interchange::Private::FFbxMesh::CreateMeshNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeName,const FString & NodeUniqueID)
```

[Разбор связанной реализации](symbols-0416.md#sym-415653)

<a id="sym-415688"></a>

## UE::Interchange::Private::RecursiveHelper::RecursiveFillChildrenFbxNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 37 · function

```
void UE::Interchange::Private::RecursiveHelper::RecursiveFillChildrenFbxNode(FbxNode * Parent,TArray<FbxNode * > & NodeArray)
```

AST · строки 37–49

```
39 Если (!Parent)
41   Завершает вызов без значения
43 Вызывает NodeArray.Add(Parent)
44 Объявляет — int32 ChildCount = Parent->GetChildCount();
45 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildCount; ++ChildIndex)
47   Вызывает RecursiveFillChildrenFbxNode(Parent->GetChild(ChildIndex), NodeArray)
```

<a id="sym-415689"></a>

## UE::Interchange::Private::CreateTrackNodeUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 52 · function

```
FString UE::Interchange::Private::CreateTrackNodeUid(const FString & JointUid,const int32 AnimationIndex)
```

AST · строки 52–56

```
54 Объявляет — FString TrackNodeUid = TEXT("\\SkeletalAnimation\\") + JointUid + TEXT("\\") + FString::FromInt(AnimationIndex);
55 Возвращает TrackNodeUid
```

<a id="sym-415690"></a>

## UE::Interchange::Private::FFbxScene::CreateMeshNodeReference

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 58 · function

```
void UE::Interchange::Private::FFbxScene::CreateMeshNodeReference(UInterchangeSceneNode * UnrealSceneNode,FbxNodeAttribute * NodeAttribute,UInterchangeBaseNodeContainer & NodeContainer,const FTransform & GeometricTransform,const FTransform & PivotNodeTransform)
```

AST · строки 58–97

```
60 Объявляет — const UInterchangeMeshNode* MeshNode = nullptr;
61 Если (NodeAttribute->GetAttributeType() == FbxNodeAttribute::eMesh)
63   Объявляет — FbxMesh* Mesh = static_cast<FbxMesh*>(NodeAttribute);
64   Если (ensure(Mesh))
66     Объявляет — FString MeshRefString = Parser.GetFbxHelper()->GetMeshUniqueID(Mesh);
67     Записывает в MeshNode значение Cast<UInterchangeMeshNode>(NodeContainer.GetNode(MeshRefString))
70 Иначе
70   Если (NodeAttribute->GetAttributeType() == FbxNodeAttribute::eShape)
75 Если (MeshNode)
77   Вызывает UnrealSceneNode->SetCustomAssetInstanceUid(MeshNode->GetUniqueID())
79   Если (!GeometricTransform.Equals(FTransform::Identity))
81     Вызывает UnrealSceneNode->SetCustomGeometricTransform(GeometricTransform)
84   Если (!PivotNodeTransform.Equals(FTransform::Identity))
86     Вызывает UnrealSceneNode->SetCustomPivotNodeTransform(PivotNodeTransform)
95   Вызывает const_cast<UInterchangeMeshNode*>(MeshNode)->SetSceneInstanceUid(UnrealSceneNode->GetUniqueID())
```

<a id="sym-415691"></a>

## UE::Interchange::Private::CreateAssetNodeReference

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 99 · function

```
void UE::Interchange::Private::CreateAssetNodeReference(FFbxParser & Parser,UInterchangeSceneNode * UnrealSceneNode,FbxNodeAttribute * NodeAttribute,UInterchangeBaseNodeContainer & NodeContainer,const FStringView TypeName)
```

AST · строки 99–107

```
101 Объявляет — const FString AssetUniqueID = Parser.GetFbxHelper()->GetNodeAttributeUniqueID(NodeAttribute, TypeName);
103 Если (const UInterchangeBaseNode* AssetNode = NodeContainer.GetNode(AssetUniqueID))
105   Вызывает UnrealSceneNode->SetCustomAssetInstanceUid(AssetNode->GetUniqueID())
```

<a id="sym-415692"></a>

## UE::Interchange::Private::FFbxScene::CreateCameraNodeReference

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 109 · function

```
void UE::Interchange::Private::FFbxScene::CreateCameraNodeReference(UInterchangeSceneNode * UnrealSceneNode,FbxNodeAttribute * NodeAttribute,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 109–112

```
111 Вызывает CreateAssetNodeReference(Parser, UnrealSceneNode, NodeAttribute, NodeContainer, UInterchangePhysicalCameraNode::StaticAssetTypeName())
```

<a id="sym-415693"></a>

## UE::Interchange::Private::FFbxScene::CreateLightNodeReference

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 114 · function

```
void UE::Interchange::Private::FFbxScene::CreateLightNodeReference(UInterchangeSceneNode * UnrealSceneNode,FbxNodeAttribute * NodeAttribute,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 114–117

```
116 Вызывает CreateAssetNodeReference(Parser, UnrealSceneNode, NodeAttribute, NodeContainer, UInterchangeLightNode::StaticAssetTypeName())
```

<a id="sym-415694"></a>

## UE::Interchange::Private::IsNodeUnderCommonJointRootNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 119 · function

```
bool UE::Interchange::Private::IsNodeUnderCommonJointRootNode(FbxNode * Node,TMap<FbxNode *,FFbxScene::FRootJointInfo> & CommonJointRootNodes)
```

AST · строки 119–137

```
121 Если (!Node || CommonJointRootNodes.IsEmpty())
123   Возвращает false
127 Объявляет — FbxNode* IterateNode = Node;
128 Цикл с условием — while (IterateNode)
130   Если (CommonJointRootNodes.Contains(IterateNode))
132     Возвращает true
134   Записывает в IterateNode значение IterateNode->GetParent()
136 Возвращает false
```

<a id="sym-415695"></a>

## UE::Interchange::Private::GetConvertedTransform

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 139 · function

```
FTransform UE::Interchange::Private::GetConvertedTransform(FbxNode * Node,const FbxAMatrix & NewFbxMatrix)
```

AST · строки 139–157

```
141 Объявляет — FTransform Transform = FFbxConvert::ConvertTransform<FTransform, FVector, FQuat>(NewFbxMatrix);
143 Если (FbxNodeAttribute* NodeAttribute = Node->GetNodeAttribute())
145   Выбор ветви — switch (NodeAttribute->GetAttributeType())
147     Ветка FbxNodeAttribute::eCamera
148       Записывает в Transform значение FFbxConvert::AdjustCameraTransform(Transform)
149       Выходит из ближайшего цикла или switch — break;
150     Ветка FbxNodeAttribute::eLight
151       Записывает в Transform значение FFbxConvert::AdjustLightTransform(Transform)
152       Выходит из ближайшего цикла или switch — break;
156 Возвращает Transform
```

<a id="sym-415696"></a>

## UE::Interchange::Private::FFbxScene::ParseMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 159 · function

```
void UE::Interchange::Private::FFbxScene::ParseMesh(UInterchangeBaseNodeContainer & NodeContainer,UInterchangeSceneNode * UnrealNode,FbxNode * Node,FbxNodeAttribute * NodeAttribute)
```

AST · строки 159–197

```
164 Если (!UnrealNode)
166   Завершает вызов без значения
170 Объявляет — FFbxMaterial FbxMaterial(Parser);
171 Вызывает FbxMaterial.AddAllNodeMaterials(UnrealNode, Node, NodeContainer)
175 Объявляет — FbxAMatrix Geometry;
176 Объявляет — FbxVector4 Translation, Rotation, Scaling;
177 Записывает в Translation значение Node->GetGeometricTranslation(FbxNode::eSourcePivot)
178 Записывает в Rotation значение Node->GetGeometricRotation(FbxNode::eSourcePivot)
179 Записывает в Scaling значение Node->GetGeometricScaling(FbxNode::eSourcePivot)
180 Вызывает Geometry.SetT(Translation)
181 Вызывает Geometry.SetR(Rotation)
182 Вызывает Geometry.SetS(Scaling)
184 Объявляет — FTransform GeometricTransform = GetConvertedTransform(Node, Geometry);
187 Объявляет — FbxAMatrix PivotGeometry;
188 Объявляет — FbxVector4 RotationPivot = Node->GetRotationPivot(FbxNode::eSourcePivot);
189 Объявляет — FbxVector4 FullPivot;
190 Записывает в FullPivot[0] значение -RotationPivot[0]
191 Записывает в FullPivot[1] значение -RotationPivot[1]
192 Записывает в FullPivot[2] значение -RotationPivot[2]
193 Вызывает PivotGeometry.SetT(FullPivot)
194 Объявляет — FTransform PivotNodeTransform = GetConvertedTransform(Node, PivotGeometry);
196 Вызывает CreateMeshNodeReference(UnrealNode, NodeAttribute, NodeContainer, GeometricTransform, PivotNodeTransform)
```

<a id="sym-415697"></a>

## UE::Interchange::Private::FFbxScene::ParseMeshLODs

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 199 · function

```
void UE::Interchange::Private::FFbxScene::ParseMeshLODs(UInterchangeMeshLODContainerNode & LODContainerNode,int32 LODIndex,FbxNode * Node,FbxScene * SDKScene,const FbxAMatrix & InvTransformMatrix)
```

AST · строки 199–268

```
211 Объявляет — const int32 AttributeCount = Node->GetNodeAttributeCount();
212 Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeCount; ++AttributeIndex)
214   Объявляет — FbxNodeAttribute* NodeAttribute = Node->GetNodeAttributeByIndex(AttributeIndex);
215   Выбор ветви — switch (NodeAttribute->GetAttributeType())
217     Ветка FbxNodeAttribute::eMesh
219       Объявляет — FbxMesh* Mesh = static_cast<FbxMesh*>(NodeAttribute);
220       Если (ensure(Mesh))
222         Объявляет — FString MeshRefString = Parser.GetFbxHelper()->GetMeshUniqueID(Mesh);
225         Объявляет — FbxAMatrix RelativeMatrix = InvTransformMatrix * SDKScene->GetAnimationEvaluator()->GetNodeGlobalTransform(Node, 0);
226         Объявляет — FTransform RelativeTransform = GetConvertedTransform(Node, RelativeMatrix);
230         Объявляет — FbxAMatrix Geometry;
231         Объявляет — FbxVector4 Translation, Rotation, Scaling;
232         Записывает в Translation значение Node->GetGeometricTranslation(FbxNode::eSourcePivot)
233         Записывает в Rotation значение Node->GetGeometricRotation(FbxNode::eSourcePivot)
234         Записывает в Scaling значение Node->GetGeometricScaling(FbxNode::eSourcePivot)
235         Вызывает Geometry.SetT(Translation)
236         Вызывает Geometry.SetR(Rotation)
237         Вызывает Geometry.SetS(Scaling)
238         Объявляет — FTransform GeometryTransform = GetConvertedTransform(Node, Geometry);
241         Объявляет — FbxAMatrix PivotGeometry;
242         Объявляет — FbxVector4 RotationPivot = Node->GetRotationPivot(FbxNode::eSourcePivot);
243         Объявляет — FbxVector4 FullPivot;
244         Записывает в FullPivot[0] значение -RotationPivot[0]
245         Записывает в FullPivot[1] значение -RotationPivot[1]
246         Записывает в FullPivot[2] значение -RotationPivot[2]
247         Вызывает PivotGeometry.SetT(FullPivot)
248         Объявляет — FTransform PivotTransform = GetConvertedTransform(Node, PivotGeometry);
251         Объявляет — FTransform CombinedTransform = PivotTransform * GeometryTransform * RelativeTransform;
253         Вызывает LODContainerNode.AddMeshForLODIndex(LODIndex, MeshRefString, CombinedTransform)
255       Выходит из ближайшего цикла или switch — break;
257     Ветка default
258       Выходит из ближайшего цикла или switch — break;
262 Объявляет — const int32 ChildCount = Node->GetChildCount();
263 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildCount; ++ChildIndex)
265   Объявляет — FbxNode* ChildNode = Node->GetChild(ChildIndex);
266   Вызывает ParseMeshLODs(LODContainerNode, LODIndex, ChildNode, SDKScene, InvTransformMatrix)
```

<a id="sym-415698"></a>

## UE::Interchange::Private::FFbxScene::AddHierarchyRecursively

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 270 · function

```
void UE::Interchange::Private::FFbxScene::AddHierarchyRecursively(UInterchangeSceneNode * UnrealParentNode,FbxNode * Node,FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts,const TArray<FbxNode * > & ForceJointNodes,bool & bBadBindPoseMessageDisplay,FFbxJointMeshBindPoseGenerator & FbxJointMeshBindPoseGenerator)
```

AST · строки 270–489

```
279 Объявляет — UInterchangeSceneNode* UnrealNode = CreateUnrealSceneNode(UnrealParentNode, Node, SDKScene, NodeContainer, ForceJointNodes, bBadBindPoseMessageDisplay, FbxJointMeshBindPoseGenerator);
282 Объявляет — bool bAllowChildrenParsing = true;
284 Объявляет — const int32 AttributeCount = Node->GetNodeAttributeCount();
285 Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeCount; ++AttributeIndex)
287   Объявляет — FbxNodeAttribute* NodeAttribute = Node->GetNodeAttributeByIndex(AttributeIndex);
288   Выбор ветви — switch (NodeAttribute->GetAttributeType())
290     Ветка FbxNodeAttribute::eUnknown
291     Ветка FbxNodeAttribute::eOpticalReference
292     Ветка FbxNodeAttribute::eOpticalMarker
293     Ветка FbxNodeAttribute::eCachedEffect
294     Ветка FbxNodeAttribute::eMarker
295     Ветка FbxNodeAttribute::eCameraStereo
296     Ветка FbxNodeAttribute::eCameraSwitcher
297     Ветка FbxNodeAttribute::eNurbs
298     Ветка FbxNodeAttribute::ePatch
299     Ветка FbxNodeAttribute::eNurbsCurve
300     Ветка FbxNodeAttribute::eTrimNurbsSurface
301     Ветка FbxNodeAttribute::eBoundary
302     Ветка FbxNodeAttribute::eNurbsSurface
303     Ветка FbxNodeAttribute::eSubDiv
304     Ветка FbxNodeAttribute::eLine
306       Выходит из ближайшего цикла или switch — break;
308     Ветка FbxNodeAttribute::eShape
310       Выходит из ближайшего цикла или switch — break;
312     Ветка FbxNodeAttribute::eNull
314       Выходит из ближайшего цикла или switch — break;
316     Ветка FbxNodeAttribute::eSkeleton
318       Выходит из ближайшего цикла или switch — break;
320     Ветка FbxNodeAttribute::eMesh
322       Вызывает ParseMesh(NodeContainer, UnrealNode, Node, NodeAttribute)
323       Выходит из ближайшего цикла или switch — break;
325     Ветка FbxNodeAttribute::eLODGroup
328       Объявляет — FString LODContainerUid = UInterchangeMeshLODContainerNode::MakeMeshLODContainerUid(UnrealNode->GetUniqueID());
330       Объявляет — UInterchangeMeshLODContainerNode* LODContainerNode = NewObject<UInterchangeMeshLODContainerNode>(&NodeContainer);
331       Если (!ensure(LODContainerNode))
333         Завершает вызов без значения
336       Вызывает NodeContainer.SetupNode( LODContainerNode, LODContainerUid, UnrealNode->GetDisplayLabel(), EInterchangeNodeContainerType::TranslatedAsset )
343       Вызывает UnrealNode->SetCustomAssetInstanceUid(LODContainerUid)
345       Объявляет — FbxAMatrix InverseGlobalTransformMatrixOfLODContainer = SDKScene->GetAnimationEvaluator()->GetNodeGlobalTransform(Node, 0).Inverse();
347       Объявляет — const int32 ChildCount = Node->GetChildCount();
348       Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildCount; ++ChildIndex)
350         Объявляет — FbxNode* ChildNode = Node->GetChild(ChildIndex);
351         Вызывает ParseMeshLODs(*LODContainerNode, ChildIndex, ChildNode, SDKScene, InverseGlobalTransformMatrixOfLODContainer)
354       Записывает в bAllowChildrenParsing значение false
356       Выходит из ближайшего цикла или switch — break;
358     Ветка FbxNodeAttribute::eCamera
361       Вызывает CreateCameraNodeReference(UnrealNode, NodeAttribute, NodeContainer)
362       Выходит из ближайшего цикла или switch — break;
364     Ветка FbxNodeAttribute::eLight
367       Вызывает CreateLightNodeReference(UnrealNode, NodeAttribute, NodeContainer)
368       Выходит из ближайшего цикла или switch — break;
373 Если (!UnrealNode->IsA(UInterchangeJointNode::StaticClass()))
376   Объявляет — FbxAMatrix GlobalFbxMatrix = Node->EvaluateGlobalTransform();
377   Объявляет — FTransform GlobalTransform = GetConvertedTransform(Node, GlobalFbxMatrix);
378   Если (FbxNode* ParentNode = Node->GetParent())
380     Объявляет — FbxAMatrix GlobalFbxParentMatrix = ParentNode->EvaluateGlobalTransform();
381     Объявляет — FbxAMatrix LocalFbxMatrix = GlobalFbxParentMatrix.Inverse() * GlobalFbxMatrix;
382     Объявляет — FTransform LocalTransform = GetConvertedTransform(Node, LocalFbxMatrix);
383     Вызывает UnrealNode->SetCustomLocalTransform(&NodeContainer, LocalTransform)
385   Иначе
388     Вызывает UnrealNode->SetCustomLocalTransform(&NodeContainer, GlobalTransform)
392 Объявляет — auto AddAnimationTrackNode = [&](EInterchangePropertyTracks PropertyTrack, const FString& CurveNodeName, const FString& PayloadKey, EInterchangeAnimationPayLoadType PayloadType) { UInterchangeAnimationTrackNode* AnimTrackNode = NewObject< UInterchangeAnimationTrackNode >(&NodeContainer); const FString AnimTrackNodeName = FString::Printf(TEXT("%s"), *UnrealNode->GetDisplayLabel()) + CurveNodeName; const FString AnimTrackNodeUid = TEXT("\\AnimationTrack\\") + AnimTrackNodeName; NodeContainer.SetupNode(AnimTrackNode, AnimTrackNodeUid, AnimTrackNodeName, EInterchangeNodeContainerType::TranslatedAsset); AnimTrackNode->SetCustomActorDependencyUid(*UnrealNode->GetUniqueID()); AnimTrackNode->SetCustomAnimationPayloadKey(PayloadKey, PayloadType); AnimTrackNode->SetCustomPropertyTrack(PropertyTrack); };
405 Объявляет — const UInterchangeFbxSettings* InterchangeFbxSettings = GetDefault<UInterchangeFbxSettings>();
408 Цикл — for(int32 i = 0, Count = Node->GetNodeAttributeCount(); i < Count; ++i)
410   Объявляет — FbxNodeAttribute* NodeAttribute = Node->GetNodeAttributeByIndex(i);
411   Объявляет — FbxProperty Property = NodeAttribute->GetFirstProperty();
413   Цикл с условием — while(Property.IsValid())
415     Объявляет — FbxAnimCurveNode* CurveNode = Property.GetCurveNode();
416     Объявляет — EFbxType PropertyType = Property.GetPropertyDataType().GetType();
417     Если (CurveNode && CurveNode->IsAnimated() && FFbxAnimation::IsFbxPropertyTypeSupported(PropertyType))
419       Объявляет — TOptional<FString> PayloadKey;
420       Объявляет — TOptional<bool> bIsStepCurve;
422       Вызывает FFbxAnimation::AddNodeAttributeCurvesAnimation(Parser, Node, Property, CurveNode, PayloadContexts, PropertyType, PayloadKey, bIsStepCurve)
424       Если (PayloadKey.IsSet() && bIsStepCurve.IsSet())
426         Объявляет — const char* CurveNodeName = CurveNode->GetName();
428         Объявляет — EInterchangeAnimationPayLoadType PayloadType = bIsStepCurve.GetValue() ? EInterchangeAnimationPayLoadType::STEPCURVE : EInterchangeAnimationPayLoadType::CURVE;
430         Если (EInterchangePropertyTracks PropertyTrack = InterchangeFbxSettings->GetPropertyTrack(CurveNodeName); PropertyTrack != EInterchangePropertyTracks::None)
432           Вызывает AddAnimationTrackNode(PropertyTrack, CurveNodeName, *PayloadKey, PayloadType)
435         Вызывает UnrealNode->SetAnimationCurveTypeForCurveName(CurveNodeName, PayloadType)
439     Записывает в Property значение NodeAttribute->GetNextProperty(Property)
443 Объявляет — FbxProperty Property = Node->GetFirstProperty();
446 Цикл с условием — while (Property.IsValid())
448   Объявляет — EFbxType PropertyType = Property.GetPropertyDataType().GetType();
449   Если (Property.GetFlag(FbxPropertyFlags::eUserDefined) && FFbxAnimation::IsFbxPropertyTypeSupported(PropertyType))
451     Объявляет — FbxAnimCurveNode* CurveNode = Property.GetCurveNode();
452     Объявляет — TOptional<FString> PayloadKey;
453     Объявляет — TOptional<bool> bIsStepCurve;
454     Если (CurveNode && CurveNode->IsAnimated())
457       Вызывает FFbxAnimation::AddNodeAttributeCurvesAnimation(Parser, Node, Property, CurveNode, PayloadContexts, PropertyType, PayloadKey, bIsStepCurve)
459       Если (PayloadKey.IsSet() && bIsStepCurve.IsSet())
461         Объявляет — const char* CurveNodeName = CurveNode->GetName();
463         Объявляет — EInterchangeAnimationPayLoadType PayloadType = bIsStepCurve.GetValue() ? EInterchangeAnimationPayLoadType::STEPCURVE : EInterchangeAnimationPayLoadType::CURVE;
465         Если (EInterchangePropertyTracks PropertyTrack = InterchangeFbxSettings->GetPropertyTrack(CurveNodeName); PropertyTrack != EInterchangePropertyTracks::None)
467           Вызывает AddAnimationTrackNode(PropertyTrack, CurveNodeName, *PayloadKey, PayloadType)
470         Вызывает UnrealNode->SetAnimationCurveTypeForCurveName(CurveNodeName, PayloadType)
474     Вызывает ProcessCustomAttribute(Parser, UnrealNode, Property, PayloadKey)
477   Записывает в Property значение Node->GetNextProperty(Property)
480 Если (bAllowChildrenParsing)
482   Объявляет — const int32 ChildCount = Node->GetChildCount();
483   Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildCount; ++ChildIndex)
485     Объявляет — FbxNode* ChildNode = Node->GetChild(ChildIndex);
486     Вызывает AddHierarchyRecursively(UnrealNode, ChildNode, SDKScene, NodeContainer, PayloadContexts, ForceJointNodes, bBadBindPoseMessageDisplay, FbxJointMeshBindPoseGenerator)
```

<a id="sym-415699"></a>

## UE::Interchange::Private::FFbxScene::AddHierarchyRecursively::__anon3ae35e670102

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 393 · function

```
UE::Interchange::Private::FFbxScene::AddHierarchyRecursively::__anon3ae35e670102(EInterchangePropertyTracks PropertyTrack, const FString& CurveNodeName, const FString& PayloadKey, EInterchangeAnimationPayLoadType PayloadType)
```

Лямбда AST · строки 393–403

```
392 Захват лямбды — [&]
394 Объявляет — UInterchangeAnimationTrackNode* AnimTrackNode = NewObject< UInterchangeAnimationTrackNode >(&NodeContainer);
395 Объявляет — const FString AnimTrackNodeName = FString::Printf(TEXT("%s"), *UnrealNode->GetDisplayLabel()) + CurveNodeName;
396 Объявляет — const FString AnimTrackNodeUid = TEXT("\\AnimationTrack\\") + AnimTrackNodeName;
398 Вызывает NodeContainer.SetupNode(AnimTrackNode, AnimTrackNodeUid, AnimTrackNodeName, EInterchangeNodeContainerType::TranslatedAsset)
400 Вызывает AnimTrackNode->SetCustomActorDependencyUid(*UnrealNode->GetUniqueID())
401 Вызывает AnimTrackNode->SetCustomAnimationPayloadKey(PayloadKey, PayloadType)
402 Вызывает AnimTrackNode->SetCustomPropertyTrack(PropertyTrack)
```

<a id="sym-415700"></a>

## UE::Interchange::Private::FFbxScene::CreateUnrealSceneNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 491 · function

```
UInterchangeSceneNode * UE::Interchange::Private::FFbxScene::CreateUnrealSceneNode(UInterchangeSceneNode * UnrealParentNode,FbxNode * Node,FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,const TArray<FbxNode * > & ForceJointNodes,bool & bBadBindPoseMessageDisplay,FFbxJointMeshBindPoseGenerator & FbxJointMeshBindPoseGenerator)
```

AST · строки 491–701

```
499 Объявляет — auto ApplySkeletonAttribute = [this, &SDKScene, &Node, &NodeContainer, &bBadBindPoseMessageDisplay, &FbxJointMeshBindPoseGenerator](UInterchangeJointNode* JointNode, bool bIsOriginalJoint) { if (FRootJointInfo* RootJointInfo = CommonJointRootNodes.Find(Node)) { if (!RootJointInfo->bValidBindPose) { JointNode->SetHasInvalidBindPose(true); } } bool bIsRootJoint = false; if (const UInterchangeSceneNode* UEParentNode = Cast< UInterchangeSceneNode >(NodeContainer.GetNode(JointNode->GetParentUid()))) { if (!UEParentNode->IsA(UInterchangeJointNode::StaticClass())) { bIsRootJoint = true; } } FbxNode* ParentNode = Node->GetParent(); { //Get the bind pose transform for this joint FbxAMatrix GlobalBindPoseJointMatrix = SDKScene->GetAnimationEvaluator()->GetNodeGlobalTransform(Node, 0); TMap<FString, FMatrix> MeshIdToGlobalBindPoseReferenceMap; TMap<FString, FMatrix> MeshIdToGlobalBindPoseJointMap; FFbxMesh::GetGlobalJointBindPoseTransform(&Parser, SDKScene, Node, FbxJointMeshBindPoseGenerator, GlobalBindPoseJointMatrix, MeshIdToGlobalBindPoseJointMap, MeshIdToGlobalBindPoseReferenceMap, bBadBindPoseMessageDisplay, bIsOriginalJoint, Parser.JointOrientationMatrix); FTransform GlobalBindPoseJointTransform = GetConvertedTransform(Node, GlobalBindPoseJointMatrix); JointNode->SetMeshUIDToGlobalBindPoseReferenceMap(MeshIdToGlobalBindPoseReferenceMap); //Add Transform attribute per Geometry //Temporary (to fix in 5.6 main branch): We need to make an API like Get/Set GlobalBindPoseReferenceForMeshUIDs for the joint one for (const TPair<FString, FMatrix>& MeshIdAndBindPoseJointMatrix : MeshIdToGlobalBindPoseJointMap) { FString AttributeKey = TEXT("JointBindPosePerMesh_") + MeshIdAndBindPoseJointMatrix.Key; JointNode->RegisterAttribute<FMatrix>(FAttributeKey(AttributeKey), MeshIdAndBindPoseJointMatrix.Value); } if (ParentNode != nullptr) { FbxAMatrix GlobalFbxParentMatrix = SDKScene->GetAnimationEvaluator()->GetNodeGlobalTransform(ParentNode, 0); TMap<FString, FMatrix> ParentMeshIdToGlobalBindPoseReferenceMap; TMap<FString, FMatrix> ParentMeshIdToGlobalBindPoseJointMap; FFbxMesh::GetGlobalJointBindPoseTransform(&Parser, SDKScene, ParentNode, FbxJointMeshBindPoseGenerator, GlobalFbxParentMatrix, ParentMeshIdToGlobalBindPoseJointMap, ParentMeshIdToGlobalBindPoseReferenceMap, bBadBindPoseMessageDisplay, bIsOriginalJoint, Parser.JointOrientationMatrix); FbxAMatrix LocalFbxMatrix = GlobalFbxParentMatrix.Inverse() * GlobalBindPoseJointMatrix; FTransform LocalBindPoseJointTransform = GetConvertedTransform(Node, LocalFbxMatrix); JointNode->SetBindPoseLocalTransform(&NodeContainer, LocalBindPoseJointTransform); } else { //No parent, set the same matrix has the global JointNode->SetBindPoseLocalTransform(&NodeContainer, GlobalBindPoseJointTransform); } } //Get time Zero transform for this joint { //NOTE: // Legacy FBX uses the following Matrix calculation for moving Vertices to T0: // VertexTransformMatrix = ((JointReference * JointBindPose.Inverse()) * (JointT0 * GlobalMeshTransformMatrix.Inverse())); // JointReference := MeshIdToGlobalBindPoseReferenceMap * GeometricTransform (each mesh part can have a different bind position for the node) // JointBindPose := MeshIdToGlobalBindPoseJointMap (each mesh part can have a different bind position for the node) // T0 := The joint evaluate a time 0 // GlobalMeshTransformMatrix := Mesh's Node's GlobalTransform * GeometricTransform (Interchange.SceneNodeTransform) //Set the global node transform FbxAMatrix GlobalFbxMatrix = SDKScene->GetAnimationEvaluator()->GetNodeGlobalTransform(Node, 0); //To be able to use the GlobalTimeZero as is (without JointOrientationMatrix application) for T0 Rebinding, we store the Calculated GlobalTimeZero here. JointNode->SetGlobalMatrixForT0Rebinding(FFbxConvert::ConvertMatrix<FMatrix>(GlobalFbxMatrix)); GlobalFbxMatrix = GlobalFbxMatrix * Parser.JointOrientationMatrix; FTransform GlobalTransform = GetConvertedTransform(Node, GlobalFbxMatrix); if (ParentNode != nullptr) { FbxAMatrix GlobalFbxParentMatrix = SDKScene->GetAnimationEvaluator()->GetNodeGlobalTransform(ParentNode, 0); if (!bIsRootJoint) { GlobalFbxParentMatrix = GlobalFbxParentMatrix * Parser.JointOrientationMatrix; } FbxAMatrix LocalFbxMatrix = GlobalFbxParentMatrix.Inverse() * GlobalFbxMatrix; FTransform LocalTransform = GetConvertedTransform(Node, LocalFbxMatrix); JointNode->SetTimeZeroLocalTransform(&NodeContainer, LocalTransform); } else { //No parent, set the same matrix has the global JointNode->SetTimeZeroLocalTransform(&NodeContainer, GlobalTransform); } } { //Set Default transforms with JointOrientation applied: FbxAMatrix GlobalFbxMatrix = Node->EvaluateGlobalTransform() * Parser.JointOrientationMatrix; if (ParentNode) { FbxAMatrix GlobalFbxParentMatrix = ParentNode->EvaluateGlobalTransform(); if (!bIsRootJoint) { GlobalFbxParentMatrix = GlobalFbxParentMatrix * Parser.JointOrientationMatrix; } FbxAMatrix LocalFbxMatrix = GlobalFbxParentMatrix.Inverse() * GlobalFbxMatrix; FTransform LocalTransform = GetConvertedTransform(Node, LocalFbxMatrix); JointNode->SetCustomLocalTransform(&NodeContainer, LocalTransform); } else { FTransform GlobalTransform = GetConvertedTransform(Node, GlobalFbxMatrix); //No parent, set the same matrix has the global JointNode->SetCustomLocalTransform(&NodeContainer, GlobalTransform); } } FString JointNodeName = Parser.GetFbxHelper()->GetFbxObjectName(Node, true); JointNode->SetDisplayLabel(JointNodeName); };
621 Объявляет — const bool bIsRootNode = Node == SDKScene->GetRootNode();
623 Объявляет — UInterchangeSceneNode* UnrealNode;
625 Объявляет — bool bIsJoint = false;
626 Объявляет — bool bIsNodeContainJointAttribute = false;
628 Объявляет — const FString NodeName = Parser.GetFbxHelper()->GetFbxObjectName(Node);
629 Объявляет — const FString NodeUniqueID = Parser.GetFbxHelper()->GetFbxNodeHierarchyName(Node);
630 Объявляет — const FString ParentNodeUid = UnrealParentNode ? UnrealParentNode->GetUniqueID() : TEXT("");
632 Объявляет — const bool bNodeUnderCommonRootJoint = IsNodeUnderCommonJointRootNode(Node, CommonJointRootNodes);
634 Объявляет — const int32 AttributeCount = Node->GetNodeAttributeCount();
637 Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeCount; ++AttributeIndex)
639   Объявляет — FbxNodeAttribute* NodeAttribute = Node->GetNodeAttributeByIndex(AttributeIndex);
641   Если (!NodeAttribute)
643     Переходит к следующей итерации — continue;
646   Если (NodeAttribute->GetAttributeType() == FbxNodeAttribute::eSkeleton)
649     Записывает в bIsJoint значение true
650     Записывает в bIsNodeContainJointAttribute значение true
652   Иначе
654     Если (NodeAttribute->GetAttributeType() == FbxNodeAttribute::eNull && bNodeUnderCommonRootJoint)
657       Записывает в bIsJoint значение true
658       Записывает в bIsNodeContainJointAttribute значение true
662   Если (bIsJoint)
664     Выходит из ближайшего цикла или switch — break;
668 Если (!bIsJoint)
670   Если (ForceJointNodes.Contains(Node) || (!bIsRootNode && bNodeUnderCommonRootJoint))
673     Записывает в bIsJoint значение true
674     Записывает в bIsNodeContainJointAttribute значение false
678 Если (bIsJoint)
680   Записывает в UnrealNode значение CreateUnrealSceneNodeInternal<UInterchangeJointNode>(NodeContainer, NodeName, NodeUniqueID, ParentNodeUid)
681   Вызывает ApplySkeletonAttribute(CastChecked<UInterchangeJointNode>(UnrealNode), bIsNodeContainJointAttribute)
683 Иначе
685   Записывает в UnrealNode значение CreateUnrealSceneNodeInternal<UInterchangeSceneNode>(NodeContainer, NodeName, NodeUniqueID, ParentNodeUid)
688 Если (!ensure(UnrealNode))
690   Возвращает nullptr
693 Если (bIsRootNode)
695   Вызывает UnrealNode->SetCustomIsSceneRoot(true)
698 Вызывает UnrealNode->SetCustomActorVisibility(Node->GetVisibility())
700 Возвращает UnrealNode
```

<a id="sym-415701"></a>

## UE::Interchange::Private::FFbxScene::CreateUnrealSceneNode::__anon3ae35e670202

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 500 · function

```
UE::Interchange::Private::FFbxScene::CreateUnrealSceneNode::__anon3ae35e670202(UInterchangeJointNode* JointNode, bool bIsOriginalJoint)
```

Лямбда AST · строки 500–619

```
499 Захват лямбды — [this, &SDKScene, &Node, &NodeContainer, &bBadBindPoseMessageDisplay, &FbxJointMeshBindPoseGenerator]
501 Если (FRootJointInfo* RootJointInfo = CommonJointRootNodes.Find(Node))
503   Если (!RootJointInfo->bValidBindPose)
505     Вызывает JointNode->SetHasInvalidBindPose(true)
509 Объявляет — bool bIsRootJoint = false;
510 Если (const UInterchangeSceneNode* UEParentNode = Cast< UInterchangeSceneNode >(NodeContainer.GetNode(JointNode->GetParentUid())))
512   Если (!UEParentNode->IsA(UInterchangeJointNode::StaticClass()))
514     Записывает в bIsRootJoint значение true
518 Объявляет — FbxNode* ParentNode = Node->GetParent();
522 Объявляет — FbxAMatrix GlobalBindPoseJointMatrix = SDKScene->GetAnimationEvaluator()->GetNodeGlobalTransform(Node, 0);
523 Объявляет — TMap<FString, FMatrix> MeshIdToGlobalBindPoseReferenceMap;
524 Объявляет — TMap<FString, FMatrix> MeshIdToGlobalBindPoseJointMap;
525 Вызывает FFbxMesh::GetGlobalJointBindPoseTransform(&Parser, SDKScene, Node, FbxJointMeshBindPoseGenerator, GlobalBindPoseJointMatrix, MeshIdToGlobalBindPoseJointMap, MeshIdToGlobalBindPoseReferenceMap, bBadBindPoseMessageDisplay, bIsOriginalJoint, Parser.JointOrientationMatrix)
527 Объявляет — FTransform GlobalBindPoseJointTransform = GetConvertedTransform(Node, GlobalBindPoseJointMatrix);
528 Вызывает JointNode->SetMeshUIDToGlobalBindPoseReferenceMap(MeshIdToGlobalBindPoseReferenceMap)
531 Перебор — for (const TPair<FString, FMatrix>& MeshIdAndBindPoseJointMatrix : MeshIdToGlobalBindPoseJointMap)
533   Объявляет — FString AttributeKey = TEXT("JointBindPosePerMesh_") + MeshIdAndBindPoseJointMatrix.Key;
534   Вызывает JointNode->RegisterAttribute<FMatrix>(FAttributeKey(AttributeKey), MeshIdAndBindPoseJointMatrix.Value)
537 Если (ParentNode != nullptr)
539   Объявляет — FbxAMatrix GlobalFbxParentMatrix = SDKScene->GetAnimationEvaluator()->GetNodeGlobalTransform(ParentNode, 0);
540   Объявляет — TMap<FString, FMatrix> ParentMeshIdToGlobalBindPoseReferenceMap;
541   Объявляет — TMap<FString, FMatrix> ParentMeshIdToGlobalBindPoseJointMap;
542   Вызывает FFbxMesh::GetGlobalJointBindPoseTransform(&Parser, SDKScene, ParentNode, FbxJointMeshBindPoseGenerator, GlobalFbxParentMatrix, ParentMeshIdToGlobalBindPoseJointMap, ParentMeshIdToGlobalBindPoseReferenceMap, bBadBindPoseMessageDisplay, bIsOriginalJoint, Parser.JointOrientationMatrix)
544   Объявляет — FbxAMatrix LocalFbxMatrix = GlobalFbxParentMatrix.Inverse() * GlobalBindPoseJointMatrix;
545   Объявляет — FTransform LocalBindPoseJointTransform = GetConvertedTransform(Node, LocalFbxMatrix);
547   Вызывает JointNode->SetBindPoseLocalTransform(&NodeContainer, LocalBindPoseJointTransform)
549 Иначе
552   Вызывает JointNode->SetBindPoseLocalTransform(&NodeContainer, GlobalBindPoseJointTransform)
567 Объявляет — FbxAMatrix GlobalFbxMatrix = SDKScene->GetAnimationEvaluator()->GetNodeGlobalTransform(Node, 0);
569 Вызывает JointNode->SetGlobalMatrixForT0Rebinding(FFbxConvert::ConvertMatrix<FMatrix>(GlobalFbxMatrix))
570 Записывает в GlobalFbxMatrix значение GlobalFbxMatrix * Parser.JointOrientationMatrix
572 Объявляет — FTransform GlobalTransform = GetConvertedTransform(Node, GlobalFbxMatrix);
574 Если (ParentNode != nullptr)
576   Объявляет — FbxAMatrix GlobalFbxParentMatrix = SDKScene->GetAnimationEvaluator()->GetNodeGlobalTransform(ParentNode, 0);
578   Если (!bIsRootJoint)
580     Записывает в GlobalFbxParentMatrix значение GlobalFbxParentMatrix * Parser.JointOrientationMatrix
583   Объявляет — FbxAMatrix LocalFbxMatrix = GlobalFbxParentMatrix.Inverse() * GlobalFbxMatrix;
584   Объявляет — FTransform LocalTransform = GetConvertedTransform(Node, LocalFbxMatrix);
585   Вызывает JointNode->SetTimeZeroLocalTransform(&NodeContainer, LocalTransform)
587 Иначе
590   Вызывает JointNode->SetTimeZeroLocalTransform(&NodeContainer, GlobalTransform)
596 Объявляет — FbxAMatrix GlobalFbxMatrix = Node->EvaluateGlobalTransform() * Parser.JointOrientationMatrix;
597 Если (ParentNode)
599   Объявляет — FbxAMatrix GlobalFbxParentMatrix = ParentNode->EvaluateGlobalTransform();
600   Если (!bIsRootJoint)
602     Записывает в GlobalFbxParentMatrix значение GlobalFbxParentMatrix * Parser.JointOrientationMatrix
605   Объявляет — FbxAMatrix LocalFbxMatrix = GlobalFbxParentMatrix.Inverse() * GlobalFbxMatrix;
606   Объявляет — FTransform LocalTransform = GetConvertedTransform(Node, LocalFbxMatrix);
607   Вызывает JointNode->SetCustomLocalTransform(&NodeContainer, LocalTransform)
609 Иначе
611   Объявляет — FTransform GlobalTransform = GetConvertedTransform(Node, GlobalFbxMatrix);
613   Вызывает JointNode->SetCustomLocalTransform(&NodeContainer, GlobalTransform)
617 Объявляет — FString JointNodeName = Parser.GetFbxHelper()->GetFbxObjectName(Node, true);
618 Вызывает JointNode->SetDisplayLabel(JointNodeName)
```

<a id="sym-415702"></a>

## UE::Interchange::Private::FFbxScene::CreateUnrealSceneNodeInternal

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 704 · function

```
T * UE::Interchange::Private::FFbxScene::CreateUnrealSceneNodeInternal(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeName,const FString & NodeUID,const FString & ParentNodeUID)
```

AST · строки 704–718

```
706 Операция — static_assert(TIsDerivedFrom<T, UInterchangeSceneNode>::IsDerived, "T must derive from UInterchangeSceneNode");
708 Объявляет — T* TransformNode = NewObject<T>(&NodeContainer, NAME_None);
709 Если (!ensure(TransformNode))
711   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
712   Записывает в Message->Text значение LOCTEXT("NodeAllocationError", "Unable to allocate a node when importing FBX.")
713   Возвращает nullptr
715 Вызывает NodeContainer.SetupNode(TransformNode, NodeUID, NodeName, EInterchangeNodeContainerType::TranslatedScene, ParentNodeUID)
717 Возвращает TransformNode
```

<a id="sym-415703"></a>

## UE::Interchange::Private::FFbxScene::IsValidBindPose

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 720 · function

```
bool UE::Interchange::Private::FFbxScene::IsValidBindPose(FbxScene * SDKScene,FbxNode * RootJoint)
```

AST · строки 720–805

```
722 Объявляет — int32 PoseCount = SDKScene->GetPoseCount();
723 Если (PoseCount == 0)
725   Вызывает SDKScene->GetFbxManager()->CreateMissingBindPoses(SDKScene)
726   Записывает в PoseCount значение SDKScene->GetPoseCount()
729 Объявляет — TArray<FbxNode*> NodeArray;
730 Вызывает RecursiveHelper::RecursiveFillChildrenFbxNode(RootJoint, NodeArray)
732 Цикл — for (int32 PoseIndex = 0; PoseIndex < PoseCount; PoseIndex++)
734   Объявляет — FbxPose* CurrentPose = SDKScene->GetPose(PoseIndex);
737   Если (CurrentPose && CurrentPose->IsBindPose())
744     Объявляет — FString PoseName = CurrentPose->GetName();
746     Объявляет — FbxStatus Status;
749     Перебор — for(FbxNode* Current : NodeArray)
751       Объявляет — FString CurrentName = Current->GetName();
752       Объявляет — FbxArray<FbxNode*> pMissingAncestors, pMissingDeformers, pMissingDeformersAncestors, pWrongMatrices;
754       Если (CurrentPose->IsValidBindPoseVerbose(Current, pMissingAncestors, pMissingDeformers, pMissingDeformersAncestors, pWrongMatrices, 0.0001, &Status))
756         Возвращает true
758       Иначе
762         Цикл — for (int i = 0; i < pMissingAncestors.GetCount(); i++)
764           Объявляет — FbxAMatrix mat = pMissingAncestors.GetAt(i)->EvaluateGlobalTransform(FBXSDK_TIME_ZERO);
765           Вызывает CurrentPose->Add(pMissingAncestors.GetAt(i), mat)
768         Вызывает pMissingAncestors.Clear()
769         Вызывает pMissingDeformers.Clear()
770         Вызывает pMissingDeformersAncestors.Clear()
771         Вызывает pWrongMatrices.Clear()
774         Если (CurrentPose->IsValidBindPose(Current))
776           Возвращает true
778         Иначе
781           Объявляет — FbxNode* ParentNode = Current->GetParent();
782           Цикл с условием — while (ParentNode)
784             Объявляет — FbxNodeAttribute* Attr = ParentNode->GetNodeAttribute();
785             Если (Attr && Attr->GetAttributeType() == FbxNodeAttribute::eNull)
788               Выходит из ближайшего цикла или switch — break;
792             Записывает в ParentNode значение ParentNode->GetParent()
795           Если (ParentNode && CurrentPose->IsValidBindPose(ParentNode))
797             Возвращает true
804 Возвращает false
```

<a id="sym-415704"></a>

## UE::Interchange::Private::FFbxScene::AddHierarchy

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 808 · function

```
void UE::Interchange::Private::FFbxScene::AddHierarchy(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts)
```

AST · строки 808–838

```
810 Объявляет — FbxNode* RootNode = SDKScene->GetRootNode();
814 Объявляет — TArray<FbxNode*> ForceJointNodes = FindForceJointNode(SDKScene);
817 Вызывает FillCommonJointRootNode(SDKScene, ForceJointNodes)
819 Объявляет — FFbxJointMeshBindPoseGenerator FbxJointMeshBindPoseGenerator(SDKScene, Parser, Parser.GetUseFbxClustersForBindPoseMatrices());
821 Объявляет — bool bBadBindPoseMessageDisplay = false;
822 Вызывает AddHierarchyRecursively(nullptr, RootNode, SDKScene, NodeContainer, PayloadContexts, ForceJointNodes, bBadBindPoseMessageDisplay, FbxJointMeshBindPoseGenerator)
824 Объявляет — int32 NodeCount = SDKScene->GetNodeCount();
825 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodeCount; ++NodeIndex)
827   Если (FbxNode* Node = SDKScene->GetNode(NodeIndex))
829     Если (Node != RootNode)
831       Если (Node->GetParent() == nullptr)
833         Вызывает AddHierarchyRecursively(nullptr, Node, SDKScene, NodeContainer, PayloadContexts, ForceJointNodes, bBadBindPoseMessageDisplay, FbxJointMeshBindPoseGenerator)
```

<a id="sym-415705"></a>

## UE::Interchange::Private::FFbxScene::AddRigidAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 840 · function

```
void UE::Interchange::Private::FFbxScene::AddRigidAnimation(FbxNode * Node,const FbxScene * SDKScene,const int32 & AnimationIndex,const UInterchangeSceneNode * UnrealNode,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts) const
```

AST · строки 840–925

```
847 Объявляет — FbxAnimCurveNode* TranlsationCurveNode = nullptr;
848 Объявляет — FbxAnimCurveNode* RotationCurveNode = nullptr;
849 Объявляет — FbxAnimCurveNode* ScaleCurveNode = nullptr;
851 Объявляет — FbxAnimStack* AnimationStack = (FbxAnimStack*)SDKScene->GetSrcObject<FbxAnimStack>(AnimationIndex);
853 Объявляет — FbxProperty Property = Node->GetFirstProperty();
854 Цикл с условием — while (Property.IsValid())
856   Объявляет — EFbxType PropertyType = Property.GetPropertyDataType().GetType();
858   Если (FFbxAnimation::IsFbxPropertyTypeSupported(PropertyType))
860     Объявляет — FbxAnimCurveNode* CurveNode = Property.GetCurveNode(AnimationStack);
863     Если (CurveNode && CurveNode->IsAnimated())
867       Объявляет — const char* CurveNodeName = CurveNode->GetName();
868       Если (std::strcmp(CurveNodeName, FBXSDK_CURVENODE_TRANSLATION) == 0)
870         Записывает в TranlsationCurveNode значение CurveNode
872       Иначе
872         Если (std::strcmp(CurveNodeName, FBXSDK_CURVENODE_ROTATION) == 0)
874           Записывает в RotationCurveNode значение CurveNode
876         Иначе
876           Если (std::strcmp(CurveNodeName, FBXSDK_CURVENODE_SCALING) == 0)
878             Записывает в ScaleCurveNode значение CurveNode
882   Записывает в Property значение Node->GetNextProperty(Property)
886 Объявляет — constexpr int32 TranslationChannel = 0x0001 | 0x0002 | 0x0004;
887 Объявляет — constexpr int32 RotationChannel = 0x0008 | 0x0010 | 0x0020;
888 Объявляет — constexpr int32 ScaleChannel = 0x0040 | 0x0080 | 0x0100;
890 Объявляет — int32 UsedChannels = 0;
891 Если (TranlsationCurveNode)
893   Обновляет UsedChannels операцией |= с TranslationChannel
895 Если (RotationCurveNode)
897   Обновляет UsedChannels операцией |= с RotationChannel
899 Если (ScaleCurveNode)
901   Обновляет UsedChannels операцией |= с ScaleChannel
904 Если (UsedChannels)
906   Объявляет — TOptional<FString> PayloadKey;
908   Вызывает FFbxAnimation::AddRigidTransformAnimation(Parser, Node, AnimationIndex, TranlsationCurveNode, RotationCurveNode, ScaleCurveNode, PayloadContexts, PayloadKey)
910   Если (PayloadKey.IsSet())
912     Объявляет — UInterchangeTransformAnimationTrackNode* TransformAnimTrackNode = NewObject< UInterchangeTransformAnimationTrackNode >(&NodeContainer);
914     Объявляет — const FString TransformAnimTrackNodeName = FString::Printf(TEXT("%s"), *UnrealNode->GetDisplayLabel());
915     Объявляет — const FString TransformAnimTrackNodeUid = TEXT("\\AnimationTrack\\") + TransformAnimTrackNodeName;
917     Вызывает NodeContainer.SetupNode(TransformAnimTrackNode, TransformAnimTrackNodeUid, TransformAnimTrackNodeName, EInterchangeNodeContainerType::TranslatedAsset)
918     Вызывает TransformAnimTrackNode->SetCustomActorDependencyUid(*UnrealNode->GetUniqueID())
919     Вызывает TransformAnimTrackNode->SetCustomAnimationPayloadKey(PayloadKey.GetValue(), EInterchangeAnimationPayLoadType::CURVE)
920     Вызывает TransformAnimTrackNode->SetCustomUsedChannels(UsedChannels)
922     Вызывает ProcessCustomAttributes(Parser, Node, TransformAnimTrackNode)
```

<a id="sym-415706"></a>

## UE::Interchange::Private::FFbxScene::Internal_GetRootSkeleton

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 927 · function

```
FbxNode * UE::Interchange::Private::FFbxScene::Internal_GetRootSkeleton(FbxScene * SDKScene,FbxNode * Link,bool bIsCreatorBlender)
```

AST · строки 927–973

```
929 Объявляет — FbxNode* RootBone = Link;
933 Цикл с условием — while (RootBone && RootBone->GetParent())
935   Объявляет — bool bIsBlenderArmatureBone = false;
936   Если (bIsCreatorBlender)
941     Объявляет — const FString RootBoneParentName(RootBone->GetParent()->GetName());
942     Объявляет — FbxNode* GrandFather = RootBone->GetParent()->GetParent();
943     Записывает в bIsBlenderArmatureBone значение (GrandFather == nullptr || GrandFather == SDKScene->GetRootNode()) && (RootBoneParentName.Compare(TEXT("armature"), ESearchCase::IgnoreCase) == 0)
946   Объявляет — FbxNodeAttribute* Attr = RootBone->GetParent()->GetNodeAttribute();
947   Если (Attr && (Attr->GetAttributeType() == FbxNodeAttribute::eMesh || (Attr->GetAttributeType() == FbxNodeAttribute::eNull && !bIsBlenderArmatureBone) || Attr->GetAttributeType() == FbxNodeAttribute::eSkeleton) && RootBone->GetParent() != SDKScene->GetRootNode())
955     Если (Attr->GetAttributeType() == FbxNodeAttribute::eMesh)
957       Объявляет — FbxMesh* Mesh = (FbxMesh*)Attr;
958       Если (Mesh->GetDeformerCount(FbxDeformer::eSkin) > 0)
960         Выходит из ближайшего цикла или switch — break;
964     Записывает в RootBone значение RootBone->GetParent()
966   Иначе
968     Выходит из ближайшего цикла или switch — break;
972 Возвращает RootBone
```

<a id="sym-415707"></a>

## UE::Interchange::Private::FFbxScene::FillCommonJointRootNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 975 · function

```
void UE::Interchange::Private::FFbxScene::FillCommonJointRootNode(FbxScene * SDKScene,const TArray<FbxNode * > & ForceJointNodes)
```

AST · строки 975–1008

```
978 Объявляет — int32 NodeCount = SDKScene->GetNodeCount();
979 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodeCount; ++NodeIndex)
981   Если (FbxNode* Node = SDKScene->GetNode(NodeIndex))
983     Объявляет — bool bProcessNode = ForceJointNodes.Contains(Node);
984     Если (!bProcessNode)
986       Объявляет — const int32 AttributeCount = Node->GetNodeAttributeCount();
987       Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeCount; ++AttributeIndex)
989         Если (Node->GetNodeAttributeByIndex(AttributeIndex)->GetAttributeType() == FbxNodeAttribute::eSkeleton)
991           Записывает в bProcessNode значение true
992           Выходит из ближайшего цикла или switch — break;
996     Если (bProcessNode)
998       Если (FbxNode* Root = Internal_GetRootSkeleton(SDKScene, Node, Parser.IsCreatorBlender()))
1000         Если (!CommonJointRootNodes.Contains(Root))
1002           Вызывает CommonJointRootNodes.Add(Root, FFbxScene::FRootJointInfo(IsValidBindPose(SDKScene, Root)))
```

<a id="sym-415708"></a>

## UE::Interchange::Private::FFbxScene::FindForceJointNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1010 · function

```
TArray<FbxNode * > UE::Interchange::Private::FFbxScene::FindForceJointNode(FbxScene * SDKScene)
```

AST · строки 1010–1052

```
1012 Объявляет — TArray<FbxNode*> ForceJointNodes;
1014 Объявляет — int32 GeometryCount = SDKScene->GetGeometryCount();
1015 Цикл — for (int32 GeometryIndex = 0; GeometryIndex < GeometryCount; ++GeometryIndex)
1017   Объявляет — FbxGeometry* Geometry = SDKScene->GetGeometry(GeometryIndex);
1018   Если (Geometry->GetAttributeType() != FbxNodeAttribute::eMesh)
1020     Переходит к следующей итерации — continue;
1022   Объявляет — const FbxMesh* Mesh = static_cast<FbxMesh*>(Geometry);
1023   Если (!Mesh)
1025     Переходит к следующей итерации — continue;
1027   Объявляет — const int32 SkinDeformerCount = Mesh->GetDeformerCount(FbxDeformer::eSkin);
1028   Цикл — for (int32 DeformerIndex = 0; DeformerIndex < SkinDeformerCount; DeformerIndex++)
1030     Объявляет — FbxSkin* Skin = (FbxSkin*)Mesh->GetDeformer(DeformerIndex, FbxDeformer::eSkin);
1031     Если (!ensure(Skin))
1033       Переходит к следующей итерации — continue;
1035     Объявляет — const int32 ClusterCount = Skin->GetClusterCount();
1036     Цикл — for (int32 ClusterIndex = 0; ClusterIndex < ClusterCount; ClusterIndex++)
1038       Объявляет — FbxCluster* Cluster = Skin->GetCluster(ClusterIndex);
1042       Если (!Cluster || (FCStringAnsi::Strcmp(Cluster->GetUserDataID(), "Maya_ClusterHint") == 0 && FCStringAnsi::Strcmp(Cluster->GetUserData(), "CompensationCluster") == 0))
1044         Переходит к следующей итерации — continue;
1046       Вызывает ForceJointNodes.AddUnique(Cluster->GetLink())
1051 Возвращает ForceJointNodes
```

<a id="sym-415709"></a>

## UE::Interchange::Private::FFbxScene::AddAnimationRecursively

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1054 · function

```
void UE::Interchange::Private::FFbxScene::AddAnimationRecursively(FbxNode * Node,FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts,UInterchangeSkeletalAnimationTrackNode * SkeletalAnimationTrackNode,bool SkeletalAnimationAddedToContainer,const FString & RootSceneNodeUid,const TSet<FString> & SkeletonRootNodeUids,const int32 & AnimationIndex,const TArray<FbxNode * > & ForceJointNodes)
```

AST · строки 1054–1193

```
1063 Объявляет — FString NodeUniqueID = Parser.GetFbxHelper()->GetFbxNodeHierarchyName(Node);
1064 Объявляет — const bool bIsRootNode = Node == SDKScene->GetRootNode();
1065 Если (UInterchangeSceneNode* UnrealNode = const_cast<UInterchangeSceneNode*>(Cast< UInterchangeSceneNode >(NodeContainer.GetNode(NodeUniqueID))))
1067   Объявляет — bool HasSkeletonAttribute = false;
1068   Объявляет — auto ApplySkeletonAttribute = [this, &SDKScene, &HasSkeletonAttribute, &SkeletonRootNodeUids, &NodeUniqueID, &SkeletalAnimationTrackNode, &UnrealNode, &AnimationIndex, &NodeContainer, &Node]() { HasSkeletonAttribute = true; if (SkeletonRootNodeUids.Contains(NodeUniqueID)) { FbxAnimStack* CurrentAnimationStack = (FbxAnimStack*)SDKScene->GetSrcObject<FbxAnimStack>(AnimationIndex); FString TrackNodeUid = CreateTrackNodeUid(UnrealNode->GetUniqueID(), AnimationIndex); NodeContainer.BreakableIterateNodesOfType<UInterchangeSkeletalAnimationTrackNode>([&TrackNodeUid, &SkeletalAnimationTrackNode](const FString& NodeUid, UInterchangeSkeletalAnimationTrackNode* Node) { if (NodeUid == TrackNodeUid) { SkeletalAnimationTrackNode = Node; return true; } return false; }); if(!SkeletalAnimationTrackNode) { SkeletalAnimationTrackNode = NewObject< UInterchangeSkeletalAnimationTrackNode >(&NodeContainer); //In this specific instance, the processing of AnimationSequence and their existance are dependent on the "up-coming" nodes // (aka the root skeleton node should create the SkeletalAnimationTrackNode, but it really only should exist if at least 1 of the joints of the Skeleton has animation.) // (this could potentially be done in a neater way by passing down the stack the SkeleotnNodeUid instead of a potentially 'fake' UInterchangeSkeletalAnimationTrackNode.) SkeletalAnimationTrackNode->InitializeNode(TrackNodeUid, Parser.GetFbxHelper()->GetFbxObjectName(CurrentAnimationStack), EInterchangeNodeContainerType::TranslatedAsset); } double FrameRate = FbxTime::GetFrameRate(SDKScene->GetGlobalSettings().GetTimeMode()); SkeletalAnimationTrackNode->SetCustomAnimationSampleRate(FrameRate); SkeletalAnimationTrackNode->SetCustomSkeletonNodeUid(UnrealNode->GetUniqueID()); //Calculate AnimationTime: //Node animated time interval (Animated time for all concern bones under the skeletalmesh root bone) FbxTimeSpan AnimatedInterval(FBXSDK_TIME_INFINITE, FBXSDK_TIME_MINUS_INFINITE); Node->GetAnimationInterval(AnimatedInterval, CurrentAnimationStack); SkeletalAnimationTrackNode->SetCustomAnimationStartTime(AnimatedInterval.GetStart().GetSecondDouble()); SkeletalAnimationTrackNode->SetCustomAnimationStopTime(AnimatedInterval.GetStop().GetSecondDouble()); //Animation stack time interval (Source timeline interval) // Note - can be less or more the bones animationlength, it can be configure when exporting by manipulating the timeline in the dcc (Maya have a range cursor on the timeline) FbxTimeSpan AnimStackInterval(FBXSDK_TIME_INFINITE, FBXSDK_TIME_MINUS_INFINITE); AnimStackInterval = CurrentAnimationStack->GetLocalTimeSpan(); //AnimStackInterval represent the animation time line setup in the DCC SkeletalAnimationTrackNode->SetCustomSourceTimelineAnimationStartTime(AnimStackInterval.GetStart().GetSecondDouble()); SkeletalAnimationTrackNode->SetCustomSourceTimelineAnimationStopTime(AnimStackInterval.GetStop().GetSecondDouble()); return true; } return false; };
1121   Объявляет — bool bIsNodeContainJointAttribute = false;
1123   Объявляет — int32 AttributeCount = Node->GetNodeAttributeCount();
1125   Объявляет — bool bNewSkeletalAnimationStarted = false;
1127   Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeCount && !HasSkeletonAttribute; ++AttributeIndex)
1129     Объявляет — FbxNodeAttribute* NodeAttribute = Node->GetNodeAttributeByIndex(AttributeIndex);
1130     Выбор ветви — switch (NodeAttribute->GetAttributeType())
1132       Ветка FbxNodeAttribute::eNull
1133         Если (!IsNodeUnderCommonJointRootNode(Node, CommonJointRootNodes))
1136           Выходит из ближайшего цикла или switch — break;
1138       Ветка FbxNodeAttribute::eSkeleton
1139         Записывает в bIsNodeContainJointAttribute значение true
1140         Записывает в bNewSkeletalAnimationStarted значение ApplySkeletonAttribute() || bNewSkeletalAnimationStarted
1141         Выходит из ближайшего цикла или switch — break;
1142       Ветка default
1143         Выходит из ближайшего цикла или switch — break;
1147   Если (!bIsNodeContainJointAttribute)
1150     Если (ForceJointNodes.Contains(Node))
1152       Записывает в bNewSkeletalAnimationStarted значение ApplySkeletonAttribute() || bNewSkeletalAnimationStarted
1154     Иначе
1154       Если (!bIsRootNode && IsNodeUnderCommonJointRootNode(Node, CommonJointRootNodes))
1156         Записывает в bNewSkeletalAnimationStarted значение ApplySkeletonAttribute() || bNewSkeletalAnimationStarted
1160   Если (bNewSkeletalAnimationStarted)
1162     Вызывает ProcessCustomAttributes(Parser, Node, SkeletalAnimationTrackNode)
1165   Если (!HasSkeletonAttribute)
1169     Записывает в SkeletalAnimationTrackNode значение nullptr
1171     Записывает в SkeletalAnimationAddedToContainer значение false
1173   Иначе
1173     Если (SkeletalAnimationTrackNode)
1176       Если (FFbxAnimation::AddSkeletalTransformAnimation(NodeContainer, SDKScene, Parser, Node, UnrealNode, PayloadContexts, SkeletalAnimationTrackNode, AnimationIndex, bNewSkeletalAnimationStarted) && !SkeletalAnimationAddedToContainer)
1179         Записывает в SkeletalAnimationAddedToContainer значение true
1180         Вызывает NodeContainer.AddNode(SkeletalAnimationTrackNode)
1184   Вызывает AddRigidAnimation(Node, SDKScene, AnimationIndex, UnrealNode, NodeContainer, PayloadContexts)
1187 Объявляет — const int32 ChildCount = Node->GetChildCount();
1188 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildCount; ++ChildIndex)
1190   Объявляет — FbxNode* ChildNode = Node->GetChild(ChildIndex);
1191   Вызывает AddAnimationRecursively(ChildNode, SDKScene, NodeContainer, PayloadContexts, SkeletalAnimationTrackNode, SkeletalAnimationAddedToContainer, RootSceneNodeUid, SkeletonRootNodeUids, AnimationIndex, ForceJointNodes)
```

<a id="sym-415710"></a>

## UE::Interchange::Private::FFbxScene::AddAnimationRecursively::__anon3ae35e670302

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1069 · function

```
UE::Interchange::Private::FFbxScene::AddAnimationRecursively::__anon3ae35e670302()
```

Лямбда AST · строки 1069–1119

```
1068 Захват лямбды — [this, &SDKScene, &HasSkeletonAttribute, &SkeletonRootNodeUids, &NodeUniqueID, &SkeletalAnimationTrackNode, &UnrealNode, &AnimationIndex, &NodeContainer, &Node]
1070 Записывает в HasSkeletonAttribute значение true
1071 Если (SkeletonRootNodeUids.Contains(NodeUniqueID))
1073   Объявляет — FbxAnimStack* CurrentAnimationStack = (FbxAnimStack*)SDKScene->GetSrcObject<FbxAnimStack>(AnimationIndex);
1074   Объявляет — FString TrackNodeUid = CreateTrackNodeUid(UnrealNode->GetUniqueID(), AnimationIndex);
1075   Вызывает NodeContainer.BreakableIterateNodesOfType<UInterchangeSkeletalAnimationTrackNode>([&TrackNodeUid, &SkeletalAnimationTrackNode](const FString& NodeUid, UInterchangeSkeletalAnimationTrackNode* Node) { if (NodeUid == TrackNodeUid) { SkeletalAnimationTrackNode = Node; return true; } return false; })
1085   Если (!SkeletalAnimationTrackNode)
1087     Записывает в SkeletalAnimationTrackNode значение NewObject< UInterchangeSkeletalAnimationTrackNode >(&NodeContainer)
1091     Вызывает SkeletalAnimationTrackNode->InitializeNode(TrackNodeUid, Parser.GetFbxHelper()->GetFbxObjectName(CurrentAnimationStack), EInterchangeNodeContainerType::TranslatedAsset)
1094   Объявляет — double FrameRate = FbxTime::GetFrameRate(SDKScene->GetGlobalSettings().GetTimeMode());
1095   Вызывает SkeletalAnimationTrackNode->SetCustomAnimationSampleRate(FrameRate)
1097   Вызывает SkeletalAnimationTrackNode->SetCustomSkeletonNodeUid(UnrealNode->GetUniqueID())
1102   Объявляет — FbxTimeSpan AnimatedInterval(FBXSDK_TIME_INFINITE, FBXSDK_TIME_MINUS_INFINITE);
1103   Вызывает Node->GetAnimationInterval(AnimatedInterval, CurrentAnimationStack)
1104   Вызывает SkeletalAnimationTrackNode->SetCustomAnimationStartTime(AnimatedInterval.GetStart().GetSecondDouble())
1105   Вызывает SkeletalAnimationTrackNode->SetCustomAnimationStopTime(AnimatedInterval.GetStop().GetSecondDouble())
1109   Объявляет — FbxTimeSpan AnimStackInterval(FBXSDK_TIME_INFINITE, FBXSDK_TIME_MINUS_INFINITE);
1110   Записывает в AnimStackInterval значение CurrentAnimationStack->GetLocalTimeSpan()
1113   Вызывает SkeletalAnimationTrackNode->SetCustomSourceTimelineAnimationStartTime(AnimStackInterval.GetStart().GetSecondDouble())
1114   Вызывает SkeletalAnimationTrackNode->SetCustomSourceTimelineAnimationStopTime(AnimStackInterval.GetStop().GetSecondDouble())
1115   Возвращает true
1118 Возвращает false
```

<a id="sym-415711"></a>

## UE::Interchange::Private::FFbxScene::AddAnimationRecursively::__anon3ae35e670302::__anon3ae35e670402

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1076 · function

```
UE::Interchange::Private::FFbxScene::AddAnimationRecursively::__anon3ae35e670302::__anon3ae35e670402(const FString& NodeUid, UInterchangeSkeletalAnimationTrackNode* Node)
```

Лямбда AST · строки 1076–1083

```
1075 Захват лямбды — [&TrackNodeUid, &SkeletalAnimationTrackNode]
1077 Если (NodeUid == TrackNodeUid)
1079   Записывает в SkeletalAnimationTrackNode значение Node
1080   Возвращает true
1082 Возвращает false
```

<a id="sym-415712"></a>

## UE::Interchange::Private::FFbxScene::AddAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1195 · function

```
void UE::Interchange::Private::FFbxScene::AddAnimation(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts)
```

AST · строки 1195–1325

```
1197 Объявляет — FbxNode* RootNode = SDKScene->GetRootNode();
1198 Объявляет — FString RootSceneNodeUniqueID = Parser.GetFbxHelper()->GetFbxNodeHierarchyName(RootNode);
1202 Объявляет — TArray<FbxNode*> ForceJointNodes = FindForceJointNode(SDKScene);
1205 Объявляет — TSet<FString> SkeletonRootNodeUids;
1206 Вызывает NodeContainer.IterateNodesOfType<UInterchangeMeshNode>([&](const FString& NodeUid, UInterchangeMeshNode* MeshNode) { //Find the root joint for this MeshGeometry FString JointNodeUid; FString ParentNodeUid; MeshNode->GetSkeletonDependency(0, JointNodeUid); ParentNodeUid = JointNodeUid; while (!JointNodeUid.Equals(UInterchangeBaseNode::InvalidNodeUid())) { if (const UInterchangeSceneNode* Node = Cast< UInterchangeSceneNode >(NodeContainer.GetNode(ParentNodeUid))) { if (Node->IsA(UInterchangeJointNode::StaticClass())) { JointNodeUid = ParentNodeUid; ParentNodeUid = Node->GetParentUid(); } else { break; } } else { break; } } if (!JointNodeUid.Equals(UInterchangeBaseNode::InvalidNodeUid())) { SkeletonRootNodeUids.Add(JointNodeUid); } })
1241 Если (SkeletonRootNodeUids.Num() == 0)
1243   Вызывает NodeContainer.IterateNodesOfType<UInterchangeSceneNode>([&](const FString& NodeUid, UInterchangeSceneNode* SceneNode) { if (SceneNode->IsA(UInterchangeJointNode::StaticClass())) { //Find the root joint for this MeshGeometry FString JointNodeUid = NodeUid; FString ParentNodeUid = SceneNode->GetParentUid(); while (!JointNodeUid.Equals(UInterchangeBaseNode::InvalidNodeUid())) { if (const UInterchangeSceneNode* Node = Cast< UInterchangeSceneNode >(NodeContainer.GetNode(ParentNodeUid))) { if (Node->IsA(UInterchangeJointNode::StaticClass())) { JointNodeUid = ParentNodeUid; ParentNodeUid = Node->GetParentUid(); } else { break; } } else { break; } } if (!JointNodeUid.Equals(UInterchangeBaseNode::InvalidNodeUid())) { SkeletonRootNodeUids.Add(JointNodeUid); } } })
1279 Объявляет — int32 NumAnimations = SDKScene->GetSrcObjectCount<FbxAnimStack>();
1282 Цикл — for (int32 AnimationIndex = 0; AnimationIndex < NumAnimations; AnimationIndex++)
1284   Вызывает AddAnimationRecursively(RootNode, SDKScene, NodeContainer, PayloadContexts, nullptr, false, RootSceneNodeUniqueID, SkeletonRootNodeUids, AnimationIndex, ForceJointNodes)
1285   Объявляет — int32 NodeCount = SDKScene->GetNodeCount();
1286   Цикл — for (int32 NodeIndex = 0; NodeIndex < NodeCount; ++NodeIndex)
1288     Если (FbxNode* Node = SDKScene->GetNode(NodeIndex))
1290       Если (Node != RootNode)
1292         Если (Node->GetParent() == nullptr)
1294           Вызывает AddAnimationRecursively(Node, SDKScene, NodeContainer, PayloadContexts, nullptr, false, RootSceneNodeUniqueID, SkeletonRootNodeUids, AnimationIndex, ForceJointNodes)
1301 Объявляет — TArray<FString> TransformAnimTrackNodeUids;
1302 Вызывает NodeContainer.IterateNodesOfType<UInterchangeAnimationTrackNode>([&](const FString& NodeUid, UInterchangeAnimationTrackNode* TransformAnimationTrackNode) { TransformAnimTrackNodeUids.Add(NodeUid); })
1308 Если (TransformAnimTrackNodeUids.Num() > 0)
1310   Объявляет — UInterchangeAnimationTrackSetNode* TrackSetNode = NewObject< UInterchangeAnimationTrackSetNode >(&NodeContainer);
1312   Объявляет — double FrameRate = FbxTime::GetFrameRate(SDKScene->GetGlobalSettings().GetTimeMode());
1313   Вызывает TrackSetNode->SetCustomFrameRate(FrameRate)
1315   Объявляет — const FString AnimTrackSetNodeUid = TEXT("\\Animation\\") + FString(RootNode->GetName());
1316   Объявляет — const FString AnimTrackSetNodeDisplayLabel = FString(RootNode->GetName()) + TEXT("_TrackSetNode");
1318   Вызывает NodeContainer.SetupNode(TrackSetNode, AnimTrackSetNodeUid, AnimTrackSetNodeDisplayLabel, EInterchangeNodeContainerType::TranslatedAsset)
1320   Перебор — for (const FString& TransformAnimTrackNodeUid : TransformAnimTrackNodeUids)
1322     Вызывает TrackSetNode->AddCustomAnimationTrackUid(TransformAnimTrackNodeUid)
```

<a id="sym-415713"></a>

## UE::Interchange::Private::FFbxScene::AddAnimation::__anon3ae35e670502

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1207 · function

```
UE::Interchange::Private::FFbxScene::AddAnimation::__anon3ae35e670502(const FString& NodeUid, UInterchangeMeshNode* MeshNode)
```

Лямбда AST · строки 1207–1238

```
1206 Захват лямбды — [&]
1209 Объявляет — FString JointNodeUid;
1210 Объявляет — FString ParentNodeUid;
1211 Вызывает MeshNode->GetSkeletonDependency(0, JointNodeUid)
1212 Записывает в ParentNodeUid значение JointNodeUid
1214 Цикл с условием — while (!JointNodeUid.Equals(UInterchangeBaseNode::InvalidNodeUid()))
1216   Если (const UInterchangeSceneNode* Node = Cast< UInterchangeSceneNode >(NodeContainer.GetNode(ParentNodeUid)))
1218     Если (Node->IsA(UInterchangeJointNode::StaticClass()))
1220       Записывает в JointNodeUid значение ParentNodeUid
1221       Записывает в ParentNodeUid значение Node->GetParentUid()
1223     Иначе
1225       Выходит из ближайшего цикла или switch — break;
1228   Иначе
1230     Выходит из ближайшего цикла или switch — break;
1234 Если (!JointNodeUid.Equals(UInterchangeBaseNode::InvalidNodeUid()))
1236   Вызывает SkeletonRootNodeUids.Add(JointNodeUid)
```

<a id="sym-415714"></a>

## UE::Interchange::Private::FFbxScene::AddAnimation::__anon3ae35e670602

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1244 · function

```
UE::Interchange::Private::FFbxScene::AddAnimation::__anon3ae35e670602(const FString& NodeUid, UInterchangeSceneNode* SceneNode)
```

Лямбда AST · строки 1244–1276

```
1243 Захват лямбды — [&]
1245 Если (SceneNode->IsA(UInterchangeJointNode::StaticClass()))
1248   Объявляет — FString JointNodeUid = NodeUid;
1249   Объявляет — FString ParentNodeUid = SceneNode->GetParentUid();
1251   Цикл с условием — while (!JointNodeUid.Equals(UInterchangeBaseNode::InvalidNodeUid()))
1253     Если (const UInterchangeSceneNode* Node = Cast< UInterchangeSceneNode >(NodeContainer.GetNode(ParentNodeUid)))
1255       Если (Node->IsA(UInterchangeJointNode::StaticClass()))
1257         Записывает в JointNodeUid значение ParentNodeUid
1258         Записывает в ParentNodeUid значение Node->GetParentUid()
1260       Иначе
1262         Выходит из ближайшего цикла или switch — break;
1265     Иначе
1267       Выходит из ближайшего цикла или switch — break;
1271   Если (!JointNodeUid.Equals(UInterchangeBaseNode::InvalidNodeUid()))
1273     Вызывает SkeletonRootNodeUids.Add(JointNodeUid)
```

<a id="sym-415715"></a>

## UE::Interchange::Private::FFbxScene::AddAnimation::__anon3ae35e670702

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1303 · function

```
UE::Interchange::Private::FFbxScene::AddAnimation::__anon3ae35e670702(const FString& NodeUid, UInterchangeAnimationTrackNode* TransformAnimationTrackNode)
```

Лямбда AST · строки 1303–1305

```
1302 Захват лямбды — [&]
1304 Вызывает TransformAnimTrackNodeUids.Add(NodeUid)
```

<a id="sym-415716"></a>

## UE::Interchange::Private::FFbxScene::AddMorphTargetAnimations

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1327 · function

```
void UE::Interchange::Private::FFbxScene::AddMorphTargetAnimations(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts,const TArray<FMorphTargetAnimationBuildingData> & MorphTargetAnimationsBuildingData)
```

AST · строки 1327–1467

```
1330 Объявляет — TMap<const UInterchangeSceneNode*, TMap<int32, TArray<FMorphTargetAnimationBuildingData>>> MorphTargetAnimationsBuildingDataGrouped;
1332 Объявляет — TMap<FString, FString> EvaluatedJoints;
1333 Перебор — for (const FMorphTargetAnimationBuildingData& MorphTargetAnimationBuildingData : MorphTargetAnimationsBuildingData)
1335   Если (MorphTargetAnimationBuildingData.StartTime == MorphTargetAnimationBuildingData.StopTime)
1338     Переходит к следующей итерации — continue;
1341   Объявляет — TSet<FString> SkeletonUids;
1343   Если (MorphTargetAnimationBuildingData.InterchangeMeshNode->IsSkinnedMesh())
1346     Объявляет — TArray<FString> SkeletonDependencies;
1347     Вызывает MorphTargetAnimationBuildingData.InterchangeMeshNode->GetSkeletonDependencies(SkeletonDependencies)
1348     Перебор — for (const FString& SkeletonDependency : SkeletonDependencies)
1350       Объявляет — FString JointNodeUid = SkeletonDependency;
1351       Объявляет — FString& RootJointNodeForJoint = EvaluatedJoints.FindOrAdd(JointNodeUid);
1352       Если (!RootJointNodeForJoint.IsEmpty())
1354         Вызывает SkeletonUids.Add(RootJointNodeForJoint)
1356       Иначе
1358         Объявляет — FString ParentNodeUid = SkeletonDependency;
1359         Цикл с условием — while (!JointNodeUid.Equals(UInterchangeBaseNode::InvalidNodeUid()))
1361           Если (const UInterchangeSceneNode* Node = Cast< UInterchangeSceneNode >(NodeContainer.GetNode(ParentNodeUid)))
1363             Если (Node->IsA(UInterchangeJointNode::StaticClass()))
1365               Записывает в JointNodeUid значение ParentNodeUid
1366               Записывает в ParentNodeUid значение Node->GetParentUid()
1368             Иначе
1370               Выходит из ближайшего цикла или switch — break;
1373           Иначе
1375             Выходит из ближайшего цикла или switch — break;
1379         Если (!JointNodeUid.Equals(UInterchangeBaseNode::InvalidNodeUid()))
1381           Записывает в RootJointNodeForJoint значение JointNodeUid
1382           Вызывает SkeletonUids.Add(JointNodeUid)
1387   Иначе
1391     Вызывает NodeContainer.IterateNodesOfType<UInterchangeSceneNode>([&](const FString& NodeUid, UInterchangeSceneNode* SceneNode) { FString AssetInstanceUid; if (SceneNode->GetCustomAssetInstanceUid(AssetInstanceUid) && AssetInstanceUid == MorphTargetAnimationBuildingData.InterchangeMeshNode->GetUniqueID()) { SkeletonUids.Add(SceneNode->GetUniqueID()); } })
1400     Если (SkeletonUids.Num() == 0)
1403       Объявляет — FbxNode* RootNode = SDKScene->GetRootNode();
1404       Вызывает SkeletonUids.Add(Parser.GetFbxHelper()->GetFbxNodeHierarchyName(RootNode))
1408   Перебор — for (const FString& SkeletonUid : SkeletonUids)
1410     Если (const UInterchangeSceneNode* SkeletonNode = Cast< UInterchangeSceneNode >(NodeContainer.GetNode(SkeletonUid)))
1413       Объявляет — TMap<int32, TArray<FMorphTargetAnimationBuildingData>>& MorphTargetAnimationPerAnimationIndex = MorphTargetAnimationsBuildingDataGrouped.FindOrAdd(SkeletonNode);
1415       Объявляет — TArray<FMorphTargetAnimationBuildingData>& MorphTargetAnimations = MorphTargetAnimationPerAnimationIndex.FindOrAdd(MorphTargetAnimationBuildingData.AnimationIndex);
1416       Вызывает MorphTargetAnimations.Add(MorphTargetAnimationBuildingData)
1421 Перебор — for (const TPair<const UInterchangeSceneNode*, TMap<int32, TArray<FMorphTargetAnimationBuildingData>>>& MorphTargetAnimationBuildingDataGrouped : MorphTargetAnimationsBuildingDataGrouped)
1423   Объявляет — const UInterchangeSceneNode* SkeletonNode = MorphTargetAnimationBuildingDataGrouped.Key;
1424   Объявляет — FString SkeletonDisplayLabel = SkeletonNode->GetDisplayLabel();
1426   Перебор — for (const TPair<int32, TArray<FMorphTargetAnimationBuildingData>>& MorphTargetAnimationsBuildingDataPerSkeleton : MorphTargetAnimationBuildingDataGrouped.Value)
1428     Объявляет — int32 AnimationIndex = MorphTargetAnimationsBuildingDataPerSkeleton.Key;
1430     Объявляет — FbxAnimStack* CurrentAnimationStack = (FbxAnimStack*)SDKScene->GetSrcObject<FbxAnimStack>(AnimationIndex);
1431     Объявляет — FbxTimeSpan TimeSpan = CurrentAnimationStack->GetLocalTimeSpan();
1433     Объявляет — UInterchangeSkeletalAnimationTrackNode* SkeletalAnimationTrackNode = nullptr;
1434     Объявляет — FString TrackNodeUid = CreateTrackNodeUid(SkeletonNode->GetUniqueID(), AnimationIndex);
1435     Вызывает NodeContainer.BreakableIterateNodesOfType<UInterchangeSkeletalAnimationTrackNode>([&TrackNodeUid, &SkeletalAnimationTrackNode](const FString& NodeUid, UInterchangeSkeletalAnimationTrackNode* Node) { if (NodeUid == TrackNodeUid) { SkeletalAnimationTrackNode = Node; return true; } return false; })
1445     Если (!SkeletalAnimationTrackNode)
1447       Записывает в SkeletalAnimationTrackNode значение NewObject< UInterchangeSkeletalAnimationTrackNode >(&NodeContainer)
1448       Вызывает NodeContainer.SetupNode(SkeletalAnimationTrackNode, TrackNodeUid, Parser.GetFbxHelper()->GetFbxObjectName(CurrentAnimationStack), EInterchangeNodeContainerType::TranslatedAsset)
1450       Объявляет — double FrameRate = FbxTime::GetFrameRate(SDKScene->GetGlobalSettings().GetTimeMode());
1451       Вызывает SkeletalAnimationTrackNode->SetCustomAnimationSampleRate(FrameRate)
1453       Вызывает SkeletalAnimationTrackNode->SetCustomSkeletonNodeUid(SkeletonNode->GetUniqueID())
1455       Вызывает SkeletalAnimationTrackNode->SetCustomAnimationStartTime(TimeSpan.GetStart().GetSecondDouble())
1456       Вызывает SkeletalAnimationTrackNode->SetCustomAnimationStopTime(TimeSpan.GetStop().GetSecondDouble())
1459     Вызывает ProcessCustomAttributes(Parser, CurrentAnimationStack, SkeletalAnimationTrackNode)
1461     Перебор — for (const FMorphTargetAnimationBuildingData& MorphTargetAnimationBuildingDataPerSkeletonPerAnimationIndex : MorphTargetAnimationsBuildingDataPerSkeleton.Value)
1463       Вызывает UE::Interchange::Private::FFbxAnimation::AddMorphTargetCurvesAnimation(SDKScene, Parser, SkeletalAnimationTrackNode, PayloadContexts, MorphTargetAnimationBuildingDataPerSkeletonPerAnimationIndex)
```

<a id="sym-415717"></a>

## UE::Interchange::Private::FFbxScene::AddMorphTargetAnimations::__anon3ae35e670802

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1392 · function

```
UE::Interchange::Private::FFbxScene::AddMorphTargetAnimations::__anon3ae35e670802(const FString& NodeUid, UInterchangeSceneNode* SceneNode)
```

Лямбда AST · строки 1392–1398

```
1391 Захват лямбды — [&]
1393 Объявляет — FString AssetInstanceUid;
1394 Если (SceneNode->GetCustomAssetInstanceUid(AssetInstanceUid) && AssetInstanceUid == MorphTargetAnimationBuildingData.InterchangeMeshNode->GetUniqueID())
1396   Вызывает SkeletonUids.Add(SceneNode->GetUniqueID())
```

<a id="sym-415718"></a>

## UE::Interchange::Private::FFbxScene::AddMorphTargetAnimations::__anon3ae35e670902

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.cpp, строка 1436 · function

```
UE::Interchange::Private::FFbxScene::AddMorphTargetAnimations::__anon3ae35e670902(const FString& NodeUid, UInterchangeSkeletalAnimationTrackNode* Node)
```

Лямбда AST · строки 1436–1443

```
1435 Захват лямбды — [&TrackNodeUid, &SkeletalAnimationTrackNode]
1437 Если (NodeUid == TrackNodeUid)
1439   Записывает в SkeletalAnimationTrackNode значение Node
1440   Возвращает true
1442 Возвращает false
```

<a id="sym-415719"></a>

## UE::Interchange::Private::FFbxScene::FFbxScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 31 · function

```
UE::Interchange::Private::FFbxScene::FFbxScene(FFbxParser & InParser)
```

AST · строки 31–33

```
32 Инициализирует — : Parser(InParser)
33 Пустое тело функции.
```

<a id="sym-415720"></a>

## UE::Interchange::Private::FFbxScene::AddHierarchy

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 35 · prototype

```
void UE::Interchange::Private::FFbxScene::AddHierarchy(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts)
```

[Разбор связанной реализации](symbols-0416.md#sym-415704)

<a id="sym-415721"></a>

## UE::Interchange::Private::FFbxScene::AddAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 36 · prototype

```
void UE::Interchange::Private::FFbxScene::AddAnimation(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts)
```

[Разбор связанной реализации](symbols-0416.md#sym-415712)

<a id="sym-415722"></a>

## UE::Interchange::Private::FFbxScene::AddMorphTargetAnimations

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 37 · prototype

```
void UE::Interchange::Private::FFbxScene::AddMorphTargetAnimations(FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts,const TArray<FMorphTargetAnimationBuildingData> & MorphTargetAnimationsBuildingData)
```

[Разбор связанной реализации](symbols-0416.md#sym-415716)

<a id="sym-415723"></a>

## UE::Interchange::Private::FFbxScene::FRootJointInfo::FRootJointInfo

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 41 · function

```
UE::Interchange::Private::FFbxScene::FRootJointInfo::FRootJointInfo(bool InValue)
```

AST · строки 41–41

```
41 Инициализирует — : bValidBindPose(InValue)
41 Пустое тело функции.
```

<a id="sym-415724"></a>

## UE::Interchange::Private::FFbxScene::CreateMeshNodeReference

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 47 · prototype

```
void UE::Interchange::Private::FFbxScene::CreateMeshNodeReference(UInterchangeSceneNode * UnrealSceneNode,FbxNodeAttribute * NodeAttribute,UInterchangeBaseNodeContainer & NodeContainer,const FTransform & GeometricTransform,const FTransform & PivotNodeTransform)
```

[Разбор связанной реализации](symbols-0416.md#sym-415690)

<a id="sym-415725"></a>

## UE::Interchange::Private::FFbxScene::CreateCameraNodeReference

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 48 · prototype

```
void UE::Interchange::Private::FFbxScene::CreateCameraNodeReference(UInterchangeSceneNode * UnrealSceneNode,FbxNodeAttribute * NodeAttribute,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415692)

<a id="sym-415726"></a>

## UE::Interchange::Private::FFbxScene::CreateLightNodeReference

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 49 · prototype

```
void UE::Interchange::Private::FFbxScene::CreateLightNodeReference(UInterchangeSceneNode * UnrealSceneNode,FbxNodeAttribute * NodeAttribute,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415693)

<a id="sym-415727"></a>

## UE::Interchange::Private::FFbxScene::AddHierarchyRecursively

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 51 · prototype

```
void UE::Interchange::Private::FFbxScene::AddHierarchyRecursively(UInterchangeSceneNode * UnrealParentNode,FbxNode * Node,FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts,const TArray<FbxNode * > & ForceJointNodes,bool & bBadBindPoseMessageDisplay,FFbxJointMeshBindPoseGenerator & FbxJointMeshBindPoseGenerator)
```

[Разбор связанной реализации](symbols-0416.md#sym-415698)

<a id="sym-415728"></a>

## UE::Interchange::Private::FFbxScene::AddAnimationRecursively

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 60 · prototype

```
void UE::Interchange::Private::FFbxScene::AddAnimationRecursively(FbxNode * Node,FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts,UInterchangeSkeletalAnimationTrackNode * SkeletalAnimationTrackNode,bool SkeletalAnimationAddedToContainer,const FString & RootSceneNodeUid,const TSet<FString> & SkeletonRootNodeUids,const int32 & AnimationIndex,const TArray<FbxNode * > & ForceJointNodes)
```

[Разбор связанной реализации](symbols-0416.md#sym-415709)

<a id="sym-415729"></a>

## UE::Interchange::Private::FFbxScene::CreateUnrealSceneNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 70 · prototype

```
UInterchangeSceneNode * UE::Interchange::Private::FFbxScene::CreateUnrealSceneNode(UInterchangeSceneNode * UnrealParentNode,FbxNode * Node,FbxScene * SDKScene,UInterchangeBaseNodeContainer & NodeContainer,const TArray<FbxNode * > & ForceJointNodes,bool & bBadBindPoseMessageDisplay,FFbxJointMeshBindPoseGenerator & FbxJointMeshBindPoseGenerator)
```

[Разбор связанной реализации](symbols-0416.md#sym-415700)

<a id="sym-415730"></a>

## UE::Interchange::Private::FFbxScene::CreateUnrealSceneNodeInternal

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 81 · prototype

```
T * UE::Interchange::Private::FFbxScene::CreateUnrealSceneNodeInternal(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeName,const FString & NodeUID,const FString & ParentNodeUID)
```

[Разбор связанной реализации](symbols-0416.md#sym-415702)

<a id="sym-415731"></a>

## UE::Interchange::Private::FFbxScene::AddRigidAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 83 · prototype

```
void UE::Interchange::Private::FFbxScene::AddRigidAnimation(FbxNode * Node,const FbxScene * SDKScene,const int32 & AnimationIndex,const UInterchangeSceneNode * UnrealNode,UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,TSharedPtr<FPayloadContextBase,ESPMode::ThreadSafe>> & PayloadContexts) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415705)

<a id="sym-415732"></a>

## UE::Interchange::Private::FFbxScene::FillCommonJointRootNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 90 · prototype

```
void UE::Interchange::Private::FFbxScene::FillCommonJointRootNode(FbxScene * SDKScene,const TArray<FbxNode * > & ForceJointNodes)
```

[Разбор связанной реализации](symbols-0416.md#sym-415707)

<a id="sym-415733"></a>

## UE::Interchange::Private::FFbxScene::ParseMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 92 · prototype

```
void UE::Interchange::Private::FFbxScene::ParseMesh(UInterchangeBaseNodeContainer & NodeContainer,UInterchangeSceneNode * UnrealNode,FbxNode * Node,FbxNodeAttribute * NodeAttribute)
```

[Разбор связанной реализации](symbols-0416.md#sym-415696)

<a id="sym-415734"></a>

## UE::Interchange::Private::FFbxScene::ParseMeshLODs

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 97 · prototype

```
void UE::Interchange::Private::FFbxScene::ParseMeshLODs(UInterchangeMeshLODContainerNode & LODContainerNode,int32 LODIndex,FbxNode * Node,FbxScene * SDKScene,const FbxAMatrix & InvTransformMatrix)
```

[Разбор связанной реализации](symbols-0416.md#sym-415697)

<a id="sym-415735"></a>

## UE::Interchange::Private::FFbxScene::Internal_GetRootSkeleton

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 103 · prototype

```
FbxNode * UE::Interchange::Private::FFbxScene::Internal_GetRootSkeleton(FbxScene * SDKScene,FbxNode * Link,bool IsBlenderArmatureBone)
```

[Разбор связанной реализации](symbols-0416.md#sym-415706)

<a id="sym-415736"></a>

## UE::Interchange::Private::FFbxScene::FindForceJointNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 104 · prototype

```
TArray<FbxNode * > UE::Interchange::Private::FFbxScene::FindForceJointNode(FbxScene * SDKScene)
```

[Разбор связанной реализации](symbols-0416.md#sym-415708)

<a id="sym-415737"></a>

## UE::Interchange::Private::FFbxScene::IsValidBindPose

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/FbxScene.h, строка 105 · prototype

```
bool UE::Interchange::Private::FFbxScene::IsValidBindPose(FbxScene * SDKScene,FbxNode * RootJoint)
```

[Разбор связанной реализации](symbols-0416.md#sym-415703)

<a id="sym-415738"></a>

## UE::Interchange::FInterchangeFbxParser::FInterchangeFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 24 · function

```
UE::Interchange::FInterchangeFbxParser::FInterchangeFbxParser()
```

AST · строки 24–28

```
26 Вызывает ResultsContainer.Reset(NewObject<UInterchangeResultsContainer>(GetTransientPackage()))
27 Записывает в FbxParserPrivate значение MakeUnique<Private::FFbxParser>(ResultsContainer.Get())
```

<a id="sym-415739"></a>

## UE::Interchange::FInterchangeFbxParser::~FInterchangeFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 29 · function

```
UE::Interchange::FInterchangeFbxParser::~FInterchangeFbxParser()
```

Передаёт управление ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает ReleaseResources()
```

<a id="sym-415740"></a>

## UE::Interchange::FInterchangeFbxParser::ReleaseResources

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 34 · function

```
void UE::Interchange::FInterchangeFbxParser::ReleaseResources()
```

AST · строки 34–38

```
36 Записывает в ResultsContainer значение nullptr
37 Записывает в FbxParserPrivate значение nullptr
```

<a id="sym-415741"></a>

## UE::Interchange::FInterchangeFbxParser::GetName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 40 · function

```
const TCHAR * UE::Interchange::FInterchangeFbxParser::GetName()
```

AST · строки 40–43

```
42 Возвращает FbxParserPrivate.IsValid() ? FbxParserPrivate->GetName() : TEXT("UNSET")
```

<a id="sym-415742"></a>

## UE::Interchange::FInterchangeFbxParser::IsThreadSafe

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 45 · function

```
bool UE::Interchange::FInterchangeFbxParser::IsThreadSafe()
```

AST · строки 45–48

```
47 Возвращает FbxParserPrivate.IsValid() ? FbxParserPrivate->IsThreadSafe() : false
```

<a id="sym-415743"></a>

## UE::Interchange::FInterchangeFbxParser::Reset

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 50 · function

```
void UE::Interchange::FInterchangeFbxParser::Reset(bool bInUseUfbxParser)
```

AST · строки 50–65

```
52 Вызывает ResultPayloads.Reset()
53 Вызывает FbxParserPrivate->Reset()
56 Записывает в bUseUfbxParser значение bInUseUfbxParser
57 Если (bUseUfbxParser)
59   Записывает в FbxParserPrivate значение MakeUnique<Private::FUfbxParser>(ResultsContainer.Get())
61 Иначе
63   Записывает в FbxParserPrivate значение MakeUnique<Private::FFbxParser>(ResultsContainer.Get())
```

<a id="sym-415744"></a>

## UE::Interchange::FInterchangeFbxParser::SetResultContainer

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 67 · function

```
void UE::Interchange::FInterchangeFbxParser::SetResultContainer(UInterchangeResultsContainer * Result)
```

AST · строки 67–71

```
69 Записывает в InternalResultsContainer значение Result
70 Вызывает FbxParserPrivate->SetResultContainer(Result)
```

<a id="sym-415745"></a>

## UE::Interchange::FInterchangeFbxParser::SetConvertSettings

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 73 · function

```
void UE::Interchange::FInterchangeFbxParser::SetConvertSettings(const bool InbConvertScene,const bool InbForceFrontXAxis,const bool InbConvertSceneUnit,const bool InbKeepFbxNamespace,const bool InbConsiderClusterBeforePoseForMeshBindPose)
```

AST · строки 73–76

```
75 Вызывает GetFbxParser().SetConvertSettings(InbConvertScene, InbForceFrontXAxis, InbConvertSceneUnit, InbKeepFbxNamespace, InbConsiderClusterBeforePoseForMeshBindPose)
```

<a id="sym-415746"></a>

## UE::Interchange::FInterchangeFbxParser::LoadFbxFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 78 · function

```
void UE::Interchange::FInterchangeFbxParser::LoadFbxFile(const FString & Filename,const FString & ResultFolder)
```

AST с фрагментами · строки 78–115

```
80 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInterchangeFbxParser::LoadFbxFile)
82 Вызывает check(GetFbxParserPtr())
83 Записывает в SourceFilename значение Filename
84 Вызывает ResultsContainer->Empty()
87 Объявляет — UInterchangeBaseNodeContainer* Container = NewObject<UInterchangeBaseNodeContainer>(GetTransientPackage(), NAME_None);
89 Если (!ensure(Container != nullptr))
91   Если (UInterchangeResultError_Generic* Error = AddMessage<UInterchangeResultError_Generic>())
93     Записывает в Error->SourceAssetName значение SourceFilename
94     Записывает в Error->Text значение LOCTEXT("CantAllocate", "Cannot allocate base node container to add FBX scene data.")
96   Завершает вызов без значения
99 Если (!GetFbxParser().LoadFbxFile(Filename, *Container))
101   Если (UInterchangeResultError_Generic* Error = AddMessage<UInterchangeResultError_Generic>())
103     Записывает в Error->SourceAssetName значение SourceFilename
104     Записывает в Error->Text значение LOCTEXT("CantLoadFbxFile", "Cannot load the FBX file.")
106   Завершает вызов без значения
109 Записывает в ResultFilepath значение ResultFolder + TEXT("/SceneDescription.itc")
111 Вызывает Container->AddToRoot()
112 Вызывает GetFbxParser().FillContainerWithFbxScene(*Container)
113 Вызывает Container->SaveToFile(ResultFilepath)
114 Вызывает Container->RemoveFromRoot()
```

<a id="sym-415747"></a>

## UE::Interchange::FInterchangeFbxParser::LoadFbxFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 117 · function

```
void UE::Interchange::FInterchangeFbxParser::LoadFbxFile(const FString & Filename,UInterchangeBaseNodeContainer & BaseNodecontainer)
```

AST с фрагментами · строки 117–142

```
119 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInterchangeFbxParser::LoadFbxFile)
121 Записывает в SourceFilename значение Filename
122 Если (!ensure(GetFbxParserPtr()))
124   Если (UInterchangeResultError_Generic* Error = AddMessage<UInterchangeResultError_Generic>())
126     Записывает в Error->SourceAssetName значение SourceFilename
127     Записывает в Error->Text значение LOCTEXT("CantLoadFbxFile_ParserInvalid", "FInterchangeFbxParser::LoadFbxFile: Cannot load the FBX file. The internal fbx parser is invalid.")
129   Завершает вызов без значения
132 Если (!GetFbxParser().LoadFbxFile(Filename, BaseNodecontainer))
134   Если (UInterchangeResultError_Generic* Error = AddMessage<UInterchangeResultError_Generic>())
136     Записывает в Error->SourceAssetName значение SourceFilename
137     Записывает в Error->Text значение LOCTEXT("CantLoadFbxFile_ParserError", "FInterchangeFbxParser::LoadFbxFile: Cannot load the FBX file. There was an error when parsing the file.")
139   Завершает вызов без значения
141 Вызывает GetFbxParser().FillContainerWithFbxScene(BaseNodecontainer)
```

<a id="sym-415748"></a>

## UE::Interchange::FInterchangeFbxParser::FetchPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 144 · function

```
void UE::Interchange::FInterchangeFbxParser::FetchPayload(const FString & PayloadKey,const FString & ResultFolder)
```

AST с фрагментами · строки 144–179

```
146 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInterchangeFbxParser::FetchPayload)
148 Вызывает ResultsContainer->Empty()
149 Если (!ensure(GetFbxParserPtr()))
151   Если (UInterchangeResultError_Generic* Error = AddMessage<UInterchangeResultError_Generic>())
153     Записывает в Error->SourceAssetName значение PayloadKey
154     Записывает в Error->Text значение LOCTEXT("CantFetchPayload_ParserInvalid", "FInterchangeFbxParser::FetchPayload: Cannot fetch the payload. The internal fbx parser is invalid.")
156   Завершает вызов без значения
159 Объявляет — FString PayloadFilepathCopy;
161 Объявляет — FScopeLock Lock(&ResultPayloadsCriticalSection);
162 Объявляет — FString& PayloadFilepath = ResultPayloads.FindOrAdd(PayloadKey);
164 Объявляет — FString PayloadKeyHash = Private::HashString(PayloadKey);
165 Записывает в PayloadFilepath значение ResultFolder + TEXT("/") + PayloadKeyHash + FString::FromInt(UniqueIdCounter.IncrementExchange()) + TEXT(".payload")
168 Записывает в PayloadFilepathCopy значение PayloadFilepath
170 Если (!GetFbxParser().FetchPayloadData(PayloadKey, PayloadFilepathCopy))
172   Если (UInterchangeResultError_Generic* Error = AddMessage<UInterchangeResultError_Generic>())
174     Записывает в Error->SourceAssetName значение SourceFilename
175     Записывает в Error->Text значение LOCTEXT("CantFetchPayload", "Cannot fetch FBX payload data.")
177   Завершает вызов без значения
```

<a id="sym-415749"></a>

## UE::Interchange::FInterchangeFbxParser::FetchMeshPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 181 · function

```
FString UE::Interchange::FInterchangeFbxParser::FetchMeshPayload(const FString & PayloadKey,const FTransform & MeshGlobalTransform,const FString & ResultFolder)
```

AST с фрагментами · строки 181–226

```
183 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInterchangeFbxParser::FetchMeshPayload)
185 Вызывает ResultsContainer->Empty()
186 Объявляет — FString PayloadFilepathCopy;
187 Объявляет — FString ResultPayloadUniqueId = PayloadKey + MeshGlobalTransform.ToString();
189 Объявляет — Private::IFbxParser* FbxParserPtr = GetFbxParserPtr();
190 Если (!ensure(FbxParserPtr))
192   Если (UInterchangeResultError_Generic* Error = AddMessage<UInterchangeResultError_Generic>())
194     Записывает в Error->SourceAssetName значение PayloadKey
195     Записывает в Error->Text значение LOCTEXT("CantFetchMeshPayload_ParserInvalid", "FInterchangeFbxParser::FetchMeshPayload: Cannot fetch the mesh payload. The internal fbx parser is invalid.")
197   Возвращает ResultPayloadUniqueId
201 Если (ResultPayloads.Contains(ResultPayloadUniqueId))
203   Возвращает ResultPayloadUniqueId
207 Объявляет — FScopeLock Lock(&ResultPayloadsCriticalSection);
208 Объявляет — FString& PayloadFilepath = ResultPayloads.FindOrAdd(ResultPayloadUniqueId);
210 Объявляет — FString PayloadKeyHash = Private::HashString(PayloadKey);
211 Записывает в PayloadFilepath значение ResultFolder + TEXT("/") + PayloadKeyHash + FString::FromInt(UniqueIdCounter.IncrementExchange()) + TEXT(".payload")
214 Записывает в PayloadFilepathCopy значение PayloadFilepath
217 Если (!FbxParserPtr->FetchMeshPayloadData(PayloadKey, MeshGlobalTransform, PayloadFilepathCopy))
219   Если (UInterchangeResultError_Generic* Error = AddMessage<UInterchangeResultError_Generic>())
221     Записывает в Error->SourceAssetName значение SourceFilename
222     Записывает в Error->Text значение LOCTEXT("CantFetchPayload", "Cannot fetch FBX payload data.")
225 Возвращает ResultPayloadUniqueId
```

<a id="sym-415750"></a>

## UE::Interchange::FInterchangeFbxParser::FetchMeshPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 229 · function

```
bool UE::Interchange::FInterchangeFbxParser::FetchMeshPayload(const FString & PayloadKey,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

AST · строки 229–243

```
231 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInterchangeFbxParser::FetchMeshPayload)
233 Если (!GetFbxParser().FetchMeshPayloadData(PayloadKey, MeshGlobalTransform, OutMeshPayloadData))
235   Если (UInterchangeResultError_Generic* Error = AddMessage<UInterchangeResultError_Generic>())
237     Записывает в Error->SourceAssetName значение SourceFilename
238     Записывает в Error->Text значение LOCTEXT("CantFetchPayload", "Cannot fetch FBX payload data.")
240   Возвращает false
242 Возвращает true
```

<a id="sym-415751"></a>

## UE::Interchange::FInterchangeFbxParser::FetchTexturePayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 245 · function

```
bool UE::Interchange::FInterchangeFbxParser::FetchTexturePayload(const FString & PayloadKey,TOptional<TArray64<uint8>> & OutTexturePayloadData)
```

AST · строки 245–248

```
247 Возвращает GetFbxParser().FetchTexturePayload(PayloadKey, OutTexturePayloadData)
```

<a id="sym-415752"></a>

## UE::Interchange::FInterchangeFbxParser::GetJsonLoadMessages

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 251 · function

```
TArray<FString> UE::Interchange::FInterchangeFbxParser::GetJsonLoadMessages() const
```

AST · строки 251–260

```
253 Объявляет — TArray<FString> JsonResults;
254 Перебор — for (UInterchangeResult* Result : GetResultContainer()->GetResults())
256   Вызывает JsonResults.Add(Result->ToJson())
259 Возвращает JsonResults
```

<a id="sym-415753"></a>

## UE::Interchange::FInterchangeFbxParser::GetResultContainer

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 262 · function

```
UInterchangeResultsContainer * UE::Interchange::FInterchangeFbxParser::GetResultContainer() const
```

AST · строки 262–270

```
264 Если (InternalResultsContainer)
266   Возвращает InternalResultsContainer
268 Вызывает ensure(ResultsContainer)
269 Возвращает ResultsContainer.Get()
```

<a id="sym-415754"></a>

## UE::Interchange::FInterchangeFbxParser::GetFbxParserPtr

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 272 · function

```
Private::IFbxParser * UE::Interchange::FInterchangeFbxParser::GetFbxParserPtr() const
```

Возвращает результат FbxParserPrivate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает FbxParserPrivate.Get()
```

<a id="sym-415755"></a>

## UE::Interchange::FInterchangeFbxParser::GetFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 277 · function

```
Private::IFbxParser & UE::Interchange::FInterchangeFbxParser::GetFbxParser()
```

Границы Ctags · строки 277–280

```
279 Возвращает *GetFbxParserPtr()
```

<a id="sym-415756"></a>

## UE::Interchange::FInterchangeFbxParser::FetchAnimationBakeTransformPayloads

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 282 · function

```
void UE::Interchange::FInterchangeFbxParser::FetchAnimationBakeTransformPayloads(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries,const FString & ResultFolder)
```

AST · строки 282–285

```
284 Вызывает GetFbxParser().FetchAnimationBakeTransformPayload(PayloadQueries, ResultFolder, &ResultPayloadsCriticalSection, UniqueIdCounter, ResultPayloads)
```

<a id="sym-415757"></a>

## UE::Interchange::FInterchangeFbxParser::FetchAnimationBakeTransformPayloads

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParser.cpp, строка 288 · function

```
TMap<FString,FString> UE::Interchange::FInterchangeFbxParser::FetchAnimationBakeTransformPayloads(const FString & PayloadQueriesJsonString,const FString & ResultFolder)
```

AST · строки 288–304

```
290 Объявляет — TMap<FString, FString> HashToFilePaths;
292 Объявляет — TArray<UE::Interchange::FAnimationPayloadQuery> PayloadQueries;
293 Вызывает UE::Interchange::FAnimationPayloadQuery::FromJson(PayloadQueriesJsonString, PayloadQueries)
295 Вызывает GetFbxParser().FetchAnimationBakeTransformPayload(PayloadQueries, ResultFolder, &ResultPayloadsCriticalSection, UniqueIdCounter, ResultPayloads)
298 Перебор — for (const UE::Interchange::FAnimationPayloadQuery& PayloadQuery : PayloadQueries)
300   Вызывает HashToFilePaths.Add(PayloadQuery.GetHashString(), GetResultPayloadFilepath(PayloadQuery.GetHashString()))
303 Возвращает HashToFilePaths
```

<a id="sym-415758"></a>

## DEFINE_LOG_CATEGORY

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParserModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeFbxParser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-415759"></a>

## FInterchangeFbxParserModule::Get

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParserModule.cpp, строка 15 · function

```
FInterchangeFbxParserModule & FInterchangeFbxParserModule::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает FModuleManager::LoadModuleChecked< FInterchangeFbxParserModule >(INTERCHANGEFBXPARSER_MODULE_NAME)
```

<a id="sym-415760"></a>

## FInterchangeFbxParserModule::IsAvailable

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParserModule.cpp, строка 20 · function

```
bool FInterchangeFbxParserModule::IsAvailable()
```

AST · строки 20–23

```
22 Возвращает FModuleManager::Get().IsModuleLoaded(INTERCHANGEFBXPARSER_MODULE_NAME)
```

<a id="sym-415761"></a>

## FInterchangeFbxParserModule::StartupModule

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParserModule.cpp, строка 25 · function

```
void FInterchangeFbxParserModule::StartupModule()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-415762"></a>

## IMPLEMENT_MODULE

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxParserModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FInterchangeFbxParserModule,InterchangeFbxParser)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-415763"></a>

## UInterchangeFbxSettings::UInterchangeFbxSettings

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxSettings.cpp, строка 7 · function

```
UInterchangeFbxSettings::UInterchangeFbxSettings()
```

AST · строки 7–35

```
9 Если (HasAnyFlags(EObjectFlags::RF_ClassDefaultObject))
11   Записывает в PredefinedPropertyTracks значение { { TEXT("bHidden"), {EInterchangePropertyTracks::ActorHiddenInGame} }, { TEXT("bAutoActivate"), {EInterchangePropertyTracks::AutoActivate} }, { TEXT("Intensity"), { EInterchangePropertyTracks::LightIntensity} }, { TEXT("Color"), {EInterchangePropertyTracks::LightColor} }, { TEXT("bUseTemperature"), {EInterchangePropertyTracks::LightUseTemperature} }, { TEXT("IntensityUnits"), {EInterchangePropertyTracks::LightIntensityUnits} }, { TEXT("AspectRatio"), {EInterchangePropertyTracks::CameraAspectRatio} }, { TEXT("AspectRatioAxisConstraint"), {EInterchangePropertyTracks::CameraAspectRatioAxisConstraint} }, { TEXT("bAutoCalculateOrthoPlanes"), {EInterchangePropertyTracks::CameraAutoCalculateOrthoPlanes} }, { TEXT("CurrentAperture"), {EInterchangePropertyTracks::CameraCurrentAperture} }, { TEXT("FieldOfView"), {EInterchangePropertyTracks::CameraFieldOfView} }, { TEXT("FilmAspectRatio"), {EInterchangePropertyTracks::CameraFilmbackSensorAspectRatio} }, { TEXT("FilmHeight"), {EInterchangePropertyTracks::CameraFilmbackSensorHeight} }, { TEXT("FilmWidth"), {EInterchangePropertyTracks::CameraFilmbackSensorWidth} }, { TEXT("FocalLength"), {EInterchangePropertyTracks::CameraCurrentFocalLength} }, { TEXT("OrthoFarClipPlane"), {EInterchangePropertyTracks::CameraOrthoFarClipPlane} }, { TEXT("OrthoNearClipPlane"), {EInterchangePropertyTracks::CameraOrthoNearClipPlane} }, { TEXT("FocusDistance"), {EInterchangePropertyTracks::CameraFocusSettingsManualFocusDistance} }, }
```

<a id="sym-415764"></a>

## UInterchangeFbxSettings::GetPropertyTrack

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/InterchangeFbxSettings.cpp, строка 37 · function

```
EInterchangePropertyTracks UInterchangeFbxSettings::GetPropertyTrack(const FString & PropertyName) const
```

AST · строки 37–50

```
39 Объявляет — EInterchangePropertyTracks Result = EInterchangePropertyTracks::None;
40 Если (const EInterchangePropertyTracks* Property = PredefinedPropertyTracks.Find(PropertyName))
42   Записывает в Result значение *Property
44 Иначе
44   Если (Property = CustomPropertyTracks.Find(PropertyName); Property != nullptr)
46     Записывает в Result значение *Property
49 Возвращает Result
```

<a id="sym-415765"></a>

## UE::Interchange::Private::AnimUtils::GetAnimationKeyValue

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 23 · function

```
decltype(Keys[0].value) UE::Interchange::Private::AnimUtils::GetAnimationKeyValue(const ValueList & Keys,const bool & IsConstant,const int32 TransformIndex,const double & Frequency)
```

AST · строки 23–30

```
26 Объявляет — int32 KeyIndex = IsConstant ? 0 : FMath::Clamp<int32>(TransformIndex, 0, Keys.count-1);
29 Возвращает Keys[KeyIndex].value
```

<a id="sym-415766"></a>

## UE::Interchange::Private::AnimUtils::ConvertValue

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 32 · function

```
FVector UE::Interchange::Private::AnimUtils::ConvertValue(const ufbx_vec3 & V)
```

Возвращает результат Convert::ConvertVec3 с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Convert::ConvertVec3(V)
```

<a id="sym-415767"></a>

## UE::Interchange::Private::AnimUtils::ConvertValue

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 37 · function

```
FQuat UE::Interchange::Private::AnimUtils::ConvertValue(const ufbx_quat & V)
```

Возвращает результат Convert::ConvertQuat с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Convert::ConvertQuat(V)
```

<a id="sym-415768"></a>

## UE::Interchange::Private::AnimUtils::UpdateAnimationInterval

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 44 · function

```
void UE::Interchange::Private::AnimUtils::UpdateAnimationInterval(TInterval<double> & Interval,const ValueList & Keys,const bool & IsConstant,const Value & Reference)
```

AST · строки 44–57

```
46 Если (!IsConstant || (Keys.count > 0 && !ConvertValue(Keys[0].value).Equals( ConvertValue(Reference), UE_SMALL_NUMBER)))
51   Если (Keys.count > 1)
53     Вызывает Interval.Include(Keys[0].time)
54     Вызывает Interval.Include(Keys[Keys.count-1].time)
```

<a id="sym-415769"></a>

## UE::Interchange::Private::AnimUtils::ComputeTangent

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 59 · function

```
bool UE::Interchange::Private::AnimUtils::ComputeTangent(const ufbx_tangent & Tangent,const float ScaleValue,float & OutTangent,float & OutTangentWeight)
```

AST · строки 59–75

```
61 Если (FMath::IsNearlyZero(Tangent.dx))
63   Возвращает false
71 Объявляет — const float Slope = (Tangent.dy / Tangent.dx) * ScaleValue;
72 Записывает в OutTangent значение Slope
73 Записывает в OutTangentWeight значение FMath::Sqrt(FMath::Square(Tangent.dx) + FMath::Square(Tangent.dx*Slope))
74 Возвращает true
```

<a id="sym-415770"></a>

## UE::Interchange::Private::AnimUtils::ConvertCurve

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 78 · function

```
void UE::Interchange::Private::AnimUtils::ConvertCurve(const ufbx_anim_curve & SourceFloatCurves,const float ScaleValue,TArray<FInterchangeCurveKey> & DestinationFloatCurve)
```

AST · строки 78–133

```
80 Объявляет — int32 KeyCount = SourceFloatCurves.keyframes.count;
81 Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyCount; ++KeyIndex)
84   Объявляет — const ufbx_keyframe& Key = SourceFloatCurves.keyframes[KeyIndex];
86   Объявляет — const float KeyTimeValue = static_cast<float>(Key.time);
87   Объявляет — const float Value = Key.value * ScaleValue;
88   Объявляет — FInterchangeCurveKey& InterchangeCurveKey = DestinationFloatCurve.AddDefaulted_GetRef();
89   Записывает в InterchangeCurveKey.Time значение KeyTimeValue
90   Записывает в InterchangeCurveKey.Value значение Value
92   Объявляет — EInterchangeCurveInterpMode NewInterpMode = EInterchangeCurveInterpMode::Linear;
94   Выбор ветви — switch (Key.interpolation)
97     Ветка UFBX_INTERPOLATION_CONSTANT_NEXT
98     Ветка UFBX_INTERPOLATION_CONSTANT_PREV
99       Записывает в NewInterpMode значение EInterchangeCurveInterpMode::Constant
100       Выходит из ближайшего цикла или switch — break;
101     Ветка UFBX_INTERPOLATION_LINEAR
102       Записывает в NewInterpMode значение EInterchangeCurveInterpMode::Linear
103       Выходит из ближайшего цикла или switch — break;
104     Ветка UFBX_INTERPOLATION_CUBIC
106       Записывает в NewInterpMode значение EInterchangeCurveInterpMode::Cubic
107       Объявляет — EInterchangeCurveTangentMode NewTangentMode = EInterchangeCurveTangentMode::User;
109       Объявляет — float RightTangent = 0.0f;
110       Объявляет — float LeftTangent = 0.0f;
111       Объявляет — float RightTangentWeight = 0.0f;
112       Объявляет — float LeftTangentWeight = 0.0f;
114       Вызывает ComputeTangent(Key.left, ScaleValue, LeftTangent, LeftTangentWeight)
116       Вызывает ComputeTangent(Key.right, ScaleValue, RightTangent, RightTangentWeight)
119       Записывает в InterchangeCurveKey.TangentMode значение NewTangentMode
120       Записывает в InterchangeCurveKey.TangentWeightMode значение EInterchangeCurveTangentWeightMode::WeightedNone
122       Записывает в InterchangeCurveKey.ArriveTangent значение LeftTangent
123       Записывает в InterchangeCurveKey.LeaveTangent значение RightTangent
124       Записывает в InterchangeCurveKey.ArriveTangentWeight значение LeftTangentWeight
125       Записывает в InterchangeCurveKey.LeaveTangentWeight значение RightTangentWeight
127       Выходит из ближайшего цикла или switch — break;
128     Ветка default
128       Операция — ;
131   Записывает в InterchangeCurveKey.InterpMode значение NewInterpMode
```

<a id="sym-415771"></a>

## UE::Interchange::Private::AnimUtils::CreateTrackNodeUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 135 · function

```
FString UE::Interchange::Private::AnimUtils::CreateTrackNodeUid(const FString & JointUid,const int32 AnimationIndex)
```

AST · строки 135–139

```
137 Объявляет — FString TrackNodeUid = TEXT("\\SkeletalAnimation\\") + JointUid + TEXT("\\") + FString::FromInt(AnimationIndex);
138 Возвращает TrackNodeUid
```

<a id="sym-415772"></a>

## UE::Interchange::Private::AnimUtils::ConvertStepCurveKeyframes

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 142 · function

```
void UE::Interchange::Private::AnimUtils::ConvertStepCurveKeyframes(const ufbx_anim_curve & Curve,TArray<float> & OutTimes,TOptional<TArray<T>> & OutValues)
```

AST · строки 142–154

```
144 Объявляет — const int32 Count = Curve.keyframes.count;
145 Вызывает OutTimes.Reserve(Count)
146 Объявляет — TArray<T>& Values = OutValues.Emplace();
147 Вызывает Values.Reserve(Count)
149 Перебор — for (const ufbx_keyframe& Keyframe : Curve.keyframes)
151   Вызывает OutTimes.Add(static_cast<float>(Keyframe.time))
152   Вызывает Values.Add(static_cast<T>(Keyframe.value))
```

<a id="sym-415773"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchSkinnedAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 158 · function

```
void UE::Interchange::Private::FUfbxAnimation::FetchSkinnedAnimation(ufbx_scene * Scene,const UE::Interchange::FAnimationPayloadQuery & PayloadQuery,const FSkeletalAnimationPayloadContext & SkeletalAnimationPayload,FAnimationPayloadData & PayloadData)
```

AST · строки 158–189

```
160 Объявляет — ufbx_shared_ptr<ufbx_baked_anim> BakedAnim = SkeletalAnimationPayload.BakedAnim;
161 Объявляет — const ufbx_baked_node& BakedNode = BakedAnim->nodes[SkeletalAnimationPayload.BakedNodeIndex];
163 Объявляет — const double BakeFrequency = PayloadQuery.TimeDescription.BakeFrequency;
165 Записывает в PayloadData.BakeFrequency значение BakeFrequency
166 Записывает в PayloadData.RangeStartTime значение PayloadQuery.TimeDescription.RangeStartSecond
167 Записывает в PayloadData.RangeEndTime значение PayloadQuery.TimeDescription.RangeStopSecond
169 Объявляет — const double AnimationDuration = PayloadQuery.TimeDescription.RangeStopSecond - PayloadQuery.TimeDescription.RangeStartSecond;
170 Объявляет — int32 TotalKeyCount = FMath::RoundToInt32(AnimationDuration*BakeFrequency) + 1;
171 Вызывает PayloadData.Transforms.SetNum(TotalKeyCount)
173 Объявляет — const double FrameDuration = 1.0 / PayloadData.BakeFrequency;
174 Цикл — for (int TransformIndex = 0; TransformIndex < TotalKeyCount; ++TransformIndex)
176   Объявляет — ufbx_transform Transform = ufbx_evaluate_transform_flags( Scene->anim_stacks[SkeletalAnimationPayload.AnimStackIndex]->anim, Scene->nodes[BakedNode.typed_id], PayloadQuery.TimeDescription.RangeStartSecond + FrameDuration * TransformIndex, 0 | UFBX_TRANSFORM_FLAG_IGNORE_SCALE_HELPER | UFBX_TRANSFORM_FLAG_IGNORE_COMPONENTWISE_SCALE | UFBX_TRANSFORM_FLAG_EXPLICIT_INCLUDES | UFBX_TRANSFORM_FLAG_INCLUDE_TRANSLATION | UFBX_TRANSFORM_FLAG_INCLUDE_ROTATION | UFBX_TRANSFORM_FLAG_INCLUDE_SCALE );
187   Записывает в PayloadData.Transforms[TransformIndex] значение Convert::ConvertTransform(Transform)
```

<a id="sym-415774"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchMorphTargetAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 191 · function

```
bool UE::Interchange::Private::FUfbxAnimation::FetchMorphTargetAnimation(const FUfbxParser & Parser,const FMorphAnimationPayloadContext & Animation,TArray<FInterchangeCurve> & OutCurves)
```

AST · строки 191–201

```
193 Если (Animation.Curve)
196   Вызывает AnimUtils::ConvertCurve(*Animation.Curve, 0.01f, OutCurves.AddDefaulted_GetRef().Keys)
197   Возвращает true
200 Возвращает false
```

<a id="sym-415775"></a>

## UE::Interchange::Private::ReduceConstantKeys

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 203 · function

```
void UE::Interchange::Private::ReduceConstantKeys(const ufbx_anim_curve & Curve,TArray<FInterchangeCurveKey> & Keys,double Tolerance)
```

AST · строки 203–271

```
205 Если (Keys.IsEmpty())
207   Завершает вызов без значения
211 Объявляет — constexpr int32 FirstKeyIndex = 0;
212 Цикл — for (int32 KeyIndex = Keys.Num() - 1; KeyIndex >= FirstKeyIndex;)
214   Объявляет — const double CurrentValue = Keys[KeyIndex].Value;
215   Объявляет — FDoubleInterval ToleranceInterval(CurrentValue - Tolerance, CurrentValue + Tolerance);
218   Объявляет — int32 ConstantLeftIndex = KeyIndex;
219   Объявляет — int32 ConstantRightIndex = KeyIndex;
220   Цикл с условием — while (KeyIndex >= FirstKeyIndex)
222     Объявляет — const FInterchangeCurveKey& Key = Keys[KeyIndex];
224     Объявляет — const double KeyValue = Key.Value;
225     Объявляет — const bool bValueInBand = ToleranceInterval.Contains(KeyValue);
227     Объявляет — const bool bIsEffectivelyConstant = bValueInBand && ( Key.InterpMode == EInterchangeCurveInterpMode::Constant // Linear within epsilon range is constant || Key.InterpMode == EInterchangeCurveInterpMode::Linear // Cubic but both tangents are about zero || (Key.InterpMode == EInterchangeCurveInterpMode::Cubic && FMath::IsNearlyZero(Key.LeaveTangent, Tolerance) && FMath::IsNearlyZero(Key.ArriveTangent, Tolerance)) );
241     Если (bIsEffectivelyConstant)
244       Записывает в ConstantLeftIndex значение KeyIndex
245       Операция — --KeyIndex
247     Иначе
249       Операция — --KeyIndex
250       Выходит из ближайшего цикла или switch — break;
254   Если (ConstantLeftIndex != ConstantRightIndex)
256     Объявляет — int32 ConstantKeysNum = ConstantRightIndex - ConstantLeftIndex + 1;
257     Если (ConstantKeysNum < Keys.Num())
260       Вызывает Keys.RemoveAt(ConstantLeftIndex + 1, ConstantKeysNum - 1)
262     Иначе
266       Вызывает Keys.Empty()
267       Завершает вызов без значения
```

<a id="sym-415776"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchRigidAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 273 · function

```
bool UE::Interchange::Private::FUfbxAnimation::FetchRigidAnimation(const FUfbxParser & Parser,const FRigidAnimationPayloadContext & Animation,TArray<FInterchangeCurve> & OutCurves)
```

AST · строки 273–343

```
276 Объявляет — auto AddCurve = [&OutCurves](const ufbx_anim_prop* Prop, int32 CurveIndex, double Scale=1.0) { const ufbx_anim_curve* Curve = Prop ? Prop->anim_value->curves[CurveIndex] : nullptr; if (Curve) { FInterchangeCurve& OutCurve = OutCurves.AddDefaulted_GetRef(); TArray<FInterchangeCurveKey>& Keys = OutCurve.Keys; AnimUtils::ConvertCurve(*Curve, Scale, Keys); // ConvertPivotAnimationRecursive in FBX Parser does key reduction, trying repeat it ReduceConstantKeys(*Curve, Keys, 0.009); } else { OutCurves.AddDefaulted(); } };
294 Вызывает OutCurves.Reserve(9)
300 Объявляет — ufbx_real TranslationScaling = 1;
302 Объявляет — int32 AxisMap[3] = {0, 1, 2};
303 Объявляет — double AxisSign[3] = {1.0, 1.0, 1.0};
304 Объявляет — int32 AxisRotationMap[3] = {0, 1, 2};
305 Объявляет — double AxisRotationSign[3] = {1.0, 1.0, 1.0};
307 Объявляет — const ufbx_node* Node = Animation.Node;
309 Если (Node && Node->has_adjust_transform && (Parser.Scene->settings.axes.up == UFBX_COORDINATE_AXIS_POSITIVE_Y))
313   Записывает в AxisMap[1] значение 2
314   Записывает в AxisMap[2] значение 1
316 Иначе
319   Записывает в AxisSign[1] значение -1.0f
323 Записывает в AxisRotationSign[1] значение -1.0f
324 Записывает в AxisRotationSign[2] значение -1.0f
326 Если (Node)
328   Записывает в TranslationScaling значение Node->adjust_pre_scale
331 Вызывает AddCurve(Animation.TranslationProp, AxisMap[0], AxisSign[0]*TranslationScaling)
332 Вызывает AddCurve(Animation.TranslationProp, AxisMap[1], AxisSign[1]*TranslationScaling)
333 Вызывает AddCurve(Animation.TranslationProp, AxisMap[2], AxisSign[2]*TranslationScaling)
335 Вызывает AddCurve(Animation.RotationProp, AxisRotationMap[0], AxisRotationSign[0])
336 Вызывает AddCurve(Animation.RotationProp, AxisRotationMap[1], AxisRotationSign[1])
337 Вызывает AddCurve(Animation.RotationProp, AxisRotationMap[2], AxisRotationSign[2])
338 Вызывает AddCurve(Animation.ScalingProp, AxisMap[0], 1)
339 Вызывает AddCurve(Animation.ScalingProp, AxisMap[1], 1)
340 Вызывает AddCurve(Animation.ScalingProp, AxisMap[2], 1)
342 Возвращает true
```

<a id="sym-415777"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchRigidAnimation::__anon65ce1eb20102

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 277 · function

```
UE::Interchange::Private::FUfbxAnimation::FetchRigidAnimation::__anon65ce1eb20102(const ufbx_anim_prop* Prop, int32 CurveIndex, double Scale=1.0)
```

Лямбда AST · строки 277–292

```
276 Захват лямбды — [&OutCurves]
278 Объявляет — const ufbx_anim_curve* Curve = Prop ? Prop->anim_value->curves[CurveIndex] : nullptr;
279 Если (Curve)
281   Объявляет — FInterchangeCurve& OutCurve = OutCurves.AddDefaulted_GetRef();
282   Объявляет — TArray<FInterchangeCurveKey>& Keys = OutCurve.Keys;
283   Вызывает AnimUtils::ConvertCurve(*Curve, Scale, Keys)
286   Вызывает ReduceConstantKeys(*Curve, Keys, 0.009)
288 Иначе
290   Вызывает OutCurves.AddDefaulted()
```

<a id="sym-415778"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchPropertyAnimationCurves

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 345 · function

```
bool UE::Interchange::Private::FUfbxAnimation::FetchPropertyAnimationCurves(const FUfbxParser & Parser,const FPropertyAnimationPayloadContext & Animation,TArray<FInterchangeCurve> & OutCurves)
```

AST · строки 345–355

```
347 Перебор — for (const ufbx_anim_curve* Curve : Animation.AnimValue->curves)
349   Если (Curve)
351     Вызывает AnimUtils::ConvertCurve(*Curve, 1.f, OutCurves.AddDefaulted_GetRef().Keys)
354 Возвращает true
```

<a id="sym-415779"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchPropertyAnimationStepCurves

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 357 · function

```
bool UE::Interchange::Private::FUfbxAnimation::FetchPropertyAnimationStepCurves(const FUfbxParser & Parser,const FPropertyAnimationPayloadContext & Animation,TArray<FInterchangeStepCurve> & OutCurves)
```

AST · строки 357–390

```
359 Перебор — for (const ufbx_anim_curve* Curve : Animation.AnimValue->curves)
361   Если (Curve)
365     Выбор ветви — switch (Animation.Prop->type)
367       Ветка UFBX_PROP_BOOLEAN
369         Объявляет — FInterchangeStepCurve& DestinationCurve = OutCurves.AddDefaulted_GetRef();
370         Вызывает AnimUtils::ConvertStepCurveKeyframes(*Curve, DestinationCurve.KeyTimes, DestinationCurve.BooleanKeyValues)
372         Выходит из ближайшего цикла или switch — break;
373       Ветка UFBX_PROP_INTEGER
375         Объявляет — FInterchangeStepCurve& DestinationCurve = OutCurves.AddDefaulted_GetRef();
376         Вызывает AnimUtils::ConvertStepCurveKeyframes(*Curve, DestinationCurve.KeyTimes, DestinationCurve.IntegerKeyValues)
378         Выходит из ближайшего цикла или switch — break;
379       Ветка UFBX_PROP_NUMBER
381         Объявляет — FInterchangeStepCurve& DestinationCurve = OutCurves.AddDefaulted_GetRef();
382         Вызывает AnimUtils::ConvertStepCurveKeyframes(*Curve, DestinationCurve.KeyTimes, DestinationCurve.FloatKeyValues)
384         Выходит из ближайшего цикла или switch — break;
389 Возвращает true
```

<a id="sym-415780"></a>

## UE::Interchange::Private::FUfbxAnimation::AddAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 392 · function

```
void UE::Interchange::Private::FUfbxAnimation::AddAnimation(FUfbxParser & Parser,FUfbxScene & Scene,const FUfbxMesh & Meshes,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 392–712

```
394 Объявляет — const TMap<const ufbx_blend_shape*, const ufbx_mesh*> MeshPerBlendShape = Meshes.GetBlendShapes();
395 Объявляет — double FrameRate = Parser.Scene->settings.frames_per_second;
397 Объявляет — int32 AnimStackCount = Parser.Scene->anim_stacks.count;
398 Цикл — for (int32 AnimStackIndex = 0; AnimStackIndex < AnimStackCount; ++AnimStackIndex)
400   Объявляет — ufbx_anim_stack* Stack = Parser.Scene->anim_stacks[AnimStackIndex];
403   Объявляет — TMap<FString, UInterchangeSkeletalAnimationTrackNode*> TrackNodePerSkeletonRoot;
405   Объявляет — ufbx_bake_opts BakeOptions = {};
406   Записывает в BakeOptions.maximum_sample_rate значение FrameRate
407   Записывает в BakeOptions.minimum_sample_rate значение FrameRate
408   Записывает в BakeOptions.resample_rate значение FrameRate
410   Объявляет — ufbx_error ErrorResult;
412   Объявляет — ufbx_shared_ptr<ufbx_baked_anim> BakedAnim(ufbx_bake_anim(Parser.Scene, Stack->anim, &BakeOptions, &ErrorResult));
413   Если (!BakedAnim)
415     Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
417     Объявляет — TArray<char> ErrorBuf;
418     Вызывает ErrorBuf.SetNum(ErrorResult.info_length+64)
419     Вызывает ufbx_format_error(ErrorBuf.GetData(), ErrorBuf.Num(), &ErrorResult)
421     Записывает в Message->Text значение FText::Format(LOCTEXT("AnimBakeError", "UFBX couldn't bake animation: '{0}'."), FText::FromString(UTF8_TO_TCHAR(ErrorBuf.GetData())))
422     Переходит к следующей итерации — continue;
425   Объявляет — TConstArrayView<ufbx_baked_node> BakedNodes(BakedAnim->nodes.data, BakedAnim->nodes.count);
427   Объявляет — TConstArrayView<ufbx_node*> FbxNodes(Parser.Scene->nodes.data, Parser.Scene->nodes.count);
429   Объявляет — FString DisplayString = Convert::ToUnrealString(Stack->name);
431   Объявляет — auto GetTrackNode = [&](FString SkeletonRootNodeUid, TInterval<double> AnimInterval=TInterval<double>()) { UInterchangeSkeletalAnimationTrackNode*& SkeletalAnimationTrackNode = TrackNodePerSkeletonRoot.FindOrAdd(SkeletonRootNodeUid); if (!SkeletalAnimationTrackNode) { FString TrackNodeUid = AnimUtils::CreateTrackNodeUid(SkeletonRootNodeUid, AnimStackIndex); SkeletalAnimationTrackNode = NewObject< UInterchangeSkeletalAnimationTrackNode >(&NodeContainer); SkeletalAnimationTrackNode->InitializeNode(TrackNodeUid, DisplayString, EInterchangeNodeContainerType::TranslatedAsset); SkeletalAnimationTrackNode->AddBooleanAttribute(TEXT("RenameLikeLegacyFbx"), true); SkeletalAnimationTrackNode->SetCustomAnimationSampleRate(Parser.Scene->settings.frames_per_second); SkeletalAnimationTrackNode->SetCustomSkeletonNodeUid(SkeletonRootNodeUid); SkeletalAnimationTrackNode->SetCustomSourceTimelineAnimationStartTime(Stack->time_begin); SkeletalAnimationTrackNode->SetCustomSourceTimelineAnimationStopTime(Stack->time_end); NodeContainer.AddNode(SkeletalAnimationTrackNode); } double CustomAnimationStartTime; double CustomAnimationStopTime; if (SkeletalAnimationTrackNode->GetCustomAnimationStartTime(CustomAnimationStartTime)) { AnimInterval.Include(CustomAnimationStartTime); } if (SkeletalAnimationTrackNode->GetCustomAnimationStopTime(CustomAnimationStopTime)) { AnimInterval.Include(CustomAnimationStopTime); } if (AnimInterval.IsValid()) { SkeletalAnimationTrackNode->SetCustomAnimationStartTime(AnimInterval.Min); SkeletalAnimationTrackNode->SetCustomAnimationStopTime(AnimInterval.Max); } return SkeletalAnimationTrackNode; };
470   Цикл — for (int32 BakedNodeIndex = 0; BakedNodeIndex < BakedNodes.Num(); ++BakedNodeIndex)
472     Объявляет — const ufbx_baked_node& BakedNode = BakedNodes[BakedNodeIndex];
474     Если (!ensureMsgf(FbxNodes.IsValidIndex(BakedNode.typed_id), TEXT("Unexpected type_id encountered in ufbx baked anim nodes")))
476       Переходит к следующей итерации — continue;
479     Объявляет — ufbx_node* Node = FbxNodes[BakedNode.typed_id];
480     Если (Node && (Node->bone || Scene.IsInSkeleton(*Node)))
482       Объявляет — FString NodeUid = Parser.GetNodeUid(*Node);
484       Объявляет — TInterval<double> Interval;
485       Вызывает AnimUtils::UpdateAnimationInterval(Interval, BakedNode.translation_keys, BakedNode.constant_translation, Node->local_transform.translation)
486       Вызывает AnimUtils::UpdateAnimationInterval(Interval, BakedNode.rotation_keys, BakedNode.constant_rotation, Node->local_transform.rotation)
487       Вызывает AnimUtils::UpdateAnimationInterval(Interval, BakedNode.scale_keys, BakedNode.constant_scale, Node->local_transform.scale)
489       Если (Interval.IsValid())
491         Объявляет — UInterchangeSkeletalAnimationTrackNode* SkeletalAnimationTrackNode = GetTrackNode(Scene.GetSkeletonRoot(Node), Interval);
497         Объявляет — FString PayLoadKey = NodeUid + TEXT("_") + FString::FromInt(AnimStackIndex) + TEXT("_SkeletalAnimationPayloadKey");
499         Вызывает Parser.PayloadContexts.Add(PayLoadKey, FSkeletalAnimationPayloadContext{NodeUid, AnimStackIndex, BakedNodeIndex, BakedAnim})
501         Вызывает SkeletalAnimationTrackNode->SetAnimationPayloadKeyForSceneNodeUid(NodeUid, PayLoadKey, EInterchangeAnimationPayLoadType::BAKED)
507   Цикл — for (int32 LayerIndex = 0; LayerIndex < Stack->layers.count; ++LayerIndex)
509     Объявляет — ufbx_anim_layer* Layer = Stack->layers[LayerIndex];
511     Объявляет — TMap<const ufbx_node*, FRigidAnimationPayloadContext> TransformationPayloadContexts;
513     Цикл — for (int32 AnimPropIndex = 0; AnimPropIndex < Layer->anim_props.count; ++AnimPropIndex)
515       Объявляет — const ufbx_anim_prop& Prop = Layer->anim_props[AnimPropIndex];
518       Если (FCStringAnsi::Strcmp(UFBX_DeformPercent, Prop.prop_name.data)==0)
520         Если (ufbx_blend_channel* Channel = ufbx_as_blend_channel(Prop.element))
522           Объявляет — ufbx_blend_shape* TargetShape = Channel->target_shape;
524           Объявляет — ufbx_anim_curve* MorphCurve = Prop.anim_value->curves[0];
526           Объявляет — Convert::FMeshNameAndUid MorphTargetNameId(Parser, *TargetShape);
533           Объявляет — FString PayloadKey = MorphTargetNameId.UniqueID + TEXT("\\") + FString::FromInt(AnimStackIndex) + TEXT("\\") + FString::FromInt(LayerIndex) + TEXT("\\") + FString::FromInt(AnimPropIndex) + TEXT("_CurveAnimationPayloadKey");
539           Объявляет — const ufbx_mesh*const* MeshFound = MeshPerBlendShape.Find(TargetShape);
541           Объявляет — const ufbx_mesh* Mesh = *MeshFound;
542           Объявляет — TSet<UInterchangeSkeletalAnimationTrackNode*> Tracks;
544           Объявляет — const UInterchangeMeshNode*const* MeshNodeFound = Meshes.MeshToMeshNode.Find(Mesh);
545           Если (MeshNodeFound)
547             Объявляет — const UInterchangeMeshNode* MeshNode = *MeshNodeFound;
549             Если (MeshNode->IsSkinnedMesh())
551               Перебор — for (ufbx_skin_deformer* Deformer : Mesh->skin_deformers)
553                 Перебор — for (ufbx_skin_cluster* Cluster : Deformer->clusters)
555                   Вызывает Tracks.Add(GetTrackNode(Scene.GetSkeletonRoot(Cluster->bone_node)))
559             Иначе
564               Объявляет — TSet<UInterchangeSceneNode*> SkeletonNodes;
565               Вызывает NodeContainer.IterateNodesOfType<UInterchangeSceneNode>([&](const FString& NodeUid, UInterchangeSceneNode* SceneNode) { FString AssetInstanceUid; if (SceneNode->GetCustomAssetInstanceUid(AssetInstanceUid) && AssetInstanceUid == MeshNode->GetUniqueID()) { SkeletonNodes.Add(SceneNode); } })
575               Перебор — for (UInterchangeSceneNode* SceneNode : SkeletonNodes)
577                 Вызывает Tracks.Add(GetTrackNode(SceneNode->GetUniqueID()))
582           Перебор — for (UInterchangeSkeletalAnimationTrackNode* Track : Tracks)
584             Вызывает Track->SetAnimationPayloadKeyForMorphTargetNodeUid(MorphTargetNameId.UniqueID, PayloadKey, EInterchangeAnimationPayLoadType::MORPHTARGETCURVE)
587           Объявляет — FMorphAnimationPayloadContext MorphPayloadContext;
588           Записывает в MorphPayloadContext.Curve значение MorphCurve
590           Перебор — for (const ufbx_blend_keyframe& Keyframe : Channel->keyframes)
592             Вызывает MorphPayloadContext.InbetweenFullWeights.Add(Keyframe.target_weight)
593             Вызывает MorphPayloadContext.InbetweenCurveNames.Add(Parser.GetElementName(Keyframe.shape->element))
596           Вызывает Parser.PayloadContexts.Add(PayloadKey, MorphPayloadContext)
600       Объявляет — const ufbx_node* Node = ufbx_as_node(Prop.element);
602       Если (Node && !Node->bone)
604         Если (FCStringAnsi::Strcmp(UFBX_Lcl_Translation, Prop.prop_name.data)==0)
606           Объявляет — FRigidAnimationPayloadContext& RigidAnimationPayloadContext = TransformationPayloadContexts.FindOrAdd(Node);
607           Записывает в RigidAnimationPayloadContext.Node значение Node
608           Записывает в RigidAnimationPayloadContext.TranslationProp значение &Prop
610         Если (FCStringAnsi::Strcmp(UFBX_Lcl_Rotation, Prop.prop_name.data)==0)
612           Объявляет — FRigidAnimationPayloadContext& RigidAnimationPayloadContext = TransformationPayloadContexts.FindOrAdd(Node);
613           Записывает в RigidAnimationPayloadContext.Node значение Node
614           Записывает в TransformationPayloadContexts.FindOrAdd(Node).RotationProp значение &Prop
616         Если (FCStringAnsi::Strcmp(UFBX_Lcl_Scaling, Prop.prop_name.data)==0)
618           Объявляет — FRigidAnimationPayloadContext& RigidAnimationPayloadContext = TransformationPayloadContexts.FindOrAdd(Node);
619           Записывает в RigidAnimationPayloadContext.Node значение Node
620           Записывает в TransformationPayloadContexts.FindOrAdd(Node).ScalingProp значение &Prop
625     Перебор — for (const TPair<const ufbx_node*, FRigidAnimationPayloadContext>& Pair : TransformationPayloadContexts)
627       Объявляет — const ufbx_node* Node = Pair.Key;
628       Объявляет — const FRigidAnimationPayloadContext& RigidAnimationPayloadContext = Pair.Value;
632       Объявляет — constexpr int32 TranslationChannel = 0x0001 | 0x0002 | 0x0004;
633       Объявляет — constexpr int32 RotationChannel = 0x0008 | 0x0010 | 0x0020;
634       Объявляет — constexpr int32 ScaleChannel = 0x0040 | 0x0080 | 0x0100;
636       Объявляет — int32 UsedChannels = 0;
637       Если (RigidAnimationPayloadContext.TranslationProp && Algo::AnyOf(MakeConstArrayView(RigidAnimationPayloadContext.TranslationProp->anim_value->curves)))
639         Обновляет UsedChannels операцией |= с TranslationChannel
641       Если (RigidAnimationPayloadContext.RotationProp && Algo::AnyOf(MakeConstArrayView(RigidAnimationPayloadContext.RotationProp->anim_value->curves)))
643         Обновляет UsedChannels операцией |= с RotationChannel
645       Если (RigidAnimationPayloadContext.ScalingProp && Algo::AnyOf(MakeConstArrayView(RigidAnimationPayloadContext.ScalingProp->anim_value->curves)))
647         Обновляет UsedChannels операцией |= с ScaleChannel
650       Если (UsedChannels != 0)
652         Если (UInterchangeSceneNode** Found = Parser.ElementIdToSceneNode.Find(Node->element_id))
654           Объявляет — UInterchangeSceneNode* SceneNode = *Found;
656           Объявляет — const FString PayloadKeySuffix = FString::Printf(TEXT("_RigidAnimationPayloadKey_%d"), AnimStackIndex);
657           Объявляет — const FString PayloadKey = Parser.GetNodeUid(*Node) + PayloadKeySuffix;
658           Если (ensure(!Parser.PayloadContexts.Contains(PayloadKey)))
660             Вызывает Parser.PayloadContexts.Add(PayloadKey, RigidAnimationPayloadContext)
662             Объявляет — UInterchangeTransformAnimationTrackNode* TransformAnimTrackNode = NewObject< UInterchangeTransformAnimationTrackNode >(&NodeContainer);
664             Объявляет — const FString TransformAnimTrackNodeName = FString::Printf(TEXT("%s"), *SceneNode->GetDisplayLabel());
665             Объявляет — const FString TransformAnimTrackNodeUid = TEXT("\\AnimationTrack\\") + TransformAnimTrackNodeName;
667             Вызывает NodeContainer.SetupNode(TransformAnimTrackNode, TransformAnimTrackNodeUid, TransformAnimTrackNodeName, EInterchangeNodeContainerType::TranslatedAsset)
668             Вызывает TransformAnimTrackNode->SetCustomActorDependencyUid(*SceneNode->GetUniqueID())
669             Вызывает TransformAnimTrackNode->SetCustomAnimationPayloadKey(PayloadKey, EInterchangeAnimationPayLoadType::CURVE)
670             Вызывает TransformAnimTrackNode->SetCustomUsedChannels(UsedChannels)
682 Объявляет — TArray<FString> AnimTrackNodeUids;
683 Вызывает NodeContainer.IterateNodesOfType<UInterchangeAnimationTrackNode>([&](const FString& NodeUid, UInterchangeAnimationTrackNode* TransformAnimationTrackNode) { AnimTrackNodeUids.Add(NodeUid); })
689 Если (AnimTrackNodeUids.Num() > 0)
691   Объявляет — FString Name;
692   Если (UInterchangeSceneNode** RootSceneNodeFound = Parser.ElementIdToSceneNode.Find(Parser.Scene->root_node->element_id))
694     Объявляет — UInterchangeSceneNode* RootSceneNode = *RootSceneNodeFound;
695     Записывает в Name значение RootSceneNode->GetName()
698   Объявляет — UInterchangeAnimationTrackSetNode* TrackSetNode = NewObject< UInterchangeAnimationTrackSetNode >(&NodeContainer);
700   Вызывает TrackSetNode->SetCustomFrameRate(FrameRate)
702   Объявляет — const FString AnimTrackSetNodeUid = TEXT("\\Animation\\") + Name;
703   Объявляет — const FString AnimTrackSetNodeDisplayLabel = Name + TEXT("_TrackSetNode");
705   Вызывает NodeContainer.SetupNode(TrackSetNode, AnimTrackSetNodeUid, AnimTrackSetNodeDisplayLabel, EInterchangeNodeContainerType::TranslatedAsset)
707   Перебор — for (const FString& AimTrackNodeUid : AnimTrackNodeUids)
709     Вызывает TrackSetNode->AddCustomAnimationTrackUid(AimTrackNodeUid)
```

<a id="sym-415781"></a>

## UE::Interchange::Private::FUfbxAnimation::AddAnimation::__anon65ce1eb20202

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 432 · function

```
UE::Interchange::Private::FUfbxAnimation::AddAnimation::__anon65ce1eb20202(FString SkeletonRootNodeUid, TInterval<double> AnimInterval=TInterval<double>())
```

Лямбда AST · строки 432–468

```
431 Захват лямбды — [&]
433 Объявляет — UInterchangeSkeletalAnimationTrackNode*& SkeletalAnimationTrackNode = TrackNodePerSkeletonRoot.FindOrAdd(SkeletonRootNodeUid);
434 Если (!SkeletalAnimationTrackNode)
436   Объявляет — FString TrackNodeUid = AnimUtils::CreateTrackNodeUid(SkeletonRootNodeUid, AnimStackIndex);
438   Записывает в SkeletalAnimationTrackNode значение NewObject< UInterchangeSkeletalAnimationTrackNode >(&NodeContainer)
439   Вызывает SkeletalAnimationTrackNode->InitializeNode(TrackNodeUid, DisplayString, EInterchangeNodeContainerType::TranslatedAsset)
440   Вызывает SkeletalAnimationTrackNode->AddBooleanAttribute(TEXT("RenameLikeLegacyFbx"), true)
441   Вызывает SkeletalAnimationTrackNode->SetCustomAnimationSampleRate(Parser.Scene->settings.frames_per_second)
443   Вызывает SkeletalAnimationTrackNode->SetCustomSkeletonNodeUid(SkeletonRootNodeUid)
445   Вызывает SkeletalAnimationTrackNode->SetCustomSourceTimelineAnimationStartTime(Stack->time_begin)
446   Вызывает SkeletalAnimationTrackNode->SetCustomSourceTimelineAnimationStopTime(Stack->time_end)
447   Вызывает NodeContainer.AddNode(SkeletalAnimationTrackNode)
450 Объявляет — double CustomAnimationStartTime;
451 Объявляет — double CustomAnimationStopTime;
452 Если (SkeletalAnimationTrackNode->GetCustomAnimationStartTime(CustomAnimationStartTime))
454   Вызывает AnimInterval.Include(CustomAnimationStartTime)
456 Если (SkeletalAnimationTrackNode->GetCustomAnimationStopTime(CustomAnimationStopTime))
458   Вызывает AnimInterval.Include(CustomAnimationStopTime)
461 Если (AnimInterval.IsValid())
463   Вызывает SkeletalAnimationTrackNode->SetCustomAnimationStartTime(AnimInterval.Min)
464   Вызывает SkeletalAnimationTrackNode->SetCustomAnimationStopTime(AnimInterval.Max)
467 Возвращает SkeletalAnimationTrackNode
```

<a id="sym-415782"></a>

## UE::Interchange::Private::FUfbxAnimation::AddAnimation::__anon65ce1eb20302

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 566 · function

```
UE::Interchange::Private::FUfbxAnimation::AddAnimation::__anon65ce1eb20302(const FString& NodeUid, UInterchangeSceneNode* SceneNode)
```

Лямбда AST · строки 566–573

```
565 Захват лямбды — [&]
567 Объявляет — FString AssetInstanceUid;
568 Если (SceneNode->GetCustomAssetInstanceUid(AssetInstanceUid) && AssetInstanceUid == MeshNode->GetUniqueID())
571   Вызывает SkeletonNodes.Add(SceneNode)
```

<a id="sym-415783"></a>

## UE::Interchange::Private::FUfbxAnimation::AddAnimation::__anon65ce1eb20402

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 684 · function

```
UE::Interchange::Private::FUfbxAnimation::AddAnimation::__anon65ce1eb20402(const FString& NodeUid, UInterchangeAnimationTrackNode* TransformAnimationTrackNode)
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — [&]
685 Вызывает AnimTrackNodeUids.Add(NodeUid)
```

<a id="sym-415784"></a>

## UE::Interchange::Private::FUfbxAnimation::AddNodeAttributeCurvesAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.cpp, строка 714 · function

```
bool UE::Interchange::Private::FUfbxAnimation::AddNodeAttributeCurvesAnimation(FUfbxParser & Parser,const FString NodeUid,const ufbx_prop & Prop,const ufbx_anim_value & AnimValue,TOptional<FString> & OutPayloadKey,TOptional<bool> & OutIsStepCurve,FString & OutCurveName)
```

AST · строки 714–786

```
722 Объявляет — FString PropertyName = Convert::ToUnrealString(Prop.name);
723 Объявляет — FString PayLoadKey = NodeUid + PropertyName + TEXT("_AnimationPayloadKey");
724 Если (Parser.PayloadContexts.Contains(PayLoadKey))
727   Записывает в PayLoadKey значение NodeUid + PropertyName + FString::FromInt(AnimValue.element_id) + TEXT("_AnimationPayloadKey")
729 Если (!ensure(!Parser.PayloadContexts.Contains(PayLoadKey)))
731   Возвращает false
734 Объявляет — bool bIsStepCurve;
735 Выбор ветви — switch (Prop.type)
737   Ветка UFBX_PROP_NUMBER
738   Ветка UFBX_PROP_VECTOR
739   Ветка UFBX_PROP_COLOR
740   Ветка UFBX_PROP_COLOR_WITH_ALPHA
741   Ветка UFBX_PROP_TRANSLATION
742   Ветка UFBX_PROP_ROTATION
743   Ветка UFBX_PROP_SCALING
744   Ветка UFBX_PROP_DISTANCE
745   Ветка UFBX_PROP_COMPOUND
746     Записывает в bIsStepCurve значение false
747     Выходит из ближайшего цикла или switch — break;
748   Ветка default
749     Записывает в bIsStepCurve значение true
750 Операция — ;
752 Объявляет — bool bHasCurve = false;
754 Перебор — for (const ufbx_anim_curve* Curve: AnimValue.curves)
756   Если (Curve)
758     Записывает в bHasCurve значение true
759     Перебор — for (const ufbx_keyframe& Keyframe : Curve->keyframes)
761       Если (Keyframe.interpolation != UFBX_INTERPOLATION_CONSTANT_PREV && Keyframe.interpolation != UFBX_INTERPOLATION_CONSTANT_NEXT)
764         Записывает в bIsStepCurve значение false
770 Если (!bHasCurve)
773   Возвращает false
776 Записывает в OutIsStepCurve значение bIsStepCurve
777 Вызывает Parser.PayloadContexts.Add(PayLoadKey, FPropertyAnimationPayloadContext{ .Prop = &Prop, .AnimValue = &AnimValue, .bIsStepAnimation = bIsStepCurve })
782 Записывает в OutPayloadKey значение PayLoadKey
783 Записывает в OutCurveName значение Convert::ToUnrealString(AnimValue.name)
785 Возвращает true
```

<a id="sym-415785"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchSkinnedAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.h, строка 26 · prototype

```
void UE::Interchange::Private::FUfbxAnimation::FetchSkinnedAnimation(ufbx_scene * Scene,const UE::Interchange::FAnimationPayloadQuery & PayloadQuery,const FSkeletalAnimationPayloadContext & SkeletalAnimationPayload,FAnimationPayloadData & PayloadData)
```

[Разбор связанной реализации](symbols-0416.md#sym-415773)

<a id="sym-415786"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchMorphTargetAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.h, строка 27 · prototype

```
bool UE::Interchange::Private::FUfbxAnimation::FetchMorphTargetAnimation(const FUfbxParser & Parser,const FMorphAnimationPayloadContext & Animation,TArray<FInterchangeCurve> & OutCurves)
```

[Разбор связанной реализации](symbols-0416.md#sym-415774)

<a id="sym-415787"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchRigidAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.h, строка 28 · prototype

```
bool UE::Interchange::Private::FUfbxAnimation::FetchRigidAnimation(const FUfbxParser & Parser,const FRigidAnimationPayloadContext & Animation,TArray<FInterchangeCurve> & OutCurves)
```

[Разбор связанной реализации](symbols-0416.md#sym-415776)

<a id="sym-415788"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchPropertyAnimationCurves

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.h, строка 30 · prototype

```
bool UE::Interchange::Private::FUfbxAnimation::FetchPropertyAnimationCurves(const FUfbxParser & Parser,const FPropertyAnimationPayloadContext & Animation,TArray<FInterchangeCurve> & OutCurves)
```

[Разбор связанной реализации](symbols-0416.md#sym-415778)

<a id="sym-415789"></a>

## UE::Interchange::Private::FUfbxAnimation::FetchPropertyAnimationStepCurves

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.h, строка 31 · prototype

```
bool UE::Interchange::Private::FUfbxAnimation::FetchPropertyAnimationStepCurves(const FUfbxParser & Parser,const FPropertyAnimationPayloadContext & Animation,TArray<FInterchangeStepCurve> & OutCurves)
```

[Разбор связанной реализации](symbols-0416.md#sym-415779)

<a id="sym-415790"></a>

## UE::Interchange::Private::FUfbxAnimation::AddAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.h, строка 33 · prototype

```
void UE::Interchange::Private::FUfbxAnimation::AddAnimation(FUfbxParser & Parser,FUfbxScene & Scene,const FUfbxMesh & Meshes,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415780)

<a id="sym-415791"></a>

## UE::Interchange::Private::FUfbxAnimation::AddNodeAttributeCurvesAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxAnimation.h, строка 35 · prototype

```
bool UE::Interchange::Private::FUfbxAnimation::AddNodeAttributeCurvesAnimation(FUfbxParser & Parser,const FString NodeUid,const ufbx_prop & Prop,const ufbx_anim_value & AnimValue,TOptional<FString> & OutPayloadKey,TOptional<bool> & OutIsStepCurve,FString & OutCurveName)
```

[Разбор связанной реализации](symbols-0416.md#sym-415784)

<a id="sym-415792"></a>

## UE::Interchange::Private::Convert::FMeshNameAndUid::FMeshNameAndUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.cpp, строка 12 · function

```
UE::Interchange::Private::Convert::FMeshNameAndUid::FMeshNameAndUid(FUfbxParser & Parser,const ufbx_element & Mesh)
```

Границы Ctags · строки 12–16

```
15 Пустое тело функции.
```

<a id="sym-415793"></a>

## UE::Interchange::Private::Convert::ToUnrealString

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 17 · function

```
FString UE::Interchange::Private::Convert::ToUnrealString(const ufbx_string & Src)
```

Возвращает результат UTF8_TO_TCHAR с аргументами Src.data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает UTF8_TO_TCHAR(Src.data)
```

<a id="sym-415794"></a>

## UE::Interchange::Private::Convert::FMeshNameAndUid::FMeshNameAndUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 24 · prototype

```
UE::Interchange::Private::Convert::FMeshNameAndUid::FMeshNameAndUid(FUfbxParser & Parser,const ufbx_element & Mesh)
```

[Разбор связанной реализации](symbols-0416.md#sym-415792)

<a id="sym-415795"></a>

## UE::Interchange::Private::Convert::FMeshNameAndUid::FMeshNameAndUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 26 · function

```
UE::Interchange::Private::Convert::FMeshNameAndUid::FMeshNameAndUid(FUfbxParser & Parser,const ufbx_mesh & Mesh)
```

AST · строки 26–26

```
26 Инициализирует — : FMeshNameAndUid(Parser, Mesh.element)
26 Пустое тело функции.
```

<a id="sym-415796"></a>

## UE::Interchange::Private::Convert::FMeshNameAndUid::FMeshNameAndUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 27 · function

```
UE::Interchange::Private::Convert::FMeshNameAndUid::FMeshNameAndUid(FUfbxParser & Parser,const ufbx_blend_shape & Shape)
```

AST · строки 27–27

```
27 Инициализирует — : FMeshNameAndUid(Parser, Shape.element)
27 Пустое тело функции.
```

<a id="sym-415797"></a>

## UE::Interchange::Private::Convert::ConvertVec2

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 33 · function

```
FVector2d UE::Interchange::Private::Convert::ConvertVec2(const ufbx_vec2 & V)
```

Возвращает результат FVector2d с аргументами V.x, V.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FVector2d(V.x, V.y)
```

<a id="sym-415798"></a>

## UE::Interchange::Private::Convert::ConvertUV

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 38 · function

```
FVector2d UE::Interchange::Private::Convert::ConvertUV(const ufbx_vec2 & V)
```

Возвращает результат FVector2d с аргументами V.x, 1.0-V.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FVector2d(V.x, 1.0-V.y)
```

<a id="sym-415799"></a>

## UE::Interchange::Private::Convert::ConvertVec3

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 43 · function

```
FVector UE::Interchange::Private::Convert::ConvertVec3(const ufbx_vec3 & V)
```

Возвращает результат FVector с аргументами V.x, V.y, V.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FVector(V.x, V.y, V.z)
```

<a id="sym-415800"></a>

## UE::Interchange::Private::Convert::ConvertVec4

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 48 · function

```
FVector4d UE::Interchange::Private::Convert::ConvertVec4(const ufbx_vec4 & V)
```

Возвращает результат FVector4d с аргументами V.x, V.y, V.z, V.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FVector4d(V.x, V.y, V.z, V.w)
```

<a id="sym-415801"></a>

## UE::Interchange::Private::Convert::ConvertQuat

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 53 · function

```
FQuat UE::Interchange::Private::Convert::ConvertQuat(const ufbx_quat & Q)
```

Возвращает результат FQuat с аргументами Q.x, Q.y, Q.z, Q.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FQuat(Q.x, Q.y, Q.z, Q.w)
```

<a id="sym-415802"></a>

## UE::Interchange::Private::Convert::ConvertColor

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 58 · function

```
FLinearColor UE::Interchange::Private::Convert::ConvertColor(const ufbx_vec4 & Color)
```

AST · строки 58–66

```
61 Объявляет — FVector4d ConvertedColor = Convert::ConvertVec4(Color ).ComponentMax(FVector4d::Zero() ).ComponentMin(FVector4d::One()) *255.f;
65 Возвращает FLinearColor(FColor{uint8(ConvertedColor.X), uint8(ConvertedColor.Y), uint8(ConvertedColor.Z), uint8(ConvertedColor.W)})
```

<a id="sym-415803"></a>

## UE::Interchange::Private::Convert::ConvertTransform

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 68 · function

```
FTransform UE::Interchange::Private::Convert::ConvertTransform(const ufbx_transform & InTransform)
```

AST · строки 68–77

```
70 Объявляет — FTransform Result;
72 Вызывает Result.SetTranslation(ConvertVec3(InTransform.translation))
73 Вызывает Result.SetScale3D(ConvertVec3(InTransform.scale))
74 Вызывает Result.SetRotation(ConvertQuat(InTransform.rotation))
76 Возвращает Result
```

<a id="sym-415804"></a>

## UE::Interchange::Private::Convert::ConvertMatrix

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxConvert.h, строка 79 · function

```
FMatrix UE::Interchange::Private::Convert::ConvertMatrix(const ufbx_matrix & Matrix)
```

AST · строки 79–87

```
81 Возвращает FMatrix( ConvertVec3(Matrix.cols[0]), ConvertVec3(Matrix.cols[1]), ConvertVec3(Matrix.cols[2]), ConvertVec3(Matrix.cols[3]) )
```

<a id="sym-415805"></a>

## UE::Interchange::Private::FMaterialMapConverter::FMaterialMapConverter

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 56 · function

```
UE::Interchange::Private::FMaterialMapConverter::FMaterialMapConverter(FUfbxParser & InParser,UInterchangeBaseNodeContainer & InNodeContainer,UInterchangeBaseNode & InMaterialInstance)
```

AST · строки 56–61

```
57 Инициализирует — : Parser(InParser) , NodeContainer(InNodeContainer) , MaterialInstance(InMaterialInstance)
60 Пустое тело функции.
```

<a id="sym-415806"></a>

## UE::Interchange::Private::FMaterialMapConverter::FindTextureFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 63 · function

```
FString UE::Interchange::Private::FMaterialMapConverter::FindTextureFile(const FUfbxParser & Parser,const ufbx_texture & Texture)
```

AST · строки 63–111

```
67 Объявляет — FString TextureFilepath = Convert::ToUnrealString(Texture.absolute_filename);
68 Вызывает FPaths::NormalizeFilename(TextureFilepath)
69 Если (FPaths::FileExists(TextureFilepath))
71   Возвращает TextureFilepath
74 Объявляет — FString FileBasePath = FPaths::GetPath(Parser.SourceFilename);
76 Объявляет — FString RelativeToFileBasePath = FileBasePath / FPaths::GetCleanFilename(TextureFilepath);
77 Вызывает FPaths::NormalizeFilename(RelativeToFileBasePath)
78 Если (FPaths::FileExists(RelativeToFileBasePath))
80   Возвращает RelativeToFileBasePath
83 Объявляет — FString RelativeToFBXTextureFilepath = FileBasePath / Convert::ToUnrealString(Texture.relative_filename);
84 Вызывает FPaths::NormalizeFilename(RelativeToFBXTextureFilepath)
85 Если ( FPaths::FileExists(RelativeToFBXTextureFilepath) )
87   Возвращает RelativeToFBXTextureFilepath
90 Объявляет — FString FilenameToFBXTextureFilepath = FileBasePath / Convert::ToUnrealString(Texture.filename);
91 Вызывает FPaths::NormalizeFilename(FilenameToFBXTextureFilepath)
92 Если ( FPaths::FileExists(FilenameToFBXTextureFilepath) )
94   Возвращает FilenameToFBXTextureFilepath
98 Объявляет — FString AbsoluteAsRelativeToFBXTextureFilepath = FileBasePath / Convert::ToUnrealString(Texture.absolute_filename);
99 Вызывает FPaths::NormalizeFilename(AbsoluteAsRelativeToFBXTextureFilepath )
100 Если ( FPaths::FileExists(AbsoluteAsRelativeToFBXTextureFilepath ) )
102   Возвращает AbsoluteAsRelativeToFBXTextureFilepath
105 Если (TextureFilepath.IsEmpty())
108   Возвращает FString::Printf(TEXT("Texture_%d"), Texture.element_id)
110 Возвращает TextureFilepath
```

<a id="sym-415807"></a>

## UE::Interchange::Private::FMaterialMapConverter::CreateTexture2DNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 113 · function

```
const UInterchangeTexture2DNode * UE::Interchange::Private::FMaterialMapConverter::CreateTexture2DNode(const ufbx_texture & Texture)
```

Возвращает результат CreateTexture2DNode с аргументами Parser, NodeContainer, Texture, &MaterialInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает CreateTexture2DNode(Parser, NodeContainer, Texture, &MaterialInstance)
```

<a id="sym-415808"></a>

## UE::Interchange::Private::FMaterialMapConverter::CreateTexture2DNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 118 · function

```
const UInterchangeTexture2DNode * UE::Interchange::Private::FMaterialMapConverter::CreateTexture2DNode(FUfbxParser & Parser,UInterchangeBaseNodeContainer & NodeContainer,const ufbx_texture & Texture,UInterchangeBaseNode * InMaterialInstance=nullptr)
```

AST · строки 118–162

```
120 Если (Texture.type != UFBX_TEXTURE_FILE)
122   Возвращает nullptr
124 Объявляет — const FString TextureFilename = FindTextureFile(Parser, Texture);
126 Если (TextureFilename.IsEmpty() || !FPaths::FileExists(TextureFilename))
129   Если (Texture.content.data && Texture.content.size > 0)
131     Ветка препроцессора — #if WITH_ENGINE
132       Вызывает Parser.PayloadContexts.Add(TextureFilename, FPayloadContext(FPayloadContext::Element, Texture.element_id))
135   Иначе
137     Если (!GIsAutomationTesting)
139       Объявляет — UInterchangeResultTextureDisplay_TextureFileDoNotExist* Message = Parser.AddMessage<UInterchangeResultTextureDisplay_TextureFileDoNotExist>();
140       Записывает в Message->TextureName значение TextureFilename
141       Записывает в Message->MaterialName значение InMaterialInstance ? InMaterialInstance->GetDisplayLabel() : FString()
143     Возвращает nullptr
147 Объявляет — FString TextureName;
148 Объявляет — FString TextureNodeID;
149 Вызывает ensure(UInterchangeTextureNode::ExtractNodeUidAndNameFromFilePath(TextureFilename, TextureNodeID, TextureName))
151 Если (const UInterchangeTexture2DNode* TextureNode = Cast<const UInterchangeTexture2DNode>(NodeContainer.GetNode(TextureNodeID)))
153   Возвращает TextureNode
156 Объявляет — UInterchangeTexture2DNode* NewTextureNode = UInterchangeTexture2DNode::Create(&NodeContainer, TextureNodeID, TextureName);
159 Вызывает NewTextureNode->SetPayLoadKey(TextureFilename)
161 Возвращает NewTextureNode
```

<a id="sym-415809"></a>

## UE::Interchange::Private::CreateMaterialInstanceNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 169 · function

```
UInterchangeMaterialInstanceNode * UE::Interchange::Private::CreateMaterialInstanceNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeUID,const FString & NodeLabel)
```

AST · строки 169–175

```
171 Объявляет — UInterchangeMaterialInstanceNode* MaterialInstanceNode = NewObject<UInterchangeMaterialInstanceNode>(&NodeContainer);
172 Вызывает NodeContainer.SetupNode(MaterialInstanceNode, NodeUID, NodeLabel, EInterchangeNodeContainerType::TranslatedAsset)
174 Возвращает MaterialInstanceNode
```

<a id="sym-415810"></a>

## UE::Interchange::Private::FUfbxMaterial::AddAllTextures

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 177 · function

```
void UE::Interchange::Private::FUfbxMaterial::AddAllTextures(UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 177–183

```
179 Перебор — for (const ufbx_texture* Texture : Parser.Scene->textures)
181   Вызывает FMaterialMapConverter::CreateTexture2DNode(Parser, NodeContainer, *Texture)
```

<a id="sym-415811"></a>

## UE::Interchange::Private::FUfbxMaterial::AddMaterials

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 185 · function

```
void UE::Interchange::Private::FUfbxMaterial::AddMaterials(UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 185–452

```
187 Объявляет — using namespace UE::Interchange::Materials;
189 Перебор — for (ufbx_material* Material : Parser.Scene->materials)
191   Если (!Material)
193     Переходит к следующей итерации — continue;
196   Объявляет — FString MaterialLabel = Parser.GetMaterialLabel(*Material);
198   Объявляет — FString MaterialUid = Parser.GetMaterialUid(*Material);
199   Объявляет — UInterchangeMaterialInstanceNode* MaterialInstanceNode = CreateMaterialInstanceNode(NodeContainer, MaterialUid, MaterialLabel);
200   Если (MaterialInstanceNode == nullptr)
202     Объявляет — FFormatNamedArguments Args { { TEXT("MaterialName"), FText::FromString(MaterialLabel) } };
206     Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
207     Записывает в Message->Text значение FText::Format(LOCTEXT("CannotCreateUfbxMaterial", "Cannot create uFBX material '{MaterialName}'."), Args)
208     Переходит к следующей итерации — continue;
212   Объявляет — bool bHasUVTransform = false;
214   Объявляет — FMaterialMapConverter MaterialMapConverter(Parser, NodeContainer, *MaterialInstanceNode);
216   Объявляет — auto SetColorFromMap = [&MaterialInstanceNode](FName InputName, const ufbx_material_map& Map, float Factor, TFunctionRef<bool(const FLinearColor&)> Filter = [](const FLinearColor&){return true;}) -> bool { if (Map.value_components >=3) { const FString InputAttributeKey = InputName.ToString(); FLinearColor PropertyValue = (Map.value_components == 4) ? FLinearColor(Convert::ConvertVec4(Map.value_vec4) * Factor) : FLinearColor(Convert::ConvertVec3(Map.value_vec3) * Factor); if (Filter(PropertyValue)) { return MaterialInstanceNode->AddVectorParameterValue(InputAttributeKey, PropertyValue); } } return false; };
234   Объявляет — auto SetScalarFromMap = [&MaterialInstanceNode](FName InputName, const ufbx_material_map& Map, float Factor) -> bool { const FString InputAttributeKey = InputName.ToString(); float PropertyValue(Map.value_real); return MaterialInstanceNode->AddScalarParameterValue(InputAttributeKey, PropertyValue); };
241   Объявляет — auto SetTextureFromMap = [&MaterialInstanceNode, &MaterialMapConverter, &bHasUVTransform](FName InputName, const ufbx_material_map& Map, float Factor) -> const UInterchangeTexture2DNode* { const ufbx_texture* Texture = Map.texture_enabled ? Map.texture : nullptr; if (!Texture) { return nullptr; } const UInterchangeTexture2DNode* TextureNode = MaterialMapConverter.CreateTexture2DNode(*Texture); if (!TextureNode) { return nullptr; } const FString TextureMapInput = InputName.ToString() + TEXT("Map"); MaterialInstanceNode->AddTextureParameterValue(TextureMapInput, TextureNode->GetUniqueID()); // Using MapWeight=1.0 to have same behavior as FBX SDK/legacy parser MaterialInstanceNode->AddScalarParameterValue(TextureMapInput + TEXT("Weight"), 1.0); if (Texture->has_uv_transform) { MaterialInstanceNode->AddScalarParameterValue(TextureMapInput + TEXT("TilingU"), Texture->uv_transform.scale.x); MaterialInstanceNode->AddScalarParameterValue(TextureMapInput + TEXT("TilingV"), Texture->uv_transform.scale.y); } return TextureNode; };
271   Объявляет — bool bHasInput = false;
274   Если (Material->fbx.diffuse_color.has_value)
276     Объявляет — FName InputName = Phong::Parameters::DiffuseColor;
277     Объявляет — const float Factor = GET_VALLUE_FROM_FACTOR_MAP(Material->fbx.diffuse_factor);
278     Объявляет — const ufbx_material_map& Map = Material->fbx.diffuse_color;
280     Обновляет bHasInput операцией |= с SetTextureFromMap(InputName, Map, Factor) ? true : SetColorFromMap(InputName, Map, Factor)
284   Если (Material->fbx.ambient_color.has_value)
286     Объявляет — FName InputName = Phong::Parameters::AmbientColor;
287     Объявляет — const float Factor = GET_VALLUE_FROM_FACTOR_MAP(Material->fbx.ambient_factor);
288     Объявляет — const ufbx_material_map& Map = Material->fbx.ambient_color;
290     Обновляет bHasInput операцией |= с SetTextureFromMap(InputName, Map, Factor) ? true : SetColorFromMap(InputName, Map, Factor)
294   Если (Material->fbx.emission_color.has_value)
296     Объявляет — const FName InputName = Phong::Parameters::EmissiveColor;
297     Объявляет — const float Factor = GET_VALLUE_FROM_FACTOR_MAP(Material->fbx.emission_factor);
298     Объявляет — const ufbx_material_map& Map = Material->fbx.emission_color;
300     Обновляет bHasInput операцией |= с SetTextureFromMap(InputName, Map, Factor) ? true : Convert::ConvertVec3(Material->fbx.emission_color.value_vec3).IsNearlyZero() ? false : SetColorFromMap(InputName, Map, Factor)
305   Объявляет — bool bIsPhong = false;
308   Если (Material->fbx.specular_color.has_value)
310     Объявляет — const FName InputName = Phong::Parameters::SpecularColor;
311     Объявляет — const float Factor = GET_VALLUE_FROM_FACTOR_MAP(Material->fbx.specular_factor);
312     Объявляет — const ufbx_material_map& Map = Material->fbx.specular_color;
314     Если (bool bHasSpecular = SetTextureFromMap(InputName, Map, Factor) ? true : SetColorFromMap(InputName, Map, Factor))
316       Записывает в bHasInput значение true
317       Записывает в bIsPhong значение true
322   Если (Material->fbx.specular_exponent.has_value)
324     Объявляет — const FName InputName = Phong::Parameters::Shininess;
325     Объявляет — const float Shininess = Material->fbx.specular_exponent.value_real;
326     Объявляет — const ufbx_material_map& Map = Material->fbx.specular_exponent;
328     Если (SetTextureFromMap(InputName, Map, 1.f))
330       Обновляет bIsPhong операцией |= с MaterialInstanceNode->AddStaticSwitchParameterValue(TEXT("bHasShininessMap"), true)
332     Иначе
334       Обновляет bIsPhong операцией |= с SetScalarFromMap(InputName, Map, Shininess)
337     Обновляет bHasInput операцией |= с bIsPhong
340   Объявляет — FString BumpMaterial;
343   Если (Material->fbx.normal_map.has_value)
345     Если (SetTextureFromMap(Phong::Parameters::Normal, Material->fbx.normal_map, 1.f))
347       Записывает в bHasInput значение true
349     Иначе
349       Если (SetTextureFromMap(Phong::Parameters::Normal, Material->fbx.bump, 1.f))
351         Записывает в BumpMaterial значение TEXT("Bump")
352         Записывает в bHasInput значение true
356   Вызывает MaterialInstanceNode->AddStaticSwitchParameterValue(TEXT("bIsPhong"), bIsPhong)
362   Объявляет — bool bOpaque = false;
363   Если (Material->shader_type == UFBX_SHADER_FBX_PHONG || Material->shader_type == UFBX_SHADER_FBX_LAMBERT)
366     Перебор — for (const ufbx_prop& Prop : Material->props.props)
368       Если (Convert::ToUnrealString(Prop.name) == TEXT("Opacity"))
370         Записывает в bOpaque значение Prop.value_real >= 1.f
377   Если (Material->fbx.transparency_color.has_value)
379     Объявляет — FName InputName = Phong::Parameters::Opacity;
380     Объявляет — const ufbx_material_map& ColorMap = Material->fbx.transparency_color;
381     Объявляет — const float Factor = GET_VALLUE_FROM_FACTOR_MAP(Material->fbx.transparency_factor);
383     Если (ColorMap.texture_enabled && ColorMap.texture)
385       Объявляет — FString HasOpacity{ TEXT("bHasOpacity") };
386       Объявляет — EBlendMode BlendMode = EBlendMode::BLEND_Translucent;
389       Если (bOpaque && ColorMap.value_int == 0)
391         Записывает в InputName значение Phong::Parameters::OpacityMask
392         Записывает в BlendMode значение EBlendMode::BLEND_Masked
393         Обновляет HasOpacity операцией += с TEXT("Mask")
396       Обновляет HasOpacity операцией += с TEXT("Map")
397       Вызывает MaterialInstanceNode->SetCustomBlendMode(BlendMode)
399       Если (const UInterchangeTexture2DNode* Texture2DNode = SetTextureFromMap(InputName, ColorMap, 1.0f))
401         Записывает в bHasInput значение true
404         Если (Parser.DoesTextureHaveAlpha(*Texture2DNode->GetPayLoadKey(), *ColorMap.texture))
406           Вызывает MaterialInstanceNode->AddScalarParameterValue(TEXT("OpacitySourceChannel"), 1)
410     Иначе
412       Если (!bOpaque)
414         Объявляет — const float TransparencyScalar = Factor * ColorMap.value_real;
415         Объявляет — const float OpacityScalar = 1.f - FMath::Clamp(TransparencyScalar, 0.f, 1.f);
416         Если (OpacityScalar < 1.f)
418           Вызывает MaterialInstanceNode->SetCustomBlendMode(EBlendMode::BLEND_Translucent)
419           Обновляет bHasInput операцией |= с MaterialInstanceNode->AddScalarParameterValue(InputName.ToString(), OpacityScalar)
425   Объявляет — FString ShadingModel = bIsPhong ? TEXT("Phong") : TEXT("Lambert");
426   Объявляет — FString ParentMaterial{ TEXT("FBXLegacy") + ShadingModel + TEXT("SurfaceMaterial") + BumpMaterial };
427   Вызывает MaterialInstanceNode->SetCustomParent(TEXT("/InterchangeAssets/Materials/") + ParentMaterial + TEXT('.') + ParentMaterial)
430   Объявляет — TArray<FString> InputNames;
431   Если (!bHasInput)
433     Объявляет — FLinearColor BaseColor;
434     Записывает в BaseColor.R значение 0.7f
435     Записывает в BaseColor.G значение 0.7f
436     Записывает в BaseColor.B значение 0.7f
438     Объявляет — const FString InputValueKey = Phong::Parameters::DiffuseColor.ToString();
439     Вызывает MaterialInstanceNode->AddVectorParameterValue(InputValueKey, BaseColor)
444   Перебор — for (const ufbx_prop& Prop : Material->props.props)
446     Если (Prop.flags & UFBX_PROP_FLAG_USER_DEFINED)
448       Вызывает Parser.ConvertProperty(Prop, MaterialInstanceNode)
```

<a id="sym-415812"></a>

## UE::Interchange::Private::FUfbxMaterial::AddMaterials::__anon126301a10102

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 216 · function

```
UE::Interchange::Private::FUfbxMaterial::AddMaterials::__anon126301a10102(const FLinearColor&)
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — []
216 Возвращает true
```

<a id="sym-415813"></a>

## UE::Interchange::Private::FUfbxMaterial::AddMaterials::__anon126301a10202

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 217 · function

```
bool UE::Interchange::Private::FUfbxMaterial::AddMaterials::__anon126301a10202(FName InputName, const ufbx_material_map& Map, float Factor, TFunctionRef<bool(const FLinearColor&)> Filter = [](const FLinearColor&){})
```

Лямбда AST · строки 217–232

```
216 Захват лямбды — [&MaterialInstanceNode]
218 Если (Map.value_components >=3)
220   Объявляет — const FString InputAttributeKey = InputName.ToString();
222   Объявляет — FLinearColor PropertyValue = (Map.value_components == 4) ? FLinearColor(Convert::ConvertVec4(Map.value_vec4) * Factor) : FLinearColor(Convert::ConvertVec3(Map.value_vec3) * Factor);
225   Если (Filter(PropertyValue))
227     Возвращает MaterialInstanceNode->AddVectorParameterValue(InputAttributeKey, PropertyValue)
231 Возвращает false
```

<a id="sym-415814"></a>

## UE::Interchange::Private::FUfbxMaterial::AddMaterials::__anon126301a10302

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 235 · function

```
bool UE::Interchange::Private::FUfbxMaterial::AddMaterials::__anon126301a10302(FName InputName, const ufbx_material_map& Map, float Factor)
```

Лямбда AST · строки 235–239

```
234 Захват лямбды — [&MaterialInstanceNode]
236 Объявляет — const FString InputAttributeKey = InputName.ToString();
237 Объявляет — float PropertyValue(Map.value_real);
238 Возвращает MaterialInstanceNode->AddScalarParameterValue(InputAttributeKey, PropertyValue)
```

<a id="sym-415815"></a>

## UE::Interchange::Private::FUfbxMaterial::AddMaterials::__anon126301a10402

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.cpp, строка 242 · function

```
const UInterchangeTexture2DNode * UE::Interchange::Private::FUfbxMaterial::AddMaterials::__anon126301a10402(FName InputName, const ufbx_material_map& Map, float Factor)
```

Лямбда AST · строки 242–269

```
241 Захват лямбды — [&MaterialInstanceNode, &MaterialMapConverter, &bHasUVTransform]
243 Объявляет — const ufbx_texture* Texture = Map.texture_enabled ? Map.texture : nullptr;
244 Если (!Texture)
246   Возвращает nullptr
249 Объявляет — const UInterchangeTexture2DNode* TextureNode = MaterialMapConverter.CreateTexture2DNode(*Texture);
251 Если (!TextureNode)
253   Возвращает nullptr
256 Объявляет — const FString TextureMapInput = InputName.ToString() + TEXT("Map");
257 Вызывает MaterialInstanceNode->AddTextureParameterValue(TextureMapInput, TextureNode->GetUniqueID())
260 Вызывает MaterialInstanceNode->AddScalarParameterValue(TextureMapInput + TEXT("Weight"), 1.0)
262 Если (Texture->has_uv_transform)
264   Вызывает MaterialInstanceNode->AddScalarParameterValue(TextureMapInput + TEXT("TilingU"), Texture->uv_transform.scale.x)
265   Вызывает MaterialInstanceNode->AddScalarParameterValue(TextureMapInput + TEXT("TilingV"), Texture->uv_transform.scale.y)
268 Возвращает TextureNode
```

<a id="sym-415816"></a>

## UE::Interchange::Private::FUfbxMaterial::FUfbxMaterial

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.h, строка 16 · function

```
UE::Interchange::Private::FUfbxMaterial::FUfbxMaterial(FUfbxParser & Parser)
```

AST · строки 16–19

```
17 Инициализирует — : Parser(Parser)
18 Пустое тело функции.
```

<a id="sym-415817"></a>

## UE::Interchange::Private::FUfbxMaterial::AddMaterials

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.h, строка 21 · prototype

```
void UE::Interchange::Private::FUfbxMaterial::AddMaterials(UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415811)

<a id="sym-415818"></a>

## UE::Interchange::Private::FUfbxMaterial::AddAllTextures

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMaterial.h, строка 22 · prototype

```
void UE::Interchange::Private::FUfbxMaterial::AddAllTextures(UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415810)

<a id="sym-415819"></a>

## UE::Interchange::Private::MeshUtils::GetMeshMaterial

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 29 · function

```
ufbx_material * UE::Interchange::Private::MeshUtils::GetMeshMaterial(ufbx_mesh & Mesh,int MaterialIndex)
```

AST · строки 29–34

```
32 Объявляет — TConstArrayView<ufbx_material*> FbxMaterials(Mesh.materials.data, Mesh.materials.count);
33 Возвращает FbxMaterials.IsValidIndex(MaterialIndex) ? FbxMaterials[MaterialIndex] : nullptr
```

<a id="sym-415820"></a>

## UE::Interchange::Private::FFaceCollector::FFaceCollector

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 41 · function

```
UE::Interchange::Private::FFaceCollector::FFaceCollector(FMeshDescriptionBuilder & InBuilder,ufbx_mesh & InMesh,const int32 UvCount)
```

AST · строки 41–63

```
42 Инициализирует — : Builder(InBuilder) , Mesh(InMesh)
45 Вызывает VertexMapping.Reserve(Mesh.num_vertices)
46 Вызывает TriIndicesBuffer.SetNumUninitialized(Mesh.max_face_triangles * 3)
48 Вызывает UVIndexMap.SetNum(UvCount)
49 Цикл — for (int32 UvLayerIndex = 0; UvLayerIndex < UvCount; ++UvLayerIndex)
51   Объявляет — ufbx_uv_set& UvSet = Mesh.uv_sets[UvLayerIndex];
52   Объявляет — TArray<FUVID>& UvIndexMap = UVIndexMap[UvLayerIndex];
54   Вызывает Builder.ReserveNewUVs(UvSet.vertex_uv.values.count, UvLayerIndex)
55   Вызывает UvIndexMap.Reserve(UvSet.vertex_uv.values.count)
57   Перебор — for (const ufbx_vec2& Uv : UvSet.vertex_uv.values)
59     Объявляет — FUVID UvId = Builder.AppendUV(Convert::ConvertUV(Uv), UvLayerIndex);
60     Вызывает UvIndexMap.Add(UvId)
```

<a id="sym-415821"></a>

## UE::Interchange::Private::FFaceCollector::TriangulateFace

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 66 · function

```
int32 UE::Interchange::Private::FFaceCollector::TriangulateFace(const ufbx_face & Face)
```

AST · строки 66–69

```
68 Возвращает ufbx_triangulate_face(TriIndicesBuffer.GetData(), TriIndicesBuffer.Num(), &Mesh, Face)
```

<a id="sym-415822"></a>

## UE::Interchange::Private::FFaceCollector::ConvertVertexNormal

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 71 · function

```
FVector UE::Interchange::Private::FFaceCollector::ConvertVertexNormal(uint32_t TriangulatedIndex) const
```

AST · строки 71–74

```
73 Возвращает Convert::ConvertVec3(ufbx_get_vertex_vec3(&Mesh.vertex_normal, TriangulatedIndex))
```

<a id="sym-415823"></a>

## UE::Interchange::Private::FFaceCollector::ConvertVertexColor

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 76 · function

```
FLinearColor UE::Interchange::Private::FFaceCollector::ConvertVertexColor(uint32_t TriangulatedIndex) const
```

AST · строки 76–79

```
78 Возвращает Convert::ConvertColor(ufbx_get_vertex_vec4(&Mesh.vertex_color, TriangulatedIndex))
```

<a id="sym-415824"></a>

## UE::Interchange::Private::FFaceCollector::ConvertVertexTangent

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 81 · function

```
FVector UE::Interchange::Private::FFaceCollector::ConvertVertexTangent(uint32_t TriangulatedIndex) const
```

AST · строки 81–84

```
83 Возвращает Convert::ConvertVec3(ufbx_get_vertex_vec3(&Mesh.vertex_tangent, TriangulatedIndex))
```

<a id="sym-415825"></a>

## UE::Interchange::Private::FFaceCollector::ConvertVertexBiTangent

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 86 · function

```
FVector UE::Interchange::Private::FFaceCollector::ConvertVertexBiTangent(uint32_t TriangulatedIndex) const
```

AST · строки 86–89

```
88 Возвращает Convert::ConvertVec3(ufbx_get_vertex_vec3(&Mesh.vertex_bitangent, TriangulatedIndex))
```

<a id="sym-415826"></a>

## UE::Interchange::Private::FFaceCollector::AddFace

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 91 · function

```
void UE::Interchange::Private::FFaceCollector::AddFace(FPolygonGroupID GroupID,const ufbx_face & Face,uint32 FaceIndex)
```

AST · строки 91–164

```
93 Объявляет — int32 FaceTriCount = TriangulateFace(Face);
95 Объявляет — const uint32* TriangulatedIndices = TriIndicesBuffer.GetData();
96 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < FaceTriCount; ++TriangleIndex, TriangulatedIndices+=3)
98   Объявляет — FVertexInstanceID Triangle[3];
100   Объявляет — uint32 SrcVertexIndices[3];
101   Цикл — for (int32 Vertex = 0; Vertex < 3; ++Vertex)
103     Объявляет — uint32_t TriangulatedIndex = TriangulatedIndices[Vertex];
104     Записывает в SrcVertexIndices[Vertex] значение Mesh.vertex_position.indices[TriangulatedIndex]
108   Если (SrcVertexIndices[0] == SrcVertexIndices[1] || SrcVertexIndices[1] == SrcVertexIndices[2] || SrcVertexIndices[2] == SrcVertexIndices[0])
110     Операция — NumDegenerateTriangles ++
111     Переходит к следующей итерации — continue;
114   Ветка препроцессора — #ifdef WITH_MESH_DESCRIPTION_BUILDER
115     Цикл — for (int32 Vertex = 0; Vertex < 3; ++Vertex)
117       Объявляет — FVertexInstanceID VertexInstanceID = Builder.AppendInstance(VertexMapping[SrcVertexIndices[Vertex]]);
118       Записывает в Triangle[Vertex] значение VertexInstanceID
120       Объявляет — const uint32_t TriangulatedIndex = TriangulatedIndices[Vertex];
121       Если (Mesh.vertex_normal.exists)
123         Объявляет — FVector Normal = ConvertVertexNormal(TriangulatedIndex);
125         Если (Mesh.vertex_tangent.exists && Mesh.vertex_bitangent.exists)
127           Объявляет — FVector Tangent = ConvertVertexTangent(TriangulatedIndex);
128           Объявляет — FVector BiTangent = ConvertVertexBiTangent(TriangulatedIndex);
130           Вызывает Builder.SetInstanceTangentSpace(VertexInstanceID, Normal, Tangent, UE::Geometry::VectorUtil::BitangentSign(Normal, Tangent, BiTangent) )
134         Иначе
136           Вызывает Builder.SetInstanceNormal(VertexInstanceID, Normal)
140       Если (Mesh.vertex_color.exists)
142         Объявляет — FLinearColor Color(ConvertVertexColor(TriangulatedIndex));
143         Вызывает Builder.SetInstanceColor(VertexInstanceID, FVector4f(Color.R, Color.G, Color.B, Color.A))
147     Объявляет — const FTriangleID TriangleId = Builder.AppendTriangle(Triangle[0], Triangle[1], Triangle[2], GroupID);
148     Вызывает PolygonToFaceIndex.Add(FaceIndex)
150     Объявляет — const int32 UVCount = UVIndexMap.Num();
151     Цикл — for (int32 UvLayerIndex = 0; UvLayerIndex < UVCount; ++UvLayerIndex)
153       Объявляет — const ufbx_uv_set& UvSet = Mesh.uv_sets[UvLayerIndex];
154       Объявляет — const TArray<FUVID>& UvIndexMap = UVIndexMap[UvLayerIndex];
156       Вызывает Builder.AppendUVTriangle(TriangleId, UvIndexMap[UvSet.vertex_uv.indices[TriangulatedIndices[0]]], UvIndexMap[UvSet.vertex_uv.indices[TriangulatedIndices[1]]], UvIndexMap[UvSet.vertex_uv.indices[TriangulatedIndices[2]]], UvLayerIndex)
```

<a id="sym-415827"></a>

## UE::Interchange::Private::FUfbxMesh::AddAllMeshes

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 187 · function

```
void UE::Interchange::Private::FUfbxMesh::AddAllMeshes(UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 187–351

```
189 Перебор — for (ufbx_mesh* Mesh : Parser.Scene->meshes)
191   Объявляет — Convert::FMeshNameAndUid MeshNameAndUid(Parser, *Mesh);
193   Если (Cast<UInterchangeMeshNode>(NodeContainer.GetNode(MeshNameAndUid.UniqueID)))
195     Переходит к следующей итерации — continue;
198   Объявляет — UInterchangeMeshNode* MeshNode = CreateMeshNode(NodeContainer, MeshNameAndUid.Label, MeshNameAndUid.UniqueID);
200   Вызывает MeshToMeshNode.Add(Mesh, MeshNode)
202   Если (Mesh->skin_deformers.count > 0)
204     Объявляет — TArray<FString> JointNodeUniqueIDs;
205     Перебор — for (ufbx_skin_deformer* Deformer : Mesh->skin_deformers)
207       Вызывает JointNodeUniqueIDs.Reserve(JointNodeUniqueIDs.Num()+Deformer->clusters.count)
208       Перебор — for (ufbx_skin_cluster* Cluster : Deformer->clusters)
210         Если (Cluster->bone_node)
212           Объявляет — FString Uid = Parser.GetNodeUid(*Cluster->bone_node);
213           Если (!JointNodeUniqueIDs.Contains(Uid))
215             Вызывает JointNodeUniqueIDs.Add(Uid)
216             Вызывает MeshNode->SetSkeletonDependencyUid(Uid)
222     Если (!JointNodeUniqueIDs.IsEmpty())
224       Вызывает MeshNode->SetSkinnedMesh(true)
228   Объявляет — FBox MeshBoundingBox;
229   Цикл — for (int VertexIndex = 0; VertexIndex < Mesh->num_vertices; ++VertexIndex)
231     Объявляет — FVector Pos = Convert::ConvertVec3(Mesh->vertex_position.values.data[VertexIndex]);
232     Обновляет MeshBoundingBox операцией += с Pos
235   Объявляет — bool bMeshHasVertexNormal = Mesh->vertex_normal.exists;
236   Объявляет — bool bMeshHasVertexBinormal = Mesh->vertex_bitangent.exists && Mesh->vertex_tangent.exists;
237   Объявляет — bool bMeshHasVertexTangent = bMeshHasVertexBinormal;
238   Объявляет — bool bMeshHasSmoothGroup = Mesh->face_smoothing.count > 0 || Mesh->edge_smoothing.count > 0;
239   Объявляет — bool bMeshHasVertexColor = Mesh->vertex_color.exists;
240   Объявляет — int32 MeshUVCount = Mesh->uv_sets.count;
243   Вызывает MeshNode->SetCustomVertexCount(Mesh->num_vertices)
244   Вызывает MeshNode->SetCustomPolygonCount(Mesh->num_triangles)
245   Вызывает MeshNode->SetCustomBoundingBox(MeshBoundingBox)
246   Вызывает MeshNode->SetCustomHasVertexNormal(bMeshHasVertexNormal)
247   Вызывает MeshNode->SetCustomHasVertexBinormal(bMeshHasVertexBinormal)
248   Вызывает MeshNode->SetCustomHasVertexTangent(bMeshHasVertexTangent)
249   Вызывает MeshNode->SetCustomHasSmoothGroup(bMeshHasSmoothGroup)
250   Вызывает MeshNode->SetCustomHasVertexColor(bMeshHasVertexColor)
251   Вызывает MeshNode->SetCustomUVCount(MeshUVCount)
254   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Mesh->materials.count; ++MaterialIndex)
256     Объявляет — const ufbx_mesh_part& MeshPart = Mesh->material_parts[MaterialIndex];
258     Если (MeshPart.num_faces > 0)
260       Объявляет — ufbx_material* Material = Mesh->materials[MaterialIndex];
261       Вызывает MeshNode->SetSlotMaterialDependencyUid(Parser.GetMaterialSlotName(Material).ToString(), Parser.GetMaterialUid(*Material))
265   Перебор — for (ufbx_node* Instance : Mesh->instances)
267     Если (UInterchangeSceneNode** Found = Parser.ElementIdToSceneNode.Find(Instance->element_id))
269       Вызывает (*Found)->SetCustomAssetInstanceUid(MeshNameAndUid.UniqueID)
273   Объявляет — FString PayLoadKey = MeshNameAndUid.UniqueID;
275   Если (!Parser.PayloadContexts.Contains(PayLoadKey))
277     Вызывает Parser.PayloadContexts.Add(PayLoadKey, FPayloadContext(MeshNode->IsSkinnedMesh() ? FPayloadContext::SkinnedMesh : FPayloadContext::Element, Mesh->element_id))
280   Вызывает MeshNode->SetPayLoadKey(PayLoadKey, MeshNode->IsSkinnedMesh() ? EInterchangeMeshPayLoadType::SKELETAL : EInterchangeMeshPayLoadType::STATIC)
282   Перебор — for (ufbx_blend_deformer* Deformer : Mesh->blend_deformers)
284     Объявляет — const FString MorphTargetName = Parser.GetElementName(Deformer->element);
285     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Deformer->channels.count; ++ChannelIndex)
287       Объявляет — const ufbx_blend_channel* Channel = Deformer->channels[ChannelIndex];
289       Объявляет — const int32 CurrentChannelMorphTargetCount = Channel->keyframes.count;
291       Объявляет — FString ChannelName = Parser.GetElementName(Channel->element);
293       Если (ChannelName.StartsWith(MorphTargetName) && (ChannelName.Compare(MorphTargetName, ESearchCase::IgnoreCase) != 0))
295         Вызывает ChannelName.RightInline(ChannelName.Len() - (MorphTargetName.Len() + 1), EAllowShrinking::No)
298       Цикл — for (int32 ChannelMorphTargetIndex = 0; ChannelMorphTargetIndex < Channel->keyframes.count; ++ChannelMorphTargetIndex)
300         Объявляет — const ufbx_blend_keyframe& Keyframe = Channel->keyframes[ChannelMorphTargetIndex];
301         Объявляет — const ufbx_blend_shape* Shape = Keyframe.shape;
303         Объявляет — FString ShapeName = CurrentChannelMorphTargetCount > 1 ? Parser.GetElementName(Shape->element) // Maya concatenates the number of the shape to the end of its name, so instead use the name of the channel : ChannelName;
308         Если (ShapeName.IsEmpty())
310           Записывает в ShapeName значение TEXT("MorphTarget_") + FString::FromInt(ChannelIndex) + TEXT("_") + FString::FromInt(ChannelMorphTargetIndex)
313         Объявляет — Convert::FMeshNameAndUid MorphTargetNameId(Parser, *Shape);
314         Объявляет — const UInterchangeMeshNode* ExistingMorphTargetNode = Cast<const UInterchangeMeshNode>(NodeContainer.GetNode(MorphTargetNameId.UniqueID));
315         Если (ExistingMorphTargetNode)
317           Объявляет — int32 UniqueId = 1;
318           Объявляет — const FString NameClash = "_ncl_";
319           Объявляет — const FString UniqueIDBase = MorphTargetNameId.UniqueID;
320           Цикл с условием — while (ExistingMorphTargetNode)
322             Записывает в MorphTargetNameId.UniqueID значение UniqueIDBase + NameClash + FString::FromInt(UniqueId++)
323             Записывает в ExistingMorphTargetNode значение Cast<const UInterchangeMeshNode>(NodeContainer.GetNode(MorphTargetNameId.UniqueID))
327         Если (!ExistingMorphTargetNode)
329           Объявляет — UInterchangeMeshNode* MorphTargetNode = CreateMeshNode(NodeContainer, MorphTargetNameId.Label, MorphTargetNameId.UniqueID);
330           Объявляет — const bool bIsMorphTarget = true;
331           Вызывает MorphTargetNode->SetMorphTarget(bIsMorphTarget)
332           Вызывает MorphTargetNode->SetMorphTargetName(ShapeName)
335           Вызывает MeshNode->SetMorphTargetDependencyUid(MorphTargetNameId.UniqueID)
336           Объявляет — const FString MorphTargetPayLoadKey = MorphTargetNameId.UniqueID;
337           Если (!Parser.PayloadContexts.Contains(MorphTargetPayLoadKey))
339             Вызывает Parser.PayloadContexts.Add(MorphTargetPayLoadKey, FMorph{Mesh->typed_id, Shape->typed_id})
341           Вызывает MorphTargetNode->SetPayLoadKey(MorphTargetPayLoadKey, EInterchangeMeshPayLoadType::MORPHTARGET)
343         Если (!SkeletonRootPerBlendShape.Contains(Shape))
345           Вызывает SkeletonRootPerBlendShape.Add(Shape, Mesh)
```

<a id="sym-415828"></a>

## UE::Interchange::Private::FUfbxMesh::CreateMeshNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 353 · function

```
UInterchangeMeshNode * UE::Interchange::Private::FUfbxMesh::CreateMeshNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeDisplayLabel,const FString & NodeUniqueID)
```

AST · строки 353–367

```
356 Объявляет — UInterchangeMeshNode* MeshNode = NewObject<UInterchangeMeshNode>(&NodeContainer, NAME_None);
357 Если (!MeshNode)
359   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
360   Записывает в Message->InterchangeKey значение NodeUniqueID
361   Записывает в Message->Text значение LOCTEXT("NodeAllocationError", "Mesh node allocation failed when importing FBX.")
362   Возвращает nullptr
364 Вызывает NodeContainer.SetupNode(MeshNode, FString(NodeUniqueID), NodeDisplayLabel, EInterchangeNodeContainerType::TranslatedAsset)
365 Вызывает MeshNode->AddBooleanAttribute(TEXT("RenameLikeLegacyFbx"), true)
366 Возвращает MeshNode
```

<a id="sym-415829"></a>

## UE::Interchange::Private::FUfbxMesh::FetchBlendShape

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 369 · function

```
bool UE::Interchange::Private::FUfbxMesh::FetchBlendShape(FUfbxParser & Parser,FMeshDescription & MeshDescription,const ufbx_mesh & Mesh,const ufbx_blend_shape & BlendShape,const FTransform & MeshGlobalTransform)
```

AST · строки 369–410

```
371 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUfbxMesh::FetchBlendShape)
375 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
376 Вызывает Attributes.Register()
378 Вызывает MeshDescription.SuspendVertexIndexing()
380 Объявляет — int32 VertexCount = Mesh.num_vertices;
382 Объявляет — TArray<ufbx_vec3> Vertices(Mesh.vertices.data, Mesh.vertices.count);
383 Вызывает ufbx_add_blend_shape_vertex_offsets(&BlendShape, Vertices.GetData(), VertexCount, 1.0f)
385 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
386 Объявляет — int32 VertexOffset = MeshDescription.Vertices().Num();
389 Вызывает check(VertexOffset == MeshDescription.Vertices().GetArraySize())
391 Вызывает MeshDescription.ReserveNewVertices(VertexCount)
392 Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
394   Объявляет — int32 RealVertexIndex = VertexOffset + VertexIndex;
395   Объявляет — const FVector VertexPosition = Convert::ConvertVec3(Vertices[VertexIndex]);
396   Объявляет — FVertexID AddedVertexId = MeshDescription.CreateVertex();
397   Если (AddedVertexId.GetValue() != RealVertexIndex)
399     Объявляет — UInterchangeResultMeshError_Generic* Message = Parser.AddMessage<UInterchangeResultMeshError_Generic>();
400     Записывает в Message->Text значение LOCTEXT("CantCreateVertex", "Cannot create valid vertex for the mesh '{MeshName}'.")
401     Возвращает false
403   Записывает в VertexPositions[AddedVertexId] значение FVector3f(VertexPosition)
405 Вызывает MeshDescription.ResumeVertexIndexing()
407 Вызывает FStaticMeshOperations::ApplyTransform(MeshDescription, MeshGlobalTransform, true)
409 Возвращает true
```

<a id="sym-415830"></a>

## UE::Interchange::Private::UfbxMeshInernal::__anonc22a2ebf0102

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 415 · function

```
UE::Interchange::Private::UfbxMeshInernal::__anonc22a2ebf0102(FFaceCollector&)
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — []
415 Пустое тело функции.
```

<a id="sym-415831"></a>

## UE::Interchange::Private::UfbxMeshInernal::FetchMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 415 · function

```
bool UE::Interchange::Private::UfbxMeshInernal::FetchMesh(FUfbxParser & Parser,FMeshDescription & MeshDescription,ufbx_element * Element,const FTransform & MeshGlobalTransform,TFunctionRef<void (FFaceCollector & FaceCollector)> HandleMesh=[](FFaceCollector &){})
```

AST · строки 415–586

```
417 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUfbxMesh::FetchMesh)
419 Объявляет — ufbx_mesh& Mesh = *ufbx_as_mesh(Element);
421 Объявляет — int32 VertexCount = Mesh.num_vertices;
423 Объявляет — int32 UvCount = Mesh.uv_sets.count;
425 Если (UvCount > MAX_MESH_TEXTURE_COORDS_MD)
427   Объявляет — UInterchangeResultMeshWarning_TooManyUVs* Message = Parser.AddMessage<UInterchangeResultMeshWarning_TooManyUVs>();
428   Записывает в Message->ExcessUVs значение UvCount - MAX_MESH_TEXTURE_COORDS_MD
430   Записывает в UvCount значение MAX_MESH_TEXTURE_COORDS_MD
434 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
436 Объявляет — constexpr bool bKeepExistingAttribute = true;
437 Вызывает Attributes.Register(bKeepExistingAttribute)
440 Объявляет — bool bAppliedSmoothingFromData = false;
441 Ветка препроцессора — #ifdef WITH_MESH_DESCRIPTION_BUILDER
442   Объявляет — FMeshDescriptionBuilder Builder;
443   Вызывает Builder.SetMeshDescription(&MeshDescription)
444   Вызывает Builder.SuspendMeshDescriptionIndexing()
446   Вызывает Builder.EnablePolyGroups()
450   Вызывает Builder.SetNumUVLayers(FMath::Max(1, UvCount))
452   Вызывает Builder.ReserveNewVertices(VertexCount)
454   Объявляет — FFaceCollector FaceCollector(Builder, Mesh, UvCount);
456   Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
458     Объявляет — ufbx_vec3 Position = Mesh.vertex_position.values[VertexIndex];
461     Объявляет — const FVector VertexPosition = Convert::ConvertVec3(Position);
462     Объявляет — const FVertexID VertexID = Builder.AppendVertex(VertexPosition);
463     Вызывает FaceCollector.VertexMapping.Add(VertexID)
467   Объявляет — constexpr bool bMakeMeshGroupsPerMaterial = true;
469   Если (bMakeMeshGroupsPerMaterial)
472     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Mesh.material_parts.count; ++MaterialIndex)
475       Объявляет — const ufbx_mesh_part& MeshPart = Mesh.material_parts[MaterialIndex];
476       Если (MeshPart.num_faces > 0)
478         Объявляет — const ufbx_material* Material = MeshUtils::GetMeshMaterial(Mesh, MaterialIndex);
479         Объявляет — const FPolygonGroupID GroupID = Builder.AppendPolygonGroup(Parser.GetMaterialSlotName(Material));
481         Объявляет — const int32 FaceCount = MeshPart.num_faces;
482         Цикл — for (int32 FaceIndex = 0; FaceIndex < FaceCount; ++FaceIndex)
484           Объявляет — const uint32 UfbxFaceIndex = MeshPart.face_indices.data[FaceIndex];
485           Вызывает FaceCollector.AddFace(GroupID, Mesh.faces[UfbxFaceIndex], UfbxFaceIndex)
490   Иначе
492     Объявляет — FPolygonGroupID GroupID = Builder.AppendPolygonGroup();
493     Объявляет — const int32 FaceCount = Mesh.num_faces;
494     Цикл — for (int32 FaceIndex = 0; FaceIndex < FaceCount; ++FaceIndex)
496       Вызывает FaceCollector.AddFace(GroupID, Mesh.faces[FaceIndex], (uint32)FaceIndex)
500   Если (FaceCollector.NumDegenerateTriangles)
502     Записывает в Parser.AddMessage<UInterchangeResultMeshWarning_Generic>()->Text значение FText::Format(LOCTEXT("PrimitiveFoundDegenerateTriangles", "Mesh '{0}' has {1} degenerate triangles"), FText::FromString(Parser.GetMeshLabel(Mesh.element)), FaceCollector.NumDegenerateTriangles)
502     Операция — ;
506   Вызывает HandleMesh(FaceCollector)
508   Вызывает Builder.ResumeMeshDescriptionIndexing()
517   Если (Mesh.edge_smoothing.count > 0)
519     Записывает в bAppliedSmoothingFromData значение true
520     Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
522     Цикл — for (int32 EdgeIdx = 0; EdgeIdx < (int32)Mesh.edge_smoothing.count; ++EdgeIdx)
524       Объявляет — const ufbx_edge& Edge = Mesh.edges[EdgeIdx];
525       Объявляет — const FVertexID VertexA = FaceCollector.VertexMapping[Mesh.vertex_position.indices[Edge.a]];
526       Объявляет — const FVertexID VertexB = FaceCollector.VertexMapping[Mesh.vertex_position.indices[Edge.b]];
527       Объявляет — FEdgeID EdgeID = MeshDescription.GetVertexPairEdge(VertexA, VertexB);
528       Если (EdgeID == INDEX_NONE)
530         Записывает в EdgeID значение MeshDescription.CreateEdge(VertexA, VertexB)
533       Записывает в EdgeHardnesses[EdgeID] значение !Mesh.edge_smoothing.data[EdgeIdx]
536   Иначе
536     Если (Mesh.face_smoothing_groups.count > 0)
542       Объявляет — bool bSkinnedAllZero = (Mesh.skin_deformers.count > 0);
543       Если (bSkinnedAllZero)
545         Перебор — for (uint32 FaceSmoothingMask: Mesh.face_smoothing_groups)
547           Если (FaceSmoothingMask)
549             Записывает в bSkinnedAllZero значение false
550             Выходит из ближайшего цикла или switch — break;
555       Если (!bSkinnedAllZero)
557         Записывает в bAppliedSmoothingFromData значение true
558         Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
561         Перебор — for (const FEdgeID EdgeID : MeshDescription.Edges().GetElementIDs())
563           Объявляет — TArray<FPolygonID, TInlineAllocator<2>> ConnectedPolygons;
564           Вызывает MeshDescription.GetEdgeConnectedPolygons(EdgeID, ConnectedPolygons)
566           Объявляет — uint32 GroupA = 0;
567           Объявляет — uint32 GroupB = 0;
568           Если (ConnectedPolygons.Num() > 1)
570             Записывает в GroupA значение Mesh.face_smoothing_groups.data[FaceCollector.PolygonToFaceIndex[ConnectedPolygons[0].GetValue()]]
571             Записывает в GroupB значение Mesh.face_smoothing_groups.data[FaceCollector.PolygonToFaceIndex[ConnectedPolygons[1].GetValue()]]
573           Записывает в EdgeHardnesses[EdgeID] значение (GroupA & GroupB) == 0
579 Если (!bAppliedSmoothingFromData)
581   Вызывает FStaticMeshOperations::DetermineEdgeHardnessesFromVertexInstanceNormals(MeshDescription)
584 Вызывает FStaticMeshOperations::ApplyTransform(MeshDescription, MeshGlobalTransform, true)
585 Возвращает true
```

<a id="sym-415832"></a>

## UE::Interchange::Private::FUfbxMesh::FetchMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 589 · function

```
bool UE::Interchange::Private::FUfbxMesh::FetchMesh(FUfbxParser & Parser,FMeshDescription & MeshDescription,ufbx_element * Element,const FTransform & MeshGlobalTransform)
```

Возвращает результат UfbxMeshInernal::FetchMesh с аргументами Parser, MeshDescription, Element, MeshGlobalTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–592

```
591 Возвращает UfbxMeshInernal::FetchMesh(Parser, MeshDescription, Element, MeshGlobalTransform)
```

<a id="sym-415833"></a>

## UE::Interchange::Private::FUfbxMesh::FetchSkinnedMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 594 · function

```
bool UE::Interchange::Private::FUfbxMesh::FetchSkinnedMesh(FUfbxParser & Parser,FMeshDescription & MeshDescription,ufbx_element * Element,const FTransform & MeshGlobalTransform,TArray<FString> & OutJointUniqueNames)
```

AST · строки 594–656

```
597 Объявляет — auto HandleMesh = [&Parser, &MeshDescription, &OutJointUniqueNames, Element](FFaceCollector& FaceCollector) { TRACE_CPUPROFILER_EVENT_SCOPE(Interchange_ImportSkin); FSkeletalMeshAttributes SkeletalMeshAttributes(MeshDescription); SkeletalMeshAttributes.Register(true); using namespace UE::AnimationCore; TMap<FVertexID, TArray<FBoneWeight>> RawBoneWeights; //Add the influence data in the skeletalmesh description FSkinWeightsVertexAttributesRef VertexSkinWeights = SkeletalMeshAttributes.GetVertexSkinWeights(); const ufbx_mesh& Mesh = *ufbx_as_mesh(Element); const ufbx_skin_deformer& Skin = *Mesh.skin_deformers[0]; const int32 ClusterCount = Skin.clusters.count; TArray<const ufbx_node*> SortedJoints; SortedJoints.Reserve(ClusterCount); OutJointUniqueNames.Reserve(ClusterCount); for (int32 VertexIndex = 0; VertexIndex < Skin.vertices.count; ++VertexIndex) { const ufbx_skin_vertex& SkinVertex = Skin.vertices[VertexIndex]; const FVertexID VertexID = FaceCollector.VertexMapping[VertexIndex]; // #ufbx_todo: reuse array TArray<FBoneWeight> BoneWeights; for (uint32 WeightIndex = 0; WeightIndex < SkinVertex.num_weights; ++WeightIndex) { const ufbx_skin_weight SkinWeight = Skin.weights[SkinVertex.weight_begin+WeightIndex]; const ufbx_node* BoneNode = Skin.clusters[SkinWeight.cluster_index]->bone_node; double Weight = SkinWeight.weight; int32 BoneIndex = -1; if (BoneNode && !SortedJoints.Find(BoneNode, BoneIndex)) { BoneIndex = SortedJoints.Add(BoneNode); FString JointNodeUniqueID = Parser.GetBoneNodeName(*BoneNode); OutJointUniqueNames.Add(JointNodeUniqueID); } BoneWeights.Add(FBoneWeight(BoneIndex, (float)Weight)); } VertexSkinWeights.Set(VertexID, BoneWeights); } };
649 Если (!UfbxMeshInernal::FetchMesh(Parser, MeshDescription, Element, MeshGlobalTransform, HandleMesh))
651   Возвращает false
655 Возвращает true
```

<a id="sym-415834"></a>

## UE::Interchange::Private::FUfbxMesh::FetchSkinnedMesh::__anonc22a2ebf0202

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.cpp, строка 598 · function

```
UE::Interchange::Private::FUfbxMesh::FetchSkinnedMesh::__anonc22a2ebf0202(FFaceCollector& FaceCollector)
```

Лямбда AST · строки 598–647

```
597 Захват лямбды — [&Parser, &MeshDescription, &OutJointUniqueNames, Element]
600 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Interchange_ImportSkin)
601 Объявляет — FSkeletalMeshAttributes SkeletalMeshAttributes(MeshDescription);
602 Вызывает SkeletalMeshAttributes.Register(true)
604 Объявляет — using namespace UE::AnimationCore;
605 Объявляет — TMap<FVertexID, TArray<FBoneWeight>> RawBoneWeights;
608 Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = SkeletalMeshAttributes.GetVertexSkinWeights();
610 Объявляет — const ufbx_mesh& Mesh = *ufbx_as_mesh(Element);
612 Объявляет — const ufbx_skin_deformer& Skin = *Mesh.skin_deformers[0];
614 Объявляет — const int32 ClusterCount = Skin.clusters.count;
615 Объявляет — TArray<const ufbx_node*> SortedJoints;
616 Вызывает SortedJoints.Reserve(ClusterCount)
617 Вызывает OutJointUniqueNames.Reserve(ClusterCount)
619 Цикл — for (int32 VertexIndex = 0; VertexIndex < Skin.vertices.count; ++VertexIndex)
621   Объявляет — const ufbx_skin_vertex& SkinVertex = Skin.vertices[VertexIndex];
622   Объявляет — const FVertexID VertexID = FaceCollector.VertexMapping[VertexIndex];
625   Объявляет — TArray<FBoneWeight> BoneWeights;
627   Цикл — for (uint32 WeightIndex = 0; WeightIndex < SkinVertex.num_weights; ++WeightIndex)
629     Объявляет — const ufbx_skin_weight SkinWeight = Skin.weights[SkinVertex.weight_begin+WeightIndex];
631     Объявляет — const ufbx_node* BoneNode = Skin.clusters[SkinWeight.cluster_index]->bone_node;
632     Объявляет — double Weight = SkinWeight.weight;
634     Объявляет — int32 BoneIndex = -1;
635     Если (BoneNode && !SortedJoints.Find(BoneNode, BoneIndex))
637       Записывает в BoneIndex значение SortedJoints.Add(BoneNode)
638       Объявляет — FString JointNodeUniqueID = Parser.GetBoneNodeName(*BoneNode);
639       Вызывает OutJointUniqueNames.Add(JointNodeUniqueID)
642     Вызывает BoneWeights.Add(FBoneWeight(BoneIndex, (float)Weight))
645   Вызывает VertexSkinWeights.Set(VertexID, BoneWeights)
```

<a id="sym-415835"></a>

## UE::Interchange::Private::FUfbxMesh::FUfbxMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.h, строка 24 · function

```
UE::Interchange::Private::FUfbxMesh::FUfbxMesh(FUfbxParser & InParser)
```

AST · строки 24–26

```
25 Инициализирует — : Parser(InParser)
26 Пустое тело функции.
```

<a id="sym-415836"></a>

## UE::Interchange::Private::FUfbxMesh::AddAllMeshes

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.h, строка 28 · prototype

```
void UE::Interchange::Private::FUfbxMesh::AddAllMeshes(UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415827)

<a id="sym-415837"></a>

## UE::Interchange::Private::FUfbxMesh::FetchMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.h, строка 30 · prototype

```
bool UE::Interchange::Private::FUfbxMesh::FetchMesh(FUfbxParser & Parser,FMeshDescription & MeshDescription,ufbx_element * Element,const FTransform & MeshGlobalTransform)
```

[Разбор связанной реализации](symbols-0416.md#sym-415832)

<a id="sym-415838"></a>

## UE::Interchange::Private::FUfbxMesh::FetchSkinnedMesh

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.h, строка 31 · prototype

```
bool UE::Interchange::Private::FUfbxMesh::FetchSkinnedMesh(FUfbxParser & Parser,FMeshDescription & MeshDescription,ufbx_element * Element,const FTransform & MeshGlobalTransform,TArray<FString> & OutJointUniqueNames)
```

[Разбор связанной реализации](symbols-0416.md#sym-415833)

<a id="sym-415839"></a>

## UE::Interchange::Private::FUfbxMesh::FetchBlendShape

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.h, строка 32 · prototype

```
bool UE::Interchange::Private::FUfbxMesh::FetchBlendShape(FUfbxParser & Parser,FMeshDescription & MeshDescription,const ufbx_mesh & Mesh,const ufbx_blend_shape & BlendShape,const FTransform & MeshGlobalTransform)
```

[Разбор связанной реализации](symbols-0416.md#sym-415829)

<a id="sym-415840"></a>

## UE::Interchange::Private::FUfbxMesh::GetBlendShapes

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.h, строка 34 · function

```
const TMap<const ufbx_blend_shape *,const ufbx_mesh * > & UE::Interchange::Private::FUfbxMesh::GetBlendShapes() const
```

Границы Ctags · строки 34–37

```
36 Возвращает SkeletonRootPerBlendShape
```

<a id="sym-415841"></a>

## UE::Interchange::Private::FUfbxMesh::CreateMeshNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxMesh.h, строка 42 · prototype

```
UInterchangeMeshNode * UE::Interchange::Private::FUfbxMesh::CreateMeshNode(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeDisplayLabel,const FString & NodeUniqueID)
```

[Разбор связанной реализации](symbols-0416.md#sym-415828)

<a id="sym-415842"></a>

## UE::Interchange::Private::FUfbxParser::FUfbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 39 · function

```
UE::Interchange::Private::FUfbxParser::FUfbxParser(TWeakObjectPtr<UInterchangeResultsContainer> InResultsContainer)
```

AST · строки 39–67

```
40 Инициализирует — : ResultsContainer(InResultsContainer) , ElementNames(*this) , NodeNames(*this) , BoneNames(*this) , MeshNames(*this) , CameraNames(*this) , LightNames(*this) , MaterialNames(*this)
49 Записывает в NodeNames.DefaultName значение TEXT("Node")
50 Записывает в NodeNames.bUseNCL значение false
51 Записывает в NodeNames.bUseNodeRules значение true
53 Записывает в BoneNames.DefaultName значение TEXT("Node")
54 Записывает в BoneNames.bUseNCL значение false
55 Записывает в BoneNames.bIsJoint значение true
57 Записывает в MeshNames.DefaultName значение TEXT("Mesh")
59 Записывает в CameraNames.DefaultName значение TEXT("Camera")
60 Записывает в CameraNames.bUseNCL значение false
62 Записывает в LightNames.DefaultName значение TEXT("Light")
63 Записывает в LightNames.bUseNCL значение false
65 Записывает в MaterialNames.DefaultName значение TEXT("Material")
```

<a id="sym-415843"></a>

## UE::Interchange::Private::FUfbxParser::~FUfbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 69 · function

```
UE::Interchange::Private::FUfbxParser::~FUfbxParser()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Reset()
```

<a id="sym-415844"></a>

## UE::Interchange::Private::FUfbxParser::SetResultContainer

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 74 · function

```
void UE::Interchange::Private::FUfbxParser::SetResultContainer(UInterchangeResultsContainer * Result)
```

Выполняет присваивание ResultsContainer из Result. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в ResultsContainer значение Result
```

<a id="sym-415845"></a>

## UE::Interchange::Private::FUfbxParser::LoadFbxFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 79 · function

```
bool UE::Interchange::Private::FUfbxParser::LoadFbxFile(const FString & Filename,UInterchangeBaseNodeContainer & NodeContainer)
```

AST с фрагментами · строки 79–213

```
81 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUfbxParser::FillContainerWithFbxScene)
83 Записывает в SourceFilename значение Filename
85 Объявляет — ufbx_load_opts LoadOpts = { 0 };
86 Записывает в LoadOpts.evaluate_skinning значение false
87 Записывает в LoadOpts.load_external_files значение true
89 Записывает в LoadOpts.use_root_transform значение false
106 Записывает в LoadOpts.space_conversion значение UFBX_SPACE_CONVERSION_ADJUST_TRANSFORMS
109 Если (bForceFrontXAxis)
112   Записывает в LoadOpts.target_axes значение ufbx_coordinate_axes{ UFBX_COORDINATE_AXIS_NEGATIVE_Y, UFBX_COORDINATE_AXIS_POSITIVE_Z, UFBX_COORDINATE_AXIS_POSITIVE_X, }
116 Иначе
118   Записывает в LoadOpts.target_axes значение ufbx_axes_left_handed_z_up
120 Записывает в LoadOpts.handedness_conversion_axis значение UFBX_MIRROR_AXIS_Y
122 Записывает в LoadOpts.target_unit_meters значение 0.01
123 Записывает в LoadOpts.reverse_winding значение true
125 Записывает в LoadOpts.target_camera_axes.front значение UFBX_COORDINATE_AXIS_NEGATIVE_X
126 Записывает в LoadOpts.target_camera_axes.up значение UFBX_COORDINATE_AXIS_POSITIVE_Z
127 Записывает в LoadOpts.target_camera_axes.right значение UFBX_COORDINATE_AXIS_NEGATIVE_Y
129 Записывает в LoadOpts.target_light_axes.front значение UFBX_COORDINATE_AXIS_NEGATIVE_X
130 Записывает в LoadOpts.target_light_axes.up значение UFBX_COORDINATE_AXIS_NEGATIVE_Z
131 Записывает в LoadOpts.target_light_axes.right значение UFBX_COORDINATE_AXIS_POSITIVE_Y
133 Объявляет — ufbx_error Error;
134 Записывает в Scene значение ufbx_load_file(TCHAR_TO_UTF8(*Filename), &LoadOpts, &Error)
136 Если (!Scene)
138   Объявляет — FFormatNamedArguments FilenameText { { TEXT("Filename"), FText::FromString(Filename) } };
142   Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
143   Записывает в Message->Text значение FText::Format(LOCTEXT("CannotOpenFBXFile", "Cannot open FBX file '{Filename}'."), FilenameText)
144   Возвращает false
148 Объявляет — UInterchangeSourceNode* SourceNode = UInterchangeSourceNode::FindOrCreateUniqueInstance(&NodeContainer);
150 Вызывает SourceNode->SetCustomSourceFrameRateNumerator(Scene->settings.frames_per_second)
151 Вызывает SourceNode->SetCustomSourceFrameRateDenominator(1.0)
154 Вызывает SourceNode->SetExtraInformation(TEXT("File Version"), Convert::ToUnrealString(Scene->metadata.original_application.version))
155 Вызывает SourceNode->SetExtraInformation(TEXT("File Creator"), Convert::ToUnrealString(Scene->metadata.creator))
158 Вызывает SourceNode->SetExtraInformation(TEXT("File Units"), FString::Printf(TEXT("UniteMeters: %.3f"), Scene->settings.original_unit_meters))
160 Объявляет — FString AxisDirection;
163 Объявляет — int32 Negative = Scene->settings.original_axis_up % 2;
164 Выбор ветви — switch (Scene->settings.original_axis_up / 2)
166   Ветка UFBX_COORDINATE_AXIS_POSITIVE_X
167     Обновляет AxisDirection операцией += с TEXT("X")
168     Выходит из ближайшего цикла или switch — break;
169   Ветка UFBX_COORDINATE_AXIS_POSITIVE_Y
170     Обновляет AxisDirection операцией += с TEXT("Y")
171     Выходит из ближайшего цикла или switch — break;
172   Ветка UFBX_COORDINATE_AXIS_POSITIVE_Z
173     Обновляет AxisDirection операцией += с TEXT("Z")
174     Выходит из ближайшего цикла или switch — break;
175   Ветка UFBX_COORDINATE_AXIS_UNKNOWN
176     Выходит из ближайшего цикла или switch — break;
177   Ветка default
177     Операция — ;
180 Обновляет AxisDirection операцией += с Negative ? TEXT("-DOWN") : TEXT("-UP")
182 Вызывает SourceNode->SetExtraInformation(TEXT("File Axis Direction"), AxisDirection)
183 Вызывает SourceNode->SetExtraInformation(TEXT("File Frame Rate"), FString::Printf(TEXT("%.2f"), Scene->settings.frames_per_second))
186 Объявляет — FString ApplicationVendor = Convert::ToUnrealString(Scene->metadata.latest_application.vendor);
187 Если (!ApplicationVendor.IsEmpty())
189   Вызывает SourceNode->SetExtraInformation(FSourceNodeExtraInfoStaticData::GetApplicationVendorExtraInfoKey(), ApplicationVendor)
191 Объявляет — FString ApplicationName = Convert::ToUnrealString(Scene->metadata.latest_application.name);
192 Если (!ApplicationName.IsEmpty())
194   Вызывает SourceNode->SetExtraInformation(FSourceNodeExtraInfoStaticData::GetApplicationNameExtraInfoKey(), ApplicationName)
196 Объявляет — FString ApplicationVersion = Convert::ToUnrealString(Scene->metadata.latest_application.version);
197 Если (!ApplicationVersion.IsEmpty())
199   Вызывает SourceNode->SetExtraInformation(FSourceNodeExtraInfoStaticData::GetApplicationVersionExtraInfoKey(), ApplicationVersion)
205 Вызывает SourceNode->SetCustomAlignSkeletalMeshInScene(true)
208 Вызывает SourceNode->SetCustomAllowSceneRootAsJoint(false)
212 Возвращает true
```

<a id="sym-415846"></a>

## UE::Interchange::Private::FUfbxParser::FillContainerWithFbxScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 215 · function

```
void UE::Interchange::Private::FUfbxParser::FillContainerWithFbxScene(UInterchangeBaseNodeContainer & NodeContainer)
```

AST с фрагментами · строки 215–233

```
217 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUfbxParser::FillContainerWithFbxScene)
219 Объявляет — FUfbxScene SceneConverter(*this);
220 Вызывает SceneConverter.InitHierarchy(NodeContainer)
223 Объявляет — FUfbxMaterial UfbxMaterial(*this);
224 Вызывает UfbxMaterial.AddMaterials(NodeContainer)
225 Вызывает UfbxMaterial.AddAllTextures(NodeContainer)
227 Объявляет — FUfbxMesh Meshes(*this);
229 Вызывает Meshes.AddAllMeshes(NodeContainer)
231 Вызывает SceneConverter.ProcessNodes(NodeContainer)
232 Вызывает FUfbxAnimation::AddAnimation(*this, SceneConverter, Meshes, NodeContainer)
```

<a id="sym-415847"></a>

## UE::Interchange::Private::FUfbxParser::FetchPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 235 · function

```
bool UE::Interchange::Private::FUfbxParser::FetchPayloadData(const FString & PayloadKey,const FString & PayloadFilepath)
```

AST · строки 235–317

```
239 Объявляет — const FPayloadContext* PayloadContextFound = PayloadContexts.Find(PayloadKey);
240 Если (!PayloadContextFound)
242   Возвращает false
245 Объявляет — const FPayloadContext& PayloadContext = *PayloadContextFound;
246 Выбор ветви — switch (PayloadContext.Kind)
248   Ветка FPayloadContext::AnimationMorph
250     Объявляет — FMorphAnimationPayloadContext& Animation = const_cast<FMorphAnimationPayloadContext&>(PayloadContexts.GetMorphAnimation(PayloadContext));
252     Объявляет — TArray<FInterchangeCurve> InterchangeCurves;
253     Если (FUfbxAnimation::FetchMorphTargetAnimation(*this, Animation, InterchangeCurves))
255       Объявляет — TArray64<uint8> Buffer;
256       Объявляет — FMemoryWriter64 Ar(Buffer);
257       Операция — Ar << InterchangeCurves
258       Операция — Ar << Animation.InbetweenCurveNames
259       Операция — Ar << Animation.InbetweenFullWeights
260       Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
261       Возвращает true
264     Выходит из ближайшего цикла или switch — break;
265   Ветка FPayloadContext::AnimationRigid
267     Объявляет — const FRigidAnimationPayloadContext& Animation = PayloadContexts.GetRigidAnimation(PayloadContext);
269     Объявляет — TArray<FInterchangeCurve> InterchangeCurves;
271     Если (FUfbxAnimation::FetchRigidAnimation(*this, Animation, InterchangeCurves))
273       Объявляет — TArray64<uint8> Buffer;
274       Объявляет — FMemoryWriter64 Ar(Buffer);
275       Операция — Ar << InterchangeCurves
276       Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
277       Возвращает true
280     Выходит из ближайшего цикла или switch — break;
281   Ветка FPayloadContext::AnimationProperty
283     Объявляет — const FPropertyAnimationPayloadContext& Animation = PayloadContexts.GetPropertyAnimation(PayloadContext);
285     Если (Animation.bIsStepAnimation)
287       Объявляет — TArray<FInterchangeStepCurve> InterchangeStepCurves;
289       Если (FUfbxAnimation::FetchPropertyAnimationStepCurves(*this, Animation, InterchangeStepCurves))
291         Объявляет — TArray64<uint8> Buffer;
292         Объявляет — FMemoryWriter64 Ar(Buffer);
293         Операция — Ar << InterchangeStepCurves
294         Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
295         Возвращает true
298     Иначе
300       Объявляет — TArray<FInterchangeCurve> InterchangeCurves;
302       Если (FUfbxAnimation::FetchPropertyAnimationCurves(*this, Animation, InterchangeCurves))
304         Объявляет — TArray64<uint8> Buffer;
305         Объявляет — FMemoryWriter64 Ar(Buffer);
306         Операция — Ar << InterchangeCurves
307         Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
308         Возвращает true
313     Выходит из ближайшего цикла или switch — break;
316 Возвращает false
```

<a id="sym-415848"></a>

## UE::Interchange::Private::FUfbxParser::FetchMeshPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 319 · function

```
bool UE::Interchange::Private::FUfbxParser::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,const FString & PayloadFilepath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 319–322

```
321 Возвращает false
```

<a id="sym-415849"></a>

## UE::Interchange::Private::FUfbxParser::Reset

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 324 · function

```
void UE::Interchange::Private::FUfbxParser::Reset()
```

AST · строки 324–342

```
326 Вызывает NodeToUid.Reset()
328 Вызывает ElementNames.Reset()
329 Вызывает NodeNames.Reset()
330 Вызывает BoneNames.Reset()
331 Вызывает MeshNames.Reset()
332 Вызывает CameraNames.Reset()
333 Вызывает LightNames.Reset()
334 Вызывает MaterialNames.Reset()
336 Вызывает ElementIdToSceneNode.Reset()
338 Вызывает PayloadContexts.Reset()
340 Вызывает ufbx_free_scene(Scene)
341 Записывает в Scene значение nullptr
```

<a id="sym-415850"></a>

## UE::Interchange::Private::FUfbxParser::GetElementNameRaw

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 344 · function

```
FString UE::Interchange::Private::FUfbxParser::GetElementNameRaw(const ufbx_element & Element) const
```

Возвращает результат Convert::ToUnrealString с аргументами Element.name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает Convert::ToUnrealString(Element.name)
```

<a id="sym-415851"></a>

## UE::Interchange::Private::FUfbxParser::GetElementName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 349 · function

```
FString UE::Interchange::Private::FUfbxParser::GetElementName(const ufbx_element & Element) const
```

AST · строки 349–355

```
351 Возвращает ElementNames.GetOrMake(Element, [&] { return GetElementNameRaw(Element); })
```

<a id="sym-415852"></a>

## UE::Interchange::Private::FUfbxParser::GetElementName::__anon135461ff0102

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 352 · function

```
UE::Interchange::Private::FUfbxParser::GetElementName::__anon135461ff0102
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — [&]
353 Возвращает GetElementNameRaw(Element)
```

<a id="sym-415853"></a>

## UE::Interchange::Private::FUfbxParser::GetNodeName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 357 · function

```
FString UE::Interchange::Private::FUfbxParser::GetNodeName(const ufbx_node & Node) const
```

Возвращает результат NodeNames.GetSafe с аргументами Node.element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает NodeNames.GetSafe(Node.element)
```

<a id="sym-415854"></a>

## UE::Interchange::Private::FUfbxParser::GetNodeUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 362 · function

```
FString UE::Interchange::Private::FUfbxParser::GetNodeUid(const ufbx_node & Node) const
```

AST · строки 362–389

```
364 Если (const FString* Found = NodeToUid.Find(&Node))
366   Возвращает *Found
369 Объявляет — FString NodeUid = GetNodeName(Node);
373 Вызывает UE::Interchange::SanitizeName(NodeUid)
378 Если (Node.parent)
380   Объявляет — const FString* ParentNodeUid = NodeToUid.Find(Node.parent);
381   Если (ensureMsgf(ParentNodeUid, TEXT("Expected to have child node Uid generated after parent was processed first")))
383     Записывает в NodeUid значение *ParentNodeUid + TEXT(".") + NodeUid
387 Вызывает NodeToUid.Add(&Node, NodeUid)
388 Возвращает NodeUid
```

<a id="sym-415855"></a>

## UE::Interchange::Private::FUfbxParser::GetNodeLabel

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 391 · function

```
FString UE::Interchange::Private::FUfbxParser::GetNodeLabel(const ufbx_node & Node) const
```

AST · строки 391–397

```
393 Объявляет — FString Label(GetNodeName(Node));
394 Вызывает NodeNames.ManageNamespace(Label)
395 Вызывает UE::Interchange::SanitizeName(Label)
396 Возвращает Label
```

<a id="sym-415856"></a>

## UE::Interchange::Private::FUfbxParser::GetBoneNodeName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 399 · function

```
FString UE::Interchange::Private::FUfbxParser::GetBoneNodeName(const ufbx_node & Node) const
```

AST · строки 399–405

```
401 Возвращает BoneNames.GetOrMake(Node.element, [&]() { return GetElementNameRaw(Node.element); })
```

<a id="sym-415857"></a>

## UE::Interchange::Private::FUfbxParser::GetBoneNodeName::__anon135461ff0202

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 402 · function

```
UE::Interchange::Private::FUfbxParser::GetBoneNodeName::__anon135461ff0202()
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [&]
403 Возвращает GetElementNameRaw(Node.element)
```

<a id="sym-415858"></a>

## UE::Interchange::Private::FUfbxParser::GetMeshUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 407 · function

```
FString UE::Interchange::Private::FUfbxParser::GetMeshUid(const ufbx_element & Mesh) const
```

AST · строки 407–411

```
409 Возвращает MeshNames.GetOrMake(Mesh, [&]() { return GetElementNameRaw(Mesh); })
```

<a id="sym-415859"></a>

## UE::Interchange::Private::FUfbxParser::GetMeshUid::__anon135461ff0302

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 410 · function

```
UE::Interchange::Private::FUfbxParser::GetMeshUid::__anon135461ff0302()
```

Лямбда AST · строки 410–410

```
409 Захват лямбды — [&]
410 Возвращает GetElementNameRaw(Mesh)
```

<a id="sym-415860"></a>

## UE::Interchange::Private::FUfbxParser::GetMeshLabel

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 413 · function

```
FString UE::Interchange::Private::FUfbxParser::GetMeshLabel(const ufbx_element & Mesh) const
```

Возвращает результат GetMeshUid с аргументами Mesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает GetMeshUid(Mesh)
```

<a id="sym-415861"></a>

## UE::Interchange::Private::FUfbxParser::GetMaterialName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 418 · function

```
FString UE::Interchange::Private::FUfbxParser::GetMaterialName(const ufbx_material & Material) const
```

AST · строки 418–424

```
420 Возвращает MaterialNames.GetOrMake(Material.element, [&] { return GetElementNameRaw(Material.element); })
```

<a id="sym-415862"></a>

## UE::Interchange::Private::FUfbxParser::GetMaterialName::__anon135461ff0402

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 421 · function

```
UE::Interchange::Private::FUfbxParser::GetMaterialName::__anon135461ff0402
```

Лямбда AST · строки 421–423

```
420 Захват лямбды — [&]
422 Возвращает GetElementNameRaw(Material.element)
```

<a id="sym-415863"></a>

## UE::Interchange::Private::FUfbxParser::GetMaterialUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 426 · function

```
FString UE::Interchange::Private::FUfbxParser::GetMaterialUid(const ufbx_material & Material) const
```

AST · строки 426–429

```
428 Возвращает TEXT("\\Material\\") + GetMaterialName(Material)
```

<a id="sym-415864"></a>

## UE::Interchange::Private::FUfbxParser::GetMaterialLabel

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 431 · function

```
FString UE::Interchange::Private::FUfbxParser::GetMaterialLabel(const ufbx_material & Material) const
```

Возвращает результат GetMaterialName с аргументами Material. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает GetMaterialName(Material)
```

<a id="sym-415865"></a>

## UE::Interchange::Private::FUfbxParser::GetCameraName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 436 · function

```
FString UE::Interchange::Private::FUfbxParser::GetCameraName(const ufbx_camera & Camera) const
```

AST · строки 436–449

```
438 Возвращает CameraNames.GetOrMake(Camera.element, [&] { FString CameraName = GetElementNameRaw(Camera.element); if (CameraName.IsEmpty()) { FString DefaultNamePrefix(UInterchangePhysicalCameraNode::StaticAssetTypeName()); CameraName = DefaultNamePrefix + TEXT("_") + FString::FromInt(Camera.typed_id); } return CameraName; })
```

<a id="sym-415866"></a>

## UE::Interchange::Private::FUfbxParser::GetCameraName::__anon135461ff0502

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 439 · function

```
UE::Interchange::Private::FUfbxParser::GetCameraName::__anon135461ff0502
```

Лямбда AST · строки 439–448

```
438 Захват лямбды — [&]
440 Объявляет — FString CameraName = GetElementNameRaw(Camera.element);
442 Если (CameraName.IsEmpty())
444   Объявляет — FString DefaultNamePrefix(UInterchangePhysicalCameraNode::StaticAssetTypeName());
445   Записывает в CameraName значение DefaultNamePrefix + TEXT("_") + FString::FromInt(Camera.typed_id)
447 Возвращает CameraName
```

<a id="sym-415867"></a>

## UE::Interchange::Private::FUfbxParser::GetLightName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 451 · function

```
FString UE::Interchange::Private::FUfbxParser::GetLightName(const ufbx_light & Light) const
```

AST · строки 451–464

```
453 Возвращает LightNames.GetOrMake(Light.element, [&] { FString LightName = GetElementNameRaw(Light.element); if (LightName.IsEmpty()) { FString DefaultNamePrefix(UInterchangeBaseLightNode::StaticAssetTypeName()); LightName = DefaultNamePrefix + TEXT("_") + FString::FromInt(Light.typed_id); } return LightName; })
```

<a id="sym-415868"></a>

## UE::Interchange::Private::FUfbxParser::GetLightName::__anon135461ff0602

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 454 · function

```
UE::Interchange::Private::FUfbxParser::GetLightName::__anon135461ff0602
```

Лямбда AST · строки 454–463

```
453 Захват лямбды — [&]
455 Объявляет — FString LightName = GetElementNameRaw(Light.element);
457 Если (LightName.IsEmpty())
459   Объявляет — FString DefaultNamePrefix(UInterchangeBaseLightNode::StaticAssetTypeName());
460   Записывает в LightName значение DefaultNamePrefix + TEXT("_") + FString::FromInt(Light.typed_id)
462 Возвращает LightName
```

<a id="sym-415869"></a>

## UE::Interchange::Private::FUfbxParser::ConvertProperty

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 466 · function

```
void UE::Interchange::Private::FUfbxParser::ConvertProperty(const ufbx_prop & Prop,UInterchangeBaseNode * SceneNode,const TOptional<FString> & PayloadKey)
```

AST · строки 466–543

```
468 Если (Prop.flags & UFBX_PROP_FLAG_USER_DEFINED)
470   Объявляет — FString PropertyName = Convert::ToUnrealString(Prop.name);
472   Выбор ветви — switch (Prop.type)
474     Ветка UFBX_PROP_UNKNOWN
475       Выходит из ближайшего цикла или switch — break;
476     Ветка UFBX_PROP_BOOLEAN
478       Объявляет — const bool PropertyValue = Prop.value_int != 0;
479       Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(SceneNode, PropertyName, PropertyValue, PayloadKey)
481       Выходит из ближайшего цикла или switch — break;
482     Ветка UFBX_PROP_INTEGER
484       Объявляет — const int32 PropertyValue = Prop.value_int;
485       Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(SceneNode, PropertyName, PropertyValue, PayloadKey)
487       Выходит из ближайшего цикла или switch — break;
488     Ветка UFBX_PROP_NUMBER
490       Объявляет — const float PropertyValue = Prop.value_real;
491       Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(SceneNode, PropertyName, PropertyValue, PayloadKey)
493       Выходит из ближайшего цикла или switch — break;
494     Ветка UFBX_PROP_VECTOR
496       Объявляет — const FVector4d PropertyValue = Convert::ConvertVec4(Prop.value_vec4);
497       Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(SceneNode, PropertyName, PropertyValue, PayloadKey)
499       Выходит из ближайшего цикла или switch — break;
500     Ветка UFBX_PROP_COLOR
502       Объявляет — const FVector PropertyValue = FVector(Convert::ConvertColor(Prop.value_vec4));
503       Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(SceneNode, PropertyName, PropertyValue, PayloadKey)
505       Выходит из ближайшего цикла или switch — break;
506     Ветка UFBX_PROP_COLOR_WITH_ALPHA
508       Объявляет — const FLinearColor PropertyValue = Convert::ConvertColor(Prop.value_vec4);
509       Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(SceneNode, PropertyName, PropertyValue, PayloadKey)
511       Выходит из ближайшего цикла или switch — break;
512     Ветка UFBX_PROP_STRING
514       Объявляет — const FString PropertyValue = Convert::ToUnrealString(Prop.value_str);
515       Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(SceneNode, PropertyName, PropertyValue, PayloadKey)
517       Выходит из ближайшего цикла или switch — break;
518     Ветка UFBX_PROP_DATE_TIME
520       Объявляет — const FDateTime PropertyValue(Prop.value_int);
521       Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(SceneNode, PropertyName, PropertyValue, PayloadKey)
523       Выходит из ближайшего цикла или switch — break;
525     Ветка UFBX_PROP_TRANSLATION
526       Выходит из ближайшего цикла или switch — break;
527     Ветка UFBX_PROP_ROTATION
528       Выходит из ближайшего цикла или switch — break;
529     Ветка UFBX_PROP_SCALING
530       Выходит из ближайшего цикла или switch — break;
531     Ветка UFBX_PROP_DISTANCE
532       Выходит из ближайшего цикла или switch — break;
533     Ветка UFBX_PROP_COMPOUND
534       Выходит из ближайшего цикла или switch — break;
535     Ветка UFBX_PROP_BLOB
536       Выходит из ближайшего цикла или switch — break;
537     Ветка UFBX_PROP_REFERENCE
538       Выходит из ближайшего цикла или switch — break;
539     Ветка UFBX_PROP_TYPE_FORCE_32BIT
540       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-415870"></a>

## UE::Interchange::Private::FUfbxParser::FetchMeshPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 546 · function

```
bool UE::Interchange::Private::FUfbxParser::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

AST · строки 546–608

```
548 Объявляет — FMeshDescription& MeshDescription = OutMeshPayloadData.MeshDescription;
550 Если (FPayloadContext* Found = PayloadContexts.Find(PayloadKey))
552   Выбор ветви — switch (Found->Kind)
554     Ветка FPayloadContext::Element
556       Объявляет — ufbx_element* Element = Scene->elements[Found->Index];
558       Объявляет — constexpr bool bDebugSpecificElement = false;
560       Если (bDebugSpecificElement)
562         Объявляет — uint32_t SpecificElement = 2096;
563         Если (Element->element_id != SpecificElement)
565           Возвращает false
569       Если (Element->type == UFBX_ELEMENT_MESH)
571         Возвращает FUfbxMesh::FetchMesh(*this, MeshDescription, Element, MeshGlobalTransform)
573       Иначе
575         Вызывает ensure(false)
578       Выходит из ближайшего цикла или switch — break;
579     Ветка FPayloadContext::SkinnedMesh
581       Объявляет — ufbx_element* Element = Scene->elements[Found->Index];
583       Возвращает FUfbxMesh::FetchSkinnedMesh(*this, MeshDescription, Element, MeshGlobalTransform, OutMeshPayloadData.JointNames)
585     Ветка FPayloadContext::Morph
587       Если (const FMorph* MorphPayload = PayloadContexts.GetMorph(Found))
589         Возвращает FUfbxMesh::FetchBlendShape(*this, MeshDescription, *Scene->meshes[MorphPayload->MeshElement], *Scene->blend_shapes[MorphPayload->BlendShapeElement], MeshGlobalTransform)
595       Выходит из ближайшего цикла или switch — break;
596     Ветка default
596       Операция — ;
599 Иначе
601   Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
602   Записывает в Message->Text значение LOCTEXT("CannotRetrievePayload", "Cannot retrieve payload; payload key doesn't have any context.")
606 Вызывает MeshDescription.Empty()
607 Возвращает false
```

<a id="sym-415871"></a>

## UE::Interchange::Private::FUfbxParser::FetchTexturePayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 610 · function

```
bool UE::Interchange::Private::FUfbxParser::FetchTexturePayload(const FString & PayloadKey,TOptional<TArray64<uint8>> & OutTexturePayloadData)
```

AST · строки 610–640

```
612 Если (FPayloadContext* Found = PayloadContexts.Find(PayloadKey))
614   Если (!ensure(Found->Kind == FPayloadContext::Element))
616     Возвращает false
619   Объявляет — ufbx_element* Element = Scene->elements[Found->Index];
621   Если (Element->type == UFBX_ELEMENT_TEXTURE)
623     Объявляет — const ufbx_texture* Texture = ufbx_as_texture(Element);
624     Если (!ensure(Texture))
626       Возвращает false
628     Если (Texture->content.data && (Texture->content.size > 0))
630       Записывает в OutTexturePayloadData значение TArray64<uint8>(static_cast<const uint8*>(Texture->content.data), Texture->content.size)
631       Возвращает true
633     Возвращает false
636   Записывает в AddMessage<UInterchangeResultError_Generic>()->Text значение LOCTEXT("CannotRetrieveTexturePayloadNonTextureKey", "Cannot retrieve payload; FUfbxParser::FetchTexturePayload was called with non-texture payload key.")
639 Возвращает false
```

<a id="sym-415872"></a>

## UE::Interchange::Private::FUfbxParser::DoesTextureHaveAlpha

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 644 · function

```
bool UE::Interchange::Private::FUfbxParser::DoesTextureHaveAlpha(const FString & TextureFilename,const ufbx_texture & Texture)
```

AST · строки 644–683

```
646 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
648 Объявляет — TArray64<uint8> ImageData;
649 Объявляет — TConstArrayView64<uint8> ImageDataView;
651 Если (Texture.content.data && (Texture.content.size > 0))
654   Записывает в ImageDataView значение TConstArrayView64<uint8>(static_cast<const uint8*>(Texture.content.data), Texture.content.size)
656 Иначе
656   Если (FFileHelper::LoadFileToArray(ImageData, *TextureFilename))
658     Записывает в ImageDataView значение ImageData
660   Иначе
662     Возвращает false
665 Выбор ветви — switch (ImageWrapperModule.DetectImageFormat(ImageDataView.GetData(), ImageDataView.Num()))
667   Ветка EImageFormat::Invalid
669   Ветка EImageFormat::JPEG
670   Ветка EImageFormat::GrayscaleJPEG
671   Ветка EImageFormat::UEJPEG
672   Ветка EImageFormat::GrayscaleUEJPEG
673     Возвращает false
674 Операция — ;
676 Объявляет — FImage LoadedImage;
677 Если (ImageWrapperModule.DecompressImage(ImageDataView.GetData(), ImageDataView.Num(), LoadedImage))
679   Возвращает FImageCore::DetectAlphaChannel(LoadedImage)
682 Возвращает false
```

<a id="sym-415873"></a>

## UE::Interchange::Private::FUfbxParser::FetchAnimationBakeTransformPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.cpp, строка 685 · function

```
bool UE::Interchange::Private::FUfbxParser::FetchAnimationBakeTransformPayload(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries,const FString & ResultFolder,FCriticalSection * ResultPayloadsCriticalSection,TAtomic<int64> & UniqueIdCounter,TMap<FString,FString> & ResultPayloads)
```

AST · строки 685–729

```
691 Перебор — for (const FAnimationPayloadQuery& PayloadQuery : PayloadQueries)
693   Объявляет — FPayloadContext* PayloadContext = PayloadContexts.Find(PayloadQuery.PayloadKey.UniqueId);
694   Если (ensure(PayloadContext && (PayloadContext->Kind == FPayloadContext::AnimationSkinned)))
696     Объявляет — const FSkeletalAnimationPayloadContext& SkeletalAnimationPayloadContext = PayloadContexts.GetAnimation(*PayloadContext);
697     Объявляет — FAnimationPayloadData PayloadData = FAnimationPayloadData(SkeletalAnimationPayloadContext.NodeUid, PayloadQuery.PayloadKey);
698     Вызывает FUfbxAnimation::FetchSkinnedAnimation(Scene, PayloadQuery, SkeletalAnimationPayloadContext, PayloadData)
700     Объявляет — FString QueryHashString = PayloadQuery.GetHashString();
703     Объявляет — FString PayloadFilepathCopy;
705     Объявляет — FScopeLock Lock(ResultPayloadsCriticalSection);
706     Если (ResultPayloads.Contains(QueryHashString))
708       Переходит к следующей итерации — continue;
711     Объявляет — FString& PayloadFilepath = ResultPayloads.FindOrAdd(QueryHashString);
713     Записывает в PayloadFilepath значение ResultFolder + TEXT("/") + QueryHashString + FString::FromInt(UniqueIdCounter.IncrementExchange()) + TEXT(".payload")
716     Записывает в PayloadFilepathCopy значение PayloadFilepath
719     Объявляет — FString PayloadFilepath = PayloadFilepathCopy;
721     Объявляет — TArray64<uint8> Buffer;
722     Объявляет — FMemoryWriter64 Ar(Buffer);
723     Вызывает PayloadData.SerializeBaked(Ar)
724     Вызывает FFileHelper::SaveArrayToFile(Buffer, *PayloadFilepath)
728 Возвращает false
```

<a id="sym-415874"></a>

## UE::Interchange::Private::FPayloadContext::FPayloadContext

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 34 · prototype

```
UE::Interchange::Private::FPayloadContext::FPayloadContext()
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-415875"></a>

## UE::Interchange::Private::FPayloadContext::FPayloadContext

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 35 · function

```
UE::Interchange::Private::FPayloadContext::FPayloadContext(const EKind InKind,const uint32 InIndex)
```

AST · строки 35–39

```
36 Инициализирует — : Kind(InKind) , Index(InIndex)
38 Пустое тело функции.
```

<a id="sym-415876"></a>

## UE::Interchange::Private::FUfbxParser::FUfbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 89 · prototype

```
UE::Interchange::Private::FUfbxParser::FUfbxParser(TWeakObjectPtr<UInterchangeResultsContainer> InResultsContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415842)

<a id="sym-415877"></a>

## UE::Interchange::Private::FUfbxParser::GetName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 92 · function

```
const TCHAR * UE::Interchange::Private::FUfbxParser::GetName()
```

Возвращает результат TEXT с аргументами "uFBX". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает TEXT("uFBX")
```

<a id="sym-415878"></a>

## UE::Interchange::Private::FUfbxParser::IsThreadSafe

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 94 · function

```
bool UE::Interchange::Private::FUfbxParser::IsThreadSafe()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-415879"></a>

## UE::Interchange::Private::FUfbxParser::SetResultContainer

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 96 · prototype

```
void UE::Interchange::Private::FUfbxParser::SetResultContainer(UInterchangeResultsContainer * Result)
```

[Разбор связанной реализации](symbols-0416.md#sym-415844)

<a id="sym-415880"></a>

## UE::Interchange::Private::FUfbxParser::SetConvertSettings

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 98 · function

```
void UE::Interchange::Private::FUfbxParser::SetConvertSettings(const bool InbConvertScene,const bool InbForceFrontXAxis,const bool InbConvertSceneUnit,const bool InbKeepFbxNamespace,const bool InbConsiderClusterBeforePoseForMeshBindPose)
```

AST · строки 98–103

```
100 Записывает в bForceFrontXAxis значение InbForceFrontXAxis
101 Записывает в bKeepFbxNamespace значение InbKeepFbxNamespace
102 Записывает в bConsiderClusterBeforePoseForMeshBindPose значение InbConsiderClusterBeforePoseForMeshBindPose
```

<a id="sym-415881"></a>

## UE::Interchange::Private::FUfbxParser::LoadFbxFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 105 · prototype

```
bool UE::Interchange::Private::FUfbxParser::LoadFbxFile(const FString & Filename,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415845)

<a id="sym-415882"></a>

## UE::Interchange::Private::FUfbxParser::FillContainerWithFbxScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 108 · prototype

```
void UE::Interchange::Private::FUfbxParser::FillContainerWithFbxScene(UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415846)

Комментарий исходника

```
Extract the fbx data from the sdk into our node container
```

<a id="sym-415883"></a>

## UE::Interchange::Private::FUfbxParser::FetchPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 111 · prototype

```
bool UE::Interchange::Private::FUfbxParser::FetchPayloadData(const FString & PayloadKey,const FString & PayloadFilepath)
```

[Разбор связанной реализации](symbols-0416.md#sym-415847)

Комментарий исходника

```
Extract the fbx data from the sdk into our node container
```

<a id="sym-415884"></a>

## UE::Interchange::Private::FUfbxParser::FetchMeshPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 114 · prototype

```
bool UE::Interchange::Private::FUfbxParser::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,const FString & PayloadFilepath)
```

[Разбор связанной реализации](symbols-0416.md#sym-415848)

Комментарий исходника

```
Extract the fbx mesh data from the sdk into our node container
```

<a id="sym-415885"></a>

## UE::Interchange::Private::FUfbxParser::FetchMeshPayloadData

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 116 · prototype

```
bool UE::Interchange::Private::FUfbxParser::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

[Разбор связанной реализации](symbols-0416.md#sym-415870)

<a id="sym-415886"></a>

## UE::Interchange::Private::FUfbxParser::FetchTexturePayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 117 · prototype

```
bool UE::Interchange::Private::FUfbxParser::FetchTexturePayload(const FString & PayloadKey,TOptional<TArray64<uint8>> & OutTexturePayloadData)
```

[Разбор связанной реализации](symbols-0416.md#sym-415871)

<a id="sym-415887"></a>

## UE::Interchange::Private::FUfbxParser::FetchAnimationBakeTransformPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 123 · prototype

```
bool UE::Interchange::Private::FUfbxParser::FetchAnimationBakeTransformPayload(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries,const FString & ResultFolder,FCriticalSection * ResultPayloadsCriticalSection,TAtomic<int64> & UniqueIdCounter,TMap<FString,FString> & ResultPayloads)
```

[Разбор связанной реализации](symbols-0416.md#sym-415873)

Комментарий исходника

```
Extract the fbx data from the sdk into our node container
@Param PayloadQueries - Will be grouped based on their TimeDescription Hashes (so that we acquire the same timings in one iteration, avoiding cache rebuilds)
```

<a id="sym-415888"></a>

## UE::Interchange::Private::FUfbxParser::Reset

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 125 · prototype

```
void UE::Interchange::Private::FUfbxParser::Reset()
```

[Разбор связанной реализации](symbols-0416.md#sym-415849)

<a id="sym-415889"></a>

## UE::Interchange::Private::FUfbxParser::AddMessage

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 135 · function

```
T * UE::Interchange::Private::FUfbxParser::AddMessage() const
```

AST · строки 135–141

```
137 Вызывает check(ResultsContainer.IsValid())
138 Объявляет — T* Item = ResultsContainer->Add<T>();
139 Записывает в Item->SourceAssetName значение SourceFilename
140 Возвращает Item
```

<a id="sym-415890"></a>

## UE::Interchange::Private::FUfbxParser::AddMessage

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 144 · function

```
void UE::Interchange::Private::FUfbxParser::AddMessage(UInterchangeResult * Item) const
```

AST · строки 144–149

```
146 Вызывает check(ResultsContainer.IsValid())
147 Вызывает ResultsContainer->Add(Item)
148 Записывает в Item->SourceAssetName значение SourceFilename
```

<a id="sym-415891"></a>

## UE::Interchange::Private::FUfbxParser::GetElementNameRaw

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 157 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetElementNameRaw(const ufbx_element & Element) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415850)

Комментарий исходника

```
Get sanitized element name, not unique
@param Element 
@param bIsJoint 
@return
```

<a id="sym-415892"></a>

## UE::Interchange::Private::FUfbxParser::GetElementName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 165 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetElementName(const ufbx_element & Element) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415851)

Комментарий исходника

```
Returns name build for element making sure it's unique for each element
- name based on sanitized name of the element so it can be used in any place when sanitized string is needed
@param Element *
@return
```

<a id="sym-415893"></a>

## UE::Interchange::Private::FUfbxParser::GetNodeName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 172 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetNodeName(const ufbx_node & Node) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415853)

Комментарий исходника

```
Get/Make "Name" of the node, unique(taking into account sanitized form) bu tnot sanitized(to keep namespace which contains colon), used to base Uid on, and set as a label(except bone nodes - they have different label, see @ref GetBoneNodeName)
@param Node 
@return
```

<a id="sym-415894"></a>

## UE::Interchange::Private::FUfbxParser::GetNodeLabel

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 173 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetNodeLabel(const ufbx_node & Node) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415855)

<a id="sym-415895"></a>

## UE::Interchange::Private::FUfbxParser::GetNodeUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 174 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetNodeUid(const ufbx_node & Node) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415854)

<a id="sym-415896"></a>

## UE::Interchange::Private::FUfbxParser::GetBoneNodeName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 178 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetBoneNodeName(const ufbx_node & Node) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415856)

Комментарий исходника

```
Set name for the joint node, same name to be passed to UE::Interchange::FMeshPayloadData::JointNames when fetching the skinned mesh payload
sanitized to replace underscore with dash
```

<a id="sym-415897"></a>

## UE::Interchange::Private::FUfbxParser::GetMeshUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 180 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetMeshUid(const ufbx_element & Node) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415858)

<a id="sym-415898"></a>

## UE::Interchange::Private::FUfbxParser::GetMeshLabel

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 181 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetMeshLabel(const ufbx_element & Mesh) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415860)

<a id="sym-415899"></a>

## UE::Interchange::Private::FUfbxParser::GetMaterialName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 183 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetMaterialName(const ufbx_material & Material) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415861)

<a id="sym-415900"></a>

## UE::Interchange::Private::FUfbxParser::GetMaterialUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 184 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetMaterialUid(const ufbx_material & Material) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415863)

<a id="sym-415901"></a>

## UE::Interchange::Private::FUfbxParser::GetMaterialLabel

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 185 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetMaterialLabel(const ufbx_material & Material) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415864)

<a id="sym-415902"></a>

## UE::Interchange::Private::FUfbxParser::GetMaterialSlotName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 187 · function

```
FName UE::Interchange::Private::FUfbxParser::GetMaterialSlotName(const ufbx_material * Material) const
```

AST · строки 187–190

```
189 Возвращает Material ? FName(*GetMaterialName(*Material)) : NAME_None
```

<a id="sym-415903"></a>

## UE::Interchange::Private::FUfbxParser::GetCameraName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 192 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetCameraName(const ufbx_camera & Camera) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415865)

<a id="sym-415904"></a>

## UE::Interchange::Private::FUfbxParser::GetLightName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 193 · prototype

```
FString UE::Interchange::Private::FUfbxParser::GetLightName(const ufbx_light & Light) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415867)

<a id="sym-415905"></a>

## UE::Interchange::Private::FUfbxParser::DoesTextureHaveAlpha

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 195 · prototype

```
bool UE::Interchange::Private::FUfbxParser::DoesTextureHaveAlpha(const FString & TextureFilename,const ufbx_texture & Texture)
```

[Разбор связанной реализации](symbols-0416.md#sym-415872)

<a id="sym-415906"></a>

## UE::Interchange::Private::FUfbxParser::ConvertProperty

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 197 · prototype

```
void UE::Interchange::Private::FUfbxParser::ConvertProperty(const ufbx_prop & Prop,UInterchangeBaseNode * SceneNode,const TOptional<FString> & PayloadKey=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0416.md#sym-415869)

<a id="sym-415907"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::Reset

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 203 · function

```
void UE::Interchange::Private::FUfbxParser::FPayloadContexts::Reset()
```

AST · строки 203–213

```
205 Вызывает PayloadContexts.Reset()
207 Вызывает MorphPayloads.Reset()
209 Вызывает SkeletalAnimations.Reset()
210 Вызывает MorphAnimations.Reset()
211 Вызывает RigidAnimations.Reset()
212 Вызывает PropertyAnimations.Reset()
```

<a id="sym-415908"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 215 · function

```
void UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add(const FString & PayloadKey,const FPayloadContext & Payload)
```

Передаёт управление PayloadContexts.Add с аргументами PayloadKey, Payload. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает PayloadContexts.Add(PayloadKey, Payload)
```

<a id="sym-415909"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 220 · function

```
void UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add(const FString & MorphTargetPayLoadKey,const FMorph & Morph)
```

AST · строки 220–224

```
222 Объявляет — int32 MorphId = MorphPayloads.Add(Morph);
223 Вызывает PayloadContexts.Add(MorphTargetPayLoadKey, FPayloadContext(FPayloadContext::Morph, MorphId))
```

<a id="sym-415910"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 226 · function

```
void UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add(const FString & PayloadKey,const FSkeletalAnimationPayloadContext & Payload)
```

AST · строки 226–230

```
228 Объявляет — int32 PayloadId = SkeletalAnimations.Add(Payload);
229 Вызывает PayloadContexts.Add(PayloadKey, FPayloadContext(FPayloadContext::AnimationSkinned, PayloadId))
```

<a id="sym-415911"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 232 · function

```
void UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add(const FString & PayloadKey,const FMorphAnimationPayloadContext & Payload)
```

AST · строки 232–236

```
234 Объявляет — int32 PayloadId = MorphAnimations.Add(Payload);
235 Вызывает PayloadContexts.Add(PayloadKey, FPayloadContext(FPayloadContext::AnimationMorph, PayloadId))
```

<a id="sym-415912"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 238 · function

```
void UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add(const FString & PayloadKey,const FRigidAnimationPayloadContext & Payload)
```

AST · строки 238–242

```
240 Объявляет — int32 PayloadId = RigidAnimations.Add(Payload);
241 Вызывает PayloadContexts.Add(PayloadKey, FPayloadContext(FPayloadContext::AnimationRigid, PayloadId))
```

<a id="sym-415913"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 244 · function

```
void UE::Interchange::Private::FUfbxParser::FPayloadContexts::Add(const FString & PayloadKey,const FPropertyAnimationPayloadContext & Payload)
```

AST · строки 244–248

```
246 Объявляет — int32 PayloadId = PropertyAnimations.Add(Payload);
247 Вызывает PayloadContexts.Add(PayloadKey, FPayloadContext(FPayloadContext::AnimationProperty, PayloadId))
```

<a id="sym-415914"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::Contains

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 250 · function

```
bool UE::Interchange::Private::FUfbxParser::FPayloadContexts::Contains(const FString & PayloadKey)
```

Возвращает результат PayloadContexts.Contains с аргументами PayloadKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает PayloadContexts.Contains(PayloadKey)
```

<a id="sym-415915"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::Find

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 255 · function

```
FPayloadContext * UE::Interchange::Private::FUfbxParser::FPayloadContexts::Find(const FString & PayloadKey)
```

Возвращает результат PayloadContexts.Find с аргументами PayloadKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает PayloadContexts.Find(PayloadKey)
```

<a id="sym-415916"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::GetMorph

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 260 · function

```
FMorph * UE::Interchange::Private::FUfbxParser::FPayloadContexts::GetMorph(const FPayloadContext * PayloadPtr)
```

AST · строки 260–268

```
262 Если (!ensure(PayloadPtr && PayloadPtr->Kind==FPayloadContext::Morph))
264   Возвращает nullptr
267 Возвращает &MorphPayloads[PayloadPtr->Index]
```

<a id="sym-415917"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::GetAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 270 · function

```
const FSkeletalAnimationPayloadContext & UE::Interchange::Private::FUfbxParser::FPayloadContexts::GetAnimation(const FPayloadContext & Payload)
```

Возвращает результат индексирования SkeletalAnimations значением Payload.Index. Проверка допустимости индекса внутри оператора [] зависит от типа SkeletalAnimations.

Границы Ctags · строки 270–273

```
272 Возвращает SkeletalAnimations[Payload.Index]
```

<a id="sym-415918"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::GetMorphAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 275 · function

```
const FMorphAnimationPayloadContext & UE::Interchange::Private::FUfbxParser::FPayloadContexts::GetMorphAnimation(const FPayloadContext & Payload)
```

Возвращает результат индексирования MorphAnimations значением Payload.Index. Проверка допустимости индекса внутри оператора [] зависит от типа MorphAnimations.

Границы Ctags · строки 275–278

```
277 Возвращает MorphAnimations[Payload.Index]
```

<a id="sym-415919"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::GetRigidAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 280 · function

```
const FRigidAnimationPayloadContext & UE::Interchange::Private::FUfbxParser::FPayloadContexts::GetRigidAnimation(const FPayloadContext & Payload)
```

Возвращает результат индексирования RigidAnimations значением Payload.Index. Проверка допустимости индекса внутри оператора [] зависит от типа RigidAnimations.

Границы Ctags · строки 280–283

```
282 Возвращает RigidAnimations[Payload.Index]
```

<a id="sym-415920"></a>

## UE::Interchange::Private::FUfbxParser::FPayloadContexts::GetPropertyAnimation

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 285 · function

```
const FPropertyAnimationPayloadContext & UE::Interchange::Private::FUfbxParser::FPayloadContexts::GetPropertyAnimation(const FPayloadContext & Payload)
```

Возвращает результат индексирования PropertyAnimations значением Payload.Index. Проверка допустимости индекса внутри оператора [] зависит от типа PropertyAnimations.

Границы Ctags · строки 285–288

```
287 Возвращает PropertyAnimations[Payload.Index]
```

<a id="sym-415921"></a>

## UE::Interchange::Private::FUfbxParser::FUniqueNames::FUniqueNames

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 308 · function

```
UE::Interchange::Private::FUfbxParser::FUniqueNames::FUniqueNames(const FUfbxParser & InParser)
```

AST · строки 308–314

```
309 Инициализирует — : Parser(InParser) , bUseNCL(true) , bUseNodeRules(false) , bIsJoint(false)
313 Пустое тело функции.
```

<a id="sym-415922"></a>

## UE::Interchange::Private::FUfbxParser::FUniqueNames::MakeUniqueName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 324 · function

```
FString UE::Interchange::Private::FUfbxParser::FUniqueNames::MakeUniqueName(const ufbx_element & Element,const FString & BaseName) const
```

AST · строки 324–376

```
327 Объявляет — bool bOverrideUseNCL = BaseName.IsEmpty();
330 Объявляет — const FString FixedBaseName = [&] { FString Result = BaseName.IsEmpty() ? DefaultName : BaseName; if (!bUseNodeRules) { ManageNamespace(Result); } return Result; }();
342 Объявляет — FString Name = FixedBaseName;
343 Объявляет — FString SanitizedName = Name;
344 Вызывает UE::Interchange::SanitizeName(SanitizedName, bIsJoint)
346 Объявляет — const FString SanitizedNameInitial = SanitizedName;
348 Если (!bUseNodeRules)
350   Записывает в Name значение SanitizedName
353 Цикл — for (int32 Count = 0;;++Count)
355   Если (!NamesUsed.Contains(SanitizedName))
357     Выходит из ближайшего цикла или switch — break;
360   Объявляет — FString Suffix = (bUseNCL || bOverrideUseNCL ? TEXT("_ncl_") : TEXT("")) + FString::FromInt(Count+1);
361   Записывает в SanitizedName значение SanitizedNameInitial + Suffix
363   Если (bUseNodeRules)
365     Записывает в Name значение FixedBaseName + Suffix
367   Иначе
369     Записывает в Name значение SanitizedName
372 Вызывает NamesUsed.Add(SanitizedName)
374 Вызывает ElementToName.Add(&Element, Name)
375 Возвращает Name
```

<a id="sym-415923"></a>

## UE::Interchange::Private::FUfbxParser::FUniqueNames::MakeUniqueName::__anon5196ff640102

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 331 · function

```
UE::Interchange::Private::FUfbxParser::FUniqueNames::MakeUniqueName::__anon5196ff640102
```

Лямбда AST · строки 331–339

```
330 Захват лямбды — [&]
332 Объявляет — FString Result = BaseName.IsEmpty() ? DefaultName : BaseName;
334 Если (!bUseNodeRules)
336   Вызывает ManageNamespace(Result)
338 Возвращает Result
```

<a id="sym-415924"></a>

## UE::Interchange::Private::FUfbxParser::FUniqueNames::ManageNamespace

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 378 · function

```
void UE::Interchange::Private::FUfbxParser::FUniqueNames::ManageNamespace(FString & ObjectName) const
```

AST · строки 378–397

```
380 Если (Parser.bKeepFbxNamespace)
382   Если (ObjectName.Contains(TEXT(":")))
384     Вызывает ObjectName.ReplaceInline(TEXT(":"), TEXT("_"))
387 Иначе
390   Объявляет — int32 LastNamespaceTokenIndex = INDEX_NONE;
391   Если (ObjectName.FindLastChar(TEXT(':'), LastNamespaceTokenIndex))
394     Вызывает ObjectName.RightChopInline(LastNamespaceTokenIndex + 1, EAllowShrinking::Yes)
```

<a id="sym-415925"></a>

## UE::Interchange::Private::FUfbxParser::FUniqueNames::FindName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 399 · function

```
const FString * UE::Interchange::Private::FUfbxParser::FUniqueNames::FindName(const ufbx_element & Element) const
```

Возвращает результат ElementToName.Find с аргументами &Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает ElementToName.Find(&Element)
```

<a id="sym-415926"></a>

## UE::Interchange::Private::FUfbxParser::FUniqueNames::GetOrMake

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 404 · function

```
FString UE::Interchange::Private::FUfbxParser::FUniqueNames::GetOrMake(const ufbx_element & Element,const TFunctionRef<FString ()> & GetBaseName) const
```

AST · строки 404–411

```
406 Если (const FString* Found = ElementToName.Find(&Element))
408   Возвращает *Found
410 Возвращает MakeUniqueName(Element, GetBaseName())
```

<a id="sym-415927"></a>

## UE::Interchange::Private::FUfbxParser::FUniqueNames::GetSafe

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 413 · function

```
FString UE::Interchange::Private::FUfbxParser::FUniqueNames::GetSafe(const ufbx_element & Element) const
```

AST · строки 413–422

```
415 Если (const FString* Found = FindName(Element))
417   Возвращает *Found
420 Вызывает ensure(false)
421 Возвращает TEXT("<not found>")
```

<a id="sym-415928"></a>

## UE::Interchange::Private::FUfbxParser::FUniqueNames::Reset

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxParser.h, строка 424 · function

```
void UE::Interchange::Private::FUfbxParser::FUniqueNames::Reset()
```

AST · строки 424–428

```
426 Вызывает NamesUsed.Reset()
427 Вызывает ElementToName.Reset()
```

<a id="sym-415929"></a>

## UE::Interchange::Private::SceneUtils::CreateTrackNodeUid

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 27 · function

```
FString UE::Interchange::Private::SceneUtils::CreateTrackNodeUid(const FString & JointUid,const int32 AnimationIndex)
```

AST · строки 27–31

```
29 Объявляет — FString TrackNodeUid = TEXT("\\SkeletalAnimation\\") + JointUid + TEXT("\\") + FString::FromInt(AnimationIndex);
30 Возвращает TrackNodeUid
```

<a id="sym-415930"></a>

## UE::Interchange::Private::SceneUtils::CreateTransformNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 34 · function

```
T * UE::Interchange::Private::SceneUtils::CreateTransformNode(FUfbxParser & Parser,UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeDisplayLabel,const FString & NodeUID,const FTransform & LocalTransform,const FString & ParentNodeUID)
```

AST · строки 34–50

```
36 Операция — static_assert(TIsDerivedFrom<T, UInterchangeSceneNode>::IsDerived, "T must derive from UInterchangeSceneNode");
38 Объявляет — T* TransformNode = NewObject<T>(&NodeContainer, NAME_None);
39 Если (!ensure(TransformNode))
41   Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
42   Записывает в Message->Text значение LOCTEXT("TransformNodeAllocationError", "Unable to allocate a node when importing FBX.")
43   Возвращает nullptr
45 Вызывает NodeContainer.SetupNode(TransformNode, NodeUID, NodeDisplayLabel, EInterchangeNodeContainerType::TranslatedScene, ParentNodeUID)
46 Вызывает TransformNode->SetCustomLocalTransform(&NodeContainer, LocalTransform)
49 Возвращает TransformNode
```

<a id="sym-415931"></a>

## UE::Interchange::Private::SceneUtils::FindSkeletonRoot

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 55 · function

```
const ufbx_node * UE::Interchange::Private::SceneUtils::FindSkeletonRoot(const FUfbxParser & Parser,const ufbx_node * Bone)
```

AST · строки 55–96

```
57 Цикл с условием — while (Bone && Bone->parent)
59   Объявляет — ufbx_node* ParentNode = Bone->parent;
61   Объявляет — bool bIsBlenderArmatureBone = false;
62   Объявляет — ufbx_scene& Scene = *Parser.Scene;
63   Если (Scene.metadata.exporter == UFBX_EXPORTER_BLENDER_ASCII || Scene.metadata.exporter == UFBX_EXPORTER_BLENDER_BINARY)
69     Объявляет — const FString ParentName = Parser.GetElementNameRaw(ParentNode->element);
71     Объявляет — const ufbx_node* GrandFather = ParentNode->parent;
73     Записывает в bIsBlenderArmatureBone значение (GrandFather == nullptr || GrandFather == Scene.root_node) && (ParentName.Compare(TEXT("armature"), ESearchCase::IgnoreCase) == 0)
76   Объявляет — const bool bIgnoreBlenderArmatureBone = ParentNode->children.count > 1;
78   Если (ParentNode->parent && ((ParentNode->attrib_type == UFBX_ELEMENT_EMPTY && (!bIsBlenderArmatureBone||bIgnoreBlenderArmatureBone)) || ParentNode->attrib_type == UFBX_ELEMENT_MESH || ParentNode->attrib_type == UFBX_ELEMENT_BONE) && ParentNode != Scene.root_node)
84     Если (ParentNode->mesh && ParentNode->mesh->skin_deformers.count > 0)
86       Выходит из ближайшего цикла или switch — break;
88     Записывает в Bone значение ParentNode
90   Иначе
92     Выходит из ближайшего цикла или switch — break;
95 Возвращает Bone
```

<a id="sym-415932"></a>

## UE::Interchange::Private::SceneUtils::IsPropTypeSupported

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 98 · function

```
bool UE::Interchange::Private::SceneUtils::IsPropTypeSupported(const ufbx_prop_type & PropType)
```

AST · строки 98–124

```
101 Выбор ветви — switch (PropType)
103   Ветка UFBX_PROP_BOOLEAN
104   Ветка UFBX_PROP_INTEGER
105   Ветка UFBX_PROP_NUMBER
106   Ветка UFBX_PROP_VECTOR
107   Ветка UFBX_PROP_COLOR
108   Ветка UFBX_PROP_COLOR_WITH_ALPHA
109   Ветка UFBX_PROP_STRING
110   Ветка UFBX_PROP_DATE_TIME
111     Возвращает true
113   Ветка UFBX_PROP_TRANSLATION
114   Ветка UFBX_PROP_ROTATION
115   Ветка UFBX_PROP_SCALING
116   Ветка UFBX_PROP_DISTANCE
117   Ветка UFBX_PROP_COMPOUND
118   Ветка UFBX_PROP_BLOB
119   Ветка UFBX_PROP_REFERENCE
120   Ветка UFBX_PROP_TYPE_FORCE_32BIT
121   Ветка default
121     Операция — ;
123 Возвращает false
```

<a id="sym-415933"></a>

## UE::Interchange::Private::SceneUtils::EvaluateNodeTransformGlobal

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 126 · function

```
FMatrix UE::Interchange::Private::SceneUtils::EvaluateNodeTransformGlobal(const FUfbxParser & Parser,const ufbx_node & Node,const double Time=0)
```

AST · строки 126–137

```
128 Объявляет — FMatrix LocalTransform = Convert::ConvertTransform(ufbx_evaluate_transform(Parser.Scene->anim, &Node, Time)).ToMatrixWithScale();
130 Если (Node.parent)
132   Объявляет — FMatrix ParentTransform = EvaluateNodeTransformGlobal(Parser, *Node.parent, Time);
133   Возвращает LocalTransform * ParentTransform
136 Возвращает LocalTransform
```

<a id="sym-415934"></a>

## UE::Interchange::Private::FUfbxScene::GetBindPoseMatrix

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 140 · function

```
FMatrix UE::Interchange::Private::FUfbxScene::GetBindPoseMatrix(const ufbx_node & InNode)
```

AST · строки 140–147

```
142 Если (const FMatrix* Found = BindPose.Find(&InNode))
144   Возвращает *Found
146 Возвращает Convert::ConvertMatrix(InNode.node_to_world)
```

<a id="sym-415935"></a>

## UE::Interchange::Private::FUfbxScene::IsInSkeleton

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 149 · function

```
bool UE::Interchange::Private::FUfbxScene::IsInSkeleton(const ufbx_node & Node)
```

AST · строки 149–165

```
151 Если (CommonJointRootNodes.IsEmpty())
153   Возвращает false
156 Цикл — for (const ufbx_node* Parent = &Node; Parent; Parent = Parent->parent)
158   Если (CommonJointRootNodes.Contains(Parent))
160     Возвращает true
163 Возвращает false
```

<a id="sym-415936"></a>

## UE::Interchange::Private::FUfbxScene::InitHierarchyRecursively

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 167 · function

```
void UE::Interchange::Private::FUfbxScene::InitHierarchyRecursively(TArray<UnrealNodeInfo> & OutNodeInfos,const ufbx_node & Node,const FString & ParentUid)
```

AST · строки 167–185

```
169 Объявляет — FString Label(Parser.GetNodeLabel(Node));
170 Объявляет — FString UniqueID(Parser.GetNodeUid(Node));
172 Вызывает OutNodeInfos.Emplace(&Node, Label, UniqueID, ParentUid)
174 Если (Node.attrib_type == UFBX_ELEMENT_LOD_GROUP)
178   Завершает вызов без значения
181 Перебор — for (ufbx_node* Child : Node.children)
183   Вызывает InitHierarchyRecursively(OutNodeInfos, *Child, UniqueID)
```

<a id="sym-415937"></a>

## UE::Interchange::Private::FUfbxScene::ParseMeshLODs

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 187 · function

```
void UE::Interchange::Private::FUfbxScene::ParseMeshLODs(UInterchangeMeshLODContainerNode & LODContainerNode,const ufbx_node & Node,int32 LODIndex,const FMatrix & InvTransformMatrix)
```

AST · строки 187–214

```
195 Если (Node.mesh)
197   Объявляет — FString MeshUniqueID = Parser.GetMeshUid(Node.mesh->element);
199   Объявляет — FTransform RelativeTransform = FTransform(Convert::ConvertMatrix(Node.node_to_world) * InvTransformMatrix);
201   Объявляет — const FTransform GeometryTransform = Convert::ConvertTransform(Node.geometry_transform);
203   Объявляет — FTransform CombinedTransform = GeometryTransform * RelativeTransform;
204   Вызывает LODContainerNode.AddMeshForLODIndex(LODIndex, MeshUniqueID, CombinedTransform)
207 Перебор — for (ufbx_node* Child : Node.children)
209   Если (Child)
211     Вызывает ParseMeshLODs(LODContainerNode, *Child, LODIndex, InvTransformMatrix)
```

<a id="sym-415938"></a>

## UE::Interchange::Private::FUfbxScene::ProcessNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 216 · function

```
void UE::Interchange::Private::FUfbxScene::ProcessNode(UInterchangeBaseNodeContainer & NodeContainer,const ufbx_node & InNode)
```

AST · строки 216–637

```
218 Объявляет — UInterchangeSceneNode* SceneNode;
220 Объявляет — UInterchangeSceneNode** SceneNodeFound = Parser.ElementIdToSceneNode.Find(InNode.element_id);
221 Если (!SceneNodeFound)
223   Завершает вызов без значения
226 Записывает в SceneNode значение *SceneNodeFound
228 Если (!ensure(IsValid(SceneNode)))
230   Завершает вызов без значения
234 Объявляет — const bool bIsRootNode = &InNode == Parser.Scene->root_node;
235 Если (bIsRootNode)
237   Вызывает SceneNode->SetCustomIsSceneRoot(true)
240 Вызывает SceneNode->SetCustomActorVisibility(InNode.visible)
242 Объявляет — const FTransform GeometryTransform = Convert::ConvertTransform(InNode.geometry_transform);
243 Если (!GeometryTransform.Equals(FTransform::Identity))
245   Вызывает SceneNode->SetCustomGeometricTransform(GeometryTransform)
248 Если (InNode.mesh)
250   Объявляет — FString MeshUniqueID = Parser.GetMeshUid(InNode.mesh->element);
252   Если (const UInterchangeMeshNode* MeshNode = Cast<UInterchangeMeshNode>(NodeContainer.GetNode(MeshUniqueID)))
254     Вызывает SceneNode->SetCustomAssetInstanceUid(MeshNode->GetUniqueID())
258   Объявляет — int32 MaterialCount = InNode.materials.count;
259   Объявляет — TMap<ufbx_material*, int32> UniqueSlotNames;
260   Вызывает UniqueSlotNames.Reserve(MaterialCount)
261   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialCount; ++MaterialIndex)
263     Если (ufbx_material* SurfaceMaterial = InNode.materials[MaterialIndex])
265       Объявляет — FString MaterialUid = Parser.GetMaterialUid(*SurfaceMaterial);
267       Объявляет — int32& SlotMaterialCount = UniqueSlotNames.FindOrAdd(SurfaceMaterial);
269       Объявляет — FString MaterialSlotName = Parser.GetMaterialSlotName(SurfaceMaterial).ToString();
270       Если (SlotMaterialCount > 0)
272         Обновляет MaterialSlotName операцией += с TEXT("_Section") + FString::FromInt(SlotMaterialCount)
274       Вызывает SceneNode->SetSlotMaterialDependencyUid(MaterialSlotName, MaterialUid)
275       Операция — SlotMaterialCount++
279 Если (UInterchangeJointNode* JointNode = Cast<UInterchangeJointNode>(SceneNode))
281   Объявляет — FString JointNodeName = Parser.GetBoneNodeName(InNode);
282   Вызывает JointNode->SetDisplayLabel(JointNodeName)
288   Объявляет — FMatrix GlobalBindPoseJointMatrix = GetBindPoseMatrix(InNode);
290   Объявляет — FTransform GlobalBindPoseJointTransform(GlobalBindPoseJointMatrix);
292   Объявляет — TMap<FString, FMatrix> MeshIdToGlobalBindPoseReferenceMap;
293   Если (const TMap<FString, FMatrix>* Found = JointToMeshIdToGlobalBindPoseReferenceMap.Find(&InNode))
295     Записывает в MeshIdToGlobalBindPoseReferenceMap значение *Found
298   Вызывает JointNode->SetMeshUIDToGlobalBindPoseReferenceMap(MeshIdToGlobalBindPoseReferenceMap)
300   Если (const TMap<FString, FMatrix>* Found = JointToMeshIdToGlobalBindPoseJointMap.Find(&InNode))
302     Перебор — for (const TPair<FString, FMatrix>& MeshIdAndBindPoseJointMatrix : *Found)
304       Объявляет — FString AttributeKey = TEXT("JointBindPosePerMesh_") + MeshIdAndBindPoseJointMatrix.Key;
305       Вызывает JointNode->RegisterAttribute<FMatrix>(FAttributeKey(AttributeKey), MeshIdAndBindPoseJointMatrix.Value)
309   Если (InNode.parent)
311     Объявляет — FMatrix GlobalFbxParentMatrix = GetBindPoseMatrix(*InNode.parent);
313     Объявляет — FMatrix LocalFbxMatrix = GlobalBindPoseJointMatrix * GlobalFbxParentMatrix.Inverse();
314     Объявляет — FTransform LocalBindPoseJointTransform(LocalFbxMatrix);
316     Вызывает JointNode->SetBindPoseLocalTransform(&NodeContainer, LocalBindPoseJointTransform)
318   Иначе
320     Вызывает JointNode->SetBindPoseLocalTransform(&NodeContainer, GlobalBindPoseJointTransform)
326   Объявляет — FMatrix GlobalFbxMatrix = SceneUtils::EvaluateNodeTransformGlobal(Parser, InNode, 0);
327   Вызывает JointNode->SetGlobalMatrixForT0Rebinding(GlobalFbxMatrix)
329   Объявляет — FTransform GlobalTransform(GlobalFbxMatrix);
331   Если (InNode.parent)
333     Объявляет — FMatrix GlobalFbxParentMatrix = SceneUtils::EvaluateNodeTransformGlobal(Parser, *InNode.parent, 0);
335     Объявляет — FMatrix LocalFbxMatrix = GlobalFbxMatrix * GlobalFbxParentMatrix.Inverse();
336     Объявляет — FTransform LocalTransform(LocalFbxMatrix);
338     Вызывает JointNode->SetTimeZeroLocalTransform(&NodeContainer, LocalTransform)
340   Иначе
342     Вызывает JointNode->SetTimeZeroLocalTransform(&NodeContainer, GlobalTransform)
348   Объявляет — FMatrix GlobalFbxMatrix = Convert::ConvertMatrix(InNode.node_to_world);
350   Если (InNode.parent)
352     Объявляет — FMatrix GlobalFbxParentMatrix = Convert::ConvertMatrix(InNode.parent->node_to_world);
354     Объявляет — FMatrix LocalFbxMatrix = GlobalFbxMatrix * GlobalFbxParentMatrix.Inverse();
355     Объявляет — FTransform LocalTransform(LocalFbxMatrix);
357     Вызывает JointNode->SetCustomLocalTransform(&NodeContainer, LocalTransform)
359   Иначе
361     Объявляет — FTransform GlobalTransform(GlobalFbxMatrix);
363     Вызывает JointNode->SetCustomLocalTransform(&NodeContainer, GlobalTransform)
368 Если (InNode.camera)
370   Объявляет — const ufbx_camera& Camera = *InNode.camera;
372   Объявляет — FString CameraName = Parser.GetCameraName(Camera);
373   Объявляет — FString CameraLabel = CameraName;
375   Выбор ветви — switch (Camera.projection_mode)
377     Ветка UFBX_PROJECTION_MODE_PERSPECTIVE
379       Объявляет — FString CameraUid = FString(TEXT("\\")) + UInterchangePhysicalCameraNode::StaticAssetTypeName() + TEXT("\\") + CameraName;
381       Объявляет — const UInterchangePhysicalCameraNode* CameraNode = Cast<const UInterchangePhysicalCameraNode>(NodeContainer.GetNode(CameraUid));
382       Если (!CameraNode)
384         Объявляет — UInterchangePhysicalCameraNode* NewCameraNode = NewObject<UInterchangePhysicalCameraNode>(&NodeContainer, NAME_None);
385         Если (!ensure(NewCameraNode))
387           Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
388           Записывает в Message->Text значение LOCTEXT("CannotAllocateNode", "Cannot allocate a node when importing FBX.")
389           Завершает вызов без значения
392         Вызывает NodeContainer.SetupNode(NewCameraNode, CameraUid, CameraName, EInterchangeNodeContainerType::TranslatedAsset)
395         Объявляет — float ApertureSize = FUnitConversion::Convert(Camera.aperture_size_inch.x, EUnit::Inches, EUnit::Millimeters);
396         Объявляет — float FocalLength = 0.5f * ApertureSize / FMath::Max(Camera.field_of_view_tan.x, UE_SMALL_NUMBER);
398         Вызывает NewCameraNode->SetCustomFocalLength(FocalLength)
399         Вызывает NewCameraNode->SetCustomSensorHeight(FUnitConversion::Convert(Camera.aperture_size_inch.y, EUnit::Inches, EUnit::Millimeters))
400         Вызывает NewCameraNode->SetCustomSensorWidth(FUnitConversion::Convert(Camera.aperture_size_inch.x, EUnit::Inches, EUnit::Millimeters))
402         Записывает в CameraNode значение NewCameraNode
405       Вызывает SceneNode->SetCustomAssetInstanceUid(CameraUid)
407       Выходит из ближайшего цикла или switch — break;
408     Ветка UFBX_PROJECTION_MODE_ORTHOGRAPHIC
410       Объявляет — FString CameraUid = FString(TEXT("\\")) + UInterchangeStandardCameraNode::StaticAssetTypeName() + TEXT("\\") + CameraName;
412       Объявляет — const UInterchangeStandardCameraNode* CameraNode = Cast<const UInterchangeStandardCameraNode>(NodeContainer.GetNode(CameraUid));
413       Если (!CameraNode)
415         Объявляет — UInterchangeStandardCameraNode* NewCameraNode = NewObject<UInterchangeStandardCameraNode>(&NodeContainer, NAME_None);
416         Если (!ensure(NewCameraNode))
418           Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
419           Записывает в Message->Text значение LOCTEXT("CannotAllocateNode", "Cannot allocate a node when importing FBX.")
420           Завершает вызов без значения
423         Вызывает NodeContainer.SetupNode(NewCameraNode, CameraUid, CameraName, EInterchangeNodeContainerType::TranslatedAsset)
425         Вызывает NewCameraNode->SetCustomProjectionMode(EInterchangeCameraProjectionType::Orthographic)
427         Вызывает NewCameraNode->SetCustomWidth(Camera.orthographic_size.x)
428         Вызывает NewCameraNode->SetCustomNearClipPlane(Camera.near_plane)
429         Вызывает NewCameraNode->SetCustomFarClipPlane(Camera.far_plane)
430         Вызывает NewCameraNode->SetCustomAspectRatio(Camera.aspect_ratio)
432         Записывает в CameraNode значение NewCameraNode
435       Вызывает SceneNode->SetCustomAssetInstanceUid(CameraUid)
437       Выходит из ближайшего цикла или switch — break;
438   Операция — ;
441 Если (InNode.light)
443   Объявляет — const ufbx_light& Light = *InNode.light;
445   Объявляет — FString LightName = Parser.GetLightName(Light);
446   Объявляет — FString LightUid = FString(TEXT("\\")) + UInterchangeBaseLightNode::StaticAssetTypeName() + TEXT("\\") + LightName;
447   Объявляет — const UInterchangeBaseLightNode* LightNode = Cast<const UInterchangeBaseLightNode>(NodeContainer.GetNode(LightUid));
449   Если (!LightNode)
451     Объявляет — UClass* LightClass;
453     Выбор ветви — switch(Light.type)
455       Ветка UFBX_LIGHT_POINT
456       Ветка UFBX_LIGHT_VOLUME
457         Записывает в LightClass значение UInterchangePointLightNode::StaticClass()
458         Выходит из ближайшего цикла или switch — break;
459       Ветка UFBX_LIGHT_DIRECTIONAL
460         Записывает в LightClass значение UInterchangeDirectionalLightNode::StaticClass()
461         Выходит из ближайшего цикла или switch — break;
462       Ветка UFBX_LIGHT_SPOT
463         Записывает в LightClass значение UInterchangeSpotLightNode::StaticClass()
464         Выходит из ближайшего цикла или switch — break;
465       Ветка UFBX_LIGHT_AREA
466         Записывает в LightClass значение UInterchangeRectLightNode::StaticClass()
467         Выходит из ближайшего цикла или switch — break;
468       Ветка default
469         Записывает в LightClass значение UInterchangePointLightNode::StaticClass()
470         Выходит из ближайшего цикла или switch — break;
473     Объявляет — UInterchangeBaseLightNode* BaseLightNode = NewObject<UInterchangeBaseLightNode>(&NodeContainer, LightClass, NAME_None);
474     Если (!ensure(BaseLightNode))
476       Объявляет — UInterchangeResultError_Generic* Message = Parser.AddMessage<UInterchangeResultError_Generic>();
477       Записывает в Message->Text значение LOCTEXT("CannotAllocateNode", "Cannot allocate a node when importing FBX.")
478       Завершает вызов без значения
480     Иначе
482       Объявляет — FString LightLabel = LightName;
484       Вызывает NodeContainer.SetupNode(BaseLightNode, LightUid, LightLabel, EInterchangeNodeContainerType::TranslatedAsset)
487       Вызывает BaseLightNode->SetCustomIntensity(static_cast<float>(Light.intensity) * 100.f)
489       Объявляет — const ufbx_vec4 Color = { {{Light.color.x, Light.color.y, Light.color.z, 1.0}} };
490       Вызывает BaseLightNode->SetCustomLightColor(Convert::ConvertColor(Color))
492       Если (UInterchangeLightNode* InterchangeLightNode = Cast<UInterchangeLightNode>(BaseLightNode))
494         Объявляет — float CustomAttenuationRadius = Light.decay == UFBX_LIGHT_DECAY_NONE ? FBXSDK_FLOAT_MAX : Light.decay_start;
495         Если (CustomAttenuationRadius > 0)
497           Вызывает InterchangeLightNode->SetCustomAttenuationRadius(CustomAttenuationRadius)
501       Если (Light.type == UFBX_LIGHT_SPOT )
503         Если (UInterchangeSpotLightNode* SpotLightNode = Cast<UInterchangeSpotLightNode>(BaseLightNode))
505           Вызывает SpotLightNode->SetCustomInnerConeAngle(Light.inner_angle)
506           Вызывает SpotLightNode->SetCustomOuterConeAngle(Light.outer_angle)
512   Вызывает SceneNode->SetCustomAssetInstanceUid(LightUid)
515 Если (InNode.attrib_type == UFBX_ELEMENT_LOD_GROUP)
517   Объявляет — FString LODContainerUid = UInterchangeMeshLODContainerNode::MakeMeshLODContainerUid(SceneNode->GetUniqueID());
519   Объявляет — UInterchangeMeshLODContainerNode* LODContainerNode = NewObject<UInterchangeMeshLODContainerNode>(&NodeContainer);
520   Если (!ensure(LODContainerNode))
522     Завершает вызов без значения
525   Вызывает NodeContainer.SetupNode( LODContainerNode, LODContainerUid, SceneNode->GetDisplayLabel(), EInterchangeNodeContainerType::TranslatedAsset )
532   Вызывает SceneNode->SetCustomAssetInstanceUid(LODContainerUid)
534   Объявляет — FMatrix GlobalMatrixInverse = Convert::ConvertMatrix(InNode.node_to_world).Inverse();
536   Объявляет — int32 LODIndex = 0;
537   Перебор — for (ufbx_node* Child : InNode.children)
539     Если (Child)
541       Вызывает ParseMeshLODs(*LODContainerNode, *Child, LODIndex, GlobalMatrixInverse)
544     Операция — LODIndex++
549 Перебор — for (const ufbx_prop& Prop : InNode.props.props)
551   Если (SceneUtils::IsPropTypeSupported(Prop.type) && Prop.flags & UFBX_PROP_FLAG_USER_DEFINED)
554     Объявляет — TOptional<FString> PayloadKey;
555     Если (Prop.flags & UFBX_PROP_FLAG_ANIMATED)
557       Перебор — for (const ufbx_connection& Connection : InNode.element.connections_dst)
560         Если (Connection.dst_prop.data == Prop.name.data)
562           Если (ufbx_anim_value* AnimValue = ufbx_as_anim_value(Connection.src))
564             Объявляет — FString CurveName;
565             Объявляет — TOptional<bool> bIsStepCurve;
566             Если (FUfbxAnimation::AddNodeAttributeCurvesAnimation(Parser, SceneNode->GetUniqueID(), Prop, *AnimValue, PayloadKey, bIsStepCurve, CurveName))
568               Объявляет — EInterchangeAnimationPayLoadType PayloadType = bIsStepCurve.GetValue() ? EInterchangeAnimationPayLoadType::STEPCURVE : EInterchangeAnimationPayLoadType::CURVE;
570               Объявляет — const UInterchangeFbxSettings* InterchangeFbxSettings = GetDefault<UInterchangeFbxSettings>();
571               Если (EInterchangePropertyTracks PropertyTrack = InterchangeFbxSettings->GetPropertyTrack(CurveName); PropertyTrack != EInterchangePropertyTracks::None)
573                 Объявляет — UInterchangeAnimationTrackNode* AnimTrackNode = NewObject< UInterchangeAnimationTrackNode >(&NodeContainer);
574                 Объявляет — const FString AnimTrackNodeName = SceneNode->GetDisplayLabel() + CurveName;
575                 Объявляет — const FString AnimTrackNodeUid = TEXT("\\AnimationTrack\\") + AnimTrackNodeName;
577                 Вызывает NodeContainer.SetupNode(AnimTrackNode, AnimTrackNodeUid, AnimTrackNodeName, EInterchangeNodeContainerType::TranslatedAsset)
579                 Вызывает AnimTrackNode->SetCustomActorDependencyUid(SceneNode->GetUniqueID())
580                 Вызывает AnimTrackNode->SetCustomAnimationPayloadKey(PayloadKey.GetValue(), PayloadType)
581                 Вызывает AnimTrackNode->SetCustomPropertyTrack(PropertyTrack)
584               Вызывает SceneNode->SetAnimationCurveTypeForCurveName(CurveName, PayloadType)
587           Выходит из ближайшего цикла или switch — break;
591     Вызывает Parser.ConvertProperty(Prop, SceneNode, PayloadKey)
595 Перебор — for (const ufbx_element* Attrib : InNode.all_attribs)
597   Перебор — for (const ufbx_prop& Prop : Attrib->props.props)
599     Если (SceneUtils::IsPropTypeSupported(Prop.type) && Prop.flags & UFBX_PROP_FLAG_ANIMATED)
601       Перебор — for (const ufbx_connection& Connection : Attrib->connections_dst)
604         Если (Connection.dst_prop.data == Prop.name.data)
606           Если (ufbx_anim_value* AnimValue = ufbx_as_anim_value(Connection.src))
608             Объявляет — FString CurveName;
609             Объявляет — TOptional<bool> bIsStepCurve;
610             Объявляет — TOptional<FString> PayloadKey;
611             Если (FUfbxAnimation::AddNodeAttributeCurvesAnimation(Parser, SceneNode->GetUniqueID(), Prop, *AnimValue, PayloadKey, bIsStepCurve, CurveName))
613               Объявляет — EInterchangeAnimationPayLoadType PayloadType = bIsStepCurve.GetValue() ? EInterchangeAnimationPayLoadType::STEPCURVE : EInterchangeAnimationPayLoadType::CURVE;
615               Объявляет — const UInterchangeFbxSettings* InterchangeFbxSettings = GetDefault<UInterchangeFbxSettings>();
616               Если (EInterchangePropertyTracks PropertyTrack = InterchangeFbxSettings->GetPropertyTrack(CurveName); PropertyTrack != EInterchangePropertyTracks::None)
618                 Объявляет — UInterchangeAnimationTrackNode* AnimTrackNode = NewObject< UInterchangeAnimationTrackNode >(&NodeContainer);
619                 Объявляет — const FString AnimTrackNodeName = SceneNode->GetDisplayLabel() + CurveName;
620                 Объявляет — const FString AnimTrackNodeUid = TEXT("\\AnimationTrack\\") + AnimTrackNodeName;
622                 Вызывает NodeContainer.SetupNode(AnimTrackNode, AnimTrackNodeUid, AnimTrackNodeName, EInterchangeNodeContainerType::TranslatedAsset)
624                 Вызывает AnimTrackNode->SetCustomActorDependencyUid(SceneNode->GetUniqueID())
625                 Вызывает AnimTrackNode->SetCustomAnimationPayloadKey(PayloadKey.GetValue(), PayloadType)
626                 Вызывает AnimTrackNode->SetCustomPropertyTrack(PropertyTrack)
629               Вызывает SceneNode->SetAnimationCurveTypeForCurveName(CurveName, PayloadType)
```

<a id="sym-415939"></a>

## UE::Interchange::Private::FUfbxScene::ProcessNodes

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 639 · function

```
void UE::Interchange::Private::FUfbxScene::ProcessNodes(UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 639–645

```
641 Перебор — for (ufbx_node* Node : Parser.Scene->nodes)
643   Вызывает ProcessNode(NodeContainer, *Node)
```

<a id="sym-415940"></a>

## UE::Interchange::Private::FUfbxScene::FUfbxScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 647 · function

```
UE::Interchange::Private::FUfbxScene::FUfbxScene(FUfbxParser & InParser)
```

AST · строки 647–847

```
647 Инициализирует — : Parser(InParser)
660 Объявляет — TMap<const ufbx_node*, TMap<FString, FMatrix>> BoneToMeshIdToBindToWorldMap;
661 Объявляет — TMap<const ufbx_node*, TMap<FString, FMatrix>> BoneToMeshIdToGeometryToBone;
664 Перебор — for (ufbx_mesh* Mesh : Parser.Scene->meshes)
667   Объявляет — FString MeshUid = Parser.GetMeshUid(Mesh->element);
668   Перебор — for (ufbx_skin_deformer* Deformer : Mesh->skin_deformers)
670     Перебор — for (ufbx_skin_cluster* Cluster : Deformer->clusters)
673       Объявляет — TMap<FString, FMatrix>& MeshIdToGlobalBindPoseJointMap = BoneToMeshIdToBindToWorldMap.FindOrAdd(Cluster->bone_node);
675       Объявляет — const FMatrix BindMatrix = Convert::ConvertMatrix(Cluster->bind_to_world);
676       Вызывает MeshIdToGlobalBindPoseJointMap.Add(MeshUid, BindMatrix)
678       Объявляет — const FMatrix GeometryToBone = Convert::ConvertMatrix(Cluster->geometry_to_bone);
679       Вызывает BoneToMeshIdToGeometryToBone.FindOrAdd(Cluster->bone_node).Add(MeshUid, GeometryToBone)
685 Перебор — for (const ufbx_node* Node : Parser.Scene->nodes)
687   Если (Node->bone || BoneToMeshIdToGeometryToBone.Contains(Node))
689     Если (const ufbx_node* SkeletonRoot = SceneUtils::FindSkeletonRoot(Parser, Node))
691       Вызывает CommonJointRootNodes.FindOrAdd(SkeletonRoot)
697 Объявляет — TSet<const ufbx_node*> bHasPose;
700 Перебор — for (const ufbx_node* Node : Parser.Scene->nodes)
702   Если (TMap<FString, FMatrix>* Found = BoneToMeshIdToBindToWorldMap.Find(Node))
704     Объявляет — FString MeshUid;
705     Перебор — for (const TTuple<FString, FMatrix>& P : *Found)
707       Объявляет — const FString& NewMeshUid = P.Key;
708       Объявляет — const FMatrix& NewMatrix = P.Value;
709       Если (bHasPose.Contains(Node))
711         Объявляет — FMatrix BindPoseMatrix = BindPose[Node];
712         Если (!BindPoseMatrix.Equals(NewMatrix, UE_KINDA_SMALL_NUMBER))
716           Объявляет — UInterchangeResultWarning_Generic* Message = Parser.AddMessage<UInterchangeResultWarning_Generic>();
717           Записывает в Message->Text значение FText::Format(LOCTEXT("FFbxJointMeshBindPoseGenerator_ConflictingBindPoseMatrices", "Imported SkeletalMesh and/or Skeleton might be incorrect.\nConflicting Bind Pose Matrices found for Joint [{0}].\n   Currently using Geometry [{1}] for Bind Pose Matrix [{2}].\n   However Geometry [{3}] stores a differing Bind Pose Matrix [{4}]."), FText::FromString(Parser.GetElementNameRaw(Node->element)), FText::FromString(MeshUid), FText::FromString(BindPoseMatrix.ToString()), FText::FromString(NewMeshUid), FText::FromString(NewMatrix.ToString()))
724       Иначе
726         Записывает в MeshUid значение NewMeshUid
727         Вызывает bHasPose.Add(Node)
728         Вызывает BindPose.Add(Node, NewMatrix)
735 Объявляет — bool bClusterVsPoseMissmatch = false;
736 Перебор — for (ufbx_node* Node : Parser.Scene->nodes)
738   Если (Node->bind_pose && Node->bind_pose->is_bind_pose)
740     Объявляет — ufbx_bone_pose* Pose = ufbx_get_bone_pose(Node->bind_pose, Node);
741     Если (Pose)
743       Объявляет — const FMatrix BindPoseMatrix = Convert::ConvertMatrix(Pose->bone_to_world);
745       Если (!bHasPose.Contains(Node) || !Parser.bConsiderClusterBeforePoseForMeshBindPose)
747         Вызывает BindPose.Add(Node, BindPoseMatrix)
748         Вызывает bHasPose.Add(Node)
750       Иначе
753         Если (const FMatrix* Found = BindPose.Find(Node))
755           Если (!BindPoseMatrix.Equals(*Found, KINDA_SMALL_NUMBER))
757             Записывает в bClusterVsPoseMissmatch значение true
766 Если (bClusterVsPoseMissmatch)
768   Объявляет — UInterchangeResultWarning_Generic* Message = Parser.AddMessage<UInterchangeResultWarning_Generic>();
769   Записывает в Message->Text значение LOCTEXT("FFbxJointMeshBindPoseGenerator_NonMatchingBindPoses", "BindPose Matrix generation acquired 2 different Matrices from FbxCluster vs FbxPose.\n If import is incorrect, consider using a different setting for FBX option 'bConsiderClusterBeforePoseForMeshBindPose'.")
775 Перебор — for (const ufbx_node* Node : Parser.Scene->nodes)
777   Если (!bHasPose.Contains(Node))
781     Если (Parser.Scene->anim)
783       Объявляет — FMatrix GlobalFbxMatrix = SceneUtils::EvaluateNodeTransformGlobal(Parser, *Node, 0);
784       Вызывает BindPose.Add(Node, GlobalFbxMatrix)
786     Иначе
788       Вызывает BindPose.Add(Node, Convert::ConvertMatrix(Node->node_to_world))
795 Перебор — for (TTuple<const ufbx_node*, FMatrix>& P : BindPose)
797   Объявляет — const ufbx_node* Node = P.Key;
800   Если (bHasPose.Contains(Node))
802     Цикл — for(const ufbx_node* Parent = Node->parent; Parent && IsInSkeleton(*Parent); Parent = Parent->parent)
804       Если (BindPose.Contains(Parent) && !bHasPose.Contains(Parent) && CommonJointRootNodes.Contains(Parent))
806         Объявляет — FMatrix BindPoseMatrix = BindPose[Parent];
812         Записывает в P.Value значение P.Value * BindPoseMatrix
813         Выходит из ближайшего цикла или switch — break;
820 Перебор — for (ufbx_mesh* Mesh : Parser.Scene->meshes)
823   Объявляет — FString MeshUid = Parser.GetMeshUid(Mesh->element);
824   Перебор — for (const ufbx_skin_deformer* Deformer : Mesh->skin_deformers)
827     Перебор — for (const ufbx_skin_cluster* Cluster : Deformer->clusters)
829       Объявляет — const FMatrix GeometryToBone = Convert::ConvertMatrix(Cluster->geometry_to_bone);
830       Объявляет — const FMatrix BindToWorld = Convert::ConvertMatrix(Cluster->bind_to_world);
832       Вызывает JointToMeshIdToGlobalBindPoseReferenceMap.FindOrAdd(Cluster->bone_node).Add(MeshUid, GeometryToBone*BindToWorld)
836   Перебор — for (ufbx_skin_deformer* Deformer : Mesh->skin_deformers)
838     Перебор — for (ufbx_skin_cluster* Cluster : Deformer->clusters)
840       Объявляет — TMap<FString, FMatrix>& MeshIdToGlobalBindPoseJointMap = JointToMeshIdToGlobalBindPoseJointMap.FindOrAdd(Cluster->bone_node);
842       Объявляет — const FMatrix BindMatrix = Convert::ConvertMatrix(Cluster->bind_to_world);
843       Вызывает MeshIdToGlobalBindPoseJointMap.Add(MeshUid, BindMatrix)
```

<a id="sym-415941"></a>

## UE::Interchange::Private::FUfbxScene::InitHierarchy

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 849 · function

```
void UE::Interchange::Private::FUfbxScene::InitHierarchy(UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 849–917

```
851 Объявляет — ufbx_node* RootNode = Parser.Scene->root_node;
852 Вызывает Parser.ElementIdToSceneNode.Reserve(Parser.Scene->nodes.count)
855 Перебор — for (const ufbx_node* Node : Parser.Scene->nodes)
857   Объявляет — FString BaseName = Parser.GetElementNameRaw(Node->element);
860   Если (Node->is_root)
863     Записывает в BaseName значение TEXT("RootNode")
866   Вызывает Parser.NodeNames.MakeUniqueName(Node->element, BaseName)
869 Объявляет — TArray<UnrealNodeInfo> UnrealNodeInfos;
870 Вызывает UnrealNodeInfos.Reserve(Parser.Scene->nodes.count)
872 Вызывает InitHierarchyRecursively(UnrealNodeInfos, *RootNode, TEXT(""))
874 Перебор — for (const ufbx_node* Node : Parser.Scene->nodes)
876   Если (!ensureMsgf(Node, TEXT("Not expected ufbx scene nodes to contain a nullptr")))
878     Переходит к следующей итерации — continue;
882   Если (!Node->parent && (Node->element_id != RootNode->element_id))
884     Вызывает InitHierarchyRecursively(UnrealNodeInfos, *Node, TEXT(""))
889 Перебор — for (const UnrealNodeInfo& Info : UnrealNodeInfos)
891   Объявляет — UInterchangeSceneNode* SceneNode;
893   Объявляет — const ufbx_node* Node = Info.Node;
894   Объявляет — FTransform Transform = Convert::ConvertTransform(Node->local_transform);
896   Если (Node->camera)
898     Вызывает Transform.SetScale3D(FVector::OneVector)
901   Если (Node->bone || IsInSkeleton(*Node))
903     Записывает в SceneNode значение SceneUtils::CreateTransformNode<UInterchangeJointNode>(Parser, NodeContainer, Info.Label, Info.UniqueId, Transform, Info.ParentUid)
906   Иначе
908     Записывает в SceneNode значение SceneUtils::CreateTransformNode<UInterchangeSceneNode>(Parser, NodeContainer, Info.Label, Info.UniqueId, Transform, Info.ParentUid)
912   Если (ensure(SceneNode))
914     Вызывает Parser.ElementIdToSceneNode.Add(Node->element_id, SceneNode)
```

<a id="sym-415942"></a>

## UE::Interchange::Private::FUfbxScene::GetSkeletonRoot

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.cpp, строка 919 · function

```
FString UE::Interchange::Private::FUfbxScene::GetSkeletonRoot(ufbx_node * Node)
```

AST · строки 919–923

```
921 Объявляет — FString* SkeletonRootFound = SkeletonRootPerBone.Find(Node);
922 Возвращает SkeletonRootFound ? *SkeletonRootFound : Parser.GetNodeUid(*SceneUtils::FindSkeletonRoot(Parser, Node))
```

<a id="sym-415943"></a>

## UE::Interchange::Private::FUfbxScene::FUfbxScene

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.h, строка 22 · prototype

```
UE::Interchange::Private::FUfbxScene::FUfbxScene(FUfbxParser & InParser)
```

[Разбор связанной реализации](symbols-0416.md#sym-415940)

<a id="sym-415944"></a>

## UE::Interchange::Private::FUfbxScene::InitHierarchy

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.h, строка 24 · prototype

```
void UE::Interchange::Private::FUfbxScene::InitHierarchy(UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415941)

<a id="sym-415945"></a>

## UE::Interchange::Private::FUfbxScene::ProcessNodes

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.h, строка 25 · prototype

```
void UE::Interchange::Private::FUfbxScene::ProcessNodes(UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415939)

<a id="sym-415946"></a>

## UE::Interchange::Private::FUfbxScene::GetSkeletonRoot

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.h, строка 27 · prototype

```
FString UE::Interchange::Private::FUfbxScene::GetSkeletonRoot(ufbx_node * Node)
```

[Разбор связанной реализации](symbols-0416.md#sym-415942)

<a id="sym-415947"></a>

## UE::Interchange::Private::FUfbxScene::IsInSkeleton

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.h, строка 28 · prototype

```
bool UE::Interchange::Private::FUfbxScene::IsInSkeleton(const ufbx_node & Node)
```

[Разбор связанной реализации](symbols-0416.md#sym-415935)

<a id="sym-415948"></a>

## UE::Interchange::Private::FUfbxScene::ProcessNode

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.h, строка 31 · prototype

```
void UE::Interchange::Private::FUfbxScene::ProcessNode(UInterchangeBaseNodeContainer & NodeContainer,const ufbx_node & Node)
```

[Разбор связанной реализации](symbols-0416.md#sym-415938)

<a id="sym-415949"></a>

## UE::Interchange::Private::FUfbxScene::GetBindPoseMatrix

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.h, строка 32 · prototype

```
FMatrix UE::Interchange::Private::FUfbxScene::GetBindPoseMatrix(const ufbx_node & InNode)
```

[Разбор связанной реализации](symbols-0416.md#sym-415934)

<a id="sym-415950"></a>

## UE::Interchange::Private::FUfbxScene::ParseMeshLODs

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.h, строка 34 · prototype

```
void UE::Interchange::Private::FUfbxScene::ParseMeshLODs(UInterchangeMeshLODContainerNode & LODContainerNode,const ufbx_node & InNode,int32 LODIndex,const FMatrix & InvTransformMatrix)
```

[Разбор связанной реализации](symbols-0416.md#sym-415937)

<a id="sym-415951"></a>

## UE::Interchange::Private::FUfbxScene::UnrealNodeInfo::UnrealNodeInfo

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.h, строка 46 · function

```
UE::Interchange::Private::FUfbxScene::UnrealNodeInfo::UnrealNodeInfo(const ufbx_node * InNode,const FString & InLabel,const FString & InUniqueId,const FString & InParentUid)
```

AST · строки 46–49

```
47 Инициализирует — : Node(InNode), Label(InLabel), UniqueId(InUniqueId), ParentUid(InParentUid)
48 Пустое тело функции.
```

<a id="sym-415952"></a>

## UE::Interchange::Private::FUfbxScene::InitHierarchyRecursively

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Private/Ufbx/UfbxScene.h, строка 52 · prototype

```
void UE::Interchange::Private::FUfbxScene::InitHierarchyRecursively(TArray<UnrealNodeInfo> & OutNodeInfos,const ufbx_node & Node,const FString & ParentUid)
```

[Разбор связанной реализации](symbols-0416.md#sym-415936)

<a id="sym-415953"></a>

## UE::Interchange::FInterchangeFbxParser::FInterchangeFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 30 · prototype

```
UE::Interchange::FInterchangeFbxParser::FInterchangeFbxParser()
```

[Разбор связанной реализации](symbols-0416.md#sym-415738)

<a id="sym-415954"></a>

## UE::Interchange::FInterchangeFbxParser::~FInterchangeFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 31 · prototype

```
UE::Interchange::FInterchangeFbxParser::~FInterchangeFbxParser()
```

[Разбор связанной реализации](symbols-0416.md#sym-415739)

<a id="sym-415955"></a>

## UE::Interchange::FInterchangeFbxParser::ReleaseResources

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 33 · prototype

```
void UE::Interchange::FInterchangeFbxParser::ReleaseResources()
```

[Разбор связанной реализации](symbols-0416.md#sym-415740)

<a id="sym-415956"></a>

## UE::Interchange::FInterchangeFbxParser::GetName

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 35 · prototype

```
const TCHAR * UE::Interchange::FInterchangeFbxParser::GetName()
```

[Разбор связанной реализации](symbols-0416.md#sym-415741)

<a id="sym-415957"></a>

## UE::Interchange::FInterchangeFbxParser::IsThreadSafe

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 37 · prototype

```
bool UE::Interchange::FInterchangeFbxParser::IsThreadSafe()
```

[Разбор связанной реализации](symbols-0416.md#sym-415742)

<a id="sym-415958"></a>

## UE::Interchange::FInterchangeFbxParser::Reset

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 39 · prototype

```
void UE::Interchange::FInterchangeFbxParser::Reset(bool bInUseUfbxParser=false)
```

[Разбор связанной реализации](symbols-0416.md#sym-415743)

<a id="sym-415959"></a>

## UE::Interchange::FInterchangeFbxParser::SetResultContainer

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 41 · prototype

```
void UE::Interchange::FInterchangeFbxParser::SetResultContainer(UInterchangeResultsContainer * Result)
```

[Разбор связанной реализации](symbols-0416.md#sym-415744)

<a id="sym-415960"></a>

## UE::Interchange::FInterchangeFbxParser::SetConvertSettings

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 43 · prototype

```
void UE::Interchange::FInterchangeFbxParser::SetConvertSettings(const bool InbConvertScene,const bool InbForceFrontXAxis,const bool InbConvertSceneUnit,const bool InbKeepFbxNamespace,const bool InbConsiderClusterBeforePoseForMeshBindPose)
```

[Разбор связанной реализации](symbols-0416.md#sym-415745)

<a id="sym-415961"></a>

## UE::Interchange::FInterchangeFbxParser::LoadFbxFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 49 · prototype

```
void UE::Interchange::FInterchangeFbxParser::LoadFbxFile(const FString & Filename,const FString & ResultFolder)
```

[Разбор связанной реализации](symbols-0416.md#sym-415746)

Комментарий исходника

```
Parse a file support by the fbx sdk. It just extract all the fbx node and create a FBaseNodeContainer and dump it in a json file inside the ResultFolder
@param - Filename is the file that the fbx sdk will read (.fbx or .obj)
@param - ResultFolder is the folder where we must put any result file
```

<a id="sym-415962"></a>

## UE::Interchange::FInterchangeFbxParser::LoadFbxFile

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 56 · prototype

```
void UE::Interchange::FInterchangeFbxParser::LoadFbxFile(const FString & Filename,UInterchangeBaseNodeContainer & BaseNodecontainer)
```

[Разбор связанной реализации](symbols-0416.md#sym-415747)

Комментарий исходника

```
Parse a file support by the fbx sdk. It just extract all the fbx node and create a FBaseNodeContainer and dump it in a json file inside the ResultFolder
@param - Filename is the file that the fbx sdk will read (.fbx or .obj)
@param - BaseNodecontainer is the container of the scene graph
```

<a id="sym-415963"></a>

## UE::Interchange::FInterchangeFbxParser::FetchPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 63 · prototype

```
void UE::Interchange::FInterchangeFbxParser::FetchPayload(const FString & PayloadKey,const FString & ResultFolder)
```

[Разбор связанной реализации](symbols-0416.md#sym-415748)

Комментарий исходника

```
Extract payload data from the fbx, the key tell the translator what payload the client ask
@param - PayloadKey is the key that describe the payload data to extract from the fbx file
@param - ResultFolder is the folder where we must put any result file
```

<a id="sym-415964"></a>

## UE::Interchange::FInterchangeFbxParser::FetchMeshPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 72 · prototype

```
FString UE::Interchange::FInterchangeFbxParser::FetchMeshPayload(const FString & PayloadKey,const FTransform & MeshGlobalTransform,const FString & ResultFolder)
```

[Разбор связанной реализации](symbols-0416.md#sym-415749)

Комментарий исходника

```
Extract mesh payload data from the fbx, the key tell the translator what payload the client ask
@param - PayloadKey is the key that describe the payload data to extract from the fbx file
@param - MeshGlobalTransform is the transform we want to apply to the mesh vertex
@param - ResultFolder is the folder where we must put any result file
@return - Return the 'ResultPayloads' key unique id. We cannot use only the payload key because the mesh global transform can be different.
```

<a id="sym-415965"></a>

## UE::Interchange::FInterchangeFbxParser::FetchMeshPayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 81 · prototype

```
bool UE::Interchange::FInterchangeFbxParser::FetchMeshPayload(const FString & PayloadKey,const FTransform & MeshGlobalTransform,FMeshPayloadData & OutMeshPayloadData)
```

[Разбор связанной реализации](symbols-0416.md#sym-415750)

Комментарий исходника

```
Extract mesh payload data from the fbx, the key tell the translator what payload the client ask
@param - PayloadKey is the key that describe the payload data to extract from the fbx file
@param - MeshGlobalTransform is the transform we want to apply to the mesh vertex
@param - OutMeshPayloadData structure receiving the data
```

<a id="sym-415966"></a>

## UE::Interchange::FInterchangeFbxParser::FetchTexturePayload

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 89 · prototype

```
bool UE::Interchange::FInterchangeFbxParser::FetchTexturePayload(const FString & PayloadKey,TOptional<TArray64<uint8>> & OutTexturePayloadData)
```

[Разбор связанной реализации](symbols-0416.md#sym-415751)

Комментарий исходника

```
Retrieve image file contents for embedded textures
@param PayloadKey 
@param OutTexturePayloadData 
@return
```

<a id="sym-415967"></a>

## UE::Interchange::FInterchangeFbxParser::FetchAnimationBakeTransformPayloads

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 95 · prototype

```
void UE::Interchange::FInterchangeFbxParser::FetchAnimationBakeTransformPayloads(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries,const FString & ResultFolder)
```

[Разбор связанной реализации](symbols-0416.md#sym-415756)

Комментарий исходника

```
Extract bake transform animation payload data from the fbx
```

<a id="sym-415968"></a>

## UE::Interchange::FInterchangeFbxParser::FetchAnimationBakeTransformPayloads

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 96 · prototype

```
TMap<FString,FString> UE::Interchange::FInterchangeFbxParser::FetchAnimationBakeTransformPayloads(const FString & PayloadQueriesJsonString,const FString & ResultFolder)
```

[Разбор связанной реализации](symbols-0416.md#sym-415757)

<a id="sym-415969"></a>

## UE::Interchange::FInterchangeFbxParser::GetResultFilepath

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 98 · function

```
FString UE::Interchange::FInterchangeFbxParser::GetResultFilepath() const
```

AST · строки 98–98

```
98 Возвращает ResultFilepath
```

<a id="sym-415970"></a>

## UE::Interchange::FInterchangeFbxParser::GetResultPayloadFilepath

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 99 · function

```
FString UE::Interchange::FInterchangeFbxParser::GetResultPayloadFilepath(const FString & PayloadKey) const
```

AST · строки 99–107

```
101 Объявляет — FScopeLock Lock(&ResultPayloadsCriticalSection);
102 Если (const FString* PayloadPtr = ResultPayloads.Find(PayloadKey))
104   Возвращает *PayloadPtr
106 Возвращает FString()
```

<a id="sym-415971"></a>

## UE::Interchange::FInterchangeFbxParser::GetJsonLoadMessages

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 112 · prototype

```
TArray<FString> UE::Interchange::FInterchangeFbxParser::GetJsonLoadMessages() const
```

[Разбор связанной реализации](symbols-0416.md#sym-415752)

Комментарий исходника

```
Transform the results container into an array of Json strings
```

<a id="sym-415972"></a>

## UE::Interchange::FInterchangeFbxParser::AddMessage

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 115 · function

```
T * UE::Interchange::FInterchangeFbxParser::AddMessage()
```

AST · строки 115–122

```
117 Если (UInterchangeResultsContainer* ResultContainer = GetResultContainer())
119   Возвращает ResultContainer->Add<T>()
121 Возвращает nullptr
```

<a id="sym-415973"></a>

## UE::Interchange::FInterchangeFbxParser::GetResultContainer

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 125 · prototype

```
UInterchangeResultsContainer * UE::Interchange::FInterchangeFbxParser::GetResultContainer() const
```

[Разбор связанной реализации](symbols-0416.md#sym-415753)

<a id="sym-415974"></a>

## UE::Interchange::FInterchangeFbxParser::GetFbxParserPtr

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 127 · prototype

```
Private::IFbxParser * UE::Interchange::FInterchangeFbxParser::GetFbxParserPtr() const
```

[Разбор связанной реализации](symbols-0416.md#sym-415754)

<a id="sym-415975"></a>

## UE::Interchange::FInterchangeFbxParser::GetFbxParser

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParser.h, строка 128 · prototype

```
Private::IFbxParser & UE::Interchange::FInterchangeFbxParser::GetFbxParser()
```

[Разбор связанной реализации](symbols-0416.md#sym-415755)

<a id="sym-415976"></a>

## FInterchangeFbxParserModule::Get

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParserModule.h, строка 14 · prototype

```
FInterchangeFbxParserModule & FInterchangeFbxParserModule::Get()
```

[Разбор связанной реализации](symbols-0416.md#sym-415759)

<a id="sym-415977"></a>

## FInterchangeFbxParserModule::IsAvailable

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParserModule.h, строка 15 · prototype

```
bool FInterchangeFbxParserModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0416.md#sym-415760)

<a id="sym-415978"></a>

## FInterchangeFbxParserModule::StartupModule

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxParserModule.h, строка 18 · prototype

```
void FInterchangeFbxParserModule::StartupModule()
```

[Разбор связанной реализации](symbols-0416.md#sym-415761)

<a id="sym-415979"></a>

## UInterchangeFbxSettings::UInterchangeFbxSettings

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxSettings.h, строка 24 · prototype

```
UE_API UInterchangeFbxSettings::UInterchangeFbxSettings()
```

[Разбор связанной реализации](symbols-0416.md#sym-415763)

<a id="sym-415980"></a>

## UInterchangeFbxSettings::GetPropertyTrack

Plugins/Interchange/Runtime/Source/Parsers/Fbx/Public/InterchangeFbxSettings.h, строка 27 · prototype

```
UE_API EInterchangePropertyTracks UInterchangeFbxSettings::GetPropertyTrack(const FString & PropertyName) const
```

[Разбор связанной реализации](symbols-0416.md#sym-415764)

Комментарий исходника

```
Search for a predefined property track, if the property has been found it returns it, otherwise we search for a custom property track
```

<a id="sym-415981"></a>

## GLTF::ConvertVec3

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 16 · function

```
FVector GLTF::ConvertVec3(const FVector & Vec)
```

AST · строки 16–21

```
20 Возвращает {Vec.X, Vec.Z, Vec.Y}
```

<a id="sym-415982"></a>

## GLTF::ConvertTangent

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 23 · function

```
FVector4 GLTF::ConvertTangent(const FVector4 & Tangent)
```

AST · строки 23–29

```
27 Объявляет — FVector4 Result(ConvertVec3(FVector(Tangent.X, Tangent.Y, Tangent.Z)), Tangent.W);
28 Возвращает Result
```

<a id="sym-415983"></a>

## GLTF::ConvertQuat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 32 · function

```
UE::Math::TQuat<T> GLTF::ConvertQuat(const UE::Math::TQuat<T> & Quat)
```

AST · строки 32–46

```
42 Объявляет — UE::Math::TQuat<T> Result(-Quat.X, -Quat.Z, -Quat.Y, Quat.W);
45 Возвращает Result
```

<a id="sym-415984"></a>

## GLTF::ConvertMat

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 48 · function

```
FMatrix GLTF::ConvertMat(const FMatrix & Matrix)
```

AST · строки 48–62

```
53 Объявляет — FMatrix Result;
54 Цикл — for (int32 Row = 0; Row < 4; ++Row)
56   Цикл — for (int32 Col = 0; Col < 4; ++Col)
58     Записывает в Result.M[Row][Col] значение Matrix.M[Col][Row]
61 Возвращает Result
```

<a id="sym-415985"></a>

## GLTF::AlphaModeFromString

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 66 · function

```
FMaterial::EAlphaMode GLTF::AlphaModeFromString(const FString & Str)
```

AST · строки 66–83

```
69 Если (FPlatformString::Strcmp(*Str, TEXT("OPAQUE")) == 0)
71   Возвращает FMaterial::EAlphaMode::Opaque
73 Если (FPlatformString::Strcmp(*Str, TEXT("MASK")) == 0)
75   Возвращает FMaterial::EAlphaMode::Mask
77 Если (FPlatformString::Strcmp(*Str, TEXT("BLEND")) == 0)
79   Возвращает FMaterial::EAlphaMode::Blend
81 Вызывает ensure(false)
82 Возвращает FMaterial::EAlphaMode::Opaque
```

<a id="sym-415986"></a>

## GLTF::AnimationPathFromString

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 85 · function

```
FAnimation::EPath GLTF::AnimationPathFromString(const FString & Str)
```

AST · строки 85–106

```
88 Если (FPlatformString::Strcmp(*Str, TEXT("rotation")) == 0)
90   Возвращает FAnimation::EPath::Rotation
92 Если (FPlatformString::Strcmp(*Str, TEXT("scale")) == 0)
94   Возвращает FAnimation::EPath::Scale
96 Если (FPlatformString::Strcmp(*Str, TEXT("translation")) == 0)
98   Возвращает FAnimation::EPath::Translation
100 Если (FPlatformString::Strcmp(*Str, TEXT("weights")) == 0)
102   Возвращает FAnimation::EPath::Weights
104 Вызывает ensure(false)
105 Возвращает FAnimation::EPath::Rotation
```

<a id="sym-415987"></a>

## GLTF::PrimitiveModeFromNumber

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 108 · function

```
FPrimitive::EMode GLTF::PrimitiveModeFromNumber(uint32 Num)
```

AST · строки 108–126

```
110 Объявляет — static const TArray<FPrimitive::EMode> SafetyCheck({ FPrimitive::EMode::Points, FPrimitive::EMode::LineLoop, FPrimitive::EMode::Lines, FPrimitive::EMode::LineStrip, FPrimitive::EMode::Triangles, FPrimitive::EMode::TriangleStrip, FPrimitive::EMode::TriangleFan, });
120 Если (!ensure(SafetyCheck.Find(static_cast<FPrimitive::EMode>(Num)) != INDEX_NONE))
122   Возвращает FPrimitive::EMode::Unknown
125 Возвращает static_cast<FPrimitive::EMode>(Num)
```

<a id="sym-415988"></a>

## GLTF::ImageFormatFromFilename

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 128 · function

```
FImage::EFormat GLTF::ImageFormatFromFilename(const FString & Filename)
```

AST · строки 128–141

```
131 Если (Filename.EndsWith(TEXT(".png")))
133   Возвращает FImage::EFormat::PNG
135 Иначе
135   Если (Filename.EndsWith(TEXT(".jpg")) || Filename.EndsWith(TEXT(".jpeg")))
137     Возвращает FImage::EFormat::JPEG
140 Возвращает FImage::EFormat::Unknown
```

<a id="sym-415989"></a>

## GLTF::ImageFormatFromMimeType

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 143 · function

```
FImage::EFormat GLTF::ImageFormatFromMimeType(const FString & Str)
```

AST · строки 143–156

```
146 Если (FPlatformString::Strcmp(*Str, TEXT("image/jpeg")) == 0 || FPlatformString::Strcmp(*Str, TEXT("image/jpg")) == 0)
148   Возвращает FImage::EFormat::JPEG
150 Если (FPlatformString::Strcmp(*Str, TEXT("image/png")) == 0)
152   Возвращает FImage::EFormat::PNG
155 Возвращает FImage::EFormat::Unknown
```

<a id="sym-415990"></a>

## GLTF::FilterFromNumber

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 158 · function

```
FSampler::EFilter GLTF::FilterFromNumber(uint16 Num)
```

AST · строки 158–169

```
160 Объявляет — static const TArray<FSampler::EFilter> SafetyCheck({FSampler::EFilter::Nearest, FSampler::EFilter::Linear, FSampler::EFilter::NearestMipmapNearest, FSampler::EFilter::LinearMipmapNearest, FSampler::EFilter::NearestMipmapLinear, FSampler::EFilter::LinearMipmapLinear});
163 Если (!ensure(SafetyCheck.Find(static_cast<FSampler::EFilter>(Num)) != INDEX_NONE))
165   Возвращает FSampler::EFilter::Linear
168 Возвращает static_cast<FSampler::EFilter>(Num)
```

<a id="sym-415991"></a>

## GLTF::WrapModeFromNumber

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 171 · function

```
FSampler::EWrap GLTF::WrapModeFromNumber(uint16 Num)
```

AST · строки 171–180

```
173 Объявляет — static const TArray<FSampler::EWrap> SafetyCheck({FSampler::EWrap::ClampToEdge, FSampler::EWrap::MirroredRepeat, FSampler::EWrap::Repeat});
174 Если (!ensure(SafetyCheck.Find(static_cast<FSampler::EWrap>(Num)) != INDEX_NONE))
176   Возвращает FSampler::EWrap::Repeat
179 Возвращает static_cast<FSampler::EWrap>(Num)
```

<a id="sym-415992"></a>

## GLTF::AccessorTypeFromString

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 182 · function

```
FAccessor::EType GLTF::AccessorTypeFromString(const FString & Str)
```

AST · строки 182–214

```
185 Если (FPlatformString::Strcmp(*Str, TEXT("SCALAR")) == 0)
187   Возвращает FAccessor::EType::Scalar
189 Если (FPlatformString::Strcmp(*Str, TEXT("VEC2")) == 0)
191   Возвращает FAccessor::EType::Vec2
193 Если (FPlatformString::Strcmp(*Str, TEXT("VEC3")) == 0)
195   Возвращает FAccessor::EType::Vec3
197 Если (FPlatformString::Strcmp(*Str, TEXT("VEC4")) == 0)
199   Возвращает FAccessor::EType::Vec4
201 Если (FPlatformString::Strcmp(*Str, TEXT("MAT2")) == 0)
203   Возвращает FAccessor::EType::Mat2
205 Если (FPlatformString::Strcmp(*Str, TEXT("MAT3")) == 0)
207   Возвращает FAccessor::EType::Mat3
209 Если (FPlatformString::Strcmp(*Str, TEXT("MAT4")) == 0)
211   Возвращает FAccessor::EType::Mat4
213 Возвращает FAccessor::EType::Unknown
```

<a id="sym-415993"></a>

## GLTF::ComponentTypeFromNumber

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ConversionUtilities.h, строка 216 · function

```
FAccessor::EComponentType GLTF::ComponentTypeFromNumber(uint16 Num)
```

AST · строки 216–235

```
218 Выбор ветви — switch (Num)
220   Ветка 5120
221     Возвращает FAccessor::EComponentType::S8
222   Ветка 5121
223     Возвращает FAccessor::EComponentType::U8
224   Ветка 5122
225     Возвращает FAccessor::EComponentType::S16
226   Ветка 5123
227     Возвращает FAccessor::EComponentType::U16
228   Ветка 5125
229     Возвращает FAccessor::EComponentType::U32
230   Ветка 5126
231     Возвращает FAccessor::EComponentType::F32
232   Ветка default
233     Возвращает FAccessor::EComponentType::None
```

<a id="sym-415994"></a>

## GLTF::DracoHelpers::AcquireIndicesFromDracoMesh

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 27 · function

```
void GLTF::DracoHelpers::AcquireIndicesFromDracoMesh(draco::Mesh * Mesh,T * BinaryDataPtr)
```

AST · строки 27–36

```
29 Цикл — for (size_t FaceIndex = 0; FaceIndex < Mesh->num_faces(); FaceIndex++)
31   Объявляет — const draco::Mesh::Face& Face = Mesh->face(draco::FaceIndex(FaceIndex));
32   Записывает в BinaryDataPtr[FaceIndex * 3 + 0] значение Face[0].value()
33   Записывает в BinaryDataPtr[FaceIndex * 3 + 1] значение Face[1].value()
34   Записывает в BinaryDataPtr[FaceIndex * 3 + 2] значение Face[2].value()
```

<a id="sym-415995"></a>

## GLTF::DracoHelpers::AcquireIndicesFromDracoMesh

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 38 · function

```
bool GLTF::DracoHelpers::AcquireIndicesFromDracoMesh(draco::Mesh * Mesh,const FAccessor::EComponentType ComponentType,uint8 * BinaryDataPtr)
```

AST · строки 38–59

```
40 Выбор ветви — switch (ComponentType)
42   Ветка FAccessor::EComponentType::U8
43     Вызывает AcquireIndicesFromDracoMesh<uint8>(Mesh, BinaryDataPtr)
44     Выходит из ближайшего цикла или switch — break;
45   Ветка FAccessor::EComponentType::U16
46     Вызывает AcquireIndicesFromDracoMesh<uint16>(Mesh, reinterpret_cast<uint16*>(BinaryDataPtr))
47     Выходит из ближайшего цикла или switch — break;
48   Ветка FAccessor::EComponentType::U32
49     Вызывает AcquireIndicesFromDracoMesh<uint32>(Mesh, reinterpret_cast<uint32*>(BinaryDataPtr))
50     Выходит из ближайшего цикла или switch — break;
51   Ветка FAccessor::EComponentType::S8
52   Ветка FAccessor::EComponentType::S16
53   Ветка FAccessor::EComponentType::F32
54   Ветка default
55     Возвращает false
58 Возвращает true
```

<a id="sym-415996"></a>

## GLTF::DracoHelpers::AcquireDataFromDracoAttribute

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 62 · function

```
bool GLTF::DracoHelpers::AcquireDataFromDracoAttribute(const draco::PointAttribute * Attribute,uint32 VertexCount,uint32 Stride,uint32 NumberOfComponents,uint8 * BinaryDataPtr)
```

AST · строки 62–87

```
69 Объявляет — size_t ByteOffset = 0;
70 Объявляет — TArray<T> Values;
71 Вызывает Values.Reserve(NumberOfComponents)
72 Вызывает Values.SetNumUninitialized(NumberOfComponents)
74 Цикл — for (size_t VertexIndex = 0; VertexIndex < VertexCount; VertexIndex++)
76   Объявляет — const draco::AttributeValueIndex MappedIndex = Attribute->mapped_index(draco::PointIndex(VertexIndex));
77   Если (!Attribute->ConvertValue<T>(MappedIndex, NumberOfComponents, Values.GetData()))
79     Возвращает false
82   Вызывает std::memcpy(BinaryDataPtr + ByteOffset, Values.GetData(), Stride)
83   Обновляет ByteOffset операцией += с Stride
86 Возвращает true
```

<a id="sym-415997"></a>

## GLTF::DracoHelpers::AcquireDataFromDracoAttribute

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 89 · function

```
bool GLTF::DracoHelpers::AcquireDataFromDracoAttribute(const FAccessor::EComponentType ComponentType,const draco::PointAttribute * Attribute,uint32 VertexCount,uint32 Stride,uint32 NumberOfComponents,uint8 * BinaryDataPtr)
```

AST · строки 89–114

```
97 Выбор ветви — switch (ComponentType)
99   Ветка FAccessor::EComponentType::S8
100     Возвращает AcquireDataFromDracoAttribute<int8>(Attribute, VertexCount, Stride, NumberOfComponents, BinaryDataPtr)
101   Ветка FAccessor::EComponentType::U8
102     Возвращает AcquireDataFromDracoAttribute<uint8>(Attribute, VertexCount, Stride, NumberOfComponents, BinaryDataPtr)
103   Ветка FAccessor::EComponentType::S16
104     Возвращает AcquireDataFromDracoAttribute<int16>(Attribute, VertexCount, Stride, NumberOfComponents, BinaryDataPtr)
105   Ветка FAccessor::EComponentType::U16
106     Возвращает AcquireDataFromDracoAttribute<uint16>(Attribute, VertexCount, Stride, NumberOfComponents, BinaryDataPtr)
107   Ветка FAccessor::EComponentType::U32
108     Возвращает AcquireDataFromDracoAttribute<uint32>(Attribute, VertexCount, Stride, NumberOfComponents, BinaryDataPtr)
109   Ветка FAccessor::EComponentType::F32
110     Возвращает AcquireDataFromDracoAttribute<float>(Attribute, VertexCount, Stride, NumberOfComponents, BinaryDataPtr)
111   Ветка default
112     Возвращает false
```

<a id="sym-415998"></a>

## GLTF::__anon1cfbd7790111::GetExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 122 · function

```
TSharedPtr<FJsonObject> GLTF::__anon1cfbd7790111::GetExtensions(const FJsonObject & Object)
```

AST · строки 122–130

```
124 Если (!Object.HasTypedField<EJson::Object>(TEXT("extensions")))
126   Возвращает nullptr
129 Возвращает Object.GetObjectField(TEXT("extensions"))
```

<a id="sym-415999"></a>

## GLTF::FExtensionsHandler::FExtensionsHandler

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 133 · function

```
GLTF::FExtensionsHandler::FExtensionsHandler(TArray<FLogMessage> & InMessages)
```

AST · строки 133–137

```
134 Инициализирует — : Messages(InMessages) , Asset(nullptr)
136 Пустое тело функции.
```

<a id="sym-416000"></a>

## GLTF::FExtensionsHandler::SetupLightExtensions

Plugins/Interchange/Runtime/Source/Parsers/GLTFCore/Private/GLTF/ExtensionsHandler.cpp, строка 139 · function

```
void GLTF::FExtensionsHandler::SetupLightExtensions(const FJsonObject & Object,const FString & InResourcesPath) const
```

AST · строки 139–233

```
141 Объявляет — static const TArray<EExtension> Extensions = { EExtension::KHR_LightsPunctual, EExtension::KHR_Lights, EExtension::EXT_LightsIES };
146 Объявляет — TArray<FString> ExtensionsStringified;
147 Цикл — for (size_t ExtensionIndex = 0; ExtensionIndex < Extensions.Num(); ExtensionIndex++)
149   Вызывает ExtensionsStringified.Add(GLTF::ToString(Extensions[ExtensionIndex]))
152 Объявляет — const FJsonObject& ExtensionsObj = *Object.GetObjectField(TEXT("extensions"));
153 Цикл — for (int32 Index = 0; Index < Extensions.Num(); ++Index)
155   Объявляет — const FString ExtensionName = ExtensionsStringified[Index];
156   Если (!ExtensionsObj.HasTypedField<EJson::Object>(ExtensionName))
157     Переходит к следующей итерации — continue;
159   Объявляет — const FJsonObject& ExtObj = *ExtensionsObj.GetObjectField(ExtensionName);
161   Объявляет — const EExtension Extension = Extensions[Index];
163   Выбор ветви — switch (Extension)
165     Ветка EExtension::KHR_Lights
166     Ветка EExtension::KHR_LightsPunctual
168       Объявляет — const FJsonObject& LightsObj = ExtObj;
170       Вызывает Asset->ProcessedExtensions.Add(EExtension::KHR_LightsPunctual)
172       Объявляет — uint32 LightCount = ArraySize(LightsObj, TEXT("lights"));
173       Если (LightCount > 0)
175         Вызывает Asset->Lights.Reserve(LightCount)
176         Перебор — for (const TSharedPtr<FJsonValue>& Value : LightsObj.GetArrayField(TEXT("lights")))
178           Вызывает SetupLightPunctual(*Value->AsObject())
182       Выходит из ближайшего цикла или switch — break;
183     Ветка EExtension::EXT_LightsIES
185       Объявляет — const FJsonObject& LightsIESObj = ExtObj;
187       Вызывает Asset->ProcessedExtensions.Add(EExtension::EXT_LightsIES)
189       Объявляет — uint32 LightIESCount = ArraySize(LightsIESObj, TEXT("lights"));
190       Если (LightIESCount > 0)
192         Вызывает Asset->LightsIES.Reserve(LightIESCount)
194         Перебор — for (const TSharedPtr<FJsonValue>& Value : LightsIESObj.GetArrayField(TEXT("lights")))
196           Объявляет — const FJsonObject& ObjectLightIES = *Value->AsObject();
198           Объявляет — FLightIES& LightIES = Asset->LightsIES.Emplace_GetRef();
199           Записывает в LightIES.Index значение Asset->LightsIES.Num() - 1
201           Записывает в LightIES.URI значение GetString(ObjectLightIES, TEXT("uri"))
202           Если (LightIES.URI.Len() > 0)
204             Записывает в LightIES.URI значение FGenericPlatformHttp::UrlDecode(LightIES.URI)
205             Записывает в LightIES.FilePath значение InResourcesPath / LightIES.URI
208           Записывает в LightIES.BufferViewIndex значение GetIndex(ObjectLightIES, TEXT("bufferView"))
209           Если (Asset->BufferViews.IsValidIndex(LightIES.BufferViewIndex))
211             Объявляет — const FBufferView& BufferView = Asset->BufferViews[LightIES.BufferViewIndex];
212             Записывает в LightIES.DataByteLength значение BufferView.ByteLength
213             Записывает в LightIES.Data значение static_cast<const uint8*>(BufferView.DataAt(0))
216           Записывает в LightIES.MimeType значение GetString(ObjectLightIES, TEXT("mimeType"))
217           Записывает в LightIES.Name значение GetString(ObjectLightIES, TEXT("name"))
219           Если (LightIES.Name.Len() == 0 && LightIES.URI.Len() > 0)
221             Записывает в LightIES.Name значение FPaths::GetBaseFilename(LightIES.URI)
226       Выходит из ближайшего цикла или switch — break;
227     Ветка default
228       Выходит из ближайшего цикла или switch — break;
232 Вызывает CheckExtensions(Object, ExtensionsStringified)
```


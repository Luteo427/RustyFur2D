# Записи 410001–411000

[По модулям](README.md) · [Предыдущий том](symbols-0410.md) · [Следующий том](symbols-0412.md)

<a id="sym-410001"></a>

## UE::Interchange::USD::TranslateAttributeAsUserAttribute

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 137 · prototype

```
UE_API void UE::Interchange::USD::TranslateAttributeAsUserAttribute(const UE::FUsdPrim & Prim,const FString & AttributeName,UInterchangeBaseNode * Node,const double TimeCode=UsdUtils::GetDefaultTimeCode (),bool bAuthoredOnly=true)
```

[Разбор связанной реализации](symbols-0410.md#sym-409721)

Комментарий исходника

```
Generically converts a non-animated prim attribute into Interchange user attributes, adding them to Node.
```

<a id="sym-410002"></a>

## UE::Interchange::USD::TranslateAttributes

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 149 · prototype

```
UE_API void UE::Interchange::USD::TranslateAttributes(const UE::FUsdPrim & Prim,UInterchangeBaseNode * Node,const FString & AllowedAttributeRegex)
```

[Разбор связанной реализации](symbols-0410.md#sym-409722)

Комментарий исходника

```
Generically converts non-animated prim attributes into Interchange user attributes, adding them to Node.
A regex can be provided and will be matched against the attribute's name to select which attributes to convert.
```

<a id="sym-410003"></a>

## UE::Interchange::USD::TranslateAPISchemaAttributes

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 154 · prototype

```
UE_API bool UE::Interchange::USD::TranslateAPISchemaAttributes(const UE::FUsdPrim & Prim,const FString & AppliedAPISchemaName,UInterchangeBaseNode * Node)
```

[Разбор связанной реализации](symbols-0410.md#sym-409723)

Комментарий исходника

```
Retrieves all attribute names registered for the provided schema, and translates them all into Interchange user attributes on Node
```

<a id="sym-410004"></a>

## UE::Interchange::USD::TranslateMetadata

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 161 · prototype

```
UE_API void UE::Interchange::USD::TranslateMetadata(const UE::FUsdPrim & Prim,UInterchangeBaseNode * Node,const FString & AllowedMetadataRegex)
```

[Разбор связанной реализации](symbols-0410.md#sym-409724)

Комментарий исходника

```
Generically converts prim metadata values into Interchange user attributes, adding them to Node.
A regex can be provided and will be matched against the metadata field's name to select which fields to convert.
Nested metadata dictionaries will be flattened, using ':' as a separator
```

<a id="sym-410005"></a>

## UE::Interchange::USD::AddTransformAnimationNode

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 167 · prototype

```
UE_API void UE::Interchange::USD::AddTransformAnimationNode(const UE::FUsdPrim & Prim,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409726)

Комментарий исходника

```
Creates a new UInterchangeTransformAnimationTrackNode node describing transform animations on Prim, and adds the node to
accumulated info, the node container, and the current track set node.
```

<a id="sym-410006"></a>

## UE::Interchange::USD::AddPropertyAnimationNode

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 173 · prototype

```
UE_API void UE::Interchange::USD::AddPropertyAnimationNode(const FString & SceneNodeUid,const FName & UEPropertyName,EInterchangePropertyTracks TrackType,EInterchangeAnimationPayLoadType PayloadType,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409727)

Комментарий исходника

```
Creates a new UInterchangeAnimationTrackNode node describing animation of a provided UE property of the given SceneNodeUid,
and adds the node to accumulated info, the node container, and the current track set node.
```

<a id="sym-410007"></a>

## UE::Interchange::USD::AddNodesForAnimatedAttributes

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 196 · prototype

```
UE_API void UE::Interchange::USD::AddNodesForAnimatedAttributes(const UE::FUsdPrim & Prim,const TMap<FString,TArray<FInterchangeTrackInfo>> & UsdAttributeNameToTrackInfo,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409728)

Комментарий исходника

```
Iterates through UsdAttributeNameToTrackInfo and gets the Prim's attributes matching the map's keys. Then, for each animated attribute,
invokes AddPropertyAnimationNode() using the corresponding TrackInfo map value as arguments.

Multiple FInterchangeTrackInfo can be provided because sometimes USD attributes map to multiple UE properties (e.g. if we animate
sensorWidth on an USD orthographic camera, we need to animate both OrthoWidth and AspectRatio in UE)
```

<a id="sym-410008"></a>

## UE::Interchange::USD::ReadBools

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 209 · prototype

```
UE_API bool UE::Interchange::USD::ReadBools(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<bool (double)> & ReaderFunc,UE::Interchange::FAnimationPayloadData & OutPayloadData)
```

Комментарий исходника

```
These functions are intended to be used when producing payloads for animation tracks of different types.
ReaderFunc will be invoked at the provided UsdTimeSamples and collect the animated track key-value pairs into OutPayloadData.
The produced keys contain time values in seconds, so a reference to the UsdStage is needed to provide the frame rate conversions.
These functions return true if the payload was produced successfully.
```

<a id="sym-410009"></a>

## UE::Interchange::USD::ReadFloats

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 215 · prototype

```
UE_API bool UE::Interchange::USD::ReadFloats(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<float (double)> & ReaderFunc,UE::Interchange::FAnimationPayloadData & OutPayloadData)
```

Реализация для этой записи пока не установлена.

<a id="sym-410010"></a>

## UE::Interchange::USD::ReadColors

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 221 · prototype

```
UE_API bool UE::Interchange::USD::ReadColors(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<FLinearColor (double)> & ReaderFunc,UE::Interchange::FAnimationPayloadData & OutPayloadData)
```

Реализация для этой записи пока не установлена.

<a id="sym-410011"></a>

## UE::Interchange::USD::ReadTransforms

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 227 · prototype

```
UE_API bool UE::Interchange::USD::ReadTransforms(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<FTransform (double)> & ReaderFunc,UE::Interchange::FAnimationPayloadData & OutPayloadData)
```

Реализация для этой записи пока не установлена.

<a id="sym-410012"></a>

## UE::Interchange::USD::ReadRawTransforms

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 233 · prototype

```
UE_API bool UE::Interchange::USD::ReadRawTransforms(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<FTransform (double)> & ReaderFunc,Interchange::FAnimationPayloadData & OutPayloadData)
```

[Разбор связанной реализации](symbols-0410.md#sym-409733)

<a id="sym-410013"></a>

## UE::Interchange::USD::GetOrCreateTwoSidedMaterial

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 251 · prototype

```
UE_API UInterchangeBaseNode * UE::Interchange::USD::GetOrCreateTwoSidedMaterial(UInterchangeBaseNode * MaterialNode,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0410.md#sym-409735)

Комментарий исходника

```
If MaterialNode describes a one-sided material, this will create (or reuse from the NodeContainer) a new material instance node that
describes a two-sided version of the material.

If the MaterialNode itself represents an instance of an UsdPreviewSurface parent material, the produced material will just be an
instance of the two-sided version of that parent material. In other cases, the material instance node will have the provided one-sided
material as its parent.

This function may also just return MaterialNode in case it is already a two-sided material, or if there's nothing that can be done
(e.g. in case MaterialNode is an UInterchangeMaterialReferenceNode)
```

<a id="sym-410014"></a>

## UE::Interchange::USD::SetSlotMaterialDependencies

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 261 · prototype

```
UE_API void UE::Interchange::USD::SetSlotMaterialDependencies(MeshOrSceneNodeType * MeshOrSceneNode,const UsdUtils::FUsdPrimMaterialAssignmentInfo & MaterialAssignments,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409737)

Комментарий исходника

```
Iterates through MaterialAssignments, producing material nodes and setting them as slot material dependencies
on MeshOrSceneNode via SetSlotMaterialDependencyUid()

Note that this function may invoke new translations, for example when resolving a material assignment that points at another
material prim, or when referencing a MaterialX material
```

<a id="sym-410015"></a>

## UE::Interchange::USD::FixMaterialSlotNames

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 275 · prototype

```
UE_API void UE::Interchange::USD::FixMaterialSlotNames(FMeshDescription & MeshDescription,const TArray<UsdUtils::FUsdPrimMaterialSlot> & MeshAssingmentSlots,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409738)

Комментарий исходника

```
Fixup material slot names to match the material that is assigned. For Interchange it is better to have the material
slot names match what is assigned into them, as it will use those names to "merge identical slots" depending on the
import options.

Note: These names must also match what is set via MeshNode->SetSlotMaterialDependencyUid(SlotName, MaterialUid)
```

<a id="sym-410016"></a>

## UE::Interchange::USD::FixMaterialSlotNames

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 281 · prototype

```
UE_API void UE::Interchange::USD::FixMaterialSlotNames(FMeshDescription & MeshDescription,const TArray<UsdUtils::FUsdPrimMaterialSlot> & MeshAssingmentSlots)
```

[Разбор связанной реализации](symbols-0410.md#sym-409739)

<a id="sym-410017"></a>

## UE::Interchange::USD::GetTextureSourcePath

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 291 · prototype

```
UE_API FString UE::Interchange::USD::GetTextureSourcePath(const FString & TexturePathOnDisk)
```

Комментарий исходника

```
If we're not translating a decompressed USD root, returns TexturePathOnDisk.
If we are translating a decompressed USD root, returns the path to the USDZ file itself.

The intent here is that in the USDZ case the texture filepath will point at a temp file on disk, that we may dispose
of later after importing. In order to allow reimporting the texture at a later time, we'll just put the USDZ path
itself as it's source path, and tweak the USD translator to know what to do with this
```

<a id="sym-410018"></a>

## UE::Interchange::USD::IsValidLODName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 297 · prototype

```
UE_API bool UE::Interchange::USD::IsValidLODName(const FString & PrimName)
```

[Разбор связанной реализации](symbols-0410.md#sym-409740)

Комментарий исходника

```
Checks whether the provided prim name corresponds to a LOD mesh prim name, in case of our convention of variant-set-based LODs.
In other words, returns true when the prim name is of the form "LODN" or "LOD_N" where N is a number
```

<a id="sym-410019"></a>

## UE::Interchange::USD::GetLODIndexFromName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 300 · prototype

```
UE_API int32 UE::Interchange::USD::GetLODIndexFromName(FString Name)
```

[Разбор связанной реализации](symbols-0410.md#sym-409741)

Комментарий исходника

```
If the provided name returns true for IsValidLODName(), the number N will be returned (see the documentation for IsValidLODName())
```

<a id="sym-410020"></a>

## UE::Interchange::USD::GetLODMesh

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 305 · prototype

```
UE_API UE::FUsdPrim UE::Interchange::USD::GetLODMesh(const UE::FUsdPrim & LODContainerPrim,const FString & LODName)
```

[Разбор связанной реализации](symbols-0410.md#sym-409742)

Комментарий исходника

```
Given a prim that contains an LOD variant set, will return the Mesh prim that corresponds to the provided LOD prim name (e.g. LOD2)
```

<a id="sym-410021"></a>

## UE::Interchange::USD::GetLODPrim

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 310 · prototype

```
UE_API UE::FUsdPrim UE::Interchange::USD::GetLODPrim(const UE::FUsdPrim & LODContainerPrim,const FString & LODName)
```

[Разбор связанной реализации](symbols-0410.md#sym-409743)

Комментарий исходника

```
Contrary to GetLODMesh, this allows non mesh types.
```

<a id="sym-410022"></a>

## UE::Interchange::USD::TryGettingInactiveLODPrim

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 320 · prototype

```
UE_API UE::FUsdPrim UE::Interchange::USD::TryGettingInactiveLODPrim(const FString & PrimPathString,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409744)

Комментарий исходника

```
When given a full path to a LOD mesh prim (e.g. /World/LODContainer/LOD2), this will return the LOD2 mesh prim. It will do this
by actively switching the variant on the LODContainer by opening (or reusing) an entirely separate stage kept in the UsdContext,
and returning the prim from there.

You should only use this function if you can't find PrimPathString on the main UsdContext stage, due to it not belonging to the
currently active variant
```

<a id="sym-410023"></a>

## UE::Interchange::USD::CheckAndChopPayloadPrefix

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 323 · prototype

```
UE_API bool UE::Interchange::USD::CheckAndChopPayloadPrefix(FString & PayloadKey,const FString & Prefix)
```

[Разбор связанной реализации](symbols-0410.md#sym-409745)

Комментарий исходника

```
If PayloadKey starts with Prefix, it removes it and returns true
```

<a id="sym-410024"></a>

## UE::Interchange::USD::DecodeTexturePayloadKey

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 326 · prototype

```
UE_API bool UE::Interchange::USD::DecodeTexturePayloadKey(const FString & PayloadKey,FString & OutTextureFilePath,TextureGroup & OutTextureGroup)
```

[Разбор связанной реализации](symbols-0410.md#sym-409746)

Комментарий исходника

```
These functions encode or decode information into/from FStrings intended to be used as translated node payload keys
```

<a id="sym-410025"></a>

## UE::Interchange::USD::EncodeTexturePayloadKey

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 327 · prototype

```
UE_API FString UE::Interchange::USD::EncodeTexturePayloadKey(const UsdToUnreal::FTextureParameterValue & Value)
```

[Разбор связанной реализации](symbols-0410.md#sym-409747)

<a id="sym-410026"></a>

## UE::Interchange::USD::GetMorphTargetCurvePayloadKey

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 328 · prototype

```
UE_API FString UE::Interchange::USD::GetMorphTargetCurvePayloadKey(const FString & SkeletonPrimPath,int32 SkelAnimChannelIndex,const FString & BlendShapePath)
```

[Разбор связанной реализации](symbols-0410.md#sym-409748)

<a id="sym-410027"></a>

## UE::Interchange::USD::GetMorphTargetMeshPayloadKey

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 329 · prototype

```
UE_API FString UE::Interchange::USD::GetMorphTargetMeshPayloadKey(bool bIsInsideLOD,const FString & MeshPrimPath,int32 MeshBlendShapeIndex,const FString & InbetweenName=FString{} )
```

[Разбор связанной реализации](symbols-0410.md#sym-409749)

<a id="sym-410028"></a>

## UE::Interchange::USD::ParseMorphTargetMeshPayloadKey

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 335 · prototype

```
UE_API bool UE::Interchange::USD::ParseMorphTargetMeshPayloadKey(FString InPayloadKey,bool & bOutIsLODMesh,FString & OutMeshPrimPath,int32 & OutBlendShapeIndex,FString & OutInbetweenName)
```

[Разбор связанной реализации](symbols-0410.md#sym-409750)

<a id="sym-410029"></a>

## UE::Interchange::USD::HashAnimPayloadQuery

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 347 · prototype

```
UE_API FString UE::Interchange::USD::HashAnimPayloadQuery(const Interchange::FAnimationPayloadQuery & Query)
```

[Разбор связанной реализации](symbols-0410.md#sym-409751)

Комментарий исходника

```
This function produces an unique hash describing the FAnimationPayloadQuery, which is currently used to help group up
multiple queries that could be resolved together (i.e. correspond to the same skeleton with the same bake settings)
```

<a id="sym-410030"></a>

## UE::Interchange::USD::GetNaniteAssemblyPayloadDataForPrims

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 355 · prototype

```
UE_API void UE::Interchange::USD::GetNaniteAssemblyPayloadDataForPrims(const UE::FUsdStage & UsdStage,const UsdToUnreal::FUsdMeshConversionOptions & Options,const UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult & TraversalResult,const FString & SkelIdentifier,const TArray<FString> & JointNames,TOptional<UE::Interchange::FNaniteAssemblyDescription> & OutNaniteAssemblyDescription)
```

[Разбор связанной реализации](symbols-0410.md#sym-409753)

Комментарий исходника

```
These functions are used by schema handlers to produce payload data of a particular type from the provided prim.
They are exposed here as they must be used by multiple schema handlers.

For more information check IInterchangeMeshPayloadInterface and InterchangeMeshPayload.h
```

<a id="sym-410031"></a>

## UE::Interchange::USD::GetNaniteAssemblyPayloadDataForPointInstancer

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 363 · prototype

```
UE_API void UE::Interchange::USD::GetNaniteAssemblyPayloadDataForPointInstancer(const UE::FUsdPrim & PointInstancerPrim,const UsdToUnreal::FUsdMeshConversionOptions & Options,const UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult & TraversalResult,const FString & SkelIdentifier,const TArray<FString> & JointNames,TOptional<UE::Interchange::FNaniteAssemblyDescription> & OutNaniteAssemblyDescription)
```

[Разбор связанной реализации](symbols-0410.md#sym-409754)

<a id="sym-410032"></a>

## UE::Interchange::USD::GetStaticMeshPayloadData

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 371 · prototype

```
UE_API bool UE::Interchange::USD::GetStaticMeshPayloadData(FString PayloadKey,UInterchangeUsdContext & UsdContext,const UsdToUnreal::FUsdMeshConversionOptions & Options,FMeshDescription & OutMeshDescription,TOptional<UE::Interchange::FNaniteAssemblyDescription> & OutNaniteAssemblyDescription)
```

[Разбор связанной реализации](symbols-0410.md#sym-409755)

<a id="sym-410033"></a>

## UE::Interchange::USD::GetCombinedTransform

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 382 · prototype

```
UE_API FTransform UE::Interchange::USD::GetCombinedTransform(const UE::FUsdPrim & Ancestor,const UE::FUsdPrim & Descendant)
```

[Разбор связанной реализации](symbols-0410.md#sym-409756)

Комментарий исходника

```
Combines all LocalTransforms from Descendant up to the Ancestor.
```

<a id="sym-410034"></a>

## UE::Interchange::USD::SetPrimPath

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 387 · prototype

```
UE_API void UE::Interchange::USD::SetPrimPath(UInterchangeBaseNode & BaseNode,const FString & PrimPath)
```

[Разбор связанной реализации](symbols-0410.md#sym-409757)

Комментарий исходника

```
Sets/Stores the PrimPath on the BaseNode
```

<a id="sym-410035"></a>

## UE::Interchange::USD::GetPrimPath

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 392 · prototype

```
UE_API FString UE::Interchange::USD::GetPrimPath(const UInterchangeBaseNode & BaseNode)
```

[Разбор связанной реализации](symbols-0410.md#sym-409758)

Комментарий исходника

```
Queries the PrimPath from the BaseNode
```

<a id="sym-410036"></a>

## UE::Interchange::USD::GetMeshPrimPath

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SchemaHandlerUtils.h, строка 397 · prototype

```
UE_API FString UE::Interchange::USD::GetMeshPrimPath(const UInterchangeBaseNode & BaseNode)
```

[Разбор связанной реализации](symbols-0410.md#sym-409759)

Комментарий исходника

```
Queries the Mesh PrimPath from the BaseNode, if it does not exist it will try to deduce form the UniqueID.
```

<a id="sym-410037"></a>

## UE::Interchange::USD::FSkeletonSchemaHandler::GetHandlerName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SkeletonSchemaHandler.h, строка 16 · prototype

```
UE_API const FString & UE::Interchange::USD::FSkeletonSchemaHandler::GetHandlerName() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409766)

<a id="sym-410038"></a>

## UE::Interchange::USD::FSkeletonSchemaHandler::GetTargetSchemaName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SkeletonSchemaHandler.h, строка 18 · prototype

```
UE_API const FString & UE::Interchange::USD::FSkeletonSchemaHandler::GetTargetSchemaName() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409767)

<a id="sym-410039"></a>

## UE::Interchange::USD::FSkeletonSchemaHandler::CanBeCollapsed

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SkeletonSchemaHandler.h, строка 20 · prototype

```
UE_API TOptional<bool> UE::Interchange::USD::FSkeletonSchemaHandler::CanBeCollapsed(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0410.md#sym-409768)

<a id="sym-410040"></a>

## UE::Interchange::USD::FSkeletonSchemaHandler::CollapsesChildren

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SkeletonSchemaHandler.h, строка 22 · prototype

```
UE_API TOptional<bool> UE::Interchange::USD::FSkeletonSchemaHandler::CollapsesChildren(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0410.md#sym-409769)

<a id="sym-410041"></a>

## UE::Interchange::USD::FSkeletonSchemaHandler::OnTranslate

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SkeletonSchemaHandler.h, строка 24 · prototype

```
UE_API bool UE::Interchange::USD::FSkeletonSchemaHandler::OnTranslate(const UE::FUsdPrim & Prim,FTraversalInfo & TraversalInfo,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409770)

<a id="sym-410042"></a>

## UE::Interchange::USD::FSkeletonSchemaHandler::OnGetAnimationPayloadData

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SkeletonSchemaHandler.h, строка 31 · prototype

```
UE_API bool UE::Interchange::USD::FSkeletonSchemaHandler::OnGetAnimationPayloadData(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries,UInterchangeUsdContext & UsdContext,TArray<UE::Interchange::FAnimationPayloadData> & InOutPayloadData)
```

[Разбор связанной реализации](symbols-0410.md#sym-409771)

<a id="sym-410043"></a>

## UE::Interchange::USD::FSpatialAudioSchemaHandler::GetHandlerName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SpatialAudioSchemaHandler.h, строка 16 · prototype

```
UE_API const FString & UE::Interchange::USD::FSpatialAudioSchemaHandler::GetHandlerName() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409774)

<a id="sym-410044"></a>

## UE::Interchange::USD::FSpatialAudioSchemaHandler::GetTargetSchemaName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SpatialAudioSchemaHandler.h, строка 18 · prototype

```
UE_API const FString & UE::Interchange::USD::FSpatialAudioSchemaHandler::GetTargetSchemaName() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409775)

<a id="sym-410045"></a>

## UE::Interchange::USD::FSpatialAudioSchemaHandler::CanBeCollapsed

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SpatialAudioSchemaHandler.h, строка 20 · prototype

```
UE_API TOptional<bool> UE::Interchange::USD::FSpatialAudioSchemaHandler::CanBeCollapsed(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0410.md#sym-409776)

<a id="sym-410046"></a>

## UE::Interchange::USD::FSpatialAudioSchemaHandler::CollapsesChildren

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SpatialAudioSchemaHandler.h, строка 22 · prototype

```
UE_API TOptional<bool> UE::Interchange::USD::FSpatialAudioSchemaHandler::CollapsesChildren(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0410.md#sym-409777)

<a id="sym-410047"></a>

## UE::Interchange::USD::FSpatialAudioSchemaHandler::OnTranslate

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SpatialAudioSchemaHandler.h, строка 24 · prototype

```
UE_API bool UE::Interchange::USD::FSpatialAudioSchemaHandler::OnTranslate(const UE::FUsdPrim & Prim,FTraversalInfo & TraversalInfo,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409778)

<a id="sym-410048"></a>

## UE::Interchange::USD::FSpatialAudioSchemaHandler::OnGetAudioPayloadData

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/SpatialAudioSchemaHandler.h, строка 31 · prototype

```
UE_API bool UE::Interchange::USD::FSpatialAudioSchemaHandler::OnGetAudioPayloadData(const FString & PayloadKey,UInterchangeUsdContext & UsdContext,TOptional<UE::Interchange::FInterchangeAudioPayloadData> & InOutPayloadData)
```

[Разбор связанной реализации](symbols-0410.md#sym-409779)

<a id="sym-410049"></a>

## UE::Interchange::USD::FUniversalMaterialSchemaHandler::GetHandlerName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UniversalMaterialSchemaHandler.h, строка 16 · prototype

```
UE_API const FString & UE::Interchange::USD::FUniversalMaterialSchemaHandler::GetHandlerName() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409790)

<a id="sym-410050"></a>

## UE::Interchange::USD::FUniversalMaterialSchemaHandler::GetDefaultRenderContexts

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UniversalMaterialSchemaHandler.h, строка 18 · prototype

```
UE_API const TArray<FString> & UE::Interchange::USD::FUniversalMaterialSchemaHandler::GetDefaultRenderContexts() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409791)

<a id="sym-410051"></a>

## UE::Interchange::USD::FUniversalMaterialSchemaHandler::AllowCustomRenderContexts

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UniversalMaterialSchemaHandler.h, строка 20 · prototype

```
UE_API bool UE::Interchange::USD::FUniversalMaterialSchemaHandler::AllowCustomRenderContexts() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409792)

<a id="sym-410052"></a>

## UE::Interchange::USD::FUniversalMaterialSchemaHandler::CanBeCollapsed

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UniversalMaterialSchemaHandler.h, строка 22 · prototype

```
UE_API TOptional<bool> UE::Interchange::USD::FUniversalMaterialSchemaHandler::CanBeCollapsed(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0410.md#sym-409793)

<a id="sym-410053"></a>

## UE::Interchange::USD::FUniversalMaterialSchemaHandler::CollapsesChildren

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UniversalMaterialSchemaHandler.h, строка 24 · prototype

```
UE_API TOptional<bool> UE::Interchange::USD::FUniversalMaterialSchemaHandler::CollapsesChildren(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0410.md#sym-409794)

<a id="sym-410054"></a>

## UE::Interchange::USD::FUniversalMaterialSchemaHandler::OnTranslate

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UniversalMaterialSchemaHandler.h, строка 26 · prototype

```
UE_API bool UE::Interchange::USD::FUniversalMaterialSchemaHandler::OnTranslate(const UE::FUsdPrim & Prim,FTraversalInfo & TraversalInfo,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409795)

<a id="sym-410055"></a>

## UE::Interchange::USD::FUniversalMaterialSchemaHandler::OnGetTexturePayloadData

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UniversalMaterialSchemaHandler.h, строка 33 · prototype

```
UE_API bool UE::Interchange::USD::FUniversalMaterialSchemaHandler::OnGetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath,UInterchangeUsdContext & UsdContext,TOptional<UE::Interchange::FImportImage> & InOutPayloadData)
```

[Разбор связанной реализации](symbols-0410.md#sym-409796)

<a id="sym-410056"></a>

## UE::Interchange::USD::FUniversalMaterialSchemaHandler::OnGetBlockedTexturePayloadData

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UniversalMaterialSchemaHandler.h, строка 40 · prototype

```
UE_API bool UE::Interchange::USD::FUniversalMaterialSchemaHandler::OnGetBlockedTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath,UInterchangeUsdContext & UsdContext,TOptional<UE::Interchange::FImportBlockedImage> & InOutPayloadData)
```

[Разбор связанной реализации](symbols-0410.md#sym-409797)

<a id="sym-410057"></a>

## UE::Interchange::USD::FUnrealMaterialSchemaHandler::GetHandlerName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UnrealMaterialSchemaHandler.h, строка 16 · prototype

```
UE_API const FString & UE::Interchange::USD::FUnrealMaterialSchemaHandler::GetHandlerName() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409798)

<a id="sym-410058"></a>

## UE::Interchange::USD::FUnrealMaterialSchemaHandler::GetDefaultRenderContexts

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UnrealMaterialSchemaHandler.h, строка 18 · prototype

```
UE_API const TArray<FString> & UE::Interchange::USD::FUnrealMaterialSchemaHandler::GetDefaultRenderContexts() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409799)

<a id="sym-410059"></a>

## UE::Interchange::USD::FUnrealMaterialSchemaHandler::OnTranslate

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/UnrealMaterialSchemaHandler.h, строка 20 · prototype

```
UE_API bool UE::Interchange::USD::FUnrealMaterialSchemaHandler::OnTranslate(const UE::FUsdPrim & Prim,FTraversalInfo & TraversalInfo,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409800)

<a id="sym-410060"></a>

## UE::Interchange::USD::FVolumeSchemaHandler::GetHandlerName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/VolumeSchemaHandler.h, строка 24 · prototype

```
UE_API const FString & UE::Interchange::USD::FVolumeSchemaHandler::GetHandlerName() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409811)

<a id="sym-410061"></a>

## UE::Interchange::USD::FVolumeSchemaHandler::GetTargetSchemaName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/VolumeSchemaHandler.h, строка 26 · prototype

```
UE_API const FString & UE::Interchange::USD::FVolumeSchemaHandler::GetTargetSchemaName() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409812)

<a id="sym-410062"></a>

## UE::Interchange::USD::FVolumeSchemaHandler::CanBeCollapsed

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/VolumeSchemaHandler.h, строка 28 · prototype

```
UE_API TOptional<bool> UE::Interchange::USD::FVolumeSchemaHandler::CanBeCollapsed(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0410.md#sym-409813)

<a id="sym-410063"></a>

## UE::Interchange::USD::FVolumeSchemaHandler::CollapsesChildren

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/VolumeSchemaHandler.h, строка 30 · prototype

```
UE_API TOptional<bool> UE::Interchange::USD::FVolumeSchemaHandler::CollapsesChildren(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0410.md#sym-409814)

<a id="sym-410064"></a>

## UE::Interchange::USD::FVolumeSchemaHandler::OnTranslate

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/VolumeSchemaHandler.h, строка 32 · prototype

```
UE_API bool UE::Interchange::USD::FVolumeSchemaHandler::OnTranslate(const UE::FUsdPrim & Prim,FTraversalInfo & TraversalInfo,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409815)

<a id="sym-410065"></a>

## UE::Interchange::USD::FVolumeSchemaHandler::OnGetVolumePayloadData

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/VolumeSchemaHandler.h, строка 39 · prototype

```
UE_API bool UE::Interchange::USD::FVolumeSchemaHandler::OnGetVolumePayloadData(const UE::Interchange::FVolumePayloadKey & PayloadKey,UInterchangeUsdContext & UsdContext,TOptional<UE::Interchange::FVolumePayloadData> & InOutPayloadData)
```

[Разбор связанной реализации](symbols-0410.md#sym-409816)

<a id="sym-410066"></a>

## UE::Interchange::USD::FVolumeSchemaHandler::OnGetAnimationPayloadData

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/VolumeSchemaHandler.h, строка 45 · prototype

```
UE_API bool UE::Interchange::USD::FVolumeSchemaHandler::OnGetAnimationPayloadData(const TArray<UE::Interchange::FAnimationPayloadQuery> & PayloadQueries,UInterchangeUsdContext & UsdContext,TArray<UE::Interchange::FAnimationPayloadData> & InOutPayloadData)
```

[Разбор связанной реализации](symbols-0410.md#sym-409817)

<a id="sym-410067"></a>

## UE::Interchange::USD::FXformableSchemaHandler::GetHandlerName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/XformableSchemaHandler.h, строка 16 · prototype

```
UE_API const FString & UE::Interchange::USD::FXformableSchemaHandler::GetHandlerName() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409820)

<a id="sym-410068"></a>

## UE::Interchange::USD::FXformableSchemaHandler::GetTargetSchemaName

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/XformableSchemaHandler.h, строка 18 · prototype

```
UE_API const FString & UE::Interchange::USD::FXformableSchemaHandler::GetTargetSchemaName() const
```

[Разбор связанной реализации](symbols-0410.md#sym-409821)

<a id="sym-410069"></a>

## UE::Interchange::USD::FXformableSchemaHandler::OnTranslate

Plugins/Interchange/Extensions/OpenUSD/Source/Import/Public/SchemaHandlers/XformableSchemaHandler.h, строка 20 · prototype

```
UE_API bool UE::Interchange::USD::FXformableSchemaHandler::OnTranslate(const UE::FUsdPrim & Prim,FTraversalInfo & TraversalInfo,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0410.md#sym-409822)

<a id="sym-410070"></a>

## FInterchangeOpenUSDChaosClothAssetImportModule::StartupModule

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothAssetImportModule.cpp, строка 24 · function

```
void FInterchangeOpenUSDChaosClothAssetImportModule::StartupModule()
```

AST · строки 24–116

```
26 Объявляет — using namespace UE::Interchange;
27 Объявляет — using namespace UE::Interchange::USD;
29 Ветка препроцессора — #if USE_USD_SDK
31   Вызывает FModuleManager::LoadModuleChecked<FInterchangeOpenUSDImportModule>("InterchangeOpenUSDImport")
32   Вызывает FModuleManager::LoadModuleChecked<FInterchangeChaosClothAssetImportModule>("InterchangeChaosClothAssetImport")
33   Вызывает FModuleManager::LoadModuleChecked<IInterchangePipelinesModule>("InterchangePipelines")
38   Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
39   Вызывает InterchangeManager.RegisterTranslator(UInterchangeUSDTranslator::StaticClass())
41   Записывает в RegisteredHandlerName значение FSchemaHandlerRegistry::Register<FInterchangeOpenUSDChaosClothAssetRootSchemaHandler>()
43   Объявляет — const static TSoftClassPtr<UInterchangeTranslatorBase> UsdTranslatorPath = TSoftClassPtr<UInterchangeTranslatorBase>( UInterchangeUSDTranslator::StaticClass() );
46   Объявляет — const static FSoftObjectPath DefaultGraphPath{TEXT("/InterchangeOpenUSDChaosClothAsset/OpenUSDDefaultDataflowGraph.OpenUSDDefaultDataflowGraph")};
47   Объявляет — const static FSoftObjectPath DefaultChaosClothPipelinePath{TEXT("/InterchangeOpenUSDChaosClothAsset/ChaosClothAssetPipeline.ChaosClothAssetPipeline")};
48   Объявляет — const static FSoftObjectPath DefaultOpenUSDChaosClothAssetPipelinePath{TEXT("/InterchangeOpenUSDChaosClothAsset/OpenUSDChaosClothAssetPipeline.OpenUSDChaosClothAssetPipeline")};
52   Если (UInterchangeProjectSettings* ProjectSettings = GetMutableDefault<UInterchangeProjectSettings>())
54     Объявляет — auto EnsurePipelineRegistered = [](FInterchangePipelineStack& Stack) { for (FInterchangeTranslatorPipelines& PerTranslatorPipeline : Stack.PerTranslatorPipelines) { if (PerTranslatorPipeline.Translator != UsdTranslatorPath) { continue; } int32 ChaosClothPipelineIndex = INDEX_NONE; int32 OpenUSDChaosClothAssetPipelineIndex = INDEX_NONE; int32 BasePipelineIndex = INDEX_NONE; for (int32 Index = 0; Index < PerTranslatorPipeline.Pipelines.Num(); ++Index) { const FSoftObjectPath& PipelinePath = PerTranslatorPipeline.Pipelines[Index]; UInterchangePipelineBase* Pipeline = Cast<UInterchangePipelineBase>(PipelinePath.TryLoad()); if (Cast<UInterchangeChaosClothAssetPipeline>(Pipeline)) { ChaosClothPipelineIndex = Index; } else if (Cast<UInterchangeOpenUSDChaosClothAssetPipeline>(Pipeline)) { OpenUSDChaosClothAssetPipelineIndex = Index; } else if (Cast<UInterchangeGenericAssetsPipeline>(Pipeline) || Cast<UInterchangeUsdPipeline>(Pipeline)) { BasePipelineIndex = Index; } } // Add our pipelines if they are not part of the stack already. If they are in the stack, let's presume the
				// user is manually doing something and not interfere
				//
				// Ideally we would have returned here, but currently it's still possible to have multiple // PerTranslatorPipeline entries for the same translator within the same stack, so let's try patching them all if (ChaosClothPipelineIndex == INDEX_NONE) { PerTranslatorPipeline.Pipelines.Insert(DefaultChaosClothPipelinePath, BasePipelineIndex + 1); ChaosClothPipelineIndex = BasePipelineIndex + 1; } if (OpenUSDChaosClothAssetPipelineIndex == INDEX_NONE) { PerTranslatorPipeline.Pipelines.Insert(DefaultOpenUSDChaosClothAssetPipelinePath, ChaosClothPipelineIndex + 1); } } };
103     Объявляет — const FName AssetsKey = TEXT("Assets");
104     Если (ProjectSettings->ContentImportSettings.PipelineStacks.Contains(AssetsKey))
106       Вызывает EnsurePipelineRegistered(ProjectSettings->ContentImportSettings.PipelineStacks[AssetsKey])
109     Объявляет — const FName SceneKey = TEXT("Scene");
110     Если (ProjectSettings->SceneImportSettings.PipelineStacks.Contains(SceneKey))
112       Вызывает EnsurePipelineRegistered(ProjectSettings->SceneImportSettings.PipelineStacks[SceneKey])
```

<a id="sym-410071"></a>

## FInterchangeOpenUSDChaosClothAssetImportModule::StartupModule::__anon5f7c46150102

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothAssetImportModule.cpp, строка 55 · function

```
FInterchangeOpenUSDChaosClothAssetImportModule::StartupModule::__anon5f7c46150102(FInterchangePipelineStack& Stack)
```

Лямбда AST · строки 55–101

```
54 Захват лямбды — []
56 Перебор — for (FInterchangeTranslatorPipelines& PerTranslatorPipeline : Stack.PerTranslatorPipelines)
58   Если (PerTranslatorPipeline.Translator != UsdTranslatorPath)
60     Переходит к следующей итерации — continue;
63   Объявляет — int32 ChaosClothPipelineIndex = INDEX_NONE;
64   Объявляет — int32 OpenUSDChaosClothAssetPipelineIndex = INDEX_NONE;
65   Объявляет — int32 BasePipelineIndex = INDEX_NONE;
66   Цикл — for (int32 Index = 0; Index < PerTranslatorPipeline.Pipelines.Num(); ++Index)
68     Объявляет — const FSoftObjectPath& PipelinePath = PerTranslatorPipeline.Pipelines[Index];
70     Объявляет — UInterchangePipelineBase* Pipeline = Cast<UInterchangePipelineBase>(PipelinePath.TryLoad());
71     Если (Cast<UInterchangeChaosClothAssetPipeline>(Pipeline))
73       Записывает в ChaosClothPipelineIndex значение Index
75     Иначе
75       Если (Cast<UInterchangeOpenUSDChaosClothAssetPipeline>(Pipeline))
77         Записывает в OpenUSDChaosClothAssetPipelineIndex значение Index
79       Иначе
79         Если (Cast<UInterchangeGenericAssetsPipeline>(Pipeline) || Cast<UInterchangeUsdPipeline>(Pipeline))
81           Записывает в BasePipelineIndex значение Index
90   Если (ChaosClothPipelineIndex == INDEX_NONE)
92     Вызывает PerTranslatorPipeline.Pipelines.Insert(DefaultChaosClothPipelinePath, BasePipelineIndex + 1)
93     Записывает в ChaosClothPipelineIndex значение BasePipelineIndex + 1
96   Если (OpenUSDChaosClothAssetPipelineIndex == INDEX_NONE)
98     Вызывает PerTranslatorPipeline.Pipelines.Insert(DefaultOpenUSDChaosClothAssetPipelinePath, ChaosClothPipelineIndex + 1)
```

<a id="sym-410072"></a>

## FInterchangeOpenUSDChaosClothAssetImportModule::ShutdownModule

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothAssetImportModule.cpp, строка 118 · function

```
void FInterchangeOpenUSDChaosClothAssetImportModule::ShutdownModule()
```

AST · строки 118–126

```
120 Объявляет — using namespace UE::Interchange;
121 Объявляет — using namespace UE::Interchange::USD;
123 Ветка препроцессора — #if USE_USD_SDK
124   Вызывает FSchemaHandlerRegistry::Unregister(RegisteredHandlerName)
```

<a id="sym-410073"></a>

## UInterchangeOpenUSDChaosClothAssetPipeline::GetPipelineCategory

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothAssetPipeline.cpp, строка 16 · function

```
FString UInterchangeOpenUSDChaosClothAssetPipeline::GetPipelineCategory(UClass * AssetClass)
```

Возвращает результат TEXT с аргументами "Physics". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXT("Physics")
```

<a id="sym-410074"></a>

## UInterchangeOpenUSDChaosClothAssetPipeline::ExecutePipeline

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothAssetPipeline.cpp, строка 21 · function

```
void UInterchangeOpenUSDChaosClothAssetPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * InBaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

AST · строки 21–123

```
27 Объявляет — using namespace UE::Interchange;
29 Объявляет — const UUsdProjectSettings* UsdProjectSettings = GetDefault<UUsdProjectSettings>();
30 Если (!UsdProjectSettings)
32   Завершает вызов без значения
35 Объявляет — const FString SubstratePreviewSurfaceMaterial = UsdProjectSettings->ReferenceSubstratePreviewSurfaceMaterial.ToString();
38 Объявляет — TMap<FString, FString> OldToNewMaterial = { {UsdProjectSettings->ReferencePreviewSurfaceMaterial.ToString(), PreviewSurfaceMaterialReplacement.ToString()}, {UsdProjectSettings->ReferencePreviewSurfaceTranslucentMaterial.ToString(), PreviewSurfaceTranslucentMaterialReplacement.ToString()}, {UsdProjectSettings->ReferencePreviewSurfaceTwoSidedMaterial.ToString(), PreviewSurfaceTwoSidedMaterialReplacement.ToString()}, {UsdProjectSettings->ReferencePreviewSurfaceTranslucentTwoSidedMaterial.ToString(), PreviewSurfaceTranslucentTwoSidedMaterialReplacement.ToString()}, {SubstratePreviewSurfaceMaterial, PreviewSurfaceMaterialReplacement.ToString()}, {UsdProjectSettings->ReferenceDisplayColorMaterial.ToString(), DisplayColorMaterialReplacement.ToString()} };
52 Вызывает InBaseNodeContainer->IterateNodesOfType<UInterchangeChaosClothAssetFactoryNode>( [&OldToNewMaterial, &SubstratePreviewSurfaceMaterial, this, InBaseNodeContainer](const FString& NodeUid, UInterchangeChaosClothAssetFactoryNode* Node) { // We presume the cloth factory node will declare the materials it will use as factory dependencies, and we'll search through there.
			// We could add some user attribute or tag of some kind but doing this should be simpler for now, and hopefully we can at some point
			// just remove the need to swap parent materials like this anyway?
			TSet<FString> FactoryNodeUids = Node->GetFactoryDependencies();
			for (const FString& FactoryNodeUid : FactoryNodeUids)
			{
				UInterchangeMaterialInstanceFactoryNode* MaterialFactoryNode = Cast<UInterchangeMaterialInstanceFactoryNode>(
					InBaseNodeContainer->GetFactoryNode(FactoryNodeUid)
				);
				if (!MaterialFactoryNode)
				{
					continue;
				}

				FString CustomParentPath;
				if (MaterialFactoryNode->GetCustomParent(CustomParentPath))
				{
					// The USD pipeline will do its own material remapping in case substrate is enabled. Unfortunately in that case
					// it remaps to the same parent material, and uses the material factory node's properties to control twosided vs translucent. // This means that if we're looking at one of those materials we have to watch out for those properties too and remap // our reference material manually if (CustomParentPath == SubstratePreviewSurfaceMaterial) { bool bIsTranslucent = false; if (TEnumAsByte<EBlendMode> BlendMode; MaterialFactoryNode->GetCustomBlendMode(BlendMode) && BlendMode == EBlendMode::BLEND_TranslucentGreyTransmittance) { bIsTranslucent = true; MaterialFactoryNode->SetCustomBlendMode(EBlendMode::BLEND_Opaque); // Clear the blend mode override as our material // instance will already cover it } bool bIsTwoSided = false; if (MaterialFactoryNode->GetCustomTwoSided(bIsTwoSided) && bIsTwoSided) { bIsTwoSided = true; MaterialFactoryNode->SetCustomTwoSided(false); // Clear the value from the node as our different reference material // will already handle it } if (bIsTwoSided && bIsTranslucent) { MaterialFactoryNode->SetCustomParent(PreviewSurfaceTranslucentTwoSidedMaterialReplacement.ToString()); } else if (bIsTwoSided) { MaterialFactoryNode->SetCustomParent(PreviewSurfaceTwoSidedMaterialReplacement.ToString()); } else if (bIsTranslucent) { MaterialFactoryNode->SetCustomParent(PreviewSurfaceTranslucentMaterialReplacement.ToString()); } else { MaterialFactoryNode->SetCustomParent(PreviewSurfaceMaterialReplacement.ToString()); } } else if (FString* ReplacementPath = OldToNewMaterial.Find(CustomParentPath)) { MaterialFactoryNode->SetCustomParent(*ReplacementPath); } } } } )
```

<a id="sym-410075"></a>

## UInterchangeOpenUSDChaosClothAssetPipeline::ExecutePipeline::__anonbd1abaea0102

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothAssetPipeline.cpp, строка 57 · function

```
UInterchangeOpenUSDChaosClothAssetPipeline::ExecutePipeline::__anonbd1abaea0102(const FString& NodeUid, UInterchangeChaosClothAssetFactoryNode* Node)
```

Лямбда AST · строки 57–121

```
53 Захват лямбды — [&OldToNewMaterial, &SubstratePreviewSurfaceMaterial, this, InBaseNodeContainer]
61 Объявляет — TSet<FString> FactoryNodeUids = Node->GetFactoryDependencies();
62 Перебор — for (const FString& FactoryNodeUid : FactoryNodeUids)
64   Объявляет — UInterchangeMaterialInstanceFactoryNode* MaterialFactoryNode = Cast<UInterchangeMaterialInstanceFactoryNode>( InBaseNodeContainer->GetFactoryNode(FactoryNodeUid) );
67   Если (!MaterialFactoryNode)
69     Переходит к следующей итерации — continue;
72   Объявляет — FString CustomParentPath;
73   Если (MaterialFactoryNode->GetCustomParent(CustomParentPath))
79     Если (CustomParentPath == SubstratePreviewSurfaceMaterial)
81       Объявляет — bool bIsTranslucent = false;
82       Если (TEnumAsByte<EBlendMode> BlendMode; MaterialFactoryNode->GetCustomBlendMode(BlendMode) && BlendMode == EBlendMode::BLEND_TranslucentGreyTransmittance)
85         Записывает в bIsTranslucent значение true
86         Вызывает MaterialFactoryNode->SetCustomBlendMode(EBlendMode::BLEND_Opaque)
90       Объявляет — bool bIsTwoSided = false;
91       Если (MaterialFactoryNode->GetCustomTwoSided(bIsTwoSided) && bIsTwoSided)
93         Записывает в bIsTwoSided значение true
94         Вызывает MaterialFactoryNode->SetCustomTwoSided(false)
98       Если (bIsTwoSided && bIsTranslucent)
100         Вызывает MaterialFactoryNode->SetCustomParent(PreviewSurfaceTranslucentTwoSidedMaterialReplacement.ToString())
102       Иначе
102         Если (bIsTwoSided)
104           Вызывает MaterialFactoryNode->SetCustomParent(PreviewSurfaceTwoSidedMaterialReplacement.ToString())
106         Иначе
106           Если (bIsTranslucent)
108             Вызывает MaterialFactoryNode->SetCustomParent(PreviewSurfaceTranslucentMaterialReplacement.ToString())
110           Иначе
112             Вызывает MaterialFactoryNode->SetCustomParent(PreviewSurfaceMaterialReplacement.ToString())
115     Иначе
115       Если (FString* ReplacementPath = OldToNewMaterial.Find(CustomParentPath))
117         Вызывает MaterialFactoryNode->SetCustomParent(*ReplacementPath)
```

<a id="sym-410076"></a>

## UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::FUsdPrimAttributeAccessor

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 57 · function

```
UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::FUsdPrimAttributeAccessor(const FUsdPrim & InUsdPrim,const EUsdUpAxis UsdUpAxis=EUsdUpAxis::ZAxis)
```

AST · строки 57–61

```
58 Инициализирует — : UsdPrim(InUsdPrim) , AxesOrder(0, (UsdUpAxis == EUsdUpAxis::ZAxis) ? 1 : 2, (UsdUpAxis == EUsdUpAxis::ZAxis) ? 2 : 1)
60 Пустое тело функции.
```

<a id="sym-410077"></a>

## UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetValue

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 64 · function

```
ValueType UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetValue(const TCHAR * AttributeName,const ValueType DefaultValue=ValueType (0)) const
```

AST · строки 64–77

```
66 Если (UsdPrim.HasAttribute(AttributeName))
68   Объявляет — const FUsdAttribute UsdAttribute = UsdPrim.GetAttribute(AttributeName);
69   Если (UsdAttribute.HasValue())
71     Объявляет — FVtValue VtValue;
72     Вызывает UsdAttribute.Get(VtValue)
73     Возвращает GetValueAs<ValueType>(VtValue, DefaultValue)
76 Возвращает DefaultValue
```

<a id="sym-410078"></a>

## UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetArray

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 80 · function

```
TArray<ValueType> UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetArray(const TCHAR * AttributeName) const
```

AST · строки 80–93

```
82 Если (UsdPrim.HasAttribute(AttributeName))
84   Объявляет — const FUsdAttribute UsdAttribute = UsdPrim.GetAttribute(AttributeName);
85   Если (UsdAttribute.HasValue())
87     Объявляет — FVtValue VtValue;
88     Вызывает UsdAttribute.Get(VtValue)
89     Возвращает GetArrayAs<ValueType>(VtValue)
92 Возвращает TArray<ValueType>()
```

<a id="sym-410079"></a>

## UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetArrayValue

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 96 · function

```
ValueType UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetArrayValue(const TCHAR * AttributeName,const ValueType DefaultValue=ValueType (0),const int32 ValueIndex=0) const
```

AST · строки 96–100

```
98 Объявляет — const TArray<ValueType> Array = GetArray<ValueType>(AttributeName);
99 Возвращает Array.IsValidIndex(ValueIndex) ? Array[ValueIndex] : DefaultValue
```

<a id="sym-410080"></a>

## UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetValueAs

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 104 · function

```
ValueType UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetValueAs(const FVtValue & VtValue,const ValueType DefaultValue=ValueType (0)) const
```

AST · строки 104–108

```
106 Вызывает unimplemented()
107 Возвращает DefaultValue
```

<a id="sym-410081"></a>

## UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetArrayAs

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 111 · function

```
TArray<ValueType> UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetArrayAs(const FVtValue & VtValue) const
```

AST · строки 111–115

```
113 Вызывает unimplemented()
114 Возвращает TArray<ValueType>()
```

<a id="sym-410082"></a>

## UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetValueAs

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 122 · function

```
uint32 UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetValueAs(const FVtValue & VtValue,const uint32 DefaultValue) const
```

Границы Ctags · строки 122–126

```
124 Возвращает VtValue.GetTypeName() == TEXT("unsigned int") ? UsdUtils::GetUnderlyingValue<uint32>(VtValue).Get(DefaultValue) : DefaultValue
```

<a id="sym-410083"></a>

## UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetValueAs

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 129 · function

```
float UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetValueAs(const FVtValue & VtValue,const float DefaultValue) const
```

Границы Ctags · строки 129–132

```
131 Возвращает VtValue.GetTypeName() == TEXT("float") ? UsdUtils::GetUnderlyingValue<float>(VtValue).Get(DefaultValue) : DefaultValue
```

<a id="sym-410084"></a>

## UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetValueAs

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 135 · function

```
FVector3f UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetValueAs(const FVtValue & VtValue,const FVector3f DefaultValue) const
```

Границы Ctags · строки 135–150

```
137 Если (VtValue.GetTypeName() == TEXT("GfVec3f"))
139   Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
140   Если (UsdToUnreal::ConvertValue(VtValue, ConvertedVtValue) && !ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
142     Возвращает FVector3f( ConvertedVtValue.Entries[0][AxesOrder[0]].Get<float>(), ConvertedVtValue.Entries[0][AxesOrder[1]].Get<float>(), ConvertedVtValue.Entries[0][AxesOrder[2]].Get<float>() )
149 Возвращает DefaultValue
```

<a id="sym-410085"></a>

## UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetArrayAs

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 153 · function

```
TArray<float> UE::ClothSchemaHandler::Private::FUsdPrimAttributeAccessor::GetArrayAs(const FVtValue & VtValue) const
```

Границы Ctags · строки 153–169

```
155 Объявляет — TArray<float> Array;
156 Если (VtValue.GetTypeName() == TEXT("VtArray<float>"))
158   Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
159   Если (UsdToUnreal::ConvertValue(VtValue, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
161     Вызывает Array.Reserve(ConvertedVtValue.Entries.Num())
162     Цикл — for (int32 Index = 0; Index < ConvertedVtValue.Entries.Num(); ++Index)
164       Вызывает Array.Emplace(ConvertedVtValue.Entries[Index][0].Get<float>())
168 Возвращает Array
```

<a id="sym-410086"></a>

## UE::ClothSchemaHandler::Private::GetStringValue

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 171 · function

```
FString UE::ClothSchemaHandler::Private::GetStringValue(const FUsdAttribute & UsdAttribute)
```

AST · строки 171–180

```
173 Если (UsdAttribute.HasValue())
175   Объявляет — FVtValue Value;
176   Вызывает UsdAttribute.Get(Value)
177   Возвращает UsdUtils::Stringify(Value)
179 Возвращает FString()
```

<a id="sym-410087"></a>

## UE::ClothSchemaHandler::Private::GetIntArrayValues

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 182 · function

```
TArray<int32> UE::ClothSchemaHandler::Private::GetIntArrayValues(const FUsdAttribute & UsdAttribute)
```

AST · строки 182–201

```
184 Объявляет — using namespace UsdUtils;
185 Объявляет — TArray<int32> IntArray;
186 Если (UsdAttribute.HasValue())
188   Объявляет — FVtValue Value;
189   Вызывает UsdAttribute.Get(Value)
190   Объявляет — FConvertedVtValue ConvertedVtValue;
191   Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
193     Вызывает IntArray.Reserve(ConvertedVtValue.Entries.Num())
194     Перебор — for (const FConvertedVtValueEntry& ValueEntry : ConvertedVtValue.Entries)
196       Вызывает IntArray.Emplace(ValueEntry[0].Get<int32>())
200 Возвращает MoveTemp(IntArray)
```

<a id="sym-410088"></a>

## UE::ClothSchemaHandler::Private::ConvertClothSolverAPISchema

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 203 · function

```
bool UE::ClothSchemaHandler::Private::ConvertClothSolverAPISchema(const UE::FUsdPrim & Prim,UInterchangeBaseNode * TargetNode)
```

AST · строки 203–261

```
206 Объявляет — bool bFoundSchema = false;
207 Перебор — for (const FName& SchemaName : Prim.GetAppliedSchemas())
209   Объявляет — const static FString ClothRootAPIAndSeparator = ChaosCloth::ClothRootAPI + TEXT(":");
212   Объявляет — FString SchemaNameStr = SchemaName.ToString();
213   Объявляет — bool bHadPrefix = SchemaNameStr.RemoveFromStart(ClothRootAPIAndSeparator);
214   Если (!bHadPrefix)
216     Переходит к следующей итерации — continue;
218   Записывает в bFoundSchema значение true
221   Объявляет — const FString& InstanceName = SchemaNameStr;
224   Объявляет — const FString FullPropertyName = FString::Printf( TEXT("%s:%s:%s"), *ChaosCloth::ClothSolverAPIPropertiesPrefix, *InstanceName, *ChaosCloth::ClothSolverAPIPropertiesSuffix );
231   Объявляет — UE::FUsdRelationship Relationship = Prim.GetRelationship(*FullPropertyName);
232   Если (!Relationship)
234     Переходит к следующей итерации — continue;
237   Объявляет — TArray<UE::FSdfPath> Targets;
238   Объявляет — bool bGotTargets = Relationship.GetTargets(Targets);
239   Если (!bGotTargets)
241     Переходит к следующей итерации — continue;
244   Перебор — for (const UE::FSdfPath& Target : Targets)
246     Объявляет — UE::FUsdPrim PropertiesPrim = Prim.GetStage().GetPrimAtPath(Target);
247     Если (!PropertiesPrim)
249       Переходит к следующей итерации — continue;
255     Вызывает TranslateAPISchemaAttributes(PropertiesPrim, ChaosCloth::ChaosSolverPropertiesAPI, TargetNode)
256     Вызывает TranslateAPISchemaAttributes(PropertiesPrim, ChaosCloth::CloSolverPropertiesAPI, TargetNode)
260 Возвращает bFoundSchema
```

<a id="sym-410089"></a>

## UE::ClothSchemaHandler::Private::IsSimMesh

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 263 · function

```
bool UE::ClothSchemaHandler::Private::IsSimMesh(const UE::FUsdPrim & Prim)
```

AST · строки 263–266

```
265 Возвращает Prim && Prim.HasAPI(*ChaosCloth::SimMeshDataAPI)
```

<a id="sym-410090"></a>

## UE::ClothSchemaHandler::Private::CheckSimMeshPrimTriangles

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 268 · function

```
bool UE::ClothSchemaHandler::Private::CheckSimMeshPrimTriangles(const FUsdPrim & SimMeshPrim,FText & OutErrorText)
```

AST · строки 268–298

```
270 Объявляет — const FUsdAttribute FaceVertexCountsAttr = SimMeshPrim.GetAttribute(TEXT("faceVertexCounts"));
271 Если (!FaceVertexCountsAttr)
273   Записывает в OutErrorText значение LOCTEXT("MissingSimMeshFaceCountAttribute", "Missing simulation mesh faceVertexCounts attribute.")
275 Иначе
275   Если (FaceVertexCountsAttr.GetTypeName() != TEXT("int[]"))
277     Записывает в OutErrorText значение LOCTEXT("WrongSimMeshFaceCountTypeName", "Wrong simulation mesh faceVertexCounts type name. Needs to be 'int[]'.")
279   Иначе
281     Объявляет — bool bIsTriangleMesh = true;
282     Объявляет — const TArray<int32> FaceVertexCounts = GetIntArrayValues(FaceVertexCountsAttr);
283     Перебор — for (int32 FaceVertexCount : FaceVertexCounts)
285       Если (FaceVertexCount != 3)
287         Записывает в OutErrorText значение LOCTEXT( "WrongSimMeshFaceCount", "Wrong simulation mesh face vertex count. The simulation mesh only supports '3' for triangles." )
291         Записывает в bIsTriangleMesh значение false
292         Выходит из ближайшего цикла или switch — break;
295     Возвращает bIsTriangleMesh
297 Возвращает false
```

<a id="sym-410091"></a>

## UE::ClothSchemaHandler::Private::GetPatternGeomSubsetsFromMeshPrim

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 300 · function

```
bool UE::ClothSchemaHandler::Private::GetPatternGeomSubsetsFromMeshPrim(const FUsdPrim & MeshPrim,const FString & PatternAPI,TMap<FName,FUsdGeomSubset> & GeomSubsets,FText & OutErrorText)
```

AST · строки 300–346

```
302 Вызывает GeomSubsets.Reset()
303 Перебор — for (const FUsdPrim& MeshChildPrim : MeshPrim.GetChildren())
305   Если (MeshChildPrim.IsA(TEXT("GeomSubset")) && MeshChildPrim.HasAPI(*PatternAPI))
308     Объявляет — const FName PatternName{MeshPrim.GetName().ToString() + TEXT("__") + MeshChildPrim.GetName().ToString()};
310     Если (GeomSubsets.Contains(PatternName))
312       Записывает в OutErrorText значение FText::Format(LOCTEXT("DuplicatePatternGeomSubsetName", "Duplicate pattern name for GeomSubset '{0}'. The name needs to be unique."), FText::FromString(MeshChildPrim.GetPrimPath().GetString()))
313       Возвращает false
316     Объявляет — const FUsdGeomSubset GeomSubset{MeshChildPrim};
319     Объявляет — const FUsdAttribute FamilyNameAttr = GeomSubset.GetFamilyNameAttr();
320     Если (GetStringValue(FamilyNameAttr) != TEXT("pattern"))
322       Записывает в OutErrorText значение FText::Format(LOCTEXT("WrongPatternGeomSubsetFamilyName", "Wrong pattern family name for GeomSubset '{0}'. Needs to be 'pattern'."), FText::FromString(MeshChildPrim.GetPrimPath().GetString()))
323       Возвращает false
327     Объявляет — const FUsdAttribute ElementTypeAttr = GeomSubset.GetElementTypeAttr();
328     Если (GetStringValue(ElementTypeAttr) != TEXT("face"))
330       Записывает в OutErrorText значение FText::Format(LOCTEXT("WrongPatternGeomSubsetType", "Wrong pattern type for GeomSubset '{0}'. Needs to be 'face'."), FText::FromString(MeshChildPrim.GetPrimPath().GetString()))
331       Возвращает false
335     Объявляет — const FUsdAttribute IndicesAttr = GeomSubset.GetIndicesAttr();
336     Если (IndicesAttr.GetTypeName() != TEXT("int[]"))
338       Записывает в OutErrorText значение FText::Format(LOCTEXT("WrongPatternGeomSubsetIndexType", "Wrong pattern index type for GeomSubset '{0}'. Needs to be 'int[]'."), FText::FromString(MeshChildPrim.GetPrimPath().GetString()))
339       Возвращает false
342     Вызывает GeomSubsets.Emplace(PatternName, GeomSubset)
345 Возвращает true
```

<a id="sym-410092"></a>

## UE::ClothSchemaHandler::Private::AddPatternsFromMeshPrim

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 348 · function

```
bool UE::ClothSchemaHandler::Private::AddPatternsFromMeshPrim(const FUsdPrim & MeshPrim,const FString & PatternAPI,TMap<FName,TSet<int32>> & Patterns,FText & OutErrorText,int32 Offset=0)
```

AST · строки 348–375

```
350 Объявляет — TMap<FName, FUsdGeomSubset> GeomSubsets;
351 Если (GetPatternGeomSubsetsFromMeshPrim(MeshPrim, PatternAPI, GeomSubsets, OutErrorText))
353   Перебор — for (const TPair<FName, FUsdGeomSubset>& GeomSubset : GeomSubsets)
356     Объявляет — const FUsdAttribute IndicesAttr = GeomSubset.Value.GetIndicesAttr();
357     Если (IndicesAttr.GetTypeName() != TEXT("int[]"))
359       Записывает в OutErrorText значение FText::Format(LOCTEXT("WrongPatternGeomSubsetIndexType", "Wrong pattern index type for GeomSubset '{0}'. Needs to be 'int[]'."), FText::FromString(GeomSubset.Value.GetPrim().GetPrimPath().GetString()))
360       Возвращает false
362     Объявляет — TArray<int32> Indices = GetIntArrayValues(IndicesAttr);
363     Если (Offset)
365       Перебор — for (int32& Index : Indices)
367         Обновляет Index операцией += с Offset
370     Вызывает Patterns.Emplace(GeomSubset.Key, MoveTemp(Indices))
372   Возвращает true
374 Возвращает false
```

<a id="sym-410093"></a>

## UE::ClothSchemaHandler::Private::ImportPatternsFromSimMeshPrim

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 377 · function

```
bool UE::ClothSchemaHandler::Private::ImportPatternsFromSimMeshPrim(const FUsdPrim & SimMeshPrim,TMap<FName,TSet<int32>> & Patterns,FText & OutErrorText)
```

AST · строки 377–383

```
379 Объявляет — using namespace UE::Interchange::USD::ChaosCloth;
381 Вызывает Patterns.Reset()
382 Возвращает AddPatternsFromMeshPrim(SimMeshPrim, SimPatternAPI, Patterns, OutErrorText)
```

<a id="sym-410094"></a>

## UE::ClothSchemaHandler::Private::ImportSewingsFromSimMeshPrim

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 385 · function

```
bool UE::ClothSchemaHandler::Private::ImportSewingsFromSimMeshPrim(const FUsdPrim & SimMeshPrim,TMap<FName,TSet<FIntVector2>> & Sewings,FText & OutErrorText)
```

AST · строки 385–445

```
387 Объявляет — using namespace UE::Interchange::USD::ChaosCloth;
389 Вызывает Sewings.Reset()
390 Перебор — for (const FUsdPrim& SimMeshChildPrim : SimMeshPrim.GetChildren())
392   Если (SimMeshChildPrim.IsA(TEXT("GeomSubset")) && SimMeshChildPrim.HasAPI(*SewingAPI))
394     Объявляет — const FUsdGeomSubset GeomSubset(SimMeshChildPrim);
397     Объявляет — const FUsdAttribute FamilyNameAttr = GeomSubset.GetFamilyNameAttr();
398     Если (GetStringValue(FamilyNameAttr) != TEXT("sewing"))
400       Записывает в OutErrorText значение LOCTEXT("WrongSewingGeomSubsetFamilyName", "Wrong sewing GeomSubset family name. Needs to be 'sewing'.")
401       Возвращает false
405     Объявляет — const FUsdAttribute ElementTypeAttr = GeomSubset.GetElementTypeAttr();
406     Если (GetStringValue(ElementTypeAttr) != TEXT("edge"))
408       Записывает в OutErrorText значение LOCTEXT("WrongSewingGeomSubsetType", "Wrong sewing GeomSubset type. Needs to be edge.")
409       Возвращает false
413     Объявляет — const FUsdAttribute IndicesAttr = GeomSubset.GetIndicesAttr();
414     Если (IndicesAttr.GetTypeName() != TEXT("int[]"))
416       Записывает в OutErrorText значение LOCTEXT("WrongSewingGeomSubsetIndexType", "Wrong sewing GeomSubset index type. Needs to be int[].")
417       Возвращает false
420     Если (Sewings.Contains(SimMeshChildPrim.GetName()))
422       Записывает в OutErrorText значение LOCTEXT("DuplicateSewingGeomSubsetName", "Duplicate sewing GeomSubset name. The name needs to be unique.")
423       Возвращает false
426     Объявляет — const TArray<int32> IntArrayValues = GetIntArrayValues(IndicesAttr);
427     Объявляет — const int32 NumStitches = IntArrayValues.Num() / 2;
428     Если (NumStitches * 2 != IntArrayValues.Num())
430       Записывает в OutErrorText значение LOCTEXT("OddSewingGeomSubsetIndices", "Odd number of indices for the sewing edges.")
431       Возвращает false
434     Объявляет — TSet<FIntVector2>& Stitches = Sewings.Emplace(SimMeshChildPrim.GetName());
435     Вызывает Stitches.Reserve(NumStitches)
436     Цикл — for (int32 Index = 0; Index < NumStitches; ++Index)
438       Объявляет — const int32 Index0 = IntArrayValues[Index * 2];
439       Объявляет — const int32 Index1 = IntArrayValues[Index * 2 + 1];
440       Вызывает Stitches.Emplace(Index0 <= Index1 ? FIntVector2(Index0, Index1) : FIntVector2(Index1, Index0))
444 Возвращает true
```

<a id="sym-410095"></a>

## UE::ClothSchemaHandler::Private::ImportSpringsFromSimMeshPrim

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 447 · function

```
bool UE::ClothSchemaHandler::Private::ImportSpringsFromSimMeshPrim(const FUsdPrim & SimMeshPrim,FManagedArrayCollection & OutSimulationCollection,FText & OutErrorText)
```

AST с фрагментами · строки 447–585

```
452 Объявляет — using namespace ::Chaos::Softs;
453 Объявляет — using namespace UE::Interchange::USD::ChaosCloth;
455 Объявляет — const TSharedRef<FManagedArrayCollection> SimulationCollection = MakeShared<FManagedArrayCollection>(MoveTemp(OutSimulationCollection));
456 Операция — ON_SCOPE_EXIT { OutSimulationCollection = MoveTemp(*SimulationCollection); }
461 Объявляет — TOptional<FEmbeddedSpringConstraintFacade> SpringConstraintFacade;
462 Объявляет — TOptional<FCollectionPropertyMutableFacade> PropertyFacade;
464 Перебор — for (const FUsdPrim& SimMeshChildPrim : SimMeshPrim.GetChildren())
466   Если (SimMeshChildPrim.IsA(TEXT("GeomSubset")) && SimMeshChildPrim.HasAPI(*SpringAPI))
468     Объявляет — const FUsdGeomSubset GeomSubset(SimMeshChildPrim);
471     Объявляет — const FUsdAttribute FamilyNameAttr = GeomSubset.GetFamilyNameAttr();
472     Если (GetStringValue(FamilyNameAttr) != TEXT("spring"))
474       Записывает в OutErrorText значение LOCTEXT("WrongSpringGeomSubsetFamilyName", "Wrong spring GeomSubset family name. Needs to be 'spring'.")
475       Возвращает false
479     Объявляет — const FUsdAttribute ElementTypeAttr = GeomSubset.GetElementTypeAttr();
480     Если (GetStringValue(ElementTypeAttr) != TEXT("edge"))
482       Записывает в OutErrorText значение LOCTEXT("WrongSpringGeomSubsetType", "Wrong spring GeomSubset type. Needs to be edge.")
483       Возвращает false
487     Объявляет — const FUsdAttribute IndicesAttr = GeomSubset.GetIndicesAttr();
488     Если (IndicesAttr.GetTypeName() != TEXT("int[]"))
490       Записывает в OutErrorText значение LOCTEXT("WrongSpringGeomSubsetIndexType", "Wrong spring GeomSubset index type. Needs to be int[].")
491       Возвращает false
494     Объявляет — const TArray<int32> IntArrayValues = GetIntArrayValues(IndicesAttr);
495     Объявляет — const int32 NumSprings = IntArrayValues.Num() / 2;
496     Если (NumSprings * 2 != IntArrayValues.Num())
498       Записывает в OutErrorText значение LOCTEXT("OddSpringGeomSubsetIndices", "Odd number of indices for the spring edges.")
499       Возвращает false
502     Если (NumSprings)
505       Объявляет — FUsdPrimAttributeAccessor UsdPrimAttributeAccessor(SimMeshChildPrim);
506       Объявляет — const TArray<float> RestLengths = UsdPrimAttributeAccessor.GetArray<float>(TEXT("primvars:restLength"));
507       Если (RestLengths.Num() != NumSprings)
509         Записывает в OutErrorText значение LOCTEXT("MistmatchedSpringGeomSubsetRestLengths", "The number of rest length values doesn't match the number of springs.")
510         Возвращает false
512       Объявляет — const TArray<float> CloSpringDamp = UsdPrimAttributeAccessor.GetArray<float>(TEXT("primvars:clo:springDamp"));
513       Объявляет — const TArray<float> CloSpringStiffness = UsdPrimAttributeAccessor.GetArray<float>(TEXT("primvars:clo:springStiffness"));
514       Объявляет — const bool bHasCloSpringPrimvars = CloSpringDamp.Num() && CloSpringStiffness.Num();
517       Если (!SpringConstraintFacade.IsSet())
519         Объявляет — FEmbeddedSpringFacade SpringFacade(*SimulationCollection, UE::Chaos::ClothAsset::ClothCollectionGroup::SimVertices3D);
520         Вызывает checkf(SpringFacade.IsValid(), TEXT("FEmbeddedSpringFacade constructor should have defined the schema."))
521         Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < SpringFacade.GetNumSpringConstraints(); ++ConstraintIndex)
523           Объявляет — FEmbeddedSpringConstraintFacade TempSpringFacade = SpringFacade.GetSpringConstraint(ConstraintIndex);
524           Если (TempSpringFacade.GetConstraintEndPointNumIndices() == FUintVector2(1, 1) && TempSpringFacade.GetConstraintName() == TEXT("VertexSpringConstraint"))
526             Вызывает SpringConstraintFacade.Emplace(MoveTemp(TempSpringFacade))
527             Выходит из ближайшего цикла или switch — break;
530         Если (!SpringConstraintFacade.IsSet())
532           Вызывает SpringConstraintFacade.Emplace(SpringFacade.AddGetSpringConstraint())
533           Вызывает SpringConstraintFacade->Initialize( TConstArrayView<FIntVector2>(), TConstArrayView<float>(), TConstArrayView<float>(), TConstArrayView<float>(), TConstArrayView<float>(), TEXT("VertexSpringConstraint"))
543       Объявляет — TArray<FIntVector2> ConstraintVertices;
544       Вызывает ConstraintVertices.Reserve(NumSprings)
545       Цикл — for (int32 Index = 0; Index < NumSprings; ++Index)
547         Объявляет — const int32 Index0 = IntArrayValues[Index * 2];
548         Объявляет — const int32 Index1 = IntArrayValues[Index * 2 + 1];
549         Вызывает ConstraintVertices.Emplace(Index0 <= Index1 ? FIntVector2(Index0, Index1) : FIntVector2(Index1, Index0))
552       Вызывает SpringConstraintFacade->Append( TConstArrayView<FIntVector2>(ConstraintVertices.GetData(), NumSprings), TConstArrayView<float>(RestLengths.GetData(), NumSprings))
557       Если (bHasCloSpringPrimvars)
559         Если (!PropertyFacade.IsSet())
561           Вызывает PropertyFacade.Emplace(SimulationCollection)
562           Вызывает PropertyFacade->DefineSchema()
565         Объявляет — auto SetPropertyValue = [&PropertyFacade](const FName PropertyName, const float Value) { constexpr ECollectionPropertyFlags CollectionPropertyFlags = ECollectionPropertyFlags::Interpolable | ECollectionPropertyFlags::Animatable | ECollectionPropertyFlags::Enabled; int32 VertexSpringExtensionStiffnessIndex = PropertyFacade->GetKeyNameIndex(PropertyName); if (VertexSpringExtensionStiffnessIndex == INDEX_NONE) { VertexSpringExtensionStiffnessIndex = PropertyFacade->AddProperty(PropertyName, CollectionPropertyFlags); } PropertyFacade->SetValue(VertexSpringExtensionStiffnessIndex, Value); };
576         Вызывает SetPropertyValue("VertexSpringExtensionStiffness", CloSpringStiffness[0])
577         Вызывает SetPropertyValue("VertexSpringCompressionStiffness", CloSpringStiffness[0])
578         Вызывает SetPropertyValue("VertexSpringDamping", CloSpringDamp[0])
580       Выходит из ближайшего цикла или switch — break;
584 Возвращает true
```

<a id="sym-410096"></a>

## UE::ClothSchemaHandler::Private::ImportSpringsFromSimMeshPrim::__anon5d77f0c70102

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 566 · function

```
UE::ClothSchemaHandler::Private::ImportSpringsFromSimMeshPrim::__anon5d77f0c70102(const FName PropertyName, const float Value)
```

Лямбда AST · строки 566–574

```
565 Захват лямбды — [&PropertyFacade]
567 Объявляет — constexpr ECollectionPropertyFlags CollectionPropertyFlags = ECollectionPropertyFlags::Interpolable | ECollectionPropertyFlags::Animatable | ECollectionPropertyFlags::Enabled;
568 Объявляет — int32 VertexSpringExtensionStiffnessIndex = PropertyFacade->GetKeyNameIndex(PropertyName);
569 Если (VertexSpringExtensionStiffnessIndex == INDEX_NONE)
571   Записывает в VertexSpringExtensionStiffnessIndex значение PropertyFacade->AddProperty(PropertyName, CollectionPropertyFlags)
573 Вызывает PropertyFacade->SetValue(VertexSpringExtensionStiffnessIndex, Value)
```

<a id="sym-410097"></a>

## UE::ClothSchemaHandler::Private::ImportFabricProperties

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 587 · function

```
bool UE::ClothSchemaHandler::Private::ImportFabricProperties(const FUsdPrim & SimMeshPrim,const EUsdUpAxis UsdUpAxis,FManagedArrayCollection & OutSimulationCollection,TMap<FName,int32> & OutSimPatternFabricIndices,FText & OutErrorText)
```

AST с фрагментами · строки 587–729

```
595 Объявляет — using namespace Chaos::ClothAsset;
597 Объявляет — const TSharedRef<FManagedArrayCollection> SimulationCollection = MakeShared<FManagedArrayCollection>(MoveTemp(OutSimulationCollection));
598 Операция — ON_SCOPE_EXIT { OutSimulationCollection = MoveTemp(*SimulationCollection); }
603 Объявляет — FCollectionClothFacade ClothFacade(SimulationCollection);
604 Вызывает ClothFacade.DefineSchema(EClothCollectionExtendedSchemas::Solvers | EClothCollectionExtendedSchemas::Fabrics)
607 Объявляет — auto ImportFabricProperties = [&UsdUpAxis, &ClothFacade](const FUsdGeomSubset& GeomSubset) -> int32 { // Read the attributes const FUsdPrimAttributeAccessor UsdPrimAttributeAccessor(GeomSubset.GetPrim(), UsdUpAxis); constexpr float BendingScaling = 1e-5f; // From g.mm2/s2 to kg.cm2/s2 constexpr float StretchShearScaling = 1e-3f; // From g/s2 to kg/s2 constexpr float DensityScaling = 1e+3f; // From g/mm2 to kg/m2 constexpr float ThicknessScaling = 1e-1f; // From mm to cm float BendingBiasLeft = 0.0f; BendingBiasLeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingBiasLeft"), BendingBiasLeft) * BendingScaling; float BendingBiasRight = 0.0f; BendingBiasRight = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingBiasRight"), BendingBiasRight) * BendingScaling; float BendingWarp = 0.0f; BendingWarp = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingWarp"), BendingWarp) * BendingScaling; float BendingWeft = 0.0f; BendingWeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingWeft"), BendingWeft) * BendingScaling; float BucklingRatioBiasLeft = 0.0f; BucklingRatioBiasLeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioBiasLeft"), BucklingRatioBiasLeft); float BucklingRatioBiasRight = 0.0f; BucklingRatioBiasRight = UsdPrimAttributeAccessor.GetArrayValue<float>( TEXT("primvars:clo:bucklingRatioBiasRight"), BucklingRatioBiasRight ); float BucklingRatioWarp = 0.0f; BucklingRatioWarp = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioWarp"), BucklingRatioWarp); float BucklingRatioWeft = 0.0f; BucklingRatioWeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioWeft"), BucklingRatioWeft); float BucklingStiffnessBiasLeft = 0.0f; BucklingStiffnessBiasLeft = UsdPrimAttributeAccessor.GetArrayValue<float>( TEXT("primvars:clo:bucklingStiffnessBiasLeft"), BucklingStiffnessBiasLeft ); float BucklingStiffnessBiasRight = 0.0f; BucklingStiffnessBiasRight = UsdPrimAttributeAccessor.GetArrayValue<float>( TEXT("primvars:clo:bucklingStiffnessBiasRight"), BucklingStiffnessBiasRight ); float BucklingStiffnessWarp = 0.0f; BucklingStiffnessWarp = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessWarp"), BucklingStiffnessWarp); float BucklingStiffnessWeft = 0.0f; BucklingStiffnessWeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessWeft"), BucklingStiffnessWeft); float Density = 0.0f; Density = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:density"), Density) * DensityScaling; float Friction = 0.0f; Friction = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:friction"), Friction); float Damping = 0.0f; Damping = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:internalDamping"), Damping); float ShearLeft = 0.0f; ShearLeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:shearLeft"), ShearLeft) * StretchShearScaling; float ShearRight = 0.0f; ShearRight = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:shearRight"), ShearRight) * StretchShearScaling; float StretchWarp = 0.0f; StretchWarp = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:stretchWarp"), StretchWarp) * StretchShearScaling; float StretchWeft = 0.0f; StretchWeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:stretchWeft"), StretchWeft) * StretchShearScaling; float Thickness = 0.0f; Thickness = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:thickness"), Thickness) * ThicknessScaling; // Initialize a new fabric with these parameters const FCollectionClothFabricFacade::FAnisotropicData BendingStiffness( BendingWeft, BendingWarp, 0.5f * (BendingBiasLeft + BendingBiasRight) ); const FCollectionClothFabricFacade::FAnisotropicData StretchStiffness(StretchWeft, StretchWarp, 0.5f * (ShearLeft + ShearRight)); const float BucklingRatio = (BucklingRatioWeft + BucklingRatioWarp + 0.5f * (BucklingRatioBiasLeft + BucklingRatioBiasRight)) / 3.f; const FCollectionClothFabricFacade::FAnisotropicData BucklingStiffness = BucklingRatio < UE_SMALL_NUMBER ? BendingStiffness : FCollectionClothFabricFacade::FAnisotropicData( BendingStiffness.Weft * BucklingStiffnessWeft, BendingStiffness.Warp * BucklingStiffnessWarp, BendingStiffness.Bias * 0.5f * (BucklingStiffnessBiasLeft + BucklingStiffnessBiasRight) ); const int32 FabricIndex = ClothFacade.AddFabric(); FCollectionClothFabricFacade Fabric = ClothFacade.GetFabric(FabricIndex); Fabric.Initialize(BendingStiffness, BucklingRatio, BucklingStiffness, StretchStiffness, Density, Friction, Damping, 0.0f, 0, Thickness); return FabricIndex; };
716 Объявляет — TMap<FName, FUsdGeomSubset> GeomSubsets;
717 Если (!GetPatternGeomSubsetsFromMeshPrim(SimMeshPrim, Interchange::USD::ChaosCloth::SimPatternAPI, GeomSubsets, OutErrorText))
719   Возвращает false
722 Перебор — for (const TPair<FName, FUsdGeomSubset>& GeomSubset : GeomSubsets)
725   Объявляет — const int32 FabricIndex = ImportFabricProperties(GeomSubset.Value);
726   Вызывает OutSimPatternFabricIndices.Emplace(GeomSubset.Key, FabricIndex)
728 Возвращает true
```

<a id="sym-410098"></a>

## UE::ClothSchemaHandler::Private::ImportFabricProperties::__anon5d77f0c70202

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 608 · function

```
int32 UE::ClothSchemaHandler::Private::ImportFabricProperties::__anon5d77f0c70202(const FUsdGeomSubset& GeomSubset)
```

Лямбда AST · строки 608–714

```
607 Захват лямбды — [&UsdUpAxis, &ClothFacade]
610 Объявляет — const FUsdPrimAttributeAccessor UsdPrimAttributeAccessor(GeomSubset.GetPrim(), UsdUpAxis);
612 Объявляет — constexpr float BendingScaling = 1e-5f;
613 Объявляет — constexpr float StretchShearScaling = 1e-3f;
614 Объявляет — constexpr float DensityScaling = 1e+3f;
615 Объявляет — constexpr float ThicknessScaling = 1e-1f;
617 Объявляет — float BendingBiasLeft = 0.0f;
618 Записывает в BendingBiasLeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingBiasLeft"), BendingBiasLeft) * BendingScaling
620 Объявляет — float BendingBiasRight = 0.0f;
621 Записывает в BendingBiasRight значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingBiasRight"), BendingBiasRight) * BendingScaling
624 Объявляет — float BendingWarp = 0.0f;
625 Записывает в BendingWarp значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingWarp"), BendingWarp) * BendingScaling
627 Объявляет — float BendingWeft = 0.0f;
628 Записывает в BendingWeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingWeft"), BendingWeft) * BendingScaling
630 Объявляет — float BucklingRatioBiasLeft = 0.0f;
631 Записывает в BucklingRatioBiasLeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioBiasLeft"), BucklingRatioBiasLeft)
633 Объявляет — float BucklingRatioBiasRight = 0.0f;
634 Записывает в BucklingRatioBiasRight значение UsdPrimAttributeAccessor.GetArrayValue<float>( TEXT("primvars:clo:bucklingRatioBiasRight"), BucklingRatioBiasRight )
639 Объявляет — float BucklingRatioWarp = 0.0f;
640 Записывает в BucklingRatioWarp значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioWarp"), BucklingRatioWarp)
642 Объявляет — float BucklingRatioWeft = 0.0f;
643 Записывает в BucklingRatioWeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioWeft"), BucklingRatioWeft)
645 Объявляет — float BucklingStiffnessBiasLeft = 0.0f;
646 Записывает в BucklingStiffnessBiasLeft значение UsdPrimAttributeAccessor.GetArrayValue<float>( TEXT("primvars:clo:bucklingStiffnessBiasLeft"), BucklingStiffnessBiasLeft )
651 Объявляет — float BucklingStiffnessBiasRight = 0.0f;
652 Записывает в BucklingStiffnessBiasRight значение UsdPrimAttributeAccessor.GetArrayValue<float>( TEXT("primvars:clo:bucklingStiffnessBiasRight"), BucklingStiffnessBiasRight )
657 Объявляет — float BucklingStiffnessWarp = 0.0f;
658 Записывает в BucklingStiffnessWarp значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessWarp"), BucklingStiffnessWarp)
660 Объявляет — float BucklingStiffnessWeft = 0.0f;
661 Записывает в BucklingStiffnessWeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessWeft"), BucklingStiffnessWeft)
663 Объявляет — float Density = 0.0f;
664 Записывает в Density значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:density"), Density) * DensityScaling
666 Объявляет — float Friction = 0.0f;
667 Записывает в Friction значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:friction"), Friction)
669 Объявляет — float Damping = 0.0f;
670 Записывает в Damping значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:internalDamping"), Damping)
672 Объявляет — float ShearLeft = 0.0f;
673 Записывает в ShearLeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:shearLeft"), ShearLeft) * StretchShearScaling
675 Объявляет — float ShearRight = 0.0f;
676 Записывает в ShearRight значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:shearRight"), ShearRight) * StretchShearScaling
678 Объявляет — float StretchWarp = 0.0f;
679 Записывает в StretchWarp значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:stretchWarp"), StretchWarp) * StretchShearScaling
681 Объявляет — float StretchWeft = 0.0f;
682 Записывает в StretchWeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:stretchWeft"), StretchWeft) * StretchShearScaling
684 Объявляет — float Thickness = 0.0f;
685 Записывает в Thickness значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:thickness"), Thickness) * ThicknessScaling
688 Объявляет — const FCollectionClothFabricFacade::FAnisotropicData BendingStiffness( BendingWeft, BendingWarp, 0.5f * (BendingBiasLeft + BendingBiasRight) );
694 Объявляет — const FCollectionClothFabricFacade::FAnisotropicData StretchStiffness(StretchWeft, StretchWarp, 0.5f * (ShearLeft + ShearRight));
696 Объявляет — const float BucklingRatio = (BucklingRatioWeft + BucklingRatioWarp + 0.5f * (BucklingRatioBiasLeft + BucklingRatioBiasRight)) / 3.f;
698 Объявляет — const FCollectionClothFabricFacade::FAnisotropicData BucklingStiffness = BucklingRatio < UE_SMALL_NUMBER ? BendingStiffness : FCollectionClothFabricFacade::FAnisotropicData( BendingStiffness.Weft * BucklingStiffnessWeft, BendingStiffness.Warp * BucklingStiffnessWarp, BendingStiffness.Bias * 0.5f * (BucklingStiffnessBiasLeft + BucklingStiffnessBiasRight) );
708 Объявляет — const int32 FabricIndex = ClothFacade.AddFabric();
709 Объявляет — FCollectionClothFabricFacade Fabric = ClothFacade.GetFabric(FabricIndex);
711 Вызывает Fabric.Initialize(BendingStiffness, BucklingRatio, BucklingStiffness, StretchStiffness, Density, Friction, Damping, 0.0f, 0, Thickness)
713 Возвращает FabricIndex
```

<a id="sym-410099"></a>

## UE::ClothSchemaHandler::Private::GetSimMeshUVScale

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 731 · function

```
FVector2f UE::ClothSchemaHandler::Private::GetSimMeshUVScale(const FUsdPrim & SimMeshPrim)
```

AST · строки 731–748

```
734 Объявляет — FVector2f UVScale(1.f);
735 Объявляет — const FUsdAttribute RestPositionScaleAttr = SimMeshPrim.GetAttribute(*Interchange::USD::ChaosCloth::SimMeshDataRestPositionScale);
736 Если (RestPositionScaleAttr.HasValue() && RestPositionScaleAttr.GetTypeName() == TEXT("float2"))
738   Объявляет — FVtValue Value;
739   Вызывает RestPositionScaleAttr.Get(Value)
740   Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
741   Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && !ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty && ConvertedVtValue.Entries.Num() == 1 && ConvertedVtValue.Entries[0].Num() == 2 && ConvertedVtValue.Entries[0][0].IsType<float>())
744     Записывает в UVScale значение FVector2f(ConvertedVtValue.Entries[0][0].Get<float>(), ConvertedVtValue.Entries[0][1].Get<float>())
747 Возвращает UVScale
```

<a id="sym-410100"></a>

## UE::ClothSchemaHandler::Private::ImportSimStaticMesh

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 750 · function

```
bool UE::ClothSchemaHandler::Private::ImportSimStaticMesh(const FUsdPrim & SimMeshPrim,const TMap<FName,TSet<int32>> & SimPatterns,const TMap<FName,TSet<FIntVector2>> & Sewings,const TMap<FName,int32> & SimPatternFabricIndices,const FManagedArrayCollection & SimulationCollection,const TSharedRef<FManagedArrayCollection> ClothCollection,FText & OutErrorText)
```

AST · строки 750–1127

```
760 Объявляет — using namespace UE::Chaos::ClothAsset;
761 Объявляет — using namespace ::Chaos::Softs;
763 Объявляет — FCollectionClothFacade ClothFacade{ClothCollection};
764 Если (!ClothFacade.IsValid())
766   Вызывает ClothFacade.DefineSchema()
769 Объявляет — FCollectionClothSelectionFacade ClothSelectionFacade{ClothCollection};
770 Если (!ClothSelectionFacade.IsValid())
772   Вызывает ClothSelectionFacade.DefineSchema()
776 Вызывает FClothGeometryTools::DeleteSimMesh(ClothCollection)
777 Вызывает FClothGeometryTools::DeleteSelections(ClothCollection, ClothCollectionGroup::SimFaces)
780 Объявляет — FMeshDescription MeshDescription;
781 Объявляет — FStaticMeshAttributes StaticMeshAttributes{MeshDescription};
783 Объявляет — UsdUtils::FUsdPrimMaterialAssignmentInfo TempMaterialInfo;
785 Вызывает StaticMeshAttributes.Register()
787 Объявляет — UsdToUnreal::FUsdMeshConversionOptions Options;
788 Записывает в Options.PurposesToLoad значение EUsdPurpose::Proxy | EUsdPurpose::Render | EUsdPurpose::Guide
789 Записывает в Options.bMergeIdenticalMaterialSlots значение true
791 Объявляет — bool bSuccess = UsdToUnreal::ConvertGeomMesh(SimMeshPrim, MeshDescription, TempMaterialInfo, Options);
792 Если (!bSuccess)
794   Записывает в OutErrorText значение LOCTEXT("FailedToImportMesh", "Failed to import Mesh data from simulation prim")
795   Возвращает false
800 Если (!StaticMeshAttributes.GetVertexInstanceUVs().GetNumChannels())
802   Записывает в OutErrorText значение LOCTEXT("CantFindUVs", "Missing UV layer to initialize sim mesh data.")
803   Возвращает false
806 Объявляет — TArray<FVector2f> RestPositions2D;
807 Объявляет — TArray<FVector3f> DrapedPositions3D;
808 Объявляет — TArray<FIntVector3> TriangleToVertexIndex;
811 Записывает в DrapedPositions3D значение StaticMeshAttributes.GetVertexPositions().GetRawArray()
814 Вызывает RestPositions2D.SetNumZeroed(DrapedPositions3D.Num())
816 Объявляет — const TConstArrayView<FVertexID> VertexInstanceVertexIndices = StaticMeshAttributes.GetVertexInstanceVertexIndices().GetRawArray();
817 Объявляет — const TConstArrayView<FVertexInstanceID> TriangleVertexInstanceIndices = StaticMeshAttributes.GetTriangleVertexInstanceIndices().GetRawArray( );
819 Объявляет — const TConstArrayView<FVector2f> VertexInstanceUVs = StaticMeshAttributes.GetVertexInstanceUVs().GetRawArray();
821 Вызывает check(TriangleVertexInstanceIndices.Num() % 3 == 0)
822 Вызывает TriangleToVertexIndex.SetNumUninitialized(TriangleVertexInstanceIndices.Num() / 3)
824 Объявляет — auto SetRestPositions2D = [&RestPositions2D, &VertexInstanceUVs](FVertexID VertexID, FVertexInstanceID VertexInstanceID) -> bool { // TODO: Why is (0,0) an invalid value here? Is it not possible to get a legitimate vertex at (0,0)? if (RestPositions2D[VertexID] == FVector2f::Zero()) { RestPositions2D[VertexID] = VertexInstanceUVs[VertexInstanceID]; } else if (!RestPositions2D[VertexID].Equals(VertexInstanceUVs[VertexInstanceID])) { return false; } return true; };
838 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleToVertexIndex.Num(); ++TriangleIndex)
840   Объявляет — const FVertexInstanceID VertexInstanceID0 = TriangleVertexInstanceIndices[TriangleIndex * 3];
841   Объявляет — const FVertexInstanceID VertexInstanceID1 = TriangleVertexInstanceIndices[TriangleIndex * 3 + 1];
842   Объявляет — const FVertexInstanceID VertexInstanceID2 = TriangleVertexInstanceIndices[TriangleIndex * 3 + 2];
844   Объявляет — const FVertexID VertexID0 = VertexInstanceVertexIndices[VertexInstanceID0];
845   Объявляет — const FVertexID VertexID1 = VertexInstanceVertexIndices[VertexInstanceID1];
846   Объявляет — const FVertexID VertexID2 = VertexInstanceVertexIndices[VertexInstanceID2];
848   Записывает в TriangleToVertexIndex[TriangleIndex] значение FIntVector3(VertexID0, VertexID1, VertexID2)
850   Если (!SetRestPositions2D(VertexID0, VertexInstanceID0) || !SetRestPositions2D(VertexID1, VertexInstanceID1) || !SetRestPositions2D(VertexID2, VertexInstanceID2))
853     Записывает в OutErrorText значение LOCTEXT("UsdSimMeshWelded", "The sim mesh has already been welded. This importer needs an unwelded sim mesh.")
855     Возвращает false
859 Объявляет — FVector2f ImportedUVScale = GetSimMeshUVScale(SimMeshPrim);
862 Перебор — for (FVector2f& Pos : RestPositions2D)
864   Записывает в Pos.Y значение 1.f - Pos.Y
865   Обновляет Pos операцией *= с ImportedUVScale
869 Вызывает check(RestPositions2D.Num() == DrapedPositions3D.Num())
870 Если (TriangleToVertexIndex.Num() && RestPositions2D.Num())
873   Объявляет — FClothDataflowTools::FSimMeshCleanup SimMeshCleanup(TriangleToVertexIndex, RestPositions2D, DrapedPositions3D);
875   Объявляет — bool bHasRepairedTriangles = SimMeshCleanup.RemoveDegenerateTriangles();
876   Записывает в bHasRepairedTriangles значение SimMeshCleanup.RemoveDuplicateTriangles() || bHasRepairedTriangles
878   Объявляет — const TArray<int32> OriginalToNewTriangles = FClothDataflowTools::GetOriginalToNewIndices<TSet<int32>>( SimMeshCleanup.OriginalTriangles, TriangleToVertexIndex.Num() );
884   Вызывает ClothFacade.AddUserDefinedAttribute<TArray<int32>>(UE::Interchange::ChaosCloth::OriginalIndicesName, ClothCollectionGroup::SimFaces)
885   Вызывает ClothFacade.AddUserDefinedAttribute<TArray<int32>>(UE::Interchange::ChaosCloth::OriginalIndicesName, ClothCollectionGroup::SimVertices2D)
888   Перебор — for (const TPair<FName, TSet<int32>>& PatternNameFaces : SimPatterns)
891     Объявляет — TSet<int32> PatternSet;
892     Вызывает PatternSet.Reserve(PatternNameFaces.Value.Num())
893     Перебор — for (const int32 Face : PatternNameFaces.Value)
895       Если (OriginalToNewTriangles.IsValidIndex(Face) && OriginalToNewTriangles[Face] != INDEX_NONE)
897         Вызывает PatternSet.Emplace(OriginalToNewTriangles[Face])
902     Если (PatternSet.Num())
904       Объявляет — TArray<FIntVector3> PatternTriangleToVertexIndex;
905       Объявляет — TArray<TArray<int32>> PatternOriginalTriangles;
906       Вызывает PatternTriangleToVertexIndex.Reserve(PatternSet.Num())
907       Вызывает PatternOriginalTriangles.Reserve(PatternSet.Num())
909       Перебор — for (const int32 Index : PatternSet)
911         Вызывает PatternTriangleToVertexIndex.Emplace(SimMeshCleanup.TriangleToVertexIndex[Index])
912         Вызывает PatternOriginalTriangles.Emplace(SimMeshCleanup.OriginalTriangles[Index].Array())
916       Объявляет — TArray<FVector2f> PatternRestPositions2D;
917       Объявляет — TArray<FVector3f> PatternDrapedPositions3D;
918       Объявляет — TArray<TArray<int32>> PatternOriginalVertices;
919       Объявляет — TArray<int32> PatternVertexReindex;
920       Объявляет — const int32 MaxNumVertices = SimMeshCleanup.RestPositions2D.Num();
921       Вызывает PatternRestPositions2D.Reserve(MaxNumVertices)
922       Вызывает PatternDrapedPositions3D.Reserve(MaxNumVertices)
923       Вызывает PatternOriginalVertices.Reserve(MaxNumVertices)
924       Вызывает PatternVertexReindex.Init(INDEX_NONE, MaxNumVertices)
926       Объявляет — int32 NewIndex = -1;
927       Перебор — for (FIntVector3& Triangle : PatternTriangleToVertexIndex)
929         Цикл — for (int32 Vertex = 0; Vertex < 3; ++Vertex)
932           Объявляет — int32& Index = Triangle[Vertex];
933           Если (PatternVertexReindex[Index] == INDEX_NONE)
935             Записывает в PatternVertexReindex[Index] значение ++NewIndex
936             Вызывает PatternRestPositions2D.Emplace(SimMeshCleanup.RestPositions2D[Index])
937             Вызывает PatternDrapedPositions3D.Emplace(SimMeshCleanup.DrapedPositions3D[Index])
938             Вызывает PatternOriginalVertices.Emplace(SimMeshCleanup.OriginalVertices[Index].Array())
941           Записывает в Index значение PatternVertexReindex[Index]
946       Объявляет — const int32 FabricIndex = SimPatternFabricIndices.Contains(PatternNameFaces.Key) ? SimPatternFabricIndices[PatternNameFaces.Key] : INDEX_NONE;
950       Объявляет — const int32 SimPatternIndex = ClothFacade.AddSimPattern();
951       Объявляет — FCollectionClothSimPatternFacade SimPattern = ClothFacade.GetSimPattern(SimPatternIndex);
952       Вызывает SimPattern.Initialize(PatternRestPositions2D, PatternDrapedPositions3D, PatternTriangleToVertexIndex, FabricIndex)
955       Объявляет — const TArrayView<TArray<int32>> OriginalTriangles = ClothFacade.GetUserDefinedAttribute<TArray<int32>>( UE::Interchange::ChaosCloth::OriginalIndicesName, ClothCollectionGroup::SimFaces );
959       Объявляет — const int32 SimFacesOffset = SimPattern.GetSimFacesOffset();
960       Цикл — for (int32 Index = 0; Index < PatternOriginalTriangles.Num(); ++Index)
962         Записывает в OriginalTriangles[SimFacesOffset + Index] значение PatternOriginalTriangles[Index]
966       Объявляет — const TArrayView<TArray<int32>> OriginalVertices = ClothFacade.GetUserDefinedAttribute<TArray<int32>>( UE::Interchange::ChaosCloth::OriginalIndicesName, ClothCollectionGroup::SimVertices2D );
970       Объявляет — const int32 SimVertices2DOffset = SimPattern.GetSimVertices2DOffset();
971       Цикл — for (int32 Index = 0; Index < PatternOriginalVertices.Num(); ++Index)
973         Записывает в OriginalVertices[SimVertices2DOffset + Index] значение PatternOriginalVertices[Index]
977       Объявляет — TSet<int32>& SelectionSet = ClothSelectionFacade.FindOrAddSelectionSet(PatternNameFaces.Key, ClothCollectionGroup::SimFaces);
978       Вызывает SelectionSet.Empty(PatternSet.Num())
979       Цикл — for (int32 Index = SimFacesOffset; Index < SimFacesOffset + PatternTriangleToVertexIndex.Num(); ++Index)
981         Вызывает SelectionSet.Emplace(Index)
987   Объявляет — const int32 NumSimVertices2D = ClothFacade.GetNumSimVertices2D();
988   Объявляет — const int32 NumSimFaces = ClothFacade.GetNumSimFaces();
989   Если (!NumSimVertices2D || !NumSimFaces)
991     Возвращает true
994   Объявляет — const TConstArrayView<TArray<int32>> OriginalVertices = ClothFacade.GetUserDefinedAttribute<TArray<int32>>( UE::Interchange::ChaosCloth::OriginalIndicesName, ClothCollectionGroup::SimVertices2D );
998   Объявляет — const TArray<int32> OriginalToNewVertexIndices = FClothDataflowTools::GetOriginalToNewIndices(OriginalVertices, RestPositions2D.Num());
1001   Перебор — for (const TPair<FName, TSet<FIntVector2>>& SewingNameIndices : Sewings)
1003     Объявляет — TSet<FIntVector2> Indices;
1004     Перебор — for (const FIntVector2& Stitch : SewingNameIndices.Value)
1006       Если (!OriginalToNewVertexIndices.IsValidIndex(Stitch[0]) || !OriginalToNewVertexIndices.IsValidIndex(Stitch[1]))
1008         Записывает в OutErrorText значение LOCTEXT("BadSewingIndex", "An out of range sewing index has been found.")
1009         Возвращает false
1011       Объявляет — const int32 StitchIndex0 = OriginalToNewVertexIndices[Stitch[0]];
1012       Объявляет — const int32 StitchIndex1 = OriginalToNewVertexIndices[Stitch[1]];
1013       Если (StitchIndex0 != INDEX_NONE && StitchIndex1 != INDEX_NONE)
1015         Вызывает Indices.Emplace( StitchIndex0 < StitchIndex1 ? FIntVector2(StitchIndex0, StitchIndex1) : FIntVector2(StitchIndex1, StitchIndex0) )
1021     Объявляет — FCollectionClothSeamFacade ClothSeamFacade = ClothFacade.AddGetSeam();
1022     Вызывает ClothSeamFacade.Initialize(Indices.Array())
1026   Объявляет — const TSharedRef<FManagedArrayCollection> UsdClothDataCollection = MakeShared<FManagedArrayCollection>(SimulationCollection);
1027   Объявляет — const FEmbeddedSpringFacade UsdClothDataSpringFacade(*UsdClothDataCollection, ClothCollectionGroup::SimVertices3D);
1028   Если (UsdClothDataSpringFacade.IsValid())
1031     Объявляет — FEmbeddedSpringFacade SpringFacade(*ClothCollection, ClothCollectionGroup::SimVertices3D);
1032     Вызывает checkf(SpringFacade.IsValid(), TEXT("FEmbeddedSpringFacade constructor should have defined the schema."))
1033     Объявляет — FEmbeddedSpringConstraintFacade SpringConstraintFacade = SpringFacade.AddGetSpringConstraint();
1034     Вызывает SpringConstraintFacade.Initialize( TConstArrayView<FIntVector2>(), TConstArrayView<float>(), TConstArrayView<float>(), TConstArrayView<float>(), TConstArrayView<float>(), TEXT("VertexSpringConstraint") )
1043     Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < UsdClothDataSpringFacade.GetNumSpringConstraints(); ++ConstraintIndex)
1045       Объявляет — const FEmbeddedSpringConstraintFacade UsdClothDataSpringConstraintFacade = UsdClothDataSpringFacade.GetSpringConstraintConst( ConstraintIndex );
1048       Если (UsdClothDataSpringConstraintFacade.GetConstraintEndPointNumIndices() == FUintVector2(1, 1) && UsdClothDataSpringConstraintFacade.GetConstraintName() == TEXT("VertexSpringConstraint"))
1051         Объявляет — const TConstArrayView<int32> SimVertex3DLookup = ClothFacade.GetSimVertex3DLookup();
1053         Объявляет — TArray<TArray<int32>> SourceIndices(UsdClothDataSpringConstraintFacade.GetSourceIndexConst());
1054         Объявляет — TArray<TArray<int32>> TargetIndices(UsdClothDataSpringConstraintFacade.GetTargetIndexConst());
1055         Перебор — for (TArray<int32>& SourceIndex : SourceIndices)
1057           Объявляет — int32 OrigIndex = SourceIndex[0];
1058           Записывает в SourceIndex[0] значение OriginalToNewVertexIndices.IsValidIndex(OrigIndex) && SimVertex3DLookup.IsValidIndex(OriginalToNewVertexIndices[OrigIndex]) ? SimVertex3DLookup[OriginalToNewVertexIndices[OrigIndex]] : INDEX_NONE
1063         Перебор — for (TArray<int32>& TargetIndex : TargetIndices)
1065           Объявляет — int32 OrigIndex = TargetIndex[0];
1066           Записывает в TargetIndex[0] значение OriginalToNewVertexIndices.IsValidIndex(OrigIndex) && SimVertex3DLookup.IsValidIndex(OriginalToNewVertexIndices[OrigIndex]) ? SimVertex3DLookup[OriginalToNewVertexIndices[OrigIndex]] : INDEX_NONE
1071         Вызывает SpringConstraintFacade.Append( SourceIndices, UsdClothDataSpringConstraintFacade.GetSourceWeightsConst(), TargetIndices, UsdClothDataSpringConstraintFacade.GetTargetWeightsConst(), UsdClothDataSpringConstraintFacade.GetSpringLengthConst() )
1081     Объявляет — const FCollectionPropertyConstFacade UsdClothDataPropertyFacade(UsdClothDataCollection);
1082     Если (UsdClothDataPropertyFacade.IsValid())
1084       Объявляет — FCollectionPropertyMutableFacade PropertyFacade(ClothCollection);
1085       Вызывает PropertyFacade.Copy(SimulationCollection)
1090   Объявляет — const FCollectionClothConstFacade SimulationClothFacade(UsdClothDataCollection);
1091   Если (SimulationClothFacade.IsValid(EClothCollectionExtendedSchemas::Solvers))
1093     Вызывает ClothFacade.DefineSchema(EClothCollectionExtendedSchemas::Solvers)
1094     Вызывает ClothFacade.SetSolverAirDamping(SimulationClothFacade.GetSolverAirDamping())
1095     Вызывает ClothFacade.SetSolverGravity(SimulationClothFacade.GetSolverGravity())
1096     Вызывает ClothFacade.SetSolverSubSteps(SimulationClothFacade.GetSolverSubSteps())
1097     Вызывает ClothFacade.SetSolverTimeStep(SimulationClothFacade.GetSolverTimeStep())
1101   Если (SimulationClothFacade.IsValid(EClothCollectionExtendedSchemas::Fabrics))
1103     Вызывает ClothFacade.DefineSchema(EClothCollectionExtendedSchemas::Fabrics)
1105     Цикл — for (int32 FabricIndex = 0; FabricIndex < SimulationClothFacade.GetNumFabrics(); ++FabricIndex)
1107       Вызывает verify(ClothFacade.AddFabric() == FabricIndex)
1108       Объявляет — FCollectionClothFabricFacade ClothFabricFacade = ClothFacade.GetFabric(FabricIndex);
1109       Объявляет — const FCollectionClothFabricConstFacade SimulationClothFabricFacade = SimulationClothFacade.GetFabric(FabricIndex);
1111       Вызывает ClothFabricFacade.Initialize( SimulationClothFabricFacade.GetBendingStiffness(), SimulationClothFabricFacade.GetBucklingRatio(), SimulationClothFabricFacade.GetBucklingStiffness(), SimulationClothFabricFacade.GetStretchStiffness(), SimulationClothFabricFacade.GetDensity(), SimulationClothFabricFacade.GetFriction(), SimulationClothFabricFacade.GetDamping(), SimulationClothFabricFacade.GetPressure(), SimulationClothFabricFacade.GetLayer(), SimulationClothFabricFacade.GetCollisionThickness() )
1126 Возвращает true
```

<a id="sym-410101"></a>

## UE::ClothSchemaHandler::Private::ImportSimStaticMesh::__anon5d77f0c70302

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 825 · function

```
bool UE::ClothSchemaHandler::Private::ImportSimStaticMesh::__anon5d77f0c70302(FVertexID VertexID, FVertexInstanceID VertexInstanceID)
```

Лямбда AST · строки 825–836

```
824 Захват лямбды — [&RestPositions2D, &VertexInstanceUVs]
827 Если (RestPositions2D[VertexID] == FVector2f::Zero())
829   Записывает в RestPositions2D[VertexID] значение VertexInstanceUVs[VertexInstanceID]
831 Иначе
831   Если (!RestPositions2D[VertexID].Equals(VertexInstanceUVs[VertexInstanceID]))
833     Возвращает false
835 Возвращает true
```

<a id="sym-410102"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::GetHandlerName

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 1132 · function

```
const FString & UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::GetHandlerName() const
```

Границы Ctags · строки 1132–1136

```
1134 Объявляет — const static FString HandlerName = TEXT("ChaosClothAssetRootHandler");
1135 Возвращает HandlerName
```

<a id="sym-410103"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::GetTargetSchemaName

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 1138 · function

```
const FString & UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::GetTargetSchemaName() const
```

Границы Ctags · строки 1138–1142

```
1140 Объявляет — const static FString SchemaName = TEXT("Scope");
1141 Возвращает SchemaName
```

<a id="sym-410104"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CanHandlePrim

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 1144 · function

```
bool UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CanHandlePrim(const UE::FUsdPrim & Prim,const UInterchangeUsdContext & UsdContext) const
```

AST с фрагментами · строки 1144–1149

```
1146 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CanHandlePrim)
1148 Возвращает Prim.IsA(TEXT("Scope")) && Prim.HasAPI(*ChaosCloth::ClothRootAPI)
```

<a id="sym-410105"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CanBeCollapsed

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 1151 · function

```
TOptional<bool> UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CanBeCollapsed(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1151–1154

```
1153 Возвращает false
```

<a id="sym-410106"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CollapsesChildren

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 1156 · function

```
TOptional<bool> UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CollapsesChildren(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1156–1159

```
1158 Возвращает false
```

<a id="sym-410107"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnTranslate

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 1161 · function

```
bool UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnTranslate(const UE::FUsdPrim & Prim,FTraversalInfo & TraversalInfo,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

AST с фрагментами · строки 1161–1244

```
1168 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnTranslate)
1170 Объявляет — using namespace UE::ClothSchemaHandler::Private;
1171 Объявляет — using namespace UE::Interchange::ChaosCloth;
1173 Объявляет — UInterchangeSceneNode* SceneNode = Cast<UInterchangeSceneNode>(AccumulatedInfo.GetOrCreateMainSceneNode(Prim, TraversalInfo, UsdContext));
1174 Если (!SceneNode)
1176   Возвращает false
1180 Вызывает SceneNode->AddBooleanAttribute(*UE::Interchange::ChaosCloth::ClothRootTag, true)
1183 Объявляет — TArray<FString> SimMeshNodeUids;
1184 Объявляет — TArray<UE::FSdfPath> SimMeshPrimPaths;
1185 Объявляет — TArray<FString> RenderMeshNodeUids;
1186 Перебор — for (const UE::FUsdPrim& ChildPrim : UsdUtils::GetAllPrimsOfType(Prim, TEXT("UsdGeomMesh")))
1196   Объявляет — const FString NewNodeUid = UsdContext.MakeAssetNodeUid(ChildPrim, MeshPrefix);
1197   Объявляет — const FString NewNodeName{Prim.GetName().ToString()};
1198   Объявляет — UInterchangeMeshNode* MeshNode = AccumulatedInfo.GetOrCreateAssetNode<UInterchangeMeshNode>( *UsdContext.GetNodeContainer(), NewNodeUid, NewNodeName );
1203   Если (!MeshNode)
1205     Возвращает false
1207   Вызывает UE::Interchange::USD::SetPrimPath(*MeshNode, ChildPrim.GetPrimPath().GetString())
1209   Если (IsSimMesh(ChildPrim))
1211     Вызывает TranslateAPISchemaAttributes(ChildPrim, ChaosCloth::SimMeshDataAPI, MeshNode)
1212     Вызывает TranslateAPISchemaAttributes(ChildPrim, ChaosCloth::CloFabricAPI, MeshNode)
1214     Вызывает SimMeshNodeUids.Add(NewNodeUid)
1215     Вызывает SimMeshPrimPaths.Add(ChildPrim.GetPrimPath())
1217   Иначе
1219     Вызывает RenderMeshNodeUids.Add(NewNodeUid)
1225 Объявляет — UE::FUsdStage Stage = Prim.GetStage();
1226 Если (!ConvertClothSolverAPISchema(Prim, SceneNode))
1228   Перебор — for (const UE::FSdfPath& SimMeshPrimPath : SimMeshPrimPaths)
1230     Объявляет — UE::FUsdPrim MeshPrim = Stage.GetPrimAtPath(SimMeshPrimPath);
1231     Если (ConvertClothSolverAPISchema(MeshPrim, SceneNode))
1233       Выходит из ближайшего цикла или switch — break;
1239 Объявляет — const static TOptional<FString> UnusedPayloadKey = {};
1240 Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(SceneNode, SimMeshesAttributeName, SimMeshNodeUids, UnusedPayloadKey)
1241 Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(SceneNode, RenderMeshesAttributeName, RenderMeshNodeUids, UnusedPayloadKey)
1243 Возвращает true
```

<a id="sym-410108"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnGetGenericPayloadData

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 1246 · function

```
bool UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnGetGenericPayloadData(const FString & PayloadKey,UInterchangeUsdContext & UsdContext,TObjectPtr<UInterchangeGenericPayloadData> & InOutPayloadData)
```

AST с фрагментами · строки 1246–1345

```
1252 Объявляет — using namespace UE::ClothSchemaHandler::Private;
1254 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnGetGenericPayloadData) const
1256 Объявляет — FString& PrimPath = PayloadKey;
1257 Объявляет — UE::FUsdPrim Prim = UsdContext.GetUsdStage().GetPrimAtPath(UE::FSdfPath{*PrimPath});
1258 Объявляет — UE::FUsdStage UsdStage = Prim.GetStage();
1260 Объявляет — FText ErrorText;
1261 Объявляет — auto EmitErrorText = [&Prim, &ErrorText]() { USD_LOG_USERWARNING(FText::Format( LOCTEXT("ChaosClothError", "Encountered an error when trying to retrieve USD Chaos Cloth payload data from prim '{0}': {1}"), FText::FromString(Prim.GetPrimPath().GetString()), ErrorText )); };
1270 Объявляет — UInterchangeChaosClothAssetPayloadData* Payload = NewObject<UInterchangeChaosClothAssetPayloadData>();
1271 Записывает в Payload->Collection значение MakeShared<FManagedArrayCollection>()
1276 Если (IsSimMesh(Prim))
1278   Объявляет — TMap<FName, TSet<int32>> SimPatterns;
1279   Объявляет — TMap<FName, TSet<FIntVector2>> Sewings;
1280   Объявляет — TMap<FName, TSet<int32>> RenderPatterns;
1281   Объявляет — TMap<FName, TSet<FName>> RenderToSimPatterns;
1282   Объявляет — TMap<FName, int32> SimPatternFabricIndices;
1283   Объявляет — FManagedArrayCollection SimulationCollection;
1285   Если (!CheckSimMeshPrimTriangles(Prim, ErrorText))
1287     Вызывает EmitErrorText()
1288     Возвращает false
1291   Если (!ImportPatternsFromSimMeshPrim(Prim, SimPatterns, ErrorText))
1293     Вызывает EmitErrorText()
1294     Возвращает false
1297   Если (!ImportSewingsFromSimMeshPrim(Prim, Sewings, ErrorText))
1299     Вызывает EmitErrorText()
1300     Возвращает false
1303   Если (!ImportSpringsFromSimMeshPrim(Prim, SimulationCollection, ErrorText))
1305     Вызывает EmitErrorText()
1306     Возвращает false
1309   Объявляет — const FUsdStageInfo UsdStageInfo{UsdStage};
1310   Если (!ImportFabricProperties(Prim, UsdStageInfo.UpAxis, SimulationCollection, SimPatternFabricIndices, ErrorText))
1312     Вызывает EmitErrorText()
1313     Возвращает false
1316   Если (!ImportSimStaticMesh( Prim, SimPatterns, Sewings, SimPatternFabricIndices, SimulationCollection, Payload->Collection.ToSharedRef(), ErrorText ))
1326     Вызывает EmitErrorText()
1327     Возвращает false
1330 Иначе
1335   Если (!AddPatternsFromMeshPrim(Prim, Interchange::USD::ChaosCloth::RenderPatternAPI, Payload->RenderPatterns, ErrorText))
1337     Вызывает EmitErrorText()
1338     Возвращает false
1342 Записывает в InOutPayloadData значение Payload
1344 Возвращает true
```

<a id="sym-410109"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnGetGenericPayloadData::__anon5d77f0c70402

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Private/InterchangeOpenUSDChaosClothRootAssetSchemaHandler.cpp, строка 1262 · function

```
UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnGetGenericPayloadData::__anon5d77f0c70402()
```

Лямбда AST · строки 1262–1268

```
1261 Захват лямбды — [&Prim, &ErrorText]
1263 Вызывает USD_LOG_USERWARNING(FText::Format( LOCTEXT("ChaosClothError", "Encountered an error when trying to retrieve USD Chaos Cloth payload data from prim '{0}': {1}"), FText::FromString(Prim.GetPrimPath().GetString()), ErrorText ))
```

<a id="sym-410110"></a>

## FInterchangeOpenUSDChaosClothAssetImportModule::StartupModule

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetImportModule.h, строка 11 · prototype

```
void FInterchangeOpenUSDChaosClothAssetImportModule::StartupModule()
```

[Разбор связанной реализации](symbols-0411.md#sym-410070)

<a id="sym-410111"></a>

## FInterchangeOpenUSDChaosClothAssetImportModule::ShutdownModule

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetImportModule.h, строка 12 · prototype

```
void FInterchangeOpenUSDChaosClothAssetImportModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0411.md#sym-410072)

<a id="sym-410112"></a>

## UInterchangeOpenUSDChaosClothAssetPipeline::GetPipelineCategory

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetPipeline.h, строка 21 · prototype

```
UE_API FString UInterchangeOpenUSDChaosClothAssetPipeline::GetPipelineCategory(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0411.md#sym-410073)

<a id="sym-410113"></a>

## UInterchangeOpenUSDChaosClothAssetPipeline::ExecutePipeline

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetPipeline.h, строка 45 · prototype

```
UE_API void UInterchangeOpenUSDChaosClothAssetPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0411.md#sym-410074)

<a id="sym-410114"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::GetHandlerName

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetRootSchemaHandler.h, строка 16 · prototype

```
UE_API const FString & UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::GetHandlerName() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410102)

<a id="sym-410115"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::GetTargetSchemaName

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetRootSchemaHandler.h, строка 18 · prototype

```
UE_API const FString & UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::GetTargetSchemaName() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410103)

<a id="sym-410116"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CanHandlePrim

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetRootSchemaHandler.h, строка 20 · prototype

```
UE_API bool UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CanHandlePrim(const UE::FUsdPrim & Prim,const UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0411.md#sym-410104)

<a id="sym-410117"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CanBeCollapsed

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetRootSchemaHandler.h, строка 22 · prototype

```
UE_API TOptional<bool> UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CanBeCollapsed(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0411.md#sym-410105)

<a id="sym-410118"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CollapsesChildren

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetRootSchemaHandler.h, строка 24 · prototype

```
UE_API TOptional<bool> UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::CollapsesChildren(const UE::FUsdPrim & Prim,UInterchangeUsdContext & UsdContext) const
```

[Разбор связанной реализации](symbols-0411.md#sym-410106)

<a id="sym-410119"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnTranslate

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetRootSchemaHandler.h, строка 26 · prototype

```
UE_API bool UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnTranslate(const UE::FUsdPrim & Prim,FTraversalInfo & TraversalInfo,FHandlerAccumulatedInfo & AccumulatedInfo,UInterchangeUsdContext & UsdContext)
```

[Разбор связанной реализации](symbols-0411.md#sym-410107)

<a id="sym-410120"></a>

## UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnGetGenericPayloadData

Plugins/Interchange/Extensions/OpenUSDChaosClothAsset/Source/Import/Public/InterchangeOpenUSDChaosClothAssetRootSchemaHandler.h, строка 33 · prototype

```
UE_API bool UE::Interchange::USD::FInterchangeOpenUSDChaosClothAssetRootSchemaHandler::OnGetGenericPayloadData(const FString & PayloadKey,UInterchangeUsdContext & UsdContext,TObjectPtr<UInterchangeGenericPayloadData> & InOutPayloadData)
```

[Разбор связанной реализации](symbols-0411.md#sym-410108)

<a id="sym-410121"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBImportLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInterchangeOpenVDBImport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-410122"></a>

## DEFINE_LOG_CATEGORY

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBImportModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeOpenVDBImport)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-410123"></a>

## FInterchangeOpenVDBImportModule::StartupModule

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBImportModule.cpp, строка 16 · function

```
void FInterchangeOpenVDBImportModule::StartupModule()
```

AST · строки 16–119

```
18 Объявляет — using namespace UE::Interchange;
20 Объявляет — auto RegisterItems = [this]() { // Editor and OpenVDB-only because we use GetOpenVDBGridInfo and ConvertOpenVDBToSparseVolumeTexture // which use OpenVDB and are in an Editor-only module #if WITH_EDITOR && OPENVDB_AVAILABLE UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager(); InterchangeManager.RegisterTranslator(UInterchangeOpenVDBTranslator::StaticClass()); TSoftClassPtr<UInterchangeTranslatorBase> TranslatorClassPath = TSoftClassPtr<UInterchangeTranslatorBase>( UInterchangeOpenVDBTranslator::StaticClass() ); FInterchangeTranslatorPipelines TranslatorPipelines; TranslatorPipelines.Translator = TranslatorClassPath; TranslatorPipelines.Pipelines.Add( FSoftObjectPath{TEXT("/Interchange/Pipelines/DefaultSparseVolumeTexturePipeline.DefaultSparseVolumeTexturePipeline")} ); // Don't go through FInterchangeProjectSettingsUtils::GetMutableDefaultImportSettings as we'll need a member of the actual // FInterchangeContentImportSettings struct anyway, and this is likely safer than casting the struct pointer UInterchangeProjectSettings* ProjectSettings = GetMutableDefault<UInterchangeProjectSettings>(); if (!ProjectSettings) { return; } // Scene import pipeline stacks { FInterchangeImportSettings& SceneImportSettings = ProjectSettings->SceneImportSettings; const FName DefaultPipelineStack = SceneImportSettings.DefaultPipelineStack; if (SceneImportSettings.PipelineStacks.Contains(DefaultPipelineStack)) { FInterchangePipelineStack& PipelineStack = SceneImportSettings.PipelineStacks[DefaultPipelineStack]; PipelineStack.PerTranslatorPipelines.Add(TranslatorPipelines); UE_LOGF(LogInterchangeOpenVDBImport, Log, "InterchangeOpenVDB's pipelines added to default Scene pipeline stack, %ls", *DefaultPipelineStack.ToString()); } else { UE_LOGF(LogInterchangeOpenVDBImport, Warning, "Cannot find Interchange default Scene's stack to add pipelines. InterchangeOpenVDB level import may not work properly."); } } // Asset and Texture import pipeline stacks { FInterchangeContentImportSettings& AssetImportSettings = ProjectSettings->ContentImportSettings; const FName DefaultPipelineStack = AssetImportSettings.DefaultPipelineStack; if (AssetImportSettings.PipelineStacks.Contains(DefaultPipelineStack)) { FInterchangePipelineStack& AssetStack = AssetImportSettings.PipelineStacks[DefaultPipelineStack]; AssetStack.PerTranslatorPipelines.Add(TranslatorPipelines); UE_LOGF(LogInterchangeOpenVDBImport, Log, "InterchangeOpenVDB's pipelines added to default Asset pipeline stack, %ls", *DefaultPipelineStack.ToString()); } else { UE_LOGF(LogInterchangeOpenVDBImport, Warning, "Cannot find Interchange default Asset's stack to add pipelines. InterchangeOpenVDB asset import may not work properly."); } if (AssetImportSettings.DefaultPipelineStackOverride.Contains(EInterchangeTranslatorAssetType::Textures)) { const FName DefaultTextureStack = AssetImportSettings.DefaultPipelineStackOverride[EInterchangeTranslatorAssetType::Textures]; if (AssetImportSettings.PipelineStacks.Contains(DefaultTextureStack)) { FInterchangePipelineStack& TextureStack = AssetImportSettings.PipelineStacks[DefaultTextureStack]; TextureStack.PerTranslatorPipelines.Add(TranslatorPipelines); // Asset import show dialog override (otherwise it doesn't show the import options dialog as OpenVDBs are Texture type assets)
					{
						FInterchangeDialogOverride& DialogOverrides = AssetImportSettings.ShowImportDialogOverride.FindOrAdd(
							EInterchangeTranslatorAssetType::Textures
						);

						FInterchangePerTranslatorDialogOverride ImportDialogOverride;
						ImportDialogOverride.Translator = TranslatorClassPath;
						ImportDialogOverride.bShowImportDialog = true;
						ImportDialogOverride.bShowReimportDialog = true;
						DialogOverrides.PerTranslatorImportDialogOverride.Add(ImportDialogOverride);
					}
				}
				else
				{
					UE_LOGF(LogInterchangeOpenVDBImport, Warning, "Cannot find Interchange default Textures's stack to add pipelines. InterchangeOpenVDB Texture import may not work properly."); } } } #endif };
111 Если (GEngine)
113   Вызывает RegisterItems()
115 Иначе
117   Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterItems)
```

<a id="sym-410124"></a>

## FInterchangeOpenVDBImportModule::StartupModule::__anonc5e5a7450102

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBImportModule.cpp, строка 21 · function

```
FInterchangeOpenVDBImportModule::StartupModule::__anonc5e5a7450102()
```

Лямбда AST · строки 21–109

```
20 Захват лямбды — [this]
24 Ветка препроцессора — #if WITH_EDITOR && OPENVDB_AVAILABLE
25   Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
26   Вызывает InterchangeManager.RegisterTranslator(UInterchangeOpenVDBTranslator::StaticClass())
28   Объявляет — TSoftClassPtr<UInterchangeTranslatorBase> TranslatorClassPath = TSoftClassPtr<UInterchangeTranslatorBase>( UInterchangeOpenVDBTranslator::StaticClass() );
32   Объявляет — FInterchangeTranslatorPipelines TranslatorPipelines;
33   Записывает в TranslatorPipelines.Translator значение TranslatorClassPath
34   Вызывает TranslatorPipelines.Pipelines.Add( FSoftObjectPath{TEXT("/Interchange/Pipelines/DefaultSparseVolumeTexturePipeline.DefaultSparseVolumeTexturePipeline")} )
40   Объявляет — UInterchangeProjectSettings* ProjectSettings = GetMutableDefault<UInterchangeProjectSettings>();
41   Если (!ProjectSettings)
43     Завершает вызов без значения
48   Объявляет — FInterchangeImportSettings& SceneImportSettings = ProjectSettings->SceneImportSettings;
49   Объявляет — const FName DefaultPipelineStack = SceneImportSettings.DefaultPipelineStack;
51   Если (SceneImportSettings.PipelineStacks.Contains(DefaultPipelineStack))
53     Объявляет — FInterchangePipelineStack& PipelineStack = SceneImportSettings.PipelineStacks[DefaultPipelineStack];
54     Вызывает PipelineStack.PerTranslatorPipelines.Add(TranslatorPipelines)
56     Вызывает UE_LOGF(LogInterchangeOpenVDBImport, Log, "InterchangeOpenVDB's pipelines added to default Scene pipeline stack, %ls", *DefaultPipelineStack.ToString())
58   Иначе
60     Вызывает UE_LOGF(LogInterchangeOpenVDBImport, Warning, "Cannot find Interchange default Scene's stack to add pipelines. InterchangeOpenVDB level import may not work properly.")
66   Объявляет — FInterchangeContentImportSettings& AssetImportSettings = ProjectSettings->ContentImportSettings;
68   Объявляет — const FName DefaultPipelineStack = AssetImportSettings.DefaultPipelineStack;
69   Если (AssetImportSettings.PipelineStacks.Contains(DefaultPipelineStack))
71     Объявляет — FInterchangePipelineStack& AssetStack = AssetImportSettings.PipelineStacks[DefaultPipelineStack];
72     Вызывает AssetStack.PerTranslatorPipelines.Add(TranslatorPipelines)
74     Вызывает UE_LOGF(LogInterchangeOpenVDBImport, Log, "InterchangeOpenVDB's pipelines added to default Asset pipeline stack, %ls", *DefaultPipelineStack.ToString())
76   Иначе
78     Вызывает UE_LOGF(LogInterchangeOpenVDBImport, Warning, "Cannot find Interchange default Asset's stack to add pipelines. InterchangeOpenVDB asset import may not work properly.")
81   Если (AssetImportSettings.DefaultPipelineStackOverride.Contains(EInterchangeTranslatorAssetType::Textures))
83     Объявляет — const FName DefaultTextureStack = AssetImportSettings.DefaultPipelineStackOverride[EInterchangeTranslatorAssetType::Textures];
84     Если (AssetImportSettings.PipelineStacks.Contains(DefaultTextureStack))
86       Объявляет — FInterchangePipelineStack& TextureStack = AssetImportSettings.PipelineStacks[DefaultTextureStack];
87       Вызывает TextureStack.PerTranslatorPipelines.Add(TranslatorPipelines)
91       Объявляет — FInterchangeDialogOverride& DialogOverrides = AssetImportSettings.ShowImportDialogOverride.FindOrAdd( EInterchangeTranslatorAssetType::Textures );
95       Объявляет — FInterchangePerTranslatorDialogOverride ImportDialogOverride;
96       Записывает в ImportDialogOverride.Translator значение TranslatorClassPath
97       Записывает в ImportDialogOverride.bShowImportDialog значение true
98       Записывает в ImportDialogOverride.bShowReimportDialog значение true
99       Вызывает DialogOverrides.PerTranslatorImportDialogOverride.Add(ImportDialogOverride)
102     Иначе
104       Вызывает UE_LOGF(LogInterchangeOpenVDBImport, Warning, "Cannot find Interchange default Textures's stack to add pipelines. InterchangeOpenVDB Texture import may not work properly.")
```

<a id="sym-410125"></a>

## FInterchangeOpenVDBImportModule::ShutdownModule

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBImportModule.cpp, строка 121 · function

```
void FInterchangeOpenVDBImportModule::ShutdownModule()
```

AST · строки 121–124

```
123 Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
```

<a id="sym-410126"></a>

## UE::InterchangeOpenVDBTranslator::Private::GridTypeToInterchangeGridType

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 52 · function

```
EVolumeGridElementType UE::InterchangeOpenVDBTranslator::Private::GridTypeToInterchangeGridType(EOpenVDBGridType Type)
```

AST · строки 52–82

```
54 Выбор ветви — switch (Type)
56   Ветка EOpenVDBGridType::Half
57   Ветка EOpenVDBGridType::Half2
58   Ветка EOpenVDBGridType::Half3
59   Ветка EOpenVDBGridType::Half4
61     Возвращает EVolumeGridElementType::Half
63   Ветка EOpenVDBGridType::Float
64   Ветка EOpenVDBGridType::Float2
65   Ветка EOpenVDBGridType::Float3
66   Ветка EOpenVDBGridType::Float4
68     Возвращает EVolumeGridElementType::Float
70   Ветка EOpenVDBGridType::Double
71   Ветка EOpenVDBGridType::Double2
72   Ветка EOpenVDBGridType::Double3
73   Ветка EOpenVDBGridType::Double4
75     Возвращает EVolumeGridElementType::Double
77   Ветка default
79     Возвращает EVolumeGridElementType::Unknown
```

<a id="sym-410127"></a>

## UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::UInterchangeOpenVDBTranslatorImpl

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 87 · function

```
UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::UInterchangeOpenVDBTranslatorImpl()
```

AST · строки 87–90

```
89 Записывает в FileLocks значение new FRWLock[GMaxParallelFileReads]()
```

<a id="sym-410128"></a>

## UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::~UInterchangeOpenVDBTranslatorImpl

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 92 · function

```
UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::~UInterchangeOpenVDBTranslatorImpl()
```

AST · строки 92–95

```
94 Операция — delete[] FileLocks
```

<a id="sym-410129"></a>

## UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::UInterchangeOpenVDBTranslatorImpl

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 97 · prototype

```
UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::UInterchangeOpenVDBTranslatorImpl(const UInterchangeOpenVDBTranslatorImpl & Other)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-410130"></a>

## UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::operator =

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 98 · prototype

```
UInterchangeOpenVDBTranslatorImpl & UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::operator =(const UInterchangeOpenVDBTranslatorImpl & Other)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-410131"></a>

## UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::ClearFileInfoEntries

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 101 · function

```
void UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::ClearFileInfoEntries()
```

AST · строки 101–106

```
103 Объявляет — FWriteScopeLock WriteLock(FileNameToInfoLock);
105 Вызывает FileNameToInfo.Reset()
```

<a id="sym-410132"></a>

## UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::EnsureFileInfoEntries

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 108 · function

```
void UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::EnsureFileInfoEntries(const TArray<FString> & Filenames)
```

AST · строки 108–124

```
110 Объявляет — FWriteScopeLock WriteLock(FileNameToInfoLock);
112 Перебор — for (const FString& Filename : Filenames)
114   Если (FileNameToInfo.Contains(Filename))
116     Переходит к следующей итерации — continue;
119   Объявляет — TUniquePtr<FOpenVDBFileInfo> NewInfo = MakeUnique<FOpenVDBFileInfo>();
120   Записывает в NewInfo->LockIndex значение NextFileLockIndex++
122   Вызывает FileNameToInfo.Add(Filename, MoveTemp(NewInfo))
```

<a id="sym-410133"></a>

## UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::GetOrLoadFileInfo

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 126 · function

```
const FOpenVDBFileInfo * UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::GetOrLoadFileInfo(const FString & Filename)
```

AST · строки 126–177

```
128 Объявляет — FOpenVDBFileInfo* Info = nullptr;
130 Объявляет — FReadScopeLock ReadLock(FileNameToInfoLock);
132 Если (TUniquePtr<FOpenVDBFileInfo>* FoundInfo = FileNameToInfo.Find(Filename))
134   Записывает в Info значение FoundInfo->Get()
137 Если (!Info)
139   Возвращает nullptr
148 Объявляет — FWriteScopeLock WriteLock(FileLocks[Info->LockIndex % GMaxParallelFileReads]);
150 Если (!Info->bFailed && Info->FileBytes.Num() == 0)
152   Если (!FPaths::FileExists(Filename))
154     Вызывает UE_LOGF(LogInterchangeOpenVDBImport, Error, "OpenVDB file could not be found: %ls", *Filename)
155     Записывает в Info->bFailed значение true
156     Возвращает nullptr
159   Если (!FFileHelper::LoadFileToArray(Info->FileBytes, *Filename))
161     Вызывает UE_LOGF(LogInterchangeOpenVDBImport, Error, "OpenVDB file could not be loaded: %ls", *Filename)
162     Записывает в Info->bFailed значение true
163     Возвращает nullptr
166   Объявляет — const bool bCreateStrings = true;
167   Если (!GetOpenVDBGridInfo(Info->FileBytes, bCreateStrings, &Info->GridInfo))
169     Вызывает UE_LOGF(LogInterchangeOpenVDBImport, Error, "Failed to read OpenVDB file: %ls", *Filename)
170     Записывает в Info->bFailed значение true
171     Возвращает nullptr
176 Возвращает Info
```

<a id="sym-410134"></a>

## UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::GetAllFileInfo

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 179 · function

```
const TMap<FString,TUniquePtr<FOpenVDBFileInfo>> & UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl::GetAllFileInfo() const
```

Границы Ctags · строки 179–182

```
181 Возвращает FileNameToInfo
```

<a id="sym-410135"></a>

## UInterchangeOpenVDBTranslator::UInterchangeOpenVDBTranslator

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 204 · function

```
UInterchangeOpenVDBTranslator::UInterchangeOpenVDBTranslator()
```

AST · строки 204–207

```
205 Инициализирует — : Impl(MakeUnique<UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl>())
206 Пустое тело функции.
```

<a id="sym-410136"></a>

## UInterchangeOpenVDBTranslator::GetTranslatorType

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 209 · function

```
EInterchangeTranslatorType UInterchangeOpenVDBTranslator::GetTranslatorType() const
```

AST · строки 209–212

```
211 Возвращает EInterchangeTranslatorType::Assets
```

<a id="sym-410137"></a>

## UInterchangeOpenVDBTranslator::GetSupportedAssetTypes

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 214 · function

```
EInterchangeTranslatorAssetType UInterchangeOpenVDBTranslator::GetSupportedAssetTypes() const
```

AST · строки 214–217

```
216 Возвращает EInterchangeTranslatorAssetType::Textures
```

<a id="sym-410138"></a>

## UInterchangeOpenVDBTranslator::CanImportSourceData

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 219 · function

```
bool UInterchangeOpenVDBTranslator::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

AST · строки 219–235

```
223 Объявляет — UObject* ContextObject = InSourceData->GetContextObjectByTag(UE::Interchange::USD::USDContextTag);
224 Если (ContextObject)
226   Объявляет — const bool bIncludeDot = false;
227   Объявляет — const FString Extension = FPaths::GetExtension(InSourceData->GetFilename(), bIncludeDot).ToLower();
228   Если (Extension == TEXT("vdb"))
230     Возвращает true
234 Возвращает Super::CanImportSourceData(InSourceData)
```

<a id="sym-410139"></a>

## UInterchangeOpenVDBTranslator::GetSupportedFormats

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 237 · function

```
TArray<FString> UInterchangeOpenVDBTranslator::GetSupportedFormats() const
```

AST · строки 237–246

```
239 Объявляет — TArray<FString> Extensions;
245 Возвращает Extensions
```

<a id="sym-410140"></a>

## UInterchangeOpenVDBTranslator::Translate

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 248 · function

```
bool UInterchangeOpenVDBTranslator::Translate(UInterchangeBaseNodeContainer & NodeContainer) const
```

AST · строки 248–387

```
250 Ветка препроцессора — #if WITH_EDITOR && OPENVDB_AVAILABLE
251   Объявляет — using namespace UE::InterchangeOpenVDBTranslator::Private;
256   Объявляет — UInterchangeOpenVDBTranslatorImpl* ImplPtr = Impl.Get();
257   Если (!ImplPtr)
259     Возвращает false
262   Объявляет — UInterchangeVolumeTranslatorSettings* Settings = Cast<UInterchangeVolumeTranslatorSettings>(GetSettings());
263   Если (!Settings)
265     Возвращает false
269   Объявляет — TArray<FString> Filenames;
271   Объявляет — const FString MainFilename = GetSourceData()->GetFilename();
273   Если (Settings->bTranslateAdjacentNumberedFiles)
275     Записывает в Filenames значение FindOpenVDBSequenceFileNames(MainFilename)
277   Иначе
279     Записывает в Filenames значение {MainFilename}
287   Объявляет — FString AnimationID = Settings->AnimationID;
288   Если (AnimationID.IsEmpty() && Filenames.Num() > 1)
290     Объявляет — FSHA1 SHA1;
291     Перебор — for (const FString& Filename : Filenames)
293       Вызывает SHA1.UpdateWithString(*Filename, Filename.Len())
295     Вызывает SHA1.Final()
297     Объявляет — FSHAHash FilePathHash;
298     Вызывает SHA1.GetHash(&FilePathHash.Hash[0])
299     Записывает в AnimationID значение FilePathHash.ToString()
303   Вызывает ImplPtr->ClearFileInfoEntries()
304   Вызывает ImplPtr->EnsureFileInfoEntries(Filenames)
307   Объявляет — const int32 NumBatches = Filenames.Num();
308   Вызывает ParallelFor( NumBatches, [ImplPtr, &Filenames](int32 FilenameIndex) { const FString& Filename = Filenames[FilenameIndex]; ImplPtr->GetOrLoadFileInfo(Filename); } )
319   Цикл — for (int32 FilenameIndex = 0; FilenameIndex < Filenames.Num(); ++FilenameIndex)
321     Объявляет — const FString& Filename = Filenames[FilenameIndex];
322     Объявляет — const FOpenVDBFileInfo* FileInfo = ImplPtr->GetOrLoadFileInfo(Filenames[FilenameIndex]);
323     Если (!FileInfo)
325       Переходит к следующей итерации — continue;
328     Объявляет — const static FString VolumePrefix = TEXT("\\Volume\\");
329     Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(Filename);
336     Объявляет — const FString VolumeNodeUid = VolumePrefix + Filename + TEXT("\\") + AnimationID;
339     Объявляет — UInterchangeVolumeNode* VolumeNode = nullptr;
341     Объявляет — const UInterchangeVolumeNode* Node = Cast<UInterchangeVolumeNode>(NodeContainer.GetNode(VolumeNodeUid));
342     Если (Node)
344       Переходит к следующей итерации — continue;
347     Записывает в VolumeNode значение NewObject<UInterchangeVolumeNode>(&NodeContainer)
348     Вызывает NodeContainer.SetupNode(VolumeNode, VolumeNodeUid, BaseFilename, EInterchangeNodeContainerType::TranslatedAsset)
349     Вызывает VolumeNode->SetAssetName(VolumeNodeUid)
350     Вызывает VolumeNode->SetCustomFileName(Filename)
351     Если (!AnimationID.IsEmpty())
353       Вызывает VolumeNode->SetCustomAnimationID(AnimationID)
354       Вызывает VolumeNode->AddCustomFrameIndexInAnimation(FilenameIndex)
359     Перебор — for (const FOpenVDBGridInfo& GridInfo : FileInfo->GridInfo)
361       Объявляет — const FString& GridName = GridInfo.Name;
362       Объявляет — const FString GridNodeUid = VolumeNodeUid + TEXT("_") + GridName;
364       Объявляет — const UInterchangeVolumeGridNode* Node = Cast<UInterchangeVolumeGridNode>(NodeContainer.GetNode(VolumeNodeUid));
365       Если (Node)
367         Переходит к следующей итерации — continue;
370       Объявляет — UInterchangeVolumeGridNode* GridNode = NewObject<UInterchangeVolumeGridNode>(&NodeContainer);
371       Вызывает NodeContainer.SetupNode(GridNode, GridNodeUid, GridName, EInterchangeNodeContainerType::TranslatedAsset, VolumeNodeUid)
372       Вызывает GridNode->SetCustomElementType(GridTypeToInterchangeGridType(GridInfo.Type))
373       Вызывает GridNode->SetCustomNumComponents(GridInfo.NumComponents)
374       Вызывает GridNode->SetCustomGridTransform(GridInfo.Transform)
375       Вызывает GridNode->SetCustomGridActiveAABBMin(GridInfo.VolumeActiveAABBMin)
376       Вызывает GridNode->SetCustomGridActiveAABBMax(GridInfo.VolumeActiveAABBMax)
377       Вызывает GridNode->SetCustomGridActiveDimensions(GridInfo.VolumeActiveDim)
379       Вызывает VolumeNode->AddCustomGridDependency(GridNodeUid)
383   Возвращает true
384   Ветка препроцессора — #else
385     Возвращает false
```

<a id="sym-410141"></a>

## UInterchangeOpenVDBTranslator::Translate::__anona6e8070e0102

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 311 · function

```
UInterchangeOpenVDBTranslator::Translate::__anona6e8070e0102(int32 FilenameIndex)
```

Лямбда AST · строки 311–314

```
310 Захват лямбды — [ImplPtr, &Filenames]
312 Объявляет — const FString& Filename = Filenames[FilenameIndex];
313 Вызывает ImplPtr->GetOrLoadFileInfo(Filename)
```

<a id="sym-410142"></a>

## UInterchangeOpenVDBTranslator::ReleaseSource

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 389 · function

```
void UInterchangeOpenVDBTranslator::ReleaseSource()
```

AST · строки 389–406

```
391 Ветка препроцессора — #if WITH_EDITOR
392   Объявляет — UE::InterchangeOpenVDBTranslator::Private::UInterchangeOpenVDBTranslatorImpl* ImplPtr = Impl.Get();
393   Если (!ImplPtr)
395     Завершает вызов без значения
398   Вызывает ImplPtr->ClearFileInfoEntries()
400   Если (TranslatorSettings)
402     Вызывает TranslatorSettings->ClearFlags(RF_Standalone)
403     Записывает в TranslatorSettings значение nullptr
```

<a id="sym-410143"></a>

## UInterchangeOpenVDBTranslator::GetSettings

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 408 · function

```
UInterchangeTranslatorSettings * UInterchangeOpenVDBTranslator::GetSettings() const
```

AST · строки 408–434

```
410 Ветка препроцессора — #if WITH_EDITOR
411   Объявляет — using namespace UE::InterchangeOpenVDBTranslator::Private;
413   Объявляет — UInterchangeOpenVDBTranslatorImpl* ImplPtr = Impl.Get();
414   Если (!ImplPtr)
416     Возвращает nullptr
419   Если (!TranslatorSettings)
421     Записывает в TranslatorSettings значение DuplicateObject<UInterchangeVolumeTranslatorSettings>( UInterchangeVolumeTranslatorSettings::StaticClass()->GetDefaultObject<UInterchangeVolumeTranslatorSettings>(), GetTransientPackage() )
425     Вызывает TranslatorSettings->LoadSettings()
426     Вызывает TranslatorSettings->ClearFlags(RF_ArchetypeObject)
427     Вызывает TranslatorSettings->SetFlags(RF_Standalone)
428     Вызывает TranslatorSettings->ClearInternalFlags(EInternalObjectFlags::Async)
430   Возвращает TranslatorSettings
431   Ветка препроцессора — #else
432     Возвращает nullptr
```

<a id="sym-410144"></a>

## UInterchangeOpenVDBTranslator::SetSettings

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 436 · function

```
void UInterchangeOpenVDBTranslator::SetSettings(const UInterchangeTranslatorSettings * InterchangeTranslatorSettings)
```

AST · строки 436–462

```
438 Ветка препроцессора — #if WITH_EDITOR
439   Объявляет — using namespace UE::InterchangeOpenVDBTranslator::Private;
441   Объявляет — UInterchangeOpenVDBTranslatorImpl* ImplPtr = Impl.Get();
442   Если (!ImplPtr)
444     Завершает вызов без значения
447   Если (TranslatorSettings)
449     Вызывает TranslatorSettings->ClearFlags(RF_Standalone)
450     Вызывает TranslatorSettings->ClearInternalFlags(EInternalObjectFlags::Async)
451     Записывает в TranslatorSettings значение nullptr
453   Если (const UInterchangeVolumeTranslatorSettings* OpenVDBTranslatorSettings = Cast<UInterchangeVolumeTranslatorSettings>( InterchangeTranslatorSettings ))
457     Записывает в TranslatorSettings значение DuplicateObject<UInterchangeVolumeTranslatorSettings>(OpenVDBTranslatorSettings, GetTransientPackage())
458     Вызывает TranslatorSettings->ClearInternalFlags(EInternalObjectFlags::Async)
459     Вызывает TranslatorSettings->SetFlags(RF_Standalone)
```

<a id="sym-410145"></a>

## UInterchangeOpenVDBTranslator::GetVolumePayloadData

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Private/InterchangeOpenVDBTranslator.cpp, строка 464 · function

```
TOptional<UE::Interchange::FVolumePayloadData> UInterchangeOpenVDBTranslator::GetVolumePayloadData(const UE::Interchange::FVolumePayloadKey & PayloadKey) const
```

AST · строки 464–528

```
468 Ветка препроцессора — #if WITH_EDITOR && OPENVDB_AVAILABLE
469   Объявляет — using namespace UE::InterchangeOpenVDBTranslator::Private;
471   Объявляет — UInterchangeOpenVDBTranslatorImpl* ImplPtr = Impl.Get();
472   Если (!ImplPtr)
474     Возвращает {}
479   Объявляет — const FOpenVDBFileInfo* FoundInfo = nullptr;
481   Вызывает ImplPtr->EnsureFileInfoEntries({PayloadKey.FileName})
483   Записывает в FoundInfo значение ImplPtr->GetOrLoadFileInfo(PayloadKey.FileName)
484   Если (!FoundInfo)
486     Возвращает {}
491   Объявляет — FOpenVDBImportOptions ImportOptions;
493   Записывает в ImportOptions.bIsSequence значение PayloadKey.AssignmentInfo.bIsSequence
495   Цикл — for (int32 TextureIndex = 0; TextureIndex < ImportOptions.Attributes.Num(); ++TextureIndex)
497     Объявляет — const UE::Interchange::Volume::FTextureInfo& InTextureInfo = PayloadKey.AssignmentInfo.Attributes[TextureIndex];
498     Объявляет — FOpenVDBSparseVolumeAttributesDesc& OutTextureInfo = ImportOptions.Attributes[TextureIndex];
500     Операция — static_assert((int)ESparseVolumeAttributesFormat::Unorm8 == (int)EInterchangeSparseVolumeTextureFormat::Unorm8);
501     Операция — static_assert((int)ESparseVolumeAttributesFormat::Float16 == (int)EInterchangeSparseVolumeTextureFormat::Float16);
502     Операция — static_assert((int)ESparseVolumeAttributesFormat::Float32 == (int)EInterchangeSparseVolumeTextureFormat::Float32);
503     Записывает в OutTextureInfo.Format значение static_cast<ESparseVolumeAttributesFormat>(InTextureInfo.Format)
505     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < OutTextureInfo.Mappings.Num(); ++ChannelIndex)
507       Записывает в OutTextureInfo.Mappings[ChannelIndex].SourceComponentIndex значение InTextureInfo.Mappings[ChannelIndex].SourceComponentIndex
508       Записывает в OutTextureInfo.Mappings[ChannelIndex].SourceGridIndex значение InTextureInfo.Mappings[ChannelIndex].SourceGridIndex
513   Объявляет — UE::Interchange::FVolumePayloadData Result;
514   Объявляет — bool bSucess = ConvertOpenVDBToSparseVolumeTexture( const_cast<TArray64<uint8>&>(FoundInfo->FileBytes), // This function needs non-const access but it shouldn't ever write to anything ImportOptions, PayloadKey.VolumeBoundsMin, Result.TextureData, Result.Transform );
521   Если (bSucess)
523     Возвращает Result
527 Возвращает {}
```

<a id="sym-410146"></a>

## FInterchangeOpenVDBImportModule::StartupModule

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBImportModule.h, строка 10 · prototype

```
void FInterchangeOpenVDBImportModule::StartupModule()
```

[Разбор связанной реализации](symbols-0411.md#sym-410123)

<a id="sym-410147"></a>

## FInterchangeOpenVDBImportModule::ShutdownModule

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBImportModule.h, строка 11 · prototype

```
void FInterchangeOpenVDBImportModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0411.md#sym-410125)

<a id="sym-410148"></a>

## UInterchangeOpenVDBTranslator::UInterchangeOpenVDBTranslator

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBTranslator.h, строка 31 · prototype

```
UInterchangeOpenVDBTranslator::UInterchangeOpenVDBTranslator()
```

[Разбор связанной реализации](symbols-0411.md#sym-410135)

<a id="sym-410149"></a>

## UInterchangeOpenVDBTranslator::GetTranslatorType

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBTranslator.h, строка 34 · prototype

```
EInterchangeTranslatorType UInterchangeOpenVDBTranslator::GetTranslatorType() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410136)

Комментарий исходника

```
Begin UInterchangeTranslatorBase interface
```

<a id="sym-410150"></a>

## UInterchangeOpenVDBTranslator::GetSupportedAssetTypes

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBTranslator.h, строка 35 · prototype

```
EInterchangeTranslatorAssetType UInterchangeOpenVDBTranslator::GetSupportedAssetTypes() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410137)

<a id="sym-410151"></a>

## UInterchangeOpenVDBTranslator::CanImportSourceData

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBTranslator.h, строка 36 · prototype

```
bool UInterchangeOpenVDBTranslator::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

[Разбор связанной реализации](symbols-0411.md#sym-410138)

<a id="sym-410152"></a>

## UInterchangeOpenVDBTranslator::GetSupportedFormats

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBTranslator.h, строка 37 · prototype

```
TArray<FString> UInterchangeOpenVDBTranslator::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410139)

<a id="sym-410153"></a>

## UInterchangeOpenVDBTranslator::Translate

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBTranslator.h, строка 38 · prototype

```
bool UInterchangeOpenVDBTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0411.md#sym-410140)

<a id="sym-410154"></a>

## UInterchangeOpenVDBTranslator::ReleaseSource

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBTranslator.h, строка 39 · prototype

```
void UInterchangeOpenVDBTranslator::ReleaseSource()
```

[Разбор связанной реализации](symbols-0411.md#sym-410142)

<a id="sym-410155"></a>

## UInterchangeOpenVDBTranslator::GetSettings

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBTranslator.h, строка 40 · prototype

```
UInterchangeTranslatorSettings * UInterchangeOpenVDBTranslator::GetSettings() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410143)

<a id="sym-410156"></a>

## UInterchangeOpenVDBTranslator::SetSettings

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBTranslator.h, строка 41 · prototype

```
void UInterchangeOpenVDBTranslator::SetSettings(const UInterchangeTranslatorSettings * InterchangeTranslatorSettings)
```

[Разбор связанной реализации](symbols-0411.md#sym-410144)

<a id="sym-410157"></a>

## UInterchangeOpenVDBTranslator::GetVolumePayloadData

Plugins/Interchange/Extensions/OpenVDB/Source/Import/Public/InterchangeOpenVDBTranslator.h, строка 45 · prototype

```
TOptional<UE::Interchange::FVolumePayloadData> UInterchangeOpenVDBTranslator::GetVolumePayloadData(const UE::Interchange::FVolumePayloadKey & PayloadKey) const
```

[Разбор связанной реализации](symbols-0411.md#sym-410145)

Комментарий исходника

```
Begin Interchange payload interfaces
```

<a id="sym-410158"></a>

## FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsAssetTypeTracker.cpp, строка 8 · function

```
void FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UClass * AssetClass,const FString & DisplayName)
```

AST · строки 8–20

```
10 Если (!AssetClass)
12   Завершает вызов без значения
15 Если (!RegisteredAssetClasses.Contains(AssetClass))
17   Вызывает RegisteredAssetClasses.Emplace(AssetClass)
18   Вызывает AssetClassPathToDisplayNameMap.Emplace(AssetClass, DisplayName)
```

<a id="sym-410159"></a>

## FInterchangeAnalyticsAssetTypeTracker::GetAssetTypeFrequenceMap

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsAssetTypeTracker.cpp, строка 22 · function

```
TMap<FString,int32> FInterchangeAnalyticsAssetTypeTracker::GetAssetTypeFrequenceMap(const TArray<TObjectPtr<UObject>> & InObjects,bool bIncludeUntrackedClasses)
```

AST · строки 22–27

```
24 Объявляет — TMap<FString, int32> FrequncyMap;
25 Вызывает AppendAssetTypeFrequenceMap(InObjects, FrequncyMap, bIncludeUntrackedClasses)
26 Возвращает FrequncyMap
```

<a id="sym-410160"></a>

## FInterchangeAnalyticsAssetTypeTracker::AppendAssetTypeFrequenceMap

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsAssetTypeTracker.cpp, строка 29 · function

```
void FInterchangeAnalyticsAssetTypeTracker::AppendAssetTypeFrequenceMap(const TArray<TObjectPtr<UObject>> & InObjects,TMap<FString,int32> & OutFreqMap,bool bIncludeUntrackedClasses)
```

AST · строки 29–56

```
31 Перебор — for (const TObjectPtr<UObject>& Object : InObjects)
33   Если (!Object)
35     Переходит к следующей итерации — continue;
38   Объявляет — bool bAssetClassFound = false;
39   Перебор — for (const UClass* AssetClass : RegisteredAssetClasses)
41     Если (Object->GetClass()->IsChildOf(AssetClass))
43       Объявляет — int32& Frequncy = OutFreqMap.FindOrAdd(AssetClassPathToDisplayNameMap.FindChecked(AssetClass));
44       Операция — Frequncy++
45       Записывает в bAssetClassFound значение true
46       Выходит из ближайшего цикла или switch — break;
50   Если (!bAssetClassFound && bIncludeUntrackedClasses)
52     Объявляет — int32& Frequency = OutFreqMap.FindOrAdd(TEXT("UntrackedAssets"));
53     Операция — Frequency++
```

<a id="sym-410161"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInterchangeAnalytics,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-410162"></a>

## UE::Interchange::AnalyticsHelpers::FAnalyticsJsonWriter::FAnalyticsJsonWriter

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 27 · function

```
UE::Interchange::AnalyticsHelpers::FAnalyticsJsonWriter::FAnalyticsJsonWriter(FString * Out)
```

AST · строки 27–29

```
27 Инициализирует — : TJsonStringWriter<TCondensedJsonPrintPolicy<TCHAR>>(Out, 0)
28 Пустое тело функции.
```

<a id="sym-410163"></a>

## UE::Interchange::AnalyticsHelpers::GetWarningsErrorsMapAsJsonFragment

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 32 · function

```
FJsonFragment UE::Interchange::AnalyticsHelpers::GetWarningsErrorsMapAsJsonFragment(const TMap<FString,int32> & InFreqMap)
```

AST · строки 32–47

```
34 Объявляет — FString ReturnValue;
35 Объявляет — FAnalyticsJsonWriter JsonWriter(&ReturnValue);
36 Вызывает JsonWriter.WriteArrayStart()
37 Перебор — for (const TPair<FString, int32>& FreqMapPair : InFreqMap)
39   Вызывает JsonWriter.WriteObjectStart()
40   Вызывает JsonWriter.WriteValue(TEXT("MessageKey"), FreqMapPair.Key)
41   Вызывает JsonWriter.WriteValue(TEXT("MessageCount"), FreqMapPair.Value)
42   Вызывает JsonWriter.WriteObjectEnd()
44 Вызывает JsonWriter.WriteArrayEnd()
45 Вызывает JsonWriter.Close()
46 Возвращает FJsonFragment(MoveTemp(ReturnValue))
```

<a id="sym-410164"></a>

## UE::Interchange::AnalyticsHelpers::GetPrimarySourceDataMetadataAsJsonFragment

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 49 · function

```
FJsonFragment UE::Interchange::AnalyticsHelpers::GetPrimarySourceDataMetadataAsJsonFragment(const UInterchangeSourceData * InSourceData,const UInterchangeSourceNode * InSourceNode)
```

AST · строки 49–74

```
51 Объявляет — FString ReturnValue;
52 Объявляет — FAnalyticsJsonWriter JsonWriter(&ReturnValue);
54 Объявляет — TMap<FString, FString> ExtraInfoMap;
55 Если (InSourceNode)
57   Вызывает InSourceNode->GetExtraInformation(ExtraInfoMap)
60 Объявляет — const FString DefaultValue("N/A");
62 Объявляет — const FString ApplicationVendor = ExtraInfoMap.FindRef(FSourceNodeExtraInfoStaticData::GetApplicationVendorExtraInfoKey(), DefaultValue);
63 Объявляет — const FString ApplicationName = ExtraInfoMap.FindRef(FSourceNodeExtraInfoStaticData::GetApplicationNameExtraInfoKey(), DefaultValue);
64 Объявляет — const FString ApplicationVersion = ExtraInfoMap.FindRef(FSourceNodeExtraInfoStaticData::GetApplicationVersionExtraInfoKey(), DefaultValue);
66 Вызывает JsonWriter.WriteObjectStart()
67 Вызывает JsonWriter.WriteValue(TEXT("SourceExtension"), FPaths::GetExtension(InSourceData->GetFilename()))
68 Вызывает JsonWriter.WriteValue(TEXT("ApplicationVendor"), ApplicationVendor)
69 Вызывает JsonWriter.WriteValue(TEXT("ApplicationName"), ApplicationName)
70 Вызывает JsonWriter.WriteValue(TEXT("ApplicationVersion"), ApplicationVersion)
71 Вызывает JsonWriter.WriteObjectEnd()
72 Вызывает JsonWriter.Close()
73 Возвращает FJsonFragment(MoveTemp(ReturnValue))
```

<a id="sym-410165"></a>

## UE::Interchange::AnalyticsHelpers::GetAssetTypeFrequencyMapAsJsonFragment

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 76 · function

```
FJsonFragment UE::Interchange::AnalyticsHelpers::GetAssetTypeFrequencyMapAsJsonFragment(const TMap<FString,int32> & InFreqMap)
```

AST · строки 76–89

```
78 Объявляет — FString ReturnValue;
79 Объявляет — FAnalyticsJsonWriter JsonWriter(&ReturnValue);
81 Вызывает JsonWriter.WriteObjectStart()
82 Перебор — for (const TPair<FString, int32>& AssetTypeFreqPair : InFreqMap)
84   Вызывает JsonWriter.WriteValue(AssetTypeFreqPair.Key, AssetTypeFreqPair.Value)
86 Вызывает JsonWriter.WriteObjectEnd()
87 Вызывает JsonWriter.Close()
88 Возвращает FJsonFragment(MoveTemp(ReturnValue))
```

<a id="sym-410166"></a>

## UE::Interchange::AnalyticsHelpers::ExtractNamespace

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 91 · function

```
bool UE::Interchange::AnalyticsHelpers::ExtractNamespace(const FText & Text,FString & OutTextNamespaceId)
```

AST · строки 91–114

```
93 Объявляет — FText TextToUse = Text;
95 Объявляет — TArray<FHistoricTextFormatData> TextHistory;
96 Вызывает FTextInspector::GetHistoricFormatData(Text, TextHistory)
97 Если (TextHistory.Num() > 0)
99   Объявляет — const FHistoricTextFormatData& FmtData = TextHistory[0];
100   Записывает в TextToUse значение FmtData.SourceFmt.GetSourceText()
103 Объявляет — const TOptional<FString> TextNamespace = FTextInspector::GetNamespace(TextToUse);
104 Объявляет — const TOptional<FString> TextKey = FTextInspector::GetKey(TextToUse);
106 Если (TextNamespace.IsSet() && TextKey.IsSet())
108   Записывает в OutTextNamespaceId значение FString::Printf(TEXT("%s_%s"), *TextNamespace.GetValue(), *TextKey.GetValue())
109   Возвращает true
112 Записывает в OutTextNamespaceId значение FString("UnknownError")
113 Возвращает false
```

<a id="sym-410167"></a>

## UE::Interchange::AnalyticsHelpers::CollectResultsContainerWarningAndErrors

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 116 · function

```
void UE::Interchange::AnalyticsHelpers::CollectResultsContainerWarningAndErrors(const UInterchangeResultsContainer * ResultContainer,TMap<FString,int32> & WarningTypes,TMap<FString,int32> & ErrorTypes)
```

AST · строки 116–158

```
118 Объявляет — TArray<UInterchangeResult*> InterchangeResults = ResultContainer->GetResults();
120 Перебор — for (const UInterchangeResult* InterchangeResult : InterchangeResults)
122   Объявляет — using namespace UE::Interchange::Private;
124   Выбор ветви — switch (InterchangeResult->GetResultType())
126     Ветка EInterchangeResultType::Success
127       Выходит из ближайшего цикла или switch — break;
128     Ветка EInterchangeResultType::Warning
130       Объявляет — FString OutWarningAttribValue;
131       Если (ExtractNamespace(InterchangeResult->GetText(), OutWarningAttribValue))
133         Объявляет — int32& Frequency = WarningTypes.FindOrAdd(OutWarningAttribValue);
134         Операция — Frequency++
136       Иначе
138         Вызывает UE_LOGF(LogInterchangeAnalytics, Error, "Failed to extract Analytic Attribute Value from %ls", *(InterchangeResult->GetText().ToString()))
140       Выходит из ближайшего цикла или switch — break;
142     Ветка EInterchangeResultType::Error
144       Объявляет — FString OutErrorAttribValue;
145       Если (ExtractNamespace(InterchangeResult->GetText(), OutErrorAttribValue))
147         Объявляет — int32& Frequency = ErrorTypes.FindOrAdd(OutErrorAttribValue);
148         Операция — Frequency++
150       Иначе
152         Вызывает UE_LOGF(LogInterchangeAnalytics, Error, "Failed to extract Analytic Attribute Value from %ls", *(InterchangeResult->GetText().ToString()))
154       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-410168"></a>

## UInterchangeAnalyticsHandlerDefault::Execute_Append

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 161 · function

```
void UInterchangeAnalyticsHandlerDefault::Execute_Append(const FString & Identifier,const TArray<FAnalyticsEventAttribute> & ToAdd)
```

AST · строки 161–165

```
163 Объявляет — TArray<FAnalyticsEventAttribute>& Analytics = AnalyticsAttributes.FindOrAdd(Identifier);
164 Вызывает Analytics.Append(ToAdd)
```

<a id="sym-410169"></a>

## UInterchangeAnalyticsHandlerDefault::Execute_Add

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 167 · function

```
void UInterchangeAnalyticsHandlerDefault::Execute_Add(const FString & Identifier,const FAnalyticsEventAttribute & Entry)
```

AST · строки 167–171

```
169 Объявляет — TArray<FAnalyticsEventAttribute>& Analytics = AnalyticsAttributes.FindOrAdd(Identifier);
170 Вызывает Analytics.Add(Entry)
```

<a id="sym-410170"></a>

## UInterchangeAnalyticsHandlerDefault::Execute_Clear

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 173 · function

```
void UInterchangeAnalyticsHandlerDefault::Execute_Clear(const FString & Identifier)
```

Передаёт управление AnalyticsAttributes.Remove с аргументами Identifier. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает AnalyticsAttributes.Remove(Identifier)
```

<a id="sym-410171"></a>

## UInterchangeAnalyticsHandlerDefault::Execute_Flush

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 178 · function

```
void UInterchangeAnalyticsHandlerDefault::Execute_Flush()
```

AST · строки 178–196

```
180 Если (FEngineAnalytics::IsAvailable())
182   Объявляет — const FAnalyticsEventAttribute InterchangeAnalyticsIDAttribute = GetAnalyticsIDAttribute();
184   Перебор — for (TPair<FString, TArray<FAnalyticsEventAttribute>>& AnalyticsPerIdentifier : AnalyticsAttributes)
186     Объявляет — TArray<FAnalyticsEventAttribute> ModifiedAttributes;
187     Вызывает ModifiedAttributes.Reserve(AnalyticsPerIdentifier.Value.Num() + 1)
188     Записывает в ModifiedAttributes значение MoveTemp(AnalyticsPerIdentifier.Value)
189     Вызывает ModifiedAttributes.Add(InterchangeAnalyticsIDAttribute)
191     Вызывает FEngineAnalytics::GetProvider().RecordEvent(AnalyticsPerIdentifier.Key, ModifiedAttributes)
194   Вызывает AnalyticsAttributes.Empty()
```

<a id="sym-410172"></a>

## UInterchangeAnalyticsHandlerDefault::SendImmediate

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 198 · function

```
void UInterchangeAnalyticsHandlerDefault::SendImmediate(const FString & Identifier,TArray<FAnalyticsEventAttribute> Attributes) const
```

AST · строки 198–205

```
200 Если (FEngineAnalytics::IsAvailable())
202   Вызывает Attributes.Add(GetAnalyticsIDAttribute())
203   Вызывает FEngineAnalytics::GetProvider().RecordEvent(Identifier, Attributes)
```

<a id="sym-410173"></a>

## UInterchangeAnalyticsHandlerDefault::SendPipelineAnalytics

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 207 · function

```
void UInterchangeAnalyticsHandlerDefault::SendPipelineAnalytics(UInterchangePipelineBase & Pipeline,const int32 AsyncHelperUniqueId,const FString & ParentPipeline) const
```

AST · строки 207–254

```
209 Объявляет — int32 PortFlags = 0;
210 Объявляет — UClass* Class = Pipeline.GetClass();
211 Объявляет — FString PipelineChainName = ParentPipeline.IsEmpty() ? Pipeline.GetName() : ParentPipeline + TEXT(".") + Pipeline.GetName();
213 Объявляет — TArray<FAnalyticsEventAttribute> PipelineAttribs;
214 Вызывает PipelineAttribs.Add(FAnalyticsEventAttribute(TEXT("UniqueId"), AsyncHelperUniqueId))
215 Вызывает PipelineAttribs.Add(FAnalyticsEventAttribute(TEXT("Name"), PipelineChainName))
216 Вызывает PipelineAttribs.Add(FAnalyticsEventAttribute(TEXT("Class"), Class->GetName()))
218 Цикл — for (TPropertyValueIterator<FProperty> It( Pipeline.GetClass(), &Pipeline, EPropertyValueIteratorFlags::FullRecursion, EFieldIteratorFlags::ExcludeDeprecated); It; ++It)
226   Если (!Pipeline.CanAddPropertyToAnalytics(It))
228     Вызывает It.SkipRecursiveProperty()
229     Переходит к следующей итерации — continue;
232   Объявляет — const FProperty* Property = It.Key();
233   Объявляет — const void* PropertyValue = It.Value();
235   Объявляет — const FObjectProperty* SubObject = CastField<FObjectProperty>(Property);
236   Объявляет — UInterchangePipelineBase* SubPipeline = SubObject ? Cast<UInterchangePipelineBase>(SubObject->GetObjectPropertyValue(PropertyValue)) : nullptr;
238   Если (SubPipeline)
241     Если (SubPipeline->IsInOuter(&Pipeline))
244       Вызывает SendPipelineAnalytics(*SubPipeline, AsyncHelperUniqueId, PipelineChainName)
247   Иначе
249     Вызывает Pipeline.AddPropertyAnalytics(It, PipelineAttribs)
253 Вызывает SendImmediate(GetPipelineAnalyticsEventIdentifier(), PipelineAttribs)
```

<a id="sym-410174"></a>

## UInterchangeAnalyticsHandlerDefault::Send

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 256 · function

```
void UInterchangeAnalyticsHandlerDefault::Send(const TArray<UInterchangePipelineBase * > & Pipelines,const int32 AsyncHelperUniqueId)
```

AST · строки 256–272

```
258 Если (!FEngineAnalytics::IsAvailable())
260   Завершает вызов без значения
263 Перебор — for (UInterchangePipelineBase* Pipeline : Pipelines)
265   Если (!Pipeline)
267     Переходит к следующей итерации — continue;
270   Вызывает SendPipelineAnalytics(*Pipeline, AsyncHelperUniqueId, FString())
```

<a id="sym-410175"></a>

## UInterchangeAnalyticsHandlerDefault::Send

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsHandlerDefault.cpp, строка 274 · function

```
void UInterchangeAnalyticsHandlerDefault::Send(const FInterchangeImportResultAnalyticsInfo & ImportResultAnalyticsInfo)
```

AST · строки 274–331

```
276 Если (ImportResultAnalyticsInfo.bCancel || !FEngineAnalytics::IsAvailable())
278   Завершает вызов без значения
281 Объявляет — using namespace UE::Interchange::AnalyticsHelpers;
283 Объявляет — TArray<FAnalyticsEventAttribute> Attribs;
285 Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("UniqueId"), ImportResultAnalyticsInfo.UniqueId))
286 Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("IsCanceled"), ImportResultAnalyticsInfo.bCancel))
289 Объявляет — const UInterchangeSourceData* PrimarySourceData = ImportResultAnalyticsInfo.PrimarySourceData;
290 Объявляет — const UInterchangeSourceNode* PrimarySourceNode = ImportResultAnalyticsInfo.PrimarySourceNode;
291 Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("PrimarySourceDataMetadata"), GetPrimarySourceDataMetadataAsJsonFragment(PrimarySourceData, PrimarySourceNode)))
294 Объявляет — int32 ImportedObjectCount = 0;
295 Объявляет — TMap<FString, int32> AssetTypeFrequencyMap;
296 Объявляет — constexpr bool bIncludeUntrackedAssets = true;
297 Перебор — for (const TPair<int32, TArray<TObjectPtr<UObject>>>& SourceIndexAndImportedAssets : ImportResultAnalyticsInfo.ImportedAssetsPerSourceIndex)
299   Обновляет ImportedObjectCount операцией += с SourceIndexAndImportedAssets.Value.Num()
300   Вызывает FInterchangeAnalyticsAssetTypeTracker::AppendAssetTypeFrequenceMap(SourceIndexAndImportedAssets.Value, AssetTypeFrequencyMap, bIncludeUntrackedAssets)
303 Перебор — for (const TPair<int32, TArray<TObjectPtr<UObject>>>& SourceIndexAndImportedSceneObjects : ImportResultAnalyticsInfo.ImportedSceneObjectsPerSourceIndex)
305   Обновляет ImportedObjectCount операцией += с SourceIndexAndImportedSceneObjects.Value.Num()
306   Вызывает FInterchangeAnalyticsAssetTypeTracker::AppendAssetTypeFrequenceMap(SourceIndexAndImportedSceneObjects.Value, AssetTypeFrequencyMap, bIncludeUntrackedAssets)
309 Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("ImportObjectCount"), ImportedObjectCount))
310 Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("ImportObjectDetails"), GetAssetTypeFrequencyMapAsJsonFragment(AssetTypeFrequencyMap)))
314 Объявляет — TMap<FString, int32> WarningTypes;
315 Объявляет — TMap<FString, int32> ErrorTypes;
316 Если (ImportResultAnalyticsInfo.AssetImportResultsContainer.IsSet())
318   Вызывает CollectResultsContainerWarningAndErrors(ImportResultAnalyticsInfo.AssetImportResultsContainer.GetValue(), WarningTypes, ErrorTypes)
321 Если (ImportResultAnalyticsInfo.SceneImportResultsContainer.IsSet())
323   Вызывает CollectResultsContainerWarningAndErrors(ImportResultAnalyticsInfo.SceneImportResultsContainer.GetValue(), WarningTypes, ErrorTypes)
326 Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("WarningTypes"), GetWarningsErrorsMapAsJsonFragment(WarningTypes)))
327 Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("ErrorTypes"), GetWarningsErrorsMapAsJsonFragment(ErrorTypes)))
330 Вызывает SendImmediate(GetImportResultEventIdentifier(), Attribs)
```

<a id="sym-410176"></a>

## FInterchangeAnalyticsModule::StartupModule

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsModule.cpp, строка 30 · function

```
void FInterchangeAnalyticsModule::StartupModule()
```

AST · строки 30–64

```
32 Объявляет — auto RegisterAnalyticsClass = []() { UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager(); InterchangeManager.SetAnalyticsHandlerClass(UInterchangeAnalyticsHandlerDefault::StaticClass()); // Track Asset Types with Interchange Analytics FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UStaticMesh::StaticClass(), TEXT("StaticMeshes")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(USkeletalMesh::StaticClass(), TEXT("SkeletalMeshes")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UMaterialInterface::StaticClass(), TEXT("Materials")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UAnimSequence::StaticClass(), TEXT("Animations")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(USkeleton::StaticClass(), TEXT("Skeletons")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(USoundWave::StaticClass(), TEXT("Sounds")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UTexture::StaticClass(), TEXT("Textures")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UGroomAsset::StaticClass(), TEXT("Grooms")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UGeometryCache::StaticClass(), TEXT("GeometryCaches")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(AActor::StaticClass(), TEXT("Actors")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(ULevelSequence::StaticClass(), TEXT("LevelSequences")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UWorld::StaticClass(), TEXT("Levels")); FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UBlueprint::StaticClass(), TEXT("PackedLevelActorBlueprints")); };
56 Если (GEngine)
58   Вызывает RegisterAnalyticsClass()
60 Иначе
62   Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterAnalyticsClass)
```

<a id="sym-410177"></a>

## FInterchangeAnalyticsModule::StartupModule::__anonb77a06c80102

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsModule.cpp, строка 33 · function

```
FInterchangeAnalyticsModule::StartupModule::__anonb77a06c80102()
```

Лямбда AST · строки 33–54

```
32 Захват лямбды — []
34 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
35 Вызывает InterchangeManager.SetAnalyticsHandlerClass(UInterchangeAnalyticsHandlerDefault::StaticClass())
38 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UStaticMesh::StaticClass(), TEXT("StaticMeshes"))
39 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(USkeletalMesh::StaticClass(), TEXT("SkeletalMeshes"))
40 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UMaterialInterface::StaticClass(), TEXT("Materials"))
41 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UAnimSequence::StaticClass(), TEXT("Animations"))
42 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(USkeleton::StaticClass(), TEXT("Skeletons"))
43 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(USoundWave::StaticClass(), TEXT("Sounds"))
44 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UTexture::StaticClass(), TEXT("Textures"))
46 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UGroomAsset::StaticClass(), TEXT("Grooms"))
47 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UGeometryCache::StaticClass(), TEXT("GeometryCaches"))
49 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(AActor::StaticClass(), TEXT("Actors"))
50 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(ULevelSequence::StaticClass(), TEXT("LevelSequences"))
52 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UWorld::StaticClass(), TEXT("Levels"))
53 Вызывает FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UBlueprint::StaticClass(), TEXT("PackedLevelActorBlueprints"))
```

<a id="sym-410178"></a>

## FInterchangeAnalyticsModule::ShutdownModule

Plugins/Interchange/Runtime/Source/Analytics/Private/InterchangeAnalyticsModule.cpp, строка 66 · function

```
void FInterchangeAnalyticsModule::ShutdownModule()
```

AST · строки 66–69

```
68 Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
```

<a id="sym-410179"></a>

## FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsAssetTypeTracker.h, строка 17 · prototype

```
UE_API void FInterchangeAnalyticsAssetTypeTracker::RegisterAssetType(UClass * AssetClass,const FString & DisplayName)
```

[Разбор связанной реализации](symbols-0411.md#sym-410158)

<a id="sym-410180"></a>

## FInterchangeAnalyticsAssetTypeTracker::GetAssetTypeFrequenceMap

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsAssetTypeTracker.h, строка 19 · prototype

```
UE_API TMap<FString,int32> FInterchangeAnalyticsAssetTypeTracker::GetAssetTypeFrequenceMap(const TArray<TObjectPtr<UObject>> & InObjects,bool bIncludeUntrackedClasses=false)
```

[Разбор связанной реализации](symbols-0411.md#sym-410159)

<a id="sym-410181"></a>

## FInterchangeAnalyticsAssetTypeTracker::AppendAssetTypeFrequenceMap

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsAssetTypeTracker.h, строка 21 · prototype

```
UE_API void FInterchangeAnalyticsAssetTypeTracker::AppendAssetTypeFrequenceMap(const TArray<TObjectPtr<UObject>> & InObjects,TMap<FString,int32> & OutFreqMap,bool bIncludeUntrackedClasses=false)
```

[Разбор связанной реализации](symbols-0411.md#sym-410160)

<a id="sym-410182"></a>

## UInterchangeAnalyticsHandlerDefault::Send

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsHandlerDefault.h, строка 27 · prototype

```
void UInterchangeAnalyticsHandlerDefault::Send(const TArray<UInterchangePipelineBase * > & Pipelines,const int32 AsyncHelperUniqueId)
```

[Разбор связанной реализации](symbols-0411.md#sym-410174)

<a id="sym-410183"></a>

## UInterchangeAnalyticsHandlerDefault::Send

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsHandlerDefault.h, строка 29 · prototype

```
void UInterchangeAnalyticsHandlerDefault::Send(const FInterchangeImportResultAnalyticsInfo & ImportResultAnalyticsInfo)
```

[Разбор связанной реализации](symbols-0411.md#sym-410175)

<a id="sym-410184"></a>

## UInterchangeAnalyticsHandlerDefault::SendImmediate

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsHandlerDefault.h, строка 32 · prototype

```
void UInterchangeAnalyticsHandlerDefault::SendImmediate(const FString & Identifier,TArray<FAnalyticsEventAttribute> Attributes) const
```

[Разбор связанной реализации](symbols-0411.md#sym-410172)

<a id="sym-410185"></a>

## UInterchangeAnalyticsHandlerDefault::Execute_Append

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsHandlerDefault.h, строка 34 · prototype

```
void UInterchangeAnalyticsHandlerDefault::Execute_Append(const FString & Identifier,const TArray<FAnalyticsEventAttribute> & ToAdd)
```

[Разбор связанной реализации](symbols-0411.md#sym-410168)

<a id="sym-410186"></a>

## UInterchangeAnalyticsHandlerDefault::Execute_Add

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsHandlerDefault.h, строка 36 · prototype

```
void UInterchangeAnalyticsHandlerDefault::Execute_Add(const FString & Identifier,const FAnalyticsEventAttribute & Entry)
```

[Разбор связанной реализации](symbols-0411.md#sym-410169)

<a id="sym-410187"></a>

## UInterchangeAnalyticsHandlerDefault::Execute_Clear

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsHandlerDefault.h, строка 38 · prototype

```
void UInterchangeAnalyticsHandlerDefault::Execute_Clear(const FString & Identifier)
```

[Разбор связанной реализации](symbols-0411.md#sym-410170)

<a id="sym-410188"></a>

## UInterchangeAnalyticsHandlerDefault::Execute_Flush

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsHandlerDefault.h, строка 40 · prototype

```
void UInterchangeAnalyticsHandlerDefault::Execute_Flush()
```

[Разбор связанной реализации](symbols-0411.md#sym-410171)

<a id="sym-410189"></a>

## UInterchangeAnalyticsHandlerDefault::SendPipelineAnalytics

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsHandlerDefault.h, строка 43 · prototype

```
void UInterchangeAnalyticsHandlerDefault::SendPipelineAnalytics(UInterchangePipelineBase & Pipeline,const int32 AsyncHelperUniqueId,const FString & ParentPipeline) const
```

[Разбор связанной реализации](symbols-0411.md#sym-410173)

<a id="sym-410190"></a>

## IInterchangeAnalyticsModule::Get

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsModule.h, строка 20 · function

```
IInterchangeAnalyticsModule & IInterchangeAnalyticsModule::Get()
```

Границы Ctags · строки 20–23

```
22 Возвращает FModuleManager::LoadModuleChecked< IInterchangeAnalyticsModule >( "InterchangeAnalytics" )
```

<a id="sym-410191"></a>

## IInterchangeAnalyticsModule::IsAvailable

Plugins/Interchange/Runtime/Source/Analytics/Public/InterchangeAnalyticsModule.h, строка 30 · function

```
bool IInterchangeAnalyticsModule::IsAvailable()
```

AST · строки 30–33

```
32 Возвращает FModuleManager::Get().IsModuleLoaded( "InterchangeAnalytics" )
```

<a id="sym-410192"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::GetActionDataObject

Plugins/Interchange/Runtime/Source/Dispatcher/Private/FBX/InterchangeDispatcherFBXTasks.cpp, строка 16 · function

```
TSharedPtr<FJsonObject> UE::Interchange::FJsonFBXLoadSourceCmd::GetActionDataObject() const
```

AST · строки 16–26

```
18 Объявляет — TSharedPtr<FJsonObject> ActionDataObject = FJsonLoadSourceCmd::GetActionDataObject();
19 Вызывает ActionDataObject->SetBoolField(ConvertSceneJsonKey, bConvertScene)
20 Вызывает ActionDataObject->SetBoolField(ForceFrontXAxisJsonKey, bForceFrontXAxis)
21 Вызывает ActionDataObject->SetBoolField(ConvertSceneUnitJsonKey, bConvertSceneUnit)
22 Вызывает ActionDataObject->SetBoolField(KeepFbxNamespaceJsonKey, bKeepFbxNamespace)
23 Вызывает ActionDataObject->SetBoolField(UseFbxClustersForBindPoseMatricesJsonKey, bConsiderClusterBeforePoseForMeshBindPose)
25 Возвращает ActionDataObject
```

<a id="sym-410193"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::IsActionDataObjectValid

Plugins/Interchange/Runtime/Source/Dispatcher/Private/FBX/InterchangeDispatcherFBXTasks.cpp, строка 28 · function

```
bool UE::Interchange::FJsonFBXLoadSourceCmd::IsActionDataObjectValid(const FJsonObject & ActionDataObject)
```

AST · строки 28–53

```
30 Если (!(ActionDataObject.TryGetBoolField(ConvertSceneJsonKey, bConvertScene)))
32   Возвращает false
34 Если (!(ActionDataObject.TryGetBoolField(ForceFrontXAxisJsonKey, bForceFrontXAxis)))
36   Возвращает false
38 Если (!(ActionDataObject.TryGetBoolField(ConvertSceneUnitJsonKey, bConvertSceneUnit)))
40   Возвращает false
42 Если (!(ActionDataObject.TryGetBoolField(KeepFbxNamespaceJsonKey, bKeepFbxNamespace)))
44   Возвращает false
47 Если (!(ActionDataObject.TryGetBoolField(UseFbxClustersForBindPoseMatricesJsonKey, bConsiderClusterBeforePoseForMeshBindPose)))
49   Возвращает false
52 Возвращает true
```

<a id="sym-410194"></a>

## UE::Interchange::DispatcherCommandVersion::GetMajor

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 13 · function

```
int32 UE::Interchange::DispatcherCommandVersion::GetMajor()
```

AST · строки 13–16

```
15 Возвращает 20
```

<a id="sym-410195"></a>

## UE::Interchange::DispatcherCommandVersion::GetMinor

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 18 · function

```
int32 UE::Interchange::DispatcherCommandVersion::GetMinor()
```

AST · строки 18–21

```
20 Возвращает 0
```

<a id="sym-410196"></a>

## UE::Interchange::DispatcherCommandVersion::GetPatch

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 23 · function

```
int32 UE::Interchange::DispatcherCommandVersion::GetPatch()
```

AST · строки 23–26

```
25 Возвращает 0
```

<a id="sym-410197"></a>

## UE::Interchange::CreateCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 28 · function

```
TSharedPtr<ICommand> UE::Interchange::CreateCommand(ECommandId CommandType)
```

AST · строки 28–42

```
30 Выбор ветви — switch (CommandType)
32   Ветка ECommandId::Ping
32     Возвращает MakeShared<FPingCommand>()
33   Ветка ECommandId::Error
33     Возвращает MakeShared<FErrorCommand>()
34   Ветка ECommandId::BackPing
34     Возвращает MakeShared<FBackPingCommand>()
35   Ветка ECommandId::RunTask
35     Возвращает MakeShared<FRunTaskCommand>()
36   Ветка ECommandId::NotifyEndTask
36     Возвращает MakeShared<FCompletedTaskCommand>()
37   Ветка ECommandId::QueryTaskProgress
37     Возвращает MakeShared<FQueryTaskProgressCommand>()
38   Ветка ECommandId::CompletedQueryTaskProgress
38     Возвращает MakeShared<FCompletedQueryTaskProgressCommand>()
39   Ветка ECommandId::Terminate
39     Возвращает MakeShared<FTerminateCommand>()
41 Возвращает nullptr
```

<a id="sym-410198"></a>

## UE::Interchange::SerializeCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 44 · function

```
void UE::Interchange::SerializeCommand(ICommand & Command,TArray<uint8> & OutBuffer)
```

AST · строки 44–50

```
46 Объявляет — FMemoryWriter ArWriter(OutBuffer);
47 Объявляет — uint8 type = static_cast<uint8>(Command.GetType());
48 Операция — ArWriter << type
49 Операция — ArWriter << Command
```

<a id="sym-410199"></a>

## UE::Interchange::DeserializeCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 52 · function

```
TSharedPtr<ICommand> UE::Interchange::DeserializeCommand(const TArray<uint8> & InBuffer)
```

AST · строки 52–63

```
54 Объявляет — FMemoryReader ArReader(InBuffer);
55 Объявляет — uint8 type = 0;
56 Операция — ArReader << type
57 Если (TSharedPtr<ICommand> Command = CreateCommand(static_cast<ECommandId>(type)))
59   Операция — ArReader << *Command
60   Возвращает ArReader.IsError() ? nullptr : Command
62 Возвращает nullptr
```

<a id="sym-410200"></a>

## UE::Interchange::FErrorCommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 65 · function

```
void UE::Interchange::FErrorCommand::SerializeImpl(FArchive & Ar)
```

AST · строки 65–68

```
67 Операция — Ar << ErrorMessage
```

<a id="sym-410201"></a>

## UE::Interchange::FRunTaskCommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 70 · function

```
void UE::Interchange::FRunTaskCommand::SerializeImpl(FArchive & Ar)
```

AST · строки 70–74

```
72 Операция — Ar << JsonDescription
73 Операция — Ar << TaskIndex
```

<a id="sym-410202"></a>

## UE::Interchange::FCompletedTaskCommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 76 · function

```
void UE::Interchange::FCompletedTaskCommand::SerializeImpl(FArchive & Ar)
```

AST · строки 76–82

```
78 Операция — Ar << ProcessResult
79 Операция — Ar << JSonMessages
80 Операция — Ar << JSonResult
81 Операция — Ar << TaskIndex
```

<a id="sym-410203"></a>

## UE::Interchange::FQueryTaskProgressCommand::FQueryTaskProgressCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 84 · function

```
UE::Interchange::FQueryTaskProgressCommand::FQueryTaskProgressCommand(const TArray<int32> & Tasks)
```

Выполняет присваивание TaskIndexes из Tasks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в TaskIndexes значение Tasks
```

<a id="sym-410204"></a>

## UE::Interchange::FQueryTaskProgressCommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 89 · function

```
void UE::Interchange::FQueryTaskProgressCommand::SerializeImpl(FArchive & Ar)
```

AST · строки 89–92

```
91 Операция — Ar << TaskIndexes
```

<a id="sym-410205"></a>

## UE::Interchange::operator <<

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 94 · function

```
FArchive & UE::Interchange::operator <<(FArchive & Ar,FCompletedQueryTaskProgressCommand::FTaskProgressData & A)
```

Границы Ctags · строки 94–100

```
96 Операция — Ar << A.TaskIndex
97 Операция — Ar << A.TaskState
98 Операция — Ar << A.TaskProgress
99 Возвращает Ar
```

<a id="sym-410206"></a>

## UE::Interchange::FCompletedQueryTaskProgressCommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeCommands.cpp, строка 102 · function

```
void UE::Interchange::FCompletedQueryTaskProgressCommand::SerializeImpl(FArchive & Ar)
```

AST · строки 102–105

```
104 Операция — Ar << TaskStates
```

<a id="sym-410207"></a>

## UE::Interchange::FInterchangeDispatcher::FInterchangeDispatcher

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 20 · function

```
UE::Interchange::FInterchangeDispatcher::FInterchangeDispatcher(const FString & InResultFolder,int32 DesiredWorkerCount)
```

AST · строки 20–45

```
21 Инициализирует — : ResultFolder(InResultFolder) , NextTaskIndex(0) , CompletedTaskCount(0)
26 Если (DesiredWorkerCount >= 0)
28   Если (DesiredWorkerCount == 0)
30     Записывает в DesiredWorkerCount значение FPlatformMisc::NumberOfCores()
33   Объявляет — const int32 MaxNumberOfWorkers = FPlatformMisc::NumberOfCores();
35   Объявляет — constexpr double RecommandedRamPerWorkers = 6.;
36   Объявляет — constexpr double OneGigaByte = 1024. * 1024. * 1024.;
37   Объявляет — const double AvailableRamGB = (double)(FPlatformMemory::GetStats().AvailablePhysical / OneGigaByte);
39   Объявляет — const int32 RecommandedNumberOfWorkers = (int32)(AvailableRamGB / RecommandedRamPerWorkers + 0.5);
41   Объявляет — int32 WorkerCount = FMath::Min(DesiredWorkerCount, FMath::Min(MaxNumberOfWorkers, RecommandedNumberOfWorkers));
43   Вызывает WorkerHandlers.SetNum(WorkerCount)
```

<a id="sym-410208"></a>

## UE::Interchange::FInterchangeDispatcher::AddTask

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 47 · function

```
int32 UE::Interchange::FInterchangeDispatcher::AddTask(const FString & JsonDescription)
```

AST · строки 47–58

```
49 Если (!IsValid())
51   Возвращает INDEX_NONE
54 Объявляет — FScopeLock Lock(&TaskPoolCriticalSection);
55 Объявляет — int32 TaskIndex = TaskPool.Emplace(JsonDescription);
56 Записывает в TaskPool[TaskIndex].Index значение TaskIndex
57 Возвращает TaskIndex
```

<a id="sym-410209"></a>

## UE::Interchange::FInterchangeDispatcher::AddTask

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 59 · function

```
int32 UE::Interchange::FInterchangeDispatcher::AddTask(const FString & JsonDescription,FInterchangeDispatcherTaskCompleted TaskCompledDelegate)
```

AST · строки 59–67

```
61 Объявляет — int32 TaskIndex = AddTask(JsonDescription);
62 Если (TaskIndex != INDEX_NONE)
64   Записывает в TaskPool[TaskIndex].OnTaskCompleted значение TaskCompledDelegate
66 Возвращает TaskIndex
```

<a id="sym-410210"></a>

## UE::Interchange::FInterchangeDispatcher::GetNextTask

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 69 · function

```
TOptional<FTask> UE::Interchange::FInterchangeDispatcher::GetNextTask()
```

AST · строки 69–86

```
71 Объявляет — FScopeLock Lock(&TaskPoolCriticalSection);
73 Цикл с условием — while (TaskPool.IsValidIndex(NextTaskIndex) && TaskPool[NextTaskIndex].State != ETaskState::UnTreated)
75   Операция — NextTaskIndex++
78 Если (!TaskPool.IsValidIndex(NextTaskIndex))
80   Возвращает TOptional<FTask>()
83 Записывает в TaskPool[NextTaskIndex].State значение ETaskState::Running
84 Записывает в TaskPool[NextTaskIndex].RunningStateStartTime значение FPlatformTime::Seconds()
85 Возвращает TaskPool[NextTaskIndex++]
```

<a id="sym-410211"></a>

## UE::Interchange::FInterchangeDispatcher::SetTaskState

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 88 · function

```
void UE::Interchange::FInterchangeDispatcher::SetTaskState(int32 TaskIndex,ETaskState TaskState,const FString & JsonResult,const TArray<FString> & JSonMessages)
```

AST · строки 88–127

```
90 Объявляет — FString JsonDescription;
92 Объявляет — FScopeLock Lock(&TaskPoolCriticalSection);
94 Если (!ensure(TaskPool.IsValidIndex(TaskIndex)))
96   Завершает вызов без значения
99 Объявляет — FTask& Task = TaskPool[TaskIndex];
100 Если (Task.State == ETaskState::ProcessOk || Task.State == ETaskState::ProcessFailed)
103   Завершает вызов без значения
105 Записывает в Task.State значение TaskState
106 Записывает в Task.JsonResult значение JsonResult
107 Записывает в Task.JsonMessages значение JSonMessages
108 Записывает в JsonDescription значение Task.JsonDescription
110 Если (TaskState == ETaskState::ProcessOk || TaskState == ETaskState::ProcessFailed)
114   Вызывает Task.OnTaskCompleted.ExecuteIfBound(TaskIndex)
115   Операция — CompletedTaskCount++
118 Если (TaskState == ETaskState::UnTreated)
120   Записывает в NextTaskIndex значение TaskIndex
124 Вызывает UE_CLOGF(TaskState == ETaskState::ProcessOk, LogInterchangeDispatcher, Verbose, "Json processed: %ls", *JsonDescription)
125 Вызывает UE_CLOGF(TaskState == ETaskState::UnTreated, LogInterchangeDispatcher, Warning, "Json resubmitted: %ls", *JsonDescription)
126 Вызывает UE_CLOGF(TaskState == ETaskState::ProcessFailed, LogInterchangeDispatcher, Error, "Json processing failure: %ls", *JsonDescription)
```

<a id="sym-410212"></a>

## UE::Interchange::FInterchangeDispatcher::GetTaskState

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 129 · function

```
void UE::Interchange::FInterchangeDispatcher::GetTaskState(int32 TaskIndex,ETaskState & TaskState,double & TaskRunningStateStartTime)
```

AST · строки 129–141

```
131 Объявляет — FScopeLock Lock(&TaskPoolCriticalSection);
133 Если (!ensure(TaskPool.IsValidIndex(TaskIndex)))
135   Завершает вызов без значения
138 Объявляет — FTask& Task = TaskPool[TaskIndex];
139 Записывает в TaskState значение Task.State
140 Записывает в TaskRunningStateStartTime значение Task.RunningStateStartTime
```

<a id="sym-410213"></a>

## UE::Interchange::FInterchangeDispatcher::GetTaskState

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 143 · function

```
void UE::Interchange::FInterchangeDispatcher::GetTaskState(int32 TaskIndex,ETaskState & TaskState,FString & JsonResult,TArray<FString> & JSonMessages)
```

AST · строки 143–156

```
145 Объявляет — FScopeLock Lock(&TaskPoolCriticalSection);
147 Если (!ensure(TaskPool.IsValidIndex(TaskIndex)))
149   Завершает вызов без значения
152 Объявляет — FTask& Task = TaskPool[TaskIndex];
153 Записывает в TaskState значение Task.State
154 Записывает в JsonResult значение Task.JsonResult
155 Записывает в JSonMessages значение Task.JsonMessages
```

<a id="sym-410214"></a>

## UE::Interchange::FInterchangeDispatcher::StartProcess

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 158 · function

```
void UE::Interchange::FInterchangeDispatcher::StartProcess()
```

Передаёт управление SpawnHandlers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–162

```
161 Вызывает SpawnHandlers()
```

<a id="sym-410215"></a>

## UE::Interchange::FInterchangeDispatcher::StopProcess

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 164 · function

```
void UE::Interchange::FInterchangeDispatcher::StopProcess(bool bBlockUntilTerminated)
```

AST · строки 164–182

```
166 Перебор — for (TUniquePtr<FInterchangeWorkerHandler>& WorkerHandler : WorkerHandlers)
168   Если (WorkerHandler.IsValid() && WorkerHandler->IsAlive())
170     Если (bBlockUntilTerminated)
172       Вызывает WorkerHandler->StopBlocking()
174     Иначе
176       Вызывает WorkerHandler->Stop()
181 Вызывает EmptyQueueTasks()
```

<a id="sym-410216"></a>

## UE::Interchange::FInterchangeDispatcher::TerminateProcess

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 184 · function

```
void UE::Interchange::FInterchangeDispatcher::TerminateProcess()
```

AST · строки 184–196

```
187 Если (IFileManager::Get().DirectoryExists(*ResultFolder))
189   Объявляет — const bool RequireExists = false;
191   Объявляет — const bool Tree = true;
192   Вызывает IFileManager::Get().DeleteDirectory(*ResultFolder, RequireExists, Tree)
195 Вызывает CloseHandlers()
```

<a id="sym-410217"></a>

## UE::Interchange::FInterchangeDispatcher::WaitAllTaskToCompleteExecution

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 198 · function

```
void UE::Interchange::FInterchangeDispatcher::WaitAllTaskToCompleteExecution()
```

AST · строки 198–227

```
200 Если (!IsValid())
202   Вызывает UE_LOGF(LogInterchangeDispatcher, Error, "Cannot execute tasks before starting the process")
203   Завершает вызов без значения
206 Объявляет — bool bLogRestartError = true;
207 Цикл с условием — while (!IsOver())
210   Если (!IsValid())
212     Выходит из ближайшего цикла или switch — break;
215   Вызывает FPlatformProcess::Sleep(0.1f)
218 Если (!IsOver())
220   Вызывает UE_LOGF(LogInterchangeDispatcher, Warning, "Begin local processing. (Multi Process failed to consume all the tasks)\n" "See workers logs: %lsPrograms/InterchangeWorker/Saved/Logs", *FPaths::ConvertRelativePathToFull(FPaths::EngineDir()))
223 Иначе
225   Вызывает UE_LOGF(LogInterchangeDispatcher, Verbose, "Multi Process ended and consumed all the tasks")
```

<a id="sym-410218"></a>

## UE::Interchange::FInterchangeDispatcher::IsOver

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 229 · function

```
bool UE::Interchange::FInterchangeDispatcher::IsOver()
```

AST · строки 229–233

```
231 Объявляет — FScopeLock Lock(&TaskPoolCriticalSection);
232 Возвращает CompletedTaskCount == TaskPool.Num()
```

<a id="sym-410219"></a>

## UE::Interchange::FInterchangeDispatcher::IsValid

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 235 · function

```
bool UE::Interchange::FInterchangeDispatcher::IsValid()
```

AST · строки 235–246

```
237 Перебор — for (TUniquePtr<FInterchangeWorkerHandler>& WorkerHandler : WorkerHandlers)
239   Если (WorkerHandler.IsValid() && WorkerHandler->IsAlive())
241     Возвращает true
245 Возвращает false
```

<a id="sym-410220"></a>

## UE::Interchange::FInterchangeDispatcher::SpawnHandlers

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 248 · function

```
void UE::Interchange::FInterchangeDispatcher::SpawnHandlers()
```

AST · строки 248–254

```
250 Перебор — for (TUniquePtr<FInterchangeWorkerHandler>& WorkerHandler : WorkerHandlers)
252   Записывает в WorkerHandler значение MakeUnique<FInterchangeWorkerHandler>(*this, ResultFolder)
```

<a id="sym-410221"></a>

## UE::Interchange::FInterchangeDispatcher::CloseHandlers

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 256 · function

```
void UE::Interchange::FInterchangeDispatcher::CloseHandlers()
```

AST · строки 256–266

```
258 Перебор — for (TUniquePtr<FInterchangeWorkerHandler>& WorkerHandler : WorkerHandlers)
260   Если (WorkerHandler.IsValid() && WorkerHandler->IsAlive())
262     Вызывает WorkerHandler->Stop()
263     Вызывает WorkerHandler.Reset()
```

<a id="sym-410222"></a>

## UE::Interchange::FInterchangeDispatcher::EmptyQueueTasks

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 268 · function

```
void UE::Interchange::FInterchangeDispatcher::EmptyQueueTasks()
```

AST · строки 268–279

```
272 Объявляет — TOptional<FTask> NextTask = GetNextTask();
273 Цикл с условием — while (NextTask.IsSet())
275   Объявляет — TArray<FString> GarbageMessages;
276   Вызывает SetTaskState(NextTask->Index, ETaskState::ProcessFailed, FString(), GarbageMessages)
277   Записывает в NextTask значение GetNextTask()
```

<a id="sym-410223"></a>

## UE::Interchange::FInterchangeDispatcher::GetWorkerApplicationPath

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 281 · function

```
const FString & UE::Interchange::FInterchangeDispatcher::GetWorkerApplicationPath()
```

Границы Ctags · строки 281–305

```
283 Если (WorkerApplicationPath.IsEmpty())
285   Записывает в WorkerApplicationPath значение [&]() { const FString InterchangeWorkerApplicationName = GetWorkerApplicationName(); FString Path = FPlatformProcess::GenerateApplicationPath(InterchangeWorkerApplicationName, FApp::GetBuildConfiguration()); if (!FPaths::FileExists(Path)) { //Force the development build if the path is not right Path = FPlatformProcess::GenerateApplicationPath(InterchangeWorkerApplicationName, EBuildConfiguration::Development); } if (!FPaths::FileExists(Path)) { UE_LOGF(LogInterchangeDispatcher, Display, "InterchangeWorker executable not found. Expected location: %ls", *FPaths::ConvertRelativePathToFull(Path)); } return Path; }()
304 Возвращает WorkerApplicationPath
```

<a id="sym-410224"></a>

## UE::Interchange::FInterchangeDispatcher::GetWorkerApplicationPath::__anon231256a00102

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcher.cpp, строка 286 · function

```
UE::Interchange::FInterchangeDispatcher::GetWorkerApplicationPath::__anon231256a00102()
```

Лямбда AST · строки 286–301

```
285 Захват лямбды — [&]
288 Объявляет — const FString InterchangeWorkerApplicationName = GetWorkerApplicationName();
289 Объявляет — FString Path = FPlatformProcess::GenerateApplicationPath(InterchangeWorkerApplicationName, FApp::GetBuildConfiguration());
290 Если (!FPaths::FileExists(Path))
293   Записывает в Path значение FPlatformProcess::GenerateApplicationPath(InterchangeWorkerApplicationName, EBuildConfiguration::Development)
296 Если (!FPaths::FileExists(Path))
298   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "InterchangeWorker executable not found. Expected location: %ls", *FPaths::ConvertRelativePathToFull(Path))
300 Возвращает Path
```

<a id="sym-410225"></a>

## DEFINE_LOG_CATEGORY

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeDispatcher)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-410226"></a>

## FInterchangeDispatcherModule::Get

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherModule.cpp, строка 15 · function

```
FInterchangeDispatcherModule & FInterchangeDispatcherModule::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает FModuleManager::LoadModuleChecked< FInterchangeDispatcherModule >(INTERCHANGEDISPATCHER_MODULE_NAME)
```

<a id="sym-410227"></a>

## FInterchangeDispatcherModule::IsAvailable

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherModule.cpp, строка 20 · function

```
bool FInterchangeDispatcherModule::IsAvailable()
```

AST · строки 20–23

```
22 Возвращает FModuleManager::Get().IsModuleLoaded(INTERCHANGEDISPATCHER_MODULE_NAME)
```

<a id="sym-410228"></a>

## FInterchangeDispatcherModule::StartupModule

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherModule.cpp, строка 25 · function

```
void FInterchangeDispatcherModule::StartupModule()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-410229"></a>

## IMPLEMENT_MODULE

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FInterchangeDispatcherModule,InterchangeDispatcher)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-410230"></a>

## UE::Interchange::TimespanFromSeconds

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 20 · function

```
FTimespan UE::Interchange::TimespanFromSeconds(double Seconds)
```

AST · строки 20–23

```
22 Возвращает FTimespan(int64(Seconds * ETimespan::TicksPerSecond))
```

<a id="sym-410231"></a>

## UE::Interchange::FNetworkNode::~FNetworkNode

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 25 · function

```
UE::Interchange::FNetworkNode::~FNetworkNode()
```

Передаёт управление CloseSocket с аргументами ConnectedSocket. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает CloseSocket(ConnectedSocket)
```

<a id="sym-410232"></a>

## UE::Interchange::FNetworkNode::SendMessage

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 30 · function

```
bool UE::Interchange::FNetworkNode::SendMessage(const TArray<uint8> & Message,double Timeout_s)
```

AST · строки 30–101

```
32 Объявляет — FScopeLock Lock(&SendReceiveCriticalSection);
33 Если (bWriteError)
35   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "bWriteError flag raised, can't write")
36   Возвращает false
39 Если (ConnectedSocket == nullptr)
41   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "node not connected, can't write")
42   Возвращает false
45 Объявляет — ESocketConnectionState State = ConnectedSocket->GetConnectionState();
46 Если (State == ESocketConnectionState::SCS_ConnectionError)
48   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "connection state error")
49   Возвращает false
52 Объявляет — bool bCanWrite = ConnectedSocket->Wait(ESocketWaitConditions::WaitForWrite, TimespanFromSeconds(Timeout_s));
53 Если (!bCanWrite)
55   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "can't write on socket")
56   Возвращает false
59 Вызывает ConnectedSocket->SetNonBlocking(false)
61 Объявляет — auto SendBuffer = [&](const TArray<uint8>& Buffer) -> bool { uint32 BufferSize = Buffer.Num(); const uint8* Data = Buffer.GetData(); uint32 TotalByteSent = 0; bool bSendSucceed = true; while (bSendSucceed && TotalByteSent < BufferSize) { int32 BytesSent = 0; bSendSucceed &= ConnectedSocket->Send(Data + TotalByteSent, BufferSize - TotalByteSent, BytesSent); TotalByteSent += (uint32)BytesSent; } return bSendSucceed && TotalByteSent == BufferSize; };
78 Объявляет — TArray<uint8> HeaderBuffer;
79 Объявляет — FMemoryWriter ArWriter(HeaderBuffer);
81 Объявляет — FMessageHeader Header;
82 Записывает в Header.ByteSize значение Message.Num()
83 Операция — ArWriter << Header
85 Если (!SendBuffer(HeaderBuffer))
87   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "can't write header on socket")
88   Записывает в bWriteError значение true
89   Возвращает false
93 Если (!SendBuffer(Message))
95   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "can't write content on socket")
96   Записывает в bWriteError значение true
97   Возвращает false
100 Возвращает true
```

<a id="sym-410233"></a>

## UE::Interchange::FNetworkNode::SendMessage::__anon8aa333880102

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 62 · function

```
bool UE::Interchange::FNetworkNode::SendMessage::__anon8aa333880102(const TArray<uint8>& Buffer)
```

Лямбда AST · строки 62–75

```
61 Захват лямбды — [&]
63 Объявляет — uint32 BufferSize = Buffer.Num();
64 Объявляет — const uint8* Data = Buffer.GetData();
66 Объявляет — uint32 TotalByteSent = 0;
67 Объявляет — bool bSendSucceed = true;
68 Цикл с условием — while (bSendSucceed && TotalByteSent < BufferSize)
70   Объявляет — int32 BytesSent = 0;
71   Обновляет bSendSucceed операцией &= с ConnectedSocket->Send(Data + TotalByteSent, BufferSize - TotalByteSent, BytesSent)
72   Обновляет TotalByteSent операцией += с (uint32)BytesSent
74 Возвращает bSendSucceed && TotalByteSent == BufferSize
```

<a id="sym-410234"></a>

## UE::Interchange::FNetworkNode::ReceiveMessage

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 103 · function

```
bool UE::Interchange::FNetworkNode::ReceiveMessage(TArray<uint8> & OutMessage,double Timeout_s)
```

AST · строки 103–196

```
105 Объявляет — FScopeLock Lock(&SendReceiveCriticalSection);
106 Если (bReadError)
108   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "ReadError flag raised, can't read")
109   Возвращает false
112 Если (ConnectedSocket == nullptr)
114   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "node not connected, can't read")
115   Возвращает false
118 Вызывает ConnectedSocket->SetNonBlocking(true)
120 Объявляет — bool bCanRead = ConnectedSocket && ConnectedSocket->Wait(ESocketWaitConditions::WaitForRead, TimespanFromSeconds(Timeout_s));
121 Если (!bCanRead)
123   Возвращает false
127 Если (IncommingMessage.Header.ByteSize < 0)
129   Объявляет — static uint32 HeaderByteSize = []() { FMessageHeader Header; TArray<uint8> HeaderBuffer; FMemoryWriter ArWriter(HeaderBuffer); ArWriter << Header; return HeaderBuffer.Num(); }();
138   Объявляет — uint32 PendingByteCount;
139   Если (!ConnectedSocket->HasPendingData(PendingByteCount) || PendingByteCount < HeaderByteSize)
141     Возвращает false
144   Объявляет — TArray<uint8> HeaderBuffer;
145   Вызывает HeaderBuffer.AddZeroed(HeaderByteSize)
146   Объявляет — int32 BytesRead = -1;
147   Объявляет — bool bRecvSucceed = ConnectedSocket->Recv(HeaderBuffer.GetData(), HeaderBuffer.Num(), BytesRead);
148   Если (!bRecvSucceed || BytesRead != HeaderByteSize)
150     Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "Parsed header failed")
151     Записывает в bReadError значение true
152     Возвращает false
155   Объявляет — FMemoryReader ArReader(HeaderBuffer);
156   Операция — ArReader << IncommingMessage.Header
158   Если (IncommingMessage.Header.ByteSize < 0 || IncommingMessage.Header.ByteSize > 1 << 20)
160     Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "Parsed header failed: bad message size %d", IncommingMessage.Header.ByteSize)
161     Записывает в bReadError значение true
162     Возвращает false
165   Вызывает IncommingMessage.Content.Reserve(IncommingMessage.Header.ByteSize)
169 Объявляет — uint32 PendingByteCount;
170 Если (IncommingMessage.Header.ByteSize >= 0 && ConnectedSocket->HasPendingData(PendingByteCount))
172   Объявляет — int32 MissingByteInCurrentMessage = IncommingMessage.Header.ByteSize - IncommingMessage.Content.Num();
173   Объявляет — int32 ReadTarget = int32(PendingByteCount) < MissingByteInCurrentMessage ? PendingByteCount : MissingByteInCurrentMessage;
174   Объявляет — uint8* Destination = IncommingMessage.Content.GetData() + IncommingMessage.Content.Num();
175   Вызывает IncommingMessage.Content.AddUninitialized(ReadTarget)
177   Объявляет — int32 BytesRead = -1;
178   Объявляет — bool bRecvSucceed = ConnectedSocket->Recv(Destination, ReadTarget, BytesRead);
179   Если (BytesRead != ReadTarget)
181     Записывает в bReadError значение true
182     Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "Recv issue")
183     Возвращает false
186   Объявляет — bool bMessageCompleted = BytesRead == MissingByteInCurrentMessage;
187   Если (bMessageCompleted)
189     Записывает в OutMessage значение MoveTemp(IncommingMessage.Content)
190     Записывает в IncommingMessage значение FMessage()
191     Возвращает true
195 Возвращает false
```

<a id="sym-410235"></a>

## UE::Interchange::FNetworkNode::ReceiveMessage::__anon8aa333880202

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 130 · function

```
UE::Interchange::FNetworkNode::ReceiveMessage::__anon8aa333880202()
```

Лямбда AST · строки 130–136

```
129 Захват лямбды — []
131 Объявляет — FMessageHeader Header;
132 Объявляет — TArray<uint8> HeaderBuffer;
133 Объявляет — FMemoryWriter ArWriter(HeaderBuffer);
134 Операция — ArWriter << Header
135 Возвращает HeaderBuffer.Num()
```

<a id="sym-410236"></a>

## UE::Interchange::FNetworkNode::CreateInternalSocket

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 199 · function

```
FSocket * UE::Interchange::FNetworkNode::CreateInternalSocket(const FString & Description)
```

AST · строки 199–214

```
201 Объявляет — FSocket* Socket = nullptr;
202 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
203 Объявляет — TSharedRef<FInternetAddr> InternetAddress = SocketSubsystem->CreateInternetAddr();
204 Вызывает InternetAddress->SetLoopbackAddress()
206 Объявляет — FName Protocol = NAME_None;
207 Если (ensure(InternetAddress->IsValid()))
209   Записывает в Protocol значение InternetAddress->GetProtocolType()
211 Объявляет — FSocket* NewSocket = SocketSubsystem->CreateSocket(NAME_Stream, *Description, Protocol);
212 Вызывает UE_CLOGF(!NewSocket, LogInterchangeDispatcher, Display, "Socket creation failure")
213 Возвращает NewSocket
```

<a id="sym-410237"></a>

## UE::Interchange::FNetworkNode::CloseSocket

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 216 · function

```
void UE::Interchange::FNetworkNode::CloseSocket(FSocket * & Socket)
```

AST · строки 216–224

```
218 Если (Socket)
220   Вызывает Socket->Close()
221   Вызывает ISocketSubsystem::Get()->DestroySocket(Socket)
222   Записывает в Socket значение nullptr
```

<a id="sym-410238"></a>

## UE::Interchange::FNetworkNode::IsConnected

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 226 · function

```
bool UE::Interchange::FNetworkNode::IsConnected()
```

AST · строки 226–229

```
228 Возвращает ConnectedSocket && ConnectedSocket->GetConnectionState() == ESocketConnectionState::SCS_Connected
```

<a id="sym-410239"></a>

## UE::Interchange::FNetworkServerNode::FNetworkServerNode

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 231 · function

```
UE::Interchange::FNetworkServerNode::FNetworkServerNode()
```

AST · строки 231–260

```
233 Записывает в ListeningSocket значение CreateInternalSocket(TEXT("Interchange listening socket"))
235 Если (!ListeningSocket)
237   Записывает в ConnectedSocketError значение SocketErrorCode::Error_Create
238   Завершает вызов без значения
241 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
242 Объявляет — TSharedRef<FInternetAddr> InternetAddress = SocketSubsystem->CreateInternetAddr();
243 Вызывает InternetAddress->SetLoopbackAddress()
245 Объявляет — int32 BoundPort = SocketSubsystem->BindNextPort(ListeningSocket, *InternetAddress, 1e3, 1);
246 Если (BoundPort == 0)
248   Записывает в ConnectedSocketError значение SocketErrorCode::Error_Bind
249   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "Socket binding failure")
250   Завершает вызов без значения
252 Вызывает ensure(BoundPort == ListeningSocket->GetPortNo())
254 Если (!ListeningSocket->Listen(0))
256   Записывает в ConnectedSocketError значение SocketErrorCode::Error_Listen
257   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "Socket listen failure")
258   Завершает вызов без значения
```

<a id="sym-410240"></a>

## UE::Interchange::FNetworkServerNode::~FNetworkServerNode

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 262 · function

```
UE::Interchange::FNetworkServerNode::~FNetworkServerNode()
```

Передаёт управление CloseSocket с аргументами ListeningSocket. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает CloseSocket(ListeningSocket)
```

<a id="sym-410241"></a>

## UE::Interchange::FNetworkServerNode::GetListeningPort

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 267 · function

```
int32 UE::Interchange::FNetworkServerNode::GetListeningPort()
```

AST · строки 267–270

```
269 Возвращает ListeningSocket ? ListeningSocket->GetPortNo() : 0
```

<a id="sym-410242"></a>

## UE::Interchange::FNetworkServerNode::Accept

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 272 · function

```
bool UE::Interchange::FNetworkServerNode::Accept(const FString & Description,double Timeout_s)
```

AST · строки 272–290

```
274 Вызывает CloseSocket(ConnectedSocket)
277 Вызывает ListeningSocket->SetNonBlocking()
278 Объявляет — double AcceptLimit_s = FPlatformTime::Seconds() + Timeout_s;
279 Тело цикла — do
281   Записывает в ConnectedSocket значение ListeningSocket->Accept(Description)
282   Если (ConnectedSocket)
284     Возвращает true
286   Вызывает FPlatformProcess::Sleep(0.1f)
279 Условие продолжения — (FPlatformTime::Seconds() < AcceptLimit_s)
289 Возвращает false
```

<a id="sym-410243"></a>

## UE::Interchange::FNetworkClientNode::Connect

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 292 · function

```
bool UE::Interchange::FNetworkClientNode::Connect(const FString & Description,int32 ServerPort,double Timeout_s)
```

AST · строки 292–322

```
294 Вызывает CloseSocket(ConnectedSocket)
295 Записывает в ConnectedSocket значение CreateInternalSocket(Description)
297 Если (!ConnectedSocket)
299   Записывает в ConnectedSocketError значение SocketErrorCode::Error_Create
300   Возвращает false
303 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
304 Объявляет — TSharedRef<FInternetAddr> InternetAddress = SocketSubsystem->CreateInternetAddr();
305 Вызывает InternetAddress->SetLoopbackAddress()
306 Вызывает InternetAddress->SetPort(ServerPort)
308 Объявляет — double ConnectTimeout_s = FPlatformTime::Seconds() + Timeout_s;
309 Вызывает ConnectedSocket->SetNonBlocking(true)
310 Тело цикла — do
312   Если (ConnectedSocket->Connect(*InternetAddress))
314     Вызывает UE_LOGF(LogInterchangeDispatcher, Verbose, "Client Node is connected")
315     Возвращает true
310 Условие продолжения — (FPlatformTime::Seconds() < ConnectTimeout_s)
319 Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "Client socket failed to connect")
320 Вызывает CloseSocket(ConnectedSocket)
321 Возвращает false
```

<a id="sym-410244"></a>

## UE::Interchange::FCommandQueue::SetNetworkInterface

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 324 · function

```
void UE::Interchange::FCommandQueue::SetNetworkInterface(FNetworkNode * InNetworkInterface)
```

Выполняет присваивание NetworkInterface из InNetworkInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–327

```
326 Записывает в NetworkInterface значение InNetworkInterface
```

<a id="sym-410245"></a>

## UE::Interchange::FCommandQueue::GetNextCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 329 · function

```
TSharedPtr<ICommand> UE::Interchange::FCommandQueue::GetNextCommand(double Timeout_s)
```

AST · строки 329–339

```
332 Цикл с условием — while (Poll(Timeout_s))
334   Записывает в Timeout_s значение 0
337 Объявляет — TSharedPtr<ICommand> OutCommand;
338 Возвращает InCommands.Dequeue(OutCommand) ? OutCommand : nullptr
```

<a id="sym-410246"></a>

## UE::Interchange::FCommandQueue::SendCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 341 · function

```
bool UE::Interchange::FCommandQueue::SendCommand(ICommand & Commmand,double Timeout_s)
```

AST · строки 341–346

```
343 Объявляет — TArray<uint8> CommandBuffer;
344 Вызывает SerializeCommand(Commmand, CommandBuffer)
345 Возвращает NetworkInterface && NetworkInterface->SendMessage(CommandBuffer, Timeout_s)
```

<a id="sym-410247"></a>

## UE::Interchange::FCommandQueue::Disconnect

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 348 · function

```
void UE::Interchange::FCommandQueue::Disconnect(double Timeout_s)
```

AST · строки 348–357

```
351 Цикл с условием — while (Poll(Timeout_s))
353   Записывает в Timeout_s значение 0
356 Записывает в NetworkInterface значение nullptr
```

<a id="sym-410248"></a>

## UE::Interchange::FCommandQueue::Poll

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherNetworking.cpp, строка 359 · function

```
bool UE::Interchange::FCommandQueue::Poll(double Timeout_s)
```

AST · строки 359–371

```
361 Объявляет — TArray<uint8> CommandBuffer;
362 Если (NetworkInterface && NetworkInterface->ReceiveMessage(CommandBuffer, Timeout_s))
364   Если (TSharedPtr<ICommand> Command = DeserializeCommand(CommandBuffer))
366     Вызывает InCommands.Enqueue(Command)
367     Возвращает true
370 Возвращает false
```

<a id="sym-410249"></a>

## UE::Interchange::FJsonLoadSourceCmd::GetActionDataObject

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 17 · function

```
TSharedPtr<FJsonObject> UE::Interchange::FJsonLoadSourceCmd::GetActionDataObject() const
```

AST · строки 17–23

```
19 Объявляет — TSharedPtr<FJsonObject> ActionDataObject = MakeShared<FJsonObject>();
20 Вызывает ActionDataObject->SetStringField(GetSourceFilenameJsonKey(), GetSourceFilename())
22 Возвращает ActionDataObject
```

<a id="sym-410250"></a>

## UE::Interchange::FJsonLoadSourceCmd::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 25 · function

```
FString UE::Interchange::FJsonLoadSourceCmd::ToJson() const
```

AST · строки 25–50

```
28 Вызывает ensure(bIsDataInitialize)
31 Объявляет — TSharedPtr<FJsonObject> CmdObject = MakeShared<FJsonObject>();
32 Вызывает CmdObject->SetStringField(GetCommandIDJsonKey(), GetAction())
33 Вызывает CmdObject->SetStringField(GetTranslatorIDJsonKey(), GetTranslatorID())
36 Объявляет — TSharedPtr<FJsonObject> ActionDataObject = GetActionDataObject();
39 Вызывает CmdObject->SetObjectField(GetCommandDataJsonKey(), ActionDataObject)
42 Объявляет — FString LoadSourceCmd;
43 Объявляет — TSharedRef< TJsonWriter< TCHAR, TPrettyJsonPrintPolicy<TCHAR> > > JsonWriter = TJsonWriterFactory< TCHAR, TPrettyJsonPrintPolicy<TCHAR> >::Create(&LoadSourceCmd);
44 Если (!FJsonSerializer::Serialize(CmdObject.ToSharedRef(), JsonWriter))
47   Возвращает FString()
49 Возвращает LoadSourceCmd
```

<a id="sym-410251"></a>

## UE::Interchange::FJsonLoadSourceCmd::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 52 · function

```
bool UE::Interchange::FJsonLoadSourceCmd::FromJson(const FString & JsonString)
```

AST · строки 52–95

```
54 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(JsonString);
56 Объявляет — TSharedPtr<FJsonObject> CmdObject;
57 Если (!FJsonSerializer::Deserialize(Reader, CmdObject) || !CmdObject.IsValid())
60   Возвращает false
62 Объявляет — FString JsonActionValue;
63 Если (!CmdObject->TryGetStringField(GetCommandIDJsonKey(), JsonActionValue))
66   Возвращает false
69 Если (!JsonActionValue.Equals(GetAction()))
72   Возвращает false
76 Если (!CmdObject->TryGetStringField(GetTranslatorIDJsonKey(), TranslatorID))
79   Возвращает false
81 Объявляет — const TSharedPtr<FJsonObject>* ActionDataObject = nullptr;
82 Если (!CmdObject->TryGetObjectField(GetCommandDataJsonKey(), ActionDataObject))
85   Возвращает false
87 Если (!((*ActionDataObject)->TryGetStringField(GetSourceFilenameJsonKey(), SourceFilename)))
89   Возвращает false
93 Записывает в bIsDataInitialize значение IsActionDataObjectValid(*(*ActionDataObject))
94 Возвращает bIsDataInitialize
```

<a id="sym-410252"></a>

## UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 97 · function

```
FString UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::ToJson() const
```

Границы Ctags · строки 97–111

```
99 Объявляет — TSharedPtr<FJsonObject> ResultObject = MakeShared<FJsonObject>();
101 Вызывает ResultObject->SetStringField(GetResultFilenameJsonKey(), GetResultFilename())
103 Объявляет — FString JsonResult;
104 Объявляет — TSharedRef< TJsonWriter< TCHAR, TPrettyJsonPrintPolicy<TCHAR> > > JsonWriter = TJsonWriterFactory< TCHAR, TPrettyJsonPrintPolicy<TCHAR> >::Create(&JsonResult);
105 Если (!FJsonSerializer::Serialize(ResultObject.ToSharedRef(), JsonWriter))
108   Возвращает FString()
110 Возвращает JsonResult
```

<a id="sym-410253"></a>

## UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 113 · function

```
bool UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::FromJson(const FString & JsonString)
```

Границы Ctags · строки 113–124

```
115 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(JsonString);
117 Объявляет — TSharedPtr<FJsonObject> ResultObject;
118 Если (!FJsonSerializer::Deserialize(Reader, ResultObject) || !ResultObject.IsValid())
121   Возвращает false
123 Возвращает ResultObject->TryGetStringField(GetResultFilenameJsonKey(), ResultFilename)
```

<a id="sym-410254"></a>

## UE::Interchange::FJsonFetchPayloadCmd::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 126 · function

```
FString UE::Interchange::FJsonFetchPayloadCmd::ToJson() const
```

AST · строки 126–147

```
129 Вызывает ensure(bIsDataInitialize)
131 Объявляет — TSharedPtr<FJsonObject> CmdObject = MakeShared<FJsonObject>();
132 Объявляет — TSharedPtr<FJsonObject> ActionDataObject = MakeShared<FJsonObject>();
134 Вызывает CmdObject->SetStringField(GetCommandIDJsonKey(), GetAction())
135 Вызывает CmdObject->SetStringField(GetTranslatorIDJsonKey(), GetTranslatorID())
136 Вызывает ActionDataObject->SetStringField(GetPayloadKeyJsonKey(), GetPayloadKey())
137 Вызывает CmdObject->SetObjectField(GetCommandDataJsonKey(), ActionDataObject)
139 Объявляет — FString FetchPayloadCmd;
140 Объявляет — TSharedRef< TJsonWriter< TCHAR, TPrettyJsonPrintPolicy<TCHAR> > > JsonWriter = TJsonWriterFactory< TCHAR, TPrettyJsonPrintPolicy<TCHAR> >::Create(&FetchPayloadCmd);
141 Если (!FJsonSerializer::Serialize(CmdObject.ToSharedRef(), JsonWriter))
144   Возвращает FString()
146 Возвращает FetchPayloadCmd
```

<a id="sym-410255"></a>

## UE::Interchange::FJsonFetchPayloadCmd::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 149 · function

```
bool UE::Interchange::FJsonFetchPayloadCmd::FromJson(const FString & JsonString)
```

AST · строки 149–192

```
151 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(JsonString);
153 Объявляет — TSharedPtr<FJsonObject> CmdObject;
154 Если (!FJsonSerializer::Deserialize(Reader, CmdObject) || !CmdObject.IsValid())
157   Возвращает false
159 Объявляет — FString JsonActionValue;
160 Если (!CmdObject->TryGetStringField(GetCommandIDJsonKey(), JsonActionValue))
163   Возвращает false
166 Если (!JsonActionValue.Equals(GetAction()))
169   Возвращает false
173 Если (!CmdObject->TryGetStringField(GetTranslatorIDJsonKey(), TranslatorID))
176   Возвращает false
178 Объявляет — const TSharedPtr<FJsonObject>* ActionDataObject = nullptr;
179 Если (!CmdObject->TryGetObjectField(GetCommandDataJsonKey(), ActionDataObject))
182   Возвращает false
184 Если (!((*ActionDataObject)->TryGetStringField(GetPayloadKeyJsonKey(), PayloadKey)))
186   Возвращает false
190 Записывает в bIsDataInitialize значение true
191 Возвращает true
```

<a id="sym-410256"></a>

## UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 194 · function

```
FString UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::ToJson() const
```

Границы Ctags · строки 194–208

```
196 Объявляет — TSharedPtr<FJsonObject> ResultObject = MakeShared<FJsonObject>();
198 Вызывает ResultObject->SetStringField(GetResultFilenameJsonKey(), GetResultFilename())
200 Объявляет — FString JsonResult;
201 Объявляет — TSharedRef< TJsonWriter< TCHAR, TPrettyJsonPrintPolicy<TCHAR> > > JsonWriter = TJsonWriterFactory< TCHAR, TPrettyJsonPrintPolicy<TCHAR> >::Create(&JsonResult);
202 Если (!FJsonSerializer::Serialize(ResultObject.ToSharedRef(), JsonWriter))
205   Возвращает FString()
207 Возвращает JsonResult
```

<a id="sym-410257"></a>

## UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 210 · function

```
bool UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::FromJson(const FString & JsonString)
```

Границы Ctags · строки 210–221

```
212 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(JsonString);
214 Объявляет — TSharedPtr<FJsonObject> ResultObject;
215 Если (!FJsonSerializer::Deserialize(Reader, ResultObject) || !ResultObject.IsValid())
218   Возвращает false
220 Возвращает ResultObject->TryGetStringField(GetResultFilenameJsonKey(), ResultFilename)
```

<a id="sym-410258"></a>

## UE::Interchange::FJsonFetchMeshPayloadCmd::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 224 · function

```
FString UE::Interchange::FJsonFetchMeshPayloadCmd::ToJson() const
```

AST · строки 224–249

```
227 Вызывает ensure(bIsDataInitialize)
229 Объявляет — TSharedPtr<FJsonObject> CmdObject = MakeShared<FJsonObject>();
230 Объявляет — TSharedPtr<FJsonObject> ActionDataObject = MakeShared<FJsonObject>();
232 Вызывает CmdObject->SetStringField(GetCommandIDJsonKey(), GetAction())
233 Вызывает CmdObject->SetStringField(GetTranslatorIDJsonKey(), GetTranslatorID())
234 Вызывает ActionDataObject->SetStringField(GetPayloadKeyJsonKey(), GetPayloadKey())
237 Вызывает ActionDataObject->SetStringField(GetMeshGlobalTransformJsonKey(), GetMeshGlobalTransform().ToString())
239 Вызывает CmdObject->SetObjectField(GetCommandDataJsonKey(), ActionDataObject)
241 Объявляет — FString FetchPayloadCmd;
242 Объявляет — TSharedRef< TJsonWriter< TCHAR, TPrettyJsonPrintPolicy<TCHAR> > > JsonWriter = TJsonWriterFactory< TCHAR, TPrettyJsonPrintPolicy<TCHAR> >::Create(&FetchPayloadCmd);
243 Если (!FJsonSerializer::Serialize(CmdObject.ToSharedRef(), JsonWriter))
246   Возвращает FString()
248 Возвращает FetchPayloadCmd
```

<a id="sym-410259"></a>

## UE::Interchange::FJsonFetchMeshPayloadCmd::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 251 · function

```
bool UE::Interchange::FJsonFetchMeshPayloadCmd::FromJson(const FString & JsonString)
```

AST · строки 251–305

```
253 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(JsonString);
255 Объявляет — TSharedPtr<FJsonObject> CmdObject;
256 Если (!FJsonSerializer::Deserialize(Reader, CmdObject) || !CmdObject.IsValid())
259   Возвращает false
261 Объявляет — FString JsonActionValue;
262 Если (!CmdObject->TryGetStringField(GetCommandIDJsonKey(), JsonActionValue))
265   Возвращает false
268 Если (!JsonActionValue.Equals(GetAction()))
271   Возвращает false
275 Если (!CmdObject->TryGetStringField(GetTranslatorIDJsonKey(), TranslatorID))
278   Возвращает false
280 Объявляет — const TSharedPtr<FJsonObject>* ActionDataObject = nullptr;
281 Если (!CmdObject->TryGetObjectField(GetCommandDataJsonKey(), ActionDataObject))
284   Возвращает false
286 Если (!((*ActionDataObject)->TryGetStringField(GetPayloadKeyJsonKey(), PayloadKey)))
288   Возвращает false
292 Объявляет — FString TransformString;
293 Если (!((*ActionDataObject)->TryGetStringField(GetMeshGlobalTransformJsonKey(), TransformString)))
295   Возвращает false
297 Если (!MeshGlobalTransform.InitFromString(TransformString))
299   Возвращает false
303 Записывает в bIsDataInitialize значение true
304 Возвращает true
```

<a id="sym-410260"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 307 · function

```
FString UE::Interchange::FJsonFetchAnimationQueriesCmd::ToJson() const
```

AST · строки 307–334

```
310 Вызывает ensure(bIsDataInitialize)
312 Объявляет — TSharedPtr<FJsonObject> CmdObject = MakeShared<FJsonObject>();
314 Объявляет — TSharedPtr<FJsonObject> ActionDataObject = MakeShared<FJsonObject>();
316 Вызывает CmdObject->SetStringField(GetCommandIDJsonKey(), GetAction())
317 Вызывает CmdObject->SetStringField(GetTranslatorIDJsonKey(), GetTranslatorID())
319 Вызывает ActionDataObject->SetStringField(GetPayloadKeyJsonKey(), GetPayloadKey())
322 Вызывает ActionDataObject->SetStringField(GetQueriesJsonStringKey(), QueriesJsonString)
324 Вызывает CmdObject->SetObjectField(GetCommandDataJsonKey(), ActionDataObject)
326 Объявляет — FString FetchPayloadCmd;
327 Объявляет — TSharedRef< TJsonWriter< TCHAR, TPrettyJsonPrintPolicy<TCHAR> > > JsonWriter = TJsonWriterFactory< TCHAR, TPrettyJsonPrintPolicy<TCHAR> >::Create(&FetchPayloadCmd);
328 Если (!FJsonSerializer::Serialize(CmdObject.ToSharedRef(), JsonWriter))
331   Возвращает FString()
333 Возвращает FetchPayloadCmd
```

<a id="sym-410261"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 336 · function

```
bool UE::Interchange::FJsonFetchAnimationQueriesCmd::FromJson(const FString & JsonString)
```

AST · строки 336–385

```
338 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(JsonString);
340 Объявляет — TSharedPtr<FJsonObject> CmdObject;
341 Если (!FJsonSerializer::Deserialize(Reader, CmdObject) || !CmdObject.IsValid())
344   Возвращает false
347 Объявляет — FString JsonActionValue;
348 Если (!CmdObject->TryGetStringField(GetCommandIDJsonKey(), JsonActionValue))
351   Возвращает false
354 Если (!JsonActionValue.Equals(GetAction()))
357   Возвращает false
361 Если (!CmdObject->TryGetStringField(GetTranslatorIDJsonKey(), TranslatorID))
364   Возвращает false
366 Объявляет — const TSharedPtr<FJsonObject>* ActionDataObject = nullptr;
367 Если (!CmdObject->TryGetObjectField(GetCommandDataJsonKey(), ActionDataObject))
370   Возвращает false
372 Если (!((*ActionDataObject)->TryGetStringField(GetPayloadKeyJsonKey(), PayloadKey)))
374   Возвращает false
377 Если (!((*ActionDataObject)->TryGetStringField(GetQueriesJsonStringKey(), QueriesJsonString)))
379   Возвращает false
383 Записывает в bIsDataInitialize значение true
384 Возвращает true
```

<a id="sym-410262"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 387 · function

```
FString UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::ToJson() const
```

Границы Ctags · строки 387–404

```
389 Объявляет — TSharedPtr<FJsonObject> ResultObject = MakeShared<FJsonObject>();
391 Перебор — for (const TPair<FString, FString>& HashToFilename : HashToFilenames)
393   Вызывает ResultObject->SetStringField(HashToFilename.Key, HashToFilename.Value)
396 Объявляет — FString JsonResult;
397 Объявляет — TSharedRef< TJsonWriter< TCHAR, TPrettyJsonPrintPolicy<TCHAR> > > JsonWriter = TJsonWriterFactory< TCHAR, TPrettyJsonPrintPolicy<TCHAR> >::Create(&JsonResult);
398 Если (!FJsonSerializer::Serialize(ResultObject.ToSharedRef(), JsonWriter))
401   Возвращает FString()
403 Возвращает JsonResult
```

<a id="sym-410263"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeDispatcherTask.cpp, строка 406 · function

```
bool UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::FromJson(const FString & JsonString)
```

Границы Ctags · строки 406–427

```
408 Вызывает HashToFilenames.Empty()
410 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(JsonString);
412 Объявляет — TSharedPtr<FJsonObject> ResultObject;
413 Если (!FJsonSerializer::Deserialize(Reader, ResultObject) || !ResultObject.IsValid())
416   Возвращает false
419 Вызывает HashToFilenames.Reserve(ResultObject->Values.Num())
421 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Value : ResultObject->Values)
423   Вызывает HashToFilenames.Add(FString(Value.Key), Value.Value->AsString())
426 Возвращает true
```

<a id="sym-410264"></a>

## UE::Interchange::FInterchangeWorkerHandler::FInterchangeWorkerHandler

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 23 · function

```
UE::Interchange::FInterchangeWorkerHandler::FInterchangeWorkerHandler(FInterchangeDispatcher & InDispatcher,FString & InResultFolder)
```

AST · строки 23–35

```
24 Инициализирует — : Dispatcher(InDispatcher) , WorkerState(EWorkerState::Uninitialized) , ErrorState(EWorkerErrorState::Ok) , ResultFolder(InResultFolder) , bShouldTerminate(false)
31 Объявляет — const int32 UniqueID = (FPlatformTime::Cycles64() & 0x00000000EFFFFFFF);
32 Записывает в ThreadName значение FString(TEXT("InterchangeWorkerHandler_")) + FString::FromInt(UniqueID)
33 Записывает в IOThread значение FThread(*ThreadName, [this]() { Run(); })
34 Записывает в LastProgressMessageTime значение FPlatformTime::Seconds()
```

<a id="sym-410265"></a>

## UE::Interchange::FInterchangeWorkerHandler::FInterchangeWorkerHandler::__anon39c5d4510102

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 33 · function

```
UE::Interchange::FInterchangeWorkerHandler::FInterchangeWorkerHandler::__anon39c5d4510102()
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [this]
33 Вызывает Run()
```

<a id="sym-410266"></a>

## UE::Interchange::FInterchangeWorkerHandler::~FInterchangeWorkerHandler

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 37 · function

```
UE::Interchange::FInterchangeWorkerHandler::~FInterchangeWorkerHandler()
```

Передаёт управление StopBlocking без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает StopBlocking()
```

<a id="sym-410267"></a>

## UE::Interchange::FInterchangeWorkerHandler::StartWorkerProcess

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 42 · function

```
void UE::Interchange::FInterchangeWorkerHandler::StartWorkerProcess()
```

AST · строки 42–77

```
44 Объявляет — uint32 WorkerProcessId = 0;
46 Вызывает ensure(ErrorState == EWorkerErrorState::Ok)
47 Объявляет — FString ProcessorPath = Dispatcher.GetWorkerApplicationPath();
48 Если (FPaths::FileExists(ProcessorPath))
50   Объявляет — int32 ListenPort = NetworkInterface.GetListeningPort();
51   Если (ListenPort == 0)
53     Записывает в ErrorState значение EWorkerErrorState::ConnectionFailed_NotBound
54     Завершает вызов без значения
57   Объявляет — FString CommandToProcess;
62   Объявляет — FString BaseDir = FPlatformProcess::BaseDir();
63   Обновляет CommandToProcess операцией += с TEXT(" -basedir=\"") + BaseDir + TEXT("\"")
64   Обновляет CommandToProcess операцией += с TEXT(" -ServerPID ") + FString::FromInt(FPlatformProcess::GetCurrentProcessId())
65   Обновляет CommandToProcess операцией += с TEXT(" -ServerPort ") + FString::FromInt(ListenPort)
66   Обновляет CommandToProcess операцией += с TEXT(" -InterchangeDispatcherVersion \"") + DispatcherCommandVersion::ToString() + TEXT('"')
67   Обновляет CommandToProcess операцией += с TEXT(" -ResultFolder \"") + ResultFolder + TEXT("\"")
68   Вызывает UE_LOGF(LogInterchangeDispatcher, Verbose, "CommandToProcess: %ls", *CommandToProcess)
69   Записывает в WorkerHandle значение FPlatformProcess::CreateProc(*ProcessorPath, *CommandToProcess, true, false, false, &WorkerProcessId, 0, nullptr, nullptr)
72 Если (!WorkerHandle.IsValid() || !FPlatformProcess::IsProcRunning(WorkerHandle) || !FPlatformProcess::IsApplicationRunning(WorkerProcessId))
74   Записывает в ErrorState значение EWorkerErrorState::WorkerProcess_CantCreate
75   Завершает вызов без значения
```

<a id="sym-410268"></a>

## UE::Interchange::FInterchangeWorkerHandler::ValidateConnection

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 79 · function

```
void UE::Interchange::FInterchangeWorkerHandler::ValidateConnection()
```

AST · строки 79–133

```
81 Если (!NetworkInterface.IsValid())
83   Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "NetworkInterface lost")
84   Записывает в WorkerState значение EWorkerState::Closing
85   Записывает в ErrorState значение EWorkerErrorState::ConnectionLost
87 Иначе
87   Если (WorkerHandle.IsValid() && !FPlatformProcess::IsProcRunning(WorkerHandle))
89     Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "Worker lost")
90     Записывает в WorkerState значение EWorkerState::Closing
91     Записывает в ErrorState значение EWorkerErrorState::WorkerProcess_Lost
94 Объявляет — const double MinimumProgressTime = 5.0;
95 Объявляет — const double ProgressTickTime = 5.0;
96 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
97 Если (CurrentTime - LastProgressMessageTime > ProgressTickTime)
99   Записывает в LastProgressMessageTime значение CurrentTime
100   Объявляет — FScopeLock Lock(&CurrentTasksLock);
101   Объявляет — TArray<int32> TasksToQuery;
103   Перебор — for (const int32 TaskIndex : CurrentTasks)
105     Объявляет — UE::Interchange::ETaskState TaskState;
106     Объявляет — double TaskRunningStateStartTime;
107     Вызывает Dispatcher.GetTaskState(TaskIndex, TaskState, TaskRunningStateStartTime)
109     Если (TaskState == ETaskState::Running)
111       Объявляет — double RunningTime = FPlatformTime::Seconds() - TaskRunningStateStartTime;
113       Если (RunningTime > MinimumProgressTime)
115         Вызывает TasksToQuery.Add(TaskIndex)
120   Объявляет — FQueryTaskProgressCommand QueryProgressCommand(TasksToQuery);
122   Если (CommandIO.SendCommand(QueryProgressCommand, Config::SendCommandTimeout_s))
124     Вызывает UE_LOGF(LogInterchangeDispatcher, Verbose, "Query progress command sent")
126   Иначе
129     Записывает в WorkerState значение EWorkerState::Closing
130     Записывает в ErrorState значение EWorkerErrorState::ConnectionLost_SendFailed
```

<a id="sym-410269"></a>

## UE::Interchange::FInterchangeWorkerHandler::Run

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 135 · function

```
void UE::Interchange::FInterchangeWorkerHandler::Run()
```

AST · строки 135–141

```
137 Записывает в WorkerState значение EWorkerState::Uninitialized
138 Вызывает RunInternal()
139 Записывает в WorkerState значение EWorkerState::Terminated
140 Вызывает UE_CLOGF(ErrorState != EWorkerErrorState::Ok, LogInterchangeDispatcher, Display, "Handler ended with fault: %ls", EWorkerErrorStateAsString(ErrorState))
```

<a id="sym-410270"></a>

## UE::Interchange::FInterchangeWorkerHandler::KillAllCurrentTasks

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 143 · function

```
void UE::Interchange::FInterchangeWorkerHandler::KillAllCurrentTasks()
```

AST · строки 143–153

```
145 Объявляет — FScopeLock Lock(&CurrentTasksLock);
147 Перебор — for (const int32 TaskIndex : CurrentTasks)
149   Объявляет — TArray<FString> GarbageMessages;
150   Вызывает Dispatcher.SetTaskState(TaskIndex, ETaskState::ProcessFailed, FString(), GarbageMessages)
152 Вызывает CurrentTasks.Empty()
```

<a id="sym-410271"></a>

## UE::Interchange::FInterchangeWorkerHandler::RunInternal

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 155 · function

```
void UE::Interchange::FInterchangeWorkerHandler::RunInternal()
```

AST · строки 155–343

```
157 Объявляет — auto StartNewTask = [this]()->bool { // Fetch a new task TOptional<FTask> CurrentTask = Dispatcher.GetNextTask(); bool bSucceed = false; if (CurrentTask.IsSet()) { FRunTaskCommand NewTask(CurrentTask.GetValue()); { FScopeLock Lock(&CurrentTasksLock); CurrentTasks.Add(NewTask.TaskIndex); } if (CommandIO.SendCommand(NewTask, Config::SendCommandTimeout_s)) { UE_LOGF(LogInterchangeDispatcher, Verbose, "New task command sent"); bSucceed = true; } else { // Signal that the Task was not processed TArray<FString> GarbageMessages; Dispatcher.SetTaskState(CurrentTask->Index, ETaskState::ProcessFailed, FString(), GarbageMessages); WorkerState = EWorkerState::Closing; ErrorState = EWorkerErrorState::ConnectionLost_SendFailed; } } return bSucceed; };
187 Объявляет — auto SetTerminatedState = [this]() { //Always broadcast before setting the "terminated" state. API "IsAlive" is use by the dispatcher to reset the worker handler when worker handler state is "terminated" //Notify the dispatcher the worker handler is done so it can terminate queue tasks OnWorkerHandlerExitLoop.Broadcast(); WorkerState = EWorkerState::Terminated; };
195 Цикл с условием — while (IsAlive())
197   Выбор ветви — switch (WorkerState)
199     Ветка EWorkerState::Uninitialized
201       Записывает в ErrorState значение EWorkerErrorState::Ok
203       Вызывает StartWorkerProcess()
205       Если (ErrorState != EWorkerErrorState::Ok)
207         Вызывает SetTerminatedState()
208         Выходит из ближайшего цикла или switch — break;
212       Объявляет — static const FString SocketDescription = TEXT("InterchangeWorkerHandler");
213       Если (!NetworkInterface.Accept(SocketDescription, Config::AcceptTimeout_s))
215         Записывает в ErrorState значение EWorkerErrorState::ConnectionFailed_NoClient
217       Иначе
219         Вызывает CommandIO.SetNetworkInterface(&NetworkInterface)
222       Если (ErrorState != EWorkerErrorState::Ok)
224         Записывает в WorkerState значение EWorkerState::Closing
225         Выходит из ближайшего цикла или switch — break;
228       Записывает в WorkerState значение EWorkerState::Idle
229       Выходит из ближайшего цикла или switch — break;
232     Ветка EWorkerState::Idle
234       Вызывает ValidateConnection()
235       Если (ErrorState == EWorkerErrorState::WorkerProcess_Lost)
237         Записывает в WorkerState значение EWorkerState::Closing
239       Иначе
242         Если (StartNewTask())
244           Записывает в WorkerState значение EWorkerState::Processing
245           Выходит из ближайшего цикла или switch — break;
249         Если (bShouldTerminate)
251           Вызывает UE_LOGF(LogInterchangeDispatcher, Verbose, "Exit loop gracefully")
252           Записывает в WorkerState значение EWorkerState::Closing
255         Иначе
255           Если (WorkerState == EWorkerState::Idle)
257             Вызывает FPlatformProcess::Sleep(static_cast<float>(Config::IdleLoopDelay))
260       Выходит из ближайшего цикла или switch — break;
263     Ветка EWorkerState::Processing
265       Вызывает ValidateConnection()
266       Если (ErrorState == EWorkerErrorState::WorkerProcess_Lost)
268         Записывает в WorkerState значение EWorkerState::Closing
270       Иначе
273         Если (TSharedPtr<ICommand> Command = CommandIO.GetNextCommand(Config::IdleLoopDelay))
275           Вызывает ProcessCommand(*Command)
279         Если (bShouldTerminate)
281           Вызывает UE_LOGF(LogInterchangeDispatcher, Verbose, "Exit loop gracefully")
282           Записывает в WorkerState значение EWorkerState::Closing
285         Иначе
285           Если (WorkerState == EWorkerState::Processing)
287             Вызывает FPlatformProcess::Sleep(Config::ProcessingLoopDelay)
290       Выходит из ближайшего цикла или switch — break;
293     Ветка EWorkerState::Closing
296       Если (WorkerHandle.IsValid())
298         Объявляет — bool CloseByCommand = Config::CloseProcessByCommand && CommandIO.IsValid() && FPlatformProcess::IsProcRunning(WorkerHandle);
300         Объявляет — bool bClosed = false;
301         Если (CloseByCommand)
303           Объявляет — FTerminateCommand Terminate;
304           Вызывает CommandIO.SendCommand(Terminate, 0)
306           Цикл — for (int32 i = 0; i < int32(10. * Config::TerminateTimeout_s); ++i)
308             Если (!FPlatformProcess::IsProcRunning(WorkerHandle))
310               Записывает в bClosed значение true
311               Выходит из ближайшего цикла или switch — break;
313             Вызывает FPlatformProcess::Sleep(0.1f)
317         Если (!bClosed)
319           Вызывает FPlatformProcess::TerminateProc(WorkerHandle, true)
324       Вызывает CommandIO.Disconnect(0)
325       Цикл с условием — while (TSharedPtr<ICommand> Command = CommandIO.GetNextCommand(0))
327         Вызывает ProcessCommand(*Command)
331       Вызывает KillAllCurrentTasks()
333       Вызывает SetTerminatedState()
334       Выходит из ближайшего цикла или switch — break;
337     Ветка default
339       Вызывает ensureMsgf(false, TEXT("missing case handling"))
```

<a id="sym-410272"></a>

## UE::Interchange::FInterchangeWorkerHandler::RunInternal::__anon39c5d4510202

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 158 · function

```
bool UE::Interchange::FInterchangeWorkerHandler::RunInternal::__anon39c5d4510202()
```

Лямбда AST · строки 158–185

```
157 Захват лямбды — [this]
160 Объявляет — TOptional<FTask> CurrentTask = Dispatcher.GetNextTask();
161 Объявляет — bool bSucceed = false;
162 Если (CurrentTask.IsSet())
164   Объявляет — FRunTaskCommand NewTask(CurrentTask.GetValue());
166   Объявляет — FScopeLock Lock(&CurrentTasksLock);
167   Вызывает CurrentTasks.Add(NewTask.TaskIndex)
170   Если (CommandIO.SendCommand(NewTask, Config::SendCommandTimeout_s))
172     Вызывает UE_LOGF(LogInterchangeDispatcher, Verbose, "New task command sent")
173     Записывает в bSucceed значение true
175   Иначе
178     Объявляет — TArray<FString> GarbageMessages;
179     Вызывает Dispatcher.SetTaskState(CurrentTask->Index, ETaskState::ProcessFailed, FString(), GarbageMessages)
180     Записывает в WorkerState значение EWorkerState::Closing
181     Записывает в ErrorState значение EWorkerErrorState::ConnectionLost_SendFailed
184 Возвращает bSucceed
```

<a id="sym-410273"></a>

## UE::Interchange::FInterchangeWorkerHandler::RunInternal::__anon39c5d4510302

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 188 · function

```
UE::Interchange::FInterchangeWorkerHandler::RunInternal::__anon39c5d4510302()
```

Лямбда AST · строки 188–193

```
187 Захват лямбды — [this]
191 Вызывает OnWorkerHandlerExitLoop.Broadcast()
192 Записывает в WorkerState значение EWorkerState::Terminated
```

<a id="sym-410274"></a>

## UE::Interchange::FInterchangeWorkerHandler::Stop

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 345 · function

```
void UE::Interchange::FInterchangeWorkerHandler::Stop()
```

Выполняет присваивание bShouldTerminate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 345–348

```
347 Записывает в bShouldTerminate значение true
```

<a id="sym-410275"></a>

## UE::Interchange::FInterchangeWorkerHandler::StopBlocking

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 350 · function

```
void UE::Interchange::FInterchangeWorkerHandler::StopBlocking()
```

AST · строки 350–357

```
352 Вызывает Stop()
353 Если (IOThread.IsJoinable())
355   Вызывает IOThread.Join()
```

<a id="sym-410276"></a>

## UE::Interchange::FInterchangeWorkerHandler::IsAlive

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 359 · function

```
bool UE::Interchange::FInterchangeWorkerHandler::IsAlive() const
```

AST · строки 359–362

```
361 Возвращает !EnumHasAnyFlags(EWorkerState(WorkerState), EWorkerState::Terminated)
```

<a id="sym-410277"></a>

## UE::Interchange::FInterchangeWorkerHandler::ProcessCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 364 · function

```
void UE::Interchange::FInterchangeWorkerHandler::ProcessCommand(ICommand & Command)
```

AST · строки 364–387

```
366 Выбор ветви — switch (Command.GetType())
368   Ветка ECommandId::Ping
369     Вызывает ProcessCommand(StaticCast<FPingCommand&>(Command))
370     Выходит из ближайшего цикла или switch — break;
372   Ветка ECommandId::Error
373     Вызывает ProcessCommand(StaticCast<FErrorCommand&>(Command))
374     Выходит из ближайшего цикла или switch — break;
376   Ветка ECommandId::NotifyEndTask
377     Вызывает ProcessCommand(StaticCast<FCompletedTaskCommand&>(Command))
378     Выходит из ближайшего цикла или switch — break;
380   Ветка ECommandId::CompletedQueryTaskProgress
381     Вызывает ProcessCommand(StaticCast<FCompletedQueryTaskProgressCommand&>(Command))
382     Выходит из ближайшего цикла или switch — break;
384   Ветка default
385     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-410278"></a>

## UE::Interchange::FInterchangeWorkerHandler::ProcessCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 389 · function

```
void UE::Interchange::FInterchangeWorkerHandler::ProcessCommand(FPingCommand & PingCommand)
```

AST · строки 389–394

```
391 Записывает в bPingCommandReceived значение true
392 Объявляет — UE::Interchange::FBackPingCommand BackPing;
393 Вызывает CommandIO.SendCommand(BackPing, 0)
```

<a id="sym-410279"></a>

## UE::Interchange::FInterchangeWorkerHandler::ProcessCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 396 · function

```
void UE::Interchange::FInterchangeWorkerHandler::ProcessCommand(FErrorCommand & ErrorCommand)
```

AST · строки 396–402

```
398 Вызывает UE_LOGF(LogInterchangeDispatcher, Display, "%ls", *ErrorCommand.ErrorMessage)
399 Вызывает this->Dispatcher.SetInterchangeWorkerFatalError(ErrorCommand.ErrorMessage)
400 Объявляет — FTerminateCommand Terminate;
401 Вызывает CommandIO.SendCommand(Terminate, 0)
```

<a id="sym-410280"></a>

## UE::Interchange::FInterchangeWorkerHandler::ProcessCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 404 · function

```
void UE::Interchange::FInterchangeWorkerHandler::ProcessCommand(FCompletedTaskCommand & CompletedTaskCommand)
```

AST · строки 404–413

```
407 Объявляет — FScopeLock Lock(&CurrentTasksLock);
408 Вызывает CurrentTasks.Remove(CompletedTaskCommand.TaskIndex)
410 Вызывает Dispatcher.SetTaskState(CompletedTaskCommand.TaskIndex, CompletedTaskCommand.ProcessResult, CompletedTaskCommand.JSonResult, CompletedTaskCommand.JSonMessages)
412 Записывает в WorkerState значение EWorkerState::Idle
```

<a id="sym-410281"></a>

## UE::Interchange::FInterchangeWorkerHandler::ProcessCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 415 · function

```
void UE::Interchange::FInterchangeWorkerHandler::ProcessCommand(FCompletedQueryTaskProgressCommand & CompletedQueryTaskProgressCommand)
```

AST · строки 415–434

```
417 Перебор — for (const FCompletedQueryTaskProgressCommand::FTaskProgressData& TaskData : CompletedQueryTaskProgressCommand.TaskStates)
419   Если (TaskData.TaskState != ETaskState::Running)
421     Объявляет — ETaskState CurrentTaskState;
422     Объявляет — double TaskRunningStateStartTime;
423     Вызывает Dispatcher.GetTaskState(TaskData.TaskIndex, CurrentTaskState, TaskRunningStateStartTime)
424     Если (CurrentTaskState == ETaskState::Running)
428       Объявляет — FString EmptyGarbage1;
429       Объявляет — TArray<FString> EmptyGarbage2;
430       Вызывает Dispatcher.SetTaskState(TaskData.TaskIndex, ETaskState::ProcessFailed, EmptyGarbage1, EmptyGarbage2)
```

<a id="sym-410282"></a>

## UE::Interchange::FInterchangeWorkerHandler::EWorkerErrorStateAsString

Plugins/Interchange/Runtime/Source/Dispatcher/Private/InterchangeWorkerHandler.cpp, строка 436 · function

```
const TCHAR * UE::Interchange::FInterchangeWorkerHandler::EWorkerErrorStateAsString(EWorkerErrorState Error)
```

AST · строки 436–449

```
438 Выбор ветви — switch (Error)
440   Ветка EWorkerErrorState::Ok
440     Возвращает TEXT("Ok")
441   Ветка EWorkerErrorState::ConnectionFailed_NotBound
441     Возвращает TEXT("Connection failed (socket not bound)")
442   Ветка EWorkerErrorState::ConnectionFailed_NoClient
442     Возвращает TEXT("Connection failed (No connection from client)")
443   Ветка EWorkerErrorState::ConnectionLost
443     Возвращает TEXT("Connection lost")
444   Ветка EWorkerErrorState::ConnectionLost_SendFailed
444     Возвращает TEXT("Connection lost (send failed)")
445   Ветка EWorkerErrorState::WorkerProcess_CantCreate
445     Возвращает TEXT("Worker process issue (cannot create worker process)")
446   Ветка EWorkerErrorState::WorkerProcess_Lost
446     Возвращает TEXT("Worker process issue (worker lost)")
447   Ветка default
447     Возвращает TEXT("unknown")
```

<a id="sym-410283"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::FJsonFBXLoadSourceCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/FBX/InterchangeDispatcherFBXTasks.h, строка 13 · function

```
UE::Interchange::FJsonFBXLoadSourceCmd::FJsonFBXLoadSourceCmd()
```

AST · строки 13–13

```
13 Инициализирует — : FJsonLoadSourceCmd()
13 Пустое тело функции.
```

<a id="sym-410284"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::FJsonFBXLoadSourceCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/FBX/InterchangeDispatcherFBXTasks.h, строка 15 · function

```
UE::Interchange::FJsonFBXLoadSourceCmd::FJsonFBXLoadSourceCmd(const FString & InTranslatorID,const FString & InSourceFilename,const bool InbConvertScene,const bool InbForceFrontXAxis,const bool InbConvertSceneUnit,const bool InbKeepFbxNamespace,const bool InbConsiderClusterBeforePoseForMeshBindPose)
```

AST · строки 15–29

```
22 Инициализирует — : FJsonLoadSourceCmd(InTranslatorID, InSourceFilename) , bConvertScene(InbConvertScene) , bForceFrontXAxis(InbForceFrontXAxis) , bConvertSceneUnit(InbConvertSceneUnit) , bKeepFbxNamespace(InbKeepFbxNamespace) , bConsiderClusterBeforePoseForMeshBindPose(InbConsiderClusterBeforePoseForMeshBindPose)
28 Пустое тело функции.
```

<a id="sym-410285"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::GetActionDataObject

Plugins/Interchange/Runtime/Source/Dispatcher/Public/FBX/InterchangeDispatcherFBXTasks.h, строка 31 · prototype

```
TSharedPtr<FJsonObject> UE::Interchange::FJsonFBXLoadSourceCmd::GetActionDataObject() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410192)

<a id="sym-410286"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::IsActionDataObjectValid

Plugins/Interchange/Runtime/Source/Dispatcher/Public/FBX/InterchangeDispatcherFBXTasks.h, строка 32 · prototype

```
bool UE::Interchange::FJsonFBXLoadSourceCmd::IsActionDataObjectValid(const FJsonObject & ActionDataObject)
```

[Разбор связанной реализации](symbols-0411.md#sym-410193)

<a id="sym-410287"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::GetDoesConvertScene

Plugins/Interchange/Runtime/Source/Dispatcher/Public/FBX/InterchangeDispatcherFBXTasks.h, строка 34 · function

```
bool UE::Interchange::FJsonFBXLoadSourceCmd::GetDoesConvertScene() const
```

AST · строки 34–39

```
37 Вызывает ensure(bIsDataInitialize)
38 Возвращает bConvertScene
```

<a id="sym-410288"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::GetDoesForceFrontXAxis

Plugins/Interchange/Runtime/Source/Dispatcher/Public/FBX/InterchangeDispatcherFBXTasks.h, строка 41 · function

```
bool UE::Interchange::FJsonFBXLoadSourceCmd::GetDoesForceFrontXAxis() const
```

AST · строки 41–46

```
44 Вызывает ensure(bIsDataInitialize)
45 Возвращает bForceFrontXAxis
```

<a id="sym-410289"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::GetDoesConvertSceneUnit

Plugins/Interchange/Runtime/Source/Dispatcher/Public/FBX/InterchangeDispatcherFBXTasks.h, строка 48 · function

```
bool UE::Interchange::FJsonFBXLoadSourceCmd::GetDoesConvertSceneUnit() const
```

AST · строки 48–53

```
51 Вызывает ensure(bIsDataInitialize)
52 Возвращает bConvertSceneUnit
```

<a id="sym-410290"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::GetDoesKeepFbxNamespace

Plugins/Interchange/Runtime/Source/Dispatcher/Public/FBX/InterchangeDispatcherFBXTasks.h, строка 55 · function

```
bool UE::Interchange::FJsonFBXLoadSourceCmd::GetDoesKeepFbxNamespace() const
```

AST · строки 55–60

```
58 Вызывает ensure(bIsDataInitialize)
59 Возвращает bKeepFbxNamespace
```

<a id="sym-410291"></a>

## UE::Interchange::FJsonFBXLoadSourceCmd::GetDoesUseFbxClustersForBindPoseMatrices

Plugins/Interchange/Runtime/Source/Dispatcher/Public/FBX/InterchangeDispatcherFBXTasks.h, строка 62 · function

```
bool UE::Interchange::FJsonFBXLoadSourceCmd::GetDoesUseFbxClustersForBindPoseMatrices() const
```

AST · строки 62–67

```
65 Вызывает ensure(bIsDataInitialize)
66 Возвращает bConsiderClusterBeforePoseForMeshBindPose
```

<a id="sym-410292"></a>

## UE::Interchange::DispatcherCommandVersion::GetMajor

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 22 · prototype

```
UE_API int32 UE::Interchange::DispatcherCommandVersion::GetMajor()
```

[Разбор связанной реализации](symbols-0411.md#sym-410194)

Комментарий исходника

```
Major version should be updated when there is an existing API that has been change.
```

<a id="sym-410293"></a>

## UE::Interchange::DispatcherCommandVersion::GetMinor

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 24 · prototype

```
UE_API int32 UE::Interchange::DispatcherCommandVersion::GetMinor()
```

[Разбор связанной реализации](symbols-0411.md#sym-410195)

Комментарий исходника

```
Minor version must be updated when there is an addition to the API.
```

<a id="sym-410294"></a>

## UE::Interchange::DispatcherCommandVersion::GetPatch

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 26 · prototype

```
UE_API int32 UE::Interchange::DispatcherCommandVersion::GetPatch()
```

[Разбор связанной реализации](symbols-0411.md#sym-410196)

Комментарий исходника

```
Patch version should be update if there is some bug fixes in the private code.
```

<a id="sym-410295"></a>

## UE::Interchange::DispatcherCommandVersion::GetLWCDisabled

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 29 · function

```
bool UE::Interchange::DispatcherCommandVersion::GetLWCDisabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–33

```
32 Возвращает false
```

<a id="sym-410296"></a>

## UE::Interchange::DispatcherCommandVersion::ToString

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 36 · function

```
FString UE::Interchange::DispatcherCommandVersion::ToString()
```

AST · строки 36–40

```
38 Объявляет — static FString Version = FString::FromInt(GetMajor()) + TEXT(".") + FString::FromInt(GetMinor()) + TEXT(".") + FString::FromInt(GetPatch()) + TEXT(".") + FString::FromInt(GetLWCDisabled() ? 1 : 0);
39 Возвращает Version
```

<a id="sym-410297"></a>

## UE::Interchange::DispatcherCommandVersion::FromString

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 42 · function

```
bool UE::Interchange::DispatcherCommandVersion::FromString(const FString & VersionStr,int32 & OutMajor,int32 & OutMinor,int32 & OutPatch,bool & bOutLWCDisabled)
```

AST · строки 42–56

```
44 Объявляет — TArray<FString> Tokens;
45 Вызывает VersionStr.ParseIntoArray(Tokens, TEXT("."))
46 Если (Tokens.Num() != 4)
48   Возвращает false
50 Записывает в OutMajor значение FCString::Atoi(*(Tokens[0]))
51 Записывает в OutMinor значение FCString::Atoi(*(Tokens[1]))
52 Записывает в OutPatch значение FCString::Atoi(*(Tokens[2]))
53 Записывает в bOutLWCDisabled значение FCString::Atoi(*(Tokens[3])) != 0
55 Возвращает true
```

<a id="sym-410298"></a>

## UE::Interchange::DispatcherCommandVersion::IsAPICompatible

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 67 · function

```
bool UE::Interchange::DispatcherCommandVersion::IsAPICompatible(int32 Major,int32 Minor,int32 Patch,bool bLWCDisabled)
```

AST · строки 67–70

```
69 Возвращает (GetMajor() == Major && GetMinor() == Minor && GetLWCDisabled() == bLWCDisabled)
```

<a id="sym-410299"></a>

## UE::Interchange::ICommand::~ICommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 90 · prototype

```
UE::Interchange::ICommand::~ICommand()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-410300"></a>

## UE::Interchange::ICommand::GetType

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 92 · prototype

```
ECommandId UE::Interchange::ICommand::GetType() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-410301"></a>

## UE::Interchange::operator <<

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 94 · function

```
void UE::Interchange::operator <<(FArchive & Ar,ICommand & C)
```

Передаёт управление C.SerializeImpl с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 94–94

```
94 Вызывает C.SerializeImpl(Ar)
```

<a id="sym-410302"></a>

## UE::Interchange::ICommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 97 · function

```
void UE::Interchange::ICommand::SerializeImpl(FArchive &)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-410303"></a>

## UE::Interchange::CreateCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 103 · prototype

```
TSharedPtr<ICommand> UE::Interchange::CreateCommand(ECommandId CommandType)
```

[Разбор связанной реализации](symbols-0411.md#sym-410197)

Комментарий исходника

```
Create a new command from its type
```

<a id="sym-410304"></a>

## UE::Interchange::SerializeCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 106 · prototype

```
void UE::Interchange::SerializeCommand(ICommand & Command,TArray<uint8> & OutBuffer)
```

[Разбор связанной реализации](symbols-0411.md#sym-410198)

Комментарий исходника

```
Converts a command into a byte buffer
```

<a id="sym-410305"></a>

## UE::Interchange::DeserializeCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 110 · prototype

```
TSharedPtr<ICommand> UE::Interchange::DeserializeCommand(const TArray<uint8> & InBuffer)
```

[Разбор связанной реализации](symbols-0411.md#sym-410199)

Комментарий исходника

```
Converts byte buffer back into a Command
returns nullptr in case of error
```

<a id="sym-410306"></a>

## UE::Interchange::FTerminateCommand::GetType

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 117 · function

```
ECommandId UE::Interchange::FTerminateCommand::GetType() const
```

AST · строки 117–117

```
117 Возвращает ECommandId::Terminate
```

<a id="sym-410307"></a>

## UE::Interchange::FErrorCommand::GetType

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 123 · function

```
ECommandId UE::Interchange::FErrorCommand::GetType() const
```

AST · строки 123–123

```
123 Возвращает ECommandId::Error
```

<a id="sym-410308"></a>

## UE::Interchange::FErrorCommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 126 · prototype

```
UE_API void UE::Interchange::FErrorCommand::SerializeImpl(FArchive &)
```

[Разбор связанной реализации](symbols-0411.md#sym-410200)

<a id="sym-410309"></a>

## UE::Interchange::FPingCommand::GetType

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 134 · function

```
ECommandId UE::Interchange::FPingCommand::GetType() const
```

AST · строки 134–134

```
134 Возвращает ECommandId::Ping
```

<a id="sym-410310"></a>

## UE::Interchange::FBackPingCommand::GetType

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 141 · function

```
ECommandId UE::Interchange::FBackPingCommand::GetType() const
```

AST · строки 141–141

```
141 Возвращает ECommandId::BackPing
```

<a id="sym-410311"></a>

## UE::Interchange::FRunTaskCommand::FRunTaskCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 147 · prototype

```
UE::Interchange::FRunTaskCommand::FRunTaskCommand()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-410312"></a>

## UE::Interchange::FRunTaskCommand::FRunTaskCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 148 · function

```
UE::Interchange::FRunTaskCommand::FRunTaskCommand(const FTask & Task)
```

AST · строки 148–148

```
148 Инициализирует — : JsonDescription(Task.JsonDescription), TaskIndex(Task.Index)
148 Пустое тело функции.
```

<a id="sym-410313"></a>

## UE::Interchange::FRunTaskCommand::GetType

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 149 · function

```
ECommandId UE::Interchange::FRunTaskCommand::GetType() const
```

AST · строки 149–149

```
149 Возвращает ECommandId::RunTask
```

<a id="sym-410314"></a>

## UE::Interchange::FRunTaskCommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 152 · prototype

```
UE_API void UE::Interchange::FRunTaskCommand::SerializeImpl(FArchive &)
```

[Разбор связанной реализации](symbols-0411.md#sym-410201)

<a id="sym-410315"></a>

## UE::Interchange::FCompletedTaskCommand::GetType

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 162 · function

```
ECommandId UE::Interchange::FCompletedTaskCommand::GetType() const
```

AST · строки 162–162

```
162 Возвращает ECommandId::NotifyEndTask
```

<a id="sym-410316"></a>

## UE::Interchange::FCompletedTaskCommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 165 · prototype

```
UE_API void UE::Interchange::FCompletedTaskCommand::SerializeImpl(FArchive &)
```

[Разбор связанной реализации](symbols-0411.md#sym-410202)

<a id="sym-410317"></a>

## UE::Interchange::FQueryTaskProgressCommand::FQueryTaskProgressCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 177 · prototype

```
UE::Interchange::FQueryTaskProgressCommand::FQueryTaskProgressCommand()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-410318"></a>

## UE::Interchange::FQueryTaskProgressCommand::FQueryTaskProgressCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 178 · prototype

```
UE_API UE::Interchange::FQueryTaskProgressCommand::FQueryTaskProgressCommand(const TArray<int32> & Tasks)
```

[Разбор связанной реализации](symbols-0411.md#sym-410203)

<a id="sym-410319"></a>

## UE::Interchange::FQueryTaskProgressCommand::GetType

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 179 · function

```
ECommandId UE::Interchange::FQueryTaskProgressCommand::GetType() const
```

AST · строки 179–179

```
179 Возвращает ECommandId::QueryTaskProgress
```

<a id="sym-410320"></a>

## UE::Interchange::FQueryTaskProgressCommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 182 · prototype

```
UE_API void UE::Interchange::FQueryTaskProgressCommand::SerializeImpl(FArchive &)
```

[Разбор связанной реализации](symbols-0411.md#sym-410204)

<a id="sym-410321"></a>

## UE::Interchange::FCompletedQueryTaskProgressCommand::FCompletedQueryTaskProgressCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 191 · prototype

```
UE::Interchange::FCompletedQueryTaskProgressCommand::FCompletedQueryTaskProgressCommand()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-410322"></a>

## UE::Interchange::FCompletedQueryTaskProgressCommand::GetType

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 192 · function

```
ECommandId UE::Interchange::FCompletedQueryTaskProgressCommand::GetType() const
```

AST · строки 192–192

```
192 Возвращает ECommandId::CompletedQueryTaskProgress
```

<a id="sym-410323"></a>

## UE::Interchange::FCompletedQueryTaskProgressCommand::SerializeImpl

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeCommands.h, строка 195 · prototype

```
UE_API void UE::Interchange::FCompletedQueryTaskProgressCommand::SerializeImpl(FArchive &)
```

[Разбор связанной реализации](symbols-0411.md#sym-410206)

<a id="sym-410324"></a>

## UE::Interchange::FInterchangeDispatcher::FInterchangeDispatcher

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 23 · prototype

```
UE_API UE::Interchange::FInterchangeDispatcher::FInterchangeDispatcher(const FString & InResultFolder,int32 WorkerCount=1)
```

[Разбор связанной реализации](symbols-0411.md#sym-410207)

Комментарий исходника

```
If WorkerCount == 0, the dispatcher will determine the number of worker processes to start
based on main application's workload, threads and memory wise.
```

<a id="sym-410325"></a>

## UE::Interchange::FInterchangeDispatcher::~FInterchangeDispatcher

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 24 · function

```
UE::Interchange::FInterchangeDispatcher::~FInterchangeDispatcher()
```

Передаёт управление TerminateProcess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает TerminateProcess()
```

<a id="sym-410326"></a>

## UE::Interchange::FInterchangeDispatcher::AddTask

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 26 · prototype

```
UE_API int32 UE::Interchange::FInterchangeDispatcher::AddTask(const FString & JsonDescription)
```

[Разбор связанной реализации](symbols-0411.md#sym-410208)

<a id="sym-410327"></a>

## UE::Interchange::FInterchangeDispatcher::AddTask

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 27 · prototype

```
UE_API int32 UE::Interchange::FInterchangeDispatcher::AddTask(const FString & JsonDescription,FInterchangeDispatcherTaskCompleted TaskCompledDelegate)
```

[Разбор связанной реализации](symbols-0411.md#sym-410209)

<a id="sym-410328"></a>

## UE::Interchange::FInterchangeDispatcher::GetNextTask

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 28 · prototype

```
UE_API TOptional<FTask> UE::Interchange::FInterchangeDispatcher::GetNextTask()
```

[Разбор связанной реализации](symbols-0411.md#sym-410210)

<a id="sym-410329"></a>

## UE::Interchange::FInterchangeDispatcher::SetTaskState

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 29 · prototype

```
UE_API void UE::Interchange::FInterchangeDispatcher::SetTaskState(int32 TaskIndex,ETaskState TaskState,const FString & JsonResult,const TArray<FString> & JSonMessages)
```

[Разбор связанной реализации](symbols-0411.md#sym-410211)

<a id="sym-410330"></a>

## UE::Interchange::FInterchangeDispatcher::GetTaskState

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 30 · prototype

```
UE_API void UE::Interchange::FInterchangeDispatcher::GetTaskState(int32 TaskIndex,ETaskState & TaskState,double & TaskRunningStateStartTime)
```

[Разбор связанной реализации](symbols-0411.md#sym-410212)

<a id="sym-410331"></a>

## UE::Interchange::FInterchangeDispatcher::GetTaskState

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 31 · prototype

```
UE_API void UE::Interchange::FInterchangeDispatcher::GetTaskState(int32 TaskIndex,ETaskState & TaskState,FString & JsonResult,TArray<FString> & JSonMessages)
```

[Разбор связанной реализации](symbols-0411.md#sym-410213)

<a id="sym-410332"></a>

## UE::Interchange::FInterchangeDispatcher::StartProcess

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 33 · prototype

```
UE_API void UE::Interchange::FInterchangeDispatcher::StartProcess()
```

[Разбор связанной реализации](symbols-0411.md#sym-410214)

<a id="sym-410333"></a>

## UE::Interchange::FInterchangeDispatcher::StopProcess

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 34 · prototype

```
UE_API void UE::Interchange::FInterchangeDispatcher::StopProcess(bool bBlockUntilTerminated)
```

[Разбор связанной реализации](symbols-0411.md#sym-410215)

<a id="sym-410334"></a>

## UE::Interchange::FInterchangeDispatcher::TerminateProcess

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 35 · prototype

```
UE_API void UE::Interchange::FInterchangeDispatcher::TerminateProcess()
```

[Разбор связанной реализации](symbols-0411.md#sym-410216)

<a id="sym-410335"></a>

## UE::Interchange::FInterchangeDispatcher::WaitAllTaskToCompleteExecution

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 36 · prototype

```
UE_API void UE::Interchange::FInterchangeDispatcher::WaitAllTaskToCompleteExecution()
```

[Разбор связанной реализации](symbols-0411.md#sym-410217)

<a id="sym-410336"></a>

## UE::Interchange::FInterchangeDispatcher::IsOver

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 37 · prototype

```
UE_API bool UE::Interchange::FInterchangeDispatcher::IsOver()
```

[Разбор связанной реализации](symbols-0411.md#sym-410218)

<a id="sym-410337"></a>

## UE::Interchange::FInterchangeDispatcher::GetWorkerApplicationName

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 39 · function

```
const TCHAR * UE::Interchange::FInterchangeDispatcher::GetWorkerApplicationName()
```

Возвращает результат TEXT с аргументами "InterchangeWorker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает TEXT("InterchangeWorker")
```

<a id="sym-410338"></a>

## UE::Interchange::FInterchangeDispatcher::GetWorkerApplicationPath

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 44 · prototype

```
const FString & UE::Interchange::FInterchangeDispatcher::GetWorkerApplicationPath()
```

[Разбор связанной реализации](symbols-0411.md#sym-410223)

<a id="sym-410339"></a>

## UE::Interchange::FInterchangeDispatcher::SetInterchangeWorkerFatalError

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 46 · function

```
void UE::Interchange::FInterchangeDispatcher::SetInterchangeWorkerFatalError(FString & ErrorMessage)
```

AST · строки 46–49

```
48 Записывает в InterchangeWorkerFatalError значение MoveTemp(ErrorMessage)
```

<a id="sym-410340"></a>

## UE::Interchange::FInterchangeDispatcher::GetInterchangeWorkerFatalError

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 51 · function

```
FString UE::Interchange::FInterchangeDispatcher::GetInterchangeWorkerFatalError()
```

AST · строки 51–54

```
53 Возвращает InterchangeWorkerFatalError
```

<a id="sym-410341"></a>

## UE::Interchange::FInterchangeDispatcher::IsValid

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 56 · prototype

```
UE_API bool UE::Interchange::FInterchangeDispatcher::IsValid()
```

[Разбор связанной реализации](symbols-0411.md#sym-410219)

<a id="sym-410342"></a>

## UE::Interchange::FInterchangeDispatcher::CloseHandlers

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 59 · prototype

```
UE_API void UE::Interchange::FInterchangeDispatcher::CloseHandlers()
```

[Разбор связанной реализации](symbols-0411.md#sym-410221)

<a id="sym-410343"></a>

## UE::Interchange::FInterchangeDispatcher::SpawnHandlers

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 66 · prototype

```
void UE::Interchange::FInterchangeDispatcher::SpawnHandlers()
```

[Разбор связанной реализации](symbols-0411.md#sym-410220)

<a id="sym-410344"></a>

## UE::Interchange::FInterchangeDispatcher::EmptyQueueTasks

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcher.h, строка 67 · prototype

```
void UE::Interchange::FInterchangeDispatcher::EmptyQueueTasks()
```

[Разбор связанной реализации](symbols-0411.md#sym-410222)

<a id="sym-410345"></a>

## FInterchangeDispatcherModule::Get

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherModule.h, строка 14 · prototype

```
FInterchangeDispatcherModule & FInterchangeDispatcherModule::Get()
```

[Разбор связанной реализации](symbols-0411.md#sym-410226)

<a id="sym-410346"></a>

## FInterchangeDispatcherModule::IsAvailable

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherModule.h, строка 15 · prototype

```
bool FInterchangeDispatcherModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0411.md#sym-410227)

<a id="sym-410347"></a>

## FInterchangeDispatcherModule::StartupModule

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherModule.h, строка 18 · prototype

```
void FInterchangeDispatcherModule::StartupModule()
```

[Разбор связанной реализации](symbols-0411.md#sym-410228)

<a id="sym-410348"></a>

## UE::Interchange::operator <<

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 37 · function

```
void UE::Interchange::operator <<(FArchive & Ar,FMessageHeader & H)
```

AST · строки 37–43

```
39 Объявляет — FString Guard = Ar.IsLoading() ? TEXT("") : TEXT("guard");
40 Операция — Ar << Guard
41 Операция — Ar << H.ByteSize
42 Вызывает ensure(Guard == TEXT("guard"))
```

<a id="sym-410349"></a>

## UE::Interchange::FNetworkNode::~FNetworkNode

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 50 · prototype

```
UE_API UE::Interchange::FNetworkNode::~FNetworkNode()
```

[Разбор связанной реализации](symbols-0411.md#sym-410231)

<a id="sym-410350"></a>

## UE::Interchange::FNetworkNode::SendMessage

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 54 · prototype

```
UE_API bool UE::Interchange::FNetworkNode::SendMessage(const TArray<uint8> & Buffer,double Timeout_s)
```

[Разбор связанной реализации](symbols-0411.md#sym-410232)

Комментарий исходника

```
Send a byte buffer as an atomic message
returns true when a message is successfully sent
```

<a id="sym-410351"></a>

## UE::Interchange::FNetworkNode::ReceiveMessage

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 58 · prototype

```
UE_API bool UE::Interchange::FNetworkNode::ReceiveMessage(TArray<uint8> & OutBuffer,double Timeout_s)
```

[Разбор связанной реализации](symbols-0411.md#sym-410234)

Комментарий исходника

```
Receive a byte buffer as an atomic message
returns true when a message is fetched. In that case, OutBuffer contains the message.
```

<a id="sym-410352"></a>

## UE::Interchange::FNetworkNode::IsValid

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 60 · function

```
bool UE::Interchange::FNetworkNode::IsValid() const
```

AST · строки 60–60

```
60 Возвращает !bReadError && !bWriteError
```

<a id="sym-410353"></a>

## UE::Interchange::FNetworkNode::CreateInternalSocket

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 68 · prototype

```
UE_API FSocket * UE::Interchange::FNetworkNode::CreateInternalSocket(const FString & Description)
```

[Разбор связанной реализации](symbols-0411.md#sym-410236)

<a id="sym-410354"></a>

## UE::Interchange::FNetworkNode::CloseSocket

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 69 · prototype

```
UE_API void UE::Interchange::FNetworkNode::CloseSocket(FSocket * & Socket)
```

[Разбор связанной реализации](symbols-0411.md#sym-410237)

<a id="sym-410355"></a>

## UE::Interchange::FNetworkNode::IsConnected

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 70 · prototype

```
UE_API bool UE::Interchange::FNetworkNode::IsConnected()
```

[Разбор связанной реализации](symbols-0411.md#sym-410238)

<a id="sym-410356"></a>

## UE::Interchange::FNetworkServerNode::FNetworkServerNode

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 90 · prototype

```
UE_API UE::Interchange::FNetworkServerNode::FNetworkServerNode()
```

[Разбор связанной реализации](symbols-0411.md#sym-410239)

<a id="sym-410357"></a>

## UE::Interchange::FNetworkServerNode::~FNetworkServerNode

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 91 · prototype

```
UE_API UE::Interchange::FNetworkServerNode::~FNetworkServerNode()
```

[Разбор связанной реализации](symbols-0411.md#sym-410240)

<a id="sym-410358"></a>

## UE::Interchange::FNetworkServerNode::GetListeningPort

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 92 · prototype

```
UE_API int32 UE::Interchange::FNetworkServerNode::GetListeningPort()
```

[Разбор связанной реализации](symbols-0411.md#sym-410241)

<a id="sym-410359"></a>

## UE::Interchange::FNetworkServerNode::Accept

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 93 · prototype

```
UE_API bool UE::Interchange::FNetworkServerNode::Accept(const FString & Description,double Timeout_s)
```

[Разбор связанной реализации](symbols-0411.md#sym-410242)

<a id="sym-410360"></a>

## UE::Interchange::FNetworkClientNode::Connect

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 105 · prototype

```
UE_API bool UE::Interchange::FNetworkClientNode::Connect(const FString & Description,int32 ServerPort,double Timeout_s)
```

[Разбор связанной реализации](symbols-0411.md#sym-410243)

<a id="sym-410361"></a>

## UE::Interchange::FCommandQueue::SetNetworkInterface

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 113 · prototype

```
UE_API void UE::Interchange::FCommandQueue::SetNetworkInterface(FNetworkNode * InNetworkInterface)
```

[Разбор связанной реализации](symbols-0411.md#sym-410244)

<a id="sym-410362"></a>

## UE::Interchange::FCommandQueue::GetNextCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 115 · prototype

```
UE_API TSharedPtr<ICommand> UE::Interchange::FCommandQueue::GetNextCommand(double Timeout_s)
```

[Разбор связанной реализации](symbols-0411.md#sym-410245)

<a id="sym-410363"></a>

## UE::Interchange::FCommandQueue::SendCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 116 · prototype

```
UE_API bool UE::Interchange::FCommandQueue::SendCommand(ICommand & Commmand,double Timeout_s)
```

[Разбор связанной реализации](symbols-0411.md#sym-410246)

<a id="sym-410364"></a>

## UE::Interchange::FCommandQueue::IsValid

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 118 · function

```
bool UE::Interchange::FCommandQueue::IsValid()
```

AST · строки 118–118

```
118 Возвращает NetworkInterface ? NetworkInterface->IsValid() : true
```

<a id="sym-410365"></a>

## UE::Interchange::FCommandQueue::Disconnect

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 120 · prototype

```
UE_API void UE::Interchange::FCommandQueue::Disconnect(double Timeout_s)
```

[Разбор связанной реализации](symbols-0411.md#sym-410247)

<a id="sym-410366"></a>

## UE::Interchange::FCommandQueue::Poll

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherNetworking.h, строка 123 · prototype

```
UE_API bool UE::Interchange::FCommandQueue::Poll(double Timeout_s)
```

[Разбор связанной реализации](symbols-0411.md#sym-410248)

<a id="sym-410367"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FInterchangeDispatcherTaskCompleted,int32 TaskIndex)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FInterchangeDispatcherTaskCompleted,int32 TaskIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-410368"></a>

## UE::Interchange::FTask::FTask

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 35 · prototype

```
UE::Interchange::FTask::FTask()
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-410369"></a>

## UE::Interchange::FTask::FTask

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 37 · function

```
UE::Interchange::FTask::FTask(const FString & InJsonDescription)
```

AST · строки 37–41

```
39 Записывает в JsonDescription значение InJsonDescription
40 Записывает в State значение ETaskState::UnTreated
```

<a id="sym-410370"></a>

## UE::Interchange::IJsonCmdBase::~IJsonCmdBase

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 58 · prototype

```
UE::Interchange::IJsonCmdBase::~IJsonCmdBase()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-410371"></a>

## UE::Interchange::IJsonCmdBase::GetAction

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 60 · prototype

```
FString UE::Interchange::IJsonCmdBase::GetAction() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-410372"></a>

## UE::Interchange::IJsonCmdBase::GetTranslatorID

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 61 · prototype

```
FString UE::Interchange::IJsonCmdBase::GetTranslatorID() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-410373"></a>

## UE::Interchange::IJsonCmdBase::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 62 · prototype

```
FString UE::Interchange::IJsonCmdBase::ToJson() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-410374"></a>

## UE::Interchange::IJsonCmdBase::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 67 · prototype

```
bool UE::Interchange::IJsonCmdBase::FromJson(const FString & JsonString)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-410375"></a>

## UE::Interchange::IJsonCmdBase::GetCommandIDJsonKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 69 · function

```
FString UE::Interchange::IJsonCmdBase::GetCommandIDJsonKey()
```

AST · строки 69–73

```
71 Объявляет — static const FString Key = TEXT("CmdID");
72 Возвращает Key
```

<a id="sym-410376"></a>

## UE::Interchange::IJsonCmdBase::GetTranslatorIDJsonKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 74 · function

```
FString UE::Interchange::IJsonCmdBase::GetTranslatorIDJsonKey()
```

AST · строки 74–78

```
76 Объявляет — static const FString Key = TEXT("TranslatorID");
77 Возвращает Key
```

<a id="sym-410377"></a>

## UE::Interchange::IJsonCmdBase::GetCommandDataJsonKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 79 · function

```
FString UE::Interchange::IJsonCmdBase::GetCommandDataJsonKey()
```

AST · строки 79–83

```
81 Объявляет — static const FString Key = TEXT("CmdData");
82 Возвращает Key
```

<a id="sym-410378"></a>

## UE::Interchange::FJsonLoadSourceCmd::FJsonLoadSourceCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 93 · function

```
UE::Interchange::FJsonLoadSourceCmd::FJsonLoadSourceCmd()
```

Выполняет присваивание bIsDataInitialize из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в bIsDataInitialize значение false
```

<a id="sym-410379"></a>

## UE::Interchange::FJsonLoadSourceCmd::~FJsonLoadSourceCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 98 · prototype

```
UE::Interchange::FJsonLoadSourceCmd::~FJsonLoadSourceCmd()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-410380"></a>

## UE::Interchange::FJsonLoadSourceCmd::FJsonLoadSourceCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 100 · function

```
UE::Interchange::FJsonLoadSourceCmd::FJsonLoadSourceCmd(const FString & InTranslatorID,const FString & InSourceFilename)
```

AST · строки 100–106

```
102 Инициализирует — : TranslatorID(InTranslatorID) , SourceFilename(InSourceFilename)
105 Записывает в bIsDataInitialize значение true
```

<a id="sym-410381"></a>

## UE::Interchange::FJsonLoadSourceCmd::GetAction

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 108 · function

```
FString UE::Interchange::FJsonLoadSourceCmd::GetAction() const
```

AST · строки 108–112

```
110 Объявляет — static const FString LoadString = TEXT("LoadSource");
111 Возвращает LoadString
```

<a id="sym-410382"></a>

## UE::Interchange::FJsonLoadSourceCmd::GetTranslatorID

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 114 · function

```
FString UE::Interchange::FJsonLoadSourceCmd::GetTranslatorID() const
```

AST · строки 114–119

```
117 Вызывает ensure(bIsDataInitialize)
118 Возвращает TranslatorID
```

<a id="sym-410383"></a>

## UE::Interchange::FJsonLoadSourceCmd::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 121 · prototype

```
FString UE::Interchange::FJsonLoadSourceCmd::ToJson() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410250)

<a id="sym-410384"></a>

## UE::Interchange::FJsonLoadSourceCmd::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 122 · prototype

```
bool UE::Interchange::FJsonLoadSourceCmd::FromJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0411.md#sym-410251)

<a id="sym-410385"></a>

## UE::Interchange::FJsonLoadSourceCmd::GetActionDataObject

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 124 · prototype

```
TSharedPtr<FJsonObject> UE::Interchange::FJsonLoadSourceCmd::GetActionDataObject() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410249)

<a id="sym-410386"></a>

## UE::Interchange::FJsonLoadSourceCmd::IsActionDataObjectValid

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 125 · function

```
bool UE::Interchange::FJsonLoadSourceCmd::IsActionDataObjectValid(const FJsonObject & ActionDataObject)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–128

```
127 Возвращает true
```

<a id="sym-410387"></a>

## UE::Interchange::FJsonLoadSourceCmd::GetSourceFilename

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 130 · function

```
FString UE::Interchange::FJsonLoadSourceCmd::GetSourceFilename() const
```

AST · строки 130–135

```
133 Вызывает ensure(bIsDataInitialize)
134 Возвращает SourceFilename
```

<a id="sym-410388"></a>

## UE::Interchange::FJsonLoadSourceCmd::GetSourceFilenameJsonKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 137 · function

```
FString UE::Interchange::FJsonLoadSourceCmd::GetSourceFilenameJsonKey()
```

AST · строки 137–141

```
139 Объявляет — static const FString Key = TEXT("SourceFile");
140 Возвращает Key
```

<a id="sym-410389"></a>

## UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::GetResultFilename

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 149 · function

```
FString UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::GetResultFilename() const
```

AST · строки 149–152

```
151 Возвращает ResultFilename
```

<a id="sym-410390"></a>

## UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::SetResultFilename

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 153 · function

```
void UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::SetResultFilename(const FString & InResultFilename)
```

Выполняет присваивание ResultFilename из InResultFilename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в ResultFilename значение InResultFilename
```

<a id="sym-410391"></a>

## UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 157 · prototype

```
FString UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::ToJson() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410252)

<a id="sym-410392"></a>

## UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 158 · prototype

```
bool UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::FromJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0411.md#sym-410253)

<a id="sym-410393"></a>

## UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::GetResultFilenameJsonKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 160 · function

```
FString UE::Interchange::FJsonLoadSourceCmd::JsonResultParser::GetResultFilenameJsonKey()
```

AST · строки 160–164

```
162 Объявляет — const FString Key = TEXT("ResultFile");
163 Возвращает Key
```

<a id="sym-410394"></a>

## UE::Interchange::FJsonFetchPayloadCmd::FJsonFetchPayloadCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 177 · function

```
UE::Interchange::FJsonFetchPayloadCmd::FJsonFetchPayloadCmd()
```

Выполняет присваивание bIsDataInitialize из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–180

```
179 Записывает в bIsDataInitialize значение false
```

<a id="sym-410395"></a>

## UE::Interchange::FJsonFetchPayloadCmd::FJsonFetchPayloadCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 182 · function

```
UE::Interchange::FJsonFetchPayloadCmd::FJsonFetchPayloadCmd(const FString & InTranslatorID,const FString & InPayloadKey)
```

AST · строки 182–188

```
183 Инициализирует — : TranslatorID(InTranslatorID) , PayloadKey(InPayloadKey)
187 Записывает в bIsDataInitialize значение true
```

<a id="sym-410396"></a>

## UE::Interchange::FJsonFetchPayloadCmd::GetAction

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 190 · function

```
FString UE::Interchange::FJsonFetchPayloadCmd::GetAction() const
```

AST · строки 190–194

```
192 Объявляет — static const FString LoadString = TEXT("Payload");
193 Возвращает LoadString
```

<a id="sym-410397"></a>

## UE::Interchange::FJsonFetchPayloadCmd::GetTranslatorID

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 196 · function

```
FString UE::Interchange::FJsonFetchPayloadCmd::GetTranslatorID() const
```

AST · строки 196–201

```
199 Вызывает ensure(bIsDataInitialize)
200 Возвращает TranslatorID
```

<a id="sym-410398"></a>

## UE::Interchange::FJsonFetchPayloadCmd::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 203 · prototype

```
FString UE::Interchange::FJsonFetchPayloadCmd::ToJson() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410254)

<a id="sym-410399"></a>

## UE::Interchange::FJsonFetchPayloadCmd::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 204 · prototype

```
bool UE::Interchange::FJsonFetchPayloadCmd::FromJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0411.md#sym-410255)

<a id="sym-410400"></a>

## UE::Interchange::FJsonFetchPayloadCmd::GetPayloadKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 206 · function

```
FString UE::Interchange::FJsonFetchPayloadCmd::GetPayloadKey() const
```

AST · строки 206–211

```
209 Вызывает ensure(bIsDataInitialize)
210 Возвращает PayloadKey
```

<a id="sym-410401"></a>

## UE::Interchange::FJsonFetchPayloadCmd::GetPayloadKeyJsonKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 213 · function

```
FString UE::Interchange::FJsonFetchPayloadCmd::GetPayloadKeyJsonKey()
```

AST · строки 213–217

```
215 Объявляет — static const FString Key = TEXT("PayloadKey");
216 Возвращает Key
```

<a id="sym-410402"></a>

## UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::GetResultFilename

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 225 · function

```
FString UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::GetResultFilename() const
```

AST · строки 225–228

```
227 Возвращает ResultFilename
```

<a id="sym-410403"></a>

## UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::SetResultFilename

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 229 · function

```
void UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::SetResultFilename(const FString & InResultFilename)
```

Выполняет присваивание ResultFilename из InResultFilename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в ResultFilename значение InResultFilename
```

<a id="sym-410404"></a>

## UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 233 · prototype

```
FString UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::ToJson() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410256)

<a id="sym-410405"></a>

## UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 234 · prototype

```
bool UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::FromJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0411.md#sym-410257)

<a id="sym-410406"></a>

## UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::GetResultFilenameJsonKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 236 · function

```
FString UE::Interchange::FJsonFetchPayloadCmd::JsonResultParser::GetResultFilenameJsonKey()
```

AST · строки 236–240

```
238 Объявляет — const FString Key = TEXT("ResultFile");
239 Возвращает Key
```

<a id="sym-410407"></a>

## UE::Interchange::FJsonFetchMeshPayloadCmd::FJsonFetchMeshPayloadCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 254 · function

```
UE::Interchange::FJsonFetchMeshPayloadCmd::FJsonFetchMeshPayloadCmd()
```

Передаёт управление check с аргументами !bIsDataInitialize. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает check(!bIsDataInitialize)
```

<a id="sym-410408"></a>

## UE::Interchange::FJsonFetchMeshPayloadCmd::FJsonFetchMeshPayloadCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 259 · function

```
UE::Interchange::FJsonFetchMeshPayloadCmd::FJsonFetchMeshPayloadCmd(const FString & InTranslatorID,const FString & InPayloadKey,const FTransform & InMeshGlobalTransform)
```

AST · строки 259–264

```
262 Инициализирует — : FJsonFetchPayloadCmd(InTranslatorID, InPayloadKey) , MeshGlobalTransform(InMeshGlobalTransform)
264 Пустое тело функции.
```

<a id="sym-410409"></a>

## UE::Interchange::FJsonFetchMeshPayloadCmd::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 266 · prototype

```
FString UE::Interchange::FJsonFetchMeshPayloadCmd::ToJson() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410258)

<a id="sym-410410"></a>

## UE::Interchange::FJsonFetchMeshPayloadCmd::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 267 · prototype

```
bool UE::Interchange::FJsonFetchMeshPayloadCmd::FromJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0411.md#sym-410259)

<a id="sym-410411"></a>

## UE::Interchange::FJsonFetchMeshPayloadCmd::GetMeshGlobalTransform

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 269 · function

```
FTransform UE::Interchange::FJsonFetchMeshPayloadCmd::GetMeshGlobalTransform() const
```

AST · строки 269–273

```
271 Вызывает ensure(bIsDataInitialize)
272 Возвращает MeshGlobalTransform
```

<a id="sym-410412"></a>

## UE::Interchange::FJsonFetchMeshPayloadCmd::GetMeshGlobalTransformJsonKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 275 · function

```
FString UE::Interchange::FJsonFetchMeshPayloadCmd::GetMeshGlobalTransformJsonKey()
```

AST · строки 275–279

```
277 Объявляет — static const FString Key = TEXT("GlobalMeshTransform");
278 Возвращает Key
```

<a id="sym-410413"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::FJsonFetchAnimationQueriesCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 287 · function

```
UE::Interchange::FJsonFetchAnimationQueriesCmd::FJsonFetchAnimationQueriesCmd()
```

Передаёт управление check с аргументами !bIsDataInitialize. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает check(!bIsDataInitialize)
```

<a id="sym-410414"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::FJsonFetchAnimationQueriesCmd

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 292 · function

```
UE::Interchange::FJsonFetchAnimationQueriesCmd::FJsonFetchAnimationQueriesCmd(const FString & InTranslatorID,const FString & InQueriesJsonString)
```

AST · строки 292–296

```
293 Инициализирует — : FJsonFetchPayloadCmd(InTranslatorID, TEXT("AnimationQueries")) , QueriesJsonString(InQueriesJsonString)
295 Пустое тело функции.
```

<a id="sym-410415"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 298 · prototype

```
FString UE::Interchange::FJsonFetchAnimationQueriesCmd::ToJson() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410260)

<a id="sym-410416"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 299 · prototype

```
bool UE::Interchange::FJsonFetchAnimationQueriesCmd::FromJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0411.md#sym-410261)

<a id="sym-410417"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::GetQueriesJsonStringKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 301 · function

```
FString UE::Interchange::FJsonFetchAnimationQueriesCmd::GetQueriesJsonStringKey()
```

AST · строки 301–305

```
303 Объявляет — static const FString Key = TEXT("QueriesJsonString");
304 Возвращает Key
```

<a id="sym-410418"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::GetQueriesJsonString

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 307 · function

```
FString UE::Interchange::FJsonFetchAnimationQueriesCmd::GetQueriesJsonString() const
```

AST · строки 307–310

```
309 Возвращает QueriesJsonString
```

<a id="sym-410419"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::GetResultFilename

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 318 · function

```
TMap<FString,FString> UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::GetResultFilename() const
```

AST · строки 318–321

```
320 Возвращает HashToFilenames
```

<a id="sym-410420"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::SetHashToFilenames

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 322 · function

```
void UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::SetHashToFilenames(const TMap<FString,FString> & InHashToFilenames)
```

Выполняет присваивание HashToFilenames из InHashToFilenames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 322–325

```
324 Записывает в HashToFilenames значение InHashToFilenames
```

<a id="sym-410421"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::ToJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 327 · prototype

```
FString UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::ToJson() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410262)

<a id="sym-410422"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::FromJson

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 328 · prototype

```
bool UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::FromJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0411.md#sym-410263)

<a id="sym-410423"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::GetHashToFilenamesKey

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 330 · function

```
FString UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::GetHashToFilenamesKey()
```

AST · строки 330–334

```
332 Объявляет — const FString Key = TEXT("HashToFilenames");
333 Возвращает Key
```

<a id="sym-410424"></a>

## UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::GetHashToFilenames

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeDispatcherTask.h, строка 336 · function

```
const TMap<FString,FString> & UE::Interchange::FJsonFetchAnimationQueriesCmd::JsonAnimationQueriesResultParser::GetHashToFilenames() const
```

Границы Ctags · строки 336–339

```
338 Возвращает HashToFilenames
```

<a id="sym-410425"></a>

## UE::Interchange::ENUM_CLASS_FLAGS

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 34 · prototype

```
UE::Interchange::ENUM_CLASS_FLAGS(EWorkerState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-410426"></a>

## UE::Interchange::FInterchangeWorkerHandler::FInterchangeWorkerHandler

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 52 · prototype

```
UE_API UE::Interchange::FInterchangeWorkerHandler::FInterchangeWorkerHandler(FInterchangeDispatcher & InDispatcher,FString & InResultFolder)
```

[Разбор связанной реализации](symbols-0411.md#sym-410264)

<a id="sym-410427"></a>

## UE::Interchange::FInterchangeWorkerHandler::~FInterchangeWorkerHandler

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 53 · prototype

```
UE_API UE::Interchange::FInterchangeWorkerHandler::~FInterchangeWorkerHandler()
```

[Разбор связанной реализации](symbols-0411.md#sym-410266)

<a id="sym-410428"></a>

## UE::Interchange::FInterchangeWorkerHandler::Run

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 55 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::Run()
```

[Разбор связанной реализации](symbols-0411.md#sym-410269)

<a id="sym-410429"></a>

## UE::Interchange::FInterchangeWorkerHandler::IsAlive

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 56 · prototype

```
UE_API bool UE::Interchange::FInterchangeWorkerHandler::IsAlive() const
```

[Разбор связанной реализации](symbols-0411.md#sym-410276)

<a id="sym-410430"></a>

## UE::Interchange::FInterchangeWorkerHandler::Stop

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 57 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::Stop()
```

[Разбор связанной реализации](symbols-0411.md#sym-410274)

<a id="sym-410431"></a>

## UE::Interchange::FInterchangeWorkerHandler::StopBlocking

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 58 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::StopBlocking()
```

[Разбор связанной реализации](symbols-0411.md#sym-410275)

<a id="sym-410432"></a>

## UE::Interchange::FInterchangeWorkerHandler::IsPingCommandReceived

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 60 · function

```
bool UE::Interchange::FInterchangeWorkerHandler::IsPingCommandReceived()
```

AST · строки 60–60

```
60 Возвращает bPingCommandReceived
```

<a id="sym-410433"></a>

## UE::Interchange::FInterchangeWorkerHandler::ProcessCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 64 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::ProcessCommand(ICommand & Command)
```

[Разбор связанной реализации](symbols-0411.md#sym-410277)

<a id="sym-410434"></a>

## UE::Interchange::FInterchangeWorkerHandler::RunInternal

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 66 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::RunInternal()
```

[Разбор связанной реализации](symbols-0411.md#sym-410271)

<a id="sym-410435"></a>

## UE::Interchange::FInterchangeWorkerHandler::StartWorkerProcess

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 67 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::StartWorkerProcess()
```

[Разбор связанной реализации](symbols-0411.md#sym-410267)

<a id="sym-410436"></a>

## UE::Interchange::FInterchangeWorkerHandler::ValidateConnection

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 68 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::ValidateConnection()
```

[Разбор связанной реализации](symbols-0411.md#sym-410268)

<a id="sym-410437"></a>

## UE::Interchange::FInterchangeWorkerHandler::ProcessCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 70 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::ProcessCommand(FPingCommand & PingCommand)
```

[Разбор связанной реализации](symbols-0411.md#sym-410278)

<a id="sym-410438"></a>

## UE::Interchange::FInterchangeWorkerHandler::ProcessCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 71 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::ProcessCommand(FErrorCommand & ErrorCommand)
```

[Разбор связанной реализации](symbols-0411.md#sym-410279)

<a id="sym-410439"></a>

## UE::Interchange::FInterchangeWorkerHandler::ProcessCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 72 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::ProcessCommand(FCompletedTaskCommand & RunTaskCommand)
```

[Разбор связанной реализации](symbols-0411.md#sym-410280)

<a id="sym-410440"></a>

## UE::Interchange::FInterchangeWorkerHandler::ProcessCommand

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 73 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::ProcessCommand(FCompletedQueryTaskProgressCommand & CompletedQueryTaskProgressCommand)
```

[Разбор связанной реализации](symbols-0411.md#sym-410281)

<a id="sym-410441"></a>

## UE::Interchange::FInterchangeWorkerHandler::EWorkerErrorStateAsString

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 74 · prototype

```
UE_API const TCHAR * UE::Interchange::FInterchangeWorkerHandler::EWorkerErrorStateAsString(EWorkerErrorState e)
```

[Разбор связанной реализации](symbols-0411.md#sym-410282)

<a id="sym-410442"></a>

## UE::Interchange::FInterchangeWorkerHandler::KillAllCurrentTasks

Plugins/Interchange/Runtime/Source/Dispatcher/Public/InterchangeWorkerHandler.h, строка 76 · prototype

```
UE_API void UE::Interchange::FInterchangeWorkerHandler::KillAllCurrentTasks()
```

[Разбор связанной реализации](symbols-0411.md#sym-410270)

<a id="sym-410443"></a>

## FInterchangeExportModule::StartupModule

Plugins/Interchange/Runtime/Source/Export/Private/InterchangeExportModule.cpp, строка 16 · prototype

```
void FInterchangeExportModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-410444"></a>

## FInterchangeExportModule::ShutdownModule

Plugins/Interchange/Runtime/Source/Export/Private/InterchangeExportModule.cpp, строка 17 · prototype

```
void FInterchangeExportModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0411.md#sym-410447)

<a id="sym-410445"></a>

## IMPLEMENT_MODULE

Plugins/Interchange/Runtime/Source/Export/Private/InterchangeExportModule.cpp, строка 20 · function

```
IMPLEMENT_MODULE(FInterchangeExportModule,InterchangeExport)
```

Границы Ctags · строки 20–41

```
26 Объявляет — auto RegisterItems = []() { UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager(); //Register the Writers InterchangeManager.RegisterWriter(UInterchangeTextureWriter::StaticClass()); };
33 Если (GEngine)
35   Вызывает RegisterItems()
37 Иначе
39   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterItems)
```

<a id="sym-410446"></a>

## IMPLEMENT_MODULE::__anon53f6549c0102

Plugins/Interchange/Runtime/Source/Export/Private/InterchangeExportModule.cpp, строка 27 · function

```
IMPLEMENT_MODULE::__anon53f6549c0102()
```

Лямбда AST · строки 27–31

```
26 Захват лямбды — []
28 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
30 Вызывает InterchangeManager.RegisterWriter(UInterchangeTextureWriter::StaticClass())
```

<a id="sym-410447"></a>

## FInterchangeExportModule::ShutdownModule

Plugins/Interchange/Runtime/Source/Export/Private/InterchangeExportModule.cpp, строка 44 · function

```
void FInterchangeExportModule::ShutdownModule()
```

AST · строки 44–47

```
45 Пустое тело функции.
```

<a id="sym-410448"></a>

## UInterchangeTextureWriter::Export

Plugins/Interchange/Runtime/Source/Export/Private/InterchangeTextureWriter.cpp, строка 8 · function

```
bool UInterchangeTextureWriter::Export(UInterchangeBaseNodeContainer * BaseNodeContainer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8–11

```
10 Возвращает false
```

<a id="sym-410449"></a>

## IInterchangeExportModule::Get

Plugins/Interchange/Runtime/Source/Export/Public/InterchangeExportModule.h, строка 24 · function

```
IInterchangeExportModule & IInterchangeExportModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IInterchangeExportModule >( "InterchangeExport" )
```

<a id="sym-410450"></a>

## IInterchangeExportModule::IsAvailable

Plugins/Interchange/Runtime/Source/Export/Public/InterchangeExportModule.h, строка 34 · function

```
bool IInterchangeExportModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "InterchangeExport" )
```

<a id="sym-410451"></a>

## UInterchangeTextureWriter::Export

Plugins/Interchange/Runtime/Source/Export/Public/InterchangeTextureWriter.h, строка 26 · prototype

```
UE_API bool UInterchangeTextureWriter::Export(UInterchangeBaseNodeContainer * BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0411.md#sym-410448)

Комментарий исходника

```
Export all nodes of type FTextureNode hold by the BaseNodeContainer
@param BaseNodeContainer - Contain nodes describing what to export
@return true if the writer can export the nodes, false otherwise.
```

<a id="sym-410452"></a>

## UInterchangeActorFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 14 · function

```
UClass * UInterchangeActorFactoryNode::GetObjectClass() const
```

AST · строки 14–31

```
16 Ветка препроцессора — #if WITH_ENGINE
17   Объявляет — FString ActorClassName;
18   Если (GetCustomActorClassName(ActorClassName))
20     Объявляет — UClass* ActorClass = FindObject<UClass>(nullptr, *ActorClassName);
21     Если (ActorClass->IsChildOf<AActor>())
23       Возвращает ActorClass
27   Возвращает AActor::StaticClass()
28   Ветка препроцессора — #else
29     Возвращает nullptr
```

<a id="sym-410453"></a>

## UInterchangeActorFactoryNode::GetCustomGlobalTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 33 · function

```
bool UInterchangeActorFactoryNode::GetCustomGlobalTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GlobalTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GlobalTransform, FTransform)
```

<a id="sym-410454"></a>

## UInterchangeActorFactoryNode::SetCustomGlobalTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 38 · function

```
bool UInterchangeActorFactoryNode::SetCustomGlobalTransform(const FTransform & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE_WITH_CUSTOM_CLASS с аргументами UInterchangeActorFactoryNode, GlobalTransform, FTransform, USceneComponent. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE_WITH_CUSTOM_CLASS(UInterchangeActorFactoryNode, GlobalTransform, FTransform, USceneComponent)
```

<a id="sym-410455"></a>

## UInterchangeActorFactoryNode::GetCustomLocalTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 43 · function

```
bool UInterchangeActorFactoryNode::GetCustomLocalTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами LocalTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(LocalTransform, FTransform)
```

<a id="sym-410456"></a>

## UInterchangeActorFactoryNode::SetCustomLocalTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 48 · function

```
bool UInterchangeActorFactoryNode::SetCustomLocalTransform(const FTransform & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE_WITH_CUSTOM_CLASS с аргументами UInterchangeActorFactoryNode, LocalTransform, FTransform, USceneComponent. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE_WITH_CUSTOM_CLASS(UInterchangeActorFactoryNode, LocalTransform, FTransform, USceneComponent)
```

<a id="sym-410457"></a>

## UInterchangeActorFactoryNode::GetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 53 · function

```
bool UInterchangeActorFactoryNode::GetCustomComponentVisibility(bool & AttributeValue) const
```

AST с фрагментами · строки 53–56

```
55 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ComponentVisibility, bool)
55 Операция — ;
```

<a id="sym-410458"></a>

## UInterchangeActorFactoryNode::SetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 58 · function

```
bool UInterchangeActorFactoryNode::SetCustomComponentVisibility(bool AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 58–61

```
60 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE_WITH_CUSTOM_CLASS(UInterchangeActorFactoryNode, ComponentVisibility, bool, USceneComponent)
60 Операция — ;
```

<a id="sym-410459"></a>

## UInterchangeActorFactoryNode::GetCustomActorVisibility

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 63 · function

```
bool UInterchangeActorFactoryNode::GetCustomActorVisibility(bool & AttributeValue) const
```

AST с фрагментами · строки 63–66

```
65 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ActorVisibility, bool)
65 Операция — ;
```

<a id="sym-410460"></a>

## UInterchangeActorFactoryNode::SetCustomActorVisibility

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 68 · function

```
bool UInterchangeActorFactoryNode::SetCustomActorVisibility(bool AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 68–71

```
70 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE_WITH_CUSTOM_CLASS(UInterchangeActorFactoryNode, ActorVisibility, bool, USceneComponent)
70 Операция — ;
```

<a id="sym-410461"></a>

## UInterchangeActorFactoryNode::GetCustomActorClassName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 73 · function

```
bool UInterchangeActorFactoryNode::GetCustomActorClassName(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ActorClassName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ActorClassName, FString)
```

<a id="sym-410462"></a>

## UInterchangeActorFactoryNode::SetCustomActorClassName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 78 · function

```
bool UInterchangeActorFactoryNode::SetCustomActorClassName(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ActorClassName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ActorClassName, FString)
```

<a id="sym-410463"></a>

## UInterchangeActorFactoryNode::GetCustomMobility

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 83 · function

```
bool UInterchangeActorFactoryNode::GetCustomMobility(uint8 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Mobility, uint8. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Mobility, uint8)
```

<a id="sym-410464"></a>

## UInterchangeActorFactoryNode::SetCustomMobility

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 88 · function

```
bool UInterchangeActorFactoryNode::SetCustomMobility(const uint8 & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами Mobility, uint8. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Mobility, uint8)
```

<a id="sym-410465"></a>

## UInterchangeActorFactoryNode::ApplyCustomGlobalTransformToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 93 · function

```
bool UInterchangeActorFactoryNode::ApplyCustomGlobalTransformToAsset(UObject * Asset) const
```

AST · строки 93–106

```
95 Объявляет — FTransform GlobalTransform;
96 Если (GetCustomGlobalTransform(GlobalTransform))
98   Если (USceneComponent* Component = Cast<USceneComponent>(Asset))
100     Вызывает Component->SetWorldTransform(GlobalTransform)
101     Возвращает true
105 Возвращает false
```

<a id="sym-410466"></a>

## UInterchangeActorFactoryNode::FillCustomGlobalTransformFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 108 · function

```
bool UInterchangeActorFactoryNode::FillCustomGlobalTransformFromAsset(UObject * Asset)
```

AST · строки 108–117

```
110 Если (const USceneComponent* Component = Cast<USceneComponent>(Asset))
112   Объявляет — FTransform GlobalTransform = Component->GetComponentToWorld();
113   Возвращает SetCustomGlobalTransform(GlobalTransform, false)
116 Возвращает false
```

<a id="sym-410467"></a>

## UInterchangeActorFactoryNode::ApplyCustomLocalTransformToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 119 · function

```
bool UInterchangeActorFactoryNode::ApplyCustomLocalTransformToAsset(UObject * Asset) const
```

AST · строки 119–132

```
121 Объявляет — FTransform LocalTransform;
122 Если (GetCustomLocalTransform(LocalTransform))
124   Если (USceneComponent* Component = Cast<USceneComponent>(Asset))
126     Вызывает Component->SetRelativeTransform(LocalTransform)
127     Возвращает true
131 Возвращает false
```

<a id="sym-410468"></a>

## UInterchangeActorFactoryNode::FillCustomLocalTransformFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 134 · function

```
bool UInterchangeActorFactoryNode::FillCustomLocalTransformFromAsset(UObject * Asset)
```

AST · строки 134–143

```
136 Если (const USceneComponent* Component = Cast<USceneComponent>(Asset))
138   Объявляет — FTransform LocalTransform = Component->GetRelativeTransform();
139   Возвращает this->SetCustomLocalTransform(LocalTransform, false)
142 Возвращает false
```

<a id="sym-410469"></a>

## UInterchangeActorFactoryNode::ApplyCustomComponentVisibilityToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 145 · function

```
bool UInterchangeActorFactoryNode::ApplyCustomComponentVisibilityToAsset(UObject * Asset) const
```

AST · строки 145–158

```
147 Объявляет — bool bVisible = true;
148 Если (GetCustomComponentVisibility(bVisible))
150   Если (USceneComponent* Component = Cast<USceneComponent>(Asset))
152     Вызывает Component->SetVisibility(bVisible)
153     Возвращает true
157 Возвращает false
```

<a id="sym-410470"></a>

## UInterchangeActorFactoryNode::FillCustomComponentVisibilityFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 160 · function

```
bool UInterchangeActorFactoryNode::FillCustomComponentVisibilityFromAsset(UObject * Asset)
```

AST · строки 160–170

```
162 Если (const USceneComponent* Component = Cast<USceneComponent>(Asset))
164   Объявляет — const bool bVisible = Component->GetVisibleFlag();
165   Объявляет — const bool bAddApplyDelegate = false;
166   Возвращает SetCustomComponentVisibility(bVisible, bAddApplyDelegate)
169 Возвращает false
```

<a id="sym-410471"></a>

## UInterchangeActorFactoryNode::ApplyCustomActorVisibilityToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 172 · function

```
bool UInterchangeActorFactoryNode::ApplyCustomActorVisibilityToAsset(UObject * Asset) const
```

AST · строки 172–195

```
174 Объявляет — bool bVisible = true;
175 Если (GetCustomActorVisibility(bVisible))
177   Объявляет — AActor* Actor = nullptr;
178   Если (USceneComponent* Component = Cast<USceneComponent>(Asset))
180     Записывает в Actor значение Component->GetOwner()
182   Иначе
184     Записывает в Actor значение Cast<AActor>(Asset)
187   Если (Actor)
189     Вызывает Actor->SetActorHiddenInGame(!bVisible)
190     Возвращает true
194 Возвращает false
```

<a id="sym-410472"></a>

## UInterchangeActorFactoryNode::FillCustomActorVisibilityFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 197 · function

```
bool UInterchangeActorFactoryNode::FillCustomActorVisibilityFromAsset(UObject * Asset)
```

AST · строки 197–222

```
199 Объявляет — AActor* Actor = nullptr;
200 Если (USceneComponent* Component = Cast<USceneComponent>(Asset))
202   Записывает в Actor значение Component->GetOwner()
204 Иначе
206   Записывает в Actor значение Cast<AActor>(Asset)
209 Если (Actor)
211   Ветка препроцессора — #if WITH_EDITOR
212     Объявляет — const bool bVisible = !Actor->IsHiddenEd() && !Actor->IsHidden();
213     Ветка препроцессора — #else
214       Объявляет — const bool bVisible = !Actor->IsHidden();
217   Объявляет — const bool bAddApplyDelegate = false;
218   Возвращает SetCustomActorVisibility(bVisible, bAddApplyDelegate)
221 Возвращает false
```

<a id="sym-410473"></a>

## UInterchangeActorFactoryNode::CopyWithObject

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 224 · function

```
void UInterchangeActorFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 224–235

```
226 Вызывает Super::CopyWithObject(SourceNode, Object)
228 Если (const UInterchangeActorFactoryNode* ActorFactoryNode = Cast<UInterchangeActorFactoryNode>(SourceNode))
230   Вызывает COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(ActorFactoryNode, UInterchangeActorFactoryNode, GlobalTransform, FTransform, USceneComponent::StaticClass())
231   Вызывает COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(ActorFactoryNode, UInterchangeActorFactoryNode, LocalTransform, FTransform, USceneComponent::StaticClass())
232   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(ActorFactoryNode, UInterchangeActorFactoryNode, ComponentVisibility, bool, USceneComponent::StaticClass()) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(ActorFactoryNode, UInterchangeActorFactoryNode, ActorVisibility, bool, USceneComponent::StaticClass())
```

<a id="sym-410474"></a>

## UInterchangeActorFactoryNode::UInterchangeActorFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 237 · function

```
UInterchangeActorFactoryNode::UInterchangeActorFactoryNode()
```

AST · строки 237–242

```
239 Вызывает LayerNames.Initialize(Attributes.ToSharedRef(), TEXT("__LayerNames__"))
240 Вызывает Tags.Initialize(Attributes.ToSharedRef(), TEXT("__Tags__"))
241 Вызывает ComponentUids.Initialize(Attributes.ToSharedRef(), TEXT("__ComponentUids__"))
```

<a id="sym-410475"></a>

## UInterchangeActorFactoryNode::GetLayerNames

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 244 · function

```
void UInterchangeActorFactoryNode::GetLayerNames(TArray<FString> & OutLayerNames) const
```

Передаёт управление LayerNames.GetItems с аргументами OutLayerNames. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает LayerNames.GetItems(OutLayerNames)
```

<a id="sym-410476"></a>

## UInterchangeActorFactoryNode::AddLayerName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 249 · function

```
bool UInterchangeActorFactoryNode::AddLayerName(const FString & LayerName)
```

Возвращает результат LayerNames.AddItem с аргументами LayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает LayerNames.AddItem(LayerName)
```

<a id="sym-410477"></a>

## UInterchangeActorFactoryNode::AddLayerNames

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 254 · function

```
bool UInterchangeActorFactoryNode::AddLayerNames(const TArray<FString> & InLayerNames)
```

AST · строки 254–263

```
256 Объявляет — bool bSuccess = true;
257 Перебор — for (const FString& LayerName : InLayerNames)
259   Обновляет bSuccess операцией &= с LayerNames.AddItem(LayerName)
262 Возвращает bSuccess
```

<a id="sym-410478"></a>

## UInterchangeActorFactoryNode::RemoveLayerName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 265 · function

```
bool UInterchangeActorFactoryNode::RemoveLayerName(const FString & LayerName)
```

Возвращает результат LayerNames.RemoveItem с аргументами LayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает LayerNames.RemoveItem(LayerName)
```

<a id="sym-410479"></a>

## UInterchangeActorFactoryNode::GetTags

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 270 · function

```
void UInterchangeActorFactoryNode::GetTags(TArray<FString> & OutTags) const
```

Передаёт управление Tags.GetItems с аргументами OutTags. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает Tags.GetItems(OutTags)
```

<a id="sym-410480"></a>

## UInterchangeActorFactoryNode::AddTag

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 275 · function

```
bool UInterchangeActorFactoryNode::AddTag(const FString & Tag)
```

Возвращает результат Tags.AddItem с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает Tags.AddItem(Tag)
```

<a id="sym-410481"></a>

## UInterchangeActorFactoryNode::AddTags

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 280 · function

```
bool UInterchangeActorFactoryNode::AddTags(const TArray<FString> & InTags)
```

AST · строки 280–289

```
282 Объявляет — bool bSuccess = true;
283 Перебор — for (const FString& Tag : InTags)
285   Обновляет bSuccess операцией &= с Tags.AddItem(Tag)
288 Возвращает bSuccess
```

<a id="sym-410482"></a>

## UInterchangeActorFactoryNode::RemoveTag

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 291 · function

```
bool UInterchangeActorFactoryNode::RemoveTag(const FString & Tag)
```

Возвращает результат Tags.RemoveItem с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает Tags.RemoveItem(Tag)
```

<a id="sym-410483"></a>

## UInterchangeActorFactoryNode::OnRestoreAllCustomAttributeDelegates

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 296 · function

```
void UInterchangeActorFactoryNode::OnRestoreAllCustomAttributeDelegates()
```

AST с фрагментами · строки 296–302

```
298 Вызывает REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(GlobalTransform, FTransform)
299 Вызывает REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(LocalTransform, FTransform)
300 Фрагмент с неоднозначным синтаксисом — REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(ComponentVisibility, bool) REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(ActorVisibility, bool)
```

<a id="sym-410484"></a>

## UInterchangeActorFactoryNode::AddComponentUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 304 · function

```
bool UInterchangeActorFactoryNode::AddComponentUid(const FString & ComponentUid)
```

Возвращает результат ComponentUids.AddItem с аргументами ComponentUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает ComponentUids.AddItem(ComponentUid)
```

<a id="sym-410485"></a>

## UInterchangeActorFactoryNode::GetComponentUids

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeActorFactoryNode.cpp, строка 309 · function

```
void UInterchangeActorFactoryNode::GetComponentUids(TArray<FString> & OutComponentUids) const
```

Передаёт управление ComponentUids.GetItems с аргументами OutComponentUids. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает ComponentUids.GetItems(OutComponentUids)
```

<a id="sym-410486"></a>

## UE::Interchange::Animation::ConvertSampleRatetoFrameRate

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 12 · function

```
FFrameRate UE::Interchange::Animation::ConvertSampleRatetoFrameRate(double SampleRate)
```

AST · строки 12–22

```
14 Объявляет — double IntegralPart = FMath::FloorToDouble(SampleRate);
15 Объявляет — double FractionalPart = SampleRate - IntegralPart;
16 Объявляет — const int32 Tolerance = 1000000;
17 Объявляет — double Divisor = static_cast<double>(FMath::GreatestCommonDivisor(FMath::RoundToInt(FractionalPart * Tolerance), Tolerance));
18 Объявляет — int32 Denominator = static_cast<int32>(Tolerance / Divisor);
19 Объявляет — int32 Numerator = static_cast<int32>(IntegralPart * Denominator + FMath::RoundToDouble(FractionalPart * Tolerance) / Divisor);
20 Вызывает check(Denominator != 0)
21 Возвращает FFrameRate(Numerator, Denominator)
```

<a id="sym-410487"></a>

## UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMorphTargetDependenciesKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 27 · function

```
const FAttributeKey & UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMorphTargetDependenciesKey()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FAttributeKey AttributeKey(TEXT("__AnimatedMeshMorphTargetDependencies__"));
30 Возвращает AttributeKey
```

<a id="sym-410488"></a>

## UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeCurveNamesKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 33 · function

```
const FAttributeKey & UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeCurveNamesKey()
```

Границы Ctags · строки 33–37

```
35 Объявляет — static FAttributeKey AttributeKey(TEXT("__AnimatedAttributeCurveNames__"));
36 Возвращает AttributeKey
```

<a id="sym-410489"></a>

## UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeStepCurveNamesKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 39 · function

```
const FAttributeKey & UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeStepCurveNamesKey()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static FAttributeKey AttributeKey(TEXT("__AnimatedAttributeStepCurveNames__"));
42 Возвращает AttributeKey
```

<a id="sym-410490"></a>

## UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMaterialCurveSuffixesKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 45 · function

```
const FAttributeKey & UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMaterialCurveSuffixesKey()
```

Границы Ctags · строки 45–49

```
47 Объявляет — static FAttributeKey AttributeKey(TEXT("__AnimatedMaterialCurveSuffixes__"));
48 Возвращает AttributeKey
```

<a id="sym-410491"></a>

## UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 51 · function

```
const FAttributeKey & UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey()
```

Границы Ctags · строки 51–55

```
53 Объявляет — static FAttributeKey AttributeKey(TEXT("__SceneNodeAnimationPayloadKeyUidMap__"));
54 Возвращает AttributeKey
```

<a id="sym-410492"></a>

## UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyTypeMapKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 57 · function

```
const FAttributeKey & UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyTypeMapKey()
```

Границы Ctags · строки 57–61

```
59 Объявляет — static FAttributeKey AttributeKey(TEXT("__SceneNodeAnimationPayloadKeyTypeMap__"));
60 Возвращает AttributeKey
```

<a id="sym-410493"></a>

## UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyUidMapKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 63 · function

```
const FAttributeKey & UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyUidMapKey()
```

Границы Ctags · строки 63–67

```
65 Объявляет — static FAttributeKey AttributeKey(TEXT("__MorphTargetNodePayloadKeyUidMap__"));
66 Возвращает AttributeKey
```

<a id="sym-410494"></a>

## UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyTypeMapKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 69 · function

```
const FAttributeKey & UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyTypeMapKey()
```

Границы Ctags · строки 69–73

```
71 Объявляет — static FAttributeKey AttributeKey(TEXT("__MorphTargetNodePayloadKeyTypeMap__"));
72 Возвращает AttributeKey
```

<a id="sym-410495"></a>

## UInterchangeAnimSequenceFactoryNode::UInterchangeAnimSequenceFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 77 · function

```
UInterchangeAnimSequenceFactoryNode::UInterchangeAnimSequenceFactoryNode()
```

AST · строки 77–89

```
79 Вызывает AnimatedMorphTargetDependencies.Initialize(Attributes, UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMorphTargetDependenciesKey().ToString())
80 Вызывает AnimatedAttributeCurveNames.Initialize(Attributes, UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeCurveNamesKey().ToString())
81 Вызывает AnimatedAttributeStepCurveNames.Initialize(Attributes, UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeStepCurveNamesKey().ToString())
82 Вызывает AnimatedMaterialCurveSuffixes.Initialize(Attributes, UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMaterialCurveSuffixesKey().ToString())
84 Вызывает SceneNodeAnimationPayLoadKeyUidMap.Initialize(Attributes.ToSharedRef(), UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey().ToString())
85 Вызывает SceneNodeAnimationPayLoadKeyTypeMap.Initialize(Attributes.ToSharedRef(), UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyTypeMapKey().ToString())
87 Вызывает MorphTargetNodePayloadKeyUidMap.Initialize(Attributes.ToSharedRef(), UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyUidMapKey().ToString())
88 Вызывает MorphTargetNodePayloadKeyTypeMap.Initialize(Attributes.ToSharedRef(), UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyTypeMapKey().ToString())
```

<a id="sym-410496"></a>

## UInterchangeAnimSequenceFactoryNode::InitializeAnimSequenceNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 91 · function

```
void UInterchangeAnimSequenceFactoryNode::InitializeAnimSequenceNode(const FString & UniqueID,const FString & DisplayLabel,UInterchangeBaseNodeContainer * NodeContainer)
```

Передаёт управление NodeContainer->SetupNode с аргументами this, UniqueID, DisplayLabel, EInterchangeNodeContainerType::FactoryData. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает NodeContainer->SetupNode(this, UniqueID, DisplayLabel, EInterchangeNodeContainerType::FactoryData)
```

<a id="sym-410497"></a>

## UInterchangeAnimSequenceFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 96 · function

```
FString UInterchangeAnimSequenceFactoryNode::GetTypeName() const
```

AST · строки 96–100

```
98 Объявляет — const FString TypeName = TEXT("AnimSequenceNode");
99 Возвращает TypeName
```

<a id="sym-410498"></a>

## UInterchangeAnimSequenceFactoryNode::GetKeyDisplayName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 104 · function

```
FString UInterchangeAnimSequenceFactoryNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 104–268

```
106 Объявляет — FString KeyDisplayName = NodeAttributeKey.ToString();
107 Если (NodeAttributeKey == Macro_CustomSkeletonFactoryNodeUidKey)
109   Записывает в KeyDisplayName значение TEXT("Skeleton Uid")
111 Иначе
111   Если (NodeAttributeKey == Macro_CustomSkeletonSoftObjectPathKey)
113     Записывает в KeyDisplayName значение TEXT("Specified Existing Skeleton")
115   Иначе
115     Если (NodeAttributeKey == UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMorphTargetDependenciesKey())
117       Записывает в KeyDisplayName значение TEXT("Animated Morph Targets Count")
118       Возвращает KeyDisplayName
120     Иначе
120       Если (KeyDisplayName.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMorphTargetDependenciesKey().ToString()))
122         Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Animated Morph Targets Index "), KeyDisplayName)
124       Иначе
124         Если (NodeAttributeKey == UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeCurveNamesKey())
126           Записывает в KeyDisplayName значение TEXT("Animated Attribute Curvse Count")
127           Возвращает KeyDisplayName
129         Иначе
129           Если (KeyDisplayName.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeCurveNamesKey().ToString()))
131             Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Animated Attribute Curves Index "), KeyDisplayName)
133           Иначе
133             Если (NodeAttributeKey == UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeStepCurveNamesKey())
135               Записывает в KeyDisplayName значение TEXT("Animated Attribute Step Curves Count")
136               Возвращает KeyDisplayName
138             Иначе
138               Если (KeyDisplayName.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeStepCurveNamesKey().ToString()))
140                 Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Animated Attribute Step Curves Index "), KeyDisplayName)
142               Иначе
142                 Если (NodeAttributeKey == UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMaterialCurveSuffixesKey())
144                   Записывает в KeyDisplayName значение TEXT("Animated Material Curve suffixes Count")
145                   Возвращает KeyDisplayName
147                 Иначе
147                   Если (KeyDisplayName.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMaterialCurveSuffixesKey().ToString()))
149                     Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Animated Material Curve Suffixes Index "), KeyDisplayName)
151                   Иначе
151                     Если (NodeAttributeKey == UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey())
153                       Записывает в KeyDisplayName значение TEXT("Scene Node Animation Payload Key Uid Count")
154                       Возвращает KeyDisplayName
156                     Иначе
156                       Если (KeyDisplayName.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey().ToString()))
158                         Объявляет — FString MapKeyIndex = UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey().ToString() + TEXT("_KeyIndex_");
159                         Объявляет — FString MapKey = UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey().ToString() + TEXT("_Key_");
161                         Объявляет — int32 IndexPosition = 0;
162                         Если (KeyDisplayName.StartsWith(MapKeyIndex))
164                           Записывает в KeyDisplayName значение TEXT("Scene Node Animation Payload Key Uid Key ")
165                           Записывает в IndexPosition значение KeyDisplayName.Find(MapKeyIndex) + MapKeyIndex.Len()
167                         Иначе
167                           Если (KeyDisplayName.StartsWith(MapKey))
169                             Записывает в KeyDisplayName значение TEXT("Scene Node Animation Payload Key Uid Value ")
170                             Записывает в IndexPosition значение KeyDisplayName.Find(MapKey) + MapKey.Len()
173                         Если (IndexPosition < KeyDisplayName.Len())
175                           Обновляет KeyDisplayName операцией += с KeyDisplayName.RightChop(IndexPosition)
177                         Возвращает KeyDisplayName
179                       Иначе
179                         Если (NodeAttributeKey == UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyTypeMapKey())
181                           Записывает в KeyDisplayName значение TEXT("Scene Node Animation Payload Key Type Count")
182                           Возвращает KeyDisplayName
184                         Иначе
184                           Если (KeyDisplayName.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyTypeMapKey().ToString()))
186                             Объявляет — FString MapKeyIndex = UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyTypeMapKey().ToString() + TEXT("_KeyIndex_");
187                             Объявляет — FString MapKey = UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyTypeMapKey().ToString() + TEXT("_Key_");
189                             Объявляет — int32 IndexPosition = 0;
190                             Если (KeyDisplayName.StartsWith(MapKeyIndex))
192                               Записывает в KeyDisplayName значение TEXT("Scene Node Animation Payload Key Type Key ")
193                               Записывает в IndexPosition значение KeyDisplayName.Find(MapKeyIndex) + MapKeyIndex.Len()
195                             Иначе
195                               Если (KeyDisplayName.StartsWith(MapKey))
197                                 Записывает в KeyDisplayName значение TEXT("Scene Node Animation Payload Key Type Value ")
198                                 Записывает в IndexPosition значение KeyDisplayName.Find(MapKey) + MapKey.Len()
201                             Если (IndexPosition < KeyDisplayName.Len())
203                               Обновляет KeyDisplayName операцией += с KeyDisplayName.RightChop(IndexPosition)
205                             Возвращает KeyDisplayName
207                           Иначе
207                             Если (NodeAttributeKey == UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyUidMapKey())
209                               Записывает в KeyDisplayName значение TEXT("Morph Target Node Payload Key Uid Count")
210                               Возвращает KeyDisplayName
212                             Иначе
212                               Если (KeyDisplayName.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyUidMapKey().ToString()))
214                                 Объявляет — FString MapKeyIndex = UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyUidMapKey().ToString() + TEXT("_KeyIndex_");
215                                 Объявляет — FString MapKey = UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyUidMapKey().ToString() + TEXT("_Key_");
217                                 Объявляет — int32 IndexPosition = 0;
218                                 Если (KeyDisplayName.StartsWith(MapKeyIndex))
220                                   Записывает в KeyDisplayName значение TEXT("Morph Target Node Payload Key Uid Key ")
221                                   Записывает в IndexPosition значение KeyDisplayName.Find(MapKeyIndex) + MapKeyIndex.Len()
223                                 Иначе
223                                   Если (KeyDisplayName.StartsWith(MapKey))
225                                     Записывает в KeyDisplayName значение TEXT("Morph Target Node Payload Key Uid Value ")
226                                     Записывает в IndexPosition значение KeyDisplayName.Find(MapKey) + MapKey.Len()
229                                 Если (IndexPosition < KeyDisplayName.Len())
231                                   Обновляет KeyDisplayName операцией += с KeyDisplayName.RightChop(IndexPosition)
233                                 Возвращает KeyDisplayName
235                               Иначе
235                                 Если (NodeAttributeKey == UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyTypeMapKey())
237                                   Записывает в KeyDisplayName значение TEXT("Morph Target Node Payload Key Type Count")
238                                   Возвращает KeyDisplayName
240                                 Иначе
240                                   Если (KeyDisplayName.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyTypeMapKey().ToString()))
242                                     Объявляет — FString MapKeyIndex = UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyTypeMapKey().ToString() + TEXT("_KeyIndex_");
243                                     Объявляет — FString MapKey = UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyTypeMapKey().ToString() + TEXT("_Key_");
245                                     Объявляет — int32 IndexPosition = 0;
246                                     Если (KeyDisplayName.StartsWith(MapKeyIndex))
248                                       Записывает в KeyDisplayName значение TEXT("Morph Target Node Payload Key Type Key ")
249                                       Записывает в IndexPosition значение KeyDisplayName.Find(MapKeyIndex) + MapKeyIndex.Len()
251                                     Иначе
251                                       Если (KeyDisplayName.StartsWith(MapKey))
253                                         Записывает в KeyDisplayName значение TEXT("Morph Target Node Payload Key Type Value ")
254                                         Записывает в IndexPosition значение KeyDisplayName.Find(MapKey) + MapKey.Len()
257                                     Если (IndexPosition < KeyDisplayName.Len())
259                                       Обновляет KeyDisplayName операцией += с KeyDisplayName.RightChop(IndexPosition)
261                                     Возвращает KeyDisplayName
263                                   Иначе
265                                     Записывает в KeyDisplayName значение Super::GetKeyDisplayName(NodeAttributeKey)
267 Возвращает KeyDisplayName
```

<a id="sym-410499"></a>

## UInterchangeAnimSequenceFactoryNode::GetAttributeCategory

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 270 · function

```
FString UInterchangeAnimSequenceFactoryNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 270–303

```
272 Объявляет — const FString NodeAttributeKeyString = NodeAttributeKey.ToString();
273 Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMorphTargetDependenciesKey().ToString()))
275   Возвращает TEXT("Animated Morph Target Dependencies")
277 Иначе
277   Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeCurveNamesKey().ToString()))
279     Возвращает TEXT("Animated Attribute Curve Names")
281   Иначе
281     Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedAttributeStepCurveNamesKey().ToString()))
283       Возвращает TEXT("Animated Attribute Step Curve Names")
285     Иначе
285       Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetAnimatedMaterialCurveSuffixesKey().ToString()))
287         Возвращает TEXT("Animated Material Curve Suffixes")
289       Иначе
289         Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey().ToString()) || NodeAttributeKeyString.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetSceneNodeAnimationPayloadKeyTypeMapKey().ToString()))
292           Возвращает TEXT("Scene Node Animation Payload Keys")
294         Иначе
294           Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyUidMapKey().ToString()) || NodeAttributeKeyString.StartsWith(UE::Interchange::FAnimSequenceNodeStaticData::GetMorphTargetNodePayloadKeyTypeMapKey().ToString()))
297             Возвращает TEXT("Morph Target Node Payload Keys")
299           Иначе
301             Возвращает Super::GetAttributeCategory(NodeAttributeKey)
```

<a id="sym-410500"></a>

## UInterchangeAnimSequenceFactoryNode::ShouldHideAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 305 · function

```
bool UInterchangeAnimSequenceFactoryNode::ShouldHideAttribute(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 305–316

```
307 Если (UserInterfaceContext == EInterchangeNodeUserInterfaceContext::Preview)
309   Если (NodeAttributeKey == Macro_CustomSkeletonFactoryNodeUidKey)
311     Возвращает true
315 Возвращает Super::ShouldHideAttribute(NodeAttributeKey)
```

<a id="sym-410501"></a>

## UInterchangeAnimSequenceFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 320 · function

```
UClass * UInterchangeAnimSequenceFactoryNode::GetObjectClass() const
```

Возвращает результат UAnimSequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает UAnimSequence::StaticClass()
```

<a id="sym-410502"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomSkeletonFactoryNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 325 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomSkeletonFactoryNodeUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SkeletonFactoryNodeUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SkeletonFactoryNodeUid, FString)
```

<a id="sym-410503"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomSkeletonFactoryNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 330 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomSkeletonFactoryNodeUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами SkeletonFactoryNodeUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SkeletonFactoryNodeUid, FString)
```

<a id="sym-410504"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomImportBoneTracks

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 335 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomImportBoneTracks(bool & AttributeValue) const
```

AST с фрагментами · строки 335–338

```
337 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ImportBoneTracks, bool)
337 Операция — ;
```

<a id="sym-410505"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomImportBoneTracks

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 340 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomImportBoneTracks(const bool & AttributeValue)
```

AST с фрагментами · строки 340–343

```
342 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ImportBoneTracks, bool)
342 Операция — ;
```

<a id="sym-410506"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomImportBoneTracksSampleRate

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 345 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomImportBoneTracksSampleRate(double & AttributeValue) const
```

AST с фрагментами · строки 345–348

```
347 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ImportBoneTracksSampleRate, double)
347 Операция — ;
```

<a id="sym-410507"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomImportBoneTracksSampleRate

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 350 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomImportBoneTracksSampleRate(const double & AttributeValue)
```

AST с фрагментами · строки 350–353

```
352 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ImportBoneTracksSampleRate, double)
352 Операция — ;
```

<a id="sym-410508"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomImportBoneTracksRangeStart

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 355 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomImportBoneTracksRangeStart(double & AttributeValue) const
```

AST с фрагментами · строки 355–358

```
357 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ImportBoneTracksRangeStart, double)
357 Операция — ;
```

<a id="sym-410509"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomImportBoneTracksRangeStart

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 360 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomImportBoneTracksRangeStart(const double & AttributeValue)
```

AST с фрагментами · строки 360–363

```
362 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ImportBoneTracksRangeStart, double)
362 Операция — ;
```

<a id="sym-410510"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomImportBoneTracksRangeStop

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 365 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomImportBoneTracksRangeStop(double & AttributeValue) const
```

AST с фрагментами · строки 365–368

```
367 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ImportBoneTracksRangeStop, double)
367 Операция — ;
```

<a id="sym-410511"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomImportBoneTracksRangeStop

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 370 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomImportBoneTracksRangeStop(const double & AttributeValue)
```

AST с фрагментами · строки 370–373

```
372 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ImportBoneTracksRangeStop, double)
372 Операция — ;
```

<a id="sym-410512"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomImportAttributeCurves

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 375 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomImportAttributeCurves(bool & AttributeValue) const
```

AST с фрагментами · строки 375–378

```
377 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ImportAttributeCurves, bool)
377 Операция — ;
```

<a id="sym-410513"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomImportAttributeCurves

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 380 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomImportAttributeCurves(const bool & AttributeValue)
```

AST с фрагментами · строки 380–383

```
382 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ImportAttributeCurves, bool)
382 Операция — ;
```

<a id="sym-410514"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomDoNotImportCurveWithZero

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 385 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomDoNotImportCurveWithZero(bool & AttributeValue) const
```

AST с фрагментами · строки 385–388

```
387 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(DoNotImportCurveWithZero, bool)
387 Операция — ;
```

<a id="sym-410515"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomAddCurveMetadataToSkeleton

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 390 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomAddCurveMetadataToSkeleton(const bool & AttributeValue)
```

AST с фрагментами · строки 390–393

```
392 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AddCurveMetadataToSkeleton, bool)
392 Операция — ;
```

<a id="sym-410516"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomAddCurveMetadataToSkeleton

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 395 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomAddCurveMetadataToSkeleton(bool & AttributeValue) const
```

AST с фрагментами · строки 395–398

```
397 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AddCurveMetadataToSkeleton, bool)
397 Операция — ;
```

<a id="sym-410517"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomDoNotImportCurveWithZero

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 400 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomDoNotImportCurveWithZero(const bool & AttributeValue)
```

AST с фрагментами · строки 400–403

```
402 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DoNotImportCurveWithZero, bool)
402 Операция — ;
```

<a id="sym-410518"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomRemoveCurveRedundantKeys

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 405 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomRemoveCurveRedundantKeys(bool & AttributeValue) const
```

AST с фрагментами · строки 405–408

```
407 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(RemoveCurveRedundantKeys, bool)
407 Операция — ;
```

<a id="sym-410519"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomRemoveCurveRedundantKeys

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 410 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomRemoveCurveRedundantKeys(const bool & AttributeValue)
```

AST с фрагментами · строки 410–413

```
412 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(RemoveCurveRedundantKeys, bool)
412 Операция — ;
```

<a id="sym-410520"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomDeleteExistingMorphTargetCurves

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 415 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomDeleteExistingMorphTargetCurves(bool & AttributeValue) const
```

AST с фрагментами · строки 415–418

```
417 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(DeleteExistingMorphTargetCurves, bool)
417 Операция — ;
```

<a id="sym-410521"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomDeleteExistingMorphTargetCurves

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 420 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomDeleteExistingMorphTargetCurves(const bool & AttributeValue)
```

AST с фрагментами · строки 420–423

```
422 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DeleteExistingMorphTargetCurves, bool)
422 Операция — ;
```

<a id="sym-410522"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomSkeletonSoftObjectPath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 425 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomSkeletonSoftObjectPath(FSoftObjectPath & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 425–428

```
427 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SkeletonSoftObjectPath, FSoftObjectPath)
```

<a id="sym-410523"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomSkeletonSoftObjectPath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 430 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomSkeletonSoftObjectPath(const FSoftObjectPath & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 430–433

```
432 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SkeletonSoftObjectPath, FSoftObjectPath)
```

<a id="sym-410524"></a>

## UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeCurveNamesCount

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 436 · function

```
int32 UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeCurveNamesCount() const
```

Возвращает результат AnimatedAttributeCurveNames.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает AnimatedAttributeCurveNames.GetCount()
```

<a id="sym-410525"></a>

## UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeCurveNames

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 441 · function

```
void UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeCurveNames(TArray<FString> & OutAttributeCurveNames) const
```

Передаёт управление AnimatedAttributeCurveNames.GetItems с аргументами OutAttributeCurveNames. Сам вызов записан как отдельная инструкция.

AST · строки 441–444

```
443 Вызывает AnimatedAttributeCurveNames.GetItems(OutAttributeCurveNames)
```

<a id="sym-410526"></a>

## UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeCurveName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 446 · function

```
void UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeCurveName(const int32 Index,FString & OutAttributeCurveName) const
```

Передаёт управление AnimatedAttributeCurveNames.GetItem с аргументами Index, OutAttributeCurveName. Сам вызов записан как отдельная инструкция.

AST · строки 446–449

```
448 Вызывает AnimatedAttributeCurveNames.GetItem(Index, OutAttributeCurveName)
```

<a id="sym-410527"></a>

## UInterchangeAnimSequenceFactoryNode::SetAnimatedAttributeCurveName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 451 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetAnimatedAttributeCurveName(const FString & AttributeCurveName)
```

Возвращает результат AnimatedAttributeCurveNames.AddItem с аргументами AttributeCurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает AnimatedAttributeCurveNames.AddItem(AttributeCurveName)
```

<a id="sym-410528"></a>

## UInterchangeAnimSequenceFactoryNode::RemoveAnimatedAttributeCurveName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 456 · function

```
bool UInterchangeAnimSequenceFactoryNode::RemoveAnimatedAttributeCurveName(const FString & AttributeCurveName)
```

Возвращает результат AnimatedAttributeCurveNames.RemoveItem с аргументами AttributeCurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает AnimatedAttributeCurveNames.RemoveItem(AttributeCurveName)
```

<a id="sym-410529"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomMaterialDriveParameterOnCustomAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 461 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomMaterialDriveParameterOnCustomAttribute(bool & AttributeValue) const
```

AST с фрагментами · строки 461–464

```
463 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(MaterialDriveParameterOnCustomAttribute, bool)
463 Операция — ;
```

<a id="sym-410530"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomMaterialDriveParameterOnCustomAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 466 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomMaterialDriveParameterOnCustomAttribute(const bool & AttributeValue)
```

AST с фрагментами · строки 466–469

```
468 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(MaterialDriveParameterOnCustomAttribute, bool)
468 Операция — ;
```

<a id="sym-410531"></a>

## UInterchangeAnimSequenceFactoryNode::GetAnimatedMaterialCurveSuffixesCount

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 471 · function

```
int32 UInterchangeAnimSequenceFactoryNode::GetAnimatedMaterialCurveSuffixesCount() const
```

Возвращает результат AnimatedMaterialCurveSuffixes.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает AnimatedMaterialCurveSuffixes.GetCount()
```

<a id="sym-410532"></a>

## UInterchangeAnimSequenceFactoryNode::GetAnimatedMaterialCurveSuffixes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 476 · function

```
void UInterchangeAnimSequenceFactoryNode::GetAnimatedMaterialCurveSuffixes(TArray<FString> & OutMaterialCurveSuffixes) const
```

Передаёт управление AnimatedMaterialCurveSuffixes.GetItems с аргументами OutMaterialCurveSuffixes. Сам вызов записан как отдельная инструкция.

AST · строки 476–479

```
478 Вызывает AnimatedMaterialCurveSuffixes.GetItems(OutMaterialCurveSuffixes)
```

<a id="sym-410533"></a>

## UInterchangeAnimSequenceFactoryNode::GetAnimatedMaterialCurveSuffixe

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 481 · function

```
void UInterchangeAnimSequenceFactoryNode::GetAnimatedMaterialCurveSuffixe(const int32 Index,FString & OutMaterialCurveSuffixe) const
```

Передаёт управление AnimatedMaterialCurveSuffixes.GetItem с аргументами Index, OutMaterialCurveSuffixe. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает AnimatedMaterialCurveSuffixes.GetItem(Index, OutMaterialCurveSuffixe)
```

<a id="sym-410534"></a>

## UInterchangeAnimSequenceFactoryNode::SetAnimatedMaterialCurveSuffixe

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 486 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetAnimatedMaterialCurveSuffixe(const FString & MaterialCurveSuffixe)
```

Возвращает результат AnimatedMaterialCurveSuffixes.AddItem с аргументами MaterialCurveSuffixe. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает AnimatedMaterialCurveSuffixes.AddItem(MaterialCurveSuffixe)
```

<a id="sym-410535"></a>

## UInterchangeAnimSequenceFactoryNode::RemoveAnimatedMaterialCurveSuffixe

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 491 · function

```
bool UInterchangeAnimSequenceFactoryNode::RemoveAnimatedMaterialCurveSuffixe(const FString & MaterialCurveSuffixe)
```

Возвращает результат AnimatedMaterialCurveSuffixes.RemoveItem с аргументами MaterialCurveSuffixe. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает AnimatedMaterialCurveSuffixes.RemoveItem(MaterialCurveSuffixe)
```

<a id="sym-410536"></a>

## UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeStepCurveNamesCount

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 497 · function

```
int32 UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeStepCurveNamesCount() const
```

Возвращает результат AnimatedAttributeStepCurveNames.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает AnimatedAttributeStepCurveNames.GetCount()
```

<a id="sym-410537"></a>

## UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeStepCurveNames

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 502 · function

```
void UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeStepCurveNames(TArray<FString> & OutAttributeStepCurveNames) const
```

Передаёт управление AnimatedAttributeStepCurveNames.GetItems с аргументами OutAttributeStepCurveNames. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает AnimatedAttributeStepCurveNames.GetItems(OutAttributeStepCurveNames)
```

<a id="sym-410538"></a>

## UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeStepCurveName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 507 · function

```
void UInterchangeAnimSequenceFactoryNode::GetAnimatedAttributeStepCurveName(const int32 Index,FString & OutAttributeStepCurveName) const
```

Передаёт управление AnimatedAttributeStepCurveNames.GetItem с аргументами Index, OutAttributeStepCurveName. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает AnimatedAttributeStepCurveNames.GetItem(Index, OutAttributeStepCurveName)
```

<a id="sym-410539"></a>

## UInterchangeAnimSequenceFactoryNode::SetAnimatedAttributeStepCurveName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 512 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetAnimatedAttributeStepCurveName(const FString & AttributeStepCurveName)
```

Возвращает результат AnimatedAttributeStepCurveNames.AddItem с аргументами AttributeStepCurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает AnimatedAttributeStepCurveNames.AddItem(AttributeStepCurveName)
```

<a id="sym-410540"></a>

## UInterchangeAnimSequenceFactoryNode::RemoveAnimatedAttributeStepCurveName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 517 · function

```
bool UInterchangeAnimSequenceFactoryNode::RemoveAnimatedAttributeStepCurveName(const FString & AttributeStepCurveName)
```

Возвращает результат AnimatedAttributeStepCurveNames.RemoveItem с аргументами AttributeStepCurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает AnimatedAttributeStepCurveNames.RemoveItem(AttributeStepCurveName)
```

<a id="sym-410541"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomDeleteExistingCustomAttributeCurves

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 523 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomDeleteExistingCustomAttributeCurves(bool & AttributeValue) const
```

AST с фрагментами · строки 523–526

```
525 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(DeleteExistingCustomAttributeCurves, bool)
525 Операция — ;
```

<a id="sym-410542"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomDeleteExistingCustomAttributeCurves

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 528 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomDeleteExistingCustomAttributeCurves(const bool & AttributeValue)
```

AST с фрагментами · строки 528–531

```
530 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DeleteExistingCustomAttributeCurves, bool)
530 Операция — ;
```

<a id="sym-410543"></a>

## UInterchangeAnimSequenceFactoryNode::GetCustomDeleteExistingNonCurveCustomAttributes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 533 · function

```
bool UInterchangeAnimSequenceFactoryNode::GetCustomDeleteExistingNonCurveCustomAttributes(bool & AttributeValue) const
```

AST с фрагментами · строки 533–536

```
535 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(DeleteExistingNonCurveCustomAttributes, bool)
535 Операция — ;
```

<a id="sym-410544"></a>

## UInterchangeAnimSequenceFactoryNode::SetCustomDeleteExistingNonCurveCustomAttributes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 538 · function

```
bool UInterchangeAnimSequenceFactoryNode::SetCustomDeleteExistingNonCurveCustomAttributes(const bool & AttributeValue)
```

AST с фрагментами · строки 538–541

```
540 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DeleteExistingNonCurveCustomAttributes, bool)
540 Операция — ;
```

<a id="sym-410545"></a>

## UInterchangeAnimSequenceFactoryNode::GetSceneNodeAnimationPayloadKeys

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 543 · function

```
void UInterchangeAnimSequenceFactoryNode::GetSceneNodeAnimationPayloadKeys(TMap<FString,FInterchangeAnimationPayLoadKey> & OutSceneNodeAnimationPayloadKeys) const
```

AST · строки 543–558

```
545 Объявляет — TMap<FString, FString> SceneNodeToPayLoadUidMap = SceneNodeAnimationPayLoadKeyUidMap.ToMap();
546 Объявляет — TMap<FString, uint8> SceneNodeToPayLoadTypeMap = SceneNodeAnimationPayLoadKeyTypeMap.ToMap();
548 Вызывает OutSceneNodeAnimationPayloadKeys.Reserve(SceneNodeToPayLoadTypeMap.Num())
550 Перебор — for (const TPair<FString, FString>& SceneNodePayloadUidPair : SceneNodeToPayLoadUidMap)
552   Объявляет — uint8* Value = SceneNodeToPayLoadTypeMap.Find(SceneNodePayloadUidPair.Key);
553   Если (Value)
555     Вызывает OutSceneNodeAnimationPayloadKeys.Add(SceneNodePayloadUidPair.Key, FInterchangeAnimationPayLoadKey(SceneNodePayloadUidPair.Value, (EInterchangeAnimationPayLoadType)*Value))
```

<a id="sym-410546"></a>

## UInterchangeAnimSequenceFactoryNode::SetAnimationPayloadKeysForSceneNodeUids

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 560 · function

```
void UInterchangeAnimSequenceFactoryNode::SetAnimationPayloadKeysForSceneNodeUids(const TMap<FString,FString> & SceneNodeAnimationPayloadKeyUids,const TMap<FString,uint8> & SceneNodeAnimationPayloadKeyTypes)
```

AST · строки 560–571

```
562 Перебор — for (const TPair<FString, FString>& SceneNodePayLoadUidPair : SceneNodeAnimationPayloadKeyUids)
564   Вызывает SceneNodeAnimationPayLoadKeyUidMap.SetKeyValue(SceneNodePayLoadUidPair.Key, SceneNodePayLoadUidPair.Value)
567 Перебор — for (const TPair<FString, uint8>& SceneNodePayLoadTypePair : SceneNodeAnimationPayloadKeyTypes)
569   Вызывает SceneNodeAnimationPayLoadKeyTypeMap.SetKeyValue(SceneNodePayLoadTypePair.Key, SceneNodePayLoadTypePair.Value)
```

<a id="sym-410547"></a>

## UInterchangeAnimSequenceFactoryNode::GetMorphTargetNodeAnimationPayloadKeys

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 573 · function

```
void UInterchangeAnimSequenceFactoryNode::GetMorphTargetNodeAnimationPayloadKeys(TMap<FString,FInterchangeAnimationPayLoadKey> & OutMorphTargetAnimationPayloads) const
```

AST · строки 573–589

```
575 Объявляет — TMap<FString, FString> MorphTargetToPayLoadUidMap = MorphTargetNodePayloadKeyUidMap.ToMap();
576 Объявляет — TMap<FString, uint8> MorphTargetToPayLoadTypeMap = MorphTargetNodePayloadKeyTypeMap.ToMap();
578 Вызывает OutMorphTargetAnimationPayloads.Reserve(MorphTargetToPayLoadTypeMap.Num())
580 Перебор — for (const TPair<FString, FString>& SceneNodePayloadUidPair : MorphTargetToPayLoadUidMap)
582   Объявляет — uint8* Value = MorphTargetToPayLoadTypeMap.Find(SceneNodePayloadUidPair.Key);
583   Если (Value)
585     Вызывает OutMorphTargetAnimationPayloads.Add(SceneNodePayloadUidPair.Key, FInterchangeAnimationPayLoadKey(SceneNodePayloadUidPair.Value, (EInterchangeAnimationPayLoadType)*Value))
```

<a id="sym-410548"></a>

## UInterchangeAnimSequenceFactoryNode::SetAnimationPayloadKeysForMorphTargetNodeUids

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 591 · function

```
void UInterchangeAnimSequenceFactoryNode::SetAnimationPayloadKeysForMorphTargetNodeUids(const TMap<FString,FString> & MorphTargetAnimationPayloadKeyUids,const TMap<FString,uint8> & MorphTargetAnimationPayloadKeyTypes)
```

AST · строки 591–602

```
593 Перебор — for (const TPair<FString, FString>& MorphTargetPayLoadUidPair : MorphTargetAnimationPayloadKeyUids)
595   Вызывает MorphTargetNodePayloadKeyUidMap.SetKeyValue(MorphTargetPayLoadUidPair.Key, MorphTargetPayLoadUidPair.Value)
598 Перебор — for (const TPair<FString, uint8>& MorphTargetPayLoadTypePair : MorphTargetAnimationPayloadKeyTypes)
600   Вызывает MorphTargetNodePayloadKeyTypeMap.SetKeyValue(MorphTargetPayLoadTypePair.Key, MorphTargetPayLoadTypePair.Value)
```

<a id="sym-410549"></a>

## FInterchangeAnimSequenceTest::RunTest

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeAnimSequenceFactoryNode.cpp, строка 614 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterchangeAnimSequenceTest,"System.Runtime.Interchange.ConvertSampleRatetoFrameRate",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FInterchangeAnimSequenceTest::RunTest(const FString & Parameters)
```

AST · строки 614–674

```
616 Объявляет — FFrameRate FrameRate;
617 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(120.0)
618 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 120.0 to FFrameRate"), FrameRate.Numerator, 120)
619 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 120.0 to FFrameRate"), FrameRate.Denominator, 1)
621 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(100.0)
622 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 100.0 to FFrameRate"), FrameRate.Numerator, 100)
623 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 100.0 to FFrameRate"), FrameRate.Denominator, 1)
625 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(60.0)
626 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 60.0 to FFrameRate"), FrameRate.Numerator, 60)
627 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 60.0 to FFrameRate"), FrameRate.Denominator, 1)
629 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(50.0)
630 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 50.0 to FFrameRate"), FrameRate.Numerator, 50)
631 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 50.0 to FFrameRate"), FrameRate.Denominator, 1)
633 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(48.0)
634 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 48.0 to FFrameRate"), FrameRate.Numerator, 48)
635 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 48.0 to FFrameRate"), FrameRate.Denominator, 1)
637 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(30.0)
638 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 30.0 to FFrameRate"), FrameRate.Numerator, 30)
639 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 30.0 to FFrameRate"), FrameRate.Denominator, 1)
641 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(29.97)
642 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 29.97 to FFrameRate"), FrameRate.Numerator, 2997)
643 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 29.97 to FFrameRate"), FrameRate.Denominator, 100)
645 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(25.0)
646 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 25.0 to FFrameRate"), FrameRate.Numerator, 25)
647 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 25.0 to FFrameRate"), FrameRate.Denominator, 1)
649 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(24.0)
650 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 24.0 to FFrameRate"), FrameRate.Numerator, 24)
651 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 24.0 to FFrameRate"), FrameRate.Denominator, 1)
653 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(23.976)
654 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 23.976 to FFrameRate"), FrameRate.Numerator, 2997)
655 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 23.976 to FFrameRate"), FrameRate.Denominator, 125)
657 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(96.0)
658 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 96.0 to FFrameRate"), FrameRate.Numerator, 96)
659 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 96.0 to FFrameRate"), FrameRate.Denominator, 1)
661 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(72.0)
662 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 72.0 to FFrameRate"), FrameRate.Numerator, 72)
663 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 72.0 to FFrameRate"), FrameRate.Denominator, 1)
665 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(59.94)
666 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 59.94 to FFrameRate"), FrameRate.Numerator, 2997)
667 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 59.94 to FFrameRate"), FrameRate.Denominator, 50)
669 Записывает в FrameRate значение UE::Interchange::Animation::ConvertSampleRateToFrameRate(119.88)
670 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 119.88 to FFrameRate"), FrameRate.Numerator, 2997)
671 Вызывает TestEqual(TEXT("`ConvertSampleRateToFrameRate` Error converting 119.88 to FFrameRate"), FrameRate.Denominator, 25)
673 Возвращает true
```

<a id="sym-410550"></a>

## UE::Interchange::CommonPipelineData::GetCommonPipelineDataUniqueID

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeCommonPipelineDataFactoryNode.cpp, строка 12 · function

```
FString UE::Interchange::CommonPipelineData::GetCommonPipelineDataUniqueID()
```

AST · строки 12–16

```
14 Объявляет — static FString StaticUid = TEXT("CommonPipelineDataFactoryNode");
15 Возвращает StaticUid
```

<a id="sym-410551"></a>

## UInterchangeCommonPipelineDataFactoryNode::FindOrCreateUniqueInstance

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeCommonPipelineDataFactoryNode.cpp, строка 19 · function

```
UInterchangeCommonPipelineDataFactoryNode * UInterchangeCommonPipelineDataFactoryNode::FindOrCreateUniqueInstance(UInterchangeBaseNodeContainer * NodeContainer)
```

AST · строки 19–29

```
21 Объявляет — const FString StaticUid = UE::Interchange::CommonPipelineData::GetCommonPipelineDataUniqueID();
22 Объявляет — UInterchangeCommonPipelineDataFactoryNode* CommonPipelineDataFactoryNode = Cast<UInterchangeCommonPipelineDataFactoryNode>(NodeContainer->GetFactoryNode(StaticUid));
23 Если (!CommonPipelineDataFactoryNode)
25   Записывает в CommonPipelineDataFactoryNode значение NewObject<UInterchangeCommonPipelineDataFactoryNode>(NodeContainer, NAME_None)
26   Вызывает NodeContainer->SetupNode(CommonPipelineDataFactoryNode, StaticUid, StaticUid, EInterchangeNodeContainerType::FactoryData)
28 Возвращает CommonPipelineDataFactoryNode
```

<a id="sym-410552"></a>

## UInterchangeCommonPipelineDataFactoryNode::GetUniqueInstance

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeCommonPipelineDataFactoryNode.cpp, строка 30 · function

```
UInterchangeCommonPipelineDataFactoryNode * UInterchangeCommonPipelineDataFactoryNode::GetUniqueInstance(const UInterchangeBaseNodeContainer * NodeContainer)
```

AST · строки 30–34

```
32 Объявляет — static FString StaticUid = UE::Interchange::CommonPipelineData::GetCommonPipelineDataUniqueID();
33 Возвращает Cast<UInterchangeCommonPipelineDataFactoryNode>(NodeContainer->GetFactoryNode(StaticUid))
```

<a id="sym-410553"></a>

## UInterchangeCommonPipelineDataFactoryNode::GetCustomGlobalOffsetTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeCommonPipelineDataFactoryNode.cpp, строка 36 · function

```
bool UInterchangeCommonPipelineDataFactoryNode::GetCustomGlobalOffsetTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GlobalOffsetTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GlobalOffsetTransform, FTransform)
```

<a id="sym-410554"></a>

## UInterchangeCommonPipelineDataFactoryNode::SetCustomGlobalOffsetTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeCommonPipelineDataFactoryNode.cpp, строка 42 · function

```
bool UInterchangeCommonPipelineDataFactoryNode::SetCustomGlobalOffsetTransform(const UInterchangeBaseNodeContainer * NodeContainer,const FTransform & AttributeValue)
```

AST · строки 42–55

```
44 Объявляет — auto ImplementationFunction = [this, &NodeContainer, &AttributeValue]() { IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GlobalOffsetTransform, FTransform); };
48 Если (ImplementationFunction())
51   Вызывает UInterchangeSceneNode::ResetAllGlobalTransformCaches(NodeContainer)
52   Возвращает true
54 Возвращает false
```

<a id="sym-410555"></a>

## UInterchangeCommonPipelineDataFactoryNode::SetCustomGlobalOffsetTransform::__anoncb1c9e5a0102

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeCommonPipelineDataFactoryNode.cpp, строка 45 · function

```
UInterchangeCommonPipelineDataFactoryNode::SetCustomGlobalOffsetTransform::__anoncb1c9e5a0102()
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [this, &NodeContainer, &AttributeValue]
46 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GlobalOffsetTransform, FTransform)
```

<a id="sym-410556"></a>

## UInterchangeCommonPipelineDataFactoryNode::GetBakeMeshes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeCommonPipelineDataFactoryNode.cpp, строка 57 · function

```
bool UInterchangeCommonPipelineDataFactoryNode::GetBakeMeshes(bool & AttributeValue) const
```

AST с фрагментами · строки 57–60

```
59 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(BakeMeshes, bool)
59 Операция — ;
```

<a id="sym-410557"></a>

## UInterchangeCommonPipelineDataFactoryNode::SetBakeMeshes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeCommonPipelineDataFactoryNode.cpp, строка 62 · function

```
bool UInterchangeCommonPipelineDataFactoryNode::SetBakeMeshes(const bool & AttributeValue)
```

AST с фрагментами · строки 62–65

```
64 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(BakeMeshes, bool)
64 Операция — ;
```

<a id="sym-410558"></a>

## UInterchangeCommonPipelineDataFactoryNode::GetBakePivotMeshes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeCommonPipelineDataFactoryNode.cpp, строка 67 · function

```
bool UInterchangeCommonPipelineDataFactoryNode::GetBakePivotMeshes(bool & AttributeValue) const
```

AST с фрагментами · строки 67–70

```
69 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(BakePivotMeshes, bool)
69 Операция — ;
```

<a id="sym-410559"></a>

## UInterchangeCommonPipelineDataFactoryNode::SetBakePivotMeshes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeCommonPipelineDataFactoryNode.cpp, строка 72 · function

```
bool UInterchangeCommonPipelineDataFactoryNode::SetBakePivotMeshes(const bool & AttributeValue)
```

AST с фрагментами · строки 72–75

```
74 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(BakePivotMeshes, bool)
74 Операция — ;
```

<a id="sym-410560"></a>

## UInterchangeDecalActorFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalActorFactoryNode.cpp, строка 12 · function

```
UClass * UInterchangeDecalActorFactoryNode::GetObjectClass() const
```

AST · строки 12–19

```
14 Ветка препроцессора — #if WITH_ENGINE
15   Возвращает ADecalActor::StaticClass()
16   Ветка препроцессора — #else
17     Возвращает nullptr
```

<a id="sym-410561"></a>

## UInterchangeDecalActorFactoryNode::CopyWithObject

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalActorFactoryNode.cpp, строка 21 · function

```
void UInterchangeDecalActorFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 21–31

```
23 Вызывает Super::CopyWithObject(SourceNode, Object)
25 Если (const UInterchangeDecalActorFactoryNode* SourceFactoryNode = Cast<UInterchangeDecalActorFactoryNode>(SourceNode))
27   Объявляет — UClass* Class = UDecalComponent::StaticClass();
28   Вызывает COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(SourceFactoryNode, UInterchangeDecalActorFactoryNode, SortOrder, int32, Class)
29   Вызывает COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(SourceFactoryNode, UInterchangeDecalActorFactoryNode, DecalSize, FVector, Class)
```

<a id="sym-410562"></a>

## UInterchangeDecalActorFactoryNode::GetCustomSortOrder

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalActorFactoryNode.cpp, строка 33 · function

```
bool UInterchangeDecalActorFactoryNode::GetCustomSortOrder(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SortOrder, int32. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SortOrder, int32)
```

<a id="sym-410563"></a>

## UInterchangeDecalActorFactoryNode::SetCustomSortOrder

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalActorFactoryNode.cpp, строка 39 · function

```
bool UInterchangeDecalActorFactoryNode::SetCustomSortOrder(const int32 & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE_WITH_CUSTOM_CLASS с аргументами UInterchangeDecalActorFactoryNode, SortOrder, int32, UDecalComponent. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE_WITH_CUSTOM_CLASS(UInterchangeDecalActorFactoryNode, SortOrder, int32, UDecalComponent)
```

<a id="sym-410564"></a>

## UInterchangeDecalActorFactoryNode::GetCustomDecalSize

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalActorFactoryNode.cpp, строка 45 · function

```
bool UInterchangeDecalActorFactoryNode::GetCustomDecalSize(FVector & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами DecalSize, FVector. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(DecalSize, FVector)
```

<a id="sym-410565"></a>

## UInterchangeDecalActorFactoryNode::SetCustomDecalSize

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalActorFactoryNode.cpp, строка 51 · function

```
bool UInterchangeDecalActorFactoryNode::SetCustomDecalSize(const FVector & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE_WITH_CUSTOM_CLASS с аргументами UInterchangeDecalActorFactoryNode, DecalSize, FVector, UDecalComponent. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE_WITH_CUSTOM_CLASS(UInterchangeDecalActorFactoryNode, DecalSize, FVector, UDecalComponent)
```

<a id="sym-410566"></a>

## UInterchangeDecalActorFactoryNode::GetCustomDecalMaterialPathName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalActorFactoryNode.cpp, строка 57 · function

```
bool UInterchangeDecalActorFactoryNode::GetCustomDecalMaterialPathName(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами DecalMaterialPathName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(DecalMaterialPathName, FString)
```

<a id="sym-410567"></a>

## UInterchangeDecalActorFactoryNode::SetCustomDecalMaterialPathName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalActorFactoryNode.cpp, строка 63 · function

```
bool UInterchangeDecalActorFactoryNode::SetCustomDecalMaterialPathName(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами DecalMaterialPathName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DecalMaterialPathName, FString)
```

<a id="sym-410568"></a>

## UInterchangeDecalMaterialFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalMaterialFactoryNode.cpp, строка 8 · function

```
UClass * UInterchangeDecalMaterialFactoryNode::GetObjectClass() const
```

AST · строки 8–15

```
10 Ветка препроцессора — #if WITH_ENGINE
11   Возвращает UMaterialInstanceConstant::StaticClass()
12   Ветка препроцессора — #else
13     Возвращает nullptr
```

<a id="sym-410569"></a>

## UInterchangeDecalMaterialFactoryNode::GetCustomDiffuseTexturePath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalMaterialFactoryNode.cpp, строка 17 · function

```
bool UInterchangeDecalMaterialFactoryNode::GetCustomDiffuseTexturePath(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами DiffuseTexturePath, FString. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(DiffuseTexturePath, FString)
```

<a id="sym-410570"></a>

## UInterchangeDecalMaterialFactoryNode::SetCustomDiffuseTexturePath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalMaterialFactoryNode.cpp, строка 22 · function

```
bool UInterchangeDecalMaterialFactoryNode::SetCustomDiffuseTexturePath(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами DiffuseTexturePath, FString. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DiffuseTexturePath, FString)
```

<a id="sym-410571"></a>

## UInterchangeDecalMaterialFactoryNode::GetCustomNormalTexturePath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalMaterialFactoryNode.cpp, строка 27 · function

```
bool UInterchangeDecalMaterialFactoryNode::GetCustomNormalTexturePath(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами NormalTexturePath, FString. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(NormalTexturePath, FString)
```

<a id="sym-410572"></a>

## UInterchangeDecalMaterialFactoryNode::SetCustomNormalTexturePath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeDecalMaterialFactoryNode.cpp, строка 32 · function

```
bool UInterchangeDecalMaterialFactoryNode::SetCustomNormalTexturePath(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами NormalTexturePath, FString. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(NormalTexturePath, FString)
```

<a id="sym-410573"></a>

## FInterchangeFactoryNodesModule::StartupModule

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeFactoryNodesModule.cpp, строка 11 · prototype

```
void FInterchangeFactoryNodesModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-410574"></a>

## FInterchangeFactoryNodesModule::ShutdownModule

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeFactoryNodesModule.cpp, строка 12 · prototype

```
void FInterchangeFactoryNodesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0411.md#sym-410576)

<a id="sym-410575"></a>

## IMPLEMENT_MODULE

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeFactoryNodesModule.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FInterchangeFactoryNodesModule,InterchangeFactoryNodes)
```

Границы Ctags · строки 15–22

```
20 Пустое тело функции.
```

<a id="sym-410576"></a>

## FInterchangeFactoryNodesModule::ShutdownModule

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeFactoryNodesModule.cpp, строка 25 · function

```
void FInterchangeFactoryNodesModule::ShutdownModule()
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-410577"></a>

## UE::Interchange::FGeometryCacheNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 12 · function

```
const FAttributeKey & UE::Interchange::FGeometryCacheNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FAttributeKey AttributeKey(TEXT("__SceneNodeAnimationPayloadKeyUidMap__"));
15 Возвращает AttributeKey
```

<a id="sym-410578"></a>

## UInterchangeGeometryCacheFactoryNode::UInterchangeGeometryCacheFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 19 · function

```
UInterchangeGeometryCacheFactoryNode::UInterchangeGeometryCacheFactoryNode()
```

AST · строки 19–23

```
21 Вызывает SceneNodeAnimationPayloadKeyUidMap.Initialize(Attributes.ToSharedRef(), UE::Interchange::FGeometryCacheNodeStaticData::GetSceneNodeAnimationPayloadKeyUidMapKey().ToString())
22 Записывает в AssetClass значение nullptr
```

<a id="sym-410579"></a>

## UInterchangeGeometryCacheFactoryNode::InitializeGeometryCacheNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 25 · function

```
void UInterchangeGeometryCacheFactoryNode::InitializeGeometryCacheNode(const FString & UniqueID,const FString & DisplayLabel,const FString & InAssetClass,UInterchangeBaseNodeContainer * NodeContainer)
```

AST · строки 25–33

```
27 Записывает в bIsNodeClassInitialized значение false
28 Вызывает NodeContainer->SetupNode(this, UniqueID, DisplayLabel, EInterchangeNodeContainerType::FactoryData)
30 Объявляет — FString OperationName = GetTypeName() + TEXT(".SetAssetClassName");
31 Вызывает InterchangePrivateNodeBase::SetCustomAttribute<FString>(*Attributes, ClassNameAttributeKey, OperationName, InAssetClass)
32 Вызывает FillAssetClassFromAttribute()
```

<a id="sym-410580"></a>

## UInterchangeGeometryCacheFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 35 · function

```
FString UInterchangeGeometryCacheFactoryNode::GetTypeName() const
```

AST · строки 35–39

```
37 Объявляет — const FString TypeName = TEXT("GeometryCacheNode");
38 Возвращает TypeName
```

<a id="sym-410581"></a>

## UInterchangeGeometryCacheFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 41 · function

```
UClass * UInterchangeGeometryCacheFactoryNode::GetObjectClass() const
```

AST · строки 41–45

```
43 Вызывает ensure(bIsNodeClassInitialized)
44 Возвращает AssetClass.Get() != nullptr ? AssetClass.Get() : UGeometryCache::StaticClass()
```

<a id="sym-410582"></a>

## UInterchangeGeometryCacheFactoryNode::FillAssetClassFromAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 47 · function

```
void UInterchangeGeometryCacheFactoryNode::FillAssetClassFromAttribute()
```

AST · строки 47–59

```
49 Ветка препроцессора — #if WITH_ENGINE
50   Объявляет — FString OperationName = GetTypeName() + TEXT(".GetAssetClassName");
51   Объявляет — FString ClassName;
52   Вызывает InterchangePrivateNodeBase::GetCustomAttribute<FString>(*Attributes, ClassNameAttributeKey, OperationName, ClassName)
53   Если (ClassName.Equals(UGeometryCache::StaticClass()->GetName()))
55     Записывает в AssetClass значение UGeometryCache::StaticClass()
56     Записывает в bIsNodeClassInitialized значение true
```

<a id="sym-410583"></a>

## UInterchangeGeometryCacheFactoryNode::SetNodeClassFromClassAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 61 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetNodeClassFromClassAttribute()
```

AST · строки 61–68

```
63 Если (!bIsNodeClassInitialized)
65   Вызывает FillAssetClassFromAttribute()
67 Возвращает bIsNodeClassInitialized
```

<a id="sym-410584"></a>

## UInterchangeGeometryCacheFactoryNode::GetCustomFlattenTracks

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 70 · function

```
bool UInterchangeGeometryCacheFactoryNode::GetCustomFlattenTracks(bool & AttributeValue) const
```

AST с фрагментами · строки 70–73

```
72 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(FlattenTracks, bool)
72 Операция — ;
```

<a id="sym-410585"></a>

## UInterchangeGeometryCacheFactoryNode::SetCustomFlattenTracks

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 75 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetCustomFlattenTracks(const bool & AttributeValue)
```

AST с фрагментами · строки 75–78

```
77 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FlattenTracks, bool)
77 Операция — ;
```

<a id="sym-410586"></a>

## UInterchangeGeometryCacheFactoryNode::GetCustomPositionPrecision

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 80 · function

```
bool UInterchangeGeometryCacheFactoryNode::GetCustomPositionPrecision(float & AttributeValue) const
```

AST с фрагментами · строки 80–83

```
82 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(PositionPrecision, float)
82 Операция — ;
```

<a id="sym-410587"></a>

## UInterchangeGeometryCacheFactoryNode::SetCustomPositionPrecision

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 85 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetCustomPositionPrecision(const float & AttributeValue)
```

AST с фрагментами · строки 85–88

```
87 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(PositionPrecision, float)
87 Операция — ;
```

<a id="sym-410588"></a>

## UInterchangeGeometryCacheFactoryNode::GetCustomNumBitsForUVs

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 90 · function

```
bool UInterchangeGeometryCacheFactoryNode::GetCustomNumBitsForUVs(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами NumBitsForUVs, int32. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(NumBitsForUVs, int32)
```

<a id="sym-410589"></a>

## UInterchangeGeometryCacheFactoryNode::SetCustomNumBitsForUVs

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 95 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetCustomNumBitsForUVs(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами NumBitsForUVs, int32. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(NumBitsForUVs, int32)
```

<a id="sym-410590"></a>

## UInterchangeGeometryCacheFactoryNode::GetCustomStartFrame

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 100 · function

```
bool UInterchangeGeometryCacheFactoryNode::GetCustomStartFrame(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами StartFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(StartFrame, int32)
```

<a id="sym-410591"></a>

## UInterchangeGeometryCacheFactoryNode::SetCustomStartFrame

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 105 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetCustomStartFrame(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами StartFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(StartFrame, int32)
```

<a id="sym-410592"></a>

## UInterchangeGeometryCacheFactoryNode::GetCustomEndFrame

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 110 · function

```
bool UInterchangeGeometryCacheFactoryNode::GetCustomEndFrame(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами EndFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(EndFrame, int32)
```

<a id="sym-410593"></a>

## UInterchangeGeometryCacheFactoryNode::SetCustomEndFrame

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 115 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetCustomEndFrame(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами EndFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(EndFrame, int32)
```

<a id="sym-410594"></a>

## UInterchangeGeometryCacheFactoryNode::GetCustomMotionVectorsImport

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 120 · function

```
bool UInterchangeGeometryCacheFactoryNode::GetCustomMotionVectorsImport(EInterchangeMotionVectorsHandling & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами MotionVectors, EInterchangeMotionVectorsHandling. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(MotionVectors, EInterchangeMotionVectorsHandling)
```

<a id="sym-410595"></a>

## UInterchangeGeometryCacheFactoryNode::SetCustomMotionVectorsImport

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 125 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetCustomMotionVectorsImport(EInterchangeMotionVectorsHandling AttributeValue)
```

Текст тела в диапазоне Ctags · строки 125–128

```
127 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(MotionVectors, EInterchangeMotionVectorsHandling)
```

<a id="sym-410596"></a>

## UInterchangeGeometryCacheFactoryNode::GetCustomApplyConstantTopologyOptimization

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 130 · function

```
bool UInterchangeGeometryCacheFactoryNode::GetCustomApplyConstantTopologyOptimization(bool & AttributeValue) const
```

AST с фрагментами · строки 130–133

```
132 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ApplyConstantTopologyOptimization, bool)
132 Операция — ;
```

<a id="sym-410597"></a>

## UInterchangeGeometryCacheFactoryNode::SetCustomApplyConstantTopologyOptimization

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 135 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetCustomApplyConstantTopologyOptimization(const bool & AttributeValue)
```

AST с фрагментами · строки 135–138

```
137 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ApplyConstantTopologyOptimization, bool)
137 Операция — ;
```

<a id="sym-410598"></a>

## UInterchangeGeometryCacheFactoryNode::GetCustomStoreImportedVertexNumbers

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 140 · function

```
bool UInterchangeGeometryCacheFactoryNode::GetCustomStoreImportedVertexNumbers(bool & AttributeValue) const
```

AST с фрагментами · строки 140–143

```
142 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(StoreImportedVertexNumbers, bool)
142 Операция — ;
```

<a id="sym-410599"></a>

## UInterchangeGeometryCacheFactoryNode::SetCustomStoreImportedVertexNumbers

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 145 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetCustomStoreImportedVertexNumbers(const bool & AttributeValue)
```

AST с фрагментами · строки 145–148

```
147 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(StoreImportedVertexNumbers, bool)
147 Операция — ;
```

<a id="sym-410600"></a>

## UInterchangeGeometryCacheFactoryNode::GetCustomOptimizeIndexBuffers

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 150 · function

```
bool UInterchangeGeometryCacheFactoryNode::GetCustomOptimizeIndexBuffers(bool & AttributeValue) const
```

AST с фрагментами · строки 150–153

```
152 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(OptimizeIndexBuffers, bool)
152 Операция — ;
```

<a id="sym-410601"></a>

## UInterchangeGeometryCacheFactoryNode::SetCustomOptimizeIndexBuffers

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 155 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetCustomOptimizeIndexBuffers(const bool & AttributeValue)
```

AST с фрагментами · строки 155–158

```
157 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(OptimizeIndexBuffers, bool)
157 Операция — ;
```

<a id="sym-410602"></a>

## UInterchangeGeometryCacheFactoryNode::GetSceneNodeAnimationPayloadKeys

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 160 · function

```
void UInterchangeGeometryCacheFactoryNode::GetSceneNodeAnimationPayloadKeys(TMap<FString,FString> & OutSceneNodeAnimationPayloadKeyUids) const
```

AST · строки 160–163

```
162 Записывает в OutSceneNodeAnimationPayloadKeyUids значение SceneNodeAnimationPayloadKeyUidMap.ToMap()
```

<a id="sym-410603"></a>

## UInterchangeGeometryCacheFactoryNode::SetAnimationPayloadKeyForSceneNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGeometryCacheFactoryNode.cpp, строка 165 · function

```
bool UInterchangeGeometryCacheFactoryNode::SetAnimationPayloadKeyForSceneNodeUid(const FString & SceneNodeUid,const FString & InUniqueId)
```

Возвращает результат SceneNodeAnimationPayloadKeyUidMap.SetKeyValue с аргументами SceneNodeUid, InUniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает SceneNodeAnimationPayloadKeyUidMap.SetKeyValue(SceneNodeUid, InUniqueId)
```

<a id="sym-410604"></a>

## UInterchangeGroomBindingFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomBindingFactoryNode.cpp, строка 9 · function

```
FString UInterchangeGroomBindingFactoryNode::GetTypeName() const
```

AST · строки 9–13

```
11 Объявляет — const FString TypeName = TEXT("GroomBindingFactoryNode");
12 Возвращает TypeName
```

<a id="sym-410605"></a>

## UInterchangeGroomBindingFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomBindingFactoryNode.cpp, строка 15 · function

```
UClass * UInterchangeGroomBindingFactoryNode::GetObjectClass() const
```

Возвращает результат UGroomBindingAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UGroomBindingAsset::StaticClass()
```

<a id="sym-410606"></a>

## UInterchangeGroomBindingFactoryNode::GetNumInterpolationPoints

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomBindingFactoryNode.cpp, строка 20 · function

```
bool UInterchangeGroomBindingFactoryNode::GetNumInterpolationPoints(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами NumInterpolationPoints, int32. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(NumInterpolationPoints, int32)
```

<a id="sym-410607"></a>

## UInterchangeGroomBindingFactoryNode::SetNumInterpolationPoints

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomBindingFactoryNode.cpp, строка 25 · function

```
bool UInterchangeGroomBindingFactoryNode::SetNumInterpolationPoints(int32 AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами NumInterpolationPoints, int32. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(NumInterpolationPoints, int32)
```

<a id="sym-410608"></a>

## UInterchangeGroomCacheFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 9 · function

```
FString UInterchangeGroomCacheFactoryNode::GetTypeName() const
```

AST · строки 9–13

```
11 Объявляет — const FString TypeName = TEXT("GroomCacheFactoryNode");
12 Возвращает TypeName
```

<a id="sym-410609"></a>

## UInterchangeGroomCacheFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 15 · function

```
UClass * UInterchangeGroomCacheFactoryNode::GetObjectClass() const
```

Возвращает результат UGroomCache::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UGroomCache::StaticClass()
```

<a id="sym-410610"></a>

## UInterchangeGroomCacheFactoryNode::GetCustomStartFrame

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 20 · function

```
bool UInterchangeGroomCacheFactoryNode::GetCustomStartFrame(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами StartFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(StartFrame, int32)
```

<a id="sym-410611"></a>

## UInterchangeGroomCacheFactoryNode::SetCustomStartFrame

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 25 · function

```
bool UInterchangeGroomCacheFactoryNode::SetCustomStartFrame(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами StartFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(StartFrame, int32)
```

<a id="sym-410612"></a>

## UInterchangeGroomCacheFactoryNode::GetCustomEndFrame

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 30 · function

```
bool UInterchangeGroomCacheFactoryNode::GetCustomEndFrame(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами EndFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(EndFrame, int32)
```

<a id="sym-410613"></a>

## UInterchangeGroomCacheFactoryNode::SetCustomEndFrame

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 35 · function

```
bool UInterchangeGroomCacheFactoryNode::SetCustomEndFrame(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами EndFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(EndFrame, int32)
```

<a id="sym-410614"></a>

## UInterchangeGroomCacheFactoryNode::GetCustomNumFrames

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 40 · function

```
bool UInterchangeGroomCacheFactoryNode::GetCustomNumFrames(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами NumFrames, int32. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(NumFrames, int32)
```

<a id="sym-410615"></a>

## UInterchangeGroomCacheFactoryNode::SetCustomNumFrames

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 45 · function

```
bool UInterchangeGroomCacheFactoryNode::SetCustomNumFrames(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами NumFrames, int32. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(NumFrames, int32)
```

<a id="sym-410616"></a>

## UInterchangeGroomCacheFactoryNode::GetCustomFrameRate

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 50 · function

```
bool UInterchangeGroomCacheFactoryNode::GetCustomFrameRate(double & AttributeValue) const
```

AST с фрагментами · строки 50–53

```
52 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(FrameRate, double)
52 Операция — ;
```

<a id="sym-410617"></a>

## UInterchangeGroomCacheFactoryNode::SetCustomFrameRate

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 55 · function

```
bool UInterchangeGroomCacheFactoryNode::SetCustomFrameRate(const double & AttributeValue)
```

AST с фрагментами · строки 55–58

```
57 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FrameRate, double)
57 Операция — ;
```

<a id="sym-410618"></a>

## UInterchangeGroomCacheFactoryNode::GetCustomGroomCacheAttributes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 60 · function

```
bool UInterchangeGroomCacheFactoryNode::GetCustomGroomCacheAttributes(EInterchangeGroomCacheAttributes & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GroomCacheAttributes, EInterchangeGroomCacheAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GroomCacheAttributes, EInterchangeGroomCacheAttributes)
```

<a id="sym-410619"></a>

## UInterchangeGroomCacheFactoryNode::SetCustomGroomCacheAttributes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 65 · function

```
bool UInterchangeGroomCacheFactoryNode::SetCustomGroomCacheAttributes(const EInterchangeGroomCacheAttributes & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GroomCacheAttributes, EInterchangeGroomCacheAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GroomCacheAttributes, EInterchangeGroomCacheAttributes)
```

<a id="sym-410620"></a>

## UInterchangeGroomCacheFactoryNode::GetCustomGroomCacheImportType

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 70 · function

```
bool UInterchangeGroomCacheFactoryNode::GetCustomGroomCacheImportType(EInterchangeGroomCacheImportType & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ImportType, EInterchangeGroomCacheImportType. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ImportType, EInterchangeGroomCacheImportType)
```

<a id="sym-410621"></a>

## UInterchangeGroomCacheFactoryNode::SetCustomGroomCacheImportType

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 75 · function

```
bool UInterchangeGroomCacheFactoryNode::SetCustomGroomCacheImportType(const EInterchangeGroomCacheImportType & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ImportType, EInterchangeGroomCacheImportType. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ImportType, EInterchangeGroomCacheImportType)
```

<a id="sym-410622"></a>

## UInterchangeGroomCacheFactoryNode::GetCustomGroomAssetPath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 80 · function

```
bool UInterchangeGroomCacheFactoryNode::GetCustomGroomAssetPath(FSoftObjectPath & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GroomAssetPath, FSoftObjectPath. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GroomAssetPath, FSoftObjectPath)
```

<a id="sym-410623"></a>

## UInterchangeGroomCacheFactoryNode::SetCustomGroomAssetPath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomCacheFactoryNode.cpp, строка 85 · function

```
bool UInterchangeGroomCacheFactoryNode::SetCustomGroomAssetPath(const FSoftObjectPath & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GroomAssetPath, FSoftObjectPath. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GroomAssetPath, FSoftObjectPath)
```

<a id="sym-410624"></a>

## UInterchangeGroomComponentFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomComponentFactoryNode.cpp, строка 9 · function

```
FString UInterchangeGroomComponentFactoryNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "UInterchangeGroomComponentFactoryNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает TEXT("UInterchangeGroomComponentFactoryNode")
```

<a id="sym-410625"></a>

## UInterchangeGroomComponentFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomComponentFactoryNode.cpp, строка 14 · function

```
UClass * UInterchangeGroomComponentFactoryNode::GetObjectClass() const
```

Возвращает результат UGroomComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UGroomComponent::StaticClass()
```

<a id="sym-410626"></a>

## UInterchangeGroomComponentFactoryNode::GetGroomDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomComponentFactoryNode.cpp, строка 19 · function

```
bool UInterchangeGroomComponentFactoryNode::GetGroomDependencyUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GroomUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GroomUid, FString)
```

<a id="sym-410627"></a>

## UInterchangeGroomComponentFactoryNode::SetGroomDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomComponentFactoryNode.cpp, строка 24 · function

```
bool UInterchangeGroomComponentFactoryNode::SetGroomDependencyUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GroomUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GroomUid, FString)
```

<a id="sym-410628"></a>

## UInterchangeGroomComponentFactoryNode::GetGroomBindingDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomComponentFactoryNode.cpp, строка 29 · function

```
bool UInterchangeGroomComponentFactoryNode::GetGroomBindingDependencyUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GroomBindingUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GroomBindingUid, FString)
```

<a id="sym-410629"></a>

## UInterchangeGroomComponentFactoryNode::SetGroomBindingDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomComponentFactoryNode.cpp, строка 34 · function

```
bool UInterchangeGroomComponentFactoryNode::SetGroomBindingDependencyUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GroomBindingUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GroomBindingUid, FString)
```

<a id="sym-410630"></a>

## UInterchangeGroomFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomFactoryNode.cpp, строка 10 · function

```
FString UInterchangeGroomFactoryNode::GetTypeName() const
```

AST · строки 10–14

```
12 Объявляет — const FString TypeName = TEXT("GroomFactoryNode");
13 Возвращает TypeName
```

<a id="sym-410631"></a>

## UInterchangeGroomFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomFactoryNode.cpp, строка 16 · function

```
UClass * UInterchangeGroomFactoryNode::GetObjectClass() const
```

Возвращает результат UGroomAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UGroomAsset::StaticClass()
```

<a id="sym-410632"></a>

## UInterchangeGroomFactoryNode::GetCustomGroupInterpolationSettings

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomFactoryNode.cpp, строка 29 · function

```
bool UInterchangeGroomFactoryNode::GetCustomGroupInterpolationSettings(FHairGroupsInterpolation & AttributeValue) const
```

AST с фрагментами · строки 29–43

```
31 Фрагмент с неоднозначным синтаксисом — GET_ATTRIBUTE(DecimationSettings, CurveDecimation, float)
31 Операция — ;
32 Фрагмент с неоднозначным синтаксисом — GET_ATTRIBUTE(DecimationSettings, VertexDecimation, float)
32 Операция — ;
33 Вызывает GET_ATTRIBUTE(InterpolationSettings, GuideType, EGroomGuideType)
34 Фрагмент с неоднозначным синтаксисом — GET_ATTRIBUTE(InterpolationSettings, HairToGuideDensity, float)
34 Операция — ;
35 Вызывает GET_ATTRIBUTE(InterpolationSettings, RiggedGuideNumCurves, int32)
36 Вызывает GET_ATTRIBUTE(InterpolationSettings, RiggedGuideNumPoints, int32)
37 Вызывает GET_ATTRIBUTE(InterpolationSettings, InterpolationQuality, EHairInterpolationQuality)
38 Вызывает GET_ATTRIBUTE(InterpolationSettings, InterpolationDistance, EHairInterpolationWeight)
39 Фрагмент с неоднозначным синтаксисом — GET_ATTRIBUTE(InterpolationSettings, bRandomizeGuide, bool)
39 Операция — ;
40 Фрагмент с неоднозначным синтаксисом — GET_ATTRIBUTE(InterpolationSettings, bUseUniqueGuide, bool)
40 Операция — ;
42 Возвращает true
```

<a id="sym-410633"></a>

## UInterchangeGroomFactoryNode::SetCustomGroupInterpolationSettings

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeGroomFactoryNode.cpp, строка 45 · function

```
bool UInterchangeGroomFactoryNode::SetCustomGroupInterpolationSettings(const FHairGroupsInterpolation & AttributeValue)
```

AST с фрагментами · строки 45–59

```
47 Фрагмент с неоднозначным синтаксисом — SET_ATTRIBUTE(DecimationSettings, CurveDecimation, float)
47 Операция — ;
48 Фрагмент с неоднозначным синтаксисом — SET_ATTRIBUTE(DecimationSettings, VertexDecimation, float)
48 Операция — ;
49 Вызывает SET_ATTRIBUTE(InterpolationSettings, GuideType, EGroomGuideType)
50 Фрагмент с неоднозначным синтаксисом — SET_ATTRIBUTE(InterpolationSettings, HairToGuideDensity, float)
50 Операция — ;
51 Вызывает SET_ATTRIBUTE(InterpolationSettings, RiggedGuideNumCurves, int32)
52 Вызывает SET_ATTRIBUTE(InterpolationSettings, RiggedGuideNumPoints, int32)
53 Вызывает SET_ATTRIBUTE(InterpolationSettings, InterpolationQuality, EHairInterpolationQuality)
54 Вызывает SET_ATTRIBUTE(InterpolationSettings, InterpolationDistance, EHairInterpolationWeight)
55 Фрагмент с неоднозначным синтаксисом — SET_ATTRIBUTE(InterpolationSettings, bRandomizeGuide, bool)
55 Операция — ;
56 Фрагмент с неоднозначным синтаксисом — SET_ATTRIBUTE(InterpolationSettings, bUseUniqueGuide, bool)
56 Операция — ;
58 Возвращает true
```

<a id="sym-410634"></a>

## UInterchangeHeterogeneousVolumeActorFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeHeterogeneousVolumeActorFactoryNode.cpp, строка 9 · function

```
UClass * UInterchangeHeterogeneousVolumeActorFactoryNode::GetObjectClass() const
```

AST · строки 9–16

```
11 Ветка препроцессора — #if WITH_ENGINE
12   Возвращает AHeterogeneousVolume::StaticClass()
13   Ветка препроцессора — #else
14     Возвращает nullptr
```

<a id="sym-410635"></a>

## UInterchangeHeterogeneousVolumeActorFactoryNode::GetCustomVolumetricMaterialUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeHeterogeneousVolumeActorFactoryNode.cpp, строка 18 · function

```
bool UInterchangeHeterogeneousVolumeActorFactoryNode::GetCustomVolumetricMaterialUid(FString & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 18–21

```
20 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(MaterialDependency, FString)
```

<a id="sym-410636"></a>

## UInterchangeHeterogeneousVolumeActorFactoryNode::SetCustomVolumetricMaterialUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeHeterogeneousVolumeActorFactoryNode.cpp, строка 23 · function

```
bool UInterchangeHeterogeneousVolumeActorFactoryNode::SetCustomVolumetricMaterialUid(const FString & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 23–26

```
25 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(MaterialDependency, FString)
```

<a id="sym-410637"></a>

## UInterchangeLevelFactoryNode::UInterchangeLevelFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 11 · function

```
UInterchangeLevelFactoryNode::UInterchangeLevelFactoryNode()
```

AST · строки 11–14

```
13 Вызывает CustomActorFactoryNodeUids.Initialize(Attributes, TEXT("ActorFactoryNodeUids"))
```

<a id="sym-410638"></a>

## UInterchangeLevelFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 16 · function

```
UClass * UInterchangeLevelFactoryNode::GetObjectClass() const
```

Возвращает результат UWorld::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UWorld::StaticClass()
```

<a id="sym-410639"></a>

## UInterchangeLevelFactoryNode::GetCustomActorFactoryNodeUidCount

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 21 · function

```
int32 UInterchangeLevelFactoryNode::GetCustomActorFactoryNodeUidCount() const
```

Возвращает результат CustomActorFactoryNodeUids.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает CustomActorFactoryNodeUids.GetCount()
```

<a id="sym-410640"></a>

## UInterchangeLevelFactoryNode::GetCustomActorFactoryNodeUids

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 26 · function

```
void UInterchangeLevelFactoryNode::GetCustomActorFactoryNodeUids(TArray<FString> & OutActorFactoryNodeUids) const
```

Передаёт управление CustomActorFactoryNodeUids.GetItems с аргументами OutActorFactoryNodeUids. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает CustomActorFactoryNodeUids.GetItems(OutActorFactoryNodeUids)
```

<a id="sym-410641"></a>

## UInterchangeLevelFactoryNode::GetCustomActorFactoryNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 31 · function

```
void UInterchangeLevelFactoryNode::GetCustomActorFactoryNodeUid(const int32 Index,FString & OutActorFactoryNodeUid) const
```

Передаёт управление CustomActorFactoryNodeUids.GetItem с аргументами Index, OutActorFactoryNodeUid. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает CustomActorFactoryNodeUids.GetItem(Index, OutActorFactoryNodeUid)
```

<a id="sym-410642"></a>

## UInterchangeLevelFactoryNode::AddCustomActorFactoryNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 36 · function

```
bool UInterchangeLevelFactoryNode::AddCustomActorFactoryNodeUid(const FString & ActorFactoryNodeUid)
```

Возвращает результат CustomActorFactoryNodeUids.AddItem с аргументами ActorFactoryNodeUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает CustomActorFactoryNodeUids.AddItem(ActorFactoryNodeUid)
```

<a id="sym-410643"></a>

## UInterchangeLevelFactoryNode::RemoveCustomActorFactoryNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 41 · function

```
bool UInterchangeLevelFactoryNode::RemoveCustomActorFactoryNodeUid(const FString & ActorFactoryNodeUid)
```

Возвращает результат CustomActorFactoryNodeUids.RemoveItem с аргументами ActorFactoryNodeUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает CustomActorFactoryNodeUids.RemoveItem(ActorFactoryNodeUid)
```

<a id="sym-410644"></a>

## UInterchangeLevelFactoryNode::GetCustomSceneImportAssetFactoryNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 46 · function

```
bool UInterchangeLevelFactoryNode::GetCustomSceneImportAssetFactoryNodeUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SceneImportAssetFactoryNodeUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SceneImportAssetFactoryNodeUid, FString)
```

<a id="sym-410645"></a>

## UInterchangeLevelFactoryNode::SetCustomSceneImportAssetFactoryNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 51 · function

```
bool UInterchangeLevelFactoryNode::SetCustomSceneImportAssetFactoryNodeUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами SceneImportAssetFactoryNodeUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SceneImportAssetFactoryNodeUid, FString)
```

<a id="sym-410646"></a>

## UInterchangeLevelFactoryNode::GetCustomShouldCreateLevel

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 56 · function

```
bool UInterchangeLevelFactoryNode::GetCustomShouldCreateLevel(bool & AttributeValue) const
```

AST с фрагментами · строки 56–59

```
58 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ShouldCreateLevel, bool)
58 Операция — ;
```

<a id="sym-410647"></a>

## UInterchangeLevelFactoryNode::SetCustomShouldCreateLevel

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 61 · function

```
bool UInterchangeLevelFactoryNode::SetCustomShouldCreateLevel(const bool & AttributeValue)
```

AST с фрагментами · строки 61–64

```
63 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ShouldCreateLevel, bool)
63 Операция — ;
```

<a id="sym-410648"></a>

## UInterchangeLevelFactoryNode::GetCustomCreateWorldPartitionLevel

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 66 · function

```
bool UInterchangeLevelFactoryNode::GetCustomCreateWorldPartitionLevel(bool & AttributeValue) const
```

AST с фрагментами · строки 66–69

```
68 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(CreateWorldPartitionLevel, bool)
68 Операция — ;
```

<a id="sym-410649"></a>

## UInterchangeLevelFactoryNode::SetCustomCreateWorldPartitionLevel

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelFactoryNode.cpp, строка 71 · function

```
bool UInterchangeLevelFactoryNode::SetCustomCreateWorldPartitionLevel(const bool & AttributeValue)
```

AST с фрагментами · строки 71–74

```
73 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(CreateWorldPartitionLevel, bool)
73 Операция — ;
```

<a id="sym-410650"></a>

## UInterchangeLevelInstanceActorFactoryNode::GetCustomLevelReference

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelInstanceActorFactoryNode.cpp, строка 7 · function

```
bool UInterchangeLevelInstanceActorFactoryNode::GetCustomLevelReference(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами LevelReference, FString. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(LevelReference, FString)
```

<a id="sym-410651"></a>

## UInterchangeLevelInstanceActorFactoryNode::SetCustomLevelReference

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelInstanceActorFactoryNode.cpp, строка 12 · function

```
bool UInterchangeLevelInstanceActorFactoryNode::SetCustomLevelReference(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами LevelReference, FString. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LevelReference, FString)
```

<a id="sym-410652"></a>

## UInterchangeLevelSequenceFactoryNode::UInterchangeLevelSequenceFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelSequenceFactoryNode.cpp, строка 9 · function

```
UInterchangeLevelSequenceFactoryNode::UInterchangeLevelSequenceFactoryNode()
```

AST · строки 9–12

```
11 Вызывает CustomAnimationTrackUids.Initialize(Attributes, TEXT("AnimationTrackUids"))
```

<a id="sym-410653"></a>

## UInterchangeLevelSequenceFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelSequenceFactoryNode.cpp, строка 14 · function

```
UClass * UInterchangeLevelSequenceFactoryNode::GetObjectClass() const
```

Возвращает результат ULevelSequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает ULevelSequence::StaticClass()
```

<a id="sym-410654"></a>

## UInterchangeLevelSequenceFactoryNode::GetCustomAnimationTrackUidCount

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelSequenceFactoryNode.cpp, строка 19 · function

```
int32 UInterchangeLevelSequenceFactoryNode::GetCustomAnimationTrackUidCount() const
```

Возвращает результат CustomAnimationTrackUids.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает CustomAnimationTrackUids.GetCount()
```

<a id="sym-410655"></a>

## UInterchangeLevelSequenceFactoryNode::GetCustomAnimationTrackUids

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelSequenceFactoryNode.cpp, строка 24 · function

```
void UInterchangeLevelSequenceFactoryNode::GetCustomAnimationTrackUids(TArray<FString> & OutAnimationTrackUids) const
```

Передаёт управление CustomAnimationTrackUids.GetItems с аргументами OutAnimationTrackUids. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает CustomAnimationTrackUids.GetItems(OutAnimationTrackUids)
```

<a id="sym-410656"></a>

## UInterchangeLevelSequenceFactoryNode::GetCustomAnimationTrackUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelSequenceFactoryNode.cpp, строка 29 · function

```
void UInterchangeLevelSequenceFactoryNode::GetCustomAnimationTrackUid(const int32 Index,FString & OutAnimationTrackUid) const
```

Передаёт управление CustomAnimationTrackUids.GetItem с аргументами Index, OutAnimationTrackUid. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает CustomAnimationTrackUids.GetItem(Index, OutAnimationTrackUid)
```

<a id="sym-410657"></a>

## UInterchangeLevelSequenceFactoryNode::AddCustomAnimationTrackUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelSequenceFactoryNode.cpp, строка 34 · function

```
bool UInterchangeLevelSequenceFactoryNode::AddCustomAnimationTrackUid(const FString & AnimationTrackUid)
```

Возвращает результат CustomAnimationTrackUids.AddItem с аргументами AnimationTrackUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает CustomAnimationTrackUids.AddItem(AnimationTrackUid)
```

<a id="sym-410658"></a>

## UInterchangeLevelSequenceFactoryNode::RemoveCustomAnimationTrackUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelSequenceFactoryNode.cpp, строка 39 · function

```
bool UInterchangeLevelSequenceFactoryNode::RemoveCustomAnimationTrackUid(const FString & AnimationTrackUid)
```

Возвращает результат CustomAnimationTrackUids.RemoveItem с аргументами AnimationTrackUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает CustomAnimationTrackUids.RemoveItem(AnimationTrackUid)
```

<a id="sym-410659"></a>

## UInterchangeLevelSequenceFactoryNode::GetCustomFrameRate

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelSequenceFactoryNode.cpp, строка 44 · function

```
bool UInterchangeLevelSequenceFactoryNode::GetCustomFrameRate(float & AttributeValue) const
```

AST с фрагментами · строки 44–47

```
46 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(FrameRate, float)
46 Операция — ;
```

<a id="sym-410660"></a>

## UInterchangeLevelSequenceFactoryNode::SetCustomFrameRate

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLevelSequenceFactoryNode.cpp, строка 49 · function

```
bool UInterchangeLevelSequenceFactoryNode::SetCustomFrameRate(const float & AttributeValue)
```

AST с фрагментами · строки 49–52

```
51 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FrameRate, float)
51 Операция — ;
```

<a id="sym-410661"></a>

## UInterchangeBaseLightFactoryNode::GetCustomLightColor

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 12 · function

```
bool UInterchangeBaseLightFactoryNode::GetCustomLightColor(FColor & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 12–15

```
14 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightColor, FColor)
```

<a id="sym-410662"></a>

## UInterchangeBaseLightFactoryNode::SetCustomLightColor

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 17 · function

```
bool UInterchangeBaseLightFactoryNode::SetCustomLightColor(const FColor & AttributeValue,bool bAddApplyDelegate)
```

Текст тела в диапазоне Ctags · строки 17–20

```
19 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeBaseLightFactoryNode, LightColor, FColor, ULightComponentBase)
```

<a id="sym-410663"></a>

## UInterchangeBaseLightFactoryNode::GetCustomIntensity

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 22 · function

```
bool UInterchangeBaseLightFactoryNode::GetCustomIntensity(float & AttributeValue) const
```

AST с фрагментами · строки 22–25

```
24 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(Intensity, float)
```

<a id="sym-410664"></a>

## UInterchangeBaseLightFactoryNode::SetCustomIntensity

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 27 · function

```
bool UInterchangeBaseLightFactoryNode::SetCustomIntensity(float AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 27–30

```
29 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeBaseLightFactoryNode, Intensity, float, ULightComponentBase)
```

<a id="sym-410665"></a>

## UInterchangeBaseLightFactoryNode::GetCustomTemperature

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 32 · function

```
bool UInterchangeBaseLightFactoryNode::GetCustomTemperature(float & AttributeValue) const
```

AST с фрагментами · строки 32–35

```
34 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(Temperature, float)
```

<a id="sym-410666"></a>

## UInterchangeBaseLightFactoryNode::SetCustomTemperature

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 37 · function

```
bool UInterchangeBaseLightFactoryNode::SetCustomTemperature(float AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 37–40

```
39 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeBaseLightFactoryNode, Temperature, float, ULightComponent)
```

<a id="sym-410667"></a>

## UInterchangeBaseLightFactoryNode::GetCustomUseTemperature

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 42 · function

```
bool UInterchangeBaseLightFactoryNode::GetCustomUseTemperature(bool & AttributeValue) const
```

AST с фрагментами · строки 42–45

```
44 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(bUseTemperature, bool)
```

<a id="sym-410668"></a>

## UInterchangeBaseLightFactoryNode::SetCustomUseTemperature

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 47 · function

```
bool UInterchangeBaseLightFactoryNode::SetCustomUseTemperature(bool AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 47–50

```
49 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeBaseLightFactoryNode, bUseTemperature, bool, ULightComponent)
```

<a id="sym-410669"></a>

## UInterchangeBaseLightFactoryNode::CopyWithObject

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 52 · function

```
void UInterchangeBaseLightFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 52–63

```
54 Вызывает Super::CopyWithObject(SourceNode, Object)
56 Если (const UInterchangeBaseLightFactoryNode* LightFactoryNode = Cast<UInterchangeBaseLightFactoryNode>(SourceNode))
58   Вызывает COPY_NODE_DELEGATES(LightFactoryNode, LightColor, FColor, ULightComponentBase)
59   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES(LightFactoryNode, Intensity, float, ULightComponentBase) COPY_NODE_DELEGATES(LightFactoryNode, Temperature, float, ULightComponent) COPY_NODE_DELEGATES(LightFactoryNode, bUseTemperature, bool, ULightComponent)
```

<a id="sym-410670"></a>

## UInterchangeBaseLightFactoryNode::OnRestoreAllCustomAttributeDelegates

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 65 · function

```
void UInterchangeBaseLightFactoryNode::OnRestoreAllCustomAttributeDelegates()
```

AST с фрагментами · строки 65–72

```
67 Вызывает Super::OnRestoreAllCustomAttributeDelegates()
68 Вызывает REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(LightColor, FColor)
69 Фрагмент с неоднозначным синтаксисом — REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(Intensity, float)
69 Операция — ;
70 Фрагмент с неоднозначным синтаксисом — REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(Temperature, float)
70 Операция — ;
71 Вызывает REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE_EXPLICIT(Macro_CustombUseTemperatureKey.Key, GetCustomUseTemperature, SetCustomUseTemperature, bool)
```

<a id="sym-410671"></a>

## UInterchangeDirectionalLightFactoryNode::GetCustomLightSourceAngle

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 74 · function

```
bool UInterchangeDirectionalLightFactoryNode::GetCustomLightSourceAngle(float & AttributeValue) const
```

AST с фрагментами · строки 74–77

```
76 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightSourceAngle, float)
```

<a id="sym-410672"></a>

## UInterchangeDirectionalLightFactoryNode::SetCustomLightSourceAngle

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 79 · function

```
bool UInterchangeDirectionalLightFactoryNode::SetCustomLightSourceAngle(float AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 79–82

```
81 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDirectionalLightFactoryNode, LightSourceAngle, float, UDirectionalLightComponent)
```

<a id="sym-410673"></a>

## UInterchangeDirectionalLightFactoryNode::CopyWithObject

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 84 · function

```
void UInterchangeDirectionalLightFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 84–92

```
86 Вызывает Super::CopyWithObject(SourceNode, Object)
88 Если (const UInterchangeDirectionalLightFactoryNode* LightFactoryNode = Cast<UInterchangeDirectionalLightFactoryNode>(SourceNode))
90   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES(LightFactoryNode, LightSourceAngle, float, UDirectionalLightComponent)
```

<a id="sym-410674"></a>

## UInterchangeDirectionalLightFactoryNode::OnRestoreAllCustomAttributeDelegates

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 94 · function

```
void UInterchangeDirectionalLightFactoryNode::OnRestoreAllCustomAttributeDelegates()
```

AST с фрагментами · строки 94–98

```
96 Вызывает Super::OnRestoreAllCustomAttributeDelegates()
97 Фрагмент с неоднозначным синтаксисом — REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(LightSourceAngle, float)
97 Операция — ;
```

<a id="sym-410675"></a>

## UInterchangeLightFactoryNode::GetCustomIntensityUnits

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 100 · function

```
bool UInterchangeLightFactoryNode::GetCustomIntensityUnits(ELightUnits & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 100–103

```
102 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(IntensityUnits, ELightUnits)
```

<a id="sym-410676"></a>

## UInterchangeLightFactoryNode::SetCustomIntensityUnits

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 105 · function

```
bool UInterchangeLightFactoryNode::SetCustomIntensityUnits(ELightUnits AttributeValue,bool bAddApplyDelegate)
```

Текст тела в диапазоне Ctags · строки 105–108

```
107 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeLightFactoryNode, IntensityUnits, ELightUnits, ULocalLightComponent)
```

<a id="sym-410677"></a>

## UInterchangeLightFactoryNode::GetCustomAttenuationRadius

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 110 · function

```
bool UInterchangeLightFactoryNode::GetCustomAttenuationRadius(float & AttributeValue) const
```

AST с фрагментами · строки 110–113

```
112 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AttenuationRadius, float)
```

<a id="sym-410678"></a>

## UInterchangeLightFactoryNode::SetCustomAttenuationRadius

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 115 · function

```
bool UInterchangeLightFactoryNode::SetCustomAttenuationRadius(float AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 115–118

```
117 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeLightFactoryNode, AttenuationRadius, float, ULocalLightComponent)
```

<a id="sym-410679"></a>

## UInterchangeLightFactoryNode::GetCustomIESTexture

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 120 · function

```
bool UInterchangeLightFactoryNode::GetCustomIESTexture(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами IESTexture, FString. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(IESTexture, FString)
```

<a id="sym-410680"></a>

## UInterchangeLightFactoryNode::SetCustomIESTexture

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 125 · function

```
bool UInterchangeLightFactoryNode::SetCustomIESTexture(const FString & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 125–128

```
127 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(IESTexture, FString)
```

<a id="sym-410681"></a>

## UInterchangeLightFactoryNode::GetCustomUseIESBrightness

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 130 · function

```
bool UInterchangeLightFactoryNode::GetCustomUseIESBrightness(bool & AttributeValue) const
```

AST с фрагментами · строки 130–133

```
132 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(UseIESBrightness, bool)
132 Операция — ;
```

<a id="sym-410682"></a>

## UInterchangeLightFactoryNode::SetCustomUseIESBrightness

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 135 · function

```
bool UInterchangeLightFactoryNode::SetCustomUseIESBrightness(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 135–138

```
137 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(UseIESBrightness, bool)
137 Операция — ;
```

<a id="sym-410683"></a>

## UInterchangeLightFactoryNode::GetCustomIESBrightnessScale

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 140 · function

```
bool UInterchangeLightFactoryNode::GetCustomIESBrightnessScale(float & AttributeValue) const
```

AST с фрагментами · строки 140–143

```
142 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(IESBrightnessScale, float)
142 Операция — ;
```

<a id="sym-410684"></a>

## UInterchangeLightFactoryNode::SetCustomIESBrightnessScale

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 145 · function

```
bool UInterchangeLightFactoryNode::SetCustomIESBrightnessScale(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 145–148

```
147 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(IESBrightnessScale, float)
147 Операция — ;
```

<a id="sym-410685"></a>

## UInterchangeLightFactoryNode::GetCustomRotation

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 150 · function

```
bool UInterchangeLightFactoryNode::GetCustomRotation(FRotator & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Rotation, FRotator. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Rotation, FRotator)
```

<a id="sym-410686"></a>

## UInterchangeLightFactoryNode::SetCustomRotation

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 155 · function

```
bool UInterchangeLightFactoryNode::SetCustomRotation(const FRotator & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами Rotation, FRotator. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Rotation, FRotator)
```

<a id="sym-410687"></a>

## UInterchangeLightFactoryNode::CopyWithObject

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 160 · function

```
void UInterchangeLightFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 160–169

```
162 Вызывает Super::CopyWithObject(SourceNode, Object)
164 Если (const UInterchangeLightFactoryNode* LightFactoryNode = Cast<UInterchangeLightFactoryNode>(SourceNode))
166   Вызывает COPY_NODE_DELEGATES(LightFactoryNode, IntensityUnits, ELightUnits, ULocalLightComponent)
167   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES(LightFactoryNode, AttenuationRadius, float, ULocalLightComponent)
```

<a id="sym-410688"></a>

## UInterchangeLightFactoryNode::OnRestoreAllCustomAttributeDelegates

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 171 · function

```
void UInterchangeLightFactoryNode::OnRestoreAllCustomAttributeDelegates()
```

AST с фрагментами · строки 171–177

```
173 Вызывает Super::OnRestoreAllCustomAttributeDelegates()
174 Вызывает REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(IntensityUnits, ELightUnits)
175 Фрагмент с неоднозначным синтаксисом — REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(AttenuationRadius, float) REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(UseIESBrightness, bool)
```

<a id="sym-410689"></a>

## UInterchangePointLightFactoryNode::GetCustomUseInverseSquaredFalloff

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 179 · function

```
bool UInterchangePointLightFactoryNode::GetCustomUseInverseSquaredFalloff(bool & AttributeValue) const
```

AST с фрагментами · строки 179–182

```
181 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(bUseInverseSquaredFalloff, bool)
```

<a id="sym-410690"></a>

## UInterchangePointLightFactoryNode::SetCustomUseInverseSquaredFalloff

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 184 · function

```
bool UInterchangePointLightFactoryNode::SetCustomUseInverseSquaredFalloff(bool AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 184–187

```
186 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangePointLightFactoryNode, bUseInverseSquaredFalloff, bool, UPointLightComponent)
```

<a id="sym-410691"></a>

## UInterchangePointLightFactoryNode::GetCustomLightFalloffExponent

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 189 · function

```
bool UInterchangePointLightFactoryNode::GetCustomLightFalloffExponent(float & AttributeValue) const
```

AST с фрагментами · строки 189–192

```
191 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightFalloffExponent, float)
```

<a id="sym-410692"></a>

## UInterchangePointLightFactoryNode::SetCustomLightFalloffExponent

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 194 · function

```
bool UInterchangePointLightFactoryNode::SetCustomLightFalloffExponent(float AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 194–197

```
196 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangePointLightFactoryNode, LightFalloffExponent, float, UPointLightComponent)
```

<a id="sym-410693"></a>

## UInterchangePointLightFactoryNode::GetCustomSourceRadius

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 199 · function

```
bool UInterchangePointLightFactoryNode::GetCustomSourceRadius(float & AttributeValue) const
```

AST с фрагментами · строки 199–202

```
201 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceRadius, float)
```

<a id="sym-410694"></a>

## UInterchangePointLightFactoryNode::SetCustomSourceRadius

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 204 · function

```
bool UInterchangePointLightFactoryNode::SetCustomSourceRadius(float AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 204–207

```
206 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangePointLightFactoryNode, SourceRadius, float, UPointLightComponent)
```

<a id="sym-410695"></a>

## UInterchangePointLightFactoryNode::CopyWithObject

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 209 · function

```
void UInterchangePointLightFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 209–219

```
211 Вызывает Super::CopyWithObject(SourceNode, Object)
213 Если (const UInterchangePointLightFactoryNode* LightFactoryNode = Cast<UInterchangePointLightFactoryNode>(SourceNode))
215   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES(LightFactoryNode, bUseInverseSquaredFalloff, bool, UPointLightComponent) COPY_NODE_DELEGATES(LightFactoryNode, LightFalloffExponent, float, UPointLightComponent) COPY_NODE_DELEGATES(LightFactoryNode, SourceRadius, float, UPointLightComponent)
```

<a id="sym-410696"></a>

## UInterchangeSpotLightFactoryNode::GetCustomInnerConeAngle

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 221 · function

```
bool UInterchangeSpotLightFactoryNode::GetCustomInnerConeAngle(float & AttributeValue) const
```

AST с фрагментами · строки 221–224

```
223 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(InnerConeAngle, float)
```

<a id="sym-410697"></a>

## UInterchangeSpotLightFactoryNode::SetCustomInnerConeAngle

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 226 · function

```
bool UInterchangeSpotLightFactoryNode::SetCustomInnerConeAngle(float AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 226–229

```
228 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeSpotLightFactoryNode, InnerConeAngle, float, USpotLightComponent)
```

<a id="sym-410698"></a>

## UInterchangeSpotLightFactoryNode::GetCustomOuterConeAngle

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 231 · function

```
bool UInterchangeSpotLightFactoryNode::GetCustomOuterConeAngle(float & AttributeValue) const
```

AST с фрагментами · строки 231–234

```
233 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(OuterConeAngle, float)
```

<a id="sym-410699"></a>

## UInterchangeSpotLightFactoryNode::SetCustomOuterConeAngle

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 236 · function

```
bool UInterchangeSpotLightFactoryNode::SetCustomOuterConeAngle(float AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 236–239

```
238 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeSpotLightFactoryNode, OuterConeAngle, float, USpotLightComponent)
```

<a id="sym-410700"></a>

## UInterchangeSpotLightFactoryNode::CopyWithObject

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 241 · function

```
void UInterchangeSpotLightFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 241–250

```
243 Вызывает Super::CopyWithObject(SourceNode, Object)
245 Если (const UInterchangeSpotLightFactoryNode* LightFactoryNode = Cast<UInterchangeSpotLightFactoryNode>(SourceNode))
247   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES(LightFactoryNode, InnerConeAngle, float, USpotLightComponent) COPY_NODE_DELEGATES(LightFactoryNode, OuterConeAngle, float, USpotLightComponent)
```

<a id="sym-410701"></a>

## UInterchangeRectLightFactoryNode::GetCustomSourceWidth

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 252 · function

```
bool UInterchangeRectLightFactoryNode::GetCustomSourceWidth(float & AttributeValue) const
```

AST с фрагментами · строки 252–255

```
254 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceWidth, float)
```

<a id="sym-410702"></a>

## UInterchangeRectLightFactoryNode::SetCustomSourceWidth

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 257 · function

```
bool UInterchangeRectLightFactoryNode::SetCustomSourceWidth(float AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 257–260

```
259 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeRectLightFactoryNode, SourceWidth, float, URectLightComponent)
```

<a id="sym-410703"></a>

## UInterchangeRectLightFactoryNode::GetCustomSourceHeight

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 262 · function

```
bool UInterchangeRectLightFactoryNode::GetCustomSourceHeight(float & AttributeValue) const
```

AST с фрагментами · строки 262–265

```
264 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceHeight, float)
```

<a id="sym-410704"></a>

## UInterchangeRectLightFactoryNode::SetCustomSourceHeight

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 267 · function

```
bool UInterchangeRectLightFactoryNode::SetCustomSourceHeight(float AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 267–270

```
269 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeRectLightFactoryNode, SourceHeight, float, URectLightComponent)
```

<a id="sym-410705"></a>

## UInterchangeRectLightFactoryNode::CopyWithObject

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 272 · function

```
void UInterchangeRectLightFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 272–281

```
274 Вызывает Super::CopyWithObject(SourceNode, Object)
276 Если (const UInterchangeRectLightFactoryNode* LightFactoryNode = Cast<UInterchangeRectLightFactoryNode>(SourceNode))
278   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES(LightFactoryNode, SourceWidth, float, URectLightComponent) COPY_NODE_DELEGATES(LightFactoryNode, SourceHeight, float, URectLightComponent)
```

<a id="sym-410706"></a>

## UInterchangeRectLightFactoryNode::OnRestoreAllCustomAttributeDelegates

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 283 · function

```
void UInterchangeRectLightFactoryNode::OnRestoreAllCustomAttributeDelegates()
```

AST с фрагментами · строки 283–289

```
285 Вызывает Super::OnRestoreAllCustomAttributeDelegates()
287 Фрагмент с неоднозначным синтаксисом — REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(SourceWidth, float) REFILL_CUSTOM_ATTRIBUTE_APPLY_DELEGATE(SourceHeight, float)
```

<a id="sym-410707"></a>

## UInterchangeSkyLightFactoryNode::GetCustomCubemapDependency

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 291 · function

```
bool UInterchangeSkyLightFactoryNode::GetCustomCubemapDependency(FString & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 291–294

```
293 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(CubemapDependency, FString)
```

<a id="sym-410708"></a>

## UInterchangeSkyLightFactoryNode::SetCustomCubemapDependency

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 296 · function

```
bool UInterchangeSkyLightFactoryNode::SetCustomCubemapDependency(FString AttributeValue)
```

Текст тела в диапазоне Ctags · строки 296–299

```
298 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(CubemapDependency, FString)
```

<a id="sym-410709"></a>

## UInterchangeSkyLightFactoryNode::GetCustomSourceType

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 301 · function

```
bool UInterchangeSkyLightFactoryNode::GetCustomSourceType(EInterchangeSkyLightSourceType & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 301–304

```
303 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceType, EInterchangeSkyLightSourceType)
```

<a id="sym-410710"></a>

## UInterchangeSkyLightFactoryNode::SetCustomSourceType

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeLightFactoryNode.cpp, строка 306 · function

```
bool UInterchangeSkyLightFactoryNode::SetCustomSourceType(EInterchangeSkyLightSourceType AttributeValue)
```

Текст тела в диапазоне Ctags · строки 306–309

```
308 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceType, EInterchangeSkyLightSourceType)
```

<a id="sym-410711"></a>

## UInterchangeBaseMaterialFactoryNode::GetMaterialFactoryNodeUidFromMaterialNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 17 · function

```
FString UInterchangeBaseMaterialFactoryNode::GetMaterialFactoryNodeUidFromMaterialNodeUid(const FString & TranslatedNodeUid)
```

AST · строки 17–21

```
19 Объявляет — FString NewUid = UInterchangeFactoryBaseNode::BuildFactoryNodeUid(TranslatedNodeUid);
20 Возвращает NewUid
```

<a id="sym-410712"></a>

## UInterchangeBaseMaterialFactoryNode::GetCustomIsMaterialImportEnabled

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 23 · function

```
bool UInterchangeBaseMaterialFactoryNode::GetCustomIsMaterialImportEnabled(bool & AttributeValue) const
```

AST с фрагментами · строки 23–26

```
25 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(IsMaterialImportEnabled, bool)
25 Операция — ;
```

<a id="sym-410713"></a>

## UInterchangeBaseMaterialFactoryNode::SetCustomIsMaterialImportEnabled

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 28 · function

```
bool UInterchangeBaseMaterialFactoryNode::SetCustomIsMaterialImportEnabled(const bool & AttributeValue)
```

AST с фрагментами · строки 28–31

```
30 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(IsMaterialImportEnabled, bool)
30 Операция — ;
```

<a id="sym-410714"></a>

## UInterchangeMaterialFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 33 · function

```
FString UInterchangeMaterialFactoryNode::GetTypeName() const
```

AST · строки 33–37

```
35 Объявляет — const FString TypeName = TEXT("MaterialFactoryNode");
36 Возвращает TypeName
```

<a id="sym-410715"></a>

## UInterchangeMaterialFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 39 · function

```
UClass * UInterchangeMaterialFactoryNode::GetObjectClass() const
```

AST · строки 39–46

```
41 Ветка препроцессора — #if WITH_ENGINE
42   Возвращает UMaterial::StaticClass()
43   Ветка препроцессора — #else
44     Возвращает nullptr
```

<a id="sym-410716"></a>

## UInterchangeMaterialFactoryNode::GetBaseColorConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 48 · function

```
bool UInterchangeMaterialFactoryNode::GetBaseColorConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 48–51

```
50 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::PBRMR::Parameters::BaseColor.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410717"></a>

## UInterchangeMaterialFactoryNode::ConnectToBaseColor

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 53 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToBaseColor(const FString & AttributeValue)
```

AST · строки 53–56

```
55 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::PBRMR::Parameters::BaseColor.ToString(), AttributeValue)
```

<a id="sym-410718"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToBaseColor

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 58 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToBaseColor(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 58–61

```
60 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::PBRMR::Parameters::BaseColor.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410719"></a>

## UInterchangeMaterialFactoryNode::GetMetallicConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 63 · function

```
bool UInterchangeMaterialFactoryNode::GetMetallicConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 63–66

```
65 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::PBRMR::Parameters::Metallic.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410720"></a>

## UInterchangeMaterialFactoryNode::ConnectToMetallic

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 68 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToMetallic(const FString & AttributeValue)
```

AST · строки 68–71

```
70 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::PBRMR::Parameters::Metallic.ToString(), AttributeValue)
```

<a id="sym-410721"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToMetallic

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 73 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToMetallic(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 73–76

```
75 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::PBRMR::Parameters::Metallic.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410722"></a>

## UInterchangeMaterialFactoryNode::GetSpecularConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 78 · function

```
bool UInterchangeMaterialFactoryNode::GetSpecularConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 78–81

```
80 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::PBRMR::Parameters::Specular.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410723"></a>

## UInterchangeMaterialFactoryNode::ConnectToSpecular

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 83 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToSpecular(const FString & ExpressionNodeUid)
```

AST · строки 83–86

```
85 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::PBRMR::Parameters::Specular.ToString(), ExpressionNodeUid)
```

<a id="sym-410724"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToSpecular

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 88 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToSpecular(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 88–91

```
90 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::PBRMR::Parameters::Specular.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410725"></a>

## UInterchangeMaterialFactoryNode::GetRoughnessConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 93 · function

```
bool UInterchangeMaterialFactoryNode::GetRoughnessConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 93–96

```
95 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::PBRMR::Parameters::Roughness.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410726"></a>

## UInterchangeMaterialFactoryNode::ConnectToRoughness

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 98 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToRoughness(const FString & ExpressionNodeUid)
```

AST · строки 98–101

```
100 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::PBRMR::Parameters::Roughness.ToString(), ExpressionNodeUid)
```

<a id="sym-410727"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToRoughness

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 103 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToRoughness(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 103–106

```
105 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::PBRMR::Parameters::Roughness.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410728"></a>

## UInterchangeMaterialFactoryNode::GetAnisotropyConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 108 · function

```
bool UInterchangeMaterialFactoryNode::GetAnisotropyConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 108–111

```
110 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::PBRMR::Parameters::Anisotropy.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410729"></a>

## UInterchangeMaterialFactoryNode::ConnectToAnisotropy

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 113 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToAnisotropy(const FString & ExpressionNodeUid)
```

AST · строки 113–116

```
115 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::PBRMR::Parameters::Anisotropy.ToString(), ExpressionNodeUid)
```

<a id="sym-410730"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToAnisotropy

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 118 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToAnisotropy(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 118–121

```
120 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::PBRMR::Parameters::Anisotropy.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410731"></a>

## UInterchangeMaterialFactoryNode::GetEmissiveColorConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 123 · function

```
bool UInterchangeMaterialFactoryNode::GetEmissiveColorConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 123–126

```
125 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::Common::Parameters::EmissiveColor.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410732"></a>

## UInterchangeMaterialFactoryNode::ConnectToEmissiveColor

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 128 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToEmissiveColor(const FString & ExpressionNodeUid)
```

AST · строки 128–131

```
130 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::Common::Parameters::EmissiveColor.ToString(), ExpressionNodeUid)
```

<a id="sym-410733"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToEmissiveColor

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 133 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToEmissiveColor(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 133–136

```
135 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::PBRMR::Parameters::EmissiveColor.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410734"></a>

## UInterchangeMaterialFactoryNode::GetNormalConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 138 · function

```
bool UInterchangeMaterialFactoryNode::GetNormalConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 138–141

```
140 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::Common::Parameters::Normal.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410735"></a>

## UInterchangeMaterialFactoryNode::ConnectToNormal

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 143 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToNormal(const FString & ExpressionNodeUid)
```

AST · строки 143–146

```
145 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::Common::Parameters::Normal.ToString(), ExpressionNodeUid)
```

<a id="sym-410736"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToNormal

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 148 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToNormal(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 148–151

```
150 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::PBRMR::Parameters::Normal.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410737"></a>

## UInterchangeMaterialFactoryNode::GetTangentConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 153 · function

```
bool UInterchangeMaterialFactoryNode::GetTangentConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 153–156

```
155 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::Common::Parameters::Tangent.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410738"></a>

## UInterchangeMaterialFactoryNode::ConnectToTangent

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 158 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToTangent(const FString & ExpressionNodeUid)
```

AST · строки 158–161

```
160 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::Common::Parameters::Tangent.ToString(), ExpressionNodeUid)
```

<a id="sym-410739"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToTangent

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 163 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToTangent(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 163–166

```
165 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::PBRMR::Parameters::Tangent.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410740"></a>

## UInterchangeMaterialFactoryNode::GetSubsurfaceConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 168 · function

```
bool UInterchangeMaterialFactoryNode::GetSubsurfaceConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 168–171

```
170 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::Subsurface::Parameters::SubsurfaceColor.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410741"></a>

## UInterchangeMaterialFactoryNode::ConnectToSubsurface

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 173 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToSubsurface(const FString & ExpressionNodeUid)
```

AST · строки 173–176

```
175 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::Subsurface::Parameters::SubsurfaceColor.ToString(), ExpressionNodeUid)
```

<a id="sym-410742"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToSubsurface

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 178 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToSubsurface(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 178–181

```
180 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::Subsurface::Parameters::SubsurfaceColor.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410743"></a>

## UInterchangeMaterialFactoryNode::GetOpacityConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 183 · function

```
bool UInterchangeMaterialFactoryNode::GetOpacityConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 183–186

```
185 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::Common::Parameters::Opacity.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410744"></a>

## UInterchangeMaterialFactoryNode::ConnectToOpacity

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 188 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToOpacity(const FString & AttributeValue)
```

AST · строки 188–191

```
190 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::Common::Parameters::Opacity.ToString(), AttributeValue)
```

<a id="sym-410745"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToOpacity

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 193 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToOpacity(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 193–196

```
195 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::PBRMR::Parameters::Opacity.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410746"></a>

## UInterchangeMaterialFactoryNode::GetOcclusionConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 198 · function

```
bool UInterchangeMaterialFactoryNode::GetOcclusionConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 198–201

```
200 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::Common::Parameters::Occlusion.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410747"></a>

## UInterchangeMaterialFactoryNode::ConnectToOcclusion

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 203 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToOcclusion(const FString & AttributeValue)
```

AST · строки 203–206

```
205 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::Common::Parameters::Occlusion.ToString(), AttributeValue)
```

<a id="sym-410748"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToOcclusion

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 208 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToOcclusion(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 208–211

```
210 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::PBRMR::Parameters::Occlusion.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410749"></a>

## UInterchangeMaterialFactoryNode::GetRefractionConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 213 · function

```
bool UInterchangeMaterialFactoryNode::GetRefractionConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 213–216

```
215 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::Common::Parameters::IndexOfRefraction.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410750"></a>

## UInterchangeMaterialFactoryNode::ConnectToRefraction

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 218 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToRefraction(const FString & AttributeValue)
```

AST · строки 218–221

```
220 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::Common::Parameters::IndexOfRefraction.ToString(), AttributeValue)
```

<a id="sym-410751"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToRefraction

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 223 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToRefraction(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 223–226

```
225 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::Common::Parameters::IndexOfRefraction.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410752"></a>

## UInterchangeMaterialFactoryNode::GetClearCoatConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 228 · function

```
bool UInterchangeMaterialFactoryNode::GetClearCoatConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 228–231

```
230 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::ClearCoat::Parameters::ClearCoat.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410753"></a>

## UInterchangeMaterialFactoryNode::ConnectToClearCoat

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 233 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToClearCoat(const FString & AttributeValue)
```

AST · строки 233–236

```
235 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::ClearCoat::Parameters::ClearCoat.ToString(), AttributeValue)
```

<a id="sym-410754"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToClearCoat

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 238 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToClearCoat(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 238–241

```
240 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::ClearCoat::Parameters::ClearCoat.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410755"></a>

## UInterchangeMaterialFactoryNode::GetClearCoatRoughnessConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 243 · function

```
bool UInterchangeMaterialFactoryNode::GetClearCoatRoughnessConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 243–246

```
245 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::ClearCoat::Parameters::ClearCoatRoughness.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410756"></a>

## UInterchangeMaterialFactoryNode::ConnectToClearCoatRoughness

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 248 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToClearCoatRoughness(const FString & AttributeValue)
```

AST · строки 248–251

```
250 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::ClearCoat::Parameters::ClearCoatRoughness.ToString(), AttributeValue)
```

<a id="sym-410757"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToClearCoatRoughness

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 253 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToClearCoatRoughness(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 253–256

```
255 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::ClearCoat::Parameters::ClearCoatRoughness.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410758"></a>

## UInterchangeMaterialFactoryNode::GetClearCoatNormalConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 258 · function

```
bool UInterchangeMaterialFactoryNode::GetClearCoatNormalConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 258–261

```
260 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::ClearCoat::Parameters::ClearCoatNormal.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410759"></a>

## UInterchangeMaterialFactoryNode::ConnectToClearCoatNormal

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 263 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToClearCoatNormal(const FString & AttributeValue)
```

AST · строки 263–266

```
265 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::ClearCoat::Parameters::ClearCoatNormal.ToString(), AttributeValue)
```

<a id="sym-410760"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToClearCoatNormal

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 268 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToClearCoatNormal(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 268–271

```
270 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::ClearCoat::Parameters::ClearCoatNormal.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410761"></a>

## UInterchangeMaterialFactoryNode::GetTransmissionColorConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 273 · function

```
bool UInterchangeMaterialFactoryNode::GetTransmissionColorConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 273–276

```
275 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::ThinTranslucent::Parameters::TransmissionColor.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410762"></a>

## UInterchangeMaterialFactoryNode::ConnectToTransmissionColor

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 278 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToTransmissionColor(const FString & AttributeValue)
```

AST · строки 278–281

```
280 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::ThinTranslucent::Parameters::TransmissionColor.ToString(), AttributeValue)
```

<a id="sym-410763"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToTransmissionColor

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 283 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToTransmissionColor(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 283–286

```
285 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::ThinTranslucent::Parameters::TransmissionColor.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410764"></a>

## UInterchangeMaterialFactoryNode::GetSurfaceCoverageConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 288 · function

```
bool UInterchangeMaterialFactoryNode::GetSurfaceCoverageConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 288–291

```
290 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::ThinTranslucent::Parameters::SurfaceCoverage.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410765"></a>

## UInterchangeMaterialFactoryNode::ConnectToSurfaceCoverage

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 293 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToSurfaceCoverage(const FString & ExpressionUid)
```

AST · строки 293–296

```
295 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::ThinTranslucent::Parameters::SurfaceCoverage.ToString(), ExpressionUid)
```

<a id="sym-410766"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToSurfaceCoverage

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 298 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToSurfaceCoverage(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 298–301

```
300 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::ThinTranslucent::Parameters::SurfaceCoverage.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410767"></a>

## UInterchangeMaterialFactoryNode::GetFuzzColorConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 303 · function

```
bool UInterchangeMaterialFactoryNode::GetFuzzColorConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 303–306

```
305 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::Sheen::Parameters::SheenColor.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410768"></a>

## UInterchangeMaterialFactoryNode::ConnectToFuzzColor

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 308 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToFuzzColor(const FString & AttributeValue)
```

AST · строки 308–311

```
310 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::Sheen::Parameters::SheenColor.ToString(), AttributeValue)
```

<a id="sym-410769"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToFuzzColor

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 313 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToFuzzColor(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 313–316

```
315 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::Sheen::Parameters::SheenColor.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410770"></a>

## UInterchangeMaterialFactoryNode::GetClothConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 318 · function

```
bool UInterchangeMaterialFactoryNode::GetClothConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 318–321

```
320 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::Sheen::Parameters::SheenRoughness.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410771"></a>

## UInterchangeMaterialFactoryNode::ConnectToCloth

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 323 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToCloth(const FString & AttributeValue)
```

AST · строки 323–326

```
325 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::Sheen::Parameters::SheenRoughness.ToString(), AttributeValue)
```

<a id="sym-410772"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToCloth

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 328 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToCloth(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 328–331

```
330 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::Sheen::Parameters::SheenRoughness.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410773"></a>

## UInterchangeMaterialFactoryNode::GetDisplacementConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 333 · function

```
bool UInterchangeMaterialFactoryNode::GetDisplacementConnection(FString & ExpressionNodeUid,FString & OutputName) const
```

AST · строки 333–336

```
335 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, UE::Interchange::Materials::Common::Parameters::Displacement.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410774"></a>

## UInterchangeMaterialFactoryNode::ConnectToDisplacement

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 338 · function

```
bool UInterchangeMaterialFactoryNode::ConnectToDisplacement(const FString & AttributeValue)
```

AST · строки 338–341

```
340 Возвращает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(this, UE::Interchange::Materials::Common::Parameters::Displacement.ToString(), AttributeValue)
```

<a id="sym-410775"></a>

## UInterchangeMaterialFactoryNode::ConnectOutputToDisplacement

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 343 · function

```
bool UInterchangeMaterialFactoryNode::ConnectOutputToDisplacement(const FString & ExpressionNodeUid,const FString & OutputName)
```

AST · строки 343–346

```
345 Возвращает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(this, UE::Interchange::Materials::Common::Parameters::Displacement.ToString(), ExpressionNodeUid, OutputName)
```

<a id="sym-410776"></a>

## UInterchangeMaterialFactoryNode::GetCustomShadingModel

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 348 · function

```
bool UInterchangeMaterialFactoryNode::GetCustomShadingModel(TEnumAsByte<EMaterialShadingModel> & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ShadingModel, TEnumAsByte<EMaterialShadingModel>. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ShadingModel, TEnumAsByte<EMaterialShadingModel>)
```

<a id="sym-410777"></a>

## UInterchangeMaterialFactoryNode::SetCustomShadingModel

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 353 · function

```
bool UInterchangeMaterialFactoryNode::SetCustomShadingModel(const TEnumAsByte<EMaterialShadingModel> & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER с аргументами UInterchangeMaterialFactoryNode, ShadingModel, TEnumAsByte<EMaterialShadingModel>, UMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeMaterialFactoryNode, ShadingModel, TEnumAsByte<EMaterialShadingModel>, UMaterial)
```

<a id="sym-410778"></a>

## UInterchangeMaterialFactoryNode::GetCustomTranslucencyLightingMode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 358 · function

```
bool UInterchangeMaterialFactoryNode::GetCustomTranslucencyLightingMode(TEnumAsByte<ETranslucencyLightingMode> & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами TranslucencyLightingMode, TEnumAsByte<ETranslucencyLightingMode>. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(TranslucencyLightingMode, TEnumAsByte<ETranslucencyLightingMode>)
```

<a id="sym-410779"></a>

## UInterchangeMaterialFactoryNode::SetCustomTranslucencyLightingMode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 363 · function

```
bool UInterchangeMaterialFactoryNode::SetCustomTranslucencyLightingMode(const TEnumAsByte<ETranslucencyLightingMode> & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER с аргументами UInterchangeMaterialFactoryNode, TranslucencyLightingMode, TEnumAsByte<ETranslucencyLightingMode>, UMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeMaterialFactoryNode, TranslucencyLightingMode, TEnumAsByte<ETranslucencyLightingMode>, UMaterial)
```

<a id="sym-410780"></a>

## UInterchangeMaterialFactoryNode::GetCustomBlendMode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 368 · function

```
bool UInterchangeMaterialFactoryNode::GetCustomBlendMode(TEnumAsByte<EBlendMode> & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами BlendMode, TEnumAsByte<EBlendMode>. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(BlendMode, TEnumAsByte<EBlendMode>)
```

<a id="sym-410781"></a>

## UInterchangeMaterialFactoryNode::SetCustomBlendMode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 373 · function

```
bool UInterchangeMaterialFactoryNode::SetCustomBlendMode(const TEnumAsByte<EBlendMode> & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER с аргументами UInterchangeMaterialFactoryNode, BlendMode, TEnumAsByte<EBlendMode>, UMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeMaterialFactoryNode, BlendMode, TEnumAsByte<EBlendMode>, UMaterial)
```

<a id="sym-410782"></a>

## UInterchangeMaterialFactoryNode::GetCustomTwoSided

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 378 · function

```
bool UInterchangeMaterialFactoryNode::GetCustomTwoSided(bool & AttributeValue) const
```

AST с фрагментами · строки 378–381

```
380 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(TwoSided, bool)
380 Операция — ;
```

<a id="sym-410783"></a>

## UInterchangeMaterialFactoryNode::SetCustomTwoSided

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 383 · function

```
bool UInterchangeMaterialFactoryNode::SetCustomTwoSided(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 383–386

```
385 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeMaterialFactoryNode, TwoSided, bool, UMaterial)
385 Операция — ;
```

<a id="sym-410784"></a>

## UInterchangeMaterialFactoryNode::GetCustomOpacityMaskClipValue

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 388 · function

```
bool UInterchangeMaterialFactoryNode::GetCustomOpacityMaskClipValue(float & AttributeValue) const
```

AST с фрагментами · строки 388–391

```
390 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(OpacityMaskClipValue, float)
390 Операция — ;
```

<a id="sym-410785"></a>

## UInterchangeMaterialFactoryNode::SetCustomOpacityMaskClipValue

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 393 · function

```
bool UInterchangeMaterialFactoryNode::SetCustomOpacityMaskClipValue(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 393–396

```
395 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeMaterialFactoryNode, OpacityMaskClipValue, float, UMaterial)
395 Операция — ;
```

<a id="sym-410786"></a>

## UInterchangeMaterialFactoryNode::GetCustomRefractionMethod

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 398 · function

```
bool UInterchangeMaterialFactoryNode::GetCustomRefractionMethod(TEnumAsByte<ERefractionMode> & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами RefractionMethod, TEnumAsByte<ERefractionMode>. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(RefractionMethod, TEnumAsByte<ERefractionMode>)
```

<a id="sym-410787"></a>

## UInterchangeMaterialFactoryNode::SetCustomRefractionMethod

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 403 · function

```
bool UInterchangeMaterialFactoryNode::SetCustomRefractionMethod(const TEnumAsByte<ERefractionMode> & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER с аргументами UInterchangeMaterialFactoryNode, RefractionMethod, TEnumAsByte<ERefractionMode>, UMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeMaterialFactoryNode, RefractionMethod, TEnumAsByte<ERefractionMode>, UMaterial)
```

<a id="sym-410788"></a>

## UInterchangeMaterialFactoryNode::GetCustomScreenSpaceReflections

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 408 · function

```
bool UInterchangeMaterialFactoryNode::GetCustomScreenSpaceReflections(bool & AttributeValue) const
```

AST с фрагментами · строки 408–411

```
410 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ScreenSpaceReflections, bool)
410 Операция — ;
```

<a id="sym-410789"></a>

## UInterchangeMaterialFactoryNode::SetCustomScreenSpaceReflections

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 413 · function

```
bool UInterchangeMaterialFactoryNode::SetCustomScreenSpaceReflections(const bool & AttributeValue)
```

AST с фрагментами · строки 413–416

```
415 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ScreenSpaceReflections, bool)
415 Операция — ;
```

<a id="sym-410790"></a>

## UInterchangeMaterialFactoryNode::GetCustomDisplacementCenter

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 418 · function

```
bool UInterchangeMaterialFactoryNode::GetCustomDisplacementCenter(float & AttributeValue) const
```

AST с фрагментами · строки 418–421

```
420 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(DisplacementCenter, float)
420 Операция — ;
```

<a id="sym-410791"></a>

## UInterchangeMaterialFactoryNode::SetCustomDisplacementCenter

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 423 · function

```
bool UInterchangeMaterialFactoryNode::SetCustomDisplacementCenter(float AttributeValue)
```

AST с фрагментами · строки 423–426

```
425 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DisplacementCenter, float)
425 Операция — ;
```

<a id="sym-410792"></a>

## UInterchangeMaterialFactoryNode::GetCustomDisplacementMagnitude

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 428 · function

```
bool UInterchangeMaterialFactoryNode::GetCustomDisplacementMagnitude(float & AttributeValue) const
```

AST с фрагментами · строки 428–431

```
430 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(DisplacementMagnitude, float)
430 Операция — ;
```

<a id="sym-410793"></a>

## UInterchangeMaterialFactoryNode::SetCustomDisplacementMagnitude

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 433 · function

```
bool UInterchangeMaterialFactoryNode::SetCustomDisplacementMagnitude(float AttributeValue)
```

AST с фрагментами · строки 433–436

```
435 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DisplacementMagnitude, float)
435 Операция — ;
```

<a id="sym-410794"></a>

## UInterchangeMaterialExpressionFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 438 · function

```
FString UInterchangeMaterialExpressionFactoryNode::GetTypeName() const
```

AST · строки 438–442

```
440 Объявляет — const FString TypeName = TEXT("MaterialExpressionFactoryNode");
441 Возвращает TypeName
```

<a id="sym-410795"></a>

## UInterchangeMaterialExpressionFactoryNode::GetCustomExpressionClassName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 444 · function

```
bool UInterchangeMaterialExpressionFactoryNode::GetCustomExpressionClassName(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ExpressionClassName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 444–447

```
446 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ExpressionClassName, FString)
```

<a id="sym-410796"></a>

## UInterchangeMaterialExpressionFactoryNode::SetCustomExpressionClassName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 449 · function

```
bool UInterchangeMaterialExpressionFactoryNode::SetCustomExpressionClassName(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ExpressionClassName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ExpressionClassName, FString)
```

<a id="sym-410797"></a>

## UInterchangeMaterialInstanceFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 454 · function

```
FString UInterchangeMaterialInstanceFactoryNode::GetTypeName() const
```

AST · строки 454–458

```
456 Объявляет — const FString TypeName = TEXT("MaterialInstanceFactoryNode");
457 Возвращает TypeName
```

<a id="sym-410798"></a>

## UInterchangeMaterialInstanceFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 460 · function

```
UClass * UInterchangeMaterialInstanceFactoryNode::GetObjectClass() const
```

AST · строки 460–477

```
462 Ветка препроцессора — #if WITH_ENGINE
463   Объявляет — FString InstanceClassName;
464   Если (GetCustomInstanceClassName(InstanceClassName))
466     Объявляет — UClass* InstanceClass = FindObject<UClass>(nullptr, *InstanceClassName);
467     Если (InstanceClass->IsChildOf<UMaterialInstance>())
469       Возвращает InstanceClass
473   Возвращает UMaterialInstanceConstant::StaticClass()
474   Ветка препроцессора — #else
475     Возвращает nullptr
```

<a id="sym-410799"></a>

## UInterchangeMaterialInstanceFactoryNode::GetCustomInstanceClassName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 479 · function

```
bool UInterchangeMaterialInstanceFactoryNode::GetCustomInstanceClassName(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами InstanceClassName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 479–482

```
481 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(InstanceClassName, FString)
```

<a id="sym-410800"></a>

## UInterchangeMaterialInstanceFactoryNode::SetCustomInstanceClassName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 484 · function

```
bool UInterchangeMaterialInstanceFactoryNode::SetCustomInstanceClassName(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами InstanceClassName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(InstanceClassName, FString)
```

<a id="sym-410801"></a>

## UInterchangeMaterialInstanceFactoryNode::GetCustomParent

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 489 · function

```
bool UInterchangeMaterialInstanceFactoryNode::GetCustomParent(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Parent, FString. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Parent, FString)
```

<a id="sym-410802"></a>

## UInterchangeMaterialInstanceFactoryNode::SetCustomParent

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 494 · function

```
bool UInterchangeMaterialInstanceFactoryNode::SetCustomParent(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами Parent, FString. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Parent, FString)
```

<a id="sym-410803"></a>

## UInterchangeMaterialInstanceFactoryNode::GetCustomBlendMode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 499 · function

```
bool UInterchangeMaterialInstanceFactoryNode::GetCustomBlendMode(TEnumAsByte<EBlendMode> & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами BlendMode, TEnumAsByte<EBlendMode>. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(BlendMode, TEnumAsByte<EBlendMode>)
```

<a id="sym-410804"></a>

## UInterchangeMaterialInstanceFactoryNode::SetCustomBlendMode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 504 · function

```
bool UInterchangeMaterialInstanceFactoryNode::SetCustomBlendMode(TEnumAsByte<EBlendMode> AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами BlendMode, TEnumAsByte<EBlendMode>. Сам вызов записан как отдельная инструкция.

AST · строки 504–507

```
506 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(BlendMode, TEnumAsByte<EBlendMode>)
```

<a id="sym-410805"></a>

## UInterchangeMaterialInstanceFactoryNode::GetCustomTwoSided

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 509 · function

```
bool UInterchangeMaterialInstanceFactoryNode::GetCustomTwoSided(bool & AttributeValue) const
```

AST с фрагментами · строки 509–512

```
511 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(TwoSided, bool)
511 Операция — ;
```

<a id="sym-410806"></a>

## UInterchangeMaterialInstanceFactoryNode::SetCustomTwoSided

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 514 · function

```
bool UInterchangeMaterialInstanceFactoryNode::SetCustomTwoSided(bool AttributeValue)
```

AST с фрагментами · строки 514–517

```
516 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(TwoSided, bool)
516 Операция — ;
```

<a id="sym-410807"></a>

## UInterchangeMaterialInstanceFactoryNode::GetCustomEnableTessellation

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 519 · function

```
bool UInterchangeMaterialInstanceFactoryNode::GetCustomEnableTessellation(bool & AttributeValue) const
```

AST с фрагментами · строки 519–522

```
521 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(EnableTessellation, bool)
521 Операция — ;
```

<a id="sym-410808"></a>

## UInterchangeMaterialInstanceFactoryNode::SetCustomEnableTessellation

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 524 · function

```
bool UInterchangeMaterialInstanceFactoryNode::SetCustomEnableTessellation(bool AttributeValue)
```

AST с фрагментами · строки 524–527

```
526 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(EnableTessellation, bool)
526 Операция — ;
```

<a id="sym-410809"></a>

## UInterchangeMaterialReferenceFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 529 · function

```
FString UInterchangeMaterialReferenceFactoryNode::GetTypeName() const
```

AST · строки 529–533

```
531 Объявляет — const FString TypeName = TEXT("MaterialReferenceFactoryNode");
532 Возвращает TypeName
```

<a id="sym-410810"></a>

## UInterchangeMaterialReferenceFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 535 · function

```
UClass * UInterchangeMaterialReferenceFactoryNode::GetObjectClass() const
```

AST · строки 535–542

```
537 Ветка препроцессора — #if WITH_ENGINE
538   Возвращает UMaterialInterface::StaticClass()
539   Ветка препроцессора — #else
540     Возвращает nullptr
```

<a id="sym-410811"></a>

## UInterchangeMaterialFunctionCallExpressionFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 544 · function

```
FString UInterchangeMaterialFunctionCallExpressionFactoryNode::GetTypeName() const
```

AST · строки 544–548

```
546 Объявляет — const FString TypeName = TEXT("MaterialFunctionCallExpressionFactoryNode");
547 Возвращает TypeName
```

<a id="sym-410812"></a>

## UInterchangeMaterialFunctionCallExpressionFactoryNode::GetCustomMaterialFunctionDependency

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 550 · function

```
bool UInterchangeMaterialFunctionCallExpressionFactoryNode::GetCustomMaterialFunctionDependency(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами MaterialFunctionDependency, FString. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(MaterialFunctionDependency, FString)
```

<a id="sym-410813"></a>

## UInterchangeMaterialFunctionCallExpressionFactoryNode::SetCustomMaterialFunctionDependency

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 555 · function

```
bool UInterchangeMaterialFunctionCallExpressionFactoryNode::SetCustomMaterialFunctionDependency(const FString & AttributeValue)
```

AST · строки 555–568

```
558 Объявляет — auto ImplementationFunction = [this, &AttributeValue]() { IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(MaterialFunctionDependency, FString); };
562 Если (ImplementationFunction())
564   Вызывает AddFactoryDependencyUid(AttributeValue)
565   Возвращает true
567 Возвращает false
```

<a id="sym-410814"></a>

## UInterchangeMaterialFunctionCallExpressionFactoryNode::SetCustomMaterialFunctionDependency::__anon98325f900102

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 559 · function

```
UInterchangeMaterialFunctionCallExpressionFactoryNode::SetCustomMaterialFunctionDependency::__anon98325f900102()
```

Лямбда AST · строки 559–561

```
558 Захват лямбды — [this, &AttributeValue]
560 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(MaterialFunctionDependency, FString)
```

<a id="sym-410815"></a>

## UInterchangeMaterialFunctionFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 570 · function

```
FString UInterchangeMaterialFunctionFactoryNode::GetTypeName() const
```

AST · строки 570–574

```
572 Объявляет — const FString TypeName = TEXT("MaterialFunctionFactoryNode");
573 Возвращает TypeName
```

<a id="sym-410816"></a>

## UInterchangeMaterialFunctionFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 576 · function

```
UClass * UInterchangeMaterialFunctionFactoryNode::GetObjectClass() const
```

AST · строки 576–583

```
578 Ветка препроцессора — #if WITH_ENGINE
579   Возвращает UMaterialFunction::StaticClass()
580   Ветка препроцессора — #else
581     Возвращает nullptr
```

<a id="sym-410817"></a>

## UInterchangeMaterialFunctionFactoryNode::GetInputConnection

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMaterialFactoryNode.cpp, строка 585 · function

```
bool UInterchangeMaterialFunctionFactoryNode::GetInputConnection(const FString & InputName,FString & ExpressionNodeUid,FString & OutputName) const
```

Возвращает результат UInterchangeShaderPortsAPI::GetInputConnection с аргументами this, InputName, ExpressionNodeUid, OutputName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает UInterchangeShaderPortsAPI::GetInputConnection(this, InputName, ExpressionNodeUid, OutputName)
```

<a id="sym-410818"></a>

## UInterchangeMeshActorFactoryNode::UInterchangeMeshActorFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 11 · function

```
UInterchangeMeshActorFactoryNode::UInterchangeMeshActorFactoryNode()
```

AST · строки 11–14

```
13 Вызывает SlotMaterialDependencies.Initialize(Attributes.ToSharedRef(), TEXT("__SlotMaterialDependencies__"))
```

<a id="sym-410819"></a>

## UInterchangeMeshActorFactoryNode::SetCustomInstancedAssetFactoryNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 16 · function

```
bool UInterchangeMeshActorFactoryNode::SetCustomInstancedAssetFactoryNodeUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами InstancedAssetFactoryNodeUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(InstancedAssetFactoryNodeUid, FString)
```

<a id="sym-410820"></a>

## UInterchangeMeshActorFactoryNode::GetCustomInstancedAssetFactoryNodeUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 21 · function

```
bool UInterchangeMeshActorFactoryNode::GetCustomInstancedAssetFactoryNodeUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами InstancedAssetFactoryNodeUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(InstancedAssetFactoryNodeUid, FString)
```

<a id="sym-410821"></a>

## UInterchangeMeshActorFactoryNode::GetSlotMaterialDependencies

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 26 · function

```
void UInterchangeMeshActorFactoryNode::GetSlotMaterialDependencies(TMap<FString,FString> & OutMaterialDependencies) const
```

AST · строки 26–29

```
28 Записывает в OutMaterialDependencies значение SlotMaterialDependencies.ToMap()
```

<a id="sym-410822"></a>

## UInterchangeMeshActorFactoryNode::GetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 31 · function

```
bool UInterchangeMeshActorFactoryNode::GetSlotMaterialDependencyUid(const FString & SlotName,FString & OutMaterialDependency) const
```

Возвращает результат SlotMaterialDependencies.GetValue с аргументами SlotName, OutMaterialDependency. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает SlotMaterialDependencies.GetValue(SlotName, OutMaterialDependency)
```

<a id="sym-410823"></a>

## UInterchangeMeshActorFactoryNode::SetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 36 · function

```
bool UInterchangeMeshActorFactoryNode::SetSlotMaterialDependencyUid(const FString & SlotName,const FString & MaterialDependencyUid)
```

Возвращает результат SlotMaterialDependencies.SetKeyValue с аргументами SlotName, MaterialDependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает SlotMaterialDependencies.SetKeyValue(SlotName, MaterialDependencyUid)
```

<a id="sym-410824"></a>

## UInterchangeMeshActorFactoryNode::RemoveSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 41 · function

```
bool UInterchangeMeshActorFactoryNode::RemoveSlotMaterialDependencyUid(const FString & SlotName)
```

Возвращает результат SlotMaterialDependencies.RemoveKey с аргументами SlotName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает SlotMaterialDependencies.RemoveKey(SlotName)
```

<a id="sym-410825"></a>

## UInterchangeMeshActorFactoryNode::SetCustomAnimationAssetUidToPlay

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 46 · function

```
bool UInterchangeMeshActorFactoryNode::SetCustomAnimationAssetUidToPlay(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами AnimationAssetUidToPlay, FString. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AnimationAssetUidToPlay, FString)
```

<a id="sym-410826"></a>

## UInterchangeMeshActorFactoryNode::GetCustomAnimationAssetUidToPlay

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 50 · function

```
bool UInterchangeMeshActorFactoryNode::GetCustomAnimationAssetUidToPlay(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами AnimationAssetUidToPlay, FString. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(AnimationAssetUidToPlay, FString)
```

<a id="sym-410827"></a>

## UInterchangeMeshActorFactoryNode::GetCustomGeometricTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 55 · function

```
bool UInterchangeMeshActorFactoryNode::GetCustomGeometricTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GeometricTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GeometricTransform, FTransform)
```

<a id="sym-410828"></a>

## UInterchangeMeshActorFactoryNode::SetCustomGeometricTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshActorFactoryNode.cpp, строка 60 · function

```
bool UInterchangeMeshActorFactoryNode::SetCustomGeometricTransform(const FTransform & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GeometricTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GeometricTransform, FTransform)
```

<a id="sym-410829"></a>

## UE::Interchange::FMeshFactoryNodeStaticData::GetLodDependenciesBaseKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 76 · function

```
const FAttributeKey & UE::Interchange::FMeshFactoryNodeStaticData::GetLodDependenciesBaseKey()
```

Границы Ctags · строки 76–80

```
78 Объявляет — static FAttributeKey LodDependencies_BaseKey = FAttributeKey(TEXT("Lod_Dependencies"));
79 Возвращает LodDependencies_BaseKey
```

<a id="sym-410830"></a>

## UE::Interchange::FMeshFactoryNodeStaticData::GetSlotMaterialDependencyBaseKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 82 · function

```
const FAttributeKey & UE::Interchange::FMeshFactoryNodeStaticData::GetSlotMaterialDependencyBaseKey()
```

Границы Ctags · строки 82–86

```
84 Объявляет — static FAttributeKey SlotMaterialDependency_BaseKey(TEXT("__SlotMaterialDependency__"));
85 Возвращает SlotMaterialDependency_BaseKey
```

<a id="sym-410831"></a>

## UE::Interchange::FMeshFactoryNodeStaticData::GetAssemblyPartDependencyBaseKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 88 · function

```
const FAttributeKey & UE::Interchange::FMeshFactoryNodeStaticData::GetAssemblyPartDependencyBaseKey()
```

Границы Ctags · строки 88–92

```
90 Объявляет — static FAttributeKey SlotMaterialDependency_BaseKey(TEXT("__AssemblyPartDependency__"));
91 Возвращает SlotMaterialDependency_BaseKey
```

<a id="sym-410832"></a>

## UInterchangeMeshFactoryNode::UInterchangeMeshFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 97 · function

```
UInterchangeMeshFactoryNode::UInterchangeMeshFactoryNode()
```

AST · строки 97–102

```
99 Вызывает LodDependencies.Initialize(Attributes, UE::Interchange::FMeshFactoryNodeStaticData::GetLodDependenciesBaseKey().ToString())
100 Вызывает SlotMaterialDependencies.Initialize(Attributes.ToSharedRef(), UE::Interchange::FMeshFactoryNodeStaticData::GetSlotMaterialDependencyBaseKey().ToString())
101 Вызывает AssemblyPartDependencies.Initialize(Attributes.ToSharedRef(), UE::Interchange::FMeshFactoryNodeStaticData::GetAssemblyPartDependencyBaseKey().ToString())
```

<a id="sym-410833"></a>

## UInterchangeMeshFactoryNode::GetKeyDisplayName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 106 · function

```
FString UInterchangeMeshFactoryNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 106–154

```
108 Объявляет — FString KeyDisplayName = NodeAttributeKey.ToString();
109 Объявляет — FString NodeAttributeKeyString = NodeAttributeKey.ToString();
110 Если (NodeAttributeKey == UE::Interchange::FMeshFactoryNodeStaticData::GetLodDependenciesBaseKey())
112   Возвращает KeyDisplayName = TEXT("LOD Dependencies Count")
114 Иначе
114   Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshFactoryNodeStaticData::GetLodDependenciesBaseKey().ToString()))
116     Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("LOD Dependencies Index "), NodeAttributeKeyString)
118   Иначе
118     Если (NodeAttributeKey == UE::Interchange::FMeshFactoryNodeStaticData::GetSlotMaterialDependencyBaseKey())
120       Возвращает KeyDisplayName = TEXT("Material Dependencies Count")
122     Иначе
122       Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshFactoryNodeStaticData::GetSlotMaterialDependencyBaseKey().ToString()))
124         Объявляет — FString MapKeyIndex = UE::Interchange::FMeshFactoryNodeStaticData::GetSlotMaterialDependencyBaseKey().ToString() + TEXT("_KeyIndex_");
125         Объявляет — FString MapKey = UE::Interchange::FMeshFactoryNodeStaticData::GetSlotMaterialDependencyBaseKey().ToString() + TEXT("_Key_");
127         Объявляет — int32 IndexPosition = 0;
128         Если (NodeAttributeKeyString.StartsWith(MapKeyIndex))
130           Записывает в KeyDisplayName значение TEXT("Material Dependencies Key ")
131           Записывает в IndexPosition значение NodeAttributeKeyString.Find(MapKeyIndex) + MapKeyIndex.Len()
133         Иначе
133           Если (NodeAttributeKeyString.StartsWith(MapKey))
135             Записывает в KeyDisplayName значение TEXT("Material Dependencies Value ")
136             Записывает в IndexPosition значение NodeAttributeKeyString.Find(MapKey) + MapKey.Len()
139         Если (IndexPosition < NodeAttributeKeyString.Len())
141           Обновляет KeyDisplayName операцией += с NodeAttributeKeyString.RightChop(IndexPosition)
143         Возвращает KeyDisplayName
145       Иначе
145         Если (NodeAttributeKey == UE::Interchange::FMeshFactoryNodeStaticData::GetAssemblyPartDependencyBaseKey())
147           Возвращает KeyDisplayName = TEXT("Nanite Assembly Part Dependencies Count")
149         Иначе
149           Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshFactoryNodeStaticData::GetAssemblyPartDependencyBaseKey().ToString()))
151             Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Nanite Assembly Part Dependencies Index "), NodeAttributeKeyString)
153 Возвращает Super::GetKeyDisplayName(NodeAttributeKey)
```

<a id="sym-410834"></a>

## UInterchangeMeshFactoryNode::GetAttributeCategory

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 156 · function

```
FString UInterchangeMeshFactoryNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 156–174

```
158 Если (NodeAttributeKey.ToString().StartsWith(UE::Interchange::FMeshFactoryNodeStaticData::GetLodDependenciesBaseKey().ToString()))
160   Возвращает TEXT("LOD Dependencies")
162 Иначе
162   Если (NodeAttributeKey.ToString().StartsWith(UE::Interchange::FMeshFactoryNodeStaticData::GetSlotMaterialDependencyBaseKey().ToString()))
164     Возвращает TEXT("Materials Dependencies")
166   Иначе
166     Если (NodeAttributeKey.ToString().StartsWith(UE::Interchange::FMeshFactoryNodeStaticData::GetAssemblyPartDependencyBaseKey().ToString()))
168       Возвращает TEXT("Nanite Assembly Part Dependencies")
170     Иначе
172       Возвращает Super::GetAttributeCategory(NodeAttributeKey)
```

<a id="sym-410835"></a>

## UInterchangeMeshFactoryNode::ShouldHideAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 176 · function

```
bool UInterchangeMeshFactoryNode::ShouldHideAttribute(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 176–184

```
178 Объявляет — const FString NodeAttributeString = NodeAttributeKey.ToString();
179 Если (NodeAttributeString.StartsWith(UE::Interchange::FMeshFactoryNodeStaticData::GetLodDependenciesBaseKey().ToString()))
181   Возвращает true
183 Возвращает Super::ShouldHideAttribute(NodeAttributeKey)
```

<a id="sym-410836"></a>

## UInterchangeMeshFactoryNode::GetMeshSocketPrefix

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 188 · function

```
const FString & UInterchangeMeshFactoryNode::GetMeshSocketPrefix()
```

Границы Ctags · строки 188–192

```
190 Объявляет — static FString StaticMeshSocketPrefix = TEXT("SOCKET_");
191 Возвращает StaticMeshSocketPrefix
```

<a id="sym-410837"></a>

## UInterchangeMeshFactoryNode::GetLodDataCount

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 194 · function

```
int32 UInterchangeMeshFactoryNode::GetLodDataCount() const
```

Возвращает результат LodDependencies.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает LodDependencies.GetCount()
```

<a id="sym-410838"></a>

## UInterchangeMeshFactoryNode::GetLodDataUniqueIds

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 199 · function

```
void UInterchangeMeshFactoryNode::GetLodDataUniqueIds(TArray<FString> & OutLodDataUniqueIds) const
```

Передаёт управление LodDependencies.GetItems с аргументами OutLodDataUniqueIds. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает LodDependencies.GetItems(OutLodDataUniqueIds)
```

<a id="sym-410839"></a>

## UInterchangeMeshFactoryNode::AddLodDataUniqueId

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 204 · function

```
bool UInterchangeMeshFactoryNode::AddLodDataUniqueId(const FString & LodDataUniqueId)
```

Возвращает результат LodDependencies.AddItem с аргументами LodDataUniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает LodDependencies.AddItem(LodDataUniqueId)
```

<a id="sym-410840"></a>

## UInterchangeMeshFactoryNode::RemoveLodDataUniqueId

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 209 · function

```
bool UInterchangeMeshFactoryNode::RemoveLodDataUniqueId(const FString & LodDataUniqueId)
```

Возвращает результат LodDependencies.RemoveItem с аргументами LodDataUniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает LodDependencies.RemoveItem(LodDataUniqueId)
```

<a id="sym-410841"></a>

## UInterchangeMeshFactoryNode::GetCustomVertexColorReplace

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 214 · function

```
bool UInterchangeMeshFactoryNode::GetCustomVertexColorReplace(bool & AttributeValue) const
```

AST с фрагментами · строки 214–217

```
216 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(VertexColorReplace, bool)
```

<a id="sym-410842"></a>

## UInterchangeMeshFactoryNode::SetCustomVertexColorReplace

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 219 · function

```
bool UInterchangeMeshFactoryNode::SetCustomVertexColorReplace(const bool & AttributeValue)
```

AST с фрагментами · строки 219–222

```
221 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(VertexColorReplace, bool)
```

<a id="sym-410843"></a>

## UInterchangeMeshFactoryNode::GetCustomVertexColorIgnore

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 224 · function

```
bool UInterchangeMeshFactoryNode::GetCustomVertexColorIgnore(bool & AttributeValue) const
```

AST с фрагментами · строки 224–227

```
226 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(VertexColorIgnore, bool)
```

<a id="sym-410844"></a>

## UInterchangeMeshFactoryNode::SetCustomVertexColorIgnore

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 229 · function

```
bool UInterchangeMeshFactoryNode::SetCustomVertexColorIgnore(const bool & AttributeValue)
```

AST с фрагментами · строки 229–232

```
231 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(VertexColorIgnore, bool)
```

<a id="sym-410845"></a>

## UInterchangeMeshFactoryNode::GetCustomVertexColorOverride

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 234 · function

```
bool UInterchangeMeshFactoryNode::GetCustomVertexColorOverride(FColor & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 234–237

```
236 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(VertexColorOverride, FColor)
```

<a id="sym-410846"></a>

## UInterchangeMeshFactoryNode::SetCustomVertexColorOverride

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 239 · function

```
bool UInterchangeMeshFactoryNode::SetCustomVertexColorOverride(const FColor & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 239–242

```
241 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(VertexColorOverride, FColor)
```

<a id="sym-410847"></a>

## UInterchangeMeshFactoryNode::GetCustomKeepSectionsSeparate

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 244 · function

```
bool UInterchangeMeshFactoryNode::GetCustomKeepSectionsSeparate(bool & AttributeValue) const
```

AST с фрагментами · строки 244–247

```
246 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(KeepSectionsSeparate, bool)
```

<a id="sym-410848"></a>

## UInterchangeMeshFactoryNode::SetCustomKeepSectionsSeparate

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 249 · function

```
bool UInterchangeMeshFactoryNode::SetCustomKeepSectionsSeparate(const bool & AttributeValue)
```

AST с фрагментами · строки 249–252

```
251 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(KeepSectionsSeparate, bool)
```

<a id="sym-410849"></a>

## UInterchangeMeshFactoryNode::GetCustomImportSockets

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 254 · function

```
bool UInterchangeMeshFactoryNode::GetCustomImportSockets(bool & AttributeValue) const
```

AST с фрагментами · строки 254–257

```
256 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ImportSockets, bool)
```

<a id="sym-410850"></a>

## UInterchangeMeshFactoryNode::SetCustomImportSockets

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 258 · function

```
bool UInterchangeMeshFactoryNode::SetCustomImportSockets(const bool & AttributeValue)
```

AST с фрагментами · строки 258–261

```
260 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ImportSockets, bool)
```

<a id="sym-410851"></a>

## UInterchangeMeshFactoryNode::GetSlotMaterialDependencies

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 263 · function

```
void UInterchangeMeshFactoryNode::GetSlotMaterialDependencies(TMap<FString,FString> & OutMaterialDependencies) const
```

AST · строки 263–286

```
265 Объявляет — bool bKeepSectionsSeparate = false;
266 Вызывает GetCustomKeepSectionsSeparate(bKeepSectionsSeparate)
267 Если (bKeepSectionsSeparate)
269   Записывает в OutMaterialDependencies значение SlotMaterialDependencies.ToMap()
271 Иначе
273   Объявляет — TMap<FString, FString> MaterialDependencies = SlotMaterialDependencies.ToMap();
274   Объявляет — TSet<FString> MaterialUids;
275   Вызывает MaterialUids.Reserve(MaterialDependencies.Num())
276   Вызывает OutMaterialDependencies.Empty(MaterialDependencies.Num())
277   Перебор — for (TPair<FString, FString>& MaterialDependency : MaterialDependencies)
279     Если (!MaterialUids.Contains(MaterialDependency.Value))
281       Вызывает OutMaterialDependencies.Add(MaterialDependency)
282       Вызывает MaterialUids.Add(MaterialDependency.Value)
```

<a id="sym-410852"></a>

## UInterchangeMeshFactoryNode::GetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 288 · function

```
bool UInterchangeMeshFactoryNode::GetSlotMaterialDependencyUid(const FString & SlotName,FString & OutMaterialDependency) const
```

Возвращает результат SlotMaterialDependencies.GetValue с аргументами SlotName, OutMaterialDependency. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает SlotMaterialDependencies.GetValue(SlotName, OutMaterialDependency)
```

<a id="sym-410853"></a>

## UInterchangeMeshFactoryNode::SetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 293 · function

```
bool UInterchangeMeshFactoryNode::SetSlotMaterialDependencyUid(const FString & SlotName,const FString & MaterialDependencyUid)
```

Возвращает результат SlotMaterialDependencies.SetKeyValue с аргументами SlotName, MaterialDependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает SlotMaterialDependencies.SetKeyValue(SlotName, MaterialDependencyUid)
```

<a id="sym-410854"></a>

## UInterchangeMeshFactoryNode::RemoveSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 298 · function

```
bool UInterchangeMeshFactoryNode::RemoveSlotMaterialDependencyUid(const FString & SlotName)
```

AST · строки 298–306

```
300 Если (SlotMaterialDependencies.RemoveKey(SlotName))
302   Вызывает SlotMaterialDependencies.RebuildCache()
303   Возвращает true
305 Возвращает false
```

<a id="sym-410855"></a>

## UInterchangeMeshFactoryNode::ResetSlotMaterialDependencies

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 308 · function

```
bool UInterchangeMeshFactoryNode::ResetSlotMaterialDependencies()
```

AST · строки 308–312

```
310 Вызывает SlotMaterialDependencies.Empty()
311 Возвращает true
```

<a id="sym-410856"></a>

## UInterchangeMeshFactoryNode::GetAssemblyPartDependenciesCount

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 314 · function

```
int32 UInterchangeMeshFactoryNode::GetAssemblyPartDependenciesCount() const
```

Возвращает результат AssemblyPartDependencies.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает AssemblyPartDependencies.GetCount()
```

<a id="sym-410857"></a>

## UInterchangeMeshFactoryNode::GetAssemblyPartDependencies

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 319 · function

```
void UInterchangeMeshFactoryNode::GetAssemblyPartDependencies(TMap<FString,FString> & OutAssemblyPartDependencies) const
```

AST · строки 319–322

```
321 Записывает в OutAssemblyPartDependencies значение AssemblyPartDependencies.ToMap()
```

<a id="sym-410858"></a>

## UInterchangeMeshFactoryNode::SetAssemblyPartDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 324 · function

```
bool UInterchangeMeshFactoryNode::SetAssemblyPartDependencyUid(const FString & MeshUid,const FString & AssemblyPartDependencyUid)
```

Возвращает результат AssemblyPartDependencies.SetKeyValue с аргументами MeshUid, AssemblyPartDependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает AssemblyPartDependencies.SetKeyValue(MeshUid, AssemblyPartDependencyUid)
```

<a id="sym-410859"></a>

## UInterchangeMeshFactoryNode::RemoveAssemblyPartDependencyUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 329 · function

```
bool UInterchangeMeshFactoryNode::RemoveAssemblyPartDependencyUid(const FString & MeshUid)
```

AST · строки 329–337

```
331 Если (AssemblyPartDependencies.RemoveKey(MeshUid))
333   Вызывает AssemblyPartDependencies.RebuildCache()
334   Возвращает true
336 Возвращает false
```

<a id="sym-410860"></a>

## UInterchangeMeshFactoryNode::ResetAssemblyDependencies

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 339 · function

```
bool UInterchangeMeshFactoryNode::ResetAssemblyDependencies()
```

AST · строки 339–343

```
341 Вызывает AssemblyPartDependencies.Empty()
342 Возвращает true
```

<a id="sym-410861"></a>

## UInterchangeMeshFactoryNode::GetCustomLODGroup

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 345 · function

```
bool UInterchangeMeshFactoryNode::GetCustomLODGroup(FName & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 345–348

```
347 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(LODGroup, FName)
```

<a id="sym-410862"></a>

## UInterchangeMeshFactoryNode::SetCustomLODGroup

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 350 · function

```
bool UInterchangeMeshFactoryNode::SetCustomLODGroup(const FName & AttributeValue,bool bAddApplyDelegate)
```

Текст тела в диапазоне Ctags · строки 350–354

```
353 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LODGroup, FName)
```

<a id="sym-410863"></a>

## UInterchangeMeshFactoryNode::GetCustomRecomputeNormals

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 356 · function

```
bool UInterchangeMeshFactoryNode::GetCustomRecomputeNormals(bool & AttributeValue) const
```

AST с фрагментами · строки 356–359

```
358 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(RecomputeNormals, bool)
```

<a id="sym-410864"></a>

## UInterchangeMeshFactoryNode::SetCustomRecomputeNormals

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 361 · function

```
bool UInterchangeMeshFactoryNode::SetCustomRecomputeNormals(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 361–364

```
363 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeMeshFactoryNode, RecomputeNormals, bool)
363 Операция — ;
```

<a id="sym-410865"></a>

## UInterchangeMeshFactoryNode::ApplyCustomRecomputeNormalsToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 366 · function

```
bool UInterchangeMeshFactoryNode::ApplyCustomRecomputeNormalsToAsset(UObject * Asset) const
```

AST с фрагментами · строки 366–369

```
368 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_VALUE_TO_ASSET(RecomputeNormals, bool, bRecomputeNormals)
368 Операция — ;
```

<a id="sym-410866"></a>

## UInterchangeMeshFactoryNode::FillCustomRecomputeNormalsFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 371 · function

```
bool UInterchangeMeshFactoryNode::FillCustomRecomputeNormalsFromAsset(UObject * Asset)
```

AST с фрагментами · строки 371–374

```
373 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_ASSET_TO_VALUE(RecomputeNormals, bool, bRecomputeNormals)
373 Операция — ;
```

<a id="sym-410867"></a>

## UInterchangeMeshFactoryNode::GetCustomRecomputeTangents

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 376 · function

```
bool UInterchangeMeshFactoryNode::GetCustomRecomputeTangents(bool & AttributeValue) const
```

AST с фрагментами · строки 376–379

```
378 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(RecomputeTangents, bool)
```

<a id="sym-410868"></a>

## UInterchangeMeshFactoryNode::SetCustomRecomputeTangents

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 381 · function

```
bool UInterchangeMeshFactoryNode::SetCustomRecomputeTangents(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 381–384

```
383 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeMeshFactoryNode, RecomputeTangents, bool)
383 Операция — ;
```

<a id="sym-410869"></a>

## UInterchangeMeshFactoryNode::ApplyCustomRecomputeTangentsToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 386 · function

```
bool UInterchangeMeshFactoryNode::ApplyCustomRecomputeTangentsToAsset(UObject * Asset) const
```

AST с фрагментами · строки 386–389

```
388 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_VALUE_TO_ASSET(RecomputeTangents, bool, bRecomputeTangents)
388 Операция — ;
```

<a id="sym-410870"></a>

## UInterchangeMeshFactoryNode::FillCustomRecomputeTangentsFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 391 · function

```
bool UInterchangeMeshFactoryNode::FillCustomRecomputeTangentsFromAsset(UObject * Asset)
```

AST с фрагментами · строки 391–394

```
393 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_ASSET_TO_VALUE(RecomputeTangents, bool, bRecomputeTangents)
393 Операция — ;
```

<a id="sym-410871"></a>

## UInterchangeMeshFactoryNode::GetCustomUseMikkTSpace

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 396 · function

```
bool UInterchangeMeshFactoryNode::GetCustomUseMikkTSpace(bool & AttributeValue) const
```

AST с фрагментами · строки 396–399

```
398 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(UseMikkTSpace, bool)
```

<a id="sym-410872"></a>

## UInterchangeMeshFactoryNode::SetCustomUseMikkTSpace

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 401 · function

```
bool UInterchangeMeshFactoryNode::SetCustomUseMikkTSpace(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 401–404

```
403 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeMeshFactoryNode, UseMikkTSpace, bool)
403 Операция — ;
```

<a id="sym-410873"></a>

## UInterchangeMeshFactoryNode::ApplyCustomUseMikkTSpaceToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 406 · function

```
bool UInterchangeMeshFactoryNode::ApplyCustomUseMikkTSpaceToAsset(UObject * Asset) const
```

AST с фрагментами · строки 406–409

```
408 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_VALUE_TO_ASSET(UseMikkTSpace, bool, bUseMikkTSpace)
408 Операция — ;
```

<a id="sym-410874"></a>

## UInterchangeMeshFactoryNode::FillCustomUseMikkTSpaceFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 411 · function

```
bool UInterchangeMeshFactoryNode::FillCustomUseMikkTSpaceFromAsset(UObject * Asset)
```

AST с фрагментами · строки 411–414

```
413 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_ASSET_TO_VALUE(UseMikkTSpace, bool, bUseMikkTSpace)
413 Операция — ;
```

<a id="sym-410875"></a>

## UInterchangeMeshFactoryNode::GetCustomComputeWeightedNormals

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 416 · function

```
bool UInterchangeMeshFactoryNode::GetCustomComputeWeightedNormals(bool & AttributeValue) const
```

AST с фрагментами · строки 416–419

```
418 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ComputeWeightedNormals, bool)
```

<a id="sym-410876"></a>

## UInterchangeMeshFactoryNode::SetCustomComputeWeightedNormals

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 421 · function

```
bool UInterchangeMeshFactoryNode::SetCustomComputeWeightedNormals(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 421–424

```
423 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeMeshFactoryNode, ComputeWeightedNormals, bool)
423 Операция — ;
```

<a id="sym-410877"></a>

## UInterchangeMeshFactoryNode::ApplyCustomComputeWeightedNormalsToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 426 · function

```
bool UInterchangeMeshFactoryNode::ApplyCustomComputeWeightedNormalsToAsset(UObject * Asset) const
```

AST с фрагментами · строки 426–429

```
428 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_VALUE_TO_ASSET(ComputeWeightedNormals, bool, bComputeWeightedNormals)
428 Операция — ;
```

<a id="sym-410878"></a>

## UInterchangeMeshFactoryNode::FillCustomComputeWeightedNormalsFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 431 · function

```
bool UInterchangeMeshFactoryNode::FillCustomComputeWeightedNormalsFromAsset(UObject * Asset)
```

AST с фрагментами · строки 431–434

```
433 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_ASSET_TO_VALUE(ComputeWeightedNormals, bool, bComputeWeightedNormals)
433 Операция — ;
```

<a id="sym-410879"></a>

## UInterchangeMeshFactoryNode::GetCustomUseHighPrecisionTangentBasis

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 436 · function

```
bool UInterchangeMeshFactoryNode::GetCustomUseHighPrecisionTangentBasis(bool & AttributeValue) const
```

AST с фрагментами · строки 436–439

```
438 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(UseHighPrecisionTangentBasis, bool)
```

<a id="sym-410880"></a>

## UInterchangeMeshFactoryNode::SetCustomUseHighPrecisionTangentBasis

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 441 · function

```
bool UInterchangeMeshFactoryNode::SetCustomUseHighPrecisionTangentBasis(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 441–444

```
443 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeMeshFactoryNode, UseHighPrecisionTangentBasis, bool)
443 Операция — ;
```

<a id="sym-410881"></a>

## UInterchangeMeshFactoryNode::ApplyCustomUseHighPrecisionTangentBasisToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 446 · function

```
bool UInterchangeMeshFactoryNode::ApplyCustomUseHighPrecisionTangentBasisToAsset(UObject * Asset) const
```

AST с фрагментами · строки 446–449

```
448 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_VALUE_TO_ASSET(UseHighPrecisionTangentBasis, bool, bUseHighPrecisionTangentBasis)
448 Операция — ;
```

<a id="sym-410882"></a>

## UInterchangeMeshFactoryNode::FillCustomUseHighPrecisionTangentBasisFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 451 · function

```
bool UInterchangeMeshFactoryNode::FillCustomUseHighPrecisionTangentBasisFromAsset(UObject * Asset)
```

AST с фрагментами · строки 451–454

```
453 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_ASSET_TO_VALUE(UseHighPrecisionTangentBasis, bool, bUseHighPrecisionTangentBasis)
453 Операция — ;
```

<a id="sym-410883"></a>

## UInterchangeMeshFactoryNode::GetCustomUseFullPrecisionUVs

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 456 · function

```
bool UInterchangeMeshFactoryNode::GetCustomUseFullPrecisionUVs(bool & AttributeValue) const
```

AST с фрагментами · строки 456–459

```
458 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(UseFullPrecisionUVs, bool)
```

<a id="sym-410884"></a>

## UInterchangeMeshFactoryNode::SetCustomUseFullPrecisionUVs

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 461 · function

```
bool UInterchangeMeshFactoryNode::SetCustomUseFullPrecisionUVs(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 461–464

```
463 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeMeshFactoryNode, UseFullPrecisionUVs, bool)
463 Операция — ;
```

<a id="sym-410885"></a>

## UInterchangeMeshFactoryNode::ApplyCustomUseFullPrecisionUVsToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 466 · function

```
bool UInterchangeMeshFactoryNode::ApplyCustomUseFullPrecisionUVsToAsset(UObject * Asset) const
```

AST с фрагментами · строки 466–469

```
468 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_VALUE_TO_ASSET(UseFullPrecisionUVs, bool, bUseFullPrecisionUVs)
468 Операция — ;
```

<a id="sym-410886"></a>

## UInterchangeMeshFactoryNode::FillCustomUseFullPrecisionUVsFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 471 · function

```
bool UInterchangeMeshFactoryNode::FillCustomUseFullPrecisionUVsFromAsset(UObject * Asset)
```

AST с фрагментами · строки 471–474

```
473 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_ASSET_TO_VALUE(UseFullPrecisionUVs, bool, bUseFullPrecisionUVs)
473 Операция — ;
```

<a id="sym-410887"></a>

## UInterchangeMeshFactoryNode::GetCustomUseBackwardsCompatibleF16TruncUVs

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 476 · function

```
bool UInterchangeMeshFactoryNode::GetCustomUseBackwardsCompatibleF16TruncUVs(bool & AttributeValue) const
```

AST с фрагментами · строки 476–479

```
478 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(UseBackwardsCompatibleF16TruncUVs, bool)
```

<a id="sym-410888"></a>

## UInterchangeMeshFactoryNode::SetCustomUseBackwardsCompatibleF16TruncUVs

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 481 · function

```
bool UInterchangeMeshFactoryNode::SetCustomUseBackwardsCompatibleF16TruncUVs(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 481–484

```
483 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeMeshFactoryNode, UseBackwardsCompatibleF16TruncUVs, bool)
483 Операция — ;
```

<a id="sym-410889"></a>

## UInterchangeMeshFactoryNode::ApplyCustomUseBackwardsCompatibleF16TruncUVsToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 486 · function

```
bool UInterchangeMeshFactoryNode::ApplyCustomUseBackwardsCompatibleF16TruncUVsToAsset(UObject * Asset) const
```

AST с фрагментами · строки 486–489

```
488 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_VALUE_TO_ASSET(UseBackwardsCompatibleF16TruncUVs, bool, bUseBackwardsCompatibleF16TruncUVs)
488 Операция — ;
```

<a id="sym-410890"></a>

## UInterchangeMeshFactoryNode::FillCustomUseBackwardsCompatibleF16TruncUVsFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 490 · function

```
bool UInterchangeMeshFactoryNode::FillCustomUseBackwardsCompatibleF16TruncUVsFromAsset(UObject * Asset)
```

AST с фрагментами · строки 490–493

```
492 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_ASSET_TO_VALUE(UseBackwardsCompatibleF16TruncUVs, bool, bUseBackwardsCompatibleF16TruncUVs)
492 Операция — ;
```

<a id="sym-410891"></a>

## UInterchangeMeshFactoryNode::GetCustomRemoveDegenerates

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 495 · function

```
bool UInterchangeMeshFactoryNode::GetCustomRemoveDegenerates(bool & AttributeValue) const
```

AST с фрагментами · строки 495–498

```
497 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(RemoveDegenerates, bool)
```

<a id="sym-410892"></a>

## UInterchangeMeshFactoryNode::SetCustomRemoveDegenerates

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 500 · function

```
bool UInterchangeMeshFactoryNode::SetCustomRemoveDegenerates(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 500–503

```
502 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeMeshFactoryNode, RemoveDegenerates, bool)
502 Операция — ;
```

<a id="sym-410893"></a>

## UInterchangeMeshFactoryNode::ApplyCustomRemoveDegeneratesToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 505 · function

```
bool UInterchangeMeshFactoryNode::ApplyCustomRemoveDegeneratesToAsset(UObject * Asset) const
```

AST с фрагментами · строки 505–508

```
507 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_VALUE_TO_ASSET(RemoveDegenerates, bool, bRemoveDegenerates)
507 Операция — ;
```

<a id="sym-410894"></a>

## UInterchangeMeshFactoryNode::FillCustomRemoveDegeneratesFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 510 · function

```
bool UInterchangeMeshFactoryNode::FillCustomRemoveDegeneratesFromAsset(UObject * Asset)
```

AST с фрагментами · строки 510–513

```
512 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_MESH_BUILD_ASSET_TO_VALUE(RemoveDegenerates, bool, bRemoveDegenerates)
512 Операция — ;
```

<a id="sym-410895"></a>

## UInterchangeMeshFactoryNode::CopyWithObject

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 515 · function

```
void UInterchangeMeshFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 515–536

```
517 Вызывает Super::CopyWithObject(SourceNode, Object)
519 Если (const UInterchangeMeshFactoryNode* MeshFactoryNode = Cast<UInterchangeMeshFactoryNode>(SourceNode))
521   Ветка препроцессора — #if WITH_ENGINE
523     Вызывает SetNodeClassFromClassAttribute()
526   Объявляет — UClass* Class = GetObjectClass();
527   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeMeshFactoryNode, RecomputeNormals, bool, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeMeshFactoryNode, RecomputeTangents, bool, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeMeshFactoryNode, UseMikkTSpace, bool, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeMeshFactoryNode, ComputeWeightedNormals, bool, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeMeshFactoryNode, UseHighPrecisionTangentBasis, bool, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeMeshFactoryNode, UseFullPrecisionUVs, bool, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeMeshFactoryNode, UseBackwardsCompatibleF16TruncUVs, bool, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeMeshFactoryNode, RemoveDegenerates, bool, Class)
```

<a id="sym-410896"></a>

## UInterchangeMeshFactoryNode::GetPayloadKeyStringAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 538 · function

```
bool UInterchangeMeshFactoryNode::GetPayloadKeyStringAttribute(const FString & PayloadAttributeKey,FString & Value)
```

Возвращает результат GetStringAttribute с аргументами UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает GetStringAttribute(UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value)
```

<a id="sym-410897"></a>

## UInterchangeMeshFactoryNode::AddPayloadKeyStringAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 543 · function

```
bool UInterchangeMeshFactoryNode::AddPayloadKeyStringAttribute(const FString & PayloadAttributeKey,const FString & Value)
```

Возвращает результат AddStringAttribute с аргументами UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает AddStringAttribute(UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value)
```

<a id="sym-410898"></a>

## UInterchangeMeshFactoryNode::GetPayloadKeyFloatAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 548 · function

```
bool UInterchangeMeshFactoryNode::GetPayloadKeyFloatAttribute(const FString & PayloadAttributeKey,float & Value)
```

Возвращает результат GetFloatAttribute с аргументами UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–551

```
550 Возвращает GetFloatAttribute(UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value)
```

<a id="sym-410899"></a>

## UInterchangeMeshFactoryNode::AddPayloadKeyFloatAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 553 · function

```
bool UInterchangeMeshFactoryNode::AddPayloadKeyFloatAttribute(const FString & PayloadAttributeKey,float Value)
```

Возвращает результат AddFloatAttribute с аргументами UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–556

```
555 Возвращает AddFloatAttribute(UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value)
```

<a id="sym-410900"></a>

## UInterchangeMeshFactoryNode::GetPayloadKeyInt32Attribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 558 · function

```
bool UInterchangeMeshFactoryNode::GetPayloadKeyInt32Attribute(const FString & PayloadAttributeKey,int32 & Value)
```

Возвращает результат GetInt32Attribute с аргументами UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает GetInt32Attribute(UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value)
```

<a id="sym-410901"></a>

## UInterchangeMeshFactoryNode::AddPayloadKeyInt32Attribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 563 · function

```
bool UInterchangeMeshFactoryNode::AddPayloadKeyInt32Attribute(const FString & PayloadAttributeKey,int32 Value)
```

Возвращает результат AddInt32Attribute с аргументами UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает AddInt32Attribute(UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value)
```

<a id="sym-410902"></a>

## UInterchangeMeshFactoryNode::GetPayloadKeyBooleanAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 568 · function

```
bool UInterchangeMeshFactoryNode::GetPayloadKeyBooleanAttribute(const FString & PayloadAttributeKey,bool & Value)
```

Возвращает результат GetBooleanAttribute с аргументами UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает GetBooleanAttribute(UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value)
```

<a id="sym-410903"></a>

## UInterchangeMeshFactoryNode::AddPayloadKeyBooleanAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 573 · function

```
bool UInterchangeMeshFactoryNode::AddPayloadKeyBooleanAttribute(const FString & PayloadAttributeKey,bool Value)
```

Возвращает результат AddBooleanAttribute с аргументами UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает AddBooleanAttribute(UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value)
```

<a id="sym-410904"></a>

## UInterchangeMeshFactoryNode::GetPayloadKeyDoubleAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 578 · function

```
bool UInterchangeMeshFactoryNode::GetPayloadKeyDoubleAttribute(const FString & PayloadAttributeKey,double & Value)
```

Возвращает результат GetDoubleAttribute с аргументами UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает GetDoubleAttribute(UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value)
```

<a id="sym-410905"></a>

## UInterchangeMeshFactoryNode::AddPayloadKeyDoubleAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 583 · function

```
bool UInterchangeMeshFactoryNode::AddPayloadKeyDoubleAttribute(const FString & PayloadAttributeKey,double Value)
```

Возвращает результат AddDoubleAttribute с аргументами UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает AddDoubleAttribute(UE::Interchange::PayloadPrefix + PayloadAttributeKey, Value)
```

<a id="sym-410906"></a>

## UInterchangeMeshFactoryNode::CopyPayloadKeyStorageAttributes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeMeshFactoryNode.cpp, строка 588 · function

```
void UInterchangeMeshFactoryNode::CopyPayloadKeyStorageAttributes(const UInterchangeBaseNode * SourceNode,UE::Interchange::FAttributeStorage & DestinationStorage)
```

AST · строки 588–608

```
590 Объявляет — TArray<UE::Interchange::FAttributeKey> AttributeKeys;
591 Вызывает SourceNode->GetAttributeKeys(AttributeKeys)
593 Объявляет — TArray<TPair<UE::Interchange::FAttributeKey, UE::Interchange::FAttributeKey>> PayloadKeys;
594 Вызывает PayloadKeys.Reserve(AttributeKeys.Num())
595 Перебор — for (const UE::Interchange::FAttributeKey& AttributeKey : AttributeKeys)
597   Объявляет — constexpr size_t Length = std::char_traits<TCHAR>::length(UE::Interchange::PayloadPrefix);
598   Если (AttributeKey.Key.StartsWith(UE::Interchange::PayloadPrefix, Length))
600     Объявляет — UE::Interchange::FAttributeKey PayloadKey = AttributeKey;
601     Вызывает PayloadKey.Key.RemoveFromStart(UE::Interchange::PayloadPrefix, Length)
602     Вызывает PayloadKeys.Emplace(AttributeKey, MoveTemp(PayloadKey))
605 Вызывает PayloadKeys.Shrink()
607 Вызывает UInterchangeBaseNode::CopyStorageAttributes(SourceNode, DestinationStorage, PayloadKeys)
```

<a id="sym-410907"></a>

## UInterchangeSceneComponentFactoryNode::UInterchangeSceneComponentFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 15 · function

```
UInterchangeSceneComponentFactoryNode::UInterchangeSceneComponentFactoryNode()
```

AST · строки 15–18

```
17 Вызывает ComponentUids.Initialize(Attributes, TEXT("__ComponentUids__Key"))
```

<a id="sym-410908"></a>

## UInterchangeSceneComponentFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 20 · function

```
FString UInterchangeSceneComponentFactoryNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "UInterchangeSceneComponentFactoryNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TEXT("UInterchangeSceneComponentFactoryNode")
```

<a id="sym-410909"></a>

## UInterchangeSceneComponentFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 25 · function

```
UClass * UInterchangeSceneComponentFactoryNode::GetObjectClass() const
```

AST · строки 25–32

```
27 Ветка препроцессора — #if WITH_ENGINE
28   Возвращает USceneComponent::StaticClass()
29   Ветка препроцессора — #else
30     Возвращает nullptr
```

<a id="sym-410910"></a>

## UInterchangeSceneComponentFactoryNode::AddComponentUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 35 · function

```
bool UInterchangeSceneComponentFactoryNode::AddComponentUid(const FString & ComponentUid)
```

Возвращает результат ComponentUids.AddItem с аргументами ComponentUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает ComponentUids.AddItem(ComponentUid)
```

<a id="sym-410911"></a>

## UInterchangeSceneComponentFactoryNode::GetComponentUids

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 40 · function

```
void UInterchangeSceneComponentFactoryNode::GetComponentUids(TArray<FString> & OutComponentUids) const
```

Передаёт управление ComponentUids.GetItems с аргументами OutComponentUids. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает ComponentUids.GetItems(OutComponentUids)
```

<a id="sym-410912"></a>

## UInterchangeSceneComponentFactoryNode::GetCustomLocalTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 46 · function

```
bool UInterchangeSceneComponentFactoryNode::GetCustomLocalTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами LocalTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(LocalTransform, FTransform)
```

<a id="sym-410913"></a>

## UInterchangeSceneComponentFactoryNode::SetCustomLocalTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 51 · function

```
bool UInterchangeSceneComponentFactoryNode::SetCustomLocalTransform(const FTransform & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами LocalTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LocalTransform, FTransform)
```

<a id="sym-410914"></a>

## UInterchangeSceneComponentFactoryNode::GetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 57 · function

```
bool UInterchangeSceneComponentFactoryNode::GetCustomComponentVisibility(bool & AttributeValue) const
```

AST с фрагментами · строки 57–60

```
59 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ComponentVisibility, bool)
59 Операция — ;
```

<a id="sym-410915"></a>

## UInterchangeSceneComponentFactoryNode::SetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 62 · function

```
bool UInterchangeSceneComponentFactoryNode::SetCustomComponentVisibility(const bool & AttributeValue)
```

AST с фрагментами · строки 62–65

```
64 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ComponentVisibility, bool)
64 Операция — ;
```

<a id="sym-410916"></a>

## UInterchangeInstancedStaticMeshComponentFactoryNode::UInterchangeInstancedStaticMeshComponentFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 69 · function

```
UInterchangeInstancedStaticMeshComponentFactoryNode::UInterchangeInstancedStaticMeshComponentFactoryNode()
```

AST · строки 69–72

```
71 Вызывает InstanceTransforms.Initialize(Attributes, TEXT("__InstanceTransforms__"))
```

<a id="sym-410917"></a>

## UInterchangeInstancedStaticMeshComponentFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 74 · function

```
FString UInterchangeInstancedStaticMeshComponentFactoryNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "UInterchangeInstancedStaticMeshComponentFactoryNode ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает TEXT("UInterchangeInstancedStaticMeshComponentFactoryNode ")
```

<a id="sym-410918"></a>

## UInterchangeInstancedStaticMeshComponentFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 79 · function

```
UClass * UInterchangeInstancedStaticMeshComponentFactoryNode::GetObjectClass() const
```

AST · строки 79–95

```
81 Ветка препроцессора — #if WITH_ENGINE
82   Объявляет — bool bHierarchicalISM = false;
83   Вызывает GetCustomHierarchicalISM(bHierarchicalISM)
84   Если (bHierarchicalISM)
86     Возвращает UHierarchicalInstancedStaticMeshComponent::StaticClass()
88   Иначе
90     Возвращает UInstancedStaticMeshComponent::StaticClass()
92   Ветка препроцессора — #else
93     Возвращает nullptr
```

<a id="sym-410919"></a>

## UInterchangeInstancedStaticMeshComponentFactoryNode::AddInstanceTransform

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 97 · function

```
void UInterchangeInstancedStaticMeshComponentFactoryNode::AddInstanceTransform(const FTransform & InstanceTransform)
```

Передаёт управление InstanceTransforms.AddItem с аргументами InstanceTransform. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает InstanceTransforms.AddItem(InstanceTransform)
```

<a id="sym-410920"></a>

## UInterchangeInstancedStaticMeshComponentFactoryNode::AddInstanceTransforms

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 102 · function

```
void UInterchangeInstancedStaticMeshComponentFactoryNode::AddInstanceTransforms(const TArray<FTransform> & InInstanceTransforms)
```

AST · строки 102–108

```
104 Перебор — for (const FTransform& InstanceTransform : InInstanceTransforms)
106   Вызывает InstanceTransforms.AddItem(InstanceTransform)
```

<a id="sym-410921"></a>

## UInterchangeInstancedStaticMeshComponentFactoryNode::GetInstanceTransforms

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 110 · function

```
void UInterchangeInstancedStaticMeshComponentFactoryNode::GetInstanceTransforms(TArray<FTransform> & OutInstanceTransforms) const
```

Передаёт управление InstanceTransforms.GetItems с аргументами OutInstanceTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает InstanceTransforms.GetItems(OutInstanceTransforms)
```

<a id="sym-410922"></a>

## UInterchangeInstancedStaticMeshComponentFactoryNode::GetCustomInstancedAssetUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 115 · function

```
bool UInterchangeInstancedStaticMeshComponentFactoryNode::GetCustomInstancedAssetUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами AssetInstanceUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(AssetInstanceUid, FString)
```

<a id="sym-410923"></a>

## UInterchangeInstancedStaticMeshComponentFactoryNode::SetCustomInstancedAssetUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 120 · function

```
bool UInterchangeInstancedStaticMeshComponentFactoryNode::SetCustomInstancedAssetUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами AssetInstanceUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AssetInstanceUid, FString)
```

<a id="sym-410924"></a>

## UInterchangeInstancedStaticMeshComponentFactoryNode::GetCustomHierarchicalISM

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 125 · function

```
bool UInterchangeInstancedStaticMeshComponentFactoryNode::GetCustomHierarchicalISM(bool & AttributeValue) const
```

AST с фрагментами · строки 125–128

```
127 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(HierarchicalISM, bool)
127 Операция — ;
```

<a id="sym-410925"></a>

## UInterchangeInstancedStaticMeshComponentFactoryNode::SetCustomHierarchicalISM

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneComponentFactoryNodes.cpp, строка 130 · function

```
bool UInterchangeInstancedStaticMeshComponentFactoryNode::SetCustomHierarchicalISM(const bool & AttributeValue)
```

AST с фрагментами · строки 130–133

```
132 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(HierarchicalISM, bool)
132 Операция — ;
```

<a id="sym-410926"></a>

## UInterchangeSceneImportAssetFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneImportAssetFactoryNode.cpp, строка 9 · function

```
UClass * UInterchangeSceneImportAssetFactoryNode::GetObjectClass() const
```

Возвращает результат UInterchangeSceneImportAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает UInterchangeSceneImportAsset::StaticClass()
```

<a id="sym-410927"></a>

## UInterchangeSceneVariantSetsFactoryNode::UInterchangeSceneVariantSetsFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneVariantSetsFactoryNode.cpp, строка 9 · function

```
UInterchangeSceneVariantSetsFactoryNode::UInterchangeSceneVariantSetsFactoryNode()
```

AST · строки 9–12

```
11 Вызывает CustomVariantSetUids.Initialize(Attributes, TEXT("VariantSetUids"))
```

<a id="sym-410928"></a>

## UInterchangeSceneVariantSetsFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneVariantSetsFactoryNode.cpp, строка 14 · function

```
UClass * UInterchangeSceneVariantSetsFactoryNode::GetObjectClass() const
```

Возвращает результат ULevelVariantSets::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает ULevelVariantSets::StaticClass()
```

<a id="sym-410929"></a>

## UInterchangeSceneVariantSetsFactoryNode::GetCustomVariantSetUidCount

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneVariantSetsFactoryNode.cpp, строка 19 · function

```
int32 UInterchangeSceneVariantSetsFactoryNode::GetCustomVariantSetUidCount() const
```

Возвращает результат CustomVariantSetUids.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает CustomVariantSetUids.GetCount()
```

<a id="sym-410930"></a>

## UInterchangeSceneVariantSetsFactoryNode::GetCustomVariantSetUids

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneVariantSetsFactoryNode.cpp, строка 24 · function

```
void UInterchangeSceneVariantSetsFactoryNode::GetCustomVariantSetUids(TArray<FString> & OutVariantSetUids) const
```

Передаёт управление CustomVariantSetUids.GetItems с аргументами OutVariantSetUids. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает CustomVariantSetUids.GetItems(OutVariantSetUids)
```

<a id="sym-410931"></a>

## UInterchangeSceneVariantSetsFactoryNode::GetCustomVariantSetUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneVariantSetsFactoryNode.cpp, строка 29 · function

```
void UInterchangeSceneVariantSetsFactoryNode::GetCustomVariantSetUid(const int32 Index,FString & OutVariantSetUid) const
```

Передаёт управление CustomVariantSetUids.GetItem с аргументами Index, OutVariantSetUid. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает CustomVariantSetUids.GetItem(Index, OutVariantSetUid)
```

<a id="sym-410932"></a>

## UInterchangeSceneVariantSetsFactoryNode::AddCustomVariantSetUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneVariantSetsFactoryNode.cpp, строка 34 · function

```
bool UInterchangeSceneVariantSetsFactoryNode::AddCustomVariantSetUid(const FString & VariantSetUid)
```

Возвращает результат CustomVariantSetUids.AddItem с аргументами VariantSetUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает CustomVariantSetUids.AddItem(VariantSetUid)
```

<a id="sym-410933"></a>

## UInterchangeSceneVariantSetsFactoryNode::RemoveCustomVariantSetUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSceneVariantSetsFactoryNode.cpp, строка 39 · function

```
bool UInterchangeSceneVariantSetsFactoryNode::RemoveCustomVariantSetUid(const FString & VariantSetUid)
```

Возвращает результат CustomVariantSetUids.RemoveItem с аргументами VariantSetUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает CustomVariantSetUids.RemoveItem(VariantSetUid)
```

<a id="sym-410934"></a>

## UInterchangeSkeletalMeshFactoryNode::UInterchangeSkeletalMeshFactoryNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 53 · function

```
UInterchangeSkeletalMeshFactoryNode::UInterchangeSkeletalMeshFactoryNode()
```

Выполняет присваивание AssetClass из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в AssetClass значение nullptr
```

<a id="sym-410935"></a>

## UInterchangeSkeletalMeshFactoryNode::InitializeSkeletalMeshNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 58 · function

```
void UInterchangeSkeletalMeshFactoryNode::InitializeSkeletalMeshNode(const FString & UniqueID,const FString & DisplayLabel,const FString & InAssetClass,UInterchangeBaseNodeContainer * NodeContainer)
```

AST · строки 58–66

```
60 Записывает в bIsNodeClassInitialized значение false
61 Вызывает NodeContainer->SetupNode(this, UniqueID, DisplayLabel, EInterchangeNodeContainerType::FactoryData)
63 Объявляет — FString OperationName = GetTypeName() + TEXT(".SetAssetClassName");
64 Вызывает InterchangePrivateNodeBase::SetCustomAttribute<FString>(*Attributes, ClassNameAttributeKey, OperationName, InAssetClass)
65 Вызывает FillAssetClassFromAttribute()
```

<a id="sym-410936"></a>

## UInterchangeSkeletalMeshFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 68 · function

```
FString UInterchangeSkeletalMeshFactoryNode::GetTypeName() const
```

AST · строки 68–72

```
70 Объявляет — const FString TypeName = TEXT("SkeletalMeshNode");
71 Возвращает TypeName
```

<a id="sym-410937"></a>

## UInterchangeSkeletalMeshFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 74 · function

```
UClass * UInterchangeSkeletalMeshFactoryNode::GetObjectClass() const
```

AST · строки 74–78

```
76 Вызывает ensure(bIsNodeClassInitialized)
77 Возвращает AssetClass.Get() != nullptr ? AssetClass.Get() : USkeletalMesh::StaticClass()
```

<a id="sym-410938"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomSkeletonSoftObjectPath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 80 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomSkeletonSoftObjectPath(FSoftObjectPath & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 80–83

```
82 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SkeletonSoftObjectPath, FSoftObjectPath)
```

<a id="sym-410939"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomSkeletonSoftObjectPath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 85 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomSkeletonSoftObjectPath(const FSoftObjectPath & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 85–88

```
87 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SkeletonSoftObjectPath, FSoftObjectPath)
```

<a id="sym-410940"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomImportMorphTarget

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 90 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomImportMorphTarget(bool & AttributeValue) const
```

AST с фрагментами · строки 90–93

```
92 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ImportMorphTarget, bool)
```

<a id="sym-410941"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomImportMorphTarget

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 95 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomImportMorphTarget(const bool & AttributeValue)
```

AST с фрагментами · строки 95–98

```
97 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ImportMorphTarget, bool)
```

<a id="sym-410942"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomAddCurveMetadataToSkeleton

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 100 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomAddCurveMetadataToSkeleton(bool & AttributeValue) const
```

AST с фрагментами · строки 100–103

```
102 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AddCurveMetadataToSkeleton, bool)
102 Операция — ;
```

<a id="sym-410943"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomAddCurveMetadataToSkeleton

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 105 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomAddCurveMetadataToSkeleton(const bool & AttributeValue)
```

AST с фрагментами · строки 105–108

```
107 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AddCurveMetadataToSkeleton, bool)
107 Операция — ;
```

<a id="sym-410944"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomImportVertexAttributes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 110 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomImportVertexAttributes(bool & AttributeValue) const
```

AST с фрагментами · строки 110–113

```
112 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ImportVertexAttributes, bool)
```

<a id="sym-410945"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomImportVertexAttributes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 115 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomImportVertexAttributes(const bool & AttributeValue)
```

AST с фрагментами · строки 115–118

```
117 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ImportVertexAttributes, bool)
```

<a id="sym-410946"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomCreatePhysicsAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 120 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomCreatePhysicsAsset(bool & AttributeValue) const
```

AST с фрагментами · строки 120–123

```
122 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(CreatePhysicsAsset, bool)
```

<a id="sym-410947"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomCreatePhysicsAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 125 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomCreatePhysicsAsset(const bool & AttributeValue)
```

AST с фрагментами · строки 125–128

```
127 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(CreatePhysicsAsset, bool)
```

<a id="sym-410948"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomPhysicAssetSoftObjectPath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 130 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomPhysicAssetSoftObjectPath(FSoftObjectPath & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 130–133

```
132 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(PhysicAssetSoftObjectPath, FSoftObjectPath)
```

<a id="sym-410949"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomPhysicAssetSoftObjectPath

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 135 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomPhysicAssetSoftObjectPath(const FSoftObjectPath & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 135–138

```
137 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(PhysicAssetSoftObjectPath, FSoftObjectPath)
```

<a id="sym-410950"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomUseHighPrecisionSkinWeights

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 140 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomUseHighPrecisionSkinWeights(bool & AttributeValue) const
```

AST с фрагментами · строки 140–143

```
142 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(UseHighPrecisionSkinWeights, bool)
```

<a id="sym-410951"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomUseHighPrecisionSkinWeights

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 144 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomUseHighPrecisionSkinWeights(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 144–147

```
146 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeSkeletalMeshFactoryNode, UseHighPrecisionSkinWeights, bool)
146 Операция — ;
```

<a id="sym-410952"></a>

## UInterchangeSkeletalMeshFactoryNode::ApplyCustomUseHighPrecisionSkinWeightsToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 148 · function

```
bool UInterchangeSkeletalMeshFactoryNode::ApplyCustomUseHighPrecisionSkinWeightsToAsset(UObject * Asset) const
```

AST с фрагментами · строки 148–151

```
150 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_SKELETAL_BUILD_VALUE_TO_ASSET(UseHighPrecisionSkinWeights, bool, bUseHighPrecisionSkinWeights)
150 Операция — ;
```

<a id="sym-410953"></a>

## UInterchangeSkeletalMeshFactoryNode::FillCustomUseHighPrecisionSkinWeightsFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 152 · function

```
bool UInterchangeSkeletalMeshFactoryNode::FillCustomUseHighPrecisionSkinWeightsFromAsset(UObject * Asset)
```

AST с фрагментами · строки 152–155

```
154 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_SKELETALMESH_BUILD_ASSET_TO_VALUE(UseHighPrecisionSkinWeights, bool, bUseHighPrecisionSkinWeights)
154 Операция — ;
```

<a id="sym-410954"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomThresholdPosition

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 157 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomThresholdPosition(float & AttributeValue) const
```

AST с фрагментами · строки 157–160

```
159 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ThresholdPosition, float)
```

<a id="sym-410955"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomThresholdPosition

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 161 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomThresholdPosition(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 161–164

```
163 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeSkeletalMeshFactoryNode, ThresholdPosition, float)
163 Операция — ;
```

<a id="sym-410956"></a>

## UInterchangeSkeletalMeshFactoryNode::ApplyCustomThresholdPositionToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 165 · function

```
bool UInterchangeSkeletalMeshFactoryNode::ApplyCustomThresholdPositionToAsset(UObject * Asset) const
```

AST с фрагментами · строки 165–168

```
167 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_SKELETAL_BUILD_VALUE_TO_ASSET(ThresholdPosition, float, ThresholdPosition)
167 Операция — ;
```

<a id="sym-410957"></a>

## UInterchangeSkeletalMeshFactoryNode::FillCustomThresholdPositionFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 169 · function

```
bool UInterchangeSkeletalMeshFactoryNode::FillCustomThresholdPositionFromAsset(UObject * Asset)
```

AST с фрагментами · строки 169–172

```
171 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_SKELETALMESH_BUILD_ASSET_TO_VALUE(ThresholdPosition, float, ThresholdPosition)
171 Операция — ;
```

<a id="sym-410958"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomThresholdTangentNormal

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 174 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomThresholdTangentNormal(float & AttributeValue) const
```

AST с фрагментами · строки 174–177

```
176 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ThresholdTangentNormal, float)
```

<a id="sym-410959"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomThresholdTangentNormal

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 178 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomThresholdTangentNormal(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 178–181

```
180 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeSkeletalMeshFactoryNode, ThresholdTangentNormal, float)
180 Операция — ;
```

<a id="sym-410960"></a>

## UInterchangeSkeletalMeshFactoryNode::ApplyCustomThresholdTangentNormalToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 182 · function

```
bool UInterchangeSkeletalMeshFactoryNode::ApplyCustomThresholdTangentNormalToAsset(UObject * Asset) const
```

AST с фрагментами · строки 182–185

```
184 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_SKELETAL_BUILD_VALUE_TO_ASSET(ThresholdTangentNormal, float, ThresholdTangentNormal)
184 Операция — ;
```

<a id="sym-410961"></a>

## UInterchangeSkeletalMeshFactoryNode::FillCustomThresholdTangentNormalFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 186 · function

```
bool UInterchangeSkeletalMeshFactoryNode::FillCustomThresholdTangentNormalFromAsset(UObject * Asset)
```

AST с фрагментами · строки 186–189

```
188 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_SKELETALMESH_BUILD_ASSET_TO_VALUE(ThresholdTangentNormal, float, ThresholdTangentNormal)
188 Операция — ;
```

<a id="sym-410962"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomThresholdUV

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 191 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomThresholdUV(float & AttributeValue) const
```

AST с фрагментами · строки 191–194

```
193 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ThresholdUV, float)
```

<a id="sym-410963"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomThresholdUV

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 195 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomThresholdUV(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 195–198

```
197 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeSkeletalMeshFactoryNode, ThresholdUV, float)
197 Операция — ;
```

<a id="sym-410964"></a>

## UInterchangeSkeletalMeshFactoryNode::ApplyCustomThresholdUVToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 199 · function

```
bool UInterchangeSkeletalMeshFactoryNode::ApplyCustomThresholdUVToAsset(UObject * Asset) const
```

AST с фрагментами · строки 199–202

```
201 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_SKELETAL_BUILD_VALUE_TO_ASSET(ThresholdUV, float, ThresholdUV)
201 Операция — ;
```

<a id="sym-410965"></a>

## UInterchangeSkeletalMeshFactoryNode::FillCustomThresholdUVFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 203 · function

```
bool UInterchangeSkeletalMeshFactoryNode::FillCustomThresholdUVFromAsset(UObject * Asset)
```

AST с фрагментами · строки 203–206

```
205 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_SKELETALMESH_BUILD_ASSET_TO_VALUE(ThresholdUV, float, ThresholdUV)
205 Операция — ;
```

<a id="sym-410966"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomMorphThresholdPosition

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 208 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomMorphThresholdPosition(float & AttributeValue) const
```

AST с фрагментами · строки 208–211

```
210 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(MorphThresholdPosition, float)
```

<a id="sym-410967"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomMorphThresholdPosition

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 212 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomMorphThresholdPosition(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 212–215

```
214 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeSkeletalMeshFactoryNode, MorphThresholdPosition, float)
214 Операция — ;
```

<a id="sym-410968"></a>

## UInterchangeSkeletalMeshFactoryNode::ApplyCustomMorphThresholdPositionToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 216 · function

```
bool UInterchangeSkeletalMeshFactoryNode::ApplyCustomMorphThresholdPositionToAsset(UObject * Asset) const
```

AST с фрагментами · строки 216–219

```
218 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_SKELETAL_BUILD_VALUE_TO_ASSET(MorphThresholdPosition, float, MorphThresholdPosition)
218 Операция — ;
```

<a id="sym-410969"></a>

## UInterchangeSkeletalMeshFactoryNode::FillCustomMorphThresholdPositionFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 220 · function

```
bool UInterchangeSkeletalMeshFactoryNode::FillCustomMorphThresholdPositionFromAsset(UObject * Asset)
```

AST с фрагментами · строки 220–223

```
222 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_SKELETALMESH_BUILD_ASSET_TO_VALUE(MorphThresholdPosition, float, MorphThresholdPosition)
222 Операция — ;
```

<a id="sym-410970"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomBoneInfluenceLimit

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 225 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomBoneInfluenceLimit(int32 & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 225–228

```
227 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(BoneInfluenceLimit, int32)
```

<a id="sym-410971"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomBoneInfluenceLimit

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 229 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomBoneInfluenceLimit(const int32 & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE с аргументами UInterchangeSkeletalMeshFactoryNode, BoneInfluenceLimit, int32. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_WITH_CUSTOM_DELEGATE(UInterchangeSkeletalMeshFactoryNode, BoneInfluenceLimit, int32)
```

<a id="sym-410972"></a>

## UInterchangeSkeletalMeshFactoryNode::ApplyCustomBoneInfluenceLimitToAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 233 · function

```
bool UInterchangeSkeletalMeshFactoryNode::ApplyCustomBoneInfluenceLimitToAsset(UObject * Asset) const
```

Передаёт управление IMPLEMENT_SKELETAL_BUILD_VALUE_TO_ASSET с аргументами BoneInfluenceLimit, int32, BoneInfluenceLimit. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает IMPLEMENT_SKELETAL_BUILD_VALUE_TO_ASSET(BoneInfluenceLimit, int32, BoneInfluenceLimit)
```

<a id="sym-410973"></a>

## UInterchangeSkeletalMeshFactoryNode::FillCustomBoneInfluenceLimitFromAsset

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 237 · function

```
bool UInterchangeSkeletalMeshFactoryNode::FillCustomBoneInfluenceLimitFromAsset(UObject * Asset)
```

Передаёт управление IMPLEMENT_SKELETALMESH_BUILD_ASSET_TO_VALUE с аргументами BoneInfluenceLimit, int32, BoneInfluenceLimit. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает IMPLEMENT_SKELETALMESH_BUILD_ASSET_TO_VALUE(BoneInfluenceLimit, int32, BoneInfluenceLimit)
```

<a id="sym-410974"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomMergeMorphTargetShapeWithSameName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 242 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomMergeMorphTargetShapeWithSameName(bool & AttributeValue) const
```

AST с фрагментами · строки 242–245

```
244 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(MergeMorphTargetShapeWithSameName, bool)
```

<a id="sym-410975"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomMergeMorphTargetShapeWithSameName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 246 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomMergeMorphTargetShapeWithSameName(const bool & AttributeValue)
```

AST с фрагментами · строки 246–249

```
248 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(MergeMorphTargetShapeWithSameName, bool)
```

<a id="sym-410976"></a>

## UInterchangeSkeletalMeshFactoryNode::GetCustomImportContentType

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 251 · function

```
bool UInterchangeSkeletalMeshFactoryNode::GetCustomImportContentType(EInterchangeSkeletalMeshContentType & AttributeValue) const
```

AST · строки 251–261

```
253 Объявляет — FString OperationName = GetTypeName() + TEXT(".GetImportContentType");
254 Объявляет — uint8 EnumRawValue = 0;
255 Объявляет — const bool bResult = InterchangePrivateNodeBase::GetCustomAttribute<uint8>(*Attributes, Macro_CustomImportContentTypeKey, OperationName, EnumRawValue);
256 Если (bResult)
258   Записывает в AttributeValue значение static_cast<EInterchangeSkeletalMeshContentType>(EnumRawValue)
260 Возвращает bResult
```

<a id="sym-410977"></a>

## UInterchangeSkeletalMeshFactoryNode::SetCustomImportContentType

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 263 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetCustomImportContentType(const EInterchangeSkeletalMeshContentType & AttributeValue)
```

AST · строки 263–268

```
265 Объявляет — FString OperationName = GetTypeName() + TEXT(".SetImportContentType");
266 Объявляет — uint8 EnumRawValue = static_cast<uint8>(AttributeValue);
267 Возвращает InterchangePrivateNodeBase::SetCustomAttribute<uint8>(*Attributes, Macro_CustomImportContentTypeKey, OperationName, EnumRawValue)
```

<a id="sym-410978"></a>

## UInterchangeSkeletalMeshFactoryNode::AppendAssetRegistryTags

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 270 · function

```
void UInterchangeSkeletalMeshFactoryNode::AppendAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 270–275

```
272 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
273 Вызывает Super::AppendAssetRegistryTags(OutTags)
274 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-410979"></a>

## UInterchangeSkeletalMeshFactoryNode::AppendAssetRegistryTags

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 277 · function

```
void UInterchangeSkeletalMeshFactoryNode::AppendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 277–302

```
279 Вызывает Super::AppendAssetRegistryTags(Context)
280 Ветка препроцессора — #if WITH_EDITORONLY_DATA
281   Объявляет — EInterchangeSkeletalMeshContentType ContentType;
282   Если (GetCustomImportContentType(ContentType))
284     Объявляет — auto ImportContentTypeToString = [](const EInterchangeSkeletalMeshContentType value)-> FString { switch (value) { case EInterchangeSkeletalMeshContentType::All: return NSSkeletalMeshSourceFileLabels::GeoAndSkinningMetaDataValue(); case EInterchangeSkeletalMeshContentType::Geometry: return NSSkeletalMeshSourceFileLabels::GeometryMetaDataValue(); case EInterchangeSkeletalMeshContentType::SkinningWeights: return NSSkeletalMeshSourceFileLabels::SkinningMetaDataValue(); } return NSSkeletalMeshSourceFileLabels::GeoAndSkinningMetaDataValue(); };
298     Объявляет — FString EnumString = ImportContentTypeToString(ContentType);
299     Вызывает Context.AddTag(FAssetRegistryTag(NSSkeletalMeshSourceFileLabels::GetSkeletalMeshLastImportContentTypeMetadataKey(), EnumString, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-410980"></a>

## UInterchangeSkeletalMeshFactoryNode::AppendAssetRegistryTags::__anona3973d830102

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 285 · function

```
FString UInterchangeSkeletalMeshFactoryNode::AppendAssetRegistryTags::__anona3973d830102(const EInterchangeSkeletalMeshContentType value)
```

Лямбда AST · строки 285–296

```
284 Захват лямбды — []
286 Выбор ветви — switch (value)
288   Ветка EInterchangeSkeletalMeshContentType::All
289     Возвращает NSSkeletalMeshSourceFileLabels::GeoAndSkinningMetaDataValue()
290   Ветка EInterchangeSkeletalMeshContentType::Geometry
291     Возвращает NSSkeletalMeshSourceFileLabels::GeometryMetaDataValue()
292   Ветка EInterchangeSkeletalMeshContentType::SkinningWeights
293     Возвращает NSSkeletalMeshSourceFileLabels::SkinningMetaDataValue()
295 Возвращает NSSkeletalMeshSourceFileLabels::GeoAndSkinningMetaDataValue()
```

<a id="sym-410981"></a>

## UInterchangeSkeletalMeshFactoryNode::FillAssetClassFromAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 304 · function

```
void UInterchangeSkeletalMeshFactoryNode::FillAssetClassFromAttribute()
```

AST · строки 304–316

```
306 Ветка препроцессора — #if WITH_ENGINE
307   Объявляет — FString OperationName = GetTypeName() + TEXT(".GetAssetClassName");
308   Объявляет — FString ClassName;
309   Вызывает InterchangePrivateNodeBase::GetCustomAttribute<FString>(*Attributes, ClassNameAttributeKey, OperationName, ClassName)
310   Если (ClassName.Equals(USkeletalMesh::StaticClass()->GetName()))
312     Записывает в AssetClass значение USkeletalMesh::StaticClass()
313     Записывает в bIsNodeClassInitialized значение true
```

<a id="sym-410982"></a>

## UInterchangeSkeletalMeshFactoryNode::SetNodeClassFromClassAttribute

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 318 · function

```
bool UInterchangeSkeletalMeshFactoryNode::SetNodeClassFromClassAttribute()
```

AST · строки 318–325

```
320 Если (!bIsNodeClassInitialized)
322   Вызывает FillAssetClassFromAttribute()
324 Возвращает bIsNodeClassInitialized
```

<a id="sym-410983"></a>

## UInterchangeSkeletalMeshFactoryNode::CopyWithObject

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshFactoryNode.cpp, строка 327 · function

```
void UInterchangeSkeletalMeshFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 327–342

```
329 Вызывает Super::CopyWithObject(SourceNode, Object)
331 Если (const UInterchangeSkeletalMeshFactoryNode* MeshFactoryNode = Cast<UInterchangeSkeletalMeshFactoryNode>(SourceNode))
333   Объявляет — UClass* Class = GetObjectClass();
335   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeSkeletalMeshFactoryNode, UseHighPrecisionSkinWeights, bool, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeSkeletalMeshFactoryNode, ThresholdPosition, float, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeSkeletalMeshFactoryNode, ThresholdTangentNormal, float, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeSkeletalMeshFactoryNode, ThresholdUV, float, Class) COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeSkeletalMeshFactoryNode, MorphThresholdPosition, float, Class)
340   Вызывает COPY_NODE_DELEGATES_WITH_CUSTOM_DELEGATE(MeshFactoryNode, UInterchangeSkeletalMeshFactoryNode, BoneInfluenceLimit, int32, Class)
```

<a id="sym-410984"></a>

## UE::Interchange::FSkeletalMeshNodeLodDataStaticData::GetLODMeshDataArrayBaseKey

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 10 · function

```
const FAttributeKey & UE::Interchange::FSkeletalMeshNodeLodDataStaticData::GetLODMeshDataArrayBaseKey()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAttributeKey LODMeshDataArray_BaseKey(TEXT("__LODMeshDataArray__Key"));
13 Возвращает LODMeshDataArray_BaseKey
```

<a id="sym-410985"></a>

## UInterchangeSkeletalMeshLodDataNode::UInterchangeSkeletalMeshLodDataNode

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 17 · function

```
UInterchangeSkeletalMeshLodDataNode::UInterchangeSkeletalMeshLodDataNode()
```

AST · строки 17–20

```
19 Вызывает LODMeshDataArray.Initialize(Attributes, UE::Interchange::FSkeletalMeshNodeLodDataStaticData::GetLODMeshDataArrayBaseKey().ToString())
```

<a id="sym-410986"></a>

## UInterchangeSkeletalMeshLodDataNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 25 · function

```
FString UInterchangeSkeletalMeshLodDataNode::GetTypeName() const
```

AST · строки 25–29

```
27 Объявляет — const FString TypeName = TEXT("SkeletalMeshLodDataNode");
28 Возвращает TypeName
```

<a id="sym-410987"></a>

## UInterchangeSkeletalMeshLodDataNode::GetKeyDisplayName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 33 · function

```
FString UInterchangeSkeletalMeshLodDataNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 33–50

```
35 Объявляет — FString KeyDisplayName = NodeAttributeKey.ToString();
36 Объявляет — const FString NodeAttributeKeyString = KeyDisplayName;
37 Если (NodeAttributeKey == UE::Interchange::FSkeletalMeshNodeLodDataStaticData::GetLODMeshDataArrayBaseKey())
39   Возвращает KeyDisplayName = TEXT("Mesh count")
41 Иначе
41   Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FSkeletalMeshNodeLodDataStaticData::GetLODMeshDataArrayBaseKey().ToString()))
43     Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Mesh index "), NodeAttributeKeyString)
45   Иначе
45     Если (NodeAttributeKey == Macro_CustomSkeletonUidKey)
47       Возвращает KeyDisplayName = TEXT("Skeleton factory node")
49 Возвращает Super::GetKeyDisplayName(NodeAttributeKey)
```

<a id="sym-410988"></a>

## UInterchangeSkeletalMeshLodDataNode::GetAttributeCategory

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 52 · function

```
FString UInterchangeSkeletalMeshLodDataNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 52–59

```
54 Если (NodeAttributeKey.ToString().StartsWith(UE::Interchange::FSkeletalMeshNodeLodDataStaticData::GetLODMeshDataArrayBaseKey().ToString()))
56   Возвращает FString(TEXT("Meshes"))
58 Возвращает Super::GetAttributeCategory(NodeAttributeKey)
```

<a id="sym-410989"></a>

## UInterchangeSkeletalMeshLodDataNode::GetCustomSkeletonUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 63 · function

```
bool UInterchangeSkeletalMeshLodDataNode::GetCustomSkeletonUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SkeletonUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SkeletonUid, FString)
```

<a id="sym-410990"></a>

## UInterchangeSkeletalMeshLodDataNode::SetCustomSkeletonUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 68 · function

```
bool UInterchangeSkeletalMeshLodDataNode::SetCustomSkeletonUid(const FString & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 68–71

```
70 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SkeletonUid, FString)
```

<a id="sym-410991"></a>

## UInterchangeSkeletalMeshLodDataNode::GetMeshUidsCount

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 73 · function

```
int32 UInterchangeSkeletalMeshLodDataNode::GetMeshUidsCount() const
```

Возвращает результат LODMeshDataArray.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает LODMeshDataArray.GetCount()
```

<a id="sym-410992"></a>

## UInterchangeSkeletalMeshLodDataNode::GetMeshUids

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 78 · function

```
void UInterchangeSkeletalMeshLodDataNode::GetMeshUids(TArray<FString> & OutMeshUids) const
```

AST · строки 78–89

```
80 Объявляет — TArray<FInterchangeLODMeshData> LODMeshDataArrayArray;
81 Вызывает LODMeshDataArray.GetItems(LODMeshDataArrayArray)
83 Вызывает OutMeshUids.Empty()
84 Вызывает OutMeshUids.Reserve(LODMeshDataArrayArray.Num())
85 Перебор — for (const FInterchangeLODMeshData& Pair : LODMeshDataArrayArray)
87   Вызывает OutMeshUids.Add(Pair.MeshUid)
```

<a id="sym-410993"></a>

## UInterchangeSkeletalMeshLodDataNode::AddMeshUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 91 · function

```
bool UInterchangeSkeletalMeshLodDataNode::AddMeshUid(const FString & MeshUid)
```

AST · строки 91–94

```
93 Возвращает AddLODMeshData(FInterchangeLODMeshData(MeshUid, FTransform::Identity))
```

<a id="sym-410994"></a>

## UInterchangeSkeletalMeshLodDataNode::GetLODMeshDataArray

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 96 · function

```
void UInterchangeSkeletalMeshLodDataNode::GetLODMeshDataArray(TArray<FInterchangeLODMeshData> & OutLODMeshDataArray) const
```

Передаёт управление LODMeshDataArray.GetItems с аргументами OutLODMeshDataArray. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает LODMeshDataArray.GetItems(OutLODMeshDataArray)
```

<a id="sym-410995"></a>

## UInterchangeSkeletalMeshLodDataNode::AddLODMeshData

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 101 · function

```
bool UInterchangeSkeletalMeshLodDataNode::AddLODMeshData(const FInterchangeLODMeshData & LODMeshData)
```

Возвращает результат LODMeshDataArray.AddItem с аргументами LODMeshData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает LODMeshDataArray.AddItem(LODMeshData)
```

<a id="sym-410996"></a>

## UInterchangeSkeletalMeshLodDataNode::RemoveAllMeshes

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 106 · function

```
bool UInterchangeSkeletalMeshLodDataNode::RemoveAllMeshes()
```

Возвращает результат LODMeshDataArray.RemoveAllItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает LODMeshDataArray.RemoveAllItems()
```

<a id="sym-410997"></a>

## UInterchangeSkeletalMeshLodDataNode::RemoveMeshUid

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 111 · function

```
void UInterchangeSkeletalMeshLodDataNode::RemoveMeshUid(const FString & MeshUid)
```

AST · строки 111–124

```
113 Объявляет — TArray<FInterchangeLODMeshData> LODMeshDataArrayArray;
114 Вызывает LODMeshDataArray.GetItems(LODMeshDataArrayArray)
115 Вызывает LODMeshDataArray.RemoveAllItems()
117 Перебор — for (const FInterchangeLODMeshData& LODMeshData : LODMeshDataArrayArray)
119   Если (LODMeshData.MeshUid != MeshUid)
121     Вызывает LODMeshDataArray.AddItem(LODMeshData)
```

<a id="sym-410998"></a>

## UInterchangeSkeletalMeshLodDataNode::IsEditorOnlyDataDefined

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSkeletalMeshLodDataNode.cpp, строка 126 · function

```
bool UInterchangeSkeletalMeshLodDataNode::IsEditorOnlyDataDefined()
```

AST · строки 126–133

```
128 Ветка препроцессора — #if WITH_EDITORONLY_DATA
129   Возвращает true
130   Ветка препроцессора — #else
131     Возвращает false
```

<a id="sym-410999"></a>

## UInterchangeSparseVolumeTextureFactoryNode::GetTypeName

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSparseVolumeTextureFactoryNode.cpp, строка 11 · function

```
FString UInterchangeSparseVolumeTextureFactoryNode::GetTypeName() const
```

AST · строки 11–15

```
13 Объявляет — const FString TypeName = TEXT("SparseVolumeTextureFactoryNode");
14 Возвращает TypeName
```

<a id="sym-411000"></a>

## UInterchangeSparseVolumeTextureFactoryNode::GetObjectClass

Plugins/Interchange/Runtime/Source/FactoryNodes/Private/InterchangeSparseVolumeTextureFactoryNode.cpp, строка 17 · function

```
UClass * UInterchangeSparseVolumeTextureFactoryNode::GetObjectClass() const
```

AST · строки 17–24

```
19 Ветка препроцессора — #if WITH_ENGINE
20   Возвращает USparseVolumeTexture::StaticClass()
21   Ветка препроцессора — #else
22     Возвращает nullptr
```


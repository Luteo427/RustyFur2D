# Записи 791001–792000

[По модулям](README.md) · [Предыдущий том](symbols-0791.md) · [Следующий том](symbols-0793.md)

<a id="sym-791001"></a>

## UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::IsMeshType

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 173 · prototype

```
bool UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::IsMeshType(ENaniteAssemblyMeshType MeshType) const
```

[Разбор связанной реализации](symbols-0791.md#sym-790030)

Комментарий исходника

```
returns true if the assembly this result represents is the given type, false otherwise.
```

<a id="sym-791002"></a>

## UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::GetTopLevelPointInstancerPaths

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 176 · prototype

```
TSet<UE::FSdfPath> UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::GetTopLevelPointInstancerPaths() const
```

[Разбор связанной реализации](symbols-0791.md#sym-790031)

Комментарий исходника

```
Get the top-level pointinstancer paths (used for instancing parts) contained in this assembly.
```

<a id="sym-791003"></a>

## UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::CheckAndGetNativeInstancedPartMeshEntries

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 186 · prototype

```
bool UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::CheckAndGetNativeInstancedPartMeshEntries(TArray<TSharedPtr<FMeshEntry>> & OutEntries,TMap<FString,int32> & OutMeshUidToPartIndexTable,TArray<TArray<FString>> & OutPartUids) const
```

[Разбор связанной реализации](symbols-0791.md#sym-790032)

Комментарий исходника

```
Get the non-pointinstancer native-instanced part meshes for this assembly.

@param OutEntries                 Output array native-instanced part entries
@param OutMeshUidToPartIndexTable Output table that maps mesh uids to the 
                                  corresponding index in the OutPartUids array
@param OutPartUids                Output array of arrays of part uids
```

<a id="sym-791004"></a>

## UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::CheckAndGetMeshEntriesByPrototypeIndex

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 198 · prototype

```
bool UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::CheckAndGetMeshEntriesByPrototypeIndex(const UE::FSdfPath & PointInstancerPrimPath,TMap<int32,TArray<TSharedPtr<FMeshEntry>>> & OutMeshEntriesByPrototypeIndex,int32 & OutPrototypeCount) const
```

[Разбор связанной реализации](symbols-0791.md#sym-790033)

Комментарий исходника

```
Get entries for the given pointinstancer arranged by prototype index.

@param PointInstancerPrimPath         The pointinstancer in the assembly to query
@param OutMeshEntriesByPrototypeIndex Output table that groups entries by their originating prototype index                
@param OutPrototypeCount              The total number of prototypes defined by the pointinstancer
```

<a id="sym-791005"></a>

## UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::GetRemappedPartsForTopLevelPointInstancer

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 210 · prototype

```
bool UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::GetRemappedPartsForTopLevelPointInstancer(const UE::FUsdPrim & PointInstancerPrim,int32 IndexStartOffset,FPrototypesToPartsRemappingInfo & OutRemappingInfo) const
```

[Разбор связанной реализации](symbols-0791.md#sym-790034)

Комментарий исходника

```
Get the remapped part information for the given top-level pointinstancer. 

@param PointInstancerPrimPath The pointinstancer in the assembly to query
@param IndexStartOffset       The index offset to apply to the generated mapping
@param OutRemappingInfo       The output remapping info
```

<a id="sym-791006"></a>

## UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::HasEntriesForCategory

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 216 · prototype

```
bool UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::HasEntriesForCategory(EMeshCategory Category) const
```

[Разбор связанной реализации](symbols-0791.md#sym-790037)

Комментарий исходника

```
Return true if there are mesh entries for the given category, false otherwise
```

<a id="sym-791007"></a>

## UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::GetEntriesForCategory

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 219 · prototype

```
TArray<TSharedPtr<FMeshEntry>> UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::GetEntriesForCategory(EMeshCategory Category) const
```

[Разбор связанной реализации](symbols-0791.md#sym-790038)

Комментарий исходника

```
Get all the entries for the given category (part or base mesh)
```

<a id="sym-791008"></a>

## UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::GetMeshUidsForCategory

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 222 · prototype

```
TArray<FString> UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::GetMeshUidsForCategory(EMeshCategory Category) const
```

[Разбор связанной реализации](symbols-0791.md#sym-790039)

Комментарий исходника

```
Get all the interchange mesh uids for the given category
```

<a id="sym-791009"></a>

## UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::ConvertMeshEntryArrayToMeshUidArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 225 · prototype

```
TArray<FString> UsdToUnreal::NaniteAssemblyUtils::FNaniteAssemblyTraversalResult::ConvertMeshEntryArrayToMeshUidArray(const TArray<TSharedPtr<FMeshEntry>> & Entries)
```

[Разбор связанной реализации](symbols-0791.md#sym-790040)

Комментарий исходника

```
Convert the given entries into an array of mesh uids
```

<a id="sym-791010"></a>

## UsdToUnreal::NaniteAssemblyUtils::FJointBindingHelper::FJointBindingHelper

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 275 · prototype

```
UsdToUnreal::NaniteAssemblyUtils::FJointBindingHelper::FJointBindingHelper(const FString & InSkelIdentifier,const TArray<FString> & InJointNames,float InTime)
```

[Разбор связанной реализации](symbols-0791.md#sym-790041)

Комментарий исходника

```
Initialize the helper with the given array of joint names.
```

<a id="sym-791011"></a>

## UsdToUnreal::NaniteAssemblyUtils::FJointBindingHelper::Get

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 281 · prototype

```
bool UsdToUnreal::NaniteAssemblyUtils::FJointBindingHelper::Get(const UE::FUsdPrim & Prim,TArray<int32> & OutJointIndices,TArray<float> & OutJointWeights,int32 & OutElementSize) const
```

[Разбор связанной реализации](symbols-0791.md#sym-790042)

Комментарий исходника

```
Get the authored joint indices, weights and element size from the given prim. The prim must have
the NaniteAssemblySkelBindingAPI schema applied.
```

<a id="sym-791012"></a>

## UsdToUnreal::NaniteAssemblyUtils::GetJointBindingData

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 309 · prototype

```
bool UsdToUnreal::NaniteAssemblyUtils::GetJointBindingData(const UE::FUsdPrim & Prim,const FString & SkelIdentifier,const TArray<FString> & SkelJointNames,float Time,TArray<int32> & OutJointIndices,TArray<float> & OutJointWeights,int32 & OutElementSize,const TMap<FString,int32> * JointIndexByJointNameTable=nullptr)
```

[Разбор связанной реализации](symbols-0791.md#sym-790045)

Комментарий исходника

```
Get Nanite joint binding data from the given prim. The prim must have the NaniteAssemblySkelBindingAPI
schema applied (the caller must check before calling this function). Regular and pointinstancer prims are
supported.

The given array of skeleton joint names is needed in order to convert the joint names supplied by the schema
into indices relative to the meshes base skeleton.

@param Prim            A prim with NaniteAssemblySkelBindingAPI applied (typically an xform or pointinstancer prim)
@param SkelIdentifier  Used only for log messages.
@param SkelJointNames  The array of joint names from the assembly base skeleton.
@param OutJointIndices The joint binding indices, acquired via mandatory primvar
                       'primvars:unreal:naniteAssembly:bindJoints'
@param OutJointWeights The joint binding weights, as specified by the optional primvar
                       'primvars:unreal:naniteAssembly:bindJointWeights'
@param OutElementSize  The number of bindings per instance.

@param JointIndexByJointNameTable Optional pre-generated table to accelerate joint index lookups

@return                True if binding data was successfully retrieved, false otherwise
```

<a id="sym-791013"></a>

## UsdToUnreal::NaniteAssemblyUtils::GetNaniteAssemblyMeshType

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 325 · prototype

```
ENaniteAssemblyMeshType UsdToUnreal::NaniteAssemblyUtils::GetNaniteAssemblyMeshType(const UE::FUsdPrim & NaniteAssemblyRootPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790046)

Комментарий исходника

```
Gets the Nanite assembly mesh type token ('staticMesh' or 'skeletalMesh'). The prim must have the
NaniteAssemblyRootAPI schema applied (caller must check before calling this function).

@return The mesh type, or ENaniteAssemblyMeshType::None if the given prim was invalid or misconfigured.
```

<a id="sym-791014"></a>

## UsdToUnreal::NaniteAssemblyUtils::GetExternalAssetReference

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 342 · prototype

```
bool UsdToUnreal::NaniteAssemblyUtils::GetExternalAssetReference(const UE::FUsdPrim & Prim,FString & OutAssetRef)
```

[Разбор связанной реализации](symbols-0791.md#sym-790047)

Комментарий исходника

```
Check whether or not NaniteAssemblyExternalRefAPI is applied to the given prim, and if so, sets the 
output string to the value of the attribute 'unreal:naniteAssembly:meshAssetPath' (or an empty string 
if the attribute does not exist or is unauthored).

Note that this function always returns true if NaniteAssemblyExternalRefAPI is applied, even if the specified
string is not a valid asset or package. Since hierarchy traversal should always halt when this schema is
encountered, the caller should use the return value irrespective of the validity of the supplied asset reference
string. Since pipelines are, in theory, free to modify the assembly references if they want, it isn't really
possible for translators to verify ahead of time anyway.

@param Prim        The prim to check
@param OutAssetRef The specified user asset reference
@return            True if NaniteAssemblyExternalRefAPI is applied, false otherwise
```

<a id="sym-791015"></a>

## UsdToUnreal::NaniteAssemblyUtils::GetBaseSkeletonPrimForSkeletalMeshAssembly

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 352 · prototype

```
UE::FUsdPrim UsdToUnreal::NaniteAssemblyUtils::GetBaseSkeletonPrimForSkeletalMeshAssembly(const UE::FUsdPrim & NaniteAssemblyRootPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790048)

Комментарий исходника

```
Returns the base UsdSkelSkeleton prim for the given Nanite assembly root prim. Note that this function does
not re-verify whether the NaniteAssemblyRootAPI schema is applied, or if the meshType attribute is set to
"skeletalMesh". The caller must check before calling this function.

@param NaniteAssemblyRootPrim The input prim
@return                       A valid UsdSkelSkeleton prim on success, or an invalid prim if no skeleton could be found
```

<a id="sym-791016"></a>

## UsdToUnreal::NaniteAssemblyUtils::GetPointInstancerProtoIndices

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 359 · prototype

```
bool UsdToUnreal::NaniteAssemblyUtils::GetPointInstancerProtoIndices(const UE::FUsdPrim & PointInstancerPrim,float Time,TArray<int32> & OutProtoIndices)
```

[Разбор связанной реализации](symbols-0791.md#sym-790049)

Комментарий исходника

```
Gets the masked prototype indices for the given pointinstancer prim at the given time. 

@return true if the prototype indices were successfully acquired, false otherwise.
```

<a id="sym-791017"></a>

## UsdToUnreal::NaniteAssemblyUtils::GetPointInstancerTransforms

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 366 · prototype

```
bool UsdToUnreal::NaniteAssemblyUtils::GetPointInstancerTransforms(const UE::FUsdPrim & PointInstancerPrim,const FTransform & ParentTransform,float Time,TArray<FTransform> & OutTransforms)
```

[Разбор связанной реализации](symbols-0791.md#sym-790050)

Комментарий исходника

```
Gets the masked transforms multiplied by the given parent transform for the given pointinstancer prim at the given time.

@return true if the transforms were successfully acquired, false otherwise.
```

<a id="sym-791018"></a>

## UsdToUnreal::NaniteAssemblyUtils::GetPointInstancerPrototypePaths

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 375 · prototype

```
TArray<UE::FSdfPath> UsdToUnreal::NaniteAssemblyUtils::GetPointInstancerPrototypePaths(const UE::FUsdPrim & PointInstancerPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790051)

Комментарий исходника

```
Gets the array of prototype paths for the given pointinstancer prim.
```

<a id="sym-791019"></a>

## UsdToUnreal::NaniteAssemblyUtils::GetPointInstancerData

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDNaniteAssemblyUtils.h, строка 389 · prototype

```
FNaniteAssemblyPointInstancerData UsdToUnreal::NaniteAssemblyUtils::GetPointInstancerData(const UE::FUsdPrim & PointInstancerPrim,const UsdToUnreal::FUsdMeshConversionOptions & Options,const FNaniteAssemblyTraversalResult & TraversalResult,const FString & SkelIdentifier,const TArray<FString> & JointNames,int32 PartIndexStartOffset=0)
```

[Разбор связанной реализации](symbols-0791.md#sym-790052)

Комментарий исходника

```
High-level wrapper of most of the above functions that, if everything is valid, returns a structure containing 
all the needed pointinstancer data to construct one or more instanced assembly parts.

@param PointInstancerPrim   The pointinstancer prim to process.
@param Options              The current mesh options, e.g. current time coordinate.
@param TraversalResult      The FNaniteAssemblyTraversalResult containing instance and prototype information.
@param SkelIdentifier       The base skeleton name for this assembly  (used only for log messages).
@param JointNames           Array of joint names extracted from the base skeleton.
@param PartIndexStartOffset The offset to use when generating remapped prototype/part slots. 
@return                     FNaniteAssemblyPointInstancerData instance, check the bIsValid member before using.
```

<a id="sym-791020"></a>

## UsdToUnreal::ConvertXformable

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 77 · prototype

```
bool UsdToUnreal::ConvertXformable(const pxr::UsdStageRefPtr & Stage,const pxr::UsdTyped & Schema,USceneComponent & SceneComponent,double EvalTime,bool bUsePrimTransform=true)
```

[Разбор связанной реализации](symbols-0791.md#sym-790058)

Комментарий исходника

```
Converts a pxr::UsdGeomXformable's attribute values into an USceneComponent's property values
@param Stage - Stage that contains the prim to convert
@param Schema - Prim to convert
@param SceneComponent - Output component to receieve the converted data
@param EvalTime - Time at which to sample the prim's attributes
@param bUsePrimTransform - Whether to convert transform data or not
@return Whether the conversion was successful or not.
```

<a id="sym-791021"></a>

## UsdToUnreal::ConvertXformable

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 94 · prototype

```
bool UsdToUnreal::ConvertXformable(const pxr::UsdStageRefPtr & Stage,const pxr::UsdTyped & Schema,FTransform & OutTransform,double EvalTime,bool * bOutResetTransformStack=nullptr)
```

[Разбор связанной реализации](symbols-0791.md#sym-790056)

Комментарий исходника

```
Converts a pxr::UsdGeomXformable's transform attribute values into a UE-space FTransform
@param Stage - Stage that contains the prim to convert
@param Schema - Prim to convert
@param OutTransform - Output transform to receieve the converted data
@param EvalTime - Time at which to sample the prim's attributes
@param bOutResetTransformStack - Output parameter that, when available, will be set to true if this prim uses the "!resetXformStack!" op
@return Whether the conversion was successful or not.
```

<a id="sym-791022"></a>

## UsdToUnreal::PropagateTransform

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 110 · prototype

```
void UsdToUnreal::PropagateTransform(const pxr::UsdStageRefPtr & Stage,const pxr::UsdPrim & Root,const pxr::UsdPrim & Leaf,double EvalTime,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0791.md#sym-790057)

Комментарий исходника

```
Propagates the transform from Root to Leaf prims inclusively into a UE-space FTransform if they are connected by Xformables
@param Stage - Stage that contains the prims to process
@param Root - Prim to start the propagation from
@param Leaf - Prim where to end the propagation
@param EvalTime - Time at which to sample the prim's attributes
@param OutTransform - The composed transform; identity if Leaf is not completely connected to Root by Xformables
```

<a id="sym-791023"></a>

## UsdToUnreal::ConvertGeomCamera

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 118 · prototype

```
bool UsdToUnreal::ConvertGeomCamera(const UE::FUsdPrim & Prim,UCineCameraComponent & CameraComponent,double UsdTimeCode=UsdUtils::GetDefaultTimeCode ())
```

[Разбор связанной реализации](symbols-0791.md#sym-790059)

<a id="sym-791024"></a>

## UsdToUnreal::ConvertBoolTimeSamples

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 129 · prototype

```
bool UsdToUnreal::ConvertBoolTimeSamples(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<bool (double)> & ReaderFunc,UMovieSceneBoolTrack & MovieSceneTrack,const FMovieSceneSequenceTransform & SequenceTransform)
```

[Разбор связанной реализации](symbols-0791.md#sym-790060)

Комментарий исходника

```
Calls the ReaderFunc on each time sample of UsdTimeSamples in order to bake values into MovieSceneTrack.
This is mostly used when reading attributes from USD into tracks for the automatically generated ULevelSequence provided with AUsdStageActors.
The bounds version must use a BBoxCache: If one is not provided it will be created on-demand for this call alone.
```

<a id="sym-791025"></a>

## UsdToUnreal::ConvertBoolTimeSamples

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 136 · prototype

```
bool UsdToUnreal::ConvertBoolTimeSamples(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<bool (double)> & ReaderFunc,UMovieSceneVisibilityTrack & MovieSceneTrack,const FMovieSceneSequenceTransform & SequenceTransform)
```

[Разбор связанной реализации](symbols-0791.md#sym-790061)

<a id="sym-791026"></a>

## UsdToUnreal::ConvertFloatTimeSamples

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 143 · prototype

```
bool UsdToUnreal::ConvertFloatTimeSamples(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<float (double)> & ReaderFunc,FMovieSceneFloatChannel & FloatChannel,const UMovieScene & MovieSceneOuter,const FMovieSceneSequenceTransform & SequenceTransform,TOptional<ERichCurveInterpMode> InterpolationModeOverride={} )
```

[Разбор связанной реализации](symbols-0791.md#sym-790062)

<a id="sym-791027"></a>

## UsdToUnreal::ConvertFloatTimeSamples

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 152 · prototype

```
bool UsdToUnreal::ConvertFloatTimeSamples(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<float (double)> & ReaderFunc,UMovieSceneFloatTrack & MovieSceneTrack,const FMovieSceneSequenceTransform & SequenceTransform,TOptional<ERichCurveInterpMode> InterpolationModeOverride={} )
```

[Разбор связанной реализации](symbols-0791.md#sym-790063)

<a id="sym-791028"></a>

## UsdToUnreal::ConvertColorTimeSamples

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 160 · prototype

```
bool UsdToUnreal::ConvertColorTimeSamples(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<FLinearColor (double)> & ReaderFunc,UMovieSceneColorTrack & MovieSceneTrack,const FMovieSceneSequenceTransform & SequenceTransform)
```

[Разбор связанной реализации](symbols-0791.md#sym-790064)

<a id="sym-791029"></a>

## UsdToUnreal::ConvertTransformTimeSamples

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 167 · prototype

```
bool UsdToUnreal::ConvertTransformTimeSamples(const UE::FUsdStage & UsdStage,const TArray<double> & UsdTimeSamples,const TFunction<FTransform (double)> & ReaderFunc,UMovieScene3DTransformTrack & MovieSceneTrack,const FMovieSceneSequenceTransform & SequenceTransform)
```

[Разбор связанной реализации](symbols-0791.md#sym-790065)

<a id="sym-791030"></a>

## UsdToUnreal::ConvertBoundsTimeSamples

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 174 · prototype

```
bool UsdToUnreal::ConvertBoundsTimeSamples(const UE::FUsdPrim & InPrim,const TArray<double> & InUsdTimeSamples,const FMovieSceneSequenceTransform & InSequenceTransform,UMovieSceneDoubleVectorTrack & InOutMinTrack,UMovieSceneDoubleVectorTrack & InOutMaxTrack,UE::FUsdGeomBBoxCache * InOutBBoxCache=nullptr)
```

[Разбор связанной реализации](symbols-0791.md#sym-790066)

<a id="sym-791031"></a>

## UsdToUnreal::CreatePropertyTrackReader

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 204 · prototype

```
FPropertyTrackReader UsdToUnreal::CreatePropertyTrackReader(const UE::FUsdPrim & Prim,const FName & PropertyPath,bool bIgnorePrimLocalTransform=false)
```

[Разбор связанной реализации](symbols-0791.md#sym-790067)

<a id="sym-791032"></a>

## UsdToUnreal::ConvertDrawMode

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 211 · prototype

```
bool UsdToUnreal::ConvertDrawMode(const pxr::UsdPrim & Prim,UUsdDrawModeComponent * DrawModeComponent,double EvalTime=UsdUtils::GetDefaultTimeCode (),pxr::UsdGeomBBoxCache * BBoxCache=nullptr)
```

[Разбор связанной реализации](symbols-0791.md#sym-790091)

Комментарий исходника

```
Convert a prim with UsdGeomModelAPI and an alternative drawMode (bounds, cards or origin) into property values of an
UUsdDrawModeComponent at EvalTime.
Must use a BBoxCache: If one is not provided it will be created on-demand for this call alone.
```

<a id="sym-791033"></a>

## UsdToUnreal::ConvertMetadata

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 222 · prototype

```
bool UsdToUnreal::ConvertMetadata(const pxr::UsdPrim & Prim,FUsdCombinedPrimMetadata & PrimMetadata,const TArray<FString> & BlockedPrefixFilters={},bool bInvertFilters=false,bool bCollectFromEntireSubtrees=false)
```

[Разбор связанной реализации](symbols-0791.md#sym-790095)

Комментарий исходника

```
Collects all metadata from Prim (and its subtree in case bCollectFromEntireSubtrees is true), using the provided filters,
and places them into PrimMetadata
```

<a id="sym-791034"></a>

## UsdToUnreal::ConvertMetadata

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 234 · prototype

```
bool UsdToUnreal::ConvertMetadata(const pxr::UsdPrim & Prim,UUsdAssetUserData * AssetUserData,const TArray<FString> & BlockedPrefixFilters={},bool bInvertFilters=false,bool bCollectFromEntireSubtrees=false)
```

[Разбор связанной реализации](symbols-0791.md#sym-790096)

Комментарий исходника

```
Collects all metadata from Prim (and its subtree in case bCollectFromEntireSubtrees is true), using the provided filters,
and places them into AssetUserData
```

<a id="sym-791035"></a>

## UnrealToUsd::ConvertCameraComponent

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 245 · prototype

```
bool UnrealToUsd::ConvertCameraComponent(const UCineCameraComponent & CameraComponent,pxr::UsdPrim & Prim,double UsdTimeCode=UsdUtils::GetDefaultTimeCode ())
```

[Разбор связанной реализации](symbols-0791.md#sym-790097)

<a id="sym-791036"></a>

## UnrealToUsd::ConvertAudioComponent

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 251 · prototype

```
bool UnrealToUsd::ConvertAudioComponent(const UAudioComponent & AudioComponent,pxr::UsdPrim & Prim,bool bFilePathOnly,double UsdTimeCode=UsdUtils::GetDefaultTimeCode ())
```

[Разбор связанной реализации](symbols-0791.md#sym-790098)

<a id="sym-791037"></a>

## UnrealToUsd::ConvertAudioSection

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 258 · prototype

```
bool UnrealToUsd::ConvertAudioSection(const UMovieSceneAudioSection & AudioSection,const FMovieSceneSequenceTransform & SequenceTransform,pxr::UsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790099)

<a id="sym-791038"></a>

## UnrealToUsd::ConvertFloatChannel

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 269 · prototype

```
bool UnrealToUsd::ConvertFloatChannel(const FMovieSceneFloatChannel & MovieSceneChannel,const UMovieScene & MovieSceneOuter,const FMovieSceneSequenceTransform & SequenceTransform,const TFunction<void (float,double)> & WriterFunc,UE::FUsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790103)

Комментарий исходника

```
Functions that call WriterFunc on each UsdTimeSample that corresponds to the keyframes of MovieSceneTrack, writing out time samples for
attributes of Prim. Mostly used to write out to USD the modified tracks from the automatically generated ULevelSequence owned by
AUsdStageActors
```

<a id="sym-791039"></a>

## UnrealToUsd::ConvertFloatTrack

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 276 · prototype

```
bool UnrealToUsd::ConvertFloatTrack(const UMovieSceneFloatTrack & MovieSceneTrack,const FMovieSceneSequenceTransform & SequenceTransform,const TFunction<void (float,double)> & WriterFunc,UE::FUsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790105)

<a id="sym-791040"></a>

## UnrealToUsd::ConvertBoolTrack

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 282 · prototype

```
bool UnrealToUsd::ConvertBoolTrack(const UMovieScenePropertyTrack & MovieSceneTrack,const FMovieSceneSequenceTransform & SequenceTransform,const TFunction<void (bool,double)> & WriterFunc,UE::FUsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790101)

<a id="sym-791041"></a>

## UnrealToUsd::ConvertColorTrack

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 288 · prototype

```
bool UnrealToUsd::ConvertColorTrack(const UMovieSceneColorTrack & MovieSceneTrack,const FMovieSceneSequenceTransform & SequenceTransform,const TFunction<void (const FLinearColor &,double)> & WriterFunc,UE::FUsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790106)

<a id="sym-791042"></a>

## UnrealToUsd::ConvertBoundsVectorTracks

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 294 · prototype

```
bool UnrealToUsd::ConvertBoundsVectorTracks(const UMovieSceneDoubleVectorTrack * MinTrack,const UMovieSceneDoubleVectorTrack * MaxTrack,const FMovieSceneSequenceTransform & SequenceTransform,const TFunction<void (const FVector &,const FVector &,double)> & WriterFunc,UE::FUsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790108)

<a id="sym-791043"></a>

## UnrealToUsd::Convert3DTransformTrack

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 301 · prototype

```
bool UnrealToUsd::Convert3DTransformTrack(const UMovieScene3DTransformTrack & MovieSceneTrack,const FMovieSceneSequenceTransform & SequenceTransform,const TFunction<void (const FTransform &,double)> & WriterFunc,UE::FUsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790110)

<a id="sym-791044"></a>

## UnrealToUsd::ConvertSceneComponent

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 308 · prototype

```
bool UnrealToUsd::ConvertSceneComponent(const pxr::UsdStageRefPtr & Stage,const USceneComponent * SceneComponent,pxr::UsdPrim & UsdPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790112)

<a id="sym-791045"></a>

## UnrealToUsd::ConvertMeshComponent

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 310 · prototype

```
bool UnrealToUsd::ConvertMeshComponent(const pxr::UsdStageRefPtr & Stage,const UMeshComponent * MeshComponent,pxr::UsdPrim & UsdPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790113)

<a id="sym-791046"></a>

## UnrealToUsd::ConvertHierarchicalInstancedStaticMeshComponent

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 312 · prototype

```
bool UnrealToUsd::ConvertHierarchicalInstancedStaticMeshComponent(const UHierarchicalInstancedStaticMeshComponent * HISMComponent,pxr::UsdPrim & UsdPrim,double TimeCode=UsdUtils::GetDefaultTimeCode ())
```

[Разбор связанной реализации](symbols-0791.md#sym-790114)

<a id="sym-791047"></a>

## UnrealToUsd::ConvertInstancedStaticMeshComponent

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 318 · prototype

```
bool UnrealToUsd::ConvertInstancedStaticMeshComponent(const UInstancedStaticMeshComponent * ISMComponent,pxr::UsdPrim & UsdPrim,double TimeCode=UsdUtils::GetDefaultTimeCode ())
```

[Разбор связанной реализации](symbols-0791.md#sym-790115)

<a id="sym-791048"></a>

## UnrealToUsd::ConvertMaterialOverrides

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 334 · prototype

```
bool UnrealToUsd::ConvertMaterialOverrides(const UObject * MeshAsset,const TArray<UMaterialInterface * > MaterialOverrides,pxr::UsdPrim & UsdPrim,int32 LowestLOD=INDEX_NONE,int32 HighestLOD=INDEX_NONE,bool bCheckAssetUserData=true)
```

[Разбор связанной реализации](symbols-0791.md#sym-790116)

Комментарий исходника

```
Sets the material overrides as opinions on MeshPrim, taking care to figure out whether it needs to create LOD or subsection prims, and
which ones given the chosen export LOD range.
Leaving the LOD range at default of INDEX_NONE will author the material override opinions assuming all LODs of the MeshAsset were exported.
MeshAsset should be an UStaticMesh, USkeletalMesh or UGeometryCache.

If bCheckAssetUserData is enabled, this function will check the asset's USD Asset User Data in order to determine the mapping between
material slot and prim path, which is useful when exporting multiple slots to geom subsets or LOD prims. If this is false, The overrides
will be authored to standard paths used by the USDImporter plugin (i.e. LOD<N> prims when needed, UsdGeomSubsets named "Section<N>")
```

<a id="sym-791049"></a>

## UnrealToUsd::ConvertXformable

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 350 · prototype

```
bool UnrealToUsd::ConvertXformable(const UMovieScene3DTransformTrack & MovieSceneTrack,pxr::UsdPrim & UsdPrim,const FMovieSceneSequenceTransform & SequenceTransform)
```

[Разбор связанной реализации](symbols-0791.md#sym-790184)

Комментарий исходника

```
Converts a UMovieScene3DTransformTrack to a UsdGeomXformable
@param MovieSceneTrack      The track to read the time sampled transform from
@param Prim                 The Xformable to write to
@param SequenceTransform    The time transform to apply to the track keys to get them from Usd Stage time to track time (in other words: from
main sequence to subsequence)
```

<a id="sym-791050"></a>

## UnrealToUsd::ConvertXformable

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 355 · prototype

```
bool UnrealToUsd::ConvertXformable(const FTransform & RelativeTransform,pxr::UsdPrim & UsdPrim,double TimeCode)
```

[Разбор связанной реализации](symbols-0791.md#sym-790118)

<a id="sym-791051"></a>

## UnrealToUsd::ConvertInstancedFoliageActor

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 366 · prototype

```
bool UnrealToUsd::ConvertInstancedFoliageActor(const AInstancedFoliageActor & Actor,pxr::UsdPrim & UsdPrim,double TimeCode,ULevel * InstancesLevel=nullptr)
```

[Разбор связанной реализации](symbols-0791.md#sym-790120)

Комментарий исходника

```
Converts a AInstancedFoliageActor to a prim containing a pxr::UsdGeomPointInstancer schema. Each foliage type should correspond to a prototype.
This function only converts the protoIndices, positions, orientations and scales attributes.

@param Actor				   The actor to convert data from
@param Prim                 The pxr::UsdGeomPointInstancer to write to
@param TimeCode			   TimeCode to write the attribute values at. Use UsdUtils::GetDefaultTimeCode() for the Default value.
@param InstancesLevel	   If this is not nullptr, only foliage instances placed on components that belong to this level will be exported
```

<a id="sym-791052"></a>

## UnrealToUsd::ENUM_CLASS_FLAGS

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 388 · prototype

```
UnrealToUsd::ENUM_CLASS_FLAGS(EBakingType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-791053"></a>

## UnrealToUsd::CreateComponentPropertyBaker

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 409 · prototype

```
bool UnrealToUsd::CreateComponentPropertyBaker(UE::FUsdPrim & Prim,const USceneComponent & Component,const FString & PropertyPath,FComponentBaker & OutBaker)
```

[Разбор связанной реализации](symbols-0791.md#sym-790134)

Комментарий исходника

```
Creates a property baker responsible for baking Component's current state onto Prim according to its component type,
if PropertyPath describes a property that we map from UE to USD for that component type.

Returns whether a baker was created or not.

e.g. if we provide a UCineCameraComponent and PropertyPath == "FocusSettings.ManualFocusDistance" it will create a
EBakingType::Camera baker (that bakes all of the mappable UE cine camera properties at once) and return true.
If we provide PropertyPath == "FocusSettings.FocusSmoothingInterpSpeed" it will return false as that is not mapped to USD.
```

<a id="sym-791054"></a>

## UnrealToUsd::CreateSkeletalAnimationBaker

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 420 · prototype

```
bool UnrealToUsd::CreateSkeletalAnimationBaker(UE::FUsdPrim & SkeletonPrim,UE::FUsdPrim & SkelAnimation,USkeletalMeshComponent & Component,FComponentBaker & OutBaker)
```

[Разбор связанной реализации](symbols-0791.md#sym-790152)

Комментарий исходника

```
Creates a property baker responsible for baking the joint/blend shape state of Component as a SkelAnimation,
returning true if a EBakingType::Skeletal baker was created
```

<a id="sym-791055"></a>

## UnrealToUsd::CreatePropertyTrackWriter

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 450 · prototype

```
FPropertyTrackWriter UnrealToUsd::CreatePropertyTrackWriter(const USceneComponent & Component,const UMovieScenePropertyTrack & Track,UE::FUsdPrim & Prim,TSet<FName> & OutPropertyPathsToRefresh)
```

[Разбор связанной реализации](symbols-0791.md#sym-790159)

Комментарий исходника

```
Creates an FPropertyTrackWriter that can be used to receive, convert and output to USD the values of UE properties contained in Track, baking
frame-by-frame when needed. e.g. calling this with a RectLight prim and UnrealIdentifiers::SourceWidthPropertyName will return a writer with a
FloatWriter member that writes not only to the width, but also the intensity attributes of Prim at each UsdTimeCode. Also outputs
OutPropertyPathsToRefresh: In the case above containing "Intensity", which lets us know to refresh and re-read from USD the Intensity track, if
we have one
```

<a id="sym-791056"></a>

## UnrealToUsd::ConvertDrawModeComponent

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 462 · prototype

```
bool UnrealToUsd::ConvertDrawModeComponent(const UUsdDrawModeComponent & DrawModeComponent,pxr::UsdPrim & UsdPrim,bool bWriteExtents=false,double UsdTimeCode=UsdUtils::GetDefaultTimeCode ())
```

[Разбор связанной реализации](symbols-0791.md#sym-790190)

Комментарий исходника

```
Converts the properties values from UUsdDrawModeComponent into attribute values of a prim with UsdGeomModelAPI.
Note that this will even apply the schema itself to UsdPrim if it doesn't already have it, and potentially author
the 'kind' metadata on it and all of its ancestors (as UsdGeomModelAPI requires the prim to be a "model" to have function)
```

<a id="sym-791057"></a>

## UnrealToUsd::ConvertMetadata

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 477 · prototype

```
bool UnrealToUsd::ConvertMetadata(const FUsdCombinedPrimMetadata & CombinedPrimMetadata,const pxr::UsdPrim & Prim,const TArray<FString> & BlockedPrefixFilters={},bool bInvertFilter=false)
```

[Разбор связанной реализации](symbols-0791.md#sym-790194)

Комментарий исходника

```
Writes out all metadata from CombinedPrimMetadata onto Prim, as actual USD metadata fields. Only fields that pass the filters
will be allowed.
If CombinedPrimMetadata contains metadata from multiple prim paths, this overload has some heuristics in order to try and
get all of the provided metadata written out to that single prim. This means some of these metadata entries may not end up on
prim at the "top level", but may instead be placed within nested metadata maps that mirror the prim path hierarchy.
If this behavior is not desired, feel free to use another overload of this function for more precise control.
```

<a id="sym-791058"></a>

## UnrealToUsd::ConvertMetadata

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 488 · prototype

```
bool UnrealToUsd::ConvertMetadata(const FUsdPrimMetadata & PrimMetadata,const pxr::UsdPrim & Prim,const TArray<FString> & BlockedPrefixFilters={},bool bInvertFilter=false)
```

[Разбор связанной реализации](symbols-0791.md#sym-790195)

Комментарий исходника

```
Writes out all metadata from PrimMetadata onto Prim, as actual USD metadata fields. Only fields that pass the filters
will be allowed.
```

<a id="sym-791059"></a>

## UnrealToUsd::ConvertMetadata

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 501 · prototype

```
bool UnrealToUsd::ConvertMetadata(const UUsdAssetUserData * AssetUserData,const pxr::UsdPrim & Prim,const TArray<FString> & BlockedPrefixFilters={},bool bInvertFilter=false)
```

[Разбор связанной реализации](symbols-0791.md#sym-790196)

Комментарий исходника

```
Writes out all of the collected metadata from AssetUserData onto Prim, as actual USD metadata fields. Only fields that
pass the filters will be allowed.
This overload will essentially just loop over all entries of AssetUserData's StageIdentifierToMetadata property and write
them all out using the overload of ConvertMetadata that receives FUsdCombinedPrimMetadata.
```

<a id="sym-791060"></a>

## UsdUtils::GetAttributesForProperty

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 516 · prototype

```
TArray<UE::FUsdAttribute> UsdUtils::GetAttributesForProperty(const UE::FUsdPrim & Prim,const FName & PropertyPath)
```

[Разбор связанной реализации](symbols-0791.md#sym-790187)

Комментарий исходника

```
Returns the attributes that in USD correspond to a property in UE.
The first one is the "main" attribute, when appropriate. e.g. for a RectLight prim and UnrealIdentifiers::IntensityPropertyName,
we'll receive intensity, exposure, width and height, in that order.
```

<a id="sym-791061"></a>

## UsdUtils::GetPropertiesForAttribute

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 524 · prototype

```
TArray<FName> UsdUtils::GetPropertiesForAttribute(const UE::FUsdPrim & Prim,const FString & AttrName)
```

[Разбор связанной реализации](symbols-0791.md#sym-790188)

Комментарий исходника

```
Returns the names of UE properties that need to be written to, when reading an USD attribute.
Example: If AttrName is "inputs:radius" and Prim is a SphereLight, this will return [UnrealIdentifiers::SourceRadiusPropertyName];
			If AttrName is "inputs:radius" and Prim is a DiskLight, this will return
         [UnrealIdentifiers::SourceWidthPropertyName, UnrealIdentifiers::SourceHeightPropertyName].
```

<a id="sym-791062"></a>

## UsdUtils::DensifyTimeSamplesIfNeeded

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDPrimConversion.h, строка 532 · prototype

```
void UsdUtils::DensifyTimeSamplesIfNeeded(const UE::FUsdPrim & Prim,const FName & PropertyPath,TArray<double> & InOutTimeSamples)
```

[Разбор связанной реализации](symbols-0791.md#sym-790189)

Комментарий исходника

```
Checks if the given property requires frame-by-frame baking due to non-linear attribute
interactions (e.g. light intensity = inputs:intensity * 2^inputs:exposure).
If so, densifies InOutTimeSamples to include every integer time code between the first and last
existing sample, ensuring the non-linear combination is properly captured as linear keyframes.
```

<a id="sym-791063"></a>

## UsdToUnreal::FTextureParameterValue::GetSRGBValue

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 72 · prototype

```
bool UsdToUnreal::FTextureParameterValue::GetSRGBValue() const
```

[Разбор связанной реализации](symbols-0791.md#sym-790241)

Комментарий исходника

```
Returns whether the texture should be parsed as sRGB or not, given the actually
authored "bSRGB" member and the fallback opinion provided by the texture group
```

<a id="sym-791064"></a>

## UsdToUnreal::ConvertMaterial

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 113 · prototype

```
bool UsdToUnreal::ConvertMaterial(const pxr::UsdPrim & InUsdShadeMaterialPrim,FUsdPreviewSurfaceMaterialData & OutMaterial,const TCHAR * InRenderContext=nullptr)
```

[Разбор связанной реализации](symbols-0791.md#sym-790242)

Комментарий исходника

```
Extracts material data from UsdShadeMaterial and places the results in Material. Note that since this is used for UMaterialInstanceDynamics at
runtime as well, it will not set base property overrides (e.g. BlendMode) or the parent material, and will just assume that the caller handles
that. Note that in order to receive the primvar to UV index mapping calculated within this function, the provided Material should have an
UUsdMaterialAssetImportData object as its AssetImportData.
@param UsdShadeMaterial - Shade material with the data to convert
@param OutMaterial - Output parameter that will be filled with the converted data
@param TexturesCache - Cache to prevent importing a texture more than once
@param RenderContext - Which render context output to read from the UsdShadeMaterial
@param bShareAssetsForIdenticalPrims - Whether to reuse identical textures found in the TextureCache or to create dedicated textures for each material
@return Whether the conversion was successful or not.
```

<a id="sym-791065"></a>

## UsdToUnreal::ConvertMaterial

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 118 · prototype

```
bool UsdToUnreal::ConvertMaterial(const pxr::UsdShadeMaterial & UsdShadeMaterial,UMaterialInstance & OutMaterial,UUsdAssetCache3 * TexturesCache=nullptr,const TCHAR * RenderContext=nullptr,bool bShareAssetsForIdenticalPrims=true)
```

[Разбор связанной реализации](symbols-0791.md#sym-790243)

<a id="sym-791066"></a>

## UsdToUnreal::ConvertMaterial

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 125 · prototype

```
bool UsdToUnreal::ConvertMaterial(const pxr::UsdShadeMaterial & UsdShadeMaterial,UMaterial & OutMaterial,UUsdAssetCache3 * TexturesCache=nullptr,const TCHAR * RenderContext=nullptr,bool bShareAssetsForIdenticalPrims=true)
```

[Разбор связанной реализации](symbols-0791.md#sym-790244)

<a id="sym-791067"></a>

## UsdToUnreal::ConvertShadeInputsToParameters

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 144 · prototype

```
bool UsdToUnreal::ConvertShadeInputsToParameters(const pxr::UsdShadeMaterial & UsdShadeMaterial,UMaterialInstance & MaterialInstance,UUsdAssetCache3 * TexturesCache,const TCHAR * RenderContext=nullptr,bool bShareAssetsForIdenticalPrims=true)
```

[Разбор связанной реализации](symbols-0791.md#sym-790246)

Комментарий исходника

```
Attemps to assign the values of the surface shader inputs to the MaterialInstance parameters by matching the inputs display names to the
parameters names.
@param UsdShadeMaterial - Shade material with the data to convert
@param MaterialInstance - Material instance on which we will set the parameter values
@param TexturesCache - Cache to prevent importing a texture more than once
@param RenderContext - The USD render context to use when fetching the surface shader
@param ReuseIdenticalAssets - Whether to reuse identical textures found in the TextureCache or to create dedicated textures for each material
@return Whether the conversion was successful or not.
```

<a id="sym-791068"></a>

## UnrealToUsd::ConvertMaterialToBakedSurface

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 167 · prototype

```
bool UnrealToUsd::ConvertMaterialToBakedSurface(const UMaterialInterface & InMaterial,const TArray<FPropertyEntry> & InMaterialProperties,const FIntPoint & InDefaultTextureSize,const FDirectoryPath & InTexturesDir,pxr::UsdPrim & OutUsdShadeMaterialPrim,bool bInDecayTexturesToSinglePixel=true)
```

[Разбор связанной реализации](symbols-0791.md#sym-790247)

Комментарий исходника

```
Bakes InMaterial into textures and constants, and configures OutUsdShadeMaterial to use the baked data.
@param InMaterial - Source material to bake
@param InMaterialProperties - Material properties to bake from InMaterial
@param InDefaultTextureSize - Size of the baked texture to use for any material property that does not have a custom size set
@param InTexturesDir - Directory where the baked textures will be placed
@param OutUsdShadeMaterialPrim - UsdPrim with the UsdShadeMaterial schema that will be configured to use the baked textures and constants
@param bInDecayTexturesToSinglePixel - Whether to use a single value directly on the material instead of writing out textures with that
have a single uniform color value for all pixels
@return Whether the conversion was successful or not.
```

<a id="sym-791069"></a>

## UnrealToUsd::ConvertFlattenMaterial

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 188 · prototype

```
bool UnrealToUsd::ConvertFlattenMaterial(const FString & InMaterialName,FFlattenMaterial & InMaterial,const TArray<FPropertyEntry> & InMaterialProperties,const FDirectoryPath & InTexturesDir,UE::FUsdPrim & OutUsdShadeMaterialPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790248)

Комментарий исходника

```
Converts a flattened material's data into textures placed at InTexturesDir, and configures OutUsdShadeMaterial to use the baked textures.
Note that to avoid a potentially useless copy, InMaterial's samples will be modified in place to have 255 alpha before being exported to
textures.

@param MaterialName - Name of the material, used as prefix on the exported texture filenames
@param InMaterial - Source material to bake
@param InMaterialProperties - Object used *exclusively* to provide floating point constant values if necessary
@param InTexturesDir - Directory where the baked textures will be placed
@param OutUsdShadeMaterialPrim - UsdPrim with the UsdShadeMaterial schema that will be configured to use the baked textures and constants
@return Whether the conversion was successful or not.
```

<a id="sym-791070"></a>

## UsdUtils::AuthorUnrealMaterialBinding

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 205 · prototype

```
void UsdUtils::AuthorUnrealMaterialBinding(pxr::UsdPrim & MeshOrGeomSubsetPrim,const FString & UnrealMaterialPathName,bool bStrongerThanDescendants=false)
```

[Разбор связанной реализации](symbols-0791.md#sym-790266)

Комментарий исходника

```
Writes UnrealMaterialPathName as a material binding for MeshOrGeomSubsetPrim, either by reusing an existing UsdShadeMaterial
binding if it already has an 'unreal' render context output and the expected structure, or by creating a new Material prim
that fulfills those requirements and binding to it (optionally with strongerThanDescendants strength in that case).

Doesn't write to the 'unrealMaterial' attribute at all, as we intend on deprecating it in the future.
```

<a id="sym-791071"></a>

## UsdUtils::AuthorUnrealCollectionBasedMaterialBinding

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 222 · prototype

```
void UsdUtils::AuthorUnrealCollectionBasedMaterialBinding(const pxr::UsdPrim & CollectionPrim,const pxr::UsdPrim & TargetMeshOrGeomSubsetPrim,const FString & UnrealMaterialPathName)
```

[Разбор связанной реализации](symbols-0791.md#sym-790267)

Комментарий исходника

```
Similar to AuthorUnrealMaterialBinding, but instead of authoring material bindings directly to TargetMeshOrGeomSubsetPrim,
it will instead author collection-based material bindings on the CollectionPrim, that instead target TargetMeshOrGeomSubsetPrim.

It will try reusing existing collections and UnrealMaterials, but otherwise it will author a new collection within CollectionPrim,
and a new UnrealMaterial as a sibling of CollectionPrim, referring to UnrealMaterialPathName.

This is useful if CollectionPrim is an instance root, and TargetMeshOrGeomSubsetPrim is an instance proxy, for example.

WARNING: In order to get collection-based bindings to work, TargetMeshOrGeomSubsetPrim must be a descendant of CollectionPrim.
```

<a id="sym-791072"></a>

## UsdUtils::GetUnrealSurfaceOutput

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 230 · prototype

```
TOptional<FString> UsdUtils::GetUnrealSurfaceOutput(const pxr::UsdPrim & MaterialPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790268)

Комментарий исходника

```
Returns a path to an UE asset (e.g. "/Game/Assets/Red.Red") if MaterialPrim has an 'unreal' render context surface output that points at one
```

<a id="sym-791073"></a>

## UsdUtils::SetUnrealSurfaceOutput

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 240 · prototype

```
bool UsdUtils::SetUnrealSurfaceOutput(pxr::UsdPrim & MaterialPrim,const FString & UnrealMaterialPathName)
```

[Разбор связанной реализации](symbols-0791.md#sym-790269)

Комментарий исходника

```
Sets which UE material asset the 'unreal' render context surface output of MaterialPrim is pointing at (creating the surface output
on-demand if needed)

@param MaterialPrim - pxr::UsdPrim with the pxr::UsdShadeMaterial schema to update the 'unreal' surface output of
@param UnrealMaterialPathName - Path to an UE UMaterialInterface asset (e.g. "/Game/Assets/Red.Red")
@return Whether we successfully set the surface output or not
```

<a id="sym-791074"></a>

## UsdUtils::HasSurfaceOutput

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 243 · prototype

```
bool UsdUtils::HasSurfaceOutput(const pxr::UsdPrim & MaterialPrim,const FName & RenderContext)
```

[Разбор связанной реализации](symbols-0791.md#sym-790270)

Комментарий исходника

```
Returns whether MaterialPrim is an actual Material, and has a surface output authored for the provided render context
```

<a id="sym-791075"></a>

## UsdUtils::HasSurfaceOutput

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 244 · prototype

```
bool UsdUtils::HasSurfaceOutput(const pxr::UsdPrim & MaterialPrim,const TArray<FString> & RenderContexts)
```

[Разбор связанной реализации](symbols-0791.md#sym-790271)

<a id="sym-791076"></a>

## UsdUtils::HasDisplacementOutput

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 247 · prototype

```
bool UsdUtils::HasDisplacementOutput(const pxr::UsdPrim & MaterialPrim,const FName & RenderContext)
```

[Разбор связанной реализации](symbols-0791.md#sym-790272)

Комментарий исходника

```
Returns whether MaterialPrim is an actual Material, and has a displacement output authored for the provided render context
```

<a id="sym-791077"></a>

## UsdUtils::HasDisplacementOutput

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 248 · prototype

```
bool UsdUtils::HasDisplacementOutput(const pxr::UsdPrim & MaterialPrim,const TArray<FString> & RenderContexts)
```

[Разбор связанной реализации](symbols-0791.md#sym-790273)

<a id="sym-791078"></a>

## UsdUtils::HasVolumeOutput

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 251 · prototype

```
bool UsdUtils::HasVolumeOutput(const pxr::UsdPrim & MaterialPrim,const FName & RenderContext)
```

[Разбор связанной реализации](symbols-0791.md#sym-790274)

Комментарий исходника

```
Returns whether MaterialPrim is an actual Material, and has a volume output authored for the provided render context
```

<a id="sym-791079"></a>

## UsdUtils::HasVolumeOutput

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 252 · prototype

```
bool UsdUtils::HasVolumeOutput(const pxr::UsdPrim & MaterialPrim,const TArray<FString> & RenderContexts)
```

[Разбор связанной реализации](symbols-0791.md#sym-790275)

<a id="sym-791080"></a>

## UsdUtils::IsMaterialTranslucent

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 258 · prototype

```
bool UsdUtils::IsMaterialTranslucent(const pxr::UsdShadeMaterial & UsdShadeMaterial)
```

[Разбор связанной реализации](symbols-0791.md#sym-790276)

Комментарий исходника

```
Returns whether the material needs to be rendered with the Translucent rendering mode.
This function exists because we need this information *before* we pick the right parent for a material instance and properly convert it.
```

<a id="sym-791081"></a>

## UsdUtils::IsMaterialTranslucent

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 259 · prototype

```
bool UsdUtils::IsMaterialTranslucent(const UsdToUnreal::FUsdPreviewSurfaceMaterialData & ConvertedMaterial)
```

[Разбор связанной реализации](symbols-0791.md#sym-790277)

<a id="sym-791082"></a>

## UsdUtils::HashShadeMaterial

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 261 · prototype

```
FSHAHash UsdUtils::HashShadeMaterial(const pxr::UsdShadeMaterial & UsdShadeMaterial,const pxr::TfToken & RenderContext=pxr::UsdShadeTokens->universalRenderContext)
```

[Разбор связанной реализации](symbols-0791.md#sym-790278)

<a id="sym-791083"></a>

## UsdUtils::HashShadeMaterial

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 265 · prototype

```
void UsdUtils::HashShadeMaterial(const pxr::UsdShadeMaterial & UsdShadeMaterial,FSHA1 & InOutHash,const pxr::TfToken & RenderContext=pxr::UsdShadeTokens->universalRenderContext)
```

[Разбор связанной реализации](symbols-0791.md#sym-790279)

<a id="sym-791084"></a>

## UsdUtils::GetResolvedAssetPath

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 272 · prototype

```
FString UsdUtils::GetResolvedAssetPath(const pxr::UsdAttribute & AssetPathAttr,pxr::UsdTimeCode TimeCode=pxr::UsdTimeCode::Default ())
```

[Разбор связанной реализации](symbols-0791.md#sym-790249)

Комментарий исходника

```
Returns the resolved path from an pxr::SdfAssetPath attribute. For UDIMs path, returns the path to the 1001 tile.
```

<a id="sym-791085"></a>

## UsdUtils::GetTextureHash

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 279 · prototype

```
FString UsdUtils::GetTextureHash(const FString & ResolvedTexturePath,bool bSRGB,TextureCompressionSettings CompressionSettings,TextureAddress AddressX,TextureAddress AddressY)
```

[Разбор связанной реализации](symbols-0791.md#sym-790250)

Комментарий исходника

```
Computes and returns the hash string for the texture at the given path.
Handles regular texture asset paths as well as asset paths identifying textures inside Usdz archives.
Returns an empty string if the texture could not be hashed.
```

<a id="sym-791086"></a>

## UsdUtils::CreateTexture

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 287 · prototype

```
UTexture * UsdUtils::CreateTexture(const FString & ResolvedTexturePath,FName SanitizedName,TextureGroup Group=TEXTUREGROUP_World,EObjectFlags Flags=RF_Public|RF_Standalone|RF_Transactional,UObject * Outer=GetTransientPackage (),bool bForceLinear=false,bool bIsUDIMPath=false)
```

[Разбор связанной реализации](symbols-0791.md#sym-790251)

<a id="sym-791087"></a>

## UsdUtils::NotifyIfVirtualTexturesNeeded

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 298 · prototype

```
void UsdUtils::NotifyIfVirtualTexturesNeeded(UTexture * Texture)
```

[Разбор связанной реализации](symbols-0791.md#sym-790252)

Комментарий исходника

```
Checks if this texture needs virtual textures and emits a warning if it is disabled for the project
```

<a id="sym-791088"></a>

## UsdUtils::MaterialPropertyToFlattenProperty

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 302 · prototype

```
EFlattenMaterialProperties UsdUtils::MaterialPropertyToFlattenProperty(EMaterialProperty MaterialProperty)
```

[Разбор связанной реализации](symbols-0791.md#sym-790253)

Комментарий исходника

```
Convert between the two different types used to represent material channels to bake
```

<a id="sym-791089"></a>

## UsdUtils::FlattenPropertyToMaterialProperty

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 305 · prototype

```
EMaterialProperty UsdUtils::FlattenPropertyToMaterialProperty(EFlattenMaterialProperties FlattenProperty)
```

[Разбор связанной реализации](symbols-0791.md#sym-790255)

Комментарий исходника

```
Convert between the two different types used to represent material channels to bake
```

<a id="sym-791090"></a>

## UsdUtils::CollapseConstantChannelsToSinglePixel

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 309 · prototype

```
void UsdUtils::CollapseConstantChannelsToSinglePixel(FFlattenMaterial & InMaterial)
```

[Разбор связанной реализации](symbols-0791.md#sym-790256)

Комментарий исходника

```
Converts channels that have the same value for every pixel into a channel that only has a single pixel with that value
```

<a id="sym-791091"></a>

## UsdUtils::MarkMaterialPrimWithWorldSpaceNormals

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 312 · prototype

```
bool UsdUtils::MarkMaterialPrimWithWorldSpaceNormals(const UE::FUsdPrim & MaterialPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790259)

Комментарий исходника

```
Temporary function until UnrealWrappers can create attributes, just adds a custom bool attribute 'worldSpaceNormals' as true
```

<a id="sym-791092"></a>

## UsdUtils::SetScalarParameterValue

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 315 · prototype

```
void UsdUtils::SetScalarParameterValue(UMaterialInstance & Material,const TCHAR * ParameterName,float ParameterValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790260)

Комментарий исходника

```
Sets material instance parameters whether Material is a MaterialInstanceConstant or a MaterialInstanceDynamic
```

<a id="sym-791093"></a>

## UsdUtils::SetVectorParameterValue

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 316 · prototype

```
void UsdUtils::SetVectorParameterValue(UMaterialInstance & Material,const TCHAR * ParameterName,FLinearColor ParameterValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790261)

<a id="sym-791094"></a>

## UsdUtils::SetTextureParameterValue

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 317 · prototype

```
void UsdUtils::SetTextureParameterValue(UMaterialInstance & Material,const TCHAR * ParameterName,UTexture * ParameterValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790262)

<a id="sym-791095"></a>

## UsdUtils::SetBoolParameterValue

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 318 · prototype

```
void UsdUtils::SetBoolParameterValue(UMaterialInstance & Material,const TCHAR * ParameterName,bool bParameterValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790263)

<a id="sym-791096"></a>

## UsdUtils::GetMaterialXFilePaths

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDShadeConversion.h, строка 322 · prototype

```
TArray<FString> UsdUtils::GetMaterialXFilePaths(const pxr::UsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790264)

Комментарий исходника

```
Retrieve MaterialX file from a prim
```

<a id="sym-791097"></a>

## UsdUtils::operator <<

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 73 · function

```
FArchive & UsdUtils::operator <<(FArchive & Ar,FUsdBlendShapeInbetween & BlendShape)
```

Границы Ctags · строки 73–78

```
75 Операция — Ar << BlendShape.Name
76 Операция — Ar << BlendShape.InbetweenWeight
77 Возвращает Ar
```

<a id="sym-791098"></a>

## UsdUtils::FUsdBlendShape::IsValid

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 93 · function

```
bool UsdUtils::FUsdBlendShape::IsValid() const
```

AST · строки 93–96

```
95 Возвращает Vertices.Num() > 0
```

<a id="sym-791099"></a>

## UsdUtils::operator <<

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 98 · function

```
FArchive & UsdUtils::operator <<(FArchive & Ar,FUsdBlendShape & BlendShape)
```

Границы Ctags · строки 98–103

```
100 Операция — Ar << BlendShape.Name
101 Операция — Ar << BlendShape.Inbetweens
102 Возвращает Ar
```

<a id="sym-791100"></a>

## UsdUtils::ResolveWeightsForBlendShape

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 121 · prototype

```
void UsdUtils::ResolveWeightsForBlendShape(const FUsdBlendShape & InBlendShape,float InWeight,float & OutPrimaryWeight,TArray<float> & OutInbetweenWeights)
```

Комментарий исходника

```
We decompose inbetween blend shapes on import into separate morph targets, alongside the primary blend shape, which also becomes a morph
target. This function returns the morph target weights for the primary morph target, as well as all the morph targets for inbetween shapes of
'InBlendShape', given an initial input weight value for the USD blend shape. Calculations are done following the equations at
https://graphics.pixar.com/usd/docs/api/_usd_skel__schemas.html#UsdSkel_BlendShape_Inbetweens

Note: This assumes that the morph targets in InBlendShape are sorted by weight.
```

<a id="sym-791101"></a>

## UsdUtils::GetBoneTransforms

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 128 · prototype

```
void UsdUtils::GetBoneTransforms(USkeletalMeshComponent * Component,TArray<FTransform> & BoneTransforms)
```

[Разбор связанной реализации](symbols-0791.md#sym-790304)

<a id="sym-791102"></a>

## UsdUtils::RefreshSkeletalMeshComponent

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 129 · prototype

```
void UsdUtils::RefreshSkeletalMeshComponent(USkeletalMeshComponent & Component)
```

[Разбор связанной реализации](symbols-0791.md#sym-790305)

<a id="sym-791103"></a>

## UsdUtils::CreateSkinningQuery

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 133 · prototype

```
UE::FUsdSkelSkinningQuery UsdUtils::CreateSkinningQuery(const pxr::UsdPrim & SkinnedMeshPrim,const pxr::UsdSkelSkeletonQuery & SkeletonQuery)
```

[Разбор связанной реализации](symbols-0791.md#sym-790306)

Комментарий исходника

```
Allows creation of a skinning query from the underlying skinned mesh and skeleton. Adapted from the USD SDK implementation
```

<a id="sym-791104"></a>

## UsdUtils::BindAnimationSource

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 142 · prototype

```
void UsdUtils::BindAnimationSource(pxr::UsdPrim & Prim,const pxr::UsdPrim & AnimationSource)
```

[Разбор связанной реализации](symbols-0791.md#sym-790307)

Комментарий исходника

```
Sets prim AnimationSource as the animation source for prim Prim.
Applies the SkelBindingAPI to Prim. See pxr::SkelBindingAPI::GetAnimationSourceRel.
```

<a id="sym-791105"></a>

## UsdUtils::FindFirstAnimationSource

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 147 · prototype

```
UE::FUsdPrim UsdUtils::FindFirstAnimationSource(const UE::FUsdPrim & InSkelRootPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790308)

Комментарий исходника

```
Returns the SkelAnimation prim that is resolved for the first skeletal binding of SkelRootPrim, if it is a SkelRoot.
```

<a id="sym-791106"></a>

## UsdUtils::FindAnimationSource

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 152 · prototype

```
UE::FUsdPrim UsdUtils::FindAnimationSource(const pxr::UsdPrim & InSkelRootPrim,const pxr::UsdPrim & InSkeletonPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790309)

Комментарий исходника

```
Returns the SkelAnimation prim that is bound as animation source for the provided skeleton
```

<a id="sym-791107"></a>

## UsdUtils::GetClosestParentSkelRoot

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 158 · prototype

```
UE::FUsdPrim UsdUtils::GetClosestParentSkelRoot(const pxr::UsdPrim & SomePrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790310)

Комментарий исходника

```
Convenience function that traverses through ancestors up from SomePrim and returns the first SkelRoot prim that it finds,
returning an invalid prim in case it doesn't find anything
```

<a id="sym-791108"></a>

## UsdUtils::GetSkelQueries

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 166 · prototype

```
bool UsdUtils::GetSkelQueries(const pxr::UsdSkelRoot & InSkelRootPrim,const pxr::UsdSkelSkeleton & InSkeletonPrim,pxr::UsdSkelBinding & OutSkelBinding,pxr::UsdSkelSkeletonQuery & OutSkeletonQuery,pxr::UsdSkelCache * InOutSkelCache=nullptr)
```

[Разбор связанной реализации](symbols-0791.md#sym-790311)

Комментарий исходника

```
Convenience function to use/populate a SkelCache on a SkelRoot and retrieve the SkelBinding/SkeletonQuery for a
particular InSkeletonPrim. You can retrieve the AnimQuery from the SkeletonQuery as well.
A temp SkelCache will be constructed if none is provided.
Returns true whether we managed to retrieve everything.
```

<a id="sym-791109"></a>

## UsdUtils::ApplyBlendShape

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 187 · prototype

```
bool UsdUtils::ApplyBlendShape(FMeshDescription & InOutMeshDescription,const pxr::UsdPrim & InBlendShapePrim,const FTransform & AdditionalTransform,float Weight=1.0f,const FString InInbetweenName={} )
```

[Разбор связанной реализации](symbols-0791.md#sym-790312)

Комментарий исходника

```
Converts and applies the blend shape deltas from InBlendShapePrim onto the mesh described by InOutMeshDescription.
Note that we expect InOutMeshDescription and InBlendShapePrim to at least have a matching number of vertices/points.
@param InOutMeshDescription - The mesh data to deform with the blend shape
@param InBlendShapePrim - The UsdSkelBlendShape prim to deform the mesh with
@param GeomBindTransform - USD-space transform applied to the point/normal deltas before any other transformation
@param AdditionalTransform - Unreal-space transform applied to the normal deltas after all other transformations
@param Weight - Scalar that multiplies the deltas before they're applied to the mesh deformation:
                0.0f means no effect, 1.0f adds the deltas at full strength, etc.
@param InInbetweenName - The name of the inbetween shape of InBlendShapePrim to apply instead, if any.
                         If left empty (default) the main blend shape is applied instead.
@return Whether the conversion was successful or not.
```

<a id="sym-791110"></a>

## UsdUtils::ApplyBlendShape

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 194 · prototype

```
bool UsdUtils::ApplyBlendShape(FMeshDescription & InOutMeshDescription,const pxr::UsdPrim & InBlendShapePrim,const FMatrix & GeomBindTransform,const FTransform & AdditionalTransform,float Weight=1.0f,const FString InInbetweenName={} )
```

[Разбор связанной реализации](symbols-0791.md#sym-790313)

<a id="sym-791111"></a>

## UsdToUnreal::ConvertSkeleton

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 233 · prototype

```
bool UsdToUnreal::ConvertSkeleton(const pxr::UsdSkelSkeletonQuery & UsdSkeletonQuery,FUsdSkeletonData & ConvertedData,bool bEnsureAtLeastOneBone=true,bool bEnsureSingleRootBone=true)
```

[Разбор связанной реализации](symbols-0791.md#sym-790292)

Комментарий исходника

```
Extracts skeleton data from UsdSkeletonQuery and places the results in ConvertedData.
@param UsdSkeletonQuery - SkeletonQuery with the data to convert
@param ConvertedData - Output parameter that will be filled with the converted data
@param bEnsureAtLeastOneBone - Whether to ensure the resulting ConvertedData contains at least one bone (adding one if needed)
@param bEnsureSingleRootBone - Whether to ensure the resulting ConvertedData has a *single* root bone
                               (adding a new one and reparenting the previous root bones to it, if needed)
@return Whether the conversion was successful or not.
```

<a id="sym-791112"></a>

## UsdToUnreal::ConvertSkeleton

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 245 · prototype

```
bool UsdToUnreal::ConvertSkeleton(const pxr::UsdSkelSkeletonQuery & UsdSkeletonQuery,FSkeletalMeshImportData & SkelMeshImportData)
```

[Разбор связанной реализации](symbols-0791.md#sym-790293)

Комментарий исходника

```
Extracts skeleton data from UsdSkeletonQuery and places the results in SkelMeshImportData.
@param UsdSkeletonQuery - SkeletonQuery with the data to convert
@param SkelMeshImportData - Output parameter that will be filled with the converted data
@return Whether the conversion was successful or not.
```

<a id="sym-791113"></a>

## UsdToUnreal::ConvertBlendShape

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 263 · prototype

```
bool UsdToUnreal::ConvertBlendShape(const pxr::UsdSkelBlendShape & UsdBlendShape,const FUsdStageInfo & StageInfo,uint32 PointIndexOffset,TSet<FString> & UsedMorphTargetNames,UsdUtils::FBlendShapeMap & OutBlendShapes,const FUsdMeshConversionOptions & Options=FUsdMeshConversionOptions::DefaultOptions)
```

[Разбор связанной реализации](symbols-0791.md#sym-790298)

Комментарий исходника

```
Converts an USD blend shape into zero, one or more FUsdBlendShapes, and places them in OutBlendShapes
@param UsdBlendShape - Source USD object with the blend shape data
@param StageInfo - Details about the stage, required to do the coordinate conversion from the USD blend shape to morph target data
@param LODIndex - LODIndex of the SkeletalMesh that will use the imported FUsdBlendShape
@param AdditionalTransform - Additional affine transform to apply to the blend shape deltas and tangents (Note: No longer used, even in the
deprecated overload of this function)
@param PointIndexOffset - Index into the corresponding SkelMeshImportData.Points where the points corresponding to the UsdBlendShape's prim
start
@param UsedMorphTargetNames - Names that the newly created FUsdBlendShapes cannot have (this function will also add the names of the newly
created FUsdBlendShapes to it)
@param OutBlendShapes - Where the newly created blend shapes will be added to
@param Options - Generic mesh conversion options to use when converting the blend shape
@param GeomBindTransform - USD-space transform to be applied to the point and normal offsets before any other coordinate space conversion
@return Whether the conversion was successful or not.
```

<a id="sym-791114"></a>

## UsdToUnreal::ConvertBlendShape

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 271 · prototype

```
bool UsdToUnreal::ConvertBlendShape(const pxr::UsdSkelBlendShape & UsdBlendShape,const FUsdStageInfo & StageInfo,int32 LODIndex,uint32 PointIndexOffset,TSet<FString> & UsedMorphTargetNames,UsdUtils::FBlendShapeMap & OutBlendShapes,const FUsdMeshConversionOptions & Options,const pxr::GfMatrix4d * GeomBindTransform=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-791115"></a>

## UsdToUnreal::ConvertSkinnedMesh

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 298 · prototype

```
bool UsdToUnreal::ConvertSkinnedMesh(const pxr::UsdSkelSkinningQuery & UsdSkinningQuery,const pxr::UsdSkelSkeletonQuery & SkeletonQuery,FSkeletalMeshImportData & SkelMeshImportData,UsdUtils::FUsdPrimMaterialAssignmentInfo & MaterialAssignments,const FUsdMeshConversionOptions & CommonOptions=FUsdMeshConversionOptions::DefaultOptions)
```

[Разбор связанной реализации](symbols-0791.md#sym-790295)

Комментарий исходника

```
Extracts skeletal mesh data fro UsdSkinningQuery, and places the results in SkelMeshImportData.

If a PrimvarToUVIndex mapping is provided in MaterialAssignments, it will be used to remap the read
primvars into UV sets. Otherwise, a new PrimvarToUVIndex map will be constructed on-demand and assigned
to MaterialAssignments instead.

@param UsdSkinningQuery - SkinningQuery with the data to convert
@param SkeletonQuery - Query object for the skeleton this mesh is bound to
@param AdditionalTransform - Additional transform to apply to the vertices of the mesh (Note: No longer used, even in the deprecated overload
of this function)
@param SkelMeshImportData - Output parameter that will be filled with the converted data
@param MaterialAssignments - Output parameter that will be filled with the material assignment data extracted from UsdSkinningQuery
@param CommonOptions - Generic mesh conversion options to use for the conversion
@return Whether the conversion was successful or not.
```

<a id="sym-791116"></a>

## UsdToUnreal::ConvertSkelAnim

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 326 · prototype

```
bool UsdToUnreal::ConvertSkelAnim(const pxr::UsdSkelSkeletonQuery & InUsdSkeletonQuery,const pxr::VtArray<pxr::UsdSkelSkinningQuery> * InSkinningTargets,const UsdUtils::FBlendShapeMap * InBlendShapes,bool bInInterpretLODs,const pxr::UsdPrim & RootMotionPrim,UAnimSequence * OutSkeletalAnimationAsset,float * OutStartOffsetSeconds=nullptr,float * OutScaleSeconds=nullptr)
```

[Разбор связанной реализации](symbols-0791.md#sym-790296)

Комментарий исходника

```
Will extract animation data from the animation source of InUsdSkeletonQuery's skeleton, and populate OutSkeletalAnimationAsset with the data.
Warning: UAnimSequence must be previously set with a USkeleton generated from the skeletal data of the same UsdSkelSkeletonQuery.
@param InUsdSkeletonQuery - SkinningQuery with the data to convert
@param InSkinningTargets - Skinned meshes that use the skeleton of InUsdSkeletonQuery. Required to fetch the blend shape ordering of each mesh.
Optional (can be nullptr to ignore)
@param InBlendShapes - Converted blend shape data that will be used to interpret blend shape weights as morph target weight float curves.
Optional (can be nullptr to ignore)
@param InInterpretLODs - Whether we try parsing animation data from all LODs of skinning meshes that are inside LOD variant sets
@param RootMotionPrim - Optional prim whose transform animation will be concatenaded into the root bone's regular joint animation
@param OutSkeletalAnimationAsset - Output parameter that will be filled with the converted data
@param OutStartOffsetSeconds - Optional output parameter that will be filled with the offset in seconds of when this UAnimSequence asset should
be played since the start of the stage to match the intended composed animation. The baked UAnimSequence will only contain the range between the
first and last joint and/or blend shape timeSamples, and so the offset is needed to properly position the animation on the stage's timeline.
This is in seconds because the main use case is to use this offset when animating USkeletalMeshComponents, and those drive their UAnimSequences
with seconds.
@param OutScaleSeconds - Optional output parameter that will be filled with the total scale difference between the playback speed of the 
baked AnimSequence and the stage
@return Whether the conversion was successful or not.
```

<a id="sym-791117"></a>

## UsdToUnreal::ConvertSkeletalImportData

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 345 · prototype

```
bool UsdToUnreal::ConvertSkeletalImportData(TArray<FSkeletalMeshImportData> & InLODIndexToSkeletalMeshImportData,const TArray<SkeletalMeshImportData::FBone> & InSkeletonBones,UsdUtils::FBlendShapeMap & InBlendShapesByPath,USkeletalMesh * InOutSkeletalMesh)
```

[Разбор связанной реализации](symbols-0791.md#sym-790301)

Комментарий исходника

```
Fills in InOutSkeletalMesh (and its Skeleton) with all the provided data converted from USD.
@param InLODIndexToSkeletalMeshImportData - Container with the imported skeletal mesh data per LOD level
@param InSkeletonBones - Bones to use for the reference skeleton (skeleton data on each LODIndexToSkeletalMeshImportData will be ignored).
@param InBlendShapesByPath - Blend shapes to convert to morph targets
@param InOutSkeletalMesh - SkeletalMesh to receive the converted data. It should have a valid USkeleton set.
@return Whether the conversion was successful or not.
```

<a id="sym-791118"></a>

## UnrealToUsd::ConvertSkeleton

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 367 · prototype

```
bool UnrealToUsd::ConvertSkeleton(const USkeleton * Skeleton,pxr::UsdSkelSkeleton & UsdSkeleton)
```

[Разбор связанной реализации](symbols-0791.md#sym-790316)

Комментарий исходника

```
Converts the bone data from Skeleton into UsdSkeleton.
WARNING: Sometimes Skeleton->ReferenceSkeleton() has slightly different transforms than USkeletalMesh->GetRefSkeleton(), so make
sure you're using the correct one for what you wish to do!

@param Skeleton - Source UE data to convert
@param UsdSkeleton - Previously created prim with the UsdSkelSkeleton schema that will be filled with converted data
@return Whether the conversion was successful or not.
```

<a id="sym-791119"></a>

## UnrealToUsd::ConvertSkeleton

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 368 · prototype

```
bool UnrealToUsd::ConvertSkeleton(const FReferenceSkeleton & ReferenceSkeleton,pxr::UsdSkelSkeleton & UsdSkeleton)
```

[Разбор связанной реализации](symbols-0791.md#sym-790314)

<a id="sym-791120"></a>

## UnrealToUsd::ConvertJointsAttribute

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 371 · prototype

```
bool UnrealToUsd::ConvertJointsAttribute(const FReferenceSkeleton & ReferenceSkeleton,pxr::UsdAttribute & JointsAttribute)
```

[Разбор связанной реализации](symbols-0791.md#sym-790315)

Комментарий исходника

```
Fill out a UsdSkelAnimation's Joints attribute with data from ReferenceSkeleton, taking care to concatenate bone paths
```

<a id="sym-791121"></a>

## UnrealToUsd::ConvertSkeletalMesh

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 386 · prototype

```
bool UnrealToUsd::ConvertSkeletalMesh(const USkeletalMesh * SkeletalMesh,pxr::UsdPrim & SkelRootPrim,const pxr::UsdTimeCode TimeCode=pxr::UsdTimeCode::Default (),UE::FUsdStage * StageForMaterialAssignments=nullptr,int32 LowestMeshLOD=0,int32 HighestMeshLOD=INT32_MAX)
```

[Разбор связанной реализации](symbols-0791.md#sym-790317)

Комментарий исходника

```
Converts SkeletalMesh, its skeleton and morph target data into the corresponding USD objects and populates SkelRoot with them, at time TimeCode
@param SkeletalMesh - Mesh with the source data. If it contains multiple LODs it will lead to the creation of LOD variant sets and variants
within SkelRoot
@param SkelRoot - Root prim of the output source data. Child UsdSkelSkeleton, UsdGeomMesh, and UsdSkelBlendShape will be created as children of
it, containing the converted data
@param TimeCode - TimeCode with which the converted data will be placed in the USD stage
@param StageForMaterialAssignments - Stage to use when authoring material assignments (we use this when we want to export the mesh to a payload
layer, but the material assignments to an asset layer)
@param LowestMeshLOD - Lowest LOD of the UStaticMesh to export (start of the LOD range)
@param HighestMeshLOD - Lowest LOD of the UStaticMesh to export (end of the LOD range)
@return Whether the conversion was successful or not.
```

<a id="sym-791122"></a>

## UnrealToUsd::ConvertAnimSequence

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 402 · prototype

```
bool UnrealToUsd::ConvertAnimSequence(UAnimSequence * AnimSequence,pxr::UsdPrim & SkelAnimPrim)
```

[Разбор связанной реализации](symbols-0791.md#sym-790318)

Комментарий исходника

```
Converts an AnimSequence to a UsdSkelAnimation. Includes bone transforms and blend shape weights.
Keys will be baked at the stage TimeCodesPerSecond resolution.
@param AnimSequence - The AnimSequence to convert
@param SkelAnimPrim - Expected to be of type UsdkSkelAnimation
@return Whether the conversion was successful or not.
```

<a id="sym-791123"></a>

## UnrealToUsd::ConvertControlRigSection

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDSkeletalDataConversion.h, строка 422 · prototype

```
bool UnrealToUsd::ConvertControlRigSection(UMovieSceneControlRigParameterSection * InSection,const FMovieSceneInverseSequenceTransform & InTransform,UMovieScene * InMovieScene,IMovieScenePlayer * InPlayer,const FReferenceSkeleton & InRefSkeleton,pxr::UsdPrim & InSkelRoot,pxr::UsdPrim & OutSkelAnimPrim,const UsdUtils::FBlendShapeMap * InBlendShapeMap=nullptr)
```

[Разбор связанной реализации](symbols-0791.md#sym-790320)

Комментарий исходника

```
Plays the provided Section in the background, driving its ControlRig and baking to USD the animated bones and
curves end result.
@param InSection - The section to bake;
@param InTransform - A time transform to apply to the baked data before writing out;
@param InMovieScene - The MovieScene that contains InSection (we can't access via the Outer chain from this RTTI
                      module);
@param IMovieScenePlayer - The player to drive the InSection with (e.g. a Sequencer instance);
@param InRefSkeleton - Skeleton that describes the target Skeleton prim bone structure to use (the control rig
                       may have an arbitrary bone hierarchy, but we always want to write bones compatible with
                       the target UsdSkelRoot and its child prims);
@param InSkelRoot - The SkelRoot that we're writing to (in some cases we need to update Mesh prims, and only
                    the meshes within this SkelRoot will be updated);
@param OutSkelAnimPrim - The SkelAnimation prim to receive the baked data;
@param InBlendShapeMap - Optional map describing the stage blend shapes, in case baking of the rig's animation
                         curves is desired;
@return Whether the conversion was successful or not.
```

<a id="sym-791124"></a>

## FUsdStageInfo::FUsdStageInfo

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 55 · prototype

```
FUsdStageInfo::FUsdStageInfo(const pxr::UsdStageRefPtr & Stage)
```

[Разбор связанной реализации](symbols-0791.md#sym-790322)

<a id="sym-791125"></a>

## UsdToUnreal::ConvertString

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 60 · prototype

```
FString UsdToUnreal::ConvertString(const std::string & InString)
```

[Разбор связанной реализации](symbols-0791.md#sym-790328)

<a id="sym-791126"></a>

## UsdToUnreal::ConvertString

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 61 · prototype

```
FString UsdToUnreal::ConvertString(const char * InString)
```

[Разбор связанной реализации](symbols-0791.md#sym-790329)

<a id="sym-791127"></a>

## UsdToUnreal::ConvertPath

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 63 · prototype

```
FString UsdToUnreal::ConvertPath(const pxr::SdfPath & Path)
```

[Разбор связанной реализации](symbols-0791.md#sym-790330)

<a id="sym-791128"></a>

## UsdToUnreal::ConvertName

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 65 · prototype

```
FName UsdToUnreal::ConvertName(const char * InString)
```

[Разбор связанной реализации](symbols-0791.md#sym-790331)

<a id="sym-791129"></a>

## UsdToUnreal::ConvertName

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 66 · prototype

```
FName UsdToUnreal::ConvertName(const std::string & InString)
```

[Разбор связанной реализации](symbols-0791.md#sym-790332)

<a id="sym-791130"></a>

## UsdToUnreal::ConvertToken

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 68 · prototype

```
FString UsdToUnreal::ConvertToken(const pxr::TfToken & Token)
```

[Разбор связанной реализации](symbols-0791.md#sym-790333)

<a id="sym-791131"></a>

## UsdToUnreal::ConvertColor

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 71 · prototype

```
FLinearColor UsdToUnreal::ConvertColor(const pxr::GfVec3f & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790334)

Комментарий исходника

```
Assumes the input color is in linear space
```

<a id="sym-791132"></a>

## UsdToUnreal::ConvertColor

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 72 · prototype

```
FLinearColor UsdToUnreal::ConvertColor(const pxr::GfVec4f & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790335)

<a id="sym-791133"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 74 · prototype

```
FVector2D UsdToUnreal::ConvertVector(const pxr::GfVec2h & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790336)

<a id="sym-791134"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 75 · prototype

```
FVector2D UsdToUnreal::ConvertVector(const pxr::GfVec2f & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790337)

<a id="sym-791135"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 76 · prototype

```
FVector2D UsdToUnreal::ConvertVector(const pxr::GfVec2d & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790338)

<a id="sym-791136"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 77 · prototype

```
FIntPoint UsdToUnreal::ConvertVector(const pxr::GfVec2i & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790339)

<a id="sym-791137"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 79 · prototype

```
FVector UsdToUnreal::ConvertVector(const pxr::GfVec3h & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790340)

<a id="sym-791138"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 80 · prototype

```
FVector UsdToUnreal::ConvertVector(const pxr::GfVec3f & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790341)

<a id="sym-791139"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 81 · prototype

```
FVector UsdToUnreal::ConvertVector(const pxr::GfVec3d & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790342)

<a id="sym-791140"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 82 · prototype

```
FIntVector UsdToUnreal::ConvertVector(const pxr::GfVec3i & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790343)

<a id="sym-791141"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 83 · prototype

```
FVector UsdToUnreal::ConvertVector(const FUsdStageInfo & StageInfo,const pxr::GfVec3h & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790345)

<a id="sym-791142"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 84 · prototype

```
FVector UsdToUnreal::ConvertVector(const FUsdStageInfo & StageInfo,const pxr::GfVec3f & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790346)

<a id="sym-791143"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 85 · prototype

```
FVector UsdToUnreal::ConvertVector(const FUsdStageInfo & StageInfo,const pxr::GfVec3d & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790347)

<a id="sym-791144"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 87 · prototype

```
FVector4 UsdToUnreal::ConvertVector(const pxr::GfVec4h & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790348)

<a id="sym-791145"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 88 · prototype

```
FVector4 UsdToUnreal::ConvertVector(const pxr::GfVec4f & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790349)

<a id="sym-791146"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 89 · prototype

```
FVector4 UsdToUnreal::ConvertVector(const pxr::GfVec4d & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790350)

<a id="sym-791147"></a>

## UsdToUnreal::ConvertVector

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 90 · prototype

```
FIntVector4 UsdToUnreal::ConvertVector(const pxr::GfVec4i & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790351)

<a id="sym-791148"></a>

## UsdToUnreal::ConvertMatrix

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 92 · prototype

```
FMatrix2D UsdToUnreal::ConvertMatrix(const pxr::GfMatrix2d & Matrix)
```

[Разбор связанной реализации](symbols-0791.md#sym-790352)

<a id="sym-791149"></a>

## UsdToUnreal::ConvertMatrix

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 93 · prototype

```
FMatrix3D UsdToUnreal::ConvertMatrix(const pxr::GfMatrix3d & Matrix)
```

[Разбор связанной реализации](symbols-0791.md#sym-790353)

<a id="sym-791150"></a>

## UsdToUnreal::ConvertMatrix

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 94 · prototype

```
FMatrix UsdToUnreal::ConvertMatrix(const pxr::GfMatrix4d & Matrix)
```

[Разбор связанной реализации](symbols-0791.md#sym-790354)

<a id="sym-791151"></a>

## UsdToUnreal::ConvertMatrix

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 96 · prototype

```
FTransform UsdToUnreal::ConvertMatrix(const FUsdStageInfo & StageInfo,const pxr::GfMatrix4d & InMatrix)
```

[Разбор связанной реализации](symbols-0791.md#sym-790355)

<a id="sym-791152"></a>

## UsdToUnreal::ConvertQuat

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 98 · prototype

```
FQuat UsdToUnreal::ConvertQuat(const pxr::GfQuath & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790356)

<a id="sym-791153"></a>

## UsdToUnreal::ConvertQuat

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 99 · prototype

```
FQuat UsdToUnreal::ConvertQuat(const pxr::GfQuatf & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790357)

<a id="sym-791154"></a>

## UsdToUnreal::ConvertQuat

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 100 · prototype

```
FQuat UsdToUnreal::ConvertQuat(const pxr::GfQuatd & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790358)

<a id="sym-791155"></a>

## UsdToUnreal::ConvertDistance

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 103 · prototype

```
float UsdToUnreal::ConvertDistance(const FUsdStageInfo & StageInfo,float InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790359)

Комментарий исходника

```
Returns a distance in "UE units" (i.e. cm)
```

<a id="sym-791156"></a>

## UnrealToUsd::ConvertString

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 108 · prototype

```
TUsdStore<std::string> UnrealToUsd::ConvertString(const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0791.md#sym-790360)

<a id="sym-791157"></a>

## UnrealToUsd::ConvertPath

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 110 · prototype

```
TUsdStore<pxr::SdfPath> UnrealToUsd::ConvertPath(const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0791.md#sym-790361)

<a id="sym-791158"></a>

## UnrealToUsd::ConvertName

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 112 · prototype

```
TUsdStore<std::string> UnrealToUsd::ConvertName(const FName & InName)
```

[Разбор связанной реализации](symbols-0791.md#sym-790362)

<a id="sym-791159"></a>

## UnrealToUsd::ConvertToken

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 114 · prototype

```
TUsdStore<pxr::TfToken> UnrealToUsd::ConvertToken(const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0791.md#sym-790363)

<a id="sym-791160"></a>

## UnrealToUsd::ConvertColor

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 117 · prototype

```
pxr::GfVec4f UnrealToUsd::ConvertColor(const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790364)

Комментарий исходника

```
Assumes the input color is in linear space. Returns a color in linear space
```

<a id="sym-791161"></a>

## UnrealToUsd::ConvertColor

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 120 · prototype

```
pxr::GfVec4f UnrealToUsd::ConvertColor(const FColor & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790365)

Комментарий исходника

```
Assumes the input color is in sRGB space. Returns a color in linear space
```

<a id="sym-791162"></a>

## UnrealToUsd::ConvertVectorHalf

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 122 · prototype

```
pxr::GfVec2h UnrealToUsd::ConvertVectorHalf(const FVector2D & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790366)

<a id="sym-791163"></a>

## UnrealToUsd::ConvertVectorFloat

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 123 · prototype

```
pxr::GfVec2f UnrealToUsd::ConvertVectorFloat(const FVector2D & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790367)

<a id="sym-791164"></a>

## UnrealToUsd::ConvertVectorDouble

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 124 · prototype

```
pxr::GfVec2d UnrealToUsd::ConvertVectorDouble(const FVector2D & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790368)

<a id="sym-791165"></a>

## UnrealToUsd::ConvertVectorInt

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 125 · prototype

```
pxr::GfVec2i UnrealToUsd::ConvertVectorInt(const FIntPoint & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790369)

<a id="sym-791166"></a>

## UnrealToUsd::ConvertVectorHalf

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 127 · prototype

```
pxr::GfVec3h UnrealToUsd::ConvertVectorHalf(const FVector & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790370)

<a id="sym-791167"></a>

## UnrealToUsd::ConvertVectorFloat

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 128 · prototype

```
pxr::GfVec3f UnrealToUsd::ConvertVectorFloat(const FVector & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790371)

<a id="sym-791168"></a>

## UnrealToUsd::ConvertVectorDouble

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 129 · prototype

```
pxr::GfVec3d UnrealToUsd::ConvertVectorDouble(const FVector & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790372)

<a id="sym-791169"></a>

## UnrealToUsd::ConvertVectorInt

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 130 · prototype

```
pxr::GfVec3i UnrealToUsd::ConvertVectorInt(const FIntVector & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790373)

<a id="sym-791170"></a>

## UnrealToUsd::ConvertVectorHalf

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 131 · prototype

```
pxr::GfVec3h UnrealToUsd::ConvertVectorHalf(const FUsdStageInfo & StageInfo,const FVector & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790375)

<a id="sym-791171"></a>

## UnrealToUsd::ConvertVectorFloat

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 132 · prototype

```
pxr::GfVec3f UnrealToUsd::ConvertVectorFloat(const FUsdStageInfo & StageInfo,const FVector & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790376)

<a id="sym-791172"></a>

## UnrealToUsd::ConvertVectorDouble

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 133 · prototype

```
pxr::GfVec3d UnrealToUsd::ConvertVectorDouble(const FUsdStageInfo & StageInfo,const FVector & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790377)

<a id="sym-791173"></a>

## UnrealToUsd::ConvertVectorHalf

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 135 · prototype

```
pxr::GfVec4h UnrealToUsd::ConvertVectorHalf(const FVector4 & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790378)

<a id="sym-791174"></a>

## UnrealToUsd::ConvertVectorFloat

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 136 · prototype

```
pxr::GfVec4f UnrealToUsd::ConvertVectorFloat(const FVector4 & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790379)

<a id="sym-791175"></a>

## UnrealToUsd::ConvertVectorDouble

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 137 · prototype

```
pxr::GfVec4d UnrealToUsd::ConvertVectorDouble(const FVector4 & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790380)

<a id="sym-791176"></a>

## UnrealToUsd::ConvertVectorInt

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 138 · prototype

```
pxr::GfVec4i UnrealToUsd::ConvertVectorInt(const FIntVector4 & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790381)

<a id="sym-791177"></a>

## UnrealToUsd::ConvertMatrix

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 140 · prototype

```
pxr::GfMatrix2d UnrealToUsd::ConvertMatrix(const FMatrix2D & Matrix)
```

[Разбор связанной реализации](symbols-0791.md#sym-790382)

<a id="sym-791178"></a>

## UnrealToUsd::ConvertMatrix

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 141 · prototype

```
pxr::GfMatrix3d UnrealToUsd::ConvertMatrix(const FMatrix3D & Matrix)
```

[Разбор связанной реализации](symbols-0791.md#sym-790383)

<a id="sym-791179"></a>

## UnrealToUsd::ConvertMatrix

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 142 · prototype

```
pxr::GfMatrix4d UnrealToUsd::ConvertMatrix(const FMatrix & Matrix)
```

[Разбор связанной реализации](symbols-0791.md#sym-790384)

<a id="sym-791180"></a>

## UnrealToUsd::ConvertQuatHalf

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 144 · prototype

```
pxr::GfQuath UnrealToUsd::ConvertQuatHalf(const FQuat & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790385)

<a id="sym-791181"></a>

## UnrealToUsd::ConvertQuatFloat

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 145 · prototype

```
pxr::GfQuatf UnrealToUsd::ConvertQuatFloat(const FQuat & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790386)

<a id="sym-791182"></a>

## UnrealToUsd::ConvertQuatDouble

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 146 · prototype

```
pxr::GfQuatd UnrealToUsd::ConvertQuatDouble(const FQuat & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790387)

<a id="sym-791183"></a>

## UnrealToUsd::ConvertTransform

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 148 · prototype

```
pxr::GfMatrix4d UnrealToUsd::ConvertTransform(const FUsdStageInfo & StageInfo,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0791.md#sym-790388)

<a id="sym-791184"></a>

## UnrealToUsd::ConvertDistance

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 151 · prototype

```
float UnrealToUsd::ConvertDistance(const FUsdStageInfo & StageInfo,float InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790389)

Комментарий исходника

```
Returns a distance in USD units (depends on metersPerUnit)
```

<a id="sym-791185"></a>

## UnrealToUsd::ConvertBounds

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 153 · prototype

```
TUsdStore<pxr::VtArray<pxr::GfVec3f>> UnrealToUsd::ConvertBounds(const FUsdStageInfo & StageInfo,FBox Bounds)
```

[Разбор связанной реализации](symbols-0791.md#sym-790390)

<a id="sym-791186"></a>

## UsdUtils::DecomposeWithUniformReflection

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 163 · prototype

```
FTransform UsdUtils::DecomposeWithUniformReflection(const FMatrix & InMatrix)
```

[Разбор связанной реализации](symbols-0791.md#sym-790324)

Комментарий исходника

```
Decomposes the FMatrix into an FTransform.
Identical to FTransform::SetFromMatrix, except that if a reflection is detected all axes are flipped instead
of only the X axis, which keeps a uniform scaling.
```

<a id="sym-791187"></a>

## UsdUtils::ConvertTransformToUsdSpace

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 165 · prototype

```
FTransform UsdUtils::ConvertTransformToUsdSpace(const FUsdStageInfo & StageInfo,const FTransform & TransformInUESpace)
```

[Разбор связанной реализации](symbols-0791.md#sym-790325)

<a id="sym-791188"></a>

## UsdUtils::ConvertTransformToUESpace

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 166 · prototype

```
FTransform UsdUtils::ConvertTransformToUESpace(const FUsdStageInfo & StageInfo,const FTransform & TransformInUsdSpace)
```

[Разбор связанной реализации](symbols-0791.md#sym-790326)

<a id="sym-791189"></a>

## UsdUtils::GetUsdToUESpaceTransform

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 169 · prototype

```
FTransform UsdUtils::GetUsdToUESpaceTransform(const FUsdStageInfo & StageInfo)
```

[Разбор связанной реализации](symbols-0791.md#sym-790327)

Комментарий исходника

```
Produces a transform that can be applied to a point from USD space to convert it into UE space
```

<a id="sym-791190"></a>

## UsdUtils::ConvertAxes

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDTypesConversion.h, строка 171 · prototype

```
FTransform UsdUtils::ConvertAxes(const bool bZUp,const FTransform Transform)
```

[Разбор связанной реализации](symbols-0791.md#sym-790323)

<a id="sym-791191"></a>

## IUsdUtilitiesModule::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDUtilitiesModule.h, строка 20 · prototype

```
IUsdUtilitiesModule::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnReferenceHandlingDialog,const FText &,EReferencerTypeHandling &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnReferenceHandlingDialog,const FText &,EReferencerTypeHandling &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-791192"></a>

## operator <<

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 105 · prototype

```
FArchive & operator <<(FArchive & Ar,UsdUtils::FConvertedVtValue & Struct)
```

[Разбор связанной реализации](symbols-0791.md#sym-790435)

<a id="sym-791193"></a>

## operator <<

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 106 · prototype

```
FArchive & operator <<(FArchive & Ar,UsdUtils::FConvertedVtValueComponent & Component)
```

[Разбор связанной реализации](symbols-0791.md#sym-790436)

<a id="sym-791194"></a>

## UsdToUnreal::ConvertValue

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 110 · prototype

```
bool UsdToUnreal::ConvertValue(const UE::FVtValue & InValue,UsdUtils::FConvertedVtValue & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790415)

<a id="sym-791195"></a>

## UnrealToUsd::ConvertValue

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 115 · prototype

```
bool UnrealToUsd::ConvertValue(const UsdUtils::FConvertedVtValue & InValue,UE::FVtValue & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790431)

<a id="sym-791196"></a>

## UsdUtils::Stringify

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 125 · prototype

```
FString UsdUtils::Stringify(const UE::FVtValue & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790437)

Комментарий исходника

```
Mostly uses USD to stringify the underlying value of the provided pxr::VtValue, but will
use some custom implementation depending on the type. For string-like types in particular we will mostly
use our own implementations, as they preserve quotes and delimiters in a way that we can unstringify later.
```

<a id="sym-791197"></a>

## UsdUtils::Stringify

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 127 · prototype

```
FString UsdUtils::Stringify(const pxr::VtValue & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790445)

<a id="sym-791198"></a>

## UsdUtils::StringifyAsBool

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 140 · prototype

```
FString UsdUtils::StringifyAsBool(bool Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790446)

Комментарий исходника

```
Converts the UE type into a string that can be set as USD metadata with the corresponding USD data type.

We need these explicit functions here as well as the generic Stringify() because our Python/Blueprint libraries
need to do these operations, but they are on modules that can't manipulate the USD types directly, and we need
to be able to internally e.g. convert a TArray<FString> into a pxr::SdfListOp<pxr::TfToken> to stringify some of these.

We provide Python/Blueprint libraries that can do these stringify/unstringify functions in the first place because
otherwise a user that tried to manipulate metadata values from Python/Blueprint would be forced to either be
content with just strings and not actual types, or to try unstringifying these types on their own (and it would
not be trivial to unstringify an e.g. matrix3d[] on Blueprint)
```

<a id="sym-791199"></a>

## UsdUtils::StringifyAsUChar

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 141 · prototype

```
FString UsdUtils::StringifyAsUChar(uint8 Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790447)

<a id="sym-791200"></a>

## UsdUtils::StringifyAsInt

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 142 · prototype

```
FString UsdUtils::StringifyAsInt(int32 Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790448)

<a id="sym-791201"></a>

## UsdUtils::StringifyAsUInt

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 143 · prototype

```
FString UsdUtils::StringifyAsUInt(uint32 Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790449)

<a id="sym-791202"></a>

## UsdUtils::StringifyAsInt64

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 144 · prototype

```
FString UsdUtils::StringifyAsInt64(int64 Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790450)

<a id="sym-791203"></a>

## UsdUtils::StringifyAsUInt64

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 145 · prototype

```
FString UsdUtils::StringifyAsUInt64(uint64 Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790451)

<a id="sym-791204"></a>

## UsdUtils::StringifyAsHalf

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 146 · prototype

```
FString UsdUtils::StringifyAsHalf(float Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790452)

<a id="sym-791205"></a>

## UsdUtils::StringifyAsFloat

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 147 · prototype

```
FString UsdUtils::StringifyAsFloat(float Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790453)

<a id="sym-791206"></a>

## UsdUtils::StringifyAsDouble

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 148 · prototype

```
FString UsdUtils::StringifyAsDouble(double Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790454)

<a id="sym-791207"></a>

## UsdUtils::StringifyAsTimeCode

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 149 · prototype

```
FString UsdUtils::StringifyAsTimeCode(double Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790455)

<a id="sym-791208"></a>

## UsdUtils::StringifyAsString

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 150 · prototype

```
FString UsdUtils::StringifyAsString(const FString & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790456)

<a id="sym-791209"></a>

## UsdUtils::StringifyAsToken

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 151 · prototype

```
FString UsdUtils::StringifyAsToken(const FString & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790457)

<a id="sym-791210"></a>

## UsdUtils::StringifyAsAssetPath

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 152 · prototype

```
FString UsdUtils::StringifyAsAssetPath(const FString & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790458)

<a id="sym-791211"></a>

## UsdUtils::StringifyAsMatrix2d

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 153 · prototype

```
FString UsdUtils::StringifyAsMatrix2d(const FMatrix2D & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790459)

<a id="sym-791212"></a>

## UsdUtils::StringifyAsMatrix3d

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 154 · prototype

```
FString UsdUtils::StringifyAsMatrix3d(const FMatrix3D & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790460)

<a id="sym-791213"></a>

## UsdUtils::StringifyAsMatrix4d

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 155 · prototype

```
FString UsdUtils::StringifyAsMatrix4d(const FMatrix & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790461)

<a id="sym-791214"></a>

## UsdUtils::StringifyAsQuatd

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 156 · prototype

```
FString UsdUtils::StringifyAsQuatd(const FQuat & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790462)

<a id="sym-791215"></a>

## UsdUtils::StringifyAsQuatf

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 157 · prototype

```
FString UsdUtils::StringifyAsQuatf(const FQuat & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790463)

<a id="sym-791216"></a>

## UsdUtils::StringifyAsQuath

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 158 · prototype

```
FString UsdUtils::StringifyAsQuath(const FQuat & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790464)

<a id="sym-791217"></a>

## UsdUtils::StringifyAsDouble2

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 159 · prototype

```
FString UsdUtils::StringifyAsDouble2(const FVector2D & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790465)

<a id="sym-791218"></a>

## UsdUtils::StringifyAsFloat2

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 160 · prototype

```
FString UsdUtils::StringifyAsFloat2(const FVector2D & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790466)

<a id="sym-791219"></a>

## UsdUtils::StringifyAsHalf2

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 161 · prototype

```
FString UsdUtils::StringifyAsHalf2(const FVector2D & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790467)

<a id="sym-791220"></a>

## UsdUtils::StringifyAsInt2

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 162 · prototype

```
FString UsdUtils::StringifyAsInt2(const FIntPoint & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790468)

<a id="sym-791221"></a>

## UsdUtils::StringifyAsDouble3

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 163 · prototype

```
FString UsdUtils::StringifyAsDouble3(const FVector & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790469)

<a id="sym-791222"></a>

## UsdUtils::StringifyAsFloat3

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 164 · prototype

```
FString UsdUtils::StringifyAsFloat3(const FVector & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790470)

<a id="sym-791223"></a>

## UsdUtils::StringifyAsHalf3

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 165 · prototype

```
FString UsdUtils::StringifyAsHalf3(const FVector & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790471)

<a id="sym-791224"></a>

## UsdUtils::StringifyAsInt3

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 166 · prototype

```
FString UsdUtils::StringifyAsInt3(const FIntVector & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790472)

<a id="sym-791225"></a>

## UsdUtils::StringifyAsDouble4

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 167 · prototype

```
FString UsdUtils::StringifyAsDouble4(const FVector4 & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790473)

<a id="sym-791226"></a>

## UsdUtils::StringifyAsFloat4

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 168 · prototype

```
FString UsdUtils::StringifyAsFloat4(const FVector4 & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790474)

<a id="sym-791227"></a>

## UsdUtils::StringifyAsHalf4

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 169 · prototype

```
FString UsdUtils::StringifyAsHalf4(const FVector4 & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790475)

<a id="sym-791228"></a>

## UsdUtils::StringifyAsInt4

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 170 · prototype

```
FString UsdUtils::StringifyAsInt4(const FIntVector4 & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790476)

<a id="sym-791229"></a>

## UsdUtils::StringifyAsBoolArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 171 · prototype

```
FString UsdUtils::StringifyAsBoolArray(const TArray<bool> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790478)

<a id="sym-791230"></a>

## UsdUtils::StringifyAsUCharArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 172 · prototype

```
FString UsdUtils::StringifyAsUCharArray(const TArray<uint8> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790479)

<a id="sym-791231"></a>

## UsdUtils::StringifyAsIntArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 173 · prototype

```
FString UsdUtils::StringifyAsIntArray(const TArray<int32> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790480)

<a id="sym-791232"></a>

## UsdUtils::StringifyAsUIntArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 174 · prototype

```
FString UsdUtils::StringifyAsUIntArray(const TArray<uint32> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790481)

<a id="sym-791233"></a>

## UsdUtils::StringifyAsInt64Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 175 · prototype

```
FString UsdUtils::StringifyAsInt64Array(const TArray<int64> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790482)

<a id="sym-791234"></a>

## UsdUtils::StringifyAsUInt64Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 176 · prototype

```
FString UsdUtils::StringifyAsUInt64Array(const TArray<uint64> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790483)

<a id="sym-791235"></a>

## UsdUtils::StringifyAsHalfArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 177 · prototype

```
FString UsdUtils::StringifyAsHalfArray(const TArray<float> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790484)

<a id="sym-791236"></a>

## UsdUtils::StringifyAsFloatArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 178 · prototype

```
FString UsdUtils::StringifyAsFloatArray(const TArray<float> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790485)

<a id="sym-791237"></a>

## UsdUtils::StringifyAsDoubleArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 179 · prototype

```
FString UsdUtils::StringifyAsDoubleArray(const TArray<double> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790486)

<a id="sym-791238"></a>

## UsdUtils::StringifyAsTimeCodeArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 180 · prototype

```
FString UsdUtils::StringifyAsTimeCodeArray(const TArray<double> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790487)

<a id="sym-791239"></a>

## UsdUtils::StringifyAsStringArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 181 · prototype

```
FString UsdUtils::StringifyAsStringArray(const TArray<FString> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790488)

<a id="sym-791240"></a>

## UsdUtils::StringifyAsTokenArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 182 · prototype

```
FString UsdUtils::StringifyAsTokenArray(const TArray<FString> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790489)

<a id="sym-791241"></a>

## UsdUtils::StringifyAsAssetPathArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 183 · prototype

```
FString UsdUtils::StringifyAsAssetPathArray(const TArray<FString> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790490)

<a id="sym-791242"></a>

## UsdUtils::StringifyAsListOpTokens

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 184 · prototype

```
FString UsdUtils::StringifyAsListOpTokens(const TArray<FString> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790491)

<a id="sym-791243"></a>

## UsdUtils::StringifyAsMatrix2dArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 185 · prototype

```
FString UsdUtils::StringifyAsMatrix2dArray(const TArray<FMatrix2D> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790493)

<a id="sym-791244"></a>

## UsdUtils::StringifyAsMatrix3dArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 186 · prototype

```
FString UsdUtils::StringifyAsMatrix3dArray(const TArray<FMatrix3D> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790494)

<a id="sym-791245"></a>

## UsdUtils::StringifyAsMatrix4dArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 187 · prototype

```
FString UsdUtils::StringifyAsMatrix4dArray(const TArray<FMatrix> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790495)

<a id="sym-791246"></a>

## UsdUtils::StringifyAsQuatdArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 188 · prototype

```
FString UsdUtils::StringifyAsQuatdArray(const TArray<FQuat> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790496)

<a id="sym-791247"></a>

## UsdUtils::StringifyAsQuatfArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 189 · prototype

```
FString UsdUtils::StringifyAsQuatfArray(const TArray<FQuat> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790497)

<a id="sym-791248"></a>

## UsdUtils::StringifyAsQuathArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 190 · prototype

```
FString UsdUtils::StringifyAsQuathArray(const TArray<FQuat> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790498)

<a id="sym-791249"></a>

## UsdUtils::StringifyAsDouble2Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 191 · prototype

```
FString UsdUtils::StringifyAsDouble2Array(const TArray<FVector2D> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790499)

<a id="sym-791250"></a>

## UsdUtils::StringifyAsFloat2Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 192 · prototype

```
FString UsdUtils::StringifyAsFloat2Array(const TArray<FVector2D> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790500)

<a id="sym-791251"></a>

## UsdUtils::StringifyAsHalf2Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 193 · prototype

```
FString UsdUtils::StringifyAsHalf2Array(const TArray<FVector2D> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790501)

<a id="sym-791252"></a>

## UsdUtils::StringifyAsInt2Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 194 · prototype

```
FString UsdUtils::StringifyAsInt2Array(const TArray<FIntPoint> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790502)

<a id="sym-791253"></a>

## UsdUtils::StringifyAsDouble3Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 195 · prototype

```
FString UsdUtils::StringifyAsDouble3Array(const TArray<FVector> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790503)

<a id="sym-791254"></a>

## UsdUtils::StringifyAsFloat3Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 196 · prototype

```
FString UsdUtils::StringifyAsFloat3Array(const TArray<FVector> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790504)

<a id="sym-791255"></a>

## UsdUtils::StringifyAsHalf3Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 197 · prototype

```
FString UsdUtils::StringifyAsHalf3Array(const TArray<FVector> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790505)

<a id="sym-791256"></a>

## UsdUtils::StringifyAsInt3Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 198 · prototype

```
FString UsdUtils::StringifyAsInt3Array(const TArray<FIntVector> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790506)

<a id="sym-791257"></a>

## UsdUtils::StringifyAsDouble4Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 199 · prototype

```
FString UsdUtils::StringifyAsDouble4Array(const TArray<FVector4> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790507)

<a id="sym-791258"></a>

## UsdUtils::StringifyAsFloat4Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 200 · prototype

```
FString UsdUtils::StringifyAsFloat4Array(const TArray<FVector4> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790508)

<a id="sym-791259"></a>

## UsdUtils::StringifyAsHalf4Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 201 · prototype

```
FString UsdUtils::StringifyAsHalf4Array(const TArray<FVector4> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790509)

<a id="sym-791260"></a>

## UsdUtils::StringifyAsInt4Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 202 · prototype

```
FString UsdUtils::StringifyAsInt4Array(const TArray<FIntVector4> & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790510)

<a id="sym-791261"></a>

## UsdUtils::Unstringify

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 210 · prototype

```
bool UsdUtils::Unstringify(const FString & String,const FString & TypeName,pxr::VtValue & Output)
```

[Разбор связанной реализации](symbols-0791.md#sym-790527)

Комментарий исходника

```
Unstringifies the data in String according to what TypeName it is.
The unstringified USD value is placed into a VtValue for type erasure.
Example: String is "(1, 0.5, 0.3)" and TypeName "float3" means Output will contain a pxr::GfVec3f(1, 0.5, 0.3) value
```

<a id="sym-791262"></a>

## UsdUtils::UnstringifyAsBool

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 214 · prototype

```
bool UsdUtils::UnstringifyAsBool(const FString & String,bool & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790528)

Комментарий исходника

```
c.f. comment above StringifyAsBool
```

<a id="sym-791263"></a>

## UsdUtils::UnstringifyAsUChar

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 215 · prototype

```
bool UsdUtils::UnstringifyAsUChar(const FString & String,uint8 & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790529)

<a id="sym-791264"></a>

## UsdUtils::UnstringifyAsInt

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 216 · prototype

```
bool UsdUtils::UnstringifyAsInt(const FString & String,int32 & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790530)

<a id="sym-791265"></a>

## UsdUtils::UnstringifyAsUInt

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 217 · prototype

```
bool UsdUtils::UnstringifyAsUInt(const FString & String,uint32 & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790531)

<a id="sym-791266"></a>

## UsdUtils::UnstringifyAsInt64

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 218 · prototype

```
bool UsdUtils::UnstringifyAsInt64(const FString & String,int64 & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790532)

<a id="sym-791267"></a>

## UsdUtils::UnstringifyAsUInt64

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 219 · prototype

```
bool UsdUtils::UnstringifyAsUInt64(const FString & String,uint64 & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790533)

<a id="sym-791268"></a>

## UsdUtils::UnstringifyAsHalf

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 220 · prototype

```
bool UsdUtils::UnstringifyAsHalf(const FString & String,float & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790534)

<a id="sym-791269"></a>

## UsdUtils::UnstringifyAsFloat

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 221 · prototype

```
bool UsdUtils::UnstringifyAsFloat(const FString & String,float & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790535)

<a id="sym-791270"></a>

## UsdUtils::UnstringifyAsDouble

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 222 · prototype

```
bool UsdUtils::UnstringifyAsDouble(const FString & String,double & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790536)

<a id="sym-791271"></a>

## UsdUtils::UnstringifyAsTimeCode

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 223 · prototype

```
bool UsdUtils::UnstringifyAsTimeCode(const FString & String,double & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790537)

<a id="sym-791272"></a>

## UsdUtils::UnstringifyAsString

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 224 · prototype

```
bool UsdUtils::UnstringifyAsString(const FString & String,FString & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790538)

<a id="sym-791273"></a>

## UsdUtils::UnstringifyAsToken

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 225 · prototype

```
bool UsdUtils::UnstringifyAsToken(const FString & String,FString & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790539)

<a id="sym-791274"></a>

## UsdUtils::UnstringifyAsAssetPath

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 226 · prototype

```
bool UsdUtils::UnstringifyAsAssetPath(const FString & String,FString & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790540)

<a id="sym-791275"></a>

## UsdUtils::UnstringifyAsMatrix2d

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 227 · prototype

```
bool UsdUtils::UnstringifyAsMatrix2d(const FString & String,FMatrix2D & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790541)

<a id="sym-791276"></a>

## UsdUtils::UnstringifyAsMatrix3d

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 228 · prototype

```
bool UsdUtils::UnstringifyAsMatrix3d(const FString & String,FMatrix3D & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790542)

<a id="sym-791277"></a>

## UsdUtils::UnstringifyAsMatrix4d

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 229 · prototype

```
bool UsdUtils::UnstringifyAsMatrix4d(const FString & String,FMatrix & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790543)

<a id="sym-791278"></a>

## UsdUtils::UnstringifyAsQuatd

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 230 · prototype

```
bool UsdUtils::UnstringifyAsQuatd(const FString & String,FQuat & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790544)

<a id="sym-791279"></a>

## UsdUtils::UnstringifyAsQuatf

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 231 · prototype

```
bool UsdUtils::UnstringifyAsQuatf(const FString & String,FQuat & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790545)

<a id="sym-791280"></a>

## UsdUtils::UnstringifyAsQuath

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 232 · prototype

```
bool UsdUtils::UnstringifyAsQuath(const FString & String,FQuat & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790546)

<a id="sym-791281"></a>

## UsdUtils::UnstringifyAsDouble2

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 233 · prototype

```
bool UsdUtils::UnstringifyAsDouble2(const FString & String,FVector2D & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790547)

<a id="sym-791282"></a>

## UsdUtils::UnstringifyAsFloat2

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 234 · prototype

```
bool UsdUtils::UnstringifyAsFloat2(const FString & String,FVector2D & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790548)

<a id="sym-791283"></a>

## UsdUtils::UnstringifyAsHalf2

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 235 · prototype

```
bool UsdUtils::UnstringifyAsHalf2(const FString & String,FVector2D & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790549)

<a id="sym-791284"></a>

## UsdUtils::UnstringifyAsInt2

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 236 · prototype

```
bool UsdUtils::UnstringifyAsInt2(const FString & String,FIntPoint & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790550)

<a id="sym-791285"></a>

## UsdUtils::UnstringifyAsDouble3

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 237 · prototype

```
bool UsdUtils::UnstringifyAsDouble3(const FString & String,FVector & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790551)

<a id="sym-791286"></a>

## UsdUtils::UnstringifyAsFloat3

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 238 · prototype

```
bool UsdUtils::UnstringifyAsFloat3(const FString & String,FVector & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790552)

<a id="sym-791287"></a>

## UsdUtils::UnstringifyAsHalf3

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 239 · prototype

```
bool UsdUtils::UnstringifyAsHalf3(const FString & String,FVector & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790553)

<a id="sym-791288"></a>

## UsdUtils::UnstringifyAsInt3

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 240 · prototype

```
bool UsdUtils::UnstringifyAsInt3(const FString & String,FIntVector & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790554)

<a id="sym-791289"></a>

## UsdUtils::UnstringifyAsDouble4

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 241 · prototype

```
bool UsdUtils::UnstringifyAsDouble4(const FString & String,FVector4 & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790555)

<a id="sym-791290"></a>

## UsdUtils::UnstringifyAsFloat4

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 242 · prototype

```
bool UsdUtils::UnstringifyAsFloat4(const FString & String,FVector4 & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790556)

<a id="sym-791291"></a>

## UsdUtils::UnstringifyAsHalf4

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 243 · prototype

```
bool UsdUtils::UnstringifyAsHalf4(const FString & String,FVector4 & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790557)

<a id="sym-791292"></a>

## UsdUtils::UnstringifyAsInt4

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 244 · prototype

```
bool UsdUtils::UnstringifyAsInt4(const FString & String,FIntVector4 & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790558)

<a id="sym-791293"></a>

## UsdUtils::UnstringifyAsBoolArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 245 · prototype

```
bool UsdUtils::UnstringifyAsBoolArray(const FString & String,TArray<bool> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790560)

<a id="sym-791294"></a>

## UsdUtils::UnstringifyAsUCharArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 246 · prototype

```
bool UsdUtils::UnstringifyAsUCharArray(const FString & String,TArray<uint8> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790561)

<a id="sym-791295"></a>

## UsdUtils::UnstringifyAsIntArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 247 · prototype

```
bool UsdUtils::UnstringifyAsIntArray(const FString & String,TArray<int32> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790562)

<a id="sym-791296"></a>

## UsdUtils::UnstringifyAsUIntArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 248 · prototype

```
bool UsdUtils::UnstringifyAsUIntArray(const FString & String,TArray<uint32> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790563)

<a id="sym-791297"></a>

## UsdUtils::UnstringifyAsInt64Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 249 · prototype

```
bool UsdUtils::UnstringifyAsInt64Array(const FString & String,TArray<int64> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790564)

<a id="sym-791298"></a>

## UsdUtils::UnstringifyAsUInt64Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 250 · prototype

```
bool UsdUtils::UnstringifyAsUInt64Array(const FString & String,TArray<uint64> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790565)

<a id="sym-791299"></a>

## UsdUtils::UnstringifyAsHalfArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 251 · prototype

```
bool UsdUtils::UnstringifyAsHalfArray(const FString & String,TArray<float> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790566)

<a id="sym-791300"></a>

## UsdUtils::UnstringifyAsFloatArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 252 · prototype

```
bool UsdUtils::UnstringifyAsFloatArray(const FString & String,TArray<float> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790567)

<a id="sym-791301"></a>

## UsdUtils::UnstringifyAsDoubleArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 253 · prototype

```
bool UsdUtils::UnstringifyAsDoubleArray(const FString & String,TArray<double> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790568)

<a id="sym-791302"></a>

## UsdUtils::UnstringifyAsTimeCodeArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 254 · prototype

```
bool UsdUtils::UnstringifyAsTimeCodeArray(const FString & String,TArray<double> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790569)

<a id="sym-791303"></a>

## UsdUtils::UnstringifyAsStringArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 255 · prototype

```
bool UsdUtils::UnstringifyAsStringArray(const FString & String,TArray<FString> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790570)

<a id="sym-791304"></a>

## UsdUtils::UnstringifyAsTokenArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 256 · prototype

```
bool UsdUtils::UnstringifyAsTokenArray(const FString & String,TArray<FString> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790571)

<a id="sym-791305"></a>

## UsdUtils::UnstringifyAsAssetPathArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 257 · prototype

```
bool UsdUtils::UnstringifyAsAssetPathArray(const FString & String,TArray<FString> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790572)

<a id="sym-791306"></a>

## UsdUtils::UnstringifyAsListOpTokens

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 258 · prototype

```
bool UsdUtils::UnstringifyAsListOpTokens(const FString & String,TArray<FString> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790573)

<a id="sym-791307"></a>

## UsdUtils::UnstringifyAsMatrix2dArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 259 · prototype

```
bool UsdUtils::UnstringifyAsMatrix2dArray(const FString & String,TArray<FMatrix2D> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790574)

<a id="sym-791308"></a>

## UsdUtils::UnstringifyAsMatrix3dArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 260 · prototype

```
bool UsdUtils::UnstringifyAsMatrix3dArray(const FString & String,TArray<FMatrix3D> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790575)

<a id="sym-791309"></a>

## UsdUtils::UnstringifyAsMatrix4dArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 261 · prototype

```
bool UsdUtils::UnstringifyAsMatrix4dArray(const FString & String,TArray<FMatrix> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790576)

<a id="sym-791310"></a>

## UsdUtils::UnstringifyAsQuatdArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 262 · prototype

```
bool UsdUtils::UnstringifyAsQuatdArray(const FString & String,TArray<FQuat> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790577)

<a id="sym-791311"></a>

## UsdUtils::UnstringifyAsQuatfArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 263 · prototype

```
bool UsdUtils::UnstringifyAsQuatfArray(const FString & String,TArray<FQuat> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790578)

<a id="sym-791312"></a>

## UsdUtils::UnstringifyAsQuathArray

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 264 · prototype

```
bool UsdUtils::UnstringifyAsQuathArray(const FString & String,TArray<FQuat> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790579)

<a id="sym-791313"></a>

## UsdUtils::UnstringifyAsDouble2Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 265 · prototype

```
bool UsdUtils::UnstringifyAsDouble2Array(const FString & String,TArray<FVector2D> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790581)

<a id="sym-791314"></a>

## UsdUtils::UnstringifyAsFloat2Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 266 · prototype

```
bool UsdUtils::UnstringifyAsFloat2Array(const FString & String,TArray<FVector2D> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790582)

<a id="sym-791315"></a>

## UsdUtils::UnstringifyAsHalf2Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 267 · prototype

```
bool UsdUtils::UnstringifyAsHalf2Array(const FString & String,TArray<FVector2D> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790583)

<a id="sym-791316"></a>

## UsdUtils::UnstringifyAsInt2Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 268 · prototype

```
bool UsdUtils::UnstringifyAsInt2Array(const FString & String,TArray<FIntPoint> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790584)

<a id="sym-791317"></a>

## UsdUtils::UnstringifyAsDouble3Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 269 · prototype

```
bool UsdUtils::UnstringifyAsDouble3Array(const FString & String,TArray<FVector> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790585)

<a id="sym-791318"></a>

## UsdUtils::UnstringifyAsFloat3Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 270 · prototype

```
bool UsdUtils::UnstringifyAsFloat3Array(const FString & String,TArray<FVector> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790586)

<a id="sym-791319"></a>

## UsdUtils::UnstringifyAsHalf3Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 271 · prototype

```
bool UsdUtils::UnstringifyAsHalf3Array(const FString & String,TArray<FVector> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790587)

<a id="sym-791320"></a>

## UsdUtils::UnstringifyAsInt3Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 272 · prototype

```
bool UsdUtils::UnstringifyAsInt3Array(const FString & String,TArray<FIntVector> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790588)

<a id="sym-791321"></a>

## UsdUtils::UnstringifyAsDouble4Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 273 · prototype

```
bool UsdUtils::UnstringifyAsDouble4Array(const FString & String,TArray<FVector4> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790589)

<a id="sym-791322"></a>

## UsdUtils::UnstringifyAsFloat4Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 274 · prototype

```
bool UsdUtils::UnstringifyAsFloat4Array(const FString & String,TArray<FVector4> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790590)

<a id="sym-791323"></a>

## UsdUtils::UnstringifyAsHalf4Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 275 · prototype

```
bool UsdUtils::UnstringifyAsHalf4Array(const FString & String,TArray<FVector4> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790591)

<a id="sym-791324"></a>

## UsdUtils::UnstringifyAsInt4Array

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 276 · prototype

```
bool UsdUtils::UnstringifyAsInt4Array(const FString & String,TArray<FIntVector4> & OutValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790592)

<a id="sym-791325"></a>

## UsdUtils::GetUnderlyingValue

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 284 · prototype

```
TOptional<T> UsdUtils::GetUnderlyingValue(const UE::FVtValue & InValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790593)

Комментарий исходника

```
Uses USD to quickly fetch the underlying value of the wrapped pxr::VtValue for fundamental data types.
For complex vector/array types ConvertValue must be used instead.
Template implementation must be hidden on cpp as we can't expose USD implementation on the header files.
```

<a id="sym-791326"></a>

## UsdUtils::SetUnderlyingValue

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 294 · prototype

```
bool UsdUtils::SetUnderlyingValue(UE::FVtValue & InValue,const T & UnderlyingValue)
```

[Разбор связанной реализации](symbols-0791.md#sym-790657)

Комментарий исходника

```
Uses USD to quickly set the underlying value of the wrapped pxr::VtValue for fundamental data types.
This will not allow changing the underlying type of InValue, i.e. you can only set a float if InValue
already contains a float or if its otherwise empty.
For complex vector/array types ConvertValue must be used instead.
Template implementation must be hidden on cpp as we can't expose USD implementation on the header files.
```

<a id="sym-791327"></a>

## UsdUtils::GetImpliedTypeName

Plugins/Runtime/USDCore/Source/USDUtilities/Public/USDValueConversion.h, строка 303 · prototype

```
FString UsdUtils::GetImpliedTypeName(const UE::FVtValue & Value)
```

[Разбор связанной реализации](symbols-0791.md#sym-790658)

Комментарий исходника

```
Returns the name of the SdfValueTypeName object for the type of Value

Note that this is the "Value type token" (e.g. will be something like 'matrix4d' or 'double2', and not 'GfMatrix4d' or 'GfVec2d')
Note that this may not be the correct SdfValueTypeName for the *attribute*, it's just the implied type of the value (e.g. for an
attribute with SdfValueTypeName 'normal3d', it's VtValues would have underlying type 'GfVec3d', and so this function would return 'double3')
```

<a id="sym-791328"></a>

## UE::USDListener::Private::LogChangeListEntry

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 34 · function

```
void UE::USDListener::Private::LogChangeListEntry(const pxr::SdfChangeList::Entry & Entry,int IndentLevel)
```

AST · строки 34–130

```
36 Объявляет — FScopedUsdAllocs Allocs;
38 Объявляет — FString Indent;
39 Цикл — for (int Index = 0; Index < IndentLevel; ++Index)
41   Обновляет Indent операцией += с TEXT("\t")
44 Вызывает UE_LOGF(LogUsd, Log, "%lsChangeListEntry:", *Indent)
46 Вызывает UE_LOGF(LogUsd, Log, "%ls\tInfoChanges:", *Indent)
47 Перебор — for (const std::pair<pxr::TfToken, std::pair<pxr::VtValue, pxr::VtValue>>& AttributeChange : Entry.infoChanged)
49   Объявляет — const FString FieldToken = UTF8_TO_TCHAR(AttributeChange.first.GetString().c_str());
51   Объявляет — const pxr::VtValue& OldValue = AttributeChange.second.first;
52   Объявляет — const pxr::VtValue& NewValue = AttributeChange.second.second;
53   Объявляет — std::string OldValueString = pxr::TfStringify(OldValue);
54   Объявляет — std::string NewValueString = pxr::TfStringify(NewValue);
56   Вызывает UE_LOGF( LogUsd, Log, "%ls\t\t'%ls': From '%ls' to '%ls'", *Indent, *FieldToken, UTF8_TO_TCHAR(OldValueString.c_str()), UTF8_TO_TCHAR(NewValueString.c_str()) )
67 Вызывает UE_LOGF(LogUsd, Log, "%ls\tSubLayerChanges:", *Indent)
68 Операция — static_assert(static_cast<int>(pxr::SdfChangeList::SubLayerChangeType::SubLayerAdded) == 0, "Enum values changed!");
69 Операция — static_assert(static_cast<int>(pxr::SdfChangeList::SubLayerChangeType::SubLayerRemoved) == 1, "Enum values changed!");
70 Операция — static_assert(static_cast<int>(pxr::SdfChangeList::SubLayerChangeType::SubLayerOffset) == 2, "Enum values changed!");
71 Объявляет — const TCHAR* SubLayerChangeTypeStr[] = { TEXT("SubLayerAdded"), TEXT("SubLayerRemoved"), TEXT("SubLayerOffset"), };
76 Перебор — for (const std::pair<std::string, pxr::SdfChangeList::SubLayerChangeType>& SubLayerChange : Entry.subLayerChanges)
78   Вызывает UE_LOGF( LogUsd, Log, "%ls\t\t'%ls': change type '%ls'", *Indent, UTF8_TO_TCHAR(SubLayerChange.first.c_str()), SubLayerChangeTypeStr[static_cast<int>(SubLayerChange.second)] )
88 Вызывает UE_LOGF(LogUsd, Log, "%ls\tOldPath: '%ls'", *Indent, UTF8_TO_TCHAR(Entry.oldPath.GetString().c_str()))
90 Вызывает UE_LOGF(LogUsd, Log, "%ls\tOldIdentifier: '%ls'", *Indent, UTF8_TO_TCHAR(Entry.oldIdentifier.c_str()))
92 Вызывает UE_LOGF(LogUsd, Log, "%ls\tFlags:", *Indent)
93 Объявляет — TArray<FString> FlagsToLog;
94 Операция — #define TRY_LOG_FLAG(FlagName) \ if (Entry.flags.##FlagName) \ { \ FlagsToLog.Add(TEXT(#FlagName)); \ }
100 Вызывает TRY_LOG_FLAG(didChangeIdentifier)
101 Вызывает TRY_LOG_FLAG(didChangeResolvedPath)
102 Вызывает TRY_LOG_FLAG(didReplaceContent)
103 Вызывает TRY_LOG_FLAG(didReloadContent)
104 Вызывает TRY_LOG_FLAG(didReorderChildren)
105 Вызывает TRY_LOG_FLAG(didReorderProperties)
106 Вызывает TRY_LOG_FLAG(didRename)
107 Вызывает TRY_LOG_FLAG(didChangePrimVariantSets)
108 Вызывает TRY_LOG_FLAG(didChangePrimInheritPaths)
109 Вызывает TRY_LOG_FLAG(didChangePrimSpecializes)
110 Вызывает TRY_LOG_FLAG(didChangePrimReferences)
111 Вызывает TRY_LOG_FLAG(didChangeAttributeTimeSamples)
112 Вызывает TRY_LOG_FLAG(didChangeAttributeConnection)
113 Вызывает TRY_LOG_FLAG(didChangeRelationshipTargets)
114 Вызывает TRY_LOG_FLAG(didAddTarget)
115 Вызывает TRY_LOG_FLAG(didRemoveTarget)
116 Вызывает TRY_LOG_FLAG(didAddInertPrim)
117 Вызывает TRY_LOG_FLAG(didAddNonInertPrim)
118 Вызывает TRY_LOG_FLAG(didRemoveInertPrim)
119 Вызывает TRY_LOG_FLAG(didRemoveNonInertPrim)
120 Вызывает TRY_LOG_FLAG(didAddPropertyWithOnlyRequiredFields)
121 Вызывает TRY_LOG_FLAG(didAddProperty)
122 Вызывает TRY_LOG_FLAG(didRemovePropertyWithOnlyRequiredFields)
123 Вызывает TRY_LOG_FLAG(didRemoveProperty)
125 Операция — #undef TRY_LOG_FLAG
126 Перебор — for (const FString& Flag : FlagsToLog)
128   Вызывает UE_LOGF(LogUsd, Log, "%ls\t\t'%ls'", *Indent, *Flag)
```

<a id="sym-791329"></a>

## UE::USDListener::Private::LogConvertedChangeListEntry

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 132 · function

```
void UE::USDListener::Private::LogConvertedChangeListEntry(const UsdUtils::FSdfChangeListEntry & Entry,int32 IndentLevel)
```

AST · строки 132–220

```
134 Объявляет — FString Indent;
135 Цикл — for (int Index = 0; Index < IndentLevel; ++Index)
137   Обновляет Indent операцией += с TEXT("\t")
140 Вызывает UE_LOGF(LogUsd, Log, "%lsConverted ChangeListEntry:", *Indent)
142 Вызывает UE_LOGF(LogUsd, Log, "%ls\tAttribute changes:", *Indent)
143 Перебор — for (const UsdUtils::FAttributeChange& AttributeChange : Entry.FieldChanges)
145   Вызывает UE_LOGF( LogUsd, Log, "%ls\t\tfield '%ls' typename '%ls': From '%ls' to '%ls'", *Indent, *AttributeChange.Field, AttributeChange.OldValue.IsEmpty() ? *AttributeChange.NewValue.GetTypeName() : *AttributeChange.OldValue.GetTypeName(), UTF8_TO_TCHAR(pxr::TfStringify(AttributeChange.OldValue.GetUsdValue()).c_str()), UTF8_TO_TCHAR(pxr::TfStringify(AttributeChange.NewValue.GetUsdValue()).c_str()) )
157 Вызывает UE_LOGF(LogUsd, Log, "%ls\tSubLayerChanges:", *Indent)
158 Операция — static_assert(static_cast<int>(UsdUtils::ESubLayerChangeType::SubLayerAdded) == 0, "Enum values changed!");
159 Операция — static_assert(static_cast<int>(UsdUtils::ESubLayerChangeType::SubLayerRemoved) == 1, "Enum values changed!");
160 Операция — static_assert(static_cast<int>(UsdUtils::ESubLayerChangeType::SubLayerOffset) == 2, "Enum values changed!");
161 Объявляет — const TCHAR* SubLayerChangeTypeStr[] = { TEXT("SubLayerAdded"), TEXT("SubLayerRemoved"), TEXT("SubLayerOffset"), };
166 Перебор — for (const TPair<FString, UsdUtils::ESubLayerChangeType>& SubLayerChange : Entry.SubLayerChanges)
168   Вызывает UE_LOGF( LogUsd, Log, "%ls\t\t'%ls': change type '%ls'", *Indent, *SubLayerChange.Key, SubLayerChangeTypeStr[static_cast<int>(SubLayerChange.Value)] )
178 Вызывает UE_LOGF(LogUsd, Log, "%ls\tOldPath: '%ls'", *Indent, *Entry.OldPath)
180 Вызывает UE_LOGF(LogUsd, Log, "%ls\tOldIdentifier: '%ls'", *Indent, *Entry.OldIdentifier)
182 Вызывает UE_LOGF(LogUsd, Log, "%ls\tFlags:", *Indent)
183 Объявляет — TArray<FString> FlagsToLog;
184 Операция — #define TRY_LOG_FLAG(FlagName) \ if (Entry.Flags.##FlagName) \ { \ FlagsToLog.Add(TEXT(#FlagName)); \ }
190 Вызывает TRY_LOG_FLAG(bDidChangeIdentifier)
191 Вызывает TRY_LOG_FLAG(bDidChangeResolvedPath)
192 Вызывает TRY_LOG_FLAG(bDidReplaceContent)
193 Вызывает TRY_LOG_FLAG(bDidReloadContent)
194 Вызывает TRY_LOG_FLAG(bDidReorderChildren)
195 Вызывает TRY_LOG_FLAG(bDidReorderProperties)
196 Вызывает TRY_LOG_FLAG(bDidRename)
197 Вызывает TRY_LOG_FLAG(bDidChangePrimVariantSets)
198 Вызывает TRY_LOG_FLAG(bDidChangePrimInheritPaths)
199 Вызывает TRY_LOG_FLAG(bDidChangePrimSpecializes)
200 Вызывает TRY_LOG_FLAG(bDidChangePrimReferences)
201 Вызывает TRY_LOG_FLAG(bDidChangeAttributeTimeSamples)
202 Вызывает TRY_LOG_FLAG(bDidChangeAttributeConnection)
203 Вызывает TRY_LOG_FLAG(bDidChangeRelationshipTargets)
204 Вызывает TRY_LOG_FLAG(bDidAddTarget)
205 Вызывает TRY_LOG_FLAG(bDidRemoveTarget)
206 Вызывает TRY_LOG_FLAG(bDidAddInertPrim)
207 Вызывает TRY_LOG_FLAG(bDidAddNonInertPrim)
208 Вызывает TRY_LOG_FLAG(bDidRemoveInertPrim)
209 Вызывает TRY_LOG_FLAG(bDidRemoveNonInertPrim)
210 Вызывает TRY_LOG_FLAG(bDidAddPropertyWithOnlyRequiredFields)
211 Вызывает TRY_LOG_FLAG(bDidAddProperty)
212 Вызывает TRY_LOG_FLAG(bDidRemovePropertyWithOnlyRequiredFields)
213 Вызывает TRY_LOG_FLAG(bDidRemoveProperty)
215 Операция — #undef TRY_LOG_FLAG
216 Перебор — for (const FString& Flag : FlagsToLog)
218   Вызывает UE_LOGF(LogUsd, Log, "%ls\t\t'%ls'", *Indent, *Flag)
```

<a id="sym-791330"></a>

## UE::USDListener::Private::LogObjectsChangedPathRange

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 222 · function

```
void UE::USDListener::Private::LogObjectsChangedPathRange(const pxr::UsdNotice::ObjectsChanged::PathRange & PathRange)
```

AST · строки 222–245

```
224 Объявляет — FScopedUsdAllocs Allocs;
226 Цикл — for (pxr::UsdNotice::ObjectsChanged::PathRange::const_iterator It = PathRange.begin(); It != PathRange.end(); ++It)
228   Объявляет — const FString FullFieldPath = UTF8_TO_TCHAR(It->GetAsString().c_str());
229   Вызывает UE_LOGF(LogUsd, Log, "\t\tObject '%ls'", *FullFieldPath)
231   Объявляет — const std::vector<const pxr::SdfChangeList::Entry*>& Changes = It.base()->second;
232   Перебор — for (const pxr::SdfChangeList::Entry* Entry : Changes)
234     Если (Entry)
236       Объявляет — const int32 IndentLevel = 3;
237       Вызывает LogChangeListEntry(*Entry, IndentLevel)
239     Иначе
241       Вызывает UE_LOGF(LogUsd, Log, "\t\t\tNullptr change")
```

<a id="sym-791331"></a>

## UE::USDListener::Private::LogConvertedChangesByPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 247 · function

```
void UE::USDListener::Private::LogConvertedChangesByPath(const UsdUtils::FObjectChangesByPath & Changes)
```

AST · строки 247–259

```
249 Перебор — for (const TPair<FString, TArray<UsdUtils::FSdfChangeListEntry>>& Pair : Changes)
251   Вызывает UE_LOGF(LogUsd, Log, "\t\tObject '%ls'", *Pair.Key)
253   Перебор — for (const UsdUtils::FSdfChangeListEntry& ChangeListEntry : Pair.Value)
255     Объявляет — const int32 IndentLevel = 3;
256     Вызывает LogConvertedChangeListEntry(ChangeListEntry, IndentLevel)
```

<a id="sym-791332"></a>

## UE::USDListener::Private::LogNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 261 · function

```
void UE::USDListener::Private::LogNotice(const pxr::UsdNotice::ObjectsChanged & Notice,const pxr::UsdStageWeakPtr & Sender,int32 BlockCounter)
```

AST · строки 261–281

```
263 Объявляет — FScopedUsdAllocs Allocs;
265 Вызывает UE_LOGF( LogUsd, Warning, "pxr::UsdNotice::ObjectsChanged from sender '%ls' (blocked? %d):", Sender ? UTF8_TO_TCHAR(Sender->GetRootLayer()->GetIdentifier().c_str()) : TEXT(""), BlockCounter > 0 )
273 Вызывает UE_LOGF(LogUsd, Log, "\tInfoChanges:")
274 Вызывает LogObjectsChangedPathRange(Notice.GetChangedInfoOnlyPaths())
276 Вызывает UE_LOGF(LogUsd, Log, "\tResyncChanges:")
277 Вызывает LogObjectsChangedPathRange(Notice.GetResyncedPaths())
279 Вызывает UE_LOGF(LogUsd, Log, "\tResolvedAssetPaths:")
280 Вызывает LogObjectsChangedPathRange(Notice.GetResolvedAssetPathsResyncedPaths())
```

<a id="sym-791333"></a>

## UE::USDListener::Private::LogNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 283 · function

```
void UE::USDListener::Private::LogNotice(const UsdUtils::FObjectChangesByPath & ConvertedInfoChanges,const UsdUtils::FObjectChangesByPath & ConvertedResyncChanges)
```

AST · строки 283–291

```
285 Вызывает UE_LOGF(LogUsd, Warning, "Converted ObjectChange notice:")
287 Вызывает UE_LOGF(LogUsd, Log, "\tConverted InfoChanges:")
288 Вызывает LogConvertedChangesByPath(ConvertedInfoChanges)
289 Вызывает UE_LOGF(LogUsd, Log, "\tConverted ResyncChanges:")
290 Вызывает LogConvertedChangesByPath(ConvertedResyncChanges)
```

<a id="sym-791334"></a>

## UE::USDListener::Private::LogNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 293 · function

```
void UE::USDListener::Private::LogNotice(const pxr::UsdNotice::StageEditTargetChanged & Notice,const pxr::UsdStageWeakPtr & Sender)
```

AST · строки 293–301

```
295 Вызывает UE_LOGF( LogUsd, Warning, "pxr::UsdNotice::StageEditTargetChanged from sender '%ls':", Sender ? UTF8_TO_TCHAR(Sender->GetRootLayer()->GetIdentifier().c_str()) : TEXT("") )
```

<a id="sym-791335"></a>

## UE::USDListener::Private::LogNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 303 · function

```
void UE::USDListener::Private::LogNotice(const pxr::SdfNotice::LayersDidChange & Notice,int32 BlockCounter)
```

AST · строки 303–324

```
305 Объявляет — FScopedUsdAllocs Allocs;
307 Вызывает UE_LOGF(LogUsd, Warning, "pxr::SdfNotice::LayersDidChange (blocked? %d)", BlockCounter > 0)
309 Вызывает UE_LOGF(LogUsd, Log, "\tSerial number: '%d'", Notice.GetSerialNumber())
311 Объявляет — std::vector<std::pair<pxr::SdfLayerHandle, pxr::SdfChangeList>> ChangeListVec = Notice.GetChangeListVec();
312 Перебор — for (const std::pair<pxr::SdfLayerHandle, pxr::SdfChangeList>& Pair : ChangeListVec)
314   Вызывает UE_LOGF(LogUsd, Log, "\tLayer: '%ls'", UTF8_TO_TCHAR(Pair.first->GetIdentifier().c_str()))
316   Перебор — for (const std::pair<pxr::SdfPath, pxr::SdfChangeList::Entry>& ObjectPair : Pair.second.GetEntryList())
318     Вызывает UE_LOGF(LogUsd, Log, "\t\tObject: '%ls'", UTF8_TO_TCHAR(ObjectPair.first.GetString().c_str()))
320     Объявляет — const int32 IndentLevel = 3;
321     Вызывает LogChangeListEntry(ObjectPair.second, IndentLevel)
```

<a id="sym-791336"></a>

## UE::USDListener::Private::LogNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 326 · function

```
void UE::USDListener::Private::LogNotice(const pxr::SdfNotice::LayerDirtinessChanged & Notice,int32 BlockCounter)
```

AST · строки 326–329

```
328 Вызывает UE_LOGF(LogUsd, Warning, "pxr::SdfNotice::LayerDirtinessChanged (blocked? %d)", BlockCounter > 0)
```

<a id="sym-791337"></a>

## UE::USDListener::Private::LogNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 331 · function

```
void UE::USDListener::Private::LogNotice(const UsdUtils::FLayerToSdfChangeList & ConvertedLayerToChangeList)
```

AST · строки 331–349

```
333 Объявляет — FScopedUsdAllocs Allocs;
335 Вызывает UE_LOGF(LogUsd, Warning, "Converted LayerChanges:")
337 Перебор — for (const TPair<UE::FSdfLayerWeak, UsdUtils::FSdfChangeList>& ConvertedPair : ConvertedLayerToChangeList)
339   Вызывает UE_LOGF(LogUsd, Log, "\tLayer: '%ls'", *ConvertedPair.Key.GetIdentifier())
341   Перебор — for (const TPair<UE::FSdfPath, UsdUtils::FSdfChangeListEntry>& EntryPair : ConvertedPair.Value)
343     Вызывает UE_LOGF(LogUsd, Log, "\tObject: '%ls'", *EntryPair.Key.GetString())
345     Объявляет — const int32 IndentLevel = 2;
346     Вызывает LogConvertedChangeListEntry(EntryPair.Value, IndentLevel)
```

<a id="sym-791338"></a>

## UE::USDListener::Private::ConvertSdfChangeListEntry

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 352 · function

```
void UE::USDListener::Private::ConvertSdfChangeListEntry(const pxr::SdfPath & ChangedObject,const pxr::SdfChangeList::Entry & Entry,UsdUtils::FSdfChangeListEntry & OutConverted)
```

AST · строки 352–434

```
358 Объявляет — using namespace pxr;
362 Перебор — for (const std::pair<TfToken, std::pair<VtValue, VtValue>>& AttributeChange : Entry.infoChanged) // Note: infoChanged here is just a naming // conflict, there's no "resyncChanged"
365   Объявляет — UsdUtils::FAttributeChange& ConvertedAttributeChange = OutConverted.FieldChanges.Emplace_GetRef();
366   Записывает в ConvertedAttributeChange.Field значение UTF8_TO_TCHAR(AttributeChange.first.GetString().c_str())
367   Записывает в ConvertedAttributeChange.OldValue значение UE::FVtValue{AttributeChange.second.first}
368   Записывает в ConvertedAttributeChange.NewValue значение UE::FVtValue{AttributeChange.second.second}
372 Если (Entry.infoChanged.size() == 0 && (Entry.flags.didAddProperty || // Entry.flags.didAddPropertyWithOnlyRequiredFields || // Entry.flags.didRemoveProperty || // Entry.flags.didRemovePropertyWithOnlyRequiredFields || // Entry.flags.didChangeAttributeTimeSamples))
379   Объявляет — UsdUtils::FAttributeChange& ConvertedAttributeChange = OutConverted.FieldChanges.Emplace_GetRef();
380   Записывает в ConvertedAttributeChange.Field значение Entry.flags.didChangeAttributeTimeSamples ? TEXT("timeSamples") : TEXT("default")
384 Объявляет — UsdUtils::FPrimChangeFlags& ConvertedFlags = OutConverted.Flags;
385 Записывает в ConvertedFlags.bDidChangeIdentifier значение Entry.flags.didChangeIdentifier
386 Записывает в ConvertedFlags.bDidChangeResolvedPath значение Entry.flags.didChangeResolvedPath
387 Записывает в ConvertedFlags.bDidReplaceContent значение Entry.flags.didReplaceContent
388 Записывает в ConvertedFlags.bDidReloadContent значение Entry.flags.didReloadContent
389 Записывает в ConvertedFlags.bDidReorderChildren значение Entry.flags.didReorderChildren
390 Записывает в ConvertedFlags.bDidReorderProperties значение Entry.flags.didReorderProperties
391 Записывает в ConvertedFlags.bDidRename значение Entry.flags.didRename
392 Записывает в ConvertedFlags.bDidChangePrimVariantSets значение Entry.flags.didChangePrimVariantSets
393 Записывает в ConvertedFlags.bDidChangePrimInheritPaths значение Entry.flags.didChangePrimInheritPaths
394 Записывает в ConvertedFlags.bDidChangePrimSpecializes значение Entry.flags.didChangePrimSpecializes
395 Записывает в ConvertedFlags.bDidChangePrimReferences значение Entry.flags.didChangePrimReferences
396 Записывает в ConvertedFlags.bDidChangeAttributeTimeSamples значение Entry.flags.didChangeAttributeTimeSamples
397 Записывает в ConvertedFlags.bDidChangeAttributeConnection значение Entry.flags.didChangeAttributeConnection
398 Записывает в ConvertedFlags.bDidChangeRelationshipTargets значение Entry.flags.didChangeRelationshipTargets
399 Записывает в ConvertedFlags.bDidAddTarget значение Entry.flags.didAddTarget
400 Записывает в ConvertedFlags.bDidRemoveTarget значение Entry.flags.didRemoveTarget
401 Записывает в ConvertedFlags.bDidAddInertPrim значение Entry.flags.didAddInertPrim
402 Записывает в ConvertedFlags.bDidAddNonInertPrim значение Entry.flags.didAddNonInertPrim
403 Записывает в ConvertedFlags.bDidRemoveInertPrim значение Entry.flags.didRemoveInertPrim
404 Записывает в ConvertedFlags.bDidRemoveNonInertPrim значение Entry.flags.didRemoveNonInertPrim
405 Записывает в ConvertedFlags.bDidAddPropertyWithOnlyRequiredFields значение Entry.flags.didAddPropertyWithOnlyRequiredFields
406 Записывает в ConvertedFlags.bDidAddProperty значение Entry.flags.didAddProperty
407 Записывает в ConvertedFlags.bDidRemovePropertyWithOnlyRequiredFields значение Entry.flags.didRemovePropertyWithOnlyRequiredFields
408 Записывает в ConvertedFlags.bDidRemoveProperty значение Entry.flags.didRemoveProperty
410 Операция — static_assert( static_cast<int>(UsdUtils::ESubLayerChangeType::SubLayerAdded) == static_cast<int>(pxr::SdfChangeList::SubLayerChangeType::SubLayerAdded), "Enum values changed!" );
414 Операция — static_assert( static_cast<int>(UsdUtils::ESubLayerChangeType::SubLayerOffset) == static_cast<int>(pxr::SdfChangeList::SubLayerChangeType::SubLayerOffset), "Enum values changed!" );
419 Операция — static_assert( static_cast<int>(UsdUtils::ESubLayerChangeType::SubLayerRemoved) == static_cast<int>(pxr::SdfChangeList::SubLayerChangeType::SubLayerRemoved), "Enum values changed!" );
424 Перебор — for (const std::pair<std::string, pxr::SdfChangeList::SubLayerChangeType>& SubLayerChange : Entry.subLayerChanges)
426   Вызывает OutConverted.SubLayerChanges.Add(TPair<FString, UsdUtils::ESubLayerChangeType>( UTF8_TO_TCHAR(SubLayerChange.first.c_str()), static_cast<UsdUtils::ESubLayerChangeType>(SubLayerChange.second) ))
432 Записывает в OutConverted.OldPath значение UTF8_TO_TCHAR(Entry.oldPath.GetString().c_str())
433 Записывает в OutConverted.OldIdentifier значение UTF8_TO_TCHAR(Entry.oldIdentifier.c_str())
```

<a id="sym-791339"></a>

## UE::USDListener::Private::ConvertPathRange

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 436 · function

```
bool UE::USDListener::Private::ConvertPathRange(const pxr::UsdNotice::ObjectsChanged::PathRange & PathRange,UsdUtils::FObjectChangesByPath & OutChanges)
```

AST · строки 436–469

```
438 Объявляет — using namespace pxr;
440 Объявляет — FScopedUsdAllocs UsdAllocs;
442 Вызывает OutChanges.Reset()
444 Цикл — for (UsdNotice::ObjectsChanged::PathRange::const_iterator It = PathRange.begin(); It != PathRange.end(); ++It)
446   Если (pxr::UsdPrim::IsPathInPrototype(It->GetAbsoluteRootOrPrimPath()))
448     Переходит к следующей итерации — continue;
452   Объявляет — const FString ObjectPath = UTF8_TO_TCHAR(It->GetAsString().c_str());
453   Объявляет — TArray<UsdUtils::FSdfChangeListEntry>& ConvertedChanges = OutChanges.FindOrAdd(ObjectPath);
457   Объявляет — const std::vector<const SdfChangeList::Entry*>& Changes = It.base()->second;
458   Перебор — for (const SdfChangeList::Entry* Entry : Changes)
460     Объявляет — UsdUtils::FSdfChangeListEntry& ConvertedEntry = ConvertedChanges.Emplace_GetRef();
461     Если (Entry)
463       Вызывает ConvertSdfChangeListEntry(*It, *Entry, ConvertedEntry)
468 Возвращает true
```

<a id="sym-791340"></a>

## UE::USDListener::Private::ConvertObjectsChangedNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 471 · function

```
bool UE::USDListener::Private::ConvertObjectsChangedNotice(const pxr::UsdNotice::ObjectsChanged & InNotice,UsdUtils::FObjectChangesByPath & OutInfoChanges,UsdUtils::FObjectChangesByPath & OutResyncChanges)
```

AST · строки 471–574

```
477 Вызывает ConvertPathRange(InNotice.GetChangedInfoOnlyPaths(), OutInfoChanges)
483 Объявляет — const static FString RootPath = UE::FSdfPath::AbsoluteRootPath().GetString();
484 Если (TArray<UsdUtils::FSdfChangeListEntry>* RootInfoChange = OutInfoChanges.Find(RootPath))
486   Перебор — for (const UsdUtils::FSdfChangeListEntry& Entry : *RootInfoChange)
488     Если (Entry.Flags.bDidReloadContent)
490       Записывает в OutResyncChanges значение {}
491       Вызывает OutResyncChanges.Add(RootPath, *RootInfoChange)
494       Записывает в OutInfoChanges значение {}
495       Возвращает true
500 Вызывает ConvertPathRange(InNotice.GetResyncedPaths(), OutResyncChanges)
504 Объявляет — bool bReloadedContent = false;
505 Перебор — for (TPair<FString, TArray<UsdUtils::FSdfChangeListEntry>>& InfoPair : OutInfoChanges)
507   Объявляет — const FString& ObjectPath = InfoPair.Key;
508   Объявляет — TArray<UsdUtils::FSdfChangeListEntry>* AnalogueResyncChanges = nullptr;
510   Объявляет — UE::FSdfPath UEPath{*ObjectPath};
511   Объявляет — FString ObjectName = UEPath.GetName();
513   Цикл — for (TArray<UsdUtils::FSdfChangeListEntry>::TIterator ChangeIt = InfoPair.Value.CreateIterator(); ChangeIt; ++ChangeIt)
515     Объявляет — bool bUpgrade = false;
518     Если (ChangeIt->Flags.bDidReloadContent)
520       Записывает в bUpgrade значение true
521       Записывает в bReloadedContent значение true
527     Если (!bUpgrade)
529       Перебор — for (UsdUtils::FAttributeChange& Change : ChangeIt->FieldChanges)
531         Если (ObjectName == UTF8_TO_TCHAR(pxr::UsdGeomTokens->visibility.GetString().c_str()))
533           Записывает в bUpgrade значение true
534           Выходит из ближайшего цикла или switch — break;
539     Если (bUpgrade)
541       Если (!AnalogueResyncChanges)
543         Записывает в AnalogueResyncChanges значение &OutResyncChanges.FindOrAdd(ObjectPath)
546       Вызывает AnalogueResyncChanges->Add(*ChangeIt)
547       Вызывает ChangeIt.RemoveCurrent()
568 Если (bReloadedContent)
570   Записывает в OutInfoChanges значение {}
573 Возвращает true
```

<a id="sym-791341"></a>

## FUsdListenerImpl::FUsdListenerImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 585 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FUsdListenerImpl::FUsdListenerImpl()
```

Явное объявление · строки 585–585

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791342"></a>

## FUsdListenerImpl::~FUsdListenerImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 588 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FUsdListenerImpl::~FUsdListenerImpl()
```

[Разбор связанной реализации](symbols-0792.md#sym-791361)

<a id="sym-791343"></a>

## FUsdListenerImpl::FUsdListenerImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 598 · prototype

```
FUsdListenerImpl::FUsdListenerImpl(const pxr::UsdStageRefPtr & Stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-791344"></a>

## FUsdListenerImpl::Register

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 600 · prototype

```
void FUsdListenerImpl::Register(const pxr::UsdStageRefPtr & Stage)
```

[Разбор связанной реализации](symbols-0792.md#sym-791360)

<a id="sym-791345"></a>

## FUsdListenerImpl::HandleObjectsChangedNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 603 · prototype

```
void FUsdListenerImpl::HandleObjectsChangedNotice(const pxr::UsdNotice::ObjectsChanged & Notice,const pxr::UsdStageWeakPtr & Sender)
```

[Разбор связанной реализации](symbols-0792.md#sym-791362)

<a id="sym-791346"></a>

## FUsdListenerImpl::HandleStageEditTargetChangedNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 604 · prototype

```
void FUsdListenerImpl::HandleStageEditTargetChangedNotice(const pxr::UsdNotice::StageEditTargetChanged & Notice,const pxr::UsdStageWeakPtr & Sender)
```

[Разбор связанной реализации](symbols-0792.md#sym-791363)

<a id="sym-791347"></a>

## FUsdListenerImpl::HandleLayersChangedNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 605 · prototype

```
void FUsdListenerImpl::HandleLayersChangedNotice(const pxr::SdfNotice::LayersDidChange & Notice)
```

[Разбор связанной реализации](symbols-0792.md#sym-791364)

<a id="sym-791348"></a>

## FUsdListenerImpl::HandleLayerDirtinessChangedNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 606 · prototype

```
void FUsdListenerImpl::HandleLayerDirtinessChangedNotice(const pxr::SdfNotice::LayerDirtinessChanged & Notice)
```

[Разбор связанной реализации](symbols-0792.md#sym-791365)

<a id="sym-791349"></a>

## FUsdListener::FUsdListener

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 616 · function

```
FUsdListener::FUsdListener()
```

AST · строки 616–619

```
617 Инициализирует — : Impl(MakeUnique<FUsdListenerImpl>())
618 Пустое тело функции.
```

<a id="sym-791350"></a>

## FUsdListener::FUsdListener

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 621 · function

```
FUsdListener::FUsdListener(const UE::FUsdStage & Stage)
```

AST · строки 621–625

```
622 Инициализирует — : FUsdListener()
624 Вызывает Register(Stage)
```

<a id="sym-791351"></a>

## FUsdListener::~FUsdListener

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 627 · prototype

```
FUsdListener::~FUsdListener()
```

Явное объявление · строки 627–627

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791352"></a>

## FUsdListener::Register

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 629 · function

```
void FUsdListener::Register(const UE::FUsdStage & Stage)
```

AST · строки 629–634

```
631 Ветка препроцессора — #if USE_USD_SDK
632   Вызывает Impl->Register(Stage)
```

<a id="sym-791353"></a>

## FUsdListener::Block

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 636 · function

```
void FUsdListener::Block()
```

Передаёт управление Impl->IsBlocked.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 636–639

```
638 Вызывает Impl->IsBlocked.Increment()
```

<a id="sym-791354"></a>

## FUsdListener::Unblock

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 641 · function

```
void FUsdListener::Unblock()
```

Передаёт управление Impl->IsBlocked.Decrement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 641–644

```
643 Вызывает Impl->IsBlocked.Decrement()
```

<a id="sym-791355"></a>

## FUsdListener::IsBlocked

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 646 · function

```
bool FUsdListener::IsBlocked() const
```

AST · строки 646–649

```
648 Возвращает Impl->IsBlocked.GetValue() > 0
```

<a id="sym-791356"></a>

## FUsdListener::GetOnStageEditTargetChanged

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 651 · function

```
FUsdListener::FOnStageEditTargetChanged & FUsdListener::GetOnStageEditTargetChanged()
```

Границы Ctags · строки 651–654

```
653 Возвращает Impl->OnStageEditTargetChanged
```

<a id="sym-791357"></a>

## FUsdListener::GetOnSdfLayersChanged

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 656 · function

```
FUsdListener::FOnSdfLayersChanged & FUsdListener::GetOnSdfLayersChanged()
```

Границы Ctags · строки 656–659

```
658 Возвращает Impl->OnSdfLayersChanged
```

<a id="sym-791358"></a>

## FUsdListener::GetOnSdfLayerDirtinessChanged

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 661 · function

```
FUsdListener::FOnSdfLayerDirtinessChanged & FUsdListener::GetOnSdfLayerDirtinessChanged()
```

Границы Ctags · строки 661–664

```
663 Возвращает Impl->OnSdfLayerDirtinessChanged
```

<a id="sym-791359"></a>

## FUsdListener::GetOnObjectsChanged

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 666 · function

```
FUsdListener::FOnObjectsChanged & FUsdListener::GetOnObjectsChanged()
```

Границы Ctags · строки 666–669

```
668 Возвращает Impl->OnObjectsChanged
```

<a id="sym-791360"></a>

## FUsdListenerImpl::Register

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 672 · function

```
void FUsdListenerImpl::Register(const pxr::UsdStageRefPtr & Stage)
```

AST · строки 672–710

```
674 Объявляет — FScopedUsdAllocs UsdAllocs;
676 Если (RegisteredObjectsChangedKey.IsValid())
678   Вызывает pxr::TfNotice::Revoke(RegisteredObjectsChangedKey)
680 Записывает в RegisteredObjectsChangedKey значение pxr::TfNotice::Register( pxr::TfWeakPtr<FUsdListenerImpl>(this), &FUsdListenerImpl::HandleObjectsChangedNotice, Stage )
686 Если (RegisteredStageEditTargetChangedKey.IsValid())
688   Вызывает pxr::TfNotice::Revoke(RegisteredStageEditTargetChangedKey)
690 Записывает в RegisteredStageEditTargetChangedKey значение pxr::TfNotice::Register( pxr::TfWeakPtr<FUsdListenerImpl>(this), &FUsdListenerImpl::HandleStageEditTargetChangedNotice, Stage )
696 Если (RegisteredSdfLayersChangedKey.IsValid())
698   Вызывает pxr::TfNotice::Revoke(RegisteredSdfLayersChangedKey)
700 Записывает в RegisteredSdfLayersChangedKey значение pxr::TfNotice::Register(pxr::TfWeakPtr<FUsdListenerImpl>(this), &FUsdListenerImpl::HandleLayersChangedNotice)
702 Если (RegisteredSdfLayerDirtinessChangedKey.IsValid())
704   Вызывает pxr::TfNotice::Revoke(RegisteredSdfLayerDirtinessChangedKey)
706 Записывает в RegisteredSdfLayerDirtinessChangedKey значение pxr::TfNotice::Register( pxr::TfWeakPtr<FUsdListenerImpl>(this), &FUsdListenerImpl::HandleLayerDirtinessChangedNotice )
```

<a id="sym-791361"></a>

## FUsdListenerImpl::~FUsdListenerImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 714 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FUsdListenerImpl::~FUsdListenerImpl()
```

AST · строки 714–723

```
716 Ветка препроцессора — #if USE_USD_SDK
717   Объявляет — FScopedUsdAllocs UsdAllocs;
718   Вызывает pxr::TfNotice::Revoke(RegisteredObjectsChangedKey)
719   Вызывает pxr::TfNotice::Revoke(RegisteredStageEditTargetChangedKey)
720   Вызывает pxr::TfNotice::Revoke(RegisteredSdfLayersChangedKey)
721   Вызывает pxr::TfNotice::Revoke(RegisteredSdfLayerDirtinessChangedKey)
```

<a id="sym-791362"></a>

## FUsdListenerImpl::HandleObjectsChangedNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 728 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FUsdListenerImpl::HandleObjectsChangedNotice(const pxr::UsdNotice::ObjectsChanged & Notice,const pxr::UsdStageWeakPtr & Sender)
```

AST · строки 728–756

```
730 Ветка препроцессора — #if ENABLE_NOTICE_LOGGING
731   Вызывает UE::USDListener::Private::LogNotice(Notice, Sender, IsBlocked.GetValue())
734 Если (!OnObjectsChanged.IsBound())
736   Завершает вызов без значения
739 Если (IsBlocked.GetValue() > 0)
741   Завершает вызов без значения
744 Объявляет — UsdUtils::FObjectChangesByPath InfoChanges;
745 Объявляет — UsdUtils::FObjectChangesByPath ResyncChanges;
746 Вызывает UE::USDListener::Private::ConvertObjectsChangedNotice(Notice, InfoChanges, ResyncChanges)
747 Если (InfoChanges.Num() > 0 || ResyncChanges.Num() > 0)
749   Объявляет — FScopedUnrealAllocs UnrealAllocs;
750   Вызывает OnObjectsChanged.Broadcast(InfoChanges, ResyncChanges)
753 Ветка препроцессора — #if ENABLE_NOTICE_LOGGING
754   Вызывает UE::USDListener::Private::LogNotice(InfoChanges, ResyncChanges)
```

<a id="sym-791363"></a>

## FUsdListenerImpl::HandleStageEditTargetChangedNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 758 · function

```
void FUsdListenerImpl::HandleStageEditTargetChangedNotice(const pxr::UsdNotice::StageEditTargetChanged & Notice,const pxr::UsdStageWeakPtr & Sender)
```

AST · строки 758–766

```
760 Ветка препроцессора — #if ENABLE_NOTICE_LOGGING
761   Вызывает UE::USDListener::Private::LogNotice(Notice, Sender)
764 Объявляет — FScopedUnrealAllocs UnrealAllocs;
765 Вызывает OnStageEditTargetChanged.Broadcast()
```

<a id="sym-791364"></a>

## FUsdListenerImpl::HandleLayersChangedNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 768 · function

```
void FUsdListenerImpl::HandleLayersChangedNotice(const pxr::SdfNotice::LayersDidChange & Notice)
```

AST с фрагментами · строки 768–819

```
770 Ветка препроцессора — #if ENABLE_NOTICE_LOGGING
771   Вызывает UE::USDListener::Private::LogNotice(Notice, IsBlocked.GetValue())
774 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!OnSdfLayersChanged.IsBound() || IsBlocked.GetValue() > 0)
777 Завершает вызов без значения
780 Объявляет — TArray<FString> LayersNames;
781 Объявляет — UsdUtils::FLayerToSdfChangeList ConvertedLayerToChangeList;
783 Объявляет — FScopedUnrealAllocs Allocs;
785 Объявляет — const std::vector<std::pair<pxr::SdfLayerHandle, pxr::SdfChangeList>>& UsdChangeLists = Notice.GetChangeListVec();
786 Вызывает ConvertedLayerToChangeList.Reserve(UsdChangeLists.size())
788 Перебор — for (const std::pair<pxr::SdfLayerHandle, pxr::SdfChangeList>& ChangeVecItem : UsdChangeLists)
790   Объявляет — const pxr::SdfLayerHandle& Layer = ChangeVecItem.first;
791   Объявляет — const pxr::SdfChangeList::EntryList& ChangeList = ChangeVecItem.second.GetEntryList();
793   Объявляет — TPair<UE::FSdfLayerWeak, UsdUtils::FSdfChangeList>& ConvertedChangeList = ConvertedLayerToChangeList.Emplace_GetRef();
794   Записывает в ConvertedChangeList.Key значение UE::FSdfLayerWeak{Layer}
795   Вызывает ConvertedChangeList.Value.Reserve(ChangeList.size())
797   Перебор — for (const std::pair<pxr::SdfPath, pxr::SdfChangeList::Entry>& Change : ChangeList)
799     Объявляет — TPair<UE::FSdfPath, UsdUtils::FSdfChangeListEntry>& ConvertedChange = ConvertedChangeList.Value.Emplace_GetRef();
800     Записывает в ConvertedChange.Key значение UE::FSdfPath{Change.first}
801     Вызывает UE::USDListener::Private::ConvertSdfChangeListEntry(Change.first, Change.second, ConvertedChange.Value)
803     Объявляет — const pxr::SdfChangeList::Entry::_Flags& Flags = Change.second.flags;
804     Если (Flags.didReloadContent)
806       Вызывает LayersNames.Add(UTF8_TO_TCHAR(ChangeVecItem.first->GetIdentifier().c_str()))
812 Ветка препроцессора — #if ENABLE_NOTICE_LOGGING
813   Вызывает UE::USDListener::Private::LogNotice(ConvertedLayerToChangeList)
816 Объявляет — FScopedUnrealAllocs UnrealAllocs;
817 Вызывает OnSdfLayersChanged.Broadcast(ConvertedLayerToChangeList)
818 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-791365"></a>

## FUsdListenerImpl::HandleLayerDirtinessChangedNotice

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 821 · function

```
void FUsdListenerImpl::HandleLayerDirtinessChangedNotice(const pxr::SdfNotice::LayerDirtinessChanged & Notice)
```

AST · строки 821–835

```
823 Ветка препроцессора — #if ENABLE_NOTICE_LOGGING
824   Вызывает UE::USDListener::Private::LogNotice(Notice, IsBlocked.GetValue())
827 Если (!OnSdfLayerDirtinessChanged.IsBound() || IsBlocked.GetValue() > 0)
829   Завершает вызов без значения
832 Объявляет — FScopedUnrealAllocs UnrealAllocs;
834 Вызывает OnSdfLayerDirtinessChanged.Broadcast()
```

<a id="sym-791366"></a>

## FScopedBlockNotices::FScopedBlockNotices

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 838 · function

```
FScopedBlockNotices::FScopedBlockNotices(FUsdListener & InListener)
```

AST · строки 838–842

```
839 Инициализирует — : Listener(InListener)
841 Вызывает Listener.Block()
```

<a id="sym-791367"></a>

## FScopedBlockNotices::~FScopedBlockNotices

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDListener.cpp, строка 844 · function

```
FScopedBlockNotices::~FScopedBlockNotices()
```

Передаёт управление Listener.Unblock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 844–847

```
846 Вызывает Listener.Unblock()
```

<a id="sym-791368"></a>

## LLM_DEFINE_TAG

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 11 · prototype

```
LLM_DEFINE_TAG(Usd)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-791369"></a>

## FTlsSlot::FTlsSlot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 20 · prototype

```
FTlsSlot::FTlsSlot()
```

[Разбор связанной реализации](symbols-0792.md#sym-791378)

<a id="sym-791370"></a>

## FTlsSlot::~FTlsSlot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 21 · prototype

```
FTlsSlot::~FTlsSlot()
```

[Разбор связанной реализации](symbols-0792.md#sym-791379)

<a id="sym-791371"></a>

## FTlsSlot::FTlsSlot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 23 · prototype

```
FTlsSlot::FTlsSlot(FTlsSlot && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791380)

<a id="sym-791372"></a>

## FTlsSlot::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 24 · prototype

```
FTlsSlot & FTlsSlot::operator =(FTlsSlot && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791381)

<a id="sym-791373"></a>

## FTlsSlot::FTlsSlot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 27 · prototype

```
FTlsSlot::FTlsSlot(const FTlsSlot & Other)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-791374"></a>

## FTlsSlot::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 28 · prototype

```
FTlsSlot & FTlsSlot::operator =(const FTlsSlot & Other)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-791375"></a>

## FTlsSlot::GetTlsValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 30 · prototype

```
void * FTlsSlot::GetTlsValue()
```

[Разбор связанной реализации](symbols-0792.md#sym-791382)

<a id="sym-791376"></a>

## FTlsSlot::GetTlsValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 31 · prototype

```
const void * FTlsSlot::GetTlsValue() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791383)

<a id="sym-791377"></a>

## FTlsSlot::SetTlsValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 32 · prototype

```
void FTlsSlot::SetTlsValue(void * Value)
```

[Разбор связанной реализации](symbols-0792.md#sym-791384)

<a id="sym-791378"></a>

## FTlsSlot::FTlsSlot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 38 · function

```
FTlsSlot::FTlsSlot()
```

AST · строки 38–41

```
40 Записывает в SlotIndex значение FPlatformTLS::AllocTlsSlot()
```

<a id="sym-791379"></a>

## FTlsSlot::~FTlsSlot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 43 · function

```
FTlsSlot::~FTlsSlot()
```

AST · строки 43–49

```
45 Если (FPlatformTLS::IsValidTlsSlot(SlotIndex))
47   Вызывает FPlatformTLS::FreeTlsSlot(SlotIndex)
```

<a id="sym-791380"></a>

## FTlsSlot::FTlsSlot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 51 · function

```
FTlsSlot::FTlsSlot(FTlsSlot && Other)
```

AST · строки 51–55

```
53 Записывает в SlotIndex значение Other.SlotIndex
54 Записывает в Other.SlotIndex значение InvalidTlsSlotIndex
```

<a id="sym-791381"></a>

## FTlsSlot::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 57 · function

```
FTlsSlot & FTlsSlot::operator =(FTlsSlot && Other)
```

Границы Ctags · строки 57–68

```
59 Если (FPlatformTLS::IsValidTlsSlot(SlotIndex))
61   Вызывает FPlatformTLS::FreeTlsSlot(SlotIndex)
64 Записывает в SlotIndex значение Other.SlotIndex
65 Записывает в Other.SlotIndex значение InvalidTlsSlotIndex
67 Возвращает *this
```

<a id="sym-791382"></a>

## FTlsSlot::GetTlsValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 70 · function

```
void * FTlsSlot::GetTlsValue()
```

Возвращает результат FPlatformTLS::GetTlsValue с аргументами SlotIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FPlatformTLS::GetTlsValue(SlotIndex)
```

<a id="sym-791383"></a>

## FTlsSlot::GetTlsValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 75 · function

```
const void * FTlsSlot::GetTlsValue() const
```

Возвращает результат FPlatformTLS::GetTlsValue с аргументами SlotIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FPlatformTLS::GetTlsValue(SlotIndex)
```

<a id="sym-791384"></a>

## FTlsSlot::SetTlsValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 80 · function

```
void FTlsSlot::SetTlsValue(void * Value)
```

Передаёт управление FPlatformTLS::SetTlsValue с аргументами SlotIndex, Value. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает FPlatformTLS::SetTlsValue(SlotIndex, Value)
```

<a id="sym-791385"></a>

## FActiveAllocatorsStack::operator *

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 88 · function

```
TArray<EUsdActiveAllocator> & FActiveAllocatorsStack::operator *()
```

Границы Ctags · строки 88–91

```
90 Возвращает ActiveAllocatorsStack
```

<a id="sym-791386"></a>

## FActiveAllocatorsStack::operator *

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 93 · function

```
const TArray<EUsdActiveAllocator> & FActiveAllocatorsStack::operator *() const
```

Границы Ctags · строки 93–96

```
95 Возвращает ActiveAllocatorsStack
```

<a id="sym-791387"></a>

## FActiveAllocatorsStack::operator ->

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 98 · function

```
TArray<EUsdActiveAllocator> * FActiveAllocatorsStack::operator ->()
```

Применяет унарный оператор & к ActiveAllocatorsStack и возвращает результат.

AST · строки 98–101

```
100 Возвращает &ActiveAllocatorsStack
```

<a id="sym-791388"></a>

## FActiveAllocatorsStack::operator ->

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 103 · function

```
const TArray<EUsdActiveAllocator> * FActiveAllocatorsStack::operator ->() const
```

Применяет унарный оператор & к ActiveAllocatorsStack и возвращает результат.

AST · строки 103–106

```
105 Возвращает &ActiveAllocatorsStack
```

<a id="sym-791389"></a>

## FUsdMemoryManager::Initialize

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 116 · function

```
void FUsdMemoryManager::Initialize()
```

AST · строки 116–119

```
117 Пустое тело функции.
```

<a id="sym-791390"></a>

## FUsdMemoryManager::Shutdown

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 121 · function

```
void FUsdMemoryManager::Shutdown()
```

Передаёт управление ActiveAllocatorsStackTLS.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает ActiveAllocatorsStackTLS.Reset()
```

<a id="sym-791391"></a>

## FUsdMemoryManager::ActivateAllocator

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 126 · function

```
void FUsdMemoryManager::ActivateAllocator(EUsdActiveAllocator Allocator)
```

AST · строки 126–130

```
128 Объявляет — FActiveAllocatorsStack& ActiveAllocatorStack = GetActiveAllocatorsStackForThread();
129 Вызывает ActiveAllocatorStack->Push(Allocator)
```

<a id="sym-791392"></a>

## FUsdMemoryManager::DeactivateAllocator

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 132 · function

```
bool FUsdMemoryManager::DeactivateAllocator(EUsdActiveAllocator Allocator)
```

AST · строки 132–154

```
134 Объявляет — FActiveAllocatorsStack& ActiveAllocatorStack = GetActiveAllocatorsStackForThread();
137 Если (ActiveAllocatorStack->Num() > 0)
139   Объявляет — int32 AllocatorIndex = ActiveAllocatorStack->Num() - 1;
140   Цикл с условием — while (AllocatorIndex >= 0)
142     Если ((*ActiveAllocatorStack)[AllocatorIndex] == Allocator)
144       Вызывает ActiveAllocatorStack->RemoveAt(AllocatorIndex)
145       Возвращает true
148     Операция — --AllocatorIndex
152 Вызывает ensure(false)
153 Возвращает false
```

<a id="sym-791393"></a>

## FUsdMemoryManager::Malloc

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 156 · function

```
void * FUsdMemoryManager::Malloc(SIZE_T Count)
```

AST с фрагментами · строки 156–179

```
158 Вызывает LLM_SCOPE_BYTAG(Usd)
160 Объявляет — void* Result = nullptr;
162 Ветка препроцессора — #if USD_USES_SYSTEM_MALLOC
163   Если (FUsdMemoryManager::IsUsingSystemMalloc())
165     Записывает в Result значение FMemory::SystemMalloc(Count)
167     Если (Result)
169       Вызывает SystemAllocedPtrs.Add(Result)
172   Фрагмент с неоднозначным синтаксисом — else
175 Записывает в Result значение FMemory::Malloc(Count)
178 Возвращает Result
```

<a id="sym-791394"></a>

## FUsdMemoryManager::Free

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 181 · function

```
void FUsdMemoryManager::Free(void * Original)
```

AST с фрагментами · строки 181–197

```
183 Ветка препроцессора — #if USD_USES_SYSTEM_MALLOC
187   Объявляет — const bool bRemoved = Original != nullptr && SystemAllocedPtrs.Remove(Original);
188   Если (FUsdMemoryManager::IsUsingSystemMalloc() || bRemoved)
190     Вызывает FMemory::SystemFree(Original)
192   Фрагмент с неоднозначным синтаксисом — else
195 Вызывает FMemory::Free(Original)
```

<a id="sym-791395"></a>

## FUsdMemoryManager::IsUsingSystemMalloc

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 200 · function

```
bool FUsdMemoryManager::IsUsingSystemMalloc()
```

AST · строки 200–217

```
202 Если (!ActiveAllocatorsStackTLS)
204   Возвращает false
207 Объявляет — FActiveAllocatorsStack* ActiveAllocatorStack = reinterpret_cast<FActiveAllocatorsStack*>(ActiveAllocatorsStackTLS->GetTlsValue());
209 Если (ActiveAllocatorStack && (*ActiveAllocatorStack)->Num() > 0)
211   Возвращает (*ActiveAllocatorStack)->Top() == EUsdActiveAllocator::System
213 Иначе
215   Возвращает false
```

<a id="sym-791396"></a>

## FUsdMemoryManager::GetActiveAllocatorsStackForThread

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/USDMemory.cpp, строка 219 · function

```
FActiveAllocatorsStack & FUsdMemoryManager::GetActiveAllocatorsStackForThread()
```

Границы Ctags · строки 219–237

```
221 Если (!ActiveAllocatorsStackTLS)
223   Вызывает ActiveAllocatorsStackTLS.Emplace()
226 Объявляет — FActiveAllocatorsStack* ActiveAllocatorStack = reinterpret_cast<FActiveAllocatorsStack*>(ActiveAllocatorsStackTLS->GetTlsValue());
228 Если (!ActiveAllocatorStack)
230   Записывает в ActiveAllocatorStack значение new FActiveAllocatorsStack()
231   Вызывает ActiveAllocatorsStackTLS->SetTlsValue((void*)ActiveAllocatorStack)
234 Вызывает check(ActiveAllocatorStack)
236 Возвращает *ActiveAllocatorStack
```

<a id="sym-791397"></a>

## IUsdPrim::IsValidPrimName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 213 · function

```
bool IUsdPrim::IsValidPrimName(const FString & Name,FText & OutReason)
```

AST · строки 213–237

```
215 Если (Name.IsEmpty())
217   Записывает в OutReason значение LOCTEXT("EmptyStringInvalid", "Empty string is not a valid name!")
218   Возвращает false
221 Объявляет — const FString InvalidCharacters = TEXT("\\W");
222 Объявляет — FRegexPattern RegexPattern(InvalidCharacters);
223 Объявляет — FRegexMatcher RegexMatcher(RegexPattern, Name);
224 Если (RegexMatcher.FindNext())
226   Записывает в OutReason значение LOCTEXT("InvalidCharacter", "Can only use letters, numbers and underscore!")
227   Возвращает false
230 Если (Name.Left(1).IsNumeric())
232   Записывает в OutReason значение LOCTEXT("InvalidFirstCharacter", "First character cannot be a number!")
233   Возвращает false
236 Возвращает true
```

<a id="sym-791398"></a>

## IUsdPrim::GetPurpose

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 239 · function

```
EUsdPurpose IUsdPrim::GetPurpose(const UsdPrim & Prim,bool bComputed)
```

AST · строки 239–274

```
241 Объявляет — UsdGeomImageable Geom(Prim);
242 Если (Geom)
244   Объявляет — TfToken Purpose;
245   Если (bComputed)
247     Записывает в Purpose значение Geom.ComputePurpose()
249   Иначе
251     Объявляет — pxr::UsdAttribute PurposeAttr = Prim.GetAttribute(pxr::UsdGeomTokens->purpose);
253     Объявляет — pxr::VtValue Value;
254     Вызывает PurposeAttr.Get(&Value)
256     Записывает в Purpose значение Value.Get<pxr::TfToken>()
259   Если (Purpose == pxr::UsdGeomTokens->proxy)
261     Возвращает EUsdPurpose::Proxy
263   Иначе
263     Если (Purpose == pxr::UsdGeomTokens->render)
265       Возвращает EUsdPurpose::Render
267     Иначе
267       Если (Purpose == pxr::UsdGeomTokens->guide)
269         Возвращает EUsdPurpose::Guide
273 Возвращает EUsdPurpose::Default
```

<a id="sym-791399"></a>

## IUsdPrim::HasGeometryData

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 276 · function

```
bool IUsdPrim::HasGeometryData(const UsdPrim & Prim)
```

AST · строки 276–279

```
278 Возвращает UsdGeomMesh(Prim) ? true : false
```

<a id="sym-791400"></a>

## IUsdPrim::HasGeometryDataOrLODVariants

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 281 · function

```
bool IUsdPrim::HasGeometryDataOrLODVariants(const UsdPrim & Prim)
```

AST · строки 281–284

```
283 Возвращает HasGeometryData(Prim) || GetNumLODs(Prim) > 0
```

<a id="sym-791401"></a>

## IUsdPrim::GetNumLODs

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 286 · function

```
int IUsdPrim::GetNumLODs(const UsdPrim & Prim)
```

AST · строки 286–303

```
288 Объявляет — FScopedUsdAllocs UsdAllocs;
291 Объявляет — int NumLODs = 0;
292 Если (Prim.HasVariantSets())
294   Объявляет — UsdVariantSet LODVariantSet = Prim.GetVariantSet(UnrealIdentifiers::LOD);
295   Если (LODVariantSet.IsValid())
297     Объявляет — vector<string> VariantNames = LODVariantSet.GetVariantNames();
298     Записывает в NumLODs значение VariantNames.size()
302 Возвращает NumLODs
```

<a id="sym-791402"></a>

## IUsdPrim::IsKindChildOf

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 305 · function

```
bool IUsdPrim::IsKindChildOf(const UsdPrim & Prim,const std::string & InBaseKind)
```

AST · строки 305–314

```
307 Объявляет — TfToken BaseKind(InBaseKind);
309 Объявляет — KindRegistry& Registry = KindRegistry::GetInstance();
311 Объявляет — TfToken PrimKind(GetKind(Prim));
313 Возвращает Registry.IsA(PrimKind, BaseKind)
```

<a id="sym-791403"></a>

## IUsdPrim::GetKind

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 316 · function

```
TfToken IUsdPrim::GetKind(const pxr::UsdPrim & Prim)
```

AST · строки 316–332

```
318 Объявляет — TfToken KindType;
320 Объявляет — UsdModelAPI Model(Prim);
321 Если (Model)
323   Вызывает Model.GetKind(&KindType)
325 Иначе
328   Вызывает Prim.GetMetadata(SdfFieldKeys->Kind, &KindType)
331 Возвращает KindType
```

<a id="sym-791404"></a>

## IUsdPrim::SetKind

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 334 · function

```
bool IUsdPrim::SetKind(const pxr::UsdPrim & Prim,const pxr::TfToken & Kind)
```

AST · строки 334–348

```
336 Объявляет — UsdModelAPI Model(Prim);
337 Если (Model)
339   Если (!Model.SetKind(Kind))
341     Возвращает Prim.SetMetadata(SdfFieldKeys->Kind, Kind)
344   Возвращает true
347 Возвращает false
```

<a id="sym-791405"></a>

## IUsdPrim::ClearKind

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 350 · function

```
bool IUsdPrim::ClearKind(const pxr::UsdPrim & Prim)
```

Возвращает результат Prim.ClearMetadata с аргументами SdfFieldKeys->Kind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает Prim.ClearMetadata(SdfFieldKeys->Kind)
```

<a id="sym-791406"></a>

## IUsdPrim::GetLocalTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 355 · function

```
pxr::GfMatrix4d IUsdPrim::GetLocalTransform(const pxr::UsdPrim & Prim)
```

AST · строки 355–368

```
357 Объявляет — pxr::GfMatrix4d USDMatrix(1);
359 Объявляет — pxr::UsdGeomXformable XForm(Prim);
360 Если (XForm)
363   Объявляет — bool bResetXFormStack = false;
364   Вызывает XForm.GetLocalTransformation(&USDMatrix, &bResetXFormStack)
367 Возвращает USDMatrix
```

<a id="sym-791407"></a>

## IUsdPrim::GetLocalToWorldTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 370 · function

```
pxr::GfMatrix4d IUsdPrim::GetLocalToWorldTransform(const pxr::UsdPrim & Prim)
```

AST · строки 370–373

```
372 Возвращает GetLocalToWorldTransform(Prim, pxr::UsdTimeCode::Default().GetValue())
```

<a id="sym-791408"></a>

## IUsdPrim::GetLocalToWorldTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 375 · function

```
pxr::GfMatrix4d IUsdPrim::GetLocalToWorldTransform(const pxr::UsdPrim & Prim,double Time)
```

AST · строки 375–379

```
377 Объявляет — pxr::SdfPath AbsoluteRootPath = pxr::SdfPath::AbsoluteRootPath();
378 Возвращает GetLocalToWorldTransform(Prim, Time, AbsoluteRootPath)
```

<a id="sym-791409"></a>

## IUsdPrim::GetLocalToWorldTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 381 · function

```
pxr::GfMatrix4d IUsdPrim::GetLocalToWorldTransform(const pxr::UsdPrim & Prim,double Time,const pxr::SdfPath & AbsoluteRootPath)
```

AST · строки 381–401

```
383 Объявляет — pxr::SdfPath PrimPath = Prim.GetPath();
384 Если (!Prim || PrimPath == AbsoluteRootPath)
386   Возвращает pxr::GfMatrix4d(1)
389 Объявляет — pxr::GfMatrix4d AccumulatedTransform(1.);
390 Объявляет — bool bResetsXFormStack = false;
391 Объявляет — pxr::UsdGeomXformable XFormable(Prim);
393 Вызывает XFormable.GetLocalTransformation(&AccumulatedTransform, &bResetsXFormStack, Time)
395 Если (!bResetsXFormStack)
397   Записывает в AccumulatedTransform значение AccumulatedTransform * GetLocalToWorldTransform(Prim.GetParent(), Time, AbsoluteRootPath)
400 Возвращает AccumulatedTransform
```

<a id="sym-791410"></a>

## IUsdPrim::HasTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 403 · function

```
bool IUsdPrim::HasTransform(const pxr::UsdPrim & Prim)
```

AST · строки 403–406

```
405 Возвращает UsdGeomXformable(Prim) ? true : false
```

<a id="sym-791411"></a>

## IUsdPrim::SetActiveLODIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 408 · function

```
bool IUsdPrim::SetActiveLODIndex(const pxr::UsdPrim & Prim,int LODIndex)
```

AST · строки 408–427

```
410 Объявляет — FScopedUsdAllocs UsdAllocs;
412 Если (Prim.HasVariantSets())
414   Объявляет — UsdVariantSet LODVariantSet = Prim.GetVariantSet(UnrealIdentifiers::LOD);
415   Если (LODVariantSet.IsValid())
417     Объявляет — vector<string> VariantNames = LODVariantSet.GetVariantNames();
419     Если (LODIndex < VariantNames.size())
421       Возвращает LODVariantSet.SetVariantSelection(VariantNames[LODIndex])
426 Возвращает false
```

<a id="sym-791412"></a>

## IUsdPrim::GetGeometryOrientation

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 429 · function

```
EUsdGeomOrientation IUsdPrim::GetGeometryOrientation(const pxr::UsdGeomMesh & Mesh)
```

AST · строки 429–432

```
431 Возвращает GetGeometryOrientation(Mesh, pxr::UsdTimeCode::Default().GetValue())
```

<a id="sym-791413"></a>

## IUsdPrim::GetGeometryOrientation

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 434 · function

```
EUsdGeomOrientation IUsdPrim::GetGeometryOrientation(const pxr::UsdGeomMesh & Mesh,double Time)
```

AST · строки 434–454

```
436 Объявляет — EUsdGeomOrientation GeomOrientation = EUsdGeomOrientation::RightHanded;
438 Если (Mesh)
440   Объявляет — UsdAttribute Orientation = Mesh.GetOrientationAttr();
441   Если (Orientation)
443     Объявляет — static TfToken RightHanded("rightHanded");
444     Объявляет — static TfToken LeftHanded("leftHanded");
446     Объявляет — TfToken OrientationValue;
447     Вызывает Orientation.Get(&OrientationValue, Time)
449     Записывает в GeomOrientation значение OrientationValue == LeftHanded ? EUsdGeomOrientation::LeftHanded : EUsdGeomOrientation::RightHanded
453 Возвращает GeomOrientation
```

<a id="sym-791414"></a>

## UsdWrapperUtils::CheckIfForceDisabled

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 542 · function

```
void UsdWrapperUtils::CheckIfForceDisabled()
```

AST · строки 542–552

```
544 Ветка препроцессора — #if USD_FORCE_DISABLED
545   Вызывает UE_LOGF( LogUsd, Error, "The USD SDK is disabled because the executable is not forcing the ansi C allocator (you need to set 'FORCE_ANSI_ALLOCATOR=1' as a " "global definition on your project *.Target.cs file). Read the comments at the end of UnrealUSDWrapper.Build.cs for more details." )
```

<a id="sym-791415"></a>

## FSdfTimeCode::FSdfTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 555 · function

```
FSdfTimeCode::FSdfTimeCode(double InTime)
```

AST · строки 555–558

```
556 Инициализирует — : Time(InTime)
557 Пустое тело функции.
```

<a id="sym-791416"></a>

## FSdfTimeCode::operator double

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 560 · function

```
FSdfTimeCode::operator double() const
```

Границы Ctags · строки 560–563

```
562 Возвращает Time
```

<a id="sym-791417"></a>

## FSdfAssetPath::FSdfAssetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 565 · function

```
FSdfAssetPath::FSdfAssetPath(const FString & InAssetPath,const FString & InResolvedPath)
```

AST · строки 565–569

```
566 Инициализирует — : AssetPath(InAssetPath) , ResolvedPath(InResolvedPath)
568 Пустое тело функции.
```

<a id="sym-791418"></a>

## FSdfAssetPath::operator FString

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 571 · function

```
FSdfAssetPath::operator FString() const
```

Границы Ctags · строки 571–574

```
573 Возвращает AssetPath
```

<a id="sym-791419"></a>

## FQuat4h::FQuat4h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 576 · function

```
FQuat4h::FQuat4h(float InX,float InY,float InZ,float InW)
```

AST · строки 576–582

```
577 Инициализирует — : X(InX) , Y(InY) , Z(InZ) , W(InW)
581 Пустое тело функции.
```

<a id="sym-791420"></a>

## FQuat4h::FQuat4h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 584 · function

```
FQuat4h::FQuat4h(const FQuat4f & InQuat)
```

AST · строки 584–590

```
585 Инициализирует — : X(InQuat.X) , Y(InQuat.Y) , Z(InQuat.Z) , W(InQuat.W)
589 Пустое тело функции.
```

<a id="sym-791421"></a>

## FQuat4h::operator FQuat4f

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 592 · function

```
FQuat4h::operator FQuat4f() const
```

Границы Ctags · строки 592–595

```
594 Возвращает FQuat4f{X, Y, Z, W}
```

<a id="sym-791422"></a>

## FVector3h::FVector3h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 597 · function

```
FVector3h::FVector3h(float InX,float InY,float InZ)
```

AST · строки 597–602

```
598 Инициализирует — : X(InX) , Y(InY) , Z(InZ)
601 Пустое тело функции.
```

<a id="sym-791423"></a>

## FVector3h::FVector3h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 604 · function

```
FVector3h::FVector3h(const FVector3f & InVector)
```

AST · строки 604–609

```
605 Инициализирует — : X(InVector.X) , Y(InVector.Y) , Z(InVector.Z)
608 Пустое тело функции.
```

<a id="sym-791424"></a>

## FVector3h::operator FVector3f

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 611 · function

```
FVector3h::operator FVector3f() const
```

Границы Ctags · строки 611–614

```
613 Возвращает FVector3f{X, Y, Z}
```

<a id="sym-791425"></a>

## FVector4h::FVector4h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 616 · function

```
FVector4h::FVector4h(float InX,float InY,float InZ,float InW)
```

AST · строки 616–622

```
617 Инициализирует — : X(InX) , Y(InY) , Z(InZ) , W(InW)
621 Пустое тело функции.
```

<a id="sym-791426"></a>

## FVector4h::FVector4h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 624 · function

```
FVector4h::FVector4h(const FVector4f & InVector)
```

AST · строки 624–630

```
625 Инициализирует — : X(InVector.X) , Y(InVector.Y) , Z(InVector.Z) , W(InVector.W)
629 Пустое тело функции.
```

<a id="sym-791427"></a>

## FVector4h::operator FVector4f

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 632 · function

```
FVector4h::operator FVector4f() const
```

Границы Ctags · строки 632–635

```
634 Возвращает FVector4f{X, Y, Z, W}
```

<a id="sym-791428"></a>

## UnrealUSDWrapper::GetDefaultTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 638 · function

```
double UnrealUSDWrapper::GetDefaultTimeCode()
```

AST · строки 638–641

```
640 Возвращает UsdTimeCode::Default().GetValue()
```

<a id="sym-791429"></a>

## UE::UnrealUSDWrapper::Private::EnsureModuleIsLoaded

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 646 · function

```
void UE::UnrealUSDWrapper::Private::EnsureModuleIsLoaded()
```

AST · строки 646–665

```
648 Объявляет — FModuleManager& Manager = FModuleManager::Get();
650 Объявляет — const FName ModuleName = TEXT("UnrealUSDWrapper");
651 Если (!Manager.IsModuleLoaded(ModuleName))
653   Вызывает UE_LOGF( LogUsd, Log, "Attempted to call a static function from UnrealUSDWrapper before the module is actually loaded! The module will be loaded now, but not all static functions have this check. In general, please ensure an Unreal module is loaded before calling any of its static functions, for example by calling 'FModuleManager::LoadModuleChecked<IUnrealUSDWrapperModule>(\"UnrealUSDWrapper\");' beforehand." )
659   Объявляет — IModuleInterface* LoadedModule = Manager.LoadModule(ModuleName);
660   Если (!LoadedModule)
662     Вызывает UE_LOGF(LogUsd, Warning, "Failed to load the UnrealUSDWrapper module!")
```

<a id="sym-791430"></a>

## UnrealUSDWrapper::RegisterPlugins

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 668 · function

```
TArray<FString> UnrealUSDWrapper::RegisterPlugins(const FString & PathToPlugInfo)
```

Возвращает результат RegisterPlugins с аргументами TArray<FString>{PathToPlugInfo}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает RegisterPlugins(TArray<FString>{PathToPlugInfo})
```

<a id="sym-791431"></a>

## UnrealUSDWrapper::RegisterPlugins

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 673 · function

```
TArray<FString> UnrealUSDWrapper::RegisterPlugins(const TArray<FString> & PathsToPlugInfo)
```

AST · строки 673–699

```
675 Вызывает UE::UnrealUSDWrapper::Private::EnsureModuleIsLoaded()
677 Объявляет — TArray<FString> PluginNames;
679 Ветка препроцессора — #if USE_USD_SDK
680   Объявляет — FScopedUsdAllocs Allocs;
682   Объявляет — std::vector<std::string> UsdPathsToPlugInfo;
683   Вызывает UsdPathsToPlugInfo.reserve(PathsToPlugInfo.Num())
685   Перебор — for (const FString& PathToPlugInfo : PathsToPlugInfo)
687     Вызывает UsdPathsToPlugInfo.emplace_back(TCHAR_TO_UTF8(*PathToPlugInfo))
690   Объявляет — const pxr::PlugPluginPtrVector UsdPlugins = pxr::PlugRegistry::GetInstance().RegisterPlugins(UsdPathsToPlugInfo);
692   Перебор — for (const pxr::PlugPluginPtr& UsdPlugin : UsdPlugins)
694     Вызывает PluginNames.Emplace(UTF8_TO_TCHAR(UsdPlugin->GetName().c_str()))
698 Возвращает PluginNames
```

<a id="sym-791432"></a>

## UnrealUSDWrapper::GetAllSupportedFileFormats

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 701 · function

```
TArray<FString> UnrealUSDWrapper::GetAllSupportedFileFormats()
```

AST · строки 701–725

```
703 Вызывает UE::UnrealUSDWrapper::Private::EnsureModuleIsLoaded()
705 Объявляет — TArray<FString> Result;
707 Ветка препроцессора — #if USE_USD_SDK
708   Объявляет — FScopedUsdAllocs Allocs;
710   Объявляет — std::set<std::string> Extensions = pxr::SdfFileFormat::FindAllFileFormatExtensions();
711   Перебор — for (const std::string& Ext : Extensions)
714     Объявляет — pxr::SdfFileFormatConstPtr Format = pxr::SdfFileFormat::FindByExtension(Ext, pxr::SdfUsdFileFormatTokens->Target);
715     Если (Format == nullptr)
717       Переходит к следующей итерации — continue;
720     Вызывает Result.Emplace(UTF8_TO_TCHAR(Ext.c_str()))
724 Возвращает Result
```

<a id="sym-791433"></a>

## UnrealUSDWrapper::GetNativeFileFormats

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 727 · function

```
TArray<FString> UnrealUSDWrapper::GetNativeFileFormats()
```

AST · строки 727–766

```
729 Вызывает UE::UnrealUSDWrapper::Private::EnsureModuleIsLoaded()
731 Объявляет — TArray<FString> Result;
733 Ветка препроцессора — #if USE_USD_SDK
734   Объявляет — FScopedUsdAllocs Allocs;
736   Объявляет — const pxr::TfTokenVector NativeFormatIds{ pxr::SdfUsdFileFormatTokens->Id, pxr::SdfUsdaFileFormatTokens->Id, pxr::SdfUsdcFileFormatTokens->Id, pxr::SdfUsdzFileFormatTokens->Id };
743   Объявляет — std::set<std::string> FileExtensions;
745   Перебор — for (const pxr::TfToken& FormatId : NativeFormatIds)
747     Объявляет — const pxr::SdfFileFormatConstPtr Format = pxr::SdfFileFormat::FindById(FormatId);
748     Если (!Format)
750       Переходит к следующей итерации — continue;
753     Перебор — for (const std::string& FileExtension : Format->GetFileExtensions())
755       Вызывает FileExtensions.insert(FileExtension)
759   Перебор — for (const std::string& FileExtension : FileExtensions)
761     Вызывает Result.Emplace(UTF8_TO_TCHAR(FileExtension.c_str()))
765 Возвращает Result
```

<a id="sym-791434"></a>

## UnrealUSDWrapper::GetNativeFileFormats

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 768 · function

```
void UnrealUSDWrapper::GetNativeFileFormats(TArray<FString> & OutTextFormats,TArray<FString> & OutPossiblyBinaryFormats)
```

AST · строки 768–818

```
770 Вызывает UE::UnrealUSDWrapper::Private::EnsureModuleIsLoaded()
772 Ветка препроцессора — #if USE_USD_SDK
773   Объявляет — FScopedUsdAllocs Allocs;
775   Объявляет — std::set<std::string> TextExtensions;
776   Объявляет — const pxr::SdfFileFormatConstPtr TextFormat = pxr::SdfFileFormat::FindById(pxr::SdfUsdaFileFormatTokens->Id);
777   Если (TextFormat)
779     Перебор — for (const std::string& FileExtension : TextFormat->GetFileExtensions())
781       Вызывает TextExtensions.insert(FileExtension)
785   Вызывает OutTextFormats.Reset(TextExtensions.size())
786   Перебор — for (const std::string& Extension : TextExtensions)
788     Вызывает OutTextFormats.Emplace(UTF8_TO_TCHAR(Extension.c_str()))
791   Объявляет — const static std::vector<pxr::TfToken> BinaryFormatIds{ pxr::SdfUsdFileFormatTokens->Id, pxr::SdfUsdcFileFormatTokens->Id, pxr::SdfUsdzFileFormatTokens->Id };
797   Объявляет — std::set<std::string> PossiblyBinaryExtensions;
798   Перебор — for (const pxr::TfToken& FormatId : BinaryFormatIds)
800     Объявляет — const pxr::SdfFileFormatConstPtr Format = pxr::SdfFileFormat::FindById(FormatId);
801     Если (!Format)
803       Переходит к следующей итерации — continue;
806     Перебор — for (const std::string& FileExtension : Format->GetFileExtensions())
808       Вызывает PossiblyBinaryExtensions.insert(FileExtension)
812   Вызывает OutPossiblyBinaryFormats.Reset(PossiblyBinaryExtensions.size())
813   Перебор — for (const std::string& Extension : PossiblyBinaryExtensions)
815     Вызывает OutPossiblyBinaryFormats.Emplace(UTF8_TO_TCHAR(Extension.c_str()))
```

<a id="sym-791435"></a>

## UnrealUSDWrapper::AddUsdExportFileFormatDescriptions

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 820 · function

```
void UnrealUSDWrapper::AddUsdExportFileFormatDescriptions(TArray<FString> & OutFormatExtensions,TArray<FString> & OutFormatDescriptions)
```

AST · строки 820–845

```
822 Вызывает UE::UnrealUSDWrapper::Private::EnsureModuleIsLoaded()
824 Объявляет — TArray<FString> TextExtensions;
825 Объявляет — TArray<FString> PossiblyBinaryExtensions;
826 Вызывает UnrealUSDWrapper::GetNativeFileFormats(TextExtensions, PossiblyBinaryExtensions)
828 Перебор — for (const FString& Extension : PossiblyBinaryExtensions)
831   Если (Extension.Equals(TEXT("usdz")))
833     Переходит к следующей итерации — continue;
836   Вызывает OutFormatExtensions.Add(Extension)
837   Вызывает OutFormatDescriptions.Add(TEXT("Universal Scene Description binary file"))
840 Перебор — for (const FString& Extension : TextExtensions)
842   Вызывает OutFormatExtensions.Add(Extension)
843   Вызывает OutFormatDescriptions.Add(TEXT("Universal Scene Description text file"))
```

<a id="sym-791436"></a>

## UnrealUSDWrapper::AddUsdImportFileFormatDescriptions

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 847 · function

```
void UnrealUSDWrapper::AddUsdImportFileFormatDescriptions(TArray<FString> & OutFormats)
```

AST · строки 847–869

```
849 Вызывает UE::UnrealUSDWrapper::Private::EnsureModuleIsLoaded()
851 Объявляет — TArray<FString> TextExtensions;
852 Объявляет — TArray<FString> PossiblyBinaryExtensions;
853 Вызывает UnrealUSDWrapper::GetNativeFileFormats(TextExtensions, PossiblyBinaryExtensions)
861 Перебор — for (const FString& Extension : PossiblyBinaryExtensions)
863   Вызывает OutFormats.Add(FString::Printf(TEXT("%s; Universal Scene Description binary files"), *Extension))
865 Перебор — for (const FString& Extension : TextExtensions)
867   Вызывает OutFormats.Add(FString::Printf(TEXT("%s; Universal Scene Description text files"), *Extension))
```

<a id="sym-791437"></a>

## UE::UnrealUSDWrapper::Private::OpenStageImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 873 · function

```
UE::FUsdStage UE::UnrealUSDWrapper::Private::OpenStageImpl(const TCHAR * RootIdentifier,const TCHAR * SessionIdentifier,EUsdInitialLoadSet InitialLoadSet,bool bUseStageCache,const TArray<FString> * PopulationMask,bool bForceReloadLayersFromDisk)
```

AST · строки 873–973

```
882 Если (!RootIdentifier || FCString::Strlen(RootIdentifier) == 0)
884   Возвращает UE::FUsdStage()
887 Ветка препроцессора — #if USE_USD_SDK
888   Объявляет — FScopedUsdAllocs UsdAllocs;
890   Объявляет — pxr::SdfLayerHandleSet LoadedLayers = pxr::SdfLayer::GetLoadedLayers();
891   Объявляет — pxr::UsdStageRefPtr Stage;
893   Объявляет — TOptional<pxr::UsdStageCacheContext> StageCacheContext;
894   Если (bUseStageCache)
896     Вызывает StageCacheContext.Emplace(pxr::UsdUtilsStageCache::Get())
899   Объявляет — pxr::UsdStagePopulationMask Mask;
900   Если (PopulationMask)
903     Вызывает ensure(bUseStageCache == false)
905     Перебор — for (const FString& AllowedPrimPath : *PopulationMask)
907       Вызывает Mask.Add(pxr::SdfPath{TCHAR_TO_UTF8(*AllowedPrimPath)})
911   Операция — static_assert((int)pxr::UsdStage::InitialLoadSet::LoadAll == (int)EUsdInitialLoadSet::LoadAll);
912   Операция — static_assert((int)pxr::UsdStage::InitialLoadSet::LoadNone == (int)EUsdInitialLoadSet::LoadNone);
913   Объявляет — pxr::UsdStage::InitialLoadSet LoadSet = static_cast<pxr::UsdStage::InitialLoadSet>(InitialLoadSet);
915   Объявляет — FString RootIdentifierStr = FString{RootIdentifier};
916   Объявляет — FString SessionIdentifierStr = FString{SessionIdentifier};
918   Вызывает RootIdentifierStr.RemoveFromStart(UnrealIdentifiers::IdentifierPrefix)
919   Вызывает SessionIdentifierStr.RemoveFromStart(UnrealIdentifiers::IdentifierPrefix)
921   Объявляет — pxr::SdfLayerRefPtr RootLayer = pxr::SdfLayer::FindOrOpen(TCHAR_TO_UTF8(*RootIdentifierStr));
922   Объявляет — pxr::SdfLayerRefPtr SessionLayer = pxr::SdfLayer::FindOrOpen(TCHAR_TO_UTF8(*SessionIdentifierStr));
923   Если (RootLayer)
925     Если (PopulationMask)
930       Если (SessionLayer)
932         Записывает в Stage значение pxr::UsdStage::OpenMasked(RootLayer, SessionLayer, Mask, LoadSet)
934       Иначе
936         Записывает в Stage значение pxr::UsdStage::OpenMasked(RootLayer, Mask, LoadSet)
939     Иначе
941       Если (SessionLayer)
943         Записывает в Stage значение pxr::UsdStage::Open(RootLayer, SessionLayer, LoadSet)
945       Иначе
947         Записывает в Stage значение pxr::UsdStage::Open(RootLayer, LoadSet)
952   Если (bForceReloadLayersFromDisk && Stage)
958     Объявляет — pxr::SdfLayerHandleVector StageLayers = Stage->GetUsedLayers();
959     Перебор — for (pxr::SdfLayerHandle StageLayer : StageLayers)
961       Если (LoadedLayers.count(StageLayer) > 0)
963         Вызывает StageLayer->Reload()
968   Возвращает UE::FUsdStage(Stage)
969   Ветка препроцессора — #else
970     Вызывает UsdWrapperUtils::CheckIfForceDisabled()
971     Возвращает UE::FUsdStage()
```

<a id="sym-791438"></a>

## UnrealUSDWrapper::OpenStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 976 · function

```
UE::FUsdStage UnrealUSDWrapper::OpenStage(const TCHAR * Identifier,EUsdInitialLoadSet InitialLoadSet,bool bUseStageCache,bool bForceReloadLayersFromDisk)
```

AST · строки 976–993

```
983 Объявляет — const TArray<FString>* PopulationMask = nullptr;
984 Объявляет — const TCHAR* SessionIdentifier = nullptr;
985 Возвращает UE::UnrealUSDWrapper::Private::OpenStageImpl( Identifier, SessionIdentifier, InitialLoadSet, bUseStageCache, nullptr, bForceReloadLayersFromDisk )
```

<a id="sym-791439"></a>

## UnrealUSDWrapper::OpenStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 995 · function

```
UE::FUsdStage UnrealUSDWrapper::OpenStage(UE::FSdfLayer RootLayer,UE::FSdfLayer SessionLayer,EUsdInitialLoadSet InitialLoadSet,bool bUseStageCache,bool bForceReloadLayersFromDisk)
```

AST · строки 995–1018

```
1003 Если (!RootLayer)
1005   Возвращает {}
1008 Объявляет — const TArray<FString>* PopulationMask = nullptr;
1009 Объявляет — const TCHAR* SessionIdentifier = nullptr;
1010 Возвращает UE::UnrealUSDWrapper::Private::OpenStageImpl( *RootLayer.GetIdentifier(), SessionLayer ? *SessionLayer.GetIdentifier() : nullptr, InitialLoadSet, bUseStageCache, nullptr, bForceReloadLayersFromDisk )
```

<a id="sym-791440"></a>

## UnrealUSDWrapper::OpenMaskedStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1020 · function

```
UE::FUsdStage UnrealUSDWrapper::OpenMaskedStage(const TCHAR * Identifier,EUsdInitialLoadSet InitialLoadSet,const TArray<FString> & PopulationMask,bool bForceReloadLayersFromDisk)
```

AST · строки 1020–1037

```
1027 Объявляет — const bool bUseStageCache = false;
1028 Объявляет — const TCHAR* SessionIdentifier = nullptr;
1029 Возвращает UE::UnrealUSDWrapper::Private::OpenStageImpl( Identifier, SessionIdentifier, InitialLoadSet, bUseStageCache, &PopulationMask, bForceReloadLayersFromDisk )
```

<a id="sym-791441"></a>

## UnrealUSDWrapper::OpenMaskedStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1039 · function

```
UE::FUsdStage UnrealUSDWrapper::OpenMaskedStage(UE::FSdfLayer RootLayer,UE::FSdfLayer SessionLayer,EUsdInitialLoadSet InitialLoadSet,const TArray<FString> & PopulationMask,bool bForceReloadLayersFromDisk)
```

AST · строки 1039–1062

```
1047 Если (!RootLayer)
1049   Возвращает {}
1052 Объявляет — const bool bUseStageCache = false;
1053 Объявляет — const TCHAR* SessionIdentifier = nullptr;
1054 Возвращает UE::UnrealUSDWrapper::Private::OpenStageImpl( *RootLayer.GetIdentifier(), SessionLayer ? *SessionLayer.GetIdentifier() : nullptr, InitialLoadSet, bUseStageCache, &PopulationMask, bForceReloadLayersFromDisk )
```

<a id="sym-791442"></a>

## UnrealUSDWrapper::NewStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1064 · function

```
UE::FUsdStage UnrealUSDWrapper::NewStage(const TCHAR * FilePath)
```

AST · строки 1064–1080

```
1066 Ветка препроцессора — #if USE_USD_SDK
1067   Объявляет — FScopedUsdAllocs UsdAllocs;
1069   Объявляет — UE::FUsdStage UsdStage(pxr::UsdStage::CreateNew(TCHAR_TO_UTF8(FilePath)));
1070   Если (UsdStage)
1072     Вызывает pxr::UsdGeomSetStageUpAxis(UsdStage, pxr::UsdGeomTokens->z)
1075   Возвращает UsdStage
1076   Ветка препроцессора — #else
1077     Вызывает UsdWrapperUtils::CheckIfForceDisabled()
1078     Возвращает UE::FUsdStage()
```

<a id="sym-791443"></a>

## UnrealUSDWrapper::NewStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1082 · function

```
UE::FUsdStage UnrealUSDWrapper::NewStage()
```

AST · строки 1082–1098

```
1084 Ветка препроцессора — #if USE_USD_SDK
1085   Объявляет — FScopedUsdAllocs UsdAllocs;
1087   Объявляет — UE::FUsdStage UsdStage(pxr::UsdStage::CreateInMemory());
1088   Если (UsdStage)
1090     Вызывает pxr::UsdGeomSetStageUpAxis(UsdStage, pxr::UsdGeomTokens->z)
1093   Возвращает UsdStage
1094   Ветка препроцессора — #else
1095     Вызывает UsdWrapperUtils::CheckIfForceDisabled()
1096     Возвращает UE::FUsdStage()
```

<a id="sym-791444"></a>

## UnrealUSDWrapper::GetClipboardStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1100 · function

```
UE::FUsdStage UnrealUSDWrapper::GetClipboardStage(bool bCreateIfNeeded)
```

AST · строки 1100–1118

```
1102 Объявляет — static UE::FUsdStage ClipboardStage;
1104 Ветка препроцессора — #if USE_USD_SDK
1105   Объявляет — FScopedUsdAllocs UsdAllocs;
1107   Если (!ClipboardStage && bCreateIfNeeded)
1110     Объявляет — pxr::UsdStageCacheContext StageCacheContext{pxr::UsdUtilsStageCache::Get()};
1111     Записывает в ClipboardStage значение UE::FUsdStage{pxr::UsdStage::CreateInMemory(TCHAR_TO_UTF8(TEXT("unreal_clipboard_layer")))}
1113     Вызывает pxr::UsdGeomSetStageUpAxis(ClipboardStage, pxr::UsdGeomTokens->z)
1117 Возвращает ClipboardStage
```

<a id="sym-791445"></a>

## UnrealUSDWrapper::GetAllStagesFromCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1120 · function

```
TArray<UE::FUsdStage> UnrealUSDWrapper::GetAllStagesFromCache()
```

AST · строки 1120–1134

```
1122 Объявляет — TArray<UE::FUsdStage> StagesInCache;
1124 Ветка препроцессора — #if USE_USD_SDK
1125   Объявляет — FScopedUsdAllocs UsdAllocs;
1127   Перебор — for (const pxr::UsdStageRefPtr& StageInCache : pxr::UsdUtilsStageCache::Get().GetAllStages())
1129     Вызывает StagesInCache.Emplace(StageInCache)
1133 Возвращает StagesInCache
```

<a id="sym-791446"></a>

## UnrealUSDWrapper::EraseStageFromCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1136 · function

```
void UnrealUSDWrapper::EraseStageFromCache(const UE::FUsdStage & Stage)
```

AST · строки 1136–1141

```
1138 Ветка препроцессора — #if USE_USD_SDK
1139   Вызывает pxr::UsdUtilsStageCache::Get().Erase(Stage)
```

<a id="sym-791447"></a>

## UnrealUSDWrapper::SetDefaultResolverDefaultSearchPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1143 · function

```
void UnrealUSDWrapper::SetDefaultResolverDefaultSearchPath(const TArray<FDirectoryPath> & SearchPath)
```

AST · строки 1143–1158

```
1145 Ветка препроцессора — #if USE_USD_SDK
1146   Объявляет — FScopedUsdAllocs UsdAllocs;
1148   Объявляет — std::vector<std::string> DefaultResolverSearchPath;
1149   Вызывает DefaultResolverSearchPath.reserve(SearchPath.Num())
1151   Перебор — for (const FDirectoryPath& Directory : SearchPath)
1153     Вызывает DefaultResolverSearchPath.push_back(TCHAR_TO_UTF8(*Directory.Path))
1156   Вызывает pxr::ArDefaultResolver::SetDefaultSearchPath(DefaultResolverSearchPath)
```

<a id="sym-791448"></a>

## UnrealUSDWrapper::SetupDiagnosticDelegate

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1161 · function

```
void UnrealUSDWrapper::SetupDiagnosticDelegate()
```

AST · строки 1161–1163

```
1162 Пустое тело функции.
```

<a id="sym-791449"></a>

## UnrealUSDWrapper::ClearDiagnosticDelegate

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1166 · function

```
void UnrealUSDWrapper::ClearDiagnosticDelegate()
```

AST · строки 1166–1168

```
1167 Пустое тело функции.
```

<a id="sym-791450"></a>

## FMemory_Malloc

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1172 · prototype

```
void * FMemory_Malloc(size_t Size,size_t Alignment)
```

Комментарий исходника

```
Memory wrapper is declared in ModuleBoilerPlate.h
Needed for FMemory::Malloc to fit the signature of std::malloc
```

<a id="sym-791451"></a>

## FMemory_Free

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1174 · prototype

```
void FMemory_Free(void * Data)
```

Комментарий исходника

```
Needed for FMemory::Free to fit the signature of std::free
```

<a id="sym-791452"></a>

## FUnrealUSDWrapperModule::StartupModule

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1179 · function

```
void FUnrealUSDWrapperModule::StartupModule()
```

AST · строки 1179–1345

```
1181 Ветка препроцессора — #if USE_USD_SDK
1182   Вызывает LLM_SCOPE_BYTAG(Usd)
1184   Ветка препроцессора — #if PLATFORM_WINDOWS
1185     Ветка препроцессора — #if !USE_USD_MEMORY_MANAGER
1187       Вызывает pxr::MemoryOverloads::RegisterMallocFree(FMemory_Malloc, FMemory_Free)
1192   Объявляет — FString UsdPluginsPath = FPaths::Combine(TEXT(".."), TEXT("ThirdParty"), TEXT("USD"), TEXT("UsdResources"));
1193   Записывает в UsdPluginsPath значение FPaths::ConvertRelativePathToFull(UsdPluginsPath)
1194   Ветка препроцессора — #if PLATFORM_WINDOWS
1195     Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
1196       Обновляет UsdPluginsPath операцией /= с FPaths::Combine(TEXT("Win64"), TEXT("Arm64"), TEXT("plugins"))
1197       Ветка препроцессора — #else
1198         Обновляет UsdPluginsPath операцией /= с FPaths::Combine(TEXT("Win64"), TEXT("X64"), TEXT("plugins"))
1200     Ветка препроцессора — #elif PLATFORM_LINUX
1201       Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
1202         Обновляет UsdPluginsPath операцией /= с FPaths::Combine(TEXT("Linux"), TEXT("Arm64"), TEXT("plugins"))
1203         Ветка препроцессора — #else
1204           Обновляет UsdPluginsPath операцией /= с FPaths::Combine(TEXT("Linux"), TEXT("X64"), TEXT("plugins"))
1206       Ветка препроцессора — #elif PLATFORM_MAC
1207         Обновляет UsdPluginsPath операцией /= с FPaths::Combine(TEXT("Mac"), TEXT("plugins"))
1210   Ветка препроцессора — #ifdef USE_LIBRARIES_FROM_PLUGIN_FOLDER
1212     Объявляет — FString TargetDllFolder = FPaths::Combine( IPluginManager::Get().FindPlugin(TEXT("USDCore"))->GetBaseDir(), TEXT("Source"), TEXT("ThirdParty"), TEXT("USD") );
1219     Ветка препроцессора — #if PLATFORM_WINDOWS
1222       Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
1223         Обновляет TargetDllFolder операцией /= с FPaths::Combine(TEXT("VS2015"), TEXT("ARM64"), TEXT("bin"))
1224         Ветка препроцессора — #else
1225           Обновляет TargetDllFolder операцией /= с FPaths::Combine(TEXT("VS2015"), TEXT("x64"), TEXT("bin"))
1227       Ветка препроцессора — #elif PLATFORM_LINUX
1228         Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
1229           Обновляет TargetDllFolder операцией /= с FPaths::Combine(TEXT("Unix"), TEXT("aarch64-unknown-linux-gnueabi"), TEXT("lib"))
1230           Ветка препроцессора — #else
1231             Обновляет TargetDllFolder операцией /= с FPaths::Combine(TEXT("Unix"), TEXT("x86_64-unknown-linux-gnu"), TEXT("lib"))
1233         Ветка препроцессора — #elif PLATFORM_MAC
1234           Обновляет TargetDllFolder операцией /= с FPaths::Combine(TEXT("Mac"), TEXT("lib"))
1237     Ветка препроцессора — #else
1238       Объявляет — FString TargetDllFolder = FPlatformProcess::ExecutablePath();
1239       Вызывает FPaths::NormalizeFilename(TargetDllFolder)
1240       Записывает в TargetDllFolder значение FPaths::GetPath(TargetDllFolder)
1244   Объявляет — FString MaterialXStdDataLibsPath = FPaths::Combine( FPaths::EngineDir(), TEXT("Binaries"), TEXT("ThirdParty"), TEXT("MaterialX"), TEXT("libraries") );
1251   Записывает в MaterialXStdDataLibsPath значение FPaths::ConvertRelativePathToFull(MaterialXStdDataLibsPath)
1252   Если (FPaths::DirectoryExists(MaterialXStdDataLibsPath))
1254     Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("PXR_MTLX_STDLIB_SEARCH_PATHS"), *MaterialXStdDataLibsPath)
1258   Вызывает IUsdClassesModule::UpdatePlugInfoFiles(UsdPluginsPath, TargetDllFolder)
1260   Объявляет — UUsdProjectSettings* ProjectSettings = GetMutableDefault<UUsdProjectSettings>();
1263   Объявляет — TArray<FString> PluginDirectories;
1264   Вызывает PluginDirectories.Add(UsdPluginsPath)
1265   Перебор — for (const FDirectoryPath& Directory : ProjectSettings->AdditionalPluginDirectories)
1267     Если (!Directory.Path.IsEmpty())
1274       Объявляет — FString PluginDirPath = Directory.Path;
1275       Если (FPaths::IsRelative(PluginDirPath))
1277         Записывает в PluginDirPath значение FPaths::Combine(FPaths::ProjectContentDir(), PluginDirPath)
1278         Записывает в PluginDirPath значение FPaths::ConvertRelativePathToFull(PluginDirPath)
1280       Вызывает FPaths::NormalizeDirectoryName(PluginDirPath)
1281       Вызывает FPaths::CollapseRelativeDirectories(PluginDirPath)
1282       Вызывает PluginDirectories.Add(PluginDirPath)
1287   Объявляет — FScopedUsdAllocs UsdAllocs;
1289   Объявляет — std::vector<std::string> UsdPluginDirectories;
1290   Вызывает UsdPluginDirectories.reserve(PluginDirectories.Num())
1292   Перебор — for (const FString& Dir : PluginDirectories)
1294     Вызывает UsdPluginDirectories.push_back(TCHAR_TO_UTF8(*Dir))
1297   Вызывает PlugRegistry::GetInstance().RegisterPlugins(UsdPluginDirectories)
1301   Объявляет — TArray<FDirectoryPath> SearchPath = ProjectSettings->DefaultResolverSearchPath;
1303   Объявляет — FString ArSearchPathEnvVar = FPlatformMisc::GetEnvironmentVariable(TEXT("PXR_AR_DEFAULT_SEARCH_PATH"));
1304   Если (!ArSearchPathEnvVar.IsEmpty())
1306     Объявляет — TArray<FString> SearchPaths;
1307     Вызывает ArSearchPathEnvVar.ParseIntoArray(SearchPaths, FPlatformMisc::GetPathVarDelimiter())
1308     Вызывает SearchPath.Append(SearchPaths)
1311   Вызывает UnrealUSDWrapper::SetDefaultResolverDefaultSearchPath(SearchPath)
1315 Ветка препроцессора — #if USE_USD_MEMORY_MANAGER
1316   Вызывает FUsdMemoryManager::Initialize()
1319 Вызывает UsdUnreal::MaterialUtils::RegisterRenderContext(UnrealIdentifiers::UniversalRenderContext)
1320 Вызывает UsdUnreal::MaterialUtils::RegisterRenderContext(UnrealIdentifiers::UnrealRenderContext)
1322 Ветка препроцессора — #if WITH_EDITOR
1324   Цикл — for (TFieldIterator<FProperty> PropertyIterator(UUsdReferenceOptions::StaticClass()); PropertyIterator; ++PropertyIterator)
1326     Объявляет — FProperty* Property = *PropertyIterator;
1327     Если (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UUsdReferenceOptions, TargetFile))
1329       Объявляет — TArray<FString> SupportedExtensions = UnrealUSDWrapper::GetAllSupportedFileFormats();
1330       Если (SupportedExtensions.Num() > 0)
1333         Объявляет — FString JoinedWithSemicolon = FString::Join(SupportedExtensions, TEXT(";*."));
1334         Объявляет — FString JoinedWithComma = FString::Join(SupportedExtensions, TEXT(", *."));
1336         Вызывает Property->SetMetaData( TEXT("FilePathFilter"), FString::Printf(TEXT("Universal Scene Description files (*.%s)|*.%s"), *JoinedWithComma, *JoinedWithSemicolon) )
1341       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-791453"></a>

## FUnrealUSDWrapperModule::ShutdownModule

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1347 · function

```
void FUnrealUSDWrapperModule::ShutdownModule()
```

AST · строки 1347–1355

```
1349 Вызывает UsdUnreal::MaterialUtils::UnregisterRenderContext(UnrealIdentifiers::UniversalRenderContext)
1350 Вызывает UsdUnreal::MaterialUtils::UnregisterRenderContext(UnrealIdentifiers::UnrealRenderContext)
1352 Ветка препроцессора — #if USE_USD_MEMORY_MANAGER
1353   Вызывает FUsdMemoryManager::Shutdown()
```

<a id="sym-791454"></a>

## IMPLEMENT_MODULE_USD

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UnrealUSDWrapper.cpp, строка 1358 · prototype

```
IMPLEMENT_MODULE_USD(FUnrealUSDWrapperModule,UnrealUSDWrapper)
```

[Одноимённые определения макроса](macros.md#macro-657)

<a id="sym-791455"></a>

## UE::Internal::FPcpLayerStackImpl::FPcpLayerStackImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 23 · prototype

```
UE::Internal::FPcpLayerStackImpl::FPcpLayerStackImpl()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791456"></a>

## UE::Internal::FPcpLayerStackImpl::FPcpLayerStackImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 30 · function

```
UE::Internal::FPcpLayerStackImpl::FPcpLayerStackImpl(const pxr::PcpLayerStackRefPtr & InPcpLayerStack)
```

AST · строки 30–36

```
31 Инициализирует — : PxrPcpLayerStack(InPcpLayerStack)
33 Ветка препроцессора — #if ENABLE_USD_DEBUG_PATH
34   Записывает в DebugIdentifier значение FPcpLayerStackIdentifier{(*PxrPcpLayerStack)->GetIdentifier()}
```

<a id="sym-791457"></a>

## UE::Internal::FPcpLayerStackImpl::FPcpLayerStackImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 38 · function

```
UE::Internal::FPcpLayerStackImpl::FPcpLayerStackImpl(pxr::PcpLayerStackRefPtr && InPcpLayerStack)
```

AST · строки 38–44

```
39 Инициализирует — : PxrPcpLayerStack(MoveTemp(InPcpLayerStack))
41 Ветка препроцессора — #if ENABLE_USD_DEBUG_PATH
42   Записывает в DebugIdentifier значение FPcpLayerStackIdentifier{(*PxrPcpLayerStack)->GetIdentifier()}
```

<a id="sym-791458"></a>

## UE::FPcpLayerStack::FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 54 · function

```
UE::FPcpLayerStack::FPcpLayerStack()
```

AST · строки 54–58

```
56 Объявляет — FScopedUnrealAllocs UnrealAllocs;
57 Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackImpl>()
```

<a id="sym-791459"></a>

## UE::FPcpLayerStack::FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 60 · function

```
UE::FPcpLayerStack::FPcpLayerStack(const FPcpLayerStack & Other)
```

AST · строки 60–66

```
62 Ветка препроцессора — #if USE_USD_SDK
63   Объявляет — FScopedUnrealAllocs UnrealAllocs;
64   Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackImpl>(Other.Impl->PxrPcpLayerStack.Get())
```

<a id="sym-791460"></a>

## UE::FPcpLayerStack::FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 68 · prototype

```
UE::FPcpLayerStack::FPcpLayerStack(FPcpLayerStack && Other)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791461"></a>

## UE::FPcpLayerStack::~FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 70 · function

```
UE::FPcpLayerStack::~FPcpLayerStack()
```

AST · строки 70–74

```
72 Объявляет — FScopedUnrealAllocs UnrealAllocs;
73 Вызывает Impl.Reset()
```

<a id="sym-791462"></a>

## UE::FPcpLayerStack::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 76 · function

```
FPcpLayerStack & UE::FPcpLayerStack::operator =(const FPcpLayerStack & Other)
```

Границы Ctags · строки 76–83

```
78 Ветка препроцессора — #if USE_USD_SDK
79   Объявляет — FScopedUnrealAllocs UnrealAllocs;
80   Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackImpl>(Other.Impl->PxrPcpLayerStack.Get())
82 Возвращает *this
```

<a id="sym-791463"></a>

## UE::FPcpLayerStack::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 85 · function

```
FPcpLayerStack & UE::FPcpLayerStack::operator =(FPcpLayerStack && Other)
```

Границы Ctags · строки 85–91

```
87 Объявляет — FScopedUnrealAllocs UnrealAllocs;
88 Записывает в Impl значение MoveTemp(Other.Impl)
90 Возвращает *this
```

<a id="sym-791464"></a>

## UE::FPcpLayerStack::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 93 · function

```
bool UE::FPcpLayerStack::operator ==(const FPcpLayerStack & Other) const
```

AST · строки 93–100

```
95 Ветка препроцессора — #if USE_USD_SDK
96   Возвращает Impl->PxrPcpLayerStack.Get() == Other.Impl->PxrPcpLayerStack.Get()
97   Ветка препроцессора — #else
98     Возвращает false
```

<a id="sym-791465"></a>

## UE::FPcpLayerStack::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 102 · function

```
bool UE::FPcpLayerStack::operator !=(const FPcpLayerStack & Other) const
```

AST · строки 102–105

```
104 Возвращает !(*this == Other)
```

<a id="sym-791466"></a>

## UE::FPcpLayerStack::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 107 · function

```
UE::FPcpLayerStack::operator bool() const
```

Границы Ctags · строки 107–114

```
109 Ветка препроцессора — #if USE_USD_SDK
110   Возвращает static_cast<bool>(Impl->PxrPcpLayerStack)
111   Ветка препроцессора — #else
112     Возвращает false
```

<a id="sym-791467"></a>

## UE::FPcpLayerStack::FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 117 · function

```
UE::FPcpLayerStack::FPcpLayerStack(const pxr::PcpLayerStackRefPtr & InPcpLayerStack)
```

AST · строки 117–121

```
119 Объявляет — FScopedUnrealAllocs UnrealAllocs;
120 Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackImpl>(InPcpLayerStack)
```

<a id="sym-791468"></a>

## UE::FPcpLayerStack::FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 123 · function

```
UE::FPcpLayerStack::FPcpLayerStack(pxr::PcpLayerStackRefPtr && InPcpLayerStack)
```

AST · строки 123–127

```
125 Объявляет — FScopedUnrealAllocs UnrealAllocs;
126 Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackImpl>(MoveTemp(InPcpLayerStack))
```

<a id="sym-791469"></a>

## UE::FPcpLayerStack::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 129 · function

```
FPcpLayerStack & UE::FPcpLayerStack::operator =(const pxr::PcpLayerStackRefPtr & InPcpLayerStack)
```

Границы Ctags · строки 129–134

```
131 Объявляет — FScopedUnrealAllocs UnrealAllocs;
132 Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackImpl>(InPcpLayerStack)
133 Возвращает *this
```

<a id="sym-791470"></a>

## UE::FPcpLayerStack::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 136 · function

```
FPcpLayerStack & UE::FPcpLayerStack::operator =(pxr::PcpLayerStackRefPtr && InPcpLayerStack)
```

Границы Ctags · строки 136–141

```
138 Объявляет — FScopedUnrealAllocs UnrealAllocs;
139 Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackImpl>(MoveTemp(InPcpLayerStack))
140 Возвращает *this
```

<a id="sym-791471"></a>

## UE::FPcpLayerStack::operator pxr::PcpLayerStackRefPtr&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 143 · function

```
UE::FPcpLayerStack::operator pxr::PcpLayerStackRefPtr&()
```

Возвращает результат Impl->PxrPcpLayerStack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143–146

```
145 Возвращает Impl->PxrPcpLayerStack.Get()
```

<a id="sym-791472"></a>

## UE::FPcpLayerStack::operator const pxr::PcpLayerStackRefPtr&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 148 · function

```
UE::FPcpLayerStack::operator const pxr::PcpLayerStackRefPtr&() const
```

Возвращает результат Impl->PxrPcpLayerStack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–151

```
150 Возвращает Impl->PxrPcpLayerStack.Get()
```

<a id="sym-791473"></a>

## UE::FPcpLayerStack::GetIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 154 · function

```
FPcpLayerStackIdentifier UE::FPcpLayerStack::GetIdentifier() const
```

AST · строки 154–161

```
156 Объявляет — FPcpLayerStackIdentifier Result;
157 Ветка препроцессора — #if USE_USD_SDK
158   Записывает в Result значение FPcpLayerStackIdentifier{Impl->PxrPcpLayerStack.Get()->GetIdentifier()}
160 Возвращает Result
```

<a id="sym-791474"></a>

## UE::FPcpLayerStack::GetLayers

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 163 · function

```
TArray<FSdfLayer> UE::FPcpLayerStack::GetLayers() const
```

AST · строки 163–176

```
165 Объявляет — TArray<FSdfLayer> Result;
166 Ветка препроцессора — #if USE_USD_SDK
167   Объявляет — TUsdStore<std::vector<pxr::SdfLayerRefPtr>> Layers = Impl->PxrPcpLayerStack.Get()->GetLayers();
168   Вызывает Result.Reserve(Layers->size())
170   Перебор — for (const pxr::SdfLayerRefPtr& SdfLayer : *Layers)
172     Вызывает Result.Add(FSdfLayer{SdfLayer})
175 Возвращает Result
```

<a id="sym-791475"></a>

## UE::FPcpLayerStack::GetLayerOffsetForLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 178 · function

```
FSdfLayerOffset UE::FPcpLayerStack::GetLayerOffsetForLayer(const FSdfLayer & Layer) const
```

AST · строки 178–189

```
180 Объявляет — FSdfLayerOffset Result;
181 Ветка препроцессора — #if USE_USD_SDK
182   Если (const pxr::SdfLayerOffset* UsdOffest = Impl->PxrPcpLayerStack.Get()->GetLayerOffsetForLayer(pxr::SdfLayerRefPtr{Layer}))
184     Записывает в Result.Offset значение UsdOffest->GetOffset()
185     Записывает в Result.Scale значение UsdOffest->GetScale()
188 Возвращает Result
```

<a id="sym-791476"></a>

## UE::FPcpLayerStack::GetLayerOffsetForLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 191 · function

```
FSdfLayerOffset UE::FPcpLayerStack::GetLayerOffsetForLayer(const FSdfLayerWeak & Layer) const
```

AST · строки 191–202

```
193 Объявляет — FSdfLayerOffset Result;
194 Ветка препроцессора — #if USE_USD_SDK
195   Если (const pxr::SdfLayerOffset* UsdOffest = Impl->PxrPcpLayerStack.Get()->GetLayerOffsetForLayer(pxr::SdfLayerHandle{Layer}))
197     Записывает в Result.Offset значение UsdOffest->GetOffset()
198     Записывает в Result.Scale значение UsdOffest->GetScale()
201 Возвращает Result
```

<a id="sym-791477"></a>

## UE::FPcpLayerStack::HasLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 204 · function

```
bool UE::FPcpLayerStack::HasLayer(const FSdfLayer & Layer) const
```

AST · строки 204–211

```
206 Ветка препроцессора — #if USE_USD_SDK
207   Возвращает Impl->PxrPcpLayerStack.Get()->HasLayer(pxr::SdfLayerRefPtr{Layer})
208   Ветка препроцессора — #else
209     Возвращает false
```

<a id="sym-791478"></a>

## UE::FPcpLayerStack::HasLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStack.cpp, строка 213 · function

```
bool UE::FPcpLayerStack::HasLayer(const FSdfLayerWeak & Layer) const
```

AST · строки 213–220

```
215 Ветка препроцессора — #if USE_USD_SDK
216   Возвращает Impl->PxrPcpLayerStack.Get()->HasLayer(pxr::SdfLayerHandle{Layer})
217   Ветка препроцессора — #else
218     Возвращает false
```

<a id="sym-791479"></a>

## UE::Internal::FPcpLayerStackIdentifierImpl::FPcpLayerStackIdentifierImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 21 · prototype

```
UE::Internal::FPcpLayerStackIdentifierImpl::FPcpLayerStackIdentifierImpl()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791480"></a>

## UE::Internal::FPcpLayerStackIdentifierImpl::FPcpLayerStackIdentifierImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 29 · function

```
UE::Internal::FPcpLayerStackIdentifierImpl::FPcpLayerStackIdentifierImpl(const pxr::PcpLayerStackIdentifier & InPcpLayerStackIdentifier)
```

AST · строки 29–42

```
30 Инициализирует — : PxrPcpLayerStackIdentifier(InPcpLayerStackIdentifier)
32 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
33   Если (PxrPcpLayerStackIdentifier->rootLayer)
35     Записывает в DebugRootLayerIdentifier значение FString{UTF8_TO_TCHAR(PxrPcpLayerStackIdentifier->rootLayer->GetIdentifier().c_str())}
37   Если (PxrPcpLayerStackIdentifier->sessionLayer)
39     Записывает в DebugSessionLayerIdentifier значение FString{UTF8_TO_TCHAR(PxrPcpLayerStackIdentifier->sessionLayer->GetIdentifier().c_str())}
```

<a id="sym-791481"></a>

## UE::Internal::FPcpLayerStackIdentifierImpl::FPcpLayerStackIdentifierImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 44 · function

```
UE::Internal::FPcpLayerStackIdentifierImpl::FPcpLayerStackIdentifierImpl(pxr::PcpLayerStackIdentifier && InPcpLayerStackIdentifier)
```

AST · строки 44–57

```
45 Инициализирует — : PxrPcpLayerStackIdentifier(MoveTemp(InPcpLayerStackIdentifier))
47 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
48   Если (PxrPcpLayerStackIdentifier->rootLayer)
50     Записывает в DebugRootLayerIdentifier значение FString{UTF8_TO_TCHAR(PxrPcpLayerStackIdentifier->rootLayer->GetIdentifier().c_str())}
52   Если (PxrPcpLayerStackIdentifier->sessionLayer)
54     Записывает в DebugSessionLayerIdentifier значение FString{UTF8_TO_TCHAR(PxrPcpLayerStackIdentifier->sessionLayer->GetIdentifier().c_str())}
```

<a id="sym-791482"></a>

## UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 67 · function

```
UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier()
```

AST · строки 67–71

```
69 Объявляет — FScopedUnrealAllocs UnrealAllocs;
70 Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackIdentifierImpl>()
```

<a id="sym-791483"></a>

## UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 73 · function

```
UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier(const FPcpLayerStackIdentifier & Other)
```

AST · строки 73–79

```
75 Ветка препроцессора — #if USE_USD_SDK
76   Объявляет — FScopedUnrealAllocs UnrealAllocs;
77   Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackIdentifierImpl>(Other.Impl->PxrPcpLayerStackIdentifier.Get())
```

<a id="sym-791484"></a>

## UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 81 · prototype

```
UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier(FPcpLayerStackIdentifier && Other)
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791485"></a>

## UE::FPcpLayerStackIdentifier::~FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 83 · function

```
UE::FPcpLayerStackIdentifier::~FPcpLayerStackIdentifier()
```

AST · строки 83–87

```
85 Объявляет — FScopedUnrealAllocs UnrealAllocs;
86 Вызывает Impl.Reset()
```

<a id="sym-791486"></a>

## UE::FPcpLayerStackIdentifier::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 89 · function

```
FPcpLayerStackIdentifier & UE::FPcpLayerStackIdentifier::operator =(const FPcpLayerStackIdentifier & Other)
```

Границы Ctags · строки 89–96

```
91 Ветка препроцессора — #if USE_USD_SDK
92   Объявляет — FScopedUnrealAllocs UnrealAllocs;
93   Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackIdentifierImpl>(Other.Impl->PxrPcpLayerStackIdentifier.Get())
95 Возвращает *this
```

<a id="sym-791487"></a>

## UE::FPcpLayerStackIdentifier::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 98 · function

```
FPcpLayerStackIdentifier & UE::FPcpLayerStackIdentifier::operator =(FPcpLayerStackIdentifier && Other)
```

Границы Ctags · строки 98–104

```
100 Объявляет — FScopedUnrealAllocs UnrealAllocs;
101 Записывает в Impl значение MoveTemp(Other.Impl)
103 Возвращает *this
```

<a id="sym-791488"></a>

## UE::FPcpLayerStackIdentifier::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 106 · function

```
bool UE::FPcpLayerStackIdentifier::operator ==(const FPcpLayerStackIdentifier & Other) const
```

AST · строки 106–113

```
108 Ветка препроцессора — #if USE_USD_SDK
109   Возвращает Impl->PxrPcpLayerStackIdentifier.Get() == Other.Impl->PxrPcpLayerStackIdentifier.Get()
110   Ветка препроцессора — #else
111     Возвращает false
```

<a id="sym-791489"></a>

## UE::FPcpLayerStackIdentifier::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 115 · function

```
bool UE::FPcpLayerStackIdentifier::operator !=(const FPcpLayerStackIdentifier & Other) const
```

AST · строки 115–118

```
117 Возвращает !(*this == Other)
```

<a id="sym-791490"></a>

## UE::FPcpLayerStackIdentifier::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 120 · function

```
UE::FPcpLayerStackIdentifier::operator bool() const
```

Границы Ctags · строки 120–127

```
122 Ветка препроцессора — #if USE_USD_SDK
123   Возвращает static_cast<bool>(Impl->PxrPcpLayerStackIdentifier)
124   Ветка препроцессора — #else
125     Возвращает false
```

<a id="sym-791491"></a>

## UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 130 · function

```
UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier(const pxr::PcpLayerStackIdentifier & InPcpLayerStackIdentifier)
```

AST · строки 130–134

```
132 Объявляет — FScopedUnrealAllocs UnrealAllocs;
133 Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackIdentifierImpl>(InPcpLayerStackIdentifier)
```

<a id="sym-791492"></a>

## UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 136 · function

```
UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier(pxr::PcpLayerStackIdentifier && InPcpLayerStackIdentifier)
```

AST · строки 136–140

```
138 Объявляет — FScopedUnrealAllocs UnrealAllocs;
139 Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackIdentifierImpl>(MoveTemp(InPcpLayerStackIdentifier))
```

<a id="sym-791493"></a>

## UE::FPcpLayerStackIdentifier::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 142 · function

```
FPcpLayerStackIdentifier & UE::FPcpLayerStackIdentifier::operator =(const pxr::PcpLayerStackIdentifier & InPcpLayerStackIdentifier)
```

Границы Ctags · строки 142–147

```
144 Объявляет — FScopedUnrealAllocs UnrealAllocs;
145 Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackIdentifierImpl>(InPcpLayerStackIdentifier)
146 Возвращает *this
```

<a id="sym-791494"></a>

## UE::FPcpLayerStackIdentifier::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 149 · function

```
FPcpLayerStackIdentifier & UE::FPcpLayerStackIdentifier::operator =(pxr::PcpLayerStackIdentifier && InPcpLayerStackIdentifier)
```

Границы Ctags · строки 149–154

```
151 Объявляет — FScopedUnrealAllocs UnrealAllocs;
152 Записывает в Impl значение MakeUnique<Internal::FPcpLayerStackIdentifierImpl>(MoveTemp(InPcpLayerStackIdentifier))
153 Возвращает *this
```

<a id="sym-791495"></a>

## UE::FPcpLayerStackIdentifier::operator pxr::PcpLayerStackIdentifier&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 156 · function

```
UE::FPcpLayerStackIdentifier::operator pxr::PcpLayerStackIdentifier&()
```

Возвращает результат Impl->PxrPcpLayerStackIdentifier.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 156–159

```
158 Возвращает Impl->PxrPcpLayerStackIdentifier.Get()
```

<a id="sym-791496"></a>

## UE::FPcpLayerStackIdentifier::operator const pxr::PcpLayerStackIdentifier&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 161 · function

```
UE::FPcpLayerStackIdentifier::operator const pxr::PcpLayerStackIdentifier&() const
```

Возвращает результат Impl->PxrPcpLayerStackIdentifier.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161–164

```
163 Возвращает Impl->PxrPcpLayerStackIdentifier.Get()
```

<a id="sym-791497"></a>

## UE::FPcpLayerStackIdentifier::RootLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 167 · function

```
FSdfLayerWeak UE::FPcpLayerStackIdentifier::RootLayer() const
```

AST · строки 167–174

```
169 Объявляет — FSdfLayerWeak Result;
170 Ветка препроцессора — #if USE_USD_SDK
171   Записывает в Result значение FSdfLayerWeak{Impl->PxrPcpLayerStackIdentifier.Get().rootLayer}
173 Возвращает Result
```

<a id="sym-791498"></a>

## UE::FPcpLayerStackIdentifier::SessionLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpLayerStackIdentifier.cpp, строка 176 · function

```
FSdfLayerWeak UE::FPcpLayerStackIdentifier::SessionLayer() const
```

AST · строки 176–183

```
178 Объявляет — FSdfLayerWeak Result;
179 Ветка препроцессора — #if USE_USD_SDK
180   Записывает в Result значение FSdfLayerWeak{Impl->PxrPcpLayerStackIdentifier.Get().sessionLayer}
182 Возвращает Result
```

<a id="sym-791499"></a>

## UE::Internal::FPcpMapExpressionImpl::FPcpMapExpressionImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 21 · prototype

```
UE::Internal::FPcpMapExpressionImpl::FPcpMapExpressionImpl()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791500"></a>

## UE::Internal::FPcpMapExpressionImpl::FPcpMapExpressionImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 28 · function

```
UE::Internal::FPcpMapExpressionImpl::FPcpMapExpressionImpl(const pxr::PcpMapExpression & InPcpMapExpression)
```

AST · строки 28–35

```
29 Инициализирует — : PxrPcpMapExpression(InPcpMapExpression)
31 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH && USE_USD_SDK
32   Объявляет — const pxr::SdfLayerOffset& PcpMapToParent = PxrPcpMapExpression->GetTimeOffset();
33   Записывает в LayerOffset значение FSdfLayerOffset{PcpMapToParent.GetOffset(), PcpMapToParent.GetScale()}
```

<a id="sym-791501"></a>

## UE::Internal::FPcpMapExpressionImpl::FPcpMapExpressionImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 37 · function

```
UE::Internal::FPcpMapExpressionImpl::FPcpMapExpressionImpl(pxr::PcpMapExpression && InPcpMapExpression)
```

AST · строки 37–44

```
38 Инициализирует — : PxrPcpMapExpression(MoveTemp(InPcpMapExpression))
40 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH && USE_USD_SDK
41   Объявляет — const pxr::SdfLayerOffset& PcpMapToParent = PxrPcpMapExpression->GetTimeOffset();
42   Записывает в LayerOffset значение FSdfLayerOffset{PcpMapToParent.GetOffset(), PcpMapToParent.GetScale()}
```

<a id="sym-791502"></a>

## UE::FPcpMapExpression::FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 54 · function

```
UE::FPcpMapExpression::FPcpMapExpression()
```

AST · строки 54–58

```
56 Объявляет — FScopedUnrealAllocs UnrealAllocs;
57 Записывает в Impl значение MakeUnique<Internal::FPcpMapExpressionImpl>()
```

<a id="sym-791503"></a>

## UE::FPcpMapExpression::FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 60 · function

```
UE::FPcpMapExpression::FPcpMapExpression(const FPcpMapExpression & Other)
```

AST · строки 60–66

```
62 Ветка препроцессора — #if USE_USD_SDK
63   Объявляет — FScopedUnrealAllocs UnrealAllocs;
64   Записывает в Impl значение MakeUnique<Internal::FPcpMapExpressionImpl>(Other.Impl->PxrPcpMapExpression.Get())
```

<a id="sym-791504"></a>

## UE::FPcpMapExpression::FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 68 · prototype

```
UE::FPcpMapExpression::FPcpMapExpression(FPcpMapExpression && Other)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791505"></a>

## UE::FPcpMapExpression::~FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 70 · function

```
UE::FPcpMapExpression::~FPcpMapExpression()
```

AST · строки 70–74

```
72 Объявляет — FScopedUnrealAllocs UnrealAllocs;
73 Вызывает Impl.Reset()
```

<a id="sym-791506"></a>

## UE::FPcpMapExpression::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 76 · function

```
FPcpMapExpression & UE::FPcpMapExpression::operator =(const FPcpMapExpression & Other)
```

Границы Ctags · строки 76–83

```
78 Ветка препроцессора — #if USE_USD_SDK
79   Объявляет — FScopedUnrealAllocs UnrealAllocs;
80   Записывает в Impl значение MakeUnique<Internal::FPcpMapExpressionImpl>(Other.Impl->PxrPcpMapExpression.Get())
82 Возвращает *this
```

<a id="sym-791507"></a>

## UE::FPcpMapExpression::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 85 · function

```
FPcpMapExpression & UE::FPcpMapExpression::operator =(FPcpMapExpression && Other)
```

Границы Ctags · строки 85–91

```
87 Объявляет — FScopedUnrealAllocs UnrealAllocs;
88 Записывает в Impl значение MoveTemp(Other.Impl)
90 Возвращает *this
```

<a id="sym-791508"></a>

## UE::FPcpMapExpression::FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 94 · function

```
UE::FPcpMapExpression::FPcpMapExpression(const pxr::PcpMapExpression & InPcpMapExpression)
```

AST · строки 94–98

```
96 Объявляет — FScopedUnrealAllocs UnrealAllocs;
97 Записывает в Impl значение MakeUnique<Internal::FPcpMapExpressionImpl>(InPcpMapExpression)
```

<a id="sym-791509"></a>

## UE::FPcpMapExpression::FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 100 · function

```
UE::FPcpMapExpression::FPcpMapExpression(pxr::PcpMapExpression && InPcpMapExpression)
```

AST · строки 100–104

```
102 Объявляет — FScopedUnrealAllocs UnrealAllocs;
103 Записывает в Impl значение MakeUnique<Internal::FPcpMapExpressionImpl>(MoveTemp(InPcpMapExpression))
```

<a id="sym-791510"></a>

## UE::FPcpMapExpression::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 106 · function

```
FPcpMapExpression & UE::FPcpMapExpression::operator =(const pxr::PcpMapExpression & InPcpMapExpression)
```

Границы Ctags · строки 106–111

```
108 Объявляет — FScopedUnrealAllocs UnrealAllocs;
109 Записывает в Impl значение MakeUnique<Internal::FPcpMapExpressionImpl>(InPcpMapExpression)
110 Возвращает *this
```

<a id="sym-791511"></a>

## UE::FPcpMapExpression::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 113 · function

```
FPcpMapExpression & UE::FPcpMapExpression::operator =(pxr::PcpMapExpression && InPcpMapExpression)
```

Границы Ctags · строки 113–118

```
115 Объявляет — FScopedUnrealAllocs UnrealAllocs;
116 Записывает в Impl значение MakeUnique<Internal::FPcpMapExpressionImpl>(MoveTemp(InPcpMapExpression))
117 Возвращает *this
```

<a id="sym-791512"></a>

## UE::FPcpMapExpression::operator pxr::PcpMapExpression&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 120 · function

```
UE::FPcpMapExpression::operator pxr::PcpMapExpression&()
```

Возвращает результат Impl->PxrPcpMapExpression.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 120–123

```
122 Возвращает Impl->PxrPcpMapExpression.Get()
```

<a id="sym-791513"></a>

## UE::FPcpMapExpression::operator const pxr::PcpMapExpression&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 125 · function

```
UE::FPcpMapExpression::operator const pxr::PcpMapExpression&() const
```

Возвращает результат Impl->PxrPcpMapExpression.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–128

```
127 Возвращает Impl->PxrPcpMapExpression.Get()
```

<a id="sym-791514"></a>

## UE::FPcpMapExpression::GetTimeOffset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpMapExpression.cpp, строка 131 · function

```
FSdfLayerOffset UE::FPcpMapExpression::GetTimeOffset() const
```

AST · строки 131–142

```
133 Объявляет — FSdfLayerOffset Result;
135 Ветка препроцессора — #if USE_USD_SDK
136   Объявляет — const pxr::SdfLayerOffset& UsdOffset = Impl->PxrPcpMapExpression.Get().GetTimeOffset();
137   Записывает в Result.Offset значение UsdOffset.GetOffset()
138   Записывает в Result.Scale значение UsdOffset.GetScale()
141 Возвращает Result
```

<a id="sym-791515"></a>

## UE::Internal::FPcpNodeRefImpl::FPcpNodeRefImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 26 · prototype

```
UE::Internal::FPcpNodeRefImpl::FPcpNodeRefImpl()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791516"></a>

## UE::Internal::FPcpNodeRefImpl::FPcpNodeRefImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 41 · function

```
UE::Internal::FPcpNodeRefImpl::FPcpNodeRefImpl(const pxr::PcpNodeRef & InPcpNodeRef)
```

AST · строки 41–47

```
42 Инициализирует — : PxrPcpNodeRef(InPcpNodeRef)
44 Ветка препроцессора — #if ENABLE_USD_DEBUG_PATH
45   Вызывает SetupDebugMembers()
```

<a id="sym-791517"></a>

## UE::Internal::FPcpNodeRefImpl::FPcpNodeRefImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 49 · function

```
UE::Internal::FPcpNodeRefImpl::FPcpNodeRefImpl(pxr::PcpNodeRef && InPcpNodeRef)
```

AST · строки 49–55

```
50 Инициализирует — : PxrPcpNodeRef(MoveTemp(InPcpNodeRef))
52 Ветка препроцессора — #if ENABLE_USD_DEBUG_PATH
53   Вызывает SetupDebugMembers()
```

<a id="sym-791518"></a>

## UE::Internal::FPcpNodeRefImpl::SetupDebugMembers

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 58 · function

```
void UE::Internal::FPcpNodeRefImpl::SetupDebugMembers()
```

AST · строки 58–76

```
60 Если (!PxrPcpNodeRef || !*PxrPcpNodeRef)
62   Завершает вызов без значения
65 Записывает в DebugPath значение FString{UTF8_TO_TCHAR(PxrPcpNodeRef->GetPath().GetString().c_str())}
66 Записывает в DebugArcType значение static_cast<EPcpArcType>(PxrPcpNodeRef->GetArcType())
67 Записывает в DebugLayerStack значение FPcpLayerStack{PxrPcpNodeRef->GetLayerStack()}
68 Записывает в DebugMapToParent значение FPcpMapExpression{PxrPcpNodeRef->GetMapToParent()}
69 Записывает в DebugMapToRoot значение FPcpMapExpression{PxrPcpNodeRef->GetMapToRoot()}
70 Записывает в bHasSpecs значение PxrPcpNodeRef->HasSpecs()
71 Записывает в bCanContributeSpecs значение PxrPcpNodeRef->CanContributeSpecs()
72 Если (pxr::PcpNodeRef ParentNode = PxrPcpNodeRef->GetParentNode())
74   Записывает в DebugParent значение FPcpNodeRef{ParentNode}
```

<a id="sym-791519"></a>

## UE::FPcpNodeRef::FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 87 · function

```
UE::FPcpNodeRef::FPcpNodeRef()
```

AST · строки 87–91

```
89 Объявляет — FScopedUnrealAllocs UnrealAllocs;
90 Записывает в Impl значение MakeUnique<Internal::FPcpNodeRefImpl>()
```

<a id="sym-791520"></a>

## UE::FPcpNodeRef::FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 93 · function

```
UE::FPcpNodeRef::FPcpNodeRef(const FPcpNodeRef & Other)
```

AST · строки 93–99

```
95 Ветка препроцессора — #if USE_USD_SDK
96   Объявляет — FScopedUnrealAllocs UnrealAllocs;
97   Записывает в Impl значение MakeUnique<Internal::FPcpNodeRefImpl>(Other.Impl->PxrPcpNodeRef.Get())
```

<a id="sym-791521"></a>

## UE::FPcpNodeRef::FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 101 · prototype

```
UE::FPcpNodeRef::FPcpNodeRef(FPcpNodeRef && Other)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791522"></a>

## UE::FPcpNodeRef::~FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 103 · function

```
UE::FPcpNodeRef::~FPcpNodeRef()
```

AST · строки 103–107

```
105 Объявляет — FScopedUnrealAllocs UnrealAllocs;
106 Вызывает Impl.Reset()
```

<a id="sym-791523"></a>

## UE::FPcpNodeRef::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 109 · function

```
FPcpNodeRef & UE::FPcpNodeRef::operator =(const FPcpNodeRef & Other)
```

Границы Ctags · строки 109–116

```
111 Ветка препроцессора — #if USE_USD_SDK
112   Объявляет — FScopedUnrealAllocs UnrealAllocs;
113   Записывает в Impl значение MakeUnique<Internal::FPcpNodeRefImpl>(Other.Impl->PxrPcpNodeRef.Get())
115 Возвращает *this
```

<a id="sym-791524"></a>

## UE::FPcpNodeRef::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 118 · function

```
FPcpNodeRef & UE::FPcpNodeRef::operator =(FPcpNodeRef && Other)
```

Границы Ctags · строки 118–124

```
120 Объявляет — FScopedUnrealAllocs UnrealAllocs;
121 Записывает в Impl значение MoveTemp(Other.Impl)
123 Возвращает *this
```

<a id="sym-791525"></a>

## UE::FPcpNodeRef::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 126 · function

```
bool UE::FPcpNodeRef::operator ==(const FPcpNodeRef & Other) const
```

AST · строки 126–133

```
128 Ветка препроцессора — #if USE_USD_SDK
129   Возвращает Impl->PxrPcpNodeRef.Get() == Other.Impl->PxrPcpNodeRef.Get()
130   Ветка препроцессора — #else
131     Возвращает false
```

<a id="sym-791526"></a>

## UE::FPcpNodeRef::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 135 · function

```
bool UE::FPcpNodeRef::operator !=(const FPcpNodeRef & Other) const
```

AST · строки 135–138

```
137 Возвращает !(*this == Other)
```

<a id="sym-791527"></a>

## UE::FPcpNodeRef::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 140 · function

```
UE::FPcpNodeRef::operator bool() const
```

Границы Ctags · строки 140–147

```
142 Ветка препроцессора — #if USE_USD_SDK
143   Возвращает (bool)Impl->PxrPcpNodeRef.Get()
144   Ветка препроцессора — #else
145     Возвращает false
```

<a id="sym-791528"></a>

## UE::FPcpNodeRef::FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 150 · function

```
UE::FPcpNodeRef::FPcpNodeRef(const pxr::PcpNodeRef & InPcpNodeRef)
```

AST · строки 150–154

```
152 Объявляет — FScopedUnrealAllocs UnrealAllocs;
153 Записывает в Impl значение MakeUnique<Internal::FPcpNodeRefImpl>(InPcpNodeRef)
```

<a id="sym-791529"></a>

## UE::FPcpNodeRef::FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 156 · function

```
UE::FPcpNodeRef::FPcpNodeRef(pxr::PcpNodeRef && InPcpNodeRef)
```

AST · строки 156–160

```
158 Объявляет — FScopedUnrealAllocs UnrealAllocs;
159 Записывает в Impl значение MakeUnique<Internal::FPcpNodeRefImpl>(MoveTemp(InPcpNodeRef))
```

<a id="sym-791530"></a>

## UE::FPcpNodeRef::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 162 · function

```
FPcpNodeRef & UE::FPcpNodeRef::operator =(const pxr::PcpNodeRef & InPcpNodeRef)
```

Границы Ctags · строки 162–167

```
164 Объявляет — FScopedUnrealAllocs UnrealAllocs;
165 Записывает в Impl значение MakeUnique<Internal::FPcpNodeRefImpl>(InPcpNodeRef)
166 Возвращает *this
```

<a id="sym-791531"></a>

## UE::FPcpNodeRef::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 169 · function

```
FPcpNodeRef & UE::FPcpNodeRef::operator =(pxr::PcpNodeRef && InPcpNodeRef)
```

Границы Ctags · строки 169–174

```
171 Объявляет — FScopedUnrealAllocs UnrealAllocs;
172 Записывает в Impl значение MakeUnique<Internal::FPcpNodeRefImpl>(MoveTemp(InPcpNodeRef))
173 Возвращает *this
```

<a id="sym-791532"></a>

## UE::FPcpNodeRef::operator pxr::PcpNodeRef&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 176 · function

```
UE::FPcpNodeRef::operator pxr::PcpNodeRef&()
```

Возвращает результат Impl->PxrPcpNodeRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176–179

```
178 Возвращает Impl->PxrPcpNodeRef.Get()
```

<a id="sym-791533"></a>

## UE::FPcpNodeRef::operator const pxr::PcpNodeRef&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 181 · function

```
UE::FPcpNodeRef::operator const pxr::PcpNodeRef&() const
```

Возвращает результат Impl->PxrPcpNodeRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181–184

```
183 Возвращает Impl->PxrPcpNodeRef.Get()
```

<a id="sym-791534"></a>

## UE::FPcpNodeRef::GetArcType

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 187 · function

```
EPcpArcType UE::FPcpNodeRef::GetArcType() const
```

AST · строки 187–203

```
189 Ветка препроцессора — #if USE_USD_SDK
190   Операция — static_assert((int)EPcpArcType::PcpArcTypeRoot == (int)pxr::PcpArcType::PcpArcTypeRoot);
191   Операция — static_assert((int)EPcpArcType::PcpArcTypeInherit == (int)pxr::PcpArcType::PcpArcTypeInherit);
192   Операция — static_assert((int)EPcpArcType::PcpArcTypeVariant == (int)pxr::PcpArcType::PcpArcTypeVariant);
193   Операция — static_assert((int)EPcpArcType::PcpArcTypeRelocate == (int)pxr::PcpArcType::PcpArcTypeRelocate);
194   Операция — static_assert((int)EPcpArcType::PcpArcTypeReference == (int)pxr::PcpArcType::PcpArcTypeReference);
195   Операция — static_assert((int)EPcpArcType::PcpArcTypePayload == (int)pxr::PcpArcType::PcpArcTypePayload);
196   Операция — static_assert((int)EPcpArcType::PcpArcTypeSpecialize == (int)pxr::PcpArcType::PcpArcTypeSpecialize);
197   Операция — static_assert((int)EPcpArcType::PcpNumArcTypes == (int)pxr::PcpArcType::PcpNumArcTypes);
199   Возвращает static_cast<EPcpArcType>(Impl->PxrPcpNodeRef.Get().GetArcType())
200   Ветка препроцессора — #else
201     Возвращает {}
```

<a id="sym-791535"></a>

## UE::FPcpNodeRef::GetParentNode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 205 · function

```
FPcpNodeRef UE::FPcpNodeRef::GetParentNode() const
```

AST · строки 205–214

```
207 Объявляет — FPcpNodeRef Result;
209 Ветка препроцессора — #if USE_USD_SDK
210   Записывает в Result значение FPcpNodeRef{Impl->PxrPcpNodeRef.Get().GetParentNode()}
213 Возвращает Result
```

<a id="sym-791536"></a>

## UE::FPcpNodeRef::GetMapToParent

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 216 · function

```
FPcpMapExpression UE::FPcpNodeRef::GetMapToParent() const
```

AST · строки 216–223

```
218 Ветка препроцессора — #if USE_USD_SDK
219   Возвращает FPcpMapExpression{Impl->PxrPcpNodeRef.Get().GetMapToParent()}
220   Ветка препроцессора — #else
221     Возвращает {}
```

<a id="sym-791537"></a>

## UE::FPcpNodeRef::GetMapToRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 225 · function

```
FPcpMapExpression UE::FPcpNodeRef::GetMapToRoot() const
```

AST · строки 225–232

```
227 Ветка препроцессора — #if USE_USD_SDK
228   Возвращает FPcpMapExpression{Impl->PxrPcpNodeRef.Get().GetMapToRoot()}
229   Ветка препроцессора — #else
230     Возвращает {}
```

<a id="sym-791538"></a>

## UE::FPcpNodeRef::GetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 234 · function

```
FSdfPath UE::FPcpNodeRef::GetPath() const
```

AST · строки 234–243

```
236 Объявляет — FSdfPath Path;
238 Ветка препроцессора — #if USE_USD_SDK
239   Записывает в Path значение FSdfPath{Impl->PxrPcpNodeRef.Get().GetPath()}
242 Возвращает Path
```

<a id="sym-791539"></a>

## UE::FPcpNodeRef::GetLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpNodeRef.cpp, строка 245 · function

```
FPcpLayerStack UE::FPcpNodeRef::GetLayerStack() const
```

AST · строки 245–252

```
247 Ветка препроцессора — #if USE_USD_SDK
248   Возвращает FPcpLayerStack{Impl->PxrPcpNodeRef.Get().GetLayerStack()}
249   Ветка препроцессора — #else
250     Возвращает {}
```

<a id="sym-791540"></a>

## UE::Internal::FPcpPrimIndexImpl::FPcpPrimIndexImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 23 · prototype

```
UE::Internal::FPcpPrimIndexImpl::FPcpPrimIndexImpl()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791541"></a>

## UE::Internal::FPcpPrimIndexImpl::FPcpPrimIndexImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 31 · function

```
UE::Internal::FPcpPrimIndexImpl::FPcpPrimIndexImpl(const pxr::PcpPrimIndex & InPcpPrimIndex)
```

AST · строки 31–37

```
32 Инициализирует — : PxrPcpPrimIndex(InPcpPrimIndex)
34 Ветка препроцессора — #if ENABLE_USD_DEBUG_PATH
35   Вызывает SetupDebugMembers()
```

<a id="sym-791542"></a>

## UE::Internal::FPcpPrimIndexImpl::FPcpPrimIndexImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 39 · function

```
UE::Internal::FPcpPrimIndexImpl::FPcpPrimIndexImpl(pxr::PcpPrimIndex && InPcpPrimIndex)
```

AST · строки 39–45

```
40 Инициализирует — : PxrPcpPrimIndex(MoveTemp(InPcpPrimIndex))
42 Ветка препроцессора — #if ENABLE_USD_DEBUG_PATH
43   Вызывает SetupDebugMembers()
```

<a id="sym-791543"></a>

## UE::Internal::FPcpPrimIndexImpl::SetupDebugMembers

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 48 · function

```
void UE::Internal::FPcpPrimIndexImpl::SetupDebugMembers()
```

AST · строки 48–56

```
50 Если (!PxrPcpPrimIndex)
52   Завершает вызов без значения
55 Записывает в DebugPath значение FString{UTF8_TO_TCHAR(PxrPcpPrimIndex->GetPath().GetString().c_str())}
```

<a id="sym-791544"></a>

## UE::FPcpPrimIndex::FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 67 · function

```
UE::FPcpPrimIndex::FPcpPrimIndex()
```

AST · строки 67–71

```
69 Объявляет — FScopedUnrealAllocs UnrealAllocs;
70 Записывает в Impl значение MakeUnique<Internal::FPcpPrimIndexImpl>()
```

<a id="sym-791545"></a>

## UE::FPcpPrimIndex::FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 73 · function

```
UE::FPcpPrimIndex::FPcpPrimIndex(const FPcpPrimIndex & Other)
```

AST · строки 73–79

```
75 Ветка препроцессора — #if USE_USD_SDK
76   Объявляет — FScopedUnrealAllocs UnrealAllocs;
77   Записывает в Impl значение MakeUnique<Internal::FPcpPrimIndexImpl>(Other.Impl->PxrPcpPrimIndex.Get())
```

<a id="sym-791546"></a>

## UE::FPcpPrimIndex::FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 81 · prototype

```
UE::FPcpPrimIndex::FPcpPrimIndex(FPcpPrimIndex && Other)
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791547"></a>

## UE::FPcpPrimIndex::~FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 83 · function

```
UE::FPcpPrimIndex::~FPcpPrimIndex()
```

AST · строки 83–87

```
85 Объявляет — FScopedUnrealAllocs UnrealAllocs;
86 Вызывает Impl.Reset()
```

<a id="sym-791548"></a>

## UE::FPcpPrimIndex::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 89 · function

```
FPcpPrimIndex & UE::FPcpPrimIndex::operator =(const FPcpPrimIndex & Other)
```

Границы Ctags · строки 89–96

```
91 Ветка препроцессора — #if USE_USD_SDK
92   Объявляет — FScopedUnrealAllocs UnrealAllocs;
93   Записывает в Impl значение MakeUnique<Internal::FPcpPrimIndexImpl>(Other.Impl->PxrPcpPrimIndex.Get())
95 Возвращает *this
```

<a id="sym-791549"></a>

## UE::FPcpPrimIndex::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 98 · function

```
FPcpPrimIndex & UE::FPcpPrimIndex::operator =(FPcpPrimIndex && Other)
```

Границы Ctags · строки 98–104

```
100 Объявляет — FScopedUnrealAllocs UnrealAllocs;
101 Записывает в Impl значение MoveTemp(Other.Impl)
103 Возвращает *this
```

<a id="sym-791550"></a>

## UE::FPcpPrimIndex::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 106 · function

```
UE::FPcpPrimIndex::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–109

```
108 Возвращает IsValid()
```

<a id="sym-791551"></a>

## UE::FPcpPrimIndex::FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 112 · function

```
UE::FPcpPrimIndex::FPcpPrimIndex(const pxr::PcpPrimIndex & InPcpPrimIndex)
```

AST · строки 112–116

```
114 Объявляет — FScopedUnrealAllocs UnrealAllocs;
115 Записывает в Impl значение MakeUnique<Internal::FPcpPrimIndexImpl>(InPcpPrimIndex)
```

<a id="sym-791552"></a>

## UE::FPcpPrimIndex::FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 118 · function

```
UE::FPcpPrimIndex::FPcpPrimIndex(pxr::PcpPrimIndex && InPcpPrimIndex)
```

AST · строки 118–122

```
120 Объявляет — FScopedUnrealAllocs UnrealAllocs;
121 Записывает в Impl значение MakeUnique<Internal::FPcpPrimIndexImpl>(MoveTemp(InPcpPrimIndex))
```

<a id="sym-791553"></a>

## UE::FPcpPrimIndex::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 124 · function

```
FPcpPrimIndex & UE::FPcpPrimIndex::operator =(const pxr::PcpPrimIndex & InPcpPrimIndex)
```

Границы Ctags · строки 124–129

```
126 Объявляет — FScopedUnrealAllocs UnrealAllocs;
127 Записывает в Impl значение MakeUnique<Internal::FPcpPrimIndexImpl>(InPcpPrimIndex)
128 Возвращает *this
```

<a id="sym-791554"></a>

## UE::FPcpPrimIndex::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 131 · function

```
FPcpPrimIndex & UE::FPcpPrimIndex::operator =(pxr::PcpPrimIndex && InPcpPrimIndex)
```

Границы Ctags · строки 131–136

```
133 Объявляет — FScopedUnrealAllocs UnrealAllocs;
134 Записывает в Impl значение MakeUnique<Internal::FPcpPrimIndexImpl>(MoveTemp(InPcpPrimIndex))
135 Возвращает *this
```

<a id="sym-791555"></a>

## UE::FPcpPrimIndex::operator pxr::PcpPrimIndex&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 138 · function

```
UE::FPcpPrimIndex::operator pxr::PcpPrimIndex&()
```

Возвращает результат Impl->PxrPcpPrimIndex.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–141

```
140 Возвращает Impl->PxrPcpPrimIndex.Get()
```

<a id="sym-791556"></a>

## UE::FPcpPrimIndex::operator const pxr::PcpPrimIndex&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 143 · function

```
UE::FPcpPrimIndex::operator const pxr::PcpPrimIndex&() const
```

Возвращает результат Impl->PxrPcpPrimIndex.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143–146

```
145 Возвращает Impl->PxrPcpPrimIndex.Get()
```

<a id="sym-791557"></a>

## UE::FPcpPrimIndex::IsValid

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 149 · function

```
bool UE::FPcpPrimIndex::IsValid() const
```

AST · строки 149–156

```
151 Ветка препроцессора — #if USE_USD_SDK
152   Возвращает (bool)Impl->PxrPcpPrimIndex->IsValid()
153   Ветка препроцессора — #else
154     Возвращает false
```

<a id="sym-791558"></a>

## UE::FPcpPrimIndex::GetRootNode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 158 · function

```
UE::FPcpNodeRef UE::FPcpPrimIndex::GetRootNode() const
```

AST · строки 158–165

```
160 Ветка препроцессора — #if USE_USD_SDK
161   Возвращает UE::FPcpNodeRef{Impl->PxrPcpPrimIndex->GetRootNode()}
162   Ветка препроцессора — #else
163     Возвращает {}
```

<a id="sym-791559"></a>

## UE::FPcpPrimIndex::DumpToString

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/PcpPrimIndex.cpp, строка 167 · function

```
FString UE::FPcpPrimIndex::DumpToString(bool bIncludeInheritOriginInfo,bool bIncludeMaps) const
```

AST · строки 167–175

```
169 Ветка препроцессора — #if USE_USD_SDK
170   Объявляет — TUsdStore<std::string> UsdString = Impl->PxrPcpPrimIndex->DumpToString(bIncludeInheritOriginInfo, bIncludeMaps);
171   Возвращает FString{UTF8_TO_TCHAR(UsdString->c_str())}
172   Ветка препроцессора — #else
173     Возвращает {}
```

<a id="sym-791560"></a>

## UE::Internal::FSdfAttributeSpecImpl::FSdfAttributeSpecImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 22 · prototype

```
UE::Internal::FSdfAttributeSpecImpl::FSdfAttributeSpecImpl()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791561"></a>

## UE::Internal::FSdfAttributeSpecImpl::FSdfAttributeSpecImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 25 · function

```
UE::Internal::FSdfAttributeSpecImpl::FSdfAttributeSpecImpl(const pxr::SdfAttributeSpecHandle & InSdfAttributeSpec)
```

AST · строки 25–28

```
26 Инициализирует — : PxrSdfAttributeSpec(InSdfAttributeSpec)
27 Пустое тело функции.
```

<a id="sym-791562"></a>

## UE::Internal::FSdfAttributeSpecImpl::FSdfAttributeSpecImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 30 · function

```
UE::Internal::FSdfAttributeSpecImpl::FSdfAttributeSpecImpl(pxr::SdfAttributeSpecHandle && InSdfAttributeSpec)
```

AST · строки 30–33

```
31 Инициализирует — : PxrSdfAttributeSpec(MoveTemp(InSdfAttributeSpec))
32 Пустое тело функции.
```

<a id="sym-791563"></a>

## UE::FSdfAttributeSpec::FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 43 · function

```
UE::FSdfAttributeSpec::FSdfAttributeSpec()
```

AST · строки 43–47

```
45 Объявляет — FScopedUnrealAllocs UnrealAllocs;
46 Записывает в Impl значение MakeUnique<Internal::FSdfAttributeSpecImpl>()
```

<a id="sym-791564"></a>

## UE::FSdfAttributeSpec::FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 49 · function

```
UE::FSdfAttributeSpec::FSdfAttributeSpec(const FSdfAttributeSpec & Other)
```

AST · строки 49–55

```
51 Ветка препроцессора — #if USE_USD_SDK
52   Объявляет — FScopedUnrealAllocs UnrealAllocs;
53   Записывает в Impl значение MakeUnique<Internal::FSdfAttributeSpecImpl>(Other.Impl->PxrSdfAttributeSpec.Get())
```

<a id="sym-791565"></a>

## UE::FSdfAttributeSpec::FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 57 · prototype

```
UE::FSdfAttributeSpec::FSdfAttributeSpec(FSdfAttributeSpec && Other)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791566"></a>

## UE::FSdfAttributeSpec::~FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 59 · function

```
UE::FSdfAttributeSpec::~FSdfAttributeSpec()
```

AST · строки 59–63

```
61 Объявляет — FScopedUnrealAllocs UnrealAllocs;
62 Вызывает Impl.Reset()
```

<a id="sym-791567"></a>

## UE::FSdfAttributeSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 65 · function

```
FSdfAttributeSpec & UE::FSdfAttributeSpec::operator =(const FSdfAttributeSpec & Other)
```

Границы Ctags · строки 65–72

```
67 Ветка препроцессора — #if USE_USD_SDK
68   Объявляет — FScopedUnrealAllocs UnrealAllocs;
69   Записывает в Impl значение MakeUnique<Internal::FSdfAttributeSpecImpl>(Other.Impl->PxrSdfAttributeSpec.Get())
71 Возвращает *this
```

<a id="sym-791568"></a>

## UE::FSdfAttributeSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 74 · function

```
FSdfAttributeSpec & UE::FSdfAttributeSpec::operator =(FSdfAttributeSpec && Other)
```

Границы Ctags · строки 74–80

```
76 Объявляет — FScopedUnrealAllocs UnrealAllocs;
77 Записывает в Impl значение MoveTemp(Other.Impl)
79 Возвращает *this
```

<a id="sym-791569"></a>

## UE::FSdfAttributeSpec::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 82 · function

```
bool UE::FSdfAttributeSpec::operator ==(const FSdfAttributeSpec & Other) const
```

AST · строки 82–89

```
84 Ветка препроцессора — #if USE_USD_SDK
85   Возвращает Impl->PxrSdfAttributeSpec.Get() == Other.Impl->PxrSdfAttributeSpec.Get()
86   Ветка препроцессора — #else
87     Возвращает false
```

<a id="sym-791570"></a>

## UE::FSdfAttributeSpec::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 91 · function

```
bool UE::FSdfAttributeSpec::operator !=(const FSdfAttributeSpec & Other) const
```

AST · строки 91–94

```
93 Возвращает !(*this == Other)
```

<a id="sym-791571"></a>

## UE::FSdfAttributeSpec::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 96 · function

```
UE::FSdfAttributeSpec::operator bool() const
```

Границы Ctags · строки 96–103

```
98 Ветка препроцессора — #if USE_USD_SDK
99   Возвращает (bool)Impl->PxrSdfAttributeSpec.Get()
100   Ветка препроцессора — #else
101     Возвращает false
```

<a id="sym-791572"></a>

## UE::FSdfAttributeSpec::FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 106 · function

```
UE::FSdfAttributeSpec::FSdfAttributeSpec(const pxr::SdfAttributeSpecHandle & InSdfAttributeSpec)
```

AST · строки 106–110

```
108 Объявляет — FScopedUnrealAllocs UnrealAllocs;
109 Записывает в Impl значение MakeUnique<Internal::FSdfAttributeSpecImpl>(InSdfAttributeSpec)
```

<a id="sym-791573"></a>

## UE::FSdfAttributeSpec::FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 112 · function

```
UE::FSdfAttributeSpec::FSdfAttributeSpec(pxr::SdfAttributeSpecHandle && InSdfAttributeSpec)
```

AST · строки 112–116

```
114 Объявляет — FScopedUnrealAllocs UnrealAllocs;
115 Записывает в Impl значение MakeUnique<Internal::FSdfAttributeSpecImpl>(MoveTemp(InSdfAttributeSpec))
```

<a id="sym-791574"></a>

## UE::FSdfAttributeSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 118 · function

```
FSdfAttributeSpec & UE::FSdfAttributeSpec::operator =(const pxr::SdfAttributeSpecHandle & InSdfAttributeSpec)
```

Границы Ctags · строки 118–123

```
120 Объявляет — FScopedUnrealAllocs UnrealAllocs;
121 Записывает в Impl значение MakeUnique<Internal::FSdfAttributeSpecImpl>(InSdfAttributeSpec)
122 Возвращает *this
```

<a id="sym-791575"></a>

## UE::FSdfAttributeSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 125 · function

```
FSdfAttributeSpec & UE::FSdfAttributeSpec::operator =(pxr::SdfAttributeSpecHandle && InSdfAttributeSpec)
```

Границы Ctags · строки 125–130

```
127 Объявляет — FScopedUnrealAllocs UnrealAllocs;
128 Записывает в Impl значение MakeUnique<Internal::FSdfAttributeSpecImpl>(MoveTemp(InSdfAttributeSpec))
129 Возвращает *this
```

<a id="sym-791576"></a>

## UE::FSdfAttributeSpec::operator pxr::SdfAttributeSpecHandle&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 132 · function

```
UE::FSdfAttributeSpec::operator pxr::SdfAttributeSpecHandle&()
```

Возвращает результат Impl->PxrSdfAttributeSpec.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 132–135

```
134 Возвращает Impl->PxrSdfAttributeSpec.Get()
```

<a id="sym-791577"></a>

## UE::FSdfAttributeSpec::operator const pxr::SdfAttributeSpecHandle&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 137 · function

```
UE::FSdfAttributeSpec::operator const pxr::SdfAttributeSpecHandle&() const
```

Возвращает результат Impl->PxrSdfAttributeSpec.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–140

```
139 Возвращает Impl->PxrSdfAttributeSpec.Get()
```

<a id="sym-791578"></a>

## UE::FSdfAttributeSpec::GetDefaultValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 143 · function

```
UE::FVtValue UE::FSdfAttributeSpec::GetDefaultValue() const
```

AST · строки 143–151

```
145 Ветка препроцессора — #if USE_USD_SDK
146   Объявляет — FScopedUsdAllocs UsdAllocs;
147   Возвращает UE::FVtValue{Impl->PxrSdfAttributeSpec.Get()->GetDefaultValue()}
148   Ветка препроцессора — #else
149     Возвращает {}
```

<a id="sym-791579"></a>

## UE::FSdfAttributeSpec::SetDefaultValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 153 · function

```
bool UE::FSdfAttributeSpec::SetDefaultValue(const UE::FVtValue & Value)
```

AST · строки 153–161

```
155 Ветка препроцессора — #if USE_USD_SDK
156   Объявляет — FScopedUsdAllocs UsdAllocs;
157   Возвращает Impl->PxrSdfAttributeSpec.Get()->SetDefaultValue(Value.GetUsdValue())
158   Ветка препроцессора — #else
159     Возвращает false
```

<a id="sym-791580"></a>

## UE::FSdfAttributeSpec::GetName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfAttributeSpec.cpp, строка 163 · function

```
FString UE::FSdfAttributeSpec::GetName() const
```

AST · строки 163–171

```
165 Ветка препроцессора — #if USE_USD_SDK
166   Объявляет — FScopedUsdAllocs UsdAllocs;
167   Возвращает UTF8_TO_TCHAR(Impl->PxrSdfAttributeSpec.Get()->GetName().c_str())
168   Ветка препроцессора — #else
169     Возвращает {}
```

<a id="sym-791581"></a>

## UE::FSdfChangeBlock::FSdfChangeBlock

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfChangeBlock.cpp, строка 25 · function

```
UE::FSdfChangeBlock::FSdfChangeBlock()
```

AST · строки 25–29

```
27 Объявляет — FScopedUnrealAllocs UnrealAllocs;
28 Записывает в Impl значение MakeUnique<Internal::FSdfChangeBlockImpl>()
```

<a id="sym-791582"></a>

## UE::FSdfChangeBlock::~FSdfChangeBlock

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfChangeBlock.cpp, строка 31 · function

```
UE::FSdfChangeBlock::~FSdfChangeBlock()
```

AST · строки 31–35

```
33 Объявляет — FScopedUnrealAllocs UnrealAllocs;
34 Вызывает Impl.Reset()
```

<a id="sym-791583"></a>

## UE::Internal::FSdfLayerImpl::FSdfLayerImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 39 · prototype

```
UE::Internal::FSdfLayerImpl::FSdfLayerImpl()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791584"></a>

## UE::Internal::FSdfLayerImpl::FSdfLayerImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 45 · function

```
UE::Internal::FSdfLayerImpl::FSdfLayerImpl(const PtrType & InUsdPtr)
```

AST · строки 45–54

```
46 Инициализирует — : UsdPtr(InUsdPtr)
48 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
49   Если (const PtrType& Ptr = GetInner())
51     Записывает в DebugIdentifier значение FString{UTF8_TO_TCHAR(Ptr->GetIdentifier().c_str())}
```

<a id="sym-791585"></a>

## UE::Internal::FSdfLayerImpl::FSdfLayerImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 56 · function

```
UE::Internal::FSdfLayerImpl::FSdfLayerImpl(PtrType && InUsdPtr)
```

AST · строки 56–65

```
57 Инициализирует — : UsdPtr(MoveTemp(InUsdPtr))
59 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
60   Если (const PtrType& Ptr = GetInner())
62     Записывает в DebugIdentifier значение FString{UTF8_TO_TCHAR(Ptr->GetIdentifier().c_str())}
```

<a id="sym-791586"></a>

## UE::Internal::FSdfLayerImpl::GetInner

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 67 · function

```
PtrType & UE::Internal::FSdfLayerImpl::GetInner()
```

Возвращает результат UsdPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–70

```
69 Возвращает UsdPtr.Get()
```

<a id="sym-791587"></a>

## UE::Internal::FSdfLayerImpl::GetInner

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 72 · function

```
const PtrType & UE::Internal::FSdfLayerImpl::GetInner() const
```

Возвращает результат UsdPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–75

```
74 Возвращает UsdPtr.Get()
```

<a id="sym-791588"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 82 · function

```
UE::FSdfLayerBase::FSdfLayerBase()
```

AST · строки 82–86

```
84 Объявляет — FScopedUnrealAllocs UnrealAllocs;
85 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>()
```

<a id="sym-791589"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 89 · function

```
UE::FSdfLayerBase::FSdfLayerBase(const FSdfLayer & Other)
```

AST · строки 89–93

```
91 Объявляет — FScopedUnrealAllocs UnrealAllocs;
92 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(Other.Impl->GetInner())
```

<a id="sym-791590"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 96 · function

```
UE::FSdfLayerBase::FSdfLayerBase(FSdfLayer && Other)
```

AST · строки 96–100

```
98 Объявляет — FScopedUnrealAllocs UnrealAllocs;
99 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(MoveTemp(Other.Impl->GetInner()))
```

<a id="sym-791591"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 103 · function

```
UE::FSdfLayerBase::FSdfLayerBase(const FSdfLayerWeak & Other)
```

AST · строки 103–107

```
105 Объявляет — FScopedUnrealAllocs UnrealAllocs;
106 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(Other.Impl->GetInner())
```

<a id="sym-791592"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 110 · function

```
UE::FSdfLayerBase::FSdfLayerBase(FSdfLayerWeak && Other)
```

AST · строки 110–114

```
112 Объявляет — FScopedUnrealAllocs UnrealAllocs;
113 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(MoveTemp(Other.Impl->GetInner()))
```

<a id="sym-791593"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 117 · function

```
FSdfLayerBase<PtrType> & UE::FSdfLayerBase::operator =(const FSdfLayer & Other)
```

Границы Ctags · строки 117–122

```
119 Объявляет — FScopedUnrealAllocs UnrealAllocs;
120 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(Other.Impl->GetInner())
121 Возвращает *this
```

<a id="sym-791594"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 125 · function

```
FSdfLayerBase<PtrType> & UE::FSdfLayerBase::operator =(FSdfLayer && Other)
```

Границы Ctags · строки 125–130

```
127 Объявляет — FScopedUnrealAllocs UnrealAllocs;
128 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(MoveTemp(Other.Impl->GetInner()))
129 Возвращает *this
```

<a id="sym-791595"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 133 · function

```
FSdfLayerBase<PtrType> & UE::FSdfLayerBase::operator =(const FSdfLayerWeak & Other)
```

Границы Ctags · строки 133–138

```
135 Объявляет — FScopedUnrealAllocs UnrealAllocs;
136 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(Other.Impl->GetInner())
137 Возвращает *this
```

<a id="sym-791596"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 141 · function

```
FSdfLayerBase<PtrType> & UE::FSdfLayerBase::operator =(FSdfLayerWeak && Other)
```

Границы Ctags · строки 141–146

```
143 Объявляет — FScopedUnrealAllocs UnrealAllocs;
144 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(MoveTemp(Other.Impl->GetInner()))
145 Возвращает *this
```

<a id="sym-791597"></a>

## UE::FSdfLayerBase::~FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 149 · function

```
UE::FSdfLayerBase::~FSdfLayerBase()
```

AST · строки 149–153

```
151 Объявляет — FScopedUnrealAllocs UnrealAllocs;
152 Вызывает Impl.Reset()
```

<a id="sym-791598"></a>

## UE::FSdfLayerBase::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 157 · function

```
bool UE::FSdfLayerBase::operator ==(const FSdfLayerBase<OtherPtrType> & Other) const
```

AST · строки 157–160

```
159 Возвращает Impl->GetInner() == Other.Impl->GetInner()
```

<a id="sym-791599"></a>

## UE::FSdfLayerBase::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 168 · function

```
UE::FSdfLayerBase::operator bool() const
```

Границы Ctags · строки 168–171

```
170 Возвращает (bool)Impl->GetInner()
```

<a id="sym-791600"></a>

## UE::GetTypeHash

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 173 · function

```
uint32 UE::GetTypeHash(const UE::FSdfLayerWeak & Layer)
```

AST · строки 173–186

```
175 Объявляет — uint32 Result = 0;
176 Ветка препроцессора — #if USE_USD_SDK
177   Объявляет — FScopedUnrealAllocs UnrealAllocs;
183   Записывает в Result значение static_cast<uint32>(pxr::TfHash()(Layer.Impl->GetInner()))
185 Возвращает Result
```

<a id="sym-791601"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 190 · function

```
UE::FSdfLayerBase::FSdfLayerBase(const pxr::SdfLayerRefPtr & InSdfLayer)
```

AST · строки 190–194

```
192 Объявляет — FScopedUnrealAllocs UnrealAllocs;
193 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(InSdfLayer)
```

<a id="sym-791602"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 197 · function

```
UE::FSdfLayerBase::FSdfLayerBase(pxr::SdfLayerRefPtr && InSdfLayer)
```

AST · строки 197–201

```
199 Объявляет — FScopedUnrealAllocs UnrealAllocs;
200 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(InSdfLayer)
```

<a id="sym-791603"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 204 · function

```
UE::FSdfLayerBase::FSdfLayerBase(const pxr::SdfLayerWeakPtr & InSdfLayer)
```

AST · строки 204–208

```
206 Объявляет — FScopedUnrealAllocs UnrealAllocs;
207 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(InSdfLayer)
```

<a id="sym-791604"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 211 · function

```
UE::FSdfLayerBase::FSdfLayerBase(pxr::SdfLayerWeakPtr && InSdfLayer)
```

AST · строки 211–215

```
213 Объявляет — FScopedUnrealAllocs UnrealAllocs;
214 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(InSdfLayer)
```

<a id="sym-791605"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 218 · function

```
FSdfLayerBase<PtrType> & UE::FSdfLayerBase::operator =(const pxr::SdfLayerRefPtr & InSdfLayer)
```

Границы Ctags · строки 218–223

```
220 Объявляет — FScopedUnrealAllocs UnrealAllocs;
221 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(InSdfLayer)
222 Возвращает *this
```

<a id="sym-791606"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 226 · function

```
FSdfLayerBase<PtrType> & UE::FSdfLayerBase::operator =(pxr::SdfLayerRefPtr && InSdfLayer)
```

Границы Ctags · строки 226–231

```
228 Объявляет — FScopedUnrealAllocs UnrealAllocs;
229 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(InSdfLayer)
230 Возвращает *this
```

<a id="sym-791607"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 234 · function

```
FSdfLayerBase<PtrType> & UE::FSdfLayerBase::operator =(const pxr::SdfLayerWeakPtr & InSdfLayer)
```

Границы Ctags · строки 234–239

```
236 Объявляет — FScopedUnrealAllocs UnrealAllocs;
237 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(InSdfLayer)
238 Возвращает *this
```

<a id="sym-791608"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 242 · function

```
FSdfLayerBase<PtrType> & UE::FSdfLayerBase::operator =(pxr::SdfLayerWeakPtr && InSdfLayer)
```

Границы Ctags · строки 242–247

```
244 Объявляет — FScopedUnrealAllocs UnrealAllocs;
245 Записывает в Impl значение MakeUnique<Internal::FSdfLayerImpl<PtrType>>(InSdfLayer)
246 Возвращает *this
```

<a id="sym-791609"></a>

## UE::FSdfLayerBase::operator PtrType&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 250 · function

```
UE::FSdfLayerBase::operator PtrType&()
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 250–253

```
252 Возвращает Impl->GetInner()
```

<a id="sym-791610"></a>

## UE::FSdfLayerBase::operator const PtrType&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 256 · function

```
UE::FSdfLayerBase::operator const PtrType&() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 256–259

```
258 Возвращает Impl->GetInner()
```

<a id="sym-791611"></a>

## UE::FSdfLayerBase::operator pxr::SdfLayerRefPtr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 262 · function

```
UE::FSdfLayerBase::operator pxr::SdfLayerRefPtr() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 262–265

```
264 Возвращает Impl->GetInner()
```

<a id="sym-791612"></a>

## UE::FSdfLayerBase::operator pxr::SdfLayerWeakPtr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 268 · function

```
UE::FSdfLayerBase::operator pxr::SdfLayerWeakPtr() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 268–271

```
270 Возвращает Impl->GetInner()
```

<a id="sym-791613"></a>

## UE::FSdfLayerBase::GetComment

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 275 · function

```
FString UE::FSdfLayerBase::GetComment() const
```

AST · строки 275–285

```
277 Ветка препроцессора — #if USE_USD_SDK
278   Если (const PtrType& Ptr = Impl->GetInner())
280     Объявляет — FScopedUsdAllocs UsdAllocs;
281     Возвращает UTF8_TO_TCHAR(Ptr->GetComment().c_str())
284 Возвращает {}
```

<a id="sym-791614"></a>

## UE::FSdfLayerBase::SetComment

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 288 · function

```
void UE::FSdfLayerBase::SetComment(const TCHAR * Comment) const
```

AST · строки 288–297

```
290 Ветка препроцессора — #if USE_USD_SDK
291   Если (const PtrType& Ptr = Impl->GetInner())
293     Объявляет — FScopedUsdAllocs UsdAllocs;
294     Вызывает Ptr->SetComment(TCHAR_TO_UTF8(Comment))
```

<a id="sym-791615"></a>

## UE::FSdfLayerBase::TransferContent

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 300 · function

```
void UE::FSdfLayerBase::TransferContent(const FSdfLayer & SourceLayer)
```

AST · строки 300–308

```
302 Ветка препроцессора — #if USE_USD_SDK
303   Если (const PtrType& Ptr = Impl->GetInner())
305     Вызывает Ptr->TransferContent(pxr::SdfLayerRefPtr{SourceLayer})
```

<a id="sym-791616"></a>

## UE::FSdfLayerBase::GetLoadedLayers

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 311 · function

```
TSet<UE::FSdfLayerWeak> UE::FSdfLayerBase::GetLoadedLayers()
```

AST · строки 311–326

```
313 Объявляет — TSet<UE::FSdfLayerWeak> Result;
314 Ветка препроцессора — #if USE_USD_SDK
315   Объявляет — FScopedUsdAllocs UsdAllocs;
317   Объявляет — pxr::SdfLayerHandleSet LoadedSdfLayers = pxr::SdfLayer::GetLoadedLayers();
318   Вызывает Result.Reserve(LoadedSdfLayers.size())
320   Перебор — for (const pxr::SdfLayerHandle& LoadedSdfLayer : LoadedSdfLayers)
322     Вызывает Result.Add(UE::FSdfLayerWeak{LoadedSdfLayer})
325 Возвращает Result
```

<a id="sym-791617"></a>

## UE::FSdfLayerBase::FindOrOpen

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 329 · function

```
FSdfLayer UE::FSdfLayerBase::FindOrOpen(const TCHAR * Identifier,const TMap<FString,FString> & FileFormatArguments)
```

AST · строки 329–344

```
331 Ветка препроцессора — #if USE_USD_SDK
332   Объявляет — FScopedUsdAllocs Allocs;
334   Объявляет — std::map<std::string, std::string> UsdFileFormatArguments;
335   Перебор — for (const TPair<FString, FString>& Pair : FileFormatArguments)
337     Вызывает UsdFileFormatArguments.insert({TCHAR_TO_UTF8(*Pair.Key), TCHAR_TO_UTF8(*Pair.Value)})
340   Возвращает FSdfLayer(pxr::SdfLayer::FindOrOpen(TCHAR_TO_UTF8(Identifier), UsdFileFormatArguments))
341   Ветка препроцессора — #else
342     Возвращает FSdfLayer()
```

<a id="sym-791618"></a>

## UE::FSdfLayerBase::CreateNew

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 347 · function

```
FSdfLayer UE::FSdfLayerBase::CreateNew(const TCHAR * Identifier,const TMap<FString,FString> & FileFormatArguments)
```

AST · строки 347–362

```
349 Ветка препроцессора — #if USE_USD_SDK
350   Объявляет — FScopedUsdAllocs Allocs;
352   Объявляет — std::map<std::string, std::string> UsdFileFormatArguments;
353   Перебор — for (const TPair<FString, FString>& Pair : FileFormatArguments)
355     Вызывает UsdFileFormatArguments.insert({TCHAR_TO_UTF8(*Pair.Key), TCHAR_TO_UTF8(*Pair.Value)})
358   Возвращает FSdfLayer(pxr::SdfLayer::CreateNew(TCHAR_TO_UTF8(Identifier), UsdFileFormatArguments))
359   Ветка препроцессора — #else
360     Возвращает FSdfLayer()
```

<a id="sym-791619"></a>

## UE::FSdfLayerBase::GetFileFormatArguments

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 365 · function

```
TMap<FString,FString> UE::FSdfLayerBase::GetFileFormatArguments() const
```

AST · строки 365–384

```
367 Объявляет — TMap<FString, FString> FileFormatArguments;
369 Ветка препроцессора — #if USE_USD_SDK
370   Объявляет — FScopedUsdAllocs Allocs;
372   Если (const PtrType& Ptr = Impl->GetInner())
374     Объявляет — const std::map<std::string, std::string>& UsdFileFormatArguments = Ptr->GetFileFormatArguments();
375     Цикл — for (std::map<std::string, std::string>::const_iterator Iter = UsdFileFormatArguments.cbegin(); Iter != UsdFileFormatArguments.cend(); ++Iter)
378       Вызывает FileFormatArguments.Add(UTF8_TO_TCHAR(Iter->first.c_str()), UTF8_TO_TCHAR(Iter->second.c_str()))
383 Возвращает FileFormatArguments
```

<a id="sym-791620"></a>

## UE::FSdfLayerBase::Save

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 387 · function

```
bool UE::FSdfLayerBase::Save(bool bForce) const
```

AST · строки 387–397

```
389 Ветка препроцессора — #if USE_USD_SDK
390   Если (const PtrType& Ptr = Impl->GetInner())
392     Возвращает Ptr->Save(bForce)
396 Возвращает false
```

<a id="sym-791621"></a>

## UE::FSdfLayerBase::GetCompositionAssetDependencies

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 400 · function

```
TSet<FString> UE::FSdfLayerBase::GetCompositionAssetDependencies() const
```

AST · строки 400–417

```
402 Объявляет — TSet<FString> Results;
403 Ветка препроцессора — #if USE_USD_SDK
404   Если (const PtrType& Ptr = Impl->GetInner())
406     Объявляет — FScopedUsdAllocs UsdAllocs;
407     Объявляет — const std::set<std::string> AssetDependencies = Ptr->GetCompositionAssetDependencies();
409     Вызывает Results.Reserve(AssetDependencies.size())
410     Перебор — for (const std::string& AssetDependency : AssetDependencies)
412       Вызывает Results.Add(UTF8_TO_TCHAR(AssetDependency.c_str()))
416 Возвращает Results
```

<a id="sym-791622"></a>

## UE::FSdfLayerBase::UpdateCompositionAssetDependency

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 420 · function

```
bool UE::FSdfLayerBase::UpdateCompositionAssetDependency(const TCHAR * OldAssetPath,const TCHAR * NewAssetPath)
```

AST · строки 420–433

```
422 Ветка препроцессора — #if USE_USD_SDK
423   Если (const PtrType& Ptr = Impl->GetInner())
425     Объявляет — FScopedUsdAllocs UsdAllocs;
426     Возвращает Ptr->UpdateCompositionAssetDependency( TCHAR_TO_UTF8(OldAssetPath), (NewAssetPath != nullptr) ? TCHAR_TO_UTF8(NewAssetPath) : std::string() )
432 Возвращает false
```

<a id="sym-791623"></a>

## UE::FSdfLayerBase::GetRealPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 436 · function

```
FString UE::FSdfLayerBase::GetRealPath() const
```

AST · строки 436–447

```
438 Ветка препроцессора — #if USE_USD_SDK
439   Если (const PtrType& Ptr = Impl->GetInner())
441     Объявляет — FScopedUsdAllocs UsdAllocs;
442     Возвращает FString(UTF8_TO_TCHAR(Ptr->GetRealPath().c_str()))
446 Возвращает FString()
```

<a id="sym-791624"></a>

## UE::FSdfLayerBase::GetIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 450 · function

```
FString UE::FSdfLayerBase::GetIdentifier() const
```

AST · строки 450–461

```
452 Ветка препроцессора — #if USE_USD_SDK
453   Если (const PtrType& Ptr = Impl->GetInner())
455     Объявляет — FScopedUsdAllocs UsdAllocs;
456     Возвращает FString(UTF8_TO_TCHAR(Ptr->GetIdentifier().c_str()))
460 Возвращает FString()
```

<a id="sym-791625"></a>

## UE::FSdfLayerBase::GetDisplayName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 464 · function

```
FString UE::FSdfLayerBase::GetDisplayName() const
```

AST · строки 464–475

```
466 Ветка препроцессора — #if USE_USD_SDK
467   Если (const PtrType& Ptr = Impl->GetInner())
469     Объявляет — FScopedUsdAllocs UsdAllocs;
470     Возвращает FString(UTF8_TO_TCHAR(Ptr->GetDisplayName().c_str()))
474 Возвращает FString()
```

<a id="sym-791626"></a>

## UE::FSdfLayerBase::ComputeAbsolutePath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 478 · function

```
FString UE::FSdfLayerBase::ComputeAbsolutePath(const FString & AssetPath) const
```

AST · строки 478–489

```
480 Ветка препроцессора — #if USE_USD_SDK
481   Если (const PtrType& Ptr = Impl->GetInner())
483     Объявляет — FScopedUsdAllocs UsdAllocs;
484     Возвращает FString(UTF8_TO_TCHAR(Ptr->ComputeAbsolutePath(TCHAR_TO_UTF8(*AssetPath)).c_str()))
488 Возвращает FString()
```

<a id="sym-791627"></a>

## UE::FSdfLayerBase::HasStartTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 492 · function

```
bool UE::FSdfLayerBase::HasStartTimeCode() const
```

AST · строки 492–502

```
494 Ветка препроцессора — #if USE_USD_SDK
495   Если (const PtrType& Ptr = Impl->GetInner())
497     Возвращает Ptr->HasStartTimeCode()
501 Возвращает false
```

<a id="sym-791628"></a>

## UE::FSdfLayerBase::HasEndTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 505 · function

```
bool UE::FSdfLayerBase::HasEndTimeCode() const
```

AST · строки 505–515

```
507 Ветка препроцессора — #if USE_USD_SDK
508   Если (const PtrType& Ptr = Impl->GetInner())
510     Возвращает Ptr->HasEndTimeCode()
514 Возвращает false
```

<a id="sym-791629"></a>

## UE::FSdfLayerBase::GetStartTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 518 · function

```
double UE::FSdfLayerBase::GetStartTimeCode() const
```

AST · строки 518–528

```
520 Ветка препроцессора — #if USE_USD_SDK
521   Если (const PtrType& Ptr = Impl->GetInner())
523     Возвращает Ptr->GetStartTimeCode()
527 Возвращает 0.0
```

<a id="sym-791630"></a>

## UE::FSdfLayerBase::GetEndTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 531 · function

```
double UE::FSdfLayerBase::GetEndTimeCode() const
```

AST · строки 531–541

```
533 Ветка препроцессора — #if USE_USD_SDK
534   Если (const PtrType& Ptr = Impl->GetInner())
536     Возвращает Ptr->GetEndTimeCode()
540 Возвращает 0.0
```

<a id="sym-791631"></a>

## UE::FSdfLayerBase::SetStartTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 544 · function

```
void UE::FSdfLayerBase::SetStartTimeCode(double TimeCode)
```

AST · строки 544–555

```
546 Ветка препроцессора — #if USE_USD_SDK
547   Если (PtrType& Ptr = Impl->GetInner())
549     Если (!Ptr->HasStartTimeCode() || !FMath::IsNearlyEqual(TimeCode, Ptr->GetStartTimeCode()))
551       Вызывает Ptr->SetStartTimeCode(TimeCode)
```

<a id="sym-791632"></a>

## UE::FSdfLayerBase::SetEndTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 558 · function

```
void UE::FSdfLayerBase::SetEndTimeCode(double TimeCode)
```

AST · строки 558–569

```
560 Ветка препроцессора — #if USE_USD_SDK
561   Если (PtrType& Ptr = Impl->GetInner())
563     Если (!Ptr->HasEndTimeCode() || !FMath::IsNearlyEqual(TimeCode, Ptr->GetEndTimeCode()))
565       Вызывает Ptr->SetEndTimeCode(TimeCode)
```

<a id="sym-791633"></a>

## UE::FSdfLayerBase::HasTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 572 · function

```
bool UE::FSdfLayerBase::HasTimeCodesPerSecond() const
```

AST · строки 572–582

```
574 Ветка препроцессора — #if USE_USD_SDK
575   Если (const PtrType& Ptr = Impl->GetInner())
577     Возвращает Ptr->HasTimeCodesPerSecond()
581 Возвращает false
```

<a id="sym-791634"></a>

## UE::FSdfLayerBase::GetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 585 · function

```
double UE::FSdfLayerBase::GetTimeCodesPerSecond() const
```

AST · строки 585–595

```
587 Ветка препроцессора — #if USE_USD_SDK
588   Если (const PtrType& Ptr = Impl->GetInner())
590     Возвращает Ptr->GetTimeCodesPerSecond()
594 Возвращает 0.0
```

<a id="sym-791635"></a>

## UE::FSdfLayerBase::SetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 598 · function

```
void UE::FSdfLayerBase::SetTimeCodesPerSecond(double TimeCodesPerSecond)
```

AST · строки 598–606

```
600 Ветка препроцессора — #if USE_USD_SDK
601   Если (PtrType& Ptr = Impl->GetInner())
603     Возвращает Ptr->SetTimeCodesPerSecond(TimeCodesPerSecond)
```

<a id="sym-791636"></a>

## UE::FSdfLayerBase::HasFramesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 609 · function

```
bool UE::FSdfLayerBase::HasFramesPerSecond() const
```

AST · строки 609–619

```
611 Ветка препроцессора — #if USE_USD_SDK
612   Если (const PtrType& Ptr = Impl->GetInner())
614     Возвращает Ptr->HasFramesPerSecond()
618 Возвращает false
```

<a id="sym-791637"></a>

## UE::FSdfLayerBase::GetFramesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 622 · function

```
double UE::FSdfLayerBase::GetFramesPerSecond() const
```

AST · строки 622–632

```
624 Ветка препроцессора — #if USE_USD_SDK
625   Если (const PtrType& Ptr = Impl->GetInner())
627     Возвращает Ptr->GetFramesPerSecond()
631 Возвращает 0.0
```

<a id="sym-791638"></a>

## UE::FSdfLayerBase::SetFramesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 635 · function

```
void UE::FSdfLayerBase::SetFramesPerSecond(double FramesPerSecond)
```

AST · строки 635–643

```
637 Ветка препроцессора — #if USE_USD_SDK
638   Если (PtrType& Ptr = Impl->GetInner())
640     Возвращает Ptr->SetFramesPerSecond(FramesPerSecond)
```

<a id="sym-791639"></a>

## UE::FSdfLayerBase::GetSubLayerPaths

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 646 · function

```
TArray<FString> UE::FSdfLayerBase::GetSubLayerPaths() const
```

AST · строки 646–664

```
648 Объявляет — TArray<FString> SubLayerPaths;
650 Ветка препроцессора — #if USE_USD_SDK
651   Если (const PtrType& Ptr = Impl->GetInner())
653     Объявляет — FScopedUsdAllocs UsdAllocs;
655     Перебор — for (const std::string& SubLayerPath : Ptr->GetSubLayerPaths())
657       Объявляет — const auto ConvertedPath = StringCast<TCHAR>(reinterpret_cast<const UTF8CHAR*>(SubLayerPath.c_str()));
658       Вызывает SubLayerPaths.Emplace(ConvertedPath.Get())
663 Возвращает SubLayerPaths
```

<a id="sym-791640"></a>

## UE::FSdfLayerBase::SetSubLayerPaths

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 667 · function

```
void UE::FSdfLayerBase::SetSubLayerPaths(const TArray<FString> & NewPaths)
```

AST · строки 667–687

```
669 Ветка препроцессора — #if USE_USD_SDK
670   Если (const PtrType& Ptr = Impl->GetInner())
672     Объявляет — FScopedUsdAllocs UsdAllocs;
674     Объявляет — std::vector<std::string> SubLayerPaths;
675     Вызывает SubLayerPaths.reserve(NewPaths.Num())
677     Перебор — for (const FString& NewPath : NewPaths)
679       Объявляет — const auto ConvertedPath = StringCast<UTF8CHAR>(*NewPath);
680       Объявляет — std::string SubLayerPath = reinterpret_cast<const char*>(ConvertedPath.Get());
681       Вызывает SubLayerPaths.push_back(MoveTemp(SubLayerPath))
684     Вызывает Ptr->SetSubLayerPaths(SubLayerPaths)
```

<a id="sym-791641"></a>

## UE::FSdfLayerBase::GetNumSubLayerPaths

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 690 · function

```
int64 UE::FSdfLayerBase::GetNumSubLayerPaths() const
```

AST · строки 690–700

```
692 Ветка препроцессора — #if USE_USD_SDK
693   Если (const PtrType& Ptr = Impl->GetInner())
695     Возвращает (int64)Ptr->GetNumSubLayerPaths()
699 Возвращает 0
```

<a id="sym-791642"></a>

## UE::FSdfLayerBase::InsertSubLayerPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 703 · function

```
void UE::FSdfLayerBase::InsertSubLayerPath(const FString & Path,int32 Index)
```

AST · строки 703–715

```
705 Ветка препроцессора — #if USE_USD_SDK
706   Если (const PtrType& Ptr = Impl->GetInner())
708     Объявляет — FScopedUsdAllocs UsdAllocs;
710     Объявляет — const auto ConvertedPath = StringCast<UTF8CHAR>(*Path);
711     Объявляет — std::string SubLayerPath = reinterpret_cast<const char*>(ConvertedPath.Get());
712     Вызывает Ptr->InsertSubLayerPath(MoveTemp(SubLayerPath), Index)
```

<a id="sym-791643"></a>

## UE::FSdfLayerBase::RemoveSubLayerPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 718 · function

```
void UE::FSdfLayerBase::RemoveSubLayerPath(int32 Index)
```

AST · строки 718–726

```
720 Ветка препроцессора — #if USE_USD_SDK
721   Если (const PtrType& Ptr = Impl->GetInner())
723     Вызывает Ptr->RemoveSubLayerPath(Index)
```

<a id="sym-791644"></a>

## UE::FSdfLayerBase::GetSubLayerOffsets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 729 · function

```
TArray<FSdfLayerOffset> UE::FSdfLayerBase::GetSubLayerOffsets() const
```

AST · строки 729–753

```
731 Объявляет — TArray<FSdfLayerOffset> SubLayerOffsets;
733 Ветка препроцессора — #if USE_USD_SDK
734   Если (const PtrType& Ptr = Impl->GetInner())
736     Объявляет — FScopedUsdAllocs UsdAllocs;
738     Перебор — for (const pxr::SdfLayerOffset& SubLayerOffset : Ptr->GetSubLayerOffsets())
740       Если (SubLayerOffset.IsValid())
742         Вызывает SubLayerOffsets.Emplace(SubLayerOffset.GetOffset(), SubLayerOffset.GetScale())
744       Иначе
746         Вызывает SubLayerOffsets.AddDefaulted()
752 Возвращает SubLayerOffsets
```

<a id="sym-791645"></a>

## UE::FSdfLayerBase::GetSubLayerOffset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 756 · function

```
FSdfLayerOffset UE::FSdfLayerBase::GetSubLayerOffset(int32 Index) const
```

AST · строки 756–772

```
758 Ветка препроцессора — #if USE_USD_SDK
759   Если (const PtrType& Ptr = Impl->GetInner())
761     Объявляет — FScopedUsdAllocs UsdAllocs;
763     Объявляет — const pxr::SdfLayerOffset& SubLayerOffset = Ptr->GetSubLayerOffset(Index);
764     Если (SubLayerOffset.IsValid())
766       Возвращает FSdfLayerOffset(SubLayerOffset.GetOffset(), SubLayerOffset.GetScale())
771 Возвращает FSdfLayerOffset{}
```

<a id="sym-791646"></a>

## UE::FSdfLayerBase::SetSubLayerOffset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 775 · function

```
void UE::FSdfLayerBase::SetSubLayerOffset(const FSdfLayerOffset & Offset,int32 Index)
```

AST · строки 775–786

```
777 Ветка препроцессора — #if USE_USD_SDK
778   Если (PtrType& Ptr = Impl->GetInner())
780     Объявляет — FScopedUsdAllocs UsdAllocs;
782     Объявляет — pxr::SdfLayerOffset UsdLayerOffset(Offset.Offset, Offset.Scale);
783     Вызывает Ptr->SetSubLayerOffset(MoveTemp(UsdLayerOffset), Index)
```

<a id="sym-791647"></a>

## UE::FSdfLayerBase::HasSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 789 · function

```
bool UE::FSdfLayerBase::HasSpec(const FSdfPath & Path) const
```

AST · строки 789–799

```
791 Ветка препроцессора — #if USE_USD_SDK
792   Если (const PtrType& Ptr = Impl->GetInner())
794     Возвращает Ptr->HasSpec(Path)
798 Возвращает false
```

<a id="sym-791648"></a>

## UE::FSdfLayerBase::GetPseudoRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 802 · function

```
FSdfPrimSpec UE::FSdfLayerBase::GetPseudoRoot() const
```

AST · строки 802–812

```
804 Ветка препроцессора — #if USE_USD_SDK
805   Если (const PtrType& Ptr = Impl->GetInner())
807     Возвращает FSdfPrimSpec{Ptr->GetPseudoRoot()}
811 Возвращает FSdfPrimSpec{}
```

<a id="sym-791649"></a>

## UE::FSdfLayerBase::GetPrimAtPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 815 · function

```
FSdfPrimSpec UE::FSdfLayerBase::GetPrimAtPath(const FSdfPath & Path) const
```

AST · строки 815–825

```
817 Ветка препроцессора — #if USE_USD_SDK
818   Если (const PtrType& Ptr = Impl->GetInner())
820     Возвращает FSdfPrimSpec{Ptr->GetPrimAtPath(Path)}
824 Возвращает FSdfPrimSpec{}
```

<a id="sym-791650"></a>

## UE::FSdfLayerBase::ListTimeSamplesForPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 828 · function

```
TSet<double> UE::FSdfLayerBase::ListTimeSamplesForPath(const FSdfPath & Path) const
```

AST · строки 828–847

```
830 Объявляет — TSet<double> TimeSamples;
832 Ветка препроцессора — #if USE_USD_SDK
833   Если (const PtrType& Ptr = Impl->GetInner())
835     Объявляет — FScopedUsdAllocs UsdAllocs;
837     Объявляет — std::set<double> UsdTimeSamples = Ptr->ListTimeSamplesForPath(Path);
839     Перебор — for (double UsdTimeSample : UsdTimeSamples)
841       Вызывает TimeSamples.Add(UsdTimeSample)
846 Возвращает TimeSamples
```

<a id="sym-791651"></a>

## UE::FSdfLayerBase::EraseTimeSample

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 850 · function

```
void UE::FSdfLayerBase::EraseTimeSample(const FSdfPath & Path,double Time)
```

AST · строки 850–858

```
852 Ветка препроцессора — #if USE_USD_SDK
853   Если (PtrType& Ptr = Impl->GetInner())
855     Возвращает Ptr->EraseTimeSample(Path, Time)
```

<a id="sym-791652"></a>

## UE::FSdfLayerBase::IsDirty

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 861 · function

```
bool UE::FSdfLayerBase::IsDirty() const
```

AST · строки 861–871

```
863 Ветка препроцессора — #if USE_USD_SDK
864   Если (const PtrType& Ptr = Impl->GetInner())
866     Возвращает Ptr->IsDirty()
870 Возвращает false
```

<a id="sym-791653"></a>

## UE::FSdfLayerBase::IsEmpty

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 874 · function

```
bool UE::FSdfLayerBase::IsEmpty() const
```

AST · строки 874–884

```
876 Ветка препроцессора — #if USE_USD_SDK
877   Если (const PtrType& Ptr = Impl->GetInner())
879     Возвращает Ptr->IsEmpty()
883 Возвращает false
```

<a id="sym-791654"></a>

## UE::FSdfLayerBase::IsAnonymous

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 887 · function

```
bool UE::FSdfLayerBase::IsAnonymous() const
```

AST · строки 887–897

```
889 Ветка препроцессора — #if USE_USD_SDK
890   Если (const PtrType& Ptr = Impl->GetInner())
892     Возвращает Ptr->IsAnonymous()
896 Возвращает false
```

<a id="sym-791655"></a>

## UE::FSdfLayerBase::Export

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 900 · function

```
bool UE::FSdfLayerBase::Export(const TCHAR * Filename,const FString & Comment,const TMap<FString,FString> & FileFormatArguments) const
```

AST · строки 900–918

```
902 Ветка препроцессора — #if USE_USD_SDK
903   Если (const PtrType& Ptr = Impl->GetInner())
905     Объявляет — FScopedUsdAllocs Allocs;
907     Объявляет — std::map<std::string, std::string> UsdFileFormatArguments;
908     Перебор — for (const TPair<FString, FString>& Pair : FileFormatArguments)
910       Вызывает UsdFileFormatArguments.insert({TCHAR_TO_UTF8(*Pair.Key), TCHAR_TO_UTF8(*Pair.Value)})
913     Возвращает Ptr->Export(TCHAR_TO_UTF8(Filename), TCHAR_TO_UTF8(*Comment), UsdFileFormatArguments)
917 Возвращает false
```

<a id="sym-791656"></a>

## UE::FSdfLayerBase::Clear

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 921 · function

```
void UE::FSdfLayerBase::Clear()
```

AST · строки 921–929

```
923 Ветка препроцессора — #if USE_USD_SDK
924   Если (const PtrType& Ptr = Impl->GetInner())
926     Возвращает Ptr->Clear()
```

<a id="sym-791657"></a>

## UE::FSdfLayerBase::Reload

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 932 · function

```
void UE::FSdfLayerBase::Reload(bool bForce)
```

AST · строки 932–940

```
934 Ветка препроцессора — #if USE_USD_SDK
935   Если (const PtrType& Ptr = Impl->GetInner())
937     Вызывает Ptr->Reload(bForce)
```

<a id="sym-791658"></a>

## UE::FSdfLayerUtils::SdfComputeAssetPathRelativeToLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 942 · function

```
FString UE::FSdfLayerUtils::SdfComputeAssetPathRelativeToLayer(const FSdfLayer & Anchor,const TCHAR * AssetPath)
```

AST · строки 942–950

```
944 Ветка препроцессора — #if USE_USD_SDK
945   Объявляет — FScopedUsdAllocs UsdAllocs;
946   Возвращает FString(UTF8_TO_TCHAR(pxr::SdfComputeAssetPathRelativeToLayer(pxr::SdfLayerRefPtr(Anchor), TCHAR_TO_UTF8(AssetPath)).c_str()))
947   Ветка препроцессора — #else
948     Возвращает FString()
```

<a id="sym-791659"></a>

## UE::FSdfLayerBase::IsMuted

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 953 · function

```
bool UE::FSdfLayerBase::IsMuted() const
```

AST · строки 953–963

```
955 Ветка препроцессора — #if USE_USD_SDK
956   Если (const PtrType& Ptr = Impl->GetInner())
958     Возвращает Ptr->IsMuted()
962 Возвращает false
```

<a id="sym-791660"></a>

## UE::FSdfLayerBase::SetMuted

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfLayer.cpp, строка 966 · function

```
void UE::FSdfLayerBase::SetMuted(bool bMuted)
```

AST · строки 966–974

```
968 Ветка препроцессора — #if USE_USD_SDK
969   Если (PtrType& Ptr = Impl->GetInner())
971     Возвращает Ptr->SetMuted(bMuted)
```

<a id="sym-791661"></a>

## UE::Internal::FSdfPathImpl::FSdfPathImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 20 · prototype

```
UE::Internal::FSdfPathImpl::FSdfPathImpl()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791662"></a>

## UE::Internal::FSdfPathImpl::FSdfPathImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 27 · function

```
UE::Internal::FSdfPathImpl::FSdfPathImpl(const pxr::SdfPath & InSdfPath)
```

AST · строки 27–33

```
28 Инициализирует — : PxrSdfPath(InSdfPath)
30 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
31   Записывает в DebugPath значение FString(UTF8_TO_TCHAR(PxrSdfPath.Get().GetString().c_str()))
```

<a id="sym-791663"></a>

## UE::Internal::FSdfPathImpl::FSdfPathImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 35 · function

```
UE::Internal::FSdfPathImpl::FSdfPathImpl(pxr::SdfPath && InSdfPath)
```

AST · строки 35–41

```
36 Инициализирует — : PxrSdfPath(MoveTemp(InSdfPath))
38 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
39   Записывает в DebugPath значение FString(UTF8_TO_TCHAR(PxrSdfPath.Get().GetString().c_str()))
```

<a id="sym-791664"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 48 · function

```
UE::FSdfPath::FSdfPath()
```

AST · строки 48–52

```
50 Объявляет — FScopedUnrealAllocs UnrealAllocs;
51 Записывает в Impl значение MakeUnique<Internal::FSdfPathImpl>()
```

<a id="sym-791665"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 54 · function

```
UE::FSdfPath::FSdfPath(const FSdfPath & Other)
```

AST · строки 54–60

```
56 Ветка препроцессора — #if USE_USD_SDK
57   Объявляет — FScopedUnrealAllocs UnrealAllocs;
58   Записывает в Impl значение MakeUnique<Internal::FSdfPathImpl>(Other.Impl->PxrSdfPath.Get())
```

<a id="sym-791666"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 62 · prototype

```
UE::FSdfPath::FSdfPath(FSdfPath && Other)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791667"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 64 · function

```
UE::FSdfPath::FSdfPath(const TCHAR * InPath)
```

AST · строки 64–73

```
66 Ветка препроцессора — #if USE_USD_SDK
67   Объявляет — FScopedUnrealAllocs UnrealAllocs;
68   Записывает в Impl значение MakeUnique<Internal::FSdfPathImpl>( FCString::Strlen(InPath) == 0 ? pxr::SdfPath() // USD gives a warning if we construct with an empty string : pxr::SdfPath(TCHAR_TO_UTF8(InPath)) )
```

<a id="sym-791668"></a>

## UE::FSdfPath::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 75 · function

```
FSdfPath & UE::FSdfPath::operator =(const FSdfPath & Other)
```

Границы Ctags · строки 75–82

```
77 Ветка препроцессора — #if USE_USD_SDK
78   Объявляет — FScopedUnrealAllocs UnrealAllocs;
79   Записывает в Impl значение MakeUnique<Internal::FSdfPathImpl>(Other.Impl->PxrSdfPath.Get())
81 Возвращает *this
```

<a id="sym-791669"></a>

## UE::FSdfPath::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 84 · function

```
FSdfPath & UE::FSdfPath::operator =(FSdfPath && Other)
```

Границы Ctags · строки 84–90

```
86 Объявляет — FScopedUnrealAllocs UnrealAllocs;
87 Записывает в Impl значение MoveTemp(Other.Impl)
89 Возвращает *this
```

<a id="sym-791670"></a>

## UE::FSdfPath::~FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 92 · function

```
UE::FSdfPath::~FSdfPath()
```

AST · строки 92–96

```
94 Объявляет — FScopedUnrealAllocs UnrealAllocs;
95 Вызывает Impl.Reset()
```

<a id="sym-791671"></a>

## UE::FSdfPath::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 98 · function

```
bool UE::FSdfPath::operator ==(const FSdfPath & Other) const
```

AST · строки 98–105

```
100 Ветка препроцессора — #if USE_USD_SDK
101   Возвращает Impl->PxrSdfPath.Get() == Other.Impl->PxrSdfPath.Get()
102   Ветка препроцессора — #else
103     Возвращает false
```

<a id="sym-791672"></a>

## UE::FSdfPath::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 107 · function

```
bool UE::FSdfPath::operator !=(const FSdfPath & Other) const
```

AST · строки 107–110

```
109 Возвращает !(*this == Other)
```

<a id="sym-791673"></a>

## UE::FSdfPath::operator <

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 112 · function

```
bool UE::FSdfPath::operator <(const FSdfPath & Other) const
```

AST · строки 112–119

```
114 Ветка препроцессора — #if USE_USD_SDK
115   Возвращает Impl->PxrSdfPath.Get() < Other.Impl->PxrSdfPath.Get()
116   Ветка препроцессора — #else
117     Возвращает false
```

<a id="sym-791674"></a>

## UE::FSdfPath::operator <=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 121 · function

```
bool UE::FSdfPath::operator <=(const FSdfPath & Other) const
```

AST · строки 121–128

```
123 Ветка препроцессора — #if USE_USD_SDK
124   Возвращает Impl->PxrSdfPath.Get() <= Other.Impl->PxrSdfPath.Get()
125   Ветка препроцессора — #else
126     Возвращает false
```

<a id="sym-791675"></a>

## UE::GetTypeHash

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 130 · function

```
uint32 UE::GetTypeHash(const UE::FSdfPath & Path)
```

AST · строки 130–138

```
132 Объявляет — uint32 Result = 0;
133 Ветка препроцессора — #if USE_USD_SDK
134   Объявляет — FScopedUnrealAllocs UnrealAllocs;
135   Записывает в Result значение static_cast<uint32>(Path.Impl->PxrSdfPath.Get().GetHash())
137 Возвращает Result
```

<a id="sym-791676"></a>

## UE::operator <<

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 140 · function

```
FArchive & UE::operator <<(FArchive & Ar,UE::FSdfPath & Path)
```

Границы Ctags · строки 140–156

```
142 Если (Ar.IsSaving())
144   Объявляет — FString String = Path.GetString();
145   Операция — Ar << String
147 Иначе
147   Если (Ar.IsLoading())
149     Объявляет — FString String;
150     Операция — Ar << String
152     Записывает в Path значение UE::FSdfPath{*String}
155 Возвращает Ar
```

<a id="sym-791677"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 159 · function

```
UE::FSdfPath::FSdfPath(const pxr::SdfPath & InSdfPath)
```

AST · строки 159–162

```
160 Инициализирует — : Impl(MakeUnique<Internal::FSdfPathImpl>(InSdfPath))
161 Пустое тело функции.
```

<a id="sym-791678"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 164 · function

```
UE::FSdfPath::FSdfPath(pxr::SdfPath && InSdfPath)
```

AST · строки 164–167

```
165 Инициализирует — : Impl(MakeUnique<Internal::FSdfPathImpl>(MoveTemp(InSdfPath)))
166 Пустое тело функции.
```

<a id="sym-791679"></a>

## UE::FSdfPath::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 169 · function

```
FSdfPath & UE::FSdfPath::operator =(const pxr::SdfPath & InSdfPath)
```

Границы Ctags · строки 169–174

```
171 Объявляет — FScopedUnrealAllocs UnrealAllocs;
172 Записывает в Impl значение MakeUnique<Internal::FSdfPathImpl>(InSdfPath)
173 Возвращает *this
```

<a id="sym-791680"></a>

## UE::FSdfPath::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 176 · function

```
FSdfPath & UE::FSdfPath::operator =(pxr::SdfPath && InSdfPath)
```

Границы Ctags · строки 176–181

```
178 Объявляет — FScopedUnrealAllocs UnrealAllocs;
179 Записывает в Impl значение MakeUnique<Internal::FSdfPathImpl>(MoveTemp(InSdfPath))
180 Возвращает *this
```

<a id="sym-791681"></a>

## UE::FSdfPath::operator pxr::SdfPath&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 183 · function

```
UE::FSdfPath::operator pxr::SdfPath&()
```

Возвращает результат Impl->PxrSdfPath.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183–186

```
185 Возвращает Impl->PxrSdfPath.Get()
```

<a id="sym-791682"></a>

## UE::FSdfPath::operator const pxr::SdfPath&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 188 · function

```
UE::FSdfPath::operator const pxr::SdfPath&() const
```

Возвращает результат Impl->PxrSdfPath.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188–191

```
190 Возвращает Impl->PxrSdfPath.Get()
```

<a id="sym-791683"></a>

## UE::FSdfPath::AbsoluteRootPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 194 · function

```
const FSdfPath & UE::FSdfPath::AbsoluteRootPath()
```

Границы Ctags · строки 194–203

```
196 Ветка препроцессора — #if USE_USD_SDK
197   Объявляет — static FSdfPath AbsoluteRootPath(pxr::SdfPath::AbsoluteRootPath());
198   Возвращает AbsoluteRootPath
199   Ветка препроцессора — #else
200     Объявляет — static FSdfPath AbsoluteRootPath;
201     Возвращает AbsoluteRootPath
```

<a id="sym-791684"></a>

## UE::FSdfPath::IsValidPathString

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 205 · function

```
bool UE::FSdfPath::IsValidPathString(const TCHAR * PathString,FString * OutErrorMessage)
```

AST · строки 205–225

```
207 Ветка препроцессора — #if USE_USD_SDK
208   Объявляет — FScopedUsdAllocs Allocs;
210   Объявляет — std::string ErrorMessage;
211   Объявляет — const bool bIsValid = pxr::SdfPath::IsValidPathString( TCHAR_TO_UTF8(PathString), OutErrorMessage ? &ErrorMessage : nullptr );
216   Если (OutErrorMessage)
218     Записывает в *OutErrorMessage значение FString(UTF8_TO_TCHAR(ErrorMessage.c_str()))
221   Возвращает bIsValid
222   Ветка препроцессора — #else
223     Возвращает false
```

<a id="sym-791685"></a>

## UE::FSdfPath::IsEmpty

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 227 · function

```
bool UE::FSdfPath::IsEmpty() const
```

AST · строки 227–234

```
229 Ветка препроцессора — #if USE_USD_SDK
230   Возвращает Impl->PxrSdfPath.Get().IsEmpty()
231   Ветка препроцессора — #else
232     Возвращает true
```

<a id="sym-791686"></a>

## UE::FSdfPath::IsAbsoluteRootPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 236 · function

```
bool UE::FSdfPath::IsAbsoluteRootPath() const
```

AST · строки 236–243

```
238 Ветка препроцессора — #if USE_USD_SDK
239   Возвращает Impl->PxrSdfPath.Get().IsAbsoluteRootPath()
240   Ветка препроцессора — #else
241     Возвращает false
```

<a id="sym-791687"></a>

## UE::FSdfPath::IsPrimPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 245 · function

```
bool UE::FSdfPath::IsPrimPath() const
```

AST · строки 245–252

```
247 Ветка препроцессора — #if USE_USD_SDK
248   Возвращает Impl->PxrSdfPath.Get().IsPrimPath()
249   Ветка препроцессора — #else
250     Возвращает false
```

<a id="sym-791688"></a>

## UE::FSdfPath::IsAbsoluteRootOrPrimPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 254 · function

```
bool UE::FSdfPath::IsAbsoluteRootOrPrimPath() const
```

AST · строки 254–261

```
256 Ветка препроцессора — #if USE_USD_SDK
257   Возвращает Impl->PxrSdfPath.Get().IsAbsoluteRootOrPrimPath()
258   Ветка препроцессора — #else
259     Возвращает false
```

<a id="sym-791689"></a>

## UE::FSdfPath::IsPrimPropertyPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 263 · function

```
bool UE::FSdfPath::IsPrimPropertyPath() const
```

AST · строки 263–270

```
265 Ветка препроцессора — #if USE_USD_SDK
266   Возвращает Impl->PxrSdfPath.Get().IsPrimPropertyPath()
267   Ветка препроцессора — #else
268     Возвращает false
```

<a id="sym-791690"></a>

## UE::FSdfPath::IsPropertyPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 272 · function

```
bool UE::FSdfPath::IsPropertyPath() const
```

AST · строки 272–279

```
274 Ветка препроцессора — #if USE_USD_SDK
275   Возвращает Impl->PxrSdfPath.Get().IsPropertyPath()
276   Ветка препроцессора — #else
277     Возвращает false
```

<a id="sym-791691"></a>

## UE::FSdfPath::IsRelationalAttributePath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 281 · function

```
bool UE::FSdfPath::IsRelationalAttributePath() const
```

AST · строки 281–288

```
283 Ветка препроцессора — #if USE_USD_SDK
284   Возвращает Impl->PxrSdfPath.Get().IsRelationalAttributePath()
285   Ветка препроцессора — #else
286     Возвращает false
```

<a id="sym-791692"></a>

## UE::FSdfPath::IsTargetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 290 · function

```
bool UE::FSdfPath::IsTargetPath() const
```

AST · строки 290–297

```
292 Ветка препроцессора — #if USE_USD_SDK
293   Возвращает Impl->PxrSdfPath.Get().IsTargetPath()
294   Ветка препроцессора — #else
295     Возвращает false
```

<a id="sym-791693"></a>

## UE::FSdfPath::GetName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 299 · function

```
FString UE::FSdfPath::GetName() const
```

AST · строки 299–306

```
301 Ветка препроцессора — #if USE_USD_SDK
302   Возвращает FString(UTF8_TO_TCHAR(Impl->PxrSdfPath.Get().GetName().c_str()))
303   Ветка препроцессора — #else
304     Возвращает FString()
```

<a id="sym-791694"></a>

## UE::FSdfPath::GetElementString

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 308 · function

```
FString UE::FSdfPath::GetElementString() const
```

AST · строки 308–315

```
310 Ветка препроцессора — #if USE_USD_SDK
311   Возвращает FString(UTF8_TO_TCHAR(Impl->PxrSdfPath.Get().GetElementString().c_str()))
312   Ветка препроцессора — #else
313     Возвращает FString()
```

<a id="sym-791695"></a>

## UE::FSdfPath::GetAbsoluteRootOrPrimPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 317 · function

```
FSdfPath UE::FSdfPath::GetAbsoluteRootOrPrimPath() const
```

AST · строки 317–324

```
319 Ветка препроцессора — #if USE_USD_SDK
320   Возвращает FSdfPath(Impl->PxrSdfPath.Get().GetAbsoluteRootOrPrimPath())
321   Ветка препроцессора — #else
322     Возвращает FSdfPath()
```

<a id="sym-791696"></a>

## UE::FSdfPath::ReplaceName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 326 · function

```
FSdfPath UE::FSdfPath::ReplaceName(const TCHAR * NewLeafName) const
```

AST · строки 326–333

```
328 Ветка препроцессора — #if USE_USD_SDK
329   Возвращает FSdfPath(Impl->PxrSdfPath.Get().ReplaceName(pxr::TfToken(TCHAR_TO_UTF8(NewLeafName))))
330   Ветка препроцессора — #else
331     Возвращает FSdfPath()
```

<a id="sym-791697"></a>

## UE::FSdfPath::ReplacePrefix

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 335 · function

```
FSdfPath UE::FSdfPath::ReplacePrefix(const UE::FSdfPath & OldPrefix,const UE::FSdfPath & NewPrefix,bool FixTargetPaths) const
```

AST · строки 335–344

```
339 Ветка препроцессора — #if USE_USD_SDK
340   Возвращает FSdfPath(Impl->PxrSdfPath.Get().ReplacePrefix(OldPrefix, NewPrefix, FixTargetPaths))
341   Ветка препроцессора — #else
342     Возвращает FSdfPath()
```

<a id="sym-791698"></a>

## UE::FSdfPath::GetParentPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 346 · function

```
FSdfPath UE::FSdfPath::GetParentPath() const
```

AST · строки 346–353

```
348 Ветка препроцессора — #if USE_USD_SDK
349   Возвращает FSdfPath(Impl->PxrSdfPath.Get().GetParentPath())
350   Ветка препроцессора — #else
351     Возвращает FSdfPath()
```

<a id="sym-791699"></a>

## UE::FSdfPath::GetPrimPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 355 · function

```
FSdfPath UE::FSdfPath::GetPrimPath() const
```

AST · строки 355–362

```
357 Ветка препроцессора — #if USE_USD_SDK
358   Возвращает FSdfPath(Impl->PxrSdfPath.Get().GetPrimPath())
359   Ветка препроцессора — #else
360     Возвращает FSdfPath()
```

<a id="sym-791700"></a>

## UE::FSdfPath::AppendPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 364 · function

```
FSdfPath UE::FSdfPath::AppendPath(const UE::FSdfPath & NewRelativeSuffix) const
```

AST · строки 364–371

```
366 Ветка препроцессора — #if USE_USD_SDK
367   Возвращает FSdfPath(Impl->PxrSdfPath.Get().AppendPath(NewRelativeSuffix.Impl->PxrSdfPath.Get()))
368   Ветка препроцессора — #else
369     Возвращает FSdfPath()
```

<a id="sym-791701"></a>

## UE::FSdfPath::AppendChild

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 373 · function

```
FSdfPath UE::FSdfPath::AppendChild(const TCHAR * ChildName) const
```

AST · строки 373–380

```
375 Ветка препроцессора — #if USE_USD_SDK
376   Возвращает FSdfPath(Impl->PxrSdfPath.Get().AppendChild(pxr::TfToken(TCHAR_TO_UTF8(ChildName))))
377   Ветка препроцессора — #else
378     Возвращает FSdfPath()
```

<a id="sym-791702"></a>

## UE::FSdfPath::AppendProperty

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 382 · function

```
FSdfPath UE::FSdfPath::AppendProperty(FName PropertyName) const
```

AST · строки 382–389

```
384 Ветка препроцессора — #if USE_USD_SDK
385   Возвращает FSdfPath(Impl->PxrSdfPath.Get().AppendProperty(pxr::TfToken(TCHAR_TO_UTF8(*PropertyName.ToString()))))
386   Ветка препроцессора — #else
387     Возвращает FSdfPath()
```

<a id="sym-791703"></a>

## UE::FSdfPath::StripAllVariantSelections

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 391 · function

```
UE::FSdfPath UE::FSdfPath::StripAllVariantSelections() const
```

AST · строки 391–398

```
393 Ветка препроцессора — #if USE_USD_SDK
394   Возвращает UE::FSdfPath(Impl->PxrSdfPath.Get().StripAllVariantSelections())
395   Ветка препроцессора — #else
396     Возвращает UE::FSdfPath()
```

<a id="sym-791704"></a>

## UE::FSdfPath::GetString

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 400 · function

```
FString UE::FSdfPath::GetString() const
```

AST · строки 400–407

```
402 Ветка препроцессора — #if USE_USD_SDK
403   Возвращает FString(UTF8_TO_TCHAR(Impl->PxrSdfPath.Get().GetString().c_str()))
404   Ветка препроцессора — #else
405     Возвращает FString()
```

<a id="sym-791705"></a>

## UE::FSdfPath::GetPrefixes

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 409 · function

```
TArray<FSdfPath> UE::FSdfPath::GetPrefixes() const
```

AST · строки 409–424

```
411 Объявляет — TArray<FSdfPath> Result;
412 Ветка препроцессора — #if USE_USD_SDK
413   Объявляет — FScopedUsdAllocs Allocs;
415   Объявляет — std::vector<pxr::SdfPath> UsdPrefixes = Impl->PxrSdfPath.Get().GetPrefixes();
416   Вызывает Result.Reserve(UsdPrefixes.size())
418   Перебор — for (const pxr::SdfPath& UsdPrefix : UsdPrefixes)
420     Вызывает Result.Add(UE::FSdfPath{UTF8_TO_TCHAR(UsdPrefix.GetString().c_str())})
423 Возвращает Result
```

<a id="sym-791706"></a>

## UE::FSdfPath::GetPathElementCount

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 426 · function

```
int32 UE::FSdfPath::GetPathElementCount() const
```

AST · строки 426–435

```
428 Ветка препроцессора — #if USE_USD_SDK
429   Объявляет — FScopedUsdAllocs Allocs;
431   Возвращает static_cast<int32>(Impl->PxrSdfPath.Get().GetPathElementCount())
432   Ветка препроцессора — #else
433     Возвращает -1
```

<a id="sym-791707"></a>

## UE::FSdfPath::HasPrefix

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 437 · function

```
bool UE::FSdfPath::HasPrefix(const UE::FSdfPath & Prefix) const
```

AST · строки 437–444

```
439 Ветка препроцессора — #if USE_USD_SDK
440   Возвращает Impl->PxrSdfPath.Get().HasPrefix(Prefix)
441   Ветка препроцессора — #else
442     Возвращает false
```

<a id="sym-791708"></a>

## UE::FSdfPath::MakeAbsolutePath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 446 · function

```
FSdfPath UE::FSdfPath::MakeAbsolutePath(const UE::FSdfPath & Anchor) const
```

AST · строки 446–453

```
448 Ветка препроцессора — #if USE_USD_SDK
449   Возвращает FSdfPath(Impl->PxrSdfPath.Get().MakeAbsolutePath(Anchor.Impl->PxrSdfPath.Get()))
450   Ветка препроцессора — #else
451     Возвращает FSdfPath()
```

<a id="sym-791709"></a>

## UE::FSdfPath::MakeRelativePath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPath.cpp, строка 455 · function

```
FSdfPath UE::FSdfPath::MakeRelativePath(const UE::FSdfPath & Anchor) const
```

AST · строки 455–462

```
457 Ветка препроцессора — #if USE_USD_SDK
458   Возвращает FSdfPath(Impl->PxrSdfPath.Get().MakeRelativePath(Anchor.Impl->PxrSdfPath.Get()))
459   Ветка препроцессора — #else
460     Возвращает FSdfPath()
```

<a id="sym-791710"></a>

## UE::Internal::FSdfPayloadsProxyImpl::FSdfPayloadsProxyImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 26 · prototype

```
UE::Internal::FSdfPayloadsProxyImpl::FSdfPayloadsProxyImpl()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791711"></a>

## UE::Internal::FSdfPayloadsProxyImpl::FSdfPayloadsProxyImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 29 · function

```
UE::Internal::FSdfPayloadsProxyImpl::FSdfPayloadsProxyImpl(const pxr::SdfPayloadsProxy & InSdfPayloadsProxy)
```

AST · строки 29–32

```
30 Инициализирует — : PxrSdfPayloadsProxy(InSdfPayloadsProxy)
31 Пустое тело функции.
```

<a id="sym-791712"></a>

## UE::Internal::FSdfPayloadsProxyImpl::FSdfPayloadsProxyImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 34 · function

```
UE::Internal::FSdfPayloadsProxyImpl::FSdfPayloadsProxyImpl(pxr::SdfPayloadsProxy && InSdfPayloadsProxy)
```

AST · строки 34–37

```
35 Инициализирует — : PxrSdfPayloadsProxy(MoveTemp(InSdfPayloadsProxy))
36 Пустое тело функции.
```

<a id="sym-791713"></a>

## UE::FSdfPayloadsProxy::FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 44 · function

```
UE::FSdfPayloadsProxy::FSdfPayloadsProxy()
```

AST · строки 44–48

```
46 Объявляет — FScopedUnrealAllocs UnrealAllocs;
47 Записывает в Impl значение MakeUnique<Internal::FSdfPayloadsProxyImpl>()
```

<a id="sym-791714"></a>

## UE::FSdfPayloadsProxy::FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 50 · function

```
UE::FSdfPayloadsProxy::FSdfPayloadsProxy(const FSdfPayloadsProxy & Other)
```

AST · строки 50–56

```
52 Ветка препроцессора — #if USE_USD_SDK
53   Объявляет — FScopedUnrealAllocs UnrealAllocs;
54   Записывает в Impl значение MakeUnique<Internal::FSdfPayloadsProxyImpl>(Other.Impl->PxrSdfPayloadsProxy.Get())
```

<a id="sym-791715"></a>

## UE::FSdfPayloadsProxy::FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 58 · prototype

```
UE::FSdfPayloadsProxy::FSdfPayloadsProxy(FSdfPayloadsProxy && Other)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791716"></a>

## UE::FSdfPayloadsProxy::~FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 60 · function

```
UE::FSdfPayloadsProxy::~FSdfPayloadsProxy()
```

AST · строки 60–64

```
62 Объявляет — FScopedUnrealAllocs UnrealAllocs;
63 Вызывает Impl.Reset()
```

<a id="sym-791717"></a>

## UE::FSdfPayloadsProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 66 · function

```
FSdfPayloadsProxy & UE::FSdfPayloadsProxy::operator =(const FSdfPayloadsProxy & Other)
```

Границы Ctags · строки 66–73

```
68 Ветка препроцессора — #if USE_USD_SDK
69   Объявляет — FScopedUnrealAllocs UnrealAllocs;
70   Записывает в Impl значение MakeUnique<Internal::FSdfPayloadsProxyImpl>(Other.Impl->PxrSdfPayloadsProxy.Get())
72 Возвращает *this
```

<a id="sym-791718"></a>

## UE::FSdfPayloadsProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 75 · function

```
FSdfPayloadsProxy & UE::FSdfPayloadsProxy::operator =(FSdfPayloadsProxy && Other)
```

Границы Ctags · строки 75–81

```
77 Объявляет — FScopedUnrealAllocs UnrealAllocs;
78 Записывает в Impl значение MoveTemp(Other.Impl)
80 Возвращает *this
```

<a id="sym-791719"></a>

## UE::FSdfPayloadsProxy::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 83 · function

```
UE::FSdfPayloadsProxy::operator bool() const
```

Границы Ctags · строки 83–90

```
85 Ветка препроцессора — #if USE_USD_SDK
86   Возвращает (bool)Impl->PxrSdfPayloadsProxy.Get()
87   Ветка препроцессора — #else
88     Возвращает false
```

<a id="sym-791720"></a>

## UE::FSdfPayloadsProxy::FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 93 · function

```
UE::FSdfPayloadsProxy::FSdfPayloadsProxy(const pxr::SdfPayloadsProxy & InSdfPayloadsProxy)
```

AST · строки 93–97

```
95 Объявляет — FScopedUnrealAllocs UnrealAllocs;
96 Записывает в Impl значение MakeUnique<Internal::FSdfPayloadsProxyImpl>(InSdfPayloadsProxy)
```

<a id="sym-791721"></a>

## UE::FSdfPayloadsProxy::FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 99 · function

```
UE::FSdfPayloadsProxy::FSdfPayloadsProxy(pxr::SdfPayloadsProxy && InSdfPayloadsProxy)
```

AST · строки 99–103

```
101 Объявляет — FScopedUnrealAllocs UnrealAllocs;
102 Записывает в Impl значение MakeUnique<Internal::FSdfPayloadsProxyImpl>(MoveTemp(InSdfPayloadsProxy))
```

<a id="sym-791722"></a>

## UE::FSdfPayloadsProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 105 · function

```
FSdfPayloadsProxy & UE::FSdfPayloadsProxy::operator =(const pxr::SdfPayloadsProxy & InSdfPayloadsProxy)
```

Границы Ctags · строки 105–110

```
107 Объявляет — FScopedUnrealAllocs UnrealAllocs;
108 Записывает в Impl значение MakeUnique<Internal::FSdfPayloadsProxyImpl>(InSdfPayloadsProxy)
109 Возвращает *this
```

<a id="sym-791723"></a>

## UE::FSdfPayloadsProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 112 · function

```
FSdfPayloadsProxy & UE::FSdfPayloadsProxy::operator =(pxr::SdfPayloadsProxy && InSdfPayloadsProxy)
```

Границы Ctags · строки 112–117

```
114 Объявляет — FScopedUnrealAllocs UnrealAllocs;
115 Записывает в Impl значение MakeUnique<Internal::FSdfPayloadsProxyImpl>(MoveTemp(InSdfPayloadsProxy))
116 Возвращает *this
```

<a id="sym-791724"></a>

## UE::FSdfPayloadsProxy::operator pxr::SdfPayloadsProxy&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 119 · function

```
UE::FSdfPayloadsProxy::operator pxr::SdfPayloadsProxy&()
```

Возвращает результат Impl->PxrSdfPayloadsProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 119–122

```
121 Возвращает Impl->PxrSdfPayloadsProxy.Get()
```

<a id="sym-791725"></a>

## UE::FSdfPayloadsProxy::operator const pxr::SdfPayloadsProxy&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 124 · function

```
UE::FSdfPayloadsProxy::operator const pxr::SdfPayloadsProxy&() const
```

Возвращает результат Impl->PxrSdfPayloadsProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–127

```
126 Возвращает Impl->PxrSdfPayloadsProxy.Get()
```

<a id="sym-791726"></a>

## UE::FSdfPayloadsProxy::GetAppliedItems

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPayloadsProxy.cpp, строка 130 · function

```
TArray<FSdfPayload> UE::FSdfPayloadsProxy::GetAppliedItems() const
```

AST · строки 130–149

```
132 Объявляет — TArray<FSdfPayload> Result;
133 Ветка препроцессора — #if USE_USD_SDK
134   Объявляет — TUsdStore<std::vector<pxr::SdfPayload>> SdfPayloads = Impl->PxrSdfPayloadsProxy->GetAppliedItems();
135   Вызывает Result.Reserve(SdfPayloads->size())
137   Перебор — for (const pxr::SdfPayload& SdfPayload : *SdfPayloads)
139     Объявляет — const pxr::SdfLayerOffset& SdfOffset = SdfPayload.GetLayerOffset();
141     Вызывает Result.Add(FSdfPayload{ FString{UTF8_TO_TCHAR(SdfPayload.GetAssetPath().c_str())}, FSdfPath{SdfPayload.GetPrimPath()}, FSdfLayerOffset{SdfOffset.GetOffset(), SdfOffset.GetScale()} })
148 Возвращает Result
```

<a id="sym-791727"></a>

## UE::Internal::FSdfPrimSpecImpl::FSdfPrimSpecImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 28 · prototype

```
UE::Internal::FSdfPrimSpecImpl::FSdfPrimSpecImpl()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791728"></a>

## UE::Internal::FSdfPrimSpecImpl::FSdfPrimSpecImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 37 · function

```
UE::Internal::FSdfPrimSpecImpl::FSdfPrimSpecImpl(const pxr::SdfPrimSpecHandle & InSdfPrimSpec)
```

AST · строки 37–43

```
38 Инициализирует — : PxrSdfPrimSpec(InSdfPrimSpec)
40 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
41   Вызывает SetupDebugMembers()
```

<a id="sym-791729"></a>

## UE::Internal::FSdfPrimSpecImpl::FSdfPrimSpecImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 45 · function

```
UE::Internal::FSdfPrimSpecImpl::FSdfPrimSpecImpl(pxr::SdfPrimSpecHandle && InSdfPrimSpec)
```

AST · строки 45–51

```
46 Инициализирует — : PxrSdfPrimSpec(MoveTemp(InSdfPrimSpec))
48 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
49   Вызывает SetupDebugMembers()
```

<a id="sym-791730"></a>

## UE::Internal::FSdfPrimSpecImpl::SetupDebugMembers

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 54 · function

```
void UE::Internal::FSdfPrimSpecImpl::SetupDebugMembers()
```

AST · строки 54–65

```
56 Если (pxr::SdfPrimSpecHandle ValidSpec = PxrSdfPrimSpec.Get())
58   Записывает в DebugPath значение FString{UTF8_TO_TCHAR(ValidSpec->GetPath().GetString().c_str())}
60   Если (pxr::SdfLayerHandle ValidLayer = ValidSpec->GetLayer())
62     Записывает в DebugLayerPath значение FString{UTF8_TO_TCHAR(ValidLayer->GetIdentifier().c_str())}
```

<a id="sym-791731"></a>

## UE::FSdfPrimSpec::FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 73 · function

```
UE::FSdfPrimSpec::FSdfPrimSpec()
```

AST · строки 73–77

```
75 Объявляет — FScopedUnrealAllocs UnrealAllocs;
76 Записывает в Impl значение MakeUnique<Internal::FSdfPrimSpecImpl>()
```

<a id="sym-791732"></a>

## UE::FSdfPrimSpec::FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 79 · function

```
UE::FSdfPrimSpec::FSdfPrimSpec(const FSdfPrimSpec & Other)
```

AST · строки 79–85

```
81 Ветка препроцессора — #if USE_USD_SDK
82   Объявляет — FScopedUnrealAllocs UnrealAllocs;
83   Записывает в Impl значение MakeUnique<Internal::FSdfPrimSpecImpl>(Other.Impl->PxrSdfPrimSpec.Get())
```

<a id="sym-791733"></a>

## UE::FSdfPrimSpec::FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 87 · prototype

```
UE::FSdfPrimSpec::FSdfPrimSpec(FSdfPrimSpec && Other)
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791734"></a>

## UE::FSdfPrimSpec::~FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 89 · function

```
UE::FSdfPrimSpec::~FSdfPrimSpec()
```

AST · строки 89–93

```
91 Объявляет — FScopedUnrealAllocs UnrealAllocs;
92 Вызывает Impl.Reset()
```

<a id="sym-791735"></a>

## UE::FSdfPrimSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 95 · function

```
FSdfPrimSpec & UE::FSdfPrimSpec::operator =(const FSdfPrimSpec & Other)
```

Границы Ctags · строки 95–102

```
97 Ветка препроцессора — #if USE_USD_SDK
98   Объявляет — FScopedUnrealAllocs UnrealAllocs;
99   Записывает в Impl значение MakeUnique<Internal::FSdfPrimSpecImpl>(Other.Impl->PxrSdfPrimSpec.Get())
101 Возвращает *this
```

<a id="sym-791736"></a>

## UE::FSdfPrimSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 104 · function

```
FSdfPrimSpec & UE::FSdfPrimSpec::operator =(FSdfPrimSpec && Other)
```

Границы Ctags · строки 104–110

```
106 Объявляет — FScopedUnrealAllocs UnrealAllocs;
107 Записывает в Impl значение MoveTemp(Other.Impl)
109 Возвращает *this
```

<a id="sym-791737"></a>

## UE::FSdfPrimSpec::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 112 · function

```
UE::FSdfPrimSpec::operator bool() const
```

Границы Ctags · строки 112–119

```
114 Ветка препроцессора — #if USE_USD_SDK
115   Возвращает (bool)Impl->PxrSdfPrimSpec.Get()
116   Ветка препроцессора — #else
117     Возвращает false
```

<a id="sym-791738"></a>

## UE::FSdfPrimSpec::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 121 · function

```
bool UE::FSdfPrimSpec::operator ==(const FSdfPrimSpec & Other) const
```

AST · строки 121–128

```
123 Ветка препроцессора — #if USE_USD_SDK
124   Возвращает Impl->PxrSdfPrimSpec.Get() == Other.Impl->PxrSdfPrimSpec.Get()
125   Ветка препроцессора — #else
126     Возвращает false
```

<a id="sym-791739"></a>

## UE::FSdfPrimSpec::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 130 · function

```
bool UE::FSdfPrimSpec::operator !=(const FSdfPrimSpec & Other) const
```

AST · строки 130–133

```
132 Возвращает !(*this == Other)
```

<a id="sym-791740"></a>

## UE::FSdfPrimSpec::FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 136 · function

```
UE::FSdfPrimSpec::FSdfPrimSpec(const pxr::SdfPrimSpecHandle & InSdfPrimSpec)
```

AST · строки 136–140

```
138 Объявляет — FScopedUnrealAllocs UnrealAllocs;
139 Записывает в Impl значение MakeUnique<Internal::FSdfPrimSpecImpl>(InSdfPrimSpec)
```

<a id="sym-791741"></a>

## UE::FSdfPrimSpec::FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 142 · function

```
UE::FSdfPrimSpec::FSdfPrimSpec(pxr::SdfPrimSpecHandle && InSdfPrimSpec)
```

AST · строки 142–146

```
144 Объявляет — FScopedUnrealAllocs UnrealAllocs;
145 Записывает в Impl значение MakeUnique<Internal::FSdfPrimSpecImpl>(MoveTemp(InSdfPrimSpec))
```

<a id="sym-791742"></a>

## UE::FSdfPrimSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 148 · function

```
FSdfPrimSpec & UE::FSdfPrimSpec::operator =(const pxr::SdfPrimSpecHandle & InSdfPrimSpec)
```

Границы Ctags · строки 148–153

```
150 Объявляет — FScopedUnrealAllocs UnrealAllocs;
151 Записывает в Impl значение MakeUnique<Internal::FSdfPrimSpecImpl>(InSdfPrimSpec)
152 Возвращает *this
```

<a id="sym-791743"></a>

## UE::FSdfPrimSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 155 · function

```
FSdfPrimSpec & UE::FSdfPrimSpec::operator =(pxr::SdfPrimSpecHandle && InSdfPrimSpec)
```

Границы Ctags · строки 155–160

```
157 Объявляет — FScopedUnrealAllocs UnrealAllocs;
158 Записывает в Impl значение MakeUnique<Internal::FSdfPrimSpecImpl>(MoveTemp(InSdfPrimSpec))
159 Возвращает *this
```

<a id="sym-791744"></a>

## UE::FSdfPrimSpec::operator pxr::SdfPrimSpecHandle&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 162 · function

```
UE::FSdfPrimSpec::operator pxr::SdfPrimSpecHandle&()
```

Возвращает результат Impl->PxrSdfPrimSpec.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 162–165

```
164 Возвращает Impl->PxrSdfPrimSpec.Get()
```

<a id="sym-791745"></a>

## UE::FSdfPrimSpec::operator const pxr::SdfPrimSpecHandle&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 167 · function

```
UE::FSdfPrimSpec::operator const pxr::SdfPrimSpecHandle&() const
```

Возвращает результат Impl->PxrSdfPrimSpec.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 167–170

```
169 Возвращает Impl->PxrSdfPrimSpec.Get()
```

<a id="sym-791746"></a>

## UE::FSdfPrimSpec::GetSpecType

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 173 · function

```
ESdfSpecType UE::FSdfPrimSpec::GetSpecType() const
```

AST · строки 173–195

```
175 Ветка препроцессора — #if USE_USD_SDK
177   Операция — static_assert((int)ESdfSpecType::SdfSpecTypeUnknown == (int)pxr::SdfSpecType::SdfSpecTypeUnknown);
178   Операция — static_assert((int)ESdfSpecType::SdfSpecTypeAttribute == (int)pxr::SdfSpecType::SdfSpecTypeAttribute);
179   Операция — static_assert((int)ESdfSpecType::SdfSpecTypeConnection == (int)pxr::SdfSpecType::SdfSpecTypeConnection);
180   Операция — static_assert((int)ESdfSpecType::SdfSpecTypeExpression == (int)pxr::SdfSpecType::SdfSpecTypeExpression);
181   Операция — static_assert((int)ESdfSpecType::SdfSpecTypeMapper == (int)pxr::SdfSpecType::SdfSpecTypeMapper);
182   Операция — static_assert((int)ESdfSpecType::SdfSpecTypeMapperArg == (int)pxr::SdfSpecType::SdfSpecTypeMapperArg);
183   Операция — static_assert((int)ESdfSpecType::SdfSpecTypePrim == (int)pxr::SdfSpecType::SdfSpecTypePrim);
184   Операция — static_assert((int)ESdfSpecType::SdfSpecTypePseudoRoot == (int)pxr::SdfSpecType::SdfSpecTypePseudoRoot);
185   Операция — static_assert((int)ESdfSpecType::SdfSpecTypeRelationship == (int)pxr::SdfSpecType::SdfSpecTypeRelationship);
186   Операция — static_assert((int)ESdfSpecType::SdfSpecTypeRelationshipTarget == (int)pxr::SdfSpecType::SdfSpecTypeRelationshipTarget);
187   Операция — static_assert((int)ESdfSpecType::SdfSpecTypeVariant == (int)pxr::SdfSpecType::SdfSpecTypeVariant);
188   Операция — static_assert((int)ESdfSpecType::SdfSpecTypeVariantSet == (int)pxr::SdfSpecType::SdfSpecTypeVariantSet);
189   Операция — static_assert((int)ESdfSpecType::SdfNumSpecTypes == (int)pxr::SdfSpecType::SdfNumSpecTypes);
191   Возвращает static_cast<ESdfSpecType>(Impl->PxrSdfPrimSpec.Get()->GetSpecType())
192   Ветка препроцессора — #else
193     Возвращает ESdfSpecType::SdfSpecTypeUnknown
```

<a id="sym-791747"></a>

## UE::FSdfPrimSpec::GetLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 197 · function

```
FSdfLayerWeak UE::FSdfPrimSpec::GetLayer() const
```

AST · строки 197–204

```
199 Ветка препроцессора — #if USE_USD_SDK
200   Возвращает FSdfLayerWeak(Impl->PxrSdfPrimSpec.Get()->GetLayer())
201   Ветка препроцессора — #else
202     Возвращает FSdfLayerWeak()
```

<a id="sym-791748"></a>

## UE::FSdfPrimSpec::GetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 206 · function

```
FSdfPath UE::FSdfPrimSpec::GetPath() const
```

AST · строки 206–213

```
208 Ветка препроцессора — #if USE_USD_SDK
209   Возвращает FSdfPath(Impl->PxrSdfPrimSpec.Get()->GetPath())
210   Ветка препроцессора — #else
211     Возвращает FSdfPath()
```

<a id="sym-791749"></a>

## UE::FSdfPrimSpec::GetRealNameParent

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 215 · function

```
FSdfPrimSpec UE::FSdfPrimSpec::GetRealNameParent() const
```

AST · строки 215–222

```
217 Ветка препроцессора — #if USE_USD_SDK
218   Возвращает FSdfPrimSpec{Impl->PxrSdfPrimSpec.Get()->GetRealNameParent()}
219   Ветка препроцессора — #else
220     Возвращает FSdfPrimSpec{}
```

<a id="sym-791750"></a>

## UE::FSdfPrimSpec::RemoveNameChild

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 224 · function

```
bool UE::FSdfPrimSpec::RemoveNameChild(const FSdfPrimSpec & Child)
```

AST · строки 224–231

```
226 Ветка препроцессора — #if USE_USD_SDK
227   Возвращает Impl->PxrSdfPrimSpec.Get()->RemoveNameChild(Child)
228   Ветка препроцессора — #else
229     Возвращает false
```

<a id="sym-791751"></a>

## UE::FSdfPrimSpec::GetAttributeAtPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 233 · function

```
UE::FSdfAttributeSpec UE::FSdfPrimSpec::GetAttributeAtPath(const UE::FSdfPath & Path) const
```

AST · строки 233–240

```
235 Ветка препроцессора — #if USE_USD_SDK
236   Возвращает UE::FSdfAttributeSpec{Impl->PxrSdfPrimSpec.Get()->GetAttributeAtPath(Path)}
237   Ветка препроцессора — #else
238     Возвращает UE::FSdfAttributeSpec{}
```

<a id="sym-791752"></a>

## UE::FSdfPrimSpec::GetPayloadList

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 242 · function

```
FSdfPayloadsProxy UE::FSdfPrimSpec::GetPayloadList() const
```

AST · строки 242–249

```
244 Ветка препроцессора — #if USE_USD_SDK
245   Возвращает UE::FSdfPayloadsProxy{Impl->PxrSdfPrimSpec.Get()->GetPayloadList()}
246   Ветка препроцессора — #else
247     Возвращает UE::FSdfPayloadsProxy{}
```

<a id="sym-791753"></a>

## UE::FSdfPrimSpec::GetReferenceList

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 251 · function

```
FSdfReferencesProxy UE::FSdfPrimSpec::GetReferenceList() const
```

AST · строки 251–258

```
253 Ветка препроцессора — #if USE_USD_SDK
254   Возвращает UE::FSdfReferencesProxy{Impl->PxrSdfPrimSpec.Get()->GetReferenceList()}
255   Ветка препроцессора — #else
256     Возвращает UE::FSdfReferencesProxy{}
```

<a id="sym-791754"></a>

## UE::FSdfPrimSpec::GetTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 260 · function

```
FName UE::FSdfPrimSpec::GetTypeName() const
```

AST · строки 260–267

```
262 Ветка препроцессора — #if USE_USD_SDK
263   Возвращает FName(UTF8_TO_TCHAR(Impl->PxrSdfPrimSpec.Get()->GetTypeName().GetString().c_str()))
264   Ветка препроцессора — #else
265     Возвращает FName()
```

<a id="sym-791755"></a>

## UE::FSdfPrimSpec::GetName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfPrimSpec.cpp, строка 269 · function

```
FName UE::FSdfPrimSpec::GetName() const
```

AST · строки 269–276

```
271 Ветка препроцессора — #if USE_USD_SDK
272   Возвращает FName(UTF8_TO_TCHAR(Impl->PxrSdfPrimSpec.Get()->GetName().c_str()))
273   Ветка препроцессора — #else
274     Возвращает FName()
```

<a id="sym-791756"></a>

## UE::Internal::FSdfReferencesProxyImpl::FSdfReferencesProxyImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 26 · prototype

```
UE::Internal::FSdfReferencesProxyImpl::FSdfReferencesProxyImpl()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791757"></a>

## UE::Internal::FSdfReferencesProxyImpl::FSdfReferencesProxyImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 29 · function

```
UE::Internal::FSdfReferencesProxyImpl::FSdfReferencesProxyImpl(const pxr::SdfReferencesProxy & InSdfReferencesProxy)
```

AST · строки 29–32

```
30 Инициализирует — : PxrSdfReferencesProxy(InSdfReferencesProxy)
31 Пустое тело функции.
```

<a id="sym-791758"></a>

## UE::Internal::FSdfReferencesProxyImpl::FSdfReferencesProxyImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 34 · function

```
UE::Internal::FSdfReferencesProxyImpl::FSdfReferencesProxyImpl(pxr::SdfReferencesProxy && InSdfReferencesProxy)
```

AST · строки 34–37

```
35 Инициализирует — : PxrSdfReferencesProxy(MoveTemp(InSdfReferencesProxy))
36 Пустое тело функции.
```

<a id="sym-791759"></a>

## UE::FSdfReferencesProxy::FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 44 · function

```
UE::FSdfReferencesProxy::FSdfReferencesProxy()
```

AST · строки 44–48

```
46 Объявляет — FScopedUnrealAllocs UnrealAllocs;
47 Записывает в Impl значение MakeUnique<Internal::FSdfReferencesProxyImpl>()
```

<a id="sym-791760"></a>

## UE::FSdfReferencesProxy::FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 50 · function

```
UE::FSdfReferencesProxy::FSdfReferencesProxy(const FSdfReferencesProxy & Other)
```

AST · строки 50–56

```
52 Ветка препроцессора — #if USE_USD_SDK
53   Объявляет — FScopedUnrealAllocs UnrealAllocs;
54   Записывает в Impl значение MakeUnique<Internal::FSdfReferencesProxyImpl>(Other.Impl->PxrSdfReferencesProxy.Get())
```

<a id="sym-791761"></a>

## UE::FSdfReferencesProxy::FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 58 · prototype

```
UE::FSdfReferencesProxy::FSdfReferencesProxy(FSdfReferencesProxy && Other)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791762"></a>

## UE::FSdfReferencesProxy::~FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 60 · function

```
UE::FSdfReferencesProxy::~FSdfReferencesProxy()
```

AST · строки 60–64

```
62 Объявляет — FScopedUnrealAllocs UnrealAllocs;
63 Вызывает Impl.Reset()
```

<a id="sym-791763"></a>

## UE::FSdfReferencesProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 66 · function

```
FSdfReferencesProxy & UE::FSdfReferencesProxy::operator =(const FSdfReferencesProxy & Other)
```

Границы Ctags · строки 66–73

```
68 Ветка препроцессора — #if USE_USD_SDK
69   Объявляет — FScopedUnrealAllocs UnrealAllocs;
70   Записывает в Impl значение MakeUnique<Internal::FSdfReferencesProxyImpl>(Other.Impl->PxrSdfReferencesProxy.Get())
72 Возвращает *this
```

<a id="sym-791764"></a>

## UE::FSdfReferencesProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 75 · function

```
FSdfReferencesProxy & UE::FSdfReferencesProxy::operator =(FSdfReferencesProxy && Other)
```

Границы Ctags · строки 75–81

```
77 Объявляет — FScopedUnrealAllocs UnrealAllocs;
78 Записывает в Impl значение MoveTemp(Other.Impl)
80 Возвращает *this
```

<a id="sym-791765"></a>

## UE::FSdfReferencesProxy::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 83 · function

```
UE::FSdfReferencesProxy::operator bool() const
```

Границы Ctags · строки 83–90

```
85 Ветка препроцессора — #if USE_USD_SDK
86   Возвращает (bool)Impl->PxrSdfReferencesProxy.Get()
87   Ветка препроцессора — #else
88     Возвращает false
```

<a id="sym-791766"></a>

## UE::FSdfReferencesProxy::FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 93 · function

```
UE::FSdfReferencesProxy::FSdfReferencesProxy(const pxr::SdfReferencesProxy & InSdfReferencesProxy)
```

AST · строки 93–97

```
95 Объявляет — FScopedUnrealAllocs UnrealAllocs;
96 Записывает в Impl значение MakeUnique<Internal::FSdfReferencesProxyImpl>(InSdfReferencesProxy)
```

<a id="sym-791767"></a>

## UE::FSdfReferencesProxy::FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 99 · function

```
UE::FSdfReferencesProxy::FSdfReferencesProxy(pxr::SdfReferencesProxy && InSdfReferencesProxy)
```

AST · строки 99–103

```
101 Объявляет — FScopedUnrealAllocs UnrealAllocs;
102 Записывает в Impl значение MakeUnique<Internal::FSdfReferencesProxyImpl>(MoveTemp(InSdfReferencesProxy))
```

<a id="sym-791768"></a>

## UE::FSdfReferencesProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 105 · function

```
FSdfReferencesProxy & UE::FSdfReferencesProxy::operator =(const pxr::SdfReferencesProxy & InSdfReferencesProxy)
```

Границы Ctags · строки 105–110

```
107 Объявляет — FScopedUnrealAllocs UnrealAllocs;
108 Записывает в Impl значение MakeUnique<Internal::FSdfReferencesProxyImpl>(InSdfReferencesProxy)
109 Возвращает *this
```

<a id="sym-791769"></a>

## UE::FSdfReferencesProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 112 · function

```
FSdfReferencesProxy & UE::FSdfReferencesProxy::operator =(pxr::SdfReferencesProxy && InSdfReferencesProxy)
```

Границы Ctags · строки 112–117

```
114 Объявляет — FScopedUnrealAllocs UnrealAllocs;
115 Записывает в Impl значение MakeUnique<Internal::FSdfReferencesProxyImpl>(MoveTemp(InSdfReferencesProxy))
116 Возвращает *this
```

<a id="sym-791770"></a>

## UE::FSdfReferencesProxy::operator pxr::SdfReferencesProxy&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 119 · function

```
UE::FSdfReferencesProxy::operator pxr::SdfReferencesProxy&()
```

Возвращает результат Impl->PxrSdfReferencesProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 119–122

```
121 Возвращает Impl->PxrSdfReferencesProxy.Get()
```

<a id="sym-791771"></a>

## UE::FSdfReferencesProxy::operator const pxr::SdfReferencesProxy&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 124 · function

```
UE::FSdfReferencesProxy::operator const pxr::SdfReferencesProxy&() const
```

Возвращает результат Impl->PxrSdfReferencesProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–127

```
126 Возвращает Impl->PxrSdfReferencesProxy.Get()
```

<a id="sym-791772"></a>

## UE::FSdfReferencesProxy::GetAppliedItems

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/SdfReferencesProxy.cpp, строка 130 · function

```
TArray<FSdfReference> UE::FSdfReferencesProxy::GetAppliedItems() const
```

AST · строки 130–149

```
132 Объявляет — TArray<FSdfReference> Result;
133 Ветка препроцессора — #if USE_USD_SDK
134   Объявляет — TUsdStore<std::vector<pxr::SdfReference>> SdfReferences = Impl->PxrSdfReferencesProxy->GetAppliedItems();
135   Вызывает Result.Reserve(SdfReferences->size())
137   Перебор — for (const pxr::SdfReference& SdfReference : *SdfReferences)
139     Объявляет — const pxr::SdfLayerOffset& SdfOffset = SdfReference.GetLayerOffset();
141     Вызывает Result.Add(FSdfReference{ FString{UTF8_TO_TCHAR(SdfReference.GetAssetPath().c_str())}, FSdfPath{SdfReference.GetPrimPath()}, FSdfLayerOffset{SdfOffset.GetOffset(), SdfOffset.GetScale()} })
148 Возвращает Result
```

<a id="sym-791773"></a>

## UE::Internal::FUsdAttributeImpl::FUsdAttributeImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 25 · prototype

```
UE::Internal::FUsdAttributeImpl::FUsdAttributeImpl()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791774"></a>

## UE::Internal::FUsdAttributeImpl::FUsdAttributeImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 33 · function

```
UE::Internal::FUsdAttributeImpl::FUsdAttributeImpl(const pxr::UsdAttribute & InUsdAttribute)
```

AST · строки 33–39

```
34 Инициализирует — : PxrUsdAttribute(InUsdAttribute)
36 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
37   Записывает в DebugPath значение FString{UTF8_TO_TCHAR(PxrUsdAttribute.Get().GetPath().GetString().c_str())}
```

<a id="sym-791775"></a>

## UE::Internal::FUsdAttributeImpl::FUsdAttributeImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 41 · function

```
UE::Internal::FUsdAttributeImpl::FUsdAttributeImpl(pxr::UsdAttribute && InUsdAttribute)
```

AST · строки 41–47

```
42 Инициализирует — : PxrUsdAttribute(MoveTemp(InUsdAttribute))
44 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
45   Записывает в DebugPath значение FString{UTF8_TO_TCHAR(PxrUsdAttribute.Get().GetPath().GetString().c_str())}
```

<a id="sym-791776"></a>

## UE::FUsdAttribute::FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 54 · function

```
UE::FUsdAttribute::FUsdAttribute()
```

AST · строки 54–58

```
56 Объявляет — FScopedUnrealAllocs UnrealAllocs;
57 Записывает в Impl значение MakeUnique<Internal::FUsdAttributeImpl>()
```

<a id="sym-791777"></a>

## UE::FUsdAttribute::FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 60 · function

```
UE::FUsdAttribute::FUsdAttribute(const FUsdAttribute & Other)
```

AST · строки 60–66

```
62 Ветка препроцессора — #if USE_USD_SDK
63   Объявляет — FScopedUnrealAllocs UnrealAllocs;
64   Записывает в Impl значение MakeUnique<Internal::FUsdAttributeImpl>(Other.Impl->PxrUsdAttribute.Get())
```

<a id="sym-791778"></a>

## UE::FUsdAttribute::FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 68 · prototype

```
UE::FUsdAttribute::FUsdAttribute(FUsdAttribute && Other)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791779"></a>

## UE::FUsdAttribute::~FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 70 · function

```
UE::FUsdAttribute::~FUsdAttribute()
```

AST · строки 70–74

```
72 Объявляет — FScopedUnrealAllocs UnrealAllocs;
73 Вызывает Impl.Reset()
```

<a id="sym-791780"></a>

## UE::FUsdAttribute::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 76 · function

```
FUsdAttribute & UE::FUsdAttribute::operator =(const FUsdAttribute & Other)
```

Границы Ctags · строки 76–83

```
78 Ветка препроцессора — #if USE_USD_SDK
79   Объявляет — FScopedUnrealAllocs UnrealAllocs;
80   Записывает в Impl значение MakeUnique<Internal::FUsdAttributeImpl>(Other.Impl->PxrUsdAttribute.Get())
82 Возвращает *this
```

<a id="sym-791781"></a>

## UE::FUsdAttribute::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 85 · function

```
FUsdAttribute & UE::FUsdAttribute::operator =(FUsdAttribute && Other)
```

Границы Ctags · строки 85–91

```
87 Объявляет — FScopedUnrealAllocs UnrealAllocs;
88 Записывает в Impl значение MoveTemp(Other.Impl)
90 Возвращает *this
```

<a id="sym-791782"></a>

## UE::FUsdAttribute::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 93 · function

```
bool UE::FUsdAttribute::operator ==(const FUsdAttribute & Other) const
```

AST · строки 93–100

```
95 Ветка препроцессора — #if USE_USD_SDK
96   Возвращает Impl->PxrUsdAttribute.Get() == Other.Impl->PxrUsdAttribute.Get()
97   Ветка препроцессора — #else
98     Возвращает false
```

<a id="sym-791783"></a>

## UE::FUsdAttribute::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 102 · function

```
bool UE::FUsdAttribute::operator !=(const FUsdAttribute & Other) const
```

AST · строки 102–105

```
104 Возвращает !(*this == Other)
```

<a id="sym-791784"></a>

## UE::FUsdAttribute::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 107 · function

```
UE::FUsdAttribute::operator bool() const
```

Границы Ctags · строки 107–114

```
109 Ветка препроцессора — #if USE_USD_SDK
110   Возвращает (bool)Impl->PxrUsdAttribute.Get()
111   Ветка препроцессора — #else
112     Возвращает false
```

<a id="sym-791785"></a>

## UE::FUsdAttribute::FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 117 · function

```
UE::FUsdAttribute::FUsdAttribute(const pxr::UsdAttribute & InUsdAttribute)
```

AST · строки 117–121

```
119 Объявляет — FScopedUnrealAllocs UnrealAllocs;
120 Записывает в Impl значение MakeUnique<Internal::FUsdAttributeImpl>(InUsdAttribute)
```

<a id="sym-791786"></a>

## UE::FUsdAttribute::FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 123 · function

```
UE::FUsdAttribute::FUsdAttribute(pxr::UsdAttribute && InUsdAttribute)
```

AST · строки 123–127

```
125 Объявляет — FScopedUnrealAllocs UnrealAllocs;
126 Записывает в Impl значение MakeUnique<Internal::FUsdAttributeImpl>(MoveTemp(InUsdAttribute))
```

<a id="sym-791787"></a>

## UE::FUsdAttribute::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 129 · function

```
FUsdAttribute & UE::FUsdAttribute::operator =(const pxr::UsdAttribute & InUsdAttribute)
```

Границы Ctags · строки 129–134

```
131 Объявляет — FScopedUnrealAllocs UnrealAllocs;
132 Записывает в Impl значение MakeUnique<Internal::FUsdAttributeImpl>(InUsdAttribute)
133 Возвращает *this
```

<a id="sym-791788"></a>

## UE::FUsdAttribute::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 136 · function

```
FUsdAttribute & UE::FUsdAttribute::operator =(pxr::UsdAttribute && InUsdAttribute)
```

Границы Ctags · строки 136–141

```
138 Объявляет — FScopedUnrealAllocs UnrealAllocs;
139 Записывает в Impl значение MakeUnique<Internal::FUsdAttributeImpl>(MoveTemp(InUsdAttribute))
140 Возвращает *this
```

<a id="sym-791789"></a>

## UE::FUsdAttribute::operator pxr::UsdAttribute&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 143 · function

```
UE::FUsdAttribute::operator pxr::UsdAttribute&()
```

Возвращает результат Impl->PxrUsdAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143–146

```
145 Возвращает Impl->PxrUsdAttribute.Get()
```

<a id="sym-791790"></a>

## UE::FUsdAttribute::operator const pxr::UsdAttribute&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 148 · function

```
UE::FUsdAttribute::operator const pxr::UsdAttribute&() const
```

Возвращает результат Impl->PxrUsdAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–151

```
150 Возвращает Impl->PxrUsdAttribute.Get()
```

<a id="sym-791791"></a>

## UE::FUsdAttribute::operator pxr::UsdProperty&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 153 · function

```
UE::FUsdAttribute::operator pxr::UsdProperty&()
```

Возвращает результат Impl->PxrUsdAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 153–156

```
155 Возвращает Impl->PxrUsdAttribute.Get()
```

<a id="sym-791792"></a>

## UE::FUsdAttribute::operator const pxr::UsdProperty&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 158 · function

```
UE::FUsdAttribute::operator const pxr::UsdProperty&() const
```

Возвращает результат Impl->PxrUsdAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 158–161

```
160 Возвращает Impl->PxrUsdAttribute.Get()
```

<a id="sym-791793"></a>

## UE::FUsdAttribute::GetMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 164 · function

```
bool UE::FUsdAttribute::GetMetadata(const TCHAR * Key,UE::FVtValue & Value) const
```

AST · строки 164–171

```
166 Ветка препроцессора — #if USE_USD_SDK
167   Возвращает Impl->PxrUsdAttribute.Get().GetMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)}, &Value.GetUsdValue())
168   Ветка препроцессора — #else
169     Возвращает false
```

<a id="sym-791794"></a>

## UE::FUsdAttribute::HasMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 173 · function

```
bool UE::FUsdAttribute::HasMetadata(const TCHAR * Key) const
```

AST · строки 173–180

```
175 Ветка препроцессора — #if USE_USD_SDK
176   Возвращает Impl->PxrUsdAttribute.Get().HasMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)})
177   Ветка препроцессора — #else
178     Возвращает false
```

<a id="sym-791795"></a>

## UE::FUsdAttribute::SetMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 182 · function

```
bool UE::FUsdAttribute::SetMetadata(const TCHAR * Key,const UE::FVtValue & Value) const
```

AST · строки 182–189

```
184 Ветка препроцессора — #if USE_USD_SDK
185   Возвращает Impl->PxrUsdAttribute.Get().SetMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)}, Value.GetUsdValue())
186   Ветка препроцессора — #else
187     Возвращает false
```

<a id="sym-791796"></a>

## UE::FUsdAttribute::ClearMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 191 · function

```
bool UE::FUsdAttribute::ClearMetadata(const TCHAR * Key) const
```

AST · строки 191–198

```
193 Ветка препроцессора — #if USE_USD_SDK
194   Возвращает Impl->PxrUsdAttribute.Get().ClearMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)})
195   Ветка препроцессора — #else
196     Возвращает false
```

<a id="sym-791797"></a>

## UE::FUsdAttribute::GetName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 200 · function

```
FName UE::FUsdAttribute::GetName() const
```

AST · строки 200–207

```
202 Ветка препроцессора — #if USE_USD_SDK
203   Возвращает FName(UTF8_TO_TCHAR(Impl->PxrUsdAttribute.Get().GetName().GetString().c_str()))
204   Ветка препроцессора — #else
205     Возвращает FName()
```

<a id="sym-791798"></a>

## UE::FUsdAttribute::GetBaseName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 209 · function

```
FName UE::FUsdAttribute::GetBaseName() const
```

AST · строки 209–216

```
211 Ветка препроцессора — #if USE_USD_SDK
212   Возвращает FName(UTF8_TO_TCHAR(Impl->PxrUsdAttribute.Get().GetBaseName().GetString().c_str()))
213   Ветка препроцессора — #else
214     Возвращает FName()
```

<a id="sym-791799"></a>

## UE::FUsdAttribute::GetTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 218 · function

```
FName UE::FUsdAttribute::GetTypeName() const
```

AST · строки 218–225

```
220 Ветка препроцессора — #if USE_USD_SDK
221   Возвращает FName(UTF8_TO_TCHAR(Impl->PxrUsdAttribute.Get().GetTypeName().GetAsToken().GetString().c_str()))
222   Ветка препроцессора — #else
223     Возвращает FName()
```

<a id="sym-791800"></a>

## UE::FUsdAttribute::GetCPPTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 227 · function

```
FString UE::FUsdAttribute::GetCPPTypeName() const
```

AST · строки 227–234

```
229 Ветка препроцессора — #if USE_USD_SDK
230   Возвращает UTF8_TO_TCHAR(Impl->PxrUsdAttribute.Get().GetTypeName().GetCPPTypeName().c_str())
231   Ветка препроцессора — #else
232     Возвращает FString()
```

<a id="sym-791801"></a>

## UE::FUsdAttribute::GetTimeSamples

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 236 · function

```
bool UE::FUsdAttribute::GetTimeSamples(TArray<double> & Times) const
```

AST · строки 236–255

```
238 Ветка препроцессора — #if USE_USD_SDK
239   Объявляет — FScopedUsdAllocs Allocs;
241   Объявляет — std::vector<double> UsdTimes;
242   Объявляет — bool bResult = Impl->PxrUsdAttribute.Get().GetTimeSamples(&UsdTimes);
243   Если (!bResult)
245     Возвращает false
248   Вызывает Times.SetNumUninitialized(UsdTimes.size())
249   Вызывает FMemory::Memcpy(Times.GetData(), UsdTimes.data(), UsdTimes.size() * sizeof(double))
251   Возвращает true
252   Ветка препроцессора — #else
253     Возвращает false
```

<a id="sym-791802"></a>

## UE::FUsdAttribute::GetNumTimeSamples

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 257 · function

```
size_t UE::FUsdAttribute::GetNumTimeSamples() const
```

AST · строки 257–264

```
259 Ветка препроцессора — #if USE_USD_SDK
260   Возвращает Impl->PxrUsdAttribute.Get().GetNumTimeSamples()
261   Ветка препроцессора — #else
262     Возвращает 0
```

<a id="sym-791803"></a>

## UE::FUsdAttribute::HasValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 266 · function

```
bool UE::FUsdAttribute::HasValue() const
```

AST · строки 266–273

```
268 Ветка препроцессора — #if USE_USD_SDK
269   Возвращает Impl->PxrUsdAttribute.Get().HasValue()
270   Ветка препроцессора — #else
271     Возвращает false
```

<a id="sym-791804"></a>

## UE::FUsdAttribute::HasAuthoredValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 275 · function

```
bool UE::FUsdAttribute::HasAuthoredValue() const
```

AST · строки 275–282

```
277 Ветка препроцессора — #if USE_USD_SDK
278   Возвращает Impl->PxrUsdAttribute.Get().HasAuthoredValue()
279   Ветка препроцессора — #else
280     Возвращает false
```

<a id="sym-791805"></a>

## UE::FUsdAttribute::HasFallbackValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 284 · function

```
bool UE::FUsdAttribute::HasFallbackValue() const
```

AST · строки 284–291

```
286 Ветка препроцессора — #if USE_USD_SDK
287   Возвращает Impl->PxrUsdAttribute.Get().HasFallbackValue()
288   Ветка препроцессора — #else
289     Возвращает false
```

<a id="sym-791806"></a>

## UE::FUsdAttribute::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 293 · function

```
bool UE::FUsdAttribute::ValueMightBeTimeVarying() const
```

AST · строки 293–300

```
295 Ветка препроцессора — #if USE_USD_SDK
296   Возвращает Impl->PxrUsdAttribute.Get().ValueMightBeTimeVarying()
297   Ветка препроцессора — #else
298     Возвращает false
```

<a id="sym-791807"></a>

## UE::FUsdAttribute::Get

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 302 · function

```
bool UE::FUsdAttribute::Get(UE::FVtValue & Value,TOptional<double> Time) const
```

AST · строки 302–312

```
304 Ветка препроцессора — #if USE_USD_SDK
305   Объявляет — FScopedUsdAllocs UsdAllocs;
307   Объявляет — pxr::UsdTimeCode TimeCode = Time.IsSet() ? Time.GetValue() : pxr::UsdTimeCode::Default();
308   Возвращает Impl->PxrUsdAttribute.Get().Get(&Value.GetUsdValue(), TimeCode)
309   Ветка препроцессора — #else
310     Возвращает false
```

<a id="sym-791808"></a>

## UE::FUsdAttribute::GetResolveInfo

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 314 · function

```
FUsdResolveInfo UE::FUsdAttribute::GetResolveInfo(double Time) const
```

AST · строки 314–322

```
316 Ветка препроцессора — #if USE_USD_SDK
317   Объявляет — FScopedUsdAllocs UsdAllocs;
318   Возвращает FUsdResolveInfo{Impl->PxrUsdAttribute.Get().GetResolveInfo(Time)}
319   Ветка препроцессора — #else
320     Возвращает {}
```

<a id="sym-791809"></a>

## UE::FUsdAttribute::Set

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 324 · function

```
bool UE::FUsdAttribute::Set(const UE::FVtValue & Value,TOptional<double> Time) const
```

AST · строки 324–334

```
326 Ветка препроцессора — #if USE_USD_SDK
327   Объявляет — FScopedUsdAllocs UsdAllocs;
329   Объявляет — pxr::UsdTimeCode TimeCode = Time.IsSet() ? Time.GetValue() : pxr::UsdTimeCode::Default();
330   Возвращает Impl->PxrUsdAttribute.Get().Set(Value.GetUsdValue(), TimeCode)
331   Ветка препроцессора — #else
332     Возвращает false
```

<a id="sym-791810"></a>

## UE::FUsdAttribute::Clear

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 336 · function

```
bool UE::FUsdAttribute::Clear() const
```

AST · строки 336–343

```
338 Ветка препроцессора — #if USE_USD_SDK
339   Возвращает Impl->PxrUsdAttribute.Get().Clear()
340   Ветка препроцессора — #else
341     Возвращает false
```

<a id="sym-791811"></a>

## UE::FUsdAttribute::ClearAtTime

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 345 · function

```
bool UE::FUsdAttribute::ClearAtTime(double Time) const
```

AST · строки 345–352

```
347 Ветка препроцессора — #if USE_USD_SDK
348   Возвращает Impl->PxrUsdAttribute.Get().ClearAtTime(pxr::UsdTimeCode(Time))
349   Ветка препроцессора — #else
350     Возвращает false
```

<a id="sym-791812"></a>

## UE::FUsdAttribute::ClearConnections

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 354 · function

```
bool UE::FUsdAttribute::ClearConnections() const
```

AST · строки 354–361

```
356 Ветка препроцессора — #if USE_USD_SDK
357   Возвращает Impl->PxrUsdAttribute.Get().ClearConnections()
358   Ветка препроцессора — #else
359     Возвращает false
```

<a id="sym-791813"></a>

## UE::FUsdAttribute::GetUnionedTimeSamples

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 363 · function

```
bool UE::FUsdAttribute::GetUnionedTimeSamples(const TArray<UE::FUsdAttribute> & Attrs,TArray<double> & OutTimes)
```

AST · строки 363–388

```
365 Объявляет — bool bResult = false;
367 Ветка препроцессора — #if USE_USD_SDK
368   Объявляет — FScopedUsdAllocs UsdAllocs;
370   Объявляет — std::vector<pxr::UsdAttribute> UsdAttrs;
371   Вызывает UsdAttrs.reserve(Attrs.Num())
372   Перебор — for (const UE::FUsdAttribute& Attr : Attrs)
374     Вызывает UsdAttrs.push_back(Attr)
377   Объявляет — std::vector<double> UsdTimes;
379   Записывает в bResult значение pxr::UsdAttribute::GetUnionedTimeSamples(UsdAttrs, &UsdTimes)
380   Если (bResult)
382     Вызывает OutTimes.SetNumUninitialized(UsdTimes.size())
383     Вызывает FMemory::Memcpy(OutTimes.GetData(), UsdTimes.data(), OutTimes.Num() * OutTimes.GetTypeSize())
387 Возвращает bResult
```

<a id="sym-791814"></a>

## UE::FUsdAttribute::GetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 390 · function

```
FSdfPath UE::FUsdAttribute::GetPath() const
```

AST · строки 390–397

```
392 Ветка препроцессора — #if USE_USD_SDK
393   Возвращает FSdfPath(Impl->PxrUsdAttribute.Get().GetPath())
394   Ветка препроцессора — #else
395     Возвращает FSdfPath()
```

<a id="sym-791815"></a>

## UE::FUsdAttribute::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 399 · function

```
FUsdPrim UE::FUsdAttribute::GetPrim() const
```

AST · строки 399–406

```
401 Ветка препроцессора — #if USE_USD_SDK
402   Возвращает FUsdPrim(Impl->PxrUsdAttribute.Get().GetPrim())
403   Ветка препроцессора — #else
404     Возвращает FUsdPrim()
```

<a id="sym-791816"></a>

## UE::FUsdAttribute::Get

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 409 · function

```
bool UE::FUsdAttribute::Get(T & Value,TOptional<double> Time) const
```

AST · строки 409–427

```
411 Ветка препроцессора — #if USE_USD_SDK
412   Объявляет — FScopedUsdAllocs UsdAllocs;
414   Объявляет — pxr::UsdTimeCode TimeCode = Time.IsSet() ? Time.GetValue() : pxr::UsdTimeCode::Default();
415   Объявляет — pxr::UsdAttribute Attr = Impl->PxrUsdAttribute.Get();
417   Объявляет — pxr::VtValue VtValue;
418   Если (Attr.Get(&VtValue, TimeCode))
420     Объявляет — UE::FVtValue UEValue{VtValue};
421     Записывает в Value значение UEValue.Get<T>()
422     Возвращает true
426 Возвращает false
```

<a id="sym-791817"></a>

## UsdUtils::GetAttributeValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 433 · function

```
ValueType UsdUtils::GetAttributeValue(const UE::FUsdPrim & Prim,FStringView AttributeName,TOptional<double> Time)
```

AST · строки 433–449

```
435 Если (!Prim)
437   Возвращает ValueType{}
440 Объявляет — UE::FUsdAttribute Attribute = Prim.GetAttribute(AttributeName.GetData());
442 Объявляет — ValueType Value{};
443 Если (Attribute)
445   Вызывает Attribute.Get(Value, Time)
448 Возвращает Value
```

<a id="sym-791818"></a>

## UsdUtils::GetAuthoredAttributeValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 452 · function

```
bool UsdUtils::GetAuthoredAttributeValue(const UE::FUsdPrim & InPrim,FStringView InAttributeName,ValueType & OutValue,TOptional<double> InTime)
```

AST · строки 452–467

```
454 Если (!InPrim)
456   Возвращает false
459 Объявляет — UE::FUsdAttribute Attribute = InPrim.GetAttribute(InAttributeName.GetData());
460 Если (!Attribute)
462   Возвращает false
465 Объявляет — const bool bGotValue = Attribute.Get(OutValue, InTime);
466 Возвращает bGotValue && Attribute.HasAuthoredValue()
```

<a id="sym-791819"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 475 · prototype

```
SPECIALIZE(bool)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791820"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 476 · prototype

```
SPECIALIZE(uint8)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791821"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 477 · prototype

```
SPECIALIZE(int32)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791822"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 478 · prototype

```
SPECIALIZE(uint32)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791823"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 479 · prototype

```
SPECIALIZE(int64)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791824"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 480 · prototype

```
SPECIALIZE(uint64)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791825"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 482 · prototype

```
SPECIALIZE(FFloat16)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791826"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 483 · prototype

```
SPECIALIZE(float)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791827"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 484 · prototype

```
SPECIALIZE(double)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791828"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 485 · prototype

```
SPECIALIZE(FSdfTimeCode)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791829"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 487 · prototype

```
SPECIALIZE(FString)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791830"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 488 · prototype

```
SPECIALIZE(FName)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791831"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 489 · prototype

```
SPECIALIZE(FSdfAssetPath)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791832"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 491 · prototype

```
SPECIALIZE(FMatrix2D)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791833"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 492 · prototype

```
SPECIALIZE(FMatrix3D)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791834"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 493 · prototype

```
SPECIALIZE(FMatrix44d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791835"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 494 · prototype

```
SPECIALIZE(FMatrix44f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791836"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 496 · prototype

```
SPECIALIZE(FQuat4d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791837"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 497 · prototype

```
SPECIALIZE(FQuat4f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791838"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 498 · prototype

```
SPECIALIZE(FQuat4h)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791839"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 500 · prototype

```
SPECIALIZE(FVector2d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791840"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 501 · prototype

```
SPECIALIZE(FVector2f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791841"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 502 · prototype

```
SPECIALIZE(FVector2DHalf)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791842"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 503 · prototype

```
SPECIALIZE(FIntPoint)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791843"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 505 · prototype

```
SPECIALIZE(FVector3d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791844"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 506 · prototype

```
SPECIALIZE(FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791845"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 507 · prototype

```
SPECIALIZE(FVector3h)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791846"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 508 · prototype

```
SPECIALIZE(FIntVector)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791847"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 510 · prototype

```
SPECIALIZE(FVector4d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791848"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 511 · prototype

```
SPECIALIZE(FVector4f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791849"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 512 · prototype

```
SPECIALIZE(FVector4h)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791850"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 513 · prototype

```
SPECIALIZE(FIntRect)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791851"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 514 · prototype

```
SPECIALIZE(FLinearColor)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791852"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 515 · prototype

```
SPECIALIZE(FColor)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791853"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 517 · prototype

```
SPECIALIZE(TArray<bool>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791854"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 518 · prototype

```
SPECIALIZE(TArray<uint8>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791855"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 519 · prototype

```
SPECIALIZE(TArray<int32>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791856"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 520 · prototype

```
SPECIALIZE(TArray<uint32>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791857"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 521 · prototype

```
SPECIALIZE(TArray<int64>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791858"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 522 · prototype

```
SPECIALIZE(TArray<uint64>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791859"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 524 · prototype

```
SPECIALIZE(TArray<FFloat16>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791860"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 525 · prototype

```
SPECIALIZE(TArray<float>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791861"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 526 · prototype

```
SPECIALIZE(TArray<double>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791862"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 527 · prototype

```
SPECIALIZE(TArray<FSdfTimeCode>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791863"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 529 · prototype

```
SPECIALIZE(TArray<FString>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791864"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 530 · prototype

```
SPECIALIZE(TArray<FName>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791865"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 531 · prototype

```
SPECIALIZE(TArray<FSdfAssetPath>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791866"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 533 · prototype

```
SPECIALIZE(TArray<FMatrix2D>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791867"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 534 · prototype

```
SPECIALIZE(TArray<FMatrix3D>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791868"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 535 · prototype

```
SPECIALIZE(TArray<FMatrix44d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791869"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 536 · prototype

```
SPECIALIZE(TArray<FMatrix44f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791870"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 538 · prototype

```
SPECIALIZE(TArray<FQuat4d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791871"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 539 · prototype

```
SPECIALIZE(TArray<FQuat4f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791872"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 540 · prototype

```
SPECIALIZE(TArray<FQuat4h>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791873"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 542 · prototype

```
SPECIALIZE(TArray<FVector2d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791874"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 543 · prototype

```
SPECIALIZE(TArray<FVector2f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791875"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 544 · prototype

```
SPECIALIZE(TArray<FVector2DHalf>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791876"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 545 · prototype

```
SPECIALIZE(TArray<FIntPoint>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791877"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 547 · prototype

```
SPECIALIZE(TArray<FVector3d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791878"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 548 · prototype

```
SPECIALIZE(TArray<FVector3f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791879"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 549 · prototype

```
SPECIALIZE(TArray<FVector3h>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791880"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 550 · prototype

```
SPECIALIZE(TArray<FIntVector>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791881"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 552 · prototype

```
SPECIALIZE(TArray<FVector4d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791882"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 553 · prototype

```
SPECIALIZE(TArray<FVector4f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791883"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 554 · prototype

```
SPECIALIZE(TArray<FVector4h>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791884"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 555 · prototype

```
SPECIALIZE(TArray<FIntRect>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791885"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 556 · prototype

```
SPECIALIZE(TArray<FLinearColor>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791886"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdAttribute.cpp, строка 557 · prototype

```
SPECIALIZE(TArray<FColor>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-791887"></a>

## UE::Internal::FUsdEditContextImpl::FUsdEditContextImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdEditContext.cpp, строка 23 · function

```
UE::Internal::FUsdEditContextImpl::FUsdEditContextImpl(const pxr::UsdStageWeakPtr & StageWeakPtr,const pxr::UsdEditTarget & EditTarget=pxr::UsdEditTarget ())
```

AST · строки 23–26

```
24 Инициализирует — : UsdEditContext(StageWeakPtr, EditTarget)
25 Пустое тело функции.
```

<a id="sym-791888"></a>

## UE::FUsdEditContext::FUsdEditContext

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdEditContext.cpp, строка 34 · function

```
UE::FUsdEditContext::FUsdEditContext(const FUsdStageWeak & Stage)
```

AST · строки 34–40

```
36 Ветка препроцессора — #if USE_USD_SDK
37   Объявляет — FScopedUsdAllocs Allocs;
38   Записывает в Impl значение MakeUnique<Internal::FUsdEditContextImpl>(Stage)
```

<a id="sym-791889"></a>

## UE::FUsdEditContext::FUsdEditContext

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdEditContext.cpp, строка 42 · function

```
UE::FUsdEditContext::FUsdEditContext(const FUsdStageWeak & Stage,const FSdfLayer & EditTarget)
```

AST · строки 42–48

```
44 Ветка препроцессора — #if USE_USD_SDK
45   Объявляет — FScopedUsdAllocs Allocs;
46   Записывает в Impl значение MakeUnique<Internal::FUsdEditContextImpl>(Stage, pxr::SdfLayerWeakPtr{EditTarget})
```

<a id="sym-791890"></a>

## UE::FUsdEditContext::~FUsdEditContext

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdEditContext.cpp, строка 50 · function

```
UE::FUsdEditContext::~FUsdEditContext()
```

AST · строки 50–56

```
52 Ветка препроцессора — #if USE_USD_SDK
53   Объявляет — FScopedUsdAllocs Allocs;
54   Вызывает Impl.Reset()
```

<a id="sym-791891"></a>

## UE::Internal::FUsdGeomBBoxCacheImpl::FUsdGeomBBoxCacheImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 21 · function

```
UE::Internal::FUsdGeomBBoxCacheImpl::FUsdGeomBBoxCacheImpl(double Time,EUsdPurpose IncludedPurposeFlags,bool bUseExtentsHint,bool bIgnoreVisibility)
```

Границы Ctags · строки 21–48

```
26 Ветка препроцессора — #if USE_USD_SDK
27   Объявляет — std::vector<pxr::TfToken> TokenVector;
28   Вызывает TokenVector.reserve(4)
29   Вызывает TokenVector.push_back(pxr::UsdGeomTokens->default_)
31   Если (EnumHasAllFlags(IncludedPurposeFlags, EUsdPurpose::Proxy))
33     Вызывает TokenVector.push_back(pxr::UsdGeomTokens->proxy)
36   Если (EnumHasAllFlags(IncludedPurposeFlags, EUsdPurpose::Render))
38     Вызывает TokenVector.push_back(pxr::UsdGeomTokens->render)
41   Если (EnumHasAllFlags(IncludedPurposeFlags, EUsdPurpose::Guide))
43     Вызывает TokenVector.push_back(pxr::UsdGeomTokens->guide)
46   Вызывает PxrUsdGeomBBoxCache.SetIncludedPurposes(TokenVector)
```

<a id="sym-791892"></a>

## UE::Internal::FUsdGeomBBoxCacheImpl::FUsdGeomBBoxCacheImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 51 · function

```
UE::Internal::FUsdGeomBBoxCacheImpl::FUsdGeomBBoxCacheImpl(const pxr::UsdGeomBBoxCache & InUsdGeomBBoxCache)
```

AST · строки 51–54

```
52 Инициализирует — : PxrUsdGeomBBoxCache(InUsdGeomBBoxCache)
53 Пустое тело функции.
```

<a id="sym-791893"></a>

## UE::Internal::FUsdGeomBBoxCacheImpl::FUsdGeomBBoxCacheImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 56 · function

```
UE::Internal::FUsdGeomBBoxCacheImpl::FUsdGeomBBoxCacheImpl(pxr::UsdGeomBBoxCache && InUsdGeomBBoxCache)
```

AST · строки 56–59

```
57 Инициализирует — : PxrUsdGeomBBoxCache(MoveTemp(InUsdGeomBBoxCache))
58 Пустое тело функции.
```

<a id="sym-791894"></a>

## UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 66 · function

```
UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache(double Time,EUsdPurpose IncludedPurposeFlags,bool bUseExtentsHint,bool bIgnoreVisibility)
```

AST · строки 66–71

```
68 Объявляет — FScopedUsdAllocs UsdAllocs;
69 Объявляет — FWriteScopeLock ScopeLock{Lock};
70 Записывает в Impl значение MakeUnique<Internal::FUsdGeomBBoxCacheImpl>(Time, IncludedPurposeFlags, bUseExtentsHint, bIgnoreVisibility)
```

<a id="sym-791895"></a>

## UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 73 · function

```
UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache(const FUsdGeomBBoxCache & Other)
```

AST · строки 73–80

```
75 Ветка препроцессора — #if USE_USD_SDK
76   Объявляет — FScopedUsdAllocs UsdAllocs;
77   Объявляет — FWriteScopeLock ScopeLock{Lock};
78   Записывает в Impl значение MakeUnique<Internal::FUsdGeomBBoxCacheImpl>(Other.Impl->PxrUsdGeomBBoxCache)
```

<a id="sym-791896"></a>

## UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 82 · function

```
UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache(FUsdGeomBBoxCache && Other)
```

AST · строки 82–96

```
83 Инициализирует — : Impl(MakeUnique<Internal::FUsdGeomBBoxCacheImpl>( /*Time*/ 0.0, /*IncludedPurposeFlags*/ EUsdPurpose::Default, /*bUseExtentsHint*/ false, /*bIgnoreVisibility*/ false ))
90 Если (this != &Other)
92   Объявляет — FWriteScopeLock ScopeLock{Lock};
93   Объявляет — FWriteScopeLock OtherScopeLock{Other.Lock};
94   Записывает в Impl значение MoveTemp(Other.Impl)
```

<a id="sym-791897"></a>

## UE::FUsdGeomBBoxCache::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 98 · function

```
FUsdGeomBBoxCache & UE::FUsdGeomBBoxCache::operator =(const FUsdGeomBBoxCache & Other)
```

Границы Ctags · строки 98–107

```
100 Ветка препроцессора — #if USE_USD_SDK
101   Объявляет — FScopedUsdAllocs UsdAllocs;
102   Объявляет — FWriteScopeLock ScopeLock{Lock};
103   Записывает в Impl значение MakeUnique<Internal::FUsdGeomBBoxCacheImpl>(Other.Impl->PxrUsdGeomBBoxCache)
106 Возвращает *this
```

<a id="sym-791898"></a>

## UE::FUsdGeomBBoxCache::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 109 · function

```
FUsdGeomBBoxCache & UE::FUsdGeomBBoxCache::operator =(FUsdGeomBBoxCache && Other)
```

Границы Ctags · строки 109–120

```
111 Если (this != &Other)
113   Объявляет — FScopedUsdAllocs UsdAllocs;
114   Объявляет — FWriteScopeLock ScopeLock{Lock};
115   Объявляет — FWriteScopeLock OtherScopeLock{Other.Lock};
116   Записывает в Impl значение MoveTemp(Other.Impl)
119 Возвращает *this
```

<a id="sym-791899"></a>

## UE::FUsdGeomBBoxCache::~FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 122 · function

```
UE::FUsdGeomBBoxCache::~FUsdGeomBBoxCache()
```

AST · строки 122–127

```
124 Объявляет — FScopedUsdAllocs UsdAllocs;
125 Объявляет — FWriteScopeLock ScopeLock{Lock};
126 Вызывает Impl.Reset()
```

<a id="sym-791900"></a>

## UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 130 · function

```
UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache(const pxr::UsdGeomBBoxCache & InUsdGeomBBoxCache)
```

AST · строки 130–135

```
132 Объявляет — FScopedUsdAllocs UsdAllocs;
133 Объявляет — FWriteScopeLock ScopeLock{Lock};
134 Записывает в Impl значение MakeUnique<Internal::FUsdGeomBBoxCacheImpl>(InUsdGeomBBoxCache)
```

<a id="sym-791901"></a>

## UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 137 · function

```
UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache(pxr::UsdGeomBBoxCache && InUsdGeomBBoxCache)
```

AST · строки 137–142

```
139 Объявляет — FScopedUsdAllocs UsdAllocs;
140 Объявляет — FWriteScopeLock ScopeLock{Lock};
141 Записывает в Impl значение MakeUnique<Internal::FUsdGeomBBoxCacheImpl>(MoveTemp(InUsdGeomBBoxCache))
```

<a id="sym-791902"></a>

## UE::FUsdGeomBBoxCache::operator pxr::UsdGeomBBoxCache&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 144 · function

```
UE::FUsdGeomBBoxCache::operator pxr::UsdGeomBBoxCache&()
```

Границы Ctags · строки 144–154

```
152 Вызывает ensure(!Lock.TryReadLock())
153 Возвращает Impl->PxrUsdGeomBBoxCache
```

<a id="sym-791903"></a>

## UE::FUsdGeomBBoxCache::operator const pxr::UsdGeomBBoxCache&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 156 · function

```
UE::FUsdGeomBBoxCache::operator const pxr::UsdGeomBBoxCache&() const
```

Границы Ctags · строки 156–161

```
159 Вызывает ensure(!Lock.TryReadLock())
160 Возвращает Impl->PxrUsdGeomBBoxCache
```

<a id="sym-791904"></a>

## UE::FUsdGeomBBoxCache::Clear

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 164 · function

```
void UE::FUsdGeomBBoxCache::Clear()
```

AST · строки 164–171

```
166 Ветка препроцессора — #if USE_USD_SDK
167   Объявляет — FScopedUsdAllocs Allocs;
168   Объявляет — FWriteScopeLock ScopeLock{Lock};
169   Вызывает Impl->PxrUsdGeomBBoxCache.Clear()
```

<a id="sym-791905"></a>

## UE::FUsdGeomBBoxCache::SetIncludedPurposes

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 173 · function

```
void UE::FUsdGeomBBoxCache::SetIncludedPurposes(EUsdPurpose IncludedPurposeFlags)
```

AST · строки 173–200

```
175 Ветка препроцессора — #if USE_USD_SDK
176   Объявляет — FScopedUsdAllocs Allocs;
177   Объявляет — FWriteScopeLock ScopeLock{Lock};
179   Объявляет — std::vector<pxr::TfToken> TokenVector;
180   Вызывает TokenVector.reserve(4)
181   Вызывает TokenVector.push_back(pxr::UsdGeomTokens->default_)
183   Если (EnumHasAllFlags(IncludedPurposeFlags, EUsdPurpose::Proxy))
185     Вызывает TokenVector.push_back(pxr::UsdGeomTokens->proxy)
188   Если (EnumHasAllFlags(IncludedPurposeFlags, EUsdPurpose::Render))
190     Вызывает TokenVector.push_back(pxr::UsdGeomTokens->render)
193   Если (EnumHasAllFlags(IncludedPurposeFlags, EUsdPurpose::Guide))
195     Вызывает TokenVector.push_back(pxr::UsdGeomTokens->guide)
198   Вызывает Impl->PxrUsdGeomBBoxCache.SetIncludedPurposes(TokenVector)
```

<a id="sym-791906"></a>

## UE::FUsdGeomBBoxCache::GetIncludedPurposes

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 202 · function

```
EUsdPurpose UE::FUsdGeomBBoxCache::GetIncludedPurposes() const
```

AST · строки 202–228

```
204 Ветка препроцессора — #if USE_USD_SDK
205   Объявляет — FScopedUsdAllocs Allocs;
206   Объявляет — FReadScopeLock ScopeLock{Lock};
208   Объявляет — EUsdPurpose Flags = EUsdPurpose::Default;
209   Перебор — for (const pxr::TfToken& Token : Impl->PxrUsdGeomBBoxCache.GetIncludedPurposes())
211     Если (Token == pxr::UsdGeomTokens->proxy)
213       Обновляет Flags операцией |= с EUsdPurpose::Proxy
215     Иначе
215       Если (Token == pxr::UsdGeomTokens->render)
217         Обновляет Flags операцией |= с EUsdPurpose::Render
219       Иначе
219         Если (Token == pxr::UsdGeomTokens->guide)
221           Обновляет Flags операцией |= с EUsdPurpose::Guide
224   Возвращает Flags
225   Ветка препроцессора — #else
226     Возвращает EUsdPurpose::Default
```

<a id="sym-791907"></a>

## UE::FUsdGeomBBoxCache::GetUseExtentsHint

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 230 · function

```
bool UE::FUsdGeomBBoxCache::GetUseExtentsHint() const
```

AST · строки 230–238

```
232 Ветка препроцессора — #if USE_USD_SDK
233   Объявляет — FReadScopeLock ScopeLock{Lock};
234   Возвращает Impl->PxrUsdGeomBBoxCache.GetUseExtentsHint()
235   Ветка препроцессора — #else
236     Возвращает false
```

<a id="sym-791908"></a>

## UE::FUsdGeomBBoxCache::GetIgnoreVisibility

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 240 · function

```
bool UE::FUsdGeomBBoxCache::GetIgnoreVisibility() const
```

AST · строки 240–248

```
242 Ветка препроцессора — #if USE_USD_SDK
243   Объявляет — FReadScopeLock ScopeLock{Lock};
244   Возвращает Impl->PxrUsdGeomBBoxCache.GetIgnoreVisibility()
245   Ветка препроцессора — #else
246     Возвращает false
```

<a id="sym-791909"></a>

## UE::FUsdGeomBBoxCache::SetTime

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 250 · function

```
void UE::FUsdGeomBBoxCache::SetTime(double UsdTimeCode)
```

AST · строки 250–257

```
252 Ветка препроцессора — #if USE_USD_SDK
253   Объявляет — FScopedUsdAllocs Allocs;
254   Объявляет — FWriteScopeLock ScopeLock{Lock};
255   Вызывает Impl->PxrUsdGeomBBoxCache.SetTime(UsdTimeCode)
```

<a id="sym-791910"></a>

## UE::FUsdGeomBBoxCache::GetTime

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomBBoxCache.cpp, строка 259 · function

```
double UE::FUsdGeomBBoxCache::GetTime() const
```

AST · строки 259–267

```
261 Ветка препроцессора — #if USE_USD_SDK
262   Объявляет — FReadScopeLock ScopeLock{Lock};
263   Возвращает Impl->PxrUsdGeomBBoxCache.GetTime().GetValue()
264   Ветка препроцессора — #else
265     Возвращает 0
```

<a id="sym-791911"></a>

## UE::Internal::FUsdGeomSubsetImpl::FUsdGeomSubsetImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 23 · prototype

```
UE::Internal::FUsdGeomSubsetImpl::FUsdGeomSubsetImpl()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791912"></a>

## UE::Internal::FUsdGeomSubsetImpl::FUsdGeomSubsetImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 26 · function

```
UE::Internal::FUsdGeomSubsetImpl::FUsdGeomSubsetImpl(const pxr::UsdPrim & InUsdPrim)
```

AST · строки 26–29

```
27 Инициализирует — : PxrUsdGeomSubset(MakeUsdStore<pxr::UsdGeomSubset>(InUsdPrim))
28 Пустое тело функции.
```

<a id="sym-791913"></a>

## UE::Internal::FUsdGeomSubsetImpl::FUsdGeomSubsetImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 31 · function

```
UE::Internal::FUsdGeomSubsetImpl::FUsdGeomSubsetImpl(const pxr::UsdGeomSubset & InUsdGeomSubset)
```

AST · строки 31–34

```
32 Инициализирует — : PxrUsdGeomSubset(InUsdGeomSubset)
33 Пустое тело функции.
```

<a id="sym-791914"></a>

## UE::Internal::FUsdGeomSubsetImpl::FUsdGeomSubsetImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 36 · function

```
UE::Internal::FUsdGeomSubsetImpl::FUsdGeomSubsetImpl(pxr::UsdGeomSubset && InUsdGeomSubset)
```

AST · строки 36–39

```
37 Инициализирует — : PxrUsdGeomSubset(MoveTemp(InUsdGeomSubset))
38 Пустое тело функции.
```

<a id="sym-791915"></a>

## UE::FUsdGeomSubset::FUsdGeomSubset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 46 · function

```
UE::FUsdGeomSubset::FUsdGeomSubset()
```

AST · строки 46–50

```
48 Объявляет — FScopedUnrealAllocs UnrealAllocs;
49 Записывает в Impl значение MakeUnique<Internal::FUsdGeomSubsetImpl>()
```

<a id="sym-791916"></a>

## UE::FUsdGeomSubset::FUsdGeomSubset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 52 · function

```
UE::FUsdGeomSubset::FUsdGeomSubset(const FUsdPrim & UsdPrim)
```

AST · строки 52–58

```
54 Ветка препроцессора — #if USE_USD_SDK
55   Объявляет — FScopedUnrealAllocs UnrealAllocs;
56   Записывает в Impl значение MakeUnique<Internal::FUsdGeomSubsetImpl>(UsdPrim)
```

<a id="sym-791917"></a>

## UE::FUsdGeomSubset::FUsdGeomSubset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 60 · function

```
UE::FUsdGeomSubset::FUsdGeomSubset(const FUsdGeomSubset & Other)
```

AST · строки 60–66

```
62 Ветка препроцессора — #if USE_USD_SDK
63   Объявляет — FScopedUnrealAllocs UnrealAllocs;
64   Записывает в Impl значение MakeUnique<Internal::FUsdGeomSubsetImpl>(Other.Impl->PxrUsdGeomSubset.Get())
```

<a id="sym-791918"></a>

## UE::FUsdGeomSubset::FUsdGeomSubset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 68 · prototype

```
UE::FUsdGeomSubset::FUsdGeomSubset(FUsdGeomSubset && Other)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791919"></a>

## UE::FUsdGeomSubset::~FUsdGeomSubset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 70 · function

```
UE::FUsdGeomSubset::~FUsdGeomSubset()
```

AST · строки 70–74

```
72 Объявляет — FScopedUnrealAllocs UnrealAllocs;
73 Вызывает Impl.Reset()
```

<a id="sym-791920"></a>

## UE::FUsdGeomSubset::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 76 · function

```
FUsdGeomSubset & UE::FUsdGeomSubset::operator =(const FUsdGeomSubset & Other)
```

Границы Ctags · строки 76–83

```
78 Ветка препроцессора — #if USE_USD_SDK
79   Объявляет — FScopedUnrealAllocs UnrealAllocs;
80   Записывает в Impl значение MakeUnique<Internal::FUsdGeomSubsetImpl>(Other.Impl->PxrUsdGeomSubset.Get())
82 Возвращает *this
```

<a id="sym-791921"></a>

## UE::FUsdGeomSubset::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 85 · function

```
FUsdGeomSubset & UE::FUsdGeomSubset::operator =(FUsdGeomSubset && Other)
```

Границы Ctags · строки 85–91

```
87 Объявляет — FScopedUnrealAllocs UnrealAllocs;
88 Записывает в Impl значение MoveTemp(Other.Impl)
90 Возвращает *this
```

<a id="sym-791922"></a>

## UE::FUsdGeomSubset::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 93 · function

```
UE::FUsdGeomSubset::operator bool() const
```

Границы Ctags · строки 93–100

```
95 Ветка препроцессора — #if USE_USD_SDK
96   Возвращает (bool)Impl->PxrUsdGeomSubset.Get()
97   Ветка препроцессора — #else
98     Возвращает false
```

<a id="sym-791923"></a>

## UE::FUsdGeomSubset::FUsdGeomSubset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 103 · function

```
UE::FUsdGeomSubset::FUsdGeomSubset(const pxr::UsdGeomSubset & InUsdGeomSubset)
```

AST · строки 103–107

```
105 Объявляет — FScopedUnrealAllocs UnrealAllocs;
106 Записывает в Impl значение MakeUnique<Internal::FUsdGeomSubsetImpl>(InUsdGeomSubset)
```

<a id="sym-791924"></a>

## UE::FUsdGeomSubset::FUsdGeomSubset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 109 · function

```
UE::FUsdGeomSubset::FUsdGeomSubset(pxr::UsdGeomSubset && InUsdGeomSubset)
```

AST · строки 109–113

```
111 Объявляет — FScopedUnrealAllocs UnrealAllocs;
112 Записывает в Impl значение MakeUnique<Internal::FUsdGeomSubsetImpl>(MoveTemp(InUsdGeomSubset))
```

<a id="sym-791925"></a>

## UE::FUsdGeomSubset::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 115 · function

```
FUsdGeomSubset & UE::FUsdGeomSubset::operator =(const pxr::UsdGeomSubset & InUsdGeomSubset)
```

Границы Ctags · строки 115–120

```
117 Объявляет — FScopedUnrealAllocs UnrealAllocs;
118 Записывает в Impl значение MakeUnique<Internal::FUsdGeomSubsetImpl>(InUsdGeomSubset)
119 Возвращает *this
```

<a id="sym-791926"></a>

## UE::FUsdGeomSubset::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 122 · function

```
FUsdGeomSubset & UE::FUsdGeomSubset::operator =(pxr::UsdGeomSubset && InUsdGeomSubset)
```

Границы Ctags · строки 122–127

```
124 Объявляет — FScopedUnrealAllocs UnrealAllocs;
125 Записывает в Impl значение MakeUnique<Internal::FUsdGeomSubsetImpl>(MoveTemp(InUsdGeomSubset))
126 Возвращает *this
```

<a id="sym-791927"></a>

## UE::FUsdGeomSubset::operator pxr::UsdGeomSubset&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 129 · function

```
UE::FUsdGeomSubset::operator pxr::UsdGeomSubset&()
```

Возвращает результат Impl->PxrUsdGeomSubset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–132

```
131 Возвращает Impl->PxrUsdGeomSubset.Get()
```

<a id="sym-791928"></a>

## UE::FUsdGeomSubset::operator const pxr::UsdGeomSubset&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 134 · function

```
UE::FUsdGeomSubset::operator const pxr::UsdGeomSubset&() const
```

Возвращает результат Impl->PxrUsdGeomSubset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–137

```
136 Возвращает Impl->PxrUsdGeomSubset.Get()
```

<a id="sym-791929"></a>

## UE::FUsdGeomSubset::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 140 · function

```
FUsdPrim UE::FUsdGeomSubset::GetPrim() const
```

AST · строки 140–147

```
142 Ветка препроцессора — #if USE_USD_SDK
143   Возвращает FUsdPrim(Impl->PxrUsdGeomSubset.Get().GetPrim())
144   Ветка препроцессора — #else
145     Возвращает FUsdPrim()
```

<a id="sym-791930"></a>

## UE::FUsdGeomSubset::GetElementTypeAttr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 149 · function

```
FUsdAttribute UE::FUsdGeomSubset::GetElementTypeAttr() const
```

AST · строки 149–156

```
151 Ветка препроцессора — #if USE_USD_SDK
152   Возвращает FUsdAttribute(Impl->PxrUsdGeomSubset.Get().GetElementTypeAttr())
153   Ветка препроцессора — #else
154     Возвращает FUsdAttribute()
```

<a id="sym-791931"></a>

## UE::FUsdGeomSubset::GetFamilyNameAttr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 158 · function

```
FUsdAttribute UE::FUsdGeomSubset::GetFamilyNameAttr() const
```

AST · строки 158–165

```
160 Ветка препроцессора — #if USE_USD_SDK
161   Возвращает FUsdAttribute(Impl->PxrUsdGeomSubset.Get().GetFamilyNameAttr())
162   Ветка препроцессора — #else
163     Возвращает FUsdAttribute()
```

<a id="sym-791932"></a>

## UE::FUsdGeomSubset::GetIndicesAttr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomSubset.cpp, строка 167 · function

```
FUsdAttribute UE::FUsdGeomSubset::GetIndicesAttr() const
```

AST · строки 167–174

```
169 Ветка препроцессора — #if USE_USD_SDK
170   Возвращает FUsdAttribute(Impl->PxrUsdGeomSubset.Get().GetIndicesAttr())
171   Ветка препроцессора — #else
172     Возвращает FUsdAttribute()
```

<a id="sym-791933"></a>

## UE::Internal::FUsdGeomXformableImpl::FUsdGeomXformableImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 23 · prototype

```
UE::Internal::FUsdGeomXformableImpl::FUsdGeomXformableImpl()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791934"></a>

## UE::Internal::FUsdGeomXformableImpl::FUsdGeomXformableImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 26 · function

```
UE::Internal::FUsdGeomXformableImpl::FUsdGeomXformableImpl(const pxr::UsdGeomXformable & InUsdGeomXformable)
```

AST · строки 26–29

```
27 Инициализирует — : PxrUsdGeomXformable(InUsdGeomXformable)
28 Пустое тело функции.
```

<a id="sym-791935"></a>

## UE::Internal::FUsdGeomXformableImpl::FUsdGeomXformableImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 31 · function

```
UE::Internal::FUsdGeomXformableImpl::FUsdGeomXformableImpl(pxr::UsdGeomXformable && InUsdGeomXformable)
```

AST · строки 31–34

```
32 Инициализирует — : PxrUsdGeomXformable(MoveTemp(InUsdGeomXformable))
33 Пустое тело функции.
```

<a id="sym-791936"></a>

## UE::Internal::FUsdGeomXformableImpl::FUsdGeomXformableImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 36 · function

```
UE::Internal::FUsdGeomXformableImpl::FUsdGeomXformableImpl(const pxr::UsdPrim & InUsdPrim)
```

AST · строки 36–39

```
37 Инициализирует — : PxrUsdGeomXformable(pxr::UsdGeomXformable(InUsdPrim))
38 Пустое тело функции.
```

<a id="sym-791937"></a>

## UE::FUsdGeomXformable::FUsdGeomXformable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 46 · function

```
UE::FUsdGeomXformable::FUsdGeomXformable()
```

AST · строки 46–50

```
48 Объявляет — FScopedUnrealAllocs UnrealAllocs;
49 Записывает в Impl значение MakeUnique<Internal::FUsdGeomXformableImpl>()
```

<a id="sym-791938"></a>

## UE::FUsdGeomXformable::FUsdGeomXformable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 52 · function

```
UE::FUsdGeomXformable::FUsdGeomXformable(const FUsdGeomXformable & Other)
```

AST · строки 52–59

```
53 Инициализирует — : FUsdTyped(Other)
55 Ветка препроцессора — #if USE_USD_SDK
56   Объявляет — FScopedUnrealAllocs UnrealAllocs;
57   Записывает в Impl значение MakeUnique<Internal::FUsdGeomXformableImpl>(Other.Impl->PxrUsdGeomXformable.Get())
```

<a id="sym-791939"></a>

## UE::FUsdGeomXformable::FUsdGeomXformable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 61 · function

```
UE::FUsdGeomXformable::FUsdGeomXformable(FUsdGeomXformable && Other)
```

AST · строки 61–65

```
62 Инициализирует — : FUsdTyped(MoveTemp(Other)) , Impl(MoveTemp(Other.Impl))
64 Пустое тело функции.
```

<a id="sym-791940"></a>

## UE::FUsdGeomXformable::FUsdGeomXformable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 67 · function

```
UE::FUsdGeomXformable::FUsdGeomXformable(const FUsdPrim & Prim)
```

AST · строки 67–74

```
68 Инициализирует — : FUsdTyped(Prim)
70 Ветка препроцессора — #if USE_USD_SDK
71   Объявляет — FScopedUnrealAllocs UnrealAllocs;
72   Записывает в Impl значение MakeUnique<Internal::FUsdGeomXformableImpl>(Prim)
```

<a id="sym-791941"></a>

## UE::FUsdGeomXformable::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 76 · function

```
FUsdGeomXformable & UE::FUsdGeomXformable::operator =(const FUsdGeomXformable & Other)
```

Границы Ctags · строки 76–86

```
78 Вызывает FUsdTyped::operator=(Other)
80 Ветка препроцессора — #if USE_USD_SDK
81   Объявляет — FScopedUnrealAllocs UnrealAllocs;
82   Записывает в Impl значение MakeUnique<Internal::FUsdGeomXformableImpl>(Other.Impl->PxrUsdGeomXformable.Get())
85 Возвращает *this
```

<a id="sym-791942"></a>

## UE::FUsdGeomXformable::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 88 · function

```
FUsdGeomXformable & UE::FUsdGeomXformable::operator =(FUsdGeomXformable && Other)
```

Границы Ctags · строки 88–96

```
90 Вызывает FUsdTyped::operator=(MoveTemp(Other))
92 Объявляет — FScopedUnrealAllocs UnrealAllocs;
93 Записывает в Impl значение MoveTemp(Other.Impl)
95 Возвращает *this
```

<a id="sym-791943"></a>

## UE::FUsdGeomXformable::~FUsdGeomXformable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 98 · function

```
UE::FUsdGeomXformable::~FUsdGeomXformable()
```

AST · строки 98–102

```
100 Объявляет — FScopedUnrealAllocs UnrealAllocs;
101 Вызывает Impl.Reset()
```

<a id="sym-791944"></a>

## UE::FUsdGeomXformable::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 104 · function

```
UE::FUsdGeomXformable::operator bool() const
```

Границы Ctags · строки 104–111

```
106 Ветка препроцессора — #if USE_USD_SDK
107   Возвращает (bool)Impl->PxrUsdGeomXformable.Get()
108   Ветка препроцессора — #else
109     Возвращает false
```

<a id="sym-791945"></a>

## UE::FUsdGeomXformable::FUsdGeomXformable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 114 · function

```
UE::FUsdGeomXformable::FUsdGeomXformable(const pxr::UsdGeomXformable & InUsdGeomXformable)
```

AST · строки 114–119

```
115 Инициализирует — : FUsdTyped(InUsdGeomXformable)
117 Объявляет — FScopedUnrealAllocs UnrealAllocs;
118 Записывает в Impl значение MakeUnique<Internal::FUsdGeomXformableImpl>(InUsdGeomXformable)
```

<a id="sym-791946"></a>

## UE::FUsdGeomXformable::FUsdGeomXformable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 121 · function

```
UE::FUsdGeomXformable::FUsdGeomXformable(pxr::UsdGeomXformable && InUsdGeomXformable)
```

AST · строки 121–126

```
122 Инициализирует — : FUsdTyped(MoveTemp(InUsdGeomXformable))
124 Объявляет — FScopedUnrealAllocs UnrealAllocs;
125 Записывает в Impl значение MakeUnique<Internal::FUsdGeomXformableImpl>(MoveTemp(InUsdGeomXformable))
```

<a id="sym-791947"></a>

## UE::FUsdGeomXformable::FUsdGeomXformable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 128 · function

```
UE::FUsdGeomXformable::FUsdGeomXformable(const pxr::UsdPrim & Prim)
```

AST · строки 128–133

```
129 Инициализирует — : FUsdTyped(Prim)
131 Объявляет — FScopedUnrealAllocs UnrealAllocs;
132 Записывает в Impl значение MakeUnique<Internal::FUsdGeomXformableImpl>(Prim)
```

<a id="sym-791948"></a>

## UE::FUsdGeomXformable::operator pxr::UsdGeomXformable&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 135 · function

```
UE::FUsdGeomXformable::operator pxr::UsdGeomXformable&()
```

Возвращает результат Impl->PxrUsdGeomXformable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 135–138

```
137 Возвращает Impl->PxrUsdGeomXformable.Get()
```

<a id="sym-791949"></a>

## UE::FUsdGeomXformable::operator const pxr::UsdGeomXformable&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 140 · function

```
UE::FUsdGeomXformable::operator const pxr::UsdGeomXformable&() const
```

Возвращает результат Impl->PxrUsdGeomXformable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 140–143

```
142 Возвращает Impl->PxrUsdGeomXformable.Get()
```

<a id="sym-791950"></a>

## UE::FUsdGeomXformable::GetResetXformStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 146 · function

```
bool UE::FUsdGeomXformable::GetResetXformStack() const
```

AST · строки 146–153

```
148 Ветка препроцессора — #if USE_USD_SDK
149   Возвращает Impl->PxrUsdGeomXformable.Get().GetResetXformStack()
150   Ветка препроцессора — #else
151     Возвращает false
```

<a id="sym-791951"></a>

## UE::FUsdGeomXformable::TransformMightBeTimeVarying

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 155 · function

```
bool UE::FUsdGeomXformable::TransformMightBeTimeVarying() const
```

AST · строки 155–162

```
157 Ветка препроцессора — #if USE_USD_SDK
158   Возвращает Impl->PxrUsdGeomXformable.Get().TransformMightBeTimeVarying()
159   Ветка препроцессора — #else
160     Возвращает false
```

<a id="sym-791952"></a>

## UE::FUsdGeomXformable::GetTimeSamples

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 164 · function

```
bool UE::FUsdGeomXformable::GetTimeSamples(TArray<double> * Times) const
```

AST · строки 164–189

```
166 Если (!Times)
168   Возвращает false
171 Ветка препроцессора — #if USE_USD_SDK
172   Объявляет — FScopedUsdAllocs UsdAllocs;
173   Объявляет — std::vector<double> UsdTimes;
175   Если (Impl->PxrUsdGeomXformable.Get().GetTimeSamples(&UsdTimes))
177     Вызывает Times->Empty(UsdTimes.size())
179     Перебор — for (double UsdTime : UsdTimes)
181       Вызывает Times->Add(UsdTime)
184     Возвращает true
188 Возвращает false
```

<a id="sym-791953"></a>

## UE::FUsdGeomXformable::GetXformOpOrderAttr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 191 · function

```
FUsdAttribute UE::FUsdGeomXformable::GetXformOpOrderAttr() const
```

AST · строки 191–198

```
193 Ветка препроцессора — #if USE_USD_SDK
194   Возвращает FUsdAttribute(Impl->PxrUsdGeomXformable.Get().GetXformOpOrderAttr())
195   Ветка препроцессора — #else
196     Возвращает FUsdAttribute()
```

<a id="sym-791954"></a>

## UE::FUsdGeomXformable::ClearXformOpOrder

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdGeomXformable.cpp, строка 200 · function

```
bool UE::FUsdGeomXformable::ClearXformOpOrder() const
```

AST · строки 200–207

```
202 Ветка препроцессора — #if USE_USD_SDK
203   Возвращает Impl->PxrUsdGeomXformable.Get().ClearXformOpOrder()
204   Ветка препроцессора — #else
205     Возвращает false
```

<a id="sym-791955"></a>

## UE::Internal::FUsdPayloadsImpl::FUsdPayloadsImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 23 · prototype

```
UE::Internal::FUsdPayloadsImpl::FUsdPayloadsImpl()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791956"></a>

## UE::Internal::FUsdPayloadsImpl::FUsdPayloadsImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 26 · function

```
UE::Internal::FUsdPayloadsImpl::FUsdPayloadsImpl(const pxr::UsdPayloads & InUsdPayloads)
```

AST · строки 26–29

```
27 Инициализирует — : PxrUsdPrim(InUsdPayloads.GetPrim())
28 Пустое тело функции.
```

<a id="sym-791957"></a>

## UE::Internal::FUsdPayloadsImpl::FUsdPayloadsImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 31 · function

```
UE::Internal::FUsdPayloadsImpl::FUsdPayloadsImpl(pxr::UsdPayloads && InUsdPayloads)
```

AST · строки 31–34

```
32 Инициализирует — : PxrUsdPrim(InUsdPayloads.GetPrim())
33 Пустое тело функции.
```

<a id="sym-791958"></a>

## UE::Internal::FUsdPayloadsImpl::FUsdPayloadsImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 36 · function

```
UE::Internal::FUsdPayloadsImpl::FUsdPayloadsImpl(const pxr::UsdPrim & InUsdPrim)
```

AST · строки 36–39

```
37 Инициализирует — : PxrUsdPrim(InUsdPrim)
38 Пустое тело функции.
```

<a id="sym-791959"></a>

## UE::Internal::FUsdPayloadsImpl::GetInner

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 41 · function

```
pxr::UsdPayloads UE::Internal::FUsdPayloadsImpl::GetInner()
```

AST · строки 41–45

```
43 Объявляет — FScopedUsdAllocs UsdAllocs;
44 Возвращает PxrUsdPrim.Get().GetPayloads()
```

<a id="sym-791960"></a>

## UE::FUsdPayloads::FUsdPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 53 · function

```
UE::FUsdPayloads::FUsdPayloads()
```

AST · строки 53–56

```
55 Записывает в Impl значение MakeUnique<Internal::FUsdPayloadsImpl>()
```

<a id="sym-791961"></a>

## UE::FUsdPayloads::FUsdPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 58 · function

```
UE::FUsdPayloads::FUsdPayloads(const FUsdPayloads & Other)
```

AST · строки 58–63

```
60 Ветка препроцессора — #if USE_USD_SDK
61   Записывает в Impl значение MakeUnique<Internal::FUsdPayloadsImpl>(Other.Impl->PxrUsdPrim.Get())
```

<a id="sym-791962"></a>

## UE::FUsdPayloads::FUsdPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 65 · prototype

```
UE::FUsdPayloads::FUsdPayloads(FUsdPayloads && Other)
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791963"></a>

## UE::FUsdPayloads::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 67 · function

```
FUsdPayloads & UE::FUsdPayloads::operator =(const FUsdPayloads & Other)
```

Границы Ctags · строки 67–74

```
69 Ветка препроцессора — #if USE_USD_SDK
70   Записывает в Impl значение MakeUnique<Internal::FUsdPayloadsImpl>(Other.Impl->PxrUsdPrim.Get())
73 Возвращает *this
```

<a id="sym-791964"></a>

## UE::FUsdPayloads::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 76 · function

```
FUsdPayloads & UE::FUsdPayloads::operator =(FUsdPayloads && Other)
```

Границы Ctags · строки 76–81

```
78 Записывает в Impl значение MoveTemp(Other.Impl)
80 Возвращает *this
```

<a id="sym-791965"></a>

## UE::FUsdPayloads::~FUsdPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 83 · function

```
UE::FUsdPayloads::~FUsdPayloads()
```

Передаёт управление Impl.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Impl.Reset()
```

<a id="sym-791966"></a>

## UE::FUsdPayloads::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 88 · function

```
UE::FUsdPayloads::operator bool() const
```

Границы Ctags · строки 88–95

```
90 Ветка препроцессора — #if USE_USD_SDK
91   Возвращает (bool)Impl->PxrUsdPrim.Get()
92   Ветка препроцессора — #else
93     Возвращает false
```

<a id="sym-791967"></a>

## UE::FUsdPayloads::FUsdPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 98 · function

```
UE::FUsdPayloads::FUsdPayloads(const pxr::UsdPayloads & InUsdPayloads)
```

AST · строки 98–101

```
100 Записывает в Impl значение MakeUnique<Internal::FUsdPayloadsImpl>(InUsdPayloads)
```

<a id="sym-791968"></a>

## UE::FUsdPayloads::FUsdPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 103 · function

```
UE::FUsdPayloads::FUsdPayloads(pxr::UsdPayloads && InUsdPayloads)
```

AST · строки 103–106

```
105 Записывает в Impl значение MakeUnique<Internal::FUsdPayloadsImpl>(MoveTemp(InUsdPayloads))
```

<a id="sym-791969"></a>

## UE::FUsdPayloads::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 108 · function

```
FUsdPayloads & UE::FUsdPayloads::operator =(const pxr::UsdPayloads & InUsdPayloads)
```

Границы Ctags · строки 108–112

```
110 Записывает в Impl значение MakeUnique<Internal::FUsdPayloadsImpl>(InUsdPayloads)
111 Возвращает *this
```

<a id="sym-791970"></a>

## UE::FUsdPayloads::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 114 · function

```
FUsdPayloads & UE::FUsdPayloads::operator =(pxr::UsdPayloads && InUsdPayloads)
```

Границы Ctags · строки 114–118

```
116 Записывает в Impl значение MakeUnique<Internal::FUsdPayloadsImpl>(MoveTemp(InUsdPayloads))
117 Возвращает *this
```

<a id="sym-791971"></a>

## UE::FUsdPayloads::operator pxr::UsdPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 120 · function

```
UE::FUsdPayloads::operator pxr::UsdPayloads()
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 120–123

```
122 Возвращает Impl->GetInner()
```

<a id="sym-791972"></a>

## UE::FUsdPayloads::operator const pxr::UsdPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 125 · function

```
UE::FUsdPayloads::operator const pxr::UsdPayloads() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–128

```
127 Возвращает Impl->GetInner()
```

<a id="sym-791973"></a>

## UE::FUsdPayloads::FUsdPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 131 · function

```
UE::FUsdPayloads::FUsdPayloads(const pxr::UsdPrim & InPrim)
```

AST · строки 131–134

```
133 Записывает в Impl значение MakeUnique<Internal::FUsdPayloadsImpl>(InPrim)
```

<a id="sym-791974"></a>

## UE::FUsdPayloads::AddPayload

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 137 · function

```
bool UE::FUsdPayloads::AddPayload(const FSdfPayload & Payload,EUsdListPosition Position)
```

AST · строки 137–155

```
139 Ветка препроцессора — #if USE_USD_SDK
140   Если (Impl->PxrUsdPrim.Get())
142     Объявляет — FScopedUsdAllocs UsdAllocs;
144     Объявляет — const std::string AssetPath(TCHAR_TO_UTF8(*Payload.AssetPath));
145     Объявляет — const pxr::SdfPath UsdPrimPath(Payload.PrimPath);
146     Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(Payload.LayerOffset.Offset, Payload.LayerOffset.Scale);
148     Объявляет — const pxr::SdfPayload UsdPayload(AssetPath, UsdPrimPath, UsdLayerOffset);
150     Возвращает Impl->PxrUsdPrim.Get().GetPayloads().AddPayload(UsdPayload, static_cast<pxr::UsdListPosition>(Position))
154 Возвращает false
```

<a id="sym-791975"></a>

## UE::FUsdPayloads::AddPayload

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 157 · function

```
bool UE::FUsdPayloads::AddPayload(const FString & Identifier,const FSdfPath & PrimPath,const FSdfLayerOffset & LayerOffset,EUsdListPosition Position)
```

AST · строки 157–178

```
159 Ветка препроцессора — #if USE_USD_SDK
160   Если (Impl->PxrUsdPrim.Get())
162     Объявляет — FScopedUsdAllocs UsdAllocs;
164     Объявляет — const std::string UsdIdentifier(TCHAR_TO_UTF8(*Identifier));
165     Объявляет — const pxr::SdfPath UsdPrimPath(PrimPath);
166     Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(LayerOffset.Offset, LayerOffset.Scale);
168     Возвращает Impl->PxrUsdPrim.Get().GetPayloads().AddPayload( UsdIdentifier, UsdPrimPath, UsdLayerOffset, static_cast<pxr::UsdListPosition>(Position) )
177 Возвращает false
```

<a id="sym-791976"></a>

## UE::FUsdPayloads::AddPayload

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 180 · function

```
bool UE::FUsdPayloads::AddPayload(const FString & Identifier,const FSdfLayerOffset & LayerOffset,EUsdListPosition Position)
```

AST · строки 180–195

```
182 Ветка препроцессора — #if USE_USD_SDK
183   Если (Impl->PxrUsdPrim.Get())
185     Объявляет — FScopedUsdAllocs UsdAllocs;
187     Объявляет — const std::string UsdIdentifier(TCHAR_TO_UTF8(*Identifier));
188     Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(LayerOffset.Offset, LayerOffset.Scale);
190     Возвращает Impl->PxrUsdPrim.Get().GetPayloads().AddPayload(UsdIdentifier, UsdLayerOffset, static_cast<pxr::UsdListPosition>(Position))
194 Возвращает false
```

<a id="sym-791977"></a>

## UE::FUsdPayloads::AddInternalPayload

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 197 · function

```
bool UE::FUsdPayloads::AddInternalPayload(const FSdfPath & PrimPath,const FSdfLayerOffset & LayerOffset,EUsdListPosition Position)
```

AST · строки 197–212

```
199 Ветка препроцессора — #if USE_USD_SDK
200   Если (Impl->PxrUsdPrim.Get())
202     Объявляет — FScopedUsdAllocs UsdAllocs;
204     Объявляет — const pxr::SdfPath UsdPrimPath(PrimPath);
205     Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(LayerOffset.Offset, LayerOffset.Scale);
207     Возвращает Impl->PxrUsdPrim.Get().GetPayloads().AddInternalPayload(UsdPrimPath, UsdLayerOffset, static_cast<pxr::UsdListPosition>(Position))
211 Возвращает false
```

<a id="sym-791978"></a>

## UE::FUsdPayloads::RemovePayload

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 214 · function

```
bool UE::FUsdPayloads::RemovePayload(const FSdfPayload & Payload)
```

AST · строки 214–232

```
216 Ветка препроцессора — #if USE_USD_SDK
217   Если (Impl->PxrUsdPrim.Get())
219     Объявляет — FScopedUsdAllocs UsdAllocs;
221     Объявляет — const std::string AssetPath(TCHAR_TO_UTF8(*Payload.AssetPath));
222     Объявляет — const pxr::SdfPath UsdPrimPath(Payload.PrimPath);
223     Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(Payload.LayerOffset.Offset, Payload.LayerOffset.Scale);
225     Объявляет — const pxr::SdfPayload UsdPayload(AssetPath, UsdPrimPath, UsdLayerOffset);
227     Возвращает Impl->PxrUsdPrim.Get().GetPayloads().RemovePayload(UsdPayload)
231 Возвращает false
```

<a id="sym-791979"></a>

## UE::FUsdPayloads::ClearPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 234 · function

```
bool UE::FUsdPayloads::ClearPayloads()
```

AST · строки 234–246

```
236 Ветка препроцессора — #if USE_USD_SDK
237   Если (Impl->PxrUsdPrim.Get())
239     Объявляет — FScopedUsdAllocs UsdAllocs;
241     Возвращает Impl->PxrUsdPrim.Get().GetPayloads().ClearPayloads()
245 Возвращает false
```

<a id="sym-791980"></a>

## UE::FUsdPayloads::SetPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 248 · function

```
bool UE::FUsdPayloads::SetPayloads(const TArray<FSdfPayload> & Items)
```

AST · строки 248–272

```
250 Ветка препроцессора — #if USE_USD_SDK
251   Если (Impl->PxrUsdPrim.Get())
253     Объявляет — FScopedUsdAllocs UsdAllocs;
255     Объявляет — std::vector<pxr::SdfPayload> UsdPayloads;
256     Вызывает UsdPayloads.reserve(Items.Num())
258     Перебор — for (const FSdfPayload& Item : Items)
260       Объявляет — const std::string AssetPath(TCHAR_TO_UTF8(*Item.AssetPath));
261       Объявляет — const pxr::SdfPath UsdPrimPath(Item.PrimPath);
262       Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(Item.LayerOffset.Offset, Item.LayerOffset.Scale);
264       Вызывает UsdPayloads.emplace_back(AssetPath, UsdPrimPath, UsdLayerOffset)
267     Возвращает Impl->PxrUsdPrim.Get().GetPayloads().SetPayloads(UsdPayloads)
271 Возвращает false
```

<a id="sym-791981"></a>

## UE::FUsdPayloads::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPayloads.cpp, строка 274 · function

```
FUsdPrim UE::FUsdPayloads::GetPrim() const
```

AST · строки 274–284

```
276 Ветка препроцессора — #if USE_USD_SDK
277   Если (Impl->PxrUsdPrim.Get())
279     Возвращает FUsdPrim(Impl->PxrUsdPrim.Get())
283 Возвращает FUsdPrim{}
```

<a id="sym-791982"></a>

## UE::Internal::FUsdPrimImpl::FUsdPrimImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 34 · prototype

```
UE::Internal::FUsdPrimImpl::FUsdPrimImpl()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791983"></a>

## UE::Internal::FUsdPrimImpl::FUsdPrimImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 41 · function

```
UE::Internal::FUsdPrimImpl::FUsdPrimImpl(const pxr::UsdPrim & InUsdPrim)
```

AST · строки 41–47

```
42 Инициализирует — : PxrUsdPrim(InUsdPrim)
44 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
45   Записывает в DebugPath значение FString{UTF8_TO_TCHAR(PxrUsdPrim.Get().GetPrimPath().GetString().c_str())}
```

<a id="sym-791984"></a>

## UE::Internal::FUsdPrimImpl::FUsdPrimImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 49 · function

```
UE::Internal::FUsdPrimImpl::FUsdPrimImpl(pxr::UsdPrim && InUsdPrim)
```

AST · строки 49–55

```
50 Инициализирует — : PxrUsdPrim(MoveTemp(InUsdPrim))
52 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
53   Записывает в DebugPath значение FString{UTF8_TO_TCHAR(PxrUsdPrim.Get().GetPrimPath().GetString().c_str())}
```

<a id="sym-791985"></a>

## UE::FUsdPrim::FUsdPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 62 · function

```
UE::FUsdPrim::FUsdPrim()
```

AST · строки 62–66

```
64 Объявляет — FScopedUnrealAllocs UnrealAllocs;
65 Записывает в Impl значение MakeUnique<Internal::FUsdPrimImpl>()
```

<a id="sym-791986"></a>

## UE::FUsdPrim::FUsdPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 68 · function

```
UE::FUsdPrim::FUsdPrim(const FUsdPrim & Other)
```

AST · строки 68–74

```
70 Ветка препроцессора — #if USE_USD_SDK
71   Объявляет — FScopedUnrealAllocs UnrealAllocs;
72   Записывает в Impl значение MakeUnique<Internal::FUsdPrimImpl>(Other.Impl->PxrUsdPrim.Get())
```

<a id="sym-791987"></a>

## UE::FUsdPrim::FUsdPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 76 · prototype

```
UE::FUsdPrim::FUsdPrim(FUsdPrim && Other)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-791988"></a>

## UE::FUsdPrim::~FUsdPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 78 · function

```
UE::FUsdPrim::~FUsdPrim()
```

AST · строки 78–82

```
80 Объявляет — FScopedUnrealAllocs UnrealAllocs;
81 Вызывает Impl.Reset()
```

<a id="sym-791989"></a>

## UE::FUsdPrim::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 84 · function

```
FUsdPrim & UE::FUsdPrim::operator =(const FUsdPrim & Other)
```

Границы Ctags · строки 84–91

```
86 Ветка препроцессора — #if USE_USD_SDK
87   Объявляет — FScopedUnrealAllocs UnrealAllocs;
88   Записывает в Impl значение MakeUnique<Internal::FUsdPrimImpl>(Other.Impl->PxrUsdPrim.Get())
90 Возвращает *this
```

<a id="sym-791990"></a>

## UE::FUsdPrim::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 93 · function

```
FUsdPrim & UE::FUsdPrim::operator =(FUsdPrim && Other)
```

Границы Ctags · строки 93–99

```
95 Объявляет — FScopedUnrealAllocs UnrealAllocs;
96 Записывает в Impl значение MoveTemp(Other.Impl)
98 Возвращает *this
```

<a id="sym-791991"></a>

## UE::FUsdPrim::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 101 · function

```
UE::FUsdPrim::operator bool() const
```

Границы Ctags · строки 101–108

```
103 Ветка препроцессора — #if USE_USD_SDK
104   Возвращает (bool)Impl->PxrUsdPrim.Get()
105   Ветка препроцессора — #else
106     Возвращает false
```

<a id="sym-791992"></a>

## UE::FUsdPrim::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 110 · function

```
bool UE::FUsdPrim::operator ==(const FUsdPrim & Other) const
```

AST · строки 110–117

```
112 Ветка препроцессора — #if USE_USD_SDK
113   Возвращает Impl->PxrUsdPrim.Get() == Other.Impl->PxrUsdPrim.Get()
114   Ветка препроцессора — #else
115     Возвращает false
```

<a id="sym-791993"></a>

## UE::FUsdPrim::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 119 · function

```
bool UE::FUsdPrim::operator !=(const FUsdPrim & Other) const
```

AST · строки 119–122

```
121 Возвращает !(*this == Other)
```

<a id="sym-791994"></a>

## UE::FUsdPrim::FUsdPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 125 · function

```
UE::FUsdPrim::FUsdPrim(const pxr::UsdPrim & InUsdPrim)
```

AST · строки 125–129

```
127 Объявляет — FScopedUnrealAllocs UnrealAllocs;
128 Записывает в Impl значение MakeUnique<Internal::FUsdPrimImpl>(InUsdPrim)
```

<a id="sym-791995"></a>

## UE::FUsdPrim::FUsdPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 131 · function

```
UE::FUsdPrim::FUsdPrim(pxr::UsdPrim && InUsdPrim)
```

AST · строки 131–135

```
133 Объявляет — FScopedUnrealAllocs UnrealAllocs;
134 Записывает в Impl значение MakeUnique<Internal::FUsdPrimImpl>(MoveTemp(InUsdPrim))
```

<a id="sym-791996"></a>

## UE::FUsdPrim::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 137 · function

```
FUsdPrim & UE::FUsdPrim::operator =(const pxr::UsdPrim & InUsdPrim)
```

Границы Ctags · строки 137–142

```
139 Объявляет — FScopedUnrealAllocs UnrealAllocs;
140 Записывает в Impl значение MakeUnique<Internal::FUsdPrimImpl>(InUsdPrim)
141 Возвращает *this
```

<a id="sym-791997"></a>

## UE::FUsdPrim::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 144 · function

```
FUsdPrim & UE::FUsdPrim::operator =(pxr::UsdPrim && InUsdPrim)
```

Границы Ctags · строки 144–149

```
146 Объявляет — FScopedUnrealAllocs UnrealAllocs;
147 Записывает в Impl значение MakeUnique<Internal::FUsdPrimImpl>(MoveTemp(InUsdPrim))
148 Возвращает *this
```

<a id="sym-791998"></a>

## UE::FUsdPrim::operator pxr::UsdPrim&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 151 · function

```
UE::FUsdPrim::operator pxr::UsdPrim&()
```

Возвращает результат Impl->PxrUsdPrim.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 151–154

```
153 Возвращает Impl->PxrUsdPrim.Get()
```

<a id="sym-791999"></a>

## UE::FUsdPrim::operator const pxr::UsdPrim&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 156 · function

```
UE::FUsdPrim::operator const pxr::UsdPrim&() const
```

Возвращает результат Impl->PxrUsdPrim.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 156–159

```
158 Возвращает Impl->PxrUsdPrim.Get()
```

<a id="sym-792000"></a>

## UE::FUsdPrim::GetMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 162 · function

```
bool UE::FUsdPrim::GetMetadata(const TCHAR * Key,UE::FVtValue & Value) const
```

AST · строки 162–169

```
164 Ветка препроцессора — #if USE_USD_SDK
165   Возвращает Impl->PxrUsdPrim.Get().GetMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)}, &Value.GetUsdValue())
166   Ветка препроцессора — #else
167     Возвращает false
```


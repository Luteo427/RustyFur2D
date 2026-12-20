# Записи 494001–495000

[По модулям](README.md) · [Предыдущий том](symbols-0494.md) · [Следующий том](symbols-0496.md)

<a id="sym-494001"></a>

## FMetaHumanCharacterEditorBuild::CollectDependencies

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 257 · prototype

```
UE_API void FMetaHumanCharacterEditorBuild::CollectDependencies(const TArray<UObject * > & InRootObjects,const TSet<FString> & InAllowedMountPoints,TSet<UObject * > & OutDependencies)
```

[Разбор связанной реализации](symbols-0491.md#sym-490113)

Комментарий исходника

```
Finds all the outer objects that are dependencies of the input root objects by walking recursively over all referenced objects
It limits the tracking to the MetaHuman Character plugin and Game mount point by default
Note that dependencies do not have to be saved on disk

@param InRootObjects array of objects to look for their dependencies
@param InAllowedMountPoints additional mount points that are allowed in tracking the references (on top for MHC and Game) 
@param OutDependencies set with all dependency objects
```

<a id="sym-494002"></a>

## FMetaHumanCharacterEditorBuild::CollectUObjectReferencesFromStruct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 266 · prototype

```
UE_API void FMetaHumanCharacterEditorBuild::CollectUObjectReferencesFromStruct(const UStruct * StructType,const void * StructPtr,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0491.md#sym-490112)

Комментарий исходника

```
Populates an array with all the objects referenced by the input instanced struct

@param StructType UStruct instance type
@param StructPtr pointer to UStruct data 
@param OutObjects array of UObjects that are referenced by the struct
```

<a id="sym-494003"></a>

## FMetaHumanCharacterEditorBuild::GetMetaHumanAssetVersion

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 271 · prototype

```
UE_API UE::MetaHuman::FMetaHumanAssetVersion FMetaHumanCharacterEditorBuild::GetMetaHumanAssetVersion(TNotNull<const UObject * > InAsset)
```

[Разбор связанной реализации](symbols-0491.md#sym-490118)

Комментарий исходника

```
Helper returning the version stored in the metadata. Version of 0.0 is returned if metadata is not found
```

<a id="sym-494004"></a>

## FMetaHumanCharacterEditorBuild::GetMetaHumanAssetVersion

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 274 · prototype

```
UE_API UE::MetaHuman::FMetaHumanAssetVersion FMetaHumanCharacterEditorBuild::GetMetaHumanAssetVersion()
```

[Разбор связанной реализации](symbols-0491.md#sym-490119)

<a id="sym-494005"></a>

## FMetaHumanCharacterEditorBuild::GetCurrentMetaHumanAssetVersion

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 279 · prototype

```
UE_API UE::MetaHuman::FMetaHumanAssetVersion FMetaHumanCharacterEditorBuild::GetCurrentMetaHumanAssetVersion()
```

[Разбор связанной реализации](symbols-0491.md#sym-490120)

Комментарий исходника

```
Helper returning the Actor BP version used in the plugin as the current engine version
```

<a id="sym-494006"></a>

## FMetaHumanCharacterEditorBuild::GetFirstMetaHumanCompatibleVersion

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 284 · prototype

```
UE_API UE::MetaHuman::FMetaHumanAssetVersion FMetaHumanCharacterEditorBuild::GetFirstMetaHumanCompatibleVersion()
```

[Разбор связанной реализации](symbols-0491.md#sym-490121)

Комментарий исходника

```
Helper returning the earliest compatible version of the engine for MetaHuman Character
```

<a id="sym-494007"></a>

## FMetaHumanCharacterEditorBuild::MetaHumanAssetMetadataVersionIsCompatible

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 289 · prototype

```
UE_API bool FMetaHumanCharacterEditorBuild::MetaHumanAssetMetadataVersionIsCompatible(TNotNull<const UObject * > InAsset)
```

[Разбор связанной реализации](symbols-0491.md#sym-490122)

Комментарий исходника

```
Helper to check if provided asset has matching or higher version in metadata.
```

<a id="sym-494008"></a>

## FMetaHumanCharacterEditorBuild::SetMetaHumanVersionMetadata

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterBuild.h, строка 294 · prototype

```
UE_API void FMetaHumanCharacterEditorBuild::SetMetaHumanVersionMetadata(TNotNull<UObject * > InObject)
```

[Разбор связанной реализации](symbols-0491.md#sym-490123)

Комментарий исходника

```
Helper to set the latest MetaHuman Asset Version used in the plugin
```

<a id="sym-494009"></a>

## FMetaHumanCharacterEditorMeshImportContext::MeshImportFinished

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterMeshImportContext.h, строка 30 · prototype

```
void FMetaHumanCharacterEditorMeshImportContext::MeshImportFinished()
```

[Разбор связанной реализации](symbols-0491.md#sym-490143)

Комментарий исходника

```
Marks the mesh import as finished and reset all of the state associated with it
```

<a id="sym-494010"></a>

## FMetaHumanCharacterEditorMeshImportContext::HasActiveRequest

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterMeshImportContext.h, строка 35 · prototype

```
bool FMetaHumanCharacterEditorMeshImportContext::HasActiveRequest() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490144)

Комментарий исходника

```
Returns true if there is an active mesh import process
```

<a id="sym-494011"></a>

## FMetaHumanCharacterEditorCloudRequests::TextureSynthesisRequestFinished

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterService.h, строка 61 · prototype

```
void FMetaHumanCharacterEditorCloudRequests::TextureSynthesisRequestFinished()
```

[Разбор связанной реализации](symbols-0491.md#sym-490148)

Комментарий исходника

```
Marks the texture synthesis request as finished and reset all of the state associated with it
```

<a id="sym-494012"></a>

## FMetaHumanCharacterEditorCloudRequests::BodyTextureRequestFinished

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterService.h, строка 66 · prototype

```
void FMetaHumanCharacterEditorCloudRequests::BodyTextureRequestFinished()
```

[Разбор связанной реализации](symbols-0491.md#sym-490149)

Комментарий исходника

```
Marks the body texture request as finished and reset all of the state associated with it
```

<a id="sym-494013"></a>

## FMetaHumanCharacterEditorCloudRequests::AutoRiggingRequestFinished

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterService.h, строка 71 · prototype

```
void FMetaHumanCharacterEditorCloudRequests::AutoRiggingRequestFinished()
```

[Разбор связанной реализации](symbols-0491.md#sym-490150)

Комментарий исходника

```
Marks the auto rigging request as finished and reset all of the state associated with it
```

<a id="sym-494014"></a>

## FMetaHumanCharacterEditorCloudRequests::HasActiveRequest

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterService.h, строка 76 · prototype

```
bool FMetaHumanCharacterEditorCloudRequests::HasActiveRequest() const
```

[Разбор связанной реализации](symbols-0491.md#sym-490151)

Комментарий исходника

```
Returns true if there is an active texture synthesis or auto-rigging request
```

<a id="sym-494015"></a>

## FMetaHumanCharacterEditorCloudRequests::InitFaceAutoRigParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterService.h, строка 81 · prototype

```
void FMetaHumanCharacterEditorCloudRequests::InitFaceAutoRigParams(const FMetaHumanCharacterIdentity::FState & InFaceState,TSharedRef<const IDNAReader> InFaceDNAReader,UE::MetaHuman::FTargetSolveParameters & OutAutoRigParameters)
```

[Разбор связанной реализации](symbols-0491.md#sym-490152)

Комментарий исходника

```
Initializes the passed FTargetSolveParameters from the input face data
```

<a id="sym-494016"></a>

## FMetaHumanCharacterEditorCloudRequests::GenerateTexturesFromResponse

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterService.h, строка 92 · prototype

```
bool FMetaHumanCharacterEditorCloudRequests::GenerateTexturesFromResponse(TSharedPtr<UE::MetaHuman::FFaceHighFrequencyData> InResponse,const class FMetaHumanFaceTextureSynthesizer & InFaceTextureSynthesizer,TSharedRef<struct FMetaHumanCharacterEditorData> InCharacterData,TNotNull<class UMetaHumanCharacter * > InMetaHumanCharacter)
```

[Разбор связанной реализации](symbols-0491.md#sym-490153)

Комментарий исходника

```
Generates the face textures from the data in the service respond. 
Normals and cavity are assigned directly, while albedos are synthesized using InFaceTextureSynthesizer. 

Returns true if the Character texture objects were updated
```

<a id="sym-494017"></a>

## FMetaHumanCharacterEditorCloudRequests::GenerateBodyTexturesFromResponse

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterService.h, строка 98 · prototype

```
bool FMetaHumanCharacterEditorCloudRequests::GenerateBodyTexturesFromResponse(TSharedPtr<UE::MetaHuman::FBodyHighFrequencyData> InResponse,TSharedRef<FMetaHumanCharacterEditorData> InCharacterData,TNotNull<class UMetaHumanCharacter * > InMetaHumanCharacter)
```

[Разбор связанной реализации](symbols-0491.md#sym-490154)

<a id="sym-494018"></a>

## UE::MetaHuman::Build::CreateNewIncompleteSkeletalIncludingMeshDescriptions

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkelmeshHelper.h, строка 20 · prototype

```
UE_API USkeletalMesh * UE::MetaHuman::Build::CreateNewIncompleteSkeletalIncludingMeshDescriptions(UObject * InOuter,TArray<UDynamicMesh * > FromDynamicMeshLODs,USkeleton * InSkeleton,FGeometryScriptCreateNewSkeletalMeshAssetOptions Options,EGeometryScriptOutcomePins & Outcome)
```

[Разбор связанной реализации](symbols-0491.md#sym-490160)

Комментарий исходника

```
Creates an incomplete transient skeletal mesh that only includes the skeleton and the updated mesh descriptions.
Render data is not created or submitted.

code is a stripped version of UGeometryScriptLibrary_CreateNewAssetFunctions::CreateNewSkeletalMeshAssetFromMeshLODs()
```

<a id="sym-494019"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 32 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterAccentRegion,EMetaHumanCharacterAccentRegion::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-494020"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 43 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterAccentRegionParameter,EMetaHumanCharacterAccentRegionParameter::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-494021"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 56 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterFrecklesParameter,EMetaHumanCharacterFrecklesParameter::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-494022"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 67 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterPalmParameters,EMetaHumanCharacterPalmParameters::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-494023"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 79 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterNailParameters,EMetaHumanCharacterNailParameters::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-494024"></a>

## FMetaHumanCharacterSkinMaterials::GetSkinMaterialSlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 95 · prototype

```
UE_API FName FMetaHumanCharacterSkinMaterials::GetSkinMaterialSlotName(EMetaHumanCharacterSkinMaterialSlot InSlot)
```

[Разбор связанной реализации](symbols-0491.md#sym-490167)

Комментарий исходника

```
Returns the material slot names for the skin materials
```

<a id="sym-494025"></a>

## FMetaHumanCharacterSkinMaterials::GetFaceTextureParameterName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 103 · prototype

```
UE_API FName FMetaHumanCharacterSkinMaterials::GetFaceTextureParameterName(EFaceTextureType InTextureType,bool bInWithVTSupport=false)
```

[Разбор связанной реализации](symbols-0491.md#sym-490168)

Комментарий исходника

```
@brief Returns the material parameter name for the a given synthesized texture type

@param InTextureType the face texture type to get the parameter name for
@param bInWithVTSupport Whether or not to return the virtual texture parameter name if supported
```

<a id="sym-494026"></a>

## FMetaHumanCharacterSkinMaterials::GetBodyTextureParameterName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 111 · prototype

```
UE_API FName FMetaHumanCharacterSkinMaterials::GetBodyTextureParameterName(EBodyTextureType InTextureType,bool bInWithVTSupport=false)
```

[Разбор связанной реализации](symbols-0491.md#sym-490169)

Комментарий исходника

```
@brief Returns the material parameter name for the a given body texture type

@param InTextureType the body texture type to get the parameter name for
@param bInWithVTSupport Whether or not to return the virtual texture parameter name if supported
```

<a id="sym-494027"></a>

## FMetaHumanCharacterSkinMaterials::ForEachFaceMaterialSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 127 · prototype

```
void FMetaHumanCharacterSkinMaterials::ForEachFaceMaterialSlot(const FMetaHumanCharacterFaceMaterialSet & InMaterialSet,TFunction<void (FName,const class UMaterialInterface *)> InCallback)
```

[Разбор связанной реализации](symbols-0491.md#sym-490166)

<a id="sym-494028"></a>

## FMetaHumanCharacterSkinMaterials::SetHeadMaterialsOnMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 129 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::SetHeadMaterialsOnMesh(const FMetaHumanCharacterFaceMaterialSet & InMaterialSet,TNotNull<class USkeletalMesh * > InMesh)
```

[Разбор связанной реализации](symbols-0491.md#sym-490170)

<a id="sym-494029"></a>

## FMetaHumanCharacterSkinMaterials::SetBodyMaterialOnMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 130 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::SetBodyMaterialOnMesh(TNotNull<class UMaterialInterface * > InBodyMaterial,TNotNull<class USkeletalMesh * > InMesh)
```

[Разбор связанной реализации](symbols-0491.md#sym-490172)

<a id="sym-494030"></a>

## FMetaHumanCharacterSkinMaterials::GetHeadMaterialsFromMesh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 135 · prototype

```
UE_API FMetaHumanCharacterFaceMaterialSet FMetaHumanCharacterSkinMaterials::GetHeadMaterialsFromMesh(TNotNull<class USkeletalMesh * > InFaceMesh)
```

[Разбор связанной реализации](symbols-0491.md#sym-490173)

Комментарий исходника

```
Creates a Face Material set from the materials in the given face mesh
```

<a id="sym-494031"></a>

## FMetaHumanCharacterSkinMaterials::ShiftFoundationColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 147 · prototype

```
UE_API FLinearColor FMetaHumanCharacterSkinMaterials::ShiftFoundationColor(const FLinearColor & InColor,int32 InColorIndex,int32 InShowColumns,int32 InShowRows,float InSaturationShift,float InValueShift)
```

[Разбор связанной реализации](symbols-0491.md#sym-490182)

Комментарий исходника

```
Shifts the input color based on the preset index to calculate the final foundation color to apply.
If InColorIndex is INDEX_NONE returns InColor so that no shift happens.
```

<a id="sym-494032"></a>

## FMetaHumanCharacterSkinMaterials::ApplyTextureOverrideParameterToMaterials

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 149 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplyTextureOverrideParameterToMaterials(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,TNotNull<class UMaterialInstanceDynamic * > InBodyMaterial,const FMetaHumanCharacterSkinSettings & InSkinSettings)
```

[Разбор связанной реализации](symbols-0491.md#sym-490183)

<a id="sym-494033"></a>

## FMetaHumanCharacterSkinMaterials::ApplyMaterialOverrides

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 156 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplyMaterialOverrides(FMetaHumanCharacterFaceMaterialSet & InOutFaceMaterialSet,UMaterialInstanceDynamic * & InOutBodyMaterial,const FMetaHumanCharacterSkinSettings & InSkinSettings,EMetaHumanCharacterSkinPreviewMaterial InPreviewMaterialType)
```

[Разбор связанной реализации](symbols-0491.md#sym-490189)

Комментарий исходника

```
Replaces the default preview MIDs with new ones parented to override MICs.
Skin and Body overrides only apply in Editable preview mode.
Eye, teeth, and eyelash overrides apply in all preview modes.
```

<a id="sym-494034"></a>

## FMetaHumanCharacterSkinMaterials::ApplySkinParametersToMaterials

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 165 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::ApplySkinParametersToMaterials(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,TNotNull<class UMaterialInstanceDynamic * > InBodyMID,const FMetaHumanCharacterSkinSettings & InSkinSettings)
```

[Разбор связанной реализации](symbols-0491.md#sym-490175)

Комментарий исходника

```
Apply skin material parameter overrides based on the face texture index for better visuals
```

<a id="sym-494035"></a>

## FMetaHumanCharacterSkinMaterials::ApplyRoughnessMultiplyToMaterials

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 170 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplyRoughnessMultiplyToMaterials(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,TNotNull<class UMaterialInstanceDynamic * > InBodyMaterial,const FMetaHumanCharacterSkinSettings & InSkinSettings)
```

[Разбор связанной реализации](symbols-0491.md#sym-490176)

Комментарий исходника

```
Apply the Roughness UI Multiply to the skin materials
```

<a id="sym-494036"></a>

## FMetaHumanCharacterSkinMaterials::ApplyPalmParametersToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 175 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplyPalmParametersToMaterial(TNotNull<class UMaterialInstanceDynamic * > InBodyMaterial,const FMetaHumanCharacterSkinProperties & InSkinProps)
```

[Разбор связанной реализации](symbols-0491.md#sym-490178)

Комментарий исходника

```
Apply skin palm parameters (Lightness, Tint, and Cavity Darkness) to the body material
```

<a id="sym-494037"></a>

## FMetaHumanCharacterSkinMaterials::ApplyNailParametersToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 180 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplyNailParametersToMaterial(TNotNull<class UMaterialInstanceDynamic * > InBodyMaterial,const FMetaHumanCharacterSkinProperties & InSkinProps,const FString & InNailPrefix)
```

[Разбор связанной реализации](symbols-0491.md#sym-490179)

Комментарий исходника

```
Apply skin nail parameters (TintColor, TintIntensity, Metallic, and Roughness) to the body material
```

<a id="sym-494038"></a>

## FMetaHumanCharacterSkinMaterials::ApplyFingernailParametersToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 185 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplyFingernailParametersToMaterial(TNotNull<class UMaterialInstanceDynamic * > InBodyMaterial,const FMetaHumanCharacterSkinProperties & InSkinProps)
```

[Разбор связанной реализации](symbols-0491.md#sym-490180)

Комментарий исходника

```
Apply skin fingernail parameters (TintColor, TintIntensity, Metallic, and Roughness) to the body material
```

<a id="sym-494039"></a>

## FMetaHumanCharacterSkinMaterials::ApplyToenailParametersToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 190 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplyToenailParametersToMaterial(TNotNull<class UMaterialInstanceDynamic * > InBodyMaterial,const FMetaHumanCharacterSkinProperties & InSkinProps)
```

[Разбор связанной реализации](symbols-0491.md#sym-490181)

Комментарий исходника

```
Apply skin toenail parameters (TintColor, TintIntensity, Metallic, and Roughness) to the body material
```

<a id="sym-494040"></a>

## FMetaHumanCharacterSkinMaterials::ApplySkinAccentParameterToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 195 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplySkinAccentParameterToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,EMetaHumanCharacterAccentRegion InRegion,EMetaHumanCharacterAccentRegionParameter InParameter,float InValue)
```

[Разбор связанной реализации](symbols-0491.md#sym-490192)

Комментарий исходника

```
Update the preview material parameter value of the given accent region.
```

<a id="sym-494041"></a>

## FMetaHumanCharacterSkinMaterials::ApplySkinAccentsToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 204 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplySkinAccentsToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,const FMetaHumanCharacterAccentRegions & InAccentProperties)
```

[Разбор связанной реализации](symbols-0491.md#sym-490194)

Комментарий исходника

```
Updates the accent region parameters in the given face material set
```

<a id="sym-494042"></a>

## FMetaHumanCharacterSkinMaterials::ApplyFrecklesMaskToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 209 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplyFrecklesMaskToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,EMetaHumanCharacterFrecklesMask InMask)
```

[Разбор связанной реализации](symbols-0491.md#sym-490195)

Комментарий исходника

```
Updates the freckles mask in the given face material set
```

<a id="sym-494043"></a>

## FMetaHumanCharacterSkinMaterials::ApplyFrecklesParameterToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 214 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplyFrecklesParameterToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,EMetaHumanCharacterFrecklesParameter InParam,float InValue)
```

[Разбор связанной реализации](symbols-0491.md#sym-490197)

Комментарий исходника

```
Updates one of the freckles material parameters in the given face material set
```

<a id="sym-494044"></a>

## FMetaHumanCharacterSkinMaterials::ApplyFrecklesToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 219 · prototype

```
void FMetaHumanCharacterSkinMaterials::ApplyFrecklesToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,const FMetaHumanCharacterFrecklesProperties & InFrecklesProperties)
```

[Разбор связанной реализации](symbols-0491.md#sym-490199)

Комментарий исходника

```
Updates all freckle parameters in the given face material set
```

<a id="sym-494045"></a>

## FMetaHumanCharacterSkinMaterials::ApplyFoundationMakeupToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 227 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::ApplyFoundationMakeupToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,const FMetaHumanCharacterFoundationMakeupProperties & InFoundationMakeupProperties,bool bInWithVTSupport)
```

[Разбор связанной реализации](symbols-0491.md#sym-490200)

Комментарий исходника

```
@brief Apply makeup settings to the given face material set

@param InFaceMaterialSet the set of face materials to where the foundation properties are going to be applied
@param bInWithVTSupport Whether or not apply textures to virtual texture slots when supported
```

<a id="sym-494046"></a>

## FMetaHumanCharacterSkinMaterials::ApplyEyeMakeupToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 228 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::ApplyEyeMakeupToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,const FMetaHumanCharacterEyeMakeupProperties & InEyeMakeupProperties,bool bInWithVTSupport)
```

[Разбор связанной реализации](symbols-0491.md#sym-490202)

<a id="sym-494047"></a>

## FMetaHumanCharacterSkinMaterials::ApplyBlushMakeupToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 229 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::ApplyBlushMakeupToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,const FMetaHumanCharacterBlushMakeupProperties & InBlushMakeupProperties,bool bInWithVTSupport)
```

[Разбор связанной реализации](symbols-0491.md#sym-490204)

<a id="sym-494048"></a>

## FMetaHumanCharacterSkinMaterials::ApplyLipsMakeupToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 230 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::ApplyLipsMakeupToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,const FMetaHumanCharacterLipsMakeupProperties & InLipsMakeupProperties,bool bInWithVTSupport)
```

[Разбор связанной реализации](symbols-0491.md#sym-490206)

<a id="sym-494049"></a>

## FMetaHumanCharacterSkinMaterials::ApplySynthesizedTexturesToFaceMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 235 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::ApplySynthesizedTexturesToFaceMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,const TMap<EFaceTextureType,TObjectPtr<UTexture2D>> & InSynthesizedFaceTextures)
```

[Разбор связанной реализации](symbols-0491.md#sym-490208)

Комментарий исходника

```
Helper to apply update the MH face material so that it references the (transient) synthesized textures
```

<a id="sym-494050"></a>

## FMetaHumanCharacterSkinMaterials::ApplyEyeSettingsToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 240 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::ApplyEyeSettingsToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,const FMetaHumanCharacterEyesSettings & InEyeSettings)
```

[Разбор связанной реализации](symbols-0491.md#sym-490210)

Комментарий исходника

```
Helper to apply all eye material settings to the given face material set
```

<a id="sym-494051"></a>

## FMetaHumanCharacterSkinMaterials::GetScleraTintBasedOnSkinTone

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 245 · prototype

```
FLinearColor FMetaHumanCharacterSkinMaterials::GetScleraTintBasedOnSkinTone(const FMetaHumanCharacterSkinSettings & InSkinSettings)
```

[Разбор связанной реализации](symbols-0491.md#sym-490215)

Комментарий исходника

```
Compute the Sclera tint based on the current Skin Tone
```

<a id="sym-494052"></a>

## FMetaHumanCharacterSkinMaterials::GetDefaultEyeSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 250 · prototype

```
void FMetaHumanCharacterSkinMaterials::GetDefaultEyeSettings(FMetaHumanCharacterEyesSettings & OutEyeSettings)
```

[Разбор связанной реализации](symbols-0491.md#sym-490216)

Комментарий исходника

```
Read the eye settings from the default eye material
```

<a id="sym-494053"></a>

## FMetaHumanCharacterSkinMaterials::ApplyEyelashesPropertiesToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 255 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::ApplyEyelashesPropertiesToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,const FMetaHumanCharacterEyelashesProperties & InEyelashesProperties,const bool bAlwaysUseCards)
```

[Разбор связанной реализации](symbols-0491.md#sym-490218)

Комментарий исходника

```
Applies eyelashes material properties to given face material set
```

<a id="sym-494054"></a>

## FMetaHumanCharacterSkinMaterials::ToggleEyelashesMaterialOpacity

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 260 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::ToggleEyelashesMaterialOpacity(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,bool bEyelashesGroomEnabled,bool bAlwaysUseHairCards)
```

[Разбор связанной реализации](symbols-0491.md#sym-490220)

Комментарий исходника

```
Toggles opacity for eyelashes material set for lower LODs which can have both strands and cards.
```

<a id="sym-494055"></a>

## FMetaHumanCharacterSkinMaterials::ApplyTeethPropertiesToMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 265 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::ApplyTeethPropertiesToMaterial(const FMetaHumanCharacterFaceMaterialSet & InFaceMaterialSet,const FMetaHumanCharacterTeethProperties & InTeethProperties)
```

[Разбор связанной реализации](symbols-0491.md#sym-490221)

Комментарий исходника

```
Applies teeth material properties to given face material set
```

<a id="sym-494056"></a>

## FMetaHumanCharacterSkinMaterials::GetHeadPreviewMaterialInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 272 · prototype

```
UE_API FMetaHumanCharacterFaceMaterialSet FMetaHumanCharacterSkinMaterials::GetHeadPreviewMaterialInstance(EMetaHumanCharacterSkinPreviewMaterial InPreviewMaterialType,bool bInWithVTSupport)
```

[Разбор связанной реализации](symbols-0491.md#sym-490223)

Комментарий исходника

```
@brief Returns a new material instance for the head for a given preview material type

@param bInWithVTSupport Returns the materials that have support for virtual textures
```

<a id="sym-494057"></a>

## FMetaHumanCharacterSkinMaterials::GetBodyPreviewMaterialInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 279 · prototype

```
UE_API class UMaterialInstanceDynamic * FMetaHumanCharacterSkinMaterials::GetBodyPreviewMaterialInstance(EMetaHumanCharacterSkinPreviewMaterial InPreviewMaterialType,bool bInWithVTSupport)
```

[Разбор связанной реализации](symbols-0491.md#sym-490225)

Комментарий исходника

```
Returns a new material instance for the body for a given preview material type

@param bInWithVTSupport Returns the materials that have support for virtual texures
```

<a id="sym-494058"></a>

## FMetaHumanCharacterSkinMaterials::SetMaterialInstanceParent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 284 · prototype

```
UE_API void FMetaHumanCharacterSkinMaterials::SetMaterialInstanceParent(TNotNull<class UMaterialInstanceConstant * > InMaterial,TNotNull<class UMaterialInterface * > InNewParent)
```

[Разбор связанной реализации](symbols-0491.md#sym-490226)

Комментарий исходника

```
Set the parent of InMaterial to InNewParent preserving overrides and static switches
```

<a id="sym-494059"></a>

## FMetaHumanCharacterSkinMaterials::GetEyelashesMask

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Subsystem/MetaHumanCharacterSkinMaterials.h, строка 289 · prototype

```
class:UTexture2D * FMetaHumanCharacterSkinMaterials::GetEyelashesMask(const FMetaHumanCharacterEyelashesProperties & InEyelashesProperties)
```

[Разбор связанной реализации](symbols-0491.md#sym-490222)

Комментарий исходника

```
Returns the active mask texture used for the eyelashes mesh given the input eyelashes properties
```

<a id="sym-494060"></a>

## UMetaHumanCharacterExternalImportTool::CanApply

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Tools/MetaHumanCharacterExternalImportTool.h, строка 30 · prototype

```
bool UMetaHumanCharacterExternalImportTool::CanApply() const
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494061"></a>

## UMetaHumanCharacterExternalImportTool::Apply

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Tools/MetaHumanCharacterExternalImportTool.h, строка 34 · prototype

```
void UMetaHumanCharacterExternalImportTool::Apply()
```

Явное объявление · строки 34–34

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494062"></a>

## UMetaHumanCharacterExternalImportTool::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Tools/MetaHumanCharacterExternalImportTool.h, строка 38 · prototype

```
FText UMetaHumanCharacterExternalImportTool::GetWarningText() const
```

[Разбор связанной реализации](symbols-0492.md#sym-491776)

Комментарий исходника

```
Warning text shown above the content area. Return empty to hide. Defaults to empty.
```

<a id="sym-494063"></a>

## UMetaHumanCharacterExternalImportTool::GetTargetMetaHumanCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Tools/MetaHumanCharacterExternalImportTool.h, строка 42 · prototype

```
UMetaHumanCharacter * UMetaHumanCharacterExternalImportTool::GetTargetMetaHumanCharacter() const
```

[Разбор связанной реализации](symbols-0492.md#sym-491777)

Комментарий исходника

```
Returns the MetaHuman Character asset that is currently being edited.
```

<a id="sym-494064"></a>

## IMetaHumanImportToolFeature::GetModularFeatureName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Tools/MetaHumanImportToolFeature.h, строка 32 · function

```
FName IMetaHumanImportToolFeature::GetModularFeatureName()
```

AST · строки 32–36

```
34 Объявляет — static FName ModularFeatureName = FName(TEXT("MetaHumanImportTool"));
35 Возвращает ModularFeatureName
```

<a id="sym-494065"></a>

## IMetaHumanImportToolFeature::GetCommand

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Tools/MetaHumanImportToolFeature.h, строка 39 · prototype

```
TSharedPtr<FUICommandInfo> IMetaHumanImportToolFeature::GetCommand() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-494066"></a>

## IMetaHumanImportToolFeature::CreateBuilder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Tools/MetaHumanImportToolFeature.h, строка 45 · prototype

```
UInteractiveToolBuilder * IMetaHumanImportToolFeature::CreateBuilder(UObject * Outer) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-494067"></a>

## IMetaHumanImportToolFeature::CreateContent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Tools/MetaHumanImportToolFeature.h, строка 51 · prototype

```
TSharedRef<SWidget> IMetaHumanImportToolFeature::CreateContent(UMetaHumanCharacterExternalImportTool * Tool) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-494068"></a>

## IMetaHumanImportToolFeature::GetToolClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Tools/MetaHumanImportToolFeature.h, строка 58 · prototype

```
TSubclassOf<UMetaHumanCharacterExternalImportTool> IMetaHumanImportToolFeature::GetToolClass() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-494069"></a>

## IMetaHumanImportToolFeature::GetIcon

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Tools/MetaHumanImportToolFeature.h, строка 64 · function

```
FSlateIcon IMetaHumanImportToolFeature::GetIcon() const
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает FSlateIcon()
```

<a id="sym-494070"></a>

## UMetaHumanCharacterValidationContext::ValidateWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Verification/MetaHumanCharacterValidation.h, строка 27 · prototype

```
bool UMetaHumanCharacterValidationContext::ValidateWardrobeItem(const class UMetaHumanWardrobeItem * InWardrobeItem)
```

[Разбор связанной реализации](symbols-0494.md#sym-493575)

Комментарий исходника

```
~Begin IMetaHumanValidationContext interface
```

<a id="sym-494071"></a>

## UMetaHumanCharacterValidationContext::BeginReport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Verification/MetaHumanCharacterValidation.h, строка 44 · prototype

```
UMetaHumanCharacterValidationContext * UMetaHumanCharacterValidationContext::BeginReport(const FBeginReportParams & InReportParams)
```

[Разбор связанной реализации](symbols-0494.md#sym-493576)

Комментарий исходника

```
@brief Begin a new report by constructing a validation context that can be used to validate items

@param InReportParams parameters to configure the report
```

<a id="sym-494072"></a>

## UMetaHumanCharacterValidationContext::AddMessage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Verification/MetaHumanCharacterValidation.h, строка 52 · prototype

```
TSharedRef<FTokenizedMessage> UMetaHumanCharacterValidationContext::AddMessage(EMessageSeverity::Type InSeverity)
```

[Разбор связанной реализации](symbols-0494.md#sym-493577)

Комментарий исходника

```
@brief Adds a new message to the report of the given severity

@param InSeverity the severity of the message to be added
@return Reference to the newly added message so more tokens can be added to it
```

<a id="sym-494073"></a>

## UMetaHumanCharacterValidationContext::GetMessages

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Verification/MetaHumanCharacterValidation.h, строка 57 · prototype

```
const TArray<TSharedRef<FTokenizedMessage>> & UMetaHumanCharacterValidationContext::GetMessages() const
```

[Разбор связанной реализации](symbols-0494.md#sym-493578)

Комментарий исходника

```
@brief Return all the messages currently stored in the context
```

<a id="sym-494074"></a>

## UMetaHumanCharacterValidationContext::CancelReport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Verification/MetaHumanCharacterValidation.h, строка 62 · prototype

```
void UMetaHumanCharacterValidationContext::CancelReport()
```

[Разбор связанной реализации](symbols-0494.md#sym-493579)

Комментарий исходника

```
@brief Cancel the current report meaning that when EndReport is called no messages are going to be displayed in the Message Log
```

<a id="sym-494075"></a>

## UMetaHumanCharacterValidationContext::EndReport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Verification/MetaHumanCharacterValidation.h, строка 67 · prototype

```
void UMetaHumanCharacterValidationContext::EndReport()
```

[Разбор связанной реализации](symbols-0494.md#sym-493580)

Комментарий исходника

```
@brief Ends the current report and displays the Message Log if there are errors or warnings collected in the report
```

<a id="sym-494076"></a>

## UMetaHumanCharacterValidationContext::FScopedReport::FScopedReport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Verification/MetaHumanCharacterValidation.h, строка 76 · function

```
UMetaHumanCharacterValidationContext::FScopedReport::FScopedReport(const UMetaHumanCharacterValidationContext::FBeginReportParams & InParams)
```

AST · строки 76–79

```
77 Инициализирует — : Context{ UMetaHumanCharacterValidationContext::BeginReport(InParams) }
78 Пустое тело функции.
```

<a id="sym-494077"></a>

## UMetaHumanCharacterValidationContext::FScopedReport::~FScopedReport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Verification/MetaHumanCharacterValidation.h, строка 81 · function

```
UMetaHumanCharacterValidationContext::FScopedReport::~FScopedReport()
```

AST · строки 81–88

```
83 Если (Context.IsValid())
85   Вызывает Context->EndReport()
86   Вызывает Context->MarkAsGarbage()
```

<a id="sym-494078"></a>

## UMetaHumanCharacterValidationContext::FScopedReport::Cancel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Public/Verification/MetaHumanCharacterValidation.h, строка 90 · function

```
void UMetaHumanCharacterValidationContext::FScopedReport::Cancel() const
```

AST · строки 90–96

```
92 Если (Context.IsValid())
94   Вызывает Context->CancelReport()
```

<a id="sym-494079"></a>

## ReadDNAFromFile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 32 · prototype

```
TSharedPtr<IDNAReader> ReadDNAFromFile(const FString & Path,const FDNAConfig & DNAConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-494080"></a>

## UE::MetaHuman::Private::GetMigrationDatabase

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 36 · function

```
TNotNull<const UMetaHumanMigrationDatabase * > UE::MetaHuman::Private::GetMigrationDatabase()
```

AST с фрагментами · строки 36–44

```
38 Объявляет — FSoftObjectPath MigrationDatabaseAssetPath(TEXT("/" UE_PLUGIN_NAME "/Optional/Migration/MigrationDatabase.MigrationDatabase"));
39 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
40 Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(MigrationDatabaseAssetPath, true);
41 Вызывает check(AssetData.IsValid())
43 Возвращает Cast<UMetaHumanMigrationDatabase>(AssetData.GetAsset())
```

<a id="sym-494081"></a>

## UE::MetaHuman::Private::SetPropertyBagValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 47 · function

```
void UE::MetaHuman::Private::SetPropertyBagValue(FInstancedPropertyBag & InOutPropertyBag,const FName & InPropertyName,T InValue)
```

AST · строки 47–50

```
49 Операция — static_assert(sizeof(T) == 0, "Unsupported type");
```

<a id="sym-494082"></a>

## UE::MetaHuman::Private::SetPropertyBagValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 53 · function

```
void UE::MetaHuman::Private::SetPropertyBagValue(FInstancedPropertyBag & InOutPropertyBag,const FName & InPropertyName,bool bInValue)
```

AST · строки 53–57

```
55 Вызывает InOutPropertyBag.AddProperty(InPropertyName, EPropertyBagPropertyType::Bool)
56 Вызывает InOutPropertyBag.SetValueBool(InPropertyName, bInValue)
```

<a id="sym-494083"></a>

## UE::MetaHuman::Private::SetPropertyBagValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 60 · function

```
void UE::MetaHuman::Private::SetPropertyBagValue(FInstancedPropertyBag & InOutPropertyBag,const FName & InPropertyName,float InValue)
```

AST · строки 60–64

```
62 Вызывает InOutPropertyBag.AddProperty(InPropertyName, EPropertyBagPropertyType::Float)
63 Вызывает InOutPropertyBag.SetValueFloat(InPropertyName, InValue)
```

<a id="sym-494084"></a>

## UE::MetaHuman::Private::SetPropertyBagValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 67 · function

```
void UE::MetaHuman::Private::SetPropertyBagValue(FInstancedPropertyBag & InOutPropertyBag,const FName & InPropertyName,UObject * InValue)
```

AST · строки 67–71

```
69 Вызывает InOutPropertyBag.AddProperty(InPropertyName, EPropertyBagPropertyType::Object)
70 Вызывает InOutPropertyBag.SetValueObject(InPropertyName, InValue)
```

<a id="sym-494085"></a>

## UE::MetaHuman::Private::SetPropertyBagValueStruct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 74 · function

```
void UE::MetaHuman::Private::SetPropertyBagValueStruct(FInstancedPropertyBag & InOutPropertyBag,const FName & InPropertyName,FConstStructView InValue)
```

AST · строки 74–79

```
76 Объявляет — FPropertyBagPropertyDesc PropertyDesc(InPropertyName, EPropertyBagPropertyType::Struct, TBaseStructure<T>::Get());
77 Вызывает InOutPropertyBag.AddProperties({ PropertyDesc })
78 Вызывает InOutPropertyBag.SetValueStruct(InPropertyName, InValue)
```

<a id="sym-494086"></a>

## UE::MetaHuman::Private::TryGetGroomMigrationInfo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 81 · function

```
bool UE::MetaHuman::Private::TryGetGroomMigrationInfo(const FMetaHumanMigrationInfo & MigrationInfo,EMetaHumanMigrationDataAssetType InType,FMetaHumanGroomMigrationInfo & OutInfo)
```

AST · строки 81–106

```
83 Выбор ветви — switch (InType)
85   Ветка EMetaHumanMigrationDataAssetType::Hair
86     Записывает в OutInfo значение MigrationInfo.Grooms.Hair
87     Возвращает true
88   Ветка EMetaHumanMigrationDataAssetType::Eyebrows
89     Записывает в OutInfo значение MigrationInfo.Grooms.Eyebrows
90     Возвращает true
91   Ветка EMetaHumanMigrationDataAssetType::Eyelashes
92     Записывает в OutInfo значение MigrationInfo.Grooms.Eyelashes
93     Возвращает true
94   Ветка EMetaHumanMigrationDataAssetType::Beard
95     Записывает в OutInfo значение MigrationInfo.Grooms.Beard
96     Возвращает true
97   Ветка EMetaHumanMigrationDataAssetType::Mustache
98     Записывает в OutInfo значение MigrationInfo.Grooms.Mustache
99     Возвращает true
100   Ветка EMetaHumanMigrationDataAssetType::Peachfuzz
101     Записывает в OutInfo значение MigrationInfo.Grooms.Peachfuzz
102     Возвращает true
103   Ветка default
104     Возвращает false
105 Операция — ;
```

<a id="sym-494087"></a>

## FMetaHumanCharacterMigrationEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 110 · function

```
void FMetaHumanCharacterMigrationEditorModule::StartupModule()
```

AST · строки 110–116

```
112 Объявляет — using namespace UE::MetaHuman;
114 Вызывает FMetaHumanImport::Get()->OnImportStartedDelegate.BindRaw(this, &FMetaHumanCharacterMigrationEditorModule::OnMetaHumanImportStarted)
115 Вызывает FMetaHumanImport::Get()->OnShouldImportAssetOrFileDelegate.BindRaw(this, &FMetaHumanCharacterMigrationEditorModule::OnShouldImportMetaHumanAssetOrFile)
```

<a id="sym-494088"></a>

## FMetaHumanCharacterMigrationEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 118 · function

```
void FMetaHumanCharacterMigrationEditorModule::ShutdownModule()
```

AST · строки 118–125

```
120 Объявляет — using namespace UE::MetaHuman;
122 Вызывает FMetaHumanImport::Get()->OnImportStartedDelegate.Unbind()
123 Вызывает FMetaHumanImport::Get()->OnShouldImportAssetOrFileDelegate.Unbind()
124 Вызывает FMetaHumanImport::Get()->OnImportEndedDelegate.Unbind()
```

<a id="sym-494089"></a>

## FMetaHumanCharacterMigrationEditorModule::ShouldMigrate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 127 · function

```
bool FMetaHumanCharacterMigrationEditorModule::ShouldMigrate() const
```

AST · строки 127–131

```
129 Возвращает MigrateActionInternal == EMetaHumanCharacterMigrationAction::Migrate || MigrateActionInternal == EMetaHumanCharacterMigrationAction::ImportAndMigrate
```

<a id="sym-494090"></a>

## FMetaHumanCharacterMigrationEditorModule::ShouldImport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 133 · function

```
bool FMetaHumanCharacterMigrationEditorModule::ShouldImport() const
```

AST · строки 133–137

```
135 Возвращает MigrateActionInternal == EMetaHumanCharacterMigrationAction::Import || MigrateActionInternal == EMetaHumanCharacterMigrationAction::ImportAndMigrate
```

<a id="sym-494091"></a>

## FMetaHumanCharacterMigrationEditorModule::OnMetaHumanImportStarted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 139 · function

```
bool FMetaHumanCharacterMigrationEditorModule::OnMetaHumanImportStarted(const UE::MetaHuman::FSourceMetaHuman & InSourceMetaHuman)
```

AST · строки 139–212

```
141 Записывает в bHasWarnings значение false
142 Записывает в bHasErrors значение false
145 Объявляет — const FString MigrationInfoJsonFilePath = InSourceMetaHuman.GetSourceAssetsPath() / TEXT("MigrationInfo.json");
146 Если (!FPaths::FileExists(MigrationInfoJsonFilePath))
148   Записывает в MigrateActionInternal значение EMetaHumanCharacterMigrationAction::Import
149   Возвращает true
152 Объявляет — const UMetaHumanCharacterEditorSettings* Settings = GetDefault<UMetaHumanCharacterEditorSettings>();
154 Если (Settings->MigrationAction == EMetaHumanCharacterMigrationAction::Prompt)
156   Объявляет — TSharedRef<SCustomDialog> MigrateActionDialog = SNew(SCustomDialog) .Title(LOCTEXT("MigrationDialogTitle", "Migration Action")) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("MigrationDialogMessage", "Which action to perform for MetaHuman '{0}'"), { FText::FromString(InSourceMetaHuman.GetName()) })) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("MigrationMessageProjectSettings", "The default action can be set in the Project Settings")) ] ] .Buttons( { SCustomDialog::FButton(LOCTEXT("MigrationActionImport", "Import")), SCustomDialog::FButton(LOCTEXT("MigrationActionMigrate", "Migrate")), SCustomDialog::FButton(LOCTEXT("MigrationActionImportAndMigrate", "Import and Migrate")), } );
181   Объявляет — const int32 ActionChoice = MigrateActionDialog->ShowModal();
182   Выбор ветви — switch (ActionChoice)
184     Ветка 0
185       Записывает в MigrateActionInternal значение EMetaHumanCharacterMigrationAction::Import
186       Выходит из ближайшего цикла или switch — break;
188     Ветка 1
189       Записывает в MigrateActionInternal значение EMetaHumanCharacterMigrationAction::Migrate
190       Выходит из ближайшего цикла или switch — break;
192     Ветка 2
193       Записывает в MigrateActionInternal значение EMetaHumanCharacterMigrationAction::ImportAndMigrate
194       Выходит из ближайшего цикла или switch — break;
196     Ветка -1
197     Ветка default
198       Возвращает false
201 Иначе
203   Записывает в MigrateActionInternal значение Settings->MigrationAction
206 Если (ShouldMigrate())
208   Вызывает MigrateMetaHuman(InSourceMetaHuman)
211 Возвращает ShouldImport()
```

<a id="sym-494092"></a>

## FMetaHumanCharacterMigrationEditorModule::OnShouldImportMetaHumanAssetOrFile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 214 · function

```
bool FMetaHumanCharacterMigrationEditorModule::OnShouldImportMetaHumanAssetOrFile(const UE::MetaHuman::FSourceMetaHuman & InSourceMetaHuman,const FString & InDestPath,bool bInIsFile)
```

AST · строки 214–228

```
216 Если (bInIsFile)
218   Если (FPaths::GetCleanFilename(InDestPath) == TEXT("MigrationInfo.json"))
221     Возвращает false
227 Возвращает ShouldImport()
```

<a id="sym-494093"></a>

## FMetaHumanCharacterMigrationEditorModule::MigrateMetaHuman

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 230 · function

```
void FMetaHumanCharacterMigrationEditorModule::MigrateMetaHuman(const UE::MetaHuman::FSourceMetaHuman & InSourceMetaHuman)
```

AST с фрагментами · строки 230–383

```
232 Объявляет — FMessageLog MessageLog{ UE::MetaHuman::MessageLogName };
233 Записывает в MessageLogPtr значение &MessageLog
235 Вызывает MessageLog.Info(FText::Format(LOCTEXT("MigrationStarted", "Started Migrating '{0}'"), FText::FromString(InSourceMetaHuman.GetName())))
237 Объявляет — FString CreatedPackageName;
239 Операция — ON_SCOPE_EXIT { if (bHasErrors) { MessageLog.Error(FText::Format(LOCTEXT("MigrationError", "Error migrating '{0}'"), FText::FromString(InSourceMetaHuman.GetName()))); } else if (bHasWarnings) { MessageLog.Warning(LOCTEXT("MigrationWarnings", "MetaHuman migration completed with warnings:")) ->AddToken(FAssetNameToken::Create(CreatedPackageName)); } else { MessageLog.Info(LOCTEXT("MigrationSuccesfull", "MetaHuman successfully migrated:")) ->AddToken(FAssetNameToken::Create(CreatedPackageName)); } const bool bOpenIfEmpty = true; MessageLog.Open(EMessageSeverity::Info, bOpenIfEmpty)
259 Записывает в MessageLogPtr значение nullptr
```

<a id="sym-494094"></a>

## FMetaHumanCharacterMigrationEditorModule::SetSkin

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 385 · function

```
void FMetaHumanCharacterMigrationEditorModule::SetSkin(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanMigrationInfo & InMigrationInfo)
```

AST · строки 385–494

```
387 Объявляет — const TMap<FName, EMetaHumanCharacterFrecklesMask> FrecklesMasks = { { TEXT("None"), EMetaHumanCharacterFrecklesMask::None }, { TEXT("Freckles1"), EMetaHumanCharacterFrecklesMask::Type1 }, { TEXT("Freckles2"), EMetaHumanCharacterFrecklesMask::Type2 }, { TEXT("Freckles3"), EMetaHumanCharacterFrecklesMask::Type3 }, };
395 Объявляет — auto GetFrecklesMask = [this, &FrecklesMasks](FName Option) { if (const EMetaHumanCharacterFrecklesMask* FoundMask = FrecklesMasks.Find(Option)) { return *FoundMask; } else { LogWarning(FText::Format(LOCTEXT("InvalidFrecklesOption", "Invalid freckles option '{0}'"), FText::FromName(Option))); } return EMetaHumanCharacterFrecklesMask::None; };
409 Объявляет — auto GetAccentRegionProperties = [](const FMetaHumanAccentRegionMigrationInfo& AccentRegion) { // MHC uses values in the range -1.0 to 1.0 for accent values // so map the values to the 0 to 1 range constexpr auto MapAccentValue = [](float Value) constexpr { return (Value + 1.0f) / 2.0f; }; return FMetaHumanCharacterAccentRegionProperties { .Redness = MapAccentValue(AccentRegion.Redness), .Saturation = MapAccentValue(AccentRegion.Saturation), .Lightness = MapAccentValue(AccentRegion.Lightness), }; };
426 Объявляет — UMetaHumanCharacterEditorSubsystem* Subsystem = UMetaHumanCharacterEditorSubsystem::Get();
427 Вызывает check(Subsystem)
432 Объявляет — FVector3f SkinToneSRGB { InMigrationInfo.TextureSynthesis.SkinTone.R, InMigrationInfo.TextureSynthesis.SkinTone.G, InMigrationInfo.TextureSynthesis.SkinTone.B, };
438 Вызывает UE::Geometry::LinearColors::LinearToSRGB(SkinToneSRGB)
442 Объявляет — constexpr TStaticArray<int32, 56> HighFrequencyTextureMapping = { 36, 17, 50, 40, 37, 27, 46, 1, 47, 35, 34, 18, 8, 13, 45, 24, 32, 33, 39, 28, 29, 30, 38, 6, 16, 3, 19, 2, 42, 4, 10, 7, 56, 31, 44, 26, 14, 9, 41, 23, 25, 11, 21, 5, 20, 22, 55, 54, 48, 52, 12, 51, 15, 49, 43, 53 };
449 Объявляет — int32 MappedSkinTextureValue = Subsystem->GetMaxHighFrequencyIndex() / 2;
451 Если (Subsystem->GetMaxHighFrequencyIndex() > HighFrequencyTextureMapping.Num())
454   Объявляет — const int32 HighFrequencyTextureMapIndex = InMigrationInfo.TextureSynthesis.HighFrequency * (HighFrequencyTextureMapping.Num() - 1) + 0.5f;
457   Объявляет — const int32 MappedHighFrequencyIndex = HighFrequencyTextureMapping[HighFrequencyTextureMapIndex] - 1;
460   Записывает в MappedSkinTextureValue значение MappedHighFrequencyIndex
464 Объявляет — const FVector2f EstimatedSkinToneUI = Subsystem->EstimateSkinTone(SkinToneSRGB, MappedSkinTextureValue);
466 Объявляет — FMetaHumanCharacterSkinSettings SkinSettings;
467 Записывает в SkinSettings.Skin значение { .U = EstimatedSkinToneUI.X, .V = EstimatedSkinToneUI.Y, .FaceTextureIndex = MappedSkinTextureValue, }
473 Записывает в SkinSettings.Freckles значение { .Density = InMigrationInfo.Face.Freckles.Density, .Strength = InMigrationInfo.Face.Freckles.Strength, .Saturation = InMigrationInfo.Face.Freckles.Saturation, .ToneShift = InMigrationInfo.Face.Freckles.ToneShift, .Mask = GetFrecklesMask(InMigrationInfo.Face.Freckles.Option) }
481 Записывает в SkinSettings.Accents значение { .Scalp = GetAccentRegionProperties(InMigrationInfo.Face.Accents.Scalp), .Forehead = GetAccentRegionProperties(InMigrationInfo.Face.Accents.Forehead), .Nose = GetAccentRegionProperties(InMigrationInfo.Face.Accents.Nose), .UnderEye = GetAccentRegionProperties(InMigrationInfo.Face.Accents.UnderEye), .Cheeks = GetAccentRegionProperties(InMigrationInfo.Face.Accents.Cheeks), .Lips = GetAccentRegionProperties(InMigrationInfo.Face.Accents.Lips), .Chin = GetAccentRegionProperties(InMigrationInfo.Face.Accents.Chin), .Ears = GetAccentRegionProperties(InMigrationInfo.Face.Accents.Ears), }
493 Вызывает Subsystem->CommitSkinSettings(InCharacter, SkinSettings)
```

<a id="sym-494095"></a>

## FMetaHumanCharacterMigrationEditorModule::SetSkin::__anon5f54b4ad0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 396 · function

```
FMetaHumanCharacterMigrationEditorModule::SetSkin::__anon5f54b4ad0102(FName Option)
```

Лямбда AST · строки 396–407

```
395 Захват лямбды — [this, &FrecklesMasks]
397 Если (const EMetaHumanCharacterFrecklesMask* FoundMask = FrecklesMasks.Find(Option))
399   Возвращает *FoundMask
401 Иначе
403   Вызывает LogWarning(FText::Format(LOCTEXT("InvalidFrecklesOption", "Invalid freckles option '{0}'"), FText::FromName(Option)))
406 Возвращает EMetaHumanCharacterFrecklesMask::None
```

<a id="sym-494096"></a>

## FMetaHumanCharacterMigrationEditorModule::SetSkin::__anon5f54b4ad0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 410 · function

```
FMetaHumanCharacterMigrationEditorModule::SetSkin::__anon5f54b4ad0202(const FMetaHumanAccentRegionMigrationInfo& AccentRegion)
```

Лямбда AST · строки 410–424

```
409 Захват лямбды — []
413 Объявляет — constexpr auto MapAccentValue = [](float Value) constexpr { return (Value + 1.0f) / 2.0f; };
418 Возвращает FMetaHumanCharacterAccentRegionProperties { .Redness = MapAccentValue(AccentRegion.Redness), .Saturation = MapAccentValue(AccentRegion.Saturation), .Lightness = MapAccentValue(AccentRegion.Lightness), }
```

<a id="sym-494097"></a>

## FMetaHumanCharacterMigrationEditorModule::SetSkin::__anon5f54b4ad0202::__anon5f54b4ad0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 414 · function

```
FMetaHumanCharacterMigrationEditorModule::SetSkin::__anon5f54b4ad0202::__anon5f54b4ad0302(float Value)
```

Лямбда AST · строки 414–416

```
413 Захват лямбды — []
415 Возвращает (Value + 1.0f) / 2.0f
```

<a id="sym-494098"></a>

## FMetaHumanCharacterMigrationEditorModule::SetMakeup

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 496 · function

```
void FMetaHumanCharacterMigrationEditorModule::SetMakeup(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanMigrationInfo & InMigrationInfo)
```

AST · строки 496–599

```
498 Объявляет — auto GetEyeMakeupMask = [this, &InMigrationInfo](FName Option) { EMetaHumanCharacterEyeMakeupType EyeMakeupType = EMetaHumanCharacterEyeMakeupType::None; UEnum* EyeMaskEnum = StaticEnum<EMetaHumanCharacterEyeMakeupType>(); const int32 EyeMaskIndex = EyeMaskEnum->GetIndexByName(Option); if (EyeMaskIndex != INDEX_NONE) { EyeMakeupType = static_cast<EMetaHumanCharacterEyeMakeupType>(EyeMaskEnum->GetValueByIndex(EyeMaskIndex)); } else { LogWarning(FText::Format(LOCTEXT("InvalidEyeOption", "Invalid eye makeup option '{0}'"), FText::FromName(Option))); } return EyeMakeupType; };
517 Объявляет — auto GetBlusherMakeupMask = [this, &InMigrationInfo](FName Option) { EMetaHumanCharacterBlushMakeupType BlusherMakeupType = EMetaHumanCharacterBlushMakeupType::None; const TMap<FName, EMetaHumanCharacterBlushMakeupType> BlusherMasks = { { TEXT("None"), EMetaHumanCharacterBlushMakeupType::None }, { TEXT("Blusher_001"), EMetaHumanCharacterBlushMakeupType::Angled }, { TEXT("Blusher_002"), EMetaHumanCharacterBlushMakeupType::Apple }, { TEXT("Blusher_003"), EMetaHumanCharacterBlushMakeupType::LowSweep }, { TEXT("Blusher_004"), EMetaHumanCharacterBlushMakeupType::HighCurve }, }; if (const EMetaHumanCharacterBlushMakeupType* FoundBlusherMask = BlusherMasks.Find(Option)) { BlusherMakeupType = *FoundBlusherMask; } else { LogWarning(FText::Format(LOCTEXT("InvalidBlusherMaskOption", "Invalid blusher option '{0}'"), FText::FromName(Option))); } return BlusherMakeupType; };
542 Объявляет — auto GetLipstickMakeupMask = [this, &InMigrationInfo](FName Option) { EMetaHumanCharacterLipsMakeupType LipstickMask = EMetaHumanCharacterLipsMakeupType::None; UEnum* LipstickMaskEnum = StaticEnum<EMetaHumanCharacterLipsMakeupType>(); const int32 LipstickMaskIndex = LipstickMaskEnum->GetIndexByName(Option); if (LipstickMaskIndex != INDEX_NONE) { LipstickMask = static_cast<EMetaHumanCharacterLipsMakeupType>(LipstickMaskEnum->GetValueByIndex(LipstickMaskIndex)); } else { LogWarning(FText::Format(LOCTEXT("InvalidLipstickOption", "Invalid lipstick makeup option '{0}'"), FText::FromName(Option))); } return LipstickMask; };
561 Объявляет — const FMetaHumanMakeupMigrationInfo& Makeup = InMigrationInfo.Face.Makeup;
563 Объявляет — const FMetaHumanCharacterMakeupSettings MakeupSettings = { .Foundation = { .bApplyFoundation = Makeup.Foundation.bApplyFoundation, .Color = Makeup.Foundation.Color, .Intensity = Makeup.Foundation.Intensity, .Roughness = Makeup.Foundation.Roughness, .Concealer = Makeup.Foundation.Concealer, }, .Eyes = { .Type = GetEyeMakeupMask(Makeup.Eyes.Option), .PrimaryColor = Makeup.Eyes.PrimaryColor, .SecondaryColor = Makeup.Eyes.SecondaryColor, .Roughness = Makeup.Eyes.Roughness, .Opacity = 1.0f - Makeup.Eyes.Transparency, .Metalness = Makeup.Eyes.Metalness, }, .Blush = { .Type = GetBlusherMakeupMask(Makeup.Blusher.Option), .Color = Makeup.Blusher.Color, .Intensity = Makeup.Blusher.Intensity, .Roughness = Makeup.Blusher.Roughness, }, .Lips = { .Type = GetLipstickMakeupMask(Makeup.Lips.Option), .Color = Makeup.Lips.Color, .Roughness = Makeup.Lips.Roughness, .Opacity = 1.0f - Makeup.Lips.Transparency, } };
598 Вызывает UMetaHumanCharacterEditorSubsystem::Get()->CommitMakeupSettings(InCharacter, MakeupSettings)
```

<a id="sym-494099"></a>

## FMetaHumanCharacterMigrationEditorModule::SetMakeup::__anon5f54b4ad0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 499 · function

```
FMetaHumanCharacterMigrationEditorModule::SetMakeup::__anon5f54b4ad0402(FName Option)
```

Лямбда AST · строки 499–515

```
498 Захват лямбды — [this, &InMigrationInfo]
500 Объявляет — EMetaHumanCharacterEyeMakeupType EyeMakeupType = EMetaHumanCharacterEyeMakeupType::None;
502 Объявляет — UEnum* EyeMaskEnum = StaticEnum<EMetaHumanCharacterEyeMakeupType>();
503 Объявляет — const int32 EyeMaskIndex = EyeMaskEnum->GetIndexByName(Option);
505 Если (EyeMaskIndex != INDEX_NONE)
507   Записывает в EyeMakeupType значение static_cast<EMetaHumanCharacterEyeMakeupType>(EyeMaskEnum->GetValueByIndex(EyeMaskIndex))
509 Иначе
511   Вызывает LogWarning(FText::Format(LOCTEXT("InvalidEyeOption", "Invalid eye makeup option '{0}'"), FText::FromName(Option)))
514 Возвращает EyeMakeupType
```

<a id="sym-494100"></a>

## FMetaHumanCharacterMigrationEditorModule::SetMakeup::__anon5f54b4ad0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 518 · function

```
FMetaHumanCharacterMigrationEditorModule::SetMakeup::__anon5f54b4ad0502(FName Option)
```

Лямбда AST · строки 518–540

```
517 Захват лямбды — [this, &InMigrationInfo]
519 Объявляет — EMetaHumanCharacterBlushMakeupType BlusherMakeupType = EMetaHumanCharacterBlushMakeupType::None;
521 Объявляет — const TMap<FName, EMetaHumanCharacterBlushMakeupType> BlusherMasks = { { TEXT("None"), EMetaHumanCharacterBlushMakeupType::None }, { TEXT("Blusher_001"), EMetaHumanCharacterBlushMakeupType::Angled }, { TEXT("Blusher_002"), EMetaHumanCharacterBlushMakeupType::Apple }, { TEXT("Blusher_003"), EMetaHumanCharacterBlushMakeupType::LowSweep }, { TEXT("Blusher_004"), EMetaHumanCharacterBlushMakeupType::HighCurve }, };
530 Если (const EMetaHumanCharacterBlushMakeupType* FoundBlusherMask = BlusherMasks.Find(Option))
532   Записывает в BlusherMakeupType значение *FoundBlusherMask
534 Иначе
536   Вызывает LogWarning(FText::Format(LOCTEXT("InvalidBlusherMaskOption", "Invalid blusher option '{0}'"), FText::FromName(Option)))
539 Возвращает BlusherMakeupType
```

<a id="sym-494101"></a>

## FMetaHumanCharacterMigrationEditorModule::SetMakeup::__anon5f54b4ad0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 543 · function

```
FMetaHumanCharacterMigrationEditorModule::SetMakeup::__anon5f54b4ad0602(FName Option)
```

Лямбда AST · строки 543–559

```
542 Захват лямбды — [this, &InMigrationInfo]
544 Объявляет — EMetaHumanCharacterLipsMakeupType LipstickMask = EMetaHumanCharacterLipsMakeupType::None;
546 Объявляет — UEnum* LipstickMaskEnum = StaticEnum<EMetaHumanCharacterLipsMakeupType>();
547 Объявляет — const int32 LipstickMaskIndex = LipstickMaskEnum->GetIndexByName(Option);
549 Если (LipstickMaskIndex != INDEX_NONE)
551   Записывает в LipstickMask значение static_cast<EMetaHumanCharacterLipsMakeupType>(LipstickMaskEnum->GetValueByIndex(LipstickMaskIndex))
553 Иначе
555   Вызывает LogWarning(FText::Format(LOCTEXT("InvalidLipstickOption", "Invalid lipstick makeup option '{0}'"), FText::FromName(Option)))
558 Возвращает LipstickMask
```

<a id="sym-494102"></a>

## FMetaHumanCharacterMigrationEditorModule::SetEyes

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 601 · function

```
void FMetaHumanCharacterMigrationEditorModule::SetEyes(TNotNull<class UMetaHumanCharacter * > InCharacter,const struct FMetaHumanMigrationInfo & InMigrationInfo)
```

AST · строки 601–683

```
603 Объявляет — const FMetaHumanEyeMigrationInfo& LeftEye = InMigrationInfo.Face.LeftEye;
604 Объявляет — const FMetaHumanEyeMigrationInfo& RightEye = InMigrationInfo.Face.RightEye;
606 Объявляет — const FString LeftIrisPatternName = FString::Format(TEXT("Iris{0}"), { LeftEye.Iris.Option.ToString() });
607 Объявляет — const FString RightIrisPatternName = FString::Format(TEXT("Iris{0}"), { RightEye.Iris.Option.ToString() });
609 Объявляет — const EMetaHumanCharacterEyesIrisPattern LeftIrisPattern = static_cast<EMetaHumanCharacterEyesIrisPattern>(StaticEnum<EMetaHumanCharacterEyesIrisPattern>()->GetValueByNameString(LeftIrisPatternName));
610 Объявляет — const EMetaHumanCharacterEyesIrisPattern RightIrisPattern = static_cast<EMetaHumanCharacterEyesIrisPattern>(StaticEnum<EMetaHumanCharacterEyesIrisPattern>()->GetValueByNameString(RightIrisPatternName));
612 Объявляет — auto GetCorneaSize = [](float IrisSize) { return FMath::Lerp(0.145f, 0.185f, IrisSize); };
618 Объявляет — const FMetaHumanCharacterEyesSettings EyeSettings = { .EyeLeft = { .Iris = { .IrisPattern = LeftIrisPattern, .PrimaryColorU = static_cast<float>(LeftEye.Iris.Color1UI.X), .PrimaryColorV = static_cast<float>(LeftEye.Iris.Color1UI.Y), .SecondaryColorU = static_cast<float>(LeftEye.Iris.Color2UI.X), .SecondaryColorV = static_cast<float>(LeftEye.Iris.Color2UI.Y), .ColorBlend = LeftEye.Iris.ColorBalance, .ColorBlendSoftness = LeftEye.Iris.ColorBalanceSmoothness, .BlendMethod = LeftEye.Iris.bUseRadialBlend ? EMetaHumanCharacterEyesBlendMethod::Radial : EMetaHumanCharacterEyesBlendMethod::Structural, .GlobalSaturation = LeftEye.Iris.Saturation, }, .Cornea = { // TODO: The mapping between MHC iris size and Cornea is not linear so this needs to be revisited // .Size = GetCorneaSize(LeftEye.Iris.Size), .LimbusColor = FLinearColor{ LeftEye.Iris.LimbusDarkAmount, LeftEye.Iris.LimbusDarkAmount, LeftEye.Iris.LimbusDarkAmount }, }, .Sclera = { .Rotation = LeftEye.Sclera.Rotation, .bUseCustomTint = true, .Tint = LeftEye.Sclera.Tint, .VascularityIntensity = LeftEye.Sclera.Vascularity, } }, .EyeRight = { .Iris = { .IrisPattern = RightIrisPattern, .PrimaryColorU = static_cast<float>(RightEye.Iris.Color1UI.X), .PrimaryColorV = static_cast<float>(RightEye.Iris.Color1UI.Y), .SecondaryColorU = static_cast<float>(RightEye.Iris.Color2UI.X), .SecondaryColorV = static_cast<float>(RightEye.Iris.Color2UI.Y), .ColorBlend = RightEye.Iris.ColorBalance, .ColorBlendSoftness = RightEye.Iris.ColorBalanceSmoothness, .BlendMethod = RightEye.Iris.bUseRadialBlend ? EMetaHumanCharacterEyesBlendMethod::Radial : EMetaHumanCharacterEyesBlendMethod::Structural, .GlobalSaturation = RightEye.Iris.Saturation, }, .Cornea = { // TODO: The mapping between MHC iris size and Cornea is not linear so this needs to be revisited // .Size = GetCorneaSize(RightEye.Iris.Size), .LimbusColor = FLinearColor{ RightEye.Iris.LimbusDarkAmount, RightEye.Iris.LimbusDarkAmount, RightEye.Iris.LimbusDarkAmount }, }, .Sclera = { .Rotation = RightEye.Sclera.Rotation, .bUseCustomTint = true, .Tint = RightEye.Sclera.Tint, .VascularityIntensity = RightEye.Sclera.Vascularity, } } };
682 Вызывает UMetaHumanCharacterEditorSubsystem::Get()->CommitEyesSettings(InCharacter, EyeSettings)
```

<a id="sym-494103"></a>

## FMetaHumanCharacterMigrationEditorModule::SetEyes::__anon5f54b4ad0702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 613 · function

```
FMetaHumanCharacterMigrationEditorModule::SetEyes::__anon5f54b4ad0702(float IrisSize)
```

Лямбда AST · строки 613–615

```
612 Захват лямбды — []
614 Возвращает FMath::Lerp(0.145f, 0.185f, IrisSize)
```

<a id="sym-494104"></a>

## FMetaHumanCharacterMigrationEditorModule::SetGrooms

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 685 · function

```
void FMetaHumanCharacterMigrationEditorModule::SetGrooms(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanMigrationInfo & InMigrationInfo,TMap<EMetaHumanMigrationDataAssetType,FMetaHumanPipelineSlotSelection> & OutSlotSelections)
```

AST · строки 685–746

```
690 Объявляет — using namespace UE::MetaHuman::Private;
692 Объявляет — UMetaHumanCollection* Collection = InCharacter->GetMutableInternalCollection();
693 Объявляет — const UMetaHumanCollectionEditorPipeline* Pipeline = Collection->GetEditorPipeline();
695 Объявляет — TNotNull<const UMetaHumanMigrationDatabase*> MigrationDatabase = GetMigrationDatabase();
697 Объявляет — auto TryAddGroom = [&](EMetaHumanMigrationDataAssetType AssetType) { FMetaHumanGroomMigrationInfo GroomInfo; if (!TryGetGroomMigrationInfo(InMigrationInfo, AssetType, GroomInfo)) { return; } if (GroomInfo.Option.IsNone()) { return; } const FName SlotName = FName(StaticEnum<EMetaHumanMigrationDataAssetType>()->GetDisplayNameTextByValue(static_cast<int32>(AssetType)).ToString()); bool bAddOk = false; if (const TSoftObjectPtr<UMetaHumanWardrobeItem>* FoundWardrobeItem = MigrationDatabase->Assets[AssetType]->GroomAssetMapping.Find(GroomInfo.Option)) { if (UMetaHumanWardrobeItem* WardrobeItem = FoundWardrobeItem->LoadSynchronous()) { if (UGroomBindingAsset* Binding = Cast<UGroomBindingAsset>(WardrobeItem->PrincipalAsset.LoadSynchronous())) { if (Pipeline->IsPrincipalAssetClassCompatibleWithSlot(SlotName, Binding->GetClass())) { FMetaHumanPaletteItemKey NewItemKey; bAddOk = ensure(Collection->TryAddItemFromWardrobeItem(SlotName, WardrobeItem, NewItemKey)); OutSlotSelections.Emplace(AssetType, FMetaHumanPipelineSlotSelection(SlotName, NewItemKey)); } } } } if (!bAddOk) { LogWarning(FText::Format(LOCTEXT("FailedToLoadGroomBinding", "Requested groom is not available for slot '{0}: '{1}'"), FText::FromName(SlotName), FText::FromName(GroomInfo.Option))); } };
738 Объявляет — const FMetaHumanGroomsMigrationInfo& GroomsMigrationInfo = InMigrationInfo.Grooms;
740 Вызывает TryAddGroom(EMetaHumanMigrationDataAssetType::Hair)
741 Вызывает TryAddGroom(EMetaHumanMigrationDataAssetType::Eyebrows)
742 Вызывает TryAddGroom(EMetaHumanMigrationDataAssetType::Eyelashes)
743 Вызывает TryAddGroom(EMetaHumanMigrationDataAssetType::Mustache)
744 Вызывает TryAddGroom(EMetaHumanMigrationDataAssetType::Beard)
745 Вызывает TryAddGroom(EMetaHumanMigrationDataAssetType::Peachfuzz)
```

<a id="sym-494105"></a>

## FMetaHumanCharacterMigrationEditorModule::SetGrooms::__anon5f54b4ad0802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 698 · function

```
FMetaHumanCharacterMigrationEditorModule::SetGrooms::__anon5f54b4ad0802(EMetaHumanMigrationDataAssetType AssetType)
```

Лямбда AST · строки 698–736

```
697 Захват лямбды — [&]
699 Объявляет — FMetaHumanGroomMigrationInfo GroomInfo;
701 Если (!TryGetGroomMigrationInfo(InMigrationInfo, AssetType, GroomInfo))
703   Завершает вызов без значения
706 Если (GroomInfo.Option.IsNone())
708   Завершает вызов без значения
711 Объявляет — const FName SlotName = FName(StaticEnum<EMetaHumanMigrationDataAssetType>()->GetDisplayNameTextByValue(static_cast<int32>(AssetType)).ToString());
713 Объявляет — bool bAddOk = false;
715 Если (const TSoftObjectPtr<UMetaHumanWardrobeItem>* FoundWardrobeItem = MigrationDatabase->Assets[AssetType]->GroomAssetMapping.Find(GroomInfo.Option))
717   Если (UMetaHumanWardrobeItem* WardrobeItem = FoundWardrobeItem->LoadSynchronous())
719     Если (UGroomBindingAsset* Binding = Cast<UGroomBindingAsset>(WardrobeItem->PrincipalAsset.LoadSynchronous()))
721       Если (Pipeline->IsPrincipalAssetClassCompatibleWithSlot(SlotName, Binding->GetClass()))
723         Объявляет — FMetaHumanPaletteItemKey NewItemKey;
724         Записывает в bAddOk значение ensure(Collection->TryAddItemFromWardrobeItem(SlotName, WardrobeItem, NewItemKey))
726         Вызывает OutSlotSelections.Emplace(AssetType, FMetaHumanPipelineSlotSelection(SlotName, NewItemKey))
732 Если (!bAddOk)
734   Вызывает LogWarning(FText::Format(LOCTEXT("FailedToLoadGroomBinding", "Requested groom is not available for slot '{0}: '{1}'"), FText::FromName(SlotName), FText::FromName(GroomInfo.Option)))
```

<a id="sym-494106"></a>

## FMetaHumanCharacterMigrationEditorModule::UpdateWardrobe

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 748 · function

```
void FMetaHumanCharacterMigrationEditorModule::UpdateWardrobe(TNotNull<UMetaHumanCharacter * > InCharacter,const FMetaHumanMigrationInfo & InMigrationInfo,const TMap<EMetaHumanMigrationDataAssetType,FMetaHumanPipelineSlotSelection> & InSlotSelections)
```

AST · строки 748–872

```
753 Объявляет — using namespace UE::MetaHuman::Private;
755 Объявляет — const TMap<EMetaHumanMigrationDataAssetType, EMetaHumanMigrationDataAssetType> SlotDependency = { { EMetaHumanMigrationDataAssetType::Eyebrows, EMetaHumanMigrationDataAssetType::Hair }, { EMetaHumanMigrationDataAssetType::Eyelashes, EMetaHumanMigrationDataAssetType::Hair }, { EMetaHumanMigrationDataAssetType::Mustache, EMetaHumanMigrationDataAssetType::Hair }, { EMetaHumanMigrationDataAssetType::Beard, EMetaHumanMigrationDataAssetType::Hair }, { EMetaHumanMigrationDataAssetType::Peachfuzz, EMetaHumanMigrationDataAssetType::Hair }, };
764 Объявляет — UMetaHumanCollection* Collection = InCharacter->GetMutableInternalCollection();
766 Перебор — for (const TPair<EMetaHumanMigrationDataAssetType, FMetaHumanPipelineSlotSelection>& SelectionIt : InSlotSelections)
769   Если (!Collection->GetMutableDefaultInstance()->TryAddSlotSelection(SelectionIt.Value))
772     Переходит к следующей итерации — continue;
776   Объявляет — FMetaHumanGroomMigrationInfo CurrentGroomInfo;
778   Если (TryGetGroomMigrationInfo(InMigrationInfo, SelectionIt.Key, CurrentGroomInfo))
780     Объявляет — FMetaHumanGroomMigrationInfo InheritedGroomInfo = CurrentGroomInfo;
783     Если (!CurrentGroomInfo.bUseCustomProperties)
785       Если (const EMetaHumanMigrationDataAssetType* DependencyType = SlotDependency.Find(SelectionIt.Key))
787         Вызывает TryGetGroomMigrationInfo(InMigrationInfo, *DependencyType, InheritedGroomInfo)
791     Объявляет — auto UseCustomOrWhiteColor = [](bool bUseCustom, FLinearColor CustomColor) { if (bUseCustom) { return CustomColor; } else { return FLinearColor::White; } };
804     Объявляет — FInstancedPropertyBag OverrideParams;
809     Объявляет — const FMetaHumanGroomMigrationInfo& GroomInfo = InheritedGroomInfo;
811     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, Melanin), GroomInfo.MelaninAndRedness.X)
812     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, Redness), GroomInfo.MelaninAndRedness.Y)
813     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, Roughness), GroomInfo.Roughness)
814     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, Whiteness), GroomInfo.Whiteness)
815     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, Lightness), GroomInfo.Lightness)
816     Вызывает SetPropertyBagValueStruct<FLinearColor>( OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, DyeColor), FConstStructView::Make(UseCustomOrWhiteColor(GroomInfo.bUseDyeColor, GroomInfo.DyeColor)))
825     Объявляет — const FMetaHumanGroomMigrationInfo& GroomInfo = CurrentGroomInfo;
829     Вызывает SetPropertyBagValue<bool>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, bUseOmbre), GroomInfo.bUseOmbre)
830     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, OmbreU), GroomInfo.OmbreUV.X)
831     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, OmbreV), GroomInfo.OmbreUV.Y)
832     Вызывает SetPropertyBagValueStruct<FLinearColor>( OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, OmbreColor), FConstStructView::Make(UseCustomOrWhiteColor(GroomInfo.bUseOmbreColor, GroomInfo.OmbreColor)))
836     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, OmbreShift), GroomInfo.OmbreShift)
837     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, OmbreContrast), GroomInfo.OmbreContrast)
838     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, OmbreIntensity), GroomInfo.OmbreIntensity)
843     Вызывает SetPropertyBagValue<bool>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, bUseRegions), GroomInfo.bUseRegions)
844     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, RegionsU), GroomInfo.RegionsUV.X)
845     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, RegionsV), GroomInfo.RegionsUV.Y)
846     Вызывает SetPropertyBagValueStruct<FLinearColor>( OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, RegionsColor), FConstStructView::Make(UseCustomOrWhiteColor(GroomInfo.bUseRegionsColor, GroomInfo.RegionsColor)))
854     Вызывает SetPropertyBagValue<bool>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, bUseHighlights), GroomInfo.bUseHighlights)
855     Вызывает SetPropertyBagValueStruct<FLinearColor>( OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, HighlightsColor), FConstStructView::Make(UseCustomOrWhiteColor(GroomInfo.bUseHighlightsColor, GroomInfo.HighlightsColor)))
859     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, HighlightsU), GroomInfo.HighlightsUV.X)
860     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, HighlightsV), GroomInfo.HighlightsUV.Y)
861     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, HighlightsBlending), GroomInfo.HighlightsBlending)
862     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, HighlightsIntensity), GroomInfo.HighlightsIntensity)
863     Вызывает SetPropertyBagValue<float>(OverrideParams, GET_MEMBER_NAME_CHECKED(UMetaHumanDefaultGroomPipelineMaterialParameters, HighlightsVariation), static_cast<float>(GroomInfo.HighlightsVariation))
867     Вызывает Collection->GetMutableDefaultInstance()->OverrideInstanceParameters( SelectionIt.Value.GetSelectedItemPath(), OverrideParams)
```

<a id="sym-494107"></a>

## FMetaHumanCharacterMigrationEditorModule::UpdateWardrobe::__anon5f54b4ad0902

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 792 · function

```
FMetaHumanCharacterMigrationEditorModule::UpdateWardrobe::__anon5f54b4ad0902(bool bUseCustom, FLinearColor CustomColor)
```

Лямбда AST · строки 792–801

```
791 Захват лямбды — []
793 Если (bUseCustom)
795   Возвращает CustomColor
797 Иначе
799   Возвращает FLinearColor::White
```

<a id="sym-494108"></a>

## FMetaHumanCharacterMigrationEditorModule::LogWarning

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 874 · function

```
void FMetaHumanCharacterMigrationEditorModule::LogWarning(const FText & InMessage)
```

AST · строки 874–881

```
876 Если (MessageLogPtr)
878   Вызывает MessageLogPtr->Warning(InMessage)
879   Записывает в bHasWarnings значение true
```

<a id="sym-494109"></a>

## FMetaHumanCharacterMigrationEditorModule::LogError

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 883 · function

```
void FMetaHumanCharacterMigrationEditorModule::LogError(const FText & InMessage)
```

AST · строки 883–890

```
885 Если (MessageLogPtr)
887   Вызывает MessageLogPtr->Error(InMessage)
888   Записывает в bHasErrors значение true
```

<a id="sym-494110"></a>

## IMPLEMENT_MODULE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.cpp, строка 894 · prototype

```
IMPLEMENT_MODULE(FMetaHumanCharacterMigrationEditorModule,MetaHumanCharacterMigrationEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-494111"></a>

## FMetaHumanCharacterMigrationEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 22 · prototype

```
void FMetaHumanCharacterMigrationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0495.md#sym-494087)

Комментарий исходника

```
~Begin IModuleInterface interface
```

<a id="sym-494112"></a>

## FMetaHumanCharacterMigrationEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 23 · prototype

```
void FMetaHumanCharacterMigrationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0495.md#sym-494088)

<a id="sym-494113"></a>

## FMetaHumanCharacterMigrationEditorModule::ShouldMigrate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 28 · prototype

```
bool FMetaHumanCharacterMigrationEditorModule::ShouldMigrate() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494089)

<a id="sym-494114"></a>

## FMetaHumanCharacterMigrationEditorModule::ShouldImport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 29 · prototype

```
bool FMetaHumanCharacterMigrationEditorModule::ShouldImport() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494090)

<a id="sym-494115"></a>

## FMetaHumanCharacterMigrationEditorModule::OnMetaHumanImportStarted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 32 · prototype

```
bool FMetaHumanCharacterMigrationEditorModule::OnMetaHumanImportStarted(const UE::MetaHuman::FSourceMetaHuman & InSourceMetaHuman)
```

[Разбор связанной реализации](symbols-0495.md#sym-494091)

Комментарий исходника

```
Called when an import operation is started from Bridge. If UMetaHumanCharacterEditorSettings::MigrateAction is set to Prompt, asks the users which action to perform
```

<a id="sym-494116"></a>

## FMetaHumanCharacterMigrationEditorModule::OnShouldImportMetaHumanAssetOrFile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 35 · prototype

```
bool FMetaHumanCharacterMigrationEditorModule::OnShouldImportMetaHumanAssetOrFile(const UE::MetaHuman::FSourceMetaHuman & InSourceMetaHuman,const class FString & InDestPath,bool bInIsFile)
```

[Разбор связанной реализации](symbols-0495.md#sym-494092)

Комментарий исходника

```
Called for each asset of file to be imported. If only migrating the legacy MetaHuman do not import anything
```

<a id="sym-494117"></a>

## FMetaHumanCharacterMigrationEditorModule::MigrateMetaHuman

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 38 · prototype

```
void FMetaHumanCharacterMigrationEditorModule::MigrateMetaHuman(const UE::MetaHuman::FSourceMetaHuman & InSourceMetaHuman)
```

[Разбор связанной реализации](symbols-0495.md#sym-494093)

Комментарий исходника

```
Create a MetaHuman Character from a bridge import
```

<a id="sym-494118"></a>

## FMetaHumanCharacterMigrationEditorModule::SetSkin

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 41 · prototype

```
void FMetaHumanCharacterMigrationEditorModule::SetSkin(TNotNull<class UMetaHumanCharacter * > InCharacter,const struct FMetaHumanMigrationInfo & InMigrationInfo)
```

[Разбор связанной реализации](symbols-0495.md#sym-494094)

Комментарий исходника

```
Sets the character skin parameters from the migration info struct and commits the changes using the MetaHumanCharacter subsystem
```

<a id="sym-494119"></a>

## FMetaHumanCharacterMigrationEditorModule::SetMakeup

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 44 · prototype

```
void FMetaHumanCharacterMigrationEditorModule::SetMakeup(TNotNull<class UMetaHumanCharacter * > InCharacter,const struct FMetaHumanMigrationInfo & InMigrationInfo)
```

[Разбор связанной реализации](symbols-0495.md#sym-494098)

Комментарий исходника

```
Sets the character makeup parameters from the migration info and commits the changes using UMetaHumanCharacterEditorSubsystem
```

<a id="sym-494120"></a>

## FMetaHumanCharacterMigrationEditorModule::SetEyes

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 47 · prototype

```
void FMetaHumanCharacterMigrationEditorModule::SetEyes(TNotNull<class UMetaHumanCharacter * > InCharacter,const struct FMetaHumanMigrationInfo & InMigrationInfo)
```

[Разбор связанной реализации](symbols-0495.md#sym-494102)

Комментарий исходника

```
Sets the character eye parameters from the migration info and commits the changes using UMetaHumanCharacterEditorSubsystem
```

<a id="sym-494121"></a>

## FMetaHumanCharacterMigrationEditorModule::SetGrooms

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 50 · prototype

```
void FMetaHumanCharacterMigrationEditorModule::SetGrooms(TNotNull<class UMetaHumanCharacter * > InCharacter,const struct FMetaHumanMigrationInfo & InMigrationInfo,TMap<EMetaHumanMigrationDataAssetType,struct FMetaHumanPipelineSlotSelection> & OutSlotSelections)
```

[Разбор связанной реализации](symbols-0495.md#sym-494104)

Комментарий исходника

```
Sets the character grooms in its palette from the migration info. Appends the instance parameter names of valid grooms in OutInstanceParameters
```

<a id="sym-494122"></a>

## FMetaHumanCharacterMigrationEditorModule::UpdateWardrobe

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 56 · prototype

```
void FMetaHumanCharacterMigrationEditorModule::UpdateWardrobe(TNotNull<class UMetaHumanCharacter * > InCharacter,const struct FMetaHumanMigrationInfo & InMigrationInfo,const TMap<EMetaHumanMigrationDataAssetType,struct FMetaHumanPipelineSlotSelection> & InSlotSelections)
```

[Разбор связанной реализации](symbols-0495.md#sym-494106)

Комментарий исходника

```
Assigns wardrobe items to the character and updates the material property values from the migration info data
```

<a id="sym-494123"></a>

## FMetaHumanCharacterMigrationEditorModule::LogWarning

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 62 · prototype

```
void FMetaHumanCharacterMigrationEditorModule::LogWarning(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0495.md#sym-494108)

Комментарий исходника

```
Logs warnings or errors in the MessageLog. It also sets the bHasWarnings or bHasErrors flags for further tracking
```

<a id="sym-494124"></a>

## FMetaHumanCharacterMigrationEditorModule::LogError

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterMigrationEditor/Private/MetaHumanCharacterMigrationEditorModule.h, строка 63 · prototype

```
void FMetaHumanCharacterMigrationEditorModule::LogError(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0495.md#sym-494109)

<a id="sym-494125"></a>

## FEditorOnlyAssetReference::FEditorOnlyAssetReference

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 8 · prototype

```
FEditorOnlyAssetReference::FEditorOnlyAssetReference()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494126"></a>

## FEditorOnlyAssetReference::FEditorOnlyAssetReference

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 10 · function

```
FEditorOnlyAssetReference::FEditorOnlyAssetReference(const TSoftObjectPtr<UObject> & InAsset)
```

AST · строки 10–13

```
12 Записывает в *this значение InAsset
```

<a id="sym-494127"></a>

## FEditorOnlyAssetReference::FEditorOnlyAssetReference

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 15 · function

```
FEditorOnlyAssetReference::FEditorOnlyAssetReference(const FSoftObjectPath & InPath)
```

AST · строки 15–18

```
17 Записывает в *this значение InPath
```

<a id="sym-494128"></a>

## FEditorOnlyAssetReference::FEditorOnlyAssetReference

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 20 · function

```
FEditorOnlyAssetReference::FEditorOnlyAssetReference(const UObject * InObject)
```

AST · строки 20–23

```
22 Записывает в *this значение InObject
```

<a id="sym-494129"></a>

## FEditorOnlyAssetReference::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 25 · function

```
FEditorOnlyAssetReference & FEditorOnlyAssetReference::operator =(const TSoftObjectPtr<UObject> & InAsset)
```

Границы Ctags · строки 25–32

```
27 Ветка препроцессора — #if WITH_EDITORONLY_DATA
28   Записывает в Asset значение InAsset
30 Записывает в AssetIdentifier значение InAsset.ToSoftObjectPath()
31 Возвращает *this
```

<a id="sym-494130"></a>

## FEditorOnlyAssetReference::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 34 · function

```
FEditorOnlyAssetReference & FEditorOnlyAssetReference::operator =(const FSoftObjectPath & InPath)
```

Границы Ctags · строки 34–41

```
36 Ветка препроцессора — #if WITH_EDITORONLY_DATA
37   Записывает в Asset значение TSoftObjectPtr<UObject>(InPath)
39 Записывает в AssetIdentifier значение InPath
40 Возвращает *this
```

<a id="sym-494131"></a>

## FEditorOnlyAssetReference::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 43 · function

```
FEditorOnlyAssetReference & FEditorOnlyAssetReference::operator =(const UObject * InObject)
```

Границы Ctags · строки 43–55

```
45 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Объявляет — const FSoftObjectPath Path(InObject);
49   Записывает в Asset значение TSoftObjectPtr<UObject>(Path)
50   Записывает в AssetIdentifier значение Path
51   Ветка препроцессора — #else
52     Записывает в AssetIdentifier значение FSoftObjectPath(InObject)
54 Возвращает *this
```

<a id="sym-494132"></a>

## FEditorOnlyAssetReference::ToSoftObjectPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 57 · function

```
FSoftObjectPath FEditorOnlyAssetReference::ToSoftObjectPath() const
```

AST · строки 57–66

```
59 Ветка препроцессора — #if WITH_EDITORONLY_DATA
62   Возвращает Asset.ToSoftObjectPath()
63   Ветка препроцессора — #else
64     Возвращает AssetIdentifier
```

<a id="sym-494133"></a>

## FEditorOnlyAssetReference::ToSoftObjectPtr

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 69 · function

```
TSoftObjectPtr<UObject> FEditorOnlyAssetReference::ToSoftObjectPtr() const
```

AST · строки 69–72

```
71 Возвращает Asset
```

<a id="sym-494134"></a>

## FEditorOnlyAssetReference::IsNull

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 75 · function

```
bool FEditorOnlyAssetReference::IsNull() const
```

AST · строки 75–78

```
77 Возвращает ToSoftObjectPath().IsNull()
```

<a id="sym-494135"></a>

## FEditorOnlyAssetReference::Reset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 80 · function

```
void FEditorOnlyAssetReference::Reset()
```

AST · строки 80–86

```
82 Ветка препроцессора — #if WITH_EDITORONLY_DATA
83   Вызывает Asset.Reset()
85 Вызывает AssetIdentifier.Reset()
```

<a id="sym-494136"></a>

## FEditorOnlyAssetReference::ToString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 88 · function

```
FString FEditorOnlyAssetReference::ToString() const
```

AST · строки 88–91

```
90 Возвращает ToSoftObjectPath().ToString()
```

<a id="sym-494137"></a>

## FEditorOnlyAssetReference::GetAssetName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 93 · function

```
FString FEditorOnlyAssetReference::GetAssetName() const
```

AST · строки 93–96

```
95 Возвращает ToSoftObjectPath().GetAssetName()
```

<a id="sym-494138"></a>

## FEditorOnlyAssetReference::LoadSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 99 · function

```
UObject * FEditorOnlyAssetReference::LoadSynchronous() const
```

Возвращает результат Asset.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Asset.LoadSynchronous()
```

<a id="sym-494139"></a>

## FEditorOnlyAssetReference::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 104 · function

```
bool FEditorOnlyAssetReference::IsValid() const
```

Возвращает результат Asset.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Asset.IsValid()
```

<a id="sym-494140"></a>

## FEditorOnlyAssetReference::Get

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 109 · function

```
UObject * FEditorOnlyAssetReference::Get() const
```

Возвращает результат Asset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает Asset.Get()
```

<a id="sym-494141"></a>

## FEditorOnlyAssetReference::Serialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 115 · function

```
bool FEditorOnlyAssetReference::Serialize(FArchive & Ar)
```

AST · строки 115–129

```
117 Ветка препроцессора — #if WITH_EDITORONLY_DATA
118   Если (Ar.IsSaving())
122     Записывает в AssetIdentifier значение Asset.ToSoftObjectPath()
128 Возвращает false
```

<a id="sym-494142"></a>

## FEditorOnlyAssetReference::SerializeFromMismatchedTag

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 131 · function

```
bool FEditorOnlyAssetReference::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 131–147

```
137 Если (Tag.Type == NAME_SoftObjectProperty)
139   Объявляет — FSoftObjectPtr Legacy;
140   Операция — Slot << Legacy
142   Записывает в *this значение Legacy.ToSoftObjectPath()
143   Возвращает true
146 Возвращает false
```

<a id="sym-494143"></a>

## GetTypeHash

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 149 · function

```
uint32 GetTypeHash(const FEditorOnlyAssetReference & Ref)
```

AST · строки 149–152

```
151 Возвращает GetTypeHash(Ref.ToSoftObjectPath())
```

<a id="sym-494144"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 154 · function

```
bool operator ==(const FEditorOnlyAssetReference & A,const FEditorOnlyAssetReference & B)
```

AST · строки 154–157

```
156 Возвращает A.ToSoftObjectPath() == B.ToSoftObjectPath()
```

<a id="sym-494145"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 159 · function

```
bool operator !=(const FEditorOnlyAssetReference & A,const FEditorOnlyAssetReference & B)
```

AST · строки 159–162

```
161 Возвращает !(A == B)
```

<a id="sym-494146"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 164 · function

```
bool operator ==(const FEditorOnlyAssetReference & A,const TSoftObjectPtr<UObject> & B)
```

AST · строки 164–167

```
166 Возвращает A.ToSoftObjectPath() == B.ToSoftObjectPath()
```

<a id="sym-494147"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 169 · function

```
bool operator !=(const FEditorOnlyAssetReference & A,const TSoftObjectPtr<UObject> & B)
```

AST · строки 169–172

```
171 Возвращает !(A == B)
```

<a id="sym-494148"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 174 · function

```
bool operator ==(const TSoftObjectPtr<UObject> & A,const FEditorOnlyAssetReference & B)
```

AST · строки 174–177

```
176 Возвращает A.ToSoftObjectPath() == B.ToSoftObjectPath()
```

<a id="sym-494149"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 179 · function

```
bool operator !=(const TSoftObjectPtr<UObject> & A,const FEditorOnlyAssetReference & B)
```

AST · строки 179–182

```
181 Возвращает !(A == B)
```

<a id="sym-494150"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 184 · function

```
bool operator ==(const FEditorOnlyAssetReference & A,const FSoftObjectPath & B)
```

AST · строки 184–187

```
186 Возвращает A.ToSoftObjectPath() == B
```

<a id="sym-494151"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 189 · function

```
bool operator !=(const FEditorOnlyAssetReference & A,const FSoftObjectPath & B)
```

AST · строки 189–192

```
191 Возвращает !(A == B)
```

<a id="sym-494152"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 194 · function

```
bool operator ==(const FSoftObjectPath & A,const FEditorOnlyAssetReference & B)
```

AST · строки 194–197

```
196 Возвращает A == B.ToSoftObjectPath()
```

<a id="sym-494153"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 199 · function

```
bool operator !=(const FSoftObjectPath & A,const FEditorOnlyAssetReference & B)
```

AST · строки 199–202

```
201 Возвращает !(A == B)
```

<a id="sym-494154"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 204 · function

```
bool operator ==(const FEditorOnlyAssetReference & A,const UObject * B)
```

AST · строки 204–207

```
206 Возвращает A.ToSoftObjectPath() == FSoftObjectPath(B)
```

<a id="sym-494155"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 209 · function

```
bool operator !=(const FEditorOnlyAssetReference & A,const UObject * B)
```

AST · строки 209–212

```
211 Возвращает !(A == B)
```

<a id="sym-494156"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 214 · function

```
bool operator ==(const UObject * A,const FEditorOnlyAssetReference & B)
```

AST · строки 214–217

```
216 Возвращает FSoftObjectPath(A) == B.ToSoftObjectPath()
```

<a id="sym-494157"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/EditorOnlyAssetReference.cpp, строка 219 · function

```
bool operator !=(const UObject * A,const FEditorOnlyAssetReference & B)
```

AST · строки 219–222

```
221 Возвращает !(A == B)
```

<a id="sym-494158"></a>

## UMetaHumanCharacterEditorPipeline::IsPrincipalAssetClassCompatibleWithSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterEditorPipeline.cpp, строка 17 · function

```
bool UMetaHumanCharacterEditorPipeline::IsPrincipalAssetClassCompatibleWithSlot(FName SlotName,TNotNull<const UClass * > AssetClass) const
```

AST · строки 17–27

```
19 Объявляет — const FMetaHumanCharacterPipelineSlotEditorData* SlotEditorEntry = GetSpecification()->SlotEditorData.Find(SlotName);
20 Если (!SlotEditorEntry)
23   Возвращает false
26 Возвращает SlotEditorEntry->SupportsAssetType(AssetClass)
```

<a id="sym-494159"></a>

## UMetaHumanCharacterEditorPipeline::TestWardrobeItemCompatibilityWithSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterEditorPipeline.cpp, строка 29 · function

```
EMetaHumanWardrobeItemCompatibility UMetaHumanCharacterEditorPipeline::TestWardrobeItemCompatibilityWithSlot(FName SlotName,TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem) const
```

AST · строки 29–54

```
31 Объявляет — const UObject* PrincipalAsset = WardrobeItem->PrincipalAsset.Get();
33 Если (!PrincipalAsset)
35   Объявляет — FScopedSlowTask Progress(0, LOCTEXT("LoadingAssets", "Loading assets..."));
36   Вызывает Progress.MakeDialog()
38   Записывает в PrincipalAsset значение WardrobeItem->PrincipalAsset.LoadSynchronous()
41 Если (!PrincipalAsset)
43   Возвращает EMetaHumanWardrobeItemCompatibility::None
48 Если (IsPrincipalAssetClassCompatibleWithSlot(SlotName, PrincipalAsset->GetClass()))
50   Возвращает EMetaHumanWardrobeItemCompatibility::Add
53 Возвращает EMetaHumanWardrobeItemCompatibility::None
```

<a id="sym-494160"></a>

## UMetaHumanCharacterEditorPipeline::IsWardrobeItemCompatibleWithSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterEditorPipeline.cpp, строка 56 · function

```
bool UMetaHumanCharacterEditorPipeline::IsWardrobeItemCompatibleWithSlot(FName SlotName,TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem) const
```

AST · строки 56–59

```
58 Возвращает TestWardrobeItemCompatibilityWithSlot(SlotName, WardrobeItem) == EMetaHumanWardrobeItemCompatibility::Add
```

<a id="sym-494161"></a>

## __anon49558f920111::SlotSupportsAssetType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterEditorPipelineSpecification.cpp, строка 11 · function

```
bool __anon49558f920111::SlotSupportsAssetType(const FMetaHumanCharacterPipelineSlotEditorData & InSlot,TNotNull<const UClass * > InAssetType)
```

AST · строки 11–24

```
13 Перебор — for (const TSoftClassPtr<UObject>& SoftSupportedType : InSlot.SupportedPrincipalAssetTypes)
15   Объявляет — const UClass* SupportedType = SoftSupportedType.LoadSynchronous();
16   Если (SupportedType && InAssetType->IsChildOf(SupportedType))
19     Возвращает true
23 Возвращает false
```

<a id="sym-494162"></a>

## FMetaHumanCharacterPipelineSlotEditorData::SupportsAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterEditorPipelineSpecification.cpp, строка 27 · function

```
bool FMetaHumanCharacterPipelineSlotEditorData::SupportsAsset(const FAssetData & InAsset) const
```

AST · строки 27–37

```
29 Объявляет — const TSoftClassPtr<UObject> SoftAssetClass(FSoftObjectPath(InAsset.AssetClassPath));
30 Объявляет — const UClass* AssetClass = SoftAssetClass.LoadSynchronous();
31 Если (!AssetClass)
33   Возвращает false
36 Возвращает SlotSupportsAssetType(*this, AssetClass)
```

<a id="sym-494163"></a>

## FMetaHumanCharacterPipelineSlotEditorData::SupportsAssetType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterEditorPipelineSpecification.cpp, строка 39 · function

```
bool FMetaHumanCharacterPipelineSlotEditorData::SupportsAssetType(TNotNull<const UClass * > InAssetType) const
```

Возвращает результат SlotSupportsAssetType с аргументами *this, InAssetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает SlotSupportsAssetType(*this, InAssetType)
```

<a id="sym-494164"></a>

## UMetaHumanCharacterEditorPipelineSpecification::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterEditorPipelineSpecification.cpp, строка 44 · function

```
bool UMetaHumanCharacterEditorPipelineSpecification::IsValid(TNotNull<const UMetaHumanCharacterPipelineSpecification * > InRuntimeSpec) const
```

AST · строки 44–95

```
46 Если (!InRuntimeSpec->IsValid())
48   Возвращает false
53 Перебор — for (const TPair<FName, FMetaHumanCharacterPipelineSlot>& SlotPair : InRuntimeSpec->Slots)
55   Если (!SlotPair.Value.IsVirtual())
57     Переходит к следующей итерации — continue;
60   Объявляет — const FMetaHumanCharacterPipelineSlotEditorData* SlotEditorEntry = SlotEditorData.Find(SlotPair.Key);
61   Если (!SlotEditorEntry)
64     Переходит к следующей итерации — continue;
67   Объявляет — const FMetaHumanCharacterPipelineSlotEditorData* TargetEditorEntry = SlotEditorData.Find(SlotPair.Value.TargetSlot);
68   Если (!TargetEditorEntry)
70     Если (SlotEditorEntry->SupportedPrincipalAssetTypes.IsEmpty())
72       Переходит к следующей итерации — continue;
76     Возвращает false
79   Перебор — for (const TSoftClassPtr<UObject>& SupportedType : SlotEditorEntry->SupportedPrincipalAssetTypes)
81     Объявляет — const UClass* SupportedClass = SupportedType.LoadSynchronous();
82     Если (!SupportedClass)
84       Переходит к следующей итерации — continue;
87     Если (!SlotSupportsAssetType(*TargetEditorEntry, SupportedClass))
89       Возвращает false
94 Возвращает true
```

<a id="sym-494165"></a>

## FMetaHumanPaletteBuiltData::HasBuildOutputForItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 22 · function

```
bool FMetaHumanPaletteBuiltData::HasBuildOutputForItem(const FMetaHumanPaletteItemPath & ItemPath) const
```

AST · строки 22–32

```
25 Объявляет — const FMetaHumanPipelineBuiltData* BuiltData = ItemBuiltData.View().Find(ItemPath);
26 Если (!BuiltData)
28   Возвращает false
31 Возвращает BuiltData->BuildOutput.IsValid()
```

<a id="sym-494166"></a>

## FMetaHumanPaletteBuiltData::ContainsOnlyValidBuildOutputForItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 34 · function

```
bool FMetaHumanPaletteBuiltData::ContainsOnlyValidBuildOutputForItem(const FMetaHumanPaletteItemPath & ItemPath) const
```

AST · строки 34–68

```
36 Если (!ItemBuiltData.View().Contains(ItemPath))
39   Возвращает false
42 Перебор — for (const FMetaHumanPipelineBuiltDataCollectionPair& Pair : ItemBuiltData.View().SortedElements)
44   Если (!Pair.Key.IsEqualOrChildPathOf(ItemPath))
47     Возвращает false
50   Если (Pair.Value.SlotName == NAME_None && Pair.Key != ItemPath)
57     Возвращает false
60   Если (!Pair.Value.BuildOutput.IsValid())
63     Возвращает false
67 Возвращает true
```

<a id="sym-494167"></a>

## FMetaHumanPaletteBuiltData::IntegrateItemBuiltData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 72 · function

```
void FMetaHumanPaletteBuiltData::IntegrateItemBuiltData(const FMetaHumanPaletteItemPath & SourceItemPath,FName SourceItemSlotName,FMetaHumanPaletteBuiltData && SourceItemBuiltData)
```

AST · строки 72–81

```
74 Вызывает check(SourceItemBuiltData.ContainsOnlyValidBuildOutputForItem(SourceItemPath))
76 Объявляет — FMetaHumanPipelineBuiltData& ItemOwnBuiltData = SourceItemBuiltData.ItemBuiltData.MutableView()[SourceItemPath];
78 Записывает в ItemOwnBuiltData.SlotName значение SourceItemSlotName
80 Вызывает ItemBuiltData.Edit().Append(SourceItemBuiltData.ItemBuiltData.Edit())
```

<a id="sym-494168"></a>

## UMetaHumanCharacterPalette::TryAddItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 83 · function

```
bool UMetaHumanCharacterPalette::TryAddItem(const FMetaHumanCharacterPaletteItem & NewItem)
```

AST · строки 83–94

```
85 Если (ContainsItem(NewItem.GetItemKey()))
87   Возвращает false
90 Вызывает Items.Add(NewItem)
91 Вызывает OnItemsModified()
93 Возвращает true
```

<a id="sym-494169"></a>

## UMetaHumanCharacterPalette::TryAddItemFromPrincipalAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 96 · function

```
bool UMetaHumanCharacterPalette::TryAddItemFromPrincipalAsset(FName SlotName,const FSoftObjectPath & PrincipalAsset,FMetaHumanPaletteItemKey & OutNewItemKey)
```

AST · строки 96–113

```
98 Объявляет — const UObject* LoadedPrincipalAsset = PrincipalAsset.TryLoad();
100 Если (!LoadedPrincipalAsset || !GetPaletteEditorPipeline() || !GetPaletteEditorPipeline()->IsPrincipalAssetClassCompatibleWithSlot(SlotName, LoadedPrincipalAsset->GetClass()))
105   Возвращает false
108 Объявляет — UMetaHumanWardrobeItem* WardrobeItem = NewObject<UMetaHumanWardrobeItem>(this);
109 Записывает в WardrobeItem->PrincipalAsset значение PrincipalAsset
111 Вызывает AddItemFromKnownCompatibleWardrobeItem(SlotName, WardrobeItem, OutNewItemKey)
112 Возвращает true
```

<a id="sym-494170"></a>

## UMetaHumanCharacterPalette::TryAddItemFromWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 115 · function

```
bool UMetaHumanCharacterPalette::TryAddItemFromWardrobeItem(FName SlotName,UMetaHumanWardrobeItem * WardrobeItem,FMetaHumanPaletteItemKey & OutNewItemKey)
```

AST · строки 115–156

```
117 Если (!WardrobeItem)
119   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "TryAddItemFromWardrobeItem called with invalid wardrobe item for slot '{SlotName}'", SlotName.ToString())
120   Возвращает false
123 Если (!WardrobeItem->IsExternal())
125   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Trying to add wardrobe item '{WardrobeItem}' that is not external for slot '{SlotName}'. Palettes can't directly reference Wardrobe Items that belong to other palettes", WardrobeItem->GetName(), SlotName.ToString())
126   Возвращает false
129 Если (WardrobeItem->PrincipalAsset.IsNull())
131   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "TryAddItemFromWardrobeItem called with wardrobe item that has no principal asset for slot '{SlotName}'", SlotName.ToString())
132   Возвращает false
135 Если (!GetPaletteEditorPipeline())
137   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Can't add items to {Palette}, as no pipeline is set", GetPathName())
138   Возвращает false
141 Объявляет — const EMetaHumanWardrobeItemCompatibility Compatibility = GetPaletteEditorPipeline()->TestWardrobeItemCompatibilityWithSlot(SlotName, WardrobeItem);
143 Выбор ветви — switch (Compatibility)
145   Ветка EMetaHumanWardrobeItemCompatibility::Add
146     Вызывает AddItemFromKnownCompatibleWardrobeItem(SlotName, WardrobeItem, OutNewItemKey)
147     Возвращает true
149   Ветка EMetaHumanWardrobeItemCompatibility::Import
150     Возвращает TryImportWardrobeItem(SlotName, WardrobeItem, OutNewItemKey)
152   Ветка default
153     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Slot '{SlotName}' doesn't support asset type of Wardrobe Item '{WardrobeItem}'", SlotName.ToString(), WardrobeItem->GetName())
154     Возвращает false
```

<a id="sym-494171"></a>

## UMetaHumanCharacterPalette::TryRemoveItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 158 · function

```
bool UMetaHumanCharacterPalette::TryRemoveItem(const FMetaHumanPaletteItemKey & ExistingKey)
```

AST · строки 158–175

```
160 Объявляет — const int32 ExistingIndex = Items.IndexOfByPredicate([&ExistingKey](const FMetaHumanCharacterPaletteItem& ExistingItem) { return ExistingItem.GetItemKey() == ExistingKey; });
165 Если (ExistingIndex == INDEX_NONE)
168   Возвращает false
171 Вызывает Items.RemoveAt(ExistingIndex)
172 Вызывает OnItemsModified()
174 Возвращает true
```

<a id="sym-494172"></a>

## UMetaHumanCharacterPalette::TryRemoveItem::__anonb94c96230102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 161 · function

```
UMetaHumanCharacterPalette::TryRemoveItem::__anonb94c96230102(const FMetaHumanCharacterPaletteItem& ExistingItem)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [&ExistingKey]
162 Возвращает ExistingItem.GetItemKey() == ExistingKey
```

<a id="sym-494173"></a>

## UMetaHumanCharacterPalette::TryReplaceItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 177 · function

```
bool UMetaHumanCharacterPalette::TryReplaceItem(const FMetaHumanPaletteItemKey & ExistingKey,const FMetaHumanCharacterPaletteItem & NewItem)
```

AST · строки 177–201

```
179 Объявляет — const int32 ExistingIndex = Items.IndexOfByPredicate([&ExistingKey](const FMetaHumanCharacterPaletteItem& ExistingItem) { return ExistingItem.GetItemKey() == ExistingKey; });
184 Если (ExistingIndex == INDEX_NONE)
187   Возвращает false
190 Объявляет — const FMetaHumanPaletteItemKey NewKey = NewItem.GetItemKey();
191 Если (NewKey != ExistingKey && ContainsItem(NewKey))
194   Возвращает false
197 Записывает в Items[ExistingIndex] значение NewItem
198 Вызывает OnItemsModified()
200 Возвращает true
```

<a id="sym-494174"></a>

## UMetaHumanCharacterPalette::TryReplaceItem::__anonb94c96230202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 180 · function

```
UMetaHumanCharacterPalette::TryReplaceItem::__anonb94c96230202(const FMetaHumanCharacterPaletteItem& ExistingItem)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [&ExistingKey]
181 Возвращает ExistingItem.GetItemKey() == ExistingKey
```

<a id="sym-494175"></a>

## UMetaHumanCharacterPalette::TryUpdateItemNonBuildProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 203 · function

```
bool UMetaHumanCharacterPalette::TryUpdateItemNonBuildProperties(const FMetaHumanPaletteItemKey & Key,const FMetaHumanCharacterPaletteItem & Source)
```

AST · строки 203–223

```
205 Объявляет — const int32 ExistingIndex = Items.IndexOfByPredicate([&Key](const FMetaHumanCharacterPaletteItem& ExistingItem) { return ExistingItem.GetItemKey() == Key; });
210 Если (ExistingIndex == INDEX_NONE)
212   Возвращает false
216 Ветка препроцессора — #if WITH_EDITORONLY_DATA
217   Записывает в Items[ExistingIndex].DisplayName значение Source.DisplayName
220 Вызывает MarkPackageDirty()
222 Возвращает true
```

<a id="sym-494176"></a>

## UMetaHumanCharacterPalette::TryUpdateItemNonBuildProperties::__anonb94c96230302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 206 · function

```
UMetaHumanCharacterPalette::TryUpdateItemNonBuildProperties::__anonb94c96230302(const FMetaHumanCharacterPaletteItem& ExistingItem)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&Key]
207 Возвращает ExistingItem.GetItemKey() == Key
```

<a id="sym-494177"></a>

## UMetaHumanCharacterPalette::RemoveAllItemsForSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 225 · function

```
int32 UMetaHumanCharacterPalette::RemoveAllItemsForSlot(FName SlotName)
```

AST · строки 225–238

```
227 Объявляет — const int32 NumRemoved = Items.RemoveAll([SlotName](const FMetaHumanCharacterPaletteItem& Item) { return Item.SlotName == SlotName; });
232 Если (NumRemoved > 0)
234   Вызывает OnItemsModified()
237 Возвращает NumRemoved
```

<a id="sym-494178"></a>

## UMetaHumanCharacterPalette::RemoveAllItemsForSlot::__anonb94c96230402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 228 · function

```
UMetaHumanCharacterPalette::RemoveAllItemsForSlot::__anonb94c96230402(const FMetaHumanCharacterPaletteItem& Item)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [SlotName]
229 Возвращает Item.SlotName == SlotName
```

<a id="sym-494179"></a>

## UMetaHumanCharacterPalette::GenerateUniqueVariationName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 240 · function

```
FName UMetaHumanCharacterPalette::GenerateUniqueVariationName(const FMetaHumanPaletteItemKey & SourceKey) const
```

AST · строки 240–309

```
243 Объявляет — TArray<FName, TInlineAllocator<8>> MatchingItemVariations;
245 Объявляет — bool bFoundExactMatch = false;
246 Перебор — for (const FMetaHumanCharacterPaletteItem& ExistingItem : Items)
248   Объявляет — const FMetaHumanPaletteItemKey ExistingKey = ExistingItem.GetItemKey();
249   Если (ExistingKey.ReferencesSameAsset(SourceKey))
251     Вызывает MatchingItemVariations.Add(ExistingKey.Variation)
253     Если (ExistingKey == SourceKey)
255       Записывает в bFoundExactMatch значение true
260 Если (!bFoundExactMatch)
263   Возвращает SourceKey.Variation
270 Объявляет — FName NewVariation = SourceKey.Variation;
271 Если (NewVariation.GetNumber() == 0)
273   Вызывает NewVariation.SetNumber(1)
276 Объявляет — const int32 OriginalVariationNumber = FMath::Clamp(NewVariation.GetNumber(), 0, MAX_int32);
277 Объявляет — int32 VariationNumber = OriginalVariationNumber;
278 Цикл с условием — while (true)
281   Если (VariationNumber == MAX_int32)
283     Записывает в VariationNumber значение 0
286   Операция — VariationNumber++
288   Если (VariationNumber == OriginalVariationNumber)
293     Вызывает checkNoEntry()
297     Возвращает SourceKey.Variation
300   Вызывает NewVariation.SetNumber(VariationNumber)
302   Если (!MatchingItemVariations.Contains(NewVariation))
304     Выходит из ближайшего цикла или switch — break;
308 Возвращает NewVariation
```

<a id="sym-494180"></a>

## UMetaHumanCharacterPalette::GetItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 312 · function

```
const TArray<FMetaHumanCharacterPaletteItem> & UMetaHumanCharacterPalette::GetItems() const
```

Границы Ctags · строки 312–315

```
314 Возвращает Items
```

<a id="sym-494181"></a>

## UMetaHumanCharacterPalette::ContainsItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 317 · function

```
bool UMetaHumanCharacterPalette::ContainsItem(const FMetaHumanPaletteItemKey & Key) const
```

AST · строки 317–323

```
319 Возвращает Items.ContainsByPredicate([&Key](const FMetaHumanCharacterPaletteItem& Item) { return Item.GetItemKey() == Key; })
```

<a id="sym-494182"></a>

## UMetaHumanCharacterPalette::ContainsItem::__anonb94c96230502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 320 · function

```
UMetaHumanCharacterPalette::ContainsItem::__anonb94c96230502(const FMetaHumanCharacterPaletteItem& Item)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [&Key]
321 Возвращает Item.GetItemKey() == Key
```

<a id="sym-494183"></a>

## UMetaHumanCharacterPalette::TryFindItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 325 · function

```
bool UMetaHumanCharacterPalette::TryFindItem(const FMetaHumanPaletteItemKey & Key,FMetaHumanCharacterPaletteItem & OutItem) const
```

AST · строки 325–340

```
327 Объявляет — const FMetaHumanCharacterPaletteItem* FoundItem = Items.FindByPredicate([&Key](const FMetaHumanCharacterPaletteItem& Item) { return Item.GetItemKey() == Key; });
332 Если (FoundItem == nullptr)
335   Возвращает false
338 Записывает в OutItem значение *FoundItem
339 Возвращает true
```

<a id="sym-494184"></a>

## UMetaHumanCharacterPalette::TryFindItem::__anonb94c96230602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 328 · function

```
UMetaHumanCharacterPalette::TryFindItem::__anonb94c96230602(const FMetaHumanCharacterPaletteItem& Item)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [&Key]
329 Возвращает Item.GetItemKey() == Key
```

<a id="sym-494185"></a>

## UMetaHumanCharacterPalette::TryResolveItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 342 · function

```
bool UMetaHumanCharacterPalette::TryResolveItem(const FMetaHumanPaletteItemPath & ItemPath,const UMetaHumanCharacterPalette * & OutContainingPalette,FMetaHumanCharacterPaletteItem & OutItem) const
```

AST · строки 342–367

```
344 Записывает в OutContainingPalette значение nullptr
345 Записывает в OutItem значение FMetaHumanCharacterPaletteItem()
347 Если (ItemPath.IsEmpty())
349   Возвращает false
352 Если (ItemPath.GetNumPathEntries() > 1)
355   Вызывает unimplemented()
356   Возвращает false
359 Объявляет — const FMetaHumanPaletteItemKey ItemKey = ItemPath.GetPathEntry(0);
360 Если (!TryFindItem(ItemKey, OutItem))
362   Возвращает false
365 Записывает в OutContainingPalette значение this
366 Возвращает true
```

<a id="sym-494186"></a>

## UMetaHumanCharacterPalette::TryResolvePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 369 · function

```
bool UMetaHumanCharacterPalette::TryResolvePipeline(const FMetaHumanPaletteItemPath & ItemPath,const UMetaHumanCharacterPipeline * & OutPipeline) const
```

AST · строки 369–412

```
371 Записывает в OutPipeline значение nullptr
373 Если (ItemPath.IsEmpty())
375   Записывает в OutPipeline значение GetPalettePipeline()
376   Возвращает OutPipeline != nullptr
379 Объявляет — const UMetaHumanCharacterPalette* ContainingPalette = nullptr;
380 Объявляет — FMetaHumanCharacterPaletteItem Item;
381 Если (!TryResolveItem(ItemPath, ContainingPalette, Item))
383   Возвращает false
386 Если (!Item.WardrobeItem)
388   Возвращает false
391 Записывает в OutPipeline значение Item.WardrobeItem->GetPipeline()
398 Ветка препроцессора — #if WITH_EDITORONLY_DATA
399   Если (OutPipeline == nullptr)
401     Если (const UMetaHumanCollectionPipeline* CollectionPipeline = Cast<UMetaHumanCollectionPipeline>(GetPalettePipeline()))
403       Если (UObject* PrincipalAsset = Item.LoadPrincipalAssetSynchronous())
405         Записывает в OutPipeline значение CollectionPipeline->GetFallbackItemPipelineForAssetType(PrincipalAsset->GetClass())
411 Возвращает OutPipeline != nullptr
```

<a id="sym-494187"></a>

## UMetaHumanCharacterPalette::TryResolveItemPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 414 · function

```
bool UMetaHumanCharacterPalette::TryResolveItemPipeline(const FMetaHumanPaletteItemPath & ItemPath,const UMetaHumanItemPipeline * & OutPipeline) const
```

AST · строки 414–424

```
416 Объявляет — const UMetaHumanCharacterPipeline* CharacterPipeline = nullptr;
417 Если (!TryResolvePipeline(ItemPath, CharacterPipeline))
419   Возвращает false
422 Записывает в OutPipeline значение Cast<UMetaHumanItemPipeline>(CharacterPipeline)
423 Возвращает OutPipeline != nullptr
```

<a id="sym-494188"></a>

## UMetaHumanCharacterPalette::CopyContentsFromPalette

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 427 · function

```
void UMetaHumanCharacterPalette::CopyContentsFromPalette(TNotNull<const UMetaHumanCharacterPalette * > Other)
```

AST · строки 427–443

```
429 Вызывает Items.Reset()
431 Перебор — for (const FMetaHumanCharacterPaletteItem& OtherItem : Other->Items)
433   Объявляет — FMetaHumanCharacterPaletteItem& CopiedItem = Items.Add_GetRef(OtherItem);
434   Если (CopiedItem.WardrobeItem && !CopiedItem.WardrobeItem->IsExternal())
438     Записывает в CopiedItem.WardrobeItem значение DuplicateObject<UMetaHumanWardrobeItem>(CopiedItem.WardrobeItem, this)
442 Вызывает OnItemsModified()
```

<a id="sym-494189"></a>

## UMetaHumanCharacterPalette::OnItemsModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 445 · function

```
void UMetaHumanCharacterPalette::OnItemsModified()
```

AST · строки 445–448

```
446 Пустое тело функции.
```

<a id="sym-494190"></a>

## UMetaHumanCharacterPalette::AddItemFromKnownCompatibleWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 450 · function

```
void UMetaHumanCharacterPalette::AddItemFromKnownCompatibleWardrobeItem(FName SlotName,TNotNull<UMetaHumanWardrobeItem * > WardrobeItem,FMetaHumanPaletteItemKey & OutNewItemKey)
```

AST · строки 450–469

```
452 Вызывает check(WardrobeItem->PrincipalAsset.IsValid())
454 Вызывает OutNewItemKey.Reset()
456 Объявляет — TSharedRef<FMetaHumanCharacterPaletteItem> NewItem = MakeShared<FMetaHumanCharacterPaletteItem>();
457 Записывает в NewItem->WardrobeItem значение WardrobeItem
458 Записывает в NewItem->SlotName значение SlotName
461 Записывает в NewItem->Variation значение GenerateUniqueVariationName(NewItem->GetItemKey())
463 Записывает в NewItem->DisplayName значение NewItem->GetOrGenerateDisplayName()
466 Вызывает verify(TryAddItem(NewItem.Get()))
468 Записывает в OutNewItemKey значение NewItem->GetItemKey()
```

<a id="sym-494191"></a>

## UMetaHumanCharacterPalette::TryImportWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPalette.cpp, строка 471 · function

```
bool UMetaHumanCharacterPalette::TryImportWardrobeItem(FName SlotName,TNotNull<const UMetaHumanWardrobeItem * > SourceWardrobeItem,FMetaHumanPaletteItemKey & OutNewItemKey)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 471–474

```
473 Возвращает false
```

<a id="sym-494192"></a>

## FMetaHumanCharacterPaletteItem::GetItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPaletteItem.cpp, строка 8 · function

```
FMetaHumanPaletteItemKey FMetaHumanCharacterPaletteItem::GetItemKey() const
```

AST · строки 8–29

```
12 Если (!WardrobeItem)
14   Возвращает FMetaHumanPaletteItemKey()
21 Если (WardrobeItem->IsExternal())
23   Возвращает FMetaHumanPaletteItemKey::FromExternalWardrobeItem(TSoftObjectPtr<UMetaHumanWardrobeItem>(WardrobeItem), Variation)
25 Иначе
27   Возвращает FMetaHumanPaletteItemKey::FromPrincipalAsset(TSoftObjectPtr<UObject>(WardrobeItem->PrincipalAsset.ToSoftObjectPath()), Variation)
```

<a id="sym-494193"></a>

## FMetaHumanCharacterPaletteItem::GetOrGenerateDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPaletteItem.cpp, строка 31 · function

```
FText FMetaHumanCharacterPaletteItem::GetOrGenerateDisplayName() const
```

AST · строки 31–79

```
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
34   Если (!DisplayName.IsEmpty())
36     Возвращает DisplayName
40 Если (!WardrobeItem)
42   Возвращает NSLOCTEXT("MetaHumanCharacterPalette", "NullPaletteItemDisplayName", "(Empty Item)")
45 Объявляет — FString BaseName = WardrobeItem->PrincipalAsset.GetAssetName();
46 Если (BaseName.IsEmpty())
48   Записывает в BaseName значение WardrobeItem->GetName()
51 Если (Variation == NAME_None)
53   Возвращает FText::FromString(BaseName)
56 Объявляет — FString VariationString;
57 Если (Variation.GetComparisonIndex() == FName(NAME_None).GetComparisonIndex())
63   Записывает в VariationString значение LexToString(Variation.GetNumber())
65 Иначе
65   Если (Variation.GetNumber() == NAME_NO_NUMBER)
68     Записывает в VariationString значение Variation.GetPlainNameString()
70   Иначе
75     Записывает в VariationString значение FString::Format(TEXT("{0} {1}"), { Variation.GetPlainNameString(), Variation.GetNumber() })
78 Возвращает FText::FromString(FString::Format(TEXT("{0} ({1})"), { BaseName, VariationString }))
```

<a id="sym-494194"></a>

## FMetaHumanCharacterPaletteItem::LoadPrincipalAssetSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPaletteItem.cpp, строка 83 · function

```
UObject * FMetaHumanCharacterPaletteItem::LoadPrincipalAssetSynchronous() const
```

AST · строки 83–86

```
85 Возвращает WardrobeItem ? WardrobeItem->PrincipalAsset.LoadSynchronous() : nullptr
```

<a id="sym-494195"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPaletteLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanCharacterPalette,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-494196"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPaletteModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanCharacterPalette)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-494197"></a>

## IMPLEMENT_MODULE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPaletteModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MetaHumanCharacterPalette)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-494198"></a>

## UMetaHumanCharacterPaletteProjectSettings::UMetaHumanCharacterPaletteProjectSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPaletteProjectSettings.cpp, строка 6 · function

```
UMetaHumanCharacterPaletteProjectSettings::UMetaHumanCharacterPaletteProjectSettings()
```

AST · строки 6–19

```
8 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10   Вызывает DefaultCharacterLegacyPipelines.Add(EMetaHumanQualityLevel::Cinematic)
11   Вызывает DefaultCharacterLegacyPipelines.Add(EMetaHumanQualityLevel::High)
12   Вызывает DefaultCharacterLegacyPipelines.Add(EMetaHumanQualityLevel::Medium)
13   Вызывает DefaultCharacterLegacyPipelines.Add(EMetaHumanQualityLevel::Low)
15   Вызывает DefaultCharacterUEFNPipelines.Add(EMetaHumanQualityLevel::High)
16   Вызывает DefaultCharacterUEFNPipelines.Add(EMetaHumanQualityLevel::Medium)
17   Вызывает DefaultCharacterUEFNPipelines.Add(EMetaHumanQualityLevel::Low)
```

<a id="sym-494199"></a>

## UMetaHumanCharacterPipeline::SetInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPipeline.cpp, строка 7 · function

```
void UMetaHumanCharacterPipeline::SetInstanceParameters(const FInstancedStruct & ParameterContext,const FInstancedPropertyBag & Parameters) const
```

AST · строки 7–12

```
8 Пустое тело функции.
```

<a id="sym-494200"></a>

## UMetaHumanCharacterPipeline::FilterPinnedSlotSelectionsToItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPipeline.cpp, строка 14 · function

```
TArrayView<const FMetaHumanPinnedSlotSelection> UMetaHumanCharacterPipeline::FilterPinnedSlotSelectionsToItem(TArrayView<const FMetaHumanPinnedSlotSelection> SlotSelections,const FMetaHumanPaletteItemPath & FilteredItem)
```

AST · строки 14–40

```
18 Объявляет — int32 StartIndex = SlotSelections.IndexOfByPredicate( [&FilteredItem](const FMetaHumanPinnedSlotSelection& Selection) { return Selection.Selection.GetSelectedItemPath().IsEqualOrChildPathOf(FilteredItem); });
24 Если (StartIndex == INDEX_NONE)
26   Возвращает TArrayView<const FMetaHumanPinnedSlotSelection>()
29 Объявляет — int32 EndIndex = SlotSelections.Num();
30 Цикл — for (int32 Index = StartIndex + 1; Index < SlotSelections.Num(); Index++)
32   Если (!SlotSelections[Index].Selection.GetSelectedItemPath().IsEqualOrChildPathOf(FilteredItem))
34     Записывает в EndIndex значение Index
35     Выходит из ближайшего цикла или switch — break;
39 Возвращает MakeArrayView(&SlotSelections[StartIndex], EndIndex - StartIndex)
```

<a id="sym-494201"></a>

## UMetaHumanCharacterPipeline::FilterPinnedSlotSelectionsToItem::__anon85e4702a0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPipeline.cpp, строка 20 · function

```
UMetaHumanCharacterPipeline::FilterPinnedSlotSelectionsToItem::__anon85e4702a0102(const FMetaHumanPinnedSlotSelection& Selection)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [&FilteredItem]
21 Возвращает Selection.Selection.GetSelectedItemPath().IsEqualOrChildPathOf(FilteredItem)
```

<a id="sym-494202"></a>

## UMetaHumanCharacterPipeline::FilterItemPaths

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPipeline.cpp, строка 42 · function

```
TArrayView<const FMetaHumanPaletteItemPath> UMetaHumanCharacterPipeline::FilterItemPaths(TArrayView<const FMetaHumanPaletteItemPath> ItemPaths,const FMetaHumanPaletteItemPath & FilteredItem)
```

AST · строки 42–68

```
46 Объявляет — int32 StartIndex = ItemPaths.IndexOfByPredicate( [&FilteredItem](const FMetaHumanPaletteItemPath& ItemPath) { return ItemPath.IsEqualOrChildPathOf(FilteredItem); });
52 Если (StartIndex == INDEX_NONE)
54   Возвращает TArrayView<const FMetaHumanPaletteItemPath>()
57 Объявляет — int32 EndIndex = ItemPaths.Num();
58 Цикл — for (int32 Index = StartIndex + 1; Index < ItemPaths.Num(); Index++)
60   Если (!ItemPaths[Index].IsEqualOrChildPathOf(FilteredItem))
62     Записывает в EndIndex значение Index
63     Выходит из ближайшего цикла или switch — break;
67 Возвращает MakeArrayView(&ItemPaths[StartIndex], EndIndex - StartIndex)
```

<a id="sym-494203"></a>

## UMetaHumanCharacterPipeline::FilterItemPaths::__anon85e4702a0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPipeline.cpp, строка 48 · function

```
UMetaHumanCharacterPipeline::FilterItemPaths::__anon85e4702a0202(const FMetaHumanPaletteItemPath& ItemPath)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [&FilteredItem]
49 Возвращает ItemPath.IsEqualOrChildPathOf(FilteredItem)
```

<a id="sym-494204"></a>

## FMetaHumanCharacterPipelineSlot::IsVirtual

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPipelineSpecification.cpp, строка 13 · function

```
bool FMetaHumanCharacterPipelineSlot::IsVirtual() const
```

Результат определяет оператор != для левого операнда TargetSlot и правого операнда NAME_None.

AST · строки 13–16

```
15 Возвращает TargetSlot != NAME_None
```

<a id="sym-494205"></a>

## UMetaHumanCharacterPipelineSpecification::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPipelineSpecification.cpp, строка 18 · function

```
bool UMetaHumanCharacterPipelineSpecification::IsValid() const
```

AST · строки 18–117

```
21 Объявляет — TSet<FName> AcyclicSlots;
22 Вызывает AcyclicSlots.Reserve(Slots.Num())
24 Перебор — for (const TPair<FName, FMetaHumanCharacterPipelineSlot>& Slot : Slots)
26   Если (Slot.Key == NAME_None)
29     Возвращает false
32   Если (!Slot.Value.bAllowsMultipleSelection)
36     Объявляет — bool bFoundVirtualSlot = false;
37     Перебор — for (const TPair<FName, FMetaHumanCharacterPipelineSlot>& OtherSlot : Slots)
39       Если (OtherSlot.Key == Slot.Key)
42         Переходит к следующей итерации — continue;
45       Если (OtherSlot.Value.TargetSlot == Slot.Key)
47         Если (bFoundVirtualSlot)
52           Возвращает false
56         Записывает в bFoundVirtualSlot значение true
61   Если (Slot.Value.TargetSlot != NAME_None)
63     Объявляет — const FMetaHumanCharacterPipelineSlot* FoundTargetSlot = Slots.Find(Slot.Value.TargetSlot);
64     Если (!FoundTargetSlot)
66       Возвращает false
72     Если (Slot.Value.bAllowsMultipleSelection && !FoundTargetSlot->bAllowsMultipleSelection)
75       Возвращает false
80     Объявляет — TSet<FName, DefaultKeyFuncs<FName>, TInlineSetAllocator<8>> VisitedSlots;
82     Объявляет — FName CurrentSlotName = Slot.Key;
83     Объявляет — const FMetaHumanCharacterPipelineSlot* CurrentSlot = &Slot.Value;
85     Цикл с условием — while (CurrentSlot->IsVirtual())
87       Если (AcyclicSlots.Contains(CurrentSlotName))
90         Выходит из ближайшего цикла или switch — break;
93       Если (VisitedSlots.Contains(CurrentSlotName))
96         Возвращает false
99       Вызывает VisitedSlots.Add(CurrentSlotName)
101       Записывает в CurrentSlotName значение CurrentSlot->TargetSlot
102       Записывает в CurrentSlot значение Slots.Find(CurrentSlot->TargetSlot)
104       Если (!CurrentSlot)
107         Возвращает false
111     Вызывает AcyclicSlots.Append(VisitedSlots)
116 Возвращает true
```

<a id="sym-494206"></a>

## UMetaHumanCharacterPipelineSpecification::ResolveRealSlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCharacterPipelineSpecification.cpp, строка 119 · function

```
TOptional<FName> UMetaHumanCharacterPipelineSpecification::ResolveRealSlotName(FName SlotName) const
```

AST · строки 119–144

```
121 Объявляет — FName CurrentSlotName = SlotName;
122 Объявляет — const FMetaHumanCharacterPipelineSlot* CurrentSlot;
127 Цикл с условием — while (true)
129   Записывает в CurrentSlot значение Slots.Find(CurrentSlotName)
130   Если (!CurrentSlot)
133     Возвращает TOptional<FName>()
136   Если (!CurrentSlot->IsVirtual())
139     Возвращает CurrentSlotName
142   Записывает в CurrentSlotName значение CurrentSlot->TargetSlot
```

<a id="sym-494207"></a>

## FMetaHumanCollectionBuiltData::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 22 · function

```
bool FMetaHumanCollectionBuiltData::IsValid() const
```

AST · строки 22–25

```
24 Возвращает PaletteBuiltData.ItemBuiltData.View().SortedElements.Num() > 0
```

<a id="sym-494208"></a>

## UMetaHumanCollection::UMetaHumanCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 27 · function

```
UMetaHumanCollection::UMetaHumanCollection()
```

AST · строки 27–35

```
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Записывает в DefaultInstance значение CreateDefaultSubobject<UMetaHumanInstance>(TEXT("DefaultInstance"))
32   Вызывает DefaultInstance->SetFlags(RF_Public)
33   Вызывает DefaultInstance->SetMetaHumanCollection(this)
```

<a id="sym-494209"></a>

## UMetaHumanCollection::SetQuality

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 38 · function

```
void UMetaHumanCollection::SetQuality(EMetaHumanCharacterPaletteBuildQuality InQuality)
```

AST · строки 38–48

```
40 Если (Quality == InQuality)
43   Завершает вызов без значения
46 Вызывает ClearBuiltData()
47 Записывает в Quality значение InQuality
```

<a id="sym-494210"></a>

## UMetaHumanCollection::Build

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 50 · function

```
void UMetaHumanCollection::Build(const FInstancedStruct & BuildInput,const FOnBuildComplete & OnComplete,const TArray<FMetaHumanPinnedSlotSelection> & PinnedSlotSelections,const TArray<FMetaHumanPaletteItemPath> & ItemsToExclude)
```

AST с фрагментами · строки 50–273

```
56 Если (!Pipeline || !Pipeline->GetEditorPipeline())
59   Вызывает OnComplete.ExecuteIfBound(EMetaHumanBuildStatus::Failed)
60   Завершает вызов без значения
69 Объявляет — TSet<FMetaHumanPaletteItemKey> SeenItemKeys;
70 Вызывает SeenItemKeys.Reserve(Items.Num())
72 Перебор — for (FMetaHumanCharacterPaletteItem& Item : Items)
74   Объявляет — FMetaHumanPaletteItemKey ItemKey = Item.GetItemKey();
75   Если (ItemKey.IsNull())
78     Переходит к следующей итерации — continue;
81   Если (SeenItemKeys.Contains(ItemKey))
83     Объявляет — const FName NewVariation = GenerateUniqueVariationName(ItemKey);
85     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Warning, "Collection '{Collection}' contained duplicate item key '{Key}'. Reassigning Variation to '{Variation}' to restore uniqueness before building.", GetPathName(), ItemKey.ToDebugString(), NewVariation.ToString())
89     Записывает в Item.Variation значение NewVariation
90     Записывает в ItemKey значение Item.GetItemKey()
93   Вызывает SeenItemKeys.Add(ItemKey)
99 Объявляет — UMetaHumanCollectionEditorPipeline* MutableEditorPipeline = Pipeline->GetMutableEditorPipeline();
100 Если (!MutableEditorPipeline || !MutableEditorPipeline->ValidateCollection(this))
103   Вызывает OnComplete.ExecuteIfBound(EMetaHumanBuildStatus::Failed)
104   Завершает вызов без значения
108 Объявляет — TArray<FMetaHumanPaletteItemPath> LocalItemsToExclude;
109 Вызывает LocalItemsToExclude.Reserve(ItemsToExclude.Num())
115 Цикл — for (int32 Index = 0; Index < PinnedSlotSelections.Num(); Index++)
117   Объявляет — const FMetaHumanPinnedSlotSelection& PinnedSelection = PinnedSlotSelections[Index];
118   Если (PinnedSelection.Selection.SlotName == NAME_None)
120     Вызывает OnComplete.ExecuteIfBound(EMetaHumanBuildStatus::Failed)
121     Завершает вызов без значения
126   Объявляет — bool bAlreadyProcessed = false;
127   Цикл — for (int32 CompareIndex = Index - 1; CompareIndex >= 0; CompareIndex--)
129     Объявляет — const FMetaHumanPinnedSlotSelection& CompareSelection = PinnedSlotSelections[CompareIndex];
130     Если (CompareSelection.Selection.ParentItemPath == PinnedSelection.Selection.ParentItemPath && CompareSelection.Selection.SlotName == PinnedSelection.Selection.SlotName)
133       Записывает в bAlreadyProcessed значение true
134       Выходит из ближайшего цикла или switch — break;
138   Если (bAlreadyProcessed)
140     Переходит к следующей итерации — continue;
144   Объявляет — const UMetaHumanCharacterPalette* ContainingPalette = nullptr;
146   Если (PinnedSelection.Selection.ParentItemPath.IsEmpty())
148     Записывает в ContainingPalette значение this
150   Иначе
153     Вызывает OnComplete.ExecuteIfBound(EMetaHumanBuildStatus::Failed)
154     Завершает вызов без значения
158   Перебор — for (const FMetaHumanCharacterPaletteItem& Item : ContainingPalette->GetItems())
160     Если (Item.SlotName != PinnedSelection.Selection.SlotName)
162       Переходит к следующей итерации — continue;
165     Объявляет — const FMetaHumanPaletteItemKey ItemKey = Item.GetItemKey();
167     Если (!PinnedSlotSelections.ContainsByPredicate( [&ItemKey, &PinnedSelection](const FMetaHumanPinnedSlotSelection& OtherPinnedSelection) { return OtherPinnedSelection.Selection.ParentItemPath == PinnedSelection.Selection.ParentItemPath && OtherPinnedSelection.Selection.SlotName == PinnedSelection.Selection.SlotName && OtherPinnedSelection.Selection.SelectedItem == ItemKey; }))
179       Вызывает LocalItemsToExclude.Emplace(PinnedSelection.Selection.ParentItemPath, ItemKey)
185 Если (LocalItemsToExclude.Num() > 0)
187   Перебор — for (const FMetaHumanPaletteItemPath& Item : ItemsToExclude)
189     Вызывает LocalItemsToExclude.AddUnique(Item)
192 Иначе
194   Записывает в LocalItemsToExclude значение ItemsToExclude
197 Вызывает LocalItemsToExclude.Sort()
199 Объявляет — TArray<FMetaHumanPinnedSlotSelection> SortedPinnedSlotSelections = PinnedSlotSelections;
200 Вызывает SortedPinnedSlotSelections.Sort([](const FMetaHumanPinnedSlotSelection& A, const FMetaHumanPinnedSlotSelection& B) { return A.Selection < B.Selection; })
202 Объявляет — TOptional<EMetaHumanBuildStatus> BuildStatus;
204 Объявляет — const UMetaHumanCollectionEditorPipeline::FBuildCollectionParams Params { .Collection = this, .OuterForGeneratedAssets = this, .SortedPinnedSlotSelections = SortedPinnedSlotSelections, .SortedItemsToExclude = LocalItemsToExclude, .BuildInput = BuildInput, };
213 Объявляет — const UMetaHumanCollectionEditorPipeline::FOnBuildComplete OnBuildCollectionComplete = UMetaHumanCollectionEditorPipeline::FOnBuildComplete::CreateWeakLambda( this, [this, OnComplete, SortedPinnedSlotSelections, &BuildStatus](EMetaHumanBuildStatus Status, TSharedPtr<FMetaHumanCollectionBuiltData> InBuiltData) { if (InBuiltData.IsValid()) { // Note that SortedPinnedSlotSelections may reference UObjects, but is not // visible to the GC while stored in the lambda capture. This will need to be // addressed when we make building properly async. InBuiltData->SortedPinnedSlotSelections = SortedPinnedSlotSelections; BuiltData = MoveTemp(*InBuiltData); bIsUnpacked = false; // Clear out any old built data objects by marking them transient UE::MetaHuman::UnpackUtilities::MarkUnreferencedSubobjectsAsTransient(this); MarkPackageDirty(); } OnComplete.ExecuteIfBound(Status); if (Status == EMetaHumanBuildStatus::Succeeded) { // Notify any in-memory MetaHuman Instances that reference this Collection that // their assembly output is now stale. // // Done before broadcasting delegates so that dependent Instances are in a safe // state before the delegate listeners have the chance to look at them. for (TObjectIterator<UMetaHumanInstance> It; It; ++It) { UMetaHumanInstance* const Instance = *It; if (!Instance || Instance->HasAnyFlags(RF_ClassDefaultObject) || Instance->GetMetaHumanCollection() != this) { continue; } Instance->ClearAssemblyOutput(); Instance->NotifyAssemblyOutputInvalidated(); } PRAGMA_DISABLE_DEPRECATION_WARNINGS OnPaletteBuilt.Broadcast(Quality); PRAGMA_ENABLE_DEPRECATION_WARNINGS OnCollectionBuilt.Broadcast(); } BuildStatus = Status; });
266 Вызывает Pipeline->GetEditorPipeline()->BuildCollection(Params, OnBuildCollectionComplete)
272 Вызывает check(BuildStatus.IsSet())
```

<a id="sym-494211"></a>

## UMetaHumanCollection::Build::__anond8bbacd30102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 169 · function

```
UMetaHumanCollection::Build::__anond8bbacd30102(const FMetaHumanPinnedSlotSelection& OtherPinnedSelection)
```

Лямбда AST · строки 169–173

```
168 Захват лямбды — [&ItemKey, &PinnedSelection]
170 Возвращает OtherPinnedSelection.Selection.ParentItemPath == PinnedSelection.Selection.ParentItemPath && OtherPinnedSelection.Selection.SlotName == PinnedSelection.Selection.SlotName && OtherPinnedSelection.Selection.SelectedItem == ItemKey
```

<a id="sym-494212"></a>

## UMetaHumanCollection::Build::__anond8bbacd30202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 200 · function

```
UMetaHumanCollection::Build::__anond8bbacd30202(const FMetaHumanPinnedSlotSelection& A, const FMetaHumanPinnedSlotSelection& B)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — []
200 Возвращает A.Selection < B.Selection
```

<a id="sym-494213"></a>

## UMetaHumanCollection::Build::__anond8bbacd30302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 216 · function

```
UMetaHumanCollection::Build::__anond8bbacd30302(EMetaHumanBuildStatus Status, TSharedPtr<FMetaHumanCollectionBuiltData> InBuiltData)
```

Лямбда AST с фрагментами · строки 216–264

```
215 Захват лямбды — [this, OnComplete, SortedPinnedSlotSelections, &BuildStatus]
217 Если (InBuiltData.IsValid())
222   Записывает в InBuiltData->SortedPinnedSlotSelections значение SortedPinnedSlotSelections
224   Записывает в BuiltData значение MoveTemp(*InBuiltData)
225   Записывает в bIsUnpacked значение false
228   Вызывает UE::MetaHuman::UnpackUtilities::MarkUnreferencedSubobjectsAsTransient(this)
230   Вызывает MarkPackageDirty()
233 Вызывает OnComplete.ExecuteIfBound(Status)
235 Если (Status == EMetaHumanBuildStatus::Succeeded)
242   Цикл — for (TObjectIterator<UMetaHumanInstance> It; It; ++It)
244     Объявляет — UMetaHumanInstance* const Instance = *It;
245     Если (!Instance || Instance->HasAnyFlags(RF_ClassDefaultObject) || Instance->GetMetaHumanCollection() != this)
249       Переходит к следующей итерации — continue;
252     Вызывает Instance->ClearAssemblyOutput()
253     Вызывает Instance->NotifyAssemblyOutputInvalidated()
256   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnPaletteBuilt.Broadcast(Quality);
258   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnCollectionBuilt.Broadcast();
263 Записывает в BuildStatus значение Status
```

<a id="sym-494214"></a>

## UMetaHumanCollection::Build

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 275 · function

```
void UMetaHumanCollection::Build(const FInstancedStruct & BuildInput,EMetaHumanCharacterPaletteBuildQuality InQuality,ITargetPlatform * TargetPlatform,const FOnBuildComplete & OnComplete,const TArray<FMetaHumanPinnedSlotSelection> & PinnedSlotSelections,const TArray<FMetaHumanPaletteItemPath> & ItemsToExclude)
```

Передаёт управление Build с аргументами BuildInput, OnComplete, PinnedSlotSelections, ItemsToExclude. Сам вызов записан как отдельная инструкция.

AST · строки 275–284

```
283 Вызывает Build(BuildInput, OnComplete, PinnedSlotSelections, ItemsToExclude)
```

<a id="sym-494215"></a>

## UMetaHumanCollection::ClearBuiltData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 286 · function

```
void UMetaHumanCollection::ClearBuiltData()
```

AST · строки 286–290

```
288 Записывает в BuiltData значение FMetaHumanCollectionBuiltData()
289 Записывает в bIsUnpacked значение false
```

<a id="sym-494216"></a>

## UMetaHumanCollection::RefreshBuildCacheGuid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 292 · function

```
void UMetaHumanCollection::RefreshBuildCacheGuid()
```

AST · строки 292–295

```
294 Записывает в BuildCacheGuid значение FGuid::NewGuid()
```

<a id="sym-494217"></a>

## UMetaHumanCollection::UnpackAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 297 · function

```
void UMetaHumanCollection::UnpackAssets(const FOnMetaHumanCharacterAssetsUnpacked & OnComplete)
```

AST · строки 297–340

```
299 Если (bIsUnpacked)
301   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to unpack assets from Collection {Collection}: Already unpacked", GetPathName())
303   Вызывает OnComplete.ExecuteIfBound(EMetaHumanCharacterAssetsUnpackResult::Failed)
304   Завершает вызов без значения
307 Если (!Pipeline || !Pipeline->GetEditorPipeline())
310   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to unpack assets from Collection {Collection}: No pipeline is set", GetPathName())
312   Вызывает OnComplete.ExecuteIfBound(EMetaHumanCharacterAssetsUnpackResult::Failed)
313   Завершает вызов без значения
321 Объявляет — FGlobalComponentReregisterContext ComponentReregisterContext;
323 Вызывает Pipeline->GetEditorPipeline()->UnpackCollectionAssets(this, BuiltData, UMetaHumanCharacterEditorPipeline::FOnUnpackComplete::CreateWeakLambda( this, [OnComplete, this](EMetaHumanBuildStatus Result) { if (Result == EMetaHumanBuildStatus::Failed) { UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to unpack assets from Collection {Collection}: Pipeline reported failure", GetPathName()); OnComplete.ExecuteIfBound(EMetaHumanCharacterAssetsUnpackResult::Failed); return; } bIsUnpacked = true; MarkPackageDirty(); OnComplete.ExecuteIfBound(EMetaHumanCharacterAssetsUnpackResult::Succeeded); }))
```

<a id="sym-494218"></a>

## UMetaHumanCollection::UnpackAssets::__anond8bbacd30402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 326 · function

```
UMetaHumanCollection::UnpackAssets::__anond8bbacd30402(EMetaHumanBuildStatus Result)
```

Лямбда AST · строки 326–339

```
325 Захват лямбды — [OnComplete, this]
327 Если (Result == EMetaHumanBuildStatus::Failed)
329   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to unpack assets from Collection {Collection}: Pipeline reported failure", GetPathName())
331   Вызывает OnComplete.ExecuteIfBound(EMetaHumanCharacterAssetsUnpackResult::Failed)
332   Завершает вызов без значения
335 Записывает в bIsUnpacked значение true
336 Вызывает MarkPackageDirty()
338 Вызывает OnComplete.ExecuteIfBound(EMetaHumanCharacterAssetsUnpackResult::Succeeded)
```

<a id="sym-494219"></a>

## UMetaHumanCollection::SetDefaultPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 342 · function

```
void UMetaHumanCollection::SetDefaultPipeline()
```

AST · строки 342–357

```
345 Объявляет — TSubclassOf<UMetaHumanCollectionPipeline> PipelineClass = GetDefault<UMetaHumanCharacterPaletteProjectSettings>()->DefaultCharacterPipelineClass.LoadSynchronous();
347 Если (PipelineClass)
349   Вызывает SetPipeline(NewObject<UMetaHumanCollectionPipeline>(this, PipelineClass))
351 Иначе
353   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to load DefaultCharacterPipelineClass: {DefaultClass}", GetDefault<UMetaHumanCharacterPaletteProjectSettings>()->DefaultCharacterPipelineClass.ToString())
```

<a id="sym-494220"></a>

## UMetaHumanCollection::SetPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 359 · function

```
void UMetaHumanCollection::SetPipeline(UMetaHumanCollectionPipeline * InPipeline)
```

AST · строки 359–377

```
361 Записывает в Pipeline значение InPipeline
369 Если (Pipeline && !Pipeline->GetEditorPipeline())
371   Вызывает Pipeline->SetDefaultEditorPipeline()
376 Вызывает OnPipelineChanged.Broadcast()
```

<a id="sym-494221"></a>

## UMetaHumanCollection::SetPipelineFromClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 379 · function

```
void UMetaHumanCollection::SetPipelineFromClass(TSubclassOf<UMetaHumanCollectionPipeline> InPipelineClass)
```

AST · строки 379–385

```
381 Если (InPipelineClass)
383   Вызывает SetPipeline(NewObject<UMetaHumanCollectionPipeline>(this, InPipelineClass))
```

<a id="sym-494222"></a>

## UMetaHumanCollection::GetEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 387 · function

```
const UMetaHumanCollectionEditorPipeline * UMetaHumanCollection::GetEditorPipeline() const
```

AST · строки 387–390

```
389 Возвращает Pipeline ? Pipeline->GetEditorPipeline() : nullptr
```

<a id="sym-494223"></a>

## UMetaHumanCollection::GetPaletteEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 392 · function

```
const UMetaHumanCharacterEditorPipeline * UMetaHumanCollection::GetPaletteEditorPipeline() const
```

Возвращает результат GetEditorPipeline без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает GetEditorPipeline()
```

<a id="sym-494224"></a>

## UMetaHumanCollection::TryRemoveItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 397 · function

```
bool UMetaHumanCollection::TryRemoveItem(const FMetaHumanPaletteItemKey & ExistingKey)
```

AST · строки 397–427

```
399 Если (!Super::TryRemoveItem(ExistingKey))
401   Возвращает false
410 Объявляет — const FMetaHumanPaletteItemPath ExistingItemPath(ExistingKey);
412 Объявляет — TArray<FMetaHumanPipelineSlotSelection> SelectionsToRemove;
413 Перебор — for (const FMetaHumanPipelineSlotSelectionData& SelectionData : DefaultInstance->GetSlotSelectionData())
415   Если (SelectionData.Selection.GetSelectedItemPath().IsEqualOrChildPathOf(ExistingItemPath))
417     Вызывает SelectionsToRemove.Add(SelectionData.Selection)
421 Перебор — for (const FMetaHumanPipelineSlotSelection& Selection : SelectionsToRemove)
423   Вызывает DefaultInstance->TryRemoveSlotSelection(Selection)
426 Возвращает true
```

<a id="sym-494225"></a>

## UMetaHumanCollection::TryImportWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 429 · function

```
bool UMetaHumanCollection::TryImportWardrobeItem(FName SlotName,TNotNull<const UMetaHumanWardrobeItem * > SourceWardrobeItem,FMetaHumanPaletteItemKey & OutNewItemKey)
```

AST · строки 429–467

```
431 Объявляет — UMetaHumanCollectionEditorPipeline* EditorPipeline = Pipeline ? Pipeline->GetMutableEditorPipeline() : nullptr;
432 Если (!EditorPipeline)
434   Возвращает false
437 Объявляет — FMetaHumanCharacterPaletteItem NewItem;
438 Если (!EditorPipeline->TryCreateItemForImport(this, SlotName, SourceWardrobeItem, NewItem))
440   Возвращает false
443 Если (!NewItem.WardrobeItem)
445   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "TryImportWardrobeItem: TryCreateItemForImport returned an item with no WardrobeItem")
446   Возвращает false
449 Если (NewItem.WardrobeItem->IsExternal())
451   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "TryImportWardrobeItem: TryCreateItemForImport returned an external WardrobeItem. Imported items must be internal, i.e. have the Collection as their Outer.")
453   Возвращает false
456 Записывает в NewItem.Variation значение GenerateUniqueVariationName(NewItem.GetItemKey())
457 Записывает в NewItem.DisplayName значение NewItem.GetOrGenerateDisplayName()
459 Если (!TryAddItem(NewItem))
461   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "TryImportWardrobeItem: Failed to add imported item to Collection")
462   Возвращает false
465 Записывает в OutNewItemKey значение NewItem.GetItemKey()
466 Возвращает true
```

<a id="sym-494226"></a>

## UMetaHumanCollection::CopyContentsFrom

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 469 · function

```
void UMetaHumanCollection::CopyContentsFrom(TNotNull<const UMetaHumanCollection * > Other)
```

AST · строки 469–492

```
471 Вызывает ClearBuiltData()
474 Вызывает Modify()
476 Вызывает CopyContentsFromPalette(Other)
479 Если (Other->GetPipeline())
481   Записывает в Pipeline значение DuplicateObject<UMetaHumanCollectionPipeline>(Other->GetPipeline(), this)
483 Иначе
485   Записывает в Pipeline значение nullptr
488 Вызывает DefaultInstance->CopyContentsFrom(Other->DefaultInstance)
489 Вызывает DefaultInstance->SetMetaHumanCollection(this)
491 Записывает в BuildCacheGuid значение Other->BuildCacheGuid
```

<a id="sym-494227"></a>

## UMetaHumanCollection::GetMutablePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 494 · function

```
UMetaHumanCollectionPipeline * UMetaHumanCollection::GetMutablePipeline()
```

AST · строки 494–497

```
496 Возвращает Pipeline
```

<a id="sym-494228"></a>

## UMetaHumanCollection::GetPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 501 · function

```
const UMetaHumanCollectionPipeline * UMetaHumanCollection::GetPipeline() const
```

AST · строки 501–504

```
503 Возвращает Pipeline
```

<a id="sym-494229"></a>

## UMetaHumanCollection::GetPalettePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 506 · function

```
const UMetaHumanCharacterPipeline * UMetaHumanCollection::GetPalettePipeline() const
```

Возвращает результат GetPipeline без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает GetPipeline()
```

<a id="sym-494230"></a>

## UMetaHumanCollection::GetBuiltData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 511 · function

```
const FMetaHumanCollectionBuiltData & UMetaHumanCollection::GetBuiltData() const
```

Границы Ctags · строки 511–514

```
513 Возвращает BuiltData
```

<a id="sym-494231"></a>

## UMetaHumanCollection::GetBuiltData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 516 · function

```
const FMetaHumanCollectionBuiltData & UMetaHumanCollection::GetBuiltData(EMetaHumanCharacterPaletteBuildQuality InQuality) const
```

Границы Ctags · строки 516–519

```
518 Возвращает BuiltData
```

<a id="sym-494232"></a>

## UMetaHumanCollection::GetQuality

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 521 · function

```
EMetaHumanCharacterPaletteBuildQuality UMetaHumanCollection::GetQuality() const
```

AST · строки 521–524

```
523 Возвращает Quality
```

<a id="sym-494233"></a>

## UMetaHumanCollection::GetDefaultInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 528 · function

```
TNotNull<const UMetaHumanInstance * > UMetaHumanCollection::GetDefaultInstance() const
```

AST · строки 528–531

```
530 Возвращает DefaultInstance
```

<a id="sym-494234"></a>

## UMetaHumanCollection::GetDisallowedPipelineClasses

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 533 · function

```
TArray<UClass * > UMetaHumanCollection::GetDisallowedPipelineClasses() const
```

AST · строки 533–549

```
535 Объявляет — static const FName MetaHumanCreatorOnlyTag(TEXT("MetaHumanCreatorOnly"));
537 Объявляет — TArray<UClass*> Disallowed;
538 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
540   Объявляет — UClass* Class = *ClassIt;
541   Если (Class->IsChildOf(UMetaHumanCollectionPipeline::StaticClass()) && Class->HasMetaData(MetaHumanCreatorOnlyTag))
544     Вызывает Disallowed.Add(Class)
548 Возвращает Disallowed
```

<a id="sym-494235"></a>

## UMetaHumanCollection::GetMutableDefaultInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 551 · function

```
TNotNull<UMetaHumanInstance * > UMetaHumanCollection::GetMutableDefaultInstance()
```

AST · строки 551–554

```
553 Возвращает DefaultInstance
```

<a id="sym-494236"></a>

## UMetaHumanCollection::PostInitProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 556 · function

```
void UMetaHumanCollection::PostInitProperties()
```

AST · строки 556–564

```
558 Вызывает Super::PostInitProperties()
560 Если (!IsTemplate())
562   Записывает в BuildCacheGuid значение FGuid::NewGuid()
```

<a id="sym-494237"></a>

## UMetaHumanCollection::PreSave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 566 · function

```
void UMetaHumanCollection::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 566–578

```
568 Если (Quality == EMetaHumanCharacterPaletteBuildQuality::Preview)
570   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "MetaHuman Collection {Name} is set to Preview quality. Preview quality Collections should not be saved or cooked.", GetPathName())
574   Вызывает ClearBuiltData()
577 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-494238"></a>

## UMetaHumanCollection::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 580 · function

```
void UMetaHumanCollection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 580–588

```
582 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
584 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaHumanCollection, Pipeline))
586   Вызывает SetPipeline(Pipeline)
```

<a id="sym-494239"></a>

## UMetaHumanCollection::PropagateVirtualSlotSelections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 592 · function

```
TArray<FMetaHumanPipelineSlotSelectionData> UMetaHumanCollection::PropagateVirtualSlotSelections(const TArray<FMetaHumanPipelineSlotSelectionData> & Selections) const
```

AST · строки 592–631

```
594 Объявляет — TArray<FMetaHumanPipelineSlotSelectionData> Result;
595 Вызывает Result.Reserve(Selections.Num())
597 Перебор — for (const FMetaHumanPipelineSlotSelectionData& SelectionData : Selections)
599   Объявляет — const UMetaHumanCharacterPalette* ContainingPalette = nullptr;
600   Объявляет — FMetaHumanCharacterPaletteItem Item;
601   Если (!TryResolveItem(SelectionData.Selection.GetSelectedItemPath(), ContainingPalette, Item))
604     Переходит к следующей итерации — continue;
607   Если (!Item.WardrobeItem || Item.WardrobeItem->PrincipalAsset.IsNull())
611     Переходит к следующей итерации — continue;
614   Объявляет — const UMetaHumanCharacterPipeline* ParentPipeline = ContainingPalette->GetPalettePipeline();
615   Объявляет — TNotNull<const UMetaHumanCharacterPipelineSpecification*> PipelineSpec = ParentPipeline->GetSpecification();
617   Объявляет — TOptional<FName> ResolvedSlotName = PipelineSpec->ResolveRealSlotName(SelectionData.Selection.SlotName);
618   Если (!ResolvedSlotName.IsSet())
620     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to resolve virtual slot {VirtualSlot} to a real slot on specification {PipelineSpec}", SelectionData.Selection.SlotName.ToString(), PipelineSpec->GetPathName())
623     Переходит к следующей итерации — continue;
626   Объявляет — FMetaHumanPipelineSlotSelectionData& NewSelection = Result.Add_GetRef(SelectionData);
627   Записывает в NewSelection.Selection.SlotName значение ResolvedSlotName.GetValue()
630 Возвращает Result
```

<a id="sym-494240"></a>

## UMetaHumanCollection::GetUnpackFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 635 · function

```
FString UMetaHumanCollection::GetUnpackFolder() const
```

AST · строки 635–664

```
637 Выбор ветви — switch (UnpackPathMode)
639   Ветка EMetaHumanCharacterUnpackPathMode::SubfolderNamedForPalette
641     Возвращает GetPackage()->GetName()
643   Ветка EMetaHumanCharacterUnpackPathMode::Relative
645     Объявляет — FString UnpackFolder = FPackageName::GetLongPackagePath(GetPackage()->GetName());
647     Если (UnpackFolderPath.Len() > 0)
649       Обновляет UnpackFolder операцией /= с UnpackFolderPath
652     Возвращает UnpackFolder
654   Ветка EMetaHumanCharacterUnpackPathMode::Absolute
656     Возвращает UnpackFolderPath
658   Ветка default
660     Вызывает checkNoEntry()
661     Возвращает FString(TEXT(""))
```

<a id="sym-494241"></a>

## UMetaHumanCollection::OnItemsModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollection.cpp, строка 669 · function

```
void UMetaHumanCollection::OnItemsModified()
```

Передаёт управление ClearBuiltData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 669–673

```
672 Вызывает ClearBuiltData()
```

<a id="sym-494242"></a>

## UE::MetaHuman::Private::GetInstanceParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 39 · function

```
bool UE::MetaHuman::Private::GetInstanceParam(const FMetaHumanCharacterInstanceParameter & InInstanceParam,ParamType & OutValue,PropertyBagGetFunc InGetFunc)
```

AST · строки 39–78

```
41 Если (!InInstanceParam.Instance.IsValid())
43   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "GetInstanceParam called with invalid instance")
44   Возвращает false
47 Объявляет — FInstancedPropertyBag PropertyBag = InInstanceParam.Instance->GetCurrentInstanceParametersForItem(InInstanceParam.ItemPath);
49 Если (!PropertyBag.IsValid())
51   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to find parameters for item '{Item}' in instance '{Instance}'", InInstanceParam.ItemPath.ToDebugString(), InInstanceParam.Instance->GetPathName())
56   Возвращает false
59 Объявляет — const TValueOrError<ParamType, EPropertyBagResult> Result = InGetFunc(PropertyBag, InInstanceParam.Name);
61 Если (Result.HasError())
63   Объявляет — const EPropertyBagResult Error = Result.GetError();
64   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to get '{Param}' of type '{Type}' for item '{Item}' in instance '{Instance}: {Error}'", InInstanceParam.Name.ToString(), UEnum::GetDisplayValueAsText(InInstanceParam.Type).ToString(), InInstanceParam.ItemPath.ToDebugString(), InInstanceParam.Instance->GetPathName(), UEnum::GetDisplayValueAsText(Error).ToString())
72   Возвращает false
75 Записывает в OutValue значение Result.GetValue()
77 Возвращает true
```

<a id="sym-494243"></a>

## UE::MetaHuman::Private::SetInstanceParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 89 · function

```
bool UE::MetaHuman::Private::SetInstanceParam(const FMetaHumanCharacterInstanceParameter & InInstanceParam,ParamType InValue,PropertyBagSetFunc InSetFunc)
```

AST · строки 89–127

```
91 Если (!InInstanceParam.Instance.IsValid())
93   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetInstanceParam called with invalid instance")
94   Возвращает false
97 Объявляет — FInstancedPropertyBag PropertyBag = InInstanceParam.Instance->GetCurrentInstanceParametersForItem(InInstanceParam.ItemPath);
99 Если (!PropertyBag.IsValid())
101   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to find parameters for item '{Item}' in instance '{Instance}'", InInstanceParam.ItemPath.ToDebugString(), InInstanceParam.Instance->GetPathName())
106   Возвращает false
109 Объявляет — const EPropertyBagResult Result = InSetFunc(PropertyBag, InInstanceParam.Name, InValue);
111 Если (Result != EPropertyBagResult::Success)
113   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to set '{Param}' of type '{Type}' for item '{Item}' in instance '{Instance}: {Error}'", InInstanceParam.Name.ToString(), UEnum::GetDisplayValueAsText(InInstanceParam.Type).ToString(), InInstanceParam.ItemPath.ToDebugString(), InInstanceParam.Instance->GetPathName(), UEnum::GetDisplayValueAsText(Result).ToString())
121   Возвращает false
124 Вызывает InInstanceParam.Instance->OverrideInstanceParameters(InInstanceParam.ItemPath, PropertyBag)
126 Возвращает true
```

<a id="sym-494244"></a>

## UE::MetaHuman::Private::GetObjectClassFromPropertyDesc

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 130 · function

```
UClass * UE::MetaHuman::Private::GetObjectClassFromPropertyDesc(const FPropertyBagPropertyDesc & PropertyDesc)
```

AST · строки 130–133

```
132 Возвращает Cast<UClass>(const_cast<UObject*>(PropertyDesc.ValueTypeObject.Get()))
```

<a id="sym-494245"></a>

## UMetaHumanPaletteKeyBlueprintLibrary::ReferencesSameAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 140 · function

```
bool UMetaHumanPaletteKeyBlueprintLibrary::ReferencesSameAsset(const FMetaHumanPaletteItemKey & InKey,const FMetaHumanPaletteItemKey & InOther)
```

Возвращает результат InKey.ReferencesSameAsset с аргументами InOther. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает InKey.ReferencesSameAsset(InOther)
```

<a id="sym-494246"></a>

## UMetaHumanPaletteKeyBlueprintLibrary::ToAssetNameString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 145 · function

```
FString UMetaHumanPaletteKeyBlueprintLibrary::ToAssetNameString(const FMetaHumanPaletteItemKey & InKey)
```

Возвращает результат InKey.ToAssetNameString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает InKey.ToAssetNameString()
```

<a id="sym-494247"></a>

## UMetaHumanPaletteKeyBlueprintLibrary::IsNull

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 150 · function

```
bool UMetaHumanPaletteKeyBlueprintLibrary::IsNull(const FMetaHumanPaletteItemKey & InKey)
```

Возвращает результат InKey.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает InKey.IsNull()
```

<a id="sym-494248"></a>

## UMetaHumanPaletteItemPathBlueprintLibrary::MakeItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 159 · function

```
FMetaHumanPaletteItemPath UMetaHumanPaletteItemPathBlueprintLibrary::MakeItemPath(const FMetaHumanPaletteItemKey & InItemKey)
```

AST · строки 159–162

```
161 Возвращает FMetaHumanPaletteItemPath{ InItemKey }
```

<a id="sym-494249"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetBoolInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 168 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetBoolInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,bool & OutValue)
```

AST · строки 168–172

```
170 Объявляет — using namespace UE::MetaHuman::Private;
171 Возвращает GetInstanceParam(InInstanceParam, OutValue, UE_PROJECTION_MEMBER(FInstancedPropertyBag, GetValueBool))
```

<a id="sym-494250"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetBoolInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 174 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetBoolInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,bool InValue)
```

AST · строки 174–178

```
176 Объявляет — using namespace UE::MetaHuman::Private;
177 Возвращает SetInstanceParam(InInstanceParam, InValue, UE_PROJECTION_MEMBER(FInstancedPropertyBag, SetValueBool))
```

<a id="sym-494251"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetFloatInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 180 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetFloatInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,float & OutValue)
```

AST · строки 180–184

```
182 Объявляет — using namespace UE::MetaHuman::Private;
183 Возвращает GetInstanceParam(InInstanceParam, OutValue, UE_PROJECTION_MEMBER(FInstancedPropertyBag, GetValueFloat))
```

<a id="sym-494252"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetFloatInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 186 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetFloatInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,float InValue)
```

AST · строки 186–190

```
188 Объявляет — using namespace UE::MetaHuman::Private;
189 Возвращает SetInstanceParam(InInstanceParam, InValue, UE_PROJECTION_MEMBER(FInstancedPropertyBag, SetValueFloat))
```

<a id="sym-494253"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetNameInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 192 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetNameInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,FName & OutValue)
```

AST · строки 192–196

```
194 Объявляет — using namespace UE::MetaHuman::Private;
195 Возвращает GetInstanceParam(InInstanceParam, OutValue, UE_PROJECTION_MEMBER(FInstancedPropertyBag, GetValueName))
```

<a id="sym-494254"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetNameInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 198 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetNameInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,FName InValue)
```

AST · строки 198–202

```
200 Объявляет — using namespace UE::MetaHuman::Private;
201 Возвращает SetInstanceParam(InInstanceParam, InValue, UE_PROJECTION_MEMBER(FInstancedPropertyBag, SetValueName))
```

<a id="sym-494255"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetStringInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 204 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetStringInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,FString & OutValue)
```

AST · строки 204–208

```
206 Объявляет — using namespace UE::MetaHuman::Private;
207 Возвращает GetInstanceParam(InInstanceParam, OutValue, UE_PROJECTION_MEMBER(FInstancedPropertyBag, GetValueString))
```

<a id="sym-494256"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetStringInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 210 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetStringInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,const FString & InValue)
```

AST · строки 210–214

```
212 Объявляет — using namespace UE::MetaHuman::Private;
213 Возвращает SetInstanceParam(InInstanceParam, InValue, UE_PROJECTION_MEMBER(FInstancedPropertyBag, SetValueString))
```

<a id="sym-494257"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetColorInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 216 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetColorInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,FLinearColor & OutColor)
```

AST · строки 216–239

```
218 Объявляет — using namespace UE::MetaHuman::Private;
223 Возвращает GetInstanceParam( InInstanceParam, OutColor, [](const FInstancedPropertyBag& Bag, const FName Name) -> TValueOrError<FLinearColor, EPropertyBagResult> { const TValueOrError<FLinearColor*, EPropertyBagResult> Result = Bag.GetValueStruct<FLinearColor>(Name); if (Result.HasError()) { return MakeError(Result.GetError()); } if (FLinearColor* ColorPtr = Result.GetValue()) { return MakeValue(*ColorPtr); } return MakeError(EPropertyBagResult::TypeMismatch); })
```

<a id="sym-494258"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetColorInstanceParameter::__anoncbb09dbd0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 227 · function

```
TValueOrError<FLinearColor,EPropertyBagResult> UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetColorInstanceParameter::__anoncbb09dbd0102(const FInstancedPropertyBag& Bag, const FName Name)
```

Лямбда AST · строки 227–238

```
226 Захват лямбды — []
228 Объявляет — const TValueOrError<FLinearColor*, EPropertyBagResult> Result = Bag.GetValueStruct<FLinearColor>(Name);
229 Если (Result.HasError())
231   Возвращает MakeError(Result.GetError())
233 Если (FLinearColor* ColorPtr = Result.GetValue())
235   Возвращает MakeValue(*ColorPtr)
237 Возвращает MakeError(EPropertyBagResult::TypeMismatch)
```

<a id="sym-494259"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetColorInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 241 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetColorInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,const FLinearColor & InColor)
```

AST с фрагментами · строки 241–245

```
243 Объявляет — using namespace UE::MetaHuman::Private;
244 Возвращает SetInstanceParam(InInstanceParam, InColor, UE_PROJECTION_MEMBER(FInstancedPropertyBag, template SetValueStruct<FLinearColor>))
```

<a id="sym-494260"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetObjectInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 247 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetObjectInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,UObject * & OutValue)
```

AST · строки 247–257

```
249 Объявляет — using namespace UE::MetaHuman::Private;
250 Возвращает GetInstanceParam( InInstanceParam, OutValue, [](const FInstancedPropertyBag& Bag, const FName Name) { return Bag.GetValueObject(Name); })
```

<a id="sym-494261"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetObjectInstanceParameter::__anoncbb09dbd0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 254 · function

```
UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetObjectInstanceParameter::__anoncbb09dbd0202(const FInstancedPropertyBag& Bag, const FName Name)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — []
255 Возвращает Bag.GetValueObject(Name)
```

<a id="sym-494262"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetObjectInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 259 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetObjectInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,UObject * InValue)
```

AST · строки 259–269

```
261 Объявляет — using namespace UE::MetaHuman::Private;
262 Возвращает SetInstanceParam( InInstanceParam, InValue, [](FInstancedPropertyBag& Bag, const FName Name, UObject* Value) { return Bag.SetValueObject(Name, Value); })
```

<a id="sym-494263"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetObjectInstanceParameter::__anoncbb09dbd0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 266 · function

```
UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetObjectInstanceParameter::__anoncbb09dbd0302(FInstancedPropertyBag& Bag, const FName Name, UObject* Value)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — []
267 Возвращает Bag.SetValueObject(Name, Value)
```

<a id="sym-494264"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetSoftObjectInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 271 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetSoftObjectInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,TSoftObjectPtr<UObject> & OutValue)
```

AST · строки 271–287

```
273 Объявляет — using namespace UE::MetaHuman::Private;
274 Объявляет — FSoftObjectPath Path;
275 Если (!GetInstanceParam( InInstanceParam, Path, [](const FInstancedPropertyBag& Bag, const FName Name) { return Bag.GetValueSoftPath(Name); }))
283   Возвращает false
285 Записывает в OutValue значение TSoftObjectPtr<UObject>(Path)
286 Возвращает true
```

<a id="sym-494265"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetSoftObjectInstanceParameter::__anoncbb09dbd0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 279 · function

```
UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetSoftObjectInstanceParameter::__anoncbb09dbd0402(const FInstancedPropertyBag& Bag, const FName Name)
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — []
280 Возвращает Bag.GetValueSoftPath(Name)
```

<a id="sym-494266"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetSoftObjectInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 289 · function

```
bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetSoftObjectInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,const TSoftObjectPtr<UObject> & InValue)
```

AST · строки 289–299

```
291 Объявляет — using namespace UE::MetaHuman::Private;
292 Возвращает SetInstanceParam( InInstanceParam, InValue.ToSoftObjectPath(), [](FInstancedPropertyBag& Bag, const FName Name, const FSoftObjectPath& Value) { return Bag.SetValueSoftPath(Name, Value); })
```

<a id="sym-494267"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetSoftObjectInstanceParameter::__anoncbb09dbd0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 296 · function

```
UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetSoftObjectInstanceParameter::__anoncbb09dbd0502(FInstancedPropertyBag& Bag, const FName Name, const FSoftObjectPath& Value)
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — []
297 Возвращает Bag.SetValueSoftPath(Name, Value)
```

<a id="sym-494268"></a>

## UMetaHumanPipelineSlotSelectionBlueprintLibrary::MakeSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 305 · function

```
FMetaHumanPipelineSlotSelection UMetaHumanPipelineSlotSelectionBlueprintLibrary::MakeSlotSelection(FName SlotName,const FMetaHumanPaletteItemKey & SelectedItem,FMetaHumanPaletteItemPath ParentItemPath)
```

Возвращает результат FMetaHumanPipelineSlotSelection с аргументами ParentItemPath, SlotName, SelectedItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает FMetaHumanPipelineSlotSelection(ParentItemPath, SlotName, SelectedItem)
```

<a id="sym-494269"></a>

## UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 310 · function

```
FMetaHumanPaletteItemPath UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedItemPath(const FMetaHumanPipelineSlotSelection & InSlotSelection)
```

Возвращает результат InSlotSelection.GetSelectedItemPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает InSlotSelection.GetSelectedItemPath()
```

<a id="sym-494270"></a>

## UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedSlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 315 · function

```
FName UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedSlotName(const FMetaHumanPipelineSlotSelection & InSlotSelection)
```

AST · строки 315–318

```
317 Возвращает InSlotSelection.SlotName
```

<a id="sym-494271"></a>

## UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 320 · function

```
FMetaHumanPaletteItemKey UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedItemKey(const FMetaHumanPipelineSlotSelection & InSlotSelection)
```

AST · строки 320–323

```
322 Возвращает InSlotSelection.SelectedItem
```

<a id="sym-494272"></a>

## UE::MetaHuman::Private::GetSpecForPalette

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 332 · function

```
const UMetaHumanCharacterPipelineSpecification * UE::MetaHuman::Private::GetSpecForPalette(UMetaHumanCharacterPalette * Palette)
```

AST · строки 332–346

```
334 Если (!Palette)
336   Возвращает nullptr
339 Объявляет — const UMetaHumanCharacterPipeline* Pipeline = Palette->GetPalettePipeline();
340 Если (!Pipeline)
342   Возвращает nullptr
345 Возвращает Pipeline->GetSpecification()
```

<a id="sym-494273"></a>

## UE::MetaHuman::Private::ItemKeyReferencesPrincipalAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 349 · function

```
bool UE::MetaHuman::Private::ItemKeyReferencesPrincipalAsset(const FMetaHumanPaletteItemKey & Key,const UObject * PrincipalAsset)
```

AST · строки 349–361

```
351 Если (Key.IsNull() || PrincipalAsset == nullptr || Key.ReferencesExternalWardrobeItem())
353   Возвращает false
355 Объявляет — FEditorOnlyAssetReference Ref;
356 Если (!Key.TryGetPrincipalAsset(Ref))
358   Возвращает false
360 Возвращает Ref.ToSoftObjectPath() == FSoftObjectPath(PrincipalAsset)
```

<a id="sym-494274"></a>

## UE::MetaHuman::Private::ItemKeyReferencesWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 363 · function

```
bool UE::MetaHuman::Private::ItemKeyReferencesWardrobeItem(const FMetaHumanPaletteItemKey & Key,const UMetaHumanWardrobeItem * WardrobeItem)
```

AST · строки 363–375

```
365 Если (Key.IsNull() || WardrobeItem == nullptr || !Key.ReferencesExternalWardrobeItem())
367   Возвращает false
369 Объявляет — FEditorOnlyAssetReference Ref;
370 Если (!Key.TryGetExternalWardrobeItem(Ref))
372   Возвращает false
374 Возвращает Ref.ToSoftObjectPath() == FSoftObjectPath(WardrobeItem)
```

<a id="sym-494275"></a>

## UMetaHumanCollectionBlueprintLibrary::GetPipelineSpecification

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 378 · function

```
UMetaHumanCharacterPipelineSpecification * UMetaHumanCollectionBlueprintLibrary::GetPipelineSpecification(UMetaHumanCharacterPalette * Palette)
```

AST · строки 378–382

```
380 Объявляет — using namespace UE::MetaHuman::Private;
381 Возвращает const_cast<UMetaHumanCharacterPipelineSpecification*>(GetSpecForPalette(Palette))
```

<a id="sym-494276"></a>

## UMetaHumanCollectionBlueprintLibrary::GetSlotNames

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 384 · function

```
TArray<FName> UMetaHumanCollectionBlueprintLibrary::GetSlotNames(UMetaHumanCharacterPalette * Palette)
```

AST · строки 384–397

```
386 Объявляет — using namespace UE::MetaHuman::Private;
387 Объявляет — TArray<FName> Result;
388 Если (const UMetaHumanCharacterPipelineSpecification* Spec = GetSpecForPalette(Palette))
390   Вызывает Result.Reserve(Spec->Slots.Num())
391   Перебор — for (const TPair<FName, FMetaHumanCharacterPipelineSlot>& Pair : Spec->Slots)
393     Вызывает Result.Add(Pair.Key)
396 Возвращает Result
```

<a id="sym-494277"></a>

## UMetaHumanCollectionBlueprintLibrary::GetAllItemKeys

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 399 · function

```
TArray<FMetaHumanPaletteItemKey> UMetaHumanCollectionBlueprintLibrary::GetAllItemKeys(UMetaHumanCharacterPalette * Palette)
```

AST · строки 399–414

```
401 Объявляет — TArray<FMetaHumanPaletteItemKey> Result;
402 Если (!Palette)
404   Возвращает Result
407 Объявляет — const TArray<FMetaHumanCharacterPaletteItem>& Items = Palette->GetItems();
408 Вызывает Result.Reserve(Items.Num())
409 Перебор — for (const FMetaHumanCharacterPaletteItem& Item : Items)
411   Вызывает Result.Add(Item.GetItemKey())
413 Возвращает Result
```

<a id="sym-494278"></a>

## UMetaHumanCollectionBlueprintLibrary::GetItemKeysForSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 416 · function

```
TArray<FMetaHumanPaletteItemKey> UMetaHumanCollectionBlueprintLibrary::GetItemKeysForSlot(UMetaHumanCharacterPalette * Palette,FName SlotName)
```

AST · строки 416–434

```
418 Объявляет — using namespace UE::MetaHuman::Private;
419 Объявляет — TArray<FMetaHumanPaletteItemKey> Result;
420 Если (!Palette)
422   Возвращает Result
425 Перебор — for (const FMetaHumanCharacterPaletteItem& Item : Palette->GetItems())
427   Если (Item.SlotName == SlotName)
429     Вызывает Result.Add(Item.GetItemKey())
433 Возвращает Result
```

<a id="sym-494279"></a>

## UMetaHumanCollectionBlueprintLibrary::GetItemKeysForPrincipalAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 436 · function

```
TArray<FMetaHumanPaletteItemKey> UMetaHumanCollectionBlueprintLibrary::GetItemKeysForPrincipalAsset(UMetaHumanCharacterPalette * Palette,UObject * PrincipalAsset)
```

AST · строки 436–455

```
438 Объявляет — using namespace UE::MetaHuman::Private;
439 Объявляет — TArray<FMetaHumanPaletteItemKey> Result;
440 Если (!Palette || !PrincipalAsset)
442   Возвращает Result
445 Перебор — for (const FMetaHumanCharacterPaletteItem& Item : Palette->GetItems())
447   Объявляет — const FMetaHumanPaletteItemKey Key = Item.GetItemKey();
448   Если (ItemKeyReferencesPrincipalAsset(Key, PrincipalAsset))
450     Вызывает Result.Add(Key)
454 Возвращает Result
```

<a id="sym-494280"></a>

## UMetaHumanCollectionBlueprintLibrary::GetItemKeysForWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 457 · function

```
TArray<FMetaHumanPaletteItemKey> UMetaHumanCollectionBlueprintLibrary::GetItemKeysForWardrobeItem(UMetaHumanCharacterPalette * Palette,UMetaHumanWardrobeItem * WardrobeItem)
```

AST · строки 457–476

```
459 Объявляет — using namespace UE::MetaHuman::Private;
460 Объявляет — TArray<FMetaHumanPaletteItemKey> Result;
461 Если (!Palette || !WardrobeItem)
463   Возвращает Result
466 Перебор — for (const FMetaHumanCharacterPaletteItem& Item : Palette->GetItems())
468   Объявляет — const FMetaHumanPaletteItemKey Key = Item.GetItemKey();
469   Если (ItemKeyReferencesWardrobeItem(Key, WardrobeItem))
471     Вызывает Result.Add(Key)
475 Возвращает Result
```

<a id="sym-494281"></a>

## UMetaHumanCollectionBlueprintLibrary::GetItemSlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 478 · function

```
FName UMetaHumanCollectionBlueprintLibrary::GetItemSlotName(UMetaHumanCharacterPalette * Palette,const FMetaHumanPaletteItemKey & ItemKey)
```

AST · строки 478–492

```
480 Если (!Palette)
482   Возвращает NAME_None
485 Объявляет — FMetaHumanCharacterPaletteItem FoundItem;
486 Если (Palette->TryFindItem(ItemKey, FoundItem))
488   Возвращает FoundItem.SlotName
491 Возвращает NAME_None
```

<a id="sym-494282"></a>

## UMetaHumanCollectionBlueprintLibrary::GetItemDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 495 · function

```
FText UMetaHumanCollectionBlueprintLibrary::GetItemDisplayName(UMetaHumanCharacterPalette * Palette,const FMetaHumanPaletteItemKey & ItemKey)
```

AST · строки 495–509

```
497 Если (!Palette)
499   Возвращает FText::GetEmpty()
502 Объявляет — FMetaHumanCharacterPaletteItem FoundItem;
503 Если (Palette->TryFindItem(ItemKey, FoundItem))
505   Возвращает FoundItem.GetOrGenerateDisplayName()
508 Возвращает FText::GetEmpty()
```

<a id="sym-494283"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::DuplicateMetaHumanInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 516 · function

```
UMetaHumanInstance * UMetaHumanCharacterInstanceBlueprintLibrary::DuplicateMetaHumanInstance(UMetaHumanInstance * Source,UObject * Outer)
```

AST · строки 516–528

```
518 Если (!Source)
520   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "DuplicateMetaHumanInstance called with a null source")
521   Возвращает nullptr
524 Объявляет — UObject* const NewOuter = Outer ? Outer : GetTransientPackage();
525 Объявляет — UMetaHumanInstance* const NewInstance = NewObject<UMetaHumanInstance>(NewOuter);
526 Вызывает NewInstance->CopyContentsFrom(Source)
527 Возвращает NewInstance
```

<a id="sym-494284"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::GetInstanceParametersForItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 530 · function

```
TArray<FMetaHumanCharacterInstanceParameter> UMetaHumanCharacterInstanceBlueprintLibrary::GetInstanceParametersForItem(UMetaHumanInstance * InInstance,const FMetaHumanPaletteItemPath & ItemPath)
```

AST · строки 530–588

```
532 Объявляет — using namespace UE::MetaHuman::Private;
534 Если (!InInstance)
536   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "GetInstanceParametersForItem called with an invalid instance")
537   Возвращает {}
540 Объявляет — FInstancedPropertyBag InstanceParametersBag = InInstance->GetCurrentInstanceParametersForItem(ItemPath);
542 Если (!InstanceParametersBag.IsValid())
544   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to find parameters for item '{Item}' in instance '{Instance}'", ItemPath.ToDebugString(), InInstance->GetPathName())
549   Возвращает {}
552 Объявляет — const UPropertyBag* PropertyBagStruct = InstanceParametersBag.GetPropertyBagStruct();
554 Объявляет — TArray<FMetaHumanCharacterInstanceParameter> InstanceParameters;
555 Вызывает InstanceParameters.Reserve(InstanceParametersBag.GetNumPropertiesInBag())
557 Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : PropertyBagStruct->GetPropertyDescs())
559   Выбор ветви — switch (PropertyDesc.ValueType)
561     Ветка EPropertyBagPropertyType::Bool
562     Ветка EPropertyBagPropertyType::Float
563     Ветка EPropertyBagPropertyType::Name
564     Ветка EPropertyBagPropertyType::String
565     Ветка EPropertyBagPropertyType::Struct
566     Ветка EPropertyBagPropertyType::Object
567     Ветка EPropertyBagPropertyType::SoftObject
568       Выходит из ближайшего цикла или switch — break;
569     Ветка default
570       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Warning, "Property '{Property}' of item '{Item}' is of an unsupported type. Make sure '{Type}' is defined in EMetaHumanCharacterInstanceParameterType", PropertyDesc.Name.ToString(), ItemPath.ToDebugString(), UEnum::GetDisplayValueAsText(PropertyDesc.ValueType).ToString())
576       Переходит к следующей итерации — continue;
579   Объявляет — FMetaHumanCharacterInstanceParameter& InstanceParam = InstanceParameters.AddDefaulted_GetRef();
580   Записывает в InstanceParam.Name значение PropertyDesc.Name
581   Записывает в InstanceParam.Type значение static_cast<EMetaHumanCharacterInstanceParameterType>(PropertyDesc.ValueType)
582   Записывает в InstanceParam.ItemPath значение ItemPath
583   Записывает в InstanceParam.Instance значение InInstance
584   Записывает в InstanceParam.ObjectClass значение GetObjectClassFromPropertyDesc(PropertyDesc)
587 Возвращает InstanceParameters
```

<a id="sym-494285"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::GetInstanceParameterItemPaths

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 590 · function

```
TArray<FMetaHumanPaletteItemPath> UMetaHumanCharacterInstanceBlueprintLibrary::GetInstanceParameterItemPaths(UMetaHumanInstance * InInstance)
```

AST · строки 590–609

```
592 Объявляет — TArray<FMetaHumanPaletteItemPath> Result;
593 Если (!InInstance)
595   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "GetInstanceParameterItemPaths called with an invalid instance")
596   Возвращает Result
599 Объявляет — const TMap<FMetaHumanPaletteItemPath, FInstancedPropertyBag> AssemblyParams = InInstance->GetAssemblyParameters();
600 Вызывает Result.Reserve(AssemblyParams.Num())
601 Перебор — for (const TPair<FMetaHumanPaletteItemPath, FInstancedPropertyBag>& Pair : AssemblyParams)
603   Если (Pair.Value.IsValid() && Pair.Value.GetNumPropertiesInBag() > 0)
605     Вызывает Result.Add(Pair.Key)
608 Возвращает Result
```

<a id="sym-494286"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::TryGetInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 611 · function

```
bool UMetaHumanCharacterInstanceBlueprintLibrary::TryGetInstanceParameter(UMetaHumanInstance * InInstance,const FMetaHumanPaletteItemPath & ItemPath,FName ParameterName,FMetaHumanCharacterInstanceParameter & OutParameter)
```

AST · строки 611–645

```
613 Объявляет — using namespace UE::MetaHuman::Private;
615 Записывает в OutParameter значение FMetaHumanCharacterInstanceParameter()
617 Если (!InInstance)
619   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "TryGetInstanceParameter called with an invalid instance")
620   Возвращает false
623 Объявляет — FInstancedPropertyBag PropertyBag = InInstance->GetCurrentInstanceParametersForItem(ItemPath);
624 Если (!PropertyBag.IsValid())
626   Возвращает false
629 Объявляет — const UPropertyBag* PropertyBagStruct = PropertyBag.GetPropertyBagStruct();
630 Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : PropertyBagStruct->GetPropertyDescs())
632   Если (PropertyDesc.Name != ParameterName)
634     Переходит к следующей итерации — continue;
637   Записывает в OutParameter.Name значение PropertyDesc.Name
638   Записывает в OutParameter.Type значение static_cast<EMetaHumanCharacterInstanceParameterType>(PropertyDesc.ValueType)
639   Записывает в OutParameter.ItemPath значение ItemPath
640   Записывает в OutParameter.Instance значение InInstance
641   Записывает в OutParameter.ObjectClass значение GetObjectClassFromPropertyDesc(PropertyDesc)
642   Возвращает true
644 Возвращает false
```

<a id="sym-494287"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::GetAllowedItemKeysForSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 648 · function

```
TArray<FMetaHumanPaletteItemKey> UMetaHumanCharacterInstanceBlueprintLibrary::GetAllowedItemKeysForSlot(UMetaHumanInstance * InInstance,FName SlotName)
```

AST · строки 648–765

```
650 Объявляет — TArray<FMetaHumanPaletteItemKey> Result;
652 Если (!InInstance)
654   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "GetAllowedItemKeysForSlot called with an invalid instance")
655   Возвращает Result
658 Объявляет — UMetaHumanCollection* Collection = InInstance->GetMetaHumanCollection();
659 Если (!Collection)
661   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Warning, "GetAllowedItemKeysForSlot: instance {Instance} has no Collection", InInstance->GetPathName())
664   Возвращает Result
667 Объявляет — const UMetaHumanCollectionPipeline* Pipeline = Collection->GetPipeline();
668 Если (!Pipeline)
670   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Warning, "GetAllowedItemKeysForSlot: collection {Collection} has no pipeline", Collection->GetPathName())
673   Возвращает Result
677 Если (!Collection->GetBuiltData().IsValid())
679   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Warning, "GetAllowedItemKeysForSlot: collection {Collection} has not been built; cannot evaluate slot compatibility", Collection->GetPathName())
682   Возвращает Result
685 Объявляет — const UMetaHumanCharacterPipelineSpecification* Spec = Pipeline->GetSpecification();
686 Если (!Spec)
688   Возвращает Result
692 Объявляет — const TOptional<FName> RealSlotNameMaybe = Spec->ResolveRealSlotName(SlotName);
693 Если (!RealSlotNameMaybe.IsSet())
695   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Warning, "GetAllowedItemKeysForSlot: slot '{Slot}' not found on collection {Collection}'s pipeline", SlotName.ToString(), Collection->GetPathName())
698   Возвращает Result
700 Объявляет — const FName RealSlotName = RealSlotNameMaybe.GetValue();
702 Объявляет — const FMetaHumanCharacterPipelineSlot* SlotSpec = Spec->Slots.Find(RealSlotName);
703 Если (!SlotSpec)
705   Возвращает Result
709 Объявляет — const TArray<FMetaHumanPipelineSlotSelectionData> RealSlotSelectionData = Collection->PropagateVirtualSlotSelections(InInstance->GetSlotSelectionData());
712 Объявляет — TArray<FMetaHumanPipelineSlotSelection> BaseRealSlotSelections;
713 Вызывает BaseRealSlotSelections.Reserve(RealSlotSelectionData.Num())
714 Вызывает Algo::Transform(RealSlotSelectionData, BaseRealSlotSelections, [](const FMetaHumanPipelineSlotSelectionData& Data) { return Data.Selection; })
719 Перебор — for (const FMetaHumanCharacterPaletteItem& Item : Collection->GetItems())
721   Если (Item.SlotName != SlotName)
723     Переходит к следующей итерации — continue;
726   Объявляет — const FMetaHumanPaletteItemKey ProposedItemKey = Item.GetItemKey();
728   Объявляет — TArray<FMetaHumanPipelineSlotSelection> ProposedSelections = BaseRealSlotSelections;
731   Объявляет — bool bAlreadySelected = false;
732   Перебор — for (const FMetaHumanPipelineSlotSelection& Existing : BaseRealSlotSelections)
734     Если (Existing.SlotName == RealSlotName && Existing.SelectedItem == ProposedItemKey)
736       Записывает в bAlreadySelected значение true
737       Выходит из ближайшего цикла или switch — break;
741   Если (!bAlreadySelected)
744     Если (!SlotSpec->bAllowsMultipleSelection)
746       Объявляет — const int32 NumToKeep = Algo::RemoveIf(ProposedSelections, [RealSlotName](const FMetaHumanPipelineSlotSelection& Selection) { return Selection.SlotName == RealSlotName && Selection.ParentItemPath.IsEmpty(); });
751       Вызывает ProposedSelections.SetNum(NumToKeep)
754     Вызывает ProposedSelections.Add(FMetaHumanPipelineSlotSelection(RealSlotName, ProposedItemKey))
757   Объявляет — FText DisallowedReason;
758   Если (Pipeline->AreSlotSelectionsAllowed(Collection, ProposedSelections, DisallowedReason))
760     Вызывает Result.Add(ProposedItemKey)
764 Возвращает Result
```

<a id="sym-494288"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::GetAllowedItemKeysForSlot::__anoncbb09dbd0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 715 · function

```
UMetaHumanCharacterInstanceBlueprintLibrary::GetAllowedItemKeysForSlot::__anoncbb09dbd0602(const FMetaHumanPipelineSlotSelectionData& Data)
```

Лямбда AST · строки 715–715

```
715 Захват лямбды — []
715 Возвращает Data.Selection
```

<a id="sym-494289"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::GetAllowedItemKeysForSlot::__anoncbb09dbd0702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionBlueprintLibrary.cpp, строка 748 · function

```
UMetaHumanCharacterInstanceBlueprintLibrary::GetAllowedItemKeysForSlot::__anoncbb09dbd0702(const FMetaHumanPipelineSlotSelection& Selection)
```

Лямбда AST · строки 748–750

```
747 Захват лямбды — [RealSlotName]
749 Возвращает Selection.SlotName == RealSlotName && Selection.ParentItemPath.IsEmpty()
```

<a id="sym-494290"></a>

## UMetaHumanCollectionEditorPipeline::BuildCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 19 · function

```
void UMetaHumanCollectionEditorPipeline::BuildCollection(TNotNull<const UMetaHumanCollection * > Collection,TNotNull<UObject * > OuterForGeneratedAssets,const TArray<FMetaHumanPinnedSlotSelection> & SortedPinnedSlotSelections,const TArray<FMetaHumanPaletteItemPath> & SortedItemsToExclude,const FInstancedStruct & BuildInput,EMetaHumanCharacterPaletteBuildQuality Quality,ITargetPlatform * TargetPlatform,const FOnBuildComplete & OnComplete) const
```

AST · строки 19–39

```
29 Объявляет — const FBuildCollectionParams Params { .Collection = Collection, .OuterForGeneratedAssets = OuterForGeneratedAssets, .SortedPinnedSlotSelections = MakeConstArrayView(SortedPinnedSlotSelections), .SortedItemsToExclude = MakeConstArrayView(SortedItemsToExclude), .BuildInput = BuildInput };
38 Вызывает BuildCollection(Params, OnComplete)
```

<a id="sym-494291"></a>

## UMetaHumanCollectionEditorPipeline::UnpackCollectionAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 41 · function

```
void UMetaHumanCollectionEditorPipeline::UnpackCollectionAssets(TNotNull<const UMetaHumanCollection * > Collection,FMetaHumanCollectionBuiltData & CollectionBuiltData,const FOnUnpackComplete & OnComplete) const
```

AST · строки 41–286

```
46 Если (!CollectionBuiltData.IsValid())
48   Вызывает OnComplete.ExecuteIfBound(EMetaHumanBuildStatus::Failed)
49   Завершает вызов без значения
52 Вызывает check(Collection->GetOuter()->IsA<UPackage>())
54 Объявляет — TSet<UObject*> AllAssetsToUnpack = UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromStruct( FMetaHumanCollectionBuiltData::StaticStruct(), &CollectionBuiltData, Collection, /* bRecursive */ true);
63 Цикл — for (TSet<UObject*>::TIterator It = AllAssetsToUnpack.CreateIterator(); It; ++It)
65   Объявляет — const UObject* DirectSubobjectOfCollection = *It;
67   Если (DirectSubobjectOfCollection->IsA<UBlueprintGeneratedClass>() || DirectSubobjectOfCollection->HasAnyFlags(RF_ClassDefaultObject))
70     Вызывает It.RemoveCurrent()
74 Объявляет — const FString UnpackFolder = Collection->GetUnpackFolder();
78 Объявляет — TSet<FString> UnpackedAssetPaths;
88 Объявляет — TMap<UObject*, FString> FallbackUnpackPaths;
91 Объявляет — TMap<UObject*, FMetaHumanPaletteItemPath> MetadataClaimedObjects;
92 Перебор — for (const FMetaHumanPipelineBuiltDataCollectionPair& Item : CollectionBuiltData.PaletteBuiltData.ItemBuiltData.View().SortedElements)
94   Перебор — for (const FMetaHumanGeneratedAssetMetadata& AssetMetadata : Item.Value.Metadata)
96     Если (AssetMetadata.Object)
98       Вызывает MetadataClaimedObjects.Add(AssetMetadata.Object, Item.Key)
105 Перебор — for (const FMetaHumanPipelineBuiltDataCollectionPair& Item : CollectionBuiltData.PaletteBuiltData.ItemBuiltData.View().SortedElements)
107   Объявляет — const FInstancedStruct& BuildOutput = Item.Value.BuildOutput;
108   Если (!BuildOutput.IsValid())
110     Переходит к следующей итерации — continue;
114   Объявляет — TSet<UObject*> DirectRefs = UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromStruct( BuildOutput.GetScriptStruct(), BuildOutput.GetMemory(), Collection, /* bRecursive */ false);
122   Объявляет — TArray<UObject*> RootsToExpand;
123   Перебор — for (UObject* Ref : DirectRefs)
125     Объявляет — const FMetaHumanPaletteItemPath* ClaimingItem = MetadataClaimedObjects.Find(Ref);
126     Если (ClaimingItem && *ClaimingItem != Item.Key)
129       Переходит к следующей итерации — continue;
132     Вызывает RootsToExpand.Add(Ref)
136   Объявляет — TSet<UObject*> ItemAssets = UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromRoots( RootsToExpand, Collection, /* bRecursive */ true);
142   Вызывает ItemAssets.Append(TSet<UObject*>(RootsToExpand))
145   Объявляет — FString ItemUnpackBase;
146   Если (!Item.Value.DefaultUnpackSubfolder.IsEmpty())
148     Если (Item.Value.bDefaultSubfolderIsAbsolute)
150       Записывает в ItemUnpackBase значение Item.Value.DefaultUnpackSubfolder
152     Иначе
154       Записывает в ItemUnpackBase значение UnpackFolder / Item.Value.DefaultUnpackSubfolder
157   Иначе
157     Если (Item.Key == FMetaHumanPaletteItemPath::Collection)
160       Записывает в ItemUnpackBase значение UnpackFolder / TEXT("Collection")
162     Иначе
164       Объявляет — const FString ItemSubfolder = Item.Key.GetPathEntry(Item.Key.GetNumPathEntries() - 1).ToAssetNameString();
165       Записывает в ItemUnpackBase значение UnpackFolder / ItemSubfolder
168   Перебор — for (UObject* Asset : ItemAssets)
172     Если (!FallbackUnpackPaths.Contains(Asset))
174       Вызывает FallbackUnpackPaths.Add(Asset, ItemUnpackBase / Asset->GetName())
182 Перебор — for (const FMetaHumanPipelineBuiltDataCollectionPair& Item : CollectionBuiltData.PaletteBuiltData.ItemBuiltData.View().SortedElements)
185   Если (Item.Key != FMetaHumanPaletteItemPath::Collection && !Item.Key.IsDirectChildPathOf(FMetaHumanPaletteItemPath::Collection))
188     Переходит к следующей итерации — continue;
191   Если (Item.Key == FMetaHumanPaletteItemPath::Collection)
196     Если (!UE::MetaHuman::UnpackUtilities::TryUnpackItemAssetsFromMetaData( Item.Key, CollectionBuiltData.PaletteBuiltData.ItemBuiltData.MutableView().FilterByBasePath(Item.Key), UnpackFolder, FTryUnpackObjectDelegate::CreateWeakLambda(this, [this, Collection, &UnpackedAssetPaths](TNotNull<UObject*> Object, FString& InOutAssetPackageName) { return UE::MetaHuman::UnpackUtilities::TryUnpackObject(Object, Collection, InOutAssetPackageName, UnpackedAssetPaths); })))
206       Вызывает OnComplete.ExecuteIfBound(EMetaHumanBuildStatus::Failed)
207       Завершает вызов без значения
210   Иначе
214     Объявляет — const UMetaHumanCharacterPalette* ContainingPalette = nullptr;
215     Объявляет — FMetaHumanCharacterPaletteItem ResolvedItem;
216     Если (!Collection->TryResolveItem(Item.Key, ContainingPalette, ResolvedItem) || !ResolvedItem.WardrobeItem)
219       Вызывает OnComplete.ExecuteIfBound(EMetaHumanBuildStatus::Failed)
220       Завершает вызов без значения
223     Объявляет — const UMetaHumanItemEditorPipeline* ItemEditorPipeline = nullptr;
224     Объявляет — const UMetaHumanItemPipeline* ItemPipeline = nullptr;
225     Если (Collection->TryResolveItemPipeline(Item.Key, ItemPipeline))
227       Записывает в ItemEditorPipeline значение ItemPipeline->GetEditorPipeline()
231     Если (!ItemEditorPipeline)
233       Записывает в ItemEditorPipeline значение UMetaHumanItemEditorPipeline::StaticClass()->GetDefaultObject<UMetaHumanItemEditorPipeline>()
236     Если (!ItemEditorPipeline->TryUnpackItemAssets( ResolvedItem.WardrobeItem, Item.Key, CollectionBuiltData.PaletteBuiltData.ItemBuiltData.MutableView().FilterByBasePath(Item.Key), UnpackFolder, FTryUnpackObjectDelegate::CreateWeakLambda(this, [this, Collection, &UnpackedAssetPaths](TNotNull<UObject*> Object, FString& InOutAssetPackageName) { return UE::MetaHuman::UnpackUtilities::TryUnpackObject(Object, Collection, InOutAssetPackageName, UnpackedAssetPaths); })))
247       Вызывает OnComplete.ExecuteIfBound(EMetaHumanBuildStatus::Failed)
248       Завершает вызов без значения
254 Перебор — for (UObject* Obj : AllAssetsToUnpack)
256   Если (Obj->GetOuter() != Collection)
259     Переходит к следующей итерации — continue;
262   Объявляет — FString AssetPackagePath;
264   Если (const FString* FallbackPath = FallbackUnpackPaths.Find(Obj))
266     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Log, "Unpacking generated object {Obj} using fallback path from referencing item", Obj->GetFullName())
267     Записывает в AssetPackagePath значение *FallbackPath
269   Иначе
271     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Log, "Unpacking generated object {Obj} with no metadata", Obj->GetFullName())
272     Записывает в AssetPackagePath значение UnpackFolder / Obj->GetName()
275   Если (!UE::MetaHuman::UnpackUtilities::TryUnpackObject(Obj, Collection, AssetPackagePath, UnpackedAssetPaths))
277     Вызывает OnComplete.ExecuteIfBound(EMetaHumanBuildStatus::Failed)
278     Завершает вызов без значения
282   Вызывает check(Obj->GetOuter() != Collection)
285 Вызывает OnComplete.ExecuteIfBound(EMetaHumanBuildStatus::Succeeded)
```

<a id="sym-494292"></a>

## UMetaHumanCollectionEditorPipeline::UnpackCollectionAssets::__anoncc4e5c900102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 202 · function

```
UMetaHumanCollectionEditorPipeline::UnpackCollectionAssets::__anoncc4e5c900102(TNotNull<UObject*> Object, FString& InOutAssetPackageName)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [this, Collection, &UnpackedAssetPaths]
203 Возвращает UE::MetaHuman::UnpackUtilities::TryUnpackObject(Object, Collection, InOutAssetPackageName, UnpackedAssetPaths)
```

<a id="sym-494293"></a>

## UMetaHumanCollectionEditorPipeline::UnpackCollectionAssets::__anoncc4e5c900202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 243 · function

```
UMetaHumanCollectionEditorPipeline::UnpackCollectionAssets::__anoncc4e5c900202(TNotNull<UObject*> Object, FString& InOutAssetPackageName)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [this, Collection, &UnpackedAssetPaths]
244 Возвращает UE::MetaHuman::UnpackUtilities::TryUnpackObject(Object, Collection, InOutAssetPackageName, UnpackedAssetPaths)
```

<a id="sym-494294"></a>

## UMetaHumanCollectionEditorPipeline::TryCreateItemForImport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 288 · function

```
bool UMetaHumanCollectionEditorPipeline::TryCreateItemForImport(TNotNull<UMetaHumanCollection * > Collection,FName SlotName,TNotNull<const UMetaHumanWardrobeItem * > SourceWardrobeItem,FMetaHumanCharacterPaletteItem & OutItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 288–295

```
294 Возвращает false
```

<a id="sym-494295"></a>

## UMetaHumanCollectionEditorPipeline::ValidateCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 297 · function

```
bool UMetaHumanCollectionEditorPipeline::ValidateCollection(TNotNull<UMetaHumanCollection * > Collection)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 297–300

```
299 Возвращает true
```

<a id="sym-494296"></a>

## UMetaHumanCollectionEditorPipeline::BeginCharacterEditorAssemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 302 · function

```
bool UMetaHumanCollectionEditorPipeline::BeginCharacterEditorAssemble(TNotNull<UMetaHumanCollection * > InCollection,const FString & InCharacterName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 302–305

```
304 Возвращает true
```

<a id="sym-494297"></a>

## UMetaHumanCollectionEditorPipeline::EndCharacterEditorAssemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 307 · function

```
void UMetaHumanCollectionEditorPipeline::EndCharacterEditorAssemble(TNotNull<UMetaHumanCollection * > InCollection)
```

AST · строки 307–309

```
308 Пустое тело функции.
```

<a id="sym-494298"></a>

## UMetaHumanCollectionEditorPipeline::GetRuntimePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 311 · function

```
TNotNull<const UMetaHumanCollectionPipeline * > UMetaHumanCollectionEditorPipeline::GetRuntimePipeline() const
```

AST · строки 311–318

```
317 Возвращает CastChecked<UMetaHumanCollectionPipeline>(GetOuter())
```

<a id="sym-494299"></a>

## UMetaHumanCollectionEditorPipeline::GetRuntimeCharacterPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 320 · function

```
TNotNull<const UMetaHumanCharacterPipeline * > UMetaHumanCollectionEditorPipeline::GetRuntimeCharacterPipeline() const
```

AST · строки 320–323

```
322 Возвращает CastChecked<UMetaHumanCharacterPipeline>(GetRuntimePipeline())
```

<a id="sym-494300"></a>

## UMetaHumanCollectionEditorPipeline::ShouldCookInstanceAsAssembled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 325 · function

```
bool UMetaHumanCollectionEditorPipeline::ShouldCookInstanceAsAssembled(TNotNull<const UMetaHumanInstance * > Instance) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 325–328

```
327 Возвращает true
```

<a id="sym-494301"></a>

## UMetaHumanCollectionEditorPipeline::WriteActorBlueprint

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 330 · function

```
UBlueprint * UMetaHumanCollectionEditorPipeline::WriteActorBlueprint(const FString & InBlueprintPath) const
```

AST · строки 330–335

```
332 Объявляет — FWriteBlueprintSettings Settings;
333 Записывает в Settings.BlueprintPath значение InBlueprintPath
334 Возвращает WriteActorBlueprint(Settings)
```

<a id="sym-494302"></a>

## UMetaHumanCollectionEditorPipeline::WriteActorBlueprint

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 337 · function

```
UBlueprint * UMetaHumanCollectionEditorPipeline::WriteActorBlueprint(const FWriteBlueprintSettings & InWriteBlueprintSettings) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 337–340

```
339 Возвращает nullptr
```

<a id="sym-494303"></a>

## UMetaHumanCollectionEditorPipeline::UpdateActorBlueprint

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionEditorPipeline.cpp, строка 342 · function

```
bool UMetaHumanCollectionEditorPipeline::UpdateActorBlueprint(const UMetaHumanInstance * InCharacterInstance,UBlueprint * InBlueprint) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 342–345

```
344 Возвращает false
```

<a id="sym-494304"></a>

## UMetaHumanCollectionPipeline::AssembleCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionPipeline.cpp, строка 12 · function

```
void UMetaHumanCollectionPipeline::AssembleCollection(TNotNull<const UMetaHumanCollection * > Collection,EMetaHumanCharacterPaletteBuildQuality Quality,const TArray<FMetaHumanPipelineSlotSelectionData> & SlotSelections,const FInstancedStruct & AssemblyInput,TNotNull<UObject * > OuterForGeneratedObjects,const FOnAssemblyComplete & OnComplete) const
```

AST · строки 12–29

```
20 Объявляет — const FAssembleCollectionParams Params { .Collection = Collection, .OuterForGeneratedObjects = OuterForGeneratedObjects, .SlotSelections = MakeConstArrayView(SlotSelections), .AssemblyInput = AssemblyInput };
28 Вызывает AssembleCollection(Params, OnComplete)
```

<a id="sym-494305"></a>

## UMetaHumanCollectionPipeline::SetPostAssemblyParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionPipeline.cpp, строка 31 · function

```
void UMetaHumanCollectionPipeline::SetPostAssemblyParameters(TNotNull<const UMetaHumanCollection * > Collection,const FMetaHumanPostAssemblyParameterOutputCollectionView & AllPostAssemblyParameters,const FMetaHumanPaletteItemPath & TargetItemPath,const FInstancedPropertyBag & ModifiedPostAssemblyParameters,FInstancedStruct & InOutCollectionAssemblyOutput) const
```

AST · строки 31–322

```
39 Вызывает check(Collection->GetBuiltData().IsValid())
40 Вызывает check(InOutCollectionAssemblyOutput.IsValid())
44 Если (TargetItemPath.IsEmpty())
46   Завершает вызов без значения
49 Объявляет — const FMetaHumanPaletteItemKey BaseItemKey = TargetItemPath.GetPathEntry(0);
50 Объявляет — const FMetaHumanPaletteItemPath BaseItemPath(BaseItemKey);
52 Объявляет — FMetaHumanCharacterPaletteItem Item;
54 Вызывает verify(Collection->TryFindItem(BaseItemKey, Item))
56 Объявляет — const UMetaHumanItemPipeline* ItemPipeline = nullptr;
57 Если (!Collection->TryResolveItemPipeline(BaseItemPath, ItemPipeline))
60   Завершает вызов без значения
63 Объявляет — TNotNull<const UMetaHumanCharacterPipelineSpecification*> PipelineSpec = GetSpecification();
64 Объявляет — const TOptional<FName> RealSlotName = PipelineSpec->ResolveRealSlotName(Item.SlotName);
65 Если (!RealSlotName.IsSet())
67   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: Failed to resolve slot {Slot} on pipeline {Pipeline}", Item.SlotName.ToString(), GetPathName())
71   Завершает вызов без значения
75 Объявляет — const FMetaHumanCharacterPipelineSlot& SlotSpec = PipelineSpec->Slots[RealSlotName.GetValue()];
77 Объявляет — FInstancedStruct ItemAssemblyOutput;
79 Если (SlotSpec.AssemblyOutputMapping.Method == EMetaHumanAssemblyOutputMappingMethod::DirectProperty)
81   Объявляет — const FStructProperty* PipelineProperty = CastField<FStructProperty>( InOutCollectionAssemblyOutput.GetScriptStruct()->FindPropertyByName(SlotSpec.AssemblyOutputMapping.PipelineOutputPropertyName));
84   Если (!PipelineProperty)
86     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: Couldn't find struct property {Property} on assembly output struct {Struct}", SlotSpec.AssemblyOutputMapping.PipelineOutputPropertyName.ToString(), InOutCollectionAssemblyOutput.GetScriptStruct()->GetPathName())
90     Завершает вызов без значения
93   Вызывает check(PipelineProperty->Struct)
95   Объявляет — uint8* PipelinePropertyValuePtr = PipelineProperty->ContainerPtrToValuePtr<uint8>(InOutCollectionAssemblyOutput.GetMutableMemory());
97   Если (SlotSpec.AssemblyOutputMapping.PipelineOutputInnerPropertyName != NAME_None)
106     Объявляет — const FStructProperty* InnerPipelineProperty = CastField<FStructProperty>( PipelineProperty->Struct->FindPropertyByName(SlotSpec.AssemblyOutputMapping.PipelineOutputInnerPropertyName));
109     Если (!InnerPipelineProperty)
111       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: Couldn't find struct property {Property} on inner struct {Struct}", SlotSpec.AssemblyOutputMapping.PipelineOutputInnerPropertyName.ToString(), PipelineProperty->Struct->GetPathName())
115       Завершает вызов без значения
118     Записывает в PipelineProperty значение InnerPipelineProperty
119     Записывает в PipelinePropertyValuePtr значение PipelineProperty->ContainerPtrToValuePtr<uint8>(PipelinePropertyValuePtr)
122   Если (SlotSpec.AssemblyOutputStruct != PipelineProperty->Struct)
124     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: Struct found by DirectProperty mapping for slot {Slot} is not of the expected type. Expected {SlotSpecStruct}, found {PropertyStruct}", RealSlotName.GetValue().ToString(), SlotSpec.AssemblyOutputStruct->GetPathName(), PipelineProperty->Struct->GetPathName())
128     Завершает вызов без значения
131   Объявляет — const FStructView PropertyView(PipelineProperty->Struct, PipelinePropertyValuePtr);
132   Записывает в ItemAssemblyOutput значение FInstancedStruct(PropertyView)
134 Иначе
134   Если (SlotSpec.AssemblyOutputMapping.Method == EMetaHumanAssemblyOutputMappingMethod::ArrayProperty)
136     Если (!AllPostAssemblyParameters.Contains(BaseItemPath))
140       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: PostAssemblyParameters not populated for item {Item} using ArrayProperty mapping", BaseItemPath.ToDebugString())
144       Завершает вызов без значения
147     Объявляет — const FMetaHumanPostAssemblyParameterOutput& PAPOutput = AllPostAssemblyParameters[BaseItemPath];
148     Если (PAPOutput.PipelineAssemblyOutputArrayIndex == INDEX_NONE)
153       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: PipelineAssemblyOutputArrayIndex not set for item {Item} using ArrayProperty mapping", BaseItemPath.ToDebugString())
157       Завершает вызов без значения
160     Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>( InOutCollectionAssemblyOutput.GetScriptStruct()->FindPropertyByName(SlotSpec.AssemblyOutputMapping.PipelineOutputPropertyName));
163     Если (!ArrayProperty)
165       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: Couldn't find array property {Property} on assembly output struct {Struct}", SlotSpec.AssemblyOutputMapping.PipelineOutputPropertyName.ToString(), InOutCollectionAssemblyOutput.GetScriptStruct()->GetPathName())
169       Завершает вызов без значения
172     Объявляет — const FStructProperty* PipelineProperty = CastField<FStructProperty>(ArrayProperty->Inner);
173     Если (!PipelineProperty)
175       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: Element type of array property {Property} is not a struct", SlotSpec.AssemblyOutputMapping.PipelineOutputPropertyName.ToString())
179       Завершает вызов без значения
182     Вызывает check(PipelineProperty->Struct)
185     Объявляет — const uint8* ArrayValuePtr = ArrayProperty->ContainerPtrToValuePtr<uint8>(InOutCollectionAssemblyOutput.GetMemory());
186     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayValuePtr);
188     Если (PAPOutput.PipelineAssemblyOutputArrayIndex >= ArrayHelper.Num())
190       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: PipelineAssemblyOutputArrayIndex out of bounds for item {Item}", BaseItemPath.ToDebugString())
194       Завершает вызов без значения
197     Объявляет — uint8* PipelinePropertyValuePtr = ArrayHelper.GetElementPtr(PAPOutput.PipelineAssemblyOutputArrayIndex);
199     Если (SlotSpec.AssemblyOutputMapping.PipelineOutputInnerPropertyName != NAME_None)
208       Объявляет — const FStructProperty* InnerPipelineProperty = CastField<FStructProperty>( PipelineProperty->Struct->FindPropertyByName(SlotSpec.AssemblyOutputMapping.PipelineOutputInnerPropertyName));
211       Если (!InnerPipelineProperty)
213         Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: Couldn't find struct property {Property} on inner struct {Struct}", SlotSpec.AssemblyOutputMapping.PipelineOutputInnerPropertyName.ToString(), PipelineProperty->Struct->GetPathName())
217         Завершает вызов без значения
220       Записывает в PipelineProperty значение InnerPipelineProperty
221       Записывает в PipelinePropertyValuePtr значение PipelineProperty->ContainerPtrToValuePtr<uint8>(PipelinePropertyValuePtr)
224     Если (SlotSpec.AssemblyOutputStruct != PipelineProperty->Struct)
226       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: Struct found by ArrayProperty mapping for slot {Slot} is not of the expected type. Expected {SlotSpecStruct}, found {PropertyStruct}", RealSlotName.GetValue().ToString(), SlotSpec.AssemblyOutputStruct->GetPathName(), PipelineProperty->Struct->GetPathName())
230       Завершает вызов без значения
233     Объявляет — const FStructView PropertyView(PipelineProperty->Struct, PipelinePropertyValuePtr);
234     Записывает в ItemAssemblyOutput значение FInstancedStruct(PropertyView)
236   Иначе
236     Если (SlotSpec.AssemblyOutputMapping.Method == EMetaHumanAssemblyOutputMappingMethod::CustomReference)
238       Объявляет — const FStructView ItemAssemblyOutputView = GetItemAssemblyOutputReference( Collection, AllPostAssemblyParameters, TargetItemPath, ModifiedPostAssemblyParameters, InOutCollectionAssemblyOutput);
246       Если (!ItemAssemblyOutputView.IsValid())
248         Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: No struct reference returned from GetItemAssemblyOutputReference for item {Item}", TargetItemPath.ToDebugString())
252         Завершает вызов без значения
255       Записывает в ItemAssemblyOutput значение FInstancedStruct(ItemAssemblyOutputView)
257     Иначе
257       Если (SlotSpec.AssemblyOutputMapping.Method == EMetaHumanAssemblyOutputMappingMethod::CustomValue)
259         Записывает в ItemAssemblyOutput значение GetItemAssemblyOutputValue( Collection, AllPostAssemblyParameters, TargetItemPath, ModifiedPostAssemblyParameters, InOutCollectionAssemblyOutput)
267         Если (!ItemAssemblyOutput.IsValid())
269           Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: No struct value returned from GetItemAssemblyOutputValue for item {Item}", TargetItemPath.ToDebugString())
273           Завершает вызов без значения
276       Иначе
276         Если (SlotSpec.AssemblyOutputMapping.Method == EMetaHumanAssemblyOutputMappingMethod::Ignore)
279           Завершает вызов без значения
281         Иначе
284           Вызывает checkNoEntry()
285           Завершает вызов без значения
289 Вызывает check(ItemAssemblyOutput.IsValid())
291 Объявляет — const UMetaHumanItemPipeline::FSetPostAssemblyParametersParams ItemParams { .Quality = Collection->GetQuality(), .BaseItemPath = BaseItemPath, .ItemBuiltData = Collection->GetBuiltData().PaletteBuiltData.ItemBuiltData.View().FilterByBasePath(BaseItemPath), .AllPostAssemblyParameters = AllPostAssemblyParameters.FilterByBasePath(BaseItemPath), .TargetItemPath = TargetItemPath, .ModifiedPostAssemblyParameters = ModifiedPostAssemblyParameters };
301 Вызывает ItemPipeline->SetPostAssemblyParameters(ItemParams, ItemAssemblyOutput)
303 Если (SlotSpec.AssemblyOutputMapping.Method == EMetaHumanAssemblyOutputMappingMethod::CustomValue)
305   Если (!ItemAssemblyOutput.IsValid())
307     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "SetPostAssemblyParameters: ItemAssemblyOutput has been cleared by the item pipeline for item {Item}", TargetItemPath.ToDebugString())
311     Завершает вызов без значения
314   Вызывает SetItemAssemblyOutputValue( Collection, AllPostAssemblyParameters, TargetItemPath, ModifiedPostAssemblyParameters, MoveTemp(ItemAssemblyOutput), InOutCollectionAssemblyOutput)
```

<a id="sym-494306"></a>

## UMetaHumanCollectionPipeline::GetItemAssemblyOutputReference

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionPipeline.cpp, строка 324 · function

```
FStructView UMetaHumanCollectionPipeline::GetItemAssemblyOutputReference(TNotNull<const UMetaHumanCollection * > Collection,const FMetaHumanPostAssemblyParameterOutputCollectionView & AllPostAssemblyParameters,const FMetaHumanPaletteItemPath & TargetItemPath,const FInstancedPropertyBag & ModifiedPostAssemblyParameters,FInstancedStruct & InCollectionAssemblyOutput) const
```

AST · строки 324–336

```
331 Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Base implementation of GetItemAssemblyOutputReference called for item {ItemPath}. A slot specification is set to the CustomReference mapping method, but there's no implementation to do the mapping.", TargetItemPath.ToDebugString())
335 Возвращает FStructView()
```

<a id="sym-494307"></a>

## UMetaHumanCollectionPipeline::GetItemAssemblyOutputValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionPipeline.cpp, строка 338 · function

```
FInstancedStruct UMetaHumanCollectionPipeline::GetItemAssemblyOutputValue(TNotNull<const UMetaHumanCollection * > Collection,const FMetaHumanPostAssemblyParameterOutputCollectionView & AllPostAssemblyParameters,const FMetaHumanPaletteItemPath & TargetItemPath,const FInstancedPropertyBag & ModifiedPostAssemblyParameters,const FInstancedStruct & InCollectionAssemblyOutput) const
```

AST · строки 338–350

```
345 Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Base implementation of GetItemAssemblyOutputValue called for item {ItemPath}. A slot specification is set to the CustomValue mapping method, but there's no implementation to do the mapping.", TargetItemPath.ToDebugString())
349 Возвращает FInstancedStruct()
```

<a id="sym-494308"></a>

## UMetaHumanCollectionPipeline::SetItemAssemblyOutputValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionPipeline.cpp, строка 352 · function

```
void UMetaHumanCollectionPipeline::SetItemAssemblyOutputValue(TNotNull<const UMetaHumanCollection * > Collection,const FMetaHumanPostAssemblyParameterOutputCollectionView & AllPostAssemblyParameters,const FMetaHumanPaletteItemPath & TargetItemPath,const FInstancedPropertyBag & ModifiedPostAssemblyParameters,FInstancedStruct && ItemAssemblyOutput,FInstancedStruct & InOutCollectionAssemblyOutput) const
```

AST · строки 352–363

```
360 Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Base implementation of SetItemAssemblyOutputValue called for item {ItemPath}. A slot specification is set to the CustomValue mapping method, but there's no implementation to do the mapping.", TargetItemPath.ToDebugString())
```

<a id="sym-494309"></a>

## UMetaHumanCollectionPipeline::AreSlotSelectionsAllowed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionPipeline.cpp, строка 365 · function

```
bool UMetaHumanCollectionPipeline::AreSlotSelectionsAllowed(TNotNull<const UMetaHumanCollection * > Collection,TArrayView<const FMetaHumanPipelineSlotSelection> SlotSelections,FText & OutDisallowedReason) const
```

AST · строки 365–375

```
373 Записывает в OutDisallowedReason значение FText()
374 Возвращает true
```

<a id="sym-494310"></a>

## UMetaHumanCollectionPipeline::GetFallbackItemPipelineForAssetType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanCollectionPipeline.cpp, строка 377 · function

```
const UMetaHumanItemPipeline * UMetaHumanCollectionPipeline::GetFallbackItemPipelineForAssetType(const TSoftClassPtr<UObject> & InAssetClass) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 377–380

```
379 Возвращает nullptr
```

<a id="sym-494311"></a>

## FMetaHumanGeneratedAssetMetadata::FMetaHumanGeneratedAssetMetadata

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanGeneratedAssetMetadata.cpp, строка 5 · function

```
FMetaHumanGeneratedAssetMetadata::FMetaHumanGeneratedAssetMetadata(TObjectPtr<UObject> InObject,const FString & InPreferredSubfolderPath,const FString & InPreferredName,bool bInSubfolderIsAbsolute)
```

AST · строки 5–11

```
6 Инициализирует — : Object(InObject) , PreferredSubfolderPath(InPreferredSubfolderPath) , bSubfolderIsAbsolute(bInSubfolderIsAbsolute) , PreferredName(InPreferredName)
10 Пустое тело функции.
```

<a id="sym-494312"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 25 · function

```
void UMetaHumanInstance::Assemble(const FMetaHumanCharacterAssembled & OnAssembled,const FMetaHumanCharacterAssembledNative & OnAssembledNative)
```

AST с фрагментами · строки 25–261

```
29 Если (!CanModifyInstance(TEXT("Assemble")))
31   Вызывает OnAssembled.ExecuteIfBound(EMetaHumanCharacterAssemblyResult::Failed)
32   Вызывает OnAssembledNative.ExecuteIfBound(EMetaHumanCharacterAssemblyResult::Failed)
33   Завершает вызов без значения
36 Если (!Collection || !Collection->GetPipeline())
39   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to assemble Instance {Instance}, as it doesn't reference a Collection with a valid pipeline", GetPathName())
41   Вызывает OnAssembled.ExecuteIfBound(EMetaHumanCharacterAssemblyResult::Failed)
42   Вызывает OnAssembledNative.ExecuteIfBound(EMetaHumanCharacterAssemblyResult::Failed)
43   Завершает вызов без значения
46 Если (!Collection->GetBuiltData().IsValid())
48   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to assemble Instance {Instance}, as the referenced Collection {Collection} has not been built", GetPathName(), Collection->GetPathName())
51   Вызывает OnAssembled.ExecuteIfBound(EMetaHumanCharacterAssemblyResult::Failed)
52   Вызывает OnAssembledNative.ExecuteIfBound(EMetaHumanCharacterAssemblyResult::Failed)
53   Завершает вызов без значения
63 Вызывает ValidateAndSanitizeSlotSelections(/*bShouldRemoveMissingItemSelections*/ false)
67 Объявляет — const TArray<FMetaHumanPipelineSlotSelectionData> RealSlotSelectionData = Collection->PropagateVirtualSlotSelections(SlotSelections);
70 Объявляет — TArray<FMetaHumanPipelineSlotSelection> RealSlotSelections;
72 Вызывает RealSlotSelections.Reserve(RealSlotSelectionData.Num())
73 Вызывает Algo::Transform(RealSlotSelectionData, RealSlotSelections, [](const FMetaHumanPipelineSlotSelectionData& Data) { return Data.Selection; })
76 Объявляет — FText DisallowedReason;
77 Если (!Collection->GetPipeline()->AreSlotSelectionsAllowed( Collection, RealSlotSelections, DisallowedReason))
82   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Failed to assemble Instance {Instance} as its slot selections are not allowed by the pipeline. Reason: {Reason}", GetPathName(), DisallowedReason.ToString())
85   Вызывает OnAssembled.ExecuteIfBound(EMetaHumanCharacterAssemblyResult::Failed)
86   Вызывает OnAssembledNative.ExecuteIfBound(EMetaHumanCharacterAssemblyResult::Failed)
87   Завершает вызов без значения
93 Вызывает ClearAssemblyOutput()
96 Объявляет — const FInstancedStruct AssemblyInput;
98 Объявляет — UObject* OuterForGeneratedObjects = this;
102 Объявляет — const FMetaHumanCollectionBuiltData& BuiltData = Collection->GetBuiltData();
104 Вызывает CurrentOverriddenAssemblyParameters.Edit().Empty(OverriddenInstanceParameters.Num())
106 Перебор — for (const TPair<FMetaHumanPaletteItemPath, FInstancedPropertyBag>& OverriddenItemPair : OverriddenInstanceParameters)
108   Объявляет — const FMetaHumanPipelineBuiltData* ItemBuiltData = BuiltData.PaletteBuiltData.ItemBuiltData.View().Find(OverriddenItemPair.Key);
110   Если (!ItemBuiltData)
113     Переходит к следующей итерации — continue;
117   Если (OverriddenItemPair.Key.IsEmpty())
119     Переходит к следующей итерации — continue;
122   Если (OverriddenItemPair.Value.GetPropertyBagStruct() == ItemBuiltData->AssemblyParameters.GetPropertyBagStruct())
125     Вызывает CurrentOverriddenAssemblyParameters.Edit().Add(OverriddenItemPair.Key, OverriddenItemPair.Value)
127   Иначе
138     Объявляет — FInstancedPropertyBag& CurrentParams = CurrentOverriddenAssemblyParameters.Edit().Add(OverriddenItemPair.Key, ItemBuiltData->AssemblyParameters);
140     Вызывает CurrentParams.CopyMatchingValuesByName(OverriddenItemPair.Value)
145 Если (OverriddenCollectionInstanceParameters.IsValid())
147   Вызывает CurrentOverriddenAssemblyParameters.Edit().Add(FMetaHumanPaletteItemPath::Collection, OverriddenCollectionInstanceParameters)
151 Объявляет — const UMetaHumanCollectionPipeline::FAssembleCollectionParams Params { .Collection = Collection, .OuterForGeneratedObjects = OuterForGeneratedObjects, .SlotSelections = MakeConstArrayView(RealSlotSelectionData), .AssemblyParameters = CurrentOverriddenAssemblyParameters.View(), };
159 Объявляет — TOptional<EMetaHumanCharacterAssemblyResult> AssemblyResult;
161 Объявляет — const UMetaHumanCollectionPipeline::FOnAssemblyComplete OnAssemblyComplete = UMetaHumanCollectionPipeline::FOnAssemblyComplete::CreateWeakLambda( this, [this, OnAssembled, OnAssembledNative, &AssemblyResult](FMetaHumanAssemblyOutput&& NewAssemblyOutput) { const EMetaHumanCharacterAssemblyResult Status = NewAssemblyOutput.PipelineAssemblyOutput.IsValid() ? EMetaHumanCharacterAssemblyResult::Succeeded : EMetaHumanCharacterAssemblyResult::Failed; AssemblyResult = Status; if (Status == EMetaHumanCharacterAssemblyResult::Succeeded) { FMetaHumanProcessedAssemblyOutput& ActiveOutput = GetActiveAssemblyOutput(); ActiveOutput.AssemblyOutput = MoveTemp(NewAssemblyOutput.PipelineAssemblyOutput); ActiveOutput.PostAssemblyParametersFromPipeline = MoveTemp(NewAssemblyOutput.PostAssemblyParameters); #if WITH_EDITORONLY_DATA ActiveOutput.AssemblyAssetMetadata = MoveTemp(NewAssemblyOutput.Metadata); #endif // Instance Parameters are deprecated. This code will be removed. PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveOutput.ItemsUsingDeprecatedInstanceParameters.Empty(NewAssemblyOutput.InstanceParameters.Num()); // In order to keep the parameter context encapsulated, we have to split the map. // // It's not ideal, but necessary to prevent the parameter context from becoming an
				// unwanted side channel that will reduce the flexibility we have in future.
				for (TPair<FMetaHumanPaletteItemPath, FMetaHumanInstanceParameterOutput>& Pair : NewAssemblyOutput.InstanceParameters)
				{
					if (ActiveOutput.PostAssemblyParametersFromPipeline.View().IndexOf(Pair.Key) != INDEX_NONE)
					{
						UE_LOGFMT(LogMetaHumanCharacterPalette, Error, 
							"While assembling MetaHuman Instance {Instance}, item {Item} has produced both PostAssemblyParameters and InstanceParameters. InstanceParameters are deprecated and these will be ignored.",
							GetPathName(), Pair.Key.ToDebugString());

						continue;
					}

					FMetaHumanPostAssemblyParameterOutput PAPOutput
					{
						.Parameters = MoveTemp(Pair.Value.Parameters),
						.ParameterContext = MoveTemp(Pair.Value.ParameterContext)
					};

					ActiveOutput.PostAssemblyParametersFromPipeline.Edit().Add(Pair.Key, MoveTemp(PAPOutput));

					ActiveOutput.ItemsUsingDeprecatedInstanceParameters.Add(Pair.Key);

					ApplyOverriddenInstanceParameters(Pair.Key);
				}
PRAGMA_ENABLE_DEPRECATION_WARNINGS
					
#if WITH_EDITOR
				if (!IsRunningCookCommandlet()
					|| ResolveShouldCookAsAssembled() == EMetaHumanInstanceCookBehavior::No)
				{
					// Unless we're cooking this assembly output, we need to ensure that other // assets don't save references to assembly output objects, because they're // intended to be regenerated on load. // // To accomplish this, all the objects under the Instance are made transient // immediately after assembly. References to transient objects are silently // nulled on save, so any assets that capture references to these objects can // safely be saved without generating errors on save or load. They will of // course have to handle null references gracefully though. MarkAssemblyOutputSubobjectsAsTransient(); } #endif // WITH_EDITOR } else { // ClearAssemblyOutput should have been called before AssembleCollection, so the // assembly output should still be clear from then. ensure(!IsAssembled()); } OnAssembled.ExecuteIfBound(Status); OnAssembledNative.ExecuteIfBound(Status); PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Status == EMetaHumanCharacterAssemblyResult::Succeeded) { OnInstanceUpdatedNative.Broadcast(); } PRAGMA_ENABLE_DEPRECATION_WARNINGS #if WITH_EDITOR RefreshWillCookAsAssembled(); #endif // WITH_EDITOR });
254 Вызывает Collection->GetPipeline()->AssembleCollection(Params, OnAssemblyComplete)
260 Вызывает check(AssemblyResult.IsSet())
```

<a id="sym-494313"></a>

## UMetaHumanInstance::Assemble::__anon476fe95c0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 73 · function

```
UMetaHumanInstance::Assemble::__anon476fe95c0102(const FMetaHumanPipelineSlotSelectionData& Data)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — []
73 Возвращает Data.Selection
```

<a id="sym-494314"></a>

## UMetaHumanInstance::Assemble::__anon476fe95c0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 164 · function

```
UMetaHumanInstance::Assemble::__anon476fe95c0202(FMetaHumanAssemblyOutput&& NewAssemblyOutput)
```

Лямбда AST с фрагментами · строки 164–252

```
163 Захват лямбды — [this, OnAssembled, OnAssembledNative, &AssemblyResult]
165 Объявляет — const EMetaHumanCharacterAssemblyResult Status = NewAssemblyOutput.PipelineAssemblyOutput.IsValid() ? EMetaHumanCharacterAssemblyResult::Succeeded : EMetaHumanCharacterAssemblyResult::Failed;
169 Записывает в AssemblyResult значение Status
171 Если (Status == EMetaHumanCharacterAssemblyResult::Succeeded)
173   Объявляет — FMetaHumanProcessedAssemblyOutput& ActiveOutput = GetActiveAssemblyOutput();
175   Записывает в ActiveOutput.AssemblyOutput значение MoveTemp(NewAssemblyOutput.PipelineAssemblyOutput)
176   Записывает в ActiveOutput.PostAssemblyParametersFromPipeline значение MoveTemp(NewAssemblyOutput.PostAssemblyParameters)
178   Ветка препроцессора — #if WITH_EDITORONLY_DATA
179     Записывает в ActiveOutput.AssemblyAssetMetadata значение MoveTemp(NewAssemblyOutput.Metadata)
183   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveOutput.ItemsUsingDeprecatedInstanceParameters.Empty(NewAssemblyOutput.InstanceParameters.Num());
190   Перебор — for (TPair<FMetaHumanPaletteItemPath, FMetaHumanInstanceParameterOutput>& Pair : NewAssemblyOutput.InstanceParameters)
192     Если (ActiveOutput.PostAssemblyParametersFromPipeline.View().IndexOf(Pair.Key) != INDEX_NONE)
194       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "While assembling MetaHuman Instance {Instance}, item {Item} has produced both PostAssemblyParameters and InstanceParameters. InstanceParameters are deprecated and these will be ignored.", GetPathName(), Pair.Key.ToDebugString())
198       Переходит к следующей итерации — continue;
201     Объявляет — FMetaHumanPostAssemblyParameterOutput PAPOutput { .Parameters = MoveTemp(Pair.Value.Parameters), .ParameterContext = MoveTemp(Pair.Value.ParameterContext) };
207     Вызывает ActiveOutput.PostAssemblyParametersFromPipeline.Edit().Add(Pair.Key, MoveTemp(PAPOutput))
209     Вызывает ActiveOutput.ItemsUsingDeprecatedInstanceParameters.Add(Pair.Key)
211     Вызывает ApplyOverriddenInstanceParameters(Pair.Key)
213   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
215   Ветка препроцессора — #if WITH_EDITOR
216     Если (!IsRunningCookCommandlet() || ResolveShouldCookAsAssembled() == EMetaHumanInstanceCookBehavior::No)
228       Вызывает MarkAssemblyOutputSubobjectsAsTransient()
232 Иначе
236   Вызывает ensure(!IsAssembled())
239 Вызывает OnAssembled.ExecuteIfBound(Status)
240 Вызывает OnAssembledNative.ExecuteIfBound(Status)
242 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Status == EMetaHumanCharacterAssemblyResult::Succeeded)
245 Вызывает OnInstanceUpdatedNative.Broadcast()
247 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
249 Ветка препроцессора — #if WITH_EDITOR
250   Вызывает RefreshWillCookAsAssembled()
```

<a id="sym-494315"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 263 · function

```
void UMetaHumanInstance::Assemble(const FMetaHumanCharacterAssembled & OnAssembled)
```

AST · строки 263–266

```
265 Вызывает Assemble(OnAssembled, FMetaHumanCharacterAssembledNative())
```

<a id="sym-494316"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 268 · function

```
void UMetaHumanInstance::Assemble(const FMetaHumanCharacterAssembledNative & OnAssembledNative)
```

AST · строки 268–271

```
270 Вызывает Assemble(FMetaHumanCharacterAssembled(), OnAssembledNative)
```

<a id="sym-494317"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 273 · function

```
void UMetaHumanInstance::Assemble(EMetaHumanCharacterPaletteBuildQuality Quality,const FMetaHumanCharacterAssembled & OnAssembled)
```

Передаёт управление Assemble с аргументами OnAssembled. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает Assemble(OnAssembled)
```

<a id="sym-494318"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 278 · function

```
void UMetaHumanInstance::Assemble(EMetaHumanCharacterPaletteBuildQuality Quality,const FMetaHumanCharacterAssembledNative & OnAssembledNative)
```

Передаёт управление Assemble с аргументами OnAssembledNative. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает Assemble(OnAssembledNative)
```

<a id="sym-494319"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 283 · function

```
void UMetaHumanInstance::Assemble(EMetaHumanCharacterPaletteBuildQuality Quality,const FMetaHumanCharacterAssembled & OnAssembled,const FMetaHumanCharacterAssembledNative & OnAssembledNative)
```

Передаёт управление Assemble с аргументами OnAssembled, OnAssembledNative. Сам вызов записан как отдельная инструкция.

AST · строки 283–289

```
288 Вызывает Assemble(OnAssembled, OnAssembledNative)
```

<a id="sym-494320"></a>

## UMetaHumanInstance::GetAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 291 · function

```
const FInstancedStruct & UMetaHumanInstance::GetAssemblyOutput()
```

Границы Ctags · строки 291–313

```
293 Объявляет — const FMetaHumanProcessedAssemblyOutput& ActiveOutput = GetActiveAssemblyOutput();
294 Если (ActiveOutput.IsValid())
296   Возвращает ActiveOutput.AssemblyOutput
300 Объявляет — TOptional<EMetaHumanCharacterAssemblyResult> AssemblyResult;
301 Объявляет — const FMetaHumanCharacterAssembledNative Callback = FMetaHumanCharacterAssembledNative::CreateLambda( [&AssemblyResult](EMetaHumanCharacterAssemblyResult Result) { AssemblyResult = Result; });
307 Вызывает Assemble(FMetaHumanCharacterAssembled(), Callback)
310 Вызывает check(AssemblyResult.IsSet())
312 Возвращает GetActiveAssemblyOutput().AssemblyOutput
```

<a id="sym-494321"></a>

## UMetaHumanInstance::GetAssemblyOutput::__anon476fe95c0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 303 · function

```
UMetaHumanInstance::GetAssemblyOutput::__anon476fe95c0302(EMetaHumanCharacterAssemblyResult Result)
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — [&AssemblyResult]
304 Записывает в AssemblyResult значение Result
```

<a id="sym-494322"></a>

## UMetaHumanInstance::GetAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 315 · function

```
const FInstancedStruct & UMetaHumanInstance::GetAssemblyOutput() const
```

Возвращает результат GetExistingAssemblyOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 315–318

```
317 Возвращает GetExistingAssemblyOutput()
```

<a id="sym-494323"></a>

## UMetaHumanInstance::GetExistingAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 320 · function

```
const FInstancedStruct & UMetaHumanInstance::GetExistingAssemblyOutput() const
```

Границы Ctags · строки 320–323

```
322 Возвращает GetActiveAssemblyOutput().AssemblyOutput
```

<a id="sym-494324"></a>

## UMetaHumanInstance::IsAssembled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 325 · function

```
bool UMetaHumanInstance::IsAssembled() const
```

AST · строки 325–328

```
327 Возвращает GetExistingAssemblyOutput().IsValid()
```

<a id="sym-494325"></a>

## UMetaHumanInstance::ClearAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 330 · function

```
void UMetaHumanInstance::ClearAssemblyOutput()
```

AST с фрагментами · строки 330–356

```
332 Если (!CanModifyInstance(TEXT("ClearAssemblyOutput")))
334   Завершает вызов без значения
337 Ветка препроцессора — #if WITH_EDITOR
341   Вызывает MoveAssemblyOutputSubobjectsToTransientPackage()
344 Объявляет — FMetaHumanProcessedAssemblyOutput& ActiveOutput = GetActiveAssemblyOutput();
346 Вызывает ActiveOutput.AssemblyOutput.Reset()
347 Вызывает ActiveOutput.PostAssemblyParametersFromPipeline.Edit().Empty()
348 Вызывает CurrentOverriddenAssemblyParameters.Edit().Empty()
349 Ветка препроцессора — #if WITH_EDITORONLY_DATA
350   Вызывает ActiveOutput.AssemblyAssetMetadata.Reset()
353 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveOutput.ItemsUsingDeprecatedInstanceParameters.Empty();
355 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-494326"></a>

## UMetaHumanInstance::SetMetaHumanCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 358 · function

```
void UMetaHumanInstance::SetMetaHumanCollection(UMetaHumanCollection * InCollection)
```

AST · строки 358–378

```
360 Если (Collection == InCollection)
363   Завершает вызов без значения
366 Если (!CanModifyInstance(TEXT("SetMetaHumanCollection")))
368   Завершает вызов без значения
375 Вызывает ClearAssemblyOutput()
377 Записывает в Collection значение InCollection
```

<a id="sym-494327"></a>

## UMetaHumanInstance::GetMetaHumanCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 380 · function

```
UMetaHumanCollection * UMetaHumanInstance::GetMetaHumanCollection() const
```

AST · строки 380–383

```
382 Возвращает Collection
```

<a id="sym-494328"></a>

## UMetaHumanInstance::CopyContentsFrom

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 385 · function

```
void UMetaHumanInstance::CopyContentsFrom(TNotNull<const UMetaHumanInstance * > Other)
```

AST · строки 385–410

```
387 Если (!CanModifyInstance(TEXT("CopyContentsFrom")))
389   Завершает вызов без значения
392 Вызывает ClearAssemblyOutput()
394 Ветка препроцессора — #if WITH_EDITOR
398   Вызывает Modify()
401 Вызывает SetMetaHumanCollection(Other->GetMetaHumanCollection())
407 Записывает в OverriddenInstanceParameters значение Other->OverriddenInstanceParameters
408 Записывает в OverriddenCollectionInstanceParameters значение Other->OverriddenCollectionInstanceParameters
409 Записывает в SlotSelections значение Other->SlotSelections
```

<a id="sym-494329"></a>

## UMetaHumanInstance::SetSingleSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 412 · function

```
void UMetaHumanInstance::SetSingleSlotSelection(FName SlotName,const FMetaHumanPaletteItemKey & ItemKey)
```

Передаёт управление SetSingleSlotSelection с аргументами FMetaHumanPaletteItemPath::Collection, SlotName, ItemKey. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает SetSingleSlotSelection(FMetaHumanPaletteItemPath::Collection, SlotName, ItemKey)
```

<a id="sym-494330"></a>

## UMetaHumanInstance::SetSingleSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 417 · function

```
void UMetaHumanInstance::SetSingleSlotSelection(const FMetaHumanPaletteItemPath & ParentItemPath,FName SlotName,const FMetaHumanPaletteItemKey & ItemKey)
```

AST · строки 417–441

```
419 Если (!CanModifyInstance(TEXT("SetSingleSlotSelection")))
421   Завершает вызов без значения
424 Вызывает ClearAssemblyOutput()
430 Вызывает SlotSelections.RemoveAllSwap([&ParentItemPath, SlotName](const FMetaHumanPipelineSlotSelectionData& Element) { return Element.Selection.ParentItemPath == ParentItemPath && Element.Selection.SlotName == SlotName; })
436 Если (!ItemKey.IsNull())
439   Вызывает SlotSelections.Emplace(FMetaHumanPipelineSlotSelectionData(FMetaHumanPipelineSlotSelection(ParentItemPath, SlotName, ItemKey)))
```

<a id="sym-494331"></a>

## UMetaHumanInstance::SetSingleSlotSelection::__anon476fe95c0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 431 · function

```
UMetaHumanInstance::SetSingleSlotSelection::__anon476fe95c0402(const FMetaHumanPipelineSlotSelectionData& Element)
```

Лямбда AST · строки 431–434

```
430 Захват лямбды — [&ParentItemPath, SlotName]
432 Возвращает Element.Selection.ParentItemPath == ParentItemPath && Element.Selection.SlotName == SlotName
```

<a id="sym-494332"></a>

## UMetaHumanInstance::TryAddSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 443 · function

```
bool UMetaHumanInstance::TryAddSlotSelection(const FMetaHumanPipelineSlotSelection & Selection)
```

AST · строки 443–460

```
445 Если (!CanModifyInstance(TEXT("TryAddSlotSelection")))
447   Возвращает false
452 Объявляет — FMetaHumanPipelineSlotSelectionData NewSelectionData;
453 Записывает в NewSelectionData.Selection значение Selection
455 Вызывает SlotSelections.Add(NewSelectionData)
457 Вызывает ClearAssemblyOutput()
459 Возвращает true
```

<a id="sym-494333"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 462 · function

```
bool UMetaHumanInstance::TryGetAnySlotSelection(FName SlotName,FMetaHumanPaletteItemKey & OutItemKey) const
```

Возвращает результат TryGetAnySlotSelection с аргументами SlotSelections, FMetaHumanPaletteItemPath::Collection, SlotName, OutItemKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает TryGetAnySlotSelection(SlotSelections, FMetaHumanPaletteItemPath::Collection, SlotName, OutItemKey)
```

<a id="sym-494334"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 467 · function

```
bool UMetaHumanInstance::TryGetAnySlotSelection(const FMetaHumanPaletteItemPath & ParentItemPath,FName SlotName,FMetaHumanPaletteItemKey & OutItemKey) const
```

Возвращает результат TryGetAnySlotSelection с аргументами SlotSelections, ParentItemPath, SlotName, OutItemKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает TryGetAnySlotSelection(SlotSelections, ParentItemPath, SlotName, OutItemKey)
```

<a id="sym-494335"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 472 · function

```
bool UMetaHumanInstance::TryGetAnySlotSelection(TConstArrayView<FMetaHumanPipelineSlotSelectionData> SlotSelections,FName SlotName,FMetaHumanPaletteItemKey & OutItemKey)
```

Возвращает результат TryGetAnySlotSelection с аргументами SlotSelections, FMetaHumanPaletteItemPath::Collection, SlotName, OutItemKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–478

```
477 Возвращает TryGetAnySlotSelection(SlotSelections, FMetaHumanPaletteItemPath::Collection, SlotName, OutItemKey)
```

<a id="sym-494336"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 480 · function

```
bool UMetaHumanInstance::TryGetAnySlotSelection(TConstArrayView<FMetaHumanPipelineSlotSelectionData> SlotSelections,const FMetaHumanPaletteItemPath & ParentItemPath,FName SlotName,FMetaHumanPaletteItemKey & OutItemKey)
```

AST · строки 480–502

```
486 Объявляет — const FMetaHumanPipelineSlotSelectionData* Selection = Algo::FindByPredicate(SlotSelections, [&ParentItemPath, SlotName](const FMetaHumanPipelineSlotSelectionData& Element) { return Element.Selection.ParentItemPath == ParentItemPath && Element.Selection.SlotName == SlotName; });
493 Если (!Selection)
496   Записывает в OutItemKey значение FMetaHumanPaletteItemKey()
497   Возвращает false
500 Записывает в OutItemKey значение Selection->Selection.SelectedItem
501 Возвращает true
```

<a id="sym-494337"></a>

## UMetaHumanInstance::TryGetAnySlotSelection::__anon476fe95c0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 488 · function

```
UMetaHumanInstance::TryGetAnySlotSelection::__anon476fe95c0502(const FMetaHumanPipelineSlotSelectionData& Element)
```

Лямбда AST · строки 488–491

```
487 Захват лямбды — [&ParentItemPath, SlotName]
489 Возвращает Element.Selection.ParentItemPath == ParentItemPath && Element.Selection.SlotName == SlotName
```

<a id="sym-494338"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 504 · function

```
bool UMetaHumanInstance::TryGetAnySlotSelection(TConstArrayView<FMetaHumanPipelineSlotSelection> SlotSelections,FName SlotName,FMetaHumanPaletteItemKey & OutItemKey)
```

AST · строки 504–510

```
509 Возвращает TryGetAnySlotSelection(SlotSelections, FMetaHumanPaletteItemPath(), SlotName, OutItemKey)
```

<a id="sym-494339"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 512 · function

```
bool UMetaHumanInstance::TryGetAnySlotSelection(TConstArrayView<FMetaHumanPipelineSlotSelection> SlotSelections,const FMetaHumanPaletteItemPath & ParentItemPath,FName SlotName,FMetaHumanPaletteItemKey & OutItemKey)
```

AST · строки 512–534

```
518 Объявляет — const FMetaHumanPipelineSlotSelection* Selection = Algo::FindByPredicate(SlotSelections, [&ParentItemPath, SlotName](const FMetaHumanPipelineSlotSelection& Element) { return Element.ParentItemPath == ParentItemPath && Element.SlotName == SlotName; });
525 Если (!Selection)
528   Записывает в OutItemKey значение FMetaHumanPaletteItemKey()
529   Возвращает false
532 Записывает в OutItemKey значение Selection->SelectedItem
533 Возвращает true
```

<a id="sym-494340"></a>

## UMetaHumanInstance::TryGetAnySlotSelection::__anon476fe95c0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 520 · function

```
UMetaHumanInstance::TryGetAnySlotSelection::__anon476fe95c0602(const FMetaHumanPipelineSlotSelection& Element)
```

Лямбда AST · строки 520–523

```
519 Захват лямбды — [&ParentItemPath, SlotName]
521 Возвращает Element.ParentItemPath == ParentItemPath && Element.SlotName == SlotName
```

<a id="sym-494341"></a>

## UMetaHumanInstance::ContainsSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 536 · function

```
bool UMetaHumanInstance::ContainsSlotSelection(const FMetaHumanPipelineSlotSelection & Selection) const
```

AST · строки 536–543

```
538 Возвращает SlotSelections.ContainsByPredicate( [&Selection](const FMetaHumanPipelineSlotSelectionData& Element) { return Element.Selection == Selection; })
```

<a id="sym-494342"></a>

## UMetaHumanInstance::ContainsSlotSelection::__anon476fe95c0702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 540 · function

```
UMetaHumanInstance::ContainsSlotSelection::__anon476fe95c0702(const FMetaHumanPipelineSlotSelectionData& Element)
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — [&Selection]
541 Возвращает Element.Selection == Selection
```

<a id="sym-494343"></a>

## UMetaHumanInstance::TryRemoveSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 545 · function

```
bool UMetaHumanInstance::TryRemoveSlotSelection(const FMetaHumanPipelineSlotSelection & Selection)
```

AST · строки 545–568

```
547 Если (!CanModifyInstance(TEXT("TryRemoveSlotSelection")))
549   Возвращает false
552 Объявляет — const int32 Index = SlotSelections.IndexOfByPredicate( [&Selection](const FMetaHumanPipelineSlotSelectionData& Element) { return Element.Selection == Selection; });
558 Если (Index == INDEX_NONE)
560   Возвращает false
563 Вызывает SlotSelections.RemoveAtSwap(Index)
565 Вызывает ClearAssemblyOutput()
567 Возвращает true
```

<a id="sym-494344"></a>

## UMetaHumanInstance::TryRemoveSlotSelection::__anon476fe95c0802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 554 · function

```
UMetaHumanInstance::TryRemoveSlotSelection::__anon476fe95c0802(const FMetaHumanPipelineSlotSelectionData& Element)
```

Лямбда AST · строки 554–556

```
553 Захват лямбды — [&Selection]
555 Возвращает Element.Selection == Selection
```

<a id="sym-494345"></a>

## UMetaHumanInstance::GetSlotSelectionData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 570 · function

```
const TArray<FMetaHumanPipelineSlotSelectionData> & UMetaHumanInstance::GetSlotSelectionData() const
```

Границы Ctags · строки 570–573

```
572 Возвращает SlotSelections
```

<a id="sym-494346"></a>

## UMetaHumanInstance::ToPinnedSlotSelections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 575 · function

```
TArray<FMetaHumanPinnedSlotSelection> UMetaHumanInstance::ToPinnedSlotSelections(EMetaHumanUnusedSlotBehavior UnusedSlotBehavior) const
```

AST · строки 575–623

```
577 Объявляет — TArray<FMetaHumanPinnedSlotSelection> Result;
578 Вызывает Result.Reserve(SlotSelections.Num())
580 Объявляет — TArray<FName> UnusedSlotsToPin;
581 Если (UnusedSlotBehavior == EMetaHumanUnusedSlotBehavior::PinnedToEmpty)
583   Если (!Collection || !Collection->GetPipeline())
586     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "ToPinnedSlotSelections: Can't generate empty pinned slot selections for {Instance}, because there is no Collection Pipeline", GetPathName())
590     Возвращает Result
593   Вызывает Collection->GetPipeline()->GetSpecification()->Slots.GenerateKeyArray(UnusedSlotsToPin)
596 Перебор — for (const FMetaHumanPipelineSlotSelectionData& SelectionData : SlotSelections)
598   Объявляет — FMetaHumanPinnedSlotSelection& PinnedSelection = Result.AddDefaulted_GetRef();
599   Записывает в PinnedSelection.Selection значение SelectionData.Selection
601   Объявляет — const FInstancedPropertyBag* Params = OverriddenInstanceParameters.Find(SelectionData.Selection.GetSelectedItemPath());
602   Если (Params)
604     Записывает в PinnedSelection.AssemblyParameters значение *Params
608   Если (SelectionData.Selection.ParentItemPath.IsEmpty())
611     Вызывает UnusedSlotsToPin.Remove(SelectionData.Selection.SlotName)
616 Перебор — for (const FName UnusedSlotName : UnusedSlotsToPin)
618   Объявляет — FMetaHumanPinnedSlotSelection& PinnedSelection = Result.AddDefaulted_GetRef();
619   Записывает в PinnedSelection.Selection.SlotName значение UnusedSlotName
622 Возвращает Result
```

<a id="sym-494347"></a>

## UMetaHumanInstance::GetAssemblyInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 625 · function

```
TMap<FMetaHumanPaletteItemPath,FInstancedPropertyBag> UMetaHumanInstance::GetAssemblyInstanceParameters() const
```

Возвращает результат GetPostAssemblyParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает GetPostAssemblyParameters()
```

<a id="sym-494348"></a>

## UMetaHumanInstance::GetAssemblyParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 630 · function

```
TMap<FMetaHumanPaletteItemPath,FInstancedPropertyBag> UMetaHumanInstance::GetAssemblyParameters() const
```

AST с фрагментами · строки 630–672

```
632 Объявляет — TMap<FMetaHumanPaletteItemPath, FInstancedPropertyBag> Result;
634 Если (!Collection)
636   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "GetAssemblyParameters failed on MetaHuman Instance {Instance} because no Collection is set", GetPathName())
637   Возвращает Result
640 Объявляет — const FMetaHumanCollectionBuiltData& BuiltData = Collection->GetBuiltData();
641 Если (!BuiltData.IsValid())
643   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "GetAssemblyParameters failed on MetaHuman Instance {Instance} because the Collection is not built", GetPathName())
644   Возвращает Result
647 Вызывает Result.Reserve(BuiltData.PaletteBuiltData.ItemBuiltData.View().SortedElements.Num())
649 Объявляет — const FMetaHumanProcessedAssemblyOutput& ActiveOutput = GetActiveAssemblyOutput();
651 Перебор — for (const FMetaHumanPipelineBuiltDataCollectionPair& Pair : BuiltData.PaletteBuiltData.ItemBuiltData.View().SortedElements)
653   Если (Pair.Value.AssemblyParameters.IsValid())
655     Вызывает Result.Add(Pair.Key, Pair.Value.AssemblyParameters)
657   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS else if (ActiveOutput.ItemsUsingDeprecatedInstanceParameters.Contains(Pair.Key))
662   Объявляет — const FMetaHumanPostAssemblyParameterOutput* PAPOutput = ActiveOutput.PostAssemblyParametersFromPipeline.View().Find(Pair.Key);
663   Если (PAPOutput)
665     Вызывает Result.Add(Pair.Key, PAPOutput->Parameters)
668   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
671 Возвращает Result
```

<a id="sym-494349"></a>

## UMetaHumanInstance::GetPostAssemblyParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 674 · function

```
TMap<FMetaHumanPaletteItemPath,FInstancedPropertyBag> UMetaHumanInstance::GetPostAssemblyParameters() const
```

AST · строки 674–687

```
676 Объявляет — TMap<FMetaHumanPaletteItemPath, FInstancedPropertyBag> Result;
678 Объявляет — const FMetaHumanPostAssemblyParameterOutputCollectionView PostAssemblyParameterView = GetActiveAssemblyOutput().PostAssemblyParametersFromPipeline.View();
679 Вызывает Result.Reserve(PostAssemblyParameterView.SortedElements.Num())
681 Перебор — for (const FMetaHumanPostAssemblyParameterOutputCollectionPair& ParamWithContext : PostAssemblyParameterView.SortedElements)
683   Вызывает Result.Add(ParamWithContext.Key, ParamWithContext.Value.Parameters)
686 Возвращает Result
```

<a id="sym-494350"></a>

## UMetaHumanInstance::GetOverriddenInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 689 · function

```
TMap<FMetaHumanPaletteItemPath,FInstancedPropertyBag> UMetaHumanInstance::GetOverriddenInstanceParameters() const
```

AST · строки 689–699

```
691 Объявляет — TMap<FMetaHumanPaletteItemPath, FInstancedPropertyBag> Result = OverriddenInstanceParameters;
693 Если (OverriddenCollectionInstanceParameters.IsValid())
695   Вызывает Result.Add(FMetaHumanPaletteItemPath::Collection, OverriddenCollectionInstanceParameters)
698 Возвращает Result
```

<a id="sym-494351"></a>

## UMetaHumanInstance::GetCurrentInstanceParametersForItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 701 · function

```
FInstancedPropertyBag UMetaHumanInstance::GetCurrentInstanceParametersForItem(const FMetaHumanPaletteItemPath & ItemPath) const
```

AST с фрагментами · строки 701–757

```
703 Если (!Collection)
705   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "GetCurrentInstanceParametersForItem failed on MetaHuman Instance {Instance} because no Collection is set", GetPathName())
706   Возвращает FInstancedPropertyBag()
709 Объявляет — const FMetaHumanCollectionBuiltData& BuiltData = Collection->GetBuiltData();
710 Если (!BuiltData.IsValid())
712   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "GetCurrentInstanceParametersForItem failed on MetaHuman Instance {Instance} because the Collection is not built", GetPathName())
713   Возвращает FInstancedPropertyBag()
716 Объявляет — const FInstancedPropertyBag* OriginalParameters = nullptr;
718 Объявляет — const FMetaHumanProcessedAssemblyOutput& ActiveOutput = GetActiveAssemblyOutput();
720 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ActiveOutput.ItemsUsingDeprecatedInstanceParameters.Contains(ItemPath))
725 Объявляет — const FMetaHumanPostAssemblyParameterOutput* PAPOutput = ActiveOutput.PostAssemblyParametersFromPipeline.View().Find(ItemPath);
726 Если (PAPOutput)
728   Записывает в OriginalParameters значение &PAPOutput->Parameters
731 Вложенное определение — else
743 Если (!OriginalParameters)
745   Возвращает FInstancedPropertyBag()
748 Объявляет — const FInstancedPropertyBag* OverriddenParameters = ItemPath.IsEmpty() ? &OverriddenCollectionInstanceParameters : OverriddenInstanceParameters.Find(ItemPath);
749 Если (!OverriddenParameters || !OverriddenParameters->IsValid())
751   Возвращает *OriginalParameters
754 Объявляет — FInstancedPropertyBag Result = *OriginalParameters;
755 Вызывает Result.CopyMatchingValuesByName(*OverriddenParameters)
756 Возвращает Result
```

<a id="sym-494352"></a>

## UMetaHumanInstance::OverrideInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 759 · function

```
EMetaHumanInstanceParameterOverrideResult UMetaHumanInstance::OverrideInstanceParameters(const FMetaHumanPaletteItemPath & ItemPath,const FInstancedPropertyBag & NewParameters)
```

AST с фрагментами · строки 759–974

```
761 Объявляет — EMetaHumanInstanceParameterOverrideResult Result = EMetaHumanInstanceParameterOverrideResult::NoParametersWereModified;
763 Если (!CanModifyInstance(TEXT("OverrideInstanceParameters")))
765   Возвращает Result
768 Если (!NewParameters.GetPropertyBagStruct() || NewParameters.GetPropertyBagStruct()->GetPropertyDescs().Num() == 0)
771   Возвращает Result
774 Объявляет — FInstancedPropertyBag& OverriddenParameters = ItemPath.IsEmpty() ? OverriddenCollectionInstanceParameters : OverriddenInstanceParameters.FindOrAdd(ItemPath);
777 Если (OverriddenParameters.IsValid())
779   Если (NewParameters.GetPropertyBagStruct() == OverriddenParameters.GetPropertyBagStruct())
782     Вызывает NewParameters.GetPropertyBagStruct()->CopyScriptStruct( OverriddenParameters.GetMutableValue().GetMemory(), NewParameters.GetValue().GetMemory())
786   Иначе
792     Объявляет — const EPropertyBagAlterationResult AddResult = OverriddenParameters.AddProperties(NewParameters.GetPropertyBagStruct()->GetPropertyDescs());
793     Если (AddResult != EPropertyBagAlterationResult::Success)
795       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "OverrideInstanceParameters: Failed to merge the provided parameters with the existing parameters for {ItemPath}: {Reason}", ItemPath.ToDebugString(), StaticEnum<EPropertyBagAlterationResult>()->GetNameStringByValue(static_cast<int64>(AddResult)))
800       Возвращает Result
804     Вызывает OverriddenParameters.CopyMatchingValuesByName(NewParameters)
807 Иначе
810   Записывает в OverriddenParameters значение NewParameters
818 Если (!Collection || !Collection->GetBuiltData().IsValid())
821   Обновляет Result операцией |= с EMetaHumanInstanceParameterOverrideResult::UnrecognizedParametersWereStored
822   Возвращает Result
827 Объявляет — const FMetaHumanPipelineBuiltData* ItemBuiltData = Collection->GetBuiltData().PaletteBuiltData.ItemBuiltData.View().Find(ItemPath);
828 Если (!ItemBuiltData)
830   Обновляет Result операцией |= с EMetaHumanInstanceParameterOverrideResult::UnrecognizedParametersWereStored
831   Возвращает Result
834 Если (!ItemPath.IsEmpty())
842   Объявляет — const UMetaHumanCharacterPalette* ContainingPalette = nullptr;
843   Объявляет — FMetaHumanCharacterPaletteItem Item;
844   Если (!ensure(Collection->TryResolveItem(ItemPath, ContainingPalette, Item)))
846     Обновляет Result операцией |= с EMetaHumanInstanceParameterOverrideResult::UnrecognizedParametersWereStored
847     Возвращает Result
851 Объявляет — FMetaHumanProcessedAssemblyOutput& ActiveOutput = GetActiveAssemblyOutput();
853 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ActiveOutput.ItemsUsingDeprecatedInstanceParameters.Contains(ItemPath))
856 Обновляет Result операцией |= с ApplyOverriddenInstanceParameters(ItemPath)
857 Возвращает Result
859 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS auto IsPropertyCompatibleWithPipeline = [](const FInstancedPropertyBag& PipelinePropertyBag, const FPropertyBagPropertyDesc& Property) { const FPropertyBagPropertyDesc* PipelineProperty = PipelinePropertyBag.FindPropertyDescByName(Property.Name); return PipelineProperty && PipelineProperty->CompatibleType(Property); };
868 Объявляет — bool bAreAllNewParamsPostAssemblyParams = false;
870 Объявляет — const FMetaHumanPostAssemblyParameterOutput* PostAssemblyParam = ActiveOutput.PostAssemblyParametersFromPipeline.View().Find(ItemPath);
871 Если (PostAssemblyParam)
873   Вызывает check(ActiveOutput.AssemblyOutput.IsValid())
875   Записывает в bAreAllNewParamsPostAssemblyParams значение true
876   Перебор — for (const FPropertyBagPropertyDesc& NewProperty : NewParameters.GetPropertyBagStruct()->GetPropertyDescs())
878     Если (!IsPropertyCompatibleWithPipeline(PostAssemblyParam->Parameters, NewProperty))
880       Записывает в bAreAllNewParamsPostAssemblyParams значение false
881       Выходит из ближайшего цикла или switch — break;
885   Если (bAreAllNewParamsPostAssemblyParams)
889     Вызывает Collection->GetPipeline()->SetPostAssemblyParameters( Collection, ActiveOutput.PostAssemblyParametersFromPipeline.View(), ItemPath, NewParameters, ActiveOutput.AssemblyOutput)
896     Обновляет Result операцией |= с EMetaHumanInstanceParameterOverrideResult::PostAssemblyParametersWereModified
898   Иначе
903     Объявляет — TArray<FPropertyBagPropertyDesc> CompatibleNewParameterProperties;
904     Вызывает CompatibleNewParameterProperties.Reserve(NewParameters.GetPropertyBagStruct()->GetPropertyDescs().Num())
906     Перебор — for (const FPropertyBagPropertyDesc& NewProperty : NewParameters.GetPropertyBagStruct()->GetPropertyDescs())
908       Если (IsPropertyCompatibleWithPipeline(PostAssemblyParam->Parameters, NewProperty))
910         Вызывает CompatibleNewParameterProperties.Add(NewProperty)
914     Если (CompatibleNewParameterProperties.Num() > 0)
916       Объявляет — FInstancedPropertyBag CompatibleNewParameters;
917       Вызывает verify(CompatibleNewParameters.AddProperties(CompatibleNewParameterProperties) == EPropertyBagAlterationResult::Success)
918       Вызывает CompatibleNewParameters.CopyMatchingValuesByName(NewParameters)
920       Вызывает Collection->GetPipeline()->SetPostAssemblyParameters( Collection, ActiveOutput.PostAssemblyParametersFromPipeline.View(), ItemPath, CompatibleNewParameters, ActiveOutput.AssemblyOutput)
927       Обновляет Result операцией |= с EMetaHumanInstanceParameterOverrideResult::PostAssemblyParametersWereModified
932 Если (!bAreAllNewParamsPostAssemblyParams)
939   Перебор — for (const FPropertyBagPropertyDesc& NewProperty : NewParameters.GetPropertyBagStruct()->GetPropertyDescs())
941     Если (PostAssemblyParam && IsPropertyCompatibleWithPipeline(PostAssemblyParam->Parameters, NewProperty))
944       Вызывает check(Result & EMetaHumanInstanceParameterOverrideResult::PostAssemblyParametersWereModified)
945       Переходит к следующей итерации — continue;
948     Если (IsPropertyCompatibleWithPipeline(ItemBuiltData->AssemblyParameters, NewProperty))
951       Обновляет Result операцией |= с EMetaHumanInstanceParameterOverrideResult::ReassemblyRequiredToApplyNewParameters
953       Вызывает ClearAssemblyOutput()
955     Иначе
958       Обновляет Result операцией |= с EMetaHumanInstanceParameterOverrideResult::UnrecognizedParametersWereStored
961     Объявляет — const EMetaHumanInstanceParameterOverrideResult BothPossibleResults = EMetaHumanInstanceParameterOverrideResult::ReassemblyRequiredToApplyNewParameters | EMetaHumanInstanceParameterOverrideResult::UnrecognizedParametersWereStored;
966     Если ((Result & BothPossibleResults) == BothPossibleResults)
968       Выходит из ближайшего цикла или switch — break;
973 Возвращает Result
```

<a id="sym-494353"></a>

## UMetaHumanInstance::OverrideInstanceParameters::__anon476fe95c0902

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 862 · function

```
UMetaHumanInstance::OverrideInstanceParameters::__anon476fe95c0902(const FInstancedPropertyBag& PipelinePropertyBag, const FPropertyBagPropertyDesc& Property)
```

Лямбда AST · строки 862–866

```
861 Захват лямбды — []
863 Объявляет — const FPropertyBagPropertyDesc* PipelineProperty = PipelinePropertyBag.FindPropertyDescByName(Property.Name);
864 Возвращает PipelineProperty && PipelineProperty->CompatibleType(Property)
```

<a id="sym-494354"></a>

## UMetaHumanInstance::ClearAllOverriddenInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 976 · function

```
void UMetaHumanInstance::ClearAllOverriddenInstanceParameters()
```

AST · строки 976–987

```
978 Если (!CanModifyInstance(TEXT("ClearAllOverriddenInstanceParameters")))
980   Завершает вызов без значения
983 Вызывает OverriddenInstanceParameters.Reset()
984 Вызывает OverriddenCollectionInstanceParameters.Reset()
986 Вызывает ClearAssemblyOutput()
```

<a id="sym-494355"></a>

## UMetaHumanInstance::ClearOverriddenInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 989 · function

```
void UMetaHumanInstance::ClearOverriddenInstanceParameters(const FMetaHumanPaletteItemPath & ItemPath)
```

AST · строки 989–1006

```
991 Если (!CanModifyInstance(TEXT("ClearOverriddenInstanceParameters")))
993   Завершает вызов без значения
996 Если (ItemPath == FMetaHumanPaletteItemPath::Collection)
998   Вызывает OverriddenCollectionInstanceParameters.Reset()
1000 Иначе
1002   Вызывает OverriddenInstanceParameters.Remove(ItemPath)
1005 Вызывает ClearAssemblyOutput()
```

<a id="sym-494356"></a>

## UMetaHumanInstance::TryUnpack

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1009 · function

```
bool UMetaHumanInstance::TryUnpack(const FString & TargetFolder)
```

AST · строки 1009–1024

```
1011 Если (!Collection)
1013   Возвращает false
1016 Объявляет — const UMetaHumanCollectionEditorPipeline* Pipeline = Collection->GetEditorPipeline();
1017 Если (!Pipeline)
1019   Возвращает false
1022 Объявляет — FMetaHumanProcessedAssemblyOutput& ActiveOutput = GetActiveAssemblyOutput();
1023 Возвращает Pipeline->TryUnpackInstanceAssets(this, ActiveOutput.AssemblyOutput, ActiveOutput.AssemblyAssetMetadata, TargetFolder)
```

<a id="sym-494357"></a>

## UMetaHumanInstance::NotifyAssemblyOutputInvalidated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1026 · function

```
void UMetaHumanInstance::NotifyAssemblyOutputInvalidated()
```

AST · строки 1026–1066

```
1028 Если (!GEditor)
1030   Завершает вызов без значения
1040 Объявляет — UWorld* const EditorWorld = GEditor->GetEditorWorldContext().World();
1041 Если (!EditorWorld || EditorWorld->WorldType != EWorldType::Editor)
1044   Завершает вызов без значения
1047 Цикл — for (TActorIterator<AActor> ActorIt(EditorWorld); ActorIt; ++ActorIt)
1049   Объявляет — AActor* const Actor = *ActorIt;
1050   Если (!Actor || !Actor->Implements<UMetaHumanCharacterActorInterface>())
1053     Переходит к следующей итерации — continue;
1056   Объявляет — UMetaHumanInstance* const ActorInstance = IMetaHumanCharacterActorInterface::Execute_GetMetaHumanInstance(Actor);
1057   Если (ActorInstance != this)
1059     Переходит к следующей итерации — continue;
1062   Вызывает Actor->Modify()
1064   Вызывает IMetaHumanCharacterActorInterface::Execute_SetMetaHumanInstance(Actor, this)
```

<a id="sym-494358"></a>

## UMetaHumanInstance::PreSave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1068 · function

```
void UMetaHumanInstance::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1068–1129

```
1070 Вызывает Super::PreSave(ObjectSaveContext)
1072 Вызывает RemoveStaleOverriddenInstanceParameters()
1079 Вызывает ValidateAndSanitizeSlotSelections(/*bShouldRemoveMissingItemSelections*/ true)
1084 Если (!ensure(!bIsAssemblyOutputCooked))
1086   Завершает вызов без значения
1089 Если (ObjectSaveContext.IsCooking())
1091   Объявляет — const EMetaHumanInstanceCookBehavior Resolved = ResolveShouldCookAsAssembled();
1092   Если (Resolved == EMetaHumanInstanceCookBehavior::Yes)
1094     Если (!RuntimeAssemblyOutput.IsValid())
1105       Вызывает static_cast<void>(GetAssemblyOutput())
1106       Записывает в RuntimeAssemblyOutput значение EditorAssemblyOutput
1108       Если (!RuntimeAssemblyOutput.IsValid())
1110         Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "Cook-time assembly failed for Instance {Instance}. RuntimeAssemblyOutput will be empty in the cooked package.", GetPathName())
1116   Иначе
1119     Записывает в RuntimeAssemblyOutput значение FMetaHumanProcessedAssemblyOutput()
1122 Иначе
1127   Записывает в RuntimeAssemblyOutput значение FMetaHumanProcessedAssemblyOutput()
```

<a id="sym-494359"></a>

## UMetaHumanInstance::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1131 · function

```
void UMetaHumanInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1131–1139

```
1133 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1135 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaHumanInstance, ShouldCookAsAssembled))
1137   Вызывает RefreshWillCookAsAssembled()
```

<a id="sym-494360"></a>

## UMetaHumanInstance::RemoveStaleOverriddenInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1141 · function

```
void UMetaHumanInstance::RemoveStaleOverriddenInstanceParameters()
```

AST · строки 1141–1165

```
1143 Если (!Collection)
1145   Завершает вызов без значения
1148 Цикл — for (TMap<FMetaHumanPaletteItemPath, FInstancedPropertyBag>::TIterator It = OverriddenInstanceParameters.CreateIterator(); It; ++It)
1150   Объявляет — const UMetaHumanCharacterPalette* ContainingPalette = nullptr;
1151   Объявляет — FMetaHumanCharacterPaletteItem Item;
1160   Если (!Collection->TryResolveItem(It.Key(), ContainingPalette, Item))
1162     Вызывает It.RemoveCurrent()
```

<a id="sym-494361"></a>

## UMetaHumanInstance::ResolveShouldCookAsAssembled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1167 · function

```
EMetaHumanInstanceCookBehavior UMetaHumanInstance::ResolveShouldCookAsAssembled() const
```

AST · строки 1167–1192

```
1169 Если (Collection && Collection->GetDefaultInstance() == this)
1173   Возвращает EMetaHumanInstanceCookBehavior::No
1176 Если (ShouldCookAsAssembled != EMetaHumanInstanceCookBehavior::PipelineDefault)
1178   Возвращает ShouldCookAsAssembled
1181 Если (Collection)
1183   Если (const UMetaHumanCollectionEditorPipeline* EditorPipeline = Collection->GetEditorPipeline())
1185     Возвращает EditorPipeline->ShouldCookInstanceAsAssembled(this) ? EMetaHumanInstanceCookBehavior::Yes : EMetaHumanInstanceCookBehavior::No
1191 Возвращает EMetaHumanInstanceCookBehavior::PipelineDefault
```

<a id="sym-494362"></a>

## UMetaHumanInstance::RefreshWillCookAsAssembled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1194 · function

```
void UMetaHumanInstance::RefreshWillCookAsAssembled()
```

AST · строки 1194–1203

```
1196 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1201   Записывает в WillCookAsAssembled значение ResolveShouldCookAsAssembled()
```

<a id="sym-494363"></a>

## UMetaHumanInstance::MarkAssemblyOutputSubobjectsAsTransient

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1205 · function

```
void UMetaHumanInstance::MarkAssemblyOutputSubobjectsAsTransient()
```

AST · строки 1205–1217

```
1207 Объявляет — const TSet<UObject*> Subobjects = UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromStruct( FMetaHumanProcessedAssemblyOutput::StaticStruct(), &EditorAssemblyOutput, this, /*bRecursive=*/ true);
1213 Перебор — for (UObject* Obj : Subobjects)
1215   Вызывает Obj->SetFlags(RF_Transient)
```

<a id="sym-494364"></a>

## UMetaHumanInstance::MoveAssemblyOutputSubobjectsToTransientPackage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1219 · function

```
void UMetaHumanInstance::MoveAssemblyOutputSubobjectsToTransientPackage()
```

AST · строки 1219–1237

```
1221 Объявляет — const TSet<UObject*> Subobjects = UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromStruct( FMetaHumanProcessedAssemblyOutput::StaticStruct(), &EditorAssemblyOutput, this, /*bRecursive=*/ true);
1227 Объявляет — UPackage* const TransientPackage = GetTransientPackage();
1229 Перебор — for (UObject* Obj : Subobjects)
1231   Вызывает Obj->SetFlags(RF_Transient)
1235   Вызывает Obj->Rename(nullptr, TransientPackage, REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty)
```

<a id="sym-494365"></a>

## UMetaHumanInstance::ValidateAndSanitizeSlotSelections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1240 · function

```
void UMetaHumanInstance::ValidateAndSanitizeSlotSelections(bool bShouldRemoveMissingItemSelections)
```

AST · строки 1240–1315

```
1242 Цикл — for (int32 Index = SlotSelections.Num() - 1; Index >= 0; Index--)
1244   Объявляет — const FMetaHumanPipelineSlotSelectionData& Candidate = SlotSelections[Index];
1248   Объявляет — bool bIsDuplicate = false;
1249   Цикл — for (int32 EarlierIndex = 0; EarlierIndex < Index; EarlierIndex++)
1251     Если (SlotSelections[EarlierIndex].Selection == Candidate.Selection)
1253       Записывает в bIsDuplicate значение true
1254       Выходит из ближайшего цикла или switch — break;
1258   Если (bIsDuplicate)
1260     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Warning, "Removing duplicate slot selection from Instance {Instance}: ParentItemPath={ParentItemPath} SlotName={SlotName} SelectedItem={SelectedItem}", GetPathName(), Candidate.Selection.ParentItemPath.ToDebugString(), Candidate.Selection.SlotName.ToString(), Candidate.Selection.SelectedItem.ToDebugString())
1267     Вызывает SlotSelections.RemoveAt(Index)
1268     Переходит к следующей итерации — continue;
1272   Если (Collection)
1274     Объявляет — const UMetaHumanCharacterPalette* ContainingPalette = nullptr;
1275     Объявляет — FMetaHumanCharacterPaletteItem Item;
1276     Объявляет — const FMetaHumanPaletteItemPath SelectedItemPath = Candidate.Selection.GetSelectedItemPath();
1277     Если (!Collection->TryResolveItem(SelectedItemPath, ContainingPalette, Item))
1279       Если (bShouldRemoveMissingItemSelections)
1281         Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Warning, "Removing slot selection with missing item from Instance {Instance}. SelectedItem={SelectedItem} is missing from Collection {Collection}.", GetPathName(), Candidate.Selection.SelectedItem.ToDebugString(), Collection->GetPathName())
1287         Вызывает SlotSelections.RemoveAt(Index)
1289       Иначе
1291         Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Warning, "Instance {Instance} references item {SelectedItem}, which is missing from Collection {Collection}.", GetPathName(), Candidate.Selection.SelectedItem.ToDebugString(), Collection->GetPathName())
1298       Переходит к следующей итерации — continue;
1301     Если (Item.SlotName != Candidate.Selection.SlotName)
1303       Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Warning, "Removing slot selection from Instance {Instance} with mismatched slot name. SelectedItem={SelectedItem} is authored for slot {AuthoredSlot} but the selection targets slot {SelectionSlot}.", GetPathName(), Candidate.Selection.SelectedItem.ToDebugString(), Item.SlotName.ToString(), Candidate.Selection.SlotName.ToString())
1310       Вызывает SlotSelections.RemoveAt(Index)
1311       Переходит к следующей итерации — continue;
```

<a id="sym-494366"></a>

## UMetaHumanInstance::PostLoad

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1317 · function

```
void UMetaHumanInstance::PostLoad()
```

AST · строки 1317–1339

```
1319 Вызывает Super::PostLoad()
1321 Ветка препроцессора — #if WITH_EDITOR
1323   Вызывает RemoveStaleOverriddenInstanceParameters()
1324   Вызывает ValidateAndSanitizeSlotSelections(/*bShouldRemoveMissingItemSelections*/ true)
1326   Вызывает RefreshWillCookAsAssembled()
1331 Объявляет — const UPackage* const InstancePackage = GetPackage();
1332 Если (InstancePackage && InstancePackage->HasAnyPackageFlags(PKG_Cooked) && RuntimeAssemblyOutput.IsValid())
1336   Записывает в bIsAssemblyOutputCooked значение true
```

<a id="sym-494367"></a>

## UMetaHumanInstance::ApplyOverriddenInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1341 · function

```
EMetaHumanInstanceParameterOverrideResult UMetaHumanInstance::ApplyOverriddenInstanceParameters(const FMetaHumanPaletteItemPath & ItemPath) const
```

AST с фрагментами · строки 1341–1398

```
1343 Объявляет — const FInstancedPropertyBag* OverriddenParameters = ItemPath.IsEmpty() ? &OverriddenCollectionInstanceParameters : OverriddenInstanceParameters.Find(ItemPath);
1345 Объявляет — const FMetaHumanProcessedAssemblyOutput& ActiveOutput = GetActiveAssemblyOutput();
1347 Если (!OverriddenParameters || !OverriddenParameters->IsValid() || !Collection || !ActiveOutput.AssemblyOutput.IsValid())
1352   Возвращает EMetaHumanInstanceParameterOverrideResult::NoParametersWereModified
1355 Объявляет — const FMetaHumanPostAssemblyParameterOutput* PostAssemblyParameters = ActiveOutput.PostAssemblyParametersFromPipeline.View().Find(ItemPath);
1356 Если (!PostAssemblyParameters)
1359   Возвращает EMetaHumanInstanceParameterOverrideResult::NoParametersWereModified
1362 Объявляет — const UMetaHumanCharacterPipeline* ParameterPipeline = nullptr;
1363 Если (!Collection->TryResolvePipeline(ItemPath, ParameterPipeline))
1365   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "ItemPath {ItemPath} couldn't be resolved to an item in Collection {Collection} while applying overridden Instance Parameters", ItemPath.ToDebugString(), GetPathNameSafe(Collection))
1370   Возвращает EMetaHumanInstanceParameterOverrideResult::NoParametersWereModified
1375 Если (PostAssemblyParameters->Parameters.GetPropertyBagStruct() == OverriddenParameters->GetPropertyBagStruct())
1378   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ParameterPipeline->SetInstanceParameters(PostAssemblyParameters->ParameterContext, *OverriddenParameters);
1380   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1382 Иначе
1388   Объявляет — FInstancedPropertyBag TempParameters = PostAssemblyParameters->Parameters;
1390   Вызывает TempParameters.CopyMatchingValuesByName(*OverriddenParameters)
1392   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ParameterPipeline->SetInstanceParameters(PostAssemblyParameters->ParameterContext, TempParameters);
1394   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1397 Возвращает EMetaHumanInstanceParameterOverrideResult::PostAssemblyParametersWereModified
```

<a id="sym-494368"></a>

## UMetaHumanInstance::GetActiveAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1400 · function

```
const FMetaHumanProcessedAssemblyOutput & UMetaHumanInstance::GetActiveAssemblyOutput() const
```

Границы Ctags · строки 1400–1407

```
1402 Ветка препроцессора — #if WITH_EDITOR
1403   Возвращает EditorAssemblyOutput
1404   Ветка препроцессора — #else
1405     Возвращает RuntimeAssemblyOutput
```

<a id="sym-494369"></a>

## UMetaHumanInstance::GetActiveAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1409 · function

```
FMetaHumanProcessedAssemblyOutput & UMetaHumanInstance::GetActiveAssemblyOutput()
```

Границы Ctags · строки 1409–1416

```
1411 Ветка препроцессора — #if WITH_EDITOR
1412   Возвращает EditorAssemblyOutput
1413   Ветка препроцессора — #else
1414     Возвращает RuntimeAssemblyOutput
```

<a id="sym-494370"></a>

## UMetaHumanInstance::CanModifyInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstance.cpp, строка 1418 · function

```
bool UMetaHumanInstance::CanModifyInstance(const TCHAR * DebugOperationName) const
```

AST · строки 1418–1446

```
1420 Если (bIsAssemblyOutputCooked)
1422   Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "{Operation} is not permitted on Instance {Instance} because its assembly output was baked into the cooked package.", DebugOperationName, GetPathName())
1426   Возвращает false
1429 Ветка препроцессора — #if WITH_EDITOR
1430   Если (IsAssembled() && IsRunningCookCommandlet() && ResolveShouldCookAsAssembled() == EMetaHumanInstanceCookBehavior::Yes)
1437     Вызывает UE_LOGFMT(LogMetaHumanCharacterPalette, Error, "{Operation} is not permitted on Instance {Instance} during cooking.", DebugOperationName, GetPathName())
1441     Возвращает false
1445 Возвращает true
```

<a id="sym-494371"></a>

## FMetaHumanInstanceParameterCollection::Edit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstanceParameterCollection.cpp, строка 5 · function

```
FMetaHumanInstanceParameterCollectionEditor FMetaHumanInstanceParameterCollection::Edit()
```

Возвращает результат FMetaHumanInstanceParameterCollectionEditor с аргументами SortedElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5–8

```
7 Возвращает FMetaHumanInstanceParameterCollectionEditor(SortedElements)
```

<a id="sym-494372"></a>

## FMetaHumanInstanceParameterCollection::View

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstanceParameterCollection.cpp, строка 10 · function

```
FMetaHumanInstanceParameterCollectionView FMetaHumanInstanceParameterCollection::View() const
```

AST · строки 10–13

```
12 Возвращает FMetaHumanInstanceParameterCollectionView(MakeConstArrayView(SortedElements))
```

<a id="sym-494373"></a>

## FMetaHumanInstanceParameterCollection::PostSerialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanInstanceParameterCollection.cpp, строка 15 · function

```
void FMetaHumanInstanceParameterCollection::PostSerialize(const FArchive & Ar)
```

AST · строки 15–18

```
17 Вызывает Edit().PostSerialize(Ar)
```

<a id="sym-494374"></a>

## UMetaHumanItemEditorPipeline::BuildItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemEditorPipeline.cpp, строка 12 · function

```
void UMetaHumanItemEditorPipeline::BuildItem(const FMetaHumanPaletteItemPath & ItemPath,TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem,const FInstancedStruct & BuildInput,TConstArrayView<FMetaHumanPinnedSlotSelection> SortedPinnedSlotSelections,TConstArrayView<FMetaHumanPaletteItemPath> SortedItemsToExclude,FMetaHumanPaletteBuildCacheEntry & BuildCache,EMetaHumanCharacterPaletteBuildQuality Quality,ITargetPlatform * TargetPlatform,TNotNull<UObject * > OuterForGeneratedObjects,const FOnBuildComplete & OnComplete) const
```

AST · строки 12–37

```
24 Объявляет — const FBuildItemParams Params { .ItemPath = ItemPath, .WardrobeItem = WardrobeItem, .Quality = Quality, .OuterForGeneratedObjects = OuterForGeneratedObjects, .BuildInput = BuildInput, .SortedPinnedSlotSelections = SortedPinnedSlotSelections, .SortedItemsToExclude = SortedItemsToExclude };
35 Объявляет — FMetaHumanPaletteBuiltData BuiltData = BuildItem(Params).GetResult();
36 Вызывает OnComplete.ExecuteIfBound(MoveTemp(BuiltData))
```

<a id="sym-494375"></a>

## UMetaHumanItemEditorPipeline::BuildItemSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemEditorPipeline.cpp, строка 39 · function

```
void UMetaHumanItemEditorPipeline::BuildItemSynchronous(const FBuildItemParams & Params,FMetaHumanPaletteBuiltData & OutBuiltData) const
```

AST · строки 39–42

```
41 Записывает в OutBuiltData значение BuildItem(Params).GetResult()
```

<a id="sym-494376"></a>

## UMetaHumanItemEditorPipeline::BuildItemSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemEditorPipeline.cpp, строка 44 · function

```
void UMetaHumanItemEditorPipeline::BuildItemSynchronous(const FMetaHumanPaletteItemPath & ItemPath,TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem,const FInstancedStruct & BuildInput,TConstArrayView<FMetaHumanPinnedSlotSelection> SortedPinnedSlotSelections,TConstArrayView<FMetaHumanPaletteItemPath> SortedItemsToExclude,FMetaHumanPaletteBuildCacheEntry & BuildCache,EMetaHumanCharacterPaletteBuildQuality Quality,ITargetPlatform * TargetPlatform,TNotNull<UObject * > OuterForGeneratedObjects,FMetaHumanPaletteBuiltData & OutBuiltData) const
```

AST · строки 44–68

```
56 Объявляет — const FBuildItemParams Params { .ItemPath = ItemPath, .WardrobeItem = WardrobeItem, .Quality = Quality, .OuterForGeneratedObjects = OuterForGeneratedObjects, .BuildInput = BuildInput, .SortedPinnedSlotSelections = SortedPinnedSlotSelections, .SortedItemsToExclude = SortedItemsToExclude };
67 Вызывает BuildItemSynchronous(Params, OutBuiltData)
```

<a id="sym-494377"></a>

## UMetaHumanItemEditorPipeline::TryUnpackItemAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemEditorPipeline.cpp, строка 70 · function

```
bool UMetaHumanItemEditorPipeline::TryUnpackItemAssets(TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem,const FMetaHumanPaletteItemPath & BaseItemPath,FMetaHumanPipelineBuiltDataCollectionMutableView ItemBuiltData,const FString & UnpackFolder,const FTryUnpackObjectDelegate & TryUnpackObjectDelegate) const
```

Возвращает результат UE::MetaHuman::UnpackUtilities::TryUnpackItemAssetsFromMetaData с аргументами  BaseItemPath, ItemBuiltData, UnpackFolder, TryUnpackObjectDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–84

```
79 Возвращает UE::MetaHuman::UnpackUtilities::TryUnpackItemAssetsFromMetaData( BaseItemPath, ItemBuiltData, UnpackFolder, TryUnpackObjectDelegate)
```

<a id="sym-494378"></a>

## UMetaHumanItemEditorPipeline::GetRuntimePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemEditorPipeline.cpp, строка 86 · function

```
TNotNull<const UMetaHumanItemPipeline * > UMetaHumanItemEditorPipeline::GetRuntimePipeline() const
```

AST · строки 86–93

```
92 Возвращает CastChecked<UMetaHumanItemPipeline>(GetOuter())
```

<a id="sym-494379"></a>

## UMetaHumanItemEditorPipeline::GetRuntimeCharacterPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemEditorPipeline.cpp, строка 95 · function

```
TNotNull<const UMetaHumanCharacterPipeline * > UMetaHumanItemEditorPipeline::GetRuntimeCharacterPipeline() const
```

Возвращает результат GetRuntimePipeline без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает GetRuntimePipeline()
```

<a id="sym-494380"></a>

## UMetaHumanItemPipeline::GetMutableEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemPipeline.cpp, строка 11 · function

```
UMetaHumanItemEditorPipeline * UMetaHumanItemPipeline::GetMutableEditorPipeline()
```

AST · строки 11–14

```
13 Возвращает const_cast<UMetaHumanItemEditorPipeline*>(GetEditorPipeline())
```

<a id="sym-494381"></a>

## UMetaHumanItemPipeline::AssembleItemSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemPipeline.cpp, строка 17 · function

```
void UMetaHumanItemPipeline::AssembleItemSynchronous(const FAssembleItemParams & Params,FMetaHumanAssemblyOutput & OutAssemblyOutput) const
```

AST · строки 17–30

```
19 Объявляет — FSharedEventRef Event;
21 Вызывает AssembleItem(Params, FOnAssemblyComplete::CreateLambda( [&OutAssemblyOutput, Event](FMetaHumanAssemblyOutput&& AssemblyOutput) { OutAssemblyOutput = MoveTemp(AssemblyOutput); Event->Trigger(); }))
29 Вызывает Event->Wait()
```

<a id="sym-494382"></a>

## UMetaHumanItemPipeline::AssembleItemSynchronous::__anonaa568b2c0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemPipeline.cpp, строка 24 · function

```
UMetaHumanItemPipeline::AssembleItemSynchronous::__anonaa568b2c0102(FMetaHumanAssemblyOutput&& AssemblyOutput)
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — [&OutAssemblyOutput, Event]
25 Записывает в OutAssemblyOutput значение MoveTemp(AssemblyOutput)
26 Вызывает Event->Trigger()
```

<a id="sym-494383"></a>

## UMetaHumanItemPipeline::AssembleItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemPipeline.cpp, строка 32 · function

```
void UMetaHumanItemPipeline::AssembleItem(const FMetaHumanPaletteItemPath & BaseItemPath,const TArray<FMetaHumanPipelineSlotSelectionData> & SlotSelections,const FMetaHumanPaletteBuiltData & ItemBuiltData,const FInstancedStruct & AssemblyInput,TNotNull<UObject * > OuterForGeneratedObjects,const FOnAssemblyComplete & OnComplete) const
```

AST · строки 32–50

```
40 Объявляет — const FAssembleItemParams Params { .BaseItemPath = BaseItemPath, .OuterForGeneratedObjects = OuterForGeneratedObjects, .ItemBuiltData = ItemBuiltData.ItemBuiltData.View().FilterByBasePath(BaseItemPath), .SortedSlotSelections = MakeConstArrayView(SlotSelections), .AssemblyInput = AssemblyInput };
49 Вызывает AssembleItem(Params, OnComplete)
```

<a id="sym-494384"></a>

## UMetaHumanItemPipeline::AssembleItemSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemPipeline.cpp, строка 52 · function

```
void UMetaHumanItemPipeline::AssembleItemSynchronous(const FMetaHumanPaletteItemPath & BaseItemPath,const TArray<FMetaHumanPipelineSlotSelectionData> & SlotSelections,const FMetaHumanPaletteBuiltData & ItemBuiltData,const FInstancedStruct & AssemblyInput,TNotNull<UObject * > OuterForGeneratedObjects,FMetaHumanAssemblyOutput & OutAssemblyOutput) const
```

AST · строки 52–70

```
60 Объявляет — const FAssembleItemParams Params { .BaseItemPath = BaseItemPath, .OuterForGeneratedObjects = OuterForGeneratedObjects, .ItemBuiltData = ItemBuiltData.ItemBuiltData.View().FilterByBasePath(BaseItemPath), .SortedSlotSelections = MakeConstArrayView(SlotSelections), .AssemblyInput = AssemblyInput };
69 Вызывает AssembleItemSynchronous(Params, OutAssemblyOutput)
```

<a id="sym-494385"></a>

## UMetaHumanItemPipeline::SetPostAssemblyParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemPipeline.cpp, строка 72 · function

```
void UMetaHumanItemPipeline::SetPostAssemblyParameters(const FSetPostAssemblyParametersParams & Params,FInstancedStruct & InOutItemAssemblyOutput) const
```

AST · строки 72–75

```
73 Пустое тело функции.
```

<a id="sym-494386"></a>

## UMetaHumanItemPipeline::AreSlotSelectionsAllowed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanItemPipeline.cpp, строка 77 · function

```
bool UMetaHumanItemPipeline::AreSlotSelectionsAllowed(const FMetaHumanPaletteItemPath & BaseItemPath,TArrayView<const FMetaHumanPipelineSlotSelection> SlotSelections,const FMetaHumanPaletteBuiltData & ItemBuiltData,FText & OutDisallowedReason) const
```

AST · строки 77–86

```
84 Записывает в OutDisallowedReason значение FText()
85 Возвращает true
```

<a id="sym-494387"></a>

## FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 7 · prototype

```
FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494388"></a>

## FMetaHumanPaletteItemKey::~FMetaHumanPaletteItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 8 · prototype

```
FMetaHumanPaletteItemKey::~FMetaHumanPaletteItemKey()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494389"></a>

## FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 9 · prototype

```
FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey(const FMetaHumanPaletteItemKey &)
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494390"></a>

## FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 10 · prototype

```
FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey(FMetaHumanPaletteItemKey &&)
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494391"></a>

## FMetaHumanPaletteItemKey::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 11 · prototype

```
FMetaHumanPaletteItemKey & FMetaHumanPaletteItemKey::operator =(const FMetaHumanPaletteItemKey &)
```

Явное объявление · строки 11–11

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494392"></a>

## FMetaHumanPaletteItemKey::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 12 · prototype

```
FMetaHumanPaletteItemKey & FMetaHumanPaletteItemKey::operator =(FMetaHumanPaletteItemKey &&)
```

Явное объявление · строки 12–12

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494393"></a>

## FMetaHumanPaletteItemKey::FromPrincipalAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 14 · function

```
FMetaHumanPaletteItemKey FMetaHumanPaletteItemKey::FromPrincipalAsset(const TSoftObjectPtr<UObject> & InPrincipalAsset,const FName & InVariation)
```

AST · строки 14–25

```
17 Вызывает check(!InPrincipalAsset.ToSoftObjectPath().IsSubobject())
19 Объявляет — FMetaHumanPaletteItemKey Result;
20 Записывает в Result.Variation значение InVariation
21 Записывает в Result.PrincipalAssetOrExternalWardrobeItem значение InPrincipalAsset
22 Записывает в Result.bReferencesExternalWardrobeItem значение false
24 Возвращает Result
```

<a id="sym-494394"></a>

## FMetaHumanPaletteItemKey::FromExternalWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 27 · function

```
FMetaHumanPaletteItemKey FMetaHumanPaletteItemKey::FromExternalWardrobeItem(const TSoftObjectPtr<UMetaHumanWardrobeItem> & InExternalWardrobeItem,const FName & InVariation)
```

AST · строки 27–37

```
29 Вызывает check(!InExternalWardrobeItem.ToSoftObjectPath().IsSubobject())
31 Объявляет — FMetaHumanPaletteItemKey Result;
32 Записывает в Result.Variation значение InVariation
33 Записывает в Result.PrincipalAssetOrExternalWardrobeItem значение InExternalWardrobeItem.ToSoftObjectPath()
34 Записывает в Result.bReferencesExternalWardrobeItem значение true
36 Возвращает Result
```

<a id="sym-494395"></a>

## FMetaHumanPaletteItemKey::ReferencesExternalWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 39 · function

```
bool FMetaHumanPaletteItemKey::ReferencesExternalWardrobeItem() const
```

AST · строки 39–44

```
43 Возвращает !PrincipalAssetOrExternalWardrobeItem.IsNull() && bReferencesExternalWardrobeItem
```

<a id="sym-494396"></a>

## FMetaHumanPaletteItemKey::TryGetPrincipalAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 46 · function

```
bool FMetaHumanPaletteItemKey::TryGetPrincipalAsset(FEditorOnlyAssetReference & OutPrincipalAsset) const
```

AST · строки 46–58

```
48 Если (bReferencesExternalWardrobeItem)
50   Вызывает OutPrincipalAsset.Reset()
51   Возвращает false
53 Иначе
55   Записывает в OutPrincipalAsset значение PrincipalAssetOrExternalWardrobeItem
56   Возвращает true
```

<a id="sym-494397"></a>

## FMetaHumanPaletteItemKey::TryGetExternalWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 60 · function

```
bool FMetaHumanPaletteItemKey::TryGetExternalWardrobeItem(FEditorOnlyAssetReference & OutWardrobeItem) const
```

AST · строки 60–72

```
62 Если (bReferencesExternalWardrobeItem)
64   Записывает в OutWardrobeItem значение PrincipalAssetOrExternalWardrobeItem
65   Возвращает true
67 Иначе
69   Вызывает OutWardrobeItem.Reset()
70   Возвращает false
```

<a id="sym-494398"></a>

## FMetaHumanPaletteItemKey::ReferencesSameAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 74 · function

```
bool FMetaHumanPaletteItemKey::ReferencesSameAsset(const FMetaHumanPaletteItemKey & Other) const
```

AST · строки 74–89

```
76 Если (IsNull() || Other.IsNull())
78   Возвращает false
81 Если (PrincipalAssetOrExternalWardrobeItem != Other.PrincipalAssetOrExternalWardrobeItem)
83   Возвращает false
87 Вызывает ensure(bReferencesExternalWardrobeItem == Other.bReferencesExternalWardrobeItem)
88 Возвращает true
```

<a id="sym-494399"></a>

## FMetaHumanPaletteItemKey::IsNull

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 91 · function

```
bool FMetaHumanPaletteItemKey::IsNull() const
```

Возвращает результат PrincipalAssetOrExternalWardrobeItem.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает PrincipalAssetOrExternalWardrobeItem.IsNull()
```

<a id="sym-494400"></a>

## FMetaHumanPaletteItemKey::Reset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 96 · function

```
void FMetaHumanPaletteItemKey::Reset()
```

AST · строки 96–101

```
100 Записывает в *this значение FMetaHumanPaletteItemKey()
```

<a id="sym-494401"></a>

## FMetaHumanPaletteItemKey::ToAssetNameString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 103 · function

```
FString FMetaHumanPaletteItemKey::ToAssetNameString() const
```

AST · строки 103–115

```
105 Объявляет — const FString PrincipalAssetName = PrincipalAssetOrExternalWardrobeItem.IsNull() ? TEXT("NoAsset") : PrincipalAssetOrExternalWardrobeItem.GetAssetName();
107 Если (Variation != NAME_None)
109   Возвращает PrincipalAssetName + TEXT("_") + Variation.ToString()
111 Иначе
113   Возвращает PrincipalAssetName
```

<a id="sym-494402"></a>

## FMetaHumanPaletteItemKey::ToDebugString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 117 · function

```
FString FMetaHumanPaletteItemKey::ToDebugString() const
```

AST · строки 117–120

```
119 Возвращает FString::Format(TEXT("(Asset={0},Variation=\"{1}\")"), { PrincipalAssetOrExternalWardrobeItem.ToString(), Variation.ToString() })
```

<a id="sym-494403"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 122 · function

```
bool operator ==(const FMetaHumanPaletteItemKey & A,const FMetaHumanPaletteItemKey & B)
```

AST · строки 122–141

```
124 Если (A.PrincipalAssetOrExternalWardrobeItem != B.PrincipalAssetOrExternalWardrobeItem)
126   Возвращает false
131 Если (A.PrincipalAssetOrExternalWardrobeItem.IsNull())
134   Возвращает true
138 Вызывает ensure(A.bReferencesExternalWardrobeItem == B.bReferencesExternalWardrobeItem)
140 Возвращает A.Variation == B.Variation
```

<a id="sym-494404"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 143 · function

```
bool operator !=(const FMetaHumanPaletteItemKey & A,const FMetaHumanPaletteItemKey & B)
```

AST · строки 143–146

```
145 Возвращает !(A == B)
```

<a id="sym-494405"></a>

## operator <

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemKey.cpp, строка 148 · function

```
bool operator <(const FMetaHumanPaletteItemKey & A,const FMetaHumanPaletteItemKey & B)
```

AST · строки 148–157

```
150 Если (A.PrincipalAssetOrExternalWardrobeItem.ToSoftObjectPath().FastLess(B.PrincipalAssetOrExternalWardrobeItem.ToSoftObjectPath()))
152   Возвращает true
155 Возвращает A.PrincipalAssetOrExternalWardrobeItem == B.PrincipalAssetOrExternalWardrobeItem && A.Variation.CompareIndexes(B.Variation) < 0
```

<a id="sym-494406"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 9 · prototype

```
FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494407"></a>

## FMetaHumanPaletteItemPath::~FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 10 · prototype

```
FMetaHumanPaletteItemPath::~FMetaHumanPaletteItemPath()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494408"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 11 · prototype

```
FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath(const FMetaHumanPaletteItemPath &)
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494409"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 12 · prototype

```
FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath(FMetaHumanPaletteItemPath &&)
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494410"></a>

## FMetaHumanPaletteItemPath::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 13 · prototype

```
FMetaHumanPaletteItemPath & FMetaHumanPaletteItemPath::operator =(const FMetaHumanPaletteItemPath &)
```

Явное объявление · строки 13–13

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494411"></a>

## FMetaHumanPaletteItemPath::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 14 · prototype

```
FMetaHumanPaletteItemPath & FMetaHumanPaletteItemPath::operator =(FMetaHumanPaletteItemPath &&)
```

Явное объявление · строки 14–14

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494412"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 16 · function

```
FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath(const FMetaHumanPaletteItemKey & InItem)
```

AST · строки 16–19

```
17 Инициализирует — : Item(InItem)
18 Пустое тело функции.
```

<a id="sym-494413"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 21 · function

```
FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath(const TArray<FMetaHumanPaletteItemKey> & InParentItems,const FMetaHumanPaletteItemKey & InItem)
```

AST · строки 21–26

```
22 Инициализирует — : ParentItems(InParentItems) , Item(InItem)
25 Вызывает check(Algo::NoneOf(InParentItems, &FMetaHumanPaletteItemKey::IsNull))
```

<a id="sym-494414"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 28 · function

```
FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath(const FMetaHumanPaletteItemPath & InParentItemPath,const FMetaHumanPaletteItemKey & InItem)
```

AST · строки 28–38

```
29 Инициализирует — : Item(InItem)
32 Если (!InParentItemPath.IsEmpty() && !InItem.IsNull())
35   Вызывает ParentItems.Append(InParentItemPath.ParentItems)
36   Вызывает ParentItems.Add(InParentItemPath.Item)
```

<a id="sym-494415"></a>

## FMetaHumanPaletteItemPath::IsEmpty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 40 · function

```
bool FMetaHumanPaletteItemPath::IsEmpty() const
```

Возвращает результат Item.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–44

```
43 Возвращает Item.IsNull()
```

<a id="sym-494416"></a>

## FMetaHumanPaletteItemPath::GetNumPathEntries

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 46 · function

```
int32 FMetaHumanPaletteItemPath::GetNumPathEntries() const
```

AST · строки 46–54

```
48 Если (Item.IsNull())
50   Возвращает 0
53 Возвращает ParentItems.Num() + 1
```

<a id="sym-494417"></a>

## FMetaHumanPaletteItemPath::GetPathEntry

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 56 · function

```
FMetaHumanPaletteItemKey FMetaHumanPaletteItemPath::GetPathEntry(int32 Index) const
```

AST · строки 56–68

```
58 Вызывает check(!Item.IsNull())
59 Вызывает check(Index >= 0)
60 Вызывает check(Index < GetNumPathEntries())
62 Если (Index == ParentItems.Num())
64   Возвращает Item
67 Возвращает ParentItems[Index]
```

<a id="sym-494418"></a>

## FMetaHumanPaletteItemPath::IsDirectChildPathOf

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 70 · function

```
bool FMetaHumanPaletteItemPath::IsDirectChildPathOf(const FMetaHumanPaletteItemPath & ParentPath) const
```

AST · строки 70–92

```
72 Если (GetNumPathEntries() != ParentPath.GetNumPathEntries() + 1)
74   Возвращает false
77 Если (ParentPath.IsEmpty())
80   Возвращает true
83 Цикл — for (int32 Index = 0; Index < ParentPath.ParentItems.Num(); Index++)
85   Если (ParentPath.ParentItems[Index] != ParentItems[Index])
87     Возвращает false
91 Возвращает ParentItems.Last() == ParentPath.Item
```

<a id="sym-494419"></a>

## FMetaHumanPaletteItemPath::IsEqualOrChildPathOf

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 94 · function

```
bool FMetaHumanPaletteItemPath::IsEqualOrChildPathOf(const FMetaHumanPaletteItemPath & ParentPath) const
```

AST · строки 94–117

```
96 Если (ParentPath.IsEmpty())
99   Возвращает true
102 Если (ParentPath.GetNumPathEntries() > GetNumPathEntries())
105   Возвращает false
108 Цикл — for (int32 Index = 0; Index < ParentPath.GetNumPathEntries(); Index++)
110   Если (ParentPath.GetPathEntry(Index) != GetPathEntry(Index))
112     Возвращает false
116 Возвращает true
```

<a id="sym-494420"></a>

## FMetaHumanPaletteItemPath::Append

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 119 · function

```
void FMetaHumanPaletteItemPath::Append(const FMetaHumanPaletteItemPath & PathToAppend)
```

AST · строки 119–136

```
121 Если (PathToAppend.IsEmpty())
123   Завершает вызов без значения
126 Если (IsEmpty())
128   Записывает в *this значение PathToAppend
129   Завершает вызов без значения
132 Вызывает ParentItems.Add(Item)
133 Вызывает ParentItems.Append(PathToAppend.ParentItems)
135 Записывает в Item значение PathToAppend.Item
```

<a id="sym-494421"></a>

## FMetaHumanPaletteItemPath::ToDebugString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 138 · function

```
FString FMetaHumanPaletteItemPath::ToDebugString() const
```

AST · строки 138–153

```
140 Если (IsEmpty())
142   Возвращает TEXT("(empty path)")
145 Если (ParentItems.Num() == 0)
147   Возвращает Item.ToDebugString()
150 Объявляет — const FString ParentPath = FString::JoinBy(ParentItems, TEXT("."), &FMetaHumanPaletteItemKey::ToDebugString);
152 Возвращает ParentPath + TEXT(".") + Item.ToDebugString()
```

<a id="sym-494422"></a>

## FMetaHumanPaletteItemPath::Compare

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 155 · function

```
int32 FMetaHumanPaletteItemPath::Compare(const FMetaHumanPaletteItemPath & Other) const
```

AST · строки 155–201

```
157 Объявляет — const int32 ThisNumEntries = GetNumPathEntries();
158 Объявляет — const int32 OtherNumEntries = Other.GetNumPathEntries();
160 Если (ThisNumEntries > OtherNumEntries)
163   Возвращает 1
169 Цикл — for (int32 Index = 0; Index < ThisNumEntries; Index++)
171   Объявляет — const FMetaHumanPaletteItemKey ThisEntry = GetPathEntry(Index);
172   Объявляет — const FMetaHumanPaletteItemKey OtherEntry = Other.GetPathEntry(Index);
174   Если (ThisEntry < OtherEntry)
176     Возвращает -1
179   Если (ThisEntry != OtherEntry)
182     Возвращает 1
193 Если (ThisNumEntries == OtherNumEntries)
195   Возвращает 0
197 Иначе
199   Возвращает -1
```

<a id="sym-494423"></a>

## operator <

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 203 · function

```
bool operator <(const FMetaHumanPaletteItemPath & A,const FMetaHumanPaletteItemPath & B)
```

AST · строки 203–206

```
205 Возвращает A.Compare(B) < 0
```

<a id="sym-494424"></a>

## GetTypeHash

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPaletteItemPath.cpp, строка 208 · function

```
uint32 GetTypeHash(const FMetaHumanPaletteItemPath & ItemKey)
```

AST · строки 208–211

```
210 Возвращает HashCombineFast(GetTypeHash(ItemKey.ParentItems), GetTypeHash(ItemKey.Item))
```

<a id="sym-494425"></a>

## FMetaHumanParameterValue::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanParameterMappingTable.cpp, строка 17 · function

```
bool FMetaHumanParameterValue::operator ==(const FMetaHumanParameterValue & Other) const
```

AST · строки 17–51

```
19 Если (Type != Other.Type)
21   Возвращает false
25 Выбор ветви — switch (Type)
27   Ветка EMetaHumanParameterValueType::Invalid
29     Возвращает true
31   Ветка EMetaHumanParameterValueType::Texture
32     Возвращает TextureValue == Other.TextureValue
34   Ветка EMetaHumanParameterValueType::Name
35     Возвращает NameValue == Other.NameValue
37   Ветка EMetaHumanParameterValueType::Color
38     Возвращает ColorValue == Other.ColorValue
40   Ветка EMetaHumanParameterValueType::Float
41     Возвращает FloatValue == Other.FloatValue
43   Ветка EMetaHumanParameterValueType::Bool
44     Возвращает bBoolValue == Other.bBoolValue
46   Ветка default
48     Вызывает checkNoEntry()
49     Возвращает false
```

<a id="sym-494426"></a>

## FMetaHumanParameterValue::Matches

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanParameterMappingTable.cpp, строка 53 · function

```
bool FMetaHumanParameterValue::Matches(const FMetaHumanParameterMappingInput & MappingInput) const
```

AST · строки 53–91

```
55 Если (!ensureMsgf(MappingInput.Type == EMetaHumanParameterMappingInputSourceType::Parameter, TEXT("Comparing a parameter value to a mapping input that's not a parameter. Mapping input name is %s"), *MappingInput.Name.ToString()))
59   Возвращает false
63 Выбор ветви — switch (Type)
65   Ветка EMetaHumanParameterValueType::Invalid
67     Возвращает false
69   Ветка EMetaHumanParameterValueType::Texture
71     Возвращает false
73   Ветка EMetaHumanParameterValueType::Name
74     Возвращает NameValue == MappingInput.NameValue
76   Ветка EMetaHumanParameterValueType::Color
78     Возвращает false
80   Ветка EMetaHumanParameterValueType::Float
81     Возвращает FloatValue == MappingInput.FloatValue
83   Ветка EMetaHumanParameterValueType::Bool
84     Возвращает bBoolValue == MappingInput.bBoolValue
86   Ветка default
88     Вызывает checkNoEntry()
89     Возвращает false
```

<a id="sym-494427"></a>

## FMetaHumanCompiledParameterMappingTable::FMetaHumanCompiledParameterMappingTable

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanParameterMappingTable.cpp, строка 93 · function

```
FMetaHumanCompiledParameterMappingTable::FMetaHumanCompiledParameterMappingTable(TArray<FMetaHumanParameterMapping> && InMappings,TMap<FName,FMetaHumanScalabilityValueSet> && InReachableScalabilityValues)
```

AST · строки 93–99

```
96 Инициализирует — : Mappings(InMappings) , ReachableScalabilityValues(InReachableScalabilityValues)
98 Пустое тело функции.
```

<a id="sym-494428"></a>

## FMetaHumanCompiledParameterMappingTable::Evaluate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanParameterMappingTable.cpp, строка 101 · function

```
void FMetaHumanCompiledParameterMappingTable::Evaluate(const TMap<FName,FMetaHumanParameterValue> & TableInputParameters,const TArray<FMetaHumanParameterMappingInput> & ConsoleVariableOverrides,const FOutputParameterDelegate & OutputParameterDelegate) const
```

AST · строки 101–295

```
106 Ветка препроцессора — #if WITH_EDITOR
109   Объявляет — const FName ParameterMappingPlatformName = TargetPlatformName != NAME_None ? TargetPlatformName : FPlatformProperties::PlatformName();
114 Перебор — for (const FMetaHumanParameterMapping& Mapping : Mappings)
116   Объявляет — int32 MatchingRowIndex = INDEX_NONE;
117   Объявляет — TSet<FName> OutOfRangeScalabilityVariables;
119   Цикл — for (int32 RowIndex = 0; RowIndex < Mapping.Rows.Num(); RowIndex++)
121     Объявляет — const FMetaHumanParameterMappingRow& Row = Mapping.Rows[RowIndex];
123     Объявляет — bool bRowMatches = true;
125     Перебор — for (const FMetaHumanParameterMappingInput& RowInput : Row.InputParameters)
127       Объявляет — bool bInputMatches = true;
129       Выбор ветви — switch (RowInput.Type)
131         Ветка EMetaHumanParameterMappingInputSourceType::Parameter
133           Объявляет — const FMetaHumanParameterValue* TableInputValue = TableInputParameters.Find(RowInput.Name);
134           Если (!TableInputValue)
137             Записывает в bInputMatches значение false
138             Выходит из ближайшего цикла или switch — break;
141           Если (!TableInputValue->Matches(RowInput))
143             Записывает в bInputMatches значение false
146           Выходит из ближайшего цикла или switch — break;
148         Ветка EMetaHumanParameterMappingInputSourceType::Scalability
150           Объявляет — const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*RowInput.Name.ToString());
151           Если (!CVar)
155             Записывает в bInputMatches значение false
156             Выходит из ближайшего цикла или switch — break;
159           Если (!CVar->TestFlags(static_cast<EConsoleVariableFlags>(ECVF_Scalability | ECVF_ScalabilityGroup)))
163             Записывает в bInputMatches значение false
164             Выходит из ближайшего цикла или switch — break;
167           Объявляет — const FMetaHumanParameterMappingInput* Override = Algo::FindBy(ConsoleVariableOverrides, RowInput.Name, &FMetaHumanParameterMappingInput::Name);
170           Объявляет — int32 ValueToUse;
172           Если (CVar->IsVariableInt())
174             Если (Override)
176               Записывает в ValueToUse значение FMath::RoundToInt32(Override->FloatValue)
178             Иначе
180               Записывает в ValueToUse значение CVar->GetInt()
183           Иначе
183             Если (CVar->IsVariableFloat())
185               Если (Override)
187                 Записывает в ValueToUse значение FMath::RoundToInt32(Override->FloatValue)
189               Иначе
191                 Записывает в ValueToUse значение FMath::RoundToInt32(CVar->GetFloat())
194             Иначе
197               Записывает в bInputMatches значение false
198               Выходит из ближайшего цикла или switch — break;
201           Если (!OutOfRangeScalabilityVariables.Contains(RowInput.Name))
203             Если (const FMetaHumanScalabilityValueSet* ReachableValues = ReachableScalabilityValues.Find(RowInput.Name))
205               Если (!ReachableValues->Values.Contains(ValueToUse))
208                 Вызывает OutOfRangeScalabilityVariables.Add(RowInput.Name)
211                 Вызывает UE_LOGF(LogTemp, Error, "Scalability variable %ls is set to %i, which is outside the range of expected values", *RowInput.Name.ToString(), ValueToUse)
217           Если (!FMath::IsNearlyEqual(static_cast<float>(ValueToUse), RowInput.FloatValue))
219             Записывает в bInputMatches значение false
222           Выходит из ближайшего цикла или switch — break;
224         Ветка EMetaHumanParameterMappingInputSourceType::Platform
227           Вызывает check(!FPlatformProperties::RequiresCookedData())
229           Ветка препроцессора — #if WITH_EDITOR
230             Объявляет — const FMetaHumanParameterMappingInput* Override = Algo::FindBy(ConsoleVariableOverrides, TEXT("Platform"), &FMetaHumanParameterMappingInput::Name);
233             Если (Override)
235               Если (Override->NameValue != RowInput.Name)
237                 Записывает в bInputMatches значение false
240             Иначе
242               Если (ParameterMappingPlatformName != RowInput.Name)
244                 Записывает в bInputMatches значение false
250           Выходит из ближайшего цикла или switch — break;
252         Ветка default
254           Записывает в bInputMatches значение false
257       Если (!bInputMatches)
259         Записывает в bRowMatches значение false
260         Выходит из ближайшего цикла или switch — break;
264     Если (bRowMatches)
266       Записывает в MatchingRowIndex значение RowIndex
267       Выходит из ближайшего цикла или switch — break;
273   Если (MatchingRowIndex == INDEX_NONE)
283     Вызывает check(Mapping.Rows.Num() > 0)
285     Записывает в MatchingRowIndex значение 0
288     Вызывает UE_LOGF(LogTemp, Error, "Failed to find matching row for parameter %ls", *Mapping.ParameterName.ToString())
292   Объявляет — const FMetaHumanParameterMappingRow& MatchingRow = Mapping.Rows[MatchingRowIndex];
293   Вызывает OutputParameterDelegate.ExecuteIfBound(Mapping.ParameterName, MatchingRow.Value)
```

<a id="sym-494429"></a>

## FMetaHumanParameterMappingTable::TryCompile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanParameterMappingTable.cpp, строка 298 · function

```
bool FMetaHumanParameterMappingTable::TryCompile(const TMap<FName,FMetaHumanParameterValue> & ConstantParameters,const ITargetPlatform * TargetPlatform,FMetaHumanCompiledParameterMappingTable & OutCompiledTable,TMap<FName,TArray<FMetaHumanParameterValue>> & OutPossibleParameterValues) const
```

AST · строки 298–857

```
304 Если (!Table)
306   Возвращает false
309 Операция — struct FMetaHumanParameterMappingGenerationData { FMetaHumanParameterMapping Mapping; TArray<FMetaHumanParameterValue> PossibleValues; }
316 Объявляет — TMap<FName, FMetaHumanParameterMappingGenerationData> ParameterMappingData;
318 Объявляет — TMap<FName, FMetaHumanScalabilityValueSet> ReachableScalabilityValues;
320 Объявляет — TSet<const void*> NewRowPopulatedValues;
321 Объявляет — TSet<FName> ReadParameters;
323 Объявляет — const FName ParameterMappingPlatformName = TargetPlatform ? FName(*TargetPlatform->PlatformName()) : NAME_None;
329 Перебор — for (const TPair<FName, uint8*>& RowPair : Table->GetRowMap())
331   Перебор — for (const FMetaHumanParameterMappingInputColumnSet& InputColumnSet : InputColumnSets)
333     Объявляет — FMetaHumanParameterMappingInput Input;
339     Объявляет — const FProperty* TypeProperty = Table->FindTableProperty(InputColumnSet.TypeColumn);
340     Если (!TypeProperty)
343       Переходит к следующей итерации — continue;
346     Объявляет — const FEnumProperty* TypeEnumProperty = CastField<FEnumProperty>(TypeProperty);
347     Если (!TypeEnumProperty || TypeEnumProperty->GetEnum() != StaticEnum<EMetaHumanParameterMappingInputSourceType>())
351       Переходит к следующей итерации — continue;
354     Вызывает check(TypeEnumProperty->GetElementSize() == sizeof(EMetaHumanParameterMappingInputSourceType))
355     Вызывает TypeEnumProperty->GetSingleValue_InContainer(RowPair.Value, &Input.Type, 0)
358     Если (Input.Type != EMetaHumanParameterMappingInputSourceType::Scalability)
360       Выходит из ближайшего цикла или switch — break;
365     Объявляет — const FProperty* NameProperty = Table->FindTableProperty(InputColumnSet.NameColumn);
366     Если (!NameProperty)
369       Переходит к следующей итерации — continue;
372     Если (NameProperty->IsA<FNameProperty>())
374       Вызывает check(NameProperty->GetElementSize() == sizeof(FName))
375       Вызывает NameProperty->GetSingleValue_InContainer(RowPair.Value, &Input.Name, 0)
377     Иначе
377       Если (NameProperty->IsA<FStrProperty>())
379         Объявляет — FString TempString;
380         Вызывает check(NameProperty->GetElementSize() == sizeof(FString))
381         Вызывает NameProperty->GetSingleValue_InContainer(RowPair.Value, &TempString, 0)
382         Записывает в Input.Name значение FName(*TempString)
384       Иначе
387         Переходит к следующей итерации — continue;
391     Если (Input.Name != NAME_None)
393       Вызывает ReachableScalabilityValues.FindOrAdd(Input.Name)
398 Перебор — for (TPair<FName, FMetaHumanScalabilityValueSet>& PossibleValuesEntry : ReachableScalabilityValues)
402   Объявляет — FString ScalabilitySection;
403   Если (!PossibleValuesEntry.Key.ToString().StartsWith(TEXT("sg.")))
405     Объявляет — FConfigCacheIni* ConfigSystemPlatform = FConfigCacheIni::ForPlatform(ParameterMappingPlatformName);
408     Если (const FConfigFile* PlatformScalability = ConfigSystemPlatform->FindConfigFile(GScalabilityIni))
410       Перебор — for (const TPair<FString, FConfigSection>& Section : *PlatformScalability)
412         Объявляет — int32 IndexOfDelimiter = INDEX_NONE;
413         Если (Section.Value.Contains(PossibleValuesEntry.Key) && Section.Key.FindChar(TEXT('@'), IndexOfDelimiter))
416           Записывает в ScalabilitySection значение Section.Key.Left(IndexOfDelimiter)
425           Выходит из ближайшего цикла или switch — break;
431   Объявляет — FPerQualityLevelInt TempProperty;
432   Вызывает TempProperty.SetQualityLevelCVarForCooking(*PossibleValuesEntry.Key.ToString(), *ScalabilitySection)
441   Записывает в PossibleValuesEntry.Value.Values значение TempProperty.GetSupportedQualityLevels(*ParameterMappingPlatformName.ToString()).Array()
444   Вызывает PossibleValuesEntry.Value.Values.Sort()
446   Если (PossibleValuesEntry.Value.Values.Num() == 0)
453 Перебор — for (const TPair<FName, uint8*>& RowPair : Table->GetRowMap())
455   Перебор — for (const FMetaHumanParameterMappingOutputColumnSet& OutputColumnSet : OutputColumnSets)
457     Объявляет — FName WrittenParameterName;
459     Объявляет — const FProperty* NameProperty = Table->FindTableProperty(OutputColumnSet.NameColumn);
460     Если (!NameProperty)
463       Переходит к следующей итерации — continue;
466     Если (NameProperty->IsA<FNameProperty>())
468       Вызывает check(NameProperty->GetElementSize() == sizeof(FName))
469       Вызывает NameProperty->GetSingleValue_InContainer(RowPair.Value, &WrittenParameterName, 0)
471     Иначе
471       Если (NameProperty->IsA<FStrProperty>())
473         Объявляет — FString TempString;
474         Вызывает check(NameProperty->GetElementSize() == sizeof(FString))
475         Вызывает NameProperty->GetSingleValue_InContainer(RowPair.Value, &TempString, 0)
476         Записывает в WrittenParameterName значение FName(*TempString)
478       Иначе
481         Переходит к следующей итерации — continue;
486     Объявляет — FMetaHumanParameterMappingGenerationData& MappingGenerationData = ParameterMappingData.FindOrAdd(WrittenParameterName);
487     Если (MappingGenerationData.Mapping.ParameterName == NAME_None)
489       Записывает в MappingGenerationData.Mapping.ParameterName значение WrittenParameterName
492     Объявляет — FMetaHumanParameterMappingRow NewRow;
493     Вызывает NewRowPopulatedValues.Reset()
495     Объявляет — bool bIsNewRowValid = true;
497     Перебор — for (const FName ValueColumnName : OutputColumnSet.ValueColumns)
499       Объявляет — const FProperty* ValueProperty = Table->FindTableProperty(ValueColumnName);
500       Если (!ValueProperty)
503         Переходит к следующей итерации — continue;
506       Объявляет — const void* PopulatedValuePtr;
508       Если (ValueProperty->IsA<FNameProperty>())
510         Вызывает check(ValueProperty->GetElementSize() == sizeof(FName))
511         Вызывает ValueProperty->GetSingleValue_InContainer(RowPair.Value, &NewRow.Value.NameValue, 0)
512         Записывает в PopulatedValuePtr значение &NewRow.Value.NameValue
514       Иначе
514         Если (ValueProperty->IsA<FStrProperty>())
516           Объявляет — FString TempString;
517           Вызывает check(ValueProperty->GetElementSize() == sizeof(FString))
518           Вызывает ValueProperty->GetSingleValue_InContainer(RowPair.Value, &TempString, 0)
520           Записывает в NewRow.Value.NameValue значение FName(*TempString)
521           Записывает в PopulatedValuePtr значение &NewRow.Value.NameValue
523         Иначе
523           Если (ValueProperty->IsA<FNumericProperty>())
531             Объявляет — const void* ValuePointer = ValueProperty->ContainerPtrToValuePtr<void>(RowPair.Value);
533             Объявляет — const FNumericProperty* NumericValueProperty = CastFieldChecked<FNumericProperty>(ValueProperty);
534             Если (NumericValueProperty->IsFloatingPoint())
536               Объявляет — const double TempValue = NumericValueProperty->GetFloatingPointPropertyValue(ValuePointer);
537               Записывает в NewRow.Value.FloatValue значение static_cast<float>(TempValue)
539             Иначе
541               Объявляет — const int64 TempValue = NumericValueProperty->GetSignedIntPropertyValue(ValuePointer);
542               Записывает в NewRow.Value.FloatValue значение static_cast<float>(TempValue)
545             Записывает в PopulatedValuePtr значение &NewRow.Value.FloatValue
547           Иначе
547             Если (ValueProperty->IsA<FBoolProperty>())
549               Вызывает check(ValueProperty->GetElementSize() == sizeof(bool))
550               Вызывает ValueProperty->GetSingleValue_InContainer(RowPair.Value, &NewRow.Value.bBoolValue, 0)
551               Записывает в PopulatedValuePtr значение &NewRow.Value.bBoolValue
553             Иначе
553               Если (ValueProperty->IsA<FSoftObjectProperty>())
555                 Вызывает check(ValueProperty->GetElementSize() == sizeof(TSoftObjectPtr<UTexture2D>))
556                 Вызывает ValueProperty->GetSingleValue_InContainer(RowPair.Value, &NewRow.Value.TextureValue, 0)
557                 Записывает в PopulatedValuePtr значение &NewRow.Value.TextureValue
559               Иначе
559                 Если (ValueProperty->IsA<FObjectPropertyBase>())
561                   Объявляет — UObject* TempObject = CastFieldChecked<FObjectPropertyBase>(ValueProperty)->LoadObjectPropertyValue_InContainer(RowPair.Value);
562                   Если (!TempObject)
564                     Переходит к следующей итерации — continue;
567                   Объявляет — UTexture2D* Texture = Cast<UTexture2D>(TempObject);
568                   Если (!Texture)
571                     Переходит к следующей итерации — continue;
574                   Записывает в NewRow.Value.TextureValue значение TSoftObjectPtr<UTexture2D>(Texture)
575                   Записывает в PopulatedValuePtr значение &NewRow.Value.TextureValue
577                 Иначе
577                   Если (ValueProperty->IsA<FStructProperty>())
579                     Объявляет — const FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(ValueProperty);
580                     Если (StructProperty->Struct == TBaseStructure<FLinearColor>::Get())
582                       Вызывает check(ValueProperty->GetElementSize() == sizeof(FLinearColor))
583                       Вызывает ValueProperty->GetSingleValue_InContainer(RowPair.Value, &NewRow.Value.ColorValue, 0)
584                       Записывает в PopulatedValuePtr значение &NewRow.Value.ColorValue
586                     Иначе
589                       Переходит к следующей итерации — continue;
592                   Иначе
595                     Переходит к следующей итерации — continue;
598       Объявляет — bool bIsAlreadyInSet = false;
599       Вызывает NewRowPopulatedValues.FindOrAdd(PopulatedValuePtr, &bIsAlreadyInSet)
600       Если (bIsAlreadyInSet)
606     Вызывает NewRowPopulatedValues.Reset()
608     Перебор — for (const FMetaHumanParameterMappingInputColumnSet& InputColumnSet : InputColumnSets)
610       Объявляет — FMetaHumanParameterMappingInput Input;
614       Объявляет — const FProperty* TypeProperty = Table->FindTableProperty(InputColumnSet.TypeColumn);
615       Если (!TypeProperty)
618         Переходит к следующей итерации — continue;
621       Объявляет — const FEnumProperty* TypeEnumProperty = CastField<FEnumProperty>(TypeProperty);
622       Если (!TypeEnumProperty || TypeEnumProperty->GetEnum() != StaticEnum<EMetaHumanParameterMappingInputSourceType>())
626         Переходит к следующей итерации — continue;
629       Вызывает check(TypeEnumProperty->GetElementSize() == sizeof(EMetaHumanParameterMappingInputSourceType))
630       Вызывает TypeEnumProperty->GetSingleValue_InContainer(RowPair.Value, &Input.Type, 0)
635       Объявляет — const FProperty* NameProperty = Table->FindTableProperty(InputColumnSet.NameColumn);
636       Если (!NameProperty)
639         Переходит к следующей итерации — continue;
642       Если (NameProperty->IsA<FNameProperty>())
644         Вызывает check(NameProperty->GetElementSize() == sizeof(FName))
645         Вызывает NameProperty->GetSingleValue_InContainer(RowPair.Value, &Input.Name, 0)
647       Иначе
647         Если (NameProperty->IsA<FStrProperty>())
649           Объявляет — FString TempString;
650           Вызывает check(NameProperty->GetElementSize() == sizeof(FString))
651           Вызывает NameProperty->GetSingleValue_InContainer(RowPair.Value, &TempString, 0)
652           Записывает в Input.Name значение FName(*TempString)
654         Иначе
657           Переходит к следующей итерации — continue;
661       Если (Input.Name == NAME_None)
664         Переходит к следующей итерации — continue;
667       Если (Input.Type == EMetaHumanParameterMappingInputSourceType::Parameter)
669         Вызывает ReadParameters.Add(Input.Name)
672       Объявляет — bool bFoundNumericValueColumn = false;
673       Перебор — for (const FName ValueColumnName : InputColumnSet.ValueColumns)
675         Объявляет — const FProperty* ValueProperty = Table->FindTableProperty(ValueColumnName);
676         Если (!ValueProperty)
679           Переходит к следующей итерации — continue;
682         Объявляет — const void* PopulatedValuePtr;
684         Если (ValueProperty->IsA<FNameProperty>())
686           Вызывает check(ValueProperty->GetElementSize() == sizeof(FName))
687           Вызывает ValueProperty->GetSingleValue_InContainer(RowPair.Value, &Input.NameValue, 0)
688           Записывает в PopulatedValuePtr значение &Input.NameValue
690         Иначе
690           Если (ValueProperty->IsA<FStrProperty>())
692             Объявляет — FString TempString;
693             Вызывает check(ValueProperty->GetElementSize() == sizeof(FString))
694             Вызывает ValueProperty->GetSingleValue_InContainer(RowPair.Value, &TempString, 0)
696             Записывает в Input.NameValue значение FName(*TempString)
697             Записывает в PopulatedValuePtr значение &Input.NameValue
699           Иначе
699             Если (ValueProperty->IsA<FNumericProperty>())
707               Объявляет — const void* ValuePointer = ValueProperty->ContainerPtrToValuePtr<void>(RowPair.Value);
709               Объявляет — const FNumericProperty* NumericValueProperty = CastFieldChecked<FNumericProperty>(ValueProperty);
710               Если (NumericValueProperty->IsFloatingPoint())
712                 Объявляет — const double TempValue = NumericValueProperty->GetFloatingPointPropertyValue(ValuePointer);
713                 Записывает в Input.FloatValue значение static_cast<float>(TempValue)
715               Иначе
717                 Объявляет — const int64 TempValue = NumericValueProperty->GetSignedIntPropertyValue(ValuePointer);
718                 Записывает в Input.FloatValue значение static_cast<float>(TempValue)
721               Записывает в PopulatedValuePtr значение &Input.FloatValue
722               Записывает в bFoundNumericValueColumn значение true
724             Иначе
724               Если (ValueProperty->IsA<FBoolProperty>())
726                 Вызывает check(ValueProperty->GetElementSize() == sizeof(bool))
727                 Вызывает ValueProperty->GetSingleValue_InContainer(RowPair.Value, &Input.bBoolValue, 0)
728                 Записывает в PopulatedValuePtr значение &Input.bBoolValue
730               Иначе
733                 Переходит к следующей итерации — continue;
736         Объявляет — bool bIsAlreadyInSet = false;
737         Вызывает NewRowPopulatedValues.FindOrAdd(PopulatedValuePtr, &bIsAlreadyInSet)
738         Если (bIsAlreadyInSet)
744       Если (Input.Type == EMetaHumanParameterMappingInputSourceType::Scalability && !bFoundNumericValueColumn)
755       Объявляет — bool bShouldIncludeThisInput = true;
759       Если (Input.Type == EMetaHumanParameterMappingInputSourceType::Platform)
761         Если (ParameterMappingPlatformName == Input.Name)
765           Записывает в bShouldIncludeThisInput значение false
767         Иначе
769           Записывает в bIsNewRowValid значение false
770           Выходит из ближайшего цикла или switch — break;
773       Иначе
773         Если (Input.Type == EMetaHumanParameterMappingInputSourceType::Scalability)
777           Объявляет — const FMetaHumanScalabilityValueSet& PossibleValues = ReachableScalabilityValues[Input.Name];
778           Если (!PossibleValues.Values.Contains(FMath::RoundToInt32(Input.FloatValue)))
783             Записывает в bIsNewRowValid значение false
784             Выходит из ближайшего цикла или switch — break;
787         Иначе
787           Если (Input.Type == EMetaHumanParameterMappingInputSourceType::Parameter)
789             Объявляет — const FMetaHumanParameterValue* ConstantParameterValue = ConstantParameters.Find(Input.Name);
790             Если (ConstantParameterValue)
795               Если (ConstantParameterValue->Matches(Input))
798                 Записывает в bShouldIncludeThisInput значение false
800               Иначе
805                 Записывает в bIsNewRowValid значение false
806                 Выходит из ближайшего цикла или switch — break;
812       Если (bShouldIncludeThisInput)
814         Вызывает NewRow.InputParameters.Add(Input)
818     Если (bIsNewRowValid)
820       Вызывает MappingGenerationData.Mapping.Rows.Add(NewRow)
825 Перебор — for (const FName ReadParameter : ReadParameters)
827   Если (ParameterMappingData.Contains(ReadParameter))
833 Объявляет — TArray<FMetaHumanParameterMapping> CompiledMapping;
834 Вызывает CompiledMapping.Reset(ParameterMappingData.Num())
835 Вызывает OutPossibleParameterValues.Empty(ParameterMappingData.Num())
837 Перебор — for (TPair<FName, FMetaHumanParameterMappingGenerationData>& Pair : ParameterMappingData)
839   Вызывает check(Pair.Value.PossibleValues.Num() == 0)
841   Перебор — for (const FMetaHumanParameterMappingRow& Row : Pair.Value.Mapping.Rows)
843     Вызывает Pair.Value.PossibleValues.AddUnique(Row.Value)
846   Если (Pair.Value.PossibleValues.Num() == 0)
851   Вызывает CompiledMapping.Add(MoveTemp(Pair.Value.Mapping))
852   Вызывает OutPossibleParameterValues.Add(Pair.Key, Pair.Value.PossibleValues)
855 Записывает в OutCompiledTable значение FMetaHumanCompiledParameterMappingTable(MoveTemp(CompiledMapping), MoveTemp(ReachableScalabilityValues))
856 Возвращает true
```

<a id="sym-494430"></a>

## FMetaHumanParameterMappingTable::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanParameterMappingTable.cpp, строка 860 · function

```
bool FMetaHumanParameterMappingTable::IsValid() const
```

Результат определяет оператор != для левого операнда Table и правого операнда nullptr.

AST · строки 860–863

```
862 Возвращает Table != nullptr
```

<a id="sym-494431"></a>

## FMetaHumanPinnedSlotSelection::IsItemPinned

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPinnedSlotSelection.cpp, строка 5 · function

```
bool FMetaHumanPinnedSlotSelection::IsItemPinned(TConstArrayView<FMetaHumanPinnedSlotSelection> SortedSelections,const FMetaHumanPaletteItemPath & ItemPath)
```

AST · строки 5–11

```
7 Возвращает SortedSelections.ContainsByPredicate([&ItemPath](const FMetaHumanPinnedSlotSelection& SortedSelection) { return SortedSelection.Selection.GetSelectedItemPath() == ItemPath; })
```

<a id="sym-494432"></a>

## FMetaHumanPinnedSlotSelection::IsItemPinned::__anond6ac678d0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPinnedSlotSelection.cpp, строка 8 · function

```
FMetaHumanPinnedSlotSelection::IsItemPinned::__anond6ac678d0102(const FMetaHumanPinnedSlotSelection& SortedSelection)
```

Лямбда AST · строки 8–10

```
7 Захват лямбды — [&ItemPath]
9 Возвращает SortedSelection.Selection.GetSelectedItemPath() == ItemPath
```

<a id="sym-494433"></a>

## FMetaHumanPinnedSlotSelection::TryGetPinnedItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPinnedSlotSelection.cpp, строка 13 · function

```
bool FMetaHumanPinnedSlotSelection::TryGetPinnedItem(TConstArrayView<FMetaHumanPinnedSlotSelection> SortedSelections,const FMetaHumanPaletteItemPath & ItemPath,const FMetaHumanPinnedSlotSelection * & OutPinnedItem)
```

AST · строки 13–24

```
18 Записывает в OutPinnedItem значение SortedSelections.FindByPredicate([&ItemPath](const FMetaHumanPinnedSlotSelection& SortedSelection) { return SortedSelection.Selection.GetSelectedItemPath() == ItemPath; })
23 Возвращает OutPinnedItem != nullptr
```

<a id="sym-494434"></a>

## FMetaHumanPinnedSlotSelection::TryGetPinnedItem::__anond6ac678d0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPinnedSlotSelection.cpp, строка 19 · function

```
FMetaHumanPinnedSlotSelection::TryGetPinnedItem::__anond6ac678d0202(const FMetaHumanPinnedSlotSelection& SortedSelection)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [&ItemPath]
20 Возвращает SortedSelection.Selection.GetSelectedItemPath() == ItemPath
```

<a id="sym-494435"></a>

## FMetaHumanPipelineBuiltDataCollection::Edit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineBuiltDataCollection.cpp, строка 5 · function

```
FMetaHumanPipelineBuiltDataCollectionEditor FMetaHumanPipelineBuiltDataCollection::Edit()
```

Возвращает результат FMetaHumanPipelineBuiltDataCollectionEditor с аргументами SortedElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5–8

```
7 Возвращает FMetaHumanPipelineBuiltDataCollectionEditor(SortedElements)
```

<a id="sym-494436"></a>

## FMetaHumanPipelineBuiltDataCollection::MutableView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineBuiltDataCollection.cpp, строка 10 · function

```
FMetaHumanPipelineBuiltDataCollectionMutableView FMetaHumanPipelineBuiltDataCollection::MutableView()
```

AST · строки 10–13

```
12 Возвращает FMetaHumanPipelineBuiltDataCollectionMutableView(MakeArrayView(SortedElements))
```

<a id="sym-494437"></a>

## FMetaHumanPipelineBuiltDataCollection::View

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineBuiltDataCollection.cpp, строка 15 · function

```
FMetaHumanPipelineBuiltDataCollectionView FMetaHumanPipelineBuiltDataCollection::View() const
```

AST · строки 15–18

```
17 Возвращает FMetaHumanPipelineBuiltDataCollectionView(MakeConstArrayView(SortedElements))
```

<a id="sym-494438"></a>

## FMetaHumanPipelineBuiltDataCollection::PostSerialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineBuiltDataCollection.cpp, строка 20 · function

```
void FMetaHumanPipelineBuiltDataCollection::PostSerialize(const FArchive & Ar)
```

AST · строки 20–23

```
22 Вызывает Edit().PostSerialize(Ar)
```

<a id="sym-494439"></a>

## FMetaHumanPipelineBuiltDataCollection::Add

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineBuiltDataCollection.cpp, строка 25 · function

```
FMetaHumanPipelineBuiltData & FMetaHumanPipelineBuiltDataCollection::Add(const FMetaHumanPaletteItemPath & ItemPath,FMetaHumanPipelineBuiltData && Value)
```

Границы Ctags · строки 25–28

```
27 Возвращает Edit().Add(ItemPath, MoveTemp(Value))
```

<a id="sym-494440"></a>

## FMetaHumanPipelineBuiltDataCollection::Add

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineBuiltDataCollection.cpp, строка 30 · function

```
FMetaHumanPipelineBuiltData & FMetaHumanPipelineBuiltDataCollection::Add(const FMetaHumanPaletteItemPath & ItemPath)
```

Границы Ctags · строки 30–33

```
32 Возвращает Edit().Add(ItemPath, FMetaHumanPipelineBuiltData())
```

<a id="sym-494441"></a>

## FMetaHumanPipelineBuiltDataCollection::operator []

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineBuiltDataCollection.cpp, строка 35 · function

```
const FMetaHumanPipelineBuiltData & FMetaHumanPipelineBuiltDataCollection::operator [](const FMetaHumanPaletteItemPath & ItemPath) const
```

Границы Ctags · строки 35–38

```
37 Возвращает View()[ItemPath]
```

<a id="sym-494442"></a>

## FMetaHumanPipelineBuiltDataCollection::Find

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineBuiltDataCollection.cpp, строка 40 · function

```
const FMetaHumanPipelineBuiltData * FMetaHumanPipelineBuiltDataCollection::Find(const FMetaHumanPaletteItemPath & ItemPath) const
```

AST · строки 40–43

```
42 Возвращает View().Find(ItemPath)
```

<a id="sym-494443"></a>

## FMetaHumanPipelineBuiltDataCollection::Contains

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineBuiltDataCollection.cpp, строка 45 · function

```
bool FMetaHumanPipelineBuiltDataCollection::Contains(const FMetaHumanPaletteItemPath & ItemPath) const
```

AST · строки 45–48

```
47 Возвращает View().Contains(ItemPath)
```

<a id="sym-494444"></a>

## FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineSlotSelection.cpp, строка 5 · function

```
FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection(FName InSlotName,const FMetaHumanPaletteItemKey & InSelectedItem)
```

AST · строки 5–9

```
6 Инициализирует — : SlotName(InSlotName) , SelectedItem(InSelectedItem)
8 Пустое тело функции.
```

<a id="sym-494445"></a>

## FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineSlotSelection.cpp, строка 11 · function

```
FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection(const FMetaHumanPaletteItemPath & InParentItemPath,FName InSlotName,const FMetaHumanPaletteItemKey & InSelectedItem)
```

AST · строки 11–16

```
12 Инициализирует — : ParentItemPath(InParentItemPath) , SlotName(InSlotName) , SelectedItem(InSelectedItem)
15 Пустое тело функции.
```

<a id="sym-494446"></a>

## operator <

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineSlotSelection.cpp, строка 18 · function

```
bool operator <(const FMetaHumanPipelineSlotSelection & A,const FMetaHumanPipelineSlotSelection & B)
```

AST · строки 18–34

```
20 Объявляет — const int32 ParentPathComparison = A.ParentItemPath.Compare(B.ParentItemPath);
22 Если (ParentPathComparison != 0)
24   Возвращает ParentPathComparison < 0
27 Если (A.SelectedItem < B.SelectedItem)
29   Возвращает true
32 Возвращает A.SelectedItem == B.SelectedItem && A.SlotName.CompareIndexes(B.SlotName) < 0
```

<a id="sym-494447"></a>

## FMetaHumanPipelineSlotSelection::GetSelectedItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineSlotSelection.cpp, строка 36 · function

```
FMetaHumanPaletteItemPath FMetaHumanPipelineSlotSelection::GetSelectedItemPath() const
```

Возвращает результат FMetaHumanPaletteItemPath с аргументами ParentItemPath, SelectedItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FMetaHumanPaletteItemPath(ParentItemPath, SelectedItem)
```

<a id="sym-494448"></a>

## FMetaHumanPipelineSlotSelectionData::FMetaHumanPipelineSlotSelectionData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPipelineSlotSelectionData.cpp, строка 5 · function

```
FMetaHumanPipelineSlotSelectionData::FMetaHumanPipelineSlotSelectionData(const FMetaHumanPipelineSlotSelection & InSelection)
```

AST · строки 5–8

```
6 Инициализирует — : Selection(InSelection)
7 Пустое тело функции.
```

<a id="sym-494449"></a>

## FMetaHumanPostAssemblyParameterOutputCollection::Edit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPostAssemblyParameterOutputCollection.cpp, строка 5 · function

```
FMetaHumanPostAssemblyParameterOutputCollectionEditor FMetaHumanPostAssemblyParameterOutputCollection::Edit()
```

Возвращает результат FMetaHumanPostAssemblyParameterOutputCollectionEditor с аргументами SortedElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5–8

```
7 Возвращает FMetaHumanPostAssemblyParameterOutputCollectionEditor(SortedElements)
```

<a id="sym-494450"></a>

## FMetaHumanPostAssemblyParameterOutputCollection::View

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPostAssemblyParameterOutputCollection.cpp, строка 10 · function

```
FMetaHumanPostAssemblyParameterOutputCollectionView FMetaHumanPostAssemblyParameterOutputCollection::View() const
```

AST · строки 10–13

```
12 Возвращает FMetaHumanPostAssemblyParameterOutputCollectionView(MakeConstArrayView(SortedElements))
```

<a id="sym-494451"></a>

## FMetaHumanPostAssemblyParameterOutputCollection::PostSerialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanPostAssemblyParameterOutputCollection.cpp, строка 15 · function

```
void FMetaHumanPostAssemblyParameterOutputCollection::PostSerialize(const FArchive & Ar)
```

AST · строки 15–18

```
17 Вызывает Edit().PostSerialize(Ar)
```

<a id="sym-494452"></a>

## UE::MetaHuman::UnpackUtilities::Private::SetBlankThumbnailForAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 27 · function

```
void UE::MetaHuman::UnpackUtilities::Private::SetBlankThumbnailForAsset(UObject * Asset)
```

AST · строки 27–44

```
29 Если (!Asset || !Asset->GetPackage())
31   Завершает вызов без значения
35 Объявляет — FObjectThumbnail Thumb;
36 Вызывает Thumb.SetImageSize(1, 1)
37 Объявляет — TArray<uint8>& Bytes = Thumb.AccessImageData();
38 Вызывает Bytes.SetNumZeroed(4)
40 Вызывает ThumbnailTools::CacheThumbnail( Asset->GetFullName(), &Thumb, Asset->GetPackage())
```

<a id="sym-494453"></a>

## UE::MetaHuman::UnpackUtilities::Private::TryMoveObjectToAssetPackage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 46 · function

```
bool UE::MetaHuman::UnpackUtilities::Private::TryMoveObjectToAssetPackage(TNotNull<UObject * > Object,FStringView NewAssetPackageName)
```

AST · строки 46–96

```
48 Объявляет — UPackage* AssetPackage = UPackageTools::FindOrCreatePackageForAssetType(FName(NewAssetPackageName), Object->GetClass());
49 Объявляет — const FString AssetName = FPackageName::GetShortName(AssetPackage);
52 Объявляет — const FString AssetPath = AssetPackage->GetName() + TEXT(".") + AssetName;
53 Объявляет — UObject* ExistingAsset = LoadObject<UObject>(nullptr, *AssetPath, nullptr, LOAD_NoWarn);
56 Если (ExistingAsset)
58   Если (UBlueprint* ExistingBlueprintAsset = Cast<UBlueprint>(ExistingAsset))
60     Если (!ExistingAsset->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_SkipGeneratedClasses))
62       Возвращает false
64     Объявляет — const FName UniqueName = MakeUniqueObjectName(GetTransientPackage(), ExistingBlueprintAsset->StaticClass());
65     Вызывает ExistingBlueprintAsset->RenameGeneratedClasses(*UniqueName.ToString(), GetTransientPackage(), REN_DontCreateRedirectors)
67   Иначе
67     Если (!ExistingAsset->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional))
69       Возвращает false
73 Если (!Object->Rename(*AssetName, AssetPackage, REN_DontCreateRedirectors))
75   Возвращает false
78 Вызывает Object->ClearFlags(RF_Transient)
79 Вызывает Object->SetFlags(RF_Public | RF_Transactional | RF_Standalone)
80 Вызывает Object->MarkPackageDirty()
87 Вызывает SetBlankThumbnailForAsset(Object)
90 Если (!ExistingAsset)
92   Вызывает FAssetRegistryModule::AssetCreated(Object)
95 Возвращает true
```

<a id="sym-494454"></a>

## UE::MetaHuman::UnpackUtilities::Private::FObjectDependencyFinder::FObjectDependencyFinder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 102 · function

```
UE::MetaHuman::UnpackUtilities::Private::FObjectDependencyFinder::FObjectDependencyFinder(TNotNull<const UObject * > InOwnerObject)
```

AST · строки 102–124

```
103 Инициализирует — : OwnerObject(InOwnerObject)
106 Вызывает SetIsPersistent(true)
109 Вызывает SetIsSaving(true)
112 Записывает в ArNoDelta значение true
116 Записывает в ArIsObjectReferenceCollector значение true
119 Записывает в ArShouldSkipBulkData значение true
123 Записывает в ArPortFlags значение PPF_None
```

<a id="sym-494455"></a>

## UE::MetaHuman::UnpackUtilities::Private::FObjectDependencyFinder::operator <<

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 126 · function

```
FArchive & UE::MetaHuman::UnpackUtilities::Private::FObjectDependencyFinder::operator <<(UObject * & ObjRef)
```

Границы Ctags · строки 126–134

```
128 Если (IsValidObject(ObjRef))
130   Вызывает References.Add(ObjRef)
133 Возвращает *this
```

<a id="sym-494456"></a>

## UE::MetaHuman::UnpackUtilities::Private::FObjectDependencyFinder::operator <<

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 136 · function

```
FArchive & UE::MetaHuman::UnpackUtilities::Private::FObjectDependencyFinder::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 136–147

```
138 Если (UObject* Obj = Value.TryLoad())
140   Если (IsValidObject(Obj))
142     Вызывает References.Add(Obj)
146 Возвращает *this
```

<a id="sym-494457"></a>

## UE::MetaHuman::UnpackUtilities::Private::FObjectDependencyFinder::IsValidObject

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 149 · function

```
bool UE::MetaHuman::UnpackUtilities::Private::FObjectDependencyFinder::IsValidObject(const UObject * InObject)
```

AST · строки 149–153

```
151 Возвращает InObject != nullptr && InObject->IsInOuter(OwnerObject)
```

<a id="sym-494458"></a>

## UE::MetaHuman::UnpackUtilities::Private::GetSubobjectsOfOwnerFromRootsImpl

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 165 · function

```
TSet<UObject * > UE::MetaHuman::UnpackUtilities::Private::GetSubobjectsOfOwnerFromRootsImpl(const TArray<UObject * > & RootObjects,TNotNull<const UObject * > OwnerObject,bool bRecursive,TFunctionRef<void (TSet<UObject * > & Result,UObject * Obj,TNotNull<const UObject * > OwnerObject)> AddToResult)
```

AST · строки 165–203

```
171 Объявляет — TSet<UObject*> Result;
174 Объявляет — TArray<UObject*> PendingRefs;
175 Вызывает PendingRefs.Append(RootObjects)
178 Объявляет — TSet<UObject*> RefsProcessed;
181 Цикл с условием — while (PendingRefs.Num())
183   Объявляет — UObject* Iter = PendingRefs.Pop();
184   Вызывает RefsProcessed.Add(Iter)
186   Объявляет — FObjectDependencyFinder DependencyFinder(OwnerObject);
187   Вызывает Iter->Serialize(DependencyFinder)
188   Перебор — for (UObject* Obj : DependencyFinder.References)
190     Если (!RefsProcessed.Contains(Obj))
192       Если (bRecursive)
194         Вызывает PendingRefs.Add(Obj)
197       Вызывает AddToResult(Result, Obj, OwnerObject)
202 Возвращает Result
```

<a id="sym-494459"></a>

## UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromStruct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 207 · function

```
TSet<UObject * > UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromStruct(TNotNull<const UScriptStruct * > StructType,TNotNull<const void * > StructMemory,TNotNull<const UObject * > OwnerObject,bool bRecursive)
```

AST · строки 207–249

```
213 Объявляет — Private::FObjectDependencyFinder DependencyFinder(OwnerObject);
218 Объявляет — UScriptStruct* NonConstStructType = const_cast<UScriptStruct*>(static_cast<const UScriptStruct*>(StructType));
219 Объявляет — void* NonConstStructMemory = const_cast<void*>(static_cast<const void*>(StructMemory));
220 Вызывает NonConstStructType->SerializeItem(DependencyFinder, NonConstStructMemory, nullptr)
222 Объявляет — TSet<UObject*> Result;
224 Если (bRecursive)
227   Записывает в Result значение GetDirectSubobjectsOfOwnerFromRoots(DependencyFinder.References, OwnerObject, bRecursive)
231 Вызывает Result.Reserve(Result.Num() + DependencyFinder.References.Num())
232 Перебор — for (UObject* Obj : DependencyFinder.References)
234   Вызывает check(Obj)
236   Объявляет — UObject* DirectSubobjectOfOwner = Obj;
237   Цикл с условием — while (DirectSubobjectOfOwner && DirectSubobjectOfOwner->GetOuter() != OwnerObject)
239     Записывает в DirectSubobjectOfOwner значение DirectSubobjectOfOwner->GetOuter()
242   Если (DirectSubobjectOfOwner)
244     Вызывает Result.Add(DirectSubobjectOfOwner)
248 Возвращает Result
```

<a id="sym-494460"></a>

## UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromRoots

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 251 · function

```
TSet<UObject * > UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromRoots(const TArray<UObject * > & RootObjects,TNotNull<const UObject * > OwnerObject,bool bRecursive)
```

AST · строки 251–268

```
253 Возвращает Private::GetSubobjectsOfOwnerFromRootsImpl(RootObjects, OwnerObject, bRecursive, [](TSet<UObject*>& Result, UObject* Obj, TNotNull<const UObject*> OwnerObject) { UObject* DirectSubobjectOfOwner = Obj; // Walk up the outer chain to find the object that is the direct subobject of OwnerObject while (DirectSubobjectOfOwner && DirectSubobjectOfOwner->GetOuter() != OwnerObject) { DirectSubobjectOfOwner = DirectSubobjectOfOwner->GetOuter(); } if (DirectSubobjectOfOwner) { Result.Add(DirectSubobjectOfOwner); } })
```

<a id="sym-494461"></a>

## UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromRoots::__anon3568c0250102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 255 · function

```
UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromRoots::__anon3568c0250102(TSet<UObject*>& Result, UObject* Obj, TNotNull<const UObject*> OwnerObject)
```

Лямбда AST · строки 255–267

```
254 Захват лямбды — []
256 Объявляет — UObject* DirectSubobjectOfOwner = Obj;
258 Цикл с условием — while (DirectSubobjectOfOwner && DirectSubobjectOfOwner->GetOuter() != OwnerObject)
260   Записывает в DirectSubobjectOfOwner значение DirectSubobjectOfOwner->GetOuter()
263 Если (DirectSubobjectOfOwner)
265   Вызывает Result.Add(DirectSubobjectOfOwner)
```

<a id="sym-494462"></a>

## UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromRoots

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 270 · function

```
TSet<UObject * > UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromRoots(const TArray<UObject * > & RootObjects,TNotNull<const UObject * > OwnerObject,bool bRecursive)
```

AST · строки 270–277

```
272 Возвращает Private::GetSubobjectsOfOwnerFromRootsImpl(RootObjects, OwnerObject, bRecursive, [](TSet<UObject*>& Result, UObject* Obj, TNotNull<const UObject*> OwnerObject) { Result.Add(Obj); })
```

<a id="sym-494463"></a>

## UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromRoots::__anon3568c0250202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 274 · function

```
UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromRoots::__anon3568c0250202(TSet<UObject*>& Result, UObject* Obj, TNotNull<const UObject*> OwnerObject)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — []
275 Вызывает Result.Add(Obj)
```

<a id="sym-494464"></a>

## UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromStruct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 279 · function

```
TSet<UObject * > UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromStruct(TNotNull<const UScriptStruct * > StructType,TNotNull<const void * > StructMemory,TNotNull<const UObject * > OwnerObject,bool bRecursive)
```

AST · строки 279–312

```
285 Объявляет — Private::FObjectDependencyFinder DependencyFinder(OwnerObject);
290 Объявляет — UScriptStruct* NonConstStructType = const_cast<UScriptStruct*>(static_cast<const UScriptStruct*>(StructType));
291 Объявляет — void* NonConstStructMemory = const_cast<void*>(static_cast<const void*>(StructMemory));
292 Вызывает NonConstStructType->SerializeItem(DependencyFinder, NonConstStructMemory, nullptr)
294 Объявляет — TSet<UObject*> Result;
296 Если (bRecursive)
298   Записывает в Result значение GetAllSubobjectsOfOwnerFromRoots(DependencyFinder.References, OwnerObject, bRecursive)
304 Вызывает Result.Reserve(Result.Num() + DependencyFinder.References.Num())
305 Перебор — for (UObject* Obj : DependencyFinder.References)
307   Вызывает check(Obj)
308   Вызывает Result.Add(Obj)
311 Возвращает Result
```

<a id="sym-494465"></a>

## UE::MetaHuman::UnpackUtilities::MarkUnreferencedSubobjectsAsTransient

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 314 · function

```
void UE::MetaHuman::UnpackUtilities::MarkUnreferencedSubobjectsAsTransient(TNotNull<UObject * > OwnerObject)
```

AST · строки 314–340

```
316 Объявляет — UObject* Owner = OwnerObject;
320 Объявляет — TSet<UObject*> AllSubobjects;
321 Вызывает ForEachObjectWithOuter(Owner, [&AllSubobjects](UObject* Object) { AllSubobjects.Add(Object); }, EGetObjectsFlags::IncludeNestedObjects)
327 Объявляет — TArray<UObject*> Roots;
328 Вызывает Roots.Add(Owner)
329 Объявляет — const TSet<UObject*> ReferencedObjects = GetAllSubobjectsOfOwnerFromRoots(Roots, OwnerObject, /*bRecursive=*/ true);
333 Объявляет — const TSet<UObject*> UnreferencedObjects = AllSubobjects.Difference(ReferencedObjects);
335 Перебор — for (UObject* Object : UnreferencedObjects)
337   Вызывает Object->SetFlags(RF_Transient)
338   Вызывает Object->ClearFlags(RF_Public | RF_Standalone)
```

<a id="sym-494466"></a>

## UE::MetaHuman::UnpackUtilities::MarkUnreferencedSubobjectsAsTransient::__anon3568c0250302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 322 · function

```
UE::MetaHuman::UnpackUtilities::MarkUnreferencedSubobjectsAsTransient::__anon3568c0250302(UObject* Object)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [&AllSubobjects]
323 Вызывает AllSubobjects.Add(Object)
```

<a id="sym-494467"></a>

## UE::MetaHuman::UnpackUtilities::TryUnpackObject

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 342 · function

```
bool UE::MetaHuman::UnpackUtilities::TryUnpackObject(TNotNull<UObject * > Object,TNotNull<const UObject * > TopLevelAsset,FString & InOutAssetPackageName,TSet<FString> & OutUnpackedAssetPaths)
```

AST · строки 342–391

```
348 Если (!Object->IsInPackage(TopLevelAsset->GetPackage()))
351   Возвращает false
354 Если (InOutAssetPackageName.Len() == 0)
357   Возвращает false
360 Объявляет — bool bIsUnpackedPathAlreadyUsed = false;
361 Вызывает OutUnpackedAssetPaths.Add(InOutAssetPackageName, &bIsUnpackedPathAlreadyUsed)
363 Если (bIsUnpackedPathAlreadyUsed)
365   Объявляет — const FRegexPattern Pattern(TEXT("^(.*)_(\\d+)$"));
367   Цикл с условием — while (bIsUnpackedPathAlreadyUsed)
369     Объявляет — FRegexMatcher Matcher(Pattern, InOutAssetPackageName);
371     Если (Matcher.FindNext())
375       Объявляет — const int32 ExistingNameIndex = FCString::Atoi(*Matcher.GetCaptureGroup(2));
377       Записывает в InOutAssetPackageName значение FString::Format(TEXT("{0}_{1}"), { Matcher.GetCaptureGroup(1), ExistingNameIndex + 1 })
379     Иначе
382       Записывает в InOutAssetPackageName значение InOutAssetPackageName + TEXT("_2")
386     Вызывает OutUnpackedAssetPaths.Add(InOutAssetPackageName, &bIsUnpackedPathAlreadyUsed)
390 Возвращает Private::TryMoveObjectToAssetPackage(Object, InOutAssetPackageName)
```

<a id="sym-494468"></a>

## UE::MetaHuman::UnpackUtilities::TryUnpackItemAssetsFromMetaData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanUnpackUtilities.cpp, строка 393 · function

```
bool UE::MetaHuman::UnpackUtilities::TryUnpackItemAssetsFromMetaData(const FMetaHumanPaletteItemPath & BaseItemPath,FMetaHumanPipelineBuiltDataCollectionMutableView ItemBuiltData,const FString & UnpackFolder,const UMetaHumanCharacterEditorPipeline::FTryUnpackObjectDelegate & TryUnpackObjectDelegate)
```

AST · строки 393–438

```
399 Перебор — for (const FMetaHumanGeneratedAssetMetadata& AssetMetadata : ItemBuiltData[BaseItemPath].Metadata)
401   Если (!AssetMetadata.Object || AssetMetadata.Object->GetOuter()->IsA<UPackage>())
405     Переходит к следующей итерации — continue;
408   Объявляет — FString AssetPackagePath = UnpackFolder;
410   Если (!AssetMetadata.PreferredSubfolderPath.IsEmpty())
412     Если (AssetMetadata.bSubfolderIsAbsolute)
414       Записывает в AssetPackagePath значение AssetMetadata.PreferredSubfolderPath
416     Иначе
418       Записывает в AssetPackagePath значение AssetPackagePath / AssetMetadata.PreferredSubfolderPath
422   Если (!AssetMetadata.PreferredName.IsEmpty())
424     Записывает в AssetPackagePath значение AssetPackagePath / AssetMetadata.PreferredName
426   Иначе
428     Записывает в AssetPackagePath значение AssetPackagePath / AssetMetadata.Object->GetName()
431   Если (!TryUnpackObjectDelegate.Execute(AssetMetadata.Object, AssetPackagePath))
433     Возвращает false
437 Возвращает true
```

<a id="sym-494469"></a>

## UMetaHumanWardrobeItem::SetPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanWardrobeItem.cpp, строка 13 · function

```
void UMetaHumanWardrobeItem::SetPipeline(TNotNull<UMetaHumanItemPipeline * > InPipeline)
```

AST · строки 13–29

```
15 Записывает в Pipeline значение InPipeline
23 Если (!Pipeline->GetEditorPipeline())
25   Вызывает Pipeline->SetDefaultEditorPipeline()
```

<a id="sym-494470"></a>

## UMetaHumanWardrobeItem::GetEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanWardrobeItem.cpp, строка 31 · function

```
const UMetaHumanItemEditorPipeline * UMetaHumanWardrobeItem::GetEditorPipeline() const
```

AST · строки 31–34

```
33 Возвращает Pipeline ? Pipeline->GetEditorPipeline() : nullptr
```

<a id="sym-494471"></a>

## UMetaHumanWardrobeItem::GetPaletteEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanWardrobeItem.cpp, строка 36 · function

```
const UMetaHumanCharacterEditorPipeline * UMetaHumanWardrobeItem::GetPaletteEditorPipeline() const
```

Возвращает результат GetEditorPipeline без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GetEditorPipeline()
```

<a id="sym-494472"></a>

## UMetaHumanWardrobeItem::GetPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanWardrobeItem.cpp, строка 42 · function

```
TObjectPtr<const UMetaHumanItemPipeline> UMetaHumanWardrobeItem::GetPipeline() const
```

AST · строки 42–45

```
44 Возвращает Pipeline
```

<a id="sym-494473"></a>

## UMetaHumanWardrobeItem::GetPalettePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanWardrobeItem.cpp, строка 47 · function

```
const UMetaHumanCharacterPipeline * UMetaHumanWardrobeItem::GetPalettePipeline() const
```

Возвращает результат GetPipeline без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetPipeline()
```

<a id="sym-494474"></a>

## UMetaHumanWardrobeItem::IsExternal

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanWardrobeItem.cpp, строка 52 · function

```
bool UMetaHumanWardrobeItem::IsExternal() const
```

AST · строки 52–55

```
54 Возвращает GetOuter()->IsA<UPackage>()
```

<a id="sym-494475"></a>

## UMetaHumanWardrobeItem::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Private/MetaHumanWardrobeItem.cpp, строка 58 · function

```
void UMetaHumanWardrobeItem::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 58–69

```
60 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
62 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaHumanWardrobeItem, Pipeline))
64   Если (Pipeline)
66     Вызывает SetPipeline(Pipeline)
```

<a id="sym-494476"></a>

## FEditorOnlyAssetReference::FEditorOnlyAssetReference

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 39 · prototype

```
UE_API FEditorOnlyAssetReference::FEditorOnlyAssetReference()
```

[Разбор связанной реализации](symbols-0495.md#sym-494125)

<a id="sym-494477"></a>

## FEditorOnlyAssetReference::FEditorOnlyAssetReference

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 40 · prototype

```
UE_API FEditorOnlyAssetReference::FEditorOnlyAssetReference(const TSoftObjectPtr<UObject> & InAsset)
```

[Разбор связанной реализации](symbols-0495.md#sym-494126)

<a id="sym-494478"></a>

## FEditorOnlyAssetReference::FEditorOnlyAssetReference

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 41 · prototype

```
UE_API FEditorOnlyAssetReference::FEditorOnlyAssetReference(const FSoftObjectPath & InPath)
```

[Разбор связанной реализации](symbols-0495.md#sym-494127)

<a id="sym-494479"></a>

## FEditorOnlyAssetReference::FEditorOnlyAssetReference

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 42 · prototype

```
UE_API FEditorOnlyAssetReference::FEditorOnlyAssetReference(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0495.md#sym-494128)

<a id="sym-494480"></a>

## FEditorOnlyAssetReference::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 44 · prototype

```
UE_API FEditorOnlyAssetReference & FEditorOnlyAssetReference::operator =(const TSoftObjectPtr<UObject> & InAsset)
```

[Разбор связанной реализации](symbols-0495.md#sym-494129)

<a id="sym-494481"></a>

## FEditorOnlyAssetReference::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 45 · prototype

```
UE_API FEditorOnlyAssetReference & FEditorOnlyAssetReference::operator =(const FSoftObjectPath & InPath)
```

[Разбор связанной реализации](symbols-0495.md#sym-494130)

<a id="sym-494482"></a>

## FEditorOnlyAssetReference::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 46 · prototype

```
UE_API FEditorOnlyAssetReference & FEditorOnlyAssetReference::operator =(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0495.md#sym-494131)

<a id="sym-494483"></a>

## FEditorOnlyAssetReference::ToSoftObjectPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 49 · prototype

```
UE_API FSoftObjectPath FEditorOnlyAssetReference::ToSoftObjectPath() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494132)

Комментарий исходника

```
Returns the stored asset path. Available in all builds
```

<a id="sym-494484"></a>

## FEditorOnlyAssetReference::ToSoftObjectPtr

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 53 · prototype

```
UE_API TSoftObjectPtr<UObject> FEditorOnlyAssetReference::ToSoftObjectPtr() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494133)

Комментарий исходника

```
Returns the editor-only TSoftObjectPtr
```

<a id="sym-494485"></a>

## FEditorOnlyAssetReference::IsNull

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 57 · prototype

```
UE_API bool FEditorOnlyAssetReference::IsNull() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494134)

Комментарий исходника

```
These functions operate on the reference as an identifier and can be used in any build
```

<a id="sym-494486"></a>

## FEditorOnlyAssetReference::Reset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 58 · prototype

```
UE_API void FEditorOnlyAssetReference::Reset()
```

[Разбор связанной реализации](symbols-0495.md#sym-494135)

<a id="sym-494487"></a>

## FEditorOnlyAssetReference::ToString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 59 · prototype

```
UE_API FString FEditorOnlyAssetReference::ToString() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494136)

<a id="sym-494488"></a>

## FEditorOnlyAssetReference::GetAssetName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 60 · prototype

```
UE_API FString FEditorOnlyAssetReference::GetAssetName() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494137)

<a id="sym-494489"></a>

## FEditorOnlyAssetReference::LoadSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 64 · prototype

```
UE_API UObject * FEditorOnlyAssetReference::LoadSynchronous() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494138)

Комментарий исходника

```
These functions involve loading or fetching the referenced object and are therefore editor-only
```

<a id="sym-494490"></a>

## FEditorOnlyAssetReference::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 65 · prototype

```
UE_API bool FEditorOnlyAssetReference::IsValid() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494139)

<a id="sym-494491"></a>

## FEditorOnlyAssetReference::Get

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 66 · prototype

```
UE_API UObject * FEditorOnlyAssetReference::Get() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494140)

<a id="sym-494492"></a>

## FEditorOnlyAssetReference::Serialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 69 · prototype

```
UE_API bool FEditorOnlyAssetReference::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0495.md#sym-494141)

<a id="sym-494493"></a>

## FEditorOnlyAssetReference::SerializeFromMismatchedTag

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/EditorOnlyAssetReference.h, строка 70 · prototype

```
UE_API bool FEditorOnlyAssetReference::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0495.md#sym-494142)

<a id="sym-494494"></a>

## IMetaHumanValidationContext::ValidateWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/IMetaHumanValidationContext.h, строка 30 · prototype

```
bool IMetaHumanValidationContext::ValidateWardrobeItem(const class UMetaHumanWardrobeItem * InWardrobeItem)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-494495"></a>

## IMetaHumanCharacterActorInterface::SetMetaHumanInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterActorInterface.h, строка 40 · prototype

```
void IMetaHumanCharacterActorInterface::SetMetaHumanInstance(UMetaHumanInstance * MetaHumanInstance)
```

Явное объявление · строки 40–40

```
40 Событие IMetaHumanCharacterActorInterface::SetMetaHumanInstance допускает переопределение в Blueprint. Нативная точка реализации — SetMetaHumanInstance_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-494496"></a>

## IMetaHumanCharacterActorInterface::SetCharacterInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterActorInterface.h, строка 44 · prototype

```
void IMetaHumanCharacterActorInterface::SetCharacterInstance(UMetaHumanInstance * CharacterInstance)
```

Явное объявление · строки 44–44

```
44 Объявляет событие IMetaHumanCharacterActorInterface::SetCharacterInstance для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-494497"></a>

## IMetaHumanCharacterActorInterface::GetMetaHumanInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterActorInterface.h, строка 48 · prototype

```
UMetaHumanInstance * IMetaHumanCharacterActorInterface::GetMetaHumanInstance() const
```

Явное объявление · строки 48–48

```
48 Событие IMetaHumanCharacterActorInterface::GetMetaHumanInstance допускает переопределение в Blueprint. Нативная точка реализации — GetMetaHumanInstance_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-494498"></a>

## UMetaHumanCharacterEditorPipeline::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterEditorPipeline.h, строка 67 · prototype

```
UMetaHumanCharacterEditorPipeline::DECLARE_DELEGATE_OneParam(FOnUnpackComplete,EMetaHumanBuildStatus)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUnpackComplete,EMetaHumanBuildStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-494499"></a>

## UMetaHumanCharacterEditorPipeline::GetRuntimeCharacterPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterEditorPipeline.h, строка 72 · prototype

```
TNotNull<const UMetaHumanCharacterPipeline * > UMetaHumanCharacterEditorPipeline::GetRuntimeCharacterPipeline() const
```

Явное объявление · строки 72–72

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494500"></a>

## UMetaHumanCharacterEditorPipeline::IsPrincipalAssetClassCompatibleWithSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterEditorPipeline.h, строка 76 · prototype

```
bool UMetaHumanCharacterEditorPipeline::IsPrincipalAssetClassCompatibleWithSlot(FName SlotName,TNotNull<const UClass * > AssetClass) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494158)

Комментарий исходника

```
Returns true if an asset of the given class can be added to the given slot on a palette.
```

<a id="sym-494501"></a>

## UMetaHumanCharacterEditorPipeline::TestWardrobeItemCompatibilityWithSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterEditorPipeline.h, строка 79 · prototype

```
EMetaHumanWardrobeItemCompatibility UMetaHumanCharacterEditorPipeline::TestWardrobeItemCompatibilityWithSlot(FName SlotName,TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494159)

Комментарий исходника

```
Tests whether the given Wardrobe Item is compatible with the given slot on a palette.
```

<a id="sym-494502"></a>

## UMetaHumanCharacterEditorPipeline::IsWardrobeItemCompatibleWithSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterEditorPipeline.h, строка 82 · prototype

```
bool UMetaHumanCharacterEditorPipeline::IsWardrobeItemCompatibleWithSlot(FName SlotName,TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494160)

<a id="sym-494503"></a>

## UMetaHumanCharacterEditorPipeline::GetSpecification

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterEditorPipeline.h, строка 84 · prototype

```
TNotNull<const UMetaHumanCharacterEditorPipelineSpecification * > UMetaHumanCharacterEditorPipeline::GetSpecification() const
```

Явное объявление · строки 84–84

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494504"></a>

## UMetaHumanCharacterEditorPipeline::SetValidationContext

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterEditorPipeline.h, строка 92 · function

```
void UMetaHumanCharacterEditorPipeline::SetValidationContext(TScriptInterface<class IMetaHumanValidationContext> InValidationContext)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-494505"></a>

## FMetaHumanCharacterPipelineSlotEditorData::SupportsAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterEditorPipelineSpecification.h, строка 22 · prototype

```
UE_API bool FMetaHumanCharacterPipelineSlotEditorData::SupportsAsset(const FAssetData & Asset) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494162)

Комментарий исходника

```
Returns true if the given asset is accepted by this slot
```

<a id="sym-494506"></a>

## FMetaHumanCharacterPipelineSlotEditorData::SupportsAssetType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterEditorPipelineSpecification.h, строка 25 · prototype

```
UE_API bool FMetaHumanCharacterPipelineSlotEditorData::SupportsAssetType(TNotNull<const UClass * > AssetType) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494163)

Комментарий исходника

```
Returns true if the given asset class is supported by the slot
```

<a id="sym-494507"></a>

## UMetaHumanCharacterEditorPipelineSpecification::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterEditorPipelineSpecification.h, строка 59 · prototype

```
UE_API bool UMetaHumanCharacterEditorPipelineSpecification::IsValid(TNotNull<const UMetaHumanCharacterPipelineSpecification * > RuntimeSpec) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494164)

Комментарий исходника

```
Returns true if the editor specification is internally consistent and consistent with the
given runtime specification.
```

<a id="sym-494508"></a>

## FMetaHumanPaletteBuiltData::HasBuildOutputForItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 30 · prototype

```
bool FMetaHumanPaletteBuiltData::HasBuildOutputForItem(const FMetaHumanPaletteItemPath & ItemPath) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494165)

Комментарий исходника

```
Returns true if there is any build output for this specific item
```

<a id="sym-494509"></a>

## FMetaHumanPaletteBuiltData::ContainsOnlyValidBuildOutputForItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 38 · prototype

```
bool FMetaHumanPaletteBuiltData::ContainsOnlyValidBuildOutputForItem(const FMetaHumanPaletteItemPath & ItemPath) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494166)

Комментарий исходника

```
Returns true if this struct contains *only* the build output for the given item and its 
sub-items. 

This is used to validate the output of item pipelines.
```

<a id="sym-494510"></a>

## FMetaHumanPaletteBuiltData::IntegrateItemBuiltData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 47 · prototype

```
void FMetaHumanPaletteBuiltData::IntegrateItemBuiltData(const FMetaHumanPaletteItemPath & SourceItemPath,FName SourceItemSlotName,FMetaHumanPaletteBuiltData && SourceItemBuiltData)
```

[Разбор связанной реализации](symbols-0495.md#sym-494167)

Комментарий исходника

```
Move the build output from an item into this struct.

Call ContainsOnlyValidBuildOutputForItem on the source data first, to ensure it's valid.
Passing invalid source data into this function will cause an assertion to fail.
```

<a id="sym-494511"></a>

## UMetaHumanCharacterPalette::TryAddItemFromPrincipalAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 85 · prototype

```
bool UMetaHumanCharacterPalette::TryAddItemFromPrincipalAsset(FName SlotName,const FSoftObjectPath & PrincipalAsset,FMetaHumanPaletteItemKey & OutNewItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494169)

Комментарий исходника

```
Creates a new internal Wardrobe Item for a principal asset and adds it to the palette.
```

<a id="sym-494512"></a>

## UMetaHumanCharacterPalette::TryAddItemFromWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 94 · prototype

```
bool UMetaHumanCharacterPalette::TryAddItemFromWardrobeItem(FName SlotName,UMetaHumanWardrobeItem * WardrobeItem,FMetaHumanPaletteItemKey & OutNewItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494170)

Комментарий исходника

```
Adds a Wardrobe Item to the palette. 

The Wardrobe Item must be a self-contained asset, rather than an internal Wardrobe Item from 
another palette.
```

<a id="sym-494513"></a>

## UMetaHumanCharacterPalette::TryAddItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 105 · prototype

```
bool UMetaHumanCharacterPalette::TryAddItem(const FMetaHumanCharacterPaletteItem & NewItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494168)

Комментарий исходника

```
Adds an item to this palette, if there's no existing item with the same key.

Prefer to call TryAddItemFromPrincipalAsset or TryAddItemFromWardrobeItem if possible, as
those handle setting up the item correctly for you.

This function is guaranteed to succeed if the item's Variation is set from a call to 
GenerateUniqueVariationName.
```

<a id="sym-494514"></a>

## UMetaHumanCharacterPalette::TryRemoveItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 111 · prototype

```
bool UMetaHumanCharacterPalette::TryRemoveItem(const FMetaHumanPaletteItemKey & ExistingKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494171)

Комментарий исходника

```
Removes a single item from the palette for the given key. Returns boolean indicating
success or failure of the operation.
```

<a id="sym-494515"></a>

## UMetaHumanCharacterPalette::TryUpdateItemNonBuildProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 118 · prototype

```
bool UMetaHumanCharacterPalette::TryUpdateItemNonBuildProperties(const FMetaHumanPaletteItemKey & Key,const FMetaHumanCharacterPaletteItem & Source)
```

[Разбор связанной реализации](symbols-0495.md#sym-494175)

Комментарий исходника

```
Update fields on the item that don't contribute to the palette build.

Doesn't invalidate the build.
```

<a id="sym-494516"></a>

## UMetaHumanCharacterPalette::TryReplaceItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 133 · prototype

```
bool UMetaHumanCharacterPalette::TryReplaceItem(const FMetaHumanPaletteItemKey & ExistingKey,const FMetaHumanCharacterPaletteItem & NewItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494173)

Комментарий исходника

```
Replace an existing item with a new item.

The new item is allowed to have a different item key.

The list of items is ordered, and the new item will be put at the same index as the existing
item it replaces. In other words, the existing item will be overwritten in place by the new
one.

If the new item's key conflicts with another item in the palette, this operation will fail.
It's guaranteed to succeed if an item matching ExistingKey exists, and the new item's 
Variation is set from a call to GenerateUniqueVariationName.
```

<a id="sym-494517"></a>

## UMetaHumanCharacterPalette::RemoveAllItemsForSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 140 · prototype

```
int32 UMetaHumanCharacterPalette::RemoveAllItemsForSlot(FName SlotName)
```

[Разбор связанной реализации](symbols-0495.md#sym-494177)

Комментарий исходника

```
Remove all items assigned to the given slot

Returns the number of items that were removed.
```

<a id="sym-494518"></a>

## UMetaHumanCharacterPalette::GenerateUniqueVariationName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 148 · prototype

```
FName UMetaHumanCharacterPalette::GenerateUniqueVariationName(const FMetaHumanPaletteItemKey & SourceKey) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494179)

Комментарий исходника

```
If this palette already contains an item matching the SourceKey, generate a variation name 
that doesn't match any existing item.

If there is no matching item, simply returns SourceKey's Variation.
```

<a id="sym-494519"></a>

## UMetaHumanCharacterPalette::GetPaletteEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 150 · prototype

```
const UMetaHumanCharacterEditorPipeline * UMetaHumanCharacterPalette::GetPaletteEditorPipeline() const
```

Явное объявление · строки 150–150

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494520"></a>

## UMetaHumanCharacterPalette::ContainsItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 155 · prototype

```
bool UMetaHumanCharacterPalette::ContainsItem(const FMetaHumanPaletteItemKey & Key) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494181)

Комментарий исходника

```
Returns true if an item with the given key exists in this palette
```

<a id="sym-494521"></a>

## UMetaHumanCharacterPalette::TryFindItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 158 · prototype

```
bool UMetaHumanCharacterPalette::TryFindItem(const FMetaHumanPaletteItemKey & Key,FMetaHumanCharacterPaletteItem & OutItem) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494183)

Комментарий исходника

```
Fetches the item with the given key, if it exists
```

<a id="sym-494522"></a>

## UMetaHumanCharacterPalette::TryResolveItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 161 · prototype

```
bool UMetaHumanCharacterPalette::TryResolveItem(const FMetaHumanPaletteItemPath & ItemPath,const UMetaHumanCharacterPalette * & OutContainingPalette,FMetaHumanCharacterPaletteItem & OutItem) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494185)

Комментарий исходника

```
Try to find the item and its containing palette referenced by the given path.
```

<a id="sym-494523"></a>

## UMetaHumanCharacterPalette::TryResolvePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 168 · prototype

```
bool UMetaHumanCharacterPalette::TryResolvePipeline(const FMetaHumanPaletteItemPath & ItemPath,const UMetaHumanCharacterPipeline * & OutPipeline) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494186)

Комментарий исходника

```
Try to find the pipeline corresponding to the given item path.

Note that an empty item path refers to the Collection itself.
```

<a id="sym-494524"></a>

## UMetaHumanCharacterPalette::TryResolveItemPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 177 · prototype

```
bool UMetaHumanCharacterPalette::TryResolveItemPipeline(const FMetaHumanPaletteItemPath & ItemPath,const UMetaHumanItemPipeline * & OutPipeline) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494187)

Комментарий исходника

```
Same as TryResolvePipeline, except that it can only resolve item pipelines, not the 
Collection's pipeline.

This is convenient if you know the path corresponds to an item, because it saves you from
having to cast the return value to UMetaHumanItemPipeline.
```

<a id="sym-494525"></a>

## UMetaHumanCharacterPalette::GetItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 180 · prototype

```
const TArray<FMetaHumanCharacterPaletteItem> & UMetaHumanCharacterPalette::GetItems() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494180)

Комментарий исходника

```
Provides const access to the items array
```

<a id="sym-494526"></a>

## UMetaHumanCharacterPalette::GetPalettePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 182 · prototype

```
const UMetaHumanCharacterPipeline * UMetaHumanCharacterPalette::GetPalettePipeline() const
```

Явное объявление · строки 182–182

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494527"></a>

## UMetaHumanCharacterPalette::CopyContentsFromPalette

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 196 · prototype

```
void UMetaHumanCharacterPalette::CopyContentsFromPalette(TNotNull<const UMetaHumanCharacterPalette * > Other)
```

[Разбор связанной реализации](symbols-0495.md#sym-494188)

Комментарий исходника

```
Copies the contents of the Other palette into this palette, discarding this palette's
existing contents.

Used for setting up a palette to match another palette as closely as possible.

Should give a near-identical result to DuplicateObject on Other, except that it updates 
this object in place instead of creating a new object.
```

<a id="sym-494528"></a>

## UMetaHumanCharacterPalette::OnItemsModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 203 · prototype

```
void UMetaHumanCharacterPalette::OnItemsModified()
```

[Разбор связанной реализации](symbols-0495.md#sym-494189)

Комментарий исходника

```
Called when any of the palette's items are modified, e.g. when items are added or removed.

This allows subclasses to rebuild any derived data.
```

<a id="sym-494529"></a>

## UMetaHumanCharacterPalette::TryImportWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 213 · prototype

```
bool UMetaHumanCharacterPalette::TryImportWardrobeItem(FName SlotName,TNotNull<const UMetaHumanWardrobeItem * > SourceWardrobeItem,FMetaHumanPaletteItemKey & OutNewItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494191)

Комментарий исходника

```
Called by TryAddItemFromWardrobeItem when TestWardrobeItemCompatibilityWithSlot returns Import.

Subclasses that support importing Wardrobe Items with alternative pipelines should override
this to delegate to their Collection Editor Pipeline's TryCreateItemForImport.

@return true if the item was imported and added to the palette
```

<a id="sym-494530"></a>

## UMetaHumanCharacterPalette::AddItemFromKnownCompatibleWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPalette.h, строка 229 · prototype

```
void UMetaHumanCharacterPalette::AddItemFromKnownCompatibleWardrobeItem(FName SlotName,TNotNull<UMetaHumanWardrobeItem * > WardrobeItem,FMetaHumanPaletteItemKey & OutNewItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494190)

<a id="sym-494531"></a>

## FMetaHumanCharacterPaletteItem::GetItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPaletteItem.h, строка 24 · prototype

```
FMetaHumanPaletteItemKey FMetaHumanCharacterPaletteItem::GetItemKey() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494192)

Комментарий исходника

```
Return a key for this item that must be unique within its containing palette
```

<a id="sym-494532"></a>

## FMetaHumanCharacterPaletteItem::GetOrGenerateDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPaletteItem.h, строка 32 · prototype

```
FText FMetaHumanCharacterPaletteItem::GetOrGenerateDisplayName() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494193)

Комментарий исходника

```
Return a friendly name that can be displayed in the UI

If DisplayName is set, this just returns DisplayName, otherwise it will use the other 
properties to generate a name.
```

<a id="sym-494533"></a>

## FMetaHumanCharacterPaletteItem::LoadPrincipalAssetSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPaletteItem.h, строка 41 · prototype

```
UObject * FMetaHumanCharacterPaletteItem::LoadPrincipalAssetSynchronous() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494194)

Комментарий исходника

```
Convenience function for calling LoadSynchronous on the Wardrobe Item's principal asset.

Editor only because principal assets are not guaranteed to be cooked, so we shouldn't rely
on loading them outside the editor.
```

<a id="sym-494534"></a>

## UMetaHumanCharacterPaletteProjectSettings::UMetaHumanCharacterPaletteProjectSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPaletteProjectSettings.h, строка 18 · prototype

```
UMetaHumanCharacterPaletteProjectSettings::UMetaHumanCharacterPaletteProjectSettings()
```

[Разбор связанной реализации](symbols-0495.md#sym-494198)

<a id="sym-494535"></a>

## UMetaHumanCharacterPaletteProjectSettings::GetCategoryName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPaletteProjectSettings.h, строка 21 · function

```
FName UMetaHumanCharacterPaletteProjectSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FName("Plugins")
```

<a id="sym-494536"></a>

## UMetaHumanCharacterPaletteProjectSettings::GetSectionName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPaletteProjectSettings.h, строка 22 · function

```
FName UMetaHumanCharacterPaletteProjectSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "MetaHumanCharacterPalette". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FName("MetaHumanCharacterPalette")
```

<a id="sym-494537"></a>

## UMetaHumanCharacterPaletteProjectSettings::GetSectionText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPaletteProjectSettings.h, строка 24 · function

```
FText UMetaHumanCharacterPaletteProjectSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "MetaHumanCharacterPaletteProjectSettings", "SettingsName", "MetaHuman Character Build". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("MetaHumanCharacterPaletteProjectSettings", "SettingsName", "MetaHuman Character Build")
```

<a id="sym-494538"></a>

## UMetaHumanCharacterPaletteProjectSettings::GetSectionDescription

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPaletteProjectSettings.h, строка 25 · function

```
FText UMetaHumanCharacterPaletteProjectSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "MetaHumanCharacterProjectSettings", "SettingsDescription", "Configuration settings for MetaHuman Character build features". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("MetaHumanCharacterProjectSettings", "SettingsDescription", "Configuration settings for MetaHuman Character build features")
```

<a id="sym-494539"></a>

## FMetaHumanAssemblyOutput::FMetaHumanAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipeline.h, строка 83 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMetaHumanAssemblyOutput::FMetaHumanAssemblyOutput()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494540"></a>

## FMetaHumanAssemblyOutput::FMetaHumanAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipeline.h, строка 84 · prototype

```
FMetaHumanAssemblyOutput::FMetaHumanAssemblyOutput(const FMetaHumanAssemblyOutput & Other)
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494541"></a>

## FMetaHumanAssemblyOutput::FMetaHumanAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipeline.h, строка 85 · prototype

```
FMetaHumanAssemblyOutput::FMetaHumanAssemblyOutput(FMetaHumanAssemblyOutput && Other)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494542"></a>

## FMetaHumanAssemblyOutput::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipeline.h, строка 86 · prototype

```
FMetaHumanAssemblyOutput & FMetaHumanAssemblyOutput::operator =(const FMetaHumanAssemblyOutput & Other)
```

Явное объявление · строки 86–86

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494543"></a>

## UMetaHumanCharacterPipeline::SetDefaultEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipeline.h, строка 152 · prototype

```
void UMetaHumanCharacterPipeline::SetDefaultEditorPipeline()
```

Явное объявление · строки 152–152

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494544"></a>

## UMetaHumanCharacterPipeline::SetInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipeline.h, строка 172 · prototype

```
UE_API void UMetaHumanCharacterPipeline::SetInstanceParameters(const FInstancedStruct & ParameterContext,const FInstancedPropertyBag & Parameters) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494199)

Комментарий исходника

```
Apply the Instance Parameter values to the Assembly Output.

The Parameters argument is guaranteed to have the same members as the struct returned in the
FMetaHumanInstanceParameterOutput that was produced during assembly.

ParameterContext will be the same struct returned in FMetaHumanInstanceParameterOutput.

Implementations can assume that no member variables on this Pipeline instance have been 
modified since the assembly was done.

If the parameter values are out of the expected range, implementations should try to handle 
this gracefully, e.g. by clamping to the allowed range. They may log warnings or errors 
about this, but should not assert or crash if at all possible.
```

<a id="sym-494545"></a>

## UMetaHumanCharacterPipeline::GetSpecification

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipeline.h, строка 179 · prototype

```
TNotNull<const UMetaHumanCharacterPipelineSpecification * > UMetaHumanCharacterPipeline::GetSpecification() const
```

Явное объявление · строки 179–179

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494546"></a>

## UMetaHumanCharacterPipeline::FilterPinnedSlotSelectionsToItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipeline.h, строка 185 · prototype

```
UE_API TArrayView<const FMetaHumanPinnedSlotSelection> UMetaHumanCharacterPipeline::FilterPinnedSlotSelectionsToItem(TArrayView<const FMetaHumanPinnedSlotSelection> SortedSlotSelections,const FMetaHumanPaletteItemPath & FilteredItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494200)

Комментарий исходника

```
Takes a sorted list of selections and returns a view of any selections that relate to the filtered item or its sub-items.
```

<a id="sym-494547"></a>

## UMetaHumanCharacterPipeline::FilterItemPaths

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipeline.h, строка 190 · prototype

```
UE_API TArrayView<const FMetaHumanPaletteItemPath> UMetaHumanCharacterPipeline::FilterItemPaths(TArrayView<const FMetaHumanPaletteItemPath> SortedItemPaths,const FMetaHumanPaletteItemPath & FilteredItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494202)

Комментарий исходника

```
Takes a sorted list of item paths and returns a view of any that include the filtered item.
```

<a id="sym-494548"></a>

## FMetaHumanCharacterPipelineSlot::IsVirtual

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipelineSpecification.h, строка 123 · prototype

```
UE_API bool FMetaHumanCharacterPipelineSlot::IsVirtual() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494204)

<a id="sym-494549"></a>

## UMetaHumanCharacterPipelineSpecification::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipelineSpecification.h, строка 183 · prototype

```
UE_API bool UMetaHumanCharacterPipelineSpecification::IsValid() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494205)

<a id="sym-494550"></a>

## UMetaHumanCharacterPipelineSpecification::ResolveRealSlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCharacterPipelineSpecification.h, строка 190 · prototype

```
UE_API TOptional<FName> UMetaHumanCharacterPipelineSpecification::ResolveRealSlotName(FName SlotName) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494206)

Комментарий исходника

```
Given a virtual or real slot name, returns the real slot that it resolves to.

If the slot name is not found, the return value will be unset.
```

<a id="sym-494551"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 42 · prototype

```
DECLARE_DELEGATE_OneParam(FOnMetaHumanCharacterAssetsUnpacked,EMetaHumanCharacterAssetsUnpackResult)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMetaHumanCharacterAssetsUnpacked,EMetaHumanCharacterAssetsUnpackResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-494552"></a>

## FMetaHumanCollectionBuiltData::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 53 · prototype

```
bool FMetaHumanCollectionBuiltData::IsValid() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494207)

Комментарий исходника

```
Returns true if this built data has been populated from a successful build
```

<a id="sym-494553"></a>

## UMetaHumanCollection::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 76 · prototype

```
UMetaHumanCollection::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPaletteBuilt,EMetaHumanCharacterPaletteBuildQuality)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPaletteBuilt,EMetaHumanCharacterPaletteBuildQuality). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-494554"></a>

## UMetaHumanCollection::UMetaHumanCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 78 · prototype

```
UMetaHumanCollection::UMetaHumanCollection()
```

[Разбор связанной реализации](symbols-0495.md#sym-494208)

<a id="sym-494555"></a>

## UMetaHumanCollection::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 82 · prototype

```
UMetaHumanCollection::DECLARE_MULTICAST_DELEGATE(FOnCollectionBuilt)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCollectionBuilt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-494556"></a>

## UMetaHumanCollection::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 83 · prototype

```
UMetaHumanCollection::DECLARE_MULTICAST_DELEGATE(FOnPipelineChanged)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPipelineChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-494557"></a>

## UMetaHumanCollection::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 84 · prototype

```
UMetaHumanCollection::DECLARE_DELEGATE_OneParam(FOnBuildComplete,EMetaHumanBuildStatus)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBuildComplete,EMetaHumanBuildStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-494558"></a>

## UMetaHumanCollection::SetQuality

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 91 · prototype

```
void UMetaHumanCollection::SetQuality(EMetaHumanCharacterPaletteBuildQuality InQuality)
```

[Разбор связанной реализации](symbols-0495.md#sym-494209)

Комментарий исходника

```
Set the Quality that will be used when this Collection is built.

Clears built data if changing to a different quality level.
```

<a id="sym-494559"></a>

## UMetaHumanCollection::Build

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 94 · prototype

```
void UMetaHumanCollection::Build(const FInstancedStruct & BuildInput,const FOnBuildComplete & OnComplete,const TArray<FMetaHumanPinnedSlotSelection> & PinnedSlotSelections=TArray<FMetaHumanPinnedSlotSelection> (),const TArray<FMetaHumanPaletteItemPath> & ItemsToExclude=TArray<FMetaHumanPaletteItemPath> ())
```

[Разбор связанной реализации](symbols-0495.md#sym-494210)

Комментарий исходника

```
Builds the collection so that Instances can assemble characters from it
```

<a id="sym-494560"></a>

## UMetaHumanCollection::Build

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 101 · prototype

```
void UMetaHumanCollection::Build(const FInstancedStruct & BuildInput,EMetaHumanCharacterPaletteBuildQuality InQuality,ITargetPlatform * TargetPlatform,const FOnBuildComplete & OnComplete,const TArray<FMetaHumanPinnedSlotSelection> & PinnedSlotSelections=TArray<FMetaHumanPinnedSlotSelection> (),const TArray<FMetaHumanPaletteItemPath> & ItemsToExclude=TArray<FMetaHumanPaletteItemPath> ())
```

[Разбор связанной реализации](symbols-0495.md#sym-494214)

<a id="sym-494561"></a>

## UMetaHumanCollection::ClearBuiltData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 110 · prototype

```
void UMetaHumanCollection::ClearBuiltData()
```

[Разбор связанной реализации](symbols-0495.md#sym-494215)

Комментарий исходника

```
Clear any built data in this Collection, resetting it to an unbuilt state
```

<a id="sym-494562"></a>

## UMetaHumanCollection::RefreshBuildCacheGuid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 113 · prototype

```
void UMetaHumanCollection::RefreshBuildCacheGuid()
```

[Разбор связанной реализации](symbols-0495.md#sym-494216)

Комментарий исходника

```
Regenerates the BuildCacheGuid, invalidating any cached build results for this Collection.
```

<a id="sym-494563"></a>

## UMetaHumanCollection::UnpackAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 122 · prototype

```
void UMetaHumanCollection::UnpackAssets(const FOnMetaHumanCharacterAssetsUnpacked & OnComplete=FOnMetaHumanCharacterAssetsUnpacked ())
```

[Разбор связанной реализации](symbols-0495.md#sym-494217)

Комментарий исходника

```
Moves any built assets stored within this Collection to their own asset packages, making them
standalone assets that can be referenced from other objects.

The Collection can still be used as normal after this, as it will still reference the unpacked
assets as it did before they were unpacked.
```

<a id="sym-494564"></a>

## UMetaHumanCollection::SetDefaultPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 129 · prototype

```
void UMetaHumanCollection::SetDefaultPipeline()
```

[Разбор связанной реализации](symbols-0495.md#sym-494219)

Комментарий исходника

```
Sets the default Pipeline from the project settings.

Call this after constructing a Collection if you don't have a specific Pipeline to use.
```

<a id="sym-494565"></a>

## UMetaHumanCollection::SetPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 139 · prototype

```
void UMetaHumanCollection::SetPipeline(UMetaHumanCollectionPipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0495.md#sym-494220)

Комментарий исходника

```
Set the Pipeline for this Collection to use.

It's not necessary to provide each Collection instance with a unique Pipeline instance, as the 
Pipeline is intended to be stateless. However, the Pipeline instance will be editable in
Details panels wherever the Collection is visible for editing, and users editing a Pipeline's
properties from there may be surprised if these edits affect other Collections.
```

<a id="sym-494566"></a>

## UMetaHumanCollection::SetPipelineFromClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 144 · prototype

```
void UMetaHumanCollection::SetPipelineFromClass(TSubclassOf<UMetaHumanCollectionPipeline> InPipelineClass)
```

[Разбор связанной реализации](symbols-0495.md#sym-494221)

Комментарий исходника

```
Sets the Pipeline to be an instance of the given class
```

<a id="sym-494567"></a>

## UMetaHumanCollection::GetEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 147 · prototype

```
const UMetaHumanCollectionEditorPipeline * UMetaHumanCollection::GetEditorPipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494222)

Комментарий исходника

```
Convenience function to access the editor pipeline
```

<a id="sym-494568"></a>

## UMetaHumanCollection::GetPaletteEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 149 · prototype

```
const UMetaHumanCharacterEditorPipeline * UMetaHumanCollection::GetPaletteEditorPipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494223)

<a id="sym-494569"></a>

## UMetaHumanCollection::TryRemoveItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 151 · prototype

```
bool UMetaHumanCollection::TryRemoveItem(const FMetaHumanPaletteItemKey & ExistingKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494224)

<a id="sym-494570"></a>

## UMetaHumanCollection::CopyContentsFrom

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 164 · prototype

```
void UMetaHumanCollection::CopyContentsFrom(TNotNull<const UMetaHumanCollection * > Other)
```

[Разбор связанной реализации](symbols-0495.md#sym-494226)

Комментарий исходника

```
Copies the contents of the Other Collection into this Collection, discarding this 
Collection's existing contents and leaving it in an unbuilt state.

Used for copying edits from a temporary Collection back to the persistent Collection.

Contents in this case refers to the Collection's items and its default MetaHuman Instance.

Note that some properties, such as Quality, are considered settings rather than contents and
are intentionally not copied.
```

<a id="sym-494571"></a>

## UMetaHumanCollection::GetMutablePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 171 · prototype

```
UMetaHumanCollectionPipeline * UMetaHumanCollection::GetMutablePipeline()
```

[Разбор связанной реализации](symbols-0495.md#sym-494227)

Комментарий исходника

```
The Pipeline targeted by this Collection. 

May be null if the user hasn't set a pipeline yet.
```

<a id="sym-494572"></a>

## UMetaHumanCollection::GetPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 179 · prototype

```
const UMetaHumanCollectionPipeline * UMetaHumanCollection::GetPipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494228)

Комментарий исходника

```
The Pipeline targeted by this Collection. 

May be null if the user hasn't set a pipeline yet.
```

<a id="sym-494573"></a>

## UMetaHumanCollection::GetPalettePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 181 · prototype

```
const UMetaHumanCharacterPipeline * UMetaHumanCollection::GetPalettePipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494229)

<a id="sym-494574"></a>

## UMetaHumanCollection::GetBuiltData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 184 · prototype

```
const FMetaHumanCollectionBuiltData & UMetaHumanCollection::GetBuiltData() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494230)

Комментарий исходника

```
Note that the returned data is not guaranteed to be valid. Call IsValid on the result to check.
```

<a id="sym-494575"></a>

## UMetaHumanCollection::GetBuiltData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 187 · prototype

```
const FMetaHumanCollectionBuiltData & UMetaHumanCollection::GetBuiltData(EMetaHumanCharacterPaletteBuildQuality InQuality) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494231)

<a id="sym-494576"></a>

## UMetaHumanCollection::GetQuality

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 190 · prototype

```
EMetaHumanCharacterPaletteBuildQuality UMetaHumanCollection::GetQuality() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494232)

Комментарий исходника

```
Note that in any cooked Collection, Quality will always be Production.
```

<a id="sym-494577"></a>

## UMetaHumanCollection::GetDefaultInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 198 · prototype

```
TNotNull<const UMetaHumanInstance * > UMetaHumanCollection::GetDefaultInstance() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494233)

Комментарий исходника

```
The Collection contains a default instance that is used for preview. 

Guaranteed to be non-null.
```

<a id="sym-494578"></a>

## UMetaHumanCollection::GetMutableDefaultInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 200 · prototype

```
TNotNull<UMetaHumanInstance * > UMetaHumanCollection::GetMutableDefaultInstance()
```

[Разбор связанной реализации](symbols-0495.md#sym-494235)

<a id="sym-494579"></a>

## UMetaHumanCollection::PostInitProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 203 · prototype

```
void UMetaHumanCollection::PostInitProperties()
```

[Разбор связанной реализации](symbols-0495.md#sym-494236)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-494580"></a>

## UMetaHumanCollection::PreSave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 204 · prototype

```
void UMetaHumanCollection::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0495.md#sym-494237)

<a id="sym-494581"></a>

## UMetaHumanCollection::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 205 · prototype

```
void UMetaHumanCollection::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0495.md#sym-494238)

<a id="sym-494582"></a>

## UMetaHumanCollection::PropagateVirtualSlotSelections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 224 · prototype

```
TArray<FMetaHumanPipelineSlotSelectionData> UMetaHumanCollection::PropagateVirtualSlotSelections(const TArray<FMetaHumanPipelineSlotSelectionData> & Selections) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494239)

Комментарий исходника

```
Resolves virtual slots in the given array of selections.

For each selection in the array, if that selection targets a virtual slot, it will be 
updated to target the underlying real slot.

Once this is done, code using the resulting array can just operate on real slots and doesn't
have to handle virtual slots at all.

This function assumes that PipelineSpec is valid (i.e. PipelineSpec->IsValid() returns true),
otherwise it may assert or never return.

Any selections that don't resolve to valid items in the Collection will be omitted from the 
returned array.
```

<a id="sym-494583"></a>

## UMetaHumanCollection::GetUnpackFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 270 · prototype

```
FString UMetaHumanCollection::GetUnpackFolder() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494240)

Комментарий исходника

```
Returns the folder path where the assets will be unpacked, depending on the UnpackPathMode
```

<a id="sym-494584"></a>

## UMetaHumanCollection::OnItemsModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 280 · prototype

```
void UMetaHumanCollection::OnItemsModified()
```

[Разбор связанной реализации](symbols-0495.md#sym-494241)

<a id="sym-494585"></a>

## UMetaHumanCollection::TryImportWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 281 · prototype

```
bool UMetaHumanCollection::TryImportWardrobeItem(FName SlotName,TNotNull<const UMetaHumanWardrobeItem * > SourceWardrobeItem,FMetaHumanPaletteItemKey & OutNewItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494225)

<a id="sym-494586"></a>

## UMetaHumanCollection::GetDisallowedPipelineClasses

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollection.h, строка 294 · prototype

```
TArray<UClass * > UMetaHumanCollection::GetDisallowedPipelineClasses() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494234)

Комментарий исходника

```
Returns the list of Collection Pipeline classes that should *not* be selectable in the Collection editor.

This is used to exclude pipelines that are intended for use by MetaHuman Creator only.
```

<a id="sym-494587"></a>

## UMetaHumanPaletteKeyBlueprintLibrary::ReferencesSameAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 39 · prototype

```
UE_API bool UMetaHumanPaletteKeyBlueprintLibrary::ReferencesSameAsset(const FMetaHumanPaletteItemKey & InKey,const FMetaHumanPaletteItemKey & InOther)
```

[Разбор связанной реализации](symbols-0495.md#sym-494245)

Комментарий исходника

```
@brief Returns true if the other key is identical to this one except for Variation
```

<a id="sym-494588"></a>

## UMetaHumanPaletteKeyBlueprintLibrary::ToAssetNameString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 45 · prototype

```
UE_API FString UMetaHumanPaletteKeyBlueprintLibrary::ToAssetNameString(const FMetaHumanPaletteItemKey & InKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494246)

Комментарий исходника

```
@brief Produces a string suitable for using as part of an asset name
```

<a id="sym-494589"></a>

## UMetaHumanPaletteKeyBlueprintLibrary::IsNull

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 51 · prototype

```
UE_API bool UMetaHumanPaletteKeyBlueprintLibrary::IsNull(const FMetaHumanPaletteItemKey & InKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494247)

Комментарий исходника

```
@brief Returns true if the key is the null item key (does not reference any asset).
```

<a id="sym-494590"></a>

## UMetaHumanPaletteItemPathBlueprintLibrary::MakeItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 70 · prototype

```
UE_API FMetaHumanPaletteItemPath UMetaHumanPaletteItemPathBlueprintLibrary::MakeItemPath(const FMetaHumanPaletteItemKey & InItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494248)

Комментарий исходника

```
@brief Constructs a FMetaHumanPaletteItemPath from a FMetaHumanPaletteItemKey.

Exposed as a Make function for FMetaHumanPaletteItemPath.
```

<a id="sym-494591"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetBoolInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 147 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetBoolInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,bool & OutValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494249)

<a id="sym-494592"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetBoolInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 150 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetBoolInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,bool InValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494250)

<a id="sym-494593"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetFloatInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 153 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetFloatInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,float & OutValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494251)

<a id="sym-494594"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetFloatInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 156 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetFloatInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,float InValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494252)

<a id="sym-494595"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetNameInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 159 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetNameInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,FName & OutValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494253)

<a id="sym-494596"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetNameInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 162 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetNameInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,FName InValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494254)

<a id="sym-494597"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetStringInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 165 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetStringInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,FString & OutValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494255)

<a id="sym-494598"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetStringInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 168 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetStringInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,const FString & InValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494256)

<a id="sym-494599"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetColorInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 171 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetColorInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,FLinearColor & OutValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494257)

<a id="sym-494600"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetColorInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 174 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetColorInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494259)

<a id="sym-494601"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetObjectInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 184 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetObjectInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,UObject * & OutValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494260)

Комментарий исходника

```
Get the object value of an Object-typed parameter.

@param OutValue Receives the current value, possibly nullptr if the parameter is unset.
@return true if the read succeeded, false on type mismatch or if the parameter could not
        be located on the instance.
```

<a id="sym-494602"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetObjectInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 195 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetObjectInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,UObject * InValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494262)

Комментарий исходника

```
Set the object value of an Object-typed parameter.

The provided object's class must derive from FMetaHumanCharacterInstanceParameter::ObjectClass.
Pass nullptr to clear the parameter.

@return true if the write succeeded.
```

<a id="sym-494603"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetSoftObjectInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 204 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::GetSoftObjectInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,TSoftObjectPtr<UObject> & OutValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494264)

Комментарий исходника

```
Get the soft-object path of a SoftObject-typed parameter.

@param OutValue Receives the current path, which may be empty if the parameter is unset.
@return true if the read succeeded.
```

<a id="sym-494604"></a>

## UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetSoftObjectInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 215 · prototype

```
UE_API bool UMetaHumanCharacterInstanceParameterBlueprintLibrary::SetSoftObjectInstanceParameter(const FMetaHumanCharacterInstanceParameter & InInstanceParam,const TSoftObjectPtr<UObject> & InValue)
```

[Разбор связанной реализации](symbols-0495.md#sym-494266)

Комментарий исходника

```
Set the soft-object value of a SoftObject-typed parameter.

The referenced asset's class (when loaded) must derive from
FMetaHumanCharacterInstanceParameter::ObjectClass. Pass an empty soft-pointer to clear.

@return true if the write succeeded.
```

<a id="sym-494605"></a>

## UMetaHumanPipelineSlotSelectionBlueprintLibrary::MakeSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 232 · prototype

```
UE_API FMetaHumanPipelineSlotSelection UMetaHumanPipelineSlotSelectionBlueprintLibrary::MakeSlotSelection(FName SlotName,const FMetaHumanPaletteItemKey & SelectedItem,FMetaHumanPaletteItemPath ParentItemPath=FMetaHumanPaletteItemPath ())
```

[Разбор связанной реализации](symbols-0495.md#sym-494268)

Комментарий исходника

```
Construct a slot selection for a virtual slot on the Collection itself.
```

<a id="sym-494606"></a>

## UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 235 · prototype

```
UE_API FMetaHumanPaletteItemPath UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedItemPath(const FMetaHumanPipelineSlotSelection & InSlotSelection)
```

[Разбор связанной реализации](symbols-0495.md#sym-494269)

<a id="sym-494607"></a>

## UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedSlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 238 · prototype

```
UE_API FName UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedSlotName(const FMetaHumanPipelineSlotSelection & InSlotSelection)
```

[Разбор связанной реализации](symbols-0495.md#sym-494270)

<a id="sym-494608"></a>

## UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 241 · prototype

```
UE_API FMetaHumanPaletteItemKey UMetaHumanPipelineSlotSelectionBlueprintLibrary::GetSelectedItemKey(const FMetaHumanPipelineSlotSelection & InSlotSelection)
```

[Разбор связанной реализации](symbols-0495.md#sym-494271)

<a id="sym-494609"></a>

## UMetaHumanCollectionBlueprintLibrary::GetPipelineSpecification

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 260 · prototype

```
UE_API UMetaHumanCharacterPipelineSpecification * UMetaHumanCollectionBlueprintLibrary::GetPipelineSpecification(UMetaHumanCharacterPalette * Palette)
```

[Разбор связанной реализации](symbols-0495.md#sym-494275)

Комментарий исходника

```
Returns the pipeline specification for the palette's pipeline. May be null if no pipeline
is set or the pipeline doesn't expose a specification.
```

<a id="sym-494610"></a>

## UMetaHumanCollectionBlueprintLibrary::GetSlotNames

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 269 · prototype

```
UE_API TArray<FName> UMetaHumanCollectionBlueprintLibrary::GetSlotNames(UMetaHumanCharacterPalette * Palette)
```

[Разбор связанной реализации](symbols-0495.md#sym-494276)

Комментарий исходника

```
Returns the virtual slot names defined by the palette's pipeline.

Slot selections on a MetaHuman Instance should target virtual slots; real (backing) slots
are an implementation detail of the pipeline.
```

<a id="sym-494611"></a>

## UMetaHumanCollectionBlueprintLibrary::GetAllItemKeys

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 273 · prototype

```
UE_API TArray<FMetaHumanPaletteItemKey> UMetaHumanCollectionBlueprintLibrary::GetAllItemKeys(UMetaHumanCharacterPalette * Palette)
```

[Разбор связанной реализации](symbols-0495.md#sym-494277)

Комментарий исходника

```
Returns the keys of every item in the palette.
```

<a id="sym-494612"></a>

## UMetaHumanCollectionBlueprintLibrary::GetItemKeysForSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 282 · prototype

```
UE_API TArray<FMetaHumanPaletteItemKey> UMetaHumanCollectionBlueprintLibrary::GetItemKeysForSlot(UMetaHumanCharacterPalette * Palette,FName SlotName)
```

[Разбор связанной реализации](symbols-0495.md#sym-494278)

Комментарий исходника

```
Returns the keys of items targeting the given virtual slot.

The slot name is resolved through the pipeline so callers can safely pass virtual slot
names (the same names returned by GetSlotNames).
```

<a id="sym-494613"></a>

## UMetaHumanCollectionBlueprintLibrary::GetItemKeysForPrincipalAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 291 · prototype

```
UE_API TArray<FMetaHumanPaletteItemKey> UMetaHumanCollectionBlueprintLibrary::GetItemKeysForPrincipalAsset(UMetaHumanCharacterPalette * Palette,UObject * PrincipalAsset)
```

[Разбор связанной реализации](symbols-0495.md#sym-494279)

Комментарий исходника

```
Returns the keys of items in the palette whose principal asset is the given asset.

Multiple results are possible if the palette contains multiple Variations of the same
asset.
```

<a id="sym-494614"></a>

## UMetaHumanCollectionBlueprintLibrary::GetItemKeysForWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 297 · prototype

```
UE_API TArray<FMetaHumanPaletteItemKey> UMetaHumanCollectionBlueprintLibrary::GetItemKeysForWardrobeItem(UMetaHumanCharacterPalette * Palette,UMetaHumanWardrobeItem * WardrobeItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494280)

Комментарий исходника

```
Returns the keys of items in the palette that reference the given external wardrobe item.
```

<a id="sym-494615"></a>

## UMetaHumanCollectionBlueprintLibrary::GetItemSlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 301 · prototype

```
UE_API FName UMetaHumanCollectionBlueprintLibrary::GetItemSlotName(UMetaHumanCharacterPalette * Palette,const FMetaHumanPaletteItemKey & ItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494281)

Комментарий исходника

```
Returns the slot name an item is authored against, or NAME_None if the key is not found.
```

<a id="sym-494616"></a>

## UMetaHumanCollectionBlueprintLibrary::GetItemDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 306 · prototype

```
UE_API FText UMetaHumanCollectionBlueprintLibrary::GetItemDisplayName(UMetaHumanCharacterPalette * Palette,const FMetaHumanPaletteItemKey & ItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494282)

Комментарий исходника

```
Returns the display name for an item, or empty text if the key is not found.
```

<a id="sym-494617"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::DuplicateMetaHumanInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 328 · prototype

```
UE_API UMetaHumanInstance * UMetaHumanCharacterInstanceBlueprintLibrary::DuplicateMetaHumanInstance(UMetaHumanInstance * Source,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0495.md#sym-494283)

Комментарий исходника

```
Creates a new transient UMetaHumanInstance that is an unassembled duplicate of the source

@param Source         The instance to duplicate. If null, returns null.
@param Outer          Optional outer for the new instance. If null, the transient package is used.
@return The new instance, or null if Source was null.
```

<a id="sym-494618"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::GetInstanceParametersForItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 334 · prototype

```
UE_API TArray<FMetaHumanCharacterInstanceParameter> UMetaHumanCharacterInstanceBlueprintLibrary::GetInstanceParametersForItem(UMetaHumanInstance * InInstance,const FMetaHumanPaletteItemPath & ItemPath)
```

[Разбор связанной реализации](symbols-0495.md#sym-494284)

Комментарий исходника

```
@brief Gets the list of all instance parameters for a given item.
```

<a id="sym-494619"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::GetInstanceParameterItemPaths

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 342 · prototype

```
UE_API TArray<FMetaHumanPaletteItemPath> UMetaHumanCharacterInstanceBlueprintLibrary::GetInstanceParameterItemPaths(UMetaHumanInstance * InInstance)
```

[Разбор связанной реализации](symbols-0495.md#sym-494285)

Комментарий исходника

```
Returns every item path on this instance that has any instance parameters defined.

The empty path represents the Collection itself.
```

<a id="sym-494620"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::TryGetInstanceParameter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 350 · prototype

```
UE_API bool UMetaHumanCharacterInstanceBlueprintLibrary::TryGetInstanceParameter(UMetaHumanInstance * InInstance,const FMetaHumanPaletteItemPath & ItemPath,FName ParameterName,FMetaHumanCharacterInstanceParameter & OutParameter)
```

[Разбор связанной реализации](symbols-0495.md#sym-494286)

Комментарий исходника

```
Look up a single parameter on the instance by item path and name.

@return true if found.
```

<a id="sym-494621"></a>

## UMetaHumanCharacterInstanceBlueprintLibrary::GetAllowedItemKeysForSlot

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionBlueprintLibrary.h, строка 360 · prototype

```
UE_API TArray<FMetaHumanPaletteItemKey> UMetaHumanCharacterInstanceBlueprintLibrary::GetAllowedItemKeysForSlot(UMetaHumanInstance * InInstance,FName SlotName)
```

[Разбор связанной реализации](symbols-0495.md#sym-494287)

Комментарий исходника

```
Returns the item keys targeting the given slot that are allowed by the Instance's Collection
Pipeline given the Instance's current slot selections.

Use this to ask "with what I've already picked, which items can I now select for SlotName?".
For example, after picking a body, this can return the heads compatible with that body.
```

<a id="sym-494622"></a>

## UMetaHumanCollectionEditorPipeline::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 49 · prototype

```
UMetaHumanCollectionEditorPipeline::DECLARE_DELEGATE_TwoParams(FOnBuildComplete,EMetaHumanBuildStatus,TSharedPtr<FMetaHumanCollectionBuiltData>)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBuildComplete,EMetaHumanBuildStatus,TSharedPtr<FMetaHumanCollectionBuiltData>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-494623"></a>

## UMetaHumanCollectionEditorPipeline::BuildCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 83 · prototype

```
void UMetaHumanCollectionEditorPipeline::BuildCollection(const FBuildCollectionParams & Params,const FOnBuildComplete & OnComplete) const
```

Явное объявление · строки 83–83

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494624"></a>

## UMetaHumanCollectionEditorPipeline::ValidateCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 95 · prototype

```
UE_API bool UMetaHumanCollectionEditorPipeline::ValidateCollection(TNotNull<UMetaHumanCollection * > Collection)
```

[Разбор связанной реализации](symbols-0495.md#sym-494295)

Комментарий исходника

```
Returns true if the Collection is in a valid state to be built.

Implementations may modify this pipeline instance or the Collection to automatically fix
configuration errors. They may also show interactive UI when FApp::IsUnattended() returns 
false.

If this function returns false, the build will be aborted.
```

<a id="sym-494625"></a>

## UMetaHumanCollectionEditorPipeline::BuildCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 98 · prototype

```
UE_API void UMetaHumanCollectionEditorPipeline::BuildCollection(TNotNull<const UMetaHumanCollection * > Collection,TNotNull<UObject * > OuterForGeneratedAssets,const TArray<FMetaHumanPinnedSlotSelection> & SortedPinnedSlotSelections,const TArray<FMetaHumanPaletteItemPath> & SortedItemsToExclude,const FInstancedStruct & BuildInput,EMetaHumanCharacterPaletteBuildQuality Quality,ITargetPlatform * TargetPlatform,const FOnBuildComplete & OnComplete) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494290)

<a id="sym-494626"></a>

## UMetaHumanCollectionEditorPipeline::CanBuild

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 112 · prototype

```
bool UMetaHumanCollectionEditorPipeline::CanBuild() const
```

Явное объявление · строки 112–112

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494627"></a>

## UMetaHumanCollectionEditorPipeline::ShouldCookInstanceAsAssembled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 119 · prototype

```
UE_API bool UMetaHumanCollectionEditorPipeline::ShouldCookInstanceAsAssembled(TNotNull<const UMetaHumanInstance * > Instance) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494300)

Комментарий исходника

```
Returns true if the given MetaHuman Instance should have its assembly output baked into
the cooked package by default.
```

<a id="sym-494628"></a>

## UMetaHumanCollectionEditorPipeline::UnpackCollectionAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 131 · prototype

```
UE_API void UMetaHumanCollectionEditorPipeline::UnpackCollectionAssets(TNotNull<const UMetaHumanCollection * > Collection,FMetaHumanCollectionBuiltData & CollectionBuiltData,const FOnUnpackComplete & OnComplete) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494291)

Комментарий исходника

```
IMPORTANT: Don't call this directly. Call UnpackAssets on the Collection.

Moves any internal assets from the Collection's built data, such as meshes and textures, out 
to their own packages, so that they are visible in the Content Browser.

These assets will still be referenced from the Collection's built data.

Requires the Collection to be built first.
```

<a id="sym-494629"></a>

## UMetaHumanCollectionEditorPipeline::TryCreateItemForImport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 154 · prototype

```
UE_API bool UMetaHumanCollectionEditorPipeline::TryCreateItemForImport(TNotNull<UMetaHumanCollection * > Collection,FName SlotName,TNotNull<const UMetaHumanWardrobeItem * > SourceWardrobeItem,FMetaHumanCharacterPaletteItem & OutItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494294)

Комментарий исходника

```
Creates a FMetaHumanCharacterPaletteItem for a Wardrobe Item whose pipeline is not 
directly compatible with the target slot.

The implementation should:
 - Create a new internal UMetaHumanWardrobeItem as a subobject of the Collection
 - Set up the appropriate compatible item pipeline on it
 - Populate the new pipeline, e.g. copy relevant settings from the source Wardrobe Item

The Variation field does not need to be set; the Collection will ensure uniqueness.

@param Collection          The Collection being imported into (use as outer for the
                           new internal WI)
@param SlotName            The target slot
@param SourceWardrobeItem  The WI of the item being imported
@param OutItem             The item to be added to the Collection
@return true if the item was created successfully
```

<a id="sym-494630"></a>

## UMetaHumanCollectionEditorPipeline::TryUnpackInstanceAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 165 · prototype

```
bool UMetaHumanCollectionEditorPipeline::TryUnpackInstanceAssets(TNotNull<UMetaHumanInstance * > Instance,FInstancedStruct & AssemblyOutput,TArray<FMetaHumanGeneratedAssetMetadata> & AssemblyAssetMetadata,const FString & TargetFolder) const
```

Явное объявление · строки 165–165

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494631"></a>

## UMetaHumanCollectionEditorPipeline::GetRuntimePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 173 · prototype

```
UE_API TNotNull<const UMetaHumanCollectionPipeline * > UMetaHumanCollectionEditorPipeline::GetRuntimePipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494298)

Комментарий исходника

```
Returns the runtime pipeline instance corresponding to this editor pipeline instance.
```

<a id="sym-494632"></a>

## UMetaHumanCollectionEditorPipeline::GetRuntimeCharacterPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 176 · prototype

```
UE_API TNotNull<const UMetaHumanCharacterPipeline * > UMetaHumanCollectionEditorPipeline::GetRuntimeCharacterPipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494299)

Комментарий исходника

```
Calls GetRuntimePipeline. No need for subclasses to implement this.
```

<a id="sym-494633"></a>

## UMetaHumanCollectionEditorPipeline::GetEditorActorClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 188 · prototype

```
TSubclassOf<AActor> UMetaHumanCollectionEditorPipeline::GetEditorActorClass() const
```

Явное объявление · строки 188–188

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494634"></a>

## UMetaHumanCollectionEditorPipeline::BeginCharacterEditorAssemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 206 · prototype

```
UE_API bool UMetaHumanCollectionEditorPipeline::BeginCharacterEditorAssemble(TNotNull<UMetaHumanCollection * > InCollection,const FString & InCharacterName)
```

[Разбор связанной реализации](symbols-0495.md#sym-494296)

Комментарий исходника

```
These functions are called before and after the Character editor assembly process.

The passed-in Collection is a copy of the Character's internal Collection, and this pipeline
instance is also a copy, so these functions may modify the Collection and pipeline without 
affecting the associated Character.
```

<a id="sym-494635"></a>

## UMetaHumanCollectionEditorPipeline::EndCharacterEditorAssemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 207 · prototype

```
UE_API void UMetaHumanCollectionEditorPipeline::EndCharacterEditorAssemble(TNotNull<UMetaHumanCollection * > InCollection)
```

[Разбор связанной реализации](symbols-0495.md#sym-494297)

<a id="sym-494636"></a>

## UMetaHumanCollectionEditorPipeline::WriteActorBlueprint

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 216 · prototype

```
UE_API UBlueprint * UMetaHumanCollectionEditorPipeline::WriteActorBlueprint(const FString & InBlueprintPath) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494301)

Комментарий исходника

```
Generates a blueprint actor asset on the given path and quality level.

Resulting blueprint should be an asset based on or a duplicate of the GetActorClass(), but this is
implementation dependent.
```

<a id="sym-494637"></a>

## UMetaHumanCollectionEditorPipeline::WriteActorBlueprint

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 224 · prototype

```
UE_API UBlueprint * UMetaHumanCollectionEditorPipeline::WriteActorBlueprint(const FWriteBlueprintSettings & InWriteBlueprintSettings) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494302)

<a id="sym-494638"></a>

## UMetaHumanCollectionEditorPipeline::UpdateActorBlueprint

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionEditorPipeline.h, строка 232 · prototype

```
UE_API bool UMetaHumanCollectionEditorPipeline::UpdateActorBlueprint(const UMetaHumanInstance * InCharacterInstance,UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494303)

Комментарий исходника

```
Updates the given blueprint asset with the given instance.

In the implementation, user can add components to the blueprint or reconfigure
it depending on the parameters (e.g. legacy, export quality etc.).
```

<a id="sym-494639"></a>

## UMetaHumanCollectionPipeline::GetEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 26 · prototype

```
const UMetaHumanCollectionEditorPipeline * UMetaHumanCollectionPipeline::GetEditorPipeline() const
```

Явное объявление · строки 26–26

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494640"></a>

## UMetaHumanCollectionPipeline::GetMutableEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 30 · prototype

```
UMetaHumanCollectionEditorPipeline * UMetaHumanCollectionPipeline::GetMutableEditorPipeline()
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494641"></a>

## UMetaHumanCollectionPipeline::AssembleCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 54 · prototype

```
void UMetaHumanCollectionPipeline::AssembleCollection(const FAssembleCollectionParams & Params,const FOnAssemblyComplete & OnComplete) const
```

Явное объявление · строки 54–54

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494642"></a>

## UMetaHumanCollectionPipeline::AssembleCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 58 · prototype

```
UE_API void UMetaHumanCollectionPipeline::AssembleCollection(TNotNull<const UMetaHumanCollection * > Collection,EMetaHumanCharacterPaletteBuildQuality Quality,const TArray<FMetaHumanPipelineSlotSelectionData> & SlotSelections,const FInstancedStruct & AssemblyInput,TNotNull<UObject * > OuterForGeneratedObjects,const FOnAssemblyComplete & OnComplete) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494304)

<a id="sym-494643"></a>

## UMetaHumanCollectionPipeline::SetPostAssemblyParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 80 · prototype

```
UE_API void UMetaHumanCollectionPipeline::SetPostAssemblyParameters(TNotNull<const UMetaHumanCollection * > Collection,const FMetaHumanPostAssemblyParameterOutputCollectionView & AllPostAssemblyParameters,const FMetaHumanPaletteItemPath & TargetItemPath,const FInstancedPropertyBag & ModifiedPostAssemblyParameters,FInstancedStruct & InOutCollectionAssemblyOutput) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494305)

Комментарий исходника

```
Set Post-Assembly Parameters on the given item path. The empty item path signifies the 
Collection's own parameters.

AllPostAssemblyParameters contains the complete set of Post-Assembly Parameters that were 
produced during assembly and their parameter context. 

ModifiedPostAssemblyParameters contains any PAPs that have been modified since the last call
to SetPostAssemblyParameters or the last assembly, whichever was more recent.

Note that PAPs can only be modified on one item at a time and this function must be called
after each change. This shouldn't be too restrictive for most use cases and helps to 
simplify Collection Pipeline implementations.
```

<a id="sym-494644"></a>

## UMetaHumanCollectionPipeline::GetActorClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 94 · prototype

```
TSubclassOf<AActor> UMetaHumanCollectionPipeline::GetActorClass() const
```

Явное объявление · строки 94–94

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494645"></a>

## UMetaHumanCollectionPipeline::AreSlotSelectionsAllowed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 124 · prototype

```
UE_API bool UMetaHumanCollectionPipeline::AreSlotSelectionsAllowed(TNotNull<const UMetaHumanCollection * > Collection,TArrayView<const FMetaHumanPipelineSlotSelection> SlotSelections,FText & OutDisallowedReason) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494309)

Комментарий исходника

```
Returns true if the given slot selections are a permitted combination.

Note that the Collection must have been built before calling this.

This allows the pipeline to restrict Instances to selecting items that are compatible with
each other using any arbitary logic.

If AreSlotSelectionsAllowed returns false, the text assigned to OutDisallowedReason may be 
shown to the user to explain why this combination is not allowed.

If SlotSelections is empty, AreSlotSelectionsAllowed must return true.

If there's no entry for a certain slot in the SlotSelections array, the pipeline must 
implicitly make a valid selection for that slot. In other words, a pipeline can't return 
false from AreSlotSelectionsAllowed for the reason that there's no explicit selection for a
certain slot.

If SlotSelections specifies the empty item key for a slot, this means that no item is 
selected. It's valid for a pipeline to *disallow* selecting no item for a slot, meaning that
at least one item must be selected for the slot, but in that case, if there's no 
SlotSelections entry for the slot it must implicitly select a valid item.

The order of elements in SlotSelections must not affect the return value of this function.
It may affect OutDisallowedReason, for example if there are multiple reasons why the 
selection is not allowed.
```

<a id="sym-494646"></a>

## UMetaHumanCollectionPipeline::GetFallbackItemPipelineForAssetType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 136 · prototype

```
UE_API const UMetaHumanItemPipeline * UMetaHumanCollectionPipeline::GetFallbackItemPipelineForAssetType(const TSoftClassPtr<UObject> & InAssetClass) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494310)

Комментарий исходника

```
Returns an item pipeline instance for given asset class.

This utility can be used to provide common item pipeline class for all
principal assets of the given class, effectively removing the necessity
for defining a pipeline for each wardrobe item asset.
```

<a id="sym-494647"></a>

## UMetaHumanCollectionPipeline::GetItemAssemblyOutputReference

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 145 · prototype

```
UE_API FStructView UMetaHumanCollectionPipeline::GetItemAssemblyOutputReference(TNotNull<const UMetaHumanCollection * > Collection,const FMetaHumanPostAssemblyParameterOutputCollectionView & AllPostAssemblyParameters,const FMetaHumanPaletteItemPath & TargetItemPath,const FInstancedPropertyBag & ModifiedPostAssemblyParameters,FInstancedStruct & InCollectionAssemblyOutput) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494306)

Комментарий исходника

```
Will be called when setting Post-Assembly Parameters if 
EMetaHumanAssemblyOutputMappingMethod::CustomReference is specified for the target slot.

See comments on EMetaHumanAssemblyOutputMappingMethod.
```

<a id="sym-494648"></a>

## UMetaHumanCollectionPipeline::GetItemAssemblyOutputValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 158 · prototype

```
UE_API FInstancedStruct UMetaHumanCollectionPipeline::GetItemAssemblyOutputValue(TNotNull<const UMetaHumanCollection * > Collection,const FMetaHumanPostAssemblyParameterOutputCollectionView & AllPostAssemblyParameters,const FMetaHumanPaletteItemPath & TargetItemPath,const FInstancedPropertyBag & ModifiedPostAssemblyParameters,const FInstancedStruct & InCollectionAssemblyOutput) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494307)

Комментарий исходника

```
Will be called when setting Post-Assembly Parameters if 
EMetaHumanAssemblyOutputMappingMethod::CustomValue is specified for the target slot.

See comments on EMetaHumanAssemblyOutputMappingMethod.
```

<a id="sym-494649"></a>

## UMetaHumanCollectionPipeline::SetItemAssemblyOutputValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanCollectionPipeline.h, строка 165 · prototype

```
UE_API void UMetaHumanCollectionPipeline::SetItemAssemblyOutputValue(TNotNull<const UMetaHumanCollection * > Collection,const FMetaHumanPostAssemblyParameterOutputCollectionView & AllPostAssemblyParameters,const FMetaHumanPaletteItemPath & TargetItemPath,const FInstancedPropertyBag & ModifiedPostAssemblyParameters,FInstancedStruct && ItemAssemblyOutput,FInstancedStruct & InOutCollectionAssemblyOutput) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494308)

<a id="sym-494650"></a>

## FMetaHumanGeneratedAssetMetadata::FMetaHumanGeneratedAssetMetadata

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanGeneratedAssetMetadata.h, строка 20 · prototype

```
FMetaHumanGeneratedAssetMetadata::FMetaHumanGeneratedAssetMetadata()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494651"></a>

## FMetaHumanGeneratedAssetMetadata::~FMetaHumanGeneratedAssetMetadata

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanGeneratedAssetMetadata.h, строка 21 · prototype

```
FMetaHumanGeneratedAssetMetadata::~FMetaHumanGeneratedAssetMetadata()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494652"></a>

## FMetaHumanGeneratedAssetMetadata::FMetaHumanGeneratedAssetMetadata

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanGeneratedAssetMetadata.h, строка 23 · prototype

```
FMetaHumanGeneratedAssetMetadata::FMetaHumanGeneratedAssetMetadata(const FMetaHumanGeneratedAssetMetadata &)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494653"></a>

## FMetaHumanGeneratedAssetMetadata::FMetaHumanGeneratedAssetMetadata

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanGeneratedAssetMetadata.h, строка 24 · prototype

```
FMetaHumanGeneratedAssetMetadata::FMetaHumanGeneratedAssetMetadata(FMetaHumanGeneratedAssetMetadata &&)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494654"></a>

## FMetaHumanGeneratedAssetMetadata::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanGeneratedAssetMetadata.h, строка 25 · prototype

```
FMetaHumanGeneratedAssetMetadata & FMetaHumanGeneratedAssetMetadata::operator =(const FMetaHumanGeneratedAssetMetadata &)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494655"></a>

## FMetaHumanGeneratedAssetMetadata::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanGeneratedAssetMetadata.h, строка 26 · prototype

```
FMetaHumanGeneratedAssetMetadata & FMetaHumanGeneratedAssetMetadata::operator =(FMetaHumanGeneratedAssetMetadata &&)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494656"></a>

## FMetaHumanGeneratedAssetMetadata::FMetaHumanGeneratedAssetMetadata

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanGeneratedAssetMetadata.h, строка 28 · prototype

```
UE_API FMetaHumanGeneratedAssetMetadata::FMetaHumanGeneratedAssetMetadata(TObjectPtr<UObject> InObject,const FString & InPreferredSubfolderPath,const FString & InPreferredName,bool bInSubfolderIsAbsolute=false)
```

[Разбор связанной реализации](symbols-0495.md#sym-494311)

<a id="sym-494657"></a>

## FMetaHumanProcessedAssemblyOutput::FMetaHumanProcessedAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 68 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMetaHumanProcessedAssemblyOutput::FMetaHumanProcessedAssemblyOutput()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494658"></a>

## FMetaHumanProcessedAssemblyOutput::~FMetaHumanProcessedAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 69 · prototype

```
FMetaHumanProcessedAssemblyOutput::~FMetaHumanProcessedAssemblyOutput()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494659"></a>

## FMetaHumanProcessedAssemblyOutput::FMetaHumanProcessedAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 70 · prototype

```
FMetaHumanProcessedAssemblyOutput::FMetaHumanProcessedAssemblyOutput(const FMetaHumanProcessedAssemblyOutput &)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494660"></a>

## FMetaHumanProcessedAssemblyOutput::FMetaHumanProcessedAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 71 · prototype

```
FMetaHumanProcessedAssemblyOutput::FMetaHumanProcessedAssemblyOutput(FMetaHumanProcessedAssemblyOutput &&)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494661"></a>

## FMetaHumanProcessedAssemblyOutput::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 72 · prototype

```
FMetaHumanProcessedAssemblyOutput & FMetaHumanProcessedAssemblyOutput::operator =(const FMetaHumanProcessedAssemblyOutput &)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494662"></a>

## FMetaHumanProcessedAssemblyOutput::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 73 · prototype

```
FMetaHumanProcessedAssemblyOutput & FMetaHumanProcessedAssemblyOutput::operator =(FMetaHumanProcessedAssemblyOutput &&)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494663"></a>

## FMetaHumanProcessedAssemblyOutput::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 77 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FMetaHumanProcessedAssemblyOutput::IsValid() const
```

Возвращает результат AssemblyOutput.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает AssemblyOutput.IsValid()
```

<a id="sym-494664"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 122 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FMetaHumanCharacterAssembled,EMetaHumanCharacterAssemblyResult,Result)
```

Явное объявление · строки 122–122

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanCharacterAssembled,EMetaHumanCharacterAssemblyResult,Result). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-494665"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 123 · prototype

```
DECLARE_DELEGATE_OneParam(FMetaHumanCharacterAssembledNative,EMetaHumanCharacterAssemblyResult)
```

Явное объявление · строки 123–123

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanCharacterAssembledNative,EMetaHumanCharacterAssemblyResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-494666"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 125 · prototype

```
DECLARE_MULTICAST_DELEGATE(FMetaHumanInstanceUpdatedNative)
```

Явное объявление · строки 125–125

```
Объявляет многоадресный делегат. Аргументы объявления — (FMetaHumanInstanceUpdatedNative). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-494667"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 144 · prototype

```
void UMetaHumanInstance::Assemble(const FMetaHumanCharacterAssembled & OnAssembled)
```

[Разбор связанной реализации](symbols-0495.md#sym-494315)

Комментарий исходника

```
Runs the associated Character Pipeline's assembly function to populate the AssemblyOutput. 

Fails gracefully if no MetaHuman Collection is set.
```

<a id="sym-494668"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 145 · prototype

```
void UMetaHumanInstance::Assemble(const FMetaHumanCharacterAssembledNative & OnAssembledNative=FMetaHumanCharacterAssembledNative ())
```

[Разбор связанной реализации](symbols-0495.md#sym-494316)

<a id="sym-494669"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 146 · prototype

```
void UMetaHumanInstance::Assemble(const FMetaHumanCharacterAssembled & OnAssembled,const FMetaHumanCharacterAssembledNative & OnAssembledNative)
```

[Разбор связанной реализации](symbols-0495.md#sym-494312)

<a id="sym-494670"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 149 · prototype

```
void UMetaHumanInstance::Assemble(EMetaHumanCharacterPaletteBuildQuality Quality,const FMetaHumanCharacterAssembled & OnAssembled)
```

[Разбор связанной реализации](symbols-0495.md#sym-494317)

<a id="sym-494671"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 151 · prototype

```
void UMetaHumanInstance::Assemble(EMetaHumanCharacterPaletteBuildQuality Quality,const FMetaHumanCharacterAssembledNative & OnAssembledNative=FMetaHumanCharacterAssembledNative ())
```

[Разбор связанной реализации](symbols-0495.md#sym-494318)

<a id="sym-494672"></a>

## UMetaHumanInstance::Assemble

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 153 · prototype

```
void UMetaHumanInstance::Assemble(EMetaHumanCharacterPaletteBuildQuality Quality,const FMetaHumanCharacterAssembled & OnAssembled,const FMetaHumanCharacterAssembledNative & OnAssembledNative)
```

[Разбор связанной реализации](symbols-0495.md#sym-494319)

<a id="sym-494673"></a>

## UMetaHumanInstance::GetAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 157 · prototype

```
const FInstancedStruct & UMetaHumanInstance::GetAssemblyOutput()
```

[Разбор связанной реализации](symbols-0495.md#sym-494320)

Комментарий исходника

```
Assemble if necessary and return the assembly output
```

<a id="sym-494674"></a>

## UMetaHumanInstance::GetAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 160 · prototype

```
const FInstancedStruct & UMetaHumanInstance::GetAssemblyOutput() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494322)

<a id="sym-494675"></a>

## UMetaHumanInstance::GetExistingAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 171 · prototype

```
const FInstancedStruct & UMetaHumanInstance::GetExistingAssemblyOutput() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494323)

Комментарий исходника

```
GetAssemblyOutput should be used instead of this function in most cases.

Returns the existing assembly output, if any.

This is useful if you're in a const-only context and are triggering assembly via a different
path, or deliberately want to avoid triggering assembly if it hasn't been done yet.
```

<a id="sym-494676"></a>

## UMetaHumanInstance::IsAssembled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 175 · prototype

```
bool UMetaHumanInstance::IsAssembled() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494324)

Комментарий исходника

```
Returns true if the Instance is assembled and up to date
```

<a id="sym-494677"></a>

## UMetaHumanInstance::ClearAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 183 · prototype

```
void UMetaHumanInstance::ClearAssemblyOutput()
```

[Разбор связанной реализации](symbols-0495.md#sym-494325)

Комментарий исходника

```
Clear the result of the last assembly.

GetAssemblyOutput will return an empty struct after calling this.
```

<a id="sym-494678"></a>

## UMetaHumanInstance::SetMetaHumanCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 191 · prototype

```
void UMetaHumanInstance::SetMetaHumanCollection(UMetaHumanCollection * InCollection)
```

[Разбор связанной реализации](symbols-0495.md#sym-494326)

Комментарий исходника

```
Set the MetaHuman Collection that this instance will assemble from.

Call with nullptr to clear the existing Collection.
```

<a id="sym-494679"></a>

## UMetaHumanInstance::GetMetaHumanCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 199 · prototype

```
UMetaHumanCollection * UMetaHumanInstance::GetMetaHumanCollection() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494327)

Комментарий исходника

```
Return the MetaHuman Collection that this instance will assemble from.

Returns nullptr if no collection has been set.
```

<a id="sym-494680"></a>

## UMetaHumanInstance::CopyContentsFrom

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 212 · prototype

```
void UMetaHumanInstance::CopyContentsFrom(TNotNull<const UMetaHumanInstance * > Other)
```

[Разбор связанной реализации](symbols-0495.md#sym-494328)

Комментарий исходника

```
Copies the contents of the Other Instance into this Instance, discarding this Instance's
existing contents and leaving it in an unassembled state.

Used for copying edits from a temporary Instance back to the persistent Instance.

Contents in this case refers to the Instance's slot selections and Instance parameters.

This instance will be set to point to the Other Instance's Collection. If this is not 
desired you can call SetMetaHumanCollection afterwards to change it.
```

<a id="sym-494681"></a>

## UMetaHumanInstance::SetSingleSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 220 · prototype

```
void UMetaHumanInstance::SetSingleSlotSelection(FName SlotName,const FMetaHumanPaletteItemKey & ItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494329)

Комментарий исходника

```
Remove any existing selections for this slot and select only the given item.

If ItemKey is NAME_None, no item will be selected for this slot.
```

<a id="sym-494682"></a>

## UMetaHumanInstance::SetSingleSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 221 · prototype

```
void UMetaHumanInstance::SetSingleSlotSelection(const FMetaHumanPaletteItemPath & ParentItemPath,FName SlotName,const FMetaHumanPaletteItemKey & ItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494330)

<a id="sym-494683"></a>

## UMetaHumanInstance::TryAddSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 225 · prototype

```
bool UMetaHumanInstance::TryAddSlotSelection(const FMetaHumanPipelineSlotSelection & Selection)
```

[Разбор связанной реализации](symbols-0495.md#sym-494332)

Комментарий исходника

```
Adds the provided slot selection if valid, e.g. won't allow duplicate selections or multiple selections for slots that don't allow it
```

<a id="sym-494684"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 233 · prototype

```
bool UMetaHumanInstance::TryGetAnySlotSelection(FName SlotName,FMetaHumanPaletteItemKey & OutItemKey) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494333)

Комментарий исходника

```
Get a single item selection for this slot, if there is at least one.

If there are multiple selections for this slot, this function returns an arbitrary selection
and repeated calls may return a different selection.
```

<a id="sym-494685"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 234 · prototype

```
bool UMetaHumanInstance::TryGetAnySlotSelection(const FMetaHumanPaletteItemPath & ParentItemPath,FName SlotName,FMetaHumanPaletteItemKey & OutItemKey) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494334)

Комментарий исходника

```
Get a single item selection for this slot, if there is at least one.

If there are multiple selections for this slot, this function returns an arbitrary selection
and repeated calls may return a different selection.
```

<a id="sym-494686"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 236 · prototype

```
bool UMetaHumanInstance::TryGetAnySlotSelection(TConstArrayView<FMetaHumanPipelineSlotSelectionData> SlotSelections,FName SlotName,FMetaHumanPaletteItemKey & OutItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494335)

<a id="sym-494687"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 241 · prototype

```
bool UMetaHumanInstance::TryGetAnySlotSelection(TConstArrayView<FMetaHumanPipelineSlotSelectionData> SlotSelections,const FMetaHumanPaletteItemPath & ParentItemPath,FName SlotName,FMetaHumanPaletteItemKey & OutItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494336)

<a id="sym-494688"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 247 · prototype

```
bool UMetaHumanInstance::TryGetAnySlotSelection(TConstArrayView<FMetaHumanPipelineSlotSelection> SlotSelections,FName SlotName,FMetaHumanPaletteItemKey & OutItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494338)

<a id="sym-494689"></a>

## UMetaHumanInstance::TryGetAnySlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 252 · prototype

```
bool UMetaHumanInstance::TryGetAnySlotSelection(TConstArrayView<FMetaHumanPipelineSlotSelection> SlotSelections,const FMetaHumanPaletteItemPath & ParentItemPath,FName SlotName,FMetaHumanPaletteItemKey & OutItemKey)
```

[Разбор связанной реализации](symbols-0495.md#sym-494339)

<a id="sym-494690"></a>

## UMetaHumanInstance::ContainsSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 258 · prototype

```
bool UMetaHumanInstance::ContainsSlotSelection(const FMetaHumanPipelineSlotSelection & Selection) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494341)

<a id="sym-494691"></a>

## UMetaHumanInstance::TryRemoveSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 260 · prototype

```
bool UMetaHumanInstance::TryRemoveSlotSelection(const FMetaHumanPipelineSlotSelection & Selection)
```

[Разбор связанной реализации](symbols-0495.md#sym-494343)

Комментарий исходника

```
Returns true if the selection existed and was removed, false if it didn't exist
```

<a id="sym-494692"></a>

## UMetaHumanInstance::GetSlotSelectionData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 263 · prototype

```
const TArray<FMetaHumanPipelineSlotSelectionData> & UMetaHumanInstance::GetSlotSelectionData() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494345)

<a id="sym-494693"></a>

## UMetaHumanInstance::ToPinnedSlotSelections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 269 · prototype

```
TArray<FMetaHumanPinnedSlotSelection> UMetaHumanInstance::ToPinnedSlotSelections(EMetaHumanUnusedSlotBehavior UnusedSlotBehavior) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494346)

Комментарий исходника

```
Formats the slot selections and overridden instance parameters stored in this instance to be
passed into a Collection build as pinned selections.
```

<a id="sym-494694"></a>

## UMetaHumanInstance::GetAssemblyInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 275 · prototype

```
TMap<FMetaHumanPaletteItemPath,FInstancedPropertyBag> UMetaHumanInstance::GetAssemblyInstanceParameters() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494347)

Комментарий исходника

```
The term Instance Parameters now refers to both Assembly and Post-Assembly Parameters.

In other words, Assembly and Post-Assembly Parameters are types of Instance Parameter.
```

<a id="sym-494695"></a>

## UMetaHumanInstance::GetAssemblyParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 286 · prototype

```
TMap<FMetaHumanPaletteItemPath,FInstancedPropertyBag> UMetaHumanInstance::GetAssemblyParameters() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494348)

Комментарий исходника

```
Returns the Assembly Parameters produced by the last build and their original values.

Assembly Parameters are values that can be set at assembly time.

Although they come from the build output, this function is provided here for convenience.

The parameters for the empty item path are the Collection's own parameters.
```

<a id="sym-494696"></a>

## UMetaHumanInstance::GetPostAssemblyParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 299 · prototype

```
TMap<FMetaHumanPaletteItemPath,FInstancedPropertyBag> UMetaHumanInstance::GetPostAssemblyParameters() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494349)

Комментарий исходника

```
Returns the Post-Assembly Parameters produced by the last assembly and their original values.

Post-Assembly Parameters are values that can be set after assembly, such as material 
parameters. 

They are strictly a subset of Assembly Parameters. In other words, every Post-Assembly 
Parameter is also an Assembly Parameter but not vice versa.

The parameters for the empty item path are the Collection's own parameters.
```

<a id="sym-494697"></a>

## UMetaHumanInstance::GetOverriddenInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 309 · prototype

```
TMap<FMetaHumanPaletteItemPath,FInstancedPropertyBag> UMetaHumanInstance::GetOverriddenInstanceParameters() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494350)

Комментарий исходника

```
Returns the Instance Parameters stored in this instance as overrides.

These overrides will be applied to any assembly created through this instance.

They may include overrides for items and parameters that don't exist on the current assembly.
These persist indefinitely until explicitly cleared.
```

<a id="sym-494698"></a>

## UMetaHumanInstance::GetCurrentInstanceParametersForItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 318 · prototype

```
FInstancedPropertyBag UMetaHumanInstance::GetCurrentInstanceParametersForItem(const FMetaHumanPaletteItemPath & ItemPath) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494351)

Комментарий исходника

```
Returns the Instance Parameters produced by the last assembly and their effective values.

If a parameter has an override value (from GetOverriddenInstanceParameters), it will be set 
to this override value. Otherwise, it will be set to the original value from the assembly
(from GetAssemblyInstanceParameters).
```

<a id="sym-494699"></a>

## UMetaHumanInstance::OverrideInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 330 · prototype

```
EMetaHumanInstanceParameterOverrideResult UMetaHumanInstance::OverrideInstanceParameters(const FMetaHumanPaletteItemPath & ItemPath,const FInstancedPropertyBag & NewInstanceParameterValues)
```

[Разбор связанной реализации](symbols-0495.md#sym-494352)

Комментарий исходника

```
Set the overridden Instance Parameter values for a given item, or the Collection itself if
an empty item path is specified.

Overridden values set via this function will persist indefinitely until explicitly cleared.

These parameter values will be applied immediately if there's a valid assembly. If Assemble 
is called after this and a new assembly is created, they will automatically be applied to 
that assembly and any future assemblies.
```

<a id="sym-494700"></a>

## UMetaHumanInstance::ClearAllOverriddenInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 333 · prototype

```
void UMetaHumanInstance::ClearAllOverriddenInstanceParameters()
```

[Разбор связанной реализации](symbols-0495.md#sym-494354)

Комментарий исходника

```
Functions to clear overridden Instance Parameters
```

<a id="sym-494701"></a>

## UMetaHumanInstance::ClearOverriddenInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 334 · prototype

```
void UMetaHumanInstance::ClearOverriddenInstanceParameters(const FMetaHumanPaletteItemPath & ItemPath)
```

[Разбор связанной реализации](symbols-0495.md#sym-494355)

<a id="sym-494702"></a>

## UMetaHumanInstance::TryUnpack

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 344 · prototype

```
bool UMetaHumanInstance::TryUnpack(const FString & TargetFolder)
```

[Разбор связанной реализации](symbols-0495.md#sym-494356)

Комментарий исходника

```
Unpacks only the assets contained in this Instance.

Does not unpack assets from the Collection that this Instance depends on.

This function is intended for internal use and may change or be removed in future.
```

<a id="sym-494703"></a>

## UMetaHumanInstance::NotifyAssemblyOutputInvalidated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 361 · prototype

```
void UMetaHumanInstance::NotifyAssemblyOutputInvalidated()
```

[Разбор связанной реализации](symbols-0495.md#sym-494357)

Комментарий исходника

```
Notify users of this Instance that they should call GetAssemblyOutput again and update 
themselves.

This is an editor-only mechanism to handle cases such as notifying actors placed in the 
world that a MetaHuman Instance they reference has been modified.

Editor code that modifies an Instance should call this when its edits are done. This is
deliberately not automatically triggered on every edit, because edits are often grouped
together and we don't want to repeatedly notify objects while the Instance is still in 
the process of being modified.

Project code that generates transient Instances and modifies them at runtime should have
its own system for notifying any objects that need to know.
```

<a id="sym-494704"></a>

## UMetaHumanInstance::PreSave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 363 · prototype

```
void UMetaHumanInstance::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0495.md#sym-494358)

<a id="sym-494705"></a>

## UMetaHumanInstance::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 364 · prototype

```
void UMetaHumanInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0495.md#sym-494359)

<a id="sym-494706"></a>

## UMetaHumanInstance::PostLoad

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 368 · prototype

```
void UMetaHumanInstance::PostLoad()
```

[Разбор связанной реализации](symbols-0495.md#sym-494366)

Комментарий исходника

```
UObject interface
```

<a id="sym-494707"></a>

## UMetaHumanInstance::RemoveStaleOverriddenInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 376 · prototype

```
void UMetaHumanInstance::RemoveStaleOverriddenInstanceParameters()
```

[Разбор связанной реализации](symbols-0495.md#sym-494360)

Комментарий исходника

```
Removes entries from OverriddenInstanceParameters whose keys don't resolve to items in the Collection
```

<a id="sym-494708"></a>

## UMetaHumanInstance::ResolveShouldCookAsAssembled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 385 · prototype

```
EMetaHumanInstanceCookBehavior UMetaHumanInstance::ResolveShouldCookAsAssembled() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494361)

Комментарий исходника

```
Resolves ShouldCookAsAssembled to a concrete Yes/No, consulting the Collection's editor
pipeline if the value is PipelineDefault.

Returns the unresolved value (which may still be PipelineDefault) if the editor pipeline
isn't reachable.
```

<a id="sym-494709"></a>

## UMetaHumanInstance::RefreshWillCookAsAssembled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 388 · prototype

```
void UMetaHumanInstance::RefreshWillCookAsAssembled()
```

[Разбор связанной реализации](symbols-0495.md#sym-494362)

Комментарий исходника

```
Updates WillCookAsAssembled based on the current ShouldCookAsAssembled value.
```

<a id="sym-494710"></a>

## UMetaHumanInstance::MarkAssemblyOutputSubobjectsAsTransient

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 396 · prototype

```
void UMetaHumanInstance::MarkAssemblyOutputSubobjectsAsTransient()
```

[Разбор связанной реализации](symbols-0495.md#sym-494363)

Комментарий исходника

```
Walks references from the editor assembly output and marks all reached subobjects of this
Instance as RF_Transient, so they don't get saved into the package.

Called on a successful Assemble in the editor (skipped during cook commandlet).
```

<a id="sym-494711"></a>

## UMetaHumanInstance::MoveAssemblyOutputSubobjectsToTransientPackage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 406 · prototype

```
void UMetaHumanInstance::MoveAssemblyOutputSubobjectsToTransientPackage()
```

[Разбор связанной реализации](symbols-0495.md#sym-494364)

Комментарий исходника

```
Walks references from the editor assembly output, marks reached subobjects of this Instance
as RF_Transient and renames them into the transient package with auto-generated names. Used
to fully detach the previous assembly's subobjects so a new assembly is free to reuse their
names.

Called from ClearAssemblyOutput in the editor (skipped during cook commandlet).
```

<a id="sym-494712"></a>

## UMetaHumanInstance::ValidateAndSanitizeSlotSelections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 415 · prototype

```
void UMetaHumanInstance::ValidateAndSanitizeSlotSelections(bool bShouldRemoveMissingItemSelections)
```

[Разбор связанной реализации](symbols-0495.md#sym-494365)

Комментарий исходника

```
Validate this Instance's slot selections and correct any invalid data.

If bShouldRemoveMissingItemSelections is true, selections that reference missing items will 
be removed.
```

<a id="sym-494713"></a>

## UMetaHumanInstance::ApplyOverriddenInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 418 · prototype

```
EMetaHumanInstanceParameterOverrideResult UMetaHumanInstance::ApplyOverriddenInstanceParameters(const FMetaHumanPaletteItemPath & ItemPath) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494367)

Комментарий исходника

```
Legacy function to support item pipelines still using the deprecated Instance Parameters
```

<a id="sym-494714"></a>

## UMetaHumanInstance::GetActiveAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 424 · prototype

```
const FMetaHumanProcessedAssemblyOutput & UMetaHumanInstance::GetActiveAssemblyOutput() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494368)

Комментарий исходника

```
Returns a reference to the active assembly output, either EditorAssemblyOutput or 
RuntimeAssemblyOutput depending on the context.
```

<a id="sym-494715"></a>

## UMetaHumanInstance::GetActiveAssemblyOutput

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 425 · prototype

```
FMetaHumanProcessedAssemblyOutput & UMetaHumanInstance::GetActiveAssemblyOutput()
```

[Разбор связанной реализации](symbols-0495.md#sym-494369)

<a id="sym-494716"></a>

## UMetaHumanInstance::CanModifyInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstance.h, строка 433 · prototype

```
bool UMetaHumanInstance::CanModifyInstance(const TCHAR * DebugOperationName) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494370)

Комментарий исходника

```
Returns true if any edit operations are permitted on the Instance.

DebugOperationName should be set to the name of the operation the caller wants to perform,
to be used in debug logging if the edit is denied.
```

<a id="sym-494717"></a>

## FMetaHumanInstanceParameterCollection::Edit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstanceParameterCollection.h, строка 36 · prototype

```
UE_API FMetaHumanInstanceParameterCollectionEditor FMetaHumanInstanceParameterCollection::Edit()
```

[Разбор связанной реализации](symbols-0495.md#sym-494371)

<a id="sym-494718"></a>

## FMetaHumanInstanceParameterCollection::View

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstanceParameterCollection.h, строка 37 · prototype

```
UE_API FMetaHumanInstanceParameterCollectionView FMetaHumanInstanceParameterCollection::View() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494372)

<a id="sym-494719"></a>

## FMetaHumanInstanceParameterCollection::PostSerialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanInstanceParameterCollection.h, строка 39 · prototype

```
UE_API void FMetaHumanInstanceParameterCollection::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0495.md#sym-494373)

<a id="sym-494720"></a>

## UMetaHumanItemEditorPipeline::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemEditorPipeline.h, строка 32 · prototype

```
UMetaHumanItemEditorPipeline::DECLARE_DELEGATE_OneParam(FOnBuildComplete,FMetaHumanPaletteBuiltData &&)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBuildComplete,FMetaHumanPaletteBuiltData &&). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-494721"></a>

## UMetaHumanItemEditorPipeline::BuildItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemEditorPipeline.h, строка 62 · prototype

```
UE::Tasks::TTask<FMetaHumanPaletteBuiltData> UMetaHumanItemEditorPipeline::BuildItem(const FBuildItemParams & Params) const
```

Явное объявление · строки 62–62

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494722"></a>

## UMetaHumanItemEditorPipeline::BuildItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemEditorPipeline.h, строка 66 · prototype

```
UE_API void UMetaHumanItemEditorPipeline::BuildItem(const FMetaHumanPaletteItemPath & ItemPath,TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem,const FInstancedStruct & BuildInput,TConstArrayView<FMetaHumanPinnedSlotSelection> SortedPinnedSlotSelections,TConstArrayView<FMetaHumanPaletteItemPath> SortedItemsToExclude,FMetaHumanPaletteBuildCacheEntry & BuildCache,EMetaHumanCharacterPaletteBuildQuality Quality,ITargetPlatform * TargetPlatform,TNotNull<UObject * > OuterForGeneratedObjects,const FOnBuildComplete & OnComplete) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494374)

<a id="sym-494723"></a>

## UMetaHumanItemEditorPipeline::BuildItemSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemEditorPipeline.h, строка 78 · prototype

```
UE_API void UMetaHumanItemEditorPipeline::BuildItemSynchronous(const FBuildItemParams & Params,FMetaHumanPaletteBuiltData & OutBuiltData) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494375)

<a id="sym-494724"></a>

## UMetaHumanItemEditorPipeline::BuildItemSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemEditorPipeline.h, строка 81 · prototype

```
UE_API void UMetaHumanItemEditorPipeline::BuildItemSynchronous(const FMetaHumanPaletteItemPath & ItemPath,TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem,const FInstancedStruct & BuildInput,TConstArrayView<FMetaHumanPinnedSlotSelection> SortedPinnedSlotSelections,TConstArrayView<FMetaHumanPaletteItemPath> SortedItemsToExclude,FMetaHumanPaletteBuildCacheEntry & BuildCache,EMetaHumanCharacterPaletteBuildQuality Quality,ITargetPlatform * TargetPlatform,TNotNull<UObject * > OuterForGeneratedObjects,FMetaHumanPaletteBuiltData & OutBuiltData) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494376)

<a id="sym-494725"></a>

## UMetaHumanItemEditorPipeline::TryUnpackItemAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemEditorPipeline.h, строка 101 · prototype

```
UE_API bool UMetaHumanItemEditorPipeline::TryUnpackItemAssets(TNotNull<const UMetaHumanWardrobeItem * > WardrobeItem,const FMetaHumanPaletteItemPath & BaseItemPath,FMetaHumanPipelineBuiltDataCollectionMutableView ItemBuiltData,const FString & UnpackFolder,const FTryUnpackObjectDelegate & TryUnpackObjectDelegate) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494377)

Комментарий исходника

```
Unpacks the assets contained in the built data for this item and any sub-items.

Calls the provided TryUnpackObjectDelegate to do the actual unpacking.

This base implementation should be good enough for most pipelines, but there is the option
to override it if any assets need special handling.
```

<a id="sym-494726"></a>

## UMetaHumanItemEditorPipeline::GetRuntimePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemEditorPipeline.h, строка 109 · prototype

```
UE_API TNotNull<const UMetaHumanItemPipeline * > UMetaHumanItemEditorPipeline::GetRuntimePipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494378)

Комментарий исходника

```
Returns the runtime pipeline instance corresponding to this editor pipeline instance.
```

<a id="sym-494727"></a>

## UMetaHumanItemEditorPipeline::GetRuntimeCharacterPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemEditorPipeline.h, строка 112 · prototype

```
UE_API TNotNull<const UMetaHumanCharacterPipeline * > UMetaHumanItemEditorPipeline::GetRuntimeCharacterPipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494379)

Комментарий исходника

```
Calls GetRuntimePipeline. No need for subclasses to implement this.
```

<a id="sym-494728"></a>

## UE::MetaHuman::TMetaHumanItemPathMapView::TMetaHumanItemPathMapView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 24 · prototype

```
UE::MetaHuman::TMetaHumanItemPathMapView::TMetaHumanItemPathMapView()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494729"></a>

## UE::MetaHuman::TMetaHumanItemPathMapView::TMetaHumanItemPathMapView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 26 · function

```
UE::MetaHuman::TMetaHumanItemPathMapView::TMetaHumanItemPathMapView(TConstArrayView<PairType> InSortedElements)
```

AST · строки 26–29

```
27 Инициализирует — : SortedElements(InSortedElements)
28 Пустое тело функции.
```

<a id="sym-494730"></a>

## UE::MetaHuman::TMetaHumanItemPathMapView::IndexOf

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 31 · function

```
int32 UE::MetaHuman::TMetaHumanItemPathMapView::IndexOf(const FMetaHumanPaletteItemPath & ItemPath) const
```

Возвращает результат Algo::BinarySearchBy с аргументами SortedElements, ItemPath, &PairType::Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает Algo::BinarySearchBy(SortedElements, ItemPath, &PairType::Key)
```

<a id="sym-494731"></a>

## UE::MetaHuman::TMetaHumanItemPathMapView::IndexOfChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 36 · function

```
int32 UE::MetaHuman::TMetaHumanItemPathMapView::IndexOfChecked(const FMetaHumanPaletteItemPath & ItemPath) const
```

AST · строки 36–42

```
38 Объявляет — const int32 Result = IndexOf(ItemPath);
39 Вызывает check(Result != INDEX_NONE)
41 Возвращает Result
```

<a id="sym-494732"></a>

## UE::MetaHuman::TMetaHumanItemPathMapView::Contains

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 44 · function

```
bool UE::MetaHuman::TMetaHumanItemPathMapView::Contains(const FMetaHumanPaletteItemPath & ItemPath) const
```

AST · строки 44–47

```
46 Возвращает IndexOf(ItemPath) != INDEX_NONE
```

<a id="sym-494733"></a>

## UE::MetaHuman::TMetaHumanItemPathMapView::Find

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 49 · function

```
const ValueType * UE::MetaHuman::TMetaHumanItemPathMapView::Find(const FMetaHumanPaletteItemPath & ItemPath) const
```

AST · строки 49–58

```
51 Объявляет — const int32 Index = IndexOf(ItemPath);
52 Если (Index == INDEX_NONE)
54   Возвращает nullptr
57 Возвращает &SortedElements[Index].Value
```

<a id="sym-494734"></a>

## UE::MetaHuman::TMetaHumanItemPathMapView::operator []

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 60 · function

```
const ValueType & UE::MetaHuman::TMetaHumanItemPathMapView::operator [](const FMetaHumanPaletteItemPath & Key) const
```

Границы Ctags · строки 60–65

```
62 Объявляет — const ValueType* Result = Find(Key);
63 Вызывает check(Result)
64 Возвращает *Result
```

<a id="sym-494735"></a>

## UE::MetaHuman::TMetaHumanItemPathMapView::FilterByBasePath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 67 · function

```
TMetaHumanItemPathMapView<PairType,ValueType> UE::MetaHuman::TMetaHumanItemPathMapView::FilterByBasePath(const FMetaHumanPaletteItemPath & BasePath) const
```

AST · строки 67–78

```
69 Объявляет — int32 StartIndex = INDEX_NONE;
70 Объявляет — int32 Count = 0;
71 Если (!TryFindRangeForBasePath(BasePath, StartIndex, Count))
74   Возвращает TConstArrayView<PairType>()
77 Возвращает TMetaHumanItemPathMapView<PairType, ValueType>(SortedElements.Slice(StartIndex, Count))
```

<a id="sym-494736"></a>

## UE::MetaHuman::TMetaHumanItemPathMapView::TryFindRangeForBasePath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 80 · function

```
bool UE::MetaHuman::TMetaHumanItemPathMapView::TryFindRangeForBasePath(const FMetaHumanPaletteItemPath & BasePath,int32 & OutStartIndex,int32 & OutCount) const
```

AST · строки 80–115

```
85 Записывает в OutStartIndex значение INDEX_NONE
86 Записывает в OutCount значение 0
92 Объявляет — const int32 RangeStartIndex = Algo::LowerBoundBy(SortedElements, BasePath, &PairType::Key);
94 Если (RangeStartIndex == SortedElements.Num() || !SortedElements[RangeStartIndex].Key.IsEqualOrChildPathOf(BasePath))
98   Возвращает false
101 Объявляет — int32 RangeEndIndex = SortedElements.Num();
103 Цикл — for (int32 Index = RangeStartIndex + 1; Index < SortedElements.Num(); Index++)
105   Если (!SortedElements[Index].Key.IsEqualOrChildPathOf(BasePath))
107     Записывает в RangeEndIndex значение Index
108     Выходит из ближайшего цикла или switch — break;
112 Записывает в OutStartIndex значение RangeStartIndex
113 Записывает в OutCount значение RangeEndIndex - RangeStartIndex
114 Возвращает true
```

<a id="sym-494737"></a>

## UE::MetaHuman::TMetaHumanItemPathMapMutableView::TMetaHumanItemPathMapMutableView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 126 · prototype

```
UE::MetaHuman::TMetaHumanItemPathMapMutableView::TMetaHumanItemPathMapMutableView()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494738"></a>

## UE::MetaHuman::TMetaHumanItemPathMapMutableView::TMetaHumanItemPathMapMutableView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 128 · function

```
UE::MetaHuman::TMetaHumanItemPathMapMutableView::TMetaHumanItemPathMapMutableView(TArrayView<PairType> InSortedElements)
```

AST · строки 128–132

```
129 Инициализирует — : Super(InSortedElements) , MutableSortedElements(InSortedElements)
131 Пустое тело функции.
```

<a id="sym-494739"></a>

## UE::MetaHuman::TMetaHumanItemPathMapMutableView::Find

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 134 · function

```
ValueType * UE::MetaHuman::TMetaHumanItemPathMapMutableView::Find(const FMetaHumanPaletteItemPath & ItemPath)
```

AST · строки 134–143

```
136 Объявляет — const int32 Index = Super::IndexOf(ItemPath);
137 Если (Index == INDEX_NONE)
139   Возвращает nullptr
142 Возвращает &MutableSortedElements[Index].Value
```

<a id="sym-494740"></a>

## UE::MetaHuman::TMetaHumanItemPathMapMutableView::operator []

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 145 · function

```
ValueType & UE::MetaHuman::TMetaHumanItemPathMapMutableView::operator [](const FMetaHumanPaletteItemPath & Key)
```

Границы Ctags · строки 145–150

```
147 Объявляет — ValueType* Result = Find(Key);
148 Вызывает check(Result)
149 Возвращает *Result
```

<a id="sym-494741"></a>

## UE::MetaHuman::TMetaHumanItemPathMapMutableView::FilterByBasePath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 152 · function

```
TMetaHumanItemPathMapMutableView<PairType,ValueType> UE::MetaHuman::TMetaHumanItemPathMapMutableView::FilterByBasePath(const FMetaHumanPaletteItemPath & BasePath)
```

AST · строки 152–163

```
154 Объявляет — int32 StartIndex = INDEX_NONE;
155 Объявляет — int32 Count = 0;
156 Если (!Super::TryFindRangeForBasePath(BasePath, StartIndex, Count))
159   Возвращает TArrayView<PairType>()
162 Возвращает TMetaHumanItemPathMapMutableView<PairType, ValueType>(MutableSortedElements.Slice(StartIndex, Count))
```

<a id="sym-494742"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::TMetaHumanItemPathMapEditor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 172 · function

```
UE::MetaHuman::TMetaHumanItemPathMapEditor::TMetaHumanItemPathMapEditor(TArray<PairType> & InSortedElements)
```

AST · строки 172–175

```
173 Инициализирует — : SortedElements(InSortedElements)
174 Пустое тело функции.
```

<a id="sym-494743"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::Add

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 177 · function

```
ValueType & UE::MetaHuman::TMetaHumanItemPathMapEditor::Add(const FMetaHumanPaletteItemPath & ItemPath,ValueType && Value)
```

Границы Ctags · строки 177–192

```
179 Объявляет — const int32 InsertIndex = Algo::LowerBoundBy(SortedElements, ItemPath, &PairType::Key);
181 Вызывает checkf(InsertIndex == SortedElements.Num() || SortedElements[InsertIndex].Key != ItemPath, TEXT("An element with this item path already exists: %s"), *ItemPath.ToDebugString())
184 Объявляет — PairType NewPair;
185 Записывает в NewPair.Key значение ItemPath
186 Записывает в NewPair.Value значение MoveTemp(Value)
188 Вызывает SortedElements.Insert(MoveTemp(NewPair), InsertIndex)
189 Вызывает check(IsSorted())
191 Возвращает SortedElements[InsertIndex].Value
```

<a id="sym-494744"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::Add

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 194 · function

```
ValueType & UE::MetaHuman::TMetaHumanItemPathMapEditor::Add(const FMetaHumanPaletteItemPath & ItemPath,const ValueType & Value=ValueType ())
```

Границы Ctags · строки 194–198

```
196 Объявляет — ValueType Copy = Value;
197 Возвращает Add(ItemPath, MoveTemp(Copy))
```

<a id="sym-494745"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::FindOrAdd

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 200 · function

```
ValueType & UE::MetaHuman::TMetaHumanItemPathMapEditor::FindOrAdd(const FMetaHumanPaletteItemPath & ItemPath)
```

Границы Ctags · строки 200–209

```
202 Объявляет — const int32 Index = View().IndexOf(ItemPath);
203 Если (Index == INDEX_NONE)
205   Возвращает Add(ItemPath, ValueType())
208 Возвращает SortedElements[Index].Value
```

<a id="sym-494746"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::Append

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 211 · function

```
void UE::MetaHuman::TMetaHumanItemPathMapEditor::Append(TMetaHumanItemPathMapEditor<PairType,ValueType> && SourceEditor)
```

AST · строки 211–252

```
213 Объявляет — TArray<PairType>& SourceSortedElements = SourceEditor.SortedElements;
215 Если (SourceSortedElements.Num() == 0)
218   Завершает вызов без значения
221 Вызывает SortedElements.Reserve(SortedElements.Num() + SourceSortedElements.Num())
224 Объявляет — int32 InsertIndex = Algo::LowerBoundBy(SortedElements, SourceSortedElements[0].Key, &PairType::Key);
226 Вызывает checkf(InsertIndex == SortedElements.Num() || SortedElements[InsertIndex].Key != SourceSortedElements[0].Key, TEXT("An element with this item path already exists: %s"), *SourceSortedElements[0].Key.ToDebugString())
229 Вызывает SortedElements.Insert(MoveTemp(SourceSortedElements[0]), InsertIndex)
230 Операция — InsertIndex++
232 Вызывает check(IsSorted())
235 Цикл — for (int32 SourceIndex = 1; SourceIndex < SourceSortedElements.Num(); SourceIndex++)
238   Цикл с условием — while (InsertIndex < SortedElements.Num() && SortedElements[InsertIndex].Key < SourceSortedElements[SourceIndex].Key)
241     Операция — InsertIndex++
244   Вызывает checkf(InsertIndex == SortedElements.Num() || SortedElements[InsertIndex].Key != SourceSortedElements[SourceIndex].Key, TEXT("An element with this item path already exists: %s"), *SourceSortedElements[SourceIndex].Key.ToDebugString())
247   Вызывает SortedElements.Insert(MoveTemp(SourceSortedElements[SourceIndex]), InsertIndex)
248   Операция — InsertIndex++
250   Вызывает check(IsSorted())
```

<a id="sym-494747"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::RemoveSingleItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 254 · function

```
void UE::MetaHuman::TMetaHumanItemPathMapEditor::RemoveSingleItem(const FMetaHumanPaletteItemPath & ItemPath)
```

AST · строки 254–264

```
257 Объявляет — const int32 GreaterOrEqualItemIndex = Algo::LowerBoundBy(SortedElements, ItemPath, &PairType::Key);
259 Если (GreaterOrEqualItemIndex < SortedElements.Num() && SortedElements[GreaterOrEqualItemIndex].Key == ItemPath)
262   Вызывает SortedElements.RemoveAt(GreaterOrEqualItemIndex)
```

<a id="sym-494748"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::RemoveItemsByBasePath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 266 · function

```
void UE::MetaHuman::TMetaHumanItemPathMapEditor::RemoveItemsByBasePath(const FMetaHumanPaletteItemPath & BasePath)
```

AST · строки 266–274

```
268 Объявляет — int32 StartIndex = INDEX_NONE;
269 Объявляет — int32 Count = 0;
270 Если (View().TryFindRangeForBasePath(BasePath, StartIndex, Count))
272   Вызывает SortedElements.RemoveAt(StartIndex, Count)
```

<a id="sym-494749"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::Empty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 276 · function

```
void UE::MetaHuman::TMetaHumanItemPathMapEditor::Empty(int32 Slack=0)
```

Передаёт управление SortedElements.Empty с аргументами Slack. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает SortedElements.Empty(Slack)
```

<a id="sym-494750"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::PostSerialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 281 · function

```
void UE::MetaHuman::TMetaHumanItemPathMapEditor::PostSerialize(const FArchive & Ar)
```

AST · строки 281–294

```
283 Если (Ar.IsLoading())
292   Вызывает Algo::SortBy(SortedElements, &PairType::Key)
```

<a id="sym-494751"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::View

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 296 · function

```
TMetaHumanItemPathMapView<PairType,ValueType> UE::MetaHuman::TMetaHumanItemPathMapEditor::View() const
```

AST · строки 296–299

```
298 Возвращает TMetaHumanItemPathMapView<PairType, ValueType>(MakeConstArrayView(SortedElements))
```

<a id="sym-494752"></a>

## UE::MetaHuman::TMetaHumanItemPathMapEditor::IsSorted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPathMap.h, строка 302 · function

```
bool UE::MetaHuman::TMetaHumanItemPathMapEditor::IsSorted() const
```

AST · строки 302–313

```
304 Цикл — for (int32 Index = 1; Index < SortedElements.Num(); Index++)
306   Если (!(SortedElements[Index - 1].Key < SortedElements[Index].Key))
308     Возвращает false
312 Возвращает true
```

<a id="sym-494753"></a>

## UMetaHumanItemPipeline::GetEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPipeline.h, строка 25 · prototype

```
const UMetaHumanItemEditorPipeline * UMetaHumanItemPipeline::GetEditorPipeline() const
```

Явное объявление · строки 25–25

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494754"></a>

## UMetaHumanItemPipeline::GetMutableEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPipeline.h, строка 33 · prototype

```
UE_API UMetaHumanItemEditorPipeline * UMetaHumanItemPipeline::GetMutableEditorPipeline()
```

[Разбор связанной реализации](symbols-0495.md#sym-494380)

Комментарий исходника

```
Mutable accessor for the editor pipeline. 

The default implementation calls GetEditorPipeline and removes const from the result.
```

<a id="sym-494755"></a>

## UMetaHumanItemPipeline::AssembleItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPipeline.h, строка 56 · prototype

```
void UMetaHumanItemPipeline::AssembleItem(const FAssembleItemParams & Params,const FOnAssemblyComplete & OnComplete) const
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-494756"></a>

## UMetaHumanItemPipeline::AssembleItemSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPipeline.h, строка 59 · prototype

```
UE_API void UMetaHumanItemPipeline::AssembleItemSynchronous(const FAssembleItemParams & Params,FMetaHumanAssemblyOutput & OutAssemblyOutput) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494381)

<a id="sym-494757"></a>

## UMetaHumanItemPipeline::AssembleItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPipeline.h, строка 62 · prototype

```
UE_API void UMetaHumanItemPipeline::AssembleItem(const FMetaHumanPaletteItemPath & BaseItemPath,const TArray<FMetaHumanPipelineSlotSelectionData> & SlotSelections,const FMetaHumanPaletteBuiltData & ItemBuiltData,const FInstancedStruct & AssemblyInput,TNotNull<UObject * > OuterForGeneratedObjects,const FOnAssemblyComplete & OnComplete) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494383)

<a id="sym-494758"></a>

## UMetaHumanItemPipeline::AssembleItemSynchronous

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPipeline.h, строка 71 · prototype

```
UE_API void UMetaHumanItemPipeline::AssembleItemSynchronous(const FMetaHumanPaletteItemPath & BaseItemPath,const TArray<FMetaHumanPipelineSlotSelectionData> & SlotSelections,const FMetaHumanPaletteBuiltData & ItemBuiltData,const FInstancedStruct & AssemblyInput,TNotNull<UObject * > OuterForGeneratedObjects,FMetaHumanAssemblyOutput & OutAssemblyOutput) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494384)

<a id="sym-494759"></a>

## UMetaHumanItemPipeline::SetPostAssemblyParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPipeline.h, строка 118 · prototype

```
UE_API void UMetaHumanItemPipeline::SetPostAssemblyParameters(const FSetPostAssemblyParametersParams & Params,FInstancedStruct & InOutItemAssemblyOutput) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494385)

<a id="sym-494760"></a>

## UMetaHumanItemPipeline::AreSlotSelectionsAllowed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanItemPipeline.h, строка 136 · prototype

```
UE_API bool UMetaHumanItemPipeline::AreSlotSelectionsAllowed(const FMetaHumanPaletteItemPath & BaseItemPath,TArrayView<const FMetaHumanPipelineSlotSelection> SlotSelections,const FMetaHumanPaletteBuiltData & ItemBuiltData,FText & OutDisallowedReason) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494386)

Комментарий исходника

```
Returns true if the given slot selections are a permitted combination.

This allows the pipeline to restrict Instances to selecting items that are compatible with
each other using any arbitary logic.

As with AssembleItem, SlotSelections and ItemBuiltData will only contain entries relating to
this item and its sub-items.

If AreSlotSelectionsAllowed returns false, the text assigned to OutDisallowedReason may be 
shown to the user to explain why this combination is not allowed.

The order of elements in SlotSelections must not affect the return value of this function.
It may affect OutDisallowedReason, for example if there are multiple reasons why the 
selection is not allowed.
```

<a id="sym-494761"></a>

## FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 20 · prototype

```
FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey()
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается FMetaHumanPaletteItemKey(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-494762"></a>

## FMetaHumanPaletteItemKey::~FMetaHumanPaletteItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 21 · prototype

```
FMetaHumanPaletteItemKey::~FMetaHumanPaletteItemKey()
```

[Разбор связанной реализации](symbols-0495.md#sym-494388)

<a id="sym-494763"></a>

## FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 22 · prototype

```
FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey(const FMetaHumanPaletteItemKey &)
```

[Разбор связанной реализации](symbols-0495.md#sym-494389)

<a id="sym-494764"></a>

## FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 23 · prototype

```
FMetaHumanPaletteItemKey::FMetaHumanPaletteItemKey(FMetaHumanPaletteItemKey &&)
```

[Разбор связанной реализации](symbols-0495.md#sym-494390)

<a id="sym-494765"></a>

## FMetaHumanPaletteItemKey::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 24 · prototype

```
FMetaHumanPaletteItemKey & FMetaHumanPaletteItemKey::operator =(const FMetaHumanPaletteItemKey &)
```

[Разбор связанной реализации](symbols-0495.md#sym-494391)

<a id="sym-494766"></a>

## FMetaHumanPaletteItemKey::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 25 · prototype

```
FMetaHumanPaletteItemKey & FMetaHumanPaletteItemKey::operator =(FMetaHumanPaletteItemKey &&)
```

[Разбор связанной реализации](symbols-0495.md#sym-494392)

<a id="sym-494767"></a>

## FMetaHumanPaletteItemKey::FromPrincipalAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 27 · prototype

```
FMetaHumanPaletteItemKey FMetaHumanPaletteItemKey::FromPrincipalAsset(const TSoftObjectPtr<UObject> & InPrincipalAsset,const FName & InVariation)
```

[Разбор связанной реализации](symbols-0495.md#sym-494393)

<a id="sym-494768"></a>

## FMetaHumanPaletteItemKey::FromExternalWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 28 · prototype

```
FMetaHumanPaletteItemKey FMetaHumanPaletteItemKey::FromExternalWardrobeItem(const TSoftObjectPtr<UMetaHumanWardrobeItem> & InExternalWardrobeItem,const FName & InVariation)
```

[Разбор связанной реализации](symbols-0495.md#sym-494394)

<a id="sym-494769"></a>

## FMetaHumanPaletteItemKey::ReferencesExternalWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 31 · prototype

```
bool FMetaHumanPaletteItemKey::ReferencesExternalWardrobeItem() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494395)

Комментарий исходника

```
Returns true if the Wardrobe Item referenced by this palette item is a self-contained asset
```

<a id="sym-494770"></a>

## FMetaHumanPaletteItemKey::TryGetPrincipalAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 39 · prototype

```
bool FMetaHumanPaletteItemKey::TryGetPrincipalAsset(FEditorOnlyAssetReference & OutPrincipalAsset) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494396)

Комментарий исходника

```
If this item references a Principal Asset *directly*, this function succeeds and returns it
via the given argument. 

Otherwise, it will fail and return nothing.
```

<a id="sym-494771"></a>

## FMetaHumanPaletteItemKey::TryGetExternalWardrobeItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 47 · prototype

```
bool FMetaHumanPaletteItemKey::TryGetExternalWardrobeItem(FEditorOnlyAssetReference & OutWardrobeItem) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494397)

Комментарий исходника

```
If this item references an external Wardrobe Item, this function succeeds and returns it
via the given argument. 

Otherwise, it will fail and return nothing.
```

<a id="sym-494772"></a>

## FMetaHumanPaletteItemKey::ReferencesSameAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 50 · prototype

```
bool FMetaHumanPaletteItemKey::ReferencesSameAsset(const FMetaHumanPaletteItemKey & Other) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494398)

Комментарий исходника

```
Returns true if the other key is identical to this one except for Variation
```

<a id="sym-494773"></a>

## FMetaHumanPaletteItemKey::IsNull

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 59 · prototype

```
bool FMetaHumanPaletteItemKey::IsNull() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494399)

Комментарий исходника

```
Returns false if this key *could* represent an item. This does not guarantee that the item 
exists in any Palette.

If this returns true, this key represents the null item and can be used to specify that a
slot should not have any item selected, for example.
```

<a id="sym-494774"></a>

## FMetaHumanPaletteItemKey::Reset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 62 · prototype

```
void FMetaHumanPaletteItemKey::Reset()
```

[Разбор связанной реализации](symbols-0495.md#sym-494400)

Комментарий исходника

```
Resets the key to the null state
```

<a id="sym-494775"></a>

## FMetaHumanPaletteItemKey::ToAssetNameString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 70 · prototype

```
FString FMetaHumanPaletteItemKey::ToAssetNameString() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494401)

Комментарий исходника

```
Produces a string suitable for using as part of an asset name

Not guaranteed to be unique within the owning Palette, e.g. if you call this on every item
in the Palette, it may return the same string for multiple items.
```

<a id="sym-494776"></a>

## FMetaHumanPaletteItemKey::ToDebugString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 73 · prototype

```
FString FMetaHumanPaletteItemKey::ToDebugString() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494402)

Комментарий исходника

```
Produces a string with the contents of this key, suitable for log messages, etc
```

<a id="sym-494777"></a>

## GetTypeHash

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemKey.h, строка 75 · function

```
uint32 GetTypeHash(const FMetaHumanPaletteItemKey & ItemKey)
```

AST · строки 75–78

```
77 Возвращает HashCombineFast(GetTypeHash(ItemKey.PrincipalAssetOrExternalWardrobeItem), GetTypeHash(ItemKey.Variation))
```

<a id="sym-494778"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 24 · prototype

```
UE_API FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath()
```

[Разбор связанной реализации](symbols-0495.md#sym-494406)

<a id="sym-494779"></a>

## FMetaHumanPaletteItemPath::~FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 25 · prototype

```
UE_API FMetaHumanPaletteItemPath::~FMetaHumanPaletteItemPath()
```

[Разбор связанной реализации](symbols-0495.md#sym-494407)

<a id="sym-494780"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 26 · prototype

```
UE_API FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath(const FMetaHumanPaletteItemPath &)
```

[Разбор связанной реализации](symbols-0495.md#sym-494408)

<a id="sym-494781"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 27 · prototype

```
UE_API FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath(FMetaHumanPaletteItemPath &&)
```

[Разбор связанной реализации](symbols-0495.md#sym-494409)

<a id="sym-494782"></a>

## FMetaHumanPaletteItemPath::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 28 · prototype

```
UE_API FMetaHumanPaletteItemPath & FMetaHumanPaletteItemPath::operator =(const FMetaHumanPaletteItemPath &)
```

[Разбор связанной реализации](symbols-0495.md#sym-494410)

<a id="sym-494783"></a>

## FMetaHumanPaletteItemPath::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 29 · prototype

```
UE_API FMetaHumanPaletteItemPath & FMetaHumanPaletteItemPath::operator =(FMetaHumanPaletteItemPath &&)
```

[Разбор связанной реализации](symbols-0495.md#sym-494411)

<a id="sym-494784"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 30 · prototype

```
UE_API FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath(const FMetaHumanPaletteItemKey & InItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494412)

<a id="sym-494785"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 31 · prototype

```
UE_API FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath(const TArray<FMetaHumanPaletteItemKey> & InParentItems,const FMetaHumanPaletteItemKey & InItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494413)

<a id="sym-494786"></a>

## FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 32 · prototype

```
UE_API FMetaHumanPaletteItemPath::FMetaHumanPaletteItemPath(const FMetaHumanPaletteItemPath & InParentItemPath,const FMetaHumanPaletteItemKey & InItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494414)

<a id="sym-494787"></a>

## FMetaHumanPaletteItemPath::IsEmpty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 43 · prototype

```
UE_API bool FMetaHumanPaletteItemPath::IsEmpty() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494415)

<a id="sym-494788"></a>

## FMetaHumanPaletteItemPath::GetNumPathEntries

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 45 · prototype

```
UE_API int32 FMetaHumanPaletteItemPath::GetNumPathEntries() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494416)

<a id="sym-494789"></a>

## FMetaHumanPaletteItemPath::GetPathEntry

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 48 · prototype

```
UE_API FMetaHumanPaletteItemKey FMetaHumanPaletteItemPath::GetPathEntry(int32 Index) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494417)

Комментарий исходника

```
Index must be in the range 0 .. GetNumPathEntries() - 1, otherwise an assertion will fail.
```

<a id="sym-494790"></a>

## FMetaHumanPaletteItemPath::IsDirectChildPathOf

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 56 · prototype

```
UE_API bool FMetaHumanPaletteItemPath::IsDirectChildPathOf(const FMetaHumanPaletteItemPath & ParentPath) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494418)

Комментарий исходника

```
Compares this path to the given path and returns true if this path contains exactly one more
entry, and the other entries exactly match the given path.

For example, using filesystem syntax "/A/B/C".IsDirectChildPathOf("/A/B") would return true.
```

<a id="sym-494791"></a>

## FMetaHumanPaletteItemPath::IsEqualOrChildPathOf

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 68 · prototype

```
UE_API bool FMetaHumanPaletteItemPath::IsEqualOrChildPathOf(const FMetaHumanPaletteItemPath & ParentPath) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494419)

Комментарий исходника

```
Returns true if this path is equal to the other path, or is a child path of it.

This is useful when filtering a list of item paths to include only paths that relate to a 
particular item and its sub-items.

For example, given a list of item paths, if the expression X.IsEqualOrChildPathOf(ItemToFilter)
returns true for a path X from the list, it's either ItemToFilter itself or one of its 
sub-items (or sub-sub-items, etc).
```

<a id="sym-494792"></a>

## FMetaHumanPaletteItemPath::Append

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 70 · prototype

```
UE_API void FMetaHumanPaletteItemPath::Append(const FMetaHumanPaletteItemPath & PathToAppend)
```

[Разбор связанной реализации](symbols-0495.md#sym-494420)

<a id="sym-494793"></a>

## FMetaHumanPaletteItemPath::ToDebugString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 72 · prototype

```
UE_API FString FMetaHumanPaletteItemPath::ToDebugString() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494421)

<a id="sym-494794"></a>

## FMetaHumanPaletteItemPath::Compare

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPaletteItemPath.h, строка 79 · prototype

```
UE_API int32 FMetaHumanPaletteItemPath::Compare(const FMetaHumanPaletteItemPath & Other) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494422)

Комментарий исходника

```
Compare this path with the other path to determine their sort order.

Returns -1 if this path is "less" than the other, 1 if it's "more", and 0 if they're equal.
```

<a id="sym-494795"></a>

## FMetaHumanParameterValue::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanParameterMappingTable.h, строка 79 · prototype

```
bool FMetaHumanParameterValue::operator ==(const FMetaHumanParameterValue & Other) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494425)

<a id="sym-494796"></a>

## FMetaHumanParameterValue::Matches

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanParameterMappingTable.h, строка 81 · prototype

```
bool FMetaHumanParameterValue::Matches(const FMetaHumanParameterMappingInput & MappingInput) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494426)

<a id="sym-494797"></a>

## FMetaHumanCompiledParameterMappingTable::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanParameterMappingTable.h, строка 158 · prototype

```
FMetaHumanCompiledParameterMappingTable::DECLARE_DELEGATE_TwoParams(FOutputParameterDelegate,FName,const FMetaHumanParameterValue &)
```

Явное объявление · строки 158–158

```
Объявляет одноадресный делегат. Аргументы объявления — (FOutputParameterDelegate,FName,const FMetaHumanParameterValue &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-494798"></a>

## FMetaHumanCompiledParameterMappingTable::FMetaHumanCompiledParameterMappingTable

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanParameterMappingTable.h, строка 160 · prototype

```
FMetaHumanCompiledParameterMappingTable::FMetaHumanCompiledParameterMappingTable(TArray<FMetaHumanParameterMapping> && InMappings,TMap<FName,FMetaHumanScalabilityValueSet> && InReachableScalabilityValues)
```

[Разбор связанной реализации](symbols-0495.md#sym-494427)

<a id="sym-494799"></a>

## FMetaHumanCompiledParameterMappingTable::FMetaHumanCompiledParameterMappingTable

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanParameterMappingTable.h, строка 164 · prototype

```
FMetaHumanCompiledParameterMappingTable::FMetaHumanCompiledParameterMappingTable()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494800"></a>

## FMetaHumanCompiledParameterMappingTable::Evaluate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanParameterMappingTable.h, строка 173 · prototype

```
void FMetaHumanCompiledParameterMappingTable::Evaluate(const TMap<FName,FMetaHumanParameterValue> & TableInputParameters,const TArray<FMetaHumanParameterMappingInput> & ConsoleVariableOverrides,const FOutputParameterDelegate & OutputParameterDelegate) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494428)

Комментарий исходника

```
Evaluates the table using the given parameters as well as the current values of any cvars referenced.

OutputParameterDelegate will be called for each parameter set by the table.

It's valid to evaluate a default-constructed table. It will simply not call OutputParameterDelegate.
```

<a id="sym-494801"></a>

## FMetaHumanParameterMappingTable::TryCompile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanParameterMappingTable.h, строка 229 · prototype

```
bool FMetaHumanParameterMappingTable::TryCompile(const TMap<FName,FMetaHumanParameterValue> & ConstantParameters,const ITargetPlatform * TargetPlatform,FMetaHumanCompiledParameterMappingTable & OutCompiledTable,TMap<FName,TArray<FMetaHumanParameterValue>> & OutPossibleParameterValues) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494429)

Комментарий исходника

```
Compiles the table into a format that is faster to evaluate.

The parameters in ConstantParameters will be locked to constants in the compiled table.
If passed in as parameters at evaluation time, they will be ignored.

Any Scalability cvars used as input will be locked to the reachable range for the target
platform based on the scalability and device profile inis.

Any unreachable rows, e.g. rows that would only be activated on other platforms, will be 
omitted from the compiled data.

TargetPlatform may be null, in which case the compiled data will be usable on any platform.
```

<a id="sym-494802"></a>

## FMetaHumanParameterMappingTable::IsValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanParameterMappingTable.h, строка 242 · prototype

```
bool FMetaHumanParameterMappingTable::IsValid() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494430)

Комментарий исходника

```
Returns true if the Character Pipeline should attempt to compile and use this table.

Otherwise the Pipeline will assume that the user doesn't want a Parameter Mapping Table
and will build the Character without one.
```

<a id="sym-494803"></a>

## FMetaHumanPinnedSlotSelection::FMetaHumanPinnedSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPinnedSlotSelection.h, строка 24 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMetaHumanPinnedSlotSelection::FMetaHumanPinnedSlotSelection()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494804"></a>

## FMetaHumanPinnedSlotSelection::FMetaHumanPinnedSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPinnedSlotSelection.h, строка 25 · prototype

```
FMetaHumanPinnedSlotSelection::FMetaHumanPinnedSlotSelection(const FMetaHumanPinnedSlotSelection & Other)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494805"></a>

## FMetaHumanPinnedSlotSelection::FMetaHumanPinnedSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPinnedSlotSelection.h, строка 26 · prototype

```
FMetaHumanPinnedSlotSelection::FMetaHumanPinnedSlotSelection(FMetaHumanPinnedSlotSelection && Other)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494806"></a>

## FMetaHumanPinnedSlotSelection::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPinnedSlotSelection.h, строка 27 · prototype

```
FMetaHumanPinnedSlotSelection & FMetaHumanPinnedSlotSelection::operator =(const FMetaHumanPinnedSlotSelection & Other)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494807"></a>

## FMetaHumanPinnedSlotSelection::IsItemPinned

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPinnedSlotSelection.h, строка 30 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FMetaHumanPinnedSlotSelection::IsItemPinned(TConstArrayView<FMetaHumanPinnedSlotSelection> SortedSelections,const FMetaHumanPaletteItemPath & ItemPath)
```

[Разбор связанной реализации](symbols-0495.md#sym-494431)

<a id="sym-494808"></a>

## FMetaHumanPinnedSlotSelection::TryGetPinnedItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPinnedSlotSelection.h, строка 31 · prototype

```
bool FMetaHumanPinnedSlotSelection::TryGetPinnedItem(TConstArrayView<FMetaHumanPinnedSlotSelection> SortedSelections,const FMetaHumanPaletteItemPath & ItemPath,const FMetaHumanPinnedSlotSelection * & OutPinnedItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494433)

<a id="sym-494809"></a>

## FMetaHumanPipelineBuiltDataCollection::Edit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineBuiltDataCollection.h, строка 35 · prototype

```
UE_API FMetaHumanPipelineBuiltDataCollectionEditor FMetaHumanPipelineBuiltDataCollection::Edit()
```

[Разбор связанной реализации](symbols-0495.md#sym-494435)

<a id="sym-494810"></a>

## FMetaHumanPipelineBuiltDataCollection::MutableView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineBuiltDataCollection.h, строка 36 · prototype

```
UE_API FMetaHumanPipelineBuiltDataCollectionMutableView FMetaHumanPipelineBuiltDataCollection::MutableView()
```

[Разбор связанной реализации](symbols-0495.md#sym-494436)

<a id="sym-494811"></a>

## FMetaHumanPipelineBuiltDataCollection::View

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineBuiltDataCollection.h, строка 37 · prototype

```
UE_API FMetaHumanPipelineBuiltDataCollectionView FMetaHumanPipelineBuiltDataCollection::View() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494437)

<a id="sym-494812"></a>

## FMetaHumanPipelineBuiltDataCollection::PostSerialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineBuiltDataCollection.h, строка 39 · prototype

```
UE_API void FMetaHumanPipelineBuiltDataCollection::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0495.md#sym-494438)

<a id="sym-494813"></a>

## FMetaHumanPipelineBuiltDataCollection::Add

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineBuiltDataCollection.h, строка 44 · prototype

```
UE_API FMetaHumanPipelineBuiltData & FMetaHumanPipelineBuiltDataCollection::Add(const FMetaHumanPaletteItemPath & ItemPath,FMetaHumanPipelineBuiltData && Value)
```

[Разбор связанной реализации](symbols-0495.md#sym-494439)

<a id="sym-494814"></a>

## FMetaHumanPipelineBuiltDataCollection::Add

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineBuiltDataCollection.h, строка 47 · prototype

```
UE_API FMetaHumanPipelineBuiltData & FMetaHumanPipelineBuiltDataCollection::Add(const FMetaHumanPaletteItemPath & ItemPath)
```

[Разбор связанной реализации](symbols-0495.md#sym-494440)

<a id="sym-494815"></a>

## FMetaHumanPipelineBuiltDataCollection::operator []

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineBuiltDataCollection.h, строка 50 · prototype

```
UE_API const FMetaHumanPipelineBuiltData & FMetaHumanPipelineBuiltDataCollection::operator [](const FMetaHumanPaletteItemPath & ItemPath) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494441)

<a id="sym-494816"></a>

## FMetaHumanPipelineBuiltDataCollection::Find

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineBuiltDataCollection.h, строка 53 · prototype

```
UE_API const FMetaHumanPipelineBuiltData * FMetaHumanPipelineBuiltDataCollection::Find(const FMetaHumanPaletteItemPath & ItemPath) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494442)

<a id="sym-494817"></a>

## FMetaHumanPipelineBuiltDataCollection::Contains

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineBuiltDataCollection.h, строка 56 · prototype

```
UE_API bool FMetaHumanPipelineBuiltDataCollection::Contains(const FMetaHumanPaletteItemPath & ItemPath) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494443)

<a id="sym-494818"></a>

## FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelection.h, строка 17 · prototype

```
FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494819"></a>

## FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelection.h, строка 18 · prototype

```
FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection(const FMetaHumanPipelineSlotSelection &)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494820"></a>

## FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelection.h, строка 19 · prototype

```
FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection(FMetaHumanPipelineSlotSelection &&)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494821"></a>

## FMetaHumanPipelineSlotSelection::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelection.h, строка 20 · prototype

```
FMetaHumanPipelineSlotSelection & FMetaHumanPipelineSlotSelection::operator =(const FMetaHumanPipelineSlotSelection &)
```

Явное объявление · строки 20–20

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494822"></a>

## FMetaHumanPipelineSlotSelection::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelection.h, строка 21 · prototype

```
FMetaHumanPipelineSlotSelection & FMetaHumanPipelineSlotSelection::operator =(FMetaHumanPipelineSlotSelection &&)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-494823"></a>

## FMetaHumanPipelineSlotSelection::~FMetaHumanPipelineSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelection.h, строка 22 · prototype

```
FMetaHumanPipelineSlotSelection::~FMetaHumanPipelineSlotSelection()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494824"></a>

## FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelection.h, строка 24 · prototype

```
FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection(FName InSlotName,const FMetaHumanPaletteItemKey & InSelectedItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494444)

<a id="sym-494825"></a>

## FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelection.h, строка 25 · prototype

```
FMetaHumanPipelineSlotSelection::FMetaHumanPipelineSlotSelection(const FMetaHumanPaletteItemPath & InParentItemPath,FName InSlotName,const FMetaHumanPaletteItemKey & InSelectedItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494445)

<a id="sym-494826"></a>

## FMetaHumanPipelineSlotSelection::GetSelectedItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelection.h, строка 42 · prototype

```
FMetaHumanPaletteItemPath FMetaHumanPipelineSlotSelection::GetSelectedItemPath() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494447)

Комментарий исходника

```
Returns the full path to the selected item
```

<a id="sym-494827"></a>

## FMetaHumanPipelineSlotSelectionData::FMetaHumanPipelineSlotSelectionData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelectionData.h, строка 25 · prototype

```
FMetaHumanPipelineSlotSelectionData::FMetaHumanPipelineSlotSelectionData()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494828"></a>

## FMetaHumanPipelineSlotSelectionData::~FMetaHumanPipelineSlotSelectionData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelectionData.h, строка 26 · prototype

```
FMetaHumanPipelineSlotSelectionData::~FMetaHumanPipelineSlotSelectionData()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494829"></a>

## FMetaHumanPipelineSlotSelectionData::FMetaHumanPipelineSlotSelectionData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelectionData.h, строка 27 · prototype

```
FMetaHumanPipelineSlotSelectionData::FMetaHumanPipelineSlotSelectionData(const FMetaHumanPipelineSlotSelectionData &)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-494830"></a>

## FMetaHumanPipelineSlotSelectionData::FMetaHumanPipelineSlotSelectionData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPipelineSlotSelectionData.h, строка 28 · prototype

```
FMetaHumanPipelineSlotSelectionData::FMetaHumanPipelineSlotSelectionData(const FMetaHumanPipelineSlotSelection & InSelection)
```

[Разбор связанной реализации](symbols-0495.md#sym-494448)

<a id="sym-494831"></a>

## FMetaHumanPostAssemblyParameterOutputCollection::Edit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPostAssemblyParameterOutputCollection.h, строка 37 · prototype

```
UE_API FMetaHumanPostAssemblyParameterOutputCollectionEditor FMetaHumanPostAssemblyParameterOutputCollection::Edit()
```

[Разбор связанной реализации](symbols-0495.md#sym-494449)

<a id="sym-494832"></a>

## FMetaHumanPostAssemblyParameterOutputCollection::View

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPostAssemblyParameterOutputCollection.h, строка 38 · prototype

```
UE_API FMetaHumanPostAssemblyParameterOutputCollectionView FMetaHumanPostAssemblyParameterOutputCollection::View() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494450)

<a id="sym-494833"></a>

## FMetaHumanPostAssemblyParameterOutputCollection::PostSerialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanPostAssemblyParameterOutputCollection.h, строка 40 · prototype

```
UE_API void FMetaHumanPostAssemblyParameterOutputCollection::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0495.md#sym-494451)

<a id="sym-494834"></a>

## UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromStruct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanUnpackUtilities.h, строка 28 · prototype

```
UE_API TSet<UObject * > UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromStruct(TNotNull<const UScriptStruct * > StructType,TNotNull<const void * > StructMemory,TNotNull<const UObject * > OwnerObject,bool bRecursive)
```

[Разбор связанной реализации](symbols-0495.md#sym-494459)

Комментарий исходника

```
Returns a set of objects that are referenced from the given USTRUCT instance and have 
OwnerObject as their direct Outer.

This is used to find generated assets that are subobjects of a MetaHuman Collection or Instance.

If bRecursive is true, references from objects (including those not under OwnerObject) will be 
recursively followed until all referenced objects have been found.

If bRecursive is false, only objects referenced from the USTRUCT will be included in the results.

In all cases, only the objects with OwnerObject as their direct Outer will be in the returned set.
```

<a id="sym-494835"></a>

## UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromRoots

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanUnpackUtilities.h, строка 48 · prototype

```
UE_API TSet<UObject * > UE::MetaHuman::UnpackUtilities::GetDirectSubobjectsOfOwnerFromRoots(const TArray<UObject * > & RootObjects,TNotNull<const UObject * > OwnerObject,bool bRecursive)
```

[Разбор связанной реализации](symbols-0495.md#sym-494460)

Комментарий исходника

```
Returns a set of objects that are referenced from the given root objects and have 
OwnerObject as their direct Outer.

This is used to find generated assets that are subobjects of a MetaHuman Collection or Instance.

If bRecursive is true, references from objects (including those not under OwnerObject) will be 
recursively followed until all referenced objects have been found.

If bRecursive is false, only objects referenced from the root objects will be included in the 
results.

In all cases, only the objects with OwnerObject as their direct Outer will be in the returned set.
```

<a id="sym-494836"></a>

## UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromRoots

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanUnpackUtilities.h, строка 60 · prototype

```
UE_API TSet<UObject * > UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromRoots(const TArray<UObject * > & RootObjects,TNotNull<const UObject * > OwnerObject,bool bRecursive)
```

[Разбор связанной реализации](symbols-0495.md#sym-494462)

Комментарий исходника

```
Returns a set of objects that are referenced from the given root objects and are in
OwnerObject's outer chain (i.e. subobjects at any nesting depth).

If bRecursive is true, references from objects (including those not under OwnerObject) will be
recursively followed until all referenced objects have been found.

If bRecursive is false, only objects referenced from the root objects will be included in the
results.
```

<a id="sym-494837"></a>

## UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromStruct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanUnpackUtilities.h, строка 74 · prototype

```
UE_API TSet<UObject * > UE::MetaHuman::UnpackUtilities::GetAllSubobjectsOfOwnerFromStruct(TNotNull<const UScriptStruct * > StructType,TNotNull<const void * > StructMemory,TNotNull<const UObject * > OwnerObject,bool bRecursive)
```

[Разбор связанной реализации](symbols-0495.md#sym-494464)

Комментарий исходника

```
Returns a set of objects that are referenced from the given USTRUCT instance and have
OwnerObject in their outer chain.

If bRecursive is true, references from objects (including those not under OwnerObject) will be
recursively followed until all referenced objects have been found.

If bRecursive is false, only objects referenced from the USTRUCT will be included in the
results.

In all cases, only the objects with OwnerObject in their outer chain will be in the returned set.
```

<a id="sym-494838"></a>

## UE::MetaHuman::UnpackUtilities::MarkUnreferencedSubobjectsAsTransient

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanUnpackUtilities.h, строка 90 · prototype

```
UE_API void UE::MetaHuman::UnpackUtilities::MarkUnreferencedSubobjectsAsTransient(TNotNull<UObject * > OwnerObject)
```

[Разбор связанной реализации](symbols-0495.md#sym-494465)

Комментарий исходника

```
Finds all subobjects of OwnerObject (at any nesting depth) that are not referenced, directly
or indirectly, from OwnerObject itself, and marks them as RF_Transient to prevent them from
being saved.

OwnerObject does not need to be a top level asset. When OwnerObject is itself a subobject of
some larger object (e.g. a UMetaHumanCollection embedded as a subobject of another asset),
this function will still correctly clean up only OwnerObject's own unreferenced subobjects
without touching siblings or parent objects.
```

<a id="sym-494839"></a>

## UE::MetaHuman::UnpackUtilities::TryUnpackObject

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanUnpackUtilities.h, строка 106 · prototype

```
UE_API bool UE::MetaHuman::UnpackUtilities::TryUnpackObject(TNotNull<UObject * > Object,TNotNull<const UObject * > TopLevelAsset,FString & InOutAssetPackageName,TSet<FString> & OutUnpackedAssetPaths)
```

[Разбор связанной реализации](symbols-0495.md#sym-494467)

Комментарий исходника

```
Attempt to move the given object out of TopLevelAsset's package and into its own package as a 
standalone asset.

InOutAssetPackageName must be set to the suggested package name that the new asset will be 
unpacked to. If there is a name conflict, TryUnpackObject will adjust the name to make it 
suitable.

If the function succeeds, InOutAssetPackageName will be set to the name of the actual package
that the asset was unpacked to.

OutUnpackedAssetPaths should be a set shared by all unpacking operations for the same top level
asset, to ensure that different assets don't overwrite each other as they're unpacked.
```

<a id="sym-494840"></a>

## UE::MetaHuman::UnpackUtilities::TryUnpackItemAssetsFromMetaData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanUnpackUtilities.h, строка 118 · prototype

```
UE_API bool UE::MetaHuman::UnpackUtilities::TryUnpackItemAssetsFromMetaData(const FMetaHumanPaletteItemPath & BaseItemPath,FMetaHumanPipelineBuiltDataCollectionMutableView ItemBuiltData,const FString & UnpackFolder,const UMetaHumanCharacterEditorPipeline::FTryUnpackObjectDelegate & TryUnpackObjectDelegate)
```

[Разбор связанной реализации](symbols-0495.md#sym-494468)

Комментарий исходника

```
Uses the metadata from the given item's built data to unpack the item's assets to their 
preferred locations.

TryUnpackObjectDelegate will be called to do the actual unpacking.
```

<a id="sym-494841"></a>

## UMetaHumanWardrobeItem::SetPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanWardrobeItem.h, строка 22 · prototype

```
void UMetaHumanWardrobeItem::SetPipeline(TNotNull<UMetaHumanItemPipeline * > InPipeline)
```

[Разбор связанной реализации](symbols-0495.md#sym-494469)

Комментарий исходника

```
Set the Pipeline for this Wardrobe Item to use.
```

<a id="sym-494842"></a>

## UMetaHumanWardrobeItem::GetEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanWardrobeItem.h, строка 24 · prototype

```
const UMetaHumanItemEditorPipeline * UMetaHumanWardrobeItem::GetEditorPipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494470)

<a id="sym-494843"></a>

## UMetaHumanWardrobeItem::GetPaletteEditorPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanWardrobeItem.h, строка 25 · prototype

```
const UMetaHumanCharacterEditorPipeline * UMetaHumanWardrobeItem::GetPaletteEditorPipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494471)

<a id="sym-494844"></a>

## UMetaHumanWardrobeItem::GetPipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanWardrobeItem.h, строка 28 · prototype

```
TObjectPtr<const UMetaHumanItemPipeline> UMetaHumanWardrobeItem::GetPipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494472)

<a id="sym-494845"></a>

## UMetaHumanWardrobeItem::GetPalettePipeline

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanWardrobeItem.h, строка 29 · prototype

```
const UMetaHumanCharacterPipeline * UMetaHumanWardrobeItem::GetPalettePipeline() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494473)

<a id="sym-494846"></a>

## UMetaHumanWardrobeItem::IsExternal

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanWardrobeItem.h, строка 34 · prototype

```
bool UMetaHumanWardrobeItem::IsExternal() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494474)

Комментарий исходника

```
Returns true if this Wardrobe Item is its own asset, false if it's a subobject of a Palette.
```

<a id="sym-494847"></a>

## UMetaHumanWardrobeItem::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPalette/Public/MetaHumanWardrobeItem.h, строка 38 · prototype

```
void UMetaHumanWardrobeItem::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0495.md#sym-494475)

<a id="sym-494848"></a>

## UAssetDefinition_MetaHumanCollection::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.cpp, строка 18 · function

```
FText UAssetDefinition_MetaHumanCollection::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MetaHumanCollectionDisplayName", "MetaHuman Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("MetaHumanCollectionDisplayName", "MetaHuman Collection")
```

<a id="sym-494849"></a>

## UAssetDefinition_MetaHumanCollection::GetAssetColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.cpp, строка 23 · function

```
FLinearColor UAssetDefinition_MetaHumanCollection::GetAssetColor() const
```

AST · строки 23–26

```
25 Возвращает FColor::Orange
```

<a id="sym-494850"></a>

## UAssetDefinition_MetaHumanCollection::GetAssetClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.cpp, строка 28 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanCollection::GetAssetClass() const
```

Возвращает результат UMetaHumanCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает UMetaHumanCollection::StaticClass()
```

<a id="sym-494851"></a>

## UAssetDefinition_MetaHumanCollection::GetAssetCategories

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.cpp, строка 33 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanCollection::GetAssetCategories() const
```

AST · строки 33–37

```
35 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath{ LOCTEXT("MetaHumanAssetCategoryPath", "MetaHuman") } };
36 Возвращает Categories
```

<a id="sym-494852"></a>

## UAssetDefinition_MetaHumanCollection::OpenAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.cpp, строка 39 · function

```
EAssetCommandResult UAssetDefinition_MetaHumanCollection::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 39–55

```
41 Объявляет — EAssetCommandResult HandleResult = EAssetCommandResult::Unhandled;
43 Перебор — for (UMetaHumanCollection* Collection : InOpenArgs.LoadObjects<UMetaHumanCollection>())
45   Объявляет — UMetaHumanCharacterPaletteAssetEditor* PaletteEditor = NewObject<UMetaHumanCharacterPaletteAssetEditor>(GetTransientPackage(), NAME_None, RF_Transient);
46   Вызывает PaletteEditor->SetObjectToEdit(Collection)
47   Вызывает PaletteEditor->Initialize()
49   Вызывает UE::MetaHuman::Analytics::RecordOpenCollectionEditorEvent(Collection)
51   Записывает в HandleResult значение EAssetCommandResult::Handled
54 Возвращает HandleResult
```

<a id="sym-494853"></a>

## MenuExtension_MetaHumanCollection::ExecuteNewInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.cpp, строка 60 · function

```
void MenuExtension_MetaHumanCollection::ExecuteNewInstance(const FToolMenuContext & InContext)
```

AST · строки 60–105

```
62 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
63 Вызывает check(Context)
65 Объявляет — const FString DefaultSuffix = TEXT("_Instance");
66 Объявляет — TArray<UObject*> ObjectsToSync;
68 Перебор — for (UMetaHumanCollection* Collection : Context->LoadSelectedObjects<UMetaHumanCollection>())
71   Объявляет — FString Name;
72   Объявляет — FString PackageName;
75   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
76   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Collection->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
79   Объявляет — UPackage* Pkg = CreatePackage(*PackageName);
80   Если (Pkg)
82     Объявляет — UMetaHumanInstance* Instance = NewObject<UMetaHumanInstance>(Pkg, FName(*Name), RF_Public | RF_Standalone);
84     Если (Instance)
86       Вызывает Pkg->MarkPackageDirty()
88       Вызывает Instance->SetMetaHumanCollection(Collection)
89       Вызывает FAssetRegistryModule::AssetCreated(Instance)
91       Вызывает UE::MetaHuman::Analytics::RecordCreateInstanceEvent(Collection, Instance)
93       Вызывает ObjectsToSync.Add(Instance)
98 Если (ObjectsToSync.Num() > 0)
100   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
101   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync, /*bAllowLockedBrowsers=*/true)
103   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ObjectsToSync[0])
```

<a id="sym-494854"></a>

## MenuExtension_MetaHumanCollection::ExecuteUnpackAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.cpp, строка 107 · function

```
void MenuExtension_MetaHumanCollection::ExecuteUnpackAssets(const FToolMenuContext & InContext)
```

AST · строки 107–116

```
109 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
110 Вызывает check(Context)
112 Перебор — for (UMetaHumanCollection* Collection : Context->LoadSelectedObjects<UMetaHumanCollection>())
114   Вызывает Collection->UnpackAssets()
```

<a id="sym-494855"></a>

## MenuExtension_MetaHumanCollection::__anon7610922d0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.cpp, строка 120 · function

```
MenuExtension_MetaHumanCollection::__anon7610922d0102
```

Лямбда AST · строки 120–154

```
119 Захват лямбды — []
121 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda( []() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMetaHumanCollection::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { // New instance { const TAttribute<FText> Label = LOCTEXT("ContextMenu_NewInstance", "Create New Instance"); const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_NewInstanceTooltip", "Creates a new MetaHuman Instance from this Collection"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewInstance); InSection.AddMenuEntry("MetaHumanCollection_ExecuteNewInstance", Label, ToolTip, Icon, UIAction); } // Unpack assets { const TAttribute<FText> Label = LOCTEXT("ContextMenu_UnpackAssets", "Unpack Assets"); const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_UnpackAssetsTooltip", "Unpacks the built assets stored inside this Collection"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteUnpackAssets); InSection.AddMenuEntry("MetaHumanCollection_ExecuteUnpackAssets", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-494856"></a>

## MenuExtension_MetaHumanCollection::__anon7610922d0102::__anon7610922d0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.cpp, строка 123 · function

```
MenuExtension_MetaHumanCollection::__anon7610922d0102::__anon7610922d0202()
```

Лямбда AST · строки 123–153

```
122 Захват лямбды — []
124 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
125 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMetaHumanCollection::StaticClass());
127 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
128 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { // New instance { const TAttribute<FText> Label = LOCTEXT("ContextMenu_NewInstance", "Create New Instance"); const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_NewInstanceTooltip", "Creates a new MetaHuman Instance from this Collection"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewInstance); InSection.AddMenuEntry("MetaHumanCollection_ExecuteNewInstance", Label, ToolTip, Icon, UIAction); } // Unpack assets { const TAttribute<FText> Label = LOCTEXT("ContextMenu_UnpackAssets", "Unpack Assets"); const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_UnpackAssetsTooltip", "Unpacks the built assets stored inside this Collection"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteUnpackAssets); InSection.AddMenuEntry("MetaHumanCollection_ExecuteUnpackAssets", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-494857"></a>

## MenuExtension_MetaHumanCollection::__anon7610922d0102::__anon7610922d0202::__anon7610922d0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.cpp, строка 130 · function

```
MenuExtension_MetaHumanCollection::__anon7610922d0102::__anon7610922d0202::__anon7610922d0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 130–152

```
129 Захват лямбды — []
133 Объявляет — const TAttribute<FText> Label = LOCTEXT("ContextMenu_NewInstance", "Create New Instance");
134 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_NewInstanceTooltip", "Creates a new MetaHuman Instance from this Collection");
135 Объявляет — const FSlateIcon Icon = FSlateIcon();
137 Объявляет — FToolUIAction UIAction;
138 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewInstance)
139 Вызывает InSection.AddMenuEntry("MetaHumanCollection_ExecuteNewInstance", Label, ToolTip, Icon, UIAction)
144 Объявляет — const TAttribute<FText> Label = LOCTEXT("ContextMenu_UnpackAssets", "Unpack Assets");
145 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_UnpackAssetsTooltip", "Unpacks the built assets stored inside this Collection");
146 Объявляет — const FSlateIcon Icon = FSlateIcon();
148 Объявляет — FToolUIAction UIAction;
149 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteUnpackAssets)
150 Вызывает InSection.AddMenuEntry("MetaHumanCollection_ExecuteUnpackAssets", Label, ToolTip, Icon, UIAction)
```

<a id="sym-494858"></a>

## UAssetDefinition_MetaHumanCollection::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.h, строка 16 · prototype

```
FText UAssetDefinition_MetaHumanCollection::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494848)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-494859"></a>

## UAssetDefinition_MetaHumanCollection::GetAssetColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_MetaHumanCollection::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494849)

<a id="sym-494860"></a>

## UAssetDefinition_MetaHumanCollection::GetAssetClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanCollection::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494850)

<a id="sym-494861"></a>

## UAssetDefinition_MetaHumanCollection::GetAssetCategories

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanCollection::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494851)

<a id="sym-494862"></a>

## UAssetDefinition_MetaHumanCollection::OpenAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCollection.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_MetaHumanCollection::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494852)

<a id="sym-494863"></a>

## UAssetDefinition_MetaHumanInstance::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.cpp, строка 20 · function

```
FText UAssetDefinition_MetaHumanInstance::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MetaHumanInstanceDisplayName", "MetaHuman Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("MetaHumanInstanceDisplayName", "MetaHuman Instance")
```

<a id="sym-494864"></a>

## UAssetDefinition_MetaHumanInstance::GetAssetColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.cpp, строка 25 · function

```
FLinearColor UAssetDefinition_MetaHumanInstance::GetAssetColor() const
```

AST · строки 25–28

```
27 Возвращает FColor::Orange
```

<a id="sym-494865"></a>

## UAssetDefinition_MetaHumanInstance::GetAssetClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.cpp, строка 30 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanInstance::GetAssetClass() const
```

Возвращает результат UMetaHumanInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UMetaHumanInstance::StaticClass()
```

<a id="sym-494866"></a>

## UAssetDefinition_MetaHumanInstance::GetAssetCategories

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.cpp, строка 35 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanInstance::GetAssetCategories() const
```

AST · строки 35–39

```
37 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath{ LOCTEXT("MetaHumanAssetCategoryPath", "MetaHuman") } };
38 Возвращает Categories
```

<a id="sym-494867"></a>

## UAssetDefinition_MetaHumanInstance::OpenAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.cpp, строка 41 · function

```
EAssetCommandResult UAssetDefinition_MetaHumanInstance::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 41–60

```
43 Объявляет — EAssetCommandResult HandleResult = EAssetCommandResult::Unhandled;
45 Перебор — for (UMetaHumanInstance* Instance : InOpenArgs.LoadObjects<UMetaHumanInstance>())
47   Если (Instance->GetMetaHumanCollection() != nullptr)
49     Объявляет — UMetaHumanCharacterPaletteAssetEditor* PaletteEditor = NewObject<UMetaHumanCharacterPaletteAssetEditor>(GetTransientPackage(), NAME_None, RF_Transient);
50     Вызывает PaletteEditor->SetObjectToEdit(Instance)
51     Вызывает PaletteEditor->Initialize()
53     Вызывает UE::MetaHuman::Analytics::RecordOpenInstanceEditorEvent(Instance->GetMetaHumanCollection(), Instance)
55     Записывает в HandleResult значение EAssetCommandResult::Handled
59 Возвращает HandleResult
```

<a id="sym-494868"></a>

## MenuExtension_MetaHumanInstance::ExecutePlaceInLevel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.cpp, строка 65 · function

```
void MenuExtension_MetaHumanInstance::ExecutePlaceInLevel(const FToolMenuContext & InContext)
```

AST · строки 65–110

```
67 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
68 Вызывает check(Context)
70 Объявляет — UActorFactory* ActorFactory = GEditor->FindActorFactoryByClass(UMetaHumanInstanceActorFactory::StaticClass());
71 Если (!ActorFactory)
73   Вызывает UE_LOGFMT(LogMetaHumanCharacterPaletteEditor, Error, "Failed to find UMetaHumanInstanceActorFactory")
74   Завершает вызов без значения
77 Объявляет — TArray<UMetaHumanInstance*> Instances = Context->LoadSelectedObjects<UMetaHumanInstance>();
78 Если (Instances.Num() == 0)
81   Завершает вызов без значения
84 Объявляет — const int32 GridWidth = FMath::CeilToInt32(FMath::Sqrt(static_cast<float>(Instances.Num())));
85 Объявляет — const int32 GridDepth = FMath::CeilToInt32(static_cast<float>(Instances.Num()) / static_cast<float>(GridWidth));
86 Объявляет — const float WidthSpacing = 150.0f;
87 Объявляет — const float DepthSpacing = 200.0f;
89 Объявляет — int32 Count = 0;
90 Цикл с условием — while (Instances.Num() > 0)
92   Объявляет — const int32 Index = FMath::RandRange(0, Instances.Num() - 1);
93   Объявляет — const UMetaHumanInstance* Instance = Instances[Index];
99   Объявляет — FVector SpawnLocation;
100   Записывает в SpawnLocation.X значение (Count % GridWidth) * WidthSpacing
101   Записывает в SpawnLocation.Y значение (Count / GridWidth) * DepthSpacing
102   Записывает в SpawnLocation.Z значение 0.0f
104   Объявляет — const FTransform SpawnTransform(SpawnLocation);
105   Вызывает GEditor->UseActorFactory(ActorFactory, FAssetData(Instance), &SpawnTransform)
107   Вызывает Instances.RemoveAtSwap(Index)
108   Операция — Count++
```

<a id="sym-494869"></a>

## MenuExtension_MetaHumanInstance::__anonb3b7b0360102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.cpp, строка 114 · function

```
MenuExtension_MetaHumanInstance::__anonb3b7b0360102
```

Лямбда AST · строки 114–154

```
113 Захват лямбды — []
115 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda( []() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMetaHumanInstance::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { // Place in Level { const TAttribute<FText> Label = LOCTEXT("ContextMenu_PlaceInLevel", "Place in Level"); const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_PlaceInLevelTooltip", "Place the selected MetaHuman Instances in the level"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecutePlaceInLevel); InSection.AddMenuEntry("MetaHumanInstance_ExecutePlaceInLevel", Label, ToolTip, Icon, UIAction); } // Replace Item { const TAttribute<FText> Label = LOCTEXT("ContextMenu_ReplaceItem", "Replace Item..."); const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_ReplaceItemTooltip", "Replace items in the selected MetaHuman Instances"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); check(Context); UE::MetaHuman::OpenReplaceItemDialog(Context->LoadSelectedObjects<UMetaHumanInstance>()); }); InSection.AddMenuEntry("MetaHumanInstance_ExecuteReplaceItem", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-494870"></a>

## MenuExtension_MetaHumanInstance::__anonb3b7b0360102::__anonb3b7b0360202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.cpp, строка 117 · function

```
MenuExtension_MetaHumanInstance::__anonb3b7b0360102::__anonb3b7b0360202()
```

Лямбда AST · строки 117–153

```
116 Захват лямбды — []
118 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
119 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMetaHumanInstance::StaticClass());
121 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
122 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { // Place in Level { const TAttribute<FText> Label = LOCTEXT("ContextMenu_PlaceInLevel", "Place in Level"); const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_PlaceInLevelTooltip", "Place the selected MetaHuman Instances in the level"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecutePlaceInLevel); InSection.AddMenuEntry("MetaHumanInstance_ExecutePlaceInLevel", Label, ToolTip, Icon, UIAction); } // Replace Item { const TAttribute<FText> Label = LOCTEXT("ContextMenu_ReplaceItem", "Replace Item..."); const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_ReplaceItemTooltip", "Replace items in the selected MetaHuman Instances"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); check(Context); UE::MetaHuman::OpenReplaceItemDialog(Context->LoadSelectedObjects<UMetaHumanInstance>()); }); InSection.AddMenuEntry("MetaHumanInstance_ExecuteReplaceItem", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-494871"></a>

## MenuExtension_MetaHumanInstance::__anonb3b7b0360102::__anonb3b7b0360202::__anonb3b7b0360302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.cpp, строка 124 · function

```
MenuExtension_MetaHumanInstance::__anonb3b7b0360102::__anonb3b7b0360202::__anonb3b7b0360302(FToolMenuSection& InSection)
```

Лямбда AST · строки 124–152

```
123 Захват лямбды — []
127 Объявляет — const TAttribute<FText> Label = LOCTEXT("ContextMenu_PlaceInLevel", "Place in Level");
128 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_PlaceInLevelTooltip", "Place the selected MetaHuman Instances in the level");
129 Объявляет — const FSlateIcon Icon = FSlateIcon();
131 Объявляет — FToolUIAction UIAction;
132 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecutePlaceInLevel)
133 Вызывает InSection.AddMenuEntry("MetaHumanInstance_ExecutePlaceInLevel", Label, ToolTip, Icon, UIAction)
138 Объявляет — const TAttribute<FText> Label = LOCTEXT("ContextMenu_ReplaceItem", "Replace Item...");
139 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ContextMenu_ReplaceItemTooltip", "Replace items in the selected MetaHuman Instances");
140 Объявляет — const FSlateIcon Icon = FSlateIcon();
142 Объявляет — FToolUIAction UIAction;
143 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); check(Context); UE::MetaHuman::OpenReplaceItemDialog(Context->LoadSelectedObjects<UMetaHumanInstance>()); })
150 Вызывает InSection.AddMenuEntry("MetaHumanInstance_ExecuteReplaceItem", Label, ToolTip, Icon, UIAction)
```

<a id="sym-494872"></a>

## MenuExtension_MetaHumanInstance::__anonb3b7b0360102::__anonb3b7b0360202::__anonb3b7b0360302::__anonb3b7b0360402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.cpp, строка 145 · function

```
MenuExtension_MetaHumanInstance::__anonb3b7b0360102::__anonb3b7b0360202::__anonb3b7b0360302::__anonb3b7b0360402(const FToolMenuContext& InContext)
```

Лямбда AST · строки 145–149

```
144 Захват лямбды — []
146 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
147 Вызывает check(Context)
148 Вызывает UE::MetaHuman::OpenReplaceItemDialog(Context->LoadSelectedObjects<UMetaHumanInstance>())
```

<a id="sym-494873"></a>

## UAssetDefinition_MetaHumanInstance::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.h, строка 16 · prototype

```
FText UAssetDefinition_MetaHumanInstance::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494863)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-494874"></a>

## UAssetDefinition_MetaHumanInstance::GetAssetColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_MetaHumanInstance::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494864)

<a id="sym-494875"></a>

## UAssetDefinition_MetaHumanInstance::GetAssetClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanInstance::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494865)

<a id="sym-494876"></a>

## UAssetDefinition_MetaHumanInstance::GetAssetCategories

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanInstance::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494866)

<a id="sym-494877"></a>

## UAssetDefinition_MetaHumanInstance::OpenAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanInstance.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_MetaHumanInstance::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494867)

<a id="sym-494878"></a>

## UAssetDefinition_MetaHumanWardrobeItem::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanWardrobeItem.cpp, строка 10 · function

```
FText UAssetDefinition_MetaHumanWardrobeItem::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "WardrobeItemDisplayName", "MetaHuman Wardrobe Item". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("WardrobeItemDisplayName", "MetaHuman Wardrobe Item")
```

<a id="sym-494879"></a>

## UAssetDefinition_MetaHumanWardrobeItem::GetAssetColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanWardrobeItem.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_MetaHumanWardrobeItem::GetAssetColor() const
```

AST · строки 15–18

```
17 Возвращает FColor::Orange
```

<a id="sym-494880"></a>

## UAssetDefinition_MetaHumanWardrobeItem::GetAssetClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanWardrobeItem.cpp, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanWardrobeItem::GetAssetClass() const
```

Возвращает результат UMetaHumanWardrobeItem::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UMetaHumanWardrobeItem::StaticClass()
```

<a id="sym-494881"></a>

## UAssetDefinition_MetaHumanWardrobeItem::GetAssetCategories

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanWardrobeItem.cpp, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanWardrobeItem::GetAssetCategories() const
```

AST · строки 25–31

```
27 Объявляет — static const FAssetCategoryPath Path(LOCTEXT("MetaHumanAssetCategoryPath", "MetaHuman"), LOCTEXT("MetaHumanAdvancedAssetCategoryLabel", "Advanced"), ECategoryMenuType::Section);
28 Объявляет — static const FAssetCategoryPath Categories[] = { Path };
30 Возвращает Categories
```

<a id="sym-494882"></a>

## UAssetDefinition_MetaHumanWardrobeItem::LoadThumbnailInfo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanWardrobeItem.cpp, строка 33 · function

```
UThumbnailInfo * UAssetDefinition_MetaHumanWardrobeItem::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

AST · строки 33–36

```
35 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-494883"></a>

## UAssetDefinition_MetaHumanWardrobeItem::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanWardrobeItem.h, строка 16 · prototype

```
FText UAssetDefinition_MetaHumanWardrobeItem::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494878)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-494884"></a>

## UAssetDefinition_MetaHumanWardrobeItem::GetAssetColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanWardrobeItem.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_MetaHumanWardrobeItem::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494879)

<a id="sym-494885"></a>

## UAssetDefinition_MetaHumanWardrobeItem::GetAssetClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanWardrobeItem.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanWardrobeItem::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494880)

<a id="sym-494886"></a>

## UAssetDefinition_MetaHumanWardrobeItem::GetAssetCategories

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanWardrobeItem.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanWardrobeItem::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0495.md#sym-494881)

<a id="sym-494887"></a>

## UAssetDefinition_MetaHumanWardrobeItem::LoadThumbnailInfo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanWardrobeItem.h, строка 20 · prototype

```
UThumbnailInfo * UAssetDefinition_MetaHumanWardrobeItem::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0495.md#sym-494882)

<a id="sym-494888"></a>

## FCollectionInstanceParametersCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/CollectionInstanceParametersCustomization.cpp, строка 14 · function

```
TSharedRef<IDetailCustomization> FCollectionInstanceParametersCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FCollectionInstanceParametersCustomization>()
```

<a id="sym-494889"></a>

## FCollectionInstanceParametersCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/CollectionInstanceParametersCustomization.cpp, строка 19 · function

```
void FCollectionInstanceParametersCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 19–83

```
21 Объявляет — TArray<TWeakObjectPtr<UObject>> EditedObjects;
22 Вызывает DetailBuilder.GetObjectsBeingCustomized(EditedObjects)
24 Объявляет — UMetaHumanPaletteEditorCollectionInstanceParameters* Wrapper = nullptr;
25 Если (EditedObjects.Num() == 1)
27   Записывает в Wrapper значение Cast<UMetaHumanPaletteEditorCollectionInstanceParameters>(EditedObjects[0].Get())
30 Объявляет — const TSharedRef<IPropertyHandle> ItemsHandle = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UMetaHumanPaletteEditorCollectionInstanceParameters, UMetaHumanPaletteEditorCollectionInstanceParameters_Items));
34 Вызывает DetailBuilder.HideProperty(ItemsHandle)
36 Если (!Wrapper)
38   Завершает вызов без значения
41 Объявляет — const TSharedPtr<IPropertyHandleArray> ItemsArrayHandle = ItemsHandle->AsArray();
42 Если (!ItemsArrayHandle.IsValid())
44   Завершает вызов без значения
47 Объявляет — uint32 NumElements = 0;
48 Вызывает ItemsArrayHandle->GetNumElements(NumElements)
50 Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
52   Если (!Wrapper->UMetaHumanPaletteEditorCollectionInstanceParameters_Items.IsValidIndex(ElementIndex))
54     Переходит к следующей итерации — continue;
57   Объявляет — const FMetaHumanPaletteEditorItemInstanceParameters& Element = Wrapper->UMetaHumanPaletteEditorCollectionInstanceParameters_Items[ElementIndex];
60   Объявляет — const TSharedRef<IPropertyHandle> ElementHandle = ItemsArrayHandle->GetElement(ElementIndex);
61   Объявляет — const TSharedPtr<IPropertyHandle> InstanceParametersHandle = ElementHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FMetaHumanPaletteEditorItemInstanceParameters, InstanceParameters));
64   Если (!InstanceParametersHandle.IsValid())
66     Переходит к следующей итерации — continue;
71   Объявляет — const FName CategoryName(*FString::Printf(TEXT("ItemInstanceParameters_%u"), ElementIndex));
72   Объявляет — const FText CategoryDisplay = !Element.DisplayName.IsEmpty() ? Element.DisplayName : FText::FromString(Element.ItemPath.ToDebugString());
76   Объявляет — IDetailCategoryBuilder& ItemCategory = DetailBuilder.EditCategory( CategoryName, CategoryDisplay, ECategoryPriority::Default);
81   Вызывает ItemCategory.AddProperty(InstanceParametersHandle.ToSharedRef())
```

<a id="sym-494890"></a>

## FCollectionInstanceParametersCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/CollectionInstanceParametersCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FCollectionInstanceParametersCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0495.md#sym-494888)

<a id="sym-494891"></a>

## FCollectionInstanceParametersCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/CollectionInstanceParametersCustomization.h, строка 17 · prototype

```
void FCollectionInstanceParametersCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0495.md#sym-494889)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-494892"></a>

## UE::MetaHuman::Private::AddExternalProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/MetaHumanCharacterPaletteItemWrapperCustomization.cpp, строка 25 · function

```
IDetailPropertyRow * UE::MetaHuman::Private::AddExternalProperty(IDetailCategoryBuilder & Container,const TArray<UObject * > & Objects,FName PropertyName)
```

AST · строки 25–28

```
27 Возвращает Container.AddExternalObjectProperty(Objects, PropertyName, EPropertyLocation::Default, FAddPropertyParams())
```

<a id="sym-494893"></a>

## UE::MetaHuman::Private::AddExternalProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/MetaHumanCharacterPaletteItemWrapperCustomization.cpp, строка 30 · function

```
IDetailPropertyRow * UE::MetaHuman::Private::AddExternalProperty(IDetailGroup & Container,const TArray<UObject * > & Objects,FName PropertyName)
```

AST · строки 30–33

```
32 Возвращает &Container.AddExternalObjectProperty(Objects, PropertyName, EPropertyLocation::Default, FAddPropertyParams())
```

<a id="sym-494894"></a>

## UE::MetaHuman::Private::AddWardrobeItemPropertyRows

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/MetaHumanCharacterPaletteItemWrapperCustomization.cpp, строка 36 · function

```
void UE::MetaHuman::Private::AddWardrobeItemPropertyRows(ContainerT & OutContainer,const TArray<UObject * > & WardrobeItemObjects,TNotNull<const UClass * > WardrobeItemClass,bool bDisableAll,FName PropertyToDisable)
```

AST · строки 36–63

```
43 Цикл — for (TFieldIterator<FProperty> PropertyIt(WardrobeItemClass); PropertyIt; ++PropertyIt)
45   Объявляет — const FProperty* Property = *PropertyIt;
46   Если (!Property || !Property->HasAnyPropertyFlags(CPF_Edit))
48     Переходит к следующей итерации — continue;
51   Объявляет — IDetailPropertyRow* Row = AddExternalProperty(OutContainer, WardrobeItemObjects, Property->GetFName());
52   Если (!Row)
54     Переходит к следующей итерации — continue;
57   Объявляет — const bool bShouldDisable = bDisableAll || (Property->GetFName() == PropertyToDisable);
58   Если (bShouldDisable)
60     Вызывает Row->IsEnabled(false)
```

<a id="sym-494895"></a>

## FMetaHumanCharacterPaletteItemWrapperCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/MetaHumanCharacterPaletteItemWrapperCustomization.cpp, строка 66 · function

```
TSharedRef<IDetailCustomization> FMetaHumanCharacterPaletteItemWrapperCustomization::MakeInstance()
```

AST · строки 66–69

```
68 Возвращает MakeShared<FMetaHumanCharacterPaletteItemWrapperCustomization>()
```

<a id="sym-494896"></a>

## FMetaHumanCharacterPaletteItemWrapperCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/MetaHumanCharacterPaletteItemWrapperCustomization.cpp, строка 71 · function

```
void FMetaHumanCharacterPaletteItemWrapperCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 71–150

```
73 Объявляет — TArray<TWeakObjectPtr<UObject>> EditedObjects;
74 Вызывает DetailBuilder.GetObjectsBeingCustomized(EditedObjects)
76 Объявляет — UMetaHumanCharacterPaletteItemWrapper* Wrapper = nullptr;
77 Если (EditedObjects.Num() == 1)
79   Записывает в Wrapper значение Cast<UMetaHumanCharacterPaletteItemWrapper>(EditedObjects[0].Get())
82 Объявляет — UMetaHumanWardrobeItem* WardrobeItem = Wrapper ? static_cast<UMetaHumanWardrobeItem*>(Wrapper->Item.WardrobeItem) : nullptr;
84 Объявляет — const TSharedRef<IPropertyHandle> WardrobeItemPropertyHandle = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterPaletteItem, WardrobeItem), FMetaHumanCharacterPaletteItem::StaticStruct());
89 Вызывает DetailBuilder.HideProperty(WardrobeItemPropertyHandle)
91 Объявляет — const bool bHasWardrobeItem = (WardrobeItem != nullptr);
92 Объявляет — const bool bIsInternal = bHasWardrobeItem && !WardrobeItem->IsExternal();
95 Объявляет — IDetailCategoryBuilder& WardrobeItemCategory = DetailBuilder.EditCategory( TEXT("Wardrobe Item"), LOCTEXT("WardrobeItemCategory", "Wardrobe Item"), ECategoryPriority::Important);
100 Если (!bHasWardrobeItem)
102   Завершает вызов без значения
105 Объявляет — const TArray<UObject*> WardrobeItemObjects = { WardrobeItem };
106 Объявляет — const FName PrincipalAssetPropertyName = GET_MEMBER_NAME_CHECKED(UMetaHumanWardrobeItem, PrincipalAsset);
109 Объявляет — IDetailGroup& WardrobeItemGroup = WardrobeItemCategory.AddGroup( TEXT("WardrobeItem"), LOCTEXT("WardrobeItemGroup", "Wardrobe Item"), /*bInStartExpanded=*/ false);
114 Если (bIsInternal)
119   Операция — WardrobeItemGroup.HeaderRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("InternalWardrobeItemHeader", "Internal Wardrobe Item")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
128   Вызывает UE::MetaHuman::Private::AddWardrobeItemPropertyRows( WardrobeItemGroup, WardrobeItemObjects, UMetaHumanWardrobeItem::StaticClass(), /*bDisableAll=*/ false, /*PropertyToDisable=*/ PrincipalAssetPropertyName)
135 Иначе
141   Вызывает WardrobeItemGroup.HeaderProperty(WardrobeItemPropertyHandle)
143   Вызывает UE::MetaHuman::Private::AddWardrobeItemPropertyRows( WardrobeItemGroup, WardrobeItemObjects, UMetaHumanWardrobeItem::StaticClass(), /*bDisableAll=*/ true, /*PropertyToDisable=*/ NAME_None)
```

<a id="sym-494897"></a>

## FMetaHumanCharacterPaletteItemWrapperCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/MetaHumanCharacterPaletteItemWrapperCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanCharacterPaletteItemWrapperCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0495.md#sym-494895)

<a id="sym-494898"></a>

## FMetaHumanCharacterPaletteItemWrapperCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/Customizations/MetaHumanCharacterPaletteItemWrapperCustomization.h, строка 17 · prototype

```
void FMetaHumanCharacterPaletteItemWrapperCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0495.md#sym-494896)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-494899"></a>

## UE::MetaHuman::Analytics::Private::AnonymizeString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 23 · function

```
FString UE::MetaHuman::Analytics::Private::AnonymizeString(const FString & String)
```

AST · строки 23–29

```
25 Объявляет — FSHA1 Sha1;
26 Вызывает Sha1.UpdateWithString(*String, String.Len())
27 Объявляет — const FSHAHash HashedName = Sha1.Finalize();
28 Возвращает HashedName.ToString()
```

<a id="sym-494900"></a>

## UE::MetaHuman::Analytics::Private::AnonymizeName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 31 · function

```
FString UE::MetaHuman::Analytics::Private::AnonymizeName(const FName & Name)
```

AST · строки 31–34

```
33 Возвращает AnonymizeString(Name.ToString())
```

<a id="sym-494901"></a>

## UE::MetaHuman::Analytics::Private::MakeAnonymizedAssetId

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 36 · function

```
FString UE::MetaHuman::Analytics::Private::MakeAnonymizedAssetId(const UObject * InAsset)
```

AST · строки 36–43

```
38 Объявляет — FPrimaryAssetId PrimaryAssetId(*InAsset->GetPathName(), InAsset->GetFName());
39 Объявляет — const FString PrimaryAssetIdStr = PrimaryAssetId.PrimaryAssetType.GetName().ToString() / PrimaryAssetId.PrimaryAssetName.ToString();
40 Объявляет — const UGeneralProjectSettings* GeneralProjectSettings = GetDefault<UGeneralProjectSettings>();
41 Объявляет — const FString ProjectInfoStr = GeneralProjectSettings->ProjectID.ToString();
42 Возвращает AnonymizeString(ProjectInfoStr / PrimaryAssetIdStr)
```

<a id="sym-494902"></a>

## UE::MetaHuman::Analytics::Private::StartRecordEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 45 · function

```
void UE::MetaHuman::Analytics::Private::StartRecordEvent(TArray<FAnalyticsEventAttribute> & EventAttributes,const UMetaHumanCollection * InCollection)
```

AST · строки 45–48

```
47 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("CollectionId"), MakeAnonymizedAssetId(InCollection)))
```

<a id="sym-494903"></a>

## UE::MetaHuman::Analytics::Private::AddInstanceIdAttribute

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 50 · function

```
void UE::MetaHuman::Analytics::Private::AddInstanceIdAttribute(TArray<FAnalyticsEventAttribute> & EventAttributes,const UMetaHumanInstance * InInstance)
```

AST · строки 50–53

```
52 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("InstanceId"), MakeAnonymizedAssetId(InInstance)))
```

<a id="sym-494904"></a>

## UE::MetaHuman::Analytics::Private::FinishRecordEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 55 · function

```
void UE::MetaHuman::Analytics::Private::FinishRecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & EventAttributes)
```

AST · строки 55–60

```
57 Вызывает check(FEngineAnalytics::IsAvailable())
58 Объявляет — const FString FullEventName = EventNamePrefix + EventName;
59 Вызывает FEngineAnalytics::GetProvider().RecordEvent(FullEventName, EventAttributes)
```

<a id="sym-494905"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 94 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(CreateCollection,CreateCollection)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-494906"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 95 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(OpenCollectionEditor,OpenCollectionEditor)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-494907"></a>

## UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 97 · function

```
UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT(CreateInstance,CreateInstance,TNotNull<const UMetaHumanInstance * > InInstance)
```

Передаёт управление AddInstanceIdAttribute с аргументами EventAttributes, InInstance. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает AddInstanceIdAttribute(EventAttributes, InInstance)
```

<a id="sym-494908"></a>

## UE::MetaHuman::Analytics::END_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 101 · prototype

```
UE::MetaHuman::Analytics::END_RECORD_EVENT()
```

[Одноимённые определения макроса](macros.md#macro-504)

<a id="sym-494909"></a>

## UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 103 · function

```
UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT(OpenInstanceEditor,OpenInstanceEditor,TNotNull<const UMetaHumanInstance * > InInstance)
```

Передаёт управление AddInstanceIdAttribute с аргументами EventAttributes, InInstance. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает AddInstanceIdAttribute(EventAttributes, InInstance)
```

<a id="sym-494910"></a>

## UE::MetaHuman::Analytics::END_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 107 · prototype

```
UE::MetaHuman::Analytics::END_RECORD_EVENT()
```

[Одноимённые определения макроса](macros.md#macro-504)

<a id="sym-494911"></a>

## UE::MetaHuman::Analytics::RecordBuildCollectionEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 109 · function

```
void UE::MetaHuman::Analytics::RecordBuildCollectionEvent(TNotNull<const UMetaHumanCollection * > InCollection)
```

AST · строки 109–131

```
112 Объявляет — const UMetaHumanCollectionPipeline* Pipeline = InCollection->GetPipeline();
113 Если (Pipeline == nullptr)
115   Завершает вызов без значения
118 Вызывает EVENT_BEGIN_BODY(BuildCollection)
120 Объявляет — const UClass* PipelineClass = Pipeline->GetClass();
121 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("PipelineID"), AnonymizeString(PipelineClass->GetPathName())))
123 Если (const UClass* PipelineParentClass = PipelineClass->GetSuperClass())
125   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("PipelineParentID"), AnonymizeString(PipelineParentClass->GetPathName())))
128 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TotalItems"), InCollection->GetItems().Num()))
130 Вызывает EVENT_END_BODY()
```

<a id="sym-494912"></a>

## UE::MetaHuman::Analytics::RecordDropItemsOnCollectionEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.cpp, строка 133 · function

```
void UE::MetaHuman::Analytics::RecordDropItemsOnCollectionEvent(TNotNull<const UMetaHumanCollection * > InCollection,FName InTargetSlotName,int32 InNumItemsAdded,const FAssetData & InSampleAsset,const UMetaHumanWardrobeItem * InSampleWardrobeItem)
```

AST · строки 133–168

```
140 Вызывает EVENT_BEGIN_BODY(DropItemsOnCollection)
142 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("NumItemsAdded"), InNumItemsAdded))
143 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TotalItems"), InCollection->GetItems().Num()))
144 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SlotName"), AnonymizeName(InTargetSlotName)))
147 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SampleAssetID"), AnonymizeString(InSampleAsset.GetSoftObjectPath().ToString())))
148 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SampleAssetClassID"), AnonymizeString(InSampleAsset.AssetClassPath.ToString())))
150 Объявляет — const bool bIsExternalWardrobeItem = InSampleWardrobeItem != nullptr;
151 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SampleAssetIsExternalWardrobeItem"), bIsExternalWardrobeItem))
153 Если (bIsExternalWardrobeItem)
155   Если (const UMetaHumanItemPipeline* WardrobeItemPipeline = InSampleWardrobeItem->GetPipeline())
157     Объявляет — const UClass* PipelineClass = WardrobeItemPipeline->GetClass();
158     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SampleWardrobeItemPipelineID"), AnonymizeString(PipelineClass->GetPathName())))
160     Если (const UClass* PipelineParentClass = PipelineClass->GetSuperClass())
162       Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SampleWardrobeItemPipelineParentID"), AnonymizeString(PipelineParentClass->GetPathName())))
167 Вызывает EVENT_END_BODY()
```

<a id="sym-494913"></a>

## UE::MetaHuman::Analytics::RecordCreateCollectionEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.h, строка 16 · prototype

```
void UE::MetaHuman::Analytics::RecordCreateCollectionEvent(TNotNull<const UMetaHumanCollection * > InCollection)
```

Комментарий исходника

```
Recorded when a new MetaHuman Collection asset is created
```

<a id="sym-494914"></a>

## UE::MetaHuman::Analytics::RecordCreateInstanceEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.h, строка 19 · prototype

```
void UE::MetaHuman::Analytics::RecordCreateInstanceEvent(TNotNull<const UMetaHumanCollection * > InCollection,TNotNull<const UMetaHumanInstance * > InInstance)
```

Комментарий исходника

```
Recorded when a new MetaHuman Instance asset is created
```

<a id="sym-494915"></a>

## UE::MetaHuman::Analytics::RecordBuildCollectionEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.h, строка 22 · prototype

```
void UE::MetaHuman::Analytics::RecordBuildCollectionEvent(TNotNull<const UMetaHumanCollection * > InCollection)
```

[Разбор связанной реализации](symbols-0495.md#sym-494911)

Комментарий исходника

```
Recorded when a Collection is built via the Collection editor's Apply / Rebuild buttons
```

<a id="sym-494916"></a>

## UE::MetaHuman::Analytics::RecordOpenCollectionEditorEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.h, строка 25 · prototype

```
void UE::MetaHuman::Analytics::RecordOpenCollectionEditorEvent(TNotNull<const UMetaHumanCollection * > InCollection)
```

Комментарий исходника

```
Recorded when a Collection asset is opened for editing
```

<a id="sym-494917"></a>

## UE::MetaHuman::Analytics::RecordOpenInstanceEditorEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.h, строка 28 · prototype

```
void UE::MetaHuman::Analytics::RecordOpenInstanceEditorEvent(TNotNull<const UMetaHumanCollection * > InCollection,TNotNull<const UMetaHumanInstance * > InInstance)
```

Комментарий исходника

```
Recorded when an Instance asset is opened for editing
```

<a id="sym-494918"></a>

## UE::MetaHuman::Analytics::RecordDropItemsOnCollectionEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorAnalytics.h, строка 41 · prototype

```
void UE::MetaHuman::Analytics::RecordDropItemsOnCollectionEvent(TNotNull<const UMetaHumanCollection * > InCollection,FName InTargetSlotName,int32 InNumItemsAdded,const FAssetData & InSampleAsset,const UMetaHumanWardrobeItem * InSampleWardrobeItem)
```

[Разбор связанной реализации](symbols-0495.md#sym-494912)

Комментарий исходника

```
Recorded when one or more items have been successfully added to a Collection via a drop zone.

@param InCollection           The Collection that received the dropped items.
@param InTargetSlotName       The slot the items were added to.
@param InNumItemsAdded        The number of assets that were successfully added in this drop.
@param InSampleAsset          One representative asset from the drop. For external Wardrobe
                              Items, this is the principal asset the item wraps.
@param InSampleWardrobeItem   The loaded Wardrobe Item if the first successful drop was an
                              external Wardrobe Item asset, otherwise null.
```

<a id="sym-494919"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanCharacterPaletteEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-494920"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorModule.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanCharacterPaletteEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-494921"></a>

## FMetaHumanCharacterPaletteEditorModule::GetChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorModule.cpp, строка 20 · function

```
FMetaHumanCharacterPaletteEditorModule & FMetaHumanCharacterPaletteEditorModule::GetChecked()
```

Границы Ctags · строки 20–23

```
22 Возвращает FModuleManager::GetModuleChecked<FMetaHumanCharacterPaletteEditorModule>(UE_MODULE_NAME)
```

<a id="sym-494922"></a>

## FMetaHumanCharacterPaletteEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorModule.cpp, строка 25 · function

```
void FMetaHumanCharacterPaletteEditorModule::StartupModule()
```

AST · строки 25–40

```
27 Вызывает FMetaHumanCharacterPaletteEditorCommands::Register()
29 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
30 Вызывает MessageLogModule.RegisterLogListing(UE::MetaHuman::MessageLogName, LOCTEXT("MessageLogChannelName", "MetaHuman"))
32 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
33 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UMetaHumanCharacterPaletteItemWrapper::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanCharacterPaletteItemWrapperCustomization::MakeInstance))
37 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UMetaHumanPaletteEditorCollectionInstanceParameters::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCollectionInstanceParametersCustomization::MakeInstance))
```

<a id="sym-494923"></a>

## FMetaHumanCharacterPaletteEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorModule.cpp, строка 42 · function

```
void FMetaHumanCharacterPaletteEditorModule::ShutdownModule()
```

AST · строки 42–54

```
44 Вызывает FMetaHumanCharacterPaletteEditorCommands::Unregister()
46 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
48   Вызывает PropertyEditorModule->UnregisterCustomClassLayout( UMetaHumanCharacterPaletteItemWrapper::StaticClass()->GetFName())
51   Вызывает PropertyEditorModule->UnregisterCustomClassLayout( UMetaHumanPaletteEditorCollectionInstanceParameters::StaticClass()->GetFName())
```

<a id="sym-494924"></a>

## IMPLEMENT_MODULE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteEditorModule.cpp, строка 56 · prototype

```
IMPLEMENT_MODULE(FMetaHumanCharacterPaletteEditorModule,MetaHumanCharacterPaletteEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-494925"></a>

## UE::MetaHuman::PaletteUnpackHelpers::CopyMaterialParametersIfNeeded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteUnpackHelpers.cpp, строка 10 · function

```
void UE::MetaHuman::PaletteUnpackHelpers::CopyMaterialParametersIfNeeded(EMaterialParameterType InParamType,TNotNull<const UMaterialInterface * > InSourceMaterial,TNotNull<UMaterialInstanceConstant * > InTargetMaterial)
```

AST · строки 10–55

```
16 Объявляет — TMap<FMaterialParameterInfo, FMaterialParameterMetadata> SourceParams;
17 Вызывает InSourceMaterial->GetAllParametersOfType(InParamType, SourceParams)
19 Объявляет — TMap<FMaterialParameterInfo, FMaterialParameterMetadata> TargetParams;
20 Вызывает InTargetMaterial->GetAllParametersOfType(InParamType, TargetParams)
22 Перебор — for (const TPair<FMaterialParameterInfo, FMaterialParameterMetadata>& SourceParamPair : SourceParams)
24   Объявляет — const FMaterialParameterInfo& SourceParamInfo = SourceParamPair.Key;
25   Объявляет — const FMaterialParameterMetadata& SourceParam = SourceParamPair.Value;
27   Если (const FMaterialParameterMetadata* TargetParam = TargetParams.Find(SourceParamInfo))
29     Если (SourceParam.Value != TargetParam->Value)
31       Выбор ветви — switch (InParamType)
33         Ветка EMaterialParameterType::Scalar
34           Вызывает InTargetMaterial->SetScalarParameterValueEditorOnly(SourceParamInfo, SourceParam.Value.AsScalar())
35           Выходит из ближайшего цикла или switch — break;
37         Ветка EMaterialParameterType::Vector
38           Вызывает InTargetMaterial->SetVectorParameterValueEditorOnly(SourceParamInfo, SourceParam.Value.AsLinearColor())
39           Выходит из ближайшего цикла или switch — break;
41         Ветка EMaterialParameterType::Texture
42           Вызывает InTargetMaterial->SetTextureParameterValueEditorOnly(SourceParamInfo, SourceParam.Value.Texture)
43           Выходит из ближайшего цикла или switch — break;
45         Ветка EMaterialParameterType::StaticSwitch
46           Вызывает InTargetMaterial->SetStaticSwitchParameterValueEditorOnly(SourceParamInfo, SourceParam.Value.AsStaticSwitch())
47           Выходит из ближайшего цикла или switch — break;
49         Ветка default
50           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-494926"></a>

## UE::MetaHuman::PaletteUnpackHelpers::CreateMaterialInstanceCopy

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCharacterPaletteUnpackHelpers.cpp, строка 57 · function

```
UMaterialInstanceConstant * UE::MetaHuman::PaletteUnpackHelpers::CreateMaterialInstanceCopy(TNotNull<const UMaterialInstance * > InMaterialInstance,TNotNull<UObject * > InOuter)
```

AST · строки 57–88

```
59 Вызывает check(InMaterialInstance->Parent)
61 Объявляет — const FString MaterialName = InMaterialInstance->GetName();
63 Объявляет — constexpr FStringView PrefixMID = TEXTVIEW("MID_");
64 Объявляет — constexpr FStringView PrefixMIC = TEXTVIEW("MIC_");
66 Объявляет — FName MaterialConstantName;
68 Если (MaterialName.StartsWith(PrefixMID, ESearchCase::CaseSensitive))
70   Записывает в MaterialConstantName значение FName{ PrefixMIC + InMaterialInstance->GetName().RightChop(PrefixMID.Len()) }
72 Иначе
74   Записывает в MaterialConstantName значение MakeUniqueObjectName(InOuter, InMaterialInstance->GetClass(), InMaterialInstance->GetFName())
77 Объявляет — UMaterialInstanceConstant* MaterialInstanceConstant = NewObject<UMaterialInstanceConstant>(InOuter, FName{ MaterialConstantName });
78 Вызывает MaterialInstanceConstant->SetParentEditorOnly(InMaterialInstance->Parent)
80 Вызывает CopyMaterialParametersIfNeeded(EMaterialParameterType::Scalar, InMaterialInstance, MaterialInstanceConstant)
81 Вызывает CopyMaterialParametersIfNeeded(EMaterialParameterType::Vector, InMaterialInstance, MaterialInstanceConstant)
82 Вызывает CopyMaterialParametersIfNeeded(EMaterialParameterType::Texture, InMaterialInstance, MaterialInstanceConstant)
83 Вызывает CopyMaterialParametersIfNeeded(EMaterialParameterType::StaticSwitch, InMaterialInstance, MaterialInstanceConstant)
85 Вызывает MaterialInstanceConstant->PostEditChange()
87 Возвращает MaterialInstanceConstant
```

<a id="sym-494927"></a>

## UMetaHumanCollectionFactory::UMetaHumanCollectionFactory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCollectionFactory.cpp, строка 10 · function

```
UMetaHumanCollectionFactory::UMetaHumanCollectionFactory()
```

AST · строки 10–15

```
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
14 Записывает в SupportedClass значение UMetaHumanCollection::StaticClass()
```

<a id="sym-494928"></a>

## UMetaHumanCollectionFactory::FactoryCreateNew

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCollectionFactory.cpp, строка 17 · function

```
UObject * UMetaHumanCollectionFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 17–24

```
19 Объявляет — UMetaHumanCollection* NewCollection = NewObject<UMetaHumanCollection>(InParent, InClass, InName, InFlags | RF_Transactional);
21 Вызывает UE::MetaHuman::Analytics::RecordCreateCollectionEvent(NewCollection)
23 Возвращает NewCollection
```

<a id="sym-494929"></a>

## UMetaHumanCollectionFactory::GetToolTip

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanCollectionFactory.cpp, строка 26 · function

```
FText UMetaHumanCollectionFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "MetaHumanCollectionFactory_ToolTip", "MetaHuman Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("MetaHumanCollectionFactory_ToolTip", "MetaHuman Collection")
```

<a id="sym-494930"></a>

## UMetaHumanInstanceActorFactory::UMetaHumanInstanceActorFactory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanInstanceActorFactory.cpp, строка 15 · function

```
UMetaHumanInstanceActorFactory::UMetaHumanInstanceActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в DisplayName значение LOCTEXT("MetaHumanInstanceDisplayName", "MetaHuman Instance")
```

<a id="sym-494931"></a>

## UMetaHumanInstanceActorFactory::GetDefaultActorClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanInstanceActorFactory.cpp, строка 21 · function

```
UClass * UMetaHumanInstanceActorFactory::GetDefaultActorClass(const FAssetData & AssetData)
```

AST · строки 21–38

```
23 Объявляет — UMetaHumanCollection* Collection = nullptr;
24 Если (UMetaHumanInstance* CharacterInstance = Cast<UMetaHumanInstance>(AssetData.GetAsset()))
26   Записывает в Collection значение CharacterInstance->GetMetaHumanCollection()
29 Если (Collection && Collection->GetPipeline())
32   Возвращает Collection->GetPipeline()->GetActorClass()
34 Иначе
36   Возвращает nullptr
```

<a id="sym-494932"></a>

## UMetaHumanInstanceActorFactory::PostSpawnActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanInstanceActorFactory.cpp, строка 40 · function

```
void UMetaHumanInstanceActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST с фрагментами · строки 40–55

```
42 Вызывает Super::PostSpawnActor(Asset, NewActor)
44 Вызывает check(NewActor->Implements<UMetaHumanCharacterActorInterface>())
47 Объявляет — UMetaHumanInstance* CharacterInstance = CastChecked<UMetaHumanInstance>(Asset);
49 Вызывает IMetaHumanCharacterActorInterface::Execute_SetMetaHumanInstance(NewActor, CharacterInstance)
50 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Old name for SetMetaHumanInstance IMetaHumanCharacterActorInterface::Execute_SetCharacterInstance(NewActor, CharacterInstance);
53 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-494933"></a>

## UMetaHumanInstanceActorFactory::GetAssetFromActorInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanInstanceActorFactory.cpp, строка 57 · function

```
UObject * UMetaHumanInstanceActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–61

```
60 Возвращает nullptr
```

<a id="sym-494934"></a>

## UMetaHumanInstanceActorFactory::CanCreateActorFrom

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanInstanceActorFactory.cpp, строка 63 · function

```
bool UMetaHumanInstanceActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 63–101

```
65 Если (!AssetData.IsValid())
67   Возвращает false
70 Объявляет — UMetaHumanCollection* Collection = nullptr;
71 Если (UMetaHumanInstance* CharacterInstance = Cast<UMetaHumanInstance>(AssetData.GetAsset()))
73   Записывает в Collection значение CharacterInstance->GetMetaHumanCollection()
76 Если (!Collection)
78   Записывает в OutErrorMsg значение LOCTEXT("NoValidAsset", "A valid MetaHuman Instance must be specified")
79   Возвращает false
82 Если (!Collection->GetPipeline())
84   Записывает в OutErrorMsg значение LOCTEXT("NoValidPipeline", "The MetaHuman Collection doesn't have an associated Character Pipeline")
85   Возвращает false
88 Если (!Collection->GetPipeline()->GetActorClass())
90   Записывает в OutErrorMsg значение LOCTEXT("NoActor", "The Character Pipeline doesn't specify a type of actor to spawn")
91   Возвращает false
94 Если (!Collection->GetPipeline()->GetActorClass()->ImplementsInterface(UMetaHumanCharacterActorInterface::StaticClass()))
96   Записывает в OutErrorMsg значение LOCTEXT("NoActorInterface", "The Character Pipeline's actor doesn't implement IMetaHumanCharacterActorInterface")
97   Возвращает false
100 Возвращает true
```

<a id="sym-494935"></a>

## UMetaHumanInstanceActorFactory::GetDefaultActorClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanInstanceActorFactory.h, строка 24 · prototype

```
UClass * UMetaHumanInstanceActorFactory::GetDefaultActorClass(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0495.md#sym-494931)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-494936"></a>

## UMetaHumanInstanceActorFactory::PostSpawnActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanInstanceActorFactory.h, строка 25 · prototype

```
void UMetaHumanInstanceActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0495.md#sym-494932)

<a id="sym-494937"></a>

## UMetaHumanInstanceActorFactory::GetAssetFromActorInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanInstanceActorFactory.h, строка 26 · prototype

```
UObject * UMetaHumanInstanceActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0495.md#sym-494933)

<a id="sym-494938"></a>

## UMetaHumanInstanceActorFactory::CanCreateActorFrom

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanInstanceActorFactory.h, строка 27 · prototype

```
bool UMetaHumanInstanceActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0495.md#sym-494934)

<a id="sym-494939"></a>

## UMetaHumanWardrobeItemFactory::UMetaHumanWardrobeItemFactory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanWardrobeItemFactory.cpp, строка 9 · function

```
UMetaHumanWardrobeItemFactory::UMetaHumanWardrobeItemFactory()
```

AST · строки 9–14

```
11 Записывает в bCreateNew значение true
12 Записывает в bEditAfterNew значение true
13 Записывает в SupportedClass значение UMetaHumanWardrobeItem::StaticClass()
```

<a id="sym-494940"></a>

## UMetaHumanWardrobeItemFactory::FactoryCreateNew

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanWardrobeItemFactory.cpp, строка 16 · function

```
UObject * UMetaHumanWardrobeItemFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–21

```
18 Объявляет — UMetaHumanWardrobeItem* NewWardrobeItem = NewObject<UMetaHumanWardrobeItem>(InParent, InClass, InName, InFlags | RF_Transactional);
20 Возвращает NewWardrobeItem
```

<a id="sym-494941"></a>

## UMetaHumanWardrobeItemFactory::GetToolTip

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/MetaHumanWardrobeItemFactory.cpp, строка 23 · function

```
FText UMetaHumanWardrobeItemFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "MetaHumanWardrobeItemFactory_ToolTip", "MetaHuman Wardrobe Item". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("MetaHumanWardrobeItemFactory_ToolTip", "MetaHuman Wardrobe Item")
```

<a id="sym-494942"></a>

## UMetaHumanCharacterPaletteAssetEditor::GetObjectsToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.cpp, строка 8 · function

```
void UMetaHumanCharacterPaletteAssetEditor::GetObjectsToEdit(TArray<UObject * > & OutObjectsToEdit)
```

AST · строки 8–18

```
10 Если (bIsCollectionEditable)
12   Вызывает OutObjectsToEdit.Add(Collection)
14 Иначе
16   Вызывает OutObjectsToEdit.Add(Instance)
```

<a id="sym-494943"></a>

## UMetaHumanCharacterPaletteAssetEditor::CreateToolkit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.cpp, строка 20 · function

```
TSharedPtr<FBaseAssetToolkit> UMetaHumanCharacterPaletteAssetEditor::CreateToolkit()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FMetaHumanCharacterPaletteEditorToolkit>(this)
```

<a id="sym-494944"></a>

## UMetaHumanCharacterPaletteAssetEditor::SetObjectToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.cpp, строка 25 · function

```
void UMetaHumanCharacterPaletteAssetEditor::SetObjectToEdit(UMetaHumanCollection * InObject)
```

AST · строки 25–33

```
27 Вызывает check(InObject)
29 Записывает в Collection значение InObject
30 Записывает в Instance значение Collection->GetMutableDefaultInstance()
32 Записывает в bIsCollectionEditable значение true
```

<a id="sym-494945"></a>

## UMetaHumanCharacterPaletteAssetEditor::SetObjectToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.cpp, строка 35 · function

```
void UMetaHumanCharacterPaletteAssetEditor::SetObjectToEdit(UMetaHumanInstance * InObject)
```

AST · строки 35–46

```
37 Вызывает check(InObject)
39 Записывает в Instance значение InObject
40 Записывает в Collection значение Instance->GetMetaHumanCollection()
43 Вызывает check(Collection)
45 Записывает в bIsCollectionEditable значение false
```

<a id="sym-494946"></a>

## UMetaHumanCharacterPaletteAssetEditor::GetObjectsToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.h, строка 23 · prototype

```
void UMetaHumanCharacterPaletteAssetEditor::GetObjectsToEdit(TArray<UObject * > & OutObjectsToEdit)
```

[Разбор связанной реализации](symbols-0495.md#sym-494942)

Комментарий исходника

```
Begin UAssetEditor Interface
```

<a id="sym-494947"></a>

## UMetaHumanCharacterPaletteAssetEditor::CreateToolkit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.h, строка 24 · prototype

```
TSharedPtr<FBaseAssetToolkit> UMetaHumanCharacterPaletteAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0495.md#sym-494943)

<a id="sym-494948"></a>

## UMetaHumanCharacterPaletteAssetEditor::GetMetaHumanCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.h, строка 27 · function

```
UMetaHumanCollection * UMetaHumanCharacterPaletteAssetEditor::GetMetaHumanCollection() const
```

AST · строки 27–30

```
29 Возвращает Collection
```

<a id="sym-494949"></a>

## UMetaHumanCharacterPaletteAssetEditor::GetMetaHumanInstance

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.h, строка 32 · function

```
UMetaHumanInstance * UMetaHumanCharacterPaletteAssetEditor::GetMetaHumanInstance() const
```

AST · строки 32–35

```
34 Возвращает Instance
```

<a id="sym-494950"></a>

## UMetaHumanCharacterPaletteAssetEditor::IsCollectionEditable

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.h, строка 37 · function

```
bool UMetaHumanCharacterPaletteAssetEditor::IsCollectionEditable() const
```

AST · строки 37–40

```
39 Возвращает bIsCollectionEditable
```

<a id="sym-494951"></a>

## UMetaHumanCharacterPaletteAssetEditor::SetObjectToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.h, строка 43 · prototype

```
void UMetaHumanCharacterPaletteAssetEditor::SetObjectToEdit(UMetaHumanCollection * InObject)
```

[Разбор связанной реализации](symbols-0495.md#sym-494944)

Комментарий исходника

```
The Collection is the object being edited. Instance will be the Collection's default instance.
```

<a id="sym-494952"></a>

## UMetaHumanCharacterPaletteAssetEditor::SetObjectToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteAssetEditor.h, строка 45 · prototype

```
void UMetaHumanCharacterPaletteAssetEditor::SetObjectToEdit(UMetaHumanInstance * InObject)
```

[Разбор связанной реализации](symbols-0495.md#sym-494945)

Комментарий исходника

```
The Instance is the object being edited. Its Collection will be accessible but not editable.
```

<a id="sym-494953"></a>

## FMetaHumanCharacterPaletteEditorCommands::FMetaHumanCharacterPaletteEditorCommands

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorCommands.cpp, строка 9 · function

```
FMetaHumanCharacterPaletteEditorCommands::FMetaHumanCharacterPaletteEditorCommands()
```

AST · строки 9–17

```
10 Инициализирует — : TCommands<FMetaHumanCharacterPaletteEditorCommands>( TEXT("MetaHumanCharacterPaletteEditor"), LOCTEXT("ContextDescription", "MetaHuman Collection Editor"), NAME_None, FAppStyle::GetAppStyleSetName() )
16 Пустое тело функции.
```

<a id="sym-494954"></a>

## FMetaHumanCharacterPaletteEditorCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorCommands.cpp, строка 19 · function

```
void FMetaHumanCharacterPaletteEditorCommands::RegisterCommands()
```

AST · строки 19–28

```
22 Вызывает UI_COMMAND(Apply, "Apply", "Apply changes made in this editor to the asset", EUserInterfaceActionType::Button, FInputChord{})
23 Вызывает UI_COMMAND(AutoApplyInstanceEdits, "Auto-Apply Edits", "Automatically apply changes to the asset after each edit", EUserInterfaceActionType::ToggleButton, FInputChord{})
24 Вызывает UI_COMMAND(RebuildProduction, "Rebuild", "Builds the Collection for Production. You may need to do this if a source asset has changed since the last time this Collection was edited.", EUserInterfaceActionType::Button, FInputChord{})
25 Вызывает UI_COMMAND(AutoBuildPreview, "Auto-Build For Preview", "Builds the Collection for Preview whenever an edit is made. You may want to disable this while making multiple edits if the Preview build is slow.", EUserInterfaceActionType::ToggleButton, FInputChord{})
26 Вызывает UI_COMMAND(BuildAllItemsOnEdit, "Build All Items On Edit", "Builds the entire Collection for Preview when the Collection is edited. Once the build has finished, you can switch between items quickly. Without this setting, only the selected items will be built for Preview, so the build will be faster but it will have to be redone whenever you select a different item.", EUserInterfaceActionType::ToggleButton, FInputChord{})
27 Вызывает UI_COMMAND(ClearBuildCache, "Clear Build Cache", "Clears the build cache for this Collection, causing a full rebuild the next time the Collection is built.", EUserInterfaceActionType::Button, FInputChord{})
```

<a id="sym-494955"></a>

## FMetaHumanCharacterPaletteEditorCommands::FMetaHumanCharacterPaletteEditorCommands

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorCommands.h, строка 11 · prototype

```
FMetaHumanCharacterPaletteEditorCommands::FMetaHumanCharacterPaletteEditorCommands()
```

[Разбор связанной реализации](symbols-0495.md#sym-494953)

<a id="sym-494956"></a>

## FMetaHumanCharacterPaletteEditorCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorCommands.h, строка 13 · prototype

```
void FMetaHumanCharacterPaletteEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0495.md#sym-494954)

<a id="sym-494957"></a>

## UE::MetaHuman::Private::ShowFailureNotification

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 43 · function

```
void UE::MetaHuman::Private::ShowFailureNotification(const FText & InMessage)
```

AST · строки 43–62

```
45 Вызывает UE_LOGFMT(LogMetaHumanCharacterPaletteEditor, Error, "{Message}", InMessage.ToString())
47 Объявляет — FNotificationInfo Info{ InMessage };
48 Записывает в Info.FadeInDuration значение 0.1f
49 Записывает в Info.FadeOutDuration значение 3.0f
50 Записывает в Info.ExpireDuration значение 5.0f
51 Записывает в Info.bFireAndForget значение true
52 Записывает в Info.bUseThrobber значение false
53 Записывает в Info.bUseSuccessFailIcons значение true
54 Записывает в Info.bUseLargeFont значение true
56 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = FSlateNotificationManager::Get().AddNotification(Info);
57 Если (NotificationItem)
59   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
60   Вызывает NotificationItem->ExpireAndFadeout()
```

<a id="sym-494958"></a>

## FMetaHumanCharacterPaletteEditorToolkit::FMetaHumanCharacterPaletteEditorToolkit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 66 · function

```
FMetaHumanCharacterPaletteEditorToolkit::FMetaHumanCharacterPaletteEditorToolkit(UMetaHumanCharacterPaletteAssetEditor * InOwningAssetEditor)
```

AST · строки 66–147

```
67 Инициализирует — : FBaseAssetToolkit{ InOwningAssetEditor }
69 Записывает в ItemWrapper значение TStrongObjectPtr(NewObject<UMetaHumanCharacterPaletteItemWrapper>())
70 Записывает в InstanceParameterWrapper значение TStrongObjectPtr(NewObject<UMetaHumanPaletteEditorCollectionInstanceParameters>())
72 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout(TEXT("MetaHumanCharacterPaletteEditorLayout_3")) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(PartsViewTabID, ETabState::OpenedTab) ->SetExtensionId("PartsView") ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ViewportTabID, ETabState::OpenedTab) ->SetExtensionId(TEXT("ViewportArea")) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ItemDetailsTabID, ETabState::OpenedTab) ->SetExtensionId(TEXT("ItemDetailsArea")) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ItemInstanceParametersTabID, ETabState::OpenedTab) ->SetExtensionId(TEXT("ItemInstanceParametersArea")) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(DetailsTabID, ETabState::OpenedTab) ->SetExtensionId(TEXT("DetailsArea")) ) ) ) )
124 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
126 Записывает в PreviewScene значение MakeUnique<FAdvancedPreviewScene>(FPreviewScene::ConstructionValues{})
128 Объявляет — UMetaHumanCharacterPaletteAssetEditor* Editor = GetMutableCharacterEditor();
130 Если (Editor->IsCollectionEditable())
132   Записывает в PreviewCollection значение TStrongObjectPtr(DuplicateObject<UMetaHumanCollection>(Editor->GetMetaHumanCollection(), Editor))
133   Вызывает PreviewCollection->SetQuality(EMetaHumanCharacterPaletteBuildQuality::Preview)
134   Записывает в bPreviewCollectionNeedsBuild значение true
143   Записывает в bShouldAutoApplyInstanceEdits значение false
146 Записывает в PreviewInstance значение TStrongObjectPtr(DuplicateObject<UMetaHumanInstance>(Editor->GetMetaHumanInstance(), Editor))
```

<a id="sym-494959"></a>

## FMetaHumanCharacterPaletteEditorToolkit::RegisterTabSpawners

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 149 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 149–165

```
151 Вызывает FBaseAssetToolkit::RegisterTabSpawners(InTabManager)
153 Вызывает InTabManager->RegisterTabSpawner(PartsViewTabID, FOnSpawnTab::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::SpawnTab_PartsView)) .SetDisplayName(LOCTEXT("PartsViewTab", "Items"))
156 Вызывает InTabManager->RegisterTabSpawner(ItemInstanceParametersTabID, FOnSpawnTab::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::SpawnTab_ItemInstanceParameters)) .SetDisplayName(LOCTEXT("ItemInstanceParametersTab", "Instance Params"))
159 Если (GetCharacterEditor()->IsCollectionEditable())
162   Вызывает InTabManager->RegisterTabSpawner(ItemDetailsTabID, FOnSpawnTab::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::SpawnTab_ItemDetails)) .SetDisplayName(LOCTEXT("ItemDetailsTab", "Item Details"))
```

<a id="sym-494960"></a>

## FMetaHumanCharacterPaletteEditorToolkit::UnregisterTabSpawners

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 167 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 167–176

```
169 Вызывает FBaseAssetToolkit::UnregisterTabSpawners(InTabManager)
171 Вызывает InTabManager->UnregisterTabSpawner(PartsViewTabID)
172 Если (GetCharacterEditor()->IsCollectionEditable())
174   Вызывает InTabManager->UnregisterTabSpawner(ItemDetailsTabID)
```

<a id="sym-494961"></a>

## FMetaHumanCharacterPaletteEditorToolkit::SpawnTab_PartsView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 178 · function

```
TSharedRef<SDockTab> FMetaHumanCharacterPaletteEditorToolkit::SpawnTab_PartsView(const FSpawnTabArgs & Args)
```

AST · строки 178–194

```
180 Вызывает check(PreviewInstance.IsValid())
182 Возвращает SNew(SDockTab) .Label(LOCTEXT("PartsViewTab", "Items")) .ToolTipText(LOCTEXT("PartsViewTabTooltip", "Shows the items currently in this Collection")) [ SAssignNew(PartsViewWidget, SCollectionItemTileView) .MetaHumanInstance(PreviewInstance.Get()) .MetaHumanCollection(PreviewCollection.Get()) .OnSelectionChanged(this, &FMetaHumanCharacterPaletteEditorToolkit::OnPartsViewSelectionChanged) .OnMouseButtonDoubleClick(this, &FMetaHumanCharacterPaletteEditorToolkit::OnPartsViewDoubleClick) .IsCollectionEditable(GetCharacterEditor()->IsCollectionEditable()) .OnCollectionModified(this, &FMetaHumanCharacterPaletteEditorToolkit::OnCollectionModified) ]
```

<a id="sym-494962"></a>

## FMetaHumanCharacterPaletteEditorToolkit::SpawnTab_ItemDetails

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 196 · function

```
TSharedRef<SDockTab> FMetaHumanCharacterPaletteEditorToolkit::SpawnTab_ItemDetails(const FSpawnTabArgs & Args)
```

AST · строки 196–210

```
198 Если (!ItemDetailsView.IsValid())
200   Записывает в ItemDetailsView значение CreateDetailsView()
201   Вызывает ItemDetailsView->OnFinishedChangingProperties().AddSP(this, &FMetaHumanCharacterPaletteEditorToolkit::OnFinishedChangingItemProperties)
204 Возвращает SNew(SDockTab) .Label(LOCTEXT("ItemDetailsTab", "Item Details")) .ToolTipText(LOCTEXT("ItemDetailsTabTooltip", "The details of the currently selected item in the Items view")) [ ItemDetailsView.ToSharedRef() ]
```

<a id="sym-494963"></a>

## FMetaHumanCharacterPaletteEditorToolkit::SpawnTab_ItemInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 212 · function

```
TSharedRef<SDockTab> FMetaHumanCharacterPaletteEditorToolkit::SpawnTab_ItemInstanceParameters(const FSpawnTabArgs & Args)
```

AST · строки 212–226

```
214 Если (!ItemInstanceParametersDetailsView.IsValid())
216   Записывает в ItemInstanceParametersDetailsView значение CreateDetailsView()
217   Вызывает ItemInstanceParametersDetailsView->OnFinishedChangingProperties().AddSP(this, &FMetaHumanCharacterPaletteEditorToolkit::OnFinishedChangingInstanceParameters)
220 Возвращает SNew(SDockTab) .Label(LOCTEXT("ItemInstanceParametersTab", "Instance Params")) .ToolTipText(LOCTEXT("ItemInstanceParametersTabTooltip", "The Instance Parameters for the currently selected item in the Items view")) [ ItemInstanceParametersDetailsView.ToSharedRef() ]
```

<a id="sym-494964"></a>

## FMetaHumanCharacterPaletteEditorToolkit::OnPartsViewSelectionChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 228 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::OnPartsViewSelectionChanged(TSharedPtr<FMetaHumanCharacterPaletteItem> NewSelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 228–250

```
230 Если (NewSelectedItem.IsValid())
232   Записывает в ItemWrapper->Item значение *NewSelectedItem
234   Если (ItemDetailsView)
236     Объявляет — const bool bForceRefresh = true;
237     Вызывает ItemDetailsView->SetObject(ItemWrapper.Get(), bForceRefresh)
240 Иначе
242   Если (ItemDetailsView)
244     Вызывает ItemDetailsView->SetObject(nullptr)
248 Записывает в CurrentlySelectedItem значение NewSelectedItem
249 Записывает в CurrentlySelectedItemKey значение NewSelectedItem ? NewSelectedItem->GetItemKey() : FMetaHumanPaletteItemKey()
```

<a id="sym-494965"></a>

## FMetaHumanCharacterPaletteEditorToolkit::OnPartsViewDoubleClick

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 252 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::OnPartsViewDoubleClick(TSharedPtr<FMetaHumanCharacterPaletteItem> Item,FName SlotName)
```

AST · строки 252–282

```
254 Если (SlotName == NAME_None)
256   Завершает вызов без значения
260 Объявляет — const FMetaHumanPaletteItemKey NewItemKey = Item.IsValid() ? Item->GetItemKey() : FMetaHumanPaletteItemKey();
262 Записывает в bInstanceHasUnappliedEdits значение true
263 Вызывает PreviewInstance->SetSingleSlotSelection(SlotName, NewItemKey)
265 Если (PartsViewWidget.IsValid())
267   Вызывает PartsViewWidget->InvalidateSelectableState()
270 Если (!ShouldBuildAllItemsOnEdit())
273   Записывает в bPreviewCollectionNeedsBuild значение true
276 Вызывает UpdatePreview()
278 Если (bShouldAutoApplyInstanceEdits)
280   Вызывает ApplyEditsToAsset()
```

<a id="sym-494966"></a>

## FMetaHumanCharacterPaletteEditorToolkit::OnFinishedChangingItemProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 284 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::OnFinishedChangingItemProperties(const FPropertyChangedEvent & Event)
```

AST · строки 284–399

```
286 Если (!CurrentlySelectedItem.IsValid() || !GetCharacterEditor()->IsCollectionEditable())
289   Завершает вызов без значения
292 Вызывает check(PreviewCollection.IsValid())
294 Объявляет — const FMetaHumanPaletteItemKey NewItemKey = ItemWrapper->Item.GetItemKey();
295 Объявляет — const bool bKeyChanged = NewItemKey != CurrentlySelectedItemKey;
296 Объявляет — const bool bKeyConflicts = bKeyChanged && PreviewCollection->ContainsItem(NewItemKey);
298 Если (bKeyConflicts)
309   Объявляет — const FName MemberPropertyName = Event.MemberProperty ? Event.MemberProperty->GetFName() : NAME_None;
310   Объявляет — const FName VariationPropertyName = GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterPaletteItem, Variation);
311   Объявляет — const FName WardrobeItemPropertyName = GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterPaletteItem, WardrobeItem);
313   Объявляет — const bool bShouldAutoPermute = (MemberPropertyName == WardrobeItemPropertyName);
315   Если (!bShouldAutoPermute)
317     Объявляет — const bool bIsVariationEdit = (MemberPropertyName == VariationPropertyName);
318     Объявляет — const FName AttemptedVariation = ItemWrapper->Item.Variation;
321     Записывает в ItemWrapper->Item значение *CurrentlySelectedItem
323     Если (ItemDetailsView.IsValid())
325       Объявляет — const bool bForceRefresh = true;
326       Вызывает ItemDetailsView->SetObject(ItemWrapper.Get(), bForceRefresh)
329     Объявляет — const FText DialogTitle = bIsVariationEdit ? LOCTEXT("VariationConflictTitle", "Variation Already In Use") : LOCTEXT("ItemKeyConflictTitle", "Item Key Already In Use");
333     Объявляет — const FText DialogMessage = bIsVariationEdit ? FText::Format( LOCTEXT( "VariationConflictMessage", "Another item in this Collection already uses the Variation \"{0}\" for this Wardrobe Item.\n\nEach (Wardrobe Item, Variation) pair must be unique. Pick a different Variation."), FText::FromName(AttemptedVariation)) : LOCTEXT( "ItemKeyConflictMessage", "This change would make the item's key collide with another item in this Collection.\n\nThe edit was reverted. Try a different value.");
343     Объявляет — TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(DialogTitle) .Content() [ SNew(STextBlock) .Text(DialogMessage) .AutoWrapText(true) ] .Buttons({ SCustomDialog::FButton(LOCTEXT("ItemKeyConflictOK", "OK")) .SetPrimary(true) .SetButtonRole(SCustomDialog::EButtonRole::Confirm) .SetFocus() });
358     Вызывает Dialog->ShowModal()
359     Завершает вызов без значения
363   Записывает в ItemWrapper->Item.Variation значение PreviewCollection->GenerateUniqueVariationName(ItemWrapper->Item.GetItemKey())
364   Вызывает check(!PreviewCollection->ContainsItem(ItemWrapper->Item.GetItemKey()))
366   Если (ItemDetailsView.IsValid())
369     Объявляет — const bool bForceRefresh = true;
370     Вызывает ItemDetailsView->SetObject(ItemWrapper.Get(), bForceRefresh)
379 Объявляет — const FMetaHumanPaletteItemKey OldItemKey = CurrentlySelectedItemKey;
382 Записывает в *CurrentlySelectedItem значение ItemWrapper->Item
383 Записывает в CurrentlySelectedItemKey значение ItemWrapper->Item.GetItemKey()
386 Объявляет — const FName ChangedMemberPropertyName = Event.MemberProperty ? Event.MemberProperty->GetFName() : NAME_None;
387 Объявляет — const FName DisplayNamePropertyName = GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterPaletteItem, DisplayName);
388 Объявляет — const bool bAffectsBuild = (ChangedMemberPropertyName != DisplayNamePropertyName);
391 Вызывает PartsViewWidget->WriteItemToCollection(OldItemKey, CurrentlySelectedItem.ToSharedRef(), bAffectsBuild)
393 Если (!bAffectsBuild)
397   Записывает в bCollectionHasUnappliedEdits значение true
```

<a id="sym-494967"></a>

## FMetaHumanCharacterPaletteEditorToolkit::OnFinishedChangingInstanceParameters

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 401 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::OnFinishedChangingInstanceParameters(const FPropertyChangedEvent & Event)
```

AST · строки 401–439

```
403 Объявляет — TMap<FString, int32> ArrayIndicesPerObject;
404 Если (!Event.GetArrayIndicesPerObject(0, ArrayIndicesPerObject))
407   Завершает вызов без значения
410 Объявляет — const FName PropertyName = GET_MEMBER_NAME_CHECKED(UMetaHumanPaletteEditorCollectionInstanceParameters, UMetaHumanPaletteEditorCollectionInstanceParameters_Items);
411 Объявляет — const int32* ArrayIndexPtr = ArrayIndicesPerObject.Find(PropertyName.ToString());
412 Если (!ArrayIndexPtr)
415   Завершает вызов без значения
418 Если (!InstanceParameterWrapper->UMetaHumanPaletteEditorCollectionInstanceParameters_Items.IsValidIndex(*ArrayIndexPtr))
421   Завершает вызов без значения
424 Объявляет — const FMetaHumanPaletteEditorItemInstanceParameters& EditedParameters = InstanceParameterWrapper->UMetaHumanPaletteEditorCollectionInstanceParameters_Items[*ArrayIndexPtr];
427 Объявляет — const EMetaHumanInstanceParameterOverrideResult OverrideResult = PreviewInstance->OverrideInstanceParameters(EditedParameters.ItemPath, EditedParameters.InstanceParameters);
428 Записывает в bInstanceHasUnappliedEdits значение true
430 Если (!IsCollectionEditable() && bShouldAutoApplyInstanceEdits)
432   Вызывает ApplyEditsToAsset()
435 Если (EnumHasAnyFlags(OverrideResult, EMetaHumanInstanceParameterOverrideResult::ReassemblyRequiredToApplyNewParameters))
437   Вызывает UpdatePreview()
```

<a id="sym-494968"></a>

## FMetaHumanCharacterPaletteEditorToolkit::OnCollectionModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 441 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::OnCollectionModified()
```

AST · строки 441–447

```
443 Записывает в bCollectionHasUnappliedEdits значение true
444 Записывает в bPreviewCollectionNeedsBuild значение true
446 Вызывает UpdatePreview()
```

<a id="sym-494969"></a>

## FMetaHumanCharacterPaletteEditorToolkit::OnFinishedChangingCollectionProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 449 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::OnFinishedChangingCollectionProperties(const FPropertyChangedEvent & Event)
```

AST · строки 449–468

```
451 Записывает в bCollectionHasUnappliedEdits значение true
455 Объявляет — const FName ChangedMemberPropertyName = Event.MemberProperty ? Event.MemberProperty->GetFName() : NAME_None;
456 Объявляет — const FName UnpackPathModePropertyName = GET_MEMBER_NAME_CHECKED(UMetaHumanCollection, UnpackPathMode);
457 Объявляет — const FName UnpackFolderPathPropertyName = GET_MEMBER_NAME_CHECKED(UMetaHumanCollection, UnpackFolderPath);
459 Объявляет — const bool bAffectsBuild = ChangedMemberPropertyName != UnpackPathModePropertyName && ChangedMemberPropertyName != UnpackFolderPathPropertyName;
463 Если (bAffectsBuild)
465   Записывает в bPreviewCollectionNeedsBuild значение true
466   Вызывает UpdatePreview()
```

<a id="sym-494970"></a>

## FMetaHumanCharacterPaletteEditorToolkit::GetViewportDelegate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 470 · function

```
AssetEditorViewportFactoryFunction FMetaHumanCharacterPaletteEditorToolkit::GetViewportDelegate()
```

AST · строки 470–479

```
472 Объявляет — AssetEditorViewportFactoryFunction ViewportDelegateFunction = [this](FAssetEditorViewportConstructionArgs InArgs) { return SNew(SMetaHumanCharacterPaletteEditorViewport, InArgs) .EditorViewportClient(ViewportClient); };
478 Возвращает ViewportDelegateFunction
```

<a id="sym-494971"></a>

## FMetaHumanCharacterPaletteEditorToolkit::GetViewportDelegate::__anon095d64dc0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 473 · function

```
FMetaHumanCharacterPaletteEditorToolkit::GetViewportDelegate::__anon095d64dc0102(FAssetEditorViewportConstructionArgs InArgs)
```

Лямбда AST · строки 473–476

```
472 Захват лямбды — [this]
474 Возвращает SNew(SMetaHumanCharacterPaletteEditorViewport, InArgs) .EditorViewportClient(ViewportClient)
```

<a id="sym-494972"></a>

## FMetaHumanCharacterPaletteEditorToolkit::CreateEditorViewportClient

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 481 · function

```
TSharedPtr<FEditorViewportClient> FMetaHumanCharacterPaletteEditorToolkit::CreateEditorViewportClient() const
```

AST · строки 481–484

```
483 Возвращает MakeShared<FMetaHumanCharacterPaletteViewportClient>(EditorModeManager.Get(), PreviewScene.Get())
```

<a id="sym-494973"></a>

## FMetaHumanCharacterPaletteEditorToolkit::CreateDetailsView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 486 · function

```
TSharedRef<IDetailsView> FMetaHumanCharacterPaletteEditorToolkit::CreateDetailsView()
```

AST · строки 486–496

```
488 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
489 Объявляет — FDetailsViewArgs DetailsViewArgs;
490 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
491 Записывает в DetailsViewArgs.bHideSelectionTip значение true
494 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
495 Возвращает PropertyEditorModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-494974"></a>

## FMetaHumanCharacterPaletteEditorToolkit::RegisterToolbar

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 498 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::RegisterToolbar()
```

AST · строки 498–551

```
500 Вызывает ToolkitCommands->MapAction( FMetaHumanCharacterPaletteEditorCommands::Get().Apply, FExecuteAction::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::ApplyEditsToAsset), FCanExecuteAction::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::IsApplyButtonEnabled))
505 Вызывает ToolkitCommands->MapAction( FMetaHumanCharacterPaletteEditorCommands::Get().AutoApplyInstanceEdits, FExecuteAction::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::ToggleAutoApplyInstanceEdits), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::ShouldAutoApplyInstanceEdits), FIsActionButtonVisible::CreateSPLambda(this, [this](){ return !IsCollectionEditable(); }))
512 Вызывает ToolkitCommands->MapAction( FMetaHumanCharacterPaletteEditorCommands::Get().RebuildProduction, FExecuteAction::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::BuildForProduction), FCanExecuteAction::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::ShouldViewportShowProductionBuild), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::IsCollectionEditable))
519 Вызывает ToolkitCommands->MapAction( FMetaHumanCharacterPaletteEditorCommands::Get().AutoBuildPreview, FExecuteAction::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::ToggleAutoBuildForPreview), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::IsAutoBuildForPreviewEnabled), FIsActionButtonVisible::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::IsCollectionEditable))
526 Вызывает ToolkitCommands->MapAction( FMetaHumanCharacterPaletteEditorCommands::Get().BuildAllItemsOnEdit, FExecuteAction::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::ToggleBuildAllItemsOnEdit), FCanExecuteAction::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::IsAutoBuildForPreviewEnabled), FIsActionChecked::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::ShouldBuildAllItemsOnEdit), FIsActionButtonVisible::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::IsCollectionEditable))
533 Вызывает ToolkitCommands->MapAction( FMetaHumanCharacterPaletteEditorCommands::Get().ClearBuildCache, FExecuteAction::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::ClearBuildCache), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::IsCollectionEditable))
540 Объявляет — FName ParentToolbarName;
541 Объявляет — const FName ToolbarName = GetToolMenuToolbarName(ParentToolbarName);
542 Объявляет — UToolMenu* AssetToolbar = UToolMenus::Get()->ExtendMenu(ToolbarName);
543 Объявляет — FToolMenuSection& Section = AssetToolbar->FindOrAddSection(TEXT("Asset"));
545 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FMetaHumanCharacterPaletteEditorCommands::Get().Apply))
546 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FMetaHumanCharacterPaletteEditorCommands::Get().AutoApplyInstanceEdits))
547 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FMetaHumanCharacterPaletteEditorCommands::Get().RebuildProduction))
548 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FMetaHumanCharacterPaletteEditorCommands::Get().AutoBuildPreview))
549 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FMetaHumanCharacterPaletteEditorCommands::Get().BuildAllItemsOnEdit))
550 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FMetaHumanCharacterPaletteEditorCommands::Get().ClearBuildCache))
```

<a id="sym-494975"></a>

## FMetaHumanCharacterPaletteEditorToolkit::RegisterToolbar::__anon095d64dc0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 510 · function

```
FMetaHumanCharacterPaletteEditorToolkit::RegisterToolbar::__anon095d64dc0202()
```

Лямбда AST · строки 510–510

```
510 Захват лямбды — [this]
510 Возвращает !IsCollectionEditable()
```

<a id="sym-494976"></a>

## FMetaHumanCharacterPaletteEditorToolkit::PostInitAssetEditor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 553 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::PostInitAssetEditor()
```

AST · строки 553–615

```
555 Вызывает UpdatePreview()
559 Если (IsCollectionEditable())
561   Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FMetaHumanCharacterPaletteEditorToolkit::OnFinishedChangingCollectionProperties)
567 Если (PreviewCollection.IsValid())
569   Вызывает PreviewCollection->OnPipelineChanged.AddSPLambda(this, [this]() { if (PartsViewWidget.IsValid()) { PartsViewWidget->Refresh(); } bPreviewCollectionNeedsBuild = true; UpdatePreview(); })
584 Если (UMetaHumanCollection* const CollectionToWatch = PreviewInstance.IsValid() ? PreviewInstance->GetMetaHumanCollection() : nullptr)
588   Вызывает CollectionToWatch->OnCollectionBuilt.AddSPLambda(this, [this]() { if (PartsViewWidget.IsValid()) { PartsViewWidget->Refresh(); } UpdatePreview(); })
601 Если (ViewportClient->Viewport)
603   Вызывает ViewportClient->ReceivedFocus(ViewportClient->Viewport)
608 Вызывает ViewportClient->SetViewLocation(FVector{ 0, 155, 115 })
609 Вызывает ViewportClient->SetViewRotation(FRotator{ 0, -90, 0 })
610 Вызывает ViewportClient->SetLookAtLocation(FVector{ 0, 0, 115 })
611 Записывает в ViewportClient->ViewFOV значение 18.001738f
614 Вызывает ViewportClient->ToggleOrbitCamera(true)
```

<a id="sym-494977"></a>

## FMetaHumanCharacterPaletteEditorToolkit::PostInitAssetEditor::__anon095d64dc0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 570 · function

```
FMetaHumanCharacterPaletteEditorToolkit::PostInitAssetEditor::__anon095d64dc0302()
```

Лямбда AST · строки 570–577

```
569 Захват лямбды — [this]
571 Если (PartsViewWidget.IsValid())
573   Вызывает PartsViewWidget->Refresh()
575 Записывает в bPreviewCollectionNeedsBuild значение true
576 Вызывает UpdatePreview()
```

<a id="sym-494978"></a>

## FMetaHumanCharacterPaletteEditorToolkit::PostInitAssetEditor::__anon095d64dc0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 589 · function

```
FMetaHumanCharacterPaletteEditorToolkit::PostInitAssetEditor::__anon095d64dc0402()
```

Лямбда AST · строки 589–595

```
588 Захват лямбды — [this]
590 Если (PartsViewWidget.IsValid())
592   Вызывает PartsViewWidget->Refresh()
594 Вызывает UpdatePreview()
```

<a id="sym-494979"></a>

## FMetaHumanCharacterPaletteEditorToolkit::SetEditingObject

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 617 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::SetEditingObject(UObject * InObject)
```

AST · строки 617–629

```
621 Если (IsCollectionEditable() && PreviewCollection.IsValid())
623   Вызывает FBaseAssetToolkit::SetEditingObject(PreviewCollection.Get())
625 Иначе
627   Вызывает FBaseAssetToolkit::SetEditingObject(InObject)
```

<a id="sym-494980"></a>

## FMetaHumanCharacterPaletteEditorToolkit::ToggleAutoBuildForPreview

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 631 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::ToggleAutoBuildForPreview()
```

AST · строки 631–638

```
633 Объявляет — UMetaHumanCollection* Collection = GetCharacterEditor()->GetMetaHumanCollection();
634 Вызывает check(Collection)
636 Записывает в Collection->bAutoBuildForPreview значение !Collection->bAutoBuildForPreview
637 Вызывает Collection->MarkPackageDirty()
```

<a id="sym-494981"></a>

## FMetaHumanCharacterPaletteEditorToolkit::IsAutoBuildForPreviewEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 640 · function

```
bool FMetaHumanCharacterPaletteEditorToolkit::IsAutoBuildForPreviewEnabled() const
```

AST · строки 640–643

```
642 Возвращает GetCharacterEditor()->GetMetaHumanCollection()->bAutoBuildForPreview
```

<a id="sym-494982"></a>

## FMetaHumanCharacterPaletteEditorToolkit::ApplyEditsToAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 645 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::ApplyEditsToAsset()
```

AST · строки 645–747

```
647 Если (IsCollectionEditable())
649   Если (bCollectionHasUnappliedEdits)
651     Объявляет — UMetaHumanCollection* CollectionAsset = GetCharacterEditor()->GetMetaHumanCollection();
652     Вызывает CollectionAsset->CopyContentsFrom(PreviewCollection.Get())
656     Объявляет — UMetaHumanInstance* AssetDefaultInstance = CollectionAsset->GetMutableDefaultInstance();
657     Вызывает AssetDefaultInstance->CopyContentsFrom(PreviewInstance.Get())
658     Вызывает AssetDefaultInstance->SetMetaHumanCollection(CollectionAsset)
660     Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("BuildProductionCollectionSlowTask", "Building Collection for Production..."));
661     Вызывает SlowTask.MakeDialog()
663     Вызывает UE::MetaHuman::Analytics::RecordBuildCollectionEvent(CollectionAsset)
665     Вызывает CollectionAsset->Build( FInstancedStruct(), UMetaHumanCollection::FOnBuildComplete::CreateLambda( [Toolkit = SharedThis(this)](EMetaHumanBuildStatus Status) { if (Status == EMetaHumanBuildStatus::Succeeded) { Toolkit->bCollectionHasUnappliedEdits = false; Toolkit->bInstanceHasUnappliedEdits = false; // The asset may have been mutated by ValidateCollection during the build. // // Sync any fix-ups back to the preview Collection. if (Toolkit->PreviewCollection.IsValid()) { UMetaHumanCollection* AssetCollection = Toolkit->GetCharacterEditor()->GetMetaHumanCollection(); if (AssetCollection) { Toolkit->PreviewCollection->CopyContentsFrom(AssetCollection); if (Toolkit->DetailsView.IsValid()) { Toolkit->DetailsView->ForceRefresh(); } } } Toolkit->UpdatePreview(); if (Toolkit->PartsViewWidget.IsValid()) { Toolkit->PartsViewWidget->InvalidateSelectableState(); } } else { UE::MetaHuman::Private::ShowFailureNotification(LOCTEXT( "BuildProductionCollectionFailed", "Failed to build MetaHuman Collection for production. See the log for details.")); } }))
707   Иначе
707     Если (bInstanceHasUnappliedEdits)
709       Объявляет — UMetaHumanCollection* CollectionAsset = GetCharacterEditor()->GetMetaHumanCollection();
710       Объявляет — UMetaHumanInstance* AssetDefaultInstance = CollectionAsset->GetMutableDefaultInstance();
711       Вызывает AssetDefaultInstance->CopyContentsFrom(PreviewInstance.Get())
713       Если (!ensure(AssetDefaultInstance->GetMetaHumanCollection() == CollectionAsset))
717         Вызывает AssetDefaultInstance->SetMetaHumanCollection(CollectionAsset)
720       Вызывает AssetDefaultInstance->NotifyAssemblyOutputInvalidated()
721       Записывает в bInstanceHasUnappliedEdits значение false
726   Завершает вызов без значения
730 Если (bInstanceHasUnappliedEdits)
732   Объявляет — UMetaHumanCollection* CollectionAsset = GetCharacterEditor()->GetMetaHumanCollection();
734   Объявляет — UMetaHumanInstance* InstanceAsset = GetCharacterEditor()->GetMetaHumanInstance();
735   Вызывает InstanceAsset->CopyContentsFrom(PreviewInstance.Get())
737   Если (!ensure(InstanceAsset->GetMetaHumanCollection() == CollectionAsset))
741     Вызывает InstanceAsset->SetMetaHumanCollection(CollectionAsset)
744   Вызывает InstanceAsset->NotifyAssemblyOutputInvalidated()
745   Записывает в bInstanceHasUnappliedEdits значение false
```

<a id="sym-494983"></a>

## FMetaHumanCharacterPaletteEditorToolkit::ApplyEditsToAsset::__anon095d64dc0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 669 · function

```
FMetaHumanCharacterPaletteEditorToolkit::ApplyEditsToAsset::__anon095d64dc0502(EMetaHumanBuildStatus Status)
```

Лямбда AST · строки 669–705

```
668 Захват лямбды — [Toolkit = SharedThis(this)]
670 Если (Status == EMetaHumanBuildStatus::Succeeded)
672   Записывает в Toolkit->bCollectionHasUnappliedEdits значение false
673   Записывает в Toolkit->bInstanceHasUnappliedEdits значение false
678   Если (Toolkit->PreviewCollection.IsValid())
680     Объявляет — UMetaHumanCollection* AssetCollection = Toolkit->GetCharacterEditor()->GetMetaHumanCollection();
681     Если (AssetCollection)
683       Вызывает Toolkit->PreviewCollection->CopyContentsFrom(AssetCollection)
685       Если (Toolkit->DetailsView.IsValid())
687         Вызывает Toolkit->DetailsView->ForceRefresh()
692   Вызывает Toolkit->UpdatePreview()
694   Если (Toolkit->PartsViewWidget.IsValid())
696     Вызывает Toolkit->PartsViewWidget->InvalidateSelectableState()
699 Иначе
701   Вызывает UE::MetaHuman::Private::ShowFailureNotification(LOCTEXT( "BuildProductionCollectionFailed", "Failed to build MetaHuman Collection for production. See the log for details."))
```

<a id="sym-494984"></a>

## FMetaHumanCharacterPaletteEditorToolkit::BuildForProduction

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 749 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::BuildForProduction()
```

AST · строки 749–758

```
756 Записывает в bCollectionHasUnappliedEdits значение true
757 Вызывает ApplyEditsToAsset()
```

<a id="sym-494985"></a>

## FMetaHumanCharacterPaletteEditorToolkit::IsApplyButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 760 · function

```
bool FMetaHumanCharacterPaletteEditorToolkit::IsApplyButtonEnabled() const
```

AST · строки 760–763

```
762 Возвращает bCollectionHasUnappliedEdits || bInstanceHasUnappliedEdits
```

<a id="sym-494986"></a>

## FMetaHumanCharacterPaletteEditorToolkit::SaveAsset_Execute

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 765 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::SaveAsset_Execute()
```

AST · строки 765–771

```
767 Если (PromptToApplyEditsBeforeSave())
769   Вызывает FBaseAssetToolkit::SaveAsset_Execute()
```

<a id="sym-494987"></a>

## FMetaHumanCharacterPaletteEditorToolkit::SaveAssetAs_Execute

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 773 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::SaveAssetAs_Execute()
```

AST · строки 773–779

```
775 Если (PromptToApplyEditsBeforeSave())
777   Вызывает FBaseAssetToolkit::SaveAssetAs_Execute()
```

<a id="sym-494988"></a>

## FMetaHumanCharacterPaletteEditorToolkit::GetEditingAssetName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 781 · function

```
FString FMetaHumanCharacterPaletteEditorToolkit::GetEditingAssetName() const
```

AST · строки 781–794

```
783 Объявляет — const UMetaHumanCharacterPaletteAssetEditor* Editor = GetCharacterEditor();
784 Если (!Editor)
786   Возвращает FString()
789 Объявляет — const UObject* EditingAsset = Editor->IsCollectionEditable() ? static_cast<const UObject*>(Editor->GetMetaHumanCollection()) : static_cast<const UObject*>(Editor->GetMetaHumanInstance());
793 Возвращает EditingAsset ? EditingAsset->GetName() : FString()
```

<a id="sym-494989"></a>

## FMetaHumanCharacterPaletteEditorToolkit::PromptToApplyEditsBeforeSave

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 796 · function

```
bool FMetaHumanCharacterPaletteEditorToolkit::PromptToApplyEditsBeforeSave()
```

AST · строки 796–838

```
798 Если (!IsApplyButtonEnabled())
800   Возвращает true
803 Объявляет — TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText::Format(LOCTEXT("ApplyChangesOnSaveTitleFmt", "Apply Changes? -- {0}"), FText::FromString(GetEditingAssetName()))) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ApplyChangesOnSaveMessage", "This asset has unapplied edits.\n\n" "Saving without applying will mean your edits aren't saved into the asset.\n\n" "Would you like to apply your changes before saving?")) .AutoWrapText(true) ] .Buttons({ SCustomDialog::FButton(LOCTEXT("ApplyAndSave", "Apply changes and save")) .SetPrimary(true) .SetButtonRole(SCustomDialog::EButtonRole::Confirm) .SetFocus(), SCustomDialog::FButton(LOCTEXT("SaveWithoutApplying", "Save without applying changes")), SCustomDialog::FButton(LOCTEXT("CancelSave", "Cancel")) .SetButtonRole(SCustomDialog::EButtonRole::Cancel) });
825 Объявляет — const int32 Pressed = Dialog->ShowModal();
826 Если (Pressed == 0)
828   Вызывает ApplyEditsToAsset()
829   Возвращает true
831 Если (Pressed == 1)
833   Возвращает true
837 Возвращает false
```

<a id="sym-494990"></a>

## FMetaHumanCharacterPaletteEditorToolkit::OnRequestClose

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 840 · function

```
bool FMetaHumanCharacterPaletteEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 840–888

```
843 Если (InCloseReason == EAssetEditorCloseReason::AssetForceDeleted || InCloseReason == EAssetEditorCloseReason::AssetUnloadingOrInvalid || InCloseReason == EAssetEditorCloseReason::EditorRefreshRequested)
847   Возвращает FBaseAssetToolkit::OnRequestClose(InCloseReason)
850 Если (IsApplyButtonEnabled())
852   Объявляет — TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText::Format(LOCTEXT("ApplyChangesOnCloseTitleFmt", "Apply Changes? -- {0}"), FText::FromString(GetEditingAssetName()))) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ApplyChangesOnCloseMessage", "This asset has unapplied edits.\n\n" "Closing the editor without applying will discard those edits.\n\n" "Would you like to apply your changes before closing?")) .AutoWrapText(true) ] .Buttons({ SCustomDialog::FButton(LOCTEXT("ApplyChangesOnClose", "Apply changes")) .SetPrimary(true) .SetButtonRole(SCustomDialog::EButtonRole::Confirm) .SetFocus(), SCustomDialog::FButton(LOCTEXT("DiscardChangesOnClose", "Discard changes")), SCustomDialog::FButton(LOCTEXT("CancelClose", "Cancel")) .SetButtonRole(SCustomDialog::EButtonRole::Cancel) });
874   Объявляет — const int32 Pressed = Dialog->ShowModal();
875   Если (Pressed == 0)
877     Вызывает ApplyEditsToAsset()
879   Иначе
879     Если (Pressed == 2 || Pressed == -1)
882       Возвращает false
887 Возвращает FBaseAssetToolkit::OnRequestClose(InCloseReason)
```

<a id="sym-494991"></a>

## FMetaHumanCharacterPaletteEditorToolkit::ToggleAutoApplyInstanceEdits

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 890 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::ToggleAutoApplyInstanceEdits()
```

AST · строки 890–893

```
892 Записывает в bShouldAutoApplyInstanceEdits значение !bShouldAutoApplyInstanceEdits
```

<a id="sym-494992"></a>

## FMetaHumanCharacterPaletteEditorToolkit::ShouldAutoApplyInstanceEdits

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 895 · function

```
bool FMetaHumanCharacterPaletteEditorToolkit::ShouldAutoApplyInstanceEdits() const
```

AST · строки 895–898

```
897 Возвращает bShouldAutoApplyInstanceEdits
```

<a id="sym-494993"></a>

## FMetaHumanCharacterPaletteEditorToolkit::ToggleBuildAllItemsOnEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 900 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::ToggleBuildAllItemsOnEdit()
```

AST · строки 900–910

```
902 Объявляет — const UMetaHumanCharacterPaletteAssetEditor* Editor = GetCharacterEditor();
903 Объявляет — UMetaHumanCollection* Collection = Editor->GetMetaHumanCollection();
904 Вызывает check(Collection)
906 Записывает в Collection->bBuildAllItemsForPreview значение !Collection->bBuildAllItemsForPreview
909 Записывает в bPreviewCollectionNeedsBuild значение true
```

<a id="sym-494994"></a>

## FMetaHumanCharacterPaletteEditorToolkit::ShouldBuildAllItemsOnEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 912 · function

```
bool FMetaHumanCharacterPaletteEditorToolkit::ShouldBuildAllItemsOnEdit() const
```

AST · строки 912–918

```
914 Объявляет — const UMetaHumanCharacterPaletteAssetEditor* Editor = GetCharacterEditor();
915 Вызывает check(Editor->GetMetaHumanCollection())
917 Возвращает Editor->GetMetaHumanCollection()->bBuildAllItemsForPreview
```

<a id="sym-494995"></a>

## FMetaHumanCharacterPaletteEditorToolkit::ClearBuildCache

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 920 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::ClearBuildCache()
```

AST · строки 920–947

```
922 Вызывает check(PreviewCollection.IsValid())
924 Объявляет — TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(LOCTEXT("ClearBuildCacheTitle", "Clear Build Cache")) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ClearBuildCacheMessage", "This will clear the build cache for this Collection.\n\n" "The next time the Collection is built, all items will be rebuilt from scratch, which may take a long time.\n\n" "Do you want to continue?")) .AutoWrapText(true) ] .Buttons({ SCustomDialog::FButton(LOCTEXT("ClearBuildCacheConfirm", "Clear Build Cache")) .SetPrimary(true), SCustomDialog::FButton(LOCTEXT("ClearBuildCacheCancel", "Cancel")) });
942 Если (Dialog->ShowModal() == 0)
944   Вызывает PreviewCollection->RefreshBuildCacheGuid()
945   Записывает в bCollectionHasUnappliedEdits значение true
```

<a id="sym-494996"></a>

## FMetaHumanCharacterPaletteEditorToolkit::UpdatePreview

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 949 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::UpdatePreview()
```

AST · строки 949–1059

```
951 Объявляет — TSharedRef<FMetaHumanCharacterPaletteViewportClient> PaletteViewportClient = StaticCastSharedPtr<FMetaHumanCharacterPaletteViewportClient>(ViewportClient).ToSharedRef();
954 Объявляет — UMetaHumanCollection* Collection;
955 Если (bCollectionHasUnappliedEdits)
957   Вызывает check(PreviewCollection.IsValid())
959   Записывает в Collection значение PreviewCollection.Get()
960   Записывает в PaletteViewportClient->OverlayText значение LOCTEXT("ShowingPreviewQuality", "Build Quality: Preview")
962 Иначе
964   Объявляет — const UMetaHumanCharacterPaletteAssetEditor* Editor = GetCharacterEditor();
965   Вызывает check(Editor->GetMetaHumanCollection())
967   Записывает в Collection значение Editor->GetMetaHumanCollection()
968   Записывает в PaletteViewportClient->OverlayText значение LOCTEXT("ShowingProductionQuality", "Build Quality: Production")
971 Если (!Collection->GetEditorPipeline())
973   Если (PreviewActor.IsValid())
975     Вызывает PreviewActor->Destroy()
976     Записывает в PreviewActor значение nullptr
979   Завершает вызов без значения
982 Если (PreviewInstance->GetMetaHumanCollection() != Collection)
984   Если (PreviewActor.IsValid())
986     Вызывает PreviewActor->Destroy()
987     Записывает в PreviewActor значение nullptr
990   Вызывает PreviewInstance->SetMetaHumanCollection(Collection)
993 Объявляет — const bool bCollectionNeedsBuild = !ShouldViewportShowProductionBuild() && bPreviewCollectionNeedsBuild;
995 Если (!bCollectionNeedsBuild)
997   Вызывает PreviewInstance->Assemble( FMetaHumanCharacterAssembledNative::CreateSP(this, &FMetaHumanCharacterPaletteEditorToolkit::OnMetaHumanCharacterAssembled))
999   Завершает вызов без значения
1002 Если (!IsAutoBuildForPreviewEnabled())
1005   Завершает вызов без значения
1009 Вызывает check(Collection->GetQuality() != EMetaHumanCharacterPaletteBuildQuality::Production)
1011 Объявляет — TArray<FMetaHumanPinnedSlotSelection> PinnedSlotSelections;
1012 Если (!ShouldBuildAllItemsOnEdit())
1014   Записывает в PinnedSlotSelections значение PreviewInstance->ToPinnedSlotSelections(EMetaHumanUnusedSlotBehavior::PinnedToEmpty)
1017 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("BuildPreviewCollectionSlowTask", "Building Collection for Preview..."));
1018 Вызывает SlowTask.MakeDialog()
1020 Вызывает Collection->Build( FInstancedStruct(), UMetaHumanCollection::FOnBuildComplete::CreateLambda( [Toolkit = SharedThis(this)](EMetaHumanBuildStatus Status) { if (Status == EMetaHumanBuildStatus::Succeeded) { Toolkit->bPreviewCollectionNeedsBuild = false; if (Toolkit->PreviewInstance.IsValid()) { Toolkit->PreviewInstance->Assemble( FMetaHumanCharacterAssembledNative::CreateSP(Toolkit, &FMetaHumanCharacterPaletteEditorToolkit::OnMetaHumanCharacterAssembled)); } if (Toolkit->PartsViewWidget.IsValid()) { Toolkit->PartsViewWidget->InvalidateSelectableState(); Toolkit->PartsViewWidget->OnPreviewBuildComplete(true); } } else { if (Toolkit->PreviewActor.IsValid()) { Toolkit->PreviewActor->Destroy(); Toolkit->PreviewActor = nullptr; } if (Toolkit->PartsViewWidget.IsValid()) { Toolkit->PartsViewWidget->OnPreviewBuildComplete(false); } UE::MetaHuman::Private::ShowFailureNotification(LOCTEXT( "BuildPreviewCollectionFailed", "Failed to build MetaHuman Collection for preview. See the log for details.")); } }), PinnedSlotSelections)
```

<a id="sym-494997"></a>

## FMetaHumanCharacterPaletteEditorToolkit::UpdatePreview::__anon095d64dc0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 1024 · function

```
FMetaHumanCharacterPaletteEditorToolkit::UpdatePreview::__anon095d64dc0602(EMetaHumanBuildStatus Status)
```

Лямбда AST · строки 1024–1057

```
1023 Захват лямбды — [Toolkit = SharedThis(this)]
1025 Если (Status == EMetaHumanBuildStatus::Succeeded)
1027   Записывает в Toolkit->bPreviewCollectionNeedsBuild значение false
1028   Если (Toolkit->PreviewInstance.IsValid())
1030     Вызывает Toolkit->PreviewInstance->Assemble( FMetaHumanCharacterAssembledNative::CreateSP(Toolkit, &FMetaHumanCharacterPaletteEditorToolkit::OnMetaHumanCharacterAssembled))
1034   Если (Toolkit->PartsViewWidget.IsValid())
1036     Вызывает Toolkit->PartsViewWidget->InvalidateSelectableState()
1037     Вызывает Toolkit->PartsViewWidget->OnPreviewBuildComplete(true)
1040 Иначе
1042   Если (Toolkit->PreviewActor.IsValid())
1044     Вызывает Toolkit->PreviewActor->Destroy()
1045     Записывает в Toolkit->PreviewActor значение nullptr
1048   Если (Toolkit->PartsViewWidget.IsValid())
1050     Вызывает Toolkit->PartsViewWidget->OnPreviewBuildComplete(false)
1053   Вызывает UE::MetaHuman::Private::ShowFailureNotification(LOCTEXT( "BuildPreviewCollectionFailed", "Failed to build MetaHuman Collection for preview. See the log for details."))
```

<a id="sym-494998"></a>

## FMetaHumanCharacterPaletteEditorToolkit::OnMetaHumanCharacterAssembled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 1061 · function

```
void FMetaHumanCharacterPaletteEditorToolkit::OnMetaHumanCharacterAssembled(EMetaHumanCharacterAssemblyResult Status)
```

AST с фрагментами · строки 1061–1146

```
1063 Вызывает check(PreviewInstance.IsValid())
1065 Если (PreviewActor.IsValid())
1067   Вызывает PreviewActor->Destroy()
1068   Записывает в PreviewActor значение nullptr
1073 Вызывает InstanceParameterWrapper->UMetaHumanPaletteEditorCollectionInstanceParameters_Items.Empty()
1075 Если (ItemInstanceParametersDetailsView)
1077   Вызывает ItemInstanceParametersDetailsView->SetObject(nullptr)
1081 Если (Status != EMetaHumanCharacterAssemblyResult::Succeeded)
1083   Вызывает UE::MetaHuman::Private::ShowFailureNotification(LOCTEXT( "AssembleInstanceFailed", "Failed to assemble MetaHuman Instance. See the log for details."))
1086   Завершает вызов без значения
1089 Объявляет — UMetaHumanCollection* Collection = PreviewInstance->GetMetaHumanCollection();
1090 Если (!Collection || !Collection->GetPipeline() || !Collection->GetPipeline()->GetActorClass() || !Collection->GetPipeline()->GetActorClass()->ImplementsInterface(UMetaHumanCharacterActorInterface::StaticClass()))
1095   Завершает вызов без значения
1100 Перебор — for (const FMetaHumanPipelineSlotSelectionData& SlotSelectionData : PreviewInstance->GetSlotSelectionData())
1102   Объявляет — const FMetaHumanPaletteItemPath ItemPath = SlotSelectionData.Selection.GetSelectedItemPath();
1103   Объявляет — FInstancedPropertyBag ItemInstanceParameters = PreviewInstance->GetCurrentInstanceParametersForItem(ItemPath);
1105   Если (ItemInstanceParameters.IsValid())
1107     Объявляет — FMetaHumanPaletteEditorItemInstanceParameters& ItemParameters = InstanceParameterWrapper->UMetaHumanPaletteEditorCollectionInstanceParameters_Items.AddDefaulted_GetRef();
1110     Записывает в ItemParameters.ItemPath значение ItemPath
1111     Записывает в ItemParameters.InstanceParameters значение MoveTemp(ItemInstanceParameters)
1114     Объявляет — const UMetaHumanCharacterPalette* ContainingPalette = nullptr;
1115     Объявляет — FMetaHumanCharacterPaletteItem ResolvedItem;
1116     Если (Collection->TryResolveItem(ItemPath, ContainingPalette, ResolvedItem))
1118       Записывает в ItemParameters.DisplayName значение ResolvedItem.GetOrGenerateDisplayName()
1123 Если (ItemInstanceParametersDetailsView)
1125   Объявляет — const bool bForceRefresh = true;
1126   Вызывает ItemInstanceParametersDetailsView->SetObject(InstanceParameterWrapper.Get(), bForceRefresh)
1130 Объявляет — FActorSpawnParameters SpawnParameters;
1131 Записывает в SpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
1132 Записывает в PreviewActor значение TWeakObjectPtr(PreviewScene->GetWorld()->SpawnActor<AActor>(Collection->GetPipeline()->GetActorClass(), SpawnParameters))
1133 Если (!PreviewActor.IsValid())
1136   Завершает вызов без значения
1139 Вызывает check(PreviewActor->Implements<UMetaHumanCharacterActorInterface>())
1141 Вызывает IMetaHumanCharacterActorInterface::Execute_SetMetaHumanInstance(PreviewActor.Get(), PreviewInstance.Get())
1142 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Old name for SetMetaHumanInstance IMetaHumanCharacterActorInterface::Execute_SetCharacterInstance(PreviewActor.Get(), PreviewInstance.Get());
1145 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-494999"></a>

## FMetaHumanCharacterPaletteEditorToolkit::GetMutableCharacterEditor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 1148 · function

```
UMetaHumanCharacterPaletteAssetEditor * FMetaHumanCharacterPaletteEditorToolkit::GetMutableCharacterEditor()
```

AST · строки 1148–1151

```
1150 Возвращает Cast<UMetaHumanCharacterPaletteAssetEditor>(OwningAssetEditor)
```

<a id="sym-495000"></a>

## FMetaHumanCharacterPaletteEditorToolkit::GetCharacterEditor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterPaletteEditor/Private/PaletteEditor/MetaHumanCharacterPaletteEditorToolkit.cpp, строка 1153 · function

```
const UMetaHumanCharacterPaletteAssetEditor * FMetaHumanCharacterPaletteEditorToolkit::GetCharacterEditor() const
```

AST · строки 1153–1156

```
1155 Возвращает Cast<UMetaHumanCharacterPaletteAssetEditor>(OwningAssetEditor)
```


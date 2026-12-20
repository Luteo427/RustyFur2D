# Записи 1451001–1452000

[По модулям](README.md) · [Предыдущий том](symbols-1451.md) · [Следующий том](symbols-1453.md)

<a id="sym-1451001"></a>

## ALandscapeProxy::GetOudatedPhysicalMaterialComponentsCount

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1343 · prototype

```
int32 ALandscapeProxy::GetOudatedPhysicalMaterialComponentsCount() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451800)

<a id="sym-1451002"></a>

## ALandscapeProxy::CreateSplineComponent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1344 · prototype

```
void ALandscapeProxy::CreateSplineComponent()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454103)

<a id="sym-1451003"></a>

## ALandscapeProxy::CreateSplineComponent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1345 · prototype

```
void ALandscapeProxy::CreateSplineComponent(const FVector & Scale3D)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454104)

<a id="sym-1451004"></a>

## ALandscapeProxy::CanEditChange

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1347 · prototype

```
bool ALandscapeProxy::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452333)

<a id="sym-1451005"></a>

## ALandscapeProxy::PostTransacted

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1348 · prototype

```
void ALandscapeProxy::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452334)

<a id="sym-1451006"></a>

## ALandscapeProxy::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1349 · prototype

```
void ALandscapeProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452335)

<a id="sym-1451007"></a>

## ALandscapeProxy::PostEditImport

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1350 · prototype

```
void ALandscapeProxy::PostEditImport()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452299)

<a id="sym-1451008"></a>

## ALandscapeProxy::PostEditUndo

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1351 · prototype

```
void ALandscapeProxy::PostEditUndo()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452852)

<a id="sym-1451009"></a>

## ALandscapeProxy::InitializeProxyLayersWeightmapUsage

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1354 · prototype

```
void ALandscapeProxy::InitializeProxyLayersWeightmapUsage()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452855)

<a id="sym-1451010"></a>

## ALandscapeProxy::ValidateProxyLayersWeightmapUsage

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1355 · prototype

```
void ALandscapeProxy::ValidateProxyLayersWeightmapUsage() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452859)

<a id="sym-1451011"></a>

## ALandscapeProxy::UpdateProxyLayersWeightmapUsage

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1356 · prototype

```
void ALandscapeProxy::UpdateProxyLayersWeightmapUsage()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452851)

<a id="sym-1451012"></a>

## ALandscapeProxy::RequestProxyLayersWeightmapUsageUpdate

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1357 · prototype

```
void ALandscapeProxy::RequestProxyLayersWeightmapUsageUpdate()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452861)

<a id="sym-1451013"></a>

## ALandscapeProxy::GetLayersFromMaterial

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1360 · prototype

```
const TArray<FName> ALandscapeProxy::GetLayersFromMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452250)

<a id="sym-1451014"></a>

## ALandscapeProxy::GetLayersFromMaterial

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1362 · prototype

```
const TArray<FName> ALandscapeProxy::GetLayersFromMaterial() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452251)

<a id="sym-1451015"></a>

## ALandscapeProxy::RetrieveTargetLayerNamesFromMaterials

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1365 · prototype

```
TArray<FName> ALandscapeProxy::RetrieveTargetLayerNamesFromMaterials(bool bIncludeVisibilityLayer=true) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452252)

Комментарий исходника

```
Get all Layer names used by the materials assigned the proxy and components (Proxy Material, Component, Component LOD Material and Hole Material)
```

<a id="sym-1451016"></a>

## ALandscapeProxy::RetrieveTargetLayerInfosFromAllocations

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1368 · prototype

```
TMap<FName,ULandscapeLayerInfoObject * > ALandscapeProxy::RetrieveTargetLayerInfosFromAllocations() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452253)

Комментарий исходника

```
Query all the LandscapeLayerInfo Objects from the weight layers allocated on this proxy.
```

<a id="sym-1451017"></a>

## ALandscapeProxy::FixupWeightmaps

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1371 · prototype

```
void ALandscapeProxy::FixupWeightmaps()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452186)

Комментарий исходника

```
Fix up component layers, weightmaps
```

<a id="sym-1451018"></a>

## ALandscapeProxy::RepairInvalidTextures

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1374 · prototype

```
void ALandscapeProxy::RepairInvalidTextures()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452187)

Комментарий исходника

```
Repair invalid texture data that might have been introduced by a faulty version :
```

<a id="sym-1451019"></a>

## ALandscapeProxy::RemoveInvalidWeightmaps

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1377 · prototype

```
void ALandscapeProxy::RemoveInvalidWeightmaps()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452365)

Комментарий исходника

```
Remove Invalid weightmaps
```

<a id="sym-1451020"></a>

## ALandscapeProxy::ChangedPhysMaterial

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1380 · prototype

```
void ALandscapeProxy::ChangedPhysMaterial()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452357)

Комментарий исходника

```
Changed Physical Material
```

<a id="sym-1451021"></a>

## ALandscapeProxy::UpgradeSharedProperties

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1383 · prototype

```
void ALandscapeProxy::UpgradeSharedProperties(ALandscape * InParentLandscape,const bool bInExecutePostEditChangeProperty=true)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451706)

Комментарий исходника

```
Converts shared properties overridden before explicit override, asking the user how to proceed.
```

<a id="sym-1451022"></a>

## ALandscapeProxy::DisplayObsoleteEditLayerMapCheck

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1387 · prototype

```
void ALandscapeProxy::DisplayObsoleteEditLayerMapCheck(ALandscape * InParentLandscape)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451709)

Комментарий исходника

```
Displays the obsolete edit layers within the LandscapeComponents in a actionable MapCheck log
Asks users to copy obsolete layer data or delete for good.
```

<a id="sym-1451023"></a>

## ALandscapeProxy::FixupSharedData

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1390 · prototype

```
void ALandscapeProxy::FixupSharedData(ALandscape * Landscape,bool bMapCheck=false,const bool bInExecutePostEditChangeProperty=true)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451713)

Комментарий исходника

```
Assign only mismatching data and mark proxy package dirty
```

<a id="sym-1451024"></a>

## ALandscapeProxy::SetAbsoluteSectionBase

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1393 · prototype

```
void ALandscapeProxy::SetAbsoluteSectionBase(FIntPoint SectionOffset)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451714)

<a id="sym-1451025"></a>

## ALandscapeProxy::SetSectionBase

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1396 · prototype

```
void ALandscapeProxy::SetSectionBase(FIntPoint SectionOffset)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451682)

Комментарий исходника

```
Set landscape location in section space
```

<a id="sym-1451026"></a>

## ALandscapeProxy::RecreateComponentsState

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1399 · prototype

```
void ALandscapeProxy::RecreateComponentsState()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451715)

Комментарий исходника

```
Recreate all components rendering and collision states
```

<a id="sym-1451027"></a>

## ALandscapeProxy::RecreateComponentsRenderState

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1402 · prototype

```
void ALandscapeProxy::RecreateComponentsRenderState(TFunctionRef<void (ULandscapeComponent *)> Fn)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451717)

Комментарий исходника

```
Recreate all component rendering states after applying a given function to each
```

<a id="sym-1451028"></a>

## ALandscapeProxy::RecreateCollisionComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1405 · prototype

```
void ALandscapeProxy::RecreateCollisionComponents()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452311)

Комментарий исходника

```
Recreate all collision components based on render component
```

<a id="sym-1451029"></a>

## ALandscapeProxy::RemoveXYOffsets

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1408 · prototype

```
void ALandscapeProxy::RemoveXYOffsets()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452310)

Комментарий исходника

```
Remove all XYOffset values
```

<a id="sym-1451030"></a>

## ALandscapeProxy::UpdateNaniteMaterials

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1411 · prototype

```
void ALandscapeProxy::UpdateNaniteMaterials()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452174)

Комментарий исходника

```
Ensure the Update the Materials on the Nanite Static Meshes from the source ULandscapeComponent
```

<a id="sym-1451031"></a>

## ALandscapeProxy::UpdateNaniteMaterialUsage

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1414 · prototype

```
void ALandscapeProxy::UpdateNaniteMaterialUsage()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452175)

Комментарий исходника

```
Ensure MATUSAGE_Nanite is set on the materials the Nanite representation of this proxy renders with. Does nothing if Nanite is disabled on this proxy.
```

<a id="sym-1451032"></a>

## ALandscapeProxy::UpdateAllComponentMaterialInstances

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1417 · prototype

```
void ALandscapeProxy::UpdateAllComponentMaterialInstances(bool bInInvalidateCombinationMaterials=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452176)

Комментарий исходника

```
Update the material instances for all the landscape components
```

<a id="sym-1451033"></a>

## ALandscapeProxy::UpdateAllComponentMaterialInstances

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1418 · prototype

```
void ALandscapeProxy::UpdateAllComponentMaterialInstances(FMaterialUpdateContext & InOutMaterialContext,TArray<class FComponentRecreateRenderStateContext> & InOutRecreateRenderStateContext,bool bInInvalidateCombinationMaterials=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452173)

<a id="sym-1451034"></a>

## ALandscapeProxy::Import

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1421 · prototype

```
void ALandscapeProxy::Import(const FGuid & InGuid,int32 InMinX,int32 InMinY,int32 InMaxX,int32 InMaxY,int32 InNumSubsections,int32 InSubsectionSizeQuads,const TMap<FGuid,TArray<uint16>> & InImportHeightData,const TCHAR * const InHeightmapFileName,const TMap<FGuid,TArray<FLandscapeImportLayerInfo>> & InImportMaterialLayerInfos,ELandscapeImportAlphamapType InImportMaterialLayerType,const TArrayView<const struct FLandscapeLayer> & InImportLayers)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452254)

Комментарий исходника

```
Import the given Height/Weight data into this landscape
```

<a id="sym-1451035"></a>

## ALandscapeProxy::FRawMeshExportParams::FUVConfiguration::FUVConfiguration

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1450 · prototype

```
ALandscapeProxy::FRawMeshExportParams::FUVConfiguration::FUVConfiguration()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452255)

<a id="sym-1451036"></a>

## ALandscapeProxy::FRawMeshExportParams::FUVConfiguration::GetNumUVChannelsNeeded

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1451 · prototype

```
int32 ALandscapeProxy::FRawMeshExportParams::FUVConfiguration::GetNumUVChannelsNeeded() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452256)

<a id="sym-1451037"></a>

## ALandscapeProxy::FRawMeshExportParams::FRawMeshExportParams

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1468 · prototype

```
ALandscapeProxy::FRawMeshExportParams::FRawMeshExportParams()
```

Явное объявление · строки 1468–1468

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1451038"></a>

## ALandscapeProxy::FRawMeshExportParams::GetUVConfiguration

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1469 · prototype

```
const FUVConfiguration & ALandscapeProxy::FRawMeshExportParams::GetUVConfiguration(int32 InComponentIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1451039"></a>

## ALandscapeProxy::FRawMeshExportParams::GetMaterialSlotName

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1470 · prototype

```
const FName & ALandscapeProxy::FRawMeshExportParams::GetMaterialSlotName(int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452258)

<a id="sym-1451040"></a>

## ALandscapeProxy::FRawMeshExportParams::GetNumUVChannelsNeeded

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1471 · prototype

```
int32 ALandscapeProxy::FRawMeshExportParams::GetNumUVChannelsNeeded() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452259)

<a id="sym-1451041"></a>

## ALandscapeProxy::ExportToRawMesh

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1509 · prototype

```
bool ALandscapeProxy::ExportToRawMesh(const FRawMeshExportParams & InExportParams,FMeshDescription & OutRawMesh) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452264)

Комментарий исходника

```
Exports landscape geometry into a raw mesh according to the export params

@param InExportParams - Details about what should be exported and how
@param OutRawMesh - Resulting raw mesh
@return true if successful
```

<a id="sym-1451042"></a>

## ALandscapeProxy::MakeAsyncNaniteBuildData

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1511 · prototype

```
TSharedRef<UE::Landscape::Nanite::FAsyncBuildData> ALandscapeProxy::MakeAsyncNaniteBuildData(int32 InLODToExport,const TArray<ULandscapeComponent * > & ComponentsToExport) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452262)

<a id="sym-1451043"></a>

## ALandscapeProxy::ExportToRawMeshDataCopy

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1513 · prototype

```
bool ALandscapeProxy::ExportToRawMeshDataCopy(const FRawMeshExportParams & InExportParams,FMeshDescription & OutRawMesh,const UE::Landscape::Nanite::FAsyncBuildData & AsyncData) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452265)

<a id="sym-1451044"></a>

## ALandscapeProxy::CheckGenerateMobilePlatformData

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1515 · prototype

```
void ALandscapeProxy::CheckGenerateMobilePlatformData(bool bIsCooking,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451476)

<a id="sym-1451045"></a>

## ALandscapeProxy::IsNaniteMeshUpToDate

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1518 · prototype

```
bool ALandscapeProxy::IsNaniteMeshUpToDate() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451477)

Комментарий исходника

```
Returns true if the Nanite representation is missing or outdated
```

<a id="sym-1451046"></a>

## ALandscapeProxy::UpdateNaniteRepresentation

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1524 · prototype

```
void ALandscapeProxy::UpdateNaniteRepresentation(const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451481)

Комментарий исходника

```
Update Nanite representation if it's missing or outdated. 
 Important note : despite what the name might imply when compared with UpdateNaniteRepresentationAsync, this is not necessarily a synchronous call. If waiting for completion
 is absolutely needed, it should be performed by ULandscapeSubsystem::FinishAllNaniteBuildsInFlightNow.
```

<a id="sym-1451047"></a>

## ALandscapeProxy::UpdateNaniteRepresentationAsync

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1527 · prototype

```
FGraphEventRef ALandscapeProxy::UpdateNaniteRepresentationAsync(const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451478)

Комментарий исходника

```
Update Nanite representation if it's missing or outdated Async
```

<a id="sym-1451048"></a>

## ALandscapeProxy::InvalidateNaniteRepresentation

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1534 · prototype

```
void ALandscapeProxy::InvalidateNaniteRepresentation(bool bInCheckContentId)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451482)

Комментарий исходника

```
Invalidate and disable Nanite representation until a subsequent rebuild occurs

@param bInCheckContentId - If true, only invalidate when the content Id of the proxy mismatches with the Nanite representation
```

<a id="sym-1451049"></a>

## ALandscapeProxy::InvalidateOrUpdateNaniteRepresentation

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1541 · prototype

```
void ALandscapeProxy::InvalidateOrUpdateNaniteRepresentation(bool bInCheckContentId,const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451483)

Комментарий исходника

```
Invalidate Nanite representation or rebuild it in case live update is active :

@param bInCheckContentId - If true, only invalidate when the content Id of the proxy mismatches with the Nanite representation
```

<a id="sym-1451050"></a>

## ALandscapeProxy::GetBoundingRect

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1544 · prototype

```
FIntRect ALandscapeProxy::GetBoundingRect() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452272)

Комментарий исходника

```
@return Current size of bounding rectangle in quads space
```

<a id="sym-1451051"></a>

## ALandscapeProxy::CreateLandscapeTexture

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1547 · prototype

```
UTexture2D * ALandscapeProxy::CreateLandscapeTexture(int32 InSizeX,int32 InSizeY,TextureGroup InLODGroup,ETextureSourceFormat InFormat,UObject * OptionalOverrideOuter=nullptr,bool bCompress=false,bool bMipChain=true) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452379)

Комментарий исходника

```
Creates a Texture2D for use by this landscape proxy or one of its components. If OptionalOverrideOuter is not specified, the proxy is used.
```

<a id="sym-1451052"></a>

## ALandscapeProxy::CreateLandscapeTextureArray

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1550 · prototype

```
UTexture2DArray * ALandscapeProxy::CreateLandscapeTextureArray(int32 InSizeX,int32 InSizeY,int32 Slices,TextureGroup InLODGroup,ETextureSourceFormat InFormat,UObject * OptionalOverrideOuter=nullptr)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452380)

Комментарий исходника

```
Creates a Texture2DArray for use by this landscape proxy or one of its components. If OptionalOverrideOuter is not specified, the proxy is used.
```

<a id="sym-1451053"></a>

## ALandscapeProxy::CreateLandscapeToolTexture

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1553 · prototype

```
UTexture2D * ALandscapeProxy::CreateLandscapeToolTexture(int32 InSizeX,int32 InSizeY,TextureGroup InLODGroup,ETextureSourceFormat InFormat) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452381)

Комментарий исходника

```
Creates a Texture2D for use by this landscape proxy or one of its components for tools .
```

<a id="sym-1451054"></a>

## ALandscapeProxy::CreateWeightmapUsage

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1556 · prototype

```
ULandscapeWeightmapUsage * ALandscapeProxy::CreateWeightmapUsage()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452382)

Комментарий исходника

```
Creates a LandscapeWeightMapUsage object outered to this proxy.
```

<a id="sym-1451055"></a>

## ALandscapeProxy::RemoveOverlappingComponent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1559 · prototype

```
void ALandscapeProxy::RemoveOverlappingComponent(ULandscapeComponent * Component)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452383)

Комментарий исходника

```
remove an overlapping component. Called from MapCheck.
```

<a id="sym-1451056"></a>

## ALandscapeProxy::SampleRTData

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1565 · prototype

```
TArray<FLinearColor> ALandscapeProxy::SampleRTData(UTextureRenderTarget2D * InRenderTarget,FLinearColor InRect)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452384)

Комментарий исходника

```
Samples an array of values from a Texture Render Target 2D. 
Only works in the editor
```

<a id="sym-1451057"></a>

## ALandscapeProxy::LandscapeImportHeightmapFromRenderTarget

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1575 · prototype

```
bool ALandscapeProxy::LandscapeImportHeightmapFromRenderTarget(UTextureRenderTarget2D * InRenderTarget,bool InImportHeightFromRGChannel=false,int32 InEditLayerIndex=0)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452385)

Комментарий исходника

```
Overwrites a landscape heightmap with render target data
@param InRenderTarget - Valid render target with a format of RTF_RGBA16f, RTF_RGBA32f or RTF_RGBA8
@param InImportHeightFromRGChannel - Only relevant when using format RTF_RGBA16f or RTF_RGBA32f, and will tell us if we should import the height data from the R channel only of the Render target or from R & G. 
								   Note that using RTF_RGBA16f with InImportHeightFromRGChannel == false, could have precision loss
Only works in the editor
```

<a id="sym-1451058"></a>

## ALandscapeProxy::LandscapeImportWeightmapFromRenderTarget

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1582 · prototype

```
bool ALandscapeProxy::LandscapeImportWeightmapFromRenderTarget(UTextureRenderTarget2D * InRenderTarget,FName InLayerName,int32 InEditLayerIndex=0)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452394)

Комментарий исходника

```
Overwrites a landscape weightmap with render target data
Only works in the editor
```

<a id="sym-1451059"></a>

## ALandscapeProxy::LandscapeExportWeightmapToRenderTarget

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1586 · prototype

```
bool ALandscapeProxy::LandscapeExportWeightmapToRenderTarget(UTextureRenderTarget2D * InRenderTarget,FName InLayerName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452395)

<a id="sym-1451060"></a>

## ALandscapeProxy::HasLayersContent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1589 · prototype

```
bool ALandscapeProxy::HasLayersContent() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453018)

<a id="sym-1451061"></a>

## ALandscapeProxy::CanHaveLayersContent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1592 · prototype

```
bool ALandscapeProxy::CanHaveLayersContent() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453017)

<a id="sym-1451062"></a>

## ALandscapeProxy::UpdateCachedHasLayersContent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1595 · prototype

```
void ALandscapeProxy::UpdateCachedHasLayersContent(bool InCheckComponentDataIntegrity=false)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453019)

<a id="sym-1451063"></a>

## ALandscapeProxy::GetAsyncWorkMonitor

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1597 · function

```
FAsyncWorkMonitor & ALandscapeProxy::GetAsyncWorkMonitor()
```

Границы Ctags · строки 1597–1597

```
1597 Возвращает AsyncWorkMonitor
```

<a id="sym-1451064"></a>

## ALandscapeProxy::DeleteUnusedLayers

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1603 · prototype

```
void ALandscapeProxy::DeleteUnusedLayers()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453021)

Комментарий исходника

```
Delete all unused layers in components. Warning: any update of the component could re-introduce them.
```

<a id="sym-1451065"></a>

## ALandscapeProxy::AddTargetLayer

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1609 · prototype

```
FLandscapeTargetLayerSettings & ALandscapeProxy::AddTargetLayer()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451815)

Комментарий исходника

```
Add a TargetLayer with a unique name and no layer object info
```

<a id="sym-1451066"></a>

## ALandscapeProxy::AddTargetLayer

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1612 · prototype

```
FLandscapeTargetLayerSettings & ALandscapeProxy::AddTargetLayer(const FName & Name,const FLandscapeTargetLayerSettings & TargetLayerSettings,bool bPostEditChange=true)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451816)

Комментарий исходника

```
Add a TargetLayer with the given name or a generated unique name if the given name is invalid
```

<a id="sym-1451067"></a>

## ALandscapeProxy::GenerateUniqueTargetLayerName

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1615 · prototype

```
const FName ALandscapeProxy::GenerateUniqueTargetLayerName() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451817)

Комментарий исходника

```
Generate a unique TargetLayer name
```

<a id="sym-1451068"></a>

## ALandscapeProxy::UpdateTargetLayer

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1618 · prototype

```
bool ALandscapeProxy::UpdateTargetLayer(const FName & Name,const FLandscapeTargetLayerSettings & TargetLayerSettings,bool bPostEditChange=true)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451818)

Комментарий исходника

```
Update a existing Target Layer
```

<a id="sym-1451069"></a>

## ALandscapeProxy::RemoveTargetLayer

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1622 · prototype

```
bool ALandscapeProxy::RemoveTargetLayer(const FName & Name,bool bPostEditChange=true)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451814)

Комментарий исходника

```
Remove Named TargetLayer,
Returns true if a layer has been removed.
```

<a id="sym-1451070"></a>

## ALandscapeProxy::HasTargetLayer

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1625 · prototype

```
bool ALandscapeProxy::HasTargetLayer(const FName & Name) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451819)

Комментарий исходника

```
Query if a TargetLayer exists by Name or by checking the ULandscapeLayerInfoObject in  TargetLayerSettings
```

<a id="sym-1451071"></a>

## ALandscapeProxy::HasTargetLayer

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1626 · prototype

```
bool ALandscapeProxy::HasTargetLayer(const FLandscapeTargetLayerSettings & TargetLayerSettings) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451820)

<a id="sym-1451072"></a>

## ALandscapeProxy::HasTargetLayer

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1627 · prototype

```
bool ALandscapeProxy::HasTargetLayer(const ULandscapeLayerInfoObject * LayerInfoObject) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451821)

<a id="sym-1451073"></a>

## ALandscapeProxy::GetTargetLayers

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1630 · prototype

```
const TMap<FName,FLandscapeTargetLayerSettings> & ALandscapeProxy::GetTargetLayers() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451822)

Комментарий исходника

```
All the Target layers
```

<a id="sym-1451074"></a>

## ALandscapeProxy::GetValidTargetLayerObjects

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1631 · prototype

```
TSet<ULandscapeLayerInfoObject * > ALandscapeProxy::GetValidTargetLayerObjects() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451823)

<a id="sym-1451075"></a>

## ALandscapeProxy::AddLayer

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1641 · prototype

```
bool ALandscapeProxy::AddLayer(const FGuid & InLayerGuid)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453026)

Комментарий исходника

```
Add Layer if it doesn't exist yet.
@return True if layer was added.
```

<a id="sym-1451076"></a>

## ALandscapeProxy::DeleteLayer

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1645 · prototype

```
void ALandscapeProxy::DeleteLayer(const FGuid & InLayerGuid)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453027)

Комментарий исходника

```
Delete Layer.
```

<a id="sym-1451077"></a>

## ALandscapeProxy::RemoveObsoleteEditLayers

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1651 · prototype

```
bool ALandscapeProxy::RemoveObsoleteEditLayers(bool bShowMapCheckWarning)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453024)

Комментарий исходника

```
Removes Obsolete Edit layer data from all landscape components
@param bShowMapCheckWarning When true, opens MapCheck to display a log for each edit layer removed
@return True if some layers were removed.
```

<a id="sym-1451078"></a>

## ALandscapeProxy::RemoveObsoleteLayers

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1654 · prototype

```
bool ALandscapeProxy::RemoveObsoleteLayers(const TSet<FGuid> & InExistingLayers)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453023)

<a id="sym-1451079"></a>

## ALandscapeProxy::GetObsoleteEditLayersInComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1657 · prototype

```
TMap<FGuid,FName> ALandscapeProxy::GetObsoleteEditLayersInComponents()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453025)

Комментарий исходника

```
Returns a map of this Proxy's LandscapeComponents obsolete edit layers Guids to Debug Names
```

<a id="sym-1451080"></a>

## ALandscapeProxy::InitializeLayerWithEmptyContent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1660 · prototype

```
void ALandscapeProxy::InitializeLayerWithEmptyContent(const FGuid & InLayerGuid)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453028)

Комментарий исходника

```
Initialize Layer with empty content if it hasn't been initialized yet.
```

<a id="sym-1451081"></a>

## ALandscapeProxy::FixupOverriddenSharedProperties

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1663 · function

```
void ALandscapeProxy::FixupOverriddenSharedProperties()
```

AST · строки 1663–1663

```
1663 Пустое тело функции.
```

<a id="sym-1451082"></a>

## ALandscapeProxy::CheckOverriddenSharedProperties

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1666 · function

```
void ALandscapeProxy::CheckOverriddenSharedProperties()
```

AST · строки 1666–1666

```
1666 Пустое тело функции.
```

<a id="sym-1451083"></a>

## ALandscapeProxy::SynchronizeUnmarkedSharedProperties

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1673 · prototype

```
TArray<FName> ALandscapeProxy::SynchronizeUnmarkedSharedProperties(ALandscapeProxy * InLandscape)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453029)

Комментарий исходника

```
Synchronizes all shared properties that cannot be marked by regular meta tags.
@param The landscape to use as a template.
@return An array containing all synchronized properties.
```

<a id="sym-1451084"></a>

## ALandscapeProxy::GetGrassUpdateInterval

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1686 · function

```
int32 ALandscapeProxy::GetGrassUpdateInterval() const
```

AST · строки 1686–1696

```
1688 Ветка препроцессора — #if WITH_EDITOR
1690   Если (GLandscapeEditModeActive)
1692     Возвращает 1
1695 Возвращает GrassUpdateInterval
```

<a id="sym-1451085"></a>

## ALandscapeProxy::GenerateUniqueLandscapeTextureName

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1699 · prototype

```
FName ALandscapeProxy::GenerateUniqueLandscapeTextureName(UObject * InOuter,TextureGroup InLODGroup) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452378)

<a id="sym-1451086"></a>

## ALandscapeProxy::CreateNaniteComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1703 · prototype

```
void ALandscapeProxy::CreateNaniteComponents(int32 NumComponents)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451794)

Комментарий исходника

```
Create Blank Nanite Component
```

<a id="sym-1451087"></a>

## ALandscapeProxy::SetSourceComponentsForNaniteComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1709 · prototype

```
void ALandscapeProxy::SetSourceComponentsForNaniteComponents(bool bSetEmptyComponentsOnly=false) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451804)

Комментарий исходника

```
Sets the source landscape components for each nanite component in this proxy
@param bSetEmptyComponentsOnly When true, only update nanite components with no source landscape components
```

<a id="sym-1451088"></a>

## ALandscapeProxy::OnLayerInfoObjectDataChanged

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1711 · prototype

```
void ALandscapeProxy::OnLayerInfoObjectDataChanged(const FOnLandscapeLayerInfoDataChangedParams & InParams)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451807)

<a id="sym-1451089"></a>

## ALandscapeProxy::PostLoadFixupLandscapeGuidsIfInstanced

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1714 · prototype

```
void ALandscapeProxy::PostLoadFixupLandscapeGuidsIfInstanced()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451670)

<a id="sym-1451090"></a>

## ALandscapeProxy::InstallOrUpdateTextureUserDatas

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1717 · prototype

```
void ALandscapeProxy::InstallOrUpdateTextureUserDatas(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451564)

<a id="sym-1451091"></a>

## ALandscapeProxy::GetLandscapeProxies

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1722 · function

```
const TArray<ALandscapeProxy * > & ALandscapeProxy::GetLandscapeProxies()
```

Границы Ctags · строки 1722–1722

```
1722 Возвращает LandscapeProxies
```

<a id="sym-1451092"></a>

## ALandscapeProxy::HasEditLayersDataOnLoad

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1724 · function

```
bool ALandscapeProxy::HasEditLayersDataOnLoad() const
```

AST · строки 1724–1727

```
1726 Возвращает bHasEditLayersOnLoad
```

<a id="sym-1451093"></a>

## FLandscapePhysicalMaterialBuilder::FLandscapePhysicalMaterialBuilder

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1756 · prototype

```
FLandscapePhysicalMaterialBuilder::FLandscapePhysicalMaterialBuilder(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451797)

<a id="sym-1451094"></a>

## FLandscapePhysicalMaterialBuilder::Build

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1757 · prototype

```
void FLandscapePhysicalMaterialBuilder::Build(UE::Landscape::EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451798)

<a id="sym-1451095"></a>

## FLandscapePhysicalMaterialBuilder::GetOudatedPhysicalMaterialComponentsCount

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1758 · prototype

```
int32 FLandscapePhysicalMaterialBuilder::GetOudatedPhysicalMaterialComponentsCount()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451799)

<a id="sym-1451096"></a>

## FLandscapeProxyComponentDataChangedParams::FLandscapeProxyComponentDataChangedParams

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1770 · prototype

```
FLandscapeProxyComponentDataChangedParams::FLandscapeProxyComponentDataChangedParams(const TSet<ULandscapeComponent * > & InComponents)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451833)

<a id="sym-1451097"></a>

## FLandscapeProxyComponentDataChangedParams::ForEachComponent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1771 · prototype

```
void FLandscapeProxyComponentDataChangedParams::ForEachComponent(TFunctionRef<void (const ULandscapeComponent *)> Func) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451834)

<a id="sym-1451098"></a>

## FLandscapeProxyComponentDataChangedParams::GetComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1772 · function

```
const TArray<ULandscapeComponent * > & FLandscapeProxyComponentDataChangedParams::GetComponents() const
```

Границы Ctags · строки 1772–1772

```
1772 Возвращает Components
```

<a id="sym-1451099"></a>

## DEFINE_ACTORDESC_TYPE

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1778 · prototype

```
DEFINE_ACTORDESC_TYPE(ALandscapeProxy,FLandscapeActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-1451100"></a>

## ALandscapeSplineActor::GetLandscapeGuid

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 30 · function

```
FGuid ALandscapeSplineActor::GetLandscapeGuid() const
```

AST · строки 30–30

```
30 Возвращает LandscapeGuid
```

<a id="sym-1451101"></a>

## ALandscapeSplineActor::GetSplinesComponent

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 31 · prototype

```
ULandscapeSplinesComponent * ALandscapeSplineActor::GetSplinesComponent() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453907)

<a id="sym-1451102"></a>

## ALandscapeSplineActor::LandscapeActorToWorld

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 32 · prototype

```
FTransform ALandscapeSplineActor::LandscapeActorToWorld() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453908)

<a id="sym-1451103"></a>

## ALandscapeSplineActor::GetLandscapeInfo

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 33 · prototype

```
ULandscapeInfo * ALandscapeSplineActor::GetLandscapeInfo() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453909)

<a id="sym-1451104"></a>

## ALandscapeSplineActor::UpdateSharedProperties

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 34 · prototype

```
void ALandscapeSplineActor::UpdateSharedProperties(ULandscapeInfo * InLandscapeInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453910)

<a id="sym-1451105"></a>

## ALandscapeSplineActor::IsSplineOwnerValid

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 35 · prototype

```
bool ALandscapeSplineActor::IsSplineOwnerValid() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453911)

<a id="sym-1451106"></a>

## ALandscapeSplineActor::ShouldPartitionSpline

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 38 · prototype

```
bool ALandscapeSplineActor::ShouldPartitionSpline() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453923)

<a id="sym-1451107"></a>

## ALandscapeSplineActor::HasGeneratedLandscapeSplineMeshesActors

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 39 · prototype

```
bool ALandscapeSplineActor::HasGeneratedLandscapeSplineMeshesActors() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453924)

<a id="sym-1451108"></a>

## ALandscapeSplineActor::SetLandscapeGuid

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 40 · prototype

```
void ALandscapeSplineActor::SetLandscapeGuid(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453914)

<a id="sym-1451109"></a>

## ALandscapeSplineActor::GetActorDescProperties

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 41 · prototype

```
void ALandscapeSplineActor::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453912)

<a id="sym-1451110"></a>

## ALandscapeSplineActor::GetSharedProperties

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 43 · prototype

```
void ALandscapeSplineActor::GetSharedProperties(ULandscapeInfo * InLandscapeInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453913)

<a id="sym-1451111"></a>

## ALandscapeSplineActor::Destroyed

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 45 · prototype

```
void ALandscapeSplineActor::Destroyed()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453916)

<a id="sym-1451112"></a>

## ALandscapeSplineActor::PostRegisterAllComponents

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 46 · prototype

```
void ALandscapeSplineActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453917)

<a id="sym-1451113"></a>

## ALandscapeSplineActor::UnregisterAllComponents

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 47 · prototype

```
void ALandscapeSplineActor::UnregisterAllComponents(bool bForReregister=false)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453919)

<a id="sym-1451114"></a>

## ALandscapeSplineActor::PostEditMove

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 48 · prototype

```
void ALandscapeSplineActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453921)

<a id="sym-1451115"></a>

## ALandscapeSplineActor::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 49 · prototype

```
void ALandscapeSplineActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453920)

<a id="sym-1451116"></a>

## ALandscapeSplineActor::EditorCanAttachTo

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 50 · function

```
bool ALandscapeSplineActor::EditorCanAttachTo(const AActor * InParent,FText & OutReason) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1451117"></a>

## ALandscapeSplineActor::GetSceneOutlinerParent

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 51 · prototype

```
AActor * ALandscapeSplineActor::GetSceneOutlinerParent() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453922)

<a id="sym-1451118"></a>

## ALandscapeSplineActor::SupportsForeignSplineMesh

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 52 · function

```
bool ALandscapeSplineActor::SupportsForeignSplineMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1451119"></a>

## ALandscapeSplineActor::CreateSplineComponent

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 55 · function

```
void ALandscapeSplineActor::CreateSplineComponent()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает check(false)
```

<a id="sym-1451120"></a>

## ALandscapeSplineActor::CreateSplineComponent

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 56 · function

```
void ALandscapeSplineActor::CreateSplineComponent(const FVector & Scale3D)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает check(false)
```

<a id="sym-1451121"></a>

## ALandscapeSplineActor::SetLandscapeActor

Source/Runtime/Landscape/Classes/LandscapeSplineActor.h, строка 59 · prototype

```
void ALandscapeSplineActor::SetLandscapeActor(ALandscape * InLandscapeActor)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453915)

<a id="sym-1451122"></a>

## FLandscapeSplineConnection::FLandscapeSplineConnection

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 24 · function

```
GENERATED_USTRUCT_BODY () FLandscapeSplineConnection::FLandscapeSplineConnection()
```

AST · строки 24–24

```
24 Инициализирует — : Segment(nullptr), End(0)
24 Пустое тело функции.
```

<a id="sym-1451123"></a>

## FLandscapeSplineConnection::FLandscapeSplineConnection

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 26 · function

```
FLandscapeSplineConnection::FLandscapeSplineConnection(ULandscapeSplineSegment * InSegment,int32 InEnd)
```

AST · строки 26–30

```
27 Инициализирует — : Segment(InSegment) , End(InEnd)
29 Пустое тело функции.
```

<a id="sym-1451124"></a>

## FLandscapeSplineConnection::operator ==

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 32 · function

```
bool FLandscapeSplineConnection::operator ==(const FLandscapeSplineConnection & rhs) const
```

AST · строки 32–35

```
34 Возвращает Segment == rhs.Segment && End == rhs.End
```

<a id="sym-1451125"></a>

## FLandscapeSplineConnection::GetNearConnection

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 45 · prototype

```
FLandscapeSplineSegmentConnection & FLandscapeSplineConnection::GetNearConnection() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454053)

<a id="sym-1451126"></a>

## FLandscapeSplineConnection::GetFarConnection

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 46 · prototype

```
FLandscapeSplineSegmentConnection & FLandscapeSplineConnection::GetFarConnection() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454054)

<a id="sym-1451127"></a>

## ULandscapeSplineControlPoint::GetBounds

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 240 · function

```
const FBox & ULandscapeSplineControlPoint::GetBounds() const
```

Границы Ctags · строки 240–240

```
240 Возвращает Bounds
```

<a id="sym-1451128"></a>

## ULandscapeSplineControlPoint::GetPoints

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 241 · function

```
const TArray<FLandscapeSplineInterpPoint> & ULandscapeSplineControlPoint::GetPoints() const
```

Границы Ctags · строки 241–241

```
241 Возвращает Points
```

<a id="sym-1451129"></a>

## ULandscapeSplineControlPoint::SupportsForeignSplineMesh

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 244 · prototype

```
bool ULandscapeSplineControlPoint::SupportsForeignSplineMesh() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454055)

<a id="sym-1451130"></a>

## ULandscapeSplineControlPoint::GetBestConnectionTo

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 247 · prototype

```
FName ULandscapeSplineControlPoint::GetBestConnectionTo(FVector Destination) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454056)

Комментарий исходника

```
Get the name of the best connection point (socket) to use for a particular destination
```

<a id="sym-1451131"></a>

## ULandscapeSplineControlPoint::GetConnectionLocalLocationAndRotation

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 250 · prototype

```
void ULandscapeSplineControlPoint::GetConnectionLocalLocationAndRotation(FName SocketName,OUT FVector & OutLocation,OUT FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454057)

Комментарий исходника

```
Get the location and rotation of a connection point (socket) in spline space
```

<a id="sym-1451132"></a>

## ULandscapeSplineControlPoint::GetConnectionLocationAndRotation

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 253 · prototype

```
void ULandscapeSplineControlPoint::GetConnectionLocationAndRotation(FName SocketName,OUT FVector & OutLocation,OUT FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454058)

Комментарий исходника

```
Get the location and rotation of a connection point (socket) in spline space
```

<a id="sym-1451133"></a>

## ULandscapeSplineControlPoint::IsSplineSelected

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 255 · function

```
bool ULandscapeSplineControlPoint::IsSplineSelected() const
```

AST · строки 255–255

```
255 Возвращает bSelected
```

<a id="sym-1451134"></a>

## ULandscapeSplineControlPoint::SetSplineSelected

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 256 · prototype

```
void ULandscapeSplineControlPoint::SetSplineSelected(bool bInSelected)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454059)

<a id="sym-1451135"></a>

## ULandscapeSplineControlPoint::AutoCalcRotation

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 259 · prototype

```
void ULandscapeSplineControlPoint::AutoCalcRotation(bool bAlwaysRotateForward)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454060)

Комментарий исходника

```
Calculates rotation from connected segments
```

<a id="sym-1451136"></a>

## ULandscapeSplineControlPoint::AutoFlipTangents

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 262 · prototype

```
void ULandscapeSplineControlPoint::AutoFlipTangents()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454061)

<a id="sym-1451137"></a>

## ULandscapeSplineControlPoint::AutoSetConnections

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 264 · prototype

```
void ULandscapeSplineControlPoint::AutoSetConnections(bool bIncludingValid)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454062)

<a id="sym-1451138"></a>

## ULandscapeSplineControlPoint::GetForeignMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 266 · prototype

```
TMap<ULandscapeSplinesComponent *,UControlPointMeshComponent * > ULandscapeSplineControlPoint::GetForeignMeshComponents()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454063)

<a id="sym-1451139"></a>

## ULandscapeSplineControlPoint::UpdateSplinePoints

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 269 · prototype

```
void ULandscapeSplineControlPoint::UpdateSplinePoints(bool bUpdateCollision=true,bool bUpdateAttachedSegments=true,bool bUpdateMeshLevel=false)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454064)

Комментарий исходника

```
Update spline points
```

<a id="sym-1451140"></a>

## ULandscapeSplineControlPoint::UpdateSplineMeshSelectionState

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 272 · prototype

```
void ULandscapeSplineControlPoint::UpdateSplineMeshSelectionState()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454066)

Комментарий исходника

```
Update spline mesh selection state
```

<a id="sym-1451141"></a>

## ULandscapeSplineControlPoint::DeleteSplinePoints

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 275 · prototype

```
void ULandscapeSplineControlPoint::DeleteSplinePoints()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454067)

Комментарий исходника

```
Delete spline points
```

<a id="sym-1451142"></a>

## ULandscapeSplineControlPoint::GetForeignWorld

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 277 · function

```
const TSoftObjectPtr<UWorld> & ULandscapeSplineControlPoint::GetForeignWorld() const
```

Границы Ctags · строки 277–277

```
277 Возвращает ForeignWorld
```

<a id="sym-1451143"></a>

## ULandscapeSplineControlPoint::GetModificationKey

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 278 · function

```
FGuid ULandscapeSplineControlPoint::GetModificationKey() const
```

AST · строки 278–278

```
278 Возвращает ModificationKey
```

<a id="sym-1451144"></a>

## ULandscapeSplineControlPoint::GetCollisionProfileName

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 280 · prototype

```
FName ULandscapeSplineControlPoint::GetCollisionProfileName() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454068)

<a id="sym-1451145"></a>

## ULandscapeSplineControlPoint::Serialize

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 284 · prototype

```
void ULandscapeSplineControlPoint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454051)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1451146"></a>

## ULandscapeSplineControlPoint::PostLoad

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 285 · prototype

```
void ULandscapeSplineControlPoint::PostLoad()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454052)

<a id="sym-1451147"></a>

## ULandscapeSplineControlPoint::PostEditUndo

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 287 · prototype

```
void ULandscapeSplineControlPoint::PostEditUndo()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454069)

<a id="sym-1451148"></a>

## ULandscapeSplineControlPoint::PostDuplicate

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 288 · prototype

```
void ULandscapeSplineControlPoint::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454070)

<a id="sym-1451149"></a>

## ULandscapeSplineControlPoint::PostEditImport

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 289 · prototype

```
void ULandscapeSplineControlPoint::PostEditImport()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454071)

<a id="sym-1451150"></a>

## ULandscapeSplineControlPoint::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 290 · prototype

```
void ULandscapeSplineControlPoint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454072)

<a id="sym-1451151"></a>

## ULandscapeSplineControlPoint::IsCapturingAsRootObjectForTransaction

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 291 · function

```
bool ULandscapeSplineControlPoint::IsCapturingAsRootObjectForTransaction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 291–291

```
291 Возвращает true
```

<a id="sym-1451152"></a>

## ULandscapeSplineControlPoint::GetOuterSafe

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 297 · prototype

```
ULandscapeSplinesComponent * ULandscapeSplineControlPoint::GetOuterSafe() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454101)

Комментарий исходника

```
Use GetOuterSafe instead of GetOuterULandscapeSplinesComponent if there is any danger that this point has been deleted (via DeleteSplinePoints).
This will return nullptr in that case, because the outer is no longer a ULandscapeSplinesComponent
```

<a id="sym-1451153"></a>

## ULandscapeSplineControlPoint::GetOuterChecked

Source/Runtime/Landscape/Classes/LandscapeSplineControlPoint.h, строка 299 · prototype

```
ULandscapeSplinesComponent * ULandscapeSplineControlPoint::GetOuterChecked() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454102)

Комментарий исходника

```
Use GetOuterChecked when the call is always expected to succeed.  Will assert if it fails.
```

<a id="sym-1451154"></a>

## ALandscapeSplineMeshesActor::CreateStaticMeshComponent

Source/Runtime/Landscape/Classes/LandscapeSplineMeshesActor.h, строка 26 · prototype

```
class:UStaticMeshComponent * ALandscapeSplineMeshesActor::CreateStaticMeshComponent(const TSubclassOf<class UStaticMeshComponent> & InComponentClass)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453928)

<a id="sym-1451155"></a>

## ALandscapeSplineMeshesActor::ClearStaticMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplineMeshesActor.h, строка 27 · prototype

```
void ALandscapeSplineMeshesActor::ClearStaticMeshComponents()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453929)

<a id="sym-1451156"></a>

## ALandscapeSplineMeshesActor::CheckForErrors

Source/Runtime/Landscape/Classes/LandscapeSplineMeshesActor.h, строка 30 · prototype

```
void ALandscapeSplineMeshesActor::CheckForErrors()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453930)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1451157"></a>

## ALandscapeSplineMeshesActor::GetReferencedContentObjects

Source/Runtime/Landscape/Classes/LandscapeSplineMeshesActor.h, строка 31 · prototype

```
bool ALandscapeSplineMeshesActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453931)

<a id="sym-1451158"></a>

## ALandscapeSplineMeshesActor::IsRuntimeOnly

Source/Runtime/Landscape/Classes/LandscapeSplineMeshesActor.h, строка 32 · function

```
bool ALandscapeSplineMeshesActor::IsRuntimeOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1451159"></a>

## ALandscapeSplineMeshesActor::GetDefaultGridSize

Source/Runtime/Landscape/Classes/LandscapeSplineMeshesActor.h, строка 36 · prototype

```
uint32 ALandscapeSplineMeshesActor::GetDefaultGridSize(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453927)

Комментарий исходника

```
~ Begin APartitionActor Interface
```

<a id="sym-1451160"></a>

## ALandscapeSplineMeshesActor::GetGridGuid

Source/Runtime/Landscape/Classes/LandscapeSplineMeshesActor.h, строка 37 · function

```
FGuid ALandscapeSplineMeshesActor::GetGridGuid() const
```

AST · строки 37–37

```
37 Возвращает GridGuid
```

<a id="sym-1451161"></a>

## ALandscapeSplineMeshesActor::SetGridGuid

Source/Runtime/Landscape/Classes/LandscapeSplineMeshesActor.h, строка 40 · function

```
void ALandscapeSplineMeshesActor::SetGridGuid(const FGuid & InGuid)
```

Выполняет присваивание GridGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в GridGuid значение InGuid
```

<a id="sym-1451162"></a>

## ALandscapeSplineMeshesActor::GetStaticMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplineMeshesActor.h, строка 43 · prototype

```
const TArray<class UStaticMeshComponent * > & ALandscapeSplineMeshesActor::GetStaticMeshComponents() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453926)

<a id="sym-1451163"></a>

## ALandscapeSplineMeshesActor::GetDetailedInfoInternal

Source/Runtime/Landscape/Classes/LandscapeSplineMeshesActor.h, строка 47 · prototype

```
FString ALandscapeSplineMeshesActor::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453932)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1451164"></a>

## FLandscapeSplineInterpPoint::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 24 · prototype

```
FLandscapeSplineInterpPoint::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1451165"></a>

## FLandscapeSplineInterpPoint::FLandscapeSplineInterpPoint

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 67 · function

```
FLandscapeSplineInterpPoint::FLandscapeSplineInterpPoint()
```

AST · строки 67–79

```
68 Инициализирует — : Center(ForceInitToZero) , Left(ForceInitToZero) , Right(ForceInitToZero) , FalloffLeft(ForceInitToZero) , FalloffRight(ForceInitToZero) , LayerLeft(ForceInitToZero) , LayerRight(ForceInitToZero) , LayerFalloffLeft(ForceInitToZero) , LayerFalloffRight(ForceInitToZero) , StartEndFalloff(0.0f)
78 Пустое тело функции.
```

<a id="sym-1451166"></a>

## FLandscapeSplineInterpPoint::FLandscapeSplineInterpPoint

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 81 · function

```
FLandscapeSplineInterpPoint::FLandscapeSplineInterpPoint(FVector InCenter,FVector InLeft,FVector InRight,FVector InFalloffLeft,FVector InFalloffRight,FVector InLayerLeft,FVector InLayerRight,FVector InLayerFalloffLeft,FVector InLayerFalloffRight,float InStartEndFalloff)
```

AST · строки 81–93

```
81 Инициализирует — : Center(InCenter), Left(InLeft), Right(InRight), FalloffLeft(InFalloffLeft), FalloffRight(InFalloffRight), LayerLeft(InLayerLeft), LayerRight(InLayerRight), LayerFalloffLeft(InLayerFalloffLeft), LayerFalloffRight(InLayerFalloffRight), StartEndFalloff(InStartEndFalloff)
92 Пустое тело функции.
```

<a id="sym-1451167"></a>

## FLandscapeSplineSegmentConnection::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 99 · prototype

```
FLandscapeSplineSegmentConnection::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1451168"></a>

## FLandscapeSplineSegmentConnection::FLandscapeSplineSegmentConnection

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 113 · function

```
FLandscapeSplineSegmentConnection::FLandscapeSplineSegmentConnection()
```

AST · строки 113–118

```
114 Инициализирует — : ControlPoint(nullptr) , TangentLen(0.0f) , SocketName(NAME_None)
117 Пустое тело функции.
```

<a id="sym-1451169"></a>

## FLandscapeSplineMeshEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 133 · prototype

```
FLandscapeSplineMeshEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1451170"></a>

## FLandscapeSplineMeshEntry::FLandscapeSplineMeshEntry

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 175 · function

```
FLandscapeSplineMeshEntry::FLandscapeSplineMeshEntry()
```

AST · строки 175–187

```
175 Инициализирует — : Mesh(nullptr), MaterialOverrides(), bCenterH(true), CenterAdjust(0, 0), bScaleToWidth(true), bNoZScaling(false), Scale(1,1,1), Orientation_DEPRECATED(LSMO_YUp), ForwardAxis(ESplineMeshAxis::X), UpAxis(ESplineMeshAxis::Z)
186 Пустое тело функции.
```

<a id="sym-1451171"></a>

## FLandscapeSplineMeshEntry::IsValid

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 189 · prototype

```
bool FLandscapeSplineMeshEntry::IsValid() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454082)

<a id="sym-1451172"></a>

## ULandscapeSplineSegment::GetBounds

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 343 · function

```
const FBox & ULandscapeSplineSegment::GetBounds() const
```

Границы Ctags · строки 343–343

```
343 Возвращает Bounds
```

<a id="sym-1451173"></a>

## ULandscapeSplineSegment::GetPoints

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 344 · function

```
const TArray<FLandscapeSplineInterpPoint> & ULandscapeSplineSegment::GetPoints() const
```

Границы Ctags · строки 344–344

```
344 Возвращает Points
```

<a id="sym-1451174"></a>

## ULandscapeSplineSegment::SupportsForeignSplineMesh

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 347 · prototype

```
bool ULandscapeSplineSegment::SupportsForeignSplineMesh() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454085)

<a id="sym-1451175"></a>

## ULandscapeSplineSegment::IsSplineSelected

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 349 · function

```
bool ULandscapeSplineSegment::IsSplineSelected() const
```

AST · строки 349–349

```
349 Возвращает bSelected
```

<a id="sym-1451176"></a>

## ULandscapeSplineSegment::SetSplineSelected

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 350 · prototype

```
void ULandscapeSplineSegment::SetSplineSelected(bool bInSelected)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454078)

<a id="sym-1451177"></a>

## ULandscapeSplineSegment::AutoFlipTangents

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 352 · prototype

```
void ULandscapeSplineSegment::AutoFlipTangents()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454079)

<a id="sym-1451178"></a>

## ULandscapeSplineSegment::GetForeignMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 354 · prototype

```
TMap<ULandscapeSplinesComponent *,TArray<USplineMeshComponent * >> ULandscapeSplineSegment::GetForeignMeshComponents()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454083)

<a id="sym-1451179"></a>

## ULandscapeSplineSegment::GetLocalMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 355 · prototype

```
TArray<USplineMeshComponent * > ULandscapeSplineSegment::GetLocalMeshComponents() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454084)

<a id="sym-1451180"></a>

## ULandscapeSplineSegment::UpdateSplinePoints

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 357 · prototype

```
void ULandscapeSplineSegment::UpdateSplinePoints(bool bUpdateCollision=true,bool bUpdateMeshLevel=false)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454086)

<a id="sym-1451181"></a>

## ULandscapeSplineSegment::UpdateSplineMeshSelectionState

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 358 · prototype

```
void ULandscapeSplineSegment::UpdateSplineMeshSelectionState()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454088)

<a id="sym-1451182"></a>

## ULandscapeSplineSegment::UpdateSplineEditorMesh

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 359 · prototype

```
void ULandscapeSplineSegment::UpdateSplineEditorMesh()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454089)

<a id="sym-1451183"></a>

## ULandscapeSplineSegment::DeleteSplinePoints

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 360 · prototype

```
void ULandscapeSplineSegment::DeleteSplinePoints()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454090)

<a id="sym-1451184"></a>

## ULandscapeSplineSegment::GetCollisionProfileName

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 362 · prototype

```
FName ULandscapeSplineSegment::GetCollisionProfileName() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454091)

<a id="sym-1451185"></a>

## ULandscapeSplineSegment::GetForeignWorlds

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 364 · function

```
const TArray<TSoftObjectPtr<UWorld>> & ULandscapeSplineSegment::GetForeignWorlds() const
```

Границы Ctags · строки 364–364

```
364 Возвращает ForeignWorlds
```

<a id="sym-1451186"></a>

## ULandscapeSplineSegment::GetModificationKey

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 365 · function

```
FGuid ULandscapeSplineSegment::GetModificationKey() const
```

AST · строки 365–365

```
365 Возвращает ModificationKey
```

<a id="sym-1451187"></a>

## ULandscapeSplineSegment::FindNearest

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 368 · prototype

```
void ULandscapeSplineSegment::FindNearest(const FVector & InLocation,float & t,FVector & OutLocation,FVector & OutTangent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454092)

<a id="sym-1451188"></a>

## ULandscapeSplineSegment::GetKeyInterval

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 371 · prototype

```
FFloatInterval ULandscapeSplineSegment::GetKeyInterval() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454093)

Комментарий исходника

```
Return the key interval for the segment curve points
```

<a id="sym-1451189"></a>

## ULandscapeSplineSegment::Evaluate

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 374 · prototype

```
FVector ULandscapeSplineSegment::Evaluate(const float Key,const FVector & Default=FVector::ZeroVector) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454094)

Комментарий исходника

```
Evaluate the output for an arbitrary input value. For keys outside the range, the first/last key value is assumed.
```

<a id="sym-1451190"></a>

## ULandscapeSplineSegment::Serialize

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 377 · prototype

```
void ULandscapeSplineSegment::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454075)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1451191"></a>

## ULandscapeSplineSegment::PostLoad

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 378 · prototype

```
void ULandscapeSplineSegment::PostLoad()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454076)

<a id="sym-1451192"></a>

## ULandscapeSplineSegment::PostEditUndo

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 380 · prototype

```
void ULandscapeSplineSegment::PostEditUndo()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454095)

<a id="sym-1451193"></a>

## ULandscapeSplineSegment::PostDuplicate

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 381 · prototype

```
void ULandscapeSplineSegment::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454096)

<a id="sym-1451194"></a>

## ULandscapeSplineSegment::PostEditImport

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 382 · prototype

```
void ULandscapeSplineSegment::PostEditImport()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454097)

<a id="sym-1451195"></a>

## ULandscapeSplineSegment::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 383 · prototype

```
void ULandscapeSplineSegment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454098)

<a id="sym-1451196"></a>

## ULandscapeSplineSegment::IsCapturingAsRootObjectForTransaction

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 384 · function

```
bool ULandscapeSplineSegment::IsCapturingAsRootObjectForTransaction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 384–384

```
384 Возвращает true
```

<a id="sym-1451197"></a>

## ULandscapeSplineSegment::PostInitProperties

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 387 · prototype

```
void ULandscapeSplineSegment::PostInitProperties()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454074)

<a id="sym-1451198"></a>

## ULandscapeSplineSegment::UpdateMeshCollisionProfile

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 389 · prototype

```
void ULandscapeSplineSegment::UpdateMeshCollisionProfile(USplineMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454077)

<a id="sym-1451199"></a>

## ULandscapeSplineSegment::GetOuterSafe

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 395 · prototype

```
ULandscapeSplinesComponent * ULandscapeSplineSegment::GetOuterSafe() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454099)

Комментарий исходника

```
Use GetOuterSafe instead of GetOuterULandscapeSplinesComponent if there is any danger that this segment has been deleted (via DeleteSplinePoints).
This will return nullptr in that case, because the outer is no longer a ULandscapeSplinesComponent
```

<a id="sym-1451200"></a>

## ULandscapeSplineSegment::GetOuterChecked

Source/Runtime/Landscape/Classes/LandscapeSplineSegment.h, строка 397 · prototype

```
ULandscapeSplinesComponent * ULandscapeSplineSegment::GetOuterChecked() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454100)

Комментарий исходника

```
Use GetOuterChecked when the call is always expected to succeed.  Will assert if it fails.
```

<a id="sym-1451201"></a>

## FForeignControlPointData::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 29 · prototype

```
FForeignControlPointData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1451202"></a>

## operator ==

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 41 · function

```
bool operator ==(const FForeignControlPointData & LHS,const FForeignControlPointData & RHS)
```

Результат определяет оператор == для левого операнда LHS.Identifier и правого операнда RHS.Identifier.

AST · строки 41–44

```
43 Возвращает LHS.Identifier == RHS.Identifier
```

<a id="sym-1451203"></a>

## FForeignSplineSegmentData::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 51 · prototype

```
FForeignSplineSegmentData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1451204"></a>

## operator ==

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 63 · function

```
bool operator ==(const FForeignSplineSegmentData & LHS,const FForeignSplineSegmentData & RHS)
```

Результат определяет оператор == для левого операнда LHS.Identifier и правого операнда RHS.Identifier.

AST · строки 63–66

```
65 Возвращает LHS.Identifier == RHS.Identifier
```

<a id="sym-1451205"></a>

## FForeignWorldSplineData::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 73 · prototype

```
FForeignWorldSplineData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1451206"></a>

## FForeignWorldSplineData::IsEmpty

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 94 · prototype

```
bool FForeignWorldSplineData::IsEmpty()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454024)

<a id="sym-1451207"></a>

## FForeignWorldSplineData::FindControlPoint

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 96 · prototype

```
FForeignControlPointData * FForeignWorldSplineData::FindControlPoint(ULandscapeSplineControlPoint * InIdentifer)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454025)

<a id="sym-1451208"></a>

## FForeignWorldSplineData::FindSegmentData

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 97 · prototype

```
FForeignSplineSegmentData * FForeignWorldSplineData::FindSegmentData(ULandscapeSplineSegment * InIdentifer)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454026)

<a id="sym-1451209"></a>

## ULandscapeSplinesComponent::GetSplineMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 157 · prototype

```
TArray<USplineMeshComponent * > ULandscapeSplinesComponent::GetSplineMeshComponents()
```

[Разбор связанной реализации](symbols-1454.md#sym-1454000)

Комментарий исходника

```
Get a list of spline mesh components representing this landscape spline (Editor only)
```

<a id="sym-1451210"></a>

## ULandscapeSplinesComponent::GetSplineOwner

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 159 · prototype

```
ILandscapeSplineInterface * ULandscapeSplinesComponent::GetSplineOwner()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454001)

<a id="sym-1451211"></a>

## ULandscapeSplinesComponent::CheckSplinesValid

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 162 · prototype

```
void ULandscapeSplinesComponent::CheckSplinesValid()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454002)

Комментарий исходника

```
Run some ensures on the internal state of the data
```

<a id="sym-1451212"></a>

## ULandscapeSplinesComponent::ModifySplines

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 164 · prototype

```
bool ULandscapeSplinesComponent::ModifySplines(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454006)

<a id="sym-1451213"></a>

## ULandscapeSplinesComponent::GetControlPoints

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 166 · function

```
const TArray<TObjectPtr<ULandscapeSplineControlPoint>> & ULandscapeSplinesComponent::GetControlPoints() const
```

Границы Ctags · строки 166–166

```
166 Возвращает ControlPoints
```

<a id="sym-1451214"></a>

## ULandscapeSplinesComponent::GetControlPoints

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 167 · function

```
TArray<TObjectPtr<ULandscapeSplineControlPoint>> & ULandscapeSplinesComponent::GetControlPoints()
```

Границы Ctags · строки 167–167

```
167 Возвращает ControlPoints
```

<a id="sym-1451215"></a>

## ULandscapeSplinesComponent::GetSegments

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 169 · function

```
const TArray<TObjectPtr<ULandscapeSplineSegment>> & ULandscapeSplinesComponent::GetSegments() const
```

Границы Ctags · строки 169–169

```
169 Возвращает Segments
```

<a id="sym-1451216"></a>

## ULandscapeSplinesComponent::GetSegments

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 170 · function

```
TArray<TObjectPtr<ULandscapeSplineSegment>> & ULandscapeSplinesComponent::GetSegments()
```

Границы Ctags · строки 170–170

```
170 Возвращает Segments
```

<a id="sym-1451217"></a>

## ULandscapeSplinesComponent::RequestSplineLayerUpdate

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 173 · prototype

```
void ULandscapeSplinesComponent::RequestSplineLayerUpdate()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454022)

<a id="sym-1451218"></a>

## ULandscapeSplinesComponent::HasAnyControlPointsOrSegments

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 175 · function

```
bool ULandscapeSplinesComponent::HasAnyControlPointsOrSegments() const
```

AST · строки 175–175

```
175 Возвращает ControlPoints.Num() > 0 || Segments.Num() > 0
```

<a id="sym-1451219"></a>

## ULandscapeSplinesComponent::ShowSplineEditorMesh

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 177 · prototype

```
void ULandscapeSplinesComponent::ShowSplineEditorMesh(bool bShow)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454023)

<a id="sym-1451220"></a>

## ULandscapeSplinesComponent::RebuildAllSplines

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 181 · prototype

```
void ULandscapeSplinesComponent::RebuildAllSplines(bool bBuildCollision=true)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454021)

Комментарий исходника

```
Rebuilds all spline points and meshes for all spline control points and segments in this splines component
@param bBuildCollision Building collision data is very slow, so during interactive changes pass false to improve user experience (make sure to call with true when done)
```

<a id="sym-1451221"></a>

## ULandscapeSplinesComponent::GetStreamingSplinesComponentByLocation

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 186 · prototype

```
ULandscapeSplinesComponent * ULandscapeSplinesComponent::GetStreamingSplinesComponentByLocation(const FVector & LocalLocation,bool bCreate=true)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454027)

Комментарий исходника

```
returns a suitable ULandscapeSplinesComponent to place streaming meshes into, given a location
falls back to "this" if it can't find another suitable, so never returns nullptr
@param bCreate whether to create a component if a suitable actor is found but it has no splines component yet
```

<a id="sym-1451222"></a>

## ULandscapeSplinesComponent::GetStreamingSplinesComponentForLevel

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 190 · prototype

```
ULandscapeSplinesComponent * ULandscapeSplinesComponent::GetStreamingSplinesComponentForLevel(ULevel * Level,bool bCreate=true)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454028)

Комментарий исходника

```
returns the matching ULandscapeSplinesComponent for a given level, *can return null*
@param bCreate whether to create a component if a suitable actor is found but it has no splines component yet
```

<a id="sym-1451223"></a>

## ULandscapeSplinesComponent::GetAllStreamingSplinesComponents

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 193 · prototype

```
TArray<ULandscapeSplinesComponent * > ULandscapeSplinesComponent::GetAllStreamingSplinesComponents()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454029)

Комментарий исходника

```
gathers and returns all currently existing
```

<a id="sym-1451224"></a>

## ULandscapeSplinesComponent::UpdateModificationKey

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 195 · prototype

```
void ULandscapeSplinesComponent::UpdateModificationKey(ULandscapeSplineSegment * Owner)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454031)

<a id="sym-1451225"></a>

## ULandscapeSplinesComponent::UpdateModificationKey

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 196 · prototype

```
void ULandscapeSplinesComponent::UpdateModificationKey(ULandscapeSplineControlPoint * Owner)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454032)

<a id="sym-1451226"></a>

## ULandscapeSplinesComponent::AddForeignMeshComponent

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 197 · prototype

```
void ULandscapeSplinesComponent::AddForeignMeshComponent(ULandscapeSplineSegment * Owner,USplineMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454033)

<a id="sym-1451227"></a>

## ULandscapeSplinesComponent::RemoveForeignMeshComponent

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 198 · prototype

```
void ULandscapeSplinesComponent::RemoveForeignMeshComponent(ULandscapeSplineSegment * Owner,USplineMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454034)

<a id="sym-1451228"></a>

## ULandscapeSplinesComponent::RemoveAllForeignMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 199 · prototype

```
void ULandscapeSplinesComponent::RemoveAllForeignMeshComponents(ULandscapeSplineSegment * Owner)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454035)

<a id="sym-1451229"></a>

## ULandscapeSplinesComponent::AddForeignMeshComponent

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 200 · prototype

```
void ULandscapeSplinesComponent::AddForeignMeshComponent(ULandscapeSplineControlPoint * Owner,UControlPointMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454036)

<a id="sym-1451230"></a>

## ULandscapeSplinesComponent::RemoveForeignMeshComponent

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 201 · prototype

```
void ULandscapeSplinesComponent::RemoveForeignMeshComponent(ULandscapeSplineControlPoint * Owner,UControlPointMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454037)

<a id="sym-1451231"></a>

## ULandscapeSplinesComponent::DestroyOrphanedForeignSplineMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 202 · prototype

```
void ULandscapeSplinesComponent::DestroyOrphanedForeignSplineMeshComponents(UWorld * OwnerWorld)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454041)

<a id="sym-1451232"></a>

## ULandscapeSplinesComponent::DestroyOrphanedForeignControlPointMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 203 · prototype

```
void ULandscapeSplinesComponent::DestroyOrphanedForeignControlPointMeshComponents(UWorld * OwnerWorld)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454042)

<a id="sym-1451233"></a>

## ULandscapeSplinesComponent::DestroyUnreferencedForeignMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 205 · prototype

```
void ULandscapeSplinesComponent::DestroyUnreferencedForeignMeshComponents()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454039)

<a id="sym-1451234"></a>

## ULandscapeSplinesComponent::ForEachUnreferencedForeignMeshComponent

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 206 · prototype

```
void ULandscapeSplinesComponent::ForEachUnreferencedForeignMeshComponent(TFunctionRef<bool (ULandscapeSplineSegment *,USplineMeshComponent *,ULandscapeSplineControlPoint *,UControlPointMeshComponent *)> Func)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454038)

<a id="sym-1451235"></a>

## ULandscapeSplinesComponent::GetForeignMeshComponent

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 208 · prototype

```
UControlPointMeshComponent * ULandscapeSplinesComponent::GetForeignMeshComponent(ULandscapeSplineControlPoint * Owner)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454043)

<a id="sym-1451236"></a>

## ULandscapeSplinesComponent::GetForeignMeshComponents

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 209 · prototype

```
TArray<USplineMeshComponent * > ULandscapeSplinesComponent::GetForeignMeshComponents(ULandscapeSplineSegment * Owner)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454044)

<a id="sym-1451237"></a>

## ULandscapeSplinesComponent::GetOwnerForMeshComponent

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 211 · prototype

```
UObject * ULandscapeSplinesComponent::GetOwnerForMeshComponent(const UMeshComponent * SplineMeshComponent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454045)

<a id="sym-1451238"></a>

## ULandscapeSplinesComponent::AutoFixMeshComponentErrors

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 213 · prototype

```
void ULandscapeSplinesComponent::AutoFixMeshComponentErrors(UWorld * OtherWorld)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454010)

<a id="sym-1451239"></a>

## ULandscapeSplinesComponent::IsUsingEditorMesh

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 215 · prototype

```
bool ULandscapeSplinesComponent::IsUsingEditorMesh(const USplineMeshComponent * SplineMeshComponent) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454011)

<a id="sym-1451240"></a>

## ULandscapeSplinesComponent::IsUsingLayerInfo

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 217 · prototype

```
bool ULandscapeSplinesComponent::IsUsingLayerInfo(const ULandscapeLayerInfoObject * LayerInfo) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454014)

<a id="sym-1451241"></a>

## ULandscapeSplinesComponent::ForEachControlPoint

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 220 · prototype

```
void ULandscapeSplinesComponent::ForEachControlPoint(TFunctionRef<void (ULandscapeSplineControlPoint *)> Func)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454012)

Комментарий исходника

```
Iterates throug a copy of the ControlPoints list.
```

<a id="sym-1451242"></a>

## ULandscapeSplinesComponent::CopyToSplineComponent

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 227 · prototype

```
void ULandscapeSplinesComponent::CopyToSplineComponent(USplineComponent * SplineComponent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454013)

Комментарий исходника

```
Converts points along the landscape spline into points on a spline component
Works best with landscape splines that contain no intersections or splits
@param SplineComponent Spline component to be populated
```

<a id="sym-1451243"></a>

## ULandscapeSplinesComponent::Serialize

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 232 · prototype

```
void ULandscapeSplinesComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454009)

<a id="sym-1451244"></a>

## ULandscapeSplinesComponent::PostLoad

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 233 · prototype

```
void ULandscapeSplinesComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454017)

<a id="sym-1451245"></a>

## ULandscapeSplinesComponent::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 235 · prototype

```
void ULandscapeSplinesComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454019)

<a id="sym-1451246"></a>

## ULandscapeSplinesComponent::PostEditUndo

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 236 · prototype

```
void ULandscapeSplinesComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454020)

<a id="sym-1451247"></a>

## ULandscapeSplinesComponent::PreSave

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 238 · prototype

```
void ULandscapeSplinesComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454018)

<a id="sym-1451248"></a>

## ULandscapeSplinesComponent::CheckForErrors

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 243 · prototype

```
void ULandscapeSplinesComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454015)

<a id="sym-1451249"></a>

## ULandscapeSplinesComponent::OnRegister

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 245 · prototype

```
void ULandscapeSplinesComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454003)

<a id="sym-1451250"></a>

## ULandscapeSplinesComponent::CreateSceneProxy

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 250 · prototype

```
FPrimitiveSceneProxy * ULandscapeSplinesComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454004)

<a id="sym-1451251"></a>

## ULandscapeSplinesComponent::CalcBounds

Source/Runtime/Landscape/Classes/LandscapeSplinesComponent.h, строка 252 · prototype

```
FBoxSphereBounds ULandscapeSplinesComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454005)

<a id="sym-1451252"></a>

## ALandscapeStreamingProxy::ALandscapeStreamingProxy

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 25 · prototype

```
ALandscapeStreamingProxy::ALandscapeStreamingProxy(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451518)

<a id="sym-1451253"></a>

## ALandscapeStreamingProxy::ShouldExport

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 50 · function

```
bool ALandscapeStreamingProxy::ShouldExport()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1451254"></a>

## ALandscapeStreamingProxy::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 51 · prototype

```
void ALandscapeStreamingProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452342)

<a id="sym-1451255"></a>

## ALandscapeStreamingProxy::CanEditChange

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 52 · prototype

```
bool ALandscapeStreamingProxy::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452341)

<a id="sym-1451256"></a>

## ALandscapeStreamingProxy::PostRegisterAllComponents

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 53 · prototype

```
void ALandscapeStreamingProxy::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452343)

<a id="sym-1451257"></a>

## ALandscapeStreamingProxy::GetSceneOutlinerParent

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 54 · prototype

```
AActor * ALandscapeStreamingProxy::GetSceneOutlinerParent() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452345)

<a id="sym-1451258"></a>

## ALandscapeStreamingProxy::CanDeleteSelectedActor

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 55 · prototype

```
bool ALandscapeStreamingProxy::CanDeleteSelectedActor(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452346)

<a id="sym-1451259"></a>

## ALandscapeStreamingProxy::GetReferencedContentObjects

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 56 · prototype

```
bool ALandscapeStreamingProxy::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452347)

<a id="sym-1451260"></a>

## ALandscapeStreamingProxy::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 57 · function

```
bool ALandscapeStreamingProxy::CanChangeIsSpatiallyLoadedFlag() const
```

Возвращает результат AActor::CanChangeIsSpatiallyLoadedFlag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает AActor::CanChangeIsSpatiallyLoadedFlag()
```

<a id="sym-1451261"></a>

## ALandscapeStreamingProxy::ShouldIncludeGridSizeInName

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 58 · prototype

```
bool ALandscapeStreamingProxy::ShouldIncludeGridSizeInName(UWorld * InWorld,const FActorPartitionIdentifier & InIdentifier) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452349)

<a id="sym-1451262"></a>

## ALandscapeStreamingProxy::GetActorDescProperties

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 59 · prototype

```
void ALandscapeStreamingProxy::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452348)

<a id="sym-1451263"></a>

## ALandscapeStreamingProxy::CheckForErrors

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 60 · prototype

```
void ALandscapeStreamingProxy::CheckForErrors()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452340)

<a id="sym-1451264"></a>

## ALandscapeStreamingProxy::GetLandscapeActor

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 65 · prototype

```
ALandscape * ALandscapeStreamingProxy::GetLandscapeActor()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451522)

Комментарий исходника

```
~ Begin ALandscapeBase Interface
```

<a id="sym-1451265"></a>

## ALandscapeStreamingProxy::GetLandscapeActor

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 66 · prototype

```
const ALandscape * ALandscapeStreamingProxy::GetLandscapeActor() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451521)

<a id="sym-1451266"></a>

## ALandscapeStreamingProxy::SetLandscapeActor

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 67 · prototype

```
void ALandscapeStreamingProxy::SetLandscapeActor(ALandscape * InLandscape)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451523)

<a id="sym-1451267"></a>

## ALandscapeStreamingProxy::GetLandscapeMaterial

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 68 · prototype

```
UMaterialInterface * ALandscapeStreamingProxy::GetLandscapeMaterial(int8 InLODIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451697)

<a id="sym-1451268"></a>

## ALandscapeStreamingProxy::GetLandscapeHoleMaterial

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 69 · prototype

```
UMaterialInterface * ALandscapeStreamingProxy::GetLandscapeHoleMaterial() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451699)

<a id="sym-1451269"></a>

## ALandscapeStreamingProxy::IsValidLandscapeActor

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 73 · prototype

```
bool ALandscapeStreamingProxy::IsValidLandscapeActor(ALandscape * Landscape)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452371)

Комментарий исходника

```
Check input Landscape actor is match for this LandscapeProxy (by GUID)
```

<a id="sym-1451270"></a>

## ALandscapeStreamingProxy::IsSharedPropertyOverridden

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 77 · prototype

```
bool ALandscapeStreamingProxy::IsSharedPropertyOverridden(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451701)

Комментарий исходника

```
~ Begin ALandscapeProxy Interface
```

<a id="sym-1451271"></a>

## ALandscapeStreamingProxy::SetSharedPropertyOverride

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 78 · prototype

```
void ALandscapeStreamingProxy::SetSharedPropertyOverride(const FName & InPropertyName,const bool bIsOverridden,const bool bInExecutePostEditChangeProperty=true)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451702)

<a id="sym-1451272"></a>

## ALandscapeStreamingProxy::RequestDeferredLayerContentUpdateModes

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 81 · prototype

```
void ALandscapeStreamingProxy::RequestDeferredLayerContentUpdateModes(ELandscapeLayerUpdateMode InLayerContentUpdateModes)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451704)

<a id="sym-1451273"></a>

## ALandscapeStreamingProxy::PerformDeferredLayerContentUpdateModesRequest

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 82 · prototype

```
void ALandscapeStreamingProxy::PerformDeferredLayerContentUpdateModesRequest()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451705)

<a id="sym-1451274"></a>

## ALandscapeStreamingProxy::CheckOverriddenSharedProperties

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 84 · prototype

```
void ALandscapeStreamingProxy::CheckOverriddenSharedProperties()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452337)

<a id="sym-1451275"></a>

## ALandscapeStreamingProxy::FixupOverriddenSharedProperties

Source/Runtime/Landscape/Classes/LandscapeStreamingProxy.h, строка 85 · prototype

```
void ALandscapeStreamingProxy::FixupOverriddenSharedProperties()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451703)

<a id="sym-1451276"></a>

## ULandscapeTextureHash::SetInitialStateOnPostLoad

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 55 · prototype

```
void ULandscapeTextureHash::SetInitialStateOnPostLoad(UTexture2D * LandscapeTexture,ELandscapeTextureUsage TextureUsage,ELandscapeTextureType TextureType)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454198)

Комментарий исходника

```
setup initial state on load, if it doesn't yet exist
```

<a id="sym-1451277"></a>

## ULandscapeTextureHash::UpdateHash

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 58 · prototype

```
void ULandscapeTextureHash::UpdateHash(UTexture2D * LandscapeTexture,ELandscapeTextureUsage TextureUsage=ELandscapeTextureUsage::Unknown,ELandscapeTextureType TextureType=ELandscapeTextureType::Unknown,bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454206)

Комментарий исходника

```
Update the stored hash based on the source data
```

<a id="sym-1451278"></a>

## ULandscapeTextureHash::SetHash64

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 61 · prototype

```
void ULandscapeTextureHash::SetHash64(UTexture2D * LandscapeTexture,uint64 NewHash,ELandscapeTextureUsage TextureUsage,ELandscapeTextureType TextureType)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454205)

Комментарий исходника

```
Explicitly set the hash for the specified LandscapeTexture
```

<a id="sym-1451279"></a>

## ULandscapeTextureHash::CalculateTextureHash64

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 64 · prototype

```
uint64 ULandscapeTextureHash::CalculateTextureHash64(UTexture2D * LandscapeTexture,ELandscapeTextureType TextureType,bool & bOutHashIsValid)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454201)

Комментарий исходника

```
calculate the texture hash directly from the source mip0 contents
```

<a id="sym-1451280"></a>

## ULandscapeTextureHash::CalculateTextureHashGUID

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 65 · prototype

```
FGuid ULandscapeTextureHash::CalculateTextureHashGUID(UTexture2D * LandscapeTexture,ELandscapeTextureType TextureType,bool & bOutHashIsValid)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454200)

<a id="sym-1451281"></a>

## ULandscapeTextureHash::CalculateTextureHash64

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 68 · prototype

```
uint64 ULandscapeTextureHash::CalculateTextureHash64(const FColor * Mip0Data,int32 PixelCount,ELandscapeTextureType TextureType)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454202)

Комментарий исходника

```
calculate the texture hash from the Mip0Data buffer
```

<a id="sym-1451282"></a>

## ULandscapeTextureHash::DoesTextureDataChangeExceedThreshold

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 71 · prototype

```
bool ULandscapeTextureHash::DoesTextureDataChangeExceedThreshold(const FColor * Mip0Data,const FColor * OldMip0Data,int32 PixelCount,ELandscapeTextureType TextureType,uint64 OldHash,uint64 NewHash,TOptional<uint8> & OutChangedWeightmapChannelsMasks)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454203)

Комментарий исходника

```
check if the Mip0Data is within the change threshold of OldMip0Data
```

<a id="sym-1451283"></a>

## ULandscapeTextureHash::GetHash

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 74 · prototype

```
FGuid ULandscapeTextureHash::GetHash(UTexture2D * LandscapeTexture)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454207)

Комментарий исходника

```
get the current stored hash for the landscape texture, checking that it is up to date
```

<a id="sym-1451284"></a>

## ULandscapeTextureHash::CheckHashIsUpToDate

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 77 · prototype

```
void ULandscapeTextureHash::CheckHashIsUpToDate(UTexture2D * LandscapeTexture)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454199)

Комментарий исходника

```
Check the hash is up to date
```

<a id="sym-1451285"></a>

## ULandscapeTextureHash::Serialize

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 80 · prototype

```
void ULandscapeTextureHash::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454208)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1451286"></a>

## ULandscapeTextureHash::IsEditorOnly

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 81 · function

```
bool ULandscapeTextureHash::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-1451287"></a>

## ULandscapeTextureHash::NeedsLoadForClient

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 82 · function

```
bool ULandscapeTextureHash::NeedsLoadForClient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-1451288"></a>

## ULandscapeTextureHash::NeedsLoadForServer

Source/Runtime/Landscape/Classes/LandscapeTextureHash.h, строка 83 · function

```
bool ULandscapeTextureHash::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-1451289"></a>

## FLandscapeTexture2DMipMap::Serialize

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 36 · prototype

```
void FLandscapeTexture2DMipMap::Serialize(FArchive & Ar,UObject * Owner,uint32 SaveOverrideFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454226)

<a id="sym-1451290"></a>

## FLandscapeTextureStorageMipProvider::FLandscapeTextureStorageMipProvider

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 42 · prototype

```
FLandscapeTextureStorageMipProvider::FLandscapeTextureStorageMipProvider(ULandscapeTextureStorageProviderFactory * InFactory)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454223)

<a id="sym-1451291"></a>

## FLandscapeTextureStorageMipProvider::~FLandscapeTextureStorageMipProvider

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 43 · prototype

```
FLandscapeTextureStorageMipProvider::~FLandscapeTextureStorageMipProvider()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454224)

<a id="sym-1451292"></a>

## FLandscapeTextureStorageMipProvider::Init

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 49 · prototype

```
void FLandscapeTextureStorageMipProvider::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454239)

<a id="sym-1451293"></a>

## FLandscapeTextureStorageMipProvider::GetMips

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 50 · prototype

```
int32 FLandscapeTextureStorageMipProvider::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454240)

<a id="sym-1451294"></a>

## FLandscapeTextureStorageMipProvider::PollMips

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 51 · prototype

```
bool FLandscapeTextureStorageMipProvider::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454241)

<a id="sym-1451295"></a>

## FLandscapeTextureStorageMipProvider::AbortPollMips

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 52 · prototype

```
void FLandscapeTextureStorageMipProvider::AbortPollMips()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454242)

<a id="sym-1451296"></a>

## FLandscapeTextureStorageMipProvider::CleanUp

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 53 · prototype

```
void FLandscapeTextureStorageMipProvider::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454243)

<a id="sym-1451297"></a>

## FLandscapeTextureStorageMipProvider::Cancel

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 54 · prototype

```
void FLandscapeTextureStorageMipProvider::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454244)

<a id="sym-1451298"></a>

## FLandscapeTextureStorageMipProvider::GetCancelThread

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 55 · prototype

```
ETickThread FLandscapeTextureStorageMipProvider::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454245)

<a id="sym-1451299"></a>

## FLandscapeTextureStorageMipProvider::CreateAsyncFileCallback

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 90 · prototype

```
void FLandscapeTextureStorageMipProvider::CreateAsyncFileCallback(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454236)

Комментарий исходника

```
Helper to create the AsyncFileCallBack -- which can handle IO Request completions (and will trigger the next step to be scheduled via SyncOptions.RescheduleCallback())
```

<a id="sym-1451300"></a>

## FLandscapeTextureStorageMipProvider::ClearIORequests

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 92 · prototype

```
void FLandscapeTextureStorageMipProvider::ClearIORequests()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454238)

<a id="sym-1451301"></a>

## FLandscapeTextureMipEdgeOverrideProvider::FLandscapeTextureMipEdgeOverrideProvider

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 107 · prototype

```
FLandscapeTextureMipEdgeOverrideProvider::FLandscapeTextureMipEdgeOverrideProvider(ULandscapeHeightmapTextureEdgeFixup * InEdgeFixup,UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454210)

<a id="sym-1451302"></a>

## FLandscapeTextureMipEdgeOverrideProvider::~FLandscapeTextureMipEdgeOverrideProvider

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 108 · prototype

```
FLandscapeTextureMipEdgeOverrideProvider::~FLandscapeTextureMipEdgeOverrideProvider()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454211)

<a id="sym-1451303"></a>

## FLandscapeTextureMipEdgeOverrideProvider::Init

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 114 · prototype

```
void FLandscapeTextureMipEdgeOverrideProvider::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454212)

<a id="sym-1451304"></a>

## FLandscapeTextureMipEdgeOverrideProvider::GetMips

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 115 · prototype

```
int32 FLandscapeTextureMipEdgeOverrideProvider::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454213)

<a id="sym-1451305"></a>

## FLandscapeTextureMipEdgeOverrideProvider::PollMips

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 116 · prototype

```
bool FLandscapeTextureMipEdgeOverrideProvider::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454214)

<a id="sym-1451306"></a>

## FLandscapeTextureMipEdgeOverrideProvider::CleanUp

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 117 · prototype

```
void FLandscapeTextureMipEdgeOverrideProvider::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454215)

<a id="sym-1451307"></a>

## FLandscapeTextureMipEdgeOverrideProvider::Cancel

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 118 · prototype

```
void FLandscapeTextureMipEdgeOverrideProvider::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454216)

<a id="sym-1451308"></a>

## FLandscapeTextureMipEdgeOverrideProvider::GetCancelThread

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 119 · prototype

```
ETickThread FLandscapeTextureMipEdgeOverrideProvider::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454217)

<a id="sym-1451309"></a>

## ULandscapeTextureMipEdgeOverrideFactory::AddTo

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 142 · prototype

```
ULandscapeTextureMipEdgeOverrideFactory * ULandscapeTextureMipEdgeOverrideFactory::AddTo(UTexture2D * TargetTexture)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454219)

<a id="sym-1451310"></a>

## ULandscapeTextureMipEdgeOverrideFactory::SetupEdgeFixup

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 144 · prototype

```
void ULandscapeTextureMipEdgeOverrideFactory::SetupEdgeFixup(ULandscapeHeightmapTextureEdgeFixup * InEdgeFixup)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454220)

<a id="sym-1451311"></a>

## ULandscapeTextureMipEdgeOverrideFactory::Serialize

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 146 · prototype

```
void ULandscapeTextureMipEdgeOverrideFactory::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454221)

<a id="sym-1451312"></a>

## ULandscapeTextureMipEdgeOverrideFactory::AddReferencedObjects

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 147 · prototype

```
void ULandscapeTextureMipEdgeOverrideFactory::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454222)

<a id="sym-1451313"></a>

## ULandscapeTextureMipEdgeOverrideFactory::AllocateMipDataProvider

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 155 · function

```
FTextureMipDataProvider * ULandscapeTextureMipEdgeOverrideFactory::AllocateMipDataProvider(UTexture * Asset)
```

AST · строки 155–159

```
157 Вызывает check(Asset == (UTexture*) Texture.Get())
158 Возвращает new FLandscapeTextureMipEdgeOverrideProvider(EdgeFixup, Texture)
```

<a id="sym-1451314"></a>

## ULandscapeTextureMipEdgeOverrideFactory::WillProvideMipDataWithoutDisk

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 165 · function

```
bool ULandscapeTextureMipEdgeOverrideFactory::WillProvideMipDataWithoutDisk() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 165–168

```
167 Возвращает true
```

<a id="sym-1451315"></a>

## ULandscapeTextureStorageProviderFactory::ApplyTo

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 203 · prototype

```
ULandscapeTextureStorageProviderFactory * ULandscapeTextureStorageProviderFactory::ApplyTo(UTexture2D * InTargetTexture,const FVector & InLandsapeGridScale,int32 InHeightmapCompressionMipThreshold,int32 InNumSubsections,int32 InSubsectionSizeQuads)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454233)

<a id="sym-1451316"></a>

## ULandscapeTextureStorageProviderFactory::UpdateCompressedDataFromSource

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 204 · prototype

```
void ULandscapeTextureStorageProviderFactory::UpdateCompressedDataFromSource(UTexture2D * InTargetTexture,const FVector & InLandsapeGridScale,int32 InHeightmapCompressionMipThreshold,int32 InNumSubsections,int32 InSubsectionSizeQuads)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454234)

<a id="sym-1451317"></a>

## ULandscapeTextureStorageProviderFactory::SetupEdgeFixup

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 207 · prototype

```
void ULandscapeTextureStorageProviderFactory::SetupEdgeFixup(ULandscapeHeightmapTextureEdgeFixup * EdgeFixup)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454235)

<a id="sym-1451318"></a>

## ULandscapeTextureStorageProviderFactory::CompressMipToBulkData

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 210 · prototype

```
void ULandscapeTextureStorageProviderFactory::CompressMipToBulkData(int32 MipIndex,int32 MipSizeX,int32 MipSizeY,uint8 * SourceData,int32 SourceDataBytes,FByteBulkData & DestBulkData,int32 InMipBoundaryOffset,int32 InBoundaryCountX,int32 InBoundaryCountY)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454247)

Комментарий исходника

```
compress the mip data.
```

<a id="sym-1451319"></a>

## ULandscapeTextureStorageProviderFactory::CopyMipToBulkData

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 211 · prototype

```
void ULandscapeTextureStorageProviderFactory::CopyMipToBulkData(int32 MipIndex,int32 MipSizeX,int32 MipSizeY,uint8 * SourceData,int32 SourceDataBytes,FByteBulkData & DestBulkData)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454246)

<a id="sym-1451320"></a>

## ULandscapeTextureStorageProviderFactory::DecompressMip

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 214 · prototype

```
void ULandscapeTextureStorageProviderFactory::DecompressMip(uint8 * SourceData,int64 SourceDataBytes,uint8 * DestData,int64 DestDataBytes,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454256)

Комментарий исходника

```
decompress the mip data. Currently operates in-place (though this could be changed in the future)
```

<a id="sym-1451321"></a>

## ULandscapeTextureStorageProviderFactory::DecompressMipOriginalUnoptimized

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 215 · prototype

```
void ULandscapeTextureStorageProviderFactory::DecompressMipOriginalUnoptimized(uint8 * SourceData,int64 SourceDataBytes,uint8 * DestData,int64 DestDataBytes,int32 MipIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1451322"></a>

## ULandscapeTextureStorageProviderFactory::Serialize

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 217 · prototype

```
void ULandscapeTextureStorageProviderFactory::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454228)

<a id="sym-1451323"></a>

## ULandscapeTextureStorageProviderFactory::AddReferencedObjects

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 218 · prototype

```
void ULandscapeTextureStorageProviderFactory::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454230)

<a id="sym-1451324"></a>

## ULandscapeTextureStorageProviderFactory::AllocateMipDataProvider

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 226 · function

```
FTextureMipDataProvider * ULandscapeTextureStorageProviderFactory::AllocateMipDataProvider(UTexture * Asset)
```

AST · строки 226–229

```
228 Возвращает new FLandscapeTextureStorageMipProvider(this)
```

<a id="sym-1451325"></a>

## ULandscapeTextureStorageProviderFactory::WillProvideMipDataWithoutDisk

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 235 · function

```
bool ULandscapeTextureStorageProviderFactory::WillProvideMipDataWithoutDisk() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 235–238

```
237 Возвращает true
```

<a id="sym-1451326"></a>

## ULandscapeTextureStorageProviderFactory::GetInitialMipData

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 241 · prototype

```
bool ULandscapeTextureStorageProviderFactory::GetInitialMipData(int32 FirstMipToLoad,TArrayView<void * > OutMipData,TArrayView<int64> OutMipSize,FStringView DebugContext)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454232)

Комментарий исходника

```
load mip data (used to access preloaded inline mips for creating the initial version of the texture)
```

<a id="sym-1451327"></a>

## ULandscapeTextureStorageProviderFactory::GetResourcePostInitState

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 244 · prototype

```
FStreamableRenderResourceState ULandscapeTextureStorageProviderFactory::GetResourcePostInitState(const UTexture * Owner,bool bAllowStreaming)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454231)

Комментарий исходника

```
return the initial streaming state of the texture
```

<a id="sym-1451328"></a>

## ULandscapeTextureStorageProviderFactory::DoesMipDataExist

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 246 · function

```
bool ULandscapeTextureStorageProviderFactory::DoesMipDataExist(int32 MipIndex)
```

AST · строки 246–250

```
249 Возвращает Mips.IsValidIndex(MipIndex) && Mips[MipIndex].BulkData.DoesExist()
```

<a id="sym-1451329"></a>

## ULandscapeTextureStorageProviderFactory::GetMip

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 252 · function

```
const FLandscapeTexture2DMipMap * ULandscapeTextureStorageProviderFactory::GetMip(int32 MipIndex)
```

AST · строки 252–260

```
254 Объявляет — int32 Index = MipIndex;
255 Если (Mips.IsValidIndex(Index))
257   Возвращает &Mips[Index]
259 Возвращает nullptr
```

<a id="sym-1451330"></a>

## ULandscapeTextureStorageProviderFactory::GetTotalBytes

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 262 · function

```
int32 ULandscapeTextureStorageProviderFactory::GetTotalBytes() const
```

AST · строки 262–265

```
264 Возвращает Algo::TransformAccumulate(Mips, [](const FLandscapeTexture2DMipMap& Mip) -> int32 { return Mip.BulkData.GetBulkDataSize(); }, 0)
```

<a id="sym-1451331"></a>

## ULandscapeTextureStorageProviderFactory::GetTotalBytes::__anon650f0d010102

Source/Runtime/Landscape/Classes/LandscapeTextureStorageProvider.h, строка 264 · function

```
int32 ULandscapeTextureStorageProviderFactory::GetTotalBytes::__anon650f0d010102(const FLandscapeTexture2DMipMap& Mip)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — []
264 Возвращает Mip.BulkData.GetBulkDataSize()
```

<a id="sym-1451332"></a>

## ULandscapeWeightmapUsage::FreeChannelCount

Source/Runtime/Landscape/Classes/LandscapeWeightmapUsage.h, строка 26 · function

```
int32 ULandscapeWeightmapUsage::FreeChannelCount() const
```

AST · строки 26–36

```
28 Объявляет — int32 Count = 0;
30 Цикл — for (int8 i = 0; i < NumChannels; ++i)
32   Обновляет Count операцией += с (ChannelUsage[i] == nullptr) ? 1 : 0
35 Возвращает Count
```

<a id="sym-1451333"></a>

## ULandscapeWeightmapUsage::ClearUsage

Source/Runtime/Landscape/Classes/LandscapeWeightmapUsage.h, строка 38 · function

```
void ULandscapeWeightmapUsage::ClearUsage()
```

AST · строки 38–44

```
40 Цикл — for (int8 i = 0; i < NumChannels; ++i)
42   Записывает в ChannelUsage[i] значение nullptr
```

<a id="sym-1451334"></a>

## ULandscapeWeightmapUsage::ClearUsage

Source/Runtime/Landscape/Classes/LandscapeWeightmapUsage.h, строка 46 · function

```
void ULandscapeWeightmapUsage::ClearUsage(ULandscapeComponent * Component)
```

AST · строки 46–55

```
48 Цикл — for (int8 i = 0; i < NumChannels; ++i)
50   Если (ChannelUsage[i] == Component)
52     Записывает в ChannelUsage[i] значение nullptr
```

<a id="sym-1451335"></a>

## ULandscapeWeightmapUsage::IsEmpty

Source/Runtime/Landscape/Classes/LandscapeWeightmapUsage.h, строка 57 · function

```
bool ULandscapeWeightmapUsage::IsEmpty() const
```

AST · строки 57–60

```
59 Возвращает FreeChannelCount() == NumChannels
```

<a id="sym-1451336"></a>

## ULandscapeWeightmapUsage::GetUniqueValidComponents

Source/Runtime/Landscape/Classes/LandscapeWeightmapUsage.h, строка 62 · function

```
TArray<ULandscapeComponent *,TInlineAllocator<4>> ULandscapeWeightmapUsage::GetUniqueValidComponents() const
```

AST · строки 62–73

```
64 Объявляет — TArray<ULandscapeComponent*, TInlineAllocator<4>> UniqueComponents;
65 Перебор — for (const TObjectPtr<ULandscapeComponent>& Component : ChannelUsage)
67   Если (Component != nullptr)
69     Вызывает UniqueComponents.AddUnique(Component)
72 Возвращает UniqueComponents
```

<a id="sym-1451337"></a>

## FGrassInput::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 19 · prototype

```
FGrassInput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1451338"></a>

## FGrassInput::FGrassInput

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 30 · function

```
FGrassInput::FGrassInput()
```

AST · строки 30–32

```
31 Инициализирует — : GrassType(nullptr)
32 Пустое тело функции.
```

<a id="sym-1451339"></a>

## FGrassInput::FGrassInput

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 34 · function

```
FGrassInput::FGrassInput(FName InName)
```

AST · строки 34–37

```
35 Инициализирует — : Name(InName) , GrassType(nullptr)
37 Пустое тело функции.
```

<a id="sym-1451340"></a>

## UMaterialExpressionLandscapeGrassOutput::Compile

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 49 · prototype

```
int32 UMaterialExpressionLandscapeGrassOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453301)

<a id="sym-1451341"></a>

## UMaterialExpressionLandscapeGrassOutput::GetCaption

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 50 · prototype

```
void UMaterialExpressionLandscapeGrassOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453302)

<a id="sym-1451342"></a>

## UMaterialExpressionLandscapeGrassOutput::GetInputsView

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 51 · prototype

```
TArrayView<FExpressionInput * > UMaterialExpressionLandscapeGrassOutput::GetInputsView()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453303)

<a id="sym-1451343"></a>

## UMaterialExpressionLandscapeGrassOutput::GetInput

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 52 · prototype

```
FExpressionInput * UMaterialExpressionLandscapeGrassOutput::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453304)

<a id="sym-1451344"></a>

## UMaterialExpressionLandscapeGrassOutput::GetInputName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 53 · prototype

```
FName UMaterialExpressionLandscapeGrassOutput::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453305)

<a id="sym-1451345"></a>

## UMaterialExpressionLandscapeGrassOutput::ValidateInputName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 54 · prototype

```
void UMaterialExpressionLandscapeGrassOutput::ValidateInputName(FGrassInput & Input) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453307)

<a id="sym-1451346"></a>

## UMaterialExpressionLandscapeGrassOutput::PostEditChangeProperty

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 59 · prototype

```
void UMaterialExpressionLandscapeGrassOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453306)

<a id="sym-1451347"></a>

## UMaterialExpressionLandscapeGrassOutput::GetInputValueType

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 62 · function

```
EMaterialValueType UMaterialExpressionLandscapeGrassOutput::GetInputValueType(int32 InputIndex)
```

AST · строки 62–62

```
62 Возвращает MCT_Float
```

<a id="sym-1451348"></a>

## UMaterialExpressionLandscapeGrassOutput::GetNumOutputs

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 65 · function

```
int32 UMaterialExpressionLandscapeGrassOutput::GetNumOutputs() const
```

Возвращает результат GrassTypes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает GrassTypes.Num()
```

<a id="sym-1451349"></a>

## UMaterialExpressionLandscapeGrassOutput::GetMaxOutputs

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 66 · function

```
int32 UMaterialExpressionLandscapeGrassOutput::GetMaxOutputs() const
```

AST · строки 66–66

```
66 Возвращает MaxGrassTypes
```

<a id="sym-1451350"></a>

## UMaterialExpressionLandscapeGrassOutput::GetFunctionName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeGrassOutput.h, строка 67 · function

```
FString UMaterialExpressionLandscapeGrassOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetGrassWeight". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает TEXT("GetGrassWeight")
```

<a id="sym-1451351"></a>

## FLayerBlendInput::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 29 · prototype

```
FLayerBlendInput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1451352"></a>

## FLayerBlendInput::FLayerBlendInput

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 54 · function

```
FLayerBlendInput::FLayerBlendInput()
```

AST · строки 54–60

```
55 Инициализирует — : BlendType(0) , PreviewWeight(0.0f) , ConstLayerInput(0.0f, 0.0f, 0.0f) , ConstHeightInput(0.0f)
59 Пустое тело функции.
```

<a id="sym-1451353"></a>

## UMaterialExpressionLandscapeLayerBlend::Serialize

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 72 · prototype

```
void UMaterialExpressionLandscapeLayerBlend::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454391)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1451354"></a>

## UMaterialExpressionLandscapeLayerBlend::PostEditChangeProperty

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 74 · prototype

```
void UMaterialExpressionLandscapeLayerBlend::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454401)

<a id="sym-1451355"></a>

## UMaterialExpressionLandscapeLayerBlend::GetInputValueType

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 78 · prototype

```
EMaterialValueType UMaterialExpressionLandscapeLayerBlend::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454395)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1451356"></a>

## UMaterialExpressionLandscapeLayerBlend::GetOutputValueType

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 79 · function

```
EMaterialValueType UMaterialExpressionLandscapeLayerBlend::GetOutputValueType(int32 InputIndex)
```

AST · строки 79–79

```
79 Возвращает MCT_Unknown
```

<a id="sym-1451357"></a>

## UMaterialExpressionLandscapeLayerBlend::IsResultMaterialAttributes

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 80 · prototype

```
bool UMaterialExpressionLandscapeLayerBlend::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454396)

<a id="sym-1451358"></a>

## UMaterialExpressionLandscapeLayerBlend::Compile

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 81 · prototype

```
int32 UMaterialExpressionLandscapeLayerBlend::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454397)

<a id="sym-1451359"></a>

## UMaterialExpressionLandscapeLayerBlend::GetCaption

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 82 · prototype

```
void UMaterialExpressionLandscapeLayerBlend::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454400)

<a id="sym-1451360"></a>

## UMaterialExpressionLandscapeLayerBlend::GetInputsView

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 83 · prototype

```
TArrayView<FExpressionInput * > UMaterialExpressionLandscapeLayerBlend::GetInputsView()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454392)

<a id="sym-1451361"></a>

## UMaterialExpressionLandscapeLayerBlend::GetInput

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 84 · prototype

```
FExpressionInput * UMaterialExpressionLandscapeLayerBlend::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454393)

<a id="sym-1451362"></a>

## UMaterialExpressionLandscapeLayerBlend::GetInputName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 85 · prototype

```
FName UMaterialExpressionLandscapeLayerBlend::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454394)

<a id="sym-1451363"></a>

## UMaterialExpressionLandscapeLayerBlend::GetLandscapeLayerNames

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 91 · prototype

```
void UMaterialExpressionLandscapeLayerBlend::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454402)

Комментарий исходника

```
Gets the landscape layer names
```

<a id="sym-1451364"></a>

## UMaterialExpressionLandscapeLayerBlend::GetReferencedTexture

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 93 · prototype

```
UObject * UMaterialExpressionLandscapeLayerBlend::GetReferencedTexture() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454398)

<a id="sym-1451365"></a>

## UMaterialExpressionLandscapeLayerBlend::GetReferencedTextures

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 94 · prototype

```
ReferencedTextureArray UMaterialExpressionLandscapeLayerBlend::GetReferencedTextures() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454399)

<a id="sym-1451366"></a>

## UMaterialExpressionLandscapeLayerBlend::CanReferenceTexture

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 95 · function

```
bool UMaterialExpressionLandscapeLayerBlend::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-1451367"></a>

## UMaterialExpressionLandscapeLayerBlend::Compile

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerBlend.h, строка 99 · prototype

```
int32 UMaterialExpressionLandscapeLayerBlend::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex,bool bForPreview)
```

Реализация для этой записи пока не установлена.

<a id="sym-1451368"></a>

## UMaterialExpressionLandscapeLayerCoords::Compile

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerCoords.h, строка 65 · prototype

```
int32 UMaterialExpressionLandscapeLayerCoords::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454405)

<a id="sym-1451369"></a>

## UMaterialExpressionLandscapeLayerCoords::GetCaption

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerCoords.h, строка 66 · prototype

```
void UMaterialExpressionLandscapeLayerCoords::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454406)

<a id="sym-1451370"></a>

## UMaterialExpressionLandscapeLayerSample::CanRenameNode

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSample.h, строка 30 · function

```
bool UMaterialExpressionLandscapeLayerSample::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-1451371"></a>

## UMaterialExpressionLandscapeLayerSample::GetEditableName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSample.h, строка 31 · prototype

```
FString UMaterialExpressionLandscapeLayerSample::GetEditableName() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454412)

<a id="sym-1451372"></a>

## UMaterialExpressionLandscapeLayerSample::SetEditableName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSample.h, строка 32 · prototype

```
void UMaterialExpressionLandscapeLayerSample::SetEditableName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454413)

<a id="sym-1451373"></a>

## UMaterialExpressionLandscapeLayerSample::Compile

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSample.h, строка 33 · prototype

```
int32 UMaterialExpressionLandscapeLayerSample::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454409)

<a id="sym-1451374"></a>

## UMaterialExpressionLandscapeLayerSample::GetCaption

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSample.h, строка 34 · prototype

```
void UMaterialExpressionLandscapeLayerSample::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454414)

<a id="sym-1451375"></a>

## UMaterialExpressionLandscapeLayerSample::MatchesSearchQuery

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSample.h, строка 35 · prototype

```
bool UMaterialExpressionLandscapeLayerSample::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454415)

<a id="sym-1451376"></a>

## UMaterialExpressionLandscapeLayerSample::GetLandscapeLayerNames

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSample.h, строка 41 · prototype

```
void UMaterialExpressionLandscapeLayerSample::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454416)

Комментарий исходника

```
Gets the landscape layer names
```

<a id="sym-1451377"></a>

## UMaterialExpressionLandscapeLayerSample::GetReferencedTexture

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSample.h, строка 43 · prototype

```
UObject * UMaterialExpressionLandscapeLayerSample::GetReferencedTexture() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454410)

<a id="sym-1451378"></a>

## UMaterialExpressionLandscapeLayerSample::GetReferencedTextures

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSample.h, строка 44 · prototype

```
ReferencedTextureArray UMaterialExpressionLandscapeLayerSample::GetReferencedTextures() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454411)

<a id="sym-1451379"></a>

## UMaterialExpressionLandscapeLayerSample::CanReferenceTexture

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSample.h, строка 45 · function

```
bool UMaterialExpressionLandscapeLayerSample::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1451380"></a>

## UMaterialExpressionLandscapeLayerSwitch::Serialize

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 37 · prototype

```
void UMaterialExpressionLandscapeLayerSwitch::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454427)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1451381"></a>

## UMaterialExpressionLandscapeLayerSwitch::IsResultMaterialAttributes

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 42 · prototype

```
bool UMaterialExpressionLandscapeLayerSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454419)

<a id="sym-1451382"></a>

## UMaterialExpressionLandscapeLayerSwitch::Compile

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 43 · prototype

```
int32 UMaterialExpressionLandscapeLayerSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454420)

<a id="sym-1451383"></a>

## UMaterialExpressionLandscapeLayerSwitch::CanRenameNode

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 44 · function

```
bool UMaterialExpressionLandscapeLayerSwitch::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1451384"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetEditableName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 45 · prototype

```
FString UMaterialExpressionLandscapeLayerSwitch::GetEditableName() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454423)

<a id="sym-1451385"></a>

## UMaterialExpressionLandscapeLayerSwitch::SetEditableName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 46 · prototype

```
void UMaterialExpressionLandscapeLayerSwitch::SetEditableName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454424)

<a id="sym-1451386"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetCaption

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 47 · prototype

```
void UMaterialExpressionLandscapeLayerSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454425)

<a id="sym-1451387"></a>

## UMaterialExpressionLandscapeLayerSwitch::MatchesSearchQuery

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 48 · prototype

```
bool UMaterialExpressionLandscapeLayerSwitch::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454426)

<a id="sym-1451388"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetReferencedTexture

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 50 · prototype

```
UObject * UMaterialExpressionLandscapeLayerSwitch::GetReferencedTexture() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454421)

<a id="sym-1451389"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetReferencedTextures

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 51 · prototype

```
ReferencedTextureArray UMaterialExpressionLandscapeLayerSwitch::GetReferencedTextures() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454422)

<a id="sym-1451390"></a>

## UMaterialExpressionLandscapeLayerSwitch::CanReferenceTexture

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 52 · function

```
bool UMaterialExpressionLandscapeLayerSwitch::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1451391"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetInputValueType

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 54 · function

```
EMaterialValueType UMaterialExpressionLandscapeLayerSwitch::GetInputValueType(int32 InputIndex)
```

AST · строки 54–54

```
54 Возвращает MCT_Unknown
```

<a id="sym-1451392"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetOutputValueType

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 55 · function

```
EMaterialValueType UMaterialExpressionLandscapeLayerSwitch::GetOutputValueType(int32 InputIndex)
```

AST · строки 55–55

```
55 Возвращает MCT_Unknown
```

<a id="sym-1451393"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetLandscapeLayerNames

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 60 · prototype

```
void UMaterialExpressionLandscapeLayerSwitch::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454429)

Комментарий исходника

```
Gets the landscape layer names
```

<a id="sym-1451394"></a>

## UMaterialExpressionLandscapeLayerSwitch::PostLoad

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerSwitch.h, строка 69 · prototype

```
void UMaterialExpressionLandscapeLayerSwitch::PostLoad()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454428)

Комментарий исходника

```
Do any object-specific cleanup required immediately after loading an object,
and immediately after any undo/redo.
```

<a id="sym-1451395"></a>

## UMaterialExpressionLandscapeLayerWeight::IsResultMaterialAttributes

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 42 · prototype

```
bool UMaterialExpressionLandscapeLayerWeight::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454433)

<a id="sym-1451396"></a>

## UMaterialExpressionLandscapeLayerWeight::Compile

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 43 · prototype

```
int32 UMaterialExpressionLandscapeLayerWeight::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454434)

<a id="sym-1451397"></a>

## UMaterialExpressionLandscapeLayerWeight::CanRenameNode

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 44 · function

```
bool UMaterialExpressionLandscapeLayerWeight::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1451398"></a>

## UMaterialExpressionLandscapeLayerWeight::GetEditableName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 45 · prototype

```
FString UMaterialExpressionLandscapeLayerWeight::GetEditableName() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454437)

<a id="sym-1451399"></a>

## UMaterialExpressionLandscapeLayerWeight::SetEditableName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 46 · prototype

```
void UMaterialExpressionLandscapeLayerWeight::SetEditableName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454438)

<a id="sym-1451400"></a>

## UMaterialExpressionLandscapeLayerWeight::GetCaption

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 47 · prototype

```
void UMaterialExpressionLandscapeLayerWeight::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454439)

<a id="sym-1451401"></a>

## UMaterialExpressionLandscapeLayerWeight::MatchesSearchQuery

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 48 · prototype

```
bool UMaterialExpressionLandscapeLayerWeight::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454440)

<a id="sym-1451402"></a>

## UMaterialExpressionLandscapeLayerWeight::GetReferencedTexture

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 50 · prototype

```
UObject * UMaterialExpressionLandscapeLayerWeight::GetReferencedTexture() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454435)

<a id="sym-1451403"></a>

## UMaterialExpressionLandscapeLayerWeight::GetReferencedTextures

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 51 · prototype

```
ReferencedTextureArray UMaterialExpressionLandscapeLayerWeight::GetReferencedTextures() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454436)

<a id="sym-1451404"></a>

## UMaterialExpressionLandscapeLayerWeight::CanReferenceTexture

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 52 · function

```
bool UMaterialExpressionLandscapeLayerWeight::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1451405"></a>

## UMaterialExpressionLandscapeLayerWeight::GetInputValueType

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 54 · function

```
EMaterialValueType UMaterialExpressionLandscapeLayerWeight::GetInputValueType(int32 InputIndex)
```

AST · строки 54–54

```
54 Возвращает static_cast<EMaterialValueType>(MCT_Float | MCT_MaterialAttributes)
```

<a id="sym-1451406"></a>

## UMaterialExpressionLandscapeLayerWeight::GetLandscapeLayerNames

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 59 · prototype

```
void UMaterialExpressionLandscapeLayerWeight::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454441)

Комментарий исходника

```
Gets the landscape layer names
```

<a id="sym-1451407"></a>

## UMaterialExpressionLandscapeLayerWeight::PostLoad

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeLayerWeight.h, строка 68 · prototype

```
void UMaterialExpressionLandscapeLayerWeight::PostLoad()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454432)

Комментарий исходника

```
Do any object-specific cleanup required immediately after loading an object,
and immediately after any undo/redo.
```

<a id="sym-1451408"></a>

## FPhysicalMaterialInput::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 14 · prototype

```
FPhysicalMaterialInput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1451409"></a>

## FPhysicalMaterialInput::FPhysicalMaterialInput

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 22 · function

```
FPhysicalMaterialInput::FPhysicalMaterialInput()
```

AST · строки 22–24

```
23 Инициализирует — : PhysicalMaterial(nullptr)
24 Пустое тело функции.
```

<a id="sym-1451410"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::PostEditChangeProperty

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 46 · prototype

```
void UMaterialExpressionLandscapePhysicalMaterialOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454449)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1451411"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetCaption

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 50 · prototype

```
void UMaterialExpressionLandscapePhysicalMaterialOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454444)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1451412"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetInputsView

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 51 · prototype

```
TArrayView<FExpressionInput * > UMaterialExpressionLandscapePhysicalMaterialOutput::GetInputsView()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454445)

<a id="sym-1451413"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetInput

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 52 · prototype

```
FExpressionInput * UMaterialExpressionLandscapePhysicalMaterialOutput::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454446)

<a id="sym-1451414"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetInputName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 53 · prototype

```
FName UMaterialExpressionLandscapePhysicalMaterialOutput::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454447)

<a id="sym-1451415"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetInputValueType

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 54 · function

```
EMaterialValueType UMaterialExpressionLandscapePhysicalMaterialOutput::GetInputValueType(int32 InputIndex)
```

AST · строки 54–54

```
54 Возвращает MCT_Float
```

<a id="sym-1451416"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::Compile

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 55 · prototype

```
int32 UMaterialExpressionLandscapePhysicalMaterialOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454448)

<a id="sym-1451417"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetNumOutputs

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 61 · function

```
int32 UMaterialExpressionLandscapePhysicalMaterialOutput::GetNumOutputs() const
```

Возвращает результат Inputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает Inputs.Num()
```

<a id="sym-1451418"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetMaxOutputs

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 62 · function

```
int32 UMaterialExpressionLandscapePhysicalMaterialOutput::GetMaxOutputs() const
```

AST · строки 62–62

```
62 Возвращает MaxPhysicalMaterials
```

<a id="sym-1451419"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetFunctionName

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.h, строка 63 · function

```
FString UMaterialExpressionLandscapePhysicalMaterialOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetPhysicalMaterial". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает TEXT("GetPhysicalMaterial")
```

<a id="sym-1451420"></a>

## UMaterialExpressionLandscapeVisibilityMask::Compile

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeVisibilityMask.h, строка 26 · prototype

```
int32 UMaterialExpressionLandscapeVisibilityMask::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454452)

<a id="sym-1451421"></a>

## UMaterialExpressionLandscapeVisibilityMask::GetCaption

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeVisibilityMask.h, строка 27 · prototype

```
void UMaterialExpressionLandscapeVisibilityMask::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454456)

<a id="sym-1451422"></a>

## UMaterialExpressionLandscapeVisibilityMask::GetLandscapeLayerNames

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeVisibilityMask.h, строка 33 · prototype

```
void UMaterialExpressionLandscapeVisibilityMask::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454455)

Комментарий исходника

```
Gets the landscape layer names
```

<a id="sym-1451423"></a>

## UMaterialExpressionLandscapeVisibilityMask::GetReferencedTexture

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeVisibilityMask.h, строка 35 · prototype

```
UObject * UMaterialExpressionLandscapeVisibilityMask::GetReferencedTexture() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454453)

<a id="sym-1451424"></a>

## UMaterialExpressionLandscapeVisibilityMask::GetReferencedTextures

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeVisibilityMask.h, строка 36 · prototype

```
ReferencedTextureArray UMaterialExpressionLandscapeVisibilityMask::GetReferencedTextures() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454454)

<a id="sym-1451425"></a>

## UMaterialExpressionLandscapeVisibilityMask::CanReferenceTexture

Source/Runtime/Landscape/Classes/Materials/MaterialExpressionLandscapeVisibilityMask.h, строка 37 · function

```
bool UMaterialExpressionLandscapeVisibilityMask::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1451426"></a>

## UE::Landscape::CanRenderGrassMap

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 22 · prototype

```
bool UE::Landscape::CanRenderGrassMap(ULandscapeComponent * Component)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453372)

<a id="sym-1451427"></a>

## UE::Landscape::IsRuntimeGrassMapGenerationSupported

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 24 · prototype

```
bool UE::Landscape::IsRuntimeGrassMapGenerationSupported()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453373)

<a id="sym-1451428"></a>

## UE::Landscape::Grass::ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 38 · prototype

```
UE::Landscape::Grass::ENUM_CLASS_FLAGS(EGrassWeightExporterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1451429"></a>

## FLandscapeGrassWeightExporter_RenderThread_FixLayout::~FLandscapeGrassWeightExporter_RenderThread_FixLayout

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 48 · prototype

```
FLandscapeGrassWeightExporter_RenderThread_FixLayout::~FLandscapeGrassWeightExporter_RenderThread_FixLayout()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1451430"></a>

## FLandscapeGrassWeightExporter_RenderThread::FLandscapeGrassWeightExporter_RenderThread

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 59 · prototype

```
FLandscapeGrassWeightExporter_RenderThread::FLandscapeGrassWeightExporter_RenderThread(int32 InComponentSizeVerts,int32 InSubsectionSizeQuads,int32 InNumSubsections,TConstArrayView<int32> InHeightMips,UE::Landscape::Grass::EGrassWeightExporterFlags InFlags)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453481)

<a id="sym-1451431"></a>

## FLandscapeGrassWeightExporter_RenderThread::~FLandscapeGrassWeightExporter_RenderThread

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 63 · prototype

```
FLandscapeGrassWeightExporter_RenderThread::~FLandscapeGrassWeightExporter_RenderThread()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453482)

<a id="sym-1451432"></a>

## FLandscapeGrassWeightExporter_RenderThread::GetTargetSize

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 65 · function

```
const FIntPoint & FLandscapeGrassWeightExporter_RenderThread::GetTargetSize() const
```

Границы Ctags · строки 65–65

```
65 Возвращает TargetSize
```

<a id="sym-1451433"></a>

## FLandscapeGrassWeightExporter_RenderThread::GetTileSize

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 67 · function

```
int32 FLandscapeGrassWeightExporter_RenderThread::GetTileSize() const
```

AST · строки 67–70

```
69 Возвращает ComponentSizeVerts
```

<a id="sym-1451434"></a>

## FLandscapeGrassWeightExporter_RenderThread::RenderLandscapeComponentToTexture_RenderThread

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 75 · prototype

```
void FLandscapeGrassWeightExporter_RenderThread::RenderLandscapeComponentToTexture_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef OutputTexture)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453484)

Комментарий исходника

```
Renders the components to the given texture.
```

<a id="sym-1451435"></a>

## FLandscapeGrassWeightExporter_RenderThread::GetTextureInfoForHeight

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 91 · prototype

```
TValueOrError<FIntRect,EHeightmapTextureInfoError> FLandscapeGrassWeightExporter_RenderThread::GetTextureInfoForHeight(const FIntPoint & InComponentKey,int32 InMipIndex=INDEX_NONE)
```

Комментарий исходника

```
Return the location of the height data for the requested component / mip in the output texture
@param InComponentKey Key of the component being requested
@param InMipIndex Requested mip index. If < 0, will return mip 0. Otherwise, the mip needs to have been requested in HeightMips

@return If the component / mip data is found, FIntRect contains the pixels containing the requested height data in the generated texture (channels R and G). 
 Returns an error otherwise.
```

<a id="sym-1451436"></a>

## FLandscapeGrassWeightExporter_RenderThread::GetTextureInfoForGrass

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 107 · prototype

```
TValueOrError<TPair<FIntRect,uint8>,EGrassmapTextureInfoError> FLandscapeGrassWeightExporter_RenderThread::GetTextureInfoForGrass(const FIntPoint & InComponentKey,const FName & InGrassName)
```

Комментарий исходника

```
Return the location of the grass data for the requested component in the output texture
@param InComponentKey Key of the component being requested
@param InGrassName Name of the grass map being requested 

@return If the component / grass data is found, a FIntRect that contains the pixels containing the requested grass data in the generated texture, along with the channel index. 
 Returns an error otherwise.
```

<a id="sym-1451437"></a>

## FLandscapeGrassWeightExporter_RenderThread::RenderLandscapeComponentToTexture_RenderThread

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 111 · prototype

```
void FLandscapeGrassWeightExporter_RenderThread::RenderLandscapeComponentToTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FLandscapeAsyncTextureReadback * AsyncReadbackPtr)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453483)

Комментарий исходника

```
Creates a texture and renders the component to it, and then and triggers a readback of the texture.
```

<a id="sym-1451438"></a>

## FLandscapeGrassWeightExporter_RenderThread::FComponentInfo::FComponentInfo

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 116 · prototype

```
FLandscapeGrassWeightExporter_RenderThread::FComponentInfo::FComponentInfo(ULandscapeComponent * InComponent,UE::Landscape::Grass::EGrassWeightExporterFlags InFlags,TConstArrayView<FName> InRequestedGrassNames,TConstArrayView<int32> InRequestedHeightMips)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453511)

<a id="sym-1451439"></a>

## FLandscapeGrassWeightExporter_RenderThread::FComponentInfo::GetNumPasses

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 119 · function

```
int32 FLandscapeGrassWeightExporter_RenderThread::FComponentInfo::GetNumPasses() const
```

Возвращает результат PerPassPerChannelGrassWeightIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает PerPassPerChannelGrassWeightIndices.Num()
```

<a id="sym-1451440"></a>

## FLandscapeGrassWeightExporter_RenderThread::FComponentInfo::HasMipHeightData

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 124 · function

```
bool FLandscapeGrassWeightExporter_RenderThread::FComponentInfo::HasMipHeightData() const
```

Результат определяет оператор != для левого операнда FirstHeightMipsPassIndex и правого операнда MAX_int32.

AST · строки 124–127

```
126 Возвращает FirstHeightMipsPassIndex != MAX_int32
```

<a id="sym-1451441"></a>

## FLandscapeGrassWeightExporter_RenderThread::FComponentInfo::FPassChannelIndex::operator ==

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 134 · function

```
bool FLandscapeGrassWeightExporter_RenderThread::FComponentInfo::FPassChannelIndex::operator ==(const FPassChannelIndex & InOther) const
```

AST · строки 134–137

```
136 Возвращает (PassIndex == InOther.PassIndex) && (ChannelIndex == InOther.ChannelIndex)
```

<a id="sym-1451442"></a>

## FLandscapeGrassWeightExporter_RenderThread::FComponentInfo::FPassChannelIndex::IsValidChannelIndex

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 139 · function

```
bool FLandscapeGrassWeightExporter_RenderThread::FComponentInfo::FPassChannelIndex::IsValidChannelIndex() const
```

AST · строки 139–142

```
141 Возвращает (ChannelIndex >= 0) && (ChannelIndex < 4)
```

<a id="sym-1451443"></a>

## FLandscapeGrassWeightExporter::FLandscapeGrassWeightExporter

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 183 · prototype

```
FLandscapeGrassWeightExporter::FLandscapeGrassWeightExporter(ALandscapeProxy * InLandscapeProxy,TArrayView<ULandscapeComponent * const> InLandscapeComponents,bool bInNeedsGrassmap=true,bool bInNeedsHeightmap=true,const TArray<int32> & InHeightMips={},bool bInRenderImmediately=true,bool bInReadbackToCPU=true)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453491)

<a id="sym-1451444"></a>

## FLandscapeGrassWeightExporter::FLandscapeGrassWeightExporter

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 192 · prototype

```
FLandscapeGrassWeightExporter::FLandscapeGrassWeightExporter(ALandscape * InLandscape,TArrayView<ULandscapeComponent * const> InRequestedComponents,UE::Landscape::Grass::EGrassWeightExporterFlags InFlags,TConstArrayView<FName> InRequestedGrassNames={},TConstArrayView<int32> InRequestedHeightMips={})
```

[Разбор связанной реализации](symbols-1454.md#sym-1453492)

Комментарий исходника

```
@param InLandscape - Parent landscape. All requested component must share the same parent landscape
@param InRequestedComponents - List of components for which to export weight (/height) maps
@param InFlags - Flags for specializing what to export and how to read back the results
@param InRequestedGrassNames - (Optional) List of grass map names requested for readback. If empty, all grass maps are exported
@param InRequestedHeightMips - (Optional) List of mip levels requested for reading back heightmaps
```

<a id="sym-1451445"></a>

## FLandscapeGrassWeightExporter::CheckAndUpdateAsyncReadback

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 199 · prototype

```
bool FLandscapeGrassWeightExporter::CheckAndUpdateAsyncReadback(bool & bOutRenderCommandsQueued,const bool bInForceFinish=false)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453494)

Комментарий исходника

```
If using the async readback path, check its status and update if needed. Return true when the AsyncReadbackResults are available.
You must call this periodically, or the async readback may not complete.
bInForceFinish will force the RenderThread to wait until GPU completes the readback, ensuring the readback is completed after the render thread executes the command.
NOTE: you may still see false returned, this just means the render thread hasn't executed the command yet.
```

<a id="sym-1451446"></a>

## FLandscapeGrassWeightExporter::IsAsyncReadbackComplete

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 202 · prototype

```
bool FLandscapeGrassWeightExporter::IsAsyncReadbackComplete()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453495)

Комментарий исходника

```
return true if the async readback is complete.  (Does not update the readback state)
```

<a id="sym-1451447"></a>

## FLandscapeGrassWeightExporter::FetchResults

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 207 · prototype

```
TMap<ULandscapeComponent *,TUniquePtr<FLandscapeComponentGrassData>,TInlineSetAllocator<1>> FLandscapeGrassWeightExporter::FetchResults(bool bFreeAsyncReadback)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453506)

Комментарий исходника

```
Fetches the results from the GPU texture and translates them into FLandscapeComponentGrassDatas.
If using async readback, requires AsyncReadback to be complete before calling this.
bFreeAsyncReadback if true will call FreeAsyncReadback() to free the readback resource (otherwise you must do it manually)
```

<a id="sym-1451448"></a>

## FLandscapeGrassWeightExporter::FreeAsyncReadback

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 210 · prototype

```
void FLandscapeGrassWeightExporter::FreeAsyncReadback()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453503)

<a id="sym-1451449"></a>

## FLandscapeGrassWeightExporter::ApplyResults

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 213 · prototype

```
void FLandscapeGrassWeightExporter::ApplyResults(TMap<ULandscapeComponent *,TUniquePtr<FLandscapeComponentGrassData>,TInlineSetAllocator<1>> & Results)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453510)

Комментарий исходника

```
Applies the results using pre-fetched data.
```

<a id="sym-1451450"></a>

## FLandscapeGrassWeightExporter::ApplyResults

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 217 · prototype

```
void FLandscapeGrassWeightExporter::ApplyResults()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453509)

Комментарий исходника

```
Fetches the results and applies them to the landscape components
If using async readback, requires AsyncReadback to be complete before calling this.
```

<a id="sym-1451451"></a>

## FLandscapeGrassWeightExporter::CancelAndSelfDestruct

Source/Runtime/Landscape/Internal/LandscapeGrassWeightExporter.h, строка 219 · prototype

```
void FLandscapeGrassWeightExporter::CancelAndSelfDestruct()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453504)

<a id="sym-1451452"></a>

## AControlPointMeshActor::AControlPointMeshActor

Source/Runtime/Landscape/Private/ControlPointMeshActor.cpp, строка 20 · function

```
AControlPointMeshActor::AControlPointMeshActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–31

```
21 Инициализирует — : Super(ObjectInitializer)
23 Вызывает SetCanBeDamaged(false)
25 Записывает в ControlPointMeshComponent значение ObjectInitializer.CreateDefaultSubobject<UControlPointMeshComponent>(this, TEXT("ControlPointMeshComponent0"))
26 Вызывает ControlPointMeshComponent->SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
27 Записывает в ControlPointMeshComponent->Mobility значение EComponentMobility::Static
28 Вызывает ControlPointMeshComponent->SetGenerateOverlapEvents(false)
30 Записывает в RootComponent значение ControlPointMeshComponent
```

<a id="sym-1451453"></a>

## AControlPointMeshActor::GetDetailedInfoInternal

Source/Runtime/Landscape/Private/ControlPointMeshActor.cpp, строка 34 · function

```
FString AControlPointMeshActor::GetDetailedInfoInternal() const
```

AST · строки 34–38

```
36 Вызывает check(ControlPointMeshComponent != nullptr)
37 Возвращает ControlPointMeshComponent->GetDetailedInfoInternal()
```

<a id="sym-1451454"></a>

## AControlPointMeshActor::SetMobility

Source/Runtime/Landscape/Private/ControlPointMeshActor.cpp, строка 40 · function

```
void AControlPointMeshActor::SetMobility(EComponentMobility::Type InMobility)
```

AST · строки 40–44

```
42 Вызывает check(ControlPointMeshComponent != nullptr)
43 Вызывает ControlPointMeshComponent->SetMobility(InMobility)
```

<a id="sym-1451455"></a>

## AControlPointMeshActor::GetReferencedContentObjects

Source/Runtime/Landscape/Private/ControlPointMeshActor.cpp, строка 48 · function

```
bool AControlPointMeshActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 48–58

```
50 Вызывает Super::GetReferencedContentObjects(Objects)
52 Вызывает check(ControlPointMeshComponent != nullptr)
53 Если (ControlPointMeshComponent->GetStaticMesh() != nullptr)
55   Вызывает Objects.Add(ControlPointMeshComponent->GetStaticMesh())
57 Возвращает true
```

<a id="sym-1451456"></a>

## AControlPointMeshActor::CheckForErrors

Source/Runtime/Landscape/Private/ControlPointMeshActor.cpp, строка 60 · function

```
void AControlPointMeshActor::CheckForErrors()
```

AST · строки 60–73

```
62 Вызывает Super::CheckForErrors()
64 Объявляет — FMessageLog MapCheck("MapCheck");
66 Если (ControlPointMeshComponent->GetStaticMesh() == nullptr)
68   Вызывает MapCheck.Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_ControlPointMeshNull", "ControlPoint mesh actor has NULL StaticMesh property"))) ->AddToken(FMapErrorToken::Create(FMapErrors::StaticMeshNull))
```

<a id="sym-1451457"></a>

## AControlPointMeshActor::GetControlPointMeshComponent

Source/Runtime/Landscape/Private/ControlPointMeshActor.cpp, строка 78 · function

```
UControlPointMeshComponent * AControlPointMeshActor::GetControlPointMeshComponent() const
```

AST · строки 78–78

```
78 Возвращает ControlPointMeshComponent
```

<a id="sym-1451458"></a>

## DEFINE_STAT

Source/Runtime/Landscape/Private/Landscape.cpp, строка 134 · prototype

```
DEFINE_STAT(STAT_LandscapeDynamicDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1451459"></a>

## DEFINE_STAT

Source/Runtime/Landscape/Private/Landscape.cpp, строка 135 · prototype

```
DEFINE_STAT(STAT_LandscapeVFDrawTimeVS)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1451460"></a>

## DEFINE_STAT

Source/Runtime/Landscape/Private/Landscape.cpp, строка 136 · prototype

```
DEFINE_STAT(STAT_LandscapeVFDrawTimePS)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1451461"></a>

## DEFINE_STAT

Source/Runtime/Landscape/Private/Landscape.cpp, строка 137 · prototype

```
DEFINE_STAT(STAT_LandscapeComponentRenderPasses)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1451462"></a>

## DEFINE_STAT

Source/Runtime/Landscape/Private/Landscape.cpp, строка 138 · prototype

```
DEFINE_STAT(STAT_LandscapeDrawCalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1451463"></a>

## DEFINE_STAT

Source/Runtime/Landscape/Private/Landscape.cpp, строка 139 · prototype

```
DEFINE_STAT(STAT_LandscapeTriangles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1451464"></a>

## DEFINE_STAT

Source/Runtime/Landscape/Private/Landscape.cpp, строка 140 · prototype

```
DEFINE_STAT(STAT_LandscapeLayersRegenerateDrawCalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1451465"></a>

## LandscapeCookStats::__anone42aeb980102

Source/Runtime/Landscape/Private/Landscape.cpp, строка 147 · function

```
LandscapeCookStats::__anone42aeb980102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Вызывает UsageStats.LogStats(AddStat, TEXT("Landscape.Usage"), TEXT(""))
```

<a id="sym-1451466"></a>

## PrintNumLandscapeShadows

Source/Runtime/Landscape/Private/Landscape.cpp, строка 155 · function

```
void PrintNumLandscapeShadows()
```

AST · строки 155–169

```
157 Объявляет — int32 NumComponents = 0;
158 Объявляет — int32 NumShadowCasters = 0;
159 Цикл — for (TObjectIterator<ULandscapeComponent> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
161   Объявляет — ULandscapeComponent* LC = *It;
162   Операция — NumComponents++
163   Если (LC->CastShadow && LC->bCastDynamicShadow)
165     Операция — NumShadowCasters++
168 Вызывает UE_LOGF(LogLandscape, Log, "%d/%d landscape components cast shadows", NumShadowCasters, NumComponents)
```

<a id="sym-1451467"></a>

## FCompareULandscapeComponentClosest::FCompareULandscapeComponentClosest

Source/Runtime/Landscape/Private/Landscape.cpp, строка 285 · function

```
FCompareULandscapeComponentClosest::FCompareULandscapeComponentClosest(const FIntPoint & InCenter)
```

AST · строки 285–285

```
285 Инициализирует — : Center(InCenter)
285 Пустое тело функции.
```

<a id="sym-1451468"></a>

## FCompareULandscapeComponentClosest::operator ()

Source/Runtime/Landscape/Private/Landscape.cpp, строка 287 · function

```
bool FCompareULandscapeComponentClosest::operator ()(const ULandscapeComponent * A,const ULandscapeComponent * B) const
```

AST · строки 287–296

```
289 Объявляет — const FIntPoint ABase = A->GetSectionBase();
290 Объявляет — const FIntPoint BBase = B->GetSectionBase();
292 Объявляет — int32 DistA = (ABase - Center).SizeSquared();
293 Объявляет — int32 DistB = (BBase - Center).SizeSquared();
295 Возвращает DistA < DistB
```

<a id="sym-1451469"></a>

## ULandscapeComponent::ULandscapeComponent

Source/Runtime/Landscape/Private/Landscape.cpp, строка 302 · function

```
ULandscapeComponent::ULandscapeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 302–348

```
303 Инициализирует — : Super(ObjectInitializer) , bNaniteActive(false) #if WITH_EDITORONLY_DATA , LayerUpdateFlagPerMode(0) , bPendingCollisionDataUpdate(false) , bPendingLayerCollisionDataUpdate(false) , WeightmapsHash(0) , SplineHash(0) , PhysicalMaterialHash(0) #endif , GrassData(MakeShared<FLandscapeComponentGrassData>()) , ChangeTag(0)
316 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
317 Вызывает SetGenerateOverlapEvents(false)
319 Записывает в bUseAsOccluder значение true
320 Записывает в bAllowCullDistanceVolume значение false
321 Записывает в CollisionMipLevel значение 0
322 Записывает в StaticLightingResolution значение 0.f
324 Вызывает MaterialInstances.AddDefaulted()
325 Вызывает LODIndexToMaterialIndex.AddDefaulted()
327 Записывает в HeightmapScaleBias значение FVector4(0.0f, 0.0f, 0.0f, 1.0f)
328 Записывает в WeightmapScaleBias значение FVector4(0.0f, 0.0f, 0.0f, 1.0f)
330 Записывает в bBoundsChangeTriggersStreamingDataRebuild значение true
331 Записывает в ForcedLOD значение -1
332 Записывает в LODBias значение 0
333 Ветка препроцессора — #if WITH_EDITORONLY_DATA
334   Записывает в LightingLODBias значение -1
337 Записывает в Mobility значение EComponentMobility::Static
339 Ветка препроцессора — #if WITH_EDITORONLY_DATA
340   Записывает в EditToolRenderData значение FLandscapeEditToolRenderData()
344 Записывает в AlwaysLoadOnServer значение false
347 Записывает в TranslucencySortPriority значение -1
```

<a id="sym-1451470"></a>

## ULandscapeComponent::GetMaterialInstanceCount

Source/Runtime/Landscape/Private/Landscape.cpp, строка 350 · function

```
int32 ULandscapeComponent::GetMaterialInstanceCount(bool InDynamic) const
```

AST · строки 350–360

```
352 Объявляет — ALandscapeProxy* Actor = GetLandscapeProxy();
354 Если (Actor != nullptr && Actor->bUseDynamicMaterialInstance && InDynamic)
356   Возвращает MaterialInstancesDynamic.Num()
359 Возвращает MaterialInstances.Num()
```

<a id="sym-1451471"></a>

## ULandscapeComponent::GetMaterialInstance

Source/Runtime/Landscape/Private/Landscape.cpp, строка 362 · function

```
UMaterialInstance * ULandscapeComponent::GetMaterialInstance(int32 InIndex,bool InDynamic) const
```

AST · строки 362–374

```
364 Объявляет — ALandscapeProxy* Actor = GetLandscapeProxy();
366 Если (Actor != nullptr && Actor->bUseDynamicMaterialInstance && InDynamic)
368   Вызывает check(MaterialInstancesDynamic.IsValidIndex(InIndex))
369   Возвращает MaterialInstancesDynamic[InIndex]
372 Вызывает check(MaterialInstances.IsValidIndex(InIndex))
373 Возвращает MaterialInstances[InIndex]
```

<a id="sym-1451472"></a>

## ULandscapeComponent::GetCurrentRuntimeMaterialInstanceCount

Source/Runtime/Landscape/Private/Landscape.cpp, строка 376 · function

```
int32 ULandscapeComponent::GetCurrentRuntimeMaterialInstanceCount() const
```

AST · строки 376–388

```
378 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
379 Объявляет — UWorld* World = GetWorld();
380 Объявляет — const bool bIsMobile = (World != nullptr) && (World->GetFeatureLevel() == ERHIFeatureLevel::ES3_1);
381 Если (bIsMobile)
383   Возвращает MobileMaterialInterfaces.Num()
386 Объявляет — bool bDynamic = Proxy->bUseDynamicMaterialInstance;
387 Возвращает GetMaterialInstanceCount(bDynamic)
```

<a id="sym-1451473"></a>

## ULandscapeComponent::GetCurrentRuntimeMaterialInterface

Source/Runtime/Landscape/Private/Landscape.cpp, строка 390 · function

```
UMaterialInterface * ULandscapeComponent::GetCurrentRuntimeMaterialInterface(int32 InIndex) const
```

AST · строки 390–403

```
392 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
393 Объявляет — UWorld* World = GetWorld();
394 Объявляет — bool bIsMobile = (World != nullptr) && (World->GetFeatureLevel() == ERHIFeatureLevel::ES3_1);
395 Если (bIsMobile)
397   Вызывает check(MobileMaterialInterfaces.IsValidIndex(InIndex))
398   Возвращает MobileMaterialInterfaces[InIndex]
401 Объявляет — bool bDynamic = Proxy->bUseDynamicMaterialInstance;
402 Возвращает GetMaterialInstance(InIndex, bDynamic)
```

<a id="sym-1451474"></a>

## ULandscapeComponent::GetMaterialInstanceDynamic

Source/Runtime/Landscape/Private/Landscape.cpp, строка 405 · function

```
UMaterialInstanceDynamic * ULandscapeComponent::GetMaterialInstanceDynamic(int32 InIndex) const
```

AST · строки 405–418

```
407 Объявляет — ALandscapeProxy* Actor = GetLandscapeProxy();
409 Если (Actor != nullptr && Actor->bUseDynamicMaterialInstance)
411   Если (MaterialInstancesDynamic.IsValidIndex(InIndex))
413     Возвращает MaterialInstancesDynamic[InIndex]
417 Возвращает nullptr
```

<a id="sym-1451475"></a>

## ULandscapeComponent::BeginCacheForCookedPlatformData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 422 · function

```
void ULandscapeComponent::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 422–433

```
424 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
426 Если (!HasAnyFlags(RF_ClassDefaultObject))
428   Если (TargetPlatform->SupportsFeature(ETargetPlatformFeatures::MobileRendering))
430     Вызывает CheckGenerateMobilePlatformData(/*bIsCooking = */ true, TargetPlatform)
```

<a id="sym-1451476"></a>

## ALandscapeProxy::CheckGenerateMobilePlatformData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 435 · function

```
void ALandscapeProxy::CheckGenerateMobilePlatformData(bool bIsCooking,const ITargetPlatform * TargetPlatform)
```

AST · строки 435–441

```
437 Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
439   Вызывает Component->CheckGenerateMobilePlatformData(bIsCooking, TargetPlatform)
```

<a id="sym-1451477"></a>

## ALandscapeProxy::IsNaniteMeshUpToDate

Source/Runtime/Landscape/Private/Landscape.cpp, строка 443 · function

```
bool ALandscapeProxy::IsNaniteMeshUpToDate() const
```

AST · строки 443–457

```
445 Если (IsNaniteEnabled() && !HasAnyFlags(RF_ClassDefaultObject) && LandscapeComponents.Num() > 0)
449   Если (GIsEditor)
451     Объявляет — const FGuid NaniteContentId = GetNaniteContentId();
452     Возвращает AreNaniteComponentsValid(NaniteContentId)
456 Возвращает true
```

<a id="sym-1451478"></a>

## ALandscapeProxy::UpdateNaniteRepresentationAsync

Source/Runtime/Landscape/Private/Landscape.cpp, строка 459 · function

```
FGraphEventRef ALandscapeProxy::UpdateNaniteRepresentationAsync(const ITargetPlatform * InTargetPlatform)
```

AST · строки 459–536

```
461 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ALandscapeProxy::UpdateNaniteRepresentationAsync)
462 Объявляет — FGraphEventRef BatchBuildEvent;
463 Вызывает check(GIsEditor)
465 Если (IsNaniteEnabled() && !HasAnyFlags(RF_ClassDefaultObject) && LandscapeComponents.Num() > 0)
469   Вызывает UpdateNaniteMaterialUsage()
471   Объявляет — int32 NumNewNaniteComponents = NumNaniteRequiredComponents();
472   Если (NumNewNaniteComponents != NaniteComponents.Num())
474     Вызывает RemoveNaniteComponents()
475     Вызывает CreateNaniteComponents(NumNewNaniteComponents)
478   Объявляет — const bool bNaniteContentDirty = !IsNaniteMeshUpToDate();
479   Если (bNaniteContentDirty && IsRunningCookCommandlet())
481     Вызывает UE_LOGF(LogLandscape, Display, "Landscape Nanite out of date. Map requires resaving. Actor: '%ls' Package: '%ls'", *GetActorNameOrLabel(), *GetPackage()->GetName())
485   Если (bNaniteContentDirty)
487     Вызывает SetSourceComponentsForNaniteComponents()
490   Объявляет — FGraphEventArray UpdateDependencies;
491   Цикл — for (int32 i = 0; i < NumNewNaniteComponents; ++i)
493     Объявляет — FGraphEventArray SingleProxyDependencies;
495     Если (bNaniteContentDirty)
497       Объявляет — FGraphEventRef ComponentProcessTask = NaniteComponents[i]->InitializeForLandscapeAsync(this, GetNaniteContentId(), NaniteComponents[i]->GetSourceLandscapeComponents(), i);
498       Вызывает SingleProxyDependencies.Add(ComponentProcessTask)
502     Объявляет — TWeakObjectPtr<ULandscapeNaniteComponent> WeakComponent = NaniteComponents[i];
503     Объявляет — TWeakObjectPtr<ALandscapeProxy> WeakProxy = this;
504     Объявляет — FGraphEventRef FinalizeEvent = FFunctionGraphTask::CreateAndDispatchWhenReady([WeakComponent, WeakProxy, Name = GetActorNameOrLabel(), InTargetPlatform]() { if (!WeakComponent.IsValid() || !WeakProxy.IsValid()) { UE_LOGF(LogLandscape, Log, "UpdateNaniteRepresentationAsync Component on: '%ls' Is Invalid", *Name); return; } WeakComponent->InitializePlatformForLandscape(WeakProxy.Get(), InTargetPlatform); WeakComponent->UpdatedSharedPropertiesFromActor(); }, TStatId(), &SingleProxyDependencies, ENamedThreads::GameThread);
517     Вызывает UpdateDependencies.Add(FinalizeEvent)
520   Записывает в BatchBuildEvent значение FFunctionGraphTask::CreateAndDispatchWhenReady([] {}, TStatId(), &UpdateDependencies, ENamedThreads::GameThread)
523   Если (UWorld* World = GetWorld())
525     Объявляет — ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>();
526     Вызывает check(LandscapeSubsystem != nullptr)
527     Вызывает LandscapeSubsystem->AddNaniteFinalizeBuildEvent(BatchBuildEvent)
530 Иначе
532   Вызывает InvalidateNaniteRepresentation(/* bInCheckContentId = */false)
535 Возвращает BatchBuildEvent
```

<a id="sym-1451479"></a>

## ALandscapeProxy::UpdateNaniteRepresentationAsync::__anone42aeb980202

Source/Runtime/Landscape/Private/Landscape.cpp, строка 504 · function

```
ALandscapeProxy::UpdateNaniteRepresentationAsync::__anone42aeb980202()
```

Лямбда AST · строки 504–512

```
504 Захват лямбды — [WeakComponent, WeakProxy, Name = GetActorNameOrLabel(), InTargetPlatform]
505 Если (!WeakComponent.IsValid() || !WeakProxy.IsValid())
507   Вызывает UE_LOGF(LogLandscape, Log, "UpdateNaniteRepresentationAsync Component on: '%ls' Is Invalid", *Name)
508   Завершает вызов без значения
510 Вызывает WeakComponent->InitializePlatformForLandscape(WeakProxy.Get(), InTargetPlatform)
511 Вызывает WeakComponent->UpdatedSharedPropertiesFromActor()
```

<a id="sym-1451480"></a>

## ALandscapeProxy::UpdateNaniteRepresentationAsync::__anone42aeb980302

Source/Runtime/Landscape/Private/Landscape.cpp, строка 520 · function

```
ALandscapeProxy::UpdateNaniteRepresentationAsync::__anone42aeb980302
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — []
520 Пустое тело функции.
```

<a id="sym-1451481"></a>

## ALandscapeProxy::UpdateNaniteRepresentation

Source/Runtime/Landscape/Private/Landscape.cpp, строка 538 · function

```
void ALandscapeProxy::UpdateNaniteRepresentation(const ITargetPlatform * InTargetPlatform)
```

AST · строки 538–577

```
540 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ALandscapeProxy::UpdateNaniteRepresentation)
541 Вызывает check(IsInGameThread())
543 Если (!GIsEditor)
545   Завершает вызов без значения
549 Если (!IsNaniteEnabled())
551   Вызывает RemoveNaniteComponents()
552   Завершает вызов без значения
555 Объявляет — FGraphEventRef GraphEvent = UpdateNaniteRepresentationAsync(InTargetPlatform);
557 Объявляет — UWorld* World = GetWorld();
558 Если (World == nullptr)
560   Завершает вызов без значения
563 Объявляет — ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>();
564 Вызывает check(LandscapeSubsystem != nullptr)
566 Если (!GraphEvent.IsValid())
568   Завершает вызов без значения
571 Если (!LandscapeSubsystem->IsMultithreadedNaniteBuildEnabled() || IsRunningCookCommandlet())
573   Объявляет — const bool bAllNaniteBuildsDone = LandscapeSubsystem->FinishAllNaniteBuildsInFlightNow(ULandscapeSubsystem::EFinishAllNaniteBuildsInFlightFlags::Default);
575   Вызывает check(bAllNaniteBuildsDone)
```

<a id="sym-1451482"></a>

## ALandscapeProxy::InvalidateNaniteRepresentation

Source/Runtime/Landscape/Private/Landscape.cpp, строка 579 · function

```
void ALandscapeProxy::InvalidateNaniteRepresentation(bool bInCheckContentId)
```

AST · строки 579–589

```
581 Если (HasNaniteComponents())
584   Если (!IsNaniteEnabled() || !bInCheckContentId || !IsNaniteMeshUpToDate())
586     Вызывает RemoveNaniteComponents()
```

<a id="sym-1451483"></a>

## ALandscapeProxy::InvalidateOrUpdateNaniteRepresentation

Source/Runtime/Landscape/Private/Landscape.cpp, строка 591 · function

```
void ALandscapeProxy::InvalidateOrUpdateNaniteRepresentation(bool bInCheckContentId,const ITargetPlatform * InTargetPlatform)
```

AST · строки 591–610

```
593 Объявляет — UWorld* World = GetWorld();
594 Если (World == nullptr)
596   Завершает вызов без значения
599 Объявляет — ULandscapeSubsystem* Subsystem = World->GetSubsystem<ULandscapeSubsystem>();
600 Вызывает check(Subsystem != nullptr)
602 Если (Subsystem->IsLiveNaniteRebuildEnabled())
604   Вызывает UpdateNaniteRepresentation(InTargetPlatform)
606 Иначе
608   Вызывает InvalidateNaniteRepresentation(bInCheckContentId)
```

<a id="sym-1451484"></a>

## ALandscapeProxy::GetNaniteContentId

Source/Runtime/Landscape/Private/Landscape.cpp, строка 612 · function

```
FGuid ALandscapeProxy::GetNaniteContentId() const
```

AST с фрагментами · строки 612–703

```
614 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ALandscapeProxy::GetNaniteContentId)
618 Вызывает check(GIsEditor)
620 Если (!IsNaniteEnabled())
622   Возвращает FGuid()
625 Объявляет — FBufferArchive ContentStateAr;
627 Объявляет — int32 LocalNaniteLODIndex = GetNaniteLODIndex();
628 Операция — ContentStateAr << LocalNaniteLODIndex
630 Операция — struct FCompareULandscapeComponentBySectionBase { FORCEINLINE bool operator()(const ULandscapeComponent* A, const ULandscapeComponent* B) const { if (!A) { return true; } if (!B) { return false; } // Sort components based on their SectionBase (i.e. 2D index relative to the entire landscape) to ensure stable ID generation return (A->GetSectionBase().X == B->GetSectionBase().X) ? (A->GetSectionBase().Y < B->GetSectionBase().Y) : (A->GetSectionBase().X < B->GetSectionBase().X); } }
646 Объявляет — TArray<ULandscapeComponent*> StableOrderComponents(LandscapeComponents);
647 Вызывает Algo::Sort(StableOrderComponents, FCompareULandscapeComponentBySectionBase())
649 Перебор — for (ULandscapeComponent* Component : StableOrderComponents)
651   Если (Component == nullptr)
653     Переходит к следующей итерации — continue;
657   Объявляет — static FGuid ExportRawMeshGuid("36208D9A475B4D93B33BF84FFEDA1536");
658   Операция — ContentStateAr << ExportRawMeshGuid
660   Объявляет — FGuid HeightmapGuid = ULandscapeTextureHash::GetHash(Component->GetHeightmap());
661   Операция — ContentStateAr << HeightmapGuid
664   Операция — ContentStateAr << Component->HeightmapScaleBias.Z
665   Операция — ContentStateAr << Component->HeightmapScaleBias.W
670   Если (Component->ComponentHasVisibilityPainted())
672     Объявляет — const TArray<UTexture2D*>& WeightmapTextures = Component->GetWeightmapTextures();
673     Объявляет — const TArray<FWeightmapLayerAllocationInfo>& AllocInfos = Component->GetWeightmapLayerAllocations();
674     Перебор — for (const FWeightmapLayerAllocationInfo& AllocInfo : AllocInfos)
676       Если (AllocInfo.IsAllocated() && AllocInfo.LayerInfo == ALandscapeProxy::VisibilityLayer)
678         Объявляет — UTexture2D* VisibilityWeightmap = WeightmapTextures[AllocInfo.WeightmapTextureIndex];
679         Вызывает check(VisibilityWeightmap != nullptr)
683         Объявляет — FGuid VisibilityWeightmapGuid = VisibilityWeightmap->Source.GetId();
684         Операция — ContentStateAr << VisibilityWeightmapGuid
691 Объявляет — int32 NaniteSkirtEnabled = bNaniteSkirtEnabled;
692 Объявляет — float NaniteSkirtDepthTest = bNaniteSkirtEnabled ? NaniteSkirtDepth : 0.0f;
693 Операция — ContentStateAr << NaniteSkirtEnabled
694 Операция — ContentStateAr << NaniteSkirtDepthTest
695 Объявляет — int32 NanitePositionPrecisionCopy = NanitePositionPrecision;
696 Операция — ContentStateAr << NanitePositionPrecisionCopy
697 Объявляет — float NaniteMaxEdgeLengthFactorCopy = NaniteMaxEdgeLengthFactor;
698 Операция — ContentStateAr << NaniteMaxEdgeLengthFactorCopy
700 Объявляет — uint32 Hash[5];
701 Вызывает FSHA1::HashBuffer(ContentStateAr.GetData(), ContentStateAr.Num(), (uint8*)Hash)
702 Возвращает FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3])
```

<a id="sym-1451485"></a>

## ALandscapeProxy::GetNaniteContentId::FCompareULandscapeComponentBySectionBase::operator ()

Source/Runtime/Landscape/Private/Landscape.cpp, строка 632 · function

```
bool ALandscapeProxy::GetNaniteContentId::FCompareULandscapeComponentBySectionBase::operator ()(const ULandscapeComponent * A,const ULandscapeComponent * B) const
```

AST · строки 632–644

```
634 Если (!A)
636   Возвращает true
638 Если (!B)
640   Возвращает false
643 Возвращает (A->GetSectionBase().X == B->GetSectionBase().X) ? (A->GetSectionBase().Y < B->GetSectionBase().Y) : (A->GetSectionBase().X < B->GetSectionBase().X)
```

<a id="sym-1451486"></a>

## ALandscapeProxy::CheckForErrors

Source/Runtime/Landscape/Private/Landscape.cpp, строка 705 · function

```
void ALandscapeProxy::CheckForErrors()
```

AST · строки 705–710

```
707 Вызывает Super::CheckForErrors()
709 Вызывает ValidateGrassTypeOverrides()
```

<a id="sym-1451487"></a>

## ALandscapeProxy::ValidateGrassTypeOverrides

Source/Runtime/Landscape/Private/Landscape.cpp, строка 712 · function

```
void ALandscapeProxy::ValidateGrassTypeOverrides()
```

AST · строки 712–758

```
714 Если (GrassTypesOverrides.IsEmpty())
716   Завершает вызов без значения
719 Объявляет — TSet<UMaterialInterface*> LandscapeMaterials;
720 Вызывает RetrieveAllLandscapeMaterials(LandscapeMaterials)
722 Объявляет — TArray<FString> MissingGrassOverrides;
723 Перебор — for (const auto& ItPair : GrassTypesOverrides)
725   Объявляет — FName GrassName = ItPair.Key.Name;
726   Если (!GrassName.IsNone())
729     Если (Algo::NoneOf(LandscapeMaterials, [&GrassName](UMaterialInterface* InMaterial) { return InMaterial->GetCachedExpressionData().NamedGrassTypes.Contains(GrassName); }))
734       Вызывает MissingGrassOverrides.AddUnique(GrassName.ToString())
739 Если (!MissingGrassOverrides.IsEmpty())
741   Объявляет — TArray<FString> LandscapeMaterialStrings;
742   Вызывает LandscapeMaterialStrings.Reserve(LandscapeMaterials.Num())
743   Вызывает Algo::Transform(LandscapeMaterials, LandscapeMaterialStrings, [](UMaterialInterface* InMaterial) { return InMaterial->GetName(); })
745   Объявляет — FFormatNamedArguments Arguments;
746   Вызывает Arguments.Add(TEXT("NumMissingGrassOverrides"), MissingGrassOverrides.Num())
747   Вызывает Arguments.Add(TEXT("MissingGrassOverrides"), FText::FromString(FString::Join(MissingGrassOverrides, TEXT(","))))
748   Вызывает Arguments.Add(TEXT("NumLandscapeMaterials"), LandscapeMaterialStrings.Num())
749   Вызывает Arguments.Add(TEXT("LandscapeMaterials"), FText::FromString(FString::Join(LandscapeMaterialStrings, TEXT(","))))
751   Объявляет — FMessageLog MessageLog("MapCheck");
752   Вызывает MessageLog.Warning()->AddToken(FUObjectToken::Create(this, FText::FromString(GetActorNameOrLabel()))) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_InvalidLandscapeGrassTypesOverride", "None of the following grass type overrides '{MissingGrassOverrides}' can be found in the proxy landscape " "{NumLandscapeMaterials}|plural(one=material,other=materials) '{LandscapeMaterials}'. {NumMissingGrassOverrides}|plural(one=This override,other=These overrides) will be ineffective."), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::LandscapeProxyInvalidGrassTypesOverride_Warning))
```

<a id="sym-1451488"></a>

## ALandscapeProxy::ValidateGrassTypeOverrides::__anone42aeb980402

Source/Runtime/Landscape/Private/Landscape.cpp, строка 730 · function

```
ALandscapeProxy::ValidateGrassTypeOverrides::__anone42aeb980402(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 730–732

```
729 Захват лямбды — [&GrassName]
731 Возвращает InMaterial->GetCachedExpressionData().NamedGrassTypes.Contains(GrassName)
```

<a id="sym-1451489"></a>

## ALandscapeProxy::ValidateGrassTypeOverrides::__anone42aeb980502

Source/Runtime/Landscape/Private/Landscape.cpp, строка 743 · function

```
ALandscapeProxy::ValidateGrassTypeOverrides::__anone42aeb980502(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 743–743

```
743 Захват лямбды — []
743 Возвращает InMaterial->GetName()
```

<a id="sym-1451490"></a>

## ULandscapeComponent::CheckGenerateMobilePlatformData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 760 · function

```
void ULandscapeComponent::CheckGenerateMobilePlatformData(bool bIsCooking,const ITargetPlatform * TargetPlatform)
```

AST · строки 760–789

```
762 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeComponent::CheckGenerateMobilePlatformData)
765 Объявляет — FBufferArchive ComponentStateAr;
766 Вызывает SerializeStateHashes(ComponentStateAr)
769 Объявляет — FString MobileVersion = FDevSystemGuids::GetSystemGuid(FDevSystemGuids::Get().LANDSCAPE_MOBILE_COOK_VERSION).ToString();
770 Операция — ComponentStateAr << MobileVersion
772 Объявляет — bool IsTextureArrayEnabled = UE::Landscape::Private::IsMobileWeightmapTextureArrayEnabled();
773 Операция — ComponentStateAr << IsTextureArrayEnabled
775 Объявляет — uint32 Hash[5];
776 Вызывает FSHA1::HashBuffer(ComponentStateAr.GetData(), ComponentStateAr.Num(), (uint8*)Hash)
777 Объявляет — FGuid NewSourceHash = FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3]);
779 Объявляет — bool bHashMismatch = MobileDataSourceHash != NewSourceHash;
780 Объявляет — bool bMissingPixelData = MobileMaterialInterfaces.Num() == 0 || MaterialPerLOD.Num() == 0;
781 Объявляет — bool bRegeneratePixelData = bMissingPixelData || bHashMismatch;
783 Если (bRegeneratePixelData)
785   Вызывает GenerateMobilePlatformPixelData(bIsCooking, TargetPlatform)
788 Записывает в MobileDataSourceHash значение NewSourceHash
```

<a id="sym-1451491"></a>

## ULandscapeComponent::SetForcedLOD

Source/Runtime/Landscape/Private/Landscape.cpp, строка 793 · function

```
void ULandscapeComponent::SetForcedLOD(int32 InForcedLOD)
```

Передаёт управление SetLOD с аргументами /*bForced = */true, InForcedLOD. Сам вызов записан как отдельная инструкция.

AST · строки 793–796

```
795 Вызывает SetLOD(/*bForced = */true, InForcedLOD)
```

<a id="sym-1451492"></a>

## ULandscapeComponent::SetLODBias

Source/Runtime/Landscape/Private/Landscape.cpp, строка 798 · function

```
void ULandscapeComponent::SetLODBias(int32 InLODBias)
```

Передаёт управление SetLOD с аргументами /*bForced = */false, InLODBias. Сам вызов записан как отдельная инструкция.

AST · строки 798–801

```
800 Вызывает SetLOD(/*bForced = */false, InLODBias)
```

<a id="sym-1451493"></a>

## ULandscapeComponent::SetLOD

Source/Runtime/Landscape/Private/Landscape.cpp, строка 803 · function

```
void ULandscapeComponent::SetLOD(bool bForcedLODChanged,int32 InLODValue)
```

AST · строки 803–856

```
805 Если (bForcedLODChanged)
807   Записывает в ForcedLOD значение InLODValue
808   Если (ForcedLOD >= 0)
810     Записывает в ForcedLOD значение FMath::Clamp<int32>(ForcedLOD, 0, FMath::CeilLogTwo(SubsectionSizeQuads + 1) - 1)
812   Иначе
814     Записывает в ForcedLOD значение -1
817 Иначе
819   Объявляет — int32 MaxLOD = FMath::CeilLogTwo(SubsectionSizeQuads + 1) - 1;
820   Записывает в LODBias значение FMath::Clamp<int32>(InLODValue, -MaxLOD, MaxLOD)
823 Вызывает InvalidateLightingCache()
824 Вызывает MarkRenderStateDirty()
826 Ветка препроцессора — #if WITH_EDITOR
828   Объявляет — ULandscapeInfo* Info = GetLandscapeInfo();
829   Если (Info)
831     Объявляет — FIntPoint ComponentBase = GetSectionBase() / ComponentSizeQuads;
832     Объявляет — FIntPoint LandscapeKey[8] = { ComponentBase + FIntPoint(-1, -1), ComponentBase + FIntPoint(+0, -1), ComponentBase + FIntPoint(+1, -1), ComponentBase + FIntPoint(-1, +0), ComponentBase + FIntPoint(+1, +0), ComponentBase + FIntPoint(-1, +1), ComponentBase + FIntPoint(+0, +1), ComponentBase + FIntPoint(+1, +1) };
844     Цикл — for (int32 Idx = 0; Idx < 8; ++Idx)
846       Объявляет — ULandscapeComponent* Comp = Info->XYtoComponentMap.FindRef(LandscapeKey[Idx]);
847       Если (Comp)
849         Вызывает Comp->Modify()
850         Вызывает Comp->InvalidateLightingCache()
851         Вызывает Comp->MarkRenderStateDirty()
```

<a id="sym-1451494"></a>

## ULandscapeComponent::SetNaniteActive

Source/Runtime/Landscape/Private/Landscape.cpp, строка 858 · function

```
void ULandscapeComponent::SetNaniteActive(bool bValue)
```

AST · строки 858–865

```
860 Если (bNaniteActive != bValue)
862   Записывает в bNaniteActive значение bValue
863   Вызывает MarkRenderStateDirty()
```

<a id="sym-1451495"></a>

## ULandscapeComponent::Serialize

Source/Runtime/Landscape/Private/Landscape.cpp, строка 867 · function

```
void ULandscapeComponent::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 867–1154

```
869 Вызывает LLM_SCOPE(ELLMTag::Landscape)
870 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
871 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
872 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
874 Объявляет — bool bStripGrassData = false;
875 Ветка препроцессора — #if WITH_EDITOR
876   Если (Ar.IsCooking() && !HasAnyFlags(RF_ClassDefaultObject))
878     Объявляет — const ITargetPlatform* TargetPlatform = Ar.CookingTarget();
883     Если (TargetPlatform->SupportsFeature(ETargetPlatformFeatures::MobileRendering))
885       Вызывает CheckGenerateMobilePlatformData(/*bIsCooking = */ true, TargetPlatform)
889     Объявляет — TSharedPtr<IConsoleVariable> TargetPlatformUseRuntimeGeneration = CVarGrassMapUseRuntimeGeneration->GetPlatformValueVariable(*TargetPlatform->IniPlatformName());
891     Вызывает check(TargetPlatformUseRuntimeGeneration.IsValid())
892     Записывает в bStripGrassData значение TargetPlatformUseRuntimeGeneration->GetBool()
894     Если (ALandscapeProxy* Proxy = GetLandscapeProxy())
897       Если (!TargetPlatform->AllowsEditorObjects())
899         Если (CVarAllowGrassStripping->GetBool() && ((Proxy->bStripGrassWhenCookedClient && Proxy->bStripGrassWhenCookedServer) || (Proxy->bStripGrassWhenCookedClient && TargetPlatform->IsClientOnly()) || (Proxy->bStripGrassWhenCookedServer && TargetPlatform->IsServerOnly())))
904           Записывает в bStripGrassData значение true
910   Ветка препроцессора — #if WITH_EDITOR
912     Если (Ar.IsSaving() && Ar.IsCooking() && !Ar.IsSerializingDefaults())
914       Вызывает check(CachedLocalBox.GetVolume() > 0)
919   Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
921     Если (Ar.IsLoading())
923       Вызывает Super::Serialize(Ar)
926     Объявляет — TArray<UObject**> TexturesAndMaterials;
927     Вызывает TexturesAndMaterials.Add((UObject**)&HeightmapTexture)
928     Перебор — for (TObjectPtr<UTexture2D>& WeightmapTexture : WeightmapTextures)
930       Вызывает TexturesAndMaterials.Add((UObject**)&static_cast<UTexture2D*&>(WeightmapTexture))
932     Перебор — for (TObjectPtr<UTexture2D>& MobileWeightmapTexture : MobileWeightmapTextures)
934       Вызывает TexturesAndMaterials.Add((UObject**)&static_cast<UTexture2D*&>(MobileWeightmapTexture))
937     Вызывает TexturesAndMaterials.Add((UObject**)&static_cast<UTexture2DArray*&>(MobileWeightmapTextureArray))
939     Перебор — for (auto& ItPair : LayersData)
941       Объявляет — FLandscapeLayerComponentData& LayerComponentData = ItPair.Value;
942       Вызывает TexturesAndMaterials.Add((UObject**)&LayerComponentData.HeightmapData.Texture)
943       Перебор — for (TObjectPtr<UTexture2D>& WeightmapTexture : LayerComponentData.WeightmapData.Textures)
945         Вызывает TexturesAndMaterials.Add((UObject**)&static_cast<UTexture2D*&>(WeightmapTexture))
948     Перебор — for (TObjectPtr<UMaterialInstanceConstant>& MaterialInstance : MaterialInstances)
950       Вызывает TexturesAndMaterials.Add((UObject**)&static_cast<UMaterialInstanceConstant*&>(MaterialInstance))
952     Перебор — for (TObjectPtr<UMaterialInterface>& MobileMaterialInterface : MobileMaterialInterfaces)
954       Вызывает TexturesAndMaterials.Add((UObject**)(&static_cast<UMaterialInterface*&>(MobileMaterialInterface)))
956     Перебор — for (TObjectPtr<UMaterialInstanceConstant>& MobileCombinationMaterialInstance : MobileCombinationMaterialInstances)
958       Вызывает TexturesAndMaterials.Add((UObject**)&static_cast<UMaterialInstanceConstant*&>(MobileCombinationMaterialInstance))
961     Если (Ar.IsSaving())
963       Объявляет — TArray<UObject*> BackupTexturesAndMaterials;
964       Вызывает BackupTexturesAndMaterials.AddZeroed(TexturesAndMaterials.Num())
965       Цикл — for (int i = 0; i < TexturesAndMaterials.Num(); ++i)
967         Вызывает Exchange(*TexturesAndMaterials[i], BackupTexturesAndMaterials[i])
970       Вызывает Super::Serialize(Ar)
972       Цикл — for (int i = 0; i < TexturesAndMaterials.Num(); ++i)
974         Вызывает Exchange(*TexturesAndMaterials[i], BackupTexturesAndMaterials[i])
978     Перебор — for (UObject** Object : TexturesAndMaterials)
980       Вызывает Ar.Serialize(Object, sizeof(UObject*))
983   Иначе
983     Если (Ar.IsCooking() && !HasAnyFlags(RF_ClassDefaultObject))
985       Если (!Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::DeferredRendering))
988         Объявляет — TArray<TObjectPtr<UMaterialInstanceConstant>> BackupMaterialInstances;
989         Объявляет — TArray<TObjectPtr<UTexture2D>> BackupWeightmapTextures;
991         Вызывает Exchange(BackupMaterialInstances, MaterialInstances)
992         Вызывает Exchange(BackupWeightmapTextures, WeightmapTextures)
994         Вызывает Super::Serialize(Ar)
996         Вызывает Exchange(BackupMaterialInstances, MaterialInstances)
997         Вызывает Exchange(BackupWeightmapTextures, WeightmapTextures)
999       Иначе
999         Если (!Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::MobileRendering))
1002           Объявляет — TArray<TObjectPtr<UMaterialInterface>> BackupMobileMaterialInterfaces;
1003           Объявляет — TArray<TObjectPtr<UTexture2D>> BackupMobileWeightmapTextures;
1005           Вызывает Exchange(MobileMaterialInterfaces, BackupMobileMaterialInterfaces)
1006           Вызывает Exchange(MobileWeightmapTextures, BackupMobileWeightmapTextures)
1007           Записывает в MobileWeightmapTextureArray значение TObjectPtr<UTexture2DArray>(nullptr)
1008           Вызывает Super::Serialize(Ar)
1010           Вызывает Exchange(MobileMaterialInterfaces, BackupMobileMaterialInterfaces)
1011           Вызывает Exchange(MobileWeightmapTextures, BackupMobileWeightmapTextures)
1013         Иначе
1016           Вызывает Super::Serialize(Ar)
1019   Фрагмент с неоднозначным синтаксисом — else
1022 Вызывает Super::Serialize(Ar)
1026 Если (Ar.IsLoadingFromCookedPackage() && (CachedLocalBox.GetVolume() <= 0))
1029   Объявляет — FVector MinBox(0, 0, LandscapeDataAccess::GetLocalHeight(0));
1030   Объявляет — FVector MaxBox(ComponentSizeQuads + 1, ComponentSizeQuads + 1, LandscapeDataAccess::GetLocalHeight(UINT16_MAX));
1031   Записывает в CachedLocalBox значение FBox(MinBox, MaxBox)
1032   Вызывает UE_LOGF(LogLandscape, Error, "The component %ls has an invalid CachedLocalBox. It has been set to a conservative bounds, that may result in reduced visibility culling performance", *GetName())
1035 Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MapBuildDataSeparatePackage)
1037   Объявляет — FMeshMapBuildData* LegacyMapBuildData = new FMeshMapBuildData();
1038   Операция — Ar << LegacyMapBuildData->LightMap
1039   Операция — Ar << LegacyMapBuildData->ShadowMap
1041   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1042     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LegacyMapBuildData->IrrelevantLights = IrrelevantLights_DEPRECATED;
1044     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1047   Объявляет — FMeshMapBuildLegacyData LegacyComponentData;
1048   Вызывает LegacyComponentData.Data.Emplace(MapBuildDataId, LegacyMapBuildData)
1049   Вызывает GComponentsWithLegacyLightmaps.AddAnnotation(this, MoveTemp(LegacyComponentData))
1052 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1053   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::NewLandscapeMaterialPerLOD)
1056   Если (MobileMaterialInterface_DEPRECATED != nullptr)
1058     Вызывает MobileMaterialInterfaces.AddUnique(MobileMaterialInterface_DEPRECATED)
1061   Если (MobileCombinationMaterialInstance_DEPRECATED != nullptr)
1063     Вызывает MobileCombinationMaterialInstances.AddUnique(MobileCombinationMaterialInstance_DEPRECATED)
1067   Если (Ar.IsLoading())
1069     Если (!GrassTypes_DEPRECATED.IsEmpty())
1071       Вызывает check(NamedGrassTypes.IsEmpty())
1072       Перебор — for (TObjectPtr<ULandscapeGrassType> GrassType : GrassTypes_DEPRECATED)
1074         Если (GrassType != nullptr)
1078           Вызывает check(!NamedGrassTypes.Contains(GrassType->GetGrassNameFallback()))
1079           Вызывает NamedGrassTypes.Emplace(GrassType->GetGrassNameFallback(), GrassType)
1082       Вызывает GrassTypes_DEPRECATED.Empty()
1085   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1088 Если (Ar.UEVer() >= VER_UE4_SERIALIZE_LANDSCAPE_GRASS_DATA)
1091   Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
1093     Если (Ar.IsSaving())
1095       Объявляет — PTRINT GrassDataPointer = (PTRINT)&GrassData;
1096       Операция — Ar << GrassDataPointer
1098     Иначе
1100       Объявляет — PTRINT GrassDataPointer;
1101       Операция — Ar << GrassDataPointer
1103       Записывает в GrassData значение *(TSharedRef<FLandscapeComponentGrassData, ESPMode::ThreadSafe>*)GrassDataPointer
1106   Иначе
1108     Если (bStripGrassData)
1110       Объявляет — FLandscapeComponentGrassData EmptyGrassData;
1111       Записывает в EmptyGrassData.NumElements значение 0
1112       Операция — Ar << EmptyGrassData
1114     Иначе
1118       Операция — Ar << GrassData.Get()
1123   Вызывает checkf(IsTemplate() || !Ar.IsLoading() || !Ar.IsSaving() || GrassData->HasValidData(), TEXT("If this asserts, then serialization occurred on grass data that wasn't properly loaded/computed. It's a problem"))
1126 Ветка препроцессора — #if WITH_EDITOR
1127   Если (Ar.IsTransacting())
1129     Операция — Ar << EditToolRenderData.SelectedType
1133 Объявляет — bool bCooked = false;
1135 Если (Ar.UEVer() >= VER_UE4_LANDSCAPE_PLATFORMDATA_COOKING && !HasAnyFlags(RF_ClassDefaultObject))
1137   Записывает в bCooked значение Ar.IsCooking() || (FPlatformProperties::RequiresCookedData() && Ar.IsSaving())
1139   Операция — Ar << bCooked
1142 Если (FPlatformProperties::RequiresCookedData() && !bCooked && Ar.IsLoading())
1144   Вызывает UE_LOGF(LogLandscape, Fatal, "This platform requires cooked packages, and this landscape does not contain cooked data %ls.", *GetName())
1147 Ветка препроцессора — #if WITH_EDITOR
1148   Если (Ar.IsSaving() && Ar.IsPersistent())
1151     Записывает в LastSavedPhysicalMaterialHash значение PhysicalMaterialHash
```

<a id="sym-1451496"></a>

## ULandscapeComponent::GetResourceSizeEx

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1156 · function

```
void ULandscapeComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 1156–1161

```
1158 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
1160 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(GrassData->GetAllocatedSize())
```

<a id="sym-1451497"></a>

## ULandscapeComponent::GetLandscapeMaterial

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1163 · function

```
UMaterialInterface * ULandscapeComponent::GetLandscapeMaterial(int8 InLODIndex) const
```

AST · строки 1163–1190

```
1165 Если (InLODIndex != INDEX_NONE)
1167   Объявляет — UWorld* World = GetWorld();
1168   Если (World != nullptr)
1170     Если (const FLandscapePerLODMaterialOverride* LocalMaterialOverride = PerLODOverrideMaterials.FindByPredicate( [InLODIndex](const FLandscapePerLODMaterialOverride& InOverride) { return (InOverride.LODIndex == InLODIndex) && (InOverride.Material != nullptr); }))
1173       Возвращает LocalMaterialOverride->Material
1178 Если (OverrideMaterial != nullptr)
1180   Возвращает OverrideMaterial
1183 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
1184 Если (Proxy)
1186   Возвращает Proxy->GetLandscapeMaterial(InLODIndex)
1189 Возвращает UMaterial::GetDefaultMaterial(MD_Surface)
```

<a id="sym-1451498"></a>

## ULandscapeComponent::GetLandscapeMaterial::__anone42aeb980602

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1171 · function

```
ULandscapeComponent::GetLandscapeMaterial::__anone42aeb980602(const FLandscapePerLODMaterialOverride& InOverride)
```

Лямбда AST · строки 1171–1171

```
1171 Захват лямбды — [InLODIndex]
1171 Возвращает (InOverride.LODIndex == InLODIndex) && (InOverride.Material != nullptr)
```

<a id="sym-1451499"></a>

## ULandscapeComponent::GetLandscapeHoleMaterial

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1192 · function

```
UMaterialInterface * ULandscapeComponent::GetLandscapeHoleMaterial() const
```

AST · строки 1192–1204

```
1194 Если (OverrideHoleMaterial)
1196   Возвращает OverrideHoleMaterial
1198 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
1199 Если (Proxy)
1201   Возвращает Proxy->GetLandscapeHoleMaterial()
1203 Возвращает nullptr
```

<a id="sym-1451500"></a>

## ULandscapeComponent::RetrieveAllLandscapeMaterials

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1206 · function

```
void ULandscapeComponent::RetrieveAllLandscapeMaterials(TSet<UMaterialInterface * > & OutMaterials) const
```

AST · строки 1206–1218

```
1208 Если (UMaterialInterface* Material = GetLandscapeMaterial(); Material && (Material != UMaterial::GetDefaultMaterial(MD_Surface)))
1211   Вызывает OutMaterials.Add(Material)
1213 Если (UMaterialInterface* Material = GetLandscapeHoleMaterial(); Material && (Material != UMaterial::GetDefaultMaterial(MD_Surface)))
1216   Вызывает OutMaterials.Add(Material)
```

<a id="sym-1451501"></a>

## ULandscapeComponent::IsLandscapeHoleMaterialValid

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1221 · function

```
bool ULandscapeComponent::IsLandscapeHoleMaterialValid() const
```

AST · строки 1221–1230

```
1223 Объявляет — UMaterialInterface* HoleMaterial = GetLandscapeHoleMaterial();
1224 Если (!HoleMaterial)
1226   Записывает в HoleMaterial значение GetLandscapeMaterial()
1229 Возвращает HoleMaterial ? HoleMaterial->GetMaterial()->HasAnyExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionLandscapeVisibilityMask>() : false
```

<a id="sym-1451502"></a>

## ULandscapeComponent::ComponentHasVisibilityPainted

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1232 · function

```
bool ULandscapeComponent::ComponentHasVisibilityPainted() const
```

AST · строки 1232–1243

```
1234 Перебор — for (const FWeightmapLayerAllocationInfo& Allocation : WeightmapLayerAllocations)
1236   Если (Allocation.LayerInfo == ALandscapeProxy::VisibilityLayer)
1238     Возвращает true
1242 Возвращает false
```

<a id="sym-1451503"></a>

## ULandscapeComponent::GetVisibilityLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1245 · function

```
ULandscapeLayerInfoObject * ULandscapeComponent::GetVisibilityLayer() const
```

AST · строки 1245–1256

```
1247 Перебор — for (const FWeightmapLayerAllocationInfo& Allocation : WeightmapLayerAllocations)
1249   Если (Allocation.LayerInfo == ALandscapeProxy::VisibilityLayer)
1251     Возвращает Allocation.LayerInfo
1255 Возвращает nullptr
```

<a id="sym-1451504"></a>

## ULandscapeComponent::GetLayerDebugColorKey

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1258 · function

```
void ULandscapeComponent::GetLayerDebugColorKey(int32 & R,int32 & G,int32 & B) const
```

AST · строки 1258–1295

```
1260 Объявляет — ULandscapeInfo* Info = GetLandscapeInfo();
1261 Если (Info != nullptr)
1263   Операция — R = INDEX_NONE, G = INDEX_NONE, B = INDEX_NONE
1265   Цикл — for (auto It = Info->Layers.CreateConstIterator(); It; It++)
1267     Объявляет — const FLandscapeInfoLayerSettings& LayerSettings = *It;
1268     Если (LayerSettings.DebugColorChannel > 0 && LayerSettings.LayerInfoObj)
1271       Объявляет — const TArray<FWeightmapLayerAllocationInfo>& ComponentWeightmapLayerAllocations = GetWeightmapLayerAllocations();
1273       Цикл — for (int32 LayerIdx = 0; LayerIdx < ComponentWeightmapLayerAllocations.Num(); LayerIdx++)
1275         Если (ComponentWeightmapLayerAllocations[LayerIdx].LayerInfo == LayerSettings.LayerInfoObj)
1277           Если (LayerSettings.DebugColorChannel & 1)
1279             Записывает в R значение (ComponentWeightmapLayerAllocations[LayerIdx].WeightmapTextureIndex * 4 + ComponentWeightmapLayerAllocations[LayerIdx].WeightmapTextureChannel)
1281           Если (LayerSettings.DebugColorChannel & 2)
1283             Записывает в G значение (ComponentWeightmapLayerAllocations[LayerIdx].WeightmapTextureIndex * 4 + ComponentWeightmapLayerAllocations[LayerIdx].WeightmapTextureChannel)
1285           Если (LayerSettings.DebugColorChannel & 4)
1287             Записывает в B значение (ComponentWeightmapLayerAllocations[LayerIdx].WeightmapTextureIndex * 4 + ComponentWeightmapLayerAllocations[LayerIdx].WeightmapTextureChannel)
1289           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1451505"></a>

## ULandscapeInfo::ULandscapeInfo

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1298 · function

```
ULandscapeInfo::ULandscapeInfo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1298–1305

```
1299 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bDirtyOnlyInMode(false) #endif , XYComponentBounds(MAX_int32, MAX_int32, MIN_int32, MIN_int32)
1304 Пустое тело функции.
```

<a id="sym-1451506"></a>

## ULandscapeInfo::UpdateDebugColorMaterial

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1308 · function

```
void ULandscapeInfo::UpdateDebugColorMaterial()
```

AST · строки 1308–1324

```
1310 Вызывает FlushRenderingCommands()
1313 Цикл — for (auto It = XYtoComponentMap.CreateIterator(); It; ++It)
1315   Объявляет — ULandscapeComponent* Comp = It.Value();
1316   Если (Comp)
1318     Вызывает Comp->EditToolRenderData.UpdateDebugColorMaterial(Comp)
1319     Вызывает Comp->UpdateEditToolRenderData()
1322 Вызывает FlushRenderingCommands()
```

<a id="sym-1451507"></a>

## ULandscapeComponent::UpdatedSharedPropertiesFromActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1327 · function

```
void ULandscapeComponent::UpdatedSharedPropertiesFromActor()
```

AST · строки 1327–1351

```
1329 Объявляет — ALandscapeProxy* LandscapeProxy = GetLandscapeProxy();
1331 Записывает в CastShadow значение LandscapeProxy->CastShadow
1332 Записывает в bCastDynamicShadow значение LandscapeProxy->bCastDynamicShadow
1333 Записывает в bCastStaticShadow значение LandscapeProxy->bCastStaticShadow
1334 Записывает в bCastContactShadow значение LandscapeProxy->bCastContactShadow
1335 Записывает в bCastFarShadow значение LandscapeProxy->bCastFarShadow
1336 Записывает в bCastHiddenShadow значение LandscapeProxy->bCastHiddenShadow
1337 Записывает в bCastShadowAsTwoSided значение LandscapeProxy->bCastShadowAsTwoSided
1338 Записывает в bAffectDistanceFieldLighting значение LandscapeProxy->bAffectDistanceFieldLighting
1339 Записывает в bAffectDynamicIndirectLighting значение LandscapeProxy->bAffectDynamicIndirectLighting
1340 Записывает в bAffectIndirectLightingWhileHidden значение LandscapeProxy->bAffectIndirectLightingWhileHidden
1341 Записывает в bRenderCustomDepth значение LandscapeProxy->bRenderCustomDepth
1342 Записывает в CustomDepthStencilWriteMask значение LandscapeProxy->CustomDepthStencilWriteMask
1343 Записывает в CustomDepthStencilValue значение LandscapeProxy->CustomDepthStencilValue
1344 Вызывает SetCullDistance(LandscapeProxy->LDMaxDrawDistance)
1345 Записывает в LightingChannels значение LandscapeProxy->LightingChannels
1346 Записывает в ShadowCacheInvalidationBehavior значение LandscapeProxy->ShadowCacheInvalidationBehavior
1347 Записывает в bHoldout значение LandscapeProxy->bHoldout
1349 Вызывает UpdateNavigationRelevance()
1350 Вызывает UpdateRejectNavmeshUnderneath()
```

<a id="sym-1451508"></a>

## ULandscapeComponent::PostLoad

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1353 · function

```
void ULandscapeComponent::PostLoad()
```

AST с фрагментами · строки 1353–1688

```
1355 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeComponent::PostLoad)
1357 Объявляет — using namespace UE::Landscape;
1359 Вызывает Super::PostLoad()
1361 Вызывает PrecachePSOs()
1363 Ветка препроцессора — #if WITH_EDITOR
1364   Объявляет — ALandscapeProxy* LandscapeProxy = GetLandscapeProxy();
1365   Если (ensure(LandscapeProxy))
1368     Вызывает UpdatedSharedPropertiesFromActor()
1371     Объявляет — const FVector LocalRelativeLocation = GetRelativeLocation();
1372     Объявляет — int32 CheckSectionBaseX = FMath::RoundToInt32(LocalRelativeLocation.X) + LandscapeProxy->GetSectionBase().X;
1373     Объявляет — int32 CheckSectionBaseY = FMath::RoundToInt32(LocalRelativeLocation.Y) + LandscapeProxy->GetSectionBase().Y;
1374     Если (CheckSectionBaseX != SectionBaseX || CheckSectionBaseY != SectionBaseY)
1377       Вызывает UE_LOGF(LogLandscape, Warning, "LandscapeComponent SectionBaseX disagrees with its location, attempted automated fix: '%ls', %d,%d vs %d,%d.", *GetFullName(), SectionBaseX, SectionBaseY, CheckSectionBaseX, CheckSectionBaseY)
1379       Записывает в SectionBaseX значение CheckSectionBaseX
1380       Записывает в SectionBaseY значение CheckSectionBaseY
1384   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject) && ensure(LandscapeProxy))
1387     Объявляет — FVector LocalRelativeLocation = GetRelativeLocation();
1388     Объявляет — float CheckRelativeLocationX = float(SectionBaseX - LandscapeProxy->GetSectionBase().X);
1389     Объявляет — float CheckRelativeLocationY = float(SectionBaseY - LandscapeProxy->GetSectionBase().Y);
1390     Если (!FMath::IsNearlyEqual(CheckRelativeLocationX, LocalRelativeLocation.X, UE_DOUBLE_KINDA_SMALL_NUMBER) || !FMath::IsNearlyEqual(CheckRelativeLocationY, LocalRelativeLocation.Y, UE_DOUBLE_KINDA_SMALL_NUMBER))
1393       Вызывает UE_LOGF(LogLandscape, Warning, "LandscapeComponent RelativeLocation disagrees with its section base, attempted automated fix: '%ls', %f,%f vs %f,%f.", *GetFullName(), LocalRelativeLocation.X, LocalRelativeLocation.Y, CheckRelativeLocationX, CheckRelativeLocationY)
1395       Записывает в LocalRelativeLocation.X значение CheckRelativeLocationX
1396       Записывает в LocalRelativeLocation.Y значение CheckRelativeLocationY
1398       Вызывает SetRelativeLocation_Direct(LocalRelativeLocation)
1403     Если (HeightmapTexture)
1405       Вызывает ULandscapeTextureHash::SetInitialStateOnPostLoad(HeightmapTexture, ELandscapeTextureUsage::FinalData, ELandscapeTextureType::Heightmap)
1406       Если (HeightmapTexture->HasAnyFlags(RF_Standalone))
1408         Вызывает HeightmapTexture->ClearFlags(RF_Standalone)
1411     Цикл — for (int32 Idx = 0; Idx < WeightmapTextures.Num(); Idx++)
1413       Вызывает ULandscapeTextureHash::SetInitialStateOnPostLoad(WeightmapTextures[Idx], ELandscapeTextureUsage::FinalData, ELandscapeTextureType::Weightmap)
1414       Если (WeightmapTextures[Idx])
1416         Если (WeightmapTextures[Idx]->HasAnyFlags(RF_Standalone))
1418           Вызывает WeightmapTextures[Idx]->ClearFlags(RF_Standalone)
1423     Записывает в LastSavedPhysicalMaterialHash значение PhysicalMaterialHash
1425     Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1426     Если (!OverrideMaterials_DEPRECATED.IsEmpty())
1428       Вызывает PerLODOverrideMaterials.Reserve(OverrideMaterials_DEPRECATED.Num())
1429       Перебор — for (const FLandscapeComponentMaterialOverride& LocalMaterialOverride : OverrideMaterials_DEPRECATED)
1431         Вызывает PerLODOverrideMaterials.Add({ LocalMaterialOverride.LODIndex.Default, LocalMaterialOverride.Material })
1433       Вызывает OverrideMaterials_DEPRECATED.Reset()
1435     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1438   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1441     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1454     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (CVarStripLayerTextureMipsOnLoad->GetBool())
1458     Объявляет — auto DropMipChain = [](UTexture2D* InTexture) { if (InTexture->Source.GetNumMips() <= 1) { return; } TArray64<uint8> TopMipData; InTexture->Source.GetMipData(TopMipData, 0); InTexture->PreEditChange(nullptr); InTexture->Source.Init(InTexture->Source.GetSizeX(), InTexture->Source.GetSizeY(), 1, 1, InTexture->Source.GetFormat(), TopMipData.GetData()); InTexture->UpdateResource(); InTexture->PostEditChange(); };
1476     Перебор — for (auto& LayerIt : LayersData)
1478       Вызывает DropMipChain(LayerIt.Value.HeightmapData.Texture)
1479       Цикл — for (int32 i = 0; i < LayerIt.Value.WeightmapData.Textures.Num(); ++i)
1481         Вызывает DropMipChain(LayerIt.Value.WeightmapData.Textures[i])
1488   Объявляет — auto ReparentObject = [this](UObject* Object) { if (Object && !Object->HasAllFlags(RF_Public | RF_Standalone) && (Object->GetOuter() != GetOuter()) && (Object->GetOutermost() == GetOutermost())) { Object->Rename(nullptr, GetOuter(), REN_AllowPackageLinkerMismatch); return true; } return false; };
1498   Вызывает ReparentObject(HeightmapTexture)
1500   Перебор — for (UTexture2D* WeightmapTexture : WeightmapTextures)
1502     Вызывает ReparentObject(WeightmapTexture)
1505   Перебор — for (UTexture2D* MobileWeightmapTexture : MobileWeightmapTextures)
1507     Вызывает ReparentObject(MobileWeightmapTexture)
1510   Если (MobileWeightmapTextureArray)
1512     Вызывает ReparentObject(MobileWeightmapTextureArray.Get())
1515   Перебор — for (auto& ItPair : LayersData)
1517     Объявляет — FLandscapeLayerComponentData& LayerComponentData = ItPair.Value;
1518     Вызывает ReparentObject(LayerComponentData.HeightmapData.Texture)
1519     Перебор — for (UTexture2D* WeightmapTexture : LayerComponentData.WeightmapData.Textures)
1521       Вызывает ReparentObject(WeightmapTexture)
1525     Если (const ULandscapeEditLayerBase* LandscapeEditLayer = GetLandscapeActor() ? GetLandscapeActor()->GetEditLayerConst(ItPair.Key) : nullptr)
1527       Если (LayerComponentData.DebugName != LandscapeEditLayer->GetName())
1529         Записывает в LayerComponentData.DebugName значение LandscapeEditLayer->GetName()
1534   Перебор — for (UMaterialInstance* MaterialInstance : MaterialInstances)
1536     Объявляет — ULandscapeMaterialInstanceConstant* CurrentMIC = Cast<ULandscapeMaterialInstanceConstant>(MaterialInstance);
1537     Цикл с условием — while (ReparentObject(CurrentMIC))
1539       Записывает в CurrentMIC значение Cast<ULandscapeMaterialInstanceConstant>(MaterialInstance->Parent)
1543   Перебор — for (UMaterialInterface* MobileMaterialInterface : MobileMaterialInterfaces)
1545     Цикл с условием — while (ReparentObject(MobileMaterialInterface))
1547       Записывает в MobileMaterialInterface значение Cast<UMaterialInstance>(MobileMaterialInterface) ? Cast<UMaterialInstance>(((UMaterialInstance*)MobileMaterialInterface)->Parent) : nullptr
1551   Перебор — for (UMaterialInstance* MobileCombinationMaterialInstance : MobileCombinationMaterialInstances)
1553     Цикл с условием — while (ReparentObject(MobileCombinationMaterialInstance))
1555       Записывает в MobileCombinationMaterialInstance значение Cast<UMaterialInstance>(MobileCombinationMaterialInstance->Parent)
1559   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1561     Объявляет — const int8 MaxLOD = static_cast<int8>(FMath::CeilLogTwo(SubsectionSizeQuads + 1) - 1);
1563     Объявляет — TArray<ULandscapeMaterialInstanceConstant*> ResolvedMaterials;
1565     Если (LODIndexToMaterialIndex.Num() != MaxLOD+1)
1567       Если (GIsEditor)
1569         Вызывает UpdateMaterialInstances()
1571       Иначе
1574         Вызывает LODIndexToMaterialIndex.SetNumZeroed(MaxLOD + 1)
1576         Объявляет — int8 LastLODIndex = 0;
1578         Цикл — for (int32 i = 0; i < LODIndexToMaterialIndex.Num(); ++i)
1580           Если (LODIndexToMaterialIndex[i] > LastLODIndex)
1582             Записывает в LastLODIndex значение LODIndexToMaterialIndex[i]
1585           Если (LODIndexToMaterialIndex[i] == 0 && LastLODIndex != 0)
1587             Записывает в LODIndexToMaterialIndex[i] значение LastLODIndex
1594   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
1599     Если (ULevel* Level = GetLevel())
1601       Объявляет — TArray<UObject*> ObjectsToMoveFromLevelToPackage;
1602       Вызывает GetGeneratedTexturesAndMaterialInstances(ObjectsToMoveFromLevelToPackage)
1604       Объявляет — UPackage* MyPackage = GetOutermost();
1605       Перебор — for (auto* Obj : ObjectsToMoveFromLevelToPackage)
1607         Вызывает Obj->ClearFlags(RF_Public)
1608         Если (Obj->GetOuter() == Level)
1610           Вызывает Obj->Rename(nullptr, MyPackage, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
1616   Если (GIsEditor && GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LandscapeSupportPerComponentGrassTypes)
1618     Вызывает UpdateGrassTypes()
1621   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1622     Если (MobileCombinationMaterialInstances.Num() == 0)
1624       Если (GIsEditor)
1626         Вызывает UpdateMaterialInstances()
1628       Иначе
1630         Вызывает UE_LOGF(LogLandscape, Error, "Landscape component (%d, %d) Does not have a valid mobile combination material. To correct this issue, open the map in the editor and resave the map.", SectionBaseX, SectionBaseY)
1637   Если (MobileWeightmapLayerAllocations.Num() == 0)
1639     Вызывает GenerateMobileWeightmapLayerAllocations()
1642   Если (!HasAnyFlags(RF_ClassDefaultObject))
1644     Объявляет — FSceneInterface* SceneInterface = GetScene();
1645     Объявляет — ERHIFeatureLevel::Type FeatureLevel = ((GEngine->GetDefaultWorldFeatureLevel() == ERHIFeatureLevel::ES3_1) || (SceneInterface && (SceneInterface->GetFeatureLevel() <= ERHIFeatureLevel::ES3_1))) ? ERHIFeatureLevel::ES3_1 : GMaxRHIFeatureLevel;
1649     Если (!FPlatformProperties::RequiresCookedData() && FeatureLevel == ERHIFeatureLevel::ES3_1)
1651       Вызывает CheckGenerateMobilePlatformData(/*bIsCooking = */ false, /*TargetPlatform = */ nullptr)
1655   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1656     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // If the Collision Component is not set yet and we're transferring the property from the lazy object pointer it was previously stored as to the soft object ptr it is now stored as : if (!CollisionComponentRef && CollisionComponent_DEPRECATED.IsValid())
1660     Записывает в CollisionComponentRef значение CollisionComponent_DEPRECATED.Get()
1661     Записывает в CollisionComponent_DEPRECATED значение nullptr
1663     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // If mip-to-mip info is missing, recompute them (they were introduced later) : if (MipToMipMaxDeltas.IsEmpty())
1668     Вызывает UpdateCachedBounds()
1672   Если (GIsEditor && GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::OverridableLandscapeGrassTypes)
1675     Если (UMaterialInterface* Material = GetLandscapeMaterial())
1677       Вызывает Material->ConditionalPostLoad()
1679     Вызывает UpdateGrassTypes()
1682     Вызывает GrassData->FixupFallbackGrassNames(GetNamedGrassTypes())
1687 Вызывает GrassData->ConditionalDiscardDataOnLoad(GetNamedGrassTypes())
```

<a id="sym-1451509"></a>

## ULandscapeComponent::PostLoad::__anone42aeb980702

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1459 · function

```
ULandscapeComponent::PostLoad::__anone42aeb980702(UTexture2D* InTexture)
```

Лямбда AST · строки 1459–1473

```
1458 Захват лямбды — []
1460 Если (InTexture->Source.GetNumMips() <= 1)
1462   Завершает вызов без значения
1465 Объявляет — TArray64<uint8> TopMipData;
1466 Вызывает InTexture->Source.GetMipData(TopMipData, 0)
1468 Вызывает InTexture->PreEditChange(nullptr)
1469 Вызывает InTexture->Source.Init(InTexture->Source.GetSizeX(), InTexture->Source.GetSizeY(), 1, 1, InTexture->Source.GetFormat(), TopMipData.GetData())
1470 Вызывает InTexture->UpdateResource()
1472 Вызывает InTexture->PostEditChange()
```

<a id="sym-1451510"></a>

## ULandscapeComponent::PostLoad::__anone42aeb980802

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1489 · function

```
ULandscapeComponent::PostLoad::__anone42aeb980802(UObject* Object)
```

Лямбда AST · строки 1489–1496

```
1488 Захват лямбды — [this]
1490 Если (Object && !Object->HasAllFlags(RF_Public | RF_Standalone) && (Object->GetOuter() != GetOuter()) && (Object->GetOutermost() == GetOutermost()))
1492   Вызывает Object->Rename(nullptr, GetOuter(), REN_AllowPackageLinkerMismatch)
1493   Возвращает true
1495 Возвращает false
```

<a id="sym-1451511"></a>

## ULandscapeComponent::CollectPSOPrecacheData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1690 · function

```
void ULandscapeComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 1690–1731

```
1692 Объявляет — FPSOPrecacheParams PrecachePSOParams = BasePrecachePSOParams;
1693 Записывает в PrecachePSOParams.bIgnoreMaskMaterial значение !UE::Landscape::UseLandscapeVertexMask()
1694 Записывает в PrecachePSOParams.bRequireRTDynamicGeometryUpdate значение true
1696 Объявляет — FPSOPrecacheVertexFactoryDataList VertexFactoryDataList;
1697 Вызывает VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLandscapeVertexFactory::StaticType))
1700 Если (UE::Landscape::NeedsFixedGridVertexFactory(GMaxRHIShaderPlatform))
1702   Вызывает VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLandscapeFixedGridVertexFactory::StaticType))
1705 Если (UE::Landscape::Culling::UseCulling(GMaxRHIShaderPlatform))
1707   Вызывает VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(UE::Landscape::Culling::GetTileVertexFactoryType()))
1710 Объявляет — ILandscapeModule& LandscapeModule = FModuleManager::GetModuleChecked<ILandscapeModule>("Landscape");
1711 Объявляет — const UE::Landscape::FSetupLandscapePSOPrecacheVertexFactoryDataListDelegate& SetupLandscapePSOPrecacheVertexFactoryDataListDelegate = LandscapeModule.GetSetupLandscapePSOPrecacheVertexFactoryDataListDelegate();
1712 Если (SetupLandscapePSOPrecacheVertexFactoryDataListDelegate.IsBound())
1714   Вызывает SetupLandscapePSOPrecacheVertexFactoryDataListDelegate.Execute(this, VertexFactoryDataList)
1717 Объявляет — TArray<UMaterialInterface*> Materials;
1718 Объявляет — bool bGetDebugMaterials = false;
1719 Вызывает GetUsedMaterials(Materials, bGetDebugMaterials)
1720 Перебор — for (UMaterialInterface* MaterialInterface : Materials)
1722   Если (MaterialInterface)
1724     Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams[OutParams.AddDefaulted()];
1725     Записывает в ComponentParams.Priority значение EPSOPrecachePriority::High
1726     Записывает в ComponentParams.MaterialInterface значение MaterialInterface
1727     Записывает в ComponentParams.VertexFactoryDataList значение VertexFactoryDataList
1728     Записывает в ComponentParams.PSOPrecacheParams значение PrecachePSOParams
```

<a id="sym-1451512"></a>

## ULandscapeComponent::DeclareConstructClasses

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1734 · function

```
void ULandscapeComponent::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 1734–1738

```
1736 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
1737 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(ULandscapeMaterialInstanceConstant::StaticClass()))
```

<a id="sym-1451513"></a>

## ALandscapeProxy::ALandscapeProxy

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1745 · function

```
ALandscapeProxy::ALandscapeProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1745–1818

```
1746 Инициализирует — : Super(ObjectInitializer)
1748 Записывает в bReplicates значение false
1749 Вызывает SetNetUpdateFrequency(10.0f)
1750 Вызывает SetHidden(false)
1751 Вызывает SetReplicatingMovement(false)
1752 Вызывает SetCanBeDamaged(false)
1754 Записывает в CastShadow значение true
1755 Записывает в bCastDynamicShadow значение true
1756 Записывает в bCastStaticShadow значение true
1757 Записывает в bCastContactShadow значение true
1758 Записывает в bCastFarShadow значение true
1759 Записывает в bCastHiddenShadow значение false
1760 Записывает в bCastShadowAsTwoSided значение false
1761 Записывает в bAffectDistanceFieldLighting значение true
1762 Записывает в bAffectDynamicIndirectLighting значение true
1763 Записывает в bAffectIndirectLightingWhileHidden значение false
1764 Записывает в bHoldout значение false
1766 Вызывает RootComponent->SetRelativeScale3D(FVector(128.0f, 128.0f, 256.0f))
1767 Записывает в RootComponent->Mobility значение EComponentMobility::Static
1769 Записывает в StaticLightingResolution значение 1.0f
1770 Записывает в StreamingDistanceMultiplier значение 1.0f
1771 Записывает в MaxLODLevel значение -1
1772 Записывает в bUseDynamicMaterialInstance значение false
1773 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1774   Записывает в bLockLocation значение true
1776 Записывает в bCastStaticShadow значение true
1777 Записывает в ShadowCacheInvalidationBehavior значение EShadowCacheInvalidationBehavior::Auto
1778 Записывает в bUsedForNavigation значение true
1779 Записывает в bFillCollisionUnderLandscapeForNavmesh значение false
1780 Вызывает BodyInstance.SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
1781 Записывает в bGenerateOverlapEvents значение false
1782 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1783   Записывает в MaxPaintedLayersPerComponent значение 0
1784   Записывает в HLODTextureSizePolicy значение ELandscapeHLODTextureSizePolicy::SpecificSize
1785   Записывает в HLODTextureSize значение 256
1786   Записывает в HLODMeshSourceLODPolicy значение ELandscapeHLODMeshSourceLODPolicy::LowestDetailLOD
1787   Записывает в HLODMeshSourceLOD значение 0
1790 Ветка препроцессора — #if WITH_EDITOR
1791   Если (VisibilityLayer == nullptr)
1794     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<ULandscapeLayerInfoObject> LandscapeVisibilityLayerInfoFinder; FConstructorStatics() : LandscapeVisibilityLayerInfoFinder(TEXT("LandscapeLayerInfoObject'/Engine/EngineResources/LandscapeVisibilityLayerInfo.LandscapeVisibilityLayerInfo'")) { } }
1802     Объявляет — static FConstructorStatics ConstructorStatics;
1804     Записывает в VisibilityLayer значение ConstructorStatics.LandscapeVisibilityLayerInfoFinder.Get()
1805     Вызывает check(VisibilityLayer)
1806     Вызывает VisibilityLayer->SetLayerName(UMaterialExpressionLandscapeVisibilityMask::ParameterName, /*bInModify =*/ false)
1807     Вызывает VisibilityLayer->SetLayerUsageDebugColor(FLinearColor(0, 0, 0, 0), /*bInModify =*/ false, /*InChangeType = */EPropertyChangeType::ValueSet)
1808     Вызывает VisibilityLayer->AddToRoot()
1812 Объявляет — static uint32 FrameOffsetForTickIntervalInc = 0;
1813 Записывает в FrameOffsetForTickInterval значение FrameOffsetForTickIntervalInc++
1815 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1816   Вызывает LandscapeProxies.Add(this)
```

<a id="sym-1451514"></a>

## ALandscapeProxy::ALandscapeProxy::FConstructorStatics::FConstructorStatics

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1797 · function

```
ALandscapeProxy::ALandscapeProxy::FConstructorStatics::FConstructorStatics()
```

AST · строки 1797–1800

```
1798 Инициализирует — : LandscapeVisibilityLayerInfoFinder(TEXT("LandscapeLayerInfoObject'/Engine/EngineResources/LandscapeVisibilityLayerInfo.LandscapeVisibilityLayerInfo'"))
1799 Пустое тело функции.
```

<a id="sym-1451515"></a>

## ALandscapeProxy::PostInitProperties

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1820 · function

```
void ALandscapeProxy::PostInitProperties()
```

AST · строки 1820–1835

```
1822 Вызывает Super::PostInitProperties()
1824 Ветка препроцессора — #if WITH_EDITOR
1825   Если (UWorld* World = GetWorld())
1827     Если (!IsInAsyncLoadingThread() && !HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
1829       Объявляет — FOnFeatureLevelChanged::FDelegate FeatureLevelChangedDelegate = FOnFeatureLevelChanged::FDelegate::CreateUObject(this, &ALandscapeProxy::OnFeatureLevelChanged);
1831       Записывает в FeatureLevelChangedDelegateHandle значение World->AddOnFeatureLevelChangedHandler(FeatureLevelChangedDelegate)
```

<a id="sym-1451516"></a>

## ALandscape::FLandscapeEdModeInfo::FLandscapeEdModeInfo

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1838 · function

```
ALandscape::FLandscapeEdModeInfo::FLandscapeEdModeInfo()
```

Границы Ctags · строки 1838–1842

```
1841 Пустое тело функции.
```

<a id="sym-1451517"></a>

## ALandscape::ALandscape

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1845 · function

```
ALandscape::ALandscape(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1845–1858

```
1846 Инициализирует — : Super(ObjectInitializer)
1848 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1849   Записывает в bLockLocation значение false
1850   Записывает в LayerContentUpdateModes значение 0
1851   Записывает в bSplineLayerUpdateRequested значение false
1852   Записывает в bLandscapeLayersAreInitialized значение false
1853   Записывает в LandscapeEdMode значение nullptr
1854   Записывает в bGrassUpdateEnabled значение true
1855   Записывает в bIsSpatiallyLoaded значение false
1856   Записывает в bDefaultOutlinerExpansionState значение false
```

<a id="sym-1451518"></a>

## ALandscapeStreamingProxy::ALandscapeStreamingProxy

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1860 · function

```
ALandscapeStreamingProxy::ALandscapeStreamingProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1860–1866

```
1861 Инициализирует — : Super(ObjectInitializer)
1863 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1864   Записывает в bLockLocation значение true
```

<a id="sym-1451519"></a>

## ALandscape::GetLandscapeActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1868 · function

```
const ALandscape * ALandscape::GetLandscapeActor() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1868–1871

```
1870 Возвращает this
```

<a id="sym-1451520"></a>

## ALandscape::GetLandscapeActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1873 · function

```
ALandscape * ALandscape::GetLandscapeActor()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1873–1876

```
1875 Возвращает this
```

<a id="sym-1451521"></a>

## ALandscapeStreamingProxy::GetLandscapeActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1878 · function

```
const ALandscape * ALandscapeStreamingProxy::GetLandscapeActor() const
```

Возвращает результат LandscapeActorRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1878–1881

```
1880 Возвращает LandscapeActorRef.Get()
```

<a id="sym-1451522"></a>

## ALandscapeStreamingProxy::GetLandscapeActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1883 · function

```
ALandscape * ALandscapeStreamingProxy::GetLandscapeActor()
```

Возвращает результат LandscapeActorRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1883–1886

```
1885 Возвращает LandscapeActorRef.Get()
```

<a id="sym-1451523"></a>

## ALandscapeStreamingProxy::SetLandscapeActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1888 · function

```
void ALandscapeStreamingProxy::SetLandscapeActor(ALandscape * InLandscape)
```

Выполняет присваивание LandscapeActorRef из InLandscape. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1888–1891

```
1890 Записывает в LandscapeActorRef значение InLandscape
```

<a id="sym-1451524"></a>

## ALandscape::SetLODGroupKey

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1893 · function

```
void ALandscape::SetLODGroupKey(uint32 InLODGroupKey)
```

AST · строки 1893–1907

```
1895 Вызывает SetLODGroupKeyInternal(InLODGroupKey)
1899 Если (ULandscapeInfo* Info = GetLandscapeInfo())
1901   Вызывает Info->ForEachLandscapeProxy([InLODGroupKey](ALandscapeProxy* Proxy) { Proxy->SetLODGroupKeyInternal(InLODGroupKey); return true; })
```

<a id="sym-1451525"></a>

## ALandscape::SetLODGroupKey::__anone42aeb980902

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1902 · function

```
ALandscape::SetLODGroupKey::__anone42aeb980902(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 1902–1905

```
1901 Захват лямбды — [InLODGroupKey]
1903 Вызывает Proxy->SetLODGroupKeyInternal(InLODGroupKey)
1904 Возвращает true
```

<a id="sym-1451526"></a>

## ALandscapeProxy::SetLODGroupKeyInternal

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1909 · function

```
void ALandscapeProxy::SetLODGroupKeyInternal(uint32 InLODGroupKey)
```

AST · строки 1909–1916

```
1911 Если (LODGroupKey != InLODGroupKey)
1913   Записывает в LODGroupKey значение InLODGroupKey
1914   Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-1451527"></a>

## ALandscape::GetLODGroupKey

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1918 · function

```
uint32 ALandscape::GetLODGroupKey()
```

AST · строки 1918–1921

```
1920 Возвращает LODGroupKey
```

<a id="sym-1451528"></a>

## ALandscape::SetGrassEnabled

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1923 · function

```
void ALandscape::SetGrassEnabled(bool bEnabled,bool bFlushGrassMaps)
```

AST · строки 1923–1934

```
1925 Если (bEnabled != bGrassEnabled)
1927   Записывает в bGrassEnabled значение bEnabled
1929   Если (!bGrassEnabled)
1931     Вызывает FlushGrassComponents(/* OnlyForComponents = */nullptr, /* bFlushGrassMaps = */bFlushGrassMaps)
```

<a id="sym-1451529"></a>

## ALandscape::MarkAllLandscapeRenderStateDirty

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1936 · function

```
void ALandscape::MarkAllLandscapeRenderStateDirty()
```

AST · строки 1936–1946

```
1938 Если (ULandscapeInfo* Info = GetLandscapeInfo())
1940   Вызывает Info->ForEachLandscapeProxy([](ALandscapeProxy* Proxy) { Proxy->MarkComponentsRenderStateDirty(); return true; })
```

<a id="sym-1451530"></a>

## ALandscape::MarkAllLandscapeRenderStateDirty::__anone42aeb980a02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1941 · function

```
ALandscape::MarkAllLandscapeRenderStateDirty::__anone42aeb980a02(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 1941–1944

```
1940 Захват лямбды — []
1942 Вызывает Proxy->MarkComponentsRenderStateDirty()
1943 Возвращает true
```

<a id="sym-1451531"></a>

## ALandscapeProxy::CreateLandscapeInfo

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1948 · function

```
ULandscapeInfo * ALandscapeProxy::CreateLandscapeInfo(bool bMapCheck,bool bUpdateAllAddCollisions)
```

AST · строки 1948–1953

```
1950 Объявляет — ULandscapeInfo* LandscapeInfo = ULandscapeInfo::FindOrCreate(GetWorld(), LandscapeGuid);
1951 Вызывает LandscapeInfo->RegisterActor(this, bMapCheck, bUpdateAllAddCollisions)
1952 Возвращает LandscapeInfo
```

<a id="sym-1451532"></a>

## ALandscapeProxy::GetLandscapeInfo

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1955 · function

```
ULandscapeInfo * ALandscapeProxy::GetLandscapeInfo() const
```

AST · строки 1955–1958

```
1957 Возвращает ULandscapeInfo::Find(GetWorld(), LandscapeGuid)
```

<a id="sym-1451533"></a>

## ALandscapeProxy::LandscapeActorToWorld

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1960 · function

```
FTransform ALandscapeProxy::LandscapeActorToWorld() const
```

AST · строки 1960–1966

```
1962 Объявляет — FTransform TM = ActorToWorld();
1964 Вызывает TM.AddToTranslation(TM.TransformVector(-FVector(SectionBase)))
1965 Возвращает TM
```

<a id="sym-1451534"></a>

## ALandscapeProxy::UpdateSharedProperties

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1968 · function

```
void ALandscapeProxy::UpdateSharedProperties(ULandscapeInfo * InLandscapeInfo)
```

Передаёт управление check с аргументами LandscapeGuid == InLandscapeInfo->LandscapeGuid. Сам вызов записан как отдельная инструкция.

AST · строки 1968–1971

```
1970 Вызывает check(LandscapeGuid == InLandscapeInfo->LandscapeGuid)
```

<a id="sym-1451535"></a>

## GetLODScreenSizeArray

Source/Runtime/Landscape/Private/Landscape.cpp, строка 1973 · function

```
TArray<float> GetLODScreenSizeArray(const ALandscapeProxy * InLandscapeProxy,const int32 InNumLODLevels)
```

AST · строки 1973–2005

```
1975 Объявляет — float LOD0ScreenSize;
1976 Объявляет — float LOD0Distribution;
1977 Если (InLandscapeProxy->bUseScalableLODSettings)
1979   Объявляет — const int32 LandscapeQuality = Scalability::GetQualityLevels().LandscapeQuality;
1981   Записывает в LOD0ScreenSize значение InLandscapeProxy->ScalableLOD0ScreenSize.GetValue(LandscapeQuality)
1982   Записывает в LOD0Distribution значение InLandscapeProxy->ScalableLOD0DistributionSetting.GetValue(LandscapeQuality)
1984 Иначе
1986   Объявляет — static IConsoleVariable* CVarLSLOD0DistributionScale = IConsoleManager::Get().FindConsoleVariable(TEXT("r.LandscapeLOD0DistributionScale"));
1988   Записывает в LOD0ScreenSize значение InLandscapeProxy->LOD0ScreenSize
1989   Записывает в LOD0Distribution значение InLandscapeProxy->LOD0DistributionSetting * CVarLSLOD0DistributionScale->GetFloat()
1992 Объявляет — static TConsoleVariableData<float>* CVarSMLODDistanceScale = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.StaticMeshLODDistanceScale"));
1994 Объявляет — float CurrentScreenSize = LOD0ScreenSize / CVarSMLODDistanceScale->GetValueOnGameThread();
1995 Объявляет — const float ScreenSizeMult = 1.f / FMath::Max(LOD0Distribution , 1.01f);
1997 Объявляет — TArray<float> Result;
1998 Вызывает Result.Empty(InNumLODLevels)
1999 Цикл — for (int32 Idx = 0; Idx < InNumLODLevels; ++Idx)
2001   Вызывает Result.Add(CurrentScreenSize)
2002   Обновляет CurrentScreenSize операцией *= с ScreenSizeMult
2004 Возвращает Result
```

<a id="sym-1451536"></a>

## ALandscapeProxy::GetLODScreenSizeArray

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2007 · function

```
TArray<float> ALandscapeProxy::GetLODScreenSizeArray() const
```

AST · строки 2007–2014

```
2009 Объявляет — const int32 MaxPossibleLOD = FMath::CeilLogTwo(SubsectionSizeQuads + 1) - 1;
2010 Объявляет — const int32 MaxLOD = MaxLODLevel != INDEX_NONE ? FMath::Min<int32>(MaxLODLevel, MaxPossibleLOD) : MaxPossibleLOD;
2012 Объявляет — const int32 NumLODLevels = MaxLOD + 1;
2013 Возвращает ::GetLODScreenSizeArray(this, NumLODLevels)
```

<a id="sym-1451537"></a>

## ULandscapeComponent::GetLandscapeActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2017 · function

```
ALandscape * ULandscapeComponent::GetLandscapeActor() const
```

AST · строки 2017–2026

```
2019 Если (ALandscapeProxy* LandscapeProxy = GetLandscapeProxy())
2023   Возвращает LandscapeProxy->GetLandscapeActor()
2025 Возвращает nullptr
```

<a id="sym-1451538"></a>

## ULandscapeComponent::GetLevel

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2028 · function

```
ULevel * ULandscapeComponent::GetLevel() const
```

AST · строки 2028–2032

```
2030 Объявляет — AActor* MyOwner = GetOwner();
2031 Возвращает MyOwner ? MyOwner->GetLevel() : nullptr
```

<a id="sym-1451539"></a>

## ULandscapeComponent::GetGeneratedTextures

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2035 · function

```
TArray<UTexture * > ULandscapeComponent::GetGeneratedTextures() const
```

AST · строки 2035–2077

```
2037 Объявляет — TArray<UTexture*> OutTextures;
2038 Если (HeightmapTexture)
2040   Вызывает OutTextures.Add(HeightmapTexture)
2043 Перебор — for (const auto& ItPair : LayersData)
2045   Объявляет — const FLandscapeLayerComponentData& LayerComponentData = ItPair.Value;
2047   Вызывает OutTextures.Add(LayerComponentData.HeightmapData.Texture)
2048   Вызывает OutTextures.Append(LayerComponentData.WeightmapData.Textures)
2051 Вызывает OutTextures.Append(WeightmapTextures)
2053 Объявляет — TArray<UMaterialInstance*> OutMaterials;
2054 Перебор — for (UMaterialInstance* MaterialInstance : MaterialInstances)
2056   Цикл — for (ULandscapeMaterialInstanceConstant* CurrentMIC = Cast<ULandscapeMaterialInstanceConstant>(MaterialInstance); CurrentMIC; CurrentMIC = Cast<ULandscapeMaterialInstanceConstant>(CurrentMIC->Parent))
2060     Объявляет — FTextureParameterValue* WeightmapPtr = CurrentMIC->TextureParameterValues.FindByPredicate( [](const FTextureParameterValue& ParamValue) { static const FName WeightmapParamName("Weightmap0"); return ParamValue.ParameterInfo.Name == WeightmapParamName; });
2067     Если (WeightmapPtr != nullptr)
2069       Вызывает OutTextures.AddUnique(WeightmapPtr->ParameterValue)
2074 Вызывает OutTextures.Remove(nullptr)
2076 Возвращает OutTextures
```

<a id="sym-1451540"></a>

## ULandscapeComponent::GetGeneratedTextures::__anone42aeb980b02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2062 · function

```
ULandscapeComponent::GetGeneratedTextures::__anone42aeb980b02(const FTextureParameterValue& ParamValue)
```

Лямбда AST · строки 2062–2065

```
2061 Захват лямбды — []
2063 Объявляет — static const FName WeightmapParamName("Weightmap0");
2064 Возвращает ParamValue.ParameterInfo.Name == WeightmapParamName
```

<a id="sym-1451541"></a>

## ULandscapeComponent::GetGeneratedMaterialInstances

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2079 · function

```
TArray<UMaterialInstance * > ULandscapeComponent::GetGeneratedMaterialInstances() const
```

AST · строки 2079–2099

```
2081 Объявляет — TArray<UMaterialInstance*> OutMaterials;
2082 Перебор — for (UMaterialInstance* MaterialInstance : MaterialInstances)
2084   Цикл — for (ULandscapeMaterialInstanceConstant* CurrentMIC = Cast<ULandscapeMaterialInstanceConstant>(MaterialInstance); CurrentMIC; CurrentMIC = Cast<ULandscapeMaterialInstanceConstant>(CurrentMIC->Parent))
2086     Вызывает OutMaterials.Add(CurrentMIC)
2090 Перебор — for (UMaterialInstanceConstant* MaterialInstance : MobileCombinationMaterialInstances)
2092   Цикл — for (ULandscapeMaterialInstanceConstant* CurrentMIC = Cast<ULandscapeMaterialInstanceConstant>(MaterialInstance); CurrentMIC; CurrentMIC = Cast<ULandscapeMaterialInstanceConstant>(CurrentMIC->Parent))
2094     Вызывает OutMaterials.Add(CurrentMIC)
2098 Возвращает OutMaterials
```

<a id="sym-1451542"></a>

## ULandscapeComponent::GetGeneratedTexturesAndMaterialInstances

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2101 · function

```
void ULandscapeComponent::GetGeneratedTexturesAndMaterialInstances(TArray<UObject * > & OutTexturesAndMaterials) const
```

AST · строки 2101–2108

```
2103 Объявляет — TArray<UTexture*> LocalTextures = GetGeneratedTextures();
2104 Объявляет — TArray<UMaterialInstance*> LocalMaterialInstances = GetGeneratedMaterialInstances();
2105 Вызывает OutTexturesAndMaterials.Reserve(LocalTextures.Num() + LocalMaterialInstances.Num())
2106 Вызывает OutTexturesAndMaterials.Append(LocalTextures)
2107 Вызывает OutTexturesAndMaterials.Append(LocalMaterialInstances)
```

<a id="sym-1451543"></a>

## ULandscapeComponent::GetLandscapeProxy

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2111 · function

```
ALandscapeProxy * ULandscapeComponent::GetLandscapeProxy() const
```

AST · строки 2111–2114

```
2113 Возвращает CastChecked<ALandscapeProxy>(GetOuter())
```

<a id="sym-1451544"></a>

## ULandscapeComponent::GetDebugName

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2116 · function

```
FString ULandscapeComponent::GetDebugName() const
```

AST · строки 2116–2121

```
2118 Объявляет — const FIntPoint ComponentKey = GetComponentKey();
2119 Объявляет — const FIntPoint SectionBase = GetSectionBase();
2120 Возвращает FString::Format(TEXT("Component_{0}_{1}[{2}_{3}]"), { ComponentKey.X, ComponentKey.Y, SectionBase.X, SectionBase.Y })
```

<a id="sym-1451545"></a>

## ULandscapeComponent::GetNumRelevantMips

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2123 · function

```
int32 ULandscapeComponent::GetNumRelevantMips() const
```

AST · строки 2123–2132

```
2125 Объявляет — const int32 TextureSize = (SubsectionSizeQuads + 1) * NumSubsections;
2126 Объявляет — const int32 NumTextureMips = FMath::FloorLog2(TextureSize) + 1;
2129 Объявляет — const int32 NumRelevantMips = (NumSubsections > 1) ? (NumTextureMips - 2) : (NumTextureMips - 1);
2130 Вызывает check(NumRelevantMips > 0)
2131 Возвращает NumRelevantMips
```

<a id="sym-1451546"></a>

## ULandscapeComponent::GetMeshMapBuildData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2134 · function

```
const FMeshMapBuildData * ULandscapeComponent::GetMeshMapBuildData() const
```

AST · строки 2134–2161

```
2136 Объявляет — AActor* Owner = GetOwner();
2138 Если (Owner)
2140   Объявляет — ULevel* OwnerLevel = Owner->GetLevel();
2142   Ветка препроцессора — #if WITH_EDITOR
2143     Если (FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(this))
2145       Возвращает FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(this)
2149   Если (OwnerLevel && OwnerLevel->OwningWorld)
2151     Объявляет — UMapBuildDataRegistry* MapBuildData = UMapBuildDataRegistry::Get(this);
2153     Если (MapBuildData)
2155       Возвращает MapBuildData->GetMeshBuildData(MapBuildDataId)
2160 Возвращает NULL
```

<a id="sym-1451547"></a>

## ULandscapeComponent::OnUpdateTransform

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2163 · function

```
void ULandscapeComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType TeleportType)
```

AST · строки 2163–2170

```
2166 Если (RegisteredLandscapeGroup != nullptr)
2168   Вызывает RegisteredLandscapeGroup->OnTransformUpdated(this)
```

<a id="sym-1451548"></a>

## ULandscapeComponent::IsPrecomputedLightingValid

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2172 · function

```
bool ULandscapeComponent::IsPrecomputedLightingValid() const
```

AST · строки 2172–2175

```
2174 Возвращает GetMeshMapBuildData() != NULL
```

<a id="sym-1451549"></a>

## ULandscapeComponent::PropagateLightingScenarioChange

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2177 · function

```
void ULandscapeComponent::PropagateLightingScenarioChange()
```

AST · строки 2177–2180

```
2179 Объявляет — FComponentRecreateRenderStateContext Context(this);
```

<a id="sym-1451550"></a>

## ULandscapeComponent::IsHLODRelevant

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2182 · function

```
bool ULandscapeComponent::IsHLODRelevant() const
```

AST · строки 2182–2194

```
2184 Если (!CanBeHLODRelevant(this))
2186   Возвращает false
2189 Ветка препроцессора — #if WITH_EDITOR
2190   Возвращает bEnableAutoLODGeneration
2191   Ветка препроцессора — #else
2192     Возвращает false
```

<a id="sym-1451551"></a>

## ULandscapeComponent::GetRuntimeVirtualTextures

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2196 · function

```
TArray<URuntimeVirtualTexture * > const & ULandscapeComponent::GetRuntimeVirtualTextures() const
```

Границы Ctags · строки 2196–2199

```
2198 Возвращает GetLandscapeProxy()->RuntimeVirtualTextures
```

<a id="sym-1451552"></a>

## ULandscapeComponent::GetVirtualTextureRenderPassType

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2201 · function

```
ERuntimeVirtualTextureMainPassType ULandscapeComponent::GetVirtualTextureRenderPassType() const
```

AST · строки 2201–2204

```
2203 Возвращает GetLandscapeProxy()->VirtualTextureRenderPassType
```

<a id="sym-1451553"></a>

## ULandscapeComponent::GetLandscapeInfo

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2206 · function

```
ULandscapeInfo * ULandscapeComponent::GetLandscapeInfo() const
```

AST · строки 2206–2209

```
2208 Возвращает GetLandscapeProxy()->GetLandscapeInfo()
```

<a id="sym-1451554"></a>

## ULandscapeComponent::GetGrassTypesBP

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2211 · function

```
TArray<ULandscapeGrassType * > ULandscapeComponent::GetGrassTypesBP() const
```

AST · строки 2211–2223

```
2213 Объявляет — TArray<ULandscapeGrassType*> GrassTypes;
2214 Вызывает GrassTypes.Reserve(NamedGrassTypes.Num())
2215 Перебор — for (const TPair<FName, TObjectPtr<ULandscapeGrassType>>& ItPair : NamedGrassTypes)
2217   Если (ItPair.Value != nullptr)
2219     Вызывает GrassTypes.Add(ItPair.Value)
2222 Возвращает GrassTypes
```

<a id="sym-1451555"></a>

## ULandscapeComponent::GetGrassTypes

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2225 · function

```
TArray<TObjectPtr<ULandscapeGrassType>> ULandscapeComponent::GetGrassTypes() const
```

AST · строки 2225–2228

```
2227 Возвращает ObjectPtrWrap(GetGrassTypesBP())
```

<a id="sym-1451556"></a>

## ULandscapeComponent::BeginDestroy

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2230 · function

```
void ULandscapeComponent::BeginDestroy()
```

AST · строки 2230–2266

```
2232 Вызывает Super::BeginDestroy()
2234 Ветка препроцессора — #if WITH_EDITOR
2236   Записывает в EditToolRenderData значение FLandscapeEditToolRenderData()
2237   Вызывает UpdateEditToolRenderData()
2239   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
2241     Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
2244     Цикл — for (int32 LayerIdx = 0; LayerIdx < WeightmapLayerAllocations.Num(); LayerIdx++)
2246       Объявляет — int32 WeightmapIndex = WeightmapLayerAllocations[LayerIdx].WeightmapTextureIndex;
2247       Если (WeightmapTextures.IsValidIndex(WeightmapIndex))
2249         Объявляет — UTexture2D* WeightmapTexture = WeightmapTextures[WeightmapIndex];
2250         Объявляет — TObjectPtr<ULandscapeWeightmapUsage>* Usage = Proxy->WeightmapUsageMap.Find(WeightmapTexture);
2251         Если (Usage != nullptr && (*Usage) != nullptr)
2253           Записывает в (*Usage)->ChannelUsage[WeightmapLayerAllocations[LayerIdx].WeightmapTextureChannel] значение nullptr
2255           Если ((*Usage)->IsEmpty())
2257             Вызывает Proxy->WeightmapUsageMap.Remove(WeightmapTexture)
2263     Вызывает WeightmapTexturesUsage.Reset()
```

<a id="sym-1451557"></a>

## ULandscapeComponent::CreateSceneProxy

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2268 · function

```
FPrimitiveSceneProxy * ULandscapeComponent::CreateSceneProxy()
```

AST · строки 2268–2290

```
2270 Если (CheckPSOPrecachingAndBoostPriority(EPSOPrecachePriority::Highest) && UE::Landscape::GetLandscapePSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
2272   Вызывает UE_LOGF(LogLandscape, Verbose, "Skipping CreateSceneProxy for ULandscapeComponent %ls (Its PSOs are still compiling)", *GetFullName())
2273   Возвращает nullptr
2276 Объявляет — FPrimitiveSceneProxy* LocalSceneProxy = nullptr;
2278 Объявляет — ILandscapeModule& LandscapeModule = FModuleManager::GetModuleChecked<ILandscapeModule>("Landscape");
2279 Объявляет — const UE::Landscape::FCreateLandscapeComponentSceneProxyDelegate& CreateProxyDelegate = LandscapeModule.GetCreateLandscapeComponentSceneProxyDelegate();
2280 Если (CreateProxyDelegate.IsBound())
2282   Записывает в LocalSceneProxy значение CreateProxyDelegate.Execute(this)
2285 Если (LocalSceneProxy == nullptr)
2287   Записывает в LocalSceneProxy значение new FLandscapeComponentSceneProxy(this)
2289 Возвращает LocalSceneProxy
```

<a id="sym-1451558"></a>

## ULandscapeComponent::IsShown

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2292 · function

```
bool ULandscapeComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

AST · строки 2292–2295

```
2294 Возвращает ShowFlags.Landscape
```

<a id="sym-1451559"></a>

## ULandscapeComponent::DestroyComponent

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2297 · function

```
void ULandscapeComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 2297–2306

```
2299 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
2300 Если (Proxy)
2302   Вызывает Proxy->LandscapeComponents.Remove(this)
2305 Вызывает Super::DestroyComponent(bPromoteChildren)
```

<a id="sym-1451560"></a>

## ULandscapeComponent::CalcBounds

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2308 · function

```
FBoxSphereBounds ULandscapeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 2308–2320

```
2310 Объявляет — FBox MyBounds = CachedLocalBox.TransformBy(LocalToWorld);
2311 Записывает в MyBounds значение MyBounds.ExpandBy({ 0, 0, NegativeZBoundsExtension }, { 0, 0, PositiveZBoundsExtension })
2313 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
2314 Если (Proxy)
2316   Записывает в MyBounds значение MyBounds.ExpandBy({ 0, 0, Proxy->NegativeZBoundsExtension }, { 0, 0, Proxy->PositiveZBoundsExtension })
2319 Возвращает FBoxSphereBounds(MyBounds)
```

<a id="sym-1451561"></a>

## OnStaticMeshLODDistanceScaleChanged

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2322 · function

```
void OnStaticMeshLODDistanceScaleChanged()
```

AST с фрагментами · строки 2322–2337

```
2324 Объявляет — extern RENDERER_API TAutoConsoleVariable<float> CVarStaticMeshLODDistanceScale;
2326 Объявляет — static float LastValue = 1.0f;
2328 Если (LastValue != CVarStaticMeshLODDistanceScale.GetValueOnAnyThread())
2330   Записывает в LastValue значение CVarStaticMeshLODDistanceScale.GetValueOnAnyThread()
2332   Перебор — for (auto* LandscapeComponent : TObjectRange<ULandscapeComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
2334     Вызывает LandscapeComponent->MarkRenderStateDirty()
```

<a id="sym-1451562"></a>

## OnStaticMeshLODDistanceScaleChangedSink

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2339 · prototype

```
FAutoConsoleVariableSink OnStaticMeshLODDistanceScaleChangedSink(FConsoleCommandDelegate::CreateStatic (& OnStaticMeshLODDistanceScaleChanged))
```

Реализация для этой записи пока не установлена.

<a id="sym-1451563"></a>

## ULandscapeComponent::InstallOrUpdateTextureUserDatas

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2341 · function

```
ULandscapeHeightmapTextureEdgeFixup * ULandscapeComponent::InstallOrUpdateTextureUserDatas(bool bUseEdgeFixup,bool bUseCompression,bool bUpdateSnapshotNow,int32 HeightmapCompressionMipThreshold)
```

AST с фрагментами · строки 2341–2453

```
2343 Если (HeightmapTexture == nullptr)
2345   Вызывает UE_LOGF(LogLandscape, Warning, "Tried to install EdgeFixup on component %ls (proxy %ls), but it had NO heightmap", *GetPathName(), *GetLandscapeProxy()->GetPathName())
2346   Возвращает nullptr
2350 Объявляет — FVector LandscapeGridScale = GetLandscapeProxy()->GetRootComponent()->GetRelativeScale3D();
2353 Объявляет — ULandscapeHeightmapTextureEdgeFixup* EdgeFixup = nullptr;
2354 Если (bUseEdgeFixup && UE::Landscape::ShouldInstallEdgeFixup())
2357   Записывает в EdgeFixup значение ULandscapeHeightmapTextureEdgeFixup::FindOrCreateFor(HeightmapTexture)
2358   Ветка препроцессора — #if WITH_EDITOR
2359     Если (bUpdateSnapshotNow)
2361       Объявляет — const bool bForceUpdate = true;
2362       Вызывает EdgeFixup->UpdateEdgeSnapshotFromHeightmapSource(LandscapeGridScale, bForceUpdate)
2366 Иначе
2369   Вызывает HeightmapTexture->RemoveUserDataOfClass(ULandscapeHeightmapTextureEdgeFixup::StaticClass())
2370   Записывает в EdgeFixup значение nullptr
2374 Объявляет — ULandscapeTextureMipEdgeOverrideFactory* OverrideFactory = (ULandscapeTextureMipEdgeOverrideFactory*) HeightmapTexture->GetAssetUserDataOfClass(ULandscapeTextureMipEdgeOverrideFactory::StaticClass());
2375 Объявляет — ULandscapeTextureStorageProviderFactory* StorageFactory = (ULandscapeTextureStorageProviderFactory*) HeightmapTexture->GetAssetUserDataOfClass(ULandscapeTextureStorageProviderFactory::StaticClass());
2378 Вызывает check(!OverrideFactory || !StorageFactory)
2380 Ветка препроцессора — #if WITH_EDITOR
2381   Если (bUseCompression || StorageFactory)
2383     Вызывает check(bUseCompression == false)
2384   Если (StorageFactory)
2384     Операция — 
2388 Если (OverrideFactory)
2390   Вызывает OverrideFactory->SetupEdgeFixup(nullptr)
2391   Вызывает HeightmapTexture->RemoveUserDataOfClass(ULandscapeTextureMipEdgeOverrideFactory::StaticClass())
2392   Записывает в OverrideFactory значение nullptr
2395 Ветка препроцессора — #if WITH_EDITOR
2397   Если (StorageFactory == nullptr)
2399     Записывает в StorageFactory значение ULandscapeTextureStorageProviderFactory::ApplyTo(HeightmapTexture, LandscapeGridScale, HeightmapCompressionMipThreshold, NumSubsections, SubsectionSizeQuads)
2401   Иначе
2404     Вызывает StorageFactory->UpdateCompressedDataFromSource(HeightmapTexture, LandscapeGridScale, HeightmapCompressionMipThreshold, NumSubsections, SubsectionSizeQuads)
2407 Вызывает StorageFactory->SetupEdgeFixup(EdgeFixup)
2410 Если (EdgeFixup != nullptr)
2413   Если (StorageFactory == nullptr)
2415     Если (OverrideFactory == nullptr)
2417       Записывает в OverrideFactory значение ULandscapeTextureMipEdgeOverrideFactory::AddTo(HeightmapTexture)
2419     Вызывает OverrideFactory->SetupEdgeFixup(EdgeFixup)
2423 Иначе
2426   Если (OverrideFactory)
2428     Вызывает OverrideFactory->SetupEdgeFixup(nullptr)
2429     Вызывает HeightmapTexture->RemoveUserDataOfClass(ULandscapeTextureMipEdgeOverrideFactory::StaticClass())
2430     Записывает в OverrideFactory значение nullptr
2434 Ветка препроцессора — #if WITH_EDITOR
2436   Записывает в HeightmapTexture->bNotOfflineProcessed значение (EdgeFixup != nullptr)
2440 Если (EdgeFixup)
2443   Вызывает check(!!OverrideFactory == !StorageFactory)
2445 Иначе
2449   Вызывает check(!OverrideFactory)
2452 Возвращает EdgeFixup
```

<a id="sym-1451564"></a>

## ALandscapeProxy::InstallOrUpdateTextureUserDatas

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2456 · function

```
void ALandscapeProxy::InstallOrUpdateTextureUserDatas(const ITargetPlatform * TargetPlatform)
```

AST · строки 2456–2488

```
2458 Объявляет — FName IniPlatformName = *TargetPlatform->IniPlatformName();
2460 Объявляет — int32 HeightmapCompressionMode = 0;
2461 Если (IConsoleVariable* PlatformCVar = CVarLandscapeHeightmapCompressionMode->GetPlatformValueVariable(IniPlatformName).Get())
2463   Вызывает PlatformCVar->GetValue(HeightmapCompressionMode)
2465 Иначе
2467   Вызывает CVarLandscapeHeightmapCompressionMode->GetValue(HeightmapCompressionMode)
2470 Объявляет — int32 HeightmapCompressionMipThreshold = 32;
2471 Если (IConsoleVariable* PlatformCVar = CVarLandscapeHeightmapCompressionMipThreshold->GetPlatformValueVariable(IniPlatformName).Get())
2473   Вызывает PlatformCVar->GetValue(HeightmapCompressionMipThreshold)
2475 Иначе
2477   Вызывает CVarLandscapeHeightmapCompressionMipThreshold->GetValue(HeightmapCompressionMipThreshold)
2480 Объявляет — const bool bShouldCompressHeightmap = (HeightmapCompressionMode > 0);
2481 Объявляет — const bool bIsStreamingProxy = this->IsA<ALandscapeStreamingProxy>();
2482 Объявляет — const bool bUseEdgeFixups = bIsStreamingProxy;
2483 Объявляет — const bool bUpdateSnapshotNow = true;
2484 Перебор — for (ULandscapeComponent* LandscapeComponent : LandscapeComponents)
2486   Вызывает LandscapeComponent->InstallOrUpdateTextureUserDatas(bUseEdgeFixups, bShouldCompressHeightmap, bUpdateSnapshotNow, HeightmapCompressionMipThreshold)
```

<a id="sym-1451565"></a>

## ULandscapeComponent::OnRegister

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2491 · function

```
void ULandscapeComponent::OnRegister()
```

AST · строки 2491–2522

```
2493 Вызывает Super::OnRegister()
2495 Если (ALandscapeProxy* Proxy = GetLandscapeProxy())
2498   Если (Proxy->bUseDynamicMaterialInstance)
2500     Вызывает MaterialInstancesDynamic.Reserve(MaterialInstances.Num())
2502     Цикл — for (int32 i = 0; i < MaterialInstances.Num(); ++i)
2504       Вызывает MaterialInstancesDynamic.Add(UMaterialInstanceDynamic::Create(MaterialInstances[i], this))
2509   Объявляет — UWorld* World = Proxy->GetWorld();
2510   Если (World)
2512     Если (ULandscapeInfo* Info = GetLandscapeInfo())
2514       Вызывает Info->RegisterActorComponent(this)
2516     Если (ULandscapeSubsystem *Subsystem = World->GetSubsystem<ULandscapeSubsystem>())
2518       Вызывает Subsystem->RegisterComponent(this)
```

<a id="sym-1451566"></a>

## ULandscapeComponent::OnUnregister

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2524 · function

```
void ULandscapeComponent::OnUnregister()
```

AST · строки 2524–2554

```
2526 Вызывает Super::OnUnregister()
2528 Ветка препроцессора — #if WITH_EDITOR
2529   Вызывает PhysicalMaterialTask.Release()
2532 Если (ALandscapeProxy* Proxy = GetLandscapeProxy())
2535   Если (Proxy->bUseDynamicMaterialInstance)
2537     Вызывает MaterialInstancesDynamic.Empty()
2541   Объявляет — UWorld* World = Proxy->GetWorld();
2542   Если (World)
2544     Если (ULandscapeInfo* Info = GetLandscapeInfo())
2546       Вызывает Info->UnregisterActorComponent(this)
2548     Если (ULandscapeSubsystem* Subsystem = World->GetSubsystem<ULandscapeSubsystem>())
2550       Вызывает Subsystem->UnregisterComponent(this)
```

<a id="sym-1451567"></a>

## ULandscapeComponent::GetHeightmap

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2556 · function

```
UTexture2D * ULandscapeComponent::GetHeightmap(bool InReturnEditingHeightmap) const
```

AST · строки 2556–2569

```
2558 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2559   Если (InReturnEditingHeightmap)
2561     Если (const FLandscapeLayerComponentData* EditingLayer = GetEditingLayer())
2563       Возвращает EditingLayer->HeightmapData.Texture
2568 Возвращает HeightmapTexture
```

<a id="sym-1451568"></a>

## ULandscapeComponent::GetHeightmap

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2571 · function

```
UTexture2D * ULandscapeComponent::GetHeightmap(const FGuid & InLayerGuid) const
```

AST · строки 2571–2584

```
2573 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2574   Если (InLayerGuid.IsValid())
2576     Если (const FLandscapeLayerComponentData* LayerData = GetLayerData(InLayerGuid))
2578       Возвращает LayerData->HeightmapData.Texture
2583 Возвращает HeightmapTexture
```

<a id="sym-1451569"></a>

## ULandscapeComponent::GetWeightmapTextures

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2586 · function

```
const TArray<UTexture2D * > & ULandscapeComponent::GetWeightmapTextures(bool InReturnEditingWeightmap) const
```

Границы Ctags · строки 2586–2599

```
2588 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2589   Если (InReturnEditingWeightmap)
2591     Если (const FLandscapeLayerComponentData* EditingLayer = GetEditingLayer())
2593       Возвращает EditingLayer->WeightmapData.Textures
2598 Возвращает WeightmapTextures
```

<a id="sym-1451570"></a>

## ULandscapeComponent::GetWeightmapTextures

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2601 · function

```
TArray<TObjectPtr<UTexture2D>> & ULandscapeComponent::GetWeightmapTextures(bool InReturnEditingWeightmap)
```

Границы Ctags · строки 2601–2614

```
2603 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2604   Если (InReturnEditingWeightmap)
2606     Если (FLandscapeLayerComponentData* EditingLayer = GetEditingLayer())
2608       Возвращает EditingLayer->WeightmapData.Textures
2613 Возвращает WeightmapTextures
```

<a id="sym-1451571"></a>

## ULandscapeComponent::GetWeightmapTextures

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2616 · function

```
const TArray<UTexture2D * > & ULandscapeComponent::GetWeightmapTextures(const FGuid & InLayerGuid) const
```

Границы Ctags · строки 2616–2629

```
2618 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2619   Если (InLayerGuid.IsValid())
2621     Если (const FLandscapeLayerComponentData* LayerData = GetLayerData(InLayerGuid))
2623       Возвращает LayerData->WeightmapData.Textures
2628 Возвращает WeightmapTextures
```

<a id="sym-1451572"></a>

## ULandscapeComponent::GetWeightmapTextures

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2631 · function

```
TArray<TObjectPtr<UTexture2D>> & ULandscapeComponent::GetWeightmapTextures(const FGuid & InLayerGuid)
```

Границы Ctags · строки 2631–2644

```
2633 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2634   Если (InLayerGuid.IsValid())
2636     Если (FLandscapeLayerComponentData* LayerData = GetLayerData(InLayerGuid))
2638       Возвращает LayerData->WeightmapData.Textures
2643 Возвращает WeightmapTextures
```

<a id="sym-1451573"></a>

## ULandscapeComponent::GetRenderedWeightmapTexturesForFeatureLevel

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2646 · function

```
const TArray<UTexture2D * > & ULandscapeComponent::GetRenderedWeightmapTexturesForFeatureLevel(ERHIFeatureLevel::Type FeatureLevel) const
```

Границы Ctags · строки 2646–2656

```
2648 Если (FeatureLevel == ERHIFeatureLevel::ES3_1)
2650   Возвращает MobileWeightmapTextures
2652 Иначе
2654   Возвращает WeightmapTextures
```

<a id="sym-1451574"></a>

## ULandscapeComponent::GetWeightmapLayerAllocations

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2658 · function

```
const TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetWeightmapLayerAllocations(bool InReturnEditingWeightmap) const
```

Границы Ctags · строки 2658–2671

```
2660 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2661   Если (InReturnEditingWeightmap)
2663     Если (const FLandscapeLayerComponentData* EditingLayer = GetEditingLayer())
2665       Возвращает EditingLayer->WeightmapData.LayerAllocations
2670 Возвращает WeightmapLayerAllocations
```

<a id="sym-1451575"></a>

## ULandscapeComponent::GetWeightmapLayerAllocations

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2673 · function

```
TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetWeightmapLayerAllocations(const FGuid & InLayerGuid)
```

Границы Ctags · строки 2673–2686

```
2675 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2676   Если (InLayerGuid.IsValid())
2678     Если (FLandscapeLayerComponentData* LayerData = GetLayerData(InLayerGuid))
2680       Возвращает LayerData->WeightmapData.LayerAllocations
2685 Возвращает WeightmapLayerAllocations
```

<a id="sym-1451576"></a>

## ULandscapeComponent::GetWeightmapLayerAllocations

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2688 · function

```
const TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetWeightmapLayerAllocations(const FGuid & InLayerGuid) const
```

Границы Ctags · строки 2688–2701

```
2690 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2691   Если (InLayerGuid.IsValid())
2693     Если (const FLandscapeLayerComponentData* LayerData = GetLayerData(InLayerGuid))
2695       Возвращает LayerData->WeightmapData.LayerAllocations
2700 Возвращает WeightmapLayerAllocations
```

<a id="sym-1451577"></a>

## ULandscapeComponent::GetWeightmapLayerAllocations

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2703 · function

```
TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetWeightmapLayerAllocations(bool InReturnEditingWeightmap)
```

Границы Ctags · строки 2703–2716

```
2705 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2706   Если (InReturnEditingWeightmap)
2708     Если (FLandscapeLayerComponentData* EditingLayer = GetEditingLayer())
2710       Возвращает EditingLayer->WeightmapData.LayerAllocations
2715 Возвращает WeightmapLayerAllocations
```

<a id="sym-1451578"></a>

## ULandscapeComponent::GetCurrentRuntimeWeightmapTextures

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2718 · function

```
const TArray<UTexture2D * > & ULandscapeComponent::GetCurrentRuntimeWeightmapTextures() const
```

Границы Ctags · строки 2718–2723

```
2720 Объявляет — UWorld* World = GetWorld();
2721 Объявляет — bool bIsMobile = (World != nullptr) && (World->GetFeatureLevel() == ERHIFeatureLevel::ES3_1);
2722 Возвращает bIsMobile ? MobileWeightmapTextures : WeightmapTextures
```

<a id="sym-1451579"></a>

## ULandscapeComponent::GetCurrentRuntimeWeightmapLayerAllocations

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2725 · function

```
const TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetCurrentRuntimeWeightmapLayerAllocations() const
```

Границы Ctags · строки 2725–2730

```
2727 Объявляет — UWorld* World = GetWorld();
2728 Объявляет — bool bIsMobile = (World != nullptr) && (World->GetFeatureLevel() == ERHIFeatureLevel::ES3_1);
2729 Возвращает bIsMobile ? MobileWeightmapLayerAllocations : WeightmapLayerAllocations
```

<a id="sym-1451580"></a>

## ULandscapeComponent::GetCurrentRuntimeWeightmapLayerAllocations

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2732 · function

```
TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetCurrentRuntimeWeightmapLayerAllocations()
```

Границы Ctags · строки 2732–2737

```
2734 Объявляет — UWorld* World = GetWorld();
2735 Объявляет — bool bIsMobile = (World != nullptr) && (World->GetFeatureLevel() == ERHIFeatureLevel::ES3_1);
2736 Возвращает bIsMobile ? MobileWeightmapLayerAllocations : WeightmapLayerAllocations
```

<a id="sym-1451581"></a>

## ULandscapeComponent::GetEditingLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2741 · function

```
FLandscapeLayerComponentData * ULandscapeComponent::GetEditingLayer()
```

AST · строки 2741–2749

```
2743 Если (ALandscape* LandscapeActor = GetLandscapeActor())
2745   Объявляет — const FGuid& EditingLayerGuid = LandscapeActor->GetEditingLayer();
2746   Возвращает EditingLayerGuid.IsValid() ? LayersData.Find(EditingLayerGuid) : nullptr
2748 Возвращает nullptr
```

<a id="sym-1451582"></a>

## ULandscapeComponent::GetEditingLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2751 · function

```
const FLandscapeLayerComponentData * ULandscapeComponent::GetEditingLayer() const
```

AST · строки 2751–2759

```
2753 Если (ALandscape* LandscapeActor = GetLandscapeActor())
2755   Объявляет — const FGuid& EditingLayerGuid = LandscapeActor->GetEditingLayer();
2756   Возвращает EditingLayerGuid.IsValid() ? LayersData.Find(EditingLayerGuid) : nullptr
2758 Возвращает nullptr
```

<a id="sym-1451583"></a>

## ULandscapeComponent::GetEditingLayerGUID

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2761 · function

```
FGuid ULandscapeComponent::GetEditingLayerGUID() const
```

AST · строки 2761–2765

```
2763 Объявляет — ALandscape* Landscape = GetLandscapeActor();
2764 Возвращает Landscape != nullptr ? Landscape->GetEditingLayer() : FGuid()
```

<a id="sym-1451584"></a>

## ULandscapeComponent::HasLayersData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2767 · function

```
bool ULandscapeComponent::HasLayersData() const
```

AST · строки 2767–2770

```
2769 Возвращает LayersData.Num() > 0
```

<a id="sym-1451585"></a>

## ULandscapeComponent::GetLayerData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2772 · function

```
const FLandscapeLayerComponentData * ULandscapeComponent::GetLayerData(const FGuid & InLayerGuid) const
```

Возвращает результат LayersData.Find с аргументами InLayerGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2772–2775

```
2774 Возвращает LayersData.Find(InLayerGuid)
```

<a id="sym-1451586"></a>

## ULandscapeComponent::GetLayerData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2777 · function

```
FLandscapeLayerComponentData * ULandscapeComponent::GetLayerData(const FGuid & InLayerGuid)
```

Возвращает результат LayersData.Find с аргументами InLayerGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2777–2780

```
2779 Возвращает LayersData.Find(InLayerGuid)
```

<a id="sym-1451587"></a>

## ULandscapeComponent::CopyComponentDataToEditLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2782 · function

```
void ULandscapeComponent::CopyComponentDataToEditLayer(const FGuid & InSourceEditLayerGuid,const FGuid & InDestEditLayerGuid,bool bInUseObsoleteLayerData,TSet<UTexture2D * > & OutProcessedHeightmaps,TSet<UTexture2D * > & OutProcessedWeightmaps)
```

AST · строки 2782–2909

```
2784 Объявляет — const ALandscapeProxy* LandscapeProxy = GetLandscapeProxy();
2785 Объявляет — FLandscapeLayerComponentData* DestLayerComponentData = GetLayerData(InDestEditLayerGuid);
2787 Если (!InDestEditLayerGuid.IsValid() || !LandscapeProxy)
2789   Вызывает UE_LOGF(LogLandscape, Error, "CopyComponentDataToEditLayer: Failed to copy data to component: %ls. Destination edit layer guid is invalid or Proxy is not yet registered with ALandscape", *GetName())
2790   Завершает вызов без значения
2793 Если (DestLayerComponentData == nullptr || !DestLayerComponentData->IsInitialized())
2795   Вызывает UE_LOGF(LogLandscape, Error, "CopyComponentDataToEditLayer: Failed to copy data to component: %ls. Destination edit layer data does not exist or is not initialized on component", *GetName())
2796   Завершает вызов без значения
2800 Объявляет — const FLandscapeLayerComponentData* DataToCopy = nullptr;
2801 Объявляет — FLandscapeLayerComponentData CurrentFinalLayerData;
2803 Если (InSourceEditLayerGuid.IsValid())
2805   Записывает в DataToCopy значение bInUseObsoleteLayerData ? GetObsoleteEditLayerData(InSourceEditLayerGuid) : GetLayerData(InSourceEditLayerGuid)
2807 Иначе
2809   Записывает в CurrentFinalLayerData.HeightmapData.Texture значение GetHeightmap()
2810   Записывает в CurrentFinalLayerData.WeightmapData.LayerAllocations значение GetWeightmapLayerAllocations()
2811   Записывает в CurrentFinalLayerData.WeightmapData.Textures значение GetWeightmapTextures()
2812   Записывает в CurrentFinalLayerData.WeightmapData.TextureUsages значение GetWeightmapTexturesUsage()
2814   Записывает в DataToCopy значение bInUseObsoleteLayerData ? GetObsoleteEditLayerData(FGuid()) : &CurrentFinalLayerData
2817 Если (DataToCopy == nullptr || !DataToCopy->IsInitialized())
2819   Вызывает UE_LOGF(LogLandscape, Error, "CopyComponentDataToEditLayer: Failed to copy data to destination layer for %ls : Component: %ls. Source layer GUID is invalid or data is not initialized properly", *LandscapeProxy->GetName(), *GetName())
2821   Завершает вызов без значения
2824 Вызывает Modify()
2827 Объявляет — UTexture2D* SourceHeightmap = DataToCopy->HeightmapData.Texture;
2828 Если (!OutProcessedHeightmaps.Contains(SourceHeightmap))
2830   Вызывает OutProcessedHeightmaps.Add(SourceHeightmap)
2832   Объявляет — UTexture* DestinationHeightmap = DestLayerComponentData->HeightmapData.Texture;
2833   Вызывает check(DestinationHeightmap != nullptr)
2836   Объявляет — TArray64<uint8> ExistingMip0Data;
2837   Вызывает SourceHeightmap->Source.GetMipData(ExistingMip0Data, 0)
2840   Вызывает DestinationHeightmap->SetFlags(RF_Transactional)
2843   Вызывает DestinationHeightmap->Modify()
2844   Объявляет — FColor* Mip0Data = (FColor*)DestinationHeightmap->Source.LockMip(0);
2845   Вызывает FMemory::Memcpy(Mip0Data, ExistingMip0Data.GetData(), ExistingMip0Data.Num())
2846   Вызывает DestinationHeightmap->Source.UnlockMip(0)
2848   Вызывает DestinationHeightmap->UpdateResource()
2849   Вызывает DestinationHeightmap->ClearFlags(RF_Transactional)
2853 Объявляет — const TArray<UTexture2D*>& SourceWeightmapTextures = DataToCopy->WeightmapData.Textures;
2854 Объявляет — const TArray<FWeightmapLayerAllocationInfo>& SourceLayerAllocations = DataToCopy->WeightmapData.LayerAllocations;
2856 Вызывает DestLayerComponentData->WeightmapData.Textures.Empty(SourceWeightmapTextures.Num())
2857 Вызывает DestLayerComponentData->WeightmapData.LayerAllocations.Empty(SourceLayerAllocations.Num())
2858 Вызывает DestLayerComponentData->WeightmapData.TextureUsages.Empty()
2860 Вызывает DestLayerComponentData->WeightmapData.Textures.AddDefaulted(SourceWeightmapTextures.Num())
2862 Цикл — for (int32 TextureIndex = 0; TextureIndex < SourceWeightmapTextures.Num(); ++TextureIndex)
2864   Объявляет — UTexture2D* ComponentWeightmap = SourceWeightmapTextures[TextureIndex];
2865   Если (OutProcessedWeightmaps.Contains(ComponentWeightmap))
2867     Записывает в DestLayerComponentData->WeightmapData.Textures[TextureIndex] значение ComponentWeightmap
2869   Иначе
2872     Вызывает check(LandscapeProxy)
2873     Объявляет — UTexture2D* DestLayerWeightmapTexture = LandscapeProxy->CreateLandscapeTexture(ComponentWeightmap->Source.GetSizeX(), ComponentWeightmap->Source.GetSizeY(), TEXTUREGROUP_Terrain_Weightmap, ComponentWeightmap->Source.GetFormat(), /*OptionalOverrideOuter = */ nullptr, /*bCompress = */false, /*bMipChain = */false);
2877     Объявляет — TArray64<uint8> ExistingMip0Data;
2878     Вызывает ComponentWeightmap->Source.GetMipData(ExistingMip0Data, 0)
2881     Вызывает DestLayerWeightmapTexture->SetFlags(RF_Transactional)
2884     Вызывает DestLayerWeightmapTexture->Modify()
2885     Объявляет — FColor* Mip0Data = (FColor*)DestLayerWeightmapTexture->Source.LockMip(0);
2886     Вызывает FMemory::Memcpy(Mip0Data, ExistingMip0Data.GetData(), ExistingMip0Data.Num())
2887     Вызывает DestLayerWeightmapTexture->Source.UnlockMip(0)
2889     Записывает в DestLayerComponentData->WeightmapData.Textures[TextureIndex] значение DestLayerWeightmapTexture
2892     Перебор — for (const FWeightmapLayerAllocationInfo& Allocation : SourceLayerAllocations)
2894       Если (Allocation.WeightmapTextureIndex == TextureIndex)
2896         Вызывает DestLayerComponentData->WeightmapData.LayerAllocations.Add(Allocation)
2900     Вызывает DestLayerWeightmapTexture->UpdateResource()
2901     Вызывает DestLayerWeightmapTexture->ClearFlags(RF_Transactional)
2903     Вызывает OutProcessedWeightmaps.Add(DestLayerWeightmapTexture)
2908 Вызывает InitializeLayersWeightmapUsage(InDestEditLayerGuid)
```

<a id="sym-1451588"></a>

## ULandscapeComponent::GetObsoleteEditLayersData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2911 · function

```
const TMap<FGuid,FLandscapeLayerComponentData> & ULandscapeComponent::GetObsoleteEditLayersData() const
```

Границы Ctags · строки 2911–2914

```
2913 Возвращает ObsoleteEditLayerData
```

<a id="sym-1451589"></a>

## ULandscapeComponent::GetObsoleteEditLayerData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2916 · function

```
const FLandscapeLayerComponentData * ULandscapeComponent::GetObsoleteEditLayerData(const FGuid & InLayerGuid) const
```

Возвращает результат ObsoleteEditLayerData.Find с аргументами InLayerGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2916–2919

```
2918 Возвращает ObsoleteEditLayerData.Find(InLayerGuid)
```

<a id="sym-1451590"></a>

## ULandscapeComponent::RemoveObsoleteEditLayerData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2921 · function

```
void ULandscapeComponent::RemoveObsoleteEditLayerData(const FGuid & InLayerGuid)
```

AST · строки 2921–2925

```
2923 Вызывает Modify()
2924 Вызывает ObsoleteEditLayerData.Remove(InLayerGuid)
```

<a id="sym-1451591"></a>

## ULandscapeComponent::InitializeObsoleteEditLayerData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2927 · function

```
void ULandscapeComponent::InitializeObsoleteEditLayerData(const TSet<FGuid> & InParentEditLayerGuids)
```

AST · строки 2927–2965

```
2930 Вызывает check(!GetLandscapeProxy() || GetLandscapeProxy()->RegistrationCount == 0)
2933 Вызывает ForEachLayer([&InParentEditLayerGuids, this](const FGuid& LayerGuid, FLandscapeLayerComponentData& LayerData) { if (LayerGuid.IsValid() && !InParentEditLayerGuids.Contains(LayerGuid)) { ObsoleteEditLayerData.Add(LayerGuid, *GetLayerData(LayerGuid)); } })
2941 Если (!ObsoleteEditLayerData.IsEmpty())
2943   Вызывает Modify()
2947   Перебор — for (TPair<FGuid, FLandscapeLayerComponentData>& ObsoleteLayer : ObsoleteEditLayerData)
2949     Вызывает RemoveLayerData(ObsoleteLayer.Key)
2953   Объявляет — FLandscapeLayerComponentData CurrentFinalLayerData;
2954   Записывает в CurrentFinalLayerData.HeightmapData.Texture значение HeightmapTexture
2955   Записывает в CurrentFinalLayerData.WeightmapData.LayerAllocations значение WeightmapLayerAllocations
2956   Записывает в CurrentFinalLayerData.WeightmapData.Textures значение WeightmapTextures
2957   Записывает в CurrentFinalLayerData.WeightmapData.TextureUsages значение WeightmapTexturesUsage
2959   Объявляет — FLandscapeLayerComponentData FinalLayerDataCopy("Obsolete Final Data OnLoad");
2960   Вызывает UE::Landscape::Private::CreateLandscapeComponentLayerDataDuplicate(CurrentFinalLayerData, FinalLayerDataCopy)
2961   Вызывает ObsoleteEditLayerData.Add(FGuid(), FinalLayerDataCopy)
2963   Вызывает GetLandscapeActor()->RequestLayersContentUpdateForceAll()
```

<a id="sym-1451592"></a>

## ULandscapeComponent::InitializeObsoleteEditLayerData::__anone42aeb980c02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2934 · function

```
ULandscapeComponent::InitializeObsoleteEditLayerData::__anone42aeb980c02(const FGuid& LayerGuid, FLandscapeLayerComponentData& LayerData)
```

Лямбда AST · строки 2934–2939

```
2933 Захват лямбды — [&InParentEditLayerGuids, this]
2935 Если (LayerGuid.IsValid() && !InParentEditLayerGuids.Contains(LayerGuid))
2937   Вызывает ObsoleteEditLayerData.Add(LayerGuid, *GetLayerData(LayerGuid))
```

<a id="sym-1451593"></a>

## ULandscapeComponent::ForEachLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2967 · function

```
void ULandscapeComponent::ForEachLayer(TFunctionRef<void (const FGuid &,struct FLandscapeLayerComponentData &)> Fn)
```

AST · строки 2967–2973

```
2969 Перебор — for (auto& Pair : LayersData)
2971   Вызывает Fn(Pair.Key, Pair.Value)
```

<a id="sym-1451594"></a>

## ULandscapeComponent::AddLayerData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2975 · function

```
void ULandscapeComponent::AddLayerData(const FGuid & InLayerGuid,const FLandscapeLayerComponentData & InData)
```

AST · строки 2975–2980

```
2977 Вызывает Modify()
2978 Объявляет — FLandscapeLayerComponentData& Data = LayersData.FindOrAdd(InLayerGuid);
2979 Записывает в Data значение InData
```

<a id="sym-1451595"></a>

## ULandscapeComponent::AddDefaultLayerData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 2987 · function

```
void ULandscapeComponent::AddDefaultLayerData(const FGuid & InLayerGuid,const TArray<ULandscapeComponent * > & InComponentsUsingHeightmap,TMap<UTexture2D *,UTexture2D * > & InOutCreatedHeightmapTextures)
```

AST · строки 2987–3056

```
2989 Вызывает Modify()
2991 Объявляет — UTexture2D* ComponentHeightmap = GetHeightmap();
2994 Объявляет — FLandscapeLayerComponentData* LayerData = GetLayerData(InLayerGuid);
2996 Если (LayerData == nullptr || !LayerData->IsInitialized())
2998   Объявляет — const ULandscapeEditLayerBase* LandscapeEditLayer = GetLandscapeActor() ? GetLandscapeActor()->GetEditLayerConst(InLayerGuid) : nullptr;
2999   Объявляет — FLandscapeLayerComponentData NewData(LandscapeEditLayer ? LandscapeEditLayer->GetName() : FName());
3002   Объявляет — UTexture2D** LayerHeightmap = InOutCreatedHeightmapTextures.Find(ComponentHeightmap);
3003   Объявляет — const FColor DefaultHeightColor = LandscapeDataAccess::GetDefaultPackedHeightColor();
3005   Если (LayerHeightmap == nullptr)
3008     Объявляет — UTexture2D* NewLayerHeightmap = GetLandscapeProxy()->CreateLandscapeTexture(ComponentHeightmap->Source.GetSizeX(), ComponentHeightmap->Source.GetSizeY(), TEXTUREGROUP_Terrain_Heightmap, ComponentHeightmap->Source.GetFormat(), /* OptionalOverrideOuter = */ nullptr, /* bCompress = */ false, /* bMipChain = */ false);
3009     Записывает в LayerHeightmap значение &InOutCreatedHeightmapTextures.Add(ComponentHeightmap, NewLayerHeightmap)
3012     Объявляет — TArrayView<FColor> Mip0Data((FColor*)NewLayerHeightmap->Source.LockMip(0), NewLayerHeightmap->Source.GetSizeX() * NewLayerHeightmap->Source.GetSizeY());
3014     Перебор — for (ULandscapeComponent* ComponentUsingHeightmap : InComponentsUsingHeightmap)
3016       Объявляет — int32 HeightmapComponentOffsetX = FMath::RoundToInt32(NewLayerHeightmap->Source.GetSizeX() * ComponentUsingHeightmap->HeightmapScaleBias.Z);
3017       Объявляет — int32 HeightmapComponentOffsetY = FMath::RoundToInt32(NewLayerHeightmap->Source.GetSizeY() * ComponentUsingHeightmap->HeightmapScaleBias.W);
3019       Цикл — for (int32 SubsectionY = 0; SubsectionY < NumSubsections; SubsectionY++)
3021         Цикл — for (int32 SubsectionX = 0; SubsectionX < NumSubsections; SubsectionX++)
3023           Цикл — for (int32 SubY = 0; SubY <= SubsectionSizeQuads; SubY++)
3025             Цикл — for (int32 SubX = 0; SubX <= SubsectionSizeQuads; SubX++)
3028               Объявляет — const int32 CompX = SubsectionSizeQuads * SubsectionX + SubX;
3029               Объявляет — const int32 CompY = SubsectionSizeQuads * SubsectionY + SubY;
3032               Объявляет — const int32 TexX = (SubsectionSizeQuads + 1) * SubsectionX + SubX;
3033               Объявляет — const int32 TexY = (SubsectionSizeQuads + 1) * SubsectionY + SubY;
3035               Объявляет — const int32 HeightTexDataIdx = (HeightmapComponentOffsetX + TexX) + (HeightmapComponentOffsetY + TexY) * NewLayerHeightmap->Source.GetSizeX();
3038               Записывает в Mip0Data[HeightTexDataIdx] значение DefaultHeightColor
3045     Вызывает NewLayerHeightmap->Source.UnlockMip(0)
3046     Вызывает ULandscapeTextureHash::UpdateHash(NewLayerHeightmap, ELandscapeTextureUsage::EditLayerData, ELandscapeTextureType::Heightmap)
3047     Вызывает NewLayerHeightmap->UpdateResource()
3050   Записывает в NewData.HeightmapData.Texture значение *LayerHeightmap
3054   Вызывает AddLayerData(InLayerGuid, MoveTemp(NewData))
```

<a id="sym-1451596"></a>

## ULandscapeComponent::RemoveLayerData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3058 · function

```
void ULandscapeComponent::RemoveLayerData(const FGuid & InLayerGuid)
```

AST · строки 3058–3062

```
3060 Вызывает Modify()
3061 Вызывает LayersData.Remove(InLayerGuid)
```

<a id="sym-1451597"></a>

## ULandscapeComponent::SetHeightmap

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3066 · function

```
void ULandscapeComponent::SetHeightmap(UTexture2D * NewHeightmap)
```

AST · строки 3066–3070

```
3068 Вызывает check(NewHeightmap != nullptr)
3069 Записывает в HeightmapTexture значение NewHeightmap
```

<a id="sym-1451598"></a>

## ULandscapeComponent::SetWeightmapTextures

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3072 · function

```
void ULandscapeComponent::SetWeightmapTextures(const TArray<UTexture2D * > & InNewWeightmapTextures,bool InApplyToEditingWeightmap)
```

AST с фрагментами · строки 3072–3087

```
3074 Ветка препроцессора — #if WITH_EDITOR
3075   Объявляет — FLandscapeLayerComponentData* EditingLayer = GetEditingLayer();
3077   Если (InApplyToEditingWeightmap && EditingLayer != nullptr)
3079     Вызывает EditingLayer->WeightmapData.Textures.Reset(InNewWeightmapTextures.Num())
3080     Вызывает EditingLayer->WeightmapData.Textures.Append(InNewWeightmapTextures)
3082   Фрагмент с неоднозначным синтаксисом — else
3085 Записывает в WeightmapTextures значение InNewWeightmapTextures
```

<a id="sym-1451599"></a>

## ULandscapeComponent::SetWeightmapTexturesInternal

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3091 · function

```
void ULandscapeComponent::SetWeightmapTexturesInternal(const TArray<UTexture2D * > & InNewWeightmapTextures,const FGuid & InEditLayerGuid)
```

AST · строки 3091–3108

```
3093 Если (InEditLayerGuid.IsValid())
3095   Ветка препроцессора — #if WITH_EDITOR
3096     Объявляет — FLandscapeLayerComponentData* EditingLayer = GetLayerData(InEditLayerGuid);
3097     Если (ensure(EditingLayer))
3099       Вызывает EditingLayer->WeightmapData.Textures.Reset(InNewWeightmapTextures.Num())
3100       Вызывает EditingLayer->WeightmapData.Textures.Append(InNewWeightmapTextures)
3104 Иначе
3106   Записывает в WeightmapTextures значение InNewWeightmapTextures
```

<a id="sym-1451600"></a>

## ULandscapeComponent::SetWeightmapLayerAllocations

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3112 · function

```
void ULandscapeComponent::SetWeightmapLayerAllocations(const TArray<FWeightmapLayerAllocationInfo> & InNewWeightmapLayerAllocations)
```

Выполняет присваивание WeightmapLayerAllocations из InNewWeightmapLayerAllocations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3112–3115

```
3114 Записывает в WeightmapLayerAllocations значение InNewWeightmapLayerAllocations
```

<a id="sym-1451601"></a>

## ULandscapeComponent::GetWeightmapTexturesUsage

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3117 · function

```
TArray<TObjectPtr<ULandscapeWeightmapUsage>> & ULandscapeComponent::GetWeightmapTexturesUsage(bool InReturnEditingWeightmap)
```

Границы Ctags · строки 3117–3128

```
3119 Если (InReturnEditingWeightmap)
3121   Если (FLandscapeLayerComponentData* EditingLayer = GetEditingLayer())
3123     Возвращает EditingLayer->WeightmapData.TextureUsages
3127 Возвращает WeightmapTexturesUsage
```

<a id="sym-1451602"></a>

## ULandscapeComponent::GetWeightmapTexturesUsage

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3130 · function

```
const TArray<ULandscapeWeightmapUsage * > & ULandscapeComponent::GetWeightmapTexturesUsage(bool InReturnEditingWeightmap) const
```

Границы Ctags · строки 3130–3141

```
3132 Если (InReturnEditingWeightmap)
3134   Если (const FLandscapeLayerComponentData* EditingLayer = GetEditingLayer())
3136     Возвращает EditingLayer->WeightmapData.TextureUsages
3140 Возвращает WeightmapTexturesUsage
```

<a id="sym-1451603"></a>

## ULandscapeComponent::GetWeightmapTexturesUsage

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3143 · function

```
TArray<TObjectPtr<ULandscapeWeightmapUsage>> & ULandscapeComponent::GetWeightmapTexturesUsage(const FGuid & InLayerGuid)
```

Границы Ctags · строки 3143–3154

```
3145 Если (InLayerGuid.IsValid())
3147   Если (FLandscapeLayerComponentData* LayerData = GetLayerData(InLayerGuid))
3149     Возвращает LayerData->WeightmapData.TextureUsages
3153 Возвращает WeightmapTexturesUsage
```

<a id="sym-1451604"></a>

## ULandscapeComponent::GetWeightmapTexturesUsage

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3156 · function

```
const TArray<ULandscapeWeightmapUsage * > & ULandscapeComponent::GetWeightmapTexturesUsage(const FGuid & InLayerGuid) const
```

Границы Ctags · строки 3156–3167

```
3158 Если (InLayerGuid.IsValid())
3160   Если (const FLandscapeLayerComponentData* LayerData = GetLayerData(InLayerGuid))
3162     Возвращает LayerData->WeightmapData.TextureUsages
3166 Возвращает WeightmapTexturesUsage
```

<a id="sym-1451605"></a>

## ULandscapeComponent::SetWeightmapTexturesUsage

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3169 · function

```
void ULandscapeComponent::SetWeightmapTexturesUsage(const TArray<ULandscapeWeightmapUsage * > & InNewWeightmapTexturesUsage,bool InApplyToEditingWeightmap)
```

AST · строки 3169–3182

```
3171 Объявляет — FLandscapeLayerComponentData* EditingLayer = GetEditingLayer();
3173 Если (InApplyToEditingWeightmap && EditingLayer != nullptr)
3175   Вызывает EditingLayer->WeightmapData.TextureUsages.Reset(InNewWeightmapTexturesUsage.Num())
3176   Вызывает EditingLayer->WeightmapData.TextureUsages.Append(InNewWeightmapTexturesUsage)
3178 Иначе
3180   Записывает в WeightmapTexturesUsage значение InNewWeightmapTexturesUsage
```

<a id="sym-1451606"></a>

## ULandscapeComponent::SetWeightmapTexturesUsageInternal

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3184 · function

```
void ULandscapeComponent::SetWeightmapTexturesUsageInternal(const TArray<ULandscapeWeightmapUsage * > & InNewWeightmapTexturesUsage,const FGuid & InEditLayerGuid)
```

AST · строки 3184–3201

```
3186 Если (InEditLayerGuid.IsValid())
3188   Ветка препроцессора — #if WITH_EDITOR
3189     Объявляет — FLandscapeLayerComponentData* EditingLayer = GetLayerData(InEditLayerGuid);
3190     Если (ensure(EditingLayer))
3192       Вызывает EditingLayer->WeightmapData.TextureUsages.Reset(InNewWeightmapTexturesUsage.Num())
3193       Вызывает EditingLayer->WeightmapData.TextureUsages.Append(InNewWeightmapTexturesUsage)
3197 Иначе
3199   Записывает в WeightmapTexturesUsage значение InNewWeightmapTexturesUsage
```

<a id="sym-1451607"></a>

## ULandscapeComponent::DeleteLayerAllocation

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3203 · function

```
void ULandscapeComponent::DeleteLayerAllocation(const FGuid & InEditLayerGuid,int32 InLayerAllocationIdx,bool bInShouldDirtyPackage)
```

AST · строки 3203–3252

```
3205 Объявляет — TArray<FWeightmapLayerAllocationInfo>& ComponentWeightmapLayerAllocations = GetWeightmapLayerAllocations(InEditLayerGuid);
3206 Объявляет — TArray<TObjectPtr<UTexture2D>>& ComponentWeightmapTextures = GetWeightmapTextures(InEditLayerGuid);
3207 Объявляет — TArray<TObjectPtr<ULandscapeWeightmapUsage>>& ComponentWeightmapTexturesUsage = GetWeightmapTexturesUsage(InEditLayerGuid);
3209 Объявляет — const FWeightmapLayerAllocationInfo& LayerAllocation = ComponentWeightmapLayerAllocations[InLayerAllocationIdx];
3210 Объявляет — const int32 DeleteLayerWeightmapTextureIndex = LayerAllocation.WeightmapTextureIndex;
3212 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
3213 Вызывает Modify(bInShouldDirtyPackage)
3214 Вызывает Proxy->Modify(bInShouldDirtyPackage)
3217 Объявляет — ULandscapeWeightmapUsage* Usage = ComponentWeightmapTexturesUsage.IsValidIndex(DeleteLayerWeightmapTextureIndex) ? ComponentWeightmapTexturesUsage[DeleteLayerWeightmapTextureIndex] : nullptr;
3218 Если (Usage)
3220   Записывает в Usage->ChannelUsage[LayerAllocation.WeightmapTextureChannel] значение nullptr
3224 Вызывает ComponentWeightmapLayerAllocations.RemoveAt(InLayerAllocationIdx)
3227 Объявляет — bool bCanRemoveLayerTexture = !ComponentWeightmapLayerAllocations.ContainsByPredicate([DeleteLayerWeightmapTextureIndex](const FWeightmapLayerAllocationInfo& Allocation) { return Allocation.WeightmapTextureIndex == DeleteLayerWeightmapTextureIndex; });
3228 Если (bCanRemoveLayerTexture)
3231   Вызывает ComponentWeightmapTextures[DeleteLayerWeightmapTextureIndex]->ClearFlags(RF_Standalone)
3234   Вызывает ComponentWeightmapTextures.RemoveAt(DeleteLayerWeightmapTextureIndex)
3235   Если (Usage)
3237     Вызывает ComponentWeightmapTexturesUsage.RemoveAt(DeleteLayerWeightmapTextureIndex)
3241   Перебор — for (FWeightmapLayerAllocationInfo& Allocation : ComponentWeightmapLayerAllocations)
3243     Если (Allocation.WeightmapTextureIndex > DeleteLayerWeightmapTextureIndex)
3245       Операция — Allocation.WeightmapTextureIndex--
3247     Вызывает check(Allocation.WeightmapTextureIndex < ComponentWeightmapTextures.Num())
3251 Вызывает Proxy->ValidateProxyLayersWeightmapUsage()
```

<a id="sym-1451608"></a>

## ULandscapeComponent::DeleteLayerAllocation::__anone42aeb980d02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3227 · function

```
ULandscapeComponent::DeleteLayerAllocation::__anone42aeb980d02(const FWeightmapLayerAllocationInfo& Allocation)
```

Лямбда AST · строки 3227–3227

```
3227 Захват лямбды — [DeleteLayerWeightmapTextureIndex]
3227 Возвращает Allocation.WeightmapTextureIndex == DeleteLayerWeightmapTextureIndex
```

<a id="sym-1451609"></a>

## ALandscapeProxy::PostRegisterAllComponents

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3256 · function

```
void ALandscapeProxy::PostRegisterAllComponents()
```

AST · строки 3256–3307

```
3258 Вызывает Super::PostRegisterAllComponents()
3260 Объявляет — ULandscapeInfo* LandscapeInfo = nullptr;
3261 Если (!IsPendingKillPending())
3264   Если (LandscapeGuid.IsValid())
3266     Записывает в LandscapeInfo значение GetLandscapeInfo()
3269     Если ((LandscapeInfo == nullptr) || !LandscapeInfo->IsRegistered(this))
3271       Записывает в LandscapeInfo значение CreateLandscapeInfo(true)
3275   Если (UWorld* OwningWorld = GetWorld())
3277     Если (ULandscapeSubsystem* LandscapeSubsystem = OwningWorld->GetSubsystem<ULandscapeSubsystem>())
3279       Вызывает LandscapeSubsystem->RegisterActor(this)
3283   Вызывает UpdateRenderingMethod()
3285 Ветка препроцессора — #if WITH_EDITOR
3286   Если ((LandscapeInfo != nullptr) && !IsPendingKillPending() && LandscapeGuid.IsValid())
3288     Вызывает LandscapeInfo->FixupProxiesTransform()
3290     Если (LandscapeInfo->IsLandscapeEditableWorld())
3293       Вызывает Algo::ForEach(GetValidTargetLayerObjects(), [this](ULandscapeLayerInfoObject* InLayerInfoObject) { InLayerInfoObject->OnLayerInfoChanged().AddUObject(this, &ALandscapeProxy::OnLayerInfoObjectDataChanged); })
3300   Если (!IsPendingKillPending())
3304     Вызывает UpdateNaniteMaterialUsage()
```

<a id="sym-1451610"></a>

## ALandscapeProxy::PostRegisterAllComponents::__anone42aeb980e02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3294 · function

```
ALandscapeProxy::PostRegisterAllComponents::__anone42aeb980e02(ULandscapeLayerInfoObject* InLayerInfoObject)
```

Лямбда AST · строки 3294–3296

```
3293 Захват лямбды — [this]
3295 Вызывает InLayerInfoObject->OnLayerInfoChanged().AddUObject(this, &ALandscapeProxy::OnLayerInfoObjectDataChanged)
```

<a id="sym-1451611"></a>

## ALandscapeProxy::UnregisterAllComponents

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3309 · function

```
void ALandscapeProxy::UnregisterAllComponents(const bool bForReregister)
```

AST · строки 3309–3340

```
3312 Если (GetWorld() && IsValidChecked(GetWorld()) && !GetWorld()->IsUnreachable() && // When redoing the creation of a landscape we may get UnregisterAllComponents called when // we are in a "pre-initialized" state (empty guid, etc) LandscapeGuid.IsValid())
3317   Объявляет — ULandscapeInfo* LandscapeInfo = GetLandscapeInfo();
3318   Если (LandscapeInfo)
3320     Ветка препроцессора — #if WITH_EDITOR
3321       Если (LandscapeInfo->IsLandscapeEditableWorld())
3324         Вызывает Algo::ForEach(GetValidTargetLayerObjects(), [this](ULandscapeLayerInfoObject* InLayerInfoObject) { InLayerInfoObject->OnLayerInfoChanged().RemoveAll(this); })
3330     Вызывает LandscapeInfo->UnregisterActor(this)
3333   Если (ULandscapeSubsystem* LandscapeSubsystem = GetWorld()->GetSubsystem<ULandscapeSubsystem>())
3335     Вызывает LandscapeSubsystem->UnregisterActor(this)
3339 Вызывает Super::UnregisterAllComponents(bForReregister)
```

<a id="sym-1451612"></a>

## ALandscapeProxy::UnregisterAllComponents::__anone42aeb980f02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3325 · function

```
ALandscapeProxy::UnregisterAllComponents::__anone42aeb980f02(ULandscapeLayerInfoObject* InLayerInfoObject)
```

Лямбда AST · строки 3325–3327

```
3324 Захват лямбды — [this]
3326 Вызывает InLayerInfoObject->OnLayerInfoChanged().RemoveAll(this)
```

<a id="sym-1451613"></a>

## operator <<

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3343 · function

```
FArchive & operator <<(FArchive & Ar,FWeightmapLayerAllocationInfo & U)
```

Границы Ctags · строки 3343–3346

```
3345 Возвращает Ar << U.LayerInfo << U.WeightmapTextureChannel << U.WeightmapTextureIndex
```

<a id="sym-1451614"></a>

## operator <<

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3349 · function

```
FArchive & operator <<(FArchive & Ar,FLandscapeAddCollision & U)
```

Границы Ctags · строки 3349–3352

```
3351 Возвращает Ar << U.Corners[0] << U.Corners[1] << U.Corners[2] << U.Corners[3]
```

<a id="sym-1451615"></a>

## ULandscapeInfo::Serialize

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3355 · function

```
void ULandscapeInfo::Serialize(FArchive & Ar)
```

AST · строки 3355–3369

```
3357 Вызывает Super::Serialize(Ar)
3359 Если (Ar.IsTransacting())
3361   Операция — Ar << XYtoComponentMap
3362   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3363     Операция — Ar << XYtoAddCollisionMap
3365   Операция — Ar << SelectedComponents
3366   Операция — Ar << SelectedRegion
3367   Операция — Ar << SelectedRegionComponents
```

<a id="sym-1451616"></a>

## ALandscape::PostLoad

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3371 · function

```
void ALandscape::PostLoad()
```

AST с фрагментами · строки 3371–3481

```
3373 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ALandscape::PostLoad)
3375 Если (!LandscapeGuid.IsValid())
3377   Записывает в LandscapeGuid значение FGuid::NewGuid()
3379 Иначе
3381   Ветка препроцессора — #if WITH_EDITOR
3382     Объявляет — UWorld* CurrentWorld = GetWorld();
3383     Перебор — for (ALandscape* Landscape : TObjectRange<ALandscape>(RF_ClassDefaultObject | RF_BeginDestroyed))
3385       Если (Landscape && Landscape != this && Landscape->LandscapeGuid == LandscapeGuid && Landscape->GetWorld() == CurrentWorld)
3388         Вызывает Modify()
3389         Записывает в LandscapeGuid значение FGuid::NewGuid()
3390         Выходит из ближайшего цикла или switch — break;
3396 Ветка препроцессора — #if WITH_EDITOR
3397   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::IntroduceLandscapeEditLayerClass)
3399     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LandscapeEditLayers = LandscapeLayers_DEPRECATED;
3402     Перебор — for (FLandscapeLayer& Layer : LandscapeEditLayers)
3404       Объявляет — UClass* EditLayerClass = ULandscapeEditLayer::StaticClass();
3406       Если (Layer.Guid_DEPRECATED == LandscapeSplinesTargetLayerGuid_DEPRECATED)
3408         Записывает в EditLayerClass значение ULandscapeEditLayerSplines::StaticClass()
3410       Вызывает check(Layer.EditLayer == nullptr)
3411       Записывает в Layer.EditLayer значение NewObject<ULandscapeEditLayerBase>(this, EditLayerClass, MakeUniqueObjectName(this, EditLayerClass), RF_Transactional)
3415     Вызывает LandscapeLayers_DEPRECATED.Empty()
3416     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3419   Цикл — for (int32 LayerIndex = 0; LayerIndex < LandscapeEditLayers.Num(); ++LayerIndex)
3421     Объявляет — FLandscapeLayer& Layer = LandscapeEditLayers[LayerIndex];
3422     Если (Layer.EditLayer != nullptr)
3424       Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MigrateLandscapeEditLayerProperties)
3427         Вызывает Layer.EditLayer->SetBackPointer(this)
3429         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Layer.EditLayer->SetFlags(RF_Transactional);
3431         Вызывает Layer.EditLayer->SetGuid(Layer.Guid_DEPRECATED, /*bInModify = */false)
3432         Вызывает Layer.EditLayer->SetName(Layer.Name_DEPRECATED, /*bInModify = */false)
3433         Вызывает Layer.EditLayer->SetVisible(Layer.bVisible_DEPRECATED, /*bInModify = */false)
3434         Вызывает Layer.EditLayer->SetLocked(Layer.bLocked_DEPRECATED, /*bInModify = */false)
3435         Вызывает Layer.EditLayer->SetAlphaForTargetType(ELandscapeToolTargetType::Heightmap, Layer.HeightmapAlpha_DEPRECATED, /*bInModify = */false, EPropertyChangeType::ValueSet)
3436         Вызывает Layer.EditLayer->SetAlphaForTargetType(ELandscapeToolTargetType::Weightmap, Layer.WeightmapAlpha_DEPRECATED, /*bInModify = */false, EPropertyChangeType::ValueSet)
3437         Вызывает Layer.EditLayer->SetWeightmapLayerAllocationBlend(Layer.WeightmapLayerAllocationBlend_DEPRECATED, /*bInModify = */false)
3438         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3441       Перебор — for (FLandscapeLayerBrush& Brush : Layer.Brushes)
3443         Вызывает Brush.SetOwner(this)
3446     Иначе
3448       Вызывает UE_LOGF(LogLandscape, Error, "Couldn't load edit layer object associated with layer at index %i for landscape %ls. This may happen when the edit layer class cannot be found " "(for example, when a plugin is removed from the project). The layer will be deleted.", LayerIndex, *GetFullName())
3451       Вызывает ensure(DeleteLayer(LayerIndex))
3455   Объявляет — bool bIsEditLayerLandscape = true;
3458   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MigrateLandscapeNonEditLayerToEditLayer)
3460     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsEditLayerLandscape = bCanHaveLayersContent_DEPRECATED;
3462     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3467   Если (bIsEditLayerLandscape)
3469     Если (LandscapeEditLayers.IsEmpty())
3472       Вызывает CreateDefaultLayer()
3475     Вызывает ensure(!LandscapeEditLayers.IsEmpty())
3476     Вызывает ensure(SelectedEditLayerIndex == 0)
3480 Вызывает Super::PostLoad()
```

<a id="sym-1451617"></a>

## ALandscape::GetLoadedBounds

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3483 · function

```
FBox ALandscape::GetLoadedBounds() const
```

AST · строки 3483–3486

```
3485 Возвращает GetLandscapeInfo()->GetLoadedBounds()
```

<a id="sym-1451618"></a>

## FLandscapeMergeTexturesPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3494 · prototype

```
FLandscapeMergeTexturesPS::DECLARE_GLOBAL_SHADER(FLandscapeMergeTexturesPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1451619"></a>

## FLandscapeMergeTexturesPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3495 · prototype

```
FLandscapeMergeTexturesPS::SHADER_USE_PARAMETER_STRUCT(FLandscapeMergeTexturesPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1451620"></a>

## FLandscapeMergeTexturesPS::GetPermutationVector

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3510 · function

```
FPermutationDomain FLandscapeMergeTexturesPS::GetPermutationVector(bool bInIsHeighmap)
```

AST · строки 3510–3515

```
3512 Объявляет — FPermutationDomain PermutationVector;
3513 Вызывает PermutationVector.Set<FIsHeightmap>(bInIsHeighmap)
3514 Возвращает PermutationVector
```

<a id="sym-1451621"></a>

## FLandscapeMergeTexturesPS::ShouldCompilePermutation

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3518 · function

```
bool FLandscapeMergeTexturesPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3518–3521

```
3520 Возвращает true
```

<a id="sym-1451622"></a>

## FLandscapeMergeTexturesPS::ModifyCompilationEnvironment

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3523 · function

```
void FLandscapeMergeTexturesPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 3523–3528

```
3525 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
3527 Вызывает OutEnvironment.SetDefine(TEXT("MERGE_TEXTURE"), 1)
```

<a id="sym-1451623"></a>

## FLandscapeMergeTexturesPS::MergeTexture

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3530 · function

```
void FLandscapeMergeTexturesPS::MergeTexture(FRDGBuilder & GraphBuilder,FParameters * InParameters,const FIntRect & InRenderTargetArea,bool bInIsHeightmap)
```

AST · строки 3530–3544

```
3532 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
3534 Объявляет — const FLandscapeMergeTexturesPS::FPermutationDomain PixelPermutationVector = FLandscapeMergeTexturesPS::GetPermutationVector(bInIsHeightmap);
3535 Объявляет — TShaderMapRef<FLandscapeMergeTexturesPS> PixelShader(ShaderMap, PixelPermutationVector);
3537 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("LandscapeMergeTexture"), PixelShader, InParameters, InRenderTargetArea)
```

<a id="sym-1451624"></a>

## FLandscapeResampleMergedTexturePS::DECLARE_GLOBAL_SHADER

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3556 · prototype

```
FLandscapeResampleMergedTexturePS::DECLARE_GLOBAL_SHADER(FLandscapeResampleMergedTexturePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1451625"></a>

## FLandscapeResampleMergedTexturePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3557 · prototype

```
FLandscapeResampleMergedTexturePS::SHADER_USE_PARAMETER_STRUCT(FLandscapeResampleMergedTexturePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1451626"></a>

## FLandscapeResampleMergedTexturePS::GetPermutationVector

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3573 · function

```
FPermutationDomain FLandscapeResampleMergedTexturePS::GetPermutationVector(bool bInIsHeighmap,bool bInCompressHeight)
```

AST · строки 3573–3579

```
3575 Объявляет — FPermutationDomain PermutationVector;
3576 Вызывает PermutationVector.Set<FIsHeightmap>(bInIsHeighmap)
3577 Вызывает PermutationVector.Set<FCompressHeight>(bInCompressHeight)
3578 Возвращает PermutationVector
```

<a id="sym-1451627"></a>

## FLandscapeResampleMergedTexturePS::ShouldCompilePermutation

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3581 · function

```
bool FLandscapeResampleMergedTexturePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

AST · строки 3581–3588

```
3583 Объявляет — FPermutationDomain PermutationVector(InParameters.PermutationId);
3584 Объявляет — bool bIsHeightmap = PermutationVector.Get<FIsHeightmap>();
3585 Объявляет — bool bCompressHeight = PermutationVector.Get<FCompressHeight>();
3587 Возвращает (bIsHeightmap || !bCompressHeight)
```

<a id="sym-1451628"></a>

## FLandscapeResampleMergedTexturePS::ModifyCompilationEnvironment

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3590 · function

```
void FLandscapeResampleMergedTexturePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 3590–3595

```
3592 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
3594 Вызывает OutEnvironment.SetDefine(TEXT("RESAMPLE_MERGED_TEXTURE"), 1)
```

<a id="sym-1451629"></a>

## FLandscapeResampleMergedTexturePS::ResampleMergedTexture

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3597 · function

```
void FLandscapeResampleMergedTexturePS::ResampleMergedTexture(FRDGBuilder & GraphBuilder,FParameters * InParameters,bool bInIsHeightmap,bool bInCompressHeight)
```

AST · строки 3597–3611

```
3599 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
3601 Объявляет — const FLandscapeResampleMergedTexturePS::FPermutationDomain PixelPermutationVector = FLandscapeResampleMergedTexturePS::GetPermutationVector(bInIsHeightmap, bInCompressHeight);
3602 Объявляет — TShaderMapRef<FLandscapeResampleMergedTexturePS> PixelShader(ShaderMap, PixelPermutationVector);
3604 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("ResampleMergedTexture"), PixelShader, InParameters, FIntRect(0, 0, InParameters->InRenderAreaSize.X, InParameters->InRenderAreaSize.Y))
```

<a id="sym-1451630"></a>

## FLandscapePackRGBAChannelsPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3622 · prototype

```
FLandscapePackRGBAChannelsPS::DECLARE_GLOBAL_SHADER(FLandscapePackRGBAChannelsPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1451631"></a>

## FLandscapePackRGBAChannelsPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3623 · prototype

```
FLandscapePackRGBAChannelsPS::SHADER_USE_PARAMETER_STRUCT(FLandscapePackRGBAChannelsPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1451632"></a>

## FLandscapePackRGBAChannelsPS::SHADER_PARAMETER

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3627 · function

```
FParameters, FLandscapePackRGBAChannelsPS::SHADER_PARAMETER(int32,InNumChannels)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 3627–3635

```
3634 Возвращает true
```

<a id="sym-1451633"></a>

## FLandscapePackRGBAChannelsPS::ModifyCompilationEnvironment

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3637 · function

```
void FLandscapePackRGBAChannelsPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 3637–3642

```
3639 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
3641 Вызывает OutEnvironment.SetDefine(TEXT("PACK_RGBA_CHANNELS"), 1)
```

<a id="sym-1451634"></a>

## FLandscapePackRGBAChannelsPS::PackRGBAChannels

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3644 · function

```
void FLandscapePackRGBAChannelsPS::PackRGBAChannels(FRDGBuilder & GraphBuilder,FParameters * InParameters,const FIntRect & InRenderTargetArea)
```

AST · строки 3644–3657

```
3646 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
3648 Объявляет — TShaderMapRef<FLandscapePackRGBAChannelsPS> PixelShader(ShaderMap);
3650 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("PackRGBAChannels"), PixelShader, InParameters, InRenderTargetArea)
```

<a id="sym-1451635"></a>

## UE::Landscape::Private::RenderMergedTexture_RenderThread::FTexture2DResourceSubregion::FTexture2DResourceSubregion

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3668 · prototype

```
UE::Landscape::Private::RenderMergedTexture_RenderThread::FTexture2DResourceSubregion::FTexture2DResourceSubregion()
```

Явное объявление · строки 3668–3668

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1451636"></a>

## UE::Landscape::Private::RenderMergedTexture_RenderThread::FTexture2DResourceSubregion::FTexture2DResourceSubregion

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3670 · function

```
UE::Landscape::Private::RenderMergedTexture_RenderThread::FTexture2DResourceSubregion::FTexture2DResourceSubregion(FTexture2DResource * InTexture,const FIntRect & InSubregion,int32 InChannelIndex=INDEX_NONE)
```

AST · строки 3670–3675

```
3671 Инициализирует — : Texture(InTexture) , Subregion(InSubregion) , ChannelIndex(InChannelIndex)
3674 Пустое тело функции.
```

<a id="sym-1451637"></a>

## UE::Landscape::Private::RenderMergedTexture_RenderThread::RenderMergedTexture

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3695 · function

```
void UE::Landscape::Private::RenderMergedTexture_RenderThread::RenderMergedTexture(const FRenderInfo & InRenderInfo,FRDGBuilder & GraphBuilder,const FRenderTargetBinding & InOutputRenderTargetBinding)
```

AST · строки 3695–3790

```
3697 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "RenderMergedTexture %s", *InRenderInfo.TargetLayerName.ToString())
3700 Объявляет — FIntRect ComponentKeyRect;
3701 Цикл — for (auto Iter = InRenderInfo.ComponentTexturesToRender.CreateConstIterator(); Iter; ++Iter)
3703   Вызывает ComponentKeyRect.Include(Iter.Key())
3706 Обновляет ComponentKeyRect.Max операцией += с FIntPoint(1, 1)
3707 Объявляет — FIntPoint NumComponentsToRender(ComponentKeyRect.Width(), ComponentKeyRect.Height());
3708 Объявляет — FIntPoint NumSubsectionsToRender = NumComponentsToRender * InRenderInfo.NumSubsections;
3709 Объявляет — FIntPoint RenderTargetSize = NumSubsectionsToRender * InRenderInfo.SubsectionSizeQuads + 1;
3710 Объявляет — FIntPoint ComponentSizeQuads = InRenderInfo.SubsectionSizeQuads * InRenderInfo.NumSubsections;
3714 Объявляет — EPixelFormat AtlasTextureFormat = InRenderInfo.bIsHeightmap ? PF_G16 : PF_G8;
3715 Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(RenderTargetSize, AtlasTextureFormat, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
3716 Объявляет — FRDGTextureRef AtlasTexture = GraphBuilder.CreateTexture(Desc, TEXT("LandscapeMergedTextureAtlas"));
3717 Объявляет — FRDGTextureSRVRef AtlasTextureSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(AtlasTexture));
3719 Объявляет — FRenderTargetBinding AtlasTextureRT(AtlasTexture, ERenderTargetLoadAction::ENoAction);
3720 Объявляет — FRDGTextureClearInfo ClearInfo;
3721 Вызывает AddClearRenderTargetPass(GraphBuilder, AtlasTexture, ClearInfo)
3723 Объявляет — TMap<FTexture2DResource*, FRDGTextureSRVRef> SourceTextureSRVs;
3726 Цикл — for (int32 ComponentY = ComponentKeyRect.Min.Y; ComponentY < ComponentKeyRect.Max.Y; ++ComponentY)
3728   Цикл — for (int32 ComponentX = ComponentKeyRect.Min.X; ComponentX < ComponentKeyRect.Max.X; ++ComponentX)
3730     Объявляет — FIntPoint LandscapeComponentKey(ComponentX, ComponentY);
3731     Если (const FTexture2DResourceSubregion* SourceTextureResourceSubregion = InRenderInfo.ComponentTexturesToRender.Find(LandscapeComponentKey))
3733       Объявляет — FIntPoint SubsectionSubregionSize = SourceTextureResourceSubregion->Subregion.Size() / InRenderInfo.NumSubsections;
3734       Объявляет — FRDGTextureSRVRef* SourceTextureSRV = SourceTextureSRVs.Find(SourceTextureResourceSubregion->Texture);
3735       Если (SourceTextureSRV == nullptr)
3737         Объявляет — FString* DebugString = GraphBuilder.AllocObject<FString>(SourceTextureResourceSubregion->Texture->GetTextureName().ToString());
3738         Объявляет — FRDGTextureRef TextureRef = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureResourceSubregion->Texture->TextureRHI, **DebugString));
3739         Записывает в SourceTextureSRV значение &SourceTextureSRVs.Add(SourceTextureResourceSubregion->Texture, GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(TextureRef)))
3742       Цикл — for (int32 SubsectionY = 0; SubsectionY < InRenderInfo.NumSubsections; ++SubsectionY)
3744         Цикл — for (int32 SubsectionX = 0; SubsectionX < InRenderInfo.NumSubsections; ++SubsectionX)
3746           Объявляет — FIntPoint SubsectionLocalKey(SubsectionX, SubsectionY);
3747           Объявляет — FIntPoint SubsectionKey = LandscapeComponentKey * InRenderInfo.NumSubsections + SubsectionLocalKey;
3749           Объявляет — FIntRect AtlasTextureSubregion;
3750           Записывает в AtlasTextureSubregion.Min значение SubsectionKey * InRenderInfo.SubsectionSizeQuads
3755           Записывает в AtlasTextureSubregion.Max значение AtlasTextureSubregion.Min + InRenderInfo.SubsectionSizeQuads + 1
3757           Объявляет — FIntRect SubsectionSubregion;
3758           Записывает в SubsectionSubregion.Min значение SourceTextureResourceSubregion->Subregion.Min + SubsectionLocalKey * SubsectionSubregionSize
3759           Записывает в SubsectionSubregion.Max значение SubsectionSubregion.Min + SubsectionSubregionSize
3761           Объявляет — FLandscapeMergeTexturesPS::FParameters* MergeTexturesPSParams = GraphBuilder.AllocParameters<FLandscapeMergeTexturesPS::FParameters>();
3762           Записывает в MergeTexturesPSParams->InAtlasSubregion значение FUintVector4(AtlasTextureSubregion.Min.X, AtlasTextureSubregion.Min.Y, AtlasTextureSubregion.Max.X, AtlasTextureSubregion.Max.Y)
3763           Записывает в MergeTexturesPSParams->InSourceTexture значение *SourceTextureSRV
3764           Записывает в MergeTexturesPSParams->InSourceTextureSubregion значение FUintVector4(SubsectionSubregion.Min.X, SubsectionSubregion.Min.Y, SubsectionSubregion.Max.X, SubsectionSubregion.Max.Y)
3765           Вызывает check(InRenderInfo.bIsHeightmap || ((SourceTextureResourceSubregion->ChannelIndex >= 0) && (SourceTextureResourceSubregion->ChannelIndex < 4)))
3766           Записывает в MergeTexturesPSParams->InSourceTextureChannel значение SourceTextureResourceSubregion->ChannelIndex
3767           Записывает в MergeTexturesPSParams->RenderTargets[0] значение AtlasTextureRT
3769           Вызывает FLandscapeMergeTexturesPS::MergeTexture(GraphBuilder, MergeTexturesPSParams, AtlasTextureSubregion, InRenderInfo.bIsHeightmap)
3777 Объявляет — FRDGTexture* OutputTexture = InOutputRenderTargetBinding.GetTexture();
3778 Вызывает check(OutputTexture != nullptr)
3779 Объявляет — FIntVector RenderAreaSize = OutputTexture->Desc.GetSize();
3780 Объявляет — FLandscapeResampleMergedTexturePS::FParameters* ResampleMergedTexturePSParams = GraphBuilder.AllocParameters<FLandscapeResampleMergedTexturePS::FParameters>();
3781 Записывает в ResampleMergedTexturePSParams->InOutputUVToMergedTextureUV значение FMatrix44f(InRenderInfo.OutputUVToMergedTextureUV)
3782 Записывает в ResampleMergedTexturePSParams->InMergedTexture значение AtlasTextureSRV
3783 Записывает в ResampleMergedTexturePSParams->InMergedTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
3784 Записывает в ResampleMergedTexturePSParams->InRenderAreaSize значение FUintVector2((uint32)RenderAreaSize.X, (uint32)RenderAreaSize.Y)
3785 Записывает в ResampleMergedTexturePSParams->RenderTargets[0] значение InOutputRenderTargetBinding
3788 Вызывает FLandscapeResampleMergedTexturePS::ResampleMergedTexture(GraphBuilder, ResampleMergedTexturePSParams, InRenderInfo.bIsHeightmap, InRenderInfo.bCompressHeight)
```

<a id="sym-1451638"></a>

## ALandscape::IsValidRenderTargetFormatHeightmap

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3793 · function

```
bool ALandscape::IsValidRenderTargetFormatHeightmap(EPixelFormat InRenderTargetFormat,bool & bOutCompressHeight)
```

AST · строки 3793–3827

```
3795 Записывает в bOutCompressHeight значение false
3796 Выбор ветви — switch (InRenderTargetFormat)
3799   Ветка PF_A8R8G8B8
3800   Ветка PF_R8G8B8A8
3801   Ветка PF_R8G8
3802   Ветка PF_B8G8R8A8
3804     Записывает в bOutCompressHeight значение true
3805     Возвращает true
3808   Ветка PF_G16
3820     Возвращает true
3822   Ветка default
3823     Выходит из ближайшего цикла или switch — break;
3826 Возвращает false
```

<a id="sym-1451639"></a>

## ALandscape::IsValidRenderTargetFormatWeightmap

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3829 · function

```
bool ALandscape::IsValidRenderTargetFormatWeightmap(EPixelFormat InRenderTargetFormat,int32 & OutNumChannels)
```

AST · строки 3829–3850

```
3831 Записывает в OutNumChannels значение 0
3832 Выбор ветви — switch (InRenderTargetFormat)
3835   Ветка PF_G8
3836   Ветка PF_A8
3837   Ветка PF_R8G8
3838   Ветка PF_A8R8G8B8
3839   Ветка PF_R8G8B8A8
3840   Ветка PF_B8G8R8A8
3842     Записывает в OutNumChannels значение GPixelFormats[InRenderTargetFormat].NumComponents
3843     Возвращает true
3845   Ветка default
3846     Выходит из ближайшего цикла или switch — break;
3849 Возвращает false
```

<a id="sym-1451640"></a>

## ALandscape::RenderMergedTextureInternal

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3852 · function

```
bool ALandscape::RenderMergedTextureInternal(const FTransform & InRenderAreaWorldTransform,const FBox2D & InRenderAreaExtents,const TArray<FName> & InWeightmapLayerNames,UTextureRenderTarget * OutRenderTarget)
```

AST · строки 3852–4155

```
3858 Объявляет — using namespace UE::Landscape;
3859 Объявляет — using namespace UE::Landscape::Private;
3861 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Landscape_RenderMergedTextureInternal)
3863 Если (!FApp::CanEverRender())
3865   Вызывает UE_LOGF(LogLandscape, Log, "RenderMergedTexture : Cannot render anything on landscape (%ls) : the app doesn't have a valid rendering device ", *GetFullName())
3866   Возвращает false
3869 Объявляет — ULandscapeInfo* Info = GetLandscapeInfo();
3870 Если (Info == nullptr)
3872   Вызывает UE_LOGF(LogLandscape, Error, "RenderMergedTexture : Cannot render anything if there's no associated landscape info with this landscape (%ls)", *GetFullName())
3873   Возвращает false
3877 Если (OutRenderTarget == nullptr)
3879   Вызывает UE_LOGF(LogLandscape, Error, "RenderMergedTexture : Missing render target")
3880   Возвращает false
3884 Объявляет — const bool bIsHeightmap = InWeightmapLayerNames.IsEmpty();
3885 Объявляет — bool bCompressHeight = false;
3886 Объявляет — UTextureRenderTarget2D* RenderTarget2D = Cast<UTextureRenderTarget2D>(OutRenderTarget);
3887 Объявляет — UTextureRenderTarget2DArray* RenderTarget2DArray = Cast<UTextureRenderTarget2DArray>(OutRenderTarget);
3888 Объявляет — EPixelFormat RenderTargetFormat = (RenderTarget2DArray != nullptr) ? RenderTarget2DArray->GetFormat() : (RenderTarget2D != nullptr) ? RenderTarget2D->GetFormat() : PF_Unknown;
3889 Если (bIsHeightmap)
3891   Если (RenderTarget2D == nullptr)
3893     Вызывает UE_LOGF(LogLandscape, Error, "RenderMergedTexture : Heightmap capture requires a UTextureRenderTarget2D")
3894     Возвращает false
3897   Если (!IsValidRenderTargetFormatHeightmap(RenderTargetFormat, bCompressHeight))
3899     Вызывает UE_LOGF(LogLandscape, Warning, "RenderMergedTexture : invalid render target format for rendering heightmap (%ls)", GetPixelFormatString(RenderTargetFormat))
3900     Возвращает false
3903 Иначе
3906   Объявляет — int32 NumChannels = 0;
3907   Если (!IsValidRenderTargetFormatWeightmap(RenderTargetFormat, NumChannels))
3909     Вызывает UE_LOGF(LogLandscape, Warning, "RenderMergedTexture : invalid render target format for rendering weightmap (%ls)", GetPixelFormatString(RenderTargetFormat))
3910     Возвращает false
3913   Если (InWeightmapLayerNames.Num() > 1)
3915     Если ((RenderTarget2D != nullptr) && (NumChannels < InWeightmapLayerNames.Num()))
3917       Вызывает UE_LOGF(LogLandscape, Warning, "RenderMergedTexture : Not enough channels available (%i) in render target to accomodate for all requested weightmaps (%i)", NumChannels, InWeightmapLayerNames.Num())
3918       Возвращает false
3920     Иначе
3920       Если ((RenderTarget2DArray != nullptr) && ((NumChannels * RenderTarget2DArray->Slices) < InWeightmapLayerNames.Num()))
3922         Вызывает UE_LOGF(LogLandscape, Warning, "RenderMergedTexture : Not enough channels available (%i) in render target array to accomodate for all requested weightmaps (%i)", NumChannels * RenderTarget2DArray->Slices, InWeightmapLayerNames.Num())
3923         Возвращает false
3929 Объявляет — const FTransform& LandscapeTransform = GetTransform();
3930 Объявляет — FTransform FinalRenderAreaWorldTransform = InRenderAreaWorldTransform;
3931 Объявляет — FBox2D FinalRenderAreaExtents = InRenderAreaExtents;
3932 Если (!InRenderAreaExtents.bIsValid || InRenderAreaExtents.GetExtent().IsZero())
3934   Записывает в FinalRenderAreaWorldTransform значение LandscapeTransform
3935   Объявляет — FBox LoadedBounds = Info->GetLoadedBounds();
3936   Записывает в FinalRenderAreaExtents значение FBox2D(FVector2D(LandscapeTransform.InverseTransformPosition(LoadedBounds.Min)), FVector2D(LandscapeTransform.InverseTransformPosition(LoadedBounds.Max)))
3940 Вызывает UE_VLOG_OBOX(this, LogLandscape, Log, FBox(FVector(FinalRenderAreaExtents.Min, 0.0), FVector(FinalRenderAreaExtents.Max, 0.0)), FinalRenderAreaWorldTransform.ToMatrixWithScale(), FColor::Blue, TEXT("LandscapeRenderMergedTexture"))
3943 Объявляет — TMap<FIntPoint, ULandscapeComponent*> OverlappedComponents;
3944 Объявляет — FIntRect OverlappedComponentIndicesBoundingRect;
3945 Если (!Info->GetOverlappedComponents(FinalRenderAreaWorldTransform, FinalRenderAreaExtents, OverlappedComponents, OverlappedComponentIndicesBoundingRect))
3947   Вызывает UE_LOGF(LogLandscape, Log, "RenderMergedTexture : nothing to render")
3948   Возвращает true
3951 Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture((RenderCaptureNextMergeRenders != 0), TEXT("LandscapeRenderMergedTextureCapture"));
3952 Записывает в RenderCaptureNextMergeRenders значение FMath::Max(RenderCaptureNextMergeRenders - 1, 0)
3956 Объявляет — const int32 NumTargetLayers = bIsHeightmap ? 1 : InWeightmapLayerNames.Num();
3958 Объявляет — TArray<RenderMergedTexture_RenderThread::FRenderInfo> MergeTextureRenderInfos;
3959 Вызывает MergeTextureRenderInfos.Reserve(NumTargetLayers)
3961 Цикл — for (int32 TargetLayerIndex = 0; TargetLayerIndex < NumTargetLayers; ++TargetLayerIndex)
3963   Объявляет — const FName TargetLayerName = bIsHeightmap ? FName("Heightmap") : InWeightmapLayerNames[TargetLayerIndex];
3965   Объявляет — RenderMergedTexture_RenderThread::FRenderInfo& MergeTextureRenderInfo = MergeTextureRenderInfos.Emplace_GetRef();
3967   Записывает в MergeTextureRenderInfo.SubsectionSizeQuads значение SubsectionSizeQuads
3968   Записывает в MergeTextureRenderInfo.NumSubsections значение NumSubsections
3969   Записывает в MergeTextureRenderInfo.bIsHeightmap значение bIsHeightmap
3970   Записывает в MergeTextureRenderInfo.bCompressHeight значение bCompressHeight
3971   Записывает в MergeTextureRenderInfo.TargetLayerName значение TargetLayerName
3974   Объявляет — FIntRect RenderTargetComponentIndicesBoundingRect;
3976   Перебор — for (auto It : OverlappedComponents)
3978     Объявляет — ULandscapeComponent* Component = It.Value;
3979     Объявляет — FIntPoint ComponentKey = It.Key;
3981     Объявляет — UTexture2D* SourceTexture = nullptr;
3982     Объявляет — FVector2D SourceTextureBias = FVector2D::ZeroVector;
3983     Объявляет — int32 SourceTextureChannel = INDEX_NONE;
3985     Если (bIsHeightmap)
3987       Записывает в SourceTexture значение Component->GetHeightmap()
3988       Записывает в SourceTextureBias значение FVector2D(Component->HeightmapScaleBias.Z, Component->HeightmapScaleBias.W)
3990     Иначе
3992       Объявляет — const TArray<UTexture2D*>& WeightmapTextures = Component->GetCurrentRuntimeWeightmapTextures();
3993       Объявляет — const TArray<FWeightmapLayerAllocationInfo>& AllocInfos = Component->GetCurrentRuntimeWeightmapLayerAllocations();
3994       Объявляет — const FWeightmapLayerAllocationInfo* AllocInfo = AllocInfos.FindByPredicate([TargetLayerName](const FWeightmapLayerAllocationInfo& InAllocInfo) { return InAllocInfo.IsAllocated() && (InAllocInfo.GetLayerName() == TargetLayerName); });
3995       Если (AllocInfo != nullptr)
3997         Записывает в SourceTexture значение WeightmapTextures[AllocInfo->WeightmapTextureIndex]
3998         Вызывает check(SourceTexture != nullptr)
4001         Записывает в SourceTextureBias значение FVector2D::ZeroVector
4002         Записывает в SourceTextureChannel значение AllocInfo->WeightmapTextureChannel
4006     Если (SourceTexture != nullptr)
4010       Объявляет — int32 ComponentSize = Component->NumSubsections * (Component->SubsectionSizeQuads + 1);
4012       Объявляет — FIntPoint SourceTextureOffset(0, 0);
4013       Объявляет — FTextureResource* SourceTextureResource = SourceTexture->GetResource();
4014       Если (ensure(SourceTextureResource))
4017         Записывает в SourceTextureOffset значение FIntPoint( FMath::FloorToInt32(SourceTextureBias.X * SourceTextureResource->GetSizeX()), FMath::FloorToInt32(SourceTextureBias.Y * SourceTextureResource->GetSizeY()))
4023       Объявляет — uint32 MipBias = SourceTexture->GetNumMips() - SourceTexture->GetNumResidentMips();
4027       Обновляет SourceTextureOffset.X операцией >>= с MipBias
4028       Обновляет SourceTextureOffset.Y операцией >>= с MipBias
4029       Обновляет ComponentSize операцией >>= с MipBias
4032       Объявляет — FIntRect SourceTextureSubregion(SourceTextureOffset, SourceTextureOffset + ComponentSize);
4033       Вызывает MergeTextureRenderInfo.ComponentTexturesToRender.Add(ComponentKey, RenderMergedTexture_RenderThread::FTexture2DResourceSubregion(SourceTextureResource->GetTexture2DResource(), SourceTextureSubregion, SourceTextureChannel))
4036       Вызывает RenderTargetComponentIndicesBoundingRect.Union(FIntRect(ComponentKey, ComponentKey + FIntPoint(1)))
4041   Объявляет — FVector OutputUVOrigin = FinalRenderAreaWorldTransform.TransformPosition(FVector(FinalRenderAreaExtents.Min.X, FinalRenderAreaExtents.Min.Y, 0.0));
4042   Объявляет — FVector OutputUVScale = FinalRenderAreaWorldTransform.GetScale3D() * FVector(FinalRenderAreaExtents.GetSize(), 1.0);
4043   Объявляет — FTransform OutputUVToWorld(FinalRenderAreaWorldTransform.GetRotation(), OutputUVOrigin, OutputUVScale);
4049   Вызывает check(RenderTargetComponentIndicesBoundingRect.IsEmpty() || (RenderTargetComponentIndicesBoundingRect.Min.X < RenderTargetComponentIndicesBoundingRect.Max.X) && (RenderTargetComponentIndicesBoundingRect.Min.Y < RenderTargetComponentIndicesBoundingRect.Max.Y))
4051   Объявляет — FVector MergedTextureScale = (FVector(RenderTargetComponentIndicesBoundingRect.Max - RenderTargetComponentIndicesBoundingRect.Min) * static_cast<double>(ComponentSizeQuads) + 1) * LandscapeTransform.GetScale3D();
4053   Записывает в MergedTextureScale.Z значение 1.0f
4054   Объявляет — FVector MergedTextureUVOrigin = LandscapeTransform.TransformPosition(FVector(RenderTargetComponentIndicesBoundingRect.Min) * (double)ComponentSizeQuads - FVector(0.5, 0.5, 0));
4055   Объявляет — FTransform MergedTextureUVToWorld(LandscapeTransform.GetRotation(), MergedTextureUVOrigin, MergedTextureScale);
4057   Записывает в MergeTextureRenderInfo.OutputUVToMergedTextureUV значение OutputUVToWorld.ToMatrixWithScale() * MergedTextureUVToWorld.ToInverseMatrixWithScale()
4061 Объявляет — FTextureRenderTargetResource* OutputRenderTargetResource = OutRenderTarget->GameThread_GetRenderTargetResource();
4062 Вызывает check(OutputRenderTargetResource != nullptr)
4064 Вызывает ENQUEUE_RENDER_COMMAND(RenderMergedTexture)([MergeTextureRenderInfos, OutputRenderTargetResource, bIsHeightmap, RenderTargetFormat](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("RenderMergedTexture")); FTextureRenderTarget2DResource* OutputRenderTarget2DResource = OutputRenderTargetResource->GetTextureRenderTarget2DResource(); FTextureRenderTarget2DArrayResource* OutputRenderTarget2DArrayResource = OutputRenderTargetResource->GetTextureRenderTarget2DArrayResource(); check((OutputRenderTarget2DResource != nullptr) || (OutputRenderTarget2DArrayResource != nullptr)); // either a render target 2D array or a render target 2D FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputRenderTargetResource->GetTextureRHI(), TEXT("MergedTexture"))); // If we perform a single merge, we can simply render to the final texture : const int32 NumTargetLayers = MergeTextureRenderInfos.Num(); if (NumTargetLayers == 1) { // If it's a texture array, we need to specify the slice index
			const int16 ArraySlice = (OutputRenderTarget2DArrayResource != nullptr) ? 0 : -1;
			FRenderTargetBinding RenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0, ArraySlice);
			RenderMergedTexture_RenderThread::RenderMergedTexture(MergeTextureRenderInfos[0], GraphBuilder, RenderTargetBinding);
		}
		// In the case of multiple target layers, we'll render them one by one and pack them on the available output channels : else { const int32 NumChannels = GPixelFormats[RenderTargetFormat].NumComponents; const int32 NumChannelPackingOperations = FMath::DivideAndRoundUp<int32>(NumTargetLayers, NumChannels); check(NumChannelPackingOperations > 0); checkf((OutputRenderTarget2DArrayResource != nullptr) || (NumTargetLayers <= NumChannels), TEXT("Trying to merge %i weightmaps onto a 2D texture of %i channels only"), NumTargetLayers, NumChannels); checkf(!bIsHeightmap, TEXT("We should only be able to merge multiple textures in the case of weightmaps")); FRDGTextureSRVRef DummyBlackTextureSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(GSystemTextures.GetBlackDummy(GraphBuilder))); // We'll need temporary 1 channel-texture for each weightmap that will then be packed onto the needed channels. This is for weightmaps only so PF_G8 pixel format is what we need for 
			FIntPoint OutputTextureSize(OutputTexture->Desc.GetSize().X, OutputTexture->Desc.GetSize().Y);
			FRDGTextureDesc SingleChannelTextureDesc = FRDGTextureDesc::Create2D(OutputTextureSize, PF_G8, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
			int32 TargetLayerIndex = 0; 
			const int32 NumSlices = (OutputRenderTarget2DArrayResource != nullptr) ? OutputTexture->Desc.ArraySize : 1;
			for (int32 SliceIndex = 0; SliceIndex < NumSlices; ++SliceIndex)
			{
				RDG_EVENT_SCOPE(GraphBuilder, "RenderMergedTexture Slice %d", SliceIndex);

				// The last slice might have to render less than the actual number of channels of the texture : 
				const int32 NumEffectiveChannels = FMath::Min(NumChannels, (NumTargetLayers - SliceIndex * NumChannels));
				check((NumEffectiveChannels >= 0) && (NumEffectiveChannels <= NumChannels));
				TArray<FRDGTextureRef, TInlineAllocator<4>> SingleChannelTextures;

				// First, render the each channel independently : 
				for (int32 ChannelIndex = 0; ChannelIndex < NumEffectiveChannels; ++ChannelIndex)
				{
					FRDGTextureRef& SingleChannelTexture = SingleChannelTextures.Add_GetRef(GraphBuilder.CreateTexture(SingleChannelTextureDesc, TEXT("LandscapeMergedTextureTargetLayer")));
					FRenderTargetBinding SingleChannelRenderTargetBinding(SingleChannelTexture, ERenderTargetLoadAction::ENoAction);
					RenderMergedTexture_RenderThread::RenderMergedTexture(MergeTextureRenderInfos[TargetLayerIndex], GraphBuilder, SingleChannelRenderTargetBinding);
					// We have rendered a new target layer, move on to the next :
					++TargetLayerIndex;
					check(TargetLayerIndex <= NumTargetLayers);
				}

				// Now pack the channels directly to the final render target (slice)
				{
					FLandscapePackRGBAChannelsPS::FParameters* PackRGBAChannelsParams = GraphBuilder.AllocParameters<FLandscapePackRGBAChannelsPS::FParameters>();
					PackRGBAChannelsParams->InNumChannels = NumEffectiveChannels;
					for (int32 ChannelIndex = 0; ChannelIndex < 4; ++ChannelIndex)
					{
						PackRGBAChannelsParams->InSourceTextures[ChannelIndex] = (ChannelIndex < NumEffectiveChannels) ? GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SingleChannelTextures[ChannelIndex])) : DummyBlackTextureSRV;
					}
					const int16 ArraySlice = (OutputRenderTarget2DArrayResource != nullptr) ? SliceIndex : -1;
					// If it's a texture 2D or a texture 2D array with individually targetable slices, we can pack directly using the slice's RTV : if ((OutputRenderTarget2DArrayResource == nullptr) || EnumHasAnyFlags(OutputTexture->Desc.Flags, TexCreate_TargetArraySlicesIndependently)) { FRenderTargetBinding RenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0, ArraySlice); PackRGBAChannelsParams->RenderTargets[0] = RenderTargetBinding; FLandscapePackRGBAChannelsPS::PackRGBAChannels(GraphBuilder, PackRGBAChannelsParams, FIntRect(FIntPoint::ZeroValue, OutputTextureSize)); } else { // Otherwise (2D array but with non-individually targetable slices), we need to render to another render target and use a copy : FRDGTextureDesc IntermediateRenderTargetDesc = FRDGTextureDesc::Create2D(OutputTextureSize, OutputTexture->Desc.Format, FClearValueBinding::Black, TexCreate_RenderTargetable); FRDGTextureRef IntermediateRenderTarget = GraphBuilder.CreateTexture(IntermediateRenderTargetDesc, TEXT("PackedRGBASlice")); FRenderTargetBinding RenderTargetBinding(IntermediateRenderTarget, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0, /*InArraySlice = */-1); PackRGBAChannelsParams->RenderTargets[0] = RenderTargetBinding; FLandscapePackRGBAChannelsPS::PackRGBAChannels(GraphBuilder, PackRGBAChannelsParams, FIntRect(FIntPoint::ZeroValue, OutputTextureSize)); FRHICopyTextureInfo CopyTextureInfo; CopyTextureInfo.DestSliceIndex = ArraySlice; AddCopyTexturePass(GraphBuilder, IntermediateRenderTarget, OutputTexture, CopyTextureInfo); } } } } GraphBuilder.Execute(); })
4154 Возвращает true
```

<a id="sym-1451641"></a>

## ALandscape::RenderMergedTextureInternal::__anone42aeb981002

Source/Runtime/Landscape/Private/Landscape.cpp, строка 3994 · function

```
ALandscape::RenderMergedTextureInternal::__anone42aeb981002(const FWeightmapLayerAllocationInfo& InAllocInfo)
```

Лямбда AST · строки 3994–3994

```
3994 Захват лямбды — [TargetLayerName]
3994 Возвращает InAllocInfo.IsAllocated() && (InAllocInfo.GetLayerName() == TargetLayerName)
```

<a id="sym-1451642"></a>

## ALandscape::RenderMergedTextureInternal::__anone42aeb981102

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4065 · function

```
ALandscape::RenderMergedTextureInternal::__anone42aeb981102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4065–4152

```
4064 Захват лямбды — [MergeTextureRenderInfos, OutputRenderTargetResource, bIsHeightmap, RenderTargetFormat]
4066 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("RenderMergedTexture"));
4068 Объявляет — FTextureRenderTarget2DResource* OutputRenderTarget2DResource = OutputRenderTargetResource->GetTextureRenderTarget2DResource();
4069 Объявляет — FTextureRenderTarget2DArrayResource* OutputRenderTarget2DArrayResource = OutputRenderTargetResource->GetTextureRenderTarget2DArrayResource();
4070 Вызывает check((OutputRenderTarget2DResource != nullptr) || (OutputRenderTarget2DArrayResource != nullptr))
4072 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputRenderTargetResource->GetTextureRHI(), TEXT("MergedTexture")));
4075 Объявляет — const int32 NumTargetLayers = MergeTextureRenderInfos.Num();
4076 Если (NumTargetLayers == 1)
4079   Объявляет — const int16 ArraySlice = (OutputRenderTarget2DArrayResource != nullptr) ? 0 : -1;
4080   Объявляет — FRenderTargetBinding RenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0, ArraySlice);
4081   Вызывает RenderMergedTexture_RenderThread::RenderMergedTexture(MergeTextureRenderInfos[0], GraphBuilder, RenderTargetBinding)
4084 Иначе
4086   Объявляет — const int32 NumChannels = GPixelFormats[RenderTargetFormat].NumComponents;
4087   Объявляет — const int32 NumChannelPackingOperations = FMath::DivideAndRoundUp<int32>(NumTargetLayers, NumChannels);
4088   Вызывает check(NumChannelPackingOperations > 0)
4089   Вызывает checkf((OutputRenderTarget2DArrayResource != nullptr) || (NumTargetLayers <= NumChannels), TEXT("Trying to merge %i weightmaps onto a 2D texture of %i channels only"), NumTargetLayers, NumChannels)
4090   Вызывает checkf(!bIsHeightmap, TEXT("We should only be able to merge multiple textures in the case of weightmaps"))
4091   Объявляет — FRDGTextureSRVRef DummyBlackTextureSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(GSystemTextures.GetBlackDummy(GraphBuilder)));
4094   Объявляет — FIntPoint OutputTextureSize(OutputTexture->Desc.GetSize().X, OutputTexture->Desc.GetSize().Y);
4095   Объявляет — FRDGTextureDesc SingleChannelTextureDesc = FRDGTextureDesc::Create2D(OutputTextureSize, PF_G8, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
4096   Объявляет — int32 TargetLayerIndex = 0;
4097   Объявляет — const int32 NumSlices = (OutputRenderTarget2DArrayResource != nullptr) ? OutputTexture->Desc.ArraySize : 1;
4098   Цикл — for (int32 SliceIndex = 0; SliceIndex < NumSlices; ++SliceIndex)
4100     Вызывает RDG_EVENT_SCOPE(GraphBuilder, "RenderMergedTexture Slice %d", SliceIndex)
4103     Объявляет — const int32 NumEffectiveChannels = FMath::Min(NumChannels, (NumTargetLayers - SliceIndex * NumChannels));
4104     Вызывает check((NumEffectiveChannels >= 0) && (NumEffectiveChannels <= NumChannels))
4105     Объявляет — TArray<FRDGTextureRef, TInlineAllocator<4>> SingleChannelTextures;
4108     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumEffectiveChannels; ++ChannelIndex)
4110       Объявляет — FRDGTextureRef& SingleChannelTexture = SingleChannelTextures.Add_GetRef(GraphBuilder.CreateTexture(SingleChannelTextureDesc, TEXT("LandscapeMergedTextureTargetLayer")));
4111       Объявляет — FRenderTargetBinding SingleChannelRenderTargetBinding(SingleChannelTexture, ERenderTargetLoadAction::ENoAction);
4112       Вызывает RenderMergedTexture_RenderThread::RenderMergedTexture(MergeTextureRenderInfos[TargetLayerIndex], GraphBuilder, SingleChannelRenderTargetBinding)
4114       Операция — ++TargetLayerIndex
4115       Вызывает check(TargetLayerIndex <= NumTargetLayers)
4120     Объявляет — FLandscapePackRGBAChannelsPS::FParameters* PackRGBAChannelsParams = GraphBuilder.AllocParameters<FLandscapePackRGBAChannelsPS::FParameters>();
4121     Записывает в PackRGBAChannelsParams->InNumChannels значение NumEffectiveChannels
4122     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 4; ++ChannelIndex)
4124       Записывает в PackRGBAChannelsParams->InSourceTextures[ChannelIndex] значение (ChannelIndex < NumEffectiveChannels) ? GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SingleChannelTextures[ChannelIndex])) : DummyBlackTextureSRV
4126     Объявляет — const int16 ArraySlice = (OutputRenderTarget2DArrayResource != nullptr) ? SliceIndex : -1;
4128     Если ((OutputRenderTarget2DArrayResource == nullptr) || EnumHasAnyFlags(OutputTexture->Desc.Flags, TexCreate_TargetArraySlicesIndependently))
4130       Объявляет — FRenderTargetBinding RenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0, ArraySlice);
4131       Записывает в PackRGBAChannelsParams->RenderTargets[0] значение RenderTargetBinding
4132       Вызывает FLandscapePackRGBAChannelsPS::PackRGBAChannels(GraphBuilder, PackRGBAChannelsParams, FIntRect(FIntPoint::ZeroValue, OutputTextureSize))
4134     Иначе
4137       Объявляет — FRDGTextureDesc IntermediateRenderTargetDesc = FRDGTextureDesc::Create2D(OutputTextureSize, OutputTexture->Desc.Format, FClearValueBinding::Black, TexCreate_RenderTargetable);
4138       Объявляет — FRDGTextureRef IntermediateRenderTarget = GraphBuilder.CreateTexture(IntermediateRenderTargetDesc, TEXT("PackedRGBASlice"));
4139       Объявляет — FRenderTargetBinding RenderTargetBinding(IntermediateRenderTarget, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0, /*InArraySlice = */-1);
4140       Записывает в PackRGBAChannelsParams->RenderTargets[0] значение RenderTargetBinding
4141       Вызывает FLandscapePackRGBAChannelsPS::PackRGBAChannels(GraphBuilder, PackRGBAChannelsParams, FIntRect(FIntPoint::ZeroValue, OutputTextureSize))
4143       Объявляет — FRHICopyTextureInfo CopyTextureInfo;
4144       Записывает в CopyTextureInfo.DestSliceIndex значение ArraySlice
4145       Вызывает AddCopyTexturePass(GraphBuilder, IntermediateRenderTarget, OutputTexture, CopyTextureInfo)
4151 Вызывает GraphBuilder.Execute()
```

<a id="sym-1451643"></a>

## ALandscape::RenderHeightmap

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4157 · function

```
bool ALandscape::RenderHeightmap(FTransform InRenderAreaWorldTransform,FBox2D InRenderAreaExtents,UTextureRenderTarget2D * OutRenderTarget)
```

Возвращает результат RenderMergedTextureInternal с аргументами InRenderAreaWorldTransform, InRenderAreaExtents, /*InWeightmapLayerNames = */{}, OutRenderTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4157–4160

```
4159 Возвращает RenderMergedTextureInternal(InRenderAreaWorldTransform, InRenderAreaExtents, /*InWeightmapLayerNames = */{}, OutRenderTarget)
```

<a id="sym-1451644"></a>

## ALandscape::RenderWeightmap

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4162 · function

```
bool ALandscape::RenderWeightmap(FTransform InRenderAreaWorldTransform,FBox2D InRenderAreaExtents,FName InWeightmapLayerName,UTextureRenderTarget2D * OutRenderTarget)
```

Возвращает результат RenderMergedTextureInternal с аргументами InRenderAreaWorldTransform, InRenderAreaExtents, /*InWeightmapLayerNames = */{ InWeightmapLayerName }, OutRenderTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4162–4165

```
4164 Возвращает RenderMergedTextureInternal(InRenderAreaWorldTransform, InRenderAreaExtents, /*InWeightmapLayerNames = */{ InWeightmapLayerName }, OutRenderTarget)
```

<a id="sym-1451645"></a>

## ALandscape::RenderWeightmaps

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4167 · function

```
bool ALandscape::RenderWeightmaps(FTransform InRenderAreaWorldTransform,FBox2D InRenderAreaExtents,const TArray<FName> & InWeightmapLayerNames,UTextureRenderTarget * OutRenderTarget)
```

Возвращает результат RenderMergedTextureInternal с аргументами InRenderAreaWorldTransform, InRenderAreaExtents, InWeightmapLayerNames, OutRenderTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4167–4170

```
4169 Возвращает RenderMergedTextureInternal(InRenderAreaWorldTransform, InRenderAreaExtents, InWeightmapLayerNames, OutRenderTarget)
```

<a id="sym-1451646"></a>

## ALandscape::GetCompleteBounds

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4174 · function

```
FBox ALandscape::GetCompleteBounds() const
```

AST · строки 4174–4184

```
4176 Если (GetLandscapeInfo())
4178   Возвращает GetLandscapeInfo()->GetCompleteBounds()
4180 Иначе
4182   Возвращает FBox(EForceInit::ForceInit)
```

<a id="sym-1451647"></a>

## ALandscape::SetUseGeneratedLandscapeSplineMeshesActors

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4186 · function

```
void ALandscape::SetUseGeneratedLandscapeSplineMeshesActors(bool bInEnabled)
```

Выполняет присваивание bUseGeneratedLandscapeSplineMeshesActors из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4186–4189

```
4188 Записывает в bUseGeneratedLandscapeSplineMeshesActors значение bInEnabled
```

<a id="sym-1451648"></a>

## ALandscape::GetUseGeneratedLandscapeSplineMeshesActors

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4191 · function

```
bool ALandscape::GetUseGeneratedLandscapeSplineMeshesActors() const
```

AST · строки 4191–4194

```
4193 Возвращает bUseGeneratedLandscapeSplineMeshesActors
```

<a id="sym-1451649"></a>

## ALandscape::EnableNaniteSkirts

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4196 · function

```
void ALandscape::EnableNaniteSkirts(bool bInEnable,float InSkirtDepth,bool bInShouldDirtyPackage)
```

AST · строки 4196–4220

```
4198 Объявляет — FProperty* bNaniteSkirtEnabledProperty = StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ALandscapeProxy, bNaniteSkirtEnabled));
4199 Объявляет — FProperty* NaniteSkirtDepthProperty = StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ALandscapeProxy, NaniteSkirtDepth));
4200 Вызывает check(bNaniteSkirtEnabledProperty && NaniteSkirtDepthProperty)
4203 Если (bNaniteSkirtEnabled != bInEnable)
4205   Вызывает Modify(bInShouldDirtyPackage)
4206   Записывает в bNaniteSkirtEnabled значение bInEnable
4208   Объявляет — FPropertyChangedEvent PropertyChangedEvent(bNaniteSkirtEnabledProperty);
4209   Вызывает PostEditChangeProperty(PropertyChangedEvent)
4212 Если (NaniteSkirtDepth != InSkirtDepth)
4214   Вызывает Modify(bInShouldDirtyPackage)
4215   Записывает в NaniteSkirtDepth значение InSkirtDepth
4217   Объявляет — FPropertyChangedEvent PropertyChangedEvent(NaniteSkirtDepthProperty);
4218   Вызывает PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1451650"></a>

## ALandscape::SetDisableRuntimeGrassMapGeneration

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4222 · function

```
void ALandscape::SetDisableRuntimeGrassMapGeneration(bool bInDisableRuntimeGrassMapGeneration)
```

AST · строки 4222–4233

```
4224 Записывает в bDisableRuntimeGrassMapGeneration значение bInDisableRuntimeGrassMapGeneration
4225 Если (ULandscapeInfo* LandscapeInfo = GetLandscapeInfo())
4227   Вызывает LandscapeInfo->ForEachLandscapeProxy([bInDisableRuntimeGrassMapGeneration](ALandscapeProxy* Proxy) -> bool { Proxy->SetDisableRuntimeGrassMapGenerationProxyOnly(bInDisableRuntimeGrassMapGeneration); return true; })
```

<a id="sym-1451651"></a>

## ALandscape::SetDisableRuntimeGrassMapGeneration::__anone42aeb981202

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4228 · function

```
bool ALandscape::SetDisableRuntimeGrassMapGeneration::__anone42aeb981202(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 4228–4231

```
4227 Захват лямбды — [bInDisableRuntimeGrassMapGeneration]
4229 Вызывает Proxy->SetDisableRuntimeGrassMapGenerationProxyOnly(bInDisableRuntimeGrassMapGeneration)
4230 Возвращает true
```

<a id="sym-1451652"></a>

## ALandscapeProxy::OnFeatureLevelChanged

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4235 · function

```
void ALandscapeProxy::OnFeatureLevelChanged(ERHIFeatureLevel::Type NewFeatureLevel)
```

AST · строки 4235–4253

```
4237 Вызывает FlushGrassComponents(nullptr, /*bFlushGrassMaps=*/ false)
4239 Вызывает UpdateAllComponentMaterialInstances()
4241 Если (NewFeatureLevel == ERHIFeatureLevel::ES3_1)
4243   Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
4245     Если (Component != nullptr)
4247       Вызывает Component->CheckGenerateMobilePlatformData(/*bIsCooking = */ false, /*TargetPlatform = */ nullptr)
4252 Вызывает UpdateRenderingMethod()
```

<a id="sym-1451653"></a>

## ALandscapeProxy::BeginCacheForCookedPlatformData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4255 · function

```
void ALandscapeProxy::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 4255–4259

```
4257 Вызывает InstallOrUpdateTextureUserDatas(TargetPlatform)
4258 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
```

<a id="sym-1451654"></a>

## ALandscapeProxy::OnCookEvent

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4261 · function

```
void ALandscapeProxy::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

AST · строки 4261–4271

```
4263 Объявляет — using namespace UE::Cook;
4264 Вызывает Super::OnCookEvent(CookEvent, CookContext)
4266 Если (CookEvent == ECookEvent::PlatformCookDependencies && CookContext.IsCooking())
4268   Вызывает CookContext.AddLoadBuildDependency(FCookDependency::ConsoleVariable(FStringView(CVarLandscapeHeightmapCompressionModeName), CookContext.GetTargetPlatform(), /*bFallbackToNonPlatform*/true))
4269   Вызывает CookContext.AddLoadBuildDependency(FCookDependency::ConsoleVariable(FStringView(CVarLandscapeHeightmapCompressionMipThresholdName), CookContext.GetTargetPlatform(), /*bFallbackToNonPlatform*/true))
```

<a id="sym-1451655"></a>

## ALandscapeProxy::PreSave

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4276 · function

```
void ALandscapeProxy::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 4276–4392

```
4278 Вызывает Super::PreSave(ObjectSaveContext)
4280 Ветка препроцессора — #if WITH_EDITOR
4281   Если (!ObjectSaveContext.IsProceduralSave())
4283     Объявляет — ALandscape* Landscape = GetLandscapeActor();
4284     Если (Landscape)
4286       Вызывает check(ObjectSaveContext.IsFirstConcurrentSave())
4287       Вызывает Landscape->FlushLayerContentThisFrame()
4297     Вызывает BuildGrassMaps()
4299     Объявляет — int32 ValidGrassCount = 0;
4300     Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
4302       Если (Component->GrassData->HasValidData())
4304         Операция — ValidGrassCount++
4308     Вызывает UE_LOGF(LogGrass, Verbose, "PRESAVE: landscape %ls has %d / %d valid grass components (UseRuntimeGeneration %d Disable %d)", *GetName(), ValidGrassCount, LandscapeComponents.Num(), GGrassMapUseRuntimeGeneration, bDisableRuntimeGrassMapGeneration)
4313   Если (!ObjectSaveContext.IsFromAutoSave())
4315     Если (ULandscapeInfo* LandscapeInfo = GetLandscapeInfo())
4317       Вызывает LandscapeInfo->UpdateNanite(ObjectSaveContext.GetTargetPlatform())
4321   Если (ALandscape* Landscape = GetLandscapeActor())
4323     Перебор — for (ULandscapeComponent* LandscapeComponent : LandscapeComponents)
4325       Вызывает Landscape->ClearDirtyData(LandscapeComponent)
4328       Вызывает LandscapeComponent->ForEachLayer([&](const FGuid& LayerGuid, FLandscapeLayerComponentData& LayerData) { if (const ULandscapeEditLayerBase* EditLayer = Landscape->GetEditLayerConst(LayerGuid)) { LayerData.DebugName = EditLayer->GetName(); } })
4336     Вызывает UpdateRenderingMethod()
4339   Перебор — for (ULandscapeComponent* LandscapeComponent : LandscapeComponents)
4341     Если (LandscapeComponent->CanUpdatePhysicalMaterial() && LandscapeComponent->PhysicalMaterialTask.IsValid())
4343       Вызывает UE_LOGF(LogLandscape, Display, "Completing landscape physical material before saving.  %ls", *LandscapeComponent->GetFullName())
4344       Если (LandscapeComponent->PhysicalMaterialTask.IsInProgress())
4346         Вызывает LandscapeComponent->PhysicalMaterialTask.Flush()
4349       Если (LandscapeComponent->PhysicalMaterialTask.IsComplete())
4352         Вызывает LandscapeComponent->UpdatePhysicalMaterialTasks()
4354       Иначе
4356         Вызывает UE_LOGF(LogLandscape, Error, "Landscape physical material failed to complete before saving. That could be due to the landscape material failing to compile on this component (%ls)", *LandscapeComponent->GetFullName())
4361     Объявляет — FBox OldCachedLocalBox = LandscapeComponent->CachedLocalBox;
4362     Если (LandscapeComponent->UpdateCachedBounds(/* bInApproximateBounds= */ false))
4366       Объявляет — bool bOldBoxIsConservative = LandscapeComponent->CachedLocalBox.IsInsideOrOn(OldCachedLocalBox);
4367       Если (bOldBoxIsConservative)
4369         Вызывает UE_LOGF(LogLandscape, Display, "The component %ls had non-optimal bounds.  The bounds have been recalculated (old CachedLocalBox: %ls, new CachedLocalBox: %ls)", *LandscapeComponent->GetPathName(), *OldCachedLocalBox.ToString(), *LandscapeComponent->CachedLocalBox.ToString())
4371       Иначе
4373         Вызывает UE_LOGF(LogLandscape, Display, "The component %ls had incorrect bounds.  The bounds have been recalculated (old CachedLocalBox: %ls, new CachedLocalBox: %ls)", *LandscapeComponent->GetPathName(), *OldCachedLocalBox.ToString(), *LandscapeComponent->CachedLocalBox.ToString())
4375       Вызывает check(LandscapeComponent->CachedLocalBox.GetVolume() > 0.0)
4379   Если (LandscapeGuid.IsValid())
4381     Если (ULandscapeInfo* LandscapeInfo = GetLandscapeInfo())
4383       Вызывает LandscapeInfo->OnModifiedPackageSaved(GetPackage())
4387   Если (ObjectSaveContext.IsCooking())
4389     Вызывает InstallOrUpdateTextureUserDatas(ObjectSaveContext.GetTargetPlatform())
```

<a id="sym-1451656"></a>

## ALandscapeProxy::PreSave::__anone42aeb981302

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4329 · function

```
ALandscapeProxy::PreSave::__anone42aeb981302(const FGuid& LayerGuid, FLandscapeLayerComponentData& LayerData)
```

Лямбда AST · строки 4329–4334

```
4328 Захват лямбды — [&]
4330 Если (const ULandscapeEditLayerBase* EditLayer = Landscape->GetEditLayerConst(LayerGuid))
4332   Записывает в LayerData.DebugName значение EditLayer->GetName()
```

<a id="sym-1451657"></a>

## ALandscapeProxy::Serialize

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4394 · function

```
void ALandscapeProxy::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 4394–4445

```
4396 Объявляет — FGuid InstanceLandscapeGuid = this->LandscapeGuid;
4397 Если (Ar.IsSaving() && Ar.IsPersistent())
4401   Если ((LandscapeGuid != OriginalLandscapeGuid) && OriginalLandscapeGuid.IsValid())
4403     Записывает в this->LandscapeGuid значение this->OriginalLandscapeGuid
4407 Вызывает Super::Serialize(Ar)
4409 Вызывает Ar.UsingCustomVersion(FLandscapeCustomVersion::GUID)
4410 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
4411 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
4412 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
4414 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4415   Если (Ar.IsLoading() && Ar.CustomVer(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::MigrateOldPropertiesToNewRenderingProperties)
4417     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (LODDistanceFactor_DEPRECATED > 0)
4420     Объявляет — const float LOD0LinearDistributionSettingMigrationTable[11] = { 1.75f, 1.75f, 1.75f, 1.75f, 1.75f, 1.68f, 1.55f, 1.4f, 1.25f, 1.25f, 1.25f };
4421     Объявляет — const float LODDLinearDistributionSettingMigrationTable[11] = { 2.0f, 2.0f, 2.0f, 1.65f, 1.35f, 1.25f, 1.25f, 1.25f, 1.25f, 1.25f, 1.25f };
4422     Объявляет — const float LOD0SquareRootDistributionSettingMigrationTable[11] = { 1.75f, 1.6f, 1.25f, 1.25f, 1.25f, 1.25f, 1.25f, 1.25f, 1.25f, 1.25f, 1.25f };
4423     Объявляет — const float LODDSquareRootDistributionSettingMigrationTable[11] = { 2.0f, 1.8f, 1.55f, 1.3f, 1.25f, 1.25f, 1.25f, 1.25f, 1.25f, 1.25f, 1.25f };
4425     Если (LODFalloff_DEPRECATED == ELandscapeLODFalloff::Type::Linear)
4427       Записывает в LOD0DistributionSetting значение LOD0LinearDistributionSettingMigrationTable[FMath::RoundToInt(LODDistanceFactor_DEPRECATED)]
4428       Записывает в LODDistributionSetting значение LODDLinearDistributionSettingMigrationTable[FMath::RoundToInt(LODDistanceFactor_DEPRECATED)]
4430     Иначе
4430       Если (LODFalloff_DEPRECATED == ELandscapeLODFalloff::Type::SquareRoot)
4432         Записывает в LOD0DistributionSetting значение LOD0SquareRootDistributionSettingMigrationTable[FMath::RoundToInt(LODDistanceFactor_DEPRECATED)]
4433         Записывает в LODDistributionSetting значение LODDSquareRootDistributionSettingMigrationTable[FMath::RoundToInt(LODDistanceFactor_DEPRECATED)]
4436     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
4440 Если (Ar.IsSaving() && Ar.IsPersistent())
4443   Записывает в this->LandscapeGuid значение InstanceLandscapeGuid
```

<a id="sym-1451658"></a>

## ALandscapeProxy::AddReferencedObjects

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4447 · function

```
void ALandscapeProxy::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 4447–4456

```
4449 Объявляет — ALandscapeProxy* This = CastChecked<ALandscapeProxy>(InThis);
4451 Вызывает Super::AddReferencedObjects(InThis, Collector)
4453 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4454   Вызывает Collector.AddReferencedObjects(This->MaterialInstanceConstantMap, This)
```

<a id="sym-1451659"></a>

## FLandscapeInfoLayerSettings::GetLayerName

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4460 · function

```
FName FLandscapeInfoLayerSettings::GetLayerName() const
```

AST · строки 4460–4465

```
4462 Вызывает checkSlow(LayerInfoObj == nullptr || LayerInfoObj->GetLayerName() == LayerName)
4464 Возвращает LayerName
```

<a id="sym-1451660"></a>

## FLandscapeInfoLayerSettings::GetTargetLayerSettings

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4467 · function

```
const FLandscapeTargetLayerSettings & FLandscapeInfoLayerSettings::GetTargetLayerSettings() const
```

Границы Ctags · строки 4467–4473

```
4469 Вызывает check(LayerInfoObj)
4471 Объявляет — ULandscapeInfo* LandscapeInfo = Owner->GetLandscapeInfo();
4472 Возвращает LandscapeInfo->GetTargetLayerSettings(LayerInfoObj)
```

<a id="sym-1451661"></a>

## ULandscapeInfo::GetTargetLayerSettings

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4475 · function

```
const FLandscapeTargetLayerSettings & ULandscapeInfo::GetTargetLayerSettings(ULandscapeLayerInfoObject * LayerInfo) const
```

Границы Ctags · строки 4475–4488

```
4477 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
4478 Объявляет — const FName* LayerName = Proxy->GetTargetLayers().FindKey(FLandscapeTargetLayerSettings(LayerInfo));
4479 Если (LayerName)
4481   Возвращает *Proxy->GetTargetLayers().Find(*LayerName)
4483 Иначе
4485   Объявляет — const static FLandscapeTargetLayerSettings EmptyLayerSettings;
4486   Возвращает EmptyLayerSettings
```

<a id="sym-1451662"></a>

## ULandscapeInfo::CreateTargetLayerSettingsFor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4490 · function

```
void ULandscapeInfo::CreateTargetLayerSettingsFor(ULandscapeLayerInfoObject * LayerInfo)
```

AST · строки 4490–4505

```
4492 Вызывает ForEachLandscapeProxy([LayerInfo](ALandscapeProxy* Proxy) { if (Proxy->HasTargetLayer(LayerInfo->GetLayerName())) { Proxy->UpdateTargetLayer(LayerInfo->GetLayerName(), FLandscapeTargetLayerSettings(LayerInfo)); } else { Proxy->AddTargetLayer(LayerInfo->GetLayerName(), FLandscapeTargetLayerSettings(LayerInfo)); } return true; })
```

<a id="sym-1451663"></a>

## ULandscapeInfo::CreateTargetLayerSettingsFor::__anone42aeb981402

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4493 · function

```
ULandscapeInfo::CreateTargetLayerSettingsFor::__anone42aeb981402(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 4493–4504

```
4492 Захват лямбды — [LayerInfo]
4494 Если (Proxy->HasTargetLayer(LayerInfo->GetLayerName()))
4496   Вызывает Proxy->UpdateTargetLayer(LayerInfo->GetLayerName(), FLandscapeTargetLayerSettings(LayerInfo))
4498 Иначе
4500   Вызывает Proxy->AddTargetLayer(LayerInfo->GetLayerName(), FLandscapeTargetLayerSettings(LayerInfo))
4503 Возвращает true
```

<a id="sym-1451664"></a>

## ULandscapeInfo::GetLayerInfoByName

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4507 · function

```
ULandscapeLayerInfoObject * ULandscapeInfo::GetLayerInfoByName(FName LayerName,ALandscapeProxy * Owner) const
```

AST · строки 4507–4519

```
4509 Объявляет — ULandscapeLayerInfoObject* LayerInfo = nullptr;
4510 Цикл — for (int32 j = 0; j < Layers.Num(); j++)
4512   Если (Layers[j].LayerInfoObj && Layers[j].LayerInfoObj->GetLayerName() == LayerName && (Owner == nullptr || Layers[j].Owner == Owner))
4515     Записывает в LayerInfo значение Layers[j].LayerInfoObj
4518 Возвращает LayerInfo
```

<a id="sym-1451665"></a>

## ULandscapeInfo::GetLayerInfoIndex

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4521 · function

```
int32 ULandscapeInfo::GetLayerInfoIndex(ULandscapeLayerInfoObject * LayerInfo,ALandscapeProxy * Owner) const
```

AST · строки 4521–4533

```
4523 Цикл — for (int32 j = 0; j < Layers.Num(); j++)
4525   Если (Layers[j].LayerInfoObj && Layers[j].LayerInfoObj == LayerInfo && (Owner == nullptr || Layers[j].Owner == Owner))
4528     Возвращает j
4532 Возвращает INDEX_NONE
```

<a id="sym-1451666"></a>

## ULandscapeInfo::GetLayerInfoIndex

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4535 · function

```
int32 ULandscapeInfo::GetLayerInfoIndex(FName LayerName,ALandscapeProxy * Owner) const
```

AST · строки 4535–4547

```
4537 Цикл — for (int32 j = 0; j < Layers.Num(); j++)
4539   Если (Layers[j].GetLayerName() == LayerName && (Owner == nullptr || Layers[j].Owner == Owner))
4542     Возвращает j
4546 Возвращает INDEX_NONE
```

<a id="sym-1451667"></a>

## ULandscapeInfo::UpdateLayerInfoMapInternal

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4550 · function

```
bool ULandscapeInfo::UpdateLayerInfoMapInternal(ALandscapeProxy * Proxy)
```

AST · строки 4550–4622

```
4552 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeInfo::UpdateLayerInfoMapInternal)
4554 Объявляет — bool bLayerInfoMapChanged = false;
4555 Если ( !LandscapeActor.IsValid())
4557   Возвращает false
4561 Если (GIsEditor && Proxy && !Proxy->TargetLayersForFixup.IsEmpty())
4564   Перебор — for (const auto& It : Proxy->TargetLayersForFixup)
4566     Объявляет — FName LayerName = It.Key;
4567     Объявляет — ULandscapeLayerInfoObject* LayerInfo = It.Value;
4568     Вызывает check(LayerName.IsValid())
4570     Объявляет — const FLandscapeTargetLayerSettings* LayerSettingsInLandscapeActor = LandscapeActor->GetTargetLayers().Find(LayerName);
4572     Если (LayerSettingsInLandscapeActor == nullptr)
4575       Вызывает MarkObjectDirty(/*InObject = */LandscapeActor.Get(), /*bInForceResave = */true)
4577       Вызывает LandscapeActor->AddTargetLayer(LayerName, FLandscapeTargetLayerSettings(LayerInfo), false)
4578       Записывает в bLayerInfoMapChanged значение true
4581     Иначе
4581       Если ((LayerInfo != nullptr) && (LayerSettingsInLandscapeActor->LayerInfoObj == nullptr))
4584         Вызывает MarkObjectDirty(/*InObject = */LandscapeActor.Get(), /*bInForceResave = */true)
4586         Вызывает LandscapeActor->UpdateTargetLayer(LayerName, FLandscapeTargetLayerSettings(LayerInfo), false)
4587         Записывает в bLayerInfoMapChanged значение true
4591   Вызывает Proxy->TargetLayersForFixup.Empty()
4595 Объявляет — TArray<FLandscapeInfoLayerSettings> PreviousLayers;
4596 Вызывает Swap(Layers, PreviousLayers)
4598 Перебор — for (const TTuple<FName, FLandscapeTargetLayerSettings>& TargetLayer : LandscapeActor->GetTargetLayers())
4600   Объявляет — FLandscapeInfoLayerSettings InfoLayerSettings (TargetLayer.Key, LandscapeActor.Get());
4601   Записывает в InfoLayerSettings.LayerInfoObj значение TargetLayer.Value.LayerInfoObj
4602   Если (const FLandscapeInfoLayerSettings* PreviousLayer = Algo::FindBy(PreviousLayers, TargetLayer.Key, &FLandscapeInfoLayerSettings::LayerName))
4604     Записывает в InfoLayerSettings.ThumbnailMIC значение PreviousLayer->ThumbnailMIC
4607   Вызывает Layers.Add(InfoLayerSettings)
4611 Если (ALandscapeProxy::VisibilityLayer != nullptr)
4613   Объявляет — int32 LayerInfoIndex = GetLayerInfoIndex(ALandscapeProxy::VisibilityLayer->GetLayerName());
4615   Если ((LayerInfoIndex != INDEX_NONE) && (Layers[LayerInfoIndex].LayerInfoObj == nullptr))
4617     Записывает в Layers[LayerInfoIndex].LayerInfoObj значение ALandscapeProxy::VisibilityLayer
4621 Возвращает bLayerInfoMapChanged
```

<a id="sym-1451668"></a>

## ULandscapeInfo::UpdateLayerInfoMap

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4624 · function

```
bool ULandscapeInfo::UpdateLayerInfoMap(ALandscapeProxy * Proxy,bool bInvalidate)
```

AST · строки 4624–4638

```
4626 Объявляет — bool bLayerInfoMapChanged = UpdateLayerInfoMapInternal(Proxy);
4628 Если (GIsEditor)
4630   Объявляет — ALandscape* Landscape = LandscapeActor.Get();
4631   Если (Landscape && !Landscape->IsTemplate())
4633     Вызывает Landscape->RequestLayersInitialization(/*bInRequestContentUpdate*/false, /*bInForceLayerResourceReset*/false)
4636 Возвращает bLayerInfoMapChanged
```

<a id="sym-1451669"></a>

## ChangeLandscapeGuidIfObjectIsInstanced

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4646 · function

```
void ChangeLandscapeGuidIfObjectIsInstanced(FGuid & InOutGuid,UObject * InObject)
```

AST · строки 4646–4687

```
4649 Если (InObject->IsTemplate())
4651   Завершает вызов без значения
4654 Объявляет — UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(InObject);
4656 Ветка препроцессора — #if WITH_EDITOR
4659   Если (!WorldPartition)
4661     Если (UActorContainer* Container = InObject->GetTypedOuter<UActorContainer>())
4663       Записывает в WorldPartition значение FWorldPartitionHelpers::GetWorldPartition(Container->RuntimeLevel.Get())
4668 Объявляет — UWorld* OuterWorld = WorldPartition ? WorldPartition->GetTypedOuter<UWorld>() : InObject->GetTypedOuter<UWorld>();
4672 Если (OuterWorld && OuterWorld->IsInstanced())
4674   Объявляет — FArchiveMD5 Ar;
4675   Объявляет — FGuid OldLandscapeGuid = InOutGuid;
4676   Операция — Ar << OldLandscapeGuid
4678   Объявляет — UPackage* OuterWorldPackage = OuterWorld->GetPackage();
4679   Если (ensure(OuterWorldPackage))
4681     Объявляет — FName PackageName = OuterWorldPackage->GetFName();
4682     Операция — Ar << PackageName
4685   Записывает в InOutGuid значение Ar.GetGuidFromHash()
```

<a id="sym-1451670"></a>

## ALandscapeProxy::PostLoadFixupLandscapeGuidsIfInstanced

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4689 · function

```
void ALandscapeProxy::PostLoadFixupLandscapeGuidsIfInstanced()
```

AST · строки 4689–4696

```
4692 Вызывает check(!OriginalLandscapeGuid.IsValid() || (OriginalLandscapeGuid == LandscapeGuid))
4693 Записывает в OriginalLandscapeGuid значение this->LandscapeGuid
4695 Вызывает ChangeLandscapeGuidIfObjectIsInstanced(this->LandscapeGuid, this)
```

<a id="sym-1451671"></a>

## ALandscapeProxy::PostLoad

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4698 · function

```
void ALandscapeProxy::PostLoad()
```

AST с фрагментами · строки 4698–5063

```
4700 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ALandscapeProxy::PostLoad)
4703 Ветка препроцессора — #if WITH_EDITOR
4706   Если (GetRootComponent() == nullptr)
4708     Объявляет — TInlineComponentArray<USceneComponent*> SceneComponents;
4709     Вызывает GetComponents<USceneComponent>(SceneComponents, /*bIncludeFromChildActors = */false)
4710     Объявляет — UClass* SceneComponentClass = USceneComponent::StaticClass();
4711     Если (USceneComponent** RootComponentCandidate = Algo::FindByPredicate(SceneComponents, [SceneComponentClass](USceneComponent* InComponent) { return (InComponent->GetClass() == SceneComponentClass); }))
4713       Вызывает SetRootComponent(*RootComponentCandidate)
4715     Иначе
4717       Вызывает UE_LOGF(LogLandscape, Error, "Unable to retrieve a root component for landscape proxy %ls. The landscape will not work properly.", *GetFullName())
4722   Записывает в bHasEditLayersOnLoad значение !LandscapeComponents.IsEmpty() && (LandscapeComponents[0] != nullptr) && LandscapeComponents[0]->HasLayersData()
4725 Вызывает Super::PostLoad()
4727 Вызывает PostLoadFixupLandscapeGuidsIfInstanced()
4729 Ветка препроцессора — #if WITH_EDITOR
4734   Объявляет — const FName VisibilityLayerName = (ALandscapeProxy::VisibilityLayer != nullptr) ? ALandscapeProxy::VisibilityLayer->GetLayerName() : FName();
4735   Если (!IsTemplate() && !VisibilityLayerName.IsNone() && !HasTargetLayer(VisibilityLayerName))
4737     Вызывает AddTargetLayer(VisibilityLayerName, FLandscapeTargetLayerSettings(), /*bPostEditChange =*/false)
4740   Вызывает FixupOverriddenSharedProperties()
4742   Объявляет — ALandscape* LandscapeActor = GetLandscapeActor();
4745   Если ((GetLandscapeInfo() != nullptr) && (LandscapeActor != nullptr) && (LandscapeActor != this))
4747     Объявляет — const bool bMapCheck = true;
4748     Вызывает FixupSharedData(LandscapeActor, bMapCheck, false /*bInExecutePostEditChangeProperty*/)
4753 Если (ComponentSizeQuads == 0 && LandscapeComponents.Num() > 0)
4755   Объявляет — ULandscapeComponent* Comp = LandscapeComponents[0];
4756   Если (Comp)
4758     Записывает в ComponentSizeQuads значение Comp->ComponentSizeQuads
4759     Записывает в SubsectionSizeQuads значение Comp->SubsectionSizeQuads
4760     Записывает в NumSubsections значение Comp->NumSubsections
4764 Если (IsTemplate() == false)
4766   Вызывает BodyInstance.FixupData(this)
4769 Перебор — for (ULandscapeComponent* Comp : LandscapeComponents)
4771   Если (Comp == nullptr)
4773     Переходит к следующей итерации — continue;
4776   Вызывает UE_LOGF(LogGrass, Verbose, "POSTLOAD: component %ls on landscape %ls UseRuntimeGeneration %d Disable: %d data: %d", *Comp->GetName(), *GetName(), GGrassMapUseRuntimeGeneration, bDisableRuntimeGrassMapGeneration, Comp->GrassData->NumElements)
4781   Ветка препроцессора — #if !WITH_EDITOR
4783     Если (GGrassMapUseRuntimeGeneration && !bDisableRuntimeGrassMapGeneration)
4785       Если (Comp->GrassData->HasData())
4787         Вызывает UE_LOGF(LogGrass, Warning, "grass.GrassMap.UseRuntimeGeneration is enabled, but component %ls on landscape %ls has unnecessary grass data saved.  Ensure grass.GrassMap.UseRuntimeGeneration is enabled at cook time to reduce cooked data size.", *Comp->GetName(), *GetName())
4792         Записывает в Comp->GrassData значение MakeShared<FLandscapeComponentGrassData>()
4798 Ветка препроцессора — #if WITH_EDITOR
4799   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!LandscapeMaterialsOverride_DEPRECATED.IsEmpty())
4802   Вызывает PerLODOverrideMaterials.Reserve(LandscapeMaterialsOverride_DEPRECATED.Num())
4803   Перебор — for (const FLandscapeProxyMaterialOverride& LocalMaterialOverride : LandscapeMaterialsOverride_DEPRECATED)
4805     Вызывает PerLODOverrideMaterials.Add({ LocalMaterialOverride.LODIndex.Default, LocalMaterialOverride.Material })
4807   Вызывает LandscapeMaterialsOverride_DEPRECATED.Reset()
4810   Если (!EditorLayerSettings_DEPRECATED.IsEmpty())
4814     Вызывает TargetLayersForFixup.Reserve(EditorLayerSettings_DEPRECATED.Num())
4815     Перебор — for (const FLandscapeEditorLayerSettings& EditorLayerSetting : EditorLayerSettings_DEPRECATED)
4817       Если (EditorLayerSetting.LayerInfoObj != nullptr)
4819         Вызывает TargetLayersForFixup.Add(EditorLayerSetting.LayerInfoObj->GetLayerName(), EditorLayerSetting.LayerInfoObj)
4822     Вызывает EditorLayerSettings_DEPRECATED.Reset()
4824   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const int32 LinkerVersion = GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID);
4832   Если (LinkerVersion < FFortniteMainBranchObjectVersion::FixupLandscapeTargetLayersInLandscapeActor)
4836     Объявляет — TMap<FName, ULandscapeLayerInfoObject*> LayerInfosFromAllocations = RetrieveTargetLayerInfosFromAllocations();
4837     Перебор — for (const auto& It : LayerInfosFromAllocations)
4839       Объявляет — FName LayerName = It.Key;
4840       Объявляет — ULandscapeLayerInfoObject* LayerInfo = It.Value;
4841       Объявляет — TObjectPtr<ULandscapeLayerInfoObject>* LayerInfoInFixupMap = TargetLayersForFixup.Find(LayerName);
4843       Если (LayerInfoInFixupMap == nullptr)
4845         Вызывает TargetLayersForFixup.Add(LayerName, LayerInfo)
4848       Иначе
4848         Если (*LayerInfoInFixupMap == nullptr)
4850           Записывает в *LayerInfoInFixupMap значение LayerInfo
4857   Если (GIsEditor)
4860     Перебор — for (TObjectPtr<ULandscapeComponent>& LandscapeComponent : LandscapeComponents)
4862       Если (LandscapeComponent)
4864         Вызывает LandscapeComponent->ConditionalPostLoad()
4869     Перебор — for (TObjectPtr<ULandscapeHeightfieldCollisionComponent>& CollisionComponent : CollisionComponents)
4871       Если (CollisionComponent)
4873         Вызывает CollisionComponent->ConditionalPostLoad()
4877     Если ((GetLinker() && (GetLinker()->UEVer() < VER_UE4_LANDSCAPE_COMPONENT_LAZY_REFERENCES)) || LandscapeComponents.Num() != CollisionComponents.Num() || LandscapeComponents.ContainsByPredicate([](ULandscapeComponent* Comp) { return ((Comp != nullptr) && (Comp->GetCollisionComponent() == nullptr)); }) || CollisionComponents.ContainsByPredicate([](ULandscapeHeightfieldCollisionComponent* Comp) { return ((Comp != nullptr) && (Comp->GetRenderComponent() == nullptr)); }))
4883       Вызывает RecreateCollisionComponents()
4887   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (EditorCachedLayerInfos_DEPRECATED.Num() > 0)
4890   Цикл — for (int32 i = 0; i < EditorCachedLayerInfos_DEPRECATED.Num(); i++)
4892     Вызывает TargetLayers.Add(EditorCachedLayerInfos_DEPRECATED[i]->LayerName, FLandscapeTargetLayerSettings(EditorCachedLayerInfos_DEPRECATED[i]))
4894   Вызывает EditorCachedLayerInfos_DEPRECATED.Empty()
4896   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bool bFixedUpInvalidMaterialInstances = false;
4899   Перебор — for (ULandscapeComponent* Comp : LandscapeComponents)
4901     Если (Comp == nullptr)
4903       Переходит к следующей итерации — continue;
4907     Объявляет — UMaterialInstance* MaterialInstance = Comp->GetMaterialInstance(0, false);
4909     Если (MaterialInstance == nullptr)
4911       Переходит к следующей итерации — continue;
4914     Объявляет — UMaterialInstanceConstant* CombinationMaterialInstance = Cast<UMaterialInstanceConstant>(MaterialInstance->Parent);
4916     Если (!Comp->GetOutermost()->HasAnyPackageFlags(PKG_FilterEditorOnly) && (GIsEditor && FApp::CanEverRender()))
4918       Объявляет — UMaterial* BaseLandscapeMaterial = Comp->GetLandscapeMaterial()->GetMaterial();
4920       Если (MaterialInstance->GetMaterial() != BaseLandscapeMaterial)
4922         Вызывает Comp->UpdateMaterialInstances()
4923         Записывает в bFixedUpInvalidMaterialInstances значение true
4924         Переходит к следующей итерации — continue;
4927       Если (Comp->ValidateCombinationMaterial(CombinationMaterialInstance))
4929         Вызывает MaterialInstanceConstantMap.Add(*ULandscapeComponent::GetLayerAllocationKey(Comp->GetWeightmapLayerAllocations(), CombinationMaterialInstance->Parent), CombinationMaterialInstance)
4931       Иначе
4934         Вызывает Comp->UpdateMaterialInstances()
4935         Записывает в bFixedUpInvalidMaterialInstances значение true
4938     Иначе
4938       Если (CombinationMaterialInstance)
4941         Вызывает MaterialInstanceConstantMap.Add(*ULandscapeComponent::GetLayerAllocationKey(Comp->GetWeightmapLayerAllocations(), CombinationMaterialInstance->Parent), CombinationMaterialInstance)
4945   Если (bFixedUpInvalidMaterialInstances)
4947     Объявляет — FFormatNamedArguments Arguments;
4948     Вызывает Arguments.Add(TEXT("ProxyPackage"), FText::FromString(GetOutermost()->GetName()))
4949     Вызывает FMessageLog("MapCheck").Info() ->AddToken(FUObjectToken::Create(this, FText::FromString(GetActorNameOrLabel()))) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_FixedUpInvalidLandscapeMaterialInstances", "Fixed up invalid landscape material instances. Please re-save {ProxyPackage}."), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::FixedUpInvalidLandscapeMaterialInstances))
4956   Если (!IsNaniteMeshUpToDate() && !IsRunningCookCommandlet())
4958     Объявляет — auto CreateMapCheckMessage = [](FMessageLog& MessageLog) { if (CVarLandscapeSilenceMapCheckWarnings_Nanite->GetBool()) { return MessageLog.Info(); } return MessageLog.Warning(); };
4967     Объявляет — TWeakObjectPtr<ALandscapeProxy> WeakLandscapeProxy(this);
4969     Объявляет — FMessageLog MessageLog("MapCheck");
4970     Вызывает CreateMapCheckMessage(MessageLog) ->AddToken(FUObjectToken::Create(this, FText::FromString(GetActorNameOrLabel()))) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_LandscapeRebuildNanite", "Landscape Nanite is enabled but the saved mesh data is out of date. "))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_SaveFixedUpData", "Save Modified Landscapes"), LOCTEXT("MapCheck_SaveFixedUpData_Desc", "Saves the modified landscape proxy actors"), FOnActionTokenExecuted::CreateLambda([WeakLandscapeProxy]() { if (!WeakLandscapeProxy.IsValid()) { return; } ULandscapeInfo* Info = WeakLandscapeProxy->GetLandscapeInfo(); check(Info); TSet<UPackage*> DirtyNanitePackages; Info->ForEachLandscapeProxy([&DirtyNanitePackages](const ALandscapeProxy* Proxy) { if (!Proxy->IsNaniteMeshUpToDate()) { DirtyNanitePackages.Add(Proxy->GetOutermost()); } return true; }); Info->UpdateNanite(nullptr); constexpr bool bPromptUserToSave = true; constexpr bool bSaveMapPackages = true; constexpr bool bSaveContentPackages = true; constexpr bool bFastSave = false; constexpr bool bNotifyNoPackagesSaved = false; constexpr bool bCanBeDeclined = true; FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, nullptr, [&DirtyNanitePackages](const UPackage* Package) { return !DirtyNanitePackages.Contains(Package); }); }), FCanExecuteActionToken::CreateLambda([WeakLandscapeProxy]() { return WeakLandscapeProxy.IsValid() ? !WeakLandscapeProxy->IsNaniteMeshUpToDate() : false; })) )
5009   Объявляет — UWorld* World = GetWorld();
5011   Если (World)
5013     Объявляет — FOnFeatureLevelChanged::FDelegate FeatureLevelChangedDelegate = FOnFeatureLevelChanged::FDelegate::CreateUObject(this, &ALandscapeProxy::OnFeatureLevelChanged);
5014     Записывает в FeatureLevelChangedDelegateHandle значение World->AddOnFeatureLevelChangedHandler(FeatureLevelChangedDelegate)
5016   Вызывает RepairInvalidTextures()
5018   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
5024   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5033   Если (!HasAnyFlags(RF_ClassDefaultObject) && !FPlatformProperties::RequiresCookedData())
5039     Если ((GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::FixNaniteLandscapeMeshNames) || (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FixNaniteLandscapeMeshDDCKey) || CVarForceInvalidateNaniteOnLoad->GetBool())
5044       Вызывает InvalidateNaniteRepresentation(/* bCheckContentId = */ false)
5046     Иначе
5049       Вызывает InvalidateNaniteRepresentation(/* bCheckContentId = */ true)
5053     Вызывает ClearNaniteTransactional()
5057   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LandscapeAddedHLODSettings)
5059     Записывает в HLODTextureSizePolicy значение ELandscapeHLODTextureSizePolicy::AutomaticSize
5060     Записывает в HLODMeshSourceLODPolicy значение ELandscapeHLODMeshSourceLODPolicy::AutomaticLOD
```

<a id="sym-1451672"></a>

## ALandscapeProxy::PostLoad::__anone42aeb981502

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4711 · function

```
ALandscapeProxy::PostLoad::__anone42aeb981502(USceneComponent* InComponent)
```

Лямбда AST · строки 4711–4711

```
4711 Захват лямбды — [SceneComponentClass]
4711 Возвращает (InComponent->GetClass() == SceneComponentClass)
```

<a id="sym-1451673"></a>

## ALandscapeProxy::PostLoad::__anone42aeb981602

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4879 · function

```
ALandscapeProxy::PostLoad::__anone42aeb981602(ULandscapeComponent* Comp)
```

Лямбда AST · строки 4879–4879

```
4879 Захват лямбды — []
4879 Возвращает ((Comp != nullptr) && (Comp->GetCollisionComponent() == nullptr))
```

<a id="sym-1451674"></a>

## ALandscapeProxy::PostLoad::__anone42aeb981702

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4880 · function

```
ALandscapeProxy::PostLoad::__anone42aeb981702(ULandscapeHeightfieldCollisionComponent* Comp)
```

Лямбда AST · строки 4880–4880

```
4880 Захват лямбды — []
4880 Возвращает ((Comp != nullptr) && (Comp->GetRenderComponent() == nullptr))
```

<a id="sym-1451675"></a>

## ALandscapeProxy::PostLoad::__anone42aeb981802

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4959 · function

```
ALandscapeProxy::PostLoad::__anone42aeb981802(FMessageLog& MessageLog)
```

Лямбда AST · строки 4959–4965

```
4958 Захват лямбды — []
4960 Если (CVarLandscapeSilenceMapCheckWarnings_Nanite->GetBool())
4962   Возвращает MessageLog.Info()
4964 Возвращает MessageLog.Warning()
```

<a id="sym-1451676"></a>

## ALandscapeProxy::PostLoad::__anone42aeb981902

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4975 · function

```
ALandscapeProxy::PostLoad::__anone42aeb981902()
```

Лямбда AST · строки 4975–5005

```
4974 Захват лямбды — [WeakLandscapeProxy]
4976 Если (!WeakLandscapeProxy.IsValid())
4978   Завершает вызов без значения
4980 Объявляет — ULandscapeInfo* Info = WeakLandscapeProxy->GetLandscapeInfo();
4981 Вызывает check(Info)
4983 Объявляет — TSet<UPackage*> DirtyNanitePackages;
4984 Вызывает Info->ForEachLandscapeProxy([&DirtyNanitePackages](const ALandscapeProxy* Proxy) { if (!Proxy->IsNaniteMeshUpToDate()) { DirtyNanitePackages.Add(Proxy->GetOutermost()); } return true; })
4993 Вызывает Info->UpdateNanite(nullptr)
4995 Объявляет — constexpr bool bPromptUserToSave = true;
4996 Объявляет — constexpr bool bSaveMapPackages = true;
4997 Объявляет — constexpr bool bSaveContentPackages = true;
4998 Объявляет — constexpr bool bFastSave = false;
4999 Объявляет — constexpr bool bNotifyNoPackagesSaved = false;
5000 Объявляет — constexpr bool bCanBeDeclined = true;
5002 Вызывает FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, nullptr, [&DirtyNanitePackages](const UPackage* Package) { return !DirtyNanitePackages.Contains(Package); })
```

<a id="sym-1451677"></a>

## ALandscapeProxy::PostLoad::__anone42aeb981902::__anone42aeb981a02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 4985 · function

```
ALandscapeProxy::PostLoad::__anone42aeb981902::__anone42aeb981a02(const ALandscapeProxy* Proxy)
```

Лямбда AST · строки 4985–4991

```
4984 Захват лямбды — [&DirtyNanitePackages]
4986 Если (!Proxy->IsNaniteMeshUpToDate())
4988   Вызывает DirtyNanitePackages.Add(Proxy->GetOutermost())
4990 Возвращает true
```

<a id="sym-1451678"></a>

## ALandscapeProxy::PostLoad::__anone42aeb981902::__anone42aeb981b02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5003 · function

```
ALandscapeProxy::PostLoad::__anone42aeb981902::__anone42aeb981b02(const UPackage* Package)
```

Лямбда AST · строки 5003–5003

```
5003 Захват лямбды — [&DirtyNanitePackages]
5003 Возвращает !DirtyNanitePackages.Contains(Package)
```

<a id="sym-1451679"></a>

## ALandscapeProxy::PostLoad::__anone42aeb981c02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5005 · function

```
ALandscapeProxy::PostLoad::__anone42aeb981c02()
```

Лямбда AST · строки 5005–5005

```
5005 Захват лямбды — [WeakLandscapeProxy]
5005 Возвращает WeakLandscapeProxy.IsValid() ? !WeakLandscapeProxy->IsNaniteMeshUpToDate() : false
```

<a id="sym-1451680"></a>

## ALandscapeProxy::GetSectionBaseOffset

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5066 · function

```
FIntPoint ALandscapeProxy::GetSectionBaseOffset() const
```

AST · строки 5066–5069

```
5068 Возвращает SectionBase
```

<a id="sym-1451681"></a>

## ALandscapeProxy::GetSectionBase

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5071 · function

```
FIntPoint ALandscapeProxy::GetSectionBase() const
```

AST · строки 5071–5074

```
5073 Возвращает SectionBase
```

<a id="sym-1451682"></a>

## ALandscapeProxy::SetSectionBase

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5077 · function

```
void ALandscapeProxy::SetSectionBase(FIntPoint InSectionBase)
```

AST · строки 5077–5102

```
5079 Объявляет — FIntPoint Difference = InSectionBase - SectionBase;
5080 Записывает в SectionBase значение InSectionBase
5082 Вызывает RecreateComponentsRenderState([Difference](ULandscapeComponent* Comp) { FIntPoint AbsoluteSectionBase = Comp->GetSectionBase() + Difference; Comp->SetSectionBase(AbsoluteSectionBase); })
5088 Цикл — for (int32 CompIdx = 0; CompIdx < CollisionComponents.Num(); CompIdx++)
5090   Объявляет — ULandscapeHeightfieldCollisionComponent* Comp = CollisionComponents[CompIdx];
5091   Если (Comp)
5093     Объявляет — FIntPoint AbsoluteSectionBase = Comp->GetSectionBase() + Difference;
5094     Вызывает Comp->SetSectionBase(AbsoluteSectionBase)
5099 Объявляет — ULandscapeInfo* LandscapeInfo = GetLandscapeInfo();
5100 Вызывает check(LandscapeInfo)
5101 Вызывает LandscapeInfo->SortStreamingProxies()
```

<a id="sym-1451683"></a>

## ALandscapeProxy::SetSectionBase::__anone42aeb981d02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5083 · function

```
ALandscapeProxy::SetSectionBase::__anone42aeb981d02(ULandscapeComponent* Comp)
```

Лямбда AST · строки 5083–5086

```
5082 Захват лямбды — [Difference]
5084 Объявляет — FIntPoint AbsoluteSectionBase = Comp->GetSectionBase() + Difference;
5085 Вызывает Comp->SetSectionBase(AbsoluteSectionBase)
```

<a id="sym-1451684"></a>

## ALandscapeProxy::Destroyed

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5104 · function

```
void ALandscapeProxy::Destroyed()
```

AST · строки 5104–5129

```
5106 Вызывает Super::Destroyed()
5108 Объявляет — UWorld* World = GetWorld();
5110 Если (GIsEditor)
5112   Вызывает ULandscapeInfo::RecreateLandscapeInfo(World, false)
5114   Если (SplineComponent)
5116     Вызывает SplineComponent->ModifySplines()
5121 Вызывает InvalidateNaniteRepresentation(/* bInCheckContentId = */false)
5124 Если (FeatureLevelChangedDelegateHandle.IsValid())
5126   Вызывает World->RemoveOnFeatureLevelChangedHandler(FeatureLevelChangedDelegateHandle)
5127   Вызывает FeatureLevelChangedDelegateHandle.Reset()
```

<a id="sym-1451685"></a>

## UE::Landscape::Private::CopyProperty

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5133 · function

```
bool UE::Landscape::Private::CopyProperty(FProperty * InProperty,UObject * InSourceObject,UObject * InDestinationObject,bool bInExecutePostEditChangeProperty)
```

AST · строки 5133–5172

```
5138 Если (bInExecutePostEditChangeProperty)
5140   Объявляет — ULevel* Level = nullptr;
5141   Если (ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(InDestinationObject))
5143     Записывает в Level значение LandscapeProxy->GetLevel()
5145   Иначе
5145     Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InDestinationObject))
5147       Записывает в Level значение SceneComponent->GetOwner()->GetLevel()
5150   Записывает в bInExecutePostEditChangeProperty значение Level == nullptr || !Level->HasAnyFlags(EObjectFlags::RF_NeedPostLoad)
5151   Вызывает ensureAlwaysMsgf(bInExecutePostEditChangeProperty, TEXT("Executing CopyProperty with bInExecutePostEditChangeProperty set to true before the level has post loaded would trigger registration in the world before it's owning world has been determined."))
5154 Объявляет — void* SrcValuePtr = InProperty->ContainerPtrToValuePtr<void>(InSourceObject);
5155 Объявляет — void* DestValuePtr = InProperty->ContainerPtrToValuePtr<void>(InDestinationObject);
5157 Если ((DestValuePtr == nullptr) || (SrcValuePtr == nullptr))
5159   Возвращает false
5162 Вызывает InProperty->CopyCompleteValue(DestValuePtr, SrcValuePtr)
5163 Если (bInExecutePostEditChangeProperty)
5166   Объявляет — FPropertyChangedEvent PropertyChangedEvent(InProperty);
5167   Вызывает InDestinationObject->PostEditChangeProperty(PropertyChangedEvent)
5168   Вызывает InDestinationObject->Modify()
5171 Возвращает true
```

<a id="sym-1451686"></a>

## UE::Landscape::Private::CopyPropertyByName

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5174 · function

```
bool UE::Landscape::Private::CopyPropertyByName(const TWeakObjectPtr<ALandscapeProxy> & InLandscapeProxy,const TWeakObjectPtr<ALandscape> & InParentLandscape,const FName & InPropertyName,bool bInExecutePostEditChangeProperty)
```

AST · строки 5174–5197

```
5176 Если (!InLandscapeProxy.IsValid() || !InParentLandscape.IsValid())
5178   Возвращает false
5181 Объявляет — UClass* LandscapeProxyClass = InLandscapeProxy->GetClass();
5183 Если (LandscapeProxyClass == nullptr)
5185   Возвращает false
5188 Объявляет — FProperty* PropertyToCopy = LandscapeProxyClass->FindPropertyByName(InPropertyName);
5190 Если (PropertyToCopy == nullptr)
5192   Возвращает false
5195 Вызывает CopyProperty(PropertyToCopy, InParentLandscape.Get(), InLandscapeProxy.Get(), bInExecutePostEditChangeProperty)
5196 Возвращает true
```

<a id="sym-1451687"></a>

## UE::Landscape::Private::DisplaySynchronizedPropertiesMapcheckWarning

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5199 · function

```
void UE::Landscape::Private::DisplaySynchronizedPropertiesMapcheckWarning(const TArray<FName> & InSynchronizedProperties,const ALandscapeProxy & InSynchronizedProxy,const ALandscapeProxy & InParentLandscape,const bool bAddSilencingMessage=false)
```

AST · строки 5199–5238

```
5201 Вызывает check(!InSynchronizedProperties.IsEmpty())
5203 Объявляет — TStringBuilder<1024> SynchronizedPropertiesStringBuilder;
5204 Объявляет — ULandscapeSubsystem* LandscapeSubsystem = InSynchronizedProxy.GetWorld() ? InSynchronizedProxy.GetWorld()->GetSubsystem<ULandscapeSubsystem>() : nullptr;
5205 Вызывает checkf(LandscapeSubsystem != nullptr, TEXT("DisplaySynchronizedPropertiesMapcheckWarning can only be called when a subsystem is available"))
5207 Перебор — for (const FName& SynchronizedProperty : InSynchronizedProperties)
5209   Если (SynchronizedPropertiesStringBuilder.Len() > 0)
5211     Вызывает SynchronizedPropertiesStringBuilder.Append(TEXT(", "))
5214   Вызывает SynchronizedPropertiesStringBuilder.Append(SynchronizedProperty.ToString())
5217 Объявляет — FFormatNamedArguments Arguments;
5218 Вызывает Arguments.Add(TEXT("Proxy"), FText::FromString(InSynchronizedProxy.GetActorNameOrLabel()))
5219 Вызывает Arguments.Add(TEXT("Landscape"), FText::FromString(InParentLandscape.GetActorNameOrLabel()))
5220 Объявляет — TSharedRef<FTokenizedMessage> Message = FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(&InSynchronizedProxy, FText::FromString(InSynchronizedProxy.GetActorNameOrLabel()))) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_LandscapeProxy_FixupSharedData", "had some shared properties not in sync with its parent landscape actor. This has been fixed but the proxy needs to be saved in order to ensure cooking behaves as expected. "))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_SaveFixedUpData", "Save Modified Landscapes"), LOCTEXT("MapCheck_SaveFixedUpData_Desc", "Saves the modified landscape proxy actors"), FOnActionTokenExecuted::CreateUObject(LandscapeSubsystem, &ULandscapeSubsystem::SaveModifiedLandscapes, UE::Landscape::EBuildFlags::WriteFinalLog), FCanExecuteActionToken::CreateUObject(LandscapeSubsystem, &ULandscapeSubsystem::HasModifiedLandscapes), /*bInSingleUse = */false)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_LandscapeProxy_FixupSharedData_SharedProperties", "The following properties were synchronized: {0}."), FText::FromString(SynchronizedPropertiesStringBuilder.ToString()))));
5229 Если (bAddSilencingMessage)
5231   Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_LandscapeProxy_SilenceWarning", "You can silence this warning and perform the deprecation silently using the landscape.SilenceSharedPropertyDeprecationFixup CVar. ")))
5234 Вызывает Message->AddToken(FMapErrorToken::Create(FMapErrors::LandscapeComponentPostLoad_Warning))
5237 Вызывает FMessageLog("MapCheck").Open(EMessageSeverity::Warning)
```

<a id="sym-1451688"></a>

## ALandscapeProxy::CopySharedProperties

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5241 · function

```
void ALandscapeProxy::CopySharedProperties(ALandscapeProxy * InLandscape,bool bInExecutePostEditChangeProperty)
```

AST · строки 5241–5259

```
5243 Вызывает SynchronizeUnmarkedSharedProperties(InLandscape)
5245 Цикл — for (TFieldIterator<FProperty> PropertyIterator(GetClass()); PropertyIterator; ++PropertyIterator)
5247   Объявляет — FProperty* Property = *PropertyIterator;
5249   Если (Property == nullptr)
5251     Переходит к следующей итерации — continue;
5254   Если (IsSharedProperty(Property))
5256     Вызывает UE::Landscape::Private::CopyProperty(Property, InLandscape, this, bInExecutePostEditChangeProperty)
```

<a id="sym-1451689"></a>

## ALandscapeProxy::SynchronizeSharedProperties

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5261 · function

```
TArray<FName> ALandscapeProxy::SynchronizeSharedProperties(ALandscapeProxy * InLandscape,bool bInExecutePostEditChangeProperty)
```

AST · строки 5261–5292

```
5263 Объявляет — TArray<FName> SynchronizedProperties = SynchronizeUnmarkedSharedProperties(InLandscape);
5265 Цикл — for (TFieldIterator<FProperty> PropertyIterator(GetClass()); PropertyIterator; ++PropertyIterator)
5267   Объявляет — FProperty* Property = *PropertyIterator;
5269   Если (Property == nullptr)
5271     Переходит к следующей итерации — continue;
5274   Если ((IsPropertyInherited(Property) || (IsPropertyOverridable(Property) && !IsSharedPropertyOverridden(Property->GetFName()))) && !Property->Identical_InContainer(this, InLandscape))
5278     Вызывает SynchronizedProperties.Emplace(Property->GetFName())
5282     Вызывает UE::Landscape::Private::CopyProperty(Property, InLandscape, this, bInExecutePostEditChangeProperty)
5286 Если (!SynchronizedProperties.IsEmpty())
5288   Вызывает Modify()
5291 Возвращает SynchronizedProperties
```

<a id="sym-1451690"></a>

## ALandscapeProxy::IsSharedProperty

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5294 · function

```
bool ALandscapeProxy::IsSharedProperty(const FName & InPropertyName) const
```

AST · строки 5294–5299

```
5296 Объявляет — FProperty* Property = StaticClass()->FindPropertyByName(InPropertyName);
5298 Возвращает IsSharedProperty(Property)
```

<a id="sym-1451691"></a>

## ALandscapeProxy::IsSharedProperty

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5301 · function

```
bool ALandscapeProxy::IsSharedProperty(const FProperty * InProperty) const
```

AST · строки 5301–5304

```
5303 Возвращает IsPropertyInherited(InProperty) || IsPropertyOverridable(InProperty)
```

<a id="sym-1451692"></a>

## ALandscapeProxy::IsPropertyInherited

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5306 · function

```
bool ALandscapeProxy::IsPropertyInherited(const FProperty * InProperty) const
```

AST · строки 5306–5314

```
5308 Если (InProperty == nullptr)
5310   Возвращает false
5313 Возвращает InProperty->HasMetaData(LandscapeInheritedTag)
```

<a id="sym-1451693"></a>

## ALandscapeProxy::IsPropertyOverridable

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5316 · function

```
bool ALandscapeProxy::IsPropertyOverridable(const FProperty * InProperty) const
```

AST · строки 5316–5324

```
5318 Если (InProperty == nullptr)
5320   Возвращает false
5323 Возвращает InProperty->HasMetaData(LandscapeOverridableTag)
```

<a id="sym-1451694"></a>

## ALandscapeProxy::GetLandscapeMaterial

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5327 · function

```
UMaterialInterface * ALandscapeProxy::GetLandscapeMaterial(int8 InLODIndex) const
```

AST · строки 5327–5344

```
5329 Если (InLODIndex != INDEX_NONE)
5331   Объявляет — UWorld* World = GetWorld();
5333   Если (World != nullptr)
5335     Если (const FLandscapePerLODMaterialOverride* LocalMaterialOverride = PerLODOverrideMaterials.FindByPredicate( [InLODIndex](const FLandscapePerLODMaterialOverride& InOverride) { return (InOverride.LODIndex == InLODIndex) && (InOverride.Material != nullptr); }))
5338       Возвращает LocalMaterialOverride->Material
5343 Возвращает LandscapeMaterial != nullptr ? LandscapeMaterial : UMaterial::GetDefaultMaterial(MD_Surface)
```

<a id="sym-1451695"></a>

## ALandscapeProxy::GetLandscapeMaterial::__anone42aeb981e02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5336 · function

```
ALandscapeProxy::GetLandscapeMaterial::__anone42aeb981e02(const FLandscapePerLODMaterialOverride& InOverride)
```

Лямбда AST · строки 5336–5336

```
5336 Захват лямбды — [InLODIndex]
5336 Возвращает (InOverride.LODIndex == InLODIndex) && (InOverride.Material != nullptr)
```

<a id="sym-1451696"></a>

## ALandscapeProxy::GetLandscapeHoleMaterial

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5346 · function

```
UMaterialInterface * ALandscapeProxy::GetLandscapeHoleMaterial() const
```

AST · строки 5346–5349

```
5348 Возвращает LandscapeHoleMaterial
```

<a id="sym-1451697"></a>

## ALandscapeStreamingProxy::GetLandscapeMaterial

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5351 · function

```
UMaterialInterface * ALandscapeStreamingProxy::GetLandscapeMaterial(int8 InLODIndex) const
```

AST · строки 5351–5379

```
5353 Если (InLODIndex != INDEX_NONE)
5355   Объявляет — UWorld* World = GetWorld();
5357   Если (World != nullptr)
5359     Если (const FLandscapePerLODMaterialOverride* LocalMaterialOverride = PerLODOverrideMaterials.FindByPredicate( [InLODIndex](const FLandscapePerLODMaterialOverride& InOverride) { return (InOverride.LODIndex == InLODIndex) && (InOverride.Material != nullptr); }))
5362       Возвращает LocalMaterialOverride->Material
5367 Если (LandscapeMaterial != nullptr)
5369   Возвращает LandscapeMaterial
5378 Возвращает UMaterial::GetDefaultMaterial(MD_Surface)
```

<a id="sym-1451698"></a>

## ALandscapeStreamingProxy::GetLandscapeMaterial::__anone42aeb981f02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5360 · function

```
ALandscapeStreamingProxy::GetLandscapeMaterial::__anone42aeb981f02(const FLandscapePerLODMaterialOverride& InOverride)
```

Лямбда AST · строки 5360–5360

```
5360 Захват лямбды — [InLODIndex]
5360 Возвращает (InOverride.LODIndex == InLODIndex) && (InOverride.Material != nullptr)
```

<a id="sym-1451699"></a>

## ALandscapeStreamingProxy::GetLandscapeHoleMaterial

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5381 · function

```
UMaterialInterface * ALandscapeStreamingProxy::GetLandscapeHoleMaterial() const
```

AST · строки 5381–5395

```
5383 Если (LandscapeHoleMaterial)
5385   Возвращает LandscapeHoleMaterial
5394 Возвращает nullptr
```

<a id="sym-1451700"></a>

## ALandscapeProxy::RetrieveAllLandscapeMaterials

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5397 · function

```
void ALandscapeProxy::RetrieveAllLandscapeMaterials(TSet<UMaterialInterface * > & OutMaterials) const
```

AST · строки 5397–5420

```
5400 Если (UMaterialInterface* Material = GetLandscapeMaterial(); Material && (Material != UMaterial::GetDefaultMaterial(MD_Surface)))
5403   Вызывает OutMaterials.Add(Material)
5406 Если (UMaterialInterface* Material = GetLandscapeHoleMaterial(); Material && (Material != UMaterial::GetDefaultMaterial(MD_Surface)))
5409   Вызывает OutMaterials.Add(Material)
5413 Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
5415   Если (Component != nullptr)
5417     Вызывает Component->RetrieveAllLandscapeMaterials(OutMaterials)
```

<a id="sym-1451701"></a>

## ALandscapeStreamingProxy::IsSharedPropertyOverridden

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5424 · function

```
bool ALandscapeStreamingProxy::IsSharedPropertyOverridden(const FName & InPropertyName) const
```

Возвращает результат OverriddenSharedProperties.Contains с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5424–5427

```
5426 Возвращает OverriddenSharedProperties.Contains(InPropertyName)
```

<a id="sym-1451702"></a>

## ALandscapeStreamingProxy::SetSharedPropertyOverride

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5429 · function

```
void ALandscapeStreamingProxy::SetSharedPropertyOverride(const FName & InPropertyName,const bool bIsOverridden,const bool bInExecutePostEditChangeProperty)
```

AST · строки 5429–5456

```
5431 Вызывает check(IsSharedProperty(InPropertyName))
5433 Вызывает Modify()
5435 Если (bIsOverridden)
5437   Вызывает OverriddenSharedProperties.Add(InPropertyName)
5439 Иначе
5441   Объявляет — TWeakObjectPtr<ALandscapeProxy> LandscapeProxy = this;
5442   Объявляет — TWeakObjectPtr<ALandscape> ParentLandscape = GetLandscapeActor();
5444   Если (!ParentLandscape.IsValid())
5446     Вызывает UE_LOGF(LogLandscape, Warning, "Unable to retrieve the parent landscape's shared property value (ALandscapeStreamingProxy: %ls, Property: %ls). The proper value will be fixedup when reloading this proxy.", *GetFullName(), *InPropertyName.ToString())
5449   Иначе
5451     Вызывает UE::Landscape::Private::CopyPropertyByName(LandscapeProxy, ParentLandscape, InPropertyName, bInExecutePostEditChangeProperty)
5454   Вызывает OverriddenSharedProperties.Remove(InPropertyName)
```

<a id="sym-1451703"></a>

## ALandscapeStreamingProxy::FixupOverriddenSharedProperties

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5458 · function

```
void ALandscapeStreamingProxy::FixupOverriddenSharedProperties()
```

AST · строки 5458–5467

```
5460 Объявляет — const UClass* StreamingProxyClass = StaticClass();
5462 Перебор — for (const FName& PropertyName : OverriddenSharedProperties)
5464   Объявляет — const FProperty* Property = StreamingProxyClass->FindPropertyByName(PropertyName);
5465   Вызывает checkf(Property != nullptr, TEXT("An overridden property is referenced but cannot be found. Please check this property hasn't been renamed or deprecated and/or provide the proper adapting mechanism."))
```

<a id="sym-1451704"></a>

## ALandscapeStreamingProxy::RequestDeferredLayerContentUpdateModes

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5469 · function

```
void ALandscapeStreamingProxy::RequestDeferredLayerContentUpdateModes(ELandscapeLayerUpdateMode InLayerContentUpdateModes)
```

AST · строки 5469–5472

```
5471 Обновляет DeferredLayerContentUpdateModes операцией |= с InLayerContentUpdateModes
```

<a id="sym-1451705"></a>

## ALandscapeStreamingProxy::PerformDeferredLayerContentUpdateModesRequest

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5474 · function

```
void ALandscapeStreamingProxy::PerformDeferredLayerContentUpdateModesRequest()
```

AST · строки 5474–5484

```
5476 Если (DeferredLayerContentUpdateModes != 0)
5478   Вызывает check(LandscapeActorRef != nullptr)
5479   Вызывает LandscapeActorRef->RequestLayersContentUpdate((ELandscapeLayerUpdateMode)DeferredLayerContentUpdateModes)
5482   Записывает в DeferredLayerContentUpdateModes значение 0
```

<a id="sym-1451706"></a>

## ALandscapeProxy::UpgradeSharedProperties

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5486 · function

```
void ALandscapeProxy::UpgradeSharedProperties(ALandscape * InParentLandscape,const bool bInExecutePostEditChangeProperty)
```

AST · строки 5486–5565

```
5488 Объявляет — TArray<FName> SynchronizedProperties;
5489 Объявляет — bool bOpenMapCheckWindow = false;
5490 Объявляет — ULandscapeInfo* LandscapeInfo = GetLandscapeInfo();
5491 Вызывает checkf(LandscapeInfo != nullptr, TEXT("UpgradeSharedProperties can only be called after the proxies are registered to ULandscapeInfo"))
5493 Цикл — for (TFieldIterator<FProperty> PropertyIterator(GetClass()); PropertyIterator; ++PropertyIterator)
5495   Объявляет — FProperty* Property = *PropertyIterator;
5497   Если (Property == nullptr)
5499     Переходит к следующей итерации — continue;
5502   Если (IsPropertyInherited(Property) && !Property->Identical_InContainer(this, InParentLandscape))
5504     Вызывает SynchronizedProperties.Emplace(Property->GetFName())
5505     Вызывает UE::Landscape::Private::CopyProperty(Property, InParentLandscape, this, bInExecutePostEditChangeProperty)
5507   Иначе
5507     Если (IsPropertyOverridable(Property) && !IsSharedPropertyOverridden(Property->GetFName()) && !Property->Identical_InContainer(this, InParentLandscape))
5509       Если (CVarSilenceSharedPropertyDeprecationFixup->GetBool())
5511         Вызывает SetSharedPropertyOverride(Property->GetFName(), true, bInExecutePostEditChangeProperty)
5513       Иначе
5515         Объявляет — FFormatNamedArguments Arguments;
5516         Объявляет — TWeakObjectPtr<ALandscapeProxy> LandscapeProxy = this;
5517         Объявляет — TWeakObjectPtr<ALandscape> ParentLandscape = InParentLandscape;
5518         Объявляет — const FName PropertyName = Property->GetFName();
5520         Записывает в bOpenMapCheckWindow значение true
5522         Вызывает Arguments.Add(TEXT("Proxy"), FText::FromString(GetActorNameOrLabel()))
5523         Вызывает Arguments.Add(TEXT("Landscape"), FText::FromString(InParentLandscape->GetActorNameOrLabel()))
5524         Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this, FText::FromString(GetActorNameOrLabel()))) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_LandscapeProxy_UpgradeSharedProperties", "Contains a property ({0}) different from parent's landscape actor. Please select between "), FText::FromString(PropertyName.ToString())))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_OverrideProperty", "Override property"), LOCTEXT("MapCheck_OverrideProperty_Desc", "Keeping the current value and marking the property as overriding the parent landscape's value."), FOnActionTokenExecuted::CreateLambda([LandscapeProxy, PropertyName, bInExecutePostEditChangeProperty]() { if (LandscapeProxy.IsValid()) { LandscapeProxy->SetSharedPropertyOverride(PropertyName, true, bInExecutePostEditChangeProperty); } }), /*bInSingleUse = */true)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_LandscapeProxy_UpgradeSharedProperties_Or", " or "))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_InheritProperty", "Inherit from parent landscape"), LOCTEXT("MapCheck_InheritProperty_Desc", "Copying the parent landscape's value for this property."), FOnActionTokenExecuted::CreateLambda([LandscapeProxy, ParentLandscape, PropertyName, bInExecutePostEditChangeProperty]() { UE::Landscape::Private::CopyPropertyByName(LandscapeProxy, ParentLandscape, PropertyName, bInExecutePostEditChangeProperty); }), /*bInSingleUse = */true)) ->AddToken(FMapErrorToken::Create(FMapErrors::LandscapeComponentPostLoad_Warning))
5548 Если (!SynchronizedProperties.IsEmpty())
5552   Вызывает LandscapeInfo->MarkObjectDirty(/*InObject = */this, /*bInForceResave = */true, InParentLandscape)
5554   Если (!CVarSilenceSharedPropertyDeprecationFixup->GetBool())
5556     Вызывает UE::Landscape::Private::DisplaySynchronizedPropertiesMapcheckWarning(SynchronizedProperties, /*InSynchronizedProxy = */*this, *InParentLandscape, /*bAddSilencingMessage = */true)
5560 Если (bOpenMapCheckWindow)
5563   Вызывает FMessageLog("MapCheck").Open(EMessageSeverity::Warning)
```

<a id="sym-1451707"></a>

## ALandscapeProxy::UpgradeSharedProperties::__anone42aeb982002

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5529 · function

```
ALandscapeProxy::UpgradeSharedProperties::__anone42aeb982002()
```

Лямбда AST · строки 5529–5534

```
5528 Захват лямбды — [LandscapeProxy, PropertyName, bInExecutePostEditChangeProperty]
5530 Если (LandscapeProxy.IsValid())
5532   Вызывает LandscapeProxy->SetSharedPropertyOverride(PropertyName, true, bInExecutePostEditChangeProperty)
```

<a id="sym-1451708"></a>

## ALandscapeProxy::UpgradeSharedProperties::__anone42aeb982102

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5539 · function

```
ALandscapeProxy::UpgradeSharedProperties::__anone42aeb982102()
```

Лямбда AST · строки 5539–5541

```
5538 Захват лямбды — [LandscapeProxy, ParentLandscape, PropertyName, bInExecutePostEditChangeProperty]
5540 Вызывает UE::Landscape::Private::CopyPropertyByName(LandscapeProxy, ParentLandscape, PropertyName, bInExecutePostEditChangeProperty)
```

<a id="sym-1451709"></a>

## ALandscapeProxy::DisplayObsoleteEditLayerMapCheck

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5567 · function

```
void ALandscapeProxy::DisplayObsoleteEditLayerMapCheck(ALandscape * InParentLandscape)
```

AST · строки 5567–5627

```
5569 Объявляет — ULandscapeInfo* LandscapeInfo = GetLandscapeInfo();
5570 Вызывает checkf(LandscapeInfo != nullptr, TEXT("DisplayObsoleteEditLayerMapCheck can only be called after the proxies are registered to ULandscapeInfo"))
5572 Объявляет — TMap<FGuid, FName> ObsoleteEditLayers = GetObsoleteEditLayersInComponents();
5574 Если (!ObsoleteEditLayers.IsEmpty())
5576   Объявляет — TWeakObjectPtr<ALandscapeProxy> LandscapeProxy = this;
5577   Объявляет — TWeakObjectPtr<ALandscape> ParentLandscape = InParentLandscape;
5579   Объявляет — auto CanUpdateObsoleteLayersLamda = [LandscapeProxy]() { if (LandscapeProxy.IsValid() && !LandscapeProxy->GetObsoleteEditLayersInComponents().IsEmpty()) { ULandscapeInfo* LandscapeInfo = LandscapeProxy->GetLandscapeInfo(); return LandscapeInfo && LandscapeInfo->IsLandscapeEditableWorld(); } return false; };
5592   Объявляет — FFormatNamedArguments Arguments;
5593   Вызывает Arguments.Add(TEXT("Proxy"), FText::FromString(LandscapeProxy->GetActorNameOrLabel()))
5594   Вызывает Arguments.Add(TEXT("Landscape"), FText::FromString(ParentLandscape->GetActorNameOrLabel()))
5595   Объявляет — TSharedRef<FTokenizedMessage> Message = FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(LandscapeProxy.Get(), FText::FromString(LandscapeProxy->GetActorNameOrLabel()))) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_LandscapeProxy_CheckForObsoleteEditLayers", "has data on edit layers that do not exist on it's parent landscape actor. Saving will delete this data for good unless copied to a valid edit layer."))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_CheckForObsoleteEditLayers_Copy_Default", "Copy Data to Default Edit Layer"), LOCTEXT("MapCheck_CheckForObsoleteEditLayers_Copy_Default_Desc", "Copy the final merged data from all obsolete layers to the default edit layer. Marks proxy dirty"), FOnActionTokenExecuted::CreateLambda([LandscapeProxy, ParentLandscape]() { if (LandscapeProxy.IsValid() && ParentLandscape.IsValid()) { FScopedTransaction Transaction(LOCTEXT("Landscape_CopyObsoleteLayerToDefault", "Copy Obsolete Edit Layer Data to Default Layer")); // First Copy the final merged data from all obsolete layers to the default edit layer ParentLandscape->CopyDataToEditLayer(LandscapeProxy.Get(), FGuid(), FGuid(), /*bInUseObsoleteLayerData =*/ true); LandscapeProxy->RemoveObsoleteEditLayers(/*bShowMapCheckWarning =*/ false); } }), FCanExecuteActionToken::CreateLambda(CanUpdateObsoleteLayersLamda))) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_LandscapeProxy_CheckForObsoleteEditLayers_Or", " or "))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_CheckForObsoleteEditLayers_Delete", "Delete Obsolete Edit Layer Data"), LOCTEXT("MapCheck_CheckForObsoleteEditLayers_Delete_Desc", "Deletes all of this proxy's obsolete edit layer data for good. Marks proxy dirty"), FOnActionTokenExecuted::CreateLambda([LandscapeProxy]() { if (LandscapeProxy.IsValid()) { FScopedTransaction Transaction(LOCTEXT("Landscape_CopyObsoleteDeleteLayers", "Delete Obsolete Layer Data")); LandscapeProxy->RemoveObsoleteEditLayers(/*bShowMapCheckWarning =*/ true); } }), FCanExecuteActionToken::CreateLambda(CanUpdateObsoleteLayersLamda)));
5622   Вызывает Message->AddToken(FMapErrorToken::Create(FMapErrors::LandscapeComponentPostLoad_Warning))
5625   Вызывает FMessageLog("MapCheck").Open(EMessageSeverity::Warning)
```

<a id="sym-1451710"></a>

## ALandscapeProxy::DisplayObsoleteEditLayerMapCheck::__anone42aeb982202

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5580 · function

```
ALandscapeProxy::DisplayObsoleteEditLayerMapCheck::__anone42aeb982202()
```

Лямбда AST · строки 5580–5588

```
5579 Захват лямбды — [LandscapeProxy]
5581 Если (LandscapeProxy.IsValid() && !LandscapeProxy->GetObsoleteEditLayersInComponents().IsEmpty())
5583   Объявляет — ULandscapeInfo* LandscapeInfo = LandscapeProxy->GetLandscapeInfo();
5584   Возвращает LandscapeInfo && LandscapeInfo->IsLandscapeEditableWorld()
5587 Возвращает false
```

<a id="sym-1451711"></a>

## ALandscapeProxy::DisplayObsoleteEditLayerMapCheck::__anone42aeb982302

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5600 · function

```
ALandscapeProxy::DisplayObsoleteEditLayerMapCheck::__anone42aeb982302()
```

Лямбда AST · строки 5600–5608

```
5599 Захват лямбды — [LandscapeProxy, ParentLandscape]
5601 Если (LandscapeProxy.IsValid() && ParentLandscape.IsValid())
5603   Объявляет — FScopedTransaction Transaction(LOCTEXT("Landscape_CopyObsoleteLayerToDefault", "Copy Obsolete Edit Layer Data to Default Layer"));
5605   Вызывает ParentLandscape->CopyDataToEditLayer(LandscapeProxy.Get(), FGuid(), FGuid(), /*bInUseObsoleteLayerData =*/ true)
5606   Вызывает LandscapeProxy->RemoveObsoleteEditLayers(/*bShowMapCheckWarning =*/ false)
```

<a id="sym-1451712"></a>

## ALandscapeProxy::DisplayObsoleteEditLayerMapCheck::__anone42aeb982402

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5613 · function

```
ALandscapeProxy::DisplayObsoleteEditLayerMapCheck::__anone42aeb982402()
```

Лямбда AST · строки 5613–5619

```
5612 Захват лямбды — [LandscapeProxy]
5614 Если (LandscapeProxy.IsValid())
5616   Объявляет — FScopedTransaction Transaction(LOCTEXT("Landscape_CopyObsoleteDeleteLayers", "Delete Obsolete Layer Data"));
5617   Вызывает LandscapeProxy->RemoveObsoleteEditLayers(/*bShowMapCheckWarning =*/ true)
```

<a id="sym-1451713"></a>

## ALandscapeProxy::FixupSharedData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5629 · function

```
void ALandscapeProxy::FixupSharedData(ALandscape * Landscape,const bool bMapCheck,const bool bInExecutePostEditChangeProperty)
```

AST · строки 5629–5705

```
5631 Если (Landscape == nullptr)
5633   Вызывает UE_LOGF(LogLandscape, Error, "FixupSharedData: Invalid parent ALandscape. Proxy failed to synchronize parent properties.")
5634   Завершает вызов без значения
5637 Если (Landscape == this)
5639   Завершает вызов без значения
5642 Объявляет — ULandscapeInfo* LandscapeInfo = GetLandscapeInfo();
5643 Вызывает checkf(LandscapeInfo != nullptr, TEXT("FixupSharedData can only be called after the proxies are registered to ULandscapeInfo"))
5645 Объявляет — bool bUpdated = false;
5646 Объявляет — TArray<FName> SynchronizedProperties;
5648 Объявляет — const bool bUpgradeSharedPropertiesPerformedBefore = bUpgradeSharedPropertiesPerformed;
5649 Если (!bUpgradeSharedPropertiesPerformed && ((GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::LandscapeSharedPropertiesEnforcement) || (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LandscapeBodyInstanceAsSharedProperty)))
5653   Вызывает UpgradeSharedProperties(Landscape, bInExecutePostEditChangeProperty)
5654   Записывает в bUpgradeSharedPropertiesPerformed значение true
5656 Иначе
5658   Записывает в SynchronizedProperties значение SynchronizeSharedProperties(Landscape, bInExecutePostEditChangeProperty)
5659   Обновляет bUpdated операцией |= с !SynchronizedProperties.IsEmpty()
5662 Перебор — for (const ULandscapeEditLayerBase* EditLayer : Landscape->GetEditLayersConst())
5664   Обновляет bUpdated операцией |= с AddLayer(EditLayer->GetGuid())
5667 Объявляет — const bool bIsLandscapeInfoReady = LandscapeInfo->LandscapeActor != nullptr;
5671 Если (const FLandscapeTargetLayerSettings* InvalidTargetLayerSettings = TargetLayers.Find(FName()))
5673   Вызывает UE_LOGF(LogLandscape, Warning, "FixupSharedData: Removed invalid target layer. Batched merge requires all target layers to have a valid FName. Actor: '%ls' Package: '%ls'", *GetActorNameOrLabel(), *GetPackage()->GetName())
5674   Если (bIsLandscapeInfoReady)
5676     Вызывает LandscapeInfo->DeleteLayer(InvalidTargetLayerSettings->LayerInfoObj, FName())
5678   Иначе
5681     Вызывает RemoveTargetLayer(FName(), /*bPostEditChange = */false)
5683   Обновляет bUpdated операцией |= с true
5684   Вызывает SynchronizedProperties.Add(GET_MEMBER_NAME_CHECKED(ALandscapeProxy, TargetLayers))
5687 Если (bUpdated)
5690   Объявляет — const ALandscape* LandscapeActorOverride = bIsLandscapeInfoReady ? nullptr : Landscape;
5693   Объявляет — bool bNeedsManualResave = LandscapeInfo->MarkObjectDirty(/*InObject = */this, /*bInForceResave = */true, LandscapeActorOverride);
5695   Если (bMapCheck && bNeedsManualResave && !SynchronizedProperties.IsEmpty())
5697     Вызывает UE::Landscape::Private::DisplaySynchronizedPropertiesMapcheckWarning(SynchronizedProperties, /*InSynchronizedProxy = */*this, *Landscape)
5702 Вызывает CheckOverriddenSharedProperties()
5704 Вызывает OnLandscapeProxyFixupSharedDataDelegate.Broadcast(/*Proxy = */this, FOnLandscapeProxyFixupSharedDataParams { .Landscape = Landscape, .bUpgradeSharedPropertiesPerformed = bUpgradeSharedPropertiesPerformedBefore })
```

<a id="sym-1451714"></a>

## ALandscapeProxy::SetAbsoluteSectionBase

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5708 · function

```
void ALandscapeProxy::SetAbsoluteSectionBase(FIntPoint InSectionBase)
```

AST · строки 5708–5710

```
5709 Пустое тело функции.
```

<a id="sym-1451715"></a>

## ALandscapeProxy::RecreateComponentsState

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5712 · function

```
void ALandscapeProxy::RecreateComponentsState()
```

AST · строки 5712–5730

```
5714 Вызывает RecreateComponentsRenderState([](ULandscapeComponent* Comp) { Comp->UpdateComponentToWorld(); Comp->UpdateCachedBounds(); Comp->UpdateBounds(); })
5721 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < CollisionComponents.Num(); ComponentIndex++)
5723   Объявляет — ULandscapeHeightfieldCollisionComponent* Comp = CollisionComponents[ComponentIndex];
5724   Если (Comp)
5726     Вызывает Comp->UpdateComponentToWorld()
5727     Вызывает Comp->RecreatePhysicsState()
```

<a id="sym-1451716"></a>

## ALandscapeProxy::RecreateComponentsState::__anone42aeb982502

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5715 · function

```
ALandscapeProxy::RecreateComponentsState::__anone42aeb982502(ULandscapeComponent* Comp)
```

Лямбда AST · строки 5715–5719

```
5714 Захват лямбды — []
5716 Вызывает Comp->UpdateComponentToWorld()
5717 Вызывает Comp->UpdateCachedBounds()
5718 Вызывает Comp->UpdateBounds()
```

<a id="sym-1451717"></a>

## ALandscapeProxy::RecreateComponentsRenderState

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5732 · function

```
void ALandscapeProxy::RecreateComponentsRenderState(TFunctionRef<void (ULandscapeComponent *)> Fn)
```

AST · строки 5732–5747

```
5735 Объявляет — TArray<FComponentRecreateRenderStateContext> ComponentRecreateRenderStates;
5736 Вызывает ComponentRecreateRenderStates.Reserve(LandscapeComponents.Num())
5738 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < LandscapeComponents.Num(); ComponentIndex++)
5740   Объявляет — ULandscapeComponent* Comp = LandscapeComponents[ComponentIndex];
5741   Если (Comp)
5743     Вызывает Fn(Comp)
5744     Вызывает ComponentRecreateRenderStates.Emplace(Comp)
```

<a id="sym-1451718"></a>

## ULandscapeInfo::GetDirtyOnlyInMode

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5749 · function

```
bool ULandscapeInfo::GetDirtyOnlyInMode() const
```

AST · строки 5749–5764

```
5751 Если (const ALandscape* Landscape = LandscapeActor.Get())
5753   Если (const UWorld* World = Landscape->GetWorld())
5755     Если (const ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
5757       Возвращает LandscapeSubsystem->GetDirtyOnlyInMode()
5760   Возвращает false
5763 Возвращает false
```

<a id="sym-1451719"></a>

## FLandscapeDirtyOnlyInModeScope::FLandscapeDirtyOnlyInModeScope

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5766 · function

```
FLandscapeDirtyOnlyInModeScope::FLandscapeDirtyOnlyInModeScope(ULandscapeInfo * InLandscapeInfo)
```

AST · строки 5766–5771

```
5767 Инициализирует — : LandscapeInfo(InLandscapeInfo) , bDirtyOnlyInModePrevious(InLandscapeInfo->bDirtyOnlyInMode)
5770 Записывает в LandscapeInfo->bDirtyOnlyInMode значение LandscapeInfo->GetDirtyOnlyInMode()
```

<a id="sym-1451720"></a>

## FLandscapeDirtyOnlyInModeScope::FLandscapeDirtyOnlyInModeScope

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5774 · function

```
FLandscapeDirtyOnlyInModeScope::FLandscapeDirtyOnlyInModeScope(ULandscapeInfo * InLandscapeInfo,bool bInOverrideDirtyMode)
```

AST · строки 5774–5779

```
5775 Инициализирует — : LandscapeInfo(InLandscapeInfo) , bDirtyOnlyInModePrevious(InLandscapeInfo->bDirtyOnlyInMode)
5778 Записывает в LandscapeInfo->bDirtyOnlyInMode значение bInOverrideDirtyMode
```

<a id="sym-1451721"></a>

## FLandscapeDirtyOnlyInModeScope::~FLandscapeDirtyOnlyInModeScope

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5781 · function

```
FLandscapeDirtyOnlyInModeScope::~FLandscapeDirtyOnlyInModeScope()
```

Выполняет присваивание LandscapeInfo->bDirtyOnlyInMode из bDirtyOnlyInModePrevious. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5781–5784

```
5783 Записывает в LandscapeInfo->bDirtyOnlyInMode значение bDirtyOnlyInModePrevious
```

<a id="sym-1451722"></a>

## ULandscapeInfo::OnModifiedPackageSaved

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5786 · function

```
void ULandscapeInfo::OnModifiedPackageSaved(UPackage * InPackage)
```

Передаёт управление ModifiedPackages.Remove с аргументами InPackage. Сам вызов записан как отдельная инструкция.

AST · строки 5786–5789

```
5788 Вызывает ModifiedPackages.Remove(InPackage)
```

<a id="sym-1451723"></a>

## ULandscapeInfo::GetModifiedPackages

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5791 · function

```
TArray<UPackage * > ULandscapeInfo::GetModifiedPackages() const
```

AST · строки 5791–5799

```
5793 Объявляет — TArray<UPackage*> LocalModifiedPackages;
5794 Вызывает LocalModifiedPackages.Reserve(ModifiedPackages.Num())
5795 Вызывает Algo::TransformIf(ModifiedPackages, LocalModifiedPackages, [](const TWeakObjectPtr<UPackage>& InWeakPackagePtr) { return InWeakPackagePtr.IsValid(); }, [](const TWeakObjectPtr<UPackage>& InWeakPackagePtr) { return InWeakPackagePtr.Get(); })
5798 Возвращает LocalModifiedPackages
```

<a id="sym-1451724"></a>

## ULandscapeInfo::GetModifiedPackages::__anone42aeb982602

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5796 · function

```
ULandscapeInfo::GetModifiedPackages::__anone42aeb982602(const TWeakObjectPtr<UPackage>& InWeakPackagePtr)
```

Лямбда AST · строки 5796–5796

```
5796 Захват лямбды — []
5796 Возвращает InWeakPackagePtr.IsValid()
```

<a id="sym-1451725"></a>

## ULandscapeInfo::GetModifiedPackages::__anone42aeb982702

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5797 · function

```
ULandscapeInfo::GetModifiedPackages::__anone42aeb982702(const TWeakObjectPtr<UPackage>& InWeakPackagePtr)
```

Лямбда AST · строки 5797–5797

```
5797 Захват лямбды — []
5797 Возвращает InWeakPackagePtr.Get()
```

<a id="sym-1451726"></a>

## ULandscapeInfo::IsPackageModified

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5801 · function

```
bool ULandscapeInfo::IsPackageModified(UPackage * InPackage) const
```

Возвращает результат ModifiedPackages.Contains с аргументами InPackage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5801–5804

```
5803 Возвращает ModifiedPackages.Contains(InPackage)
```

<a id="sym-1451727"></a>

## ULandscapeInfo::MarkModifiedPackagesAsDirty

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5806 · function

```
int32 ULandscapeInfo::MarkModifiedPackagesAsDirty()
```

AST · строки 5806–5825

```
5808 Объявляет — int32 NumDirtied = 0;
5810 Объявляет — TSet<TWeakObjectPtr<UPackage>, TWeakObjectPtrSetKeyFuncs<TWeakObjectPtr<UPackage>>> LocalModifiedPackages(MoveTemp(ModifiedPackages));
5811 Вызывает ModifiedPackages.Empty()
5812 Перебор — for (TWeakObjectPtr<UPackage> WeakPackagePtr : LocalModifiedPackages)
5814   Если (UPackage* Package = WeakPackagePtr.Get())
5816     Объявляет — const bool bWasDirty = Package->IsDirty();
5817     Объявляет — const bool bIsDirty = Package->MarkPackageDirty();
5818     Обновляет NumDirtied операцией += с (!bWasDirty && bIsDirty) ? 1 : 0
5822 Вызывает ProcessDeferredDeletions()
5824 Возвращает NumDirtied
```

<a id="sym-1451728"></a>

## ULandscapeInfo::OnMarkPackageDirty

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5827 · function

```
void ULandscapeInfo::OnMarkPackageDirty(UPackage * InPackage,bool bIsDirty)
```

AST · строки 5827–5845

```
5830 Объявляет — ALandscape* Landscape = LandscapeActor.Get();
5831 Если (!Landscape || Landscape->GetPackage() != InPackage)
5833   Завершает вызов без значения
5836 Если (IsPackageModified(InPackage))
5842   Вызывает ModifiedPackages.Remove(InPackage)
5843   Вызывает MarkModifiedPackagesAsDirty()
```

<a id="sym-1451729"></a>

## ULandscapeInfo::GetModifiedPackageCount

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5847 · function

```
int32 ULandscapeInfo::GetModifiedPackageCount() const
```

AST · строки 5847–5850

```
5849 Возвращает IntCastChecked<int32>(Algo::CountIf(ModifiedPackages, [](const TWeakObjectPtr<UPackage>& InWeakPackagePtr) { return InWeakPackagePtr.IsValid(); }))
```

<a id="sym-1451730"></a>

## ULandscapeInfo::GetModifiedPackageCount::__anone42aeb982802

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5849 · function

```
ULandscapeInfo::GetModifiedPackageCount::__anone42aeb982802(const TWeakObjectPtr<UPackage>& InWeakPackagePtr)
```

Лямбда AST · строки 5849–5849

```
5849 Захват лямбды — []
5849 Возвращает InWeakPackagePtr.IsValid()
```

<a id="sym-1451731"></a>

## ULandscapeInfo::TryAddToModifiedPackages

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5852 · function

```
bool ULandscapeInfo::TryAddToModifiedPackages(UPackage * InPackage,const ALandscape * InLandscapeOverride)
```

AST · строки 5852–5886

```
5854 Объявляет — const ALandscape* LocalLandscapeActor = (InLandscapeOverride != nullptr) ? InLandscapeOverride : LandscapeActor.Get();
5855 Вызывает check(LocalLandscapeActor != nullptr)
5857 Объявляет — UWorld* World = LocalLandscapeActor->GetWorld();
5858 Вызывает check(World != nullptr)
5861 Если (World->WorldType != EWorldType::Editor)
5863   Возвращает false
5867 Если (GIsTransacting)
5869   Возвращает false
5873 Если (InPackage->IsDirty())
5875   Возвращает false
5879 Если (FPackageName::IsTempPackage(InPackage->GetName()))
5881   Возвращает false
5884 Вызывает ModifiedPackages.Add(InPackage)
5885 Возвращает true
```

<a id="sym-1451732"></a>

## ULandscapeInfo::MarkObjectDirty

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5888 · function

```
bool ULandscapeInfo::MarkObjectDirty(UObject * InObject,bool bInForceResave,const ALandscape * InLandscapeOverride)
```

AST · строки 5888–5921

```
5890 Вызывает check(InObject)
5892 Объявляет — bool bWasAddedToModifiedPackages = false;
5893 Если (bInForceResave)
5895   Если (!InObject->MarkPackageDirty())
5899     Записывает в bWasAddedToModifiedPackages значение TryAddToModifiedPackages(InObject->GetPackage(), InLandscapeOverride)
5902 Иначе
5902   Если (bDirtyOnlyInMode)
5904     Объявляет — const ALandscape* LocalLandscapeActor = (InLandscapeOverride != nullptr) ? InLandscapeOverride : LandscapeActor.Get();
5905     Вызывает check(LocalLandscapeActor)
5906     Если (LocalLandscapeActor->HasLandscapeEdMode())
5908       Вызывает InObject->MarkPackageDirty()
5910     Иначе
5912       Записывает в bWasAddedToModifiedPackages значение TryAddToModifiedPackages(InObject->GetPackage(), InLandscapeOverride)
5915   Иначе
5917     Вызывает InObject->MarkPackageDirty()
5920 Возвращает bWasAddedToModifiedPackages
```

<a id="sym-1451733"></a>

## ULandscapeInfo::ModifyObject

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5923 · function

```
bool ULandscapeInfo::ModifyObject(UObject * InObject,bool bAlwaysMarkDirty)
```

AST · строки 5923–5954

```
5925 Вызывает check(InObject && (InObject->IsA<ALandscapeProxy>() || InObject->GetTypedOuter<ALandscapeProxy>() != nullptr))
5926 Объявляет — bool bWasAddedToModifiedPackages = false;
5928 Если (!bAlwaysMarkDirty)
5930   Вызывает InObject->Modify(false)
5932 Иначе
5932   Если (!bDirtyOnlyInMode)
5934     Вызывает InObject->Modify(true)
5936   Иначе
5938     Объявляет — ALandscape* LocalLandscapeActor = LandscapeActor.Get();
5939     Вызывает check(LocalLandscapeActor)
5940     Если (LocalLandscapeActor->HasLandscapeEdMode())
5942       Вызывает InObject->Modify(true)
5944       Вызывает ModifiedPackages.Remove(InObject->GetPackage())
5946     Иначе
5948       Вызывает InObject->Modify(false)
5949       Записывает в bWasAddedToModifiedPackages значение TryAddToModifiedPackages(InObject->GetPackage())
5953 Возвращает bWasAddedToModifiedPackages
```

<a id="sym-1451734"></a>

## ULandscapeInfo::DeleteActorWhenApplyingModifiedStatus

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5956 · function

```
void ULandscapeInfo::DeleteActorWhenApplyingModifiedStatus(AActor * InActor,bool bInAllowUI)
```

AST · строки 5956–5970

```
5958 Объявляет — UWorld* World = InActor->GetWorld();
5959 Вызывает check((World != nullptr) && (World->WorldType == EWorldType::Editor))
5962 Если (InActor->MarkPackageDirty())
5964   Вызывает UE::Landscape::DeleteActors({ InActor }, World, bInAllowUI)
5966 Иначе
5968   Вызывает ActorsToDelete.Add(InActor)
```

<a id="sym-1451735"></a>

## ULandscapeInfo::ProcessDeferredDeletions

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5972 · function

```
void ULandscapeInfo::ProcessDeferredDeletions()
```

AST · строки 5972–5988

```
5974 Объявляет — TArray<AActor*> FinalActorsToDelete;
5975 Вызывает FinalActorsToDelete.Reserve(ActorsToDelete.Num())
5976 Перебор — for (TWeakObjectPtr<AActor> WeakActorPtr : ActorsToDelete)
5978   Если (AActor* Actor = WeakActorPtr.Get())
5980     Вызывает FinalActorsToDelete.Add(Actor)
5983 Если (!FinalActorsToDelete.IsEmpty())
5985   Вызывает ensure(UE::Landscape::DeleteActors(FinalActorsToDelete, FinalActorsToDelete[0]->GetWorld(), /* bInAllowUI = */true))
5987 Вызывает ActorsToDelete.Empty()
```

<a id="sym-1451736"></a>

## ULandscapeInfo::DirtyRuntimeVirtualTextureForLandscapeArea

Source/Runtime/Landscape/Private/Landscape.cpp, строка 5990 · function

```
void ULandscapeInfo::DirtyRuntimeVirtualTextureForLandscapeArea(int32 X1,int32 Y1,int32 X2,int32 Y2) const
```

AST · строки 5990–6031

```
5992 Объявляет — FBox DirtyWorldBounds(ForceInit);
5995 Объявляет — TSet<ULandscapeComponent*> Components;
5996 Вызывает GetComponentsInRegion(X1 + 1, Y1 + 1, X2 - 1, Y2 - 1, Components)
5998 Объявляет — TArray<URuntimeVirtualTexture*> RuntimeVirtualTextures;
5999 Перебор — for (ULandscapeComponent* Component : Components)
6001   Объявляет — ALandscapeProxy* Landscape = Component->GetLandscapeProxy();
6002   Если (Landscape != nullptr && Landscape->RuntimeVirtualTextures.Num() > 0)
6004     Перебор — for (URuntimeVirtualTexture* RuntimeVirtualTexture : Landscape->RuntimeVirtualTextures)
6006       Вызывает RuntimeVirtualTextures.AddUnique(RuntimeVirtualTexture)
6010     Объявляет — const int32 LocalX1 = FMath::Max(X1, Component->GetSectionBase().X) - Component->GetSectionBase().X;
6011     Объявляет — const int32 LocalY1 = FMath::Max(Y1, Component->GetSectionBase().Y) - Component->GetSectionBase().Y;
6012     Объявляет — const int32 LocalX2 = FMath::Min(X2, Component->GetSectionBase().X + ComponentSizeQuads) - Component->GetSectionBase().X;
6013     Объявляет — const int32 LocalY2 = FMath::Min(Y2, Component->GetSectionBase().Y + ComponentSizeQuads) - Component->GetSectionBase().Y;
6014     Объявляет — const FBox LocalDirtyBounds(FVector(LocalX1, LocalY1, 0), FVector(LocalX2, LocalY2, 1));
6016     Обновляет DirtyWorldBounds операцией += с LocalDirtyBounds.TransformBy(Component->GetComponentToWorld())
6021 Если (RuntimeVirtualTextures.Num() > 0)
6023   Цикл — for (TObjectIterator<URuntimeVirtualTextureComponent> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
6025     Если (It->GetVirtualTexture() != nullptr && RuntimeVirtualTextures.Contains(It->GetVirtualTexture()))
6027       Вызывает It->Invalidate(FBoxSphereBounds(DirtyWorldBounds), GLandscapePrioritizeDirtyRVTPages ? EVTInvalidatePriority::High : EVTInvalidatePriority::Normal)
```

<a id="sym-1451737"></a>

## ULandscapeInfo::GetLandscapeProxyForLevel

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6033 · function

```
ALandscapeProxy * ULandscapeInfo::GetLandscapeProxyForLevel(ULevel * Level) const
```

AST · строки 6033–6047

```
6035 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeInfo::GetLandscapeProxyForLevel)
6036 Объявляет — ALandscapeProxy* LandscapeProxy = nullptr;
6037 Вызывает ForEachLandscapeProxy([&LandscapeProxy, Level](ALandscapeProxy* Proxy) -> bool { if (Proxy->GetLevel() == Level) { LandscapeProxy = Proxy; return false; } return true; })
6046 Возвращает LandscapeProxy
```

<a id="sym-1451738"></a>

## ULandscapeInfo::GetLandscapeProxyForLevel::__anone42aeb982902

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6038 · function

```
bool ULandscapeInfo::GetLandscapeProxyForLevel::__anone42aeb982902(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 6038–6045

```
6037 Захват лямбды — [&LandscapeProxy, Level]
6039 Если (Proxy->GetLevel() == Level)
6041   Записывает в LandscapeProxy значение Proxy
6042   Возвращает false
6044 Возвращает true
```

<a id="sym-1451739"></a>

## ULandscapeInfo::GetCurrentLevelLandscapeProxy

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6051 · function

```
ALandscapeProxy * ULandscapeInfo::GetCurrentLevelLandscapeProxy(bool bRegistered) const
```

AST · строки 6051–6071

```
6053 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeInfo::GetCurrentLevelLandscapeProxy)
6055 Объявляет — ALandscapeProxy* LandscapeProxy = nullptr;
6056 Вызывает ForEachLandscapeProxy([&LandscapeProxy, bRegistered](ALandscapeProxy* Proxy) -> bool { if (!bRegistered || (Proxy->GetRootComponent() && Proxy->GetRootComponent()->IsRegistered())) { UWorld* ProxyWorld = Proxy->GetWorld(); if (ProxyWorld && ProxyWorld->GetCurrentLevel() == Proxy->GetOuter()) { LandscapeProxy = Proxy; return false; } } return true; })
6070 Возвращает LandscapeProxy
```

<a id="sym-1451740"></a>

## ULandscapeInfo::GetCurrentLevelLandscapeProxy::__anone42aeb982a02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6057 · function

```
bool ULandscapeInfo::GetCurrentLevelLandscapeProxy::__anone42aeb982a02(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 6057–6069

```
6056 Захват лямбды — [&LandscapeProxy, bRegistered]
6058 Если (!bRegistered || (Proxy->GetRootComponent() && Proxy->GetRootComponent()->IsRegistered()))
6060   Объявляет — UWorld* ProxyWorld = Proxy->GetWorld();
6061   Если (ProxyWorld && ProxyWorld->GetCurrentLevel() == Proxy->GetOuter())
6064     Записывает в LandscapeProxy значение Proxy
6065     Возвращает false
6068 Возвращает true
```

<a id="sym-1451741"></a>

## ULandscapeInfo::GetLandscapeProxy

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6073 · function

```
ALandscapeProxy * ULandscapeInfo::GetLandscapeProxy() const
```

AST · строки 6073–6110

```
6080 Если (LandscapeActor.IsValid())
6082   Объявляет — ALandscape* Landscape = LandscapeActor.Get();
6083   Объявляет — USceneComponent* LandscapeRootComponent = (Landscape != nullptr) ? Landscape->GetRootComponent() : nullptr;
6085   Если ((LandscapeRootComponent != nullptr) && (LandscapeRootComponent->IsRegistered()))
6087     Возвращает Landscape
6092 Если (ALandscapeProxy* Proxy = GetCurrentLevelLandscapeProxy(true))
6094   Возвращает Proxy
6098 Перебор — for (TWeakObjectPtr<ALandscapeStreamingProxy> ProxyPtr : SortedStreamingProxies)
6100   Объявляет — ALandscapeStreamingProxy* Proxy = ProxyPtr.Get();
6101   Объявляет — USceneComponent* ProxyRootComponent = (Proxy != nullptr) ? Proxy->GetRootComponent() : nullptr;
6103   Если ((ProxyRootComponent != nullptr) && (ProxyRootComponent->IsRegistered()))
6105     Возвращает Proxy
6109 Возвращает nullptr
```

<a id="sym-1451742"></a>

## ULandscapeInfo::Reset

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6114 · function

```
void ULandscapeInfo::Reset()
```

AST · строки 6114–6125

```
6116 Вызывает LandscapeActor.Reset()
6118 Вызывает SortedStreamingProxies.Empty()
6119 Вызывает XYtoComponentMap.Empty()
6120 Вызывает XYtoAddCollisionMap.Empty()
```

<a id="sym-1451743"></a>

## ULandscapeInfo::FixupProxiesTransform

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6127 · function

```
void ULandscapeInfo::FixupProxiesTransform(bool bDirty)
```

AST · строки 6127–6189

```
6129 Объявляет — ALandscape* Landscape = LandscapeActor.Get();
6131 Если ((Landscape == nullptr) || (Landscape->GetRootComponent() == nullptr) || !Landscape->GetRootComponent()->IsRegistered())
6135   Завершает вызов без значения
6139 Перебор — for (TWeakObjectPtr<ALandscapeStreamingProxy> ProxyPtr : SortedStreamingProxies)
6141   Объявляет — ALandscapeProxy* Proxy = ProxyPtr.Get();
6142   Если (!Proxy)
6144     Переходит к следующей итерации — continue;
6147   Если (bDirty)
6149     Вызывает Proxy->Modify()
6152   Объявляет — FIntPoint LandscapeSectionOffset = Proxy->GetSectionBase() - Landscape->GetSectionBase();
6153   Объявляет — FIntPoint LandscapeSectionOffsetRem( LandscapeSectionOffset.X % Proxy->ComponentSizeQuads, LandscapeSectionOffset.Y % Proxy->ComponentSizeQuads);
6157   Если (LandscapeSectionOffsetRem.X != 0 || LandscapeSectionOffsetRem.Y != 0)
6159     Объявляет — FIntPoint NewLandscapeSectionOffset = Proxy->GetSectionBase() - LandscapeSectionOffsetRem;
6161     Вызывает UE_LOGF(LogLandscape, Warning, "Landscape section base is not multiple of component size, attempted automated fix: '%ls', %d,%d vs %d,%d.", *Proxy->GetFullName(), Proxy->GetSectionBase().X, Proxy->GetSectionBase().Y, NewLandscapeSectionOffset.X, NewLandscapeSectionOffset.Y)
6164     Вызывает Proxy->SetSectionBase(NewLandscapeSectionOffset)
6168 Объявляет — FTransform LandscapeTM = Landscape->LandscapeActorToWorld();
6170 Перебор — for (TWeakObjectPtr<ALandscapeStreamingProxy> ProxyPtr : SortedStreamingProxies)
6172   Объявляет — ALandscapeProxy* Proxy = ProxyPtr.Get();
6173   Если (!Proxy)
6175     Переходит к следующей итерации — continue;
6178   Объявляет — FTransform ProxyRelativeTM(FVector(Proxy->GetSectionBase()));
6179   Объявляет — FTransform ProxyTransform = ProxyRelativeTM * LandscapeTM;
6181   Если (!Proxy->GetTransform().Equals(ProxyTransform))
6183     Вызывает Proxy->SetActorTransform(ProxyTransform)
6186     Вызывает GEngine->BroadcastOnActorMoved(Proxy)
```

<a id="sym-1451744"></a>

## ULandscapeInfo::UpdateComponentLayerAllowList

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6191 · function

```
void ULandscapeInfo::UpdateComponentLayerAllowList()
```

AST · строки 6191–6201

```
6193 Вызывает ForEachLandscapeProxy([](ALandscapeProxy* Proxy) { for (ULandscapeComponent* Comp : Proxy->LandscapeComponents) { Comp->UpdateLayerAllowListFromPaintedLayers(); } return true; })
```

<a id="sym-1451745"></a>

## ULandscapeInfo::UpdateComponentLayerAllowList::__anone42aeb982b02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6194 · function

```
ULandscapeInfo::UpdateComponentLayerAllowList::__anone42aeb982b02(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 6194–6200

```
6193 Захват лямбды — []
6195 Перебор — for (ULandscapeComponent* Comp : Proxy->LandscapeComponents)
6197   Вызывает Comp->UpdateLayerAllowListFromPaintedLayers()
6199 Возвращает true
```

<a id="sym-1451746"></a>

## ULandscapeInfo::RecreateLandscapeInfo

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6203 · function

```
void ULandscapeInfo::RecreateLandscapeInfo(UWorld * InWorld,bool bMapCheck,bool bKeepRegistrationStatus)
```

AST · строки 6203–6269

```
6205 Вызывает check(InWorld)
6207 Объявляет — ULandscapeInfoMap& LandscapeInfoMap = ULandscapeInfoMap::GetLandscapeInfoMap(InWorld);
6208 Вызывает LandscapeInfoMap.Modify()
6211 Перебор — for (auto& LandscapeInfoPair : LandscapeInfoMap.Map)
6213   Объявляет — ULandscapeInfo* LandscapeInfo = LandscapeInfoPair.Value;
6215   Если (LandscapeInfo != nullptr)
6217     Вызывает LandscapeInfo->Modify()
6221     Вызывает LandscapeInfo->Reset()
6225 Объявляет — TMap<FGuid, TArray<ALandscapeProxy*>> ValidLandscapesMap;
6227 Перебор — for (ALandscapeProxy* Proxy : TActorRange<ALandscapeProxy>(InWorld))
6229   Если (Proxy->GetLevel() && Proxy->GetLevel()->bIsVisible && !Proxy->HasAnyFlags(RF_BeginDestroyed) && IsValid(Proxy) && (!bKeepRegistrationStatus || Proxy->bIsRegisteredWithLandscapeInfo) && !Proxy->IsPendingKillPending())
6236     Вызывает ValidLandscapesMap.FindOrAdd(Proxy->GetLandscapeGuid()).Add(Proxy)
6241 Перебор — for (auto& ValidLandscapesPair : ValidLandscapesMap)
6243   Объявляет — auto& LandscapeList = ValidLandscapesPair.Value;
6244   Перебор — for (ALandscapeProxy* Proxy : LandscapeList)
6247     Вызывает Proxy->CreateLandscapeInfo()->RegisterActor(Proxy, bMapCheck)
6252 Цикл — for (auto It = LandscapeInfoMap.Map.CreateIterator(); It; ++It)
6254   Объявляет — ULandscapeInfo* Info = It.Value();
6256   Если (Info != nullptr && Info->GetLandscapeProxy() == nullptr)
6258     Вызывает Info->MarkAsGarbage()
6259     Вызывает It.RemoveCurrent()
6261   Иначе
6261     Если (Info == nullptr)
6263       Вызывает It.RemoveCurrent()
6268 Вызывает FEditorSupportDelegates::WorldChange.Broadcast()
```

<a id="sym-1451747"></a>

## ULandscapeInfo::Find

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6274 · function

```
ULandscapeInfo * ULandscapeInfo::Find(UWorld * InWorld,const FGuid & LandscapeGuid)
```

AST · строки 6274–6283

```
6276 Объявляет — ULandscapeInfo* LandscapeInfo = nullptr;
6277 Если (InWorld != nullptr && LandscapeGuid.IsValid())
6279   Объявляет — ULandscapeInfoMap& LandscapeInfoMap = ULandscapeInfoMap::GetLandscapeInfoMap(InWorld);
6280   Записывает в LandscapeInfo значение LandscapeInfoMap.Map.FindRef(LandscapeGuid)
6282 Возвращает LandscapeInfo
```

<a id="sym-1451748"></a>

## ULandscapeInfo::FindOrCreate

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6285 · function

```
ULandscapeInfo * ULandscapeInfo::FindOrCreate(UWorld * InWorld,const FGuid & LandscapeGuid)
```

AST · строки 6285–6304

```
6287 Объявляет — ULandscapeInfo* LandscapeInfo = nullptr;
6289 Вызывает check(LandscapeGuid.IsValid())
6290 Вызывает check(InWorld)
6292 Объявляет — ULandscapeInfoMap& LandscapeInfoMap = ULandscapeInfoMap::GetLandscapeInfoMap(InWorld);
6293 Записывает в LandscapeInfo значение LandscapeInfoMap.Map.FindRef(LandscapeGuid)
6295 Если (!LandscapeInfo)
6297   Записывает в LandscapeInfo значение NewObject<ULandscapeInfo>(GetTransientPackage(), NAME_None, RF_Transactional | RF_Transient)
6298   Вызывает LandscapeInfoMap.Modify(false)
6299   Вызывает LandscapeInfo->Initialize(InWorld, LandscapeGuid)
6300   Вызывает LandscapeInfoMap.Map.Add(LandscapeGuid, LandscapeInfo)
6302 Вызывает check(LandscapeInfo)
6303 Возвращает LandscapeInfo
```

<a id="sym-1451749"></a>

## ULandscapeInfo::RemoveLandscapeInfo

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6306 · function

```
int32 ULandscapeInfo::RemoveLandscapeInfo(UWorld * InWorld,const FGuid & LandscapeGuid)
```

AST · строки 6306–6313

```
6308 Вызывает check(LandscapeGuid.IsValid())
6309 Вызывает check(InWorld)
6311 Объявляет — ULandscapeInfoMap& LandscapeInfoMap = ULandscapeInfoMap::GetLandscapeInfoMap(InWorld);
6312 Возвращает LandscapeInfoMap.Map.Remove(LandscapeGuid)
```

<a id="sym-1451750"></a>

## ULandscapeInfo::Initialize

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6315 · function

```
void ULandscapeInfo::Initialize(UWorld * InWorld,const FGuid & InLandscapeGuid)
```

Выполняет присваивание LandscapeGuid из InLandscapeGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6315–6318

```
6317 Записывает в LandscapeGuid значение InLandscapeGuid
```

<a id="sym-1451751"></a>

## ULandscapeInfo::GetSortedStreamingProxies

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6320 · function

```
const TArray<TWeakObjectPtr<ALandscapeStreamingProxy>> & ULandscapeInfo::GetSortedStreamingProxies() const
```

Границы Ctags · строки 6320–6324

```
6322 Вызывает check(Algo::IsSorted(SortedStreamingProxies, UE::Landscape::LandscapeProxySortPredicate))
6323 Возвращает SortedStreamingProxies
```

<a id="sym-1451752"></a>

## ULandscapeInfo::SortStreamingProxies

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6326 · function

```
void ULandscapeInfo::SortStreamingProxies()
```

Передаёт управление SortedStreamingProxies.Sort с аргументами UE::Landscape::LandscapeProxySortPredicate. Сам вызов записан как отдельная инструкция.

AST · строки 6326–6329

```
6328 Вызывает SortedStreamingProxies.Sort(UE::Landscape::LandscapeProxySortPredicate)
```

<a id="sym-1451753"></a>

## ULandscapeInfo::ForEachLandscapeProxy

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6331 · function

```
void ULandscapeInfo::ForEachLandscapeProxy(TFunctionRef<bool (ALandscapeProxy *)> Fn) const
```

AST · строки 6331–6361

```
6333 Если (ALandscape* Landscape = LandscapeActor.Get())
6335   Если (!Landscape->IsPendingKillPending())
6337     Если ( !Fn(Landscape))
6339       Завершает вызов без значения
6346 Объявляет — const TArray <TWeakObjectPtr<ALandscapeStreamingProxy>> SortedStreamingProxiesCopy(SortedStreamingProxies);
6347 Перебор — for (TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxyPtr : SortedStreamingProxiesCopy)
6349   Если (ALandscapeProxy* LandscapeProxy = StreamingProxyPtr.Get())
6351     Если (!LandscapeProxy->IsPendingKillPending())
6353       Если (!Fn(LandscapeProxy))
6355         Завершает вызов без значения
```

<a id="sym-1451754"></a>

## ULandscapeInfo::UpdateNanite

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6363 · function

```
void ULandscapeInfo::UpdateNanite(const ITargetPlatform * InTargetPlatform)
```

AST · строки 6363–6397

```
6365 Объявляет — ALandscape* Landscape = LandscapeActor.Get();
6366 Если (!Landscape)
6368   Завершает вызов без значения
6371 Ветка препроцессора — #if WITH_EDITOR
6372   Если (!Landscape->IsNaniteEnabled() || !GIsEditor)
6374     Завершает вызов без значения
6377   Объявляет — UWorld* World = Landscape->GetWorld();
6378   Объявляет — bool bDoFinishAllNaniteBuildsInFlightNow = false;
6379   Вызывает ForEachLandscapeProxy([&bDoFinishAllNaniteBuildsInFlightNow, InTargetPlatform](ALandscapeProxy* LandscapeProxy) { FGraphEventRef GraphEvent = LandscapeProxy->UpdateNaniteRepresentationAsync(InTargetPlatform); bDoFinishAllNaniteBuildsInFlightNow |= GraphEvent.IsValid(); return true; })
6388   Если ((World != nullptr) && bDoFinishAllNaniteBuildsInFlightNow)
6390     Объявляет — ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>();
6391     Объявляет — const bool bAllNaniteBuildsDone = LandscapeSubsystem->FinishAllNaniteBuildsInFlightNow(ULandscapeSubsystem::EFinishAllNaniteBuildsInFlightFlags::Default);
6393     Вызывает check(bAllNaniteBuildsDone)
```

<a id="sym-1451755"></a>

## ULandscapeInfo::UpdateNanite::__anone42aeb982c02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6380 · function

```
ULandscapeInfo::UpdateNanite::__anone42aeb982c02(ALandscapeProxy* LandscapeProxy)
```

Лямбда AST · строки 6380–6385

```
6379 Захват лямбды — [&bDoFinishAllNaniteBuildsInFlightNow, InTargetPlatform]
6381 Объявляет — FGraphEventRef GraphEvent = LandscapeProxy->UpdateNaniteRepresentationAsync(InTargetPlatform);
6382 Обновляет bDoFinishAllNaniteBuildsInFlightNow операцией |= с GraphEvent.IsValid()
6384 Возвращает true
```

<a id="sym-1451756"></a>

## ULandscapeInfo::IsRegistered

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6399 · function

```
bool ULandscapeInfo::IsRegistered(const ALandscapeProxy * Proxy) const
```

AST · строки 6399–6431

```
6401 Если (Proxy == nullptr)
6402   Возвращает false
6404 Объявляет — bool bResult = false;
6405 Если (Proxy->IsA<ALandscape>())
6407   Записывает в bResult значение (LandscapeActor.Get() == Proxy)
6409 Иначе
6409   Если (const ALandscapeStreamingProxy *StreamingProxy = Cast<ALandscapeStreamingProxy>(Proxy))
6411     Объявляет — TWeakObjectPtr<const ALandscapeStreamingProxy> StreamingProxyPtr = StreamingProxy;
6412     Записывает в bResult значение SortedStreamingProxies.Contains(StreamingProxyPtr)
6415 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6421   Если (Proxy->bIsRegisteredWithLandscapeInfo)
6423     Вызывает check(bResult == Proxy->bIsRegisteredWithLandscapeInfo)
6427   Записывает в bResult значение Proxy->bIsRegisteredWithLandscapeInfo
6430 Возвращает bResult
```

<a id="sym-1451757"></a>

## ULandscapeInfo::RegisterLandscapeActorWithProxyInternal

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6434 · function

```
void ULandscapeInfo::RegisterLandscapeActorWithProxyInternal(ALandscapeProxy * Proxy,bool bMapCheck)
```

AST · строки 6434–6568

```
6436 Объявляет — ALandscape* Landscape = LandscapeActor.Get();
6437 Вызывает check(Landscape)
6439 Если (ALandscapeStreamingProxy* StreamingProxy = Cast<ALandscapeStreamingProxy>(Proxy))
6442   Вызывает check(Landscape->GetLandscapeGuid() == StreamingProxy->GetLandscapeGuid())
6445   Вызывает StreamingProxy->SetLandscapeActor(Landscape)
6447   Ветка препроцессора — #if WITH_EDITOR
6450     Вызывает StreamingProxy->PerformDeferredLayerContentUpdateModesRequest()
6452     Вызывает StreamingProxy->FixupSharedData(Landscape, bMapCheck, true /*bInExecutePostEditChangeProperty*/)
6455   Записывает в Proxy->bIsLandscapeActorRegisteredWithLandscapeInfo значение true
6456   Вызывает FLandscapeGroup::RegisterAllComponentsOnStreamingProxy(StreamingProxy)
6459 Ветка препроцессора — #if WITH_EDITOR
6461   Если (bool bLayerInfoMapChanged = UpdateLayerInfoMap(Proxy))
6465     Вызывает ForEachLandscapeProxy([this, Landscape, bMapCheck](ALandscapeProxy* Proxy) { Proxy->FixupSharedData(Landscape, bMapCheck, true /*bInExecutePostEditChangeProperty*/); return true; })
6472   Если (GIsEditor)
6476     Если (Proxy->LandscapeComponents.Num() > 0 && Proxy->LandscapeComponents[0] == nullptr)
6478       Вызывает Proxy->LandscapeComponents.Empty()
6481     Если (Proxy->WeightmapFixupVersion != Proxy->CurrentVersion)
6483       Вызывает Proxy->FixupWeightmaps()
6487     Если (Proxy->RegistrationCount == 0)
6489       Объявляет — TSet<FGuid> ParentEditLayerGuids;
6490       Вызывает Algo::Transform(Landscape->GetEditLayersConst(), ParentEditLayerGuids, [](const ULandscapeEditLayerBase* EditLayer) { return EditLayer->GetGuid(); })
6493       Объявляет — UWorld* World = Landscape->GetWorld();
6495       Перебор — for (ULandscapeComponent* Component : Proxy->LandscapeComponents)
6497         Если (Component != nullptr)
6499           Если (IsLandscapeEditableWorld())
6501             Вызывает Component->InitializeObsoleteEditLayerData(ParentEditLayerGuids)
6506       Если (IsLandscapeEditableWorld())
6508         Вызывает Proxy->DisplayObsoleteEditLayerMapCheck(Landscape)
6513       Записывает в Proxy->bIsLandscapeActorRegisteredWithLandscapeInfo значение true
6530       Объявляет — const bool bIsLandscapeActor = Proxy == LandscapeActor;
6531       Объявляет — const bool bProxyRequiresNonEditLayerConversion = bIsLandscapeActor ? LandscapeActor->GetEditLayersConst().IsEmpty() : (!Proxy->HasEditLayersDataOnLoad() && !Proxy->LandscapeComponents.IsEmpty());
6533       Если (!LandscapeActor->IsTemplate() && bProxyRequiresNonEditLayerConversion)
6535         Если (bIsLandscapeActor)
6537           Вызывает UE_LOGF(LogLandscape, Log, "RegisterLandscapeActorWithProxyInternal: Automatically enabling edit layers on ALandscape: %ls", *Proxy->GetFullName())
6541           Вызывает LandscapeActor->ConvertNonEditLayerLandscape()
6542           Вызывает check(!LandscapeActor->GetEditLayers().IsEmpty())
6544         Иначе
6546           Вызывает UE_LOGF(LogLandscape, Log, "RegisterLandscapeActorWithProxyInternal: Automatically enabling edit layers on Proxy: %ls", *Proxy->GetFullName())
6550           Вызывает LandscapeActor->CopyOldDataToDefaultLayer(Proxy)
6553           Вызывает check(!Proxy->LandscapeComponents.IsEmpty() && (Proxy->LandscapeComponents[0] != nullptr) && Proxy->LandscapeComponents[0]->HasLayersData())
6556         Вызывает Proxy->RemoveXYOffsets()
6557         Вызывает Proxy->ValidateProxyLayersWeightmapUsage()
6560         Вызывает MarkObjectDirty(/*InObject = */ Proxy, /*bInForceResave =*/ true, /*InLandscapeOverride =*/ Landscape)
6565   Записывает в Proxy->bIsLandscapeActorRegisteredWithLandscapeInfo значение true
6566   Операция — Proxy->RegistrationCount++
```

<a id="sym-1451758"></a>

## ULandscapeInfo::RegisterLandscapeActorWithProxyInternal::__anone42aeb982d02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6466 · function

```
ULandscapeInfo::RegisterLandscapeActorWithProxyInternal::__anone42aeb982d02(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 6466–6469

```
6465 Захват лямбды — [this, Landscape, bMapCheck]
6467 Вызывает Proxy->FixupSharedData(Landscape, bMapCheck, true /*bInExecutePostEditChangeProperty*/)
6468 Возвращает true
```

<a id="sym-1451759"></a>

## ULandscapeInfo::RegisterLandscapeActorWithProxyInternal::__anone42aeb982e02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6490 · function

```
ULandscapeInfo::RegisterLandscapeActorWithProxyInternal::__anone42aeb982e02(const ULandscapeEditLayerBase* EditLayer)
```

Лямбда AST · строки 6490–6490

```
6490 Захват лямбды — []
6490 Возвращает EditLayer->GetGuid()
```

<a id="sym-1451760"></a>

## ULandscapeInfo::RegisterActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6570 · function

```
void ULandscapeInfo::RegisterActor(ALandscapeProxy * Proxy,bool bMapCheck,bool bUpdateAllAddCollisions)
```

AST · строки 6570–6704

```
6572 Объявляет — UWorld* OwningWorld = Proxy->GetWorld();
6574 Вызывает checkSlow(Proxy)
6575 Вызывает check(Proxy->GetLandscapeGuid().IsValid())
6576 Вызывает check(LandscapeGuid.IsValid())
6580 Если (GetLandscapeProxy() == nullptr)
6582   Записывает в ComponentSizeQuads значение Proxy->ComponentSizeQuads
6583   Записывает в ComponentNumSubsections значение Proxy->NumSubsections
6584   Записывает в SubsectionSizeQuads значение Proxy->SubsectionSizeQuads
6588 Вызывает check(LandscapeGuid == Proxy->GetLandscapeGuid())
6589 Вызывает check(ComponentSizeQuads == Proxy->ComponentSizeQuads)
6590 Вызывает check(ComponentNumSubsections == Proxy->NumSubsections)
6591 Вызывает check(SubsectionSizeQuads == Proxy->SubsectionSizeQuads)
6594 Если (ALandscape* Landscape = Cast<ALandscape>(Proxy))
6596   Ветка препроцессора — #if WITH_EDITORONLY_DATA
6597     Объявляет — USceneComponent* Root = Proxy->GetRootComponent();
6598     Если (Root)
6600       Записывает в DrawScale значение Root->GetRelativeScale3D()
6601       Записывает в bDrawScaleSetByActor значение true
6605   Если (!LandscapeActor.IsValid())
6607     Записывает в LandscapeActor значение Landscape
6609     Ветка препроцессора — #if WITH_EDITOR
6610       Вызывает UPackage::PackageMarkedDirtyEvent.AddWeakLambda(this, [this](UPackage* Pkg, bool bIsDirty) { OnMarkPackageDirty(Pkg, bIsDirty); })
6613       Вызывает UpdateLayerInfoMap(LandscapeActor.Get())
6616       Перебор — for (TScriptInterface<ILandscapeSplineInterface> SplineActor : SplineActors)
6618         Вызывает SplineActor->UpdateSharedProperties(this)
6622       Объявляет — bool bIsLockLocation = LandscapeActor->IsLockLocation();
6623       Обновляет bIsLockLocation операцией |= с OwningWorld != nullptr ? OwningWorld->WorldComposition != nullptr : false
6624       Вызывает LandscapeActor->SetLockLocation(bIsLockLocation)
6627     Ветка препроцессора — #if WITH_EDITORONLY_DATA
6628       Записывает в Landscape->bIsRegisteredWithLandscapeInfo значение true
6632     Вызывает RegisterLandscapeActorWithProxyInternal(Landscape, bMapCheck)
6633     Перебор — for (TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxyPtr : SortedStreamingProxies)
6635       Если (ALandscapeStreamingProxy* StreamingProxy = StreamingProxyPtr.Get())
6637         Вызывает RegisterLandscapeActorWithProxyInternal(StreamingProxy, bMapCheck)
6641   Иначе
6641     Если (LandscapeActor != Landscape)
6643       Вызывает UE_LOGF(LogLandscape, Warning, "Multiple landscape actors with the same GUID detected: %ls vs %ls", *LandscapeActor->GetPathName(), *Landscape->GetPathName())
6645   Ветка препроцессора — #if WITH_EDITORONLY_DATA
6646     Записывает в Landscape->bIsRegisteredWithLandscapeInfo значение true
6649 Иначе
6651   Ветка препроцессора — #if WITH_EDITORONLY_DATA
6652     Если (!bDrawScaleSetByActor)
6654       Объявляет — USceneComponent* Root = Proxy->GetRootComponent();
6655       Если (Root)
6657         Записывает в DrawScale значение Root->GetRelativeScale3D()
6663   Объявляет — ALandscapeStreamingProxy* StreamingProxy = CastChecked<ALandscapeStreamingProxy>(Proxy);
6664   Объявляет — TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxyPtr = StreamingProxy;
6665   Если (!SortedStreamingProxies.Contains(StreamingProxyPtr))
6669     Объявляет — uint32 InsertIndex = Algo::LowerBound(SortedStreamingProxies, StreamingProxyPtr, UE::Landscape::LandscapeProxySortPredicate);
6670     Вызывает SortedStreamingProxies.Insert(StreamingProxyPtr, InsertIndex)
6673   Ветка препроцессора — #if WITH_EDITORONLY_DATA
6674     Записывает в StreamingProxy->bIsRegisteredWithLandscapeInfo значение true
6678   Если (LandscapeActor.IsValid())
6680     Вызывает RegisterLandscapeActorWithProxyInternal(StreamingProxy, bMapCheck)
6684 Ветка препроцессора — #if WITH_EDITOR
6685   Если (bUpdateAllAddCollisions)
6687     Вызывает UpdateAllAddCollisions()
6689   Вызывает RegisterSplineActor(Proxy)
6695 Цикл — for (int32 CompIdx = 0; CompIdx < Proxy->LandscapeComponents.Num(); ++CompIdx)
6697   Вызывает RegisterActorComponent(Proxy->LandscapeComponents[CompIdx], bMapCheck)
6700 Перебор — for (ULandscapeHeightfieldCollisionComponent* CollComp : Proxy->CollisionComponents)
6702   Вызывает RegisterCollisionComponent(CollComp)
```

<a id="sym-1451761"></a>

## ULandscapeInfo::RegisterActor::__anone42aeb982f02

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6610 · function

```
ULandscapeInfo::RegisterActor::__anone42aeb982f02(UPackage* Pkg, bool bIsDirty)
```

Лямбда AST · строки 6610–6610

```
6610 Захват лямбды — [this]
6610 Вызывает OnMarkPackageDirty(Pkg, bIsDirty)
```

<a id="sym-1451762"></a>

## ULandscapeInfo::UnregisterActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6706 · function

```
void ULandscapeInfo::UnregisterActor(ALandscapeProxy * Proxy)
```

AST · строки 6706–6772

```
6708 Объявляет — UWorld* OwningWorld = Proxy->GetWorld();
6709 Если (ALandscape* Landscape = Cast<ALandscape>(Proxy))
6715   Если (LandscapeActor.Get() == Landscape)
6717     Записывает в LandscapeActor значение nullptr
6718     Вызывает UPackage::PackageMarkedDirtyEvent.RemoveAll(this)
6722   Перебор — for (TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxyPtr : SortedStreamingProxies)
6724     Если (ALandscapeStreamingProxy* StreamingProxy = StreamingProxyPtr.Get())
6726       Вызывает StreamingProxy->SetLandscapeActor(LandscapeActor.Get())
6730 Иначе
6732   Объявляет — ALandscapeStreamingProxy* StreamingProxy = CastChecked<ALandscapeStreamingProxy>(Proxy);
6733   Объявляет — TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxyPtr = StreamingProxy;
6734   Вызывает SortedStreamingProxies.Remove(StreamingProxyPtr)
6736   Вызывает FLandscapeGroup::UnregisterAllComponentsOnStreamingProxy(StreamingProxy)
6739 Ветка препроцессора — #if WITH_EDITOR
6740   Вызывает UnregisterSplineActor(Proxy)
6744 Цикл — for (int32 CompIdx = 0; CompIdx < Proxy->LandscapeComponents.Num(); ++CompIdx)
6746   Объявляет — ULandscapeComponent* Component = Proxy->LandscapeComponents[CompIdx];
6747   Если (Component)
6749     Вызывает UnregisterActorComponent(Component)
6752 Вызывает XYtoComponentMap.Compact()
6754 Перебор — for (ULandscapeHeightfieldCollisionComponent* CollComp : Proxy->CollisionComponents)
6756   Если (CollComp)
6758     Вызывает UnregisterCollisionComponent(CollComp)
6761 Вызывает XYtoCollisionComponentMap.Compact()
6763 Ветка препроцессора — #if WITH_EDITOR
6764   Вызывает UpdateLayerInfoMap()
6765   Вызывает UpdateAllAddCollisions()
6768 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6769   Записывает в Proxy->bIsRegisteredWithLandscapeInfo значение false
6771 Записывает в Proxy->bIsLandscapeActorRegisteredWithLandscapeInfo значение false
```

<a id="sym-1451763"></a>

## ULandscapeInfo::GetTargetLayerBlendGroups

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6775 · function

```
TArray<FTargetLayerBlendGroup> ULandscapeInfo::GetTargetLayerBlendGroups() const
```

AST · строки 6775–6802

```
6777 Объявляет — TArray<FTargetLayerBlendGroup> BlendGroups;
6778 Перебор — for (const FLandscapeInfoLayerSettings& LayerSettings : Layers)
6780   Если (LayerSettings.LayerInfoObj != nullptr)
6782     Если (LayerSettings.LayerInfoObj->GetBlendMethod() != ELandscapeTargetLayerBlendMethod::None)
6784       Объявляет — FTargetLayerBlendGroup* BlendGroup = BlendGroups.FindByPredicate([&LayerSettings](const FTargetLayerBlendGroup& InGroup) { return (InGroup.GetBlendMethod() == LayerSettings.LayerInfoObj->GetBlendMethod()) && (InGroup.GetName() == LayerSettings.LayerInfoObj->GetBlendGroup()); });
6790       Если (BlendGroup == nullptr)
6792         Записывает в BlendGroup значение &BlendGroups.Add_GetRef(FTargetLayerBlendGroup(LayerSettings.LayerInfoObj->GetBlendGroup(), LayerSettings.LayerInfoObj->GetBlendMethod(), { LayerSettings.LayerInfoObj }))
6795       Вызывает BlendGroup->TargetLayers.Add(LayerSettings.LayerInfoObj)
6801 Возвращает BlendGroups
```

<a id="sym-1451764"></a>

## ULandscapeInfo::GetTargetLayerBlendGroups::__anone42aeb983002

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6785 · function

```
ULandscapeInfo::GetTargetLayerBlendGroups::__anone42aeb983002(const FTargetLayerBlendGroup& InGroup)
```

Лямбда AST · строки 6785–6788

```
6784 Захват лямбды — [&LayerSettings]
6786 Возвращает (InGroup.GetBlendMethod() == LayerSettings.LayerInfoObj->GetBlendMethod()) && (InGroup.GetName() == LayerSettings.LayerInfoObj->GetBlendGroup())
```

<a id="sym-1451765"></a>

## ULandscapeInfo::GetBlendGroupForTargetLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6804 · function

```
TOptional<FTargetLayerBlendGroup> ULandscapeInfo::GetBlendGroupForTargetLayer(ULandscapeLayerInfoObject * InLayerInfo) const
```

AST · строки 6804–6818

```
6806 Объявляет — TOptional<FTargetLayerBlendGroup> BlendGroup;
6808 Объявляет — TArray<FTargetLayerBlendGroup> BlendGroups = GetTargetLayerBlendGroups();
6809 Если (FTargetLayerBlendGroup* FoundBlendGroup = BlendGroups.FindByPredicate([InLayerInfo](const FTargetLayerBlendGroup& InGroup) { return InGroup.GetTargetLayers().Contains(InLayerInfo); }))
6814   Записывает в BlendGroup значение *FoundBlendGroup
6817 Возвращает BlendGroup
```

<a id="sym-1451766"></a>

## ULandscapeInfo::GetBlendGroupForTargetLayer::__anone42aeb983102

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6810 · function

```
ULandscapeInfo::GetBlendGroupForTargetLayer::__anone42aeb983102(const FTargetLayerBlendGroup& InGroup)
```

Лямбда AST · строки 6810–6812

```
6809 Захват лямбды — [InLayerInfo]
6811 Возвращает InGroup.GetTargetLayers().Contains(InLayerInfo)
```

<a id="sym-1451767"></a>

## ULandscapeInfo::CreateSplineActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6820 · function

```
ALandscapeSplineActor * ULandscapeInfo::CreateSplineActor(const FVector & Location)
```

AST · строки 6820–6838

```
6822 Вызывает check(LandscapeActor.Get())
6823 Объявляет — UWorld* World = LandscapeActor->GetWorld();
6824 Вызывает check(World)
6825 Объявляет — FActorSpawnParameters SpawnParams;
6826 Записывает в SpawnParams.OverrideLevel значение LandscapeActor->GetLevel()
6827 Записывает в SpawnParams.bNoFail значение true
6828 Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transactional
6829 Объявляет — ALandscapeSplineActor* SplineActor = World->SpawnActor<ALandscapeSplineActor>(Location, FRotator::ZeroRotator, SpawnParams);
6830 Вызывает SplineActor->GetSharedProperties(this)
6831 Вызывает SplineActor->GetSplinesComponent()->ShowSplineEditorMesh(true)
6832 Вызывает SplineActor->SetIsSpatiallyLoaded(AreNewLandscapeActorsSpatiallyLoaded())
6834 Вызывает FActorLabelUtilities::SetActorLabelUnique(SplineActor, ALandscapeSplineActor::StaticClass()->GetName())
6836 Вызывает RegisterSplineActor(SplineActor)
6837 Возвращает SplineActor
```

<a id="sym-1451768"></a>

## ULandscapeInfo::ForAllSplineActors

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6840 · function

```
void ULandscapeInfo::ForAllSplineActors(TFunctionRef<void (TScriptInterface<ILandscapeSplineInterface>)> Fn) const
```

AST · строки 6840–6846

```
6842 Перебор — for (const TScriptInterface<ILandscapeSplineInterface>& SplineActor : SplineActors)
6844   Вызывает Fn(SplineActor)
```

<a id="sym-1451769"></a>

## ULandscapeInfo::GetSplineActors

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6848 · function

```
TArray<TScriptInterface<ILandscapeSplineInterface>> ULandscapeInfo::GetSplineActors() const
```

AST · строки 6848–6852

```
6850 Объявляет — TArray<TScriptInterface<ILandscapeSplineInterface>> CopySplineActors(SplineActors);
6851 Возвращает MoveTemp(CopySplineActors)
```

<a id="sym-1451770"></a>

## ULandscapeInfo::RegisterSplineActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6854 · function

```
void ULandscapeInfo::RegisterSplineActor(TScriptInterface<ILandscapeSplineInterface> SplineActor)
```

AST · строки 6854–6878

```
6856 Вызывает Modify()
6860 Объявляет — auto SortPredicate = [](const TScriptInterface<ILandscapeSplineInterface>& A, const TScriptInterface<ILandscapeSplineInterface>& B) { return Cast<UObject>(A.GetInterface())->GetPathName() < Cast<UObject>(B.GetInterface())->GetPathName(); };
6866 Объявляет — const int32 LBoundIdx = Algo::LowerBound(SplineActors, SplineActor, SortPredicate);
6867 Если (LBoundIdx == SplineActors.Num() || SplineActors[LBoundIdx] != SplineActor)
6869   Вызывает SplineActors.Insert(SplineActor, LBoundIdx)
6872 Вызывает SplineActor->UpdateSharedProperties(this)
6874 Если (SplineActor->GetSplinesComponent())
6876   Вызывает RequestSplineLayerUpdate()
```

<a id="sym-1451771"></a>

## ULandscapeInfo::RegisterSplineActor::__anone42aeb983202

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6861 · function

```
ULandscapeInfo::RegisterSplineActor::__anone42aeb983202(const TScriptInterface<ILandscapeSplineInterface>& A, const TScriptInterface<ILandscapeSplineInterface>& B)
```

Лямбда AST · строки 6861–6863

```
6860 Захват лямбды — []
6862 Возвращает Cast<UObject>(A.GetInterface())->GetPathName() < Cast<UObject>(B.GetInterface())->GetPathName()
```

<a id="sym-1451772"></a>

## ULandscapeInfo::UnregisterSplineActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6880 · function

```
void ULandscapeInfo::UnregisterSplineActor(TScriptInterface<ILandscapeSplineInterface> SplineActor)
```

AST · строки 6880–6889

```
6882 Вызывает Modify()
6883 Вызывает SplineActors.Remove(SplineActor)
6885 Если (SplineActor->GetSplinesComponent())
6887   Вызывает RequestSplineLayerUpdate()
```

<a id="sym-1451773"></a>

## ULandscapeInfo::UpdateRegistrationForSplineActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6891 · function

```
void ULandscapeInfo::UpdateRegistrationForSplineActor(UWorld * InWorld,TScriptInterface<ILandscapeSplineInterface> InSplineActor)
```

AST · строки 6891–6922

```
6893 Если (InWorld == nullptr)
6894   Завершает вызов без значения
6896 Объявляет — ULandscapeInfoMap& LandscapeInfoMap = ULandscapeInfoMap::GetLandscapeInfoMap(InWorld);
6897 Объявляет — FGuid SplineLandscapeGUID = InSplineActor->GetLandscapeGuid();
6900 Перебор — for (const auto& pair : LandscapeInfoMap.Map)
6902   Объявляет — ULandscapeInfo* LandscapeInfo = pair.Value;
6905   Если ((LandscapeInfo->LandscapeGuid != SplineLandscapeGUID) && LandscapeInfo->SplineActors.Contains(InSplineActor))
6908     Вызывает LandscapeInfo->UnregisterSplineActor(InSplineActor)
6913 Если (SplineLandscapeGUID.IsValid())
6915   Объявляет — ULandscapeInfo* LandscapeInfo = InSplineActor->GetLandscapeInfo();
6916   Вызывает check(LandscapeInfo)
6917   Если (!LandscapeInfo->SplineActors.Contains(InSplineActor))
6919     Вызывает LandscapeInfo->RegisterSplineActor(InSplineActor)
```

<a id="sym-1451774"></a>

## ULandscapeInfo::RequestSplineLayerUpdate

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6924 · function

```
void ULandscapeInfo::RequestSplineLayerUpdate()
```

AST · строки 6924–6930

```
6926 Если (LandscapeActor.IsValid())
6928   Вызывает LandscapeActor->RequestSplineLayerUpdate()
```

<a id="sym-1451775"></a>

## ULandscapeInfo::ForceLayersFullUpdate

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6932 · function

```
void ULandscapeInfo::ForceLayersFullUpdate()
```

AST · строки 6932–6938

```
6934 Если (LandscapeActor.IsValid())
6936   Вызывает LandscapeActor->ForceLayersFullUpdate()
```

<a id="sym-1451776"></a>

## ULandscapeInfo::RegisterCollisionComponent

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6941 · function

```
void ULandscapeInfo::RegisterCollisionComponent(ULandscapeHeightfieldCollisionComponent * Component)
```

AST · строки 6941–6958

```
6943 Если (Component == nullptr || !Component->IsRegistered())
6945   Завершает вызов без значения
6948 Объявляет — FIntPoint ComponentKey = Component->GetSectionBase() / Component->CollisionSizeQuads;
6949 Объявляет — auto RegisteredComponent = XYtoCollisionComponentMap.FindRef(ComponentKey);
6951 Если (RegisteredComponent != Component)
6953   Если (RegisteredComponent == nullptr)
6955     Вызывает XYtoCollisionComponentMap.Add(ComponentKey, Component)
```

<a id="sym-1451777"></a>

## ULandscapeInfo::UnregisterCollisionComponent

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6960 · function

```
void ULandscapeInfo::UnregisterCollisionComponent(ULandscapeHeightfieldCollisionComponent * Component)
```

AST · строки 6960–6972

```
6962 Если (ensure(Component))
6964   Объявляет — FIntPoint ComponentKey = Component->GetSectionBase() / Component->CollisionSizeQuads;
6965   Объявляет — auto RegisteredComponent = XYtoCollisionComponentMap.FindRef(ComponentKey);
6967   Если (RegisteredComponent == Component)
6969     Вызывает XYtoCollisionComponentMap.Remove(ComponentKey)
```

<a id="sym-1451778"></a>

## ULandscapeInfo::GetOverlappedComponents

Source/Runtime/Landscape/Private/Landscape.cpp, строка 6975 · function

```
bool ULandscapeInfo::GetOverlappedComponents(const FTransform & InAreaWorldTransform,const FBox2D & InAreaExtents,TMap<FIntPoint,ULandscapeComponent * > & OutOverlappedComponents,FIntRect & OutComponentIndicesBoundingRect)
```

AST · строки 6975–7034

```
6978 Если (!LandscapeActor.IsValid())
6980   Возвращает false
6983 Объявляет — FIntRect EffectiveBoundingIndices;
6986 Если (!InAreaExtents.bIsValid)
6988   Вызывает OutOverlappedComponents.Reserve(XYtoComponentMap.Num())
6989   Перебор — for (const TPair<FIntPoint, ULandscapeComponent*>& XYComponentPair : XYtoComponentMap)
6991     Вызывает EffectiveBoundingIndices.Union(FIntRect(XYComponentPair.Key, XYComponentPair.Key + FIntPoint(1)))
6992     Вызывает OutOverlappedComponents.Add(XYComponentPair)
6995 Иначе
6998   Объявляет — FVector Extremas[4];
6999   Объявляет — const FTransform& LandscapeTransform = LandscapeActor->GetTransform();
7000   Записывает в Extremas[0] значение LandscapeTransform.InverseTransformPosition(InAreaWorldTransform.TransformPosition(FVector(InAreaExtents.Min.X, InAreaExtents.Min.Y, 0.0)))
7001   Записывает в Extremas[1] значение LandscapeTransform.InverseTransformPosition(InAreaWorldTransform.TransformPosition(FVector(InAreaExtents.Min.X, InAreaExtents.Max.Y, 0.0)))
7002   Записывает в Extremas[2] значение LandscapeTransform.InverseTransformPosition(InAreaWorldTransform.TransformPosition(FVector(InAreaExtents.Max.X, InAreaExtents.Min.Y, 0.0)))
7003   Записывает в Extremas[3] значение LandscapeTransform.InverseTransformPosition(InAreaWorldTransform.TransformPosition(FVector(InAreaExtents.Max.X, InAreaExtents.Max.Y, 0.0)))
7004   Объявляет — FBox LocalExtents(Extremas, 4);
7007   Объявляет — FIntRect BoundingIndices;
7008   Записывает в BoundingIndices.Min значение FIntPoint(FMath::FloorToInt32(LocalExtents.Min.X / ComponentSizeQuads), FMath::FloorToInt32(LocalExtents.Min.Y / ComponentSizeQuads))
7010   Записывает в BoundingIndices.Max значение FIntPoint(FMath::FloorToInt32(LocalExtents.Max.X / ComponentSizeQuads), FMath::FloorToInt32(LocalExtents.Max.Y / ComponentSizeQuads)) + FIntPoint(1)
7013   Цикл — for (int32 KeyY = BoundingIndices.Min.Y; KeyY < BoundingIndices.Max.Y; ++KeyY)
7015     Цикл — for (int32 KeyX = BoundingIndices.Min.X; KeyX < BoundingIndices.Max.X; ++KeyX)
7017       Объявляет — FIntPoint Key(KeyX, KeyY);
7018       Если (ULandscapeComponent* Component = XYtoComponentMap.FindRef(Key))
7020         Вызывает EffectiveBoundingIndices.Union(FIntRect(Key, Key + FIntPoint(1)))
7021         Вызывает OutOverlappedComponents.Add(Key, Component)
7027 Если (OutOverlappedComponents.IsEmpty())
7029   Возвращает false
7032 Записывает в OutComponentIndicesBoundingRect значение EffectiveBoundingIndices
7033 Возвращает true
```

<a id="sym-1451779"></a>

## ULandscapeInfo::RegisterActorComponent

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7036 · function

```
void ULandscapeInfo::RegisterActorComponent(ULandscapeComponent * Component,bool bMapCheck)
```

AST · строки 7036–7112

```
7039 Если (Component == nullptr || Component->IsRegistered() == false)
7042   Завершает вызов без значения
7045 Вызывает check(Component)
7047 Объявляет — FIntPoint ComponentKey = Component->GetSectionBase() / Component->ComponentSizeQuads;
7048 Объявляет — ULandscapeComponent* RegisteredComponent = XYtoComponentMap.FindRef(ComponentKey);
7050 Если (RegisteredComponent != Component)
7052   Если (RegisteredComponent == nullptr)
7054     Вызывает XYtoComponentMap.Add(ComponentKey, Component)
7055     Записывает в RegisteredComponent значение Component
7057   Иначе
7057     Если (bMapCheck)
7059       Ветка препроцессора — #if WITH_EDITOR
7060         Объявляет — ALandscapeProxy* OurProxy = Component->GetLandscapeProxy();
7061         Объявляет — ALandscapeProxy* ExistingProxy = RegisteredComponent->GetLandscapeProxy();
7062         Объявляет — FFormatNamedArguments Arguments;
7063         Вызывает Arguments.Add(TEXT("ProxyName1"), FText::FromString(OurProxy->GetName()))
7064         Вызывает Arguments.Add(TEXT("LevelName1"), FText::FromString(OurProxy->GetLevel()->GetOutermost()->GetName()))
7065         Вызывает Arguments.Add(TEXT("ProxyName2"), FText::FromString(ExistingProxy->GetName()))
7066         Вызывает Arguments.Add(TEXT("LevelName2"), FText::FromString(ExistingProxy->GetLevel()->GetOutermost()->GetName()))
7067         Вызывает Arguments.Add(TEXT("XLocation"), Component->GetSectionBase().X)
7068         Вызывает Arguments.Add(TEXT("YLocation"), Component->GetSectionBase().Y)
7069         Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(OurProxy, FText::FromString(OurProxy->GetActorNameOrLabel()))) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_LandscapeComponentPostLoad_Warning", "Landscape {ProxyName1} of {LevelName1} has overlapping render components with {ProxyName2} of {LevelName2} at location ({XLocation}, {YLocation})."), Arguments))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_RemoveDuplicateLandscapeComponent", "Delete Duplicate"), LOCTEXT("MapCheck_RemoveDuplicateLandscapeComponentDesc", "Deletes the duplicate landscape component."), FOnActionTokenExecuted::CreateUObject(OurProxy, &ALandscapeProxy::RemoveOverlappingComponent, Component), true)) ->AddToken(FMapErrorToken::Create(FMapErrors::LandscapeComponentPostLoad_Warning))
7076         Вызывает FMessageLog("MapCheck").Open(EMessageSeverity::Warning)
7079     Иначе
7082       Вызывает UE_LOGF(LogLandscape, Warning, "Landscape component '%ls' overlaps with '%ls' at location (%d, %d).", *Component->GetPathName(), *RegisteredComponent->GetPathName(), Component->GetSectionBase().X, Component->GetSectionBase().Y)
7088 Ветка препроцессора — #if WITH_EDITOR
7090   Если (Component->EditToolRenderData.SelectedType)
7092     Если (Component->EditToolRenderData.SelectedType & FLandscapeEditToolRenderData::ST_COMPONENT)
7094       Вызывает SelectedComponents.Add(Component)
7096     Иначе
7096       Если (Component->EditToolRenderData.SelectedType & FLandscapeEditToolRenderData::ST_REGION)
7098         Вызывает SelectedRegionComponents.Add(Component)
7105   Если (RegisteredComponent == Component && Component->GetLayerUpdateFlagPerMode() != 0)
7107     Вызывает Component->RequestLayersContentUpdateOnLandscape((ELandscapeLayerUpdateMode)Component->GetLayerUpdateFlagPerMode())
7111 Вызывает XYComponentBounds.Include(ComponentKey)
```

<a id="sym-1451780"></a>

## ULandscapeInfo::UnregisterActorComponent

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7114 · function

```
void ULandscapeInfo::UnregisterActorComponent(ULandscapeComponent * Component)
```

AST · строки 7114–7137

```
7116 Если (ensure(Component))
7118   Объявляет — FIntPoint ComponentKey = Component->GetSectionBase() / Component->ComponentSizeQuads;
7119   Объявляет — ULandscapeComponent* RegisteredComponent = XYtoComponentMap.FindRef(ComponentKey);
7121   Если (RegisteredComponent == Component)
7123     Вызывает XYtoComponentMap.Remove(ComponentKey)
7126   Вызывает SelectedComponents.Remove(Component)
7127   Вызывает SelectedRegionComponents.Remove(Component)
7130   Записывает в XYComponentBounds значение FIntRect(MAX_int32, MAX_int32, MIN_int32, MIN_int32)
7132   Перебор — for (const TPair<FIntPoint, ULandscapeComponent*>& XYComponentPair : XYtoComponentMap)
7134     Вызывает XYComponentBounds.Include(XYComponentPair.Key)
```

<a id="sym-1451781"></a>

## LandscapeInfoBoundsHelper::AccumulateComponentBounds

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7142 · function

```
void LandscapeInfoBoundsHelper::AccumulateComponentBounds(TConstArrayView<TObjectPtr<ComponentClass>> InComponents,FBox & InOutBounds)
```

AST · строки 7142–7156

```
7144 Перебор — for (TObjectPtr<ComponentClass> Component : InComponents)
7146   Если ((Component != nullptr) && Component->IsRegistered())
7149     Объявляет — const FBox& ComponentBox = Component->Bounds.GetBox();
7150     Если (ComponentBox.IsValid && ComponentBox.GetSize() != FVector::Zero())
7152       Обновляет InOutBounds операцией += с ComponentBox
7155 Операция — ;
```

<a id="sym-1451782"></a>

## LandscapeInfoBoundsHelper::AccumulateBounds

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7158 · function

```
void LandscapeInfoBoundsHelper::AccumulateBounds(const ALandscapeProxy * InLandscapeProxy,FBox & InOutBounds)
```

AST · строки 7158–7165

```
7160 Объявляет — FBox LandscapeProxyBounds = InLandscapeProxy->GetProxyBounds();
7161 Если (LandscapeProxyBounds.IsValid && LandscapeProxyBounds.GetSize() != FVector::Zero())
7163   Обновляет InOutBounds операцией += с LandscapeProxyBounds
```

<a id="sym-1451783"></a>

## ALandscapeProxy::GetProxyBounds

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7168 · function

```
FBox ALandscapeProxy::GetProxyBounds() const
```

AST · строки 7168–7178

```
7170 Объявляет — FBox Bounds(EForceInit::ForceInit);
7174 Вызывает LandscapeInfoBoundsHelper::AccumulateComponentBounds(MakeConstArrayView(LandscapeComponents), Bounds)
7175 Вызывает LandscapeInfoBoundsHelper::AccumulateComponentBounds(MakeConstArrayView(CollisionComponents), Bounds)
7177 Возвращает Bounds
```

<a id="sym-1451784"></a>

## ULandscapeInfo::GetLoadedBounds

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7180 · function

```
FBox ULandscapeInfo::GetLoadedBounds() const
```

AST · строки 7180–7211

```
7182 Объявляет — FBox Bounds(EForceInit::ForceInit);
7184 Если (LandscapeActor.IsValid())
7186   Вызывает LandscapeInfoBoundsHelper::AccumulateBounds(LandscapeActor.Get(), Bounds)
7191 Объявляет — TSet<ALandscapeProxy*> LoadedProxies;
7192 Цикл — for (auto It = XYtoComponentMap.CreateConstIterator(); It; ++It)
7194   Если (!It.Value())
7196     Переходит к следующей итерации — continue;
7199   Если (ALandscapeProxy* Proxy = Cast<ALandscapeProxy>(It.Value()->GetOwner()))
7201     Вызывает LoadedProxies.Add(Proxy)
7205 Перебор — for (ALandscapeProxy* Proxy : LoadedProxies)
7207   Вызывает LandscapeInfoBoundsHelper::AccumulateBounds(Proxy, Bounds)
7210 Возвращает Bounds
```

<a id="sym-1451785"></a>

## ULandscapeInfo::GetCompleteBounds

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7214 · function

```
FBox ULandscapeInfo::GetCompleteBounds() const
```

AST · строки 7214–7245

```
7216 Объявляет — ALandscape* Landscape = LandscapeActor.Get();
7219 Если (!Landscape || !Landscape->GetWorld() || !Landscape->GetWorld()->GetWorldPartition())
7221   Возвращает GetLoadedBounds()
7224 Объявляет — FBox Bounds(EForceInit::ForceInit);
7226 Вызывает FWorldPartitionHelpers::ForEachActorDescInstance<ALandscapeProxy>(Landscape->GetWorld()->GetWorldPartition(), [this, &Bounds, Landscape](const FWorldPartitionActorDescInstance* ActorDescInstance) { FLandscapeActorDesc* LandscapeActorDesc = (FLandscapeActorDesc*)ActorDescInstance->GetActorDesc(); ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(ActorDescInstance->GetActor()); // Prioritize loaded bounds, as the bounds in the actor desc might not be up-to-date if(LandscapeProxy && (LandscapeProxy->GetGridGuid() == LandscapeGuid)) { LandscapeInfoBoundsHelper::AccumulateBounds(LandscapeProxy, Bounds); } else if (LandscapeActorDesc->GridGuid == LandscapeGuid) { Bounds += LandscapeActorDesc->GetEditorBounds(); } return true; })
7244 Возвращает Bounds
```

<a id="sym-1451786"></a>

## ULandscapeInfo::GetCompleteBounds::__anone42aeb983302

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7227 · function

```
ULandscapeInfo::GetCompleteBounds::__anone42aeb983302(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 7227–7242

```
7226 Захват лямбды — [this, &Bounds, Landscape]
7228 Объявляет — FLandscapeActorDesc* LandscapeActorDesc = (FLandscapeActorDesc*)ActorDescInstance->GetActorDesc();
7229 Объявляет — ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(ActorDescInstance->GetActor());
7232 Если (LandscapeProxy && (LandscapeProxy->GetGridGuid() == LandscapeGuid))
7234   Вызывает LandscapeInfoBoundsHelper::AccumulateBounds(LandscapeProxy, Bounds)
7236 Иначе
7236   Если (LandscapeActorDesc->GridGuid == LandscapeGuid)
7238     Обновляет Bounds операцией += с LandscapeActorDesc->GetEditorBounds()
7241 Возвращает true
```

<a id="sym-1451787"></a>

## ULandscapeComponent::PostInitProperties

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7248 · function

```
void ULandscapeComponent::PostInitProperties()
```

AST · строки 7248–7254

```
7250 Вызывает Super::PostInitProperties()
7253 Записывает в MapBuildDataId значение FGuid::NewGuid()
```

<a id="sym-1451788"></a>

## ULandscapeWeightmapUsage::ULandscapeWeightmapUsage

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7256 · function

```
ULandscapeWeightmapUsage::ULandscapeWeightmapUsage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7256–7260

```
7257 Инициализирует — : Super(ObjectInitializer)
7259 Вызывает ClearUsage()
```

<a id="sym-1451789"></a>

## ALandscapeProxy::~ALandscapeProxy

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7263 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ALandscapeProxy::~ALandscapeProxy()
```

AST · строки 7263–7277

```
7265 Цикл — for (int32 Index = 0; Index < AsyncFoliageTasks.Num(); Index++)
7267   Объявляет — FAsyncTask<FAsyncGrassTask>* Task = AsyncFoliageTasks[Index];
7268   Вызывает Task->EnsureCompletion(true)
7269   Объявляет — FAsyncGrassTask& Inner = Task->GetTask();
7270   Операция — delete Task
7272 Вызывает AsyncFoliageTasks.Empty()
7274 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7275   Вызывает LandscapeProxies.Remove(this)
```

<a id="sym-1451790"></a>

## ALandscapeMeshProxyActor::ALandscapeMeshProxyActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7283 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS ALandscapeMeshProxyActor::ALandscapeMeshProxyActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7283–7294

```
7284 Инициализирует — : Super(ObjectInitializer)
7286 Вызывает SetCanBeDamaged(false)
7288 Записывает в LandscapeMeshProxyComponent значение CreateDefaultSubobject<ULandscapeMeshProxyComponent>(TEXT("LandscapeMeshProxyComponent0"))
7289 Вызывает LandscapeMeshProxyComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
7290 Записывает в LandscapeMeshProxyComponent->Mobility значение EComponentMobility::Static
7291 Вызывает LandscapeMeshProxyComponent->SetGenerateOverlapEvents(false)
7293 Записывает в RootComponent значение LandscapeMeshProxyComponent
```

<a id="sym-1451791"></a>

## ULandscapeMeshProxyComponent::ULandscapeMeshProxyComponent

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7299 · function

```
ULandscapeMeshProxyComponent::ULandscapeMeshProxyComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7299–7302

```
7300 Инициализирует — : Super(ObjectInitializer)
7301 Пустое тело функции.
```

<a id="sym-1451792"></a>

## ULandscapeMeshProxyComponent::PostLoad

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7304 · function

```
void ULandscapeMeshProxyComponent::PostLoad()
```

AST · строки 7304–7309

```
7306 Вызывает Super::PostLoad()
7308 Вызывает ChangeLandscapeGuidIfObjectIsInstanced(this->LandscapeGuid, this)
```

<a id="sym-1451793"></a>

## ULandscapeMeshProxyComponent::InitializeForLandscape

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7311 · function

```
void ULandscapeMeshProxyComponent::InitializeForLandscape(ALandscapeProxy * Landscape,int8 InProxyLOD)
```

AST · строки 7311–7354

```
7313 Записывает в LandscapeGuid значение Landscape->GetLandscapeGuid()
7314 Записывает в LODGroupKey значение Landscape->LODGroupKey
7316 Объявляет — FTransform WorldToLocal = GetComponentTransform().Inverse();
7318 Объявляет — bool bFirst = true;
7319 Перебор — for (ULandscapeComponent* Component : Landscape->LandscapeComponents)
7321   Если (Component)
7323     Объявляет — const FTransform& ComponentLocalToWorld = Component->GetComponentTransform();
7325     Если (bFirst)
7327       Записывает в bFirst значение false
7328       Записывает в ComponentResolution значение Component->ComponentSizeQuads + 1
7329       Объявляет — FVector ComponentXVectorWorldSpace = ComponentLocalToWorld.TransformVector(FVector::XAxisVector) * ComponentResolution;
7330       Объявляет — FVector ComponentYVectorWorldSpace = ComponentLocalToWorld.TransformVector(FVector::YAxisVector) * ComponentResolution;
7331       Записывает в ComponentXVectorObjectSpace значение WorldToLocal.TransformVector(ComponentXVectorWorldSpace)
7332       Записывает в ComponentYVectorObjectSpace значение WorldToLocal.TransformVector(ComponentYVectorWorldSpace)
7334     Иначе
7340     Вызывает ProxyComponentBases.Add(Component->GetSectionBase() / Component->ComponentSizeQuads)
7343     Объявляет — FBoxSphereBounds ComponentLocalBounds = Component->CalcBounds(FTransform::Identity);
7344     Объявляет — FVector ComponentOriginWorld = ComponentLocalToWorld.TransformPosition(ComponentLocalBounds.Origin);
7345     Объявляет — FVector LocalOrigin = WorldToLocal.TransformPosition(ComponentOriginWorld);
7346     Вызывает ProxyComponentCentersObjectSpace.Add(LocalOrigin)
7350 Если (InProxyLOD != INDEX_NONE)
7352   Записывает в ProxyLOD значение FMath::Clamp<int8>(InProxyLOD, 0, static_cast<int8>(FMath::CeilLogTwo(Landscape->SubsectionSizeQuads + 1) - 1))
```

<a id="sym-1451794"></a>

## ALandscapeProxy::CreateNaniteComponents

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7358 · function

```
void ALandscapeProxy::CreateNaniteComponents(int32 InNumComponents)
```

AST · строки 7358–7377

```
7360 Цикл — for (int32 i = 0; i < InNumComponents; ++i)
7362   Объявляет — ULandscapeNaniteComponent* NaniteComponent = NewObject<ULandscapeNaniteComponent>(this, *FString::Format(TEXT("LandscapeNaniteComponent_{0}"), {{ i }}));
7363   Вызывает NaniteComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
7364   Вызывает NaniteComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
7365   Вызывает NaniteComponent->SetMobility(EComponentMobility::Static)
7366   Вызывает NaniteComponent->SetGenerateOverlapEvents(false)
7367   Вызывает NaniteComponent->SetCanEverAffectNavigation(false)
7368   Записывает в NaniteComponent->CanCharacterStepUpOn значение ECanBeCharacterBase::ECB_No
7369   Записывает в NaniteComponent->bSelectable значение false
7370   Записывает в NaniteComponent->DepthPriorityGroup значение SDPG_World
7371   Записывает в NaniteComponent->bForceNaniteForMasked значение true
7372   Вызывает NaniteComponent->RegisterComponent()
7373   Вызывает NaniteComponent->AttachToComponent(GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
7375   Вызывает NaniteComponents.Add(NaniteComponent)
```

<a id="sym-1451795"></a>

## ALandscapeProxy::SerializeStateHashes

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7379 · function

```
void ALandscapeProxy::SerializeStateHashes(FArchive & Ar)
```

AST · строки 7379–7390

```
7381 Перебор — for (FLandscapePerLODMaterialOverride& MaterialOverride : PerLODOverrideMaterials)
7383   Если (MaterialOverride.Material != nullptr)
7385     Объявляет — FGuid LocalStateId = MaterialOverride.Material->GetMaterial_Concurrent()->StateId;
7386     Операция — Ar << LocalStateId
7387     Операция — Ar << MaterialOverride.LODIndex
```

<a id="sym-1451796"></a>

## ULandscapeComponent::SerializeStateHashes

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7392 · function

```
void ULandscapeComponent::SerializeStateHashes(FArchive & Ar)
```

AST · строки 7392–7440

```
7394 Объявляет — FGuid HeightmapGuid = ULandscapeTextureHash::GetHash(HeightmapTexture);
7395 Операция — Ar << HeightmapGuid
7396 Перебор — for (auto WeightmapTexture : WeightmapTextures)
7398   Объявляет — FGuid WeightmapGuid = WeightmapTexture->Source.GetId();
7399   Операция — Ar << WeightmapGuid
7402 Объявляет — bool bEnableNanite = GetLandscapeProxy()->IsNaniteEnabled();
7403 Операция — Ar << bEnableNanite
7405 Если (GetLandscapeHoleMaterial() && ComponentHasVisibilityPainted())
7407   Объявляет — FGuid LocalStateId = GetLandscapeHoleMaterial()->GetMaterial_Concurrent()->StateId;
7408   Операция — Ar << LocalStateId
7412 Операция — Ar << HeightmapScaleBias.Z
7413 Операция — Ar << HeightmapScaleBias.W
7415 Если (OverrideMaterial != nullptr)
7417   Объявляет — FGuid LocalStateId = OverrideMaterial->GetMaterial_Concurrent()->StateId;
7418   Операция — Ar << LocalStateId
7421 Перебор — for (FLandscapePerLODMaterialOverride& MaterialOverride : PerLODOverrideMaterials)
7423   Если (MaterialOverride.Material != nullptr)
7425     Объявляет — FGuid LocalStateId = MaterialOverride.Material->GetMaterial_Concurrent()->StateId;
7426     Операция — Ar << LocalStateId
7427     Операция — Ar << MaterialOverride.LODIndex
7431 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
7433 Если (Proxy->LandscapeMaterial != nullptr)
7435   Объявляет — FGuid LocalStateId = Proxy->LandscapeMaterial->GetMaterial_Concurrent()->StateId;
7436   Операция — Ar << LocalStateId
7439 Вызывает Proxy->SerializeStateHashes(Ar)
```

<a id="sym-1451797"></a>

## FLandscapePhysicalMaterialBuilder::FLandscapePhysicalMaterialBuilder

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7442 · function

```
FLandscapePhysicalMaterialBuilder::FLandscapePhysicalMaterialBuilder(UWorld * InWorld)
```

AST · строки 7442–7446

```
7443 Инициализирует — :World(InWorld) ,OudatedPhysicalMaterialComponentsCount(0)
7445 Пустое тело функции.
```

<a id="sym-1451798"></a>

## FLandscapePhysicalMaterialBuilder::Build

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7448 · function

```
void FLandscapePhysicalMaterialBuilder::Build(UE::Landscape::EBuildFlags InBuildFlags)
```

AST · строки 7448–7467

```
7450 Если (World)
7452   Объявляет — int32 NumBuilt = 0;
7453   Цикл — for (TActorIterator<ALandscapeProxy> ProxyIt(World); ProxyIt; ++ProxyIt)
7455     Если (EnumHasAnyFlags(InBuildFlags, UE::Landscape::EBuildFlags::ForceRebuild))
7457       Вызывает ProxyIt->InvalidatePhysicalMaterial()
7459     Обновляет NumBuilt операцией += с ProxyIt->BuildPhysicalMaterial() ? 1 : 0
7462   Если (EnumHasAnyFlags(InBuildFlags, UE::Landscape::EBuildFlags::WriteFinalLog))
7464     Вызывает UE_LOGFMT_LOC(LogLandscape, Log, "BuildPhysicalMaterialFinalLog", "Build Physical Materials: {NumProxies} landscape {NumProxies}|plural(one=proxy,other=proxies) built", ("NumProxies", NumBuilt))
```

<a id="sym-1451799"></a>

## FLandscapePhysicalMaterialBuilder::GetOudatedPhysicalMaterialComponentsCount

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7469 · function

```
int32 FLandscapePhysicalMaterialBuilder::GetOudatedPhysicalMaterialComponentsCount()
```

AST · строки 7469–7480

```
7471 Если (World)
7473   Записывает в OudatedPhysicalMaterialComponentsCount значение 0
7474   Цикл — for (TActorIterator<ALandscapeProxy> ProxyIt(World); ProxyIt; ++ProxyIt)
7476     Обновляет OudatedPhysicalMaterialComponentsCount операцией += с ProxyIt->GetOudatedPhysicalMaterialComponentsCount()
7479 Возвращает OudatedPhysicalMaterialComponentsCount
```

<a id="sym-1451800"></a>

## ALandscapeProxy::GetOudatedPhysicalMaterialComponentsCount

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7482 · function

```
int32 ALandscapeProxy::GetOudatedPhysicalMaterialComponentsCount() const
```

AST · строки 7482–7487

```
7484 Объявляет — int32 OudatedPhysicalMaterialComponentsCount = 0;
7485 Вызывает UpdatePhysicalMaterialTasksStatus(nullptr, &OudatedPhysicalMaterialComponentsCount)
7486 Возвращает OudatedPhysicalMaterialComponentsCount
```

<a id="sym-1451801"></a>

## ALandscapeProxy::GetOutdatedDataFlags

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7489 · function

```
UE::Landscape::EOutdatedDataFlags ALandscapeProxy::GetOutdatedDataFlags() const
```

AST · строки 7489–7517

```
7491 Объявляет — UE::Landscape::EOutdatedDataFlags OutdatedDataFlags = UE::Landscape::EOutdatedDataFlags::None;
7493 Если (GetOutdatedGrassMapCount() > 0)
7495   Обновляет OutdatedDataFlags операцией |= с UE::Landscape::EOutdatedDataFlags::GrassMaps
7498 Если (GetOudatedPhysicalMaterialComponentsCount() > 0)
7500   Обновляет OutdatedDataFlags операцией |= с UE::Landscape::EOutdatedDataFlags::PhysicalMaterials
7503 Если (!IsNaniteMeshUpToDate())
7505   Обновляет OutdatedDataFlags операцией |= с UE::Landscape::EOutdatedDataFlags::NaniteMeshes
7508 Если (ULandscapeInfo* Info = GetLandscapeInfo())
7510   Если (Info->IsPackageModified(GetPackage()))
7512     Обновляет OutdatedDataFlags операцией |= с UE::Landscape::EOutdatedDataFlags::PackageModified
7516 Возвращает OutdatedDataFlags
```

<a id="sym-1451802"></a>

## ALandscapeProxy::ClearNaniteTransactional

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7519 · function

```
void ALandscapeProxy::ClearNaniteTransactional()
```

AST · строки 7519–7528

```
7521 Перебор — for (ULandscapeNaniteComponent* NaniteComponent : NaniteComponents)
7523   Если (NaniteComponent)
7525     Вызывает NaniteComponent->ClearFlags(RF_Transactional)
```

<a id="sym-1451803"></a>

## ALandscapeProxy::UpdateNaniteSharedPropertiesFromActor

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7530 · function

```
void ALandscapeProxy::UpdateNaniteSharedPropertiesFromActor()
```

AST · строки 7530–7539

```
7532 Перебор — for (ULandscapeNaniteComponent* NaniteComponent : NaniteComponents)
7534   Если (NaniteComponent)
7536     Вызывает NaniteComponent->UpdatedSharedPropertiesFromActor()
```

<a id="sym-1451804"></a>

## ALandscapeProxy::SetSourceComponentsForNaniteComponents

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7541 · function

```
void ALandscapeProxy::SetSourceComponentsForNaniteComponents(bool bSetEmptyComponentsOnly) const
```

AST · строки 7541–7581

```
7543 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ALandscapeProxy::SetSourceComponentsForNaniteComponents)
7546 Если (!IsNaniteEnabled() || NaniteComponents.IsEmpty())
7548   Завершает вызов без значения
7551 Вызывает check(NaniteComponents.Num() == NumNaniteRequiredComponents())
7553 Объявляет — TArray<ULandscapeComponent*> StableOrderComponents(LandscapeComponents);
7554 Цикл — for (int32 NaniteComponentIndex = 0; NaniteComponentIndex < NaniteComponents.Num(); ++NaniteComponentIndex)
7556   Объявляет — const int32 StartComponentIndex = NaniteComponentIndex * NaniteMaxComponents;
7557   Объявляет — const int32 EndComponentIndex = FMath::Min(LandscapeComponents.Num(), (NaniteComponentIndex + 1) * NaniteMaxComponents);
7558   Объявляет — const int32 NumComponents = EndComponentIndex - StartComponentIndex;
7559   Объявляет — ULandscapeNaniteComponent* NaniteComponent = NaniteComponents[NaniteComponentIndex];
7560   Если (NaniteComponent == nullptr)
7562     Вызывает UE_LOGF(LogLandscape, Warning, "Landscape Nanite failed to set source components for NaniteComponents[%d]. Landscape Nanite requires rebuild. Actor: '%ls' Package: '%ls'", NaniteComponentIndex, *GetActorNameOrLabel(), *GetPackage()->GetName())
7563     Переходит к следующей итерации — continue;
7566   Если (NumComponents <= 0 || !LandscapeComponents.IsValidIndex(StartComponentIndex) || (!NaniteComponent->GetSourceLandscapeComponents().IsEmpty() && bSetEmptyComponentsOnly))
7568     Переходит к следующей итерации — continue;
7571   Объявляет — TArrayView<ULandscapeComponent*> StableOrderComponentsView = TArrayView<ULandscapeComponent*>(&StableOrderComponents[StartComponentIndex], LandscapeComponents.Num() - StartComponentIndex);
7572   Объявляет — ULandscapeComponent** const MinComponent = Algo::MinElementBy(StableOrderComponentsView, [](const ULandscapeComponent* Component) { return Component->GetSectionBase(); }, [](const FIntPoint& A, const FIntPoint& B) { return (A.Y == B.Y) ? (A.X < B.X) : (A.Y < B.Y); } );
7576   Вызывает check(MinComponent)
7577   Вызывает Algo::Sort(StableOrderComponentsView, FCompareULandscapeComponentClosest((*MinComponent)->GetSectionBase()))
7578   Объявляет — TArray<ULandscapeComponent*> Result(StableOrderComponentsView.GetData(), NumComponents);
7579   Вызывает NaniteComponent->SetSourceLandscapeComponents(Result)
```

<a id="sym-1451805"></a>

## ALandscapeProxy::SetSourceComponentsForNaniteComponents::__anone42aeb983402

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7573 · function

```
ALandscapeProxy::SetSourceComponentsForNaniteComponents::__anone42aeb983402(const ULandscapeComponent* Component)
```

Лямбда AST · строки 7573–7573

```
7573 Захват лямбды — []
7573 Возвращает Component->GetSectionBase()
```

<a id="sym-1451806"></a>

## ALandscapeProxy::SetSourceComponentsForNaniteComponents::__anone42aeb983502

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7574 · function

```
ALandscapeProxy::SetSourceComponentsForNaniteComponents::__anone42aeb983502(const FIntPoint& A, const FIntPoint& B)
```

Лямбда AST · строки 7574–7574

```
7574 Захват лямбды — []
7574 Возвращает (A.Y == B.Y) ? (A.X < B.X) : (A.Y < B.Y)
```

<a id="sym-1451807"></a>

## ALandscapeProxy::OnLayerInfoObjectDataChanged

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7583 · function

```
void ALandscapeProxy::OnLayerInfoObjectDataChanged(const FOnLandscapeLayerInfoDataChangedParams & InParams)
```

AST · строки 7583–7645

```
7585 Объявляет — const ULandscapeSettings* LandscapeSettings = GetDefault<ULandscapeSettings>();
7586 Объявляет — ALandscape* LandscapeActor = GetLandscapeActor();
7587 Вызывает check(LandscapeSettings != nullptr && LandscapeActor)
7588 Объявляет — const bool bIsLandscapeActor = LandscapeActor == this;
7590 Объявляет — const FName MemberPropertyName = InParams.PropertyChangedEvent.MemberProperty ? InParams.PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
7592 Объявляет — const bool bUpdateAll = MemberPropertyName.IsNone();
7594 Если (MemberPropertyName == ULandscapeLayerInfoObject::GetPhysicalMaterialMemberName() || MemberPropertyName == ULandscapeLayerInfoObject::GetMinimumCollisionRelevanceWeightMemberName() || bUpdateAll)
7598   Вызывает ChangedPhysMaterial()
7601 Если (MemberPropertyName == ULandscapeLayerInfoObject::GetLayerUsageDebugColorMemberName() || bUpdateAll)
7603   Если (GetWorld() && !GetWorld()->IsPlayInEditor())
7605     Вызывает MarkComponentsRenderStateDirty()
7609 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7610   Если (MemberPropertyName == ULandscapeLayerInfoObject::GetSplineFalloffModulationTextureMemberName() || MemberPropertyName == ULandscapeLayerInfoObject::GetSplineFalloffModulationColorMaskMemberName() || MemberPropertyName == ULandscapeLayerInfoObject::GetSplineFalloffModulationBiasMemberName() || MemberPropertyName == ULandscapeLayerInfoObject::GetSplineFalloffModulationScaleMemberName() || MemberPropertyName == ULandscapeLayerInfoObject::GetSplineFalloffModulationTilingMemberName() || bUpdateAll)
7617     Объявляет — const bool bAllowLandscapeSplineFalloffModulationUpdate = (InParams.PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive) || LandscapeSettings->GetShouldUpdateEditLayersDuringInteractiveChanges();
7618     Если (bIsLandscapeActor && bAllowLandscapeSplineFalloffModulationUpdate)
7620       Вызывает check(InParams.LayerInfoObject != nullptr)
7621       Вызывает LandscapeActor->OnLayerInfoSplineFalloffModulationChanged(InParams.LayerInfoObject)
7627 Объявляет — const bool bAllowLandscapeUpdate = (InParams.PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive) || LandscapeSettings->GetShouldUpdateEditLayersDuringInteractiveChanges();
7628 Если (InParams.bRequiresLandscapeUpdate && bAllowLandscapeUpdate)
7630   Вызывает LandscapeActor->RequestLayersContentUpdateForceAll(ELandscapeLayerUpdateMode::Update_All, InParams.bUserTriggered)
7633 Если ((InParams.PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive) && ((MemberPropertyName == ULandscapeLayerInfoObject::GetBlendMethodMemberName()) || (MemberPropertyName == ULandscapeLayerInfoObject::GetBlendGroupMemberName()) || bUpdateAll))
7641   Объявляет — ILandscapeModule& LandscapeModule = FModuleManager::GetModuleChecked<ILandscapeModule>("Landscape");
7642   Вызывает LandscapeModule.GetLandscapeEditorServices()->RegenerateLayerThumbnails()
7643   Вызывает LandscapeModule.GetLandscapeEditorServices()->RefreshDetailPanel()
```

<a id="sym-1451808"></a>

## ALandscapeProxy::InvalidatePhysicalMaterial

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7647 · function

```
void ALandscapeProxy::InvalidatePhysicalMaterial()
```

AST · строки 7647–7653

```
7649 Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
7651   Вызывает Component->InvalidatePhysicalMaterial()
```

<a id="sym-1451809"></a>

## ALandscapeProxy::BuildPhysicalMaterial

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7655 · function

```
bool ALandscapeProxy::BuildPhysicalMaterial()
```

AST · строки 7655–7664

```
7657 Если (!HasAnyFlags(RF_ClassDefaultObject))
7659   Объявляет — const bool bShouldMarkDirty = true;
7660   Возвращает UpdatePhysicalMaterialTasks(bShouldMarkDirty)
7663 Возвращает false
```

<a id="sym-1451810"></a>

## ALandscapeProxy::UpdatePhysicalMaterialTasksStatus

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7666 · function

```
void ALandscapeProxy::UpdatePhysicalMaterialTasksStatus(TSet<ULandscapeComponent * > * OutdatedComponents,int32 * OutdatedComponentsCount) const
```

AST · строки 7666–7698

```
7668 Объявляет — int32 OutdatedCount = 0;
7669 Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
7671   Объявляет — uint32 Hash = Component->CalculatePhysicalMaterialTaskHash();
7672   Если (Component->PhysicalMaterialHash != Hash || Component->PhysicalMaterialTask.IsValid())
7674     Операция — OutdatedCount++
7675     Если (OutdatedComponents)
7677       Вызывает OutdatedComponents->Add(Component)
7682 Если (OutdatedCount == 0)
7684   Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
7686     Объявляет — const bool bIsDirty = Component->GetPackage()->IsDirty();
7687     Если (Component->LastSavedPhysicalMaterialHash != Component->PhysicalMaterialHash && !bIsDirty)
7689       Операция — OutdatedCount++
7694 Если (OutdatedComponentsCount)
7696   Записывает в *OutdatedComponentsCount значение OutdatedCount
```

<a id="sym-1451811"></a>

## ALandscapeProxy::UpdatePhysicalMaterialTasks

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7700 · function

```
bool ALandscapeProxy::UpdatePhysicalMaterialTasks(bool bInShouldMarkDirty)
```

AST · строки 7700–7721

```
7702 Если (ALandscape* Landscape = GetLandscapeActor())
7705   Вызывает Landscape->PrepareTextureResourcesLimited()
7708 Объявляет — TSet<ULandscapeComponent*> OutdatedComponents;
7709 Объявляет — int32 PendingComponentsToBeSaved = 0;
7710 Вызывает UpdatePhysicalMaterialTasksStatus(&OutdatedComponents, &PendingComponentsToBeSaved)
7711 Перебор — for (ULandscapeComponent* Component : OutdatedComponents)
7713   Вызывает Component->UpdatePhysicalMaterialTasks()
7715 Если (bInShouldMarkDirty && PendingComponentsToBeSaved > 0)
7717   Вызывает MarkPackageDirty()
7720 Возвращает (PendingComponentsToBeSaved > 0)
```

<a id="sym-1451812"></a>

## ALandscapeProxy::RemoveNaniteComponents

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7723 · function

```
void ALandscapeProxy::RemoveNaniteComponents()
```

AST · строки 7723–7737

```
7725 Перебор — for (ULandscapeNaniteComponent* NaniteComponent : NaniteComponents)
7727   Если (NaniteComponent)
7730     Вызывает NaniteComponent->DetachFromComponent(FDetachmentTransformRules(EDetachmentRule::KeepRelative, /*bInCallModify = */false))
7731     Вызывает NaniteComponent->DestroyComponent()
7735 Вызывает NaniteComponents.Empty()
```

<a id="sym-1451813"></a>

## ALandscapeProxy::EnableNaniteComponents

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7740 · function

```
void ALandscapeProxy::EnableNaniteComponents(bool bInNaniteActive)
```

AST · строки 7740–7749

```
7742 Перебор — for (ULandscapeNaniteComponent* NaniteComponent : NaniteComponents)
7744   Если (NaniteComponent)
7746     Вызывает NaniteComponent->SetEnabled(bInNaniteActive)
```

<a id="sym-1451814"></a>

## ALandscapeProxy::RemoveTargetLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7752 · function

```
bool ALandscapeProxy::RemoveTargetLayer(const FName & Name,bool bPostEditChange)
```

AST · строки 7752–7773

```
7754 Вызывает Modify()
7757 Если (FLandscapeTargetLayerSettings* LayerSettings = TargetLayers.Find(Name))
7759   Если (LayerSettings && LayerSettings->LayerInfoObj)
7761     Вызывает LayerSettings->LayerInfoObj->OnLayerInfoChanged().RemoveAll(this)
7765 Объявляет — int32 NumItemsRemoved = TargetLayers.Remove(Name);
7766 Если (FProperty* Property = StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ALandscapeProxy, TargetLayers)); Property != nullptr && bPostEditChange)
7768   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property);
7769   Вызывает PostEditChangeProperty(PropertyChangedEvent)
7772 Возвращает NumItemsRemoved > 0
```

<a id="sym-1451815"></a>

## ALandscapeProxy::AddTargetLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7775 · function

```
FLandscapeTargetLayerSettings & ALandscapeProxy::AddTargetLayer()
```

Границы Ctags · строки 7775–7778

```
7777 Возвращает AddTargetLayer(GenerateUniqueTargetLayerName(), FLandscapeTargetLayerSettings())
```

<a id="sym-1451816"></a>

## ALandscapeProxy::AddTargetLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7780 · function

```
FLandscapeTargetLayerSettings & ALandscapeProxy::AddTargetLayer(const FName & Name,const FLandscapeTargetLayerSettings & TargetLayerSettings,bool bPostEditChange)
```

Границы Ctags · строки 7780–7793

```
7782 Вызывает Modify()
7785 Объявляет — FLandscapeTargetLayerSettings& Settings = TargetLayers.Add(Name.IsNone() ? GenerateUniqueTargetLayerName() : Name, TargetLayerSettings);
7786 Если (FProperty* Property = StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ALandscapeProxy, TargetLayers)); Property != nullptr && bPostEditChange)
7788   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property);
7789   Вызывает PostEditChangeProperty(PropertyChangedEvent)
7792 Возвращает Settings
```

<a id="sym-1451817"></a>

## ALandscapeProxy::GenerateUniqueTargetLayerName

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7795 · function

```
const FName ALandscapeProxy::GenerateUniqueTargetLayerName() const
```

AST · строки 7795–7805

```
7797 Объявляет — int32 StartIndex = GetTargetLayers().Num();
7798 Объявляет — FName NewName;
7799 Тело цикла — do
7801   Записывает в NewName значение FName(FString::Format(TEXT("Layer_{0}"), { StartIndex++ }))
7799 Условие продолжения — (HasTargetLayer(NewName))
7804 Возвращает NewName
```

<a id="sym-1451818"></a>

## ALandscapeProxy::UpdateTargetLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7807 · function

```
bool ALandscapeProxy::UpdateTargetLayer(const FName & Name,const FLandscapeTargetLayerSettings & InTargetLayerSettings,bool bPostEditChange)
```

AST · строки 7807–7835

```
7809 Объявляет — FLandscapeTargetLayerSettings* TargetLayerSettings = TargetLayers.Find(Name);
7811 Вызывает check(TargetLayerSettings)
7812 Если (TargetLayerSettings)
7814   Вызывает Modify()
7817   Если (TargetLayerSettings->LayerInfoObj != nullptr)
7819     Вызывает TargetLayerSettings->LayerInfoObj->OnLayerInfoChanged().RemoveAll(this)
7822   Записывает в *TargetLayerSettings значение InTargetLayerSettings
7825   Если (FProperty* Property = StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ALandscapeProxy, TargetLayers)); Property != nullptr && bPostEditChange)
7827     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property);
7828     Вызывает PostEditChangeProperty(PropertyChangedEvent)
7831   Возвращает true
7834 Возвращает false
```

<a id="sym-1451819"></a>

## ALandscapeProxy::HasTargetLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7837 · function

```
bool ALandscapeProxy::HasTargetLayer(const FName & Name) const
```

AST · строки 7837–7840

```
7839 Возвращает TargetLayers.Find(Name) != nullptr
```

<a id="sym-1451820"></a>

## ALandscapeProxy::HasTargetLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7842 · function

```
bool ALandscapeProxy::HasTargetLayer(const FLandscapeTargetLayerSettings & TargetLayerSettings) const
```

AST · строки 7842–7845

```
7844 Возвращает TargetLayers.FindKey(TargetLayerSettings) != nullptr
```

<a id="sym-1451821"></a>

## ALandscapeProxy::HasTargetLayer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7847 · function

```
bool ALandscapeProxy::HasTargetLayer(const ULandscapeLayerInfoObject * LayerInfoObject) const
```

AST · строки 7847–7857

```
7849 Перебор — for (const auto& It : TargetLayers)
7851   Если (It.Value.LayerInfoObj == LayerInfoObject)
7853     Возвращает true
7856 Возвращает false
```

<a id="sym-1451822"></a>

## ALandscapeProxy::GetTargetLayers

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7859 · function

```
const TMap<FName,FLandscapeTargetLayerSettings> & ALandscapeProxy::GetTargetLayers() const
```

Границы Ctags · строки 7859–7862

```
7861 Возвращает TargetLayers
```

<a id="sym-1451823"></a>

## ALandscapeProxy::GetValidTargetLayerObjects

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7864 · function

```
TSet<ULandscapeLayerInfoObject * > ALandscapeProxy::GetValidTargetLayerObjects() const
```

AST · строки 7864–7877

```
7866 Объявляет — TSet<ULandscapeLayerInfoObject*> ValidLayerInfoObjects;
7867 Вызывает Algo::ForEach(TargetLayers, [&ValidLayerInfoObjects](const TPair<FName, FLandscapeTargetLayerSettings>& InPair) { if (!InPair.Key.IsNone() && (InPair.Value.LayerInfoObj != nullptr)) { check(!ValidLayerInfoObjects.Contains(InPair.Value.LayerInfoObj)); // There should be no duplicate check(InPair.Value.LayerInfoObj->GetLayerName() == InPair.Key); // And the name in the layer info object should match with the key ValidLayerInfoObjects.Add(InPair.Value.LayerInfoObj); } })
7876 Возвращает ValidLayerInfoObjects
```

<a id="sym-1451824"></a>

## ALandscapeProxy::GetValidTargetLayerObjects::__anone42aeb983602

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7868 · function

```
ALandscapeProxy::GetValidTargetLayerObjects::__anone42aeb983602(const TPair<FName, FLandscapeTargetLayerSettings>& InPair)
```

Лямбда AST · строки 7868–7875

```
7867 Захват лямбды — [&ValidLayerInfoObjects]
7869 Если (!InPair.Key.IsNone() && (InPair.Value.LayerInfoObj != nullptr))
7871   Вызывает check(!ValidLayerInfoObjects.Contains(InPair.Value.LayerInfoObj))
7872   Вызывает check(InPair.Value.LayerInfoObj->GetLayerName() == InPair.Key)
7873   Вызывает ValidLayerInfoObjects.Add(InPair.Value.LayerInfoObj)
```

<a id="sym-1451825"></a>

## ALandscapeProxy::AreNaniteComponentsValid

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7880 · function

```
bool ALandscapeProxy::AreNaniteComponentsValid(const FGuid & InProxyContentId) const
```

AST · строки 7880–7901

```
7882 Если (NaniteComponents.IsEmpty())
7884   Возвращает false
7887 Перебор — for (const ULandscapeNaniteComponent* NaniteComponent : NaniteComponents)
7889   Если (!NaniteComponent)
7891     Возвращает false
7894   Если (NaniteComponent->GetProxyContentId() != InProxyContentId)
7896     Возвращает false
7900 Возвращает true
```

<a id="sym-1451826"></a>

## ALandscapeProxy::GetNanitePrimitiveComponentIds

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7903 · function

```
TSet<FPrimitiveComponentId> ALandscapeProxy::GetNanitePrimitiveComponentIds() const
```

AST · строки 7903–7915

```
7905 Объявляет — TSet<FPrimitiveComponentId> PrimitiveComponentIds;
7906 Перебор — for (const ULandscapeNaniteComponent* NaniteComponent : NaniteComponents)
7908   Если (NaniteComponent && NaniteComponent->SceneProxy)
7910     Вызывает PrimitiveComponentIds.Add(NaniteComponent->SceneProxy->GetPrimitiveComponentId())
7914 Возвращает PrimitiveComponentIds
```

<a id="sym-1451827"></a>

## ALandscapeProxy::AuditNaniteMaterials

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7917 · function

```
bool ALandscapeProxy::AuditNaniteMaterials() const
```

AST · строки 7917–7937

```
7919 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ALandscapeProxy::AuditMaterials)
7920 Перебор — for (const ULandscapeNaniteComponent* NaniteComponent : NaniteComponents)
7922   Если (!NaniteComponent)
7924     Возвращает false
7927   Объявляет — Nanite::FMaterialAudit NaniteMaterials;
7928   Вызывает Nanite::AuditMaterials(NaniteComponent, NaniteMaterials)
7930   Объявляет — const bool bIsMaskingAllowed = Nanite::IsMaskingAllowed(GetWorld(), NaniteComponent->bForceNaniteForMasked);
7931   Если (!NaniteMaterials.IsValid(bIsMaskingAllowed))
7933     Возвращает false
7936 Возвращает true
```

<a id="sym-1451828"></a>

## ALandscapeProxy::InvalidateGeneratedComponentData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7939 · function

```
void ALandscapeProxy::InvalidateGeneratedComponentData(bool bInvalidateLightingCache)
```

Передаёт управление InvalidateGeneratedComponentData с аргументами LandscapeComponents, bInvalidateLightingCache. Сам вызов записан как отдельная инструкция.

AST · строки 7939–7942

```
7941 Вызывает InvalidateGeneratedComponentData(LandscapeComponents, bInvalidateLightingCache)
```

<a id="sym-1451829"></a>

## ALandscapeProxy::InvalidateGeneratedComponentData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7944 · function

```
void ALandscapeProxy::InvalidateGeneratedComponentData(const TArray<ULandscapeComponent * > & Components,bool bInvalidateLightingCache)
```

AST · строки 7944–7983

```
7946 Объявляет — TMap<ALandscapeProxy*, TSet<ULandscapeComponent*>> ByProxy;
7947 Цикл — for (auto Iter = Components.CreateConstIterator(); Iter; ++Iter)
7949   Объявляет — ULandscapeComponent* Component = *Iter;
7950   Если (bInvalidateLightingCache)
7952     Вызывает Component->InvalidateLightingCache()
7954   Вызывает ByProxy.FindOrAdd(Component->GetLandscapeProxy()).Add(Component)
7957 Цикл — for (auto Iter = ByProxy.CreateConstIterator(); Iter; ++Iter)
7959   Объявляет — ALandscapeProxy* Proxy = Iter.Key();
7960   Вызывает Proxy->FlushGrassComponents(&Iter.Value())
7962   Ветка препроцессора — #if WITH_EDITOR
7963     Объявляет — FLandscapeProxyComponentDataChangedParams ChangeParams(Iter.Value());
7964     Если (UWorld* ProxyWorld = Proxy->GetWorld())
7966       Объявляет — ULandscapeSubsystem* Subsystem = ProxyWorld->GetSubsystem<ULandscapeSubsystem>();
7967       Вызывает check(Subsystem != nullptr)
7968       Если (Subsystem->IsLiveNaniteRebuildEnabled())
7970         Вызывает Proxy->GetAsyncWorkMonitor().SetDelayedUpdateTimer(FAsyncWorkMonitor::EAsyncWorkType::BuildNaniteMeshes, LandscapeNaniteBuildLag)
7972       Иначе
7974         Вызывает Proxy->InvalidateOrUpdateNaniteRepresentation(/* bInCheckContentId = */true, /*InTargetPlatform = */nullptr)
7977       Вызывает Subsystem->GetDelegateAccess().OnLandscapeProxyComponentDataChangedDelegate.Broadcast(Iter.Key(), ChangeParams)
7981   Вызывает Proxy->UpdateRenderingMethod()
```

<a id="sym-1451830"></a>

## ALandscapeProxy::InvalidateGeneratedComponentData

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7985 · function

```
void ALandscapeProxy::InvalidateGeneratedComponentData(const TSet<ULandscapeComponent * > & Components,bool bInvalidateLightingCache)
```

AST · строки 7985–7988

```
7987 Вызывает InvalidateGeneratedComponentData(Components.Array(), bInvalidateLightingCache)
```

<a id="sym-1451831"></a>

## ALandscapeProxy::UpdateRenderingMethod

Source/Runtime/Landscape/Private/Landscape.cpp, строка 7990 · function

```
void ALandscapeProxy::UpdateRenderingMethod()
```

AST · строки 7990–8034

```
7992 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ALandscapeProxy::UpdateRenderingMethod)
7993 Если (LandscapeComponents.Num() == 0)
7995   Завершает вызов без значения
7998 Объявляет — bool bNaniteActive = false;
7999 Если ((CVarRenderNaniteLandscape.GetValueOnGameThread() != 0) && HasNaniteComponents())
8001   Записывает в bNaniteActive значение UseNanite(GShaderPlatformForFeatureLevel[GEngine->GetDefaultWorldFeatureLevel()])
8002   Ветка препроцессора — #if WITH_EDITOR
8003     Если (ALandscape* LandscapeActor = GetLandscapeActor())
8005       Если (UWorld* World = LandscapeActor->GetWorld())
8007         Записывает в bNaniteActive значение UseNanite(GShaderPlatformForFeatureLevel[World->GetFeatureLevel()])
8013 Ветка препроцессора — #if WITH_EDITOR
8014   Если (bNaniteActive)
8016     Записывает в bNaniteActive значение IsNaniteMeshUpToDate()
8020 Если (bNaniteActive)
8022   Записывает в bNaniteActive значение AuditNaniteMaterials()
8025 Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
8027   Если (Component)
8029     Вызывает Component->SetNaniteActive(bNaniteActive)
8033 Вызывает EnableNaniteComponents(bNaniteActive)
```

<a id="sym-1451832"></a>

## ULandscapeLODStreamingProxy_DEPRECATED::ULandscapeLODStreamingProxy_DEPRECATED

Source/Runtime/Landscape/Private/Landscape.cpp, строка 8036 · function

```
ULandscapeLODStreamingProxy_DEPRECATED::ULandscapeLODStreamingProxy_DEPRECATED(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8036–8039

```
8037 Инициализирует — : Super(ObjectInitializer)
8038 Пустое тело функции.
```

<a id="sym-1451833"></a>

## FLandscapeProxyComponentDataChangedParams::FLandscapeProxyComponentDataChangedParams

Source/Runtime/Landscape/Private/Landscape.cpp, строка 8042 · function

```
FLandscapeProxyComponentDataChangedParams::FLandscapeProxyComponentDataChangedParams(const TSet<ULandscapeComponent * > & InComponents)
```

AST · строки 8042–8045

```
8043 Инициализирует — : Components(InComponents.Array())
8044 Пустое тело функции.
```

<a id="sym-1451834"></a>

## FLandscapeProxyComponentDataChangedParams::ForEachComponent

Source/Runtime/Landscape/Private/Landscape.cpp, строка 8047 · function

```
void FLandscapeProxyComponentDataChangedParams::ForEachComponent(TFunctionRef<void (const ULandscapeComponent *)> Func) const
```

AST · строки 8047–8053

```
8049 Перебор — for (ULandscapeComponent* Component : Components)
8051   Вызывает Func(Component)
```

<a id="sym-1451835"></a>

## FAsyncWorkMonitor::CheckIfUpdateTriggeredAndClear

Source/Runtime/Landscape/Private/Landscape.cpp, строка 8057 · function

```
bool FAsyncWorkMonitor::CheckIfUpdateTriggeredAndClear(EAsyncWorkType WorkType)
```

AST · строки 8057–8064

```
8059 Объявляет — bool& bUpdateTriggered = WorkTypeInfos[static_cast<uint32>(WorkType)].bUpdateTriggered;
8061 Объявляет — bool bReturn = bUpdateTriggered;
8062 Записывает в bUpdateTriggered значение false
8063 Возвращает bReturn
```

<a id="sym-1451836"></a>

## FAsyncWorkMonitor::SetDelayedUpdateTimer

Source/Runtime/Landscape/Private/Landscape.cpp, строка 8066 · function

```
void FAsyncWorkMonitor::SetDelayedUpdateTimer(EAsyncWorkType WorkType,float InSecondsUntilDelayedUpdateTrigger)
```

AST · строки 8066–8070

```
8068 Объявляет — FAsyncWorkTypeInfo& Info = WorkTypeInfos[static_cast<uint32>(WorkType)];
8069 Записывает в Info.SecondsUntilDelayedUpdateTrigger значение InSecondsUntilDelayedUpdateTrigger
```

<a id="sym-1451837"></a>

## FAsyncWorkMonitor::Tick

Source/Runtime/Landscape/Private/Landscape.cpp, строка 8072 · function

```
void FAsyncWorkMonitor::Tick(float Detaltime)
```

AST · строки 8072–8087

```
8074 Перебор — for (FAsyncWorkTypeInfo& Info : WorkTypeInfos)
8076   Если (Info.SecondsUntilDelayedUpdateTrigger > 0.0f)
8078     Обновляет Info.SecondsUntilDelayedUpdateTrigger операцией -= с Detaltime
8080     Если (Info.SecondsUntilDelayedUpdateTrigger <= 0.0f)
8082       Записывает в Info.SecondsUntilDelayedUpdateTrigger значение 0.0f
8083       Записывает в Info.bUpdateTriggered значение true
```

<a id="sym-1451838"></a>

## FLandscapeAsyncTextureReadback::StartReadback_RenderThread

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.cpp, строка 9 · function

```
void FLandscapeAsyncTextureReadback::StartReadback_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef RDGTexture)
```

AST · строки 9–21

```
11 Вызывает check(!bStartedOnRenderThread && !AsyncReadback)
12 Вызывает check(RDGTexture->Desc.Format == PF_B8G8R8A8)
13 Записывает в AsyncReadback значение MakeUnique<FRHIGPUTextureReadback>(TEXT("LandscapeGrassReadback"))
14 Вызывает AddEnqueueCopyPass(GraphBuilder, AsyncReadback.Get(), RDGTexture)
15 Объявляет — FIntVector Size = RDGTexture->Desc.GetSize();
16 Записывает в TextureWidth значение Size.X
17 Записывает в TextureHeight значение Size.Y
18 Вызывает check(Size.Z == 1)
20 Записывает в bStartedOnRenderThread значение true
```

<a id="sym-1451839"></a>

## FLandscapeAsyncTextureReadback::CheckAndUpdate_RenderThread

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.cpp, строка 23 · function

```
void FLandscapeAsyncTextureReadback::CheckAndUpdate_RenderThread(const bool bInForceFinish)
```

AST · строки 23–37

```
26 Вызывает check(bStartedOnRenderThread)
27 Если (bFinishedOnRenderThread)
30   Завершает вызов без значения
32 Вызывает check(AsyncReadback.IsValid())
33 Если (bInForceFinish || AsyncReadback->IsReady())
35   Вызывает FinishReadback_RenderThread()
```

<a id="sym-1451840"></a>

## FLandscapeAsyncTextureReadback::FinishReadback_RenderThread

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.cpp, строка 39 · function

```
void FLandscapeAsyncTextureReadback::FinishReadback_RenderThread()
```

AST · строки 39–103

```
41 Вызывает check(bStartedOnRenderThread && AsyncReadback.IsValid())
45 Объявляет — int32 RowPitchInPixels = 0;
46 Объявляет — int32 BufferHeight = 0;
47 Объявляет — void* SrcData = AsyncReadback->Lock(RowPitchInPixels, &BufferHeight);
48 Вызывает check(SrcData)
49 Вызывает check(RowPitchInPixels >= TextureWidth)
50 Вызывает check(BufferHeight >= TextureHeight)
52 Если (!bCancel)
55   Вызывает ReadbackResults.SetNumUninitialized(TextureWidth * TextureHeight)
59   Объявляет — const bool bSwapRBChannels = IsOpenGLPlatform(GMaxRHIShaderPlatform);
61   Если (!bSwapRBChannels && TextureWidth == RowPitchInPixels)
63     Вызывает memcpy(ReadbackResults.GetData(), SrcData, TextureWidth * TextureHeight * sizeof(FColor))
65   Иначе
68     Объявляет — FColor* Dst = ReadbackResults.GetData();
69     Объявляет — FColor* Src = (FColor*)SrcData;
70     Если (bSwapRBChannels)
72       Цикл — for (int y = 0; y < TextureHeight; y++)
74         Цикл — for (int x = 0; x < TextureWidth; x++)
77           Записывает в Dst->B значение Src->R
78           Записывает в Dst->G значение Src->G
79           Записывает в Dst->R значение Src->B
80           Записывает в Dst->A значение Src->A
81           Операция — Dst++
82           Операция — Src++
84         Обновляет Src операцией += с RowPitchInPixels - TextureWidth
87     Иначе
89       Цикл — for (int y = 0; y < TextureHeight; y++)
91         Вызывает memcpy(Dst, Src, TextureWidth * sizeof(FColor))
92         Обновляет Dst операцией += с TextureWidth
93         Обновляет Src операцией += с RowPitchInPixels
99 Вызывает AsyncReadback->Unlock()
100 Вызывает AsyncReadback.Reset()
102 Записывает в bFinishedOnRenderThread значение true
```

<a id="sym-1451841"></a>

## FLandscapeAsyncTextureReadback::CheckAndUpdate

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.cpp, строка 105 · function

```
bool FLandscapeAsyncTextureReadback::CheckAndUpdate(bool & bOutRenderCommandQueued,const bool bInForceFinish)
```

AST · строки 105–126

```
108 Если (bFinishedOnRenderThread)
110   Возвращает true
114 Объявляет — FLandscapeAsyncTextureReadback* Readback = this;
115 Операция — PendingRenderThreadCommands++
116 Вызывает ENQUEUE_RENDER_COMMAND(FLandscapeAsyncTextureReadback_CheckAndUpdate)( [Readback, bInForceFinish](FRHICommandListImmediate& RHICmdList) { Readback->CheckAndUpdate_RenderThread(bInForceFinish); Readback->PendingRenderThreadCommands--; })
123 Записывает в bOutRenderCommandQueued значение true
125 Возвращает false
```

<a id="sym-1451842"></a>

## FLandscapeAsyncTextureReadback::CheckAndUpdate::__anonc4b924940102

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.cpp, строка 118 · function

```
FLandscapeAsyncTextureReadback::CheckAndUpdate::__anonc4b924940102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 118–121

```
117 Захват лямбды — [Readback, bInForceFinish]
119 Вызывает Readback->CheckAndUpdate_RenderThread(bInForceFinish)
120 Операция — Readback->PendingRenderThreadCommands--
```

<a id="sym-1451843"></a>

## FLandscapeAsyncTextureReadback::CancelAndSelfDestruct

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.cpp, строка 128 · function

```
void FLandscapeAsyncTextureReadback::CancelAndSelfDestruct()
```

AST · строки 128–175

```
131 Записывает в bCancel значение true
133 Объявляет — FLandscapeAsyncTextureReadback* Readback = this;
134 Операция — PendingRenderThreadCommands++
135 Вызывает ENQUEUE_RENDER_COMMAND(FLandscapeAsyncTextureReadback_CancelAndSelfDestruct)( [Readback](FRHICommandListImmediate& RHICmdList) { check(Readback->bCancel); // check no commands were queued AFTER calling CancelAndSelfDestruct() check(Readback->PendingRenderThreadCommands == 1); if (Readback->bStartedOnRenderThread) { if (!Readback->bFinishedOnRenderThread) { // not yet finished, force run the finish command (may stall til completion) Readback->FinishReadback_RenderThread(); } check(Readback->bFinishedOnRenderThread); } else { // it was never started - there shouldn't be any async readback allocated if nothing has started if (!ensure(!Readback->AsyncReadback.IsValid())) { UE_LOGF(LogLandscape, Warning, "In FLandscapeAsyncTextureReadback::CancelAndSelfDestruct(), readback not started, but AsyncReadback structure is unexpectedly allocated (%d, %d, %d, %d, %p, %d, %d, %d).  Attempting to clean it up.", Readback->bStartedOnRenderThread.load(), Readback->bFinishedOnRenderThread.load(), Readback->PendingRenderThreadCommands.load(), Readback->bCancel.load(), Readback->AsyncReadback.Get(), Readback->TextureWidth, Readback->TextureHeight, Readback->ReadbackResults.Num() ); // but if there is, try to clean it up Readback->AsyncReadback.Reset(); } } // self destruct (from render thread) delete Readback; })
```

<a id="sym-1451844"></a>

## FLandscapeAsyncTextureReadback::CancelAndSelfDestruct::__anonc4b924940202

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.cpp, строка 137 · function

```
FLandscapeAsyncTextureReadback::CancelAndSelfDestruct::__anonc4b924940202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 137–174

```
136 Захват лямбды — [Readback]
138 Вызывает check(Readback->bCancel)
140 Вызывает check(Readback->PendingRenderThreadCommands == 1)
142 Если (Readback->bStartedOnRenderThread)
144   Если (!Readback->bFinishedOnRenderThread)
147     Вызывает Readback->FinishReadback_RenderThread()
149   Вызывает check(Readback->bFinishedOnRenderThread)
151 Иначе
154   Если (!ensure(!Readback->AsyncReadback.IsValid()))
156     Вызывает UE_LOGF(LogLandscape, Warning, "In FLandscapeAsyncTextureReadback::CancelAndSelfDestruct(), readback not started, but AsyncReadback structure is unexpectedly allocated (%d, %d, %d, %d, %p, %d, %d, %d).  Attempting to clean it up.", Readback->bStartedOnRenderThread.load(), Readback->bFinishedOnRenderThread.load(), Readback->PendingRenderThreadCommands.load(), Readback->bCancel.load(), Readback->AsyncReadback.Get(), Readback->TextureWidth, Readback->TextureHeight, Readback->ReadbackResults.Num() )
168     Вызывает Readback->AsyncReadback.Reset()
173 Операция — delete Readback
```

<a id="sym-1451845"></a>

## FLandscapeAsyncTextureReadback::QueueDeletionFromGameThread

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.cpp, строка 178 · function

```
void FLandscapeAsyncTextureReadback::QueueDeletionFromGameThread()
```

AST · строки 178–194

```
180 Вызывает check(IsInGameThread())
181 Вызывает check(bFinishedOnRenderThread)
183 Объявляет — FLandscapeAsyncTextureReadback* Readback = this;
184 Операция — PendingRenderThreadCommands++
185 Вызывает ENQUEUE_RENDER_COMMAND(FLandscapeAsyncTextureReadback_QueueDeletion)( [Readback](FRHICommandListImmediate& RHICmdList) { // check no commands were queued AFTER calling QueueDeletionFromGameThread() check(Readback->PendingRenderThreadCommands == 1); // self destruct (from render thread) delete Readback; })
```

<a id="sym-1451846"></a>

## FLandscapeAsyncTextureReadback::QueueDeletionFromGameThread::__anonc4b924940302

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.cpp, строка 187 · function

```
FLandscapeAsyncTextureReadback::QueueDeletionFromGameThread::__anonc4b924940302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 187–193

```
186 Захват лямбды — [Readback]
189 Вызывает check(Readback->PendingRenderThreadCommands == 1)
192 Операция — delete Readback
```

<a id="sym-1451847"></a>

## FLandscapeAsyncTextureReadback::FLandscapeAsyncTextureReadback

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 32 · function

```
FLandscapeAsyncTextureReadback::FLandscapeAsyncTextureReadback()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1451848"></a>

## FLandscapeAsyncTextureReadback::~FLandscapeAsyncTextureReadback

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 35 · function

```
FLandscapeAsyncTextureReadback::~FLandscapeAsyncTextureReadback()
```

AST · строки 35–38

```
37 Вызывает check(IsInRenderingThread())
```

<a id="sym-1451849"></a>

## FLandscapeAsyncTextureReadback::StartReadback_RenderThread

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 41 · prototype

```
void FLandscapeAsyncTextureReadback::StartReadback_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef RDGTexture)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451838)

Комментарий исходника

```
use this to start an async readback operation from the render thread (on a render graph texture)
```

<a id="sym-1451850"></a>

## FLandscapeAsyncTextureReadback::CheckAndUpdate_RenderThread

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 45 · prototype

```
void FLandscapeAsyncTextureReadback::CheckAndUpdate_RenderThread(const bool bInForceFinish)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451839)

Комментарий исходника

```
checks if the operation is ready to finish, and if it is, calls FinishReadback_RenderThread() to complete the readback.
bInForceFinish will force the readback to finish by stalling the render thread until it is ready
```

<a id="sym-1451851"></a>

## FLandscapeAsyncTextureReadback::FinishReadback_RenderThread

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 49 · prototype

```
void FLandscapeAsyncTextureReadback::FinishReadback_RenderThread()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451840)

Комментарий исходника

```
use this to finish an async readback operation from the render thread
Calling this when !IsComplete() will cause a stall until the GPU has completed the readback
```

<a id="sym-1451852"></a>

## FLandscapeAsyncTextureReadback::CheckAndUpdate

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 57 · prototype

```
bool FLandscapeAsyncTextureReadback::CheckAndUpdate(bool & bOutRenderCommandQueued,const bool bInForceFinish)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451841)

Комментарий исходника

```
Non-blocking call from the game thread to check readback status and start the finish command if needed.
Returns true when the AsyncReadbackResults are available to the game thread, at which point you can call TakeResults() to access them.
bOutRenderCommandQueued is set to true if any render command was queued in this call, othwerwise unchanged.
You must call this function occasionally or the readback will never complete, as the finish command is required.
bInForceFinish will force the finish process to be queued on the render thread (potentially stalling render thread, but forcing it to finish the readback)
bInForceFinish DOES NOT generally make the results immediately available, but it will ensure they are available after the render thread executes the command.
```

<a id="sym-1451853"></a>

## FLandscapeAsyncTextureReadback::CancelAndSelfDestruct

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 60 · prototype

```
void FLandscapeAsyncTextureReadback::CancelAndSelfDestruct()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451843)

Комментарий исходника

```
Call from game thread to terminate any readback in flight and queue deletion of this (FLandscapeAsyncTextureReadback) on the render thread
```

<a id="sym-1451854"></a>

## FLandscapeAsyncTextureReadback::IsComplete

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 63 · function

```
bool FLandscapeAsyncTextureReadback::IsComplete()
```

AST · строки 63–66

```
65 Возвращает bFinishedOnRenderThread
```

<a id="sym-1451855"></a>

## FLandscapeAsyncTextureReadback::TakeResults

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 70 · function

```
TArray<FColor> FLandscapeAsyncTextureReadback::TakeResults(FIntPoint * OutSize)
```

AST · строки 70–78

```
72 Вызывает check(bFinishedOnRenderThread)
73 Если (OutSize)
75   Записывает в *OutSize значение FIntPoint(TextureWidth, TextureHeight)
77 Возвращает MoveTemp(ReadbackResults)
```

<a id="sym-1451856"></a>

## FLandscapeAsyncTextureReadback::ToString

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 80 · function

```
FString FLandscapeAsyncTextureReadback::ToString()
```

AST · строки 80–85

```
82 Объявляет — FString Result;
83 Вызывает Result.Appendf(TEXT("FLandscapeAsyncTextureReadback { RTStart: %d RTComplete: %d PendingCommands: %d Cancel: %d AsyncReadback: %p }"), bStartedOnRenderThread.load(), bFinishedOnRenderThread.load(), PendingRenderThreadCommands.load(), bCancel.load(), AsyncReadback.Get())
84 Возвращает Result
```

<a id="sym-1451857"></a>

## FLandscapeAsyncTextureReadback::QueueDeletionFromGameThread

Source/Runtime/Landscape/Private/LandscapeAsyncTextureReadback.h, строка 89 · prototype

```
void FLandscapeAsyncTextureReadback::QueueDeletionFromGameThread()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451845)

Комментарий исходника

```
once complete, call this to queue deletion of the readback object on the render thread
(this must be deleted on the render thread to avoid other render-thread queued commands from accessing a deallocated pointer)
```

<a id="sym-1451858"></a>

## FLandscapeEditLayersResolveLayerDataPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 43 · prototype

```
FLandscapeEditLayersResolveLayerDataPS::DECLARE_GLOBAL_SHADER(FLandscapeEditLayersResolveLayerDataPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1451859"></a>

## FLandscapeEditLayersResolveLayerDataPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 44 · prototype

```
FLandscapeEditLayersResolveLayerDataPS::SHADER_USE_PARAMETER_STRUCT(FLandscapeEditLayersResolveLayerDataPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1451860"></a>

## FLandscapeEditLayersResolveLayerDataPS::GetPermutationVector

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 55 · function

```
FPermutationDomain FLandscapeEditLayersResolveLayerDataPS::GetPermutationVector(bool bResolveWeightmap)
```

AST · строки 55–60

```
57 Объявляет — FPermutationDomain PermutationVector;
58 Вызывает PermutationVector.Set<FResolveWeightmap>(bResolveWeightmap)
59 Возвращает PermutationVector
```

<a id="sym-1451861"></a>

## FLandscapeEditLayersResolveLayerDataPS::ShouldCompilePermutation

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 62 · function

```
bool FLandscapeEditLayersResolveLayerDataPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

Возвращает результат UE::Landscape::DoesPlatformSupportEditLayers с аргументами InParameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает UE::Landscape::DoesPlatformSupportEditLayers(InParameters.Platform)
```

<a id="sym-1451862"></a>

## FLandscapeEditLayersResolveLayerDataPS::ModifyCompilationEnvironment

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 67 · function

```
void FLandscapeEditLayersResolveLayerDataPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 67–72

```
69 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
71 Вызывает OutEnvironment.SetDefine(TEXT("RESOLVE_LAYER_DATA"), 1)
```

<a id="sym-1451863"></a>

## FLandscapeEditLayersResolveLayerDataPS::ResolveLayerData

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 74 · function

```
void FLandscapeEditLayersResolveLayerDataPS::ResolveLayerData(FRDGBuilder & GraphBuilder,FParameters * InParameters,const FIntPoint & InTextureSize,bool bResolveWeightmap)
```

AST · строки 74–88

```
76 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
78 Объявляет — const FLandscapeEditLayersResolveLayerDataPS::FPermutationDomain PixelPermutationVector = FLandscapeEditLayersResolveLayerDataPS::GetPermutationVector(bResolveWeightmap);
79 Объявляет — TShaderMapRef<FLandscapeEditLayersResolveLayerDataPS> PixelShader(ShaderMap, PixelPermutationVector);
81 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("LandscapeLayers_ResolveLayerData"), PixelShader, InParameters, FIntRect(0, 0, InTextureSize.X, InTextureSize.Y))
```

<a id="sym-1451864"></a>

## FLandscapeBrushParameters::FLandscapeBrushParameters

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 96 · function

```
FLandscapeBrushParameters::FLandscapeBrushParameters(bool bInIsHeightmapMerge,const FTransform & InRenderAreaWorldTransform,const FIntPoint & InRenderAreaSize,UTextureRenderTarget2D * InCombinedResult,const FName & InWeightmapLayerName)
```

AST · строки 96–102

```
97 Инициализирует — : RenderAreaWorldTransform(InRenderAreaWorldTransform) , RenderAreaSize(InRenderAreaSize) , CombinedResult(InCombinedResult) , LayerType(bInIsHeightmapMerge ? ELandscapeToolTargetType::Heightmap : (InWeightmapLayerName == UMaterialExpressionLandscapeVisibilityMask::ParameterName) ? ELandscapeToolTargetType::Visibility : ELandscapeToolTargetType::Weightmap) , WeightmapLayerName(InWeightmapLayerName)
102 Пустое тело функции.
```

<a id="sym-1451865"></a>

## ALandscapeBlueprintBrushBase::ALandscapeBlueprintBrushBase

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 107 · function

```
ALandscapeBlueprintBrushBase::ALandscapeBlueprintBrushBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 107–132

```
108 Инициализирует — : UpdateOnPropertyChange(true) , AffectHeightmap(false) , AffectWeightmap(false) , AffectVisibilityLayer(false) #if WITH_EDITORONLY_DATA , OwningLandscape(nullptr) , bIsVisible(true) , LastRequestLayersContentUpdateFrameNumber(InvalidLastRequestLayersContentUpdateFrameNumber)
118 Ветка препроцессора — #if WITH_EDITOR
119   Объявляет — USceneComponent* SceneComp = CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent"));
120   Записывает в RootComponent значение SceneComp
122   Записывает в PrimaryActorTick.bCanEverTick значение true
123   Записывает в PrimaryActorTick.TickGroup значение TG_DuringPhysics
124   Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
125   Вызывает PrimaryActorTick.SetTickFunctionEnable(true)
126   Записывает в bIsEditorOnlyActor значение true
129 Ветка препроцессора — #if WITH_EDITORONLY_DATA
130   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-1451866"></a>

## ALandscapeBlueprintBrushBase::Execute

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 137 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UTextureRenderTarget2D * ALandscapeBlueprintBrushBase::Execute(const FLandscapeBrushParameters & InParameters)
```

AST · строки 137–181

```
139 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ALandscapeBlueprintBrushBase::Execute)
140 Если ((InParameters.CombinedResult == nullptr) || (OwningLandscape == nullptr))
142   Возвращает nullptr
146 Объявляет — const FIntPoint NewLandscapeRenderTargetSize = FIntPoint(InParameters.CombinedResult->SizeX, InParameters.CombinedResult->SizeY);
147 Если (!CurrentRenderAreaWorldTransform.Equals(InParameters.RenderAreaWorldTransform) || (CurrentRenderAreaSize != InParameters.RenderAreaSize) || CurrentRenderTargetSize != NewLandscapeRenderTargetSize)
149   Записывает в CurrentRenderAreaWorldTransform значение InParameters.RenderAreaWorldTransform
150   Записывает в CurrentRenderAreaSize значение InParameters.RenderAreaSize
151   Записывает в CurrentRenderTargetSize значение NewLandscapeRenderTargetSize
153   Объявляет — TGuardValue<bool> AutoRestore(GAllowActorScriptExecutionInEditor, true);
154   Вызывает Initialize(CurrentRenderAreaWorldTransform, CurrentRenderAreaSize, CurrentRenderTargetSize)
158 Объявляет — FString LayerDetailString;
159 Если (InParameters.LayerType != ELandscapeToolTargetType::Heightmap)
161   Записывает в LayerDetailString значение FString::Format(TEXT(" ({0})"), { *InParameters.WeightmapLayerName.ToString() })
163 Объявляет — UTextureRenderTarget2D* Result = nullptr;
165 Вызывает RHI_BREADCRUMB_EVENT_GAMETHREAD_F("BP Render", "BP Render %s (%s): %s", GetActorNameOrLabel(), UEnum::GetDisplayValueAsText(InParameters.LayerType).ToString(), LayerDetailString)
167 Объявляет — TGuardValue<bool> AutoRestore(GAllowActorScriptExecutionInEditor, true);
168 Записывает в Result значение RenderLayer(InParameters)
172 Если ((Result != nullptr) && ((Result->SizeX != InParameters.CombinedResult->SizeX) || (Result->SizeY != InParameters.CombinedResult->SizeY)))
175   Вызывает UE_LOGF(LogLandscape, Warning, "In landscape %ls, the BP brush %ls failed to render for (%ls%ls). Make sure the brush properly implements RenderLayer and returns a render target of the appropriate size: expected (%i, %i), actual (%i, %i). This brush will be skipped until then.", *OwningLandscape->GetActorLabel(), *GetActorLabel(), *UEnum::GetDisplayValueAsText(InParameters.LayerType).ToString(), *LayerDetailString, InParameters.CombinedResult->SizeX, InParameters.CombinedResult->SizeY, Result->SizeX, Result->SizeY)
177   Записывает в Result значение nullptr
180 Возвращает Result
```

<a id="sym-1451867"></a>

## ALandscapeBlueprintBrushBase::Render_Implementation

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 185 · function

```
UTextureRenderTarget2D * ALandscapeBlueprintBrushBase::Render_Implementation(bool InIsHeightmap,UTextureRenderTarget2D * InCombinedResult,const FName & InWeightmapLayerName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 185–188

```
187 Возвращает nullptr
```

<a id="sym-1451868"></a>

## ALandscapeBlueprintBrushBase::RenderLayer_Implementation

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 190 · function

```
UTextureRenderTarget2D * ALandscapeBlueprintBrushBase::RenderLayer_Implementation(const FLandscapeBrushParameters & InParameters)
```

Возвращает результат RenderLayer_Native с аргументами InParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает RenderLayer_Native(InParameters)
```

<a id="sym-1451869"></a>

## ALandscapeBlueprintBrushBase::RenderLayer_Native

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 195 · function

```
UTextureRenderTarget2D * ALandscapeBlueprintBrushBase::RenderLayer_Native(const FLandscapeBrushParameters & InParameters)
```

AST · строки 195–201

```
197 Объявляет — const bool bIsHeightmap = InParameters.LayerType == ELandscapeToolTargetType::Heightmap;
200 Возвращает Render(bIsHeightmap, InParameters.CombinedResult, InParameters.WeightmapLayerName)
```

<a id="sym-1451870"></a>

## ALandscapeBlueprintBrushBase::Initialize_Implementation

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 205 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void ALandscapeBlueprintBrushBase::Initialize_Implementation(const FTransform & InLandscapeTransform,const FIntPoint & InLandscapeSize,const FIntPoint & InLandscapeRenderTargetSize)
```

Передаёт управление Initialize_Native с аргументами InLandscapeTransform, InLandscapeSize, InLandscapeRenderTargetSize. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает Initialize_Native(InLandscapeTransform, InLandscapeSize, InLandscapeRenderTargetSize)
```

<a id="sym-1451871"></a>

## ALandscapeBlueprintBrushBase::RequestLandscapeUpdate

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 210 · function

```
void ALandscapeBlueprintBrushBase::RequestLandscapeUpdate(bool bInUserTriggered)
```

AST · строки 210–233

```
212 Ветка препроцессора — #if WITH_EDITOR
213   Вызывает UE_LOGF(LogLandscape, Verbose, "ALandscapeBlueprintBrushBase::RequestLandscapeUpdate")
214   Если (OwningLandscape)
216     Объявляет — uint32 ModeMask = 0;
217     Если (CanAffectHeightmap())
219       Обновляет ModeMask операцией |= с ELandscapeLayerUpdateMode::Update_Heightmap_Editing_NoCollision
221     Если (CanAffectWeightmap() || CanAffectVisibilityLayer())
223       Обновляет ModeMask операцией |= с ELandscapeLayerUpdateMode::Update_Weightmap_Editing_NoCollision
225     Если (ModeMask)
227       Вызывает OwningLandscape->RequestLayersContentUpdateForceAll((ELandscapeLayerUpdateMode)ModeMask, bInUserTriggered)
229       Записывает в LastRequestLayersContentUpdateFrameNumber значение GFrameNumber == InvalidLastRequestLayersContentUpdateFrameNumber ? GFrameNumber + 1 : GFrameNumber
```

<a id="sym-1451872"></a>

## ALandscapeBlueprintBrushBase::SetCanAffectHeightmap

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 235 · function

```
void ALandscapeBlueprintBrushBase::SetCanAffectHeightmap(bool bInCanAffectHeightmap)
```

AST · строки 235–248

```
237 Ветка препроцессора — #if WITH_EDITORONLY_DATA
238   Если (bInCanAffectHeightmap != AffectHeightmap)
240     Вызывает Modify()
241     Записывает в AffectHeightmap значение bInCanAffectHeightmap
242     Если (OwningLandscape)
244       Вызывает OwningLandscape->OnBlueprintBrushChanged()
```

<a id="sym-1451873"></a>

## ALandscapeBlueprintBrushBase::SetCanAffectWeightmap

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 250 · function

```
void ALandscapeBlueprintBrushBase::SetCanAffectWeightmap(bool bInCanAffectWeightmap)
```

AST · строки 250–263

```
252 Ветка препроцессора — #if WITH_EDITORONLY_DATA
253   Если (bInCanAffectWeightmap != AffectWeightmap)
255     Вызывает Modify()
256     Записывает в AffectWeightmap значение bInCanAffectWeightmap
257     Если (OwningLandscape)
259       Вызывает OwningLandscape->OnBlueprintBrushChanged()
```

<a id="sym-1451874"></a>

## ALandscapeBlueprintBrushBase::SetCanAffectVisibilityLayer

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 265 · function

```
void ALandscapeBlueprintBrushBase::SetCanAffectVisibilityLayer(bool bInCanAffectVisibilityLayer)
```

AST · строки 265–278

```
267 Ветка препроцессора — #if WITH_EDITORONLY_DATA
268   Если (bInCanAffectVisibilityLayer != AffectVisibilityLayer)
270     Вызывает Modify()
271     Записывает в AffectVisibilityLayer значение bInCanAffectVisibilityLayer
272     Если (OwningLandscape)
274       Вызывает OwningLandscape->OnBlueprintBrushChanged()
```

<a id="sym-1451875"></a>

## ALandscapeBlueprintBrushBase::SetUsePowerOfTwoRenderTarget

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 280 · function

```
void ALandscapeBlueprintBrushBase::SetUsePowerOfTwoRenderTarget(bool bInUsePowerOfTwoRenderTarget)
```

AST · строки 280–293

```
282 Ветка препроцессора — #if WITH_EDITORONLY_DATA
283   Если (bInUsePowerOfTwoRenderTarget != bUsePowerOfTwoRenderTarget)
285     Вызывает Modify()
286     Записывает в bUsePowerOfTwoRenderTarget значение bInUsePowerOfTwoRenderTarget
287     Если (OwningLandscape)
289       Вызывает OwningLandscape->OnBlueprintBrushChanged()
```

<a id="sym-1451876"></a>

## ALandscapeBlueprintBrushBase::GetRendererStateInfo

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 297 · function

```
void ALandscapeBlueprintBrushBase::GetRendererStateInfo(const UE::Landscape::EditLayers::FMergeContext * InMergeContext,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutSupportedTargetTypeState,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutEnabledTargetTypeState,TArray<UE::Landscape::EditLayers::FTargetLayerGroup> & OutTargetLayerGroups) const
```

AST · строки 297–346

```
302 Если (CanAffectHeightmap())
304   Вызывает OutSupportedTargetTypeState.AddTargetTypeMask(ELandscapeToolTargetTypeFlags::Heightmap)
306 Если (CanAffectWeightmap())
308   Вызывает OutSupportedTargetTypeState.AddTargetTypeMask(ELandscapeToolTargetTypeFlags::Weightmap)
310 Если (CanAffectVisibilityLayer())
312   Вызывает OutSupportedTargetTypeState.AddTargetTypeMask(ELandscapeToolTargetTypeFlags::Visibility)
316 Если (AffectsHeightmap())
318   Вызывает OutEnabledTargetTypeState.AddTargetTypeMask(ELandscapeToolTargetTypeFlags::Heightmap)
320 Если (AffectsWeightmap())
322   Вызывает OutEnabledTargetTypeState.AddTargetTypeMask(ELandscapeToolTargetTypeFlags::Weightmap)
324 Если (AffectsVisibilityLayer())
326   Вызывает OutEnabledTargetTypeState.AddTargetTypeMask(ELandscapeToolTargetTypeFlags::Visibility)
330 Если (!InMergeContext->IsHeightmapMerge() && CanAffectWeightmap())
332   Вызывает InMergeContext->ForEachValidTargetLayer( [InMergeContext, this, &OutSupportedTargetTypeState, &OutEnabledTargetTypeState](int32 InTargetLayerIndex, const FName& InTargetLayerName, ULandscapeLayerInfoObject* InWeightmapLayerInfo) { if (CanAffectWeightmapLayer(InTargetLayerName) && InMergeContext->IsValidTargetLayerName(InTargetLayerName)) { OutSupportedTargetTypeState.AddWeightmap(InTargetLayerIndex); if (AffectsWeightmapLayer(InTargetLayerName)) { OutEnabledTargetTypeState.AddWeightmap(InTargetLayerIndex); } } return true; })
```

<a id="sym-1451877"></a>

## ALandscapeBlueprintBrushBase::GetRendererStateInfo::__anon6da3a30c0102

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 334 · function

```
ALandscapeBlueprintBrushBase::GetRendererStateInfo::__anon6da3a30c0102(int32 InTargetLayerIndex, const FName& InTargetLayerName, ULandscapeLayerInfoObject* InWeightmapLayerInfo)
```

Лямбда AST · строки 334–344

```
333 Захват лямбды — [InMergeContext, this, &OutSupportedTargetTypeState, &OutEnabledTargetTypeState]
335 Если (CanAffectWeightmapLayer(InTargetLayerName) && InMergeContext->IsValidTargetLayerName(InTargetLayerName))
337   Вызывает OutSupportedTargetTypeState.AddWeightmap(InTargetLayerIndex)
338   Если (AffectsWeightmapLayer(InTargetLayerName))
340     Вызывает OutEnabledTargetTypeState.AddWeightmap(InTargetLayerIndex)
343 Возвращает true
```

<a id="sym-1451878"></a>

## ALandscapeBlueprintBrushBase::GetRenderItems

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 348 · function

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> ALandscapeBlueprintBrushBase::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

AST · строки 348–366

```
350 Объявляет — using namespace UE::Landscape::EditLayers;
352 Объявляет — FEditLayerTargetTypeState SupportedTargetTypeState(InMergeContext);
353 Объявляет — FEditLayerTargetTypeState EnabledTargetTypeState(InMergeContext);
354 Объявляет — TArray<FTargetLayerGroup> DummyTargetLayerGroups;
355 Вызывает GetRendererStateInfo(InMergeContext, SupportedTargetTypeState, EnabledTargetTypeState, DummyTargetLayerGroups)
360 Объявляет — FInputWorldArea InputWorldArea(FInputWorldArea::CreateInfinite());
362 Объявляет — FOutputWorldArea OutputWorldArea(FOutputWorldArea::CreateLocalComponent());
365 Возвращает { FEditLayerRenderItem(EnabledTargetTypeState, InputWorldArea, OutputWorldArea, /*bModifyExistingWeightmapsOnly = */false)}
```

<a id="sym-1451879"></a>

## ALandscapeBlueprintBrushBase::RenderLayer

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 368 · function

```
bool ALandscapeBlueprintBrushBase::RenderLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

AST · строки 368–493

```
370 Объявляет — using namespace UE::Landscape;
372 Вызывает checkf(!RDGBuilderRecorder.IsRecording(), TEXT("ERenderFlags::RenderMode_Immediate means the command recorder should be recording at this point"))
377 Вызывает RenderParams.MergeRenderContext->CycleBlendRenderTargets(RDGBuilderRecorder)
378 Объявляет — ULandscapeScratchRenderTarget* WriteRT = RenderParams.MergeRenderContext->GetBlendRenderTargetWrite();
379 Объявляет — ULandscapeScratchRenderTarget* CurrentLayerReadRT = RenderParams.MergeRenderContext->GetBlendRenderTargetRead();
381 Вызывает WriteRT->TransitionTo(ERHIAccess::RTV, RDGBuilderRecorder)
382 Вызывает CurrentLayerReadRT->TransitionTo(ERHIAccess::SRVMask, RDGBuilderRecorder)
384 Объявляет — const bool bIsHeightmapMerge = RenderParams.MergeRenderContext->IsHeightmapMerge();
385 Объявляет — const TArray<FName> EnabledWeightmaps = RenderParams.RendererState.GetActiveTargetWeightmaps();
387 Объявляет — ULandscapeEditResourcesSubsystem* LandscapeEditResourcesSubsystem = GEngine->GetEngineSubsystem<ULandscapeEditResourcesSubsystem>();
388 Вызывает check(LandscapeEditResourcesSubsystem != nullptr)
389 Объявляет — ULandscapeScratchRenderTarget* CurrentLayerReadRT2D = CurrentLayerReadRT;
394 Вызывает check((bIsHeightmapMerge && (CurrentLayerReadRT->IsTexture2D() && WriteRT->IsTexture2D())) || (!bIsHeightmapMerge && (CurrentLayerReadRT->IsTexture2DArray() && WriteRT->IsTexture2DArray())))
401 Объявляет — FIntPoint RenderTargetIdealSize = RenderParams.RenderAreaSectionRect.Size().ComponentMax(CurrentRenderAreaSize);
402 Если (bUsePowerOfTwoRenderTarget)
405   Записывает в RenderTargetIdealSize.X значение FMath::RoundUpToPowerOfTwo(RenderTargetIdealSize.X)
406   Записывает в RenderTargetIdealSize.Y значение FMath::RoundUpToPowerOfTwo(RenderTargetIdealSize.Y)
410 Объявляет — FScratchRenderTargetParams ScratchRenderTargetParams(TEXT("BPBrushScratchRT"), /*bInExactDimensions = */true, /*bInUseUAV = */false, /*bInTargetArraySlicesIndependently = */false, RenderTargetIdealSize, /*InNumSlices = */0, CurrentLayerReadRT->GetFormat(), CurrentLayerReadRT->GetClearColor(), ERHIAccess::CopyDest);
412 Объявляет — FScratchRenderTargetScope ScratchTexture(ScratchRenderTargetParams);
413 Записывает в CurrentLayerReadRT2D значение ScratchTexture.RenderTarget
416 Вызывает CurrentLayerReadRT->TransitionTo(ERHIAccess::CopySrc, RDGBuilderRecorder)
418 Объявляет — const int32 NumTargetLayersInGroup = RenderParams.TargetLayerGroupLayerNames.Num();
419 Цикл — for (int32 TargetLayerIndexInGroup = 0; TargetLayerIndexInGroup < NumTargetLayersInGroup; ++TargetLayerIndexInGroup)
421   Объявляет — const FName TargetLayerName = RenderParams.TargetLayerGroupLayerNames[TargetLayerIndexInGroup];
422   Вызывает RHI_BREADCRUMB_EVENT_GAMETHREAD_F("Render Layer", "Render %s", TargetLayerName)
426   Вызывает RHI_BREADCRUMB_EVENT_GAMETHREAD_F("Copy Source", "Copy Source (slice %i) -> %s", TargetLayerIndexInGroup, CurrentLayerReadRT2D->GetDebugName())
427   Объявляет — ULandscapeScratchRenderTarget::FCopyFromScratchRenderTargetParams CopyParams(CurrentLayerReadRT);
429   Записывает в CopyParams.CopySize значение RenderParams.RenderAreaSectionRect.Size()
431   Записывает в CopyParams.SourceSliceIndex значение TargetLayerIndexInGroup
432   Вызывает CurrentLayerReadRT2D->CopyFrom(CopyParams, RDGBuilderRecorder)
434   Вызывает CurrentLayerReadRT2D->TransitionTo(ERHIAccess::SRVMask, RDGBuilderRecorder)
436   Вызывает check(CurrentLayerReadRT2D->GetCurrentState() == ERHIAccess::SRVMask)
438   Объявляет — UTextureRenderTarget2D* ReadRT2D = CurrentLayerReadRT2D->GetRenderTarget2D();
440   Объявляет — UTextureRenderTarget2D* OutputRT2D = ReadRT2D;
444   Если (bIsHeightmapMerge || EnabledWeightmaps.Contains(TargetLayerName))
447     Объявляет — FLandscapeBrushParameters BrushParameters(bIsHeightmapMerge, RenderParams.RenderAreaWorldTransform, RenderParams.RenderAreaSectionRect.Size(), ReadRT2D, TargetLayerName);
448     Если (UTextureRenderTarget2D* BrushOutputRT2D = Execute(BrushParameters))
451       Записывает в OutputRT2D значение BrushOutputRT2D
456   Вызывает check((OutputRT2D->SizeX == ReadRT2D->SizeX) && (OutputRT2D->SizeY == ReadRT2D->SizeY))
460   Вызывает RHI_BREADCRUMB_EVENT_GAMETHREAD_F("Resolve BP Render Result", "Resolve BP Render Result -> %s (slice %i)", WriteRT->GetDebugName(), TargetLayerIndexInGroup)
462   Вызывает ENQUEUE_RENDER_COMMAND(ResolveLayerData)( [ InputResource = OutputRT2D->GetResource() , OutputResource = WriteRT->GetRenderTarget()->GetResource() , SliceIndex = TargetLayerIndexInGroup , bIsHeightmapMerge // It's important to copy only the needed size, because OutputRT2D is currently sized after ReadRT2D, which can be a render target larger than it needs to be (because 
				//  it can come from ScratchTexture, whose size may be larger than RenderParams.RenderAreaSectionRect)
				, ResolveTextureSize = RenderParams.RenderAreaSectionRect.Size()](FRHICommandListImmediate& InRHICmdList) mutable
			{
					FRDGBuilder GraphBuilder(InRHICmdList, RDG_EVENT_NAME("ResolveLayerData"));
					FRDGTextureRef InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InputResource->GetTextureRHI(), TEXT("InputTexture")));
					FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputResource->GetTextureRHI(), TEXT("OutputTexture")));

					FLandscapeEditLayersResolveLayerDataPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FLandscapeEditLayersResolveLayerDataPS::FParameters>();
					PassParameters->RenderTargets[0] = FRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ELoad, /*InMipIndex = */0, SliceIndex);
					PassParameters->InSourceTexture = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(InputTexture));

					FLandscapeEditLayersResolveLayerDataPS::ResolveLayerData(GraphBuilder, PassParameters, ResolveTextureSize, /*bResolveWeightmap = */!bIsHeightmapMerge);

					// Don't let the graph builder transition the output texture back to SRVMask GraphBuilder.SetTextureAccessFinal(OutputTexture, ERHIAccess::RTV); GraphBuilder.Execute(); })
489 Вызывает WriteRT->TransitionTo(ERHIAccess::RTV, RDGBuilderRecorder)
490 Вызывает CurrentLayerReadRT->TransitionTo(ERHIAccess::SRVMask, RDGBuilderRecorder)
492 Возвращает true
```

<a id="sym-1451880"></a>

## ALandscapeBlueprintBrushBase::RenderLayer::__anon6da3a30c0202

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 470 · function

```
ALandscapeBlueprintBrushBase::RenderLayer::__anon6da3a30c0202(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 470–484

```
463 Захват лямбды — [ InputResource = OutputRT2D->GetResource() , OutputResource = WriteRT->GetRenderTarget()->GetResource() , SliceIndex = TargetLayerIndexInGroup , bIsHeightmapMerge // It's important to copy only the needed size, because OutputRT2D is currently sized after ReadRT2D, which can be a render target larger than it needs to be (because // it can come from ScratchTexture, whose size may be larger than RenderParams.RenderAreaSectionRect) , ResolveTextureSize = RenderParams.RenderAreaSectionRect.Size()]
471 Объявляет — FRDGBuilder GraphBuilder(InRHICmdList, RDG_EVENT_NAME("ResolveLayerData"));
472 Объявляет — FRDGTextureRef InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InputResource->GetTextureRHI(), TEXT("InputTexture")));
473 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputResource->GetTextureRHI(), TEXT("OutputTexture")));
475 Объявляет — FLandscapeEditLayersResolveLayerDataPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FLandscapeEditLayersResolveLayerDataPS::FParameters>();
476 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ELoad, /*InMipIndex = */0, SliceIndex)
477 Записывает в PassParameters->InSourceTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(InputTexture))
479 Вызывает FLandscapeEditLayersResolveLayerDataPS::ResolveLayerData(GraphBuilder, PassParameters, ResolveTextureSize, /*bResolveWeightmap = */!bIsHeightmapMerge)
482 Вызывает GraphBuilder.SetTextureAccessFinal(OutputTexture, ERHIAccess::RTV)
483 Вызывает GraphBuilder.Execute()
```

<a id="sym-1451881"></a>

## ALandscapeBlueprintBrushBase::GetEditLayerRendererDebugName

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 495 · function

```
FString ALandscapeBlueprintBrushBase::GetEditLayerRendererDebugName() const
```

Возвращает результат GetActorNameOrLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает GetActorNameOrLabel()
```

<a id="sym-1451882"></a>

## ALandscapeBlueprintBrushBase::GetEditLayerRendererStates

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 500 · function

```
TArray<UE::Landscape::EditLayers::FEditLayerRendererState> ALandscapeBlueprintBrushBase::GetEditLayerRendererStates(const UE::Landscape::EditLayers::FMergeContext * InMergeContext)
```

AST · строки 500–516

```
502 Объявляет — using namespace UE::Landscape::EditLayers;
504 Если (OwningLandscape == nullptr)
506   Возвращает {}
509 Объявляет — FEditLayerRendererState RendererState(InMergeContext, this);
511 Если (InMergeContext->ShouldSkipProceduralRenderers())
513   Вызывает RendererState.DisableTargetTypeMask(ELandscapeToolTargetTypeFlags::All)
515 Возвращает { RendererState }
```

<a id="sym-1451883"></a>

## ALandscapeBlueprintBrushBase::PushDeferredLayersContentUpdate

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 518 · function

```
void ALandscapeBlueprintBrushBase::PushDeferredLayersContentUpdate()
```

AST · строки 518–541

```
522 Если (OwningLandscape != nullptr && LastRequestLayersContentUpdateFrameNumber != InvalidLastRequestLayersContentUpdateFrameNumber && LastRequestLayersContentUpdateFrameNumber + CVarLandscapeBrushPadding.GetValueOnAnyThread() <= GFrameNumber)
526   Объявляет — uint32 ModeMask = 0;
527   Если (AffectsHeightmap())
529     Обновляет ModeMask операцией |= с ELandscapeLayerUpdateMode::Update_Heightmap_All
531   Если (AffectsWeightmap() || AffectsVisibilityLayer())
533     Обновляет ModeMask операцией |= с ELandscapeLayerUpdateMode::Update_Weightmap_All
535   Если (ModeMask)
537     Вызывает OwningLandscape->RequestLayersContentUpdateForceAll((ELandscapeLayerUpdateMode)ModeMask)
539   Записывает в LastRequestLayersContentUpdateFrameNumber значение InvalidLastRequestLayersContentUpdateFrameNumber
```

<a id="sym-1451884"></a>

## ALandscapeBlueprintBrushBase::Tick

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 543 · function

```
void ALandscapeBlueprintBrushBase::Tick(float DeltaSeconds)
```

AST · строки 543–553

```
546 Если (GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
548   Объявляет — TGuardValue<bool> AutoRestore(GAllowActorScriptExecutionInEditor, true);
549   Вызывает ReceiveTick(DeltaSeconds)
552 Вызывает Super::Tick(DeltaSeconds)
```

<a id="sym-1451885"></a>

## ALandscapeBlueprintBrushBase::ShouldTickIfViewportsOnly

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 555 · function

```
bool ALandscapeBlueprintBrushBase::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 555–558

```
557 Возвращает true
```

<a id="sym-1451886"></a>

## ALandscapeBlueprintBrushBase::IsLayerUpdatePending

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 560 · function

```
bool ALandscapeBlueprintBrushBase::IsLayerUpdatePending() const
```

AST · строки 560–563

```
562 Возвращает GFrameNumber < LastRequestLayersContentUpdateFrameNumber + CVarLandscapeBrushPadding.GetValueOnAnyThread()
```

<a id="sym-1451887"></a>

## ALandscapeBlueprintBrushBase::SetIsVisible

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 565 · function

```
void ALandscapeBlueprintBrushBase::SetIsVisible(bool bInIsVisible)
```

AST · строки 565–573

```
567 Вызывает Modify()
568 Записывает в bIsVisible значение bInIsVisible
569 Если (OwningLandscape)
571   Вызывает OwningLandscape->OnBlueprintBrushChanged()
```

<a id="sym-1451888"></a>

## ALandscapeBlueprintBrushBase::CanAffectWeightmapLayer

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 575 · function

```
bool ALandscapeBlueprintBrushBase::CanAffectWeightmapLayer(const FName & InLayerName) const
```

AST · строки 575–585

```
577 Если (!CanAffectWeightmap())
579   Возвращает false
584 Возвращает AffectedWeightmapLayers.Contains(InLayerName)
```

<a id="sym-1451889"></a>

## ALandscapeBlueprintBrushBase::AffectsHeightmap

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 587 · function

```
bool ALandscapeBlueprintBrushBase::AffectsHeightmap() const
```

AST · строки 587–590

```
589 Возвращает CanAffectHeightmap() && IsVisible()
```

<a id="sym-1451890"></a>

## ALandscapeBlueprintBrushBase::AffectsWeightmap

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 592 · function

```
bool ALandscapeBlueprintBrushBase::AffectsWeightmap() const
```

AST · строки 592–595

```
594 Возвращает CanAffectWeightmap() && IsVisible()
```

<a id="sym-1451891"></a>

## ALandscapeBlueprintBrushBase::AffectsWeightmapLayer

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 597 · function

```
bool ALandscapeBlueprintBrushBase::AffectsWeightmapLayer(const FName & InLayerName) const
```

AST · строки 597–607

```
599 Если (!AffectsWeightmap())
601   Возвращает false
606 Возвращает AffectedWeightmapLayers.Contains(InLayerName)
```

<a id="sym-1451892"></a>

## ALandscapeBlueprintBrushBase::AffectsVisibilityLayer

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 609 · function

```
bool ALandscapeBlueprintBrushBase::AffectsVisibilityLayer() const
```

AST · строки 609–612

```
611 Возвращает CanAffectVisibilityLayer() && IsVisible()
```

<a id="sym-1451893"></a>

## ALandscapeBlueprintBrushBase::PostEditMove

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 614 · function

```
void ALandscapeBlueprintBrushBase::PostEditMove(bool bFinished)
```

AST · строки 614–618

```
616 Вызывает Super::PostEditMove(bFinished)
617 Вызывает RequestLandscapeUpdate()
```

<a id="sym-1451894"></a>

## ALandscapeBlueprintBrushBase::PostEditChangeProperty

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 620 · function

```
void ALandscapeBlueprintBrushBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 620–627

```
622 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
623 Если (OwningLandscape && UpdateOnPropertyChange)
625   Вызывает OwningLandscape->OnBlueprintBrushChanged()
```

<a id="sym-1451895"></a>

## ALandscapeBlueprintBrushBase::PostEditUndo

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 629 · function

```
void ALandscapeBlueprintBrushBase::PostEditUndo()
```

Передаёт управление RequestLandscapeUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 629–632

```
631 Вызывает RequestLandscapeUpdate()
```

<a id="sym-1451896"></a>

## ALandscapeBlueprintBrushBase::Destroyed

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 634 · function

```
void ALandscapeBlueprintBrushBase::Destroyed()
```

AST · строки 634–642

```
636 Вызывает Super::Destroyed()
637 Если (OwningLandscape && !GIsReinstancing)
639   Вызывает OwningLandscape->RemoveBrush(this)
641 Записывает в OwningLandscape значение nullptr
```

<a id="sym-1451897"></a>

## ALandscapeBlueprintBrushBase::CheckForErrors

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 644 · function

```
void ALandscapeBlueprintBrushBase::CheckForErrors()
```

AST · строки 644–658

```
646 Вызывает Super::CheckForErrors()
648 Если (GetWorld() && !IsTemplate())
650   Если (OwningLandscape == nullptr)
652     Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(this, FText::FromString(GetActorNameOrLabel()))) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_MissingLandscape", "This brush requires a Landscape. Add one to the map or remove the brush actor."))) ->AddToken(FMapErrorToken::Create(TEXT("LandscapeBrushMissingLandscape")))
```

<a id="sym-1451898"></a>

## ALandscapeBlueprintBrushBase::GetRenderDependencies

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 660 · function

```
void ALandscapeBlueprintBrushBase::GetRenderDependencies(TSet<UObject * > & OutDependencies)
```

AST · строки 660–666

```
662 Объявляет — TArray<UObject*> BPDependencies;
663 Вызывает GetBlueprintRenderDependencies(BPDependencies)
665 Вызывает OutDependencies.Append(BPDependencies)
```

<a id="sym-1451899"></a>

## ALandscapeBlueprintBrushBase::SetOwningLandscape

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 668 · function

```
void ALandscapeBlueprintBrushBase::SetOwningLandscape(ALandscape * InOwningLandscape)
```

AST · строки 668–689

```
670 Если (OwningLandscape == InOwningLandscape)
672   Завершает вызов без значения
675 Объявляет — const bool bAlwaysMarkDirty = false;
676 Вызывает Modify(bAlwaysMarkDirty)
678 Если (OwningLandscape)
680   Вызывает OwningLandscape->OnBlueprintBrushChanged()
683 Записывает в OwningLandscape значение InOwningLandscape
685 Если (OwningLandscape)
687   Вызывает OwningLandscape->OnBlueprintBrushChanged()
```

<a id="sym-1451900"></a>

## ALandscapeBlueprintBrushBase::GetOwningLandscape

Source/Runtime/Landscape/Private/LandscapeBlueprintBrushBase.cpp, строка 691 · function

```
ALandscape * ALandscapeBlueprintBrushBase::GetOwningLandscape() const
```

AST · строки 691–694

```
693 Возвращает OwningLandscape
```

<a id="sym-1451901"></a>

## ALandscapeProxy::EditorApplySpline

Source/Runtime/Landscape/Private/LandscapeBlueprintSupport.cpp, строка 20 · function

```
void ALandscapeProxy::EditorApplySpline(USplineComponent * InSplineComponent,float StartWidth,float EndWidth,float StartSideFalloff,float EndSideFalloff,float StartRoll,float EndRoll,int32 NumSubdivisions,bool bRaiseHeights,bool bLowerHeights,ULandscapeLayerInfoObject * PaintLayer,FName EditLayerName)
```

AST · строки 20–45

```
22 Ветка препроцессора — #if WITH_EDITOR
23   Если (InSplineComponent && !GetWorld()->IsGameWorld())
25     Если (ALandscape* Landscape = GetLandscapeInfo()->LandscapeActor.Get())
27       Объявляет — const ULandscapeEditLayerBase* EditLayer = Landscape->GetEditLayerConst(EditLayerName);
28       Если (EditLayer == nullptr)
30         Вызывает UE_LOGF(LogLandscape, Error, "Invalid landscape edit layer name (\"%ls\") for Edit Layers-enabled landscape. Cannot apply spline. ", *EditLayerName.ToString())
31         Завершает вызов без значения
34       Объявляет — FScopedSetLandscapeEditingLayer Scope(Landscape, EditLayer ? EditLayer->GetGuid() : FGuid(), [=] { Landscape->RequestLayersContentUpdate(ELandscapeLayerUpdateMode::Update_All); });
36       Объявляет — TArray<FLandscapeSplineInterpPoint> Points;
37       Объявляет — LandscapeSplineRaster::FPointifyFalloffs Falloffs(StartSideFalloff, EndSideFalloff);
38       Вызывает LandscapeSplineRaster::Pointify(StaticCastPtr<const USplineComponent, USplineComponent>(InSplineComponent)->GetSplinePointsPosition(), Points, NumSubdivisions, 0.0f, 0.0f, StartWidth, EndWidth, StartWidth, EndWidth, Falloffs, StartRoll, EndRoll)
40       Объявляет — FTransform SplineToWorld = InSplineComponent->GetComponentTransform();
41       Вызывает LandscapeSplineRaster::RasterizeSegmentPoints(GetLandscapeInfo(), MoveTemp(Points), SplineToWorld, bRaiseHeights, bLowerHeights, PaintLayer)
```

<a id="sym-1451902"></a>

## ALandscapeProxy::EditorApplySpline::__anon2d2de52a0102

Source/Runtime/Landscape/Private/LandscapeBlueprintSupport.cpp, строка 34 · function

```
ALandscapeProxy::EditorApplySpline::__anon2d2de52a0102
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [=]
34 Вызывает Landscape->RequestLayersContentUpdate(ELandscapeLayerUpdateMode::Update_All)
```

<a id="sym-1451903"></a>

## ALandscapeProxy::SetLandscapeMaterialTextureParameterValue

Source/Runtime/Landscape/Private/LandscapeBlueprintSupport.cpp, строка 47 · function

```
void ALandscapeProxy::SetLandscapeMaterialTextureParameterValue(FName ParameterName,class UTexture * Value)
```

AST · строки 47–62

```
49 Если (bUseDynamicMaterialInstance)
51   Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
53     Перебор — for (UMaterialInstanceDynamic* MaterialInstance : Component->MaterialInstancesDynamic)
55       Если (MaterialInstance != nullptr)
57         Вызывает MaterialInstance->SetTextureParameterValue(ParameterName, Value)
```

<a id="sym-1451904"></a>

## ALandscapeProxy::SetLandscapeMaterialVectorParameterValue

Source/Runtime/Landscape/Private/LandscapeBlueprintSupport.cpp, строка 64 · function

```
void ALandscapeProxy::SetLandscapeMaterialVectorParameterValue(FName ParameterName,FLinearColor Value)
```

AST · строки 64–79

```
66 Если (bUseDynamicMaterialInstance)
68   Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
70     Перебор — for (UMaterialInstanceDynamic* MaterialInstance : Component->MaterialInstancesDynamic)
72       Если (MaterialInstance != nullptr)
74         Вызывает MaterialInstance->SetVectorParameterValue(ParameterName, Value)
```

<a id="sym-1451905"></a>

## ALandscapeProxy::SetLandscapeMaterialScalarParameterValue

Source/Runtime/Landscape/Private/LandscapeBlueprintSupport.cpp, строка 81 · function

```
void ALandscapeProxy::SetLandscapeMaterialScalarParameterValue(FName ParameterName,float Value)
```

AST · строки 81–96

```
83 Если (bUseDynamicMaterialInstance)
85   Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
87     Перебор — for (UMaterialInstanceDynamic* MaterialInstance : Component->MaterialInstancesDynamic)
89       Если (MaterialInstance != nullptr)
91         Вызывает MaterialInstance->SetScalarParameterValue(ParameterName, Value)
```

<a id="sym-1451906"></a>

## ALandscapeProxy::EditorSetLandscapeMaterial

Source/Runtime/Landscape/Private/LandscapeBlueprintSupport.cpp, строка 98 · function

```
void ALandscapeProxy::EditorSetLandscapeMaterial(UMaterialInterface * NewLandscapeMaterial)
```

AST · строки 98–108

```
100 Ветка препроцессора — #if WITH_EDITOR
101   Если (!GetWorld()->IsGameWorld())
103     Записывает в LandscapeMaterial значение NewLandscapeMaterial
104     Объявляет — FPropertyChangedEvent PropertyChangedEvent(FindFieldChecked<FProperty>(GetClass(), FName("LandscapeMaterial")));
105     Вызывает PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1451907"></a>

## ULandscapeComponent::EditorGetPaintLayerWeightByNameAtLocation

Source/Runtime/Landscape/Private/LandscapeBlueprintSupport.cpp, строка 110 · function

```
float ULandscapeComponent::EditorGetPaintLayerWeightByNameAtLocation(const FVector & InLocation,const FName InPaintLayerName)
```

AST · строки 110–119

```
112 Ветка препроцессора — #if WITH_EDITOR
113   Объявляет — ULandscapeInfo* LandscapeInfo = GetLandscapeInfo();
114   Объявляет — ULandscapeLayerInfoObject* PaintLayer = LandscapeInfo ? LandscapeInfo->GetLayerInfoByName(InPaintLayerName) : nullptr;
115   Возвращает GetLayerWeightAtLocation(InLocation, PaintLayer)
116   Ветка препроцессора — #else
117     Возвращает 0.f
```

<a id="sym-1451908"></a>

## ULandscapeComponent::EditorGetPaintLayerWeightAtLocation

Source/Runtime/Landscape/Private/LandscapeBlueprintSupport.cpp, строка 121 · function

```
float ULandscapeComponent::EditorGetPaintLayerWeightAtLocation(const FVector & InLocation,ULandscapeLayerInfoObject * PaintLayer)
```

AST · строки 121–130

```
123 Ветка препроцессора — #if WITH_EDITOR
124   Если (PaintLayer)
126     Возвращает GetLayerWeightAtLocation(InLocation, PaintLayer)
129 Возвращает 0.f
```

<a id="sym-1451909"></a>

## ALandscapeProxy::SetVirtualTextureRenderPassType

Source/Runtime/Landscape/Private/LandscapeBlueprintSupport.cpp, строка 132 · function

```
void ALandscapeProxy::SetVirtualTextureRenderPassType(ERuntimeVirtualTextureMainPassType InType)
```

AST · строки 132–146

```
134 Если (InType != VirtualTextureRenderPassType)
136   Записывает в VirtualTextureRenderPassType значение InType
138   Перебор — for (ULandscapeComponent* Component : LandscapeComponents)
140     Если (Component != nullptr)
142       Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1451910"></a>

## OnCVarLandscapeShowCollisionMeshChanged

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 86 · function

```
void OnCVarLandscapeShowCollisionMeshChanged(IConsoleVariable *)
```

AST · строки 86–92

```
88 Перебор — for (ULandscapeHeightfieldCollisionComponent* LandscapeHeightfieldCollisionComponent : TObjectRange<ULandscapeHeightfieldCollisionComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
90   Вызывает LandscapeHeightfieldCollisionComponent->MarkRenderStateDirty()
```

<a id="sym-1451911"></a>

## LandscapeCollisionCookStats::__anon7b8e7d840102

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 130 · function

```
LandscapeCollisionCookStats::__anon7b8e7d840102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 130–136

```
129 Захват лямбды — []
131 Если (!GLandscapeCollisionSkipDDC)
133   Вызывает HeightfieldUsageStats.LogStats(AddStat, TEXT("LandscapeCollision.Usage"), TEXT("Heightfield"))
134   Вызывает MeshUsageStats.LogStats(AddStat, TEXT("LandscapeCollision.Usage"), TEXT("Mesh"))
```

<a id="sym-1451912"></a>

## ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::FHeightfieldGeometryRef

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 151 · function

```
ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::FHeightfieldGeometryRef(FGuid & InGuid)
```

Границы Ctags · строки 151–154

```
153 Пустое тело функции.
```

<a id="sym-1451913"></a>

## ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::~FHeightfieldGeometryRef

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 156 · function

```
ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::~FHeightfieldGeometryRef()
```

Границы Ctags · строки 156–161

```
159 Вызывает UE_SCOPELOCK_SHARED_HEIGHTFIELD_REFS()
160 Вызывает GSharedHeightfieldRefs.Remove(Guid)
```

<a id="sym-1451914"></a>

## ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::GetResourceSizeEx

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 163 · function

```
void ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

Границы Ctags · строки 163–186

```
165 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
167 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(UsedChaosMaterials.GetAllocatedSize())
169 Если (HeightfieldGeometry.IsValid())
171   Объявляет — TArray<uint8> Data;
172   Объявляет — FMemoryWriter MemAr(Data);
173   Объявляет — Chaos::FChaosArchive ChaosAr(MemAr);
174   Вызывает HeightfieldGeometry->Serialize(ChaosAr)
175   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Data.Num())
178 Если (HeightfieldSimpleGeometry.IsValid())
180   Объявляет — TArray<uint8> Data;
181   Объявляет — FMemoryWriter MemAr(Data);
182   Объявляет — Chaos::FChaosArchive ChaosAr(MemAr);
183   Вызывает HeightfieldSimpleGeometry->Serialize(ChaosAr)
184   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Data.Num())
```

<a id="sym-1451915"></a>

## ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::FTriMeshGeometryRef

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 190 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::FTriMeshGeometryRef()
```

Границы Ctags · строки 190–192

```
191 Пустое тело функции.
```

<a id="sym-1451916"></a>

## ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::FTriMeshGeometryRef

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 195 · function

```
ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::FTriMeshGeometryRef(FGuid & InGuid)
```

Границы Ctags · строки 195–198

```
197 Пустое тело функции.
```

<a id="sym-1451917"></a>

## ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::~FTriMeshGeometryRef

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 201 · function

```
ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::~FTriMeshGeometryRef()
```

Границы Ctags · строки 201–203

```
202 Пустое тело функции.
```

<a id="sym-1451918"></a>

## ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::GetResourceSizeEx

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 206 · function

```
void ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

Границы Ctags · строки 206–208

```
207 Пустое тело функции.
```

<a id="sym-1451919"></a>

## GetHFDDCKeyString

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 214 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FString GetHFDDCKeyString(const FName & Format,bool bDefMaterial,const FGuid & StateId,const TArray<UPhysicalMaterial * > & PhysicalMaterials)
```

AST · строки 214–256

```
216 Объявляет — FGuid CombinedStateId;
218 Вызывает ensure(StateId.IsValid())
220 Если (bDefMaterial)
222   Записывает в CombinedStateId значение StateId
224 Иначе
227   Объявляет — FBufferArchive CombinedStateAr;
230   Объявляет — FGuid HeightfieldState = StateId;
231   Операция — CombinedStateAr << HeightfieldState
234   Перебор — for (UPhysicalMaterial* PhysicalMaterial : PhysicalMaterials)
236     Объявляет — FString PhysicalMaterialName = PhysicalMaterial->GetPathName().ToUpper();
237     Операция — CombinedStateAr << PhysicalMaterialName
240   Объявляет — uint32 Hash[5];
241   Вызывает FSHA1::HashBuffer(CombinedStateAr.GetData(), CombinedStateAr.Num(), (uint8*)Hash)
242   Записывает в CombinedStateId значение FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3])
245 Объявляет — FString InterfacePrefix = FString::Printf(TEXT("%s_%s"), TEXT("CHAOS"), Chaos::ChaosVersionGUID);
247 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
251   Вызывает InterfacePrefix.Append(TEXT("_arm64"))
254 Объявляет — const FString KeyPrefix = FString::Printf(TEXT("%s_%s_%s"), *InterfacePrefix, *Format.ToString(), (bDefMaterial ? TEXT("VIS") : TEXT("FULL")));
255 Возвращает FDerivedDataCacheInterface::BuildCacheKey(*KeyPrefix, LANDSCAPE_COLLISION_DERIVEDDATA_VER, *CombinedStateId.ToString())
```

<a id="sym-1451920"></a>

## ULandscapeHeightfieldCollisionComponent::OnRegister

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 258 · function

```
void ULandscapeHeightfieldCollisionComponent::OnRegister()
```

AST · строки 258–275

```
260 Вызывает Super::OnRegister()
262 Если (GetLandscapeProxy())
265   Объявляет — UWorld* World = GetLandscapeProxy()->GetWorld();
266   Если (World)
268     Объявляет — ULandscapeInfo* Info = GetLandscapeInfo();
269     Если (Info)
271       Вызывает Info->RegisterCollisionComponent(this)
```

<a id="sym-1451921"></a>

## ULandscapeHeightfieldCollisionComponent::OnUnregister

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 277 · function

```
void ULandscapeHeightfieldCollisionComponent::OnUnregister()
```

AST · строки 277–320

```
279 Вызывает Super::OnUnregister()
283 Если (HeightfieldRef)
285   Записывает в LocalHeightfieldGeometryRef значение HeightfieldRef->HeightfieldGeometry
286   Записывает в LocalHeightfieldSimpleGeometryRef значение HeightfieldRef->HeightfieldSimpleGeometry
296 Вызывает DeferredDestroyCollision(HeightfieldRef)
297 Записывает в HeightfieldRef значение nullptr
298 Записывает в HeightfieldGuid значение FGuid()
301 Объявляет — FWriteScopeLock Lock(CachedHeightFieldSamplesLock);
302 Вызывает CachedHeightFieldSamples.Empty()
305 Если (GetLandscapeProxy())
308   Объявляет — UWorld* World = GetLandscapeProxy()->GetWorld();
311   Если (World)
313     Объявляет — ULandscapeInfo* Info = GetLandscapeInfo();
314     Если (Info)
316       Вызывает Info->UnregisterCollisionComponent(this)
```

<a id="sym-1451922"></a>

## ULandscapeHeightfieldCollisionComponent::GetCollisionEnabled

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 322 · function

```
ECollisionEnabled::Type ULandscapeHeightfieldCollisionComponent::GetCollisionEnabled() const
```

AST · строки 322–331

```
324 Если (!HasAnyFlags(RF_ClassDefaultObject))
326   Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
328   Возвращает Proxy->BodyInstance.GetCollisionEnabled()
330 Возвращает ECollisionEnabled::QueryAndPhysics
```

<a id="sym-1451923"></a>

## ULandscapeHeightfieldCollisionComponent::GetCollisionResponseToChannel

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 333 · function

```
ECollisionResponse ULandscapeHeightfieldCollisionComponent::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

AST · строки 333–338

```
335 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
337 Возвращает Proxy->BodyInstance.GetResponseToChannel(Channel)
```

<a id="sym-1451924"></a>

## ULandscapeHeightfieldCollisionComponent::GetCollisionObjectType

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 340 · function

```
ECollisionChannel ULandscapeHeightfieldCollisionComponent::GetCollisionObjectType() const
```

AST · строки 340–345

```
342 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
344 Возвращает Proxy->BodyInstance.GetObjectType()
```

<a id="sym-1451925"></a>

## ULandscapeHeightfieldCollisionComponent::GetCollisionResponseToChannels

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 347 · function

```
const FCollisionResponseContainer & ULandscapeHeightfieldCollisionComponent::GetCollisionResponseToChannels() const
```

Границы Ctags · строки 347–352

```
349 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
351 Возвращает Proxy->BodyInstance.GetResponseToChannels()
```

<a id="sym-1451926"></a>

## ULandscapeHeightfieldCollisionComponent::AllowsAsyncPhysicsStateCreation

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 354 · function

```
bool ULandscapeHeightfieldCollisionComponent::AllowsAsyncPhysicsStateCreation() const
```

AST · строки 354–361

```
356 Ветка препроцессора — #if WITH_EDITOR
357   Возвращает Super::AllowsAsyncPhysicsStateCreation()
358   Ветка препроцессора — #else
359     Возвращает true
```

<a id="sym-1451927"></a>

## ULandscapeHeightfieldCollisionComponent::OnCreatePhysicsState

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 363 · function

```
void ULandscapeHeightfieldCollisionComponent::OnCreatePhysicsState()
```

AST · строки 363–540

```
365 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeHeightfieldCollisionComponent::OnCreatePhysicsState)
366 Вызывает USceneComponent::OnCreatePhysicsState()
368 Если (!BodyInstance.IsValidBodyInstance())
370   Вызывает CreateCollisionObject()
373   Вызывает MarkRenderStateDirty()
375   Если (IsValidRef(HeightfieldRef))
377     Объявляет — auto CreateShapesAndActors = [this]() { // Make transform for this landscape component PxActor FTransform LandscapeComponentTransform = GetComponentToWorld(); FMatrix LandscapeComponentMatrix = LandscapeComponentTransform.ToMatrixWithScale(); FVector LandscapeScale = LandscapeComponentMatrix.ExtractScaling(); const bool bCreateSimpleCollision = SimpleCollisionSizeQuads > 0; const float SimpleCollisionScale = bCreateSimpleCollision ? CollisionScale * CollisionSizeQuads / SimpleCollisionSizeQuads : 0; // Create the geometry FVector FinalScale(LandscapeScale.X * CollisionScale, LandscapeScale.Y * CollisionScale, LandscapeScale.Z * LANDSCAPE_ZSCALE); FActorCreationParams Params; Params.InitialTM = LandscapeComponentTransform; Params.InitialTM.SetScale3D(FVector(0)); Params.bQueryOnly = false; Params.bStatic = true; Params.Scene = GetWorld()->GetPhysicsScene(); #if USE_BODYINSTANCE_DEBUG_NAMES const FString DebugName = (GetOwner() != nullptr) ? FString::Printf(TEXT("%s:%s"), *GetOwner()->GetFullName(), *GetName()) : *GetName(); BodyInstance.CharDebugName = MakeShareable(new TArray<ANSICHAR>(StringToArray<ANSICHAR>(*DebugName, DebugName.Len() + 1))); Params.DebugName = BodyInstance.CharDebugName.IsValid() ? BodyInstance.CharDebugName->GetData() : nullptr; #endif FPhysicsActorHandle PhysHandle; FPhysicsInterface::CreateActor(Params, PhysHandle); Chaos::FRigidBodyHandle_External& Body_External = PhysHandle->GetGameThreadAPI(); Chaos::FShapesArray ShapeArray; TArray<Chaos::FImplicitObjectPtr> Geoms; // First add complex geometry HeightfieldRef->HeightfieldGeometry->SetScale(FinalScale * LandscapeComponentTransform.GetScale3D().GetSignVector()); Chaos::FImplicitObjectPtr ImplicitHeightField(HeightfieldRef->HeightfieldGeometry); Chaos::FImplicitObjectPtr ChaosHeightFieldFromCooked = MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(ImplicitHeightField, Chaos::FRigidTransform3(FTransform::Identity)); TUniquePtr<Chaos::FPerShapeData> NewShape = Chaos::FShapeInstanceProxy::Make(ShapeArray.Num(), ChaosHeightFieldFromCooked); // Setup filtering FPhysicsFilterBuilder Builder; Builder.SetOwnerID(GetOwner()->GetUniqueID()); Builder.SetComponentID(GetUniqueID()); Builder.SetCollisionChannelIndex(GetCollisionObjectType()); Builder.SetResponses(GetCollisionResponseToChannels()); // If we don't create separate collision for simple, this heightfield is used for both simple and complex. Builder.SetFlags(Chaos::EFilterFlags::SimpleCollision, !bCreateSimpleCollision); Builder.SetFlags(Chaos::EFilterFlags::ComplexCollision, true); Builder.SetFlags(Chaos::EFilterFlags::CCD, true); Builder.SetFlags(Chaos::EFilterFlags::StaticShape, true); const Chaos::Filter::FShapeFilterData ShapeFilterData = Builder.BuildShapeFilterData(); const Chaos::Filter::FInstanceData FilterInstanceData = Builder.BuildInstanceData(); NewShape->SetFilterInstanceData(FilterInstanceData); NewShape->SetShapeFilterData(ShapeFilterData); NewShape->SetMaterials(HeightfieldRef->UsedChaosMaterials); Geoms.Emplace(MoveTemp(ChaosHeightFieldFromCooked)); ShapeArray.Emplace(MoveTemp(NewShape)); // Add simple geometry if necessary if (bCreateSimpleCollision) { FVector FinalSimpleCollisionScale(LandscapeScale.X * SimpleCollisionScale, LandscapeScale.Y * SimpleCollisionScale, LandscapeScale.Z * LANDSCAPE_ZSCALE); HeightfieldRef->HeightfieldSimpleGeometry->SetScale(FinalSimpleCollisionScale); Chaos::FImplicitObjectPtr ImplicitHeightFieldSimple(HeightfieldRef->HeightfieldSimpleGeometry); Chaos::FImplicitObjectPtr ChaosSimpleHeightFieldFromCooked = MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(ImplicitHeightFieldSimple, Chaos::FRigidTransform3(FTransform::Identity)); TUniquePtr<Chaos::FPerShapeData> NewSimpleShape = Chaos::FShapeInstanceProxy::Make(ShapeArray.Num(), ChaosSimpleHeightFieldFromCooked); Builder.SetFlags(Chaos::EFilterFlags::ComplexCollision, false); Builder.SetFlags(Chaos::EFilterFlags::SimpleCollision, true); const Chaos::Filter::FShapeFilterData ShapeFilterDataSimple = Builder.BuildShapeFilterData(); NewSimpleShape->SetFilterInstanceData(FilterInstanceData); NewSimpleShape->SetShapeFilterData(Builder.BuildShapeFilterData()); NewSimpleShape->SetMaterials(HeightfieldRef->UsedChaosMaterials); Geoms.Emplace(MoveTemp(ChaosSimpleHeightFieldFromCooked)); ShapeArray.Emplace(MoveTemp(NewSimpleShape)); } #if WITH_EDITOR // Create a shape for a heightfield which is used only by the landscape editor if (!GetWorld()->IsGameWorld() && !GetOutermost()->bIsCookedForEditor) { HeightfieldRef->EditorHeightfieldGeometry->SetScale(FinalScale * LandscapeComponentTransform.GetScale3D().GetSignVector()); Chaos::FImplicitObjectPtr ImplicitEditorHeightField(HeightfieldRef->EditorHeightfieldGeometry); Chaos::FImplicitObjectPtr ChaosEditorHeightFieldFromCooked = MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(ImplicitEditorHeightField, Chaos::FRigidTransform3(FTransform::Identity)); TUniquePtr<Chaos::FPerShapeData> NewEditorShape = Chaos::FShapeInstanceProxy::Make(ShapeArray.Num(), ChaosEditorHeightFieldFromCooked); FCollisionResponseContainer CollisionResponse; CollisionResponse.SetAllChannels(ECollisionResponse::ECR_Ignore); CollisionResponse.SetResponse(ECollisionChannel::ECC_Visibility, ECR_Block); FPhysicsFilterBuilder EdBuilder; EdBuilder.SetCollisionChannelIndex(ECollisionChannel::ECC_Visibility); EdBuilder.SetResponses(CollisionResponse); EdBuilder.SetFlags(Chaos::EFilterFlags::SimpleCollision | Chaos::EFilterFlags::ComplexCollision, true); EdBuilder.SetFlags(Chaos::EFilterFlags::CCD, true); EdBuilder.SetFlags(Chaos::EFilterFlags::StaticShape, true); const Chaos::Filter::FShapeFilterData ShapeFilterDataEd = EdBuilder.BuildShapeFilterData(); NewEditorShape->SetShapeFilterData(ShapeFilterDataEd); NewEditorShape->SetFilterInstanceData(FilterInstanceData); NewEditorShape->SetMaterials(HeightfieldRef->UsedChaosMaterials); Geoms.Emplace(MoveTemp(ChaosEditorHeightFieldFromCooked)); ShapeArray.Emplace(MoveTemp(NewEditorShape)); } #endif // WITH_EDITOR // Push the shapes to the actor if (Geoms.Num() == 1) { Body_External.SetGeometry(Geoms[0]); } else { Body_External.SetGeometry(MakeImplicitObjectPtr<Chaos::FImplicitObjectUnion>(MoveTemp(Geoms))); } // Construct Shape Bounds for (auto& Shape : ShapeArray) { Chaos::FRigidTransform3 WorldTransform = Chaos::FRigidTransform3(Body_External.X(), Body_External.R()); Shape->UpdateShapeBounds(WorldTransform); } Body_External.MergeShapesArray(MoveTemp(ShapeArray)); // Set body instance data BodyInstance.PhysicsUserData = FPhysicsUserData(&BodyInstance); BodyInstance.OwnerComponent = this; BodyInstance.SetPhysicsActor(PhysHandle); Body_External.SetUserData(&BodyInstance.PhysicsUserData); return PhysHandle; };
520     Объявляет — FPhysScene* PhysScene = GetWorld()->GetPhysicsScene();
522     Объявляет — const bool bIsInGameThread = IsInGameThread();
523     Вызывает check(Chaos::CVars::bEnableAsyncInitBody || bIsInGameThread)
524     Объявляет — FPhysicsActorHandle PhysHandle = bIsInGameThread ? CreateShapesAndActors() : FPhysicsActorHandle();
525     Вызывает FPhysicsCommand::ExecuteWrite(PhysScene, [&PhysHandle, &CreateShapesAndActors, PhysScene, bIsInGameThread]() { PhysHandle = !bIsInGameThread ? CreateShapesAndActors() : PhysHandle; TArray<FPhysicsActorHandle> Actors = { PhysHandle }; const bool bImmediateAccelStructureInsertion = true; PhysScene->AddActorsToScene_AssumesLocked(Actors, bImmediateAccelStructureInsertion); })
533     Вызывает PhysScene->AddToComponentMaps(this, PhysHandle)
534     Если (BodyInstance.bNotifyRigidBodyCollision)
536       Вызывает PhysScene->RegisterForCollisionEvents(this)
```

<a id="sym-1451928"></a>

## ULandscapeHeightfieldCollisionComponent::OnCreatePhysicsState::__anon7b8e7d840202

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 378 · function

```
ULandscapeHeightfieldCollisionComponent::OnCreatePhysicsState::__anon7b8e7d840202()
```

Лямбда AST · строки 378–517

```
377 Захват лямбды — [this]
380 Объявляет — FTransform LandscapeComponentTransform = GetComponentToWorld();
381 Объявляет — FMatrix LandscapeComponentMatrix = LandscapeComponentTransform.ToMatrixWithScale();
382 Объявляет — FVector LandscapeScale = LandscapeComponentMatrix.ExtractScaling();
384 Объявляет — const bool bCreateSimpleCollision = SimpleCollisionSizeQuads > 0;
385 Объявляет — const float SimpleCollisionScale = bCreateSimpleCollision ? CollisionScale * CollisionSizeQuads / SimpleCollisionSizeQuads : 0;
388 Объявляет — FVector FinalScale(LandscapeScale.X * CollisionScale, LandscapeScale.Y * CollisionScale, LandscapeScale.Z * LANDSCAPE_ZSCALE);
390 Объявляет — FActorCreationParams Params;
391 Записывает в Params.InitialTM значение LandscapeComponentTransform
392 Вызывает Params.InitialTM.SetScale3D(FVector(0))
393 Записывает в Params.bQueryOnly значение false
394 Записывает в Params.bStatic значение true
395 Записывает в Params.Scene значение GetWorld()->GetPhysicsScene()
397 Ветка препроцессора — #if USE_BODYINSTANCE_DEBUG_NAMES
398   Объявляет — const FString DebugName = (GetOwner() != nullptr) ? FString::Printf(TEXT("%s:%s"), *GetOwner()->GetFullName(), *GetName()) : *GetName();
399   Записывает в BodyInstance.CharDebugName значение MakeShareable(new TArray<ANSICHAR>(StringToArray<ANSICHAR>(*DebugName, DebugName.Len() + 1)))
400   Записывает в Params.DebugName значение BodyInstance.CharDebugName.IsValid() ? BodyInstance.CharDebugName->GetData() : nullptr
403 Объявляет — FPhysicsActorHandle PhysHandle;
404 Вызывает FPhysicsInterface::CreateActor(Params, PhysHandle)
405 Объявляет — Chaos::FRigidBodyHandle_External& Body_External = PhysHandle->GetGameThreadAPI();
407 Объявляет — Chaos::FShapesArray ShapeArray;
408 Объявляет — TArray<Chaos::FImplicitObjectPtr> Geoms;
411 Вызывает HeightfieldRef->HeightfieldGeometry->SetScale(FinalScale * LandscapeComponentTransform.GetScale3D().GetSignVector())
412 Объявляет — Chaos::FImplicitObjectPtr ImplicitHeightField(HeightfieldRef->HeightfieldGeometry);
413 Объявляет — Chaos::FImplicitObjectPtr ChaosHeightFieldFromCooked = MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(ImplicitHeightField, Chaos::FRigidTransform3(FTransform::Identity));
415 Объявляет — TUniquePtr<Chaos::FPerShapeData> NewShape = Chaos::FShapeInstanceProxy::Make(ShapeArray.Num(), ChaosHeightFieldFromCooked);
418 Объявляет — FPhysicsFilterBuilder Builder;
419 Вызывает Builder.SetOwnerID(GetOwner()->GetUniqueID())
420 Вызывает Builder.SetComponentID(GetUniqueID())
421 Вызывает Builder.SetCollisionChannelIndex(GetCollisionObjectType())
422 Вызывает Builder.SetResponses(GetCollisionResponseToChannels())
424 Вызывает Builder.SetFlags(Chaos::EFilterFlags::SimpleCollision, !bCreateSimpleCollision)
425 Вызывает Builder.SetFlags(Chaos::EFilterFlags::ComplexCollision, true)
426 Вызывает Builder.SetFlags(Chaos::EFilterFlags::CCD, true)
427 Вызывает Builder.SetFlags(Chaos::EFilterFlags::StaticShape, true)
429 Объявляет — const Chaos::Filter::FShapeFilterData ShapeFilterData = Builder.BuildShapeFilterData();
430 Объявляет — const Chaos::Filter::FInstanceData FilterInstanceData = Builder.BuildInstanceData();
432 Вызывает NewShape->SetFilterInstanceData(FilterInstanceData)
433 Вызывает NewShape->SetShapeFilterData(ShapeFilterData)
434 Вызывает NewShape->SetMaterials(HeightfieldRef->UsedChaosMaterials)
436 Вызывает Geoms.Emplace(MoveTemp(ChaosHeightFieldFromCooked))
437 Вызывает ShapeArray.Emplace(MoveTemp(NewShape))
440 Если (bCreateSimpleCollision)
442   Объявляет — FVector FinalSimpleCollisionScale(LandscapeScale.X * SimpleCollisionScale, LandscapeScale.Y * SimpleCollisionScale, LandscapeScale.Z * LANDSCAPE_ZSCALE);
443   Вызывает HeightfieldRef->HeightfieldSimpleGeometry->SetScale(FinalSimpleCollisionScale)
444   Объявляет — Chaos::FImplicitObjectPtr ImplicitHeightFieldSimple(HeightfieldRef->HeightfieldSimpleGeometry);
445   Объявляет — Chaos::FImplicitObjectPtr ChaosSimpleHeightFieldFromCooked = MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(ImplicitHeightFieldSimple, Chaos::FRigidTransform3(FTransform::Identity));
447   Объявляет — TUniquePtr<Chaos::FPerShapeData> NewSimpleShape = Chaos::FShapeInstanceProxy::Make(ShapeArray.Num(), ChaosSimpleHeightFieldFromCooked);
449   Вызывает Builder.SetFlags(Chaos::EFilterFlags::ComplexCollision, false)
450   Вызывает Builder.SetFlags(Chaos::EFilterFlags::SimpleCollision, true)
451   Объявляет — const Chaos::Filter::FShapeFilterData ShapeFilterDataSimple = Builder.BuildShapeFilterData();
453   Вызывает NewSimpleShape->SetFilterInstanceData(FilterInstanceData)
454   Вызывает NewSimpleShape->SetShapeFilterData(Builder.BuildShapeFilterData())
455   Вызывает NewSimpleShape->SetMaterials(HeightfieldRef->UsedChaosMaterials)
457   Вызывает Geoms.Emplace(MoveTemp(ChaosSimpleHeightFieldFromCooked))
458   Вызывает ShapeArray.Emplace(MoveTemp(NewSimpleShape))
461 Ветка препроцессора — #if WITH_EDITOR
463   Если (!GetWorld()->IsGameWorld() && !GetOutermost()->bIsCookedForEditor)
465     Вызывает HeightfieldRef->EditorHeightfieldGeometry->SetScale(FinalScale * LandscapeComponentTransform.GetScale3D().GetSignVector())
466     Объявляет — Chaos::FImplicitObjectPtr ImplicitEditorHeightField(HeightfieldRef->EditorHeightfieldGeometry);
467     Объявляет — Chaos::FImplicitObjectPtr ChaosEditorHeightFieldFromCooked = MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(ImplicitEditorHeightField, Chaos::FRigidTransform3(FTransform::Identity));
469     Объявляет — TUniquePtr<Chaos::FPerShapeData> NewEditorShape = Chaos::FShapeInstanceProxy::Make(ShapeArray.Num(), ChaosEditorHeightFieldFromCooked);
471     Объявляет — FCollisionResponseContainer CollisionResponse;
472     Вызывает CollisionResponse.SetAllChannels(ECollisionResponse::ECR_Ignore)
473     Вызывает CollisionResponse.SetResponse(ECollisionChannel::ECC_Visibility, ECR_Block)
475     Объявляет — FPhysicsFilterBuilder EdBuilder;
476     Вызывает EdBuilder.SetCollisionChannelIndex(ECollisionChannel::ECC_Visibility)
477     Вызывает EdBuilder.SetResponses(CollisionResponse)
478     Вызывает EdBuilder.SetFlags(Chaos::EFilterFlags::SimpleCollision | Chaos::EFilterFlags::ComplexCollision, true)
479     Вызывает EdBuilder.SetFlags(Chaos::EFilterFlags::CCD, true)
480     Вызывает EdBuilder.SetFlags(Chaos::EFilterFlags::StaticShape, true)
481     Объявляет — const Chaos::Filter::FShapeFilterData ShapeFilterDataEd = EdBuilder.BuildShapeFilterData();
483     Вызывает NewEditorShape->SetShapeFilterData(ShapeFilterDataEd)
484     Вызывает NewEditorShape->SetFilterInstanceData(FilterInstanceData)
485     Вызывает NewEditorShape->SetMaterials(HeightfieldRef->UsedChaosMaterials)
487     Вызывает Geoms.Emplace(MoveTemp(ChaosEditorHeightFieldFromCooked))
488     Вызывает ShapeArray.Emplace(MoveTemp(NewEditorShape))
492 Если (Geoms.Num() == 1)
494   Вызывает Body_External.SetGeometry(Geoms[0])
496 Иначе
498   Вызывает Body_External.SetGeometry(MakeImplicitObjectPtr<Chaos::FImplicitObjectUnion>(MoveTemp(Geoms)))
502 Перебор — for (auto& Shape : ShapeArray)
504   Объявляет — Chaos::FRigidTransform3 WorldTransform = Chaos::FRigidTransform3(Body_External.X(), Body_External.R());
505   Вызывает Shape->UpdateShapeBounds(WorldTransform)
507 Вызывает Body_External.MergeShapesArray(MoveTemp(ShapeArray))
510 Записывает в BodyInstance.PhysicsUserData значение FPhysicsUserData(&BodyInstance)
511 Записывает в BodyInstance.OwnerComponent значение this
512 Вызывает BodyInstance.SetPhysicsActor(PhysHandle)
514 Вызывает Body_External.SetUserData(&BodyInstance.PhysicsUserData)
516 Возвращает PhysHandle
```

<a id="sym-1451929"></a>

## ULandscapeHeightfieldCollisionComponent::OnCreatePhysicsState::__anon7b8e7d840302

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 526 · function

```
ULandscapeHeightfieldCollisionComponent::OnCreatePhysicsState::__anon7b8e7d840302()
```

Лямбда AST · строки 526–531

```
525 Захват лямбды — [&PhysHandle, &CreateShapesAndActors, PhysScene, bIsInGameThread]
527 Записывает в PhysHandle значение !bIsInGameThread ? CreateShapesAndActors() : PhysHandle
528 Объявляет — TArray<FPhysicsActorHandle> Actors = { PhysHandle };
529 Объявляет — const bool bImmediateAccelStructureInsertion = true;
530 Вызывает PhysScene->AddActorsToScene_AssumesLocked(Actors, bImmediateAccelStructureInsertion)
```

<a id="sym-1451930"></a>

## ULandscapeHeightfieldCollisionComponent::OnDestroyPhysicsState

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 542 · function

```
void ULandscapeHeightfieldCollisionComponent::OnDestroyPhysicsState()
```

AST · строки 542–558

```
544 Вызывает Super::OnDestroyPhysicsState()
546 Если (FPhysScene_Chaos* PhysScene = GetWorld()->GetPhysicsScene())
548   Объявляет — FPhysicsActorHandle ActorHandle = BodyInstance.GetPhysicsActor();
549   Если (FPhysicsInterface::IsValid(ActorHandle))
551     Вызывает PhysScene->RemoveFromComponentMaps(ActorHandle)
553   Если (BodyInstance.bNotifyRigidBodyCollision)
555     Вызывает PhysScene->UnRegisterForCollisionEvents(this)
```

<a id="sym-1451931"></a>

## ULandscapeHeightfieldCollisionComponent::ApplyWorldOffset

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 560 · function

```
void ULandscapeHeightfieldCollisionComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 560–568

```
562 Вызывает Super::ApplyWorldOffset(InOffset, bWorldShift)
564 Если (!bWorldShift || !FPhysScene::SupportsOriginShifting())
566   Вызывает RecreatePhysicsState()
```

<a id="sym-1451932"></a>

## ULandscapeHeightfieldCollisionComponent::CreateSceneProxy

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 571 · function

```
FPrimitiveSceneProxy * ULandscapeHeightfieldCollisionComponent::CreateSceneProxy()
```

AST · строки 571–859

```
573 Операция — class FLandscapeHeightfieldCollisionComponentSceneProxy final : public FPrimitiveSceneProxy { public: SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } // Constructor exists to populate Vertices and Indices arrays which are // used to construct the collision mesh inside GetDynamicMeshElements FLandscapeHeightfieldCollisionComponentSceneProxy(const ULandscapeHeightfieldCollisionComponent* InComponent, const TArray<Chaos::FMaterialHandle>& InUsedChaosMaterials, const Chaos::FHeightField& InHeightfield, const FLinearColor& InWireframeColor) : FPrimitiveSceneProxy(InComponent) , VertexFactory(InComponent->GetWorld()->GetFeatureLevel(), "FLandscapeHeightfieldCollisionComponentSceneProxy") { TArray<FDynamicMeshVertex> Vertices; const Chaos::FHeightField::FData<uint16>& GeomData = InHeightfield.GeomData; const int32 NumRows = InHeightfield.GetNumRows(); const int32 RowBounds = NumRows - 1; const int32 NumCols = InHeightfield.GetNumCols(); const int32 ColBounds = NumCols - 1; const int32 NumVerts = NumRows * NumCols; const int32 NumTris = RowBounds * ColBounds * 2; Vertices.SetNumUninitialized(NumVerts); TArray<FColor, TInlineAllocator<16>> MaterialIndexColors; MaterialIndexColors.Reserve(InUsedChaosMaterials.Num()); for (Chaos::FMaterialHandle MaterialHandle : InUsedChaosMaterials) { Chaos::FChaosPhysicsMaterial* ChaosMaterial = MaterialHandle.Get(); UPhysicalMaterial* PhysicalMaterial = (ChaosMaterial != nullptr) ? FChaosUserData::Get<UPhysicalMaterial>(ChaosMaterial->UserData) : nullptr; MaterialIndexColors.Emplace(PhysicalMaterial ? PhysicalMaterial->DebugColor.ToFColor(/*bSRGB = */false) : FColor::Black); } for (int32 I = 0; I < NumVerts; I++) { const Chaos::FVec3 Point = GeomData.GetPointScaled(I); const int32 CurrentCol = I % NumCols; const int32 CurrentRow = I / NumCols; uint8 MaterialIndex = InHeightfield.GetMaterialIndex(CurrentCol, CurrentRow); Vertices[I].Position = FVector3f(static_cast<float>(Point.X), static_cast<float>(Point.Y), static_cast<float>(Point.Z)); // Material indices are not defined for the last row/column in each component since they are per-triangle and not per-vertex. // To show something intuitive for the user, we simply extend the previous vertices. if (CurrentCol == ColBounds) { Vertices[I].Color = Vertices[I - 1].Color; } else if (CurrentRow == ColBounds) { Vertices[I].Color = Vertices[I - NumRows].Color; } else { Vertices[I].Color = (MaterialIndex == 255) ? FColor::Black : MaterialIndexColors[MaterialIndex]; } } IndexBuffer.Indices.SetNumUninitialized(NumTris * 3); // Editor heightfields don't have material indices (hence, no holes), in which case InHeightfield.GeomData.MaterialIndices.Num() == 1 : 
			const int32 NumMaterialIndices = InHeightfield.GeomData.MaterialIndices.Num();
			const bool bHasMaterialIndices = (NumMaterialIndices > 1);
			check(!bHasMaterialIndices || (NumMaterialIndices == (RowBounds * ColBounds)));

			int32 TriangleIdx = 0;
			for (int32 Y = 0; Y < RowBounds; Y++)
			{
				for (int32 X = 0; X < ColBounds; X++)
				{
					int32 DataIdx = X + Y * NumCols;
					bool bHole = false;

					if (bHasMaterialIndices)
					{
						// Material indices don't have the final row/column : int32 MaterialIndicesDataIdx = X + Y * ColBounds; uint8 LayerIdx = InHeightfield.GeomData.MaterialIndices[MaterialIndicesDataIdx]; bHole = (LayerIdx == TNumericLimits<uint8>::Max()); } if (bHole) { IndexBuffer.Indices[TriangleIdx + 0] = (X + 0) + (Y + 0) * NumCols; IndexBuffer.Indices[TriangleIdx + 1] = IndexBuffer.Indices[TriangleIdx + 0]; IndexBuffer.Indices[TriangleIdx + 2] = IndexBuffer.Indices[TriangleIdx + 0]; } else { IndexBuffer.Indices[TriangleIdx + 0] = (X + 0) + (Y + 0) * NumCols; IndexBuffer.Indices[TriangleIdx + 1] = (X + 1) + (Y + 1) * NumCols; IndexBuffer.Indices[TriangleIdx + 2] = (X + 1) + (Y + 0) * NumCols; } TriangleIdx += 3; if (bHole) { IndexBuffer.Indices[TriangleIdx + 0] = (X + 0) + (Y + 0) * NumCols; IndexBuffer.Indices[TriangleIdx + 1] = IndexBuffer.Indices[TriangleIdx + 0]; IndexBuffer.Indices[TriangleIdx + 2] = IndexBuffer.Indices[TriangleIdx + 0]; } else { IndexBuffer.Indices[TriangleIdx + 0] = (X + 0) + (Y + 0) * NumCols; IndexBuffer.Indices[TriangleIdx + 1] = (X + 0) + (Y + 1) * NumCols; IndexBuffer.Indices[TriangleIdx + 2] = (X + 1) + (Y + 1) * NumCols; } TriangleIdx += 3; } } // Allocate the static vertex resources now if (Vertices.Num() > 0) { #if RHI_ENABLE_RESOURCE_INFO const FName OwnerName(TEXT("FLandscapeHeightfieldCollisionComponentSceneProxy ") + GetOwnerName().ToString()); #else const FName OwnerName = NAME_None; #endif VertexBuffers.InitFromDynamicVertex(&VertexFactory, Vertices); BeginInitResource(OwnerName, &VertexBuffers.PositionVertexBuffer); BeginInitResource(OwnerName, &VertexBuffers.StaticMeshVertexBuffer); BeginInitResource(OwnerName, &VertexBuffers.ColorVertexBuffer); BeginInitResource(OwnerName, &IndexBuffer); BeginInitResource(OwnerName, &VertexFactory); WireframeMaterialInstance.Reset(new FColoredMaterialRenderProxy( GEngine->WireframeMaterial ? GEngine->WireframeMaterial->GetRenderProxy() : nullptr, InWireframeColor)); VertexColorMaterialInstance.Reset(new FColoredMaterialRenderProxy( GEngine->VertexColorViewModeMaterial_ColorOnly ? GEngine->VertexColorViewModeMaterial_ColorOnly->GetRenderProxy() : nullptr, FColor::White)); } } virtual ~FLandscapeHeightfieldCollisionComponentSceneProxy() { VertexBuffers.PositionVertexBuffer.ReleaseResource(); VertexBuffers.StaticMeshVertexBuffer.ReleaseResource(); VertexBuffers.ColorVertexBuffer.ReleaseResource(); IndexBuffer.ReleaseResource(); VertexFactory.ReleaseResource(); IndexBuffer.ReleaseResource(); } virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& ViewFamily, uint32 VisibilityMap, FMeshElementCollector& Collector) const override { FMatrix LocalToWorldNoScale = GetLocalToWorld(); LocalToWorldNoScale.RemoveScaling(); const bool bDrawCollision = ViewFamily.EngineShowFlags.Collision && ViewFamily.EngineShowFlags.Landscape && IsCollisionEnabled(); const bool bShowPhysicalMaterial = CVarLandscapeCollisionMeshShowPhysicalMaterial.GetValueOnRenderThread(); const float HeightOffset = CVarLandscapeCollisionMeshHeightOffset.GetValueOnRenderThread(); FVector ZAxis = LocalToWorldNoScale.GetUnitAxis(EAxis::Z); LocalToWorldNoScale = LocalToWorldNoScale.ConcatTranslation(FVector(0.0, 0.0, HeightOffset)); FBoxSphereBounds Bounds = GetBounds(); Bounds.Origin += ZAxis * HeightOffset; const TUniquePtr<FColoredMaterialRenderProxy>& MaterialToUse = bShowPhysicalMaterial ? VertexColorMaterialInstance : WireframeMaterialInstance; if (bDrawCollision && AllowDebugViewmodes() && MaterialToUse.IsValid()) { for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { const FSceneView* View = Views[ViewIndex]; FMeshBatch& MeshBatch = Collector.AllocateMesh(); MeshBatch.MaterialRenderProxy = MaterialToUse.Get(); MeshBatch.bWireframe = true; MeshBatch.VertexFactory = &VertexFactory; MeshBatch.ReverseCulling = false; MeshBatch.Type = PT_TriangleList; MeshBatch.DepthPriorityGroup = SDPG_World; MeshBatch.bCanApplyViewModeOverrides = true; FMeshBatchElement& BatchElement = MeshBatch.Elements[0]; BatchElement.IndexBuffer = &IndexBuffer; BatchElement.FirstIndex = 0; BatchElement.NumPrimitives = IndexBuffer.Indices.Num() / 3; check(BatchElement.NumPrimitives != 0); BatchElement.MinVertexIndex = 0; BatchElement.MaxVertexIndex = VertexBuffers.PositionVertexBuffer.GetNumVertices() - 1; FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>(); DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), LocalToWorldNoScale, LocalToWorldNoScale, Bounds, GetLocalBounds(), /*bReceivesDecals = */false, /*bHasPrecomputedVolumetricLightmap = */false, AlwaysHasVelocity()); BatchElement.PrimitiveUniformBufferResource = &DynamicPrimitiveUniformBuffer.UniformBuffer; Collector.AddMesh(ViewIndex, MeshBatch); } } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { // Should we draw this because collision drawing is enabled, and we have collision const bool bShowForCollision = View->Family->EngineShowFlags.Collision && IsCollisionEnabled(); FPrimitiveViewRelevance Result; Result.bDrawRelevance = IsShown(View) || bShowForCollision; Result.bDynamicRelevance = true; Result.bStaticRelevance = false; Result.bShadowRelevance = false; Result.bEditorPrimitiveRelevance = UseEditorCompositing(View); return Result; } virtual uint32 GetMemoryFootprint(void) const override { return(sizeof(*this) + GetAllocatedSize()); } uint32 GetAllocatedSize(void) const { return static_cast<uint32>(FPrimitiveSceneProxy::GetAllocatedSize()); } private: TUniquePtr<FColoredMaterialRenderProxy> WireframeMaterialInstance = nullptr; TUniquePtr<FColoredMaterialRenderProxy> VertexColorMaterialInstance = nullptr; FStaticMeshVertexBuffers VertexBuffers; FDynamicMeshIndexBuffer32 IndexBuffer; FLocalVertexFactory VertexFactory; }
799 Объявляет — FLandscapeHeightfieldCollisionComponentSceneProxy* Proxy = nullptr;
800 Если (ULandscapeSubsystem* LandscapeSubsystem = this->GetWorld()->GetSubsystem<ULandscapeSubsystem>(); LandscapeSubsystem && !LandscapeSubsystem->AnyViewShowCollisions())
803   Возвращает Proxy
806 Если (HeightfieldRef.IsValid() && IsValidRef(HeightfieldRef))
808   Объявляет — const Chaos::FHeightField* LocalHeightfield = nullptr;
809   Объявляет — FLinearColor WireframeColor;
811   Выбор ветви — switch (static_cast<EHeightfieldSource>(CVarLandscapeCollisionMeshShow.GetValueOnGameThread()))
813     Ветка EHeightfieldSource::None
814       Записывает в WireframeColor значение FColor(0, 0, 0, 0)
815       Выходит из ближайшего цикла или switch — break;
816     Ветка EHeightfieldSource::Simple
817       Если (HeightfieldRef->HeightfieldSimpleGeometry.IsValid())
819         Записывает в LocalHeightfield значение HeightfieldRef->HeightfieldSimpleGeometry.GetReference()
821       Иначе
821         Если (HeightfieldRef->HeightfieldGeometry.IsValid())
823           Записывает в LocalHeightfield значение HeightfieldRef->HeightfieldGeometry.GetReference()
826       Записывает в WireframeColor значение FColor(157, 149, 223, 255)
827       Выходит из ближайшего цикла или switch — break;
829     Ветка EHeightfieldSource::Complex
830       Если (HeightfieldRef->HeightfieldGeometry.IsValid())
832         Записывает в LocalHeightfield значение HeightfieldRef->HeightfieldGeometry.GetReference()
835       Записывает в WireframeColor значение FColor(0, 255, 255, 255)
836       Выходит из ближайшего цикла или switch — break;
838     Ветка EHeightfieldSource::Editor
839     Ветка препроцессора — #if WITH_EDITOR
840       Если (HeightfieldRef->EditorHeightfieldGeometry.IsValid())
842         Записывает в LocalHeightfield значение HeightfieldRef->EditorHeightfieldGeometry.GetReference()
845     Записывает в WireframeColor значение FColor(157, 223, 149, 255)
846     Выходит из ближайшего цикла или switch — break;
848     Ветка default
849       Вызывает UE_LOGF(LogLandscape, Warning, "Invalid Value for CVar landscape.CollisionMesh.Show")
852   Если (LocalHeightfield != nullptr)
854     Записывает в Proxy значение new FLandscapeHeightfieldCollisionComponentSceneProxy(this, HeightfieldRef->UsedChaosMaterials, *LocalHeightfield, WireframeColor)
858 Возвращает Proxy
```

<a id="sym-1451933"></a>

## ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::GetTypeHash

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 576 · function

```
SIZE_T ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::GetTypeHash() const
```

AST · строки 576–580

```
578 Объявляет — static size_t UniquePointer;
579 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1451934"></a>

## ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 584 · function

```
ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy(const ULandscapeHeightfieldCollisionComponent * InComponent,const TArray<Chaos::FMaterialHandle> & InUsedChaosMaterials,const Chaos::FHeightField & InHeightfield,const FLinearColor & InWireframeColor)
```

AST · строки 584–710

```
585 Инициализирует — : FPrimitiveSceneProxy(InComponent) , VertexFactory(InComponent->GetWorld()->GetFeatureLevel(), "FLandscapeHeightfieldCollisionComponentSceneProxy")
588 Объявляет — TArray<FDynamicMeshVertex> Vertices;
590 Объявляет — const Chaos::FHeightField::FData<uint16>& GeomData = InHeightfield.GeomData;
591 Объявляет — const int32 NumRows = InHeightfield.GetNumRows();
592 Объявляет — const int32 RowBounds = NumRows - 1;
593 Объявляет — const int32 NumCols = InHeightfield.GetNumCols();
594 Объявляет — const int32 ColBounds = NumCols - 1;
595 Объявляет — const int32 NumVerts = NumRows * NumCols;
596 Объявляет — const int32 NumTris = RowBounds * ColBounds * 2;
597 Вызывает Vertices.SetNumUninitialized(NumVerts)
599 Объявляет — TArray<FColor, TInlineAllocator<16>> MaterialIndexColors;
600 Вызывает MaterialIndexColors.Reserve(InUsedChaosMaterials.Num())
601 Перебор — for (Chaos::FMaterialHandle MaterialHandle : InUsedChaosMaterials)
603   Объявляет — Chaos::FChaosPhysicsMaterial* ChaosMaterial = MaterialHandle.Get();
604   Объявляет — UPhysicalMaterial* PhysicalMaterial = (ChaosMaterial != nullptr) ? FChaosUserData::Get<UPhysicalMaterial>(ChaosMaterial->UserData) : nullptr;
605   Вызывает MaterialIndexColors.Emplace(PhysicalMaterial ? PhysicalMaterial->DebugColor.ToFColor(/*bSRGB = */false) : FColor::Black)
608 Цикл — for (int32 I = 0; I < NumVerts; I++)
610   Объявляет — const Chaos::FVec3 Point = GeomData.GetPointScaled(I);
611   Объявляет — const int32 CurrentCol = I % NumCols;
612   Объявляет — const int32 CurrentRow = I / NumCols;
613   Объявляет — uint8 MaterialIndex = InHeightfield.GetMaterialIndex(CurrentCol, CurrentRow);
614   Записывает в Vertices[I].Position значение FVector3f(static_cast<float>(Point.X), static_cast<float>(Point.Y), static_cast<float>(Point.Z))
618   Если (CurrentCol == ColBounds)
620     Записывает в Vertices[I].Color значение Vertices[I - 1].Color
622   Иначе
622     Если (CurrentRow == ColBounds)
624       Записывает в Vertices[I].Color значение Vertices[I - NumRows].Color
626     Иначе
628       Записывает в Vertices[I].Color значение (MaterialIndex == 255) ? FColor::Black : MaterialIndexColors[MaterialIndex]
631 Вызывает IndexBuffer.Indices.SetNumUninitialized(NumTris * 3)
634 Объявляет — const int32 NumMaterialIndices = InHeightfield.GeomData.MaterialIndices.Num();
635 Объявляет — const bool bHasMaterialIndices = (NumMaterialIndices > 1);
636 Вызывает check(!bHasMaterialIndices || (NumMaterialIndices == (RowBounds * ColBounds)))
638 Объявляет — int32 TriangleIdx = 0;
639 Цикл — for (int32 Y = 0; Y < RowBounds; Y++)
641   Цикл — for (int32 X = 0; X < ColBounds; X++)
643     Объявляет — int32 DataIdx = X + Y * NumCols;
644     Объявляет — bool bHole = false;
646     Если (bHasMaterialIndices)
649       Объявляет — int32 MaterialIndicesDataIdx = X + Y * ColBounds;
650       Объявляет — uint8 LayerIdx = InHeightfield.GeomData.MaterialIndices[MaterialIndicesDataIdx];
651       Записывает в bHole значение (LayerIdx == TNumericLimits<uint8>::Max())
654     Если (bHole)
656       Записывает в IndexBuffer.Indices[TriangleIdx + 0] значение (X + 0) + (Y + 0) * NumCols
657       Записывает в IndexBuffer.Indices[TriangleIdx + 1] значение IndexBuffer.Indices[TriangleIdx + 0]
658       Записывает в IndexBuffer.Indices[TriangleIdx + 2] значение IndexBuffer.Indices[TriangleIdx + 0]
660     Иначе
662       Записывает в IndexBuffer.Indices[TriangleIdx + 0] значение (X + 0) + (Y + 0) * NumCols
663       Записывает в IndexBuffer.Indices[TriangleIdx + 1] значение (X + 1) + (Y + 1) * NumCols
664       Записывает в IndexBuffer.Indices[TriangleIdx + 2] значение (X + 1) + (Y + 0) * NumCols
667     Обновляет TriangleIdx операцией += с 3
669     Если (bHole)
671       Записывает в IndexBuffer.Indices[TriangleIdx + 0] значение (X + 0) + (Y + 0) * NumCols
672       Записывает в IndexBuffer.Indices[TriangleIdx + 1] значение IndexBuffer.Indices[TriangleIdx + 0]
673       Записывает в IndexBuffer.Indices[TriangleIdx + 2] значение IndexBuffer.Indices[TriangleIdx + 0]
675     Иначе
677       Записывает в IndexBuffer.Indices[TriangleIdx + 0] значение (X + 0) + (Y + 0) * NumCols
678       Записывает в IndexBuffer.Indices[TriangleIdx + 1] значение (X + 0) + (Y + 1) * NumCols
679       Записывает в IndexBuffer.Indices[TriangleIdx + 2] значение (X + 1) + (Y + 1) * NumCols
682     Обновляет TriangleIdx операцией += с 3
687 Если (Vertices.Num() > 0)
689   Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
690     Объявляет — const FName OwnerName(TEXT("FLandscapeHeightfieldCollisionComponentSceneProxy ") + GetOwnerName().ToString());
691     Ветка препроцессора — #else
692       Объявляет — const FName OwnerName = NAME_None;
695   Вызывает VertexBuffers.InitFromDynamicVertex(&VertexFactory, Vertices)
696   Вызывает BeginInitResource(OwnerName, &VertexBuffers.PositionVertexBuffer)
697   Вызывает BeginInitResource(OwnerName, &VertexBuffers.StaticMeshVertexBuffer)
698   Вызывает BeginInitResource(OwnerName, &VertexBuffers.ColorVertexBuffer)
699   Вызывает BeginInitResource(OwnerName, &IndexBuffer)
700   Вызывает BeginInitResource(OwnerName, &VertexFactory)
702   Вызывает WireframeMaterialInstance.Reset(new FColoredMaterialRenderProxy( GEngine->WireframeMaterial ? GEngine->WireframeMaterial->GetRenderProxy() : nullptr, InWireframeColor))
706   Вызывает VertexColorMaterialInstance.Reset(new FColoredMaterialRenderProxy( GEngine->VertexColorViewModeMaterial_ColorOnly ? GEngine->VertexColorViewModeMaterial_ColorOnly->GetRenderProxy() : nullptr, FColor::White))
```

<a id="sym-1451935"></a>

## ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::~FLandscapeHeightfieldCollisionComponentSceneProxy

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 712 · function

```
ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::~FLandscapeHeightfieldCollisionComponentSceneProxy()
```

AST · строки 712–720

```
714 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
715 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
716 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
717 Вызывает IndexBuffer.ReleaseResource()
718 Вызывает VertexFactory.ReleaseResource()
719 Вызывает IndexBuffer.ReleaseResource()
```

<a id="sym-1451936"></a>

## ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::GetDynamicMeshElements

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 722 · function

```
void ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 722–771

```
724 Объявляет — FMatrix LocalToWorldNoScale = GetLocalToWorld();
725 Вызывает LocalToWorldNoScale.RemoveScaling()
727 Объявляет — const bool bDrawCollision = ViewFamily.EngineShowFlags.Collision && ViewFamily.EngineShowFlags.Landscape && IsCollisionEnabled();
729 Объявляет — const bool bShowPhysicalMaterial = CVarLandscapeCollisionMeshShowPhysicalMaterial.GetValueOnRenderThread();
730 Объявляет — const float HeightOffset = CVarLandscapeCollisionMeshHeightOffset.GetValueOnRenderThread();
731 Объявляет — FVector ZAxis = LocalToWorldNoScale.GetUnitAxis(EAxis::Z);
732 Записывает в LocalToWorldNoScale значение LocalToWorldNoScale.ConcatTranslation(FVector(0.0, 0.0, HeightOffset))
733 Объявляет — FBoxSphereBounds Bounds = GetBounds();
734 Обновляет Bounds.Origin операцией += с ZAxis * HeightOffset
736 Объявляет — const TUniquePtr<FColoredMaterialRenderProxy>& MaterialToUse = bShowPhysicalMaterial ? VertexColorMaterialInstance : WireframeMaterialInstance;
738 Если (bDrawCollision && AllowDebugViewmodes() && MaterialToUse.IsValid())
740   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
742     Если (VisibilityMap & (1 << ViewIndex))
744       Объявляет — const FSceneView* View = Views[ViewIndex];
746       Объявляет — FMeshBatch& MeshBatch = Collector.AllocateMesh();
747       Записывает в MeshBatch.MaterialRenderProxy значение MaterialToUse.Get()
748       Записывает в MeshBatch.bWireframe значение true
749       Записывает в MeshBatch.VertexFactory значение &VertexFactory
750       Записывает в MeshBatch.ReverseCulling значение false
751       Записывает в MeshBatch.Type значение PT_TriangleList
752       Записывает в MeshBatch.DepthPriorityGroup значение SDPG_World
753       Записывает в MeshBatch.bCanApplyViewModeOverrides значение true
755       Объявляет — FMeshBatchElement& BatchElement = MeshBatch.Elements[0];
756       Записывает в BatchElement.IndexBuffer значение &IndexBuffer
757       Записывает в BatchElement.FirstIndex значение 0
758       Записывает в BatchElement.NumPrimitives значение IndexBuffer.Indices.Num() / 3
759       Вызывает check(BatchElement.NumPrimitives != 0)
760       Записывает в BatchElement.MinVertexIndex значение 0
761       Записывает в BatchElement.MaxVertexIndex значение VertexBuffers.PositionVertexBuffer.GetNumVertices() - 1
763       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
764       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), LocalToWorldNoScale, LocalToWorldNoScale, Bounds, GetLocalBounds(), /*bReceivesDecals = */false, /*bHasPrecomputedVolumetricLightmap = */false, AlwaysHasVelocity())
765       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
767       Вызывает Collector.AddMesh(ViewIndex, MeshBatch)
```

<a id="sym-1451937"></a>

## ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::GetViewRelevance

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 773 · function

```
FPrimitiveViewRelevance ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 773–785

```
776 Объявляет — const bool bShowForCollision = View->Family->EngineShowFlags.Collision && IsCollisionEnabled();
778 Объявляет — FPrimitiveViewRelevance Result;
779 Записывает в Result.bDrawRelevance значение IsShown(View) || bShowForCollision
780 Записывает в Result.bDynamicRelevance значение true
781 Записывает в Result.bStaticRelevance значение false
782 Записывает в Result.bShadowRelevance значение false
783 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
784 Возвращает Result
```

<a id="sym-1451938"></a>

## ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::GetMemoryFootprint

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 787 · function

```
uint32 ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 787–787

```
787 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-1451939"></a>

## ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::GetAllocatedSize

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 788 · function

```
uint32 ULandscapeHeightfieldCollisionComponent::CreateSceneProxy::FLandscapeHeightfieldCollisionComponentSceneProxy::GetAllocatedSize(void) const
```

AST · строки 788–788

```
788 Возвращает static_cast<uint32>(FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-1451940"></a>

## ULandscapeHeightfieldCollisionComponent::CreateCollisionObject

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 862 · function

```
void ULandscapeHeightfieldCollisionComponent::CreateCollisionObject()
```

AST с фрагментами · строки 862–1047

```
864 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeHeightfieldCollisionComponent::CreateCollisionObject)
865 Вызывает LLM_SCOPE(ELLMTag::ChaosLandscape)
867 Объявляет — auto RegisterMaterials = [this](TArray<Chaos::FMaterialHandle>& DestMaterialHandles, const TArray<TObjectPtr<UPhysicalMaterial>>& SrcMaterials) { for (UPhysicalMaterial* PhysicalMaterial : SrcMaterials) { if (PhysicalMaterial) { //todo: total hack until we get landscape fully converted to chaos DestMaterialHandles.Add(PhysicalMaterial->GetPhysicsMaterial()); } else { // If a material fails to load, we have a null value in PhysicalMaterialRenderObjects and end up here. Substitute the default material. ALandscapeProxy* Proxy = GetLandscapeProxy(); UPhysicalMaterial* DefMaterial = (Proxy && Proxy->DefaultPhysMaterial) ? Proxy->DefaultPhysMaterial : GEngine->DefaultPhysMaterial; DestMaterialHandles.Add(DefMaterial->GetPhysicsMaterial()); } } };
887 Если (!IsValidRef(HeightfieldRef))
889   Вызывает UE_SCOPELOCK_SHARED_HEIGHTFIELD_REFS()
890   Объявляет — UWorld* World = GetWorld();
892   Ветка препроцессора — #if WITH_EDITOR
893     Объявляет — const bool bNeedsEditorHeightField = World && !World->IsGameWorld() && !GetOutermost()->bIsCookedForEditor;
895   Объявляет — FHeightfieldGeometryRef* ExistingHeightfieldRef = nullptr;
896   Объявляет — bool bReuseIsValid = true;
898   Если (!HeightfieldGuid.IsValid())
900     Ветка препроцессора — #if !WITH_EDITORONLY_DATA
901       Объявляет — uint32 CollisionHash = 0;
903     Записывает в HeightfieldGuid значение FGuid::NewDeterministicGuid(GetPathName(), CollisionHash)
904     Записывает в bReuseIsValid значение false
906   Иначе
909     Записывает в ExistingHeightfieldRef значение GSharedHeightfieldRefs.FindRef(HeightfieldGuid)
912   Ветка препроцессора — #if WITH_EDITOR
914     Если (ExistingHeightfieldRef && (!bNeedsEditorHeightField || ExistingHeightfieldRef->EditorHeightfieldGeometry != nullptr))
916       Если (ExistingHeightfieldRef)
919         Записывает в HeightfieldRef значение ExistingHeightfieldRef
921       Иначе
923         Ветка препроцессора — #if WITH_EDITOR
926           Если (CookedPhysicalMaterials.Num() == 0 || CookedPhysicalMaterials.Contains(nullptr))
928             Записывает в bReuseIsValid значение false
931           Объявляет — static FName PhysicsFormatName(FPlatformProperties::GetPhysicsFormat());
934           Объявляет — bool bBypassCookingStep = GLandscapeCollisionSkipDDC && !GetOutermost()->bIsCookedForEditor && !(bReuseIsValid && CookedCollisionData.Num() > 0);
936           Если (bBypassCookingStep)
938             Записывает в HeightfieldRef значение GSharedHeightfieldRefs.Add(HeightfieldGuid, new FHeightfieldGeometryRef(HeightfieldGuid))
940             Объявляет — const bool bGenerateSimpleCollision = SimpleCollisionSizeQuads > 0;
941             Объявляет — bool bSuccess = GenerateCollisionObjects(PhysicsFormatName, false, HeightfieldRef->HeightfieldGeometry, bGenerateSimpleCollision, HeightfieldRef->HeightfieldSimpleGeometry, MutableView(CookedPhysicalMaterials));
943             Если (bNeedsEditorHeightField)
945               Объявляет — Chaos::FHeightFieldPtr DummySimpleRef;
946               Объявляет — TArray<UPhysicalMaterial*> CookedMaterialsEd;
947               Обновляет bSuccess операцией &= с GenerateCollisionObjects(PhysicsFormatName, true, HeightfieldRef->EditorHeightfieldGeometry, false, DummySimpleRef, CookedMaterialsEd)
950             Если (bSuccess)
952               Вызывает RegisterMaterials(HeightfieldRef->UsedChaosMaterials, CookedPhysicalMaterials)
954             Иначе
958               Записывает в HeightfieldRef значение nullptr
963             Завершает вызов без значения
966           Вызывает CookCollisionData(PhysicsFormatName, false, bReuseIsValid, CookedCollisionData, MutableView(CookedPhysicalMaterials))
970         Если (CookedCollisionData.IsEmpty())
972           Если (LocalHeightfieldGeometryRef.IsValid())
975             Записывает в HeightfieldRef значение GSharedHeightfieldRefs.Add(HeightfieldGuid, new FHeightfieldGeometryRef(HeightfieldGuid))
977             Записывает в HeightfieldRef->HeightfieldGeometry значение MoveTemp(LocalHeightfieldGeometryRef)
978             Если (LocalHeightfieldSimpleGeometryRef.IsValid())
980               Записывает в HeightfieldRef->HeightfieldSimpleGeometry значение MoveTemp(LocalHeightfieldSimpleGeometryRef)
983           Иначе
985             Если (bCookedCollisionDataWasDeleted)
988               Вызывает UE_LOGF(LogLandscape, Warning, "Tried to create heightfield collision for component '%ls', but the collision data was deleted!", *GetName())
990             Завершает вызов без значения
995         Иначе
997           Записывает в HeightfieldRef значение GSharedHeightfieldRefs.Add(HeightfieldGuid, new FHeightfieldGeometryRef(HeightfieldGuid))
1001           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateCollisionObject_ChaosStream)
1002           Объявляет — FMemoryReader Reader(CookedCollisionData);
1003           Объявляет — Chaos::FChaosArchive Ar(Reader);
1004           Объявляет — bool bContainsSimple = false;
1005           Операция — Ar << bContainsSimple
1006           Операция — Ar << HeightfieldRef->HeightfieldGeometry
1008           Если (bContainsSimple)
1010             Операция — Ar << HeightfieldRef->HeightfieldSimpleGeometry
1015         Вызывает RegisterMaterials(HeightfieldRef->UsedChaosMaterials, CookedPhysicalMaterials)
1019         Если (FPlatformProperties::RequiresCookedData() || (World && World->IsGameWorld()))
1021           Вызывает CookedCollisionData.Empty()
1022           Записывает в bCookedCollisionDataWasDeleted значение true
1025         Ветка препроцессора — #if WITH_EDITOR
1027           Если (bNeedsEditorHeightField)
1029             Объявляет — TArray<UPhysicalMaterial*> CookedMaterialsEd;
1030             Если (CookCollisionData(PhysicsFormatName, true, bReuseIsValid, CookedCollisionDataEd, CookedMaterialsEd))
1032               Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateCollisionObject_ChaosStream)
1033               Объявляет — FMemoryReader Reader(CookedCollisionDataEd);
1034               Объявляет — Chaos::FChaosArchive Ar(Reader);
1037               Объявляет — bool bContainsSimple = false;
1038               Операция — Ar << bContainsSimple
1039               Операция — Ar << HeightfieldRef->EditorHeightfieldGeometry
1041               Вызывает CookedCollisionDataEd.Empty()
```

<a id="sym-1451941"></a>

## ULandscapeHeightfieldCollisionComponent::CreateCollisionObject::__anon7b8e7d840402

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 868 · function

```
ULandscapeHeightfieldCollisionComponent::CreateCollisionObject::__anon7b8e7d840402(TArray<Chaos::FMaterialHandle>& DestMaterialHandles, const TArray<TObjectPtr<UPhysicalMaterial>>& SrcMaterials)
```

Лямбда AST · строки 868–884

```
867 Захват лямбды — [this]
869 Перебор — for (UPhysicalMaterial* PhysicalMaterial : SrcMaterials)
871   Если (PhysicalMaterial)
874     Вызывает DestMaterialHandles.Add(PhysicalMaterial->GetPhysicsMaterial())
876   Иначе
879     Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
880     Объявляет — UPhysicalMaterial* DefMaterial = (Proxy && Proxy->DefaultPhysMaterial) ? Proxy->DefaultPhysMaterial : GEngine->DefaultPhysMaterial;
881     Вызывает DestMaterialHandles.Add(DefMaterial->GetPhysicsMaterial())
```

<a id="sym-1451942"></a>

## ULandscapeHeightfieldCollisionComponent::CreateCollisionObject

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1049 · function

```
void ULandscapeHeightfieldCollisionComponent::CreateCollisionObject(bool bUseDefaultMaterialOnly,TArrayView<const uint16> Heights,TArrayView<const uint16> SimpleHeights,TArrayView<const uint8> PhysicalMaterialIds,TArrayView<const uint8> SimplePhysicalMaterialIds,TArrayView<const TObjectPtr<UPhysicalMaterial>> PhysicalMaterialObjects)
```

AST · строки 1049–1141

```
1055 Объявляет — TArrayView<const uint8> ComplexMaterialIndicesView;
1056 Объявляет — TArrayView<const uint8> SimpleMaterialIndicesView;
1058 Объявляет — bool bGenerateSimpleCollision = SimpleCollisionSizeQuads > 0 && !bUseDefaultMaterialOnly;
1060 Если (!ensureMsgf(!HeightfieldGuid.IsValid(), TEXT("Attempting to create a runtime collision object, but one already exists")))
1062   Завершает вызов без значения
1065 Объявляет — const FCollisionSampleInfo Info = GetCollisionSampleInfo();
1067 Если (!ensure(Heights.Num() == Info.NumSamples))
1069   Завершает вызов без значения
1072 Объявляет — int32 NumQuads = (Info.CollisionSizeVerts - 1) * (Info.CollisionSizeVerts - 1);
1073 Если (!ensure(PhysicalMaterialIds.Num() == NumQuads))
1075   Завершает вызов без значения
1078 Если (bGenerateSimpleCollision)
1080   Если (!ensure(SimpleHeights.Num() == Info.NumSimpleSamples))
1082     Завершает вызов без значения
1085   Объявляет — int32 NumSimpleQuads = (Info.SimpleCollisionSizeVerts - 1) * (Info.SimpleCollisionSizeVerts - 1);
1086   Если (!ensure(SimplePhysicalMaterialIds.Num() == NumSimpleQuads))
1088     Завершает вызов без значения
1093 Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
1094   Перебор — for (uint8 Sample : PhysicalMaterialIds)
1096     Если (!ensure(Sample == 0xFF || PhysicalMaterialObjects.IsValidIndex(Sample)))
1098       Завершает вызов без значения
1102   Если (bGenerateSimpleCollision)
1104     Перебор — for (uint8 Sample : SimplePhysicalMaterialIds)
1106       Если (!ensure(Sample == 0xFF || PhysicalMaterialObjects.IsValidIndex(Sample)))
1108         Завершает вызов без значения
1114 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
1115   Объявляет — uint32 CollisionHash = 0;
1117 Записывает в HeightfieldGuid значение FGuid::NewDeterministicGuid(GetPathName(), CollisionHash)
1119 Вызывает UE_SCOPELOCK_SHARED_HEIGHTFIELD_REFS()
1120 Записывает в HeightfieldRef значение GSharedHeightfieldRefs.Add(HeightfieldGuid, new FHeightfieldGeometryRef(HeightfieldGuid))
1121 Записывает в HeightfieldRef->HeightfieldGeometry значение Chaos::FHeightFieldPtr(new Chaos::FHeightField(Heights, PhysicalMaterialIds, Info.CollisionSizeVerts, Info.CollisionSizeVerts, Chaos::FVec3(1)))
1123 Ветка препроцессора — #if WITH_EDITOR
1124   Объявляет — UWorld* World = GetWorld();
1125   Объявляет — const bool bNeedsEditorHeightField = World && !World->IsGameWorld() && !GetOutermost()->bIsCookedForEditor;
1126   Если (bNeedsEditorHeightField)
1128     Записывает в HeightfieldRef->EditorHeightfieldGeometry значение Chaos::FHeightFieldPtr(new Chaos::FHeightField(Heights, PhysicalMaterialIds, Info.CollisionSizeVerts, Info.CollisionSizeVerts, Chaos::FVec3(1)))
1132 Если (bGenerateSimpleCollision)
1134   Записывает в HeightfieldRef->HeightfieldSimpleGeometry значение Chaos::FHeightFieldPtr(new Chaos::FHeightField(SimpleHeights, SimplePhysicalMaterialIds, Info.SimpleCollisionSizeVerts, Info.SimpleCollisionSizeVerts, Chaos::FVec3(1)))
1137 Перебор — for (UPhysicalMaterial* PhysicalMaterial : PhysicalMaterialObjects)
1139   Вызывает HeightfieldRef->UsedChaosMaterials.Add(PhysicalMaterial->GetPhysicsMaterial())
```

<a id="sym-1451943"></a>

## ULandscapeHeightfieldCollisionComponent::SpeculativelyLoadAsyncDDCCollsionData

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1144 · function

```
void ULandscapeHeightfieldCollisionComponent::SpeculativelyLoadAsyncDDCCollsionData()
```

AST · строки 1144–1160

```
1146 Если (GetLinkerUEVersion() >= VER_UE4_LANDSCAPE_SERIALIZE_PHYSICS_MATERIALS && !GLandscapeCollisionSkipDDC)
1148   Объявляет — UWorld* World = GetWorld();
1149   Если (World && HeightfieldGuid.IsValid() && CookedPhysicalMaterials.Num() > 0 && GSharedHeightfieldRefs.FindRef(HeightfieldGuid) == nullptr)
1151     Объявляет — static FName PhysicsFormatName(FPlatformProperties::GetPhysicsFormat());
1153     Объявляет — FString Key = GetHFDDCKeyString(PhysicsFormatName, false, HeightfieldGuid, CookedPhysicalMaterials);
1154     Объявляет — uint32 Handle = GetDerivedDataCacheRef().GetAsynchronous(*Key, GetPathName());
1155     Вызывает check(!SpeculativeDDCRequest.IsValid())
1156     Записывает в SpeculativeDDCRequest значение MakeShareable(new FAsyncPreRegisterDDCRequest(Key, Handle))
1157     Вызывает World->AsyncPreRegisterDDCRequests.Add(SpeculativeDDCRequest)
```

<a id="sym-1451944"></a>

## ULandscapeHeightfieldCollisionComponent::MakeWriteRuntimeDataParams

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1162 · function

```
ULandscapeHeightfieldCollisionComponent::FWriteRuntimeDataParams ULandscapeHeightfieldCollisionComponent::MakeWriteRuntimeDataParams(bool bUseDefaultMaterialOnly) const
```

AST · строки 1162–1214

```
1164 Объявляет — const FCollisionSampleInfo Info = GetCollisionSampleInfo();
1166 Объявляет — const uint16* Heights = (const uint16*)CollisionHeightData.LockReadOnly();
1167 Вызывает checkf(CollisionHeightData.GetElementCount() == Info.NumSamples + Info.NumSimpleSamples, TEXT("Invalid collision height data element count : %lld found while there should be (%d samples + %d simple samples)"), CollisionHeightData.GetElementCount(), Info.NumSamples, Info.NumSimpleSamples)
1169 Объявляет — const uint16* SimpleHeights = Heights + Info.NumSamples;
1172 Объявляет — const uint8* DominantLayers = nullptr;
1173 Объявляет — const uint8* SimpleDominantLayers = nullptr;
1174 Если (DominantLayerData.GetElementCount())
1176   Записывает в DominantLayers значение (const uint8*)DominantLayerData.LockReadOnly()
1177   Вызывает checkf(DominantLayerData.GetElementCount() == Info.NumSamples + Info.NumSimpleSamples, TEXT("Invalid dominant layer data element count : %lld found while there should be (%d samples + %d simple samples)"), DominantLayerData.GetElementCount(), Info.NumSamples, Info.NumSimpleSamples)
1179   Записывает в SimpleDominantLayers значение DominantLayers + Info.NumSamples
1183 Объявляет — const uint8* RenderPhysicalMaterialIds = nullptr;
1184 Объявляет — const uint8* SimpleRenderPhysicalMaterialIds = nullptr;
1185 Если (PhysicalMaterialRenderData.GetElementCount())
1187   Записывает в RenderPhysicalMaterialIds значение (const uint8*)PhysicalMaterialRenderData.LockReadOnly()
1188   Вызывает checkf(PhysicalMaterialRenderData.GetElementCount() == Info.NumSamples + Info.NumSimpleSamples, TEXT("Invalid physical material render data element count : %lld found while there should be (%d samples + %d simple samples)"), PhysicalMaterialRenderData.GetElementCount(), Info.NumSamples, Info.NumSimpleSamples)
1190   Записывает в SimpleRenderPhysicalMaterialIds значение RenderPhysicalMaterialIds + Info.NumSamples
1193 Объявляет — auto MakeSafeArrayView = [](auto* Data, int32 DataSamples) { return Data ? MakeArrayView(Data, DataSamples) : MakeArrayView(Data, 0); };
1199 Объявляет — FWriteRuntimeDataParams WriteParams;
1200 Записывает в WriteParams.bUseDefaultMaterialOnly значение bUseDefaultMaterialOnly
1201 Записывает в WriteParams.bProcessRenderIndices значение true
1202 Записывает в WriteParams.bProcessVisibilityLayer значение true
1203 Записывает в WriteParams.Heights значение MakeSafeArrayView(Heights, Info.NumSamples)
1204 Записывает в WriteParams.SimpleHeights значение MakeSafeArrayView(SimpleHeights, Info.NumSimpleSamples)
1205 Записывает в WriteParams.DominantLayers значение MakeSafeArrayView(DominantLayers, Info.NumSamples)
1206 Записывает в WriteParams.SimpleDominantLayers значение MakeSafeArrayView(SimpleDominantLayers, Info.NumSimpleSamples)
1207 Записывает в WriteParams.RenderPhysicalMaterialIds значение MakeSafeArrayView(RenderPhysicalMaterialIds, Info.NumSamples)
1208 Записывает в WriteParams.SimpleRenderPhysicalMaterialIds значение MakeSafeArrayView(SimpleRenderPhysicalMaterialIds, Info.NumSimpleSamples)
1209 Записывает в WriteParams.PhysicalMaterialRenderObjects значение MakeSafeArrayView(PhysicalMaterialRenderObjects.GetData(), PhysicalMaterialRenderObjects.Num())
1210 Записывает в WriteParams.ComponentLayerInfos значение MakeSafeArrayView(ComponentLayerInfos.GetData(), ComponentLayerInfos.Num())
1211 Записывает в WriteParams.VisibilityLayerIndex значение ComponentLayerInfos.IndexOfByKey(ALandscapeProxy::VisibilityLayer)
1213 Возвращает WriteParams
```

<a id="sym-1451945"></a>

## ULandscapeHeightfieldCollisionComponent::MakeWriteRuntimeDataParams::__anon7b8e7d840502

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1195 · function

```
ULandscapeHeightfieldCollisionComponent::MakeWriteRuntimeDataParams::__anon7b8e7d840502(auto* Data, int32 DataSamples)
```

Лямбда AST · строки 1195–1197

```
1194 Захват лямбды — []
1196 Возвращает Data ? MakeArrayView(Data, DataSamples) : MakeArrayView(Data, 0)
```

<a id="sym-1451946"></a>

## ULandscapeHeightfieldCollisionComponent::GetCollisionSampleInfo

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1218 · function

```
ULandscapeHeightfieldCollisionComponent::FCollisionSampleInfo ULandscapeHeightfieldCollisionComponent::GetCollisionSampleInfo() const
```

AST · строки 1218–1226

```
1220 Объявляет — FCollisionSampleInfo Result;
1221 Записывает в Result.CollisionSizeVerts значение CollisionSizeQuads + 1
1222 Записывает в Result.SimpleCollisionSizeVerts значение SimpleCollisionSizeQuads > 0 ? SimpleCollisionSizeQuads + 1 : 0
1223 Записывает в Result.NumSamples значение FMath::Square(Result.CollisionSizeVerts)
1224 Записывает в Result.NumSimpleSamples значение FMath::Square(Result.SimpleCollisionSizeVerts)
1225 Возвращает Result
```

<a id="sym-1451947"></a>

## ULandscapeHeightfieldCollisionComponent::GenerateCollisionData

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1231 · function

```
bool ULandscapeHeightfieldCollisionComponent::GenerateCollisionData(const FWriteRuntimeDataParams & Params,Chaos::FHeightFieldPtr & OutHeightField,bool bGenerateSimpleCollision,Chaos::FHeightFieldPtr & OutSimpleHeightField,TArray<UPhysicalMaterial * > & InOutMaterials) const
```

AST · строки 1231–1330

```
1233 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeHeightfieldCollisionComponent::GenerateCollisionData)
1235 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
1236 Если (!Proxy || !Proxy->GetRootComponent())
1238   Возвращает false
1241 Объявляет — UPhysicalMaterial* DefMaterial = Proxy->DefaultPhysMaterial ? Proxy->DefaultPhysMaterial : GEngine->DefaultPhysMaterial;
1244 Объявляет — const FVector LandscapeScale = Proxy->GetRootComponent()->GetRelativeScale3D();
1245 Объявляет — const bool bIsMirrored = (LandscapeScale.X * LandscapeScale.Y * LandscapeScale.Z) < 0.f;
1247 Объявляет — const FCollisionSampleInfo Info = GetCollisionSampleInfo();
1250 Объявляет — TArray<uint8> MaterialIndices;
1252 Если (!Params.bUseDefaultMaterialOnly)
1255   Вызывает InOutMaterials.Empty()
1257   Вызывает MaterialIndices.Reserve(Info.NumSamples + Info.NumSimpleSamples)
1259   Объявляет — auto ResolveMaterials = [&MaterialIndices, &bIsMirrored, &Params, &DefMaterial, &InOutMaterials](int32 InCollisionVertExtent, TArrayView<const uint8> InDominantLayers, TArrayView<const uint8> InRenderMaterialIds) { check(!Params.bUseDefaultMaterialOnly); for (int32 RowIndex = 0; RowIndex < InCollisionVertExtent; RowIndex++) { for (int32 ColIndex = 0; ColIndex < InCollisionVertExtent; ColIndex++) { const int32 SrcSampleIndex = (RowIndex * InCollisionVertExtent) + (bIsMirrored ? (InCollisionVertExtent - ColIndex - 1) : ColIndex); // Materials are not relevant on the last row/column because they are per-triangle and the last row/column don't own any
						if (RowIndex < InCollisionVertExtent - 1 &&
							ColIndex < InCollisionVertExtent - 1)
						{
							int32 MaterialIndex = 0; // Default physical material.
							uint8 DominantLayerIdx = InDominantLayers.IsEmpty() ? -1 : InDominantLayers[SrcSampleIndex];
							ULandscapeLayerInfoObject* Layer = Params.ComponentLayerInfos.IsValidIndex(DominantLayerIdx) ? ToRawPtr(Params.ComponentLayerInfos[DominantLayerIdx]) : nullptr;

							if (Params.bProcessVisibilityLayer && DominantLayerIdx == Params.VisibilityLayerIndex)
							{
								// If it's a hole, use the final index MaterialIndex = TNumericLimits<uint8>::Max(); } else if (Params.bProcessRenderIndices && (!Params.PhysicalMaterialRenderObjects.IsEmpty()) && (!InRenderMaterialIds.IsEmpty())) { uint8 RenderIdx = InRenderMaterialIds[SrcSampleIndex]; UPhysicalMaterial* DominantMaterial = RenderIdx > 0 ? ToRawPtr(Params.PhysicalMaterialRenderObjects[RenderIdx - 1]) : DefMaterial; MaterialIndex = InOutMaterials.AddUnique(DominantMaterial); } else { UPhysicalMaterial* DominantMaterial = Layer && Layer->GetPhysicalMaterial() ? ToRawPtr(Layer->GetPhysicalMaterial()) : DefMaterial; MaterialIndex = InOutMaterials.AddUnique(DominantMaterial); } MaterialIndices.Add(IntCastChecked<uint8>(MaterialIndex)); } } } };
1299   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResolveMaterials)
1300   Вызывает ResolveMaterials(Info.CollisionSizeVerts, Params.DominantLayers, Params.RenderPhysicalMaterialIds)
1301   Вызывает ResolveMaterials(Info.SimpleCollisionSizeVerts, Params.SimpleDominantLayers, Params.SimpleRenderPhysicalMaterialIds)
1304 Иначе
1307   Объявляет — int32 NumMatIndices = FMath::Square(CollisionSizeQuads);
1308   Если (bGenerateSimpleCollision)
1310     Обновляет NumMatIndices операцией += с FMath::Square(SimpleCollisionSizeQuads)
1312   Вызывает MaterialIndices.SetNumZeroed(NumMatIndices)
1316 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateHeightField)
1317 Объявляет — const int32 NumCollisionCells = FMath::Square(CollisionSizeQuads);
1318 Объявляет — TArrayView<uint8> ComplexMaterialIndicesView(MaterialIndices.GetData(), NumCollisionCells);
1319 Записывает в OutHeightField значение Chaos::FHeightFieldPtr(new Chaos::FHeightField(Params.Heights, ComplexMaterialIndicesView, Info.CollisionSizeVerts, Info.CollisionSizeVerts, Chaos::FVec3(1)))
1321 Если (bGenerateSimpleCollision)
1323   Объявляет — const int32 NumSimpleCollisionCells = FMath::Square(SimpleCollisionSizeQuads);
1324   Объявляет — TArrayView<uint8> SimpleMaterialIndicesView(MaterialIndices.GetData() + NumCollisionCells, NumSimpleCollisionCells);
1325   Записывает в OutSimpleHeightField значение Chaos::FHeightFieldPtr(new Chaos::FHeightField(Params.SimpleHeights, SimpleMaterialIndicesView, Info.SimpleCollisionSizeVerts, Info.SimpleCollisionSizeVerts, Chaos::FVec3(1)))
1329 Возвращает true
```

<a id="sym-1451948"></a>

## ULandscapeHeightfieldCollisionComponent::GenerateCollisionData::__anon7b8e7d840602

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1260 · function

```
ULandscapeHeightfieldCollisionComponent::GenerateCollisionData::__anon7b8e7d840602(int32 InCollisionVertExtent, TArrayView<const uint8> InDominantLayers, TArrayView<const uint8> InRenderMaterialIds)
```

Лямбда AST · строки 1260–1296

```
1259 Захват лямбды — [&MaterialIndices, &bIsMirrored, &Params, &DefMaterial, &InOutMaterials]
1261 Вызывает check(!Params.bUseDefaultMaterialOnly)
1262 Цикл — for (int32 RowIndex = 0; RowIndex < InCollisionVertExtent; RowIndex++)
1264   Цикл — for (int32 ColIndex = 0; ColIndex < InCollisionVertExtent; ColIndex++)
1266     Объявляет — const int32 SrcSampleIndex = (RowIndex * InCollisionVertExtent) + (bIsMirrored ? (InCollisionVertExtent - ColIndex - 1) : ColIndex);
1269     Если (RowIndex < InCollisionVertExtent - 1 && ColIndex < InCollisionVertExtent - 1)
1272       Объявляет — int32 MaterialIndex = 0;
1273       Объявляет — uint8 DominantLayerIdx = InDominantLayers.IsEmpty() ? -1 : InDominantLayers[SrcSampleIndex];
1274       Объявляет — ULandscapeLayerInfoObject* Layer = Params.ComponentLayerInfos.IsValidIndex(DominantLayerIdx) ? ToRawPtr(Params.ComponentLayerInfos[DominantLayerIdx]) : nullptr;
1276       Если (Params.bProcessVisibilityLayer && DominantLayerIdx == Params.VisibilityLayerIndex)
1279         Записывает в MaterialIndex значение TNumericLimits<uint8>::Max()
1281       Иначе
1281         Если (Params.bProcessRenderIndices && (!Params.PhysicalMaterialRenderObjects.IsEmpty()) && (!InRenderMaterialIds.IsEmpty()))
1283           Объявляет — uint8 RenderIdx = InRenderMaterialIds[SrcSampleIndex];
1284           Объявляет — UPhysicalMaterial* DominantMaterial = RenderIdx > 0 ? ToRawPtr(Params.PhysicalMaterialRenderObjects[RenderIdx - 1]) : DefMaterial;
1285           Записывает в MaterialIndex значение InOutMaterials.AddUnique(DominantMaterial)
1287         Иначе
1289           Объявляет — UPhysicalMaterial* DominantMaterial = Layer && Layer->GetPhysicalMaterial() ? ToRawPtr(Layer->GetPhysicalMaterial()) : DefMaterial;
1290           Записывает в MaterialIndex значение InOutMaterials.AddUnique(DominantMaterial)
1292       Вызывает MaterialIndices.Add(IntCastChecked<uint8>(MaterialIndex))
```

<a id="sym-1451949"></a>

## ULandscapeHeightfieldCollisionComponent::WriteRuntimeData

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1333 · function

```
bool ULandscapeHeightfieldCollisionComponent::WriteRuntimeData(const FWriteRuntimeDataParams & Params,TArray<uint8> & OutHeightfieldData,TArray<UPhysicalMaterial * > & InOutMaterials) const
```

AST · строки 1333–1361

```
1335 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeHeightfieldCollisionComponent::WriteRuntimeData)
1337 Объявляет — Chaos::FHeightFieldPtr Heightfield = nullptr;
1338 Объявляет — Chaos::FHeightFieldPtr HeightfieldSimple = nullptr;
1339 Объявляет — const bool bGenerateSimpleCollision = SimpleCollisionSizeQuads > 0 && !Params.bUseDefaultMaterialOnly;
1340 Если (GenerateCollisionData(Params, Heightfield, bGenerateSimpleCollision, HeightfieldSimple, InOutMaterials))
1342   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Chaos_stream)
1343   Вызывает check(Heightfield)
1344   Вызывает check(!bGenerateSimpleCollision || HeightfieldSimple)
1346   Объявляет — FMemoryWriter Writer(OutHeightfieldData);
1347   Объявляет — Chaos::FChaosArchive Ar(Writer);
1349   Объявляет — bool bSerializeGenerateSimpleCollision = bGenerateSimpleCollision;
1350   Операция — Ar << bSerializeGenerateSimpleCollision
1352   Операция — Ar << Heightfield
1353   Если (bGenerateSimpleCollision)
1355     Операция — Ar << HeightfieldSimple
1357   Возвращает true
1360 Возвращает false
```

<a id="sym-1451950"></a>

## ULandscapeHeightfieldCollisionComponent::GenerateCollisionObjects

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1366 · function

```
bool ULandscapeHeightfieldCollisionComponent::GenerateCollisionObjects(const FName & Format,bool bUseDefaultMaterialOnly,Chaos::FHeightFieldPtr & OutHeightField,bool bGenerateSimpleCollision,Chaos::FHeightFieldPtr & OutSimpleHeightField,TArray<UPhysicalMaterial * > & InOutMaterials) const
```

AST · строки 1366–1391

```
1368 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeHeightfieldCollisionComponent::GenerateCollisionObjects)
1370 Если (GetOutermost()->bIsCookedForEditor)
1372   Возвращает true
1375 Объявляет — FWriteRuntimeDataParams WriteParams = MakeWriteRuntimeDataParams(bUseDefaultMaterialOnly);
1376 Объявляет — bool bSucceeded = GenerateCollisionData(WriteParams, OutHeightField, bGenerateSimpleCollision, OutSimpleHeightField, InOutMaterials);
1377 Если (CollisionHeightData.IsLocked())
1379   Вызывает CollisionHeightData.Unlock()
1381 Если (DominantLayerData.IsLocked())
1383   Вызывает DominantLayerData.Unlock()
1385 Если (PhysicalMaterialRenderData.IsLocked())
1387   Вызывает PhysicalMaterialRenderData.Unlock()
1390 Возвращает bSucceeded
```

<a id="sym-1451951"></a>

## ULandscapeHeightfieldCollisionComponent::CookCollisionData

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1393 · function

```
bool ULandscapeHeightfieldCollisionComponent::CookCollisionData(const FName & Format,bool bUseDefaultMaterialOnly,bool bCheckDDC,TArray<uint8> & OutCookedData,TArray<UPhysicalMaterial * > & InOutMaterials) const
```

AST с фрагментами · строки 1393–1490

```
1395 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeHeightfieldCollisionComponent::CookCollisionData)
1397 Если (GetOutermost()->bIsCookedForEditor)
1399   Возвращает true
1403 Если (bCheckDDC && OutCookedData.Num() > 0)
1405   Возвращает true
1408 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = LandscapeCollisionCookStats::HeightfieldUsageStats.TimeSyncWork())
1408 Операция — ;
1410 Вложенное определение — COOK_STAT(if (GLandscapeCollisionSkipDDC) { Timer.TrackCyclesOnly(); }
1410 Фрагмент с неоднозначным синтаксисом — )
1410 Операция — ;
1413 Объявляет — const int32 CookedDataIndex = bUseDefaultMaterialOnly ? 0 : 1;
1415 Если (!GLandscapeCollisionSkipDDC && bCheckDDC && HeightfieldGuid.IsValid())
1418   Если (GetLinkerUEVersion() >= VER_UE4_LANDSCAPE_SERIALIZE_PHYSICS_MATERIALS)
1420     Объявляет — FString DDCKey = GetHFDDCKeyString(Format, bUseDefaultMaterialOnly, HeightfieldGuid, InOutMaterials);
1423     Если (SpeculativeDDCRequest.IsValid() && DDCKey == SpeculativeDDCRequest->GetKey())
1426       Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto WaitTimer = LandscapeCollisionCookStats::HeightfieldUsageStats.TimeAsyncWait())
1426       Операция — ;
1427       Вызывает SpeculativeDDCRequest->WaitAsynchronousCompletion()
1428       Объявляет — bool bSuccess = SpeculativeDDCRequest->GetAsynchronousResults(OutCookedData);
1430       Вызывает SpeculativeDDCRequest.Reset()
1431       Если (bSuccess)
1433         Вызывает COOK_STAT(Timer.Cancel())
1434         Вызывает COOK_STAT(WaitTimer.AddHit(OutCookedData.Num()))
1435         Записывает в bShouldSaveCookedDataToDDC[CookedDataIndex] значение false
1436         Возвращает true
1438       Иначе
1441         Вызывает COOK_STAT(WaitTimer.Cancel())
1445     Если (GetDerivedDataCacheRef().GetSynchronous(*DDCKey, OutCookedData, GetPathName()))
1447       Вызывает COOK_STAT(Timer.AddHit(OutCookedData.Num()))
1448       Записывает в bShouldSaveCookedDataToDDC[CookedDataIndex] значение false
1449       Возвращает true
1454 Объявляет — FWriteRuntimeDataParams WriteParams = MakeWriteRuntimeDataParams(bUseDefaultMaterialOnly);
1456 Объявляет — TArray<uint8> OutData;
1457 Объявляет — bool Succeeded = WriteRuntimeData(WriteParams, OutData, InOutMaterials);
1459 Если (CollisionHeightData.IsLocked())
1461   Вызывает CollisionHeightData.Unlock()
1463 Если (DominantLayerData.IsLocked())
1465   Вызывает DominantLayerData.Unlock()
1467 Если (PhysicalMaterialRenderData.IsLocked())
1469   Вызывает PhysicalMaterialRenderData.Unlock()
1472 Если (!Succeeded)
1475   Вызывает COOK_STAT(Timer.TrackCyclesOnly())
1476   Возвращает false
1479 Вызывает COOK_STAT(Timer.AddMiss(OutData.Num()))
1480 Вызывает OutCookedData.SetNumUninitialized(OutData.Num())
1481 Вызывает FMemory::Memcpy(OutCookedData.GetData(), OutData.GetData(), OutData.Num())
1483 Если (!GLandscapeCollisionSkipDDC && bShouldSaveCookedDataToDDC[CookedDataIndex] && HeightfieldGuid.IsValid())
1485   Вызывает GetDerivedDataCacheRef().Put(*GetHFDDCKeyString(Format, bUseDefaultMaterialOnly, HeightfieldGuid, InOutMaterials), OutCookedData, GetPathName())
1486   Записывает в bShouldSaveCookedDataToDDC[CookedDataIndex] значение false
1489 Возвращает Succeeded
```

<a id="sym-1451952"></a>

## ULandscapeHeightfieldCollisionComponent::ComputeCollisionHash

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1492 · function

```
uint32 ULandscapeHeightfieldCollisionComponent::ComputeCollisionHash() const
```

AST · строки 1492–1516

```
1494 Объявляет — uint32 Hash = 0;
1496 Записывает в Hash значение HashCombine(GetTypeHash(SimpleCollisionSizeQuads), Hash)
1497 Записывает в Hash значение HashCombine(GetTypeHash(CollisionSizeQuads), Hash)
1498 Записывает в Hash значение HashCombine(GetTypeHash(CollisionScale), Hash)
1500 Объявляет — const FTransform ComponentTransform = GetComponentToWorld();
1501 Записывает в Hash значение FCrc::MemCrc32(&ComponentTransform, sizeof(ComponentTransform), Hash)
1503 Объявляет — const void* HeightBuffer = CollisionHeightData.LockReadOnly();
1504 Записывает в Hash значение FCrc::MemCrc32(HeightBuffer, static_cast<int32>(CollisionHeightData.GetBulkDataSize()), Hash)
1505 Вызывает CollisionHeightData.Unlock()
1507 Объявляет — const void* DominantBuffer = DominantLayerData.LockReadOnly();
1508 Записывает в Hash значение FCrc::MemCrc32(DominantBuffer, static_cast<int32>(DominantLayerData.GetBulkDataSize()), Hash)
1509 Вызывает DominantLayerData.Unlock()
1511 Объявляет — const void* PhysicalMaterialBuffer = PhysicalMaterialRenderData.LockReadOnly();
1512 Записывает в Hash значение FCrc::MemCrc32(PhysicalMaterialBuffer, static_cast<int32>(PhysicalMaterialRenderData.GetBulkDataSize()), Hash)
1513 Вызывает PhysicalMaterialRenderData.Unlock()
1515 Возвращает Hash
```

<a id="sym-1451953"></a>

## ULandscapeHeightfieldCollisionComponent::UpdateHeightfieldRegion

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1518 · function

```
void ULandscapeHeightfieldCollisionComponent::UpdateHeightfieldRegion(int32 ComponentX1,int32 ComponentY1,int32 ComponentX2,int32 ComponentY2)
```

AST · строки 1518–1588

```
1520 Если (IsValidRef(HeightfieldRef))
1523   Если (HeightfieldRef->GetRefCount() > 1)
1525     Вызывает RecreateCollision()
1526     Завершает вызов без значения
1529   Если (!BodyInstance.GetPhysicsActor())
1531     Завершает вызов без значения
1536   Объявляет — FPhysicsActorHandle PhysActorHandle = BodyInstance.GetPhysicsActor();
1538   Вызывает FPhysicsCommand::ExecuteWrite(PhysActorHandle, [&](const FPhysicsActorHandle& Actor) { int32 CollisionSizeVerts = CollisionSizeQuads + 1; int32 SimpleCollisionSizeVerts = SimpleCollisionSizeQuads > 0 ? SimpleCollisionSizeQuads + 1 : 0; bool bIsMirrored = GetComponentToWorld().GetDeterminant() < 0.f; uint16* Heights = (uint16*)CollisionHeightData.Lock(LOCK_READ_ONLY); checkf(CollisionHeightData.GetElementCount() == FMath::Square(CollisionSizeVerts) + FMath::Square(SimpleCollisionSizeVerts), TEXT("Invalid collision height data element count : %lld found while there should be (%d samples + %d simple samples)"), CollisionHeightData.GetElementCount(), FMath::Square(CollisionSizeVerts), FMath::Square(SimpleCollisionSizeVerts)); int32 HeightfieldY1 = ComponentY1; int32 HeightfieldX1 = (bIsMirrored ? ComponentX1 : (CollisionSizeVerts - ComponentX2 - 1)); int32 DstVertsX = ComponentX2 - ComponentX1 + 1; int32 DstVertsY = ComponentY2 - ComponentY1 + 1; TArray<uint16> Samples; Samples.AddZeroed(DstVertsX*DstVertsY); for(int32 RowIndex = 0; RowIndex < DstVertsY; RowIndex++) { for(int32 ColIndex = 0; ColIndex < DstVertsX; ColIndex++) { int32 SrcX = bIsMirrored ? (ColIndex + ComponentX1) : (ComponentX2 - ColIndex); int32 SrcY = RowIndex + ComponentY1; int32 SrcSampleIndex = (SrcY * CollisionSizeVerts) + SrcX; check(SrcSampleIndex < FMath::Square(CollisionSizeVerts)); int32 DstSampleIndex = (RowIndex * DstVertsX) + ColIndex; Samples[DstSampleIndex] = Heights[SrcSampleIndex]; } } CollisionHeightData.Unlock(); HeightfieldRef->EditorHeightfieldGeometry->EditHeights(Samples, HeightfieldY1, HeightfieldX1, DstVertsY, DstVertsX); // Rebuild geometry to update local bounds, and update in acceleration structure. const Chaos::FImplicitObjectUnion& Union = PhysActorHandle->GetGameThreadAPI().GetGeometry()->GetObjectChecked<Chaos::FImplicitObjectUnion>(); TArray<Chaos::FImplicitObjectPtr> NewGeometry; for (const Chaos::FImplicitObjectPtr& Object : Union.GetObjects()) { const Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>& TransformedHeightField = Object->GetObjectChecked<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(); NewGeometry.Emplace(MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(TransformedHeightField.GetGeometry(), TransformedHeightField.GetTransform())); } PhysActorHandle->GetGameThreadAPI().SetGeometry(MakeImplicitObjectPtr<Chaos::FImplicitObjectUnion>(MoveTemp(NewGeometry))); FPhysScene* PhysScene = GetWorld()->GetPhysicsScene(); PhysScene->UpdateActorInAccelerationStructure(PhysActorHandle); })
```

<a id="sym-1451954"></a>

## ULandscapeHeightfieldCollisionComponent::UpdateHeightfieldRegion::__anon7b8e7d840702

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1539 · function

```
ULandscapeHeightfieldCollisionComponent::UpdateHeightfieldRegion::__anon7b8e7d840702(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 1539–1586

```
1538 Захват лямбды — [&]
1540 Объявляет — int32 CollisionSizeVerts = CollisionSizeQuads + 1;
1541 Объявляет — int32 SimpleCollisionSizeVerts = SimpleCollisionSizeQuads > 0 ? SimpleCollisionSizeQuads + 1 : 0;
1543 Объявляет — bool bIsMirrored = GetComponentToWorld().GetDeterminant() < 0.f;
1545 Объявляет — uint16* Heights = (uint16*)CollisionHeightData.Lock(LOCK_READ_ONLY);
1546 Вызывает checkf(CollisionHeightData.GetElementCount() == FMath::Square(CollisionSizeVerts) + FMath::Square(SimpleCollisionSizeVerts), TEXT("Invalid collision height data element count : %lld found while there should be (%d samples + %d simple samples)"), CollisionHeightData.GetElementCount(), FMath::Square(CollisionSizeVerts), FMath::Square(SimpleCollisionSizeVerts))
1549 Объявляет — int32 HeightfieldY1 = ComponentY1;
1550 Объявляет — int32 HeightfieldX1 = (bIsMirrored ? ComponentX1 : (CollisionSizeVerts - ComponentX2 - 1));
1551 Объявляет — int32 DstVertsX = ComponentX2 - ComponentX1 + 1;
1552 Объявляет — int32 DstVertsY = ComponentY2 - ComponentY1 + 1;
1553 Объявляет — TArray<uint16> Samples;
1554 Вызывает Samples.AddZeroed(DstVertsX*DstVertsY)
1556 Цикл — for(int32 RowIndex = 0; RowIndex < DstVertsY; RowIndex++)
1558   Цикл — for(int32 ColIndex = 0; ColIndex < DstVertsX; ColIndex++)
1560     Объявляет — int32 SrcX = bIsMirrored ? (ColIndex + ComponentX1) : (ComponentX2 - ColIndex);
1561     Объявляет — int32 SrcY = RowIndex + ComponentY1;
1562     Объявляет — int32 SrcSampleIndex = (SrcY * CollisionSizeVerts) + SrcX;
1563     Вызывает check(SrcSampleIndex < FMath::Square(CollisionSizeVerts))
1564     Объявляет — int32 DstSampleIndex = (RowIndex * DstVertsX) + ColIndex;
1566     Записывает в Samples[DstSampleIndex] значение Heights[SrcSampleIndex]
1570 Вызывает CollisionHeightData.Unlock()
1572 Вызывает HeightfieldRef->EditorHeightfieldGeometry->EditHeights(Samples, HeightfieldY1, HeightfieldX1, DstVertsY, DstVertsX)
1575 Объявляет — const Chaos::FImplicitObjectUnion& Union = PhysActorHandle->GetGameThreadAPI().GetGeometry()->GetObjectChecked<Chaos::FImplicitObjectUnion>();
1576 Объявляет — TArray<Chaos::FImplicitObjectPtr> NewGeometry;
1577 Перебор — for (const Chaos::FImplicitObjectPtr& Object : Union.GetObjects())
1579   Объявляет — const Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>& TransformedHeightField = Object->GetObjectChecked<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>();
1580   Вызывает NewGeometry.Emplace(MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(TransformedHeightField.GetGeometry(), TransformedHeightField.GetTransform()))
1582 Вызывает PhysActorHandle->GetGameThreadAPI().SetGeometry(MakeImplicitObjectPtr<Chaos::FImplicitObjectUnion>(MoveTemp(NewGeometry)))
1584 Объявляет — FPhysScene* PhysScene = GetWorld()->GetPhysicsScene();
1585 Вызывает PhysScene->UpdateActorInAccelerationStructure(PhysActorHandle)
```

<a id="sym-1451955"></a>

## ULandscapeHeightfieldCollisionComponent::DestroyComponent

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1591 · function

```
void ULandscapeHeightfieldCollisionComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 1591–1600

```
1593 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
1594 Если (Proxy)
1596   Вызывает Proxy->CollisionComponents.Remove(this)
1599 Вызывает Super::DestroyComponent(bPromoteChildren)
```

<a id="sym-1451956"></a>

## ULandscapeHeightfieldCollisionComponent::CalcBounds

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1602 · function

```
FBoxSphereBounds ULandscapeHeightfieldCollisionComponent::CalcBounds(const FTransform & LocalToWorld) const
```

Возвращает результат CachedLocalBox.TransformBy с аргументами LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1602–1605

```
1604 Возвращает CachedLocalBox.TransformBy(LocalToWorld)
```

<a id="sym-1451957"></a>

## ULandscapeHeightfieldCollisionComponent::BeginDestroy

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1607 · function

```
void ULandscapeHeightfieldCollisionComponent::BeginDestroy()
```

AST · строки 1607–1622

```
1609 Вызывает Super::BeginDestroy()
1612 Если (!ensure(HeightfieldRef == nullptr))
1614   Записывает в HeightfieldRef значение nullptr
1615   Записывает в HeightfieldGuid значение FGuid()
1618   Объявляет — FWriteScopeLock Lock(CachedHeightFieldSamplesLock);
1619   Вызывает CachedHeightFieldSamples.Empty()
```

<a id="sym-1451958"></a>

## ULandscapeHeightfieldCollisionComponent::RecreateCollision

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1624 · function

```
bool ULandscapeHeightfieldCollisionComponent::RecreateCollision()
```

AST · строки 1624–1659

```
1626 Если (!HasAnyFlags(RF_ClassDefaultObject))
1628   Ветка препроцессора — #if WITH_EDITOR
1629     Объявляет — uint32 NewHash = ComputeCollisionHash();
1630     Если (bPhysicsStateCreated && NewHash == CollisionHash && CollisionHash != 0 && bEnableCollisionHashOptim)
1632       Возвращает false
1634     Записывает в CollisionHash значение NewHash
1639   Объявляет — TRefCountPtr<FHeightfieldGeometryRef> HeightfieldRefLifetimeExtender = HeightfieldRef;
1641   Записывает в HeightfieldRef значение nullptr
1642   Записывает в HeightfieldGuid значение FGuid()
1645   Объявляет — FWriteScopeLock Lock(CachedHeightFieldSamplesLock);
1646   Вызывает CachedHeightFieldSamples.Empty()
1649   Вызывает RecreatePhysicsState()
1653   Вызывает DeferredDestroyCollision(HeightfieldRefLifetimeExtender)
1655   Вызывает MarkRenderStateDirty()
1658 Возвращает true
```

<a id="sym-1451959"></a>

## ULandscapeHeightfieldCollisionComponent::DeferredDestroyCollision

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1662 · function

```
void ULandscapeHeightfieldCollisionComponent::DeferredDestroyCollision(const TRefCountPtr<FHeightfieldGeometryRef> & HeightfieldRefLifetimeExtender)
```

AST с фрагментами · строки 1662–1713

```
1665 Если (!HeightfieldRefLifetimeExtender.IsValid() || (HeightfieldRefLifetimeExtender->GetRefCount() > 1))
1667   Завершает вызов без значения
1670 Объявляет — UWorld* World = GetWorld();
1671 Если (World == nullptr)
1673   Завершает вызов без значения
1676 Объявляет — FPhysScene* PhysScene = World->GetPhysicsScene();
1677 Если ((PhysScene == nullptr) || (PhysScene->GetSolver() == nullptr))
1679   Завершает вызов без значения
1690 Вызывает AutoRTFM::OnCommit([this , PhysScene , ComplexHeightfield = MoveTemp(HeightfieldRefLifetimeExtender->HeightfieldGeometry) , SimpleHeightfield = MoveTemp(HeightfieldRefLifetimeExtender->HeightfieldSimpleGeometry) #if WITH_EDITORONLY_DATA , EditorHeightfield = MoveTemp(HeightfieldRefLifetimeExtender->EditorHeightfieldGeometry) #endif ]() mutable { PhysScene->GetSolver()->EnqueueCommandImmediate([ComplexHeightfield = MoveTemp(ComplexHeightfield) , SimpleHeightfield = MoveTemp(SimpleHeightfield) #if WITH_EDITORONLY_DATA , EditorHeightfield = MoveTemp(EditorHeightfield) #endif ]() mutable { ComplexHeightfield = nullptr; SimpleHeightfield = nullptr; #if WITH_EDITORONLY_DATA EditorHeightfield = nullptr; #endif }); })
```

<a id="sym-1451960"></a>

## ULandscapeHeightfieldCollisionComponent::DeferredDestroyCollision::__anon7b8e7d840802

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1698 · function

```
ULandscapeHeightfieldCollisionComponent::DeferredDestroyCollision::__anon7b8e7d840802()
```

Лямбда AST с фрагментами · строки 1698–1712

```
1690 Захват лямбды — [this , PhysScene , ComplexHeightfield = MoveTemp(HeightfieldRefLifetimeExtender->HeightfieldGeometry) , SimpleHeightfield = MoveTemp(HeightfieldRefLifetimeExtender->HeightfieldSimpleGeometry) #if WITH_EDITORONLY_DATA , EditorHeightfield = MoveTemp(HeightfieldRefLifetimeExtender->EditorHeightfieldGeometry) #endif ]
1699 Вызывает PhysScene->GetSolver()->EnqueueCommandImmediate([ComplexHeightfield = MoveTemp(ComplexHeightfield) , SimpleHeightfield = MoveTemp(SimpleHeightfield) #if WITH_EDITORONLY_DATA , EditorHeightfield = MoveTemp(EditorHeightfield) #endif ]() mutable { ComplexHeightfield = nullptr; SimpleHeightfield = nullptr; #if WITH_EDITORONLY_DATA EditorHeightfield = nullptr; #endif })
```

<a id="sym-1451961"></a>

## ULandscapeHeightfieldCollisionComponent::DeferredDestroyCollision::__anon7b8e7d840802::__anon7b8e7d840902

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1705 · function

```
ULandscapeHeightfieldCollisionComponent::DeferredDestroyCollision::__anon7b8e7d840802::__anon7b8e7d840902()
```

Лямбда AST · строки 1705–1711

```
1699 Захват лямбды — [ComplexHeightfield = MoveTemp(ComplexHeightfield) , SimpleHeightfield = MoveTemp(SimpleHeightfield) #if WITH_EDITORONLY_DATA , EditorHeightfield = MoveTemp(EditorHeightfield) #endif ]
1706 Записывает в ComplexHeightfield значение nullptr
1707 Записывает в SimpleHeightfield значение nullptr
1708 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1709   Записывает в EditorHeightfield значение nullptr
```

<a id="sym-1451962"></a>

## ULandscapeHeightfieldCollisionComponent::MarkAreaForSnapFoliageInstances

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1716 · function

```
void ULandscapeHeightfieldCollisionComponent::MarkAreaForSnapFoliageInstances(const FBox & InBox)
```

AST · строки 1716–1735

```
1718 Вызывает UE_CVLOG_BOX(CVarVisualLogShowFoliageSnapping->GetBool(), GetOwner(), LogLandscape, Log, InBox, FColor::Blue, TEXT("MarkAreaForSnapFoliageInstances"))
1720 Перебор — for (FBox& ExistingBox : DeferredSnapFoliageInstanceBoxes)
1723   Если (ExistingBox.IsInsideOrOn(InBox))
1725     Завершает вызов без значения
1728   Если (InBox.IsInsideOrOn(ExistingBox))
1730     Записывает в ExistingBox значение InBox
1731     Завершает вызов без значения
1734 Вызывает DeferredSnapFoliageInstanceBoxes.Add(InBox)
```

<a id="sym-1451963"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1737 · prototype

```
ENUM_CLASS_FLAGS(ULandscapeHeightfieldCollisionComponent::ESnapFoliageInstancesFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1451964"></a>

## ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1740 · function

```
void ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances()
```

Передаёт управление SnapFoliageInstances с аргументами ESnapFoliageInstancesFlags::ForceAll. Сам вызов записан как отдельная инструкция.

AST · строки 1740–1743

```
1742 Вызывает SnapFoliageInstances(ESnapFoliageInstancesFlags::ForceAll)
```

<a id="sym-1451965"></a>

## ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1745 · function

```
void ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances(ESnapFoliageInstancesFlags InFlags)
```

AST · строки 1745–1761

```
1747 Вызывает check(EnumHasAnyOneFlag(InFlags, ESnapFoliageInstancesFlags::MarkedAreasOnly | ESnapFoliageInstancesFlags::ForceAll))
1748 Если (EnumHasAnyFlags(InFlags, ESnapFoliageInstancesFlags::MarkedAreasOnly))
1750   Перебор — for (const FBox& Box : DeferredSnapFoliageInstanceBoxes)
1752     Вызывает SnapFoliageInstances(Box)
1754   Вызывает DeferredSnapFoliageInstanceBoxes.Empty()
1756 Иначе
1756   Если (EnumHasAnyFlags(InFlags, ESnapFoliageInstancesFlags::ForceAll))
1758     Вызывает SnapFoliageInstances(GetBounds().GetBox())
1759     Вызывает DeferredSnapFoliageInstanceBoxes.Empty()
```

<a id="sym-1451966"></a>

## ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1763 · function

```
void ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances(const FBox & InInstanceBox)
```

AST · строки 1763–1903

```
1765 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances)
1767 Объявляет — bool bAtLeastOneInstanceWithinBox = false;
1769 Объявляет — UWorld* ComponentWorld = GetWorld();
1770 Если (ComponentWorld == nullptr)
1772   Завершает вызов без значения
1775 Объявляет — const FVector ZUnitAxis = GetOwner()->GetRootComponent()->GetComponentTransform().GetUnitAxis(EAxis::Z);
1776 Объявляет — const float TraceExtentSize = static_cast<float>(Bounds.SphereRadius) * 2.f + 10.f;
1777 Объявляет — const FVector TraceVector = ZUnitAxis * TraceExtentSize;
1781 Объявляет — const FMatrix WorldToTraceSpace = FRotationMatrix::MakeFromZ(ZUnitAxis).Inverse();
1782 Объявляет — const FBox TraceSpaceInstanceBox = InInstanceBox.TransformBy(WorldToTraceSpace);
1784 Цикл — for (TActorIterator<AInstancedFoliageActor> It(ComponentWorld); It; ++It)
1786   Объявляет — AInstancedFoliageActor* IFA = *It;
1787   Объявляет — const auto BaseId = IFA->InstanceBaseCache.GetInstanceBaseId(this);
1788   Если (BaseId == FFoliageInstanceBaseCache::InvalidBaseId)
1790     Переходит к следующей итерации — continue;
1793   Вызывает IFA->ForEachFoliageInfo([this, IFA, BaseId, &ZUnitAxis, &TraceVector, &WorldToTraceSpace, &TraceSpaceInstanceBox, &bAtLeastOneInstanceWithinBox](UFoliageType* Settings, FFoliageInfo& MeshInfo) { const auto* InstanceSet = MeshInfo.ComponentHash.Find(BaseId); if (InstanceSet) { TArray<int32> InstancesToRemove; TSet<UHierarchicalInstancedStaticMeshComponent*> AffectedFoliageComponents; bool bIsMeshInfoDirty = false; for (int32 InstanceIndex : *InstanceSet) { FFoliageInstance& Instance = MeshInfo.Instances[InstanceIndex]; // Test location should remove any Z offset FVector InstanceLocation = FMath::Abs(Instance.ZOffset) > KINDA_SMALL_NUMBER ? Instance.GetInstanceWorldTransform().TransformPosition(FVector(0, 0, -Instance.ZOffset)) : Instance.Location; // Project along XY to see if the instance is a candidate for the bounding box if (TraceSpaceInstanceBox.IsInsideXY(WorldToTraceSpace.TransformPosition(InstanceLocation))) { bAtLeastOneInstanceWithinBox = true; const double HitDistance = FVector::DotProduct((Bounds.Origin - InstanceLocation), ZUnitAxis); const FVector TestLocation = InstanceLocation + ZUnitAxis * HitDistance; const FVector Start = TestLocation + TraceVector; const FVector End = TestLocation - TraceVector; TArray<FHitResult> Results; UWorld* World = GetWorld(); check(World); // Editor specific landscape heightfield uses ECC_Visibility collision channel World->LineTraceMultiByObjectType(Results, Start, End, FCollisionObjectQueryParams(ECollisionChannel::ECC_Visibility), FCollisionQueryParams(SCENE_QUERY_STAT(FoliageSnapToLandscape), true)); bool bFoundHit = false; FVector HitLocation; for (const FHitResult& Hit : Results) { if (Hit.Component == this) { bFoundHit = true; HitLocation = Hit.Location; if ((InstanceLocation - Hit.Location).SizeSquared() > KINDA_SMALL_NUMBER) { IFA->Modify(); bIsMeshInfoDirty = true; // Remove instance location from the hash. Do not need to update ComponentHash as we re-add below. MeshInfo.InstanceHash->RemoveInstance(Instance.Location, InstanceIndex); // Update the instance editor data Instance.Location = Hit.Location; if (Instance.Flags & FOLIAGE_AlignToNormal) { // Remove previous alignment and align to new normal. Instance.Rotation = Instance.PreAlignRotation; Instance.AlignToNormal(Hit.Normal, Settings->AlignMaxAngle); } // Reapply the Z offset in local space if (FMath::Abs(Instance.ZOffset) > KINDA_SMALL_NUMBER) { Instance.Location = Instance.GetInstanceWorldTransform().TransformPosition(FVector(0, 0, Instance.ZOffset)); } // Todo: add do validation with other parameters such as max/min height etc. MeshInfo.SetInstanceWorldTransform(InstanceIndex, Instance.GetInstanceWorldTransform(), false); // Re-add the new instance location to the hash MeshInfo.InstanceHash->InsertInstance(Instance.Location, InstanceIndex); } break; } } UE_CVLOG_SEGMENT(CVarVisualLogShowFoliageSnapping->GetBool(), GetOwner(), LogLandscape, Log, Start, End, bFoundHit ? FColor::Red : FColor::Green, TEXT("SnapFoliageInstancesRay")); if (bFoundHit) { UE_CVLOG_LOCATION(CVarVisualLogShowFoliageSnapping->GetBool(), GetOwner(), LogLandscape, Log, HitLocation, 5.0f, FColor::Red, TEXT("SnapFoliageInstancesRayHitLocation")); } else { // Couldn't find new spot - remove instance InstancesToRemove.Add(InstanceIndex); bIsMeshInfoDirty = true; } if (bIsMeshInfoDirty && (MeshInfo.GetComponent() != nullptr)) { AffectedFoliageComponents.Add(MeshInfo.GetComponent()); } } } // Remove any unused instances MeshInfo.RemoveInstances(InstancesToRemove, true); for (UHierarchicalInstancedStaticMeshComponent* FoliageComp : AffectedFoliageComponents) { FoliageComp->InvalidateLightingCache(); } } return true; // continue iterating })
1902 Вызывает UE_CVLOG_WIREBOX(CVarVisualLogShowFoliageSnapping->GetBool(), GetOwner(), LogLandscape, Log, InInstanceBox, bAtLeastOneInstanceWithinBox ? FColor::Red : FColor::Green, TEXT("SnapFoliageInstances"))
```

<a id="sym-1451967"></a>

## ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances::__anon7b8e7d840a02

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1794 · function

```
ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances::__anon7b8e7d840a02(UFoliageType* Settings, FFoliageInfo& MeshInfo)
```

Лямбда AST · строки 1794–1899

```
1793 Захват лямбды — [this, IFA, BaseId, &ZUnitAxis, &TraceVector, &WorldToTraceSpace, &TraceSpaceInstanceBox, &bAtLeastOneInstanceWithinBox]
1795 Объявляет — const auto* InstanceSet = MeshInfo.ComponentHash.Find(BaseId);
1796 Если (InstanceSet)
1798   Объявляет — TArray<int32> InstancesToRemove;
1799   Объявляет — TSet<UHierarchicalInstancedStaticMeshComponent*> AffectedFoliageComponents;
1801   Объявляет — bool bIsMeshInfoDirty = false;
1802   Перебор — for (int32 InstanceIndex : *InstanceSet)
1804     Объявляет — FFoliageInstance& Instance = MeshInfo.Instances[InstanceIndex];
1807     Объявляет — FVector InstanceLocation = FMath::Abs(Instance.ZOffset) > KINDA_SMALL_NUMBER ? Instance.GetInstanceWorldTransform().TransformPosition(FVector(0, 0, -Instance.ZOffset)) : Instance.Location;
1812     Если (TraceSpaceInstanceBox.IsInsideXY(WorldToTraceSpace.TransformPosition(InstanceLocation)))
1814       Записывает в bAtLeastOneInstanceWithinBox значение true
1816       Объявляет — const double HitDistance = FVector::DotProduct((Bounds.Origin - InstanceLocation), ZUnitAxis);
1817       Объявляет — const FVector TestLocation = InstanceLocation + ZUnitAxis * HitDistance;
1818       Объявляет — const FVector Start = TestLocation + TraceVector;
1819       Объявляет — const FVector End = TestLocation - TraceVector;
1821       Объявляет — TArray<FHitResult> Results;
1822       Объявляет — UWorld* World = GetWorld();
1823       Вызывает check(World)
1825       Вызывает World->LineTraceMultiByObjectType(Results, Start, End, FCollisionObjectQueryParams(ECollisionChannel::ECC_Visibility), FCollisionQueryParams(SCENE_QUERY_STAT(FoliageSnapToLandscape), true))
1827       Объявляет — bool bFoundHit = false;
1828       Объявляет — FVector HitLocation;
1829       Перебор — for (const FHitResult& Hit : Results)
1831         Если (Hit.Component == this)
1833           Записывает в bFoundHit значение true
1834           Записывает в HitLocation значение Hit.Location
1836           Если ((InstanceLocation - Hit.Location).SizeSquared() > KINDA_SMALL_NUMBER)
1838             Вызывает IFA->Modify()
1840             Записывает в bIsMeshInfoDirty значение true
1843             Вызывает MeshInfo.InstanceHash->RemoveInstance(Instance.Location, InstanceIndex)
1846             Записывает в Instance.Location значение Hit.Location
1848             Если (Instance.Flags & FOLIAGE_AlignToNormal)
1851               Записывает в Instance.Rotation значение Instance.PreAlignRotation
1852               Вызывает Instance.AlignToNormal(Hit.Normal, Settings->AlignMaxAngle)
1856             Если (FMath::Abs(Instance.ZOffset) > KINDA_SMALL_NUMBER)
1858               Записывает в Instance.Location значение Instance.GetInstanceWorldTransform().TransformPosition(FVector(0, 0, Instance.ZOffset))
1863             Вызывает MeshInfo.SetInstanceWorldTransform(InstanceIndex, Instance.GetInstanceWorldTransform(), false)
1865             Вызывает MeshInfo.InstanceHash->InsertInstance(Instance.Location, InstanceIndex)
1867           Выходит из ближайшего цикла или switch — break;
1871       Вызывает UE_CVLOG_SEGMENT(CVarVisualLogShowFoliageSnapping->GetBool(), GetOwner(), LogLandscape, Log, Start, End, bFoundHit ? FColor::Red : FColor::Green, TEXT("SnapFoliageInstancesRay"))
1872       Если (bFoundHit)
1874         Вызывает UE_CVLOG_LOCATION(CVarVisualLogShowFoliageSnapping->GetBool(), GetOwner(), LogLandscape, Log, HitLocation, 5.0f, FColor::Red, TEXT("SnapFoliageInstancesRayHitLocation"))
1876       Иначе
1879         Вызывает InstancesToRemove.Add(InstanceIndex)
1880         Записывает в bIsMeshInfoDirty значение true
1883       Если (bIsMeshInfoDirty && (MeshInfo.GetComponent() != nullptr))
1885         Вызывает AffectedFoliageComponents.Add(MeshInfo.GetComponent())
1891   Вызывает MeshInfo.RemoveInstances(InstancesToRemove, true)
1893   Перебор — for (UHierarchicalInstancedStaticMeshComponent* FoliageComp : AffectedFoliageComponents)
1895     Вызывает FoliageComp->InvalidateLightingCache()
1898 Возвращает true
```

<a id="sym-1451968"></a>

## ULandscapeHeightfieldCollisionComponent::Serialize

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1906 · function

```
void ULandscapeHeightfieldCollisionComponent::Serialize(FArchive & Ar)
```

AST · строки 1906–1959

```
1908 Вызывает LLM_SCOPE(ELLMTag::Landscape)
1910 Ветка препроцессора — #if WITH_EDITOR
1911   Если (Ar.UEVer() >= VER_UE4_LANDSCAPE_COLLISION_DATA_COOKING)
1914     Если (Ar.IsCooking() && !HasAnyFlags(RF_ClassDefaultObject))
1916       Объявляет — FName Format = Ar.CookingTarget()->GetPhysicsFormat(nullptr);
1917       Вызывает CookCollisionData(Format, false, true, CookedCollisionData, MutableView(CookedPhysicalMaterials))
1923 Вызывает Super::Serialize(Ar)
1925 Если (Ar.UEVer() < VER_UE4_LANDSCAPE_COLLISION_DATA_COOKING)
1927   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1928     Вызывает CollisionHeightData.Serialize(Ar, this)
1929     Вызывает DominantLayerData.Serialize(Ar, this)
1932 Иначе
1934   Объявляет — bool bCooked = Ar.IsCooking() || (FPlatformProperties::RequiresCookedData() && Ar.IsSaving());
1935   Операция — Ar << bCooked
1937   Если (FPlatformProperties::RequiresCookedData() && !bCooked && Ar.IsLoading())
1939     Вызывает UE_LOGF(LogPhysics, Fatal, "This platform requires cooked packages, and physics data was not cooked into %ls.", *GetFullName())
1942   Если (bCooked)
1944     Вызывает CookedCollisionData.BulkSerialize(Ar)
1946   Иначе
1948     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1949       Вызывает CollisionHeightData.Serialize(Ar, this)
1950       Вызывает DominantLayerData.Serialize(Ar, this)
1952       Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::LandscapePhysicalMaterialRenderData)
1954         Вызывает PhysicalMaterialRenderData.Serialize(Ar, this)
```

<a id="sym-1451969"></a>

## ULandscapeHeightfieldCollisionComponent::IsShown

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1961 · function

```
bool ULandscapeHeightfieldCollisionComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

AST · строки 1961–1964

```
1963 Возвращает ShowFlags.Landscape
```

<a id="sym-1451970"></a>

## ULandscapeHeightfieldCollisionComponent::DoCustomNavigableGeometryExport

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1966 · function

```
bool ULandscapeHeightfieldCollisionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 1966–1986

```
1968 Вызывает check(IsInGameThread())
1969 Если (IsValidRef(HeightfieldRef) && HeightfieldRef->HeightfieldGeometry)
1971   Объявляет — FTransform HFToW = GetComponentTransform();
1972   Если (HeightfieldRef->HeightfieldSimpleGeometry)
1974     Объявляет — const float SimpleCollisionScale = CollisionScale * CollisionSizeQuads / SimpleCollisionSizeQuads;
1975     Вызывает HFToW.MultiplyScale3D(FVector(SimpleCollisionScale, SimpleCollisionScale, LANDSCAPE_ZSCALE))
1976     Вызывает GeomExport.ExportChaosHeightField(HeightfieldRef->HeightfieldSimpleGeometry.GetReference(), HFToW)
1978   Иначе
1980     Вызывает HFToW.MultiplyScale3D(FVector(CollisionScale, CollisionScale, LANDSCAPE_ZSCALE))
1981     Вызывает GeomExport.ExportChaosHeightField(HeightfieldRef->HeightfieldGeometry.GetReference(), HFToW)
1985 Возвращает false
```

<a id="sym-1451971"></a>

## ULandscapeHeightfieldCollisionComponent::GatherGeometrySlice

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 1988 · function

```
void ULandscapeHeightfieldCollisionComponent::GatherGeometrySlice(FNavigableGeometryExport & GeomExport,const FBox & SliceBox) const
```

AST · строки 1988–2000

```
1990 Объявляет — FReadScopeLock Lock(CachedHeightFieldSamplesLock);
1993 Если (CachedHeightFieldSamples.IsEmpty() == false)
1995   Объявляет — FTransform HFToW = GetComponentTransform();
1996   Вызывает HFToW.MultiplyScale3D(FVector(CollisionScale, CollisionScale, LANDSCAPE_ZSCALE))
1998   Вызывает GeomExport.ExportChaosHeightFieldSlice(CachedHeightFieldSamples, HeightfieldRowsCount, HeightfieldColumnsCount, HFToW, SliceBox)
```

<a id="sym-1451972"></a>

## ULandscapeHeightfieldCollisionComponent::GetGeometryGatheringMode

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2002 · function

```
ENavDataGatheringMode ULandscapeHeightfieldCollisionComponent::GetGeometryGatheringMode() const
```

AST · строки 2002–2006

```
2004 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
2005 Возвращает Proxy ? Proxy->NavigationGeometryGatheringMode : ENavDataGatheringMode::Default
```

<a id="sym-1451973"></a>

## ULandscapeHeightfieldCollisionComponent::PrepareGeometryExportSync

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2008 · function

```
void ULandscapeHeightfieldCollisionComponent::PrepareGeometryExportSync()
```

AST · строки 2008–2041

```
2010 Объявляет — FWriteScopeLock Lock(CachedHeightFieldSamplesLock);
2012 Если (IsValidRef(HeightfieldRef) && HeightfieldRef->HeightfieldGeometry.GetReference() && CachedHeightFieldSamples.IsEmpty())
2014   Объявляет — const UWorld* World = GetWorld();
2016   Если (World != nullptr)
2018     Записывает в HeightfieldRowsCount значение HeightfieldRef->HeightfieldGeometry->GetNumRows()
2019     Записывает в HeightfieldColumnsCount значение HeightfieldRef->HeightfieldGeometry->GetNumCols()
2020     Объявляет — const int32 HeightsCount = HeightfieldRowsCount * HeightfieldColumnsCount;
2022     Если (CachedHeightFieldSamples.Heights.Num() != HeightsCount)
2024       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NavMesh_ExportChaosHeightField_saveCells)
2026       Вызывает CachedHeightFieldSamples.Heights.SetNumUninitialized(HeightsCount)
2027       Цикл — for(int32 Index = 0; Index < HeightsCount; ++Index)
2029         Записывает в CachedHeightFieldSamples.Heights[Index] значение static_cast<int16>(HeightfieldRef->HeightfieldGeometry->GetHeight(Index))
2032       Объявляет — const int32 HolesCount = (HeightfieldRowsCount-1) * (HeightfieldColumnsCount-1);
2033       Вызывает CachedHeightFieldSamples.Holes.SetNumUninitialized(HolesCount)
2034       Цикл — for(int32 Index = 0; Index < HolesCount; ++Index)
2036         Записывает в CachedHeightFieldSamples.Holes[Index] значение HeightfieldRef->HeightfieldGeometry->IsHole(Index)
```

<a id="sym-1451974"></a>

## ULandscapeHeightfieldCollisionComponent::PostLoad

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2043 · function

```
void ULandscapeHeightfieldCollisionComponent::PostLoad()
```

AST с фрагментами · строки 2043–2091

```
2045 Вызывает Super::PostLoad()
2047 Ветка препроцессора — #if WITH_EDITOR
2049   Если (!HasAnyFlags(RF_ClassDefaultObject) && IsValidChecked(this))
2051     Записывает в bShouldSaveCookedDataToDDC[0] значение true
2052     Записывает в bShouldSaveCookedDataToDDC[1] значение true
2054     Объявляет — ALandscapeProxy* LandscapeProxy = GetLandscapeProxy();
2055     Если (ensure(LandscapeProxy) && GIsEditor)
2058       Объявляет — FVector LocalRelativeLocation = GetRelativeLocation();
2059       Объявляет — float CheckRelativeLocationX = float(SectionBaseX - LandscapeProxy->GetSectionBase().X);
2060       Объявляет — float CheckRelativeLocationY = float(SectionBaseY - LandscapeProxy->GetSectionBase().Y);
2061       Если (!FMath::IsNearlyEqual(CheckRelativeLocationX, LocalRelativeLocation.X, UE_DOUBLE_KINDA_SMALL_NUMBER) || !FMath::IsNearlyEqual(CheckRelativeLocationY, LocalRelativeLocation.Y, UE_DOUBLE_KINDA_SMALL_NUMBER))
2064         Вызывает UE_LOGF(LogLandscape, Warning, "ULandscapeHeightfieldCollisionComponent RelativeLocation disagrees with its section base, attempted automated fix: '%ls', %f,%f vs %f,%f.", *GetFullName(), LocalRelativeLocation.X, LocalRelativeLocation.Y, CheckRelativeLocationX, CheckRelativeLocationY)
2066         Записывает в LocalRelativeLocation.X значение CheckRelativeLocationX
2067         Записывает в LocalRelativeLocation.Y значение CheckRelativeLocationY
2068         Вызывает SetRelativeLocation_Direct(LocalRelativeLocation)
2072     Объявляет — UWorld* World = GetWorld();
2073     Если (World && World->IsGameWorld())
2075       Вызывает SpeculativelyLoadAsyncDDCCollsionData()
2079   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2081     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!RenderComponentRef && RenderComponent_DEPRECATED.IsValid())
2084     Записывает в RenderComponentRef значение RenderComponent_DEPRECATED.Get()
2085     Записывает в RenderComponent_DEPRECATED значение nullptr
2087     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1451975"></a>

## ULandscapeHeightfieldCollisionComponent::PreSave

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2093 · function

```
void ULandscapeHeightfieldCollisionComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 2093–2119

```
2095 Вызывает Super::PreSave(ObjectSaveContext)
2097 Если (!ObjectSaveContext.IsProceduralSave())
2099   Ветка препроцессора — #if WITH_EDITOR
2100     Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
2101     Объявляет — ULandscapeComponent* RenderComponent = GetRenderComponent();
2103     Если (Proxy && Proxy->bBakeMaterialPositionOffsetIntoCollision)
2105       Если (!RenderComponent->GrassData->HasData() || RenderComponent->IsGrassMapOutdated())
2107         Если (!RenderComponent->CanRenderGrassMap())
2109           Вызывает RenderComponent->GetMaterialInstance(0, false)->GetMaterialResource(GetFeatureLevelShaderPlatform_Checked(GetWorld()->GetFeatureLevel()))->FinishCompilation()
2112         Объявляет — ULandscapeSubsystem* LandscapeSubsystem = GetWorld()->GetSubsystem<ULandscapeSubsystem>();
2113         Объявляет — TArray<TObjectPtr<ULandscapeComponent>> Components = { RenderComponent };
2114         Вызывает LandscapeSubsystem->GetGrassMapBuilder()->BuildGrassMapsNowForComponents(Components, /* SlowTask= */ nullptr, /* bMarkDirty= */ false)
```

<a id="sym-1451976"></a>

## ULandscapeHeightfieldCollisionComponent::NeedsLoadForClient

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2122 · function

```
bool ULandscapeHeightfieldCollisionComponent::NeedsLoadForClient() const
```

AST · строки 2122–2135

```
2124 Если (IsTemplate())
2126   Возвращает true
2128 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
2129 Если (ensure(Proxy))
2131   Объявляет — bool bStrip = Proxy->bStripPhysicsWhenCookedClient && CVarAllowPhysicsStripping->GetBool();
2132   Возвращает !bStrip
2134 Возвращает true
```

<a id="sym-1451977"></a>

## ULandscapeHeightfieldCollisionComponent::NeedsLoadForServer

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2137 · function

```
bool ULandscapeHeightfieldCollisionComponent::NeedsLoadForServer() const
```

AST · строки 2137–2150

```
2139 Если (IsTemplate())
2141   Возвращает true
2143 Объявляет — ALandscapeProxy* Proxy = GetLandscapeProxy();
2144 Если (ensure(Proxy))
2146   Объявляет — bool bStrip = Proxy->bStripPhysicsWhenCookedServer && CVarAllowPhysicsStripping->GetBool();
2147   Возвращает !bStrip
2149 Возвращает true
```

<a id="sym-1451978"></a>

## ULandscapeInfo::UpdateAllAddCollisions

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2152 · function

```
void ULandscapeInfo::UpdateAllAddCollisions()
```

AST · строки 2152–2193

```
2154 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeInfo::UpdateAllAddCollisions)
2155 Вызывает XYtoAddCollisionMap.Reset()
2158 Если (GetLandscapeProxy())
2160   Цикл — for (auto It = XYtoComponentMap.CreateIterator(); It; ++It)
2162     Объявляет — const ULandscapeComponent* const Component = It.Value();
2163     Если (ensure(Component))
2165       Объявляет — const FIntPoint ComponentBase = Component->GetSectionBase() / ComponentSizeQuads;
2167       Объявляет — const FIntPoint NeighborsKeys[8] = { ComponentBase + FIntPoint(-1, -1), ComponentBase + FIntPoint(+0, -1), ComponentBase + FIntPoint(+1, -1), ComponentBase + FIntPoint(-1, +0), ComponentBase + FIntPoint(+1, +0), ComponentBase + FIntPoint(-1, +1), ComponentBase + FIntPoint(+0, +1), ComponentBase + FIntPoint(+1, +1) };
2180       Цикл — for (int32 i = 0; i < 8; ++i)
2182         Объявляет — ULandscapeComponent* NeighborComponent = XYtoComponentMap.FindRef(NeighborsKeys[i]);
2185         Если (!NeighborComponent || (NeighborComponent->GetCollisionComponent() == nullptr))
2187           Вызывает UpdateAddCollision(NeighborsKeys[i])
```

<a id="sym-1451979"></a>

## ULandscapeInfo::UpdateAddCollision

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2195 · function

```
void ULandscapeInfo::UpdateAddCollision(FIntPoint LandscapeKey)
```

AST · строки 2195–2350

```
2197 Объявляет — FLandscapeAddCollision& AddCollision = XYtoAddCollisionMap.FindOrAdd(LandscapeKey);
2203 Объявляет — FIntPoint NeighborsKeys[8] = { LandscapeKey + FIntPoint(-1, -1), LandscapeKey + FIntPoint(+0, -1), LandscapeKey + FIntPoint(+1, -1), LandscapeKey + FIntPoint(-1, +0), LandscapeKey + FIntPoint(+1, +0), LandscapeKey + FIntPoint(-1, +1), LandscapeKey + FIntPoint(+0, +1), LandscapeKey + FIntPoint(+1, +1) };
2217 Объявляет — ULandscapeHeightfieldCollisionComponent* NeighborCollisions[8];
2219 Цикл — for (int32 i = 0; i < 8; ++i)
2221   Объявляет — ULandscapeComponent* Comp = XYtoComponentMap.FindRef(NeighborsKeys[i]);
2222   Если (Comp)
2224     Объявляет — ULandscapeHeightfieldCollisionComponent* NeighborCollision = Comp->GetCollisionComponent();
2226     Если (NeighborCollision && !NeighborCollision->GetOutermost()->bIsCookedForEditor)
2228       Записывает в NeighborCollisions[i] значение NeighborCollision
2230     Иначе
2232       Записывает в NeighborCollisions[i] значение nullptr
2235   Иначе
2237     Записывает в NeighborCollisions[i] значение nullptr
2241 Объявляет — uint8 CornerSet = 0;
2242 Объявляет — uint16 HeightCorner[4];
2245 Если (NeighborCollisions[0])
2247   Если (uint16* Heights = (uint16*)NeighborCollisions[0]->CollisionHeightData.Lock(LOCK_READ_ONLY))
2249     Объявляет — int32 CollisionSizeVerts = NeighborCollisions[0]->CollisionSizeQuads + 1;
2250     Записывает в HeightCorner[0] значение Heights[CollisionSizeVerts - 1 + (CollisionSizeVerts - 1)*CollisionSizeVerts]
2251     Обновляет CornerSet операцией |= с 1
2253   Вызывает NeighborCollisions[0]->CollisionHeightData.Unlock()
2255 Если (NeighborCollisions[2])
2257   Если (uint16* Heights = (uint16*)NeighborCollisions[2]->CollisionHeightData.Lock(LOCK_READ_ONLY))
2259     Объявляет — int32 CollisionSizeVerts = NeighborCollisions[2]->CollisionSizeQuads + 1;
2260     Записывает в HeightCorner[1] значение Heights[(CollisionSizeVerts - 1)*CollisionSizeVerts]
2261     Обновляет CornerSet операцией |= с 1 << 1
2263   Вызывает NeighborCollisions[2]->CollisionHeightData.Unlock()
2265 Если (NeighborCollisions[5])
2267   Если (uint16* Heights = (uint16*)NeighborCollisions[5]->CollisionHeightData.Lock(LOCK_READ_ONLY))
2269     Объявляет — int32 CollisionSizeVerts = NeighborCollisions[5]->CollisionSizeQuads + 1;
2270     Записывает в HeightCorner[2] значение Heights[(CollisionSizeVerts - 1)]
2271     Обновляет CornerSet операцией |= с 1 << 2
2273   Вызывает NeighborCollisions[5]->CollisionHeightData.Unlock()
2275 Если (NeighborCollisions[7])
2277   Если (uint16* Heights = (uint16*)NeighborCollisions[7]->CollisionHeightData.Lock(LOCK_READ_ONLY))
2279     Объявляет — int32 CollisionSizeVerts = NeighborCollisions[7]->CollisionSizeQuads + 1;
2280     Записывает в HeightCorner[3] значение Heights[0]
2281     Обновляет CornerSet операцией |= с 1 << 3
2283   Вызывает NeighborCollisions[7]->CollisionHeightData.Unlock()
2287 Если (NeighborCollisions[1])
2289   Если (uint16* Heights = (uint16*)NeighborCollisions[1]->CollisionHeightData.Lock(LOCK_READ_ONLY))
2291     Объявляет — int32 CollisionSizeVerts = NeighborCollisions[1]->CollisionSizeQuads + 1;
2292     Записывает в HeightCorner[0] значение Heights[(CollisionSizeVerts - 1)*CollisionSizeVerts]
2293     Обновляет CornerSet операцией |= с 1
2294     Записывает в HeightCorner[1] значение Heights[CollisionSizeVerts - 1 + (CollisionSizeVerts - 1)*CollisionSizeVerts]
2295     Обновляет CornerSet операцией |= с 1 << 1
2297   Вызывает NeighborCollisions[1]->CollisionHeightData.Unlock()
2299 Если (NeighborCollisions[3])
2301   Если (uint16* Heights = (uint16*)NeighborCollisions[3]->CollisionHeightData.Lock(LOCK_READ_ONLY))
2303     Объявляет — int32 CollisionSizeVerts = NeighborCollisions[3]->CollisionSizeQuads + 1;
2304     Записывает в HeightCorner[0] значение Heights[(CollisionSizeVerts - 1)]
2305     Обновляет CornerSet операцией |= с 1
2306     Записывает в HeightCorner[2] значение Heights[CollisionSizeVerts - 1 + (CollisionSizeVerts - 1)*CollisionSizeVerts]
2307     Обновляет CornerSet операцией |= с 1 << 2
2309   Вызывает NeighborCollisions[3]->CollisionHeightData.Unlock()
2311 Если (NeighborCollisions[4])
2313   Если (uint16* Heights = (uint16*)NeighborCollisions[4]->CollisionHeightData.Lock(LOCK_READ_ONLY))
2315     Объявляет — int32 CollisionSizeVerts = NeighborCollisions[4]->CollisionSizeQuads + 1;
2316     Записывает в HeightCorner[1] значение Heights[0]
2317     Обновляет CornerSet операцией |= с 1 << 1
2318     Записывает в HeightCorner[3] значение Heights[(CollisionSizeVerts - 1)*CollisionSizeVerts]
2319     Обновляет CornerSet операцией |= с 1 << 3
2321   Вызывает NeighborCollisions[4]->CollisionHeightData.Unlock()
2323 Если (NeighborCollisions[6])
2325   Если (uint16* Heights = (uint16*)NeighborCollisions[6]->CollisionHeightData.Lock(LOCK_READ_ONLY))
2327     Объявляет — int32 CollisionSizeVerts = NeighborCollisions[6]->CollisionSizeQuads + 1;
2328     Записывает в HeightCorner[2] значение Heights[0]
2329     Обновляет CornerSet операцией |= с 1 << 2
2330     Записывает в HeightCorner[3] значение Heights[(CollisionSizeVerts - 1)]
2331     Обновляет CornerSet операцией |= с 1 << 3
2333   Вызывает NeighborCollisions[6]->CollisionHeightData.Unlock()
2339 Вызывает FillCornerValues(CornerSet, HeightCorner)
2342 Объявляет — FIntPoint SectionBase = LandscapeKey * ComponentSizeQuads;
2345 Объявляет — FTransform LtoW = GetLandscapeProxy()->LandscapeActorToWorld();
2346 Записывает в AddCollision.Corners[0] значение LtoW.TransformPosition(FVector(SectionBase.X , SectionBase.Y , LandscapeDataAccess::GetLocalHeight(HeightCorner[0])))
2347 Записывает в AddCollision.Corners[1] значение LtoW.TransformPosition(FVector(SectionBase.X + ComponentSizeQuads, SectionBase.Y , LandscapeDataAccess::GetLocalHeight(HeightCorner[1])))
2348 Записывает в AddCollision.Corners[2] значение LtoW.TransformPosition(FVector(SectionBase.X , SectionBase.Y + ComponentSizeQuads, LandscapeDataAccess::GetLocalHeight(HeightCorner[2])))
2349 Записывает в AddCollision.Corners[3] значение LtoW.TransformPosition(FVector(SectionBase.X + ComponentSizeQuads, SectionBase.Y + ComponentSizeQuads, LandscapeDataAccess::GetLocalHeight(HeightCorner[3])))
```

<a id="sym-1451980"></a>

## ULandscapeHeightfieldCollisionComponent::ExportCustomProperties

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2352 · function

```
void ULandscapeHeightfieldCollisionComponent::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

AST · строки 2352–2392

```
2354 Если (HasAnyFlags(RF_ClassDefaultObject))
2356   Завершает вызов без значения
2359 Объявляет — int32 CollisionSizeVerts = CollisionSizeQuads + 1;
2360 Объявляет — int32 SimpleCollisionSizeVerts = SimpleCollisionSizeQuads > 0 ? SimpleCollisionSizeQuads + 1 : 0;
2361 Объявляет — int32 NumHeights = FMath::Square(CollisionSizeVerts) + FMath::Square(SimpleCollisionSizeVerts);
2362 Вызывает checkf(CollisionHeightData.GetElementCount() == FMath::Square(CollisionSizeVerts) + FMath::Square(SimpleCollisionSizeVerts), TEXT("Invalid collision height data element count : %lld found while there should be (%d samples + %d simple samples)"), CollisionHeightData.GetElementCount(), FMath::Square(CollisionSizeVerts), FMath::Square(SimpleCollisionSizeVerts))
2365 Объявляет — uint16* Heights = (uint16*)CollisionHeightData.Lock(LOCK_READ_ONLY);
2367 Вызывает Out.Logf(TEXT("%sCustomProperties CollisionHeightData "), FCString::Spc(Indent))
2368 Цикл — for (int32 i = 0; i < NumHeights; i++)
2370   Вызывает Out.Logf(TEXT("%d "), Heights[i])
2373 Вызывает CollisionHeightData.Unlock()
2374 Вызывает Out.Logf(TEXT("\r\n"))
2376 Объявляет — const int32 NumDominantLayerSamples = static_cast<int32>(DominantLayerData.GetElementCount());
2377 Вызывает check(NumDominantLayerSamples == 0 || NumDominantLayerSamples == NumHeights)
2379 Если (NumDominantLayerSamples > 0)
2381   Объявляет — const uint8* DominantLayerSamples = (uint8*)DominantLayerData.Lock(LOCK_READ_ONLY);
2383   Вызывает Out.Logf(TEXT("%sCustomProperties DominantLayerData "), FCString::Spc(Indent))
2384   Цикл — for (int32 i = 0; i < NumDominantLayerSamples; i++)
2386     Вызывает Out.Logf(TEXT("%02x"), DominantLayerSamples[i])
2389   Вызывает DominantLayerData.Unlock()
2390   Вызывает Out.Logf(TEXT("\r\n"))
```

<a id="sym-1451981"></a>

## ULandscapeHeightfieldCollisionComponent::ImportCustomProperties

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2394 · function

```
void ULandscapeHeightfieldCollisionComponent::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

AST · строки 2394–2471

```
2396 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeHeightfieldCollisionComponent::ImportCustomProperties)
2398 Если (FParse::Command(&SourceText, TEXT("CollisionHeightData")))
2400   Объявляет — int32 CollisionSizeVerts = CollisionSizeQuads + 1;
2401   Объявляет — int32 SimpleCollisionSizeVerts = SimpleCollisionSizeQuads > 0 ? SimpleCollisionSizeQuads + 1 : 0;
2402   Объявляет — int32 NumHeights = FMath::Square(CollisionSizeVerts) + FMath::Square(SimpleCollisionSizeVerts);
2404   Вызывает CollisionHeightData.Lock(LOCK_READ_WRITE)
2405   Объявляет — uint16* Heights = (uint16*)CollisionHeightData.Realloc(NumHeights);
2406   Вызывает FMemory::Memzero(Heights, sizeof(uint16)*NumHeights)
2409   Объявляет — auto TCharToDigit = [](TCHAR InTChar) { return static_cast<uint32>(InTChar - TEXT('0')); };
2411   Вызывает FParse::Next(&SourceText)
2412   Объявляет — uint64 NumTokensParsed = 0;
2413   Объявляет — int32 Index = 0;
2414   Цикл с условием — while (FChar::IsDigit(*SourceText))
2416     Если (Index < NumHeights)
2418       Объявляет — uint32 Value = 0;
2420       Цикл с условием — while (FChar::IsDigit(*SourceText))
2422         Записывает в Value значение Value * 10 + TCharToDigit(*SourceText++)
2424       Записывает в Heights[Index++] значение static_cast<uint16>(Value)
2426     Иначе
2429       Цикл с условием — while (FChar::IsDigit(*SourceText))
2431         Операция — ++SourceText
2434     Операция — ++NumTokensParsed
2435     Вызывает FParse::Next(&SourceText)
2438   Вызывает CollisionHeightData.Unlock()
2440   Если (NumTokensParsed != NumHeights)
2442     Вызывает Warn->Log(*FText::Format(NSLOCTEXT("Core", "Importing_HeightfieldCollision_SyntaxError", "Syntax Error : num tokens: {0} vs. num height: {1}"), { NumTokensParsed, NumHeights }).ToString())
2445 Иначе
2445   Если (FParse::Command(&SourceText, TEXT("DominantLayerData")))
2447     Объявляет — int32 NumDominantLayerSamples = FMath::Square(CollisionSizeQuads + 1);
2449     Вызывает DominantLayerData.Lock(LOCK_READ_WRITE)
2450     Объявляет — uint8* DominantLayerSamples = (uint8*)DominantLayerData.Realloc(NumDominantLayerSamples);
2451     Вызывает FMemory::Memzero(DominantLayerSamples, NumDominantLayerSamples)
2453     Вызывает FParse::Next(&SourceText)
2454     Объявляет — int32 i = 0;
2455     Цикл с условием — while (SourceText[0] && SourceText[1])
2457       Если (i < NumDominantLayerSamples)
2459         Записывает в DominantLayerSamples[i++] значение static_cast<uint8>(FParse::HexDigit(SourceText[0]) * 16 + FParse::HexDigit(SourceText[1]))
2461       Обновляет SourceText операцией += с 2
2464     Вызывает DominantLayerData.Unlock()
2466     Если (i != NumDominantLayerSamples)
2468       Вызывает Warn->Log(*NSLOCTEXT("Core", "SyntaxError", "Syntax Error").ToString())
```

<a id="sym-1451982"></a>

## ULandscapeHeightfieldCollisionComponent::ImportCustomProperties::__anon7b8e7d840b02

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2409 · function

```
ULandscapeHeightfieldCollisionComponent::ImportCustomProperties::__anon7b8e7d840b02(TCHAR InTChar)
```

Лямбда AST · строки 2409–2409

```
2409 Захват лямбды — []
2409 Возвращает static_cast<uint32>(InTChar - TEXT('0'))
```

<a id="sym-1451983"></a>

## ULandscapeHeightfieldCollisionComponent::GetLandscapeInfo

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2475 · function

```
ULandscapeInfo * ULandscapeHeightfieldCollisionComponent::GetLandscapeInfo() const
```

AST · строки 2475–2478

```
2477 Возвращает GetLandscapeProxy()->GetLandscapeInfo()
```

<a id="sym-1451984"></a>

## ULandscapeHeightfieldCollisionComponent::GetLandscapeProxy

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2480 · function

```
ALandscapeProxy * ULandscapeHeightfieldCollisionComponent::GetLandscapeProxy() const
```

AST · строки 2480–2483

```
2482 Возвращает CastChecked<ALandscapeProxy>(GetOuter())
```

<a id="sym-1451985"></a>

## ULandscapeHeightfieldCollisionComponent::GetSectionBase

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2485 · function

```
FIntPoint ULandscapeHeightfieldCollisionComponent::GetSectionBase() const
```

Возвращает результат FIntPoint с аргументами SectionBaseX, SectionBaseY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2485–2488

```
2487 Возвращает FIntPoint(SectionBaseX, SectionBaseY)
```

<a id="sym-1451986"></a>

## ULandscapeHeightfieldCollisionComponent::SetSectionBase

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2490 · function

```
void ULandscapeHeightfieldCollisionComponent::SetSectionBase(FIntPoint InSectionBase)
```

AST · строки 2490–2494

```
2492 Записывает в SectionBaseX значение InSectionBase.X
2493 Записывает в SectionBaseY значение InSectionBase.Y
```

<a id="sym-1451987"></a>

## ULandscapeHeightfieldCollisionComponent::ULandscapeHeightfieldCollisionComponent

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2496 · function

```
ULandscapeHeightfieldCollisionComponent::ULandscapeHeightfieldCollisionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2496–2513

```
2497 Инициализирует — : Super(ObjectInitializer)
2499 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
2500 Вызывает SetGenerateOverlapEvents(false)
2501 Записывает в CastShadow значение false
2502 Записывает в bUseAsOccluder значение true
2503 Записывает в bAllowCullDistanceVolume значение false
2504 Записывает в Mobility значение EComponentMobility::Static
2505 Записывает в bCanEverAffectNavigation значение true
2506 Записывает в bHasCustomNavigableGeometry значение EHasCustomNavigableGeometry::Yes
2508 Записывает в HeightfieldRowsCount значение -1
2509 Записывает в HeightfieldColumnsCount значение -1
2512 Вызывает SetNetAddressable()
```

<a id="sym-1451988"></a>

## ULandscapeHeightfieldCollisionComponent::ULandscapeHeightfieldCollisionComponent

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2515 · function

```
ULandscapeHeightfieldCollisionComponent::ULandscapeHeightfieldCollisionComponent(FVTableHelper & Helper)
```

AST · строки 2515–2519

```
2516 Инициализирует — : Super(Helper)
2517 Пустое тело функции.
```

<a id="sym-1451989"></a>

## ULandscapeHeightfieldCollisionComponent::~ULandscapeHeightfieldCollisionComponent

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2521 · prototype

```
ULandscapeHeightfieldCollisionComponent::~ULandscapeHeightfieldCollisionComponent()
```

Явное объявление · строки 2521–2521

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1451990"></a>

## ULandscapeHeightfieldCollisionComponent::GetRenderComponent

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2523 · function

```
ULandscapeComponent * ULandscapeHeightfieldCollisionComponent::GetRenderComponent() const
```

Возвращает результат RenderComponentRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2523–2526

```
2525 Возвращает RenderComponentRef.Get()
```

<a id="sym-1451991"></a>

## ULandscapeHeightfieldCollisionComponent::GetHeight

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2528 · function

```
TOptional<float> ULandscapeHeightfieldCollisionComponent::GetHeight(float X,float Y,EHeightfieldSource HeightFieldSource)
```

AST · строки 2528–2563

```
2530 Объявляет — TOptional<float> Height;
2531 Объявляет — const float ZScale = static_cast<float>(GetComponentTransform().GetScale3D().Z * LANDSCAPE_ZSCALE);
2533 Если (!IsValidRef(HeightfieldRef))
2535   Возвращает Height
2538 Объявляет — Chaos::FHeightField* HeightField = nullptr;
2540 Выбор ветви — switch(HeightFieldSource)
2542   Ветка EHeightfieldSource::None
2543     Выходит из ближайшего цикла или switch — break;
2544   Ветка EHeightfieldSource::Simple
2545     Записывает в HeightField значение HeightfieldRef->HeightfieldSimpleGeometry.GetReference()
2546     Выходит из ближайшего цикла или switch — break;
2547   Ветка EHeightfieldSource::Complex
2548     Записывает в HeightField значение HeightfieldRef->HeightfieldGeometry.GetReference()
2549     Выходит из ближайшего цикла или switch — break;
2550   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2551     Ветка EHeightfieldSource::Editor
2552       Записывает в HeightField значение HeightfieldRef->EditorHeightfieldGeometry.GetReference()
2553       Выходит из ближайшего цикла или switch — break;
2557 Если (HeightField)
2559   Записывает в Height значение static_cast<float>(HeightField->GetHeightAt({ X, Y }))
2562 Возвращает Height
```

<a id="sym-1451992"></a>

## ULandscapeHeightfieldCollisionComponent::GetPhysicalMaterial

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2565 · function

```
UPhysicalMaterial * ULandscapeHeightfieldCollisionComponent::GetPhysicalMaterial(float X,float Y,EHeightfieldSource HeightFieldSource)
```

AST · строки 2565–2607

```
2567 Объявляет — UPhysicalMaterial* PhysicalMaterial = nullptr;
2569 Если (!IsValidRef(HeightfieldRef))
2571   Возвращает PhysicalMaterial
2574 Объявляет — Chaos::FHeightField* HeightField = nullptr;
2576 Выбор ветви — switch (HeightFieldSource)
2578   Ветка EHeightfieldSource::None
2579     Выходит из ближайшего цикла или switch — break;
2580   Ветка EHeightfieldSource::Simple
2581     Записывает в HeightField значение HeightfieldRef->HeightfieldSimpleGeometry.GetReference()
2582     Выходит из ближайшего цикла или switch — break;
2583   Ветка EHeightfieldSource::Complex
2584     Записывает в HeightField значение HeightfieldRef->HeightfieldGeometry.GetReference()
2585     Выходит из ближайшего цикла или switch — break;
2586   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2587     Ветка EHeightfieldSource::Editor
2588       Записывает в HeightField значение HeightfieldRef->EditorHeightfieldGeometry.GetReference()
2589       Выходит из ближайшего цикла или switch — break;
2593 Если (HeightField)
2595   Объявляет — const uint8 MaterialIndex = HeightField->GetMaterialIndexAt({ X, Y });
2596   Если (MaterialIndex != TNumericLimits<uint8>::Max() && HeightfieldRef->UsedChaosMaterials.IsValidIndex(MaterialIndex))
2598     Объявляет — Chaos::FMaterialHandle MaterialHandle = HeightfieldRef->UsedChaosMaterials[MaterialIndex];
2599     Если (Chaos::FChaosPhysicsMaterial* ChaosMaterial = MaterialHandle.Get())
2601       Записывает в PhysicalMaterial значение FChaosUserData::Get<UPhysicalMaterial>(ChaosMaterial->UserData)
2606 Возвращает PhysicalMaterial
```

<a id="sym-1451993"></a>

## FHeightFieldAccessor::FHeightFieldAccessor

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2611 · function

```
FHeightFieldAccessor::FHeightFieldAccessor(const ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef & InGeometryRef)
```

AST · строки 2611–2616

```
2612 Инициализирует — : GeometryRef(InGeometryRef) , NumX(InGeometryRef.HeightfieldGeometry.IsValid() ? InGeometryRef.HeightfieldGeometry->GetNumCols() : 0) , NumY(InGeometryRef.HeightfieldGeometry.IsValid() ? InGeometryRef.HeightfieldGeometry->GetNumRows() : 0)
2615 Пустое тело функции.
```

<a id="sym-1451994"></a>

## FHeightFieldAccessor::GetUnscaledHeight

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2618 · function

```
float FHeightFieldAccessor::GetUnscaledHeight(int32 X,int32 Y) const
```

AST · строки 2618–2621

```
2620 Возвращает static_cast<float>(GeometryRef.HeightfieldGeometry->GetHeight(X, Y))
```

<a id="sym-1451995"></a>

## FHeightFieldAccessor::GetMaterialIndex

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2623 · function

```
uint8 FHeightFieldAccessor::GetMaterialIndex(int32 X,int32 Y) const
```

Возвращает результат GeometryRef.HeightfieldGeometry->GetMaterialIndex с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2623–2626

```
2625 Возвращает GeometryRef.HeightfieldGeometry->GetMaterialIndex(X, Y)
```

<a id="sym-1451996"></a>

## ULandscapeHeightfieldCollisionComponent::FillHeightTile

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2633 · function

```
bool ULandscapeHeightfieldCollisionComponent::FillHeightTile(TArrayView<float> Heights,int32 Offset,int32 Stride) const
```

AST · строки 2633–2666

```
2635 Если (!IsValidRef(HeightfieldRef))
2637   Возвращает false
2640 Объявляет — FHeightFieldAccessor Accessor(*HeightfieldRef.GetReference());
2642 Объявляет — const int32 LastTiledIndex = Offset + FMath::Max(0, Accessor.NumX - 1) + Stride * FMath::Max(0, Accessor.NumY - 1);
2643 Если (!Heights.IsValidIndex(LastTiledIndex))
2645   Возвращает false
2648 Объявляет — const FTransform& WorldTransform = GetComponentToWorld();
2649 Объявляет — const float ZScale = static_cast<float>(WorldTransform.GetScale3D().Z * LANDSCAPE_ZSCALE);
2652 Вызывает ParallelFor(Accessor.NumY, [&Heights, &Accessor, &WorldTransform, Offset, Stride, ZScale](int32 y) { for (int32 x = 0; x < Accessor.NumX; ++x) { const float CurrHeight = Accessor.GetUnscaledHeight(x, y); const float WorldHeight = static_cast<float>(WorldTransform.TransformPositionNoScale(FVector(0, 0, CurrHeight * ZScale)).Z); // write output const int32 WriteIndex = Offset + y * Stride + x; Heights[WriteIndex] = WorldHeight; } })
2665 Возвращает true
```

<a id="sym-1451997"></a>

## ULandscapeHeightfieldCollisionComponent::FillHeightTile::__anon7b8e7d840c02

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2653 · function

```
ULandscapeHeightfieldCollisionComponent::FillHeightTile::__anon7b8e7d840c02(int32 y)
```

Лямбда AST · строки 2653–2663

```
2652 Захват лямбды — [&Heights, &Accessor, &WorldTransform, Offset, Stride, ZScale]
2654 Цикл — for (int32 x = 0; x < Accessor.NumX; ++x)
2656   Объявляет — const float CurrHeight = Accessor.GetUnscaledHeight(x, y);
2657   Объявляет — const float WorldHeight = static_cast<float>(WorldTransform.TransformPositionNoScale(FVector(0, 0, CurrHeight * ZScale)).Z);
2660   Объявляет — const int32 WriteIndex = Offset + y * Stride + x;
2661   Записывает в Heights[WriteIndex] значение WorldHeight
```

<a id="sym-1451998"></a>

## ULandscapeHeightfieldCollisionComponent::FillMaterialIndexTile

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2668 · function

```
bool ULandscapeHeightfieldCollisionComponent::FillMaterialIndexTile(TArrayView<uint8> Materials,int32 Offset,int32 Stride) const
```

AST · строки 2668–2695

```
2670 Если (!IsValidRef(HeightfieldRef))
2672   Возвращает false
2675 Объявляет — FHeightFieldAccessor Accessor(*HeightfieldRef.GetReference());
2677 Объявляет — const int32 LastTiledIndex = Offset + FMath::Max(0, Accessor.NumX - 1) + Stride * FMath::Max(0, Accessor.NumY - 1);
2678 Если (!Materials.IsValidIndex(LastTiledIndex))
2680   Возвращает false
2684 Цикл — for (int32 y = 0; y < Accessor.NumY; ++y)
2686   Цикл — for (int32 x = 0; x < Accessor.NumX; ++x)
2689     Объявляет — const int32 WriteIndex = Offset + y * Stride + x;
2690     Записывает в Materials[WriteIndex] значение Accessor.GetMaterialIndex(x, y)
2694 Возвращает true
```

<a id="sym-1451999"></a>

## ULandscapeHeightfieldCollisionComponent::GetResourceSizeEx

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2697 · function

```
void ULandscapeHeightfieldCollisionComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 2697–2712

```
2699 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
2701 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(CookedCollisionData) + CookedCollisionData.GetAllocatedSize() + sizeof(HeightfieldRowsCount) + sizeof(HeightfieldColumnsCount))
2703 Если (IsValidRef(HeightfieldRef))
2705   Вызывает HeightfieldRef->GetResourceSizeEx(CumulativeResourceSize)
2709 Объявляет — FReadScopeLock Lock(CachedHeightFieldSamplesLock);
2710 Вызывает CachedHeightFieldSamples.GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1452000"></a>

## ALandscapeProxy::GetHeightAtLocation

Source/Runtime/Landscape/Private/LandscapeCollision.cpp, строка 2714 · function

```
TOptional<float> ALandscapeProxy::GetHeightAtLocation(FVector Location,EHeightfieldSource HeightFieldSource) const
```

AST · строки 2714–2733

```
2716 Объявляет — TOptional<float> Height;
2717 Если (ULandscapeInfo* Info = GetLandscapeInfo())
2719   Объявляет — const FVector ActorSpaceLocation = LandscapeActorToWorld().InverseTransformPosition(Location);
2720   Объявляет — const FIntPoint Key = FIntPoint(FMath::FloorToInt32(ActorSpaceLocation.X / ComponentSizeQuads), FMath::FloorToInt32(ActorSpaceLocation.Y / ComponentSizeQuads));
2721   Объявляет — ULandscapeHeightfieldCollisionComponent* Component = Info->XYtoCollisionComponentMap.FindRef(Key);
2722   Если (Component)
2724     Объявляет — const FVector ComponentSpaceLocation = Component->GetComponentToWorld().InverseTransformPosition(Location);
2725     Объявляет — const TOptional<float> LocalHeight = Component->GetHeight(static_cast<float>(ComponentSpaceLocation.X), static_cast<float>(ComponentSpaceLocation.Y), HeightFieldSource);
2726     Если (LocalHeight.IsSet())
2728       Записывает в Height значение static_cast<float>(Component->GetComponentToWorld().TransformPositionNoScale(FVector(0, 0, LocalHeight.GetValue())).Z)
2732 Возвращает Height
```


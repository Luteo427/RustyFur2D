# Записи 1450001–1451000

[По модулям](README.md) · [Предыдущий том](symbols-1450.md) · [Следующий том](symbols-1452.md)

<a id="sym-1450001"></a>

## ALandscape::GetEditLayersConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 462 · prototype

```
const TArray<const ULandscapeEditLayerBase * > ALandscape::GetEditLayersConst() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453044)

Комментарий исходника

```
ULandscapeEditLayerBase accessors : both const and non-const versions are provided because the landscape listens to data changes on the edit layer object
and can therefore react to any change
```

<a id="sym-1450002"></a>

## ALandscape::GetEditLayers

Source/Runtime/Landscape/Classes/Landscape.h, строка 463 · prototype

```
const TArray<ULandscapeEditLayerBase * > ALandscape::GetEditLayers() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453045)

<a id="sym-1450003"></a>

## ALandscape::GetEditLayerConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 464 · prototype

```
const ULandscapeEditLayerBase * ALandscape::GetEditLayerConst(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453046)

<a id="sym-1450004"></a>

## ALandscape::GetEditLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 465 · prototype

```
ULandscapeEditLayerBase * ALandscape::GetEditLayer(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453049)

<a id="sym-1450005"></a>

## ALandscape::GetEditLayerConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 466 · prototype

```
const ULandscapeEditLayerBase * ALandscape::GetEditLayerConst(const FGuid & InLayerGuid) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453047)

<a id="sym-1450006"></a>

## ALandscape::GetEditLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 467 · prototype

```
ULandscapeEditLayerBase * ALandscape::GetEditLayer(const FGuid & InLayerGuid) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453050)

<a id="sym-1450007"></a>

## ALandscape::GetEditLayerConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 468 · prototype

```
const ULandscapeEditLayerBase * ALandscape::GetEditLayerConst(const FName & InLayerName) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453048)

<a id="sym-1450008"></a>

## ALandscape::GetEditLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 469 · prototype

```
ULandscapeEditLayerBase * ALandscape::GetEditLayer(const FName & InLayerName) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453051)

<a id="sym-1450009"></a>

## ALandscape::FindEditLayerOfTypeConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 471 · prototype

```
const ULandscapeEditLayerBase * ALandscape::FindEditLayerOfTypeConst(const TSubclassOf<ULandscapeEditLayerBase> & InLayerClass) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453052)

<a id="sym-1450010"></a>

## ALandscape::FindEditLayerOfType

Source/Runtime/Landscape/Classes/Landscape.h, строка 472 · prototype

```
ULandscapeEditLayerBase * ALandscape::FindEditLayerOfType(const TSubclassOf<ULandscapeEditLayerBase> & InLayerClass) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453053)

<a id="sym-1450011"></a>

## ALandscape::GetEditLayersOfTypeConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 473 · prototype

```
TArray<const ULandscapeEditLayerBase * > ALandscape::GetEditLayersOfTypeConst(const TSubclassOf<ULandscapeEditLayerBase> & InLayerClass) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453054)

<a id="sym-1450012"></a>

## ALandscape::GetEditLayersOfType

Source/Runtime/Landscape/Classes/Landscape.h, строка 474 · prototype

```
TArray<ULandscapeEditLayerBase * > ALandscape::GetEditLayersOfType(const TSubclassOf<ULandscapeEditLayerBase> & InLayerClass) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453055)

<a id="sym-1450013"></a>

## ALandscape::ForEachLayerConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 484 · prototype

```
void ALandscape::ForEachLayerConst(TFunctionRef<bool (const FLandscapeLayer &)> Fn)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453058)

Комментарий исходника

```
Runs the given function on each edit layer, with the possibility of early exit
Most easily used with a lambda as follows:
ForEachLayerConst([](const FLandscapeLayer& InLayer) -> bool
{
    return continueLoop ? true : false;
});
```

<a id="sym-1450014"></a>

## ALandscape::ForEachEditLayerConst

Source/Runtime/Landscape/Classes/Landscape.h, строка 485 · prototype

```
void ALandscape::ForEachEditLayerConst(TFunctionRef<bool (const ULandscapeEditLayerBase *)> Fn)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453059)

<a id="sym-1450015"></a>

## ALandscape::GetUsedPaintLayers

Source/Runtime/Landscape/Classes/Landscape.h, строка 487 · prototype

```
void ALandscape::GetUsedPaintLayers(int32 InLayerIndex,TArray<ULandscapeLayerInfoObject * > & OutUsedLayerInfos) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453070)

<a id="sym-1450016"></a>

## ALandscape::GetUsedPaintLayers

Source/Runtime/Landscape/Classes/Landscape.h, строка 488 · prototype

```
void ALandscape::GetUsedPaintLayers(const FGuid & InLayerGuid,TArray<ULandscapeLayerInfoObject * > & OutUsedLayerInfos) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453071)

<a id="sym-1450017"></a>

## ALandscape::ClearPaintLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 489 · prototype

```
void ALandscape::ClearPaintLayer(int32 InLayerIndex,ULandscapeLayerInfoObject * InLayerInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453072)

<a id="sym-1450018"></a>

## ALandscape::ClearPaintLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 490 · prototype

```
void ALandscape::ClearPaintLayer(const FGuid & InLayerGuid,ULandscapeLayerInfoObject * InLayerInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453073)

<a id="sym-1450019"></a>

## ALandscape::ClearLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 494 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void ALandscape::ClearLayer(int32 InLayerIndex,TSet<TObjectPtr<ULandscapeComponent>> * InComponents=nullptr,ELandscapeClearMode InClearMode=ELandscapeClearMode::Clear_All)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453076)

<a id="sym-1450020"></a>

## ALandscape::ClearLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 496 · prototype

```
void ALandscape::ClearLayer(const FGuid & InLayerGuid,TSet<TObjectPtr<ULandscapeComponent>> * InComponents=nullptr,ELandscapeClearMode InClearMode=ELandscapeClearMode::Clear_All,bool bMarkPackageDirty=true)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453077)

<a id="sym-1450021"></a>

## ALandscape::ClearEditLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 499 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void ALandscape::ClearEditLayer(int32 InLayerIndex,TSet<TObjectPtr<ULandscapeComponent>> * InComponents=nullptr,ELandscapeToolTargetTypeFlags InClearMode=ELandscapeToolTargetTypeFlags::All)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453078)

<a id="sym-1450022"></a>

## ALandscape::ClearEditLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 500 · prototype

```
void ALandscape::ClearEditLayer(const FGuid & InLayerGuid,TSet<TObjectPtr<ULandscapeComponent>> * InComponents=nullptr,ELandscapeToolTargetTypeFlags InClearMode=ELandscapeToolTargetTypeFlags::All,bool bMarkPackageDirty=true)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453079)

<a id="sym-1450023"></a>

## ALandscape::DeleteLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 502 · prototype

```
bool ALandscape::DeleteLayer(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453067)

<a id="sym-1450024"></a>

## ALandscape::CollapseLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 503 · prototype

```
void ALandscape::CollapseLayer(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453069)

<a id="sym-1450025"></a>

## ALandscape::DeleteLayers

Source/Runtime/Landscape/Classes/Landscape.h, строка 505 · prototype

```
void ALandscape::DeleteLayers()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453065)

<a id="sym-1450026"></a>

## ALandscape::CollapseAllEditLayers

Source/Runtime/Landscape/Classes/Landscape.h, строка 506 · prototype

```
void ALandscape::CollapseAllEditLayers()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453066)

<a id="sym-1450027"></a>

## ALandscape::SetEditingLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 507 · prototype

```
void ALandscape::SetEditingLayer(const FGuid & InLayerGuid=FGuid ())
```

[Разбор связанной реализации](symbols-1454.md#sym-1453092)

<a id="sym-1450028"></a>

## ALandscape::SetGrassUpdateEnabled

Source/Runtime/Landscape/Classes/Landscape.h, строка 508 · prototype

```
void ALandscape::SetGrassUpdateEnabled(bool bInGrassUpdateEnabled)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453093)

<a id="sym-1450029"></a>

## ALandscape::GetEditingLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 509 · prototype

```
const FGuid & ALandscape::GetEditingLayer() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453094)

<a id="sym-1450030"></a>

## ALandscape::IsMaxLayersReached

Source/Runtime/Landscape/Classes/Landscape.h, строка 510 · prototype

```
bool ALandscape::IsMaxLayersReached() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453097)

<a id="sym-1450031"></a>

## ALandscape::ShowOnlySelectedLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 511 · prototype

```
void ALandscape::ShowOnlySelectedLayer(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453082)

<a id="sym-1450032"></a>

## ALandscape::ShowAllLayers

Source/Runtime/Landscape/Classes/Landscape.h, строка 512 · prototype

```
void ALandscape::ShowAllLayers()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453083)

<a id="sym-1450033"></a>

## ALandscape::UpdateLandscapeSplines

Source/Runtime/Landscape/Classes/Landscape.h, строка 514 · prototype

```
void ALandscape::UpdateLandscapeSplines(const FGuid & InLayerGuid=FGuid (),bool bInUpdateOnlySelected=false,bool bInForceUpdateAllCompoments=false)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453086)

<a id="sym-1450034"></a>

## ALandscape::UpdateAllLandscapeSplines

Source/Runtime/Landscape/Classes/Landscape.h, строка 515 · prototype

```
void ALandscape::UpdateAllLandscapeSplines(const FGuid & InLayerGuid=FGuid (),bool bInForceUpdateAllCompoments=false)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453087)

<a id="sym-1450035"></a>

## ALandscape::SetSelectedEditLayerIndex

Source/Runtime/Landscape/Classes/Landscape.h, строка 516 · prototype

```
void ALandscape::SetSelectedEditLayerIndex(const int32 InEditLayerIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453095)

<a id="sym-1450036"></a>

## ALandscape::GetSelectedEditLayerIndex

Source/Runtime/Landscape/Classes/Landscape.h, строка 517 · prototype

```
const int32 ALandscape::GetSelectedEditLayerIndex() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453096)

<a id="sym-1450037"></a>

## ALandscape::ReplaceLayerSubstractiveBlendStatus

Source/Runtime/Landscape/Classes/Landscape.h, строка 519 · prototype

```
void ALandscape::ReplaceLayerSubstractiveBlendStatus(ULandscapeLayerInfoObject * InFromLayerInfo,ULandscapeLayerInfoObject * InToLayerInfo,bool bInShouldDirtyPackage)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453109)

<a id="sym-1450038"></a>

## ALandscape::GetBrushLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 521 · prototype

```
int32 ALandscape::GetBrushLayer(const ALandscapeBlueprintBrushBase * InBrush) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453111)

<a id="sym-1450039"></a>

## ALandscape::AddBrushToLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 522 · prototype

```
void ALandscape::AddBrushToLayer(int32 InLayerIndex,class ALandscapeBlueprintBrushBase * InBrush)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453112)

<a id="sym-1450040"></a>

## ALandscape::RemoveBrush

Source/Runtime/Landscape/Classes/Landscape.h, строка 523 · prototype

```
void ALandscape::RemoveBrush(class ALandscapeBlueprintBrushBase * InBrush)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453113)

<a id="sym-1450041"></a>

## ALandscape::RemoveBrushFromLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 524 · prototype

```
void ALandscape::RemoveBrushFromLayer(int32 InLayerIndex,class ALandscapeBlueprintBrushBase * InBrush)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453114)

<a id="sym-1450042"></a>

## ALandscape::RemoveBrushFromLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 525 · prototype

```
void ALandscape::RemoveBrushFromLayer(int32 InLayerIndex,int32 InBrushIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453115)

<a id="sym-1450043"></a>

## ALandscape::GetBrushIndexForLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 526 · prototype

```
int32 ALandscape::GetBrushIndexForLayer(int32 InLayerIndex,class ALandscapeBlueprintBrushBase * InBrush)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453116)

<a id="sym-1450044"></a>

## ALandscape::ReorderLayerBrush

Source/Runtime/Landscape/Classes/Landscape.h, строка 527 · prototype

```
bool ALandscape::ReorderLayerBrush(int32 InLayerIndex,int32 InStartingLayerBrushIndex,int32 InDestinationLayerBrushIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453110)

<a id="sym-1450045"></a>

## ALandscape::GetBrushForLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 528 · prototype

```
class:ALandscapeBlueprintBrushBase * ALandscape::GetBrushForLayer(int32 InLayerIndex,int32 BrushIndex) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453120)

<a id="sym-1450046"></a>

## ALandscape::GetBrushesForLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 529 · prototype

```
TArray<class ALandscapeBlueprintBrushBase * > ALandscape::GetBrushesForLayer(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453121)

<a id="sym-1450047"></a>

## ALandscape::OnBlueprintBrushChanged

Source/Runtime/Landscape/Classes/Landscape.h, строка 530 · prototype

```
void ALandscape::OnBlueprintBrushChanged()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453117)

<a id="sym-1450048"></a>

## ALandscape::OnLayerInfoSplineFalloffModulationChanged

Source/Runtime/Landscape/Classes/Landscape.h, строка 531 · prototype

```
void ALandscape::OnLayerInfoSplineFalloffModulationChanged(const ULandscapeLayerInfoObject * InLayerInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453118)

<a id="sym-1450049"></a>

## ALandscape::OnPreSave

Source/Runtime/Landscape/Classes/Landscape.h, строка 532 · prototype

```
void ALandscape::OnPreSave()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453010)

<a id="sym-1450050"></a>

## ALandscape::ClearDirtyData

Source/Runtime/Landscape/Classes/Landscape.h, строка 534 · prototype

```
void ALandscape::ClearDirtyData(ULandscapeComponent * InLandscapeComponent)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452951)

<a id="sym-1450051"></a>

## ALandscape::ConvertNonEditLayerLandscape

Source/Runtime/Landscape/Classes/Landscape.h, строка 536 · prototype

```
void ALandscape::ConvertNonEditLayerLandscape()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452841)

<a id="sym-1450052"></a>

## ALandscape::ToggleCanHaveLayersContent

Source/Runtime/Landscape/Classes/Landscape.h, строка 538 · prototype

```
void ALandscape::ToggleCanHaveLayersContent()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452842)

<a id="sym-1450053"></a>

## ALandscape::ForceUpdateLayersContent

Source/Runtime/Landscape/Classes/Landscape.h, строка 539 · prototype

```
void ALandscape::ForceUpdateLayersContent()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453012)

<a id="sym-1450054"></a>

## ALandscape::ForceUpdateLayersContent

Source/Runtime/Landscape/Classes/Landscape.h, строка 541 · prototype

```
void ALandscape::ForceUpdateLayersContent(bool bIntermediateRender)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453013)

<a id="sym-1450055"></a>

## ALandscape::SelectiveRenderEditLayersHeightmaps

Source/Runtime/Landscape/Classes/Landscape.h, строка 543 · prototype

```
bool ALandscape::SelectiveRenderEditLayersHeightmaps(const FLandscapeEditLayerRenderHeightParams & InSelectiveRenderParams)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453001)

<a id="sym-1450056"></a>

## ALandscape::SelectiveRenderEditLayersWeightmaps

Source/Runtime/Landscape/Classes/Landscape.h, строка 544 · prototype

```
bool ALandscape::SelectiveRenderEditLayersWeightmaps(const FLandscapeEditLayerRenderWeightParams & InSelectiveRenderParams)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453002)

<a id="sym-1450057"></a>

## ALandscape::FlushLayerContentThisFrame

Source/Runtime/Landscape/Classes/Landscape.h, строка 546 · prototype

```
void ALandscape::FlushLayerContentThisFrame()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453011)

<a id="sym-1450058"></a>

## ALandscape::ForceLayersFullUpdate

Source/Runtime/Landscape/Classes/Landscape.h, строка 549 · prototype

```
void ALandscape::ForceLayersFullUpdate()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453014)

<a id="sym-1450059"></a>

## ALandscape::InitializeLandscapeLayersWeightmapUsage

Source/Runtime/Landscape/Classes/Landscape.h, строка 551 · prototype

```
void ALandscape::InitializeLandscapeLayersWeightmapUsage()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452853)

<a id="sym-1450060"></a>

## ALandscape::ComputeLandscapeLayerBrushInfo

Source/Runtime/Landscape/Classes/Landscape.h, строка 553 · prototype

```
bool ALandscape::ComputeLandscapeLayerBrushInfo(FTransform & OutLandscapeTransform,FIntPoint & OutLandscapeSize,FIntPoint & OutLandscapeRenderTargetSize)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452840)

<a id="sym-1450061"></a>

## ALandscape::UpdateProxyLayersWeightmapUsage

Source/Runtime/Landscape/Classes/Landscape.h, строка 554 · prototype

```
void ALandscape::UpdateProxyLayersWeightmapUsage()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452849)

<a id="sym-1450062"></a>

## ALandscape::ValidateProxyLayersWeightmapUsage

Source/Runtime/Landscape/Classes/Landscape.h, строка 555 · prototype

```
void ALandscape::ValidateProxyLayersWeightmapUsage() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452857)

<a id="sym-1450063"></a>

## ALandscape::SetUseGeneratedLandscapeSplineMeshesActors

Source/Runtime/Landscape/Classes/Landscape.h, строка 557 · prototype

```
void ALandscape::SetUseGeneratedLandscapeSplineMeshesActors(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451647)

<a id="sym-1450064"></a>

## ALandscape::GetUseGeneratedLandscapeSplineMeshesActors

Source/Runtime/Landscape/Classes/Landscape.h, строка 558 · prototype

```
bool ALandscape::GetUseGeneratedLandscapeSplineMeshesActors() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451648)

<a id="sym-1450065"></a>

## ALandscape::PrepareTextureResources

Source/Runtime/Landscape/Classes/Landscape.h, строка 559 · prototype

```
bool ALandscape::PrepareTextureResources(bool bInWaitForStreaming)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452869)

<a id="sym-1450066"></a>

## ALandscape::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Classes/Landscape.h, строка 567 · prototype

```
ALandscape::FRIEND_ENUM_CLASS_FLAGS(EPrepareTextureResourcesLimitedMode)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1450067"></a>

## ALandscape::PrepareTextureResourcesLimited

Source/Runtime/Landscape/Classes/Landscape.h, строка 568 · prototype

```
bool ALandscape::PrepareTextureResourcesLimited(EPrepareTextureResourcesLimitedMode Mode=EPrepareTextureResourcesLimitedMode::Default)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452868)

<a id="sym-1450068"></a>

## ALandscape::GetVisibilityLayerAllocationIndex

Source/Runtime/Landscape/Classes/Landscape.h, строка 570 · function

```
bool ALandscape::GetVisibilityLayerAllocationIndex() const
```

AST · строки 570–570

```
570 Возвращает 0
```

<a id="sym-1450069"></a>

## ALandscape::DeleteUnusedLayers

Source/Runtime/Landscape/Classes/Landscape.h, строка 572 · prototype

```
void ALandscape::DeleteUnusedLayers()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452874)

<a id="sym-1450070"></a>

## ALandscape::EnableNaniteSkirts

Source/Runtime/Landscape/Classes/Landscape.h, строка 574 · prototype

```
void ALandscape::EnableNaniteSkirts(bool bInEnable,float InSkirtDepth,bool bInShouldDirtyPackage)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451649)

<a id="sym-1450071"></a>

## ALandscape::SetNanitePositionPrecision

Source/Runtime/Landscape/Classes/Landscape.h, строка 577 · prototype

```
void ALandscape::SetNanitePositionPrecision(int32 InPrecision,bool bInShouldDirtyPackage)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452263)

Комментарий исходника

```
Set the target precision on nanite vertex position.  Precision is set to approximately (2^-InPrecision) in world units.
```

<a id="sym-1450072"></a>

## ALandscape::SetDisableRuntimeGrassMapGeneration

Source/Runtime/Landscape/Classes/Landscape.h, строка 579 · prototype

```
void ALandscape::SetDisableRuntimeGrassMapGeneration(bool bInDisableRuntimeGrassMapGeneration)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451650)

<a id="sym-1450073"></a>

## ALandscape::GenerateUniqueLayerName

Source/Runtime/Landscape/Classes/Landscape.h, строка 581 · prototype

```
FName ALandscape::GenerateUniqueLayerName(FName InName=NAME_None) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453106)

<a id="sym-1450074"></a>

## ALandscape::GetLayerInternal

Source/Runtime/Landscape/Classes/Landscape.h, строка 584 · prototype

```
FLandscapeLayer * ALandscape::GetLayerInternal(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453034)

<a id="sym-1450075"></a>

## ALandscape::OnLayerCreatedInternal

Source/Runtime/Landscape/Classes/Landscape.h, строка 585 · prototype

```
void ALandscape::OnLayerCreatedInternal(ULandscapeEditLayerBase * EditLayer)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453101)

<a id="sym-1450076"></a>

## ALandscape::GetEditLayerInternal

Source/Runtime/Landscape/Classes/Landscape.h, строка 586 · prototype

```
ULandscapeEditLayerBase * ALandscape::GetEditLayerInternal(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453035)

<a id="sym-1450077"></a>

## ALandscape::UpdateLayersContent

Source/Runtime/Landscape/Classes/Landscape.h, строка 588 · prototype

```
void ALandscape::UpdateLayersContent(bool bInWaitForStreaming,bool bInSkipMonitorLandscapeEdModeChanges,bool bFlushRender)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453003)

<a id="sym-1450078"></a>

## ALandscape::CanUpdateLayersContent

Source/Runtime/Landscape/Classes/Landscape.h, строка 589 · prototype

```
bool ALandscape::CanUpdateLayersContent() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1453000)

<a id="sym-1450079"></a>

## ALandscape::MonitorLandscapeEdModeChanges

Source/Runtime/Landscape/Classes/Landscape.h, строка 590 · prototype

```
void ALandscape::MonitorLandscapeEdModeChanges()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452994)

<a id="sym-1450080"></a>

## ALandscape::GetEditLayerRendererStates

Source/Runtime/Landscape/Classes/Landscape.h, строка 593 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRendererState> ALandscape::GetEditLayerRendererStates(const UE::Landscape::EditLayers::FMergeContext * InMergeContext)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452891)

Комментарий исходника

```
~ Begin UE::Landscape::EditLayers::IEditLayerRendererProvider implementation
```

<a id="sym-1450081"></a>

## ALandscape::GetEditLayerRendererStatesEnableOverride

Source/Runtime/Landscape/Classes/Landscape.h, строка 595 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRendererState> ALandscape::GetEditLayerRendererStatesEnableOverride(const UE::Landscape::EditLayers::FMergeContext * InMergeContext,const TBitArray<> & InLayerEnableOverride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452892)

Комментарий исходника

```
~ End UE::Landscape::EditLayers::IEditLayerRendererProvider implementation
```

<a id="sym-1450082"></a>

## ALandscape::PrepareEditLayersMergeRenderContext

Source/Runtime/Landscape/Classes/Landscape.h, строка 597 · prototype

```
UE::Landscape::EditLayers::FMergeRenderContext ALandscape::PrepareEditLayersMergeRenderContext(const UE::Landscape::EditLayers::FMergeContext & InMergeContext,const UE::Landscape::EditLayers::FMergeRenderParams & InParams)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452929)

<a id="sym-1450083"></a>

## ALandscape::RegenerateLayersHeightmaps

Source/Runtime/Landscape/Classes/Landscape.h, строка 599 · prototype

```
int32 ALandscape::RegenerateLayersHeightmaps(const FUpdateLayersContentContext & InUpdateLayersContentContext)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452948)

<a id="sym-1450084"></a>

## ALandscape::PerformLayersHeightmapsBatchedMerge

Source/Runtime/Landscape/Classes/Landscape.h, строка 600 · prototype

```
int32 ALandscape::PerformLayersHeightmapsBatchedMerge(const FUpdateLayersContentContext & InUpdateLayersContentContext,const FEditLayersHeightmapMergeParams & InMergeParams)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452937)

<a id="sym-1450085"></a>

## ALandscape::ResolveLayersHeightmapTexture

Source/Runtime/Landscape/Classes/Landscape.h, строка 601 · prototype

```
void ALandscape::ResolveLayersHeightmapTexture(const FTextureToComponentHelper & MapHelper,const TSet<UTexture2D * > & HeightmapsToResolve,TArray<FLandscapeEditLayerComponentReadbackResult> & InOutComponentReadbackResults)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 7346](symbols-1454.md#sym-1453003)

<a id="sym-1450086"></a>

## ALandscape::PerformSelectiveRenderEditLayersHeightmapsCPU

Source/Runtime/Landscape/Classes/Landscape.h, строка 603 · prototype

```
bool ALandscape::PerformSelectiveRenderEditLayersHeightmapsCPU(const FUpdateLayersContentContext & InUpdateLayersContentContext,const FLandscapeEditLayerRenderHeightParams & InSelectiveRenderParams)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452941)

<a id="sym-1450087"></a>

## ALandscape::PerformSelectiveRenderEditLayersHeightmapsRT

Source/Runtime/Landscape/Classes/Landscape.h, строка 604 · prototype

```
bool ALandscape::PerformSelectiveRenderEditLayersHeightmapsRT(const FUpdateLayersContentContext & InUpdateLayersContentContext,const FLandscapeEditLayerRenderHeightParams & InSelectiveRenderParams)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452945)

<a id="sym-1450088"></a>

## ALandscape::RegenerateLayersWeightmaps

Source/Runtime/Landscape/Classes/Landscape.h, строка 606 · prototype

```
int32 ALandscape::RegenerateLayersWeightmaps(FUpdateLayersContentContext & InUpdateLayersContentContext)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452972)

<a id="sym-1450089"></a>

## ALandscape::PerformLayersWeightmapsBatchedMerge

Source/Runtime/Landscape/Classes/Landscape.h, строка 607 · prototype

```
int32 ALandscape::PerformLayersWeightmapsBatchedMerge(FUpdateLayersContentContext & InUpdateLayersContentContext,const FEditLayersWeightmapMergeParams & InMergeParams)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452962)

<a id="sym-1450090"></a>

## ALandscape::PerformSelectiveRenderEditLayersWeightmapsCPU

Source/Runtime/Landscape/Classes/Landscape.h, строка 608 · prototype

```
bool ALandscape::PerformSelectiveRenderEditLayersWeightmapsCPU(FUpdateLayersContentContext & InUpdateLayersContentContext,const FLandscapeEditLayerRenderWeightParams & InSelectiveRenderParams)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452968)

<a id="sym-1450091"></a>

## ALandscape::ResolveLayersWeightmapTexture

Source/Runtime/Landscape/Classes/Landscape.h, строка 609 · prototype

```
void ALandscape::ResolveLayersWeightmapTexture(const FTextureToComponentHelper & MapHelper,const TSet<UTexture2D * > & WeightmapsToResolve,TArray<FLandscapeEditLayerComponentReadbackResult> & InOutComponentReadbackResults)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 7347](symbols-1454.md#sym-1453003)

<a id="sym-1450092"></a>

## ALandscape::ResolveLayersTexture

Source/Runtime/Landscape/Classes/Landscape.h, строка 611 · prototype

```
bool ALandscape::ResolveLayersTexture(FTextureToComponentHelper const & MapHelper,FLandscapeEditLayerReadback * InCPUReadBack,UTexture2D * InOutputTexture,TArray<FLandscapeEditLayerComponentReadbackResult> & InOutComponentReadbackResults,bool bIsWeightmap)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452956)

<a id="sym-1450093"></a>

## ALandscape::IsUpdateFlagEnabledForModes

Source/Runtime/Landscape/Classes/Landscape.h, строка 614 · prototype

```
bool ALandscape::IsUpdateFlagEnabledForModes(ELandscapeComponentUpdateFlag InFlag,uint32 InUpdateModes)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452987)

<a id="sym-1450094"></a>

## ALandscape::UpdateForChangedHeightmaps

Source/Runtime/Landscape/Classes/Landscape.h, строка 615 · prototype

```
void ALandscape::UpdateForChangedHeightmaps(const TArrayView<FLandscapeEditLayerComponentReadbackResult> & InComponentReadbackResults)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452949)

<a id="sym-1450095"></a>

## ALandscape::UpdateForChangedWeightmaps

Source/Runtime/Landscape/Classes/Landscape.h, строка 616 · prototype

```
void ALandscape::UpdateForChangedWeightmaps(const TArrayView<FLandscapeEditLayerComponentReadbackResult> & InComponentReadbackResults)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452973)

<a id="sym-1450096"></a>

## ALandscape::UpdateCollisionAndClients

Source/Runtime/Landscape/Classes/Landscape.h, строка 617 · prototype

```
uint32 ALandscape::UpdateCollisionAndClients(const TArrayView<FLandscapeEditLayerComponentReadbackResult> & Components)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453007)

<a id="sym-1450097"></a>

## ALandscape::UpdateAfterReadbackResolves

Source/Runtime/Landscape/Classes/Landscape.h, строка 618 · prototype

```
uint32 ALandscape::UpdateAfterReadbackResolves(const TArrayView<FLandscapeEditLayerComponentReadbackResult> & Components)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453008)

<a id="sym-1450098"></a>

## ALandscape::PrepareLayersTextureResources

Source/Runtime/Landscape/Classes/Landscape.h, строка 620 · prototype

```
bool ALandscape::PrepareLayersTextureResources(bool bInWaitForStreaming)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452877)

<a id="sym-1450099"></a>

## ALandscape::PrepareLayersTextureResources

Source/Runtime/Landscape/Classes/Landscape.h, строка 621 · prototype

```
bool ALandscape::PrepareLayersTextureResources(const TArray<FLandscapeLayer> & InLayers,bool bInWaitForStreaming)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452878)

<a id="sym-1450100"></a>

## ALandscape::PrepareLayersResources

Source/Runtime/Landscape/Classes/Landscape.h, строка 622 · prototype

```
bool ALandscape::PrepareLayersResources(EShaderPlatform InShaderPlatform,bool bInWaitForStreaming)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452880)

<a id="sym-1450101"></a>

## ALandscape::InvalidateRVTForTextures

Source/Runtime/Landscape/Classes/Landscape.h, строка 623 · prototype

```
void ALandscape::InvalidateRVTForTextures(const TSet<UTexture2D * > & InTextures)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452876)

<a id="sym-1450102"></a>

## ALandscape::UpdateLayersMaterialInstances

Source/Runtime/Landscape/Classes/Landscape.h, строка 625 · prototype

```
void ALandscape::UpdateLayersMaterialInstances(const TArray<ULandscapeComponent * > & InLandscapeComponents)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452977)

<a id="sym-1450103"></a>

## ALandscape::ReallocateLayersWeightmaps

Source/Runtime/Landscape/Classes/Landscape.h, строка 627 · prototype

```
void ALandscape::ReallocateLayersWeightmaps(FUpdateLayersContentContext & InUpdateLayersContentContext,const TMap<ULandscapeComponent *,TArray<ULandscapeLayerInfoObject * >> & InPerComponentAllocations,const TSet<ULandscapeComponent * > & InRestrictTextureSharingToComponents)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452958)

<a id="sym-1450104"></a>

## ALandscape::InitializeLayers

Source/Runtime/Landscape/Classes/Landscape.h, строка 630 · prototype

```
void ALandscape::InitializeLayers()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453009)

<a id="sym-1450105"></a>

## ALandscape::UpdateWeightDirtyData

Source/Runtime/Landscape/Classes/Landscape.h, строка 632 · prototype

```
void ALandscape::UpdateWeightDirtyData(ULandscapeComponent * InLandscapeComponent,UTexture2D const * InWeightmap,FColor const * InOldData,FColor const * InNewData,uint8 InChannel)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452952)

<a id="sym-1450106"></a>

## ALandscape::OnDirtyWeightmap

Source/Runtime/Landscape/Classes/Landscape.h, строка 633 · prototype

```
void ALandscape::OnDirtyWeightmap(FTextureToComponentHelper const & MapHelper,UTexture2D const * InWeightmap,FColor const * InOldData,FColor const * InNewData,int32 InMipLevel,uint8 ChangedChannelsMask)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452953)

<a id="sym-1450107"></a>

## ALandscape::UpdateHeightDirtyData

Source/Runtime/Landscape/Classes/Landscape.h, строка 634 · prototype

```
void ALandscape::UpdateHeightDirtyData(ULandscapeComponent * InLandscapeComponent,UTexture2D const * InHeightmap,FColor const * InOldData,FColor const * InNewData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452954)

<a id="sym-1450108"></a>

## ALandscape::OnDirtyHeightmap

Source/Runtime/Landscape/Classes/Landscape.h, строка 635 · prototype

```
void ALandscape::OnDirtyHeightmap(FTextureToComponentHelper const & MapHelper,UTexture2D const * InWeightmap,FColor const * InOldData,FColor const * InNewData,int32 InMipLevel)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452955)

<a id="sym-1450109"></a>

## ALandscape::IsMaterialResourceCompiled

Source/Runtime/Landscape/Classes/Landscape.h, строка 637 · prototype

```
bool ALandscape::IsMaterialResourceCompiled(FMaterialResource * InMaterialResource,bool bInWaitForCompilation)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452839)

<a id="sym-1450110"></a>

## ALandscape::OnEditLayerDataChanged

Source/Runtime/Landscape/Classes/Landscape.h, строка 639 · prototype

```
void ALandscape::OnEditLayerDataChanged(const FOnLandscapeEditLayerDataChangedParams & InParams)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453033)

<a id="sym-1450111"></a>

## ALandscape::MarkAllLandscapeRenderStateDirty

Source/Runtime/Landscape/Classes/Landscape.h, строка 643 · prototype

```
void ALandscape::MarkAllLandscapeRenderStateDirty()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451529)

<a id="sym-1450112"></a>

## ALandscape::RenderMergedTextureInternal

Source/Runtime/Landscape/Classes/Landscape.h, строка 644 · prototype

```
bool ALandscape::RenderMergedTextureInternal(const FTransform & InRenderAreaWorldTransform,const FBox2D & InRenderAreaExtents,const TArray<FName> & InWeightmapLayerNames,UTextureRenderTarget * OutRenderTarget)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451640)

<a id="sym-1450113"></a>

## ALandscape::DECLARE_EVENT

Source/Runtime/Landscape/Classes/Landscape.h, строка 671 · prototype

```
ALandscape::DECLARE_EVENT(ALandscape,FLandscapeBlueprintBrushChangedDelegate)
```

Явное объявление · строки 671–671

```
Объявляет событие. Аргументы объявления — (ALandscape,FLandscapeBlueprintBrushChangedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1450114"></a>

## ALandscape::OnBlueprintBrushChangedDelegate

Source/Runtime/Landscape/Classes/Landscape.h, строка 672 · function

```
FLandscapeBlueprintBrushChangedDelegate & ALandscape::OnBlueprintBrushChangedDelegate()
```

Границы Ctags · строки 672–672

```
672 Возвращает LandscapeBlueprintBrushChangedDelegate
```

<a id="sym-1450115"></a>

## ALandscape::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Landscape/Classes/Landscape.h, строка 675 · prototype

```
ALandscape::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEditLayersMergedDelegate,const FOnLandscapeEditLayersMergedParams &)
```

Явное объявление · строки 675–675

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditLayersMergedDelegate,const FOnLandscapeEditLayersMergedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1450116"></a>

## ALandscape::OnEditLayersMerged

Source/Runtime/Landscape/Classes/Landscape.h, строка 676 · function

```
FOnEditLayersMergedDelegate::RegistrationType & ALandscape::OnEditLayersMerged() const
```

Границы Ctags · строки 676–676

```
676 Возвращает OnEditLayersMergedDelegate
```

<a id="sym-1450117"></a>

## ALandscape::FLandscapeEdModeInfo::FLandscapeEdModeInfo

Source/Runtime/Landscape/Classes/Landscape.h, строка 738 · prototype

```
ALandscape::FLandscapeEdModeInfo::FLandscapeEdModeInfo()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451516)

<a id="sym-1450118"></a>

## ALandscape::FWaitingForResourcesNotificationHelper::Notify

Source/Runtime/Landscape/Classes/Landscape.h, строка 768 · prototype

```
void ALandscape::FWaitingForResourcesNotificationHelper::Notify(ALandscape * InLandscape,class FLandscapeNotificationManager * InNotificationManager,ELandscapeNotificationType InNotificationType,const FText & InNotificationText)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452998)

<a id="sym-1450119"></a>

## ALandscape::FWaitingForResourcesNotificationHelper::Reset

Source/Runtime/Landscape/Classes/Landscape.h, строка 769 · prototype

```
void ALandscape::FWaitingForResourcesNotificationHelper::Reset()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452999)

<a id="sym-1450120"></a>

## FScopedSetLandscapeEditingLayer::FScopedSetLandscapeEditingLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 796 · prototype

```
FScopedSetLandscapeEditingLayer::FScopedSetLandscapeEditingLayer(ALandscape * InLandscape,const FGuid & InLayerGUID,TFunction<void ()> InCompletionCallback=TFunction<void ()> ())
```

[Разбор связанной реализации](symbols-1454.md#sym-1453090)

<a id="sym-1450121"></a>

## FScopedSetLandscapeEditingLayer::~FScopedSetLandscapeEditingLayer

Source/Runtime/Landscape/Classes/Landscape.h, строка 797 · prototype

```
FScopedSetLandscapeEditingLayer::~FScopedSetLandscapeEditingLayer()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453091)

<a id="sym-1450122"></a>

## FLandscapeEditToolRenderData::FLandscapeEditToolRenderData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 69 · function

```
FLandscapeEditToolRenderData::FLandscapeEditToolRenderData()
```

AST · строки 69–79

```
70 Инициализирует — : ToolMaterial(NULL), GizmoMaterial(NULL), SelectedType(ST_NONE), DebugChannelR(INDEX_NONE), DebugChannelG(INDEX_NONE), DebugChannelB(INDEX_NONE), DataTexture(NULL), LayerContributionTexture(NULL), DirtyTexture(NULL)
79 Пустое тело функции.
```

<a id="sym-1450123"></a>

## FLandscapeEditToolRenderData::UpdateDebugColorMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 112 · prototype

```
void FLandscapeEditToolRenderData::UpdateDebugColorMaterial(const ULandscapeComponent * const Component)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452006)

<a id="sym-1450124"></a>

## FLandscapeEditToolRenderData::UpdateSelectionMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 113 · prototype

```
void FLandscapeEditToolRenderData::UpdateSelectionMaterial(int32 InSelectedType,const ULandscapeComponent * const Component)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452007)

<a id="sym-1450125"></a>

## FLandscapeVertexRef::FLandscapeVertexRef

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 120 · function

```
FLandscapeVertexRef::FLandscapeVertexRef(int16 InX,int16 InY,int8 InSubX,int8 InSubY)
```

AST · строки 120–125

```
121 Инициализирует — : X(InX) , Y(InY) , SubX(InSubX) , SubY(InSubY)
125 Пустое тело функции.
```

<a id="sym-1450126"></a>

## FLandscapeVertexRef::GetVertexIndex

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 133 · function

```
int32 FLandscapeVertexRef::GetVertexIndex(FLandscapeVertexRef Vert,int32 SubsectionCount,int32 SubsectionVerts)
```

AST · строки 133–136

```
135 Возвращает (Vert.SubY * SubsectionVerts + Vert.Y) * SubsectionVerts * SubsectionCount + Vert.SubX * SubsectionVerts + Vert.X
```

<a id="sym-1450127"></a>

## FWeightmapLayerAllocationInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 143 · prototype

```
FWeightmapLayerAllocationInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450128"></a>

## FWeightmapLayerAllocationInfo::FWeightmapLayerAllocationInfo

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 154 · function

```
FWeightmapLayerAllocationInfo::FWeightmapLayerAllocationInfo()
```

AST · строки 154–159

```
155 Инициализирует — : LayerInfo(nullptr) , WeightmapTextureIndex(0) , WeightmapTextureChannel(0)
158 Пустое тело функции.
```

<a id="sym-1450129"></a>

## FWeightmapLayerAllocationInfo::FWeightmapLayerAllocationInfo

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 162 · function

```
FWeightmapLayerAllocationInfo::FWeightmapLayerAllocationInfo(ULandscapeLayerInfoObject * InLayerInfo)
```

AST · строки 162–167

```
163 Инициализирует — : LayerInfo(InLayerInfo) , WeightmapTextureIndex(255) // Indicates an invalid allocation , WeightmapTextureChannel(255)
166 Пустое тело функции.
```

<a id="sym-1450130"></a>

## FWeightmapLayerAllocationInfo::operator ==

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 169 · function

```
bool FWeightmapLayerAllocationInfo::operator ==(const FWeightmapLayerAllocationInfo & RHS) const
```

AST · строки 169–174

```
171 Возвращает (LayerInfo == RHS.LayerInfo) && (WeightmapTextureIndex == RHS.WeightmapTextureIndex) && (WeightmapTextureChannel == RHS.WeightmapTextureChannel)
```

<a id="sym-1450131"></a>

## FWeightmapLayerAllocationInfo::GetLayerName

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 176 · prototype

```
FName FWeightmapLayerAllocationInfo::GetLayerName() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452003)

<a id="sym-1450132"></a>

## FWeightmapLayerAllocationInfo::GetHash

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 178 · prototype

```
uint32 FWeightmapLayerAllocationInfo::GetHash() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452004)

<a id="sym-1450133"></a>

## FWeightmapLayerAllocationInfo::Free

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 180 · function

```
void FWeightmapLayerAllocationInfo::Free()
```

AST · строки 180–184

```
182 Записывает в WeightmapTextureChannel значение 255
183 Записывает в WeightmapTextureIndex значение 255
```

<a id="sym-1450134"></a>

## FWeightmapLayerAllocationInfo::IsAllocated

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 186 · function

```
bool FWeightmapLayerAllocationInfo::IsAllocated() const
```

AST · строки 186–186

```
186 Возвращает (WeightmapTextureChannel != 255 && WeightmapTextureIndex != 255)
```

<a id="sym-1450135"></a>

## GetTypeHash

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 189 · function

```
uint32 GetTypeHash(const FWeightmapLayerAllocationInfo & InAllocInfo)
```

Возвращает результат InAllocInfo.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает InAllocInfo.GetHash()
```

<a id="sym-1450136"></a>

## IBuffer2DView::CopyTo

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 198 · prototype

```
void IBuffer2DView::CopyTo(T * Dest,int32 Count) const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1450137"></a>

## IBuffer2DView::CopyToAndCalcIsAllZero

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 201 · prototype

```
bool IBuffer2DView::CopyToAndCalcIsAllZero(T * Dest,int32 Count) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1450138"></a>

## IBuffer2DView::Num

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 204 · prototype

```
int32 IBuffer2DView::Num() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1450139"></a>

## FLandscapeComponentGrassData::FLandscapeComponentGrassData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 240 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLandscapeComponentGrassData::FLandscapeComponentGrassData()
```

Явное объявление · строки 240–240

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1450140"></a>

## FLandscapeComponentGrassData::FLandscapeComponentGrassData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 241 · prototype

```
FLandscapeComponentGrassData::FLandscapeComponentGrassData(ULandscapeComponent * Component)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453284)

<a id="sym-1450141"></a>

## FLandscapeComponentGrassData::~FLandscapeComponentGrassData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 242 · prototype

```
FLandscapeComponentGrassData::~FLandscapeComponentGrassData()
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1450142"></a>

## FLandscapeComponentGrassData::FLandscapeComponentGrassData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 243 · prototype

```
FLandscapeComponentGrassData::FLandscapeComponentGrassData(const FLandscapeComponentGrassData &)
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1450143"></a>

## FLandscapeComponentGrassData::FLandscapeComponentGrassData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 244 · prototype

```
FLandscapeComponentGrassData::FLandscapeComponentGrassData(FLandscapeComponentGrassData &&)
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1450144"></a>

## FLandscapeComponentGrassData::operator =

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 245 · prototype

```
FLandscapeComponentGrassData & FLandscapeComponentGrassData::operator =(const FLandscapeComponentGrassData &)
```

Явное объявление · строки 245–245

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1450145"></a>

## FLandscapeComponentGrassData::operator =

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 246 · prototype

```
FLandscapeComponentGrassData & FLandscapeComponentGrassData::operator =(FLandscapeComponentGrassData &&)
```

Явное объявление · строки 246–246

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1450146"></a>

## FLandscapeComponentGrassData::HasValidData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 250 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FLandscapeComponentGrassData::HasValidData() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453319)

Комментарий исходника

```
Returns whether grass data has been computed (or serialized) yet. Returns true even if the data is completely empty (e.g. all-zero weightmap data)
```

<a id="sym-1450147"></a>

## FLandscapeComponentGrassData::HasData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 253 · prototype

```
bool FLandscapeComponentGrassData::HasData() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453320)

Комментарий исходника

```
Returns whether the data is completely empty (e.g. all-zero weightmap data). Returns false if the data just wasn't computed yet :
```

<a id="sym-1450148"></a>

## FLandscapeComponentGrassData::InitializeFrom

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 257 · prototype

```
void FLandscapeComponentGrassData::InitializeFrom(const TArray<uint16> & HeightData,const TMap<ULandscapeGrassType *,TArray<uint8>> & WeightData)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453324)

Комментарий исходника

```
Initialize function meant for deserializing from old data : the new format doesn't take ULandscapeGrassType* but FName :
```

<a id="sym-1450149"></a>

## FLandscapeComponentGrassData::FixupFallbackGrassNames

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 258 · prototype

```
void FLandscapeComponentGrassData::FixupFallbackGrassNames(const TMap<FName,TObjectPtr<ULandscapeGrassType>> & InNamedGrassTypes)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453325)

<a id="sym-1450150"></a>

## FLandscapeComponentGrassData::InitializeFrom

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 260 · prototype

```
void FLandscapeComponentGrassData::InitializeFrom(IBuffer2DView<uint16> * HeightData,TMap<FName,IBuffer2DView<uint8> * > & WeightData,bool bStripEmptyWeights)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453327)

<a id="sym-1450151"></a>

## FLandscapeComponentGrassData::HasWeightData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 262 · prototype

```
bool FLandscapeComponentGrassData::HasWeightData() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453318)

<a id="sym-1450152"></a>

## FLandscapeComponentGrassData::GetWeightData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 263 · prototype

```
TArrayView<uint8> FLandscapeComponentGrassData::GetWeightData(const FName & GrassName)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453321)

<a id="sym-1450153"></a>

## FLandscapeComponentGrassData::Contains

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 264 · prototype

```
bool FLandscapeComponentGrassData::Contains(const FName & GrassName) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453322)

<a id="sym-1450154"></a>

## FLandscapeComponentGrassData::GetHeightData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 265 · prototype

```
TArrayView<uint16> FLandscapeComponentGrassData::GetHeightData()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453323)

<a id="sym-1450155"></a>

## FLandscapeComponentGrassData::GetAllocatedSize

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 267 · prototype

```
SIZE_T FLandscapeComponentGrassData::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453317)

<a id="sym-1450156"></a>

## FLandscapeComponentGrassData::ConditionalDiscardDataOnLoad

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 270 · prototype

```
void FLandscapeComponentGrassData::ConditionalDiscardDataOnLoad(const TMap<FName,TObjectPtr<ULandscapeGrassType>> & InNamedGrassTypes)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453329)

Комментарий исходника

```
Check whether we can discard any data not needed with current scalability settings
```

<a id="sym-1450157"></a>

## FLandscapeComponentMaterialOverride::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 278 · prototype

```
FLandscapeComponentMaterialOverride::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450158"></a>

## FLandscapePerLODMaterialOverride::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 290 · prototype

```
FLandscapePerLODMaterialOverride::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450159"></a>

## FLandscapePerLODMaterialOverride::operator ==

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 298 · function

```
bool FLandscapePerLODMaterialOverride::operator ==(const FLandscapePerLODMaterialOverride & InOther) const
```

AST · строки 298–302

```
300 Возвращает (LODIndex == InOther.LODIndex) && (Material == InOther.Material)
```

<a id="sym-1450160"></a>

## FWeightmapData::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 308 · prototype

```
FWeightmapData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450161"></a>

## FHeightmapData::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 323 · prototype

```
FHeightmapData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450162"></a>

## FLandscapeLayerComponentData::FLandscapeLayerComponentData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 334 · prototype

```
GENERATED_USTRUCT_BODY () FLandscapeLayerComponentData::FLandscapeLayerComponentData()
```

Явное объявление · строки 334–334

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1450163"></a>

## FLandscapeLayerComponentData::FLandscapeLayerComponentData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 337 · function

```
FLandscapeLayerComponentData::FLandscapeLayerComponentData(const FName & InDebugName)
```

AST · строки 337–339

```
338 Инициализирует — : DebugName(InDebugName)
339 Пустое тело функции.
```

<a id="sym-1450164"></a>

## FLandscapeLayerComponentData::IsInitialized

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 355 · function

```
bool FLandscapeLayerComponentData::IsInitialized() const
```

AST · строки 355–355

```
355 Возвращает HeightmapData.Texture != nullptr || WeightmapData.Textures.Num() > 0
```

<a id="sym-1450165"></a>

## ULandscapeComponent::IsGrassTypeSummaryValid

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 610 · function

```
bool ULandscapeComponent::IsGrassTypeSummaryValid()
```

Возвращает результат применения оператора ! к GrassTypeSummary.bInvalid.

AST · строки 610–610

```
610 Возвращает !GrassTypeSummary.bInvalid
```

<a id="sym-1450166"></a>

## ULandscapeComponent::InvalidateGrassTypeSummary

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 613 · prototype

```
void ULandscapeComponent::InvalidateGrassTypeSummary()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453285)

Комментарий исходника

```
Invalidate the grass type summary.  Call whenever grass types are changed to indicate that the summary values are out of date.
```

<a id="sym-1450167"></a>

## ULandscapeComponent::FExcludeBox::FExcludeBox

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 739 · prototype

```
ULandscapeComponent::FExcludeBox::FExcludeBox()
```

Явное объявление · строки 739–739

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1450168"></a>

## ULandscapeComponent::FExcludeBox::FExcludeBox

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 740 · function

```
ULandscapeComponent::FExcludeBox::FExcludeBox(const FBox & InBox)
```

AST · строки 740–740

```
740 Инициализирует — : Box(InBox)
740 Пустое тело функции.
```

<a id="sym-1450169"></a>

## ULandscapeComponent::FExcludeBox::operator ==

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 742 · function

```
bool ULandscapeComponent::FExcludeBox::operator ==(const FExcludeBox & Other) const
```

Возвращает результат Box.IsInsideOrOn с аргументами Other.Box. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–745

```
744 Возвращает Box.IsInsideOrOn(Other.Box)
```

<a id="sym-1450170"></a>

## ULandscapeComponent::CalculatePhysicalMaterialTaskHash

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 753 · prototype

```
uint32 ULandscapeComponent::CalculatePhysicalMaterialTaskHash() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452218)

<a id="sym-1450171"></a>

## ULandscapeComponent::GetRenderPhysicalMaterials

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 759 · prototype

```
bool ULandscapeComponent::GetRenderPhysicalMaterials(TArray<UPhysicalMaterial * > & OutPhysicalMaterials) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452219)

Комментарий исходника

```
Get the physical materials that are configured by the landscape component graphical material.
Returns false if there are no non-null physical materials. (We probably don't want to use if no physical material connections are bound.)
```

<a id="sym-1450172"></a>

## ULandscapeComponent::PostInitProperties

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 763 · prototype

```
void ULandscapeComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451787)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1450173"></a>

## ULandscapeComponent::Serialize

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 764 · prototype

```
void ULandscapeComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451495)

<a id="sym-1450174"></a>

## ULandscapeComponent::GetResourceSizeEx

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 765 · prototype

```
void ULandscapeComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451496)

<a id="sym-1450175"></a>

## ULandscapeComponent::BeginDestroy

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 766 · prototype

```
void ULandscapeComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451556)

<a id="sym-1450176"></a>

## ULandscapeComponent::PostLoad

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 767 · prototype

```
void ULandscapeComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451508)

<a id="sym-1450177"></a>

## ULandscapeComponent::DeclareConstructClasses

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 769 · prototype

```
void ULandscapeComponent::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451512)

<a id="sym-1450178"></a>

## ULandscapeComponent::BeginCacheForCookedPlatformData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 773 · prototype

```
void ULandscapeComponent::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451475)

<a id="sym-1450179"></a>

## ULandscapeComponent::PreEditUndo

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 774 · prototype

```
void ULandscapeComponent::PreEditUndo()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452182)

<a id="sym-1450180"></a>

## ULandscapeComponent::PostEditUndo

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 775 · prototype

```
void ULandscapeComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452183)

<a id="sym-1450181"></a>

## ULandscapeComponent::PreEditChange

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 776 · prototype

```
void ULandscapeComponent::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452358)

<a id="sym-1450182"></a>

## ULandscapeComponent::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 777 · prototype

```
void ULandscapeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452359)

<a id="sym-1450183"></a>

## ULandscapeComponent::UpdateEditToolRenderData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 780 · prototype

```
void ULandscapeComponent::UpdateEditToolRenderData()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452008)

<a id="sym-1450184"></a>

## ULandscapeComponent::FixupWeightmaps

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 783 · prototype

```
void ULandscapeComponent::FixupWeightmaps()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452190)

Комментарий исходника

```
Fix up component layers, weightmaps
```

<a id="sym-1450185"></a>

## ULandscapeComponent::FixupWeightmaps

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 784 · prototype

```
void ULandscapeComponent::FixupWeightmaps(const FGuid & InEditLayerGuid)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452192)

<a id="sym-1450186"></a>

## ULandscapeComponent::RepairInvalidTextures

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 787 · prototype

```
TArray<UTexture * > ULandscapeComponent::RepairInvalidTextures()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452189)

Комментарий исходника

```
Repair invalid texture data that might have been introduced by a faulty version. Returns the list of repaired textures
```

<a id="sym-1450187"></a>

## ULandscapeComponent::UpdateLayerAllowListFromPaintedLayers

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 790 · prototype

```
void ULandscapeComponent::UpdateLayerAllowListFromPaintedLayers()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452199)

Комментарий исходника

```
Update layer allow list to include the currently painted layers
```

<a id="sym-1450188"></a>

## ULandscapeComponent::GetLightMapResolution

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 793 · prototype

```
bool ULandscapeComponent::GetLightMapResolution(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453604)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1450189"></a>

## ULandscapeComponent::GetStaticLightMapResolution

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 794 · prototype

```
int32 ULandscapeComponent::GetStaticLightMapResolution() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453605)

<a id="sym-1450190"></a>

## ULandscapeComponent::GetLightAndShadowMapMemoryUsage

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 795 · prototype

```
void ULandscapeComponent::GetLightAndShadowMapMemoryUsage(int32 & LightMapMemoryUsage,int32 & ShadowMapMemoryUsage) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453606)

<a id="sym-1450191"></a>

## ULandscapeComponent::GetStaticLightingInfo

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 796 · prototype

```
void ULandscapeComponent::GetStaticLightingInfo(FStaticLightingPrimitiveInfo & OutPrimitiveInfo,const TArray<ULightComponent * > & InRelevantLights,const FLightingBuildOptions & Options)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453602)

<a id="sym-1450192"></a>

## ULandscapeComponent::AddMapBuildDataGUIDs

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 797 · prototype

```
void ULandscapeComponent::AddMapBuildDataGUIDs(TSet<FGuid> & InGUIDs) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453603)

<a id="sym-1450193"></a>

## ULandscapeComponent::GetUsedMaterials

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 799 · prototype

```
void ULandscapeComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453728)

<a id="sym-1450194"></a>

## ULandscapeComponent::CreateSceneProxy

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 800 · prototype

```
FPrimitiveSceneProxy * ULandscapeComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451557)

<a id="sym-1450195"></a>

## ULandscapeComponent::GetStaticLightingType

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 801 · prototype

```
ELightMapInteractionType ULandscapeComponent::GetStaticLightingType() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452005)

<a id="sym-1450196"></a>

## ULandscapeComponent::GetStreamingRenderAssetInfo

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 802 · prototype

```
void ULandscapeComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453865)

<a id="sym-1450197"></a>

## ULandscapeComponent::IsPrecomputedLightingValid

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 803 · prototype

```
bool ULandscapeComponent::IsPrecomputedLightingValid() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451548)

<a id="sym-1450198"></a>

## ULandscapeComponent::OnUpdateTransform

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 804 · prototype

```
void ULandscapeComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType TeleportType)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451547)

<a id="sym-1450199"></a>

## ULandscapeComponent::GetRuntimeVirtualTextures

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 806 · prototype

```
TArray<URuntimeVirtualTexture * > const & ULandscapeComponent::GetRuntimeVirtualTextures() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451551)

<a id="sym-1450200"></a>

## ULandscapeComponent::GetVirtualTextureRenderPassType

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 807 · prototype

```
ERuntimeVirtualTextureMainPassType ULandscapeComponent::GetVirtualTextureRenderPassType() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451552)

<a id="sym-1450201"></a>

## ULandscapeComponent::GetHeightmap

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 810 · prototype

```
UTexture2D * ULandscapeComponent::GetHeightmap(bool InReturnEditingHeightmap=false) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451567)

Комментарий исходника

```
Returns the heightmap for this component. If InReturnEditingHeightmap is passed, returns the currently active edit layer's heightmap :
```

<a id="sym-1450202"></a>

## ULandscapeComponent::GetHeightmap

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 812 · prototype

```
UTexture2D * ULandscapeComponent::GetHeightmap(const FGuid & InLayerGuid) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451568)

Комментарий исходника

```
Returns the heightmap for this component and the edit layer specified by InLayerGuid. If InLayerGuid is invalid, returns the final (base) heightmap :
```

<a id="sym-1450203"></a>

## ULandscapeComponent::GetWeightmapTextures

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 813 · prototype

```
TArray<TObjectPtr<UTexture2D>> & ULandscapeComponent::GetWeightmapTextures(bool InReturnEditingWeightmap=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451570)

<a id="sym-1450204"></a>

## ULandscapeComponent::GetWeightmapTextures

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 814 · prototype

```
const TArray<UTexture2D * > & ULandscapeComponent::GetWeightmapTextures(bool InReturnEditingWeightmap=false) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451569)

<a id="sym-1450205"></a>

## ULandscapeComponent::GetWeightmapTextures

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 815 · prototype

```
TArray<TObjectPtr<UTexture2D>> & ULandscapeComponent::GetWeightmapTextures(const FGuid & InLayerGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451572)

<a id="sym-1450206"></a>

## ULandscapeComponent::GetWeightmapTextures

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 816 · prototype

```
const TArray<UTexture2D * > & ULandscapeComponent::GetWeightmapTextures(const FGuid & InLayerGuid) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451571)

<a id="sym-1450207"></a>

## ULandscapeComponent::GetRenderedWeightmapTexturesForFeatureLevel

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 817 · prototype

```
const TArray<UTexture2D * > & ULandscapeComponent::GetRenderedWeightmapTexturesForFeatureLevel(ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451573)

<a id="sym-1450208"></a>

## ULandscapeComponent::GetWeightmapLayerAllocations

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 819 · prototype

```
TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetWeightmapLayerAllocations(bool InReturnEditingWeightmap=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451577)

<a id="sym-1450209"></a>

## ULandscapeComponent::GetWeightmapLayerAllocations

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 820 · prototype

```
const TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetWeightmapLayerAllocations(bool InReturnEditingWeightmap=false) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451574)

<a id="sym-1450210"></a>

## ULandscapeComponent::GetWeightmapLayerAllocations

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 821 · prototype

```
TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetWeightmapLayerAllocations(const FGuid & InLayerGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451575)

<a id="sym-1450211"></a>

## ULandscapeComponent::GetWeightmapLayerAllocations

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 822 · prototype

```
const TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetWeightmapLayerAllocations(const FGuid & InLayerGuid) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451576)

<a id="sym-1450212"></a>

## ULandscapeComponent::GetCurrentRuntimeWeightmapTextures

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 824 · prototype

```
const TArray<UTexture2D * > & ULandscapeComponent::GetCurrentRuntimeWeightmapTextures() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451578)

<a id="sym-1450213"></a>

## ULandscapeComponent::GetCurrentRuntimeWeightmapLayerAllocations

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 825 · prototype

```
TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetCurrentRuntimeWeightmapLayerAllocations()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451580)

<a id="sym-1450214"></a>

## ULandscapeComponent::GetCurrentRuntimeWeightmapLayerAllocations

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 826 · prototype

```
const TArray<FWeightmapLayerAllocationInfo> & ULandscapeComponent::GetCurrentRuntimeWeightmapLayerAllocations() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451579)

<a id="sym-1450215"></a>

## ULandscapeComponent::GetPerLODOverrideMaterials

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 828 · function

```
const TArray<FLandscapePerLODMaterialOverride> & ULandscapeComponent::GetPerLODOverrideMaterials() const
```

Границы Ctags · строки 828–828

```
828 Возвращает PerLODOverrideMaterials
```

<a id="sym-1450216"></a>

## ULandscapeComponent::SetPerLODOverrideMaterials

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 829 · function

```
void ULandscapeComponent::SetPerLODOverrideMaterials(const TArray<FLandscapePerLODMaterialOverride> & InValue)
```

Выполняет присваивание PerLODOverrideMaterials из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 829–829

```
829 Записывает в PerLODOverrideMaterials значение InValue
```

<a id="sym-1450217"></a>

## ULandscapeComponent::SetHeightmap

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 831 · prototype

```
void ULandscapeComponent::SetHeightmap(UTexture2D * NewHeightmap)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451597)

<a id="sym-1450218"></a>

## ULandscapeComponent::SetWeightmapTextures

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 832 · prototype

```
void ULandscapeComponent::SetWeightmapTextures(const TArray<UTexture2D * > & InNewWeightmapTextures,bool InApplyToEditingWeightmap=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451598)

<a id="sym-1450219"></a>

## ULandscapeComponent::SetWeightmapTexturesInternal

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 833 · prototype

```
void ULandscapeComponent::SetWeightmapTexturesInternal(const TArray<UTexture2D * > & InNewWeightmapTextures,const FGuid & InEditLayerGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451599)

<a id="sym-1450220"></a>

## ULandscapeComponent::SetWeightmapLayerAllocations

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 836 · prototype

```
void ULandscapeComponent::SetWeightmapLayerAllocations(const TArray<FWeightmapLayerAllocationInfo> & InNewWeightmapLayerAllocations)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451600)

<a id="sym-1450221"></a>

## ULandscapeComponent::ComputeLayerHash

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 837 · prototype

```
uint32 ULandscapeComponent::ComputeLayerHash(bool InReturnEditingHash=true) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453084)

<a id="sym-1450222"></a>

## ULandscapeComponent::SetWeightmapTexturesUsage

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 839 · prototype

```
void ULandscapeComponent::SetWeightmapTexturesUsage(const TArray<ULandscapeWeightmapUsage * > & InNewWeightmapTexturesUsage,bool InApplyToEditingWeightmap=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451605)

<a id="sym-1450223"></a>

## ULandscapeComponent::SetWeightmapTexturesUsageInternal

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 840 · prototype

```
void ULandscapeComponent::SetWeightmapTexturesUsageInternal(const TArray<ULandscapeWeightmapUsage * > & InNewWeightmapTexturesUsage,const FGuid & InEditLayerGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451606)

<a id="sym-1450224"></a>

## ULandscapeComponent::GetWeightmapTexturesUsage

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 842 · prototype

```
TArray<TObjectPtr<ULandscapeWeightmapUsage>> & ULandscapeComponent::GetWeightmapTexturesUsage(bool InReturnEditingWeightmap=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451601)

<a id="sym-1450225"></a>

## ULandscapeComponent::GetWeightmapTexturesUsage

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 843 · prototype

```
const TArray<ULandscapeWeightmapUsage * > & ULandscapeComponent::GetWeightmapTexturesUsage(bool InReturnEditingWeightmap=false) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451602)

<a id="sym-1450226"></a>

## ULandscapeComponent::GetWeightmapTexturesUsage

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 844 · prototype

```
TArray<TObjectPtr<ULandscapeWeightmapUsage>> & ULandscapeComponent::GetWeightmapTexturesUsage(const FGuid & InLayerGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451603)

<a id="sym-1450227"></a>

## ULandscapeComponent::GetWeightmapTexturesUsage

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 845 · prototype

```
const TArray<ULandscapeWeightmapUsage * > & ULandscapeComponent::GetWeightmapTexturesUsage(const FGuid & InLayerGuid) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451604)

<a id="sym-1450228"></a>

## ULandscapeComponent::InitializeLayersWeightmapUsage

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 846 · prototype

```
void ULandscapeComponent::InitializeLayersWeightmapUsage(const FGuid & InLayerGuid)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452856)

<a id="sym-1450229"></a>

## ULandscapeComponent::HasLayersData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 848 · prototype

```
bool ULandscapeComponent::HasLayersData() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451584)

<a id="sym-1450230"></a>

## ULandscapeComponent::GetLayerData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 849 · prototype

```
const FLandscapeLayerComponentData * ULandscapeComponent::GetLayerData(const FGuid & InLayerGuid) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451585)

<a id="sym-1450231"></a>

## ULandscapeComponent::GetLayerData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 850 · prototype

```
FLandscapeLayerComponentData * ULandscapeComponent::GetLayerData(const FGuid & InLayerGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451586)

<a id="sym-1450232"></a>

## ULandscapeComponent::CopyComponentDataToEditLayer

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 852 · prototype

```
void ULandscapeComponent::CopyComponentDataToEditLayer(const FGuid & InSourceEditLayerGuid,const FGuid & InDestEditLayerGuid,bool bInUseObsoleteLayerData,TSet<UTexture2D * > & OutProcessedHeightmaps,TSet<UTexture2D * > & OutProcessedWeightmaps)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451587)

<a id="sym-1450233"></a>

## ULandscapeComponent::GetObsoleteEditLayersData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 855 · prototype

```
const TMap<FGuid,FLandscapeLayerComponentData> & ULandscapeComponent::GetObsoleteEditLayersData() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451588)

Комментарий исходника

```
Obsolete edit layer helpers
```

<a id="sym-1450234"></a>

## ULandscapeComponent::GetObsoleteEditLayerData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 856 · prototype

```
const FLandscapeLayerComponentData * ULandscapeComponent::GetObsoleteEditLayerData(const FGuid & InLayerGuid) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451589)

<a id="sym-1450235"></a>

## ULandscapeComponent::RemoveObsoleteEditLayerData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 857 · prototype

```
void ULandscapeComponent::RemoveObsoleteEditLayerData(const FGuid & InLayerGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451590)

<a id="sym-1450236"></a>

## ULandscapeComponent::InitializeObsoleteEditLayerData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 858 · prototype

```
void ULandscapeComponent::InitializeObsoleteEditLayerData(const TSet<FGuid> & InParentEditLayerGuids)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451591)

<a id="sym-1450237"></a>

## ULandscapeComponent::AddLayerData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 860 · prototype

```
void ULandscapeComponent::AddLayerData(const FGuid & InLayerGuid,const FLandscapeLayerComponentData & InData)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451594)

<a id="sym-1450238"></a>

## ULandscapeComponent::AddDefaultLayerData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 861 · prototype

```
void ULandscapeComponent::AddDefaultLayerData(const FGuid & InLayerGuid,const TArray<ULandscapeComponent * > & InComponentsUsingHeightmap,TMap<UTexture2D *,UTexture2D * > & InOutCreatedHeightmapTextures)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451595)

<a id="sym-1450239"></a>

## ULandscapeComponent::RemoveLayerData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 862 · prototype

```
void ULandscapeComponent::RemoveLayerData(const FGuid & InLayerGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451596)

<a id="sym-1450240"></a>

## ULandscapeComponent::ForEachLayer

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 863 · prototype

```
void ULandscapeComponent::ForEachLayer(TFunctionRef<void (const FGuid &,struct FLandscapeLayerComponentData &)> Fn)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451593)

<a id="sym-1450241"></a>

## ULandscapeComponent::GetEditingLayer

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 866 · prototype

```
FLandscapeLayerComponentData * ULandscapeComponent::GetEditingLayer()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451581)

Комментарий исходника

```
Get the Landscape Actor's editing layer data
```

<a id="sym-1450242"></a>

## ULandscapeComponent::GetEditingLayer

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 867 · prototype

```
const FLandscapeLayerComponentData * ULandscapeComponent::GetEditingLayer() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451582)

<a id="sym-1450243"></a>

## ULandscapeComponent::GetEditingLayerGUID

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 870 · prototype

```
FGuid ULandscapeComponent::GetEditingLayerGUID() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451583)

Комментарий исходника

```
Get the Landscape Actor's editing layer GUID
```

<a id="sym-1450244"></a>

## ULandscapeComponent::SetPendingCollisionDataUpdate

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 872 · function

```
void ULandscapeComponent::SetPendingCollisionDataUpdate(bool bInPendingCollisionDataUpdate)
```

Выполняет присваивание bPendingCollisionDataUpdate из bInPendingCollisionDataUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 872–872

```
872 Записывает в bPendingCollisionDataUpdate значение bInPendingCollisionDataUpdate
```

<a id="sym-1450245"></a>

## ULandscapeComponent::GetPendingCollisionDataUpdate

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 873 · function

```
bool ULandscapeComponent::GetPendingCollisionDataUpdate() const
```

AST · строки 873–873

```
873 Возвращает bPendingCollisionDataUpdate
```

<a id="sym-1450246"></a>

## ULandscapeComponent::SetPendingLayerCollisionDataUpdate

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 874 · function

```
void ULandscapeComponent::SetPendingLayerCollisionDataUpdate(bool bInPendingLayerCollisionDataUpdate)
```

Выполняет присваивание bPendingLayerCollisionDataUpdate из bInPendingLayerCollisionDataUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 874–874

```
874 Записывает в bPendingLayerCollisionDataUpdate значение bInPendingLayerCollisionDataUpdate
```

<a id="sym-1450247"></a>

## ULandscapeComponent::GetPendingLayerCollisionDataUpdate

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 875 · function

```
bool ULandscapeComponent::GetPendingLayerCollisionDataUpdate() const
```

AST · строки 875–875

```
875 Возвращает bPendingLayerCollisionDataUpdate
```

<a id="sym-1450248"></a>

## ULandscapeComponent::SetUndoChangedWeightmapAllocs

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 877 · function

```
void ULandscapeComponent::SetUndoChangedWeightmapAllocs(bool bInVal)
```

Выполняет присваивание bUndoChangedWeightmapAllocs из bInVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 877–877

```
877 Записывает в bUndoChangedWeightmapAllocs значение bInVal
```

<a id="sym-1450249"></a>

## ULandscapeComponent::GetUndoChangedWeightmapAllocs

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 878 · function

```
bool ULandscapeComponent::GetUndoChangedWeightmapAllocs() const
```

AST · строки 878–878

```
878 Возвращает bUndoChangedWeightmapAllocs
```

<a id="sym-1450250"></a>

## ULandscapeComponent::IsShown

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 881 · prototype

```
bool ULandscapeComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451558)

<a id="sym-1450251"></a>

## ULandscapeComponent::GetNumMaterials

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 884 · prototype

```
int32 ULandscapeComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452177)

<a id="sym-1450252"></a>

## ULandscapeComponent::GetMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 885 · prototype

```
UMaterialInterface * ULandscapeComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452179)

<a id="sym-1450253"></a>

## ULandscapeComponent::SetMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 886 · prototype

```
void ULandscapeComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452180)

<a id="sym-1450254"></a>

## ULandscapeComponent::PreFeatureLevelChange

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 887 · prototype

```
void ULandscapeComponent::PreFeatureLevelChange(ERHIFeatureLevel::Type PendingFeatureLevel)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452181)

<a id="sym-1450255"></a>

## ULandscapeComponent::CollectPSOPrecacheData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 891 · prototype

```
void ULandscapeComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451511)

Комментарий исходника

```
Collect all the PSO precache data used by the landscape component
```

<a id="sym-1450256"></a>

## ULandscapeComponent::GetMaterialPropertyPath

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 896 · prototype

```
bool ULandscapeComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452178)

<a id="sym-1450257"></a>

## ULandscapeComponent::DestroyComponent

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 898 · prototype

```
void ULandscapeComponent::DestroyComponent(bool bPromoteChildren=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451559)

<a id="sym-1450258"></a>

## ULandscapeComponent::CalcBounds

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 899 · prototype

```
FBoxSphereBounds ULandscapeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451560)

<a id="sym-1450259"></a>

## ULandscapeComponent::OnRegister

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 903 · prototype

```
void ULandscapeComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451565)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1450260"></a>

## ULandscapeComponent::OnUnregister

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 904 · prototype

```
void ULandscapeComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451566)

<a id="sym-1450261"></a>

## ULandscapeComponent::InvalidateLightingCacheDetailed

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 906 · prototype

```
void ULandscapeComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453607)

<a id="sym-1450262"></a>

## ULandscapeComponent::PropagateLightingScenarioChange

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 908 · prototype

```
void ULandscapeComponent::PropagateLightingScenarioChange()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451549)

<a id="sym-1450263"></a>

## ULandscapeComponent::IsHLODRelevant

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 909 · prototype

```
bool ULandscapeComponent::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451550)

<a id="sym-1450264"></a>

## ULandscapeComponent::GetLandscapeInfo

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 913 · prototype

```
ULandscapeInfo * ULandscapeComponent::GetLandscapeInfo() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451553)

Комментарий исходника

```
Gets the landscape info object for this landscape
```

<a id="sym-1450265"></a>

## ULandscapeComponent::GetGrassTypesBP

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 916 · prototype

```
TArray<ULandscapeGrassType * > ULandscapeComponent::GetGrassTypesBP() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451554)

<a id="sym-1450266"></a>

## ULandscapeComponent::GetGrassTypes

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 920 · prototype

```
TArray<TObjectPtr<ULandscapeGrassType>> ULandscapeComponent::GetGrassTypes() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451555)

Комментарий исходника

```
Returns the array of grass types used by the landscape material. Call UpdateGrassTypes first to ensure this array is up to date.
```

<a id="sym-1450267"></a>

## ULandscapeComponent::GetNamedGrassTypes

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 922 · function

```
const TMap<FName,TObjectPtr<ULandscapeGrassType>> & ULandscapeComponent::GetNamedGrassTypes() const
```

Границы Ctags · строки 922–922

```
922 Возвращает NamedGrassTypes
```

<a id="sym-1450268"></a>

## ULandscapeComponent::SetNamedGrassTypes

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 925 · function

```
void ULandscapeComponent::SetNamedGrassTypes(const TMap<FName,TObjectPtr<ULandscapeGrassType>> & InNamedGrassTypes)
```

AST · строки 925–929

```
927 Записывает в NamedGrassTypes значение InNamedGrassTypes
928 Вызывает InvalidateGrassTypeSummary()
```

<a id="sym-1450269"></a>

## ULandscapeComponent::MaterialHasGrass

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 931 · function

```
bool ULandscapeComponent::MaterialHasGrass() const
```

AST · строки 931–931

```
931 Возвращает !GetNamedGrassTypes().IsEmpty()
```

<a id="sym-1450270"></a>

## ULandscapeComponent::GetGrassTypesMaxDiscardDistance

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 933 · function

```
double ULandscapeComponent::GetGrassTypesMaxDiscardDistance() const
```

AST · строки 933–933

```
933 Возвращает GrassTypeSummary.MaxInstanceDiscardDistance
```

<a id="sym-1450271"></a>

## ULandscapeComponent::SetGrassTypesMaxDiscardDistance

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 934 · function

```
void ULandscapeComponent::SetGrassTypesMaxDiscardDistance(const float InGrassTypesMaxDiscardDistance)
```

AST · строки 934–934

```
934 Записывает в GrassTypeSummary.MaxInstanceDiscardDistance значение InGrassTypesMaxDiscardDistance
934 Записывает в GrassTypeSummary.bInvalid значение false
```

<a id="sym-1450272"></a>

## ULandscapeComponent::UpdateGrassTypes

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 937 · prototype

```
bool ULandscapeComponent::UpdateGrassTypes(bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453286)

Комментарий исходника

```
If the LandscapeMaterial has changed, updates the GrassTypes array. Returns true if the GrassTypes array was updated.
```

<a id="sym-1450273"></a>

## ULandscapeComponent::InstallOrUpdateTextureUserDatas

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 957 · prototype

```
ULandscapeHeightmapTextureEdgeFixup * ULandscapeComponent::InstallOrUpdateTextureUserDatas(bool bUseEdgeFixup,bool bUseCompression=false,bool bUpdateSnapshotNow=true,int32 HeightmapCompressionMipThreshold=32)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451563)

Комментарий исходника

```
Installs new or updates existing TextureUserDatas for this component: up to one ULandscapeHeightmapTextureEdgeFixup and
up to one UTextureMipDataProviderFactory (either ULandscapeTextureStorageProviderFactory or ULandscapeTextureMipEdgeOverrideFactory).

The edge fixup class ULandscapeHeightmapTextureEdgeFixup is used to store edge snapshots and manage edge blending with neighboring heightmap textures.

ULandscapeTextureStorageProviderFactory is used to stream custom-compressed heightmap texture mip data,
  and it supports also applying edge blending from the edge fixup class while streaming its mips.

If bUseEdgeFixup is enabled, but bUseCompression is not, the ULandscapeTextureMipEdgeOverrideFactory is used to apply the edge blending
  on top of the standard built-in texture mip streaming.

This function will ensure an edge fixup class exists if bUseEdgeFixup is true, or it will remove any existing ones otherwise.

[EDITOR ONLY] It will capture a new snapshot for the edge fixup, when bUpdateSnapshotNow is true.  Ignored in non-editor builds.

[EDITOR ONLY] It will compress heightmaps to a ULandscapeTextureStorageProviderFactory when bUseCompression is true.  Ignored in non-editor builds.
   NOTE: It will NOT remove an existing one if false -- applying compression is a one-way street, and should only be used in cooked content.
```

<a id="sym-1450274"></a>

## ULandscapeComponent::DeleteLayerIfAllZero

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 961 · prototype

```
bool ULandscapeComponent::DeleteLayerIfAllZero(const FGuid & InEditLayerGuid,const uint8 * const TexDataPtr,int32 TexSize,int32 LayerIdx,bool bShouldDirtyPackage)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452435)

Комментарий исходника

```
Deletes a layer from this component if it does not contain data, calling DeleteLayerAllocation.
```

<a id="sym-1450275"></a>

## ULandscapeComponent::DeleteLayer

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 964 · prototype

```
void ULandscapeComponent::DeleteLayer(ULandscapeLayerInfoObject * LayerInfo,FLandscapeEditDataInterface & LandscapeEdit)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452436)

Комментарий исходника

```
Deletes a material layer from the current edit layer on this component, removing all its data, adjusting other layer's weightmaps if necessary, etc.
```

<a id="sym-1450276"></a>

## ULandscapeComponent::DeleteLayerInternal

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 967 · prototype

```
void ULandscapeComponent::DeleteLayerInternal(ULandscapeLayerInfoObject * LayerInfo,FLandscapeEditDataInterface & LandscapeEdit,const FGuid & InEditLayerGuid)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452437)

Комментарий исходника

```
Deletes a material layer from the specified edit layer on this component, removing all its data, adjusting other layer's weightmaps if necessary, etc.
```

<a id="sym-1450277"></a>

## ULandscapeComponent::DeleteLayerAllocation

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 970 · prototype

```
void ULandscapeComponent::DeleteLayerAllocation(const FGuid & InEditLayerGuid,int32 InLayerAllocationIdx,bool bInShouldDirtyPackage)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451607)

Комментарий исходника

```
Deletes a layer from this component, but doesn't do anything else (assumes the user knows what he's doing, use DeleteLayer otherwise)
```

<a id="sym-1450278"></a>

## ULandscapeComponent::FillLayer

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 973 · prototype

```
void ULandscapeComponent::FillLayer(ULandscapeLayerInfoObject * LayerInfo,FLandscapeEditDataInterface & LandscapeEdit)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452440)

Комментарий исходника

```
Fills a layer to 100% on this component, adding it if needed and removing other layers that get painted away.  Uses the edit layer specified by LandscapeEdit.
```

<a id="sym-1450279"></a>

## ULandscapeComponent::ReplaceLayer

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 976 · prototype

```
void ULandscapeComponent::ReplaceLayer(ULandscapeLayerInfoObject * FromLayerInfo,ULandscapeLayerInfoObject * ToLayerInfo,FLandscapeEditDataInterface & LandscapeEdit)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452445)

Комментарий исходника

```
Replaces one layerinfo on this component with another
```

<a id="sym-1450280"></a>

## ULandscapeComponent::ReplaceLayerInternal

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 977 · prototype

```
void ULandscapeComponent::ReplaceLayerInternal(ULandscapeLayerInfoObject * FromLayerInfo,ULandscapeLayerInfoObject * ToLayerInfo,FLandscapeEditDataInterface & LandscapeEdit,const FGuid & InEditLayerGUID)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452446)

<a id="sym-1450281"></a>

## ULandscapeComponent::RemoveGrassMap

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 982 · prototype

```
void ULandscapeComponent::RemoveGrassMap()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453294)

Комментарий исходника

```
Destroys grass map data stored on the component
```

<a id="sym-1450282"></a>

## ULandscapeComponent::CanRenderGrassMap

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 985 · prototype

```
bool ULandscapeComponent::CanRenderGrassMap() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453289)

Комментарий исходника

```
Could a grassmap currently be generated, disregarding whether our textures are streamed in?
```

<a id="sym-1450283"></a>

## ULandscapeComponent::ComputeGrassMapGenerationHash

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 989 · prototype

```
uint32 ULandscapeComponent::ComputeGrassMapGenerationHash() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453291)

Комментарий исходника

```
Computes a hash representing the state of the material and grasstypes used by this component.
```

<a id="sym-1450284"></a>

## ULandscapeComponent::IsGrassMapOutdated

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 992 · prototype

```
bool ULandscapeComponent::IsGrassMapOutdated() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453292)

Комментарий исходника

```
Returns true if the component HAS grass data, but it is not up to date
```

<a id="sym-1450285"></a>

## ULandscapeComponent::RenderWPOHeightmap

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 995 · prototype

```
TArray<uint16> ULandscapeComponent::RenderWPOHeightmap(int32 LOD)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453293)

Комментарий исходника

```
Renders the heightmap of this component (including material world-position-offset) at the specified LOD
```

<a id="sym-1450286"></a>

## ULandscapeComponent::SerializeStateHashes

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 998 · prototype

```
void ULandscapeComponent::SerializeStateHashes(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451796)

Комментарий исходника

```
Serialize all hashes/guids that record the current state of this component
```

<a id="sym-1450287"></a>

## ULandscapeComponent::GenerateMobileWeightmapLayerAllocations

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1001 · prototype

```
void ULandscapeComponent::GenerateMobileWeightmapLayerAllocations()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452373)

Комментарий исходника

```
Generates mobile platform data for this component
```

<a id="sym-1450288"></a>

## ULandscapeComponent::GenerateMobilePlatformPixelData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1002 · prototype

```
void ULandscapeComponent::GenerateMobilePlatformPixelData(bool bIsCooking,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452376)

<a id="sym-1450289"></a>

## ULandscapeComponent::CheckGenerateMobilePlatformData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1005 · prototype

```
void ULandscapeComponent::CheckGenerateMobilePlatformData(bool bIsCooking,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451490)

Комментарий исходника

```
Generate mobile data if it's missing or outdated
```

<a id="sym-1450290"></a>

## ULandscapeComponent::GetCustomHLODBuilderClass

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1007 · prototype

```
TSubclassOf<class UHLODBuilder> ULandscapeComponent::GetCustomHLODBuilderClass() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452010)

<a id="sym-1450291"></a>

## ULandscapeComponent::GetCurrentRuntimeMaterialInstanceCount

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1010 · prototype

```
int32 ULandscapeComponent::GetCurrentRuntimeMaterialInstanceCount() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451472)

<a id="sym-1450292"></a>

## ULandscapeComponent::GetCurrentRuntimeMaterialInterface

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1011 · prototype

```
class:UMaterialInterface * ULandscapeComponent::GetCurrentRuntimeMaterialInterface(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451473)

<a id="sym-1450293"></a>

## ULandscapeComponent::GetMaterialInstanceCount

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1013 · prototype

```
int32 ULandscapeComponent::GetMaterialInstanceCount(bool InDynamic=true) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451470)

<a id="sym-1450294"></a>

## ULandscapeComponent::GetMaterialInstance

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1014 · prototype

```
class:UMaterialInstance * ULandscapeComponent::GetMaterialInstance(int32 InIndex,bool InDynamic=true) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451471)

<a id="sym-1450295"></a>

## ULandscapeComponent::GetMaterialInstanceDynamic

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1018 · prototype

```
class:UMaterialInstanceDynamic * ULandscapeComponent::GetMaterialInstanceDynamic(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451474)

Комментарий исходника

```
Gets the landscape material instance dynamic for this component
```

<a id="sym-1450296"></a>

## ULandscapeComponent::EditorGetPaintLayerWeightAtLocation

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1022 · prototype

```
float ULandscapeComponent::EditorGetPaintLayerWeightAtLocation(const FVector & InLocation,ULandscapeLayerInfoObject * PaintLayer)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451908)

Комментарий исходника

```
Gets the landscape paint layer weight value at the given position using LandscapeLayerInfo . Returns 0 in case it fails.
```

<a id="sym-1450297"></a>

## ULandscapeComponent::EditorGetPaintLayerWeightByNameAtLocation

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1026 · prototype

```
float ULandscapeComponent::EditorGetPaintLayerWeightByNameAtLocation(const FVector & InLocation,const FName InPaintLayerName)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451907)

Комментарий исходника

```
Gets the landscape paint layer weight value at the given position using layer name. Returns 0 in case it fails.
```

<a id="sym-1450298"></a>

## ULandscapeComponent::GetLandscapeActor

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1029 · prototype

```
ALandscape * ULandscapeComponent::GetLandscapeActor() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451537)

Комментарий исходника

```
Get the landscape actor associated with this component.
```

<a id="sym-1450299"></a>

## ULandscapeComponent::GetLevel

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1032 · prototype

```
ULevel * ULandscapeComponent::GetLevel() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451538)

Комментарий исходника

```
Get the level in which the owning actor resides
```

<a id="sym-1450300"></a>

## ULandscapeComponent::GetGeneratedTexturesAndMaterialInstances

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1036 · prototype

```
void ULandscapeComponent::GetGeneratedTexturesAndMaterialInstances(TArray<UObject * > & OutTexturesAndMaterials) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451542)

Комментарий исходника

```
Returns all generated textures and material instances used by this component.
```

<a id="sym-1450301"></a>

## ULandscapeComponent::GetGeneratedTextures

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1037 · prototype

```
TArray<UTexture * > ULandscapeComponent::GetGeneratedTextures() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451539)

<a id="sym-1450302"></a>

## ULandscapeComponent::GetGeneratedMaterialInstances

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1038 · prototype

```
TArray<UMaterialInstance * > ULandscapeComponent::GetGeneratedMaterialInstances() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451541)

<a id="sym-1450303"></a>

## ULandscapeComponent::GetLandscapeProxy

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1042 · prototype

```
ALandscapeProxy * ULandscapeComponent::GetLandscapeProxy() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451543)

Комментарий исходника

```
Gets the landscape proxy actor which owns this component
```

<a id="sym-1450304"></a>

## ULandscapeComponent::GetSectionBase

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1045 · function

```
FIntPoint ULandscapeComponent::GetSectionBase() const
```

Возвращает результат FIntPoint с аргументами SectionBaseX, SectionBaseY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1045–1048

```
1047 Возвращает FIntPoint(SectionBaseX, SectionBaseY)
```

<a id="sym-1450305"></a>

## ULandscapeComponent::GetComponentKey

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1051 · function

```
FIntPoint ULandscapeComponent::GetComponentKey() const
```

AST · строки 1051–1054

```
1053 Возвращает GetSectionBase() / ComponentSizeQuads
```

<a id="sym-1450306"></a>

## ULandscapeComponent::GetDebugName

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1057 · prototype

```
FString ULandscapeComponent::GetDebugName() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451544)

Комментарий исходника

```
@return a user-friendly name to easily identify this component when dumping debug info, for example
```

<a id="sym-1450307"></a>

## ULandscapeComponent::SetSectionBase

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1060 · function

```
void ULandscapeComponent::SetSectionBase(FIntPoint InSectionBase)
```

AST · строки 1060–1064

```
1062 Записывает в SectionBaseX значение InSectionBase.X
1063 Записывает в SectionBaseY значение InSectionBase.Y
```

<a id="sym-1450308"></a>

## ULandscapeComponent::GetNumRelevantMips

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1071 · prototype

```
int32 ULandscapeComponent::GetNumRelevantMips() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451545)

Комментарий исходника

```
Computes the number of mips that are actually usable, i.e.:
 - For 1x1 subsection, the last mip is not usable (it has a single vertex)
 - For 2x2 subsections, the last 2 mips are not usable (a single vertex per subsection)
```

<a id="sym-1450309"></a>

## ULandscapeComponent::GetLightingGuid

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1074 · function

```
const FGuid & ULandscapeComponent::GetLightingGuid() const
```

Границы Ctags · строки 1074–1082

```
1076 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1077   Возвращает LightingGuid
1078   Ветка препроцессора — #else
1079     Объявляет — static const FGuid NullGuid( 0, 0, 0, 0 );
1080     Возвращает NullGuid
```

<a id="sym-1450310"></a>

## ULandscapeComponent::SetLightingGuid

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1085 · function

```
void ULandscapeComponent::SetLightingGuid()
```

AST · строки 1085–1090

```
1087 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1088   Записывает в LightingGuid значение FGuid::NewGuid()
```

<a id="sym-1450311"></a>

## ULandscapeComponent::GetMapBuildDataId

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1092 · function

```
FGuid ULandscapeComponent::GetMapBuildDataId() const
```

AST · строки 1092–1095

```
1094 Возвращает MapBuildDataId
```

<a id="sym-1450312"></a>

## ULandscapeComponent::GetMeshMapBuildData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1097 · prototype

```
const FMeshMapBuildData * ULandscapeComponent::GetMeshMapBuildData() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451546)

<a id="sym-1450313"></a>

## ULandscapeComponent::Init

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1100 · prototype

```
void ULandscapeComponent::Init(int32 InBaseX,int32 InBaseY,int32 InComponentSizeQuads,int32 InNumSubsections,int32 InSubsectionSizeQuads)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452150)

Комментарий исходника

```
Initialize the landscape component
```

<a id="sym-1450314"></a>

## ULandscapeComponent::GetLandscapeMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1103 · prototype

```
UMaterialInterface * ULandscapeComponent::GetLandscapeMaterial(int8 InLODIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451497)

Комментарий исходника

```
Returns the component's LandscapeMaterial, or the Component's OverrideLandscapeMaterial if set
```

<a id="sym-1450315"></a>

## ULandscapeComponent::GetLandscapeHoleMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1106 · prototype

```
UMaterialInterface * ULandscapeComponent::GetLandscapeHoleMaterial() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451499)

Комментарий исходника

```
Returns the components's LandscapeHoleMaterial, or the Component's OverrideLandscapeHoleMaterial if set
```

<a id="sym-1450316"></a>

## ULandscapeComponent::RetrieveAllLandscapeMaterials

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1112 · prototype

```
void ULandscapeComponent::RetrieveAllLandscapeMaterials(TSet<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451500)

Комментарий исходника

```
Retrieve the list of all materials that might be used by this landscape component (LandscapeMaterial, LandscapeHoleMaterial, etc.)
@param OutMaterials list of unique materials retrieved. The materials found will be appended to the list
```

<a id="sym-1450317"></a>

## ULandscapeComponent::ComputeApproximateBounds

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1114 · prototype

```
FBox ULandscapeComponent::ComputeApproximateBounds()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452151)

<a id="sym-1450318"></a>

## ULandscapeComponent::UpdateCachedBounds

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1120 · prototype

```
bool ULandscapeComponent::UpdateCachedBounds(bool bInApproximateBounds=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452161)

Комментарий исходника

```
Recalculate cached bounds using height values.  Returns true when the bounds were changed.
```

<a id="sym-1450319"></a>

## ULandscapeComponent::UpdateMaterialInstances

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1126 · prototype

```
void ULandscapeComponent::UpdateMaterialInstances()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452171)

Комментарий исходника

```
Update the MaterialInstance parameters to match the layer and weightmaps for this component
Creates the MaterialInstance if it doesn't exist.
```

<a id="sym-1450320"></a>

## ULandscapeComponent::UpdateMaterialInstances

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1127 · prototype

```
void ULandscapeComponent::UpdateMaterialInstances(FMaterialUpdateContext & InOutMaterialContext,TArray<class FComponentRecreateRenderStateContext> & InOutRecreateRenderStateContext)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452172)

<a id="sym-1450321"></a>

## ULandscapeComponent::UpdateMaterialInstances_Internal

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1130 · prototype

```
void ULandscapeComponent::UpdateMaterialInstances_Internal(FMaterialUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452170)

Комментарий исходника

```
Internal implementation of UpdateMaterialInstances, not safe to call directly
```

<a id="sym-1450322"></a>

## ULandscapeComponent::GetCombinationMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1133 · prototype

```
UMaterialInstanceConstant * ULandscapeComponent::GetCombinationMaterial(FMaterialUpdateContext * InMaterialUpdateContext,const TArray<FWeightmapLayerAllocationInfo> & Allocations,int8 InLODIndex,bool bMobile=false) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452169)

Комментарий исходника

```
Helper function for UpdateMaterialInstance to get Material without set parameters
```

<a id="sym-1450323"></a>

## ULandscapeComponent::GenerateHeightmapMips

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1145 · prototype

```
void ULandscapeComponent::GenerateHeightmapMips(TArray<FColor * > & HeightmapTextureMipData,int32 ComponentX1=0,int32 ComponentY1=0,int32 ComponentX2=MAX_int32,int32 ComponentY2=MAX_int32,FLandscapeTextureDataInfo * TextureDataInfo=nullptr)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452226)

Комментарий исходника

```
Generate mipmaps for height and tangent data.
@param HeightmapTextureMipData - array of pointers to the locked mip data.
          This should only include the mips that are generated directly from this component's data
          ie where each subsection has at least 2 vertices.
@param ComponentX1 - region of texture to update in component space, MAX_int32 meant end of X component in ALandscape::Import()
@param ComponentY1 - region of texture to update in component space, MAX_int32 meant end of Y component in ALandscape::Import()
@param ComponentX2 (optional) - region of texture to update in component space
@param ComponentY2 (optional) - region of texture to update in component space
@param TextureDataInfo - FLandscapeTextureDataInfo pointer, to notify of the mip data region updated.
```

<a id="sym-1450324"></a>

## ULandscapeComponent::CreateEmptyTextureMips

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1152 · prototype

```
void ULandscapeComponent::CreateEmptyTextureMips(UTexture2D * Texture,ELandscapeTextureUsage TextureUsage,ELandscapeTextureType TextureType,bool bClear=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452227)

Комментарий исходника

```
if bClear is true, clears all mips on the specified texture to zero
if bClear is false, clears all mips EXCEPT MIP 0 to zero
Updates the texture hash appropriately for the given usage and texture type
```

<a id="sym-1450325"></a>

## ULandscapeComponent::GenerateMipsTempl

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1162 · prototype

```
void ULandscapeComponent::GenerateMipsTempl(int32 InNumSubsections,int32 InSubsectionSizeQuads,UTexture2D * WeightmapTexture,DataType * BaseMipData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452228)

Комментарий исходника

```
@todo document
```

<a id="sym-1450326"></a>

## ULandscapeComponent::GenerateWeightmapMips

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1165 · prototype

```
void ULandscapeComponent::GenerateWeightmapMips(int32 InNumSubsections,int32 InSubsectionSizeQuads,UTexture2D * WeightmapTexture,FColor * BaseMipData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452229)

Комментарий исходника

```
@todo document
```

<a id="sym-1450327"></a>

## ULandscapeComponent::UpdateMipsTempl

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1173 · prototype

```
void ULandscapeComponent::UpdateMipsTempl(int32 InNumSubsections,int32 InSubsectionSizeQuads,UTexture2D * WeightmapTexture,TArray<DataType * > & WeightmapTextureMipData,int32 ComponentX1=0,int32 ComponentY1=0,int32 ComponentX2=MAX_int32,int32 ComponentY2=MAX_int32,FLandscapeTextureDataInfo * TextureDataInfo=nullptr)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452234)

Комментарий исходника

```
@todo document
```

<a id="sym-1450328"></a>

## ULandscapeComponent::UpdateWeightmapMips

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1176 · prototype

```
void ULandscapeComponent::UpdateWeightmapMips(int32 InNumSubsections,int32 InSubsectionSizeQuads,UTexture2D * WeightmapTexture,TArray<FColor * > & WeightmapTextureMipData,int32 ComponentX1=0,int32 ComponentY1=0,int32 ComponentX2=MAX_int32,int32 ComponentY2=MAX_int32,FLandscapeTextureDataInfo * TextureDataInfo=nullptr)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452235)

Комментарий исходника

```
@todo document
```

<a id="sym-1450329"></a>

## ULandscapeComponent::UpdateDataMips

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1179 · prototype

```
void ULandscapeComponent::UpdateDataMips(int32 InNumSubsections,int32 InSubsectionSizeQuads,UTexture2D * Texture,TArray<uint8 * > & TextureMipData,int32 ComponentX1=0,int32 ComponentY1=0,int32 ComponentX2=MAX_int32,int32 ComponentY2=MAX_int32,FLandscapeTextureDataInfo * TextureDataInfo=nullptr)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452236)

Комментарий исходника

```
@todo document
```

<a id="sym-1450330"></a>

## ULandscapeComponent::UpdateCollisionHeightData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1187 · prototype

```
void ULandscapeComponent::UpdateCollisionHeightData(const FColor * HeightmapTextureMipData,const FColor * SimpleCollisionHeightmapTextureData,int32 ComponentX1=0,int32 ComponentY1=0,int32 ComponentX2=MAX_int32,int32 ComponentY2=MAX_int32,bool bUpdateBounds=false,bool bInUpdateHeightfieldRegion=true)
```

Комментарий исходника

```
Create or updates collision component height data
@param HeightmapTextureMipData: heightmap data
@param ComponentX1, ComponentY1, ComponentX2, ComponentY2: region to update
@param bUpdateBounds: Whether to update bounds from render component.
```

<a id="sym-1450331"></a>

## ULandscapeComponent::DestroyCollisionData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1192 · prototype

```
void ULandscapeComponent::DestroyCollisionData()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452211)

Комментарий исходника

```
Deletes Collision Component
```

<a id="sym-1450332"></a>

## ULandscapeComponent::UpdateCollisionData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1196 · prototype

```
void ULandscapeComponent::UpdateCollisionData(bool bInUpdateHeightfieldRegion=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452212)

Комментарий исходника

```
Updates collision component height data for the entire component, locking and unlocking heightmap textures
```

<a id="sym-1450333"></a>

## ULandscapeComponent::UpdateDirtyCollisionHeightData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1199 · prototype

```
void ULandscapeComponent::UpdateDirtyCollisionHeightData(FIntRect Region)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452208)

Комментарий исходника

```
Cumulates component's dirtied collision region that will need to be updated (used by Layer System)
```

<a id="sym-1450334"></a>

## ULandscapeComponent::ClearDirtyCollisionHeightData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1202 · prototype

```
void ULandscapeComponent::ClearDirtyCollisionHeightData()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452209)

Комментарий исходника

```
Clears component's dirtied collision region (used by Layer System)
```

<a id="sym-1450335"></a>

## ULandscapeComponent::UpdateCollisionLayerData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1210 · prototype

```
void ULandscapeComponent::UpdateCollisionLayerData(const FColor * const * WeightmapTextureMipData,const FColor * const * const SimpleCollisionWeightmapTextureMipData,int32 ComponentX1=0,int32 ComponentY1=0,int32 ComponentX2=MAX_int32,int32 ComponentY2=MAX_int32)
```

Комментарий исходника

```
Update collision component dominant layer data
@param WeightmapTextureMipData: weightmap data
@param ComponentX1, ComponentY1, ComponentX2, ComponentY2: region to update
@param Whether to update bounds from render component.
```

<a id="sym-1450336"></a>

## ULandscapeComponent::UpdateCollisionLayerData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1215 · prototype

```
void ULandscapeComponent::UpdateCollisionLayerData()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452217)

Комментарий исходника

```
Update collision component dominant layer data for the whole component, locking and unlocking the weightmap textures.
```

<a id="sym-1450337"></a>

## ULandscapeComponent::InvalidatePhysicalMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1218 · prototype

```
void ULandscapeComponent::InvalidatePhysicalMaterial()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452220)

Комментарий исходника

```
Invalidate current or pending physical material data
```

<a id="sym-1450338"></a>

## ULandscapeComponent::CanUpdatePhysicalMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1220 · prototype

```
bool ULandscapeComponent::CanUpdatePhysicalMaterial()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452221)

Комментарий исходника

```
Returns true if we can currently update physical materials.
```

<a id="sym-1450339"></a>

## ULandscapeComponent::UpdatePhysicalMaterialTasks

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1222 · prototype

```
void ULandscapeComponent::UpdatePhysicalMaterialTasks()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452223)

Комментарий исходника

```
Update physical material render tasks.
```

<a id="sym-1450340"></a>

## ULandscapeComponent::FinalizePhysicalMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1224 · prototype

```
void ULandscapeComponent::FinalizePhysicalMaterial(bool bInImmediatePhysicsRebuild)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452222)

Комментарий исходника

```
Write the physical materials into the LandscapeComponent from the Render & Immediately Rebuild physics if requested
```

<a id="sym-1450341"></a>

## ULandscapeComponent::UpdateCollisionPhysicalMaterialData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1226 · prototype

```
void ULandscapeComponent::UpdateCollisionPhysicalMaterialData(TArray<UPhysicalMaterial * > const & InPhysicalMaterials,TArray<uint8> const & InMaterialIds)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452225)

Комментарий исходника

```
Update collision component physical materials from render task results.
```

<a id="sym-1450342"></a>

## ULandscapeComponent::ReallocateWeightmaps

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1231 · prototype

```
TArray<UTexture * > ULandscapeComponent::ReallocateWeightmaps(FLandscapeEditDataInterface * DataInterface,const FGuid & InEditLayerGuid,bool bInSaveToTransactionBuffer,bool bInForceReallocate,ALandscapeProxy * InTargetProxy,const TSet<ULandscapeComponent * > * InRestrictSharingToComponents)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452364)

Комментарий исходника

```
Create weightmaps for this component for the layers specified in the WeightmapLayerAllocations array, works in the specified edit layer
```

<a id="sym-1450343"></a>

## ULandscapeComponent::IsLandscapeHoleMaterialValid

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1234 · prototype

```
bool ULandscapeComponent::IsLandscapeHoleMaterialValid() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451501)

Комментарий исходника

```
Returns true if the component has a valid LandscapeHoleMaterial
```

<a id="sym-1450344"></a>

## ULandscapeComponent::ComponentHasVisibilityPainted

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1237 · prototype

```
bool ULandscapeComponent::ComponentHasVisibilityPainted() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451502)

Комментарий исходника

```
Returns true if this component has visibility painted
```

<a id="sym-1450345"></a>

## ULandscapeComponent::GetVisibilityLayer

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1239 · prototype

```
ULandscapeLayerInfoObject * ULandscapeComponent::GetVisibilityLayer() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451503)

<a id="sym-1450346"></a>

## ULandscapeComponent::GetLayerAllocationKey

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1244 · prototype

```
FString ULandscapeComponent::GetLayerAllocationKey(const TArray<FWeightmapLayerAllocationInfo> & Allocations,UMaterialInterface * LandscapeMaterial,bool bMobile=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452168)

Комментарий исходника

```
Generate a key for a component's layer allocations to use with MaterialInstanceConstantMap.
```

<a id="sym-1450347"></a>

## ULandscapeComponent::ValidateCombinationMaterial

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1246 · prototype

```
bool ULandscapeComponent::ValidateCombinationMaterial(UMaterialInstanceConstant * InCombinationMaterial) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452166)

<a id="sym-1450348"></a>

## ULandscapeComponent::GetLayerDebugColorKey

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1249 · prototype

```
void ULandscapeComponent::GetLayerDebugColorKey(int32 & R,int32 & G,int32 & B) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451504)

Комментарий исходника

```
@todo document
```

<a id="sym-1450349"></a>

## ULandscapeComponent::RemoveInvalidWeightmaps

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1252 · prototype

```
void ULandscapeComponent::RemoveInvalidWeightmaps()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452366)

Комментарий исходника

```
@todo document
```

<a id="sym-1450350"></a>

## ULandscapeComponent::RemoveInvalidWeightmaps

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1253 · prototype

```
void ULandscapeComponent::RemoveInvalidWeightmaps(const FGuid & InEditLayerGuid)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452368)

<a id="sym-1450351"></a>

## ULandscapeComponent::InitHeightmapData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1256 · prototype

```
void ULandscapeComponent::InitHeightmapData(TArray<FColor> & Heights,bool bUpdateCollision)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452369)

Комментарий исходника

```
@todo document
```

<a id="sym-1450352"></a>

## ULandscapeComponent::InitWeightmapData

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1259 · prototype

```
void ULandscapeComponent::InitWeightmapData(TArray<ULandscapeLayerInfoObject * > & LayerInfos,TArray<TArray<uint8>> & Weights)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452370)

Комментарий исходника

```
@todo document
```

<a id="sym-1450353"></a>

## ULandscapeComponent::GetLayerWeightAtLocation

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1262 · prototype

```
float ULandscapeComponent::GetLayerWeightAtLocation(const FVector & InLocation,ULandscapeLayerInfoObject * LayerInfo,TArray<uint8> * LayerCache=NULL,bool bUseEditingWeightmap=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452237)

Комментарий исходника

```
@todo document
```

<a id="sym-1450354"></a>

## ULandscapeComponent::GetComponentExtent

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1265 · prototype

```
void ULandscapeComponent::GetComponentExtent(int32 & MinX,int32 & MinY,int32 & MaxX,int32 & MaxY) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452238)

Комментарий исходника

```
Extends passed region with this component's 2D bounds (values are in landscape quads)
```

<a id="sym-1450355"></a>

## ULandscapeComponent::GetComponentExtent

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1268 · prototype

```
FIntRect ULandscapeComponent::GetComponentExtent() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452239)

Комментарий исходника

```
returns the 2D bounds of this component (in landscape quads)
```

<a id="sym-1450356"></a>

## ULandscapeComponent::ClearUpdateFlagsForModes

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1270 · prototype

```
void ULandscapeComponent::ClearUpdateFlagsForModes(uint32 InModeMask)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452988)

<a id="sym-1450357"></a>

## ULandscapeComponent::RequestWeightmapUpdate

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1271 · prototype

```
void ULandscapeComponent::RequestWeightmapUpdate(bool bUpdateAll=false,bool bUpdateCollision=true,bool bInUserTriggered=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452992)

<a id="sym-1450358"></a>

## ULandscapeComponent::RequestHeightmapUpdate

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1272 · prototype

```
void ULandscapeComponent::RequestHeightmapUpdate(bool bUpdateAll=false,bool bUpdateCollision=true,bool bInUserTriggered=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452991)

<a id="sym-1450359"></a>

## ULandscapeComponent::RequestEditingClientUpdate

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1273 · prototype

```
void ULandscapeComponent::RequestEditingClientUpdate(bool bInUserTriggered=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452990)

<a id="sym-1450360"></a>

## ULandscapeComponent::RequestDeferredClientUpdate

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1274 · prototype

```
void ULandscapeComponent::RequestDeferredClientUpdate()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452989)

<a id="sym-1450361"></a>

## ULandscapeComponent::RequestLayersContentUpdateOnLandscape

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1276 · prototype

```
void ULandscapeComponent::RequestLayersContentUpdateOnLandscape(ELandscapeLayerUpdateMode InUpdateModes)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452993)

Комментарий исходника

```
Requests the update on the landscape actor, or defers it on the streaming proxy until its landscape actor is registered
```

<a id="sym-1450362"></a>

## ULandscapeComponent::GetLayerUpdateFlagPerMode

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1277 · function

```
uint32 ULandscapeComponent::GetLayerUpdateFlagPerMode() const
```

AST · строки 1277–1277

```
1277 Возвращает LayerUpdateFlagPerMode
```

<a id="sym-1450363"></a>

## ULandscapeComponent::ComputeWeightmapsHash

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1278 · prototype

```
uint32 ULandscapeComponent::ComputeWeightmapsHash()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452976)

<a id="sym-1450364"></a>

## ULandscapeComponent::GetUsedPaintLayers

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1280 · prototype

```
void ULandscapeComponent::GetUsedPaintLayers(const FGuid & InLayerGuid,TArray<ULandscapeLayerInfoObject * > & OutUsedLayerInfos) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452975)

<a id="sym-1450365"></a>

## ULandscapeComponent::GetLandscapeComponentNeighborsToRender

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1282 · prototype

```
void ULandscapeComponent::GetLandscapeComponentNeighborsToRender(TSet<ULandscapeComponent * > & NeighborComponents) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452995)

<a id="sym-1450366"></a>

## ULandscapeComponent::GetLandscapeComponentWeightmapsToRender

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1283 · prototype

```
void ULandscapeComponent::GetLandscapeComponentWeightmapsToRender(TSet<ULandscapeComponent * > & WeightmapComponents) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452997)

<a id="sym-1450367"></a>

## ULandscapeComponent::GetLandscapeComponentNeighbors3x3

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1284 · prototype

```
void ULandscapeComponent::GetLandscapeComponentNeighbors3x3(TStaticArray<ULandscapeComponent *,9> & OutNeighborComponents) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452996)

<a id="sym-1450368"></a>

## ULandscapeComponent::UpdateNavigationRelevance

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1288 · prototype

```
void ULandscapeComponent::UpdateNavigationRelevance()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452164)

Комментарий исходника

```
Updates navigation properties to match landscape actor's
```

<a id="sym-1450369"></a>

## ULandscapeComponent::UpdateRejectNavmeshUnderneath

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1291 · prototype

```
void ULandscapeComponent::UpdateRejectNavmeshUnderneath()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452165)

Комментарий исходника

```
Updates the reject navmesh underneath flag in the collision component
```

<a id="sym-1450370"></a>

## ULandscapeComponent::UpdatedSharedPropertiesFromActor

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1294 · prototype

```
void ULandscapeComponent::UpdatedSharedPropertiesFromActor()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451507)

Комментарий исходника

```
Updates the values of component-level properties exposed by the Landscape Actor
```

<a id="sym-1450371"></a>

## ULandscapeComponent::SetLOD

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1299 · prototype

```
void ULandscapeComponent::SetLOD(bool bForced,int32 InLODValue)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451493)

<a id="sym-1450372"></a>

## ULandscapeComponent::SetForcedLOD

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1302 · prototype

```
void ULandscapeComponent::SetForcedLOD(int32 InForcedLOD)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451491)

<a id="sym-1450373"></a>

## ULandscapeComponent::SetLODBias

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1305 · prototype

```
void ULandscapeComponent::SetLODBias(int32 InLODBias)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451492)

<a id="sym-1450374"></a>

## ULandscapeComponent::SetNaniteActive

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1307 · prototype

```
void ULandscapeComponent::SetNaniteActive(bool bValue)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451494)

<a id="sym-1450375"></a>

## ULandscapeComponent::IsNaniteActive

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1309 · function

```
bool ULandscapeComponent::IsNaniteActive() const
```

AST · строки 1309–1312

```
1311 Возвращает bNaniteActive
```

<a id="sym-1450376"></a>

## ULandscapeComponent::GetCollisionComponent

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1314 · function

```
ULandscapeHeightfieldCollisionComponent * ULandscapeComponent::GetCollisionComponent() const
```

Возвращает результат CollisionComponentRef.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1314–1314

```
1314 Возвращает CollisionComponentRef.Get()
```

<a id="sym-1450377"></a>

## ULandscapeComponent::SetCollisionComponent

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1315 · function

```
void ULandscapeComponent::SetCollisionComponent(ULandscapeHeightfieldCollisionComponent * InCollisionComponent)
```

Выполняет присваивание CollisionComponentRef из InCollisionComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1315–1315

```
1315 Записывает в CollisionComponentRef значение InCollisionComponent
```

<a id="sym-1450378"></a>

## ULandscapeComponent::SetUserTriggeredChangeRequested

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1317 · function

```
void ULandscapeComponent::SetUserTriggeredChangeRequested(bool bInUserTriggeredChangeRequested)
```

Выполняет присваивание bUserTriggeredChangeRequested из bInUserTriggeredChangeRequested. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1317–1320

```
1319 Записывает в bUserTriggeredChangeRequested значение bInUserTriggeredChangeRequested
```

<a id="sym-1450379"></a>

## ULandscapeComponent::GetUserTriggeredChangeRequested

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1322 · function

```
bool ULandscapeComponent::GetUserTriggeredChangeRequested() const
```

AST · строки 1322–1325

```
1324 Возвращает bUserTriggeredChangeRequested
```

<a id="sym-1450380"></a>

## ULandscapeComponent::RecreateCollisionComponent

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1330 · prototype

```
void ULandscapeComponent::RecreateCollisionComponent(bool bUseSimpleCollision)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452213)

<a id="sym-1450381"></a>

## ULandscapeComponent::UpdateCollisionHeightBuffer

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1331 · prototype

```
void ULandscapeComponent::UpdateCollisionHeightBuffer(int32 InComponentX1,int32 InComponentY1,int32 InComponentX2,int32 InComponentY2,int32 InCollisionMipLevel,int32 InHeightmapSizeU,int32 InHeightmapSizeV,const FColor * const InHeightmapTextureMipData,uint16 * CollisionHeightData,uint16 * GrassHeightData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452214)

<a id="sym-1450382"></a>

## ULandscapeComponent::UpdateDominantLayerBuffer

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1333 · prototype

```
void ULandscapeComponent::UpdateDominantLayerBuffer(int32 InComponentX1,int32 InComponentY1,int32 InComponentX2,int32 InComponentY2,int32 InCollisionMipLevel,int32 InWeightmapSizeU,int32 InVisibilityLayerIdx,const TArray<uint8 * > & InCollisionDataPtrs,const TArray<ULandscapeLayerInfoObject * > & InLayerInfos,uint8 * DominantLayerData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452215)

<a id="sym-1450383"></a>

## ULandscapeComponent::SupportsStaticLighting

Source/Runtime/Landscape/Classes/LandscapeComponent.h, строка 1337 · function

```
bool ULandscapeComponent::SupportsStaticLighting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1337–1340

```
1339 Возвращает true
```

<a id="sym-1450384"></a>

## UE::Landscape::FHeightmapTexel::GetHeight16

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 85 · function

```
uint32 UE::Landscape::FHeightmapTexel::GetHeight16() const
```

AST · строки 85–88

```
87 Возвращает (((uint32)HeightH) << 8) + HeightL
```

<a id="sym-1450385"></a>

## UE::Landscape::FHeightmapTexel::SetHeight16

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 90 · function

```
void UE::Landscape::FHeightmapTexel::SetHeight16(uint16 NewHeight)
```

AST · строки 90–94

```
92 Записывает в HeightL значение NewHeight & 0xff
93 Записывает в HeightH значение (NewHeight >> 8) & 0xff
```

<a id="sym-1450386"></a>

## UE::Landscape::FHeightmapTexel::SetNormal

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 96 · function

```
void UE::Landscape::FHeightmapTexel::SetNormal(const FVector & NewNormal)
```

AST · строки 96–103

```
98 Объявляет — const FVector Normal = NewNormal.GetSafeNormal();
101 Записывает в NormalX значение static_cast<uint8>(FMath::RoundToInt32(127.49999f + Normal.X * 127.5f))
102 Записывает в NormalY значение static_cast<uint8>(FMath::RoundToInt32(127.49999f + Normal.Y * 127.5f))
```

<a id="sym-1450387"></a>

## UE::Landscape::FHeightmapTexel::IsSameHeight

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 105 · function

```
bool UE::Landscape::FHeightmapTexel::IsSameHeight(const FHeightmapTexel & Other) const
```

AST · строки 105–109

```
107 Объявляет — uint32 HeightBitsXOR = (Data32 ^ Other.Data32) & 0x00FFFF00;
108 Возвращает HeightBitsXOR == 0
```

<a id="sym-1450388"></a>

## ENUM_RANGE_BY_FIRST_AND_LAST

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 122 · prototype

```
ENUM_RANGE_BY_FIRST_AND_LAST(UE::Landscape::EDirectionIndex,UE::Landscape::EDirectionIndex::First,UE::Landscape::EDirectionIndex::Last)
```

[Одноимённые определения макроса](macros.md#macro-512)

<a id="sym-1450389"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 123 · prototype

```
ENUM_CLASS_FLAGS(UE::Landscape::EDirectionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1450390"></a>

## UE::Landscape::GetNeighborRelativePosition

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 128 · prototype

```
FIntPoint UE::Landscape::GetNeighborRelativePosition(ENeighborIndex NeighborIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452102)

Комментарий исходника

```
Returns the relative offset (in group tile coords) of a neighbor
```

<a id="sym-1450391"></a>

## UE::Landscape::EdgesToAffectedNeighbors

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 131 · prototype

```
ENeighborFlags UE::Landscape::EdgesToAffectedNeighbors(EEdgeFlags LocalEdgeFlags)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452107)

Комментарий исходника

```
Returns the set of neighbors that blend with any local edge in EdgeFlags
```

<a id="sym-1450392"></a>

## UE::Landscape::ToFlag

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 134 · prototype

```
EDirectionFlags UE::Landscape::ToFlag(EDirectionIndex Index)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452100)

Комментарий исходника

```
Converts a neighbor index to a neighbor flag (or an edge index to an edge flag)
```

<a id="sym-1450393"></a>

## UE::Landscape::GetDirectionString

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 137 · prototype

```
const FString & UE::Landscape::GetDirectionString(EDirectionIndex Index)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452103)

Комментарий исходника

```
Returns a debug string describing the neighbor (or edge) direction
```

<a id="sym-1450394"></a>

## FHeightmapTextureEdgeSnapshot::GetEdgeData

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 165 · prototype

```
TArrayView<UE::Landscape::FHeightmapTexel> FHeightmapTextureEdgeSnapshot::GetEdgeData(UE::Landscape::EEdgeIndex InEdgeIndex,int32 InMipIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452117)

Комментарий исходника

```
Return edge snapshot data for this component, for the specified neighbor direction and mip.
Horizontal edges are stored left to right, and vertical edges bottom to top.
```

<a id="sym-1450395"></a>

## FHeightmapTextureEdgeSnapshot::GetCornerData

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 166 · prototype

```
UE::Landscape::FHeightmapTexel FHeightmapTextureEdgeSnapshot::GetCornerData(UE::Landscape::EEdgeIndex InEdgeIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452118)

<a id="sym-1450396"></a>

## FHeightmapTextureEdgeSnapshot::CreateEdgeSnapshotFromHeightmapSource

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 170 · prototype

```
TSharedPtr<FHeightmapTextureEdgeSnapshot> FHeightmapTextureEdgeSnapshot::CreateEdgeSnapshotFromHeightmapSource(UTexture2D * InHeightmap,const FVector & LandscapeGridScale)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452119)

Комментарий исходника

```
Create a snapshot from the heightmap source
```

<a id="sym-1450397"></a>

## FHeightmapTextureEdgeSnapshot::CompareEdges

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 174 · prototype

```
UE::Landscape::EEdgeFlags FHeightmapTextureEdgeSnapshot::CompareEdges(const FHeightmapTextureEdgeSnapshot & OldSnapshot) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452120)

Комментарий исходника

```
Return the set of edges that are different (according to edge hashes) -- i.e. changes that could cause neighbors to patch
```

<a id="sym-1450398"></a>

## FHeightmapTextureEdgeSnapshot::GetTextureSourceIDAsString

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 178 · function

```
FString FHeightmapTextureEdgeSnapshot::GetTextureSourceIDAsString()
```

AST · строки 178–185

```
180 Ветка препроцессора — #if WITH_EDITOR
181   Возвращает TextureSourceID.ToString()
182   Ветка препроцессора — #else
183     Возвращает FString("<NONE>")
```

<a id="sym-1450399"></a>

## FHeightmapTextureEdgeSnapshot::ResizeForEdgeLength

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 188 · prototype

```
void FHeightmapTextureEdgeSnapshot::ResizeForEdgeLength(const int32 InEdgeLength)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452121)

<a id="sym-1450400"></a>

## FHeightmapTextureEdgeSnapshot::CaptureEdgeDataFromTextureData_Internal

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 192 · prototype

```
void FHeightmapTextureEdgeSnapshot::CaptureEdgeDataFromTextureData_Internal(const TArrayView64<UE::Landscape::FHeightmapTexel> & InHeightmapTextureData,int32 InEdgeLength,const FVector & LandscapeGridScale,const FGuid & InTextureSourceID)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452125)

Комментарий исходника

```
This function is not thread safe to call on existing snapshots
it should only be used on a newly allocated FHeightmapTextureEdgeSnapshot
```

<a id="sym-1450401"></a>

## FHeightmapTextureEdgeSnapshot::CaptureSingleEdgeDataAndComputeNormalsAndHashes

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 195 · prototype

```
void FHeightmapTextureEdgeSnapshot::CaptureSingleEdgeDataAndComputeNormalsAndHashes(const UE::Landscape::FHeightmapTexel * TextureData,const UE::Landscape::EEdgeIndex EdgeOrCorner,const FVector & LandscapeGridScale)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452122)

Комментарий исходника

```
must call ResizeForEdgeLength to set the texture size before calling CopyTextureEdgeDataAndRecomputeNormals
```

<a id="sym-1450402"></a>

## ULandscapeHeightmapTextureEdgeFixup::IsActive

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 241 · function

```
bool ULandscapeHeightmapTextureEdgeFixup::IsActive()
```

Результат определяет оператор != для левого операнда ActiveGroup и правого операнда nullptr.

AST · строки 241–241

```
241 Возвращает ActiveGroup != nullptr
```

<a id="sym-1450403"></a>

## ULandscapeHeightmapTextureEdgeFixup::GetHeightmapTexture

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 242 · function

```
UTexture2D * ULandscapeHeightmapTextureEdgeFixup::GetHeightmapTexture()
```

AST · строки 242–242

```
242 Возвращает HeightmapTexture
```

<a id="sym-1450404"></a>

## ULandscapeHeightmapTextureEdgeFixup::IsComponentActive

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 243 · function

```
bool ULandscapeHeightmapTextureEdgeFixup::IsComponentActive(ULandscapeComponent * Component)
```

Результат определяет оператор == для левого операнда ActiveComponent и правого операнда Component.

AST · строки 243–243

```
243 Возвращает ActiveComponent == Component
```

<a id="sym-1450405"></a>

## ULandscapeHeightmapTextureEdgeFixup::GetGroupCoord

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 244 · function

```
const FIntPoint & ULandscapeHeightmapTextureEdgeFixup::GetGroupCoord()
```

Границы Ctags · строки 244–244

```
244 Возвращает GroupCoord
```

<a id="sym-1450406"></a>

## ULandscapeHeightmapTextureEdgeFixup::IsTextureEdgePatchingPaused

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 247 · function

```
bool ULandscapeHeightmapTextureEdgeFixup::IsTextureEdgePatchingPaused()
```

AST · строки 247–247

```
247 Возвращает bDoNotPatchUntilGPUEdgeHashesUpdated
```

<a id="sym-1450407"></a>

## ULandscapeHeightmapTextureEdgeFixup::PauseTextureEdgePatchingUntilGPUEdgeHashesUpdated

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 248 · function

```
void ULandscapeHeightmapTextureEdgeFixup::PauseTextureEdgePatchingUntilGPUEdgeHashesUpdated()
```

Выполняет присваивание bDoNotPatchUntilGPUEdgeHashesUpdated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–248

```
248 Записывает в bDoNotPatchUntilGPUEdgeHashesUpdated значение true
```

<a id="sym-1450408"></a>

## ULandscapeHeightmapTextureEdgeFixup::Serialize

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 251 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452145)

<a id="sym-1450409"></a>

## ULandscapeHeightmapTextureEdgeFixup::AddReferencedObjects

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 252 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452146)

<a id="sym-1450410"></a>

## ULandscapeHeightmapTextureEdgeFixup::FindOrCreateFor

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 255 · prototype

```
ULandscapeHeightmapTextureEdgeFixup * ULandscapeHeightmapTextureEdgeFixup::FindOrCreateFor(UTexture2D * TargetTexture)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452147)

Комментарий исходника

```
[main thread] -- Find or Create an edge fixup class for the given heightmap texture.  Will only create in editor (the data used to create is only available in editor)
```

<a id="sym-1450411"></a>

## ULandscapeHeightmapTextureEdgeFixup::SetHeightmapTexture

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 258 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::SetHeightmapTexture(UTexture2D * InHeightmapTexture)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452128)

Комментарий исходника

```
set the heightmap texture (can only be called once)
```

<a id="sym-1450412"></a>

## ULandscapeHeightmapTextureEdgeFixup::SetActiveComponent

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 262 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::SetActiveComponent(ULandscapeComponent * InComponent,FLandscapeGroup * InGroup,const bool bDisableCurrentActive=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452129)

Комментарий исходника

```
set the active landscape component, handling unmapping the old, and mapping the new.
if bDisableCurrentActive, it will move the current active component, if any, to the disabled list.
```

<a id="sym-1450413"></a>

## ULandscapeHeightmapTextureEdgeFixup::RequestEdgeTexturePatchingForNeighbors

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 265 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::RequestEdgeTexturePatchingForNeighbors(UE::Landscape::ENeighborFlags NeighborsNeedingPatching)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452130)

Комментарий исходника

```
Request edge texture patching on a set of neighbors.
```

<a id="sym-1450414"></a>

## ULandscapeHeightmapTextureEdgeFixup::RequestEdgeSnapshotUpdateFromHeightmapSource

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 272 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::RequestEdgeSnapshotUpdateFromHeightmapSource(bool bUpdateGPUEdgeHashes=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452143)

Комментарий исходника

```
Request an update to the edge snapshot (capturing from the heightmap source).
When bUpdateGPUEdgeHashes is true, it will also update the GPU Edge Hashes to match.
This is set when we know the heightmap source exactly reflects the GPU texture state
i.e. after reading back from GPU to CPU after a layer merge, or after UpdateResource().
```

<a id="sym-1450415"></a>

## ULandscapeHeightmapTextureEdgeFixup::UpdateEdgeSnapshotFromHeightmapSource

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 275 · prototype

```
UE::Landscape::EEdgeFlags ULandscapeHeightmapTextureEdgeFixup::UpdateEdgeSnapshotFromHeightmapSource(const FVector & LandscapeGridScale,bool bForceUpdate=false,bool * bOutSuccess=nullptr)
```

Комментарий исходника

```
Update the edge snapshot from heightmap source.  Returns the set of edges that changed since the previous snapshot.
```

<a id="sym-1450416"></a>

## ULandscapeHeightmapTextureEdgeFixup::CheckAndPatchTextureEdgesFromEdgeSnapshots

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 280 · prototype

```
int32 ULandscapeHeightmapTextureEdgeFixup::CheckAndPatchTextureEdgesFromEdgeSnapshots()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452135)

Комментарий исходника

```
Patch the GPU texture edges if needed, using the current snapshot and corresponding neighbor snapshots as source data.
Returns the number of edges patched.
```

<a id="sym-1450417"></a>

## ULandscapeHeightmapTextureEdgeFixup::GetNeighborSnapshots

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 284 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::GetNeighborSnapshots(UE::Landscape::FNeighborSnapshots & OutSnapshots)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452134)

Комментарий исходника

```
Get the set of neighbor snapshots (nullptr if they don't exist), and gather existence and modified flags
this is the data necessary to perform patching on a component
```

<a id="sym-1450418"></a>

## ULandscapeHeightmapTextureEdgeFixup::PatchTextureEdgesForSingleMip

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 289 · prototype

```
int32 ULandscapeHeightmapTextureEdgeFixup::PatchTextureEdgesForSingleMip(int32 MipIndex,FTextureMipInfo & DestMipInfo,const UE::Landscape::FNeighborSnapshots & NeighborSnapshots)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452142)

Комментарий исходника

```
Patch all of the edges for a single texture mip.
Called during streaming operations to patch a newly streamed mip in flight.
Returns the number of edges and corners patched
```

<a id="sym-1450419"></a>

## ULandscapeHeightmapTextureEdgeFixup::PatchTextureEdgesForStreamingMips

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 290 · prototype

```
int32 ULandscapeHeightmapTextureEdgeFixup::PatchTextureEdgesForStreamingMips(int32 FirstMipIndexInclusive,int32 LastMipIndexExclusive,FTextureMipInfoArray & DestMipInfos,const UE::Landscape::FNeighborSnapshots & NeighborSnapshots)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452141)

<a id="sym-1450420"></a>

## ULandscapeHeightmapTextureEdgeFixup::PatchTextureEdge_Internal

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 293 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::PatchTextureEdge_Internal(UE::Landscape::EEdgeIndex EdgeIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452137)

<a id="sym-1450421"></a>

## ULandscapeHeightmapTextureEdgeFixup::PatchTextureCorner_Internal

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 294 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::PatchTextureCorner_Internal(UE::Landscape::EEdgeIndex CornerIndex,UE::Landscape::FHeightmapTexel Texel)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452139)

<a id="sym-1450422"></a>

## ULandscapeHeightmapTextureEdgeFixup::BlendEdgeData

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 297 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::BlendEdgeData(FHeightmapTextureEdgeSnapshot & EdgeSnapshot,UE::Landscape::EEdgeIndex EdgeIndex,int32 MipIndex,FHeightmapTextureEdgeSnapshot & NeighborEdgeSnapshot,TStridedView<UE::Landscape::FHeightmapTexel> & OutDestView)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452133)

Комментарий исходника

```
Helper functions that generate blended edge or corner data from snapshots, to use in texture patching
```

<a id="sym-1450423"></a>

## ULandscapeHeightmapTextureEdgeFixup::BlendCornerData

Source/Runtime/Landscape/Classes/LandscapeEdgeFixup.h, строка 298 · prototype

```
void ULandscapeHeightmapTextureEdgeFixup::BlendCornerData(UE::Landscape::FHeightmapTexel & OutTexel,UE::Landscape::EEdgeIndex CornerIndex,const UE::Landscape::FNeighborSnapshots & NeighborSnapshots)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452131)

<a id="sym-1450424"></a>

## FOnLandscapeEditLayerDataChangedParams::FOnLandscapeEditLayerDataChangedParams

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 16 · function

```
FOnLandscapeEditLayerDataChangedParams::FOnLandscapeEditLayerDataChangedParams(const FPropertyChangedEvent & InPropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

AST · строки 16–18

```
17 Инициализирует — : PropertyChangedEvent(InPropertyChangedEvent)
18 Пустое тело функции.
```

<a id="sym-1450425"></a>

## ULandscapeEditLayerBase::FEditLayerAction::FEditLayerAction

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 52 · prototype

```
ULandscapeEditLayerBase::FEditLayerAction::FEditLayerAction()
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1450426"></a>

## ULandscapeEditLayerBase::FEditLayerAction::FExecuteParams::FExecuteParams

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 57 · prototype

```
ULandscapeEditLayerBase::FEditLayerAction::FExecuteParams::FExecuteParams()
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1450427"></a>

## ULandscapeEditLayerBase::FEditLayerAction::FExecuteParams::FExecuteParams

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 60 · function

```
ULandscapeEditLayerBase::FEditLayerAction::FExecuteParams::FExecuteParams(const ULandscapeEditLayerBase * InEditLayer,ALandscape * InLandscape)
```

AST · строки 60–65

```
61 Инициализирует — : EditLayer(InEditLayer) , Landscape(InLandscape)
64 Вызывает check((InEditLayer != nullptr) && (InLandscape != nullptr))
```

<a id="sym-1450428"></a>

## ULandscapeEditLayerBase::FEditLayerAction::FExecuteParams::GetEditLayer

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 67 · function

```
const ULandscapeEditLayerBase * ULandscapeEditLayerBase::FEditLayerAction::FExecuteParams::GetEditLayer() const
```

AST · строки 67–67

```
67 Возвращает EditLayer
```

<a id="sym-1450429"></a>

## ULandscapeEditLayerBase::FEditLayerAction::FExecuteParams::GetLandscape

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 68 · function

```
ALandscape * ULandscapeEditLayerBase::FEditLayerAction::FExecuteParams::GetLandscape() const
```

AST · строки 68–68

```
68 Возвращает Landscape
```

<a id="sym-1450430"></a>

## ULandscapeEditLayerBase::FEditLayerAction::FExecuteResult::FExecuteResult

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 78 · prototype

```
ULandscapeEditLayerBase::FEditLayerAction::FExecuteResult::FExecuteResult()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1450431"></a>

## ULandscapeEditLayerBase::FEditLayerAction::FExecuteResult::FExecuteResult

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 79 · function

```
ULandscapeEditLayerBase::FEditLayerAction::FExecuteResult::FExecuteResult(bool bInSuccess,const FText & InReason=FText ())
```

AST · строки 79–82

```
80 Инициализирует — : bSuccess(bInSuccess) , Reason(InReason)
82 Пустое тело функции.
```

<a id="sym-1450432"></a>

## ULandscapeEditLayerBase::FEditLayerAction::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 88 · prototype

```
ULandscapeEditLayerBase::FEditLayerAction::DECLARE_DELEGATE_RetVal_OneParam(FExecuteResult,FExecuteDelegate,const FExecuteParams &)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (FExecuteResult,FExecuteDelegate,const FExecuteParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1450433"></a>

## ULandscapeEditLayerBase::FEditLayerAction::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 89 · prototype

```
ULandscapeEditLayerBase::FEditLayerAction::DECLARE_DELEGATE_RetVal_TwoParams(bool,FCanExecuteDelegate,const FExecuteParams &,FText &)
```

Явное объявление · строки 89–89

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanExecuteDelegate,const FExecuteParams &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1450434"></a>

## ULandscapeEditLayerBase::FEditLayerAction::FEditLayerAction

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 91 · function

```
ULandscapeEditLayerBase::FEditLayerAction::FEditLayerAction(const FText & InLabel,const FExecuteDelegate & InExecuteDelegate,const FCanExecuteDelegate & InCanExecuteDelegate)
```

AST · строки 91–95

```
92 Инициализирует — : Label(InLabel) , ExecuteDelegate(InExecuteDelegate) , CanExecuteDelegate(InCanExecuteDelegate)
95 Пустое тело функции.
```

<a id="sym-1450435"></a>

## ULandscapeEditLayerBase::FEditLayerAction::GetLabel

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 97 · function

```
const FText & ULandscapeEditLayerBase::FEditLayerAction::GetLabel() const
```

Границы Ctags · строки 97–97

```
97 Возвращает Label
```

<a id="sym-1450436"></a>

## ULandscapeEditLayerBase::FEditLayerAction::GetExecuteDelegate

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 98 · function

```
const FExecuteDelegate & ULandscapeEditLayerBase::FEditLayerAction::GetExecuteDelegate() const
```

Границы Ctags · строки 98–98

```
98 Возвращает ExecuteDelegate
```

<a id="sym-1450437"></a>

## ULandscapeEditLayerBase::FEditLayerAction::GetCanExecuteDelegate

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 99 · function

```
const FCanExecuteDelegate & ULandscapeEditLayerBase::FEditLayerAction::GetCanExecuteDelegate() const
```

Границы Ctags · строки 99–99

```
99 Возвращает CanExecuteDelegate
```

<a id="sym-1450438"></a>

## ULandscapeEditLayerBase::SupportsTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 112 · prototype

```
bool ULandscapeEditLayerBase::SupportsTargetType(ELandscapeToolTargetType InType) const
```

Явное объявление · строки 112–112

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1450439"></a>

## ULandscapeEditLayerBase::NeedsPersistentTextures

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 118 · prototype

```
bool ULandscapeEditLayerBase::NeedsPersistentTextures() const
```

Явное объявление · строки 118–118

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1450440"></a>

## ULandscapeEditLayerBase::SupportsEditingTools

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 124 · prototype

```
bool ULandscapeEditLayerBase::SupportsEditingTools() const
```

Явное объявление · строки 124–124

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1450441"></a>

## ULandscapeEditLayerBase::SupportsMultiple

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 130 · prototype

```
bool ULandscapeEditLayerBase::SupportsMultiple() const
```

Явное объявление · строки 130–130

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1450442"></a>

## ULandscapeEditLayerBase::SupportsBeingCollapsedAway

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 136 · prototype

```
bool ULandscapeEditLayerBase::SupportsBeingCollapsedAway() const
```

Явное объявление · строки 136–136

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1450443"></a>

## ULandscapeEditLayerBase::SupportsCollapsingTo

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 142 · prototype

```
bool ULandscapeEditLayerBase::SupportsCollapsingTo() const
```

Явное объявление · строки 142–142

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1450444"></a>

## ULandscapeEditLayerBase::SupportsBlueprintBrushes

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 148 · prototype

```
bool ULandscapeEditLayerBase::SupportsBlueprintBrushes() const
```

Явное объявление · строки 148–148

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1450445"></a>

## ULandscapeEditLayerBase::GetDefaultName

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 154 · prototype

```
FString ULandscapeEditLayerBase::GetDefaultName() const
```

Явное объявление · строки 154–154

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1450446"></a>

## ULandscapeEditLayerBase::SupportsAlphaForTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 162 · prototype

```
bool ULandscapeEditLayerBase::SupportsAlphaForTargetType(ELandscapeToolTargetType InType) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452545)

Комментарий исходника

```
@param InType : tool target type (Heightmap, Weightmap, Visibility) 
@return true if the layer supports alpha for a given target type
```

<a id="sym-1450447"></a>

## ULandscapeEditLayerBase::SetAlphaForTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 171 · prototype

```
void ULandscapeEditLayerBase::SetAlphaForTargetType(ELandscapeToolTargetType InType,float InNewValue,bool bInModify,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452546)

Комментарий исходника

```
Sets the alpha value for a given target type
@param InType : the type of target (Heightmap, Weightmap) on which to set the alpha
@param InNewValue : the new alpha value
@param bInModify : true when Modify() needs to be called
@param InChangeType : type of change (normal, interactive, ...)
```

<a id="sym-1450448"></a>

## ULandscapeEditLayerBase::GetAlphaForTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 178 · prototype

```
float ULandscapeEditLayerBase::GetAlphaForTargetType(ELandscapeToolTargetType InType) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452547)

Комментарий исходника

```
Gets the alpha value for a given target type
@param InType : tool target type (Heightmap, Weightmap, Visibility) 
@return the alpha value for a given target type
```

<a id="sym-1450449"></a>

## ULandscapeEditLayerBase::GetAlphaRangeForTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 183 · prototype

```
FFloatInterval ULandscapeEditLayerBase::GetAlphaRangeForTargetType(ELandscapeToolTargetType InType) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452550)

Комментарий исходника

```
@return the valid alpha value interval for a given target type
```

<a id="sym-1450450"></a>

## ULandscapeEditLayerBase::SetGuid

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 190 · prototype

```
void ULandscapeEditLayerBase::SetGuid(const FGuid & InGuid,bool bInModify)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452551)

Комментарий исходника

```
Sets the layer's Guid value
@param InGuid : the new Guid value
@param bInModify : true when Modify() needs to be called
```

<a id="sym-1450451"></a>

## ULandscapeEditLayerBase::GetGuid

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 192 · prototype

```
const FGuid & ULandscapeEditLayerBase::GetGuid() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452552)

<a id="sym-1450452"></a>

## ULandscapeEditLayerBase::SetName

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 199 · prototype

```
void ULandscapeEditLayerBase::SetName(FName InName,bool bInModify)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452553)

Комментарий исходника

```
Sets the layer's Name value
@param InName : the new Name value
@param bInModify : true when Modify() needs to be called
```

<a id="sym-1450453"></a>

## ULandscapeEditLayerBase::GetName

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 201 · prototype

```
FName ULandscapeEditLayerBase::GetName() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452554)

<a id="sym-1450454"></a>

## ULandscapeEditLayerBase::SetVisible

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 208 · prototype

```
void ULandscapeEditLayerBase::SetVisible(bool bInVisible,bool bInModify)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452555)

Комментарий исходника

```
Sets the layer's visibility value
@param bInVisible : true to set visible, false to set invisible
@param bInModify : true when Modify() needs to be called
```

<a id="sym-1450455"></a>

## ULandscapeEditLayerBase::IsVisible

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 210 · prototype

```
bool ULandscapeEditLayerBase::IsVisible() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452556)

<a id="sym-1450456"></a>

## ULandscapeEditLayerBase::SetLocked

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 217 · prototype

```
void ULandscapeEditLayerBase::SetLocked(bool bInLocked,bool bInModify)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452557)

Комментарий исходника

```
Sets the layer's locked value 
@param bInLocked : true to lock layer, false to unlock
@param bInModify : true when Modify() needs to be called
```

<a id="sym-1450457"></a>

## ULandscapeEditLayerBase::IsLocked

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 219 · prototype

```
bool ULandscapeEditLayerBase::IsLocked() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452558)

<a id="sym-1450458"></a>

## ULandscapeEditLayerBase::GetBlendMode

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 225 · prototype

```
UE_INTERNAL ELandscapeBlendMode ULandscapeEditLayerBase::GetBlendMode() const
```

Комментарий исходника

```
@return the layer's BlendMode - LSBM_AdditiveBlend by default
Marked as UE_INTERNAL to prevent external usage before blend refactor with the introduction of blend groups and premultiplied alpha blending
```

<a id="sym-1450459"></a>

## ULandscapeEditLayerBase::RemoveAndCopyWeightmapAllocationLayerBlend

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 234 · prototype

```
UE_INTERNAL bool ULandscapeEditLayerBase::RemoveAndCopyWeightmapAllocationLayerBlend(TObjectPtr<ULandscapeLayerInfoObject> InKey,bool & bOutValue,bool bInModify)
```

Комментарий исходника

```
Remove and Copy a weightmap layer allocation for a given LayerInfoObj
@param InKey : the ULandscapeLayerInfoObj key to be removed
@param bOutValue: the layer allocation value stored in the map for InKey
@param bInModify : true when Modify() needs to be called
Marked as UE_INTERNAL to prevent external usage before blend refactor with the introduction of blend groups and premultiplied alpha blending
```

<a id="sym-1450460"></a>

## ULandscapeEditLayerBase::AddOrUpdateWeightmapAllocationLayerBlend

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 243 · prototype

```
UE_INTERNAL void ULandscapeEditLayerBase::AddOrUpdateWeightmapAllocationLayerBlend(TObjectPtr<ULandscapeLayerInfoObject> InKey,bool InValue,bool bInModify)
```

Комментарий исходника

```
Updates the value of an existing layer allocation or adds a weightmap layer allocation if no entry is found
@param InKey : the ULandscapeLayerInfoObj map key
@param bInValue: the new allocation value
@param bInModify : true when Modify() needs to be called
Marked as UE_INTERNAL to prevent external usage before blend refactor with the introduction of blend groups and premultiplied alpha blending
```

<a id="sym-1450461"></a>

## ULandscapeEditLayerBase::GetWeightmapLayerAllocationBlend

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 249 · prototype

```
UE_INTERNAL const TMap<TObjectPtr<ULandscapeLayerInfoObject>,bool> & ULandscapeEditLayerBase::GetWeightmapLayerAllocationBlend() const
```

Комментарий исходника

```
@return the layer's weightmap layer allocation blend map. Layers do not have an entry in the map until a user sets the blend mode (selects Subtractive)
Marked as UE_INTERNAL to prevent external usage before blend refactor with the introduction of blend groups and premultiplied alpha blending
```

<a id="sym-1450462"></a>

## ULandscapeEditLayerBase::SetWeightmapLayerAllocationBlend

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 257 · prototype

```
UE_INTERNAL void ULandscapeEditLayerBase::SetWeightmapLayerAllocationBlend(const TMap<TObjectPtr<ULandscapeLayerInfoObject>,bool> & InWeightmapLayerAllocationBlend,bool bInModify)
```

Комментарий исходника

```
Sets the layers WeightmapLayerAllocation map
@param InWeightmapLayerAllocationBlend : the new WeightmapLayerAllocation map
@param bInModify : true when Modify() needs to be called
Marked as UE_INTERNAL to prevent external usage before blend refactor with the introduction of blend groups and premultiplied alpha blending
```

<a id="sym-1450463"></a>

## ULandscapeEditLayerBase::GetNameBP

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 267 · prototype

```
FName ULandscapeEditLayerBase::GetNameBP() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452579)

Комментарий исходника

```
@return the name of the edit layer (editor-only : returns an invalid name at runtime)
```

<a id="sym-1450464"></a>

## ULandscapeEditLayerBase::GetActions

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 271 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FEditLayerAction> ULandscapeEditLayerBase::GetActions() const
```

Границы Ctags · строки 271–275

```
274 Возвращает {}
```

<a id="sym-1450465"></a>

## ULandscapeEditLayerBase::GetRenderDependencies

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 282 · function

```
void ULandscapeEditLayerBase::GetRenderDependencies(TSet<UObject * > & OutDependencies) const
```

AST · строки 282–283

```
283 Пустое тело функции.
```

<a id="sym-1450466"></a>

## ULandscapeEditLayerBase::OnLayerRemoved

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 288 · function

```
void ULandscapeEditLayerBase::OnLayerRemoved()
```

AST · строки 288–289

```
289 Пустое тело функции.
```

<a id="sym-1450467"></a>

## ULandscapeEditLayerBase::GetEditLayerRendererStates

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 295 · function

```
TArray<UE::Landscape::EditLayers::FEditLayerRendererState> ULandscapeEditLayerBase::GetEditLayerRendererStates(const UE::Landscape::EditLayers::FMergeContext * InMergeContext)
```

AST · строки 295–295

```
295 Возвращает {}
```

<a id="sym-1450468"></a>

## ULandscapeEditLayerBase::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 300 · prototype

```
ULandscapeEditLayerBase::DECLARE_MULTICAST_DELEGATE_OneParam(FOnLayerDataChanged,const FOnLandscapeEditLayerDataChangedParams &)
```

Явное объявление · строки 300–300

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLayerDataChanged,const FOnLandscapeEditLayerDataChangedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1450469"></a>

## ULandscapeEditLayerBase::OnLayerDataChanged

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 301 · function

```
FOnLayerDataChanged::RegistrationType & ULandscapeEditLayerBase::OnLayerDataChanged() const
```

Границы Ctags · строки 301–304

```
303 Возвращает OnLayerDataChangedDelegate
```

<a id="sym-1450470"></a>

## ULandscapeEditLayerBase::GetEnabledTargetTypeMask

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 309 · prototype

```
ELandscapeToolTargetTypeFlags ULandscapeEditLayerBase::GetEnabledTargetTypeMask() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452570)

Комментарий исходника

```
@return the mask of the target types currently enabled on this edit layer
```

<a id="sym-1450471"></a>

## ULandscapeEditLayerBase::PostLoad

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 315 · prototype

```
void ULandscapeEditLayerBase::PostLoad()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452568)

Комментарий исходника

```
Begin UObject implementation
```

<a id="sym-1450472"></a>

## ULandscapeEditLayerBase::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 316 · prototype

```
void ULandscapeEditLayerBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452565)

<a id="sym-1450473"></a>

## ULandscapeEditLayerBase::PostEditUndo

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 317 · prototype

```
void ULandscapeEditLayerBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452566)

<a id="sym-1450474"></a>

## ULandscapeEditLayerBase::CanEditChange

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 318 · prototype

```
bool ULandscapeEditLayerBase::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452567)

<a id="sym-1450475"></a>

## ULandscapeEditLayerBase::SetGuidInternal

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 324 · prototype

```
void ULandscapeEditLayerBase::SetGuidInternal(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452574)

Комментарий исходника

```
Setters for UPROPERTY (should be used for blueprint setters eventually) :
```

<a id="sym-1450476"></a>

## ULandscapeEditLayerBase::SetNameInternal

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 325 · prototype

```
void ULandscapeEditLayerBase::SetNameInternal(FName InName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452575)

<a id="sym-1450477"></a>

## ULandscapeEditLayerBase::SetVisibleInternal

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 326 · prototype

```
void ULandscapeEditLayerBase::SetVisibleInternal(bool bInVisible)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452576)

<a id="sym-1450478"></a>

## ULandscapeEditLayerBase::SetLockedInternal

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 327 · prototype

```
void ULandscapeEditLayerBase::SetLockedInternal(bool bInLocked)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452577)

<a id="sym-1450479"></a>

## ULandscapeEditLayerBase::SetHeightmapAlphaInternal

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 328 · prototype

```
void ULandscapeEditLayerBase::SetHeightmapAlphaInternal(float InNewValue)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452572)

<a id="sym-1450480"></a>

## ULandscapeEditLayerBase::SetWeightmapAlphaInternal

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 329 · prototype

```
void ULandscapeEditLayerBase::SetWeightmapAlphaInternal(float InNewValue)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452573)

<a id="sym-1450481"></a>

## ULandscapeEditLayerBase::SetWeightmapLayerAllocationBlendInternal

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 331 · prototype

```
UE_INTERNAL void ULandscapeEditLayerBase::SetWeightmapLayerAllocationBlendInternal(const TMap<TObjectPtr<ULandscapeLayerInfoObject>,bool> & InWeightmapLayerAllocationBlend)
```

Комментарий исходника

```
Marked as UE_INTERNAL to prevent external usage before blend refactor with the introduction of blend groups and premultiplied alpha blending
```

<a id="sym-1450482"></a>

## ULandscapeEditLayerBase::GetAlphaForTargetTypeRef

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 336 · prototype

```
float & ULandscapeEditLayerBase::GetAlphaForTargetTypeRef(ELandscapeToolTargetType InType)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452548)

Комментарий исходника

```
Internal function that returns a reference to the alpha value corresponding to a given target type (HeightmapAlpha, WeightmapAlpha, ...)
```

<a id="sym-1450483"></a>

## ULandscapeEditLayerBase::GetAlphaPropertyForTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 338 · prototype

```
FProperty * ULandscapeEditLayerBase::GetAlphaPropertyForTargetType(ELandscapeToolTargetType InType) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452549)

Комментарий исходника

```
Internal function that returns the alpha FProperty corresponding to a given target type (HeightmapAlpha, WeightmapAlpha, ...)
```

<a id="sym-1450484"></a>

## ULandscapeEditLayerBase::BroadcastOnLayerDataChanged

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 340 · prototype

```
void ULandscapeEditLayerBase::BroadcastOnLayerDataChanged(const FPropertyChangedEvent & InPropertyChangeEvent,bool bInUserTriggered,bool bRequiresLandscapeUpdate,bool bInHasValueChanged)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452569)

Комментарий исходника

```
Internal function meant to be called whenever the edit layer data changes, broadcast the OnLayerDataChanged event
```

<a id="sym-1450485"></a>

## ULandscapeEditLayerBase::SetBackPointer

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 369 · prototype

```
void ULandscapeEditLayerBase::SetBackPointer(ALandscape * Landscape)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452571)

<a id="sym-1450486"></a>

## ULandscapeEditLayerPersistent::NeedsPersistentTextures

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 389 · function

```
bool ULandscapeEditLayerPersistent::NeedsPersistentTextures() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 389–389

```
389 Возвращает true
```

<a id="sym-1450487"></a>

## ULandscapeEditLayerPersistent::SupportsCollapsingTo

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 390 · function

```
bool ULandscapeEditLayerPersistent::SupportsCollapsingTo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 390–390

```
390 Возвращает true
```

<a id="sym-1450488"></a>

## ULandscapeEditLayerPersistent::SupportsBlueprintBrushes

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 391 · function

```
bool ULandscapeEditLayerPersistent::SupportsBlueprintBrushes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 391–391

```
391 Возвращает false
```

<a id="sym-1450489"></a>

## ULandscapeEditLayerPersistent::GetRendererStateInfo

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 396 · prototype

```
void ULandscapeEditLayerPersistent::GetRendererStateInfo(const UE::Landscape::EditLayers::FMergeContext * InMergeContext,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutSupportedTargetTypeState,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutEnabledTargetTypeState,TArray<UE::Landscape::EditLayers::FTargetLayerGroup> & OutTargetLayerGroups) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452896)

Комментарий исходника

```
~ Begin ILandscapeEditLayerRenderer implementation
```

<a id="sym-1450490"></a>

## ULandscapeEditLayerPersistent::GetRenderFlags

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 398 · prototype

```
UE::Landscape::EditLayers::ERenderFlags ULandscapeEditLayerPersistent::GetRenderFlags(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452897)

<a id="sym-1450491"></a>

## ULandscapeEditLayerPersistent::GetRenderItems

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 399 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> ULandscapeEditLayerPersistent::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452898)

<a id="sym-1450492"></a>

## ULandscapeEditLayerPersistent::RenderLayer

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 400 · prototype

```
bool ULandscapeEditLayerPersistent::RenderLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452899)

<a id="sym-1450493"></a>

## ULandscapeEditLayerPersistent::BlendLayer

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 401 · prototype

```
void ULandscapeEditLayerPersistent::BlendLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452905)

<a id="sym-1450494"></a>

## ULandscapeEditLayerPersistent::GetEditLayerRendererDebugName

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 402 · prototype

```
FString ULandscapeEditLayerPersistent::GetEditLayerRendererDebugName() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452906)

<a id="sym-1450495"></a>

## ULandscapeEditLayer::SupportsTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 417 · prototype

```
bool ULandscapeEditLayer::SupportsTargetType(ELandscapeToolTargetType InType) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452580)

Комментарий исходника

```
Begin ULandscapeEditLayerBase implementation
```

<a id="sym-1450496"></a>

## ULandscapeEditLayer::SupportsEditingTools

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 418 · function

```
bool ULandscapeEditLayer::SupportsEditingTools() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 418–418

```
418 Возвращает true
```

<a id="sym-1450497"></a>

## ULandscapeEditLayer::SupportsMultiple

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 419 · function

```
bool ULandscapeEditLayer::SupportsMultiple() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 419–419

```
419 Возвращает true
```

<a id="sym-1450498"></a>

## ULandscapeEditLayer::SupportsBeingCollapsedAway

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 420 · function

```
bool ULandscapeEditLayer::SupportsBeingCollapsedAway() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 420–420

```
420 Возвращает true
```

<a id="sym-1450499"></a>

## ULandscapeEditLayer::SupportsBlueprintBrushes

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 421 · function

```
bool ULandscapeEditLayer::SupportsBlueprintBrushes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 421–421

```
421 Возвращает true
```

<a id="sym-1450500"></a>

## ULandscapeEditLayer::GetDefaultName

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 422 · function

```
FString ULandscapeEditLayer::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает TEXT("Layer")
```

<a id="sym-1450501"></a>

## ULandscapeEditLayerProcedural::SupportsEditingTools

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 439 · function

```
bool ULandscapeEditLayerProcedural::SupportsEditingTools() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 439–439

```
439 Возвращает false
```

<a id="sym-1450502"></a>

## ULandscapeEditLayerProcedural::SupportsCollapsingTo

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 440 · function

```
bool ULandscapeEditLayerProcedural::SupportsCollapsingTo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 440–440

```
440 Возвращает false
```

<a id="sym-1450503"></a>

## ULandscapeEditLayerProcedural::SupportsBeingCollapsedAway

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 441 · function

```
bool ULandscapeEditLayerProcedural::SupportsBeingCollapsedAway() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 441–441

```
441 Возвращает false
```

<a id="sym-1450504"></a>

## ULandscapeEditLayerProcedural::SupportsBlueprintBrushes

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 442 · function

```
bool ULandscapeEditLayerProcedural::SupportsBlueprintBrushes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 442–442

```
442 Возвращает false
```

<a id="sym-1450505"></a>

## ULandscapeEditLayerSplines::SupportsEditingTools

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 456 · function

```
bool ULandscapeEditLayerSplines::SupportsEditingTools() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 456–456

```
456 Возвращает false
```

<a id="sym-1450506"></a>

## ULandscapeEditLayerSplines::SupportsTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 457 · prototype

```
bool ULandscapeEditLayerSplines::SupportsTargetType(ELandscapeToolTargetType InType) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452581)

<a id="sym-1450507"></a>

## ULandscapeEditLayerSplines::NeedsPersistentTextures

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 458 · function

```
bool ULandscapeEditLayerSplines::NeedsPersistentTextures() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 458–458

```
458 Возвращает true
```

<a id="sym-1450508"></a>

## ULandscapeEditLayerSplines::SupportsMultiple

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 459 · function

```
bool ULandscapeEditLayerSplines::SupportsMultiple() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 459–459

```
459 Возвращает false
```

<a id="sym-1450509"></a>

## ULandscapeEditLayerSplines::SupportsBeingCollapsedAway

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 460 · function

```
bool ULandscapeEditLayerSplines::SupportsBeingCollapsedAway() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 460–460

```
460 Возвращает false
```

<a id="sym-1450510"></a>

## ULandscapeEditLayerSplines::GetDefaultName

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 461 · function

```
FString ULandscapeEditLayerSplines::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Splines". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает TEXT("Splines")
```

<a id="sym-1450511"></a>

## ULandscapeEditLayerSplines::GetBlendMode

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 463 · function

```
ELandscapeBlendMode ULandscapeEditLayerSplines::GetBlendMode() const
```

AST · строки 463–463

```
463 Возвращает ELandscapeBlendMode::LSBM_AlphaBlend
```

<a id="sym-1450512"></a>

## ULandscapeEditLayerSplines::SupportsAlphaForTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 464 · function

```
bool ULandscapeEditLayerSplines::SupportsAlphaForTargetType(ELandscapeToolTargetType InType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 464–464

```
464 Возвращает false
```

<a id="sym-1450513"></a>

## ULandscapeEditLayerSplines::GetAlphaForTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 465 · function

```
float ULandscapeEditLayerSplines::GetAlphaForTargetType(ELandscapeToolTargetType InType) const
```

AST · строки 465–465

```
465 Возвращает 1.0f
```

<a id="sym-1450514"></a>

## ULandscapeEditLayerSplines::SetAlphaForTargetType

Source/Runtime/Landscape/Classes/LandscapeEditLayer.h, строка 466 · function

```
void ULandscapeEditLayerSplines::SetAlphaForTargetType(ELandscapeToolTargetType InType,float InNewValue,bool bInModify,EPropertyChangeType::Type InChangeType)
```

Границы Ctags · строки 466–466

```
466 Пустое тело функции.
```

<a id="sym-1450515"></a>

## FGizmoSelectData::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 43 · prototype

```
FGizmoSelectData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450516"></a>

## FGizmoSelectData::FGizmoSelectData

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 55 · function

```
FGizmoSelectData::FGizmoSelectData()
```

Границы Ctags · строки 55–62

```
61 Пустое тело функции.
```

<a id="sym-1450517"></a>

## ALandscapeGizmoActiveActor::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 132 · prototype

```
void ALandscapeGizmoActiveActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453236)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1450518"></a>

## ALandscapeGizmoActiveActor::PostEditMove

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 133 · prototype

```
void ALandscapeGizmoActiveActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453237)

<a id="sym-1450519"></a>

## ALandscapeGizmoActiveActor::SnapToLandscapeGrid

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 136 · prototype

```
FVector ALandscapeGizmoActiveActor::SnapToLandscapeGrid(const FVector & GizmoLocation) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453238)

<a id="sym-1450520"></a>

## ALandscapeGizmoActiveActor::SnapToLandscapeGrid

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 137 · prototype

```
FRotator ALandscapeGizmoActiveActor::SnapToLandscapeGrid(const FRotator & GizmoRotation) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453240)

<a id="sym-1450521"></a>

## ALandscapeGizmoActiveActor::EditorApplyTranslation

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 139 · prototype

```
void ALandscapeGizmoActiveActor::EditorApplyTranslation(const FVector & DeltaTranslation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453239)

<a id="sym-1450522"></a>

## ALandscapeGizmoActiveActor::EditorApplyRotation

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 140 · prototype

```
void ALandscapeGizmoActiveActor::EditorApplyRotation(const FRotator & DeltaRotation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453241)

<a id="sym-1450523"></a>

## ALandscapeGizmoActiveActor::EditorApplyScale

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 141 · prototype

```
void ALandscapeGizmoActiveActor::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453242)

<a id="sym-1450524"></a>

## ALandscapeGizmoActiveActor::SpawnGizmoActor

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 148 · prototype

```
ALandscapeGizmoActor * ALandscapeGizmoActiveActor::SpawnGizmoActor()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453243)

Комментарий исходника

```
Whenever the decal actor has moved:
 - Copy the actor rot/pos info over to the decal component
 - Trigger updates on the decal component to recompute its matrices and generate new geometry.
```

<a id="sym-1450525"></a>

## ALandscapeGizmoActiveActor::ClearGizmoData

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 151 · prototype

```
void ALandscapeGizmoActiveActor::ClearGizmoData()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453245)

Комментарий исходника

```
@todo document
```

<a id="sym-1450526"></a>

## ALandscapeGizmoActiveActor::FitToSelection

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 154 · prototype

```
void ALandscapeGizmoActiveActor::FitToSelection()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453246)

Комментарий исходника

```
@todo document
```

<a id="sym-1450527"></a>

## ALandscapeGizmoActiveActor::FitMinMaxHeight

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 157 · prototype

```
void ALandscapeGizmoActiveActor::FitMinMaxHeight()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453247)

Комментарий исходника

```
@todo document
```

<a id="sym-1450528"></a>

## ALandscapeGizmoActiveActor::SetTargetLandscape

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 160 · prototype

```
void ALandscapeGizmoActiveActor::SetTargetLandscape(ULandscapeInfo * LandscapeInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453244)

Комментарий исходника

```
@todo document
```

<a id="sym-1450529"></a>

## ALandscapeGizmoActiveActor::CalcNormal

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 163 · prototype

```
void ALandscapeGizmoActiveActor::CalcNormal()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453251)

Комментарий исходника

```
@todo document
```

<a id="sym-1450530"></a>

## ALandscapeGizmoActiveActor::SampleData

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 166 · prototype

```
void ALandscapeGizmoActiveActor::SampleData(int32 SizeX,int32 SizeY)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453252)

Комментарий исходника

```
@todo document
```

<a id="sym-1450531"></a>

## ALandscapeGizmoActiveActor::ExportToClipboard

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 169 · prototype

```
void ALandscapeGizmoActiveActor::ExportToClipboard()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453255)

Комментарий исходника

```
@todo document
```

<a id="sym-1450532"></a>

## ALandscapeGizmoActiveActor::ImportFromClipboard

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 172 · prototype

```
void ALandscapeGizmoActiveActor::ImportFromClipboard()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453256)

Комментарий исходника

```
@todo document
```

<a id="sym-1450533"></a>

## ALandscapeGizmoActiveActor::Import

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 175 · prototype

```
void ALandscapeGizmoActiveActor::Import(int32 VertsX,int32 VertsY,uint16 * HeightData,TArray<ULandscapeLayerInfoObject * > ImportLayerInfos,uint8 * LayerDataPointers[])
```

[Разбор связанной реализации](symbols-1454.md#sym-1453253)

Комментарий исходника

```
@todo document
```

<a id="sym-1450534"></a>

## ALandscapeGizmoActiveActor::Export

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 178 · prototype

```
void ALandscapeGizmoActiveActor::Export(int32 Index,TArray<FString> & Filenames)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453254)

Комментарий исходника

```
@todo document
```

<a id="sym-1450535"></a>

## ALandscapeGizmoActiveActor::GetNormalizedHeight

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 181 · prototype

```
float ALandscapeGizmoActiveActor::GetNormalizedHeight(uint16 LandscapeHeight) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453248)

Комментарий исходника

```
@todo document
```

<a id="sym-1450536"></a>

## ALandscapeGizmoActiveActor::GetLandscapeHeight

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 184 · prototype

```
float ALandscapeGizmoActiveActor::GetLandscapeHeight(float NormalizedHeight) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453250)

Комментарий исходника

```
@todo document
```

<a id="sym-1450537"></a>

## ALandscapeGizmoActiveActor::GetWidth

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 187 · function

```
float ALandscapeGizmoActiveActor::GetWidth() const
```

AST · строки 187–190

```
189 Возвращает static_cast<float>(Width * GetRootComponent()->GetRelativeScale3D().X)
```

<a id="sym-1450538"></a>

## ALandscapeGizmoActiveActor::GetHeight

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 193 · function

```
float ALandscapeGizmoActiveActor::GetHeight() const
```

AST · строки 193–196

```
195 Возвращает static_cast<float>(Height * GetRootComponent()->GetRelativeScale3D().Y)
```

<a id="sym-1450539"></a>

## ALandscapeGizmoActiveActor::GetLength

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 199 · function

```
float ALandscapeGizmoActiveActor::GetLength() const
```

AST · строки 199–202

```
201 Возвращает static_cast<float>(LengthZ * GetRootComponent()->GetRelativeScale3D().Z)
```

<a id="sym-1450540"></a>

## ALandscapeGizmoActiveActor::SetLength

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 205 · function

```
void ALandscapeGizmoActiveActor::SetLength(float WorldLength)
```

AST · строки 205–208

```
207 Записывает в LengthZ значение static_cast<float>(WorldLength / GetRootComponent()->GetRelativeScale3D().Z)
```

<a id="sym-1450541"></a>

## ALandscapeGizmoActiveActor::GetWorldHeight

Source/Runtime/Landscape/Classes/LandscapeGizmoActiveActor.h, строка 214 · prototype

```
float ALandscapeGizmoActiveActor::GetWorldHeight(float NormalizedHeight) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453249)

Комментарий исходника

```
@todo document
```

<a id="sym-1450542"></a>

## ALandscapeGizmoActor::ShouldExport

Source/Runtime/Landscape/Classes/LandscapeGizmoActor.h, строка 49 · function

```
bool ALandscapeGizmoActor::ShouldExport()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-1450543"></a>

## ALandscapeGizmoActor::Duplicate

Source/Runtime/Landscape/Classes/LandscapeGizmoActor.h, строка 50 · prototype

```
void ALandscapeGizmoActor::Duplicate(ALandscapeGizmoActor * Gizmo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453233)

<a id="sym-1450544"></a>

## ALandscapeGizmoActor::EditorCanAttachTo

Source/Runtime/Landscape/Classes/LandscapeGizmoActor.h, строка 52 · function

```
bool ALandscapeGizmoActor::EditorCanAttachTo(const AActor * InParent,FText & OutReason) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1450545"></a>

## ALandscapeGizmoActor::IsLevelBoundsRelevant

Source/Runtime/Landscape/Classes/LandscapeGizmoActor.h, строка 58 · function

```
bool ALandscapeGizmoActor::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1450546"></a>

## ALandscapeGizmoActor::GetSpriteComponent

Source/Runtime/Landscape/Classes/LandscapeGizmoActor.h, строка 63 · prototype

```
UBillboardComponent * ALandscapeGizmoActor::GetSpriteComponent() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453257)

Комментарий исходника

```
Returns SpriteComponent subobject *
```

<a id="sym-1450547"></a>

## ULandscapeGizmoRenderComponent::CreateSceneProxy

Source/Runtime/Landscape/Classes/LandscapeGizmoRenderComponent.h, строка 19 · prototype

```
FPrimitiveSceneProxy * ULandscapeGizmoRenderComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453228)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-1450548"></a>

## ULandscapeGizmoRenderComponent::GetUsedMaterials

Source/Runtime/Landscape/Classes/LandscapeGizmoRenderComponent.h, строка 21 · prototype

```
void ULandscapeGizmoRenderComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453229)

<a id="sym-1450549"></a>

## ULandscapeGizmoRenderComponent::CalcBounds

Source/Runtime/Landscape/Classes/LandscapeGizmoRenderComponent.h, строка 25 · prototype

```
FBoxSphereBounds ULandscapeGizmoRenderComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453230)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-1450550"></a>

## FGrassVariety::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeGrassType.h, строка 33 · prototype

```
FGrassVariety::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450551"></a>

## FGrassVariety::IsGrassQualityLevelEnable

Source/Runtime/Landscape/Classes/LandscapeGrassType.h, строка 160 · prototype

```
UE_API bool FGrassVariety::IsGrassQualityLevelEnable() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453309)

<a id="sym-1450552"></a>

## FGrassVariety::GetStartCullDistance

Source/Runtime/Landscape/Classes/LandscapeGrassType.h, строка 162 · prototype

```
UE_API int32 FGrassVariety::GetStartCullDistance() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453310)

<a id="sym-1450553"></a>

## FGrassVariety::GetEndCullDistance

Source/Runtime/Landscape/Classes/LandscapeGrassType.h, строка 164 · prototype

```
UE_API int32 FGrassVariety::GetEndCullDistance() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453311)

<a id="sym-1450554"></a>

## FGrassVariety::GetDensity

Source/Runtime/Landscape/Classes/LandscapeGrassType.h, строка 166 · prototype

```
UE_API float FGrassVariety::GetDensity() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453312)

<a id="sym-1450555"></a>

## ULandscapeGrassType::PostLoad

Source/Runtime/Landscape/Classes/LandscapeGrassType.h, строка 204 · prototype

```
void ULandscapeGrassType::PostLoad()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453314)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1450556"></a>

## ULandscapeGrassType::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeGrassType.h, строка 206 · prototype

```
void ULandscapeGrassType::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453315)

<a id="sym-1450557"></a>

## ULandscapeGrassType::ComputeStateHash

Source/Runtime/Landscape/Classes/LandscapeGrassType.h, строка 210 · prototype

```
uint32 ULandscapeGrassType::ComputeStateHash()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453316)

<a id="sym-1450558"></a>

## ULandscapeGrassType::GetGrassNameFallback

Source/Runtime/Landscape/Classes/LandscapeGrassType.h, строка 217 · function

```
FName ULandscapeGrassType::GetGrassNameFallback() const
```

Возвращает результат GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–221

```
220 Возвращает GetFName()
```

<a id="sym-1450559"></a>

## ULandscapeHeightfieldCollisionComponent::ULandscapeHeightfieldCollisionComponent

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 47 · prototype

```
ULandscapeHeightfieldCollisionComponent::ULandscapeHeightfieldCollisionComponent(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451988)

<a id="sym-1450560"></a>

## ULandscapeHeightfieldCollisionComponent::~ULandscapeHeightfieldCollisionComponent

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 48 · prototype

```
ULandscapeHeightfieldCollisionComponent::~ULandscapeHeightfieldCollisionComponent()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451989)

<a id="sym-1450561"></a>

## ULandscapeHeightfieldCollisionComponent::GetRenderComponent

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 106 · prototype

```
ULandscapeComponent * ULandscapeHeightfieldCollisionComponent::GetRenderComponent() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451990)

Комментарий исходника

```
Returns associated landscape component
```

<a id="sym-1450562"></a>

## ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::FHeightfieldGeometryRef

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 120 · prototype

```
ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::FHeightfieldGeometryRef(FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451912)

<a id="sym-1450563"></a>

## ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::~FHeightfieldGeometryRef

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 121 · prototype

```
ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::~FHeightfieldGeometryRef()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451913)

<a id="sym-1450564"></a>

## ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::GetResourceSizeEx

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 123 · prototype

```
void ULandscapeHeightfieldCollisionComponent::FHeightfieldGeometryRef::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451914)

<a id="sym-1450565"></a>

## ULandscapeHeightfieldCollisionComponent::OnCreatePhysicsState

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 202 · prototype

```
void ULandscapeHeightfieldCollisionComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451927)

<a id="sym-1450566"></a>

## ULandscapeHeightfieldCollisionComponent::OnDestroyPhysicsState

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 203 · prototype

```
void ULandscapeHeightfieldCollisionComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451930)

<a id="sym-1450567"></a>

## ULandscapeHeightfieldCollisionComponent::ApplyWorldOffset

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 206 · prototype

```
void ULandscapeHeightfieldCollisionComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451931)

<a id="sym-1450568"></a>

## ULandscapeHeightfieldCollisionComponent::DestroyComponent

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 210 · prototype

```
void ULandscapeHeightfieldCollisionComponent::DestroyComponent(bool bPromoteChildren=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451955)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-1450569"></a>

## ULandscapeHeightfieldCollisionComponent::CalcBounds

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 211 · prototype

```
FBoxSphereBounds ULandscapeHeightfieldCollisionComponent::CalcBounds(const FTransform & BoundTransform) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451956)

<a id="sym-1450570"></a>

## ULandscapeHeightfieldCollisionComponent::GetCollisionEnabled

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 213 · prototype

```
ECollisionEnabled::Type ULandscapeHeightfieldCollisionComponent::GetCollisionEnabled() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451922)

<a id="sym-1450571"></a>

## ULandscapeHeightfieldCollisionComponent::GetCollisionResponseToChannel

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 214 · prototype

```
ECollisionResponse ULandscapeHeightfieldCollisionComponent::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451923)

<a id="sym-1450572"></a>

## ULandscapeHeightfieldCollisionComponent::GetCollisionObjectType

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 215 · prototype

```
ECollisionChannel ULandscapeHeightfieldCollisionComponent::GetCollisionObjectType() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451924)

<a id="sym-1450573"></a>

## ULandscapeHeightfieldCollisionComponent::GetCollisionResponseToChannels

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 216 · prototype

```
const FCollisionResponseContainer & ULandscapeHeightfieldCollisionComponent::GetCollisionResponseToChannels() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451925)

<a id="sym-1450574"></a>

## ULandscapeHeightfieldCollisionComponent::OnRegister

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 217 · prototype

```
void ULandscapeHeightfieldCollisionComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451920)

<a id="sym-1450575"></a>

## ULandscapeHeightfieldCollisionComponent::OnUnregister

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 218 · prototype

```
void ULandscapeHeightfieldCollisionComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451921)

<a id="sym-1450576"></a>

## ULandscapeHeightfieldCollisionComponent::AllowsAsyncPhysicsStateCreation

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 219 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::AllowsAsyncPhysicsStateCreation() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451926)

<a id="sym-1450577"></a>

## ULandscapeHeightfieldCollisionComponent::DoCustomNavigableGeometryExport

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 223 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451970)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-1450578"></a>

## ULandscapeHeightfieldCollisionComponent::IsShown

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 224 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451969)

<a id="sym-1450579"></a>

## ULandscapeHeightfieldCollisionComponent::SupportsGatheringGeometrySlices

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 228 · function

```
bool ULandscapeHeightfieldCollisionComponent::SupportsGatheringGeometrySlices() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 228–228

```
228 Возвращает true
```

<a id="sym-1450580"></a>

## ULandscapeHeightfieldCollisionComponent::GatherGeometrySlice

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 229 · prototype

```
void ULandscapeHeightfieldCollisionComponent::GatherGeometrySlice(FNavigableGeometryExport & GeomExport,const FBox & SliceBox) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451971)

<a id="sym-1450581"></a>

## ULandscapeHeightfieldCollisionComponent::GetGeometryGatheringMode

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 230 · prototype

```
ENavDataGatheringMode ULandscapeHeightfieldCollisionComponent::GetGeometryGatheringMode() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451972)

<a id="sym-1450582"></a>

## ULandscapeHeightfieldCollisionComponent::PrepareGeometryExportSync

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 231 · prototype

```
void ULandscapeHeightfieldCollisionComponent::PrepareGeometryExportSync()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451973)

<a id="sym-1450583"></a>

## ULandscapeHeightfieldCollisionComponent::Serialize

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 235 · prototype

```
void ULandscapeHeightfieldCollisionComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451968)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1450584"></a>

## ULandscapeHeightfieldCollisionComponent::BeginDestroy

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 236 · prototype

```
void ULandscapeHeightfieldCollisionComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451957)

<a id="sym-1450585"></a>

## ULandscapeHeightfieldCollisionComponent::GetResourceSizeEx

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 237 · prototype

```
void ULandscapeHeightfieldCollisionComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451999)

<a id="sym-1450586"></a>

## ULandscapeHeightfieldCollisionComponent::PostLoad

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 238 · prototype

```
void ULandscapeHeightfieldCollisionComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451974)

<a id="sym-1450587"></a>

## ULandscapeHeightfieldCollisionComponent::PreSave

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 239 · prototype

```
void ULandscapeHeightfieldCollisionComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451975)

<a id="sym-1450588"></a>

## ULandscapeHeightfieldCollisionComponent::NeedsLoadForClient

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 241 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::NeedsLoadForClient() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451976)

<a id="sym-1450589"></a>

## ULandscapeHeightfieldCollisionComponent::NeedsLoadForServer

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 242 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451977)

<a id="sym-1450590"></a>

## ULandscapeHeightfieldCollisionComponent::ExportCustomProperties

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 243 · prototype

```
void ULandscapeHeightfieldCollisionComponent::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451980)

<a id="sym-1450591"></a>

## ULandscapeHeightfieldCollisionComponent::ImportCustomProperties

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 244 · prototype

```
void ULandscapeHeightfieldCollisionComponent::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451981)

<a id="sym-1450592"></a>

## ULandscapeHeightfieldCollisionComponent::SpeculativelyLoadAsyncDDCCollsionData

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 248 · prototype

```
void ULandscapeHeightfieldCollisionComponent::SpeculativelyLoadAsyncDDCCollsionData()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451943)

Комментарий исходника

```
We speculatively async load collision object from DDC to remove hitch when streaming
```

<a id="sym-1450593"></a>

## ULandscapeHeightfieldCollisionComponent::GenerateCollisionObjects

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 253 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::GenerateCollisionObjects(const FName & Format,bool bUseDefaultMaterialOnly,Chaos::FHeightFieldPtr & OutHeightField,bool bGenerateSimpleCollision,Chaos::FHeightFieldPtr & OutSimpleHeightField,TArray<UPhysicalMaterial * > & InOutMaterials) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451950)

Комментарий исходника

```
Cooks raw height data into collision object binary stream
```

<a id="sym-1450594"></a>

## ULandscapeHeightfieldCollisionComponent::CookCollisionData

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 254 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::CookCollisionData(const FName & Format,bool bUseDefaultMaterialOnly,bool bCheckDDC,TArray<uint8> & OutCookedData,TArray<UPhysicalMaterial * > & InOutMaterials) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451951)

<a id="sym-1450595"></a>

## ULandscapeHeightfieldCollisionComponent::UpdateHeightfieldRegion

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 257 · prototype

```
void ULandscapeHeightfieldCollisionComponent::UpdateHeightfieldRegion(int32 ComponentX1,int32 ComponentY1,int32 ComponentX2,int32 ComponentY2)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451953)

Комментарий исходника

```
Modify a sub-region of the physics heightfield. Note that this does not update the physical material
```

<a id="sym-1450596"></a>

## ULandscapeHeightfieldCollisionComponent::ComputeCollisionHash

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 260 · prototype

```
uint32 ULandscapeHeightfieldCollisionComponent::ComputeCollisionHash() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451952)

Комментарий исходника

```
Computes a hash of all the data that will impact final collision
```

<a id="sym-1450597"></a>

## ULandscapeHeightfieldCollisionComponent::MarkAreaForSnapFoliageInstances

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 262 · prototype

```
void ULandscapeHeightfieldCollisionComponent::MarkAreaForSnapFoliageInstances(const FBox & InBox)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451962)

<a id="sym-1450598"></a>

## ULandscapeHeightfieldCollisionComponent::GetCollisionSampleInfo

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 272 · prototype

```
FCollisionSampleInfo ULandscapeHeightfieldCollisionComponent::GetCollisionSampleInfo() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451946)

<a id="sym-1450599"></a>

## ULandscapeHeightfieldCollisionComponent::MakeWriteRuntimeDataParams

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 292 · prototype

```
FWriteRuntimeDataParams ULandscapeHeightfieldCollisionComponent::MakeWriteRuntimeDataParams(bool bUseDefaultMaterialOnly) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451944)

Комментарий исходника

```
Set up params to call WriteRuntimeData using editor data members.
```

<a id="sym-1450600"></a>

## ULandscapeHeightfieldCollisionComponent::WriteRuntimeData

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 296 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::WriteRuntimeData(const FWriteRuntimeDataParams & Params,TArray<uint8> & OutHeightfieldData,TArray<UPhysicalMaterial * > & InOutMaterials) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451949)

Комментарий исходника

```
Writes to a cooked data buffer using raw heightfield data
```

<a id="sym-1450601"></a>

## ULandscapeHeightfieldCollisionComponent::GenerateCollisionData

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 298 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::GenerateCollisionData(const FWriteRuntimeDataParams & Params,Chaos::FHeightFieldPtr & OutHeightField,bool bGenerateSimpleCollision,Chaos::FHeightFieldPtr & OutSimpleHeightField,TArray<UPhysicalMaterial * > & InOutMaterials) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451947)

<a id="sym-1450602"></a>

## ULandscapeHeightfieldCollisionComponent::GetLandscapeInfo

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 301 · prototype

```
ULandscapeInfo * ULandscapeHeightfieldCollisionComponent::GetLandscapeInfo() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451983)

Комментарий исходника

```
Gets the landscape info object for this landscape
```

<a id="sym-1450603"></a>

## ULandscapeHeightfieldCollisionComponent::CreateSceneProxy

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 305 · prototype

```
FPrimitiveSceneProxy * ULandscapeHeightfieldCollisionComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451932)

Комментарий исходника

```
The scene proxy is only for debug purposes :
```

<a id="sym-1450604"></a>

## ULandscapeHeightfieldCollisionComponent::CreateCollisionObject

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 309 · prototype

```
void ULandscapeHeightfieldCollisionComponent::CreateCollisionObject()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451940)

Комментарий исходника

```
Creates collision object from a cooked collision data
```

<a id="sym-1450605"></a>

## ULandscapeHeightfieldCollisionComponent::CreateCollisionObject

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 312 · prototype

```
void ULandscapeHeightfieldCollisionComponent::CreateCollisionObject(bool bUseDefaultMaterialOnly,TArrayView<const uint16> Heights,TArrayView<const uint16> SimpleHeights,TArrayView<const uint8> PhysicalMaterialIds,TArrayView<const uint8> SimplePhysicalMaterialIds,TArrayView<const TObjectPtr<UPhysicalMaterial>> PhysicalMaterialObjects)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451942)

Комментарий исходника

```
Creates collision object from raw runtime data.  Data is assumed at this point to contain valid physical material indices with visibility layer set to 0xFF
```

<a id="sym-1450606"></a>

## ULandscapeHeightfieldCollisionComponent::GetLandscapeProxy

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 319 · prototype

```
ALandscapeProxy * ULandscapeHeightfieldCollisionComponent::GetLandscapeProxy() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451984)

Комментарий исходника

```
Return the landscape actor associated with this component.
```

<a id="sym-1450607"></a>

## ULandscapeHeightfieldCollisionComponent::GetSectionBase

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 322 · prototype

```
FIntPoint ULandscapeHeightfieldCollisionComponent::GetSectionBase() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451985)

Комментарий исходника

```
@return Component section base as FIntPoint
```

<a id="sym-1450608"></a>

## ULandscapeHeightfieldCollisionComponent::SetSectionBase

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 325 · prototype

```
void ULandscapeHeightfieldCollisionComponent::SetSectionBase(FIntPoint InSectionBase)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451986)

Комментарий исходника

```
@param InSectionBase new section base for a component
```

<a id="sym-1450609"></a>

## ULandscapeHeightfieldCollisionComponent::RecreateCollision

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 328 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::RecreateCollision()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451958)

Комментарий исходника

```
Recreate heightfield and restart physics
```

<a id="sym-1450610"></a>

## ULandscapeHeightfieldCollisionComponent::DeferredDestroyCollision

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 332 · prototype

```
void ULandscapeHeightfieldCollisionComponent::DeferredDestroyCollision(const TRefCountPtr<FHeightfieldGeometryRef> & HeightfieldRefLifetimeExtender)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451959)

Комментарий исходника

```
@todo(chaos): remove when implicit objects are ref counted
```

<a id="sym-1450611"></a>

## ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 338 · prototype

```
void ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451964)

Комментарий исходника

```
Foliage snapping functions : called from editor code to manage foliage instances on landscape.
```

<a id="sym-1450612"></a>

## ULandscapeHeightfieldCollisionComponent::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 345 · prototype

```
ULandscapeHeightfieldCollisionComponent::FRIEND_ENUM_CLASS_FLAGS(ESnapFoliageInstancesFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1450613"></a>

## ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 347 · prototype

```
void ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances(ESnapFoliageInstancesFlags InFlags)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451965)

Комментарий исходника

```
Snap foliage instances overlapping with the component
```

<a id="sym-1450614"></a>

## ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 349 · prototype

```
void ULandscapeHeightfieldCollisionComponent::SnapFoliageInstances(const FBox & InInstanceBox)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451966)

Комментарий исходника

```
Snap foliage instances overlapping with the specified area only
```

<a id="sym-1450615"></a>

## ULandscapeHeightfieldCollisionComponent::SetRenderComponent

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 353 · function

```
void ULandscapeHeightfieldCollisionComponent::SetRenderComponent(ULandscapeComponent * InRenderComponent)
```

Выполняет присваивание RenderComponentRef из InRenderComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 353–353

```
353 Записывает в RenderComponentRef значение InRenderComponent
```

<a id="sym-1450616"></a>

## ULandscapeHeightfieldCollisionComponent::GetHeight

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 356 · prototype

```
TOptional<float> ULandscapeHeightfieldCollisionComponent::GetHeight(float X,float Y,EHeightfieldSource HeightFieldSource)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451991)

<a id="sym-1450617"></a>

## ULandscapeHeightfieldCollisionComponent::GetPhysicalMaterial

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 357 · prototype

```
UPhysicalMaterial * ULandscapeHeightfieldCollisionComponent::GetPhysicalMaterial(float X,float Y,EHeightfieldSource HeightFieldSource)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451992)

<a id="sym-1450618"></a>

## ULandscapeHeightfieldCollisionComponent::FillHeightTile

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 363 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::FillHeightTile(TArrayView<float> Heights,int32 Offset,int32 Stride) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451996)

Комментарий исходника

```
Populates a supplied array with the heights from the heightfield.  Samples are placed
in a tile defined by the starting point (Offset) and the stride/row
```

<a id="sym-1450619"></a>

## ULandscapeHeightfieldCollisionComponent::FillMaterialIndexTile

Source/Runtime/Landscape/Classes/LandscapeHeightfieldCollisionComponent.h, строка 364 · prototype

```
bool ULandscapeHeightfieldCollisionComponent::FillMaterialIndexTile(TArrayView<uint8> Materials,int32 Offset,int32 Stride) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451998)

<a id="sym-1450620"></a>

## FLandscapeAddCollision::FLandscapeAddCollision

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 43 · function

```
FLandscapeAddCollision::FLandscapeAddCollision()
```

AST · строки 43–46

```
45 Записывает в Corners[0] значение Corners[1] = Corners[2] = Corners[3] = FVector::ZeroVector
```

<a id="sym-1450621"></a>

## FLandscapeDirtyOnlyInModeScope::FLandscapeDirtyOnlyInModeScope

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 54 · prototype

```
FLandscapeDirtyOnlyInModeScope::FLandscapeDirtyOnlyInModeScope()
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1450622"></a>

## FLandscapeDirtyOnlyInModeScope::FLandscapeDirtyOnlyInModeScope

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 55 · prototype

```
FLandscapeDirtyOnlyInModeScope::FLandscapeDirtyOnlyInModeScope(ULandscapeInfo * InLandscapeInfo)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451719)

<a id="sym-1450623"></a>

## FLandscapeDirtyOnlyInModeScope::FLandscapeDirtyOnlyInModeScope

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 56 · prototype

```
FLandscapeDirtyOnlyInModeScope::FLandscapeDirtyOnlyInModeScope(ULandscapeInfo * InLandscapeInfo,bool bInOverrideDirtyMode)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451720)

<a id="sym-1450624"></a>

## FLandscapeDirtyOnlyInModeScope::~FLandscapeDirtyOnlyInModeScope

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 57 · prototype

```
FLandscapeDirtyOnlyInModeScope::~FLandscapeDirtyOnlyInModeScope()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451721)

<a id="sym-1450625"></a>

## FLandscapeInfoLayerSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 68 · prototype

```
FLandscapeInfoLayerSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450626"></a>

## FLandscapeInfoLayerSettings::FLandscapeInfoLayerSettings

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 87 · function

```
FLandscapeInfoLayerSettings::FLandscapeInfoLayerSettings()
```

AST · строки 87–96

```
88 Инициализирует — : LayerInfoObj(nullptr) , LayerName(NAME_None) #if WITH_EDITORONLY_DATA , ThumbnailMIC(nullptr) , Owner(nullptr) , DebugColorChannel(0)
95 Пустое тело функции.
```

<a id="sym-1450627"></a>

## FLandscapeInfoLayerSettings::FLandscapeInfoLayerSettings

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 98 · prototype

```
FLandscapeInfoLayerSettings::FLandscapeInfoLayerSettings(ULandscapeLayerInfoObject * InLayerInfo,ALandscapeProxy * InProxy)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453557)

<a id="sym-1450628"></a>

## FLandscapeInfoLayerSettings::FLandscapeInfoLayerSettings

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 99 · prototype

```
FLandscapeInfoLayerSettings::FLandscapeInfoLayerSettings(FName InPlaceholderLayerName,ALandscapeProxy * InProxy)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453558)

<a id="sym-1450629"></a>

## FLandscapeInfoLayerSettings::GetLayerName

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 101 · prototype

```
FName FLandscapeInfoLayerSettings::GetLayerName() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451659)

<a id="sym-1450630"></a>

## FLandscapeInfoLayerSettings::GetTargetLayerSettings

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 104 · prototype

```
const FLandscapeTargetLayerSettings & FLandscapeInfoLayerSettings::GetTargetLayerSettings() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451660)

<a id="sym-1450631"></a>

## FTargetLayerBlendGroup::FTargetLayerBlendGroup

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 116 · prototype

```
FTargetLayerBlendGroup::FTargetLayerBlendGroup()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1450632"></a>

## FTargetLayerBlendGroup::FTargetLayerBlendGroup

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 117 · function

```
FTargetLayerBlendGroup::FTargetLayerBlendGroup(const FName & InName,ELandscapeTargetLayerBlendMethod InBlendMethod,const TSet<ULandscapeLayerInfoObject * > & InTargetLayers)
```

AST · строки 117–122

```
118 Инициализирует — : Name(InName) , BlendMethod(InBlendMethod) , TargetLayers(ObjectPtrWrap(InTargetLayers))
121 Пустое тело функции.
```

<a id="sym-1450633"></a>

## FTargetLayerBlendGroup::GetName

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 124 · function

```
const FName & FTargetLayerBlendGroup::GetName() const
```

Границы Ctags · строки 124–127

```
126 Возвращает Name
```

<a id="sym-1450634"></a>

## FTargetLayerBlendGroup::GetBlendMethod

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 129 · function

```
ELandscapeTargetLayerBlendMethod FTargetLayerBlendGroup::GetBlendMethod() const
```

AST · строки 129–132

```
131 Возвращает BlendMethod
```

<a id="sym-1450635"></a>

## FTargetLayerBlendGroup::GetTargetLayers

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 134 · function

```
const TSet<TObjectPtr<ULandscapeLayerInfoObject>> & FTargetLayerBlendGroup::GetTargetLayers() const
```

Границы Ctags · строки 134–137

```
136 Возвращает TargetLayers
```

<a id="sym-1450636"></a>

## ULandscapeInfo::Serialize

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 228 · prototype

```
void ULandscapeInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451615)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1450637"></a>

## ULandscapeInfo::GetLoadedBounds

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 231 · prototype

```
FBox ULandscapeInfo::GetLoadedBounds() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451784)

<a id="sym-1450638"></a>

## ULandscapeInfo::GetCompleteBounds

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 234 · prototype

```
FBox ULandscapeInfo::GetCompleteBounds() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451785)

<a id="sym-1450639"></a>

## ULandscapeInfo::SupportsLandscapeEditing

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 240 · prototype

```
bool ULandscapeInfo::SupportsLandscapeEditing() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452240)

Комментарий исходника

```
@todo document
all below.
```

<a id="sym-1450640"></a>

## ULandscapeInfo::IsLandscapeEditableWorld

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 242 · prototype

```
bool ULandscapeInfo::IsLandscapeEditableWorld() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452242)

Комментарий исходника

```
False if landscape editing not supported, in PIE world, or in a Commandlet
```

<a id="sym-1450641"></a>

## ULandscapeInfo::IsLandscapeComponentMapped

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 244 · prototype

```
bool ULandscapeInfo::IsLandscapeComponentMapped(const ULandscapeComponent * InLandscapeComponent) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452243)

Комментарий исходника

```
Returns true if InLandscapeComponent is the component XYtoComponentMap holds for its key, i.e. false for an overlapped component
```

<a id="sym-1450642"></a>

## ULandscapeInfo::AreAllComponentsRegistered

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 246 · prototype

```
bool ULandscapeInfo::AreAllComponentsRegistered() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452244)

<a id="sym-1450643"></a>

## ULandscapeInfo::GetComponentsInRegion

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 247 · prototype

```
void ULandscapeInfo::GetComponentsInRegion(int32 X1,int32 Y1,int32 X2,int32 Y2,TSet<ULandscapeComponent * > & OutComponents,bool bOverlap=true) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452248)

<a id="sym-1450644"></a>

## ULandscapeInfo::HasUnloadedComponentsInRegion

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 248 · prototype

```
bool ULandscapeInfo::HasUnloadedComponentsInRegion(int32 X1,int32 Y1,int32 X2,int32 Y2) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452246)

<a id="sym-1450645"></a>

## ULandscapeInfo::GetLandscapeExtent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 249 · prototype

```
bool ULandscapeInfo::GetLandscapeExtent(ALandscapeProxy * Proxy,FIntRect & ProxyExtent) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452274)

<a id="sym-1450646"></a>

## ULandscapeInfo::GetLandscapeExtent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 250 · prototype

```
bool ULandscapeInfo::GetLandscapeExtent(FIntRect & LandscapeExtent) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452275)

<a id="sym-1450647"></a>

## ULandscapeInfo::GetLandscapeExtent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 251 · prototype

```
bool ULandscapeInfo::GetLandscapeExtent(int32 & MinX,int32 & MinY,int32 & MaxX,int32 & MaxY) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452276)

<a id="sym-1450648"></a>

## ULandscapeInfo::GetCompleteLandscapeExtent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 252 · prototype

```
FIntRect ULandscapeInfo::GetCompleteLandscapeExtent() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452277)

<a id="sym-1450649"></a>

## ULandscapeInfo::GetLandscapeXYComponentBounds

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 253 · prototype

```
bool ULandscapeInfo::GetLandscapeXYComponentBounds(FIntRect & OutXYComponentBounds) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452279)

<a id="sym-1450650"></a>

## ULandscapeInfo::ForAllLandscapeComponents

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 254 · prototype

```
void ULandscapeInfo::ForAllLandscapeComponents(TFunctionRef<void (ULandscapeComponent *)> Fn) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452280)

<a id="sym-1450651"></a>

## ULandscapeInfo::ForEachMappedLandscapeComponent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 259 · prototype

```
void ULandscapeInfo::ForEachMappedLandscapeComponent(TFunctionRef<void (ULandscapeComponent *)> Fn) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452282)

Комментарий исходника

```
Unlike ForAllLandscapeComponents, only visits the component mapped to each key in XYtoComponentMap, so overlapped components are skipped.
Fn must not register or unregister landscape components, since the map is iterated directly.
```

<a id="sym-1450652"></a>

## ULandscapeInfo::ExportHeightmap

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 260 · prototype

```
void ULandscapeInfo::ExportHeightmap(const FString & Filename)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452286)

<a id="sym-1450653"></a>

## ULandscapeInfo::ExportHeightmap

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 261 · prototype

```
void ULandscapeInfo::ExportHeightmap(const FString & Filename,const FIntRect & ExportRegion)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452287)

<a id="sym-1450654"></a>

## ULandscapeInfo::ExportLayer

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 262 · prototype

```
void ULandscapeInfo::ExportLayer(ULandscapeLayerInfoObject * LayerInfo,const FString & Filename)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452288)

<a id="sym-1450655"></a>

## ULandscapeInfo::ExportLayer

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 263 · prototype

```
void ULandscapeInfo::ExportLayer(ULandscapeLayerInfoObject * LayerInfo,const FString & Filename,const FIntRect & ExportRegion)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452289)

<a id="sym-1450656"></a>

## ULandscapeInfo::ApplySplines

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 265 · prototype

```
bool ULandscapeInfo::ApplySplines(bool bOnlySelected,TSet<TObjectPtr<ULandscapeComponent>> * OutModifiedComponents=nullptr,bool bMarkPackageDirty=true)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453966)

<a id="sym-1450657"></a>

## ULandscapeInfo::ApplySplines

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 266 · prototype

```
bool ULandscapeInfo::ApplySplines(TSet<TObjectPtr<ULandscapeComponent>> * OutModifiedComponents=nullptr,bool bMarkPackageDirty=true)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453967)

<a id="sym-1450658"></a>

## ULandscapeInfo::GetSelectedExtent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 268 · prototype

```
bool ULandscapeInfo::GetSelectedExtent(int32 & MinX,int32 & MinY,int32 & MaxX,int32 & MaxY) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452283)

<a id="sym-1450659"></a>

## ULandscapeInfo::GetLandscapeCenterPos

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 269 · prototype

```
FVector ULandscapeInfo::GetLandscapeCenterPos(float & LengthZ,int32 MinX=MAX_int32,int32 MinY=MAX_int32,int32 MaxX=MIN_int32,int32 MaxY=MIN_int32)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452284)

<a id="sym-1450660"></a>

## ULandscapeInfo::IsValidPosition

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 270 · prototype

```
bool ULandscapeInfo::IsValidPosition(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452285)

<a id="sym-1450661"></a>

## ULandscapeInfo::DeleteLayer

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 271 · prototype

```
void ULandscapeInfo::DeleteLayer(ULandscapeLayerInfoObject * LayerInfo,const FName & LayerName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452290)

<a id="sym-1450662"></a>

## ULandscapeInfo::ReplaceLayer

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 272 · prototype

```
void ULandscapeInfo::ReplaceLayer(ULandscapeLayerInfoObject * FromLayerInfo,ULandscapeLayerInfoObject * ToLayerInfo)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452292)

<a id="sym-1450663"></a>

## ULandscapeInfo::GetUsedPaintLayers

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 273 · prototype

```
void ULandscapeInfo::GetUsedPaintLayers(const FGuid & InLayerGuid,TArray<ULandscapeLayerInfoObject * > & OutUsedLayerInfos) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452293)

<a id="sym-1450664"></a>

## ULandscapeInfo::UpdateDebugColorMaterial

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 275 · prototype

```
void ULandscapeInfo::UpdateDebugColorMaterial()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451506)

<a id="sym-1450665"></a>

## ULandscapeInfo::GetSelectedComponents

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 277 · prototype

```
TSet<ULandscapeComponent * > ULandscapeInfo::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452360)

<a id="sym-1450666"></a>

## ULandscapeInfo::GetSelectedRegionComponents

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 278 · prototype

```
TSet<ULandscapeComponent * > ULandscapeInfo::GetSelectedRegionComponents() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452361)

<a id="sym-1450667"></a>

## ULandscapeInfo::UpdateSelectedComponents

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 279 · prototype

```
void ULandscapeInfo::UpdateSelectedComponents(TSet<ULandscapeComponent * > & NewComponents,bool bIsComponentwise=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452362)

<a id="sym-1450668"></a>

## ULandscapeInfo::ClearSelectedRegion

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 280 · prototype

```
void ULandscapeInfo::ClearSelectedRegion(bool bIsComponentwise=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452363)

<a id="sym-1450669"></a>

## ULandscapeInfo::UpdateAllAddCollisions

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 283 · prototype

```
void ULandscapeInfo::UpdateAllAddCollisions()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451978)

Комментарий исходника

```
only for use by the "add component" tool. Todo - move into the tool?
```

<a id="sym-1450670"></a>

## ULandscapeInfo::UpdateAddCollision

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 284 · prototype

```
void ULandscapeInfo::UpdateAddCollision(FIntPoint LandscapeKey)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451979)

<a id="sym-1450671"></a>

## ULandscapeInfo::GetTargetLayerSettings

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 286 · prototype

```
const FLandscapeTargetLayerSettings & ULandscapeInfo::GetTargetLayerSettings(ULandscapeLayerInfoObject * LayerInfo) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451661)

<a id="sym-1450672"></a>

## ULandscapeInfo::CreateTargetLayerSettingsFor

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 288 · prototype

```
void ULandscapeInfo::CreateTargetLayerSettingsFor(ULandscapeLayerInfoObject * LayerInfo)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451662)

<a id="sym-1450673"></a>

## ULandscapeInfo::GetLayerInfoByName

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 290 · prototype

```
ULandscapeLayerInfoObject * ULandscapeInfo::GetLayerInfoByName(FName LayerName,ALandscapeProxy * Owner=nullptr) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451664)

<a id="sym-1450674"></a>

## ULandscapeInfo::GetLayerInfoIndex

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 291 · prototype

```
int32 ULandscapeInfo::GetLayerInfoIndex(FName LayerName,ALandscapeProxy * Owner=nullptr) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451666)

<a id="sym-1450675"></a>

## ULandscapeInfo::GetLayerInfoIndex

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 292 · prototype

```
int32 ULandscapeInfo::GetLayerInfoIndex(ULandscapeLayerInfoObject * LayerInfo,ALandscapeProxy * Owner=nullptr) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451665)

<a id="sym-1450676"></a>

## ULandscapeInfo::UpdateLayerInfoMap

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 293 · prototype

```
bool ULandscapeInfo::UpdateLayerInfoMap(ALandscapeProxy * Proxy=nullptr,bool bInvalidate=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451668)

<a id="sym-1450677"></a>

## ULandscapeInfo::CanDeleteLandscape

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 295 · prototype

```
bool ULandscapeInfo::CanDeleteLandscape(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452351)

<a id="sym-1450678"></a>

## ULandscapeInfo::GetLandscapeProxyForLevel

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 302 · prototype

```
ALandscapeProxy * ULandscapeInfo::GetLandscapeProxyForLevel(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451737)

Комментарий исходника

```
Returns the landscape proxy of this landscape info in the given level (if it exists)
 @param  Level  Level to look in
@return        Landscape or landscape proxy found in the given level, or null if none
```

<a id="sym-1450679"></a>

## ULandscapeInfo::GetDirtyOnlyInMode

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 304 · prototype

```
bool ULandscapeInfo::GetDirtyOnlyInMode() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451718)

<a id="sym-1450680"></a>

## ULandscapeInfo::OnModifiedPackageSaved

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 306 · prototype

```
void ULandscapeInfo::OnModifiedPackageSaved(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451722)

<a id="sym-1450681"></a>

## ULandscapeInfo::GetModifiedPackageCount

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 307 · prototype

```
int32 ULandscapeInfo::GetModifiedPackageCount() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451729)

<a id="sym-1450682"></a>

## ULandscapeInfo::GetModifiedPackages

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 308 · prototype

```
TArray<UPackage * > ULandscapeInfo::GetModifiedPackages() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451723)

<a id="sym-1450683"></a>

## ULandscapeInfo::IsPackageModified

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 309 · prototype

```
bool ULandscapeInfo::IsPackageModified(UPackage * InPackage) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451726)

<a id="sym-1450684"></a>

## ULandscapeInfo::MarkModifiedPackagesAsDirty

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 315 · prototype

```
int32 ULandscapeInfo::MarkModifiedPackagesAsDirty()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451727)

Комментарий исходника

```
Goes through the list of modified packages (as in IsPackageModified) and marks them as dirty

@return the number of packages effectively dirtied
```

<a id="sym-1450685"></a>

## ULandscapeInfo::ModifyObject

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 328 · prototype

```
bool ULandscapeInfo::ModifyObject(UObject * InObject,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451733)

Комментарий исходника

```
See UObject::Modify
@param InObject Object being modified. Must be either a ALandscapeProxy or one of its inner objects
@param bAlwaysMarkDirty if true, marks the package dirty even if we aren't currently recording an active undo/redo transaction
@return true if the object could not be marked dirty but has been added to the list of ModifiedPackages
```

<a id="sym-1450686"></a>

## ULandscapeInfo::MarkObjectDirty

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 337 · prototype

```
bool ULandscapeInfo::MarkObjectDirty(UObject * InObject,bool bInForceResave=false,const ALandscape * InLandscapeOverride=nullptr)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451732)

Комментарий исходника

```
See UObjectBaseUtility::MarkPackageDirty
@param InObject Object to mark dirty.
@param bInForceResave passed to true in order to bypass the bDirtyOnlyInMode and force the object into the list of modified packages. This ensures the object is marked as needing resaving in case we want to 
 help the user re-save its landscape actors (e.g. following a data fixup)
@param InLandscapeOverride if set, MarkObjectDirty will use this ALandscape instead of the local one in the method.
@return true if the object could not be marked dirty but has been added to the list of ModifiedPackages
```

<a id="sym-1450687"></a>

## ULandscapeInfo::DeleteActorWhenApplyingModifiedStatus

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 344 · prototype

```
void ULandscapeInfo::DeleteActorWhenApplyingModifiedStatus(AActor * InActor,bool bInAllowUI)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451734)

Комментарий исходника

```
Enqueue an actor to be deleted when deferred dirty status from MarkObjectDirty is finally applied.
@param InActor Actor to delete.
@param bInAllowUI allows the standard delete actors UX to be displayed, allowing the user to remove lingering reference to these actors, etc.
```

<a id="sym-1450688"></a>

## ULandscapeInfo::DirtyRuntimeVirtualTextureForLandscapeArea

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 349 · prototype

```
void ULandscapeInfo::DirtyRuntimeVirtualTextureForLandscapeArea(int32 X1,int32 Y1,int32 X2,int32 Y2) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451736)

Комментарий исходника

```
Helper function to invalidate the runtime virtual texture data associated with the specified landscape region. 
  This forces the dirtied RVT pages to be updated in priority
```

<a id="sym-1450689"></a>

## ULandscapeInfo::GetCurrentLevelLandscapeProxy

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 357 · prototype

```
ALandscapeProxy * ULandscapeInfo::GetCurrentLevelLandscapeProxy(bool bRegistered) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451739)

Комментарий исходника

```
Returns landscape which is spawned in the current level that was previously added to this landscape info object
 @param	bRegistered		Whether to consider only registered(visible) landscapes
@return					Landscape or landscape proxy found in the current level
```

<a id="sym-1450690"></a>

## ULandscapeInfo::GetLandscapeProxy

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 363 · prototype

```
ALandscapeProxy * ULandscapeInfo::GetLandscapeProxy() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451741)

Комментарий исходника

```
returns shared landscape or landscape proxy, mostly for transformations
@todo: should be removed
```

<a id="sym-1450691"></a>

## ULandscapeInfo::Reset

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 368 · prototype

```
void ULandscapeInfo::Reset()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451742)

Комментарий исходника

```
Resets all actors, proxies, components registrations
```

<a id="sym-1450692"></a>

## ULandscapeInfo::RecreateLandscapeInfo

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 373 · prototype

```
void ULandscapeInfo::RecreateLandscapeInfo(UWorld * InWorld,bool bMapCheck,bool bKeepRegistrationStatus=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451746)

Комментарий исходника

```
Recreate all LandscapeInfo objects in given world
 @param  bMapCheck	Whether to warn about landscape errors
```

<a id="sym-1450693"></a>

## ULandscapeInfo::FixupProxiesTransform

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 381 · prototype

```
void ULandscapeInfo::FixupProxiesTransform(bool bDirty=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451743)

Комментарий исходника

```
Fixes up proxies relative position to landscape actor
 basically makes sure that each LandscapeProxy RootComponent transform reflects LandscapeSectionOffset value
 requires LandscapeActor to be loaded
 Does not work in World composition mode!
```

<a id="sym-1450694"></a>

## ULandscapeInfo::UpdateComponentLayerAllowList

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 384 · prototype

```
void ULandscapeInfo::UpdateComponentLayerAllowList()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451744)

Комментарий исходника

```
Update per-component layer allow list to include the currently painted layers
```

<a id="sym-1450695"></a>

## ULandscapeInfo::RecreateCollisionComponents

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 386 · prototype

```
void ULandscapeInfo::RecreateCollisionComponents()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452313)

<a id="sym-1450696"></a>

## ULandscapeInfo::RemoveXYOffsets

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 388 · prototype

```
void ULandscapeInfo::RemoveXYOffsets()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452315)

<a id="sym-1450697"></a>

## ULandscapeInfo::CanHaveLayersContent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 392 · prototype

```
bool ULandscapeInfo::CanHaveLayersContent() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452317)

Комментарий исходника

```
Will tell if the landscape actor can have some content related to the layer system
```

<a id="sym-1450698"></a>

## ULandscapeInfo::ClearDirtyData

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 395 · prototype

```
void ULandscapeInfo::ClearDirtyData()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452318)

Комментарий исходника

```
Will clear all component dirty data
```

<a id="sym-1450699"></a>

## ULandscapeInfo::MoveComponentsToLevel

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 398 · prototype

```
ALandscapeProxy * ULandscapeInfo::MoveComponentsToLevel(const TArray<ULandscapeComponent * > & InComponents,ULevel * TargetLevel,FName NewProxyName=NAME_None)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452324)

Комментарий исходника

```
Moves Components to target level. Creates ALandscapeProxy if needed.
```

<a id="sym-1450700"></a>

## ULandscapeInfo::MoveComponentsToProxy

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 401 · prototype

```
ALandscapeProxy * ULandscapeInfo::MoveComponentsToProxy(const TArray<ULandscapeComponent * > & InComponents,ALandscapeProxy * LandscapeProxy,bool bSetPositionAndOffset=false,ULevel * TargetLevel=nullptr)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452325)

Комментарий исходника

```
Moves Components to target proxy.
```

<a id="sym-1450701"></a>

## ULandscapeInfo::MoveSplineToLevel

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 404 · prototype

```
void ULandscapeInfo::MoveSplineToLevel(ULandscapeSplineControlPoint * InControlPoint,ULevel * TargetLevel)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454107)

Комментарий исходника

```
Moves Splines connected to this control point to target level. Creates ULandscapeSplinesComponent if needed.
```

<a id="sym-1450702"></a>

## ULandscapeInfo::MoveSplinesToLevel

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 407 · prototype

```
void ULandscapeInfo::MoveSplinesToLevel(ULandscapeSplinesComponent * InSplineComponent,ULevel * TargetLevel)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454110)

Комментарий исходника

```
Moves all Splines to target level. Creates ULandscapeSplinesComponent if needed.
```

<a id="sym-1450703"></a>

## ULandscapeInfo::MoveSplineToProxy

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 410 · prototype

```
void ULandscapeInfo::MoveSplineToProxy(ULandscapeSplineControlPoint * InControlPoint,ALandscapeProxy * InLandscapeProxy)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454108)

Комментарий исходника

```
Moves Splines connected to this control point to target Proxy. Creates ULandscapeSplinesComponent if needed.
```

<a id="sym-1450704"></a>

## ULandscapeInfo::MoveSplinesToProxy

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 413 · prototype

```
void ULandscapeInfo::MoveSplinesToProxy(ULandscapeSplinesComponent * InSplineComponent,ALandscapeProxy * InLandscapeProxy)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454111)

Комментарий исходника

```
Moves all Splines to target Proxy. Creates ULandscapeSplineComponent if needed
```

<a id="sym-1450705"></a>

## ULandscapeInfo::MoveSpline

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 416 · prototype

```
void ULandscapeInfo::MoveSpline(ULandscapeSplineControlPoint * InControlPoint,TScriptInterface<ILandscapeSplineInterface> InNewOwner)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454109)

Комментарий исходника

```
Moves Splines connected to this control point to target Proxy. Creates ULandscapeSplinesComponent if needed.
```

<a id="sym-1450706"></a>

## ULandscapeInfo::MoveSplines

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 419 · prototype

```
void ULandscapeInfo::MoveSplines(ULandscapeSplinesComponent * InSplineComponent,TScriptInterface<ILandscapeSplineInterface> InNewOwner)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454112)

Комментарий исходника

```
Moves all Splines to target Spline owner. Creates ULandscapeSplinesComponent if needed.
```

<a id="sym-1450707"></a>

## ULandscapeInfo::UpdateAllComponentMaterialInstances

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 422 · prototype

```
void ULandscapeInfo::UpdateAllComponentMaterialInstances(bool bInInvalidateCombinationMaterials=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452320)

Комментарий исходника

```
Will call UpdateAllComponentMaterialInstances on all LandscapeProxies
```

<a id="sym-1450708"></a>

## ULandscapeInfo::GetGridSize

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 425 · prototype

```
uint32 ULandscapeInfo::GetGridSize(uint32 InGridSizeInComponents) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452322)

Комментарий исходника

```
Returns LandscapeStreamingProxy Cell Size in WorldPartition
```

<a id="sym-1450709"></a>

## ULandscapeInfo::AreNewLandscapeActorsSpatiallyLoaded

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 428 · prototype

```
bool ULandscapeInfo::AreNewLandscapeActorsSpatiallyLoaded() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452323)

Комментарий исходника

```
Returns true if new Landscape actors should be spatially loaded in WorldPartition (LandscapeStreamingProxy & LandscapeSplineActor)
```

<a id="sym-1450710"></a>

## ULandscapeInfo::Find

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 430 · prototype

```
ULandscapeInfo * ULandscapeInfo::Find(UWorld * InWorld,const FGuid & LandscapeGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451747)

<a id="sym-1450711"></a>

## ULandscapeInfo::FindOrCreate

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 431 · prototype

```
ULandscapeInfo * ULandscapeInfo::FindOrCreate(UWorld * InWorld,const FGuid & LandscapeGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451748)

<a id="sym-1450712"></a>

## ULandscapeInfo::RemoveLandscapeInfo

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 432 · prototype

```
int32 ULandscapeInfo::RemoveLandscapeInfo(UWorld * InWorld,const FGuid & LandscapeGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451749)

<a id="sym-1450713"></a>

## ULandscapeInfo::Initialize

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 435 · prototype

```
void ULandscapeInfo::Initialize(UWorld * InWorld,const FGuid & InLandscapeGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451750)

Комментарий исходника

```
Called after creating object so that it can initialize its state
```

<a id="sym-1450714"></a>

## ULandscapeInfo::GetSortedStreamingProxies

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 438 · prototype

```
const TArray<TWeakObjectPtr<ALandscapeStreamingProxy>> & ULandscapeInfo::GetSortedStreamingProxies() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451751)

Комментарий исходника

```
Returns a const reference to the sorted registered streaming proxies
```

<a id="sym-1450715"></a>

## ULandscapeInfo::ForEachLandscapeProxy

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 448 · prototype

```
void ULandscapeInfo::ForEachLandscapeProxy(TFunctionRef<bool (ALandscapeProxy *)> Fn) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451753)

Комментарий исходника

```
Runs the given function on the root landscape actor and all streaming proxies, with the possibility of early exit
Most easily used with a lambda as follows:
ForEachLandscapeProxy([](ALandscapeProxy* Proxy) -> bool
{
    return continueLoop ? true : false;
});
```

<a id="sym-1450716"></a>

## ULandscapeInfo::UpdateNanite

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 450 · prototype

```
void ULandscapeInfo::UpdateNanite(const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451754)

<a id="sym-1450717"></a>

## ULandscapeInfo::RegisterActor

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 456 · prototype

```
void ULandscapeInfo::RegisterActor(ALandscapeProxy * Proxy,bool bMapCheck=false,bool bUpdateAllAddCollisions=true)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451760)

Комментарий исходника

```
Associates passed actor with this info object
 @param	Proxy		Landscape actor to register
 @param  bMapCheck	Whether to warn about landscape errors
```

<a id="sym-1450718"></a>

## ULandscapeInfo::UnregisterActor

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 459 · prototype

```
void ULandscapeInfo::UnregisterActor(ALandscapeProxy * Proxy)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451762)

Комментарий исходника

```
Deassociates passed actor with this info object
```

<a id="sym-1450719"></a>

## ULandscapeInfo::IsRegistered

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 462 · prototype

```
bool ULandscapeInfo::IsRegistered(const ALandscapeProxy * Proxy) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451756)

Комментарий исходника

```
Returns true if the Proxy is currently registered with this ULandscapeInfo
```

<a id="sym-1450720"></a>

## ULandscapeInfo::RegisterActorComponent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 468 · prototype

```
void ULandscapeInfo::RegisterActorComponent(ULandscapeComponent * Component,bool bMapCheck=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451779)

Комментарий исходника

```
Associates passed landscape component with this info object
 @param	Component	Landscape component to register
 @param  bMapCheck	Whether to warn about landscape errors
```

<a id="sym-1450721"></a>

## ULandscapeInfo::UnregisterActorComponent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 471 · prototype

```
void ULandscapeInfo::UnregisterActorComponent(ULandscapeComponent * Component)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451780)

Комментарий исходника

```
Deassociates passed landscape component with this info object
```

<a id="sym-1450722"></a>

## ULandscapeInfo::RegisterCollisionComponent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 474 · prototype

```
void ULandscapeInfo::RegisterCollisionComponent(ULandscapeHeightfieldCollisionComponent * Component)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451776)

Комментарий исходника

```
Server doesn't have ULandscapeComponent use CollisionComponents instead to get height on landscape
```

<a id="sym-1450723"></a>

## ULandscapeInfo::UnregisterCollisionComponent

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 475 · prototype

```
void ULandscapeInfo::UnregisterCollisionComponent(ULandscapeHeightfieldCollisionComponent * Component)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451777)

<a id="sym-1450724"></a>

## ULandscapeInfo::GetOverlappedComponents

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 490 · prototype

```
bool ULandscapeInfo::GetOverlappedComponents(const FTransform & InAreaWorldTransform,const FBox2D & InAreaExtents,TMap<FIntPoint,ULandscapeComponent * > & OutOverlappedComponents,FIntRect & OutComponentIndicesBoundingRect)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451778)

Комментарий исходника

```
TODO [jonathan.bard] : There should be multiple versions of this.
1. This currently performs AABB to AABB checks and is therefore not optimal (but faster than OOBB to OOBB could ever be, which is why we might need 2 versions) :
2. Returning a TMap<> is a bit overkill, since the component key can be retrieved trivially from the component
```

<a id="sym-1450725"></a>

## ULandscapeInfo::GetTargetLayerBlendGroups

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 493 · prototype

```
TArray<FTargetLayerBlendGroup> ULandscapeInfo::GetTargetLayerBlendGroups() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451763)

<a id="sym-1450726"></a>

## ULandscapeInfo::GetBlendGroupForTargetLayer

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 494 · prototype

```
TOptional<FTargetLayerBlendGroup> ULandscapeInfo::GetBlendGroupForTargetLayer(ULandscapeLayerInfoObject * InLayerInfo) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451765)

<a id="sym-1450727"></a>

## ULandscapeInfo::CreateSplineActor

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 496 · prototype

```
ALandscapeSplineActor * ULandscapeInfo::CreateSplineActor(const FVector & Location)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451767)

<a id="sym-1450728"></a>

## ULandscapeInfo::ForAllSplineActors

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 498 · prototype

```
void ULandscapeInfo::ForAllSplineActors(TFunctionRef<void (TScriptInterface<ILandscapeSplineInterface>)> Fn) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451768)

<a id="sym-1450729"></a>

## ULandscapeInfo::GetSplineActors

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 499 · prototype

```
TArray<TScriptInterface<ILandscapeSplineInterface>> ULandscapeInfo::GetSplineActors() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451769)

<a id="sym-1450730"></a>

## ULandscapeInfo::RegisterSplineActor

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 501 · prototype

```
void ULandscapeInfo::RegisterSplineActor(TScriptInterface<ILandscapeSplineInterface> SplineActor)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451770)

<a id="sym-1450731"></a>

## ULandscapeInfo::UnregisterSplineActor

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 502 · prototype

```
void ULandscapeInfo::UnregisterSplineActor(TScriptInterface<ILandscapeSplineInterface> SplineActor)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451772)

<a id="sym-1450732"></a>

## ULandscapeInfo::UpdateRegistrationForSplineActor

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 506 · prototype

```
void ULandscapeInfo::UpdateRegistrationForSplineActor(UWorld * InWorld,TScriptInterface<ILandscapeSplineInterface> InSplineActor)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451773)

Комментарий исходника

```
Updates the spline registrations (with ALL landscape infos) when a spline has changed the landscape it is targeting
```

<a id="sym-1450733"></a>

## ULandscapeInfo::RequestSplineLayerUpdate

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 508 · prototype

```
void ULandscapeInfo::RequestSplineLayerUpdate()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451774)

<a id="sym-1450734"></a>

## ULandscapeInfo::ForceLayersFullUpdate

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 509 · prototype

```
void ULandscapeInfo::ForceLayersFullUpdate()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451775)

<a id="sym-1450735"></a>

## ULandscapeInfo::SetForceNonSpatiallyLoadedByDefault

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 511 · function

```
void ULandscapeInfo::SetForceNonSpatiallyLoadedByDefault(bool bInForceNonSpatiallyLoadedByDefault)
```

Выполняет присваивание bForceNonSpatiallyLoadedByDefault из bInForceNonSpatiallyLoadedByDefault. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 511–511

```
511 Записывает в bForceNonSpatiallyLoadedByDefault значение bInForceNonSpatiallyLoadedByDefault
```

<a id="sym-1450736"></a>

## ULandscapeInfo::ApplySplinesInternal

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 516 · prototype

```
bool ULandscapeInfo::ApplySplinesInternal(TScriptInterface<ILandscapeSplineInterface> SplineOwner,TSet<TObjectPtr<ULandscapeComponent>> * OutModifiedComponents,bool bMarkPackageDirty,int32 LandscapeMinX,int32 LandscapeMinY,int32 LandscapeMaxX,int32 LandscapeMaxY,TFunctionRef<TSharedPtr<FModulateAlpha> (ULandscapeLayerInfoObject *)> GetOrCreateModulate)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453971)

<a id="sym-1450737"></a>

## ULandscapeInfo::MoveSegment

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 517 · prototype

```
void ULandscapeInfo::MoveSegment(ULandscapeSplineSegment * InSegment,TScriptInterface<ILandscapeSplineInterface> From,TScriptInterface<ILandscapeSplineInterface> To)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454106)

<a id="sym-1450738"></a>

## ULandscapeInfo::MoveControlPoint

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 518 · prototype

```
void ULandscapeInfo::MoveControlPoint(ULandscapeSplineControlPoint * InControlPoint,TScriptInterface<ILandscapeSplineInterface> From,TScriptInterface<ILandscapeSplineInterface> To)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454105)

<a id="sym-1450739"></a>

## ULandscapeInfo::UpdateLayerInfoMapInternal

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 519 · prototype

```
bool ULandscapeInfo::UpdateLayerInfoMapInternal(ALandscapeProxy * Proxy)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451667)

<a id="sym-1450740"></a>

## ULandscapeInfo::TryAddToModifiedPackages

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 520 · prototype

```
bool ULandscapeInfo::TryAddToModifiedPackages(UPackage * InPackage,const ALandscape * InLandscapeOverride=nullptr)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451731)

<a id="sym-1450741"></a>

## ULandscapeInfo::ProcessDeferredDeletions

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 521 · prototype

```
void ULandscapeInfo::ProcessDeferredDeletions()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451735)

<a id="sym-1450742"></a>

## ULandscapeInfo::OnMarkPackageDirty

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 523 · prototype

```
void ULandscapeInfo::OnMarkPackageDirty(UPackage * InPackage,bool bIsDirty)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451728)

<a id="sym-1450743"></a>

## ULandscapeInfo::RegisterLandscapeActorWithProxyInternal

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 527 · prototype

```
void ULandscapeInfo::RegisterLandscapeActorWithProxyInternal(ALandscapeProxy * Proxy,bool bMapCheck)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451757)

<a id="sym-1450744"></a>

## ULandscapeInfo::SortStreamingProxies

Source/Runtime/Landscape/Classes/LandscapeInfo.h, строка 530 · prototype

```
void ULandscapeInfo::SortStreamingProxies()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451752)

Комментарий исходника

```
Sorts registered streaming proxies by their section base offset
```

<a id="sym-1450745"></a>

## ULandscapeInfoMap::BeginDestroy

Source/Runtime/Landscape/Classes/LandscapeInfoMap.h, строка 21 · prototype

```
void ULandscapeInfoMap::BeginDestroy()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453562)

<a id="sym-1450746"></a>

## ULandscapeInfoMap::PostDuplicate

Source/Runtime/Landscape/Classes/LandscapeInfoMap.h, строка 22 · prototype

```
void ULandscapeInfoMap::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453560)

<a id="sym-1450747"></a>

## ULandscapeInfoMap::Serialize

Source/Runtime/Landscape/Classes/LandscapeInfoMap.h, строка 23 · prototype

```
void ULandscapeInfoMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453561)

<a id="sym-1450748"></a>

## ULandscapeInfoMap::AddReferencedObjects

Source/Runtime/Landscape/Classes/LandscapeInfoMap.h, строка 25 · prototype

```
void ULandscapeInfoMap::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453563)

<a id="sym-1450749"></a>

## ULandscapeInfoMap::GetLandscapeInfoMap

Source/Runtime/Landscape/Classes/LandscapeInfoMap.h, строка 37 · prototype

```
ULandscapeInfoMap & ULandscapeInfoMap::GetLandscapeInfoMap(const UWorld * World)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453564)

Комментарий исходника

```
Gets landscape-specific data for given world.

@param World A pointer to world that return data should be associated with.

@returns Landscape-specific data associated with given world.
```

<a id="sym-1450750"></a>

## ULandscapeInfoMap::FindLandscapeInfoMap

Source/Runtime/Landscape/Classes/LandscapeInfoMap.h, строка 38 · prototype

```
ULandscapeInfoMap * ULandscapeInfoMap::FindLandscapeInfoMap(const UWorld * World)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453565)

<a id="sym-1450751"></a>

## FOnLandscapeLayerInfoDataChangedParams::FOnLandscapeLayerInfoDataChangedParams

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 18 · function

```
FOnLandscapeLayerInfoDataChangedParams::FOnLandscapeLayerInfoDataChangedParams(const ULandscapeLayerInfoObject & InLayerInfoObject,const FPropertyChangedEvent & InPropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

AST · строки 18–22

```
19 Инициализирует — : PropertyChangedEvent(InPropertyChangedEvent) , LayerInfoObject(&InLayerInfoObject)
21 Пустое тело функции.
```

<a id="sym-1450752"></a>

## ULandscapeLayerInfoObject::GetBlendMethod

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 116 · function

```
ELandscapeTargetLayerBlendMethod ULandscapeLayerInfoObject::GetBlendMethod() const
```

AST · строки 116–119

```
118 Возвращает BlendMethod
```

<a id="sym-1450753"></a>

## ULandscapeLayerInfoObject::GetBlendMethodMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 120 · function

```
FName ULandscapeLayerInfoObject::GetBlendMethodMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, BlendMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, BlendMethod)
```

<a id="sym-1450754"></a>

## ULandscapeLayerInfoObject::SetBlendMethod

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 124 · prototype

```
void ULandscapeLayerInfoObject::SetBlendMethod(ELandscapeTargetLayerBlendMethod InBlendMethod,bool bInModify)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453568)

<a id="sym-1450755"></a>

## ULandscapeLayerInfoObject::GetBlendGroup

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 126 · prototype

```
FName ULandscapeLayerInfoObject::GetBlendGroup() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453569)

<a id="sym-1450756"></a>

## ULandscapeLayerInfoObject::GetBlendGroupMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 127 · function

```
FName ULandscapeLayerInfoObject::GetBlendGroupMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, BlendGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, BlendGroup)
```

<a id="sym-1450757"></a>

## ULandscapeLayerInfoObject::SetBlendGroup

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 131 · prototype

```
void ULandscapeLayerInfoObject::SetBlendGroup(const FName & InBlendGroup,bool bInModify)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453570)

<a id="sym-1450758"></a>

## ULandscapeLayerInfoObject::GetLayerName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 135 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName & ULandscapeLayerInfoObject::GetLayerName() const
```

Границы Ctags · строки 135–138

```
137 Возвращает LayerName
```

<a id="sym-1450759"></a>

## ULandscapeLayerInfoObject::GetLayerNameMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 139 · function

```
FName ULandscapeLayerInfoObject::GetLayerNameMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, LayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, LayerName)
```

<a id="sym-1450760"></a>

## ULandscapeLayerInfoObject::SetLayerName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 143 · prototype

```
void ULandscapeLayerInfoObject::SetLayerName(const FName & InLayerName,bool bInModify)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453571)

<a id="sym-1450761"></a>

## ULandscapeLayerInfoObject::GetPhysicalMaterial

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 145 · function

```
TObjectPtr<UPhysicalMaterial> ULandscapeLayerInfoObject::GetPhysicalMaterial() const
```

AST · строки 145–148

```
147 Возвращает PhysMaterial
```

<a id="sym-1450762"></a>

## ULandscapeLayerInfoObject::GetPhysicalMaterialMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 149 · function

```
FName ULandscapeLayerInfoObject::GetPhysicalMaterialMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, PhysMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, PhysMaterial)
```

<a id="sym-1450763"></a>

## ULandscapeLayerInfoObject::SetPhysicalMaterial

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 153 · prototype

```
void ULandscapeLayerInfoObject::SetPhysicalMaterial(TObjectPtr<UPhysicalMaterial> InPhysicalMaterial,bool bInModify)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453572)

<a id="sym-1450764"></a>

## ULandscapeLayerInfoObject::GetHardness

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 155 · function

```
float ULandscapeLayerInfoObject::GetHardness() const
```

AST · строки 155–158

```
157 Возвращает Hardness
```

<a id="sym-1450765"></a>

## ULandscapeLayerInfoObject::GetHardnessMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 159 · function

```
FName ULandscapeLayerInfoObject::GetHardnessMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, Hardness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, Hardness)
```

<a id="sym-1450766"></a>

## ULandscapeLayerInfoObject::SetHardness

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 163 · prototype

```
void ULandscapeLayerInfoObject::SetHardness(float InHardness,bool bInModify,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453573)

<a id="sym-1450767"></a>

## ULandscapeLayerInfoObject::GetLayerUsageDebugColor

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 165 · function

```
const FLinearColor & ULandscapeLayerInfoObject::GetLayerUsageDebugColor() const
```

Границы Ctags · строки 165–168

```
167 Возвращает LayerUsageDebugColor
```

<a id="sym-1450768"></a>

## ULandscapeLayerInfoObject::GetLayerUsageDebugColorMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 169 · function

```
FName ULandscapeLayerInfoObject::GetLayerUsageDebugColorMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, LayerUsageDebugColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, LayerUsageDebugColor)
```

<a id="sym-1450769"></a>

## ULandscapeLayerInfoObject::SetLayerUsageDebugColor

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 173 · prototype

```
void ULandscapeLayerInfoObject::SetLayerUsageDebugColor(const FLinearColor & InLayerUsageDebugColor,bool bInModify,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453574)

<a id="sym-1450770"></a>

## ULandscapeLayerInfoObject::GetMinimumCollisionRelevanceWeight

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 176 · function

```
float ULandscapeLayerInfoObject::GetMinimumCollisionRelevanceWeight() const
```

AST · строки 176–179

```
178 Возвращает MinimumCollisionRelevanceWeight
```

<a id="sym-1450771"></a>

## ULandscapeLayerInfoObject::GetMinimumCollisionRelevanceWeightMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 180 · function

```
FName ULandscapeLayerInfoObject::GetMinimumCollisionRelevanceWeightMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, MinimumCollisionRelevanceWeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, MinimumCollisionRelevanceWeight)
```

<a id="sym-1450772"></a>

## ULandscapeLayerInfoObject::SetMinimumCollisionRelevanceWeight

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 184 · prototype

```
void ULandscapeLayerInfoObject::SetMinimumCollisionRelevanceWeight(float InMinimumCollisionRelevanceWeight,bool bInModify,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453575)

<a id="sym-1450773"></a>

## ULandscapeLayerInfoObject::GetSplineFalloffModulationTexture

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 186 · function

```
TObjectPtr<UTexture2D> ULandscapeLayerInfoObject::GetSplineFalloffModulationTexture() const
```

AST · строки 186–189

```
188 Возвращает SplineFalloffModulationTexture
```

<a id="sym-1450774"></a>

## ULandscapeLayerInfoObject::GetSplineFalloffModulationTextureMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 190 · function

```
FName ULandscapeLayerInfoObject::GetSplineFalloffModulationTextureMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, SplineFalloffModulationTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, SplineFalloffModulationTexture)
```

<a id="sym-1450775"></a>

## ULandscapeLayerInfoObject::SetSplineFalloffModulationTexture

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 194 · prototype

```
void ULandscapeLayerInfoObject::SetSplineFalloffModulationTexture(TObjectPtr<UTexture2D> InSplineFalloffModulationTexture,bool bInModify)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453576)

<a id="sym-1450776"></a>

## ULandscapeLayerInfoObject::GetSplineFalloffModulationColorMask

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 196 · function

```
ESplineModulationColorMask ULandscapeLayerInfoObject::GetSplineFalloffModulationColorMask() const
```

AST · строки 196–199

```
198 Возвращает SplineFalloffModulationColorMask
```

<a id="sym-1450777"></a>

## ULandscapeLayerInfoObject::GetSplineFalloffModulationColorMaskMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 200 · function

```
FName ULandscapeLayerInfoObject::GetSplineFalloffModulationColorMaskMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, SplineFalloffModulationColorMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, SplineFalloffModulationColorMask)
```

<a id="sym-1450778"></a>

## ULandscapeLayerInfoObject::SetSplineFalloffModulationColorMask

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 204 · prototype

```
void ULandscapeLayerInfoObject::SetSplineFalloffModulationColorMask(ESplineModulationColorMask InSplineFalloffModulationColorMask,bool bInModify)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453577)

<a id="sym-1450779"></a>

## ULandscapeLayerInfoObject::GetSplineFalloffModulationTiling

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 206 · function

```
float ULandscapeLayerInfoObject::GetSplineFalloffModulationTiling() const
```

AST · строки 206–209

```
208 Возвращает SplineFalloffModulationTiling
```

<a id="sym-1450780"></a>

## ULandscapeLayerInfoObject::GetSplineFalloffModulationTilingMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 210 · function

```
FName ULandscapeLayerInfoObject::GetSplineFalloffModulationTilingMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, SplineFalloffModulationTiling. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, SplineFalloffModulationTiling)
```

<a id="sym-1450781"></a>

## ULandscapeLayerInfoObject::SetSplineFalloffModulationTiling

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 214 · prototype

```
void ULandscapeLayerInfoObject::SetSplineFalloffModulationTiling(float InSplineFalloffModulationTiling,bool bInModify,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453578)

<a id="sym-1450782"></a>

## ULandscapeLayerInfoObject::GetSplineFalloffModulationBias

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 216 · function

```
float ULandscapeLayerInfoObject::GetSplineFalloffModulationBias() const
```

AST · строки 216–219

```
218 Возвращает SplineFalloffModulationBias
```

<a id="sym-1450783"></a>

## ULandscapeLayerInfoObject::GetSplineFalloffModulationBiasMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 220 · function

```
FName ULandscapeLayerInfoObject::GetSplineFalloffModulationBiasMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, SplineFalloffModulationBias. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, SplineFalloffModulationBias)
```

<a id="sym-1450784"></a>

## ULandscapeLayerInfoObject::SetSplineFalloffModulationBias

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 224 · prototype

```
void ULandscapeLayerInfoObject::SetSplineFalloffModulationBias(float InSplineFalloffModulationBias,bool bInModify,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453579)

<a id="sym-1450785"></a>

## ULandscapeLayerInfoObject::GetSplineFalloffModulationScale

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 226 · function

```
float ULandscapeLayerInfoObject::GetSplineFalloffModulationScale() const
```

AST · строки 226–229

```
228 Возвращает SplineFalloffModulationScale
```

<a id="sym-1450786"></a>

## ULandscapeLayerInfoObject::GetSplineFalloffModulationScaleMemberName

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 230 · function

```
FName ULandscapeLayerInfoObject::GetSplineFalloffModulationScaleMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULandscapeLayerInfoObject, SplineFalloffModulationScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает GET_MEMBER_NAME_CHECKED(ULandscapeLayerInfoObject, SplineFalloffModulationScale)
```

<a id="sym-1450787"></a>

## ULandscapeLayerInfoObject::SetSplineFalloffModulationScale

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 234 · prototype

```
void ULandscapeLayerInfoObject::SetSplineFalloffModulationScale(float InSplineFalloffModulationScale,bool bInModify,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453580)

<a id="sym-1450788"></a>

## ULandscapeLayerInfoObject::Serialize

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 238 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void ULandscapeLayerInfoObject::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453581)

<a id="sym-1450789"></a>

## ULandscapeLayerInfoObject::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 242 · prototype

```
void ULandscapeLayerInfoObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453582)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1450790"></a>

## ULandscapeLayerInfoObject::PostLoad

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 243 · prototype

```
void ULandscapeLayerInfoObject::PostLoad()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453583)

<a id="sym-1450791"></a>

## ULandscapeLayerInfoObject::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 247 · prototype

```
ULandscapeLayerInfoObject::DECLARE_MULTICAST_DELEGATE_OneParam(FOnLayerInfoDataChanged,const FOnLandscapeLayerInfoDataChangedParams &)
```

Явное объявление · строки 247–247

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLayerInfoDataChanged,const FOnLandscapeLayerInfoDataChangedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1450792"></a>

## ULandscapeLayerInfoObject::OnLayerInfoChanged

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 248 · function

```
FOnLayerInfoDataChanged::RegistrationType & ULandscapeLayerInfoObject::OnLayerInfoChanged() const
```

Границы Ctags · строки 248–251

```
250 Возвращает OnLayerInfoObjectChangedDelegate
```

<a id="sym-1450793"></a>

## ULandscapeLayerInfoObject::BroadcastOnLayerInfoObjectDataChanged

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 253 · prototype

```
void ULandscapeLayerInfoObject::BroadcastOnLayerInfoObjectDataChanged(FName InPropertyName,bool bInUserTriggered,bool bInRequiresLandscapeUpdate,bool bInHasValueChanged,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453584)

<a id="sym-1450794"></a>

## ULandscapeLayerInfoObject::GenerateLayerUsageDebugColor

Source/Runtime/Landscape/Classes/LandscapeLayerInfoObject.h, строка 256 · prototype

```
FLinearColor ULandscapeLayerInfoObject::GenerateLayerUsageDebugColor() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453567)

<a id="sym-1450795"></a>

## FLandscapeMaterialTextureStreamingInfo::FLandscapeMaterialTextureStreamingInfo

Source/Runtime/Landscape/Classes/LandscapeMaterialInstanceConstant.h, строка 15 · function

```
GENERATED_USTRUCT_BODY () FLandscapeMaterialTextureStreamingInfo::FLandscapeMaterialTextureStreamingInfo()
```

AST · строки 15–17

```
16 Инициализирует — : TexelFactor(0.0f)
17 Пустое тело функции.
```

<a id="sym-1450796"></a>

## ULandscapeMaterialInstanceConstant::WritesToRuntimeVirtualTexture

Source/Runtime/Landscape/Classes/LandscapeMaterialInstanceConstant.h, строка 46 · prototype

```
bool ULandscapeMaterialInstanceConstant::WritesToRuntimeVirtualTexture() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453830)

<a id="sym-1450797"></a>

## ULandscapeMaterialInstanceConstant::PostLoad

Source/Runtime/Landscape/Classes/LandscapeMaterialInstanceConstant.h, строка 48 · prototype

```
void ULandscapeMaterialInstanceConstant::PostLoad()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453828)

<a id="sym-1450798"></a>

## ULandscapeMaterialInstanceConstant::PostEditChangeProperty

Source/Runtime/Landscape/Classes/LandscapeMaterialInstanceConstant.h, строка 50 · prototype

```
void ULandscapeMaterialInstanceConstant::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453831)

<a id="sym-1450799"></a>

## ULandscapeMaterialInstanceConstant::AllocatePermutationResource

Source/Runtime/Landscape/Classes/LandscapeMaterialInstanceConstant.h, строка 52 · prototype

```
FMaterialResource * ULandscapeMaterialInstanceConstant::AllocatePermutationResource()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453863)

<a id="sym-1450800"></a>

## ULandscapeMaterialInstanceConstant::HasOverridenBaseProperties

Source/Runtime/Landscape/Classes/LandscapeMaterialInstanceConstant.h, строка 53 · prototype

```
bool ULandscapeMaterialInstanceConstant::HasOverridenBaseProperties() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453864)

<a id="sym-1450801"></a>

## ULandscapeMaterialInstanceConstant::AcquireTextureStreamingInfo

Source/Runtime/Landscape/Classes/LandscapeMaterialInstanceConstant.h, строка 56 · prototype

```
FLandscapeMaterialTextureStreamingInfo & ULandscapeMaterialInstanceConstant::AcquireTextureStreamingInfo(const FName & TextureName)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453832)

<a id="sym-1450802"></a>

## ULandscapeMaterialInstanceConstant::UpdateCachedTextureStreaming

Source/Runtime/Landscape/Classes/LandscapeMaterialInstanceConstant.h, строка 57 · prototype

```
void ULandscapeMaterialInstanceConstant::UpdateCachedTextureStreaming()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453833)

<a id="sym-1450803"></a>

## ULandscapeMaterialInstanceConstant::GetLandscapeTexelFactor

Source/Runtime/Landscape/Classes/LandscapeMaterialInstanceConstant.h, строка 61 · prototype

```
float ULandscapeMaterialInstanceConstant::GetLandscapeTexelFactor(const FName & TextureName) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453829)

<a id="sym-1450804"></a>

## ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::FTriMeshGeometryRef

Source/Runtime/Landscape/Classes/LandscapeMeshCollisionComponent.h, строка 43 · prototype

```
ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::FTriMeshGeometryRef()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451915)

<a id="sym-1450805"></a>

## ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::FTriMeshGeometryRef

Source/Runtime/Landscape/Classes/LandscapeMeshCollisionComponent.h, строка 44 · prototype

```
ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::FTriMeshGeometryRef(FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451916)

<a id="sym-1450806"></a>

## ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::~FTriMeshGeometryRef

Source/Runtime/Landscape/Classes/LandscapeMeshCollisionComponent.h, строка 45 · prototype

```
ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::~FTriMeshGeometryRef()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451917)

<a id="sym-1450807"></a>

## ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::GetResourceSizeEx

Source/Runtime/Landscape/Classes/LandscapeMeshCollisionComponent.h, строка 47 · prototype

```
void ULandscapeMeshCollisionComponent_DEPRECATED::FTriMeshGeometryRef::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451918)

<a id="sym-1450808"></a>

## ALandscapeMeshProxyActor::GetLandscapeMeshProxyComponent

Source/Runtime/Landscape/Classes/LandscapeMeshProxyActor.h, строка 22 · function

```
class:ULandscapeMeshProxyComponent * ALandscapeMeshProxyActor::GetLandscapeMeshProxyComponent() const
```

AST · строки 22–22

```
22 Возвращает LandscapeMeshProxyComponent
```

<a id="sym-1450809"></a>

## ULandscapeMeshProxyComponent::ULandscapeMeshProxyComponent

Source/Runtime/Landscape/Classes/LandscapeMeshProxyComponent.h, строка 21 · prototype

```
ULandscapeMeshProxyComponent::ULandscapeMeshProxyComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451791)

<a id="sym-1450810"></a>

## ULandscapeMeshProxyComponent::InitializeForLandscape

Source/Runtime/Landscape/Classes/LandscapeMeshProxyComponent.h, строка 53 · prototype

```
void ULandscapeMeshProxyComponent::InitializeForLandscape(ALandscapeProxy * Landscape,int8 InProxyLOD)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451793)

<a id="sym-1450811"></a>

## ULandscapeMeshProxyComponent::CreateSceneProxy

Source/Runtime/Landscape/Classes/LandscapeMeshProxyComponent.h, строка 55 · prototype

```
FPrimitiveSceneProxy * ULandscapeMeshProxyComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453899)

<a id="sym-1450812"></a>

## ULandscapeMeshProxyComponent::PostLoad

Source/Runtime/Landscape/Classes/LandscapeMeshProxyComponent.h, строка 56 · prototype

```
void ULandscapeMeshProxyComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451792)

<a id="sym-1450813"></a>

## UE::Landscape::Nanite::FAsyncBuildData::CheckForStallAndWarn

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 77 · prototype

```
bool UE::Landscape::Nanite::FAsyncBuildData::CheckForStallAndWarn()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453635)

<a id="sym-1450814"></a>

## ULandscapeNaniteComponent::ULandscapeNaniteComponent

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 87 · prototype

```
ULandscapeNaniteComponent::ULandscapeNaniteComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453636)

<a id="sym-1450815"></a>

## ULandscapeNaniteComponent::PostLoad

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 89 · prototype

```
void ULandscapeNaniteComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453637)

<a id="sym-1450816"></a>

## ULandscapeNaniteComponent::GetLandscapeProxy

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 92 · prototype

```
ALandscapeProxy * ULandscapeNaniteComponent::GetLandscapeProxy() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453639)

Комментарий исходника

```
Gets the landscape proxy actor which owns this component
```

<a id="sym-1450817"></a>

## ULandscapeNaniteComponent::GetLandscapeActor

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 95 · prototype

```
ALandscape * ULandscapeNaniteComponent::GetLandscapeActor() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453640)

Комментарий исходника

```
Get the landscape actor associated with this component.
```

<a id="sym-1450818"></a>

## ULandscapeNaniteComponent::GetProxyContentId

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 97 · function

```
const FGuid & ULandscapeNaniteComponent::GetProxyContentId() const
```

Границы Ctags · строки 97–100

```
99 Возвращает ProxyContentId
```

<a id="sym-1450819"></a>

## ULandscapeNaniteComponent::SetProxyContentId

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 102 · function

```
void ULandscapeNaniteComponent::SetProxyContentId(const FGuid & InProxyContentId)
```

Выполняет присваивание ProxyContentId из InProxyContentId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в ProxyContentId значение InProxyContentId
```

<a id="sym-1450820"></a>

## ULandscapeNaniteComponent::UpdatedSharedPropertiesFromActor

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 107 · prototype

```
void ULandscapeNaniteComponent::UpdatedSharedPropertiesFromActor()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453641)

<a id="sym-1450821"></a>

## ULandscapeNaniteComponent::SetEnabled

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 109 · prototype

```
void ULandscapeNaniteComponent::SetEnabled(bool bValue)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453642)

<a id="sym-1450822"></a>

## ULandscapeNaniteComponent::IsEnabled

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 111 · function

```
bool ULandscapeNaniteComponent::IsEnabled() const
```

AST · строки 111–114

```
113 Возвращает bEnabled
```

<a id="sym-1450823"></a>

## ULandscapeNaniteComponent::NeedsLoadForServer

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 116 · function

```
bool ULandscapeNaniteComponent::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-1450824"></a>

## ULandscapeNaniteComponent::NeedsLoadForTargetPlatform

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 117 · prototype

```
bool ULandscapeNaniteComponent::NeedsLoadForTargetPlatform(const class ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453643)

<a id="sym-1450825"></a>

## ULandscapeNaniteComponent::UpdateMaterials

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 120 · prototype

```
void ULandscapeNaniteComponent::UpdateMaterials()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453650)

Комментарий исходника

```
Copy the materials from the source ULandscapeComponents to this ULandscapeNaniteComponent's StaticMesh
```

<a id="sym-1450826"></a>

## ULandscapeNaniteComponent::GetSourceLandscapeComponents

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 122 · function

```
const TArray<TObjectPtr<ULandscapeComponent>> & ULandscapeNaniteComponent::GetSourceLandscapeComponents() const
```

Границы Ctags · строки 122–122

```
122 Возвращает SourceLandscapeComponents
```

<a id="sym-1450827"></a>

## ULandscapeNaniteComponent::SetSourceLandscapeComponents

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 123 · prototype

```
void ULandscapeNaniteComponent::SetSourceLandscapeComponents(const TArray<ULandscapeComponent * > & InSourceLandscapeComponents)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453651)

<a id="sym-1450828"></a>

## ULandscapeNaniteComponent::CollectPSOPrecacheData

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 127 · prototype

```
void ULandscapeNaniteComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453638)

Комментарий исходника

```
Collect all the PSO precache data used by the static mesh component
```

<a id="sym-1450829"></a>

## ULandscapeNaniteComponent::InitializeForLandscape

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 149 · prototype

```
bool ULandscapeNaniteComponent::InitializeForLandscape(ALandscapeProxy * Landscape,const FGuid & NewProxyContentId,const TArray<ULandscapeComponent * > & InComponentsToExport,int32 InNaniteComponentIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453653)

Комментарий исходника

```
Generates the Nanite static mesh, stores the content Id.
@param Landscape Proxy to generate the mesh for
@param NewProxyContentId Hash of the content that this mesh corresponds to

@return true if the Nanite mesh creation was successful
```

<a id="sym-1450830"></a>

## ULandscapeNaniteComponent::InitializeForLandscapeAsync

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 151 · prototype

```
FGraphEventRef ULandscapeNaniteComponent::InitializeForLandscapeAsync(ALandscapeProxy * Landscape,const FGuid & NewProxyContentId,const TArray<ULandscapeComponent * > & InComponentsToExport,int32 InNaniteComponentIndex)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453645)

<a id="sym-1450831"></a>

## ULandscapeNaniteComponent::InitializePlatformForLandscape

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 160 · prototype

```
bool ULandscapeNaniteComponent::InitializePlatformForLandscape(ALandscapeProxy * Landscape,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453654)

Комментарий исходника

```
Ensures the cooked cached platform data of the Nanite static mesh is finished. It is necessary to ensure that StreamablePages are loaded from DDC
@param Landscape Proxy for this Nanite landscape component
@param TargetPlatform info about the platform being cooked

@return true if the Nanite mesh creation was successful
```

<a id="sym-1450832"></a>

## ULandscapeNaniteComponent::CreateSceneProxy

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 163 · prototype

```
FPrimitiveSceneProxy * ULandscapeNaniteComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453902)

<a id="sym-1450833"></a>

## ULandscapeNaniteComponent::IsHLODRelevant

Source/Runtime/Landscape/Classes/LandscapeNaniteComponent.h, строка 165 · prototype

```
bool ULandscapeNaniteComponent::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453644)

<a id="sym-1450834"></a>

## FLandscapePhysicalMaterialRenderTask::FLandscapePhysicalMaterialRenderTask

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 19 · function

```
FLandscapePhysicalMaterialRenderTask::FLandscapePhysicalMaterialRenderTask()
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-1450835"></a>

## FLandscapePhysicalMaterialRenderTask::~FLandscapePhysicalMaterialRenderTask

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 22 · function

```
FLandscapePhysicalMaterialRenderTask::~FLandscapePhysicalMaterialRenderTask()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Release()
```

<a id="sym-1450836"></a>

## FLandscapePhysicalMaterialRenderTask::Init

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 28 · prototype

```
bool FLandscapePhysicalMaterialRenderTask::Init(class ULandscapeComponent const * LandscapeComponent,uint32 InHash)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453697)

Комментарий исходника

```
Initialize the task for a component. A task in progress can safely call Init() again to rekick the task. Returns false if no physical material needs to be rendered.
```

<a id="sym-1450837"></a>

## FLandscapePhysicalMaterialRenderTask::Release

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 30 · prototype

```
void FLandscapePhysicalMaterialRenderTask::Release()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453698)

Комментарий исходника

```
Release the task. After calling this IsValid() will return false until we call Init() again.
```

<a id="sym-1450838"></a>

## FLandscapePhysicalMaterialRenderTask::IsValid

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 33 · prototype

```
bool FLandscapePhysicalMaterialRenderTask::IsValid() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453699)

Комментарий исходника

```
Returns true if Init() has been called without a Release().
```

<a id="sym-1450839"></a>

## FLandscapePhysicalMaterialRenderTask::IsComplete

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 35 · prototype

```
bool FLandscapePhysicalMaterialRenderTask::IsComplete() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453700)

Комментарий исходника

```
Returns true if the task is complete and the result is available.
```

<a id="sym-1450840"></a>

## FLandscapePhysicalMaterialRenderTask::IsInProgress

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 37 · prototype

```
bool FLandscapePhysicalMaterialRenderTask::IsInProgress() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453701)

Комментарий исходника

```
Is this Task in progress (valid and incomplete)
```

<a id="sym-1450841"></a>

## FLandscapePhysicalMaterialRenderTask::Tick

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 41 · prototype

```
void FLandscapePhysicalMaterialRenderTask::Tick()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453702)

Комментарий исходника

```
Update a task. Does nothing if the task is complete.
```

<a id="sym-1450842"></a>

## FLandscapePhysicalMaterialRenderTask::Flush

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 43 · prototype

```
void FLandscapePhysicalMaterialRenderTask::Flush()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453703)

Комментарий исходника

```
Flush a task to completion. This may stall waiting for completion.
```

<a id="sym-1450843"></a>

## FLandscapePhysicalMaterialRenderTask::GetResultIds

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 46 · prototype

```
TArray<uint8> const & FLandscapePhysicalMaterialRenderTask::GetResultIds() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453706)

Комментарий исходника

```
Get the result data. Assumes that IsComplete() is true. This doesn't Release() the data.
```

<a id="sym-1450844"></a>

## FLandscapePhysicalMaterialRenderTask::GetResultMaterials

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 48 · prototype

```
TArray<class UPhysicalMaterial * > const & FLandscapePhysicalMaterialRenderTask::GetResultMaterials() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453707)

Комментарий исходника

```
Get the result data. Assumes that IsComplete() is true. This doesn't Release() the data.
```

<a id="sym-1450845"></a>

## FLandscapePhysicalMaterialRenderTask::GetHash

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 50 · function

```
uint32 FLandscapePhysicalMaterialRenderTask::GetHash() const
```

AST · строки 50–50

```
50 Возвращает Hash
```

<a id="sym-1450846"></a>

## FLandscapePhysicalMaterialRenderTask::UpdateInternal

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 52 · prototype

```
void FLandscapePhysicalMaterialRenderTask::UpdateInternal(bool bInFlush)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453704)

<a id="sym-1450847"></a>

## FLandscapePhysicalMaterialRenderTask::FLandscapePhysicalMaterialRenderTask

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 58 · prototype

```
FLandscapePhysicalMaterialRenderTask::FLandscapePhysicalMaterialRenderTask(FLandscapePhysicalMaterialRenderTask const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1450848"></a>

## LandscapePhysicalMaterial::GarbageCollectTasks

Source/Runtime/Landscape/Classes/LandscapePhysicalMaterial.h, строка 66 · prototype

```
void LandscapePhysicalMaterial::GarbageCollectTasks()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453708)

Комментарий исходника

```
Optional call to allow garbage collection of any FLandscapePhysicalMaterialRenderTask resources and check for leaks.
```

<a id="sym-1450849"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 69 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLandscapeProxyComponentDataChanged,ALandscapeProxy *,const FLandscapeProxyComponentDataChangedParams &)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLandscapeProxyComponentDataChanged,ALandscapeProxy *,const FLandscapeProxyComponentDataChangedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1450850"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 74 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLandscapeProxyMaterialChanged,ALandscapeProxy *,const FOnLandscapeProxyMaterialChangedParams &)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLandscapeProxyMaterialChanged,ALandscapeProxy *,const FOnLandscapeProxyMaterialChangedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1450851"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 83 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLandscapeProxyFixupSharedDataDelegate,ALandscapeProxy *,const FOnLandscapeProxyFixupSharedDataParams &)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLandscapeProxyFixupSharedDataDelegate,ALandscapeProxy *,const FOnLandscapeProxyFixupSharedDataParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1450852"></a>

## FLandscapeGrassName::FLandscapeGrassName

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 95 · prototype

```
GENERATED_USTRUCT_BODY () FLandscapeGrassName::FLandscapeGrassName()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1450853"></a>

## FLandscapeGrassName::FLandscapeGrassName

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 96 · function

```
FLandscapeGrassName::FLandscapeGrassName(const FName & InName)
```

AST · строки 96–98

```
97 Инициализирует — : Name(InName)
98 Пустое тело функции.
```

<a id="sym-1450854"></a>

## FLandscapeGrassName::operator ==

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 104 · function

```
bool FLandscapeGrassName::operator ==(FLandscapeGrassName const & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 104–107

```
106 Возвращает Name == Other.Name
```

<a id="sym-1450855"></a>

## GetTypeHash

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 110 · function

```
uint32 GetTypeHash(const FLandscapeGrassName & InGrassName)
```

Возвращает результат GetTypeHash с аргументами InGrassName.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает GetTypeHash(InGrassName.Name)
```

<a id="sym-1450856"></a>

## FLandscapeTargetLayerSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 121 · prototype

```
FLandscapeTargetLayerSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450857"></a>

## FLandscapeTargetLayerSettings::FLandscapeTargetLayerSettings

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 130 · prototype

```
FLandscapeTargetLayerSettings::FLandscapeTargetLayerSettings()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1450858"></a>

## FLandscapeTargetLayerSettings::FLandscapeTargetLayerSettings

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 132 · function

```
FLandscapeTargetLayerSettings::FLandscapeTargetLayerSettings(ULandscapeLayerInfoObject * InLayerInfo,const FString & InFilePath=FString ())
```

AST · строки 132–136

```
133 Инициализирует — : LayerInfoObj(InLayerInfo) , ReimportLayerFilePath(InFilePath)
135 Пустое тело функции.
```

<a id="sym-1450859"></a>

## FLandscapeTargetLayerSettings::operator ==

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 138 · function

```
bool FLandscapeTargetLayerSettings::operator ==(const FLandscapeTargetLayerSettings & Other) const
```

Результат определяет оператор == для левого операнда LayerInfoObj и правого операнда Other.LayerInfoObj.

AST · строки 138–141

```
140 Возвращает LayerInfoObj == Other.LayerInfoObj
```

<a id="sym-1450860"></a>

## FLandscapeEditorLayerSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 148 · prototype

```
FLandscapeEditorLayerSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450861"></a>

## FLandscapeEditorLayerSettings::FLandscapeEditorLayerSettings

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 157 · function

```
FLandscapeEditorLayerSettings::FLandscapeEditorLayerSettings()
```

AST · строки 157–161

```
158 Инициализирует — : LayerInfoObj(nullptr) , ReimportLayerFilePath()
160 Пустое тело функции.
```

<a id="sym-1450862"></a>

## FLandscapeEditorLayerSettings::FLandscapeEditorLayerSettings

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 163 · function

```
FLandscapeEditorLayerSettings::FLandscapeEditorLayerSettings(ULandscapeLayerInfoObject * InLayerInfo,const FString & InFilePath=FString ())
```

AST · строки 163–167

```
164 Инициализирует — : LayerInfoObj(InLayerInfo) , ReimportLayerFilePath(InFilePath)
166 Пустое тело функции.
```

<a id="sym-1450863"></a>

## FLandscapeEditorLayerSettings::operator ==

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 170 · function

```
bool FLandscapeEditorLayerSettings::operator ==(const ULandscapeLayerInfoObject * LayerInfo) const
```

Результат определяет оператор == для левого операнда LayerInfoObj и правого операнда LayerInfo.

AST · строки 170–173

```
172 Возвращает LayerInfoObj == LayerInfo
```

<a id="sym-1450864"></a>

## FLandscapeImportLayerInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 195 · prototype

```
FLandscapeImportLayerInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450865"></a>

## FLandscapeImportLayerInfo::FLandscapeImportLayerInfo

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 212 · function

```
FLandscapeImportLayerInfo::FLandscapeImportLayerInfo(FName InLayerName=NAME_None)
```

AST · строки 212–217

```
213 Инициализирует — : LayerName(InLayerName) , LayerInfo(nullptr) , SourceFilePath("")
216 Пустое тело функции.
```

<a id="sym-1450866"></a>

## FLandscapeImportLayerInfo::FLandscapeImportLayerInfo

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 219 · prototype

```
FLandscapeImportLayerInfo::FLandscapeImportLayerInfo(const FLandscapeInfoLayerSettings & InLayerSettings)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453712)

<a id="sym-1450867"></a>

## FCachedLandscapeFoliage::FGrassCompKey::FGrassCompKey

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 309 · function

```
FCachedLandscapeFoliage::FGrassCompKey::FGrassCompKey()
```

AST · строки 309–317

```
310 Инициализирует — : SqrtSubsections(0) , CachedMaxInstancesPerComponent(0) , SubsectionX(0) , SubsectionY(0) , NumVarieties(0) , VarietyIndex(-1)
316 Пустое тело функции.
```

<a id="sym-1450868"></a>

## FCachedLandscapeFoliage::FGrassCompKey::operator ==

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 318 · function

```
bool FCachedLandscapeFoliage::FGrassCompKey::operator ==(const FGrassCompKey & Other) const
```

AST · строки 318–330

```
320 Возвращает SqrtSubsections == Other.SqrtSubsections && CachedMaxInstancesPerComponent == Other.CachedMaxInstancesPerComponent && SubsectionX == Other.SubsectionX && SubsectionY == Other.SubsectionY && BasedOn == Other.BasedOn && GrassType == Other.GrassType && GrassName == Other.GrassName && NumVarieties == Other.NumVarieties && VarietyIndex == Other.VarietyIndex
```

<a id="sym-1450869"></a>

## FCachedLandscapeFoliage::GetTypeHash

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 332 · function

```
uint32 FCachedLandscapeFoliage::GetTypeHash(const FGrassCompKey & Key)
```

AST · строки 332–335

```
334 Возвращает GetTypeHash(Key.BasedOn) ^ GetTypeHash(Key.GrassType) ^ GetTypeHash(Key.GrassName) ^ Key.SqrtSubsections ^ Key.CachedMaxInstancesPerComponent ^ (Key.SubsectionX << 16) ^ (Key.SubsectionY << 24) ^ (Key.NumVarieties << 3) ^ (Key.VarietyIndex << 13)
```

<a id="sym-1450870"></a>

## FCachedLandscapeFoliage::FGrassComp::FGrassComp

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 351 · function

```
FCachedLandscapeFoliage::FGrassComp::FGrassComp()
```

AST · строки 351–357

```
352 Инициализирует — : ExclusionChangeTag(0) , Pending(true) , PendingRemovalRebuild(false)
356 Вызывает Touch()
```

<a id="sym-1450871"></a>

## FCachedLandscapeFoliage::FGrassComp::Touch

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 358 · function

```
void FCachedLandscapeFoliage::FGrassComp::Touch()
```

AST · строки 358–362

```
360 Записывает в LastUsedFrameNumber значение GFrameNumber
361 Записывает в LastUsedTime значение FPlatformTime::Seconds()
```

<a id="sym-1450872"></a>

## FCachedLandscapeFoliage::FGrassCompKeyFuncs::GetSetKey

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 367 · function

```
KeyInitType FCachedLandscapeFoliage::FGrassCompKeyFuncs::GetSetKey(const FGrassComp & Element)
```

AST · строки 367–370

```
369 Возвращает Element.Key
```

<a id="sym-1450873"></a>

## FCachedLandscapeFoliage::FGrassCompKeyFuncs::Matches

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 372 · function

```
bool FCachedLandscapeFoliage::FGrassCompKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 372–375

```
374 Возвращает A == B
```

<a id="sym-1450874"></a>

## FCachedLandscapeFoliage::FGrassCompKeyFuncs::GetKeyHash

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 377 · function

```
uint32 FCachedLandscapeFoliage::FGrassCompKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает GetTypeHash(Key)
```

<a id="sym-1450875"></a>

## FCachedLandscapeFoliage::ClearCache

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 386 · function

```
void FCachedLandscapeFoliage::ClearCache()
```

Передаёт управление CachedGrassComps.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает CachedGrassComps.Empty()
```

<a id="sym-1450876"></a>

## FAsyncGrassTask::FAsyncGrassTask

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 399 · prototype

```
FAsyncGrassTask::FAsyncGrassTask(FAsyncGrassBuilder * InBuilder,const FCachedLandscapeFoliage::FGrassCompKey & InKey,UHierarchicalInstancedStaticMeshComponent * InFoliage)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453360)

<a id="sym-1450877"></a>

## FAsyncGrassTask::DoWork

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 400 · prototype

```
void FAsyncGrassTask::DoWork()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453361)

<a id="sym-1450878"></a>

## FAsyncGrassTask::GetStatId

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 402 · function

```
TStatId FAsyncGrassTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncGrassTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncGrassTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1450879"></a>

## FAsyncGrassTask::~FAsyncGrassTask

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 407 · prototype

```
FAsyncGrassTask::~FAsyncGrassTask()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453362)

<a id="sym-1450880"></a>

## FLandscapeProxyMaterialOverride::GENERATED_USTRUCT_BODY

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 413 · prototype

```
FLandscapeProxyMaterialOverride::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1450881"></a>

## FAsyncWorkMonitor::CheckIfUpdateTriggeredAndClear

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 435 · prototype

```
bool FAsyncWorkMonitor::CheckIfUpdateTriggeredAndClear(EAsyncWorkType WorkType)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451835)

<a id="sym-1450882"></a>

## FAsyncWorkMonitor::SetDelayedUpdateTimer

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 436 · prototype

```
void FAsyncWorkMonitor::SetDelayedUpdateTimer(EAsyncWorkType WorkType,float InSecondsUntilDelayedUpdateTrigger)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451836)

<a id="sym-1450883"></a>

## FAsyncWorkMonitor::Tick

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 437 · prototype

```
void FAsyncWorkMonitor::Tick(float Detaltime)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451837)

<a id="sym-1450884"></a>

## ALandscapeProxy::ALandscapeProxy

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 455 · prototype

```
ALandscapeProxy::ALandscapeProxy(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451513)

<a id="sym-1450885"></a>

## ALandscapeProxy::~ALandscapeProxy

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 457 · prototype

```
ALandscapeProxy::~ALandscapeProxy()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451789)

<a id="sym-1450886"></a>

## ALandscapeProxy::SetVirtualTextureRenderPassType

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 666 · prototype

```
void ALandscapeProxy::SetVirtualTextureRenderPassType(ERuntimeVirtualTextureMainPassType InType)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451909)

<a id="sym-1450887"></a>

## ALandscapeProxy::IsGrassTypeSummaryValid

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 723 · function

```
bool ALandscapeProxy::IsGrassTypeSummaryValid()
```

AST · строки 723–723

```
723 Возвращает LandscapeComponents.Num() == GrassTypeSummary.LandscapeComponentCount
```

<a id="sym-1450888"></a>

## ALandscapeProxy::InvalidateGrassTypeSummary

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 724 · function

```
void ALandscapeProxy::InvalidateGrassTypeSummary()
```

Выполняет присваивание GrassTypeSummary.LandscapeComponentCount из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 724–724

```
724 Записывает в GrassTypeSummary.LandscapeComponentCount значение -1
```

<a id="sym-1450889"></a>

## ALandscapeProxy::UpdateGrassTypeSummary

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 725 · prototype

```
void ALandscapeProxy::UpdateGrassTypeSummary()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453295)

<a id="sym-1450890"></a>

## ALandscapeProxy::GetDisableRuntimeGrassMapGeneration

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 727 · function

```
bool ALandscapeProxy::GetDisableRuntimeGrassMapGeneration()
```

AST · строки 727–727

```
727 Возвращает bDisableRuntimeGrassMapGeneration
```

<a id="sym-1450891"></a>

## ALandscapeProxy::SetDisableRuntimeGrassMapGenerationProxyOnly

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 728 · function

```
void ALandscapeProxy::SetDisableRuntimeGrassMapGenerationProxyOnly(bool bInDisableRuntimeGrassMapGeneration)
```

Выполняет присваивание bDisableRuntimeGrassMapGeneration из bInDisableRuntimeGrassMapGeneration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 728–728

```
728 Записывает в bDisableRuntimeGrassMapGeneration значение bInDisableRuntimeGrassMapGeneration
```

<a id="sym-1450892"></a>

## ALandscapeProxy::ShouldGenerateGrass

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 731 · prototype

```
bool ALandscapeProxy::ShouldGenerateGrass() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453296)

Комментарий исходника

```
Whether grass primitives should be generated for this landscape.
```

<a id="sym-1450893"></a>

## ALandscapeProxy::ChangeLODDistanceFactor

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1014 · prototype

```
void ALandscapeProxy::ChangeLODDistanceFactor(float InLODDistanceFactor)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453867)

Комментарий исходника

```
Change the Level of Detail distance factor
```

<a id="sym-1450894"></a>

## ALandscapeProxy::ChangeComponentScreenSizeToUseSubSections

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1017 · prototype

```
void ALandscapeProxy::ChangeComponentScreenSizeToUseSubSections(float InComponentScreenSizeToUseSubSections)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453866)

<a id="sym-1450895"></a>

## ALandscapeProxy::EditorSetLandscapeMaterial

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1021 · prototype

```
void ALandscapeProxy::EditorSetLandscapeMaterial(UMaterialInterface * NewLandscapeMaterial)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451906)

Комментарий исходника

```
Setter for LandscapeMaterial. Has no effect outside the editor.
```

<a id="sym-1450896"></a>

## ALandscapeProxy::EditorApplySpline

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1040 · prototype

```
void ALandscapeProxy::EditorApplySpline(USplineComponent * InSplineComponent,float StartWidth=200,float EndWidth=200,float StartSideFalloff=200,float EndSideFalloff=200,float StartRoll=0,float EndRoll=0,int32 NumSubdivisions=20,bool bRaiseHeights=true,bool bLowerHeights=true,ULandscapeLayerInfoObject * PaintLayer=nullptr,FName EditLayerName=TEXT (""))
```

[Разбор связанной реализации](symbols-1452.md#sym-1451901)

Комментарий исходника

```
Deform landscape using a given spline
@param InSplineComponent - The component containing the spline data
@param StartWidth - Width of the spline at the start node, in Spline Component local space
@param EndWidth   - Width of the spline at the end node, in Spline Component local space
@param StartSideFalloff - Width of the falloff at either side of the spline at the start node, in Spline Component local space
@param EndSideFalloff - Width of the falloff at either side of the spline at the end node, in Spline Component local space
@param StartRoll - Roll applied to the spline at the start node, in degrees. 0 is flat
@param EndRoll - Roll applied to the spline at the end node, in degrees. 0 is flat
@param NumSubdivisions - Number of triangles to place along the spline when applying it to the landscape. Higher numbers give better results, but setting it too high will be slow and may cause artifacts
@param bRaiseHeights - Allow the landscape to be raised up to the level of the spline. If both bRaiseHeights and bLowerHeights are false, no height modification of the landscape will be performed
@param bLowerHeights - Allow the landscape to be lowered down to the level of the spline. If both bRaiseHeights and bLowerHeights are false, no height modification of the landscape will be performed
@param PaintLayer - LayerInfo to paint, or none to skip painting. The landscape must be configured with the same layer info in one of its layers or this will do nothing!
@param EditLayerName - Name of the landscape edit layer to affect (in Edit Layers mode)
```

<a id="sym-1450897"></a>

## ALandscapeProxy::SetLandscapeMaterialTextureParameterValue

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1044 · prototype

```
void ALandscapeProxy::SetLandscapeMaterialTextureParameterValue(FName ParameterName,class UTexture * Value)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451903)

Комментарий исходника

```
Set an MID texture parameter value for all landscape components.
```

<a id="sym-1450898"></a>

## ALandscapeProxy::SetLandscapeMaterialVectorParameterValue

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1048 · prototype

```
void ALandscapeProxy::SetLandscapeMaterialVectorParameterValue(FName ParameterName,FLinearColor Value)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451904)

Комментарий исходника

```
Set an MID vector parameter value for all landscape components.
```

<a id="sym-1450899"></a>

## ALandscapeProxy::SetLandscapeMaterialScalarParameterValue

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1052 · prototype

```
void ALandscapeProxy::SetLandscapeMaterialScalarParameterValue(FName ParameterName,float Value)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451905)

Комментарий исходника

```
Set a MID scalar (float) parameter value for all landscape components.
```

<a id="sym-1450900"></a>

## ALandscapeProxy::PostRegisterAllComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1057 · prototype

```
void ALandscapeProxy::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451609)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1450901"></a>

## ALandscapeProxy::UnregisterAllComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1058 · prototype

```
void ALandscapeProxy::UnregisterAllComponents(bool bForReregister=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451611)

<a id="sym-1450902"></a>

## ALandscapeProxy::IsLevelBoundsRelevant

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1059 · function

```
bool ALandscapeProxy::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1059–1059

```
1059 Возвращает true
```

<a id="sym-1450903"></a>

## ALandscapeProxy::PostInitProperties

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1061 · prototype

```
void ALandscapeProxy::PostInitProperties()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451515)

<a id="sym-1450904"></a>

## ALandscapeProxy::FinishDestroy

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1062 · prototype

```
void ALandscapeProxy::FinishDestroy()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453016)

<a id="sym-1450905"></a>

## ALandscapeProxy::RerunConstructionScripts

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1065 · function

```
void ALandscapeProxy::RerunConstructionScripts()
```

AST · строки 1065–1065

```
1065 Пустое тело функции.
```

<a id="sym-1450906"></a>

## ALandscapeProxy::Destroyed

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1066 · prototype

```
void ALandscapeProxy::Destroyed()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451684)

<a id="sym-1450907"></a>

## ALandscapeProxy::EditorApplyScale

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1067 · prototype

```
void ALandscapeProxy::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452295)

<a id="sym-1450908"></a>

## ALandscapeProxy::EditorApplyMirror

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1068 · prototype

```
void ALandscapeProxy::EditorApplyMirror(const FVector & MirrorScale,const FVector & PivotLocation)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452296)

<a id="sym-1450909"></a>

## ALandscapeProxy::PostEditMove

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1069 · prototype

```
void ALandscapeProxy::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452297)

<a id="sym-1450910"></a>

## ALandscapeProxy::OnLoadedActorRemovedFromLevel

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1070 · prototype

```
void ALandscapeProxy::OnLoadedActorRemovedFromLevel()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452298)

<a id="sym-1450911"></a>

## ALandscapeProxy::GetDefaultGridSize

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1073 · function

```
uint32 ALandscapeProxy::GetDefaultGridSize(UWorld * InWorld) const
```

AST · строки 1073–1073

```
1073 Возвращает 1
```

<a id="sym-1450912"></a>

## ALandscapeProxy::GetGridGuid

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1074 · function

```
FGuid ALandscapeProxy::GetGridGuid() const
```

AST · строки 1074–1074

```
1074 Возвращает LandscapeGuid
```

<a id="sym-1450913"></a>

## ALandscapeProxy::CreateClassActorDesc

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1075 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> ALandscapeProxy::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452184)

<a id="sym-1450914"></a>

## ALandscapeProxy::EditorCanAttachTo

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1076 · function

```
bool ALandscapeProxy::EditorCanAttachTo(const AActor * InParent,FText & OutReason) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1076–1076

```
1076 Возвращает false
```

<a id="sym-1450915"></a>

## ALandscapeProxy::GetReferencedContentObjects

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1077 · prototype

```
bool ALandscapeProxy::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452185)

<a id="sym-1450916"></a>

## ALandscapeProxy::IsNaniteEnabled

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1078 · function

```
bool ALandscapeProxy::IsNaniteEnabled() const
```

AST · строки 1078–1078

```
1078 Возвращает bEnableNanite
```

<a id="sym-1450917"></a>

## ALandscapeProxy::GetNaniteLODIndex

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1079 · function

```
int32 ALandscapeProxy::GetNaniteLODIndex() const
```

AST · строки 1079–1079

```
1079 Возвращает NaniteLODIndex
```

<a id="sym-1450918"></a>

## ALandscapeProxy::IsNaniteSkirtEnabled

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1080 · function

```
bool ALandscapeProxy::IsNaniteSkirtEnabled() const
```

AST · строки 1080–1080

```
1080 Возвращает bNaniteSkirtEnabled
```

<a id="sym-1450919"></a>

## ALandscapeProxy::GetNaniteSkirtDepth

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1081 · function

```
float ALandscapeProxy::GetNaniteSkirtDepth() const
```

AST · строки 1081–1081

```
1081 Возвращает NaniteSkirtDepth
```

<a id="sym-1450920"></a>

## ALandscapeProxy::GetNanitePositionPrecision

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1082 · function

```
int32 ALandscapeProxy::GetNanitePositionPrecision() const
```

AST · строки 1082–1082

```
1082 Возвращает NanitePositionPrecision
```

<a id="sym-1450921"></a>

## ALandscapeProxy::GetNaniteMaxEdgeLengthFactor

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1083 · function

```
float ALandscapeProxy::GetNaniteMaxEdgeLengthFactor() const
```

AST · строки 1083–1083

```
1083 Возвращает NaniteMaxEdgeLengthFactor
```

<a id="sym-1450922"></a>

## ALandscapeProxy::GetOutdatedDataFlags

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1084 · prototype

```
UE::Landscape::EOutdatedDataFlags ALandscapeProxy::GetOutdatedDataFlags() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451801)

<a id="sym-1450923"></a>

## ALandscapeProxy::UpdateNaniteSharedPropertiesFromActor

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1086 · prototype

```
void ALandscapeProxy::UpdateNaniteSharedPropertiesFromActor()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451803)

<a id="sym-1450924"></a>

## ALandscapeProxy::RemoveNaniteComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1087 · prototype

```
void ALandscapeProxy::RemoveNaniteComponents()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451812)

<a id="sym-1450925"></a>

## ALandscapeProxy::ClearNaniteTransactional

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1088 · prototype

```
void ALandscapeProxy::ClearNaniteTransactional()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451802)

<a id="sym-1450926"></a>

## ALandscapeProxy::NumNaniteRequiredComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1091 · function

```
int32 ALandscapeProxy::NumNaniteRequiredComponents() const
```

AST · строки 1091–1091

```
1091 Возвращает FMath::DivideAndRoundUp(LandscapeComponents.Num(), NaniteMaxComponents)
```

<a id="sym-1450927"></a>

## ALandscapeProxy::AreNaniteComponentsValid

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1094 · prototype

```
bool ALandscapeProxy::AreNaniteComponentsValid(const FGuid & InProxyContentId) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451825)

<a id="sym-1450928"></a>

## ALandscapeProxy::HasNaniteComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1095 · function

```
bool ALandscapeProxy::HasNaniteComponents() const
```

AST · строки 1095–1095

```
1095 Возвращает !NaniteComponents.IsEmpty()
```

<a id="sym-1450929"></a>

## ALandscapeProxy::GetNanitePrimitiveComponentIds

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1096 · prototype

```
TSet<FPrimitiveComponentId> ALandscapeProxy::GetNanitePrimitiveComponentIds() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451826)

<a id="sym-1450930"></a>

## ALandscapeProxy::AuditNaniteMaterials

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1098 · prototype

```
bool ALandscapeProxy::AuditNaniteMaterials() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451827)

<a id="sym-1450931"></a>

## ALandscapeProxy::EnableNaniteComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1099 · prototype

```
void ALandscapeProxy::EnableNaniteComponents(bool bInNaniteActive)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451813)

<a id="sym-1450932"></a>

## ALandscapeProxy::GetHeightAtLocation

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1101 · prototype

```
TOptional<float> ALandscapeProxy::GetHeightAtLocation(FVector Location,EHeightfieldSource HeightFieldSource=EHeightfieldSource::Complex) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1452000)

<a id="sym-1450933"></a>

## ALandscapeProxy::GetPhysicalMaterialAtLocation

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1102 · prototype

```
UPhysicalMaterial * ALandscapeProxy::GetPhysicalMaterialAtLocation(FVector Location,EHeightfieldSource HeightFieldSOurce=EHeightfieldSource::Complex) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452001)

<a id="sym-1450934"></a>

## ALandscapeProxy::GetHeightValues

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1105 · prototype

```
void ALandscapeProxy::GetHeightValues(int32 & SizeX,int32 & SizeY,TArray<float> & ArrayValue) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452002)

Комментарий исходника

```
Fills an array with height values *
```

<a id="sym-1450935"></a>

## ALandscapeProxy::GetLandscapeGuid

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1111 · function

```
FGuid ALandscapeProxy::GetLandscapeGuid() const
```

AST · строки 1111–1111

```
1111 Возвращает LandscapeGuid
```

<a id="sym-1450936"></a>

## ALandscapeProxy::SetLandscapeGuid

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1112 · function

```
void ALandscapeProxy::SetLandscapeGuid(const FGuid & Guid,bool bValidateGuid=true)
```

AST · строки 1112–1118

```
1115 Вызывает check(!bValidateGuid || (OriginalLandscapeGuid == LandscapeGuid) || !OriginalLandscapeGuid.IsValid())
1116 Записывает в LandscapeGuid значение Guid
1117 Записывает в OriginalLandscapeGuid значение Guid
```

<a id="sym-1450937"></a>

## ALandscapeProxy::ComputeLandscapeKey

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1121 · prototype

```
uint32 ALandscapeProxy::ComputeLandscapeKey() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453714)

Комментарий исходника

```
Computes the rendering key for this landscape proxy
```

<a id="sym-1450938"></a>

## ALandscapeProxy::ComputeLandscapeKey

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1122 · prototype

```
uint32 ALandscapeProxy::ComputeLandscapeKey(const UWorld * World,uint32 InLODGroupKey,FGuid InLandscapeGuid)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453715)

<a id="sym-1450939"></a>

## ALandscapeProxy::GetOriginalLandscapeGuid

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1127 · function

```
const FGuid & ALandscapeProxy::GetOriginalLandscapeGuid() const
```

Границы Ctags · строки 1127–1127

```
1127 Возвращает OriginalLandscapeGuid
```

<a id="sym-1450940"></a>

## ALandscapeProxy::SetLODGroupKeyInternal

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1129 · prototype

```
void ALandscapeProxy::SetLODGroupKeyInternal(uint32 InLODGroupKey)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451526)

<a id="sym-1450941"></a>

## ALandscapeProxy::GetLandscapeActor

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1132 · function

```
ALandscape * ALandscapeProxy::GetLandscapeActor()
```

Границы Ctags · строки 1132–1135

```
1135 Возвращает PerLODOverrideMaterials
```

<a id="sym-1450942"></a>

## ALandscapeProxy::SetPerLODOverrideMaterials

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1136 · prototype

```
void ALandscapeProxy::SetPerLODOverrideMaterials(const TArray<FLandscapePerLODMaterialOverride> & InValue)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453713)

<a id="sym-1450943"></a>

## ALandscapeProxy::SetGrassUpdateInterval

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1138 · function

```
void ALandscapeProxy::SetGrassUpdateInterval(int32 Interval)
```

Выполняет присваивание GrassUpdateInterval из Interval. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1138–1138

```
1138 Записывает в GrassUpdateInterval значение Interval
```

<a id="sym-1450944"></a>

## ALandscapeProxy::ShouldTickGrass

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1141 · function

```
bool ALandscapeProxy::ShouldTickGrass() const
```

AST · строки 1141–1159

```
1144 Если (!GrassTypeSummary.bHasAnyGrass)
1146   Возвращает false
1149 Объявляет — const int32 UpdateInterval = GetGrassUpdateInterval();
1150 Если (UpdateInterval > 1)
1152   Если ((GFrameNumber + FrameOffsetForTickInterval) % uint32(UpdateInterval))
1154     Возвращает false
1158 Возвращает true
```

<a id="sym-1450945"></a>

## ALandscapeProxy::ProcessAsyncGrassInstanceTasks

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1160 · prototype

```
void ALandscapeProxy::ProcessAsyncGrassInstanceTasks(bool bWaitAsyncTasks,bool bForceSync,const TSet<UHierarchicalInstancedStaticMeshComponent * > & StillUsed)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453359)

<a id="sym-1450946"></a>

## ALandscapeProxy::FlushGrassComponents

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1165 · prototype

```
void ALandscapeProxy::FlushGrassComponents(const TSet<ULandscapeComponent * > * OnlyForComponents=nullptr,bool bFlushGrassMaps=true)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453345)

Комментарий исходника

```
Flush the grass cache, removing grass instances on the given components (or all proxy components if the component set is not specified).
    bFlushGrassMaps will delete the grass data / density maps on the components as well, but only in editor mode, and only if the grass maps are renderable (i.e. they can be regenerated).
```

<a id="sym-1450947"></a>

## ALandscapeProxy::UpdateGrass

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1173 · prototype

```
void ALandscapeProxy::UpdateGrass(const TArray<FVector> & Cameras,int32 & InOutNumComponentsCreated,bool bForceSync=false)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453355)

Комментарий исходника

```
Update Grass -- Builds grass instances given the camera locations
@param Cameras to use for culling, if empty, then NO culling
@param InOutNumComponentsCreated, value can increase if components were created, it is also used internally to limit the number of creations
@param bForceSync if true, block and finish all work so that grass is fully populated for the given cameras
```

<a id="sym-1450948"></a>

## ALandscapeProxy::UpdateGrass

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1174 · prototype

```
void ALandscapeProxy::UpdateGrass(const TArray<FVector> & Cameras,bool bForceSync=false)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453354)

<a id="sym-1450949"></a>

## ALandscapeProxy::AddExclusionBox

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1183 · prototype

```
void ALandscapeProxy::AddExclusionBox(FWeakObjectPtr Owner,const FBox & BoxToRemove)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453347)

Комментарий исходника

```
TODO [jonathan.bard] : Rename to "AddGrassExclusionBox" + no reason for any of this to be static
```

<a id="sym-1450950"></a>

## ALandscapeProxy::RemoveExclusionBox

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1188 · prototype

```
void ALandscapeProxy::RemoveExclusionBox(FWeakObjectPtr Owner)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453348)

Комментарий исходника

```
Unregisters a previously-registered exclusion box. Landscape grass will be able to be spawned again in this area after the operation
@param Owner Identifier of the box to remove (see AddExclusionBox)
```

<a id="sym-1450951"></a>

## ALandscapeProxy::RemoveAllExclusionBoxes

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1193 · prototype

```
void ALandscapeProxy::RemoveAllExclusionBoxes()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453349)

Комментарий исходника

```
Unregisters all existing exclusion boxes.
```

<a id="sym-1450952"></a>

## ALandscapeProxy::RemoveInvalidExclusionBoxes

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1195 · prototype

```
void ALandscapeProxy::RemoveInvalidExclusionBoxes()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453350)

<a id="sym-1450953"></a>

## ALandscapeProxy::DebugDrawExclusionBoxes

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1197 · prototype

```
void ALandscapeProxy::DebugDrawExclusionBoxes(const UWorld * World)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453351)

<a id="sym-1450954"></a>

## ALandscapeProxy::InvalidateGeneratedComponentData

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1200 · prototype

```
void ALandscapeProxy::InvalidateGeneratedComponentData(const TSet<ULandscapeComponent * > & Components,bool bInvalidateLightingCache=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451830)

Комментарий исходника

```
Invalidate the precomputed grass and baked texture data for the specified components
```

<a id="sym-1450955"></a>

## ALandscapeProxy::InvalidateGeneratedComponentData

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1201 · prototype

```
void ALandscapeProxy::InvalidateGeneratedComponentData(const TArray<ULandscapeComponent * > & Components,bool bInvalidateLightingCache=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451829)

<a id="sym-1450956"></a>

## ALandscapeProxy::InvalidateGeneratedComponentData

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1204 · prototype

```
void ALandscapeProxy::InvalidateGeneratedComponentData(bool bInvalidateLightingCache=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451828)

Комментарий исходника

```
Invalidate the precomputed grass and baked texture data on all components
```

<a id="sym-1450957"></a>

## ALandscapeProxy::UpdateRenderingMethod

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1206 · prototype

```
void ALandscapeProxy::UpdateRenderingMethod()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451831)

<a id="sym-1450958"></a>

## ALandscapeProxy::UpdatePhysicalMaterialTasks

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1215 · prototype

```
bool ALandscapeProxy::UpdatePhysicalMaterialTasks(bool bInShouldMarkDirty=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451811)

Комментарий исходника

```
Update the landscape physical material render tasks
@param bInShouldMarkDirty indicates whether the proxy should be marked as dirty if anything was built

@return true if anything was built on this proxy
```

<a id="sym-1450959"></a>

## ALandscapeProxy::UpdatePhysicalMaterialTasksStatus

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1216 · prototype

```
void ALandscapeProxy::UpdatePhysicalMaterialTasksStatus(TSet<ULandscapeComponent * > * OutdatedComponents,int32 * OutdatedComponentsCount) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451810)

<a id="sym-1450960"></a>

## ALandscapeProxy::OnFeatureLevelChanged

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1219 · prototype

```
void ALandscapeProxy::OnFeatureLevelChanged(ERHIFeatureLevel::Type NewFeatureLevel)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451652)

Комментарий исходника

```
Editor notification when changing feature level
```

<a id="sym-1450961"></a>

## ALandscapeProxy::GetNaniteContentId

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1224 · prototype

```
FGuid ALandscapeProxy::GetNaniteContentId() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451484)

<a id="sym-1450962"></a>

## ALandscapeProxy::ValidateGrassTypeOverrides

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1226 · prototype

```
void ALandscapeProxy::ValidateGrassTypeOverrides()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451487)

<a id="sym-1450963"></a>

## ALandscapeProxy::CheckForErrors

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1231 · prototype

```
void ALandscapeProxy::CheckForErrors()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451486)

<a id="sym-1450964"></a>

## ALandscapeProxy::BeginCacheForCookedPlatformData

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1232 · prototype

```
void ALandscapeProxy::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451653)

<a id="sym-1450965"></a>

## ALandscapeProxy::OnCookEvent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1233 · prototype

```
void ALandscapeProxy::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451654)

<a id="sym-1450966"></a>

## ALandscapeProxy::PreSave

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1236 · prototype

```
void ALandscapeProxy::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451655)

<a id="sym-1450967"></a>

## ALandscapeProxy::Serialize

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1237 · prototype

```
void ALandscapeProxy::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451657)

<a id="sym-1450968"></a>

## ALandscapeProxy::AddReferencedObjects

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1238 · prototype

```
void ALandscapeProxy::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451658)

<a id="sym-1450969"></a>

## ALandscapeProxy::PostLoad

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1239 · prototype

```
void ALandscapeProxy::PostLoad()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451671)

<a id="sym-1450970"></a>

## ALandscapeProxy::CreateLandscapeInfo

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1242 · prototype

```
ULandscapeInfo * ALandscapeProxy::CreateLandscapeInfo(bool bMapCheck=false,bool bUpdateAllAddCollisions=true)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451531)

Комментарий исходника

```
Creates the LandscapeInfo if necessary, then registers this proxy with it
```

<a id="sym-1450971"></a>

## ALandscapeProxy::GetLandscapeInfo

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1243 · prototype

```
ULandscapeInfo * ALandscapeProxy::GetLandscapeInfo() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451532)

<a id="sym-1450972"></a>

## ALandscapeProxy::LandscapeActorToWorld

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1246 · prototype

```
FTransform ALandscapeProxy::LandscapeActorToWorld() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451533)

Комментарий исходника

```
Get the LandcapeActor-to-world transform with respect to landscape section offset
```

<a id="sym-1450973"></a>

## ALandscapeProxy::GetProxyBounds

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1249 · prototype

```
FBox ALandscapeProxy::GetProxyBounds() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451783)

Комментарий исходника

```
Differs from GetActorBounds as it only considers LandscapeComponents/CollisionComponents bounds
```

<a id="sym-1450974"></a>

## ALandscapeProxy::LandscapeExportHeightmapToRenderTarget

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1259 · prototype

```
bool ALandscapeProxy::LandscapeExportHeightmapToRenderTarget(UTextureRenderTarget2D * InRenderTarget,bool InExportHeightIntoRGChannel=false,bool InExportLandscapeProxies=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452386)

Комментарий исходника

```
Output a landscape heightmap to a render target
@param InRenderTarget - Valid render target with a format of RTF_RGBA16f, RTF_RGBA32f or RTF_RGBA8
@param InExportHeightIntoRGChannel - Tell us if we should export the height that is internally stored as R & G (for 16 bits) to a single R channel of the render target (the format need to be RTF_RGBA16f or RTF_RGBA32f)
								   Note that using RTF_RGBA16f with InExportHeightIntoRGChannel == false, could have precision loss.
@param InExportLandscapeProxies - Option to also export components of all proxies of Landscape actor (if LandscapeProxy is the Landscape Actor)
```

<a id="sym-1450975"></a>

## ALandscapeProxy::GetSectionBaseOffset

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1262 · prototype

```
FIntPoint ALandscapeProxy::GetSectionBaseOffset() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451680)

<a id="sym-1450976"></a>

## ALandscapeProxy::GetSectionBase

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1265 · prototype

```
FIntPoint ALandscapeProxy::GetSectionBase() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451681)

Комментарий исходника

```
Get landscape position in section space
```

<a id="sym-1450977"></a>

## ALandscapeProxy::GetSplinesComponent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1268 · function

```
ULandscapeSplinesComponent * ALandscapeProxy::GetSplinesComponent() const
```

AST · строки 1268–1268

```
1268 Возвращает SplineComponent
```

<a id="sym-1450978"></a>

## ALandscapeProxy::UpdateSharedProperties

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1269 · prototype

```
void ALandscapeProxy::UpdateSharedProperties(ULandscapeInfo * InLandscapeInfo)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451534)

<a id="sym-1450979"></a>

## ALandscapeProxy::IsSplineOwnerValid

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1270 · function

```
bool ALandscapeProxy::IsSplineOwnerValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1270–1270

```
1270 Возвращает true
```

<a id="sym-1450980"></a>

## ALandscapeProxy::GetLODScreenSizeArray

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1273 · prototype

```
TArray<float> ALandscapeProxy::GetLODScreenSizeArray() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451536)

Комментарий исходника

```
Retrieve the screen size at which each LOD should be rendered
```

<a id="sym-1450981"></a>

## ALandscapeProxy::CopySharedProperties

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1277 · prototype

```
void ALandscapeProxy::CopySharedProperties(ALandscapeProxy * InLandscape,bool bInExecutePostEditChangeProperty=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451688)

Комментарий исходника

```
Copy properties from parent Landscape actor
```

<a id="sym-1450982"></a>

## ALandscapeProxy::SynchronizeSharedProperties

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1285 · prototype

```
TArray<FName> ALandscapeProxy::SynchronizeSharedProperties(ALandscapeProxy * InLandscape,bool bInExecutePostEditChangeProperty=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451689)

Комментарий исходника

```
Enforce property sharing and requirements related to the parent Landscape actor
@param InLandscape the parent landscape to use as a template.
@param bInExecutePostEditChangeProperty When true, executes PostEditChangeProperty for each property synchronized
@return An array containing all synchronized properties names (properties that were different from the provided landscape).
```

<a id="sym-1450983"></a>

## ALandscapeProxy::IsSharedProperty

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1288 · prototype

```
bool ALandscapeProxy::IsSharedProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451690)

Комментарий исходника

```
Returns true if the property is shared.
```

<a id="sym-1450984"></a>

## ALandscapeProxy::IsSharedProperty

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1291 · prototype

```
bool ALandscapeProxy::IsSharedProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451691)

Комментарий исходника

```
Returns true if the property is shared.
```

<a id="sym-1450985"></a>

## ALandscapeProxy::IsPropertyInherited

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1294 · prototype

```
bool ALandscapeProxy::IsPropertyInherited(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451692)

Комментарий исходника

```
Returns true if the property is inherited.
```

<a id="sym-1450986"></a>

## ALandscapeProxy::IsPropertyOverridable

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1297 · prototype

```
bool ALandscapeProxy::IsPropertyOverridable(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451693)

Комментарий исходника

```
Returns true if the property is overridable
```

<a id="sym-1450987"></a>

## ALandscapeProxy::IsSharedPropertyOverridden

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1300 · function

```
bool ALandscapeProxy::IsSharedPropertyOverridden(const FName & InPropertyName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1300–1300

```
1300 Возвращает false
```

<a id="sym-1450988"></a>

## ALandscapeProxy::SetSharedPropertyOverride

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1303 · function

```
void ALandscapeProxy::SetSharedPropertyOverride(const FName & InPropertyName,const bool bIsOverriden,const bool bInExecutePostEditChangeProperty=true)
```

AST · строки 1303–1303

```
1303 Пустое тело функции.
```

<a id="sym-1450989"></a>

## ALandscapeProxy::OnLandscapeProxyFixupSharedData

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1306 · function

```
FOnLandscapeProxyFixupSharedDataDelegate::RegistrationType & ALandscapeProxy::OnLandscapeProxyFixupSharedData()
```

Границы Ctags · строки 1306–1306

```
1306 Возвращает OnLandscapeProxyFixupSharedDataDelegate
```

<a id="sym-1450990"></a>

## ALandscapeProxy::GetLandscapeMaterial

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1310 · prototype

```
UMaterialInterface * ALandscapeProxy::GetLandscapeMaterial(int8 InLODIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451694)

Комментарий исходника

```
Get Landscape Material assigned to this Landscape
```

<a id="sym-1450991"></a>

## ALandscapeProxy::GetLandscapeHoleMaterial

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1313 · prototype

```
UMaterialInterface * ALandscapeProxy::GetLandscapeHoleMaterial() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451696)

Комментарий исходника

```
Get Hole Landscape Material assigned to this Landscape
```

<a id="sym-1450992"></a>

## ALandscapeProxy::RetrieveAllLandscapeMaterials

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1319 · prototype

```
void ALandscapeProxy::RetrieveAllLandscapeMaterials(TSet<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451700)

Комментарий исходника

```
Retrieve the list of all materials that might be used by this landscape proxy or its components (LandscapeMaterial, LandscapeHoleMaterial, component overrides, etc.) 
@param OutMaterials list of unique materials retrieved. The materials found will be appended to the list
```

<a id="sym-1450993"></a>

## ALandscapeProxy::GetGrassTypesOverrides

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1321 · function

```
TMap<FLandscapeGrassName,TObjectPtr<ULandscapeGrassType>> ALandscapeProxy::GetGrassTypesOverrides() const
```

AST · строки 1321–1324

```
1323 Возвращает GrassTypesOverrides
```

<a id="sym-1450994"></a>

## ALandscapeProxy::SerializeStateHashes

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1328 · prototype

```
void ALandscapeProxy::SerializeStateHashes(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451795)

Комментарий исходника

```
Serialize all hashes/guids that record the current state of this proxy
```

<a id="sym-1450995"></a>

## ALandscapeProxy::SetSplinesComponent

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1330 · function

```
void ALandscapeProxy::SetSplinesComponent(ULandscapeSplinesComponent * InSplineComponent)
```

AST · строки 1330–1330

```
1330 Вызывает check(!SplineComponent || (SplineComponent == InSplineComponent))
1330 Записывает в SplineComponent значение InSplineComponent
```

<a id="sym-1450996"></a>

## ALandscapeProxy::SupportsForeignSplineMesh

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1332 · function

```
bool ALandscapeProxy::SupportsForeignSplineMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1332–1332

```
1332 Возвращает true
```

<a id="sym-1450997"></a>

## ALandscapeProxy::GetOutdatedGrassMapCount

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1334 · prototype

```
int32 ALandscapeProxy::GetOutdatedGrassMapCount() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453353)

<a id="sym-1450998"></a>

## ALandscapeProxy::BuildGrassMaps

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1335 · prototype

```
void ALandscapeProxy::BuildGrassMaps()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453352)

<a id="sym-1450999"></a>

## ALandscapeProxy::BuildPhysicalMaterial

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1341 · prototype

```
bool ALandscapeProxy::BuildPhysicalMaterial()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451809)

Комментарий исходника

```
Builds the physical materials on the components of this proxy

@return true if anything has been built
```

<a id="sym-1451000"></a>

## ALandscapeProxy::InvalidatePhysicalMaterial

Source/Runtime/Landscape/Classes/LandscapeProxy.h, строка 1342 · prototype

```
void ALandscapeProxy::InvalidatePhysicalMaterial()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451808)


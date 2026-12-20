# Записи 1036001–1037000

[По модулям](README.md) · [Предыдущий том](symbols-1036.md) · [Следующий том](symbols-1038.md)

<a id="sym-1036001"></a>

## FEdModeFoliage::BakeFoliage

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 498 · prototype

```
void FEdModeFoliage::BakeFoliage(UFoliageType * Settings,bool bSelectedOnly)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035855)

Комментарий исходника

```
Bake meshes to StaticMeshActors
```

<a id="sym-1036002"></a>

## FEdModeFoliage::CopySettingsObject

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 507 · prototype

```
UFoliageType * FEdModeFoliage::CopySettingsObject(UFoliageType * Settings)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035856)

Комментарий исходника

```
Copy the settings object for this static mesh

@param StaticMesh	The static mesh to copy the settings of.

@return The duplicated settings now assigned to the static mesh.
```

<a id="sym-1036003"></a>

## FEdModeFoliage::ReplaceSettingsObject

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 510 · prototype

```
void FEdModeFoliage::ReplaceSettingsObject(UFoliageType * OldSettings,UFoliageType * NewSettings)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035857)

Комментарий исходника

```
Replace the settings object for this static mesh with the one specified
```

<a id="sym-1036004"></a>

## FEdModeFoliage::SaveFoliageTypeObject

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 513 · prototype

```
UFoliageType * FEdModeFoliage::SaveFoliageTypeObject(UFoliageType * Settings,bool bPlaceholderAsset=false)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035858)

Комментарий исходника

```
Save the foliage type object. If it isn't an asset, will prompt the user for a location to save the new asset.
```

<a id="sym-1036005"></a>

## FEdModeFoliage::IncludeNonFoliageActors

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 515 · prototype

```
void FEdModeFoliage::IncludeNonFoliageActors(const TArray<const UFoliageType * > & FoliageTypes,bool bOnlyCurrentLevel)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035799)

<a id="sym-1036006"></a>

## FEdModeFoliage::ExcludeFoliageActors

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 517 · prototype

```
void FEdModeFoliage::ExcludeFoliageActors(const TArray<const UFoliageType * > & FoliageTypes,bool bOnlyCurrentLevel)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035798)

<a id="sym-1036007"></a>

## FEdModeFoliage::SelectInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 520 · prototype

```
void FEdModeFoliage::SelectInstances(const TArray<const UFoliageType * > & FoliageTypes,bool bSelect)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035800)

Комментарий исходника

```
Set/Clear selection for foliage instances of a specific types
```

<a id="sym-1036008"></a>

## FEdModeFoliage::SelectInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 523 · prototype

```
void FEdModeFoliage::SelectInstances(const UFoliageType * Settings,bool bSelect)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035801)

Комментарий исходника

```
Set/Clear selection for foliage instances of specific type
```

<a id="sym-1036009"></a>

## FEdModeFoliage::FocusSelectedInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 526 · prototype

```
void FEdModeFoliage::FocusSelectedInstances() const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035802)

Комментарий исходника

```
Focus on selected instances
```

<a id="sym-1036010"></a>

## FEdModeFoliage::SelectInvalidInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 529 · prototype

```
void FEdModeFoliage::SelectInvalidInstances(const TArray<const UFoliageType * > & FoliageTypes)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035817)

Комментарий исходника

```
Find and select instances that don't have valid base or 'off-ground'
```

<a id="sym-1036011"></a>

## FEdModeFoliage::SelectInvalidInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 532 · prototype

```
void FEdModeFoliage::SelectInvalidInstances(const UFoliageType * Settings)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035818)

Комментарий исходника

```
Find and select instances that don't have valid base or 'off-ground'
```

<a id="sym-1036012"></a>

## FEdModeFoliage::GetSelectedInstanceFoliageTypes

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 535 · prototype

```
void FEdModeFoliage::GetSelectedInstanceFoliageTypes(TArray<const UFoliageType * > & OutFoliageTypes) const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035816)

Комментарий исходника

```
Returns selected foliage types based on selected foliage instances
```

<a id="sym-1036013"></a>

## FEdModeFoliage::AdjustBrushRadius

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 538 · prototype

```
void FEdModeFoliage::AdjustBrushRadius(float Multiplier)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035819)

Комментарий исходника

```
Adjusts the radius of the foliage brush, using the given multiplier to adjust speed
```

<a id="sym-1036014"></a>

## FEdModeFoliage::AdjustPaintDensity

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 541 · prototype

```
void FEdModeFoliage::AdjustPaintDensity(float Multiplier)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035820)

Комментарий исходника

```
Adjusts the painting density of the foliage brush, using the given multiplier to adjust speed
```

<a id="sym-1036015"></a>

## FEdModeFoliage::AdjustUnpaintDensity

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 544 · prototype

```
void FEdModeFoliage::AdjustUnpaintDensity(float Multiplier)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035821)

Комментарий исходника

```
Adjusts the unpainting (erasing) density of the foliage brush, using the given multiplier to adjust speed
```

<a id="sym-1036016"></a>

## FEdModeFoliage::AddInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 547 · prototype

```
void FEdModeFoliage::AddInstances(UWorld * InWorld,const TArray<FDesiredFoliageInstance> & DesiredInstances,const FFoliagePaintingGeometryFilter & OverrideGeometryFilter,bool InRebuildFoliageTree=true)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035782)

Комментарий исходника

```
Add desired instances. Uses foliage settings to determine location/scale/rotation and whether instances should be ignored
```

<a id="sym-1036017"></a>

## FEdModeFoliage::OnEndPIE

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 550 · prototype

```
void FEdModeFoliage::OnEndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035737)

Комментарий исходника

```
Called as PIE ends
```

<a id="sym-1036018"></a>

## FEdModeFoliage::GetEditingState

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 553 · prototype

```
EFoliageEditingState FEdModeFoliage::GetEditingState() const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035736)

Комментарий исходника

```
Return the current foliage editing state
```

<a id="sym-1036019"></a>

## FEdModeFoliage::IsEditingEnabled

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 556 · function

```
bool FEdModeFoliage::IsEditingEnabled() const
```

AST · строки 556–559

```
558 Возвращает GetEditingState() == EFoliageEditingState::Enabled
```

<a id="sym-1036020"></a>

## FEdModeFoliage::OnSetPaint

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 566 · prototype

```
void FEdModeFoliage::OnSetPaint()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035748)

Комментарий исходника

```
Sets the tool mode to Paint.
```

<a id="sym-1036021"></a>

## FEdModeFoliage::OnSetReapplySettings

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 569 · prototype

```
void FEdModeFoliage::OnSetReapplySettings()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035749)

Комментарий исходника

```
Sets the tool mode to Reapply Settings.
```

<a id="sym-1036022"></a>

## FEdModeFoliage::OnSetSelectInstance

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 572 · prototype

```
void FEdModeFoliage::OnSetSelectInstance()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035750)

Комментарий исходника

```
Sets the tool mode to Select.
```

<a id="sym-1036023"></a>

## FEdModeFoliage::OnSetLasso

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 575 · prototype

```
void FEdModeFoliage::OnSetLasso()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035751)

Комментарий исходника

```
Sets the tool mode to Lasso Select.
```

<a id="sym-1036024"></a>

## FEdModeFoliage::OnSetPaintFill

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 578 · prototype

```
void FEdModeFoliage::OnSetPaintFill()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035752)

Комментарий исходника

```
Sets the tool mode to Paint Bucket.
```

<a id="sym-1036025"></a>

## FEdModeFoliage::OnSetErase

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 581 · prototype

```
void FEdModeFoliage::OnSetErase()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035753)

Комментарий исходника

```
Sets the tool mode to Erase
```

<a id="sym-1036026"></a>

## FEdModeFoliage::OnSetPlace

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 584 · prototype

```
void FEdModeFoliage::OnSetPlace()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035754)

Комментарий исходника

```
Sets the tool mode to Place Single Instance
```

<a id="sym-1036027"></a>

## FEdModeFoliage::OnReflectSelectionInPalette

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 587 · prototype

```
void FEdModeFoliage::OnReflectSelectionInPalette()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035755)

Комментарий исходника

```
Handle reflecting selected foliage types in the FoliagePalette
```

<a id="sym-1036028"></a>

## FEdModeFoliage::RemoveSelectedInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 590 · prototype

```
void FEdModeFoliage::RemoveSelectedInstances(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035813)

Комментарий исходника

```
Remove currently selected instances
```

<a id="sym-1036029"></a>

## FEdModeFoliage::GetFoliageTypeFilters

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 593 · prototype

```
void FEdModeFoliage::GetFoliageTypeFilters(TArray<const UClass * > & OutFilters) const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035815)

Комментарий исходника

```
Returns the list of valid FoliageType class filters
```

<a id="sym-1036030"></a>

## FEdModeFoliage::ForEachFoliageInfo

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 596 · prototype

```
void FEdModeFoliage::ForEachFoliageInfo(UWorld * InWorld,const UFoliageType * FoliageType,const FSphere & BrushSphere,TFunctionRef<bool (AInstancedFoliageActor * IFA,FFoliageInfo * FoliageInfo,const UFoliageType * FoliageType)> InOperation)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035746)

Комментарий исходника

```
Find the relevant foliage actor with the foliage type and run the operation
```

<a id="sym-1036031"></a>

## FEdModeFoliage::BindCommands

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 600 · prototype

```
void FEdModeFoliage::BindCommands()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035725)

<a id="sym-1036032"></a>

## FEdModeFoliage::CurrentToolUsesBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 601 · prototype

```
bool FEdModeFoliage::CurrentToolUsesBrush() const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035731)

<a id="sym-1036033"></a>

## FEdModeFoliage::HandleToolChanged

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 604 · prototype

```
void FEdModeFoliage::HandleToolChanged()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035744)

Комментарий исходника

```
Called when the user changes the current tool in the UI
```

<a id="sym-1036034"></a>

## FEdModeFoliage::ClearAllToolSelection

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 607 · prototype

```
void FEdModeFoliage::ClearAllToolSelection()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035745)

Комментарий исходника

```
Deselects all tools
```

<a id="sym-1036035"></a>

## FEdModeFoliage::AddInstancesForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 610 · prototype

```
void FEdModeFoliage::AddInstancesForBrush(UWorld * InWorld,const UFoliageType * Settings,const FSphere & BrushSphere,int32 DesiredInstanceCount,float Pressure)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035789)

Комментарий исходника

```
Add instances inside the brush to match DesiredInstanceCount
```

<a id="sym-1036036"></a>

## FEdModeFoliage::AddSingleInstanceForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 615 · prototype

```
bool FEdModeFoliage::AddSingleInstanceForBrush(UWorld * InWorld,const UFoliageType * Settings,float Pressure)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035788)

Комментарий исходника

```
Add single instance inside the brush 
@return true if instance was added successfully
```

<a id="sym-1036037"></a>

## FEdModeFoliage::RemoveInstancesForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 618 · prototype

```
void FEdModeFoliage::RemoveInstancesForBrush(UWorld * InWorld,const UFoliageType * Settings,const FSphere & BrushSphere,int32 DesiredInstanceCount,float Pressure)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035791)

Комментарий исходника

```
Remove instances inside the brush to match DesiredInstanceCount.
```

<a id="sym-1036038"></a>

## FEdModeFoliage::ApplyPaintBucket_Add

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 621 · prototype

```
void FEdModeFoliage::ApplyPaintBucket_Add(AActor * Actor)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035831)

Комментарий исходника

```
Apply paint bucket to actor
```

<a id="sym-1036039"></a>

## FEdModeFoliage::ApplyPaintBucket_Remove

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 622 · prototype

```
void FEdModeFoliage::ApplyPaintBucket_Remove(AActor * Actor)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035830)

<a id="sym-1036040"></a>

## FEdModeFoliage::ReapplyInstancesDensityForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 625 · prototype

```
void FEdModeFoliage::ReapplyInstancesDensityForBrush(UWorld * InWorld,const UFoliageType * Settings,const FSphere & BrushSphere,float Pressure)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035825)

Комментарий исходника

```
Reapply instance settings to exiting instances
```

<a id="sym-1036041"></a>

## FEdModeFoliage::ReapplyInstancesForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 626 · prototype

```
void FEdModeFoliage::ReapplyInstancesForBrush(UWorld * InWorld,const UFoliageType * Settings,const FSphere & BrushSphere,float Pressure,bool bSingleInstanceMode)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035822)

<a id="sym-1036042"></a>

## FEdModeFoliage::ReapplyInstancesForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 627 · prototype

```
void FEdModeFoliage::ReapplyInstancesForBrush(UWorld * InWorld,AInstancedFoliageActor * IFA,const UFoliageType * Settings,FFoliageInfo * MeshInfo,const FSphere & BrushSphere,float Pressure,bool bSingleInstanceMode)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035824)

<a id="sym-1036043"></a>

## FEdModeFoliage::SelectInstancesForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 630 · prototype

```
void FEdModeFoliage::SelectInstancesForBrush(UWorld * InWorld,const UFoliageType * Settings,const FSphere & BrushSphere,bool bSelect)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035795)

Комментарий исходника

```
Select instances inside the brush.
```

<a id="sym-1036044"></a>

## FEdModeFoliage::SelectInstanceAtLocation

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 633 · prototype

```
void FEdModeFoliage::SelectInstanceAtLocation(UWorld * InWorld,const UFoliageType * Settings,const FVector & BrushLocation,bool bSelect)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035793)

Комментарий исходника

```
Select instance closest to the brush.
```

<a id="sym-1036045"></a>

## FEdModeFoliage::SelectInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 636 · prototype

```
void FEdModeFoliage::SelectInstances(UWorld * InWorld,bool bSelect)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035803)

Комментарий исходника

```
Set/Clear selection for all foliage instances
```

<a id="sym-1036046"></a>

## FEdModeFoliage::SelectInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 639 · prototype

```
void FEdModeFoliage::SelectInstances(UWorld * InWorld,const UFoliageType * Settings,bool bSelect)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035804)

Комментарий исходника

```
Set/Clear selection for foliage instances of specific type
```

<a id="sym-1036047"></a>

## FEdModeFoliage::ApplySelection

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 642 · prototype

```
void FEdModeFoliage::ApplySelection(UWorld * InWorld,bool bApply)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035805)

Комментарий исходника

```
Propagate the selected foliage instances to the actual render foliage
```

<a id="sym-1036048"></a>

## FEdModeFoliage::UpdateInstancePartitioning

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 645 · prototype

```
void FEdModeFoliage::UpdateInstancePartitioning(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035806)

Комментарий исходника

```
Update Instances so that they are in the right partitioning level
```

<a id="sym-1036049"></a>

## FEdModeFoliage::PostTransformSelectedInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 648 · prototype

```
void FEdModeFoliage::PostTransformSelectedInstances(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035807)

Комментарий исходника

```
Called when transform transaction is done
```

<a id="sym-1036050"></a>

## FEdModeFoliage::TransformSelectedInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 651 · prototype

```
void FEdModeFoliage::TransformSelectedInstances(UWorld * InWorld,const FVector & InDrag,const FRotator & InRot,const FVector & InScale,bool bDuplicate)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035809)

Комментарий исходника

```
Applies relative transformation to selected instances
```

<a id="sym-1036051"></a>

## FEdModeFoliage::GetSelectionLocation

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 654 · prototype

```
bool FEdModeFoliage::GetSelectionLocation(UWorld * InWorld,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035811)

Комментарий исходника

```
Return true if OutLocation is valid
```

<a id="sym-1036052"></a>

## FEdModeFoliage::UpdateWidgetLocationToInstanceSelection

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 657 · prototype

```
void FEdModeFoliage::UpdateWidgetLocationToInstanceSelection()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035812)

Комментарий исходника

```
Updates ed mode widget location to currently selected instance
```

<a id="sym-1036053"></a>

## FEdModeFoliage::SnapInstanceToGround

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 660 · prototype

```
bool FEdModeFoliage::SnapInstanceToGround(AInstancedFoliageActor * InIFA,const UFoliageType * Settings,FFoliageInfo & Mesh,int32 InstanceIdx)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035837)

Комментарий исходника

```
Snap instance to the ground
```

<a id="sym-1036054"></a>

## FEdModeFoliage::SnapSelectedInstancesToGround

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 661 · prototype

```
void FEdModeFoliage::SnapSelectedInstancesToGround(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035833)

<a id="sym-1036055"></a>

## FEdModeFoliage::HandleOnActorSpawned

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 664 · prototype

```
void FEdModeFoliage::HandleOnActorSpawned(AActor * Actor)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035835)

Комментарий исходника

```
Callback for when an actor is spawned (to check if it's a new IFA)
```

<a id="sym-1036056"></a>

## FEdModeFoliage::HandleOnFoliageTypeMeshChanged

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 667 · prototype

```
void FEdModeFoliage::HandleOnFoliageTypeMeshChanged(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035836)

Комментарий исходника

```
Callback for when the mesh assigned to a foliage type referenced by an IFA is changed
```

<a id="sym-1036057"></a>

## FEdModeFoliage::AddInstancesImp

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 670 · prototype

```
bool FEdModeFoliage::AddInstancesImp(UWorld * InWorld,const UFoliageType * Settings,const TArray<FDesiredFoliageInstance> & DesiredInstances,const TArray<int32> & ExistingInstances=TArray<int32> (),const float Pressure=1.f,LandscapeLayerCacheData * LandscapeLayerCaches=nullptr,const FFoliageUISettings * UISettings=nullptr,const FFoliagePaintingGeometryFilter * OverrideGeometryFilter=nullptr,bool InRebuildFoliageTree=true)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035787)

Комментарий исходника

```
Common code for adding instances to world based on settings
```

<a id="sym-1036058"></a>

## FEdModeFoliage::CalculatePotentialInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 673 · prototype

```
void FEdModeFoliage::CalculatePotentialInstances(UWorld * InWorld,const UFoliageType * Settings,const TArray<FDesiredFoliageInstance> & DesiredInstances,TArray<FPotentialInstance> OutPotentialInstances[NUM_INSTANCE_BUCKETS],LandscapeLayerCacheData * LandscaleLayerCachesPtr,const FFoliageUISettings * UISettings,const FFoliagePaintingGeometryFilter * OverrideGeometryFilter=nullptr)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035781)

Комментарий исходника

```
Logic for determining which instances can be placed in the world
```

<a id="sym-1036059"></a>

## FEdModeFoliage::CalculatePotentialInstances_ThreadSafe

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 676 · prototype

```
void FEdModeFoliage::CalculatePotentialInstances_ThreadSafe(UWorld * InWorld,const UFoliageType * Settings,const TArray<FDesiredFoliageInstance> * DesiredInstances,TArray<FPotentialInstance> OutPotentialInstances[NUM_INSTANCE_BUCKETS],const FFoliageUISettings * UISettings,const int32 StartIdx,const int32 LastIdx,const FFoliagePaintingGeometryFilter * OverrideGeometryFilter=nullptr)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035780)

Комментарий исходника

```
Similar to CalculatePotentialInstances, but it doesn't do any overlap checks which are much harder to thread. Meant to be run in parallel for placing lots of instances
```

<a id="sym-1036060"></a>

## FEdModeFoliage::GetStaticMeshVertexColorForHit

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 679 · prototype

```
bool FEdModeFoliage::GetStaticMeshVertexColorForHit(const UStaticMeshComponent * InStaticMeshComponent,int32 InTriangleIndex,const FVector & InHitLocation,FColor & OutVertexColor)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035832)

Комментарий исходника

```
Lookup the vertex color corresponding to a location traced on a static mesh
```

<a id="sym-1036061"></a>

## FEdModeFoliage::IsUsingVertexColorMask

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 682 · prototype

```
bool FEdModeFoliage::IsUsingVertexColorMask(const UFoliageType * Settings)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035776)

Комментарий исходника

```
Returns true when at least one color channel is used by the vertex color mask
```

<a id="sym-1036062"></a>

## FEdModeFoliage::VertexMaskCheck

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 685 · prototype

```
bool FEdModeFoliage::VertexMaskCheck(const FHitResult & Hit,const UFoliageType * Settings)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035777)

Комментарий исходника

```
Does a filter based on the vertex color of a static mesh
```

<a id="sym-1036063"></a>

## FEdModeFoliage::SetBrushOpacity

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 688 · prototype

```
void FEdModeFoliage::SetBrushOpacity(const float InOpacity)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035778)

Комментарий исходника

```
Set the brush mesh opacity
```

<a id="sym-1036064"></a>

## FEdModeFoliage::GetPaintingBrushRadius

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 690 · prototype

```
float FEdModeFoliage::GetPaintingBrushRadius() const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035877)

<a id="sym-1036065"></a>

## FEdModeFoliage::RebuildFoliageTree

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 693 · prototype

```
void FEdModeFoliage::RebuildFoliageTree(const UFoliageType * Settings)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035784)

Комментарий исходника

```
Called if the foliage tree is outdated
```

<a id="sym-1036066"></a>

## FEdModeFoliage::BeginSelectionUpdate

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 696 · prototype

```
void FEdModeFoliage::BeginSelectionUpdate()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035785)

Комментарий исходника

```
Increments a counter that prevents sending out notifications until end selection is called  and counter reaches 0
```

<a id="sym-1036067"></a>

## FEdModeFoliage::EndSelectionUpdate

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 699 · prototype

```
void FEdModeFoliage::EndSelectionUpdate()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035786)

Комментарий исходника

```
Decrements counter and will notify editor of selection change if counter reaches 0
```

<a id="sym-1036068"></a>

## FFoliageEdModeToolkit::Init

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 23 · function

```
void FFoliageEdModeToolkit::Init(const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

AST · строки 23–28

```
25 Записывает в FoliageEdWidget значение SNew(SFoliageEdit)
27 Вызывает FModeToolkit::Init(InitToolkitHost)
```

<a id="sym-1036069"></a>

## FFoliageEdModeToolkit::GetToolkitFName

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 30 · function

```
FName FFoliageEdModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "FoliageEditMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FName("FoliageEditMode")
```

<a id="sym-1036070"></a>

## FFoliageEdModeToolkit::GetBaseToolkitName

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 35 · function

```
FText FFoliageEdModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "ToolkitName", "Foliage" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT( "ToolkitName", "Foliage" )
```

<a id="sym-1036071"></a>

## FFoliageEdModeToolkit::GetEditorMode

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 40 · function

```
class:FEdMode * FFoliageEdModeToolkit::GetEditorMode() const
```

AST · строки 40–43

```
42 Возвращает GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Foliage)
```

<a id="sym-1036072"></a>

## FFoliageEdModeToolkit::GetInlineContent

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 45 · function

```
TSharedPtr<SWidget> FFoliageEdModeToolkit::GetInlineContent() const
```

AST · строки 45–48

```
47 Возвращает FoliageEdWidget
```

<a id="sym-1036073"></a>

## FFoliageEdModeToolkit::RefreshFullList

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 50 · function

```
void FFoliageEdModeToolkit::RefreshFullList()
```

Передаёт управление FoliageEdWidget->RefreshFullList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает FoliageEdWidget->RefreshFullList()
```

<a id="sym-1036074"></a>

## FFoliageEdModeToolkit::NotifyFoliageTypeMeshChanged

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 55 · function

```
void FFoliageEdModeToolkit::NotifyFoliageTypeMeshChanged(class UFoliageType * FoliageType)
```

Передаёт управление FoliageEdWidget->NotifyFoliageTypeMeshChanged с аргументами FoliageType. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает FoliageEdWidget->NotifyFoliageTypeMeshChanged(FoliageType)
```

<a id="sym-1036075"></a>

## FFoliageEdModeToolkit::ReflectSelectionInPalette

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 60 · function

```
void FFoliageEdModeToolkit::ReflectSelectionInPalette()
```

Передаёт управление FoliageEdWidget->ReflectSelectionInPalette без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает FoliageEdWidget->ReflectSelectionInPalette()
```

<a id="sym-1036076"></a>

## FFoliageEdModeToolkit::GetToolPaletteNames

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 65 · function

```
void FFoliageEdModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

Выполняет присваивание InPaletteName из FoliagePaletteNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в InPaletteName значение FoliagePaletteNames
```

<a id="sym-1036077"></a>

## FFoliageEdModeToolkit::GetToolPaletteDisplayName

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 70 · function

```
FText FFoliageEdModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

AST · строки 70–77

```
72 Если (PaletteName == FoliageName)
74   Возвращает LOCTEXT("Foliage", "Foliage")
76 Возвращает FText()
```

<a id="sym-1036078"></a>

## FFoliageEdModeToolkit::BuildToolPalette

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 79 · function

```
void FFoliageEdModeToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolBarBuilder)
```

AST · строки 79–85

```
81 Если (PaletteName == FoliageName)
83   Вызывает FoliageEdWidget->CustomizeToolBarPalette(ToolBarBuilder)
```

<a id="sym-1036079"></a>

## FFoliageEdModeToolkit::OnToolPaletteChanged

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 87 · function

```
void FFoliageEdModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

AST · строки 87–90

```
88 Пустое тело функции.
```

<a id="sym-1036080"></a>

## FFoliageEdModeToolkit::GetActiveToolDisplayName

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 92 · function

```
FText FFoliageEdModeToolkit::GetActiveToolDisplayName() const
```

Возвращает результат FoliageEdWidget->GetActiveToolName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FoliageEdWidget->GetActiveToolName()
```

<a id="sym-1036081"></a>

## FFoliageEdModeToolkit::GetActiveToolMessage

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.cpp, строка 97 · function

```
FText FFoliageEdModeToolkit::GetActiveToolMessage() const
```

Возвращает результат FoliageEdWidget->GetActiveToolMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–101

```
100 Возвращает FoliageEdWidget->GetActiveToolMessage()
```

<a id="sym-1036082"></a>

## FFoliageEdModeToolkit::Init

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 19 · prototype

```
void FFoliageEdModeToolkit::Init(const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036068)

Комментарий исходника

```
Initializes the foliage mode toolkit
```

<a id="sym-1036083"></a>

## FFoliageEdModeToolkit::GetToolkitFName

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 22 · prototype

```
FName FFoliageEdModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036069)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1036084"></a>

## FFoliageEdModeToolkit::GetBaseToolkitName

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 23 · prototype

```
FText FFoliageEdModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036070)

<a id="sym-1036085"></a>

## FFoliageEdModeToolkit::GetEditorMode

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 24 · prototype

```
class:FEdMode * FFoliageEdModeToolkit::GetEditorMode() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036071)

<a id="sym-1036086"></a>

## FFoliageEdModeToolkit::GetInlineContent

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 25 · prototype

```
TSharedPtr<class SWidget> FFoliageEdModeToolkit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036072)

<a id="sym-1036087"></a>

## FFoliageEdModeToolkit::GetToolPaletteNames

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 28 · prototype

```
void FFoliageEdModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036076)

Комментарий исходника

```
Mode Toolbar Palettes *
```

<a id="sym-1036088"></a>

## FFoliageEdModeToolkit::GetToolPaletteDisplayName

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 29 · prototype

```
FText FFoliageEdModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036077)

<a id="sym-1036089"></a>

## FFoliageEdModeToolkit::BuildToolPalette

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 30 · prototype

```
void FFoliageEdModeToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036078)

<a id="sym-1036090"></a>

## FFoliageEdModeToolkit::GetActiveToolDisplayName

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 33 · prototype

```
FText FFoliageEdModeToolkit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036080)

Комментарий исходника

```
Modes Panel Header Information *
```

<a id="sym-1036091"></a>

## FFoliageEdModeToolkit::GetActiveToolMessage

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 34 · prototype

```
FText FFoliageEdModeToolkit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036081)

<a id="sym-1036092"></a>

## FFoliageEdModeToolkit::OnToolPaletteChanged

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 36 · prototype

```
void FFoliageEdModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036079)

<a id="sym-1036093"></a>

## FFoliageEdModeToolkit::RefreshFullList

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 38 · prototype

```
void FFoliageEdModeToolkit::RefreshFullList()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036073)

<a id="sym-1036094"></a>

## FFoliageEdModeToolkit::NotifyFoliageTypeMeshChanged

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 39 · prototype

```
void FFoliageEdModeToolkit::NotifyFoliageTypeMeshChanged(class UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036074)

<a id="sym-1036095"></a>

## FFoliageEdModeToolkit::ReflectSelectionInPalette

Source/Editor/FoliageEdit/Private/FoliageEdModeToolkit.h, строка 40 · prototype

```
void FFoliageEdModeToolkit::ReflectSelectionInPalette()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036075)

<a id="sym-1036096"></a>

## FFoliageEditCommands::RegisterCommands

Source/Editor/FoliageEdit/Private/FoliageEditActions.cpp, строка 14 · function

```
void FFoliageEditCommands::RegisterCommands()
```

AST · строки 14–36

```
16 Вызывает UI_COMMAND( DecreaseBrushSize, "Decrease Brush Size", "Decreases the size of the foliage brush", EUserInterfaceActionType::Button, FInputChord(EKeys::LeftBracket) )
17 Вызывает UI_COMMAND( IncreaseBrushSize, "Increase Brush Size", "Increases the size of the foliage brush", EUserInterfaceActionType::Button, FInputChord(EKeys::RightBracket) )
19 Вызывает UI_COMMAND( DecreasePaintDensity, "Decrease Brush Density", "Decreases the density of the foliage brush", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::LeftBracket) )
20 Вызывает UI_COMMAND( IncreasePaintDensity, "Increase Brush Density", "Increases the density of the foliage brush", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::RightBracket) )
22 Вызывает UI_COMMAND( DecreaseUnpaintDensity, "Decrease Erase Density", "Decreases the density of the foliage eraser", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::LeftBracket))
23 Вызывает UI_COMMAND( IncreaseUnpaintDensity, "Increase Erase Density", "Increases the density of the foliage eraser", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::RightBracket))
25 Вызывает UI_COMMAND( SetPaint, "Paint", "Paint", EUserInterfaceActionType::ToggleButton, FInputChord() )
26 Вызывает UI_COMMAND( SetReapplySettings, "Reapply", "Reapply settings to instances", EUserInterfaceActionType::ToggleButton, FInputChord() )
27 Вызывает UI_COMMAND( SetSelect, "Select", "Select", EUserInterfaceActionType::ToggleButton, FInputChord() )
28 Вызывает UI_COMMAND( SetLassoSelect, "Lasso", "Lasso Select", EUserInterfaceActionType::ToggleButton, FInputChord() )
29 Вызывает UI_COMMAND( SetPaintBucket, "Fill", "Paint Bucket", EUserInterfaceActionType::ToggleButton, FInputChord() )
31 Вызывает UI_COMMAND( SetNoSettings, "Hide Details", "Hide details.", EUserInterfaceActionType::ToggleButton, FInputChord() )
32 Вызывает UI_COMMAND( SetPaintSettings, "Show Painting settings", "Show painting settings.", EUserInterfaceActionType::ToggleButton, FInputChord() )
33 Вызывает UI_COMMAND( SetClusterSettings, "Show Instance settings", "Show settings for placed instances.", EUserInterfaceActionType::ToggleButton, FInputChord() )
35 Вызывает UI_COMMAND(ReflectSelectionInPalette, "Reflect Selection in Palette.", "Select foliage type in palette based on selected foliage instances.", EUserInterfaceActionType::None, FInputChord())
```

<a id="sym-1036097"></a>

## FFoliageEditCommands::FFoliageEditCommands

Source/Editor/FoliageEdit/Private/FoliageEditActions.h, строка 21 · function

```
FFoliageEditCommands::FFoliageEditCommands()
```

AST · строки 21–29

```
21 Инициализирует — : TCommands<FFoliageEditCommands> ( "FoliageEditMode", // Context name for fast lookup NSLOCTEXT("Contexts", "FoliageEditMode", "Foliage Edit Mode"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
28 Пустое тело функции.
```

<a id="sym-1036098"></a>

## FFoliageEditCommands::RegisterCommands

Source/Editor/FoliageEdit/Private/FoliageEditActions.h, строка 69 · prototype

```
void FFoliageEditCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036096)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1036099"></a>

## FFoliageEditModule::StartupModule

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 47 · function

```
void FFoliageEditModule::StartupModule()
```

AST · строки 47–91

```
49 Вызывает FEditorModeRegistry::Get().RegisterMode<FEdModeFoliage>( FBuiltinEditorModes::EM_Foliage, NSLOCTEXT("EditorModes", "FoliageMode", "Foliage"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.FoliageMode", "LevelEditor.FoliageMode.Small"), true, 400 )
56 Вызывает FFoliageEditCommands::Register()
59 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
60 Вызывает PropertyModule.RegisterCustomClassLayout("FoliageType", FOnGetDetailCustomizationInstance::CreateStatic(&FFoliageTypeDetails::MakeInstance))
61 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("FoliageTypeObject", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFoliageTypeObjectCustomization::MakeInstance))
63 Если (GUnrealEd)
65   Вызывает GUnrealEd->RegisterComponentVisualizer(UProceduralFoliageComponent::StaticClass()->GetFName(), MakeShareable(new FProceduralFoliageComponentVisualizer))
68 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
69 Вызывает PropertyEditor.RegisterCustomClassLayout("ProceduralFoliageComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FProceduralFoliageComponentDetails::MakeInstance))
72 Объявляет — auto ProceduralFoliageVolumeFactory = NewObject<UActorFactoryProceduralFoliage>();
73 Вызывает GEditor->ActorFactories.Add(ProceduralFoliageVolumeFactory)
75 Ветка препроцессора — #if WITH_EDITOR
77   Если (!GetDefault<UEditorExperimentalSettings>()->bProceduralFoliage)
79     Обновляет AProceduralFoliageVolume::StaticClass()->ClassFlags операцией |= с CLASS_NotPlaceable
80     Обновляет AProceduralFoliageBlockingVolume::StaticClass()->ClassFlags операцией |= с CLASS_NotPlaceable
83   Вызывает SubscribeEvents()
87 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UFoliageType_InstancedStaticMesh::StaticClass(), UFoliageType_ISMThumbnailRenderer::StaticClass())
88 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UFoliageType_Actor::StaticClass(), UFoliageType_ActorThumbnailRenderer::StaticClass())
90 Вызывает IFoliageEditModuleBase::SetFoliageEditModulePtr(this)
```

<a id="sym-1036100"></a>

## FFoliageEditModule::ShutdownModule

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 96 · function

```
void FFoliageEditModule::ShutdownModule()
```

AST · строки 96–125

```
98 Вызывает IFoliageEditModuleBase::SetFoliageEditModulePtr(nullptr)
100 Если (GUnrealEd)
102   Вызывает GUnrealEd->UnregisterComponentVisualizer(UProceduralFoliageComponent::StaticClass()->GetFName())
105 Вызывает FFoliageEditCommands::Unregister()
107 Вызывает FEditorModeRegistry::Get().UnregisterMode(FBuiltinEditorModes::EM_Foliage)
109 Если (!UObjectInitialized())
111   Завершает вызов без значения
114 Ветка препроцессора — #if WITH_EDITOR
115   Вызывает UnsubscribeEvents()
119 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
121   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
122   Вызывает PropertyModule.UnregisterCustomClassLayout("FoliageType")
123   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-1036101"></a>

## FFoliageEditModule::OnLevelActorDeleted

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 129 · function

```
void FFoliageEditModule::OnLevelActorDeleted(AActor * Actor)
```

AST · строки 129–138

```
131 Если (AProceduralFoliageVolume* ProceduralFoliageVolume = Cast<AProceduralFoliageVolume>(Actor))
133   Если (UProceduralFoliageComponent* ProceduralComponent = ProceduralFoliageVolume->ProceduralComponent)
135     Вызывает ProceduralComponent->RemoveProceduralContent()
```

<a id="sym-1036102"></a>

## FFoliageEditModule::NotifyAssetRemoved

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 140 · function

```
void FFoliageEditModule::NotifyAssetRemoved(const FAssetData & AssetInfo)
```

AST · строки 140–148

```
143 Цикл — for(TObjectIterator<AInstancedFoliageActor> It; It; ++It)
145   Объявляет — AInstancedFoliageActor* IFA = *It;
146   Вызывает IFA->CleanupDeletedFoliageType()
```

<a id="sym-1036103"></a>

## FFoliageEditModule::SubscribeEvents

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 150 · function

```
void FFoliageEditModule::SubscribeEvents()
```

AST · строки 150–161

```
152 Вызывает GEngine->OnLevelActorDeleted().Remove(OnLevelActorDeletedDelegateHandle)
153 Записывает в OnLevelActorDeletedDelegateHandle значение GEngine->OnLevelActorDeleted().AddRaw(this, &FFoliageEditModule::OnLevelActorDeleted)
155 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
156 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddRaw(this, &FFoliageEditModule::NotifyAssetRemoved)
158 Объявляет — auto ExperimentalSettings = GetMutableDefault<UEditorExperimentalSettings>();
159 Вызывает ExperimentalSettings->OnSettingChanged().Remove(OnExperimentalSettingChangedDelegateHandle)
160 Записывает в OnExperimentalSettingChangedDelegateHandle значение ExperimentalSettings->OnSettingChanged().AddRaw(this, &FFoliageEditModule::HandleExperimentalSettingChanged)
```

<a id="sym-1036104"></a>

## FFoliageEditModule::UnsubscribeEvents

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 163 · function

```
void FFoliageEditModule::UnsubscribeEvents()
```

AST · строки 163–176

```
165 Вызывает GEngine->OnLevelActorDeleted().Remove(OnLevelActorDeletedDelegateHandle)
166 Вызывает GetMutableDefault<UEditorExperimentalSettings>()->OnSettingChanged().Remove(OnExperimentalSettingChangedDelegateHandle)
168 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
170   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
171   Если (AssetRegistry)
173     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
```

<a id="sym-1036105"></a>

## FFoliageEditModule::HandleExperimentalSettingChanged

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 178 · function

```
void FFoliageEditModule::HandleExperimentalSettingChanged(FName PropertyName)
```

AST · строки 178–222

```
181 Объявляет — TArray<UClass*> PreviousVolumeClasses;
182 Вызывает UUnrealEdEngine::GetSortedVolumeClasses(&PreviousVolumeClasses)
184 Если (GetDefault<UEditorExperimentalSettings>()->bProceduralFoliage)
186   Обновляет AProceduralFoliageVolume::StaticClass()->ClassFlags операцией &= с ~CLASS_NotPlaceable
187   Обновляет AProceduralFoliageBlockingVolume::StaticClass()->ClassFlags операцией &= с ~CLASS_NotPlaceable
189 Иначе
191   Обновляет AProceduralFoliageVolume::StaticClass()->ClassFlags операцией |= с CLASS_NotPlaceable
192   Обновляет AProceduralFoliageBlockingVolume::StaticClass()->ClassFlags операцией |= с CLASS_NotPlaceable
196 Объявляет — TArray<UClass*> VolumeClasses;
197 Вызывает UUnrealEdEngine::GetSortedVolumeClasses(&VolumeClasses)
200 Перебор — for(FLevelEditorViewportClient* ViewClient : GUnrealEd->GetLevelViewportClients())
203   Объявляет — TMap<UClass*, bool> PreviousVolumeClassVisibility;
205   Цикл — for (int32 i = 0; i < ViewClient->VolumeActorVisibility.Num(); ++i)
207     Вызывает PreviousVolumeClassVisibility.Add(PreviousVolumeClasses[i], ViewClient->VolumeActorVisibility[i])
211   Вызывает ViewClient->VolumeActorVisibility.Init(true, VolumeClasses.Num())
214   Цикл — for (int32 i = 0; i < ViewClient->VolumeActorVisibility.Num(); ++i)
216     Объявляет — const bool* PreviousVisiblity = PreviousVolumeClassVisibility.Find(VolumeClasses[i]);
217     Записывает в ViewClient->VolumeActorVisibility[i] значение PreviousVisiblity != nullptr ? *PreviousVisiblity : true
221 Вызывает GUnrealEd->UpdateVolumeActorVisibility()
```

<a id="sym-1036106"></a>

## FFoliageEditModule::MoveSelectedFoliageToLevel

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 224 · function

```
void FFoliageEditModule::MoveSelectedFoliageToLevel(ULevel * InTargetLevel)
```

AST · строки 224–231

```
226 Вызывает ensure(GLevelEditorModeTools().IsModeActive(FBuiltinEditorModes::EM_Foliage))
228 Объявляет — FEdModeFoliage* FoliageMode = (FEdModeFoliage*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Foliage);
230 Вызывает FoliageMode->MoveSelectedFoliageToLevel(InTargetLevel)
```

<a id="sym-1036107"></a>

## FFoliageEditModule::UpdateMeshList

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 233 · function

```
void FFoliageEditModule::UpdateMeshList()
```

AST · строки 233–241

```
235 Объявляет — FEditorModeTools& EditorModeTools = GLevelEditorModeTools();
236 Если (EditorModeTools.IsModeActive(FBuiltinEditorModes::EM_Foliage))
238   Объявляет — FEdModeFoliage* FoliageMode = (FEdModeFoliage*)EditorModeTools.GetActiveMode(FBuiltinEditorModes::EM_Foliage);
239   Вызывает FoliageMode->PopulateFoliageMeshList()
```

<a id="sym-1036108"></a>

## FFoliageEditModule::CanMoveSelectedFoliageToLevel

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 243 · function

```
bool FFoliageEditModule::CanMoveSelectedFoliageToLevel(ULevel * InTargetLevel) const
```

AST · строки 243–250

```
245 Вызывает ensure(GLevelEditorModeTools().IsModeActive(FBuiltinEditorModes::EM_Foliage))
247 Объявляет — FEdModeFoliage* FoliageMode = (FEdModeFoliage*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Foliage);
249 Возвращает FoliageMode->CanMoveSelectedFoliageToLevel(InTargetLevel)
```

<a id="sym-1036109"></a>

## FFoliageEditModule::RegisterComponentBaseIDClassToIgnore

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 252 · function

```
void FFoliageEditModule::RegisterComponentBaseIDClassToIgnore(TSubclassOf<UActorComponent> InClassToIgnore)
```

AST · строки 252–255

```
254 Вызывает ComponentBaseIDClassesToIgnore.Add(InClassToIgnore.Get())
```

<a id="sym-1036110"></a>

## FFoliageEditModule::UnregisterComponentBaseIDClassToIgnore

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 257 · function

```
void FFoliageEditModule::UnregisterComponentBaseIDClassToIgnore(TSubclassOf<UActorComponent> InClassToUnregister)
```

AST · строки 257–260

```
259 Вызывает ComponentBaseIDClassesToIgnore.Remove(InClassToUnregister.Get())
```

<a id="sym-1036111"></a>

## FFoliageEditModule::ShouldIgnoreComponentForBaseID

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 262 · function

```
bool FFoliageEditModule::ShouldIgnoreComponentForBaseID(UActorComponent * InComponent) const
```

AST · строки 262–275

```
264 Перебор — for (TSoftObjectPtr<UClass> ClassToCheckPtr : ComponentBaseIDClassesToIgnore)
266   Если (UClass* ClassToCheck = ClassToCheckPtr.Get())
268     Если (InComponent->IsA(ClassToCheck))
270       Возвращает true
274 Возвращает false
```

<a id="sym-1036112"></a>

## IMPLEMENT_MODULE

Source/Editor/FoliageEdit/Private/FoliageEditModule.cpp, строка 284 · prototype

```
IMPLEMENT_MODULE(FFoliageEditModule,FoliageEdit)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1036113"></a>

## FFoliageEditUtility::SaveFoliageTypeObject

Source/Editor/FoliageEdit/Private/FoliageEditUtility.cpp, строка 47 · function

```
UFoliageType * FFoliageEditUtility::SaveFoliageTypeObject(UFoliageType * InFoliageType,bool bInPlaceholderAsset)
```

AST · строки 47–103

```
49 Объявляет — UFoliageType* TypeToSave = nullptr;
51 Если (!InFoliageType->IsAsset())
53   Объявляет — FString PackageName;
54   Объявляет — FString AssetName = InFoliageType->GetDefaultNewAssetName();
55   Объявляет — UObject* FoliageSource = InFoliageType->GetSource();
56   Если (FoliageSource)
59     Если (!bInPlaceholderAsset)
61       Записывает в AssetName значение FoliageSource->GetName() + TEXT("_FoliageType")
65     Записывает в PackageName значение FPackageName::GetLongPackagePath(FoliageSource->GetOutermost()->GetName()) + TEXT("/") + AssetName
68   Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
69   Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
70   Записывает в SaveAssetDialogConfig.DefaultPath значение FPaths::GetPath(PackageName)
71   Записывает в SaveAssetDialogConfig.DefaultAssetName значение AssetName
72   Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
74   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
75   Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
76   Если (!SaveObjectPath.IsEmpty())
78     Объявляет — FSoftObjectPath SoftObjectPath(SaveObjectPath);
79     Записывает в TypeToSave значение DuplicateFoliageTypeToNewPackage(SoftObjectPath.GetLongPackageName(), InFoliageType)
82 Иначе
84   Записывает в TypeToSave значение InFoliageType
88 Если (TypeToSave)
90   Объявляет — TArray<UPackage*> PackagesToSave;
91   Вызывает PackagesToSave.Add(TypeToSave->GetOutermost())
92   Объявляет — const bool bCheckDirty = false;
93   Объявляет — const bool bPromptToSave = false;
94   Объявляет — FEditorFileUtils::EPromptReturnCode ReturnValue = FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave);
96   Если (ReturnValue != FEditorFileUtils::PR_Success)
98     Записывает в TypeToSave значение nullptr
102 Возвращает TypeToSave
```

<a id="sym-1036114"></a>

## FFoliageEditUtility::DuplicateFoliageTypeToNewPackage

Source/Editor/FoliageEdit/Private/FoliageEditUtility.cpp, строка 105 · function

```
UFoliageType * FFoliageEditUtility::DuplicateFoliageTypeToNewPackage(const FString & InPackageName,UFoliageType * InFoliageType)
```

AST · строки 105–124

```
107 Объявляет — UPackage* Package = CreatePackage(*InPackageName);
108 Объявляет — UFoliageType* TypeToSave = nullptr;
111 Объявляет — EObjectFlags Transactional = InFoliageType->HasAnyFlags(RF_Transactional) ? RF_Transactional : RF_NoFlags;
113 Вызывает InFoliageType->ClearFlags(Transactional)
114 Записывает в TypeToSave значение Cast<UFoliageType>(StaticDuplicateObject(InFoliageType, Package, *FPackageName::GetLongPackageAssetName(InPackageName)))
115 Вызывает InFoliageType->SetFlags(Transactional)
117 Вызывает TypeToSave->SetFlags(RF_Standalone | RF_Public | Transactional)
118 Вызывает TypeToSave->Modify()
121 Вызывает FAssetRegistryModule::AssetCreated(TypeToSave)
123 Возвращает TypeToSave
```

<a id="sym-1036115"></a>

## FFoliageEditUtility::ReplaceFoliageTypeObject

Source/Editor/FoliageEdit/Private/FoliageEditUtility.cpp, строка 126 · function

```
void FFoliageEditUtility::ReplaceFoliageTypeObject(UWorld * InWorld,UFoliageType * OldType,UFoliageType * NewType)
```

AST · строки 126–159

```
128 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "FoliageMode_ReplaceSettingsObject", "Foliage Editing: Replace Settings Object"));
130 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
132   Объявляет — AInstancedFoliageActor* IFA = *It;
133   Вызывает IFA->Modify()
134   Объявляет — TUniqueObj<FFoliageInfo> OldInfo;
135   Если (IFA->RemoveFoliageInfoAndCopyValue(OldType, OldInfo))
138     Если (OldInfo->IsInitialized())
140       Вызывает OldInfo->Uninitialize()
145     Объявляет — FFoliageInfo* NewInfo = IFA->FindInfo(NewType);
146     Если (NewInfo)
148       Вызывает NewInfo->Instances.Append(OldInfo->Instances)
149       Вызывает NewInfo->ReallocateClusters(NewType)
151     Иначе
154       Объявляет — TUniqueObj<FFoliageInfo>& NewFoliageInfo = IFA->AddFoliageInfo(NewType, MoveTemp(OldInfo));
155       Вызывает NewFoliageInfo->ReallocateClusters(NewType)
```

<a id="sym-1036116"></a>

## FFoliageEditUtility::MoveActorFoliageInstancesToLevel

Source/Editor/FoliageEdit/Private/FoliageEditUtility.cpp, строка 162 · function

```
void FFoliageEditUtility::MoveActorFoliageInstancesToLevel(ULevel * InTargetLevel,AActor * InIFA)
```

AST · строки 162–249

```
165 Если (FLevelUtils::IsLevelLocked(InTargetLevel))
167   Объявляет — FNotificationInfo NotificatioInfo(NSLOCTEXT("UnrealEd", "CannotMoveFoliageIntoLockedLevel", "Cannot move the selected foliage into a locked level"));
168   Записывает в NotificatioInfo.bUseThrobber значение false
169   Вызывает FSlateNotificationManager::Get().AddNotification(NotificatioInfo)->SetCompletionState(SNotificationItem::CS_Fail)
170   Завершает вызов без значения
174 Объявляет — UWorld* World = InTargetLevel->OwningWorld;
175 Объявляет — bool PromptToMoveFoliageTypeToAsset = World->GetStreamingLevels().Num() > 0;
176 Объявляет — bool ShouldPopulateMeshList = false;
178 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MoveSelectedFoliageToSelectedLevel", "Move Selected Foliage to Level"), !GEditor->IsTransactionActive());
181 Объявляет — const int32 NumLevels = World->GetNumLevels();
182 Цикл — for (int32 LevelIdx = 0; LevelIdx < NumLevels; ++LevelIdx)
184   Объявляет — ULevel* Level = World->GetLevel(LevelIdx);
185   Если (Level != InTargetLevel)
187     Объявляет — AInstancedFoliageActor* IFA = AInstancedFoliageActor::GetInstancedFoliageActorForLevel(Level, /*bCreateIfNone*/ false);
189     Если (IFA == nullptr)
191       Переходит к следующей итерации — continue;
193     Если (InIFA && IFA != InIFA)
195       Переходит к следующей итерации — continue;
198     Объявляет — bool CanMoveInstanceType = true;
200     Объявляет — TMap<UFoliageType*, FFoliageInfo*> InstancesFoliageType = IFA->GetAllInstancesFoliageType();
202     Перебор — for (auto& MeshPair : InstancesFoliageType)
204       Если (MeshPair.Key != nullptr && MeshPair.Value != nullptr && !MeshPair.Key->IsAsset())
207         Объявляет — TSet<int32> PreviousSelectionSet = MeshPair.Value->SelectedIndices;
208         Объявляет — TArray<int32> PreviousSelectionArray;
209         Вызывает PreviousSelectionArray.Reserve(PreviousSelectionSet.Num())
211         Перебор — for (int32& Value : PreviousSelectionSet)
213           Вызывает PreviousSelectionArray.Add(Value)
216         Объявляет — UFoliageType* NewFoliageType = SaveFoliageTypeObject(MeshPair.Key);
218         Если (NewFoliageType != nullptr && NewFoliageType != MeshPair.Key)
220           Вызывает ReplaceFoliageTypeObject(World, MeshPair.Key, NewFoliageType)
223         Записывает в CanMoveInstanceType значение NewFoliageType != nullptr
225         Если (NewFoliageType != nullptr)
228           Объявляет — FFoliageInfo* MeshInfo = IFA->FindInfo(NewFoliageType);
229           Вызывает MeshInfo->SelectInstances(true, PreviousSelectionArray)
235     Если (CanMoveInstanceType)
237       Записывает в IFA значение AInstancedFoliageActor::GetInstancedFoliageActorForLevel(Level, /*bCreateIfNone*/ false)
238       Вызывает ensure(IFA != nullptr)
240       Вызывает IFA->MoveAllInstancesToLevel(InTargetLevel)
243     Если (InIFA)
245       Завершает вызов без значения
```

<a id="sym-1036117"></a>

## UFoliageEditorSubsystem::UFoliageEditorSubsystem

Source/Editor/FoliageEdit/Private/FoliageEditorSubsystem.cpp, строка 17 · function

```
UFoliageEditorSubsystem::UFoliageEditorSubsystem()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1036118"></a>

## UFoliageEditorSubsystem::Initialize

Source/Editor/FoliageEdit/Private/FoliageEditorSubsystem.cpp, строка 21 · function

```
void UFoliageEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 21–32

```
23 Вызывает Super::Initialize(Collection)
25 Вызывает GEngine->OnActorMoved().AddUObject(this, &UFoliageEditorSubsystem::OnActorMoved)
26 Вызывает GEngine->OnLevelActorDeleted().AddUObject(this, &UFoliageEditorSubsystem::OnActorDeleted)
27 Вызывает GEngine->OnLevelActorOuterChanged().AddUObject(this, &UFoliageEditorSubsystem::OnActorOuterChanged)
28 Вызывает FWorldDelegates::PostApplyLevelOffset.AddUObject(this, &UFoliageEditorSubsystem::OnPostApplyLevelOffset)
29 Вызывает FWorldDelegates::PostApplyLevelTransform.AddUObject(this, &UFoliageEditorSubsystem::OnPostApplyLevelTransform)
30 Вызывает FWorldDelegates::OnPostWorldInitialization.AddUObject(this, &UFoliageEditorSubsystem::OnPostWorldInitialization)
```

<a id="sym-1036119"></a>

## UFoliageEditorSubsystem::Deinitialize

Source/Editor/FoliageEdit/Private/FoliageEditorSubsystem.cpp, строка 34 · function

```
void UFoliageEditorSubsystem::Deinitialize()
```

AST · строки 34–45

```
36 Вызывает GEngine->OnActorMoved().RemoveAll(this)
37 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
38 Вызывает GEngine->OnLevelActorOuterChanged().RemoveAll(this)
40 Вызывает FWorldDelegates::PostApplyLevelOffset.RemoveAll(this)
41 Вызывает FWorldDelegates::PostApplyLevelTransform.RemoveAll(this)
42 Вызывает FWorldDelegates::OnPostWorldInitialization.RemoveAll(this)
44 Вызывает Super::Deinitialize()
```

<a id="sym-1036120"></a>

## UFoliageEditorSubsystem::OnPostApplyLevelOffset

Source/Editor/FoliageEdit/Private/FoliageEditorSubsystem.cpp, строка 47 · function

```
void UFoliageEditorSubsystem::OnPostApplyLevelOffset(ULevel * InLevel,UWorld * InWorld,const FVector & InOffset,bool bWorldShift)
```

AST · строки 47–60

```
49 Если (InWorld && !InWorld->IsGameWorld())
51   Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
53     Объявляет — AInstancedFoliageActor* IFA = *It;
54     Если (IFA->GetLevel() == InLevel)
56       Вызывает IFA->PostApplyLevelOffset(InOffset, bWorldShift)
```

<a id="sym-1036121"></a>

## UFoliageEditorSubsystem::OnPostApplyLevelTransform

Source/Editor/FoliageEdit/Private/FoliageEditorSubsystem.cpp, строка 62 · function

```
void UFoliageEditorSubsystem::OnPostApplyLevelTransform(ULevel * InLevel,const FTransform & InTransform)
```

AST · строки 62–75

```
64 Если (InLevel && InLevel->GetWorld() && !InLevel->GetWorld()->IsGameWorld())
66   Цикл — for (TActorIterator<AInstancedFoliageActor> It(InLevel->GetWorld()); It; ++It)
68     Объявляет — AInstancedFoliageActor* IFA = *It;
69     Если (IFA->GetLevel() == InLevel)
71       Вызывает IFA->PostApplyLevelTransform(InTransform)
```

<a id="sym-1036122"></a>

## UFoliageEditorSubsystem::OnPostWorldInitialization

Source/Editor/FoliageEdit/Private/FoliageEditorSubsystem.cpp, строка 77 · function

```
void UFoliageEditorSubsystem::OnPostWorldInitialization(UWorld * InWorld,const UWorld::InitializationValues IVS)
```

AST · строки 77–84

```
79 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
81   Объявляет — AInstancedFoliageActor* IFA = *It;
82   Вызывает IFA->DetectFoliageTypeChangeAndUpdate()
```

<a id="sym-1036123"></a>

## UFoliageEditorSubsystem::OnActorMoved

Source/Editor/FoliageEdit/Private/FoliageEditorSubsystem.cpp, строка 86 · function

```
void UFoliageEditorSubsystem::OnActorMoved(AActor * InActor)
```

AST · строки 86–129

```
88 Объявляет — UWorld* InWorld = InActor->GetWorld();
89 Если (!InWorld || InWorld->IsGameWorld())
91   Завершает вызов без значения
96 Если (FLevelUtils::IsApplyingLevelTransform())
98   Завершает вызов без значения
101 Объявляет — TMap<AInstancedFoliageActor*, TArray<UActorComponent*>> UpdatedIFAsPerComponent;
104 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
106   Объявляет — AInstancedFoliageActor* IFA = *It;
107   Перебор — for (UActorComponent* Component : InActor->GetComponents())
109     Если (IFA->MoveInstancesForMovedComponent(Component))
111       Вызывает UpdatedIFAsPerComponent.FindOrAdd(IFA).Add(Component)
115   Если (FFoliageHelper::IsOwnedByFoliage(InActor))
117     Вызывает IFA->MoveInstancesForMovedOwnedActors(InActor)
122 Перебор — for (const auto& [IFA, Components] : UpdatedIFAsPerComponent)
124   Перебор — for (UActorComponent* Component : Components)
126     Вызывает IFA->UpdateInstancePartitioningForMovedComponent(Component)
```

<a id="sym-1036124"></a>

## UFoliageEditorSubsystem::OnActorOuterChanged

Source/Editor/FoliageEdit/Private/FoliageEditorSubsystem.cpp, строка 131 · function

```
void UFoliageEditorSubsystem::OnActorOuterChanged(AActor * InActor,UObject * OldOuter)
```

AST · строки 131–161

```
133 Если (GIsTransacting)
135   Завершает вызов без значения
138 Объявляет — ULevel* OldLevel = Cast<ULevel>(OldOuter);
140 Если (InActor->GetLevel() == OldLevel)
142   Завершает вызов без значения
145 Если (!FFoliageHelper::IsOwnedByFoliage(InActor))
147   Завершает вызов без значения
150 Объявляет — UActorPartitionSubsystem* ActorPartitionSubsystem = OldLevel ? UWorld::GetSubsystem<UActorPartitionSubsystem>(OldLevel->GetWorld()) : nullptr;
151 Если (ActorPartitionSubsystem && ActorPartitionSubsystem->IsLevelPartition())
153   Объявляет — AInstancedFoliageActor* OldIFA = AInstancedFoliageActor::GetInstancedFoliageActorForLevel(OldLevel, false);
154   Вызывает check(OldIFA)
156   Если (OldIFA)
158     Вызывает OldIFA->UpdateFoliageActorInstance(InActor)
```

<a id="sym-1036125"></a>

## UFoliageEditorSubsystem::OnActorDeleted

Source/Editor/FoliageEdit/Private/FoliageEditorSubsystem.cpp, строка 163 · function

```
void UFoliageEditorSubsystem::OnActorDeleted(AActor * InActor)
```

AST · строки 163–190

```
165 Если (GIsReinstancing)
167   Завершает вызов без значения
170 Объявляет — UWorld* InWorld = InActor->GetWorld();
171 Если (!InWorld || InWorld->IsGameWorld())
173   Завершает вызов без значения
177 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
179   Объявляет — AInstancedFoliageActor* IFA = *It;
180   Перебор — for (UActorComponent* Component : InActor->GetComponents())
182     Вызывает IFA->DeleteInstancesForComponent(Component)
185   Если (FFoliageHelper::IsOwnedByFoliage(InActor))
187     Вызывает IFA->DeleteFoliageActorInstance(InActor)
```

<a id="sym-1036126"></a>

## FFoliagePaletteCommands::RegisterCommands

Source/Editor/FoliageEdit/Private/FoliagePaletteCommands.cpp, строка 11 · function

```
void FFoliagePaletteCommands::RegisterCommands()
```

AST · строки 11–20

```
13 Вызывает UI_COMMAND(ActivateFoliageType, "Activate", "Sets the selected foliage types in the palette as active (i.e. included in brush actions).", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(DeactivateFoliageType, "Deactivate", "Sets the selected foliage types in the palette as inactive (i.e. excluded in brush actions).", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(RemoveFoliageType, "Remove", "Remove this foliage type from the palette. Removes all associated instances as well.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
16 Вызывает UI_COMMAND(ShowFoliageTypeInCB, "Show in Content Browser", "Show asset in Content Browser.", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(SelectAllInstances, "Select All Instances", "Select all instances of this foliage type (must be in a selection mode).", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(DeselectAllInstances, "Deselect All Instances", "Deselect all instances of this foliage type (must be in a selection mode).", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(SelectInvalidInstances, "Select Invalid Instances", "Select all instances of this foliage type that are off ground (must be in a selection mode).", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1036127"></a>

## FFoliagePaletteCommands::FFoliagePaletteCommands

Source/Editor/FoliageEdit/Private/FoliagePaletteCommands.h, строка 20 · function

```
FFoliagePaletteCommands::FFoliagePaletteCommands()
```

AST · строки 20–28

```
20 Инициализирует — : TCommands<FFoliagePaletteCommands> ( "FoliagePalette", // Context name for fast lookup NSLOCTEXT("Contexts", "FoliagePalette", "Foliage Palette"), // Localized context name for displaying "FoliageEditMode", // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
27 Пустое тело функции.
```

<a id="sym-1036128"></a>

## FFoliagePaletteCommands::RegisterCommands

Source/Editor/FoliageEdit/Private/FoliagePaletteCommands.h, строка 31 · prototype

```
void FFoliagePaletteCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036126)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1036129"></a>

## FFoliagePaletteItemModel::FFoliagePaletteItemModel

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 62 · function

```
FFoliagePaletteItemModel::FFoliagePaletteItemModel(FFoliageMeshUIInfoPtr InTypeInfo,TSharedRef<SFoliagePalette> InFoliagePalette,TSharedPtr<FAssetThumbnailPool> InThumbnailPool,FEdModeFoliage * InFoliageEditMode)
```

AST · строки 62–106

```
63 Инициализирует — : TypeInfo(InTypeInfo) , FoliagePalette(InFoliagePalette) , FoliageEditMode(InFoliageEditMode)
68 Записывает в DisplayFName значение TypeInfo->Settings->GetDisplayFName()
70 Объявляет — FAssetData AssetData;
71 Если (!IsBlueprint())
73   Записывает в AssetData значение FAssetData(TypeInfo->Settings)
75 Иначе
77   Записывает в AssetData значение FAssetData(TypeInfo->Settings->GetClass()->GetDefaultObject<UFoliageType>()->GetSource())
81 Объявляет — int32 MaxThumbnailSize = FoliagePaletteConstants::ThumbnailSizeRange.Max;
82 Объявляет — TSharedPtr< FAssetThumbnail > Thumbnail = MakeShareable(new FAssetThumbnail(AssetData, MaxThumbnailSize, MaxThumbnailSize, InThumbnailPool));
84 Объявляет — FAssetThumbnailConfig ThumbnailConfig;
85 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
86 Если (TypeInfo->Settings->IsAsset())
89   Объявляет — auto FoliageTypeAssetActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(TypeInfo->Settings->GetClass());
90   Если (FoliageTypeAssetActions.IsValid())
92     Записывает в ThumbnailConfig.AssetTypeColorOverride значение FoliageTypeAssetActions.Pin()->GetTypeColor()
95 Иначе
95   Если (TypeInfo->Settings->GetClass()->ClassGeneratedBy)
98     Объявляет — auto BlueprintAssetActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(UBlueprint::StaticClass());
99     Если (BlueprintAssetActions.IsValid())
101       Записывает в ThumbnailConfig.AssetTypeColorOverride значение BlueprintAssetActions.Pin()->GetTypeColor()
105 Записывает в ThumbnailWidget значение Thumbnail->MakeThumbnailWidget(ThumbnailConfig)
```

<a id="sym-1036130"></a>

## FFoliagePaletteItemModel::GetFoliagePalette

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 108 · function

```
TSharedPtr<SFoliagePalette> FFoliagePaletteItemModel::GetFoliagePalette() const
```

Возвращает результат FoliagePalette.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает FoliagePalette.Pin()
```

<a id="sym-1036131"></a>

## FFoliagePaletteItemModel::GetTypeUIInfo

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 113 · function

```
FFoliageMeshUIInfoPtr FFoliagePaletteItemModel::GetTypeUIInfo() const
```

AST · строки 113–116

```
115 Возвращает TypeInfo
```

<a id="sym-1036132"></a>

## FFoliagePaletteItemModel::GetFoliageType

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 118 · function

```
UFoliageType * FFoliagePaletteItemModel::GetFoliageType() const
```

AST · строки 118–121

```
120 Возвращает TypeInfo->Settings
```

<a id="sym-1036133"></a>

## FFoliagePaletteItemModel::GetFoliageUISettings

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 123 · function

```
const FFoliageUISettings & FFoliagePaletteItemModel::GetFoliageUISettings() const
```

Границы Ctags · строки 123–126

```
125 Возвращает FoliageEditMode->UISettings
```

<a id="sym-1036134"></a>

## FFoliagePaletteItemModel::GetThumbnailWidget

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 128 · function

```
TSharedRef<SWidget> FFoliagePaletteItemModel::GetThumbnailWidget() const
```

Возвращает результат ThumbnailWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает ThumbnailWidget.ToSharedRef()
```

<a id="sym-1036135"></a>

## FFoliagePaletteItemModel::CreateTooltipWidget

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 133 · function

```
TSharedRef<SToolTip> FFoliagePaletteItemModel::CreateTooltipWidget() const
```

AST · строки 133–244

```
135 Возвращает SNew(SToolTip) .TextMargin(1.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ToolTipBorder")) .Visibility(this, &FFoliagePaletteItemModel::GetTooltipVisibility) [ SNew(SBorder) .Padding(3.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.NonContentBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(FMargin(6.f)) .HAlign(HAlign_Left) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(STextBlock) .Text(FText::FromName(DisplayFName)) .Font(FAppStyle::GetFontStyle("ContentBrowser.TileViewTooltip.NameFont")) .HighlightText(this, &FFoliagePaletteItemModel::GetPaletteSearchText) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 3.f, 0.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 3.f, 0.f)) [ SNew(SBorder) .Padding(6.f) .HAlign(HAlign_Center) .Visibility(this, &FFoliagePaletteItemModel::GetTooltipThumbnailVisibility) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(SBox) .HeightOverride(64.f) .WidthOverride(64.f) [ GetThumbnailWidget() ] ] ] + SHorizontalBox::Slot() [ SNew(SBorder) .Padding(6.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 1) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("SourceAssetTypeHeading", "Source Asset Type: ")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &FFoliagePaletteItemModel::GetSourceAssetTypeText) ] ] + SVerticalBox::Slot() .Padding(0, 1) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("InstanceCountHeading", "Instance Count: ")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &FFoliagePaletteItemModel::GetInstanceCountText, false) ] ] ] ] ] ] ]
```

<a id="sym-1036136"></a>

## FFoliagePaletteItemModel::CreateActivationCheckBox

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 246 · function

```
TSharedRef<SCheckBox> FFoliagePaletteItemModel::CreateActivationCheckBox(TAttribute<bool> IsItemWidgetSelected,TAttribute<EVisibility> InVisibility)
```

AST · строки 246–255

```
248 Возвращает SNew(SCheckBox) .Padding(0.f) .OnCheckStateChanged(this, &FFoliagePaletteItemModel::HandleCheckStateChanged, IsItemWidgetSelected) .Visibility(InVisibility) .IsChecked(this, &FFoliagePaletteItemModel::GetCheckBoxState) .ToolTipText(LOCTEXT("TileCheckboxTooltip", "Check to activate the currently selected types in the palette"))
```

<a id="sym-1036137"></a>

## FFoliagePaletteItemModel::CreateSaveAssetButton

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 257 · function

```
TSharedRef<SButton> FFoliagePaletteItemModel::CreateSaveAssetButton(TAttribute<EVisibility> InVisibility)
```

AST · строки 257–275

```
259 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FoliageEditMode.FloatingButton") .Visibility(InVisibility) .IsEnabled(this, &FFoliagePaletteItemModel::IsSaveEnabled) .OnClicked(this, &FFoliagePaletteItemModel::HandleSaveAsset) .ToolTipText(LOCTEXT("SaveButtonToolTip", "Save foliage asset")) .HAlign(HAlign_Right) .VAlign(VAlign_Top) .ContentPadding(0.f) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Save")) ]
```

<a id="sym-1036138"></a>

## FFoliagePaletteItemModel::GetDisplayFName

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 277 · function

```
FName FFoliagePaletteItemModel::GetDisplayFName() const
```

AST · строки 277–280

```
279 Возвращает DisplayFName
```

<a id="sym-1036139"></a>

## FFoliagePaletteItemModel::GetPaletteSearchText

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 282 · function

```
FText FFoliagePaletteItemModel::GetPaletteSearchText() const
```

AST · строки 282–292

```
284 Если (FoliagePalette.IsValid())
286   Возвращает FoliagePalette.Pin()->GetSearchText()
288 Иначе
290   Возвращает FText()
```

<a id="sym-1036140"></a>

## FFoliagePaletteItemModel::GetInstanceCountText

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 294 · function

```
FText FFoliagePaletteItemModel::GetInstanceCountText(bool bRounded) const
```

AST · строки 294–330

```
296 Объявляет — const int32 InstanceCountTotal = TypeInfo->InstanceCountTotal;
297 Объявляет — const int32 InstanceCountCurrentLevel = TypeInfo->InstanceCountCurrentLevel;
299 Если (!bRounded && InstanceCountCurrentLevel != InstanceCountTotal)
301   Возвращает FText::Format(LOCTEXT("InstanceCount_Total", "{0} ({1})"), FText::AsNumber(InstanceCountCurrentLevel), FText::AsNumber(InstanceCountTotal))
303 Иначе
303   Если (InstanceCountCurrentLevel >= 1000.f)
306     Объявляет — static const FText Suffixes[EInstanceCountMagnitude::Max] = { LOCTEXT("Suffix_Thousand", "K"), LOCTEXT("Suffix_Million", "M"), LOCTEXT("Suffix_Billion", "B") };
313     Объявляет — int32 NumThousands = 0;
314     Объявляет — double DisplayValue = InstanceCountCurrentLevel;
315     Цикл с условием — while (DisplayValue >= 1000.f && NumThousands < EInstanceCountMagnitude::Max)
317       Обновляет DisplayValue операцией /= с 1000.f
318       Операция — NumThousands++
322     Объявляет — FNumberFormattingOptions Options;
323     Объявляет — const int32 NumFractionalDigits = DisplayValue >= 100.f ? 0 : DisplayValue >= 10.f ? 1 : 2;
324     Вызывает Options.SetMaximumFractionalDigits(NumFractionalDigits)
326     Возвращает FText::Format(LOCTEXT("InstanceCount_CurrentLevel", "{0}{1}"), FText::AsNumber(DisplayValue, &Options), Suffixes[NumThousands - 1])
329 Возвращает FText::AsNumber(InstanceCountCurrentLevel)
```

<a id="sym-1036141"></a>

## FFoliagePaletteItemModel::SetTypeActiveInPalette

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 332 · function

```
void FFoliagePaletteItemModel::SetTypeActiveInPalette(bool bSetActiveInPalette)
```

AST · строки 332–346

```
334 Объявляет — UFoliageType* FoliageType = GetFoliageType();
335 Если (FoliageType->IsSelected != bSetActiveInPalette)
337   Вызывает FoliageType->Modify(false)
338   Записывает в FoliageType->IsSelected значение bSetActiveInPalette
340   Если (IsBlueprint())
342     Вызывает FoliageType->GetClass()->ClassGeneratedBy->Modify(false)
343     Записывает в FoliageType->GetClass()->GetDefaultObject<UFoliageType>()->IsSelected значение bSetActiveInPalette
```

<a id="sym-1036142"></a>

## FFoliagePaletteItemModel::IsActive

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 348 · function

```
bool FFoliagePaletteItemModel::IsActive() const
```

AST · строки 348–351

```
350 Возвращает TypeInfo->Settings->IsSelected
```

<a id="sym-1036143"></a>

## FFoliagePaletteItemModel::IsBlueprint

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 353 · function

```
bool FFoliagePaletteItemModel::IsBlueprint() const
```

AST · строки 353–356

```
355 Возвращает !TypeInfo->Settings->IsValidLowLevel() || TypeInfo->Settings->GetClass()->ClassGeneratedBy != nullptr
```

<a id="sym-1036144"></a>

## FFoliagePaletteItemModel::IsAsset

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 358 · function

```
bool FFoliagePaletteItemModel::IsAsset() const
```

Возвращает результат TypeInfo->Settings->IsAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает TypeInfo->Settings->IsAsset()
```

<a id="sym-1036145"></a>

## FFoliagePaletteItemModel::HandleCheckStateChanged

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 363 · function

```
void FFoliagePaletteItemModel::HandleCheckStateChanged(const ECheckBoxState NewCheckedState,TAttribute<bool> IsItemWidgetSelected)
```

AST · строки 363–376

```
365 Если (!IsItemWidgetSelected.IsSet())
365   Завершает вызов без значения
367 Объявляет — const bool bShouldActivate = NewCheckedState == ECheckBoxState::Checked;
368 Если (!IsItemWidgetSelected.Get())
370   Вызывает SetTypeActiveInPalette(bShouldActivate)
372 Иначе
372   Если (FoliagePalette.IsValid())
374     Вызывает FoliagePalette.Pin()->ActivateAllSelectedTypes(bShouldActivate)
```

<a id="sym-1036146"></a>

## FFoliagePaletteItemModel::GetCheckBoxState

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 378 · function

```
ECheckBoxState FFoliagePaletteItemModel::GetCheckBoxState() const
```

Выбирает возвращаемое выражение по условию TypeInfo->Settings->IsSelected. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 378–381

```
380 Возвращает TypeInfo->Settings->IsSelected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036147"></a>

## FFoliagePaletteItemModel::IsSaveEnabled

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 383 · function

```
bool FFoliagePaletteItemModel::IsSaveEnabled() const
```

AST · строки 383–389

```
385 Объявляет — UFoliageType* FoliageType = GetFoliageType();
388 Возвращает (!FoliageType->IsAsset() || FoliageType->GetOutermost()->IsDirty())
```

<a id="sym-1036148"></a>

## FFoliagePaletteItemModel::HandleSaveAsset

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 391 · function

```
FReply FFoliagePaletteItemModel::HandleSaveAsset()
```

AST · строки 391–400

```
393 Объявляет — UFoliageType* SavedSettings = FoliageEditMode->SaveFoliageTypeObject(TypeInfo->Settings);
394 Если (SavedSettings)
396   Записывает в TypeInfo->Settings значение SavedSettings
399 Возвращает FReply::Handled()
```

<a id="sym-1036149"></a>

## FFoliagePaletteItemModel::GetTooltipVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 402 · function

```
EVisibility FFoliagePaletteItemModel::GetTooltipVisibility() const
```

AST · строки 402–405

```
404 Возвращает (FoliagePalette.IsValid() && FoliagePalette.Pin()->ShouldShowTooltips()) ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1036150"></a>

## FFoliagePaletteItemModel::GetTooltipThumbnailVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 407 · function

```
EVisibility FFoliagePaletteItemModel::GetTooltipThumbnailVisibility() const
```

AST · строки 407–410

```
409 Возвращает (FoliagePalette.IsValid() && FoliagePalette.Pin()->IsActiveViewMode(EFoliagePaletteViewMode::Tree)) ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1036151"></a>

## FFoliagePaletteItemModel::GetSourceAssetTypeText

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 412 · function

```
FText FFoliagePaletteItemModel::GetSourceAssetTypeText() const
```

AST · строки 412–426

```
414 Если (TypeInfo->Settings->IsAsset())
416   Возвращает LOCTEXT("FoliageTypeAsset", "Foliage Type")
418 Иначе
418   Если (UBlueprint* FoliageTypeBP = Cast<UBlueprint>(TypeInfo->Settings->GetClass()->ClassGeneratedBy))
420     Возвращает LOCTEXT("BlueprintClassAsset", "Blueprint Class")
422   Иначе
424     Возвращает LOCTEXT("StaticMeshAsset", "Static Mesh")
```

<a id="sym-1036152"></a>

## SFoliagePaletteItemTile::Construct

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 434 · function

```
void SFoliagePaletteItemTile::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> InOwnerTableView,TSharedPtr<FFoliagePaletteItemModel> & InModel)
```

AST · строки 434–500

```
436 Записывает в Model значение InModel
438 Объявляет — auto IsSelectedGetter = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SFoliagePaletteItemTile::IsSelected));
439 Объявляет — auto CheckBoxVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SFoliagePaletteItemTile::GetCheckBoxVisibility));
440 Объявляет — auto SaveButtonVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SFoliagePaletteItemTile::GetSaveButtonVisibility));
442 Вызывает STableRow<FFoliageMeshUIInfoPtr>::Construct( STableRow<FFoliageMeshUIInfoPtr>::FArguments() .Style(FAppStyle::Get(), "ContentBrowser.AssetListView.ColumnListTableRow") .Padding(1.f) .Content() [ SNew(SOverlay) .ToolTip(Model->CreateTooltipWidget()) // Thumbnail + SOverlay::Slot() [ SNew(SBorder) .Padding(2.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.ThumbnailShadow")) .ForegroundColor(FLinearColor::White) .ColorAndOpacity(this, &SFoliagePaletteItemTile::GetTileColorAndOpacity) [ Model->GetThumbnailWidget() ] ] // Checkbox + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(FMargin(3.f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ContentBrowser.ThumbnailShadow")) .Padding(3.f) [ Model->CreateActivationCheckBox(IsSelectedGetter, CheckBoxVisibility) ] ] // Save Button + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(FMargin(2.f)) [ Model->CreateSaveAssetButton(SaveButtonVisibility) ] // Instance Count + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(FMargin(6.f, 8.f)) [ SNew(STextBlock) .Visibility(this, &SFoliagePaletteItemTile::GetInstanceCountVisibility) .Text(Model.ToSharedRef(), &FFoliagePaletteItemModel::GetInstanceCountText, true) .ShadowOffset(FVector2D(1.f, 1.f)) .ColorAndOpacity(FLinearColor(.85f, .85f, .85f, 1.f)) ] ], InOwnerTableView)
```

<a id="sym-1036153"></a>

## SFoliagePaletteItemTile::GetTileColorAndOpacity

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 502 · function

```
FLinearColor SFoliagePaletteItemTile::GetTileColorAndOpacity() const
```

AST · строки 502–505

```
504 Возвращает Model->IsActive() ? FLinearColor::White : FLinearColor(0.5f, 0.5f, 0.5f, 1.f)
```

<a id="sym-1036154"></a>

## SFoliagePaletteItemTile::GetCheckBoxVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 507 · function

```
EVisibility SFoliagePaletteItemTile::GetCheckBoxVisibility() const
```

AST · строки 507–510

```
509 Возвращает CanShowOverlayItems() && (IsHovered() || (IsSelected() && Model->GetFoliagePalette()->AnySelectedTileHovered())) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036155"></a>

## SFoliagePaletteItemTile::GetSaveButtonVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 512 · function

```
EVisibility SFoliagePaletteItemTile::GetSaveButtonVisibility() const
```

AST · строки 512–515

```
514 Возвращает IsHovered() && CanShowOverlayItems() && !Model->IsBlueprint() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036156"></a>

## SFoliagePaletteItemTile::GetInstanceCountVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 517 · function

```
EVisibility SFoliagePaletteItemTile::GetInstanceCountVisibility() const
```

AST · строки 517–520

```
519 Возвращает CanShowOverlayItems() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036157"></a>

## SFoliagePaletteItemTile::CanShowOverlayItems

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 522 · function

```
bool SFoliagePaletteItemTile::CanShowOverlayItems() const
```

AST · строки 522–525

```
524 Возвращает Model->GetFoliageUISettings().GetPaletteThumbnailScale() >= MinScaleForOverlayItems
```

<a id="sym-1036158"></a>

## SFoliagePaletteItemRow::Construct

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 531 · function

```
void SFoliagePaletteItemRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> InOwnerTableView,TSharedPtr<FFoliagePaletteItemModel> & InModel)
```

AST · строки 531–537

```
533 Записывает в Model значение InModel
534 Вызывает SMultiColumnTableRow<FFoliageMeshUIInfoPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
536 Вызывает SetToolTip(Model->CreateTooltipWidget())
```

<a id="sym-1036159"></a>

## SFoliagePaletteItemRow::GenerateWidgetForColumn

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 539 · function

```
TSharedRef<SWidget> SFoliagePaletteItemRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 539–590

```
541 Объявляет — TSharedPtr<SWidget> TableRowContent = SNullWidget::NullWidget;
543 Если (ColumnName == FoliagePaletteTreeColumns::ColumnID_ToggleActive)
545   Объявляет — auto IsSelectedGetter = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SFoliagePaletteItemTile::IsSelected));
546   Записывает в TableRowContent значение Model->CreateActivationCheckBox(IsSelectedGetter)
548 Иначе
548   Если (ColumnName == FoliagePaletteTreeColumns::ColumnID_Type)
550     Записывает в TableRowContent значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(Model->GetDisplayFName())) .HighlightText(Model.ToSharedRef(), &FFoliagePaletteItemModel::GetPaletteSearchText) ]
568   Иначе
568     Если (ColumnName == FoliagePaletteTreeColumns::ColumnID_InstanceCount)
570       Записывает в TableRowContent значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(10,1,0,1)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Model.ToSharedRef(), &FFoliagePaletteItemModel::GetInstanceCountText, true) ]
582     Иначе
582       Если (ColumnName == FoliagePaletteTreeColumns::ColumnID_Save)
584         Объявляет — auto SaveButtonVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SFoliagePaletteItemRow::GetSaveButtonVisibility));
586         Записывает в TableRowContent значение Model->CreateSaveAssetButton(SaveButtonVisibility)
589 Возвращает TableRowContent.ToSharedRef()
```

<a id="sym-1036160"></a>

## SFoliagePaletteItemRow::GetSaveButtonVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.cpp, строка 592 · function

```
EVisibility SFoliagePaletteItemRow::GetSaveButtonVisibility() const
```

AST · строки 592–595

```
594 Возвращает !Model->IsBlueprint() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1036161"></a>

## FFoliagePaletteItemModel::FFoliagePaletteItemModel

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 41 · prototype

```
FFoliagePaletteItemModel::FFoliagePaletteItemModel(FFoliageMeshUIInfoPtr InTypeInfo,TSharedRef<SFoliagePalette> InFoliagePalette,TSharedPtr<class FAssetThumbnailPool> InThumbnailPool,FEdModeFoliage * InFoliageEditMode)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036129)

<a id="sym-1036162"></a>

## FFoliagePaletteItemModel::GetFoliagePalette

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 44 · prototype

```
TSharedPtr<SFoliagePalette> FFoliagePaletteItemModel::GetFoliagePalette() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036130)

Комментарий исходника

```
@return The foliage palette that contains the item
```

<a id="sym-1036163"></a>

## FFoliagePaletteItemModel::GetTypeUIInfo

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 46 · prototype

```
FFoliageMeshUIInfoPtr FFoliagePaletteItemModel::GetTypeUIInfo() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036131)

<a id="sym-1036164"></a>

## FFoliagePaletteItemModel::GetFoliageType

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 47 · prototype

```
UFoliageType * FFoliagePaletteItemModel::GetFoliageType() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036132)

<a id="sym-1036165"></a>

## FFoliagePaletteItemModel::GetFoliageUISettings

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 48 · prototype

```
const struct FFoliageUISettings & FFoliagePaletteItemModel::GetFoliageUISettings() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036133)

<a id="sym-1036166"></a>

## FFoliagePaletteItemModel::GetThumbnailWidget

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 51 · prototype

```
TSharedRef<SWidget> FFoliagePaletteItemModel::GetThumbnailWidget() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036134)

Комментарий исходника

```
@return The thumbnail widget for this item
```

<a id="sym-1036167"></a>

## FFoliagePaletteItemModel::CreateTooltipWidget

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 54 · prototype

```
TSharedRef<class SToolTip> FFoliagePaletteItemModel::CreateTooltipWidget() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036135)

Комментарий исходника

```
@return The tooltip widget for this item
```

<a id="sym-1036168"></a>

## FFoliagePaletteItemModel::CreateActivationCheckBox

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 57 · prototype

```
TSharedRef<class SCheckBox> FFoliagePaletteItemModel::CreateActivationCheckBox(TAttribute<bool> IsItemWidgetSelected,TAttribute<EVisibility> InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1037.md#sym-1036136)

Комментарий исходника

```
@return The checkbox widget for activating/deactivating this type in the palette
```

<a id="sym-1036169"></a>

## FFoliagePaletteItemModel::CreateSaveAssetButton

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 60 · prototype

```
TSharedRef<class SButton> FFoliagePaletteItemModel::CreateSaveAssetButton(TAttribute<EVisibility> InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1037.md#sym-1036137)

Комментарий исходника

```
@return The save asset button
```

<a id="sym-1036170"></a>

## FFoliagePaletteItemModel::GetDisplayFName

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 63 · prototype

```
FName FFoliagePaletteItemModel::GetDisplayFName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036138)

Комментарий исходника

```
Gets the FName version of the displayed name of this item
```

<a id="sym-1036171"></a>

## FFoliagePaletteItemModel::GetPaletteSearchText

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 66 · prototype

```
FText FFoliagePaletteItemModel::GetPaletteSearchText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036139)

Комментарий исходника

```
Gets the current search filter text
```

<a id="sym-1036172"></a>

## FFoliagePaletteItemModel::GetInstanceCountText

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 69 · prototype

```
FText FFoliagePaletteItemModel::GetInstanceCountText(bool bLevelOnly=true) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036140)

Комментарий исходника

```
Gets the number of instances of this foliage type
```

<a id="sym-1036173"></a>

## FFoliagePaletteItemModel::SetTypeActiveInPalette

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 72 · prototype

```
void FFoliagePaletteItemModel::SetTypeActiveInPalette(bool bSetActiveInPalette)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036141)

Комментарий исходника

```
Sets whether this foliage type is active in the palette
```

<a id="sym-1036174"></a>

## FFoliagePaletteItemModel::IsActive

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 75 · prototype

```
bool FFoliagePaletteItemModel::IsActive() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036142)

Комментарий исходника

```
Gets whether this foliage type is active in the palette
```

<a id="sym-1036175"></a>

## FFoliagePaletteItemModel::IsBlueprint

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 78 · prototype

```
bool FFoliagePaletteItemModel::IsBlueprint() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036143)

Комментарий исходника

```
@return Whether this palette item represents an instance of a foliage type blueprint class
```

<a id="sym-1036176"></a>

## FFoliagePaletteItemModel::IsAsset

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 81 · prototype

```
bool FFoliagePaletteItemModel::IsAsset() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036144)

Комментарий исходника

```
@return Whether this palette item represents a foliage type asset
```

<a id="sym-1036177"></a>

## FFoliagePaletteItemModel::HandleCheckStateChanged

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 85 · prototype

```
void FFoliagePaletteItemModel::HandleCheckStateChanged(const ECheckBoxState NewCheckedState,TAttribute<bool> IsItemWidgetSelected)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036145)

Комментарий исходника

```
Handles the change in activation of the item in the palette
```

<a id="sym-1036178"></a>

## FFoliagePaletteItemModel::GetCheckBoxState

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 88 · prototype

```
ECheckBoxState FFoliagePaletteItemModel::GetCheckBoxState() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036146)

Комментарий исходника

```
Gets whether the foliage type is active in the palette
```

<a id="sym-1036179"></a>

## FFoliagePaletteItemModel::IsSaveEnabled

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 91 · prototype

```
bool FFoliagePaletteItemModel::IsSaveEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036147)

Комментарий исходника

```
Whether the save asset button is enabled
```

<a id="sym-1036180"></a>

## FFoliagePaletteItemModel::HandleSaveAsset

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 94 · prototype

```
FReply FFoliagePaletteItemModel::HandleSaveAsset()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036148)

Комментарий исходника

```
Saves the foliage type
```

<a id="sym-1036181"></a>

## FFoliagePaletteItemModel::GetTooltipVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 97 · prototype

```
EVisibility FFoliagePaletteItemModel::GetTooltipVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036149)

Комментарий исходника

```
Gets the visibility of the entire tooltip
```

<a id="sym-1036182"></a>

## FFoliagePaletteItemModel::GetTooltipThumbnailVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 100 · prototype

```
EVisibility FFoliagePaletteItemModel::GetTooltipThumbnailVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036150)

Комментарий исходника

```
Gets the visibility of the thumbnail in the tooltip
```

<a id="sym-1036183"></a>

## FFoliagePaletteItemModel::GetSourceAssetTypeText

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 103 · prototype

```
FText FFoliagePaletteItemModel::GetSourceAssetTypeText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036151)

Комментарий исходника

```
Gets the source asset type text
```

<a id="sym-1036184"></a>

## SFoliagePaletteItemTile::SLATE_BEGIN_ARGS

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 116 · function

```
SFoliagePaletteItemTile::SLATE_BEGIN_ARGS(SFoliagePaletteItemTile)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1036185"></a>

## SFoliagePaletteItemTile::SLATE_END_ARGS

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 117 · prototype

```
SFoliagePaletteItemTile::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1036186"></a>

## SFoliagePaletteItemTile::GetTileColorAndOpacity

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 122 · prototype

```
FLinearColor SFoliagePaletteItemTile::GetTileColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036153)

<a id="sym-1036187"></a>

## SFoliagePaletteItemTile::GetCheckBoxVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 123 · prototype

```
EVisibility SFoliagePaletteItemTile::GetCheckBoxVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036154)

<a id="sym-1036188"></a>

## SFoliagePaletteItemTile::GetSaveButtonVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 124 · prototype

```
EVisibility SFoliagePaletteItemTile::GetSaveButtonVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036155)

<a id="sym-1036189"></a>

## SFoliagePaletteItemTile::GetInstanceCountVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 125 · prototype

```
EVisibility SFoliagePaletteItemTile::GetInstanceCountVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036156)

<a id="sym-1036190"></a>

## SFoliagePaletteItemTile::CanShowOverlayItems

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 126 · prototype

```
bool SFoliagePaletteItemTile::CanShowOverlayItems() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036157)

<a id="sym-1036191"></a>

## SFoliagePaletteItemRow::SLATE_BEGIN_ARGS

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 137 · function

```
SFoliagePaletteItemRow::SLATE_BEGIN_ARGS(SFoliagePaletteItemRow)
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1036192"></a>

## SFoliagePaletteItemRow::SLATE_END_ARGS

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 138 · prototype

```
SFoliagePaletteItemRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1036193"></a>

## SFoliagePaletteItemRow::GenerateWidgetForColumn

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 141 · prototype

```
TSharedRef<SWidget> SFoliagePaletteItemRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036159)

<a id="sym-1036194"></a>

## SFoliagePaletteItemRow::GetSaveButtonVisibility

Source/Editor/FoliageEdit/Private/FoliagePaletteItem.h, строка 144 · prototype

```
EVisibility SFoliagePaletteItemRow::GetSaveButtonVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036160)

<a id="sym-1036195"></a>

## FFoliageTypeCustomizationHelpers::ModifyFoliagePropertyRow

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.cpp, строка 20 · function

```
void FFoliageTypeCustomizationHelpers::ModifyFoliagePropertyRow(IDetailPropertyRow * PropertyRow,const TAttribute<EVisibility> & InVisibility,const TAttribute<bool> & InEnabled)
```

AST · строки 20–33

```
22 Если (PropertyRow)
24   Если (InVisibility.IsSet())
26     Вызывает PropertyRow->Visibility(InVisibility)
28   Если (InEnabled.IsSet())
30     Вызывает PropertyRow->IsEnabled(InEnabled)
```

<a id="sym-1036196"></a>

## FFoliageTypeCustomizationHelpers::AddBodyInstanceProperties

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.cpp, строка 35 · function

```
void FFoliageTypeCustomizationHelpers::AddBodyInstanceProperties(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 35–44

```
37 Объявляет — static const FName PhysicsName("Physics");
38 Объявляет — IDetailCategoryBuilder& PhysicsCategory = LayoutBuilder.EditCategory(PhysicsName);
40 Объявляет — TSharedRef<IPropertyHandle> BodyInstanceHandle = LayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, BodyInstance));
42 Вызывает PhysicsCategory.AddProperty(BodyInstanceHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, WalkableSlopeOverride)))
43 Вызывает PhysicsCategory.AddProperty(BodyInstanceHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, PhysMaterialOverride)))
```

<a id="sym-1036197"></a>

## FFoliageTypeCustomizationHelpers::HideFoliageCategory

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.cpp, строка 46 · function

```
void FFoliageTypeCustomizationHelpers::HideFoliageCategory(IDetailLayoutBuilder & DetailLayoutBuilder,FName CategoryName)
```

AST · строки 46–55

```
48 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
49 Вызывает DetailLayoutBuilder.EditCategory(CategoryName).GetDefaultProperties(CategoryProperties, true, true)
51 Перебор — for (auto& PropertyHandle : CategoryProperties)
53   Вызывает DetailLayoutBuilder.HideProperty(PropertyHandle)
```

<a id="sym-1036198"></a>

## FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.cpp, строка 57 · function

```
void FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter(const TSharedPtr<IPropertyHandle> & PropertyHandle,TAttribute<EVisibility>::FGetter & OutVisibilityGetter)
```

AST · строки 57–96

```
62 Если (PropertyHandle->GetProperty()->IsA<FBoolProperty>())
65   Вызывает OutVisibilityGetter.BindLambda([=] { bool bState = 0; auto Result = PropertyHandle->GetValue(bState); return bState && Result == FPropertyAccess::Success ? EVisibility::Visible : EVisibility::Collapsed; })
72 Иначе
72   Если (PropertyHandle->GetProperty()->IsA<FByteProperty>() || PropertyHandle->GetProperty()->IsA<FEnumProperty>())
75     Вызывает OutVisibilityGetter.BindLambda([=] { uint8 Value = 0; auto Result = PropertyHandle->GetValue(Value); return Value != 0 && Result == FPropertyAccess::Success ? EVisibility::Visible : EVisibility::Collapsed; })
82   Иначе
84     Объявляет — auto ArrayPropHandle = PropertyHandle->AsArray();
85     Если (ArrayPropHandle.IsValid())
88       Вызывает OutVisibilityGetter.BindLambda([=] { uint32 NumElements = 0; ArrayPropHandle->GetNumElements(NumElements); return NumElements > 0 ? EVisibility::Visible : EVisibility::Collapsed; })
```

<a id="sym-1036199"></a>

## FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter::__anonf5361ac70102

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.cpp, строка 66 · function

```
FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter::__anonf5361ac70102
```

Лямбда AST · строки 66–70

```
65 Захват лямбды — [=]
67 Объявляет — bool bState = 0;
68 Объявляет — auto Result = PropertyHandle->GetValue(bState);
69 Возвращает bState && Result == FPropertyAccess::Success ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036200"></a>

## FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter::__anonf5361ac70202

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.cpp, строка 76 · function

```
FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter::__anonf5361ac70202
```

Лямбда AST · строки 76–80

```
75 Захват лямбды — [=]
77 Объявляет — uint8 Value = 0;
78 Объявляет — auto Result = PropertyHandle->GetValue(Value);
79 Возвращает Value != 0 && Result == FPropertyAccess::Success ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036201"></a>

## FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter::__anonf5361ac70302

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.cpp, строка 89 · function

```
FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter::__anonf5361ac70302
```

Лямбда AST · строки 89–93

```
88 Захват лямбды — [=]
90 Объявляет — uint32 NumElements = 0;
91 Вызывает ArrayPropHandle->GetNumElements(NumElements)
92 Возвращает NumElements > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036202"></a>

## FFoliageTypeCustomizationHelpers::GetScaleAxisVisibility

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.cpp, строка 98 · function

```
EVisibility FFoliageTypeCustomizationHelpers::GetScaleAxisVisibility(EAxis::Type Axis,const TSharedPtr<IPropertyHandle> ScalingPropertyHandle)
```

AST · строки 98–118

```
100 Если (ScalingPropertyHandle.IsValid())
102   Объявляет — uint8 ScalingValue;
103   Если (ScalingPropertyHandle->GetValue(ScalingValue) == FPropertyAccess::Success)
105     Выбор ветви — switch (Axis)
107       Ветка EAxis::X
108         Возвращает EVisibility::Visible
110       Ветка EAxis::Y
111       Ветка EAxis::Z
112         Возвращает (ScalingValue == (uint8)EFoliageScaling::Uniform) ? EVisibility::Collapsed : EVisibility::Visible
117 Возвращает EVisibility::Visible
```

<a id="sym-1036203"></a>

## FFoliageTypeCustomizationHelpers::ModifyFoliagePropertyRow

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.h, строка 20 · prototype

```
void FFoliageTypeCustomizationHelpers::ModifyFoliagePropertyRow(IDetailPropertyRow * PropertyRow,const TAttribute<EVisibility> & InVisibility,const TAttribute<bool> & InEnabled)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036195)

Комментарий исходника

```
Modifies the visibility and enabled attributes of an existing property row
```

<a id="sym-1036204"></a>

## FFoliageTypeCustomizationHelpers::AddBodyInstanceProperties

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.h, строка 22 · prototype

```
void FFoliageTypeCustomizationHelpers::AddBodyInstanceProperties(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036196)

<a id="sym-1036205"></a>

## FFoliageTypeCustomizationHelpers::HideFoliageCategory

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.h, строка 25 · prototype

```
void FFoliageTypeCustomizationHelpers::HideFoliageCategory(IDetailLayoutBuilder & DetailLayoutBuilder,FName CategoryName)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036197)

Комментарий исходника

```
Hides all properties in the given category
```

<a id="sym-1036206"></a>

## FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.h, строка 28 · prototype

```
void FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter(const TSharedPtr<IPropertyHandle> & PropertyHandle,TAttribute<EVisibility>::FGetter & OutVisibilityGetter)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036198)

Комментарий исходника

```
Binds the appropriate visibility getter for the hidden property
```

<a id="sym-1036207"></a>

## FFoliageTypeCustomizationHelpers::GetScaleAxisVisibility

Source/Editor/FoliageEdit/Private/FoliageTypeCustomizationHelpers.h, строка 30 · prototype

```
EVisibility FFoliageTypeCustomizationHelpers::GetScaleAxisVisibility(EAxis::Type Axis,const TSharedPtr<IPropertyHandle> ScalingPropertyHandle)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036202)

<a id="sym-1036208"></a>

## FFoliageTypeDetails::MakeInstance

Source/Editor/FoliageEdit/Private/FoliageTypeDetails.cpp, строка 23 · function

```
TSharedRef<IDetailCustomization> FFoliageTypeDetails::MakeInstance()
```

AST · строки 23–26

```
25 Возвращает MakeShareable(new FFoliageTypeDetails())
```

<a id="sym-1036209"></a>

## CustomizePropertyRowVisibility

Source/Editor/FoliageEdit/Private/FoliageTypeDetails.cpp, строка 28 · function

```
void CustomizePropertyRowVisibility(IDetailLayoutBuilder & LayoutBuilder,const TSharedRef<IPropertyHandle> & PropertyHandle,IDetailPropertyRow & PropertyRow)
```

AST · строки 28–46

```
31 Объявляет — static const FName HideBehindName("HideBehind");
32 Если (FProperty* Property = PropertyHandle->GetProperty())
34   Если (Property->HasMetaData(HideBehindName))
36     Объявляет — TSharedPtr<IPropertyHandle> HiddenBehindPropertyHandle = LayoutBuilder.GetProperty(*Property->GetMetaData(HideBehindName));
37     Если (HiddenBehindPropertyHandle.IsValid() && HiddenBehindPropertyHandle->IsValidHandle())
39       Объявляет — TAttribute<EVisibility>::FGetter VisibilityGetter;
40       Вызывает FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter(HiddenBehindPropertyHandle, VisibilityGetter)
42       Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::Create(VisibilityGetter))
```

<a id="sym-1036210"></a>

## AddSubcategoryProperties

Source/Editor/FoliageEdit/Private/FoliageTypeDetails.cpp, строка 48 · function

```
void AddSubcategoryProperties(IDetailLayoutBuilder & LayoutBuilder,const FName CategoryName)
```

AST · строки 48–89

```
50 Объявляет — IDetailCategoryBuilder& CategoryBuilder = LayoutBuilder.EditCategory(CategoryName);
52 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
53 Вызывает CategoryBuilder.GetDefaultProperties(CategoryProperties, true, true)
56 Объявляет — static const FName SubcategoryName("Subcategory");
57 Объявляет — TMap<FString, TArray<TSharedRef<IPropertyHandle>> > SubcategoryPropertiesMap;
58 Перебор — for (auto& PropertyHandle : CategoryProperties)
60   Если (FProperty* Property = PropertyHandle->GetProperty())
62     Если (Property->HasMetaData(SubcategoryName))
64       Объявляет — const FString& Subcategory = Property->GetMetaData(SubcategoryName);
65       Объявляет — TArray<TSharedRef<IPropertyHandle>>& PropertyHandles = SubcategoryPropertiesMap.FindOrAdd(Subcategory);
66       Вызывает PropertyHandles.Add(PropertyHandle)
68     Иначе
71       Объявляет — auto& PropertyRow = CategoryBuilder.AddProperty(PropertyHandle);
72       Вызывает CustomizePropertyRowVisibility(LayoutBuilder, PropertyHandle, PropertyRow)
78 Цикл — for (auto Iter = SubcategoryPropertiesMap.CreateConstIterator(); Iter; ++Iter)
80   Объявляет — const FString &GroupString = Iter.Key();
81   Объявляет — const TArray<TSharedRef<IPropertyHandle>>& PropertyHandles = Iter.Value();
82   Объявляет — IDetailGroup& Group = CategoryBuilder.AddGroup(FName(*GroupString), FText::FromString(GroupString));
83   Перебор — for (auto& PropertyHandle : PropertyHandles)
85     Объявляет — auto& PropertyRow = Group.AddPropertyRow(PropertyHandle);
86     Вызывает CustomizePropertyRowVisibility(LayoutBuilder, PropertyHandle, PropertyRow)
```

<a id="sym-1036211"></a>

## FFoliageTypeDetails::CustomizeDetails

Source/Editor/FoliageEdit/Private/FoliageTypeDetails.cpp, строка 91 · function

```
void FFoliageTypeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 91–117

```
93 Объявляет — const static FName ReapplyName("Reapply");
94 Объявляет — const static FName PaintingName("Painting");
95 Объявляет — const static FName PlacementName("Placement");
96 Объявляет — const static FName ProceduralName("Procedural");
97 Объявляет — const static FName InstanceSettingsName("InstanceSettings");
99 Вызывает FFoliageTypeCustomizationHelpers::HideFoliageCategory(DetailBuilder, ReapplyName)
101 Вызывает AddSubcategoryProperties(DetailBuilder, PaintingName)
102 Вызывает AddSubcategoryProperties(DetailBuilder, PlacementName)
105 Если (GetDefault<UEditorExperimentalSettings>()->bProceduralFoliage)
107   Вызывает AddSubcategoryProperties(DetailBuilder, ProceduralName)
109 Иначе
111   Вызывает FFoliageTypeCustomizationHelpers::HideFoliageCategory(DetailBuilder, ProceduralName)
114 Вызывает AddSubcategoryProperties(DetailBuilder, InstanceSettingsName)
116 Вызывает FFoliageTypeCustomizationHelpers::AddBodyInstanceProperties(DetailBuilder)
```

<a id="sym-1036212"></a>

## FFoliageTypeDetails::~FFoliageTypeDetails

Source/Editor/FoliageEdit/Private/FoliageTypeDetails.h, строка 13 · prototype

```
FFoliageTypeDetails::~FFoliageTypeDetails()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1036213"></a>

## FFoliageTypeDetails::MakeInstance

Source/Editor/FoliageEdit/Private/FoliageTypeDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FFoliageTypeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036208)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1036214"></a>

## FFoliageTypeDetails::CustomizeDetails

Source/Editor/FoliageEdit/Private/FoliageTypeDetails.h, строка 19 · prototype

```
void FFoliageTypeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036211)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1036215"></a>

## UFoliageType_InstancedStaticMeshFactory::UFoliageType_InstancedStaticMeshFactory

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.cpp, строка 18 · function

```
UFoliageType_InstancedStaticMeshFactory::UFoliageType_InstancedStaticMeshFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–24

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bCreateNew значение true
22 Записывает в bEditAfterNew значение true
23 Записывает в SupportedClass значение UFoliageType_InstancedStaticMesh::StaticClass()
```

<a id="sym-1036216"></a>

## UFoliageType_InstancedStaticMeshFactory::FactoryCreateNew

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.cpp, строка 26 · function

```
UObject * UFoliageType_InstancedStaticMeshFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 26–29

```
28 Возвращает NewObject<UFoliageType_InstancedStaticMesh>(InParent, Class, Name, Flags | RF_Transactional)
```

<a id="sym-1036217"></a>

## UFoliageType_InstancedStaticMeshFactory::GetDefaultNewAssetName

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.cpp, строка 31 · function

```
FString UFoliageType_InstancedStaticMeshFactory::GetDefaultNewAssetName() const
```

AST · строки 31–34

```
33 Возвращает UFoliageType_InstancedStaticMesh::StaticClass()->GetDefaultObject<UFoliageType_InstancedStaticMesh>()->GetDefaultNewAssetName()
```

<a id="sym-1036218"></a>

## UFoliageType_InstancedStaticMeshFactory::GetToolTip

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.cpp, строка 36 · function

```
FText UFoliageType_InstancedStaticMeshFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "FoliageTypeStaticMeshToolTip", "Static Mesh Foliage is a foliage type that will use mesh instancing and is optimal for non-interactive foliage.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает LOCTEXT("FoliageTypeStaticMeshToolTip", "Static Mesh Foliage is a foliage type that will use mesh instancing and is optimal for non-interactive foliage.")
```

<a id="sym-1036219"></a>

## UFoliageType_ActorFactory::UFoliageType_ActorFactory

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.cpp, строка 41 · function

```
UFoliageType_ActorFactory::UFoliageType_ActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 41–47

```
42 Инициализирует — : Super(ObjectInitializer)
44 Записывает в bCreateNew значение true
45 Записывает в bEditAfterNew значение true
46 Записывает в SupportedClass значение UFoliageType_Actor::StaticClass()
```

<a id="sym-1036220"></a>

## UFoliageType_ActorFactory::FactoryCreateNew

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.cpp, строка 49 · function

```
UObject * UFoliageType_ActorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 49–52

```
51 Возвращает NewObject<UFoliageType_Actor>(InParent, Class, Name, Flags | RF_Transactional)
```

<a id="sym-1036221"></a>

## UFoliageType_ActorFactory::GetDefaultNewAssetName

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.cpp, строка 54 · function

```
FString UFoliageType_ActorFactory::GetDefaultNewAssetName() const
```

AST · строки 54–57

```
56 Возвращает UFoliageType_Actor::StaticClass()->GetDefaultObject<UFoliageType_Actor>()->GetDefaultNewAssetName()
```

<a id="sym-1036222"></a>

## UFoliageType_ActorFactory::GetToolTip

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.cpp, строка 59 · function

```
FText UFoliageType_ActorFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "FoliageTypeActorToolTip", "Actor Foliage is a foliage type that will place blueprint/native actor instances. The cost of painting this foliage is the same as adding actors in a scene.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LOCTEXT("FoliageTypeActorToolTip", "Actor Foliage is a foliage type that will place blueprint/native actor instances. The cost of painting this foliage is the same as adding actors in a scene.")
```

<a id="sym-1036223"></a>

## UFoliageType_InstancedStaticMeshFactory::FactoryCreateNew

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.h, строка 29 · prototype

```
UObject * UFoliageType_InstancedStaticMeshFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036216)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1036224"></a>

## UFoliageType_InstancedStaticMeshFactory::GetDefaultNewAssetName

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.h, строка 30 · prototype

```
FString UFoliageType_InstancedStaticMeshFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036217)

<a id="sym-1036225"></a>

## UFoliageType_InstancedStaticMeshFactory::GetToolTip

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.h, строка 31 · prototype

```
FText UFoliageType_InstancedStaticMeshFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036218)

<a id="sym-1036226"></a>

## UFoliageType_ActorFactory::FactoryCreateNew

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.h, строка 41 · prototype

```
UObject * UFoliageType_ActorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036220)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1036227"></a>

## UFoliageType_ActorFactory::GetDefaultNewAssetName

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.h, строка 42 · prototype

```
FString UFoliageType_ActorFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036221)

<a id="sym-1036228"></a>

## UFoliageType_ActorFactory::GetToolTip

Source/Editor/FoliageEdit/Private/FoliageTypeFactory.h, строка 43 · prototype

```
FText UFoliageType_ActorFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036222)

<a id="sym-1036229"></a>

## FFoliageTypeObjectCustomization::CustomizeHeader

Source/Editor/FoliageEdit/Private/FoliageTypeObjectCustomization.cpp, строка 22 · function

```
void FFoliageTypeObjectCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 22–48

```
24 Объявляет — TSharedPtr<IPropertyHandle> FoliageTypeHandle = PropertyHandle->GetChildHandle("FoliageTypeObject");
27 Объявляет — TArray<const UClass*> SupportedClasses;
28 Вызывает SupportedClasses.Add(UFoliageType_InstancedStaticMesh::StaticClass())
29 Вызывает SupportedClasses.Add(UFoliageType_Actor::StaticClass())
31 Операция — HeaderRow .NameContent() [ FoliageTypeHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.f) .MaxDesiredWidth(0.f) [ SNew(SObjectPropertyEntryBox) .PropertyHandle(FoliageTypeHandle) .ThumbnailPool(CustomizationUtils.GetThumbnailPool()) .NewAssetFactories(PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(SupportedClasses)) .OnShouldFilterAsset(this, &FFoliageTypeObjectCustomization::OnShouldFilterAsset) ]
```

<a id="sym-1036230"></a>

## FFoliageTypeObjectCustomization::CustomizeChildren

Source/Editor/FoliageEdit/Private/FoliageTypeObjectCustomization.cpp, строка 50 · function

```
void FFoliageTypeObjectCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1036231"></a>

## FFoliageTypeObjectCustomization::OnShouldFilterAsset

Source/Editor/FoliageEdit/Private/FoliageTypeObjectCustomization.cpp, строка 54 · function

```
bool FFoliageTypeObjectCustomization::OnShouldFilterAsset(const FAssetData & AssetData) const
```

AST · строки 54–64

```
57 Объявляет — const FString ParentClassName = AssetData.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
58 Если (!ParentClassName.IsEmpty() && !ParentClassName.Contains(TEXT("FoliageType_InstancedStaticMesh")) && !ParentClassName.Contains(TEXT("FoliageType_Actor")))
60   Возвращает true
63 Возвращает false
```

<a id="sym-1036232"></a>

## FFoliageTypeObjectCustomization::MakeInstance

Source/Editor/FoliageEdit/Private/FoliageTypeObjectCustomization.h, строка 15 · function

```
TSharedRef<class IPropertyTypeCustomization> FFoliageTypeObjectCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FFoliageTypeObjectCustomization())
```

<a id="sym-1036233"></a>

## FFoliageTypeObjectCustomization::CustomizeHeader

Source/Editor/FoliageEdit/Private/FoliageTypeObjectCustomization.h, строка 21 · prototype

```
void FFoliageTypeObjectCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036229)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1036234"></a>

## FFoliageTypeObjectCustomization::CustomizeChildren

Source/Editor/FoliageEdit/Private/FoliageTypeObjectCustomization.h, строка 22 · prototype

```
void FFoliageTypeObjectCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036230)

<a id="sym-1036235"></a>

## FFoliageTypeObjectCustomization::OnShouldFilterAsset

Source/Editor/FoliageEdit/Private/FoliageTypeObjectCustomization.h, строка 25 · prototype

```
bool FFoliageTypeObjectCustomization::OnShouldFilterAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036231)

<a id="sym-1036236"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 32 · prototype

```
DECLARE_DELEGATE_RetVal(EVisibility,FFoliageVisibilityDelegate)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (EVisibility,FFoliageVisibilityDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1036237"></a>

## FFoliageTypePaintingCustomization::MakeInstance

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 36 · function

```
TSharedRef<IDetailCustomization> FFoliageTypePaintingCustomization::MakeInstance(FEdModeFoliage * InFoliageEditMode)
```

AST · строки 36–40

```
38 Объявляет — TSharedRef<FFoliageTypePaintingCustomization> Instance = MakeShareable(new FFoliageTypePaintingCustomization(InFoliageEditMode));
39 Возвращает Instance
```

<a id="sym-1036238"></a>

## FFoliageTypePaintingCustomization::FFoliageTypePaintingCustomization

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 42 · function

```
FFoliageTypePaintingCustomization::FFoliageTypePaintingCustomization(FEdModeFoliage * InFoliageEditMode)
```

AST · строки 42–45

```
43 Инициализирует — :FoliageEditMode(InFoliageEditMode)
44 Пустое тело функции.
```

<a id="sym-1036239"></a>

## FFoliageTypePaintingCustomization::CustomizeDetails

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 47 · function

```
void FFoliageTypePaintingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 47–79

```
50 Вызывает FFoliageTypeCustomizationHelpers::HideFoliageCategory(DetailLayoutBuilder, "Procedural")
51 Вызывает FFoliageTypeCustomizationHelpers::HideFoliageCategory(DetailLayoutBuilder, "Reapply")
54 Объявляет — TMap<const FName, IDetailPropertyRow*> PropertyRowsByName;
55 Вызывает ShowFoliagePropertiesForCategory(DetailLayoutBuilder, "Painting", PropertyRowsByName)
56 Вызывает ShowFoliagePropertiesForCategory(DetailLayoutBuilder, "Placement", PropertyRowsByName)
57 Вызывает ShowFoliagePropertiesForCategory(DetailLayoutBuilder, "InstanceSettings", PropertyRowsByName)
58 Вызывает FFoliageTypeCustomizationHelpers::AddBodyInstanceProperties(DetailLayoutBuilder)
61 Вызывает FFoliageTypeCustomizationHelpers::ModifyFoliagePropertyRow(*PropertyRowsByName.Find(GET_MEMBER_NAME_CHECKED(UFoliageType, DensityAdjustmentFactor)), TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FFoliageTypePaintingCustomization::GetReapplyModeVisibility)), TAttribute<bool>())
66 Записывает в Scaling значение DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFoliageType, Scaling))
67 Записывает в ReapplyScaling значение DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFoliageType, ReapplyScaling))
68 Вызывает FFoliageTypeCustomizationHelpers::ModifyFoliagePropertyRow(*PropertyRowsByName.Find(GET_MEMBER_NAME_CHECKED(UFoliageType, ScaleX)), TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FFoliageTypePaintingCustomization::GetScaleVisibility, EAxis::X)), TAttribute<bool>())
72 Вызывает FFoliageTypeCustomizationHelpers::ModifyFoliagePropertyRow(*PropertyRowsByName.Find(GET_MEMBER_NAME_CHECKED(UFoliageType, ScaleY)), TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FFoliageTypePaintingCustomization::GetScaleVisibility, EAxis::Y)), TAttribute<bool>())
76 Вызывает FFoliageTypeCustomizationHelpers::ModifyFoliagePropertyRow(*PropertyRowsByName.Find(GET_MEMBER_NAME_CHECKED(UFoliageType, ScaleZ)), TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FFoliageTypePaintingCustomization::GetScaleVisibility, EAxis::Z)), TAttribute<bool>())
```

<a id="sym-1036240"></a>

## FFoliageTypePaintingCustomization::ShowFoliagePropertiesForCategory

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 81 · function

```
void FFoliageTypePaintingCustomization::ShowFoliagePropertiesForCategory(IDetailLayoutBuilder & DetailLayoutBuilder,const FName CategoryName,TMap<const FName,IDetailPropertyRow * > & OutDetailRowsByPropertyName)
```

AST · строки 81–152

```
84 Объявляет — static const FName ReapplyConditionKey("ReapplyCondition");
87 Объявляет — static const FName HideBehindKey("HideBehind");
90 Объявляет — static const FName MobilityName("Mobility");
92 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailLayoutBuilder.EditCategory(CategoryName);
93 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
94 Вызывает CategoryBuilder.GetDefaultProperties(CategoryProperties, true, true)
97 Перебор — for (auto& PropertyHandle : CategoryProperties)
99   Объявляет — bool bShowingProperty = false;
100   Если (FProperty* Property = PropertyHandle->GetProperty())
102     Если (Property->GetFName() == MobilityName)
104       Вызывает CategoryBuilder.AddCustomBuilder(MakeShared<FMobilityCustomization>(DetailLayoutBuilder.GetProperty(MobilityName), FMobilityCustomization::StationaryMobilityBitMask, false), false)
106     Иначе
109       Объявляет — TSharedPtr<IPropertyHandle> ReapplyConditionPropertyHandle = DetailLayoutBuilder.GetProperty(*Property->GetMetaData(ReapplyConditionKey));
110       Если (ReapplyConditionPropertyHandle.IsValid() && ReapplyConditionPropertyHandle->IsValidHandle())
113         Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePtr = PropertyHandle;
114         Записывает в OutDetailRowsByPropertyName.FindOrAdd(PropertyHandle->GetProperty()->GetFName()) значение &AddFoliageProperty(CategoryBuilder, PropertyHandlePtr, ReapplyConditionPropertyHandle, TAttribute<EVisibility>(), TAttribute<bool>())
117       Иначе
119         Объявляет — TSharedPtr<IPropertyHandle> InvalidProperty;
120         Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePtr = PropertyHandle;
123         Объявляет — TSharedPtr<IPropertyHandle> HiddenBehindPropertyHandle = DetailLayoutBuilder.GetProperty(*Property->GetMetaData(HideBehindKey));
124         Если (HiddenBehindPropertyHandle.IsValid() && HiddenBehindPropertyHandle->IsValidHandle())
126           Объявляет — TAttribute<bool> IsEnabledAttribute;
127           Записывает в ReapplyConditionPropertyHandle значение DetailLayoutBuilder.GetProperty(*HiddenBehindPropertyHandle->GetProperty()->GetMetaData(ReapplyConditionKey))
128           Если (ReapplyConditionPropertyHandle.IsValid() && ReapplyConditionPropertyHandle->IsValidHandle())
131             Записывает в IsEnabledAttribute значение TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FFoliageTypePaintingCustomization::IsReapplyPropertyEnabled, ReapplyConditionPropertyHandle))
134           Объявляет — TAttribute<EVisibility> VisibilityAttribute;
135           Вызывает GetHiddenPropertyVisibility(HiddenBehindPropertyHandle, !IsEnabledAttribute.IsSet(), VisibilityAttribute)
137           Записывает в OutDetailRowsByPropertyName.FindOrAdd(PropertyHandle->GetProperty()->GetFName()) значение &AddFoliageProperty(CategoryBuilder, PropertyHandlePtr, InvalidProperty, VisibilityAttribute, IsEnabledAttribute)
140         Иначе
143           Записывает в OutDetailRowsByPropertyName.FindOrAdd(PropertyHandle->GetProperty()->GetFName()) значение &AddFoliageProperty(CategoryBuilder, PropertyHandlePtr, InvalidProperty, TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FFoliageTypePaintingCustomization::GetNonReapplyPropertyVisibility)), TAttribute<bool>())
```

<a id="sym-1036241"></a>

## FFoliageTypePaintingCustomization::AddFoliageProperty

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 154 · function

```
IDetailPropertyRow & FFoliageTypePaintingCustomization::AddFoliageProperty(IDetailCategoryBuilder & Category,TSharedPtr<IPropertyHandle> & Property,TSharedPtr<IPropertyHandle> & ReapplyProperty,const TAttribute<EVisibility> & InVisibility,const TAttribute<bool> & InEnabled)
```

Границы Ctags · строки 154–216

```
161 Объявляет — IDetailPropertyRow& PropertyRow = Category.AddProperty(Property);
163 Если (ReapplyProperty.IsValid())
165   Объявляет — TSharedPtr<SWidget> NameWidget;
166   Объявляет — TSharedPtr<SWidget> ValueWidget;
167   Объявляет — FDetailWidgetRow Row;
168   Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
170   Объявляет — auto IsEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FFoliageTypePaintingCustomization::IsReapplyPropertyEnabled, ReapplyProperty));
171   Вызывает ValueWidget->SetEnabled(IsEnabled)
172   Вызывает NameWidget->SetEnabled(IsEnabled)
174   Операция — PropertyRow.CustomWidget(true) .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FFoliageTypePaintingCustomization::GetReapplyPropertyState, ReapplyProperty) .OnCheckStateChanged(this, &FFoliageTypePaintingCustomization::OnReapplyPropertyStateChanged, ReapplyProperty) .Visibility(this, &FFoliageTypePaintingCustomization::GetReapplyModeVisibility) .ToolTipText(ReapplyProperty->GetToolTipText()) ] +SHorizontalBox::Slot() .AutoWidth() [ NameWidget.ToSharedRef() ] ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ ValueWidget.ToSharedRef() ]
202 Иначе
204   Если (InEnabled.IsSet())
206     Вызывает PropertyRow.IsEnabled(InEnabled)
210 Если (InVisibility.IsSet())
212   Вызывает PropertyRow.Visibility(InVisibility)
215 Возвращает PropertyRow
```

<a id="sym-1036242"></a>

## FFoliageTypePaintingCustomization::GetHiddenPropertyVisibility

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 218 · function

```
void FFoliageTypePaintingCustomization::GetHiddenPropertyVisibility(const TSharedPtr<IPropertyHandle> & PropertyHandle,bool bHideInReapplyTool,TAttribute<EVisibility> & OutVisibility) const
```

AST · строки 218–240

```
220 Объявляет — TAttribute<EVisibility>::FGetter VisibilityGetter;
221 Вызывает FFoliageTypeCustomizationHelpers::BindHiddenPropertyVisibilityGetter(PropertyHandle, VisibilityGetter)
223 Если (bHideInReapplyTool)
226   Записывает в OutVisibility значение TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this, VisibilityGetter] { if (!FoliageEditMode->UISettings.GetReapplyToolSelected() && VisibilityGetter.IsBound()) { const EVisibility ReturnVal = VisibilityGetter.Execute(); return ReturnVal; } return EVisibility::Collapsed; }))
236 Иначе
238   Вызывает OutVisibility.Bind(VisibilityGetter)
```

<a id="sym-1036243"></a>

## FFoliageTypePaintingCustomization::GetHiddenPropertyVisibility::__anon353d5e8e0102

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 227 · function

```
FFoliageTypePaintingCustomization::GetHiddenPropertyVisibility::__anon353d5e8e0102
```

Лямбда AST · строки 227–234

```
226 Захват лямбды — [this, VisibilityGetter]
228 Если (!FoliageEditMode->UISettings.GetReapplyToolSelected() && VisibilityGetter.IsBound())
230   Объявляет — const EVisibility ReturnVal = VisibilityGetter.Execute();
231   Возвращает ReturnVal
233 Возвращает EVisibility::Collapsed
```

<a id="sym-1036244"></a>

## FFoliageTypePaintingCustomization::GetScaleVisibility

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 242 · function

```
EVisibility FFoliageTypePaintingCustomization::GetScaleVisibility(EAxis::Type Axis) const
```

AST · строки 242–251

```
245 Если (IsReapplyPropertyEnabled(ReapplyScaling) || !FoliageEditMode->UISettings.GetReapplyToolSelected())
247   Возвращает FFoliageTypeCustomizationHelpers::GetScaleAxisVisibility(Axis, Scaling)
250 Возвращает EVisibility::Collapsed
```

<a id="sym-1036245"></a>

## FFoliageTypePaintingCustomization::GetReapplyModeVisibility

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 253 · function

```
EVisibility FFoliageTypePaintingCustomization::GetReapplyModeVisibility() const
```

AST · строки 253–256

```
255 Возвращает FoliageEditMode->UISettings.GetReapplyToolSelected() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036246"></a>

## FFoliageTypePaintingCustomization::GetReapplyPropertyState

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 258 · function

```
ECheckBoxState FFoliageTypePaintingCustomization::GetReapplyPropertyState(TSharedPtr<IPropertyHandle> ReapplyProperty) const
```

AST · строки 258–267

```
260 Объявляет — bool bState;
261 Если (ReapplyProperty->GetValue(bState) == FPropertyAccess::Success)
263   Возвращает bState ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
266 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1036247"></a>

## FFoliageTypePaintingCustomization::OnReapplyPropertyStateChanged

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 269 · function

```
void FFoliageTypePaintingCustomization::OnReapplyPropertyStateChanged(ECheckBoxState CheckState,TSharedPtr<IPropertyHandle> ReapplyProperty)
```

AST · строки 269–275

```
271 Если (CheckState != ECheckBoxState::Undetermined)
273   Вызывает ReapplyProperty->SetValue(CheckState == ECheckBoxState::Checked)
```

<a id="sym-1036248"></a>

## FFoliageTypePaintingCustomization::IsReapplyPropertyEnabled

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 277 · function

```
bool FFoliageTypePaintingCustomization::IsReapplyPropertyEnabled(TSharedPtr<IPropertyHandle> ReapplyProperty) const
```

AST · строки 277–289

```
279 Если (FoliageEditMode->UISettings.GetReapplyToolSelected())
281   Объявляет — bool bState;
282   Если (ReapplyProperty->GetValue(bState) == FPropertyAccess::Success)
284     Возвращает bState
288 Возвращает true
```

<a id="sym-1036249"></a>

## FFoliageTypePaintingCustomization::GetNonReapplyPropertyVisibility

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.cpp, строка 291 · function

```
EVisibility FFoliageTypePaintingCustomization::GetNonReapplyPropertyVisibility() const
```

AST · строки 291–295

```
294 Возвращает !FoliageEditMode->UISettings.GetReapplyToolSelected() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036250"></a>

## FFoliageTypePaintingCustomization::MakeInstance

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 27 · prototype

```
TSharedRef<IDetailCustomization> FFoliageTypePaintingCustomization::MakeInstance(FEdModeFoliage * InFoliageEditMode)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036237)

Комментарий исходника

```
Makes a new instance of this detail layout class
```

<a id="sym-1036251"></a>

## FFoliageTypePaintingCustomization::CustomizeDetails

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 30 · prototype

```
void FFoliageTypePaintingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036239)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1036252"></a>

## FFoliageTypePaintingCustomization::FFoliageTypePaintingCustomization

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 33 · prototype

```
FFoliageTypePaintingCustomization::FFoliageTypePaintingCustomization(FEdModeFoliage * InFoliageEditMode)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036238)

<a id="sym-1036253"></a>

## FFoliageTypePaintingCustomization::GetScaleVisibility

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 35 · prototype

```
EVisibility FFoliageTypePaintingCustomization::GetScaleVisibility(EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036244)

<a id="sym-1036254"></a>

## FFoliageTypePaintingCustomization::GetNonReapplyPropertyVisibility

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 36 · prototype

```
EVisibility FFoliageTypePaintingCustomization::GetNonReapplyPropertyVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036249)

<a id="sym-1036255"></a>

## FFoliageTypePaintingCustomization::GetReapplyModeVisibility

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 37 · prototype

```
EVisibility FFoliageTypePaintingCustomization::GetReapplyModeVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036245)

<a id="sym-1036256"></a>

## FFoliageTypePaintingCustomization::GetReapplyPropertyState

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 39 · prototype

```
ECheckBoxState FFoliageTypePaintingCustomization::GetReapplyPropertyState(TSharedPtr<IPropertyHandle> ReapplyProperty) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036246)

<a id="sym-1036257"></a>

## FFoliageTypePaintingCustomization::OnReapplyPropertyStateChanged

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 40 · prototype

```
void FFoliageTypePaintingCustomization::OnReapplyPropertyStateChanged(ECheckBoxState CheckState,TSharedPtr<IPropertyHandle> ReapplyProperty)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036247)

<a id="sym-1036258"></a>

## FFoliageTypePaintingCustomization::IsReapplyPropertyEnabled

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 41 · prototype

```
bool FFoliageTypePaintingCustomization::IsReapplyPropertyEnabled(TSharedPtr<IPropertyHandle> ReapplyProperty) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036248)

<a id="sym-1036259"></a>

## FFoliageTypePaintingCustomization::AddFoliageProperty

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 44 · prototype

```
IDetailPropertyRow & FFoliageTypePaintingCustomization::AddFoliageProperty(IDetailCategoryBuilder & Category,TSharedPtr<IPropertyHandle> & Property,TSharedPtr<IPropertyHandle> & ReapplyProperty,const TAttribute<EVisibility> & InVisibility,const TAttribute<bool> & InEnabled)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036241)

Комментарий исходника

```
Adds a property that can optionally be hidden behind another when the reapply tool is active
```

<a id="sym-1036260"></a>

## FFoliageTypePaintingCustomization::ShowFoliagePropertiesForCategory

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 51 · prototype

```
void FFoliageTypePaintingCustomization::ShowFoliagePropertiesForCategory(IDetailLayoutBuilder & DetailLayoutBuilder,const FName CategoryName,TMap<const FName,IDetailPropertyRow * > & OutDetailRowsByPropertyName)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036240)

<a id="sym-1036261"></a>

## FFoliageTypePaintingCustomization::GetHiddenPropertyVisibility

Source/Editor/FoliageEdit/Private/FoliageTypePaintingCustomization.h, строка 54 · prototype

```
void FFoliageTypePaintingCustomization::GetHiddenPropertyVisibility(const TSharedPtr<IPropertyHandle> & PropertyHandle,bool bHideInReapplyTool,TAttribute<EVisibility> & OutVisibility) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036242)

Комментарий исходника

```
Gets the visibility attribute for property that is hidden behind another
```

<a id="sym-1036262"></a>

## UFoliageType_ActorThumbnailRenderer::CanVisualizeAsset

Source/Editor/FoliageEdit/Private/FoliageType_ActorThumbnailRenderer.cpp, строка 12 · function

```
bool UFoliageType_ActorThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 12–21

```
14 Объявляет — UFoliageType_Actor* FoliageType = Cast<UFoliageType_Actor>(Object);
15 Если (FoliageType == nullptr || FoliageType->ActorClass == nullptr)
17   Возвращает false
20 Возвращает Super::CanVisualizeAsset(FoliageType->ActorClass->ClassGeneratedBy)
```

<a id="sym-1036263"></a>

## UFoliageType_ActorThumbnailRenderer::Draw

Source/Editor/FoliageEdit/Private/FoliageType_ActorThumbnailRenderer.cpp, строка 23 · function

```
void UFoliageType_ActorThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 23–32

```
25 Объявляет — UFoliageType_Actor* FoliageType = Cast<UFoliageType_Actor>(Object);
26 Если (FoliageType == nullptr || FoliageType->ActorClass == nullptr)
28   Завершает вызов без значения
31 Вызывает Super::Draw(FoliageType->ActorClass->ClassGeneratedBy, X, Y, Width, Height, RenderTarget, Canvas, bAdditionalViewFamily)
```

<a id="sym-1036264"></a>

## UFoliageType_ISMThumbnailRenderer::CanVisualizeAsset

Source/Editor/FoliageEdit/Private/FoliageType_ISMThumbnailRenderer.cpp, строка 19 · function

```
bool UFoliageType_ISMThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 19–23

```
21 Объявляет — UFoliageType_InstancedStaticMesh* FoliageType = Cast<UFoliageType_InstancedStaticMesh>(Object);
22 Возвращает FoliageType && FoliageType->GetStaticMesh()
```

<a id="sym-1036265"></a>

## UFoliageType_ISMThumbnailRenderer::Draw

Source/Editor/FoliageEdit/Private/FoliageType_ISMThumbnailRenderer.cpp, строка 25 · function

```
void UFoliageType_ISMThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 25–51

```
27 Объявляет — UFoliageType_InstancedStaticMesh* FoliageType = Cast<UFoliageType_InstancedStaticMesh>(Object);
28 Если (FoliageType && FoliageType->GetStaticMesh())
30   Если (ThumbnailScene == nullptr)
32     Записывает в ThumbnailScene значение new FStaticMeshThumbnailScene()
35   Вызывает ThumbnailScene->SetStaticMesh(FoliageType->GetStaticMesh())
36   Вызывает ThumbnailScene->SetOverrideMaterials(FoliageType->OverrideMaterials)
37   Вызывает ThumbnailScene->GetScene()->UpdateSpeedTreeWind(0.0)
39   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
43   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
44   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
45   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
47   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
48   Вызывает ThumbnailScene->SetStaticMesh(nullptr)
49   Вызывает ThumbnailScene->SetOverrideMaterials(TArray<class UMaterialInterface*>())
```

<a id="sym-1036266"></a>

## UFoliageType_ISMThumbnailRenderer::BeginDestroy

Source/Editor/FoliageEdit/Private/FoliageType_ISMThumbnailRenderer.cpp, строка 53 · function

```
void UFoliageType_ISMThumbnailRenderer::BeginDestroy()
```

AST · строки 53–62

```
55 Если (ThumbnailScene != nullptr)
57   Операция — delete ThumbnailScene
58   Записывает в ThumbnailScene значение nullptr
61 Вызывает Super::BeginDestroy()
```

<a id="sym-1036267"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/FoliageEdit/Private/FoliageType_InstancedStaticMeshPaintingCustomization.cpp, строка 31 · prototype

```
DECLARE_DELEGATE_RetVal(EVisibility,FFoliageVisibilityDelegate)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (EVisibility,FFoliageVisibilityDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1036268"></a>

## FFoliageType_InstancedStaticMeshPaintingCustomization::MakeInstance

Source/Editor/FoliageEdit/Private/FoliageType_InstancedStaticMeshPaintingCustomization.cpp, строка 35 · function

```
TSharedRef<IDetailCustomization> FFoliageType_InstancedStaticMeshPaintingCustomization::MakeInstance(FEdModeFoliage * InFoliageEditMode)
```

AST · строки 35–39

```
37 Объявляет — auto Instance = MakeShareable(new FFoliageType_InstancedStaticMeshPaintingCustomization(InFoliageEditMode));
38 Возвращает Instance
```

<a id="sym-1036269"></a>

## FFoliageType_InstancedStaticMeshPaintingCustomization::FFoliageType_InstancedStaticMeshPaintingCustomization

Source/Editor/FoliageEdit/Private/FoliageType_InstancedStaticMeshPaintingCustomization.cpp, строка 41 · function

```
FFoliageType_InstancedStaticMeshPaintingCustomization::FFoliageType_InstancedStaticMeshPaintingCustomization(FEdModeFoliage * InFoliageEditMode)
```

AST · строки 41–44

```
42 Инициализирует — : FoliageEditMode(InFoliageEditMode)
43 Пустое тело функции.
```

<a id="sym-1036270"></a>

## FFoliageType_InstancedStaticMeshPaintingCustomization::CustomizeDetails

Source/Editor/FoliageEdit/Private/FoliageType_InstancedStaticMeshPaintingCustomization.cpp, строка 46 · function

```
void FFoliageType_InstancedStaticMeshPaintingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 46–106

```
48 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
49 Вызывает DetailLayoutBuilder.GetObjectsBeingCustomized(CustomizedObjects)
53 Объявляет — bool bCustomizingLocalFoliageType = false;
54 Перебор — for (TWeakObjectPtr<UObject>& Object : CustomizedObjects)
56   Если (UFoliageType_InstancedStaticMesh* FoliageTypeISM = Cast<UFoliageType_InstancedStaticMesh>(Object.Get()))
58     Если (!FoliageTypeISM->IsAsset() && !FoliageTypeISM->GetClass()->ClassGeneratedBy)
60       Записывает в bCustomizingLocalFoliageType значение true
61       Выходит из ближайшего цикла или switch — break;
66 Если (bCustomizingLocalFoliageType)
69   Вызывает UnavailableMeshNames.Empty()
70   Перебор — for (auto& TypeInfo : FoliageEditMode->GetFoliageMeshList())
72     Объявляет — UFoliageType* FoliageType = TypeInfo->Settings;
73     Если (!FoliageType->IsAsset() && !FoliageType->GetClass()->ClassGeneratedBy)
75       Вызывает UnavailableMeshNames.Add(FoliageType->GetSource()->GetFName())
80   Объявляет — TSharedRef<IPropertyHandle> MeshPropertyHandle = DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFoliageType_InstancedStaticMesh, Mesh));
81   Объявляет — IDetailPropertyRow& PropertyRow = DetailLayoutBuilder.EditCategory("Mesh").AddProperty(MeshPropertyHandle);
83   Объявляет — TSharedPtr<SWidget> NameWidget;
84   Объявляет — TSharedPtr<SWidget> ValueWidget;
85   Объявляет — FDetailWidgetRow Row;
86   Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
88   Операция — PropertyRow.CustomWidget() .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UStaticMesh::StaticClass()) .PropertyHandle(MeshPropertyHandle) .ThumbnailPool(DetailLayoutBuilder.GetThumbnailPool()) .OnShouldFilterAsset(this, &FFoliageType_InstancedStaticMeshPaintingCustomization::OnShouldFilterAsset) ]
```

<a id="sym-1036271"></a>

## FFoliageType_InstancedStaticMeshPaintingCustomization::OnShouldFilterAsset

Source/Editor/FoliageEdit/Private/FoliageType_InstancedStaticMeshPaintingCustomization.cpp, строка 108 · function

```
bool FFoliageType_InstancedStaticMeshPaintingCustomization::OnShouldFilterAsset(const FAssetData & AssetData) const
```

AST · строки 108–117

```
110 Если (AssetData.GetClass() == UStaticMesh::StaticClass())
113   Возвращает UnavailableMeshNames.Contains(AssetData.AssetName)
116 Возвращает false
```

<a id="sym-1036272"></a>

## FFoliageType_InstancedStaticMeshPaintingCustomization::MakeInstance

Source/Editor/FoliageEdit/Private/FoliageType_InstancedStaticMeshPaintingCustomization.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FFoliageType_InstancedStaticMeshPaintingCustomization::MakeInstance(FEdModeFoliage * InFoliageEditMode)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036268)

Комментарий исходника

```
Makes a new instance of this detail layout class
```

<a id="sym-1036273"></a>

## FFoliageType_InstancedStaticMeshPaintingCustomization::CustomizeDetails

Source/Editor/FoliageEdit/Private/FoliageType_InstancedStaticMeshPaintingCustomization.h, строка 22 · prototype

```
void FFoliageType_InstancedStaticMeshPaintingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036270)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1036274"></a>

## FFoliageType_InstancedStaticMeshPaintingCustomization::FFoliageType_InstancedStaticMeshPaintingCustomization

Source/Editor/FoliageEdit/Private/FoliageType_InstancedStaticMeshPaintingCustomization.h, строка 26 · prototype

```
FFoliageType_InstancedStaticMeshPaintingCustomization::FFoliageType_InstancedStaticMeshPaintingCustomization(FEdModeFoliage * InFoliageEditMode)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036269)

<a id="sym-1036275"></a>

## FFoliageType_InstancedStaticMeshPaintingCustomization::OnShouldFilterAsset

Source/Editor/FoliageEdit/Private/FoliageType_InstancedStaticMeshPaintingCustomization.h, строка 27 · prototype

```
bool FFoliageType_InstancedStaticMeshPaintingCustomization::OnShouldFilterAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036271)

<a id="sym-1036276"></a>

## ULandscapeGrassTypeFactory::ULandscapeGrassTypeFactory

Source/Editor/FoliageEdit/Private/LandscapeGrassTypeFactory.cpp, строка 14 · function

```
ULandscapeGrassTypeFactory::ULandscapeGrassTypeFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
19 Записывает в SupportedClass значение ULandscapeGrassType::StaticClass()
```

<a id="sym-1036277"></a>

## ULandscapeGrassTypeFactory::FactoryCreateNew

Source/Editor/FoliageEdit/Private/LandscapeGrassTypeFactory.cpp, строка 22 · function

```
UObject * ULandscapeGrassTypeFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–27

```
24 Объявляет — auto NewGrassType = NewObject<ULandscapeGrassType>(InParent, Class, Name, Flags | RF_Transactional);
26 Возвращает NewGrassType
```

<a id="sym-1036278"></a>

## ULandscapeGrassTypeFactory::FactoryCreateNew

Source/Editor/FoliageEdit/Private/LandscapeGrassTypeFactory.h, строка 26 · prototype

```
UObject * ULandscapeGrassTypeFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036277)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1036279"></a>

## FProceduralFoliageComponentDetails::MakeInstance

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.cpp, строка 33 · function

```
TSharedRef<IDetailCustomization> FProceduralFoliageComponentDetails::MakeInstance()
```

AST · строки 33–37

```
35 Возвращает MakeShareable(new FProceduralFoliageComponentDetails())
```

<a id="sym-1036280"></a>

## FProceduralFoliageComponentDetails::CustomizeDetails

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.cpp, строка 39 · function

```
void FProceduralFoliageComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 39–104

```
41 Объявляет — const FName ProceduralFoliageCategoryName("ProceduralFoliage");
42 Объявляет — IDetailCategoryBuilder& ProceduralFoliageCategory = DetailBuilder.EditCategory(ProceduralFoliageCategoryName);
44 Объявляет — const FText ResimulateText = LOCTEXT("ResimulateButtonText", "Resimulate");
45 Объявляет — const FText LoadUnloadedAreasText = LOCTEXT("LoadUnloadedAreasButtonText", "Load Unloaded Areas");
47 Объявляет — TArray< TWeakObjectPtr<UObject> > ObjectsBeingCustomized;
48 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
50 Перебор — for (TWeakObjectPtr<UObject>& Object : ObjectsBeingCustomized)
52   Объявляет — UProceduralFoliageComponent* Component = Cast<UProceduralFoliageComponent>(Object.Get());
53   Если (ensure(Component))
55     Вызывает SelectedComponents.Add(Component)
59 Объявляет — TArray<TSharedRef<IPropertyHandle>> AllProperties;
60 Объявляет — bool bSimpleProperties = true;
61 Объявляет — bool bAdvancedProperties = false;
63 Вызывает ProceduralFoliageCategory.GetDefaultProperties(AllProperties, bSimpleProperties, bAdvancedProperties)
64 Перебор — for (auto& Property : AllProperties)
66   Вызывает ProceduralFoliageCategory.AddProperty(Property)
69 Объявляет — FDetailWidgetRow& NewRow = ProceduralFoliageCategory.AddCustomRow(FText::GetEmpty());
71 Операция — NewRow.ValueContent() .MaxDesiredWidth(120.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f) [ SNew(SButton) .OnClicked(this, &FProceduralFoliageComponentDetails::OnResimulateClicked) .ToolTipText(this, &FProceduralFoliageComponentDetails::GetResimulateTooltipText) .IsEnabled(this, &FProceduralFoliageComponentDetails::IsResimulateEnabled) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(ResimulateText) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f) [ SNew(SButton) .OnClicked(this, &FProceduralFoliageComponentDetails::OnLoadUnloadedAreas) .ToolTipText(LOCTEXT("Load_UnloadedAreas", "Load unloaded areas required to simulate.")) .IsEnabled(this, &FProceduralFoliageComponentDetails::HasUnloadedAreas) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LoadUnloadedAreasText) ] ] ]
```

<a id="sym-1036281"></a>

## FProceduralFoliageComponentDetails::OnResimulateClicked

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.cpp, строка 106 · function

```
FReply FProceduralFoliageComponentDetails::OnResimulateClicked()
```

AST · строки 106–121

```
108 Объявляет — TArray<UProceduralFoliageComponent*> SelectedFoliageComponents;
109 Вызывает SelectedFoliageComponents.Reserve(SelectedComponents.Num())
110 Перебор — for (TWeakObjectPtr<UProceduralFoliageComponent>& Component : SelectedComponents)
112   Если (Component.IsValid())
114     Вызывает SelectedFoliageComponents.Add(Component.Get())
117 Объявляет — FScopedTransaction Transaction(LOCTEXT("Resimulate_Transaction", "Procedural Foliage Simulation"));
118 Вызывает UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageComponents(SelectedFoliageComponents)
120 Возвращает FReply::Handled()
```

<a id="sym-1036282"></a>

## FProceduralFoliageComponentDetails::OnLoadUnloadedAreas

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.cpp, строка 123 · function

```
FReply FProceduralFoliageComponentDetails::OnLoadUnloadedAreas()
```

AST · строки 123–134

```
125 Перебор — for(const TWeakObjectPtr<UProceduralFoliageComponent>& Component : SelectedComponents)
127   Если (Component.IsValid())
129     Вызывает Component->LoadSimulatedRegion()
133 Возвращает FReply::Handled()
```

<a id="sym-1036283"></a>

## FProceduralFoliageComponentDetails::IsResimulateEnabled

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.cpp, строка 136 · function

```
bool FProceduralFoliageComponentDetails::IsResimulateEnabled() const
```

AST · строки 136–140

```
138 Объявляет — FText Reason;
139 Возвращает IsResimulateEnabledWithReason(Reason)
```

<a id="sym-1036284"></a>

## FProceduralFoliageComponentDetails::IsResimulateEnabledWithReason

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.cpp, строка 142 · function

```
bool FProceduralFoliageComponentDetails::IsResimulateEnabledWithReason(FText & OutReason) const
```

AST · строки 142–185

```
144 Объявляет — bool bCanSimulate = false;
146 Перебор — for(const TWeakObjectPtr<UProceduralFoliageComponent>& Component : SelectedComponents)
148   Если (Component.IsValid())
150     Если (!Component->FoliageSpawner)
152       Записывает в OutReason значение LOCTEXT("Resimulate_Tooltip_NeedSpawner", "Cannot generate foliage: Assign a Procedural Foliage Spawner to run the procedural foliage simulation")
153       Возвращает false
156     Если (!bCanSimulate)
158       Перебор — for (const FFoliageTypeObject& FoliageTypeObject : Component->FoliageSpawner->GetFoliageTypes())
161         Если (FoliageTypeObject.HasFoliageType())
163           Записывает в bCanSimulate значение true
164           Выходит из ближайшего цикла или switch — break;
168       Если (!bCanSimulate)
170         Записывает в OutReason значение LOCTEXT("Resimulate_Tooltip_EmptySpawner", "Cannot generate foliage: The assigned Procedural Foliage Spawner does not contain any foliage types to spawn.")
171         Возвращает false
177 Если (bCanSimulate && HasUnloadedAreas())
179   Записывает в OutReason значение LOCTEXT("Resimulate_Tooltip_UnloadedRegion", "Cannot generate foliage: The assigned Procedural Foliage Volume covers an unloaded area.")
180   Возвращает false
183 Записывает в OutReason значение LOCTEXT("Resimulate_Tooltip", "Runs the procedural foliage spawner simulation. Replaces any existing instances spawned by a previous simulation.")
184 Возвращает true
```

<a id="sym-1036285"></a>

## FProceduralFoliageComponentDetails::GetResimulateTooltipText

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.cpp, строка 187 · function

```
FText FProceduralFoliageComponentDetails::GetResimulateTooltipText() const
```

AST · строки 187–192

```
189 Объявляет — FText TooltipText;
190 Вызывает IsResimulateEnabledWithReason(TooltipText)
191 Возвращает TooltipText
```

<a id="sym-1036286"></a>

## FProceduralFoliageComponentDetails::HasUnloadedAreas

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.cpp, строка 194 · function

```
bool FProceduralFoliageComponentDetails::HasUnloadedAreas() const
```

AST · строки 194–208

```
196 Перебор — for(const TWeakObjectPtr<UProceduralFoliageComponent>& Component : SelectedComponents)
198   Если (Component.IsValid())
200     Если (!Component->IsSimulatedRegionLoaded())
202       Возвращает true
207 Возвращает false
```

<a id="sym-1036287"></a>

## FProceduralFoliageComponentDetails::~FProceduralFoliageComponentDetails

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.h, строка 17 · prototype

```
FProceduralFoliageComponentDetails::~FProceduralFoliageComponentDetails()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1036288"></a>

## FProceduralFoliageComponentDetails::MakeInstance

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FProceduralFoliageComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036279)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1036289"></a>

## FProceduralFoliageComponentDetails::CustomizeDetails

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.h, строка 23 · prototype

```
void FProceduralFoliageComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036280)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1036290"></a>

## FProceduralFoliageComponentDetails::OnResimulateClicked

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.h, строка 25 · prototype

```
FReply FProceduralFoliageComponentDetails::OnResimulateClicked()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036281)

<a id="sym-1036291"></a>

## FProceduralFoliageComponentDetails::OnLoadUnloadedAreas

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.h, строка 26 · prototype

```
FReply FProceduralFoliageComponentDetails::OnLoadUnloadedAreas()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036282)

<a id="sym-1036292"></a>

## FProceduralFoliageComponentDetails::IsResimulateEnabled

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.h, строка 27 · prototype

```
bool FProceduralFoliageComponentDetails::IsResimulateEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036283)

<a id="sym-1036293"></a>

## FProceduralFoliageComponentDetails::IsResimulateEnabledWithReason

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.h, строка 28 · prototype

```
bool FProceduralFoliageComponentDetails::IsResimulateEnabledWithReason(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036284)

<a id="sym-1036294"></a>

## FProceduralFoliageComponentDetails::GetResimulateTooltipText

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.h, строка 29 · prototype

```
FText FProceduralFoliageComponentDetails::GetResimulateTooltipText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036285)

<a id="sym-1036295"></a>

## FProceduralFoliageComponentDetails::HasUnloadedAreas

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentDetails.h, строка 30 · prototype

```
bool FProceduralFoliageComponentDetails::HasUnloadedAreas() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036286)

<a id="sym-1036296"></a>

## FProceduralFoliageComponentVisualizer::DrawVisualization

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentVisualizer.cpp, строка 21 · function

```
void FProceduralFoliageComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 21–60

```
23 Если (const UProceduralFoliageComponent* ProcComponent = Cast<const UProceduralFoliageComponent>(Component))
25   Если (ProcComponent->bShowDebugTiles && ProcComponent->FoliageSpawner)
27     Объявляет — const FVector TilesOrigin = ProcComponent->GetWorldPosition();
29     Объявляет — const float TileSize = ProcComponent->FoliageSpawner->TileSize;
30     Объявляет — const FVector TileSizeV(TileSize, TileSize, 0.f);
32     Объявляет — const float TileOverlap = ProcComponent->TileOverlap;
33     Объявляет — const FVector TileOverlapV(TileOverlap, TileOverlap, 0.f);
35     Объявляет — FTileLayout TileLayout;
36     Вызывает ProcComponent->GetTileLayout(TileLayout)
39     Цикл — for (int32 X = 0; X < TileLayout.NumTilesX; ++X)
41       Цикл — for (int32 Y = 0; Y < TileLayout.NumTilesY; ++Y)
43         Объявляет — const FVector StartOffset(X*TileSize, Y*TileSize, 0.f);
46         Объявляет — const FBox BoxInner(TilesOrigin + StartOffset, TilesOrigin + StartOffset + TileSizeV);
47         Вызывает DrawWireBox(PDI, BoxInner, ProcTileColor, SDPG_World)
49         Если (TileOverlap != 0.f)
52           Объявляет — const FBox BoxOuter = BoxInner + (BoxInner.Min - TileOverlapV) + (BoxInner.Max + TileOverlapV);
53           Вызывает DrawWireBox(PDI, BoxOuter, ProcTileOverlapColor, SDPG_World)
```

<a id="sym-1036297"></a>

## FProceduralFoliageComponentVisualizer::DrawVisualization

Source/Editor/FoliageEdit/Private/ProceduralFoliageComponentVisualizer.h, строка 15 · prototype

```
void FProceduralFoliageComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036296)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-1036298"></a>

## UProceduralFoliageEditorLibrary::UProceduralFoliageEditorLibrary

Source/Editor/FoliageEdit/Private/ProceduralFoliageEditorLibrary.cpp, строка 22 · function

```
UProceduralFoliageEditorLibrary::UProceduralFoliageEditorLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–25

```
23 Инициализирует — : Super(ObjectInitializer)
24 Пустое тело функции.
```

<a id="sym-1036299"></a>

## UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageVolumes

Source/Editor/FoliageEdit/Private/ProceduralFoliageEditorLibrary.cpp, строка 27 · function

```
void UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageVolumes(const TArray<AProceduralFoliageVolume * > & ProceduralFoliageVolumes)
```

AST · строки 27–33

```
29 Объявляет — TArray<UProceduralFoliageComponent*> Components;
30 Вызывает Components.Reserve(ProceduralFoliageVolumes.Num())
31 Вызывает Algo::Transform(ProceduralFoliageVolumes, Components, [](AProceduralFoliageVolume* PFV) { return PFV->ProceduralComponent; })
32 Вызывает ResimulateProceduralFoliageComponents(Components)
```

<a id="sym-1036300"></a>

## UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageVolumes::__anon4bbf61660102

Source/Editor/FoliageEdit/Private/ProceduralFoliageEditorLibrary.cpp, строка 31 · function

```
UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageVolumes::__anon4bbf61660102(AProceduralFoliageVolume* PFV)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает PFV->ProceduralComponent
```

<a id="sym-1036301"></a>

## UProceduralFoliageEditorLibrary::ClearProceduralFoliageVolumes

Source/Editor/FoliageEdit/Private/ProceduralFoliageEditorLibrary.cpp, строка 35 · function

```
void UProceduralFoliageEditorLibrary::ClearProceduralFoliageVolumes(const TArray<AProceduralFoliageVolume * > & ProceduralFoliageVolumes)
```

AST · строки 35–41

```
37 Объявляет — TArray<UProceduralFoliageComponent*> Components;
38 Вызывает Components.Reserve(ProceduralFoliageVolumes.Num())
39 Вызывает Algo::Transform(ProceduralFoliageVolumes, Components, [](AProceduralFoliageVolume* PFV) { return PFV->ProceduralComponent; })
40 Вызывает ClearProceduralFoliageComponents(Components)
```

<a id="sym-1036302"></a>

## UProceduralFoliageEditorLibrary::ClearProceduralFoliageVolumes::__anon4bbf61660202

Source/Editor/FoliageEdit/Private/ProceduralFoliageEditorLibrary.cpp, строка 39 · function

```
UProceduralFoliageEditorLibrary::ClearProceduralFoliageVolumes::__anon4bbf61660202(AProceduralFoliageVolume* PFV)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает PFV->ProceduralComponent
```

<a id="sym-1036303"></a>

## UProceduralFoliageEditorLibrary::ClearProceduralFoliageComponents

Source/Editor/FoliageEdit/Private/ProceduralFoliageEditorLibrary.cpp, строка 43 · function

```
void UProceduralFoliageEditorLibrary::ClearProceduralFoliageComponents(const TArray<UProceduralFoliageComponent * > & ProceduralFoliageComponents)
```

AST · строки 43–55

```
45 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(ProceduralFoliageComponents.Num()), LOCTEXT("ClearProceduralFoliageComponents", "Clearing Procedural Foliage Components"));
46 Вызывает SlowTask.MakeDialogDelayed(0.5f)
47 Перебор — for (UProceduralFoliageComponent* Component : ProceduralFoliageComponents)
49   Вызывает SlowTask.EnterProgressFrame(1)
50   Если (Component)
52     Вызывает Component->RemoveProceduralContent()
```

<a id="sym-1036304"></a>

## UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageComponents

Source/Editor/FoliageEdit/Private/ProceduralFoliageEditorLibrary.cpp, строка 57 · function

```
void UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageComponents(const TArray<UProceduralFoliageComponent * > & ProceduralFoliageComponents)
```

AST · строки 57–87

```
59 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(ProceduralFoliageComponents.Num()), LOCTEXT("ResimulateProceduralFoliageComponents", "Resimulating Procedural Foliage Components"));
60 Вызывает SlowTask.MakeDialogDelayed(0.5f)
61 Перебор — for (UProceduralFoliageComponent* Component : ProceduralFoliageComponents)
63   Вызывает SlowTask.EnterProgressFrame(1)
64   Если (Component && Component->ResimulateProceduralFoliage([Component](const TArray<FDesiredFoliageInstance>& DesiredFoliageInstances) { FFoliagePaintingGeometryFilter OverrideGeometryFilter; OverrideGeometryFilter.bAllowLandscape = Component->bAllowLandscape; OverrideGeometryFilter.bAllowStaticMesh = Component->bAllowStaticMesh; OverrideGeometryFilter.bAllowBSP = Component->bAllowBSP; OverrideGeometryFilter.bAllowFoliage = Component->bAllowFoliage; OverrideGeometryFilter.bAllowTranslucent = Component->bAllowTranslucent; FEdModeFoliage::AddInstances(Component->GetWorld(), DesiredFoliageInstances, OverrideGeometryFilter, true); }))
76     Если (!Component->HasSpawnedAnyInstances())
78       Объявляет — FNotificationInfo Info(LOCTEXT("NothingSpawned_Notification", "Unable to spawn instances. Ensure a large enough surface exists within the volume."));
79       Записывает в Info.bUseLargeFont значение false
80       Записывает в Info.bFireAndForget значение true
81       Записывает в Info.bUseThrobber значение false
82       Записывает в Info.bUseSuccessFailIcons значение true
83       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1036305"></a>

## UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageComponents::__anon4bbf61660302

Source/Editor/FoliageEdit/Private/ProceduralFoliageEditorLibrary.cpp, строка 65 · function

```
UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageComponents::__anon4bbf61660302(const TArray<FDesiredFoliageInstance>& DesiredFoliageInstances)
```

Лямбда AST · строки 65–73

```
64 Захват лямбды — [Component]
66 Объявляет — FFoliagePaintingGeometryFilter OverrideGeometryFilter;
67 Записывает в OverrideGeometryFilter.bAllowLandscape значение Component->bAllowLandscape
68 Записывает в OverrideGeometryFilter.bAllowStaticMesh значение Component->bAllowStaticMesh
69 Записывает в OverrideGeometryFilter.bAllowBSP значение Component->bAllowBSP
70 Записывает в OverrideGeometryFilter.bAllowFoliage значение Component->bAllowFoliage
71 Записывает в OverrideGeometryFilter.bAllowTranslucent значение Component->bAllowTranslucent
72 Вызывает FEdModeFoliage::AddInstances(Component->GetWorld(), DesiredFoliageInstances, OverrideGeometryFilter, true)
```

<a id="sym-1036306"></a>

## UProceduralFoliageSpawnerFactory::UProceduralFoliageSpawnerFactory

Source/Editor/FoliageEdit/Private/ProceduralFoliageSpawnerFactory.cpp, строка 15 · function

```
UProceduralFoliageSpawnerFactory::UProceduralFoliageSpawnerFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
20 Записывает в SupportedClass значение UProceduralFoliageSpawner::StaticClass()
```

<a id="sym-1036307"></a>

## UProceduralFoliageSpawnerFactory::FactoryCreateNew

Source/Editor/FoliageEdit/Private/ProceduralFoliageSpawnerFactory.cpp, строка 23 · function

```
UObject * UProceduralFoliageSpawnerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–28

```
25 Объявляет — auto NewProceduralFoliage = NewObject<UProceduralFoliageSpawner>(InParent, Class, Name, Flags | RF_Transactional);
27 Возвращает NewProceduralFoliage
```

<a id="sym-1036308"></a>

## UProceduralFoliageSpawnerFactory::ShouldShowInNewMenu

Source/Editor/FoliageEdit/Private/ProceduralFoliageSpawnerFactory.cpp, строка 30 · function

```
bool UProceduralFoliageSpawnerFactory::ShouldShowInNewMenu() const
```

AST · строки 30–33

```
32 Возвращает GetDefault<UEditorExperimentalSettings>()->bProceduralFoliage
```

<a id="sym-1036309"></a>

## UProceduralFoliageSpawnerFactory::FactoryCreateNew

Source/Editor/FoliageEdit/Private/ProceduralFoliageSpawnerFactory.h, строка 26 · prototype

```
UObject * UProceduralFoliageSpawnerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036307)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1036310"></a>

## UProceduralFoliageSpawnerFactory::ShouldShowInNewMenu

Source/Editor/FoliageEdit/Private/ProceduralFoliageSpawnerFactory.h, строка 27 · prototype

```
bool UProceduralFoliageSpawnerFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036308)

<a id="sym-1036311"></a>

## SFoliageEdit::Construct

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 51 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SFoliageEdit::Construct(const FArguments & InArgs)
```

AST · строки 51–442

```
53 Записывает в FoliageEditMode значение (FEdModeFoliage*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Foliage)
56 Объявляет — FMargin StandardPadding(6.f, 3.f);
57 Объявляет — FMargin StandardLeftPadding(6.f, 3.f, 3.f, 3.f);
58 Объявляет — FMargin StandardRightPadding(3.f, 3.f, 6.f, 3.f);
60 Объявляет — FSlateFontInfo StandardFont = FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"));
62 Объявляет — const FText BlankText = FText::GetEmpty();
64 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 5.f) [ SAssignNew(ErrorText, SErrorText) ] + SVerticalBox::Slot() .Padding(0.f) [ SNew(SVerticalBox) .IsEnabled(this, &SFoliageEdit::IsFoliageEditorEnabled) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(StandardPadding) [ SNew(SVerticalBox) // Active Tool Title + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(StandardLeftPadding) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(this, &SFoliageEdit::GetActiveToolName) .TextStyle(FAppStyle::Get(), "FoliageEditMode.ActiveToolName.Text") ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(StandardPadding) [ SNew(SHeader) .Visibility(this, &SFoliageEdit::GetVisibility_Options) [ SNew(STextBlock) .Text(LOCTEXT("OptionHeader", "Brush Options")) .Font(StandardFont) ] ] // Brush Size + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("BrushSize_Tooltip", "The size of the foliage brush")) .Visibility(this, &SFoliageEdit::GetVisibility_Radius) + SHorizontalBox::Slot() .Padding(StandardLeftPadding) .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BrushSize_Legacy", "Brush Size")) .Font(StandardFont) ] + SHorizontalBox::Slot() .Padding(StandardRightPadding) .FillWidth(2.0f) .MaxWidth(100.f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .Font(StandardFont) .AllowSpin(true) .MinValue(0.0f) .MaxValue(65536.0f) .MaxSliderValue(8192.0f) .MinDesiredValueWidth(50.0f) .SliderExponent(3.0f) .Value(this, &SFoliageEdit::GetRadius) .OnValueChanged(this, &SFoliageEdit::SetRadius) .IsEnabled(this, &SFoliageEdit::IsEnabled_BrushSize) ] ] // Paint Density + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("PaintDensity_Tooltip", "The density of foliage to paint. This is a multiplier for the individual foliage type's density specifier.")) .Visibility(this, &SFoliageEdit::GetVisibility_PaintDensity) + SHorizontalBox::Slot() .Padding(StandardLeftPadding) .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PaintDensity", "Paint Density")) .Font(StandardFont) ] + SHorizontalBox::Slot() .Padding(StandardRightPadding) .FillWidth(2.0f) .MaxWidth(100.f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .Font(StandardFont) .AllowSpin(true) .MinValue(0.0f) .MaxValue(1.0f) .MaxSliderValue(1.0f) .MinDesiredValueWidth(50.0f) .Value(this, &SFoliageEdit::GetPaintDensity) .OnValueChanged(this, &SFoliageEdit::SetPaintDensity) .IsEnabled(this, &SFoliageEdit::IsEnabled_PaintDensity) ] ] // Erase Density + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("EraseDensity_Tooltip", "The density of foliage to leave behind when erasing with the Shift key held. 0 will remove all foliage.")) .Visibility(this, &SFoliageEdit::GetVisibility_EraseDensity) + SHorizontalBox::Slot() .Padding(StandardLeftPadding) .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EraseDensity_Legacy", "Erase Density")) .Font(StandardFont) ] + SHorizontalBox::Slot() .Padding(StandardRightPadding) .FillWidth(2.0f) .MaxWidth(100.f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .Font(StandardFont) .AllowSpin(true) .MinValue(0.0f) .MaxValue(1.0f) .MaxSliderValue(1.0f) .MinDesiredValueWidth(50.0f) .Value(this, &SFoliageEdit::GetEraseDensity) .OnValueChanged(this, &SFoliageEdit::SetEraseDensity) .IsEnabled(this, &SFoliageEdit::IsEnabled_EraseDensity) ] ] + SVerticalBox::Slot() .Padding(StandardPadding) .AutoHeight() [ SNew(SHorizontalBox) .Visibility(this, &SFoliageEdit::GetVisibility_Options) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(140) .Padding(StandardLeftPadding) [ SNew(SCheckBox) .Visibility(this, &SFoliageEdit::GetVisibility_SingleInstantiationMode) .OnCheckStateChanged_Lambda([this] (ECheckBoxState NewCheckState) { OnCheckStateChanged_SingleInstantiationMode(NewCheckState == ECheckBoxState::Checked ? true : false); } ) .IsChecked_Lambda([this] { return SFoliageEdit::GetCheckState_SingleInstantiationMode() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .ToolTipText(LOCTEXT("SingleInstantiationModeTooltips", "Paint a single foliage instance at the mouse cursor location (i + Mouse Click)")) [ SNew(STextBlock) .Text(LOCTEXT("SingleInstantiationMode", "Single Instance Mode: ")) .Font(StandardFont) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(StandardRightPadding) [ SNew(SComboButton) .Visibility(this, &SFoliageEdit::GetVisibility_SingleInstantiationPlacementMode) .IsEnabled(this, &SFoliageEdit::GetIsEnabled_SingleInstantiationPlacementMode) .OnGetMenuContent(this, &SFoliageEdit::GetSingleInstantiationModeMenuContent) .ContentPadding(2.f) .ToolTipText(LOCTEXT("SingleInstantiationPlacementModeToolTips", "Changes the placement mode when using single instance")) .ButtonContent() [ SNew(STextBlock) .Text(this, &SFoliageEdit::GetCurrentSingleInstantiationPlacementModeText) ] ] ] + SVerticalBox::Slot() .Padding(StandardPadding) .AutoHeight() [ SNew(SHorizontalBox) .Visibility(this, &SFoliageEdit::GetVisibility_Options) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(StandardPadding) [ SNew(SWrapBox) .UseAllottedSize(true) .InnerSlotPadding({6, 5}) + SWrapBox::Slot() [ SNew(SBox) .MinDesiredWidth(150.f) [ SNew(SCheckBox) .Visibility(this, &SFoliageEdit::GetVisibility_SpawnInCurrentLevelMode) .OnCheckStateChanged(this, &SFoliageEdit::OnCheckStateChanged_SpawnInCurrentLevelMode) .IsChecked(this, &SFoliageEdit::GetCheckState_SpawnInCurrentLevelMode) .ToolTipText(LOCTEXT("SpawnInCurrentLevelModeTooltips", "Whether to place foliage meshes in the current level or in the level containing the mesh being painted on.")) [ SNew(STextBlock) .Text(LOCTEXT("SpawnInCurrentLevelMode", "Place in Current Level")) .Font(StandardFont) ] ] ] ] ] // Filters + SVerticalBox::Slot() .Padding(StandardPadding) .AutoHeight() [ SNew(SHeader) .Visibility(this, &SFoliageEdit::GetVisibility_Filters) [ SNew(STextBlock) .Text(LOCTEXT("FiltersHeader", "Filters")) .Font(StandardFont) ] ] + SVerticalBox::Slot() .Padding(StandardPadding) .AutoHeight() [ SNew(SHorizontalBox) .Visibility(this, &SFoliageEdit::GetVisibility_Filters) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(StandardPadding) [ SNew(SWrapBox) .UseAllottedSize(true) .InnerSlotPadding({6, 5}) + SWrapBox::Slot() [ SNew(SBox) .MinDesiredWidth(91.f) .Visibility(this, &SFoliageEdit::GetVisibility_LandscapeFilter) [ SNew(SCheckBox) .Visibility(this, &SFoliageEdit::GetVisibility_Filters) .OnCheckStateChanged(this, &SFoliageEdit::OnCheckStateChanged_Landscape) .IsChecked(this, &SFoliageEdit::GetCheckState_Landscape) .ToolTipText(this, &SFoliageEdit::GetTooltipText_Landscape) [ SNew(STextBlock) .Text(LOCTEXT("Landscape", "Landscape")) .Font(StandardFont) ] ] ] + SWrapBox::Slot() [ SNew(SBox) .MinDesiredWidth(91.f) [ SNew(SCheckBox) .Visibility(this, &SFoliageEdit::GetVisibility_Filters) .OnCheckStateChanged(this, &SFoliageEdit::OnCheckStateChanged_StaticMesh) .IsChecked(this, &SFoliageEdit::GetCheckState_StaticMesh) .ToolTipText(this, &SFoliageEdit::GetTooltipText_StaticMesh) [ SNew(STextBlock) .Text(LOCTEXT("StaticMeshes", "Static Meshes")) .Font(StandardFont) ] ] ] + SWrapBox::Slot() [ SNew(SBox) .MinDesiredWidth(91.f) [ SNew(SCheckBox) .Visibility(this, &SFoliageEdit::GetVisibility_Filters) .OnCheckStateChanged(this, &SFoliageEdit::OnCheckStateChanged_BSP) .IsChecked(this, &SFoliageEdit::GetCheckState_BSP) .ToolTipText(this, &SFoliageEdit::GetTooltipText_BSP) [ SNew(STextBlock) .Text(LOCTEXT("BSP", "BSP")) .Font(StandardFont) ] ] ] + SWrapBox::Slot() [ SNew(SBox) .MinDesiredWidth(91.f) [ SNew(SCheckBox) .Visibility(this, &SFoliageEdit::GetVisibility_Filters) .OnCheckStateChanged(this, &SFoliageEdit::OnCheckStateChanged_Foliage) .IsChecked(this, &SFoliageEdit::GetCheckState_Foliage) .ToolTipText(this, &SFoliageEdit::GetTooltipText_Foliage) [ SNew(STextBlock) .Text(LOCTEXT("Foliage", "Foliage")) .Font(StandardFont) ] ] ] + SWrapBox::Slot() [ SNew(SBox) .MinDesiredWidth(91.f) [ SNew(SCheckBox) .Visibility(this, &SFoliageEdit::GetVisibility_Filters) .OnCheckStateChanged(this, &SFoliageEdit::OnCheckStateChanged_Translucent) .IsChecked(this, &SFoliageEdit::GetCheckState_Translucent) .ToolTipText(this, &SFoliageEdit::GetTooltipText_Translucent) [ SNew(STextBlock) .Text(LOCTEXT("Translucent", "Translucent")) .Font(StandardFont) ] ] ] ] ] ] ] // Foliage Palette + SVerticalBox::Slot() .FillHeight(1.f) .VAlign(VAlign_Fill) .Padding(0.f, 5.f, 0.f, 0.f) [ SAssignNew(FoliagePalette, SFoliagePalette) .FoliageEdMode(FoliageEditMode) ] ] ]
441 Вызывает RefreshFullList()
```

<a id="sym-1036312"></a>

## SFoliageEdit::Construct::__anon7b5fa4120102

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 239 · function

```
SFoliageEdit::Construct::__anon7b5fa4120102(ECheckBoxState NewCheckState)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [this]
239 Вызывает OnCheckStateChanged_SingleInstantiationMode(NewCheckState == ECheckBoxState::Checked ? true : false)
```

<a id="sym-1036313"></a>

## SFoliageEdit::Construct::__anon7b5fa4120202

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 240 · function

```
SFoliageEdit::Construct::__anon7b5fa4120202
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [this]
240 Возвращает SFoliageEdit::GetCheckState_SingleInstantiationMode() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036314"></a>

## SFoliageEdit::CustomizeToolBarPalette

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 446 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SFoliageEdit::CustomizeToolBarPalette(FToolBarBuilder & ToolBarBuilder)
```

AST · строки 446–597

```
458 Вызывает ToolBarBuilder.AddToolBarButton(FFoliageEditCommands::Get().SetSelect)
461 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SFoliageEdit::OnSelectAllInstances)), NAME_None, LOCTEXT("FoliageSelectAll", "All"), LOCTEXT("FoliageSelectAllTooltip", "Select All Foliage"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.SelectAll") )
470 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SFoliageEdit::OnDeselectAllInstances)), NAME_None, LOCTEXT("FoliageDeselectAll", "Deselect"), LOCTEXT("FoliageDeselectAllTooltip", "Deselect All Foliage Instances"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.DeselectAll") )
479 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SFoliageEdit::OnSelectInvalidInstances)), NAME_None, LOCTEXT("FoliageSelectInvalid", "Invalid"), LOCTEXT("FoliageSelectInvalidTooltip", "Select Invalid Foliage Instances"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.SelectInvalid") )
488 Вызывает ToolBarBuilder.AddToolBarButton(FFoliageEditCommands::Get().SetLassoSelect)
490 Вызывает ToolBarBuilder.AddSeparator()
493 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda( [this] { FoliageEditMode->OnSetPaint(); OnCheckStateChanged_SingleInstantiationMode(false); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this] { return IsPaintTool() && !IsPlaceTool() && !IsEraseTool(); }) ), NAME_None, LOCTEXT("FoliagePaint", "Paint"), LOCTEXT("FoliagePaintTooltip", "Paint the Selected Foliage"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.SetPaint"), EUserInterfaceActionType::ToggleButton )
513 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda( [this] { FoliageEditMode->OnSetReapplySettings(); OnCheckStateChanged_SingleInstantiationMode(false); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this] { return !GetCheckState_SingleInstantiationMode() && IsReapplySettingsTool(); }) ), NAME_None, LOCTEXT("FoliageReapply", "Reapply"), LOCTEXT("FoliageReapplyTooltip", "Reapply current settings to foliage instances"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.SetReapplySettings"), EUserInterfaceActionType::ToggleButton )
532 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP( FoliageEditMode, &FEdModeFoliage::OnSetPlace ), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFoliageEdit::IsPlaceTool) ), NAME_None, LOCTEXT("FoliagePlace", "Single"), LOCTEXT("FoliagePlaceTooltip", "Place a Single Instance of the Selected Foliage"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.Foliage"), EUserInterfaceActionType::ToggleButton )
546 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda( [this] { FoliageEditMode->OnSetPaintFill(); OnCheckStateChanged_SingleInstantiationMode(false); }), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFoliageEdit::IsPaintFillTool) ), NAME_None, LOCTEXT("FoliageFill", "Fill"), LOCTEXT("FoliageFillTooltip", "Fill the selected target with foliage."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.SetPaintBucket"), EUserInterfaceActionType::ToggleButton )
563 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(FoliageEditMode, &FEdModeFoliage::OnSetErase), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFoliageEdit::IsEraseTool) ), NAME_None, LOCTEXT("FoliageErase", "Erase"), LOCTEXT("FoliageEraseTooltip", "Erase the selected foliage"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.Erase"), EUserInterfaceActionType::ToggleButton )
576 Вызывает ToolBarBuilder.AddSeparator()
579 Вызывает ToolBarBuilder.AddToolBarButton( FExecuteAction::CreateLambda( [this] { FoliageEditMode->RemoveSelectedInstances(FoliageEditMode->GetWorld()); } ), NAME_None, LOCTEXT("FoliageRemove", "Remove"), LOCTEXT("FoliageRemoveTooltip", "Remove the selected foliage"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.Remove"), EUserInterfaceActionType::Button )
589 Вызывает ToolBarBuilder.AddToolBarButton( FExecuteAction::CreateSP(this, &SFoliageEdit::OnMoveSelectedInstancesToActorEditorContext), NAME_None, LOCTEXT("FoliageMoveToCurrentContext", "Move"), LOCTEXT("FoliageMoveToCurrentContextTooltip", "Move the Selected Foliage to the Current Context"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FoliageEditMode.MoveToActorEditorContext") )
```

<a id="sym-1036315"></a>

## SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120302

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 495 · function

```
SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120302
```

Лямбда AST · строки 495–498

```
495 Захват лямбды — [this]
496 Вызывает FoliageEditMode->OnSetPaint()
497 Вызывает OnCheckStateChanged_SingleInstantiationMode(false)
```

<a id="sym-1036316"></a>

## SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120402

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 500 · function

```
SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120402
```

Лямбда AST · строки 500–502

```
500 Захват лямбды — [this]
501 Возвращает IsPaintTool() && !IsPlaceTool() && !IsEraseTool()
```

<a id="sym-1036317"></a>

## SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120502

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 515 · function

```
SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120502
```

Лямбда AST · строки 515–518

```
515 Захват лямбды — [this]
516 Вызывает FoliageEditMode->OnSetReapplySettings()
517 Вызывает OnCheckStateChanged_SingleInstantiationMode(false)
```

<a id="sym-1036318"></a>

## SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120602

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 520 · function

```
SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120602
```

Лямбда AST · строки 520–522

```
520 Захват лямбды — [this]
521 Возвращает !GetCheckState_SingleInstantiationMode() && IsReapplySettingsTool()
```

<a id="sym-1036319"></a>

## SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120702

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 548 · function

```
SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120702
```

Лямбда AST · строки 548–551

```
548 Захват лямбды — [this]
549 Вызывает FoliageEditMode->OnSetPaintFill()
550 Вызывает OnCheckStateChanged_SingleInstantiationMode(false)
```

<a id="sym-1036320"></a>

## SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120802

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 580 · function

```
SFoliageEdit::CustomizeToolBarPalette::__anon7b5fa4120802
```

Лямбда AST · строки 580–580

```
580 Захват лямбды — [this]
580 Вызывает FoliageEditMode->RemoveSelectedInstances(FoliageEditMode->GetWorld())
```

<a id="sym-1036321"></a>

## SFoliageEdit::MakeFilterMenu

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 599 · function

```
TSharedRef<SWidget> SFoliageEdit::MakeFilterMenu()
```

AST · строки 599–680

```
601 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
603 Объявляет — FFoliageUISettings& UISettings = FoliageEditMode->UISettings;
605 Вызывает MenuBuilder.BeginSection("FoliagePlacementFilters")
608 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FilterLandscape", "Landscape"), LOCTEXT("FilterLandscapeTooltip", "Allow Foliage to be placed on Landscape"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { FoliageEditMode->UISettings.SetFilterLandscape( !FoliageEditMode->UISettings.GetFilterLandscape()); }), FCanExecuteAction(), FIsActionChecked::CreateRaw( &FoliageEditMode->UISettings, &FFoliageUISettings::GetFilterLandscape) ), NAME_None, EUserInterfaceActionType::ToggleButton )
622 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FilterStaticMesh", "StaticMesh"), LOCTEXT("FilterStaticMeshTooltip", "Allow Foliage to be placed on StaticMesh"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { FoliageEditMode->UISettings.SetFilterStaticMesh( !FoliageEditMode->UISettings.GetFilterStaticMesh()); }), FCanExecuteAction(), FIsActionChecked::CreateRaw( &FoliageEditMode->UISettings, &FFoliageUISettings::GetFilterStaticMesh) ), NAME_None, EUserInterfaceActionType::ToggleButton )
636 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FilterBSP", "BSP"), LOCTEXT("FilterBSPTooltip", "Allow Foliage to be placed on BSP"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { FoliageEditMode->UISettings.SetFilterBSP( !FoliageEditMode->UISettings.GetFilterBSP()); }), FCanExecuteAction(), FIsActionChecked::CreateRaw( &FoliageEditMode->UISettings, &FFoliageUISettings::GetFilterBSP) ), NAME_None, EUserInterfaceActionType::ToggleButton )
650 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FilterFoliage", "Foliage"), LOCTEXT("FilterFoliageTooltip", "Allow Foliage to be placed on Foliage"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { FoliageEditMode->UISettings.SetFilterFoliage( !FoliageEditMode->UISettings.GetFilterFoliage()); }), FCanExecuteAction(), FIsActionChecked::CreateRaw( &FoliageEditMode->UISettings, &FFoliageUISettings::GetFilterFoliage) ), NAME_None, EUserInterfaceActionType::ToggleButton )
664 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FilterTranslucent", "Translucent"), LOCTEXT("FilterTranslucentTooltip", "Allow Foliage to be placed on Translucent"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { FoliageEditMode->UISettings.SetFilterTranslucent( !FoliageEditMode->UISettings.GetFilterTranslucent()); }), FCanExecuteAction(), FIsActionChecked::CreateRaw( &FoliageEditMode->UISettings, &FFoliageUISettings::GetFilterTranslucent) ), NAME_None, EUserInterfaceActionType::ToggleButton )
677 Вызывает MenuBuilder.EndSection()
679 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1036322"></a>

## SFoliageEdit::MakeFilterMenu::__anon7b5fa4120902

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 613 · function

```
SFoliageEdit::MakeFilterMenu::__anon7b5fa4120902
```

Лямбда AST · строки 613–613

```
613 Захват лямбды — [this]
613 Вызывает FoliageEditMode->UISettings.SetFilterLandscape( !FoliageEditMode->UISettings.GetFilterLandscape())
```

<a id="sym-1036323"></a>

## SFoliageEdit::MakeFilterMenu::__anon7b5fa4120a02

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 627 · function

```
SFoliageEdit::MakeFilterMenu::__anon7b5fa4120a02
```

Лямбда AST · строки 627–627

```
627 Захват лямбды — [this]
627 Вызывает FoliageEditMode->UISettings.SetFilterStaticMesh( !FoliageEditMode->UISettings.GetFilterStaticMesh())
```

<a id="sym-1036324"></a>

## SFoliageEdit::MakeFilterMenu::__anon7b5fa4120b02

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 641 · function

```
SFoliageEdit::MakeFilterMenu::__anon7b5fa4120b02
```

Лямбда AST · строки 641–641

```
641 Захват лямбды — [this]
641 Вызывает FoliageEditMode->UISettings.SetFilterBSP( !FoliageEditMode->UISettings.GetFilterBSP())
```

<a id="sym-1036325"></a>

## SFoliageEdit::MakeFilterMenu::__anon7b5fa4120c02

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 655 · function

```
SFoliageEdit::MakeFilterMenu::__anon7b5fa4120c02
```

Лямбда AST · строки 655–655

```
655 Захват лямбды — [this]
655 Вызывает FoliageEditMode->UISettings.SetFilterFoliage( !FoliageEditMode->UISettings.GetFilterFoliage())
```

<a id="sym-1036326"></a>

## SFoliageEdit::MakeFilterMenu::__anon7b5fa4120d02

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 669 · function

```
SFoliageEdit::MakeFilterMenu::__anon7b5fa4120d02
```

Лямбда AST · строки 669–669

```
669 Захват лямбды — [this]
669 Вызывает FoliageEditMode->UISettings.SetFilterTranslucent( !FoliageEditMode->UISettings.GetFilterTranslucent())
```

<a id="sym-1036327"></a>

## SFoliageEdit::MakeSettingsMenu

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 682 · function

```
TSharedRef<SWidget> SFoliageEdit::MakeSettingsMenu()
```

AST · строки 682–702

```
684 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
686 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SettingsCurrentLevel", "Place In Current Level"), LOCTEXT("SettingsCurrentLevelTooltip", "Allow Foliage to be placed on Translucent"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { FoliageEditMode->UISettings.SetSpawnInCurrentLevelMode( !FoliageEditMode->UISettings.GetIsInSpawnInCurrentLevelMode() ); }), FCanExecuteAction(), FIsActionChecked::CreateRaw( &FoliageEditMode->UISettings, &FFoliageUISettings::GetIsInSpawnInCurrentLevelMode) ), NAME_None, EUserInterfaceActionType::ToggleButton )
701 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1036328"></a>

## SFoliageEdit::MakeSettingsMenu::__anon7b5fa4120e02

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 691 · function

```
SFoliageEdit::MakeSettingsMenu::__anon7b5fa4120e02
```

Лямбда AST · строки 691–693

```
691 Захват лямбды — [this]
692 Вызывает FoliageEditMode->UISettings.SetSpawnInCurrentLevelMode( !FoliageEditMode->UISettings.GetIsInSpawnInCurrentLevelMode() )
```

<a id="sym-1036329"></a>

## SFoliageEdit::RefreshFullList

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 704 · function

```
void SFoliageEdit::RefreshFullList()
```

Передаёт управление FoliagePalette->UpdatePalette с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает FoliagePalette->UpdatePalette(true)
```

<a id="sym-1036330"></a>

## SFoliageEdit::NotifyFoliageTypeMeshChanged

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 709 · function

```
void SFoliageEdit::NotifyFoliageTypeMeshChanged(UFoliageType * FoliageType)
```

Передаёт управление FoliagePalette->UpdateThumbnailForType с аргументами FoliageType. Сам вызов записан как отдельная инструкция.

AST · строки 709–712

```
711 Вызывает FoliagePalette->UpdateThumbnailForType(FoliageType)
```

<a id="sym-1036331"></a>

## SFoliageEdit::ReflectSelectionInPalette

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 714 · function

```
void SFoliageEdit::ReflectSelectionInPalette()
```

Передаёт управление FoliagePalette->ReflectSelectionInPalette без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 714–717

```
716 Вызывает FoliagePalette->ReflectSelectionInPalette()
```

<a id="sym-1036332"></a>

## SFoliageEdit::IsFoliageEditorEnabled

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 719 · function

```
bool SFoliageEdit::IsFoliageEditorEnabled() const
```

AST · строки 719–724

```
721 Вызывает ErrorText->SetError(GetFoliageEditorErrorText())
723 Возвращает FoliageEditMode->IsEditingEnabled()
```

<a id="sym-1036333"></a>

## SFoliageEdit::GetFoliageEditorErrorText

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 726 · function

```
FText SFoliageEdit::GetFoliageEditorErrorText() const
```

AST · строки 726–739

```
728 Объявляет — EFoliageEditingState EditState = FoliageEditMode->GetEditingState();
730 Выбор ветви — switch (EditState)
732   Ветка EFoliageEditingState::SIEWorld
732     Возвращает LOCTEXT("IsSimulatingError_edit", "Can't edit foliage while simulating!")
733   Ветка EFoliageEditingState::PIEWorld
733     Возвращает LOCTEXT("IsPIEError_edit", "Can't edit foliage in PIE!")
734   Ветка EFoliageEditingState::Enabled
734     Возвращает FText::GetEmpty()
735   Ветка default
735     Вызывает checkNoEntry()
738 Возвращает FText::GetEmpty()
```

<a id="sym-1036334"></a>

## SFoliageEdit::BuildToolBar

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 741 · function

```
TSharedRef<SWidget> SFoliageEdit::BuildToolBar()
```

AST · строки 741–772

```
743 Объявляет — FVerticalToolBarBuilder Toolbar(FoliageEditMode->UICommandList, FMultiBoxCustomization::None);
744 Вызывает Toolbar.SetLabelVisibility(EVisibility::Collapsed)
745 Вызывает Toolbar.SetStyle(&FAppStyle::Get(), "FoliageEditToolbar")
747 Вызывает Toolbar.AddToolBarButton(FFoliageEditCommands::Get().SetPaint)
748 Вызывает Toolbar.AddToolBarButton(FFoliageEditCommands::Get().SetReapplySettings)
749 Вызывает Toolbar.AddToolBarButton(FFoliageEditCommands::Get().SetSelect)
750 Вызывает Toolbar.AddToolBarButton(FFoliageEditCommands::Get().SetLassoSelect)
751 Вызывает Toolbar.AddToolBarButton(FFoliageEditCommands::Get().SetPaintBucket)
754 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .HAlign(HAlign_Center) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) [ Toolbar.MakeWidget() ] ] ]
```

<a id="sym-1036335"></a>

## SFoliageEdit::IsPaintTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 774 · function

```
bool SFoliageEdit::IsPaintTool() const
```

Возвращает результат FoliageEditMode->UISettings.GetPaintToolSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает FoliageEditMode->UISettings.GetPaintToolSelected()
```

<a id="sym-1036336"></a>

## SFoliageEdit::IsReapplySettingsTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 779 · function

```
bool SFoliageEdit::IsReapplySettingsTool() const
```

Возвращает результат FoliageEditMode->UISettings.GetReapplyToolSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает FoliageEditMode->UISettings.GetReapplyToolSelected()
```

<a id="sym-1036337"></a>

## SFoliageEdit::IsSelectTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 784 · function

```
bool SFoliageEdit::IsSelectTool() const
```

Возвращает результат FoliageEditMode->UISettings.GetSelectToolSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает FoliageEditMode->UISettings.GetSelectToolSelected()
```

<a id="sym-1036338"></a>

## SFoliageEdit::IsLassoSelectTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 789 · function

```
bool SFoliageEdit::IsLassoSelectTool() const
```

Возвращает результат FoliageEditMode->UISettings.GetLassoSelectToolSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–792

```
791 Возвращает FoliageEditMode->UISettings.GetLassoSelectToolSelected()
```

<a id="sym-1036339"></a>

## SFoliageEdit::IsPaintFillTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 794 · function

```
bool SFoliageEdit::IsPaintFillTool() const
```

Возвращает результат FoliageEditMode->UISettings.GetPaintBucketToolSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает FoliageEditMode->UISettings.GetPaintBucketToolSelected()
```

<a id="sym-1036340"></a>

## SFoliageEdit::IsPlaceTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 799 · function

```
bool SFoliageEdit::IsPlaceTool() const
```

AST · строки 799–802

```
801 Возвращает IsPaintTool() && FoliageEditMode->UISettings.IsInAnySingleInstantiationMode()
```

<a id="sym-1036341"></a>

## SFoliageEdit::IsEraseTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 804 · function

```
bool SFoliageEdit::IsEraseTool() const
```

AST · строки 804–807

```
806 Возвращает IsPaintTool() && FoliageEditMode->UISettings.IsInAnyEraseMode()
```

<a id="sym-1036342"></a>

## SFoliageEdit::GetActiveToolName

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 809 · function

```
FText SFoliageEdit::GetActiveToolName() const
```

AST · строки 809–842

```
811 Объявляет — FText OutText;
812 Если (IsEraseTool())
814   Записывает в OutText значение LOCTEXT("FoliageToolName_Erase", "Erase")
816 Иначе
816   Если (IsPlaceTool())
818     Записывает в OutText значение LOCTEXT("FoliageToolName_Place", "Place Single Instances")
820   Иначе
820     Если (IsPaintTool())
822       Записывает в OutText значение LOCTEXT("FoliageToolName_Paint", "Paint")
824     Иначе
824       Если (IsReapplySettingsTool())
826         Записывает в OutText значение LOCTEXT("FoliageToolName_Reapply", "Reapply")
828       Иначе
828         Если (IsSelectTool())
830           Записывает в OutText значение LOCTEXT("FoliageToolName_Select", "Select")
832         Иначе
832           Если (IsLassoSelectTool())
834             Записывает в OutText значение LOCTEXT("FoliageToolName_LassoSelect", "Lasso Select")
836           Иначе
836             Если (IsPaintFillTool())
838               Записывает в OutText значение LOCTEXT("FoliageToolName_Fill", "Fill")
841 Возвращает OutText
```

<a id="sym-1036343"></a>

## SFoliageEdit::GetActiveToolMessage

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 844 · function

```
FText SFoliageEdit::GetActiveToolMessage() const
```

AST · строки 844–876

```
846 Объявляет — FText OutText;
847 Если (IsEraseTool())
849   Записывает в OutText значение LOCTEXT("FoliageToolMessage_Erase", "Click and drag in the viewport to reduce foliage down to the Erase Density Setting.")
851 Иначе
851   Если (IsPlaceTool())
853     Записывает в OutText значение LOCTEXT("foliagetoolmessage_place", "Place single instances of the selected Foliage in your level.  Be sure to add foliage to your palette and ensure they are active using the checkbox on the foliage thumbnail.  Use the dropdown next to the place tool to choose between cycling placement of individual instances or placing clumps containing one of each selected instance.")
855   Иначе
855     Если (IsPaintTool())
857       Записывает в OutText значение LOCTEXT("foliagetoolmessage_paint", "Click and drag directly in the viewport to paint selected foliage in your level. Be sure to add foliage to your Mesh List and ensure they are selected using the checkbox on the foliage thumbnail.")
859     Иначе
859       Если (IsReapplySettingsTool())
861         Записывает в OutText значение LOCTEXT("FoliageToolMessage_Reapply", "Click and drag directly on Foliage already placed in the world to selectively change certain parameters for Foliage meshes. When you paint over Foliage meshes with the Reapply tool active, the Foliage meshes that are selected in the Mesh List will be updated to reflect the changes made in the Reapply tool.")
863       Иначе
863         Если (IsSelectTool())
865           Записывает в OutText значение LOCTEXT("FoliageToolMessage_Select", "Click to select individual instances of foliage.  Use the Viewport Gizmo to adjust foliage positions.")
867         Иначе
867           Если (IsLassoSelectTool())
869             Записывает в OutText значение LOCTEXT("FoliageToolMessage_LassoSelect", "Select multiple Foliage meshes simultaneously.  Use the Filter settings to control the selection of Foliage meshes that are placed on certain object types.  Once you have a selection, you can switch to the regular Select tool and do things like duplicate, move or remove Foliage meshes.")
871           Иначе
871             Если (IsPaintFillTool())
873               Записывает в OutText значение LOCTEXT("FoliageToolMessage_Fill", "Click to cover objects with foliage.  You can filter what types of objects to populate using Filter in the Toolbar.")
875 Возвращает OutText
```

<a id="sym-1036344"></a>

## SFoliageEdit::GetVisibility_DataLayer

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 878 · function

```
EVisibility SFoliageEdit::GetVisibility_DataLayer() const
```

AST · строки 878–885

```
880 Если (UWorld::IsPartitionedWorld(FoliageEditMode->GetWorld()) && (IsPaintTool() || IsPlaceTool() || IsReapplySettingsTool() || IsPaintFillTool()))
882   Возвращает EVisibility::Visible
884 Возвращает EVisibility::Collapsed
```

<a id="sym-1036345"></a>

## SFoliageEdit::SetRadius

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 887 · function

```
void SFoliageEdit::SetRadius(float InRadius)
```

Передаёт управление FoliageEditMode->UISettings.SetRadius с аргументами InRadius. Сам вызов записан как отдельная инструкция.

AST · строки 887–890

```
889 Вызывает FoliageEditMode->UISettings.SetRadius(InRadius)
```

<a id="sym-1036346"></a>

## SFoliageEdit::GetRadius

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 892 · function

```
TOptional<float> SFoliageEdit::GetRadius() const
```

Возвращает результат FoliageEditMode->UISettings.GetRadius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–895

```
894 Возвращает FoliageEditMode->UISettings.GetRadius()
```

<a id="sym-1036347"></a>

## SFoliageEdit::IsEnabled_BrushSize

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 897 · function

```
bool SFoliageEdit::IsEnabled_BrushSize() const
```

AST · строки 897–900

```
899 Возвращает IsLassoSelectTool() || !FoliageEditMode->UISettings.IsInAnySingleInstantiationMode()
```

<a id="sym-1036348"></a>

## SFoliageEdit::SetPaintDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 902 · function

```
void SFoliageEdit::SetPaintDensity(float InDensity)
```

Передаёт управление FoliageEditMode->UISettings.SetPaintDensity с аргументами InDensity. Сам вызов записан как отдельная инструкция.

AST · строки 902–905

```
904 Вызывает FoliageEditMode->UISettings.SetPaintDensity(InDensity)
```

<a id="sym-1036349"></a>

## SFoliageEdit::GetPaintDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 907 · function

```
TOptional<float> SFoliageEdit::GetPaintDensity() const
```

Возвращает результат FoliageEditMode->UISettings.GetPaintDensity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 907–910

```
909 Возвращает FoliageEditMode->UISettings.GetPaintDensity()
```

<a id="sym-1036350"></a>

## SFoliageEdit::IsEnabled_PaintDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 912 · function

```
bool SFoliageEdit::IsEnabled_PaintDensity() const
```

AST · строки 912–915

```
914 Возвращает !IsLassoSelectTool() && !FoliageEditMode->UISettings.IsInAnySingleInstantiationMode()
```

<a id="sym-1036351"></a>

## SFoliageEdit::SetEraseDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 917 · function

```
void SFoliageEdit::SetEraseDensity(float InDensity)
```

Передаёт управление FoliageEditMode->UISettings.SetUnpaintDensity с аргументами InDensity. Сам вызов записан как отдельная инструкция.

AST · строки 917–920

```
919 Вызывает FoliageEditMode->UISettings.SetUnpaintDensity(InDensity)
```

<a id="sym-1036352"></a>

## SFoliageEdit::GetEraseDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 922 · function

```
TOptional<float> SFoliageEdit::GetEraseDensity() const
```

Возвращает результат FoliageEditMode->UISettings.GetUnpaintDensity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–925

```
924 Возвращает FoliageEditMode->UISettings.GetUnpaintDensity()
```

<a id="sym-1036353"></a>

## SFoliageEdit::IsEnabled_EraseDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 927 · function

```
bool SFoliageEdit::IsEnabled_EraseDensity() const
```

AST · строки 927–930

```
929 Возвращает !IsLassoSelectTool() && !FoliageEditMode->UISettings.IsInAnySingleInstantiationMode()
```

<a id="sym-1036354"></a>

## SFoliageEdit::GetVisibility_SelectionOptions

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 932 · function

```
EVisibility SFoliageEdit::GetVisibility_SelectionOptions() const
```

AST · строки 932–935

```
934 Возвращает IsSelectTool() || IsLassoSelectTool() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1036355"></a>

## SFoliageEdit::ExecuteOnAllCurrentLevelFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 937 · function

```
void SFoliageEdit::ExecuteOnAllCurrentLevelFoliageTypes(TFunctionRef<void (const TArray<const UFoliageType * > &)> ExecuteFunc)
```

AST · строки 937–952

```
939 Объявляет — TArray<FFoliageMeshUIInfoPtr>& FoliageUIList = FoliageEditMode->GetFoliageMeshList();
940 Объявляет — TArray<const UFoliageType*> FoliageTypes;
941 Вызывает FoliageTypes.Reserve(FoliageUIList.Num())
943 Перебор — for (FFoliageMeshUIInfoPtr& TypeInfo : FoliageUIList)
945   Если (TypeInfo->InstanceCountCurrentLevel > 0)
947     Вызывает FoliageTypes.Add(TypeInfo->Settings)
951 Вызывает ExecuteFunc(FoliageTypes)
```

<a id="sym-1036356"></a>

## SFoliageEdit::OnSelectAllInstances

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 954 · function

```
void SFoliageEdit::OnSelectAllInstances()
```

AST · строки 954–960

```
956 Вызывает ExecuteOnAllCurrentLevelFoliageTypes([&](const TArray<const UFoliageType*>& FoliageTypes) { FoliageEditMode->SelectInstances(FoliageTypes, true); })
```

<a id="sym-1036357"></a>

## SFoliageEdit::OnSelectAllInstances::__anon7b5fa4120f02

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 957 · function

```
SFoliageEdit::OnSelectAllInstances::__anon7b5fa4120f02(const TArray<const UFoliageType*>& FoliageTypes)
```

Лямбда AST · строки 957–959

```
956 Захват лямбды — [&]
958 Вызывает FoliageEditMode->SelectInstances(FoliageTypes, true)
```

<a id="sym-1036358"></a>

## SFoliageEdit::OnSelectInvalidInstances

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 962 · function

```
void SFoliageEdit::OnSelectInvalidInstances()
```

AST · строки 962–969

```
964 Вызывает ExecuteOnAllCurrentLevelFoliageTypes([&](const TArray<const UFoliageType*>& FoliageTypes) { FoliageEditMode->SelectInstances(FoliageTypes, false); FoliageEditMode->SelectInvalidInstances(FoliageTypes); })
```

<a id="sym-1036359"></a>

## SFoliageEdit::OnSelectInvalidInstances::__anon7b5fa4121002

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 965 · function

```
SFoliageEdit::OnSelectInvalidInstances::__anon7b5fa4121002(const TArray<const UFoliageType*>& FoliageTypes)
```

Лямбда AST · строки 965–968

```
964 Захват лямбды — [&]
966 Вызывает FoliageEditMode->SelectInstances(FoliageTypes, false)
967 Вызывает FoliageEditMode->SelectInvalidInstances(FoliageTypes)
```

<a id="sym-1036360"></a>

## SFoliageEdit::OnDeselectAllInstances

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 971 · function

```
void SFoliageEdit::OnDeselectAllInstances()
```

AST · строки 971–977

```
973 Вызывает ExecuteOnAllCurrentLevelFoliageTypes([&](const TArray<const UFoliageType*>& FoliageTypes) { FoliageEditMode->SelectInstances(FoliageTypes, false); })
```

<a id="sym-1036361"></a>

## SFoliageEdit::OnDeselectAllInstances::__anon7b5fa4121102

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 974 · function

```
SFoliageEdit::OnDeselectAllInstances::__anon7b5fa4121102(const TArray<const UFoliageType*>& FoliageTypes)
```

Лямбда AST · строки 974–976

```
973 Захват лямбды — [&]
975 Вызывает FoliageEditMode->SelectInstances(FoliageTypes, false)
```

<a id="sym-1036362"></a>

## SFoliageEdit::OnMoveSelectedInstancesToActorEditorContext

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 979 · function

```
void SFoliageEdit::OnMoveSelectedInstancesToActorEditorContext()
```

AST · строки 979–995

```
981 Если (UWorld* World = FoliageEditMode->GetWorld())
983   Если (!World->IsPartitionedWorld())
985     Если (ULevel* CurrentLevel = World->GetCurrentLevel())
987       Вызывает FoliageEditMode->MoveSelectedFoliageToLevel(CurrentLevel)
990   Иначе
992     Вызывает FoliageEditMode->MoveSelectedFoliageToActorEditorContext()
```

<a id="sym-1036363"></a>

## SFoliageEdit::GetFilterText

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 997 · function

```
FText SFoliageEdit::GetFilterText() const
```

AST · строки 997–1014

```
999 Объявляет — FText TooltipText;
1000 Если (IsPaintTool() || IsPaintFillTool())
1002   Записывает в TooltipText значение LOCTEXT("PlacementFilter", "Placement Filter")
1004 Иначе
1004   Если (IsReapplySettingsTool())
1006     Записывает в TooltipText значение LOCTEXT("ReapplyFilter", "Reapply Filter")
1008   Иначе
1008     Если (IsLassoSelectTool())
1010       Записывает в TooltipText значение LOCTEXT("SelectionFilter", "Selection Filter")
1013 Возвращает TooltipText
```

<a id="sym-1036364"></a>

## SFoliageEdit::OnCheckStateChanged_Landscape

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1016 · function

```
void SFoliageEdit::OnCheckStateChanged_Landscape(ECheckBoxState InState)
```

Передаёт управление FoliageEditMode->UISettings.SetFilterLandscape с аргументами InState == ECheckBoxState::Checked ? true : false. Сам вызов записан как отдельная инструкция.

AST · строки 1016–1019

```
1018 Вызывает FoliageEditMode->UISettings.SetFilterLandscape(InState == ECheckBoxState::Checked ? true : false)
```

<a id="sym-1036365"></a>

## SFoliageEdit::GetCheckState_Landscape

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1021 · function

```
ECheckBoxState SFoliageEdit::GetCheckState_Landscape() const
```

AST · строки 1021–1024

```
1023 Возвращает FoliageEditMode->UISettings.GetFilterLandscape() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036366"></a>

## SFoliageEdit::OnCheckStateChanged_SingleInstantiationMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1026 · function

```
void SFoliageEdit::OnCheckStateChanged_SingleInstantiationMode(bool InState)
```

Передаёт управление FoliageEditMode->UISettings.SetIsInSingleInstantiationMode с аргументами InState. Сам вызов записан как отдельная инструкция.

AST · строки 1026–1029

```
1028 Вызывает FoliageEditMode->UISettings.SetIsInSingleInstantiationMode(InState)
```

<a id="sym-1036367"></a>

## SFoliageEdit::GetCheckState_SingleInstantiationMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1031 · function

```
bool SFoliageEdit::GetCheckState_SingleInstantiationMode() const
```

AST · строки 1031–1034

```
1033 Возвращает FoliageEditMode->UISettings.GetIsInSingleInstantiationMode() || FoliageEditMode->UISettings.GetIsInQuickSingleInstantiationMode()
```

<a id="sym-1036368"></a>

## SFoliageEdit::OnCheckStateChanged_SpawnInCurrentLevelMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1036 · function

```
void SFoliageEdit::OnCheckStateChanged_SpawnInCurrentLevelMode(ECheckBoxState InState)
```

Передаёт управление FoliageEditMode->UISettings.SetSpawnInCurrentLevelMode с аргументами InState == ECheckBoxState::Checked ? true : false. Сам вызов записан как отдельная инструкция.

AST · строки 1036–1039

```
1038 Вызывает FoliageEditMode->UISettings.SetSpawnInCurrentLevelMode(InState == ECheckBoxState::Checked ? true : false)
```

<a id="sym-1036369"></a>

## SFoliageEdit::GetCheckState_SpawnInCurrentLevelMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1041 · function

```
ECheckBoxState SFoliageEdit::GetCheckState_SpawnInCurrentLevelMode() const
```

AST · строки 1041–1044

```
1043 Возвращает FoliageEditMode->UISettings.GetIsInSpawnInCurrentLevelMode() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036370"></a>

## SFoliageEdit::GetTooltipText_Landscape

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1046 · function

```
FText SFoliageEdit::GetTooltipText_Landscape() const
```

AST · строки 1046–1063

```
1048 Объявляет — FText TooltipText;
1049 Если (IsPaintTool() || IsPaintFillTool())
1051   Записывает в TooltipText значение LOCTEXT("FilterLandscapeTooltip_Placement", "Place foliage on landscapes")
1053 Иначе
1053   Если (IsReapplySettingsTool())
1055     Записывает в TooltipText значение LOCTEXT("FilterLandscapeTooltip_Reapply", "Reapply to instances on landscapes")
1057   Иначе
1057     Если (IsLassoSelectTool())
1059       Записывает в TooltipText значение LOCTEXT("FilterLandscapeTooltip_Select", "Select instances on landscapes")
1062 Возвращает TooltipText
```

<a id="sym-1036371"></a>

## SFoliageEdit::OnCheckStateChanged_StaticMesh

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1065 · function

```
void SFoliageEdit::OnCheckStateChanged_StaticMesh(ECheckBoxState InState)
```

Передаёт управление FoliageEditMode->UISettings.SetFilterStaticMesh с аргументами InState == ECheckBoxState::Checked ? true : false. Сам вызов записан как отдельная инструкция.

AST · строки 1065–1068

```
1067 Вызывает FoliageEditMode->UISettings.SetFilterStaticMesh(InState == ECheckBoxState::Checked ? true : false)
```

<a id="sym-1036372"></a>

## SFoliageEdit::GetCheckState_StaticMesh

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1070 · function

```
ECheckBoxState SFoliageEdit::GetCheckState_StaticMesh() const
```

AST · строки 1070–1073

```
1072 Возвращает FoliageEditMode->UISettings.GetFilterStaticMesh() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036373"></a>

## SFoliageEdit::GetTooltipText_StaticMesh

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1075 · function

```
FText SFoliageEdit::GetTooltipText_StaticMesh() const
```

AST · строки 1075–1092

```
1077 Объявляет — FText TooltipText;
1078 Если (IsPaintTool() || IsPaintFillTool())
1080   Записывает в TooltipText значение LOCTEXT("FilterStaticMeshTooltip_Placement", "Place foliage on static meshes")
1082 Иначе
1082   Если (IsReapplySettingsTool())
1084     Записывает в TooltipText значение LOCTEXT("FilterStaticMeshTooltip_Reapply", "Reapply to instances on static meshes")
1086   Иначе
1086     Если (IsLassoSelectTool())
1088       Записывает в TooltipText значение LOCTEXT("FilterStaticMeshTooltip_Select", "Select instances on static meshes")
1091 Возвращает TooltipText
```

<a id="sym-1036374"></a>

## SFoliageEdit::OnCheckStateChanged_BSP

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1094 · function

```
void SFoliageEdit::OnCheckStateChanged_BSP(ECheckBoxState InState)
```

Передаёт управление FoliageEditMode->UISettings.SetFilterBSP с аргументами InState == ECheckBoxState::Checked ? true : false. Сам вызов записан как отдельная инструкция.

AST · строки 1094–1097

```
1096 Вызывает FoliageEditMode->UISettings.SetFilterBSP(InState == ECheckBoxState::Checked ? true : false)
```

<a id="sym-1036375"></a>

## SFoliageEdit::GetCheckState_BSP

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1099 · function

```
ECheckBoxState SFoliageEdit::GetCheckState_BSP() const
```

AST · строки 1099–1102

```
1101 Возвращает FoliageEditMode->UISettings.GetFilterBSP() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036376"></a>

## SFoliageEdit::GetTooltipText_BSP

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1104 · function

```
FText SFoliageEdit::GetTooltipText_BSP() const
```

AST · строки 1104–1121

```
1106 Объявляет — FText TooltipText;
1107 Если (IsPaintTool() || IsPaintFillTool())
1109   Записывает в TooltipText значение LOCTEXT("FilterBSPTooltip_Placement", "Place foliage on BSP")
1111 Иначе
1111   Если (IsReapplySettingsTool())
1113     Записывает в TooltipText значение LOCTEXT("FilterBSPTooltip_Reapply", "Reapply to instances on BSP")
1115   Иначе
1115     Если (IsLassoSelectTool())
1117       Записывает в TooltipText значение LOCTEXT("FilterBSPTooltip_Select", "Select instances on BSP")
1120 Возвращает TooltipText
```

<a id="sym-1036377"></a>

## SFoliageEdit::OnCheckStateChanged_Foliage

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1123 · function

```
void SFoliageEdit::OnCheckStateChanged_Foliage(ECheckBoxState InState)
```

Передаёт управление FoliageEditMode->UISettings.SetFilterFoliage с аргументами InState == ECheckBoxState::Checked ? true : false. Сам вызов записан как отдельная инструкция.

AST · строки 1123–1126

```
1125 Вызывает FoliageEditMode->UISettings.SetFilterFoliage(InState == ECheckBoxState::Checked ? true : false)
```

<a id="sym-1036378"></a>

## SFoliageEdit::GetCheckState_Foliage

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1128 · function

```
ECheckBoxState SFoliageEdit::GetCheckState_Foliage() const
```

AST · строки 1128–1131

```
1130 Возвращает FoliageEditMode->UISettings.GetFilterFoliage() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036379"></a>

## SFoliageEdit::GetTooltipText_Foliage

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1133 · function

```
FText SFoliageEdit::GetTooltipText_Foliage() const
```

AST · строки 1133–1150

```
1135 Объявляет — FText TooltipText;
1136 Если (IsPaintTool() || IsPaintFillTool())
1138   Записывает в TooltipText значение LOCTEXT("FilterFoliageTooltip_Placement", "Place foliage on other blocking foliage geometry")
1140 Иначе
1140   Если (IsReapplySettingsTool())
1142     Записывает в TooltipText значение LOCTEXT("FilterFoliageTooltip_Reapply", "Reapply to instances on blocking foliage geometry")
1144   Иначе
1144     Если (IsLassoSelectTool())
1146       Записывает в TooltipText значение LOCTEXT("FilterFoliageTooltip_Select", "Select instances on blocking foliage geometry")
1149 Возвращает TooltipText
```

<a id="sym-1036380"></a>

## SFoliageEdit::OnCheckStateChanged_Translucent

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1152 · function

```
void SFoliageEdit::OnCheckStateChanged_Translucent(ECheckBoxState InState)
```

Передаёт управление FoliageEditMode->UISettings.SetFilterTranslucent с аргументами InState == ECheckBoxState::Checked ? true : false. Сам вызов записан как отдельная инструкция.

AST · строки 1152–1155

```
1154 Вызывает FoliageEditMode->UISettings.SetFilterTranslucent(InState == ECheckBoxState::Checked ? true : false)
```

<a id="sym-1036381"></a>

## SFoliageEdit::GetCheckState_Translucent

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1157 · function

```
ECheckBoxState SFoliageEdit::GetCheckState_Translucent() const
```

AST · строки 1157–1160

```
1159 Возвращает FoliageEditMode->UISettings.GetFilterTranslucent() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036382"></a>

## SFoliageEdit::GetTooltipText_Translucent

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1162 · function

```
FText SFoliageEdit::GetTooltipText_Translucent() const
```

AST · строки 1162–1179

```
1164 Объявляет — FText TooltipText;
1165 Если (IsPaintTool() || IsPaintFillTool())
1167   Записывает в TooltipText значение LOCTEXT("FilterTranslucentTooltip_Placement", "Place foliage on translucent geometry")
1169 Иначе
1169   Если (IsReapplySettingsTool())
1171     Записывает в TooltipText значение LOCTEXT("FilterTranslucentTooltip_Reapply", "Reapply to instances on translucent geometry")
1173   Иначе
1173     Если (IsLassoSelectTool())
1175       Записывает в TooltipText значение LOCTEXT("FilterTranslucentTooltip_Select", "Select instances on translucent geometry")
1178 Возвращает TooltipText
```

<a id="sym-1036383"></a>

## SFoliageEdit::GetVisibility_Radius

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1181 · function

```
EVisibility SFoliageEdit::GetVisibility_Radius() const
```

AST · строки 1181–1189

```
1183 Если (FoliageEditMode->UISettings.GetSelectToolSelected() || FoliageEditMode->UISettings.GetReapplyPaintBucketToolSelected() || FoliageEditMode->UISettings.GetPaintBucketToolSelected() )
1185   Возвращает EVisibility::Collapsed
1188 Возвращает EVisibility::Visible
```

<a id="sym-1036384"></a>

## SFoliageEdit::GetVisibility_PaintDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1191 · function

```
EVisibility SFoliageEdit::GetVisibility_PaintDensity() const
```

AST · строки 1191–1199

```
1193 Если (!FoliageEditMode->UISettings.GetPaintToolSelected())
1195   Возвращает EVisibility::Collapsed
1198 Возвращает EVisibility::Visible
```

<a id="sym-1036385"></a>

## SFoliageEdit::GetVisibility_EraseDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1201 · function

```
EVisibility SFoliageEdit::GetVisibility_EraseDensity() const
```

AST · строки 1201–1209

```
1203 Если (!FoliageEditMode->UISettings.GetPaintToolSelected())
1205   Возвращает EVisibility::Collapsed
1208 Возвращает EVisibility::Visible
```

<a id="sym-1036386"></a>

## SFoliageEdit::GetVisibility_Filters

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1211 · function

```
EVisibility SFoliageEdit::GetVisibility_Filters() const
```

AST · строки 1211–1219

```
1213 Если (FoliageEditMode->UISettings.GetSelectToolSelected())
1215   Возвращает EVisibility::Collapsed
1218 Возвращает EVisibility::Visible
```

<a id="sym-1036387"></a>

## SFoliageEdit::GetVisibility_LandscapeFilter

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1221 · function

```
EVisibility SFoliageEdit::GetVisibility_LandscapeFilter() const
```

AST · строки 1221–1230

```
1224 Если (FoliageEditMode->UISettings.GetPaintBucketToolSelected())
1226   Возвращает EVisibility::Collapsed
1229 Возвращает EVisibility::Visible
```

<a id="sym-1036388"></a>

## SFoliageEdit::GetVisibility_Actions

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1232 · function

```
EVisibility SFoliageEdit::GetVisibility_Actions() const
```

AST · строки 1232–1240

```
1234 Если (FoliageEditMode->UISettings.GetSelectToolSelected() || FoliageEditMode->UISettings.GetLassoSelectToolSelected())
1236   Возвращает EVisibility::Visible
1239 Возвращает EVisibility::Collapsed
```

<a id="sym-1036389"></a>

## SFoliageEdit::GetVisibility_SingleInstantiationMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1242 · function

```
EVisibility SFoliageEdit::GetVisibility_SingleInstantiationMode() const
```

AST · строки 1242–1250

```
1244 Если (FoliageEditMode->UISettings.GetPaintToolSelected() || FoliageEditMode->UISettings.GetReapplyToolSelected() || FoliageEditMode->UISettings.GetLassoSelectToolSelected())
1246   Возвращает EVisibility::Visible
1249 Возвращает EVisibility::Collapsed
```

<a id="sym-1036390"></a>

## SFoliageEdit::GetVisibility_SingleInstantiationPlacementMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1252 · function

```
EVisibility SFoliageEdit::GetVisibility_SingleInstantiationPlacementMode() const
```

AST · строки 1252–1260

```
1254 Если (FoliageEditMode->UISettings.GetPaintToolSelected())
1256   Возвращает EVisibility::Visible
1259 Возвращает EVisibility::Collapsed
```

<a id="sym-1036391"></a>

## SFoliageEdit::GetIsEnabled_SingleInstantiationPlacementMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1262 · function

```
bool SFoliageEdit::GetIsEnabled_SingleInstantiationPlacementMode() const
```

Возвращает результат FoliageEditMode->UISettings.IsInAnySingleInstantiationMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1262–1265

```
1264 Возвращает FoliageEditMode->UISettings.IsInAnySingleInstantiationMode()
```

<a id="sym-1036392"></a>

## SFoliageEdit::GetVisibility_SpawnInCurrentLevelMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1267 · function

```
EVisibility SFoliageEdit::GetVisibility_SpawnInCurrentLevelMode() const
```

AST · строки 1267–1275

```
1269 Если (FoliageEditMode->UISettings.GetPaintToolSelected())
1271   Возвращает EVisibility::Visible
1274 Возвращает EVisibility::Collapsed
```

<a id="sym-1036393"></a>

## SFoliageEdit::GetVisibility_Options

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1277 · function

```
EVisibility SFoliageEdit::GetVisibility_Options() const
```

AST · строки 1277–1285

```
1279 Если (FoliageEditMode->UISettings.GetSelectToolSelected() || FoliageEditMode->UISettings.GetPaintBucketToolSelected())
1281   Возвращает EVisibility::Collapsed
1284 Возвращает EVisibility::Visible
```

<a id="sym-1036394"></a>

## SFoliageEdit::OnSingleInstantiationPlacementModeChanged

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1287 · function

```
void SFoliageEdit::OnSingleInstantiationPlacementModeChanged(int32 InMode)
```

AST · строки 1287–1290

```
1289 Вызывает FoliageEditMode->UISettings.SetSingleInstantiationPlacementMode(EFoliageSingleInstantiationPlacementMode::Type(InMode))
```

<a id="sym-1036395"></a>

## SFoliageEdit::GetSingleInstantiationModeMenuContent

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1292 · function

```
TSharedRef<SWidget> SFoliageEdit::GetSingleInstantiationModeMenuContent()
```

AST · строки 1292–1313

```
1294 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1296 Цикл — for (int32 i = 0; i < (int32)EFoliageSingleInstantiationPlacementMode::Type::ModeCount; i++)
1298   Вызывает MenuBuilder.AddMenuEntry( GetSingleInstantiationPlacementModeText(EFoliageSingleInstantiationPlacementMode::Type(i)), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFoliageEdit::OnSingleInstantiationPlacementModeChanged, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i] { return FoliageEditMode->UISettings.GetSingleInstantiationPlacementMode() == EFoliageSingleInstantiationPlacementMode::Type(i); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1312 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1036396"></a>

## SFoliageEdit::GetSingleInstantiationModeMenuContent::__anon7b5fa4121202

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1305 · function

```
SFoliageEdit::GetSingleInstantiationModeMenuContent::__anon7b5fa4121202
```

Лямбда AST · строки 1305–1305

```
1305 Захват лямбды — [this, i]
1305 Возвращает FoliageEditMode->UISettings.GetSingleInstantiationPlacementMode() == EFoliageSingleInstantiationPlacementMode::Type(i)
```

<a id="sym-1036397"></a>

## SFoliageEdit::GetSingleInstantiationPlacementModeText

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1315 · function

```
FText SFoliageEdit::GetSingleInstantiationPlacementModeText(EFoliageSingleInstantiationPlacementMode::Type InMode) const
```

AST · строки 1315–1326

```
1317 Выбор ветви — switch (InMode)
1319   Ветка EFoliageSingleInstantiationPlacementMode::Type::All
1320     Возвращает LOCTEXT("SingleInstantiationPlacementModeAll", "All Selected")
1321   Ветка EFoliageSingleInstantiationPlacementMode::Type::CycleThrough
1322     Возвращает LOCTEXT("SingleInstantiationPlacementModeCycleThrough", "Cycle Through Selected")
1325 Возвращает LOCTEXT("SingleInstantiationPlacementModeNone", "Invalid")
```

<a id="sym-1036398"></a>

## SFoliageEdit::GetCurrentSingleInstantiationPlacementModeText

Source/Editor/FoliageEdit/Private/SFoliageEdit.cpp, строка 1328 · function

```
FText SFoliageEdit::GetCurrentSingleInstantiationPlacementModeText() const
```

AST · строки 1328–1331

```
1330 Возвращает GetSingleInstantiationPlacementModeText(FoliageEditMode->UISettings.GetSingleInstantiationPlacementMode())
```

<a id="sym-1036399"></a>

## SFoliageEdit::SLATE_BEGIN_ARGS

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 30 · function

```
SFoliageEdit::SLATE_BEGIN_ARGS(SFoliageEdit)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1036400"></a>

## SFoliageEdit::Construct

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 35 · prototype

```
void SFoliageEdit::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
SCompoundWidget functions
```

<a id="sym-1036401"></a>

## SFoliageEdit::RefreshFullList

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 38 · prototype

```
void SFoliageEdit::RefreshFullList()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036329)

Комментарий исходника

```
Does a full refresh on the list.
```

<a id="sym-1036402"></a>

## SFoliageEdit::NotifyFoliageTypeMeshChanged

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 41 · prototype

```
void SFoliageEdit::NotifyFoliageTypeMeshChanged(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036330)

Комментарий исходника

```
Notifies the widget that the mesh assigned to a foliage type in the list has changed
```

<a id="sym-1036403"></a>

## SFoliageEdit::ReflectSelectionInPalette

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 44 · prototype

```
void SFoliageEdit::ReflectSelectionInPalette()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036331)

Комментарий исходника

```
Notifies the widget to reflect its selected foliage types based on the selected foliage instances
```

<a id="sym-1036404"></a>

## SFoliageEdit::GetFoliageEditMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 47 · function

```
class:FEdModeFoliage * SFoliageEdit::GetFoliageEditMode() const
```

AST · строки 47–47

```
47 Возвращает FoliageEditMode
```

<a id="sym-1036405"></a>

## SFoliageEdit::IsFoliageEditorEnabled

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 50 · prototype

```
bool SFoliageEdit::IsFoliageEditorEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036332)

Комментарий исходника

```
Will return the status of editing mode
```

<a id="sym-1036406"></a>

## SFoliageEdit::GetFoliageEditorErrorText

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 53 · prototype

```
FText SFoliageEdit::GetFoliageEditorErrorText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036333)

Комментарий исходника

```
Get the error message for this editing mode
```

<a id="sym-1036407"></a>

## SFoliageEdit::CustomizeToolBarPalette

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 56 · prototype

```
void SFoliageEdit::CustomizeToolBarPalette(FToolBarBuilder & ToolBarBuilder)
```

Комментарий исходника

```
Modes Panel Header Information *
```

<a id="sym-1036408"></a>

## SFoliageEdit::GetActiveToolName

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 57 · prototype

```
FText SFoliageEdit::GetActiveToolName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036342)

<a id="sym-1036409"></a>

## SFoliageEdit::GetActiveToolMessage

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 58 · prototype

```
FText SFoliageEdit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036343)

<a id="sym-1036410"></a>

## SFoliageEdit::BuildToolBar

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 63 · prototype

```
TSharedRef<SWidget> SFoliageEdit::BuildToolBar()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036334)

Комментарий исходника

```
Creates the toolbar.
```

<a id="sym-1036411"></a>

## SFoliageEdit::IsPaintTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 66 · prototype

```
bool SFoliageEdit::IsPaintTool() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036335)

Комментарий исходника

```
Checks if the tool mode is Paint.
```

<a id="sym-1036412"></a>

## SFoliageEdit::IsReapplySettingsTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 69 · prototype

```
bool SFoliageEdit::IsReapplySettingsTool() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036336)

Комментарий исходника

```
Checks if the tool mode is Reapply Settings.
```

<a id="sym-1036413"></a>

## SFoliageEdit::IsSelectTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 72 · prototype

```
bool SFoliageEdit::IsSelectTool() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036337)

Комментарий исходника

```
Checks if the tool mode is Select.
```

<a id="sym-1036414"></a>

## SFoliageEdit::IsLassoSelectTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 74 · prototype

```
bool SFoliageEdit::IsLassoSelectTool() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036338)

<a id="sym-1036415"></a>

## SFoliageEdit::IsPaintFillTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 77 · prototype

```
bool SFoliageEdit::IsPaintFillTool() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036339)

Комментарий исходника

```
Checks if the tool mode is Paint Bucket.
```

<a id="sym-1036416"></a>

## SFoliageEdit::IsEraseTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 80 · prototype

```
bool SFoliageEdit::IsEraseTool() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036341)

Комментарий исходника

```
Checks if the tool mode is Erase
```

<a id="sym-1036417"></a>

## SFoliageEdit::IsPlaceTool

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 83 · prototype

```
bool SFoliageEdit::IsPlaceTool() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036340)

Комментарий исходника

```
Checks if the tool mode is Place Single Instance
```

<a id="sym-1036418"></a>

## SFoliageEdit::SetRadius

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 88 · prototype

```
void SFoliageEdit::SetRadius(float InRadius)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036345)

Комментарий исходника

```
Sets the brush Radius for the brush.
```

<a id="sym-1036419"></a>

## SFoliageEdit::GetRadius

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 92 · prototype

```
TOptional<float> SFoliageEdit::GetRadius() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036346)

Комментарий исходника

```
TOptional<float> GetRadius() const;
```

<a id="sym-1036420"></a>

## SFoliageEdit::IsEnabled_BrushSize

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 95 · prototype

```
bool SFoliageEdit::IsEnabled_BrushSize() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036347)

Комментарий исходника

```
Checks if the brush size should appear. Dependant on the current tool being used.
```

<a id="sym-1036421"></a>

## SFoliageEdit::SetPaintDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 98 · prototype

```
void SFoliageEdit::SetPaintDensity(float InDensity)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036348)

Комментарий исходника

```
Sets the Paint Density for the brush.
```

<a id="sym-1036422"></a>

## SFoliageEdit::GetPaintDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 101 · prototype

```
TOptional<float> SFoliageEdit::GetPaintDensity() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036349)

Комментарий исходника

```
Retrieves the Paint Density for the brush.
```

<a id="sym-1036423"></a>

## SFoliageEdit::IsEnabled_PaintDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 104 · prototype

```
bool SFoliageEdit::IsEnabled_PaintDensity() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036350)

Комментарий исходника

```
Checks if the paint density should appear. Dependant on the current tool being used.
```

<a id="sym-1036424"></a>

## SFoliageEdit::SetEraseDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 107 · prototype

```
void SFoliageEdit::SetEraseDensity(float InDensity)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036351)

Комментарий исходника

```
Sets the Erase Density for the brush.
```

<a id="sym-1036425"></a>

## SFoliageEdit::GetEraseDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 110 · prototype

```
TOptional<float> SFoliageEdit::GetEraseDensity() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036352)

Комментарий исходника

```
Retrieves the Erase Density for the brush.
```

<a id="sym-1036426"></a>

## SFoliageEdit::IsEnabled_EraseDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 113 · prototype

```
bool SFoliageEdit::IsEnabled_EraseDensity() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036353)

Комментарий исходника

```
Checks if the erase density should appear. Dependant on the current tool being used.
```

<a id="sym-1036427"></a>

## SFoliageEdit::GetFilterText

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 116 · prototype

```
FText SFoliageEdit::GetFilterText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036363)

Комментарий исходника

```
Retrieves the text for the filters option
```

<a id="sym-1036428"></a>

## SFoliageEdit::MakeFilterMenu

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 119 · prototype

```
TSharedRef<SWidget> SFoliageEdit::MakeFilterMenu()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036321)

Комментарий исходника

```
Create a menu for the filter options
```

<a id="sym-1036429"></a>

## SFoliageEdit::MakeSettingsMenu

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 122 · prototype

```
TSharedRef<SWidget> SFoliageEdit::MakeSettingsMenu()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036327)

Комментарий исходника

```
Create a menu for the settings option
```

<a id="sym-1036430"></a>

## SFoliageEdit::OnCheckStateChanged_Landscape

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 125 · prototype

```
void SFoliageEdit::OnCheckStateChanged_Landscape(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036364)

Комментарий исходника

```
Sets the filter settings for if painting will occur on Landscapes.
```

<a id="sym-1036431"></a>

## SFoliageEdit::GetCheckState_Landscape

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 128 · prototype

```
ECheckBoxState SFoliageEdit::GetCheckState_Landscape() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036365)

Комментарий исходника

```
Retrieves the filter settings for painting on Landscapes.
```

<a id="sym-1036432"></a>

## SFoliageEdit::OnCheckStateChanged_SingleInstantiationMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 131 · prototype

```
void SFoliageEdit::OnCheckStateChanged_SingleInstantiationMode(bool InState)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036366)

Комментарий исходника

```
Sets the instantiation mode settings
```

<a id="sym-1036433"></a>

## SFoliageEdit::GetCheckState_SingleInstantiationMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 134 · prototype

```
bool SFoliageEdit::GetCheckState_SingleInstantiationMode() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036367)

Комментарий исходника

```
Retrieves the instantiation mode settings
```

<a id="sym-1036434"></a>

## SFoliageEdit::OnCheckStateChanged_SpawnInCurrentLevelMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 137 · prototype

```
void SFoliageEdit::OnCheckStateChanged_SpawnInCurrentLevelMode(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036368)

Комментарий исходника

```
Sets the instantiation mode settings
```

<a id="sym-1036435"></a>

## SFoliageEdit::GetCheckState_SpawnInCurrentLevelMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 140 · prototype

```
ECheckBoxState SFoliageEdit::GetCheckState_SpawnInCurrentLevelMode() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036369)

Комментарий исходника

```
Retrieves the instantiation mode settings
```

<a id="sym-1036436"></a>

## SFoliageEdit::GetTooltipText_Landscape

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 143 · prototype

```
FText SFoliageEdit::GetTooltipText_Landscape() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036370)

Комментарий исходника

```
Retrieves the tooltip text for the landscape filter
```

<a id="sym-1036437"></a>

## SFoliageEdit::OnCheckStateChanged_StaticMesh

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 146 · prototype

```
void SFoliageEdit::OnCheckStateChanged_StaticMesh(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036371)

Комментарий исходника

```
Sets the filter settings for if painting will occur on Static Meshes.
```

<a id="sym-1036438"></a>

## SFoliageEdit::GetCheckState_StaticMesh

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 149 · prototype

```
ECheckBoxState SFoliageEdit::GetCheckState_StaticMesh() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036372)

Комментарий исходника

```
Retrieves the filter settings for painting on Static Meshes.
```

<a id="sym-1036439"></a>

## SFoliageEdit::GetTooltipText_StaticMesh

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 152 · prototype

```
FText SFoliageEdit::GetTooltipText_StaticMesh() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036373)

Комментарий исходника

```
Retrieves the tooltip text for the static mesh filter
```

<a id="sym-1036440"></a>

## SFoliageEdit::OnCheckStateChanged_BSP

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 155 · prototype

```
void SFoliageEdit::OnCheckStateChanged_BSP(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036374)

Комментарий исходника

```
Sets the filter settings for if painting will occur on BSPs.
```

<a id="sym-1036441"></a>

## SFoliageEdit::GetCheckState_BSP

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 158 · prototype

```
ECheckBoxState SFoliageEdit::GetCheckState_BSP() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036375)

Комментарий исходника

```
Retrieves the filter settings for painting on BSPs.
```

<a id="sym-1036442"></a>

## SFoliageEdit::GetTooltipText_BSP

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 161 · prototype

```
FText SFoliageEdit::GetTooltipText_BSP() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036376)

Комментарий исходника

```
Retrieves the tooltip text for the BSP filter
```

<a id="sym-1036443"></a>

## SFoliageEdit::OnCheckStateChanged_Foliage

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 164 · prototype

```
void SFoliageEdit::OnCheckStateChanged_Foliage(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036377)

Комментарий исходника

```
Sets the filter settings for if painting will occur on foliage meshes.
```

<a id="sym-1036444"></a>

## SFoliageEdit::GetCheckState_Foliage

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 167 · prototype

```
ECheckBoxState SFoliageEdit::GetCheckState_Foliage() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036378)

Комментарий исходника

```
Retrieves the filter settings for painting on foliage meshes.
```

<a id="sym-1036445"></a>

## SFoliageEdit::GetTooltipText_Foliage

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 170 · prototype

```
FText SFoliageEdit::GetTooltipText_Foliage() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036379)

Комментарий исходника

```
Retrieves the tooltip text for the foliage meshes filter
```

<a id="sym-1036446"></a>

## SFoliageEdit::OnCheckStateChanged_Translucent

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 173 · prototype

```
void SFoliageEdit::OnCheckStateChanged_Translucent(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036380)

Комментарий исходника

```
Sets the filter settings for if painting will occur on translucent meshes.
```

<a id="sym-1036447"></a>

## SFoliageEdit::GetCheckState_Translucent

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 176 · prototype

```
ECheckBoxState SFoliageEdit::GetCheckState_Translucent() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036381)

Комментарий исходника

```
Retrieves the filter settings for painting on translucent meshes.
```

<a id="sym-1036448"></a>

## SFoliageEdit::GetTooltipText_Translucent

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 179 · prototype

```
FText SFoliageEdit::GetTooltipText_Translucent() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036382)

Комментарий исходника

```
Retrieves the tooltip text for the translucent filter
```

<a id="sym-1036449"></a>

## SFoliageEdit::GetVisibility_DataLayer

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 182 · prototype

```
EVisibility SFoliageEdit::GetVisibility_DataLayer() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036344)

Комментарий исходника

```
Checks if the Data Layer should appear.
```

<a id="sym-1036450"></a>

## SFoliageEdit::GetVisibility_Radius

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 185 · prototype

```
EVisibility SFoliageEdit::GetVisibility_Radius() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036383)

Комментарий исходника

```
Checks if the radius spinbox should appear. Dependant on the current tool being used.
```

<a id="sym-1036451"></a>

## SFoliageEdit::GetVisibility_PaintDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 188 · prototype

```
EVisibility SFoliageEdit::GetVisibility_PaintDensity() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036384)

Комментарий исходника

```
Checks if the paint density spinbox should appear. Dependant on the current tool being used.
```

<a id="sym-1036452"></a>

## SFoliageEdit::GetVisibility_EraseDensity

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 191 · prototype

```
EVisibility SFoliageEdit::GetVisibility_EraseDensity() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036385)

Комментарий исходника

```
Checks if the erase density spinbox should appear. Dependant on the current tool being used.
```

<a id="sym-1036453"></a>

## SFoliageEdit::GetVisibility_Filters

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 194 · prototype

```
EVisibility SFoliageEdit::GetVisibility_Filters() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036386)

Комментарий исходника

```
Checks if the filters should appear. Dependant on the current tool being used.
```

<a id="sym-1036454"></a>

## SFoliageEdit::GetVisibility_LandscapeFilter

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 197 · prototype

```
EVisibility SFoliageEdit::GetVisibility_LandscapeFilter() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036387)

Комментарий исходника

```
Checks if the Landscape filter should appear. Hidden for the Fill tool as it's not supported there.
```

<a id="sym-1036455"></a>

## SFoliageEdit::GetVisibility_Actions

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 200 · prototype

```
EVisibility SFoliageEdit::GetVisibility_Actions() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036388)

Комментарий исходника

```
Checks if the actions should appear. Dependant on the current tool being used.
```

<a id="sym-1036456"></a>

## SFoliageEdit::GetVisibility_EmptyList

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 203 · prototype

```
EVisibility SFoliageEdit::GetVisibility_EmptyList() const
```

Комментарий исходника

```
Checks if the text in the empty list overlay should appear. If the list is has items but the the drag and drop override is true, it will return EVisibility::Visible.
```

<a id="sym-1036457"></a>

## SFoliageEdit::GetVisibility_SelectionOptions

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 206 · prototype

```
EVisibility SFoliageEdit::GetVisibility_SelectionOptions() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036354)

Комментарий исходника

```
@return Whether selecting instances is currently possible
```

<a id="sym-1036458"></a>

## SFoliageEdit::GetVisibility_Options

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 209 · prototype

```
EVisibility SFoliageEdit::GetVisibility_Options() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036393)

Комментарий исходника

```
Checks if the Options section should be displayed. Dependant on the current tool being used.
```

<a id="sym-1036459"></a>

## SFoliageEdit::GetVisibility_SingleInstantiationMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 212 · prototype

```
EVisibility SFoliageEdit::GetVisibility_SingleInstantiationMode() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036389)

Комментарий исходника

```
Checks if the SingleInstantiationMode checkbox should appear. Dependant on the current tool being used.
```

<a id="sym-1036460"></a>

## SFoliageEdit::GetVisibility_SingleInstantiationPlacementMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 215 · prototype

```
EVisibility SFoliageEdit::GetVisibility_SingleInstantiationPlacementMode() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036390)

Комментарий исходника

```
Checks if the SingleInstantiationPlacement mode combobutton should appear. Dependant on the current tool being used.
```

<a id="sym-1036461"></a>

## SFoliageEdit::GetIsEnabled_SingleInstantiationPlacementMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 218 · prototype

```
bool SFoliageEdit::GetIsEnabled_SingleInstantiationPlacementMode() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036391)

Комментарий исходника

```
Checks if the SingleInstantiationPlacement mode combobutton should be enabled. Dependant on if single instantiation mode is enabled.
```

<a id="sym-1036462"></a>

## SFoliageEdit::GetVisibility_SpawnInCurrentLevelMode

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 221 · prototype

```
EVisibility SFoliageEdit::GetVisibility_SpawnInCurrentLevelMode() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036392)

Комментарий исходника

```
Checks if the SpawnInCurrentLevelMode checkbox should appear. Dependant on the current tool being used.
```

<a id="sym-1036463"></a>

## SFoliageEdit::OnSingleInstantiationPlacementModeChanged

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 224 · prototype

```
void SFoliageEdit::OnSingleInstantiationPlacementModeChanged(int32 InMode)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036394)

Комментарий исходника

```
Sets the single instantiation placement mode
```

<a id="sym-1036464"></a>

## SFoliageEdit::GetSingleInstantiationPlacementModeText

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 227 · prototype

```
FText SFoliageEdit::GetSingleInstantiationPlacementModeText(EFoliageSingleInstantiationPlacementMode::Type InMode) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036397)

Комментарий исходника

```
@return display text for the placement type
```

<a id="sym-1036465"></a>

## SFoliageEdit::GetSingleInstantiationModeMenuContent

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 230 · prototype

```
TSharedRef<SWidget> SFoliageEdit::GetSingleInstantiationModeMenuContent()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036395)

Комментарий исходника

```
@return menu of all single instantiation modes
```

<a id="sym-1036466"></a>

## SFoliageEdit::GetCurrentSingleInstantiationPlacementModeText

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 233 · prototype

```
FText SFoliageEdit::GetCurrentSingleInstantiationPlacementModeText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036398)

Комментарий исходника

```
@return display text for current placement type
```

<a id="sym-1036467"></a>

## SFoliageEdit::OnSelectAllInstances

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 238 · prototype

```
void SFoliageEdit::OnSelectAllInstances()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036356)

Комментарий исходника

```
Handler for 'Select All' command
```

<a id="sym-1036468"></a>

## SFoliageEdit::OnSelectInvalidInstances

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 241 · prototype

```
void SFoliageEdit::OnSelectInvalidInstances()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036358)

Комментарий исходника

```
Handler for 'Select Invalid Instances' command
```

<a id="sym-1036469"></a>

## SFoliageEdit::OnDeselectAllInstances

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 244 · prototype

```
void SFoliageEdit::OnDeselectAllInstances()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036360)

Комментарий исходника

```
Handler for 'Deselect All' command
```

<a id="sym-1036470"></a>

## SFoliageEdit::OnMoveSelectedInstancesToActorEditorContext

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 247 · prototype

```
void SFoliageEdit::OnMoveSelectedInstancesToActorEditorContext()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036362)

Комментарий исходника

```
Handler for 'Move to Current Editor Context' command
```

<a id="sym-1036471"></a>

## SFoliageEdit::GetTotalInstanceCountTooltipText

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 250 · prototype

```
FText SFoliageEdit::GetTotalInstanceCountTooltipText() const
```

Комментарий исходника

```
Tooltip text for 'Instance Count" column
```

<a id="sym-1036472"></a>

## SFoliageEdit::HandleOnToolChanged

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 253 · prototype

```
void SFoliageEdit::HandleOnToolChanged()
```

Комментарий исходника

```
Handler to trigger a refresh of the details view when the active tool changes
```

<a id="sym-1036473"></a>

## SFoliageEdit::ExecuteOnAllCurrentLevelFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliageEdit.h, строка 255 · prototype

```
void SFoliageEdit::ExecuteOnAllCurrentLevelFoliageTypes(TFunctionRef<void (const TArray<const UFoliageType * > &)> ExecuteFunc)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036355)

<a id="sym-1036474"></a>

## SFoliageDragDropHandler::SLATE_BEGIN_ARGS

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 103 · function

```
SFoliageDragDropHandler::SLATE_BEGIN_ARGS(SFoliageDragDropHandler)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1036475"></a>

## SFoliageDragDropHandler::SLATE_DEFAULT_SLOT

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 104 · function

```
SFoliageDragDropHandler::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 104–123

```
110 Записывает в bIsDragOn значение false
111 Записывает в OnDropDelegate значение InArgs._OnDrop
113 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SFoliageDragDropHandler::GetBackgroundColor) .Padding(FMargin(30)) [ InArgs._Content.Widget ] ]
```

<a id="sym-1036476"></a>

## SFoliageDragDropHandler::OnDrop

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 125 · function

```
FReply SFoliageDragDropHandler::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 125–134

```
127 Записывает в bIsDragOn значение false
128 Если (OnDropDelegate.IsBound())
130   Возвращает OnDropDelegate.Execute(MyGeometry, DragDropEvent)
133 Возвращает FReply::Handled()
```

<a id="sym-1036477"></a>

## SFoliageDragDropHandler::OnDragEnter

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 136 · function

```
void SFoliageDragDropHandler::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bIsDragOn из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в bIsDragOn значение true
```

<a id="sym-1036478"></a>

## SFoliageDragDropHandler::OnDragLeave

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 141 · function

```
void SFoliageDragDropHandler::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bIsDragOn из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в bIsDragOn значение false
```

<a id="sym-1036479"></a>

## SFoliageDragDropHandler::GetBackgroundColor

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 147 · function

```
FSlateColor SFoliageDragDropHandler::GetBackgroundColor() const
```

AST · строки 147–150

```
149 Возвращает bIsDragOn ? FLinearColor(1.0f, 0.6f, 0.1f, 0.9f) : FLinearColor(0.1f, 0.1f, 0.1f, 0.9f)
```

<a id="sym-1036480"></a>

## SUneditableFoliageTypeWarning::SLATE_BEGIN_ARGS

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 163 · function

```
SUneditableFoliageTypeWarning::SLATE_BEGIN_ARGS(SUneditableFoliageTypeWarning)
```

AST · строки 163–166

```
164 Инициализирует — : _WarningText() , _OnHyperlinkClicked()
166 Пустое тело функции.
```

<a id="sym-1036481"></a>

## SUneditableFoliageTypeWarning::SLATE_ATTRIBUTE

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 169 · function

```
SUneditableFoliageTypeWarning::SLATE_ATTRIBUTE(FText,WarningText)
```

Границы Ctags · строки 169–208

```
179 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Justification(ETextJustify::Left) .TextStyle(FAppStyle::Get(), "DetailsView.BPMessageTextStyle") .Text(InArgs._WarningText) .AutoWrapText(true) + SRichTextBlock::HyperlinkDecorator(TEXT("HyperlinkDecorator"), InArgs._OnHyperlinkClicked) ] ] ]
```

<a id="sym-1036482"></a>

## SFoliagePalette::Construct

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 214 · function

```
void SFoliagePalette::Construct(const FArguments & InArgs)
```

AST · строки 214–422

```
216 Записывает в bItemsNeedRebuild значение false
217 Записывает в bIsUneditableFoliageTypeSelected значение false
218 Записывает в bIsRebuildTimerRegistered значение false
220 Записывает в FoliageEditMode значение InArgs._FoliageEdMode
222 Вызывает FoliageEditMode->OnToolChanged.AddSP(this, &SFoliagePalette::HandleOnToolChanged)
224 Вызывает FEditorDelegates::OnExternalContentResolved.AddSP(this, &SFoliagePalette::OnExternalContentResolved)
226 Вызывает FFoliagePaletteCommands::Register()
227 Записывает в UICommandList значение MakeShareable(new FUICommandList)
228 Вызывает BindCommands()
232 Записывает в ThumbnailPool значение MakeShared<FAssetThumbnailPool>(64)
234 Записывает в TypeFilter значение MakeShareable(new FoliageTypeTextFilter( FoliageTypeTextFilter::FItemToStringArray::CreateSP(this, &SFoliagePalette::GetPaletteItemFilterString)))
237 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
238 Объявляет — FDetailsViewArgs Args;
239 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::HideNameArea
240 Записывает в Args.bAllowSearch значение false
241 Записывает в Args.bHideSelectionTip значение true
242 Записывает в DetailsWidget значение PropertyModule.CreateDetailView(Args)
243 Вызывает DetailsWidget->SetVisibility(FoliageEditMode->UISettings.GetShowPaletteItemDetails() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed)
244 Вызывает DetailsWidget->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SFoliagePalette::GetIsPropertyEditingEnabled))
247 Вызывает DetailsWidget->RegisterInstancedCustomPropertyLayout(UFoliageType_InstancedStaticMesh::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FFoliageType_InstancedStaticMeshPaintingCustomization::MakeInstance, FoliageEditMode) )
250 Вызывает DetailsWidget->RegisterInstancedCustomPropertyLayout(UFoliageType::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FFoliageTypePaintingCustomization::MakeInstance, FoliageEditMode) )
254 Объявляет — const FText BlankText = FText::GetEmpty();
256 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(FMargin(2.f, 8.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ // +Add Foliage Type button SAssignNew(AddFoliageTypeCombo, SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddFoliageTypeButtonLabel", "Foliage")) .OnGetMenuContent(this, &SFoliagePalette::GetAddFoliageTypePicker) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(6.f, 0.f) [ SAssignNew(SearchBoxPtr, SSearchBox) .HintText(LOCTEXT("SearchFoliagePaletteHint", "Search Foliage")) .OnTextChanged(this, &SFoliagePalette::OnSearchTextChanged) ] // Show Details + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SCheckBox) .ToolTipText(this, &SFoliagePalette::GetShowHideDetailsTooltipText) .Style(FAppStyle::Get(), "ToggleButtonCheckBox") .IsChecked_Lambda([this]() -> ECheckBoxState { return FoliageEditMode->UISettings.GetShowPaletteItemDetails() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &SFoliagePalette::OnShowHideDetailsClicked) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("LevelEditor.Tabs.Details")) ] ] // View Options + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew( SComboButton ) .ComboButtonStyle( FAppStyle::Get(), "SimpleComboButton" ) // Use the tool bar item style for this button .OnGetMenuContent(this, &SFoliagePalette::GetViewOptionsMenuContent) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image( FAppStyle::Get().GetBrush("Icons.Settings") ) ] ] ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(230.0f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(6.f, 3.f)) [ SNew(SBox) .Visibility(this, &SFoliagePalette::GetDropFoliageHintVisibility) .Padding(FMargin(15, 0)) .MinDesiredHeight(30.f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(STextBlock) .Text(LOCTEXT("Foliage_DropStatic", "+ Drop Foliage Here")) .ToolTipText(LOCTEXT("Foliage_DropStatic_ToolTip", "Drag and drop foliage types or static meshes from the Content Browser to add them to the palette")) ] ] ] + SVerticalBox::Slot() [ CreatePaletteViews() ] + SVerticalBox::Slot() .Padding(FMargin(0.f)) .VAlign(VAlign_Bottom) .AutoHeight() [ SNew(SHorizontalBox) // Selected type name area + SHorizontalBox::Slot() .Padding(FMargin(3.f)) .VAlign(VAlign_Bottom) //.AutoWidth() [ SNew(STextBlock) .Text(this, &SFoliagePalette::GetDetailsNameAreaText) ] ] ] // Foliage Mesh Drop Zone + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SFoliageDragDropHandler) .Visibility(this, &SFoliagePalette::GetFoliageDropTargetVisibility) .OnDrop(this, &SFoliagePalette::HandleFoliageDropped) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(STextBlock) .Text(LOCTEXT("Foliage_AddFoliageMesh", "+ Foliage Type")) .ShadowOffset(FVector2D(1.f, 1.f)) ] ] ] ] // Details + SVerticalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 2) .AutoHeight() [ SNew(SUneditableFoliageTypeWarning) .WarningText(LOCTEXT("CannotEditBlueprintFoliageTypeWarning", "Blueprint foliage types must be edited in the <a id=\"HyperlinkDecorator\" style=\"DetailsView.BPMessageHyperlinkStyle\">Blueprint</>")) .OnHyperlinkClicked(this, &SFoliagePalette::OnEditFoliageTypeBlueprintHyperlinkClicked) .Visibility(this, &SFoliagePalette::GetUneditableFoliageTypeWarningVisibility) ] + SVerticalBox::Slot() [ DetailsWidget.ToSharedRef() ] ] ]
421 Вызывает UpdatePalette(true)
```

<a id="sym-1036483"></a>

## SFoliagePalette::Construct::__anon7497b7fb0102

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 296 · function

```
ECheckBoxState SFoliagePalette::Construct::__anon7497b7fb0102()
```

Лямбда AST · строки 296–298

```
296 Захват лямбды — [this]
297 Возвращает FoliageEditMode->UISettings.GetShowPaletteItemDetails() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036484"></a>

## SFoliagePalette::~SFoliagePalette

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 424 · function

```
SFoliagePalette::~SFoliagePalette()
```

AST · строки 424–426

```
425 Пустое тело функции.
```

<a id="sym-1036485"></a>

## SFoliagePalette::OnKeyDown

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 428 · function

```
FReply SFoliagePalette::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 428–436

```
430 Если (UICommandList->ProcessCommandBindings(InKeyEvent))
432   Возвращает FReply::Handled()
435 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1036486"></a>

## SFoliagePalette::UpdatePalette

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 438 · function

```
void SFoliagePalette::UpdatePalette(bool bRebuildItems)
```

AST · строки 438–450

```
440 Обновляет bItemsNeedRebuild операцией |= с bRebuildItems
442 Если (!bIsRebuildTimerRegistered)
444   Записывает в bIsRebuildTimerRegistered значение true
445   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SFoliagePalette::UpdatePaletteItems))
448   Вызывает RefreshActivePaletteViewWidget()
```

<a id="sym-1036487"></a>

## SFoliagePalette::UpdateThumbnailForType

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 452 · function

```
void SFoliagePalette::UpdateThumbnailForType(UFoliageType * FoliageType)
```

AST · строки 452–473

```
455 Перебор — for (auto& Item : PaletteItems)
457   Если (Item->GetFoliageType() == FoliageType)
459     Объявляет — const bool bItemIsSelected = GetActiveViewWidget()->IsItemSelected(Item);
461     Записывает в Item значение MakeShared<FFoliagePaletteItemModel>(Item->GetTypeUIInfo(), SharedThis(this), ThumbnailPool, FoliageEditMode)
462     Если (bItemIsSelected)
464       Вызывает GetActiveViewWidget()->SetItemSelection(Item, true)
468     Объявляет — const bool bRebuild = !Item->IsBlueprint() && !Item->IsAsset();
469     Вызывает UpdatePalette(bRebuild)
470     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1036488"></a>

## SFoliagePalette::AnySelectedTileHovered

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 475 · function

```
bool SFoliagePalette::AnySelectedTileHovered() const
```

AST · строки 475–487

```
477 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
479   Объявляет — TSharedPtr<ITableRow> Tile = TileViewWidget->WidgetFromItem(PaletteItem);
480   Если (Tile.IsValid() && Tile->AsWidget()->IsHovered())
482     Возвращает true
486 Возвращает false
```

<a id="sym-1036489"></a>

## SFoliagePalette::ActivateAllSelectedTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 489 · function

```
void SFoliagePalette::ActivateAllSelectedTypes(bool bActivate) const
```

AST · строки 489–496

```
492 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
494   Вызывает PaletteItem->SetTypeActiveInPalette(bActivate)
```

<a id="sym-1036490"></a>

## SFoliagePalette::BindCommands

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 498 · function

```
void SFoliagePalette::BindCommands()
```

AST · строки 498–539

```
500 Объявляет — const FFoliagePaletteCommands& Commands = FFoliagePaletteCommands::Get();
503 Вызывает UICommandList->MapAction( Commands.ActivateFoliageType, FExecuteAction::CreateSP(this, &SFoliagePalette::OnActivateFoliageTypes), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SFoliagePalette::OnCanActivateFoliageTypes))
510 Вызывает UICommandList->MapAction( Commands.DeactivateFoliageType, FExecuteAction::CreateSP(this, &SFoliagePalette::OnDeactivateFoliageTypes), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SFoliagePalette::OnCanDeactivateFoliageTypes))
517 Вызывает UICommandList->MapAction( Commands.RemoveFoliageType, FExecuteAction::CreateSP(this, &SFoliagePalette::OnRemoveFoliageType))
521 Вызывает UICommandList->MapAction( Commands.ShowFoliageTypeInCB, FExecuteAction::CreateSP(this, &SFoliagePalette::OnShowFoliageTypeInCB))
525 Вызывает UICommandList->MapAction( Commands.SelectAllInstances, FExecuteAction::CreateSP(this, &SFoliagePalette::OnSelectAllInstances), FCanExecuteAction::CreateSP(this, &SFoliagePalette::CanSelectInstances))
530 Вызывает UICommandList->MapAction( Commands.DeselectAllInstances, FExecuteAction::CreateSP(this, &SFoliagePalette::OnDeselectAllInstances), FCanExecuteAction::CreateSP(this, &SFoliagePalette::CanSelectInstances))
535 Вызывает UICommandList->MapAction( Commands.SelectInvalidInstances, FExecuteAction::CreateSP(this, &SFoliagePalette::OnSelectInvalidInstances), FCanExecuteAction::CreateSP(this, &SFoliagePalette::CanSelectInstances))
```

<a id="sym-1036491"></a>

## SFoliagePalette::RefreshActivePaletteViewWidget

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 541 · function

```
void SFoliagePalette::RefreshActivePaletteViewWidget()
```

AST · строки 541–551

```
543 Если (FoliageEditMode->UISettings.GetActivePaletteViewMode() == EFoliagePaletteViewMode::Thumbnail)
545   Вызывает TileViewWidget->RequestListRefresh()
547 Иначе
549   Вызывает TreeViewWidget->RequestTreeRefresh()
```

<a id="sym-1036492"></a>

## SFoliagePalette::AddFoliageType

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 553 · function

```
UFoliageType * SFoliagePalette::AddFoliageType(const FAssetData & AssetData,bool bPlaceholderAsset)
```

AST · строки 553–565

```
555 Если (AddFoliageTypeCombo.IsValid())
557   Вызывает AddFoliageTypeCombo->SetIsMenuOpen(false, false)
560 Вызывает GWarn->BeginSlowTask(LOCTEXT("AddFoliageType_LoadPackage", "Loading Foliage Type"), true, false)
561 Объявляет — UObject* Asset = AssetData.GetAsset();
562 Вызывает GWarn->EndSlowTask()
564 Возвращает FoliageEditMode->AddFoliageAsset(Asset, bPlaceholderAsset)
```

<a id="sym-1036493"></a>

## SFoliagePalette::CreatePaletteViews

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 567 · function

```
TSharedRef<SWidgetSwitcher> SFoliagePalette::CreatePaletteViews()
```

AST · строки 567–657

```
569 Объявляет — const FText BlankText = FText::GetEmpty();
572 Вызывает SAssignNew(TileViewWidget, SFoliageTypeTileView) .ListItemsSource(&FilteredItems) .SelectionMode(ESelectionMode::Multi) .OnGenerateTile(this, &SFoliagePalette::GenerateTile) .OnContextMenuOpening(this, &SFoliagePalette::ConstructFoliageTypeContextMenu) .OnSelectionChanged(this, &SFoliagePalette::OnSelectionChanged) .ItemHeight(this, &SFoliagePalette::GetScaledThumbnailSize) .ItemWidth(this, &SFoliagePalette::GetScaledThumbnailSize) .ItemAlignment(EListItemAlignment::LeftAligned) .ClearSelectionOnClick(true) .OnMouseButtonDoubleClick(this, &SFoliagePalette::OnItemDoubleClicked)
585 Вызывает SAssignNew(TreeViewWidget, SFoliageTypeTreeView) .TreeItemsSource(&FilteredItems) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SFoliagePalette::TreeViewGenerateRow) .OnGetChildren(this, &SFoliagePalette::TreeViewGetChildren) .OnContextMenuOpening(this, &SFoliagePalette::ConstructFoliageTypeContextMenu) .OnSelectionChanged(this, &SFoliagePalette::OnSelectionChanged) .OnMouseButtonDoubleClick(this, &SFoliagePalette::OnItemDoubleClicked) .HeaderRow ( // Toggle Active SAssignNew(TreeViewHeaderRow, SHeaderRow) + SHeaderRow::Column(FoliagePaletteTreeColumns::ColumnID_ToggleActive) [ SNew(SCheckBox) .IsChecked(this, &SFoliagePalette::GetState_AllMeshes) .OnCheckStateChanged(this, &SFoliagePalette::OnCheckStateChanged_AllMeshes) ] .DefaultLabel(BlankText) .HeaderContentPadding(FMargin(0, 1, 0, 1)) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .FixedWidth(24) // Type + SHeaderRow::Column(FoliagePaletteTreeColumns::ColumnID_Type) .HeaderContentPadding(FMargin(10, 1, 0, 1)) .SortMode(this, &SFoliagePalette::GetMeshColumnSortMode) .OnSort(this, &SFoliagePalette::OnMeshesColumnSortModeChanged) .DefaultLabel(this, &SFoliagePalette::GetMeshesHeaderText) .FillWidth(5.f) // Instance Count + SHeaderRow::Column(FoliagePaletteTreeColumns::ColumnID_InstanceCount) .HeaderContentPadding(FMargin(10, 1, 0, 1)) .DefaultLabel(LOCTEXT("InstanceCount", "Count")) .DefaultTooltip(this, &SFoliagePalette::GetTotalInstanceCountTooltipText) .FillWidth(2.f) // Save Asset + SHeaderRow::Column(FoliagePaletteTreeColumns::ColumnID_Save) .FixedWidth(24.0f) .DefaultLabel(BlankText) )
631 Вызывает SAssignNew(WidgetSwitcher, SWidgetSwitcher)
634 Операция — WidgetSwitcher->AddSlot(EFoliagePaletteViewMode::Thumbnail) [ SNew(SScrollBorder, TileViewWidget.ToSharedRef()) .Content() [ TileViewWidget.ToSharedRef() ] ]
644 Операция — WidgetSwitcher->AddSlot(EFoliagePaletteViewMode::Tree) [ SNew(SScrollBorder, TreeViewWidget.ToSharedRef()) .Style(&FAppStyle::Get().GetWidgetStyle<FScrollBorderStyle>("FoliageEditMode.TreeView.ScrollBorder")) .Content() [ TreeViewWidget.ToSharedRef() ] ]
654 Вызывает WidgetSwitcher->SetActiveWidgetIndex(FoliageEditMode->UISettings.GetActivePaletteViewMode())
656 Возвращает WidgetSwitcher.ToSharedRef()
```

<a id="sym-1036494"></a>

## SFoliagePalette::GetPaletteItemFilterString

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 659 · function

```
void SFoliagePalette::GetPaletteItemFilterString(FFoliagePaletteItemModelPtr PaletteItemModel,TArray<FString> & OutArray) const
```

AST · строки 659–662

```
661 Вызывает OutArray.Add(PaletteItemModel->GetDisplayFName().ToString())
```

<a id="sym-1036495"></a>

## SFoliagePalette::OnSearchTextChanged

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 664 · function

```
void SFoliagePalette::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 664–669

```
666 Вызывает TypeFilter->SetRawFilterText(InFilterText)
667 Вызывает SearchBoxPtr->SetError(TypeFilter->GetFilterErrorText())
668 Вызывает UpdatePalette()
```

<a id="sym-1036496"></a>

## SFoliagePalette::AddFoliageTypePicker

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 671 · function

```
void SFoliagePalette::AddFoliageTypePicker(const FAssetData & AssetData)
```

Передаёт управление AddFoliageType с аргументами AssetData. Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает AddFoliageType(AssetData)
```

<a id="sym-1036497"></a>

## SFoliagePalette::GetAddFoliageTypePicker

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 676 · function

```
TSharedRef<SWidget> SFoliagePalette::GetAddFoliageTypePicker()
```

AST · строки 676–689

```
678 Объявляет — TArray<const UClass*> ClassFilters;
680 Вызывает FoliageEditMode->GetFoliageTypeFilters(ClassFilters)
682 Возвращает PropertyCustomizationHelpers::MakeAssetPickerWithMenu(FAssetData(), false, ClassFilters, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(ClassFilters), FOnShouldFilterAsset(), FOnAssetSelected::CreateSP(this, &SFoliagePalette::AddFoliageTypePicker), FSimpleDelegate())
```

<a id="sym-1036498"></a>

## SFoliagePalette::HandleOnToolChanged

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 691 · function

```
void SFoliagePalette::HandleOnToolChanged()
```

Передаёт управление RefreshDetailsWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 691–694

```
693 Вызывает RefreshDetailsWidget()
```

<a id="sym-1036499"></a>

## SFoliagePalette::SetViewMode

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 696 · function

```
void SFoliagePalette::SetViewMode(EFoliagePaletteViewMode::Type NewViewMode)
```

AST · строки 696–727

```
698 Объявляет — EFoliagePaletteViewMode::Type ActiveViewMode = FoliageEditMode->UISettings.GetActivePaletteViewMode();
699 Если (ActiveViewMode != NewViewMode)
701   Выбор ветви — switch (NewViewMode)
703     Ветка EFoliagePaletteViewMode::Thumbnail
705       Вызывает TileViewWidget->ClearSelection()
706       Перебор — for (auto& TypeInfo : TreeViewWidget->GetSelectedItems())
708         Вызывает TileViewWidget->SetItemSelection(TypeInfo, true)
710       Выходит из ближайшего цикла или switch — break;
712     Ветка EFoliagePaletteViewMode::Tree
714       Вызывает TreeViewWidget->ClearSelection()
715       Перебор — for (auto& TypeInfo : TileViewWidget->GetSelectedItems())
717         Вызывает TreeViewWidget->SetItemSelection(TypeInfo, true)
719       Выходит из ближайшего цикла или switch — break;
722   Вызывает FoliageEditMode->UISettings.SetActivePaletteViewMode(NewViewMode)
723   Вызывает WidgetSwitcher->SetActiveWidgetIndex(NewViewMode)
725   Вызывает RefreshActivePaletteViewWidget()
```

<a id="sym-1036500"></a>

## SFoliagePalette::IsActiveViewMode

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 729 · function

```
bool SFoliagePalette::IsActiveViewMode(EFoliagePaletteViewMode::Type ViewMode) const
```

AST · строки 729–732

```
731 Возвращает FoliageEditMode->UISettings.GetActivePaletteViewMode() == ViewMode
```

<a id="sym-1036501"></a>

## SFoliagePalette::ToggleShowTooltips

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 734 · function

```
void SFoliagePalette::ToggleShowTooltips()
```

AST · строки 734–738

```
736 Объявляет — const bool bCurrentlyShowingTooltips = FoliageEditMode->UISettings.GetShowPaletteItemTooltips();
737 Вызывает FoliageEditMode->UISettings.SetShowPaletteItemTooltips(!bCurrentlyShowingTooltips)
```

<a id="sym-1036502"></a>

## SFoliagePalette::ShouldShowTooltips

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 740 · function

```
bool SFoliagePalette::ShouldShowTooltips() const
```

Возвращает результат FoliageEditMode->UISettings.GetShowPaletteItemTooltips без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–743

```
742 Возвращает FoliageEditMode->UISettings.GetShowPaletteItemTooltips()
```

<a id="sym-1036503"></a>

## SFoliagePalette::GetSearchText

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 745 · function

```
FText SFoliagePalette::GetSearchText() const
```

Возвращает результат TypeFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–748

```
747 Возвращает TypeFilter->GetRawFilterText()
```

<a id="sym-1036504"></a>

## SFoliagePalette::OnSelectionChanged

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 750 · function

```
void SFoliagePalette::OnSelectionChanged(FFoliagePaletteItemModelPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 750–765

```
752 Вызывает RefreshDetailsWidget()
754 Записывает в bIsUneditableFoliageTypeSelected значение false
755 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
759   Если (PaletteItem->IsBlueprint())
761     Записывает в bIsUneditableFoliageTypeSelected значение true
762     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1036505"></a>

## SFoliagePalette::OnItemDoubleClicked

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 767 · function

```
void SFoliagePalette::OnItemDoubleClicked(FFoliagePaletteItemModelPtr Item) const
```

AST · строки 767–770

```
769 Вызывает Item->SetTypeActiveInPalette(!Item->IsActive())
```

<a id="sym-1036506"></a>

## SFoliagePalette::GetViewOptionsMenuContent

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 772 · function

```
TSharedRef<SWidget> SFoliagePalette::GetViewOptionsMenuContent()
```

AST · строки 772–838

```
774 Объявляет — const FFoliagePaletteCommands& Commands = FFoliagePaletteCommands::Get();
775 Объявляет — FMenuBuilder MenuBuilder(true, UICommandList);
777 Вызывает MenuBuilder.BeginSection("FoliagePaletteViewMode", LOCTEXT("ViewModeHeading", "Palette View Mode"))
779 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ThumbnailView", "Thumbnails"), LOCTEXT("ThumbnailView_ToolTip", "Display thumbnails for each foliage type in the palette."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFoliagePalette::SetViewMode, EFoliagePaletteViewMode::Thumbnail), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFoliagePalette::IsActiveViewMode, EFoliagePaletteViewMode::Thumbnail) ), NAME_None, EUserInterfaceActionType::RadioButton )
792 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ListView", "List"), LOCTEXT("ListView_ToolTip", "Display foliage types in the palette as a list."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFoliagePalette::SetViewMode, EFoliagePaletteViewMode::Tree), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFoliagePalette::IsActiveViewMode, EFoliagePaletteViewMode::Tree) ), NAME_None, EUserInterfaceActionType::RadioButton )
805 Вызывает MenuBuilder.EndSection()
807 Вызывает MenuBuilder.BeginSection("FoliagePaletteViewOptions", LOCTEXT("ViewOptionsHeading", "View Options"))
809 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowTooltips", "Show Tooltips"), LOCTEXT("ShowTooltips_ToolTip", "Whether to show tooltips when hovering over foliage types in the palette."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFoliagePalette::ToggleShowTooltips), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFoliagePalette::ShouldShowTooltips) ), NAME_None, EUserInterfaceActionType::ToggleButton )
822 Вызывает MenuBuilder.AddWidget( SNew(SSlider) .ToolTipText( LOCTEXT("ThumbnailScaleToolTip", "Adjust the size of thumbnails.") ) .Value( this, &SFoliagePalette::GetThumbnailScale) .OnValueChanged( this, &SFoliagePalette::SetThumbnailScale) .IsEnabled( this, &SFoliagePalette::GetThumbnailScaleSliderEnabled) .OnMouseCaptureEnd(this, &SFoliagePalette::RefreshActivePaletteViewWidget), LOCTEXT("ThumbnailScaleLabel", "Scale"), /*bNoIndent=*/true )
835 Вызывает MenuBuilder.EndSection()
837 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1036507"></a>

## SFoliagePalette::GetActiveViewWidget

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 840 · function

```
TSharedPtr<SListView<FFoliagePaletteItemModelPtr>> SFoliagePalette::GetActiveViewWidget() const
```

AST · строки 840–853

```
842 Объявляет — const EFoliagePaletteViewMode::Type ActiveViewMode = FoliageEditMode->UISettings.GetActivePaletteViewMode();
843 Если (ActiveViewMode == EFoliagePaletteViewMode::Thumbnail)
845   Возвращает TileViewWidget
847 Иначе
847   Если (ActiveViewMode == EFoliagePaletteViewMode::Tree)
849     Возвращает TreeViewWidget
852 Возвращает nullptr
```

<a id="sym-1036508"></a>

## SFoliagePalette::GetDropFoliageHintVisibility

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 855 · function

```
EVisibility SFoliagePalette::GetDropFoliageHintVisibility() const
```

AST · строки 855–858

```
857 Возвращает FoliageEditMode->GetFoliageMeshList().Num() == 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036509"></a>

## SFoliagePalette::GetFoliageDropTargetVisibility

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 860 · function

```
EVisibility SFoliagePalette::GetFoliageDropTargetVisibility() const
```

AST · строки 860–886

```
862 Если (FSlateApplication::Get().IsDragDropping())
864   Объявляет — TArray<const UClass*> ClassFilters;
865   Вызывает FoliageEditMode->GetFoliageTypeFilters(ClassFilters)
867   Вызывает ClassFilters.Add(UStaticMesh::StaticClass())
869   Объявляет — TArray<FAssetData> DraggedAssets = AssetUtil::ExtractAssetDataFromDrag(FSlateApplication::Get().GetDragDroppingContent());
870   Перебор — for (const FAssetData& AssetData : DraggedAssets)
872     Если (AssetData.IsValid())
874       Перебор — for (const UClass* Filter : ClassFilters)
876         Если (AssetData.IsInstanceOf(Filter))
878           Возвращает EVisibility::Visible
885 Возвращает EVisibility::Hidden
```

<a id="sym-1036510"></a>

## SFoliagePalette::HandleFoliageDropped

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 888 · function

```
FReply SFoliagePalette::HandleFoliageDropped(const FGeometry & DropZoneGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 888–916

```
890 Объявляет — TArray<FAssetData> DroppedAssetData = AssetUtil::ExtractAssetDataFromDrag(DragDropEvent);
891 Если (DroppedAssetData.Num() > 0)
893   Объявляет — const bool bIsExternalContent = DragDropEvent.GetOperation().IsValid() && DragDropEvent.GetOperation()->IsOfType<FExternalContentDragDropOp>();
896   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "FoliageMode_DragDropTypesTransaction", "Drag-drop Foliage"));
898   Объявляет — TArray<TWeakObjectPtr<UFoliageType>> AddedFoliageTypes;
900   Перебор — for (auto& AssetData : DroppedAssetData)
902     Если (UFoliageType* FoliageType = AddFoliageType(AssetData, bIsExternalContent))
904       Вызывает AddedFoliageTypes.Add(FoliageType)
908   Если (AddedFoliageTypes.Num() > 0 && bIsExternalContent)
910     Объявляет — TSharedPtr<const FExternalContentDragDropOp> DragDropOp = StaticCastSharedPtr<const FExternalContentDragDropOp>(DragDropEvent.GetOperation());
911     Вызывает ExternalContentFoliageTypes.Add(DragDropOp->GetGuid(), AddedFoliageTypes)
915 Возвращает FReply::Handled()
```

<a id="sym-1036511"></a>

## SFoliagePalette::OnExternalContentResolved

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 918 · function

```
void SFoliagePalette::OnExternalContentResolved(const FGuid & Identifier,const FAssetData & PlaceHolderAsset,const FAssetData & ResolvedAsset)
```

AST · строки 918–956

```
920 Если (TArray<TWeakObjectPtr<UFoliageType>>* FoliageTypes = ExternalContentFoliageTypes.Find(Identifier))
922   Объявляет — TArray<UFoliageType*> ModifiedFoliageTypes;
924   Перебор — for (TWeakObjectPtr<UFoliageType> FoliageTypePtr : *FoliageTypes)
926     Если (UFoliageType_InstancedStaticMesh* FoliageType = Cast<UFoliageType_InstancedStaticMesh>(FoliageTypePtr.Get()))
928       Объявляет — FAssetData AssetData(FoliageType->GetStaticMesh());
929       Если (AssetData == PlaceHolderAsset)
931         Если (UStaticMesh* ResolvedMesh = Cast<UStaticMesh>(ResolvedAsset.GetAsset()))
933           Вызывает FoliageType->Modify()
934           Вызывает FoliageType->SetStaticMesh(ResolvedMesh)
935           Вызывает ModifiedFoliageTypes.Add(FoliageType)
940   Вызывает ExternalContentFoliageTypes.Remove(Identifier)
942   Если (ModifiedFoliageTypes.Num() > 0)
944     Цикл — for (TObjectIterator<AInstancedFoliageActor> It(RF_ClassDefaultObject, /** bIncludeDerivedClasses */ true, /** InternalExcludeFlags */ EInternalObjectFlags::Garbage); It; ++It)
946       Если (It->GetWorld() != nullptr)
948         Перебор — for (UFoliageType* ModifiedFoliageType : ModifiedFoliageTypes)
950           Вызывает It->NotifyFoliageTypeChanged(ModifiedFoliageType, true)
```

<a id="sym-1036512"></a>

## SFoliagePalette::ConstructFoliageTypeContextMenu

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 960 · function

```
TSharedPtr<SWidget> SFoliagePalette::ConstructFoliageTypeContextMenu()
```

AST · строки 960–1056

```
962 Объявляет — const FFoliagePaletteCommands& Commands = FFoliagePaletteCommands::Get();
963 Объявляет — FMenuBuilder MenuBuilder(true, UICommandList);
965 Объявляет — auto SelectedItems = GetActiveViewWidget()->GetSelectedItems();
967 Если (SelectedItems.Num() > 0)
969   Объявляет — bool bSelectionContainsActorFoliage = SelectedItems.IndexOfByPredicate([](const FFoliagePaletteItemModelPtr& PaletteItem) { return Cast<const UFoliageType_Actor>(PaletteItem->GetFoliageType()) != nullptr; }) != INDEX_NONE;
974   Объявляет — const bool bShowSaveAsOption = SelectedItems.Num() == 1 && !SelectedItems[0]->IsAsset() && !SelectedItems[0]->IsBlueprint();
975   Если (bShowSaveAsOption)
977     Вызывает MenuBuilder.BeginSection("StaticMeshFoliageTypeOptions", LOCTEXT("StaticMeshFoliageTypeOptionsHeader", "Static Mesh"))
979     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveAsFoliageType", "Save As Foliage Type..."), LOCTEXT("SaveAsFoliageType_ToolTip", "Creates a Foliage Type asset with these settings that can be reused in other levels."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Level.SaveIcon16x"), FUIAction( FExecuteAction::CreateSP(this, &SFoliagePalette::OnSaveSelected) ), NAME_None )
989     Вызывает MenuBuilder.EndSection()
992   Вызывает MenuBuilder.BeginSection("FoliageTypeOptions", LOCTEXT("FoliageTypeOptionsHeader", "Foliage Type"))
994   Если (!bShowSaveAsOption)
996     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveSelectedFoliageTypes", "Save"), LOCTEXT("SaveSelectedFoliageTypes_ToolTip", "Saves any changes to the selected foliage type asset(s)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Level.SaveIcon16x"), FUIAction( FExecuteAction::CreateSP(this, &SFoliagePalette::OnSaveSelected), FCanExecuteAction::CreateSP(this, &SFoliagePalette::OnCanSaveAnySelectedAssets), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SFoliagePalette::GetIsPropertyEditingEnabled) ), NAME_None )
1010   Вызывает MenuBuilder.AddMenuEntry(Commands.ActivateFoliageType)
1012   Вызывает MenuBuilder.AddMenuEntry(Commands.DeactivateFoliageType)
1014   Вызывает MenuBuilder.AddMenuEntry(Commands.RemoveFoliageType)
1016   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ReplaceFoliageType", "Replace With..."), LOCTEXT("ReplaceFoliageType_ToolTip", "Replaces selected foliage type with another foliage type asset"), FNewMenuDelegate::CreateSP(this, &SFoliagePalette::FillReplaceFoliageTypeSubmenu))
1021   Если (bSelectionContainsActorFoliage)
1023     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("IncludeNonFoliageActors", "Include Non Foliage Actors..."), LOCTEXT("IncludeNonFoliageActors_ToolTip", "Include non foliage type actors with matching blueprint into foliage"), FNewMenuDelegate::CreateLambda([&](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddMenuEntry(LOCTEXT("IncludeNonFoliageActors_CurrentLevel", "Current Level"), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &SFoliagePalette::OnIncludeNonFoliageActors, true)); SubMenuBuilder.AddMenuEntry(LOCTEXT("IncludeNonFoliageActors_AllLevels", "All Levels"), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &SFoliagePalette::OnIncludeNonFoliageActors, false)); }))
1032     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ExcludeFoliageActors", "Exclude Actors..."), LOCTEXT("ExcludeFoliageActors_ToolTip", "Exclude actors with foliage type from foliage"), FNewMenuDelegate::CreateLambda([&](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddMenuEntry(LOCTEXT("ExcludeFoliageActors_CurrentLevel", "Current Level"), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &SFoliagePalette::OnExcludeFoliageActors, true)); SubMenuBuilder.AddMenuEntry(LOCTEXT("ExcludeFoliageActors_AllLevels", "All Levels"), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &SFoliagePalette::OnExcludeFoliageActors, false)); }))
1042   Вызывает MenuBuilder.AddMenuEntry(Commands.ShowFoliageTypeInCB)
1044   Вызывает MenuBuilder.EndSection()
1046   Вызывает MenuBuilder.BeginSection("InstanceSelectionOptions", LOCTEXT("InstanceSelectionOptionsHeader", "Selection"))
1048   Вызывает MenuBuilder.AddMenuEntry(Commands.SelectAllInstances)
1049   Вызывает MenuBuilder.AddMenuEntry(Commands.DeselectAllInstances)
1050   Вызывает MenuBuilder.AddMenuEntry(Commands.SelectInvalidInstances)
1052   Вызывает MenuBuilder.EndSection()
1055 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1036513"></a>

## SFoliagePalette::ConstructFoliageTypeContextMenu::__anon7497b7fb0202

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 970 · function

```
SFoliagePalette::ConstructFoliageTypeContextMenu::__anon7497b7fb0202(const FFoliagePaletteItemModelPtr& PaletteItem)
```

Лямбда AST · строки 970–972

```
969 Захват лямбды — []
971 Возвращает Cast<const UFoliageType_Actor>(PaletteItem->GetFoliageType()) != nullptr
```

<a id="sym-1036514"></a>

## SFoliagePalette::ConstructFoliageTypeContextMenu::__anon7497b7fb0302

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1027 · function

```
SFoliagePalette::ConstructFoliageTypeContextMenu::__anon7497b7fb0302(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1027–1030

```
1026 Захват лямбды — [&]
1028 Вызывает SubMenuBuilder.AddMenuEntry(LOCTEXT("IncludeNonFoliageActors_CurrentLevel", "Current Level"), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &SFoliagePalette::OnIncludeNonFoliageActors, true))
1029 Вызывает SubMenuBuilder.AddMenuEntry(LOCTEXT("IncludeNonFoliageActors_AllLevels", "All Levels"), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &SFoliagePalette::OnIncludeNonFoliageActors, false))
```

<a id="sym-1036515"></a>

## SFoliagePalette::ConstructFoliageTypeContextMenu::__anon7497b7fb0402

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1036 · function

```
SFoliagePalette::ConstructFoliageTypeContextMenu::__anon7497b7fb0402(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1036–1039

```
1035 Захват лямбды — [&]
1037 Вызывает SubMenuBuilder.AddMenuEntry(LOCTEXT("ExcludeFoliageActors_CurrentLevel", "Current Level"), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &SFoliagePalette::OnExcludeFoliageActors, true))
1038 Вызывает SubMenuBuilder.AddMenuEntry(LOCTEXT("ExcludeFoliageActors_AllLevels", "All Levels"), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &SFoliagePalette::OnExcludeFoliageActors, false))
```

<a id="sym-1036516"></a>

## SFoliagePalette::OnIncludeNonFoliageActors

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1058 · function

```
void SFoliagePalette::OnIncludeNonFoliageActors(bool bOnlyCurrentLevel)
```

AST · строки 1058–1064

```
1060 Вызывает ExecuteOnSelectedItemFoliageTypes([&, bOnlyCurrentLevel](const TArray<const UFoliageType*>& FoliageTypes) { FoliageEditMode->IncludeNonFoliageActors(FoliageTypes, bOnlyCurrentLevel); })
```

<a id="sym-1036517"></a>

## SFoliagePalette::OnIncludeNonFoliageActors::__anon7497b7fb0502

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1061 · function

```
SFoliagePalette::OnIncludeNonFoliageActors::__anon7497b7fb0502(const TArray<const UFoliageType*>& FoliageTypes)
```

Лямбда AST · строки 1061–1063

```
1060 Захват лямбды — [&, bOnlyCurrentLevel]
1062 Вызывает FoliageEditMode->IncludeNonFoliageActors(FoliageTypes, bOnlyCurrentLevel)
```

<a id="sym-1036518"></a>

## SFoliagePalette::OnExcludeFoliageActors

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1066 · function

```
void SFoliagePalette::OnExcludeFoliageActors(bool bOnlyCurrentLevel)
```

AST · строки 1066–1072

```
1068 Вызывает ExecuteOnSelectedItemFoliageTypes([&, bOnlyCurrentLevel](const TArray<const UFoliageType*>& FoliageTypes) { FoliageEditMode->ExcludeFoliageActors(FoliageTypes, bOnlyCurrentLevel); })
```

<a id="sym-1036519"></a>

## SFoliagePalette::OnExcludeFoliageActors::__anon7497b7fb0602

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1069 · function

```
SFoliagePalette::OnExcludeFoliageActors::__anon7497b7fb0602(const TArray<const UFoliageType*>& FoliageTypes)
```

Лямбда AST · строки 1069–1071

```
1068 Захват лямбды — [&, bOnlyCurrentLevel]
1070 Вызывает FoliageEditMode->ExcludeFoliageActors(FoliageTypes, bOnlyCurrentLevel)
```

<a id="sym-1036520"></a>

## SFoliagePalette::OnSaveSelected

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1074 · function

```
void SFoliagePalette::OnSaveSelected()
```

AST · строки 1074–1088

```
1076 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1078   Объявляет — UFoliageType* FoliageType = PaletteItem->GetFoliageType();
1079   Если (!FoliageType->IsAsset() || FoliageType->GetOutermost()->IsDirty())
1081     Объявляет — UFoliageType* SavedFoliageType = FoliageEditMode->SaveFoliageTypeObject(FoliageType);
1082     Если (SavedFoliageType)
1084       Записывает в FoliageType значение SavedFoliageType
```

<a id="sym-1036521"></a>

## SFoliagePalette::OnCanSaveAnySelectedAssets

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1090 · function

```
bool SFoliagePalette::OnCanSaveAnySelectedAssets() const
```

AST · строки 1090–1103

```
1093 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1095   Объявляет — UFoliageType* FoliageType = PaletteItem->GetFoliageType();
1096   Если (FoliageType->IsAsset() && FoliageType->GetOutermost()->IsDirty())
1098     Возвращает true
1102 Возвращает false
```

<a id="sym-1036522"></a>

## SFoliagePalette::AreAnyNonAssetTypesSelected

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1105 · function

```
bool SFoliagePalette::AreAnyNonAssetTypesSelected() const
```

AST · строки 1105–1117

```
1107 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1109   Если (!PaletteItem->GetFoliageType()->IsAsset())
1112     Возвращает true
1116 Возвращает false
```

<a id="sym-1036523"></a>

## SFoliagePalette::OnActivateFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1119 · function

```
void SFoliagePalette::OnActivateFoliageTypes()
```

AST · строки 1119–1125

```
1121 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1123   Вызывает PaletteItem->SetTypeActiveInPalette(true)
```

<a id="sym-1036524"></a>

## SFoliagePalette::OnCanActivateFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1127 · function

```
bool SFoliagePalette::OnCanActivateFoliageTypes() const
```

AST · строки 1127–1139

```
1130 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1132   Если (!PaletteItem->IsActive())
1134     Возвращает true
1138 Возвращает false
```

<a id="sym-1036525"></a>

## SFoliagePalette::OnDeactivateFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1141 · function

```
void SFoliagePalette::OnDeactivateFoliageTypes()
```

AST · строки 1141–1147

```
1143 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1145   Вызывает PaletteItem->SetTypeActiveInPalette(false)
```

<a id="sym-1036526"></a>

## SFoliagePalette::OnCanDeactivateFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1149 · function

```
bool SFoliagePalette::OnCanDeactivateFoliageTypes() const
```

AST · строки 1149–1161

```
1152 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1154   Если (PaletteItem->IsActive())
1156     Возвращает true
1160 Возвращает false
```

<a id="sym-1036527"></a>

## SFoliagePalette::FillReplaceFoliageTypeSubmenu

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1163 · function

```
void SFoliagePalette::FillReplaceFoliageTypeSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1163–1182

```
1165 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1167 Объявляет — FAssetPickerConfig AssetPickerConfig;
1168 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UFoliageType::StaticClass()->GetClassPathName())
1169 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
1170 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SFoliagePalette::OnReplaceFoliageTypeSelected)
1171 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
1172 Записывает в AssetPickerConfig.bAllowNullSelection значение false
1174 Объявляет — TSharedRef<SWidget> MenuContent = SNew(SBox) .WidthOverride(384.f) .HeightOverride(500.f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
1181 Вызывает MenuBuilder.AddWidget(MenuContent, FText::GetEmpty(), true)
```

<a id="sym-1036528"></a>

## SFoliagePalette::OnReplaceFoliageTypeSelected

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1184 · function

```
void SFoliagePalette::OnReplaceFoliageTypeSelected(const FAssetData & AssetData)
```

AST · строки 1184–1200

```
1186 Вызывает FSlateApplication::Get().DismissAllMenus()
1188 Объявляет — UFoliageType* NewFoliageType = Cast<UFoliageType>(AssetData.GetAsset());
1189 Если (GetActiveViewWidget()->GetSelectedItems().Num() && NewFoliageType)
1191   Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1193     Объявляет — UFoliageType* OldFoliageType = PaletteItem->GetFoliageType();
1194     Если (OldFoliageType != NewFoliageType)
1196       Вызывает FoliageEditMode->ReplaceSettingsObject(OldFoliageType, NewFoliageType)
```

<a id="sym-1036529"></a>

## SFoliagePalette::OnRemoveFoliageType

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1202 · function

```
void SFoliagePalette::OnRemoveFoliageType()
```

AST · строки 1202–1223

```
1204 Объявляет — int32 NumInstances = 0;
1205 Объявляет — TArray<UFoliageType*> FoliageTypeList;
1206 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1208   Обновляет NumInstances операцией += с PaletteItem->GetTypeUIInfo()->InstanceCountTotal
1209   Вызывает FoliageTypeList.Add(PaletteItem->GetFoliageType())
1212 Объявляет — bool bProceed = true;
1213 Если (NumInstances > 0)
1215   Объявляет — FText Message = FText::Format(NSLOCTEXT("UnrealEd", "FoliageMode_DeleteMesh", "Are you sure you want to remove {0} instances?"), FText::AsNumber(NumInstances));
1216   Записывает в bProceed значение (FMessageDialog::Open(EAppMsgType::YesNo, Message) == EAppReturnType::Yes)
1219 Если (bProceed)
1221   Вызывает FoliageEditMode->RemoveFoliageType(FoliageTypeList.GetData(), FoliageTypeList.Num())
```

<a id="sym-1036530"></a>

## SFoliagePalette::OnShowFoliageTypeInCB

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1225 · function

```
void SFoliagePalette::OnShowFoliageTypeInCB()
```

AST · строки 1225–1249

```
1227 Объявляет — TArray<UObject*> SelectedAssets;
1228 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1230   Объявляет — UFoliageType* FoliageType = PaletteItem->GetFoliageType();
1231   Если (FoliageType->IsAsset())
1233     Вызывает SelectedAssets.Add(FoliageType)
1235   Иначе
1235     Если (UBlueprint* FoliageTypeBP = Cast<UBlueprint>(FoliageType->GetClass()->ClassGeneratedBy))
1237       Вызывает SelectedAssets.Add(FoliageTypeBP)
1239     Иначе
1241       Вызывает SelectedAssets.Add(FoliageType->GetSource())
1245 Если (SelectedAssets.Num())
1247   Вызывает GEditor->SyncBrowserToObjects(SelectedAssets)
```

<a id="sym-1036531"></a>

## SFoliagePalette::ReflectSelectionInPalette

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1251 · function

```
void SFoliagePalette::ReflectSelectionInPalette()
```

AST · строки 1251–1256

```
1253 Объявляет — TArray<const UFoliageType*> SelectedFoliageTypes;
1254 Вызывает FoliageEditMode->GetSelectedInstanceFoliageTypes(SelectedFoliageTypes)
1255 Вызывает SelectFoliageTypesInPalette(SelectedFoliageTypes)
```

<a id="sym-1036532"></a>

## SFoliagePalette::SelectFoliageTypesInPalette

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1258 · function

```
void SFoliagePalette::SelectFoliageTypesInPalette(const TArray<const UFoliageType * > & FoliageTypes)
```

AST · строки 1258–1273

```
1260 Объявляет — TArray<FFoliagePaletteItemModelPtr> SelectedItems;
1261 Вызывает SelectedItems.Reserve(FoliageTypes.Num())
1263 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : FilteredItems)
1265   Если (FoliageTypes.Contains(PaletteItem->GetFoliageType()))
1267     Вызывает SelectedItems.Add(PaletteItem)
1271 Вызывает GetActiveViewWidget()->ClearSelection()
1272 Вызывает GetActiveViewWidget()->SetItemSelection(SelectedItems, true)
```

<a id="sym-1036533"></a>

## SFoliagePalette::ExecuteOnSelectedItemFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1275 · function

```
void SFoliagePalette::ExecuteOnSelectedItemFoliageTypes(TFunctionRef<void (const TArray<const UFoliageType * > &)> ExecuteFunc)
```

AST · строки 1275–1285

```
1277 Объявляет — TArray<FFoliagePaletteItemModelPtr> SelectedItems = GetActiveViewWidget()->GetSelectedItems();
1278 Объявляет — TArray<const UFoliageType*> FoliageTypes;
1279 Вызывает FoliageTypes.Reserve(SelectedItems.Num())
1280 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : SelectedItems)
1282   Вызывает FoliageTypes.Add(PaletteItem->GetFoliageType())
1284 Вызывает ExecuteFunc(FoliageTypes)
```

<a id="sym-1036534"></a>

## SFoliagePalette::OnSelectAllInstances

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1287 · function

```
void SFoliagePalette::OnSelectAllInstances()
```

AST · строки 1287–1293

```
1289 Вызывает ExecuteOnSelectedItemFoliageTypes([&](const TArray<const UFoliageType*>& FoliageTypes) { FoliageEditMode->SelectInstances(FoliageTypes, true); })
```

<a id="sym-1036535"></a>

## SFoliagePalette::OnSelectAllInstances::__anon7497b7fb0702

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1290 · function

```
SFoliagePalette::OnSelectAllInstances::__anon7497b7fb0702(const TArray<const UFoliageType*>& FoliageTypes)
```

Лямбда AST · строки 1290–1292

```
1289 Захват лямбды — [&]
1291 Вызывает FoliageEditMode->SelectInstances(FoliageTypes, true)
```

<a id="sym-1036536"></a>

## SFoliagePalette::OnDeselectAllInstances

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1295 · function

```
void SFoliagePalette::OnDeselectAllInstances()
```

AST · строки 1295–1301

```
1297 Вызывает ExecuteOnSelectedItemFoliageTypes([&](const TArray<const UFoliageType*>& FoliageTypes) { FoliageEditMode->SelectInstances(FoliageTypes, false); })
```

<a id="sym-1036537"></a>

## SFoliagePalette::OnDeselectAllInstances::__anon7497b7fb0802

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1298 · function

```
SFoliagePalette::OnDeselectAllInstances::__anon7497b7fb0802(const TArray<const UFoliageType*>& FoliageTypes)
```

Лямбда AST · строки 1298–1300

```
1297 Захват лямбды — [&]
1299 Вызывает FoliageEditMode->SelectInstances(FoliageTypes, false)
```

<a id="sym-1036538"></a>

## SFoliagePalette::OnSelectInvalidInstances

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1303 · function

```
void SFoliagePalette::OnSelectInvalidInstances()
```

AST · строки 1303–1309

```
1305 Вызывает ExecuteOnSelectedItemFoliageTypes([&](const TArray<const UFoliageType*>& FoliageTypes) { FoliageEditMode->SelectInvalidInstances(FoliageTypes); })
```

<a id="sym-1036539"></a>

## SFoliagePalette::OnSelectInvalidInstances::__anon7497b7fb0902

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1306 · function

```
SFoliagePalette::OnSelectInvalidInstances::__anon7497b7fb0902(const TArray<const UFoliageType*>& FoliageTypes)
```

Лямбда AST · строки 1306–1308

```
1305 Захват лямбды — [&]
1307 Вызывает FoliageEditMode->SelectInvalidInstances(FoliageTypes)
```

<a id="sym-1036540"></a>

## SFoliagePalette::CanSelectInstances

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1311 · function

```
bool SFoliagePalette::CanSelectInstances() const
```

AST · строки 1311–1314

```
1313 Возвращает FoliageEditMode->UISettings.GetSelectToolSelected() || FoliageEditMode->UISettings.GetLassoSelectToolSelected()
```

<a id="sym-1036541"></a>

## SFoliagePalette::GenerateTile

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1318 · function

```
TSharedRef<ITableRow> SFoliagePalette::GenerateTile(FFoliagePaletteItemModelPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SFoliagePaletteItemTile, OwnerTable, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1318–1321

```
1320 Возвращает SNew(SFoliagePaletteItemTile, OwnerTable, Item)
```

<a id="sym-1036542"></a>

## SFoliagePalette::GetScaledThumbnailSize

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1323 · function

```
float SFoliagePalette::GetScaledThumbnailSize() const
```

AST · строки 1323–1327

```
1325 Объявляет — const FInt32Interval& SizeRange = FoliagePaletteConstants::ThumbnailSizeRange;
1326 Возвращает SizeRange.Min + SizeRange.Size() * FoliageEditMode->UISettings.GetPaletteThumbnailScale()
```

<a id="sym-1036543"></a>

## SFoliagePalette::GetThumbnailScale

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1329 · function

```
float SFoliagePalette::GetThumbnailScale() const
```

Возвращает результат FoliageEditMode->UISettings.GetPaletteThumbnailScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1329–1332

```
1331 Возвращает FoliageEditMode->UISettings.GetPaletteThumbnailScale()
```

<a id="sym-1036544"></a>

## SFoliagePalette::SetThumbnailScale

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1334 · function

```
void SFoliagePalette::SetThumbnailScale(float InScale)
```

Передаёт управление FoliageEditMode->UISettings.SetPaletteThumbnailScale с аргументами InScale. Сам вызов записан как отдельная инструкция.

AST · строки 1334–1337

```
1336 Вызывает FoliageEditMode->UISettings.SetPaletteThumbnailScale(InScale)
```

<a id="sym-1036545"></a>

## SFoliagePalette::GetThumbnailScaleSliderEnabled

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1339 · function

```
bool SFoliagePalette::GetThumbnailScaleSliderEnabled() const
```

AST · строки 1339–1342

```
1341 Возвращает FoliageEditMode->UISettings.GetActivePaletteViewMode() == EFoliagePaletteViewMode::Thumbnail
```

<a id="sym-1036546"></a>

## SFoliagePalette::TreeViewGenerateRow

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1346 · function

```
TSharedRef<ITableRow> SFoliagePalette::TreeViewGenerateRow(FFoliagePaletteItemModelPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SFoliagePaletteItemRow, OwnerTable, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1346–1349

```
1348 Возвращает SNew(SFoliagePaletteItemRow, OwnerTable, Item)
```

<a id="sym-1036547"></a>

## SFoliagePalette::TreeViewGetChildren

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1351 · function

```
void SFoliagePalette::TreeViewGetChildren(FFoliagePaletteItemModelPtr Item,TArray<FFoliagePaletteItemModelPtr> & OutChildren)
```

AST · строки 1351–1354

```
1352 Пустое тело функции.
```

<a id="sym-1036548"></a>

## SFoliagePalette::GetState_AllMeshes

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1356 · function

```
ECheckBoxState SFoliagePalette::GetState_AllMeshes() const
```

AST · строки 1356–1379

```
1358 Объявляет — bool bHasChecked = false;
1359 Объявляет — bool bHasUnchecked = false;
1361 Перебор — for (const FFoliagePaletteItemModelPtr& PaletteItem : FilteredItems)
1363   Если (PaletteItem->IsActive())
1365     Записывает в bHasChecked значение true
1367   Иначе
1369     Записывает в bHasUnchecked значение true
1372   Если (bHasChecked && bHasUnchecked)
1374     Возвращает ECheckBoxState::Undetermined
1378 Возвращает bHasChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036549"></a>

## SFoliagePalette::OnCheckStateChanged_AllMeshes

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1381 · function

```
void SFoliagePalette::OnCheckStateChanged_AllMeshes(ECheckBoxState InState)
```

AST · строки 1381–1388

```
1383 Объявляет — const bool bActivate = InState == ECheckBoxState::Checked;
1384 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : FilteredItems)
1386   Вызывает PaletteItem->SetTypeActiveInPalette(bActivate)
```

<a id="sym-1036550"></a>

## SFoliagePalette::GetMeshesHeaderText

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1390 · function

```
FText SFoliagePalette::GetMeshesHeaderText() const
```

AST · строки 1390–1394

```
1392 Объявляет — int32 NumMeshes = FoliageEditMode->GetFoliageMeshList().Num();
1393 Возвращает FText::Format(LOCTEXT("FoliageMeshCount", "Meshes ({0})"), FText::AsNumber(NumMeshes))
```

<a id="sym-1036551"></a>

## SFoliagePalette::GetMeshColumnSortMode

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1396 · function

```
EColumnSortMode::Type SFoliagePalette::GetMeshColumnSortMode() const
```

Возвращает результат FoliageEditMode->GetFoliageMeshListSortMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1396–1399

```
1398 Возвращает FoliageEditMode->GetFoliageMeshListSortMode()
```

<a id="sym-1036552"></a>

## SFoliagePalette::OnMeshesColumnSortModeChanged

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1401 · function

```
void SFoliagePalette::OnMeshesColumnSortModeChanged(EColumnSortPriority::Type InPriority,const FName & InColumnName,EColumnSortMode::Type InSortMode)
```

Передаёт управление FoliageEditMode->OnFoliageMeshListSortModeChanged с аргументами InSortMode. Сам вызов записан как отдельная инструкция.

AST · строки 1401–1404

```
1403 Вызывает FoliageEditMode->OnFoliageMeshListSortModeChanged(InSortMode)
```

<a id="sym-1036553"></a>

## SFoliagePalette::GetTotalInstanceCountTooltipText

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1406 · function

```
FText SFoliagePalette::GetTotalInstanceCountTooltipText() const
```

AST · строки 1406–1415

```
1410 Объявляет — int32 InstanceCountTotal = 0;
1411 Объявляет — int32 InstanceCountCurrentLevel = 0;
1412 Вызывает FoliageEditMode->CalcTotalInstanceCount(InstanceCountTotal, InstanceCountCurrentLevel)
1414 Возвращает FText::Format(LOCTEXT("FoliageTotalInstanceCount", "Current Level: {0} Total: {1}"), FText::AsNumber(InstanceCountCurrentLevel), FText::AsNumber(InstanceCountTotal))
```

<a id="sym-1036554"></a>

## SFoliagePalette::RefreshDetailsWidget

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1419 · function

```
void SFoliagePalette::RefreshDetailsWidget()
```

AST · строки 1419–1430

```
1421 Объявляет — TArray<UObject*> SelectedFoliageTypes;
1423 Перебор — for (const auto& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1425   Вызывает SelectedFoliageTypes.Add(PaletteItem->GetFoliageType())
1428 Объявляет — const bool bForceRefresh = true;
1429 Вызывает DetailsWidget->SetObjects(SelectedFoliageTypes, bForceRefresh)
```

<a id="sym-1036555"></a>

## SFoliagePalette::GetIsPropertyEditingEnabled

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1432 · function

```
bool SFoliagePalette::GetIsPropertyEditingEnabled() const
```

Возвращает результат применения оператора ! к bIsUneditableFoliageTypeSelected.

AST · строки 1432–1435

```
1434 Возвращает !bIsUneditableFoliageTypeSelected
```

<a id="sym-1036556"></a>

## SFoliagePalette::GetDetailsNameAreaText

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1437 · function

```
FText SFoliagePalette::GetDetailsNameAreaText() const
```

AST · строки 1437–1452

```
1439 Объявляет — FText OutText;
1441 Объявляет — auto SelectedItems = GetActiveViewWidget()->GetSelectedItems();
1442 Если (SelectedItems.Num() == 1)
1444   Записывает в OutText значение FText::FromName(SelectedItems[0]->GetDisplayFName())
1446 Иначе
1446   Если (SelectedItems.Num() > 1)
1448     Записывает в OutText значение FText::Format(LOCTEXT("DetailsNameAreaText_Multiple", "{0} Types Selected"), FText::AsNumber(SelectedItems.Num()))
1451 Возвращает OutText
```

<a id="sym-1036557"></a>

## SFoliagePalette::GetShowHideDetailsTooltipText

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1454 · function

```
FText SFoliagePalette::GetShowHideDetailsTooltipText() const
```

AST · строки 1454–1458

```
1456 Объявляет — const bool bDetailsCurrentlyVisible = DetailsWidget->GetVisibility() != EVisibility::Collapsed;
1457 Возвращает bDetailsCurrentlyVisible ? LOCTEXT("HideDetails_Tooltip", "Hide details for the selected foliage types.") : LOCTEXT("ShowDetails_Tooltip", "Show details for the selected foliage types.")
```

<a id="sym-1036558"></a>

## SFoliagePalette::GetShowHideDetailsImage

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1460 · function

```
const FSlateBrush * SFoliagePalette::GetShowHideDetailsImage() const
```

AST · строки 1460–1464

```
1462 Объявляет — const bool bDetailsCurrentlyVisible = DetailsWidget->GetVisibility() != EVisibility::Collapsed;
1463 Возвращает FAppStyle::Get().GetBrush(bDetailsCurrentlyVisible ? "Symbols.DoubleDownArrow" : "Symbols.DoubleUpArrow")
```

<a id="sym-1036559"></a>

## SFoliagePalette::OnShowHideDetailsClicked

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1466 · function

```
void SFoliagePalette::OnShowHideDetailsClicked(const ECheckBoxState InCheckedState) const
```

AST · строки 1466–1472

```
1468 Объявляет — const bool bShouldShowDetails = InCheckedState == ECheckBoxState::Checked;
1470 Вызывает DetailsWidget->SetVisibility(bShouldShowDetails ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed )
1471 Вызывает FoliageEditMode->UISettings.SetShowPaletteItemDetails(bShouldShowDetails)
```

<a id="sym-1036560"></a>

## SFoliagePalette::GetUneditableFoliageTypeWarningVisibility

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1474 · function

```
EVisibility SFoliagePalette::GetUneditableFoliageTypeWarningVisibility() const
```

Выбирает возвращаемое выражение по условию bIsUneditableFoliageTypeSelected. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 1474–1477

```
1476 Возвращает bIsUneditableFoliageTypeSelected ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036561"></a>

## SFoliagePalette::OnEditFoliageTypeBlueprintHyperlinkClicked

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1479 · function

```
void SFoliagePalette::OnEditFoliageTypeBlueprintHyperlinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 1479–1498

```
1481 Объявляет — UBlueprint* Blueprint = nullptr;
1484 Перебор — for (FFoliagePaletteItemModelPtr& PaletteItem : GetActiveViewWidget()->GetSelectedItems())
1486   Записывает в Blueprint значение Cast<UBlueprint>(PaletteItem->GetFoliageType()->GetClass()->ClassGeneratedBy)
1487   Если (Blueprint != nullptr)
1489     Выходит из ближайшего цикла или switch — break;
1493 Если (Blueprint)
1496   Вызывает GEditor->EditObject(Blueprint)
```

<a id="sym-1036562"></a>

## SFoliagePalette::UpdatePaletteItems

Source/Editor/FoliageEdit/Private/SFoliagePalette.cpp, строка 1500 · function

```
EActiveTimerReturnType SFoliagePalette::UpdatePaletteItems(double InCurrentTime,float InDeltaTime)
```

AST · строки 1500–1549

```
1502 Если (bItemsNeedRebuild)
1504   Записывает в bItemsNeedRebuild значение false
1507   Объявляет — auto ActiveViewWidget = GetActiveViewWidget();
1508   Объявляет — TArray<FFoliagePaletteItemModelPtr> PreviouslySelectedItems = ActiveViewWidget->GetSelectedItems();
1509   Вызывает ActiveViewWidget->ClearSelection()
1512   Объявляет — const auto& AllTypesList = FoliageEditMode->GetFoliageMeshList();
1513   Вызывает PaletteItems.Empty(AllTypesList.Num())
1514   Перебор — for (const FFoliageMeshUIInfoPtr& TypeInfo : AllTypesList)
1516     Вызывает PaletteItems.Add(MakeShareable(new FFoliagePaletteItemModel(TypeInfo, SharedThis(this), ThumbnailPool, FoliageEditMode)))
1520   Перебор — for (auto& PrevSelectedItem : PreviouslySelectedItems)
1523     Перебор — for (auto& Item : PaletteItems)
1525       Если (Item->GetDisplayFName() == PrevSelectedItem->GetDisplayFName())
1527         Вызывает ActiveViewWidget->SetItemSelection(Item, true)
1528         Выходит из ближайшего цикла или switch — break;
1535 Вызывает FilteredItems.Empty()
1536 Перебор — for (auto& Item : PaletteItems)
1538   Если (TypeFilter->PassesFilter(Item))
1540     Вызывает FilteredItems.Add(Item)
1545 Вызывает RefreshActivePaletteViewWidget()
1547 Записывает в bIsRebuildTimerRegistered значение false
1548 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1036563"></a>

## SFoliagePalette::SLATE_BEGIN_ARGS

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 61 · function

```
SFoliagePalette::SLATE_BEGIN_ARGS(SFoliagePalette)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1036564"></a>

## SFoliagePalette::SLATE_ARGUMENT

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 62 · prototype

```
SFoliagePalette::SLATE_ARGUMENT(FEdModeFoliage *,FoliageEdMode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1036565"></a>

## SFoliagePalette::~SFoliagePalette

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 66 · prototype

```
SFoliagePalette::~SFoliagePalette()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036484)

<a id="sym-1036566"></a>

## SFoliagePalette::OnKeyDown

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 69 · prototype

```
FReply SFoliagePalette::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036485)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1036567"></a>

## SFoliagePalette::UpdatePalette

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 72 · prototype

```
void SFoliagePalette::UpdatePalette(bool bRebuildItems=false)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036486)

Комментарий исходника

```
Updates the foliage palette, optionally doing a full rebuild of the items in the palette as well
```

<a id="sym-1036568"></a>

## SFoliagePalette::UpdateThumbnailForType

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 75 · prototype

```
void SFoliagePalette::UpdateThumbnailForType(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036487)

Комментарий исходника

```
Updates the thumbnail for the given foliage type in the palette
```

<a id="sym-1036569"></a>

## SFoliagePalette::AnySelectedTileHovered

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 77 · prototype

```
bool SFoliagePalette::AnySelectedTileHovered() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036488)

<a id="sym-1036570"></a>

## SFoliagePalette::ActivateAllSelectedTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 78 · prototype

```
void SFoliagePalette::ActivateAllSelectedTypes(bool bActivate) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036489)

<a id="sym-1036571"></a>

## SFoliagePalette::IsActiveViewMode

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 81 · prototype

```
bool SFoliagePalette::IsActiveViewMode(EFoliagePaletteViewMode::Type ViewMode) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036500)

Комментарий исходника

```
@return True if the given view mode is the active view mode
```

<a id="sym-1036572"></a>

## SFoliagePalette::ShouldShowTooltips

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 84 · prototype

```
bool SFoliagePalette::ShouldShowTooltips() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036502)

Комментарий исходника

```
@return True if tooltips should be shown when hovering over foliage type items in the palette
```

<a id="sym-1036573"></a>

## SFoliagePalette::GetSearchText

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 87 · prototype

```
FText SFoliagePalette::GetSearchText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036503)

Комментарий исходника

```
@return The current search filter text
```

<a id="sym-1036574"></a>

## SFoliagePalette::AddFoliageType

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 90 · prototype

```
UFoliageType * SFoliagePalette::AddFoliageType(const FAssetData & AssetData,bool bPlaceholderAsset=false)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036492)

Комментарий исходника

```
Adds the foliage type asset to the instanced foliage actor's list of types.
```

<a id="sym-1036575"></a>

## SFoliagePalette::ReflectSelectionInPalette

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 93 · prototype

```
void SFoliagePalette::ReflectSelectionInPalette()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036531)

Комментарий исходника

```
Updates the selection of foliage types in the palette based on the selected foliage instances.
```

<a id="sym-1036576"></a>

## SFoliagePalette::AddFoliageTypePicker

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 96 · prototype

```
void SFoliagePalette::AddFoliageTypePicker(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036496)

<a id="sym-1036577"></a>

## SFoliagePalette::BindCommands

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 99 · prototype

```
void SFoliagePalette::BindCommands()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036490)

Комментарий исходника

```
Binds commands used by the palette
```

<a id="sym-1036578"></a>

## SFoliagePalette::RefreshActivePaletteViewWidget

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 102 · prototype

```
void SFoliagePalette::RefreshActivePaletteViewWidget()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036491)

Комментарий исходника

```
Refreshes the active palette view widget
```

<a id="sym-1036579"></a>

## SFoliagePalette::CreatePaletteViews

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 105 · prototype

```
TSharedRef<class SWidgetSwitcher> SFoliagePalette::CreatePaletteViews()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036493)

Комментарий исходника

```
Creates the palette views
```

<a id="sym-1036580"></a>

## SFoliagePalette::GetPaletteItemFilterString

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 108 · prototype

```
void SFoliagePalette::GetPaletteItemFilterString(FFoliagePaletteItemModelPtr PaletteItemModel,TArray<FString> & OutArray) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036494)

Комментарий исходника

```
Adds the displayed name of the foliage type for filtering
```

<a id="sym-1036581"></a>

## SFoliagePalette::OnSearchTextChanged

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 111 · prototype

```
void SFoliagePalette::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036495)

Комментарий исходника

```
Handles changes to the search filter text
```

<a id="sym-1036582"></a>

## SFoliagePalette::GetAddFoliageTypePicker

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 114 · prototype

```
TSharedRef<SWidget> SFoliagePalette::GetAddFoliageTypePicker()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036497)

Комментарий исходника

```
Gets the asset picker for adding a foliage type.
```

<a id="sym-1036583"></a>

## SFoliagePalette::GetAddFoliageTypeButtonTextVisibility

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 117 · prototype

```
EVisibility SFoliagePalette::GetAddFoliageTypeButtonTextVisibility() const
```

Комментарий исходника

```
Gets the visibility of the Add Foliage Type text in the header row button
```

<a id="sym-1036584"></a>

## SFoliagePalette::GetState_AllMeshes

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 120 · prototype

```
ECheckBoxState SFoliagePalette::GetState_AllMeshes() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036548)

Комментарий исходника

```
Toggle whether all foliage types are active
```

<a id="sym-1036585"></a>

## SFoliagePalette::OnCheckStateChanged_AllMeshes

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 121 · prototype

```
void SFoliagePalette::OnCheckStateChanged_AllMeshes(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036549)

<a id="sym-1036586"></a>

## SFoliagePalette::HandleOnToolChanged

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 124 · prototype

```
void SFoliagePalette::HandleOnToolChanged()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036498)

Комментарий исходника

```
Handler to trigger a refresh of the details view when the active tool changes
```

<a id="sym-1036587"></a>

## SFoliagePalette::OnExternalContentResolved

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 126 · prototype

```
void SFoliagePalette::OnExternalContentResolved(const FGuid & Identifier,const FAssetData & PlaceholderAsset,const FAssetData & ResolvedAsset)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036511)

<a id="sym-1036588"></a>

## SFoliagePalette::SetViewMode

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 129 · prototype

```
void SFoliagePalette::SetViewMode(EFoliagePaletteViewMode::Type NewViewMode)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036499)

Комментарий исходника

```
Sets the view mode of the palette
```

<a id="sym-1036589"></a>

## SFoliagePalette::ToggleShowTooltips

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 132 · prototype

```
void SFoliagePalette::ToggleShowTooltips()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036501)

Комментарий исходника

```
Sets whether to show tooltips when hovering over foliage type items in the palette
```

<a id="sym-1036590"></a>

## SFoliagePalette::OnToggleViewModeClicked

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 135 · prototype

```
FReply SFoliagePalette::OnToggleViewModeClicked()
```

Комментарий исходника

```
Switches the palette display between the tile and tree view
```

<a id="sym-1036591"></a>

## SFoliagePalette::GetActiveViewIndex

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 138 · prototype

```
int32 SFoliagePalette::GetActiveViewIndex() const
```

Комментарий исходника

```
@return The index of the view widget to display
```

<a id="sym-1036592"></a>

## SFoliagePalette::OnSelectionChanged

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 141 · prototype

```
void SFoliagePalette::OnSelectionChanged(FFoliagePaletteItemModelPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036504)

Комментарий исходника

```
Handler for selection changes in either view
```

<a id="sym-1036593"></a>

## SFoliagePalette::OnItemDoubleClicked

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 144 · prototype

```
void SFoliagePalette::OnItemDoubleClicked(FFoliagePaletteItemModelPtr Item) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036505)

Комментарий исходника

```
Toggle the activation state of a type on a double-click
```

<a id="sym-1036594"></a>

## SFoliagePalette::GetViewOptionsMenuContent

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 147 · prototype

```
TSharedRef<SWidget> SFoliagePalette::GetViewOptionsMenuContent()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036506)

Комментарий исходника

```
Creates the view options menu
```

<a id="sym-1036595"></a>

## SFoliagePalette::GetActiveViewWidget

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 149 · prototype

```
TSharedPtr<SListView<FFoliagePaletteItemModelPtr>> SFoliagePalette::GetActiveViewWidget() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036507)

<a id="sym-1036596"></a>

## SFoliagePalette::GetDropFoliageHintVisibility

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 152 · prototype

```
EVisibility SFoliagePalette::GetDropFoliageHintVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036508)

Комментарий исходника

```
Gets the visibility of the "Drop Foliage Here" prompt for when the palette is empty
```

<a id="sym-1036597"></a>

## SFoliagePalette::GetFoliageDropTargetVisibility

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 155 · prototype

```
EVisibility SFoliagePalette::GetFoliageDropTargetVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036509)

Комментарий исходника

```
Gets the visibility of the drag-drop zone overlay
```

<a id="sym-1036598"></a>

## SFoliagePalette::HandleFoliageDropped

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 158 · prototype

```
FReply SFoliagePalette::HandleFoliageDropped(const FGeometry & DropZoneGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036510)

Комментарий исходника

```
Handles dropping of a mesh or foliage type into the palette
```

<a id="sym-1036599"></a>

## SFoliagePalette::OnIncludeNonFoliageActors

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 163 · prototype

```
void SFoliagePalette::OnIncludeNonFoliageActors(bool bOnlyCurrentLevel)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036516)

Комментарий исходника

```
Finds actors with class matching foliage type and merges them into foliage instances
```

<a id="sym-1036600"></a>

## SFoliagePalette::OnExcludeFoliageActors

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 166 · prototype

```
void SFoliagePalette::OnExcludeFoliageActors(bool bOnlyCurrentLevel)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036518)

Комментарий исходника

```
Excludes actors from matching foliage type and make them regular actors.
```

<a id="sym-1036601"></a>

## SFoliagePalette::ConstructFoliageTypeContextMenu

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 169 · prototype

```
TSharedPtr<SWidget> SFoliagePalette::ConstructFoliageTypeContextMenu()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036512)

Комментарий исходника

```
@return the SWidget containing the context menu
```

<a id="sym-1036602"></a>

## SFoliagePalette::OnSaveSelected

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 172 · prototype

```
void SFoliagePalette::OnSaveSelected()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036520)

Комментарий исходника

```
Saves a temporary non-asset foliage type (created from a static mesh) as a foliage type asset
```

<a id="sym-1036603"></a>

## SFoliagePalette::OnCanSaveAnySelectedAssets

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 175 · prototype

```
bool SFoliagePalette::OnCanSaveAnySelectedAssets() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036521)

Комментарий исходника

```
@return True if all selected types are non-assets
```

<a id="sym-1036604"></a>

## SFoliagePalette::AreAnyNonAssetTypesSelected

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 178 · prototype

```
bool SFoliagePalette::AreAnyNonAssetTypesSelected() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036522)

Комментарий исходника

```
@return True if any of the selected types are non-assets
```

<a id="sym-1036605"></a>

## SFoliagePalette::OnActivateFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 181 · prototype

```
void SFoliagePalette::OnActivateFoliageTypes()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036523)

Комментарий исходника

```
Handler for the 'Activate' command
```

<a id="sym-1036606"></a>

## SFoliagePalette::OnCanActivateFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 182 · prototype

```
bool SFoliagePalette::OnCanActivateFoliageTypes() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036524)

<a id="sym-1036607"></a>

## SFoliagePalette::OnDeactivateFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 185 · prototype

```
void SFoliagePalette::OnDeactivateFoliageTypes()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036525)

Комментарий исходника

```
Handler for the 'Deactivate' command
```

<a id="sym-1036608"></a>

## SFoliagePalette::OnCanDeactivateFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 186 · prototype

```
bool SFoliagePalette::OnCanDeactivateFoliageTypes() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036526)

<a id="sym-1036609"></a>

## SFoliagePalette::FillReplaceFoliageTypeSubmenu

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 189 · prototype

```
void SFoliagePalette::FillReplaceFoliageTypeSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036527)

Комментарий исходника

```
Fills 'Replace' menu command
```

<a id="sym-1036610"></a>

## SFoliagePalette::OnReplaceFoliageTypeSelected

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 192 · prototype

```
void SFoliagePalette::OnReplaceFoliageTypeSelected(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036528)

Комментарий исходника

```
Handler for 'Replace' command
```

<a id="sym-1036611"></a>

## SFoliagePalette::OnRemoveFoliageType

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 195 · prototype

```
void SFoliagePalette::OnRemoveFoliageType()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036529)

Комментарий исходника

```
Handler for 'Remove' command
```

<a id="sym-1036612"></a>

## SFoliagePalette::OnShowFoliageTypeInCB

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 198 · prototype

```
void SFoliagePalette::OnShowFoliageTypeInCB()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036530)

Комментарий исходника

```
Handler for 'Show in CB' command
```

<a id="sym-1036613"></a>

## SFoliagePalette::OnSelectAllInstances

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 201 · prototype

```
void SFoliagePalette::OnSelectAllInstances()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036534)

Комментарий исходника

```
Handler for 'Select All' command
```

<a id="sym-1036614"></a>

## SFoliagePalette::OnDeselectAllInstances

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 204 · prototype

```
void SFoliagePalette::OnDeselectAllInstances()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036536)

Комментарий исходника

```
Handler for 'Deselect All' command
```

<a id="sym-1036615"></a>

## SFoliagePalette::OnSelectInvalidInstances

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 207 · prototype

```
void SFoliagePalette::OnSelectInvalidInstances()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036538)

Комментарий исходника

```
Handler for 'Select Invalid Instances' command
```

<a id="sym-1036616"></a>

## SFoliagePalette::ExecuteOnSelectedItemFoliageTypes

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 210 · prototype

```
void SFoliagePalette::ExecuteOnSelectedItemFoliageTypes(TFunctionRef<void (const TArray<const UFoliageType * > &)> ExecuteFunc)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036533)

Комментарий исходника

```
Executes Function on gathered list of foliage types from the selected palette items
```

<a id="sym-1036617"></a>

## SFoliagePalette::CanSelectInstances

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 213 · prototype

```
bool SFoliagePalette::CanSelectInstances() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036540)

Комментарий исходника

```
@return Whether selecting instances is currently possible
```

<a id="sym-1036618"></a>

## SFoliagePalette::SelectFoliageTypesInPalette

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 216 · prototype

```
void SFoliagePalette::SelectFoliageTypesInPalette(const TArray<const UFoliageType * > & FoliageTypes)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036532)

Комментарий исходника

```
Selects Foliage Type in palette
```

<a id="sym-1036619"></a>

## SFoliagePalette::GenerateTile

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 221 · prototype

```
TSharedRef<ITableRow> SFoliagePalette::GenerateTile(FFoliagePaletteItemModelPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036541)

Комментарий исходника

```
Creates a thumbnail tile for the given foliage type
```

<a id="sym-1036620"></a>

## SFoliagePalette::GetScaledThumbnailSize

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 224 · prototype

```
float SFoliagePalette::GetScaledThumbnailSize() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036542)

Комментарий исходника

```
Gets the scaled thumbnail tile size
```

<a id="sym-1036621"></a>

## SFoliagePalette::GetThumbnailScale

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 227 · prototype

```
float SFoliagePalette::GetThumbnailScale() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036543)

Комментарий исходника

```
Gets the current scale of the thumbnail tiles
```

<a id="sym-1036622"></a>

## SFoliagePalette::SetThumbnailScale

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 230 · prototype

```
void SFoliagePalette::SetThumbnailScale(float InScale)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036544)

Комментарий исходника

```
Sets the current scale of the thumbnail tiles
```

<a id="sym-1036623"></a>

## SFoliagePalette::GetThumbnailScaleSliderEnabled

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 233 · prototype

```
bool SFoliagePalette::GetThumbnailScaleSliderEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036545)

Комментарий исходника

```
Gets whether the thumbnail scaling slider is visible
```

<a id="sym-1036624"></a>

## SFoliagePalette::TreeViewGenerateRow

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 238 · prototype

```
TSharedRef<ITableRow> SFoliagePalette::TreeViewGenerateRow(FFoliagePaletteItemModelPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036546)

Комментарий исходника

```
Generates a row widget for foliage mesh item
```

<a id="sym-1036625"></a>

## SFoliagePalette::TreeViewGetChildren

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 241 · prototype

```
void SFoliagePalette::TreeViewGetChildren(FFoliagePaletteItemModelPtr Item,TArray<FFoliagePaletteItemModelPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036547)

Комментарий исходника

```
Generates a list of children items for foliage item
```

<a id="sym-1036626"></a>

## SFoliagePalette::GetMeshesHeaderText

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 244 · prototype

```
FText SFoliagePalette::GetMeshesHeaderText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036550)

Комментарий исходника

```
Text for foliage meshes list header
```

<a id="sym-1036627"></a>

## SFoliagePalette::GetMeshColumnSortMode

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 247 · prototype

```
EColumnSortMode::Type SFoliagePalette::GetMeshColumnSortMode() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036551)

Комментарий исходника

```
Mesh list sorting support
```

<a id="sym-1036628"></a>

## SFoliagePalette::OnMeshesColumnSortModeChanged

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 248 · prototype

```
void SFoliagePalette::OnMeshesColumnSortModeChanged(EColumnSortPriority::Type InPriority,const FName & InColumnName,EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036552)

<a id="sym-1036629"></a>

## SFoliagePalette::GetTotalInstanceCountTooltipText

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 251 · prototype

```
FText SFoliagePalette::GetTotalInstanceCountTooltipText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036553)

Комментарий исходника

```
Tooltip text for 'Instance Count" column
```

<a id="sym-1036630"></a>

## SFoliagePalette::RefreshDetailsWidget

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 256 · prototype

```
void SFoliagePalette::RefreshDetailsWidget()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036554)

Комментарий исходника

```
Refreshes the mesh details widget to match the current selection
```

<a id="sym-1036631"></a>

## SFoliagePalette::GetIsPropertyEditingEnabled

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 259 · prototype

```
bool SFoliagePalette::GetIsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036555)

Комментарий исходника

```
Gets whether property editing is enabled
```

<a id="sym-1036632"></a>

## SFoliagePalette::GetDetailsNameAreaText

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 262 · prototype

```
FText SFoliagePalette::GetDetailsNameAreaText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036556)

Комментарий исходника

```
Gets the text for the details area header
```

<a id="sym-1036633"></a>

## SFoliagePalette::GetShowHideDetailsTooltipText

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 265 · prototype

```
FText SFoliagePalette::GetShowHideDetailsTooltipText() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036557)

Комментарий исходника

```
Gets the text for the show/hide details button tooltip
```

<a id="sym-1036634"></a>

## SFoliagePalette::GetShowHideDetailsImage

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 268 · prototype

```
const FSlateBrush * SFoliagePalette::GetShowHideDetailsImage() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036558)

Комментарий исходника

```
Gets the image for the show/hide details button
```

<a id="sym-1036635"></a>

## SFoliagePalette::OnShowHideDetailsClicked

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 271 · prototype

```
void SFoliagePalette::OnShowHideDetailsClicked(const ECheckBoxState) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036559)

Комментарий исходника

```
Handles the show/hide details button click
```

<a id="sym-1036636"></a>

## SFoliagePalette::GetUneditableFoliageTypeWarningVisibility

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 274 · prototype

```
EVisibility SFoliagePalette::GetUneditableFoliageTypeWarningVisibility() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036560)

Комментарий исходника

```
Gets the visibility of the uneditable blueprint foliage type warning
```

<a id="sym-1036637"></a>

## SFoliagePalette::OnEditFoliageTypeBlueprintHyperlinkClicked

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 277 · prototype

```
void SFoliagePalette::OnEditFoliageTypeBlueprintHyperlinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036561)

Комментарий исходника

```
Handles the click for the uneditable blueprint foliage type warning
```

<a id="sym-1036638"></a>

## SFoliagePalette::UpdatePaletteItems

Source/Editor/FoliageEdit/Private/SFoliagePalette.h, строка 281 · prototype

```
EActiveTimerReturnType SFoliagePalette::UpdatePaletteItems(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036562)

Комментарий исходника

```
Active timer handler to update the items in the palette
```

<a id="sym-1036639"></a>

## FFoliageEditUtility::SaveFoliageTypeObject

Source/Editor/FoliageEdit/Public/FoliageEditUtility.h, строка 23 · prototype

```
UFoliageType * FFoliageEditUtility::SaveFoliageTypeObject(UFoliageType * Settings,bool bPlaceholderAsset=false)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036113)

Комментарий исходника

```
Save the foliage type object. If it isn't an asset, will prompt the user for a location to save the new asset.
```

<a id="sym-1036640"></a>

## FFoliageEditUtility::DuplicateFoliageTypeToNewPackage

Source/Editor/FoliageEdit/Public/FoliageEditUtility.h, строка 31 · prototype

```
UFoliageType * FFoliageEditUtility::DuplicateFoliageTypeToNewPackage(const FString & InPackageName,UFoliageType * InFoliageType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036114)

Комментарий исходника

```
Copies the provided FoliageType to a new asset
@param 	InPackageName 	The name of the new asset
@param 	InFoliageType 	The FoliageType to copy
@return 	The new FoliageType
```

<a id="sym-1036641"></a>

## FFoliageEditUtility::ReplaceFoliageTypeObject

Source/Editor/FoliageEdit/Public/FoliageEditUtility.h, строка 33 · prototype

```
void FFoliageEditUtility::ReplaceFoliageTypeObject(UWorld * InWorld,UFoliageType * OldType,UFoliageType * NewType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036115)

<a id="sym-1036642"></a>

## FFoliageEditUtility::MoveActorFoliageInstancesToLevel

Source/Editor/FoliageEdit/Public/FoliageEditUtility.h, строка 35 · prototype

```
void FFoliageEditUtility::MoveActorFoliageInstancesToLevel(ULevel * InTargetLevel,AActor * InIFA=nullptr)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036116)

<a id="sym-1036643"></a>

## UFoliageEditorSubsystem::UFoliageEditorSubsystem

Source/Editor/FoliageEdit/Public/FoliageEditorSubsystem.h, строка 17 · prototype

```
UFoliageEditorSubsystem::UFoliageEditorSubsystem()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036117)

<a id="sym-1036644"></a>

## UFoliageEditorSubsystem::Initialize

Source/Editor/FoliageEdit/Public/FoliageEditorSubsystem.h, строка 19 · prototype

```
void UFoliageEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036118)

<a id="sym-1036645"></a>

## UFoliageEditorSubsystem::Deinitialize

Source/Editor/FoliageEdit/Public/FoliageEditorSubsystem.h, строка 20 · prototype

```
void UFoliageEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036119)

<a id="sym-1036646"></a>

## UFoliageEditorSubsystem::OnActorMoved

Source/Editor/FoliageEdit/Public/FoliageEditorSubsystem.h, строка 23 · prototype

```
void UFoliageEditorSubsystem::OnActorMoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036123)

<a id="sym-1036647"></a>

## UFoliageEditorSubsystem::OnActorOuterChanged

Source/Editor/FoliageEdit/Public/FoliageEditorSubsystem.h, строка 24 · prototype

```
void UFoliageEditorSubsystem::OnActorOuterChanged(AActor * InActor,UObject * OldOuter)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036124)

<a id="sym-1036648"></a>

## UFoliageEditorSubsystem::OnActorDeleted

Source/Editor/FoliageEdit/Public/FoliageEditorSubsystem.h, строка 25 · prototype

```
void UFoliageEditorSubsystem::OnActorDeleted(AActor * InActor)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036125)

<a id="sym-1036649"></a>

## UFoliageEditorSubsystem::OnPostApplyLevelOffset

Source/Editor/FoliageEdit/Public/FoliageEditorSubsystem.h, строка 26 · prototype

```
void UFoliageEditorSubsystem::OnPostApplyLevelOffset(ULevel * InLevel,UWorld * InWorld,const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036120)

<a id="sym-1036650"></a>

## UFoliageEditorSubsystem::OnPostApplyLevelTransform

Source/Editor/FoliageEdit/Public/FoliageEditorSubsystem.h, строка 27 · prototype

```
void UFoliageEditorSubsystem::OnPostApplyLevelTransform(ULevel * InLevel,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036121)

<a id="sym-1036651"></a>

## UFoliageEditorSubsystem::OnPostWorldInitialization

Source/Editor/FoliageEdit/Public/FoliageEditorSubsystem.h, строка 28 · prototype

```
void UFoliageEditorSubsystem::OnPostWorldInitialization(UWorld * InWorld,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036122)

<a id="sym-1036652"></a>

## UFoliageType_ActorThumbnailRenderer::UFoliageType_ActorThumbnailRenderer

Source/Editor/FoliageEdit/Public/FoliageType_ActorThumbnailRenderer.h, строка 26 · function

```
UFoliageType_ActorThumbnailRenderer::UFoliageType_ActorThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–28

```
27 Инициализирует — : Super(ObjectInitializer)
28 Пустое тело функции.
```

<a id="sym-1036653"></a>

## UFoliageType_ActorThumbnailRenderer::Draw

Source/Editor/FoliageEdit/Public/FoliageType_ActorThumbnailRenderer.h, строка 31 · prototype

```
void UFoliageType_ActorThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036263)

Комментарий исходника

```
UThumbnailRenderer implementation
```

<a id="sym-1036654"></a>

## UFoliageType_ActorThumbnailRenderer::CanVisualizeAsset

Source/Editor/FoliageEdit/Public/FoliageType_ActorThumbnailRenderer.h, строка 32 · prototype

```
bool UFoliageType_ActorThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036262)

<a id="sym-1036655"></a>

## UFoliageType_ISMThumbnailRenderer::UFoliageType_ISMThumbnailRenderer

Source/Editor/FoliageEdit/Public/FoliageType_ISMThumbnailRenderer.h, строка 26 · function

```
UFoliageType_ISMThumbnailRenderer::UFoliageType_ISMThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–29

```
27 Инициализирует — : Super(ObjectInitializer) , ThumbnailScene(nullptr)
29 Пустое тело функции.
```

<a id="sym-1036656"></a>

## UFoliageType_ISMThumbnailRenderer::Draw

Source/Editor/FoliageEdit/Public/FoliageType_ISMThumbnailRenderer.h, строка 32 · prototype

```
void UFoliageType_ISMThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036265)

Комментарий исходника

```
UThumbnailRenderer implementation
```

<a id="sym-1036657"></a>

## UFoliageType_ISMThumbnailRenderer::CanVisualizeAsset

Source/Editor/FoliageEdit/Public/FoliageType_ISMThumbnailRenderer.h, строка 33 · prototype

```
bool UFoliageType_ISMThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036264)

<a id="sym-1036658"></a>

## UFoliageType_ISMThumbnailRenderer::BeginDestroy

Source/Editor/FoliageEdit/Public/FoliageType_ISMThumbnailRenderer.h, строка 35 · prototype

```
void UFoliageType_ISMThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036266)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1036659"></a>

## UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageVolumes

Source/Editor/FoliageEdit/Public/ProceduralFoliageEditorLibrary.h, строка 29 · prototype

```
void UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageVolumes(const TArray<AProceduralFoliageVolume * > & ProceduralFoliageVolumes)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036299)

<a id="sym-1036660"></a>

## UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageComponents

Source/Editor/FoliageEdit/Public/ProceduralFoliageEditorLibrary.h, строка 32 · prototype

```
void UProceduralFoliageEditorLibrary::ResimulateProceduralFoliageComponents(const TArray<UProceduralFoliageComponent * > & ProceduralFoliageComponents)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036304)

<a id="sym-1036661"></a>

## UProceduralFoliageEditorLibrary::ClearProceduralFoliageVolumes

Source/Editor/FoliageEdit/Public/ProceduralFoliageEditorLibrary.h, строка 35 · prototype

```
void UProceduralFoliageEditorLibrary::ClearProceduralFoliageVolumes(const TArray<AProceduralFoliageVolume * > & ProceduralFoliageVolumes)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036301)

<a id="sym-1036662"></a>

## UProceduralFoliageEditorLibrary::ClearProceduralFoliageComponents

Source/Editor/FoliageEdit/Public/ProceduralFoliageEditorLibrary.h, строка 38 · prototype

```
void UProceduralFoliageEditorLibrary::ClearProceduralFoliageComponents(const TArray<UProceduralFoliageComponent * > & ProceduralFoliageComponents)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036303)

<a id="sym-1036663"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 80 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFontEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1036664"></a>

## FFontEditorCommands::FFontEditorCommands

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 98 · function

```
FFontEditorCommands::FFontEditorCommands()
```

AST · строки 98–101

```
99 Инициализирует — : TCommands<FFontEditorCommands>("FontEditor", NSLOCTEXT("Contexts", "FontEditor", "Font Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
100 Пустое тело функции.
```

<a id="sym-1036665"></a>

## FFontEditorCommands::RegisterCommands

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 122 · prototype

```
void FFontEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036666)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1036666"></a>

## FFontEditorCommands::RegisterCommands

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 125 · function

```
void FFontEditorCommands::RegisterCommands()
```

AST · строки 125–134

```
127 Вызывает UI_COMMAND(Update, "Update", "Imports a texture to replace the currently selected page.", EUserInterfaceActionType::Button, FInputChord())
128 Вызывает UI_COMMAND(UpdateAll, "Update All", "Imports a set of textures to replace all pages.", EUserInterfaceActionType::Button, FInputChord())
129 Вызывает UI_COMMAND(ExportPage, "Export", "Exports the currently selected page.", EUserInterfaceActionType::Button, FInputChord())
130 Вызывает UI_COMMAND(ExportAllPages, "Export All", "Exports all pages.", EUserInterfaceActionType::Button, FInputChord())
132 Вызывает UI_COMMAND(FontBackgroundColor, "Background", "Changes the background color of the previewer.", EUserInterfaceActionType::Button, FInputChord())
133 Вызывает UI_COMMAND(FontForegroundColor, "Foreground", "Changes the foreground color of the previewer.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1036667"></a>

## FFontEditor::RegisterTabSpawners

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 136 · function

```
void FFontEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 136–170

```
138 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_FontEditor", "Font Editor"))
139 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
141 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
143 Вызывает InTabManager->RegisterTabSpawner( TexturePagesViewportTabId, FOnSpawnTab::CreateSP(this, &FFontEditor::SpawnTab_TexturePagesViewport) ) .SetDisplayName( LOCTEXT("TexturePagesViewportTab", "Texture Pages") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports")) .SetMenuType( TAttribute<ETabSpawnerMenuType::Type>::Create(TAttribute<ETabSpawnerMenuType::Type>::FGetter::CreateSP(this, &FFontEditor::GetTabSpawnerMenuType, TexturePagesViewportTabId)) )
149 Вызывает InTabManager->RegisterTabSpawner( CompositeFontEditorTabId, FOnSpawnTab::CreateSP(this, &FFontEditor::SpawnTab_CompositeFontEditor) ) .SetDisplayName( LOCTEXT("CompositeFontEditorTab", "Composite Font") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "FontEditor.Tabs.PageProperties")) .SetMenuType( TAttribute<ETabSpawnerMenuType::Type>::Create(TAttribute<ETabSpawnerMenuType::Type>::FGetter::CreateSP(this, &FFontEditor::GetTabSpawnerMenuType, CompositeFontEditorTabId)) )
155 Вызывает InTabManager->RegisterTabSpawner( PreviewTabId, FOnSpawnTab::CreateSP(this, &FFontEditor::SpawnTab_Preview) ) .SetDisplayName( LOCTEXT("PreviewTab", "Preview") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "FontEditor.Tabs.Preview"))
160 Вызывает InTabManager->RegisterTabSpawner( PropertiesTabId, FOnSpawnTab::CreateSP(this, &FFontEditor::SpawnTab_Properties) ) .SetDisplayName( LOCTEXT("PropertiesTabId", "Details") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
165 Вызывает InTabManager->RegisterTabSpawner( PagePropertiesTabId,FOnSpawnTab::CreateSP(this, &FFontEditor::SpawnTab_PageProperties) ) .SetDisplayName( LOCTEXT("PagePropertiesTab", "Page Details") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "FontEditor.Tabs.PageProperties")) .SetMenuType( TAttribute<ETabSpawnerMenuType::Type>::Create(TAttribute<ETabSpawnerMenuType::Type>::FGetter::CreateSP(this, &FFontEditor::GetTabSpawnerMenuType, PagePropertiesTabId)) )
```

<a id="sym-1036668"></a>

## FFontEditor::UnregisterTabSpawners

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 172 · function

```
void FFontEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 172–181

```
174 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
176 Вызывает InTabManager->UnregisterTabSpawner( TexturePagesViewportTabId )
177 Вызывает InTabManager->UnregisterTabSpawner( CompositeFontEditorTabId )
178 Вызывает InTabManager->UnregisterTabSpawner( PreviewTabId )
179 Вызывает InTabManager->UnregisterTabSpawner( PropertiesTabId )
180 Вызывает InTabManager->UnregisterTabSpawner( PagePropertiesTabId )
```

<a id="sym-1036669"></a>

## FFontEditor::FFontEditor

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 183 · function

```
FFontEditor::FFontEditor()
```

AST · строки 183–188

```
184 Инициализирует — : Font(nullptr) , TGAExporter(nullptr) , Factory(nullptr)
187 Пустое тело функции.
```

<a id="sym-1036670"></a>

## FFontEditor::~FFontEditor

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 190 · function

```
FFontEditor::~FFontEditor()
```

AST · строки 190–200

```
192 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
194 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
195 Если (Editor != NULL)
197   Вызывает Editor->UnregisterForUndo(this)
198   Вызывает Editor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.RemoveAll(this)
```

<a id="sym-1036671"></a>

## FFontEditor::InitFontEditor

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 202 · function

```
void FFontEditor::InitFontEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 202–299

```
204 Вызывает FReimportManager::Instance()->OnPostReimport().AddRaw(this, &FFontEditor::OnPostReimport)
207 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddSP(this, &FFontEditor::OnObjectReimported)
209 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FFontEditor::OnObjectPropertyChanged)
211 Записывает в Font значение CastChecked<UFont>(ObjectToEdit)
214 Вызывает Font->SetFlags(RF_Transactional)
217 Записывает в TGAExporter значение NewObject<UTextureExporterTGA>()
219 Записывает в Factory значение NewObject<UTextureFactory>()
221 Записывает в Factory->Blending значение BLEND_Opaque
222 Записывает в Factory->ShadingModel значение MSM_Unlit
223 Записывает в Factory->bDeferCompression значение true
224 Записывает в Factory->MipGenSettings значение TMGS_NoMipmaps
226 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
227 Если (Editor != NULL)
229   Вызывает Editor->RegisterForUndo(this)
232 Вызывает FFontEditorCommands::Register()
234 Вызывает BindCommands()
236 Вызывает CreateInternalWidgets()
238 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_FontEditor_Layout_v4") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation( Orient_Vertical ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.65f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.85f) ->AddTab( TexturePagesViewportTabId, ETabState::OpenedTab ) ->AddTab( CompositeFontEditorTabId, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) ->AddTab( PreviewTabId, ETabState::OpenedTab ) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.35f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( PropertiesTabId, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( PagePropertiesTabId, ETabState::OpenedTab ) ) ) ) );
277 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
278 Объявляет — const bool bCreateDefaultToolbar = true;
279 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FontEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectToEdit)
281 Объявляет — IFontEditorModule* FontEditorModule = &FModuleManager::LoadModuleChecked<IFontEditorModule>("FontEditor");
282 Вызывает AddMenuExtender(FontEditorModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
284 Вызывает ExtendToolbar()
285 Вызывает RegenerateMenusAndToolbars()
287 Вызывает UpdateLayout()
```

<a id="sym-1036672"></a>

## FFontEditor::GetFont

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 301 · function

```
UFont * FFontEditor::GetFont() const
```

AST · строки 301–304

```
303 Возвращает Font
```

<a id="sym-1036673"></a>

## FFontEditor::SetSelectedPage

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 306 · function

```
void FFontEditor::SetSelectedPage(int32 PageIdx)
```

AST · строки 306–314

```
308 Объявляет — TArray<UObject*> PagePropertyObjects;
309 Если (Font->Textures.IsValidIndex(PageIdx))
311   Вызывает PagePropertyObjects.Add(Font->Textures[PageIdx])
313 Вызывает FontPageProperties->SetObjects(PagePropertyObjects)
```

<a id="sym-1036674"></a>

## FFontEditor::GetToolkitFName

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 316 · function

```
FName FFontEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "FontEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает FName("FontEditor")
```

<a id="sym-1036675"></a>

## FFontEditor::GetBaseToolkitName

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 321 · function

```
FText FFontEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "Font Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает LOCTEXT( "AppLabel", "Font Editor" )
```

<a id="sym-1036676"></a>

## FFontEditor::GetWorldCentricTabPrefix

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 326 · function

```
FString FFontEditor::GetWorldCentricTabPrefix() const
```

AST · строки 326–329

```
328 Возвращает LOCTEXT("WorldCentricTabPrefix", "Font ").ToString()
```

<a id="sym-1036677"></a>

## FFontEditor::GetWorldCentricTabColorScale

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 331 · function

```
FLinearColor FFontEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-1036678"></a>

## FFontEditor::SpawnTab_TexturePagesViewport

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 336 · function

```
TSharedRef<SDockTab> FFontEditor::SpawnTab_TexturePagesViewport(const FSpawnTabArgs & Args)
```

AST · строки 336–349

```
338 Вызывает check( Args.GetTabId().TabType == TexturePagesViewportTabId )
340 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("TexturePagesViewportTitle", "Texture Pages")) [ FontViewport.ToSharedRef() ];
346 Вызывает AddToSpawnedToolPanels( Args.GetTabId().TabType, SpawnedTab )
348 Возвращает SpawnedTab
```

<a id="sym-1036679"></a>

## FFontEditor::SpawnTab_CompositeFontEditor

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 351 · function

```
TSharedRef<SDockTab> FFontEditor::SpawnTab_CompositeFontEditor(const FSpawnTabArgs & Args)
```

AST · строки 351–364

```
353 Вызывает check( Args.GetTabId().TabType == CompositeFontEditorTabId )
355 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("CompositeFontEditorTitle", "Composite Font")) [ CompositeFontEditor.ToSharedRef() ];
361 Вызывает AddToSpawnedToolPanels( Args.GetTabId().TabType, SpawnedTab )
363 Возвращает SpawnedTab
```

<a id="sym-1036680"></a>

## FFontEditor::SpawnTab_Preview

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 366 · function

```
TSharedRef<SDockTab> FFontEditor::SpawnTab_Preview(const FSpawnTabArgs & Args)
```

AST · строки 366–379

```
368 Вызывает check( Args.GetTabId().TabType == PreviewTabId )
370 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("FontPreviewTitle", "Preview")) [ FontPreview.ToSharedRef() ];
376 Вызывает AddToSpawnedToolPanels( Args.GetTabId().TabType, SpawnedTab )
378 Возвращает SpawnedTab
```

<a id="sym-1036681"></a>

## FFontEditor::SpawnTab_Properties

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 381 · function

```
TSharedRef<SDockTab> FFontEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 381–394

```
383 Вызывает check( Args.GetTabId().TabType == PropertiesTabId )
385 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("FontPropertiesTitle", "Details")) [ FontProperties.ToSharedRef() ];
391 Вызывает AddToSpawnedToolPanels( Args.GetTabId().TabType, SpawnedTab )
393 Возвращает SpawnedTab
```

<a id="sym-1036682"></a>

## FFontEditor::SpawnTab_PageProperties

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 396 · function

```
TSharedRef<SDockTab> FFontEditor::SpawnTab_PageProperties(const FSpawnTabArgs & Args)
```

AST · строки 396–409

```
398 Вызывает check( Args.GetTabId().TabType == PagePropertiesTabId )
400 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("FontPagePropertiesTitle", "Page Details")) [ FontPageProperties.ToSharedRef() ];
406 Вызывает AddToSpawnedToolPanels( Args.GetTabId().TabType, SpawnedTab )
408 Возвращает SpawnedTab
```

<a id="sym-1036683"></a>

## FFontEditor::AddToSpawnedToolPanels

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 411 · function

```
void FFontEditor::AddToSpawnedToolPanels(const FName & TabIdentifier,const TSharedRef<SDockTab> & SpawnedTab)
```

AST · строки 411–423

```
413 Объявляет — TWeakPtr<SDockTab>* TabSpot = SpawnedToolPanels.Find(TabIdentifier);
414 Если (!TabSpot)
416   Вызывает SpawnedToolPanels.Add(TabIdentifier, SpawnedTab)
418 Иначе
420   Вызывает check(!TabSpot->IsValid())
421   Записывает в *TabSpot значение SpawnedTab
```

<a id="sym-1036684"></a>

## FFontEditor::AddReferencedObjects

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 425 · function

```
void FFontEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 425–430

```
427 Вызывает Collector.AddReferencedObject(Font)
428 Вызывает Collector.AddReferencedObject(TGAExporter)
429 Вызывает Collector.AddReferencedObject(Factory)
```

<a id="sym-1036685"></a>

## FFontEditor::OnPreviewTextChanged

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 432 · function

```
void FFontEditor::OnPreviewTextChanged(const FText & Text)
```

Передаёт управление FontPreviewWidget->SetPreviewText с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает FontPreviewWidget->SetPreviewText(Text)
```

<a id="sym-1036686"></a>

## FFontEditor::GetDrawFontScale

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 437 · function

```
TOptional<float> FFontEditor::GetDrawFontScale() const
```

Возвращает результат FontPreviewWidget->GetPreviewFontScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает FontPreviewWidget->GetPreviewFontScale()
```

<a id="sym-1036687"></a>

## FFontEditor::OnDrawFontScaleChanged

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 442 · function

```
void FFontEditor::OnDrawFontScaleChanged(float InNewValue,ETextCommit::Type CommitType)
```

Передаёт управление FontPreviewWidget->SetPreviewFontScale с аргументами InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает FontPreviewWidget->SetPreviewFontScale(InNewValue)
```

<a id="sym-1036688"></a>

## FFontEditor::GetDrawFontMetricsState

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 447 · function

```
ECheckBoxState FFontEditor::GetDrawFontMetricsState() const
```

AST · строки 447–450

```
449 Возвращает (FontPreviewWidget->GetPreviewFontMetrics()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1036689"></a>

## FFontEditor::OnDrawFontMetricsStateChanged

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 452 · function

```
void FFontEditor::OnDrawFontMetricsStateChanged(ECheckBoxState NewState)
```

Передаёт управление FontPreviewWidget->SetPreviewFontMetrics с аргументами NewState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 452–455

```
454 Вызывает FontPreviewWidget->SetPreviewFontMetrics(NewState == ECheckBoxState::Checked)
```

<a id="sym-1036690"></a>

## FFontEditor::PostUndo

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 457 · function

```
void FFontEditor::PostUndo(bool bSuccess)
```

AST · строки 457–463

```
460 Вызывает UpdateLayout()
462 Вызывает CompositeFontEditor->Refresh()
```

<a id="sym-1036691"></a>

## FFontEditor::NotifyPostChange

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 465 · function

```
void FFontEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

AST · строки 465–569

```
467 Объявляет — static const FName FontCacheTypePropertyName = GET_MEMBER_NAME_CHECKED(UFont, FontCacheType);
468 Объявляет — static const FName CompositeFontPropertyName = UFont::GetInternalCompositeFontPropertyName();
469 Объявляет — static const FName TexturePageWidthName = GET_MEMBER_NAME_CHECKED(FFontImportOptionsData, TexturePageWidth);
470 Объявляет — static const FName TexturePageMaxHeightName = GET_MEMBER_NAME_CHECKED(FFontImportOptionsData, TexturePageMaxHeight);
471 Объявляет — static const FName DistanceFieldScaleFactorName = GET_MEMBER_NAME_CHECKED(FFontImportOptionsData, DistanceFieldScaleFactor);
473 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == FontCacheTypePropertyName)
476   Объявляет — const EAppReturnType::Type DlgResult = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("ChangeCacheTypeWarningMsg", "Changing the cache type will cause this font to be reinitialized (discarding any existing data).\n\nAre you sure you want to proceed?"), LOCTEXT("ChangeCacheTypeWarningTitle", "Really change the font cache type?") );
482   Объявляет — bool bSuccessfullyChangedCacheType = false;
483   Если (DlgResult == EAppReturnType::Yes)
485     Записывает в bSuccessfullyChangedCacheType значение RecreateFontObject(Font->FontCacheType)
488   Если (bSuccessfullyChangedCacheType)
490     Вызывает CompositeFontEditor->Refresh()
493     Вызывает UpdateLayout()
494     Вызывает FontProperties->ForceRefresh()
496   Иначе
499     Выбор ветви — switch(Font->FontCacheType)
501       Ветка EFontCacheType::Offline
502         Записывает в Font->FontCacheType значение EFontCacheType::Runtime
503         Выходит из ближайшего цикла или switch — break;
505       Ветка EFontCacheType::Runtime
506         Записывает в Font->FontCacheType значение EFontCacheType::Offline
507         Выходит из ближайшего цикла или switch — break;
509       Ветка default
510         Выходит из ближайшего цикла или switch — break;
515 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == DistanceFieldScaleFactorName)
517   Объявляет — const uint32 SignedInt32NumBits = 31;
518   Объявляет — const uint32 Log2TexturePageWidth = FMath::CeilLogTwo(Font->ImportOptions.TexturePageWidth);
519   Объявляет — const uint32 Log2TexturePageMaxHeight = FMath::CeilLogTwo(Font->ImportOptions.TexturePageMaxHeight);
520   Объявляет — const uint32 Log2BytesPerPixel = 2;
522   Объявляет — const int32 MaxDistanceFieldScaleFactor = 1 << ((SignedInt32NumBits - Log2BytesPerPixel - Log2TexturePageWidth - Log2TexturePageMaxHeight) / 2);
523   Если (Font->ImportOptions.DistanceFieldScaleFactor > MaxDistanceFieldScaleFactor)
525     Записывает в Font->ImportOptions.DistanceFieldScaleFactor значение MaxDistanceFieldScaleFactor
529 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == TexturePageWidthName)
531   Объявляет — const uint32 SignedInt32NumBits = 31;
532   Объявляет — const uint32 Log2DistanceFieldScaleFactor = FMath::Max(1U, FMath::CeilLogTwo(Font->ImportOptions.DistanceFieldScaleFactor));
533   Объявляет — const uint32 Log2TexturePageMaxHeight = FMath::CeilLogTwo(Font->ImportOptions.TexturePageMaxHeight);
534   Объявляет — const uint32 Log2BytesPerPixel = 2;
536   Объявляет — const int32 MaxTexturePageWidth = 1 << (SignedInt32NumBits - Log2BytesPerPixel - 2 * Log2DistanceFieldScaleFactor - Log2TexturePageMaxHeight);
537   Если (Font->ImportOptions.TexturePageWidth > MaxTexturePageWidth)
539     Записывает в Font->ImportOptions.TexturePageWidth значение MaxTexturePageWidth
543 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == TexturePageMaxHeightName)
545   Объявляет — const uint32 SignedInt32NumBits = 31;
546   Объявляет — const uint32 Log2DistanceFieldScaleFactor = FMath::Max(1U, FMath::CeilLogTwo(Font->ImportOptions.DistanceFieldScaleFactor));
547   Объявляет — const uint32 Log2TexturePageWidth = FMath::CeilLogTwo(Font->ImportOptions.TexturePageWidth);
548   Объявляет — const uint32 Log2BytesPerPixel = 2;
550   Объявляет — const int32 MaxTexturePageMaxHeight = 1 << (SignedInt32NumBits - Log2BytesPerPixel - 2 * Log2DistanceFieldScaleFactor - Log2TexturePageWidth);
551   Если (Font->ImportOptions.TexturePageMaxHeight > MaxTexturePageMaxHeight)
553     Записывает в Font->ImportOptions.TexturePageMaxHeight значение MaxTexturePageMaxHeight
558 Если (PropertyThatChanged && PropertyThatChanged->GetHead()->GetValue()->GetFName() == CompositeFontPropertyName)
560   Вызывает CompositeFontEditor->Refresh()
563 Если (Font->FontCacheType == EFontCacheType::Offline)
565   Вызывает FontViewport->RefreshViewport()
568 Вызывает FontPreviewWidget->RefreshViewport()
```

<a id="sym-1036692"></a>

## FFontEditor::UpdateLayout

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 571 · function

```
void FFontEditor::UpdateLayout()
```

AST · строки 571–610

```
573 Если (CurrentEditorLayout.IsSet() && CurrentEditorLayout.GetValue() == Font->FontCacheType)
575   Завершает вызов без значения
578 Объявляет — auto CloseTab = [this](const FName& TabName) { TWeakPtr<SDockTab>* const FoundExistingTab = SpawnedToolPanels.Find(TabName); if(FoundExistingTab) { TSharedPtr<SDockTab> ExistingTab = FoundExistingTab->Pin(); if(ExistingTab.IsValid()) { ExistingTab->RequestCloseTab(); } } };
591 Выбор ветви — switch(Font->FontCacheType)
593   Ветка EFontCacheType::Offline
594     Вызывает TabManager->TryInvokeTab(TexturePagesViewportTabId)
595     Вызывает TabManager->TryInvokeTab(PagePropertiesTabId)
596     Вызывает CloseTab(CompositeFontEditorTabId)
597     Выходит из ближайшего цикла или switch — break;
599   Ветка EFontCacheType::Runtime
600     Вызывает TabManager->TryInvokeTab(CompositeFontEditorTabId)
601     Вызывает CloseTab(TexturePagesViewportTabId)
602     Вызывает CloseTab(PagePropertiesTabId)
603     Выходит из ближайшего цикла или switch — break;
605   Ветка default
606     Выходит из ближайшего цикла или switch — break;
609 Записывает в CurrentEditorLayout значение Font->FontCacheType
```

<a id="sym-1036693"></a>

## FFontEditor::UpdateLayout::__anon2ba958610102

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 579 · function

```
FFontEditor::UpdateLayout::__anon2ba958610102(const FName& TabName)
```

Лямбда AST · строки 579–589

```
578 Захват лямбды — [this]
580 Объявляет — TWeakPtr<SDockTab>* const FoundExistingTab = SpawnedToolPanels.Find(TabName);
581 Если (FoundExistingTab)
583   Объявляет — TSharedPtr<SDockTab> ExistingTab = FoundExistingTab->Pin();
584   Если (ExistingTab.IsValid())
586     Вызывает ExistingTab->RequestCloseTab()
```

<a id="sym-1036694"></a>

## FFontEditor::GetTabSpawnerMenuType

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 612 · function

```
ETabSpawnerMenuType::Type FFontEditor::GetTabSpawnerMenuType(FName InTabName) const
```

AST · строки 612–621

```
614 Если ( (Font->FontCacheType == EFontCacheType::Offline && (InTabName == CompositeFontEditorTabId)) || (Font->FontCacheType == EFontCacheType::Runtime && (InTabName == TexturePagesViewportTabId || InTabName == PagePropertiesTabId)))
617   Возвращает ETabSpawnerMenuType::Hidden
620 Возвращает ETabSpawnerMenuType::Enabled
```

<a id="sym-1036695"></a>

## FFontEditor::CreateInternalWidgets

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 623 · function

```
void FFontEditor::CreateInternalWidgets()
```

AST · строки 623–692

```
625 Записывает в FontViewport значение SNew(SFontEditorViewport) .FontEditor(SharedThis(this))
629 Записывает в CompositeFontEditor значение SNew(SCompositeFontEditor) .FontEditor(SharedThis(this))
633 Записывает в FontPreview значение SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SAssignNew(FontPreviewWidget, SFontEditorViewport) .FontEditor(SharedThis(this)) .IsPreview(true) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SAssignNew(FontPreviewText, SEditableTextBox) .Text(LOCTEXT("DefaultPreviewText", "The quick brown fox jumps over the lazy dog")) .SelectAllTextWhenFocused(true) .OnTextChanged(this, &FFontEditor::OnPreviewTextChanged) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SNumericEntryBox<float>) .Value(this, &FFontEditor::GetDrawFontScale) .MinValue(1.f) .MaxValue(10.f) .OnValueCommitted(this, &FFontEditor::OnDrawFontScaleChanged) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SCheckBox) .IsChecked(this, &FFontEditor::GetDrawFontMetricsState) .OnCheckStateChanged(this, &FFontEditor::OnDrawFontMetricsStateChanged) .ToolTipText(LOCTEXT("DrawFontMetricsToolTip", "Draw the font metrics (line height, glyph bounding boxes, and base-line) as part of the preview?")) [ SNew(STextBlock) .Text(LOCTEXT("DrawFontMetricsLabel", "Draw Font Metrics")) ] ] ]
682 Объявляет — FDetailsViewArgs Args;
683 Записывает в Args.bHideSelectionTip значение true
684 Записывает в Args.NotifyHook значение this
686 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
687 Записывает в FontProperties значение PropertyModule.CreateDetailView(Args)
688 Записывает в FontPageProperties значение PropertyModule.CreateDetailView(Args)
690 Вызывает FontProperties->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateRaw(this, &FFontEditor::GetIsPropertyVisible))
691 Вызывает FontProperties->SetObject( Font )
```

<a id="sym-1036696"></a>

## FFontEditor::ExtendToolbar

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 694 · function

```
void FFontEditor::ExtendToolbar()
```

AST · строки 694–732

```
696 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("FontImportExport"); { ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().Update); ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().UpdateAll); ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().ExportPage); ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().ExportAllPages); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("FontPreviewer"); { ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().FontBackgroundColor); ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().FontForegroundColor); } ToolbarBuilder.EndSection(); } }
718 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
720 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic( &Local::FillToolbar ) )
727 Вызывает AddToolbarExtender(ToolbarExtender)
730 Объявляет — IFontEditorModule* FontEditorModule = &FModuleManager::LoadModuleChecked<IFontEditorModule>("FontEditor");
731 Вызывает AddToolbarExtender(FontEditorModule->GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1036697"></a>

## FFontEditor::ExtendToolbar::Local::FillToolbar

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 698 · function

```
void FFontEditor::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 698–715

```
700 Вызывает ToolbarBuilder.BeginSection("FontImportExport")
702 Вызывает ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().Update)
703 Вызывает ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().UpdateAll)
704 Вызывает ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().ExportPage)
705 Вызывает ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().ExportAllPages)
707 Вызывает ToolbarBuilder.EndSection()
709 Вызывает ToolbarBuilder.BeginSection("FontPreviewer")
711 Вызывает ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().FontBackgroundColor)
712 Вызывает ToolbarBuilder.AddToolBarButton(FFontEditorCommands::Get().FontForegroundColor)
714 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-1036698"></a>

## FFontEditor::BindCommands

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 734 · function

```
void FFontEditor::BindCommands()
```

AST · строки 734–767

```
736 Объявляет — const FFontEditorCommands& Commands = FFontEditorCommands::Get();
738 Вызывает ToolkitCommands->MapAction( Commands.Update, FExecuteAction::CreateSP(this, &FFontEditor::OnUpdate), FCanExecuteAction::CreateSP(this, &FFontEditor::OnUpdateEnabled))
743 Вызывает ToolkitCommands->MapAction( Commands.UpdateAll, FExecuteAction::CreateSP(this, &FFontEditor::OnUpdateAll), FCanExecuteAction::CreateSP(this, &FFontEditor::OnUpdateAllEnabled))
748 Вызывает ToolkitCommands->MapAction( Commands.ExportPage, FExecuteAction::CreateSP(this, &FFontEditor::OnExport), FCanExecuteAction::CreateSP(this, &FFontEditor::OnExportEnabled))
753 Вызывает ToolkitCommands->MapAction( Commands.ExportAllPages, FExecuteAction::CreateSP(this, &FFontEditor::OnExportAll), FCanExecuteAction::CreateSP(this, &FFontEditor::OnExportAllEnabled))
758 Вызывает ToolkitCommands->MapAction( Commands.FontBackgroundColor, FExecuteAction::CreateSP(this, &FFontEditor::OnBackgroundColor), FCanExecuteAction::CreateSP(this, &FFontEditor::OnBackgroundColorEnabled))
763 Вызывает ToolkitCommands->MapAction( Commands.FontForegroundColor, FExecuteAction::CreateSP(this, &FFontEditor::OnForegroundColor), FCanExecuteAction::CreateSP(this, &FFontEditor::OnForegroundColorEnabled))
```

<a id="sym-1036699"></a>

## FFontEditor::OnUpdate

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 769 · function

```
void FFontEditor::OnUpdate()
```

AST · строки 769–812

```
771 Объявляет — int32 CurrentSelectedPage = FontViewport->GetCurrentSelectedPage();
773 Если (CurrentSelectedPage > INDEX_NONE)
775   Объявляет — TArray<FString> OpenFilenames;
776   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
777   Объявляет — bool bOpened = false;
778   Если ( DesktopPlatform )
780     Записывает в bOpened значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ImportDialogTitle", "Import").ToString(), LastPath, TEXT(""), TEXT("TGA Files (*.tga)|*.tga"), EFileDialogFlags::None, OpenFilenames )
791   Если (bOpened)
793     Записывает в LastPath значение FPaths::GetPath(OpenFilenames[0])
795     Если (ImportPage(CurrentSelectedPage, *OpenFilenames[0]) == false)
797       Объявляет — FFormatNamedArguments Args;
798       Вызывает Args.Add( TEXT("CurrentPageNumber"), CurrentSelectedPage )
799       Вызывает Args.Add( TEXT("Filename"), FText::FromString( OpenFilenames[0] ) )
802       Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("FailedToUpdateFontPage", "Failed to update the font page ({CurrentPageNumber}) with texture ({Filename})"), Args ) )
806   Вызывает GEditor->GetSelectedObjects()->DeselectAll()
807   Вызывает GEditor->GetSelectedObjects()->Select(Font->Textures[CurrentSelectedPage])
809   Вызывает FontViewport->RefreshViewport()
810   Вызывает FontPreviewWidget->RefreshViewport()
```

<a id="sym-1036700"></a>

## FFontEditor::OnUpdateEnabled

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 814 · function

```
bool FFontEditor::OnUpdateEnabled() const
```

AST · строки 814–817

```
816 Возвращает Font->FontCacheType == EFontCacheType::Offline && FontViewport->GetCurrentSelectedPage() != INDEX_NONE
```

<a id="sym-1036701"></a>

## FFontEditor::OnUpdateAll

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 819 · function

```
void FFontEditor::OnUpdateAll()
```

AST · строки 819–865

```
821 Объявляет — int32 CurrentSelectedPage = FontViewport->GetCurrentSelectedPage();
824 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
825 Если ( DesktopPlatform )
827   Объявляет — FString FolderName;
828   Объявляет — const FString Title = FText::Format( NSLOCTEXT("UnrealEd", "Save_F", "Save: {0}"), FText::FromString(Font->GetName()) ).ToString();
829   Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), Title, LastPath, FolderName );
836   Если ( bFolderSelected )
838     Записывает в LastPath значение FolderName
840     Цикл — for (int32 Index = 0; Index < Font->Textures.Num(); ++Index)
843       Объявляет — FString FileName = FString::Printf(TEXT("%s/%s_Page_%d.tga"), *LastPath, *Font->GetName(), Index);
844       Если (ImportPage(Index, *FileName) == false)
846         Объявляет — FFormatNamedArguments Args;
847         Вызывает Args.Add( TEXT("CurrentPageNumber"), Index )
848         Вызывает Args.Add( TEXT("Filename"), FText::FromString( FileName ) )
851         Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("FailedToUpdateFontPage", "Failed to update the font page ({CurrentPageNumber}) with texture ({Filename})"), Args ) )
857 Вызывает GEditor->GetSelectedObjects()->DeselectAll()
858 Если (CurrentSelectedPage != INDEX_NONE)
860   Вызывает GEditor->GetSelectedObjects()->Select(Font->Textures[CurrentSelectedPage])
863 Вызывает FontViewport->RefreshViewport()
864 Вызывает FontPreviewWidget->RefreshViewport()
```

<a id="sym-1036702"></a>

## FFontEditor::OnUpdateAllEnabled

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 867 · function

```
bool FFontEditor::OnUpdateAllEnabled() const
```

Результат определяет оператор == для левого операнда Font->FontCacheType и правого операнда EFontCacheType::Offline.

AST · строки 867–870

```
869 Возвращает Font->FontCacheType == EFontCacheType::Offline
```

<a id="sym-1036703"></a>

## FFontEditor::OnExport

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 872 · function

```
void FFontEditor::OnExport()
```

AST · строки 872–902

```
874 Объявляет — int32 CurrentSelectedPage = FontViewport->GetCurrentSelectedPage();
876 Если (CurrentSelectedPage > INDEX_NONE)
879   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
880   Если ( DesktopPlatform )
882     Объявляет — FString FolderName;
883     Объявляет — const FString Title = FText::Format( NSLOCTEXT("UnrealEd", "Save_F", "Save: {0}"), FText::FromString(Font->GetName()) ).ToString();
884     Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), Title, LastPath, FolderName );
891     Если ( bFolderSelected )
893       Записывает в LastPath значение FolderName
895       Объявляет — FString FileName = FString::Printf(TEXT("%s/%s_Page_%d.tga"), *LastPath, *Font->GetName(), CurrentSelectedPage);
898       Вызывает UExporter::ExportToFile(Font->Textures[CurrentSelectedPage], TGAExporter, *FileName, false)
```

<a id="sym-1036704"></a>

## FFontEditor::OnExportEnabled

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 904 · function

```
bool FFontEditor::OnExportEnabled() const
```

AST · строки 904–907

```
906 Возвращает Font->FontCacheType == EFontCacheType::Offline && FontViewport->GetCurrentSelectedPage() != INDEX_NONE
```

<a id="sym-1036705"></a>

## FFontEditor::OnExportAll

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 909 · function

```
void FFontEditor::OnExportAll()
```

AST · строки 909–938

```
912 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
913 Если ( DesktopPlatform )
915   Объявляет — FString FolderName;
916   Объявляет — const FString Title = FText::Format( NSLOCTEXT("UnrealEd", "Save_F", "Save: {0}"), FText::FromString(Font->GetName()) ).ToString();
917   Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), Title, LastPath, FolderName );
924   Если ( bFolderSelected )
926     Записывает в LastPath значение FolderName
928     Цикл — for (int32 Index = 0; Index < Font->Textures.Num(); ++Index)
931       Объявляет — FString FileName = FString::Printf(TEXT("%s/%s_Page_%d.tga"), *LastPath, *Font->GetName(), Index);
934       Вызывает UExporter::ExportToFile(Font->Textures[Index], TGAExporter, *FileName, false)
```

<a id="sym-1036706"></a>

## FFontEditor::OnExportAllEnabled

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 940 · function

```
bool FFontEditor::OnExportAllEnabled() const
```

Результат определяет оператор == для левого операнда Font->FontCacheType и правого операнда EFontCacheType::Offline.

AST · строки 940–943

```
942 Возвращает Font->FontCacheType == EFontCacheType::Offline
```

<a id="sym-1036707"></a>

## FFontEditor::OnBackgroundColor

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 945 · function

```
void FFontEditor::OnBackgroundColor()
```

AST · строки 945–965

```
947 Объявляет — TWeakPtr<SFontEditorViewport> WeakFontPreviewWidget = FontPreviewWidget;
949 Объявляет — FColorPickerArgs PickerArgs;
950 Записывает в PickerArgs.bIsModal значение true
951 Записывает в PickerArgs.ParentWidget значение FontPreview
952 Записывает в PickerArgs.bUseAlpha значение true
953 Записывает в PickerArgs.bClampValue значение true
954 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create( TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma) )
955 Записывает в PickerArgs.InitialColor значение FontPreviewWidget->GetPreviewBackgroundColor()
956 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateLambda([WeakFontPreviewWidget](FLinearColor NewValue) { if (TSharedPtr<SFontEditorViewport> PinnedWidget = WeakFontPreviewWidget.Pin()) { PinnedWidget->SetPreviewBackgroundColor(NewValue.ToFColorSRGB()); } })
964 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-1036708"></a>

## FFontEditor::OnBackgroundColor::__anon2ba958610202

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 957 · function

```
FFontEditor::OnBackgroundColor::__anon2ba958610202(FLinearColor NewValue)
```

Лямбда AST · строки 957–962

```
956 Захват лямбды — [WeakFontPreviewWidget]
958 Если (TSharedPtr<SFontEditorViewport> PinnedWidget = WeakFontPreviewWidget.Pin())
960   Вызывает PinnedWidget->SetPreviewBackgroundColor(NewValue.ToFColorSRGB())
```

<a id="sym-1036709"></a>

## FFontEditor::OnBackgroundColorEnabled

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 967 · function

```
bool FFontEditor::OnBackgroundColorEnabled() const
```

AST · строки 967–971

```
969 Объявляет — const TWeakPtr<SDockTab>* PreviewTab = SpawnedToolPanels.Find( PreviewTabId );
970 Возвращает PreviewTab && PreviewTab->IsValid()
```

<a id="sym-1036710"></a>

## FFontEditor::OnForegroundColor

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 973 · function

```
void FFontEditor::OnForegroundColor()
```

AST · строки 973–992

```
975 Объявляет — TWeakPtr<SFontEditorViewport> WeakFontPreviewWidget = FontPreviewWidget;
977 Объявляет — FColorPickerArgs PickerArgs;
978 Записывает в PickerArgs.bIsModal значение true
979 Записывает в PickerArgs.ParentWidget значение FontPreview
980 Записывает в PickerArgs.bUseAlpha значение true
981 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create( TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma) )
982 Записывает в PickerArgs.InitialColor значение FontPreviewWidget->GetPreviewForegroundColor()
983 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateLambda([WeakFontPreviewWidget](FLinearColor NewValue) { if (TSharedPtr<SFontEditorViewport> PinnedWidget = WeakFontPreviewWidget.Pin()) { PinnedWidget->SetPreviewForegroundColor(NewValue.ToFColorSRGB()); } })
991 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-1036711"></a>

## FFontEditor::OnForegroundColor::__anon2ba958610302

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 984 · function

```
FFontEditor::OnForegroundColor::__anon2ba958610302(FLinearColor NewValue)
```

Лямбда AST · строки 984–989

```
983 Захват лямбды — [WeakFontPreviewWidget]
985 Если (TSharedPtr<SFontEditorViewport> PinnedWidget = WeakFontPreviewWidget.Pin())
987   Вызывает PinnedWidget->SetPreviewForegroundColor(NewValue.ToFColorSRGB())
```

<a id="sym-1036712"></a>

## FFontEditor::OnForegroundColorEnabled

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 994 · function

```
bool FFontEditor::OnForegroundColorEnabled() const
```

AST · строки 994–998

```
996 Объявляет — const TWeakPtr<SDockTab>* PreviewTab = SpawnedToolPanels.Find( PreviewTabId );
997 Возвращает PreviewTab && PreviewTab->IsValid()
```

<a id="sym-1036713"></a>

## FFontEditor::OnPostReimport

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 1000 · function

```
void FFontEditor::OnPostReimport(UObject * InObject,bool bSuccess)
```

AST · строки 1000–1013

```
1003 Если ( InObject != Font )
1005   Завершает вызов без значения
1008 Если ( bSuccess )
1010   Вызывает FontViewport->RefreshViewport()
1011   Вызывает FontPreviewWidget->RefreshViewport()
```

<a id="sym-1036714"></a>

## FFontEditor::OnObjectPropertyChanged

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 1015 · function

```
void FFontEditor::OnObjectPropertyChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1015–1029

```
1017 Если (Cast<UFont>(InObject))
1020   Вызывает FSlateApplicationBase::Get().InvalidateAllWidgets(false)
1021   Операция — GSlateLayoutGeneration++
1024 Если (Cast<UFontFace>(InObject))
1027   Вызывает CompositeFontEditor->Refresh()
```

<a id="sym-1036715"></a>

## FFontEditor::ImportPage

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 1031 · function

```
bool FFontEditor::ImportPage(int32 PageNum,const TCHAR * FileName)
```

AST · строки 1031–1085

```
1033 Объявляет — bool bSuccess = false;
1034 Объявляет — TArray<uint8> Data;
1037 Если (FFileHelper::LoadFileToArray(Data, FileName))
1040   Объявляет — const uint8* DataPtr = Data.GetData();
1043   Объявляет — UTexture2D* NewPage = (UTexture2D*)Factory->FactoryCreateBinary(UTexture2D::StaticClass(), Font, NAME_None, RF_Public, NULL, TEXT("TGA"), DataPtr, DataPtr + Data.Num(), GWarn);
1045   Если (NewPage != NULL && Font->Textures.IsValidIndex(PageNum))
1047     Объявляет — UTexture2D* Texture = Font->Textures[PageNum];
1050     Если (Texture->Source.GetSizeX() == NewPage->Source.GetSizeX() && Texture->Source.GetSizeY() == NewPage->Source.GetSizeY())
1053       Записывает в NewPage->CompressionNoAlpha значение Texture->CompressionNoAlpha
1054       Записывает в NewPage->CompressionNone значение Texture->CompressionNone
1055       Записывает в NewPage->MipGenSettings значение Texture->MipGenSettings
1056       Записывает в NewPage->CompressionNoAlpha значение Texture->CompressionNoAlpha
1057       Записывает в NewPage->NeverStream значение Texture->NeverStream
1058       Записывает в NewPage->CompressionSettings значение Texture->CompressionSettings
1059       Записывает в NewPage->Filter значение Texture->Filter
1062       Вызывает NewPage->PostEditChange()
1065       Записывает в Font->Textures[PageNum] значение NewPage
1068       Вызывает Font->MarkPackageDirty()
1070     Иначе
1073       Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("UpdateDoesNotMatch", "The updated image ({0}) does not match the original's size"), FText::FromString( FileName ) ) )
1076     Записывает в bSuccess значение true
1078   Иначе
1078     Если (!Font->Textures.IsValidIndex(PageNum))
1080       Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("FailedToImportFontPage", "Tried to import an invalid page number."))
1084 Возвращает bSuccess
```

<a id="sym-1036716"></a>

## FFontEditor::OnObjectReimported

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 1087 · function

```
void FFontEditor::OnObjectReimported(UObject * InObject)
```

AST · строки 1087–1098

```
1090 Если (Font == InObject)
1092   Записывает в Font значение Cast<UFont>(InObject)
1094   Объявляет — TArray< UObject* > ObjectList;
1095   Вызывает ObjectList.Add(InObject)
1096   Вызывает FontProperties->SetObjects(ObjectList)
```

<a id="sym-1036717"></a>

## FFontEditor::RecreateFontObject

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 1100 · function

```
bool FFontEditor::RecreateFontObject(const EFontCacheType NewCacheType)
```

AST · строки 1100–1141

```
1102 Объявляет — bool bSuccess = false;
1104 Объявляет — UFactory* FontFactoryPtr = nullptr;
1106 Выбор ветви — switch(NewCacheType)
1108   Ветка EFontCacheType::Offline
1110     Записывает в FontFactoryPtr значение NewObject<UTrueTypeFontFactory>()
1111     Выходит из ближайшего цикла или switch — break;
1113   Ветка EFontCacheType::Runtime
1115     Записывает в FontFactoryPtr значение NewObject<UFontFactory>()
1116     Выходит из ближайшего цикла или switch — break;
1118   Ветка default
1119     Выходит из ближайшего цикла или switch — break;
1122 Если (FontFactoryPtr && FontFactoryPtr->ConfigureProperties())
1124   Объявляет — bool OutCanceled = false;
1125   Если (FontFactoryPtr->ImportObject(Font->GetClass(), Font->GetOuter(), *Font->GetName(), RF_Public | RF_Standalone, TEXT(""), nullptr, OutCanceled) != nullptr)
1127     Записывает в bSuccess значение true
1131 Если (bSuccess)
1133   Вызывает Font->PostEditChange()
1134   Вызывает GEditor->BroadcastObjectReimported(Font)
1138 Вызывает FReimportManager::Instance()->OnPostReimport().Broadcast(Font, bSuccess)
1140 Возвращает bSuccess
```

<a id="sym-1036718"></a>

## FFontEditor::GetIsPropertyVisible

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 1143 · function

```
bool FFontEditor::GetIsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 1143–1153

```
1145 Объявляет — static const FName CategoryFName = "Category";
1146 Объявляет — const FString& CategoryValue = PropertyAndParent.Property.GetMetaData(CategoryFName);
1149 Объявляет — const FString CategoryToExclude = (Font->FontCacheType == EFontCacheType::Offline) ? TEXT("RuntimeFont") : TEXT("OfflineFont");
1152 Возвращает CategoryValue != CategoryToExclude
```

<a id="sym-1036719"></a>

## FFontEditor::ShouldPromptForNewFilesOnReload

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 1155 · function

```
bool FFontEditor::ShouldPromptForNewFilesOnReload(const UObject & EditingObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1155–1158

```
1157 Возвращает false
```

<a id="sym-1036720"></a>

## FFontEditor::RefreshPreview

Source/Editor/FontEditor/Private/FontEditor.cpp, строка 1160 · function

```
void FFontEditor::RefreshPreview()
```

Передаёт управление FontPreviewWidget->RefreshViewport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1160–1163

```
1162 Вызывает FontPreviewWidget->RefreshViewport()
```

<a id="sym-1036721"></a>

## FFontEditor::FFontEditor

Source/Editor/FontEditor/Private/FontEditor.h, строка 42 · prototype

```
FFontEditor::FFontEditor()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036669)

<a id="sym-1036722"></a>

## FFontEditor::RegisterTabSpawners

Source/Editor/FontEditor/Private/FontEditor.h, строка 44 · prototype

```
void FFontEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036667)

<a id="sym-1036723"></a>

## FFontEditor::UnregisterTabSpawners

Source/Editor/FontEditor/Private/FontEditor.h, строка 45 · prototype

```
void FFontEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036668)

<a id="sym-1036724"></a>

## FFontEditor::~FFontEditor

Source/Editor/FontEditor/Private/FontEditor.h, строка 48 · prototype

```
FFontEditor::~FFontEditor()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036670)

Комментарий исходника

```
Destructor
```

<a id="sym-1036725"></a>

## FFontEditor::InitFontEditor

Source/Editor/FontEditor/Private/FontEditor.h, строка 51 · prototype

```
void FFontEditor::InitFontEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036671)

Комментарий исходника

```
Edits the specified Font object
```

<a id="sym-1036726"></a>

## FFontEditor::GetFont

Source/Editor/FontEditor/Private/FontEditor.h, строка 54 · prototype

```
UFont * FFontEditor::GetFont() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036672)

Комментарий исходника

```
IFontEditor interface
```

<a id="sym-1036727"></a>

## FFontEditor::SetSelectedPage

Source/Editor/FontEditor/Private/FontEditor.h, строка 55 · prototype

```
void FFontEditor::SetSelectedPage(int32 PageIdx)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036673)

<a id="sym-1036728"></a>

## FFontEditor::RefreshPreview

Source/Editor/FontEditor/Private/FontEditor.h, строка 56 · prototype

```
void FFontEditor::RefreshPreview()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036720)

<a id="sym-1036729"></a>

## FFontEditor::GetToolkitFName

Source/Editor/FontEditor/Private/FontEditor.h, строка 59 · prototype

```
FName FFontEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036674)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1036730"></a>

## FFontEditor::GetBaseToolkitName

Source/Editor/FontEditor/Private/FontEditor.h, строка 60 · prototype

```
FText FFontEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036675)

<a id="sym-1036731"></a>

## FFontEditor::GetWorldCentricTabPrefix

Source/Editor/FontEditor/Private/FontEditor.h, строка 61 · prototype

```
FString FFontEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036676)

<a id="sym-1036732"></a>

## FFontEditor::GetWorldCentricTabColorScale

Source/Editor/FontEditor/Private/FontEditor.h, строка 62 · prototype

```
FLinearColor FFontEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036677)

<a id="sym-1036733"></a>

## FFontEditor::AddReferencedObjects

Source/Editor/FontEditor/Private/FontEditor.h, строка 65 · prototype

```
void FFontEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036684)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1036734"></a>

## FFontEditor::GetReferencerName

Source/Editor/FontEditor/Private/FontEditor.h, строка 66 · function

```
FString FFontEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FFontEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает TEXT("FFontEditor")
```

<a id="sym-1036735"></a>

## FFontEditor::ShouldPromptForNewFilesOnReload

Source/Editor/FontEditor/Private/FontEditor.h, строка 72 · prototype

```
bool FFontEditor::ShouldPromptForNewFilesOnReload(const UObject & object) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036719)

Комментарий исходника

```
Called to determine if the user should be prompted for a new file if one is missing during an asset reload
```

<a id="sym-1036736"></a>

## FFontEditor::OnPreviewTextChanged

Source/Editor/FontEditor/Private/FontEditor.h, строка 76 · prototype

```
void FFontEditor::OnPreviewTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036685)

Комментарий исходника

```
Called when the preview text changes
```

<a id="sym-1036737"></a>

## FFontEditor::GetDrawFontMetricsState

Source/Editor/FontEditor/Private/FontEditor.h, строка 79 · prototype

```
ECheckBoxState FFontEditor::GetDrawFontMetricsState() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036688)

Комментарий исходника

```
Called to handle the "Draw Font Metrics" check box
```

<a id="sym-1036738"></a>

## FFontEditor::OnDrawFontMetricsStateChanged

Source/Editor/FontEditor/Private/FontEditor.h, строка 80 · prototype

```
void FFontEditor::OnDrawFontMetricsStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036689)

<a id="sym-1036739"></a>

## FFontEditor::GetDrawFontScale

Source/Editor/FontEditor/Private/FontEditor.h, строка 83 · prototype

```
TOptional<float> FFontEditor::GetDrawFontScale() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036686)

Комментарий исходника

```
Called to handle the "Draw Font Scale" numeric entry box
```

<a id="sym-1036740"></a>

## FFontEditor::OnDrawFontScaleChanged

Source/Editor/FontEditor/Private/FontEditor.h, строка 84 · prototype

```
void FFontEditor::OnDrawFontScaleChanged(float InNewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036687)

<a id="sym-1036741"></a>

## FFontEditor::PostUndo

Source/Editor/FontEditor/Private/FontEditor.h, строка 88 · prototype

```
void FFontEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036690)

Комментарий исходника

```
Handles any post undo cleanup of the GUI so that we don't have stale data being displayed.
```

<a id="sym-1036742"></a>

## FFontEditor::PostRedo

Source/Editor/FontEditor/Private/FontEditor.h, строка 89 · function

```
void FFontEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает PostUndo(bSuccess)
```

<a id="sym-1036743"></a>

## FFontEditor::NotifyPostChange

Source/Editor/FontEditor/Private/FontEditor.h, строка 94 · prototype

```
void FFontEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036691)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-1036744"></a>

## FFontEditor::UpdateLayout

Source/Editor/FontEditor/Private/FontEditor.h, строка 97 · prototype

```
void FFontEditor::UpdateLayout()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036692)

Комментарий исходника

```
Update the font editor UI based on the type of font being edited
```

<a id="sym-1036745"></a>

## FFontEditor::GetTabSpawnerMenuType

Source/Editor/FontEditor/Private/FontEditor.h, строка 100 · prototype

```
ETabSpawnerMenuType::Type FFontEditor::GetTabSpawnerMenuType(FName InTabName) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036694)

Комментарий исходника

```
Get the menu type to use for the given tab spawner
```

<a id="sym-1036746"></a>

## FFontEditor::CreateInternalWidgets

Source/Editor/FontEditor/Private/FontEditor.h, строка 103 · prototype

```
void FFontEditor::CreateInternalWidgets()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036695)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-1036747"></a>

## FFontEditor::ExtendToolbar

Source/Editor/FontEditor/Private/FontEditor.h, строка 106 · prototype

```
void FFontEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036696)

Комментарий исходника

```
Builds the toolbar widget for the font editor
```

<a id="sym-1036748"></a>

## FFontEditor::BindCommands

Source/Editor/FontEditor/Private/FontEditor.h, строка 109 · prototype

```
void FFontEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036698)

Комментарий исходника

```
Binds our UI commands to delegates
```

<a id="sym-1036749"></a>

## FFontEditor::OnUpdate

Source/Editor/FontEditor/Private/FontEditor.h, строка 112 · prototype

```
void FFontEditor::OnUpdate()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036699)

Комментарий исходника

```
Toolbar command methods
```

<a id="sym-1036750"></a>

## FFontEditor::OnUpdateEnabled

Source/Editor/FontEditor/Private/FontEditor.h, строка 113 · prototype

```
bool FFontEditor::OnUpdateEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036700)

<a id="sym-1036751"></a>

## FFontEditor::OnUpdateAll

Source/Editor/FontEditor/Private/FontEditor.h, строка 114 · prototype

```
void FFontEditor::OnUpdateAll()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036701)

<a id="sym-1036752"></a>

## FFontEditor::OnUpdateAllEnabled

Source/Editor/FontEditor/Private/FontEditor.h, строка 115 · prototype

```
bool FFontEditor::OnUpdateAllEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036702)

<a id="sym-1036753"></a>

## FFontEditor::OnExport

Source/Editor/FontEditor/Private/FontEditor.h, строка 116 · prototype

```
void FFontEditor::OnExport()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036703)

<a id="sym-1036754"></a>

## FFontEditor::OnExportEnabled

Source/Editor/FontEditor/Private/FontEditor.h, строка 117 · prototype

```
bool FFontEditor::OnExportEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036704)

<a id="sym-1036755"></a>

## FFontEditor::OnExportAll

Source/Editor/FontEditor/Private/FontEditor.h, строка 118 · prototype

```
void FFontEditor::OnExportAll()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036705)

<a id="sym-1036756"></a>

## FFontEditor::OnExportAllEnabled

Source/Editor/FontEditor/Private/FontEditor.h, строка 119 · prototype

```
bool FFontEditor::OnExportAllEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036706)

<a id="sym-1036757"></a>

## FFontEditor::OnBackgroundColor

Source/Editor/FontEditor/Private/FontEditor.h, строка 120 · prototype

```
void FFontEditor::OnBackgroundColor()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036707)

<a id="sym-1036758"></a>

## FFontEditor::OnBackgroundColorEnabled

Source/Editor/FontEditor/Private/FontEditor.h, строка 121 · prototype

```
bool FFontEditor::OnBackgroundColorEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036709)

<a id="sym-1036759"></a>

## FFontEditor::OnForegroundColor

Source/Editor/FontEditor/Private/FontEditor.h, строка 122 · prototype

```
void FFontEditor::OnForegroundColor()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036710)

<a id="sym-1036760"></a>

## FFontEditor::OnForegroundColorEnabled

Source/Editor/FontEditor/Private/FontEditor.h, строка 123 · prototype

```
bool FFontEditor::OnForegroundColorEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036712)

<a id="sym-1036761"></a>

## FFontEditor::OnPostReimport

Source/Editor/FontEditor/Private/FontEditor.h, строка 124 · prototype

```
void FFontEditor::OnPostReimport(UObject * InObject,bool bSuccess)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036713)

<a id="sym-1036762"></a>

## FFontEditor::OnObjectPropertyChanged

Source/Editor/FontEditor/Private/FontEditor.h, строка 125 · prototype

```
void FFontEditor::OnObjectPropertyChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036714)

<a id="sym-1036763"></a>

## FFontEditor::ImportPage

Source/Editor/FontEditor/Private/FontEditor.h, строка 128 · prototype

```
bool FFontEditor::ImportPage(int32 PageNum,const TCHAR * FileName)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036715)

Комментарий исходника

```
Common method for replacing a font page with a new texture
```

<a id="sym-1036764"></a>

## FFontEditor::SpawnTab_TexturePagesViewport

Source/Editor/FontEditor/Private/FontEditor.h, строка 131 · prototype

```
TSharedRef<SDockTab> FFontEditor::SpawnTab_TexturePagesViewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036678)

Комментарий исходника

```
Spawns the text pages viewport tab
```

<a id="sym-1036765"></a>

## FFontEditor::SpawnTab_CompositeFontEditor

Source/Editor/FontEditor/Private/FontEditor.h, строка 134 · prototype

```
TSharedRef<SDockTab> FFontEditor::SpawnTab_CompositeFontEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036679)

Комментарий исходника

```
Spawns the composite font editor UI
```

<a id="sym-1036766"></a>

## FFontEditor::SpawnTab_Preview

Source/Editor/FontEditor/Private/FontEditor.h, строка 137 · prototype

```
TSharedRef<SDockTab> FFontEditor::SpawnTab_Preview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036680)

Комментарий исходника

```
Spawns the preview tab
```

<a id="sym-1036767"></a>

## FFontEditor::SpawnTab_Properties

Source/Editor/FontEditor/Private/FontEditor.h, строка 140 · prototype

```
TSharedRef<SDockTab> FFontEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036681)

Комментарий исходника

```
Spawns the properties tab
```

<a id="sym-1036768"></a>

## FFontEditor::SpawnTab_PageProperties

Source/Editor/FontEditor/Private/FontEditor.h, строка 143 · prototype

```
TSharedRef<SDockTab> FFontEditor::SpawnTab_PageProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036682)

Комментарий исходника

```
Spawns the page properties tab
```

<a id="sym-1036769"></a>

## FFontEditor::AddToSpawnedToolPanels

Source/Editor/FontEditor/Private/FontEditor.h, строка 146 · prototype

```
void FFontEditor::AddToSpawnedToolPanels(const FName & TabIdentifier,const TSharedRef<SDockTab> & SpawnedTab)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036683)

Комментарий исходника

```
Caches the specified tab for later retrieval
```

<a id="sym-1036770"></a>

## FFontEditor::OnObjectReimported

Source/Editor/FontEditor/Private/FontEditor.h, строка 149 · prototype

```
void FFontEditor::OnObjectReimported(UObject * InObject)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036716)

Комментарий исходника

```
Callback when an object is reimported, handles steps needed to keep the editor up-to-date.
```

<a id="sym-1036771"></a>

## FFontEditor::RecreateFontObject

Source/Editor/FontEditor/Private/FontEditor.h, строка 152 · prototype

```
bool FFontEditor::RecreateFontObject(const EFontCacheType NewCacheType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036717)

Комментарий исходника

```
Recreate the font object so that it's using the given caching method
```

<a id="sym-1036772"></a>

## FFontEditor::GetIsPropertyVisible

Source/Editor/FontEditor/Private/FontEditor.h, строка 155 · prototype

```
bool FFontEditor::GetIsPropertyVisible(const struct FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036718)

Комментарий исходника

```
Check to see if the given property should be visible in the details panel
```

<a id="sym-1036773"></a>

## FFontEditorModule::FFontEditorModule

Source/Editor/FontEditor/Private/FontEditorModule.cpp, строка 31 · function

```
FFontEditorModule::FFontEditorModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1036774"></a>

## FFontEditorModule::StartupModule

Source/Editor/FontEditor/Private/FontEditorModule.cpp, строка 36 · function

```
void FFontEditorModule::StartupModule()
```

AST · строки 36–43

```
38 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
39 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
41 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
42 Вызывает PropertyModule.RegisterCustomClassLayout(UFontFace::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FFontFaceDetailsCustomization::MakeInstance))
```

<a id="sym-1036775"></a>

## FFontEditorModule::ShutdownModule

Source/Editor/FontEditor/Private/FontEditorModule.cpp, строка 46 · function

```
void FFontEditorModule::ShutdownModule()
```

AST · строки 46–60

```
48 Вызывает MenuExtensibilityManager.Reset()
49 Вызывает ToolBarExtensibilityManager.Reset()
51 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
53   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
55   Если (UObjectInitialized())
57     Вызывает PropertyModule.UnregisterCustomClassLayout(UFontFace::StaticClass()->GetFName())
```

<a id="sym-1036776"></a>

## FFontEditorModule::CreateFontEditor

Source/Editor/FontEditor/Private/FontEditorModule.cpp, строка 63 · function

```
TSharedRef<IFontEditor> FFontEditorModule::CreateFontEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UFont * Font)
```

AST · строки 63–68

```
65 Объявляет — TSharedRef<FFontEditor> NewFontEditor(new FFontEditor());
66 Вызывает NewFontEditor->InitFontEditor(Mode, InitToolkitHost, Font)
67 Возвращает NewFontEditor
```

<a id="sym-1036777"></a>

## FFontEditorModule::CreateFontFaceEditor

Source/Editor/FontEditor/Private/FontEditorModule.cpp, строка 71 · function

```
TSharedRef<IFontFaceEditor> FFontEditorModule::CreateFontFaceEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UFontFace * FontFace)
```

AST · строки 71–76

```
73 Объявляет — TSharedRef<FFontFaceEditor> NewFontEditor(new FFontFaceEditor());
74 Вызывает NewFontEditor->InitFontFaceEditor(Mode, InitToolkitHost, FontFace)
75 Возвращает NewFontEditor
```

<a id="sym-1036778"></a>

## FFontEditorModule::GetMenuExtensibilityManager

Source/Editor/FontEditor/Private/FontEditorModule.cpp, строка 79 · function

```
TSharedPtr<FExtensibilityManager> FFontEditorModule::GetMenuExtensibilityManager()
```

AST · строки 79–79

```
79 Возвращает MenuExtensibilityManager
```

<a id="sym-1036779"></a>

## FFontEditorModule::GetToolBarExtensibilityManager

Source/Editor/FontEditor/Private/FontEditorModule.cpp, строка 80 · function

```
TSharedPtr<FExtensibilityManager> FFontEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 80–80

```
80 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1036780"></a>

## IMPLEMENT_MODULE

Source/Editor/FontEditor/Private/FontEditorModule.cpp, строка 87 · prototype

```
IMPLEMENT_MODULE(FFontEditorModule,FontEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1036781"></a>

## FFontFaceDetailsCustomization::CustomizeDetails

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.cpp, строка 49 · function

```
void FFontFaceDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 49–161

```
51 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingEdited)
53 Объявляет — TSharedPtr<IPropertyHandle> SourceFilenamePropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, SourceFilename));
54 Вызывает SourceFilenamePropertyHandle->MarkHiddenByCustomization()
56 Объявляет — IDetailCategoryBuilder& FontFaceCategory = DetailBuilder.EditCategory("FontFace");
60 Операция — FontFaceCategory.AddCustomRow(SourceFilenamePropertyHandle->GetPropertyDisplayName()) .NameContent() [ SourceFilenamePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) .MinDesiredWidth(TOptional<float>()) .MaxDesiredWidth(TOptional<float>()) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(this, &FFontFaceDetailsCustomization::GetFontDisplayName) .ToolTipText(this, &FFontFaceDetailsCustomization::GetFontDisplayToolTip) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("FontFilePathPickerToolTip", "Choose a font file from this computer")) .OnClicked(this, &FFontFaceDetailsCustomization::OnBrowseFontPath) .ContentPadding(2.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Folder_Open) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("FontFileExportFontToolTip", "Export the font file to this computer")) .OnClicked(this, &FFontFaceDetailsCustomization::OnExportFont) .ContentPadding(2.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::File) ] ] ]
121 Если (IsSlateSdfTextFeatureEnabled())
123   Объявляет — bool bShowDistanceFieldGroups = true;
124   Если (ObjectsBeingEdited.Num() == 1)
126     Объявляет — const UFontFace* FontFace = Cast<UFontFace>(ObjectsBeingEdited[0].Get());
127     Если (FontFace && !FontFace->bEnableDistanceFieldRendering)
129       Записывает в bShowDistanceFieldGroups значение false
132   Если (bShowDistanceFieldGroups)
134     Объявляет — IDetailCategoryBuilder& DistanceFieldModeCategory = DetailBuilder.EditCategory("DistanceFieldMode");
136     Вызывает DistanceFieldModeCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, bEnableDistanceFieldRendering)))
138     Объявляет — IDetailGroup& SingleChannelResolutionGroup = DistanceFieldModeCategory.AddGroup(FName(TEXT("SingleChannelDistanceFieldResolution")), LOCTEXT("FontFaceSingleChannelDistanceFieldResolutionGroup", "Single-Channel Distance Field Resolution (px/em)"), false, true);
139     Вызывает SingleChannelResolutionGroup.AddPropertyRow(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MinDistanceFieldPpem)))
140     Вызывает SingleChannelResolutionGroup.AddPropertyRow(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MidDistanceFieldPpem)))
141     Вызывает SingleChannelResolutionGroup.AddPropertyRow(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MaxDistanceFieldPpem)))
143     Объявляет — IDetailGroup& MultiChannelResolutionGroup = DistanceFieldModeCategory.AddGroup(FName(TEXT("MultiChannelDistanceFieldResolution")), LOCTEXT("FontFaceMultiChannelDistanceFieldResolutionGroup", "Multi-Channel Distance Field Resolution (px/em)"), false, true);
144     Вызывает MultiChannelResolutionGroup.AddPropertyRow(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MinMultiDistanceFieldPpem)))
145     Вызывает MultiChannelResolutionGroup.AddPropertyRow(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MidMultiDistanceFieldPpem)))
146     Вызывает MultiChannelResolutionGroup.AddPropertyRow(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MaxMultiDistanceFieldPpem)))
149 Иначе
152   Вызывает DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, bEnableDistanceFieldRendering))->MarkHiddenByCustomization()
153   Вызывает DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MinDistanceFieldPpem))->MarkHiddenByCustomization()
154   Вызывает DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MidDistanceFieldPpem))->MarkHiddenByCustomization()
155   Вызывает DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MaxDistanceFieldPpem))->MarkHiddenByCustomization()
156   Вызывает DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MinMultiDistanceFieldPpem))->MarkHiddenByCustomization()
157   Вызывает DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MidMultiDistanceFieldPpem))->MarkHiddenByCustomization()
158   Вызывает DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, MaxMultiDistanceFieldPpem))->MarkHiddenByCustomization()
159   Вызывает DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFontFace, PlatformRasterizationModeOverrides))->MarkHiddenByCustomization()
```

<a id="sym-1036782"></a>

## FFontFaceDetailsCustomization::GetFontDisplayName

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.cpp, строка 163 · function

```
FText FFontFaceDetailsCustomization::GetFontDisplayName() const
```

AST · строки 163–175

```
165 Если (ObjectsBeingEdited.Num() == 1)
167   Объявляет — const UFontFace* FontFace = Cast<UFontFace>(ObjectsBeingEdited[0].Get());
168   Если (FontFace && !FontFace->SourceFilename.IsEmpty())
170     Возвращает FText::FromString(FPaths::GetCleanFilename(FontFace->SourceFilename))
174 Возвращает FText::GetEmpty()
```

<a id="sym-1036783"></a>

## FFontFaceDetailsCustomization::GetFontDisplayToolTip

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.cpp, строка 177 · function

```
FText FFontFaceDetailsCustomization::GetFontDisplayToolTip() const
```

AST · строки 177–189

```
179 Если (ObjectsBeingEdited.Num() == 1)
181   Объявляет — const UFontFace* FontFace = Cast<UFontFace>(ObjectsBeingEdited[0].Get());
182   Если (FontFace && !FontFace->SourceFilename.IsEmpty())
184     Возвращает FText::FromString(FontFace->SourceFilename)
188 Возвращает FText::GetEmpty()
```

<a id="sym-1036784"></a>

## FFontFaceDetailsCustomization::OnBrowseFontPath

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.cpp, строка 191 · function

```
FReply FFontFaceDetailsCustomization::OnBrowseFontPath()
```

AST · строки 191–215

```
193 Объявляет — IDesktopPlatform* const DesktopPlatform = FDesktopPlatformModule::Get();
195 Если (DesktopPlatform)
197   Объявляет — const FString DefaultPath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN);
199   Объявляет — TArray<FString> OutFiles;
200   Если (DesktopPlatform->OpenFileDialog( nullptr, LOCTEXT("FontPickerTitle", "Choose a font file...").ToString(), DefaultPath, TEXT(""), Private::FileTypes, EFileDialogFlags::None, OutFiles ))
210     Вызывает OnFontPathPicked(OutFiles[0])
214 Возвращает FReply::Handled()
```

<a id="sym-1036785"></a>

## FFontFaceDetailsCustomization::OnExportFont

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.cpp, строка 217 · function

```
FReply FFontFaceDetailsCustomization::OnExportFont()
```

AST · строки 217–252

```
219 Объявляет — IDesktopPlatform* const DesktopPlatform = FDesktopPlatformModule::Get();
220 Если (DesktopPlatform)
222   Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
224   Перебор — for (const TWeakObjectPtr<UObject>& ObjectBeingEdited : ObjectsBeingEdited)
226     Объявляет — UFontFace* FontFace = Cast<UFontFace>(ObjectBeingEdited.Get());
227     Если (FontFace)
229       Объявляет — const FString CurrentFilename = FPaths::GetBaseFilename(FontFace->SourceFilename);
230       Объявляет — const FText Title = FText::Format(LOCTEXT("FontFace_ExportFontFileDialogTitle", "Export font '{0}'..."), FText::FromString(CurrentFilename));
232       Объявляет — TArray<FString> OutFilenames;
233       Вызывает DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, Title.ToString(), (FontFace->SourceFilename.IsEmpty()) ? TEXT("") : FPaths::GetPath(FontFace->SourceFilename), (CurrentFilename.IsEmpty()) ? TEXT("") : CurrentFilename + TEXT(".ttf"), Private::FileTypes, EFileDialogFlags::None, OutFilenames )
243       Если (!OutFilenames.IsEmpty())
245         Вызывает FFileHelper::SaveArrayToFile(FontFace->FontFaceData.Get().GetData(), *OutFilenames[0])
251 Возвращает FReply::Handled()
```

<a id="sym-1036786"></a>

## FFontFaceDetailsCustomization::OnFontPathPicked

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.cpp, строка 254 · function

```
void FFontFaceDetailsCustomization::OnFontPathPicked(const FString & InNewFontFilename)
```

AST · строки 254–277

```
256 Объявляет — TArray<uint8> FontData;
257 Вызывает FFileHelper::LoadFileToArray(FontData, *InNewFontFilename)
259 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetFontFile", "Set Font File"));
261 Перебор — for (const TWeakObjectPtr<UObject>& ObjectBeingEdited : ObjectsBeingEdited)
263   Объявляет — UFontFace* FontFace = Cast<UFontFace>(ObjectBeingEdited.Get());
264   Если (FontFace)
266     Вызывает FontFace->Modify()
267     Записывает в FontFace->SourceFilename значение InNewFontFilename
268     Записывает в FontFace->FontFaceData значение FFontFaceData::MakeFontFaceData(MoveTemp(FontData))
269     Вызывает FontFace->CacheSubFaces()
270     Вызывает FontFace->PostEditChange()
274 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(InNewFontFilename))
276 Вызывает FSlateApplication::Get().GetRenderer()->FlushFontCache(TEXT("FFontFaceDetailsCustomization::OnFontPathPicked"))
```

<a id="sym-1036787"></a>

## FFontFaceDetailsCustomization::MakeInstance

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.h, строка 22 · function

```
TSharedRef<IDetailCustomization> FFontFaceDetailsCustomization::MakeInstance()
```

AST · строки 22–25

```
24 Возвращает MakeShareable(new FFontFaceDetailsCustomization())
```

<a id="sym-1036788"></a>

## FFontFaceDetailsCustomization::CustomizeDetails

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.h, строка 28 · prototype

```
void FFontFaceDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036781)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1036789"></a>

## FFontFaceDetailsCustomization::GetFontDisplayName

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.h, строка 32 · prototype

```
FText FFontFaceDetailsCustomization::GetFontDisplayName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036782)

Комментарий исходника

```
Get the leaf name of the font to show in the UI.
```

<a id="sym-1036790"></a>

## FFontFaceDetailsCustomization::GetFontDisplayToolTip

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.h, строка 35 · prototype

```
FText FFontFaceDetailsCustomization::GetFontDisplayToolTip() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036783)

Комментарий исходника

```
Get the full name of the font to show in the tooltip.
```

<a id="sym-1036791"></a>

## FFontFaceDetailsCustomization::OnBrowseFontPath

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.h, строка 38 · prototype

```
FReply FFontFaceDetailsCustomization::OnBrowseFontPath()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036784)

Комментарий исходника

```
Called in response to the user wanting to pick a new font file.
```

<a id="sym-1036792"></a>

## FFontFaceDetailsCustomization::OnExportFont

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.h, строка 41 · prototype

```
FReply FFontFaceDetailsCustomization::OnExportFont()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036785)

Комментарий исходника

```
Called in response to the user wanting to export the font to a file.
```

<a id="sym-1036793"></a>

## FFontFaceDetailsCustomization::OnFontPathPicked

Source/Editor/FontEditor/Private/FontFaceDetailsCustomization.h, строка 44 · prototype

```
void FFontFaceDetailsCustomization::OnFontPathPicked(const FString & InNewFontFilename)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036786)

Комментарий исходника

```
Called in response to a new font file being picked.
```

<a id="sym-1036794"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFontFaceEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1036795"></a>

## FFontFaceEditor::RegisterTabSpawners

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 39 · function

```
void FFontFaceEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 39–55

```
41 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_FontFaceEditor", "Font Face Editor"))
42 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
44 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
46 Вызывает InTabManager->RegisterTabSpawner( PreviewTabId, FOnSpawnTab::CreateSP(this, &FFontFaceEditor::SpawnTab_Preview) ) .SetDisplayName( LOCTEXT("PreviewTab", "Preview") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "FontEditor.Tabs.Preview"))
51 Вызывает InTabManager->RegisterTabSpawner( PropertiesTabId, FOnSpawnTab::CreateSP(this, &FFontFaceEditor::SpawnTab_Properties) ) .SetDisplayName( LOCTEXT("PropertiesTabId", "Details") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-1036796"></a>

## FFontFaceEditor::UnregisterTabSpawners

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 57 · function

```
void FFontFaceEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 57–63

```
59 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
61 Вызывает InTabManager->UnregisterTabSpawner( PreviewTabId )
62 Вызывает InTabManager->UnregisterTabSpawner( PropertiesTabId )
```

<a id="sym-1036797"></a>

## FFontFaceEditor::FFontFaceEditor

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 65 · function

```
FFontFaceEditor::FFontFaceEditor()
```

AST · строки 65–78

```
66 Инициализирует — : FontFace(nullptr)
68 Записывает в PreviewRowVisibility[(int32)EPreviewRow::Reference] значение true
69 Записывает в PreviewRowVisibility[(int32)EPreviewRow::ApproximateSdfLow] значение false
70 Записывает в PreviewRowVisibility[(int32)EPreviewRow::ApproximateSdfMedium] значение false
71 Записывает в PreviewRowVisibility[(int32)EPreviewRow::ApproximateSdfHigh] значение false
72 Записывает в PreviewRowVisibility[(int32)EPreviewRow::SdfLow] значение true
73 Записывает в PreviewRowVisibility[(int32)EPreviewRow::SdfMedium] значение true
74 Записывает в PreviewRowVisibility[(int32)EPreviewRow::SdfHigh] значение true
75 Записывает в PreviewRowVisibility[(int32)EPreviewRow::MsdfLow] значение true
76 Записывает в PreviewRowVisibility[(int32)EPreviewRow::MsdfMedium] значение true
77 Записывает в PreviewRowVisibility[(int32)EPreviewRow::MsdfHigh] значение true
```

<a id="sym-1036798"></a>

## FFontFaceEditor::~FFontFaceEditor

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 80 · function

```
FFontFaceEditor::~FFontFaceEditor()
```

AST · строки 80–89

```
82 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
84 Если (UEditorEngine* Editor = Cast<UEditorEngine>(GEngine))
86   Вызывает Editor->UnregisterForUndo(this)
87   Вызывает Editor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.RemoveAll(this)
```

<a id="sym-1036799"></a>

## FFontFaceEditor::InitFontFaceEditor

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 91 · function

```
void FFontFaceEditor::InitFontFaceEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 91–138

```
93 Вызывает FReimportManager::Instance()->OnPostReimport().AddRaw(this, &FFontFaceEditor::OnPostReimport)
96 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddSP(this, &FFontFaceEditor::OnObjectReimported)
98 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FFontFaceEditor::OnObjectPropertyChanged)
100 Записывает в FontFace значение CastChecked<UFontFace>(ObjectToEdit)
103 Вызывает FontFace->SetFlags(RF_Transactional)
105 Если (UEditorEngine* Editor = Cast<UEditorEngine>(GEngine))
107   Вызывает Editor->RegisterForUndo(this)
110 Вызывает CreateInternalWidgets()
112 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_FontFaceEditor_Layout_v1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation( Orient_Vertical ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.65f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.85f) ->AddTab( PropertiesTabId, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) ->AddTab( PreviewTabId, ETabState::OpenedTab ) ) ) );
132 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
133 Объявляет — const bool bCreateDefaultToolbar = true;
134 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FontEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectToEdit)
136 Объявляет — IFontEditorModule* FontEditorModule = &FModuleManager::LoadModuleChecked<IFontEditorModule>("FontEditor");
137 Вызывает AddMenuExtender(FontEditorModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1036800"></a>

## FFontFaceEditor::GetFontFace

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 140 · function

```
UFontFace * FFontFaceEditor::GetFontFace() const
```

AST · строки 140–143

```
142 Возвращает FontFace
```

<a id="sym-1036801"></a>

## FFontFaceEditor::GetToolkitFName

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 145 · function

```
FName FFontFaceEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "FontFaceEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FName("FontFaceEditor")
```

<a id="sym-1036802"></a>

## FFontFaceEditor::GetBaseToolkitName

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 150 · function

```
FText FFontFaceEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "Font Face Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает LOCTEXT( "AppLabel", "Font Face Editor" )
```

<a id="sym-1036803"></a>

## FFontFaceEditor::GetWorldCentricTabPrefix

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 155 · function

```
FString FFontFaceEditor::GetWorldCentricTabPrefix() const
```

AST · строки 155–158

```
157 Возвращает LOCTEXT("WorldCentricTabPrefix", "Font Face ").ToString()
```

<a id="sym-1036804"></a>

## FFontFaceEditor::GetWorldCentricTabColorScale

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 160 · function

```
FLinearColor FFontFaceEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-1036805"></a>

## FFontFaceEditor::SpawnTab_Preview

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 165 · function

```
TSharedRef<SDockTab> FFontFaceEditor::SpawnTab_Preview(const FSpawnTabArgs & Args)
```

AST · строки 165–178

```
167 Вызывает check( Args.GetTabId().TabType == PreviewTabId )
169 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("FontFacePreviewTitle", "Preview")) [ FontFacePreview.ToSharedRef() ];
175 Вызывает AddToSpawnedToolPanels( Args.GetTabId().TabType, SpawnedTab )
177 Возвращает SpawnedTab
```

<a id="sym-1036806"></a>

## FFontFaceEditor::SpawnTab_Properties

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 180 · function

```
TSharedRef<SDockTab> FFontFaceEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 180–193

```
182 Вызывает check( Args.GetTabId().TabType == PropertiesTabId )
184 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("FontFacePropertiesTitle", "Details")) [ FontFaceProperties.ToSharedRef() ];
190 Вызывает AddToSpawnedToolPanels( Args.GetTabId().TabType, SpawnedTab )
192 Возвращает SpawnedTab
```

<a id="sym-1036807"></a>

## FFontFaceEditor::AddToSpawnedToolPanels

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 195 · function

```
void FFontFaceEditor::AddToSpawnedToolPanels(const FName & TabIdentifier,const TSharedRef<SDockTab> & SpawnedTab)
```

AST · строки 195–207

```
197 Объявляет — TWeakPtr<SDockTab>* TabSpot = SpawnedToolPanels.Find(TabIdentifier);
198 Если (!TabSpot)
200   Вызывает SpawnedToolPanels.Add(TabIdentifier, SpawnedTab)
202 Иначе
204   Вызывает check(!TabSpot->IsValid())
205   Записывает в *TabSpot значение SpawnedTab
```

<a id="sym-1036808"></a>

## FFontFaceEditor::AddReferencedObjects

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 209 · function

```
void FFontFaceEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 209–214

```
211 Вызывает Collector.AddReferencedObject(FontFace)
212 Вызывает Collector.AddReferencedObjects(PreviewFonts)
213 Вызывает Collector.AddReferencedObjects(PreviewFaces)
```

<a id="sym-1036809"></a>

## FFontFaceEditor::OnPreviewTextChanged

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 216 · function

```
void FFontFaceEditor::OnPreviewTextChanged(const FText & Text)
```

AST · строки 216–222

```
218 Перебор — for (TSharedPtr<STextBlock> &PreviewTextBlock : PreviewTextBlocks[1])
220   Вызывает PreviewTextBlock->SetText(Text)
```

<a id="sym-1036810"></a>

## FFontFaceEditor::GetPreviewFontSize

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 224 · function

```
TOptional<int32> FFontFaceEditor::GetPreviewFontSize() const
```

AST · строки 224–227

```
226 Возвращает PreviewFontSize
```

<a id="sym-1036811"></a>

## FFontFaceEditor::OnPreviewFontSizeChanged

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 229 · function

```
void FFontFaceEditor::OnPreviewFontSizeChanged(int32 InNewValue,ETextCommit::Type CommitType)
```

AST · строки 229–233

```
231 Записывает в PreviewFontSize значение InNewValue
232 Вызывает ApplyPreviewFontSize()
```

<a id="sym-1036812"></a>

## FFontFaceEditor::NotifyPostChange

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 235 · function

```
void FFontFaceEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

AST · строки 235–246

```
237 Объявляет — static const FName EnableDistanceFieldRenderingPropertyName = GET_MEMBER_NAME_CHECKED(UFontFace, bEnableDistanceFieldRendering);
239 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == EnableDistanceFieldRenderingPropertyName)
242   Вызывает FontFaceProperties->ForceRefresh()
245 Вызывает RefreshPreview()
```

<a id="sym-1036813"></a>

## FFontFaceEditor::CreateInternalWidgets

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 248 · function

```
void FFontFaceEditor::CreateInternalWidgets()
```

AST · строки 248–528

```
250 Объявляет — const EVerticalAlignment PreviewVAlign = VAlign_Center;
251 Объявляет — const FText DefaultPreviewText = LOCTEXT("DefaultPreviewText", "The quick brown fox jumps over the lazy dog");
253 Объявляет — FMenuBuilder PreviewRowVisibilitySelection(false, nullptr);
255 Объявляет — auto AddPreviewVisibilityItem = [this, &PreviewRowVisibilitySelection](EPreviewRow Row, const TAttribute<FText>& InLabel, const TAttribute<FText>& InToolTip) { PreviewRowVisibilitySelection.AddMenuEntry( InLabel, InToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FFontFaceEditor::ChangePreviewRowVisibility, Row), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFontFaceEditor::GetPreviewRowVisibility, Row) ), NAME_None, EUserInterfaceActionType::Check ); };
271 Вызывает AddPreviewVisibilityItem( EPreviewRow::Reference, LOCTEXT("FontFaceReferencePreviewVisibility", "Reference"), LOCTEXT("FontFaceReferencePreviewVisibilityTooltip", "Displays the Reference render of the preview text") )
276 Вызывает AddPreviewVisibilityItem( EPreviewRow::ApproximateSdfLow, LOCTEXT("FontFaceApproximateSdfLowPreviewVisibility", "Approximate SDF Low Quality"), LOCTEXT("FontFaceApproximateSdfLowPreviewVisibilityTooltip", "Displays the preview text render of the fast approximation of the Low quality single-channel signed distance field") )
281 Вызывает AddPreviewVisibilityItem( EPreviewRow::ApproximateSdfMedium, LOCTEXT("FontFaceApproximateSdfMediumPreviewVisibility", "Approximate SDF Medium Quality"), LOCTEXT("FontFaceApproximateSdfMediumPreviewVisibilityTooltip", "Displays the preview text render of the fast approximation of the Medium quality single-channel signed distance field") )
286 Вызывает AddPreviewVisibilityItem( EPreviewRow::ApproximateSdfHigh, LOCTEXT("FontFaceApproximateSdfHighPreviewVisibility", "Approximate SDF High Quality"), LOCTEXT("FontFaceApproximateSdfHighPreviewVisibilityTooltip", "Displays the preview text render of the fast approximation of the High quality single-channel signed distance field") )
291 Вызывает AddPreviewVisibilityItem( EPreviewRow::SdfLow, LOCTEXT("FontFaceSdfLowPreviewVisibility", "SDF Low Quality"), LOCTEXT("FontFaceSdfLowPreviewVisibilityTooltip", "Displays the Low quality single-channel signed distance field render of the preview text") )
296 Вызывает AddPreviewVisibilityItem( EPreviewRow::SdfMedium, LOCTEXT("FontFaceSdfMediumPreviewVisibility", "SDF Medium Quality"), LOCTEXT("FontFaceSdfMediumPreviewVisibilityTooltip", "Displays the Medium quality single-channel signed distance field render of the preview text") )
301 Вызывает AddPreviewVisibilityItem( EPreviewRow::SdfHigh, LOCTEXT("FontFaceSdfHighPreviewVisibility", "SDF High Quality"), LOCTEXT("FontFaceSdfHighPreviewVisibilityTooltip", "Displays the High quality single-channel signed distance field render of the preview text") )
306 Вызывает AddPreviewVisibilityItem( EPreviewRow::MsdfLow, LOCTEXT("FontFaceMsdfLowPreviewVisibility", "MSDF Low Quality"), LOCTEXT("FontFaceMsdfLowPreviewVisibilityTooltip", "Displays the Low quality multi-channel signed distance field render of the preview text") )
311 Вызывает AddPreviewVisibilityItem( EPreviewRow::MsdfMedium, LOCTEXT("FontFaceMsdfMediumPreviewVisibility", "MSDF Medium Quality"), LOCTEXT("FontFaceMsdfMediumPreviewVisibilityTooltip", "Displays the Medium quality multi-channel signed distance field render of the preview text") )
316 Вызывает AddPreviewVisibilityItem( EPreviewRow::MsdfHigh, LOCTEXT("FontFaceMsdfHighPreviewVisibility", "MSDF High Quality"), LOCTEXT("FontFaceMsdfHighPreviewVisibilityTooltip", "Displays the High quality multi-channel signed distance field render of the preview text") )
322 Записывает в FontFacePreview значение SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(SScrollBox) +SScrollBox::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Horizontal) .ConsumeMouseWheel(EConsumeMouseWheel::Never) +SScrollBox::Slot() [ SAssignNew(PreviewTextGridPanel, SGridPanel) +SGridPanel::Slot(0, (int32)EPreviewRow::Reference) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[0][(int32)EPreviewRow::Reference], STextBlock) .Text(LOCTEXT("FontFaceReferencePreviewLabel", "Reference: ")) ] +SGridPanel::Slot(1, (int32)EPreviewRow::Reference) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[1][(int32)EPreviewRow::Reference], STextBlock) .Text(DefaultPreviewText) ] +SGridPanel::Slot(0, (int32)EPreviewRow::ApproximateSdfLow) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[0][(int32)EPreviewRow::ApproximateSdfLow], STextBlock) .Text(LOCTEXT("FontFaceApproximateSdfLowPreviewLabel", "ASDF Low: ")) ] +SGridPanel::Slot(1, (int32)EPreviewRow::ApproximateSdfLow) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[1][(int32)EPreviewRow::ApproximateSdfLow], STextBlock) .Text(DefaultPreviewText) ] +SGridPanel::Slot(0, (int32)EPreviewRow::ApproximateSdfMedium) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[0][(int32)EPreviewRow::ApproximateSdfMedium], STextBlock) .Text(LOCTEXT("FontFaceApproximateSdfMediumPreviewLabel", "ASDF Medium: ")) ] +SGridPanel::Slot(1, (int32)EPreviewRow::ApproximateSdfMedium) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[1][(int32)EPreviewRow::ApproximateSdfMedium], STextBlock) .Text(DefaultPreviewText) ] +SGridPanel::Slot(0, (int32)EPreviewRow::ApproximateSdfHigh) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[0][(int32)EPreviewRow::ApproximateSdfHigh], STextBlock) .Text(LOCTEXT("FontFaceApproximateSdfHighPreviewLabel", "ASDF High: ")) ] +SGridPanel::Slot(1, (int32)EPreviewRow::ApproximateSdfHigh) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[1][(int32)EPreviewRow::ApproximateSdfHigh], STextBlock) .Text(DefaultPreviewText) ] +SGridPanel::Slot(0, (int32)EPreviewRow::SdfLow) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[0][(int32)EPreviewRow::SdfLow], STextBlock) .Text(LOCTEXT("FontFaceSdfLowPreviewLabel", "SDF Low: ")) ] +SGridPanel::Slot(1, (int32)EPreviewRow::SdfLow) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[1][(int32)EPreviewRow::SdfLow], STextBlock) .Text(DefaultPreviewText) ] +SGridPanel::Slot(0, (int32)EPreviewRow::SdfMedium) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[0][(int32)EPreviewRow::SdfMedium], STextBlock) .Text(LOCTEXT("FontFaceSdfMediumPreviewLabel", "SDF Medium: ")) ] +SGridPanel::Slot(1, (int32)EPreviewRow::SdfMedium) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[1][(int32)EPreviewRow::SdfMedium], STextBlock) .Text(DefaultPreviewText) ] +SGridPanel::Slot(0, (int32)EPreviewRow::SdfHigh) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[0][(int32)EPreviewRow::SdfHigh], STextBlock) .Text(LOCTEXT("FontFaceSdfHighPreviewLabel", "SDF High: ")) ] +SGridPanel::Slot(1, (int32)EPreviewRow::SdfHigh) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[1][(int32)EPreviewRow::SdfHigh], STextBlock) .Text(DefaultPreviewText) ] +SGridPanel::Slot(0, (int32)EPreviewRow::MsdfLow) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[0][(int32)EPreviewRow::MsdfLow], STextBlock) .Text(LOCTEXT("FontFaceMsdfLowPreviewLabel", "MSDF Low: ")) ] +SGridPanel::Slot(1, (int32)EPreviewRow::MsdfLow) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[1][(int32)EPreviewRow::MsdfLow], STextBlock) .Text(DefaultPreviewText) ] +SGridPanel::Slot(0, (int32)EPreviewRow::MsdfMedium) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[0][(int32)EPreviewRow::MsdfMedium], STextBlock) .Text(LOCTEXT("FontFaceMsdfMediumPreviewLabel", "MSDF Medium: ")) ] +SGridPanel::Slot(1, (int32)EPreviewRow::MsdfMedium) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[1][(int32)EPreviewRow::MsdfMedium], STextBlock) .Text(DefaultPreviewText) ] +SGridPanel::Slot(0, (int32)EPreviewRow::MsdfHigh) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[0][(int32)EPreviewRow::MsdfHigh], STextBlock) .Text(LOCTEXT("FontFaceMsdfHighPreviewLabel", "MSDF High: ")) ] +SGridPanel::Slot(1, (int32)EPreviewRow::MsdfHigh) .VAlign(PreviewVAlign) [ SAssignNew(PreviewTextBlocks[1][(int32)EPreviewRow::MsdfHigh], STextBlock) .Text(DefaultPreviewText) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(PreviewNoteTextBlock, STextBlock) .Text(LOCTEXT("FontFaceDistanceFieldProjectSettingNote", "Note: You must also enable Distance Field Font Rasterization in Project Settings / Engine / User Interface.")) .Visibility(EVisibility::Collapsed) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SAssignNew(FontFacePreviewText, SEditableTextBox) .Text(DefaultPreviewText) .SelectAllTextWhenFocused(true) .OnTextChanged(this, &FFontFaceEditor::OnPreviewTextChanged) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SNumericEntryBox<int32>) .Value(this, &FFontFaceEditor::GetPreviewFontSize) .MinValue(4) .MaxValue(256) .OnValueCommitted(this, &FFontFaceEditor::OnPreviewFontSizeChanged) ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(PreviewVisibilityButton, SComboButton) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("FontFacePreviewVisibilityTooltip", "Selects which render modes to preview (requires Distance Field Rendering enabled)")) .MenuContent() [ PreviewRowVisibilitySelection.MakeWidget() ] .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Level.VisibleIcon16x")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
515 Вызывает UpdatePreviewFonts()
516 Вызывает UpdatePreviewVisibility()
517 Вызывает ApplyPreviewFontSize()
519 Объявляет — FDetailsViewArgs Args;
520 Записывает в Args.bHideSelectionTip значение true
521 Записывает в Args.NotifyHook значение this
523 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
524 Записывает в FontFaceProperties значение PropertyModule.CreateDetailView(Args)
526 Вызывает FontFaceProperties->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateRaw(this, &FFontFaceEditor::GetIsPropertyVisible))
527 Вызывает FontFaceProperties->SetObject( FontFace )
```

<a id="sym-1036814"></a>

## FFontFaceEditor::CreateInternalWidgets::__anonf39afff00102

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 256 · function

```
FFontFaceEditor::CreateInternalWidgets::__anonf39afff00102(EPreviewRow Row, const TAttribute<FText>& InLabel, const TAttribute<FText>& InToolTip)
```

Лямбда AST · строки 256–269

```
255 Захват лямбды — [this, &PreviewRowVisibilitySelection]
257 Вызывает PreviewRowVisibilitySelection.AddMenuEntry( InLabel, InToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FFontFaceEditor::ChangePreviewRowVisibility, Row), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFontFaceEditor::GetPreviewRowVisibility, Row) ), NAME_None, EUserInterfaceActionType::Check )
```

<a id="sym-1036815"></a>

## FFontFaceEditor::OnPostReimport

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 530 · function

```
void FFontFaceEditor::OnPostReimport(UObject * InObject,bool bSuccess)
```

AST · строки 530–536

```
532 Если (InObject == FontFace && bSuccess)
534   Вызывает RefreshPreview()
```

<a id="sym-1036816"></a>

## FFontFaceEditor::OnObjectPropertyChanged

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 538 · function

```
void FFontFaceEditor::OnObjectPropertyChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 538–547

```
540 Если (InObject == FontFace)
543   Вызывает FSlateApplicationBase::Get().InvalidateAllWidgets(false)
544   Операция — GSlateLayoutGeneration++
545   Вызывает RefreshPreview()
```

<a id="sym-1036817"></a>

## FFontFaceEditor::OnObjectReimported

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 549 · function

```
void FFontFaceEditor::OnObjectReimported(UObject * InObject)
```

AST · строки 549–560

```
552 Если (InObject == FontFace)
554   Записывает в FontFace значение Cast<UFontFace>(InObject)
556   Объявляет — TArray< UObject* > ObjectList;
557   Вызывает ObjectList.Add(InObject)
558   Вызывает FontFaceProperties->SetObjects(ObjectList)
```

<a id="sym-1036818"></a>

## FFontFaceEditor::GetIsPropertyVisible

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 562 · function

```
bool FFontFaceEditor::GetIsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 562–567

```
564 Объявляет — static const FName CategoryFName = "Category";
565 Объявляет — const FString& CategoryValue = PropertyAndParent.Property.GetMetaData(CategoryFName);
566 Возвращает CategoryValue != TEXT("DistanceFieldMode") || IsSlateSdfTextFeatureEnabled()
```

<a id="sym-1036819"></a>

## FFontFaceEditor::ShouldPromptForNewFilesOnReload

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 569 · function

```
bool FFontFaceEditor::ShouldPromptForNewFilesOnReload(const UObject & EditingObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 569–572

```
571 Возвращает false
```

<a id="sym-1036820"></a>

## FFontFaceEditor::RefreshPreview

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 574 · function

```
void FFontFaceEditor::RefreshPreview()
```

AST · строки 574–578

```
576 Вызывает UpdatePreviewFonts()
577 Вызывает UpdatePreviewVisibility()
```

<a id="sym-1036821"></a>

## FFontFaceEditor::ClonePreviewFontFace

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 580 · function

```
void FFontFaceEditor::ClonePreviewFontFace(TObjectPtr<UFontFace> & TargetFontFace,EFontRasterizationMode RasterizationMode,int32 DistanceFieldPpem) const
```

AST · строки 580–594

```
582 Записывает в TargetFontFace значение DuplicateObject<UFontFace>(FontFace, GetTransientPackage())
583 Записывает в TargetFontFace->MinDistanceFieldPpem значение DistanceFieldPpem
584 Записывает в TargetFontFace->MidDistanceFieldPpem значение DistanceFieldPpem
585 Записывает в TargetFontFace->MaxDistanceFieldPpem значение DistanceFieldPpem
586 Записывает в TargetFontFace->MinMultiDistanceFieldPpem значение DistanceFieldPpem
587 Записывает в TargetFontFace->MidMultiDistanceFieldPpem значение DistanceFieldPpem
588 Записывает в TargetFontFace->MaxMultiDistanceFieldPpem значение DistanceFieldPpem
589 Записывает в TargetFontFace->PlatformRasterizationModeOverrides значение FFontFacePlatformRasterizationOverrides()
590 Записывает в TargetFontFace->PlatformRasterizationModeOverrides->MsdfOverride значение RasterizationMode
591 Записывает в TargetFontFace->PlatformRasterizationModeOverrides->SdfOverride значение RasterizationMode
592 Записывает в TargetFontFace->PlatformRasterizationModeOverrides->SdfApproximationOverride значение RasterizationMode
593 Вызывает TargetFontFace->PostEditChange()
```

<a id="sym-1036822"></a>

## FFontFaceEditor::MakePreviewFont

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 596 · function

```
void FFontFaceEditor::MakePreviewFont(TObjectPtr<UObject> & TargetObject,UFontFace * Face) const
```

AST · строки 596–619

```
598 Если (!TargetObject)
600   Записывает в TargetObject значение NewObject<UFont>()
602 Если (UFont* TargetFont = CastChecked<UFont>(TargetObject))
604   Объявляет — FCompositeFont& MutableInternalCompositeFont = TargetFont->GetMutableInternalCompositeFont();
605   Если (MutableInternalCompositeFont.DefaultTypeface.Fonts.IsEmpty())
607     Объявляет — FTypefaceEntry FontTypeface;
608     Записывает в FontTypeface.Name значение TEXT("Regular")
609     Записывает в FontTypeface.Font значение FFontData(Face)
610     Записывает в TargetFont->FontCacheType значение EFontCacheType::Runtime
611     Вызывает MutableInternalCompositeFont.DefaultTypeface.Fonts.Add(MoveTemp(FontTypeface))
613   Иначе
615     Записывает в MutableInternalCompositeFont.DefaultTypeface.Fonts[0].Font значение FFontData(Face)
617   Вызывает TargetFont->PostEditChange()
```

<a id="sym-1036823"></a>

## FFontFaceEditor::IsFontFaceDistanceFieldEnabled

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 621 · function

```
bool FFontFaceEditor::IsFontFaceDistanceFieldEnabled() const
```

AST · строки 621–626

```
623 Возвращает FontFace->bEnableDistanceFieldRendering && GetDefault<UUserInterfaceSettings>()->bEnableDistanceFieldFontRasterization && IsSlateSdfTextFeatureEnabled()
```

<a id="sym-1036824"></a>

## FFontFaceEditor::UpdatePreviewFonts

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 628 · function

```
void FFontFaceEditor::UpdatePreviewFonts()
```

AST · строки 628–666

```
630 Если (!FontFace)
632   Завершает вызов без значения
634 Если (IsFontFaceDistanceFieldEnabled())
637   Вызывает FontFace->CacheSubFaces()
638   Вызывает PreviewFaces.SetNum((int32)EPreviewRow::Count, EAllowShrinking::No)
639   Вызывает PreviewFonts.SetNum((int32)EPreviewRow::Count, EAllowShrinking::No)
640   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::Reference], EFontRasterizationMode::Bitmap)
641   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::ApproximateSdfLow], EFontRasterizationMode::SdfApproximation, FontFace->MinDistanceFieldPpem)
642   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::ApproximateSdfMedium], EFontRasterizationMode::SdfApproximation, FontFace->MidDistanceFieldPpem)
643   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::ApproximateSdfHigh], EFontRasterizationMode::SdfApproximation, FontFace->MaxDistanceFieldPpem)
644   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::SdfLow], EFontRasterizationMode::Sdf, FontFace->MinDistanceFieldPpem)
645   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::SdfMedium], EFontRasterizationMode::Sdf, FontFace->MidDistanceFieldPpem)
646   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::SdfHigh], EFontRasterizationMode::Sdf, FontFace->MaxDistanceFieldPpem)
647   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::MsdfLow], EFontRasterizationMode::Msdf, FontFace->MinMultiDistanceFieldPpem)
648   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::MsdfMedium], EFontRasterizationMode::Msdf, FontFace->MidMultiDistanceFieldPpem)
649   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::MsdfHigh], EFontRasterizationMode::Msdf, FontFace->MaxMultiDistanceFieldPpem)
650   Цикл — for (int32 Index = 0; Index < (int32)EPreviewRow::Count; ++Index)
652     Вызывает MakePreviewFont(PreviewFonts[Index], PreviewFaces[Index])
655 Иначе
657   Операция — static_assert((int32)EPreviewRow::Reference == 0, "Reference preview font needs to be the only array element (i.e. position 0)");
658   Вызывает PreviewFaces.SetNum(1, EAllowShrinking::No)
659   Вызывает PreviewFonts.SetNum((int32)EPreviewRow::Count, EAllowShrinking::No)
660   Вызывает ClonePreviewFontFace(PreviewFaces[(int32)EPreviewRow::Reference], EFontRasterizationMode::Bitmap)
661   Перебор — for (TObjectPtr<UObject>& PreviewFont : PreviewFonts)
663     Вызывает MakePreviewFont(PreviewFont, PreviewFaces[0])
```

<a id="sym-1036825"></a>

## FFontFaceEditor::UpdatePreviewVisibility

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 668 · function

```
void FFontFaceEditor::UpdatePreviewVisibility()
```

AST · строки 668–699

```
670 Если (FontFace)
672   Объявляет — const bool bSecondaryRowsVisibility = IsFontFaceDistanceFieldEnabled();
673   Вызывает PreviewTextBlocks[0][(int32)EPreviewRow::Reference]->SetVisibility(bSecondaryRowsVisibility && PreviewRowVisibility[(int32)EPreviewRow::Reference] ? EVisibility::Visible : EVisibility::Collapsed)
674   Вызывает PreviewTextBlocks[1][(int32)EPreviewRow::Reference]->SetVisibility(!bSecondaryRowsVisibility || PreviewRowVisibility[(int32)EPreviewRow::Reference] ? EVisibility::Visible : EVisibility::Collapsed)
675   Операция — static_assert((int32)EPreviewRow::Reference == 0, "Visibility not set for rows lower than EPreviewRow::Reference");
676   Цикл — for (int32 PreviewRow = (int32)EPreviewRow::Reference + 1; PreviewRow < (int32)EPreviewRow::Count; ++PreviewRow)
678     Объявляет — const EVisibility RowVisibility = bSecondaryRowsVisibility && PreviewRowVisibility[PreviewRow] ? EVisibility::Visible : EVisibility::Collapsed;
679     Вызывает PreviewTextBlocks[0][PreviewRow]->SetVisibility(RowVisibility)
680     Вызывает PreviewTextBlocks[1][PreviewRow]->SetVisibility(RowVisibility)
682   Вызывает PreviewNoteTextBlock->SetVisibility( FontFace->bEnableDistanceFieldRendering && IsSlateSdfTextFeatureEnabled() && !GetDefault<UUserInterfaceSettings>()->bEnableDistanceFieldFontRasterization ? EVisibility::Visible : EVisibility::Collapsed )
688   Вызывает PreviewVisibilityButton->SetEnabled(bSecondaryRowsVisibility)
690 Иначе
692   Цикл — for (int32 PreviewRow = 0; PreviewRow < (int32)EPreviewRow::Count; ++PreviewRow)
694     Вызывает PreviewTextBlocks[0][PreviewRow]->SetVisibility(EVisibility::Collapsed)
695     Вызывает PreviewTextBlocks[1][PreviewRow]->SetVisibility(EVisibility::Collapsed)
697   Вызывает PreviewVisibilityButton->SetEnabled(false)
```

<a id="sym-1036826"></a>

## FFontFaceEditor::ApplyPreviewFontSize

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 701 · function

```
void FFontFaceEditor::ApplyPreviewFontSize()
```

AST · строки 701–726

```
703 Объявляет — constexpr const int32 ColumnIndex = 1;
704 Цикл — for (int32 RowIndex = 0; RowIndex < UE_ARRAY_COUNT(PreviewTextBlocks[ColumnIndex]) && RowIndex < PreviewFonts.Num(); ++RowIndex)
706   Объявляет — const TSharedPtr<STextBlock>& PreviewTextBlock = PreviewTextBlocks[ColumnIndex][RowIndex];
707   Вызывает PreviewTextBlock->SetFont(FSlateFontInfo(PreviewFonts[RowIndex], PreviewFontSize))
709   Если (TPanelChildren<SGridPanel::FSlot>* PreviewTextGridPanelChildren = static_cast<TPanelChildren<SGridPanel::FSlot>*>(PreviewTextGridPanel->GetChildren()))
711     Объявляет — TPanelChildren<SGridPanel::FSlot>& Children = *PreviewTextGridPanelChildren;
712     Объявляет — TSharedRef<STextBlock> TextBlock = PreviewTextBlock.ToSharedRef();
713     Цикл — for (int32 SlotIndex = 0; SlotIndex < Children.Num(); ++SlotIndex)
715       Объявляет — SGridPanel::FSlot& Slot = Children[SlotIndex];
716       Если (Slot.GetWidget() == TextBlock)
718         Вызывает Slot.SetPadding(GetPreviewTextPadding())
719         Выходит из ближайшего цикла или switch — break;
724   Вызывает PreviewTextGridPanel->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1036827"></a>

## FFontFaceEditor::ChangePreviewRowVisibility

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 728 · function

```
void FFontFaceEditor::ChangePreviewRowVisibility(EPreviewRow Row)
```

AST · строки 728–734

```
730 Объявляет — int32 RowIndex = (int32)Row;
731 Вызывает check(RowIndex >= 0 && RowIndex < (int32)EPreviewRow::Count)
732 Записывает в PreviewRowVisibility[RowIndex] значение !PreviewRowVisibility[RowIndex]
733 Вызывает UpdatePreviewVisibility()
```

<a id="sym-1036828"></a>

## FFontFaceEditor::GetPreviewRowVisibility

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 736 · function

```
bool FFontFaceEditor::GetPreviewRowVisibility(EPreviewRow Row) const
```

AST · строки 736–741

```
738 Объявляет — int32 RowIndex = (int32)Row;
739 Вызывает check(RowIndex >= 0 && RowIndex < (int32)EPreviewRow::Count)
740 Возвращает PreviewRowVisibility[RowIndex]
```

<a id="sym-1036829"></a>

## FFontFaceEditor::GetPreviewTextPadding

Source/Editor/FontEditor/Private/FontFaceEditor.cpp, строка 743 · function

```
float FFontFaceEditor::GetPreviewTextPadding() const
```

AST · строки 743–746

```
745 Возвращает PreviewFontSize / 2.0f
```

<a id="sym-1036830"></a>

## FFontFaceEditor::FFontFaceEditor

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 37 · prototype

```
FFontFaceEditor::FFontFaceEditor()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036797)

<a id="sym-1036831"></a>

## FFontFaceEditor::RegisterTabSpawners

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 39 · prototype

```
void FFontFaceEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036795)

<a id="sym-1036832"></a>

## FFontFaceEditor::UnregisterTabSpawners

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 40 · prototype

```
void FFontFaceEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036796)

<a id="sym-1036833"></a>

## FFontFaceEditor::~FFontFaceEditor

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 43 · prototype

```
FFontFaceEditor::~FFontFaceEditor()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036798)

Комментарий исходника

```
Destructor
```

<a id="sym-1036834"></a>

## FFontFaceEditor::InitFontFaceEditor

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 46 · prototype

```
void FFontFaceEditor::InitFontFaceEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036799)

Комментарий исходника

```
Edits the specified Font object
```

<a id="sym-1036835"></a>

## FFontFaceEditor::GetFontFace

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 49 · prototype

```
UFontFace * FFontFaceEditor::GetFontFace() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036800)

Комментарий исходника

```
IFontFaceEditor interface
```

<a id="sym-1036836"></a>

## FFontFaceEditor::RefreshPreview

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 50 · prototype

```
void FFontFaceEditor::RefreshPreview()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036820)

<a id="sym-1036837"></a>

## FFontFaceEditor::GetToolkitFName

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 53 · prototype

```
FName FFontFaceEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036801)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1036838"></a>

## FFontFaceEditor::GetBaseToolkitName

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 54 · prototype

```
FText FFontFaceEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036802)

<a id="sym-1036839"></a>

## FFontFaceEditor::GetWorldCentricTabPrefix

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 55 · prototype

```
FString FFontFaceEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036803)

<a id="sym-1036840"></a>

## FFontFaceEditor::GetWorldCentricTabColorScale

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 56 · prototype

```
FLinearColor FFontFaceEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036804)

<a id="sym-1036841"></a>

## FFontFaceEditor::AddReferencedObjects

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 59 · prototype

```
void FFontFaceEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036808)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1036842"></a>

## FFontFaceEditor::GetReferencerName

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 60 · function

```
FString FFontFaceEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FFontFaceEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TEXT("FFontFaceEditor")
```

<a id="sym-1036843"></a>

## FFontFaceEditor::ShouldPromptForNewFilesOnReload

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 66 · prototype

```
bool FFontFaceEditor::ShouldPromptForNewFilesOnReload(const UObject & object) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036819)

Комментарий исходника

```
Called to determine if the user should be prompted for a new file if one is missing during an asset reload
```

<a id="sym-1036844"></a>

## FFontFaceEditor::OnPreviewTextChanged

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 70 · prototype

```
void FFontFaceEditor::OnPreviewTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036809)

Комментарий исходника

```
Called when the preview text changes
```

<a id="sym-1036845"></a>

## FFontFaceEditor::GetPreviewFontSize

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 73 · prototype

```
TOptional<int32> FFontFaceEditor::GetPreviewFontSize() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036810)

Комментарий исходника

```
Called to handle the "Preview Font Size" numeric entry box
```

<a id="sym-1036846"></a>

## FFontFaceEditor::OnPreviewFontSizeChanged

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 74 · prototype

```
void FFontFaceEditor::OnPreviewFontSizeChanged(int32 InNewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036811)

<a id="sym-1036847"></a>

## FFontFaceEditor::NotifyPostChange

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 78 · prototype

```
void FFontFaceEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036812)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-1036848"></a>

## FFontFaceEditor::CreateInternalWidgets

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 81 · prototype

```
void FFontFaceEditor::CreateInternalWidgets()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036813)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-1036849"></a>

## FFontFaceEditor::OnPostReimport

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 83 · prototype

```
void FFontFaceEditor::OnPostReimport(UObject * InObject,bool bSuccess)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036815)

<a id="sym-1036850"></a>

## FFontFaceEditor::OnObjectPropertyChanged

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 84 · prototype

```
void FFontFaceEditor::OnObjectPropertyChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036816)

<a id="sym-1036851"></a>

## FFontFaceEditor::SpawnTab_Preview

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 87 · prototype

```
TSharedRef<SDockTab> FFontFaceEditor::SpawnTab_Preview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036805)

Комментарий исходника

```
Spawns the preview tab
```

<a id="sym-1036852"></a>

## FFontFaceEditor::SpawnTab_Properties

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 90 · prototype

```
TSharedRef<SDockTab> FFontFaceEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036806)

Комментарий исходника

```
Spawns the properties tab
```

<a id="sym-1036853"></a>

## FFontFaceEditor::AddToSpawnedToolPanels

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 93 · prototype

```
void FFontFaceEditor::AddToSpawnedToolPanels(const FName & TabIdentifier,const TSharedRef<SDockTab> & SpawnedTab)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036807)

Комментарий исходника

```
Caches the specified tab for later retrieval
```

<a id="sym-1036854"></a>

## FFontFaceEditor::OnObjectReimported

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 96 · prototype

```
void FFontFaceEditor::OnObjectReimported(UObject * InObject)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036817)

Комментарий исходника

```
Callback when an object is reimported, handles steps needed to keep the editor up-to-date.
```

<a id="sym-1036855"></a>

## FFontFaceEditor::GetIsPropertyVisible

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 99 · prototype

```
bool FFontFaceEditor::GetIsPropertyVisible(const struct FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036818)

Комментарий исходника

```
Check to see if the given property should be visible in the details panel
```

<a id="sym-1036856"></a>

## FFontFaceEditor::ClonePreviewFontFace

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 162 · prototype

```
void FFontFaceEditor::ClonePreviewFontFace(TObjectPtr<UFontFace> & TargetFontFace,EFontRasterizationMode RasterizationMode,int32 DistanceFieldPpem=0) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036821)

<a id="sym-1036857"></a>

## FFontFaceEditor::MakePreviewFont

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 163 · prototype

```
void FFontFaceEditor::MakePreviewFont(TObjectPtr<UObject> & TargetObject,UFontFace * Face) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036822)

<a id="sym-1036858"></a>

## FFontFaceEditor::IsFontFaceDistanceFieldEnabled

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 164 · prototype

```
bool FFontFaceEditor::IsFontFaceDistanceFieldEnabled() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036823)

<a id="sym-1036859"></a>

## FFontFaceEditor::UpdatePreviewFonts

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 166 · prototype

```
void FFontFaceEditor::UpdatePreviewFonts()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036824)

<a id="sym-1036860"></a>

## FFontFaceEditor::UpdatePreviewVisibility

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 167 · prototype

```
void FFontFaceEditor::UpdatePreviewVisibility()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036825)

<a id="sym-1036861"></a>

## FFontFaceEditor::ApplyPreviewFontSize

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 168 · prototype

```
void FFontFaceEditor::ApplyPreviewFontSize()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036826)

<a id="sym-1036862"></a>

## FFontFaceEditor::ChangePreviewRowVisibility

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 169 · prototype

```
void FFontFaceEditor::ChangePreviewRowVisibility(EPreviewRow Row)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036827)

<a id="sym-1036863"></a>

## FFontFaceEditor::GetPreviewRowVisibility

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 170 · prototype

```
bool FFontFaceEditor::GetPreviewRowVisibility(EPreviewRow Row) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036828)

<a id="sym-1036864"></a>

## FFontFaceEditor::GetPreviewTextPadding

Source/Editor/FontEditor/Private/FontFaceEditor.h, строка 171 · prototype

```
float FFontFaceEditor::GetPreviewTextPadding() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036829)

<a id="sym-1036865"></a>

## FTypefaceListViewEntry::FTypefaceListViewEntry

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 82 · function

```
FTypefaceListViewEntry::FTypefaceListViewEntry()
```

AST · строки 82–87

```
83 Инициализирует — : Typeface() , TypefaceEntryIndex(INDEX_NONE) , bRenameRequested(false)
86 Пустое тело функции.
```

<a id="sym-1036866"></a>

## FTypefaceListViewEntry::FTypefaceListViewEntry

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 89 · function

```
FTypefaceListViewEntry::FTypefaceListViewEntry(TAttribute<FTypeface * > & InTypeface,const int32 InTypefaceEntryIndex)
```

AST · строки 89–94

```
90 Инициализирует — : Typeface(InTypeface) , TypefaceEntryIndex(InTypefaceEntryIndex) , bRenameRequested(false)
93 Пустое тело функции.
```

<a id="sym-1036867"></a>

## FTypefaceListViewEntry::Reset

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 96 · function

```
void FTypefaceListViewEntry::Reset()
```

AST · строки 96–99

```
98 Записывает в *this значение FTypefaceListViewEntry()
```

<a id="sym-1036868"></a>

## FTypefaceListViewEntry::GetTypefaceEntry

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 101 · function

```
FTypefaceEntry * FTypefaceListViewEntry::GetTypefaceEntry() const
```

AST · строки 101–105

```
103 Объявляет — FTypeface* const TypefacePtr = Typeface.Get(nullptr);
104 Возвращает (TypefacePtr && TypefaceEntryIndex < TypefacePtr->Fonts.Num()) ? &TypefacePtr->Fonts[TypefaceEntryIndex] : nullptr
```

<a id="sym-1036869"></a>

## FSubTypefaceListViewEntry::FSubTypefaceListViewEntry

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 115 · function

```
FSubTypefaceListViewEntry::FSubTypefaceListViewEntry()
```

AST · строки 115–120

```
116 Инициализирует — : CompositeFont(nullptr) , SubTypefaceEntryIndex(INDEX_NONE) , bRenameRequested(false)
119 Пустое тело функции.
```

<a id="sym-1036870"></a>

## FSubTypefaceListViewEntry::FSubTypefaceListViewEntry

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 122 · function

```
FSubTypefaceListViewEntry::FSubTypefaceListViewEntry(FCompositeFont * const InCompositeFont,const int32 InSubTypefaceEntryIndex)
```

AST · строки 122–127

```
123 Инициализирует — : CompositeFont(InCompositeFont) , SubTypefaceEntryIndex(InSubTypefaceEntryIndex) , bRenameRequested(false)
126 Пустое тело функции.
```

<a id="sym-1036871"></a>

## FSubTypefaceListViewEntry::Reset

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 129 · function

```
void FSubTypefaceListViewEntry::Reset()
```

AST · строки 129–132

```
131 Записывает в *this значение FSubTypefaceListViewEntry()
```

<a id="sym-1036872"></a>

## FSubTypefaceListViewEntry::GetSubTypefaceEntry

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 134 · function

```
FCompositeSubFont * FSubTypefaceListViewEntry::GetSubTypefaceEntry() const
```

AST · строки 134–137

```
136 Возвращает (CompositeFont && SubTypefaceEntryIndex < CompositeFont->SubTypefaces.Num()) ? &CompositeFont->SubTypefaces[SubTypefaceEntryIndex] : nullptr
```

<a id="sym-1036873"></a>

## FCharacterRangeTileViewEntry::FCharacterRangeTileViewEntry

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 146 · function

```
FCharacterRangeTileViewEntry::FCharacterRangeTileViewEntry()
```

AST · строки 146–150

```
147 Инициализирует — : SubTypefaceEntry() , RangeEntryIndex(INDEX_NONE)
149 Пустое тело функции.
```

<a id="sym-1036874"></a>

## FCharacterRangeTileViewEntry::FCharacterRangeTileViewEntry

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 152 · function

```
FCharacterRangeTileViewEntry::FCharacterRangeTileViewEntry(FSubTypefaceListViewEntryPtr InSubTypefaceEntry,const int32 InRangeEntryIndex)
```

AST · строки 152–156

```
153 Инициализирует — : SubTypefaceEntry(InSubTypefaceEntry) , RangeEntryIndex(InRangeEntryIndex)
155 Пустое тело функции.
```

<a id="sym-1036875"></a>

## FCharacterRangeTileViewEntry::Reset

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 158 · function

```
void FCharacterRangeTileViewEntry::Reset()
```

AST · строки 158–161

```
160 Записывает в *this значение FCharacterRangeTileViewEntry()
```

<a id="sym-1036876"></a>

## FCharacterRangeTileViewEntry::GetRange

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 163 · function

```
FInt32Range * FCharacterRangeTileViewEntry::GetRange() const
```

AST · строки 163–167

```
165 Объявляет — FCompositeSubFont* const SubTypefaceEntryPtr = (SubTypefaceEntry.IsValid()) ? SubTypefaceEntry->GetSubTypefaceEntry() : nullptr;
166 Возвращает (SubTypefaceEntryPtr && RangeEntryIndex < SubTypefaceEntryPtr->CharacterRanges.Num()) ? &SubTypefaceEntryPtr->CharacterRanges[RangeEntryIndex] : nullptr
```

<a id="sym-1036877"></a>

## SCompositeFontEditor::~SCompositeFontEditor

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 170 · function

```
SCompositeFontEditor::~SCompositeFontEditor()
```

AST · строки 170–172

```
171 Пустое тело функции.
```

<a id="sym-1036878"></a>

## SCompositeFontEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 174 · function

```
void SCompositeFontEditor::Construct(const FArguments & InArgs)
```

AST · строки 174–265

```
176 Записывает в FontEditorPtr значение InArgs._FontEditor
179 Вызывает FInternationalization::Get().OnCultureChanged().AddSP(this, &SCompositeFontEditor::FlushCachedFont)
181 Операция — ChildSlot [ SNew(SScrollBox) +SScrollBox::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(DefaultTypefaceEditor, STypefaceEditor) .CompositeFontEditor(this) .Typeface(this, &SCompositeFontEditor::GetDefaultTypeface) .TypefaceDisplayName(LOCTEXT("DefaultFontFamilyName", "Default Font Family")) .TypefaceDisplayNameToolTip(LOCTEXT("DefaultFontFamilyToolTip", "The font family that will be used as the primary font source, all sub-font families should match the size and style of this one")) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FallbackTypefaceEditor, STypefaceEditor) .CompositeFontEditor(this) .Typeface(this, &SCompositeFontEditor::GetFallbackTypeface) .TypefaceDisplayName(LOCTEXT("FallbackFontFamilyName", "Fallback Font Family")) .TypefaceDisplayNameToolTip(LOCTEXT("FallbackFontFamilyToolTip", "The font family that will be used as a catch-all fallback when neither the default font family or any sub-font families support a character")) .HeaderContent() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SNew(SFontScalingFactorEditor) .CompositeFontEditor(this) .FallbackFont(this, &SCompositeFontEditor::GetFallbackFont) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SFontOverrideSelector) .CompositeFontEditor(this) .TypefaceEditor_Lambda([this] { return FallbackTypefaceEditor.Get(); }) .Typeface(this, &SCompositeFontEditor::GetFallbackTypeface) .ParentTypeface(this, &SCompositeFontEditor::GetConstDefaultTypeface) ] // Hidden button using the same image as the sub-fonts to act as an alignment padding +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SButton) .Visibility(EVisibility::Hidden) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FontEditor.Button_Delete")) ] ] ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SubTypefaceEntriesListView, SListView<FSubTypefaceListViewEntryPtr>) .ListItemsSource(&SubTypefaceEntries) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SCompositeFontEditor::MakeSubTypefaceEntryWidget) ] ] ]
264 Вызывает UpdateSubTypefaceList()
```

<a id="sym-1036879"></a>

## SCompositeFontEditor::Construct::__anon8623b2070102

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 230 · function

```
SCompositeFontEditor::Construct::__anon8623b2070102
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — [this]
230 Возвращает FallbackTypefaceEditor.Get()
```

<a id="sym-1036880"></a>

## SCompositeFontEditor::Refresh

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 267 · function

```
void SCompositeFontEditor::Refresh()
```

AST · строки 267–274

```
269 Вызывает FlushCachedFont()
271 Вызывает DefaultTypefaceEditor->Refresh()
272 Вызывает FallbackTypefaceEditor->Refresh()
273 Вызывает UpdateSubTypefaceList()
```

<a id="sym-1036881"></a>

## SCompositeFontEditor::FlushCachedFont

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 276 · function

```
void SCompositeFontEditor::FlushCachedFont()
```

AST · строки 276–290

```
278 Объявляет — FCompositeFont* const CompositeFont = GetCompositeFont();
279 Если (CompositeFont)
281   Вызывает CompositeFont->MakeDirty()
282   Вызывает FSlateApplication::Get().GetRenderer()->GetFontCache()->FlushCompositeFont(*CompositeFont)
285 Объявляет — TSharedPtr<IFontEditor> FontEditor = FontEditorPtr.Pin();
286 Если (FontEditor.IsValid())
288   Вызывает FontEditor->RefreshPreview()
```

<a id="sym-1036882"></a>

## SCompositeFontEditor::GetFontObject

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 292 · function

```
UFont * SCompositeFontEditor::GetFontObject() const
```

AST · строки 292–296

```
294 Объявляет — TSharedPtr<IFontEditor> FontEditor = FontEditorPtr.Pin();
295 Возвращает (FontEditor.IsValid()) ? FontEditor->GetFont() : nullptr
```

<a id="sym-1036883"></a>

## SCompositeFontEditor::GetCompositeFont

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 298 · function

```
FCompositeFont * SCompositeFontEditor::GetCompositeFont() const
```

AST · строки 298–302

```
300 Объявляет — UFont* const FontObject = GetFontObject();
301 Возвращает (FontObject) ? &FontObject->GetMutableInternalCompositeFont() : nullptr
```

<a id="sym-1036884"></a>

## SCompositeFontEditor::GetDefaultTypeface

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 304 · function

```
FTypeface * SCompositeFontEditor::GetDefaultTypeface() const
```

AST · строки 304–308

```
306 Объявляет — UFont* const FontObject = GetFontObject();
307 Возвращает (FontObject) ? &FontObject->GetMutableInternalCompositeFont().DefaultTypeface : nullptr
```

<a id="sym-1036885"></a>

## SCompositeFontEditor::GetConstDefaultTypeface

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 310 · function

```
const FTypeface * SCompositeFontEditor::GetConstDefaultTypeface() const
```

Возвращает результат GetDefaultTypeface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает GetDefaultTypeface()
```

<a id="sym-1036886"></a>

## SCompositeFontEditor::GetFallbackTypeface

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 315 · function

```
FTypeface * SCompositeFontEditor::GetFallbackTypeface() const
```

AST · строки 315–319

```
317 Объявляет — UFont* const FontObject = GetFontObject();
318 Возвращает (FontObject) ? &FontObject->GetMutableInternalCompositeFont().FallbackTypeface.Typeface : nullptr
```

<a id="sym-1036887"></a>

## SCompositeFontEditor::GetConstFallbackTypeface

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 321 · function

```
const FTypeface * SCompositeFontEditor::GetConstFallbackTypeface() const
```

Возвращает результат GetFallbackTypeface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает GetFallbackTypeface()
```

<a id="sym-1036888"></a>

## SCompositeFontEditor::GetFallbackFont

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 326 · function

```
FCompositeFallbackFont * SCompositeFontEditor::GetFallbackFont() const
```

AST · строки 326–330

```
328 Объявляет — UFont* const FontObject = GetFontObject();
329 Возвращает (FontObject) ? &FontObject->GetMutableInternalCompositeFont().FallbackTypeface : nullptr
```

<a id="sym-1036889"></a>

## SCompositeFontEditor::UpdateSubTypefaceList

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 332 · function

```
void SCompositeFontEditor::UpdateSubTypefaceList()
```

AST · строки 332–354

```
334 Перебор — for(FSubTypefaceListViewEntryPtr& SubTypefaceListViewEntry : SubTypefaceEntries)
336   Вызывает SubTypefaceListViewEntry->Reset()
339 Объявляет — FCompositeFont* const CompositeFontPtr = GetCompositeFont();
340 Если (CompositeFontPtr)
342   Вызывает SubTypefaceEntries.Empty(CompositeFontPtr->SubTypefaces.Num())
344   Цикл — for(int32 SubTypefaceEntryIndex = 0; SubTypefaceEntryIndex < CompositeFontPtr->SubTypefaces.Num(); ++SubTypefaceEntryIndex)
346     Вызывает SubTypefaceEntries.Add(MakeShareable(new FSubTypefaceListViewEntry(CompositeFontPtr, SubTypefaceEntryIndex)))
351 Вызывает SubTypefaceEntries.Add(MakeShareable(new FSubTypefaceListViewEntry()))
353 Вызывает SubTypefaceEntriesListView->RequestListRefresh()
```

<a id="sym-1036890"></a>

## SCompositeFontEditor::MakeSubTypefaceEntryWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 356 · function

```
TSharedRef<ITableRow> SCompositeFontEditor::MakeSubTypefaceEntryWidget(FSubTypefaceListViewEntryPtr InSubTypefaceEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 356–409

```
358 Объявляет — TSharedPtr<SWidget> EntryWidget;
360 Если (InSubTypefaceEntry->SubTypefaceEntryIndex == INDEX_NONE)
363   Записывает в EntryWidget значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("AddSubFontFamilyTooltip", "Add a sub-font family to this composite font")) .OnClicked(this, &SCompositeFontEditor::OnAddSubFontFamily) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FontEditor.Button_Add")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("AddSubFontFamily", "Add Sub-Font Family")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] ] ]
395 Иначе
397   Записывает в EntryWidget значение SNew(SSubTypefaceEditor) .CompositeFontEditor(this) .SubTypeface(InSubTypefaceEntry) .ParentTypeface(this, &SCompositeFontEditor::GetConstDefaultTypeface) .OnDeleteSubFontFamily(this, &SCompositeFontEditor::OnDeleteSubFontFamily)
404 Возвращает SNew(STableRow<FSubTypefaceListViewEntryPtr>, OwnerTable) [ EntryWidget.ToSharedRef() ]
```

<a id="sym-1036891"></a>

## SCompositeFontEditor::OnAddSubFontFamily

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 411 · function

```
FReply SCompositeFontEditor::OnAddSubFontFamily()
```

AST · строки 411–430

```
413 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSubFontFamily", "Add Sub-Font Family"));
414 Вызывает GetFontObject()->Modify()
416 Объявляет — FCompositeFont* const CompositeFontPtr = GetCompositeFont();
417 Если (CompositeFontPtr)
419   Объявляет — const int32 NewSubFontIndex = CompositeFontPtr->SubTypefaces.Add(FCompositeSubFont());
420   Вызывает UpdateSubTypefaceList()
423   Вызывает check(SubTypefaceEntries.IsValidIndex(NewSubFontIndex))
424   Записывает в SubTypefaceEntries[NewSubFontIndex]->bRenameRequested значение true
426   Вызывает FlushCachedFont()
429 Возвращает FReply::Handled()
```

<a id="sym-1036892"></a>

## SCompositeFontEditor::OnDeleteSubFontFamily

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 432 · function

```
void SCompositeFontEditor::OnDeleteSubFontFamily(const FSubTypefaceListViewEntryPtr & SubTypefaceEntryToRemove)
```

AST · строки 432–445

```
434 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSubFontFamily", "Delete Sub-Font Family"));
435 Вызывает GetFontObject()->Modify()
437 Объявляет — FCompositeFont* const CompositeFontPtr = GetCompositeFont();
438 Если (CompositeFontPtr)
440   Вызывает CompositeFontPtr->SubTypefaces.RemoveAt(SubTypefaceEntryToRemove->SubTypefaceEntryIndex)
441   Вызывает UpdateSubTypefaceList()
443   Вызывает FlushCachedFont()
```

<a id="sym-1036893"></a>

## STypefaceEditor::~STypefaceEditor

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 447 · function

```
STypefaceEditor::~STypefaceEditor()
```

AST · строки 447–449

```
448 Пустое тело функции.
```

<a id="sym-1036894"></a>

## STypefaceEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 451 · function

```
void STypefaceEditor::Construct(const FArguments & InArgs)
```

AST · строки 451–510

```
453 Записывает в CompositeFontEditorPtr значение InArgs._CompositeFontEditor
454 Записывает в Typeface значение InArgs._Typeface
456 Операция — ChildSlot .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(0.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 8.0f, 16.0f, 8.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SAssignNew(NameEditableTextBox, SInlineEditableTextBlock) .Text(InArgs._TypefaceDisplayName) .ToolTipText(InArgs._TypefaceDisplayNameToolTip) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .OnTextCommitted(InArgs._OnDisplayNameCommitted) .IsReadOnly(!InArgs._OnDisplayNameCommitted.IsBound()) ] +SHorizontalBox::Slot() .AutoWidth() [ InArgs._HeaderContent.Widget ] ] +SVerticalBox::Slot() .AutoHeight() [ InArgs._BodyContent.Widget ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 0.0f, 8.0f, 0.0f)) [ SAssignNew(TypefaceEntriesTileView, STileView<FTypefaceListViewEntryPtr>) .ListItemsSource(&TypefaceEntries) .SelectionMode(ESelectionMode::None) .ItemWidth(180) .ItemHeight(120) .ItemAlignment(EListItemAlignment::LeftAligned) .OnGenerateTile(this, &STypefaceEditor::MakeTypefaceEntryWidget) ] ] ]
509 Вызывает UpdateFontList()
```

<a id="sym-1036895"></a>

## STypefaceEditor::Refresh

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 512 · function

```
void STypefaceEditor::Refresh()
```

Передаёт управление UpdateFontList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 512–515

```
514 Вызывает UpdateFontList()
```

<a id="sym-1036896"></a>

## STypefaceEditor::RequestRename

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 517 · function

```
void STypefaceEditor::RequestRename()
```

Передаёт управление NameEditableTextBox->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 517–520

```
519 Вызывает NameEditableTextBox->EnterEditingMode()
```

<a id="sym-1036897"></a>

## STypefaceEditor::UpdateFontList

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 522 · function

```
void STypefaceEditor::UpdateFontList()
```

AST · строки 522–545

```
524 Объявляет — FTypeface* const TypefacePtr = Typeface.Get(nullptr);
526 Перебор — for(FTypefaceListViewEntryPtr& TypefaceListViewEntry : TypefaceEntries)
528   Вызывает TypefaceListViewEntry->Reset()
531 Вызывает TypefaceEntries.Empty((TypefacePtr) ? TypefacePtr->Fonts.Num() : 0)
533 Если (TypefacePtr)
535   Цикл — for(int32 TypefaceEntryIndex = 0; TypefaceEntryIndex < TypefacePtr->Fonts.Num(); ++TypefaceEntryIndex)
537     Вызывает TypefaceEntries.Add(MakeShareable(new FTypefaceListViewEntry(Typeface, TypefaceEntryIndex)))
542 Вызывает TypefaceEntries.Add(MakeShareable(new FTypefaceListViewEntry()))
544 Вызывает TypefaceEntriesTileView->RequestListRefresh()
```

<a id="sym-1036898"></a>

## STypefaceEditor::MakeTypefaceEntryWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 547 · function

```
TSharedRef<ITableRow> STypefaceEditor::MakeTypefaceEntryWidget(FTypefaceListViewEntryPtr InTypefaceEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 547–606

```
549 Объявляет — TSharedPtr<SWidget> EntryWidget;
551 Если (InTypefaceEntry->TypefaceEntryIndex == INDEX_NONE)
554   Записывает в EntryWidget значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("AddFontTooltip", "Add a new font to this font family")) .OnClicked(this, &STypefaceEditor::OnAddFont) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(16.0f) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FontEditor.Button_Add")) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("AddFont", "Add Font")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .Justification(ETextJustify::Center) ] ] ]
588 Иначе
590   Записывает в EntryWidget значение SNew(STypefaceEntryEditor) .CompositeFontEditor(CompositeFontEditorPtr) .TypefaceEntry(InTypefaceEntry) .OnDeleteFont(this, &STypefaceEditor::OnDeleteFont) .OnVerifyFontName(this, &STypefaceEditor::OnVerifyFontName)
597 Возвращает SNew(STableRow<FTypefaceListViewEntryPtr>, OwnerTable) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 8.0f, 8.0f)) [ EntryWidget.ToSharedRef() ] ]
```

<a id="sym-1036899"></a>

## STypefaceEditor::OnAddFont

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 608 · function

```
FReply STypefaceEditor::OnAddFont()
```

AST · строки 608–642

```
610 Объявляет — FTypeface* const TypefacePtr = Typeface.Get(nullptr);
612 Если (TypefacePtr)
614   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddFont", "Add Font"));
615   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
617   Объявляет — TSet<FName> ExistingFontNames;
618   Перебор — for(const FTypefaceEntry& TypefaceEntry : TypefacePtr->Fonts)
620     Вызывает ExistingFontNames.Add(TypefaceEntry.Name)
624   Объявляет — static const FName BaseFontName("Font");
625   Объявляет — FName NewFontName = BaseFontName;
626   Цикл с условием — while(ExistingFontNames.Contains(NewFontName))
628     Вызывает NewFontName.SetNumber(NewFontName.GetNumber() + 1)
631   Объявляет — const int32 NewEntryIndex = TypefacePtr->Fonts.Add(FTypefaceEntry(NewFontName));
632   Вызывает UpdateFontList()
635   Вызывает check(TypefaceEntries.IsValidIndex(NewEntryIndex))
636   Записывает в TypefaceEntries[NewEntryIndex]->bRenameRequested значение true
638   Вызывает CompositeFontEditorPtr->FlushCachedFont()
641 Возвращает FReply::Handled()
```

<a id="sym-1036900"></a>

## STypefaceEditor::OnDeleteFont

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 644 · function

```
void STypefaceEditor::OnDeleteFont(const FTypefaceListViewEntryPtr & TypefaceEntryToRemove)
```

AST · строки 644–658

```
646 Объявляет — FTypeface* const TypefacePtr = Typeface.Get(nullptr);
648 Если (TypefacePtr && TypefaceEntryToRemove.IsValid() && TypefaceEntryToRemove->GetTypefaceEntry())
650   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteFont", "Delete Font"));
651   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
653   Вызывает TypefacePtr->Fonts.RemoveAt(TypefaceEntryToRemove->TypefaceEntryIndex)
654   Вызывает UpdateFontList()
656   Вызывает CompositeFontEditorPtr->FlushCachedFont()
```

<a id="sym-1036901"></a>

## STypefaceEditor::OnVerifyFontName

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 660 · function

```
bool STypefaceEditor::OnVerifyFontName(const FTypefaceListViewEntryPtr & TypefaceEntryBeingRenamed,const FName & NewName,FText & OutFailureReason) const
```

AST · строки 660–694

```
662 Объявляет — FTypeface* const TypefacePtr = Typeface.Get(nullptr);
663 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntryBeingRenamed->GetTypefaceEntry();
666 Если (NewName.IsNone())
668   Записывает в OutFailureReason значение LOCTEXT("Error_FontNameEmpty", "The font name cannot be empty or 'None'")
669   Возвращает false
673 Если (TypefaceEntryPtr && TypefaceEntryPtr->Name == NewName)
675   Возвращает true
679 Если (TypefacePtr)
681   Объявляет — const bool bNameExists = TypefacePtr->Fonts.ContainsByPredicate([&NewName](const FTypefaceEntry& TypefaceEntry) -> bool { return TypefaceEntry.Name == NewName; });
686   Если (bNameExists)
688     Записывает в OutFailureReason значение FText::Format(LOCTEXT("Error_DuplicateFontNameFmt", "A font with the name '{0}' already exists"), FText::FromName(NewName))
689     Возвращает false
693 Возвращает true
```

<a id="sym-1036902"></a>

## STypefaceEditor::OnVerifyFontName::__anon8623b2070202

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 682 · function

```
bool STypefaceEditor::OnVerifyFontName::__anon8623b2070202(const FTypefaceEntry& TypefaceEntry)
```

Лямбда AST · строки 682–684

```
681 Захват лямбды — [&NewName]
683 Возвращает TypefaceEntry.Name == NewName
```

<a id="sym-1036903"></a>

## STypefaceEntryEditor::~STypefaceEntryEditor

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 696 · function

```
STypefaceEntryEditor::~STypefaceEntryEditor()
```

AST · строки 696–698

```
697 Пустое тело функции.
```

<a id="sym-1036904"></a>

## STypefaceEntryEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 700 · function

```
void STypefaceEntryEditor::Construct(const FArguments & InArgs)
```

AST · строки 700–843

```
702 Записывает в CompositeFontEditorPtr значение InArgs._CompositeFontEditor
703 Записывает в TypefaceEntry значение InArgs._TypefaceEntry
704 Записывает в OnDeleteFont значение InArgs._OnDeleteFont
705 Записывает в OnVerifyFontName значение InArgs._OnVerifyFontName
707 Вызывает CacheSubFaceData()
709 Объявляет — TSharedPtr<FSubFaceInfo> InitiallySelectedSubFace;
710 Если (FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry())
712   Объявляет — const int32 SubFaceIndex = TypefaceEntryPtr->Font.GetSubFaceIndex();
713   Если (SubFacesData.IsValidIndex(SubFaceIndex))
715     Записывает в InitiallySelectedSubFace значение SubFacesData[SubFaceIndex]
719 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) [ SAssignNew(NameEditableTextBox, SInlineEditableTextBlock) .Text(this, &STypefaceEntryEditor::GetTypefaceEntryName) .ToolTipText(LOCTEXT("FontNameTooltip", "The name of this font within the font family (click to edit)")) .OnTextCommitted(this, &STypefaceEntryEditor::OnTypefaceEntryNameCommitted) .OnVerifyTextChanged(this, &STypefaceEntryEditor::OnTypefaceEntryChanged) ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UFontFace::StaticClass()) .ObjectPath(this, &STypefaceEntryEditor::GetFontFaceAssetPath) .OnObjectChanged(this, &STypefaceEntryEditor::OnFontFaceAssetChanged) .DisplayUseSelected(false) .DisplayBrowse(false) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("FontFilePathPickerToolTip", "Choose a font file from this computer")) .OnClicked(this, &STypefaceEntryEditor::OnBrowseTypefaceEntryFontPath) .ContentPadding(2.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Folder_Open) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) [ SAssignNew(SubFacesCombo, SComboBox<TSharedPtr<FSubFaceInfo>>) .Visibility(this, &STypefaceEntryEditor::GetSubFaceVisibility) .OptionsSource(&SubFacesData) .InitiallySelectedItem(InitiallySelectedSubFace) .ContentPadding(FMargin(4.0, 2.0)) .OnSelectionChanged(this, &STypefaceEntryEditor::OnSubFaceSelectionChanged) .OnGenerateWidget(this, &STypefaceEntryEditor::MakeSubFaceSelectionWidget) [ SNew(STextBlock) .Text(this, &STypefaceEntryEditor::GetCurrentSubFaceSelectionDisplayName) .ToolTipText(this, &STypefaceEntryEditor::GetCurrentSubFaceSelectionDisplayName) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) [ SNew(SButton) .ToolTipText(LOCTEXT("FontFaceUpgradeToolTip", "This font face has been upgraded from legacy data and needs to be split into its own asset before it can be edited.")) .Visibility(this, &STypefaceEntryEditor::GetUpgradeDataVisibility) .OnClicked(this, &STypefaceEntryEditor::OnUpgradeDataClicked) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(FMargin(0.0f, 0.0f, 2.0f, 0.0f)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FontFaceUpgradeBtn", "Upgrade Data")) ] ] ] +SVerticalBox::Slot() [ SNew(SSpacer) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("DeleteFontTooltip", "Remove this font from the font family")) .OnClicked(this, &STypefaceEntryEditor::OnDeleteFontClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FontEditor.Button_Delete")) ] ] ] ]
```

<a id="sym-1036905"></a>

## STypefaceEntryEditor::Tick

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 845 · function

```
void STypefaceEntryEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 845–852

```
847 Если (TypefaceEntry.IsValid() && TypefaceEntry->bRenameRequested)
849   Записывает в TypefaceEntry->bRenameRequested значение false
850   Вызывает NameEditableTextBox->EnterEditingMode()
```

<a id="sym-1036906"></a>

## STypefaceEntryEditor::GetTypefaceEntryName

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 854 · function

```
FText STypefaceEntryEditor::GetTypefaceEntryName() const
```

AST · строки 854–864

```
856 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
858 Если (TypefaceEntryPtr)
860   Возвращает FText::FromName(TypefaceEntryPtr->Name)
863 Возвращает FText::GetEmpty()
```

<a id="sym-1036907"></a>

## STypefaceEntryEditor::OnTypefaceEntryNameCommitted

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 866 · function

```
void STypefaceEntryEditor::OnTypefaceEntryNameCommitted(const FText & InNewName,ETextCommit::Type InCommitType)
```

AST · строки 866–879

```
868 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
870 Если (TypefaceEntryPtr)
872   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameFont", "Rename Font"));
873   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
875   Записывает в TypefaceEntryPtr->Name значение *InNewName.ToString()
877   Вызывает CompositeFontEditorPtr->FlushCachedFont()
```

<a id="sym-1036908"></a>

## STypefaceEntryEditor::OnTypefaceEntryChanged

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 881 · function

```
bool STypefaceEntryEditor::OnTypefaceEntryChanged(const FText & InNewName,FText & OutFailureReason) const
```

AST · строки 881–884

```
883 Возвращает !OnVerifyFontName.IsBound() || OnVerifyFontName.Execute(TypefaceEntry, *InNewName.ToString(), OutFailureReason)
```

<a id="sym-1036909"></a>

## STypefaceEntryEditor::GetFontFaceAssetPath

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 886 · function

```
FString STypefaceEntryEditor::GetFontFaceAssetPath() const
```

AST · строки 886–903

```
888 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
890 Если (TypefaceEntryPtr)
892   Объявляет — const UFontFace* FontFaceAsset = Cast<const UFontFace>(TypefaceEntryPtr->Font.GetFontFaceAsset());
895   Если (FontFaceAsset && FontFaceAsset->GetOutermost() != CompositeFontEditorPtr->GetFontObject()->GetOutermost())
897     Возвращает FontFaceAsset->GetPathName()
902 Возвращает FString()
```

<a id="sym-1036910"></a>

## STypefaceEntryEditor::OnFontFaceAssetChanged

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 905 · function

```
void STypefaceEntryEditor::OnFontFaceAssetChanged(const FAssetData & InAssetData)
```

AST · строки 905–919

```
907 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
909 Если (TypefaceEntryPtr)
911   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetFontFaceAsset", "Set Font Face Asset"));
912   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
914   Записывает в TypefaceEntryPtr->Font значение FFontData(InAssetData.GetAsset())
915   Вызывает CompositeFontEditorPtr->FlushCachedFont()
917   Вызывает CacheSubFaceData()
```

<a id="sym-1036911"></a>

## STypefaceEntryEditor::OnBrowseTypefaceEntryFontPath

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 921 · function

```
FReply STypefaceEntryEditor::OnBrowseTypefaceEntryFontPath()
```

AST · строки 921–950

```
923 Объявляет — IDesktopPlatform* const DesktopPlatform = FDesktopPlatformModule::Get();
925 Если (DesktopPlatform)
927   Объявляет — const FString DefaultPath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN);
929   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
930   Объявляет — const void* const ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
934   Объявляет — TArray<FString> OutFiles;
935   Если (DesktopPlatform->OpenFileDialog( ParentWindowHandle, LOCTEXT("FontPickerTitle", "Choose a font file...").ToString(), DefaultPath, TEXT(""), TEXT("All Font Files (*.ttf, *.ttc, *.otf, *.otc)|*.ttf;*.ttc;*.otf;*.otc|TrueType fonts (*.ttf, *.ttc)|*.ttf;*.ttc|OpenType fonts (*.otf, *.otc)|*.otf;*.otc"), EFileDialogFlags::None, OutFiles ))
945     Вызывает OnTypefaceEntryFontPathPicked(OutFiles[0])
949 Возвращает FReply::Handled()
```

<a id="sym-1036912"></a>

## STypefaceEntryEditor::OnTypefaceEntryFontPathPicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 952 · function

```
void STypefaceEntryEditor::OnTypefaceEntryFontPathPicked(const FString & InNewFontFilename)
```

AST · строки 952–976

```
954 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
956 Если (TypefaceEntryPtr)
958   Объявляет — UFontFace* TempFontFace = NewObject<UFontFace>();
959   Записывает в TempFontFace->SourceFilename значение InNewFontFilename
961   Объявляет — TArray<uint8> TempFontFaceData;
962   Если (FFileHelper::LoadFileToArray(TempFontFaceData, *TempFontFace->SourceFilename))
964     Вызывает TempFontFace->FontFaceData->SetData(MoveTemp(TempFontFaceData))
966     Объявляет — UFontFace* NewFontFaceAsset = SaveFontFaceAsAsset(TempFontFace, *FPaths::GetBaseFilename(TempFontFace->SourceFilename));
967     Если (NewFontFaceAsset)
969       Вызывает OnFontFaceAssetChanged(FAssetData(NewFontFaceAsset))
970       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewFontFaceAsset)
975 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(InNewFontFilename))
```

<a id="sym-1036913"></a>

## STypefaceEntryEditor::OnDeleteFontClicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 978 · function

```
FReply STypefaceEntryEditor::OnDeleteFontClicked()
```

AST · строки 978–983

```
980 Вызывает OnDeleteFont.ExecuteIfBound(TypefaceEntry)
982 Возвращает FReply::Handled()
```

<a id="sym-1036914"></a>

## STypefaceEntryEditor::CacheSubFaceData

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 985 · function

```
void STypefaceEntryEditor::CacheSubFaceData()
```

AST · строки 985–1009

```
987 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
989 Вызывает SubFacesData.Reset()
990 Если (TypefaceEntryPtr)
992   Объявляет — const UFontFace* FontFaceAsset = Cast<const UFontFace>(TypefaceEntryPtr->Font.GetFontFaceAsset());
993   Если (FontFaceAsset)
995     Вызывает SubFacesData.Reserve(FontFaceAsset->SubFaces.Num())
996     Цикл — for (int32 SubFaceIndex = 0; SubFaceIndex < FontFaceAsset->SubFaces.Num(); ++SubFaceIndex)
998       Объявляет — TSharedPtr<FSubFaceInfo> SubFace = SubFacesData.Add_GetRef(MakeShared<FSubFaceInfo>());
999       Записывает в SubFace->Index значение SubFaceIndex
1000       Записывает в SubFace->Description значение FText::FromString(FontFaceAsset->SubFaces[SubFaceIndex])
1005 Если (SubFacesCombo.IsValid())
1007   Вызывает SubFacesCombo->RefreshOptions()
```

<a id="sym-1036915"></a>

## STypefaceEntryEditor::GetSubFaceVisibility

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1011 · function

```
EVisibility STypefaceEntryEditor::GetSubFaceVisibility() const
```

AST · строки 1011–1028

```
1013 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
1015 Если (TypefaceEntryPtr)
1017   Объявляет — const UFontFace* FontFaceAsset = Cast<const UFontFace>(TypefaceEntryPtr->Font.GetFontFaceAsset());
1020   Если (FontFaceAsset && FontFaceAsset->SubFaces.Num() > 1)
1022     Возвращает EVisibility::Visible
1027 Возвращает EVisibility::Collapsed
```

<a id="sym-1036916"></a>

## STypefaceEntryEditor::GetCurrentSubFaceSelectionDisplayName

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1030 · function

```
FText STypefaceEntryEditor::GetCurrentSubFaceSelectionDisplayName() const
```

AST · строки 1030–1044

```
1032 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
1034 Если (TypefaceEntryPtr)
1036   Объявляет — const int32 SubFaceIndex = TypefaceEntryPtr->Font.GetSubFaceIndex();
1037   Если (SubFacesData.IsValidIndex(SubFaceIndex))
1039     Возвращает SubFacesData[SubFaceIndex]->Description
1043 Возвращает FText::GetEmpty()
```

<a id="sym-1036917"></a>

## STypefaceEntryEditor::OnSubFaceSelectionChanged

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1046 · function

```
void STypefaceEntryEditor::OnSubFaceSelectionChanged(TSharedPtr<FSubFaceInfo> InSubFace,ESelectInfo::Type)
```

AST · строки 1046–1059

```
1048 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
1050 Если (TypefaceEntryPtr && InSubFace.IsValid())
1052   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeSubFace", "Change Sub-Face"));
1053   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
1055   Вызывает TypefaceEntryPtr->Font.SetSubFaceIndex(InSubFace->Index)
1057   Вызывает CompositeFontEditorPtr->FlushCachedFont()
```

<a id="sym-1036918"></a>

## STypefaceEntryEditor::MakeSubFaceSelectionWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1061 · function

```
TSharedRef<SWidget> STypefaceEntryEditor::MakeSubFaceSelectionWidget(TSharedPtr<FSubFaceInfo> InSubFace)
```

AST · строки 1061–1067

```
1063 Возвращает SNew(STextBlock) .Text(InSubFace->Description) .ToolTipText(InSubFace->Description)
```

<a id="sym-1036919"></a>

## STypefaceEntryEditor::GetUpgradeDataVisibility

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1069 · function

```
EVisibility STypefaceEntryEditor::GetUpgradeDataVisibility() const
```

AST · строки 1069–1086

```
1071 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
1073 Если (TypefaceEntryPtr)
1075   Объявляет — const UFontFace* FontFaceAsset = Cast<const UFontFace>(TypefaceEntryPtr->Font.GetFontFaceAsset());
1078   Если (FontFaceAsset && FontFaceAsset->GetOutermost() == CompositeFontEditorPtr->GetFontObject()->GetOutermost())
1080     Возвращает EVisibility::Visible
1085 Возвращает EVisibility::Collapsed
```

<a id="sym-1036920"></a>

## STypefaceEntryEditor::OnUpgradeDataClicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1088 · function

```
FReply STypefaceEntryEditor::OnUpgradeDataClicked()
```

AST · строки 1088–1106

```
1090 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
1092 Если (TypefaceEntryPtr)
1094   Объявляет — const UFontFace* FontFaceAsset = Cast<const UFontFace>(TypefaceEntryPtr->Font.GetFontFaceAsset());
1095   Вызывает check(FontFaceAsset)
1097   Объявляет — UFontFace* NewFontFaceAsset = SaveFontFaceAsAsset(FontFaceAsset, nullptr);
1098   Если (NewFontFaceAsset)
1100     Вызывает OnFontFaceAssetChanged(FAssetData(NewFontFaceAsset))
1101     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewFontFaceAsset)
1105 Возвращает FReply::Handled()
```

<a id="sym-1036921"></a>

## STypefaceEntryEditor::SaveFontFaceAsAsset

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1108 · function

```
UFontFace * STypefaceEntryEditor::SaveFontFaceAsAsset(const UFontFace * InFontFace,const TCHAR * InDefaultNameOverride)
```

AST · строки 1108–1163

```
1110 Объявляет — const FString DefaultPackageName = CompositeFontEditorPtr->GetFontObject()->GetOutermost()->GetName();
1111 Объявляет — const FString DefaultPackagePath = FPackageName::GetLongPackagePath(DefaultPackageName);
1112 Объявляет — const FString DefaultFaceAssetName = InDefaultNameOverride ? FString(InDefaultNameOverride) : InFontFace->GetName();
1114 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
1115 Записывает в SaveAssetDialogConfig.DefaultPath значение DefaultPackagePath
1116 Записывает в SaveAssetDialogConfig.DefaultAssetName значение DefaultFaceAssetName
1117 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(InFontFace->GetClass()->GetClassPathName())
1118 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
1119 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveFontFaceDialogTitle", "Save Font Face")
1121 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1123 Объявляет — FString NewPackageName;
1124 Объявляет — bool bFilenameValid = false;
1125 Цикл с условием — while (!bFilenameValid)
1127   Записывает в NewPackageName значение ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig)
1128   Если (NewPackageName.IsEmpty())
1130     Записывает в bFilenameValid значение false
1131     Выходит из ближайшего цикла или switch — break;
1134   Записывает в NewPackageName значение FPackageName::ObjectPathToPackageName(NewPackageName)
1136   Объявляет — FText OutError;
1137   Записывает в bFilenameValid значение FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError)
1140 Если (bFilenameValid)
1142   Объявляет — const FString NewFaceAssetName = FPackageName::GetLongPackageAssetName(NewPackageName);
1143   Объявляет — UPackage* NewFaceAssetPackage = CreatePackage( *NewPackageName);
1145   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(GetMutableDefault<UFontFileImportFactory>(), UFontFace::StaticClass(), NewFaceAssetPackage, *NewFaceAssetName, *FPaths::GetExtension(InFontFace->GetFontFilename()))
1147   Объявляет — UFontFace* NewFaceAsset = Cast<UFontFace>(StaticDuplicateObject(InFontFace, NewFaceAssetPackage, *NewFaceAssetName));
1148   Если (NewFaceAsset)
1151     Вызывает NewFaceAsset->SetFlags(RF_Public | RF_Standalone)
1153     Вызывает NewFaceAsset->MarkPackageDirty()
1154     Вызывает FAssetRegistryModule::AssetCreated(NewFaceAsset)
1157   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(GetMutableDefault<UFontFileImportFactory>(), NewFaceAsset)
1159   Возвращает NewFaceAsset
1162 Возвращает nullptr
```

<a id="sym-1036922"></a>

## STypefaceEntryEditor::GetPreviewFontStyle

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1165 · function

```
FSlateFontInfo STypefaceEntryEditor::GetPreviewFontStyle() const
```

AST · строки 1165–1169

```
1167 Объявляет — FTypefaceEntry* const TypefaceEntryPtr = TypefaceEntry->GetTypefaceEntry();
1168 Возвращает FSlateFontInfo(CompositeFontEditorPtr->GetFontObject(), 9, (TypefaceEntryPtr) ? TypefaceEntryPtr->Name : NAME_None)
```

<a id="sym-1036923"></a>

## SSubTypefaceEditor::~SSubTypefaceEditor

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1171 · function

```
SSubTypefaceEditor::~SSubTypefaceEditor()
```

AST · строки 1171–1173

```
1172 Пустое тело функции.
```

<a id="sym-1036924"></a>

## SSubTypefaceEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1175 · function

```
void SSubTypefaceEditor::Construct(const FArguments & InArgs)
```

AST · строки 1175–1277

```
1177 Записывает в CompositeFontEditorPtr значение InArgs._CompositeFontEditor
1178 Записывает в SubTypeface значение InArgs._SubTypeface
1179 Записывает в ParentTypeface значение InArgs._ParentTypeface
1180 Записывает в OnDeleteSubFontFamily значение InArgs._OnDeleteSubFontFamily
1182 Операция — ChildSlot [ SAssignNew(TypefaceEditor, STypefaceEditor) .CompositeFontEditor(InArgs._CompositeFontEditor) .Typeface(this, &SSubTypefaceEditor::GetTypeface) .TypefaceDisplayName(this, &SSubTypefaceEditor::GetDisplayName) .OnDisplayNameCommitted(this, &SSubTypefaceEditor::OnDisplayNameCommitted) .TypefaceDisplayNameToolTip(LOCTEXT("FontFamilyNameTooltip", "The name of this font family (click to edit)")) .HeaderContent() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("CulturesLabel", "Cultures:")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SEditableTextBox) .MinDesiredWidth(20.0f) .ToolTipText(LOCTEXT("CulturesTooltip", "An optional semi-colon separated list of cultures that this sub-font should be used with (if specified, this sub-font will be favored by those cultures and ignored by others)")) .Text(this, &SSubTypefaceEditor::GetCultures) .OnTextCommitted(this, &SSubTypefaceEditor::OnCulturesCommitted) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SNew(SFontScalingFactorEditor) .CompositeFontEditor(CompositeFontEditorPtr) .FallbackFont_Lambda([this] { return (SubTypeface.IsValid()) ? SubTypeface->GetSubTypefaceEntry() : nullptr; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SFontOverrideSelector) .CompositeFontEditor(CompositeFontEditorPtr) .TypefaceEditor_Lambda([this] { return TypefaceEditor.Get(); }) .Typeface_Lambda([this] { return (SubTypeface.IsValid() && SubTypeface->GetSubTypefaceEntry()) ? &SubTypeface->GetSubTypefaceEntry()->Typeface : nullptr; }) .ParentTypeface(ParentTypeface) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("DeleteFontFamilyTooltip", "Remove this sub-font family from the composite font")) .OnClicked(this, &SSubTypefaceEditor::OnDeleteSubFontFamilyClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FontEditor.Button_Delete")) ] ] ] ] .BodyContent() [ SNew(SBox) .Padding(FMargin(8.0f, 0.0f, 8.0f, 0.0f)) [ SAssignNew(CharacterRangeEntriesTileView, STileView<FCharacterRangeTileViewEntryPtr>) .ListItemsSource(&CharacterRangeEntries) .SelectionMode(ESelectionMode::None) .ItemWidth(180) .ItemHeight(160) .ItemAlignment(EListItemAlignment::LeftAligned) .OnGenerateTile(this, &SSubTypefaceEditor::MakeCharacterRangesEntryWidget) ] ] ]
1276 Вызывает UpdateCharacterRangesList()
```

<a id="sym-1036925"></a>

## SSubTypefaceEditor::Construct::__anon8623b2070302

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1230 · function

```
SSubTypefaceEditor::Construct::__anon8623b2070302
```

Лямбда AST · строки 1230–1230

```
1230 Захват лямбды — [this]
1230 Возвращает (SubTypeface.IsValid()) ? SubTypeface->GetSubTypefaceEntry() : nullptr
```

<a id="sym-1036926"></a>

## SSubTypefaceEditor::Construct::__anon8623b2070402

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1239 · function

```
SSubTypefaceEditor::Construct::__anon8623b2070402
```

Лямбда AST · строки 1239–1239

```
1239 Захват лямбды — [this]
1239 Возвращает TypefaceEditor.Get()
```

<a id="sym-1036927"></a>

## SSubTypefaceEditor::Construct::__anon8623b2070502

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1240 · function

```
SSubTypefaceEditor::Construct::__anon8623b2070502
```

Лямбда AST · строки 1240–1240

```
1240 Захват лямбды — [this]
1240 Возвращает (SubTypeface.IsValid() && SubTypeface->GetSubTypefaceEntry()) ? &SubTypeface->GetSubTypefaceEntry()->Typeface : nullptr
```

<a id="sym-1036928"></a>

## SSubTypefaceEditor::Tick

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1279 · function

```
void SSubTypefaceEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1279–1286

```
1281 Если (SubTypeface.IsValid() && SubTypeface->bRenameRequested)
1283   Записывает в SubTypeface->bRenameRequested значение false
1284   Вызывает TypefaceEditor->RequestRename()
```

<a id="sym-1036929"></a>

## SSubTypefaceEditor::GetTypeface

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1288 · function

```
FTypeface * SSubTypefaceEditor::GetTypeface() const
```

AST · строки 1288–1292

```
1290 Объявляет — FCompositeSubFont* const SubTypefaceEntryPtr = SubTypeface->GetSubTypefaceEntry();
1291 Возвращает (SubTypefaceEntryPtr) ? &SubTypefaceEntryPtr->Typeface : nullptr
```

<a id="sym-1036930"></a>

## SSubTypefaceEditor::GetDisplayName

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1294 · function

```
FText SSubTypefaceEditor::GetDisplayName() const
```

AST · строки 1294–1306

```
1296 Объявляет — const FCompositeSubFont* const SubTypefaceEntryPtr = SubTypeface->GetSubTypefaceEntry();
1298 Если (SubTypefaceEntryPtr)
1300   Возвращает (SubTypefaceEntryPtr->EditorName.IsNone()) ? FText::Format(LOCTEXT("SubFontFamilyNameFmt", "Sub-Font Family #{0}"), FText::AsNumber(SubTypeface->SubTypefaceEntryIndex + 1)) : FText::FromName(SubTypefaceEntryPtr->EditorName)
1305 Возвращает FText::GetEmpty()
```

<a id="sym-1036931"></a>

## SSubTypefaceEditor::OnDisplayNameCommitted

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1308 · function

```
void SSubTypefaceEditor::OnDisplayNameCommitted(const FText & InNewName,ETextCommit::Type InCommitType)
```

AST · строки 1308–1327

```
1310 Объявляет — FCompositeSubFont* const SubTypefaceEntryPtr = SubTypeface->GetSubTypefaceEntry();
1312 Если (SubTypefaceEntryPtr)
1314   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetFontFamilyDisplayName", "Set Font Family Display Name"));
1315   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
1317   Объявляет — const FText DefaultText = FText::Format(LOCTEXT("SubFontFamilyNameFmt", "Sub-Font Family #{0}"), FText::AsNumber(SubTypeface->SubTypefaceEntryIndex + 1));
1318   Если (InNewName.ToString().Equals(DefaultText.ToString()))
1320     Записывает в SubTypefaceEntryPtr->EditorName значение NAME_None
1322   Иначе
1324     Записывает в SubTypefaceEntryPtr->EditorName значение *InNewName.ToString()
```

<a id="sym-1036932"></a>

## SSubTypefaceEditor::OnDeleteSubFontFamilyClicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1329 · function

```
FReply SSubTypefaceEditor::OnDeleteSubFontFamilyClicked()
```

AST · строки 1329–1334

```
1331 Вызывает OnDeleteSubFontFamily.ExecuteIfBound(SubTypeface)
1333 Возвращает FReply::Handled()
```

<a id="sym-1036933"></a>

## SSubTypefaceEditor::UpdateCharacterRangesList

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1336 · function

```
void SSubTypefaceEditor::UpdateCharacterRangesList()
```

AST · строки 1336–1359

```
1338 Объявляет — FCompositeSubFont* const SubTypefaceEntryPtr = SubTypeface->GetSubTypefaceEntry();
1340 Перебор — for(FCharacterRangeTileViewEntryPtr& CharacterRangeTileViewEntry : CharacterRangeEntries)
1342   Вызывает CharacterRangeTileViewEntry->Reset()
1345 Вызывает CharacterRangeEntries.Empty((SubTypefaceEntryPtr) ? SubTypefaceEntryPtr->CharacterRanges.Num() : 0)
1347 Если (SubTypefaceEntryPtr)
1349   Цикл — for(int32 CharacterRangeIndex = 0; CharacterRangeIndex < SubTypefaceEntryPtr->CharacterRanges.Num(); ++CharacterRangeIndex)
1351     Вызывает CharacterRangeEntries.Add(MakeShareable(new FCharacterRangeTileViewEntry(SubTypeface, CharacterRangeIndex)))
1356 Вызывает CharacterRangeEntries.Add(MakeShareable(new FCharacterRangeTileViewEntry()))
1358 Вызывает CharacterRangeEntriesTileView->RequestListRefresh()
```

<a id="sym-1036934"></a>

## SSubTypefaceEditor::MakeCharacterRangesEntryWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1361 · function

```
TSharedRef<ITableRow> SSubTypefaceEditor::MakeCharacterRangesEntryWidget(FCharacterRangeTileViewEntryPtr InCharacterRangeEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1361–1443

```
1363 Объявляет — TSharedPtr<SWidget> EntryWidget;
1365 Если (InCharacterRangeEntry->RangeEntryIndex == INDEX_NONE)
1368   Записывает в EntryWidget значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("AddCharacterRangeTooltip", "Add a new character range to this sub-font family")) .OnClicked(this, &SSubTypefaceEditor::OnAddCharacterRangeClicked) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(16.0f) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FontEditor.Button_Add")) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("AddCharacterRange", "Add Character Range")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .Justification(ETextJustify::Center) ] ] ]
1402 Иначе
1404   Записывает в EntryWidget значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(SCharacterRangeEditor) .CompositeFontEditor(CompositeFontEditorPtr) .CharacterRange(InCharacterRangeEntry) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("DeleteCharacterRangeTooltip", "Remove this character range from the sub-font family")) .OnClicked(this, &SSubTypefaceEditor::OnDeleteCharacterRangeClicked, InCharacterRangeEntry) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FontEditor.Button_Delete")) ] ] ]
1434 Возвращает SNew(STableRow<FCharacterRangeTileViewEntryPtr>, OwnerTable) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 8.0f, 8.0f)) [ EntryWidget.ToSharedRef() ] ]
```

<a id="sym-1036935"></a>

## SSubTypefaceEditor::OnAddCharacterRangeClicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1445 · function

```
FReply SSubTypefaceEditor::OnAddCharacterRangeClicked()
```

AST · строки 1445–1462

```
1447 Объявляет — FCompositeSubFont* const SubTypefaceEntryPtr = SubTypeface->GetSubTypefaceEntry();
1449 Если (SubTypefaceEntryPtr)
1451   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCharacterRange", "Add Character Range"));
1452   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
1454   Вызывает SubTypefaceEntryPtr->CharacterRanges.Add(FInt32Range::Empty())
1456   Вызывает UpdateCharacterRangesList()
1458   Вызывает CompositeFontEditorPtr->FlushCachedFont()
1461 Возвращает FReply::Handled()
```

<a id="sym-1036936"></a>

## SSubTypefaceEditor::OnDeleteCharacterRangeClicked

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1464 · function

```
FReply SSubTypefaceEditor::OnDeleteCharacterRangeClicked(FCharacterRangeTileViewEntryPtr InCharacterRangeEntry)
```

AST · строки 1464–1481

```
1466 Объявляет — FCompositeSubFont* const SubTypefaceEntryPtr = SubTypeface->GetSubTypefaceEntry();
1468 Если (SubTypefaceEntryPtr)
1470   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteCharacterRange", "Delete Character Range"));
1471   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
1473   Вызывает SubTypefaceEntryPtr->CharacterRanges.RemoveAt(InCharacterRangeEntry->RangeEntryIndex)
1475   Вызывает UpdateCharacterRangesList()
1477   Вызывает CompositeFontEditorPtr->FlushCachedFont()
1480 Возвращает FReply::Handled()
```

<a id="sym-1036937"></a>

## SSubTypefaceEditor::GetCultures

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1483 · function

```
FText SSubTypefaceEditor::GetCultures() const
```

AST · строки 1483–1493

```
1485 Объявляет — FCompositeSubFont* const SubTypefaceEntryPtr = SubTypeface->GetSubTypefaceEntry();
1487 Если (SubTypefaceEntryPtr)
1489   Возвращает FText::FromString(SubTypefaceEntryPtr->Cultures)
1492 Возвращает FText::GetEmpty()
```

<a id="sym-1036938"></a>

## SSubTypefaceEditor::OnCulturesCommitted

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1495 · function

```
void SSubTypefaceEditor::OnCulturesCommitted(const FText & InCultures,ETextCommit::Type InCommitType)
```

AST · строки 1495–1505

```
1497 Объявляет — FCompositeSubFont* const SubTypefaceEntryPtr = SubTypeface->GetSubTypefaceEntry();
1499 Если (SubTypefaceEntryPtr)
1501   Записывает в SubTypefaceEntryPtr->Cultures значение InCultures.ToString()
1503   Вызывает CompositeFontEditorPtr->FlushCachedFont()
```

<a id="sym-1036939"></a>

## SCharacterRangeEditor::~SCharacterRangeEditor

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1507 · function

```
SCharacterRangeEditor::~SCharacterRangeEditor()
```

AST · строки 1507–1509

```
1508 Пустое тело функции.
```

<a id="sym-1036940"></a>

## SCharacterRangeEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1511 · function

```
void SCharacterRangeEditor::Construct(const FArguments & InArgs)
```

AST · строки 1511–1646

```
1513 Записывает в CompositeFontEditorPtr значение InArgs._CompositeFontEditor
1514 Записывает в CharacterRange значение InArgs._CharacterRange
1516 Вызывает CacheCurrentRangeSelection()
1519 Объявляет — TSharedPtr<FUnicodeBlockRange> CurrentRangeSelectionItem;
1521 Объявляет — TArrayView<const FUnicodeBlockRange> UnicodeBlockRanges = FUnicodeBlockRange::GetUnicodeBlockRanges();
1522 Вызывает RangeSelectionComboData.Reserve(UnicodeBlockRanges.Num())
1523 Перебор — for(const FUnicodeBlockRange& UnicodeBlockRange : UnicodeBlockRanges)
1525   Вызывает RangeSelectionComboData.Emplace(MakeShared<FUnicodeBlockRange>(UnicodeBlockRange))
1527   Если (CurrentRangeSelection.IsSet() && CurrentRangeSelection->GetRange() == UnicodeBlockRange.GetRange())
1529     Записывает в CurrentRangeSelectionItem значение RangeSelectionComboData.Last()
1534 Операция — ChildSlot [ SNew(SVerticalBox) // Block selector +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 2.0f)) [ SAssignNew(RangeSelectionCombo, SComboBox<TSharedPtr<FUnicodeBlockRange>>) .OptionsSource(&RangeSelectionComboData) .InitiallySelectedItem(CurrentRangeSelectionItem) .ContentPadding(FMargin(4.0, 2.0)) .OnComboBoxOpening(this, &SCharacterRangeEditor::OnRangeSelectionComboOpening) .OnSelectionChanged(this, &SCharacterRangeEditor::OnRangeSelectionChanged) .OnGenerateWidget(this, &SCharacterRangeEditor::MakeRangeSelectionWidget) [ SNew(STextBlock) .Text(this, &SCharacterRangeEditor::GetCurrentRangeSelectionDisplayName) .ToolTipText(this, &SCharacterRangeEditor::GetCurrentRangeSelectionDisplayName) ] ] +SVerticalBox::Slot() [ SNew(SHorizontalBox) // Minimum column +SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SEditableTextBox) .Text(this, &SCharacterRangeEditor::GetRangeComponentAsTCHAR, 0) .OnTextCommitted(this, &SCharacterRangeEditor::OnRangeComponentCommittedAsTCHAR, 0) .ToolTipText(LOCTEXT("MinCharacterRangeEditCharTooltip", "Specifies the lower inclusive boundary of this character range as a literal unicode character.\nExample: If you wanted to use the range 'A-Z', this would be set to 'A'.")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SEditableTextBox) .Text(this, &SCharacterRangeEditor::GetRangeComponentAsHexString, 0) .OnTextCommitted(this, &SCharacterRangeEditor::OnRangeComponentCommittedAsHexString, 0) .ToolTipText(LOCTEXT("MinCharacterRangeEditHexTooltip", "Specifies the lower inclusive boundary of this character range as the hexadecimal value of a unicode character.\nExample: If you wanted to use the range '0x41-0x5A' (A-Z), this would be set to '0x41'.")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SNumericEntryBox<int32>) .Value(this, &SCharacterRangeEditor::GetRangeComponentAsOptional, 0) .OnValueCommitted(this, &SCharacterRangeEditor::OnRangeComponentCommittedAsNumeric, 0) .ToolTipText(LOCTEXT("MinCharacterRangeEditDecTooltip", "Specifies the lower inclusive boundary of this character range as the decimal value of a unicode character.\nExample: If you wanted to use the range '65-90' (A-Z), this would be set to '65'.")) ] ] // Separator +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FText::AsCultureInvariant(TEXT(" - "))) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] // Maximum column +SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SEditableTextBox) .Text(this, &SCharacterRangeEditor::GetRangeComponentAsTCHAR, 1) .OnTextCommitted(this, &SCharacterRangeEditor::OnRangeComponentCommittedAsTCHAR, 1) .ToolTipText(LOCTEXT("MaxCharacterRangeEditCharTooltip", "Specifies the upper inclusive boundary of this character range as a literal unicode character.\nExample: If you wanted to use the range 'A-Z', this would be set to 'Z'.")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SEditableTextBox) .Text(this, &SCharacterRangeEditor::GetRangeComponentAsHexString, 1) .OnTextCommitted(this, &SCharacterRangeEditor::OnRangeComponentCommittedAsHexString, 1) .ToolTipText(LOCTEXT("MaxCharacterRangeEditHexTooltip", "Specifies the upper inclusive boundary of this character range as the hexadecimal value of a unicode character.\nExample: If you wanted to use the range '0x41-0x5A' (A-Z), this would be set to '0x5A'.")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SNumericEntryBox<int32>) .Value(this, &SCharacterRangeEditor::GetRangeComponentAsOptional, 1) .OnValueCommitted(this, &SCharacterRangeEditor::OnRangeComponentCommittedAsNumeric, 1) .ToolTipText(LOCTEXT("MaxCharacterRangeEditDecTooltip", "Specifies the upper inclusive boundary of this character range as the decimal value of a unicode character.\nExample: If you wanted to use the range '65-90' (A-Z), this would be set to '90'.")) ] ] ] ]
```

<a id="sym-1036941"></a>

## SCharacterRangeEditor::GetRangeComponentAsTCHAR

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1648 · function

```
FText SCharacterRangeEditor::GetRangeComponentAsTCHAR(int32 InComponentIndex) const
```

AST · строки 1648–1653

```
1650 Объявляет — const int32 RangeComponent = GetRangeComponent(InComponentIndex);
1651 Объявляет — const TCHAR RangeComponentStr[] = { static_cast<TCHAR>(RangeComponent), 0 };
1652 Возвращает FText::AsCultureInvariant(RangeComponentStr)
```

<a id="sym-1036942"></a>

## SCharacterRangeEditor::GetRangeComponentAsHexString

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1655 · function

```
FText SCharacterRangeEditor::GetRangeComponentAsHexString(int32 InComponentIndex) const
```

AST · строки 1655–1659

```
1657 Объявляет — const int32 RangeComponent = GetRangeComponent(InComponentIndex);
1658 Возвращает FText::AsCultureInvariant(FString::Printf(TEXT("0x%04x"), RangeComponent))
```

<a id="sym-1036943"></a>

## SCharacterRangeEditor::GetRangeComponentAsOptional

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1661 · function

```
TOptional<int32> SCharacterRangeEditor::GetRangeComponentAsOptional(int32 InComponentIndex) const
```

Возвращает результат GetRangeComponent с аргументами InComponentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1661–1664

```
1663 Возвращает GetRangeComponent(InComponentIndex)
```

<a id="sym-1036944"></a>

## SCharacterRangeEditor::GetRangeComponent

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1666 · function

```
int32 SCharacterRangeEditor::GetRangeComponent(const int32 InComponentIndex) const
```

AST · строки 1666–1677

```
1668 Вызывает check(InComponentIndex == 0 || InComponentIndex == 1)
1670 Объявляет — const FInt32Range* const CharacterRangePtr = CharacterRange->GetRange();
1671 Если (CharacterRangePtr)
1673   Возвращает (InComponentIndex == 0) ? CharacterRangePtr->GetLowerBoundValue() : CharacterRangePtr->GetUpperBoundValue()
1676 Возвращает 0
```

<a id="sym-1036945"></a>

## SCharacterRangeEditor::OnRangeComponentCommittedAsTCHAR

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1679 · function

```
void SCharacterRangeEditor::OnRangeComponentCommittedAsTCHAR(const FText & InNewValue,ETextCommit::Type InCommitType,int32 InComponentIndex)
```

AST · строки 1679–1690

```
1681 Объявляет — const FString NewValueStr = InNewValue.ToString();
1682 Если (NewValueStr.Len() == 1)
1684   Вызывает SetRangeComponent(static_cast<int32>(NewValueStr[0]), InComponentIndex)
1686 Иначе
1686   Если (NewValueStr.Len() == 0)
1688     Вызывает SetRangeComponent(0, InComponentIndex)
```

<a id="sym-1036946"></a>

## SCharacterRangeEditor::OnRangeComponentCommittedAsHexString

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1692 · function

```
void SCharacterRangeEditor::OnRangeComponentCommittedAsHexString(const FText & InNewValue,ETextCommit::Type InCommitType,int32 InComponentIndex)
```

AST · строки 1692–1704

```
1694 Объявляет — const FString NewValueStr = InNewValue.ToString();
1695 Объявляет — const TCHAR* HexStart = NewValueStr.GetCharArray().GetData();
1696 Если (NewValueStr.StartsWith(TEXT("0x")))
1699   Обновляет HexStart операцией += с 2
1702 Объявляет — const int32 NewValue = FParse::HexNumber(HexStart);
1703 Вызывает SetRangeComponent(NewValue, InComponentIndex)
```

<a id="sym-1036947"></a>

## SCharacterRangeEditor::OnRangeComponentCommittedAsNumeric

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1706 · function

```
void SCharacterRangeEditor::OnRangeComponentCommittedAsNumeric(int32 InNewValue,ETextCommit::Type InCommitType,int32 InComponentIndex)
```

Передаёт управление SetRangeComponent с аргументами InNewValue, InComponentIndex. Сам вызов записан как отдельная инструкция.

AST · строки 1706–1709

```
1708 Вызывает SetRangeComponent(InNewValue, InComponentIndex)
```

<a id="sym-1036948"></a>

## SCharacterRangeEditor::SetRangeComponent

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1711 · function

```
void SCharacterRangeEditor::SetRangeComponent(const int32 InNewValue,const int32 InComponentIndex)
```

AST · строки 1711–1729

```
1713 Вызывает check(InComponentIndex == 0 || InComponentIndex == 1)
1715 Объявляет — FInt32Range* const CharacterRangePtr = CharacterRange->GetRange();
1716 Если (CharacterRangePtr)
1718   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateCharacterRange", "Update Character Range"));
1719   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
1721   Записывает в *CharacterRangePtr значение (InComponentIndex == 0) ? FInt32Range(FInt32Range::BoundsType::Inclusive(InNewValue), FInt32Range::BoundsType::Inclusive(CharacterRangePtr->GetUpperBoundValue())) : FInt32Range(FInt32Range::BoundsType::Inclusive(CharacterRangePtr->GetLowerBoundValue()), FInt32Range::BoundsType::Inclusive(InNewValue))
1725   Вызывает CacheCurrentRangeSelection()
1727   Вызывает CompositeFontEditorPtr->FlushCachedFont()
```

<a id="sym-1036949"></a>

## SCharacterRangeEditor::CacheCurrentRangeSelection

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1731 · function

```
void SCharacterRangeEditor::CacheCurrentRangeSelection()
```

AST · строки 1731–1749

```
1733 Вызывает CurrentRangeSelection.Reset()
1735 Объявляет — TArrayView<const FUnicodeBlockRange> UnicodeBlockRanges = FUnicodeBlockRange::GetUnicodeBlockRanges();
1738 Объявляет — FInt32Range* const CharacterRangePtr = CharacterRange->GetRange();
1739 Если (CharacterRangePtr)
1741   Перебор — for(const FUnicodeBlockRange& UnicodeBlockRange : UnicodeBlockRanges)
1743     Если (UnicodeBlockRange.GetRange() == *CharacterRangePtr)
1745       Записывает в CurrentRangeSelection значение UnicodeBlockRange
```

<a id="sym-1036950"></a>

## SCharacterRangeEditor::GetCurrentRangeSelectionDisplayName

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1751 · function

```
FText SCharacterRangeEditor::GetCurrentRangeSelectionDisplayName() const
```

AST · строки 1751–1754

```
1753 Возвращает CurrentRangeSelection.IsSet() ? CurrentRangeSelection->GetDisplayName() : LOCTEXT("UnicodeBlock_CustomSelection", "Custom")
```

<a id="sym-1036951"></a>

## SCharacterRangeEditor::OnRangeSelectionComboOpening

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1756 · function

```
void SCharacterRangeEditor::OnRangeSelectionComboOpening()
```

AST · строки 1756–1767

```
1758 Вызывает RangeSelectionComboData.Sort([](const TSharedPtr<FUnicodeBlockRange>& One, const TSharedPtr<FUnicodeBlockRange>& Two) { return One->GetDisplayName().CompareTo(Two->GetDisplayName()) < 0; })
1763 Если (RangeSelectionCombo.IsValid())
1765   Вызывает RangeSelectionCombo->RefreshOptions()
```

<a id="sym-1036952"></a>

## SCharacterRangeEditor::OnRangeSelectionComboOpening::__anon8623b2070602

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1759 · function

```
SCharacterRangeEditor::OnRangeSelectionComboOpening::__anon8623b2070602(const TSharedPtr<FUnicodeBlockRange>& One, const TSharedPtr<FUnicodeBlockRange>& Two)
```

Лямбда AST · строки 1759–1761

```
1758 Захват лямбды — []
1760 Возвращает One->GetDisplayName().CompareTo(Two->GetDisplayName()) < 0
```

<a id="sym-1036953"></a>

## SCharacterRangeEditor::OnRangeSelectionChanged

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1769 · function

```
void SCharacterRangeEditor::OnRangeSelectionChanged(TSharedPtr<FUnicodeBlockRange> InNewRangeSelection,ESelectInfo::Type)
```

AST · строки 1769–1785

```
1771 Если (InNewRangeSelection.IsValid())
1773   Объявляет — FInt32Range* const CharacterRangePtr = CharacterRange->GetRange();
1774   Если (CharacterRangePtr)
1776     Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateCharacterRange", "Update Character Range"));
1777     Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
1779     Записывает в *CharacterRangePtr значение InNewRangeSelection->GetRange()
1780     Записывает в CurrentRangeSelection значение *InNewRangeSelection
1782     Вызывает CompositeFontEditorPtr->FlushCachedFont()
```

<a id="sym-1036954"></a>

## SCharacterRangeEditor::MakeRangeSelectionWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1787 · function

```
TSharedRef<SWidget> SCharacterRangeEditor::MakeRangeSelectionWidget(TSharedPtr<FUnicodeBlockRange> InRangeSelection)
```

AST · строки 1787–1792

```
1789 Возвращает SNew(STextBlock) .Text(InRangeSelection->GetDisplayName()) .ToolTipText(FText::Format(LOCTEXT("RangeSelectionTooltipFmt", "{0} ({1})"), InRangeSelection->GetDisplayName(), FText::AsCultureInvariant(FString::Printf(TEXT("0x%04x - 0x%04x"), InRangeSelection->RangeLower, InRangeSelection->RangeUpper))))
```

<a id="sym-1036955"></a>

## SFontScalingFactorEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1794 · function

```
void SFontScalingFactorEditor::Construct(const FArguments & InArgs)
```

AST · строки 1794–1821

```
1796 Записывает в CompositeFontEditorPtr значение InArgs._CompositeFontEditor
1797 Записывает в FallbackFont значение InArgs._FallbackFont
1799 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("ScalingFactorLabel", "Scaling Factor:")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SNumericEntryBox<float>) .ToolTipText(LOCTEXT("ScalingFactorTooltip", "The scaling factor will adjust the size of the rendered glyphs so that you can tweak their size to match that of the default font family\nNote: Only applies to scalable font formats (ie, not to bitmap fonts)")) .Value(this, &SFontScalingFactorEditor::GetScalingFactorAsOptional) .OnValueCommitted(this, &SFontScalingFactorEditor::OnScalingFactorCommittedAsNumeric) ] ]
```

<a id="sym-1036956"></a>

## SFontScalingFactorEditor::GetScalingFactorAsOptional

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1823 · function

```
TOptional<float> SFontScalingFactorEditor::GetScalingFactorAsOptional() const
```

AST · строки 1823–1833

```
1825 Объявляет — const FCompositeFallbackFont* const FallbackFontPtr = FallbackFont.Get(nullptr);
1827 Если (FallbackFontPtr)
1829   Возвращает FallbackFontPtr->ScalingFactor
1832 Возвращает TOptional<float>()
```

<a id="sym-1036957"></a>

## SFontScalingFactorEditor::OnScalingFactorCommittedAsNumeric

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1835 · function

```
void SFontScalingFactorEditor::OnScalingFactorCommittedAsNumeric(float InNewValue,ETextCommit::Type InCommitType)
```

AST · строки 1835–1848

```
1837 Объявляет — FCompositeFallbackFont* const FallbackFontPtr = FallbackFont.Get(nullptr);
1839 Если (FallbackFontPtr)
1841   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetScalingFactor", "Set Scaling Factor"));
1842   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
1844   Записывает в FallbackFontPtr->ScalingFactor значение InNewValue
1846   Вызывает CompositeFontEditorPtr->FlushCachedFont()
```

<a id="sym-1036958"></a>

## SFontOverrideSelector::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1850 · function

```
void SFontOverrideSelector::Construct(const FArguments & InArgs)
```

AST · строки 1850–1873

```
1852 Записывает в CompositeFontEditorPtr значение InArgs._CompositeFontEditor
1853 Записывает в TypefaceEditor значение InArgs._TypefaceEditor
1854 Записывает в Typeface значение InArgs._Typeface
1855 Записывает в ParentTypeface значение InArgs._ParentTypeface
1857 Операция — ChildSlot [ SAssignNew(FontOverrideCombo, SComboBox<TSharedPtr<FName>>) .OptionsSource(&FontOverrideComboData) .ContentPadding(FMargin(4.0, 2.0)) .Visibility(this, &SFontOverrideSelector::GetAddFontOverrideVisibility) .IsEnabled(this, &SFontOverrideSelector::IsFontOverrideComboEnabled) .OnComboBoxOpening(this, &SFontOverrideSelector::OnAddFontOverrideComboOpening) .OnSelectionChanged(this, &SFontOverrideSelector::OnAddFontOverrideSelectionChanged) .OnGenerateWidget(this, &SFontOverrideSelector::MakeAddFontOverrideWidget) [ SNew(STextBlock) .Text(LOCTEXT("AddFontOverride", "Add Font Override")) .ToolTipText(LOCTEXT("AddFontOverrideTooltip", "Override a font from the default font family to ensure it will be used when drawing a glyph in the range of this sub-font family")) ] ]
```

<a id="sym-1036959"></a>

## SFontOverrideSelector::GetAddFontOverrideVisibility

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1875 · function

```
EVisibility SFontOverrideSelector::GetAddFontOverrideVisibility() const
```

AST · строки 1875–1878

```
1877 Возвращает (ParentTypeface.Get(nullptr)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1036960"></a>

## SFontOverrideSelector::IsFontOverrideComboEnabled

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1880 · function

```
bool SFontOverrideSelector::IsFontOverrideComboEnabled() const
```

AST · строки 1880–1903

```
1882 Объявляет — FTypeface* const TypefacePtr = Typeface.Get(nullptr);
1883 Объявляет — const FTypeface* const ParentTypefacePtr = ParentTypeface.Get(nullptr);
1885 Если (TypefacePtr && ParentTypefacePtr)
1888   Перебор — for (const FTypefaceEntry& ParentTypefaceEntry : ParentTypefacePtr->Fonts)
1890     Объявляет — const bool bIsOverridden = TypefacePtr->Fonts.ContainsByPredicate([&ParentTypefaceEntry](const FTypefaceEntry& LocalTypefaceEntry) { return LocalTypefaceEntry.Name == ParentTypefaceEntry.Name; });
1895     Если (!bIsOverridden)
1897       Возвращает true
1902 Возвращает false
```

<a id="sym-1036961"></a>

## SFontOverrideSelector::IsFontOverrideComboEnabled::__anon8623b2070702

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1891 · function

```
SFontOverrideSelector::IsFontOverrideComboEnabled::__anon8623b2070702(const FTypefaceEntry& LocalTypefaceEntry)
```

Лямбда AST · строки 1891–1893

```
1890 Захват лямбды — [&ParentTypefaceEntry]
1892 Возвращает LocalTypefaceEntry.Name == ParentTypefaceEntry.Name
```

<a id="sym-1036962"></a>

## SFontOverrideSelector::OnAddFontOverrideComboOpening

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1905 · function

```
void SFontOverrideSelector::OnAddFontOverrideComboOpening()
```

AST · строки 1905–1931

```
1907 Вызывает FontOverrideComboData.Reset()
1909 Объявляет — FTypeface* const TypefacePtr = Typeface.Get(nullptr);
1910 Объявляет — const FTypeface* const ParentTypefacePtr = ParentTypeface.Get(nullptr);
1912 Если (TypefacePtr && ParentTypefacePtr)
1914   Объявляет — TSet<FName> LocalFontNames;
1915   Перебор — for(const FTypefaceEntry& LocalTypefaceEntry : TypefacePtr->Fonts)
1917     Вызывает LocalFontNames.Add(LocalTypefaceEntry.Name)
1921   Перебор — for(const FTypefaceEntry& ParentTypefaceEntry : ParentTypefacePtr->Fonts)
1923     Если (!LocalFontNames.Contains(ParentTypefaceEntry.Name))
1925       Вызывает FontOverrideComboData.Add(MakeShareable(new FName(ParentTypefaceEntry.Name)))
1930 Вызывает FontOverrideCombo->RefreshOptions()
```

<a id="sym-1036963"></a>

## SFontOverrideSelector::OnAddFontOverrideSelectionChanged

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1933 · function

```
void SFontOverrideSelector::OnAddFontOverrideSelectionChanged(TSharedPtr<FName> InNewSelection,ESelectInfo::Type)
```

AST · строки 1933–1951

```
1935 Объявляет — FTypeface* const TypefacePtr = Typeface.Get(nullptr);
1937 Если (TypefacePtr && InNewSelection.IsValid() && !InNewSelection->IsNone())
1939   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddFontOverride", "Add Font Override"));
1940   Вызывает CompositeFontEditorPtr->GetFontObject()->Modify()
1942   Вызывает TypefacePtr->Fonts.Add(FTypefaceEntry(*InNewSelection))
1944   Если (STypefaceEditor* TypefaceEditorPtr = TypefaceEditor.Get(nullptr))
1946     Вызывает TypefaceEditorPtr->Refresh()
1949   Вызывает CompositeFontEditorPtr->FlushCachedFont()
```

<a id="sym-1036964"></a>

## SFontOverrideSelector::MakeAddFontOverrideWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.cpp, строка 1953 · function

```
TSharedRef<SWidget> SFontOverrideSelector::MakeAddFontOverrideWidget(TSharedPtr<FName> InFontEntry)
```

AST · строки 1953–1958

```
1955 Возвращает SNew(STextBlock) .Text(FText::FromName(*InFontEntry))
```

<a id="sym-1036965"></a>

## SCompositeFontEditor::SLATE_BEGIN_ARGS

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 59 · function

```
SCompositeFontEditor::SLATE_BEGIN_ARGS(SCompositeFontEditor)
```

AST · строки 59–61

```
60 Инициализирует — : _FontEditor()
61 Пустое тело функции.
```

<a id="sym-1036966"></a>

## SCompositeFontEditor::SLATE_ARGUMENT

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 64 · prototype

```
SCompositeFontEditor::SLATE_ARGUMENT(TWeakPtr<IFontEditor>,FontEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Pointer back to the Font editor tool that owns us
```

<a id="sym-1036967"></a>

## SCompositeFontEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 72 · prototype

```
void SCompositeFontEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036878)

Комментарий исходника

```
SCompoundWidget interface
```

<a id="sym-1036968"></a>

## SCompositeFontEditor::Refresh

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 75 · prototype

```
void SCompositeFontEditor::Refresh()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036880)

Комментарий исходника

```
Refresh the editor in response to an external change
```

<a id="sym-1036969"></a>

## SCompositeFontEditor::FlushCachedFont

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 78 · prototype

```
void SCompositeFontEditor::FlushCachedFont()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036881)

Комментарий исходника

```
Flush the font cache for the current font
```

<a id="sym-1036970"></a>

## SCompositeFontEditor::GetFontObject

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 81 · prototype

```
UFont * SCompositeFontEditor::GetFontObject() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036882)

Комментарий исходника

```
Get the root font object being edited
```

<a id="sym-1036971"></a>

## SCompositeFontEditor::GetCompositeFont

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 85 · prototype

```
FCompositeFont * SCompositeFontEditor::GetCompositeFont() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036883)

Комментарий исходника

```
Get the composite font being edited
```

<a id="sym-1036972"></a>

## SCompositeFontEditor::GetDefaultTypeface

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 88 · prototype

```
FTypeface * SCompositeFontEditor::GetDefaultTypeface() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036884)

Комментарий исходника

```
Get the default typeface
```

<a id="sym-1036973"></a>

## SCompositeFontEditor::GetConstDefaultTypeface

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 91 · prototype

```
const FTypeface * SCompositeFontEditor::GetConstDefaultTypeface() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036885)

Комментарий исходника

```
Get the default typeface
```

<a id="sym-1036974"></a>

## SCompositeFontEditor::GetFallbackTypeface

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 94 · prototype

```
FTypeface * SCompositeFontEditor::GetFallbackTypeface() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036886)

Комментарий исходника

```
Get the fallback typeface
```

<a id="sym-1036975"></a>

## SCompositeFontEditor::GetConstFallbackTypeface

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 97 · prototype

```
const FTypeface * SCompositeFontEditor::GetConstFallbackTypeface() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036887)

Комментарий исходника

```
Get the fallback typeface
```

<a id="sym-1036976"></a>

## SCompositeFontEditor::GetFallbackFont

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 100 · prototype

```
FCompositeFallbackFont * SCompositeFontEditor::GetFallbackFont() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036888)

Комментарий исходника

```
Get the fallback font
```

<a id="sym-1036977"></a>

## SCompositeFontEditor::UpdateSubTypefaceList

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 103 · prototype

```
void SCompositeFontEditor::UpdateSubTypefaceList()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036889)

Комментарий исходника

```
Update the list of sub-typefaces in this composite font
```

<a id="sym-1036978"></a>

## SCompositeFontEditor::MakeSubTypefaceEntryWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 106 · prototype

```
TSharedRef<ITableRow> SCompositeFontEditor::MakeSubTypefaceEntryWidget(FSubTypefaceListViewEntryPtr InSubTypefaceEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036890)

Комментарий исходника

```
Make the widget for an entry in the sub-typeface entries list view
```

<a id="sym-1036979"></a>

## SCompositeFontEditor::OnAddSubFontFamily

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 109 · prototype

```
FReply SCompositeFontEditor::OnAddSubFontFamily()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036891)

Комментарий исходника

```
Called in response to the "Add Sub-Font Family" button being clicked"
```

<a id="sym-1036980"></a>

## SCompositeFontEditor::OnDeleteSubFontFamily

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 112 · prototype

```
void SCompositeFontEditor::OnDeleteSubFontFamily(const FSubTypefaceListViewEntryPtr & SubTypefaceEntryToRemove)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036892)

Комментарий исходника

```
Delete the given sub-font family from this composite font
```

<a id="sym-1036981"></a>

## STypefaceEditor::SLATE_BEGIN_ARGS

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 133 · function

```
STypefaceEditor::SLATE_BEGIN_ARGS(STypefaceEditor)
```

AST · строки 133–141

```
134 Инициализирует — : _CompositeFontEditor(nullptr) , _Typeface(nullptr) , _TypefaceDisplayName() , _OnDisplayNameCommitted() , _TypefaceDisplayNameToolTip() , _HeaderContent() , _BodyContent()
141 Пустое тело функции.
```

<a id="sym-1036982"></a>

## STypefaceEditor::SLATE_ARGUMENT

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 144 · prototype

```
STypefaceEditor::SLATE_ARGUMENT(SCompositeFontEditor *,CompositeFontEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Pointer back to the composite font editor that owns us
```

<a id="sym-1036983"></a>

## STypefaceEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 170 · prototype

```
void STypefaceEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036894)

Комментарий исходника

```
SCompoundWidget interface
```

<a id="sym-1036984"></a>

## STypefaceEditor::Refresh

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 173 · prototype

```
void STypefaceEditor::Refresh()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036895)

Комментарий исходника

```
Refresh the editor in response to an external change
```

<a id="sym-1036985"></a>

## STypefaceEditor::RequestRename

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 176 · prototype

```
void STypefaceEditor::RequestRename()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036896)

Комментарий исходника

```
Request that we begin editing the display name
```

<a id="sym-1036986"></a>

## STypefaceEditor::UpdateFontList

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 180 · prototype

```
void STypefaceEditor::UpdateFontList()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036897)

Комментарий исходника

```
Update the list of fonts in this typeface
```

<a id="sym-1036987"></a>

## STypefaceEditor::MakeTypefaceEntryWidget

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 183 · prototype

```
TSharedRef<ITableRow> STypefaceEditor::MakeTypefaceEntryWidget(FTypefaceListViewEntryPtr InTypefaceEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036898)

Комментарий исходника

```
Make the widget for an entry in the typeface entries list view
```

<a id="sym-1036988"></a>

## STypefaceEditor::OnAddFont

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 186 · prototype

```
FReply STypefaceEditor::OnAddFont()
```

[Разбор связанной реализации](symbols-1037.md#sym-1036899)

Комментарий исходника

```
Called in response to the "Add Font" button being clicked"
```

<a id="sym-1036989"></a>

## STypefaceEditor::OnDeleteFont

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 189 · prototype

```
void STypefaceEditor::OnDeleteFont(const FTypefaceListViewEntryPtr & TypefaceEntryToRemove)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036900)

Комментарий исходника

```
Delete the given entry from this typeface
```

<a id="sym-1036990"></a>

## STypefaceEditor::OnVerifyFontName

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 192 · prototype

```
bool STypefaceEditor::OnVerifyFontName(const FTypefaceListViewEntryPtr & TypefaceEntryBeingRenamed,const FName & NewName,FText & OutFailureReason) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036901)

Комментарий исходника

```
Verify that the name of the given typeface entry is valid
```

<a id="sym-1036991"></a>

## STypefaceEntryEditor::DECLARE_DELEGATE_OneParam

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 214 · prototype

```
STypefaceEntryEditor::DECLARE_DELEGATE_OneParam(FOnDeleteFont,const FTypefaceListViewEntryPtr &)
```

Явное объявление · строки 214–214

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeleteFont,const FTypefaceListViewEntryPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1036992"></a>

## STypefaceEntryEditor::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 217 · prototype

```
STypefaceEntryEditor::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnVerifyFontName,const FTypefaceListViewEntryPtr &,const FName &,FText &)
```

Явное объявление · строки 217–217

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnVerifyFontName,const FTypefaceListViewEntryPtr &,const FName &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1036993"></a>

## STypefaceEntryEditor::SLATE_BEGIN_ARGS

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 219 · function

```
STypefaceEntryEditor::SLATE_BEGIN_ARGS(STypefaceEntryEditor)
```

AST · строки 219–224

```
220 Инициализирует — : _CompositeFontEditor(nullptr) , _TypefaceEntry() , _OnDeleteFont() , _OnVerifyFontName()
224 Пустое тело функции.
```

<a id="sym-1036994"></a>

## STypefaceEntryEditor::SLATE_ARGUMENT

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 227 · prototype

```
STypefaceEntryEditor::SLATE_ARGUMENT(SCompositeFontEditor *,CompositeFontEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Pointer back to the composite font editor that owns us
```

<a id="sym-1036995"></a>

## STypefaceEntryEditor::Construct

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 244 · prototype

```
void STypefaceEntryEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036904)

Комментарий исходника

```
SCompoundWidget interface
```

<a id="sym-1036996"></a>

## STypefaceEntryEditor::Tick

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 245 · prototype

```
void STypefaceEntryEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036905)

<a id="sym-1036997"></a>

## STypefaceEntryEditor::GetTypefaceEntryName

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 255 · prototype

```
FText STypefaceEntryEditor::GetTypefaceEntryName() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036906)

Комментарий исходника

```
Get the current name of this typeface entry
```

<a id="sym-1036998"></a>

## STypefaceEntryEditor::OnTypefaceEntryNameCommitted

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 258 · prototype

```
void STypefaceEntryEditor::OnTypefaceEntryNameCommitted(const FText & InNewName,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1037.md#sym-1036907)

Комментарий исходника

```
Set the current name of this typeface entry
```

<a id="sym-1036999"></a>

## STypefaceEntryEditor::OnTypefaceEntryChanged

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 261 · prototype

```
bool STypefaceEntryEditor::OnTypefaceEntryChanged(const FText & InNewName,FText & OutFailureReason) const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036908)

Комментарий исходника

```
Verify the given typename entry name is valid
```

<a id="sym-1037000"></a>

## STypefaceEntryEditor::GetFontFaceAssetPath

Source/Editor/FontEditor/Private/SCompositeFontEditor.h, строка 264 · prototype

```
FString STypefaceEntryEditor::GetFontFaceAssetPath() const
```

[Разбор связанной реализации](symbols-1037.md#sym-1036909)

Комментарий исходника

```
Get the path to the font face asset used by this typeface entry
```


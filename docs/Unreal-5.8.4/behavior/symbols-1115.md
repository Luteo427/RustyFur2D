# Записи 1114001–1115000

[По модулям](README.md) · [Предыдущий том](symbols-1114.md) · [Следующий том](symbols-1116.md)

<a id="sym-1114001"></a>

## UEditorEngine::Cleanse

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1241 · prototype

```
void UEditorEngine::Cleanse(bool ClearSelection,bool Redraw,const FText & TransReset,bool bTransReset=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125183)

Комментарий исходника

```
Cleans up after major events like e.g. map changes.

@param	ClearSelection	Whether to clear selection
@param	Redraw			Whether to redraw viewports
@param	TransReset		Human readable reason for resetting the transaction system
```

<a id="sym-1114002"></a>

## UEditorEngine::FinishAllSnaps

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1242 · function

```
void UEditorEngine::FinishAllSnaps()
```

AST · строки 1242–1242

```
1242 Пустое тело функции.
```

<a id="sym-1114003"></a>

## UEditorEngine::RedrawLevelEditingViewports

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1249 · function

```
void UEditorEngine::RedrawLevelEditingViewports(bool bInvalidateHitProxies=true)
```

AST · строки 1249–1249

```
1249 Пустое тело функции.
```

<a id="sym-1114004"></a>

## UEditorEngine::TakeHighResScreenShots

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1255 · function

```
void UEditorEngine::TakeHighResScreenShots()
```

AST · строки 1255–1255

```
1255 Пустое тело функции.
```

<a id="sym-1114005"></a>

## UEditorEngine::NoteSelectionChange

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1257 · function

```
void UEditorEngine::NoteSelectionChange(bool bNotify=true)
```

AST · строки 1257–1257

```
1257 Пустое тело функции.
```

<a id="sym-1114006"></a>

## UEditorEngine::AddActor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1270 · prototype

```
AActor * UEditorEngine::AddActor(ULevel * InLevel,UClass * Class,const FTransform & Transform,bool bSilent=false,EObjectFlags ObjectFlags=RF_Transactional,bool bSelectActor=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125279)

Комментарий исходника

```
Adds an actor to the world at the specified location.

@param	InLevel			Level in which to add the actor
@param	Class			A non-abstract, non-transient, placeable class.  Must be non-NULL.
@param	Transform		The world-space transform to spawn the actor with.
@param	bSilent			If true, suppress logging (optional, defaults to false).
@param	ObjectFlags		The object flags to place on the spawned actor.
@param	bSelectActor	Whether or not to select the spawned actor.
@return					A pointer to the newly added actor, or NULL if add failed.
```

<a id="sym-1114007"></a>

## UEditorEngine::AddExportTextActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1280 · prototype

```
TArray<AActor * > UEditorEngine::AddExportTextActors(const FString & ExportText,bool bSilent,EObjectFlags ObjectFlags=RF_Transactional)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125280)

Комментарий исходника

```
Adds actors to the world at the specified location using export text.

@param	ExportText		A T3D representation of the actor to create.
@param	bSilent			If true, suppress logging
@param	ObjectFlags		The object flags to place on the spawned actor.
@return					A pointer to the newly added actor, or NULL if add failed.
```

<a id="sym-1114008"></a>

## UEditorEngine::NoteActorMovement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1282 · function

```
void UEditorEngine::NoteActorMovement()
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 1282–1282

```
1282 Вызывает check(0)
```

<a id="sym-1114009"></a>

## UEditorEngine::CreateTrans

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1283 · prototype

```
UTransactor * UEditorEngine::CreateTrans()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125815)

<a id="sym-1114010"></a>

## UEditorEngine::PlayEditorSound

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1286 · prototype

```
void UEditorEngine::PlayEditorSound(const FString & SoundAssetName)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125189)

Комментарий исходника

```
Plays an editor sound, loading the sound on demand if necessary (if the user has sounds enabled.)  The reference to the sound asset is not retained.
```

<a id="sym-1114011"></a>

## UEditorEngine::PlayEditorSound

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1289 · prototype

```
void UEditorEngine::PlayEditorSound(USoundBase * InSound)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125190)

Комментарий исходника

```
Plays an editor sound (if the user has sounds enabled.)
```

<a id="sym-1114012"></a>

## UEditorEngine::CanPlayEditorSound

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1294 · prototype

```
bool UEditorEngine::CanPlayEditorSound() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125191)

Комментарий исходника

```
Returns true if currently able to play a sound and if the user has sounds enabled.
```

<a id="sym-1114013"></a>

## UEditorEngine::GetPreviewAudioComponent

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1300 · prototype

```
UAudioComponent * UEditorEngine::GetPreviewAudioComponent()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125186)

Комментарий исходника

```
Returns the preview audio component
```

<a id="sym-1114014"></a>

## UEditorEngine::ResetPreviewAudioComponent

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1308 · prototype

```
UAudioComponent * UEditorEngine::ResetPreviewAudioComponent(USoundBase * Sound=nullptr,USoundNode * SoundNode=nullptr)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125187)

Комментарий исходника

```
Returns an audio component linked to the current scene that it is safe to play a sound on

@param	Sound		A sound to attach to the audio component
@param	SoundNode	A sound node that is attached to the audio component when the sound is NULL
```

<a id="sym-1114015"></a>

## UEditorEngine::PlayPreviewSound

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1316 · prototype

```
UAudioComponent * UEditorEngine::PlayPreviewSound(USoundBase * Sound,USoundNode * SoundNode=nullptr)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125188)

Комментарий исходника

```
Plays a preview of a specified sound or node

@param	Sound		A sound to attach to the audio component
@param	SoundNode	A sound node that is attached to the audio component when the sound is NULL
```

<a id="sym-1114016"></a>

## UEditorEngine::ClearPreviewComponents

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1321 · prototype

```
void UEditorEngine::ClearPreviewComponents()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125192)

Комментарий исходника

```
Clean up any world specific editor components so they can be GC correctly
```

<a id="sym-1114017"></a>

## UEditorEngine::CloseEditedWorldAssets

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1327 · prototype

```
void UEditorEngine::CloseEditedWorldAssets(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125193)

Комментарий исходника

```
Close all the edit windows for assets that are owned by the world being closed
```

<a id="sym-1114018"></a>

## UEditorEngine::RedrawAllViewports

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1334 · prototype

```
void UEditorEngine::RedrawAllViewports(bool bInvalidateHitProxies=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125795)

Комментарий исходника

```
Redraws all editor viewport clients.

@param	bInvalidateHitProxies		[opt] If true (the default), invalidates cached hit proxies too.
```

<a id="sym-1114019"></a>

## UEditorEngine::InvalidateChildViewports

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1337 · function

```
void UEditorEngine::InvalidateChildViewports(FSceneViewStateInterface * InParentView,bool bInvalidateHitProxies=true)
```

AST · строки 1337–1337

```
1337 Пустое тело функции.
```

<a id="sym-1114020"></a>

## UEditorEngine::FindActorFactoryForActorClass

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1345 · prototype

```
UActorFactory * UEditorEngine::FindActorFactoryForActorClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125281)

Комментарий исходника

```
Looks for an appropriate actor factory for the specified UClass.

@param	InClass		The class to find the factory for.
@return				A pointer to the factory to use.  NULL if no factories support this class.
```

<a id="sym-1114021"></a>

## UEditorEngine::FindActorFactoryByClass

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1353 · prototype

```
UActorFactory * UEditorEngine::FindActorFactoryByClass(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125282)

Комментарий исходника

```
Looks for an actor factory spawned from the specified class.

@param	InClass		The factories class to find
@return				A pointer to the factory to use.  NULL if no factories support this class.
```

<a id="sym-1114022"></a>

## UEditorEngine::FindActorFactoryByClassForActorClass

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1362 · prototype

```
UActorFactory * UEditorEngine::FindActorFactoryByClassForActorClass(const UClass * InFactoryClass,const UClass * InActorClass)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125283)

Комментарий исходника

```
Looks for an actor factory spawned from the specified class, for the specified UClass for an actor.

@param	InFactoryClass		The factories class to find
@param	InActorClass		The class to find the factory for.
@return				A pointer to the factory to use.  NULL if no factories support this class.
```

<a id="sym-1114023"></a>

## UEditorEngine::UseActorFactoryOnCurrentSelection

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1371 · prototype

```
AActor * UEditorEngine::UseActorFactoryOnCurrentSelection(UActorFactory * Factory,const FTransform * InActorTransform,EObjectFlags ObjectFlags=RF_Transactional)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125266)

Комментарий исходника

```
Uses the supplied factory to create an actor at the clicked location and adds to level.

@param	Factory					The factory to create the actor from.  Must be non-NULL.
@param	ObjectFlags				[opt] The flags to apply to the actor when it is created
@return							A pointer to the new actor, or NULL on fail.
```

<a id="sym-1114024"></a>

## UEditorEngine::UseActorFactory

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1383 · prototype

```
AActor * UEditorEngine::UseActorFactory(UActorFactory * Factory,const FAssetData & AssetData,const FTransform * ActorLocation,EObjectFlags ObjectFlags=RF_Transactional)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125267)

Комментарий исходника

```
Uses the supplied factory to create an actor at the clicked location and adds to level.

@param	Factory					The factory to create the actor from.  Must be non-NULL.
@param	AssetData				The optional asset to base the actor construction on.
@param	ActorLocation			[opt] If null, positions the actor at the mouse location, otherwise specified. Default is null.
@param	bUseSurfaceOrientation	[opt] If true, align new actor's orientation to the underlying surface normal.  Default is false.
@param	ObjectFlags				[opt] The flags to apply to the actor when it is created
@return							A pointer to the new actor, or NULL on fail.
```

<a id="sym-1114025"></a>

## UEditorEngine::ReplaceSelectedActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1392 · prototype

```
void UEditorEngine::ReplaceSelectedActors(UActorFactory * Factory,const FAssetData & AssetData,bool bCopySourceProperties=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125268)

Комментарий исходника

```
Replaces the selected Actors with the same number of a different kind of Actor using the specified factory to spawn the new Actors
note that only Location, Rotation, Drawscale, Drawscale3D, Tag, and Group are copied from the old Actors

@param Factory - the Factory to use to create Actors
```

<a id="sym-1114026"></a>

## UEditorEngine::ReplaceActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1404 · prototype

```
void UEditorEngine::ReplaceActors(UActorFactory * Factory,const FAssetData & AssetData,const TArray<AActor * > & ActorsToReplace,TArray<AActor * > * OutNewActors=nullptr,bool bCopySourceProperties=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125269)

Комментарий исходника

```
Replaces specified Actors with the same number of a different kind of Actor using the specified factory to spawn the new Actors
note that only Location, Rotation, Drawscale, Drawscale3D, Tag, and Group are copied from the old Actors

@param Factory - the Factory to use to create Actors
@param AssetData - the asset to feed the Factory
@param ActorsToReplace - Actors to replace
@param OutNewActors - Actors that were created
```

<a id="sym-1114027"></a>

## UEditorEngine::ConvertBrushesToStaticMesh

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1416 · prototype

```
AActor * UEditorEngine::ConvertBrushesToStaticMesh(const FString & InStaticMeshPackageName,TArray<ABrush * > & InBrushesToConvert,const FVector & InPivotLocation)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125270)

Комментарий исходника

```
Converts passed in brushes into a single static mesh actor. 
Note: This replaces all the brushes with a single actor. This actor will not be attached to anything unless a single brush was converted.

@param	InStaticMeshPackageName		The name to save the brushes to.
@param	InBrushesToConvert			A list of brushes being converted.

@return							Returns the newly created actor with the newly created static mesh.
```

<a id="sym-1114028"></a>

## UEditorEngine::ConvertLightActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1428 · prototype

```
void UEditorEngine::ConvertLightActors(UClass * ConvertToClass)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125271)

Комментарий исходника

```
Converts passed in light actors into new actors of another type.
Note: This replaces the old actor with the new actor.
Most properties of the old actor that can be copied are copied to the new actor during this process.
Properties that can be copied are ones found in a common superclass between the actor to convert and the new class.
Common light component properties between the two classes are also copied

@param	ConvertToClass	The light class we are going to convert to.
```

<a id="sym-1114029"></a>

## UEditorEngine::DoConvertActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1446 · prototype

```
void UEditorEngine::DoConvertActors(const TArray<AActor * > & ActorsToConvert,UClass * ConvertToClass,const TSet<FString> & ComponentsToConsider,bool bUseSpecialCases,const FString & InStaticMeshPackageName)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125273)

Комментарий исходника

```
Converts passed in actors into new actors of the specified type.
Note: This replaces the old actors with brand new actors while attempting to preserve as many properties as possible.
Properties of the actors components are also attempted to be copied for any component names supplied in the third parameter.
If a component name is specified, it is only copied if a component of the specified name exists in the source and destination actors,
as well as in the class default object of the class of the source actor, and that all three of those components share a common base class.
This approach is used instead of simply accepting component classes to copy because some actors could potentially have multiple of the same
component type.

@param	ActorsToConvert				Array of actors which should be converted to the new class type
@param	ConvertToClass				Class to convert the provided actors to
@param	ComponentsToConsider		Names of components to consider for property copying as well
@param	bUseSpecialCases			If true, looks for classes that can be handled by hardcoded conversions
@param	InStaticMeshPackageName		The name to save the brushes to.
```

<a id="sym-1114030"></a>

## UEditorEngine::ConvertActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1458 · prototype

```
void UEditorEngine::ConvertActors(const TArray<AActor * > & ActorsToConvert,UClass * ConvertToClass,const TSet<FString> & ComponentsToConsider,bool bUseSpecialCases=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125272)

Комментарий исходника

```
Sets up for a potentially deferred ConvertActors call, based on if any brushes are being converted to a static mesh. If one (or more)
are being converted, the user will need to put in a package before the process continues.

@param	ActorsToConvert			Array of actors which should be converted to the new class type
@param	ConvertToClass			Class to convert the provided actors to
@param	ComponentsToConsider	Names of components to consider for property copying as well
@param	bUseSpecialCases		If true, looks for classes that can be handled by hardcoded conversions
```

<a id="sym-1114031"></a>

## UEditorEngine::SetPreviewMeshMode

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1465 · prototype

```
void UEditorEngine::SetPreviewMeshMode(bool bState)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125285)

Комментарий исходника

```
Changes the state of preview mesh mode to on or off.

@param	bState	Enables the preview mesh mode if true; Disables the preview mesh mode if false.
```

<a id="sym-1114032"></a>

## UEditorEngine::UpdatePreviewMesh

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1470 · prototype

```
void UEditorEngine::UpdatePreviewMesh()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125286)

Комментарий исходника

```
Updates the position of the preview mesh in the level.
```

<a id="sym-1114033"></a>

## UEditorEngine::CyclePreviewMesh

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1475 · prototype

```
void UEditorEngine::CyclePreviewMesh()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125287)

Комментарий исходника

```
Changes the preview mesh to the next one.
```

<a id="sym-1114034"></a>

## UEditorEngine::edactCopySelected

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1483 · function

```
void UEditorEngine::edactCopySelected(UWorld * InWorld,FString * DestinationData=nullptr)
```

AST · строки 1483–1483

```
1483 Пустое тело функции.
```

<a id="sym-1114035"></a>

## UEditorEngine::edactPasteSelected

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1494 · function

```
void UEditorEngine::edactPasteSelected(UWorld * InWorld,bool bDuplicate,bool bOffsetLocations,bool bWarnIfHidden,const FString * SourceData=nullptr)
```

AST · строки 1494–1494

```
1494 Пустое тело функции.
```

<a id="sym-1114036"></a>

## UEditorEngine::edactDuplicateSelected

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1502 · function

```
void UEditorEngine::edactDuplicateSelected(ULevel * InLevel,bool bOffsetLocations)
```

AST · строки 1502–1502

```
1502 Пустое тело функции.
```

<a id="sym-1114037"></a>

## UEditorEngine::edactDeleteSelected

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1513 · function

```
bool UEditorEngine::edactDeleteSelected(UWorld * InWorld,bool bVerifyDeletionCanHappen=true,bool bWarnAboutReferences=true,bool bWarnAboutSoftReferences=true)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1513–1513

```
1513 Возвращает true
```

<a id="sym-1114038"></a>

## UEditorEngine::ShouldAbortActorDeletion

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1522 · function

```
bool UEditorEngine::ShouldAbortActorDeletion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1522–1522

```
1522 Возвращает false
```

<a id="sym-1114039"></a>

## UEditorEngine::csgRebuild

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1530 · prototype

```
void UEditorEngine::csgRebuild(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124455)

Комментарий исходника

```
Rebuild the level's Bsp from the level's CSG brushes.

@param InWorld	The world in which the rebuild the CSG brushes for
```

<a id="sym-1114040"></a>

## UEditorEngine::polyFindBrush

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1542 · prototype

```
bool UEditorEngine::polyFindBrush(UModel * InModel,int32 iSurf,FPoly & Poly)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124457)

Комментарий исходника

```
Find the Brush EdPoly corresponding to a given Bsp surface.

@param InModel	Model to get poly from
@param iSurf		surface index
@param Poly		

returns true if poly not available
```

<a id="sym-1114041"></a>

## UEditorEngine::polyUpdateBrush

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1550 · prototype

```
void UEditorEngine::polyUpdateBrush(UModel * Model,int32 iSurf,bool bUpdateTexCoords,bool bOnlyRefreshSurfaceMaterials)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124458)

Комментарий исходника

```
Update a the brush EdPoly corresponding to a newly-changed
poly to reflect its new properties.

Doesn't do any transaction tracking.
```

<a id="sym-1114042"></a>

## UEditorEngine::polyGetLinkedPolys

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1556 · prototype

```
void UEditorEngine::polyGetLinkedPolys(ABrush * InBrush,FPoly * InPoly,TArray<FPoly> * InPolyList)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124459)

Комментарий исходника

```
Populates a list with all polys that are linked to the specified poly.  The
resulting list includes the original poly.
```

<a id="sym-1114043"></a>

## UEditorEngine::polyGetOuterEdgeList

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1562 · prototype

```
void UEditorEngine::polyGetOuterEdgeList(TArray<FPoly> * InPolyList,TArray<FEdge> * InEdgeList)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124461)

Комментарий исходника

```
Takes a list of polygons and returns a list of the outside edges (edges which are not shared
by other polys in the list).
```

<a id="sym-1114044"></a>

## UEditorEngine::polySplitOverlappingEdges

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1568 · prototype

```
void UEditorEngine::polySplitOverlappingEdges(TArray<FPoly> * InPolyList,TArray<FPoly> * InResult)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124460)

Комментарий исходника

```
Takes a list of polygons and creates a new list of polys which have no overlapping edges.  It splits
edges as necessary to achieve this.
```

<a id="sym-1114045"></a>

## UEditorEngine::polySetAndClearPolyFlags

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1574 · prototype

```
void UEditorEngine::polySetAndClearPolyFlags(UModel * Model,uint32 SetBits,uint32 ClearBits,bool SelectedOnly,bool UpdateBrush)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124456)

Комментарий исходника

```
Sets and clears all Bsp node flags.  Affects all nodes, even ones that don't
really exist.
```

<a id="sym-1114046"></a>

## UEditorEngine::SelectActor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1577 · function

```
void UEditorEngine::SelectActor(AActor * Actor,bool bInSelected,bool bNotify,bool bSelectEvenIfHidden=false,bool bForceRefresh=false)
```

AST · строки 1577–1577

```
1577 Пустое тело функции.
```

<a id="sym-1114047"></a>

## UEditorEngine::CanSelectActor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1578 · function

```
bool UEditorEngine::CanSelectActor(AActor * Actor,bool bInSelected,bool bSelectEvenIfHidden=false,bool bWarnIfLevelLocked=false) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1578–1578

```
1578 Возвращает true
```

<a id="sym-1114048"></a>

## UEditorEngine::SelectGroup

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1579 · function

```
void UEditorEngine::SelectGroup(class AGroupActor * InGroupActor,bool bForceSelection=false,bool bInSelected=true,bool bNotify=true)
```

AST · строки 1579–1579

```
1579 Пустое тело функции.
```

<a id="sym-1114049"></a>

## UEditorEngine::SelectComponent

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1580 · function

```
void UEditorEngine::SelectComponent(class UActorComponent * Component,bool bInSelected,bool bNotify,bool bSelectEvenIfHidden=false)
```

AST · строки 1580–1580

```
1580 Пустое тело функции.
```

<a id="sym-1114050"></a>

## UEditorEngine::SelectBSPSurf

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1590 · function

```
void UEditorEngine::SelectBSPSurf(UModel * InModel,int32 iSurf,bool bSelected,bool bNoteSelectionChange)
```

AST · строки 1590–1590

```
1590 Пустое тело функции.
```

<a id="sym-1114051"></a>

## UEditorEngine::SelectNone

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1598 · function

```
void UEditorEngine::SelectNone(bool bNoteSelectionChange,bool bDeselectBSPSurfs,bool WarnAboutManyActors=true)
```

AST · строки 1598–1598

```
1598 Пустое тело функции.
```

<a id="sym-1114052"></a>

## UEditorEngine::DeselectAllSurfaces

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1603 · function

```
void UEditorEngine::DeselectAllSurfaces()
```

AST · строки 1603–1603

```
1603 Пустое тело функции.
```

<a id="sym-1114053"></a>

## UEditorEngine::polySelectAll

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1606 · prototype

```
void UEditorEngine::polySelectAll(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124463)

Комментарий исходника

```
Bsp Poly selection virtuals from EditorCsg.cpp.
```

<a id="sym-1114054"></a>

## UEditorEngine::polySelectMatchingGroups

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1607 · prototype

```
void UEditorEngine::polySelectMatchingGroups(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124464)

<a id="sym-1114055"></a>

## UEditorEngine::polySelectMatchingItems

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1608 · prototype

```
void UEditorEngine::polySelectMatchingItems(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124465)

<a id="sym-1114056"></a>

## UEditorEngine::polySelectCoplanars

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1609 · prototype

```
void UEditorEngine::polySelectCoplanars(UWorld * InWorld,UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124468)

<a id="sym-1114057"></a>

## UEditorEngine::polySelectAdjacents

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1610 · prototype

```
void UEditorEngine::polySelectAdjacents(UWorld * InWorld,UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124467)

<a id="sym-1114058"></a>

## UEditorEngine::polySelectAdjacentWalls

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1611 · prototype

```
void UEditorEngine::polySelectAdjacentWalls(UWorld * InWorld,UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124472)

<a id="sym-1114059"></a>

## UEditorEngine::polySelectAdjacentFloors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1612 · prototype

```
void UEditorEngine::polySelectAdjacentFloors(UWorld * InWorld,UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124473)

<a id="sym-1114060"></a>

## UEditorEngine::polySelectAdjacentSlants

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1613 · prototype

```
void UEditorEngine::polySelectAdjacentSlants(UWorld * InWorld,UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124474)

<a id="sym-1114061"></a>

## UEditorEngine::polySelectMatchingBrush

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1614 · prototype

```
void UEditorEngine::polySelectMatchingBrush(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124469)

<a id="sym-1114062"></a>

## UEditorEngine::polySelectMatchingMaterial

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1621 · prototype

```
void UEditorEngine::polySelectMatchingMaterial(UWorld * InWorld,bool bCurrentLevelOnly)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124470)

Комментарий исходника

```
Selects surfaces whose material matches that of any selected surfaces.

@param	bCurrentLevelOnly		If true, select
```

<a id="sym-1114063"></a>

## UEditorEngine::polySelectMatchingResolution

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1628 · prototype

```
void UEditorEngine::polySelectMatchingResolution(UWorld * InWorld,bool bCurrentLevelOnly)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124471)

Комментарий исходника

```
Selects surfaces whose lightmap resolution matches that of any selected surfaces.

@param	bCurrentLevelOnly		If true, select
```

<a id="sym-1114064"></a>

## UEditorEngine::polySelectReverse

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1630 · prototype

```
void UEditorEngine::polySelectReverse(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124475)

<a id="sym-1114065"></a>

## UEditorEngine::polyMemorizeSet

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1631 · prototype

```
void UEditorEngine::polyMemorizeSet(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124476)

<a id="sym-1114066"></a>

## UEditorEngine::polyRememberSet

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1632 · prototype

```
void UEditorEngine::polyRememberSet(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124477)

<a id="sym-1114067"></a>

## UEditorEngine::polyXorSet

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1633 · prototype

```
void UEditorEngine::polyXorSet(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124478)

<a id="sym-1114068"></a>

## UEditorEngine::polyUnionSet

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1634 · prototype

```
void UEditorEngine::polyUnionSet(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124479)

<a id="sym-1114069"></a>

## UEditorEngine::polyIntersectSet

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1635 · prototype

```
void UEditorEngine::polyIntersectSet(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124480)

<a id="sym-1114070"></a>

## UEditorEngine::polySelectZone

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1636 · prototype

```
void UEditorEngine::polySelectZone(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124481)

<a id="sym-1114071"></a>

## UEditorEngine::polyTexPan

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1639 · prototype

```
void UEditorEngine::polyTexPan(UModel * Model,int32 PanU,int32 PanV,int32 Absolute)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124495)

Комментарий исходника

```
Pan textures on selected polys.  Doesn't do transaction tracking.
```

<a id="sym-1114072"></a>

## UEditorEngine::polyTexScale

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1642 · prototype

```
void UEditorEngine::polyTexScale(UModel * Model,float UU,float UV,float VU,float VV,bool Absolute)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124496)

Комментарий исходника

```
Scale textures on selected polys. Doesn't do transaction tracking.
```

<a id="sym-1114073"></a>

## UEditorEngine::MapSelectOperation

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1645 · prototype

```
void UEditorEngine::MapSelectOperation(UWorld * InWorld,EBrushType BrushType)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124485)

Комментарий исходника

```
Map brush selection virtuals from EditorCsg.cpp.
```

<a id="sym-1114074"></a>

## UEditorEngine::MapSelectFlags

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1646 · prototype

```
void UEditorEngine::MapSelectFlags(UWorld * InWorld,uint32 Flags)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124487)

<a id="sym-1114075"></a>

## UEditorEngine::MapBrushGet

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1649 · prototype

```
void UEditorEngine::MapBrushGet(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124488)

Комментарий исходника

```
Put the first selected brush into the current Brush.
```

<a id="sym-1114076"></a>

## UEditorEngine::mapBrushPut

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1652 · prototype

```
void UEditorEngine::mapBrushPut()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124489)

Комментарий исходника

```
Replace all selected brushes with the current Brush.
```

<a id="sym-1114077"></a>

## UEditorEngine::mapSendToFirst

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1655 · prototype

```
void UEditorEngine::mapSendToFirst(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124491)

Комментарий исходника

```
Send all selected brushes in a level to the front of the hierarchy
```

<a id="sym-1114078"></a>

## UEditorEngine::mapSendToLast

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1658 · prototype

```
void UEditorEngine::mapSendToLast(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124492)

Комментарий исходника

```
Send all selected brushes in a level to the back of the hierarchy
```

<a id="sym-1114079"></a>

## UEditorEngine::mapSendToSwap

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1663 · prototype

```
void UEditorEngine::mapSendToSwap(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124493)

Комментарий исходника

```
Swaps position in the actor list for the first two selected actors in the current level
```

<a id="sym-1114080"></a>

## UEditorEngine::MapSetBrush

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1664 · prototype

```
void UEditorEngine::MapSetBrush(UWorld * InWorld,EMapSetBrushFlags PropertiesMask,uint16 BrushColor,FName Group,uint32 SetPolyFlags,uint32 ClearPolyFlags,uint32 BrushType,int32 DrawType)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124494)

<a id="sym-1114081"></a>

## UEditorEngine::bspRepartition

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1667 · prototype

```
void UEditorEngine::bspRepartition(UWorld * InWorld,int32 iNode)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124453)

Комментарий исходника

```
Bsp virtuals from Bsp.cpp.
```

<a id="sym-1114082"></a>

## UEditorEngine::bspNodeToFPoly

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1670 · prototype

```
int32 UEditorEngine::bspNodeToFPoly(UModel * Model,int32 iNode,FPoly * EdPoly)
```

Комментарий исходника

```
Convert a Bsp node to an EdPoly.  Returns number of vertices in Bsp node.
```

<a id="sym-1114083"></a>

## UEditorEngine::bspCleanup

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1676 · prototype

```
void UEditorEngine::bspCleanup(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124258)

Комментарий исходника

```
Clean up all nodes after a CSG operation.  Resets temporary bit flags and unlinks
empty leaves.  Removes zero-vertex nodes which have nonzero-vertex coplanars.
```

<a id="sym-1114084"></a>

## UEditorEngine::bspBuildFPolys

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1683 · prototype

```
void UEditorEngine::bspBuildFPolys(UModel * Model,bool SurfLinks,int32 iNode,TArray<FPoly> * DestArray=NULL)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124256)

Комментарий исходника

```
Build EdPoly list from a model's Bsp. Not transactional.
@param DestArray helps build bsp FPolys in non-main threads. It also allows to perform this action without GUndo 
interfering. Temporary results will be written to DestArray. Defaults to Model->Polys->Element
```

<a id="sym-1114085"></a>

## UEditorEngine::bspMergeCoplanars

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1684 · prototype

```
void UEditorEngine::bspMergeCoplanars(UModel * Model,bool RemapLinks,bool MergeDisparateTextures)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124257)

<a id="sym-1114086"></a>

## UEditorEngine::bspBrushCSG

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1699 · prototype

```
int32 UEditorEngine::bspBrushCSG(ABrush * Actor,UModel * Model,uint32 PolyFlags,EBrushType BrushType,ECsgOper CSGOper,bool bBuildBounds,bool bMergePolys,bool bReplaceNULLMaterialRefs,bool bShowProgressBar=true)
```

Комментарий исходника

```
Performs any CSG operation between the brush and the world.

@param	Actor							The brush actor to apply.
@param	Model							The model to apply the CSG operation to; typically the world's model.
@param	PolyFlags						PolyFlags to set on brush's polys.
@param	BrushType						The type of brush.
@param	CSGOper							The CSG operation to perform.
@param	bBuildBounds					If true, updates bounding volumes on Model for CSG_Add or CSG_Subtract operations.
@param	bMergePolys						If true, coplanar polygons are merged for CSG_Intersect or CSG_Deintersect operations.
@param	bReplaceNULLMaterialRefs		If true, replace NULL material references with a reference to the GB-selected material.
@param	bShowProgressBar				If true, display progress bar for complex brushes
@return									0 if nothing happened, 1 if the operation was error-free, or 1+N if N CSG errors occurred.
```

<a id="sym-1114087"></a>

## UEditorEngine::bspOptGeom

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1706 · prototype

```
void UEditorEngine::bspOptGeom(UModel * Model)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124261)

Комментарий исходника

```
Optimize a level's Bsp, eliminating T-joints where possible, and building side
links.  This does not always do a 100% perfect job, mainly due to imperfect 
levels, however it should never fail or return incorrect results.
```

<a id="sym-1114088"></a>

## UEditorEngine::BuildLighting

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1713 · prototype

```
void UEditorEngine::BuildLighting(const class FLightingBuildOptions & Options)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133580)

Комментарий исходника

```
Builds lighting information depending on passed in options.

@param	Options		Options determining on what and how lighting is built
```

<a id="sym-1114089"></a>

## UEditorEngine::UpdateBuildLighting

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1716 · prototype

```
void UEditorEngine::UpdateBuildLighting()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133581)

Комментарий исходника

```
Updates the asynchronous static light building
```

<a id="sym-1114090"></a>

## UEditorEngine::IsLightingBuildCurrentlyRunning

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1719 · prototype

```
bool UEditorEngine::IsLightingBuildCurrentlyRunning() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133582)

Комментарий исходника

```
Checks to see if the asynchronous lighting build is running or not
```

<a id="sym-1114091"></a>

## UEditorEngine::IsLightingBuildCurrentlyExporting

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1721 · prototype

```
bool UEditorEngine::IsLightingBuildCurrentlyExporting() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133583)

<a id="sym-1114092"></a>

## UEditorEngine::WarnIfLightingBuildIsCurrentlyRunning

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1724 · prototype

```
bool UEditorEngine::WarnIfLightingBuildIsCurrentlyRunning()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133584)

Комментарий исходника

```
Checks if asynchronous lighting is building, if so, it throws a warning notification and returns true
```

<a id="sym-1114093"></a>

## UEditorEngine::ImportFbxAnimation

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1735 · prototype

```
UAnimSequence * UEditorEngine::ImportFbxAnimation(USkeleton * Skeleton,UObject * Outer,class UFbxAnimSequenceImportData * ImportData,const TCHAR * InFilename,const TCHAR * AnimName,bool bImportMorphTracks)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133233)

Комментарий исходника

```
Open a Fbx file with the given name, and import each sequence with the supplied Skeleton.
This is only possible if each track expected in the Skeleton is found in the target file. If not the case, a warning is given and import is aborted.
If Skeleton is empty (ie. TrackBoneNames is empty) then we use this Fbx file to form the track names array.

@param Skeleton	The skeleton that animation is import into
@param Filename	The FBX filename
@param bImportMorphTracks	true to import any morph curve data.
```

<a id="sym-1114094"></a>

## UEditorEngine::ReimportFbxAnimation

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1747 · prototype

```
bool UEditorEngine::ReimportFbxAnimation(USkeleton * Skeleton,UAnimSequence * AnimSequence,class UFbxAnimSequenceImportData * ImportData,const TCHAR * InFilename,bool & bOutImportAll,const bool bFactoryShowOptions,UFbxImportUI * ReimportUI=nullptr)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133234)

Комментарий исходника

```
Reimport animation using SourceFilePath and SourceFileStamp 

@param Skeleton				The skeleton that animation is import into
@param AnimSequence			The existing AnimSequence.
@param ImportData			The import data of the existing AnimSequence
@param InFilename			The FBX filename
@param bOutImportAll			
@param bFactoryShowOptions	When true, create a UI popup asking the user for the reimport options.
@param ReimportUI			Optional parameter used to pass reimport options.
```

<a id="sym-1114095"></a>

## UEditorEngine::RenameObject

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1751 · prototype

```
void UEditorEngine::RenameObject(UObject * Object,UObject * NewOuter,const TCHAR * NewName,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125709)

Комментарий исходника

```
Object management.
```

<a id="sym-1114096"></a>

## UEditorEngine::AnalyzeLevel

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1754 · prototype

```
void UEditorEngine::AnalyzeLevel(ULevel * Level,FOutputDevice & Ar)
```

Комментарий исходника

```
Level management.
```

<a id="sym-1114097"></a>

## UEditorEngine::EditorUpdateComponents

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1759 · prototype

```
void UEditorEngine::EditorUpdateComponents()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125185)

Комментарий исходника

```
Updates all components in the current level's scene.
```

<a id="sym-1114098"></a>

## UEditorEngine::OnModalMessageDialog

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1769 · prototype

```
EAppReturnType::Type UEditorEngine::OnModalMessageDialog(EAppMsgCategory InMessageCategory,EAppMsgType::Type InMessage,const FText & InText,const FText & InTitle)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125261)

Комментарий исходника

```
Displays a modal message dialog 
@param	InMessageCategory Category of the message box
@param	InMessage	Type of the message box
@param	InText		Message to display
@param	InTitle		Title for the message box
@return	Returns the result of the modal message box
```

<a id="sym-1114099"></a>

## UEditorEngine::OnShouldLoadOnTop

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1776 · prototype

```
bool UEditorEngine::OnShouldLoadOnTop(const FString & Filename)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125262)

Комментарий исходника

```
Returns whether an object should replace an exisiting one or not 
@param	Filename		Filename of the package
@return	Returns whether the objects should replace the already existing ones.
```

<a id="sym-1114100"></a>

## UEditorEngine::PlayMap

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1787 · prototype

```
void UEditorEngine::PlayMap(const FVector * StartLocation=NULL,const FRotator * StartRotation=NULL,int32 DestinationConsole=-1,int32 InPlayInViewportIndex=-1,bool bUseMobilePreview=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131745)

Комментарий исходника

```
Makes a request to start a play from editor session (in editor or on a remote platform)
@param	StartLocation			If specified, this is the location to play from (via a PlayerStartPIE - Play From Here)
@param	StartRotation			If specified, this is the rotation to start playing at
@param	DestinationConsole		Where to play the game - -1 means in editor, 0 or more is an index into the GConsoleSupportContainer
@param	InPlayInViewportIndex	Viewport index to play the game in, or -1 to spawn a standalone PIE window
@param	bUseMobilePreview		True to enable mobile preview mode (PC platform only)
```

<a id="sym-1114101"></a>

## UEditorEngine::CanCookByTheBookInEditor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1794 · function

```
bool UEditorEngine::CanCookByTheBookInEditor(const FString & PlatformName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1794–1794

```
1794 Возвращает false
```

<a id="sym-1114102"></a>

## UEditorEngine::CanCookOnTheFlyInEditor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1799 · function

```
bool UEditorEngine::CanCookOnTheFlyInEditor(const FString & PlatformName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1799–1799

```
1799 Возвращает false
```

<a id="sym-1114103"></a>

## UEditorEngine::StartCookByTheBookInEditor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1804 · function

```
void UEditorEngine::StartCookByTheBookInEditor(const TArray<ITargetPlatform * > & TargetPlatforms,const TArray<FString> & CookMaps,const TArray<FString> & CookDirectories,const TArray<FString> & CookCultures,const TArray<FString> & IniMapSections)
```

AST · строки 1804–1804

```
1804 Пустое тело функции.
```

<a id="sym-1114104"></a>

## UEditorEngine::IsCookByTheBookInEditorFinished

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1809 · function

```
bool UEditorEngine::IsCookByTheBookInEditorFinished() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1809–1809

```
1809 Возвращает true
```

<a id="sym-1114105"></a>

## UEditorEngine::CancelCookByTheBookInEditor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1814 · function

```
void UEditorEngine::CancelCookByTheBookInEditor()
```

AST · строки 1814–1814

```
1814 Пустое тело функции.
```

<a id="sym-1114106"></a>

## UEditorEngine::RequestPlaySession

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1817 · prototype

```
void UEditorEngine::RequestPlaySession(const FRequestPlaySessionParams & InParams)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131746)

Комментарий исходника

```
Request a play session (Play in Editor, Play in New Process, Launcher) with the configured parameters. See FRequestPlaySessionParams for more details.
```

<a id="sym-1114107"></a>

## UEditorEngine::CancelRequestPlaySession

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1820 · prototype

```
void UEditorEngine::CancelRequestPlaySession()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131747)

Комментарий исходника

```
Cancel request to start a play session
```

<a id="sym-1114108"></a>

## UEditorEngine::SetPIEWorldsPaused

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1823 · prototype

```
bool UEditorEngine::SetPIEWorldsPaused(bool Paused)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131749)

Комментарий исходника

```
Pause or unpause all PIE worlds. Returns true if successful
```

<a id="sym-1114109"></a>

## UEditorEngine::RequestToggleBetweenPIEandSIE

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1826 · function

```
void UEditorEngine::RequestToggleBetweenPIEandSIE()
```

Выполняет присваивание bIsToggleBetweenPIEandSIEQueued из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1826–1826

```
1826 Записывает в bIsToggleBetweenPIEandSIEQueued значение true
```

<a id="sym-1114110"></a>

## UEditorEngine::PlaySessionPaused

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1829 · prototype

```
void UEditorEngine::PlaySessionPaused()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131750)

Комментарий исходника

```
Called when the debugger has paused the active PIE or SIE session
```

<a id="sym-1114111"></a>

## UEditorEngine::PlaySessionResumed

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1832 · prototype

```
void UEditorEngine::PlaySessionResumed()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131751)

Комментарий исходника

```
Called when the debugger has resumed the active PIE or SIE session
```

<a id="sym-1114112"></a>

## UEditorEngine::PlaySessionSingleStepped

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1835 · prototype

```
void UEditorEngine::PlaySessionSingleStepped()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131752)

Комментарий исходника

```
Called when the debugger has single-stepped the active PIE or SIE session
```

<a id="sym-1114113"></a>

## UEditorEngine::IsPlayingSessionInEditor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1838 · function

```
bool UEditorEngine::IsPlayingSessionInEditor() const
```

Возвращает результат PlayInEditorSessionInfo.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1838–1838

```
1838 Возвращает PlayInEditorSessionInfo.IsSet()
```

<a id="sym-1114114"></a>

## UEditorEngine::IsPlaySessionRequestQueued

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1840 · function

```
bool UEditorEngine::IsPlaySessionRequestQueued() const
```

Возвращает результат PlaySessionRequest.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1840–1840

```
1840 Возвращает PlaySessionRequest.IsSet()
```

<a id="sym-1114115"></a>

## UEditorEngine::IsPlaySessionInProgress

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1842 · function

```
bool UEditorEngine::IsPlaySessionInProgress() const
```

AST · строки 1842–1842

```
1842 Возвращает IsPlayingSessionInEditor() || IsPlaySessionRequestQueued()
```

<a id="sym-1114116"></a>

## UEditorEngine::IsSimulatingInEditor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1845 · function

```
bool UEditorEngine::IsSimulatingInEditor() const
```

AST · строки 1845–1845

```
1845 Возвращает PlayInEditorSessionInfo.IsSet() && PlayInEditorSessionInfo->OriginalRequestParams.WorldType == EPlaySessionWorldType::SimulateInEditor
```

<a id="sym-1114117"></a>

## UEditorEngine::IsSimulateInEditorQueued

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1847 · function

```
bool UEditorEngine::IsSimulateInEditorQueued() const
```

AST · строки 1847–1847

```
1847 Возвращает PlaySessionRequest.IsSet() && PlaySessionRequest->WorldType == EPlaySessionWorldType::SimulateInEditor
```

<a id="sym-1114118"></a>

## UEditorEngine::IsSimulateInEditorInProgress

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1849 · function

```
bool UEditorEngine::IsSimulateInEditorInProgress() const
```

AST · строки 1849–1849

```
1849 Возвращает IsSimulatingInEditor() || IsSimulateInEditorQueued()
```

<a id="sym-1114119"></a>

## UEditorEngine::GetPlaySessionRequest

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1852 · function

```
const TOptional<FRequestPlaySessionParams> UEditorEngine::GetPlaySessionRequest() const
```

AST · строки 1852–1852

```
1852 Возвращает PlaySessionRequest
```

<a id="sym-1114120"></a>

## UEditorEngine::GetPlayInEditorSessionInfo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1855 · function

```
const TOptional<FPlayInEditorSessionInfo> UEditorEngine::GetPlayInEditorSessionInfo() const
```

AST · строки 1855–1855

```
1855 Возвращает PlayInEditorSessionInfo
```

<a id="sym-1114121"></a>

## UEditorEngine::IsVRPreviewActive

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1858 · function

```
bool UEditorEngine::IsVRPreviewActive() const
```

AST · строки 1858–1862

```
1860 Возвращает (PlaySessionRequest.IsSet() && PlaySessionRequest->SessionPreviewTypeOverride == EPlaySessionPreviewType::VRPreview) || (PlayInEditorSessionInfo.IsSet() && PlayInEditorSessionInfo->OriginalRequestParams.SessionPreviewTypeOverride == EPlaySessionPreviewType::VRPreview)
```

<a id="sym-1114122"></a>

## UEditorEngine::ProcessDebuggerCommands

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1865 · prototype

```
bool UEditorEngine::ProcessDebuggerCommands(const FKey InKey,const FModifierKeysState ModifierKeyState,EInputEvent EventType)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131753)

Комментарий исходника

```
Called when game client received input key
```

<a id="sym-1114123"></a>

## UEditorEngine::StartQueuedPlaySessionRequest

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1868 · prototype

```
void UEditorEngine::StartQueuedPlaySessionRequest()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131754)

Комментарий исходника

```
Kicks off a "Request Play Session" request if there is one set. This should not be called mid-transaction.
```

<a id="sym-1114124"></a>

## UEditorEngine::RequestEndPlayMap

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1874 · prototype

```
void UEditorEngine::RequestEndPlayMap()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131761)

Комментарий исходника

```
Request that the current PIE/SIE session should end.  
This should be used to end the game if its not safe to directly call EndPlayMap in your stack frame
```

<a id="sym-1114125"></a>

## UEditorEngine::ShouldEndPlayMap

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1879 · function

```
bool UEditorEngine::ShouldEndPlayMap() const
```

AST · строки 1879–1879

```
1879 Возвращает bRequestEndPlayMapQueued
```

<a id="sym-1114126"></a>

## UEditorEngine::RequestLateJoin

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1885 · prototype

```
void UEditorEngine::RequestLateJoin()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131775)

Комментарий исходника

```
Request to create a new PIE window and join the currently running PIE session.
Deferred until the next tick.
```

<a id="sym-1114127"></a>

## UEditorEngine::BuildPlayWorldURL

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1895 · prototype

```
FString UEditorEngine::BuildPlayWorldURL(const TCHAR * MapName,bool bSpectatorMode=false,FString AdditionalURLOptions=FString ())
```

[Разбор связанной реализации](symbols-1132.md#sym-1131762)

Комментарий исходника

```
Builds a URL for game spawned by the editor (not including map name!). 
@param	MapName			The name of the map to put into the URL
@param	bSpecatorMode	If true, the player starts in spectator mode
@param   AdditionalURLOptions	Additional URL Options to append (e.g, ?OptionX?OptionY). This is in addition to InEditorGameURLOptions.

@return	The URL for the game
```

<a id="sym-1114128"></a>

## UEditorEngine::EndPlayMap

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1900 · prototype

```
void UEditorEngine::EndPlayMap()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131741)

Комментарий исходника

```
Kills the Play From Here session
```

<a id="sym-1114129"></a>

## UEditorEngine::TeardownPlaySession

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1905 · prototype

```
void UEditorEngine::TeardownPlaySession(FWorldContext & PieWorldContext)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131744)

Комментарий исходника

```
Destroy the current play session and perform miscellaneous cleanup
```

<a id="sym-1114130"></a>

## UEditorEngine::EndPlayOnLocalPc

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1911 · prototype

```
void UEditorEngine::EndPlayOnLocalPc()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131756)

Комментарий исходника

```
Ends the current play on local pc session.
@todo gmp: temp hack for Rocket demo
```

<a id="sym-1114131"></a>

## UEditorEngine::SetViewportsRealtimeOverride

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1920 · prototype

```
void UEditorEngine::SetViewportsRealtimeOverride(bool bShouldBeRealtime,FText SystemDisplayName)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125275)

Комментарий исходника

```
Overrides the realtime state all viewports until RemoveViewportsRealtimeOverride is called.
The state of this override is not preserved between editor sessions. 

@param bShouldBeRealtime	If true, this viewport will be realtime, if false this viewport will not be realtime
@param SystemDisplayName	This display name of whatever system is overriding realtime. This name is displayed to users in the viewport options menu
```

<a id="sym-1114132"></a>

## UEditorEngine::RemoveViewportsRealtimeOverride

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1925 · prototype

```
void UEditorEngine::RemoveViewportsRealtimeOverride(FText SystemDisplayName)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125276)

Комментарий исходника

```
Removes the current realtime override.  If there was another realtime override set it will restore that override
```

<a id="sym-1114133"></a>

## UEditorEngine::IsAnyViewportRealtime

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1930 · prototype

```
bool UEditorEngine::IsAnyViewportRealtime()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125277)

Комментарий исходника

```
Checks to see if any viewport is set to update in realtime.
```

<a id="sym-1114134"></a>

## UEditorEngine::GetScratchRenderTarget

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1936 · prototype

```
UTextureRenderTarget2D * UEditorEngine::GetScratchRenderTarget(const uint32 MinSize)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125194)

Комментарий исходника

```
Returns pointer to a temporary render target.
If it has not already been created, does so here.
```

<a id="sym-1114135"></a>

## UEditorEngine::GetTimerManager

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1941 · function

```
TSharedRef<class FTimerManager> UEditorEngine::GetTimerManager()
```

Возвращает результат TimerManager.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1941–1941

```
1941 Возвращает TimerManager.ToSharedRef()
```

<a id="sym-1114136"></a>

## UEditorEngine::IsTimerManagerValid

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1946 · function

```
bool UEditorEngine::IsTimerManagerValid()
```

Возвращает результат TimerManager.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1946–1946

```
1946 Возвращает TimerManager.IsValid()
```

<a id="sym-1114137"></a>

## UEditorEngine::GetEditorWorldExtensionsManager

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1951 · function

```
UEditorWorldExtensionManager * UEditorEngine::GetEditorWorldExtensionsManager()
```

AST · строки 1951–1951

```
1951 Возвращает EditorWorldExtensionsManager
```

<a id="sym-1114138"></a>

## UEditorEngine::CloseEditor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1958 · function

```
void UEditorEngine::CloseEditor()
```

AST · строки 1958–1958

```
1958 Пустое тело функции.
```

<a id="sym-1114139"></a>

## UEditorEngine::GetPackageList

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1959 · function

```
void UEditorEngine::GetPackageList(TArray<UPackage * > * InPackages,UClass * InClass)
```

AST · строки 1959–1959

```
1959 Пустое тело функции.
```

<a id="sym-1114140"></a>

## UEditorEngine::GetSelectedActorCount

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1964 · prototype

```
int32 UEditorEngine::GetSelectedActorCount() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125123)

Комментарий исходника

```
Returns the number of currently selected actors.
```

<a id="sym-1114141"></a>

## UEditorEngine::GetSelectedActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1969 · prototype

```
class:USelection * UEditorEngine::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125124)

Комментарий исходника

```
Returns the set of selected actors.
```

<a id="sym-1114142"></a>

## UEditorEngine::IsWorldSettingsSelected

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1972 · prototype

```
bool UEditorEngine::IsWorldSettingsSelected()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125125)

Комментарий исходника

```
Returns True is a world info Actor is selected
```

<a id="sym-1114143"></a>

## UEditorEngine::GetContentBrowserSelectionClasses

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1975 · prototype

```
void UEditorEngine::GetContentBrowserSelectionClasses(TArray<UClass * > & Selection) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125132)

Комментарий исходника

```
Function to return unique list of the classes of the assets currently selected in content browser (loaded/not loaded)
```

<a id="sym-1114144"></a>

## UEditorEngine::GetContentBrowserSelections

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1978 · prototype

```
void UEditorEngine::GetContentBrowserSelections(TArray<FAssetData> & Selections) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125133)

Комментарий исходника

```
Function to return list of assets currently selected in the content browser
```

<a id="sym-1114145"></a>

## UEditorEngine::GetSelectedActorIterator

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1983 · prototype

```
class:FSelectionIterator UEditorEngine::GetSelectedActorIterator() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125126)

Комментарий исходника

```
Returns an FSelectionIterator that iterates over the set of selected actors.
```

<a id="sym-1114146"></a>

## UEditorEngine::GetSelectedComponentIterator

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1988 · prototype

```
class:FSelectionIterator UEditorEngine::GetSelectedComponentIterator() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125128)

Комментарий исходника

```
Returns an FSelectionIterator that iterates over the set of selected components.
```

<a id="sym-1114147"></a>

## UEditorEngine::GetSelectedEditableComponentIterator

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1990 · prototype

```
class:FSelectedEditableComponentIterator UEditorEngine::GetSelectedEditableComponentIterator() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125129)

<a id="sym-1114148"></a>

## UEditorEngine::GetSelectedComponentCount

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1995 · prototype

```
int32 UEditorEngine::GetSelectedComponentCount() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125127)

Комментарий исходника

```
Returns the number of currently selected components.
```

<a id="sym-1114149"></a>

## UEditorEngine::GetSelectedComponents

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2000 · prototype

```
class:USelection * UEditorEngine::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125130)

Комментарий исходника

```
@return the set of selected components.
```

<a id="sym-1114150"></a>

## UEditorEngine::GetSelectedObjects

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2005 · prototype

```
class:USelection * UEditorEngine::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125131)

Комментарий исходника

```
@return the set of selected non-actor objects.
```

<a id="sym-1114151"></a>

## UEditorEngine::GetSelectedSet

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2010 · prototype

```
class:USelection * UEditorEngine::GetSelectedSet(const UClass * Class) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125134)

Комментарий исходника

```
@return the appropriate selection set for the specified object class.
```

<a id="sym-1114152"></a>

## UEditorEngine::GetFirstSelectedClass

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2016 · prototype

```
const UClass * UEditorEngine::GetFirstSelectedClass(const UClass * const RequiredParentClass) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125135)

Комментарий исходника

```
@param	RequiredParentClass The parent class this type must implement, or null to accept anything
@return	The first selected class (either a UClass type itself, or the UClass generated by a blueprint), or null if there are no class or blueprint types selected
```

<a id="sym-1114153"></a>

## UEditorEngine::GetSelectionStateOfLevel

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2021 · prototype

```
void UEditorEngine::GetSelectionStateOfLevel(FSelectionStateOfLevel & OutSelectionStateOfLevel) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125136)

Комментарий исходника

```
Get the selection state of the current level (its actors and components) so that it might be restored later.
```

<a id="sym-1114154"></a>

## UEditorEngine::SetSelectionStateOfLevel

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2026 · prototype

```
void UEditorEngine::SetSelectionStateOfLevel(const FSelectionStateOfLevel & InSelectionStateOfLevel)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125137)

Комментарий исходника

```
Restore the selection state of the current level (its actors and components) from a previous state.
```

<a id="sym-1114155"></a>

## UEditorEngine::ResetAllSelectionSets

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2032 · prototype

```
void UEditorEngine::ResetAllSelectionSets()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125138)

Комментарий исходника

```
Reset All Selection Sets (i.e. objects, actors, components)
@note each set is independent and a selected actor might not be in the object selection set.
```

<a id="sym-1114156"></a>

## UEditorEngine::NewMap

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2041 · prototype

```
UWorld * UEditorEngine::NewMap(bool bIsPartitionedWorld=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125838)

Комментарий исходника

```
Clears out the current map, if any, and creates a new blank map.

@param   bIsPartitionedWorld	If true, new map is partitioned.

@return	Pointer to the map that was created.
```

<a id="sym-1114157"></a>

## UEditorEngine::ExportMap

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2049 · prototype

```
void UEditorEngine::ExportMap(UWorld * InWorld,const TCHAR * InFilename,bool bExportSelectedActorsOnly)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125844)

Комментарий исходника

```
Exports the current map to the specified filename.

@param	InFilename					Filename to export the map to.
@param	bExportSelectedActorsOnly	If true, export only the selected actors.
```

<a id="sym-1114158"></a>

## UEditorEngine::GetFoliageTypesInWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2057 · prototype

```
TArray<UFoliageType * > UEditorEngine::GetFoliageTypesInWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125850)

Комментарий исходника

```
Returns list of all foliage types used in the world

@param	InWorld	 The target world.
@return	List of all foliage types used in the world
```

<a id="sym-1114159"></a>

## UEditorEngine::CanCopySelectedActorsToClipboard

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2066 · prototype

```
bool UEditorEngine::CanCopySelectedActorsToClipboard(UWorld * InWorld,FCopySelectedInfo * OutCopySelected=NULL)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125852)

Комментарий исходника

```
Checks to see whether it's possible to perform a copy operation on the selected actors.

@param InWorld		World to get the selected actors from
@param OutCopySelected	Can be NULL, copies the internal results of the copy check to this struct
@return			true if it's possible to do a copy operation based on the selection
```

<a id="sym-1114160"></a>

## UEditorEngine::CopySelectedActorsToClipboard

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2078 · prototype

```
void UEditorEngine::CopySelectedActorsToClipboard(UWorld * InWorld,const bool bShouldCut,const bool bIsMove=false,bool bWarnAboutReferences=true,FString * DestinationData=nullptr)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125853)

Комментарий исходника

```
Copies selected actors to the clipboard.  Supports copying actors from multiple levels.
NOTE: Doesn't support copying prefab instance actors!

@param InWorld				World to get the selected actors from
@param bShouldCut			If true, deletes the selected actors after copying them to the clipboard
@param bIsMove				If true, this cut is part of a move and the actors will be immediately pasted
@param bWarnAboutReferences	Whether or not to show a modal warning about referenced actors that may no longer function after being moved
@param DestinationData		Data that was copied to clipboard
```

<a id="sym-1114161"></a>

## UEditorEngine::CanPasteSelectedActorsFromClipboard

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2086 · prototype

```
bool UEditorEngine::CanPasteSelectedActorsFromClipboard(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125854)

Комментарий исходника

```
Checks to see whether it's possible to perform a paste operation.

@param InWorld		World to paste into
@return				true if it's possible to do a Paste operation
```

<a id="sym-1114162"></a>

## UEditorEngine::PasteSelectedActorsFromClipboard

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2095 · prototype

```
void UEditorEngine::PasteSelectedActorsFromClipboard(UWorld * InWorld,const FText & TransDescription,const EPasteTo PasteTo)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125855)

Комментарий исходника

```
Pastes selected actors from the clipboard.
NOTE: Doesn't support pasting prefab instance actors!

@param InWorld		World to get the selected actors from
@param PasteTo		Where to paste the content too
```

<a id="sym-1114163"></a>

## UEditorEngine::SetPropertyColorationTarget

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2106 · prototype

```
void UEditorEngine::SetPropertyColorationTarget(UWorld * InWorld,const FString & PropertyValue,class FProperty * Property,class UClass * CommonBaseClass,TSharedRef<FEditPropertyChain> * PropertyChain,bool bSelectActors=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125857)

Комментарий исходника

```
Sets property value and property chain to be used for property-based coloration.

@param	PropertyValue		The property value to color.
@param	Property			The property to color.
@param	CommonBaseClass		The class of object to color.
@param	PropertyChain		The chain of properties from member to lowest property.
@param	bSelectActors		Whether to also select the actors that match the PropertyValue or not
```

<a id="sym-1114164"></a>

## UEditorEngine::IsPropertyColorationModeActive

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2113 · prototype

```
bool UEditorEngine::IsPropertyColorationModeActive()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125859)

Комментарий исходника

```
Checks if the active viewport mode is property coloration mode.

@return	true if the active viewport mode is property coloration mode.
```

<a id="sym-1114165"></a>

## UEditorEngine::WarnAboutHiddenLevels

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2125 · prototype

```
bool UEditorEngine::WarnAboutHiddenLevels(UWorld * InWorld,bool bIncludePersistentLvl) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125195)

Комментарий исходника

```
Warns the user of any hidden levels, and prompts them with a Yes/No dialog
for whether they wish to continue with the operation.  No dialog is presented if all
levels are visible.  The return value is true if no levels are hidden or
the user selects "Yes", or false if the user selects "No".

@param	InWorld					World context
@param	bIncludePersistentLvl	If true, the persistent level will also be checked for visibility
@return							false if the user selects "No", true otherwise.
```

<a id="sym-1114166"></a>

## UEditorEngine::ApplyDeltaToActor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2127 · prototype

```
void UEditorEngine::ApplyDeltaToActor(AActor * InActor,bool bDelta,const FVector * InTranslation,const FRotator * InRotation,const FVector * InScaling,bool bAltDown=false,bool bShiftDown=false,bool bControlDown=false) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125196)

<a id="sym-1114167"></a>

## UEditorEngine::ApplyDeltaToComponent

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2129 · prototype

```
void UEditorEngine::ApplyDeltaToComponent(USceneComponent * InComponent,bool bDelta,const FVector * InTranslation,const FRotator * InRotation,const FVector * InScaling,const FVector & PivotLocation) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125197)

<a id="sym-1114168"></a>

## UEditorEngine::DisableDeltaModification

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2136 · function

```
void UEditorEngine::DisableDeltaModification(bool bDisable)
```

Выполняет присваивание bDisableDeltaModification из bDisable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2136–2136

```
2136 Записывает в bDisableDeltaModification значение bDisable
```

<a id="sym-1114169"></a>

## UEditorEngine::IsDeltaModificationEnabled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2141 · function

```
bool UEditorEngine::IsDeltaModificationEnabled() const
```

Возвращает результат применения оператора ! к bDisableDeltaModification.

AST · строки 2141–2141

```
2141 Возвращает !bDisableDeltaModification
```

<a id="sym-1114170"></a>

## UEditorEngine::Game_Map_Check

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2150 · function

```
bool UEditorEngine::Game_Map_Check(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar,bool bCheckDeprecatedOnly)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2150–2150

```
2150 Возвращает true
```

<a id="sym-1114171"></a>

## UEditorEngine::Game_Map_Check_Actor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2159 · function

```
bool UEditorEngine::Game_Map_Check_Actor(const TCHAR * Str,FOutputDevice & Ar,bool bCheckDeprecatedOnly,AActor * InActor)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2159–2159

```
2159 Возвращает true
```

<a id="sym-1114172"></a>

## UEditorEngine::AutoMergeStaticMeshes

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2164 · prototype

```
void UEditorEngine::AutoMergeStaticMeshes()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125938)

Комментарий исходника

```
Auto merge all staticmeshes that are able to be merged
```

<a id="sym-1114173"></a>

## UEditorEngine::ParseMapSectionIni

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2173 · prototype

```
void UEditorEngine::ParseMapSectionIni(const TCHAR * InCmdParams,TArray<FString> & OutMapList)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125200)

Комментарий исходника

```
Check the InCmdParams for "MAPINISECTION=<name of section>".
If found, fill in OutMapList with the proper map names.

@param	InCmdParams		The cmd line parameters for the application
@param	OutMapList		The list of maps from the ini section, empty if not found
```

<a id="sym-1114174"></a>

## UEditorEngine::LoadMapListFromIni

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2182 · prototype

```
void UEditorEngine::LoadMapListFromIni(const FString & InSectionName,TArray<FString> & OutMapList)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125201)

Комментарий исходника

```
Load the list of maps from the given section of the Editor.ini file
Supports sections contains other sections - but DOES NOT HANDLE CIRCULAR REFERENCES!!!

@param	InSectionName		The name of the section to load
@param	OutMapList			The list of maps from that section
```

<a id="sym-1114175"></a>

## UEditorEngine::PackageIsAMapFile

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2191 · prototype

```
bool UEditorEngine::PackageIsAMapFile(const TCHAR * PackageFilename,FText & OutNotMapReason)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125839)

Комментарий исходника

```
Check whether the specified package file is a map

@param	PackageFilename		The name of the package to check
@param	OutErrorMsg			if an errors occurs, this is the localized reason
@return	true if the package is not a map file
```

<a id="sym-1114176"></a>

## UEditorEngine::SyncBrowserToObjects

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2198 · prototype

```
void UEditorEngine::SyncBrowserToObjects(const TArray<UObject * > & InObjectsToSync,bool bFocusContentBrowser=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125202)

Комментарий исходника

```
Synchronizes the content or generic browser's selected objects to the collection specified.

@param	InObjectsToSync	the list of objects to sync to
```

<a id="sym-1114177"></a>

## UEditorEngine::SyncBrowserToObjects

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2199 · prototype

```
void UEditorEngine::SyncBrowserToObjects(const TArray<struct FAssetData> & InAssetsToSync,bool bFocusContentBrowser=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125203)

<a id="sym-1114178"></a>

## UEditorEngine::SyncBrowserToObject

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2206 · prototype

```
void UEditorEngine::SyncBrowserToObject(const UObject * InObjectToSync,bool bFocusContentBrowser=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125204)

Комментарий исходника

```
Synchronizes the content or generic browser's selected object to the one specified.

@param	InObjectToSync	the object to sync to
```

<a id="sym-1114179"></a>

## UEditorEngine::SyncBrowserToObject

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2207 · prototype

```
void UEditorEngine::SyncBrowserToObject(const struct FAssetData & InAssetToSync,bool bFocusContentBrowser=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125205)

<a id="sym-1114180"></a>

## UEditorEngine::SyncToContentBrowser

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2214 · prototype

```
void UEditorEngine::SyncToContentBrowser(bool bAllowOverrideMetadata=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125209)

Комментарий исходника

```
Syncs the selected actors objects to the content browser

@param bAllowOverrideMetadata If true, allows an asset to define "BrowseToAssetOverride" in its metadata to sync to an asset other than itself
```

<a id="sym-1114181"></a>

## UEditorEngine::SyncActorLevelsToContentBrowser

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2219 · prototype

```
void UEditorEngine::SyncActorLevelsToContentBrowser()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125211)

Комментарий исходника

```
Syncs the selected actors' levels to the content browser
```

<a id="sym-1114182"></a>

## UEditorEngine::CanSyncToContentBrowser

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2226 · prototype

```
bool UEditorEngine::CanSyncToContentBrowser()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125206)

Комментарий исходника

```
Checks if the slected objects contain something to browse to

@return true if any of the selected objects contains something that can be browsed to
```

<a id="sym-1114183"></a>

## UEditorEngine::CanSyncActorLevelsToContentBrowser

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2233 · prototype

```
bool UEditorEngine::CanSyncActorLevelsToContentBrowser()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125212)

Комментарий исходника

```
Checks if the selected objects have levels which can be browsed to

@return true if any of the selected objects contains something that can be browsed to
```

<a id="sym-1114184"></a>

## UEditorEngine::ToggleSelectedActorMovementLock

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2239 · prototype

```
void UEditorEngine::ToggleSelectedActorMovementLock()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125219)

Комментарий исходника

```
Toggles the movement lock on selected actors so they may or may not be moved with the transform widgets
```

<a id="sym-1114185"></a>

## UEditorEngine::HasLockedActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2245 · prototype

```
bool UEditorEngine::HasLockedActors()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125220)

Комментарий исходника

```
@return true if there are selected locked actors
```

<a id="sym-1114186"></a>

## UEditorEngine::ToggleSelectedItemMovementLock

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2251 · prototype

```
UE_EXPERIMENTAL (5.8,"This API is subject to change.")void UEditorEngine::ToggleSelectedItemMovementLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1114187"></a>

## UEditorEngine::HasSelectedMovementLockedItems

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2257 · prototype

```
UE_EXPERIMENTAL (5.8,"This API is subject to change.")bool UEditorEngine::HasSelectedMovementLockedItems()
```

Реализация для этой записи пока не установлена.

<a id="sym-1114188"></a>

## UEditorEngine::EditObject

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2264 · prototype

```
void UEditorEngine::EditObject(UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125226)

Комментарий исходника

```
Opens the objects specialized editor (Same as double clicking on the item in the content browser)

@param ObjectToEdit	The object to open the editor for
```

<a id="sym-1114189"></a>

## UEditorEngine::SelectLevelInLevelBrowser

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2271 · prototype

```
void UEditorEngine::SelectLevelInLevelBrowser(bool bDeselectOthers)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125227)

Комментарий исходника

```
Selects the currently selected actor(s) levels in the level browser

@param bDeselectOthers	Whether or not to deselect the current level selection first
```

<a id="sym-1114190"></a>

## UEditorEngine::DeselectLevelInLevelBrowser

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2276 · prototype

```
void UEditorEngine::DeselectLevelInLevelBrowser()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125228)

Комментарий исходника

```
Deselects the currently selected actor(s) levels in the level browser
```

<a id="sym-1114191"></a>

## UEditorEngine::SelectAllActorsWithClass

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2283 · prototype

```
void UEditorEngine::SelectAllActorsWithClass(bool bArchetype)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125229)

Комментарий исходника

```
Selects all actors with the same class as the current selection

@param bArchetype	true to only select actors of the same class AND same Archetype
```

<a id="sym-1114192"></a>

## UEditorEngine::FindSelectedActorsInLevelScript

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2288 · prototype

```
void UEditorEngine::FindSelectedActorsInLevelScript()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125230)

Комментарий исходника

```
Finds all references to the currently selected actors, and reports results in a find message log
```

<a id="sym-1114193"></a>

## UEditorEngine::AreAnySelectedActorsInLevelScript

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2291 · prototype

```
bool UEditorEngine::AreAnySelectedActorsInLevelScript()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125231)

Комментарий исходника

```
See if any selected actors are referenced in level script
```

<a id="sym-1114194"></a>

## UEditorEngine::IsPackageValidForAutoAdding

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2303 · prototype

```
bool UEditorEngine::IsPackageValidForAutoAdding(UPackage * InPackage,const FString & InFilename)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125240)

Комментарий исходника

```
Checks if a provided package is valid to be auto-added to a default changelist based on several
specifications (and if the user has elected to enable the feature). Only brand-new packages will be
allowed.

@param	InPackage	Package to consider the validity of auto-adding to a default source control changelist
@param	InFilename	Filename of the package after it will be saved (not necessarily the same as the filename of the first param in the event of a rename)

@return	true if the provided package is valid to be auto-added to a default source control changelist
```

<a id="sym-1114195"></a>

## UEditorEngine::IsPackageOKToSave

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2314 · prototype

```
bool UEditorEngine::IsPackageOKToSave(UPackage * InPackage,const FString & InFilename,FOutputDevice * Error)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125241)

Комментарий исходника

```
Checks if a provided package is valid to be saved. For startup packages, it asks user for confirmation.

@param	InPackage	Package to consider the validity of auto-adding to a default source control changelist
@param	InFilename	Filename of the package after it will be saved (not necessarily the same as the filename of the first param in the event of a rename)
@param	Error		Error output

@return	true if the provided package is valid to be saved
```

<a id="sym-1114196"></a>

## UEditorEngine::SavePackage

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2317 · prototype

```
bool UEditorEngine::SavePackage(UPackage * InOuter,UObject * InAsset,const TCHAR * Filename,const FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125256)

Комментарий исходника

```
The editor wrapper for UPackage::SavePackage. Auto-adds files to source control when necessary
```

<a id="sym-1114197"></a>

## UEditorEngine::Save

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2320 · prototype

```
FSavePackageResultStruct UEditorEngine::Save(UPackage * InOuter,UObject * InAsset,const TCHAR * Filename,const FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125252)

Комментарий исходника

```
The editor wrapper for UPackage::Save. Auto-adds files to source control when necessary
```

<a id="sym-1114198"></a>

## UEditorEngine::SaveAsync

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2328 · prototype

```
UE::Tasks::TTask<FSavePackageResultStruct> UEditorEngine::SaveAsync(UPackage * InOuter,UObject * InAsset,const TCHAR * Filename,const FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125253)

Комментарий исходника

```
An async editor wrapper for UPackage::SaveAsync. Auto-adds files to source control when necessary

 @note It is very important that any optional arguments passed via SaveArgs (i.e. ArchiveCookData, SavePackageContext) 
       stay valid for the entire duration of the task.
```

<a id="sym-1114199"></a>

## UEditorEngine::InitializePhysicsSceneForSaveIfNecessary

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2331 · prototype

```
bool UEditorEngine::InitializePhysicsSceneForSaveIfNecessary(UWorld * World,bool & bOutForceInitialized)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125248)

<a id="sym-1114200"></a>

## UEditorEngine::CleanupPhysicsSceneThatWasInitializedForSave

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2332 · prototype

```
void UEditorEngine::CleanupPhysicsSceneThatWasInitializedForSave(UWorld * World,bool bForceInitialized)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125249)

<a id="sym-1114201"></a>

## UEditorEngine::OnPreSaveWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2335 · prototype

```
void UEditorEngine::OnPreSaveWorld(UWorld * World,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125257)

Комментарий исходника

```
Invoked before a UWorld is saved to update editor systems
```

<a id="sym-1114202"></a>

## UEditorEngine::OnPostSaveWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2338 · prototype

```
void UEditorEngine::OnPostSaveWorld(UWorld * World,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125258)

Комментарий исходника

```
Invoked after a UWorld is saved to update editor systems
```

<a id="sym-1114203"></a>

## UEditorEngine::AddPackagesToDefaultChangelist

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2345 · prototype

```
void UEditorEngine::AddPackagesToDefaultChangelist(TArray<FString> & InPackageNames)
```

Комментарий исходника

```
Adds provided package to a default changelist

@param	PackageNames	Filenames of the packages after they will be saved (not necessarily the same as the filename of the first param in the event of a rename)
```

<a id="sym-1114204"></a>

## UEditorEngine::AddDeferredMarkForAddFiles

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2350 · prototype

```
void UEditorEngine::AddDeferredMarkForAddFiles(TArrayView<const FString> Files)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125242)

Комментарий исходника

```
Add the given file(s) to the deferred add list processed by RunDeferredMarkForAddFiles.
```

<a id="sym-1114205"></a>

## UEditorEngine::RunDeferredMarkForAddFiles

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2356 · prototype

```
void UEditorEngine::RunDeferredMarkForAddFiles(bool=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125243)

Комментарий исходника

```
Will run a batch mark for add source control operation for files recently saved if source control is enabled
@param	bool	Unused param to for the function to be used as a delegate when source control dialog is closed.
```

<a id="sym-1114206"></a>

## UEditorEngine::GetGridSize

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2361 · prototype

```
float UEditorEngine::GetGridSize() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124428)

Комментарий исходника

```
@return - returns the currently selected positional snap grid setting
```

<a id="sym-1114207"></a>

## UEditorEngine::IsGridSizePowerOfTwo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2366 · prototype

```
bool UEditorEngine::IsGridSizePowerOfTwo() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124429)

Комментарий исходника

```
@return - if the grid size is part of the 1,2,4,8,16,.. list or not
```

<a id="sym-1114208"></a>

## UEditorEngine::SetGridSize

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2373 · prototype

```
void UEditorEngine::SetGridSize(int32 InIndex)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124430)

Комментарий исходника

```
Sets the selected positional snap grid setting

@param InIndex - The index of the selected grid setting
```

<a id="sym-1114209"></a>

## UEditorEngine::GridSizeIncrement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2378 · prototype

```
void UEditorEngine::GridSizeIncrement()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124431)

Комментарий исходника

```
Increase the positional snap grid setting (will not increase passed the maximum value)
```

<a id="sym-1114210"></a>

## UEditorEngine::GridSizeDecrement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2383 · prototype

```
void UEditorEngine::GridSizeDecrement()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124432)

Комментарий исходника

```
Decreased the positional snap grid setting (will not decrease passed the minimum value)
```

<a id="sym-1114211"></a>

## UEditorEngine::ToggleAllowConstrainedAspectRatioInPreview

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2388 · prototype

```
void UEditorEngine::ToggleAllowConstrainedAspectRatioInPreview()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124433)

Комментарий исходника

```
Toggle on/off the ability of the Editor Viewport to apply a Constrained Aspect Ratio in the preview.
```

<a id="sym-1114212"></a>

## UEditorEngine::GetAllowConstrainedAspectRatioInPreview

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2393 · prototype

```
bool UEditorEngine::GetAllowConstrainedAspectRatioInPreview()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124434)

Комментарий исходника

```
@return  returns if the Editor allows Constrained Aspect Ratio in the preview
```

<a id="sym-1114213"></a>

## UEditorEngine::ToggleFlipConstrainedAspectRatioInPreview

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2398 · prototype

```
void UEditorEngine::ToggleFlipConstrainedAspectRatioInPreview()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124435)

Комментарий исходника

```
Toggle on/off the Editor Flip of the Constrained Aspect Ratio in the preview.
```

<a id="sym-1114214"></a>

## UEditorEngine::GetFlipConstrainedAspectRatioInPreview

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2403 · prototype

```
bool UEditorEngine::GetFlipConstrainedAspectRatioInPreview()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124436)

Комментарий исходника

```
@return  returns if the Editor Flips the Constrained Aspect Ratio in the preview
```

<a id="sym-1114215"></a>

## UEditorEngine::GetCurrentPositionGridArray

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2408 · prototype

```
const TArray<float> & UEditorEngine::GetCurrentPositionGridArray() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124437)

Комментарий исходника

```
Accesses the array of snap grid position options
```

<a id="sym-1114216"></a>

## UEditorEngine::GetRotGridSize

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2413 · prototype

```
FRotator UEditorEngine::GetRotGridSize()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124439)

Комментарий исходника

```
@return - returns the currently selected rotational snap grid setting
```

<a id="sym-1114217"></a>

## UEditorEngine::SetRotGridSize

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2421 · prototype

```
void UEditorEngine::SetRotGridSize(int32 InIndex,enum ERotationGridMode InGridMode)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124440)

Комментарий исходника

```
Sets the selected Rotational snap grid setting

@param InIndex - The index of the selected grid setting
@param InGridMode - Selects which set of grid settings to use
```

<a id="sym-1114218"></a>

## UEditorEngine::RotGridSizeIncrement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2426 · prototype

```
void UEditorEngine::RotGridSizeIncrement()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124441)

Комментарий исходника

```
Increase the rotational snap grid setting (will not increase passed the maximum value)
```

<a id="sym-1114219"></a>

## UEditorEngine::RotGridSizeDecrement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2431 · prototype

```
void UEditorEngine::RotGridSizeDecrement()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124442)

Комментарий исходника

```
Decreased the rotational snap grid setting (will not decrease passed the minimum value)
```

<a id="sym-1114220"></a>

## UEditorEngine::GetCurrentRotationGridArray

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2436 · prototype

```
const TArray<float> & UEditorEngine::GetCurrentRotationGridArray() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124443)

Комментарий исходника

```
Accesses the array of snap grid rotation options
```

<a id="sym-1114221"></a>

## UEditorEngine::GetScaleGridSize

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2438 · prototype

```
float UEditorEngine::GetScaleGridSize()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124444)

<a id="sym-1114222"></a>

## UEditorEngine::SetScaleGridSize

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2439 · prototype

```
void UEditorEngine::SetScaleGridSize(int32 InIndex)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124445)

<a id="sym-1114223"></a>

## UEditorEngine::GetGridInterval

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2441 · prototype

```
float UEditorEngine::GetGridInterval()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124446)

<a id="sym-1114224"></a>

## UEditorEngine::GetGridLocationOffset

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2446 · prototype

```
FVector UEditorEngine::GetGridLocationOffset(bool bUniformOffset) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124447)

Комментарий исходника

```
Get the location offset applied by the grid based on the grid size and active viewport.
```

<a id="sym-1114225"></a>

## UEditorEngine::GetCurrentIntervalGridArray

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2451 · prototype

```
const TArray<float> & UEditorEngine::GetCurrentIntervalGridArray() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124438)

Комментарий исходника

```
Access the array of grid interval options
```

<a id="sym-1114226"></a>

## UEditorEngine::ConvertSelectedBrushesToVolumes

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2459 · prototype

```
void UEditorEngine::ConvertSelectedBrushesToVolumes(UClass * VolumeClass)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125232)

Комментарий исходника

```
Function to convert selected brushes into volumes of the provided class.

@param	VolumeClass	Class of volume that selected brushes should be converted into
```

<a id="sym-1114227"></a>

## UEditorEngine::ConvertActorsFromClass

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2468 · prototype

```
void UEditorEngine::ConvertActorsFromClass(UClass * FromClass,UClass * ToClass)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125233)

Комментарий исходника

```
Called to convert actors of one class type to another

@param FromClass The class converting from
@param ToClass	The class converting to
```

<a id="sym-1114228"></a>

## UEditorEngine::BuildReflectionCaptures

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2473 · prototype

```
void UEditorEngine::BuildReflectionCaptures(UWorld * World=GWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125234)

Комментарий исходника

```
Update any outstanding reflection captures
```

<a id="sym-1114229"></a>

## UEditorEngine::EditorAddModalWindow

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2479 · prototype

```
void UEditorEngine::EditorAddModalWindow(TSharedRef<SWindow> InModalWindow) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125235)

Комментарий исходника

```
Convenience method for adding a Slate modal window that is parented to the main frame (if it exists)
This function does not return until the modal window is closed.
```

<a id="sym-1114230"></a>

## UEditorEngine::FindBrushBuilder

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2487 · prototype

```
UBrushBuilder * UEditorEngine::FindBrushBuilder(UClass * BrushBuilderClass)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125236)

Комментарий исходника

```
Finds a brush builder of the provided class.  If it doesnt exist one will be created

@param BrushBuilderClass	The class to get the builder brush from
@return The found or created brush builder
```

<a id="sym-1114231"></a>

## UEditorEngine::ParentActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2498 · prototype

```
void UEditorEngine::ParentActors(AActor * ParentActor,AActor * ChildActor,const FName SocketName,USceneComponent * Component=NULL)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125237)

Комментарий исходника

```
Parents one actor to another
Check the validity of this call with CanParentActors().

@param ParentActor	Actor to parent the child to
@param ChildActor	Actor being parented
@param SocketName	An optional socket name to attach to in the parent (use NAME_None when there is no socket)
@param Component		Actual Component included in the ParentActor which is a usually blueprint actor
```

<a id="sym-1114232"></a>

## UEditorEngine::DetachSelectedActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2505 · prototype

```
bool UEditorEngine::DetachSelectedActors()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125238)

Комментарий исходника

```
Detaches selected actors from there parents

@return				true if a detachment occurred
```

<a id="sym-1114233"></a>

## UEditorEngine::CanParentActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2515 · prototype

```
bool UEditorEngine::CanParentActors(const AActor * ParentActor,const AActor * ChildActor,FText * ReasonText=NULL)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125239)

Комментарий исходника

```
Checks the validity of parenting one actor to another

@param ParentActor	Actor to parent the child to
@param ChildActor	Actor being parented
@param ReasonText	Optional text to receive a description of why the function returned false.
@return				true if the parenting action is valid and will succeed, false if invalid.
```

<a id="sym-1114234"></a>

## UEditorEngine::RebuildStaticNavigableGeometry

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2520 · prototype

```
void UEditorEngine::RebuildStaticNavigableGeometry(ULevel * Level)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125419)

Комментарий исходника

```
turns all navigable static geometry of ULevel into polygon soup stored in passed Level (ULevel::StaticNavigableGeometry)
```

<a id="sym-1114235"></a>

## UEditorEngine::GetAssetsToSyncToContentBrowser

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2527 · prototype

```
void UEditorEngine::GetAssetsToSyncToContentBrowser(TArray<FAssetData> & Assets,bool bAllowBrowseToAssetOverride=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125207)

Комментарий исходника

```
Gets all assets which can be synced to in content browser for current selection

@param Assets	Array to be filled with assets which can be browsed to
@param bAllowOverrideMetadata If true, allows an asset to define "BrowseToAssetOverride" in its metadata to sync to an asset other than itself
```

<a id="sym-1114236"></a>

## UEditorEngine::GetLevelsToSyncToContentBrowser

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2534 · prototype

```
void UEditorEngine::GetLevelsToSyncToContentBrowser(TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125210)

Комментарий исходника

```
Gets all levels which can be synced to in content browser for current selection

@param Objects	Array to be filled with ULevel objects
```

<a id="sym-1114237"></a>

## UEditorEngine::GetReferencedAssetsForEditorSelection

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2542 · prototype

```
void UEditorEngine::GetReferencedAssetsForEditorSelection(TArray<UObject * > & Objects,const bool bIgnoreOtherAssetsIfBPReferenced=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125213)

Комментарий исходника

```
Queries for a list of assets that are referenced by the current editor selection (actors, surfaces, etc.)

@param	Objects								Array to be filled with asset objects referenced by the current editor selection
@param	bIgnoreOtherAssetsIfBPReferenced	If true, and a selected actor has a Blueprint asset, only that will be returned.
```

<a id="sym-1114238"></a>

## UEditorEngine::GetSoftReferencedAssetsForEditorSelection

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2549 · prototype

```
void UEditorEngine::GetSoftReferencedAssetsForEditorSelection(TArray<FSoftObjectPath> & SoftObjects)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125215)

Комментарий исходника

```
Queries for a list of assets that are soft referenced by the current editor selection (actors, surfaces, etc.)

@param	SoftObjects							Array to be filled with asset objects referenced soft by the current editor selection
```

<a id="sym-1114239"></a>

## UEditorEngine::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2552 · prototype

```
UEditorEngine::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IAssetReferenceFilter>,FOnMakeAssetReferenceFilter,const FAssetReferenceFilterContext &)
```

Явное объявление · строки 2552–2552

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IAssetReferenceFilter>,FOnMakeAssetReferenceFilter,const FAssetReferenceFilterContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1114240"></a>

## UEditorEngine::OnMakeAssetReferenceFilter

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2553 · function

```
FOnMakeAssetReferenceFilter & UEditorEngine::OnMakeAssetReferenceFilter()
```

Границы Ctags · строки 2553–2553

```
2553 Возвращает OnMakeAssetReferenceFilterDelegate
```

<a id="sym-1114241"></a>

## UEditorEngine::MakeAssetReferenceFilter

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2554 · function

```
TSharedPtr<IAssetReferenceFilter> UEditorEngine::MakeAssetReferenceFilter(const FAssetReferenceFilterContext & Context)
```

AST · строки 2554–2554

```
2554 Возвращает OnMakeAssetReferenceFilterDelegate.IsBound() ? OnMakeAssetReferenceFilterDelegate.Execute(Context) : nullptr
```

<a id="sym-1114242"></a>

## UEditorEngine::DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2557 · prototype

```
UEditorEngine::DECLARE_DELEGATE_RetVal(TSharedPtr<IAssetReferenceFixer>,FOnMakeAssetReferenceFixer)
```

Явное объявление · строки 2557–2557

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IAssetReferenceFixer>,FOnMakeAssetReferenceFixer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1114243"></a>

## UEditorEngine::OnMakeAssetReferenceFixer

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2558 · function

```
FOnMakeAssetReferenceFixer & UEditorEngine::OnMakeAssetReferenceFixer()
```

Границы Ctags · строки 2558–2558

```
2558 Возвращает OnMakeAssetReferenceFixerDelegate
```

<a id="sym-1114244"></a>

## UEditorEngine::MakeAssetReferenceFixer

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2559 · function

```
TSharedPtr<IAssetReferenceFixer> UEditorEngine::MakeAssetReferenceFixer()
```

AST · строки 2559–2559

```
2559 Возвращает OnMakeAssetReferenceFixerDelegate.IsBound() ? OnMakeAssetReferenceFixerDelegate.Execute() : nullptr
```

<a id="sym-1114245"></a>

## UEditorEngine::DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2561 · prototype

```
UEditorEngine::DECLARE_DELEGATE_RetVal(ULevelEditorDragDropHandler *,FOnCreateLevelEditorDragDropHandler)
```

Явное объявление · строки 2561–2561

```
Объявляет одноадресный делегат. Аргументы объявления — (ULevelEditorDragDropHandler *,FOnCreateLevelEditorDragDropHandler). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1114246"></a>

## UEditorEngine::OnCreateLevelEditorDragDropHandler

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2562 · function

```
FOnCreateLevelEditorDragDropHandler & UEditorEngine::OnCreateLevelEditorDragDropHandler()
```

Границы Ctags · строки 2562–2562

```
2562 Возвращает OnCreateLevelEditorDragDropHandlerDelegate
```

<a id="sym-1114247"></a>

## UEditorEngine::GetLevelEditorDragDropHandler

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2563 · prototype

```
ULevelEditorDragDropHandler * UEditorEngine::GetLevelEditorDragDropHandler() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125345)

<a id="sym-1114248"></a>

## UEditorEngine::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2565 · prototype

```
UEditorEngine::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFilterCopiedActors,TArray<AActor * > &)
```

Явное объявление · строки 2565–2565

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFilterCopiedActors,TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1114249"></a>

## UEditorEngine::OnFilterCopiedActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2566 · function

```
UE_INTERNAL FOnFilterCopiedActors & UEditorEngine::OnFilterCopiedActors()
```

Границы Ctags · строки 2566–2566

```
2566 Возвращает OnFilterCopiedActorsDelegate
```

<a id="sym-1114250"></a>

## UEditorEngine::OnFilterCopiedActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2567 · function

```
UE_INTERNAL const FOnFilterCopiedActors & UEditorEngine::OnFilterCopiedActors() const
```

Границы Ctags · строки 2567–2567

```
2567 Возвращает OnFilterCopiedActorsDelegate
```

<a id="sym-1114251"></a>

## UEditorEngine::GetProjectExternalContentInterface

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2573 · prototype

```
IProjectExternalContentInterface * UEditorEngine::GetProjectExternalContentInterface()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125348)

Комментарий исходника

```
Gets the interface to manage project references to external content
@note the returned pointer cannot be null
```

<a id="sym-1114252"></a>

## UEditorEngine::DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2576 · prototype

```
UEditorEngine::DECLARE_DELEGATE_RetVal(IProjectExternalContentInterface *,FProjectExternalContentInterfaceGetter)
```

Явное объявление · строки 2576–2576

```
Объявляет одноадресный делегат. Аргументы объявления — (IProjectExternalContentInterface *,FProjectExternalContentInterfaceGetter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1114253"></a>

## UEditorEngine::GetEditorWorldContext

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2597 · prototype

```
FWorldContext & UEditorEngine::GetEditorWorldContext(bool bEnsureIsGWorld=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125307)

Комментарий исходника

```
Returns the WorldContext for the editor world. For now, there will always be exactly 1 of these in the editor. 

@param	bEnsureIsGWorld		Temporarily allow callers to validate that this maps to GWorld to help track down any conversion bugs
```

<a id="sym-1114254"></a>

## UEditorEngine::GetPIEWorldContext

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2603 · prototype

```
FWorldContext * UEditorEngine::GetPIEWorldContext(int32 WorldPIEInstance=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125308)

Комментарий исходника

```
Returns the WorldContext for the PIE world, by default will get the first one which will be the server or simulate instance.
You need to iterate the context list if you want all the pie world contexts.
```

<a id="sym-1114255"></a>

## UEditorEngine::IsSettingUpPlayWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2609 · function

```
bool UEditorEngine::IsSettingUpPlayWorld() const
```

AST · строки 2609–2609

```
2609 Возвращает EditorWorld != NULL && PlayWorld == NULL
```

<a id="sym-1114256"></a>

## UEditorEngine::GetActiveViewport

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2616 · prototype

```
FViewport * UEditorEngine::GetActiveViewport()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131783)

Комментарий исходника

```
Retrieves the active viewport from the editor.

@return		The currently active viewport.
```

<a id="sym-1114257"></a>

## UEditorEngine::GetPIEViewport

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2623 · prototype

```
FViewport * UEditorEngine::GetPIEViewport()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131784)

Комментарий исходника

```
Retrieves the PIE viewport from the editor.

@return		The PIE viewport. NULL if there is no PIE viewport active.
```

<a id="sym-1114258"></a>

## UEditorEngine::CheckForPlayerStart

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2630 · prototype

```
APlayerStart * UEditorEngine::CheckForPlayerStart()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125259)

Комментарий исходника

```
Checks for any player starts and returns the first one found.

@return		The first player start location found.
```

<a id="sym-1114259"></a>

## UEditorEngine::CloseEntryPopupWindow

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2633 · prototype

```
void UEditorEngine::CloseEntryPopupWindow()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125260)

Комментарий исходника

```
Closes the popup created for GenericTextEntryModal or GenericTextEntryModeless
```

<a id="sym-1114260"></a>

## UEditorEngine::CreateNewMapForEditing

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2638 · prototype

```
void UEditorEngine::CreateNewMapForEditing(bool bPromptUserToSave=true,bool bIsPartitionedWorld=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125837)

Комментарий исходника

```
Prompts the user to save the current map if necessary, then creates a new (blank) map.
```

<a id="sym-1114261"></a>

## UEditorEngine::ShouldAbortBecauseOfPIEWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2645 · prototype

```
bool UEditorEngine::ShouldAbortBecauseOfPIEWorld()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125835)

Комментарий исходника

```
If a PIE world exists, give the user the option to terminate it.

@return				true if a PIE session exists and the user refused to end it, false otherwise.
```

<a id="sym-1114262"></a>

## UEditorEngine::ShouldAbortBecauseOfUnsavedWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2652 · prototype

```
bool UEditorEngine::ShouldAbortBecauseOfUnsavedWorld()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125836)

Комментарий исходника

```
If an unsaved world exists that would be lost in a map transition, give the user the option to cancel a map load.

@return				true if an unsaved world exists and the user refused to continue, false otherwise.
```

<a id="sym-1114263"></a>

## UEditorEngine::GetFriendlyName

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2663 · prototype

```
FString UEditorEngine::GetFriendlyName(const FProperty * Property,UStruct * OwnerStruct=NULL)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125264)

Комментарий исходника

```
Gets the user-friendly, localized (if exists) name of a property

@param	Property	the property we want to try to et the friendly name of	
@param	OwnerStruct	if specified, uses this class's loc file instead of the property's owner class
					useful for overriding the friendly name given a property inherited from a parent class.

@return	the friendly name for the property.  localized first, then metadata, then the property's name.
```

<a id="sym-1114264"></a>

## UEditorEngine::RegisterForUndo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2669 · prototype

```
void UEditorEngine::RegisterForUndo(class FEditorUndoClient * UndoClient)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125936)

Комментарий исходника

```
Register a client tool to receive undo events 
@param UndoClient	An object wanting to receive PostUndo/PostRedo events
```

<a id="sym-1114265"></a>

## UEditorEngine::UnregisterForUndo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2675 · prototype

```
void UEditorEngine::UnregisterForUndo(class FEditorUndoClient * UndoEditor)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125937)

Комментарий исходника

```
Unregister a client from receiving undo events 
@param UndoClient	An object wanting to unsubscribe from PostUndo/PostRedo events
```

<a id="sym-1114266"></a>

## UEditorEngine::LoadAndSelectAssets

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2682 · prototype

```
void UEditorEngine::LoadAndSelectAssets(TArray<FAssetData> & Assets,UClass * TypeOfAsset=NULL)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125798)

Комментарий исходника

```
Ensures the assets specified are loaded and adds them to the global selection set
@param Assets		An array of assets to load and select
@param TypeOfAsset	An optional class to restrict the types of assets loaded & selected
```

<a id="sym-1114267"></a>

## UEditorEngine::UsePercentageBasedScaling

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2687 · prototype

```
bool UEditorEngine::UsePercentageBasedScaling() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125799)

Комментарий исходника

```
@return True if percentage based scaling is enabled
```

<a id="sym-1114268"></a>

## UEditorEngine::GetActorGroupingUtils

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2693 · prototype

```
class:UActorGroupingUtils * UEditorEngine::GetActorGroupingUtils()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125265)

Комментарий исходника

```
Returns the actor grouping utility class that performs all grouping related tasks
This will create the class instance if it doesn't exist.
```

<a id="sym-1114269"></a>

## UEditorEngine::IsHMDTrackingAllowed

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2699 · prototype

```
bool UEditorEngine::IsHMDTrackingAllowed() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125323)

Комментарий исходника

```
Query to tell if the editor is currently in a mode where it wants XR HMD
tracking to be used (like in the VR editor or VR PIE preview).
```

<a id="sym-1114270"></a>

## UEditorEngine::Map_Select

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2706 · prototype

```
bool UEditorEngine::Map_Select(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125823)

<a id="sym-1114271"></a>

## UEditorEngine::Map_Brush

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2707 · prototype

```
bool UEditorEngine::Map_Brush(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125824)

<a id="sym-1114272"></a>

## UEditorEngine::Map_Sendto

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2708 · prototype

```
bool UEditorEngine::Map_Sendto(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125825)

<a id="sym-1114273"></a>

## UEditorEngine::Map_Rebuild

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2709 · prototype

```
bool UEditorEngine::Map_Rebuild(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125826)

<a id="sym-1114274"></a>

## UEditorEngine::Map_Load

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2710 · prototype

```
bool UEditorEngine::Map_Load(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125840)

<a id="sym-1114275"></a>

## UEditorEngine::Map_Import

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2711 · prototype

```
bool UEditorEngine::Map_Import(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125843)

<a id="sym-1114276"></a>

## UEditorEngine::Map_Check

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2726 · prototype

```
bool UEditorEngine::Map_Check(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar,bool bCheckDeprecatedOnly,EMapCheckNotification::Type Notification=EMapCheckNotification::DisplayResults,bool bClearLog=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125860)

Комментарий исходника

```
Checks map for common errors.
```

<a id="sym-1114277"></a>

## UEditorEngine::Map_Scale

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2727 · prototype

```
bool UEditorEngine::Map_Scale(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125861)

<a id="sym-1114278"></a>

## UEditorEngine::Map_Setbrush

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2728 · prototype

```
bool UEditorEngine::Map_Setbrush(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125862)

<a id="sym-1114279"></a>

## UEditorEngine::LoadPreviewMesh

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2736 · prototype

```
bool UEditorEngine::LoadPreviewMesh(int32 Index)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125288)

Комментарий исходника

```
Attempts to load a preview static mesh from the array preview static meshes at the given index.

@param	Index	The index of the name in the PlayerPreviewMeshNames array from the editor user settings.
@return	true if a static mesh was loaded; false, otherwise.
```

<a id="sym-1114280"></a>

## UEditorEngine::OnModuleCompileStarted

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2739 · prototype

```
void UEditorEngine::OnModuleCompileStarted(bool bIsAsyncCompile)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125324)

Комментарий исходника

```
Called when a recompilation of a module is beginning
```

<a id="sym-1114281"></a>

## UEditorEngine::OnModuleCompileFinished

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2742 · prototype

```
void UEditorEngine::OnModuleCompileFinished(const FString & CompilationOutput,ECompilationResult::Type CompilationResult,bool bShowLog)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125325)

Комментарий исходника

```
Called when a recompilation of a module is ending
```

<a id="sym-1114282"></a>

## UEditorEngine::CreatePIEWorldFromEntry

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2746 · prototype

```
UWorld * UEditorEngine::CreatePIEWorldFromEntry(FWorldContext & WorldContext,UWorld * InWorld,FString & PlayWorldMapName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131795)

Комментарий исходника

```
Creates a pie world from the default entry map, used by clients that connect to a PIE server
```

<a id="sym-1114283"></a>

## UEditorEngine::PreCreatePIEInstances

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2749 · prototype

```
FGameInstancePIEResult UEditorEngine::PreCreatePIEInstances(const bool bAnyBlueprintErrors,const bool bStartInSpectatorMode,const float PIEStartTime,const bool bSupportsOnlinePIE,int32 & InNumOnlinePIEInstances)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131768)

Комментарий исходника

```
Called before creating PIE instance(s).
```

<a id="sym-1114284"></a>

## UEditorEngine::PreCreatePIEServerInstance

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2752 · prototype

```
FGameInstancePIEResult UEditorEngine::PreCreatePIEServerInstance(const bool bAnyBlueprintErrors,const bool bStartInSpectatorMode,const float PIEStartTime,const bool bSupportsOnlinePIE,int32 & InNumOnlinePIEInstances)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131769)

Комментарий исходника

```
Called before creating a PIE server instance.
```

<a id="sym-1114285"></a>

## UEditorEngine::OnViewportCloseRequested

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2759 · prototype

```
void UEditorEngine::OnViewportCloseRequested(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131781)

Комментарий исходника

```
Handler for when viewport close request is made. 

@param InViewport the viewport being closed.
```

<a id="sym-1114286"></a>

## UEditorEngine::GetSimulateInEditorViewTransform

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2767 · prototype

```
bool UEditorEngine::GetSimulateInEditorViewTransform(FTransform & OutViewTransform) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131785)

Комментарий исходника

```
Fills level viewport client transform used in simulation mode 

@param OutViewTransform filled view transform used in SIE
@return true if function succeeded, false if failed
```

<a id="sym-1114287"></a>

## UEditorEngine::SpawnPlayFromHereStart

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2778 · prototype

```
bool UEditorEngine::SpawnPlayFromHereStart(UWorld * World,AActor * & PlayerStartPIE,const FVector & StartLocation,const FRotator & StartRotation)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131764)

Комментарий исходника

```
Spawns a PlayFromHere playerstart in the given world
@param	World		The World to spawn in (for PIE this may not be GWorld)
@param	PlayerStartPIE	A reference to the resulting PlayerStartPIE actor
@param	StartLocation	The location to spawn the player in.
@param	StartRotation	The rotation to spawn the player at.

@return	true if spawn succeeded, false if failed
```

<a id="sym-1114288"></a>

## UEditorEngine::SpawnPlayFromHereStart

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2787 · prototype

```
bool UEditorEngine::SpawnPlayFromHereStart(UWorld * World,AActor * & PlayerStartPIE)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131763)

Комментарий исходника

```
Spawns a PlayFromHere playerstart in the given world if there is a location set to spawn in.
@param	World		The World to spawn in (for PIE this may not be GWorld)
@param	PlayerStartPIE	A reference to the resulting PlayerStartPIE actor

@return	true if spawn succeeded, false if failed. Returns true even if no object was spawned (due to location not being set).
```

<a id="sym-1114289"></a>

## UEditorEngine::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2794 · prototype

```
UEditorEngine::DECLARE_DELEGATE_OneParam(FSelectCommand,UModel *)
```

Явное объявление · строки 2794–2794

```
Объявляет одноадресный делегат. Аргументы объявления — (FSelectCommand,UModel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1114290"></a>

## UEditorEngine::DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2795 · prototype

```
UEditorEngine::DECLARE_DELEGATE_TwoParams(FSelectInWorldCommand,UWorld *,UModel *)
```

Явное объявление · строки 2795–2795

```
Объявляет одноадресный делегат. Аргументы объявления — (FSelectInWorldCommand,UWorld *,UModel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1114291"></a>

## UEditorEngine::ExecuteCommandForAllLevelModels

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2803 · prototype

```
void UEditorEngine::ExecuteCommandForAllLevelModels(UWorld * InWorld,FSelectCommand InSelectCommand,const FText & TransDesription)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125864)

Комментарий исходника

```
Utility method call a select command for each level model in the worlds level list.

@param InWorld			World containing the levels
@param InSelectCommand	Select command delegate
```

<a id="sym-1114292"></a>

## UEditorEngine::ExecuteCommandForAllLevelModels

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2804 · prototype

```
void UEditorEngine::ExecuteCommandForAllLevelModels(UWorld * InWorld,FSelectInWorldCommand InSelectCommand,const FText & TransDesription)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125865)

<a id="sym-1114293"></a>

## UEditorEngine::FlagModifyAllSelectedSurfacesInLevels

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2813 · prototype

```
void UEditorEngine::FlagModifyAllSelectedSurfacesInLevels(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125866)

Комментарий исходника

```
Utility method call ModifySelectedSurfs for each level model in the worlds level list.

@param InWorld			World containing the levels
```

<a id="sym-1114294"></a>

## UEditorEngine::CheckForWorldGCLeaks

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2817 · prototype

```
void UEditorEngine::CheckForWorldGCLeaks(UWorld * NewWorld,UPackage * WorldPackage)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125833)

Комментарий исходника

```
Checks for UWorld garbage collection leaks and reports any that are found
```

<a id="sym-1114295"></a>

## UEditorEngine::EditorDestroyWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2828 · prototype

```
void UEditorEngine::EditorDestroyWorld(FWorldContext & Context,const FText & CleanseText,UWorld * NewWorld=nullptr)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125834)

Комментарий исходника

```
This destroys the given world.
It also does editor specific tasks (EG clears selections from that world etc)

@param	Context		The world to destroy
@param	CleanseText	Reason for the destruction
@param	NewWorld	An optional new world to keep in memory after destroying the world referenced in the Context.
					This world and it's sublevels will remain in memory.
```

<a id="sym-1114296"></a>

## UEditorEngine::CreateTransLevelMoveBuffer

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2830 · prototype

```
ULevel * UEditorEngine::CreateTransLevelMoveBuffer(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125851)

<a id="sym-1114297"></a>

## UEditorEngine::BroadcastPostUndoRedo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2833 · prototype

```
void UEditorEngine::BroadcastPostUndoRedo(const FTransactionContext & UndoContext,bool bWasUndo)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125892)

Комментарий исходника

```
Broadcasts that an undo or redo has just occurred.
```

<a id="sym-1114298"></a>

## UEditorEngine::ShowUndoRedoNotification

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2836 · prototype

```
void UEditorEngine::ShowUndoRedoNotification(const FText & NotificationText,bool bSuccess)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125807)

Комментарий исходника

```
Helper function to show undo/redo notifications
```

<a id="sym-1114299"></a>

## UEditorEngine::PostUndo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2839 · prototype

```
void UEditorEngine::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125816)

Комментарий исходника

```
Internal helper functions
```

<a id="sym-1114300"></a>

## UEditorEngine::PreWorldOriginOffset

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2842 · prototype

```
void UEditorEngine::PreWorldOriginOffset(UWorld * InWorld,FIntVector InSrcOrigin,FIntVector InDstOrigin)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125284)

Комментарий исходника

```
Delegate callback: the world origin is going to be moved.
```

<a id="sym-1114301"></a>

## UEditorEngine::OnLevelAddedToWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2845 · prototype

```
void UEditorEngine::OnLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125289)

Комментарий исходника

```
Delegate callback for when a streaming level is added to world.
```

<a id="sym-1114302"></a>

## UEditorEngine::OnLevelRemovedFromWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2848 · prototype

```
void UEditorEngine::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125290)

Комментарий исходника

```
Delegate callback for when a streaming level is removed from world.
```

<a id="sym-1114303"></a>

## UEditorEngine::OnSeamlessTravelTransition

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2851 · prototype

```
void UEditorEngine::OnSeamlessTravelTransition(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125291)

Комментарий исходника

```
Delegate callback when doing a seamless transition to a new world
```

<a id="sym-1114304"></a>

## UEditorEngine::UpdateRecentlyLoadedProjectFiles

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2854 · prototype

```
void UEditorEngine::UpdateRecentlyLoadedProjectFiles()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125292)

Комментарий исходника

```
Puts the currently loaded project file at the top of the recents list and trims and files that fell off the list
```

<a id="sym-1114305"></a>

## UEditorEngine::UpdateAutoLoadProject

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2857 · prototype

```
void UEditorEngine::UpdateAutoLoadProject()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125294)

Комментарий исходника

```
Updates the project file to auto load and initializes the bLoadTheMostRecentlyLoadedProjectAtStartup flag
```

<a id="sym-1114306"></a>

## UEditorEngine::HandleSettingChanged

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2860 · prototype

```
void UEditorEngine::HandleSettingChanged(FName Name)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125151)

Комментарий исходника

```
Handles user setting changes.
```

<a id="sym-1114307"></a>

## UEditorEngine::HandleTransactorBeforeRedoUndo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2863 · prototype

```
void UEditorEngine::HandleTransactorBeforeRedoUndo(const FTransactionContext & TransactionContext)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125808)

Комментарий исходника

```
Callback for handling undo and redo transactions before they happen.
```

<a id="sym-1114308"></a>

## UEditorEngine::HandleTransactorRedoUndo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2866 · prototype

```
void UEditorEngine::HandleTransactorRedoUndo(const FTransactionContext & TransactionContext,bool Succeeded,bool WasUndo)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125809)

Комментарий исходника

```
Common code for finished undo and redo transactions.
```

<a id="sym-1114309"></a>

## UEditorEngine::HandleTransactorRedo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2869 · prototype

```
void UEditorEngine::HandleTransactorRedo(const FTransactionContext & TransactionContext,bool Succeeded)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125810)

Комментарий исходника

```
Callback for finished redo transactions.
```

<a id="sym-1114310"></a>

## UEditorEngine::HandleTransactorUndo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2872 · prototype

```
void UEditorEngine::HandleTransactorUndo(const FTransactionContext & TransactionContext,bool Succeeded)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125811)

Комментарий исходника

```
Callback for finished undo transactions.
```

<a id="sym-1114311"></a>

## UEditorEngine::HandleObjectTransacted

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2876 · prototype

```
void UEditorEngine::HandleObjectTransacted(UObject * InObject,const class FTransactionObjectEvent & InTransactionObjectEvent)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125812)

Комментарий исходника

```
Callback for object changes during undo/redo.
```

<a id="sym-1114312"></a>

## UEditorEngine::IsPlayingOnLocalPCSession

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2984 · function

```
bool UEditorEngine::IsPlayingOnLocalPCSession() const
```

AST · строки 2984–2984

```
2984 Возвращает PlayOnLocalPCSessions.Num() > 0
```

<a id="sym-1114313"></a>

## UEditorEngine::LaunchNewProcess

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 2993 · prototype

```
void UEditorEngine::LaunchNewProcess(const FRequestPlaySessionParams & InParams,const int32 InInstanceNum,EPlayNetMode NetMode,bool bIsDedicatedServer)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131820)

Комментарий исходника

```
Launch a new process with settings pulled from the specified parameters.
@param InParams 				Shared parameters to launch with.
@param InInstanceNum 		Which instance index is this? Used to do load settings per-instance if needed.
@param NetMode				What net mode should this process launch under?
@param bIsDedicatedServer 	Is this instance a dedicated server? Overrides NetMode.
```

<a id="sym-1114314"></a>

## UEditorEngine::StartPlayInNewProcessSession

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3006 · prototype

```
void UEditorEngine::StartPlayInNewProcessSession(FRequestPlaySessionParams & InRequestParams)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131819)

Комментарий исходника

```
Start a Play in New Process session with the given parameters. Called by StartQueuedPlaySessionRequestImpl based on request settings.
```

<a id="sym-1114315"></a>

## UEditorEngine::AddPendingLateJoinClient

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3009 · prototype

```
void UEditorEngine::AddPendingLateJoinClient()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131776)

Комментарий исходника

```
Does the actual late join process. Don't call this directly, use RequestLateJoin() which will defer it to the next frame.
```

<a id="sym-1114316"></a>

## UEditorEngine::IsPlayingViaLauncher

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3016 · function

```
bool UEditorEngine::IsPlayingViaLauncher() const
```

Возвращает результат LauncherSessionInfo.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3016–3016

```
3016 Возвращает LauncherSessionInfo.IsSet()
```

<a id="sym-1114317"></a>

## UEditorEngine::CancelPlayingViaLauncher

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3021 · prototype

```
void UEditorEngine::CancelPlayingViaLauncher()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131828)

Комментарий исходника

```
Cancel playing via the Launcher
```

<a id="sym-1114318"></a>

## UEditorEngine::GetPlayOnTargetPlatformName

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3026 · prototype

```
FString UEditorEngine::GetPlayOnTargetPlatformName() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131840)

Комментарий исходника

```
Returns the last device that was used via the Launcher.
```

<a id="sym-1114319"></a>

## UEditorEngine::CancelPlayUsingLauncher

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3033 · prototype

```
void UEditorEngine::CancelPlayUsingLauncher()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131829)

Комментарий исходника

```
Cancel Play using Launcher on error 

if the physical device is not authorized to be launched to, we need to pop an error instead of trying to launch
```

<a id="sym-1114320"></a>

## UEditorEngine::StartPlayUsingLauncherSession

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3056 · prototype

```
void UEditorEngine::StartPlayUsingLauncherSession(FRequestPlaySessionParams & InRequestParams)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131824)

Комментарий исходника

```
Start a Launcher session with the given parameters. Called by StartQueuedPlaySessionRequestImpl based on request settings.
```

<a id="sym-1114321"></a>

## UEditorEngine::SupportsOnlinePIE

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3064 · prototype

```
bool UEditorEngine::SupportsOnlinePIE() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131770)

Комментарий исходника

```
@return true if the editor is able to launch PIE with online platform support
```

<a id="sym-1114322"></a>

## UEditorEngine::IsPlayingWithOnlinePIE

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3067 · function

```
bool UEditorEngine::IsPlayingWithOnlinePIE() const
```

AST · строки 3067–3070

```
3069 Возвращает PlayInEditorSessionInfo.IsSet() && PlayInEditorSessionInfo->bUsingOnlinePlatform
```

<a id="sym-1114323"></a>

## UEditorEngine::DECLARE_DELEGATE

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3084 · prototype

```
UEditorEngine::DECLARE_DELEGATE(FPIEInstanceWindowSwitch)
```

Явное объявление · строки 3084–3084

```
Объявляет одноадресный делегат. Аргументы объявления — (FPIEInstanceWindowSwitch). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1114324"></a>

## UEditorEngine::SetPIEInstanceWindowSwitchDelegate

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3087 · prototype

```
void UEditorEngine::SetPIEInstanceWindowSwitchDelegate(FPIEInstanceWindowSwitch PIEInstanceWindowSwitchDelegate)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131797)

Комментарий исходника

```
Sets the delegate for when the focused PIE window is changed
```

<a id="sym-1114325"></a>

## UEditorEngine::GetGameSceneViewport

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3090 · prototype

```
FSceneViewport * UEditorEngine::GetGameSceneViewport(UGameViewportClient * ViewportClient) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131782)

Комментарий исходника

```
Gets the scene viewport for a viewport client
```

<a id="sym-1114326"></a>

## UEditorEngine::ToggleBetweenPIEandSIE

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3095 · prototype

```
void UEditorEngine::ToggleBetweenPIEandSIE(bool bNewSession=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131786)

Комментарий исходника

```
Toggles PIE to SIE or vice-versa
```

<a id="sym-1114327"></a>

## UEditorEngine::OnSwitchWorldForSlatePieWindow

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3104 · prototype

```
int32 UEditorEngine::OnSwitchWorldForSlatePieWindow(int32 WorldID,int32 WorldPIEInstance)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131787)

Комментарий исходника

```
Hack to switch worlds for the PIE window before and after a slate event

@param WorldID	The id of the world to switch to where -1 is unknown, 0 is editor, and 1 is PIE
@param PIEInstance	When switching to a PIE instance, this is the specific client/server instance to use
@return The ID of the world to restore later or -1 if no world to restore
```

<a id="sym-1114328"></a>

## UEditorEngine::OnSwitchWorldsForPIE

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3109 · prototype

```
void UEditorEngine::OnSwitchWorldsForPIE(bool bSwitchToPieWorld,UWorld * OverrideWorld=nullptr)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131788)

Комментарий исходника

```
Called via a delegate to toggle between the editor and pie world
```

<a id="sym-1114329"></a>

## UEditorEngine::OnSwitchWorldsForPIEInstance

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3114 · prototype

```
void UEditorEngine::OnSwitchWorldsForPIEInstance(int32 WorldPIEInstance)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131789)

Комментарий исходника

```
Called to switch to a specific PIE instance, where -1 means the editor world
```

<a id="sym-1114330"></a>

## UEditorEngine::EnableWorldSwitchCallbacks

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3117 · prototype

```
void UEditorEngine::EnableWorldSwitchCallbacks(bool bEnable)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131790)

Комментарий исходника

```
Call to enable/disable callbacks for PIE world switching when PIE starts/stops
```

<a id="sym-1114331"></a>

## UEditorEngine::OnScriptExecutionStart

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3120 · prototype

```
void UEditorEngine::OnScriptExecutionStart(const struct FBlueprintContextTracker & ContextTracker,const UObject * ContextObject,const UFunction * ContextFunction)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131791)

Комментарий исходника

```
Callback when script execution starts, might switch world
```

<a id="sym-1114332"></a>

## UEditorEngine::OnScriptExecutionEnd

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3123 · prototype

```
void UEditorEngine::OnScriptExecutionEnd(const struct FBlueprintContextTracker & ContextTracker)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131792)

Комментарий исходника

```
Callback when script execution starts, might switch world
```

<a id="sym-1114333"></a>

## UEditorEngine::GiveFocusToLastClientPIEViewport

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3128 · prototype

```
void UEditorEngine::GiveFocusToLastClientPIEViewport()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131774)

Комментарий исходника

```
Gives focus to the server or first PIE client viewport
```

<a id="sym-1114334"></a>

## UEditorEngine::OnLoginPIEComplete

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3138 · prototype

```
void UEditorEngine::OnLoginPIEComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ErrorString,FPieLoginStruct DataStruct)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131771)

Комментарий исходника

```
Delegate called as each PIE instance login is complete, continues creating the PIE world for a single instance

@param LocalUserNum local user id, for PIE is going to be 0 (there is no splitscreen)
@param bWasSuccessful was the login successful
@param ErrorString descriptive error when applicable
@param DataStruct data required to continue PIE creation, set at login time
```

<a id="sym-1114335"></a>

## UEditorEngine::OnLoginPIEComplete_Deferred

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3141 · prototype

```
void UEditorEngine::OnLoginPIEComplete_Deferred(int32 LocalUserNum,bool bWasSuccessful,FString ErrorString,FPieLoginStruct DataStruct)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131772)

Комментарий исходника

```
Above function but called a frame later, to stop PIE login from happening from a network callback
```

<a id="sym-1114336"></a>

## UEditorEngine::IsLoginPIESuccessful

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3144 · function

```
bool UEditorEngine::IsLoginPIESuccessful(int32 LocalUserNum,bool bWasSuccessful,const FString & ErrorString,const FPieLoginStruct & DataStruct)
```

AST · строки 3144–3144

```
3144 Возвращает bWasSuccessful
```

<a id="sym-1114337"></a>

## UEditorEngine::OnAllPIEInstancesStarted

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3147 · prototype

```
void UEditorEngine::OnAllPIEInstancesStarted()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131773)

Комментарий исходника

```
Called when all PIE instances have been successfully logged in
```

<a id="sym-1114338"></a>

## UEditorEngine::TransferEditorSelectionToPlayInstances

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3150 · prototype

```
void UEditorEngine::TransferEditorSelectionToPlayInstances(const bool bInSelectInstances)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131808)

Комментарий исходника

```
Backs up the current editor selection and then clears it. Optionally reselects the instances in the Play world.
```

<a id="sym-1114339"></a>

## UEditorEngine::CreateInnerProcessPIEGameInstance

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3153 · prototype

```
UGameInstance * UEditorEngine::CreateInnerProcessPIEGameInstance(FRequestPlaySessionParams & InParams,const FGameInstancePIEParameters & InPIEParameters,int32 InPIEInstanceIndex)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131806)

Комментарий исходника

```
Create a new GameInstance for PIE with the specified parameters.
```

<a id="sym-1114340"></a>

## UEditorEngine::GeneratePIEViewportWindow

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3156 · prototype

```
TSharedRef<class SPIEViewport> UEditorEngine::GeneratePIEViewportWindow(const FRequestPlaySessionParams & InSessionParams,int32 InViewportIndex,const FWorldContext & InWorldContext,EPlayNetMode InNetMode,UGameViewportClient * InViewportClient,FSlatePlayInEditorInfo & InSlateInfo)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131809)

Комментарий исходника

```
Creates a SPIEViewport for the specified instance. This is used for Play in New Window, but not for instances that live in the level editor viewport.
```

<a id="sym-1114341"></a>

## UEditorEngine::StoreWindowSizeAndPositionForInstanceIndex

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3159 · prototype

```
void UEditorEngine::StoreWindowSizeAndPositionForInstanceIndex(const int32 InInstanceIndex,const FIntPoint & InSize,const FIntPoint & InPosition)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131816)

Комментарий исходника

```
Stores the position of the window for that instance index. Doesn't save it to the CDO until the play session ends.
```

<a id="sym-1114342"></a>

## UEditorEngine::GetWindowSizeAndPositionForInstanceIndex

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3161 · prototype

```
void UEditorEngine::GetWindowSizeAndPositionForInstanceIndex(ULevelEditorPlaySettings & InEditorPlaySettings,const int32 InInstanceIndex,const FWorldContext & InWorldContext,FIntPoint & OutSize,FIntPoint & OutPosition)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131815)

Комментарий исходника

```
Returns the stored position at that index.
```

<a id="sym-1114343"></a>

## UEditorEngine::StartQueuedPlaySessionRequestImpl

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3164 · prototype

```
void UEditorEngine::StartQueuedPlaySessionRequestImpl()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131755)

Комментарий исходника

```
Start the queued Play Session Request. After this is called the queued play session request will be cleared.
```

<a id="sym-1114344"></a>

## UEditorEngine::StartPlayInEditorSession

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3167 · prototype

```
void UEditorEngine::StartPlayInEditorSession(FRequestPlaySessionParams & InRequestParams)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131804)

Комментарий исходника

```
Start a Play in Editor session with the given parameters. Called by StartQueuedPlaySessionRequestImpl based on request settings.
```

<a id="sym-1114345"></a>

## UEditorEngine::CreateNewPlayInEditorInstance

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3177 · prototype

```
void UEditorEngine::CreateNewPlayInEditorInstance(FRequestPlaySessionParams & InRequestParams,const bool bInDedicatedInstance,const EPlayNetMode InNetMode)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131777)

Комментарий исходника

```
Creates a new Play in Editor instance (which may be in a new process if not running under one process.
This reads the current session state to start the next instance needed.
@param	InRequestParams			- Mostly used for global settings. Probably shouldn't vary per instance.
@param	bInDedicatedInstance	- If true, this will create a dedicated server instance. Shouldn't be used if we're using multiple processes.
@param	InNetMode				- The net mode to launch this instance with. Not pulled from the RequestParams because some net modes (such as ListenServer)
need different net modes for subsequent instances.
```

<a id="sym-1114346"></a>

## UEditorEngine::SaveMapsForPlaySession

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3181 · prototype

```
bool UEditorEngine::SaveMapsForPlaySession()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131748)

Комментарий исходника

```
Asks the player to save dirty maps, if this fails it will return false.
```

<a id="sym-1114347"></a>

## UEditorEngine::OnDismissSourceControlFailureNotification

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3205 · prototype

```
void UEditorEngine::OnDismissSourceControlFailureNotification()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125245)

<a id="sym-1114348"></a>

## UEditorEngine::InvalidateAllViewportsAndHitProxies

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3212 · prototype

```
void UEditorEngine::InvalidateAllViewportsAndHitProxies()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125181)

Комментарий исходника

```
Invalidates all editor viewports and hit proxies, used when global changes like Undo/Redo may have invalidated state everywhere
```

<a id="sym-1114349"></a>

## UEditorEngine::InitializePortal

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3215 · prototype

```
void UEditorEngine::InitializePortal()
```

Комментарий исходника

```
Initialize Portal RPC.
```

<a id="sym-1114350"></a>

## UEditorEngine::CleanupPIEOnlineSessions

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3218 · prototype

```
void UEditorEngine::CleanupPIEOnlineSessions(TArray<FName> OnlineIdentifiers)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131743)

Комментарий исходника

```
Destroy any online subsystems generated by PIE
```

<a id="sym-1114351"></a>

## UEditorEngine::HandleStageStarted

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3221 · prototype

```
void UEditorEngine::HandleStageStarted(const FString & InStage,TWeakPtr<SNotificationItem> NotificationItemPtr)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131835)

Комментарий исходника

```
launch on callbacks
```

<a id="sym-1114352"></a>

## UEditorEngine::HandleStageCompleted

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3222 · prototype

```
void UEditorEngine::HandleStageCompleted(const FString & InStage,double StageTime,bool bHasCode,TWeakPtr<SNotificationItem> NotificationItemPtr)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131836)

<a id="sym-1114353"></a>

## UEditorEngine::HandleLaunchCanceled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3223 · prototype

```
void UEditorEngine::HandleLaunchCanceled(double TotalTime,bool bHasCode,TWeakPtr<SNotificationItem> NotificationItemPtr)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131837)

<a id="sym-1114354"></a>

## UEditorEngine::HandleLaunchCompleted

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3224 · prototype

```
void UEditorEngine::HandleLaunchCompleted(bool Succeeded,double TotalTime,int32 ErrorCode,bool bHasCode,TWeakPtr<SNotificationItem> NotificationItemPtr)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131838)

<a id="sym-1114355"></a>

## UEditorEngine::HandleOpenAsset

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3227 · prototype

```
bool UEditorEngine::HandleOpenAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125149)

Комментарий исходника

```
Handle requests from slate application to open assets.
```

<a id="sym-1114356"></a>

## UEditorEngine::HandleOpenDebugObject

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3230 · prototype

```
bool UEditorEngine::HandleOpenDebugObject(UObject * DebugObject)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125150)

Комментарий исходника

```
Handle requests from slate application to open debug objects.
```

<a id="sym-1114357"></a>

## UEditorEngine::OnAssetLoaded

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3234 · prototype

```
void UEditorEngine::OnAssetLoaded(UObject * Asset)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125309)

Комментарий исходника

```
Handler for when any asset is loaded in the editor
```

<a id="sym-1114358"></a>

## UEditorEngine::OnAssetCreated

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3237 · prototype

```
void UEditorEngine::OnAssetCreated(UObject * Asset)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125310)

Комментарий исходника

```
Handler for when an asset is created (used to detect world duplication after PostLoad)
```

<a id="sym-1114359"></a>

## UEditorEngine::OnAssetPostCompile

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3240 · prototype

```
void UEditorEngine::OnAssetPostCompile(const TArray<FAssetCompileData> & CompiledAssets)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125311)

Комментарий исходника

```
Handler for when an asset finishes compiling (used to notify AssetRegistry to update tags after Load)
```

<a id="sym-1114360"></a>

## UEditorEngine::RegisterTimecodeProviderCompiledDelegate

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3243 · prototype

```
void UEditorEngine::RegisterTimecodeProviderCompiledDelegate()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125314)

Комментарий исходника

```
Handler for when the timecode provider changed, so that we can register the BlueprintCompiled delegate to it.
```

<a id="sym-1114361"></a>

## UEditorEngine::RegisterCustomTimeStepCompiledDelegate

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3246 · prototype

```
void UEditorEngine::RegisterCustomTimeStepCompiledDelegate()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125315)

Комментарий исходника

```
Handler for when the custom timestep changed, so that we can register the BlueprintCompiled delegate to it.
```

<a id="sym-1114362"></a>

## UEditorEngine::HandleTimecodeProviderCompiled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3249 · prototype

```
void UEditorEngine::HandleTimecodeProviderCompiled(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125312)

Комментарий исходника

```
Handler used to reinitialize Timecode when their blueprint is compiled.
```

<a id="sym-1114363"></a>

## UEditorEngine::HandleCustomTimeStepCompiled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3252 · prototype

```
void UEditorEngine::HandleCustomTimeStepCompiled(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125313)

Комментарий исходника

```
Handler used to reinitialize CustomTimeStep when their blueprint is compiled.
```

<a id="sym-1114364"></a>

## UEditorEngine::InitializeNewlyCreatedInactiveWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3255 · prototype

```
void UEditorEngine::InitializeNewlyCreatedInactiveWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125316)

Комментарий исходника

```
Handler for when a world is duplicated in the editor
```

<a id="sym-1114365"></a>

## UEditorEngine::GetEditorWorldInitializationValues

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3258 · prototype

```
UWorld::InitializationValues UEditorEngine::GetEditorWorldInitializationValues() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125317)

Комментарий исходника

```
Gets the init values for worlds opened via Map_Load in the editor
```

<a id="sym-1114366"></a>

## UEditorEngine::OnEffectivePreviewShaderPlatformChange

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3261 · prototype

```
void UEditorEngine::OnEffectivePreviewShaderPlatformChange()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125329)

Комментарий исходника

```
Logic that needs to run on change of effective shader platform (can happen via both SetPreviewPlatform and TogglePreviewPlatform).
```

<a id="sym-1114367"></a>

## UEditorEngine::AutomationLoadMap

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3268 · prototype

```
void UEditorEngine::AutomationLoadMap(const FString & MapName,bool bForceReload,FString * OutError)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125322)

Комментарий исходника

```
Load a map for automation testing
```

<a id="sym-1114368"></a>

## UEditorEngine::OnSceneMaterialsModified

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3271 · prototype

```
void UEditorEngine::OnSceneMaterialsModified()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125328)

Комментарий исходника

```
This function should be called to notify the editor that new materials were added to our scene or some materials were modified
```

<a id="sym-1114369"></a>

## UEditorEngine::DECLARE_EVENT

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3274 · prototype

```
UEditorEngine::DECLARE_EVENT(UEditorEngine,FSceneMaterialsModifiedEvent)
```

Явное объявление · строки 3274–3274

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FSceneMaterialsModifiedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1114370"></a>

## UEditorEngine::OnSceneMaterialsModifiedEvent

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3275 · function

```
FSceneMaterialsModifiedEvent & UEditorEngine::OnSceneMaterialsModifiedEvent()
```

Границы Ctags · строки 3275–3275

```
3275 Возвращает SceneMaterialsModifiedEvent
```

<a id="sym-1114371"></a>

## UEditorEngine::SetPreviewPlatform

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3278 · prototype

```
void UEditorEngine::SetPreviewPlatform(const FPreviewPlatformInfo & NewPreviewPlatform,bool bSaveSettings,bool bCompileShaders=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125333)

Комментарий исходника

```
Call this function to change the feature level and to override the material quality platform of the editor and PIE worlds
```

<a id="sym-1114372"></a>

## UEditorEngine::TogglePreviewPlatform

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3281 · prototype

```
void UEditorEngine::TogglePreviewPlatform()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125335)

Комментарий исходника

```
Toggle the preview platform
```

<a id="sym-1114373"></a>

## UEditorEngine::IsPreviewPlatformEnabled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3284 · prototype

```
bool UEditorEngine::IsPreviewPlatformEnabled() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125336)

Комментарий исходника

```
Return whether the preview platform is enabled for use via the user accessing Settings->Preview Rendering Level.
```

<a id="sym-1114374"></a>

## UEditorEngine::IsPreviewPlatformActive

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3287 · prototype

```
bool UEditorEngine::IsPreviewPlatformActive() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125337)

Комментарий исходника

```
Return whether the preview platform enabled via Settings->Preview Rendering Level is currently active/displaying.
```

<a id="sym-1114375"></a>

## UEditorEngine::ToggleFeatureLevelPreview

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3290 · function

```
void UEditorEngine::ToggleFeatureLevelPreview()
```

Передаёт управление TogglePreviewPlatform без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3290–3290

```
3290 Вызывает TogglePreviewPlatform()
```

<a id="sym-1114376"></a>

## UEditorEngine::IsFeatureLevelPreviewEnabled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3292 · function

```
bool UEditorEngine::IsFeatureLevelPreviewEnabled() const
```

Возвращает результат IsPreviewPlatformEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3292–3292

```
3292 Возвращает IsPreviewPlatformEnabled()
```

<a id="sym-1114377"></a>

## UEditorEngine::IsFeatureLevelPreviewActive

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3294 · function

```
bool UEditorEngine::IsFeatureLevelPreviewActive() const
```

Возвращает результат IsPreviewPlatformActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3294–3294

```
3294 Возвращает IsPreviewPlatformActive()
```

<a id="sym-1114378"></a>

## UEditorEngine::GetActiveShaderPlatform

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3297 · prototype

```
EShaderPlatform UEditorEngine::GetActiveShaderPlatform() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125338)

Комментарий исходника

```
Return the current active shader platform in the editor
```

<a id="sym-1114379"></a>

## UEditorEngine::GetActiveShaderPlatformFriendlyName

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3300 · prototype

```
FText UEditorEngine::GetActiveShaderPlatformFriendlyName() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125339)

Комментарий исходника

```
Return the current active shader platform friendly name in the editor
```

<a id="sym-1114380"></a>

## UEditorEngine::GetActiveFeatureLevelPreviewType

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3306 · prototype

```
ERHIFeatureLevel::Type UEditorEngine::GetActiveFeatureLevelPreviewType() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125340)

Комментарий исходника

```
Return the active feature level. This will be the chosen Settings->Preview Rendering Level if the Preview Mode button
is highlighted or SM5 if the Preview Mode button has been clicked and isn't highlighted.
```

<a id="sym-1114381"></a>

## UEditorEngine::OnPreviewFeatureLevelChanged

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3311 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPreviewFeatureLevelChanged & UEditorEngine::OnPreviewFeatureLevelChanged()
```

Границы Ctags · строки 3311–3311

```
3311 Возвращает PreviewFeatureLevelChanged
```

<a id="sym-1114382"></a>

## UEditorEngine::OnPreviewPlatformChanged

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3314 · function

```
FPreviewPlatformChanged & UEditorEngine::OnPreviewPlatformChanged()
```

Границы Ctags · строки 3314–3314

```
3314 Возвращает PreviewPlatformChanged
```

<a id="sym-1114383"></a>

## UEditorEngine::OnPreviewShaderPlatformChanged

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3318 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FPreviewShaderPlatformChanged & UEditorEngine::OnPreviewShaderPlatformChanged()
```

Границы Ctags · строки 3318–3318

```
3318 Возвращает PreviewShaderPlatformChanged
```

<a id="sym-1114384"></a>

## UEditorEngine::OnPostBugItGoCalled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3321 · function

```
FPostBugItGoCalled & UEditorEngine::OnPostBugItGoCalled()
```

Границы Ctags · строки 3321–3321

```
3321 Возвращает PostBugItGoCalled
```

<a id="sym-1114385"></a>

## UEditorEngine::LoadEditorFeatureLevel

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3327 · prototype

```
void UEditorEngine::LoadEditorFeatureLevel()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125341)

Комментарий исходника

```
Function pair used to save and restore the global Shader Platform
```

<a id="sym-1114386"></a>

## UEditorEngine::SaveEditorFeatureLevel

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3329 · prototype

```
void UEditorEngine::SaveEditorFeatureLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1114387"></a>

## UEditorEngine::LoadEditorShaderPlatformPreview

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3331 · prototype

```
void UEditorEngine::LoadEditorShaderPlatformPreview()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125342)

<a id="sym-1114388"></a>

## UEditorEngine::SaveEditorShaderPlatformPreview

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3332 · prototype

```
void UEditorEngine::SaveEditorShaderPlatformPreview()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125343)

<a id="sym-1114389"></a>

## UEditorEngine::IsEditorShaderPlatformEmulated

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3335 · prototype

```
bool UEditorEngine::IsEditorShaderPlatformEmulated(UWorld * World)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125326)

Комментарий исходника

```
Utility function that can determine whether some input world is using materials who's shaders are emulated in the editor
```

<a id="sym-1114390"></a>

## UEditorEngine::IsOfflineShaderCompilerAvailable

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3338 · prototype

```
bool UEditorEngine::IsOfflineShaderCompilerAvailable(UWorld * World)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125327)

Комментарий исходника

```
Utility function that checks if, for the current shader platform used by the editor, there's an available offline shader compiler
```

<a id="sym-1114391"></a>

## UEditorEngine::GetEditorSubsystemBase

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3371 · function

```
UEditorSubsystem * UEditorEngine::GetEditorSubsystemBase(TSubclassOf<UEditorSubsystem> SubsystemClass) const
```

AST с фрагментами · строки 3371–3377

```
3373 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS checkSlow(IsThisNotNull(this, "UEditorEngine::GetEditorSubsystemBase"));
3375 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return EditorSubsystemCollection.GetSubsystem<UEditorSubsystem>(SubsystemClass);
```

<a id="sym-1114392"></a>

## UEditorEngine::GetEditorSubsystem

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3383 · function

```
TSubsystemClass * UEditorEngine::GetEditorSubsystem() const
```

AST с фрагментами · строки 3383–3389

```
3385 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS checkSlow(IsThisNotNull(this, "UEditorEngine::GetEditorSubsystem"));
3387 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return EditorSubsystemCollection.GetSubsystem<TSubsystemClass>(TSubsystemClass::StaticClass());
```

<a id="sym-1114393"></a>

## UEditorEngine::GetEditorSubsystemArrayCopy

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3395 · function

```
TArray<TSubsystemClass * > UEditorEngine::GetEditorSubsystemArrayCopy() const
```

AST · строки 3395–3398

```
3397 Возвращает EditorSubsystemCollection.GetSubsystemArrayCopy<TSubsystemClass>(TSubsystemClass::StaticClass())
```

<a id="sym-1114394"></a>

## UEditorEngine::ForEachEditorSubsystem

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3404 · function

```
void UEditorEngine::ForEachEditorSubsystem(TFunctionRef<void (TSubsystemClass *)> Operation) const
```

AST · строки 3404–3410

```
3406 Операция — static_assert(TIsDerivedFrom<TSubsystemClass, UEngineSubsystem>::IsDerived, "TSubsystemClass must be derived from UEditorSubsystem");
3407 Возвращает EditorSubsystemCollection.ForEachSubsystem([Operation=MoveTemp(Operation)](UEditorSubsystem* Subsystem){ Operation(CastChecked<TSubsystemClass>(Subsystem)); }, TSubsystemClass::StaticClass())
```

<a id="sym-1114395"></a>

## UEditorEngine::ForEachEditorSubsystem::__anon9f2496a00102

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3407 · function

```
UEditorEngine::ForEachEditorSubsystem::__anon9f2496a00102(UEditorSubsystem* Subsystem)
```

Лямбда AST · строки 3407–3409

```
3407 Захват лямбды — [Operation=MoveTemp(Operation)]
3408 Вызывает Operation(CastChecked<TSubsystemClass>(Subsystem))
```

<a id="sym-1114396"></a>

## UEditorEngine::BeginEditorSave

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3415 · prototype

```
void UEditorEngine::BeginEditorSave(struct FEditorSaveContext & Context,struct FSlowTask * SlowTask)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125250)

<a id="sym-1114397"></a>

## UEditorEngine::EndEditorSave

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3416 · prototype

```
void UEditorEngine::EndEditorSave(struct FEditorSaveContext & Context,struct FSlowTask * SlowTask)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125251)

<a id="sym-1114398"></a>

## FActorLabelUtilities::SplitActorLabel

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3440 · prototype

```
UE_API bool FActorLabelUtilities::SplitActorLabel(FString & InOutLabel,int32 & OutIdx)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125319)

Комментарий исходника

```
Given a label, attempts to split this into its alpha/numeric parts.

@param	InOutLabel	The label to start with, this will only be modified if it ends in a number.
@param	OutIdx		The number which the string ends with, if any.

@return	true if the label ends with a number.
```

<a id="sym-1114399"></a>

## FActorLabelUtilities::SetActorLabelUnique

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3449 · prototype

```
UE_API void FActorLabelUtilities::SetActorLabelUnique(AActor * Actor,const FString & NewActorLabel,const FCachedActorLabels * InExistingActorLabels=nullptr)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125320)

Комментарий исходника

```
Assigns a new label to an actor. If the name exists it will be appended with a number to make it unique. Actor labels are only available in development builds.

@param	Actor					The actor to change the label of
@param	NewActorLabel			The new label string to assign to the actor.  If empty, the actor will have a default label.
@param	InExistingActorLabels	(optional) Pointer to a set of actor labels that are currently in use
```

<a id="sym-1114400"></a>

## FActorLabelUtilities::RenameExistingActor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3458 · prototype

```
UE_API void FActorLabelUtilities::RenameExistingActor(AActor * Actor,const FString & NewActorLabel,bool bMakeUnique=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125321)

Комментарий исходника

```
Does an explicit actor rename. In addition to changing the label this will also fix any soft references pointing to it 

@param	Actor					The actor to change the label of
@param	NewActorLabel			The new label string to assign to the actor.  If empty, the actor will have a default label.
@param	bMakeUnique				If true, it will call SetActorLabelUnique, if false it will use the exact label specified
```

<a id="sym-1114401"></a>

## FActorLabelUtilities::FActorLabelUtilities

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 3461 · function

```
FActorLabelUtilities::FActorLabelUtilities()
```

AST · строки 3461–3461

```
3461 Пустое тело функции.
```

<a id="sym-1114402"></a>

## UEditorPerProjectUserSettings::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorPerProjectUserSettings.h, строка 236 · prototype

```
UEditorPerProjectUserSettings::DECLARE_EVENT_OneParam(UEditorPerProjectUserSettings,FUserSettingChangedEvent,FName)
```

Явное объявление · строки 236–236

```
Объявляет событие. Аргументы объявления — (UEditorPerProjectUserSettings,FUserSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1114403"></a>

## UEditorPerProjectUserSettings::OnUserSettingChanged

Source/Editor/UnrealEd/Classes/Editor/EditorPerProjectUserSettings.h, строка 237 · function

```
FUserSettingChangedEvent & UEditorPerProjectUserSettings::OnUserSettingChanged()
```

Границы Ctags · строки 237–237

```
237 Возвращает UserSettingChangedEvent
```

<a id="sym-1114404"></a>

## UEditorPerProjectUserSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Editor/EditorPerProjectUserSettings.h, строка 241 · prototype

```
void UEditorPerProjectUserSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132898)

<a id="sym-1114405"></a>

## UEditorPerProjectUserSettings::PostInitProperties

Source/Editor/UnrealEd/Classes/Editor/EditorPerProjectUserSettings.h, строка 243 · prototype

```
void UEditorPerProjectUserSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132897)

<a id="sym-1114406"></a>

## UEditorPerformanceSettings::PostInitProperties

Source/Editor/UnrealEd/Classes/Editor/EditorPerformanceSettings.h, строка 164 · prototype

```
void UEditorPerformanceSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125747)

Комментарий исходника

```
UObject interface
```

<a id="sym-1114407"></a>

## UEditorPerformanceSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Editor/EditorPerformanceSettings.h, строка 165 · prototype

```
void UEditorPerformanceSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125748)

<a id="sym-1114408"></a>

## AGroupActor::PostLoad

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 38 · prototype

```
void AGroupActor::PostLoad()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128926)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1114409"></a>

## AGroupActor::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 39 · prototype

```
void AGroupActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128927)

<a id="sym-1114410"></a>

## AGroupActor::PostEditUndo

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 40 · prototype

```
void AGroupActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128928)

<a id="sym-1114411"></a>

## AGroupActor::IsEditorOnly

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 41 · function

```
bool AGroupActor::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1114412"></a>

## AGroupActor::PostActorCreated

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 45 · prototype

```
void AGroupActor::PostActorCreated()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128925)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1114413"></a>

## AGroupActor::SetIsTemporarilyHiddenInEditor

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 46 · prototype

```
void AGroupActor::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128936)

<a id="sym-1114414"></a>

## AGroupActor::GetActorBounds

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 47 · prototype

```
void AGroupActor::GetActorBounds(bool bOnlyCollidingComponents,FVector & Origin,FVector & BoxExtent,bool bIncludeFromChildActors) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128937)

<a id="sym-1114415"></a>

## AGroupActor::GetStreamingBounds

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 49 · prototype

```
void AGroupActor::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128938)

<a id="sym-1114416"></a>

## AGroupActor::IsSelected

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 54 · prototype

```
bool AGroupActor::IsSelected() const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128929)

Комментарий исходника

```
@todo document
```

<a id="sym-1114417"></a>

## AGroupActor::ForEachActorInGroup

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 60 · prototype

```
void AGroupActor::ForEachActorInGroup(TFunctionRef<void (AActor *,AGroupActor *)> InCallback)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128930)

Комментарий исходника

```
Enumerate all actors and subgroups for this group (includes this).
@param InCallback		The function to call for each actor
```

<a id="sym-1114418"></a>

## AGroupActor::ForEachMovableActorInGroup

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 67 · prototype

```
void AGroupActor::ForEachMovableActorInGroup(const UTypedElementSelectionSet * InSelectionSet,TFunctionRef<void (AActor *,AGroupActor *)> InCallback)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128933)

Комментарий исходника

```
Enumerate all actors and subgroups for this group that should be moved alongside this actor (includes this).
@param InSelectionSet	The selection set to use, or null to use the global selection set
@param InCallback		The function to call for each movable actor
```

<a id="sym-1114419"></a>

## AGroupActor::GroupApplyDelta

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 75 · prototype

```
void AGroupActor::GroupApplyDelta(const FVector & InDrag,const FRotator & InRot,const FVector & InScale)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128934)

Комментарий исходника

```
Apply given deltas to all actors and subgroups for this group.
@param	InDrag			Delta Transition
@param	InRot			Delta Rotation
@param	InScale			Delta Scale
```

<a id="sym-1114420"></a>

## AGroupActor::DrawBracketsForGroups

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 83 · prototype

```
void AGroupActor::DrawBracketsForGroups(class FPrimitiveDrawInterface * PDI,FViewport * Viewport,bool bMustBeSelected=true)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128941)

Комментарий исходника

```
Draw brackets around all selected groups
@param	PDI				FPrimitiveDrawInterface used to draw lines in active viewports
@param	Viewport		The viewport to draw brackets in.
@param	bMustBeSelected	Flag to only draw currently selected groups. Defaults to true.
```

<a id="sym-1114421"></a>

## AGroupActor::RemoveSubGroupsFromArray

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 89 · prototype

```
void AGroupActor::RemoveSubGroupsFromArray(TArray<AGroupActor * > & GroupArray)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128943)

Комментарий исходника

```
Changes the given array to remove any existing subgroups
@param	GroupArray	Array to remove subgroups from
```

<a id="sym-1114422"></a>

## AGroupActor::GetRootForActor

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 100 · prototype

```
AGroupActor * AGroupActor::GetRootForActor(AActor * InActor,bool bMustBeLocked=false,bool bMustBeSelected=false,bool bMustBeUnlocked=false,bool bMustBeUnselected=false)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128944)

Комментарий исходника

```
Returns the highest found root for the given actor or null if one is not found. Qualifications of root can be specified via optional parameters.
@param	InActor			Actor to find a group root for.
@param	bMustBeLocked	Flag designating to only return the topmost locked group.
@param	bMustBeSelected	Flag designating to only return the topmost selected group.
@param	bMustBeUnlocked		Flag designating to only return the topmost unlocked group.
@param	bMustBeUnselected	Flag designating to only return the topmost unselected group.
@return	The topmost group actor for this actor. Returns null if none exists using the given conditions.
```

<a id="sym-1114423"></a>

## AGroupActor::GetParentForActor

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 107 · prototype

```
AGroupActor * AGroupActor::GetParentForActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128945)

Комментарий исходника

```
Returns the direct parent for the actor or null if one is not found.
@param	InActor	Actor to find a group parent for.
@return	The direct parent for the given actor. Returns null if no group has this actor as a child.
```

<a id="sym-1114424"></a>

## AGroupActor::NumActiveGroups

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 115 · prototype

```
const int32 AGroupActor::NumActiveGroups(bool bSelected=false,bool bDeepSearch=true)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128946)

Комментарий исходника

```
Query to find how many active groups are currently in the editor.
@param	bSelected	Flag to only return currently selected groups (defaults to false).
@param	bDeepSearch	Flag to do a deep search when checking group selections (defaults to true).
@return	Number of active groups currently in the editor.
```

<a id="sym-1114425"></a>

## AGroupActor::AddSelectedActorsToSelectedGroup

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 120 · prototype

```
void AGroupActor::AddSelectedActorsToSelectedGroup()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128947)

Комментарий исходника

```
Adds selected ungrouped actors to a selected group. Does nothing if more than one group is selected.
```

<a id="sym-1114426"></a>

## AGroupActor::LockSelectedGroups

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 125 · prototype

```
void AGroupActor::LockSelectedGroups()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128948)

Комментарий исходника

```
Locks the lowest selected groups in the current selection.
```

<a id="sym-1114427"></a>

## AGroupActor::UnlockSelectedGroups

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 130 · prototype

```
void AGroupActor::UnlockSelectedGroups()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128949)

Комментарий исходника

```
Unlocks the highest locked parent groups for actors in the current selection.
```

<a id="sym-1114428"></a>

## AGroupActor::ToggleGroupMode

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 135 · prototype

```
void AGroupActor::ToggleGroupMode()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128950)

Комментарий исходника

```
Toggle group mode
```

<a id="sym-1114429"></a>

## AGroupActor::SelectGroupsInSelection

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 140 · prototype

```
void AGroupActor::SelectGroupsInSelection()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128951)

Комментарий исходника

```
Reselects any valid groups based on current editor selection
```

<a id="sym-1114430"></a>

## AGroupActor::Lock

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 145 · prototype

```
void AGroupActor::Lock()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128952)

Комментарий исходника

```
Lock this group and all subgroups.
```

<a id="sym-1114431"></a>

## AGroupActor::Unlock

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 150 · function

```
void AGroupActor::Unlock()
```

Выполняет присваивание bLocked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в bLocked значение false
```

<a id="sym-1114432"></a>

## AGroupActor::IsLocked

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 158 · function

```
bool AGroupActor::IsLocked() const
```

AST · строки 158–161

```
160 Возвращает bLocked
```

<a id="sym-1114433"></a>

## AGroupActor::Add

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 166 · prototype

```
void AGroupActor::Add(AActor & InActor)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128953)

Комментарий исходника

```
@param	InActor	Actor to add to this group
```

<a id="sym-1114434"></a>

## AGroupActor::Remove

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 172 · prototype

```
void AGroupActor::Remove(AActor & InActor)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128954)

Комментарий исходника

```
Removes the given actor from this group. If the group has no actors after this transaction, the group itself is removed.
@param	InActor	Actor to remove from this group
```

<a id="sym-1114435"></a>

## AGroupActor::Contains

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 178 · prototype

```
bool AGroupActor::Contains(AActor & InActor) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128956)

Комментарий исходника

```
@param InActor	Actor to search for
@return True if the group contains the given actor.
```

<a id="sym-1114436"></a>

## AGroupActor::HasSelectedActors

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 184 · prototype

```
bool AGroupActor::HasSelectedActors(bool bDeepSearch=true) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128957)

Комментарий исходника

```
@param bDeepSearch	Flag to check all subgroups as well. Defaults to true.
@return True if the group contains any selected actors.
```

<a id="sym-1114437"></a>

## AGroupActor::ClearAndRemove

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 189 · prototype

```
void AGroupActor::ClearAndRemove()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128958)

Комментарий исходника

```
Detaches all children (actors and subgroups) from this group and then removes it.
```

<a id="sym-1114438"></a>

## AGroupActor::CenterGroupLocation

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 194 · prototype

```
void AGroupActor::CenterGroupLocation()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128959)

Комментарий исходника

```
Sets this group's location to the center point based on current location of its children.
```

<a id="sym-1114439"></a>

## AGroupActor::GetGroupActors

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 200 · prototype

```
void AGroupActor::GetGroupActors(TArray<AActor * > & OutGroupActors,bool bRecurse=false) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128960)

Комментарий исходника

```
@param	OutGroupActors	Array to fill with all actors for this group.
@param	bRecurse		Flag to recurse and gather any actors in this group's subgroups.
```

<a id="sym-1114440"></a>

## AGroupActor::GetSubGroups

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 206 · prototype

```
void AGroupActor::GetSubGroups(TArray<AGroupActor * > & OutSubGroups,bool bRecurse=false) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128961)

Комментарий исходника

```
@param	OutSubGroups	Array to fill with all subgroups for this group.
@param	bRecurse	Flag to recurse and gather any subgroups in this group's subgroups.
```

<a id="sym-1114441"></a>

## AGroupActor::GetAllChildren

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 212 · prototype

```
void AGroupActor::GetAllChildren(TArray<AActor * > & OutChildren,bool bRecurse=false) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128962)

Комментарий исходника

```
@param	OutChildren	Array to fill with all children for this group.
@param	bRecurse	Flag to recurse and gather any children in this group's subgroups.
```

<a id="sym-1114442"></a>

## AGroupActor::GetActorNum

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 217 · prototype

```
int32 AGroupActor::GetActorNum() const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128963)

Комментарий исходника

```
@return The number of actors in the group.
```

<a id="sym-1114443"></a>

## AGroupActor::PostRemove

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 223 · prototype

```
void AGroupActor::PostRemove()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128955)

Комментарий исходника

```
Helper function for Remove() and ClearAndRemove() - cleans up actors when grouping is no longer needed
```

<a id="sym-1114444"></a>

## AGroupActor::SelectedGroupNeedsFixup

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 226 · prototype

```
bool AGroupActor::SelectedGroupNeedsFixup()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128965)

<a id="sym-1114445"></a>

## AGroupActor::FixupGroupActor

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 227 · prototype

```
void AGroupActor::FixupGroupActor()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128968)

<a id="sym-1114446"></a>

## GroupActorHelpers::ActorHasParentInGroup

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 233 · prototype

```
bool GroupActorHelpers::ActorHasParentInGroup(const AActor * Actor,const AGroupActor * GroupActor)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128931)

<a id="sym-1114447"></a>

## GroupActorHelpers::ActorHasParentInSelection

Source/Editor/UnrealEd/Classes/Editor/GroupActor.h, строка 234 · prototype

```
bool GroupActorHelpers::ActorHasParentInSelection(const AActor * Actor,FTypedElementListConstRef SelectionSet)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128932)

<a id="sym-1114448"></a>

## FPropertyEditorTestSubStruct::FPropertyEditorTestSubStruct

Source/Editor/UnrealEd/Classes/Editor/PropertyEditorTestObject.h, строка 120 · function

```
FPropertyEditorTestSubStruct::FPropertyEditorTestSubStruct()
```

AST · строки 120–125

```
121 Инициализирует — : FirstProperty( 7897789 ) , SecondProperty( 342432432 ) , CustomizedStructInsideUncustomizedStruct(ForceInitToZero)
124 Пустое тело функции.
```

<a id="sym-1114449"></a>

## FPropertyEditorTestBasicStruct::FPropertyEditorTestBasicStruct

Source/Editor/UnrealEd/Classes/Editor/PropertyEditorTestObject.h, строка 148 · function

```
FPropertyEditorTestBasicStruct::FPropertyEditorTestBasicStruct()
```

AST · строки 148–154

```
149 Инициализирует — : IntPropertyInsideAStruct( 0 ) , FloatPropertyInsideAStruct( 0.0f ) , ObjectPropertyInsideAStruct( nullptr ) , InnerStruct()
153 Пустое тело функции.
```

<a id="sym-1114450"></a>

## APropertyEditorTestActor::GetOptionsFunc

Source/Editor/UnrealEd/Classes/Editor/PropertyEditorTestObject.h, строка 901 · prototype

```
TArray<FString> APropertyEditorTestActor::GetOptionsFunc() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131914)

<a id="sym-1114451"></a>

## UPropertyEditorRowGeneratorTest::GenerateWidget

Source/Editor/UnrealEd/Classes/Editor/PropertyEditorTestObject.h, строка 914 · prototype

```
TSharedRef<SWidget> UPropertyEditorRowGeneratorTest::GenerateWidget()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131915)

<a id="sym-1114452"></a>

## UPropertyEditorRowGeneratorTest::OnRowsRefreshed

Source/Editor/UnrealEd/Classes/Editor/PropertyEditorTestObject.h, строка 917 · prototype

```
void UPropertyEditorRowGeneratorTest::OnRowsRefreshed()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131917)

<a id="sym-1114453"></a>

## UPropertyEditorRowGeneratorTest::GenerateListRow

Source/Editor/UnrealEd/Classes/Editor/PropertyEditorTestObject.h, строка 918 · prototype

```
TSharedRef<ITableRow> UPropertyEditorRowGeneratorTest::GenerateListRow(TSharedPtr<IDetailTreeNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131918)

<a id="sym-1114454"></a>

## FTemplateMapInfo::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Editor/TemplateMapInfo.h, строка 15 · prototype

```
FTemplateMapInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1114455"></a>

## FTemplateMapInfo::FTemplateMapInfo

Source/Editor/UnrealEd/Classes/Editor/TemplateMapInfo.h, строка 37 · function

```
FTemplateMapInfo::FTemplateMapInfo()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1114456"></a>

## UTransBuffer::Initialize

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 45 · prototype

```
void UTransBuffer::Initialize(SIZE_T InMaxMemory)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126031)

Комментарий исходника

```
Constructor.
```

<a id="sym-1114457"></a>

## UTransBuffer::CheckState

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 52 · prototype

```
void UTransBuffer::CheckState() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126058)

Комментарий исходника

```
Validates the state of the transaction buffer.
```

<a id="sym-1114458"></a>

## UTransBuffer::AddReferencedObjects

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 53 · prototype

```
void UTransBuffer::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126038)

<a id="sym-1114459"></a>

## UTransBuffer::Serialize

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 59 · prototype

```
void UTransBuffer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126032)

<a id="sym-1114460"></a>

## UTransBuffer::FinishDestroy

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 60 · prototype

```
void UTransBuffer::FinishDestroy()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126033)

<a id="sym-1114461"></a>

## UTransBuffer::OnObjectsReinstanced

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 66 · prototype

```
void UTransBuffer::OnObjectsReinstanced(const TMap<UObject *,UObject * > & OldToNewInstances)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126034)

<a id="sym-1114462"></a>

## UTransBuffer::BeginInternal

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 70 · function

```
int32 UTransBuffer::BeginInternal(const TCHAR * SessionContext,const FText & Description)
```

AST · строки 70–142

```
72 Объявляет — int32 Result = INDEX_NONE;
73 Вызывает CheckState()
74 Если (ensure(!GIsTransacting))
76   Записывает в Result значение ActiveCount
77   Если (ActiveCount++ == 0)
80     Если (UndoCount > 0)
82       Вызывает RemovedTransactions.Reserve(UndoCount)
84       Цикл — for (int32 i = UndoBuffer.Num() - UndoCount; i < UndoBuffer.Num(); ++i)
86         Вызывает RemovedTransactions.Add(UndoBuffer[i])
89       Вызывает UndoBuffer.RemoveAt(UndoBuffer.Num() - UndoCount, UndoCount, EAllowShrinking::No)
92     Иначе
94       Объявляет — int32 TransactionsToRemove = 0;
97       Объявляет — SIZE_T AccumulatedBufferDataSize = GetUndoSize();
99       Если (AccumulatedBufferDataSize >= MaxMemory)
102         Цикл — for (int32 i = 0; i < UndoBuffer.Num() && AccumulatedBufferDataSize >= MaxMemory; i++)
104           Если (AccumulatedBufferDataSize >= MaxMemory)
106             Обновляет AccumulatedBufferDataSize операцией -= с UndoBuffer[i]->DataSize()
107             Операция — ++TransactionsToRemove
112       Если (TransactionsToRemove > 0)
114         Вызывает RemovedTransactions.Reserve(TransactionsToRemove)
116         Цикл — for (int32 i = 0; i < TransactionsToRemove; ++i)
118           Вызывает RemovedTransactions.Add(UndoBuffer[i])
121         Вызывает UndoBuffer.RemoveAt(0, TransactionsToRemove, EAllowShrinking::No)
126     Записывает в PreviousUndoCount значение UndoCount
127     Записывает в UndoCount значение 0
130     Вызывает UndoBuffer.Emplace(MakeShareable(new TTransaction(SessionContext, Description, 1)))
131     Записывает в GUndo значение &UndoBuffer.Last().Get()
133     Вызывает GUndo->BeginOperation()
134     Вызывает TransactionStateChangedDelegate.Broadcast(GUndo->GetContext(), ETransactionStateEventType::TransactionStarted)
135     Вызывает UndoBufferChangedDelegate.Broadcast()
137   Объявляет — const int32 PriorRecordsCount = (Result > 0 ? ActiveRecordCounts[Result - 1] : 0);
138   Вызывает ActiveRecordCounts.Add(UndoBuffer.Last()->GetRecordCount() - PriorRecordsCount)
139   Вызывает CheckState()
141 Возвращает Result
```

<a id="sym-1114463"></a>

## UTransBuffer::Begin

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 148 · prototype

```
int32 UTransBuffer::Begin(const TCHAR * SessionContext,const FText & Description)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126039)

<a id="sym-1114464"></a>

## UTransBuffer::End

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 149 · prototype

```
int32 UTransBuffer::End()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126040)

<a id="sym-1114465"></a>

## UTransBuffer::Cancel

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 150 · prototype

```
void UTransBuffer::Cancel(int32 StartIndex=0)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126042)

<a id="sym-1114466"></a>

## UTransBuffer::Reset

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 151 · prototype

```
void UTransBuffer::Reset(const FText & Reason)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126041)

<a id="sym-1114467"></a>

## UTransBuffer::CanUndo

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 152 · prototype

```
bool UTransBuffer::CanUndo(FText * Text=NULL)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126043)

<a id="sym-1114468"></a>

## UTransBuffer::CanRedo

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 153 · prototype

```
bool UTransBuffer::CanRedo(FText * Text=NULL)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126044)

<a id="sym-1114469"></a>

## UTransBuffer::GetQueueLength

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 154 · function

```
int32 UTransBuffer::GetQueueLength() const
```

Возвращает результат UndoBuffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает UndoBuffer.Num()
```

<a id="sym-1114470"></a>

## UTransBuffer::FindTransactionIndex

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 155 · prototype

```
int32 UTransBuffer::FindTransactionIndex(const FGuid & TransactionId) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126045)

<a id="sym-1114471"></a>

## UTransBuffer::GetTransaction

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 156 · prototype

```
const FTransaction * UTransBuffer::GetTransaction(int32 QueueIndex) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126046)

<a id="sym-1114472"></a>

## UTransBuffer::GetUndoContext

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 157 · prototype

```
FTransactionContext UTransBuffer::GetUndoContext(bool bCheckWhetherUndoPossible=true)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126047)

<a id="sym-1114473"></a>

## UTransBuffer::GetUndoSize

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 158 · prototype

```
SIZE_T UTransBuffer::GetUndoSize() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126057)

<a id="sym-1114474"></a>

## UTransBuffer::GetUndoCount

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 159 · function

```
int32 UTransBuffer::GetUndoCount() const
```

AST · строки 159–159

```
159 Возвращает UndoCount
```

<a id="sym-1114475"></a>

## UTransBuffer::GetRedoContext

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 160 · prototype

```
FTransactionContext UTransBuffer::GetRedoContext()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126048)

<a id="sym-1114476"></a>

## UTransBuffer::SetUndoBarrier

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 161 · prototype

```
void UTransBuffer::SetUndoBarrier()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126049)

<a id="sym-1114477"></a>

## UTransBuffer::RemoveUndoBarrier

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 162 · prototype

```
void UTransBuffer::RemoveUndoBarrier()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126050)

<a id="sym-1114478"></a>

## UTransBuffer::ClearUndoBarriers

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 163 · prototype

```
void UTransBuffer::ClearUndoBarriers()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126051)

<a id="sym-1114479"></a>

## UTransBuffer::GetCurrentUndoBarrier

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 164 · prototype

```
int32 UTransBuffer::GetCurrentUndoBarrier() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126052)

<a id="sym-1114480"></a>

## UTransBuffer::Undo

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 165 · prototype

```
bool UTransBuffer::Undo(bool bCanRedo=true)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126053)

<a id="sym-1114481"></a>

## UTransBuffer::Redo

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 166 · prototype

```
bool UTransBuffer::Redo()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126054)

<a id="sym-1114482"></a>

## UTransBuffer::EnableObjectSerialization

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 167 · prototype

```
bool UTransBuffer::EnableObjectSerialization()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126055)

<a id="sym-1114483"></a>

## UTransBuffer::DisableObjectSerialization

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 168 · prototype

```
bool UTransBuffer::DisableObjectSerialization()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126056)

<a id="sym-1114484"></a>

## UTransBuffer::IsObjectSerializationEnabled

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 169 · function

```
bool UTransBuffer::IsObjectSerializationEnabled()
```

Результат определяет оператор == для левого операнда DisallowObjectSerialization и правого операнда 0.

AST · строки 169–169

```
169 Возвращает DisallowObjectSerialization == 0
```

<a id="sym-1114485"></a>

## UTransBuffer::SetPrimaryUndoObject

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 170 · prototype

```
void UTransBuffer::SetPrimaryUndoObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126059)

<a id="sym-1114486"></a>

## UTransBuffer::IsObjectInTransactionBuffer

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 171 · prototype

```
bool UTransBuffer::IsObjectInTransactionBuffer(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126060)

<a id="sym-1114487"></a>

## UTransBuffer::IsObjectTransacting

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 172 · prototype

```
bool UTransBuffer::IsObjectTransacting(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126061)

<a id="sym-1114488"></a>

## UTransBuffer::ContainsPieObjects

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 173 · prototype

```
bool UTransBuffer::ContainsPieObjects() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126062)

<a id="sym-1114489"></a>

## UTransBuffer::IsActive

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 174 · function

```
bool UTransBuffer::IsActive()
```

Результат определяет оператор > для левого операнда ActiveCount и правого операнда 0.

AST · строки 174–177

```
176 Возвращает ActiveCount > 0
```

<a id="sym-1114490"></a>

## UTransBuffer::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 188 · function

```
UTransBuffer::DECLARE_EVENT_TwoParams(UTransBuffer,FOnTransactorTransactionStateChanged,const FTransactionContext &,ETransactionStateEventType)
```

Границы Ctags · строки 188–192

```
191 Возвращает TransactionStateChangedDelegate
```

<a id="sym-1114491"></a>

## UTransBuffer::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 201 · function

```
UTransBuffer::DECLARE_EVENT_OneParam(UTransBuffer,FOnTransactorBeforeRedoUndo,const FTransactionContext &)
```

Границы Ctags · строки 201–205

```
204 Возвращает BeforeRedoUndoDelegate
```

<a id="sym-1114492"></a>

## UTransBuffer::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 214 · function

```
UTransBuffer::DECLARE_EVENT_TwoParams(UTransBuffer,FOnTransactorRedo,const FTransactionContext &,bool)
```

Границы Ctags · строки 214–218

```
217 Возвращает RedoDelegate
```

<a id="sym-1114493"></a>

## UTransBuffer::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 227 · function

```
UTransBuffer::DECLARE_EVENT_TwoParams(UTransBuffer,FOnTransactorUndo,const FTransactionContext &,bool)
```

Границы Ctags · строки 227–231

```
230 Возвращает UndoDelegate
```

<a id="sym-1114494"></a>

## UTransBuffer::DECLARE_EVENT

Source/Editor/UnrealEd/Classes/Editor/TransBuffer.h, строка 240 · function

```
UTransBuffer::DECLARE_EVENT(UTransBuffer,FOnTransactorUndoBufferChanged)
```

Границы Ctags · строки 240–244

```
243 Возвращает UndoBufferChangedDelegate
```

<a id="sym-1114495"></a>

## FTransaction::FObjectRecord::FSerializedObject::SetObject

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 54 · function

```
void FTransaction::FObjectRecord::FSerializedObject::SetObject(const UObject * InObject)
```

AST · строки 54–59

```
56 Вызывает ObjectId.SetObject(InObject)
57 Записывает в ObjectFlags значение InObject->GetFlags()
58 Записывает в ObjectAnnotation значение InObject->FindOrCreateTransactionAnnotation()
```

<a id="sym-1114496"></a>

## FTransaction::FObjectRecord::FSerializedObject::Reset

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 61 · function

```
void FTransaction::FObjectRecord::FSerializedObject::Reset()
```

AST · строки 61–68

```
63 Вызывает UE::Transaction::FSerializedObject::Reset()
64 Вызывает ObjectId.Reset()
65 Записывает в ObjectFlags значение RF_NoFlags
66 Вызывает ObjectAnnotation.Reset()
67 Записывает в PendingKillChange значение EPendingKillChange::None
```

<a id="sym-1114497"></a>

## FTransaction::FObjectRecord::FSerializedObject::Swap

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 70 · function

```
void FTransaction::FObjectRecord::FSerializedObject::Swap(FSerializedObject & Other)
```

AST · строки 70–77

```
72 Вызывает UE::Transaction::FSerializedObject::Swap(Other)
73 Вызывает ObjectId.Swap(Other.ObjectId)
74 Вызывает Exchange(ObjectFlags, Other.ObjectFlags)
75 Вызывает Exchange(ObjectAnnotation, Other.ObjectAnnotation)
76 Вызывает Exchange(PendingKillChange, Other.PendingKillChange)
```

<a id="sym-1114498"></a>

## FTransaction::FObjectRecord::FObjectRecord

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 140 · prototype

```
FTransaction::FObjectRecord::FObjectRecord()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1114499"></a>

## FTransaction::FObjectRecord::FObjectRecord

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 141 · prototype

```
FTransaction::FObjectRecord::FObjectRecord(FTransaction * Owner,UObject * InObject,TUniquePtr<FChange> InCustomChange,FScriptArray * InArray,int32 InIndex,int32 InCount,int32 InOper,int32 InElementSize,uint32 InElementAlignment,STRUCT_DC InDefaultConstructor,STRUCT_AR InSerializer,STRUCT_DTOR InDestructor)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125987)

<a id="sym-1114500"></a>

## FTransaction::FObjectRecord::FObjectRecord

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 145 · prototype

```
FTransaction::FObjectRecord::FObjectRecord(const FObjectRecord &)
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1114501"></a>

## FTransaction::FObjectRecord::operator =

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 146 · prototype

```
FObjectRecord & FTransaction::FObjectRecord::operator =(const FObjectRecord &)
```

Явное объявление · строки 146–146

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1114502"></a>

## FTransaction::FObjectRecord::GetDiffableObject

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 149 · prototype

```
UE::Transaction::FDiffableObject FTransaction::FObjectRecord::GetDiffableObject(TArrayView<const FProperty * > PropertiesToSerialize=TArrayView<const FProperty * > (),UE::Transaction::DiffUtil::EGetDiffableObjectMode ObjectSerializationMode=UE::Transaction::DiffUtil::EGetDiffableObjectMode::SerializeObject) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125988)

<a id="sym-1114503"></a>

## FTransaction::FObjectRecord::SerializeContents

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 152 · prototype

```
void FTransaction::FObjectRecord::SerializeContents(FArchive & Ar,int32 InOper) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125990)

Комментарий исходника

```
Functions.
```

<a id="sym-1114504"></a>

## FTransaction::FObjectRecord::SerializeObject

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 153 · prototype

```
void FTransaction::FObjectRecord::SerializeObject(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125991)

<a id="sym-1114505"></a>

## FTransaction::FObjectRecord::Restore

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 154 · prototype

```
void FTransaction::FObjectRecord::Restore(FTransaction * Owner)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125992)

<a id="sym-1114506"></a>

## FTransaction::FObjectRecord::Save

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 155 · prototype

```
void FTransaction::FObjectRecord::Save(FTransaction * Owner)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125993)

<a id="sym-1114507"></a>

## FTransaction::FObjectRecord::Load

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 156 · prototype

```
void FTransaction::FObjectRecord::Load(FTransaction * Owner)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125994)

<a id="sym-1114508"></a>

## FTransaction::FObjectRecord::Finalize

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 157 · prototype

```
void FTransaction::FObjectRecord::Finalize(FTransaction * Owner,UE::Transaction::DiffUtil::FDiffableObjectArchetypeCache & ArchetypeCache,TSharedPtr<ITransactionObjectAnnotation> & OutFinalizedObjectAnnotation)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125995)

<a id="sym-1114509"></a>

## FTransaction::FObjectRecord::Snapshot

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 158 · prototype

```
void FTransaction::FObjectRecord::Snapshot(FTransaction * Owner,UE::Transaction::DiffUtil::FDiffableObjectArchetypeCache & ArchetypeCache,TArrayView<const FProperty * > Properties)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125996)

<a id="sym-1114510"></a>

## FTransaction::FObjectRecord::AddReferencedObjects

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 161 · prototype

```
void FTransaction::FObjectRecord::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126004)

Комментарий исходника

```
Used by GC to collect referenced objects.
```

<a id="sym-1114511"></a>

## FTransaction::FObjectRecord::ContainsPieObject

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 164 · prototype

```
bool FTransaction::FObjectRecord::ContainsPieObject() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126006)

Комментарий исходника

```
@return True if this record contains a reference to a pie object
```

<a id="sym-1114512"></a>

## FTransaction::FObjectRecord::HasChanges

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 167 · prototype

```
bool FTransaction::FObjectRecord::HasChanges() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126008)

Комментарий исходника

```
@return true if the record has a delta change or a custom change
```

<a id="sym-1114513"></a>

## FTransaction::FObjectRecord::HasExpired

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 170 · prototype

```
bool FTransaction::FObjectRecord::HasExpired() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126009)

Комментарий исходника

```
@return true if the record has a custom change and the change has expired
```

<a id="sym-1114514"></a>

## FTransaction::FObjectRecord::FReader::FReader

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 176 · function

```
FTransaction::FObjectRecord::FReader::FReader(FTransaction * InOwner,const FSerializedObject & InSerializedObject,bool bWantBinarySerialization)
```

AST · строки 176–186

```
181 Инициализирует — : UE::Transaction::FSerializedObjectDataReader(InSerializedObject) , Owner(InOwner)
184 Вызывает this->SetWantBinaryPropertySerialization(bWantBinarySerialization)
185 Вызывает this->SetIsTransacting(true)
```

<a id="sym-1114515"></a>

## FTransaction::FObjectRecord::FReader::Preload

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 189 · function

```
void FTransaction::FObjectRecord::FReader::Preload(UObject * InObject)
```

AST · строки 189–205

```
191 Если (Owner)
193   Если (const FObjectRecords* ObjectRecords = Owner->ObjectRecordsMap.Find(UE::Transaction::FPersistentObjectRef(InObject)))
195     Перебор — for (FObjectRecord* Record : ObjectRecords->Records)
197       Вызывает checkSlow(Record->Object.Get() == InObject)
198       Если (!Record->CustomChange)
200         Вызывает Record->Restore(Owner)
```

<a id="sym-1114516"></a>

## FTransaction::FObjectRecord::FWriter::FWriter

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 215 · function

```
FTransaction::FObjectRecord::FWriter::FWriter(FSerializedObject & InSerializedObject,bool bWantBinarySerialization)
```

AST · строки 215–223

```
219 Инициализирует — : UE::Transaction::FSerializedObjectDataWriter(InSerializedObject)
221 Вызывает this->SetWantBinaryPropertySerialization(bWantBinarySerialization)
222 Вызывает this->SetIsTransacting(true)
```

<a id="sym-1114517"></a>

## FTransaction::FObjectRecords::FObjectRecords

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 231 · function

```
FTransaction::FObjectRecords::FObjectRecords()
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-1114518"></a>

## FTransaction::operator <<

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 233 · function

```
FArchive & FTransaction::operator <<(FArchive & Ar,FObjectRecords & ObjectRecords)
```

Границы Ctags · строки 233–244

```
235 Операция — Ar << ObjectRecords.SaveCount
237 Если (Ar.IsLoading())
240   Вызывает ObjectRecords.Records.Empty()
243 Возвращает Ar
```

<a id="sym-1114519"></a>

## FTransaction::FPackageRecord::FPackageRecord

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 254 · function

```
FTransaction::FPackageRecord::FPackageRecord()
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-1114520"></a>

## FTransaction::operator <<

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 256 · function

```
FArchive & FTransaction::operator <<(FArchive & Ar,FPackageRecord & PackageRecord)
```

Границы Ctags · строки 256–261

```
258 Операция — Ar << PackageRecord.DirtyFenceCount
259 Операция — Ar << PackageRecord.bWasDirty
260 Возвращает Ar
```

<a id="sym-1114521"></a>

## FTransaction::FChangedObjectValue::FChangedObjectValue

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 308 · prototype

```
FTransaction::FChangedObjectValue::FChangedObjectValue()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1114522"></a>

## FTransaction::FChangedObjectValue::FChangedObjectValue

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 310 · function

```
FTransaction::FChangedObjectValue::FChangedObjectValue(const int32 InRecordIndex,const TSharedPtr<ITransactionObjectAnnotation> & InAnnotation,const TSharedPtr<ITransactionObjectAnnotation> & InAnnotationSnapshot=nullptr)
```

AST · строки 310–315

```
311 Инициализирует — : Annotation(InAnnotation) , AnnotationSnapshot(InAnnotationSnapshot) , RecordIndex(InRecordIndex)
314 Пустое тело функции.
```

<a id="sym-1114523"></a>

## FTransaction::FTransaction

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 330 · function

```
FTransaction::FTransaction(const TCHAR * InContext=nullptr,const FText & InTitle=FText (),bool bInFlip=false)
```

AST · строки 330–336

```
331 Инициализирует — : Id( FGuid::NewGuid() ) , Title( InTitle ) , Context( InContext ) , bFlip(bInFlip)
335 Пустое тело функции.
```

<a id="sym-1114524"></a>

## FTransaction::~FTransaction

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 338 · prototype

```
FTransaction::~FTransaction()
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1114525"></a>

## FTransaction::FTransaction

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 342 · prototype

```
FTransaction::FTransaction(const FTransaction &)
```

Явное объявление · строки 342–342

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1114526"></a>

## FTransaction::operator =

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 343 · prototype

```
FTransaction & FTransaction::operator =(const FTransaction &)
```

Явное объявление · строки 343–343

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1114527"></a>

## FTransaction::SavePackage

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 345 · prototype

```
void FTransaction::SavePackage(UPackage * Package)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126011)

<a id="sym-1114528"></a>

## FTransaction::SaveObject

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 350 · prototype

```
void FTransaction::SaveObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126012)

Комментарий исходника

```
FTransactionBase interface.
```

<a id="sym-1114529"></a>

## FTransaction::SaveArray

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 351 · prototype

```
void FTransaction::SaveArray(UObject * Object,FScriptArray * Array,int32 Index,int32 Count,int32 Oper,int32 ElementSize,uint32 ElementAlignment,STRUCT_DC DefaultConstructor,STRUCT_AR Serializer,STRUCT_DTOR Destructor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126013)

<a id="sym-1114530"></a>

## FTransaction::StoreUndo

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 352 · prototype

```
void FTransaction::StoreUndo(UObject * Object,TUniquePtr<FChange> UndoChange)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126014)

<a id="sym-1114531"></a>

## FTransaction::SetPrimaryObject

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 353 · prototype

```
void FTransaction::SetPrimaryObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126015)

<a id="sym-1114532"></a>

## FTransaction::SnapshotObject

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 354 · prototype

```
void FTransaction::SnapshotObject(UObject * InObject,TArrayView<const FProperty * > Properties)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126016)

<a id="sym-1114533"></a>

## FTransaction::ContainsObject

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 355 · prototype

```
bool FTransaction::ContainsObject(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126017)

<a id="sym-1114534"></a>

## FTransaction::BeginOperation

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 358 · prototype

```
void FTransaction::BeginOperation()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126018)

Комментарий исходника

```
BeginOperation should be called when a transaction or undo/redo starts
```

<a id="sym-1114535"></a>

## FTransaction::EndOperation

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 361 · prototype

```
void FTransaction::EndOperation()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126019)

Комментарий исходника

```
EndOperation should be called when a transaction is finalized or canceled or undo/redo ends
```

<a id="sym-1114536"></a>

## FTransaction::Apply

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 366 · prototype

```
void FTransaction::Apply()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126020)

Комментарий исходника

```
Enacts the transaction.
```

<a id="sym-1114537"></a>

## FTransaction::Finalize

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 371 · prototype

```
void FTransaction::Finalize()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126023)

Комментарий исходника

```
Finalize the transaction (try and work out what's changed).
```

<a id="sym-1114538"></a>

## FTransaction::GetContext

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 376 · function

```
FTransactionContext FTransaction::GetContext() const
```

Возвращает результат FTransactionContext с аргументами Id, OperationId, Title, *Context, PrimaryObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает FTransactionContext(Id, OperationId, Title, *Context, PrimaryObject)
```

<a id="sym-1114539"></a>

## FTransaction::IsTransient

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 382 · prototype

```
bool FTransaction::IsTransient() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125998)

Комментарий исходника

```
@return true if the transaction is transient.
```

<a id="sym-1114540"></a>

## FTransaction::ContainsPieObjects

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 385 · prototype

```
bool FTransaction::ContainsPieObjects() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125999)

Комментарий исходника

```
@return True if this record contains a reference to a pie object
```

<a id="sym-1114541"></a>

## FTransaction::HasExpired

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 388 · prototype

```
bool FTransaction::HasExpired() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1126000)

Комментарий исходника

```
@return true if the transaction contains custom changes and all the changes have expired
```

<a id="sym-1114542"></a>

## FTransaction::GetTransactionType

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 392 · function

```
const TCHAR * FTransaction::GetTransactionType() const
```

Возвращает результат TEXT с аргументами "FTransaction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает TEXT("FTransaction")
```

<a id="sym-1114543"></a>

## FTransaction::DataSize

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 398 · prototype

```
SIZE_T FTransaction::DataSize() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126025)

Комментарий исходника

```
FTransaction interface.
```

<a id="sym-1114544"></a>

## FTransaction::GetId

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 401 · function

```
FGuid FTransaction::GetId() const
```

AST · строки 401–404

```
403 Возвращает Id
```

<a id="sym-1114545"></a>

## FTransaction::GetOperationId

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 407 · function

```
FGuid FTransaction::GetOperationId() const
```

AST · строки 407–410

```
409 Возвращает OperationId
```

<a id="sym-1114546"></a>

## FTransaction::GetTitle

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 413 · function

```
FText FTransaction::GetTitle() const
```

AST · строки 413–416

```
415 Возвращает Title
```

<a id="sym-1114547"></a>

## FTransaction::GetDescription

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 419 · function

```
FText FTransaction::GetDescription() const
```

AST · строки 419–437

```
421 Объявляет — FString ConcatenatedRecords;
422 Перебор — for (const FObjectRecord& Record : Records)
424   Если (Record.CustomChange.IsValid())
426     Если (ConcatenatedRecords.Len())
428       Обновляет ConcatenatedRecords операцией += с TEXT("\n")
430     Обновляет ConcatenatedRecords операцией += с Record.CustomChange->ToString()
434 Возвращает ConcatenatedRecords.IsEmpty() ? GetTitle() : FText::FromString(ConcatenatedRecords)
```

<a id="sym-1114548"></a>

## operator <<

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 440 · function

```
FArchive & operator <<(FArchive & Ar,FTransaction & T)
```

Границы Ctags · строки 440–460

```
442 Операция — Ar << T.Records << T.ObjectRecordsMap << T.PackageRecordMap << T.Id << T.Title << T.Context << T.PrimaryObject
444 Если (Ar.IsLoading())
447   Перебор — for (FObjectRecord& Record : T.Records)
449     Если (!Record.Array)
452       Объявляет — FObjectRecords& ObjectRecords = T.ObjectRecordsMap.FindChecked(Record.Object);
454       Вызывает ObjectRecords.Records.Add(&Record)
459 Возвращает Ar
```

<a id="sym-1114549"></a>

## operator <<

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 463 · function

```
FArchive & operator <<(FArchive & Ar,TSharedRef<FTransaction> & SharedT)
```

Границы Ctags · строки 463–466

```
465 Возвращает Ar << SharedT.Get()
```

<a id="sym-1114550"></a>

## FTransaction::AddReferencedObjects

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 469 · prototype

```
void FTransaction::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126010)

Комментарий исходника

```
Used by GC to collect referenced objects.
```

<a id="sym-1114551"></a>

## FTransaction::GetTransactionObjects

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 475 · prototype

```
void FTransaction::GetTransactionObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126026)

Комментарий исходника

```
Get all the objects that are part of this transaction.
@param	Objects		[out] Receives the object list.  Previous contents are cleared.
```

<a id="sym-1114552"></a>

## FTransaction::GetRecordCount

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 476 · prototype

```
int32 FTransaction::GetRecordCount() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125997)

<a id="sym-1114553"></a>

## FTransaction::GetPrimaryObject

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 478 · function

```
const UObject * FTransaction::GetPrimaryObject() const
```

AST · строки 478–478

```
478 Возвращает PrimaryObject
```

<a id="sym-1114554"></a>

## FTransaction::IsObjectTransacting

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 481 · prototype

```
bool FTransaction::IsObjectTransacting(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126001)

Комментарий исходника

```
Checks if a specific object is in the transaction currently underway
```

<a id="sym-1114555"></a>

## FTransaction::DumpObjectMap

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 486 · prototype

```
void FTransaction::DumpObjectMap(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126002)

Комментарий исходника

```
Outputs the contents of the ObjectMap to the specified output device.
```

<a id="sym-1114556"></a>

## FTransaction::GenerateDiff

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 491 · prototype

```
FTransactionDiff FTransaction::GenerateDiff() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126027)

Комментарий исходника

```
Create a map that holds information about objects of a given transaction compared to the current state of the object.
```

<a id="sym-1114557"></a>

## FTransaction::GetHistoricDiff

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 496 · prototype

```
FTransactionDiff FTransaction::GetHistoricDiff() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126028)

Комментарий исходника

```
Create a map that holds information about objects of a given transaction compared to their previous state the last time this transaction was applied to those objects (via PostTransacted).
```

<a id="sym-1114558"></a>

## FTransaction::PostTransactAndSaveHistoricDiff

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 499 · prototype

```
void FTransaction::PostTransactAndSaveHistoricDiff(UObject * Obj,FTransactionObjectEvent && TransactionEvent)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126029)

<a id="sym-1114559"></a>

## UTransactor::Begin

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 526 · prototype

```
int32 UTransactor::Begin(const TCHAR * SessionContext,const FText & Description)
```

Явное объявление · строки 526–526

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114560"></a>

## UTransactor::End

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 535 · prototype

```
int32 UTransactor::End()
```

Явное объявление · строки 535–535

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114561"></a>

## UTransactor::Cancel

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 542 · prototype

```
void UTransactor::Cancel(int32 StartIndex=0)
```

Явное объявление · строки 542–542

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114562"></a>

## UTransactor::Reset

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 547 · prototype

```
void UTransactor::Reset(const FText & Reason)
```

Явное объявление · строки 547–547

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114563"></a>

## UTransactor::IsActive

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 553 · prototype

```
bool UTransactor::IsActive()
```

Явное объявление · строки 553–553

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114564"></a>

## UTransactor::CanUndo

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 562 · prototype

```
bool UTransactor::CanUndo(FText * Text=nullptr)
```

Явное объявление · строки 562–562

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114565"></a>

## UTransactor::CanRedo

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 571 · prototype

```
bool UTransactor::CanRedo(FText * Text=nullptr)
```

Явное объявление · строки 571–571

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114566"></a>

## UTransactor::GetQueueLength

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 578 · prototype

```
int32 UTransactor::GetQueueLength() const
```

Явное объявление · строки 578–578

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114567"></a>

## UTransactor::FindTransactionIndex

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 587 · prototype

```
int32 UTransactor::FindTransactionIndex(const FGuid & TransactionId) const
```

Явное объявление · строки 587–587

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114568"></a>

## UTransactor::GetTransaction

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 596 · prototype

```
const FTransaction * UTransactor::GetTransaction(int32 QueueIndex) const
```

Явное объявление · строки 596–596

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114569"></a>

## UTransactor::GetUndoContext

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 606 · prototype

```
FTransactionContext UTransactor::GetUndoContext(bool bCheckWhetherUndoPossible=true)
```

Явное объявление · строки 606–606

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114570"></a>

## UTransactor::GetUndoSize

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 613 · prototype

```
SIZE_T UTransactor::GetUndoSize() const
```

Явное объявление · строки 613–613

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114571"></a>

## UTransactor::GetUndoCount

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 620 · prototype

```
int32 UTransactor::GetUndoCount() const
```

Явное объявление · строки 620–620

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114572"></a>

## UTransactor::GetRedoContext

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 628 · prototype

```
FTransactionContext UTransactor::GetRedoContext()
```

Явное объявление · строки 628–628

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114573"></a>

## UTransactor::SetUndoBarrier

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 634 · prototype

```
void UTransactor::SetUndoBarrier()
```

Явное объявление · строки 634–634

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114574"></a>

## UTransactor::RemoveUndoBarrier

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 639 · prototype

```
void UTransactor::RemoveUndoBarrier()
```

Явное объявление · строки 639–639

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114575"></a>

## UTransactor::ClearUndoBarriers

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 644 · prototype

```
void UTransactor::ClearUndoBarriers()
```

Явное объявление · строки 644–644

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114576"></a>

## UTransactor::GetCurrentUndoBarrier

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 649 · prototype

```
int32 UTransactor::GetCurrentUndoBarrier() const
```

Явное объявление · строки 649–649

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114577"></a>

## UTransactor::Undo

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 658 · prototype

```
bool UTransactor::Undo(bool bCanRedo=true)
```

Явное объявление · строки 658–658

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114578"></a>

## UTransactor::Redo

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 665 · prototype

```
bool UTransactor::Redo()
```

Явное объявление · строки 665–665

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114579"></a>

## UTransactor::EnableObjectSerialization

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 672 · function

```
bool UTransactor::EnableObjectSerialization()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 672–672

```
672 Возвращает false
```

<a id="sym-1114580"></a>

## UTransactor::DisableObjectSerialization

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 679 · function

```
bool UTransactor::DisableObjectSerialization()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 679–679

```
679 Возвращает false
```

<a id="sym-1114581"></a>

## UTransactor::IsObjectSerializationEnabled

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 684 · function

```
bool UTransactor::IsObjectSerializationEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 684–684

```
684 Возвращает false
```

<a id="sym-1114582"></a>

## UTransactor::SetPrimaryUndoObject

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 689 · prototype

```
void UTransactor::SetPrimaryUndoObject(UObject * Object)
```

Явное объявление · строки 689–689

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114583"></a>

## UTransactor::IsObjectInTransactionBuffer

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 692 · function

```
bool UTransactor::IsObjectInTransactionBuffer(const UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 692–692

```
692 Возвращает false
```

<a id="sym-1114584"></a>

## UTransactor::IsObjectTransacting

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 695 · prototype

```
bool UTransactor::IsObjectTransacting(const UObject * Object) const
```

Явное объявление · строки 695–695

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1114585"></a>

## UTransactor::ContainsPieObjects

Source/Editor/UnrealEd/Classes/Editor/Transactor.h, строка 698 · function

```
bool UTransactor::ContainsPieObjects() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 698–698

```
698 Возвращает false
```

<a id="sym-1114586"></a>

## FClassMoveInfo::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 57 · prototype

```
FClassMoveInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1114587"></a>

## FClassMoveInfo::FClassMoveInfo

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 76 · function

```
FClassMoveInfo::FClassMoveInfo()
```

AST · строки 76–79

```
77 Инициализирует — : bActive(false)
78 Пустое тело функции.
```

<a id="sym-1114588"></a>

## UUnrealEdEngine::~UUnrealEdEngine

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 163 · prototype

```
UUnrealEdEngine::~UUnrealEdEngine()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135247)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1114589"></a>

## UUnrealEdEngine::FinishDestroy

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 164 · prototype

```
void UUnrealEdEngine::FinishDestroy()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135248)

<a id="sym-1114590"></a>

## UUnrealEdEngine::Serialize

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 165 · prototype

```
void UUnrealEdEngine::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135284)

<a id="sym-1114591"></a>

## UUnrealEdEngine::NotifyPreChange

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 169 · prototype

```
void UUnrealEdEngine::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125425)

Комментарий исходника

```
~ Begin FNotify Interface.
```

<a id="sym-1114592"></a>

## UUnrealEdEngine::NotifyPostChange

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 170 · prototype

```
void UUnrealEdEngine::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125426)

<a id="sym-1114593"></a>

## UUnrealEdEngine::SelectActor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 174 · prototype

```
void UUnrealEdEngine::SelectActor(AActor * Actor,bool InSelected,bool bNotify,bool bSelectEvenIfHidden=false,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125782)

Комментарий исходника

```
~ Begin UEditorEngine Interface
```

<a id="sym-1114594"></a>

## UUnrealEdEngine::CanSelectActor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 175 · prototype

```
bool UUnrealEdEngine::CanSelectActor(AActor * Actor,bool InSelected,bool bSelectEvenIfHidden=false,bool bWarnIfLevelLocked=false) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125781)

<a id="sym-1114595"></a>

## UUnrealEdEngine::SelectGroup

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 176 · prototype

```
void UUnrealEdEngine::SelectGroup(AGroupActor * InGroupActor,bool bForceSelection=false,bool bInSelected=true,bool bNotify=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125780)

<a id="sym-1114596"></a>

## UUnrealEdEngine::SelectComponent

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 177 · prototype

```
void UUnrealEdEngine::SelectComponent(class UActorComponent * Component,bool bInSelected,bool bNotify,bool bSelectEvenIfHidden=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125783)

<a id="sym-1114597"></a>

## UUnrealEdEngine::SelectBSPSurf

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 178 · prototype

```
void UUnrealEdEngine::SelectBSPSurf(UModel * InModel,int32 iSurf,bool bSelected,bool bNoteSelectionChange)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125785)

<a id="sym-1114598"></a>

## UUnrealEdEngine::SelectNone

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 179 · prototype

```
void UUnrealEdEngine::SelectNone(bool bNoteSelectionChange,bool bDeselectBSPSurfs,bool WarnAboutManyActors=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125789)

<a id="sym-1114599"></a>

## UUnrealEdEngine::DeselectAllSurfaces

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 180 · prototype

```
void UUnrealEdEngine::DeselectAllSurfaces()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125788)

<a id="sym-1114600"></a>

## UUnrealEdEngine::NoteSelectionChange

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 181 · prototype

```
void UUnrealEdEngine::NoteSelectionChange(bool bNotify=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125779)

<a id="sym-1114601"></a>

## UUnrealEdEngine::NoteActorMovement

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 182 · prototype

```
void UUnrealEdEngine::NoteActorMovement()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125759)

<a id="sym-1114602"></a>

## UUnrealEdEngine::FinishAllSnaps

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 183 · prototype

```
void UUnrealEdEngine::FinishAllSnaps()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125760)

<a id="sym-1114603"></a>

## UUnrealEdEngine::Cleanse

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 184 · prototype

```
void UUnrealEdEngine::Cleanse(bool ClearSelection,bool Redraw,const FText & Reason,bool bResetTrans)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125761)

<a id="sym-1114604"></a>

## UUnrealEdEngine::GetMapBuildCancelled

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 185 · prototype

```
bool UUnrealEdEngine::GetMapBuildCancelled() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135261)

<a id="sym-1114605"></a>

## UUnrealEdEngine::SetMapBuildCancelled

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 186 · prototype

```
void UUnrealEdEngine::SetMapBuildCancelled(bool InCancelled)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135262)

<a id="sym-1114606"></a>

## UUnrealEdEngine::GetPivotLocation

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 187 · prototype

```
FVector UUnrealEdEngine::GetPivotLocation()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125762)

<a id="sym-1114607"></a>

## UUnrealEdEngine::SetPivot

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 188 · prototype

```
void UUnrealEdEngine::SetPivot(FVector NewPivot,bool bSnapPivotToGrid,bool bIgnoreAxis,bool bAssignPivot=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125763)

<a id="sym-1114608"></a>

## UUnrealEdEngine::ResetPivot

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 189 · prototype

```
void UUnrealEdEngine::ResetPivot()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125765)

<a id="sym-1114609"></a>

## UUnrealEdEngine::RedrawLevelEditingViewports

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 190 · prototype

```
void UUnrealEdEngine::RedrawLevelEditingViewports(bool bInvalidateHitProxies=true)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135275)

<a id="sym-1114610"></a>

## UUnrealEdEngine::TakeHighResScreenShots

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 191 · prototype

```
void UUnrealEdEngine::TakeHighResScreenShots()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135276)

<a id="sym-1114611"></a>

## UUnrealEdEngine::GetPackageList

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 192 · prototype

```
void UUnrealEdEngine::GetPackageList(TArray<UPackage * > * InPackages,UClass * InClass)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135281)

<a id="sym-1114612"></a>

## UUnrealEdEngine::ShouldAbortActorDeletion

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 193 · prototype

```
bool UUnrealEdEngine::ShouldAbortActorDeletion() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124059)

<a id="sym-1114613"></a>

## UUnrealEdEngine::CloseEditor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 194 · prototype

```
void UUnrealEdEngine::CloseEditor()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135268)

<a id="sym-1114614"></a>

## UUnrealEdEngine::IsAutosaving

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 197 · prototype

```
bool UUnrealEdEngine::IsAutosaving(const EPackageAutoSaveType AutoSaveType=EPackageAutoSaveType::Transient) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135259)

<a id="sym-1114615"></a>

## UUnrealEdEngine::Exec

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 202 · prototype

```
bool UUnrealEdEngine::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135416)

<a id="sym-1114616"></a>

## UUnrealEdEngine::Init

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 208 · prototype

```
void UUnrealEdEngine::Init(IEngineLoop * InEngineLoop)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135233)

Комментарий исходника

```
~ Begin UEngine Interface.
```

<a id="sym-1114617"></a>

## UUnrealEdEngine::PreExit

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 210 · prototype

```
void UUnrealEdEngine::PreExit()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135246)

<a id="sym-1114618"></a>

## UUnrealEdEngine::Tick

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 211 · prototype

```
void UUnrealEdEngine::Tick(float DeltaSeconds,bool bIdleMode)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135249)

<a id="sym-1114619"></a>

## UUnrealEdEngine::MakeSortedSpriteInfo

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 215 · prototype

```
void UUnrealEdEngine::MakeSortedSpriteInfo(TArray<struct FSpriteCategoryInfo> & OutSortedSpriteInfo)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135242)

Комментарий исходника

```
Builds a list of sprite categories for use in menus
```

<a id="sym-1114620"></a>

## UUnrealEdEngine::OnPackageDirtyStateUpdated

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 218 · prototype

```
void UUnrealEdEngine::OnPackageDirtyStateUpdated(UPackage * Pkg)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135250)

Комментарий исходника

```
called when a package has has its dirty state updated
```

<a id="sym-1114621"></a>

## UUnrealEdEngine::OnSourceControlStateUpdated

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 220 · prototype

```
void UUnrealEdEngine::OnSourceControlStateUpdated(const FSourceControlOperationRef & SourceControlOp,ECommandResult::Type ResultType,TArray<TWeakObjectPtr<UPackage>> Packages)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135253)

Комментарий исходника

```
called when a package's source control state is updated
```

<a id="sym-1114622"></a>

## UUnrealEdEngine::OnPackagesCheckedOut

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 222 · prototype

```
void UUnrealEdEngine::OnPackagesCheckedOut(const FSourceControlOperationRef & SourceControlOp,ECommandResult::Type ResultType,TArray<TWeakObjectPtr<UPackage>> Packages)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135254)

Комментарий исходника

```
called when a package is automatically checked out from source control
```

<a id="sym-1114623"></a>

## UUnrealEdEngine::OnPostGarbageCollect

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 224 · prototype

```
void UUnrealEdEngine::OnPostGarbageCollect()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135255)

Комментарий исходника

```
caled by FCoreDelegate::PostGarbageCollect
```

<a id="sym-1114624"></a>

## UUnrealEdEngine::OnColorPickerChanged

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 226 · prototype

```
void UUnrealEdEngine::OnColorPickerChanged()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135256)

Комментарий исходника

```
called by color picker change event
```

<a id="sym-1114625"></a>

## UUnrealEdEngine::OnPreWindowsMessage

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 228 · prototype

```
void UUnrealEdEngine::OnPreWindowsMessage(FViewport * Viewport,uint32 Message)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135257)

Комментарий исходника

```
called by the viewport client before a windows message is processed
```

<a id="sym-1114626"></a>

## UUnrealEdEngine::OnPostWindowsMessage

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 230 · prototype

```
void UUnrealEdEngine::OnPostWindowsMessage(FViewport * Viewport,uint32 Message)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135258)

Комментарий исходника

```
called by the viewport client after a windows message is processed
```

<a id="sym-1114627"></a>

## UUnrealEdEngine::RegisterComponentVisualizer

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 233 · prototype

```
void UUnrealEdEngine::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<class FComponentVisualizer> Visualizer)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135297)

Комментарий исходника

```
Register a function to draw extra information when a particular component is selected
```

<a id="sym-1114628"></a>

## UUnrealEdEngine::UnregisterComponentVisualizer

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 235 · prototype

```
void UUnrealEdEngine::UnregisterComponentVisualizer(FName ComponentClassName)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135298)

Комментарий исходника

```
Unregister component visualizer function
```

<a id="sym-1114629"></a>

## UUnrealEdEngine::FindComponentVisualizer

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 237 · prototype

```
TSharedPtr<class FComponentVisualizer> UUnrealEdEngine::FindComponentVisualizer(FName ComponentClassName) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135300)

Комментарий исходника

```
Find a component visualizer for the given component class name
```

<a id="sym-1114630"></a>

## UUnrealEdEngine::FindComponentVisualizer

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 240 · prototype

```
TSharedPtr<class FComponentVisualizer> UUnrealEdEngine::FindComponentVisualizer(UClass * ComponentClass) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135301)

Комментарий исходника

```
Find a component visualizer for the given component class (checking parent classes too)
```

<a id="sym-1114631"></a>

## UUnrealEdEngine::DrawComponentVisualizers

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 243 · prototype

```
void UUnrealEdEngine::DrawComponentVisualizers(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135302)

Комментарий исходника

```
Draw component visualizers for components for selected actors
```

<a id="sym-1114632"></a>

## UUnrealEdEngine::DrawComponentVisualizersHUD

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 245 · prototype

```
void UUnrealEdEngine::DrawComponentVisualizersHUD(const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135303)

Комментарий исходника

```
Draw component visualizers HUD elements for components for selected actors
```

<a id="sym-1114633"></a>

## UUnrealEdEngine::UpdateFloatingPropertyWindows

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 248 · prototype

```
void UUnrealEdEngine::UpdateFloatingPropertyWindows(bool bForceRefresh=false,bool bNotifyActorSelectionChanged=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125427)

Комментарий исходника

```
Updates the property windows of selected actors
```

<a id="sym-1114634"></a>

## UUnrealEdEngine::UpdateFloatingPropertyWindowsFromActorList

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 256 · prototype

```
void UUnrealEdEngine::UpdateFloatingPropertyWindowsFromActorList(const TArray<AActor * > & ActorList,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125429)

Комментарий исходника

```
Updates the property windows to show the data of the supplied ActorList

@param	ActorList	The list of actors to show the properties for
```

<a id="sym-1114635"></a>

## UUnrealEdEngine::PostActorSelectionChanged

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 261 · prototype

```
void UUnrealEdEngine::PostActorSelectionChanged()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125774)

Комментарий исходника

```
Called whenever the actor selection has changed to invalidate any cached state
```

<a id="sym-1114636"></a>

## UUnrealEdEngine::SetPivotMovedIndependently

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 266 · prototype

```
void UUnrealEdEngine::SetPivotMovedIndependently(bool bMovedIndependently)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125775)

Комментарий исходника

```
Set whether the pivot has been moved independently or not
```

<a id="sym-1114637"></a>

## UUnrealEdEngine::IsPivotMovedIndependently

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 271 · prototype

```
bool UUnrealEdEngine::IsPivotMovedIndependently() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125776)

Комментарий исходника

```
Return whether the pivot has been moved independently or not
```

<a id="sym-1114638"></a>

## UUnrealEdEngine::UpdatePivotLocationForSelection

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 278 · prototype

```
void UUnrealEdEngine::UpdatePivotLocationForSelection(bool bOnChange=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125777)

Комментарий исходника

```
Called to reset the editor's pivot (widget) location using the currently selected objects.  Usually
called when the selection changes.
@param bOnChange Set to true when we know for a fact the selected object has changed
```

<a id="sym-1114639"></a>

## UUnrealEdEngine::ReplaceActor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 291 · prototype

```
AActor * UUnrealEdEngine::ReplaceActor(AActor * CurrentActor,UClass * NewActorClass,UObject * Archetype,bool bNoteSelectionChange)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124061)

Комментарий исходника

```
Replaces the specified actor with a new actor of the specified class.  The new actor
will be selected if the current actor was selected.

@param	CurrentActor			The actor to replace.
@param	NewActorClass			The class for the new actor.
@param	Archetype				The template to use for the new actor.
@param	bNoteSelectionChange	If true, call NoteSelectionChange if the new actor was created successfully.
@return							The new actor.
```

<a id="sym-1114640"></a>

## UUnrealEdEngine::GetUnrealEdOptions

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 297 · prototype

```
UUnrealEdOptions * UUnrealEdEngine::GetUnrealEdOptions()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135267)

Комментарий исходника

```
@return Returns the global instance of the editor options class.
```

<a id="sym-1114641"></a>

## UUnrealEdEngine::CanDeleteSelectedActors

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 310 · prototype

```
bool UUnrealEdEngine::CanDeleteSelectedActors(const UWorld * InWorld,const bool bStopAtFirst,const bool bLogUndeletable,TArray<AActor * > * OutDeletableActors=NULL) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124051)

Комментарий исходника

```
Iterate over all levels of the world and create a list of world infos, then
Iterate over selected actors and assemble a list of actors which can be deleted.
@see CanDeleteComponent and CanDeleteActor.

@param	InWorld					The world we want to examine
@param	bStopAtFirst			Whether or not we should stop at the first deletable actor we encounter
@param	bLogUndeletable			Should we log all the undeletable actors
@param	OutDeletableActors		Can be NULL, provides a list of all the actors, from the selection, that are deletable
@return							true if any of the selection can be deleted
```

<a id="sym-1114642"></a>

## UUnrealEdEngine::Exec_Edit

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 313 · prototype

```
bool UUnrealEdEngine::Exec_Edit(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135431)

Комментарий исходника

```
UnrealEdSrv stuff.
```

<a id="sym-1114643"></a>

## UUnrealEdEngine::Exec_Pivot

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 314 · prototype

```
bool UUnrealEdEngine::Exec_Pivot(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135432)

<a id="sym-1114644"></a>

## UUnrealEdEngine::Exec_Actor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 315 · prototype

```
bool UUnrealEdEngine::Exec_Actor(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135437)

<a id="sym-1114645"></a>

## UUnrealEdEngine::Exec_Element

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 316 · prototype

```
bool UUnrealEdEngine::Exec_Element(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135440)

<a id="sym-1114646"></a>

## UUnrealEdEngine::Exec_Mode

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 317 · prototype

```
bool UUnrealEdEngine::Exec_Mode(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135441)

<a id="sym-1114647"></a>

## UUnrealEdEngine::Exec_Group

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 318 · prototype

```
bool UUnrealEdEngine::Exec_Group(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135442)

<a id="sym-1114648"></a>

## UUnrealEdEngine::edactSelectAll

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 325 · prototype

```
void UUnrealEdEngine::edactSelectAll(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124088)

Комментарий исходника

```
Select all actors and BSP models, except those which are hidden.
```

<a id="sym-1114649"></a>

## UUnrealEdEngine::edactSelectInvert

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 330 · prototype

```
void UUnrealEdEngine::edactSelectInvert(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124089)

Комментарий исходника

```
Invert the selection of all actors and BSP models.
```

<a id="sym-1114650"></a>

## UUnrealEdEngine::edactSelectAllChildren

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 337 · prototype

```
void UUnrealEdEngine::edactSelectAllChildren(bool bRecurseChildren)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124091)

Комментарий исходника

```
Select all children actors of the current selection.

@param   bRecurseChildren	true to recurse through all descendants of the children
```

<a id="sym-1114651"></a>

## UUnrealEdEngine::edactSelectOfClass

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 345 · prototype

```
void UUnrealEdEngine::edactSelectOfClass(UWorld * InWorld,UClass * Class)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124092)

Комментарий исходника

```
Select all actors in a particular class.

@param	InWorld		World context
@param	InClass		Class of actor to select
```

<a id="sym-1114652"></a>

## UUnrealEdEngine::edactSelectOfClassAndArchetype

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 354 · prototype

```
void UUnrealEdEngine::edactSelectOfClassAndArchetype(UWorld * InWorld,const TSubclassOf<AActor> InClass,const UObject * InArchetype)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124093)

Комментарий исходника

```
Select all actors of a particular class and archetype.

@param	InWorld		World context
@param	InClass		Class of actor to select
@param	InArchetype	Archetype of actor to select
```

<a id="sym-1114653"></a>

## UUnrealEdEngine::edactSelectSubclassOf

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 361 · prototype

```
void UUnrealEdEngine::edactSelectSubclassOf(UWorld * InWorld,UClass * Class)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124094)

Комментарий исходника

```
Select all actors in a particular class and its subclasses.

@param	InWorld		World context
```

<a id="sym-1114654"></a>

## UUnrealEdEngine::edactSelectDeleted

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 368 · prototype

```
void UUnrealEdEngine::edactSelectDeleted(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124095)

Комментарий исходника

```
Select all actors in a level that are marked for deletion.

@param	InWorld		World context
```

<a id="sym-1114655"></a>

## UUnrealEdEngine::edactSelectMatchingStaticMesh

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 375 · prototype

```
void UUnrealEdEngine::edactSelectMatchingStaticMesh(bool bAllClasses)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124100)

Комментарий исходника

```
Select all actors that have the same static mesh assigned to them as the selected ones.

@param bAllClasses		If true, also select non-AStaticMeshActor actors whose meshes match.
```

<a id="sym-1114656"></a>

## UUnrealEdEngine::edactSelectMatchingSkeletalMesh

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 382 · prototype

```
void UUnrealEdEngine::edactSelectMatchingSkeletalMesh(bool bAllClasses)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124101)

Комментарий исходника

```
Select all actors that have the same skeletal mesh assigned to them as the selected ones.

@param bAllClasses		If true, also select non-ASkeletalMeshActor actors whose meshes match.
```

<a id="sym-1114657"></a>

## UUnrealEdEngine::edactSelectMatchingMaterial

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 387 · prototype

```
void UUnrealEdEngine::edactSelectMatchingMaterial()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124102)

Комментарий исходника

```
Select all material actors that have the same material assigned to them as the selected ones.
```

<a id="sym-1114658"></a>

## UUnrealEdEngine::edactSelectMatchingEmitter

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 392 · prototype

```
void UUnrealEdEngine::edactSelectMatchingEmitter()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124103)

Комментарий исходника

```
Select all emitter actors that have the same particle system template assigned to them as the selected ones.
```

<a id="sym-1114659"></a>

## UUnrealEdEngine::edactSelectRelevantLights

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 399 · prototype

```
void UUnrealEdEngine::edactSelectRelevantLights(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124104)

Комментарий исходника

```
Select the relevant lights for all selected actors

@param	InWorld					World context
```

<a id="sym-1114660"></a>

## UUnrealEdEngine::CanDeleteComponent

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 407 · prototype

```
bool UUnrealEdEngine::CanDeleteComponent(const UActorComponent * InComponent,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124052)

Комментарий исходника

```
Can the given component be deleted?

@param InComponent				Component to check
@param OutReason					Optional value to fill with the reason the component cannot be deleted, if any
```

<a id="sym-1114661"></a>

## UUnrealEdEngine::CanDeleteActor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 415 · prototype

```
bool UUnrealEdEngine::CanDeleteActor(const AActor * InActor,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124053)

Комментарий исходника

```
Can the given actor be deleted?

@param InActor					Actor to check
@param OutReason					Optional value to fill with the reason the actor cannot be deleted, if any
```

<a id="sym-1114662"></a>

## UUnrealEdEngine::ShouldAbortComponentDeletion

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 423 · prototype

```
bool UUnrealEdEngine::ShouldAbortComponentDeletion(const TArray<UActorComponent * > & InComponentsToDelete,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124054)

Комментарий исходника

```
Should the deletion of the given components be outright aborted?

@param InComponentsToDelete		Components to check
@param OutReason					Optional value to fill with the reason the component deletion was aborted, if any
```

<a id="sym-1114663"></a>

## UUnrealEdEngine::ShouldAbortActorDeletion

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 431 · prototype

```
bool UUnrealEdEngine::ShouldAbortActorDeletion(const TArray<AActor * > & InActorsToDelete,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124055)

Комментарий исходника

```
Should the deletion of the given actors be outright aborted?

@param InActorsToDelete			Actors to check
@param OutReason					Optional value to fill with the reason the actor deletion was aborted, if any
```

<a id="sym-1114664"></a>

## UUnrealEdEngine::DeleteComponents

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 443 · prototype

```
bool UUnrealEdEngine::DeleteComponents(const TArray<UActorComponent * > & InComponentsToDelete,UTypedElementSelectionSet * InSelectionSet,const bool bVerifyDeletionCanHappen=true)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124056)

Комментарий исходника

```
Delete the given components.

@param	InComponentsToDelete		Array of components to delete
@param	InSelectionSet				The selection set potentially containing to components that are being deleted
@param	OutSuggestedNewSelection	Array to fill with suitable components to select post-delete
@param	bVerifyDeletionCanHappen	If true (default), verify that deletion can be performed

@return								true unless the delete operation was aborted.
```

<a id="sym-1114665"></a>

## UUnrealEdEngine::DeleteActors

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 457 · prototype

```
bool UUnrealEdEngine::DeleteActors(const TArray<AActor * > & InActorsToDelete,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const bool bVerifyDeletionCanHappen=true,const bool bWarnAboutReferences=true,const bool bWarnAboutSoftReferences=true)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124057)

Комментарий исходника

```
Deletes the given actors.

@param	InActorsToDelete			Array of actors to delete
@param	InWorld						World context
@param	InSelectionSet				The selection set potentially containing to actors that are being deleted
@param	bVerifyDeletionCanHappen	If true (default), verify that deletion can be performed
@param	bWarnAboutReferences		If true (default), we prompt the user about referenced actors they are about to delete
@param	bWarnAboutSoftReferences	If true (default), we prompt the user about soft references to actors they are about to delete

@return								true unless the delete operation was aborted.
```

<a id="sym-1114666"></a>

## UUnrealEdEngine::edactDeleteSelected

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 469 · prototype

```
bool UUnrealEdEngine::edactDeleteSelected(UWorld * InWorld,bool bVerifyDeletionCanHappen=true,bool bWarnAboutReferences=true,bool bWarnAboutSoftReferences=true)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124058)

Комментарий исходника

```
Deletes all selected actors
@note Final - Override DeleteComponents or DeleteActors instead

@param	InWorld						World context
@param	bVerifyDeletionCanHappen	[opt] If true (default), verify that deletion can be performed.
@param	bWarnAboutReferences		[opt] If true (default), we prompt the user about referenced actors they are about to delete
@param	bWarnAboutSoftReferences	[opt] If true (default), we prompt the user about soft references to actors they are about to delete
@return								true unless the delete operation was aborted.
```

<a id="sym-1114667"></a>

## UUnrealEdEngine::edactCopySelected

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 478 · prototype

```
void UUnrealEdEngine::edactCopySelected(UWorld * InWorld,FString * DestinationData=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124038)

Комментарий исходника

```
Copy selected actors to the clipboard.  Does not copy PrefabInstance actors or parts of Prefabs.
@note Final - Override CopyComponents or CopyActors instead.

@param	InWorld					World context
@param	DestinationData			If != NULL, fill instead of clipboard data
```

<a id="sym-1114668"></a>

## UUnrealEdEngine::CopyComponents

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 486 · prototype

```
void UUnrealEdEngine::CopyComponents(const TArray<UActorComponent * > & InComponentsToCopy,FString * DestinationData=nullptr) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124039)

Комментарий исходника

```
Copy the given components to the clipboard.

@param	InComponentsToCopy		Array of components to copy
@param	DestinationData			If != NULL, fill instead of clipboard data
```

<a id="sym-1114669"></a>

## UUnrealEdEngine::CopyActors

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 495 · prototype

```
void UUnrealEdEngine::CopyActors(const TArray<AActor * > & InActorsToCopy,UWorld * InWorld,FString * DestinationData=nullptr) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124041)

Комментарий исходника

```
Copy the given actors to the clipboard.  Does not copy PrefabInstance actors or parts of Prefabs.

@param	InActorsToCopy			Array of actors to copy
@param	InWorld					World context
@param	DestinationData			If != NULL, fill instead of clipboard data
```

<a id="sym-1114670"></a>

## UUnrealEdEngine::edactPasteSelected

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 507 · prototype

```
void UUnrealEdEngine::edactPasteSelected(UWorld * InWorld,bool bDuplicate,bool bOffsetLocations,bool bWarnIfHidden,const FString * SourceData=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124044)

Комментарий исходника

```
Paste selected actors from the clipboard.
@note Final - Override PasteComponents or PasteActors instead.

@param	InWorld				World context
@param	bDuplicate			Is this a duplicate operation (as opposed to a real paste)?
@param	bOffsetLocations	Should the actor locations be offset after they are created?
@param	bWarnIfHidden		If true displays a warning if the destination level is hidden
@param	SourceData			If != NULL, use instead of clipboard data
```

<a id="sym-1114671"></a>

## UUnrealEdEngine::PasteComponents

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 517 · prototype

```
void UUnrealEdEngine::PasteComponents(TArray<UActorComponent * > & OutPastedComponents,AActor * TargetActor,const bool bWarnIfHidden,const FString * SourceData=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124045)

Комментарий исходника

```
Paste the components from the clipboard.

@param	OutPastedComponents List of all the components that were pasted
@param	TargetActor			The actor to attach the pasted components to
@param	bWarnIfHidden		If true displays a warning if the destination level is hidden
@param	SourceData			If != NULL, use instead of clipboard data
```

<a id="sym-1114672"></a>

## UUnrealEdEngine::PasteActors

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 529 · prototype

```
void UUnrealEdEngine::PasteActors(TArray<AActor * > & OutPastedActors,UWorld * InWorld,const FVector & LocationOffset,bool bDuplicate,bool bWarnIfHidden,const FString * SourceData=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124046)

Комментарий исходника

```
Paste the actors from the clipboard.

@param	OutPastedActors		List of all the actors that were pasted
@param	InWorld				World context
@param	LocationOffset		Offset to apply to actor locations after they're created
@param	bDuplicate			Is this a duplicate operation (as opposed to a real paste)?
@param	bWarnIfHidden		If true displays a warning if the destination level is hidden
@param	SourceData			If != NULL, use instead of clipboard data
```

<a id="sym-1114673"></a>

## UUnrealEdEngine::edactDuplicateSelected

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 538 · prototype

```
void UUnrealEdEngine::edactDuplicateSelected(ULevel * InLevel,bool bOffsetLocations)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124048)

Комментарий исходника

```
Duplicates selected actors.  Handles the case where you are trying to duplicate PrefabInstance actors.
@note Final - Override DuplicateComponents or DuplicateActors instead.

@param	InLevel				Level to place duplicate
@param	bOffsetLocations	Should the actor locations be offset after they are created?
```

<a id="sym-1114674"></a>

## UUnrealEdEngine::DuplicateComponents

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 546 · prototype

```
void UUnrealEdEngine::DuplicateComponents(const TArray<UActorComponent * > & InComponentsToDuplicate,TArray<UActorComponent * > & OutNewComponents)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124049)

Комментарий исходника

```
Duplicate the given components.

@param	InComponentsToDuplicate		Array of components to duplicate
@param	OutNewComponents			List of all the components that were duplicated
```

<a id="sym-1114675"></a>

## UUnrealEdEngine::DuplicateActors

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 556 · prototype

```
void UUnrealEdEngine::DuplicateActors(const TArray<AActor * > & InActorsToDuplicate,TArray<AActor * > & OutNewActors,ULevel * InLevel,const FVector & LocationOffset)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124050)

Комментарий исходника

```
Duplicates the given actors.  Handles the case where you are trying to duplicate PrefabInstance actors.

@param	InActorsToDuplicate	Array of actors to duplicate
@param	OutNewActors		List of all the actors that were duplicated
@param	InLevel				Level to place duplicate
@param	LocationOffset		Offset to apply to actor locations after they're created
```

<a id="sym-1114676"></a>

## UUnrealEdEngine::edactReplaceSelectedBrush

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 563 · prototype

```
void UUnrealEdEngine::edactReplaceSelectedBrush(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124060)

Комментарий исходника

```
Replace all selected brushes with the default brush.

@param	InWorld					World context
```

<a id="sym-1114677"></a>

## UUnrealEdEngine::edactReplaceSelectedNonBrushWithClass

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 568 · prototype

```
void UUnrealEdEngine::edactReplaceSelectedNonBrushWithClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124062)

Комментарий исходника

```
Replace all selected non-brush actors with the specified class.
```

<a id="sym-1114678"></a>

## UUnrealEdEngine::edactReplaceClassWithClass

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 577 · prototype

```
void UUnrealEdEngine::edactReplaceClassWithClass(UWorld * InWorld,UClass * SrcClass,UClass * DstClass)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124063)

Комментарий исходника

```
Replace all actors of the specified source class with actors of the destination class.

@param	InWorld		World context	 
@param	SrcClass	The class of actors to replace.
@param	DstClass	The class to replace with.
```

<a id="sym-1114679"></a>

## UUnrealEdEngine::edactAlignOrigin

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 582 · prototype

```
void UUnrealEdEngine::edactAlignOrigin()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124105)

Комментарий исходника

```
Align the origin with the current grid.
```

<a id="sym-1114680"></a>

## UUnrealEdEngine::edactAlignVertices

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 587 · prototype

```
void UUnrealEdEngine::edactAlignVertices()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124106)

Комментарий исходника

```
Align all vertices with the current grid.
```

<a id="sym-1114681"></a>

## UUnrealEdEngine::edactHideSelected

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 593 · prototype

```
void UUnrealEdEngine::edactHideSelected(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124067)

Комментарий исходника

```
Hide selected actors and BSP models by marking their bHiddenEdTemporary flags true. Will not
modify/dirty actors/BSP.
```

<a id="sym-1114682"></a>

## UUnrealEdEngine::edactHideUnselected

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 599 · prototype

```
void UUnrealEdEngine::edactHideUnselected(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124069)

Комментарий исходника

```
Hide unselected actors and BSP models by marking their bHiddenEdTemporary flags true. Will not
modify/dirty actors/BSP.
```

<a id="sym-1114683"></a>

## UUnrealEdEngine::edactHideSelectedHierarchy

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 605 · prototype

```
void UUnrealEdEngine::edactHideSelectedHierarchy(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124068)

Комментарий исходника

```
Hide selected actors, their child hierarchy, and BSP models by marking their bHiddenEdTemporary flags true.
Will not modify/dirty actors/BSP.
```

<a id="sym-1114684"></a>

## UUnrealEdEngine::edactToggleSelectedVisibility

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 611 · prototype

```
void UUnrealEdEngine::edactToggleSelectedVisibility(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124071)

Комментарий исходника

```
Toggles visibility of selected actors. If any selected actors are visible, they will be made invisible.
If all selected actors are invisible, the selection will be made visible. Will not modify/dirty actors/BSP.
```

<a id="sym-1114685"></a>

## UUnrealEdEngine::edactToggleSelectedHierarchyVisibility

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 618 · prototype

```
void UUnrealEdEngine::edactToggleSelectedHierarchyVisibility(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124072)

Комментарий исходника

```
Toggles visibility of selected actors and their child hierarchy. If any selected actors are visible, they will be 
made invisible. If all selected actors are invisible, the selection will be made visible. Will not modify/dirty
actors/BSP.
```

<a id="sym-1114686"></a>

## UUnrealEdEngine::edactUnHideAll

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 625 · prototype

```
void UUnrealEdEngine::edactUnHideAll(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124073)

Комментарий исходника

```
Attempt to unhide all actors and BSP models by setting their bHiddenEdTemporary flags to false if they
are true. Note: Will not unhide actors/BSP hidden by higher priority visibility settings, such as bHiddenEdGroup,
but also will not modify/dirty actors/BSP.
```

<a id="sym-1114687"></a>

## UUnrealEdEngine::edactHideSelectedStartup

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 631 · prototype

```
void UUnrealEdEngine::edactHideSelectedStartup(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124075)

Комментарий исходника

```
Mark all selected actors and BSP models to be hidden upon editor startup, by setting their bHiddenEd flag to
true, if it is not already. This directly modifies/dirties the relevant actors/BSP.
```

<a id="sym-1114688"></a>

## UUnrealEdEngine::edactHideSelectedHierarchyStartup

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 637 · prototype

```
void UUnrealEdEngine::edactHideSelectedHierarchyStartup(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124076)

Комментарий исходника

```
Mark all selected actors, their child hierarchy, and BSP models to be hidden upon editor startup, by setting
their bHiddenEd flag to true, if it is not already. This directly modifies/dirties the relevant actors/BSP.
```

<a id="sym-1114689"></a>

## UUnrealEdEngine::edactUnHideAllStartup

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 643 · prototype

```
void UUnrealEdEngine::edactUnHideAllStartup(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124077)

Комментарий исходника

```
Mark all actors and BSP models to be shown upon editor startup, by setting their bHiddenEd flag to false, if it is
not already. This directly modifies/dirties the relevant actors/BSP.
```

<a id="sym-1114690"></a>

## UUnrealEdEngine::edactUnHideSelectedStartup

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 649 · prototype

```
void UUnrealEdEngine::edactUnHideSelectedStartup(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124079)

Комментарий исходника

```
Mark all selected actors and BSP models to be shown upon editor startup, by setting their bHiddenEd flag to false, if it
is not already. This directly modifies/dirties the relevant actors/BSP.
```

<a id="sym-1114691"></a>

## UUnrealEdEngine::edactUnHideSelectedHierarchyStartup

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 655 · prototype

```
void UUnrealEdEngine::edactUnHideSelectedHierarchyStartup(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124080)

Комментарий исходника

```
Mark all selected actors, their child hierarchy, and BSP models to be shown upon editor startup, by setting their bHiddenEd
flag to false, if it is not already. This directly modifies/dirties the relevant actors/BSP.
```

<a id="sym-1114692"></a>

## UUnrealEdEngine::edactUnhideSelected

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 660 · prototype

```
void UUnrealEdEngine::edactUnhideSelected(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124082)

Комментарий исходника

```
Show selected actors and BSP models by marking their bHiddenEdTemporary flags false. Will not modify/dirty actors/BSP.
```

<a id="sym-1114693"></a>

## UUnrealEdEngine::edactUnhideSelectedHierarchy

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 666 · prototype

```
void UUnrealEdEngine::edactUnhideSelectedHierarchy(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124083)

Комментарий исходника

```
Show selected actors, their child hierarchy, and BSP models by marking their bHiddenEdTemporary flags false. Will
not modify/dirty actors/BSP.
```

<a id="sym-1114694"></a>

## UUnrealEdEngine::CreateBSPVisibilityMap

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 669 · prototype

```
void UUnrealEdEngine::CreateBSPVisibilityMap(UWorld * InWorld,TMap<AActor *,TArray<int32>> & OutBSPMap,bool & bOutAllVisible)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124084)

Комментарий исходника

```
Will create a map of currently visible BSP surfaces.
```

<a id="sym-1114695"></a>

## UUnrealEdEngine::MakeBSPMapVisible

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 672 · prototype

```
void UUnrealEdEngine::MakeBSPMapVisible(const TMap<AActor *,TArray<int32>> & InBSPMap,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124085)

Комментарий исходника

```
Go through a map of BSP and make only the requested objects visible.
```

<a id="sym-1114696"></a>

## UUnrealEdEngine::GetDesiredAttachmentState

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 675 · prototype

```
AActor * UUnrealEdEngine::GetDesiredAttachmentState(TArray<AActor * > & OutNewChildren)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124086)

Комментарий исходника

```
Returns the configuration of attachment that would result from calling AttachSelectedActors at this point in time
```

<a id="sym-1114697"></a>

## UUnrealEdEngine::AttachSelectedActors

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 678 · prototype

```
void UUnrealEdEngine::AttachSelectedActors()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124087)

Комментарий исходника

```
Uses the current selection state to attach actors together. Last selected Actor becomes the base.
```

<a id="sym-1114698"></a>

## UUnrealEdEngine::CanCookByTheBookInEditor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 685 · prototype

```
bool UUnrealEdEngine::CanCookByTheBookInEditor(const FString & PlatformName) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135237)

Комментарий исходника

```
Can the editor do cook by the book in the editor process space
```

<a id="sym-1114699"></a>

## UUnrealEdEngine::CanCookOnTheFlyInEditor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 690 · prototype

```
bool UUnrealEdEngine::CanCookOnTheFlyInEditor(const FString & PlatformName) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135238)

Комментарий исходника

```
Can the editor act as a cook on the fly server
```

<a id="sym-1114700"></a>

## UUnrealEdEngine::StartCookByTheBookInEditor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 695 · prototype

```
void UUnrealEdEngine::StartCookByTheBookInEditor(const TArray<ITargetPlatform * > & TargetPlatforms,const TArray<FString> & CookMaps,const TArray<FString> & CookDirectories,const TArray<FString> & CookCultures,const TArray<FString> & IniMapSections)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135239)

Комментарий исходника

```
Start cook by the book in the editor process space
```

<a id="sym-1114701"></a>

## UUnrealEdEngine::IsCookByTheBookInEditorFinished

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 700 · prototype

```
bool UUnrealEdEngine::IsCookByTheBookInEditorFinished() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135240)

Комментарий исходника

```
Checks if the cook by the book is finished
```

<a id="sym-1114702"></a>

## UUnrealEdEngine::CancelCookByTheBookInEditor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 706 · prototype

```
void UUnrealEdEngine::CancelCookByTheBookInEditor()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135241)

Комментарий исходника

```
cancels the current cook by the book in editor
```

<a id="sym-1114703"></a>

## UUnrealEdEngine::ShowActorProperties

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 711 · prototype

```
void UUnrealEdEngine::ShowActorProperties()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135260)

Комментарий исходника

```
Hook replacements.
```

<a id="sym-1114704"></a>

## UUnrealEdEngine::AnyWorldsAreDirty

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 720 · prototype

```
bool UUnrealEdEngine::AnyWorldsAreDirty(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135421)

Комментарий исходника

```
Checks to see if any worlds are dirty (that is, they need to be saved.)

@param	InWorld	World to search for dirty worlds

@return true if any worlds are dirty
```

<a id="sym-1114705"></a>

## UUnrealEdEngine::AnyContentPackagesAreDirty

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 727 · prototype

```
bool UUnrealEdEngine::AnyContentPackagesAreDirty() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135422)

Комментарий исходника

```
Checks to see if any content packages are dirty (that is, they need to be saved.)

@return true if any content packages are dirty
```

<a id="sym-1114706"></a>

## UUnrealEdEngine::AttemptModifiedPackageNotification

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 734 · prototype

```
void UUnrealEdEngine::AttemptModifiedPackageNotification()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135251)

Комментарий исходника

```
Attempts to prompt the user with a balloon notification to checkout modified packages from source control.
Will defer prompting the user if they are interacting with something
```

<a id="sym-1114707"></a>

## UUnrealEdEngine::PromptToCheckoutModifiedPackages

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 743 · prototype

```
void UUnrealEdEngine::PromptToCheckoutModifiedPackages(bool bPromptAll=false)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135427)

Комментарий исходника

```
Prompts the user with a modal checkout dialog to checkout packages from source control.
This should only be called by the auto prompt to checkout package notification system.
For a general checkout packages routine use FEditorFileUtils::PromptToCheckoutPackages

@param bPromptAll	If true we prompt for all packages in the PackageToNotifyState map.  If false only prompt about ones we have never prompted about before.
```

<a id="sym-1114708"></a>

## UUnrealEdEngine::ShowPackageNotification

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 748 · prototype

```
void UUnrealEdEngine::ShowPackageNotification()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135425)

Комментарий исходника

```
Displays a toast notification or warning when a package is dirtied, indicating that it needs checking out (or that it cannot be checked out)
```

<a id="sym-1114709"></a>

## UUnrealEdEngine::GetNumDirtyPackagesThatNeedCheckout

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 753 · prototype

```
int32 UUnrealEdEngine::GetNumDirtyPackagesThatNeedCheckout() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135429)

Комментарий исходника

```
@return Returns the number of dirty packages that require checkout.
```

<a id="sym-1114710"></a>

## UUnrealEdEngine::DoDirtyPackagesNeedCheckout

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 760 · prototype

```
bool UUnrealEdEngine::DoDirtyPackagesNeedCheckout() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135430)

Комментарий исходника

```
Checks to see if there are any packages in the PackageToNotifyState map that are not checked out by the user

@return True if packages need to be checked out.
```

<a id="sym-1114711"></a>

## UUnrealEdEngine::IsTemplateMap

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 767 · prototype

```
bool UUnrealEdEngine::IsTemplateMap(const FString & MapName) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135423)

Комментарий исходника

```
Checks whether the specified map is a template map.

@return true if the map is a template map, false otherwise.
```

<a id="sym-1114712"></a>

## UUnrealEdEngine::RebuildTemplateMapData

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 769 · prototype

```
void UUnrealEdEngine::RebuildTemplateMapData()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135277)

<a id="sym-1114713"></a>

## UUnrealEdEngine::AppendTemplateMaps

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 774 · prototype

```
void UUnrealEdEngine::AppendTemplateMaps(const TArray<FTemplateMapInfo> & TemplateMapInfos)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135278)

Комментарий исходника

```
Appends the specified template maps to the list of available templates.
```

<a id="sym-1114714"></a>

## UUnrealEdEngine::IsUserInteracting

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 779 · prototype

```
bool UUnrealEdEngine::IsUserInteracting()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135424)

Комментарий исходника

```
Returns true if the user is currently interacting with a viewport.
```

<a id="sym-1114715"></a>

## UUnrealEdEngine::SetCurrentClass

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 781 · prototype

```
void UUnrealEdEngine::SetCurrentClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135280)

<a id="sym-1114716"></a>

## UUnrealEdEngine::AllowSelectTranslucent

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 786 · prototype

```
bool UUnrealEdEngine::AllowSelectTranslucent() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135269)

Комментарий исходника

```
@return true if selection of translucent objects in perspective viewports is allowed
```

<a id="sym-1114717"></a>

## UUnrealEdEngine::OnlyLoadEditorVisibleLevelsInPIE

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 791 · prototype

```
bool UUnrealEdEngine::OnlyLoadEditorVisibleLevelsInPIE() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135270)

Комментарий исходника

```
@return true if only editor-visible levels should be loaded in Play-In-Editor sessions
```

<a id="sym-1114718"></a>

## UUnrealEdEngine::PreferToStreamLevelsInPIE

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 796 · prototype

```
bool UUnrealEdEngine::PreferToStreamLevelsInPIE() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135271)

Комментарий исходника

```
@return true if level streaming should prefer to stream levels from disk instead of duplicating them from editor world
```

<a id="sym-1114719"></a>

## UUnrealEdEngine::DuplicateSelectedActors

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 803 · prototype

```
void UUnrealEdEngine::DuplicateSelectedActors(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135285)

Комментарий исходника

```
Duplicate the currently selected actors.

This is a high level routine which may ultimately call edactDuplicateSelected
```

<a id="sym-1114720"></a>

## UUnrealEdEngine::MakeSelectedActorsLevelCurrent

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 808 · prototype

```
void UUnrealEdEngine::MakeSelectedActorsLevelCurrent()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135286)

Комментарий исходника

```
If all selected actors belong to the same level, that level is made the current level.
```

<a id="sym-1114721"></a>

## UUnrealEdEngine::GetThumbnailManager

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 811 · prototype

```
class:UThumbnailManager * UUnrealEdEngine::GetThumbnailManager()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135283)

Комментарий исходника

```
Returns the thumbnail manager and creates it if missing
```

<a id="sym-1114722"></a>

## UUnrealEdEngine::CanSavePackage

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 816 · prototype

```
bool UUnrealEdEngine::CanSavePackage(UPackage * PackageToSave)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135282)

Комментарий исходника

```
Returns whether saving the specified package is allowed
```

<a id="sym-1114723"></a>

## UUnrealEdEngine::UpdateVolumeActorVisibility

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 824 · prototype

```
void UUnrealEdEngine::UpdateVolumeActorVisibility(UClass * InVolumeActorClass=NULL,FLevelEditorViewportClient * InViewport=NULL)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135295)

Комментарий исходника

```
Updates the volume actor visibility for all viewports based on the passed in volume class

@param InVolumeActorClass	The type of volume actors to update.  If NULL is passed in all volume actor types are updated.
@param InViewport			The viewport where actor visibility should apply.  Pass NULL for all editor viewports.
```

<a id="sym-1114724"></a>

## UUnrealEdEngine::FixAnyInvertedBrushes

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 829 · prototype

```
void UUnrealEdEngine::FixAnyInvertedBrushes(UWorld * World)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135296)

Комментарий исходника

```
Identify any brushes whose sense is inverted and repair them
```

<a id="sym-1114725"></a>

## UUnrealEdEngine::GetSpriteCategoryIndex

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 838 · prototype

```
int32 UUnrealEdEngine::GetSpriteCategoryIndex(const FName & InSpriteCategory)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135287)

Комментарий исходника

```
Get the index of the provided sprite category

@param	InSpriteCategory	Sprite category to get the index of

@return	Index of the provided sprite category, if possible; INDEX_NONE otherwise
```

<a id="sym-1114726"></a>

## UUnrealEdEngine::ShowLightingStaticMeshInfoWindow

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 843 · prototype

```
void UUnrealEdEngine::ShowLightingStaticMeshInfoWindow()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135288)

Комментарий исходника

```
Shows the LightingStaticMeshInfoWindow, creating it first if it hasn't been initialized.
```

<a id="sym-1114727"></a>

## UUnrealEdEngine::OpenSceneStatsWindow

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 848 · prototype

```
void UUnrealEdEngine::OpenSceneStatsWindow()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135289)

Комментарий исходника

```
Shows the SceneStatsWindow, creating it first if it hasn't been initialized.
```

<a id="sym-1114728"></a>

## UUnrealEdEngine::OpenTextureStatsWindow

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 853 · prototype

```
void UUnrealEdEngine::OpenTextureStatsWindow()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135290)

Комментарий исходника

```
Shows the TextureStatsWindow, creating it first if it hasn't been initialized.
```

<a id="sym-1114729"></a>

## UUnrealEdEngine::GetSortedVolumeClasses

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 860 · prototype

```
void UUnrealEdEngine::GetSortedVolumeClasses(TArray<UClass * > * VolumeClasses)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135291)

Комментарий исходника

```
Puts all of the AVolume classes into the passed in array and sorts them by class name.

@param	VolumeClasses		Array to populate with AVolume classes.
```

<a id="sym-1114730"></a>

## UUnrealEdEngine::WarnIfDestinationLevelIsHidden

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 867 · prototype

```
bool UUnrealEdEngine::WarnIfDestinationLevelIsHidden(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124043)

Комментарий исходника

```
Checks the destination level visibility and warns the user if they are trying to paste to a hidden level, offering the option to cancel the operation or unhide the level that is hidden

@param InWorld			World context
```

<a id="sym-1114731"></a>

## UUnrealEdEngine::GeneratePackageThumbnailsIfRequired

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 872 · prototype

```
UPackage * UUnrealEdEngine::GeneratePackageThumbnailsIfRequired(const TCHAR * Str,FOutputDevice & Ar,TArray<FString> & ThumbNamesToUnload)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135404)

Комментарий исходника

```
Generate the package thumbails if they are needed.
```

<a id="sym-1114732"></a>

## UUnrealEdEngine::GetPackageAutoSaver

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 875 · function

```
IPackageAutoSaver & UUnrealEdEngine::GetPackageAutoSaver() const
```

Границы Ctags · строки 875–878

```
877 Возвращает *PackageAutoSaver
```

<a id="sym-1114733"></a>

## UUnrealEdEngine::HandleDumpModelGUIDCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 883 · prototype

```
bool UUnrealEdEngine::HandleDumpModelGUIDCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135405)

Комментарий исходника

```
Exec command handlers
```

<a id="sym-1114734"></a>

## UUnrealEdEngine::HandleModalTestCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 884 · prototype

```
bool UUnrealEdEngine::HandleModalTestCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135406)

<a id="sym-1114735"></a>

## UUnrealEdEngine::HandleDisallowExportCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 885 · prototype

```
bool UUnrealEdEngine::HandleDisallowExportCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135407)

<a id="sym-1114736"></a>

## UUnrealEdEngine::HandleDumpBPClassesCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 886 · prototype

```
bool UUnrealEdEngine::HandleDumpBPClassesCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135408)

<a id="sym-1114737"></a>

## UUnrealEdEngine::HandleFindOutdateInstancesCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 887 · prototype

```
bool UUnrealEdEngine::HandleFindOutdateInstancesCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135409)

<a id="sym-1114738"></a>

## UUnrealEdEngine::HandleDumpSelectionCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 888 · prototype

```
bool UUnrealEdEngine::HandleDumpSelectionCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135410)

<a id="sym-1114739"></a>

## UUnrealEdEngine::HandleBuildLightingCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 889 · prototype

```
bool UUnrealEdEngine::HandleBuildLightingCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135411)

<a id="sym-1114740"></a>

## UUnrealEdEngine::HandleBuildPathsCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 890 · prototype

```
bool UUnrealEdEngine::HandleBuildPathsCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135412)

<a id="sym-1114741"></a>

## UUnrealEdEngine::HandleRecreateLandscapeCollisionCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 891 · prototype

```
bool UUnrealEdEngine::HandleRecreateLandscapeCollisionCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135413)

<a id="sym-1114742"></a>

## UUnrealEdEngine::HandleRemoveLandscapeXYOffsetsCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 892 · prototype

```
bool UUnrealEdEngine::HandleRemoveLandscapeXYOffsetsCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135414)

<a id="sym-1114743"></a>

## UUnrealEdEngine::HandleDisasmScriptCommand

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 893 · prototype

```
bool UUnrealEdEngine::HandleDisasmScriptCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135415)

<a id="sym-1114744"></a>

## UUnrealEdEngine::IsComponentSelected

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 895 · prototype

```
bool UUnrealEdEngine::IsComponentSelected(const UPrimitiveComponent * PrimComponent)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125784)

<a id="sym-1114745"></a>

## UUnrealEdEngine::HasMountWritePermissionForPackage

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 898 · prototype

```
bool UUnrealEdEngine::HasMountWritePermissionForPackage(const FString & PackageName)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135304)

Комментарий исходника

```
Return if we have write permission under the mount point this packages lives in.
```

<a id="sym-1114746"></a>

## UUnrealEdEngine::DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 901 · prototype

```
UUnrealEdEngine::DECLARE_DELEGATE_RetVal(const TArray<FTemplateMapInfo> &,FGetTemplateMapInfos)
```

Явное объявление · строки 901–901

```
Объявляет одноадресный делегат. Аргументы объявления — (const TArray<FTemplateMapInfo> &,FGetTemplateMapInfos). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1114747"></a>

## UUnrealEdEngine::OnGetTemplateMapInfos

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 902 · function

```
FGetTemplateMapInfos & UUnrealEdEngine::OnGetTemplateMapInfos()
```

Границы Ctags · строки 902–902

```
902 Возвращает GetTemplateMapInfosDelegate
```

<a id="sym-1114748"></a>

## UUnrealEdEngine::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 905 · prototype

```
UUnrealEdEngine::DECLARE_MULTICAST_DELEGATE(FOnPasteActorsBegin)
```

Явное объявление · строки 905–905

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPasteActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1114749"></a>

## UUnrealEdEngine::OnPasteActorsBegin

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 906 · function

```
FOnPasteActorsBegin & UUnrealEdEngine::OnPasteActorsBegin()
```

Границы Ctags · строки 906–906

```
906 Возвращает OnPasteActorsBeginDelegate
```

<a id="sym-1114750"></a>

## UUnrealEdEngine::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 909 · function

```
UUnrealEdEngine::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPasteActorsEnd,const TArray<AActor * > &)
```

Границы Ctags · строки 909–910

```
910 Возвращает OnPasteActorsEndDelegate
```

<a id="sym-1114751"></a>

## UUnrealEdEngine::GetTemplateMapInfos

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 913 · prototype

```
const TArray<FTemplateMapInfo> & UUnrealEdEngine::GetTemplateMapInfos() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135272)

Комментарий исходника

```
Gets the canonical list of map templates that should be visible in new level picker. This function calls OnGetTemplateMapInfos to allow runtime override of the default maps
```

<a id="sym-1114752"></a>

## UUnrealEdEngine::GetProjectDefaultMapTemplates

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 916 · prototype

```
const TArray<FTemplateMapInfo> & UUnrealEdEngine::GetProjectDefaultMapTemplates() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135273)

Комментарий исходника

```
Gets the project default map templates without any runtime overrides
```

<a id="sym-1114753"></a>

## UUnrealEdEngine::OnEditorElementSelectionPtrChanged

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 920 · prototype

```
void UUnrealEdEngine::OnEditorElementSelectionPtrChanged(USelection * Selection,UTypedElementSelectionSet * OldSelectionSet,UTypedElementSelectionSet * NewSelectionSet)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125766)

Комментарий исходника

```
Called when the element selection set pointer set on the global editor selection changes
```

<a id="sym-1114754"></a>

## UUnrealEdEngine::OnEditorElementSelectionChanged

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 923 · prototype

```
void UUnrealEdEngine::OnEditorElementSelectionChanged(const UTypedElementSelectionSet * SelectionSet)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125767)

Комментарий исходника

```
Called when the element selection set associated with the global editor selection changes
```

<a id="sym-1114755"></a>

## UUnrealEdEngine::OnHISMTreeBuilt

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 926 · prototype

```
void UUnrealEdEngine::OnHISMTreeBuilt(UHierarchicalInstancedStaticMeshComponent * Component,bool bWasAsyncBuild)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135274)

Комментарий исходника

```
Called when a HISM tree has finished building
```

<a id="sym-1114756"></a>

## UUnrealEdEngine::GetChildHierarchyOfSelectedActor

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 957 · prototype

```
void UUnrealEdEngine::GetChildHierarchyOfSelectedActor(TArray<AActor * > & OutActorArray,AActor * ParentActor,const bool bExcludeSelectedChildren=false,const TOptional<bool> & bIsFindingHidden=TOptional<bool> ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124065)

Комментарий исходника

```
Helper function to recursively add the children of a given actor to the OutActorArray. This is used for Hide/Show Selected functions to
hide/show their child hierarchy. Set bExcludeSelectedChildren to true when calling this function in a loop of all selected actors, we
want the helper function to not travel down pre-selected children so there won't be duplicate entries and unnecessary complexity.
```

<a id="sym-1114757"></a>

## UUnrealEdEngine::Internal_HideSelected

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 963 · prototype

```
void UUnrealEdEngine::Internal_HideSelected(UWorld * InWorld,bool bApplyToChildHierarchy)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124066)

Комментарий исходника

```
Internal function to hide selected Actors, allows bApplyToChildHierarchy to define whether we also want to hide the
child hierarchies of the selected actors.
```

<a id="sym-1114758"></a>

## UUnrealEdEngine::Internal_UnhideSelected

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 969 · prototype

```
void UUnrealEdEngine::Internal_UnhideSelected(UWorld * InWorld,bool bApplyToChildHierarchy)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124081)

Комментарий исходника

```
Internal function to unhide selected Actors, allows bApplyToChildHierarchy to define whether we also want to unhide
the child hierarchies of the selected actors.
```

<a id="sym-1114759"></a>

## UUnrealEdEngine::Internal_ToggleSelectedVisibility

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 975 · prototype

```
void UUnrealEdEngine::Internal_ToggleSelectedVisibility(UWorld * InWorld,bool bApplyToChildHierarchy)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124070)

Комментарий исходника

```
Internal function to toggle the visibility of selected Actors, allows bApplyToChildHierarchy to define whether we also
want to toggle the child hierarchies of the selected actors.
```

<a id="sym-1114760"></a>

## UUnrealEdEngine::Internal_HideSelectedStartup

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 981 · prototype

```
void UUnrealEdEngine::Internal_HideSelectedStartup(UWorld * InWorld,bool bApplyToChildHierarchy)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124074)

Комментарий исходника

```
Internal function to hide selected Actors on startup, allows bApplyToChildHierarchy to define whether we also want to
hide the current child hierarchies of the selected actors.
```

<a id="sym-1114761"></a>

## UUnrealEdEngine::Internal_UnHideSelectedStartup

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 987 · prototype

```
void UUnrealEdEngine::Internal_UnHideSelectedStartup(UWorld * InWorld,bool bApplyToChildHierarchy)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124078)

Комментарий исходника

```
Internal function to unhide selected Actors on startup, allows bApplyToChildHierarchy to define whether we also want
to unhide the current child hierarchies of the selected actors.
```

<a id="sym-1114762"></a>

## UUnrealEdEngine::VerifyMountPointWritePermission

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 990 · prototype

```
bool UUnrealEdEngine::VerifyMountPointWritePermission(FName MountPoint)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135305)

Комментарий исходника

```
Verify if we have write permission under the specified mount point.
```

<a id="sym-1114763"></a>

## UUnrealEdEngine::OnContentPathMounted

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 993 · prototype

```
void UUnrealEdEngine::OnContentPathMounted(const FString & AssetPath,const FString & FileSystemPath)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135306)

Комментарий исходника

```
Delegate when a new mount point is added, used to test writing permission.
```

<a id="sym-1114764"></a>

## UUnrealEdEngine::OnContentPathDismounted

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 996 · prototype

```
void UUnrealEdEngine::OnContentPathDismounted(const FString & AssetPath,const FString & FileSystemPath)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135307)

Комментарий исходника

```
Delegate when a new mount point is removed, used to test writing permission.
```

<a id="sym-1114765"></a>

## UUnrealEdEngine::InternalGetNumDirtyPackagesThatNeedCheckout

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 1026 · prototype

```
int32 UUnrealEdEngine::InternalGetNumDirtyPackagesThatNeedCheckout(bool bCheckIfAny) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135428)

Комментарий исходника

```
Internal helper function to count how many dirty packages require checkout.

@param	bCheckIfAny		If true, checks instead if any packages need checkout.

@return	Returns the number of dirty packages that require checkout. If bCheckIfAny is true, returns 1 if any packages will require checkout.
```

<a id="sym-1114766"></a>

## UUnrealEdEngine::AddVisualizers

Source/Editor/UnrealEd/Classes/Editor/UnrealEdEngine.h, строка 1029 · prototype

```
void UUnrealEdEngine::AddVisualizers(AActor * Actor,TArray<FCachedComponentVisualizer> & Visualizers,TFunctionRef<bool (const TSharedPtr<FComponentVisualizer> &)> Condition)
```

Комментарий исходника

```
Internal function to filter and add visualizers to a specific list
```

<a id="sym-1114767"></a>

## FLightmassParameterValue::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Editor/UnrealEdTypes.h, строка 21 · prototype

```
FLightmassParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1114768"></a>

## FLightmassParameterValue::FLightmassParameterValue

Source/Editor/UnrealEd/Classes/Editor/UnrealEdTypes.h, строка 28 · function

```
FLightmassParameterValue::FLightmassParameterValue()
```

AST · строки 28–31

```
29 Инициализирует — : bOverride(false)
30 Пустое тело функции.
```

<a id="sym-1114769"></a>

## FLightmassBooleanParameterValue::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Editor/UnrealEdTypes.h, строка 39 · prototype

```
FLightmassBooleanParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1114770"></a>

## FLightmassBooleanParameterValue::FLightmassBooleanParameterValue

Source/Editor/UnrealEd/Classes/Editor/UnrealEdTypes.h, строка 46 · function

```
FLightmassBooleanParameterValue::FLightmassBooleanParameterValue()
```

AST · строки 46–49

```
47 Инициализирует — : ParameterValue(false)
48 Пустое тело функции.
```

<a id="sym-1114771"></a>

## FLightmassScalarParameterValue::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Editor/UnrealEdTypes.h, строка 57 · prototype

```
FLightmassScalarParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1114772"></a>

## FLightmassScalarParameterValue::FLightmassScalarParameterValue

Source/Editor/UnrealEd/Classes/Editor/UnrealEdTypes.h, строка 65 · function

```
FLightmassScalarParameterValue::FLightmassScalarParameterValue()
```

AST · строки 65–67

```
65 Инициализирует — : ParameterValue(0)
66 Пустое тело функции.
```

<a id="sym-1114773"></a>

## FLightmassScalarParameterValue::FLightmassScalarParameterValue

Source/Editor/UnrealEd/Classes/Editor/UnrealEdTypes.h, строка 68 · function

```
FLightmassScalarParameterValue::FLightmassScalarParameterValue(float InParameterValue)
```

AST · строки 68–70

```
68 Инициализирует — : ParameterValue(InParameterValue)
69 Пустое тело функции.
```

<a id="sym-1114774"></a>

## FLightmassParameterizedMaterialSettings::FLightmassParameterizedMaterialSettings

Source/Editor/UnrealEd/Classes/Editor/UnrealEdTypes.h, строка 99 · function

```
FLightmassParameterizedMaterialSettings::FLightmassParameterizedMaterialSettings()
```

AST · строки 99–103

```
100 Инициализирует — : EmissiveBoost(1.0f) , DiffuseBoost(1.0f) , ExportResolutionScale(1.0f)
103 Пустое тело функции.
```

<a id="sym-1114775"></a>

## UActorExporterT3D::UActorExporterT3D

Source/Editor/UnrealEd/Classes/Exporters/ActorExporterT3D.h, строка 21 · prototype

```
UActorExporterT3D::UActorExporterT3D(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125373)

<a id="sym-1114776"></a>

## UActorExporterT3D::ExportText

Source/Editor/UnrealEd/Classes/Exporters/ActorExporterT3D.h, строка 24 · prototype

```
bool UActorExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125374)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114777"></a>

## UActorExporterT3D::SupportsObject

Source/Editor/UnrealEd/Classes/Exporters/ActorExporterT3D.h, строка 25 · prototype

```
bool UActorExporterT3D::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125375)

<a id="sym-1114778"></a>

## UGroupActorExporterT3D::UGroupActorExporterT3D

Source/Editor/UnrealEd/Classes/Exporters/ActorExporterT3D.h, строка 34 · prototype

```
UGroupActorExporterT3D::UGroupActorExporterT3D(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125376)

<a id="sym-1114779"></a>

## UGroupActorExporterT3D::ExportText

Source/Editor/UnrealEd/Classes/Exporters/ActorExporterT3D.h, строка 37 · prototype

```
bool UGroupActorExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125377)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114780"></a>

## UPhysicsVolumeExporterT3D::UPhysicsVolumeExporterT3D

Source/Editor/UnrealEd/Classes/Exporters/ActorExporterT3D.h, строка 46 · prototype

```
UPhysicsVolumeExporterT3D::UPhysicsVolumeExporterT3D(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125378)

<a id="sym-1114781"></a>

## UPhysicsVolumeExporterT3D::ExportText

Source/Editor/UnrealEd/Classes/Exporters/ActorExporterT3D.h, строка 49 · prototype

```
bool UPhysicsVolumeExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125379)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114782"></a>

## UAnimSeqExportOption::ResetToDefault

Source/Editor/UnrealEd/Classes/Exporters/AnimSeqExportOption.h, строка 120 · prototype

```
void UAnimSeqExportOption::ResetToDefault()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116241)

<a id="sym-1114783"></a>

## UAnimSequenceExporterFBX::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/AnimSequenceExporterFBX.h, строка 22 · prototype

```
bool UAnimSequenceExporterFBX::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125418)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114784"></a>

## UExporterFBX::GetAutomatedExportOptionsFbx

Source/Editor/UnrealEd/Classes/Exporters/ExporterFbx.h, строка 23 · prototype

```
class:UFbxExportOption * UExporterFBX::GetAutomatedExportOptionsFbx()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125411)

<a id="sym-1114785"></a>

## UFbxExportOption::ResetToDefault

Source/Editor/UnrealEd/Classes/Exporters/FbxExportOption.h, строка 134 · prototype

```
void UFbxExportOption::ResetToDefault()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127532)

Комментарий исходника

```
Set all the FProperty to the CDO value
```

<a id="sym-1114786"></a>

## UFbxExportOption::SaveOptions

Source/Editor/UnrealEd/Classes/Exporters/FbxExportOption.h, строка 137 · prototype

```
void UFbxExportOption::SaveOptions()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127534)

Комментарий исходника

```
Save the FProperty to a local ini to retrieve the value the next time we call function LoadOptions()
```

<a id="sym-1114787"></a>

## UFbxExportOption::LoadOptions

Source/Editor/UnrealEd/Classes/Exporters/FbxExportOption.h, строка 140 · prototype

```
void UFbxExportOption::LoadOptions()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127533)

Комментарий исходника

```
Load the FProperty data from a local ini which the value was store by the function SaveOptions()
```

<a id="sym-1114788"></a>

## ULevelExporterFBX::ULevelExporterFBX

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterFBX.h, строка 23 · prototype

```
ULevelExporterFBX::ULevelExporterFBX(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125398)

<a id="sym-1114789"></a>

## ULevelExporterFBX::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterFBX.h, строка 26 · prototype

```
bool ULevelExporterFBX::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125403)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114790"></a>

## ULevelExporterLOD::ULevelExporterLOD

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterLOD.h, строка 24 · prototype

```
ULevelExporterLOD::ULevelExporterLOD(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125393)

<a id="sym-1114791"></a>

## ULevelExporterLOD::ExportText

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterLOD.h, строка 27 · prototype

```
bool ULevelExporterLOD::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125394)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114792"></a>

## ULevelExporterOBJ::ULevelExporterOBJ

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterOBJ.h, строка 24 · prototype

```
ULevelExporterOBJ::ULevelExporterOBJ(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125396)

<a id="sym-1114793"></a>

## ULevelExporterOBJ::ExportText

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterOBJ.h, строка 27 · prototype

```
bool ULevelExporterOBJ::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125397)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114794"></a>

## ULevelExporterSTL::ULevelExporterSTL

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterSTL.h, строка 24 · prototype

```
ULevelExporterSTL::ULevelExporterSTL(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125385)

<a id="sym-1114795"></a>

## ULevelExporterSTL::ExportText

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterSTL.h, строка 27 · prototype

```
bool ULevelExporterSTL::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125386)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114796"></a>

## ULevelExporterT3D::ULevelExporterT3D

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterT3D.h, строка 25 · prototype

```
ULevelExporterT3D::ULevelExporterT3D(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125380)

<a id="sym-1114797"></a>

## ULevelExporterT3D::ExportText

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterT3D.h, строка 28 · prototype

```
bool ULevelExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125381)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114798"></a>

## ULevelExporterT3D::ExportPackageObject

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterT3D.h, строка 29 · prototype

```
void ULevelExporterT3D::ExportPackageObject(FExportPackageParams & ExpPackageParams)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125383)

<a id="sym-1114799"></a>

## ULevelExporterT3D::ExportPackageInners

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterT3D.h, строка 30 · prototype

```
void ULevelExporterT3D::ExportPackageInners(FExportPackageParams & ExpPackageParams)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125384)

<a id="sym-1114800"></a>

## ULevelExporterT3D::ExportComponentExtra

Source/Editor/UnrealEd/Classes/Exporters/LevelExporterT3D.h, строка 31 · prototype

```
void ULevelExporterT3D::ExportComponentExtra(const FExportObjectInnerContext * Context,const TArray<UActorComponent * > & Components,FOutputDevice & Ar,uint32 PortFlags)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125382)

<a id="sym-1114801"></a>

## UModelExporterT3D::UModelExporterT3D

Source/Editor/UnrealEd/Classes/Exporters/ModelExporterT3D.h, строка 24 · prototype

```
UModelExporterT3D::UModelExporterT3D(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125370)

<a id="sym-1114802"></a>

## UModelExporterT3D::ExportText

Source/Editor/UnrealEd/Classes/Exporters/ModelExporterT3D.h, строка 27 · prototype

```
bool UModelExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125371)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114803"></a>

## UObjectExporterT3D::UObjectExporterT3D

Source/Editor/UnrealEd/Classes/Exporters/ObjectExporterT3D.h, строка 24 · prototype

```
UObjectExporterT3D::UObjectExporterT3D(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125366)

<a id="sym-1114804"></a>

## UObjectExporterT3D::ExportText

Source/Editor/UnrealEd/Classes/Exporters/ObjectExporterT3D.h, строка 28 · prototype

```
bool UObjectExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125367)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114805"></a>

## UPolysExporterOBJ::UPolysExporterOBJ

Source/Editor/UnrealEd/Classes/Exporters/PolysExporterOBJ.h, строка 24 · prototype

```
UPolysExporterOBJ::UPolysExporterOBJ(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125405)

<a id="sym-1114806"></a>

## UPolysExporterOBJ::ExportText

Source/Editor/UnrealEd/Classes/Exporters/PolysExporterOBJ.h, строка 27 · prototype

```
bool UPolysExporterOBJ::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125406)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114807"></a>

## UPolysExporterT3D::UPolysExporterT3D

Source/Editor/UnrealEd/Classes/Exporters/PolysExporterT3D.h, строка 24 · prototype

```
UPolysExporterT3D::UPolysExporterT3D(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125368)

<a id="sym-1114808"></a>

## UPolysExporterT3D::ExportText

Source/Editor/UnrealEd/Classes/Exporters/PolysExporterT3D.h, строка 27 · prototype

```
bool UPolysExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125369)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114809"></a>

## URenderTargetExporterPNG::SupportsObject

Source/Editor/UnrealEd/Classes/Exporters/RenderTargetExporterHDR.h, строка 25 · prototype

```
bool URenderTargetExporterPNG::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127060)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114810"></a>

## URenderTargetExporterPNG::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/RenderTargetExporterHDR.h, строка 26 · prototype

```
bool URenderTargetExporterPNG::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127061)

<a id="sym-1114811"></a>

## URenderTargetExporterEXR::SupportsObject

Source/Editor/UnrealEd/Classes/Exporters/RenderTargetExporterHDR.h, строка 38 · prototype

```
bool URenderTargetExporterEXR::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127063)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114812"></a>

## URenderTargetExporterEXR::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/RenderTargetExporterHDR.h, строка 39 · prototype

```
bool URenderTargetExporterEXR::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127064)

<a id="sym-1114813"></a>

## USequenceExporterT3D::USequenceExporterT3D

Source/Editor/UnrealEd/Classes/Exporters/SequenceExporterT3D.h, строка 24 · prototype

```
USequenceExporterT3D::USequenceExporterT3D(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125407)

<a id="sym-1114814"></a>

## USequenceExporterT3D::ExportText

Source/Editor/UnrealEd/Classes/Exporters/SequenceExporterT3D.h, строка 27 · prototype

```
bool USequenceExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125408)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114815"></a>

## USkeletalMeshExporterFBX::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/SkeletalMeshExporterFBX.h, строка 22 · prototype

```
bool USkeletalMeshExporterFBX::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125416)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114816"></a>

## USoundExporterOGG::USoundExporterOGG

Source/Editor/UnrealEd/Classes/Exporters/SoundExporterOGG.h, строка 18 · prototype

```
USoundExporterOGG::USoundExporterOGG(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125358)

<a id="sym-1114817"></a>

## USoundExporterOGG::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/SoundExporterOGG.h, строка 21 · prototype

```
bool USoundExporterOGG::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125360)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114818"></a>

## USoundExporterOGG::SupportsObject

Source/Editor/UnrealEd/Classes/Exporters/SoundExporterOGG.h, строка 22 · prototype

```
bool USoundExporterOGG::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125359)

<a id="sym-1114819"></a>

## USoundExporterWAV::USoundExporterWAV

Source/Editor/UnrealEd/Classes/Exporters/SoundExporterWAV.h, строка 18 · prototype

```
USoundExporterWAV::USoundExporterWAV(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125355)

<a id="sym-1114820"></a>

## USoundExporterWAV::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/SoundExporterWAV.h, строка 21 · prototype

```
bool USoundExporterWAV::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125357)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114821"></a>

## USoundExporterWAV::SupportsObject

Source/Editor/UnrealEd/Classes/Exporters/SoundExporterWAV.h, строка 22 · prototype

```
bool USoundExporterWAV::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125356)

<a id="sym-1114822"></a>

## USoundSurroundExporterWAV::USoundSurroundExporterWAV

Source/Editor/UnrealEd/Classes/Exporters/SoundSurroundExporterWAV.h, строка 22 · prototype

```
USoundSurroundExporterWAV::USoundSurroundExporterWAV(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125361)

<a id="sym-1114823"></a>

## USoundSurroundExporterWAV::GetFileCount

Source/Editor/UnrealEd/Classes/Exporters/SoundSurroundExporterWAV.h, строка 25 · prototype

```
int32 USoundSurroundExporterWAV::GetFileCount(UObject * Object) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125363)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114824"></a>

## USoundSurroundExporterWAV::GetUniqueFilename

Source/Editor/UnrealEd/Classes/Exporters/SoundSurroundExporterWAV.h, строка 26 · prototype

```
FString USoundSurroundExporterWAV::GetUniqueFilename(UObject * Object,const TCHAR * Filename,int32 FileIndex,int32 FileCount) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125364)

<a id="sym-1114825"></a>

## USoundSurroundExporterWAV::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/SoundSurroundExporterWAV.h, строка 27 · prototype

```
bool USoundSurroundExporterWAV::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125365)

<a id="sym-1114826"></a>

## USoundSurroundExporterWAV::SupportsObject

Source/Editor/UnrealEd/Classes/Exporters/SoundSurroundExporterWAV.h, строка 28 · prototype

```
bool USoundSurroundExporterWAV::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125362)

<a id="sym-1114827"></a>

## UStaticMeshExporterFBX::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/StaticMeshExporterFBX.h, строка 22 · prototype

```
bool UStaticMeshExporterFBX::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125414)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114828"></a>

## UStaticMeshExporterOBJ::ExportText

Source/Editor/UnrealEd/Classes/Exporters/StaticMeshExporterOBJ.h, строка 23 · prototype

```
bool UStaticMeshExporterOBJ::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125410)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114829"></a>

## UTextBufferExporterTXT::UTextBufferExporterTXT

Source/Editor/UnrealEd/Classes/Exporters/TextBufferExporterTXT.h, строка 24 · prototype

```
UTextBufferExporterTXT::UTextBufferExporterTXT(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125353)

<a id="sym-1114830"></a>

## UTextBufferExporterTXT::ExportText

Source/Editor/UnrealEd/Classes/Exporters/TextBufferExporterTXT.h, строка 27 · prototype

```
bool UTextBufferExporterTXT::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125354)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114831"></a>

## UTextureCubeExporterHDR::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/TextureCubeExporterHDR.h, строка 20 · prototype

```
bool UTextureCubeExporterHDR::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127066)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114832"></a>

## UTextureExporterBMP::SupportsTexture

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterBMP.h, строка 20 · prototype

```
bool UTextureExporterBMP::SupportsTexture(UTexture * Texture) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127046)

<a id="sym-1114833"></a>

## UTextureExporterDDS::SupportsObject

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterDDS.h, строка 21 · prototype

```
bool UTextureExporterDDS::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127035)

<a id="sym-1114834"></a>

## UTextureExporterDDS::SupportsTexture

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterDDS.h, строка 24 · function

```
bool UTextureExporterDDS::SupportsTexture(UTexture * Texture) const
```

AST · строки 24–24

```
24 Вызывает check(0)
24 Возвращает true
```

<a id="sym-1114835"></a>

## UTextureExporterDDS::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterDDS.h, строка 26 · prototype

```
bool UTextureExporterDDS::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127036)

<a id="sym-1114836"></a>

## UTextureExporterEXR::SupportsTexture

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterEXR.h, строка 20 · prototype

```
bool UTextureExporterEXR::SupportsTexture(UTexture * Texture) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127055)

<a id="sym-1114837"></a>

## UTextureExporterGeneric::SupportsObject

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterGeneric.h, строка 20 · prototype

```
bool UTextureExporterGeneric::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127041)

<a id="sym-1114838"></a>

## UTextureExporterGeneric::GetFileCount

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterGeneric.h, строка 21 · prototype

```
int32 UTextureExporterGeneric::GetFileCount(UObject * Object) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127042)

<a id="sym-1114839"></a>

## UTextureExporterGeneric::GetUniqueFilename

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterGeneric.h, строка 22 · prototype

```
FString UTextureExporterGeneric::GetUniqueFilename(UObject * Object,const TCHAR * Filename,int32 FileIndex,int32 FileCount) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127043)

<a id="sym-1114840"></a>

## UTextureExporterGeneric::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterGeneric.h, строка 23 · prototype

```
bool UTextureExporterGeneric::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127044)

<a id="sym-1114841"></a>

## UTextureExporterGeneric::SupportsTexture

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterGeneric.h, строка 26 · function

```
bool UTextureExporterGeneric::SupportsTexture(UTexture * Texture) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1114842"></a>

## UTextureExporterGeneric::GetExportTexture

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterGeneric.h, строка 29 · prototype

```
class:UTexture * UTextureExporterGeneric::GetExportTexture(UObject * Object) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127040)

<a id="sym-1114843"></a>

## UTextureExporterHDR::SupportsTexture

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterHDR.h, строка 20 · prototype

```
bool UTextureExporterHDR::SupportsTexture(UTexture * Texture) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127049)

<a id="sym-1114844"></a>

## UTextureExporterPNG::SupportsTexture

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterPNG.h, строка 20 · prototype

```
bool UTextureExporterPNG::SupportsTexture(UTexture * Texture) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127052)

<a id="sym-1114845"></a>

## UTextureExporterJPEG::SupportsObject

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterPNG.h, строка 40 · prototype

```
bool UTextureExporterJPEG::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127069)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114846"></a>

## UTextureExporterJPEG::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterPNG.h, строка 41 · prototype

```
bool UTextureExporterJPEG::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127070)

<a id="sym-1114847"></a>

## UTextureExporterUEJPEG::SupportsObject

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterPNG.h, строка 52 · prototype

```
bool UTextureExporterUEJPEG::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127073)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114848"></a>

## UTextureExporterUEJPEG::ExportBinary

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterPNG.h, строка 53 · prototype

```
bool UTextureExporterUEJPEG::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127074)

<a id="sym-1114849"></a>

## UTextureExporterTGA::SupportsTexture

Source/Editor/UnrealEd/Classes/Exporters/TextureExporterTGA.h, строка 20 · prototype

```
bool UTextureExporterTGA::SupportsTexture(UTexture * Texture) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127077)

<a id="sym-1114850"></a>

## UVectorFieldExporter::UVectorFieldExporter

Source/Editor/UnrealEd/Classes/Exporters/VectorFieldExporter.h, строка 19 · prototype

```
UVectorFieldExporter::UVectorFieldExporter(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1128.md#sym-1127448)

<a id="sym-1114851"></a>

## UVectorFieldExporter::ExportText

Source/Editor/UnrealEd/Classes/Exporters/VectorFieldExporter.h, строка 22 · prototype

```
bool UVectorFieldExporter::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Ar,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127449)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1114852"></a>

## UAimOffsetBlendSpaceFactory1D::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AimOffsetBlendSpaceFactory1D.h, строка 20 · prototype

```
UObject * UAimOffsetBlendSpaceFactory1D::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127186)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114853"></a>

## UAimOffsetBlendSpaceFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AimOffsetBlendSpaceFactoryNew.h, строка 20 · prototype

```
UObject * UAimOffsetBlendSpaceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127184)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114854"></a>

## UAnimBankFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/AnimBankFactory.h, строка 27 · prototype

```
bool UAnimBankFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126817)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114855"></a>

## UAnimBankFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AnimBankFactory.h, строка 28 · prototype

```
UObject * UAnimBankFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126818)

<a id="sym-1114856"></a>

## UAnimBankFactory::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/AnimBankFactory.h, строка 29 · function

```
bool UAnimBankFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1114857"></a>

## UAnimBankFactory::OnTargetSkeletonSelected

Source/Editor/UnrealEd/Classes/Factories/AnimBankFactory.h, строка 33 · prototype

```
void UAnimBankFactory::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126819)

<a id="sym-1114858"></a>

## UAnimBankDataFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/AnimBankFactory.h, строка 44 · prototype

```
bool UAnimBankDataFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126821)

<a id="sym-1114859"></a>

## UAnimBankDataFactory::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/AnimBankFactory.h, строка 45 · function

```
bool UAnimBankDataFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1114860"></a>

## UAnimBlueprintFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 42 · prototype

```
FText UAnimBlueprintFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126844)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114861"></a>

## UAnimBlueprintFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 43 · prototype

```
bool UAnimBlueprintFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126845)

<a id="sym-1114862"></a>

## UAnimBlueprintFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 44 · prototype

```
UObject * UAnimBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126846)

<a id="sym-1114863"></a>

## UAnimBlueprintFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 45 · prototype

```
UObject * UAnimBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126847)

<a id="sym-1114864"></a>

## UAnimLayerInterfaceFactory::UAnimLayerInterfaceFactory

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 54 · prototype

```
UAnimLayerInterfaceFactory::UAnimLayerInterfaceFactory()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126848)

<a id="sym-1114865"></a>

## UAnimLayerInterfaceFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 57 · prototype

```
FText UAnimLayerInterfaceFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126850)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-1114866"></a>

## UAnimLayerInterfaceFactory::GetNewAssetThumbnailOverride

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 58 · prototype

```
FName UAnimLayerInterfaceFactory::GetNewAssetThumbnailOverride() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126851)

<a id="sym-1114867"></a>

## UAnimLayerInterfaceFactory::GetMenuCategories

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 59 · prototype

```
uint32 UAnimLayerInterfaceFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126852)

<a id="sym-1114868"></a>

## UAnimLayerInterfaceFactory::GetToolTip

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 60 · prototype

```
FText UAnimLayerInterfaceFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126853)

<a id="sym-1114869"></a>

## UAnimLayerInterfaceFactory::GetToolTipDocumentationExcerpt

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 61 · prototype

```
FString UAnimLayerInterfaceFactory::GetToolTipDocumentationExcerpt() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126854)

<a id="sym-1114870"></a>

## UAnimLayerInterfaceFactory::GetDefaultNewAssetName

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 62 · prototype

```
FString UAnimLayerInterfaceFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126855)

<a id="sym-1114871"></a>

## UAnimLayerInterfaceFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/AnimBlueprintFactory.h, строка 63 · prototype

```
bool UAnimLayerInterfaceFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126849)

<a id="sym-1114872"></a>

## UAnimBoneCompressionSettingsFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AnimBoneCompressionSettingsFactory.h, строка 15 · prototype

```
UObject * UAnimBoneCompressionSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126857)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114873"></a>

## UAnimCompositeFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/AnimCompositeFactory.h, строка 34 · prototype

```
bool UAnimCompositeFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126859)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114874"></a>

## UAnimCompositeFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AnimCompositeFactory.h, строка 35 · prototype

```
UObject * UAnimCompositeFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126860)

<a id="sym-1114875"></a>

## UAnimCompositeFactory::OnTargetSkeletonSelected

Source/Editor/UnrealEd/Classes/Factories/AnimCompositeFactory.h, строка 39 · prototype

```
void UAnimCompositeFactory::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126861)

<a id="sym-1114876"></a>

## UAnimCurveCompressionSettingsFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AnimCurveCompressionSettingsFactory.h, строка 15 · prototype

```
UObject * UAnimCurveCompressionSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126863)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114877"></a>

## UAnimMontageFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/AnimMontageFactory.h, строка 35 · prototype

```
bool UAnimMontageFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126865)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114878"></a>

## UAnimMontageFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AnimMontageFactory.h, строка 36 · prototype

```
UObject * UAnimMontageFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126866)

<a id="sym-1114879"></a>

## UAnimMontageFactory::EnsureStartingSection

Source/Editor/UnrealEd/Classes/Factories/AnimMontageFactory.h, строка 40 · prototype

```
bool UAnimMontageFactory::EnsureStartingSection(UAnimMontage * Montage)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126868)

Комментарий исходника

```
Ensure there is at least one section in the montage and that the first section starts at T=0.f
```

<a id="sym-1114880"></a>

## UAnimMontageFactory::OnTargetSkeletonSelected

Source/Editor/UnrealEd/Classes/Factories/AnimMontageFactory.h, строка 43 · prototype

```
void UAnimMontageFactory::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126867)

<a id="sym-1114881"></a>

## UAnimSequenceFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/AnimSequenceFactory.h, строка 30 · prototype

```
bool UAnimSequenceFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126870)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114882"></a>

## UAnimSequenceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AnimSequenceFactory.h, строка 31 · prototype

```
UObject * UAnimSequenceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126871)

<a id="sym-1114883"></a>

## UAnimSequenceFactory::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/AnimSequenceFactory.h, строка 32 · function

```
bool UAnimSequenceFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1114884"></a>

## UAnimSequenceFactory::OnTargetSkeletonSelected

Source/Editor/UnrealEd/Classes/Factories/AnimSequenceFactory.h, строка 36 · prototype

```
void UAnimSequenceFactory::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126872)

<a id="sym-1114885"></a>

## UAnimStreamableFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/AnimStreamableFactory.h, строка 30 · prototype

```
bool UAnimStreamableFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126874)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114886"></a>

## UAnimStreamableFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/AnimStreamableFactory.h, строка 31 · prototype

```
UObject * UAnimStreamableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126875)

<a id="sym-1114887"></a>

## UBlendSpaceFactory1D::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/BlendSpaceFactory1D.h, строка 31 · prototype

```
bool UBlendSpaceFactory1D::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127180)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114888"></a>

## UBlendSpaceFactory1D::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/BlendSpaceFactory1D.h, строка 32 · prototype

```
UObject * UBlendSpaceFactory1D::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127181)

<a id="sym-1114889"></a>

## UBlendSpaceFactory1D::OnTargetSkeletonSelected

Source/Editor/UnrealEd/Classes/Factories/BlendSpaceFactory1D.h, строка 36 · prototype

```
void UBlendSpaceFactory1D::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127182)

<a id="sym-1114890"></a>

## UBlendSpaceFactoryNew::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/BlendSpaceFactoryNew.h, строка 31 · prototype

```
bool UBlendSpaceFactoryNew::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127176)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114891"></a>

## UBlendSpaceFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/BlendSpaceFactoryNew.h, строка 32 · prototype

```
UObject * UBlendSpaceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127177)

<a id="sym-1114892"></a>

## UBlendSpaceFactoryNew::OnTargetSkeletonSelected

Source/Editor/UnrealEd/Classes/Factories/BlendSpaceFactoryNew.h, строка 36 · prototype

```
void UBlendSpaceFactoryNew::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127178)

<a id="sym-1114893"></a>

## UBlueprintFactory::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/Factories/BlueprintFactory.h, строка 36 · prototype

```
UBlueprintFactory::DECLARE_DELEGATE_OneParam(FOnConfigureProperties,FClassViewerInitializationOptions *)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConfigureProperties,FClassViewerInitializationOptions *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1114894"></a>

## UBlueprintFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/BlueprintFactory.h, строка 40 · prototype

```
bool UBlueprintFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127130)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-1114895"></a>

## UBlueprintFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/BlueprintFactory.h, строка 41 · prototype

```
UObject * UBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127131)

<a id="sym-1114896"></a>

## UBlueprintFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/BlueprintFactory.h, строка 42 · prototype

```
UObject * UBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127132)

<a id="sym-1114897"></a>

## UBlueprintFunctionLibraryFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/BlueprintFunctionLibraryFactory.h, строка 20 · prototype

```
FText UBlueprintFunctionLibraryFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127142)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1114898"></a>

## UBlueprintFunctionLibraryFactory::GetNewAssetThumbnailOverride

Source/Editor/UnrealEd/Classes/Factories/BlueprintFunctionLibraryFactory.h, строка 21 · prototype

```
FName UBlueprintFunctionLibraryFactory::GetNewAssetThumbnailOverride() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127143)

<a id="sym-1114899"></a>

## UBlueprintFunctionLibraryFactory::GetMenuCategories

Source/Editor/UnrealEd/Classes/Factories/BlueprintFunctionLibraryFactory.h, строка 22 · prototype

```
uint32 UBlueprintFunctionLibraryFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127144)

<a id="sym-1114900"></a>

## UBlueprintFunctionLibraryFactory::GetToolTip

Source/Editor/UnrealEd/Classes/Factories/BlueprintFunctionLibraryFactory.h, строка 23 · prototype

```
FText UBlueprintFunctionLibraryFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127145)

<a id="sym-1114901"></a>

## UBlueprintFunctionLibraryFactory::GetToolTipDocumentationExcerpt

Source/Editor/UnrealEd/Classes/Factories/BlueprintFunctionLibraryFactory.h, строка 24 · prototype

```
FString UBlueprintFunctionLibraryFactory::GetToolTipDocumentationExcerpt() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127146)

<a id="sym-1114902"></a>

## UBlueprintFunctionLibraryFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/BlueprintFunctionLibraryFactory.h, строка 25 · prototype

```
UObject * UBlueprintFunctionLibraryFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127147)

<a id="sym-1114903"></a>

## UBlueprintFunctionLibraryFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/BlueprintFunctionLibraryFactory.h, строка 26 · prototype

```
bool UBlueprintFunctionLibraryFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127148)

<a id="sym-1114904"></a>

## UBlueprintFunctionLibraryFactory::GetDefaultNewAssetName

Source/Editor/UnrealEd/Classes/Factories/BlueprintFunctionLibraryFactory.h, строка 27 · prototype

```
FString UBlueprintFunctionLibraryFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127149)

<a id="sym-1114905"></a>

## UBlueprintInterfaceFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/BlueprintInterfaceFactory.h, строка 20 · prototype

```
FText UBlueprintInterfaceFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127151)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1114906"></a>

## UBlueprintInterfaceFactory::GetNewAssetThumbnailOverride

Source/Editor/UnrealEd/Classes/Factories/BlueprintInterfaceFactory.h, строка 21 · prototype

```
FName UBlueprintInterfaceFactory::GetNewAssetThumbnailOverride() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127152)

<a id="sym-1114907"></a>

## UBlueprintInterfaceFactory::GetMenuCategories

Source/Editor/UnrealEd/Classes/Factories/BlueprintInterfaceFactory.h, строка 22 · prototype

```
uint32 UBlueprintInterfaceFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127153)

<a id="sym-1114908"></a>

## UBlueprintInterfaceFactory::GetToolTip

Source/Editor/UnrealEd/Classes/Factories/BlueprintInterfaceFactory.h, строка 23 · prototype

```
FText UBlueprintInterfaceFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127154)

<a id="sym-1114909"></a>

## UBlueprintInterfaceFactory::GetToolTipDocumentationExcerpt

Source/Editor/UnrealEd/Classes/Factories/BlueprintInterfaceFactory.h, строка 24 · prototype

```
FString UBlueprintInterfaceFactory::GetToolTipDocumentationExcerpt() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127155)

<a id="sym-1114910"></a>

## UBlueprintInterfaceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/BlueprintInterfaceFactory.h, строка 25 · prototype

```
UObject * UBlueprintInterfaceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127156)

<a id="sym-1114911"></a>

## UBlueprintInterfaceFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/BlueprintInterfaceFactory.h, строка 26 · prototype

```
bool UBlueprintInterfaceFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127157)

<a id="sym-1114912"></a>

## UBlueprintInterfaceFactory::GetDefaultNewAssetName

Source/Editor/UnrealEd/Classes/Factories/BlueprintInterfaceFactory.h, строка 27 · prototype

```
FString UBlueprintInterfaceFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127158)

<a id="sym-1114913"></a>

## UBlueprintMacroFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/BlueprintMacroFactory.h, строка 20 · prototype

```
FText UBlueprintMacroFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127134)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1114914"></a>

## UBlueprintMacroFactory::GetNewAssetThumbnailOverride

Source/Editor/UnrealEd/Classes/Factories/BlueprintMacroFactory.h, строка 21 · prototype

```
FName UBlueprintMacroFactory::GetNewAssetThumbnailOverride() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127135)

<a id="sym-1114915"></a>

## UBlueprintMacroFactory::GetMenuCategories

Source/Editor/UnrealEd/Classes/Factories/BlueprintMacroFactory.h, строка 22 · prototype

```
uint32 UBlueprintMacroFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127136)

<a id="sym-1114916"></a>

## UBlueprintMacroFactory::GetToolTip

Source/Editor/UnrealEd/Classes/Factories/BlueprintMacroFactory.h, строка 23 · prototype

```
FText UBlueprintMacroFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127137)

<a id="sym-1114917"></a>

## UBlueprintMacroFactory::GetToolTipDocumentationExcerpt

Source/Editor/UnrealEd/Classes/Factories/BlueprintMacroFactory.h, строка 24 · prototype

```
FString UBlueprintMacroFactory::GetToolTipDocumentationExcerpt() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127138)

<a id="sym-1114918"></a>

## UBlueprintMacroFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/BlueprintMacroFactory.h, строка 25 · prototype

```
UObject * UBlueprintMacroFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127139)

<a id="sym-1114919"></a>

## UBlueprintMacroFactory::GetDefaultNewAssetName

Source/Editor/UnrealEd/Classes/Factories/BlueprintMacroFactory.h, строка 26 · prototype

```
FString UBlueprintMacroFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127140)

<a id="sym-1114920"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCSVImportFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1114921"></a>

## FCSVImportSettings::FCSVImportSettings

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 40 · prototype

```
FCSVImportSettings::FCSVImportSettings()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126877)

<a id="sym-1114922"></a>

## UCSVImportFactory::IsAutomatedImport

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 66 · prototype

```
bool UCSVImportFactory::IsAutomatedImport() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126880)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114923"></a>

## UCSVImportFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 67 · prototype

```
FText UCSVImportFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126881)

<a id="sym-1114924"></a>

## UCSVImportFactory::FactoryCreateFile

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 68 · prototype

```
UObject * UCSVImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126886)

<a id="sym-1114925"></a>

## UCSVImportFactory::FactoryCreateText

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 70 · prototype

```
UObject * UCSVImportFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126887)

<a id="sym-1114926"></a>

## UCSVImportFactory::DoesSupportClass

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 73 · prototype

```
bool UCSVImportFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126882)

<a id="sym-1114927"></a>

## UCSVImportFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 74 · prototype

```
bool UCSVImportFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126883)

<a id="sym-1114928"></a>

## UCSVImportFactory::GetImportSettingsParser

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 75 · prototype

```
IImportSettingsParser * UCSVImportFactory::GetImportSettingsParser()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126884)

<a id="sym-1114929"></a>

## UCSVImportFactory::CleanUp

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 76 · prototype

```
void UCSVImportFactory::CleanUp()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126885)

<a id="sym-1114930"></a>

## UCSVImportFactory::ReimportCSV

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 79 · prototype

```
EReimportResult::Type UCSVImportFactory::ReimportCSV(UObject * Obj)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126888)

Комментарий исходника

```
Reimport an object that was created based on a CSV
```

<a id="sym-1114931"></a>

## UCSVImportFactory::ParseFromJson

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 84 · prototype

```
void UCSVImportFactory::ParseFromJson(TSharedRef<class FJsonObject> ImportSettingsJson)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126889)

Комментарий исходника

```
IImportSettings interface
```

<a id="sym-1114932"></a>

## UCSVImportFactory::DoImportDataTable

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 87 · prototype

```
TArray<FString> UCSVImportFactory::DoImportDataTable(const FCSVImportSettings & ImportSettings,class UDataTable * TargetDataTable)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126892)

<a id="sym-1114933"></a>

## UCSVImportFactory::DoImportCurveTable

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 88 · prototype

```
TArray<FString> UCSVImportFactory::DoImportCurveTable(const FCSVImportSettings & ImportSettings,class UCurveTable * TargetCurveTable)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126893)

<a id="sym-1114934"></a>

## UCSVImportFactory::DoImportCurve

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 89 · prototype

```
TArray<FString> UCSVImportFactory::DoImportCurve(const FCSVImportSettings & InImportSettings,class UCurveBase * TargetCurve)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126894)

<a id="sym-1114935"></a>

## UCSVImportFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 93 · prototype

```
EReimportResult::Type UCSVImportFactory::Reimport(UObject * Obj,const FString & Path)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126890)

Комментарий исходника

```
Reimport object from the given path
```

<a id="sym-1114936"></a>

## UCSVImportFactory::CopyRow

Source/Editor/UnrealEd/Classes/Factories/CSVImportFactory.h, строка 98 · prototype

```
TUniquePtr<uint8[]> UCSVImportFactory::CopyRow(const uint8 * RowData,const UScriptStruct * RowStruct) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126891)

Комментарий исходника

```
Function to Copy DataTable row to avoid dangling pointers
```

<a id="sym-1114937"></a>

## UCanvasRenderTarget2DFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/CanvasRenderTarget2DFactoryNew.h, строка 33 · prototype

```
UObject * UCanvasRenderTarget2DFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126999)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114938"></a>

## UCompositeCurveTableFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/CompositeCurveTableFactory.h, строка 14 · prototype

```
UObject * UCompositeCurveTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126912)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114939"></a>

## UCompositeCurveTableFactory::MakeNewCurveTable

Source/Editor/UnrealEd/Classes/Factories/CompositeCurveTableFactory.h, строка 18 · prototype

```
UCurveTable * UCompositeCurveTableFactory::MakeNewCurveTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126913)

<a id="sym-1114940"></a>

## UCompositeDataTableFactory::MakeNewDataTable

Source/Editor/UnrealEd/Classes/Factories/CompositeDataTableFactory.h, строка 14 · prototype

```
UDataTable * UCompositeDataTableFactory::MakeNewDataTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126915)

<a id="sym-1114941"></a>

## UCurveFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/CurveFactory.h, строка 26 · prototype

```
bool UCurveFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127160)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-1114942"></a>

## UCurveFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/CurveFactory.h, строка 27 · prototype

```
UObject * UCurveFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127161)

<a id="sym-1114943"></a>

## UCurveFloatFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/CurveFactory.h, строка 41 · prototype

```
bool UCurveFloatFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127163)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1114944"></a>

## UCurveFloatFactory::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/CurveFactory.h, строка 42 · function

```
bool UCurveFloatFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1114945"></a>

## UCurveLinearColorFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/CurveFactory.h, строка 56 · prototype

```
bool UCurveLinearColorFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127165)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1114946"></a>

## UCurveLinearColorFactory::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/CurveFactory.h, строка 57 · function

```
bool UCurveLinearColorFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-1114947"></a>

## UCurveVectorFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/CurveFactory.h, строка 71 · prototype

```
bool UCurveVectorFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127167)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1114948"></a>

## UCurveVectorFactory::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/CurveFactory.h, строка 72 · function

```
bool UCurveVectorFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-1114949"></a>

## UCurveImportFactory::FactoryCreateText

Source/Editor/UnrealEd/Classes/Factories/CurveImportFactory.h, строка 20 · prototype

```
UObject * UCurveImportFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127169)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114950"></a>

## UCurveLinearColorAtlasFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/CurveLinearColorAtlasFactory.h, строка 23 · prototype

```
FText UCurveLinearColorAtlasFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127001)

<a id="sym-1114951"></a>

## UCurveLinearColorAtlasFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/CurveLinearColorAtlasFactory.h, строка 26 · prototype

```
UObject * UCurveLinearColorAtlasFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127002)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114952"></a>

## UCurveTableFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/CurveTableFactory.h, строка 22 · prototype

```
bool UCurveTableFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126918)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-1114953"></a>

## UCurveTableFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/CurveTableFactory.h, строка 23 · prototype

```
UObject * UCurveTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126917)

<a id="sym-1114954"></a>

## UCurveTableFactory::MakeNewCurveTable

Source/Editor/UnrealEd/Classes/Factories/CurveTableFactory.h, строка 27 · prototype

```
UCurveTable * UCurveTableFactory::MakeNewCurveTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126921)

<a id="sym-1114955"></a>

## UDataAssetFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/DataAssetFactory.h, строка 22 · prototype

```
bool UDataAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127173)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1114956"></a>

## UDataAssetFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/DataAssetFactory.h, строка 23 · prototype

```
UObject * UDataAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127174)

<a id="sym-1114957"></a>

## UDataTableFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/DataTableFactory.h, строка 21 · prototype

```
bool UDataTableFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126923)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114958"></a>

## UDataTableFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/DataTableFactory.h, строка 22 · prototype

```
UObject * UDataTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126933)

<a id="sym-1114959"></a>

## UDataTableFactory::MakeNewDataTable

Source/Editor/UnrealEd/Classes/Factories/DataTableFactory.h, строка 26 · prototype

```
UDataTable * UDataTableFactory::MakeNewDataTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126934)

<a id="sym-1114960"></a>

## UEnumFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/EnumFactory.h, строка 16 · prototype

```
UObject * UEnumFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127188)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1114961"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 35 · prototype

```
ENUM_CLASS_FLAGS(EFactoryCreateWorkflow)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1114962"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 37 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFactoryConfigurePropertiesAsyncComplete,UFactory *)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFactoryConfigurePropertiesAsyncComplete,UFactory *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1114963"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 38 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFactoryConfigurePropertiesAsyncCancelled,UFactory *)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFactoryConfigurePropertiesAsyncCancelled,UFactory *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1114964"></a>

## UFactory::CanCreateNew

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 55 · function

```
bool UFactory::CanCreateNew() const
```

AST · строки 55–58

```
57 Возвращает bCreateNew
```

<a id="sym-1114965"></a>

## UFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 65 · prototype

```
bool UFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127244)

Комментарий исходника

```
Whether the specified file can be imported by this factory.

@return true if the file is supported, false otherwise.
```

<a id="sym-1114966"></a>

## UFactory::CanImportBeCanceled

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 73 · function

```
bool UFactory::CanImportBeCanceled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-1114967"></a>

## UFactory::ScriptFactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 84 · prototype

```
bool UFactory::ScriptFactoryCanImport(const FString & Filename)
```

Явное объявление · строки 84–84

```
84 Объявляет событие UFactory::ScriptFactoryCanImport для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1114968"></a>

## UFactory::FactoryCreateFile

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 103 · prototype

```
UObject * UFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127243)

Комментарий исходника

```
Create a new object by importing it from a file name.

The default implementation of this method will load the contents of the entire
file into a byte buffer and call FactoryCreateBinary. User defined factories
may override this behavior to process the provided file name on their own.

@param InClass
@param InParent
@param InName
@param Flags
@param Filename
@param Parms
@param Warn
@param bOutOperationCanceled Will indicate whether the user canceled the import.
@return The new object.
```

<a id="sym-1114969"></a>

## UFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 117 · function

```
UObject * UFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

Возвращает результат FactoryCreateNew с аргументами InClass, InParent, InName, Flags, Context, Warn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает FactoryCreateNew(InClass, InParent, InName, Flags, Context, Warn)
```

<a id="sym-1114970"></a>

## UFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 133 · function

```
UObject * UFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 133–136

```
135 Возвращает nullptr
```

<a id="sym-1114971"></a>

## UFactory::ImportObject

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 138 · prototype

```
UObject * UFactory::ImportObject(UClass * InClass,UObject * InOuter,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,bool & OutCanceled)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127245)

<a id="sym-1114972"></a>

## UFactory::GetAdditionalImportedObjects

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 144 · function

```
const TArray<UObject * > & UFactory::GetAdditionalImportedObjects() const
```

Границы Ctags · строки 144–144

```
144 Возвращает AdditionalImportedObjects
```

<a id="sym-1114973"></a>

## UFactory::ScriptFactoryCreateFile

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 153 · prototype

```
bool UFactory::ScriptFactoryCreateFile(UAssetImportTask * InTask)
```

Явное объявление · строки 153–153

```
153 Объявляет событие UFactory::ScriptFactoryCreateFile для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1114974"></a>

## UFactory::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 156 · prototype

```
bool UFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127246)

Комментарий исходника

```
Returns true if this factory should be shown in the New Asset menu (by default calls CanCreateNew).
```

<a id="sym-1114975"></a>

## UFactory::GetNewAssetThumbnailOverride

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 159 · prototype

```
FName UFactory::GetNewAssetThumbnailOverride() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127247)

Комментарий исходника

```
Returns an optional override brush name for the new asset menu. If this is not specified, the (64x64) thumbnail for the supported class will be used.
```

<a id="sym-1114976"></a>

## UFactory::GetNewAssetIconOverride

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 162 · prototype

```
FName UFactory::GetNewAssetIconOverride() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127248)

Комментарий исходника

```
Returns an optional override brush name for the new asset menu. If this is not specified, the (16x16) icon for the supported class will be used.
```

<a id="sym-1114977"></a>

## UFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 165 · prototype

```
FText UFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127249)

Комментарий исходника

```
Returns the name of the factory for menus
```

<a id="sym-1114978"></a>

## UFactory::GetMenuCategories

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 168 · prototype

```
uint32 UFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127250)

Комментарий исходника

```
When shown in menus, this is the category containing this factory. Return type is a BitFlag mask using EAssetTypeCategories.
```

<a id="sym-1114979"></a>

## UFactory::GetMenuCategorySubMenus

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 171 · prototype

```
const TArray<FText> & UFactory::GetMenuCategorySubMenus() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127251)

Комментарий исходника

```
Branch of sub-menus containing factory under each provided category.
```

<a id="sym-1114980"></a>

## UFactory::GetAssetMenuPathsForCategory

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 174 · prototype

```
TArray<FAssetCategoryPath> UFactory::GetAssetMenuPathsForCategory(FName InCategory) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127252)

Комментарий исходника

```
Get the asset category path using the AssetDefinition format, used mainly for the ContentBrowser add menu.
```

<a id="sym-1114981"></a>

## UFactory::GetToolTip

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 177 · prototype

```
FText UFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127253)

Комментарий исходника

```
Returns the tooltip text description of this factory
```

<a id="sym-1114982"></a>

## UFactory::GetToolTipDocumentationPage

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 180 · prototype

```
FString UFactory::GetToolTipDocumentationPage() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127254)

Комментарий исходника

```
Returns the documentation page that should be use for the rich tool tip for this factory
```

<a id="sym-1114983"></a>

## UFactory::GetToolTipDocumentationExcerpt

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 183 · prototype

```
FString UFactory::GetToolTipDocumentationExcerpt() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127255)

Комментарий исходника

```
Returns the documentation excerpt that should be use for the rich tool tip for this factory
```

<a id="sym-1114984"></a>

## UFactory::GetSupportedClass

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 188 · prototype

```
UClass * UFactory::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127256)

Комментарий исходника

```
@return		The object class supported by this factory.
```

<a id="sym-1114985"></a>

## UFactory::DoesSupportClass

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 193 · prototype

```
bool UFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127257)

Комментарий исходника

```
@return true if it supports this class
```

<a id="sym-1114986"></a>

## UFactory::ResolveSupportedClass

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 199 · prototype

```
UClass * UFactory::ResolveSupportedClass()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127258)

Комментарий исходника

```
Resolves SupportedClass for factories which support multiple classes.
Such factories will have a nullptr SupportedClass member.
```

<a id="sym-1114987"></a>

## UFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 202 · function

```
bool UFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 202–205

```
204 Возвращает true
```

<a id="sym-1114988"></a>

## UFactory::ConfigurePropertiesAsync

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 215 · function

```
bool UFactory::ConfigurePropertiesAsync(FOnFactoryConfigurePropertiesAsyncComplete OnComplete,FOnFactoryConfigurePropertiesAsyncCancelled OnCancelled)
```

AST · строки 215–219

```
217 Вызывает OnCancelled.Execute(this)
218 Возвращает false
```

<a id="sym-1114989"></a>

## UFactory::ImportUntypedBulkDataFromText

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 222 · prototype

```
bool UFactory::ImportUntypedBulkDataFromText(const TCHAR * & Buffer,FBulkData & BulkData)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127266)

Комментарий исходника

```
@todo document
```

<a id="sym-1114990"></a>

## UFactory::GetSupportedFileExtensions

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 225 · prototype

```
void UFactory::GetSupportedFileExtensions(TArray<FString> & OutExtensions) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127264)

Комментарий исходника

```
Creates a list of file extensions supported by this factory
```

<a id="sym-1114991"></a>

## UFactory::IsSupportedFileExtension

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 228 · prototype

```
bool UFactory::IsSupportedFileExtension(FStringView InExtension) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127265)

Комментарий исходника

```
Returns true if the provided file extension is supported
```

<a id="sym-1114992"></a>

## UFactory::CleanUp

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 231 · function

```
void UFactory::CleanUp()
```

Передаёт управление AdditionalImportedObjects.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 231–231

```
231 Вызывает AdditionalImportedObjects.Empty()
```

<a id="sym-1114993"></a>

## UFactory::CreateOrOverwriteAsset

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 243 · prototype

```
UObject * UFactory::CreateOrOverwriteAsset(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InTemplate=nullptr) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127267)

Комментарий исходника

```
Creates an asset if it doesn't exist. If it does exist then it overwrites it if possible. If it can not overwrite then it will delete and replace. If it can not delete, it will return nullptr.

@param InClass The class of the asset to create
@param InPackage The package to create this object within.
@param Name The name to give the new asset. If no value (NAME_None) is specified, the asset will be given a unique name in the form of ClassName_#.
@param InFlags The ObjectFlags to assign to the new asset.
@param Template If specified, the property values from this object will be copied to the new object, and the new object's ObjectArchetype value will be set to this object.
               If nullptr, the class default object is used instead.
@return A pointer to a new asset of the specified type or null if the creation failed.
```

<a id="sym-1114994"></a>

## UFactory::GetDefaultNewAssetName

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 246 · prototype

```
FString UFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127268)

Комментарий исходника

```
Returns a new starting point name for newly created assets in the content browser
```

<a id="sym-1114995"></a>

## UFactory::GetImportSettingsParser

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 249 · function

```
class:IImportSettingsParser * UFactory::GetImportSettingsParser()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 249–249

```
249 Возвращает nullptr
```

<a id="sym-1114996"></a>

## UFactory::SetAutomatedAssetImportData

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 256 · prototype

```
void UFactory::SetAutomatedAssetImportData(const class UAutomatedAssetImportData * Data)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127269)

Комментарий исходника

```
Sets the automated import data being used with this factory

@param Data	The automated import data or nullptr if it doesnt exist
```

<a id="sym-1114997"></a>

## UFactory::SetAssetImportTask

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 263 · prototype

```
void UFactory::SetAssetImportTask(class UAssetImportTask * Task)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127270)

Комментарий исходника

```
Sets the import task being used with this factory

@param Task	The import task or nullptr if it does not exist
```

<a id="sym-1114998"></a>

## UFactory::IsAutomatedImport

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 268 · prototype

```
bool UFactory::IsAutomatedImport() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127271)

Комментарий исходника

```
@return true if this factory is being used for automated import.  Dialogs and user input should be disabled if this method returns true
```

<a id="sym-1114999"></a>

## UFactory::GetFormats

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 273 · function

```
TArray<FString> UFactory::GetFormats() const
```

AST · строки 273–273

```
273 Возвращает Formats
```

<a id="sym-1115000"></a>

## UFactory::GetSupportedWorkflows

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 278 · function

```
EFactoryCreateWorkflow UFactory::GetSupportedWorkflows() const
```

AST · строки 278–281

```
280 Возвращает static_cast<EFactoryCreateWorkflow>(SupportedWorkflows)
```


# Записи 1002001–1003000

[По модулям](README.md) · [Предыдущий том](symbols-1002.md) · [Следующий том](symbols-1004.md)

<a id="sym-1002001"></a>

## UAnimationBlueprintLibrary::ReplaceAnimNotifyStates

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 281 · prototype

```
UE_API void UAnimationBlueprintLibrary::ReplaceAnimNotifyStates(UAnimSequenceBase * AnimationSequenceBase,TSubclassOf<UAnimNotifyState> OldNotifyClass,TSubclassOf<UAnimNotifyState> NewNotifyClass,FOnNotifyStateReplaced OnNotifyStateReplaced)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001800)

Комментарий исходника

```
Replaces animation notifies in the specified Animation Sequence
```

<a id="sym-1002002"></a>

## UAnimationBlueprintLibrary::ReplaceAnimNotifies

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 285 · prototype

```
UE_API void UAnimationBlueprintLibrary::ReplaceAnimNotifies(UAnimSequenceBase * AnimationSequenceBase,TSubclassOf<UAnimNotify> OldNotifyClass,TSubclassOf<UAnimNotify> NewNotifyClass,FOnNotifyReplaced OnNotifyReplaced)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001801)

Комментарий исходника

```
Replaces animation notifies in the specified Animation Sequence
```

<a id="sym-1002003"></a>

## UAnimationBlueprintLibrary::CopyAnimNotifiesFromSequence

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 289 · prototype

```
UE_API void UAnimationBlueprintLibrary::CopyAnimNotifiesFromSequence(UAnimSequenceBase * SourceAnimationSequenceBase,UAnimSequenceBase * DestinationAnimationSequenceBase,bool bDeleteExistingNotifies=false)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001802)

Комментарий исходника

```
Copies animation notifies from Src Animation Sequence to Dest. Creates anim notify tracks as necessary. Returns true on success.
```

<a id="sym-1002004"></a>

## UAnimationBlueprintLibrary::GetAnimationNotifyTrackNames

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 295 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAnimationNotifyTrackNames(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> & TrackNames)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001807)

Комментарий исходника

```
Retrieves all Unique Animation Notify Track Names found within the given Animation Sequence
```

<a id="sym-1002005"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyTrack

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 299 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddAnimationNotifyTrack(UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName,FLinearColor TrackColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001808)

Комментарий исходника

```
Adds an Animation Notify Track to the Animation Sequence
```

<a id="sym-1002006"></a>

## UAnimationBlueprintLibrary::RemoveAnimationNotifyTrack

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 303 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveAnimationNotifyTrack(UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001809)

Комментарий исходника

```
Removes an Animation Notify Track from Animation Sequence by Name
```

<a id="sym-1002007"></a>

## UAnimationBlueprintLibrary::RemoveAllAnimationNotifyTracks

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 307 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveAllAnimationNotifyTracks(UAnimSequenceBase * AnimationSequenceBase)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001812)

Комментарий исходника

```
Removes All Animation Notify Tracks from Animation Sequence
```

<a id="sym-1002008"></a>

## UAnimationBlueprintLibrary::IsValidAnimNotifyTrackName

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 311 · prototype

```
UE_API bool UAnimationBlueprintLibrary::IsValidAnimNotifyTrackName(const UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001813)

Комментарий исходника

```
Checks whether or not the given Track Name is a valid Animation Notify Track in the Animation Sequence
```

<a id="sym-1002009"></a>

## UAnimationBlueprintLibrary::GetTrackIndexForAnimationNotifyTrackName

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 313 · prototype

```
UE_API int32 UAnimationBlueprintLibrary::GetTrackIndexForAnimationNotifyTrackName(const UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001814)

<a id="sym-1002010"></a>

## UAnimationBlueprintLibrary::GetNotifyTrackByName

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 314 · prototype

```
UE_API const FAnimNotifyTrack & UAnimationBlueprintLibrary::GetNotifyTrackByName(const UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001816)

<a id="sym-1002011"></a>

## UAnimationBlueprintLibrary::GetAnimNotifyEventTriggerTime

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 318 · prototype

```
UE_API float UAnimationBlueprintLibrary::GetAnimNotifyEventTriggerTime(const FAnimNotifyEvent & NotifyEvent)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001817)

Комментарий исходника

```
Returns the actual trigger time for a NotifyEvent
```

<a id="sym-1002012"></a>

## UAnimationBlueprintLibrary::GetAnimNotifyEventDuration

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 322 · prototype

```
UE_API float UAnimationBlueprintLibrary::GetAnimNotifyEventDuration(const FAnimNotifyEvent & NotifyEvent)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001818)

Комментарий исходника

```
Returns the duration for a NotifyEvent, only non-zero for Anim Notify States
```

<a id="sym-1002013"></a>

## UAnimationBlueprintLibrary::GetAnimationSyncMarkersForTrack

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 326 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAnimationSyncMarkersForTrack(const UAnimSequence * AnimationSequence,FName NotifyTrackName,TArray<FAnimSyncMarker> & Markers)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001819)

Комментарий исходника

```
Retrieves all Animation Sync Markers for the given Notify Track Name from the given Animation Sequence
```

<a id="sym-1002014"></a>

## UAnimationBlueprintLibrary::GetAnimationNotifyEventsForTrack

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 330 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAnimationNotifyEventsForTrack(const UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName,TArray<FAnimNotifyEvent> & Events)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001820)

Комментарий исходника

```
Retrieves all Animation Notify Events for the given Notify Track Name from the given Animation Sequence
```

<a id="sym-1002015"></a>

## UAnimationBlueprintLibrary::AddCurve

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 336 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddCurve(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,ERawCurveTrackTypes CurveType=ERawCurveTrackTypes::RCT_Float,bool bMetaDataCurve=false)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001821)

Комментарий исходника

```
Adds an Animation Curve by Type and Name to the given Animation Sequence
```

<a id="sym-1002016"></a>

## UAnimationBlueprintLibrary::RemoveCurve

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 340 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveCurve(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,bool bRemoveNameFromSkeleton=false)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001822)

Комментарий исходника

```
Removes an Animation Curve by Name from the given Animation Sequence (Raw Animation Curves [Names] may not be removed from the Skeleton)
```

<a id="sym-1002017"></a>

## UAnimationBlueprintLibrary::RemoveAllCurveData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 344 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveAllCurveData(UAnimSequenceBase * AnimationSequenceBase)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001823)

Комментарий исходника

```
Removes all Animation Curve Data from the given Animation Sequence (Raw Animation Curves [Names] may not be removed from the Skeleton)
```

<a id="sym-1002018"></a>

## UAnimationBlueprintLibrary::AddTransformationCurveKey

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 348 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddTransformationCurveKey(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const float Time,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001824)

Комментарий исходника

```
Adds a Transformation Key to the specified Animation Curve inside of the given Animation Sequence
```

<a id="sym-1002019"></a>

## UAnimationBlueprintLibrary::AddTransformationCurveKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 352 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddTransformationCurveKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<FTransform> & Transforms)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001825)

Комментарий исходника

```
Adds a multiple of Transformation Keys to the specified Animation Curve inside of the given Animation Sequence
```

<a id="sym-1002020"></a>

## UAnimationBlueprintLibrary::AddFloatCurveKey

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 356 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddFloatCurveKey(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const float Time,const float Value)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001826)

Комментарий исходника

```
Adds a Float Key to the specified Animation Curve inside of the given Animation Sequence
```

<a id="sym-1002021"></a>

## UAnimationBlueprintLibrary::AddFloatCurveKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 360 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddFloatCurveKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<float> & Values)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001827)

Комментарий исходника

```
Adds a multiple of Float Keys to the specified Animation Curve inside of the given Animation Sequence
```

<a id="sym-1002022"></a>

## UAnimationBlueprintLibrary::AddVectorCurveKey

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 364 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddVectorCurveKey(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const float Time,const FVector Vector)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001828)

Комментарий исходника

```
Adds a Vector Key to the specified Animation Curve inside of the given Animation Sequence
```

<a id="sym-1002023"></a>

## UAnimationBlueprintLibrary::AddVectorCurveKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 368 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddVectorCurveKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<FVector> & Vectors)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001829)

Комментарий исходника

```
Adds a multiple of Vector Keys to the specified Animation Curve inside of the given Animation Sequence
```

<a id="sym-1002024"></a>

## UAnimationBlueprintLibrary::AddCurveKeysInternal

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 372 · prototype

```
void UAnimationBlueprintLibrary::AddCurveKeysInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<DataType> & KeyData)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001833)

Комментарий исходника

```
Curve helper functions
```

<a id="sym-1002025"></a>

## UAnimationBlueprintLibrary::AddCurveInternal

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 375 · prototype

```
UE_API bool UAnimationBlueprintLibrary::AddCurveInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,int32 CurveFlags,ERawCurveTrackTypes SupportedCurveType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001834)

Комментарий исходника

```
Returns true if successfully added, false if it was already existing
```

<a id="sym-1002026"></a>

## UAnimationBlueprintLibrary::RemoveCurveInternal

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 376 · prototype

```
UE_API bool UAnimationBlueprintLibrary::RemoveCurveInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,ERawCurveTrackTypes SupportedCurveType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001835)

<a id="sym-1002027"></a>

## UAnimationBlueprintLibrary::DoesBoneNameExist

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 380 · prototype

```
UE_API void UAnimationBlueprintLibrary::DoesBoneNameExist(UAnimSequence * AnimationSequence,FName BoneName,bool & bExists)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001836)

Комментарий исходника

```
Checks whether or not the given Bone Name exist on the Skeleton referenced by the given Animation Sequence
```

<a id="sym-1002028"></a>

## UAnimationBlueprintLibrary::DoesBoneNameExistInternal

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 382 · prototype

```
UE_API bool UAnimationBlueprintLibrary::DoesBoneNameExistInternal(USkeleton * Skeleton,FName BoneName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001837)

<a id="sym-1002029"></a>

## UAnimationBlueprintLibrary::GetNumCurveMetaData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 386 · prototype

```
UE_API int32 UAnimationBlueprintLibrary::GetNumCurveMetaData(const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001838)

Комментарий исходника

```
@return the number of curve metadata entries on the skeleton *
```

<a id="sym-1002030"></a>

## UAnimationBlueprintLibrary::AddCurveMetaData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 395 · prototype

```
UE_API bool UAnimationBlueprintLibrary::AddCurveMetaData(USkeleton * Skeleton,FName CurveName,bool bTransact=true)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001839)

Комментарий исходника

```
Adds a curve metadata entry with the specified name on the skeleton
@param	InCurveName			The name of the curve to find
@param   bTransact           If true record a new transaction
@return true if an entry was added, false if an entry already existed
```

<a id="sym-1002031"></a>

## UAnimationBlueprintLibrary::GetCurveMetaDataNames

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 402 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetCurveMetaDataNames(const USkeleton * Skeleton,TArray<FName> & OutNames)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001840)

Комментарий исходника

```
Get an array of all curve metadata names
@param	OutNames	The array to receive the metadata names
```

<a id="sym-1002032"></a>

## UAnimationBlueprintLibrary::RenameCurveMetaData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 412 · prototype

```
UE_API bool UAnimationBlueprintLibrary::RenameCurveMetaData(USkeleton * Skeleton,FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001841)

Комментарий исходника

```
Renames a curve metadata entry. Metadata is preserved, but assigned to a different curve name.
@param OldName	The name of an existing curve entry
@param NewName	The name to change the entry to
@return			true if the rename was successful (the old name was found and the new name didnt collide with an
				existing entry)
```

<a id="sym-1002033"></a>

## UAnimationBlueprintLibrary::RemoveCurveMetaData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 420 · prototype

```
UE_API bool UAnimationBlueprintLibrary::RemoveCurveMetaData(USkeleton * Skeleton,FName CurveName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001842)

Комментарий исходника

```
Removes a curve metadata entry for the specified name.
@param CurveName	The name of the curve to remove the metadata for
@return true if the entry was successfully removed (i.e. it existed)
```

<a id="sym-1002034"></a>

## UAnimationBlueprintLibrary::GetCurveMetaDataMaterial

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 428 · prototype

```
UE_API bool UAnimationBlueprintLibrary::GetCurveMetaDataMaterial(const USkeleton * Skeleton,FName CurveName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001843)

Комментарий исходника

```
Gets the material flag for a curve's metadata
@param	CurveName	The name of the curve to check
@return true if the flag has been set
```

<a id="sym-1002035"></a>

## UAnimationBlueprintLibrary::GetCurveMetaDataMorphTarget

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 436 · prototype

```
UE_API bool UAnimationBlueprintLibrary::GetCurveMetaDataMorphTarget(const USkeleton * Skeleton,FName CurveName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001844)

Комментарий исходника

```
Gets the morph target flag for a curve's metadata
@param	CurveName	The name of the curve to check
@return true if the flag has been set
```

<a id="sym-1002036"></a>

## UAnimationBlueprintLibrary::SetCurveMetaDataMaterial

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 444 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetCurveMetaDataMaterial(USkeleton * Skeleton,FName CurveName,bool bOverrideMaterial)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001845)

Комментарий исходника

```
Set the material flag for a curve's metadata
@param	CurveName			The name of the curve to set
@param	bOverrideMaterial	Whether to set the material flag
```

<a id="sym-1002037"></a>

## UAnimationBlueprintLibrary::SetCurveMetaDataMorphTarget

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 452 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetCurveMetaDataMorphTarget(USkeleton * Skeleton,FName CurveName,bool bOverrideMorphTarget)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001846)

Комментарий исходника

```
Set the morph target flag for a curve's metadata
@param	CurveName				The name of the curve to set
@param	bOverrideMorphTarget	Whether to set the morph target flag
```

<a id="sym-1002038"></a>

## UAnimationBlueprintLibrary::GetFloatKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 456 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetFloatKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<float> & Values)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001847)

Комментарий исходника

```
Retrieves, a multiple of, Float Key(s) from the specified Animation Curve inside of the given Animation Sequence
```

<a id="sym-1002039"></a>

## UAnimationBlueprintLibrary::GetVectorKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 460 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetVectorKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<FVector> & Values)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001848)

Комментарий исходника

```
Retrieves, a multiple of, Vector Key(s) from the specified Animation Curve inside of the given Animation Sequence
```

<a id="sym-1002040"></a>

## UAnimationBlueprintLibrary::GetTransformationKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 464 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetTransformationKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<FTransform> & Values)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001849)

Комментарий исходника

```
Retrieves, a multiple of, Transformation Key(s) from the specified Animation Curve inside of the given Animation Sequence
```

<a id="sym-1002041"></a>

## UAnimationBlueprintLibrary::GetFloatValueAtTime

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 468 · prototype

```
UE_API float UAnimationBlueprintLibrary::GetFloatValueAtTime(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,float Time)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001850)

Комментарий исходника

```
Retrieves an evaluated float value for a given time from the specified Animation Curve inside of the given Animation Sequence
```

<a id="sym-1002042"></a>

## UAnimationBlueprintLibrary::GetCurveKeysInternal

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 471 · prototype

```
void UAnimationBlueprintLibrary::GetCurveKeysInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<DataType> & KeyData)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001851)

<a id="sym-1002043"></a>

## UAnimationBlueprintLibrary::CopyAnimationCurveNamesToSkeleton

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 475 · function

```
void UAnimationBlueprintLibrary::CopyAnimationCurveNamesToSkeleton(USkeleton * OldSkeleton,USkeleton * NewSkeleton,UAnimSequenceBase * SequenceBase,ERawCurveTrackTypes CurveType)
```

AST · строки 475–475

```
475 Пустое тело функции.
```

<a id="sym-1002044"></a>

## UAnimationBlueprintLibrary::RemoveBoneAnimation

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 487 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveBoneAnimation(UAnimSequence * AnimationSequence,FName BoneName,bool bIncludeChildren=true,bool bFinalize=true)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001884)

Комментарий исходника

```
Removes an Animation Curve by Name from the given Animation Sequence (Raw Animation Curves [Names] may not be removed from the Skeleton) 

@param AnimationSequence : AnimSequence
@param BoneName : Name of bone track user wants to remove
@param bIncludeChildren : true if user wants to include all children of BoneName
 @param bFinalize : If you set this to true, it will trigger compression. If you set bFinalize to be false, you'll have to manually trigger Finalize.
```

<a id="sym-1002045"></a>

## UAnimationBlueprintLibrary::RemoveBoneSelectiveAnimation

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 499 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveBoneSelectiveAnimation(UAnimSequence * AnimationSequence,FName BoneName,TArray<FName> ChildrenExcluded,bool bIncludeChildren=true,bool bExcludeRecursively=false,bool bFinalize=true)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001885)

Комментарий исходника

```
Removes an Animation Curve by Name from the given Animation Sequence (Raw Animation Curves [Names] may not be removed from the Skeleton) 

@param AnimationSequence : AnimSequence
@param BoneName : Name of bone track user wants to remove
@param bIncludeChildren : true if user wants to include all children of BoneName
 @param ChildrenExcluded : If bIncludeChildren is true, this is an optional list of child bones you want to exclude.
 @param bExcludeRecursively : If bChildrenExcluded is not empty, this will also exclude the descendants of bones in that list.
 @param bFinalize : If you set this to true, it will trigger compression. If you set bFinalize to be false, you'll have to manually trigger Finalize.
```

<a id="sym-1002046"></a>

## UAnimationBlueprintLibrary::RemoveAllBoneAnimation

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 503 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveAllBoneAnimation(UAnimSequence * AnimationSequence)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001886)

Комментарий исходника

```
Removes all Animation Bone Track Data from the given Animation Sequence
```

<a id="sym-1002047"></a>

## UAnimationBlueprintLibrary::FinalizeBoneAnimation

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 508 · function

```
void UAnimationBlueprintLibrary::FinalizeBoneAnimation(UAnimSequence * AnimationSequence)
```

AST · строки 508–508

```
508 Пустое тело функции.
```

<a id="sym-1002048"></a>

## UAnimationBlueprintLibrary::DoesCurveExist

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 514 · prototype

```
UE_API bool UAnimationBlueprintLibrary::DoesCurveExist(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,ERawCurveTrackTypes CurveType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001852)

Комментарий исходника

```
Checks whether or not the given Curve Name exist on the Skeleton referenced by the given Animation Sequence
```

<a id="sym-1002049"></a>

## UAnimationBlueprintLibrary::RetrieveCurveTypeForCurve

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 516 · prototype

```
UE_API ERawCurveTrackTypes UAnimationBlueprintLibrary::RetrieveCurveTypeForCurve(const UAnimSequenceBase * AnimationSequenceBase,FName CurveName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001853)

<a id="sym-1002050"></a>

## UAnimationBlueprintLibrary::AddMetaData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 522 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddMetaData(UAnimationAsset * AnimationAsset,TSubclassOf<UAnimMetaData> MetaDataClass,UAnimMetaData * & MetaDataInstance)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001854)

Комментарий исходника

```
Creates and Adds an instance of the specified MetaData Class to the given Animation Asset
```

<a id="sym-1002051"></a>

## UAnimationBlueprintLibrary::AddMetaDataObject

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 526 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddMetaDataObject(UAnimationAsset * AnimationAsset,UAnimMetaData * MetaDataObject)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001855)

Комментарий исходника

```
Adds an instance of the specified MetaData Class to the given Animation Asset (requires MetaDataObject's outer to be the Animation Asset)
```

<a id="sym-1002052"></a>

## UAnimationBlueprintLibrary::RemoveAllMetaData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 530 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveAllMetaData(UAnimationAsset * AnimationAsset)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001856)

Комментарий исходника

```
Removes all Meta Data from the given Animation Asset
```

<a id="sym-1002053"></a>

## UAnimationBlueprintLibrary::RemoveMetaData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 534 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveMetaData(UAnimationAsset * AnimationAsset,UAnimMetaData * MetaDataObject)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001857)

Комментарий исходника

```
Removes the specified Meta Data Instance from the given Animation Asset
```

<a id="sym-1002054"></a>

## UAnimationBlueprintLibrary::RemoveMetaDataOfClass

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 538 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveMetaDataOfClass(UAnimationAsset * AnimationAsset,TSubclassOf<UAnimMetaData> MetaDataClass)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001858)

Комментарий исходника

```
Removes all Meta Data Instance of the specified Class from the given Animation Asset
```

<a id="sym-1002055"></a>

## UAnimationBlueprintLibrary::GetMetaData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 542 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetMetaData(const UAnimationAsset * AnimationAsset,TArray<UAnimMetaData * > & MetaData)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001859)

Комментарий исходника

```
Retrieves all Meta Data Instances from the given Animation Asset
```

<a id="sym-1002056"></a>

## UAnimationBlueprintLibrary::GetMetaDataOfClass

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 546 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetMetaDataOfClass(const UAnimationAsset * AnimationAsset,TSubclassOf<UAnimMetaData> MetaDataClass,TArray<UAnimMetaData * > & MetaDataOfClass)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001860)

Комментарий исходника

```
Retrieves all Meta Data Instances from the given Animation Asset
```

<a id="sym-1002057"></a>

## UAnimationBlueprintLibrary::ContainsMetaDataOfClass

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 550 · prototype

```
UE_API bool UAnimationBlueprintLibrary::ContainsMetaDataOfClass(const UAnimationAsset * AnimationAsset,TSubclassOf<UAnimMetaData> MetaDataClass)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001861)

Комментарий исходника

```
Checks whether or not the given Animation Asset contains Meta Data Instance of the specified Meta Data Class
```

<a id="sym-1002058"></a>

## UAnimationBlueprintLibrary::GetBonePoseForTime

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 557 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetBonePoseForTime(const UAnimSequenceBase * AnimationSequenceBase,FName BoneName,float Time,bool bExtractRootMotion,FTransform & Pose)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001893)

Комментарий исходника

```
Retrieves Bone Pose data for the given Bone Name at the specified Time from the given Animation Sequence
```

<a id="sym-1002059"></a>

## UAnimationBlueprintLibrary::GetBonePoseForFrame

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 562 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetBonePoseForFrame(const UAnimSequenceBase * AnimationSequenceBase,FName BoneName,int32 Frame,bool bExtractRootMotion,FTransform & Pose)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001894)

Комментарий исходника

```
Retrieves Bone Pose data for the given Bone Name at the specified Frame from the given Animation Sequence
```

<a id="sym-1002060"></a>

## UAnimationBlueprintLibrary::GetBonePosesForTime

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 567 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetBonePosesForTime(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> BoneNames,float Time,bool bExtractRootMotion,TArray<FTransform> & Poses,const USkeletalMesh * PreviewMesh=nullptr)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001895)

Комментарий исходника

```
Retrieves Bone Pose data for the given Bone Names at the specified Time from the given Animation Sequence
```

<a id="sym-1002061"></a>

## UAnimationBlueprintLibrary::GetBonePosesForFrame

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 572 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetBonePosesForFrame(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> BoneNames,int32 Frame,bool bExtractRootMotion,TArray<FTransform> & Poses,const USkeletalMesh * PreviewMesh=nullptr)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001896)

Комментарий исходника

```
Retrieves Bone Pose data for the given Bone Names at the specified Frame from the given Animation Sequence
```

<a id="sym-1002062"></a>

## UAnimationBlueprintLibrary::AddVirtualBone

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 578 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddVirtualBone(const UAnimSequence * AnimationSequence,FName SourceBoneName,FName TargetBoneName,FName & VirtualBoneName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001863)

Комментарий исходника

```
Adds a Virtual Bone between the Source and Target Bones to the given Animation Sequence
```

<a id="sym-1002063"></a>

## UAnimationBlueprintLibrary::RemoveVirtualBone

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 582 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveVirtualBone(const UAnimSequence * AnimationSequence,FName VirtualBoneName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001864)

Комментарий исходника

```
Removes a Virtual Bone with the specified Bone Name from the given Animation Sequence
```

<a id="sym-1002064"></a>

## UAnimationBlueprintLibrary::RemoveVirtualBones

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 586 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveVirtualBones(const UAnimSequence * AnimationSequence,TArray<FName> VirtualBoneNames)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001865)

Комментарий исходника

```
Removes Virtual Bones with the specified Bone Names from the given Animation Sequence
```

<a id="sym-1002065"></a>

## UAnimationBlueprintLibrary::RemoveAllVirtualBones

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 590 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveAllVirtualBones(const UAnimSequence * AnimationSequence)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001866)

Комментарий исходника

```
Removes all Virtual Bones from the given Animation Sequence
```

<a id="sym-1002066"></a>

## UAnimationBlueprintLibrary::DoesVirtualBoneNameExistInternal

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 592 · prototype

```
UE_API bool UAnimationBlueprintLibrary::DoesVirtualBoneNameExistInternal(USkeleton * Skeleton,FName BoneName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001867)

<a id="sym-1002067"></a>

## UAnimationBlueprintLibrary::GetSequenceLength

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 598 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetSequenceLength(const UAnimSequenceBase * AnimationSequenceBase,float & Length)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001869)

Комментарий исходника

```
Retrieves the Length of the given Animation Sequence
```

<a id="sym-1002068"></a>

## UAnimationBlueprintLibrary::GetRateScale

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 602 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetRateScale(const UAnimSequenceBase * AnimationSequenceBase,float & RateScale)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001870)

Комментарий исходника

```
Retrieves the (Play) Rate Scale of the given Animation Sequence
```

<a id="sym-1002069"></a>

## UAnimationBlueprintLibrary::SetRateScale

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 606 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetRateScale(UAnimSequenceBase * AnimationSequenceBase,float RateScale)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001871)

Комментарий исходника

```
Sets the (Play) Rate Scale for the given Animation Sequence
```

<a id="sym-1002070"></a>

## UAnimationBlueprintLibrary::GetFrameAtTime

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 610 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetFrameAtTime(const UAnimSequenceBase * AnimationSequenceBase,const float Time,int32 & Frame)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001872)

Комментарий исходника

```
Retrieves the Frame Index at the specified Time Value for the given Animation Sequence
```

<a id="sym-1002071"></a>

## UAnimationBlueprintLibrary::GetTimeAtFrame

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 614 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetTimeAtFrame(const UAnimSequenceBase * AnimationSequenceBase,const int32 Frame,float & Time)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001873)

Комментарий исходника

```
Retrieves the Time Value at the specified Frame Indexfor the given Animation Sequence
```

<a id="sym-1002072"></a>

## UAnimationBlueprintLibrary::GetTimeAtFrameInternal

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 616 · prototype

```
UE_API float UAnimationBlueprintLibrary::GetTimeAtFrameInternal(const UAnimSequenceBase * AnimationSequenceBase,const int32 Frame)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001874)

<a id="sym-1002073"></a>

## UAnimationBlueprintLibrary::IsValidTime

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 620 · prototype

```
UE_API void UAnimationBlueprintLibrary::IsValidTime(const UAnimSequenceBase * AnimationSequenceBase,const float Time,bool & IsValid)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001875)

Комментарий исходника

```
Checks whether or not the given Time Value lies within the given Animation Sequence's Length
```

<a id="sym-1002074"></a>

## UAnimationBlueprintLibrary::IsValidTimeInternal

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 622 · prototype

```
UE_API bool UAnimationBlueprintLibrary::IsValidTimeInternal(const UAnimSequenceBase * AnimationSequenceBase,const float Time)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001876)

<a id="sym-1002075"></a>

## UAnimationBlueprintLibrary::FindBoneNameWithTimecodeAttributes

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 629 · prototype

```
UE_API FName UAnimationBlueprintLibrary::FindBoneNameWithTimecodeAttributes(const UAnimSequenceBase * AnimSequenceBase)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001879)

Комментарий исходника

```
Given an animation sequence determine if any bones in that animation sequence has timecode attribute data.

@return The bone name if found; otherwise none value will be returned.
```

<a id="sym-1002076"></a>

## UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeAttributesAtTime

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 641 · prototype

```
UE_API bool UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeAttributesAtTime(const UAnimSequenceBase * AnimationSequenceBase,const float EvalTime,FQualifiedFrameTime & OutQualifiedFrameTime)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001880)

Комментарий исходника

```
Evaluates timecode attributes (e.g. "TCFrame", "TCSecond", etc.) of the root bone and returns the resulting qualified frame time.

 @param AnimationSequenceBase: Anim sequence for which to evaluate the root bone attributes.
 @param EvalTime: Time (in seconds) at which to evaluate the timecode bone attributes.
 @param OutQualifiedFrameTime: Resulting qualified frame time from evaluation. If the anim sequence has an import file frame rate
     set, then that will be used as the frame rate of the qualified frame time. Otherwise, the sampling frame rate of the anim
     sequence is used. If no timecode attributes are present on the bone or if none can be evaluated, the passed object will not be modified.
 @return: true if the root bone had timecode attributes that could be evaluated and a qualified frame time was set, or false otherwise.
```

<a id="sym-1002077"></a>

## UAnimationBlueprintLibrary::EvaluateBoneTimecodeAndSlateAttributesAtTime

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 655 · prototype

```
UE_API bool UAnimationBlueprintLibrary::EvaluateBoneTimecodeAndSlateAttributesAtTime(const FName BoneName,const UAnimSequenceBase * AnimationSequenceBase,const float EvalTime,FQualifiedFrameTime & OutQualifiedFrameTime,FString & Slate)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001881)

Комментарий исходника

```
Evaluates timecode attributes (e.g. "TCFrame", "TCSecond", etc.) and TCSlate of the root bone and returns the resulting qualified frame time.

 @param AnimationSequenceBase: Anim sequence for which to evaluate the root bone attributes.
 @param EvalTime: Time (in seconds) at which to evaluate the timecode bone attributes.
 @param OutQualifiedFrameTime: Resulting qualified frame time from evaluation. If the anim sequence has an import file frame rate
     set, then that will be used as the frame rate of the qualified frame time. Otherwise, the sampling frame rate of the anim
     sequence is used. If no timecode attributes are present on the bone or if none can be evaluated, the passed object will not be modified.
 @param OutSlate:  The slate name (if any).  If so TCSlate exists on the root bone then an empty string is returned.

 @return: true if the root bone had timecode attributes that could be evaluated and a qualified frame time was set, or false otherwise.
```

<a id="sym-1002078"></a>

## UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeSubframeAttributeAtTime

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 673 · prototype

```
UE_API bool UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeSubframeAttributeAtTime(const UAnimSequenceBase * AnimationSequenceBase,const float EvalTime,float & OutSubframe)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001882)

Комментарий исходника

```
Evaluates the subframe timecode attribute (e.g. "TCSubframe") of the root bone and returns the resulting value.

 Since the subframe component of FFrameTime is clamped to the range [0.0, 1.0), it cannot accurately represent the use
 case where the timecode metadata represents subframe values as whole numbered subframes instead of as a percentage of a
 frame the way the engine does. The subframe component of the FQualifiedFrameTime returned by
 EvaluateRootBoneTimecodeAttributesAtTime() may not reflect the authored subframe metadata in that case.

 This function allows access to the subframe values that were actually authored in the timecode metadata.

 @param AnimationSequenceBase: Anim sequence for which to evaluate the root bone subframe attribute.
 @param EvalTime: Time (in seconds) at which to evaluate the subframe timecode bone attribute.
 @param OutSubframe: Resulting subframe value from evaluation. If no subframe timecode attribute is present
     on the bone or if it cannot be evaluated, the output parameter will not be modified.
 @return: true if the root bone had a subframe timecode attribute that could be evaluated and a value was set, or false otherwise.
```

<a id="sym-1002079"></a>

## UAnimationBlueprintLibrary::FindBonePathToRoot

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 677 · prototype

```
UE_API void UAnimationBlueprintLibrary::FindBonePathToRoot(const UAnimSequenceBase * AnimationSequenceBase,FName BoneName,TArray<FName> & BonePath)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001883)

Комментарий исходника

```
Finds the Bone Path from the given Bone to the Root Bone
```

<a id="sym-1002080"></a>

## UAnimationBlueprintLibrary::GetAnimationGraphs

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 681 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAnimationGraphs(UAnimBlueprint * AnimationBlueprint,TArray<UAnimationGraph * > & AnimationGraphs)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001888)

Комментарий исходника

```
Returns all Animation Graphs contained by the provided Animation Blueprint
```

<a id="sym-1002081"></a>

## UAnimationBlueprintLibrary::GetNodesOfClass

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 685 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetNodesOfClass(UAnimBlueprint * AnimationBlueprint,TSubclassOf<UAnimGraphNode_Base> NodeClass,TArray<UAnimGraphNode_Base * > & GraphNodes,bool bIncludeChildClasses=true)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001889)

Комментарий исходника

```
Returns all Animation Graph Nodes of the provided Node Class contained by the Animation Blueprint
```

<a id="sym-1002082"></a>

## UAnimationBlueprintLibrary::AddNodeAssetOverride

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 696 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddNodeAssetOverride(UAnimBlueprint * AnimBlueprint,const UAnimationAsset * Target,UAnimationAsset * Override,bool bPrintAppliedOverrides=false)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001890)

Комментарий исходника

```
Adds an Animation Asset override for the provided AnimationBlueprint, replacing any instance of Target with Override

@param AnimBlueprint					The Animation Blueprint to add/set the Override for
@param Target						The Animation Asset to add an override for (overrides all instances of the asset)
@param Override						The Animation Asset to used to override the Target with (types have to match)
@param bPrintAppliedOverrides		Flag whether or not to print the applied overrides
```

<a id="sym-1002083"></a>

## UAnimationBlueprintLibrary::SetSkeletonPreviewMesh

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 700 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetSkeletonPreviewMesh(USkeleton * Skeleton,USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001903)

Комментарий исходника

```
Sets the preview skeletal mesh on a skeleton, optionally marks the skeleton as dirty
```

<a id="sym-1002084"></a>

## UAnimationBlueprintLibrary::GetSkeletonPreviewMesh

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 704 · prototype

```
UE_API USkeletalMesh * UAnimationBlueprintLibrary::GetSkeletonPreviewMesh(USkeleton * Skeleton,bool bFindIfNotSet=false)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001904)

Комментарий исходника

```
Returns the preview skeletal mesh on a skeleton, optionally finds one if a preview mesh hasn't been set
```

<a id="sym-1002085"></a>

## UAnimationBlueprintLibrary::SetSkeletonAdditionalPreviewMeshes

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 708 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetSkeletonAdditionalPreviewMeshes(USkeleton * Skeleton,UDataAsset * AdditionalMeshes)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001905)

Комментарий исходника

```
Sets the additional preview skeletal meshes on a skeleton
```

<a id="sym-1002086"></a>

## UAnimationBlueprintLibrary::GetSkeletonAdditionalPreviewMeshes

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 712 · prototype

```
UE_API UDataAsset * UAnimationBlueprintLibrary::GetSkeletonAdditionalPreviewMeshes(const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001906)

Комментарий исходника

```
Returns the additional preview skeletal meshes on a skeleton
```

<a id="sym-1002087"></a>

## UK2Node_BaseAttributeActionNode::UK2Node_BaseAttributeActionNode

Source/Editor/AnimationBlueprintLibrary/Public/K2_AnimationAttributeNodes.h, строка 29 · function

```
UK2Node_BaseAttributeActionNode::UK2Node_BaseAttributeActionNode()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1002088"></a>

## UK2Node_BaseAttributeActionNode::GetNodeTitle

Source/Editor/AnimationBlueprintLibrary/Public/K2_AnimationAttributeNodes.h, строка 32 · prototype

```
FText UK2Node_BaseAttributeActionNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001907)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1002089"></a>

## UK2Node_BaseAttributeActionNode::GetMenuActions

Source/Editor/AnimationBlueprintLibrary/Public/K2_AnimationAttributeNodes.h, строка 36 · prototype

```
void UK2Node_BaseAttributeActionNode::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001908)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1002090"></a>

## UK2Node_BaseAttributeActionNode::IsConnectionDisallowed

Source/Editor/AnimationBlueprintLibrary/Public/K2_AnimationAttributeNodes.h, строка 37 · prototype

```
bool UK2Node_BaseAttributeActionNode::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001909)

<a id="sym-1002091"></a>

## UK2Node_BaseAttributeActionNode::CanToggleNodePurity

Source/Editor/AnimationBlueprintLibrary/Public/K2_AnimationAttributeNodes.h, строка 42 · function

```
bool UK2Node_BaseAttributeActionNode::CanToggleNodePurity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1002092"></a>

## UK2Node_SetAttributeKeyGeneric::UK2Node_SetAttributeKeyGeneric

Source/Editor/AnimationBlueprintLibrary/Public/K2_AnimationAttributeNodes.h, строка 57 · prototype

```
UK2Node_SetAttributeKeyGeneric::UK2Node_SetAttributeKeyGeneric()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001910)

<a id="sym-1002093"></a>

## UK2Node_SetAttributeKeysGeneric::UK2Node_SetAttributeKeysGeneric

Source/Editor/AnimationBlueprintLibrary/Public/K2_AnimationAttributeNodes.h, строка 65 · prototype

```
UK2Node_SetAttributeKeysGeneric::UK2Node_SetAttributeKeysGeneric()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001911)

<a id="sym-1002094"></a>

## UK2Node_GetAttributeKeyGeneric::UK2Node_GetAttributeKeyGeneric

Source/Editor/AnimationBlueprintLibrary/Public/K2_AnimationAttributeNodes.h, строка 73 · prototype

```
UK2Node_GetAttributeKeyGeneric::UK2Node_GetAttributeKeyGeneric()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001912)

<a id="sym-1002095"></a>

## UK2Node_GetAttributeKeysGeneric::UK2Node_GetAttributeKeysGeneric

Source/Editor/AnimationBlueprintLibrary/Public/K2_AnimationAttributeNodes.h, строка 81 · prototype

```
UK2Node_GetAttributeKeysGeneric::UK2Node_GetAttributeKeysGeneric()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001913)

<a id="sym-1002096"></a>

## UAnimationEditModeContext::GetCameraTarget

Source/Editor/AnimationEditMode/Private/AnimationEditMode.cpp, строка 18 · function

```
bool UAnimationEditModeContext::GetCameraTarget(FSphere & OutTarget) const
```

AST · строки 18–22

```
20 Вызывает check(EditMode)
21 Возвращает EditMode->GetCameraTarget(OutTarget)
```

<a id="sym-1002097"></a>

## UAnimationEditModeContext::GetAnimPreviewScene

Source/Editor/AnimationEditMode/Private/AnimationEditMode.cpp, строка 24 · function

```
IPersonaPreviewScene & UAnimationEditModeContext::GetAnimPreviewScene() const
```

Границы Ctags · строки 24–28

```
26 Вызывает check(EditMode)
27 Возвращает EditMode->GetAnimPreviewScene()
```

<a id="sym-1002098"></a>

## UAnimationEditModeContext::GetOnScreenDebugInfo

Source/Editor/AnimationEditMode/Private/AnimationEditMode.cpp, строка 30 · function

```
void UAnimationEditModeContext::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

AST · строки 30–34

```
32 Вызывает check(EditMode)
33 Возвращает EditMode->GetOnScreenDebugInfo(OutDebugInfo)
```

<a id="sym-1002099"></a>

## FAnimationEditMode::FAnimationEditMode

Source/Editor/AnimationEditMode/Private/AnimationEditMode.cpp, строка 36 · function

```
FAnimationEditMode::FAnimationEditMode()
```

AST · строки 36–39

```
37 Инициализирует — : AnimationEditModeContext(UAnimationEditModeContext::CreateFor(this))
38 Пустое тело функции.
```

<a id="sym-1002100"></a>

## FAnimationEditMode::Enter

Source/Editor/AnimationEditMode/Private/AnimationEditMode.cpp, строка 41 · function

```
void FAnimationEditMode::Enter()
```

AST · строки 41–50

```
43 Вызывает FEdMode::Enter()
45 Если (const UEdMode* EdMode = GetModeManager()->GetActiveScriptableMode(Info.ID))
47   Объявляет — UContextObjectStore* ContextObjectStore = EdMode->GetInteractiveToolsContext()->ContextObjectStore;
48   Вызывает ContextObjectStore->AddContextObject(AnimationEditModeContext.Get())
```

<a id="sym-1002101"></a>

## FAnimationEditMode::Exit

Source/Editor/AnimationEditMode/Private/AnimationEditMode.cpp, строка 52 · function

```
void FAnimationEditMode::Exit()
```

AST · строки 52–61

```
54 Если (const UEdMode* EdMode = GetModeManager()->GetActiveScriptableMode(Info.ID))
56   Объявляет — UContextObjectStore* ContextObjectStore = EdMode->GetInteractiveToolsContext()->ContextObjectStore;
57   Вызывает ContextObjectStore->RemoveContextObject(AnimationEditModeContext.Get())
60 Вызывает FEdMode::Exit()
```

<a id="sym-1002102"></a>

## FAnimationEditMode::AddReferencedObjects

Source/Editor/AnimationEditMode/Private/AnimationEditMode.cpp, строка 63 · function

```
void FAnimationEditMode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 63–67

```
65 Вызывает FEdMode::AddReferencedObjects(Collector)
66 Вызывает Collector.AddReferencedObject(AnimationEditModeContext)
```

<a id="sym-1002103"></a>

## IAnimationEditContext::GetCameraTarget

Source/Editor/AnimationEditMode/Public/AnimationEditContext.h, строка 25 · function

```
bool IAnimationEditContext::GetCameraTarget(FSphere & OutTarget) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1002104"></a>

## IAnimationEditContext::GetAnimPreviewScene

Source/Editor/AnimationEditMode/Public/AnimationEditContext.h, строка 28 · prototype

```
class:IPersonaPreviewScene & IAnimationEditContext::GetAnimPreviewScene() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1002105"></a>

## IAnimationEditContext::GetOnScreenDebugInfo

Source/Editor/AnimationEditMode/Public/AnimationEditContext.h, строка 36 · function

```
void IAnimationEditContext::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1002106"></a>

## UAnimationEditModeContext::GetCameraTarget

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 31 · prototype

```
bool UAnimationEditModeContext::GetCameraTarget(FSphere & OutTarget) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002096)

<a id="sym-1002107"></a>

## UAnimationEditModeContext::GetAnimPreviewScene

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 32 · prototype

```
class:IPersonaPreviewScene & UAnimationEditModeContext::GetAnimPreviewScene() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002097)

<a id="sym-1002108"></a>

## UAnimationEditModeContext::GetOnScreenDebugInfo

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 33 · prototype

```
void UAnimationEditModeContext::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002098)

<a id="sym-1002109"></a>

## UAnimationEditModeContext::CreateFor

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 36 · function

```
UAnimationEditModeContext * UAnimationEditModeContext::CreateFor(IAnimationEditContext * InEditMode)
```

AST · строки 36–41

```
38 Объявляет — UAnimationEditModeContext* NewPersonaContext = NewObject<UAnimationEditModeContext>();
39 Записывает в NewPersonaContext->EditMode значение InEditMode
40 Возвращает NewPersonaContext
```

<a id="sym-1002110"></a>

## FAnimationEditMode::FAnimationEditMode

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 48 · prototype

```
UE_API FAnimationEditMode::FAnimationEditMode()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002099)

<a id="sym-1002111"></a>

## FAnimationEditMode::FAnimationEditMode

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 50 · prototype

```
FAnimationEditMode::FAnimationEditMode(const FAnimationEditMode &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1002112"></a>

## FAnimationEditMode::operator =

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 51 · prototype

```
FAnimationEditMode & FAnimationEditMode::operator =(const FAnimationEditMode &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1002113"></a>

## FAnimationEditMode::Enter

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 53 · prototype

```
UE_API void FAnimationEditMode::Enter()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002100)

<a id="sym-1002114"></a>

## FAnimationEditMode::Exit

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 54 · prototype

```
UE_API void FAnimationEditMode::Exit()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002101)

<a id="sym-1002115"></a>

## FAnimationEditMode::AddReferencedObjects

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 55 · prototype

```
UE_API void FAnimationEditMode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002102)

<a id="sym-1002116"></a>

## FAnimationEditMode::RequiresLegacyViewportInteractions

Source/Editor/AnimationEditMode/Public/AnimationEditMode.h, строка 57 · function

```
bool FAnimationEditMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-1002117"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 111 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimationEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1002118"></a>

## FAnimationEditor::~FAnimationEditor

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 115 · function

```
FAnimationEditor::~FAnimationEditor()
```

AST · строки 115–125

```
117 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
118 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
120 Если (PersonaToolkit.IsValid())
122   Объявляет — constexpr bool bSetPreviewMeshInAsset = false;
123   Вызывает PersonaToolkit->SetPreviewMesh(nullptr, bSetPreviewMeshInAsset)
```

<a id="sym-1002119"></a>

## FAnimationEditor::RegisterTabSpawners

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 127 · function

```
void FAnimationEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 127–132

```
129 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_AnimationEditor", "Animation Editor"))
131 Вызывает FAssetEditorToolkit::RegisterTabSpawners( InTabManager )
```

<a id="sym-1002120"></a>

## FAnimationEditor::UnregisterTabSpawners

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 134 · function

```
void FAnimationEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::UnregisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
```

<a id="sym-1002121"></a>

## FAnimationEditor::InitAnimationEditor

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 139 · function

```
void FAnimationEditor::InitAnimationEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UAnimationAsset * InAnimationAsset)
```

AST · строки 139–182

```
141 Записывает в AnimationAsset значение InAnimationAsset
144 Вызывает FReimportManager::Instance()->OnPostReimport().AddRaw(this, &FAnimationEditor::HandlePostReimport)
145 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddRaw(this, &FAnimationEditor::HandlePostImport)
147 Объявляет — FPersonaToolkitArgs PersonaToolkitArgs;
148 Записывает в PersonaToolkitArgs.OnPreviewSceneSettingsCustomized значение FOnPreviewSceneSettingsCustomized::FDelegate::CreateSP(this, &FAnimationEditor::HandleOnPreviewSceneSettingsCustomized)
150 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
151 Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit(InAnimationAsset, PersonaToolkitArgs)
153 Вызывает PersonaToolkit->GetPreviewScene()->SetDefaultAnimationMode(EPreviewSceneDefaultAnimationMode::Animation)
155 Объявляет — FSkeletonTreeArgs SkeletonTreeArgs;
156 Записывает в SkeletonTreeArgs.OnSelectionChanged значение FOnSkeletonTreeSelectionChanged::CreateSP(this, &FAnimationEditor::HandleSelectionChanged)
157 Записывает в SkeletonTreeArgs.PreviewScene значение PersonaToolkit->GetPreviewScene()
158 Записывает в SkeletonTreeArgs.ContextName значение GetToolkitFName()
160 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
161 Записывает в SkeletonTree значение SkeletonEditorModule.CreateSkeletonTree(PersonaToolkit->GetSkeleton(), SkeletonTreeArgs)
163 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
164 Объявляет — const bool bCreateDefaultToolbar = true;
165 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, AnimationEditorAppIdentifier, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InAnimationAsset)
167 Вызывает BindCommands()
169 Вызывает AddApplicationMode( AnimationEditorModes::AnimationEditorMode, MakeShareable(new FAnimationEditorMode(SharedThis(this), SkeletonTree.ToSharedRef())))
173 Вызывает SetCurrentMode(AnimationEditorModes::AnimationEditorMode)
175 Вызывает ExtendMenu()
176 Вызывает ExtendToolbar()
177 Вызывает RegenerateMenusAndToolbars()
179 Вызывает OpenNewAnimationDocumentTab(AnimationAsset)
181 Вызывает PersonaToolkit->GetPreviewScene()->SetAllowMeshHitProxies(false)
```

<a id="sym-1002122"></a>

## FAnimationEditor::GetToolkitFName

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 184 · function

```
FName FAnimationEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "AnimationEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает FName("AnimationEditor")
```

<a id="sym-1002123"></a>

## FAnimationEditor::GetBaseToolkitName

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 189 · function

```
FText FAnimationEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "AnimationEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает LOCTEXT("AppLabel", "AnimationEditor")
```

<a id="sym-1002124"></a>

## FAnimationEditor::GetWorldCentricTabPrefix

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 194 · function

```
FString FAnimationEditor::GetWorldCentricTabPrefix() const
```

AST · строки 194–197

```
196 Возвращает LOCTEXT("WorldCentricTabPrefix", "AnimationEditor ").ToString()
```

<a id="sym-1002125"></a>

## FAnimationEditor::GetWorldCentricTabColorScale

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 199 · function

```
FLinearColor FAnimationEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-1002126"></a>

## FAnimationEditor::InitToolMenuContext

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 204 · function

```
void FAnimationEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 204–215

```
206 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
208 Объявляет — UAnimationToolMenuContext* AnimationToolMenuContext = NewObject<UAnimationToolMenuContext>();
209 Записывает в AnimationToolMenuContext->AnimationEditor значение SharedThis(this)
210 Вызывает MenuContext.AddObject(AnimationToolMenuContext)
212 Объявляет — UPersonaToolMenuContext* PersonaToolMenuContext = NewObject<UPersonaToolMenuContext>();
213 Вызывает PersonaToolMenuContext->SetToolkit(GetPersonaToolkit())
214 Вызывает MenuContext.AddObject(PersonaToolMenuContext)
```

<a id="sym-1002127"></a>

## FAnimationEditor::Tick

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 217 · function

```
void FAnimationEditor::Tick(float DeltaTime)
```

AST · строки 217–225

```
220 Если (GetPersonaToolkit()->GetMesh() && GetPersonaToolkit()->GetMesh()->IsCompiling())
222   Завершает вызов без значения
224 Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
```

<a id="sym-1002128"></a>

## FAnimationEditor::GetStatId

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 227 · function

```
TStatId FAnimationEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAnimationEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAnimationEditor, STATGROUP_Tickables)
```

<a id="sym-1002129"></a>

## FAnimationEditor::AddReferencedObjects

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 232 · function

```
void FAnimationEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами AnimationAsset. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает Collector.AddReferencedObject(AnimationAsset)
```

<a id="sym-1002130"></a>

## FAnimationEditor::BindCommands

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 237 · function

```
void FAnimationEditor::BindCommands()
```

AST · строки 237–275

```
239 Вызывает FAnimationEditorCommands::Register()
241 Вызывает ToolkitCommands->MapAction(FAnimationEditorCommands::Get().ApplyCompression, FExecuteAction::CreateSP(this, &FAnimationEditor::OnApplyCompression), FCanExecuteAction::CreateSP(this, &FAnimationEditor::HasValidAnimationSequence))
245 Вызывает ToolkitCommands->MapAction(FAnimationEditorCommands::Get().SetKey, FExecuteAction::CreateSP(this, &FAnimationEditor::OnSetKey), FCanExecuteAction::CreateSP(this, &FAnimationEditor::CanSetKey))
249 Вызывает ToolkitCommands->MapAction(FAnimationEditorCommands::Get().ReimportAnimation, FExecuteAction::CreateSP(this, &FAnimationEditor::OnReimportAnimation, false), FCanExecuteAction::CreateSP(this, &FAnimationEditor::HasValidAnimationSequence))
253 Вызывает ToolkitCommands->MapAction(FAnimationEditorCommands::Get().ReimportAnimationWithDialog, FExecuteAction::CreateSP(this, &FAnimationEditor::OnReimportAnimation, true), FCanExecuteAction::CreateSP(this, &FAnimationEditor::HasValidAnimationSequence))
257 Вызывает ToolkitCommands->MapAction(FAnimationEditorCommands::Get().ExportToFBX_AnimData, FExecuteAction::CreateSP(this, &FAnimationEditor::OnExportToFBX, EExportSourceOption::CurrentAnimation_AnimData), FCanExecuteAction::CreateSP(this, &FAnimationEditor::HasValidAnimationSequence))
261 Вызывает ToolkitCommands->MapAction(FAnimationEditorCommands::Get().ExportToFBX_PreviewMesh, FExecuteAction::CreateSP(this, &FAnimationEditor::OnExportToFBX, EExportSourceOption::CurrentAnimation_PreviewMesh), FCanExecuteAction::CreateSP(this, &FAnimationEditor::HasValidAnimationSequence))
265 Вызывает ToolkitCommands->MapAction(FAnimationEditorCommands::Get().AddLoopingInterpolation, FExecuteAction::CreateSP(this, &FAnimationEditor::OnAddLoopingInterpolation), FCanExecuteAction::CreateSP(this, &FAnimationEditor::HasValidAnimationSequence))
269 Вызывает ToolkitCommands->MapAction(FAnimationEditorCommands::Get().RemoveBoneTracks, FExecuteAction::CreateSP(this, &FAnimationEditor::OnRemoveBoneTrack), FCanExecuteAction::CreateSP(this, &FAnimationEditor::HasValidAnimationSequence))
273 Вызывает ToolkitCommands->MapAction(FPersonaCommonCommands::Get().TogglePlay, FExecuteAction::CreateRaw(&GetPersonaToolkit()->GetPreviewScene().Get(), &IPersonaPreviewScene::TogglePlayback))
```

<a id="sym-1002131"></a>

## FAnimationEditor::GetAnimationEditor

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 277 · function

```
TSharedPtr<FAnimationEditor> FAnimationEditor::GetAnimationEditor(const FToolMenuContext & InMenuContext)
```

AST · строки 277–288

```
279 Если (UAnimationToolMenuContext* Context = InMenuContext.FindContext<UAnimationToolMenuContext>())
281   Если (Context->AnimationEditor.IsValid())
283     Возвращает StaticCastSharedPtr<FAnimationEditor>(Context->AnimationEditor.Pin())
287 Возвращает TSharedPtr<FAnimationEditor>()
```

<a id="sym-1002132"></a>

## FAnimationEditor::HandleOnPreviewSceneSettingsCustomized

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 290 · function

```
void FAnimationEditor::HandleOnPreviewSceneSettingsCustomized(IDetailLayoutBuilder & DetailBuilder) const
```

Передаёт управление DetailBuilder.HideCategory с аргументами "Animation Blueprint". Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает DetailBuilder.HideCategory("Animation Blueprint")
```

<a id="sym-1002133"></a>

## FAnimationEditor::ExtendToolbar

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 295 · function

```
void FAnimationEditor::ExtendToolbar()
```

AST · строки 295–377

```
297 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
300 Объявляет — FName ParentName;
301 Объявляет — static const FName MenuName = GetToolMenuToolbarName(ParentName);
303 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(MenuName);
304 Объявляет — const FToolMenuInsert SectionInsertLocation("Asset", EToolMenuInsertType::After);
307 Вызывает ToolMenu->AddDynamicSection("Persona", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InToolMenu) { TSharedPtr<FAnimationEditor> AnimationEditor = GetAnimationEditor(InToolMenu->Context); if (AnimationEditor.IsValid() && AnimationEditor->PersonaToolkit.IsValid()) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); FPersonaModule::FCommonToolbarExtensionArgs Args; Args.bPreviewAnimation = false; Args.bReferencePose = false; PersonaModule.AddCommonToolbarExtensions(InToolMenu, Args); } }), SectionInsertLocation)
322 Объявляет — FToolMenuSection& AnimationSection = ToolMenu->AddSection("Animation", LOCTEXT("ToolbarAnimationSectionLabel", "Animation"), SectionInsertLocation);
323 Вызывает AnimationSection.AddEntry(FToolMenuEntry::InitToolBarButton(FAnimationEditorCommands::Get().ReimportAnimation))
324 Вызывает AnimationSection.AddEntry(FToolMenuEntry::InitToolBarButton(FAnimationEditorCommands::Get().ReimportAnimationWithDialog))
325 Вызывает AnimationSection.AddEntry(FToolMenuEntry::InitToolBarButton(FAnimationEditorCommands::Get().ApplyCompression, LOCTEXT("Toolbar_ApplyCompression", "Apply Compression")))
326 Вызывает AnimationSection.AddEntry(FToolMenuEntry::InitComboButton( "ExportAsset", FToolUIActionChoice(FUIAction()), FNewToolMenuChoice(FOnGetContent::CreateSP(this, &FAnimationEditor::GenerateExportAssetMenu)), LOCTEXT("ExportAsset_Label", "Export Asset"), LOCTEXT("ExportAsset_ToolTip", "Export Assets for this skeleton."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ExportToFBX") ))
337 Объявляет — FToolMenuSection& EditingSection = ToolMenu->AddSection("Editing", LOCTEXT("ToolbarEditingSectionLabel", "Editing"), SectionInsertLocation);
338 Вызывает EditingSection.AddEntry(FToolMenuEntry::InitToolBarButton(FAnimationEditorCommands::Get().SetKey, LOCTEXT("Toolbar_SetKey", "Key")))
342 Если (ToolbarExtender.IsValid())
344   Вызывает RemoveToolbarExtender(ToolbarExtender)
345   Вызывает ToolbarExtender.Reset()
348 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
350 Вызывает AddToolbarExtender(ToolbarExtender)
352 Объявляет — IAnimationEditorModule& AnimationEditorModule = FModuleManager::GetModuleChecked<IAnimationEditorModule>("AnimationEditor");
353 Вызывает AddToolbarExtender(AnimationEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
355 Объявляет — TArray<IAnimationEditorModule::FAnimationEditorToolbarExtender> ToolbarExtenderDelegates = AnimationEditorModule.GetAllAnimationEditorToolbarExtenders();
357 Перебор — for (auto& ToolbarExtenderDelegate : ToolbarExtenderDelegates)
359   Если (ToolbarExtenderDelegate.IsBound())
361     Вызывает AddToolbarExtender(ToolbarExtenderDelegate.Execute(GetToolkitCommands(), SharedThis(this)))
366 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ToolbarBuilder) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(AnimationAsset); AddToolbarWidget(PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily)); } ))
```

<a id="sym-1002134"></a>

## FAnimationEditor::ExtendToolbar::__anon8882ef130102

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 308 · function

```
FAnimationEditor::ExtendToolbar::__anon8882ef130102(UToolMenu* InToolMenu)
```

Лямбда AST · строки 308–318

```
307 Захват лямбды — []
309 Объявляет — TSharedPtr<FAnimationEditor> AnimationEditor = GetAnimationEditor(InToolMenu->Context);
310 Если (AnimationEditor.IsValid() && AnimationEditor->PersonaToolkit.IsValid())
312   Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
313   Объявляет — FPersonaModule::FCommonToolbarExtensionArgs Args;
314   Записывает в Args.bPreviewAnimation значение false
315   Записывает в Args.bReferencePose значение false
316   Вызывает PersonaModule.AddCommonToolbarExtensions(InToolMenu, Args)
```

<a id="sym-1002135"></a>

## FAnimationEditor::ExtendToolbar::__anon8882ef130202

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 371 · function

```
FAnimationEditor::ExtendToolbar::__anon8882ef130202(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 371–375

```
370 Захват лямбды — [this]
372 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
373 Объявляет — TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(AnimationAsset);
374 Вызывает AddToolbarWidget(PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily))
```

<a id="sym-1002136"></a>

## FAnimationEditor::ExtendMenu

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 379 · function

```
void FAnimationEditor::ExtendMenu()
```

AST · строки 379–408

```
381 Записывает в MenuExtender значение MakeShareable(new FExtender)
383 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
386 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu("AssetEditor.AnimationEditor.MainMenu.Asset");
387 Объявляет — const FToolMenuInsert SectionInsertLocation("AssetEditorActions", EToolMenuInsertType::After);
389 Объявляет — FToolMenuSection& AnimationSection = ToolMenu->AddSection("AnimationEditor", LOCTEXT("AnimationEditorAssetMenu_Animation", "Animation"), SectionInsertLocation);
390 Вызывает AnimationSection.AddEntry(FToolMenuEntry::InitMenuEntry(FAnimationEditorCommands::Get().ApplyCompression))
392 Вызывает AnimationSection.AddEntry(FToolMenuEntry::InitSubMenu( "ExportAsset", LOCTEXT("ExportAsset_Label", "Export Asset"), LOCTEXT("ExportAsset_ToolTip", "Export Assets for this skeleton."), FNewToolMenuChoice(FNewMenuDelegate::CreateSP(this, &FAnimationEditor::FillExportAssetMenu)), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ExportToFBX") ))
401 Вызывает AnimationSection.AddEntry(FToolMenuEntry::InitMenuEntry(FAnimationEditorCommands::Get().AddLoopingInterpolation))
402 Вызывает AnimationSection.AddEntry(FToolMenuEntry::InitMenuEntry(FAnimationEditorCommands::Get().RemoveBoneTracks))
404 Вызывает AddMenuExtender(MenuExtender)
406 Объявляет — IAnimationEditorModule& AnimationEditorModule = FModuleManager::GetModuleChecked<IAnimationEditorModule>("AnimationEditor");
407 Вызывает AddMenuExtender(AnimationEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1002137"></a>

## FAnimationEditor::HandleObjectsSelected

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 410 · function

```
void FAnimationEditor::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

AST · строки 410–418

```
412 Если (DetailsView.IsValid())
414   Вызывает DetailsView->SetObjects(InObjects)
416   Вызывает OnAnimationEditorObjectsSelectedDelegate.Broadcast(InObjects)
```

<a id="sym-1002138"></a>

## FAnimationEditor::HandleSelectionChanged

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 420 · function

```
void FAnimationEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

AST · строки 420–432

```
422 Вызывает RouteTreeSelectionToModeManager(InSelectedItems)
424 Если (DetailsView.IsValid())
426   Объявляет — TArray<UObject*> Objects;
427   Вызывает Algo::TransformIf(InSelectedItems, Objects, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject() != nullptr; }, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject(); })
428   Вызывает DetailsView->SetObjects(Objects)
430   Вызывает OnAnimationEditorObjectsSelectedDelegate.Broadcast(Objects)
```

<a id="sym-1002139"></a>

## FAnimationEditor::HandleSelectionChanged::__anon8882ef130302

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 427 · function

```
FAnimationEditor::HandleSelectionChanged::__anon8882ef130302(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1002139)

<a id="sym-1002140"></a>

## FAnimationEditor::HandleSelectionChanged::__anon8882ef130402

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 427 · function

```
FAnimationEditor::HandleSelectionChanged::__anon8882ef130402(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1002140)

<a id="sym-1002141"></a>

## FAnimationEditor::AddViewportOverlayWidget

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 434 · function

```
void FAnimationEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder)
```

AST · строки 434–440

```
436 Если (Viewport.IsValid())
438   Вызывает Viewport->AddOverlayWidget(InOverlaidWidget, ZOrder)
```

<a id="sym-1002142"></a>

## FAnimationEditor::RemoveViewportOverlayWidget

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 442 · function

```
void FAnimationEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

AST · строки 442–448

```
444 Если (Viewport.IsValid())
446   Вызывает Viewport->RemoveOverlayWidget(InOverlaidWidget)
```

<a id="sym-1002143"></a>

## FAnimationEditor::HandleObjectSelected

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 450 · function

```
void FAnimationEditor::HandleObjectSelected(UObject * InObject)
```

AST · строки 450–458

```
452 Если (DetailsView.IsValid())
454   Вызывает DetailsView->SetObject(InObject)
456   Вызывает OnAnimationEditorObjectsSelectedDelegate.Broadcast({InObject})
```

<a id="sym-1002144"></a>

## FAnimationEditor::HandleDetailsCreated

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 460 · function

```
void FAnimationEditor::HandleDetailsCreated(const TSharedRef<IDetailsView> & InDetailsView)
```

Выполняет присваивание DetailsView из InDetailsView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 460–463

```
462 Записывает в DetailsView значение InDetailsView
```

<a id="sym-1002145"></a>

## FAnimationEditor::OpenNewAnimationDocumentTab

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 465 · function

```
TSharedPtr<SDockTab> FAnimationEditor::OpenNewAnimationDocumentTab(UAnimationAsset * InAnimAsset)
```

AST · строки 465–576

```
467 Объявляет — TSharedPtr<SDockTab> OpenedTab;
469 Если (InAnimAsset != nullptr)
471   Объявляет — FString DocumentLink;
473   Объявляет — FAnimDocumentArgs Args(PersonaToolkit->GetPreviewScene(), GetPersonaToolkit(), GetSkeletonTree()->GetEditableSkeleton(), OnSectionsChanged);
474   Записывает в Args.OnDespatchObjectsSelected значение FOnObjectsSelected::CreateSP(this, &FAnimationEditor::HandleObjectsSelected)
475   Записывает в Args.OnDespatchInvokeTab значение FOnInvokeTab::CreateSP(this, &FAssetEditorToolkit::InvokeTab)
476   Записывает в Args.OnDespatchSectionsChanged значение FSimpleDelegate::CreateSP(this, &FAnimationEditor::HandleSectionsChanged)
478   Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
479   Объявляет — TSharedRef<SWidget> TabContents = PersonaModule.CreateEditorWidgetForAnimDocument(SharedThis(this), InAnimAsset, Args, DocumentLink);
481   Если (AnimationAsset)
483     Вызывает RemoveEditingObject(AnimationAsset)
486   Вызывает AddEditingObject(InAnimAsset)
487   Записывает в AnimationAsset значение InAnimAsset
489   Вызывает GetPersonaToolkit()->GetPreviewScene()->SetPreviewAnimationAsset(InAnimAsset)
490   Вызывает GetPersonaToolkit()->SetAnimationAsset(InAnimAsset)
493   Если (AnimCurveDocumentTab.IsValid())
495     Вызывает AnimCurveDocumentTab.Pin()->RequestCloseTab()
498   Вызывает AnimCurveDocumentTab.Reset()
500   Операция — struct Local { static FText GetObjectName(UObject* Object) { return FText::FromString(Object->GetName()); } }
508   Объявляет — TAttribute<FText> NameAttribute = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&Local::GetObjectName, (UObject*)InAnimAsset));
510   Объявляет — const bool bIsReusedEditor = SharedAnimDocumentTab.IsValid();
511   Если (bIsReusedEditor)
513     Записывает в OpenedTab значение SharedAnimDocumentTab.Pin()
514     Вызывает OpenedTab->SetContent(TabContents)
515     Вызывает OpenedTab->ActivateInParent(ETabActivationCause::SetDirectly)
516     Вызывает OpenedTab->SetLabel(NameAttribute)
517     Вызывает OpenedTab->SetLeftContent(IDocumentation::Get()->CreateAnchor(DocumentLink))
519   Иначе
521     Записывает в OpenedTab значение SNew(SDockTab) .Label(NameAttribute) .TabRole(ETabRole::DocumentTab) .TabColorScale(GetTabColorScale()) .OnTabClosed_Lambda([this](TSharedRef<SDockTab> InTab) { TSharedPtr<SDockTab> CurveTab = AnimCurveDocumentTab.Pin(); if(CurveTab.IsValid()) { CurveTab->RequestCloseTab(); } }) [ TabContents ]
537     Вызывает OpenedTab->SetLeftContent(IDocumentation::Get()->CreateAnchor(DocumentLink))
539     Вызывает TabManager->InsertNewDocumentTab(AnimationEditorTabs::DocumentTab, FTabManager::ESearchPreference::RequireClosedTab, OpenedTab.ToSharedRef())
541     Записывает в SharedAnimDocumentTab значение OpenedTab
545   Если (InAnimAsset->IsA<UAnimMontage>())
547     Вызывает TabManager->TryInvokeTab(AnimationEditorTabs::AnimMontageSectionsTab)
550     Если (bIsReusedEditor)
552       Вызывает TabManager->TryInvokeTab(AnimationEditorTabs::AssetBrowserTab)
554     Вызывает OnSectionsChanged.Broadcast()
556   Иначе
559     Объявляет — TSharedPtr<SDockTab> OpenMontageSectionsTab = TabManager->FindExistingLiveTab(AnimationEditorTabs::AnimMontageSectionsTab);
560     Если (OpenMontageSectionsTab.IsValid())
562       Вызывает OpenMontageSectionsTab->RequestCloseTab()
566   Если (SequenceBrowser.IsValid())
568     Вызывает SequenceBrowser.Pin()->SelectAsset(InAnimAsset)
572   Вызывает PersonaModule.RecordAssetOpened(FAssetData(InAnimAsset))
575 Возвращает OpenedTab
```

<a id="sym-1002146"></a>

## FAnimationEditor::OpenNewAnimationDocumentTab::Local::GetObjectName

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 502 · function

```
FText FAnimationEditor::OpenNewAnimationDocumentTab::Local::GetObjectName(UObject * Object)
```

AST · строки 502–505

```
504 Возвращает FText::FromString(Object->GetName())
```

<a id="sym-1002147"></a>

## FAnimationEditor::OpenNewAnimationDocumentTab::__anon8882ef130502

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 526 · function

```
FAnimationEditor::OpenNewAnimationDocumentTab::__anon8882ef130502(TSharedRef<SDockTab> InTab)
```

Лямбда AST · строки 526–532

```
525 Захват лямбды — [this]
527 Объявляет — TSharedPtr<SDockTab> CurveTab = AnimCurveDocumentTab.Pin();
528 Если (CurveTab.IsValid())
530   Вызывает CurveTab->RequestCloseTab()
```

<a id="sym-1002148"></a>

## FAnimationEditor::EditCurves

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 578 · function

```
void FAnimationEditor::EditCurves(UAnimSequenceBase * InAnimSequence,const TArray<FCurveEditInfo> & InCurveInfo,const TSharedPtr<ITimeSliderController> & InExternalTimeSliderController)
```

AST · строки 578–612

```
580 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
582 Если (!AnimCurveDocumentTab.IsValid())
584   Объявляет — TSharedRef<IAnimSequenceCurveEditor> NewCurveEditor = PersonaModule.CreateCurveWidgetForAnimDocument(SharedThis(this), GetPersonaToolkit()->GetPreviewScene(), InAnimSequence, InExternalTimeSliderController, TabManager);
585   Записывает в CurveEditor значение NewCurveEditor
587   Объявляет — TSharedPtr<SDockTab> CurveTab = SNew(SDockTab) .Label(LOCTEXT("CurveEditorTabTitle", "Curve Editor")) .TabRole(ETabRole::DocumentTab) .TabColorScale(GetTabColorScale()) [ NewCurveEditor ];
595   Записывает в AnimCurveDocumentTab значение CurveTab
597   Вызывает TabManager->InsertNewDocumentTab(AnimationEditorTabs::CurveEditorTab, FTabManager::ESearchPreference::RequireClosedTab, CurveTab.ToSharedRef())
599 Иначе
601   Вызывает TabManager->DrawAttention(AnimCurveDocumentTab.Pin().ToSharedRef())
604 Вызывает check(CurveEditor.IsValid())
606 Перебор — for(const FCurveEditInfo& CurveInfo : InCurveInfo)
608   Вызывает CurveEditor.Pin()->AddCurve(CurveInfo.CurveDisplayName, CurveInfo.CurveColor, CurveInfo.CurveName, CurveInfo.Type, CurveInfo.CurveIndex, CurveInfo.OnCurveModified)
611 Вызывает CurveEditor.Pin()->ZoomToFit()
```

<a id="sym-1002149"></a>

## FAnimationEditor::StopEditingCurves

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 614 · function

```
void FAnimationEditor::StopEditingCurves(const TArray<FCurveEditInfo> & InCurveInfo)
```

AST · строки 614–623

```
616 Если (CurveEditor.IsValid())
618   Перебор — for(const FCurveEditInfo& CurveInfo : InCurveInfo)
620     Вызывает CurveEditor.Pin()->RemoveCurve(CurveInfo.CurveName, CurveInfo.Type, CurveInfo.CurveIndex)
```

<a id="sym-1002150"></a>

## FAnimationEditor::HandleSectionsChanged

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 625 · function

```
void FAnimationEditor::HandleSectionsChanged()
```

Передаёт управление OnSectionsChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 625–628

```
627 Вызывает OnSectionsChanged.Broadcast()
```

<a id="sym-1002151"></a>

## FAnimationEditor::SetAnimationAsset

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 630 · function

```
void FAnimationEditor::SetAnimationAsset(UAnimationAsset * AnimAsset)
```

Передаёт управление HandleOpenNewAsset с аргументами AnimAsset. Сам вызов записан как отдельная инструкция.

AST · строки 630–633

```
632 Вызывает HandleOpenNewAsset(AnimAsset)
```

<a id="sym-1002152"></a>

## FAnimationEditor::GetAssetBrowser

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 635 · function

```
IAnimationSequenceBrowser * FAnimationEditor::GetAssetBrowser() const
```

AST · строки 635–638

```
637 Возвращает SequenceBrowser.Pin().Get()
```

<a id="sym-1002153"></a>

## FAnimationEditor::HandleOpenNewAsset

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 640 · function

```
void FAnimationEditor::HandleOpenNewAsset(UObject * InNewAsset)
```

AST · строки 640–646

```
642 Если (UAnimationAsset* NewAnimationAsset = Cast<UAnimationAsset>(InNewAsset))
644   Вызывает OpenNewAnimationDocumentTab(NewAnimationAsset)
```

<a id="sym-1002154"></a>

## FAnimationEditor::HandleGetAsset

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 648 · function

```
UObject * FAnimationEditor::HandleGetAsset()
```

Возвращает результат GetEditingObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–651

```
650 Возвращает GetEditingObject()
```

<a id="sym-1002155"></a>

## FAnimationEditor::HasValidAnimationSequence

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 653 · function

```
bool FAnimationEditor::HasValidAnimationSequence() const
```

AST · строки 653–657

```
655 Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimationAsset);
656 Возвращает (AnimSequence != nullptr)
```

<a id="sym-1002156"></a>

## FAnimationEditor::CanSetKey

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 659 · function

```
bool FAnimationEditor::CanSetKey() const
```

AST · строки 659–663

```
661 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PersonaToolkit->GetPreviewMeshComponent();
662 Возвращает (HasValidAnimationSequence() && PreviewMeshComponent->BonesOfInterest.Num() > 0)
```

<a id="sym-1002157"></a>

## FAnimationEditor::OnSetKey

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 665 · function

```
void FAnimationEditor::OnSetKey()
```

AST · строки 665–672

```
667 Если (AnimationAsset)
669   Объявляет — UDebugSkelMeshComponent* Component = PersonaToolkit->GetPreviewMeshComponent();
670   Вызывает Component->PreviewInstance->SetKey()
```

<a id="sym-1002158"></a>

## FAnimationEditor::OnReimportAnimation

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 674 · function

```
void FAnimationEditor::OnReimportAnimation(bool bWithDialog)
```

AST · строки 674–697

```
676 Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimationAsset);
677 Если (AnimSequence)
679   Объявляет — constexpr bool bAskForNewFileIfMissingTrue = true;
680   Объявляет — constexpr bool bShowNotificationTrue = true;
681   Объявляет — const FString PreferredReimportFileEmpty = TEXT("");
682   Объявляет — constexpr FReimportHandler* SpecifiedReimportHandlerNull = nullptr;
683   Объявляет — constexpr bool bForceNewFileFalse = false;
684   Объявляет — constexpr int32 SourceFileIndex = INDEX_NONE;
685   Объявляет — constexpr bool bAutomatedFalse = false;
687   Вызывает FReimportManager::Instance()->ReimportAsync(AnimSequence , bAskForNewFileIfMissingTrue , bShowNotificationTrue , PreferredReimportFileEmpty , SpecifiedReimportHandlerNull , SourceFileIndex , bForceNewFileFalse , bAutomatedFalse , bWithDialog)
```

<a id="sym-1002159"></a>

## FAnimationEditor::OnApplyCompression

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 699 · function

```
void FAnimationEditor::OnApplyCompression()
```

AST · строки 699–709

```
701 Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimationAsset);
702 Если (AnimSequence)
704   Объявляет — TArray<TWeakObjectPtr<UAnimSequence>> AnimSequences;
705   Вызывает AnimSequences.Add(AnimSequence)
706   Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
707   Вызывает PersonaModule.ApplyCompression(AnimSequences, false)
```

<a id="sym-1002160"></a>

## FAnimationEditor::OnExportToFBX

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 711 · function

```
void FAnimationEditor::OnExportToFBX(const EExportSourceOption Option)
```

AST · строки 711–730

```
713 Объявляет — UAnimSequence* AnimSequenceToRecord = nullptr;
714 Если (Option == EExportSourceOption::CurrentAnimation_AnimData)
716   Объявляет — TArray<UObject*> AssetsToExport;
717   Вызывает AssetsToExport.Add(AnimationAsset)
718   Вызывает ExportToFBX(AssetsToExport, false)
720 Иначе
720   Если (Option == EExportSourceOption::CurrentAnimation_PreviewMesh)
722     Объявляет — TArray<TSoftObjectPtr<UObject>> Skeletons;
723     Вызывает Skeletons.Add(PersonaToolkit->GetSkeleton())
724     Вызывает AnimationEditorUtils::CreateAnimationAssets(Skeletons, UAnimSequence::StaticClass(), FString("_PreviewMesh"), FAnimAssetCreated::CreateSP(this, &FAnimationEditor::ExportToFBX, true), AnimationAsset, true)
726   Иначе
728     Вызывает ensure(false)
```

<a id="sym-1002161"></a>

## FAnimationEditor::ExportToFBX

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 732 · function

```
bool FAnimationEditor::ExportToFBX(const TArray<UObject * > AssetsToExport,bool bRecordAnimation)
```

AST · строки 732–759

```
734 Объявляет — bool AnimSequenceExportResult = false;
735 Объявляет — TArray<TWeakObjectPtr<UAnimSequence>> AnimSequences;
736 Если (AssetsToExport.Num() > 0)
738   Объявляет — UAnimSequence* AnimationToRecord = Cast<UAnimSequence>(AssetsToExport[0]);
739   Если (AnimationToRecord)
741     Если (bRecordAnimation)
743       Объявляет — USkeletalMeshComponent* MeshComponent = PersonaToolkit->GetPreviewMeshComponent();
744       Вызывает RecordMeshToAnimation(MeshComponent, AnimationToRecord)
747     Вызывает AnimSequences.Add(AnimationToRecord)
751 Если (AnimSequences.Num() > 0)
753   Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
756   Записывает в AnimSequenceExportResult значение PersonaModule.ExportToFBX(AnimSequences, GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset())
758 Возвращает AnimSequenceExportResult
```

<a id="sym-1002162"></a>

## FAnimationEditor::OnAddLoopingInterpolation

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 761 · function

```
void FAnimationEditor::OnAddLoopingInterpolation()
```

AST · строки 761–771

```
763 Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimationAsset);
764 Если (AnimSequence)
766   Объявляет — TArray<TWeakObjectPtr<UAnimSequence>> AnimSequences;
767   Вызывает AnimSequences.Add(AnimSequence)
768   Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
769   Вызывает PersonaModule.AddLoopingInterpolation(AnimSequences)
```

<a id="sym-1002163"></a>

## FAnimationEditor::OnRemoveBoneTrack

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 773 · function

```
void FAnimationEditor::OnRemoveBoneTrack()
```

AST · строки 773–787

```
775 Если ( FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("WarningOnRemovingBoneTracks", "This will clear all bone transform of the animation, source data, and edited layer information. This doesn't remove notifies, and curves. Do you want to continue?")) == EAppReturnType::Yes)
777   Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimationAsset);
778   Если (AnimSequence)
780     Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
781     Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("OnRemoveBoneTrack_Bracket", "Removing all Bone Animation and Transform Curve Tracks"));
783     Вызывает Controller.RemoveAllBoneTracks()
784     Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Transform)
```

<a id="sym-1002164"></a>

## FAnimationEditor::GenerateExportAssetMenu

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 789 · function

```
TSharedRef<SWidget> FAnimationEditor::GenerateExportAssetMenu() const
```

AST · строки 789–795

```
791 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
792 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, GetToolkitCommands());
793 Вызывает FillExportAssetMenu(MenuBuilder)
794 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1002165"></a>

## FAnimationEditor::FillExportAssetMenu

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 796 · function

```
void FAnimationEditor::FillExportAssetMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 796–804

```
798 Вызывает MenuBuilder.BeginSection("AnimationExport", LOCTEXT("ExportAssetMenuHeading", "Export"))
800 Вызывает MenuBuilder.AddMenuEntry(FAnimationEditorCommands::Get().ExportToFBX_AnimData)
801 Вызывает MenuBuilder.AddMenuEntry(FAnimationEditorCommands::Get().ExportToFBX_PreviewMesh)
803 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1002166"></a>

## FindOrAddCurve

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 806 · function

```
FRichCurve * FindOrAddCurve(UCurveTable * CurveTable,FName CurveName)
```

AST · строки 806–817

```
809 Объявляет — FRichCurve* Curve = CurveTable->FindRichCurve(CurveName, FString());
810 Если (Curve == nullptr)
813   Записывает в Curve значение &CurveTable->AddRichCurve(CurveName)
816 Возвращает Curve
```

<a id="sym-1002167"></a>

## FAnimationEditor::CopyCurveToSoundWave

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 819 · function

```
void FAnimationEditor::CopyCurveToSoundWave(const FAssetData & SoundWaveAssetData) const
```

AST · строки 819–864

```
821 Объявляет — USoundWave* SoundWave = Cast<USoundWave>(SoundWaveAssetData.GetAsset());
822 Объявляет — UAnimSequence* Sequence = Cast<UAnimSequence>(AnimationAsset);
824 Если (!SoundWave || !Sequence)
826   Завершает вызов без значения
830 Если (!SoundWave->GetInternalCurveData())
832   Объявляет — static const FName InternalCurveTableName("InternalCurveTable");
833   Объявляет — UCurveTable* NewCurves = NewObject<UCurveTable>(SoundWave, InternalCurveTableName);
834   Вызывает NewCurves->ClearFlags(RF_Public)
835   Вызывает NewCurves->SetFlags(NewCurves->GetFlags() | RF_Standalone | RF_Transactional)
836   Вызывает SoundWave->SetCurveData(NewCurves)
837   Вызывает SoundWave->SetInternalCurveData(NewCurves)
840 Объявляет — UCurveTable* CurveTable = SoundWave->GetInternalCurveData();
843 Перебор — for (const FFloatCurve& FloatCurve : Sequence->GetDataModel()->GetFloatCurves())
845   Объявляет — FRichCurve* Curve = FindOrAddCurve(CurveTable, FloatCurve.GetName());
846   Записывает в *Curve значение FloatCurve.FloatCurve
850 Объявляет — float PreRollTime = 0.f;
851 Объявляет — static const FName AudioCurveName("Audio");
852 Объявляет — FRichCurve* AudioCurve = FindOrAddCurve(CurveTable, AudioCurveName);
853 Вызывает AudioCurve->Reset()
854 Вызывает AudioCurve->AddKey(PreRollTime, 1.0f)
857 Вызывает SoundWave->MarkPackageDirty()
859 Объявляет — FNotificationInfo Notification(FText::Format(LOCTEXT("AddedClassSuccessNotification", "Copied curves to {0}"), FText::FromString(SoundWave->GetName())));
860 Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
863 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1002168"></a>

## FAnimationEditor::ConditionalRefreshEditor

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 866 · function

```
void FAnimationEditor::ConditionalRefreshEditor(UObject * InObject)
```

AST · строки 866–906

```
868 Объявляет — bool bInterestingAsset = true;
870 Если (InObject != GetPersonaToolkit()->GetSkeleton() && (GetPersonaToolkit()->GetSkeleton() && InObject != GetPersonaToolkit()->GetSkeleton()->GetPreviewMesh()) && Cast<UAnimationAsset>(InObject) != AnimationAsset)
872   Записывает в bInterestingAsset значение false
876 Если (UAnimMontage* Montage = Cast<UAnimMontage>(AnimationAsset))
878   Перебор — for (FSlotAnimationTrack& Slot : Montage->SlotAnimTracks)
880     Если (bInterestingAsset)
882       Выходит из ближайшего цикла или switch — break;
885     Перебор — for (FAnimSegment& Segment : Slot.AnimTrack.AnimSegments)
887       Если (Segment.GetAnimReference() == InObject)
889         Записывает в bInterestingAsset значение true
890         Выходит из ближайшего цикла или switch — break;
896 Если (GetPersonaToolkit()->GetSkeleton() == nullptr)
898   Записывает в bInterestingAsset значение false
901 Если (bInterestingAsset)
903   Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
904   Вызывает OpenNewAnimationDocumentTab(Cast<UAnimationAsset>(InObject))
```

<a id="sym-1002169"></a>

## FAnimationEditor::HandlePostReimport

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 908 · function

```
void FAnimationEditor::HandlePostReimport(UObject * InObject,bool bSuccess)
```

AST · строки 908–914

```
910 Если (bSuccess)
912   Вызывает ConditionalRefreshEditor(InObject)
```

<a id="sym-1002170"></a>

## FAnimationEditor::HandlePostImport

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 916 · function

```
void FAnimationEditor::HandlePostImport(UFactory * InFactory,UObject * InObject)
```

Передаёт управление ConditionalRefreshEditor с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 916–919

```
918 Вызывает ConditionalRefreshEditor(InObject)
```

<a id="sym-1002171"></a>

## FAnimationEditor::HandleAnimationSequenceBrowserCreated

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 921 · function

```
void FAnimationEditor::HandleAnimationSequenceBrowserCreated(const TSharedRef<IAnimationSequenceBrowser> & InSequenceBrowser)
```

Выполняет присваивание SequenceBrowser из InSequenceBrowser. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 921–924

```
923 Записывает в SequenceBrowser значение InSequenceBrowser
```

<a id="sym-1002172"></a>

## FAnimationEditor::RecordMeshToAnimation

Source/Editor/AnimationEditor/Private/AnimationEditor.cpp, строка 926 · function

```
bool FAnimationEditor::RecordMeshToAnimation(USkeletalMeshComponent * PreviewComponent,UAnimSequence * NewAsset) const
```

AST · строки 926–930

```
928 Объявляет — ISequenceRecorder& RecorderModule = FModuleManager::Get().LoadModuleChecked<ISequenceRecorder>("SequenceRecorder");
929 Возвращает RecorderModule.RecordSingleNodeInstanceToAnimation(PreviewComponent, NewAsset, /*bShowMessage*/false)
```

<a id="sym-1002173"></a>

## FAnimationEditor::~FAnimationEditor

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 66 · prototype

```
FAnimationEditor::~FAnimationEditor()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002118)

<a id="sym-1002174"></a>

## FAnimationEditor::InitAnimationEditor

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 69 · prototype

```
void FAnimationEditor::InitAnimationEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UAnimationAsset * InAnimationAsset)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002121)

Комментарий исходника

```
Edits the specified Skeleton object
```

<a id="sym-1002175"></a>

## FAnimationEditor::SetAnimationAsset

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 72 · prototype

```
void FAnimationEditor::SetAnimationAsset(UAnimationAsset * AnimAsset)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002151)

Комментарий исходника

```
IAnimationEditor interface
```

<a id="sym-1002176"></a>

## FAnimationEditor::GetAssetBrowser

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 73 · prototype

```
IAnimationSequenceBrowser * FAnimationEditor::GetAssetBrowser() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002152)

<a id="sym-1002177"></a>

## FAnimationEditor::EditCurves

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 74 · prototype

```
void FAnimationEditor::EditCurves(UAnimSequenceBase * InAnimSequence,const TArray<FCurveEditInfo> & InCurveInfo,const TSharedPtr<ITimeSliderController> & InExternalTimeSliderController)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002148)

<a id="sym-1002178"></a>

## FAnimationEditor::StopEditingCurves

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 75 · prototype

```
void FAnimationEditor::StopEditingCurves(const TArray<FCurveEditInfo> & InCurveInfo)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002149)

<a id="sym-1002179"></a>

## FAnimationEditor::OnAnimationEditorObjectsSelected

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 76 · function

```
FOnAnimationEditorObjectsSelected & FAnimationEditor::OnAnimationEditorObjectsSelected()
```

Границы Ctags · строки 76–76

```
76 Возвращает OnAnimationEditorObjectsSelectedDelegate
```

<a id="sym-1002180"></a>

## FAnimationEditor::GetPersonaToolkit

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 79 · function

```
TSharedRef<class IPersonaToolkit> FAnimationEditor::GetPersonaToolkit() const
```

Возвращает результат PersonaToolkit.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает PersonaToolkit.ToSharedRef()
```

<a id="sym-1002181"></a>

## FAnimationEditor::RegisterTabSpawners

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 82 · prototype

```
void FAnimationEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002119)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1002182"></a>

## FAnimationEditor::UnregisterTabSpawners

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 83 · prototype

```
void FAnimationEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002120)

<a id="sym-1002183"></a>

## FAnimationEditor::GetToolkitFName

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 84 · prototype

```
FName FAnimationEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002122)

<a id="sym-1002184"></a>

## FAnimationEditor::GetBaseToolkitName

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 85 · prototype

```
FText FAnimationEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002123)

<a id="sym-1002185"></a>

## FAnimationEditor::GetWorldCentricTabPrefix

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 86 · prototype

```
FString FAnimationEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002124)

<a id="sym-1002186"></a>

## FAnimationEditor::GetWorldCentricTabColorScale

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 87 · prototype

```
FLinearColor FAnimationEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002125)

<a id="sym-1002187"></a>

## FAnimationEditor::InitToolMenuContext

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 88 · prototype

```
void FAnimationEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002126)

<a id="sym-1002188"></a>

## FAnimationEditor::Tick

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 91 · prototype

```
void FAnimationEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002127)

Комментарий исходника

```
FTickableEditorObject Interface
```

<a id="sym-1002189"></a>

## FAnimationEditor::GetStatId

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 92 · prototype

```
TStatId FAnimationEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002128)

<a id="sym-1002190"></a>

## FAnimationEditor::GetTickableTickType

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 93 · function

```
ETickableTickType FAnimationEditor::GetTickableTickType() const
```

AST · строки 93–93

```
93 Возвращает ETickableTickType::Always
```

<a id="sym-1002191"></a>

## FAnimationEditor::GetDocumentationLink

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 96 · function

```
FString FAnimationEditor::GetDocumentationLink() const
```

AST · строки 96–99

```
98 Возвращает FString(TEXT("AnimatingObjects/SkeletalMeshAnimation/Persona/Modes/Animation"))
```

<a id="sym-1002192"></a>

## FAnimationEditor::AddReferencedObjects

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 102 · prototype

```
void FAnimationEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002129)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1002193"></a>

## FAnimationEditor::GetReferencerName

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 103 · function

```
FString FAnimationEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAnimationEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает TEXT("FAnimationEditor")
```

<a id="sym-1002194"></a>

## FAnimationEditor::GetSkeletonTree

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 109 · function

```
TSharedRef<class ISkeletonTree> FAnimationEditor::GetSkeletonTree() const
```

Возвращает результат SkeletonTree.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает SkeletonTree.ToSharedRef()
```

<a id="sym-1002195"></a>

## FAnimationEditor::HandleDetailsCreated

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 111 · prototype

```
void FAnimationEditor::HandleDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002144)

<a id="sym-1002196"></a>

## FAnimationEditor::HandleGetAsset

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 113 · prototype

```
UObject * FAnimationEditor::HandleGetAsset()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002154)

<a id="sym-1002197"></a>

## FAnimationEditor::HandleOpenNewAsset

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 115 · prototype

```
void FAnimationEditor::HandleOpenNewAsset(UObject * InNewAsset)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002153)

<a id="sym-1002198"></a>

## FAnimationEditor::HandleAnimationSequenceBrowserCreated

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 117 · prototype

```
void FAnimationEditor::HandleAnimationSequenceBrowserCreated(const TSharedRef<class IAnimationSequenceBrowser> & InSequenceBrowser)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002171)

<a id="sym-1002199"></a>

## FAnimationEditor::HandleSelectionChanged

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 119 · prototype

```
void FAnimationEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002138)

<a id="sym-1002200"></a>

## FAnimationEditor::HandleObjectSelected

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 121 · prototype

```
void FAnimationEditor::HandleObjectSelected(UObject * InObject)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002143)

<a id="sym-1002201"></a>

## FAnimationEditor::HandleObjectsSelected

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 123 · prototype

```
void FAnimationEditor::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002137)

<a id="sym-1002202"></a>

## FAnimationEditor::AddViewportOverlayWidget

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 126 · prototype

```
void FAnimationEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002141)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-1002203"></a>

## FAnimationEditor::RemoveViewportOverlayWidget

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 127 · prototype

```
void FAnimationEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002142)

<a id="sym-1002204"></a>

## FAnimationEditor::HandleSectionsChanged

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 139 · prototype

```
void FAnimationEditor::HandleSectionsChanged()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002150)

<a id="sym-1002205"></a>

## FAnimationEditor::HasValidAnimationSequence

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 141 · prototype

```
bool FAnimationEditor::HasValidAnimationSequence() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002155)

<a id="sym-1002206"></a>

## FAnimationEditor::CanSetKey

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 143 · prototype

```
bool FAnimationEditor::CanSetKey() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002156)

<a id="sym-1002207"></a>

## FAnimationEditor::OnSetKey

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 145 · prototype

```
void FAnimationEditor::OnSetKey()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002157)

<a id="sym-1002208"></a>

## FAnimationEditor::OnReimportAnimation

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 147 · prototype

```
void FAnimationEditor::OnReimportAnimation(bool bWithDialog)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002158)

<a id="sym-1002209"></a>

## FAnimationEditor::OnApplyCompression

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 149 · prototype

```
void FAnimationEditor::OnApplyCompression()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002159)

<a id="sym-1002210"></a>

## FAnimationEditor::OnExportToFBX

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 151 · prototype

```
void FAnimationEditor::OnExportToFBX(const EExportSourceOption Option)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002160)

<a id="sym-1002211"></a>

## FAnimationEditor::ExportToFBX

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 153 · prototype

```
bool FAnimationEditor::ExportToFBX(const TArray<UObject * > NewAssets,bool bRecordAnimation)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002161)

Комментарий исходника

```
Return true mean the asset was exported, false it was cancel or it fail
```

<a id="sym-1002212"></a>

## FAnimationEditor::OnAddLoopingInterpolation

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 155 · prototype

```
void FAnimationEditor::OnAddLoopingInterpolation()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002162)

<a id="sym-1002213"></a>

## FAnimationEditor::OnRemoveBoneTrack

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 156 · prototype

```
void FAnimationEditor::OnRemoveBoneTrack()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002163)

<a id="sym-1002214"></a>

## FAnimationEditor::GenerateExportAssetMenu

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 158 · prototype

```
TSharedRef<SWidget> FAnimationEditor::GenerateExportAssetMenu() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002164)

<a id="sym-1002215"></a>

## FAnimationEditor::FillExportAssetMenu

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 160 · prototype

```
void FAnimationEditor::FillExportAssetMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002165)

<a id="sym-1002216"></a>

## FAnimationEditor::CopyCurveToSoundWave

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 162 · prototype

```
void FAnimationEditor::CopyCurveToSoundWave(const FAssetData & SoundWaveAssetData) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002167)

<a id="sym-1002217"></a>

## FAnimationEditor::ConditionalRefreshEditor

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 164 · prototype

```
void FAnimationEditor::ConditionalRefreshEditor(UObject * InObject)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002168)

<a id="sym-1002218"></a>

## FAnimationEditor::HandlePostReimport

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 166 · prototype

```
void FAnimationEditor::HandlePostReimport(UObject * InObject,bool bSuccess)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002169)

<a id="sym-1002219"></a>

## FAnimationEditor::HandlePostImport

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 168 · prototype

```
void FAnimationEditor::HandlePostImport(class UFactory * InFactory,UObject * InObject)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002170)

<a id="sym-1002220"></a>

## FAnimationEditor::ExtendMenu

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 171 · prototype

```
void FAnimationEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002136)

<a id="sym-1002221"></a>

## FAnimationEditor::ExtendToolbar

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 173 · prototype

```
void FAnimationEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002133)

<a id="sym-1002222"></a>

## FAnimationEditor::BindCommands

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 175 · prototype

```
void FAnimationEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002130)

<a id="sym-1002223"></a>

## FAnimationEditor::OpenNewAnimationDocumentTab

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 177 · prototype

```
TSharedPtr<SDockTab> FAnimationEditor::OpenNewAnimationDocumentTab(UAnimationAsset * InAnimAsset)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002145)

<a id="sym-1002224"></a>

## FAnimationEditor::RecordMeshToAnimation

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 179 · prototype

```
bool FAnimationEditor::RecordMeshToAnimation(USkeletalMeshComponent * PreviewComponent,UAnimSequence * NewAsset) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002172)

<a id="sym-1002225"></a>

## FAnimationEditor::GetAnimationEditor

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 181 · prototype

```
TSharedPtr<FAnimationEditor> FAnimationEditor::GetAnimationEditor(const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002131)

<a id="sym-1002226"></a>

## FAnimationEditor::HandleOnPreviewSceneSettingsCustomized

Source/Editor/AnimationEditor/Private/AnimationEditor.h, строка 183 · prototype

```
void FAnimationEditor::HandleOnPreviewSceneSettingsCustomized(IDetailLayoutBuilder & DetailBuilder) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002132)

<a id="sym-1002227"></a>

## FAnimationEditorCommands::RegisterCommands

Source/Editor/AnimationEditor/Private/AnimationEditorCommands.cpp, строка 11 · function

```
void FAnimationEditorCommands::RegisterCommands()
```

AST · строки 11–22

```
13 Вызывает UI_COMMAND(ImportAnimation, "Import Animation", "Import new animation for the skeleton.", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(ReimportAnimation, "Reimport Animation", "Reimport current animation.", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(ReimportAnimationWithDialog, "Reimport Animation With Dialog", "Reimport current animation and show the re-import dialog.", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(ApplyCompression, "Apply Compression", "Apply compression to current animation", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(ExportToFBX_AnimData, "Animation Data", "Export current animation source data to FBX", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(ExportToFBX_PreviewMesh, "Preview Mesh", "Export current animation by playing on the current preview mesh, including retargeting, post process graph, or anything you see on the preview mesh.", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(AddLoopingInterpolation, "Add Looping Interpolation", "Add an extra first frame at the end of the animation to create interpolation when looping", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(SetKey, "Set Key", "Add Bone Transform to Additive Layer Tracks", EUserInterfaceActionType::Button, FInputChord(EKeys::S))
21 Вызывает UI_COMMAND(RemoveBoneTracks, "Remove All Bone Tracks", "Remove all bone tracks. This doesn't remove notifies or curves.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1002228"></a>

## FAnimationEditorCommands::FAnimationEditorCommands

Source/Editor/AnimationEditor/Private/AnimationEditorCommands.h, строка 18 · function

```
FAnimationEditorCommands::FAnimationEditorCommands()
```

AST · строки 18–21

```
19 Инициализирует — : TCommands<FAnimationEditorCommands>(TEXT("AnimationEditor"), NSLOCTEXT("Contexts", "AnimationEditor", "Animation Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
20 Пустое тело функции.
```

<a id="sym-1002229"></a>

## FAnimationEditorCommands::RegisterCommands

Source/Editor/AnimationEditor/Private/AnimationEditorCommands.h, строка 23 · prototype

```
void FAnimationEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002227)

<a id="sym-1002230"></a>

## FAnimationEditorMode::FAnimationEditorMode

Source/Editor/AnimationEditor/Private/AnimationEditorMode.cpp, строка 20 · function

```
FAnimationEditorMode::FAnimationEditorMode(TSharedRef<FWorkflowCentricApplication> InHostingApp,TSharedRef<ISkeletonTree> InSkeletonTree)
```

AST · строки 20–129

```
21 Инициализирует — : FApplicationMode(AnimationEditorModes::AnimationEditorMode)
23 Объявляет — FWorkflowAllowedTabSet& TabFactories = ApplicationModeTabFactories;
25 Объявляет — TSharedRef<FAnimationEditor> AnimationEditor = StaticCastSharedRef<FAnimationEditor>(InHostingApp);
27 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
28 Вызывает TabFactories.RegisterFactory(SkeletonEditorModule.CreateSkeletonTreeTabFactory(InHostingApp, InSkeletonTree))
30 Объявляет — FOnObjectsSelected OnObjectsSelected = FOnObjectsSelected::CreateSP(&AnimationEditor.Get(), &FAnimationEditor::HandleObjectsSelected);
32 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
33 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateDetailsTabFactory(InHostingApp, FOnDetailsCreated::CreateSP(&AnimationEditor.Get(), &FAnimationEditor::HandleDetailsCreated)))
35 Объявляет — FPersonaViewportArgs ViewportArgs(AnimationEditor->GetPersonaToolkit()->GetPreviewScene());
36 Записывает в ViewportArgs.bShowTimeline значение false
37 Записывает в ViewportArgs.ContextName значение TEXT("AnimationEditor.Viewport")
39 Вызывает PersonaModule.RegisterPersonaViewportTabFactories(TabFactories, InHostingApp, ViewportArgs)
41 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(InHostingApp, AnimationEditor->GetPersonaToolkit()->GetPreviewScene()))
42 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimationAssetBrowserTabFactory(InHostingApp, AnimationEditor->GetPersonaToolkit(), FOnOpenNewAsset::CreateSP(&AnimationEditor.Get(), &FAnimationEditor::HandleOpenNewAsset), FOnAnimationSequenceBrowserCreated::CreateSP(&AnimationEditor.Get(), &FAnimationEditor::HandleAnimationSequenceBrowserCreated), true))
43 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAssetDetailsTabFactory(InHostingApp, FOnGetAsset::CreateSP(&AnimationEditor.Get(), &FAnimationEditor::HandleGetAsset), FOnDetailsCreated()))
44 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateCurveViewerTabFactory(InHostingApp, InSkeletonTree->GetEditableSkeleton(), AnimationEditor->GetPersonaToolkit()->GetPreviewScene(), OnObjectsSelected))
45 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateSkeletonSlotNamesTabFactory(InHostingApp, InSkeletonTree->GetEditableSkeleton(), FOnObjectSelected::CreateSP(&AnimationEditor.Get(), &FAnimationEditor::HandleObjectSelected)))
46 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimNotifiesTabFactory(InHostingApp, InSkeletonTree->GetEditableSkeleton(), OnObjectsSelected))
47 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimMontageSectionsTabFactory(InHostingApp, AnimationEditor->GetPersonaToolkit(), AnimationEditor->OnSectionsChanged))
48 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimAssetFindReplaceTabFactory(InHostingApp, FAnimAssetFindReplaceConfig()))
49 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAttributeViewerTabFactory(InHostingApp, AnimationEditor->GetPersonaToolkit()->GetPreviewScene()))
51 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_AnimationEditor_Layout_v1.5") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.9f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.2f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetHideTabWell(false) ->AddTab(AnimationEditorTabs::SkeletonTreeTab, ETabState::OpenedTab) ->AddTab(AnimationEditorTabs::AssetDetailsTab, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.6f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->SetHideTabWell(true) ->AddTab(AnimationEditorTabs::ViewportTab, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->SetHideTabWell(true) ->AddTab(AnimationEditorTabs::DocumentTab, ETabState::ClosedTab) ->AddTab(AnimationEditorTabs::CurveEditorTab, ETabState::ClosedTab) ->AddTab(AnimationEditorTabs::FindReplaceTab, ETabState::ClosedTab) ->SetForegroundTab(AnimationEditorTabs::DocumentTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.2f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->SetHideTabWell(false) ->AddTab(AnimationEditorTabs::DetailsTab, ETabState::OpenedTab) ->AddTab(AnimationEditorTabs::AdvancedPreviewTab, ETabState::OpenedTab) ->SetForegroundTab(AnimationEditorTabs::DetailsTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->SetHideTabWell(false) ->AddTab(AnimationEditorTabs::AssetBrowserTab, ETabState::OpenedTab) ->AddTab(AnimationEditorTabs::AnimMontageSectionsTab, ETabState::ClosedTab) ->AddTab(AnimationEditorTabs::CurveNamesTab, ETabState::ClosedTab) ->AddTab(AnimationEditorTabs::SlotNamesTab, ETabState::ClosedTab) ) ) ) )
125 Вызывает PersonaModule.OnRegisterTabs().Broadcast(TabFactories, InHostingApp)
126 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
127 Вызывает PersonaModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender.Get())
128 Вызывает TabLayout->ProcessExtensions(*LayoutExtender.Get())
```

<a id="sym-1002231"></a>

## FAnimationEditorMode::RegisterTabFactories

Source/Editor/AnimationEditor/Private/AnimationEditorMode.cpp, строка 131 · function

```
void FAnimationEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 131–139

```
133 Если (TSharedPtr<FWorkflowCentricApplication> HostingApp = GetHost())
135   Объявляет — TSharedRef<FTabManager> TabManager = InTabManager.ToSharedRef();
136   Вызывает HostingApp->RegisterTabSpawners(TabManager)
137   Вызывает RegisterTabFactoriesWithAppAndManager(HostingApp.Get(), TabManager)
```

<a id="sym-1002232"></a>

## FAnimationEditorMode::FAnimationEditorMode

Source/Editor/AnimationEditor/Private/AnimationEditorMode.h, строка 15 · prototype

```
FAnimationEditorMode::FAnimationEditorMode(TSharedRef<class FWorkflowCentricApplication> InHostingApp,TSharedRef<class ISkeletonTree> InSkeletonTree)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002230)

<a id="sym-1002233"></a>

## FAnimationEditorMode::RegisterTabFactories

Source/Editor/AnimationEditor/Private/AnimationEditorMode.h, строка 18 · prototype

```
void FAnimationEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002231)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1002234"></a>

## FAnimationEditorModule::FAnimationEditorModule

Source/Editor/AnimationEditor/Private/AnimationEditorModule.cpp, строка 19 · function

```
FAnimationEditorModule::FAnimationEditorModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1002235"></a>

## FAnimationEditorModule::StartupModule

Source/Editor/AnimationEditor/Private/AnimationEditorModule.cpp, строка 24 · function

```
void FAnimationEditorModule::StartupModule()
```

AST · строки 24–28

```
26 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
27 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
```

<a id="sym-1002236"></a>

## FAnimationEditorModule::ShutdownModule

Source/Editor/AnimationEditor/Private/AnimationEditorModule.cpp, строка 31 · function

```
void FAnimationEditorModule::ShutdownModule()
```

AST · строки 31–35

```
33 Вызывает MenuExtensibilityManager.Reset()
34 Вызывает ToolBarExtensibilityManager.Reset()
```

<a id="sym-1002237"></a>

## FAnimationEditorModule::CreateAnimationEditor

Source/Editor/AnimationEditor/Private/AnimationEditorModule.cpp, строка 37 · function

```
TSharedRef<IAnimationEditor> FAnimationEditorModule::CreateAnimationEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UAnimationAsset * InAnimationAsset)
```

AST · строки 37–42

```
39 Объявляет — TSharedRef<FAnimationEditor> AnimationEditor(new FAnimationEditor());
40 Вызывает AnimationEditor->InitAnimationEditor(Mode, InitToolkitHost, InAnimationAsset)
41 Возвращает AnimationEditor
```

<a id="sym-1002238"></a>

## FAnimationEditorModule::GetAllAnimationEditorToolbarExtenders

Source/Editor/AnimationEditor/Private/AnimationEditorModule.cpp, строка 44 · function

```
TArray<FAnimationEditorToolbarExtender> & FAnimationEditorModule::GetAllAnimationEditorToolbarExtenders()
```

Границы Ctags · строки 44–44

```
44 Возвращает AnimationEditorToolbarExtenders
```

<a id="sym-1002239"></a>

## FAnimationEditorModule::GetMenuExtensibilityManager

Source/Editor/AnimationEditor/Private/AnimationEditorModule.cpp, строка 47 · function

```
TSharedPtr<FExtensibilityManager> FAnimationEditorModule::GetMenuExtensibilityManager()
```

AST · строки 47–47

```
47 Возвращает MenuExtensibilityManager
```

<a id="sym-1002240"></a>

## FAnimationEditorModule::GetToolBarExtensibilityManager

Source/Editor/AnimationEditor/Private/AnimationEditorModule.cpp, строка 48 · function

```
TSharedPtr<FExtensibilityManager> FAnimationEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 48–48

```
48 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1002241"></a>

## IMPLEMENT_MODULE

Source/Editor/AnimationEditor/Private/AnimationEditorModule.cpp, строка 57 · prototype

```
IMPLEMENT_MODULE(FAnimationEditorModule,AnimationEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1002242"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/AnimationEditor/Public/IAnimationEditor.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAnimationEditorObjectsSelected,const TArray<UObject * > &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAnimationEditorObjectsSelected,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1002243"></a>

## IAnimationEditor::SetAnimationAsset

Source/Editor/AnimationEditor/Public/IAnimationEditor.h, строка 22 · prototype

```
void IAnimationEditor::SetAnimationAsset(UAnimationAsset * AnimAsset)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1002244"></a>

## IAnimationEditor::GetAssetBrowser

Source/Editor/AnimationEditor/Public/IAnimationEditor.h, строка 25 · prototype

```
IAnimationSequenceBrowser * IAnimationEditor::GetAssetBrowser() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1002245"></a>

## IAnimationEditor::FCurveEditInfo::FCurveEditInfo

Source/Editor/AnimationEditor/Public/IAnimationEditor.h, строка 30 · function

```
IAnimationEditor::FCurveEditInfo::FCurveEditInfo(const FText & InCurveDisplayName,const FLinearColor & InCurveColor,const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex,FSimpleDelegate OnCurveModified=FSimpleDelegate ())
```

AST · строки 30–37

```
31 Инициализирует — : CurveDisplayName(InCurveDisplayName) , CurveColor(InCurveColor) , CurveName(InName) , Type(InType) , CurveIndex(InCurveIndex) , OnCurveModified(OnCurveModified)
37 Пустое тело функции.
```

<a id="sym-1002246"></a>

## IAnimationEditor::FCurveEditInfo::FCurveEditInfo

Source/Editor/AnimationEditor/Public/IAnimationEditor.h, строка 39 · function

```
IAnimationEditor::FCurveEditInfo::FCurveEditInfo(const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex)
```

AST · строки 39–43

```
40 Инициализирует — : CurveName(InName) , Type(InType) , CurveIndex(InCurveIndex)
43 Пустое тело функции.
```

<a id="sym-1002247"></a>

## IAnimationEditor::FCurveEditInfo::operator ==

Source/Editor/AnimationEditor/Public/IAnimationEditor.h, строка 45 · function

```
bool IAnimationEditor::FCurveEditInfo::operator ==(const FCurveEditInfo & InCurveEditInfo) const
```

AST · строки 45–48

```
47 Возвращает CurveName == InCurveEditInfo.CurveName && Type == InCurveEditInfo.Type && CurveIndex == InCurveEditInfo.CurveIndex
```

<a id="sym-1002248"></a>

## IAnimationEditor::EditCurves

Source/Editor/AnimationEditor/Public/IAnimationEditor.h, строка 59 · prototype

```
void IAnimationEditor::EditCurves(UAnimSequenceBase * InAnimSequence,const TArray<FCurveEditInfo> & InCurveInfo,const TSharedPtr<ITimeSliderController> & InExternalTimeSliderController)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1002249"></a>

## IAnimationEditor::StopEditingCurves

Source/Editor/AnimationEditor/Public/IAnimationEditor.h, строка 62 · prototype

```
void IAnimationEditor::StopEditingCurves(const TArray<FCurveEditInfo> & InCurveInfo)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1002250"></a>

## IAnimationEditor::OnAnimationEditorObjectsSelected

Source/Editor/AnimationEditor/Public/IAnimationEditor.h, строка 65 · prototype

```
FOnAnimationEditorObjectsSelected & IAnimationEditor::OnAnimationEditorObjectsSelected()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1002251"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/AnimationEditor/Public/IAnimationEditorModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimationEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1002252"></a>

## IAnimationEditorModule::CreateAnimationEditor

Source/Editor/AnimationEditor/Public/IAnimationEditorModule.h, строка 18 · prototype

```
TSharedRef<IAnimationEditor> IAnimationEditorModule::CreateAnimationEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,class UAnimationAsset * InAnimationAsset)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1002253"></a>

## IAnimationEditorModule::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/AnimationEditor/Public/IAnimationEditorModule.h, строка 21 · prototype

```
IAnimationEditorModule::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<FExtender>,FAnimationEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<IAnimationEditor>)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FAnimationEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<IAnimationEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1002254"></a>

## IAnimationEditorModule::GetAllAnimationEditorToolbarExtenders

Source/Editor/AnimationEditor/Public/IAnimationEditorModule.h, строка 22 · prototype

```
TArray<FAnimationEditorToolbarExtender> & IAnimationEditorModule::GetAllAnimationEditorToolbarExtenders()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1002255"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/AnimationEditorWidgets/Private/AnimationEditorWidgetsModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogSchematicGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1002256"></a>

## FAnimationEditorWidgetsModule::StartupModule

Source/Editor/AnimationEditorWidgets/Private/AnimationEditorWidgetsModule.cpp, строка 17 · function

```
void FAnimationEditorWidgetsModule::StartupModule()
```

AST · строки 17–20

```
19 Операция — (void)FSchematicGraphStyle::Get()
```

<a id="sym-1002257"></a>

## FAnimationEditorWidgetsModule::ShutdownModule

Source/Editor/AnimationEditorWidgets/Private/AnimationEditorWidgetsModule.cpp, строка 22 · function

```
void FAnimationEditorWidgetsModule::ShutdownModule()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1002258"></a>

## FSchematicGraphStyle::Get

Source/Editor/AnimationEditorWidgets/Private/AnimationEditorWidgetsModule.cpp, строка 27 · function

```
FSchematicGraphStyle & FSchematicGraphStyle::Get()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FSchematicGraphStyle Inst;
30 Возвращает Inst
```

<a id="sym-1002259"></a>

## IMPLEMENT_MODULE

Source/Editor/AnimationEditorWidgets/Private/AnimationEditorWidgetsModule.cpp, строка 33 · prototype

```
IMPLEMENT_MODULE(FAnimationEditorWidgetsModule,AnimationEditorWidgets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1002260"></a>

## FOverrideStatusDetailsDisplayManager::~FOverrideStatusDetailsDisplayManager

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsDisplayManager.cpp, строка 8 · function

```
FOverrideStatusDetailsDisplayManager::~FOverrideStatusDetailsDisplayManager()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1002261"></a>

## FOverrideStatusDetailsDisplayManager::ShouldShowCategoryMenu

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsDisplayManager.cpp, строка 12 · function

```
bool FOverrideStatusDetailsDisplayManager::ShouldShowCategoryMenu()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–15

```
14 Возвращает false
```

<a id="sym-1002262"></a>

## FOverrideStatusDetailsDisplayManager::GetDetailsViewStyleKey

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsDisplayManager.cpp, строка 17 · function

```
const FDetailsViewStyleKey & FOverrideStatusDetailsDisplayManager::GetDetailsViewStyleKey() const
```

Возвращает результат SDetailsView::GetPrimaryDetailsViewStyleKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–20

```
19 Возвращает SDetailsView::GetPrimaryDetailsViewStyleKey()
```

<a id="sym-1002263"></a>

## FOverrideStatusDetailsDisplayManager::CanConstructPropertyUpdatedWidgetBuilder

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsDisplayManager.cpp, строка 22 · function

```
bool FOverrideStatusDetailsDisplayManager::CanConstructPropertyUpdatedWidgetBuilder() const
```

AST · строки 22–25

```
24 Возвращает bIsDisplayingOverrideableObject
```

<a id="sym-1002264"></a>

## FOverrideStatusDetailsDisplayManager::ConstructPropertyUpdatedWidgetBuilder

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsDisplayManager.cpp, строка 27 · function

```
TSharedPtr<FPropertyUpdatedWidgetBuilder> FOverrideStatusDetailsDisplayManager::ConstructPropertyUpdatedWidgetBuilder(const FConstructPropertyUpdatedWidgetBuilderArgs & Args)
```

AST · строки 27–40

```
29 Объявляет — TSharedPtr<FOverrideStatusDetailsWidgetBuilder> OverridesComboButtonBuilder;
30 Если (bIsDisplayingOverrideableObject)
32   Если (Args.InvalidateCachedState.IsBound())
34     Записывает в InvalidateCachedState значение Args.InvalidateCachedState
37   Записывает в OverridesComboButtonBuilder значение ConstructOverrideWidgetBuilder( Args )
39 Возвращает OverridesComboButtonBuilder
```

<a id="sym-1002265"></a>

## FOverrideStatusDetailsDisplayManager::SetIsDisplayingOverrideableObject

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsDisplayManager.cpp, строка 42 · function

```
void FOverrideStatusDetailsDisplayManager::SetIsDisplayingOverrideableObject(bool InIsDisplayingOverrideableObject)
```

Выполняет присваивание bIsDisplayingOverrideableObject из InIsDisplayingOverrideableObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в bIsDisplayingOverrideableObject значение InIsDisplayingOverrideableObject
```

<a id="sym-1002266"></a>

## FOverrideStatusDetailsDisplayManager::GetMenuBuilder

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsDisplayManager.cpp, строка 47 · function

```
TSharedPtr<FOverrideStatusWidgetMenuBuilder> FOverrideStatusDetailsDisplayManager::GetMenuBuilder(const FOverrideStatusSubject & InSubject) const
```

AST · строки 47–51

```
49 Объявляет — const TWeakPtr<FDetailsDisplayManager> WeakManager = ConstCastWeakPtr<FDetailsDisplayManager>(AsWeak());
50 Возвращает MakeShared<FOverrideStatusWidgetMenuBuilder>(InSubject, StaticCastWeakPtr<FOverrideStatusDetailsDisplayManager>(WeakManager))
```

<a id="sym-1002267"></a>

## FOverrideStatusDetailsDisplayManager::ConstructOverrideWidgetBuilder

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsDisplayManager.cpp, строка 53 · function

```
TSharedPtr<FOverrideStatusDetailsWidgetBuilder> FOverrideStatusDetailsDisplayManager::ConstructOverrideWidgetBuilder(const FConstructPropertyUpdatedWidgetBuilderArgs & Args)
```

AST · строки 53–76

```
56 Если ( bIsDisplayingOverrideableObject )
58   Объявляет — TArray<FOverrideStatusObject> Objects;
59   Если (Args.Objects)
61     Перебор — for(const TWeakObjectPtr<UObject>& ObjectPtr : *Args.Objects)
63       Если (ObjectPtr.IsValid())
65         Вызывает Objects.Add(ObjectPtr.Get() /* todo Keys */)
69   Если ( !Objects.IsEmpty() )
71     Возвращает MakeShared<FOverrideStatusDetailsWidgetBuilder>(SharedThis(this), Objects, Args.PropertyPath, Args.Category)
75 Возвращает nullptr
```

<a id="sym-1002268"></a>

## FOverrideStatusDetailsDisplayManager::OnObjectPropertyChanged

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsDisplayManager.cpp, строка 78 · function

```
void FOverrideStatusDetailsDisplayManager::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 78–89

```
80 Если (!ObjectBeingModified || !bIsDisplayingOverrideableObject || !PropertyChangedEvent.Property || !InvalidateCachedState.IsBound())
85   Завершает вызов без значения
88 Вызывает InvalidateCachedState.Execute()
```

<a id="sym-1002269"></a>

## FOverrideStatusDetailsViewObjectFilter::FOverrideStatusDetailsViewObjectFilter

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 9 · function

```
FOverrideStatusDetailsViewObjectFilter::FOverrideStatusDetailsViewObjectFilter()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1002270"></a>

## FOverrideStatusDetailsViewObjectFilter::InitializeDisplayManager

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 13 · function

```
void FOverrideStatusDetailsViewObjectFilter::InitializeDisplayManager()
```

AST · строки 13–19

```
15 Записывает в OverrideStatusDisplayManager значение MakeShared<FOverrideStatusDetailsDisplayManager>()
16 Записывает в DisplayManager значение OverrideStatusDisplayManager
18 Вызывает CanMergeObjectDelegate.BindStatic(&FOverrideStatusDetailsViewObjectFilter::MergeObjectByClass)
```

<a id="sym-1002271"></a>

## FOverrideStatusDetailsViewObjectFilter::FilterObjects

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 21 · function

```
TArray<FDetailsViewObjectRoot> FOverrideStatusDetailsViewObjectFilter::FilterObjects(const TArray<UObject * > & SourceObjects)
```

AST · строки 21–75

```
24 Если (!OverrideStatusDisplayManager.IsValid() || !OnCanCreateWidget().IsBound())
26   Возвращает {}
29 Объявляет — TArray<TArray<UObject*>> ObjectSetList;
30 Объявляет — TArray<FDetailsViewObjectRoot> Roots;
31 Вызывает OverrideStatusDisplayManager->SetIsDisplayingOverrideableObject(false)
33 Перебор — for(UObject* SourceObject : SourceObjects)
35   Если (SourceObject)
37     Если (OnCanCreateWidget().Execute(FOverrideStatusSubject(SourceObject)))
39       Если (!ObjectSetList.IsEmpty() && CanMergeObjectDelegate.IsBound())
41         Объявляет — bool bMergedObjectIntoSet = false;
42         Перебор — for(TArray<UObject*>& ObjectSet : ObjectSetList)
44           Цикл — for(int32 IndexInSet = 0; IndexInSet < ObjectSet.Num(); IndexInSet++)
46             Если (CanMergeObjectDelegate.Execute(SourceObject, ObjectSet[IndexInSet]))
48               Вызывает ObjectSet.Add(SourceObject)
49               Записывает в bMergedObjectIntoSet значение true
50               Выходит из ближайшего цикла или switch — break;
55         Если (bMergedObjectIntoSet)
57           Переходит к следующей итерации — continue;
60       Вызывает ObjectSetList.Add({SourceObject})
65 Если (!ObjectSetList.IsEmpty())
67   Перебор — for(const TArray<UObject*>& ObjectSet : ObjectSetList)
69     Вызывает Roots.Emplace(ObjectSet)
71   Вызывает OverrideStatusDisplayManager->SetIsDisplayingOverrideableObject(true)
74 Возвращает Roots
```

<a id="sym-1002272"></a>

## FOverrideStatusDetailsViewObjectFilter::GetMenuBuilder

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 77 · function

```
TSharedPtr<FOverrideStatusWidgetMenuBuilder> FOverrideStatusDetailsViewObjectFilter::GetMenuBuilder(const FOverrideStatusSubject & InSubject) const
```

Возвращает результат OverrideStatusDisplayManager->GetMenuBuilder с аргументами InSubject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает OverrideStatusDisplayManager->GetMenuBuilder(InSubject)
```

<a id="sym-1002273"></a>

## FOverrideStatusDetailsViewObjectFilter::OnCanCreateWidget

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 82 · function

```
FOverrideStatus_CanCreateWidget & FOverrideStatusDetailsViewObjectFilter::OnCanCreateWidget()
```

Возвращает результат OverrideStatusDisplayManager->OnCanCreateWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает OverrideStatusDisplayManager->OnCanCreateWidget()
```

<a id="sym-1002274"></a>

## FOverrideStatusDetailsViewObjectFilter::OnGetStatus

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 87 · function

```
FOverrideStatus_GetStatus & FOverrideStatusDetailsViewObjectFilter::OnGetStatus()
```

Возвращает результат OverrideStatusDisplayManager->OnGetStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–90

```
89 Возвращает OverrideStatusDisplayManager->OnGetStatus()
```

<a id="sym-1002275"></a>

## FOverrideStatusDetailsViewObjectFilter::OnWidgetClicked

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 92 · function

```
FOverrideStatus_OnWidgetClicked & FOverrideStatusDetailsViewObjectFilter::OnWidgetClicked()
```

Возвращает результат OverrideStatusDisplayManager->OnWidgetClicked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–95

```
94 Возвращает OverrideStatusDisplayManager->OnWidgetClicked()
```

<a id="sym-1002276"></a>

## FOverrideStatusDetailsViewObjectFilter::OnGetMenuContent

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 97 · function

```
FOverrideStatus_OnGetMenuContent & FOverrideStatusDetailsViewObjectFilter::OnGetMenuContent()
```

Возвращает результат OverrideStatusDisplayManager->OnGetMenuContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–100

```
99 Возвращает OverrideStatusDisplayManager->OnGetMenuContent()
```

<a id="sym-1002277"></a>

## FOverrideStatusDetailsViewObjectFilter::OnAddOverride

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 102 · function

```
FOverrideStatus_AddOverride & FOverrideStatusDetailsViewObjectFilter::OnAddOverride()
```

Возвращает результат OverrideStatusDisplayManager->OnAddOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 102–105

```
104 Возвращает OverrideStatusDisplayManager->OnAddOverride()
```

<a id="sym-1002278"></a>

## FOverrideStatusDetailsViewObjectFilter::OnClearOverride

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 107 · function

```
FOverrideStatus_ClearOverride & FOverrideStatusDetailsViewObjectFilter::OnClearOverride()
```

Возвращает результат OverrideStatusDisplayManager->OnClearOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 107–110

```
109 Возвращает OverrideStatusDisplayManager->OnClearOverride()
```

<a id="sym-1002279"></a>

## FOverrideStatusDetailsViewObjectFilter::OnResetToDefault

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 112 · function

```
FOverrideStatus_ResetToDefault & FOverrideStatusDetailsViewObjectFilter::OnResetToDefault()
```

Возвращает результат OverrideStatusDisplayManager->OnResetToDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–115

```
114 Возвращает OverrideStatusDisplayManager->OnResetToDefault()
```

<a id="sym-1002280"></a>

## FOverrideStatusDetailsViewObjectFilter::OnValueDiffersFromDefault

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 117 · function

```
FOverrideStatus_ValueDiffersFromDefault & FOverrideStatusDetailsViewObjectFilter::OnValueDiffersFromDefault()
```

Возвращает результат OverrideStatusDisplayManager->OnValueDiffersFromDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 117–120

```
119 Возвращает OverrideStatusDisplayManager->OnValueDiffersFromDefault()
```

<a id="sym-1002281"></a>

## FOverrideStatusDetailsViewObjectFilter::MergeObjectByClass

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsObjectFilter.cpp, строка 122 · function

```
bool FOverrideStatusDetailsViewObjectFilter::MergeObjectByClass(const UObject * InObjectA,const UObject * InObjectB)
```

AST · строки 122–137

```
124 Если (InObjectA && InObjectB)
126   Объявляет — const UClass* ClassA = InObjectA->GetClass();
127   Объявляет — const UClass* ClassB = InObjectB->GetClass();
128   Если (ClassA && ClassB)
130     Если (ClassA->IsChildOf(ClassB) || ClassB->IsChildOf(ClassA))
132       Возвращает true
136 Возвращает false
```

<a id="sym-1002282"></a>

## FOverrideStatusDetailsWidgetBuilder::FOverrideStatusDetailsWidgetBuilder

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 18 · function

```
FOverrideStatusDetailsWidgetBuilder::FOverrideStatusDetailsWidgetBuilder(const TSharedRef<FOverrideStatusDetailsDisplayManager> & InDetailsDisplayManager,const TArray<FOverrideStatusObject> & InObjects,const TSharedPtr<const FPropertyPath> & InPropertyPath,const FName & InCategory)
```

AST · строки 18–27

```
23 Инициализирует — : FPropertyUpdatedWidgetBuilder() , DisplayManager(InDetailsDisplayManager) , Subject(InObjects, InPropertyPath, InCategory)
26 Пустое тело функции.
```

<a id="sym-1002283"></a>

## FOverrideStatusDetailsWidgetBuilder::GenerateWidget

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 29 · function

```
TSharedPtr<SWidget> FOverrideStatusDetailsWidgetBuilder::GenerateWidget()
```

AST · строки 29–122

```
31 Объявляет — TSharedPtr<SWidget> StatusWidgets;
33 Если (Subject.IsValid())
35   Если (OnCanCreateWidget().IsBound())
37     Если (!OnCanCreateWidget().Execute(Subject))
39       Возвращает SNullWidget::NullWidget
43   Объявляет — TSharedPtr<SBox> Box;
44   Объявляет — TSharedPtr<SOverrideStatusWidget> Button;
46   Объявляет — auto GetStatusLambda = [this]() -> EOverrideWidgetStatus::Type { if(OnGetStatus().IsBound()) { if(Subject.IsValid()) { return OnGetStatus().Execute(Subject); } } return EOverrideWidgetStatus::Undetermined; };
58   Вызывает SAssignNew(Button, SOverrideStatusWidget) .IsHovered(this->IsRowHoveredAttr) .Status_Lambda([GetStatusLambda]() -> EOverrideWidgetStatus::Type { return GetStatusLambda(); }) .OnClicked_Lambda([this, GetStatusLambda]() -> FReply { if(OnWidgetClicked().IsBound()) { if(Subject.IsValid()) { return OnWidgetClicked().Execute(Subject, GetStatusLambda()); } } else if(Subject.Num() == 1 && Subject.HasPropertyPath() && OnAddOverride().IsBound() && OnClearOverride().IsBound()) { if(Subject.IsValid()) { if(GetStatusLambda() == EOverrideWidgetStatus::ChangedHere) { return OnClearOverride().Execute(Subject); } if(GetStatusLambda() == EOverrideWidgetStatus::None) { return OnAddOverride().Execute(Subject); } return FReply::Unhandled(); } } return FReply::Unhandled(); }) .MenuContent_Lambda([this, GetStatusLambda]() -> TSharedRef<SWidget> { if(Subject.IsValid()) { if(OnGetMenuContent().IsBound()) { return OnGetMenuContent().Execute(Subject, GetStatusLambda()); } // alternatively rely on the default menu builder if(const TSharedPtr<FOverrideStatusWidgetMenuBuilder> MenuBuilder = DisplayManager->GetMenuBuilder(Subject)) { if(const TSharedPtr<SWidget> MenuWidget = MenuBuilder->GenerateWidget()) { return MenuWidget.ToSharedRef(); } } } return SNullWidget::NullWidget; })
111   Вызывает SAssignNew(Box, SBox) .WidthOverride(20.0f) .HeightOverride(20.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center)
116   Вызывает Box->SetContent(Button.ToSharedRef())
118   Записывает в StatusWidgets значение Box
121 Возвращает StatusWidgets
```

<a id="sym-1002284"></a>

## FOverrideStatusDetailsWidgetBuilder::GenerateWidget::__anon6f215f5a0102

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 47 · function

```
EOverrideWidgetStatus::Type FOverrideStatusDetailsWidgetBuilder::GenerateWidget::__anon6f215f5a0102()
```

Лямбда AST · строки 47–56

```
46 Захват лямбды — [this]
48 Если (OnGetStatus().IsBound())
50   Если (Subject.IsValid())
52     Возвращает OnGetStatus().Execute(Subject)
55 Возвращает EOverrideWidgetStatus::Undetermined
```

<a id="sym-1002285"></a>

## FOverrideStatusDetailsWidgetBuilder::GenerateWidget::__anon6f215f5a0202

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 61 · function

```
EOverrideWidgetStatus::Type FOverrideStatusDetailsWidgetBuilder::GenerateWidget::__anon6f215f5a0202()
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [GetStatusLambda]
62 Возвращает GetStatusLambda()
```

<a id="sym-1002286"></a>

## FOverrideStatusDetailsWidgetBuilder::GenerateWidget::__anon6f215f5a0302

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 65 · function

```
FReply FOverrideStatusDetailsWidgetBuilder::GenerateWidget::__anon6f215f5a0302()
```

Лямбда AST · строки 65–89

```
64 Захват лямбды — [this, GetStatusLambda]
66 Если (OnWidgetClicked().IsBound())
68   Если (Subject.IsValid())
70     Возвращает OnWidgetClicked().Execute(Subject, GetStatusLambda())
73 Иначе
73   Если (Subject.Num() == 1 && Subject.HasPropertyPath() && OnAddOverride().IsBound() && OnClearOverride().IsBound())
75     Если (Subject.IsValid())
77       Если (GetStatusLambda() == EOverrideWidgetStatus::ChangedHere)
79         Возвращает OnClearOverride().Execute(Subject)
81       Если (GetStatusLambda() == EOverrideWidgetStatus::None)
83         Возвращает OnAddOverride().Execute(Subject)
85       Возвращает FReply::Unhandled()
88 Возвращает FReply::Unhandled()
```

<a id="sym-1002287"></a>

## FOverrideStatusDetailsWidgetBuilder::GenerateWidget::__anon6f215f5a0402

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 91 · function

```
TSharedRef<SWidget> FOverrideStatusDetailsWidgetBuilder::GenerateWidget::__anon6f215f5a0402()
```

Лямбда AST · строки 91–109

```
90 Захват лямбды — [this, GetStatusLambda]
92 Если (Subject.IsValid())
94   Если (OnGetMenuContent().IsBound())
96     Возвращает OnGetMenuContent().Execute(Subject, GetStatusLambda())
100   Если (const TSharedPtr<FOverrideStatusWidgetMenuBuilder> MenuBuilder = DisplayManager->GetMenuBuilder(Subject))
102     Если (const TSharedPtr<SWidget> MenuWidget = MenuBuilder->GenerateWidget())
104       Возвращает MenuWidget.ToSharedRef()
108 Возвращает SNullWidget::NullWidget
```

<a id="sym-1002288"></a>

## FOverrideStatusDetailsWidgetBuilder::~FOverrideStatusDetailsWidgetBuilder

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 124 · function

```
FOverrideStatusDetailsWidgetBuilder::~FOverrideStatusDetailsWidgetBuilder()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-1002289"></a>

## FOverrideStatusDetailsWidgetBuilder::OnCanCreateWidget

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 128 · function

```
FOverrideStatus_CanCreateWidget & FOverrideStatusDetailsWidgetBuilder::OnCanCreateWidget()
```

Возвращает результат DisplayManager->OnCanCreateWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 128–131

```
130 Возвращает DisplayManager->OnCanCreateWidget()
```

<a id="sym-1002290"></a>

## FOverrideStatusDetailsWidgetBuilder::OnGetStatus

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 133 · function

```
FOverrideStatus_GetStatus & FOverrideStatusDetailsWidgetBuilder::OnGetStatus()
```

Возвращает результат DisplayManager->OnGetStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 133–136

```
135 Возвращает DisplayManager->OnGetStatus()
```

<a id="sym-1002291"></a>

## FOverrideStatusDetailsWidgetBuilder::OnWidgetClicked

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 138 · function

```
FOverrideStatus_OnWidgetClicked & FOverrideStatusDetailsWidgetBuilder::OnWidgetClicked()
```

Возвращает результат DisplayManager->OnWidgetClicked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–141

```
140 Возвращает DisplayManager->OnWidgetClicked()
```

<a id="sym-1002292"></a>

## FOverrideStatusDetailsWidgetBuilder::OnGetMenuContent

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 143 · function

```
FOverrideStatus_OnGetMenuContent & FOverrideStatusDetailsWidgetBuilder::OnGetMenuContent()
```

Возвращает результат DisplayManager->OnGetMenuContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143–146

```
145 Возвращает DisplayManager->OnGetMenuContent()
```

<a id="sym-1002293"></a>

## FOverrideStatusDetailsWidgetBuilder::OnAddOverride

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 148 · function

```
FOverrideStatus_AddOverride & FOverrideStatusDetailsWidgetBuilder::OnAddOverride()
```

Возвращает результат DisplayManager->OnAddOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–151

```
150 Возвращает DisplayManager->OnAddOverride()
```

<a id="sym-1002294"></a>

## FOverrideStatusDetailsWidgetBuilder::OnClearOverride

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 153 · function

```
FOverrideStatus_ClearOverride & FOverrideStatusDetailsWidgetBuilder::OnClearOverride()
```

Возвращает результат DisplayManager->OnClearOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 153–156

```
155 Возвращает DisplayManager->OnClearOverride()
```

<a id="sym-1002295"></a>

## FOverrideStatusDetailsWidgetBuilder::OnResetToDefault

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 158 · function

```
FOverrideStatus_ResetToDefault & FOverrideStatusDetailsWidgetBuilder::OnResetToDefault()
```

Возвращает результат DisplayManager->OnResetToDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 158–161

```
160 Возвращает DisplayManager->OnResetToDefault()
```

<a id="sym-1002296"></a>

## FOverrideStatusDetailsWidgetBuilder::OnValueDiffersFromDefault

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusDetailsWidgetBuilder.cpp, строка 163 · function

```
FOverrideStatus_ValueDiffersFromDefault & FOverrideStatusDetailsWidgetBuilder::OnValueDiffersFromDefault()
```

Возвращает результат DisplayManager->OnValueDiffersFromDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163–166

```
165 Возвращает DisplayManager->OnValueDiffersFromDefault()
```

<a id="sym-1002297"></a>

## FOverrideStatusObject::FOverrideStatusObject

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 9 · function

```
FOverrideStatusObject::FOverrideStatusObject()
```

AST · строки 9–12

```
10 Инициализирует — : Key(NAME_None)
11 Пустое тело функции.
```

<a id="sym-1002298"></a>

## FOverrideStatusObject::FOverrideStatusObject

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 14 · function

```
FOverrideStatusObject::FOverrideStatusObject(const UObject * InObject,const FName & InKey)
```

AST · строки 14–18

```
15 Инициализирует — : WeakObjectPtr(TWeakObjectPtr<const UObject>(InObject)) , Key(InKey)
17 Пустое тело функции.
```

<a id="sym-1002299"></a>

## FOverrideStatusObject::GetFName

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 20 · function

```
FName FOverrideStatusObject::GetFName() const
```

AST · строки 20–27

```
22 Если (const UObject* Object = GetObject())
24   Возвращает Object->GetFName()
26 Возвращает NAME_None
```

<a id="sym-1002300"></a>

## FOverrideStatusObject::IsValid

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 29 · function

```
bool FOverrideStatusObject::IsValid() const
```

AST · строки 29–32

```
31 Возвращает GetObject() != nullptr
```

<a id="sym-1002301"></a>

## FOverrideStatusObject::GetObject

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 34 · function

```
const UObject * FOverrideStatusObject::GetObject() const
```

AST · строки 34–41

```
36 Если (WeakObjectPtr.IsValid())
38   Возвращает WeakObjectPtr.Get()
40 Возвращает nullptr
```

<a id="sym-1002302"></a>

## FOverrideStatusObject::GetKey

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 43 · function

```
const FName & FOverrideStatusObject::GetKey() const
```

Границы Ctags · строки 43–46

```
45 Возвращает Key
```

<a id="sym-1002303"></a>

## FOverrideStatusObject::operator ==

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 48 · function

```
bool FOverrideStatusObject::operator ==(const FOverrideStatusObject & InOther) const
```

AST · строки 48–51

```
50 Возвращает (GetObject() == InOther.GetObject()) && (GetKey() == InOther.GetKey())
```

<a id="sym-1002304"></a>

## FOverrideStatusSubject::FOverrideStatusSubject

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 53 · function

```
FOverrideStatusSubject::FOverrideStatusSubject(const TArray<FOverrideStatusObject> & InObjects,const TSharedPtr<const FPropertyPath> & InPropertyPath,const FName & InCategory)
```

AST · строки 53–59

```
55 Инициализирует — : Objects(InObjects) , PropertyPath(InPropertyPath) , Category(InCategory)
58 Пустое тело функции.
```

<a id="sym-1002305"></a>

## FOverrideStatusSubject::FOverrideStatusSubject

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 61 · function

```
FOverrideStatusSubject::FOverrideStatusSubject(const FOverrideStatusObject & InObject,const TSharedPtr<const FPropertyPath> & InPropertyPath,const FName & InCategory)
```

AST · строки 61–67

```
63 Инициализирует — : Objects({InObject}) , PropertyPath(InPropertyPath) , Category(InCategory)
66 Пустое тело функции.
```

<a id="sym-1002306"></a>

## FOverrideStatusSubject::FOverrideStatusSubject

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 69 · function

```
FOverrideStatusSubject::FOverrideStatusSubject(const UObject * InObject,const TSharedPtr<const FPropertyPath> & InPropertyPath,const FName & InCategory,const FName & InKey)
```

AST · строки 69–75

```
71 Инициализирует — : Objects({FOverrideStatusObject(InObject, InKey)}) , PropertyPath(InPropertyPath) , Category(InCategory)
74 Пустое тело функции.
```

<a id="sym-1002307"></a>

## FOverrideStatusSubject::IsValid

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 77 · function

```
bool FOverrideStatusSubject::IsValid() const
```

AST · строки 77–87

```
79 Перебор — for(const FOverrideStatusObject& Object : Objects)
81   Если (!Object.IsValid())
83     Возвращает false
86 Возвращает !Objects.IsEmpty()
```

<a id="sym-1002308"></a>

## FOverrideStatusSubject::Num

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 89 · function

```
int32 FOverrideStatusSubject::Num() const
```

Возвращает результат Objects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Objects.Num()
```

<a id="sym-1002309"></a>

## FOverrideStatusSubject::operator []

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 94 · function

```
const FOverrideStatusObject & FOverrideStatusSubject::operator [](int32 InIndex) const
```

Возвращает результат индексирования Objects значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Objects.

Границы Ctags · строки 94–97

```
96 Возвращает Objects[InIndex]
```

<a id="sym-1002310"></a>

## FOverrideStatusSubject::HasPropertyPath

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 99 · function

```
bool FOverrideStatusSubject::HasPropertyPath() const
```

Возвращает результат PropertyPath.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает PropertyPath.IsValid()
```

<a id="sym-1002311"></a>

## FOverrideStatusSubject::GetPropertyPath

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 104 · function

```
const TSharedPtr<const FPropertyPath> & FOverrideStatusSubject::GetPropertyPath() const
```

Границы Ctags · строки 104–107

```
106 Возвращает PropertyPath
```

<a id="sym-1002312"></a>

## FOverrideStatusSubject::GetPropertyPathString

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 109 · function

```
const FString & FOverrideStatusSubject::GetPropertyPathString(const TCHAR * Separator) const
```

Границы Ctags · строки 109–128

```
111 Если (!PropertyPath.IsValid())
113   Объявляет — static const FString EmptyString;
114   Возвращает EmptyString
117 Если (LastSeparator.IsSet() && LastPropertyPathString.IsSet())
119   Если (LastSeparator->Equals(Separator))
121     Возвращает LastPropertyPathString.GetValue()
125 Записывает в LastSeparator значение FString(Separator)
126 Записывает в LastPropertyPathString значение PropertyPath->ToString(Separator)
127 Возвращает LastPropertyPathString.GetValue()
```

<a id="sym-1002313"></a>

## FOverrideStatusSubject::HasCategory

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 130 · function

```
bool FOverrideStatusSubject::HasCategory() const
```

AST · строки 130–133

```
132 Возвращает !Category.IsNone()
```

<a id="sym-1002314"></a>

## FOverrideStatusSubject::GetCategory

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 135 · function

```
const FName & FOverrideStatusSubject::GetCategory() const
```

Границы Ctags · строки 135–138

```
137 Возвращает Category
```

<a id="sym-1002315"></a>

## FOverrideStatusSubject::Contains

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 140 · function

```
bool FOverrideStatusSubject::Contains(const FOverrideStatusObject & InObject) const
```

AST · строки 140–150

```
142 Перебор — for(const FOverrideStatusObject& Object : Objects)
144   Если (Object == InObject)
146     Возвращает true
149 Возвращает false
```

<a id="sym-1002316"></a>

## FOverrideStatusSubject::Find

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusSubject.cpp, строка 152 · function

```
int32 FOverrideStatusSubject::Find(const FOverrideStatusObject & InObject) const
```

AST · строки 152–163

```
154 Цикл — for(int32 Index = 0; Index < Objects.Num(); Index++)
156   Объявляет — const FOverrideStatusObject& Object = Objects[Index];
157   Если (Object == InObject)
159     Возвращает Index
162 Возвращает INDEX_NONE
```

<a id="sym-1002317"></a>

## FOverrideStatusWidgetMenuBuilder::FOverrideStatusWidgetMenuBuilder

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 12 · function

```
FOverrideStatusWidgetMenuBuilder::FOverrideStatusWidgetMenuBuilder(const FOverrideStatusSubject & InSubject,const TWeakPtr<FOverrideStatusDetailsDisplayManager> & InDisplayManager)
```

AST · строки 12–41

```
13 Инициализирует — : FToolElementRegistrationArgs("FOverrideStatusWidgetMenuBuilder") , Subject(InSubject)
16 Если (InDisplayManager.IsValid())
18   Объявляет — TSharedPtr<FOverrideStatusDetailsDisplayManager> Manager = InDisplayManager.Pin();
19   Объявляет — FOverrideStatus_GetStatus GetStatusDelegate = Manager->OnGetStatus();
20   Вызывает StatusAttribute.BindLambda([GetStatusDelegate, this]() -> EOverrideWidgetStatus::Type { if(GetStatusDelegate.IsBound()) { if(Subject.IsValid()) { return GetStatusDelegate.Execute(Subject); } } return EOverrideWidgetStatus::Undetermined; })
32   Записывает в AddOverrideDelegate значение Manager->OnAddOverride()
33   Записывает в ClearOverrideDelegate значение Manager->OnClearOverride()
34   Записывает в ResetToDefaultDelegate значение Manager->OnResetToDefault()
35   Записывает в ValueDiffersFromDefaultDelegate значение Manager->OnValueDiffersFromDefault()
37 Иначе
39   Записывает в StatusAttribute значение EOverrideWidgetStatus::Undetermined
```

<a id="sym-1002318"></a>

## FOverrideStatusWidgetMenuBuilder::FOverrideStatusWidgetMenuBuilder::__anonf3e066e90102

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 21 · function

```
EOverrideWidgetStatus::Type FOverrideStatusWidgetMenuBuilder::FOverrideStatusWidgetMenuBuilder::__anonf3e066e90102()
```

Лямбда AST · строки 21–30

```
20 Захват лямбды — [GetStatusDelegate, this]
22 Если (GetStatusDelegate.IsBound())
24   Если (Subject.IsValid())
26     Возвращает GetStatusDelegate.Execute(Subject)
29 Возвращает EOverrideWidgetStatus::Undetermined
```

<a id="sym-1002319"></a>

## FOverrideStatusWidgetMenuBuilder::~FOverrideStatusWidgetMenuBuilder

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 43 · function

```
FOverrideStatusWidgetMenuBuilder::~FOverrideStatusWidgetMenuBuilder()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1002320"></a>

## FOverrideStatusWidgetMenuBuilder::GetStatus

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 47 · function

```
EOverrideWidgetStatus::Type FOverrideStatusWidgetMenuBuilder::GetStatus() const
```

Возвращает результат StatusAttribute.Get с аргументами EOverrideWidgetStatus::Undetermined. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает StatusAttribute.Get(EOverrideWidgetStatus::Undetermined)
```

<a id="sym-1002321"></a>

## FOverrideStatusWidgetMenuBuilder::AddOverride

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 52 · function

```
void FOverrideStatusWidgetMenuBuilder::AddOverride()
```

AST · строки 52–58

```
54 Если (AddOverrideDelegate.IsBound() && Subject.IsValid())
56   Операция — (void)AddOverrideDelegate.Execute(Subject)
```

<a id="sym-1002322"></a>

## FOverrideStatusWidgetMenuBuilder::CanAddOverride

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 60 · function

```
bool FOverrideStatusWidgetMenuBuilder::CanAddOverride() const
```

AST · строки 60–72

```
62 Если (!Subject.IsValid())
64   Возвращает false
66 Объявляет — static const TSet<EOverrideWidgetStatus::Type> ValidStatusList = { EOverrideWidgetStatus::None, EOverrideWidgetStatus::Undetermined, EOverrideWidgetStatus::ChangedInside, };
71 Возвращает AddOverrideDelegate.IsBound() && ValidStatusList.Contains(GetStatus())
```

<a id="sym-1002323"></a>

## FOverrideStatusWidgetMenuBuilder::OnAddOverride

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 74 · function

```
FOverrideStatus_AddOverride & FOverrideStatusWidgetMenuBuilder::OnAddOverride()
```

Границы Ctags · строки 74–77

```
76 Возвращает AddOverrideDelegate
```

<a id="sym-1002324"></a>

## FOverrideStatusWidgetMenuBuilder::ClearOverride

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 79 · function

```
void FOverrideStatusWidgetMenuBuilder::ClearOverride()
```

AST · строки 79–85

```
81 Если (ClearOverrideDelegate.IsBound() && Subject.IsValid())
83   Операция — (void)ClearOverrideDelegate.Execute(Subject)
```

<a id="sym-1002325"></a>

## FOverrideStatusWidgetMenuBuilder::CanClearOverride

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 87 · function

```
bool FOverrideStatusWidgetMenuBuilder::CanClearOverride() const
```

AST · строки 87–99

```
89 Если (!Subject.IsValid())
91   Возвращает false
93 Объявляет — static const TSet<EOverrideWidgetStatus::Type> ValidStatusList = { EOverrideWidgetStatus::ChangedHere, EOverrideWidgetStatus::ChangedInside, EOverrideWidgetStatus::Undetermined, };
98 Возвращает ClearOverrideDelegate.IsBound() && ValidStatusList.Contains(GetStatus())
```

<a id="sym-1002326"></a>

## FOverrideStatusWidgetMenuBuilder::OnClearOverride

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 101 · function

```
FOverrideStatus_ClearOverride & FOverrideStatusWidgetMenuBuilder::OnClearOverride()
```

Границы Ctags · строки 101–104

```
103 Возвращает ClearOverrideDelegate
```

<a id="sym-1002327"></a>

## FOverrideStatusWidgetMenuBuilder::ResetToDefault

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 106 · function

```
void FOverrideStatusWidgetMenuBuilder::ResetToDefault()
```

AST · строки 106–112

```
108 Если (ResetToDefaultDelegate.IsBound() && Subject.IsValid())
110   Операция — (void)ResetToDefaultDelegate.Execute(Subject)
```

<a id="sym-1002328"></a>

## FOverrideStatusWidgetMenuBuilder::CanResetToDefault

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 114 · function

```
bool FOverrideStatusWidgetMenuBuilder::CanResetToDefault() const
```

AST · строки 114–134

```
116 Если (!Subject.IsValid())
118   Возвращает false
120 Если (!ValueDiffersFromDefaultDelegate.IsBound())
122   Возвращает false
124 Если (!ValueDiffersFromDefaultDelegate.Execute(Subject))
126   Возвращает false
128 Объявляет — static const TSet<EOverrideWidgetStatus::Type> ValidStatusList = { EOverrideWidgetStatus::ChangedHere, EOverrideWidgetStatus::ChangedInside, EOverrideWidgetStatus::Undetermined, };
133 Возвращает ResetToDefaultDelegate.IsBound() && ValidStatusList.Contains(GetStatus())
```

<a id="sym-1002329"></a>

## FOverrideStatusWidgetMenuBuilder::OnResetToDefault

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 136 · function

```
FOverrideStatus_ResetToDefault & FOverrideStatusWidgetMenuBuilder::OnResetToDefault()
```

Границы Ctags · строки 136–139

```
138 Возвращает ResetToDefaultDelegate
```

<a id="sym-1002330"></a>

## FOverrideStatusWidgetMenuBuilder::OnValueDiffersFromDefault

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 141 · function

```
FOverrideStatus_ValueDiffersFromDefault & FOverrideStatusWidgetMenuBuilder::OnValueDiffersFromDefault()
```

Границы Ctags · строки 141–144

```
143 Возвращает ValueDiffersFromDefaultDelegate
```

<a id="sym-1002331"></a>

## FOverrideStatusWidgetMenuBuilder::InitializeMenu

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 146 · function

```
void FOverrideStatusWidgetMenuBuilder::InitializeMenu()
```

AST · строки 146–212

```
148 Объявляет — static const FName CategoryMenuName = "CategoryMenu";
149 Объявляет — static const FName PropertyMenuName = "PropertyMenu";
150 Объявляет — static const FName Overrides = FName(TEXT("Overrides"));
151 Объявляет — const FName ActiveMenu = Subject.HasPropertyPath() ? PropertyMenuName : CategoryMenuName;
153 Записывает в ToolMenu значение UToolMenus::Get()-> RegisterMenu(ActiveMenu, NAME_None, EMultiBoxType::Menu, false)
158 Объявляет — FToolMenuSection& OverrideSection = ToolMenu->AddSection(Overrides);
160 Объявляет — TSharedPtr<FOverrideStatusWidgetMenuBuilder> ThisSharedPtr = SharedThis(this);
162 Вызывает OverrideSection.AddMenuEntry( TEXT("AddOverride"), LOCTEXT("AddOverride", "Add Override"), LOCTEXT("AddOverrideTooltip", "Adds an override to this property."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ThisSharedPtr] { ThisSharedPtr->AddOverride(); }), FCanExecuteAction::CreateLambda([ThisSharedPtr] { return ThisSharedPtr->CanAddOverride(); })) )
178 Вызывает OverrideSection.AddMenuEntry( TEXT("ClearOverride"), LOCTEXT("ClearOverride", "Clear Override"), LOCTEXT("ClearOverrideTooltip", "Clears the override to this property and resets the value."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ThisSharedPtr] { ThisSharedPtr->ClearOverride(); }), FCanExecuteAction::CreateLambda([ThisSharedPtr] { return ThisSharedPtr->CanClearOverride(); })) )
194 Вызывает OverrideSection.AddMenuEntry( TEXT("ResetToDefault"), LOCTEXT("ResetToDefault", "Reset to default"), LOCTEXT("ResetToDefaultTooltip", "Revert the value to its default but keeps the override."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ThisSharedPtr] { ThisSharedPtr->ResetToDefault(); }), FCanExecuteAction::CreateLambda([ThisSharedPtr] { return ThisSharedPtr->CanResetToDefault(); })) )
210 Записывает в ToolMenu->bShouldCloseWindowAfterMenuSelection значение true
211 Записывает в ToolMenu->bCloseSelfOnly значение true
```

<a id="sym-1002332"></a>

## FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90202

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 169 · function

```
FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90202
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [ThisSharedPtr]
170 Вызывает ThisSharedPtr->AddOverride()
```

<a id="sym-1002333"></a>

## FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90302

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 173 · function

```
FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90302
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [ThisSharedPtr]
174 Возвращает ThisSharedPtr->CanAddOverride()
```

<a id="sym-1002334"></a>

## FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90402

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 185 · function

```
FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90402
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [ThisSharedPtr]
186 Вызывает ThisSharedPtr->ClearOverride()
```

<a id="sym-1002335"></a>

## FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90502

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 189 · function

```
FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90502
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [ThisSharedPtr]
190 Возвращает ThisSharedPtr->CanClearOverride()
```

<a id="sym-1002336"></a>

## FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90602

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 201 · function

```
FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90602
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [ThisSharedPtr]
202 Вызывает ThisSharedPtr->ResetToDefault()
```

<a id="sym-1002337"></a>

## FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90702

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 205 · function

```
FOverrideStatusWidgetMenuBuilder::InitializeMenu::__anonf3e066e90702
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [ThisSharedPtr]
206 Возвращает ThisSharedPtr->CanResetToDefault()
```

<a id="sym-1002338"></a>

## FOverrideStatusWidgetMenuBuilder::GenerateWidget

Source/Editor/AnimationEditorWidgets/Private/Overrides/OverrideStatusWidgetMenuBuilder.cpp, строка 214 · function

```
TSharedPtr<SWidget> FOverrideStatusWidgetMenuBuilder::GenerateWidget()
```

AST · строки 214–221

```
216 Вызывает InitializeMenu()
218 Возвращает ToolMenu.IsValid() ? UToolMenus::Get()->GenerateWidget(ToolMenu.Get()) : SNullWidget::NullWidget
```

<a id="sym-1002339"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideListWidget.cpp, строка 9 · function

```
SLATE_IMPLEMENT_WIDGET(SOverrideListWidget)
```

Границы Ctags · строки 9–13

```
12 Пустое тело функции.
```

<a id="sym-1002340"></a>

## SOverrideListWidget::SOverrideListWidget

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideListWidget.cpp, строка 15 · function

```
SOverrideListWidget::SOverrideListWidget()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1002341"></a>

## SOverrideListWidget::~SOverrideListWidget

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideListWidget.cpp, строка 19 · function

```
SOverrideListWidget::~SOverrideListWidget()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1002342"></a>

## SOverrideListWidget::Construct

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideListWidget.cpp, строка 23 · function

```
void SOverrideListWidget::Construct(const FArguments & InArgs)
```

AST · строки 23–52

```
25 Записывает в SubjectsHashAttribute значение InArgs._SubjectsHash
26 Записывает в SubjectsAttribute значение InArgs._Subjects
27 Записывает в GetStatusDelegate значение InArgs._OnGetStatus
28 Записывает в ClearOverrideDelegate значение InArgs._OnClearOverride
30 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(0) [ SAssignNew(TextBlock, STextBlock) ] ] ]
51 Вызывает SetCanTick(true)
```

<a id="sym-1002343"></a>

## SOverrideListWidget::Tick

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideListWidget.cpp, строка 54 · function

```
void SOverrideListWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 54–87

```
59 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SOverrideListWidget::Tick)
61 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
63 Объявляет — const uint32 SubjectsHash = SubjectsHashAttribute.Get();
64 Если (LastHash.Get(UINT32_MAX) != SubjectsHash)
66   Записывает в LastHash значение SubjectsHash
68   Объявляет — const TArray<FOverrideStatusSubject>& Subjects = SubjectsAttribute.Get();
70   Объявляет — FText Content;
72   Перебор — for(const FOverrideStatusSubject& Subject : Subjects)
74     Если (Subject.IsValid())
76       Записывает в Content значение FText::Format( LOCTEXT("SubjectFormat", "{0}\n{1} {2}"), Content, FText::FromName(Subject[0].GetFName()), FText::FromString(Subject.GetPropertyPathString()) )
85   Вызывает TextBlock->SetText(Content)
```

<a id="sym-1002344"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 13 · function

```
SLATE_IMPLEMENT_WIDGET(SOverrideStatusWidget)
```

Границы Ctags · строки 13–17

```
16 Пустое тело функции.
```

<a id="sym-1002345"></a>

## SOverrideStatusWidget::SOverrideStatusWidget

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 19 · function

```
SOverrideStatusWidget::SOverrideStatusWidget()
```

AST · строки 19–22

```
20 Инициализирует — : WidgetStyle(nullptr)
21 Пустое тело функции.
```

<a id="sym-1002346"></a>

## SOverrideStatusWidget::~SOverrideStatusWidget

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 24 · function

```
SOverrideStatusWidget::~SOverrideStatusWidget()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1002347"></a>

## SOverrideStatusWidget::Construct

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 28 · function

```
void SOverrideStatusWidget::Construct(const FArguments & InArgs)
```

AST · строки 28–67

```
30 Записывает в StatusAttribute значение InArgs._Status
31 Записывает в OnGetMenuContent значение InArgs._MenuContent
32 Записывает в OnClicked значение InArgs._OnClicked
33 Записывает в bAlwaysUpdateOnTick значение false
34 Записывает в bTickIsPending значение false
36 Если (InArgs._IsHovered.IsBound())
38   Вызывает SetHover(InArgs._IsHovered)
41 Если (InArgs._DefaultStyle.IsSet())
43   Записывает в DefaultWidgetStyle значение InArgs._DefaultStyle.GetValue()
45 Иначе
47   Если (const FOverrideStatusWidgetStyle* StyleFromStatus = GetStyleFromStatus(EOverrideWidgetStatus::Undetermined))
49     Записывает в DefaultWidgetStyle значение *StyleFromStatus
53 Записывает в WidgetStyle значение nullptr
54 Записывает в OnGetStyle значение InArgs._Style
55 Записывает в OnGetTooltip значение InArgs._Tooltip
57 Если (!OnGetStyle.IsBound())
59   Вызывает OnGetStyle.BindStatic(&SOverrideStatusWidget::GetStyleFromStatus_Fallback)
60   Записывает в bAlwaysUpdateOnTick значение StatusAttribute.IsBound()
63 Операция — ChildSlot [ SAssignNew(Image, SImage) ]
```

<a id="sym-1002348"></a>

## SOverrideStatusWidget::OnMouseButtonUp

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 69 · function

```
FReply SOverrideStatusWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FReply::Handled()
```

<a id="sym-1002349"></a>

## SOverrideStatusWidget::OnMouseEnter

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 74 · function

```
void SOverrideStatusWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 74–82

```
76 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
77 Если (!GetHoveredAttribute().IsBound())
79   Вызывает SetHover(true)
81 Вызывает QueueRepaint()
```

<a id="sym-1002350"></a>

## SOverrideStatusWidget::OnMouseLeave

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 84 · function

```
void SOverrideStatusWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 84–92

```
86 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
87 Если (!GetHoveredAttribute().IsBound())
89   Вызывает SetHover(false)
91 Вызывает QueueRepaint()
```

<a id="sym-1002351"></a>

## SOverrideStatusWidget::QueueRepaint

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 94 · function

```
void SOverrideStatusWidget::QueueRepaint()
```

AST · строки 94–99

```
96 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
97 Вызывает SetCanTick(true)
98 Записывает в bTickIsPending значение true
```

<a id="sym-1002352"></a>

## SOverrideStatusWidget::OnMouseButtonDown

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 101 · function

```
FReply SOverrideStatusWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 101–108

```
103 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
105   Возвращает FReply::Unhandled()
107 Возвращает HandleClick()
```

<a id="sym-1002353"></a>

## SOverrideStatusWidget::HandleClick

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 110 · function

```
FReply SOverrideStatusWidget::HandleClick()
```

AST · строки 110–137

```
113 Если (OnClicked.IsBound())
115   Объявляет — const FReply ReplyFromDelegate = OnClicked.Execute();
116   Если (ReplyFromDelegate.IsEventHandled())
118     Возвращает ReplyFromDelegate
121 Если (OnGetMenuContent.IsBound())
123   Объявляет — const TSharedRef<SWidget> Content = OnGetMenuContent.Execute();
124   Если (Content != SNullWidget::NullWidget)
126     Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), Content, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup))
132     Возвращает FReply::Handled()
136 Возвращает FReply::Unhandled()
```

<a id="sym-1002354"></a>

## SOverrideStatusWidget::GetStatus

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 139 · function

```
EOverrideWidgetStatus::Type SOverrideStatusWidget::GetStatus() const
```

Возвращает результат StatusAttribute.Get с аргументами EOverrideWidgetStatus::Undetermined. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает StatusAttribute.Get(EOverrideWidgetStatus::Undetermined)
```

<a id="sym-1002355"></a>

## SOverrideStatusWidget::SetStatus

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 144 · function

```
void SOverrideStatusWidget::SetStatus(EOverrideWidgetStatus::Type InStatus)
```

AST · строки 144–148

```
146 Записывает в StatusAttribute значение InStatus
147 Вызывает QueueRepaint()
```

<a id="sym-1002356"></a>

## SOverrideStatusWidget::GetStyleFromStatus_Fallback

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 150 · function

```
const FOverrideStatusWidgetStyle * SOverrideStatusWidget::GetStyleFromStatus_Fallback(EOverrideWidgetStatus::Type InStatus)
```

Возвращает результат GetStyleFromStatus с аргументами InStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает GetStyleFromStatus(InStatus)
```

<a id="sym-1002357"></a>

## SOverrideStatusWidget::Tick

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 155 · function

```
void SOverrideStatusWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 155–213

```
160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SOverrideStatusWidget::Tick)
162 Если (!bAlwaysUpdateOnTick)
166   Вызывает SetCanTick(false)
168 Иначе
170   Записывает в bTickIsPending значение true
173 Если (bTickIsPending)
176   Объявляет — const FOverrideStatusWidgetStyle* Style = nullptr;
177   Если (OnGetStyle.IsBound())
179     Записывает в Style значение OnGetStyle.Execute(GetStatus())
182   Объявляет — const FOverrideStatusWidgetStyle* NewWidgetStyle = Style ? Style : &DefaultWidgetStyle;
183   Если (NewWidgetStyle != WidgetStyle)
185     Записывает в WidgetStyle значение NewWidgetStyle
187     Вызывает Image->SetDesiredSizeOverride(WidgetStyle->IconSize)
188     Вызывает Image->SetToolTipText(WidgetStyle->Tooltip)
190     Вызывает bLastHovered.Reset()
193   Объявляет — const bool bIsHovered = IsHovered();
194   Если (bIsHovered != bLastHovered.Get(!bIsHovered))
196     Записывает в bLastHovered значение bIsHovered
197     Если (bIsHovered)
199       Вызывает Image->SetImage(WidgetStyle->HoveredIcon)
200       Вызывает Image->SetColorAndOpacity(WidgetStyle->HoveredColor)
202     Иначе
204       Вызывает Image->SetImage(WidgetStyle->Icon)
205       Вызывает Image->SetColorAndOpacity(WidgetStyle->Color)
209   Записывает в bTickIsPending значение false
212 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1002358"></a>

## SOverrideStatusWidget::GetStyleFromStatus

Source/Editor/AnimationEditorWidgets/Private/Overrides/SOverrideStatusWidget.cpp, строка 215 · function

```
const FOverrideStatusWidgetStyle * SOverrideStatusWidget::GetStyleFromStatus(EOverrideWidgetStatus::Type InStatus)
```

AST · строки 215–300

```
217 Объявляет — static const TMap<EOverrideWidgetStatus::Type, FOverrideStatusWidgetStyle> StyleMap = { { // No override EOverrideWidgetStatus::None, { .Icon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideNone")), .HoveredIcon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideNone.Hovered")), .Tooltip = LOCTEXT("NoOverridePropertyToolTip", "No override."), .IconSize = FVector2D(16, 16), } }, { // Undetermined EOverrideWidgetStatus::Undetermined, { .Icon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideUndetermined")), .HoveredIcon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideUndetermined")), .Tooltip = LOCTEXT("UndeterminedPropertyToolTip", "State has not yet been determined"), .IconSize = FVector2D(16, 16), }, }, { // uninitialized EOverrideWidgetStatus::Uninitialized, { .Icon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideAlert")), .HoveredIcon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideAlert.Hovered")), .Tooltip = LOCTEXT("NonConcreteUninitialized", "This property needs a value.\nYou won't be able to test or publish until you set one."), .Color = FStyleColors::Error, .IconSize = FVector2D(16, 16), } }, { // Inherited EOverrideWidgetStatus::Inherited, { .Icon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideInherited")), .HoveredIcon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideInherited.Hovered")), .Tooltip = LOCTEXT("InheritedPropertyToolTip", "This property's parent component has been overridden."), .HoveredColor = FColor::White, .IconSize = FVector2D(16, 16), } }, { // Here EOverrideWidgetStatus::ChangedHere, { .Icon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideHere")), .HoveredIcon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideHere.Hovered")), .Tooltip = LOCTEXT("HerePropertyToolTip", "This property has been overridden."), .HoveredColor = FColor::White, .IconSize = FVector2D(16, 16), } }, { // Inside EOverrideWidgetStatus::ChangedInside, { .Icon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideInside")), .HoveredIcon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideInside.Hovered")), .Tooltip = LOCTEXT("InsidePropertyToolTip", "At least one of this property's values has been overridden."), .HoveredColor = FColor::White, .IconSize = FVector2D(16, 16), } }, { // Outside EOverrideWidgetStatus::ChangedOutside, { .Icon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideInherited")), .HoveredIcon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideInherited.Hovered")), .Tooltip = LOCTEXT("OverrideInheritedToolTip", "A parent of this property has been overridden."), .HoveredColor = FColor::White, .IconSize = FVector2D(16, 16), } }, { // Mixed EOverrideWidgetStatus::Mixed, { .Icon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideMixed")), .HoveredIcon = FAppStyle::GetBrush(TEXT("DetailsView.OverrideMixed.Hovered")), .Tooltip = LOCTEXT("OverrideMixedToolTip", "The selected elements have mixed override states on this property."), .HoveredColor = FColor::White, .IconSize = FVector2D(16, 16), } } };
299 Возвращает StyleMap.Find(InStatus)
```

<a id="sym-1002359"></a>

## FSchematicGraphNodeDragDropOp::New

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 16 · function

```
TSharedRef<FSchematicGraphNodeDragDropOp> FSchematicGraphNodeDragDropOp::New(TArray<SSchematicGraphNode * > InSchematicGraphNodes,const TArray<FGuid> & InElements)
```

AST · строки 16–23

```
18 Объявляет — TSharedRef<FSchematicGraphNodeDragDropOp> Operation = MakeShared<FSchematicGraphNodeDragDropOp>();
19 Записывает в Operation->SchematicGraphNodes значение InSchematicGraphNodes
20 Записывает в Operation->Elements значение InElements
21 Вызывает Operation->Construct()
22 Возвращает Operation
```

<a id="sym-1002360"></a>

## FSchematicGraphNodeDragDropOp::~FSchematicGraphNodeDragDropOp

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 25 · function

```
FSchematicGraphNodeDragDropOp::~FSchematicGraphNodeDragDropOp()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1002361"></a>

## FSchematicGraphNodeDragDropOp::GetDefaultDecorator

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 29 · function

```
TSharedPtr<SWidget> FSchematicGraphNodeDragDropOp::GetDefaultDecorator() const
```

AST · строки 29–38

```
31 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text(FText::FromString(GetJoinedDecoratorLabels())) ]
```

<a id="sym-1002362"></a>

## FSchematicGraphNodeDragDropOp::GetNodes

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 40 · function

```
const TArray<const FSchematicGraphNode * > FSchematicGraphNodeDragDropOp::GetNodes() const
```

AST · строки 40–48

```
42 Объявляет — TArray<const FSchematicGraphNode*> Result;
43 Перебор — for(SSchematicGraphNode* Node : SchematicGraphNodes)
45   Вызывает Result.Add(Node->GetNodeData())
47 Возвращает Result
```

<a id="sym-1002363"></a>

## FSchematicGraphNodeDragDropOp::GetJoinedDecoratorLabels

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 50 · function

```
FString FSchematicGraphNodeDragDropOp::GetJoinedDecoratorLabels() const
```

AST · строки 50–61

```
52 Объявляет — TArray<FString> DecoratorLabels;
53 Перебор — for(const SSchematicGraphNode* GraphNode : SchematicGraphNodes)
55   Если (const FSchematicGraphNode* Node = GraphNode->GetNodeData())
57     Вызывает DecoratorLabels.Add(Node->GetDragDropDecoratorLabel())
60 Возвращает FString::Join(DecoratorLabels, TEXT(","))
```

<a id="sym-1002364"></a>

## SSchematicGraphNode::FArguments::FArguments

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 63 · function

```
SSchematicGraphNode::FArguments::FArguments()
```

Границы Ctags · строки 63–76

```
68 Объявляет — static const FSchematicGraphNode EmptyNodeData;
69 Записывает в _NodeData значение &EmptyNodeData
71 Записывает в _BrushGetter значение [](const FGuid&,int32) -> const FSlateBrush* { static const FSlateBrush* WhiteTexture = FAppStyle::GetBrush("WhiteTexture"); return WhiteTexture; }
```

<a id="sym-1002365"></a>

## SSchematicGraphNode::FArguments::FArguments::__anon86ade8eb0102

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 72 · function

```
const FSlateBrush * SSchematicGraphNode::FArguments::FArguments::__anon86ade8eb0102(const FGuid&,int32)
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — []
73 Объявляет — static const FSlateBrush* WhiteTexture = FAppStyle::GetBrush("WhiteTexture");
74 Возвращает WhiteTexture
```

<a id="sym-1002366"></a>

## SSchematicGraphNode::Construct

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 78 · function

```
void SSchematicGraphNode::Construct(const FArguments & InArgs)
```

AST · строки 78–108

```
80 Если (InArgs._NodeData)
82   Записывает в NodeData значение const_cast<FSchematicGraphNode*>(InArgs._NodeData)->AsShared()
84 Записывает в OnClickedDelegate значение InArgs._OnClicked
85 Записывает в OnBeginDragDelegate значение InArgs._OnBeginDrag
86 Записывает в OnEndDragDelegate значение InArgs._OnEndDrag
87 Записывает в OnDropDelegate значение InArgs._OnDrop
89 Записывает в Position значение InArgs._Position
90 Записывает в Size значение InArgs._Size
91 Записывает в Scale значение InArgs._Scale
92 Записывает в EnableAutoScale значение InArgs._EnableAutoScale
93 Записывает в LayerColors значение InArgs._LayerColors
94 Записывает в BrushGetter значение InArgs._BrushGetter
95 Записывает в OriginalSize значение Size->Get()
97 Если (InArgs._ToolTipText.IsBound() || InArgs._ToolTipText.IsSet())
99   Вызывает SetToolTipText(InArgs._ToolTipText)
102 Вызывает SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SSchematicGraphNode::GetNodeVisibility))
104 Если (const FSchematicGraphGroupNode* GroupNode = Cast<FSchematicGraphGroupNode>(GetNodeData()))
106   Записывает в ExpansionCircleFactor значение FFloatAttribute::Create(GroupNode->GetAnimationSettings(), 0.f)
```

<a id="sym-1002367"></a>

## SSchematicGraphNode::ComputeDesiredSize

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 110 · function

```
FVector2D SSchematicGraphNode::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 110–113

```
112 Возвращает OriginalSize*LayoutScaleMultiplier
```

<a id="sym-1002368"></a>

## SSchematicGraphNode::OnPaint

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 115 · function

```
int32 SSchematicGraphNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 115–343

```
117 Объявляет — const int32 NewLayerId = SNodePanel::SNode::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
119 Объявляет — const FVector2d CurSize = Size->Get() * Scale->Get();
120 Объявляет — const FVector2d SizeOffset = (CurSize-OriginalSize)*-0.5;
121 Объявляет — static const UFont* Font = GEngine->GetSmallFont();
122 Объявляет — static const FSlateFontInfo SmallFontStyle = Font->GetLegacySlateFontInfo();
123 Объявляет — const bool bIsFadedOut = IsFadedOut();
124 Объявляет — const float FadedOutFactor = bIsFadedOut ? 0.5f : 1.f;
126 Объявляет — const int32 FadedOutGroupLayerId = NewLayerId;
127 Объявляет — const int32 FadedOutNodeLayerId = NewLayerId + 100;
128 Объявляет — const int32 FocusedGroupLayerId = NewLayerId + 200;
129 Объявляет — const int32 FocusedNodeLayerId = NewLayerId + 300;
130 Объявляет — int32 NodeLayerId = bIsFadedOut ? FadedOutNodeLayerId : FocusedNodeLayerId;
131 Объявляет — int32 GroupLayerId = bIsFadedOut ? FadedOutGroupLayerId : FocusedGroupLayerId;
133 Если (const FSchematicGraphGroupNode* GroupNode = Cast<FSchematicGraphGroupNode>(GetNodeData()))
135   Если (GroupNode->GetExpansionState() > SMALL_NUMBER)
137     Вызывает ExpansionCircleFactor->Set(GroupNode == GroupNode->GetGraph()->GetLastExpandedNode() ? 1.f : 0.f)
139   Иначе
141     Вызывает ExpansionCircleFactor->Set(0.f)
144   Если (ExpansionCircleFactor.IsValid() && ExpansionCircleFactor->Get() > SMALL_NUMBER)
146     Вызывает check(ExpansionCircleFactor.IsValid())
148     Вызывает ExpansionCircleFactor->Set(1.f)
150     Объявляет — static const FSlateBrush* GroupBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Group");
151     Объявляет — const float Radius = GroupNode->GetExpansionState() * (GroupNode->GetExpansionRadius() + FMath::Max(OriginalSize.X, OriginalSize.Y) * 0.525f);
152     Объявляет — const FLinearColor Color = GroupNode->GetExpansionColor() * ExpansionCircleFactor->Get();
154     Объявляет — const FVector2d CircleSize = FVector2d::One() * Radius * 2.f;
155     Объявляет — const FVector2d CircleOffset = (CircleSize-OriginalSize)*-0.5;
157     Операция — NodeLayerId++
159     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, NodeLayerId, AllottedGeometry.ToPaintGeometry(CircleSize, FSlateLayoutTransform(CircleOffset)), GroupBrush, ESlateDrawEffect::None, Color * FadedOutFactor )
170 Если (BrushGetter)
172   Цикл — for(int32 LayerIndex = 0; LayerIndex < LayerColors.Num(); LayerIndex++)
174     Операция — NodeLayerId++
176     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, NodeLayerId, AllottedGeometry.ToPaintGeometry(CurSize, FSlateLayoutTransform(SizeOffset)), BrushGetter(GetGuid(), LayerIndex), ESlateDrawEffect::None, LayerColors[LayerIndex].IsValid() ? LayerColors[LayerIndex]->Get() : FLinearColor::White )
187 Если (NodeData && SchematicGraphPanel)
189   Если (TSharedPtr<FSchematicGraphModel> SchematicGraph = SchematicGraphPanel->GetSchematicGraphModel().Pin())
191     Объявляет — const float NodeRadius = FMath::Min(CurSize.X, CurSize.Y) * 0.5;
193     Объявляет — const TArray<TSharedPtr<FSchematicGraphTag>>& Tags = NodeData->GetTags();
194     Перебор — for(const TSharedPtr<FSchematicGraphTag>& TagPtr : Tags)
196       Объявляет — const FSchematicGraphTag* CurrentTag = TagPtr.Get();
197       Объявляет — const ESchematicGraphVisibility::Type TagVisibility = SchematicGraph->GetVisibilityForTag(CurrentTag);
198       Если (TagVisibility == ESchematicGraphVisibility::Hidden)
200         Переходит к следующей итерации — continue;
203       Объявляет — FVector2d TagSize = FVector2d::One() * NodeRadius * 1.0f;
204       Объявляет — FVector2d LabelSize = FVector2d::ZeroVector;
205       Объявляет — const FText& Label = SchematicGraph->GetLabelForTag(CurrentTag);
206       Объявляет — const FString LabelString = Label.ToString();
208       Если (!LabelString.IsEmpty())
210         Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
211         Записывает в LabelSize значение FontMeasureService->Measure(LabelString, SmallFontStyle)
212         Записывает в TagSize.X значение FMath::Max(TagSize.X, LabelSize.X + 4)
213         Записывает в TagSize.Y значение FMath::Max(TagSize.Y, LabelSize.Y + 4)
216       Объявляет — const FVector2d TagCenter = SizeOffset + CurSize * 0.5 + FVector2d(0, NodeRadius).GetRotated(CurrentTag->GetPlacementAngle());
217       Объявляет — const FVector2d TagOffset = TagCenter - TagSize * 0.5;
219       Если (const FSlateBrush* BackgroundBrush = CurrentTag->GetBackgroundBrush())
221         Операция — NodeLayerId++
223         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, NodeLayerId, AllottedGeometry.ToPaintGeometry(TagSize, FSlateLayoutTransform(TagOffset)), BackgroundBrush, ESlateDrawEffect::None, SchematicGraph->GetBackgroundColorForTag(CurrentTag) * FadedOutFactor )
233       Если (const FSlateBrush* ForegroundBrush = SchematicGraph->GetForegroundBrushForTag(CurrentTag))
235         Операция — NodeLayerId++
237         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, NodeLayerId, AllottedGeometry.ToPaintGeometry(TagSize, FSlateLayoutTransform(TagOffset)), ForegroundBrush, ESlateDrawEffect::None, SchematicGraph->GetForegroundColorForTag(CurrentTag) * FadedOutFactor )
247       Если (!LabelSize.IsNearlyZero())
249         Операция — NodeLayerId++
250         Объявляет — const FVector2d LabelOffset = TagCenter - LabelSize * 0.5;
252         Вызывает FSlateDrawElement::MakeText( OutDrawElements, NodeLayerId, AllottedGeometry.ToPaintGeometry(LabelSize, FSlateLayoutTransform(LabelOffset)), LabelString, SmallFontStyle, ESlateDrawEffect::None, SchematicGraph->GetLabelColorForTag(CurrentTag) * FadedOutFactor )
266 Объявляет — FText NodeLabel;
267 Объявляет — bool bDrawLabel = true;
268 Если (bDrawLabel)
270   Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos() - Args.GetWindowToDesktopTransform();
271   Если ((AllottedGeometry.GetAbsolutePositionAtCoordinates(FVector2d(0.5f, 0.5f)) - MouseCursorLocation).Length() > AllottedGeometry.GetAbsoluteSize().GetMax() * 0.5f + 8.f)
273     Записывает в bDrawLabel значение false
276 Если (bDrawLabel)
278   Если (const FSchematicGraphGroupNode* GroupNode = NodeData->GetGroupNode())
280     Если (GroupNode->IsExpanding() || GroupNode->IsCollapsing())
282       Записывает в bDrawLabel значение false
286 Если (bDrawLabel)
288   Записывает в NodeLabel значение NodeData->GetLabel()
289   Если (NodeLabel.IsEmpty())
291     Записывает в bDrawLabel значение false
294 Если (bDrawLabel)
296   Объявляет — const FString NodeLabelString = NodeLabel.ToString();
297   Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
298   Объявляет — FVector2d NodeLabelSize = FontMeasureService->Measure(NodeLabelString, SmallFontStyle);
300   Объявляет — const FVector2d NodeBottomCenter = AllottedGeometry.GetLocalSize() * FVector2d(0.5f, 1.f) + FVector2d(0.f, 8.f);
301   Объявляет — FVector2d NodeLabelOffset = NodeBottomCenter - NodeLabelSize * FVector2d(0.5, 0);
302   Если (SchematicGraphPanel)
304     Обновляет NodeLabelOffset операцией += с SchematicGraphPanel->GetNodeLabelOffset()
307   Объявляет — static const FVector2d LabelBackgroundPadding = FVector2d(2.f);
308   Объявляет — const FVector2d LabelBackgroundSize = NodeLabelSize + LabelBackgroundPadding * 2.f;
309   Объявляет — const FVector2d LabelBackgroundOffset = NodeLabelOffset - LabelBackgroundPadding;
310   Объявляет — static const FSlateBrush* LabelBackgroundBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Label.Background");
312   Объявляет — static const FColor LabelBackgroundColorHex = FColor::FromHex(TEXT("#0F0F0F"));
313   Объявляет — static const FLinearColor LabelBackgroundColor = FLinearColor(LabelBackgroundColorHex) * FLinearColor(1.f, 1.f, 1.f, 0.7f);
315   Операция — NodeLayerId++
316   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, NodeLayerId, AllottedGeometry.ToPaintGeometry(LabelBackgroundSize, FSlateLayoutTransform(LabelBackgroundOffset)), LabelBackgroundBrush, ESlateDrawEffect::None, LabelBackgroundColor * FadedOutFactor )
325   Операция — NodeLayerId++
326   Вызывает FSlateDrawElement::MakeText( OutDrawElements, NodeLayerId, AllottedGeometry.ToPaintGeometry(NodeLabelSize, FSlateLayoutTransform(NodeLabelOffset)), NodeLabelString, SmallFontStyle, ESlateDrawEffect::None, FLinearColor::White * FadedOutFactor )
336   Если (SchematicGraphPanel)
338     Вызывает SchematicGraphPanel->IncrementNodeLabelOffset(FVector2d(0, LabelBackgroundSize.Y))
342 Возвращает NodeLayerId
```

<a id="sym-1002369"></a>

## SSchematicGraphNode::OnMouseEnter

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 345 · function

```
void SSchematicGraphNode::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 345–357

```
347 Если (!IsInteractive() || IsFadedOut())
349   Завершает вызов без значения
351 Вызывает SNode::OnMouseEnter(MyGeometry, MouseEvent)
353 Если (NodeData)
355   Вызывает NodeData->OnMouseEnter()
```

<a id="sym-1002370"></a>

## SSchematicGraphNode::OnMouseLeave

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 359 · function

```
void SSchematicGraphNode::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 359–371

```
361 Если (!IsInteractive() || IsFadedOut())
363   Завершает вызов без значения
365 Вызывает SNode::OnMouseLeave(MouseEvent)
367 Если (NodeData)
369   Вызывает NodeData->OnMouseLeave()
```

<a id="sym-1002371"></a>

## SSchematicGraphNode::OnDragOver

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 373 · function

```
FReply SSchematicGraphNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 373–387

```
375 Если (!IsInteractive() || IsFadedOut())
377   Возвращает FReply::Unhandled()
379 Вызывает SNode::OnDragOver(MyGeometry, DragDropEvent)
381 Если (NodeData)
383   Вызывает NodeData->OnDragOver()
385 Возвращает FReply::Handled()
```

<a id="sym-1002372"></a>

## SSchematicGraphNode::OnDragLeave

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 389 · function

```
void SSchematicGraphNode::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 389–401

```
391 Если (!IsInteractive() || IsFadedOut())
393   Завершает вызов без значения
395 Вызывает SNode::OnDragLeave(DragDropEvent)
397 Если (NodeData)
399   Вызывает NodeData->OnDragLeave()
```

<a id="sym-1002373"></a>

## SSchematicGraphNode::OnDrop

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 403 · function

```
FReply SSchematicGraphNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 403–430

```
405 Если (!IsInteractive() || IsFadedOut())
407   Возвращает FReply::Unhandled()
411 Объявляет — const TSharedPtr<FSchematicGraphNodeDragDropOp> SchematicDragDropOp = DragDropEvent.GetOperationAs<FSchematicGraphNodeDragDropOp>();
412 Если (SchematicDragDropOp)
414   Если (!SchematicDragDropOp->GetElements().IsEmpty())
416     Если (SchematicDragDropOp->GetElements().ContainsByPredicate([this](const FGuid& Guid) { return Guid == NodeData->GetGuid(); }))
421       Возвращает FReply::Unhandled()
426 Вызывает SNode::OnDrop(MyGeometry, DragDropEvent)
427 Вызывает OnDropDelegate.ExecuteIfBound(this, DragDropEvent)
428 Вызывает OnEndDragDelegate.ExecuteIfBound(this, DragDropEvent.GetOperation())
429 Возвращает FReply::Handled()
```

<a id="sym-1002374"></a>

## SSchematicGraphNode::OnDrop::__anon86ade8eb0202

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 417 · function

```
SSchematicGraphNode::OnDrop::__anon86ade8eb0202(const FGuid& Guid)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [this]
418 Возвращает Guid == NodeData->GetGuid()
```

<a id="sym-1002375"></a>

## SSchematicGraphNode::OnDragDetected

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 432 · function

```
FReply SSchematicGraphNode::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 432–468

```
434 Объявляет — FGuid Guid = GetGuid();
435 Если (SchematicGraphPanel)
437   Объявляет — const FReply ReplyFromPanel = SchematicGraphPanel->HandleNodeDragDetected(Guid, MyGeometry, MouseEvent);
438   Если (ReplyFromPanel.IsEventHandled())
440     Возвращает ReplyFromPanel
444 Объявляет — TArray<FGuid> DraggedElements = {Guid};
445 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && DraggedElements.Num() > 0)
447   Если (SchematicGraphPanel)
449     Если (TSharedPtr<FSchematicGraphModel> SchematicGraph = SchematicGraphPanel->GetSchematicGraphModel().Pin())
451       Если (SchematicGraph->IsDragSupportedForNode(GetGuid()))
453         Записывает в bIsBeingDragged значение true
455         Объявляет — const FVector2f AbsoluteMousePosition = MouseEvent.GetScreenSpacePosition();
456         Объявляет — const FVector2d LocalMousePosition = (AbsoluteMousePosition - MyGeometry.GetAbsolutePosition()) / MyGeometry.GetAccumulatedLayoutTransform().GetScale();
457         Записывает в OffsetDuringDrag значение -LocalMousePosition
459         Объявляет — const TSharedRef<FSchematicGraphNodeDragDropOp> DragDropOp = FSchematicGraphNodeDragDropOp::New({this}, MoveTemp(DraggedElements));
460         Вызывает OnBeginDragDelegate.ExecuteIfBound(this, DragDropOp.ToSharedPtr())
461         Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
467 Возвращает FReply::Unhandled()
```

<a id="sym-1002376"></a>

## SSchematicGraphNode::GetNodeVisibility

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 470 · function

```
EVisibility SSchematicGraphNode::GetNodeVisibility() const
```

AST · строки 470–490

```
472 Если (IsBeingDragged())
474   Возвращает EVisibility::HitTestInvisible
477 Если (SchematicGraphPanel)
479   Если (TSharedPtr<FSchematicGraphModel> SchematicGraph = SchematicGraphPanel->GetSchematicGraphModel().Pin())
481     Объявляет — ESchematicGraphVisibility::Type Vis = SchematicGraph->GetVisibilityForNode(GetGuid());
482     Если (Vis == ESchematicGraphVisibility::Hidden)
484       Возвращает EVisibility::Hidden
489 Возвращает EVisibility::Visible
```

<a id="sym-1002377"></a>

## SSchematicGraphNode::OnMouseButtonDown

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 492 · function

```
FReply SSchematicGraphNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 492–537

```
494 Вызывает SNode::OnMouseButtonDown(MyGeometry, MouseEvent)
495 Если (MouseEvent.GetPressedButtons().Contains(EKeys::LeftMouseButton))
497   Вызывает OnClickedDelegate.ExecuteIfBound(this, MouseEvent)
500 Если (MouseEvent.GetPressedButtons().Contains(EKeys::RightMouseButton))
502   Если (SchematicGraphPanel && GetNodeData())
504     Если (TSharedPtr<FSchematicGraphModel> Graph = SchematicGraphPanel->GetSchematicGraphModel().Pin())
506       Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
507       Если (Graph->GetContextMenuForNode(GetNodeData(), MenuBuilder))
509         Объявляет — TSharedPtr<SWidget> MenuContent = MenuBuilder.MakeWidget();
510         Если ( MenuContent.IsValid() )
512           Объявляет — FVector2D SummonLocation = MouseEvent.GetScreenSpacePosition();
513           Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
514           Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent.ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
521 Объявляет — const bool bFadedOut = IsFadedOut();
523 Если (NodeData)
525   Объявляет — FReply NodeReply = NodeData->OnClicked(MouseEvent);
526   Если (NodeReply.IsEventHandled())
529     Если (!bFadedOut)
531       Возвращает NodeReply.DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
533     Возвращает NodeReply
536 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-1002378"></a>

## SSchematicGraphNode::GetPosition2f

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 539 · function

```
FVector2f SSchematicGraphNode::GetPosition2f() const
```

AST · строки 539–542

```
541 Возвращает UE::Slate::CastToVector2f(Position->Get() - (OriginalSize*0.5))
```

<a id="sym-1002379"></a>

## SSchematicGraphNode::EnablePositionAnimation

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 544 · function

```
void SSchematicGraphNode::EnablePositionAnimation(bool bEnabled)
```

Передаёт управление Position->EnableInterpolation с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает Position->EnableInterpolation(bEnabled)
```

<a id="sym-1002380"></a>

## SSchematicGraphNode::GetGuid

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 549 · function

```
const FGuid SSchematicGraphNode::GetGuid() const
```

AST · строки 549–552

```
551 Возвращает GetNodeData()->GetGuid()
```

<a id="sym-1002381"></a>

## SSchematicGraphNode::IsInteractive

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 554 · function

```
bool SSchematicGraphNode::IsInteractive() const
```

AST · строки 554–561

```
556 Если (NodeData)
558   Возвращает NodeData->IsInteractive()
560 Возвращает true
```

<a id="sym-1002382"></a>

## SSchematicGraphNode::IsFadedOut

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 563 · function

```
const bool SSchematicGraphNode::IsFadedOut() const
```

AST · строки 563–573

```
565 Если (NodeData)
567   Если (const FSchematicGraphModel* Graph = NodeData->GetGraph())
569     Возвращает Graph->GetVisibilityForNode(GetNodeData()) == ESchematicGraphVisibility::FadedOut
572 Возвращает false
```

<a id="sym-1002383"></a>

## SSchematicGraphPanel::SetSchematicGraphModel

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 575 · function

```
void SSchematicGraphPanel::SetSchematicGraphModel(TWeakPtr<FSchematicGraphModel> InGraphData)
```

AST · строки 575–596

```
577 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
579   Вызывает GraphData->OnNodeAdded().RemoveAll(this)
580   Вызывает GraphData->OnNodeRemoved().RemoveAll(this)
581   Вызывает GraphData->OnLinkAdded().RemoveAll(this)
582   Вызывает GraphData->OnLinkRemoved().RemoveAll(this)
583   Вызывает GraphData->OnGraphReset().RemoveAll(this)
586 Записывает в GraphDataWeak значение InGraphData
588 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
590   Вызывает GraphData->OnNodeAdded().AddSP(this, &SSchematicGraphPanel::AddNode)
591   Вызывает GraphData->OnNodeRemoved().AddSP(this, &SSchematicGraphPanel::RemoveNode)
592   Вызывает GraphData->OnLinkAdded().AddSP(this, &SSchematicGraphPanel::AddLink)
593   Вызывает GraphData->OnLinkRemoved().AddSP(this, &SSchematicGraphPanel::RemoveLink)
594   Вызывает GraphData->OnGraphReset().AddSP(this, &SSchematicGraphPanel::RebuildPanel)
```

<a id="sym-1002384"></a>

## SSchematicGraphPanel::Construct

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 598 · function

```
void SSchematicGraphPanel::Construct(const FArguments & InArgs)
```

AST · строки 598–634

```
600 Записывает в GraphDataWeak значение InArgs._GraphDataModel
601 Записывает в bIsOverlay значение InArgs._IsOverlay
602 Записывает в PaddingLeft значение InArgs._PaddingLeft
603 Записывает в PaddingRight значение InArgs._PaddingRight
604 Записывает в PaddingTop значение InArgs._PaddingTop
605 Записывает в PaddingBottom значение InArgs._PaddingBottom
606 Записывает в PaddingInterNode значение InArgs._PaddingInterNode
607 Записывает в OnNodeClickedDelegate значение InArgs._OnNodeClicked
608 Записывает в OnBeginDragDelegate значение InArgs._OnBeginDrag
609 Записывает в OnEndDragDelegate значение InArgs._OnEndDrag
610 Записывает в OnEnterDragDelegate значение InArgs._OnEnterDrag
611 Записывает в OnLeaveDragDelegate значение InArgs._OnLeaveDrag
612 Записывает в OnDropDelegate значение InArgs._OnDrop
614 Вызывает SNodePanel::Construct()
616 Если (InArgs._Visibility.IsBound() || InArgs._Visibility.IsSet())
618   Вызывает SetVisibility(InArgs._Visibility)
620 Иначе
622   Вызывает SetVisibility(bIsOverlay ? EVisibility::SelfHitTestInvisible : EVisibility::Visible)
625 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
627   Вызывает GraphData->OnNodeAdded().AddSP(this, &SSchematicGraphPanel::AddNode)
628   Вызывает GraphData->OnNodeRemoved().AddSP(this, &SSchematicGraphPanel::RemoveNode)
629   Вызывает GraphData->OnLinkAdded().AddSP(this, &SSchematicGraphPanel::AddLink)
630   Вызывает GraphData->OnLinkRemoved().AddSP(this, &SSchematicGraphPanel::RemoveLink)
631   Вызывает GraphData->OnGraphReset().AddSP(this, &SSchematicGraphPanel::RebuildPanel)
632   Вызывает GraphData->ApplyToPanel(this)
633 Операция — ;
```

<a id="sym-1002385"></a>

## SSchematicGraphPanel::RebuildPanel

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 636 · function

```
void SSchematicGraphPanel::RebuildPanel()
```

AST · строки 636–651

```
638 Вызывает RemoveAllNodes()
640 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
642   Перебор — for (const TSharedPtr<FSchematicGraphNode>& Node : GraphData->GetNodes())
644     Вызывает AddNode(Node.Get())
646   Перебор — for (const TSharedPtr<FSchematicGraphLink>& Link : GraphData->GetLinks())
648     Вызывает AddLink(Link.Get())
```

<a id="sym-1002386"></a>

## SSchematicGraphPanel::AddNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 653 · function

```
void SSchematicGraphPanel::AddNode(const FSchematicGraphNode * InNodeToAdd)
```

AST · строки 653–706

```
655 Объявляет — TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin();
656 Если (!GraphData)
658   Завершает вызов без значения
660 Если (NodeByGuid.Contains(InNodeToAdd->GetGuid()))
662   Завершает вызов без значения
665 Объявляет — static const TEasingAttributeInterpolator<FVector2d>::FSettings Vector2DInterpolationSettings(EEasingInterpolatorType::CubicEaseOut, 0.2f);
666 Объявляет — static const TEasingAttributeInterpolator<float>::FSettings FloatInterpolationSettings(EEasingInterpolatorType::CubicEaseOut, 0.2f);
667 Объявляет — static const TEasingAttributeInterpolator<FLinearColor>::FSettings ColorInterpolationSettings(EEasingInterpolatorType::CubicEaseOut, 0.2f);
669 Объявляет — const FGuid Guid = InNodeToAdd->GetGuid();
670 Объявляет — const auto Position = FVector2dAttribute::CreateWithGetter(Vector2DInterpolationSettings, FVector2dAttribute::FGetter::CreateSP(this, &SSchematicGraphPanel::GetPositionForNode, Guid));
671 Объявляет — const auto Size = FVector2dAttribute::CreateWithGetter(Vector2DInterpolationSettings, FVector2dAttribute::FGetter::CreateSP(GraphData.Get(), &FSchematicGraphModel::GetSizeForNode, InNodeToAdd));
672 Объявляет — const auto Scale = FFloatAttribute::CreateWithGetter(FloatInterpolationSettings, FFloatAttribute::FGetter::CreateSP(this, &SSchematicGraphPanel::GetScaleForNode, Guid), 0.f);
674 Объявляет — const int32 NumLayers = GraphData ? GraphData->GetNumLayersForNode(InNodeToAdd) : InNodeToAdd->GetNumLayers();
675 Объявляет — TArray<TSharedPtr<FLinearColorAttribute>> Colors;
676 Цикл — for(int32 LayerIndex = 0; LayerIndex < NumLayers; LayerIndex++)
678   Вызывает Colors.Add(FLinearColorAttribute::CreateWithGetter(ColorInterpolationSettings, FLinearColorAttribute::FGetter::CreateSP(this, &SSchematicGraphPanel::GetColorForNode, Guid, LayerIndex)))
681 Объявляет — const TFunction<const FSlateBrush*(const FGuid&, int32)> BrushGetter = [GraphDataWeak = this->GraphDataWeak](const FGuid& InGuid, int32 InLayerIndex) -> const FSlateBrush* { if (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin()) { return GraphData->GetBrushForNode(InGuid, InLayerIndex); } return nullptr; };
690 Объявляет — const TSharedRef<SSchematicGraphNode> NewNode = SNew(SSchematicGraphNode) .Position(Position) .Size(Size) .Scale(Scale) .LayerColors(Colors) .EnableAutoScale(this, &SSchematicGraphPanel::IsAutoScaleEnabledForNode, InNodeToAdd->GetGuid()) .BrushGetter(BrushGetter) .ToolTipText(this, &SSchematicGraphPanel::GetToolTipForNode, InNodeToAdd->GetGuid()) .OnClicked(this, &SSchematicGraphPanel::OnNodeClicked) .OnBeginDrag(this, &SSchematicGraphPanel::OnBeginDragEvent) .OnEndDrag(this, &SSchematicGraphPanel::OnEndDragEvent) .OnDrop(this, &SSchematicGraphPanel::OnDropEvent) .NodeData(InNodeToAdd);
703 Вызывает SNodePanel::AddGraphNode(NewNode)
704 Записывает в NewNode->SchematicGraphPanel значение this
705 Вызывает NodeByGuid.Add(Guid, NewNode.ToSharedPtr())
```

<a id="sym-1002387"></a>

## SSchematicGraphPanel::AddNode::__anon86ade8eb0302

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 682 · function

```
const FSlateBrush * SSchematicGraphPanel::AddNode::__anon86ade8eb0302(const FGuid& InGuid, int32 InLayerIndex)
```

Лямбда AST · строки 682–688

```
681 Захват лямбды — [GraphDataWeak = this->GraphDataWeak]
683 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
685   Возвращает GraphData->GetBrushForNode(InGuid, InLayerIndex)
687 Возвращает nullptr
```

<a id="sym-1002388"></a>

## SSchematicGraphPanel::RemoveNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 708 · function

```
void SSchematicGraphPanel::RemoveNode(const FSchematicGraphNode * InNodeToRemove)
```

AST · строки 708–731

```
710 Объявляет — const FGuid GuidToRemove = InNodeToRemove->GetGuid();
711 Вызывает NodeByGuid.Remove(GuidToRemove)
713 Цикл — for (int32 Iter = Children.Num()-1; Iter >= 0; --Iter)
715   Объявляет — TSharedRef<SSchematicGraphNode> Widget = GetChild(Iter);
716   Если (Widget->GetGuid() == GuidToRemove)
718     Вызывает Children.RemoveAt(Iter)
719     Выходит из ближайшего цикла или switch — break;
722 Цикл — for (int32 Iter = 0; Iter != VisibleChildren.Num(); ++Iter)
724   Объявляет — TSharedRef<SSchematicGraphNode> Widget = StaticCastSharedRef<SSchematicGraphNode>(VisibleChildren[Iter]);
725   Если (Widget->GetGuid() == GuidToRemove)
727     Вызывает VisibleChildren.RemoveAt(Iter)
728     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1002389"></a>

## SSchematicGraphPanel::FindNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 733 · function

```
const SSchematicGraphNode * SSchematicGraphPanel::FindNode(const FGuid & InGuid) const
```

AST · строки 733–740

```
735 Если (const TSharedPtr<SSchematicGraphNode>* FoundNodePtr = NodeByGuid.Find(InGuid))
737   Возвращает FoundNodePtr->Get()
739 Возвращает nullptr
```

<a id="sym-1002390"></a>

## SSchematicGraphPanel::FindNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 742 · function

```
SSchematicGraphNode * SSchematicGraphPanel::FindNode(const FGuid & InGuid)
```

AST · строки 742–746

```
744 Объявляет — const SSchematicGraphPanel* ConstThis = this;
745 Возвращает const_cast<SSchematicGraphNode*>(ConstThis->FindNode(InGuid))
```

<a id="sym-1002391"></a>

## SSchematicGraphPanel::AddLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 748 · function

```
void SSchematicGraphPanel::AddLink(const FSchematicGraphLink * InLinkToAdd)
```

AST · строки 748–770

```
750 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
752   Объявляет — static const TEasingAttributeInterpolator<float>::FSettings FloatInterpolationSettings(EEasingInterpolatorType::CubicEaseOut, 0.1f);
753   Объявляет — static const TEasingAttributeInterpolator<float>::FSettings SlowFloatInterpolationSettings(EEasingInterpolatorType::CubicEaseOut, 0.2f);
754   Объявляет — static const TEasingAttributeInterpolator<FLinearColor>::FSettings ColorInterpolationSettings(EEasingInterpolatorType::CubicEaseOut, 0.2f);
756   Объявляет — const FGuid Guid = InLinkToAdd->GetGuid();
757   Объявляет — const auto Minimum = FFloatAttribute::CreateWithGetter(SlowFloatInterpolationSettings, FFloatAttribute::FGetter::CreateSP(GraphData.Get(), &FSchematicGraphModel::GetMinimumForLink, InLinkToAdd), 0.5f);
758   Объявляет — const auto Maximum = FFloatAttribute::CreateWithGetter(SlowFloatInterpolationSettings, FFloatAttribute::FGetter::CreateSP(GraphData.Get(), &FSchematicGraphModel::GetMaximumForLink, InLinkToAdd), 0.5f);
759   Объявляет — const auto Color = FLinearColorAttribute::CreateWithGetter(ColorInterpolationSettings, FLinearColorAttribute::FGetter::CreateSP(GraphData.Get(), &FSchematicGraphModel::GetColorForLink, InLinkToAdd));
760   Объявляет — const auto Thickness = FFloatAttribute::CreateWithGetter(FloatInterpolationSettings, FFloatAttribute::FGetter::CreateSP(GraphData.Get(), &FSchematicGraphModel::GetThicknessForLink, InLinkToAdd), 0);
762   Объявляет — FSchematicLinkWidgetInfo Info;
763   Записывает в Info.Minimum значение Minimum
764   Записывает в Info.Maximum значение Maximum
765   Записывает в Info.Color значение Color
766   Записывает в Info.Thickness значение Thickness
768   Вызывает LinkByGuid.Add(Guid, MakeShareable(new FSchematicLinkWidgetInfo(Info)))
```

<a id="sym-1002392"></a>

## SSchematicGraphPanel::RemoveLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 772 · function

```
void SSchematicGraphPanel::RemoveLink(const FSchematicGraphLink * InLinkToRemove)
```

AST · строки 772–776

```
774 Объявляет — const FGuid GuidToRemove = InLinkToRemove->GetGuid();
775 Вызывает LinkByGuid.Remove(GuidToRemove)
```

<a id="sym-1002393"></a>

## SSchematicGraphPanel::FindLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 778 · function

```
const SSchematicGraphPanel::FSchematicLinkWidgetInfo * SSchematicGraphPanel::FindLink(const FGuid & InGuid) const
```

AST · строки 778–785

```
780 Если (const TSharedPtr<FSchematicLinkWidgetInfo>* FoundLinkPtr = LinkByGuid.Find(InGuid))
782   Возвращает FoundLinkPtr->Get()
784 Возвращает nullptr
```

<a id="sym-1002394"></a>

## SSchematicGraphPanel::FindLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 787 · function

```
SSchematicGraphPanel::FSchematicLinkWidgetInfo * SSchematicGraphPanel::FindLink(const FGuid & InGuid)
```

AST · строки 787–791

```
789 Объявляет — const SSchematicGraphPanel* ConstThis = this;
790 Возвращает const_cast<FSchematicLinkWidgetInfo*>(ConstThis->FindLink(InGuid))
```

<a id="sym-1002395"></a>

## SSchematicGraphPanel::OnArrangeChildren

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 793 · function

```
void SSchematicGraphPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

Передаёт управление SNodePanel::OnArrangeChildren с аргументами AllottedGeometry, ArrangedChildren. Сам вызов записан как отдельная инструкция.

AST · строки 793–796

```
795 Вызывает SNodePanel::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1002396"></a>

## SSchematicGraphPanel::OnPaint

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 798 · function

```
int32 SSchematicGraphPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 798–1027

```
800 Объявляет — const int32 BackgroundLayer = LayerId + 1;
801 Объявляет — const int32 OutlineLayer = BackgroundLayer + 1;
802 Объявляет — const int32 LinkLayerId = OutlineLayer + 2;
803 Объявляет — const int32 NodeLayerId = LinkLayerId + 1;
804 Объявляет — int32 MaxLayerId = NodeLayerId;
806 Если (!bIsOverlay)
808   Объявляет — const FSlateBrush* DefaultBackground = FAppStyle::GetBrush(TEXT("Graph.Panel.SolidBackground"));
809   Вызывает PaintBackgroundAsLines(DefaultBackground, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
810   Операция — MaxLayerId++
813 Объявляет — TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin();
814 Если (!GraphData)
816   Возвращает MaxLayerId
819 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
820 Вызывает ArrangeChildNodes(AllottedGeometry, ArrangedChildren)
822 Вызывает NodeCenterByGuid.Reset()
823 Вызывает NodeCenterByGuid.Reserve(ArrangedChildren.Num())
824 Вызывает NodeCenterByIndex.Reset()
825 Вызывает NodeCenterByIndex.Reserve(ArrangedChildren.Num())
826 Вызывает NodeVisibilityByIndex.Reset()
827 Вызывает NodeVisibilityByIndex.Reserve(ArrangedChildren.Num())
828 Вызывает NodeVisibilityByGuid.Reset()
829 Вызывает NodeVisibilityByGuid.Reserve(ArrangedChildren.Num())
831 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
833   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
834   Объявляет — const TSharedRef<SSchematicGraphNode> ChildNode = StaticCastSharedRef<SSchematicGraphNode>(CurWidget.Widget);
836   Объявляет — const FVector2d NodeCenter = CurWidget.Geometry.GetLocalPositionAtCoordinates({0.5, 0.5});
837   Вызывает NodeCenterByIndex.Add(NodeCenter)
838   Вызывает NodeCenterByGuid.Add(ChildNode->GetGuid(), NodeCenter)
840   Объявляет — const FSchematicGraphNode* NodeData = ChildNode->GetNodeData();
842   Объявляет — const int32 IndexInPerNodeCache = GuidToNodeCache.FindChecked(NodeData->GetGuid());
843   Объявляет — ESchematicGraphVisibility::Type NodeVisibility = PerNodeCaches[IndexInPerNodeCache].Visibility;
845   Если (CurWidget.Geometry.GetLocalSize().IsNearlyZero() || !FSlateRect::DoRectanglesIntersect( CurWidget.Geometry.GetLayoutBoundingRect(), MyCullingRect ))
848     Записывает в NodeVisibility значение ESchematicGraphVisibility::Hidden
851   Вызывает NodeVisibilityByIndex.Add(NodeVisibility)
852   Вызывает NodeVisibilityByGuid.Add(NodeData->GetGuid(), NodeVisibility)
856 Перебор — for (const TSharedPtr<FSchematicGraphNode>& Node : GraphData->GetNodes())
858   Если (Node->IsRootNode())
860     Переходит к следующей итерации — continue;
865   Если (const ESchematicGraphVisibility::Type* ChildVisibility = NodeVisibilityByGuid.Find(Node->GetGuid()))
867     Если (*ChildVisibility != ESchematicGraphVisibility::Hidden)
869       Переходит к следующей итерации — continue;
873   Объявляет — const FGuid RootGuid = Node->GetRootNodeGuid();
874   Если (const ESchematicGraphVisibility::Type* RootNodeVisibility = NodeVisibilityByGuid.Find(RootGuid))
877     Если (*RootNodeVisibility != ESchematicGraphVisibility::Hidden)
879       Записывает в NodeVisibilityByGuid.FindOrAdd(Node->GetGuid()) значение *RootNodeVisibility
880       Объявляет — const FVector2d& RootNodeCenter = NodeCenterByGuid.FindChecked(RootGuid);
881       Записывает в NodeCenterByGuid.FindOrAdd(Node->GetGuid()) значение RootNodeCenter
1001 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
1005 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
1007   Если (NodeVisibilityByIndex[ChildIndex] == ESchematicGraphVisibility::Hidden)
1009     Переходит к следующей итерации — continue;
1012   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
1013   Объявляет — TSharedRef<SSchematicGraphNode> ChildNode = StaticCastSharedRef<SSchematicGraphNode>(CurWidget.Widget);
1016   Объявляет — const int32 ChildLayerId = NodeLayerId;
1017   Объявляет — const int32 CurWidgetsMaxLayerId = CurWidget.Widget->Paint(NewArgs, CurWidget.Geometry, MyCullingRect, OutDrawElements, ChildLayerId, InWidgetStyle, true );
1018   Записывает в MaxLayerId значение FMath::Max( MaxLayerId, CurWidgetsMaxLayerId + 1 )
1023 Операция — ++MaxLayerId
1024 Вызывает PaintSoftwareCursor(AllottedGeometry, MyCullingRect, OutDrawElements, MaxLayerId)
1026 Возвращает MaxLayerId
```

<a id="sym-1002397"></a>

## SSchematicGraphPanel::RemoveAllNodes

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1029 · function

```
void SSchematicGraphPanel::RemoveAllNodes()
```

AST · строки 1029–1033

```
1031 Вызывает NodeByGuid.Reset()
1032 Вызывает SNodePanel::RemoveAllNodes()
```

<a id="sym-1002398"></a>

## SSchematicGraphPanel::OnMouseWheel

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1035 · function

```
FReply SSchematicGraphPanel::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1035–1039

```
1038 Возвращает FReply::Unhandled()
```

<a id="sym-1002399"></a>

## SSchematicGraphPanel::GetChild

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1041 · function

```
TSharedRef<SSchematicGraphNode> SSchematicGraphPanel::GetChild(int32 ChildIndex) const
```

AST · строки 1041–1044

```
1043 Возвращает StaticCastSharedRef<SSchematicGraphNode>(Children[ChildIndex])
```

<a id="sym-1002400"></a>

## SSchematicGraphPanel::GetStatId

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1046 · function

```
TStatId SSchematicGraphPanel::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами SSchematicGraphPanel, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1046–1049

```
1048 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(SSchematicGraphPanel, STATGROUP_Tickables)
```

<a id="sym-1002401"></a>

## IsInMinimizedOrBackgrounded

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1051 · function

```
bool IsInMinimizedOrBackgrounded(const TSharedPtr<SWidget> & Widget)
```

AST · строки 1051–1066

```
1053 Если (!Widget.IsValid())
1055   Возвращает true
1058 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(Widget.ToSharedRef());
1059 Если (!Window.IsValid() || Window->IsWindowMinimized())
1062   Возвращает true
1065 Возвращает false
```

<a id="sym-1002402"></a>

## SSchematicGraphPanel::Tick

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1068 · function

```
void SSchematicGraphPanel::Tick(float DeltaTime)
```

AST · строки 1068–1154

```
1070 Если (IsInMinimizedOrBackgrounded(AsShared()))
1072   Завершает вызов без значения
1075 Вызывает DPIScale.Reset()
1076 Записывает в NodeLabelOffset значение FVector2d::ZeroVector
1078 Объявляет — TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin();
1079 Если (GraphData)
1081   Вызывает GraphData->Tick(DeltaTime)
1084 Объявляет — FSlateApplication& Application = FSlateApplication::Get();
1085 Если (Application.IsDragDropping())
1087   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = Application.GetDragDroppingContent();
1088   Если (DragDropOp.IsValid())
1090     Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1091     Если (GetPaintSpaceGeometry().GetRenderBoundingRect().ContainsPoint(MouseCursorLocation))
1094       Если (!DragDropOpFromOutside.IsValid())
1096         Записывает в DragDropOpFromOutside значение DragDropOp
1097         Вызывает OnEnterDragEvent(DragDropOpFromOutside)
1101     Записывает в bIsDragDropping значение true
1104 Иначе
1106   Записывает в bIsDragDropping значение false
1107   Если (DragDropOpFromOutside)
1109     Вызывает OnLeaveDragEvent(DragDropOpFromOutside)
1111   Вызывает DragDropOpFromOutside.Reset()
1114 Цикл — for (int32 i=0; i<Children.Num(); ++i)
1116   Объявляет — TSharedRef<SSchematicGraphNode> Widget = GetChild(i);
1118   Если (!bIsDragDropping && Widget->IsBeingDragged())
1120     Записывает в Widget->bIsBeingDragged значение false
1124   Вызывает Widget->EnablePositionAnimation(GraphData ? GraphData->GetPositionAnimationEnabledForNode(Widget->GetGuid()) : false)
1125   Если (Widget->GetVisibility() != EVisibility::Visible)
1127     Переходит к следующей итерации — continue;
1130   Если (Widget->IsBeingDragged())
1132     Если (bIsDragDropping)
1134       Объявляет — const FVector2f AbsoluteMousePosition = FSlateApplication::Get().GetCursorPos();
1135       Объявляет — const FGeometry& Geometry = GetTickSpaceGeometry();
1137       Объявляет — const FVector2d LocalMousePosition = (AbsoluteMousePosition - Geometry.GetAbsolutePosition()) / Geometry.GetAccumulatedLayoutTransform().GetScale();
1138       Объявляет — const FVector2d HalfOriginalSize = Widget->GetOriginalSize() * 0.5;
1139       Записывает в Widget->PositionDuringDrag значение LocalMousePosition + HalfOriginalSize
1141     Иначе
1141       Если (DeltaTime > 0.f)
1143         Вызывает Widget->PositionDuringDrag.Reset()
1144         Вызывает Widget->OffsetDuringDrag.Reset()
1145         Записывает в Widget->bIsBeingDragged значение false
1150 Вызывает UpdatePerNodeCaches(true)
1151 Вызывает UpdateAutoGroupingForNodes()
1152 Вызывает UpdatePerNodeCaches(false)
1153 Вызывает UpdateAutoScalingForNodes()
```

<a id="sym-1002403"></a>

## SSchematicGraphPanel::Tick

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1156 · function

```
void SSchematicGraphPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1156–1165

```
1158 Если (IsInMinimizedOrBackgrounded(AsShared()))
1160   Завершает вызов без значения
1163 Вызывает SNodePanel::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
1164 Вызывает Tick(InDeltaTime)
```

<a id="sym-1002404"></a>

## SSchematicGraphPanel::ToggleVisibility

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1167 · function

```
void SSchematicGraphPanel::ToggleVisibility()
```

AST · строки 1167–1174

```
1169 Объявляет — const EVisibility PreviousVisibility = GetVisibility();
1170 Вызывает SetVisibility( PreviousVisibility == EVisibility::Hidden ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden)
```

<a id="sym-1002405"></a>

## SSchematicGraphPanel::OnNodeClicked

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1176 · function

```
void SSchematicGraphPanel::OnNodeClicked(SSchematicGraphNode * Node,const FPointerEvent & MouseEvent)
```

Передаёт управление OnNodeClickedDelegate.ExecuteIfBound с аргументами this, Node, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1176–1179

```
1178 Вызывает OnNodeClickedDelegate.ExecuteIfBound(this, Node, MouseEvent)
```

<a id="sym-1002406"></a>

## SSchematicGraphPanel::OnBeginDragEvent

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1181 · function

```
void SSchematicGraphPanel::OnBeginDragEvent(SSchematicGraphNode * Node,const TSharedPtr<FDragDropOperation> & InDragDropOp)
```

AST · строки 1181–1185

```
1183 Вызывает DropTarget.Reset()
1184 Вызывает OnBeginDragDelegate.ExecuteIfBound(this, Node, InDragDropOp)
```

<a id="sym-1002407"></a>

## SSchematicGraphPanel::OnEndDragEvent

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1187 · function

```
void SSchematicGraphPanel::OnEndDragEvent(SSchematicGraphNode * Node,const TSharedPtr<FDragDropOperation> & InDragDropOp)
```

AST · строки 1187–1195

```
1189 Если (!DropTarget.IsSet())
1191   Вызывает OnCancelDragEvent(Node, InDragDropOp)
1193 Вызывает OnEndDragDelegate.ExecuteIfBound(this, Node, InDragDropOp)
1194 Вызывает DropTarget.Reset()
```

<a id="sym-1002408"></a>

## SSchematicGraphPanel::OnEnterDragEvent

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1197 · function

```
void SSchematicGraphPanel::OnEnterDragEvent(const TSharedPtr<FDragDropOperation> & InDragDropEvent)
```

Передаёт управление OnEnterDragDelegate.ExecuteIfBound с аргументами this, InDragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1197–1200

```
1199 Вызывает OnEnterDragDelegate.ExecuteIfBound(this, InDragDropEvent)
```

<a id="sym-1002409"></a>

## SSchematicGraphPanel::OnLeaveDragEvent

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1202 · function

```
void SSchematicGraphPanel::OnLeaveDragEvent(const TSharedPtr<FDragDropOperation> & InDragDropEvent)
```

Передаёт управление OnLeaveDragDelegate.ExecuteIfBound с аргументами this, InDragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1202–1205

```
1204 Вызывает OnLeaveDragDelegate.ExecuteIfBound(this, InDragDropEvent)
```

<a id="sym-1002410"></a>

## SSchematicGraphPanel::OnCancelDragEvent

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1207 · function

```
void SSchematicGraphPanel::OnCancelDragEvent(SSchematicGraphNode * Node,const TSharedPtr<FDragDropOperation> & InDragDropEvent)
```

AST · строки 1207–1211

```
1209 Вызывает OnCancelDragDelegate.ExecuteIfBound(this, Node, InDragDropEvent)
1210 Вызывает DropTarget.Reset()
```

<a id="sym-1002411"></a>

## SSchematicGraphPanel::OnDropEvent

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1213 · function

```
void SSchematicGraphPanel::OnDropEvent(SSchematicGraphNode * Node,const FDragDropEvent & InDragDropEvent)
```

AST · строки 1213–1217

```
1215 Записывает в DropTarget значение Node ? Node->GetGuid() : FGuid()
1216 Вызывает OnDropDelegate.ExecuteIfBound(this, Node, InDragDropEvent)
```

<a id="sym-1002412"></a>

## SSchematicGraphPanel::HandleNodeDragDetected

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1219 · function

```
FReply SSchematicGraphPanel::HandleNodeDragDetected(FGuid Guid,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1219–1231

```
1221 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
1223   Объявляет — FGuid ForwardedGuid = Guid;
1224   Если (GraphData->GetForwardedNodeForDrag(ForwardedGuid))
1226     Объявляет — SSchematicGraphNode* ForwardedNode = const_cast<SSchematicGraphNode*>(FindNode(ForwardedGuid));
1227     Возвращает ForwardedNode->OnDragDetected(MyGeometry, MouseEvent)
1230 Возвращает FReply::Unhandled()
```

<a id="sym-1002413"></a>

## SSchematicGraphPanel::GetPositionForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1233 · function

```
FVector2d SSchematicGraphPanel::GetPositionForNode(FGuid InNodeGuid) const
```

AST · строки 1233–1255

```
1235 Если (const SSchematicGraphNode* NodeWidget = FindNode(InNodeGuid))
1237   Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
1239     Если (NodeWidget->PositionDuringDrag.IsSet())
1241       Возвращает NodeWidget->PositionDuringDrag.GetValue() + NodeWidget->OffsetDuringDrag.Get(FVector2d::ZeroVector)
1244     Если (const FSchematicGraphNode* Node = GraphData->FindNode(InNodeGuid))
1246       Объявляет — FVector2d Position = GraphData->GetPositionOffsetForNode(Node);
1247       Обновляет Position операцией += с GraphData->GetPositionForNode(Node)
1249       Вызывает AdjustPositionWithDPIScale(Position)
1250       Возвращает Position
1254 Возвращает FVector2d::ZeroVector
```

<a id="sym-1002414"></a>

## SSchematicGraphPanel::GetColorForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1257 · function

```
FLinearColor SSchematicGraphPanel::GetColorForNode(FGuid InNodeGuid,int32 InLayerIndex) const
```

AST · строки 1257–1264

```
1259 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
1261   Возвращает GraphData->GetColorForNode(InNodeGuid, InLayerIndex)
1263 Возвращает FLinearColor::White
```

<a id="sym-1002415"></a>

## SSchematicGraphPanel::GetToolTipForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1266 · function

```
FText SSchematicGraphPanel::GetToolTipForNode(FGuid InNodeGuid) const
```

AST · строки 1266–1273

```
1268 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
1270   Возвращает GraphData->GetToolTipForNode(InNodeGuid)
1272 Возвращает FText()
```

<a id="sym-1002416"></a>

## SSchematicGraphPanel::GetScaleForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1275 · function

```
float SSchematicGraphPanel::GetScaleForNode(FGuid InNodeGuid) const
```

AST · строки 1275–1298

```
1277 Объявляет — TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin();
1280 Если (const TSharedPtr<SSchematicGraphNode>* NodePtr = NodeByGuid.Find(InNodeGuid))
1282   Если (NodePtr->Get()->AutoScale.IsSet())
1284     Объявляет — float ScaleOffset = 1.f;
1285     Если (GraphData)
1287       Записывает в ScaleOffset значение GraphData->GetScaleOffsetForNode(NodePtr->Get()->GetNodeData())
1289     Возвращает NodePtr->Get()->AutoScale.GetValue() * ScaleOffset
1293 Если (GraphData)
1295   Возвращает GraphData->GetScaleForNode(InNodeGuid)
1297 Возвращает 1.f
```

<a id="sym-1002417"></a>

## SSchematicGraphPanel::AdjustPositionWithDPIScale

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1300 · function

```
void SSchematicGraphPanel::AdjustPositionWithDPIScale(FVector2d & InOutPosition,bool bInverse) const
```

AST · строки 1300–1316

```
1302 Если (!DPIScale.IsSet())
1304   Объявляет — const float WidgetX = CachedGeometry.GetAbsolutePosition().X;
1305   Объявляет — const float WidgetY = CachedGeometry.GetAbsolutePosition().Y;
1306   Записывает в DPIScale значение 1.f / FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(WidgetX, WidgetY)
1308 Если (bInverse)
1310   Обновляет InOutPosition операцией /= с DPIScale.GetValue()
1312 Иначе
1314   Обновляет InOutPosition операцией *= с DPIScale.GetValue()
```

<a id="sym-1002418"></a>

## SSchematicGraphPanel::IsAutoGroupingEnabled

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1318 · function

```
bool SSchematicGraphPanel::IsAutoGroupingEnabled() const
```

AST · строки 1318–1325

```
1320 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
1322   Возвращает GraphData->IsAutoGroupingEnabled()
1324 Возвращает false
```

<a id="sym-1002419"></a>

## SSchematicGraphPanel::GetAutoGroupingDistance

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1327 · function

```
float SSchematicGraphPanel::GetAutoGroupingDistance() const
```

AST · строки 1327–1334

```
1329 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
1331   Возвращает GraphData->GetAutoGroupingDistance()
1333 Возвращает 0.f
```

<a id="sym-1002420"></a>

## SSchematicGraphPanel::IsAutoScaleEnabledForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1336 · function

```
bool SSchematicGraphPanel::IsAutoScaleEnabledForNode(FGuid InNodeGuid) const
```

AST · строки 1336–1343

```
1338 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
1340   Возвращает GraphData->IsAutoScaleEnabledForNode(InNodeGuid)
1342 Возвращает false
```

<a id="sym-1002421"></a>

## SSchematicGraphPanel::GetMinimumLinkDistanceForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1345 · function

```
float SSchematicGraphPanel::GetMinimumLinkDistanceForNode(FGuid InLinkGuid,bool bIncludeScale) const
```

AST · строки 1345–1358

```
1347 Если (TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin())
1349   Объявляет — const float MinimumDistance = GraphData->GetMinimumLinkDistanceForNode(InLinkGuid);
1350   Если (bIncludeScale)
1352     Объявляет — const float Scale = GetScaleForNode(InLinkGuid);
1353     Возвращает MinimumDistance * Scale
1355   Возвращает MinimumDistance
1357 Возвращает 0.f
```

<a id="sym-1002422"></a>

## SSchematicGraphPanel::IncrementNodeLabelOffset

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1360 · function

```
void SSchematicGraphPanel::IncrementNodeLabelOffset(const FVector2d & InOffset)
```

AST · строки 1360–1363

```
1362 Обновляет NodeLabelOffset операцией += с InOffset + FVector2d(0,3)
```

<a id="sym-1002423"></a>

## SSchematicGraphPanel::UpdatePerNodeCaches

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1365 · function

```
void SSchematicGraphPanel::UpdatePerNodeCaches(bool bRemoveNodesFromAutoGroups)
```

AST · строки 1365–1407

```
1367 Вызывает PerNodeCaches.Reset()
1368 Вызывает GuidToNodeCache.Reset()
1370 Объявляет — TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin();
1371 Если (GraphData == nullptr)
1373   Завершает вызов без значения
1376 Вызывает PerNodeCaches.Reserve(Children.Num())
1377 Вызывает GuidToNodeCache.Reserve(Children.Num())
1379 Цикл — for (int32 i=0; i<Children.Num(); ++i)
1381   Объявляет — TSharedRef<SSchematicGraphNode> Widget = GetChild(i);
1383   Объявляет — FPerNodeCache Cache;
1384   Если (FSchematicGraphNode* Node = Widget->GetNodeData())
1386     Если (bRemoveNodesFromAutoGroups)
1388       Если (Cast<FSchematicGraphAutoGroupNode>(Node->GetParentNode()))
1390         Вызывает GraphData->RemoveFromParentNode(Node, false)
1393     Записывает в Cache.Guid значение Node->GetGuid()
1394     Записывает в Cache.Label значение Node->GetLabel()
1395     Записывает в Cache.bHasParent значение Node->HasParentNode()
1396     Записывает в Cache.Visibility значение GraphData->GetVisibilityForNode(Node)
1397     Записывает в Cache.bIsAutoScaling значение !Cache.bHasParent && !Widget->bIsBeingDragged && Widget->EnableAutoScale.Get()
1398     Записывает в Cache.Position значение GetPositionForNode(Node->GetGuid())
1399     Объявляет — const FVector2d NodeSize = GraphData->GetSizeForNode(Node->GetGuid());
1401     Записывает в Cache.Radius значение FMath::Min(NodeSize.X, NodeSize.Y) * 0.5
1404   Объявляет — const int32 Index = PerNodeCaches.Add(Cache);
1405   Вызывает GuidToNodeCache.Add(Cache.Guid, Index)
```

<a id="sym-1002424"></a>

## SSchematicGraphPanel::UpdateAutoGroupingForNodes

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1409 · function

```
void SSchematicGraphPanel::UpdateAutoGroupingForNodes()
```

AST · строки 1409–1546

```
1411 Объявляет — TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin();
1412 Если (GraphData == nullptr)
1414   Завершает вызов без значения
1417 Если (!IsAutoGroupingEnabled())
1419   Завершает вызов без значения
1422 Объявляет — TMap<uint32, FSchematicGraphGroupNode*> GroupNodeByHash;
1423 Перебор — for(const TPair<uint32, FGuid>& Pair : GroupNodeGuidByHash)
1425   Если (FSchematicGraphGroupNode* GroupNode = Cast<FSchematicGraphGroupNode>(GraphData->FindNode(Pair.Value)))
1427     Вызывает GroupNodeByHash.Add(Pair.Key, GroupNode)
1432 Объявляет — const float AutoGroupingDistance = GetAutoGroupingDistance();
1433 Объявляет — TMap<uint32, TArray<FGuid>> NodeGuidsPerHash;
1434 Объявляет — TMap<uint32, FVector2d> NodePositionPerHash;
1435 Цикл — for (int32 i=0; i<Children.Num(); ++i)
1437   Если (PerNodeCaches[i].bHasParent)
1439     Переходит к следующей итерации — continue;
1441   Если (PerNodeCaches[i].Visibility == ESchematicGraphVisibility::Hidden)
1443     Переходит к следующей итерации — continue;
1446   Объявляет — TSharedRef<SSchematicGraphNode> Widget = GetChild(i);
1447   Объявляет — const FSchematicGraphNode* Node = Widget->GetNodeData();
1448   Если (Node->IsA<FSchematicGraphAutoGroupNode>())
1450     Переходит к следующей итерации — continue;
1453   Объявляет — const FVector2d FloatingPointPosition = PerNodeCaches[i].Position;
1454   Объявляет — const TTuple<int32,int32> IntegerPosition = { FMath::RoundToInt(FloatingPointPosition.X / AutoGroupingDistance), FMath::RoundToInt(FloatingPointPosition.Y / AutoGroupingDistance) };
1459   Объявляет — const uint32 PositionHash = HashCombine(IntegerPosition.Get<0>(), IntegerPosition.Get<1>());
1460   Вызывает NodeGuidsPerHash.FindOrAdd(PositionHash).Add(Node->GetGuid())
1462   Если (!NodePositionPerHash.Contains(PositionHash))
1464     Вызывает NodePositionPerHash.Add(PositionHash, FloatingPointPosition)
1469 Записывает в NodeGuidsPerHash значение NodeGuidsPerHash.FilterByPredicate([](const TPair<uint32, TArray<FGuid>>& Pair) -> bool { return Pair.Value.Num() > 1; })
1475 Объявляет — TMap<uint32, uint32> CombinedHashToPositionHash;
1476 Перебор — for(const TPair<uint32, TArray<FGuid>>& Pair : NodeGuidsPerHash)
1478   Объявляет — uint32 CombinedGuidHash = 0;
1479   Перебор — for(const FGuid& ChildNodeGuid : Pair.Value)
1481     Записывает в CombinedGuidHash значение HashCombine(CombinedGuidHash, GetTypeHash(ChildNodeGuid))
1483   Вызывает CombinedHashToPositionHash.Add(CombinedGuidHash, Pair.Key)
1485   Объявляет — FSchematicGraphGroupNode* GroupNode = nullptr;
1486   Если (FSchematicGraphGroupNode** ExistingGroupNode = GroupNodeByHash.Find(CombinedGuidHash))
1488     Записывает в GroupNode значение *ExistingGroupNode
1490   Иначе
1492     Записывает в GroupNode значение GraphData->AddAutoGroupNode()
1493     Вызывает GroupNodeByHash.Add(CombinedGuidHash, GroupNode)
1496   Объявляет — const TArray<FGuid> PreviousChildNodeGuids = GroupNode->GetChildNodeGuids();
1497   Объявляет — const TArray<FGuid>& NextChildNodeGuids = Pair.Value;
1499   Перебор — for(const FGuid& NextChildNodeGuid : NextChildNodeGuids)
1501     Если (!PreviousChildNodeGuids.Contains(NextChildNodeGuid))
1503       Вызывает GraphData->SetParentNode(NextChildNodeGuid, GroupNode->GetGuid())
1509 Вызывает GroupNodeGuidByHash.Reset()
1510 Перебор — for(const TPair<uint32, FSchematicGraphGroupNode*>& Pair : GroupNodeByHash)
1513   Объявляет — const uint32* PositionHash = CombinedHashToPositionHash.Find(Pair.Key);
1514   Если (PositionHash == nullptr)
1516     Вызывает GraphData->RemoveNode(Pair.Value->GetGuid())
1517     Переходит к следующей итерации — continue;
1519   Объявляет — const TArray<FGuid>* Guids = NodeGuidsPerHash.Find(*PositionHash);
1520   Если (Guids == nullptr)
1522     Вызывает GraphData->RemoveNode(Pair.Value->GetGuid())
1523     Переходит к следующей итерации — continue;
1526   Объявляет — FSchematicGraphNode* Node = Pair.Value;
1527   Вызывает GroupNodeGuidByHash.Add(Pair.Key, Node->GetGuid())
1530   Объявляет — const FVector2d AveragePosition = NodePositionPerHash.FindChecked(*PositionHash);
1534   Объявляет — FVector2d AveragePositionWithoutDPIScale = AveragePosition;
1535   Вызывает AdjustPositionWithDPIScale(AveragePositionWithoutDPIScale, true)
1536   Вызывает Pair.Value->SetPosition(AveragePositionWithoutDPIScale)
1539   Если (const SSchematicGraphNode* Widget = FindNode(Node->GetGuid()))
1541     Вызывает Widget->Position->SetValueAndStop(AveragePosition)
1542     Вызывает Widget->Scale->SetValueAndStop(1.f)
```

<a id="sym-1002425"></a>

## SSchematicGraphPanel::UpdateAutoGroupingForNodes::__anon86ade8eb0402

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1470 · function

```
bool SSchematicGraphPanel::UpdateAutoGroupingForNodes::__anon86ade8eb0402(const TPair<uint32, TArray<FGuid>>& Pair)
```

Лямбда AST · строки 1470–1472

```
1469 Захват лямбды — []
1471 Возвращает Pair.Value.Num() > 1
```

<a id="sym-1002426"></a>

## SSchematicGraphPanel::UpdateAutoScalingForNodes

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SSchematicGraphPanel.cpp, строка 1548 · function

```
void SSchematicGraphPanel::UpdateAutoScalingForNodes()
```

AST · строки 1548–1611

```
1550 Объявляет — TSharedPtr<FSchematicGraphModel> GraphData = GraphDataWeak.Pin();
1551 Если (GraphData == nullptr)
1553   Завершает вызов без значения
1560 Объявляет — TArray<double> RadiusReductionPerNode;
1561 Вызывает RadiusReductionPerNode.AddZeroed(Children.Num())
1563 Цикл — for (int32 i=0; i<Children.Num(); ++i)
1565   Если (!PerNodeCaches[i].bIsAutoScaling)
1567     Переходит к следующей итерации — continue;
1570   Объявляет — const FVector2d& PositionA = PerNodeCaches[i].Position;
1571   Объявляет — const double RadiusA = PerNodeCaches[i].Radius;
1573   Цикл — for (int32 j=i+1; j<Children.Num(); ++j)
1575     Если (!PerNodeCaches[j].bIsAutoScaling)
1577       Переходит к следующей итерации — continue;
1580     Объявляет — const FVector2d& PositionB = PerNodeCaches[j].Position;
1581     Объявляет — const double RadiusB = PerNodeCaches[j].Radius;
1582     Объявляет — static constexpr double AutoScalePadding = 4.0;
1583     Объявляет — const double MinDistance = RadiusA + RadiusB + AutoScalePadding;
1585     Объявляет — const double Distance = (PositionA - PositionB).Size();
1586     Если (Distance < SMALL_NUMBER || Distance > MinDistance)
1588       Переходит к следующей итерации — continue;
1591     Объявляет — const double RadiusReduction = (MinDistance - Distance) * 0.5;
1592     Записывает в RadiusReductionPerNode[i] значение FMath::Max(RadiusReductionPerNode[i], RadiusReduction)
1593     Записывает в RadiusReductionPerNode[j] значение FMath::Max(RadiusReductionPerNode[j], RadiusReduction)
1598 Цикл — for (int32 i=0; i<Children.Num(); ++i)
1600   Объявляет — TSharedRef<SSchematicGraphNode> Widget = GetChild(i);
1601   Если (RadiusReductionPerNode[i] > SMALL_NUMBER)
1603     Объявляет — const float Scale = (PerNodeCaches[i].Radius - RadiusReductionPerNode[i]) / PerNodeCaches[i].Radius;
1604     Записывает в Widget->AutoScale значение FMath::Max(Scale, 0.4f)
1606   Иначе
1608     Вызывает Widget->AutoScale.Reset()
```

<a id="sym-1002427"></a>

## FSchematicGraphModel::Reset

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 10 · function

```
void FSchematicGraphModel::Reset()
```

AST · строки 10–19

```
12 Вызывает Nodes.Reset()
13 Вызывает Links.Reset()
15 Если (OnGraphResetDelegate.IsBound())
17   Вызывает OnGraphReset().Broadcast()
```

<a id="sym-1002428"></a>

## FSchematicGraphModel::RemoveNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 21 · function

```
bool FSchematicGraphModel::RemoveNode(const FGuid & InNodeGuid)
```

AST · строки 21–66

```
23 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
25   Если (TTuple<TArray<FGuid>,TArray<FGuid>>* ExistingTuple = NodeGuidToLinkGuids.Find(InNodeGuid))
27     Объявляет — TTuple<TArray<FGuid>,TArray<FGuid>> LinksToNode;
28     Вызывает Swap(LinksToNode, *ExistingTuple)
29     Вызывает NodeGuidToLinkGuids.Remove(InNodeGuid)
30     Перебор — for(const FGuid& LinkGuid : LinksToNode.Get<0>())
32       Операция — (void)RemoveLink(LinkGuid)
34     Перебор — for(const FGuid& LinkGuid : LinksToNode.Get<1>())
36       Операция — (void)RemoveLink(LinkGuid)
40   Если (LastExpandedNode == InNodeGuid)
42     Записывает в LastExpandedNode значение FGuid()
45   Если (OnNodeRemovedDelegate.IsBound())
47     Вызывает OnNodeRemovedDelegate.Broadcast(Node)
50   Объявляет — const TArray<FGuid> ChildNodeGuids = Node->GetChildNodeGuids();
51   Перебор — for(const FGuid& ChildNodeGuid : ChildNodeGuids)
53     Операция — (void)RemoveFromParentNode(ChildNodeGuid)
56   Объявляет — const FGuid NodeGuid = Node->GetGuid();
57   Операция — (void)RemoveFromParentNode(NodeGuid)
58   Вызывает NodeByGuid.Remove(Node->GetGuid())
59   Вызывает Nodes.RemoveAll([NodeGuid](const TSharedPtr<FSchematicGraphNode>& ExistingNode) -> bool { return ExistingNode->GetGuid() == NodeGuid; })
63   Возвращает true
65 Возвращает false
```

<a id="sym-1002429"></a>

## FSchematicGraphModel::RemoveNode::__anon7a9d55390102

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 60 · function

```
bool FSchematicGraphModel::RemoveNode::__anon7a9d55390102(const TSharedPtr<FSchematicGraphNode>& ExistingNode)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [NodeGuid]
61 Возвращает ExistingNode->GetGuid() == NodeGuid
```

<a id="sym-1002430"></a>

## FSchematicGraphModel::SetParentNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 68 · function

```
bool FSchematicGraphModel::SetParentNode(const FGuid & InChildNodeGuid,const FGuid & InParentNodeGuid,bool bUpdateGroupNode)
```

AST · строки 68–75

```
70 Если (const FSchematicGraphNode* Node = FindNode(InChildNodeGuid))
72   Возвращает SetParentNode(Node, FindNode(InParentNodeGuid), bUpdateGroupNode)
74 Возвращает false
```

<a id="sym-1002431"></a>

## FSchematicGraphModel::SetParentNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 77 · function

```
bool FSchematicGraphModel::SetParentNode(const FSchematicGraphNode * InChildNode,const FSchematicGraphNode * InParentNode,bool bUpdateGroupNode)
```

AST · строки 77–114

```
79 Вызывает check(InChildNode)
81 Если (InParentNode)
83   Если (InParentNode == InChildNode->GetParentNode())
85     Возвращает false
88   Операция — (void)RemoveFromParentNode(InChildNode, bUpdateGroupNode)
89   Вызывает const_cast<FSchematicGraphNode*>(InParentNode)->ChildNodeGuids.AddUnique(InChildNode->GetGuid())
90   Записывает в const_cast<FSchematicGraphNode*>(InChildNode)->ParentNodeGuid значение InParentNode->GetGuid()
91   Возвращает true
94 Если (const FSchematicGraphNode* CurrentParentNode = InChildNode->GetParentNode())
96   Объявляет — FSchematicGraphNode* MutableParentNode = const_cast<FSchematicGraphNode*>(CurrentParentNode);
97   Если (bUpdateGroupNode && (MutableParentNode->ChildNodeGuids.Num() == 1))
99     Если (FSchematicGraphGroupNode* GroupParentNode = Cast<FSchematicGraphGroupNode>(MutableParentNode))
101       Вызывает GroupParentNode->SetExpanded(false)
102       Если (LastExpandedNode == GroupParentNode->GetGuid())
104         Вызывает ClearLastExpandedNode()
108   Операция — (void)MutableParentNode->ChildNodeGuids.Remove(InChildNode->GetGuid())
109   Записывает в const_cast<FSchematicGraphNode*>(InChildNode)->ParentNodeGuid значение FGuid()
110   Возвращает true
113 Возвращает false
```

<a id="sym-1002432"></a>

## FSchematicGraphModel::RemoveFromParentNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 116 · function

```
bool FSchematicGraphModel::RemoveFromParentNode(const FGuid & InChildNodeGuid,bool bUpdateGroupNode)
```

AST · строки 116–123

```
118 Если (const FSchematicGraphNode* Node = FindNode(InChildNodeGuid))
120   Возвращает RemoveFromParentNode(Node, bUpdateGroupNode)
122 Возвращает false
```

<a id="sym-1002433"></a>

## FSchematicGraphModel::RemoveFromParentNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 125 · function

```
bool FSchematicGraphModel::RemoveFromParentNode(const FSchematicGraphNode * InChildNode,bool bUpdateGroupNode)
```

AST · строки 125–129

```
127 Вызывает check(InChildNode)
128 Возвращает SetParentNode(InChildNode, nullptr, bUpdateGroupNode)
```

<a id="sym-1002434"></a>

## FSchematicGraphModel::GetPositionForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 131 · function

```
FVector2d FSchematicGraphModel::GetPositionForNode(const FGuid & InNodeGuid) const
```

AST · строки 131–138

```
133 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
135   Возвращает GetPositionForNode(Node)
137 Возвращает FVector2d::ZeroVector
```

<a id="sym-1002435"></a>

## FSchematicGraphModel::GetPositionForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 140 · function

```
FVector2d FSchematicGraphModel::GetPositionForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 140–144

```
142 Вызывает check(InNode)
143 Возвращает InNode->GetPosition()
```

<a id="sym-1002436"></a>

## FSchematicGraphModel::GetPositionOffsetForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 146 · function

```
FVector2d FSchematicGraphModel::GetPositionOffsetForNode(const FGuid & InNodeGuid) const
```

AST · строки 146–153

```
148 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
150   Возвращает GetPositionOffsetForNode(Node)
152 Возвращает FVector2d::ZeroVector
```

<a id="sym-1002437"></a>

## FSchematicGraphModel::GetPositionOffsetForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 155 · function

```
FVector2d FSchematicGraphModel::GetPositionOffsetForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 155–159

```
157 Вызывает check(InNode)
158 Возвращает InNode->GetPositionOffset()
```

<a id="sym-1002438"></a>

## FSchematicGraphModel::GetPositionAnimationEnabledForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 161 · function

```
bool FSchematicGraphModel::GetPositionAnimationEnabledForNode(const FGuid & InNodeGuid) const
```

AST · строки 161–168

```
163 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
165   Возвращает GetPositionAnimationEnabledForNode(Node)
167 Возвращает false
```

<a id="sym-1002439"></a>

## FSchematicGraphModel::GetPositionAnimationEnabledForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 170 · function

```
bool FSchematicGraphModel::GetPositionAnimationEnabledForNode(const FSchematicGraphNode * InNode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 170–173

```
172 Возвращает true
```

<a id="sym-1002440"></a>

## FSchematicGraphModel::GetSizeForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 175 · function

```
FVector2d FSchematicGraphModel::GetSizeForNode(const FGuid & InNodeGuid) const
```

AST · строки 175–182

```
177 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
179   Возвращает GetSizeForNode(Node)
181 Возвращает SSchematicGraphNode::DefaultNodeSize
```

<a id="sym-1002441"></a>

## FSchematicGraphModel::GetSizeForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 184 · function

```
FVector2d FSchematicGraphModel::GetSizeForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 184–187

```
186 Возвращает SSchematicGraphNode::DefaultNodeSize
```

<a id="sym-1002442"></a>

## FSchematicGraphModel::GetScaleForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 189 · function

```
float FSchematicGraphModel::GetScaleForNode(const FGuid & InNodeGuid) const
```

AST · строки 189–196

```
191 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
193   Возвращает GetScaleForNode(Node)
195 Возвращает 1.f
```

<a id="sym-1002443"></a>

## FSchematicGraphModel::GetScaleForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 198 · function

```
float FSchematicGraphModel::GetScaleForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 198–212

```
200 Объявляет — float Scale = 1.f;
202 Если (const FSchematicGraphNode* ParentNode = InNode->GetParentNode())
204   Объявляет — const TOptional<float> ParentScale = GetScaleForChildNode(ParentNode, InNode);
205   Если (ParentScale.IsSet())
207     Обновляет Scale операцией *= с ParentScale.GetValue()
211 Возвращает Scale * GetScaleOffsetForNode(InNode)
```

<a id="sym-1002444"></a>

## FSchematicGraphModel::GetScaleOffsetForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 214 · function

```
float FSchematicGraphModel::GetScaleOffsetForNode(const FGuid & InNodeGuid) const
```

AST · строки 214–221

```
216 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
218   Возвращает GetScaleOffsetForNode(Node)
220 Возвращает 1.f
```

<a id="sym-1002445"></a>

## FSchematicGraphModel::GetScaleOffsetForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 223 · function

```
float FSchematicGraphModel::GetScaleOffsetForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 223–227

```
225 Вызывает check(InNode)
226 Возвращает InNode->GetScaleOffset()
```

<a id="sym-1002446"></a>

## FSchematicGraphModel::GetMinimumLinkDistanceForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 229 · function

```
float FSchematicGraphModel::GetMinimumLinkDistanceForNode(const FGuid & InNodeGuid) const
```

AST · строки 229–236

```
231 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
233   Возвращает GetMinimumLinkDistanceForNode(Node)
235 Возвращает 0
```

<a id="sym-1002447"></a>

## FSchematicGraphModel::GetMinimumLinkDistanceForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 238 · function

```
float FSchematicGraphModel::GetMinimumLinkDistanceForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 238–245

```
240 Вызывает check(InNode)
243 Объявляет — const FVector2d Size = GetSizeForNode(InNode);
244 Возвращает Size.GetMax() * 0.5f - 1.f
```

<a id="sym-1002448"></a>

## FSchematicGraphModel::IsAutoScaleEnabledForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 247 · function

```
bool FSchematicGraphModel::IsAutoScaleEnabledForNode(const FGuid & InNodeGuid) const
```

AST · строки 247–254

```
249 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
251   Возвращает IsAutoScaleEnabledForNode(Node)
253 Возвращает false
```

<a id="sym-1002449"></a>

## FSchematicGraphModel::IsAutoScaleEnabledForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 256 · function

```
bool FSchematicGraphModel::IsAutoScaleEnabledForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 256–264

```
258 Вызывает check(InNode)
259 Если (InNode->HasParentNode())
261   Возвращает false
263 Возвращает InNode->IsAutoScaleEnabled()
```

<a id="sym-1002450"></a>

## FSchematicGraphModel::GetNumLayersForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 266 · function

```
int32 FSchematicGraphModel::GetNumLayersForNode(const FGuid & InNodeGuid) const
```

AST · строки 266–273

```
268 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
270   Возвращает GetNumLayersForNode(Node)
272 Возвращает 0
```

<a id="sym-1002451"></a>

## FSchematicGraphModel::GetNumLayersForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 275 · function

```
int32 FSchematicGraphModel::GetNumLayersForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 275–279

```
277 Вызывает check(InNode)
278 Возвращает InNode->GetNumLayers()
```

<a id="sym-1002452"></a>

## FSchematicGraphModel::GetColorForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 281 · function

```
FLinearColor FSchematicGraphModel::GetColorForNode(const FGuid & InNodeGuid,int32 InLayerIndex) const
```

AST · строки 281–293

```
283 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
285   Объявляет — const FLinearColor Color = GetColorForNode(Node, InLayerIndex);
286   Если (GetVisibilityForNode(Node) == ESchematicGraphVisibility::FadedOut)
288     Возвращает Color * 0.5f
290   Возвращает Color
292 Возвращает FLinearColor::White
```

<a id="sym-1002453"></a>

## FSchematicGraphModel::GetColorForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 295 · function

```
FLinearColor FSchematicGraphModel::GetColorForNode(const FSchematicGraphNode * InNode,int32 InLayerIndex) const
```

AST · строки 295–299

```
297 Вызывает check(InNode)
298 Возвращает InNode->GetColor(InLayerIndex)
```

<a id="sym-1002454"></a>

## FSchematicGraphModel::GetBrushForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 301 · function

```
const FSlateBrush * FSchematicGraphModel::GetBrushForNode(const FGuid & InNodeGuid,int32 InLayerIndex) const
```

AST · строки 301–313

```
303 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
305   Если (const FSlateBrush* Brush = GetBrushForNode(Node, InLayerIndex))
307     Возвращает Brush
311 Объявляет — static const FSlateBrush* DefaultBrush = SSchematicGraphNode::FArguments()._BrushGetter(FGuid(), INDEX_NONE);
312 Возвращает DefaultBrush
```

<a id="sym-1002455"></a>

## FSchematicGraphModel::GetBrushForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 315 · function

```
const FSlateBrush * FSchematicGraphModel::GetBrushForNode(const FSchematicGraphNode * InNode,int32 InLayerIndex) const
```

AST · строки 315–319

```
317 Вызывает check(InNode)
318 Возвращает InNode->GetBrush(InLayerIndex)
```

<a id="sym-1002456"></a>

## FSchematicGraphModel::GetToolTipForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 321 · function

```
FText FSchematicGraphModel::GetToolTipForNode(const FGuid & InNodeGuid) const
```

AST · строки 321–328

```
323 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
325   Возвращает GetToolTipForNode(Node)
327 Возвращает FText()
```

<a id="sym-1002457"></a>

## FSchematicGraphModel::GetToolTipForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 330 · function

```
FText FSchematicGraphModel::GetToolTipForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 330–334

```
332 Вызывает check(InNode)
333 Возвращает InNode->GetToolTip()
```

<a id="sym-1002458"></a>

## FSchematicGraphModel::GetVisibilityForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 336 · function

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForNode(const FGuid & InNodeGuid) const
```

AST · строки 336–343

```
338 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
340   Возвращает GetVisibilityForNode(Node)
342 Возвращает ESchematicGraphVisibility::Visible
```

<a id="sym-1002459"></a>

## FSchematicGraphModel::GetVisibilityForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 345 · function

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 345–349

```
347 Вызывает check(InNode)
348 Возвращает InNode->GetVisibility()
```

<a id="sym-1002460"></a>

## FSchematicGraphModel::GetVisibilityForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 351 · function

```
TOptional<ESchematicGraphVisibility::Type> FSchematicGraphModel::GetVisibilityForChildNode(const FGuid & InParentNodeGuid,const FGuid & InChildNodeGuid) const
```

AST · строки 351–361

```
353 Если (const FSchematicGraphNode* ParentNode = FindNode(InParentNodeGuid))
355   Если (const FSchematicGraphNode* ChildNode = FindNode(InChildNodeGuid))
357     Возвращает GetVisibilityForChildNode(ParentNode, ChildNode)
360 Возвращает TOptional<ESchematicGraphVisibility::Type>()
```

<a id="sym-1002461"></a>

## FSchematicGraphModel::GetVisibilityForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 363 · function

```
TOptional<ESchematicGraphVisibility::Type> FSchematicGraphModel::GetVisibilityForChildNode(const FSchematicGraphNode * InParentNode,const FSchematicGraphNode * InChildNode) const
```

AST · строки 363–368

```
365 Вызывает check(InParentNode)
366 Вызывает check(InChildNode)
367 Возвращает InParentNode->GetVisibilityForChildNode(InChildNode)
```

<a id="sym-1002462"></a>

## FSchematicGraphModel::GetPositionForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 370 · function

```
TOptional<FVector2d> FSchematicGraphModel::GetPositionForChildNode(const FGuid & InParentNodeGuid,const FGuid & InChildNodeGuid) const
```

AST · строки 370–380

```
372 Если (const FSchematicGraphNode* ParentNode = FindNode(InParentNodeGuid))
374   Если (const FSchematicGraphNode* ChildNode = FindNode(InChildNodeGuid))
376     Возвращает GetPositionForChildNode(ParentNode, ChildNode)
379 Возвращает TOptional<FVector2d>()
```

<a id="sym-1002463"></a>

## FSchematicGraphModel::GetPositionForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 382 · function

```
TOptional<FVector2d> FSchematicGraphModel::GetPositionForChildNode(const FSchematicGraphNode * InParentNode,const FSchematicGraphNode * InChildNode) const
```

AST · строки 382–387

```
384 Вызывает check(InParentNode)
385 Вызывает check(InChildNode)
386 Возвращает InParentNode->GetPositionForChildNode(InChildNode)
```

<a id="sym-1002464"></a>

## FSchematicGraphModel::GetScaleForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 389 · function

```
TOptional<float> FSchematicGraphModel::GetScaleForChildNode(const FGuid & InParentNodeGuid,const FGuid & InChildNodeGuid) const
```

AST · строки 389–399

```
391 Если (const FSchematicGraphNode* ParentNode = FindNode(InParentNodeGuid))
393   Если (const FSchematicGraphNode* ChildNode = FindNode(InChildNodeGuid))
395     Возвращает GetScaleForChildNode(ParentNode, ChildNode)
398 Возвращает TOptional<float>()
```

<a id="sym-1002465"></a>

## FSchematicGraphModel::GetScaleForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 401 · function

```
TOptional<float> FSchematicGraphModel::GetScaleForChildNode(const FSchematicGraphNode * InParentNode,const FSchematicGraphNode * InChildNode) const
```

AST · строки 401–406

```
403 Вызывает check(InParentNode)
404 Вызывает check(InChildNode)
405 Возвращает InParentNode->GetScaleForChildNode(InChildNode)
```

<a id="sym-1002466"></a>

## FSchematicGraphModel::GetInteractivityForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 408 · function

```
TOptional<bool> FSchematicGraphModel::GetInteractivityForChildNode(const FGuid & InParentNodeGuid,const FGuid & InChildNodeGuid) const
```

AST · строки 408–418

```
410 Если (const FSchematicGraphNode* ParentNode = FindNode(InParentNodeGuid))
412   Если (const FSchematicGraphNode* ChildNode = FindNode(InChildNodeGuid))
414     Возвращает GetInteractivityForChildNode(ParentNode, ChildNode)
417 Возвращает TOptional<bool>()
```

<a id="sym-1002467"></a>

## FSchematicGraphModel::GetInteractivityForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 420 · function

```
TOptional<bool> FSchematicGraphModel::GetInteractivityForChildNode(const FSchematicGraphNode * InParentNode,const FSchematicGraphNode * InChildNode) const
```

AST · строки 420–425

```
422 Вызывает check(InParentNode)
423 Вызывает check(InChildNode)
424 Возвращает InParentNode->GetInteractivityForChildNode(InChildNode)
```

<a id="sym-1002468"></a>

## FSchematicGraphModel::IsDragSupportedForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 427 · function

```
bool FSchematicGraphModel::IsDragSupportedForNode(const FGuid & InNodeGuid) const
```

AST · строки 427–434

```
429 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
431   Возвращает IsDragSupportedForNode(Node)
433 Возвращает false
```

<a id="sym-1002469"></a>

## FSchematicGraphModel::IsDragSupportedForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 436 · function

```
bool FSchematicGraphModel::IsDragSupportedForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 436–440

```
438 Вызывает check(InNode)
439 Возвращает InNode->IsDragSupported()
```

<a id="sym-1002470"></a>

## FSchematicGraphModel::GetContextMenuForNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 442 · function

```
bool FSchematicGraphModel::GetContextMenuForNode(const FSchematicGraphNode * InNode,FMenuBuilder & OutMenu) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 442–445

```
444 Возвращает false
```

<a id="sym-1002471"></a>

## FSchematicGraphModel::GetSelectedNodes

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 447 · function

```
const TArray<TSharedPtr<FSchematicGraphNode>> FSchematicGraphModel::GetSelectedNodes() const
```

AST · строки 447–457

```
449 Возвращает Nodes.FilterByPredicate([](const TSharedPtr<FSchematicGraphNode>& Node) { if (Node.IsValid()) { return Node->IsSelected(); } return false; })
```

<a id="sym-1002472"></a>

## FSchematicGraphModel::GetSelectedNodes::__anon7a9d55390202

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 450 · function

```
FSchematicGraphModel::GetSelectedNodes::__anon7a9d55390202(const TSharedPtr<FSchematicGraphNode>& Node)
```

Лямбда AST · строки 450–456

```
449 Захват лямбды — []
451 Если (Node.IsValid())
453   Возвращает Node->IsSelected()
455 Возвращает false
```

<a id="sym-1002473"></a>

## FSchematicGraphModel::ClearSelection

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 459 · function

```
void FSchematicGraphModel::ClearSelection()
```

AST · строки 459–468

```
461 Перебор — for (TSharedPtr<FSchematicGraphNode> Node : Nodes)
463   Если (Node.IsValid())
465     Вызывает Node->SetSelected(false)
```

<a id="sym-1002474"></a>

## FSchematicGraphModel::GetBackgroundColorForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 470 · function

```
FLinearColor FSchematicGraphModel::GetBackgroundColorForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

AST · строки 470–480

```
472 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
474   Если (const FSchematicGraphTag* Tag = Node->FindTag(InTagGuid))
476     Возвращает GetBackgroundColorForTag(Tag)
479 Возвращает FLinearColor::White
```

<a id="sym-1002475"></a>

## FSchematicGraphModel::GetBackgroundColorForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 482 · function

```
FLinearColor FSchematicGraphModel::GetBackgroundColorForTag(const FSchematicGraphTag * InTag) const
```

AST · строки 482–486

```
484 Вызывает check(InTag)
485 Возвращает InTag->GetBackgroundColor()
```

<a id="sym-1002476"></a>

## FSchematicGraphModel::GetForegroundColorForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 488 · function

```
FLinearColor FSchematicGraphModel::GetForegroundColorForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

AST · строки 488–498

```
490 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
492   Если (const FSchematicGraphTag* Tag = Node->FindTag(InTagGuid))
494     Возвращает GetForegroundColorForTag(Tag)
497 Возвращает FLinearColor::White
```

<a id="sym-1002477"></a>

## FSchematicGraphModel::GetForegroundColorForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 500 · function

```
FLinearColor FSchematicGraphModel::GetForegroundColorForTag(const FSchematicGraphTag * InTag) const
```

AST · строки 500–504

```
502 Вызывает check(InTag)
503 Возвращает InTag->GetForegroundColor()
```

<a id="sym-1002478"></a>

## FSchematicGraphModel::GetLabelColorForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 506 · function

```
FLinearColor FSchematicGraphModel::GetLabelColorForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

AST · строки 506–516

```
508 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
510   Если (const FSchematicGraphTag* Tag = Node->FindTag(InTagGuid))
512     Возвращает GetLabelColorForTag(Tag)
515 Возвращает FLinearColor::White
```

<a id="sym-1002479"></a>

## FSchematicGraphModel::GetLabelColorForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 518 · function

```
FLinearColor FSchematicGraphModel::GetLabelColorForTag(const FSchematicGraphTag * InTag) const
```

AST · строки 518–522

```
520 Вызывает check(InTag)
521 Возвращает InTag->GetLabelColor()
```

<a id="sym-1002480"></a>

## FSchematicGraphModel::GetBackgroundBrushForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 524 · function

```
const FSlateBrush * FSchematicGraphModel::GetBackgroundBrushForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

AST · строки 524–534

```
526 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
528   Если (const FSchematicGraphTag* Tag = Node->FindTag(InTagGuid))
530     Возвращает GetBackgroundBrushForTag(Tag)
533 Возвращает nullptr
```

<a id="sym-1002481"></a>

## FSchematicGraphModel::GetBackgroundBrushForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 536 · function

```
const FSlateBrush * FSchematicGraphModel::GetBackgroundBrushForTag(const FSchematicGraphTag * InTag) const
```

AST · строки 536–540

```
538 Вызывает check(InTag)
539 Возвращает InTag->GetBackgroundBrush()
```

<a id="sym-1002482"></a>

## FSchematicGraphModel::GetForegroundBrushForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 542 · function

```
const FSlateBrush * FSchematicGraphModel::GetForegroundBrushForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

AST · строки 542–552

```
544 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
546   Если (const FSchematicGraphTag* Tag = Node->FindTag(InTagGuid))
548     Возвращает GetForegroundBrushForTag(Tag)
551 Возвращает nullptr
```

<a id="sym-1002483"></a>

## FSchematicGraphModel::GetForegroundBrushForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 554 · function

```
const FSlateBrush * FSchematicGraphModel::GetForegroundBrushForTag(const FSchematicGraphTag * InTag) const
```

AST · строки 554–558

```
556 Вызывает check(InTag)
557 Возвращает InTag->GetForegroundBrush()
```

<a id="sym-1002484"></a>

## FSchematicGraphModel::GetLabelForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 560 · function

```
const FText FSchematicGraphModel::GetLabelForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

AST · строки 560–570

```
562 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
564   Если (const FSchematicGraphTag* Tag = Node->FindTag(InTagGuid))
566     Возвращает GetLabelForTag(Tag)
569 Возвращает FText()
```

<a id="sym-1002485"></a>

## FSchematicGraphModel::GetLabelForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 572 · function

```
const FText FSchematicGraphModel::GetLabelForTag(const FSchematicGraphTag * InTag) const
```

AST · строки 572–576

```
574 Вызывает check(InTag)
575 Возвращает InTag->GetLabel()
```

<a id="sym-1002486"></a>

## FSchematicGraphModel::GetToolTipForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 578 · function

```
const FText FSchematicGraphModel::GetToolTipForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

AST · строки 578–588

```
580 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
582   Если (const FSchematicGraphTag* Tag = Node->FindTag(InTagGuid))
584     Возвращает GetToolTipForTag(Tag)
587 Возвращает FText()
```

<a id="sym-1002487"></a>

## FSchematicGraphModel::GetToolTipForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 590 · function

```
const FText FSchematicGraphModel::GetToolTipForTag(const FSchematicGraphTag * InTag) const
```

AST · строки 590–594

```
592 Вызывает check(InTag)
593 Возвращает InTag->GetToolTip()
```

<a id="sym-1002488"></a>

## FSchematicGraphModel::GetVisibilityForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 596 · function

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

AST · строки 596–606

```
598 Если (const FSchematicGraphNode* Node = FindNode(InNodeGuid))
600   Если (const FSchematicGraphTag* Tag = Node->FindTag(InTagGuid))
602     Возвращает GetVisibilityForTag(Tag)
605 Возвращает ESchematicGraphVisibility::Visible
```

<a id="sym-1002489"></a>

## FSchematicGraphModel::GetVisibilityForTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 608 · function

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForTag(const FSchematicGraphTag * InTag) const
```

AST · строки 608–624

```
610 Вызывает check(InTag)
612 Если (InTag->IsA<FSchematicGraphGroupTag>())
614   Если (const FSchematicGraphAutoGroupNode* AutoGroupNode = Cast<FSchematicGraphAutoGroupNode>(InTag->GetNode()))
616     Если (AutoGroupNode->GetNumChildNodes() < 3 || AutoGroupNode->IsExpanded())
618       Возвращает ESchematicGraphVisibility::Hidden
623 Возвращает InTag->GetVisibility()
```

<a id="sym-1002490"></a>

## FSchematicGraphModel::IsLinkedTo

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 626 · function

```
bool FSchematicGraphModel::IsLinkedTo(const FGuid & InSourceNodeGuid,const FGuid & InTargetNodeGuid) const
```

AST · строки 626–629

```
628 Возвращает FindLink<>(InSourceNodeGuid, InTargetNodeGuid) != nullptr
```

<a id="sym-1002491"></a>

## FSchematicGraphModel::FindLinksOnNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 631 · function

```
TArray<const FSchematicGraphLink * > FSchematicGraphModel::FindLinksOnNode(const FGuid & InNodeGuid) const
```

AST · строки 631–643

```
633 Объявляет — TArray<const FSchematicGraphLink*> Result;
634 Перебор — for(const TSharedPtr<FSchematicGraphLink>& Link : Links)
636   Если (Link->GetSourceNodeGuid() == InNodeGuid || Link->GetTargetNodeGuid() == InNodeGuid)
639     Вызывает Result.Add(Link.Get())
642 Возвращает Result
```

<a id="sym-1002492"></a>

## FSchematicGraphModel::FindLinksOnSource

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 645 · function

```
TArray<const FSchematicGraphLink * > FSchematicGraphModel::FindLinksOnSource(const FGuid & InSourceNodeGuid) const
```

AST · строки 645–656

```
647 Объявляет — TArray<const FSchematicGraphLink*> Result;
648 Перебор — for(const TSharedPtr<FSchematicGraphLink>& Link : Links)
650   Если (Link->GetSourceNodeGuid() == InSourceNodeGuid)
652     Вызывает Result.Add(Link.Get())
655 Возвращает Result
```

<a id="sym-1002493"></a>

## FSchematicGraphModel::FindLinksOnTarget

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 658 · function

```
TArray<const FSchematicGraphLink * > FSchematicGraphModel::FindLinksOnTarget(const FGuid & InTargetNodeGuid) const
```

AST · строки 658–669

```
660 Объявляет — TArray<const FSchematicGraphLink*> Result;
661 Перебор — for(const TSharedPtr<FSchematicGraphLink>& Link : Links)
663   Если (Link->GetTargetNodeGuid() == InTargetNodeGuid)
665     Вызывает Result.Add(Link.Get())
668 Возвращает Result
```

<a id="sym-1002494"></a>

## FSchematicGraphModel::RemoveLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 671 · function

```
bool FSchematicGraphModel::RemoveLink(const FGuid & InLinkGuid)
```

AST · строки 671–709

```
673 Если (const FSchematicGraphLink* Link = FindLink(InLinkGuid))
675   Если (OnLinkRemovedDelegate.IsBound())
677     Вызывает OnLinkRemovedDelegate.Broadcast(Link)
679   Объявляет — const FGuid LinkGuid = Link->GetGuid();
680   Объявляет — const uint32 LinkHash = Link->GetLinkHash();
681   Объявляет — const FGuid SourceNodeGuid = Link->GetSourceNodeGuid();
682   Объявляет — const FGuid TargetNodeGuid = Link->GetTargetNodeGuid();
683   Вызывает LinkByGuid.Remove(Link->GetGuid())
684   Вызывает LinkByHash.Remove(LinkHash)
685   Если (TTuple<TArray<FGuid>,TArray<FGuid>>* Tuple = NodeGuidToLinkGuids.Find(SourceNodeGuid))
687     Вызывает Tuple->Get<0>().Remove(LinkGuid)
688     Если (Tuple->Get<0>().IsEmpty() && Tuple->Get<1>().IsEmpty())
690       Вызывает NodeGuidToLinkGuids.Remove(SourceNodeGuid)
693   Если (TTuple<TArray<FGuid>,TArray<FGuid>>* Tuple = NodeGuidToLinkGuids.Find(TargetNodeGuid))
695     Вызывает Tuple->Get<1>().Remove(LinkGuid)
696     Если (Tuple->Get<0>().IsEmpty() && Tuple->Get<1>().IsEmpty())
698       Вызывает NodeGuidToLinkGuids.Remove(TargetNodeGuid)
702   Вызывает Links.RemoveAll([LinkGuid](const TSharedPtr<FSchematicGraphLink>& ExistingLink) -> bool { return ExistingLink->GetGuid() == LinkGuid; })
706   Возвращает true
708 Возвращает false
```

<a id="sym-1002495"></a>

## FSchematicGraphModel::RemoveLink::__anon7a9d55390302

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 703 · function

```
bool FSchematicGraphModel::RemoveLink::__anon7a9d55390302(const TSharedPtr<FSchematicGraphLink>& ExistingLink)
```

Лямбда AST · строки 703–705

```
702 Захват лямбды — [LinkGuid]
704 Возвращает ExistingLink->GetGuid() == LinkGuid
```

<a id="sym-1002496"></a>

## FSchematicGraphModel::GetMinimumForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 711 · function

```
float FSchematicGraphModel::GetMinimumForLink(const FGuid & InLinkGuid) const
```

AST · строки 711–718

```
713 Если (const FSchematicGraphLink* Link = FindLink(InLinkGuid))
715   Возвращает GetMinimumForLink(Link)
717 Возвращает 0.f
```

<a id="sym-1002497"></a>

## FSchematicGraphModel::GetMinimumForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 720 · function

```
float FSchematicGraphModel::GetMinimumForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 720–724

```
722 Вызывает check(InLink)
723 Возвращает InLink->GetMinimum()
```

<a id="sym-1002498"></a>

## FSchematicGraphModel::GetMaximumForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 726 · function

```
float FSchematicGraphModel::GetMaximumForLink(const FGuid & InLinkGuid) const
```

AST · строки 726–733

```
728 Если (const FSchematicGraphLink* Link = FindLink(InLinkGuid))
730   Возвращает GetMaximumForLink(Link)
732 Возвращает 1.f
```

<a id="sym-1002499"></a>

## FSchematicGraphModel::GetMaximumForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 735 · function

```
float FSchematicGraphModel::GetMaximumForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 735–739

```
737 Вызывает check(InLink)
738 Возвращает InLink->GetMaximum()
```

<a id="sym-1002500"></a>

## FSchematicGraphModel::GetSourceNodeOffsetForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 741 · function

```
FVector2d FSchematicGraphModel::GetSourceNodeOffsetForLink(const FGuid & InLinkGuid) const
```

AST · строки 741–748

```
743 Если (const FSchematicGraphLink* Link = FindLink(InLinkGuid))
745   Возвращает GetSourceNodeOffsetForLink(Link)
747 Возвращает FVector2d::ZeroVector
```

<a id="sym-1002501"></a>

## FSchematicGraphModel::GetSourceNodeOffsetForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 750 · function

```
FVector2d FSchematicGraphModel::GetSourceNodeOffsetForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 750–754

```
752 Вызывает check(InLink)
753 Возвращает InLink->GetSourceNodeOffset()
```

<a id="sym-1002502"></a>

## FSchematicGraphModel::GetTargetNodeOffsetForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 756 · function

```
FVector2d FSchematicGraphModel::GetTargetNodeOffsetForLink(const FGuid & InLinkGuid) const
```

AST · строки 756–763

```
758 Если (const FSchematicGraphLink* Link = FindLink(InLinkGuid))
760   Возвращает GetTargetNodeOffsetForLink(Link)
762 Возвращает FVector2d::ZeroVector
```

<a id="sym-1002503"></a>

## FSchematicGraphModel::GetTargetNodeOffsetForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 765 · function

```
FVector2d FSchematicGraphModel::GetTargetNodeOffsetForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 765–769

```
767 Вызывает check(InLink)
768 Возвращает InLink->GetTargetNodeOffset()
```

<a id="sym-1002504"></a>

## FSchematicGraphModel::GetColorForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 771 · function

```
FLinearColor FSchematicGraphModel::GetColorForLink(const FGuid & InLinkGuid) const
```

AST · строки 771–783

```
773 Если (const FSchematicGraphLink* Link = FindLink(InLinkGuid))
775   Объявляет — const FLinearColor Color = GetColorForLink(Link);
776   Если (GetVisibilityForLink(Link) == ESchematicGraphVisibility::FadedOut)
778     Возвращает Color * 0.5f
780   Возвращает Color
782 Возвращает FLinearColor::White
```

<a id="sym-1002505"></a>

## FSchematicGraphModel::GetColorForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 785 · function

```
FLinearColor FSchematicGraphModel::GetColorForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 785–789

```
787 Вызывает check(InLink)
788 Возвращает InLink->GetColor()
```

<a id="sym-1002506"></a>

## FSchematicGraphModel::GetThicknessForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 791 · function

```
float FSchematicGraphModel::GetThicknessForLink(const FGuid & InLinkGuid) const
```

AST · строки 791–798

```
793 Если (const FSchematicGraphLink* Link = FindLink(InLinkGuid))
795   Возвращает GetThicknessForLink(Link)
797 Возвращает 1.f
```

<a id="sym-1002507"></a>

## FSchematicGraphModel::GetThicknessForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 800 · function

```
float FSchematicGraphModel::GetThicknessForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 800–804

```
802 Вызывает check(InLink)
803 Возвращает InLink->GetThickness()
```

<a id="sym-1002508"></a>

## FSchematicGraphModel::GetBrushForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 806 · function

```
const FSlateBrush * FSchematicGraphModel::GetBrushForLink(const FGuid & InLinkGuid) const
```

AST · строки 806–813

```
808 Если (const FSchematicGraphLink* Link = FindLink(InLinkGuid))
810   Возвращает GetBrushForLink(Link)
812 Возвращает nullptr
```

<a id="sym-1002509"></a>

## FSchematicGraphModel::GetBrushForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 815 · function

```
const FSlateBrush * FSchematicGraphModel::GetBrushForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 815–819

```
817 Вызывает check(InLink)
818 Возвращает InLink->GetBrush()
```

<a id="sym-1002510"></a>

## FSchematicGraphModel::GetToolTipForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 821 · function

```
const FText FSchematicGraphModel::GetToolTipForLink(const FGuid & InLinkGuid) const
```

AST · строки 821–828

```
823 Если (const FSchematicGraphLink* Link = FindLink(InLinkGuid))
825   Возвращает GetToolTipForLink(Link)
827 Возвращает FText()
```

<a id="sym-1002511"></a>

## FSchematicGraphModel::GetToolTipForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 830 · function

```
const FText FSchematicGraphModel::GetToolTipForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 830–834

```
832 Вызывает check(InLink)
833 Возвращает InLink->GetToolTip()
```

<a id="sym-1002512"></a>

## FSchematicGraphModel::GetVisibilityForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 836 · function

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForLink(const FGuid & InLinkGuid) const
```

AST · строки 836–843

```
838 Если (const FSchematicGraphLink* Link = FindLink(InLinkGuid))
840   Возвращает GetVisibilityForLink(Link)
842 Возвращает ESchematicGraphVisibility::Visible
```

<a id="sym-1002513"></a>

## FSchematicGraphModel::GetVisibilityForLink

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 845 · function

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 845–849

```
847 Вызывает check(InLink)
848 Возвращает InLink->GetVisibility()
```

<a id="sym-1002514"></a>

## FSchematicGraphModel::AddAutoGroupNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 851 · function

```
FSchematicGraphGroupNode * FSchematicGraphModel::AddAutoGroupNode()
```

AST · строки 851–854

```
853 Возвращает AddNode<FSchematicGraphAutoGroupNode>()
```

<a id="sym-1002515"></a>

## FSchematicGraphModel::GetLastExpandedNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 856 · function

```
const FSchematicGraphGroupNode * FSchematicGraphModel::GetLastExpandedNode() const
```

AST · строки 856–863

```
858 Если (LastExpandedNode.IsValid())
860   Возвращает FindNode<FSchematicGraphGroupNode>(LastExpandedNode)
862 Возвращает nullptr
```

<a id="sym-1002516"></a>

## FSchematicGraphModel::SetLastExpandedNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 865 · function

```
void FSchematicGraphModel::SetLastExpandedNode(const FSchematicGraphGroupNode * InGroupNode)
```

AST · строки 865–868

```
867 Записывает в LastExpandedNode значение InGroupNode ? InGroupNode->GetGuid() : FGuid()
```

<a id="sym-1002517"></a>

## FSchematicGraphModel::Tick

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 870 · function

```
void FSchematicGraphModel::Tick(float InDeltaTime)
```

AST · строки 870–908

```
872 Если (LastExpandedNode.IsValid())
874   Если (const FSchematicGraphGroupNode* GroupNode = GetLastExpandedNode())
876     Если (!GroupNode->IsExpanded())
878       Записывает в LastExpandedNode значение FGuid()
881   Иначе
883     Записывает в LastExpandedNode значение FGuid()
888 Перебор — for(const TSharedPtr<FSchematicGraphNode>& Node : Nodes)
890   Если (Node->ParentNodeGuid.IsValid())
892     Если (!NodeByGuid.Contains(Node->ParentNodeGuid))
894       Записывает в Node->ParentNodeGuid значение FGuid()
898   Объявляет — const FGuid Guid = Node->GetGuid();
899   Вызывает Node->ChildNodeGuids.RemoveAll([this, Guid](const FGuid& InChildGuid) -> bool { if(const FSchematicGraphNode* ChildNode = FindNode(InChildGuid)) { return ChildNode->ParentNodeGuid != Guid; } return true; })
```

<a id="sym-1002518"></a>

## FSchematicGraphModel::Tick::__anon7a9d55390402

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphModel.cpp, строка 900 · function

```
bool FSchematicGraphModel::Tick::__anon7a9d55390402(const FGuid& InChildGuid)
```

Лямбда AST · строки 900–906

```
899 Захват лямбды — [this, Guid]
901 Если (const FSchematicGraphNode* ChildNode = FindNode(InChildGuid))
903   Возвращает ChildNode->ParentNodeGuid != Guid
905 Возвращает true
```

<a id="sym-1002519"></a>

## FSchematicGraphNode::FSchematicGraphNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 12 · function

```
FSchematicGraphNode::FSchematicGraphNode()
```

AST · строки 12–19

```
14 Объявляет — static const FSlateBrush* BackgroundBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Background");
15 Объявляет — static const FSlateBrush* OutlineBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Outline.Single");
16 Объявляет — static const FSlateBrush* DotBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Dot.Small");
17 Записывает в Brushes значение { BackgroundBrush, OutlineBrush, DotBrush }
18 Записывает в Colors значение { FLinearColor::White * 0.4f, FLinearColor::White, FLinearColor::Blue }
```

<a id="sym-1002520"></a>

## FSchematicGraphNode::GetParentNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 21 · function

```
FSchematicGraphNode * FSchematicGraphNode::GetParentNode()
```

AST · строки 21–28

```
23 Если (Model && ParentNodeGuid.IsValid())
25   Возвращает Model->FindNode(ParentNodeGuid)
27 Возвращает nullptr
```

<a id="sym-1002521"></a>

## FSchematicGraphNode::GetParentNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 30 · function

```
const FSchematicGraphNode * FSchematicGraphNode::GetParentNode() const
```

AST · строки 30–33

```
32 Возвращает const_cast<FSchematicGraphNode*>(this)->GetParentNode()
```

<a id="sym-1002522"></a>

## FSchematicGraphNode::GetRootNodeGuid

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 35 · function

```
const FGuid & FSchematicGraphNode::GetRootNodeGuid() const
```

Границы Ctags · строки 35–42

```
37 Если (const FSchematicGraphNode* ParentNode = GetParentNode())
39   Возвращает ParentNode->GetRootNodeGuid()
41 Возвращает GetGuid()
```

<a id="sym-1002523"></a>

## FSchematicGraphNode::GetRootNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 44 · function

```
FSchematicGraphNode * FSchematicGraphNode::GetRootNode()
```

AST · строки 44–51

```
46 Если (Model)
48   Возвращает Model->FindNode(GetRootNodeGuid())
50 Возвращает nullptr
```

<a id="sym-1002524"></a>

## FSchematicGraphNode::GetRootNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 53 · function

```
const FSchematicGraphNode * FSchematicGraphNode::GetRootNode() const
```

AST · строки 53–56

```
55 Возвращает const_cast<FSchematicGraphNode*>(this)->GetRootNode()
```

<a id="sym-1002525"></a>

## FSchematicGraphNode::GetGroupNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 58 · function

```
FSchematicGraphGroupNode * FSchematicGraphNode::GetGroupNode()
```

AST · строки 58–61

```
60 Возвращает Cast<FSchematicGraphGroupNode>(GetParentNode())
```

<a id="sym-1002526"></a>

## FSchematicGraphNode::GetGroupNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 63 · function

```
const FSchematicGraphGroupNode * FSchematicGraphNode::GetGroupNode() const
```

AST · строки 63–66

```
65 Возвращает const_cast<FSchematicGraphNode*>(this)->GetGroupNode()
```

<a id="sym-1002527"></a>

## FSchematicGraphNode::GetChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 68 · function

```
const FSchematicGraphNode * FSchematicGraphNode::GetChildNode(int32 InChildNodeIndex) const
```

AST · строки 68–71

```
70 Возвращает const_cast<FSchematicGraphNode*>(this)->GetChildNode(InChildNodeIndex)
```

<a id="sym-1002528"></a>

## FSchematicGraphNode::GetChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 73 · function

```
FSchematicGraphNode * FSchematicGraphNode::GetChildNode(int32 InChildNodeIndex)
```

AST · строки 73–83

```
75 Вызывает check(ChildNodeGuids.IsValidIndex(InChildNodeIndex))
77 Объявляет — const FGuid& ChildNodeGuid = ChildNodeGuids[InChildNodeIndex];
78 Если (Model && ChildNodeGuid.IsValid())
80   Возвращает Model->FindNode(ChildNodeGuid)
82 Возвращает nullptr
```

<a id="sym-1002529"></a>

## FSchematicGraphNode::GetVisibilityForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 85 · function

```
TOptional<ESchematicGraphVisibility::Type> FSchematicGraphNode::GetVisibilityForChildNode(const FGuid & InChildGuid) const
```

AST · строки 85–95

```
87 Если (Model)
89   Если (const FSchematicGraphNode* ChildNode = Model->FindNode(InChildGuid))
91     Возвращает GetVisibilityForChildNode(ChildNode)
94 Возвращает TOptional<ESchematicGraphVisibility::Type>()
```

<a id="sym-1002530"></a>

## FSchematicGraphNode::GetPositionForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 97 · function

```
TOptional<FVector2d> FSchematicGraphNode::GetPositionForChildNode(const FGuid & InChildGuid) const
```

AST · строки 97–107

```
99 Если (Model)
101   Если (const FSchematicGraphNode* ChildNode = Model->FindNode(InChildGuid))
103     Возвращает GetPositionForChildNode(ChildNode)
106 Возвращает TOptional<FVector2d>()
```

<a id="sym-1002531"></a>

## FSchematicGraphNode::GetScaleForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 109 · function

```
TOptional<float> FSchematicGraphNode::GetScaleForChildNode(const FGuid & InChildGuid) const
```

AST · строки 109–119

```
111 Если (Model)
113   Если (const FSchematicGraphNode* ChildNode = Model->FindNode(InChildGuid))
115     Возвращает GetScaleForChildNode(ChildNode)
118 Возвращает TOptional<float>()
```

<a id="sym-1002532"></a>

## FSchematicGraphNode::GetInteractivityForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 121 · function

```
TOptional<bool> FSchematicGraphNode::GetInteractivityForChildNode(const FGuid & InChildGuid) const
```

AST · строки 121–131

```
123 Если (Model)
125   Если (const FSchematicGraphNode* ChildNode = Model->FindNode(InChildGuid))
127     Возвращает GetInteractivityForChildNode(ChildNode)
130 Возвращает TOptional<bool>()
```

<a id="sym-1002533"></a>

## FSchematicGraphNode::GetPosition

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 133 · function

```
FVector2d FSchematicGraphNode::GetPosition() const
```

AST · строки 133–144

```
135 Если (const FSchematicGraphNode* ParentNode = GetParentNode())
137   Объявляет — const TOptional<FVector2d> ParentPosition = Model->GetPositionForChildNode(ParentNode, this);
138   Если (ParentPosition.IsSet())
140     Возвращает ParentPosition.GetValue()
143 Возвращает Position
```

<a id="sym-1002534"></a>

## FSchematicGraphNode::GetToolTip

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 146 · function

```
const FText & FSchematicGraphNode::GetToolTip() const
```

Границы Ctags · строки 146–149

```
148 Возвращает ToolTip
```

<a id="sym-1002535"></a>

## FSchematicGraphNode::GetVisibility

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 151 · function

```
ESchematicGraphVisibility::Type FSchematicGraphNode::GetVisibility() const
```

AST · строки 151–177

```
153 Если (Visibility == ESchematicGraphVisibility::Hidden)
155   Возвращает Visibility
158 Объявляет — const FSchematicGraphNode* ParentNode = GetParentNode();
160 Если (const FSchematicGraphGroupNode* LastExpandedNode = Model->GetLastExpandedNode())
162   Если (LastExpandedNode != this && LastExpandedNode != ParentNode)
164     Возвращает ESchematicGraphVisibility::FadedOut
168 Если (ParentNode)
170   Объявляет — const TOptional<ESchematicGraphVisibility::Type> ParentVisibility = Model->GetVisibilityForChildNode(ParentNode, this);
171   Если (ParentVisibility.IsSet())
173     Возвращает ParentVisibility.GetValue()
176 Возвращает Visibility
```

<a id="sym-1002536"></a>

## FSchematicGraphNode::IsInteractive

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 179 · function

```
bool FSchematicGraphNode::IsInteractive() const
```

AST · строки 179–195

```
181 Если (GetVisibility() != ESchematicGraphVisibility::Visible)
183   Возвращает false
186 Если (const FSchematicGraphNode* ParentNode = GetParentNode())
188   Объявляет — const TOptional<bool> ParentInteractivity = Model->GetInteractivityForChildNode(ParentNode, this);
189   Если (ParentInteractivity.IsSet())
191     Возвращает ParentInteractivity.GetValue()
194 Возвращает true
```

<a id="sym-1002537"></a>

## FSchematicGraphNode::OnClicked

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 197 · function

```
FReply FSchematicGraphNode::OnClicked(const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает FReply::Unhandled()
```

<a id="sym-1002538"></a>

## FSchematicGraphNode::OnMouseEnter

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 202 · function

```
void FSchematicGraphNode::OnMouseEnter()
```

Передаёт управление SetScaleOffset с аргументами ScaledUp. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает SetScaleOffset(ScaledUp)
```

<a id="sym-1002539"></a>

## FSchematicGraphNode::OnMouseLeave

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 207 · function

```
void FSchematicGraphNode::OnMouseLeave()
```

Передаёт управление SetScaleOffset с аргументами 1.f. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает SetScaleOffset(1.f)
```

<a id="sym-1002540"></a>

## FSchematicGraphNode::OnDragOver

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 212 · function

```
void FSchematicGraphNode::OnDragOver()
```

AST · строки 212–220

```
214 Вызывает SetScaleOffset(ScaledDown)
216 Если (FSchematicGraphGroupNode* GroupNode = const_cast<FSchematicGraphGroupNode*>(GetGroupNode()))
218   Вызывает GroupNode->SetExpanded(true)
```

<a id="sym-1002541"></a>

## FSchematicGraphNode::OnDragLeave

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 222 · function

```
void FSchematicGraphNode::OnDragLeave()
```

AST · строки 222–230

```
224 Вызывает SetScaleOffset(1.f)
226 Если (FSchematicGraphGroupNode* GroupNode = const_cast<FSchematicGraphGroupNode*>(GetGroupNode()))
228   Вызывает GroupNode->SetExpanded(false)
```

<a id="sym-1002542"></a>

## FSchematicGraphNode::GetDragDropDecoratorLabel

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 232 · function

```
FString FSchematicGraphNode::GetDragDropDecoratorLabel() const
```

AST · строки 232–235

```
234 Возвращает GetGuid().ToString()
```

<a id="sym-1002543"></a>

## FSchematicGraphNode::RemoveTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 237 · function

```
bool FSchematicGraphNode::RemoveTag(const FGuid & InTagGuid)
```

AST · строки 237–254

```
239 Если (const FSchematicGraphTag* Tag = FindTag(InTagGuid))
241   Если (Model && Model->OnTagRemovedDelegate.IsBound())
243     Вызывает Model->OnTagRemovedDelegate.Broadcast(this, Tag)
245   Объявляет — const FGuid TagGuid = Tag->GetGuid();
246   Вызывает TagByGuid.Remove(Tag->GetGuid())
247   Вызывает Tags.RemoveAll([TagGuid](const TSharedPtr<FSchematicGraphTag>& ExistingTag) -> bool { return ExistingTag->GetGuid() == TagGuid; })
251   Возвращает true
253 Возвращает false
```

<a id="sym-1002544"></a>

## FSchematicGraphNode::RemoveTag::__anond892182e0102

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 248 · function

```
bool FSchematicGraphNode::RemoveTag::__anond892182e0102(const TSharedPtr<FSchematicGraphTag>& ExistingTag)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [TagGuid]
249 Возвращает ExistingTag->GetGuid() == TagGuid
```

<a id="sym-1002545"></a>

## FSchematicGraphNode::NotifyTagAdded

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 256 · function

```
void FSchematicGraphNode::NotifyTagAdded(const TSharedPtr<FSchematicGraphTag> & Tag)
```

AST · строки 256–262

```
258 Если (Model != nullptr && Model->OnTagAddedDelegate.IsBound())
260   Вызывает Model->OnTagAddedDelegate.Broadcast(this, Tag.Get())
```

<a id="sym-1002546"></a>

## FSchematicGraphGroupNode::FSchematicGraphGroupNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 264 · function

```
FSchematicGraphGroupNode::FSchematicGraphGroupNode()
```

AST · строки 264–275

```
265 Инициализирует — : AnimationSettings(EEasingInterpolatorType::CubicEaseOut, 0.35f)
267 Объявляет — static const FSlateBrush* BackgroundBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Background");
268 Объявляет — static const FSlateBrush* OutlineBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Outline.Single");
269 Объявляет — static const FSlateBrush* GroupBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Dot.Group");
270 Записывает в Brushes значение { BackgroundBrush, OutlineBrush, GroupBrush }
271 Записывает в Colors значение { FLinearColor::White * 0.4f, FLinearColor::White, FLinearColor::Gray }
273 Записывает в ExpansionState значение TAnimatedAttribute<float>::Create(AnimationSettings, 0.f)
274 Операция — (void)AddTag<FSchematicGraphGroupTag>()
```

<a id="sym-1002547"></a>

## FSchematicGraphGroupNode::IsExpanded

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 277 · function

```
bool FSchematicGraphGroupNode::IsExpanded() const
```

AST · строки 277–280

```
279 Возвращает GetExpansionState() > SMALL_NUMBER
```

<a id="sym-1002548"></a>

## FSchematicGraphGroupNode::IsExpanding

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 282 · function

```
bool FSchematicGraphGroupNode::IsExpanding() const
```

AST · строки 282–286

```
284 Возвращает (ExpansionState->Get() < 1.f - SMALL_NUMBER) && (ExpansionState->GetDesiredValue() >= 1.f - SMALL_NUMBER)
```

<a id="sym-1002549"></a>

## FSchematicGraphGroupNode::IsCollapsing

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 288 · function

```
bool FSchematicGraphGroupNode::IsCollapsing() const
```

AST · строки 288–292

```
290 Возвращает (ExpansionState->Get() >= SMALL_NUMBER) && (ExpansionState->GetDesiredValue() < SMALL_NUMBER)
```

<a id="sym-1002550"></a>

## FSchematicGraphGroupNode::GetExpansionState

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 294 · function

```
float FSchematicGraphGroupNode::GetExpansionState() const
```

AST · строки 294–301

```
296 Если (!ExpansionState.IsValid())
298   Возвращает 0.f
300 Возвращает ExpansionState->Get()
```

<a id="sym-1002551"></a>

## FSchematicGraphGroupNode::SetExpanded

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 303 · function

```
void FSchematicGraphGroupNode::SetExpanded(bool InExpanded,bool bAutoCloseParentGroups)
```

AST · строки 303–371

```
305 Если (InExpanded)
307   Если (GetNumChildNodes() == 0)
309     Завершает вызов без значения
313 Если (!InExpanded && GetExpansionState() < SMALL_NUMBER)
315   Вызывает ExpansionState->SetValueAndStop(0.f)
316   Вызывает LastExpansionState.Reset()
318 Иначе
320   Если (InExpanded && !ExpansionState->IsPlaying())
323     Если (ExpansionState->Get() < SMALL_NUMBER)
325       Вызывает ExpansionState->SetValueAndStop(SMALL_NUMBER * 2.f)
329   Если (!LastExpansionState.IsSet() || (LastExpansionState.Get(InExpanded) != InExpanded))
331     Если (!ExpansionState->GetDelay().IsSet())
333       Вызывает ExpansionState->SetDelayOneShot(GetDelayDuration(InExpanded))
335     Записывает в LastExpansionState значение InExpanded
337   Вызывает ExpansionState->Set(InExpanded ? 1.f : 0.f)
340 Если (InExpanded || bAutoCloseParentGroups)
342   Если (FSchematicGraphGroupNode* GroupNode = const_cast<FSchematicGraphGroupNode*>(GetGroupNode()))
344     Вызывает GroupNode->SetExpanded(InExpanded, bAutoCloseParentGroups)
348 Если (InExpanded)
350   Вызывает Model->SetLastExpandedNode(this)
352 Иначе
352   Если (const FSchematicGraphGroupNode* GroupNode = GetGroupNode())
354     Если (GroupNode->IsExpanded())
356       Вызывает Model->SetLastExpandedNode(GroupNode)
361 Если (!InExpanded)
363   Цикл — for(int32 ChildIndex = 0; ChildIndex < GetNumChildNodes(); ChildIndex++)
365     Если (FSchematicGraphGroupNode* ChildNode = Cast<FSchematicGraphGroupNode>(GetChildNode(ChildIndex)))
367       Вызывает ChildNode->SetExpanded(false)
```

<a id="sym-1002552"></a>

## FSchematicGraphGroupNode::GetVisibilityForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 373 · function

```
TOptional<ESchematicGraphVisibility::Type> FSchematicGraphGroupNode::GetVisibilityForChildNode(const FSchematicGraphNode * InChildNode) const
```

AST · строки 373–380

```
375 Если (!IsExpanded())
377   Возвращает ESchematicGraphVisibility::Hidden
379 Возвращает Super::GetVisibilityForChildNode(InChildNode)
```

<a id="sym-1002553"></a>

## FSchematicGraphGroupNode::GetPositionForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 382 · function

```
TOptional<FVector2d> FSchematicGraphGroupNode::GetPositionForChildNode(const FSchematicGraphNode * InChildNode) const
```

AST · строки 382–396

```
384 Если (IsExpanded() && Model)
386   Объявляет — const int32 ChildNodeIndex = ChildNodeGuids.Find(InChildNode->GetGuid());
387   Если (ChildNodeIndex != INDEX_NONE)
389     Объявляет — const float Distance = ExpansionRadius * GetExpansionState();
390     Объявляет — const float Angle = 360.f * float(ChildNodeIndex) / float(ChildNodeGuids.Num());
391     Объявляет — const FVector2d Offset = FVector2d(Distance, 0).GetRotated(Angle);
392     Возвращает Model->GetPositionForNode(this) + Offset
395 Возвращает Super::GetPositionForChildNode(InChildNode)
```

<a id="sym-1002554"></a>

## FSchematicGraphGroupNode::GetScaleForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 398 · function

```
TOptional<float> FSchematicGraphGroupNode::GetScaleForChildNode(const FSchematicGraphNode * InChildNode) const
```

AST · строки 398–405

```
400 Если (IsExpanded() && Model)
402   Возвращает GetExpansionState()
404 Возвращает Super::GetScaleForChildNode(InChildNode)
```

<a id="sym-1002555"></a>

## FSchematicGraphGroupNode::GetInteractivityForChildNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 407 · function

```
TOptional<bool> FSchematicGraphGroupNode::GetInteractivityForChildNode(const FSchematicGraphNode * InChildNode) const
```

AST · строки 407–414

```
409 Если (GetExpansionState() < 1.f - SMALL_NUMBER)
411   Возвращает false
413 Возвращает Super::GetInteractivityForChildNode(InChildNode)
```

<a id="sym-1002556"></a>

## FSchematicGraphGroupNode::OnClicked

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 416 · function

```
FReply FSchematicGraphGroupNode::OnClicked(const FPointerEvent & InMouseEvent)
```

AST · строки 416–427

```
418 Если (GetNumChildNodes() > 0)
420   Если (!InMouseEvent.GetModifierKeys().AnyModifiersDown())
422     Вызывает SetExpanded(!IsExpanded())
424   Возвращает FReply::Handled()
426 Возвращает FSchematicGraphNode::OnClicked(InMouseEvent)
```

<a id="sym-1002557"></a>

## FSchematicGraphGroupNode::OnDragOver

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 429 · function

```
void FSchematicGraphGroupNode::OnDragOver()
```

AST · строки 429–433

```
431 Вызывает Super::OnDragOver()
432 Вызывает SetExpanded(true, true)
```

<a id="sym-1002558"></a>

## FSchematicGraphGroupNode::OnDragLeave

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 435 · function

```
void FSchematicGraphGroupNode::OnDragLeave()
```

AST · строки 435–439

```
437 Вызывает Super::OnDragLeave()
438 Вызывает SetExpanded(false, true)
```

<a id="sym-1002559"></a>

## FSchematicGraphGroupNode::GetDelayDuration

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 441 · function

```
float FSchematicGraphGroupNode::GetDelayDuration(bool bEnter) const
```

AST · строки 441–448

```
443 Если (FSlateApplication::Get().IsDragDropping())
445   Возвращает bEnter ? EnterDelayDuration : LeaveDelayDuration
447 Возвращает 0.f
```

<a id="sym-1002560"></a>

## FSchematicGraphGroupNode::SetAnimationSettings

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 450 · function

```
void FSchematicGraphGroupNode::SetAnimationSettings(const TEasingAttributeInterpolator<float>::FSettings & InSettings)
```

AST · строки 450–453

```
452 Записывает в ExpansionState значение TAnimatedAttribute<float>::Create(AnimationSettings, IsExpanded() ? 1.f : 0.f)
```

<a id="sym-1002561"></a>

## FSchematicGraphAutoGroupNode::GetLabel

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphNode.cpp, строка 455 · function

```
const FText & FSchematicGraphAutoGroupNode::GetLabel() const
```

Границы Ctags · строки 455–484

```
457 Объявляет — const FText& SuperLabel = FSchematicGraphGroupNode::GetLabel();
458 Если (SuperLabel.IsEmpty() && !IsExpanded())
460   Записывает в AutoGroupLabel значение FText()
462   Цикл — for(int32 Index = 0; Index < GetNumChildNodes(); Index++)
464     Если (const FSchematicGraphNode* ChildNode = GetChildNode(Index))
466       Объявляет — const FText& ChildLabel = ChildNode->GetLabel();
467       Если (!ChildLabel.IsEmpty())
469         Если (!AutoGroupLabel.IsEmpty())
471           Записывает в AutoGroupLabel значение FText::Format(LOCTEXT("AutoGroupLabelAppendFormat", "{0}\n{1}"), AutoGroupLabel, ChildLabel)
473         Иначе
475           Записывает в AutoGroupLabel значение ChildLabel
481   Возвращает AutoGroupLabel
483 Возвращает SuperLabel
```

<a id="sym-1002562"></a>

## FSchematicGraphTag::FSchematicGraphTag

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphTag.cpp, строка 11 · function

```
FSchematicGraphTag::FSchematicGraphTag()
```

AST · строки 11–15

```
13 Объявляет — static const FSlateBrush* CircleBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Tag.Background");
14 Записывает в BackgroundBrush значение CircleBrush
```

<a id="sym-1002563"></a>

## FSchematicGraphTag::GetNode

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphTag.cpp, строка 17 · function

```
const FSchematicGraphNode * FSchematicGraphTag::GetNode() const
```

AST · строки 17–20

```
19 Возвращает Node
```

<a id="sym-1002564"></a>

## FSchematicGraphGroupTag::GetVisibility

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphTag.cpp, строка 22 · function

```
ESchematicGraphVisibility::Type FSchematicGraphGroupTag::GetVisibility() const
```

AST · строки 22–29

```
24 Если (const FSchematicGraphNode* GroupNode = Cast<FSchematicGraphNode>(GetNode()))
26   Возвращает GroupNode->GetNumChildNodes() == 0 ? ESchematicGraphVisibility::Hidden : ESchematicGraphVisibility::Visible
28 Возвращает Super::GetVisibility()
```

<a id="sym-1002565"></a>

## FSchematicGraphGroupTag::GetLabel

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicGraphTag.cpp, строка 31 · function

```
FText FSchematicGraphGroupTag::GetLabel() const
```

AST · строки 31–38

```
33 Если (const FSchematicGraphNode* GroupNode = Cast<FSchematicGraphNode>(GetNode()))
35   Возвращает FText::FromString(FString::FromInt(GroupNode->GetNumChildNodes()))
37 Возвращает Super::GetLabel()
```

<a id="sym-1002566"></a>

## FSchematicViewportTabSummoner::FSchematicViewportTabSummoner

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicViewportTabSummoner.cpp, строка 12 · function

```
FSchematicViewportTabSummoner::FSchematicViewportTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const FSchematicViewportArgs & InArgs)
```

AST · строки 12–22

```
13 Инициализирует — : FWorkflowTabFactory(TabID, InHostingApp) , SchematicGraphWeak(InArgs.SchematicGraphWeak) , OnViewportCreated(InArgs.OnViewportCreated)
17 Записывает в TabLabel значение LOCTEXT("SchematicViewportTabLabel", "Schematic Viewport")
18 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports")
20 Записывает в ViewMenuDescription значение LOCTEXT("SchematicViewport_ViewMenu_Desc", "Schematic Viewport")
21 Записывает в ViewMenuTooltip значение LOCTEXT("SchematicViewport_ViewMenu_ToolTip", "Show the Schematic Viewport tab")
```

<a id="sym-1002567"></a>

## FSchematicViewportTabSummoner::RegisterTabSpawner

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicViewportTabSummoner.cpp, строка 24 · function

```
FTabSpawnerEntry & FSchematicViewportTabSummoner::RegisterTabSpawner(TSharedRef<FTabManager> InTabManager,const FApplicationMode * CurrentApplicationMode) const
```

Границы Ctags · строки 24–35

```
26 Объявляет — FTabSpawnerEntry& SpawnerEntry = FWorkflowTabFactory::RegisterTabSpawner(InTabManager, CurrentApplicationMode);
28 Вызывает SpawnerEntry.SetReuseTabMethod(FOnFindTabToReuse::CreateLambda([](const FTabId& InTabId) ->TSharedPtr<SDockTab> { return TSharedPtr<SDockTab>(); }))
34 Возвращает SpawnerEntry
```

<a id="sym-1002568"></a>

## FSchematicViewportTabSummoner::RegisterTabSpawner::__anon9dde6fc30102

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicViewportTabSummoner.cpp, строка 28 · function

```
TSharedPtr<SDockTab> FSchematicViewportTabSummoner::RegisterTabSpawner::__anon9dde6fc30102(const FTabId& InTabId)
```

Лямбда AST · строки 28–32

```
28 Захват лямбды — []
30 Возвращает TSharedPtr<SDockTab>()
```

<a id="sym-1002569"></a>

## FSchematicViewportTabSummoner::CreateTabBody

Source/Editor/AnimationEditorWidgets/Private/SchematicGraphPanel/SchematicViewportTabSummoner.cpp, строка 37 · function

```
TSharedRef<SWidget> FSchematicViewportTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 37–49

```
39 Объявляет — TSharedRef<SSchematicGraphPanel> Viewport = SNew(SSchematicGraphPanel) .GraphDataModel(SchematicGraphWeak) .IsOverlay(false) .PaddingLeft(30) .PaddingRight(30) .PaddingTop(30) .PaddingBottom(30) .PaddingInterNode(5);
47 Вызывает OnViewportCreated.ExecuteIfBound(Viewport)
48 Возвращает Viewport
```

<a id="sym-1002570"></a>

## FOverrideStatusDetailsDisplayManager::~FOverrideStatusDetailsDisplayManager

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 23 · prototype

```
UE_API FOverrideStatusDetailsDisplayManager::~FOverrideStatusDetailsDisplayManager()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002260)

<a id="sym-1002571"></a>

## FOverrideStatusDetailsDisplayManager::ShouldShowCategoryMenu

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 29 · prototype

```
UE_API bool FOverrideStatusDetailsDisplayManager::ShouldShowCategoryMenu()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002261)

Комментарий исходника

```
Returns a @code bool @endcode indicating whether this @code DetailsViewObjectFilter @endcode instance
has a category menu
```

<a id="sym-1002572"></a>

## FOverrideStatusDetailsDisplayManager::GetDetailsViewStyleKey

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 34 · prototype

```
UE_API const FDetailsViewStyleKey & FOverrideStatusDetailsDisplayManager::GetDetailsViewStyleKey() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002262)

Комментарий исходника

```
Returns the @code const FDetailsViewStyleKey& @endcode that is the Key to the current FDetailsViewStyle style
```

<a id="sym-1002573"></a>

## FOverrideStatusDetailsDisplayManager::CanConstructPropertyUpdatedWidgetBuilder

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 37 · prototype

```
UE_API bool FOverrideStatusDetailsDisplayManager::CanConstructPropertyUpdatedWidgetBuilder() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002263)

Комментарий исходника

```
Returns true if this manager can construct the property updated widget
```

<a id="sym-1002574"></a>

## FOverrideStatusDetailsDisplayManager::ConstructPropertyUpdatedWidgetBuilder

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 40 · prototype

```
UE_API TSharedPtr<FPropertyUpdatedWidgetBuilder> FOverrideStatusDetailsDisplayManager::ConstructPropertyUpdatedWidgetBuilder(const FConstructPropertyUpdatedWidgetBuilderArgs & Args)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002264)

Комментарий исходника

```
Returns the builder used to construct the property updated widgets, in this case the SOverrideStatusWidget
```

<a id="sym-1002575"></a>

## FOverrideStatusDetailsDisplayManager::GetMenuBuilder

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 43 · prototype

```
UE_API TSharedPtr<FOverrideStatusWidgetMenuBuilder> FOverrideStatusDetailsDisplayManager::GetMenuBuilder(const FOverrideStatusSubject & InSubject) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002266)

Комментарий исходника

```
Returns the preconfigured menu builder for this display manager and a given subject
```

<a id="sym-1002576"></a>

## FOverrideStatusDetailsDisplayManager::OnCanCreateWidget

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 45 · function

```
FOverrideStatus_CanCreateWidget & FOverrideStatusDetailsDisplayManager::OnCanCreateWidget()
```

Границы Ctags · строки 45–45

```
45 Возвращает CanCreateWidgetDelegate
```

<a id="sym-1002577"></a>

## FOverrideStatusDetailsDisplayManager::OnGetStatus

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 46 · function

```
FOverrideStatus_GetStatus & FOverrideStatusDetailsDisplayManager::OnGetStatus()
```

Границы Ctags · строки 46–46

```
46 Возвращает GetStatusDelegate
```

<a id="sym-1002578"></a>

## FOverrideStatusDetailsDisplayManager::OnWidgetClicked

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 47 · function

```
FOverrideStatus_OnWidgetClicked & FOverrideStatusDetailsDisplayManager::OnWidgetClicked()
```

Границы Ctags · строки 47–47

```
47 Возвращает WidgetClickedDelegate
```

<a id="sym-1002579"></a>

## FOverrideStatusDetailsDisplayManager::OnGetMenuContent

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 48 · function

```
FOverrideStatus_OnGetMenuContent & FOverrideStatusDetailsDisplayManager::OnGetMenuContent()
```

Границы Ctags · строки 48–48

```
48 Возвращает GetMenuContentDelegate
```

<a id="sym-1002580"></a>

## FOverrideStatusDetailsDisplayManager::OnAddOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 49 · function

```
FOverrideStatus_AddOverride & FOverrideStatusDetailsDisplayManager::OnAddOverride()
```

Границы Ctags · строки 49–49

```
49 Возвращает AddOverrideDelegate
```

<a id="sym-1002581"></a>

## FOverrideStatusDetailsDisplayManager::OnClearOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 50 · function

```
FOverrideStatus_ClearOverride & FOverrideStatusDetailsDisplayManager::OnClearOverride()
```

Границы Ctags · строки 50–50

```
50 Возвращает ClearOverrideDelegate
```

<a id="sym-1002582"></a>

## FOverrideStatusDetailsDisplayManager::OnResetToDefault

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 51 · function

```
FOverrideStatus_ResetToDefault & FOverrideStatusDetailsDisplayManager::OnResetToDefault()
```

Границы Ctags · строки 51–51

```
51 Возвращает ResetToDefaultDelegate
```

<a id="sym-1002583"></a>

## FOverrideStatusDetailsDisplayManager::OnValueDiffersFromDefault

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 52 · function

```
FOverrideStatus_ValueDiffersFromDefault & FOverrideStatusDetailsDisplayManager::OnValueDiffersFromDefault()
```

Границы Ctags · строки 52–52

```
52 Возвращает ValueDiffersFromDefaultDelegate
```

<a id="sym-1002584"></a>

## FOverrideStatusDetailsDisplayManager::ConstructOverrideWidgetBuilder

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 56 · prototype

```
UE_API TSharedPtr<FOverrideStatusDetailsWidgetBuilder> FOverrideStatusDetailsDisplayManager::ConstructOverrideWidgetBuilder(const FConstructPropertyUpdatedWidgetBuilderArgs & Args)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002267)

<a id="sym-1002585"></a>

## FOverrideStatusDetailsDisplayManager::OnObjectPropertyChanged

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 57 · prototype

```
UE_API void FOverrideStatusDetailsDisplayManager::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002268)

<a id="sym-1002586"></a>

## FOverrideStatusDetailsDisplayManager::SetIsDisplayingOverrideableObject

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsDisplayManager.h, строка 58 · prototype

```
UE_API void FOverrideStatusDetailsDisplayManager::SetIsDisplayingOverrideableObject(bool InIsDisplayingOverrideableObject)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002265)

<a id="sym-1002587"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 11 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOverrideStatusObjectFilter_CanMergeObjects,const UObject *,const UObject *)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOverrideStatusObjectFilter_CanMergeObjects,const UObject *,const UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1002588"></a>

## FOverrideStatusDetailsViewObjectFilter::Create

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 24 · function

```
TSharedPtr<T> FOverrideStatusDetailsViewObjectFilter::Create()
```

AST · строки 24–29

```
26 Объявляет — TSharedPtr<T> ObjectFilter = MakeShared<T>();
27 Вызывает ObjectFilter->InitializeDisplayManager()
28 Возвращает ObjectFilter
```

<a id="sym-1002589"></a>

## FOverrideStatusDetailsViewObjectFilter::FOverrideStatusDetailsViewObjectFilter

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 32 · prototype

```
UE_API FOverrideStatusDetailsViewObjectFilter::FOverrideStatusDetailsViewObjectFilter()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002269)

Комментарий исходника

```
default constructor
```

<a id="sym-1002590"></a>

## FOverrideStatusDetailsViewObjectFilter::InitializeDisplayManager

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 35 · prototype

```
UE_API void FOverrideStatusDetailsViewObjectFilter::InitializeDisplayManager()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002270)

Комментарий исходника

```
sets up the  display manager for this filter
```

<a id="sym-1002591"></a>

## FOverrideStatusDetailsViewObjectFilter::FilterObjects

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 40 · prototype

```
UE_API TArray<FDetailsViewObjectRoot> FOverrideStatusDetailsViewObjectFilter::FilterObjects(const TArray<UObject * > & SourceObjects)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002271)

Комментарий исходника

```
Given a const TArray<UObject*>& SourceObjects, filters the objects and puts the objects which should
be shown in the Details panel in the return TArray<FDetailsViewObjectRoot>. These may be some part of the
original SourceObjects array, itself, or it may be some contained sub-objects within the SourceObjects.
```

<a id="sym-1002592"></a>

## FOverrideStatusDetailsViewObjectFilter::GetMenuBuilder

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 43 · prototype

```
UE_API TSharedPtr<FOverrideStatusWidgetMenuBuilder> FOverrideStatusDetailsViewObjectFilter::GetMenuBuilder(const FOverrideStatusSubject & InSubject) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002272)

Комментарий исходника

```
Returns a preconfigured menu builder for this filter.
```

<a id="sym-1002593"></a>

## FOverrideStatusDetailsViewObjectFilter::OnCanCreateWidget

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 45 · prototype

```
UE_API FOverrideStatus_CanCreateWidget & FOverrideStatusDetailsViewObjectFilter::OnCanCreateWidget()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002273)

<a id="sym-1002594"></a>

## FOverrideStatusDetailsViewObjectFilter::OnGetStatus

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 46 · prototype

```
UE_API FOverrideStatus_GetStatus & FOverrideStatusDetailsViewObjectFilter::OnGetStatus()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002274)

<a id="sym-1002595"></a>

## FOverrideStatusDetailsViewObjectFilter::OnWidgetClicked

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 47 · prototype

```
UE_API FOverrideStatus_OnWidgetClicked & FOverrideStatusDetailsViewObjectFilter::OnWidgetClicked()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002275)

<a id="sym-1002596"></a>

## FOverrideStatusDetailsViewObjectFilter::OnGetMenuContent

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 48 · prototype

```
UE_API FOverrideStatus_OnGetMenuContent & FOverrideStatusDetailsViewObjectFilter::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002276)

<a id="sym-1002597"></a>

## FOverrideStatusDetailsViewObjectFilter::OnAddOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 49 · prototype

```
UE_API FOverrideStatus_AddOverride & FOverrideStatusDetailsViewObjectFilter::OnAddOverride()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002277)

<a id="sym-1002598"></a>

## FOverrideStatusDetailsViewObjectFilter::OnClearOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 50 · prototype

```
UE_API FOverrideStatus_ClearOverride & FOverrideStatusDetailsViewObjectFilter::OnClearOverride()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002278)

<a id="sym-1002599"></a>

## FOverrideStatusDetailsViewObjectFilter::OnResetToDefault

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 51 · prototype

```
UE_API FOverrideStatus_ResetToDefault & FOverrideStatusDetailsViewObjectFilter::OnResetToDefault()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002279)

<a id="sym-1002600"></a>

## FOverrideStatusDetailsViewObjectFilter::OnValueDiffersFromDefault

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 52 · prototype

```
UE_API FOverrideStatus_ValueDiffersFromDefault & FOverrideStatusDetailsViewObjectFilter::OnValueDiffersFromDefault()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002280)

<a id="sym-1002601"></a>

## FOverrideStatusDetailsViewObjectFilter::OnCanMergeObjects

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 53 · function

```
FOverrideStatusObjectFilter_CanMergeObjects & FOverrideStatusDetailsViewObjectFilter::OnCanMergeObjects()
```

Границы Ctags · строки 53–53

```
53 Возвращает CanMergeObjectDelegate
```

<a id="sym-1002602"></a>

## FOverrideStatusDetailsViewObjectFilter::MergeObjectByClass

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsObjectFilter.h, строка 55 · prototype

```
UE_API bool FOverrideStatusDetailsViewObjectFilter::MergeObjectByClass(const UObject * InObjectA,const UObject * InObjectB)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002281)

<a id="sym-1002603"></a>

## FOverrideStatusDetailsWidgetBuilder::DECLARE_DELEGATE_RetVal

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 19 · prototype

```
FOverrideStatusDetailsWidgetBuilder::DECLARE_DELEGATE_RetVal(TSharedRef<SWidget>,FOnGetWidget)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGetWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1002604"></a>

## FOverrideStatusDetailsWidgetBuilder::FOverrideStatusDetailsWidgetBuilder

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 30 · prototype

```
UE_API FOverrideStatusDetailsWidgetBuilder::FOverrideStatusDetailsWidgetBuilder(const TSharedRef<FOverrideStatusDetailsDisplayManager> & InDetailsDisplayManager,const TArray<FOverrideStatusObject> & InObjects,const TSharedPtr<const FPropertyPath> & InPropertyPath,const FName & InCategory)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002282)

Комментарий исходника

```
The constructor, which takes a @code TSharedRef<FDetailsDisplayManager> @endcode to initialize
the Details Display Manager

@param InDetailsDisplayManager the FDetailsDisplayManager which manages the details display
than a property row
```

<a id="sym-1002605"></a>

## FOverrideStatusDetailsWidgetBuilder::GenerateWidget

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 39 · prototype

```
UE_API TSharedPtr<SWidget> FOverrideStatusDetailsWidgetBuilder::GenerateWidget()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002283)

Комментарий исходника

```
Implements the generation of the Category Menu button SWidget
```

<a id="sym-1002606"></a>

## FOverrideStatusDetailsWidgetBuilder::~FOverrideStatusDetailsWidgetBuilder

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 44 · prototype

```
UE_API FOverrideStatusDetailsWidgetBuilder::~FOverrideStatusDetailsWidgetBuilder()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002288)

Комментарий исходника

```
Converts this into the SWidget it builds
```

<a id="sym-1002607"></a>

## FOverrideStatusDetailsWidgetBuilder::OnCanCreateWidget

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 46 · prototype

```
UE_API FOverrideStatus_CanCreateWidget & FOverrideStatusDetailsWidgetBuilder::OnCanCreateWidget()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002289)

<a id="sym-1002608"></a>

## FOverrideStatusDetailsWidgetBuilder::OnGetStatus

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 47 · prototype

```
UE_API FOverrideStatus_GetStatus & FOverrideStatusDetailsWidgetBuilder::OnGetStatus()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002290)

<a id="sym-1002609"></a>

## FOverrideStatusDetailsWidgetBuilder::OnWidgetClicked

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 48 · prototype

```
UE_API FOverrideStatus_OnWidgetClicked & FOverrideStatusDetailsWidgetBuilder::OnWidgetClicked()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002291)

<a id="sym-1002610"></a>

## FOverrideStatusDetailsWidgetBuilder::OnGetMenuContent

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 49 · prototype

```
UE_API FOverrideStatus_OnGetMenuContent & FOverrideStatusDetailsWidgetBuilder::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002292)

<a id="sym-1002611"></a>

## FOverrideStatusDetailsWidgetBuilder::OnAddOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 50 · prototype

```
UE_API FOverrideStatus_AddOverride & FOverrideStatusDetailsWidgetBuilder::OnAddOverride()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002293)

<a id="sym-1002612"></a>

## FOverrideStatusDetailsWidgetBuilder::OnClearOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 51 · prototype

```
UE_API FOverrideStatus_ClearOverride & FOverrideStatusDetailsWidgetBuilder::OnClearOverride()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002294)

<a id="sym-1002613"></a>

## FOverrideStatusDetailsWidgetBuilder::OnResetToDefault

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 52 · prototype

```
UE_API FOverrideStatus_ResetToDefault & FOverrideStatusDetailsWidgetBuilder::OnResetToDefault()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002295)

<a id="sym-1002614"></a>

## FOverrideStatusDetailsWidgetBuilder::OnValueDiffersFromDefault

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusDetailsWidgetBuilder.h, строка 53 · prototype

```
UE_API FOverrideStatus_ValueDiffersFromDefault & FOverrideStatusDetailsWidgetBuilder::OnValueDiffersFromDefault()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002296)

<a id="sym-1002615"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOverrideStatus_CanCreateWidget,const FOverrideStatusSubject &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOverrideStatus_CanCreateWidget,const FOverrideStatusSubject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1002616"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(EOverrideWidgetStatus::Type,FOverrideStatus_GetStatus,const FOverrideStatusSubject &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (EOverrideWidgetStatus::Type,FOverrideStatus_GetStatus,const FOverrideStatusSubject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1002617"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOverrideStatus_OnWidgetClicked,const FOverrideStatusSubject &,EOverrideWidgetStatus::Type)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOverrideStatus_OnWidgetClicked,const FOverrideStatusSubject &,EOverrideWidgetStatus::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1002618"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 16 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FOverrideStatus_OnGetMenuContent,const FOverrideStatusSubject &,EOverrideWidgetStatus::Type)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOverrideStatus_OnGetMenuContent,const FOverrideStatusSubject &,EOverrideWidgetStatus::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1002619"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 17 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,FOverrideStatus_AddOverride,const FOverrideStatusSubject &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOverrideStatus_AddOverride,const FOverrideStatusSubject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1002620"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 18 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,FOverrideStatus_ClearOverride,const FOverrideStatusSubject &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOverrideStatus_ClearOverride,const FOverrideStatusSubject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1002621"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,FOverrideStatus_ResetToDefault,const FOverrideStatusSubject &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOverrideStatus_ResetToDefault,const FOverrideStatusSubject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1002622"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 20 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOverrideStatus_ValueDiffersFromDefault,const FOverrideStatusSubject &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOverrideStatus_ValueDiffersFromDefault,const FOverrideStatusSubject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1002623"></a>

## FOverrideStatusObjectHandle::FOverrideStatusObjectHandle

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 30 · function

```
FOverrideStatusObjectHandle::FOverrideStatusObjectHandle()
```

AST · строки 30–34

```
31 Инициализирует — : Object(nullptr) , Key(NAME_None)
33 Пустое тело функции.
```

<a id="sym-1002624"></a>

## FOverrideStatusObjectHandle::FOverrideStatusObjectHandle

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 36 · function

```
FOverrideStatusObjectHandle::FOverrideStatusObjectHandle(const T * InObject,const FName & InKey=NAME_None)
```

AST · строки 36–40

```
37 Инициализирует — : Object(InObject) , Key(InKey)
39 Пустое тело функции.
```

<a id="sym-1002625"></a>

## FOverrideStatusObjectHandle::IsValid

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 42 · function

```
bool FOverrideStatusObjectHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

AST · строки 42–45

```
44 Возвращает Object != nullptr
```

<a id="sym-1002626"></a>

## FOverrideStatusObjectHandle::operator bool

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 47 · function

```
FOverrideStatusObjectHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–50

```
49 Возвращает IsValid()
```

<a id="sym-1002627"></a>

## FOverrideStatusObjectHandle::GetObject

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 52 · function

```
const T * FOverrideStatusObjectHandle::GetObject() const
```

AST · строки 52–55

```
54 Возвращает Object
```

<a id="sym-1002628"></a>

## FOverrideStatusObjectHandle::GetKey

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 57 · function

```
const FName & FOverrideStatusObjectHandle::GetKey() const
```

Границы Ctags · строки 57–60

```
59 Возвращает Key
```

<a id="sym-1002629"></a>

## FOverrideStatusObjectHandle::operator ==

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 62 · function

```
bool FOverrideStatusObjectHandle::operator ==(const FOverrideStatusObjectHandle & InOther) const
```

AST · строки 62–65

```
64 Возвращает (Object == InOther.Object) && (Key == InOther.Key)
```

<a id="sym-1002630"></a>

## FOverrideStatusObjectHandle::operator ->

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 67 · function

```
const T * FOverrideStatusObjectHandle::operator ->() const
```

Возвращает результат GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает GetObject()
```

<a id="sym-1002631"></a>

## FOverrideStatusObject::FOverrideStatusObject

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 84 · prototype

```
UE_API FOverrideStatusObject::FOverrideStatusObject()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002297)

<a id="sym-1002632"></a>

## FOverrideStatusObject::FOverrideStatusObject

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 85 · prototype

```
UE_API FOverrideStatusObject::FOverrideStatusObject(const UObject * InObject,const FName & InKey=NAME_None)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002298)

<a id="sym-1002633"></a>

## FOverrideStatusObject::GetFName

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 87 · prototype

```
UE_API FName FOverrideStatusObject::GetFName() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002299)

<a id="sym-1002634"></a>

## FOverrideStatusObject::IsValid

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 88 · prototype

```
UE_API bool FOverrideStatusObject::IsValid() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002300)

<a id="sym-1002635"></a>

## FOverrideStatusObject::GetObject

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 89 · prototype

```
UE_API const UObject * FOverrideStatusObject::GetObject() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002301)

<a id="sym-1002636"></a>

## FOverrideStatusObject::GetKey

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 90 · prototype

```
UE_API const FName & FOverrideStatusObject::GetKey() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002302)

<a id="sym-1002637"></a>

## FOverrideStatusObject::operator ==

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 92 · prototype

```
UE_API bool FOverrideStatusObject::operator ==(const FOverrideStatusObject & InOther) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002303)

<a id="sym-1002638"></a>

## FOverrideStatusObject::GetHandle

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 95 · function

```
FOverrideStatusObjectHandle<T> FOverrideStatusObject::GetHandle() const
```

AST · строки 95–98

```
97 Возвращает FOverrideStatusObjectHandle<T>(Cast<T>(GetObject()), GetKey())
```

<a id="sym-1002639"></a>

## FOverrideStatusSubject::FOverrideStatusSubject

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 114 · prototype

```
UE_API FOverrideStatusSubject::FOverrideStatusSubject(const TArray<FOverrideStatusObject> & InObjects,const TSharedPtr<const FPropertyPath> & InPropertyPath,const FName & InCategory)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002304)

<a id="sym-1002640"></a>

## FOverrideStatusSubject::FOverrideStatusSubject

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 115 · prototype

```
UE_API FOverrideStatusSubject::FOverrideStatusSubject(const FOverrideStatusObject & InObject,const TSharedPtr<const FPropertyPath> & InPropertyPath=nullptr,const FName & InCategory=NAME_None)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002305)

<a id="sym-1002641"></a>

## FOverrideStatusSubject::FOverrideStatusSubject

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 116 · prototype

```
UE_API FOverrideStatusSubject::FOverrideStatusSubject(const UObject * InObject,const TSharedPtr<const FPropertyPath> & InPropertyPath=nullptr,const FName & InCategory=NAME_None,const FName & InKey=NAME_None)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002306)

<a id="sym-1002642"></a>

## FOverrideStatusSubject::IsValid

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 119 · prototype

```
UE_API bool FOverrideStatusSubject::IsValid() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002307)

Комментарий исходника

```
returns true if any of the objects within the subject is still valid
```

<a id="sym-1002643"></a>

## FOverrideStatusSubject::Num

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 122 · prototype

```
UE_API int32 FOverrideStatusSubject::Num() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002308)

Комментарий исходника

```
returns the number of objects
```

<a id="sym-1002644"></a>

## FOverrideStatusSubject::operator []

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 125 · prototype

```
UE_API const FOverrideStatusObject & FOverrideStatusSubject::operator [](int32 InIndex) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002309)

Комментарий исходника

```
array access operator
```

<a id="sym-1002645"></a>

## FOverrideStatusSubject::GetHandle

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 129 · function

```
FOverrideStatusObjectHandle<T> FOverrideStatusSubject::GetHandle(int32 InIndex) const
```

AST · строки 129–132

```
131 Возвращает operator[](InIndex).GetHandle<T>()
```

<a id="sym-1002646"></a>

## FOverrideStatusSubject::begin

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 135 · function

```
TArray<FOverrideStatusObject>::RangedForConstIteratorType FOverrideStatusSubject::begin() const
```

Возвращает результат Objects.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает Objects.begin()
```

<a id="sym-1002647"></a>

## FOverrideStatusSubject::end

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 136 · function

```
TArray<FOverrideStatusObject>::RangedForConstIteratorType FOverrideStatusSubject::end() const
```

Возвращает результат Objects.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает Objects.end()
```

<a id="sym-1002648"></a>

## FOverrideStatusSubject::HasPropertyPath

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 139 · prototype

```
UE_API bool FOverrideStatusSubject::HasPropertyPath() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002310)

Комментарий исходника

```
returns true if this subject contains a property path
```

<a id="sym-1002649"></a>

## FOverrideStatusSubject::GetPropertyPath

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 142 · prototype

```
UE_API const TSharedPtr<const FPropertyPath> & FOverrideStatusSubject::GetPropertyPath() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002311)

Комментарий исходника

```
getter for the property path
```

<a id="sym-1002650"></a>

## FOverrideStatusSubject::GetPropertyPathString

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 145 · prototype

```
UE_API const FString & FOverrideStatusSubject::GetPropertyPathString(const TCHAR * Separator=TEXT ("->")) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002312)

Комментарий исходника

```
getter for the propery path string (uses a cache inside and is faster than GetPropertyPath()->ToString())
```

<a id="sym-1002651"></a>

## FOverrideStatusSubject::HasCategory

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 148 · prototype

```
UE_API bool FOverrideStatusSubject::HasCategory() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002313)

Комментарий исходника

```
returns true if this subject is linked to a category
```

<a id="sym-1002652"></a>

## FOverrideStatusSubject::GetCategory

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 151 · prototype

```
UE_API const FName & FOverrideStatusSubject::GetCategory() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002314)

Комментарий исходника

```
getter for category
```

<a id="sym-1002653"></a>

## FOverrideStatusSubject::Contains

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 154 · prototype

```
UE_API bool FOverrideStatusSubject::Contains(const FOverrideStatusObject & InObject) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002315)

Комментарий исходника

```
returns true if a given object is part of the subject
```

<a id="sym-1002654"></a>

## FOverrideStatusSubject::Contains

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 158 · function

```
bool FOverrideStatusSubject::Contains() const
```

AST · строки 158–168

```
160 Цикл — for(int32 Index = 0; Index < Num(); Index++)
162   Если (Cast<ObjectType>(operator[](Index).GetObject()))
164     Возвращает true
167 Возвращает false
```

<a id="sym-1002655"></a>

## FOverrideStatusSubject::Contains

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 172 · function

```
bool FOverrideStatusSubject::Contains(TFunction<bool (const FOverrideStatusObjectHandle<ObjectType> &)> InMatchPredicate) const
```

AST · строки 172–185

```
174 Цикл — for(int32 Index = 0; Index < Num(); Index++)
176   Если (const FOverrideStatusObjectHandle Handle = GetHandle<ObjectType>(Index))
178     Если (InMatchPredicate(Handle))
180       Возвращает true
184 Возвращает false
```

<a id="sym-1002656"></a>

## FOverrideStatusSubject::Find

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 188 · prototype

```
UE_API int32 FOverrideStatusSubject::Find(const FOverrideStatusObject & InObject) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002316)

Комментарий исходника

```
returns the index of a given object or INDEX_NONE
```

<a id="sym-1002657"></a>

## FOverrideStatusSubject::Find

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 193 · function

```
int32 FOverrideStatusSubject::Find(TFunction<bool (const FOverrideStatusObjectHandle<ObjectType> &)> InMatchPredicate) const
```

AST · строки 193–206

```
195 Цикл — for(int32 Index = 0; Index < Num(); Index++)
197   Если (const FOverrideStatusObjectHandle Handle = GetHandle<ObjectType>(Index))
199     Если (InMatchPredicate(Handle))
201       Возвращает true
205 Возвращает false
```

<a id="sym-1002658"></a>

## FOverrideStatusSubject::ForEach

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 210 · function

```
void FOverrideStatusSubject::ForEach(TFunction<void (const FOverrideStatusObjectHandle<ObjectType> &)> InPerObjectPredicate) const
```

AST · строки 210–219

```
212 Цикл — for(int32 Index = 0; Index < Num(); Index++)
214   Если (const FOverrideStatusObjectHandle Handle = GetHandle<ObjectType>(Index))
216     Вызывает InPerObjectPredicate(Handle)
```

<a id="sym-1002659"></a>

## FOverrideStatusSubject::GetFirstValue

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 224 · function

```
TOptional<ValueType> FOverrideStatusSubject::GetFirstValue(TFunction<TOptional<ValueType> (const FOverrideStatusObjectHandle<ObjectType> &)> InGetValuePerObjectPredicate) const
```

AST · строки 224–238

```
226 Цикл — for(int32 Index = 0; Index < Num(); Index++)
228   Если (const FOverrideStatusObjectHandle Handle = GetHandle<ObjectType>(Index))
230     Объявляет — const TOptional<ValueType> SingleValue = InGetValuePerObjectPredicate(Handle);
231     Если (SingleValue.IsSet())
233       Возвращает SingleValue
237 Возвращает TOptional<ValueType>()
```

<a id="sym-1002660"></a>

## FOverrideStatusSubject::GetCommonValue

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 245 · function

```
TOptional<ValueType> FOverrideStatusSubject::GetCommonValue(TFunction<TOptional<ValueType> (const FOverrideStatusObjectHandle<ObjectType> &)> InGetValuePerObjectPredicate) const
```

AST · строки 245–271

```
247 Объявляет — TOptional<ValueType> Result;
248 Цикл — for(int32 Index = 0; Index < Num(); Index++)
250   Если (const FOverrideStatusObjectHandle Handle = GetHandle<ObjectType>(Index))
252     Объявляет — const TOptional<ValueType> SingleValue = InGetValuePerObjectPredicate(Handle);
253     Если (SingleValue.IsSet())
255       Если (Result.IsSet())
257         Если (Result.GetValue() != SingleValue)
259           Вызывает Result.Reset()
260           Выходит из ближайшего цикла или switch — break;
263       Иначе
265         Записывает в Result значение SingleValue
270 Возвращает Result
```

<a id="sym-1002661"></a>

## FOverrideStatusSubject::GetStatus

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusSubject.h, строка 275 · function

```
TOptional<EOverrideWidgetStatus::Type> FOverrideStatusSubject::GetStatus(TFunction<TOptional<EOverrideWidgetStatus::Type> (const FOverrideStatusObjectHandle<ObjectType> &)> InGetValuePerObjectPredicate) const
```

AST · строки 275–278

```
277 Возвращает GetCommonValue<EOverrideWidgetStatus::Type, ObjectType>(InGetValuePerObjectPredicate)
```

<a id="sym-1002662"></a>

## FOverrideStatusWidgetMenuBuilder::DECLARE_DELEGATE

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 23 · prototype

```
FOverrideStatusWidgetMenuBuilder::DECLARE_DELEGATE(FResetToDefault)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FResetToDefault). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1002663"></a>

## FOverrideStatusWidgetMenuBuilder::FOverrideStatusWidgetMenuBuilder

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 30 · prototype

```
UE_API FOverrideStatusWidgetMenuBuilder::FOverrideStatusWidgetMenuBuilder(const FOverrideStatusSubject & InSubject,const TWeakPtr<FOverrideStatusDetailsDisplayManager> & InDisplayManager=TWeakPtr<FOverrideStatusDetailsDisplayManager> ())
```

[Разбор связанной реализации](symbols-1003.md#sym-1002317)

Комментарий исходника

```
constructor
```

<a id="sym-1002664"></a>

## FOverrideStatusWidgetMenuBuilder::~FOverrideStatusWidgetMenuBuilder

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 32 · prototype

```
UE_API FOverrideStatusWidgetMenuBuilder::~FOverrideStatusWidgetMenuBuilder()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002319)

<a id="sym-1002665"></a>

## FOverrideStatusWidgetMenuBuilder::GetStatus

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 35 · prototype

```
UE_API EOverrideWidgetStatus::Type FOverrideStatusWidgetMenuBuilder::GetStatus() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002320)

Комментарий исходника

```
returns the status of the override
```

<a id="sym-1002666"></a>

## FOverrideStatusWidgetMenuBuilder::GetStatusAttribute

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 38 · function

```
TAttribute<EOverrideWidgetStatus::Type> & FOverrideStatusWidgetMenuBuilder::GetStatusAttribute()
```

Границы Ctags · строки 38–38

```
38 Возвращает StatusAttribute
```

<a id="sym-1002667"></a>

## FOverrideStatusWidgetMenuBuilder::AddOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 43 · prototype

```
UE_API void FOverrideStatusWidgetMenuBuilder::AddOverride()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002321)

Комментарий исходника

```
Override the active overrideable object at the given property path
```

<a id="sym-1002668"></a>

## FOverrideStatusWidgetMenuBuilder::CanAddOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 44 · prototype

```
UE_API bool FOverrideStatusWidgetMenuBuilder::CanAddOverride() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002322)

<a id="sym-1002669"></a>

## FOverrideStatusWidgetMenuBuilder::OnAddOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 45 · prototype

```
UE_API FOverrideStatus_AddOverride & FOverrideStatusWidgetMenuBuilder::OnAddOverride()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002323)

<a id="sym-1002670"></a>

## FOverrideStatusWidgetMenuBuilder::ClearOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 50 · prototype

```
UE_API void FOverrideStatusWidgetMenuBuilder::ClearOverride()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002324)

Комментарий исходника

```
Clears any active overrides on the property / object
```

<a id="sym-1002671"></a>

## FOverrideStatusWidgetMenuBuilder::CanClearOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 51 · prototype

```
UE_API bool FOverrideStatusWidgetMenuBuilder::CanClearOverride() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002325)

<a id="sym-1002672"></a>

## FOverrideStatusWidgetMenuBuilder::OnClearOverride

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 52 · prototype

```
UE_API FOverrideStatus_ClearOverride & FOverrideStatusWidgetMenuBuilder::OnClearOverride()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002326)

<a id="sym-1002673"></a>

## FOverrideStatusWidgetMenuBuilder::ResetToDefault

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 57 · prototype

```
UE_API void FOverrideStatusWidgetMenuBuilder::ResetToDefault()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002327)

Комментарий исходника

```
Override the active overrideable object at the given property path
```

<a id="sym-1002674"></a>

## FOverrideStatusWidgetMenuBuilder::CanResetToDefault

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 58 · prototype

```
UE_API bool FOverrideStatusWidgetMenuBuilder::CanResetToDefault() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002328)

<a id="sym-1002675"></a>

## FOverrideStatusWidgetMenuBuilder::OnResetToDefault

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 59 · prototype

```
UE_API FOverrideStatus_ResetToDefault & FOverrideStatusWidgetMenuBuilder::OnResetToDefault()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002329)

<a id="sym-1002676"></a>

## FOverrideStatusWidgetMenuBuilder::OnValueDiffersFromDefault

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 60 · prototype

```
UE_API FOverrideStatus_ValueDiffersFromDefault & FOverrideStatusWidgetMenuBuilder::OnValueDiffersFromDefault()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002330)

<a id="sym-1002677"></a>

## FOverrideStatusWidgetMenuBuilder::InitializeMenu

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 65 · prototype

```
UE_API void FOverrideStatusWidgetMenuBuilder::InitializeMenu()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002331)

Комментарий исходника

```
Set up the menu
```

<a id="sym-1002678"></a>

## FOverrideStatusWidgetMenuBuilder::GenerateWidget

Source/Editor/AnimationEditorWidgets/Public/Overrides/OverrideStatusWidgetMenuBuilder.h, строка 70 · prototype

```
UE_API TSharedPtr<SWidget> FOverrideStatusWidgetMenuBuilder::GenerateWidget()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002338)

Комментарий исходника

```
Fill this method in with your Slate to create it
```

<a id="sym-1002679"></a>

## SOverrideListWidget::SLATE_BEGIN_ARGS

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideListWidget.h, строка 14 · function

```
SOverrideListWidget::SLATE_BEGIN_ARGS(SOverrideListWidget)
```

AST · строки 14–16

```
15 Инициализирует — : _SubjectsHash(0)
16 Пустое тело функции.
```

<a id="sym-1002680"></a>

## SOverrideListWidget::SOverrideListWidget

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideListWidget.h, строка 23 · prototype

```
UE_API SOverrideListWidget::SOverrideListWidget()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002340)

<a id="sym-1002681"></a>

## SOverrideListWidget::~SOverrideListWidget

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideListWidget.h, строка 24 · prototype

```
UE_API SOverrideListWidget::~SOverrideListWidget()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002341)

<a id="sym-1002682"></a>

## SOverrideListWidget::Construct

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideListWidget.h, строка 26 · prototype

```
UE_API void SOverrideListWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002342)

<a id="sym-1002683"></a>

## SOverrideListWidget::Tick

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideListWidget.h, строка 28 · prototype

```
UE_API void SOverrideListWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002343)

<a id="sym-1002684"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 38 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(const FOverrideStatusWidgetStyle *,FOverrideStatusWidgetGetStyle,EOverrideWidgetStatus::Type)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (const FOverrideStatusWidgetStyle *,FOverrideStatusWidgetGetStyle,EOverrideWidgetStatus::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1002685"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 39 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FOverrideStatusWidgetGetTooltip,EOverrideWidgetStatus::Type)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOverrideStatusWidgetGetTooltip,EOverrideWidgetStatus::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1002686"></a>

## SOverrideStatusWidget::SLATE_BEGIN_ARGS

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 45 · function

```
SOverrideStatusWidget::SLATE_BEGIN_ARGS(SOverrideStatusWidget)
```

AST · строки 45–48

```
46 Инициализирует — : _Status(EOverrideWidgetStatus::None) , _IsHovered(false)
48 Пустое тело функции.
```

<a id="sym-1002687"></a>

## SOverrideStatusWidget::SOverrideStatusWidget

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 58 · prototype

```
UE_API SOverrideStatusWidget::SOverrideStatusWidget()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002345)

<a id="sym-1002688"></a>

## SOverrideStatusWidget::~SOverrideStatusWidget

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 59 · prototype

```
UE_API SOverrideStatusWidget::~SOverrideStatusWidget()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002346)

<a id="sym-1002689"></a>

## SOverrideStatusWidget::Construct

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 61 · prototype

```
UE_API void SOverrideStatusWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002347)

<a id="sym-1002690"></a>

## SOverrideStatusWidget::GetStatus

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 63 · prototype

```
UE_API EOverrideWidgetStatus::Type SOverrideStatusWidget::GetStatus() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002354)

<a id="sym-1002691"></a>

## SOverrideStatusWidget::SetStatus

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 64 · prototype

```
UE_API void SOverrideStatusWidget::SetStatus(EOverrideWidgetStatus::Type InStatus)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002355)

<a id="sym-1002692"></a>

## SOverrideStatusWidget::OnMouseButtonDown

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 66 · prototype

```
UE_API FReply SOverrideStatusWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002352)

<a id="sym-1002693"></a>

## SOverrideStatusWidget::OnMouseButtonUp

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 67 · prototype

```
UE_API FReply SOverrideStatusWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002348)

<a id="sym-1002694"></a>

## SOverrideStatusWidget::OnMouseEnter

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 68 · prototype

```
UE_API void SOverrideStatusWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002349)

<a id="sym-1002695"></a>

## SOverrideStatusWidget::OnMouseLeave

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 69 · prototype

```
UE_API void SOverrideStatusWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002350)

<a id="sym-1002696"></a>

## SOverrideStatusWidget::QueueRepaint

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 71 · prototype

```
UE_API void SOverrideStatusWidget::QueueRepaint()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002351)

<a id="sym-1002697"></a>

## SOverrideStatusWidget::Tick

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 73 · prototype

```
UE_API void SOverrideStatusWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002357)

<a id="sym-1002698"></a>

## SOverrideStatusWidget::GetStyleFromStatus

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 75 · prototype

```
UE_API const FOverrideStatusWidgetStyle * SOverrideStatusWidget::GetStyleFromStatus(EOverrideWidgetStatus::Type InStatus)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002358)

<a id="sym-1002699"></a>

## SOverrideStatusWidget::HandleClick

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 79 · prototype

```
UE_API FReply SOverrideStatusWidget::HandleClick()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002353)

<a id="sym-1002700"></a>

## SOverrideStatusWidget::GetStyleFromStatus_Fallback

Source/Editor/AnimationEditorWidgets/Public/Overrides/SOverrideStatusWidget.h, строка 80 · prototype

```
UE_API const FOverrideStatusWidgetStyle * SOverrideStatusWidget::GetStyleFromStatus_Fallback(EOverrideWidgetStatus::Type InStatus)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002356)

<a id="sym-1002701"></a>

## FSchematicGraphNodeDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 17 · prototype

```
FSchematicGraphNodeDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSchematicGraphNodeDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1002702"></a>

## FSchematicGraphNodeDragDropOp::GetDefaultDecorator

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 23 · prototype

```
TSharedPtr<SWidget> FSchematicGraphNodeDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002361)

<a id="sym-1002703"></a>

## FSchematicGraphNodeDragDropOp::HasElements

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 26 · function

```
bool FSchematicGraphNodeDragDropOp::HasElements() const
```

AST · строки 26–29

```
28 Возвращает Elements.Num() > 0
```

<a id="sym-1002704"></a>

## FSchematicGraphNodeDragDropOp::GetElements

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 32 · function

```
const TArray<FGuid> & FSchematicGraphNodeDragDropOp::GetElements() const
```

Границы Ctags · строки 32–35

```
34 Возвращает Elements
```

<a id="sym-1002705"></a>

## FSchematicGraphNodeDragDropOp::GetNodes

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 38 · prototype

```
const TArray<const FSchematicGraphNode * > FSchematicGraphNodeDragDropOp::GetNodes() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002362)

Комментарий исходника

```
@return The nodes being dragged
```

<a id="sym-1002706"></a>

## FSchematicGraphNodeDragDropOp::GetJoinedDecoratorLabels

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 40 · prototype

```
FString FSchematicGraphNodeDragDropOp::GetJoinedDecoratorLabels() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002363)

<a id="sym-1002707"></a>

## SSchematicGraphNode::DECLARE_DELEGATE_TwoParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 59 · prototype

```
SSchematicGraphNode::DECLARE_DELEGATE_TwoParams(FOnClicked,SSchematicGraphNode *,const FPointerEvent &)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClicked,SSchematicGraphNode *,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1002708"></a>

## SSchematicGraphNode::DECLARE_DELEGATE_TwoParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 60 · prototype

```
SSchematicGraphNode::DECLARE_DELEGATE_TwoParams(FOnBeginDrag,SSchematicGraphNode *,const TSharedPtr<FDragDropOperation> &)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeginDrag,SSchematicGraphNode *,const TSharedPtr<FDragDropOperation> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1002709"></a>

## SSchematicGraphNode::DECLARE_DELEGATE_TwoParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 61 · prototype

```
SSchematicGraphNode::DECLARE_DELEGATE_TwoParams(FOnEndDrag,SSchematicGraphNode *,const TSharedPtr<FDragDropOperation> &)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEndDrag,SSchematicGraphNode *,const TSharedPtr<FDragDropOperation> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1002710"></a>

## SSchematicGraphNode::DECLARE_DELEGATE_TwoParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 62 · prototype

```
SSchematicGraphNode::DECLARE_DELEGATE_TwoParams(FOnDrop,SSchematicGraphNode *,const FDragDropEvent &)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDrop,SSchematicGraphNode *,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1002711"></a>

## SSchematicGraphNode::SLATE_BEGIN_ARGS

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 64 · prototype

```
SSchematicGraphNode::SLATE_BEGIN_ARGS(SSchematicGraphNode)
```

[Одноимённые определения макроса](macros.md#macro-1806)

<a id="sym-1002712"></a>

## SSchematicGraphNode::SLATE_ARGUMENT

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 65 · prototype

```
SSchematicGraphNode::SLATE_ARGUMENT(const FSchematicGraphNode *,NodeData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1002713"></a>

## SSchematicGraphNode::ComputeDesiredSize

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 81 · prototype

```
FVector2D SSchematicGraphNode::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002367)

<a id="sym-1002714"></a>

## SSchematicGraphNode::OnPaint

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 82 · prototype

```
int32 SSchematicGraphNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002368)

<a id="sym-1002715"></a>

## SSchematicGraphNode::OnMouseEnter

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 84 · prototype

```
void SSchematicGraphNode::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002369)

<a id="sym-1002716"></a>

## SSchematicGraphNode::OnMouseLeave

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 85 · prototype

```
void SSchematicGraphNode::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002370)

<a id="sym-1002717"></a>

## SSchematicGraphNode::OnMouseButtonDown

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 86 · prototype

```
FReply SSchematicGraphNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002377)

<a id="sym-1002718"></a>

## SSchematicGraphNode::OnDragOver

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 87 · prototype

```
FReply SSchematicGraphNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002371)

<a id="sym-1002719"></a>

## SSchematicGraphNode::OnDragLeave

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 88 · prototype

```
void SSchematicGraphNode::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002372)

<a id="sym-1002720"></a>

## SSchematicGraphNode::OnDrop

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 89 · prototype

```
FReply SSchematicGraphNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002373)

<a id="sym-1002721"></a>

## SSchematicGraphNode::OnDragDetected

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 90 · prototype

```
FReply SSchematicGraphNode::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002375)

<a id="sym-1002722"></a>

## SSchematicGraphNode::GetNodeVisibility

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 92 · prototype

```
EVisibility SSchematicGraphNode::GetNodeVisibility() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002376)

<a id="sym-1002723"></a>

## SSchematicGraphNode::GetPosition2f

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 93 · prototype

```
FVector2f SSchematicGraphNode::GetPosition2f() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002378)

<a id="sym-1002724"></a>

## SSchematicGraphNode::EnablePositionAnimation

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 94 · prototype

```
void SSchematicGraphNode::EnablePositionAnimation(bool bEnabled=true)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002379)

<a id="sym-1002725"></a>

## SSchematicGraphNode::GetOriginalSize

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 96 · function

```
const FVector2d & SSchematicGraphNode::GetOriginalSize() const
```

Границы Ctags · строки 96–96

```
96 Возвращает OriginalSize
```

<a id="sym-1002726"></a>

## SSchematicGraphNode::GetNodeData

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 98 · function

```
const FSchematicGraphNode * SSchematicGraphNode::GetNodeData() const
```

Возвращает результат NodeData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает NodeData.Get()
```

<a id="sym-1002727"></a>

## SSchematicGraphNode::GetNodeData

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 99 · function

```
FSchematicGraphNode * SSchematicGraphNode::GetNodeData()
```

Возвращает результат NodeData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает NodeData.Get()
```

<a id="sym-1002728"></a>

## SSchematicGraphNode::GetGuid

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 100 · prototype

```
const FGuid SSchematicGraphNode::GetGuid() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002380)

<a id="sym-1002729"></a>

## SSchematicGraphNode::IsInteractive

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 101 · prototype

```
bool SSchematicGraphNode::IsInteractive() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002381)

<a id="sym-1002730"></a>

## SSchematicGraphNode::IsBeingDragged

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 103 · function

```
const bool SSchematicGraphNode::IsBeingDragged() const
```

AST · строки 103–103

```
103 Возвращает bIsBeingDragged
```

<a id="sym-1002731"></a>

## SSchematicGraphNode::IsFadedOut

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 104 · prototype

```
const bool SSchematicGraphNode::IsFadedOut() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002382)

<a id="sym-1002732"></a>

## SSchematicGraphPanel::DECLARE_DELEGATE_ThreeParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 143 · prototype

```
SSchematicGraphPanel::DECLARE_DELEGATE_ThreeParams(FOnNodeClicked,SSchematicGraphPanel *,SSchematicGraphNode *,const FPointerEvent &)
```

Явное объявление · строки 143–143

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNodeClicked,SSchematicGraphPanel *,SSchematicGraphNode *,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1002733"></a>

## SSchematicGraphPanel::DECLARE_DELEGATE_ThreeParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 144 · prototype

```
SSchematicGraphPanel::DECLARE_DELEGATE_ThreeParams(FOnBeginDrag,SSchematicGraphPanel *,SSchematicGraphNode *,const TSharedPtr<FDragDropOperation> &)
```

Явное объявление · строки 144–144

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeginDrag,SSchematicGraphPanel *,SSchematicGraphNode *,const TSharedPtr<FDragDropOperation> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1002734"></a>

## SSchematicGraphPanel::DECLARE_DELEGATE_ThreeParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 145 · prototype

```
SSchematicGraphPanel::DECLARE_DELEGATE_ThreeParams(FOnEndDrag,SSchematicGraphPanel *,SSchematicGraphNode *,const TSharedPtr<FDragDropOperation> &)
```

Явное объявление · строки 145–145

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEndDrag,SSchematicGraphPanel *,SSchematicGraphNode *,const TSharedPtr<FDragDropOperation> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1002735"></a>

## SSchematicGraphPanel::DECLARE_DELEGATE_TwoParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 146 · prototype

```
SSchematicGraphPanel::DECLARE_DELEGATE_TwoParams(FOnEnterDrag,SSchematicGraphPanel *,const TSharedPtr<FDragDropOperation> &)
```

Явное объявление · строки 146–146

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEnterDrag,SSchematicGraphPanel *,const TSharedPtr<FDragDropOperation> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1002736"></a>

## SSchematicGraphPanel::DECLARE_DELEGATE_TwoParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 147 · prototype

```
SSchematicGraphPanel::DECLARE_DELEGATE_TwoParams(FOnLeaveDrag,SSchematicGraphPanel *,const TSharedPtr<FDragDropOperation> &)
```

Явное объявление · строки 147–147

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLeaveDrag,SSchematicGraphPanel *,const TSharedPtr<FDragDropOperation> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1002737"></a>

## SSchematicGraphPanel::DECLARE_DELEGATE_ThreeParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 148 · prototype

```
SSchematicGraphPanel::DECLARE_DELEGATE_ThreeParams(FOnCancelDrag,SSchematicGraphPanel *,SSchematicGraphNode *,const TSharedPtr<FDragDropOperation> &)
```

Явное объявление · строки 148–148

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCancelDrag,SSchematicGraphPanel *,SSchematicGraphNode *,const TSharedPtr<FDragDropOperation> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1002738"></a>

## SSchematicGraphPanel::DECLARE_DELEGATE_ThreeParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 149 · prototype

```
SSchematicGraphPanel::DECLARE_DELEGATE_ThreeParams(FOnDrop,SSchematicGraphPanel *,SSchematicGraphNode *,const FDragDropEvent &)
```

Явное объявление · строки 149–149

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDrop,SSchematicGraphPanel *,SSchematicGraphNode *,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1002739"></a>

## SSchematicGraphPanel::SLATE_BEGIN_ARGS

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 151 · function

```
SSchematicGraphPanel::SLATE_BEGIN_ARGS(SSchematicGraphPanel)
```

AST · строки 151–152

```
152 Пустое тело функции.
```

<a id="sym-1002740"></a>

## SSchematicGraphPanel::~SSchematicGraphPanel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 178 · function

```
SSchematicGraphPanel::~SSchematicGraphPanel()
```

AST · строки 178–182

```
180 Вызывает OnNodeClickedDelegate.Unbind()
181 Вызывает OnDropDelegate.Unbind()
```

<a id="sym-1002741"></a>

## SSchematicGraphPanel::SetSchematicGraph

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 185 · function

```
void SSchematicGraphPanel::SetSchematicGraph(FSchematicGraphModel * InGraphData)
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1002742"></a>

## SSchematicGraphPanel::GetSchematicGraph

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 187 · function

```
const FSchematicGraphModel * SSchematicGraphPanel::GetSchematicGraph() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 187–187

```
187 Возвращает nullptr
```

<a id="sym-1002743"></a>

## SSchematicGraphPanel::GetSchematicGraph

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 189 · function

```
FSchematicGraphModel * SSchematicGraphPanel::GetSchematicGraph()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 189–189

```
189 Возвращает nullptr
```

<a id="sym-1002744"></a>

## SSchematicGraphPanel::SetSchematicGraphModel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 191 · prototype

```
void SSchematicGraphPanel::SetSchematicGraphModel(TWeakPtr<FSchematicGraphModel> InGraphData)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002383)

<a id="sym-1002745"></a>

## SSchematicGraphPanel::GetSchematicGraphModel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 192 · function

```
const TWeakPtr<const FSchematicGraphModel> SSchematicGraphPanel::GetSchematicGraphModel() const
```

AST · строки 192–192

```
192 Возвращает GraphDataWeak
```

<a id="sym-1002746"></a>

## SSchematicGraphPanel::GetSchematicGraphModel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 193 · function

```
TWeakPtr<FSchematicGraphModel> SSchematicGraphPanel::GetSchematicGraphModel()
```

AST · строки 193–193

```
193 Возвращает GraphDataWeak
```

<a id="sym-1002747"></a>

## SSchematicGraphPanel::Construct

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 194 · prototype

```
void SSchematicGraphPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002384)

<a id="sym-1002748"></a>

## SSchematicGraphPanel::RebuildPanel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 196 · prototype

```
void SSchematicGraphPanel::RebuildPanel()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002385)

<a id="sym-1002749"></a>

## SSchematicGraphPanel::AddNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 197 · prototype

```
void SSchematicGraphPanel::AddNode(const FSchematicGraphNode * InNodeToAdd)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002386)

<a id="sym-1002750"></a>

## SSchematicGraphPanel::RemoveNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 198 · prototype

```
void SSchematicGraphPanel::RemoveNode(const FSchematicGraphNode * InNodeToRemove)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002388)

<a id="sym-1002751"></a>

## SSchematicGraphPanel::FindNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 199 · prototype

```
const SSchematicGraphNode * SSchematicGraphPanel::FindNode(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002389)

<a id="sym-1002752"></a>

## SSchematicGraphPanel::FindNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 200 · prototype

```
SSchematicGraphNode * SSchematicGraphPanel::FindNode(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002390)

<a id="sym-1002753"></a>

## SSchematicGraphPanel::AddLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 201 · prototype

```
void SSchematicGraphPanel::AddLink(const FSchematicGraphLink * InLinkToAdd)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002391)

<a id="sym-1002754"></a>

## SSchematicGraphPanel::RemoveLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 202 · prototype

```
void SSchematicGraphPanel::RemoveLink(const FSchematicGraphLink * InLinkToRemove)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002392)

<a id="sym-1002755"></a>

## SSchematicGraphPanel::FindLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 203 · prototype

```
const FSchematicLinkWidgetInfo * SSchematicGraphPanel::FindLink(const FGuid & InGuid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1002756"></a>

## SSchematicGraphPanel::FindLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 204 · prototype

```
FSchematicLinkWidgetInfo * SSchematicGraphPanel::FindLink(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002394)

<a id="sym-1002757"></a>

## SSchematicGraphPanel::OnArrangeChildren

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 207 · prototype

```
void SSchematicGraphPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002395)

Комментарий исходника

```
SNodePanel interface
```

<a id="sym-1002758"></a>

## SSchematicGraphPanel::OnPaint

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 208 · prototype

```
int32 SSchematicGraphPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002396)

<a id="sym-1002759"></a>

## SSchematicGraphPanel::RemoveAllNodes

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 209 · prototype

```
void SSchematicGraphPanel::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002397)

<a id="sym-1002760"></a>

## SSchematicGraphPanel::OnMouseWheel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 210 · prototype

```
FReply SSchematicGraphPanel::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002398)

<a id="sym-1002761"></a>

## SSchematicGraphPanel::GetChild

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 213 · prototype

```
TSharedRef<SSchematicGraphNode> SSchematicGraphPanel::GetChild(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002399)

<a id="sym-1002762"></a>

## SSchematicGraphPanel::GetStatId

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 216 · prototype

```
TStatId SSchematicGraphPanel::GetStatId() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002400)

Комментарий исходника

```
FTickableEditorObject Interface
```

<a id="sym-1002763"></a>

## SSchematicGraphPanel::Tick

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 217 · prototype

```
void SSchematicGraphPanel::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002402)

<a id="sym-1002764"></a>

## SSchematicGraphPanel::Tick

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 218 · prototype

```
void SSchematicGraphPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002403)

<a id="sym-1002765"></a>

## SSchematicGraphPanel::IsTickable

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 219 · function

```
bool SSchematicGraphPanel::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–219

```
219 Возвращает true
```

<a id="sym-1002766"></a>

## SSchematicGraphPanel::ToggleVisibility

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 222 · prototype

```
void SSchematicGraphPanel::ToggleVisibility()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002404)

<a id="sym-1002767"></a>

## SSchematicGraphPanel::OnNodeClicked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 223 · prototype

```
void SSchematicGraphPanel::OnNodeClicked(SSchematicGraphNode * Node,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002405)

<a id="sym-1002768"></a>

## SSchematicGraphPanel::OnBeginDragEvent

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 224 · prototype

```
void SSchematicGraphPanel::OnBeginDragEvent(SSchematicGraphNode * Node,const TSharedPtr<FDragDropOperation> & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002406)

<a id="sym-1002769"></a>

## SSchematicGraphPanel::OnEndDragEvent

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 225 · prototype

```
void SSchematicGraphPanel::OnEndDragEvent(SSchematicGraphNode * Node,const TSharedPtr<FDragDropOperation> & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002407)

<a id="sym-1002770"></a>

## SSchematicGraphPanel::OnEnterDragEvent

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 226 · prototype

```
void SSchematicGraphPanel::OnEnterDragEvent(const TSharedPtr<FDragDropOperation> & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002408)

<a id="sym-1002771"></a>

## SSchematicGraphPanel::OnLeaveDragEvent

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 227 · prototype

```
void SSchematicGraphPanel::OnLeaveDragEvent(const TSharedPtr<FDragDropOperation> & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002409)

<a id="sym-1002772"></a>

## SSchematicGraphPanel::OnCancelDragEvent

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 228 · prototype

```
void SSchematicGraphPanel::OnCancelDragEvent(SSchematicGraphNode * Node,const TSharedPtr<FDragDropOperation> & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002410)

<a id="sym-1002773"></a>

## SSchematicGraphPanel::OnDropEvent

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 229 · prototype

```
void SSchematicGraphPanel::OnDropEvent(SSchematicGraphNode * Node,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002411)

<a id="sym-1002774"></a>

## SSchematicGraphPanel::HandleNodeDragDetected

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 230 · prototype

```
FReply SSchematicGraphPanel::HandleNodeDragDetected(FGuid Guid,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002412)

<a id="sym-1002775"></a>

## SSchematicGraphPanel::GetPositionForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 232 · prototype

```
FVector2d SSchematicGraphPanel::GetPositionForNode(FGuid InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002413)

<a id="sym-1002776"></a>

## SSchematicGraphPanel::GetColorForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 233 · prototype

```
FLinearColor SSchematicGraphPanel::GetColorForNode(FGuid InNodeGuid,int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002414)

<a id="sym-1002777"></a>

## SSchematicGraphPanel::GetToolTipForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 234 · prototype

```
FText SSchematicGraphPanel::GetToolTipForNode(FGuid InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002415)

<a id="sym-1002778"></a>

## SSchematicGraphPanel::GetScaleForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 235 · prototype

```
float SSchematicGraphPanel::GetScaleForNode(FGuid InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002416)

<a id="sym-1002779"></a>

## SSchematicGraphPanel::AdjustPositionWithDPIScale

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 236 · prototype

```
void SSchematicGraphPanel::AdjustPositionWithDPIScale(FVector2d & InOutPosition,bool bInverse=false) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002417)

<a id="sym-1002780"></a>

## SSchematicGraphPanel::IsAutoGroupingEnabled

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 238 · prototype

```
bool SSchematicGraphPanel::IsAutoGroupingEnabled() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002418)

<a id="sym-1002781"></a>

## SSchematicGraphPanel::GetAutoGroupingDistance

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 239 · prototype

```
float SSchematicGraphPanel::GetAutoGroupingDistance() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002419)

<a id="sym-1002782"></a>

## SSchematicGraphPanel::IsAutoScaleEnabledForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 241 · prototype

```
bool SSchematicGraphPanel::IsAutoScaleEnabledForNode(FGuid InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002420)

<a id="sym-1002783"></a>

## SSchematicGraphPanel::GetMinimumLinkDistanceForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 242 · prototype

```
float SSchematicGraphPanel::GetMinimumLinkDistanceForNode(FGuid InLinkGuid,bool bIncludeScale=true) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002421)

<a id="sym-1002784"></a>

## SSchematicGraphPanel::OnNodeClicked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 244 · function

```
FOnNodeClicked & SSchematicGraphPanel::OnNodeClicked()
```

Границы Ctags · строки 244–244

```
244 Возвращает OnNodeClickedDelegate
```

<a id="sym-1002785"></a>

## SSchematicGraphPanel::OnBeginDrag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 245 · function

```
FOnBeginDrag & SSchematicGraphPanel::OnBeginDrag()
```

Границы Ctags · строки 245–245

```
245 Возвращает OnBeginDragDelegate
```

<a id="sym-1002786"></a>

## SSchematicGraphPanel::OnEndDrag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 246 · function

```
FOnEndDrag & SSchematicGraphPanel::OnEndDrag()
```

Границы Ctags · строки 246–246

```
246 Возвращает OnEndDragDelegate
```

<a id="sym-1002787"></a>

## SSchematicGraphPanel::OnEnterDrag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 247 · function

```
FOnEnterDrag & SSchematicGraphPanel::OnEnterDrag()
```

Границы Ctags · строки 247–247

```
247 Возвращает OnEnterDragDelegate
```

<a id="sym-1002788"></a>

## SSchematicGraphPanel::OnLeaveDrag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 248 · function

```
FOnLeaveDrag & SSchematicGraphPanel::OnLeaveDrag()
```

Границы Ctags · строки 248–248

```
248 Возвращает OnLeaveDragDelegate
```

<a id="sym-1002789"></a>

## SSchematicGraphPanel::OnCancelDrag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 249 · function

```
FOnCancelDrag & SSchematicGraphPanel::OnCancelDrag()
```

Границы Ctags · строки 249–249

```
249 Возвращает OnCancelDragDelegate
```

<a id="sym-1002790"></a>

## SSchematicGraphPanel::OnAcceptDrop

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 250 · function

```
FOnDrop & SSchematicGraphPanel::OnAcceptDrop()
```

Границы Ctags · строки 250–250

```
250 Возвращает OnDropDelegate
```

<a id="sym-1002791"></a>

## SSchematicGraphPanel::GetNodeLabelOffset

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 252 · function

```
const FVector2d & SSchematicGraphPanel::GetNodeLabelOffset() const
```

Границы Ctags · строки 252–252

```
252 Возвращает NodeLabelOffset
```

<a id="sym-1002792"></a>

## SSchematicGraphPanel::IncrementNodeLabelOffset

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 253 · prototype

```
void SSchematicGraphPanel::IncrementNodeLabelOffset(const FVector2d & InOffset)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002422)

<a id="sym-1002793"></a>

## SSchematicGraphPanel::UpdatePerNodeCaches

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 257 · prototype

```
void SSchematicGraphPanel::UpdatePerNodeCaches(bool bRemoveNodesFromAutoGroups)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002423)

<a id="sym-1002794"></a>

## SSchematicGraphPanel::UpdateAutoGroupingForNodes

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 258 · prototype

```
void SSchematicGraphPanel::UpdateAutoGroupingForNodes()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002424)

<a id="sym-1002795"></a>

## SSchematicGraphPanel::UpdateAutoScalingForNodes

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 259 · prototype

```
void SSchematicGraphPanel::UpdateAutoScalingForNodes()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002426)

<a id="sym-1002796"></a>

## SSchematicGraphPanel::FPerNodeCache::FPerNodeCache

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SSchematicGraphPanel.h, строка 281 · function

```
SSchematicGraphPanel::FPerNodeCache::FPerNodeCache()
```

AST · строки 281–289

```
282 Инициализирует — : Guid() , Label() , bHasParent(false) , Visibility(ESchematicGraphVisibility::Visible) , bIsAutoScaling(false) , Position(FVector2d::ZeroVector) , Radius(0.0)
289 Пустое тело функции.
```

<a id="sym-1002797"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphDefines.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSchematicGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1002798"></a>

## DECLARE_EVENT_TwoParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphDefines.h, строка 26 · prototype

```
DECLARE_EVENT_TwoParams(FSchematicGraph,FOnSchematicGraphTagAdded,const FSchematicGraphNode *,const FSchematicGraphTag *)
```

Явное объявление · строки 26–26

```
Объявляет событие. Аргументы объявления — (FSchematicGraph,FOnSchematicGraphTagAdded,const FSchematicGraphNode *,const FSchematicGraphTag *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1002799"></a>

## DECLARE_EVENT_TwoParams

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphDefines.h, строка 27 · prototype

```
DECLARE_EVENT_TwoParams(FSchematicGraph,FOnTagRemoved,const FSchematicGraphNode *,const FSchematicGraphTag *)
```

Явное объявление · строки 27–27

```
Объявляет событие. Аргументы объявления — (FSchematicGraph,FOnTagRemoved,const FSchematicGraphNode *,const FSchematicGraphTag *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1002800"></a>

## DECLARE_EVENT_OneParam

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphDefines.h, строка 28 · prototype

```
DECLARE_EVENT_OneParam(FSchematicGraph,FOnSchematicGraphNodeAdded,const FSchematicGraphNode *)
```

Явное объявление · строки 28–28

```
Объявляет событие. Аргументы объявления — (FSchematicGraph,FOnSchematicGraphNodeAdded,const FSchematicGraphNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1002801"></a>

## DECLARE_EVENT_OneParam

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphDefines.h, строка 29 · prototype

```
DECLARE_EVENT_OneParam(FSchematicGraph,FOnNodeRemoved,const FSchematicGraphNode *)
```

Явное объявление · строки 29–29

```
Объявляет событие. Аргументы объявления — (FSchematicGraph,FOnNodeRemoved,const FSchematicGraphNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1002802"></a>

## DECLARE_EVENT_OneParam

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphDefines.h, строка 30 · prototype

```
DECLARE_EVENT_OneParam(FSchematicGraph,FOnSchematicGraphLinkAdded,const FSchematicGraphLink *)
```

Явное объявление · строки 30–30

```
Объявляет событие. Аргументы объявления — (FSchematicGraph,FOnSchematicGraphLinkAdded,const FSchematicGraphLink *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1002803"></a>

## DECLARE_EVENT_OneParam

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphDefines.h, строка 31 · prototype

```
DECLARE_EVENT_OneParam(FSchematicGraph,FOnLinkRemoved,const FSchematicGraphLink *)
```

Явное объявление · строки 31–31

```
Объявляет событие. Аргументы объявления — (FSchematicGraph,FOnLinkRemoved,const FSchematicGraphLink *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1002804"></a>

## DECLARE_EVENT

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphDefines.h, строка 32 · prototype

```
DECLARE_EVENT(FSchematicGraph,FOnGraphReset)
```

Явное объявление · строки 32–32

```
Объявляет событие. Аргументы объявления — (FSchematicGraph,FOnGraphReset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1002805"></a>

## FSchematicGraphLink::SCHEMATICGRAPHELEMENT_BODY_BASE

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 15 · function

```
FSchematicGraphLink::SCHEMATICGRAPHELEMENT_BODY_BASE(FSchematicGraphLink) const
```

Границы Ctags · строки 15–17

```
17 Возвращает Guid
```

<a id="sym-1002806"></a>

## FSchematicGraphLink::GetLinkHash

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 18 · function

```
uint32 FSchematicGraphLink::GetLinkHash(const FGuid & InSourceNodeGuid,const FGuid & InTargetNodeGuid)
```

AST · строки 18–21

```
20 Возвращает HashCombine(GetTypeHash(InSourceNodeGuid), GetTypeHash(InTargetNodeGuid))
```

<a id="sym-1002807"></a>

## FSchematicGraphLink::GetLinkHash

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 22 · function

```
uint32 FSchematicGraphLink::GetLinkHash() const
```

Возвращает результат GetLinkHash с аргументами SourceNodeGuid, TargetNodeGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает GetLinkHash(SourceNodeGuid, TargetNodeGuid)
```

<a id="sym-1002808"></a>

## FSchematicGraphLink::GetSourceNodeGuid

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 23 · function

```
const FGuid & FSchematicGraphLink::GetSourceNodeGuid() const
```

Границы Ctags · строки 23–23

```
23 Возвращает SourceNodeGuid
```

<a id="sym-1002809"></a>

## FSchematicGraphLink::GetTargetNodeGuid

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 24 · function

```
const FGuid & FSchematicGraphLink::GetTargetNodeGuid() const
```

Границы Ctags · строки 24–24

```
24 Возвращает TargetNodeGuid
```

<a id="sym-1002810"></a>

## FSchematicGraphLink::GetMinimum

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 25 · function

```
float FSchematicGraphLink::GetMinimum() const
```

AST · строки 25–25

```
25 Возвращает Minimum
```

<a id="sym-1002811"></a>

## FSchematicGraphLink::GetMaximum

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 26 · function

```
float FSchematicGraphLink::GetMaximum() const
```

AST · строки 26–26

```
26 Возвращает Maximum
```

<a id="sym-1002812"></a>

## FSchematicGraphLink::GetSourceNodeOffset

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 27 · function

```
FVector2d FSchematicGraphLink::GetSourceNodeOffset() const
```

AST · строки 27–27

```
27 Возвращает SourceNodeOffset
```

<a id="sym-1002813"></a>

## FSchematicGraphLink::GetTargetNodeOffset

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 28 · function

```
FVector2d FSchematicGraphLink::GetTargetNodeOffset() const
```

AST · строки 28–28

```
28 Возвращает TargetNodeOffset
```

<a id="sym-1002814"></a>

## FSchematicGraphLink::GetColor

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 29 · function

```
FLinearColor FSchematicGraphLink::GetColor() const
```

AST · строки 29–29

```
29 Возвращает Color
```

<a id="sym-1002815"></a>

## FSchematicGraphLink::GetThickness

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 30 · function

```
float FSchematicGraphLink::GetThickness() const
```

AST · строки 30–30

```
30 Возвращает Thickness
```

<a id="sym-1002816"></a>

## FSchematicGraphLink::GetBrush

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 31 · function

```
const FSlateBrush * FSchematicGraphLink::GetBrush() const
```

AST · строки 31–31

```
31 Возвращает Brush
```

<a id="sym-1002817"></a>

## FSchematicGraphLink::GetToolTip

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 32 · function

```
const FText & FSchematicGraphLink::GetToolTip() const
```

Границы Ctags · строки 32–32

```
32 Возвращает ToolTip
```

<a id="sym-1002818"></a>

## FSchematicGraphLink::GetVisibility

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 33 · function

```
ESchematicGraphVisibility::Type FSchematicGraphLink::GetVisibility() const
```

AST · строки 33–33

```
33 Возвращает Visibility
```

<a id="sym-1002819"></a>

## FSchematicGraphLink::SetVisibility

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphLink.h, строка 34 · function

```
void FSchematicGraphLink::SetVisibility(ESchematicGraphVisibility::Type InVisibility)
```

Выполняет присваивание Visibility из InVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в Visibility значение InVisibility
```

<a id="sym-1002820"></a>

## FSchematicGraphModel::SCHEMATICGRAPHELEMENT_BODY_BASE

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 17 · prototype

```
FSchematicGraphModel::SCHEMATICGRAPHELEMENT_BODY_BASE(FSchematicGraphModel)
```

[Одноимённые определения макроса](macros.md#macro-1761)

<a id="sym-1002821"></a>

## FSchematicGraphModel::ApplyToPanel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 20 · function

```
void FSchematicGraphModel::ApplyToPanel(SSchematicGraphPanel * InPanel)
```

Границы Ctags · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1002822"></a>

## FSchematicGraphModel::AddNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 23 · function

```
NodeType * FSchematicGraphModel::AddNode(bool bNotify=true)
```

AST · строки 23–35

```
25 Объявляет — const TSharedPtr<FSchematicGraphNode> NewNode = MakeShareable(new NodeType);
26 Записывает в NewNode->Model значение this
27 Вызывает Nodes.Add(NewNode)
28 Вызывает NodeByGuid.Add(NewNode->GetGuid(), NewNode)
30 Если (bNotify && OnNodeAddedDelegate.IsBound())
32   Вызывает OnNodeAddedDelegate.Broadcast(NewNode.Get())
34 Возвращает static_cast<NodeType*>(NewNode.Get())
```

<a id="sym-1002823"></a>

## FSchematicGraphModel::FindNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 38 · function

```
const NodeType * FSchematicGraphModel::FindNode(const FGuid & InNodeGuid) const
```

AST · строки 38–45

```
40 Если (const TSharedPtr<FSchematicGraphNode>* ExistingNode = NodeByGuid.Find(InNodeGuid))
42   Возвращает Cast<NodeType>(ExistingNode->Get())
43 Операция — ;
44 Возвращает nullptr
```

<a id="sym-1002824"></a>

## FSchematicGraphModel::FindNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 48 · function

```
NodeType * FSchematicGraphModel::FindNode(const FGuid & InNodeGuid)
```

AST · строки 48–52

```
50 Объявляет — const FSchematicGraphModel* ConstThis = this;
51 Возвращает const_cast<NodeType*>(ConstThis->FindNode<NodeType>(InNodeGuid))
```

<a id="sym-1002825"></a>

## FSchematicGraphModel::FindNodeChecked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 55 · function

```
const NodeType * FSchematicGraphModel::FindNodeChecked(const FGuid & InNodeGuid) const
```

AST · строки 55–63

```
57 Если (const TSharedPtr<FSchematicGraphNode>* ExistingNode = NodeByGuid.Find(InNodeGuid))
59   Вызывает check(ExistingNode->Get()->IsA(NodeType::Type))
60   Возвращает static_cast<NodeType*>(ExistingNode->Get())
61 Операция — ;
62 Возвращает nullptr
```

<a id="sym-1002826"></a>

## FSchematicGraphModel::FindNodeChecked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 66 · function

```
NodeType * FSchematicGraphModel::FindNodeChecked(const FGuid & InNodeGuid)
```

AST · строки 66–70

```
68 Объявляет — const FSchematicGraphModel* ConstThis = this;
69 Возвращает const_cast<NodeType*>(ConstThis->FindNodeChecked<NodeType>(InNodeGuid))
```

<a id="sym-1002827"></a>

## FSchematicGraphModel::RemoveNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 72 · prototype

```
bool FSchematicGraphModel::RemoveNode(const FGuid & InNodeGuid)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002428)

<a id="sym-1002828"></a>

## FSchematicGraphModel::SetParentNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 74 · prototype

```
bool FSchematicGraphModel::SetParentNode(const FGuid & InChildNodeGuid,const FGuid & InParentNodeGuid,bool bUpdateGroupNode=true)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002430)

<a id="sym-1002829"></a>

## FSchematicGraphModel::SetParentNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 75 · prototype

```
bool FSchematicGraphModel::SetParentNode(const FSchematicGraphNode * InChildNode,const FSchematicGraphNode * InParentNode,bool bUpdateGroupNode=true)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002431)

<a id="sym-1002830"></a>

## FSchematicGraphModel::RemoveFromParentNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 76 · prototype

```
bool FSchematicGraphModel::RemoveFromParentNode(const FGuid & InChildNodeGuid,bool bUpdateGroupNode=true)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002432)

<a id="sym-1002831"></a>

## FSchematicGraphModel::RemoveFromParentNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 77 · prototype

```
bool FSchematicGraphModel::RemoveFromParentNode(const FSchematicGraphNode * InChildNode,bool bUpdateGroupNode=true)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002433)

<a id="sym-1002832"></a>

## FSchematicGraphModel::GetNodes

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 79 · function

```
const TArray<TSharedPtr<FSchematicGraphNode>> & FSchematicGraphModel::GetNodes() const
```

Границы Ctags · строки 79–79

```
79 Возвращает Nodes
```

<a id="sym-1002833"></a>

## FSchematicGraphModel::GetPositionForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 81 · prototype

```
FVector2d FSchematicGraphModel::GetPositionForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002434)

<a id="sym-1002834"></a>

## FSchematicGraphModel::GetPositionForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 82 · prototype

```
FVector2d FSchematicGraphModel::GetPositionForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002435)

<a id="sym-1002835"></a>

## FSchematicGraphModel::GetPositionOffsetForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 83 · prototype

```
FVector2d FSchematicGraphModel::GetPositionOffsetForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002436)

<a id="sym-1002836"></a>

## FSchematicGraphModel::GetPositionOffsetForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 84 · prototype

```
FVector2d FSchematicGraphModel::GetPositionOffsetForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002437)

<a id="sym-1002837"></a>

## FSchematicGraphModel::GetPositionAnimationEnabledForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 85 · prototype

```
bool FSchematicGraphModel::GetPositionAnimationEnabledForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002438)

<a id="sym-1002838"></a>

## FSchematicGraphModel::GetPositionAnimationEnabledForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 86 · prototype

```
bool FSchematicGraphModel::GetPositionAnimationEnabledForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002439)

<a id="sym-1002839"></a>

## FSchematicGraphModel::GetSizeForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 87 · prototype

```
FVector2d FSchematicGraphModel::GetSizeForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002440)

<a id="sym-1002840"></a>

## FSchematicGraphModel::GetSizeForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 88 · prototype

```
FVector2d FSchematicGraphModel::GetSizeForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002441)

<a id="sym-1002841"></a>

## FSchematicGraphModel::GetScaleForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 89 · prototype

```
float FSchematicGraphModel::GetScaleForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002442)

<a id="sym-1002842"></a>

## FSchematicGraphModel::GetScaleForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 90 · prototype

```
float FSchematicGraphModel::GetScaleForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002443)

<a id="sym-1002843"></a>

## FSchematicGraphModel::GetScaleOffsetForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 91 · prototype

```
float FSchematicGraphModel::GetScaleOffsetForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002444)

<a id="sym-1002844"></a>

## FSchematicGraphModel::GetScaleOffsetForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 92 · prototype

```
float FSchematicGraphModel::GetScaleOffsetForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002445)

<a id="sym-1002845"></a>

## FSchematicGraphModel::GetMinimumLinkDistanceForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 93 · prototype

```
float FSchematicGraphModel::GetMinimumLinkDistanceForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002446)

<a id="sym-1002846"></a>

## FSchematicGraphModel::GetMinimumLinkDistanceForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 94 · prototype

```
float FSchematicGraphModel::GetMinimumLinkDistanceForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002447)

<a id="sym-1002847"></a>

## FSchematicGraphModel::IsAutoScaleEnabledForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 95 · prototype

```
bool FSchematicGraphModel::IsAutoScaleEnabledForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002448)

<a id="sym-1002848"></a>

## FSchematicGraphModel::IsAutoScaleEnabledForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 96 · prototype

```
bool FSchematicGraphModel::IsAutoScaleEnabledForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002449)

<a id="sym-1002849"></a>

## FSchematicGraphModel::GetNumLayersForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 97 · prototype

```
int32 FSchematicGraphModel::GetNumLayersForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002450)

<a id="sym-1002850"></a>

## FSchematicGraphModel::GetNumLayersForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 98 · prototype

```
int32 FSchematicGraphModel::GetNumLayersForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002451)

<a id="sym-1002851"></a>

## FSchematicGraphModel::GetColorForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 99 · prototype

```
FLinearColor FSchematicGraphModel::GetColorForNode(const FGuid & InNodeGuid,int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002452)

<a id="sym-1002852"></a>

## FSchematicGraphModel::GetColorForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 100 · prototype

```
FLinearColor FSchematicGraphModel::GetColorForNode(const FSchematicGraphNode * InNode,int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002453)

<a id="sym-1002853"></a>

## FSchematicGraphModel::GetBrushForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 101 · prototype

```
const FSlateBrush * FSchematicGraphModel::GetBrushForNode(const FGuid & InNodeGuid,int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002454)

<a id="sym-1002854"></a>

## FSchematicGraphModel::GetBrushForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 102 · prototype

```
const FSlateBrush * FSchematicGraphModel::GetBrushForNode(const FSchematicGraphNode * InNode,int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002455)

<a id="sym-1002855"></a>

## FSchematicGraphModel::GetToolTipForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 103 · prototype

```
FText FSchematicGraphModel::GetToolTipForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002456)

<a id="sym-1002856"></a>

## FSchematicGraphModel::GetToolTipForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 104 · prototype

```
FText FSchematicGraphModel::GetToolTipForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002457)

<a id="sym-1002857"></a>

## FSchematicGraphModel::GetVisibilityForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 105 · prototype

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002458)

<a id="sym-1002858"></a>

## FSchematicGraphModel::GetVisibilityForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 106 · prototype

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002459)

<a id="sym-1002859"></a>

## FSchematicGraphModel::GetVisibilityForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 107 · prototype

```
TOptional<ESchematicGraphVisibility::Type> FSchematicGraphModel::GetVisibilityForChildNode(const FGuid & InParentNodeGuid,const FGuid & InChildNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002460)

<a id="sym-1002860"></a>

## FSchematicGraphModel::GetVisibilityForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 108 · prototype

```
TOptional<ESchematicGraphVisibility::Type> FSchematicGraphModel::GetVisibilityForChildNode(const FSchematicGraphNode * InParentNode,const FSchematicGraphNode * InChildNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002461)

<a id="sym-1002861"></a>

## FSchematicGraphModel::GetPositionForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 109 · prototype

```
TOptional<FVector2d> FSchematicGraphModel::GetPositionForChildNode(const FGuid & InParentNodeGuid,const FGuid & InChildNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002462)

<a id="sym-1002862"></a>

## FSchematicGraphModel::GetPositionForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 110 · prototype

```
TOptional<FVector2d> FSchematicGraphModel::GetPositionForChildNode(const FSchematicGraphNode * InParentNode,const FSchematicGraphNode * InChildNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002463)

<a id="sym-1002863"></a>

## FSchematicGraphModel::GetScaleForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 111 · prototype

```
TOptional<float> FSchematicGraphModel::GetScaleForChildNode(const FGuid & InParentNodeGuid,const FGuid & InChildNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002464)

<a id="sym-1002864"></a>

## FSchematicGraphModel::GetScaleForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 112 · prototype

```
TOptional<float> FSchematicGraphModel::GetScaleForChildNode(const FSchematicGraphNode * InParentNode,const FSchematicGraphNode * InChildNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002465)

<a id="sym-1002865"></a>

## FSchematicGraphModel::GetInteractivityForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 113 · prototype

```
TOptional<bool> FSchematicGraphModel::GetInteractivityForChildNode(const FGuid & InParentNodeGuid,const FGuid & InChildNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002466)

<a id="sym-1002866"></a>

## FSchematicGraphModel::GetInteractivityForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 114 · prototype

```
TOptional<bool> FSchematicGraphModel::GetInteractivityForChildNode(const FSchematicGraphNode * InParentNode,const FSchematicGraphNode * InChildNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002467)

<a id="sym-1002867"></a>

## FSchematicGraphModel::IsDragSupportedForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 115 · prototype

```
bool FSchematicGraphModel::IsDragSupportedForNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002468)

<a id="sym-1002868"></a>

## FSchematicGraphModel::IsDragSupportedForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 116 · prototype

```
bool FSchematicGraphModel::IsDragSupportedForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002469)

<a id="sym-1002869"></a>

## FSchematicGraphModel::GetContextMenuForNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 117 · prototype

```
bool FSchematicGraphModel::GetContextMenuForNode(const FSchematicGraphNode * InNode,FMenuBuilder & OutMenu) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002470)

<a id="sym-1002870"></a>

## FSchematicGraphModel::GetSelectedNodes

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 118 · prototype

```
const TArray<TSharedPtr<FSchematicGraphNode>> FSchematicGraphModel::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002471)

<a id="sym-1002871"></a>

## FSchematicGraphModel::ClearSelection

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 119 · prototype

```
void FSchematicGraphModel::ClearSelection()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002473)

<a id="sym-1002872"></a>

## FSchematicGraphModel::GetBackgroundColorForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 121 · prototype

```
FLinearColor FSchematicGraphModel::GetBackgroundColorForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002474)

<a id="sym-1002873"></a>

## FSchematicGraphModel::GetBackgroundColorForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 122 · prototype

```
FLinearColor FSchematicGraphModel::GetBackgroundColorForTag(const FSchematicGraphTag * InTag) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002475)

<a id="sym-1002874"></a>

## FSchematicGraphModel::GetForegroundColorForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 123 · prototype

```
FLinearColor FSchematicGraphModel::GetForegroundColorForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002476)

<a id="sym-1002875"></a>

## FSchematicGraphModel::GetForegroundColorForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 124 · prototype

```
FLinearColor FSchematicGraphModel::GetForegroundColorForTag(const FSchematicGraphTag * InTag) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002477)

<a id="sym-1002876"></a>

## FSchematicGraphModel::GetLabelColorForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 125 · prototype

```
FLinearColor FSchematicGraphModel::GetLabelColorForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002478)

<a id="sym-1002877"></a>

## FSchematicGraphModel::GetLabelColorForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 126 · prototype

```
FLinearColor FSchematicGraphModel::GetLabelColorForTag(const FSchematicGraphTag * InTag) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002479)

<a id="sym-1002878"></a>

## FSchematicGraphModel::GetBackgroundBrushForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 127 · prototype

```
const FSlateBrush * FSchematicGraphModel::GetBackgroundBrushForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002480)

<a id="sym-1002879"></a>

## FSchematicGraphModel::GetBackgroundBrushForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 128 · prototype

```
const FSlateBrush * FSchematicGraphModel::GetBackgroundBrushForTag(const FSchematicGraphTag * InTag) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002481)

<a id="sym-1002880"></a>

## FSchematicGraphModel::GetForegroundBrushForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 129 · prototype

```
const FSlateBrush * FSchematicGraphModel::GetForegroundBrushForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002482)

<a id="sym-1002881"></a>

## FSchematicGraphModel::GetForegroundBrushForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 130 · prototype

```
const FSlateBrush * FSchematicGraphModel::GetForegroundBrushForTag(const FSchematicGraphTag * InTag) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002483)

<a id="sym-1002882"></a>

## FSchematicGraphModel::GetLabelForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 131 · prototype

```
const FText FSchematicGraphModel::GetLabelForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002484)

<a id="sym-1002883"></a>

## FSchematicGraphModel::GetLabelForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 132 · prototype

```
const FText FSchematicGraphModel::GetLabelForTag(const FSchematicGraphTag * InTag) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002485)

<a id="sym-1002884"></a>

## FSchematicGraphModel::GetToolTipForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 133 · prototype

```
const FText FSchematicGraphModel::GetToolTipForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002486)

<a id="sym-1002885"></a>

## FSchematicGraphModel::GetToolTipForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 134 · prototype

```
const FText FSchematicGraphModel::GetToolTipForTag(const FSchematicGraphTag * InTag) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002487)

<a id="sym-1002886"></a>

## FSchematicGraphModel::GetVisibilityForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 135 · prototype

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForTag(const FGuid & InNodeGuid,const FGuid & InTagGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002488)

<a id="sym-1002887"></a>

## FSchematicGraphModel::GetVisibilityForTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 136 · prototype

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForTag(const FSchematicGraphTag * InTag) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002489)

<a id="sym-1002888"></a>

## FSchematicGraphModel::AddLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 139 · function

```
LinkType * FSchematicGraphModel::AddLink(const FGuid & InSourceNodeGuid,const FGuid & InTargetNodeGuid,bool bNotify=true)
```

AST · строки 139–156

```
141 Объявляет — const TSharedPtr<FSchematicGraphLink> NewLink = MakeShareable(new LinkType);
142 Записывает в NewLink->Model значение this
143 Записывает в NewLink->SourceNodeGuid значение InSourceNodeGuid
144 Записывает в NewLink->TargetNodeGuid значение InTargetNodeGuid
145 Вызывает Links.Add(NewLink)
146 Вызывает LinkByGuid.Add(NewLink->GetGuid(), NewLink)
147 Вызывает LinkByHash.Add(NewLink->GetLinkHash(), NewLink)
148 Вызывает NodeGuidToLinkGuids.FindOrAdd(InSourceNodeGuid).Get<0>().Add(NewLink->GetGuid())
149 Вызывает NodeGuidToLinkGuids.FindOrAdd(InTargetNodeGuid).Get<1>().Add(NewLink->GetGuid())
151 Если (bNotify && OnLinkAddedDelegate.IsBound())
153   Вызывает OnLinkAddedDelegate.Broadcast(NewLink.Get())
155 Возвращает static_cast<LinkType*>(NewLink.Get())
```

<a id="sym-1002889"></a>

## FSchematicGraphModel::FindLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 159 · function

```
const LinkType * FSchematicGraphModel::FindLink(const FGuid & InLinkGuid) const
```

AST · строки 159–166

```
161 Если (const TSharedPtr<FSchematicGraphLink>* ExistingLink = LinkByGuid.Find(InLinkGuid))
163   Возвращает Cast<LinkType>(ExistingLink->Get())
164 Операция — ;
165 Возвращает nullptr
```

<a id="sym-1002890"></a>

## FSchematicGraphModel::FindLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 169 · function

```
LinkType * FSchematicGraphModel::FindLink(const FGuid & InLinkGuid)
```

AST · строки 169–173

```
171 Объявляет — const FSchematicGraphModel* ConstThis = this;
172 Возвращает const_cast<LinkType*>(ConstThis->FindLink<LinkType>(InLinkGuid))
```

<a id="sym-1002891"></a>

## FSchematicGraphModel::FindLinkChecked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 176 · function

```
const LinkType * FSchematicGraphModel::FindLinkChecked(const FGuid & InLinkGuid) const
```

AST · строки 176–184

```
178 Если (const TSharedPtr<FSchematicGraphLink>* ExistingLink = LinkByGuid.Find(InLinkGuid))
180   Вызывает check(ExistingLink->Get()->IsA(LinkType::Type))
181   Возвращает static_cast<LinkType*>(ExistingLink->Get())
182 Операция — ;
183 Возвращает nullptr
```

<a id="sym-1002892"></a>

## FSchematicGraphModel::FindLinkChecked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 187 · function

```
LinkType * FSchematicGraphModel::FindLinkChecked(const FGuid & InLinkGuid)
```

AST · строки 187–191

```
189 Объявляет — const FSchematicGraphModel* ConstThis = this;
190 Возвращает const_cast<LinkType*>(ConstThis->FindLinkChecked<LinkType>(InLinkGuid))
```

<a id="sym-1002893"></a>

## FSchematicGraphModel::FindLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 194 · function

```
const LinkType * FSchematicGraphModel::FindLink(const FGuid & InSourceNodeGuid,const FGuid & InTargetNodeGuid) const
```

AST · строки 194–202

```
196 Объявляет — const uint32 LinkHash = FSchematicGraphLink::GetLinkHash(InSourceNodeGuid, InTargetNodeGuid);
197 Если (const TSharedPtr<FSchematicGraphLink>* ExistingLink = LinkByHash.Find(LinkHash))
199   Возвращает Cast<LinkType>(ExistingLink->Get())
200 Операция — ;
201 Возвращает nullptr
```

<a id="sym-1002894"></a>

## FSchematicGraphModel::FindLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 205 · function

```
LinkType * FSchematicGraphModel::FindLink(const FGuid & InSourceNodeGuid,const FGuid & InTargetNodeGuid)
```

AST · строки 205–209

```
207 Объявляет — const FSchematicGraphModel* ConstThis = this;
208 Возвращает const_cast<LinkType*>(ConstThis->FindLink<LinkType>(InSourceNodeGuid, InTargetNodeGuid))
```

<a id="sym-1002895"></a>

## FSchematicGraphModel::FindLinkChecked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 212 · function

```
const LinkType * FSchematicGraphModel::FindLinkChecked(const FGuid & InSourceNodeGuid,const FGuid & InTargetNodeGuid) const
```

AST · строки 212–221

```
214 Объявляет — const uint32 LinkHash = FSchematicGraphLink::GetLinkHash(InSourceNodeGuid, InTargetNodeGuid);
215 Если (const TSharedPtr<FSchematicGraphLink>* ExistingLink = LinkByHash.Find(LinkHash))
217   Вызывает check(ExistingLink->Get()->IsA(LinkType::Type))
218   Возвращает Cast<LinkType>(ExistingLink->Get())
219 Операция — ;
220 Возвращает nullptr
```

<a id="sym-1002896"></a>

## FSchematicGraphModel::FindLinkChecked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 224 · function

```
LinkType * FSchematicGraphModel::FindLinkChecked(const FGuid & InSourceNodeGuid,const FGuid & InTargetNodeGuid)
```

AST · строки 224–228

```
226 Объявляет — const FSchematicGraphModel* ConstThis = this;
227 Возвращает const_cast<LinkType*>(ConstThis->FindLinkChecked<LinkType>(InSourceNodeGuid, InTargetNodeGuid))
```

<a id="sym-1002897"></a>

## FSchematicGraphModel::IsLinkedTo

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 230 · prototype

```
bool FSchematicGraphModel::IsLinkedTo(const FGuid & InSourceNodeGuid,const FGuid & InTargetNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002490)

<a id="sym-1002898"></a>

## FSchematicGraphModel::FindLinksOnNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 231 · prototype

```
TArray<const FSchematicGraphLink * > FSchematicGraphModel::FindLinksOnNode(const FGuid & InNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002491)

<a id="sym-1002899"></a>

## FSchematicGraphModel::FindLinksOnSource

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 232 · prototype

```
TArray<const FSchematicGraphLink * > FSchematicGraphModel::FindLinksOnSource(const FGuid & InSourceNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002492)

<a id="sym-1002900"></a>

## FSchematicGraphModel::FindLinksOnTarget

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 233 · prototype

```
TArray<const FSchematicGraphLink * > FSchematicGraphModel::FindLinksOnTarget(const FGuid & InTargetNodeGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002493)

<a id="sym-1002901"></a>

## FSchematicGraphModel::RemoveLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 235 · prototype

```
bool FSchematicGraphModel::RemoveLink(const FGuid & InLinkGuid)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002494)

<a id="sym-1002902"></a>

## FSchematicGraphModel::GetLinks

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 237 · function

```
const TArray<TSharedPtr<FSchematicGraphLink>> & FSchematicGraphModel::GetLinks() const
```

Границы Ctags · строки 237–237

```
237 Возвращает Links
```

<a id="sym-1002903"></a>

## FSchematicGraphModel::GetMinimumForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 239 · prototype

```
float FSchematicGraphModel::GetMinimumForLink(const FGuid & InLinkGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002496)

<a id="sym-1002904"></a>

## FSchematicGraphModel::GetMinimumForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 240 · prototype

```
float FSchematicGraphModel::GetMinimumForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002497)

<a id="sym-1002905"></a>

## FSchematicGraphModel::GetMaximumForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 241 · prototype

```
float FSchematicGraphModel::GetMaximumForLink(const FGuid & InLinkGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002498)

<a id="sym-1002906"></a>

## FSchematicGraphModel::GetMaximumForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 242 · prototype

```
float FSchematicGraphModel::GetMaximumForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002499)

<a id="sym-1002907"></a>

## FSchematicGraphModel::GetSourceNodeOffsetForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 243 · prototype

```
FVector2d FSchematicGraphModel::GetSourceNodeOffsetForLink(const FGuid & InLinkGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002500)

<a id="sym-1002908"></a>

## FSchematicGraphModel::GetSourceNodeOffsetForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 244 · prototype

```
FVector2d FSchematicGraphModel::GetSourceNodeOffsetForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002501)

<a id="sym-1002909"></a>

## FSchematicGraphModel::GetTargetNodeOffsetForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 245 · prototype

```
FVector2d FSchematicGraphModel::GetTargetNodeOffsetForLink(const FGuid & InLinkGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002502)

<a id="sym-1002910"></a>

## FSchematicGraphModel::GetTargetNodeOffsetForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 246 · prototype

```
FVector2d FSchematicGraphModel::GetTargetNodeOffsetForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002503)

<a id="sym-1002911"></a>

## FSchematicGraphModel::GetColorForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 247 · prototype

```
FLinearColor FSchematicGraphModel::GetColorForLink(const FGuid & InLinkGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002504)

<a id="sym-1002912"></a>

## FSchematicGraphModel::GetColorForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 248 · prototype

```
FLinearColor FSchematicGraphModel::GetColorForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002505)

<a id="sym-1002913"></a>

## FSchematicGraphModel::GetThicknessForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 249 · prototype

```
float FSchematicGraphModel::GetThicknessForLink(const FGuid & InLinkGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002506)

<a id="sym-1002914"></a>

## FSchematicGraphModel::GetThicknessForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 250 · prototype

```
float FSchematicGraphModel::GetThicknessForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002507)

<a id="sym-1002915"></a>

## FSchematicGraphModel::GetBrushForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 251 · prototype

```
const FSlateBrush * FSchematicGraphModel::GetBrushForLink(const FGuid & InLinkGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002508)

<a id="sym-1002916"></a>

## FSchematicGraphModel::GetBrushForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 252 · prototype

```
const FSlateBrush * FSchematicGraphModel::GetBrushForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002509)

<a id="sym-1002917"></a>

## FSchematicGraphModel::GetToolTipForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 253 · prototype

```
const FText FSchematicGraphModel::GetToolTipForLink(const FGuid & InLinkGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002510)

<a id="sym-1002918"></a>

## FSchematicGraphModel::GetToolTipForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 254 · prototype

```
const FText FSchematicGraphModel::GetToolTipForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002511)

<a id="sym-1002919"></a>

## FSchematicGraphModel::GetVisibilityForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 255 · prototype

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForLink(const FGuid & InLinkGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002512)

<a id="sym-1002920"></a>

## FSchematicGraphModel::GetVisibilityForLink

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 256 · prototype

```
ESchematicGraphVisibility::Type FSchematicGraphModel::GetVisibilityForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002513)

<a id="sym-1002921"></a>

## FSchematicGraphModel::IsAutoGroupingEnabled

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 258 · function

```
bool FSchematicGraphModel::IsAutoGroupingEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 258–258

```
258 Возвращает true
```

<a id="sym-1002922"></a>

## FSchematicGraphModel::GetAutoGroupingDistance

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 259 · function

```
float FSchematicGraphModel::GetAutoGroupingDistance() const
```

AST · строки 259–259

```
259 Возвращает 4.f
```

<a id="sym-1002923"></a>

## FSchematicGraphModel::AddAutoGroupNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 260 · prototype

```
FSchematicGraphGroupNode * FSchematicGraphModel::AddAutoGroupNode()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002514)

<a id="sym-1002924"></a>

## FSchematicGraphModel::OnNodeAdded

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 262 · function

```
FOnSchematicGraphNodeAdded & FSchematicGraphModel::OnNodeAdded()
```

Границы Ctags · строки 262–262

```
262 Возвращает OnNodeAddedDelegate
```

<a id="sym-1002925"></a>

## FSchematicGraphModel::OnNodeRemoved

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 263 · function

```
FOnNodeRemoved & FSchematicGraphModel::OnNodeRemoved()
```

Границы Ctags · строки 263–263

```
263 Возвращает OnNodeRemovedDelegate
```

<a id="sym-1002926"></a>

## FSchematicGraphModel::OnLinkAdded

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 264 · function

```
FOnSchematicGraphLinkAdded & FSchematicGraphModel::OnLinkAdded()
```

Границы Ctags · строки 264–264

```
264 Возвращает OnLinkAddedDelegate
```

<a id="sym-1002927"></a>

## FSchematicGraphModel::OnLinkRemoved

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 265 · function

```
FOnLinkRemoved & FSchematicGraphModel::OnLinkRemoved()
```

Границы Ctags · строки 265–265

```
265 Возвращает OnLinkRemovedDelegate
```

<a id="sym-1002928"></a>

## FSchematicGraphModel::OnTagAdded

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 266 · function

```
FOnSchematicGraphTagAdded & FSchematicGraphModel::OnTagAdded()
```

Границы Ctags · строки 266–266

```
266 Возвращает OnTagAddedDelegate
```

<a id="sym-1002929"></a>

## FSchematicGraphModel::OnTagRemoved

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 267 · function

```
FOnTagRemoved & FSchematicGraphModel::OnTagRemoved()
```

Границы Ctags · строки 267–267

```
267 Возвращает OnTagRemovedDelegate
```

<a id="sym-1002930"></a>

## FSchematicGraphModel::OnGraphReset

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 268 · function

```
FOnGraphReset & FSchematicGraphModel::OnGraphReset()
```

Границы Ctags · строки 268–268

```
268 Возвращает OnGraphResetDelegate
```

<a id="sym-1002931"></a>

## FSchematicGraphModel::GetForwardedNodeForDrag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 270 · function

```
bool FSchematicGraphModel::GetForwardedNodeForDrag(FGuid & InOutGuid) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–270

```
270 Возвращает false
```

<a id="sym-1002932"></a>

## FSchematicGraphModel::GetLastExpandedNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 272 · prototype

```
const FSchematicGraphGroupNode * FSchematicGraphModel::GetLastExpandedNode() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002515)

<a id="sym-1002933"></a>

## FSchematicGraphModel::SetLastExpandedNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 273 · prototype

```
void FSchematicGraphModel::SetLastExpandedNode(const FSchematicGraphGroupNode * InGroupNode)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002516)

<a id="sym-1002934"></a>

## FSchematicGraphModel::ClearLastExpandedNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 274 · function

```
void FSchematicGraphModel::ClearLastExpandedNode()
```

Передаёт управление SetLastExpandedNode с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает SetLastExpandedNode(nullptr)
```

<a id="sym-1002935"></a>

## FSchematicGraphModel::Tick

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphModel.h, строка 279 · prototype

```
void FSchematicGraphModel::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002517)

<a id="sym-1002936"></a>

## FSchematicGraphNode::FSchematicGraphNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 22 · prototype

```
FSchematicGraphNode FSchematicGraphNode::FSchematicGraphNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1002937"></a>

## FSchematicGraphNode::GetGuid

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 24 · function

```
const FGuid & FSchematicGraphNode::GetGuid() const
```

Границы Ctags · строки 24–24

```
24 Возвращает Guid
```

<a id="sym-1002938"></a>

## FSchematicGraphNode::GetGraph

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 25 · function

```
const FSchematicGraphModel * FSchematicGraphNode::GetGraph() const
```

AST · строки 25–25

```
25 Возвращает Model
```

<a id="sym-1002939"></a>

## FSchematicGraphNode::HasParentNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 26 · function

```
bool FSchematicGraphNode::HasParentNode() const
```

Возвращает результат ParentNodeGuid.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает ParentNodeGuid.IsValid()
```

<a id="sym-1002940"></a>

## FSchematicGraphNode::GetParentNodeGuid

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 27 · function

```
const FGuid & FSchematicGraphNode::GetParentNodeGuid() const
```

Границы Ctags · строки 27–27

```
27 Возвращает ParentNodeGuid
```

<a id="sym-1002941"></a>

## FSchematicGraphNode::GetParentNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 28 · prototype

```
const FSchematicGraphNode * FSchematicGraphNode::GetParentNode() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002521)

<a id="sym-1002942"></a>

## FSchematicGraphNode::GetParentNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 29 · prototype

```
FSchematicGraphNode * FSchematicGraphNode::GetParentNode()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002520)

<a id="sym-1002943"></a>

## FSchematicGraphNode::GetRootNodeGuid

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 30 · prototype

```
const FGuid & FSchematicGraphNode::GetRootNodeGuid() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002522)

<a id="sym-1002944"></a>

## FSchematicGraphNode::GetRootNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 31 · prototype

```
const FSchematicGraphNode * FSchematicGraphNode::GetRootNode() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002524)

<a id="sym-1002945"></a>

## FSchematicGraphNode::GetRootNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 32 · prototype

```
FSchematicGraphNode * FSchematicGraphNode::GetRootNode()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002523)

<a id="sym-1002946"></a>

## FSchematicGraphNode::IsRootNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 33 · function

```
bool FSchematicGraphNode::IsRootNode() const
```

AST · строки 33–33

```
33 Возвращает !HasParentNode()
```

<a id="sym-1002947"></a>

## FSchematicGraphNode::GetGroupNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 34 · prototype

```
FSchematicGraphGroupNode * FSchematicGraphNode::GetGroupNode()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002525)

<a id="sym-1002948"></a>

## FSchematicGraphNode::GetGroupNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 35 · prototype

```
const FSchematicGraphGroupNode * FSchematicGraphNode::GetGroupNode() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002526)

<a id="sym-1002949"></a>

## FSchematicGraphNode::GetNumChildNodes

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 36 · function

```
int32 FSchematicGraphNode::GetNumChildNodes() const
```

Возвращает результат ChildNodeGuids.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает ChildNodeGuids.Num()
```

<a id="sym-1002950"></a>

## FSchematicGraphNode::GetChildNodeGuids

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 37 · function

```
const TArray<FGuid> & FSchematicGraphNode::GetChildNodeGuids() const
```

Границы Ctags · строки 37–37

```
37 Возвращает ChildNodeGuids
```

<a id="sym-1002951"></a>

## FSchematicGraphNode::GetChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 38 · prototype

```
const FSchematicGraphNode * FSchematicGraphNode::GetChildNode(int32 InChildNodeIndex) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002527)

<a id="sym-1002952"></a>

## FSchematicGraphNode::GetChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 39 · prototype

```
FSchematicGraphNode * FSchematicGraphNode::GetChildNode(int32 InChildNodeIndex)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002528)

<a id="sym-1002953"></a>

## FSchematicGraphNode::GetVisibilityForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 40 · prototype

```
TOptional<ESchematicGraphVisibility::Type> FSchematicGraphNode::GetVisibilityForChildNode(const FGuid & InChildGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002529)

<a id="sym-1002954"></a>

## FSchematicGraphNode::GetVisibilityForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 41 · function

```
TOptional<ESchematicGraphVisibility::Type> FSchematicGraphNode::GetVisibilityForChildNode(const FSchematicGraphNode * InChildNode) const
```

AST · строки 41–41

```
41 Возвращает TOptional<ESchematicGraphVisibility::Type>()
```

<a id="sym-1002955"></a>

## FSchematicGraphNode::GetPositionForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 42 · prototype

```
TOptional<FVector2d> FSchematicGraphNode::GetPositionForChildNode(const FGuid & InChildGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002530)

<a id="sym-1002956"></a>

## FSchematicGraphNode::GetPositionForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 43 · function

```
TOptional<FVector2d> FSchematicGraphNode::GetPositionForChildNode(const FSchematicGraphNode * InChildNode) const
```

AST · строки 43–43

```
43 Возвращает TOptional<FVector2d>()
```

<a id="sym-1002957"></a>

## FSchematicGraphNode::GetScaleForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 44 · prototype

```
TOptional<float> FSchematicGraphNode::GetScaleForChildNode(const FGuid & InChildGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002531)

<a id="sym-1002958"></a>

## FSchematicGraphNode::GetScaleForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 45 · function

```
TOptional<float> FSchematicGraphNode::GetScaleForChildNode(const FSchematicGraphNode * InChildNode) const
```

AST · строки 45–45

```
45 Возвращает TOptional<float>()
```

<a id="sym-1002959"></a>

## FSchematicGraphNode::GetInteractivityForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 46 · prototype

```
TOptional<bool> FSchematicGraphNode::GetInteractivityForChildNode(const FGuid & InChildGuid) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002532)

<a id="sym-1002960"></a>

## FSchematicGraphNode::GetInteractivityForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 47 · function

```
TOptional<bool> FSchematicGraphNode::GetInteractivityForChildNode(const FSchematicGraphNode * InChildNode) const
```

AST · строки 47–47

```
47 Возвращает TOptional<bool>()
```

<a id="sym-1002961"></a>

## FSchematicGraphNode::IsSelected

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 48 · function

```
bool FSchematicGraphNode::IsSelected() const
```

AST · строки 48–48

```
48 Возвращает bIsSelected
```

<a id="sym-1002962"></a>

## FSchematicGraphNode::SetSelected

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 49 · function

```
void FSchematicGraphNode::SetSelected(bool bSelected=true)
```

Выполняет присваивание bIsSelected из bSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в bIsSelected значение bSelected
```

<a id="sym-1002963"></a>

## FSchematicGraphNode::GetLabel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 50 · function

```
const FText & FSchematicGraphNode::GetLabel() const
```

Границы Ctags · строки 50–50

```
50 Возвращает Label
```

<a id="sym-1002964"></a>

## FSchematicGraphNode::SetLabel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 51 · function

```
void FSchematicGraphNode::SetLabel(const FText & InLabel)
```

Выполняет присваивание Label из InLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в Label значение InLabel
```

<a id="sym-1002965"></a>

## FSchematicGraphNode::GetPosition

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 52 · prototype

```
FVector2d FSchematicGraphNode::GetPosition() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002533)

<a id="sym-1002966"></a>

## FSchematicGraphNode::SetPosition

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 53 · function

```
void FSchematicGraphNode::SetPosition(const FVector2d & InPosition)
```

Выполняет присваивание Position из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в Position значение InPosition
```

<a id="sym-1002967"></a>

## FSchematicGraphNode::GetPositionOffset

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 54 · function

```
FVector2d FSchematicGraphNode::GetPositionOffset() const
```

AST · строки 54–54

```
54 Возвращает PositionOffset
```

<a id="sym-1002968"></a>

## FSchematicGraphNode::SetPositionOffset

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 55 · function

```
void FSchematicGraphNode::SetPositionOffset(const FVector2d & InPositionOffset)
```

Выполняет присваивание PositionOffset из InPositionOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в PositionOffset значение InPositionOffset
```

<a id="sym-1002969"></a>

## FSchematicGraphNode::GetScaleOffset

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 56 · function

```
float FSchematicGraphNode::GetScaleOffset() const
```

AST · строки 56–56

```
56 Возвращает ScaleOffset
```

<a id="sym-1002970"></a>

## FSchematicGraphNode::SetScaleOffset

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 57 · function

```
void FSchematicGraphNode::SetScaleOffset(float InScaleOffset)
```

Выполняет присваивание ScaleOffset из InScaleOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в ScaleOffset значение InScaleOffset
```

<a id="sym-1002971"></a>

## FSchematicGraphNode::GetNumLayers

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 58 · function

```
int32 FSchematicGraphNode::GetNumLayers() const
```

AST · строки 58–58

```
58 Возвращает FMath::Min(Colors.Num(), Brushes.Num())
```

<a id="sym-1002972"></a>

## FSchematicGraphNode::GetColor

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 59 · function

```
FLinearColor FSchematicGraphNode::GetColor(int32 InLayerIndex) const
```

Возвращает результат индексирования Colors значением InLayerIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Colors.

AST · строки 59–59

```
59 Возвращает Colors[InLayerIndex]
```

<a id="sym-1002973"></a>

## FSchematicGraphNode::GetBrush

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 60 · function

```
const FSlateBrush * FSchematicGraphNode::GetBrush(int32 InLayerIndex) const
```

Возвращает результат индексирования Brushes значением InLayerIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Brushes.

AST · строки 60–60

```
60 Возвращает Brushes[InLayerIndex]
```

<a id="sym-1002974"></a>

## FSchematicGraphNode::IsAutoScaleEnabled

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 61 · function

```
bool FSchematicGraphNode::IsAutoScaleEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1002975"></a>

## FSchematicGraphNode::GetToolTip

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 62 · prototype

```
const FText & FSchematicGraphNode::GetToolTip() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002534)

<a id="sym-1002976"></a>

## FSchematicGraphNode::GetVisibility

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 63 · prototype

```
ESchematicGraphVisibility::Type FSchematicGraphNode::GetVisibility() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002535)

<a id="sym-1002977"></a>

## FSchematicGraphNode::SetVisibility

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 64 · function

```
void FSchematicGraphNode::SetVisibility(ESchematicGraphVisibility::Type InVisibility)
```

Выполняет присваивание Visibility из InVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в Visibility значение InVisibility
```

<a id="sym-1002978"></a>

## FSchematicGraphNode::IsInteractive

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 65 · prototype

```
bool FSchematicGraphNode::IsInteractive() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002536)

<a id="sym-1002979"></a>

## FSchematicGraphNode::IsDragSupported

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 66 · function

```
bool FSchematicGraphNode::IsDragSupported() const
```

AST · строки 66–66

```
66 Возвращает bDragSupported
```

<a id="sym-1002980"></a>

## FSchematicGraphNode::SetDragSupported

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 67 · function

```
void FSchematicGraphNode::SetDragSupported(bool InDragSupported)
```

Выполняет присваивание bDragSupported из InDragSupported. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в bDragSupported значение InDragSupported
```

<a id="sym-1002981"></a>

## FSchematicGraphNode::OnClicked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 69 · prototype

```
FReply FSchematicGraphNode::OnClicked(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002537)

<a id="sym-1002982"></a>

## FSchematicGraphNode::OnMouseEnter

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 70 · prototype

```
void FSchematicGraphNode::OnMouseEnter()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002538)

<a id="sym-1002983"></a>

## FSchematicGraphNode::OnMouseLeave

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 71 · prototype

```
void FSchematicGraphNode::OnMouseLeave()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002539)

<a id="sym-1002984"></a>

## FSchematicGraphNode::OnDragOver

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 72 · prototype

```
void FSchematicGraphNode::OnDragOver()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002540)

<a id="sym-1002985"></a>

## FSchematicGraphNode::OnDragLeave

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 73 · prototype

```
void FSchematicGraphNode::OnDragLeave()
```

[Разбор связанной реализации](symbols-1003.md#sym-1002541)

<a id="sym-1002986"></a>

## FSchematicGraphNode::GetDragDropDecoratorLabel

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 75 · prototype

```
FString FSchematicGraphNode::GetDragDropDecoratorLabel() const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002542)

<a id="sym-1002987"></a>

## FSchematicGraphNode::AddTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 78 · function

```
TagType * FSchematicGraphNode::AddTag(bool bNotify=true)
```

AST · строки 78–90

```
80 Объявляет — const TSharedPtr<FSchematicGraphTag> NewTag = MakeShareable(new TagType);
81 Записывает в NewTag->Node значение this
82 Вызывает Tags.Add(NewTag)
83 Вызывает TagByGuid.Add(NewTag->GetGuid(), NewTag)
85 Если (bNotify)
87   Вызывает NotifyTagAdded(NewTag)
89 Возвращает static_cast<TagType*>(NewTag.Get())
```

<a id="sym-1002988"></a>

## FSchematicGraphNode::FindTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 93 · function

```
const TagType * FSchematicGraphNode::FindTag(const FGuid & InTagGuid=FGuid ()) const
```

AST · строки 93–110

```
95 Если (const TSharedPtr<FSchematicGraphTag>* ExistingTag = TagByGuid.Find(InTagGuid))
97   Возвращает Cast<TagType>(ExistingTag->Get())
98 Операция — ;
99 Если (!InTagGuid.IsValid())
101   Перебор — for(const TSharedPtr<FSchematicGraphTag>& Tag : Tags)
103     Если (Tag->IsA<TagType>())
105       Возвращает Cast<TagType>(Tag.Get())
109 Возвращает nullptr
```

<a id="sym-1002989"></a>

## FSchematicGraphNode::FindTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 113 · function

```
TagType * FSchematicGraphNode::FindTag(const FGuid & InTagGuid=FGuid ())
```

AST · строки 113–117

```
115 Объявляет — const FSchematicGraphNode* ConstThis = this;
116 Возвращает const_cast<TagType*>(ConstThis->FindTag<TagType>(InTagGuid))
```

<a id="sym-1002990"></a>

## FSchematicGraphNode::FindTagChecked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 120 · function

```
const TagType * FSchematicGraphNode::FindTagChecked(const FGuid & InTagGuid) const
```

AST · строки 120–128

```
122 Если (const TSharedPtr<FSchematicGraphTag>* ExistingTag = TagByGuid.Find(InTagGuid))
124   Вызывает check(ExistingTag->Get()->IsA(TagType::Type))
125   Возвращает static_cast<TagType*>(ExistingTag->Get())
126 Операция — ;
127 Возвращает nullptr
```

<a id="sym-1002991"></a>

## FSchematicGraphNode::FindTagChecked

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 131 · function

```
TagType * FSchematicGraphNode::FindTagChecked(const FGuid & InTagGuid)
```

AST · строки 131–135

```
133 Объявляет — const FSchematicGraphNode* ConstThis = this;
134 Возвращает const_cast<TagType*>(ConstThis->FindTagChecked<TagType>(InTagGuid))
```

<a id="sym-1002992"></a>

## FSchematicGraphNode::RemoveTag

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 137 · prototype

```
bool FSchematicGraphNode::RemoveTag(const FGuid & InTagGuid)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002543)

<a id="sym-1002993"></a>

## FSchematicGraphNode::GetTags

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 139 · function

```
const TArray<TSharedPtr<FSchematicGraphTag>> & FSchematicGraphNode::GetTags() const
```

Границы Ctags · строки 139–139

```
139 Возвращает Tags
```

<a id="sym-1002994"></a>

## FSchematicGraphNode::NotifyTagAdded

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 143 · prototype

```
void FSchematicGraphNode::NotifyTagAdded(const TSharedPtr<FSchematicGraphTag> & Tag)
```

[Разбор связанной реализации](symbols-1003.md#sym-1002545)

<a id="sym-1002995"></a>

## FSchematicGraphGroupNode::SCHEMATICGRAPHNODE_BODY

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 173 · prototype

```
FSchematicGraphGroupNode::SCHEMATICGRAPHNODE_BODY(FSchematicGraphGroupNode,FSchematicGraphNode)
```

[Одноимённые определения макроса](macros.md#macro-1763)

<a id="sym-1002996"></a>

## FSchematicGraphGroupNode::~FSchematicGraphGroupNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 176 · prototype

```
FSchematicGraphGroupNode::~FSchematicGraphGroupNode()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1002997"></a>

## FSchematicGraphGroupNode::GetVisibilityForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 179 · prototype

```
TOptional<ESchematicGraphVisibility::Type> FSchematicGraphGroupNode::GetVisibilityForChildNode(const FSchematicGraphNode * InChildNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002552)

Комментарий исходника

```
FSchematicGraphNode interface
```

<a id="sym-1002998"></a>

## FSchematicGraphGroupNode::GetPositionForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 180 · prototype

```
TOptional<FVector2d> FSchematicGraphGroupNode::GetPositionForChildNode(const FSchematicGraphNode * InChildNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002553)

<a id="sym-1002999"></a>

## FSchematicGraphGroupNode::GetScaleForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 181 · prototype

```
TOptional<float> FSchematicGraphGroupNode::GetScaleForChildNode(const FSchematicGraphNode * InChildNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002554)

<a id="sym-1003000"></a>

## FSchematicGraphGroupNode::GetInteractivityForChildNode

Source/Editor/AnimationEditorWidgets/Public/SchematicGraphPanel/SchematicGraphNode.h, строка 182 · prototype

```
TOptional<bool> FSchematicGraphGroupNode::GetInteractivityForChildNode(const FSchematicGraphNode * InChildNode) const
```

[Разбор связанной реализации](symbols-1003.md#sym-1002555)


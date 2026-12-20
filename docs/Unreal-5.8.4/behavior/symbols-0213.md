# Записи 212001–213000

[По модулям](README.md) · [Предыдущий том](symbols-0212.md) · [Следующий том](symbols-0214.md)

<a id="sym-212001"></a>

## UContextualAnimSceneAsset::ForEachAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 319 · prototype

```
UE_API void UContextualAnimSceneAsset::ForEachAnimTrack(FForEachAnimTrackFunction Function) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211733)

<a id="sym-212002"></a>

## UContextualAnimSceneAsset::GetTag

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 321 · function

```
const FGameplayTag & UContextualAnimSceneAsset::GetTag() const
```

Границы Ctags · строки 321–321

```
321 Возвращает Tag
```

<a id="sym-212003"></a>

## UContextualAnimSceneAsset::GetPrimaryRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 322 · function

```
const FName & UContextualAnimSceneAsset::GetPrimaryRole() const
```

Границы Ctags · строки 322–322

```
322 Возвращает PrimaryRole
```

<a id="sym-212004"></a>

## UContextualAnimSceneAsset::GetCollisionBehavior

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 324 · function

```
EContextualAnimCollisionBehavior UContextualAnimSceneAsset::GetCollisionBehavior() const
```

AST · строки 324–324

```
324 Возвращает CollisionBehaviors.Num() > 0 ? CollisionBehaviors[0].CollisionBehavior : EContextualAnimCollisionBehavior::None
```

<a id="sym-212005"></a>

## UContextualAnimSceneAsset::GetCollisionBehaviors

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 326 · function

```
const TArray<FContextualAnimCollisionBehaviorParams> & UContextualAnimSceneAsset::GetCollisionBehaviors() const
```

Границы Ctags · строки 326–326

```
326 Возвращает CollisionBehaviors
```

<a id="sym-212006"></a>

## UContextualAnimSceneAsset::GetSampleRate

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 327 · function

```
int32 UContextualAnimSceneAsset::GetSampleRate() const
```

AST · строки 327–327

```
327 Возвращает SampleRate
```

<a id="sym-212007"></a>

## UContextualAnimSceneAsset::GetRadius

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 328 · function

```
float UContextualAnimSceneAsset::GetRadius() const
```

AST · строки 328–328

```
328 Возвращает Radius
```

<a id="sym-212008"></a>

## UContextualAnimSceneAsset::ShouldPrecomputeAlignmentTracks

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 329 · function

```
bool UContextualAnimSceneAsset::ShouldPrecomputeAlignmentTracks() const
```

AST · строки 329–329

```
329 Возвращает bPrecomputeAlignmentTracks
```

<a id="sym-212009"></a>

## UContextualAnimSceneAsset::ShouldIgnoreClientMovementErrorChecksAndCorrection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 330 · function

```
bool UContextualAnimSceneAsset::ShouldIgnoreClientMovementErrorChecksAndCorrection() const
```

AST · строки 330–330

```
330 Возвращает bIgnoreClientMovementErrorChecksAndCorrection
```

<a id="sym-212010"></a>

## UContextualAnimSceneAsset::ShouldDisableMovementReplicationForSimulatedProxy

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 331 · function

```
bool UContextualAnimSceneAsset::ShouldDisableMovementReplicationForSimulatedProxy() const
```

AST · строки 331–331

```
331 Возвращает bDisableMovementReplicationForSimulatedProxy
```

<a id="sym-212011"></a>

## UContextualAnimSceneAsset::ShouldFindIdealAnimStartTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 332 · function

```
bool UContextualAnimSceneAsset::ShouldFindIdealAnimStartTime() const
```

AST · строки 332–332

```
332 Возвращает bFindIdealAnimStartTime
```

<a id="sym-212012"></a>

## UContextualAnimSceneAsset::GetFindIdealStartTimeMargin

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 333 · function

```
float UContextualAnimSceneAsset::GetFindIdealStartTimeMargin() const
```

AST · строки 333–333

```
333 Возвращает FindIdealStartTimeMargin
```

<a id="sym-212013"></a>

## UContextualAnimSceneAsset::GetAttachmentParams

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 335 · function

```
const TArray<FContextualAnimAttachmentParams> & UContextualAnimSceneAsset::GetAttachmentParams() const
```

Границы Ctags · строки 335–335

```
335 Возвращает AttachmentParams
```

<a id="sym-212014"></a>

## UContextualAnimSceneAsset::GetAttachmentParamsForRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 337 · function

```
const FContextualAnimAttachmentParams * UContextualAnimSceneAsset::GetAttachmentParamsForRole(FName Role) const
```

AST · строки 337–340

```
339 Возвращает AttachmentParams.FindByPredicate([Role](const FContextualAnimAttachmentParams& Item) { return Item.Role == Role; })
```

<a id="sym-212015"></a>

## UContextualAnimSceneAsset::GetAttachmentParamsForRole::__anon30a339cc0402

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 339 · function

```
UContextualAnimSceneAsset::GetAttachmentParamsForRole::__anon30a339cc0402(const FContextualAnimAttachmentParams& Item)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — [Role]
339 Возвращает Item.Role == Role
```

<a id="sym-212016"></a>

## UContextualAnimSceneAsset::GetIKTargetParams

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 342 · function

```
const FContextualAnimIKTargetParams & UContextualAnimSceneAsset::GetIKTargetParams() const
```

Границы Ctags · строки 342–342

```
342 Возвращает IKTargetParams
```

<a id="sym-212017"></a>

## UContextualAnimSceneAsset::HasValidData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 344 · function

```
bool UContextualAnimSceneAsset::HasValidData() const
```

AST · строки 344–344

```
344 Возвращает RolesAsset != nullptr && Sections.Num() > 0 && Sections[0].AnimSets.Num() > 0
```

<a id="sym-212018"></a>

## UContextualAnimSceneAsset::GetRolesAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 346 · function

```
const UContextualAnimRolesAsset * UContextualAnimSceneAsset::GetRolesAsset() const
```

AST · строки 346–346

```
346 Возвращает RolesAsset
```

<a id="sym-212019"></a>

## UContextualAnimSceneAsset::GetRoles

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 349 · prototype

```
UE_API TArray<FName> UContextualAnimSceneAsset::GetRoles() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211734)

<a id="sym-212020"></a>

## UContextualAnimSceneAsset::GetNumRoles

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 351 · function

```
int32 UContextualAnimSceneAsset::GetNumRoles() const
```

AST · строки 351–351

```
351 Возвращает RolesAsset ? RolesAsset->GetNumRoles() : 0
```

<a id="sym-212021"></a>

## UContextualAnimSceneAsset::GetNumMandatoryRoles

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 353 · prototype

```
UE_API int32 UContextualAnimSceneAsset::GetNumMandatoryRoles(int32 SectionIdx,int32 AnimSetIdx) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211735)

<a id="sym-212022"></a>

## UContextualAnimSceneAsset::GetMeshToComponentForRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 355 · prototype

```
UE_API const FTransform & UContextualAnimSceneAsset::GetMeshToComponentForRole(const FName & Role) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211736)

<a id="sym-212023"></a>

## UContextualAnimSceneAsset::GetSectionNames

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 358 · prototype

```
UE_API TArray<FName> UContextualAnimSceneAsset::GetSectionNames() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211737)

<a id="sym-212024"></a>

## UContextualAnimSceneAsset::GetNumSections

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 360 · prototype

```
UE_API int32 UContextualAnimSceneAsset::GetNumSections() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211740)

<a id="sym-212025"></a>

## UContextualAnimSceneAsset::GetNumAnimSetsInSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 362 · prototype

```
UE_API int32 UContextualAnimSceneAsset::GetNumAnimSetsInSection(int32 SectionIdx) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211741)

<a id="sym-212026"></a>

## UContextualAnimSceneAsset::GetSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 364 · prototype

```
UE_API const FContextualAnimSceneSection * UContextualAnimSceneAsset::GetSection(int32 SectionIdx) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211725)

<a id="sym-212027"></a>

## UContextualAnimSceneAsset::GetSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 366 · prototype

```
UE_API const FContextualAnimSceneSection * UContextualAnimSceneAsset::GetSection(const FName & SectionName) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211726)

<a id="sym-212028"></a>

## UContextualAnimSceneAsset::GetAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 368 · prototype

```
UE_API const FContextualAnimSet * UContextualAnimSceneAsset::GetAnimSet(int32 SectionIdx,int32 AnimSetIdx) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211728)

<a id="sym-212029"></a>

## UContextualAnimSceneAsset::GetSectionIndex

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 370 · prototype

```
UE_API int32 UContextualAnimSceneAsset::GetSectionIndex(const FName & SectionName) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211729)

<a id="sym-212030"></a>

## UContextualAnimSceneAsset::GetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 372 · prototype

```
UE_API const FContextualAnimTrack * UContextualAnimSceneAsset::GetAnimTrack(int32 SectionIdx,int32 AnimSetIdx,const FName & Role) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211731)

<a id="sym-212031"></a>

## UContextualAnimSceneAsset::GetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 374 · prototype

```
UE_API const FContextualAnimTrack * UContextualAnimSceneAsset::GetAnimTrack(int32 SectionIdx,int32 AnimSetIdx,int32 AnimTrackIdx) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211732)

<a id="sym-212032"></a>

## UContextualAnimSceneAsset::GetIKTargetTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 376 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::GetIKTargetTransform(int32 SectionIdx,int32 AnimSetIdx,int32 AnimTrackIdx,const FName & TrackName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211744)

<a id="sym-212033"></a>

## UContextualAnimSceneAsset::GetIKTargetTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 377 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::GetIKTargetTransform(const FContextualAnimSceneBinding & InBinding,const FName & TrackName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211745)

<a id="sym-212034"></a>

## UContextualAnimSceneAsset::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 379 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::GetAlignmentTransform(int32 SectionIdx,int32 AnimSetIdx,int32 AnimTrackIdx,int32 WarpPointIdx,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211746)

<a id="sym-212035"></a>

## UContextualAnimSceneAsset::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 380 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::GetAlignmentTransform(int32 SectionIdx,int32 AnimSetIdx,int32 AnimTrackIdx,const FName & WarpPointName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211747)

<a id="sym-212036"></a>

## UContextualAnimSceneAsset::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 381 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::GetAlignmentTransform(const FContextualAnimTrack & AnimTrack,int32 WarpPointIdx,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211748)

<a id="sym-212037"></a>

## UContextualAnimSceneAsset::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 382 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::GetAlignmentTransform(const FContextualAnimTrack & AnimTrack,const FName & WarpPointName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211749)

<a id="sym-212038"></a>

## UContextualAnimSceneAsset::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 383 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::GetAlignmentTransform(const FContextualAnimSceneBinding & InBinding,const FContextualAnimSceneBindings & InBindings,FName WarpPointName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211751)

<a id="sym-212039"></a>

## UContextualAnimSceneAsset::GetAlignmentTransformForRoleRelativeToOtherRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 384 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::GetAlignmentTransformForRoleRelativeToOtherRole(int32 SectionIdx,int32 AnimSetIdx,FName Role,FName OtherRole,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211750)

<a id="sym-212040"></a>

## UContextualAnimSceneAsset::FindAnimTrackForRoleWithClosestEntryLocation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 386 · prototype

```
UE_API const FContextualAnimTrack * UContextualAnimSceneAsset::FindAnimTrackForRoleWithClosestEntryLocation(int32 SectionIdx,const FName & Role,const FContextualAnimSceneBindingContext & Primary,const FVector & TestLocation) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211752)

<a id="sym-212041"></a>

## UContextualAnimSceneAsset::FindAnimTrackByAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 388 · prototype

```
UE_API const FContextualAnimTrack * UContextualAnimSceneAsset::FindAnimTrackByAnimation(const UAnimSequenceBase * Animation) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211723)

<a id="sym-212042"></a>

## UContextualAnimSceneAsset::GetIKTargetDefsForRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 390 · prototype

```
UE_API const FContextualAnimIKTargetDefContainer & UContextualAnimSceneAsset::GetIKTargetDefsForRole(const FName & Role) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211742)

<a id="sym-212043"></a>

## UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 393 · prototype

```
UE_API void UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRole(EContextualAnimPointType Type,int32 SectionIdx,const FContextualAnimSceneBindingContext & Primary,TArray<FContextualAnimPoint> & OutResult) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211754)

<a id="sym-212044"></a>

## UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRoleConsideringSelectionCriteria

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 396 · prototype

```
UE_API void UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRoleConsideringSelectionCriteria(EContextualAnimPointType Type,int32 SectionIdx,const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier,EContextualAnimCriterionToConsider CriterionToConsider,TArray<FContextualAnimPoint> & OutResult) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211757)

<a id="sym-212045"></a>

## UContextualAnimSceneAsset::BP_FindAnimationForRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 404 · prototype

```
UE_API UAnimSequenceBase * UContextualAnimSceneAsset::BP_FindAnimationForRole(int32 SectionIdx,int32 AnimSetIdx,FName Role) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211760)

<a id="sym-212046"></a>

## UContextualAnimSceneAsset::BP_FindAnimSetIndexByAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 407 · prototype

```
UE_API int32 UContextualAnimSceneAsset::BP_FindAnimSetIndexByAnimation(int32 SectionIdx,const UAnimSequenceBase * Animation) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211764)

<a id="sym-212047"></a>

## UContextualAnimSceneAsset::BP_GetAlignmentTransformForRoleRelativeToWarpPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 410 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::BP_GetAlignmentTransformForRoleRelativeToWarpPoint(int32 SectionIdx,int32 AnimSetIdx,FName Role,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211761)

<a id="sym-212048"></a>

## UContextualAnimSceneAsset::BP_GetIKTargetTransformForRoleAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 413 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::BP_GetIKTargetTransformForRoleAtTime(int32 SectionIdx,int32 AnimSetIdx,FName Role,FName TrackName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211762)

<a id="sym-212049"></a>

## UContextualAnimSceneAsset::BP_GetIKTargetTransformForBindingAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 416 · prototype

```
UE_API FTransform UContextualAnimSceneAsset::BP_GetIKTargetTransformForBindingAtTime(const FContextualAnimSceneBinding & InBinding,FName TrackName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211763)

<a id="sym-212050"></a>

## UContextualAnimSceneAsset::BP_GetStartAndEndTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 419 · prototype

```
UE_API void UContextualAnimSceneAsset::BP_GetStartAndEndTimeForWarpSection(int32 SectionIdx,int32 AnimSetIdx,FName Role,FName WarpSectionName,float & OutStartTime,float & OutEndTime) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211765)

<a id="sym-212051"></a>

## UContextualAnimSceneAsset::Query

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 423 · prototype

```
UE_API bool UContextualAnimSceneAsset::Query(FName Role,FContextualAnimQueryResult & OutResult,const FContextualAnimQueryParams & QueryParams,const FTransform & ToWorldTransform) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211738)

Комментарий исходника

```
@TODO: Kept around only to do not break existing content. It will go away in the future.
```

<a id="sym-212052"></a>

## UContextualAnimSceneAsset::FindBestAnimStartTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 424 · prototype

```
UE_API float UContextualAnimSceneAsset::FindBestAnimStartTime(const FContextualAnimTrack & AnimTrack,const FVector & LocalLocation) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211739)

<a id="sym-212053"></a>

## UContextualAnimSelectionCriterion::UContextualAnimSelectionCriterion

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 32 · prototype

```
UE_API UContextualAnimSelectionCriterion::UContextualAnimSelectionCriterion(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0212.md#sym-211766)

<a id="sym-212054"></a>

## UContextualAnimSelectionCriterion::GetSceneAssetOwner

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 34 · prototype

```
UE_API class UContextualAnimSceneAsset * UContextualAnimSelectionCriterion::GetSceneAssetOwner() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211767)

<a id="sym-212055"></a>

## UContextualAnimSelectionCriterion::DoesQuerierPassCondition

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 36 · function

```
bool UContextualAnimSelectionCriterion::DoesQuerierPassCondition(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-212056"></a>

## UContextualAnimSelectionCriterion_Blueprint::UContextualAnimSelectionCriterion_Blueprint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 49 · prototype

```
UE_API UContextualAnimSelectionCriterion_Blueprint::UContextualAnimSelectionCriterion_Blueprint(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0212.md#sym-211768)

<a id="sym-212057"></a>

## UContextualAnimSelectionCriterion_Blueprint::BP_DoesQuerierPassCondition

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 52 · prototype

```
UE_API bool UContextualAnimSelectionCriterion_Blueprint::BP_DoesQuerierPassCondition(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

Явное объявление · строки 52–52

```
52 Объявляет событие UContextualAnimSelectionCriterion_Blueprint::BP_DoesQuerierPassCondition для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-212058"></a>

## UContextualAnimSelectionCriterion_Blueprint::GetSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 55 · prototype

```
UE_API const UContextualAnimSceneAsset * UContextualAnimSelectionCriterion_Blueprint::GetSceneAsset() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211769)

<a id="sym-212059"></a>

## UContextualAnimSelectionCriterion_Blueprint::DoesQuerierPassCondition

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 57 · prototype

```
UE_API bool UContextualAnimSelectionCriterion_Blueprint::DoesQuerierPassCondition(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211770)

<a id="sym-212060"></a>

## UContextualAnimSelectionCriterion_TriggerArea::UContextualAnimSelectionCriterion_TriggerArea

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 76 · prototype

```
UE_API UContextualAnimSelectionCriterion_TriggerArea::UContextualAnimSelectionCriterion_TriggerArea(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0212.md#sym-211771)

<a id="sym-212061"></a>

## UContextualAnimSelectionCriterion_TriggerArea::DoesQuerierPassCondition

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 78 · prototype

```
UE_API bool UContextualAnimSelectionCriterion_TriggerArea::DoesQuerierPassCondition(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211772)

<a id="sym-212062"></a>

## UContextualAnimSelectionCriterion_Cone::UContextualAnimSelectionCriterion_Cone

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 113 · function

```
UContextualAnimSelectionCriterion_Cone::UContextualAnimSelectionCriterion_Cone(const FObjectInitializer & ObjectInitializer)
```

AST · строки 113–113

```
113 Инициализирует — : Super(ObjectInitializer)
113 Пустое тело функции.
```

<a id="sym-212063"></a>

## UContextualAnimSelectionCriterion_Cone::DoesQuerierPassCondition

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 115 · prototype

```
UE_API bool UContextualAnimSelectionCriterion_Cone::DoesQuerierPassCondition(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211773)

<a id="sym-212064"></a>

## UContextualAnimSelectionCriterion_Distance::UContextualAnimSelectionCriterion_Distance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 144 · function

```
UContextualAnimSelectionCriterion_Distance::UContextualAnimSelectionCriterion_Distance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 144–144

```
144 Инициализирует — : Super(ObjectInitializer)
144 Пустое тело функции.
```

<a id="sym-212065"></a>

## UContextualAnimSelectionCriterion_Distance::DoesQuerierPassCondition

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSelectionCriterion.h, строка 146 · prototype

```
UE_API bool UContextualAnimSelectionCriterion_Distance::DoesQuerierPassCondition(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211775)

<a id="sym-212066"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogContextualAnim,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-212067"></a>

## FContextualAnimAlignmentTrackContainer::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 53 · function

```
void FContextualAnimAlignmentTrackContainer::Initialize(int32 InNumTracks,float InSampleInterval)
```

AST · строки 53–58

```
55 Вызывает Tracks.AnimationTracks.Empty(InNumTracks)
56 Вызывает Tracks.TrackNames.Empty(InNumTracks)
57 Записывает в SampleInterval значение InSampleInterval
```

<a id="sym-212068"></a>

## FContextualAnimAlignmentTrackContainer::Empty

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 60 · function

```
void FContextualAnimAlignmentTrackContainer::Empty()
```

AST · строки 60–65

```
62 Вызывает Tracks.AnimationTracks.Empty()
63 Вызывает Tracks.TrackNames.Empty()
64 Записывает в SampleInterval значение 0.f
```

<a id="sym-212069"></a>

## FContextualAnimAlignmentTrackContainer::ExtractTransformAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 67 · prototype

```
UE_API FTransform FContextualAnimAlignmentTrackContainer::ExtractTransformAtTime(int32 TrackIndex,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211779)

<a id="sym-212070"></a>

## FContextualAnimAlignmentTrackContainer::ExtractTransformAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 68 · prototype

```
UE_API FTransform FContextualAnimAlignmentTrackContainer::ExtractTransformAtTime(const FName & TrackName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211778)

<a id="sym-212071"></a>

## FContextualAnimTrack::GetSyncTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 129 · prototype

```
UE_API float FContextualAnimTrack::GetSyncTimeForWarpSection(int32 WarpSectionIndex) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211780)

Комментарий исходника

```
DEPRECATED: Will go away soon
```

<a id="sym-212072"></a>

## FContextualAnimTrack::GetSyncTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 130 · prototype

```
UE_API float FContextualAnimTrack::GetSyncTimeForWarpSection(const FName & WarpSectionName) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211781)

<a id="sym-212073"></a>

## FContextualAnimTrack::GetStartAndEndTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 132 · prototype

```
UE_API void FContextualAnimTrack::GetStartAndEndTimeForWarpSection(int32 WarpSectionIndex,float & OutStartTime,float & OutEndTime) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211782)

<a id="sym-212074"></a>

## FContextualAnimTrack::GetStartAndEndTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 133 · prototype

```
UE_API void FContextualAnimTrack::GetStartAndEndTimeForWarpSection(const FName & WarpSectionName,float & OutStartTime,float & OutEndTime) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211783)

<a id="sym-212075"></a>

## FContextualAnimTrack::DoesQuerierPassSelectionCriteria

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 135 · prototype

```
UE_API bool FContextualAnimTrack::DoesQuerierPassSelectionCriteria(const FContextualAnimSceneBindingContext & PrimaryActorData,const FContextualAnimSceneBindingContext & QuerierData) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211784)

<a id="sym-212076"></a>

## FContextualAnimTrack::GetRootTransformAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 137 · prototype

```
UE_API FTransform FContextualAnimTrack::GetRootTransformAtTime(float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211785)

<a id="sym-212077"></a>

## FContextualAnimIKTargetDefinition::operator ==

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 185 · function

```
bool FContextualAnimIKTargetDefinition::operator ==(const FContextualAnimIKTargetDefinition & Other) const
```

AST · строки 185–192

```
187 Возвращает GoalName == Other.GoalName && BoneName == Other.BoneName && Provider == Other.Provider && TargetRoleName == Other.TargetRoleName && TargetBoneName == Other.TargetBoneName
```

<a id="sym-212078"></a>

## FContextualAnimIKTarget::FContextualAnimIKTarget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 212 · function

```
FContextualAnimIKTarget::FContextualAnimIKTarget()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-212079"></a>

## FContextualAnimIKTarget::FContextualAnimIKTarget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 213 · function

```
FContextualAnimIKTarget::FContextualAnimIKTarget(const FName & InGoalName,const FName & InBoneName,float InAlpha,const FTransform & InTransform)
```

AST · строки 213–214

```
214 Инициализирует — : GoalName(InGoalName), BoneName(InBoneName), Alpha(InAlpha), Transform(InTransform)
214 Пустое тело функции.
```

<a id="sym-212080"></a>

## FContextualAnimWarpPoint::FContextualAnimWarpPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 373 · prototype

```
FContextualAnimWarpPoint::FContextualAnimWarpPoint()
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-212081"></a>

## FContextualAnimWarpPoint::FContextualAnimWarpPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 374 · function

```
FContextualAnimWarpPoint::FContextualAnimWarpPoint(const FName InName,const FTransform & InTransform)
```

AST · строки 374–374

```
374 Инициализирует — : Name(InName), Transform(InTransform)
374 Пустое тело функции.
```

<a id="sym-212082"></a>

## FContextualAnimSceneBindingContext::FContextualAnimSceneBindingContext

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 391 · function

```
FContextualAnimSceneBindingContext::FContextualAnimSceneBindingContext()
```

AST · строки 391–391

```
391 Пустое тело функции.
```

<a id="sym-212083"></a>

## FContextualAnimSceneBindingContext::FContextualAnimSceneBindingContext

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 393 · function

```
FContextualAnimSceneBindingContext::FContextualAnimSceneBindingContext(AActor * InActor,const TOptional<FTransform> & InExternalTransform=TOptional<FTransform> (),const TOptional<FVector> & InExternalVelocity=TOptional<FVector> ())
```

AST · строки 393–394

```
394 Инициализирует — : Actor(InActor), ExternalTransform(InExternalTransform), ExternalVelocity(InExternalVelocity)
394 Пустое тело функции.
```

<a id="sym-212084"></a>

## FContextualAnimSceneBindingContext::FContextualAnimSceneBindingContext

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 396 · function

```
FContextualAnimSceneBindingContext::FContextualAnimSceneBindingContext(const FTransform & InExternalTransform,const TOptional<FVector> & InExternalVelocity=TOptional<FVector> ())
```

AST · строки 396–397

```
397 Инициализирует — : ExternalTransform(InExternalTransform), ExternalVelocity(InExternalVelocity)
397 Пустое тело функции.
```

<a id="sym-212085"></a>

## FContextualAnimSceneBindingContext::FContextualAnimSceneBindingContext

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 399 · function

```
FContextualAnimSceneBindingContext::FContextualAnimSceneBindingContext(AActor * InActor,const FGameplayTagContainer & InExternalTags)
```

AST · строки 399–400

```
400 Инициализирует — : Actor(InActor), ExternalGameplayTags(InExternalTags)
400 Пустое тело функции.
```

<a id="sym-212086"></a>

## FContextualAnimSceneBindingContext::GetActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 402 · function

```
AActor * FContextualAnimSceneBindingContext::GetActor() const
```

Возвращает результат Actor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–402

```
402 Возвращает Actor.Get()
```

<a id="sym-212087"></a>

## FContextualAnimSceneBindingContext::GetAnimInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 404 · prototype

```
UE_API UAnimInstance * FContextualAnimSceneBindingContext::GetAnimInstance() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211794)

<a id="sym-212088"></a>

## FContextualAnimSceneBindingContext::GetSkeletalMeshComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 406 · prototype

```
UE_API USkeletalMeshComponent * FContextualAnimSceneBindingContext::GetSkeletalMeshComponent() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211795)

<a id="sym-212089"></a>

## FContextualAnimSceneBindingContext::GetSceneActorComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 408 · prototype

```
UE_API UContextualAnimSceneActorComponent * FContextualAnimSceneBindingContext::GetSceneActorComponent() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211793)

<a id="sym-212090"></a>

## FContextualAnimSceneBindingContext::GetCharacterMovementComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 410 · prototype

```
UE_API UCharacterMovementComponent * FContextualAnimSceneBindingContext::GetCharacterMovementComponent() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211796)

<a id="sym-212091"></a>

## FContextualAnimSceneBindingContext::GetMotionWarpingComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 412 · prototype

```
UE_API UMotionWarpingComponent * FContextualAnimSceneBindingContext::GetMotionWarpingComponent() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211797)

<a id="sym-212092"></a>

## FContextualAnimSceneBindingContext::SetExternalTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 414 · prototype

```
UE_API void FContextualAnimSceneBindingContext::SetExternalTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0212.md#sym-211786)

<a id="sym-212093"></a>

## FContextualAnimSceneBindingContext::GetTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 416 · prototype

```
UE_API FTransform FContextualAnimSceneBindingContext::GetTransform() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211791)

<a id="sym-212094"></a>

## FContextualAnimSceneBindingContext::GetVelocity

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 418 · prototype

```
UE_API FVector FContextualAnimSceneBindingContext::GetVelocity() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211792)

<a id="sym-212095"></a>

## FContextualAnimSceneBindingContext::AddGameplayTag

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 420 · prototype

```
UE_API void FContextualAnimSceneBindingContext::AddGameplayTag(const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0212.md#sym-211787)

<a id="sym-212096"></a>

## FContextualAnimSceneBindingContext::GetGameplayTags

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 422 · function

```
const FGameplayTagContainer & FContextualAnimSceneBindingContext::GetGameplayTags() const
```

Границы Ctags · строки 422–422

```
422 Возвращает ExternalGameplayTags
```

<a id="sym-212097"></a>

## FContextualAnimSceneBindingContext::HasMatchingGameplayTag

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 424 · prototype

```
UE_API bool FContextualAnimSceneBindingContext::HasMatchingGameplayTag(const FGameplayTag & TagToCheck) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211788)

<a id="sym-212098"></a>

## FContextualAnimSceneBindingContext::HasAllMatchingGameplayTags

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 426 · prototype

```
UE_API bool FContextualAnimSceneBindingContext::HasAllMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211789)

<a id="sym-212099"></a>

## FContextualAnimSceneBindingContext::HasAnyMatchingGameplayTags

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 428 · prototype

```
UE_API bool FContextualAnimSceneBindingContext::HasAnyMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211790)

<a id="sym-212100"></a>

## FContextualAnimSceneBinding::FContextualAnimSceneBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 463 · function

```
FContextualAnimSceneBinding::FContextualAnimSceneBinding()
```

AST · строки 463–463

```
463 Пустое тело функции.
```

<a id="sym-212101"></a>

## FContextualAnimSceneBinding::FContextualAnimSceneBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 464 · prototype

```
UE_API FContextualAnimSceneBinding::FContextualAnimSceneBinding(const FContextualAnimSceneBindingContext & InContext,const FContextualAnimTrack & InAnimTrack)
```

[Разбор связанной реализации](symbols-0212.md#sym-211798)

<a id="sym-212102"></a>

## FContextualAnimSceneBinding::GetContext

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 466 · function

```
const FContextualAnimSceneBindingContext & FContextualAnimSceneBinding::GetContext() const
```

Границы Ctags · строки 466–466

```
466 Возвращает Context
```

<a id="sym-212103"></a>

## FContextualAnimSceneBinding::GetContext

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 467 · function

```
FContextualAnimSceneBindingContext & FContextualAnimSceneBinding::GetContext()
```

Границы Ctags · строки 467–467

```
467 Возвращает Context
```

<a id="sym-212104"></a>

## FContextualAnimSceneBinding::GetActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 468 · function

```
AActor * FContextualAnimSceneBinding::GetActor() const
```

AST · строки 468–468

```
468 Возвращает GetContext().GetActor()
```

<a id="sym-212105"></a>

## FContextualAnimSceneBinding::GetTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 469 · function

```
FTransform FContextualAnimSceneBinding::GetTransform() const
```

AST · строки 469–469

```
469 Возвращает GetContext().GetTransform()
```

<a id="sym-212106"></a>

## FContextualAnimSceneBinding::GetVelocity

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 470 · function

```
FVector FContextualAnimSceneBinding::GetVelocity() const
```

AST · строки 470–470

```
470 Возвращает GetContext().GetVelocity()
```

<a id="sym-212107"></a>

## FContextualAnimSceneBinding::GetAnimInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 471 · function

```
UAnimInstance * FContextualAnimSceneBinding::GetAnimInstance() const
```

Возвращает результат Context.GetAnimInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает Context.GetAnimInstance()
```

<a id="sym-212108"></a>

## FContextualAnimSceneBinding::GetSkeletalMeshComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 472 · function

```
USkeletalMeshComponent * FContextualAnimSceneBinding::GetSkeletalMeshComponent() const
```

Возвращает результат Context.GetSkeletalMeshComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–472

```
472 Возвращает Context.GetSkeletalMeshComponent()
```

<a id="sym-212109"></a>

## FContextualAnimSceneBinding::GetSceneActorComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 473 · function

```
UContextualAnimSceneActorComponent * FContextualAnimSceneBinding::GetSceneActorComponent() const
```

Возвращает результат Context.GetSceneActorComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–473

```
473 Возвращает Context.GetSceneActorComponent()
```

<a id="sym-212110"></a>

## FContextualAnimSceneBinding::GetCharacterMovementComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 474 · function

```
UCharacterMovementComponent * FContextualAnimSceneBinding::GetCharacterMovementComponent() const
```

Возвращает результат Context.GetCharacterMovementComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–474

```
474 Возвращает Context.GetCharacterMovementComponent()
```

<a id="sym-212111"></a>

## FContextualAnimSceneBinding::GetMotionWarpingComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 475 · function

```
UMotionWarpingComponent * FContextualAnimSceneBinding::GetMotionWarpingComponent() const
```

Возвращает результат Context.GetMotionWarpingComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–475

```
475 Возвращает Context.GetMotionWarpingComponent()
```

<a id="sym-212112"></a>

## FContextualAnimSceneBinding::GetSectionIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 476 · function

```
int8 FContextualAnimSceneBinding::GetSectionIdx() const
```

AST · строки 476–476

```
476 Возвращает SectionIdx
```

<a id="sym-212113"></a>

## FContextualAnimSceneBinding::GetAnimSetIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 477 · function

```
int8 FContextualAnimSceneBinding::GetAnimSetIdx() const
```

AST · строки 477–477

```
477 Возвращает AnimSetIdx
```

<a id="sym-212114"></a>

## FContextualAnimSceneBinding::GetAnimTrackIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 478 · function

```
int8 FContextualAnimSceneBinding::GetAnimTrackIdx() const
```

AST · строки 478–478

```
478 Возвращает AnimTrackIdx
```

<a id="sym-212115"></a>

## FContextualAnimSceneBinding::GetIKTargetTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 480 · prototype

```
UE_API FTransform FContextualAnimSceneBinding::GetIKTargetTransform(const FName & TrackName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211799)

<a id="sym-212116"></a>

## FContextualAnimSceneBinding::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 481 · prototype

```
UE_API FTransform FContextualAnimSceneBinding::GetAlignmentTransform(const FName & TrackName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211800)

<a id="sym-212117"></a>

## FContextualAnimSceneBinding::SetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 483 · prototype

```
UE_API void FContextualAnimSceneBinding::SetAnimTrack(const FContextualAnimTrack & InAnimTrack)
```

[Разбор связанной реализации](symbols-0212.md#sym-211801)

<a id="sym-212118"></a>

## FContextualAnimSceneBinding::GetAnimMontageTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 486 · prototype

```
UE_API float FContextualAnimSceneBinding::GetAnimMontageTime() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211803)

Комментарий исходника

```
Return the current playback time of the animation this actor is playing
```

<a id="sym-212119"></a>

## FContextualAnimSceneBinding::GetCurrentSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 488 · prototype

```
UE_API FName FContextualAnimSceneBinding::GetCurrentSection() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211804)

<a id="sym-212120"></a>

## FContextualAnimSceneBinding::GetCurrentSectionIndex

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 490 · prototype

```
UE_API int32 FContextualAnimSceneBinding::GetCurrentSectionIndex() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211805)

<a id="sym-212121"></a>

## FContextualAnimSceneBinding::GetAnimMontageInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 493 · prototype

```
UE_API FAnimMontageInstance * FContextualAnimSceneBinding::GetAnimMontageInstance() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211802)

Комментарий исходника

```
Returns the ActiveMontageInstance or null in the case of static actors
```

<a id="sym-212122"></a>

## FContextualAnimSceneBinding::GetAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 497 · function

```
UAnimSequenceBase * FContextualAnimSceneBinding::GetAnimation() const
```

AST · строки 497–497

```
497 Возвращает Animation
```

<a id="sym-212123"></a>

## FContextualAnimSceneBinding::GetAlignmentData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 499 · function

```
FContextualAnimAlignmentTrackContainer & FContextualAnimSceneBinding::GetAlignmentData()
```

Границы Ctags · строки 499–499

```
499 Возвращает AlignmentData
```

<a id="sym-212124"></a>

## FContextualAnimSceneBinding::GetAlignmentData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 500 · function

```
const FContextualAnimAlignmentTrackContainer & FContextualAnimSceneBinding::GetAlignmentData() const
```

Границы Ctags · строки 500–500

```
500 Возвращает AlignmentData
```

<a id="sym-212125"></a>

## FContextualAnimSceneBinding::GetIKTargetData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 502 · function

```
FContextualAnimAlignmentTrackContainer & FContextualAnimSceneBinding::GetIKTargetData()
```

Границы Ctags · строки 502–502

```
502 Возвращает IKTargetData
```

<a id="sym-212126"></a>

## FContextualAnimSceneBinding::GetIKTargetData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 503 · function

```
const FContextualAnimAlignmentTrackContainer & FContextualAnimSceneBinding::GetIKTargetData() const
```

Границы Ctags · строки 503–503

```
503 Возвращает IKTargetData
```

<a id="sym-212127"></a>

## FContextualAnimSceneBinding::GetMeshToScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 505 · function

```
const FTransform & FContextualAnimSceneBinding::GetMeshToScene() const
```

Границы Ctags · строки 505–505

```
505 Возвращает MeshToScene
```

<a id="sym-212128"></a>

## FContextualAnimSceneBinding::GetMeshToScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 506 · function

```
FTransform & FContextualAnimSceneBinding::GetMeshToScene()
```

Границы Ctags · строки 506–506

```
506 Возвращает MeshToScene
```

<a id="sym-212129"></a>

## FContextualAnimSceneBinding::SetOverrideData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 508 · prototype

```
void FContextualAnimSceneBinding::SetOverrideData(const FContextualAnimationOverrideData & InData)
```

[Разбор связанной реализации](symbols-0212.md#sym-211777)

<a id="sym-212130"></a>

## FContextualAnimSceneBindings::FContextualAnimSceneBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 549 · function

```
FContextualAnimSceneBindings::FContextualAnimSceneBindings()
```

AST · строки 549–549

```
549 Пустое тело функции.
```

<a id="sym-212131"></a>

## FContextualAnimSceneBindings::FContextualAnimSceneBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 552 · prototype

```
UE_API FContextualAnimSceneBindings::FContextualAnimSceneBindings(const UContextualAnimSceneAsset & InSceneAsset,int32 InSectionIdx,int32 InAnimSetIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211806)

<a id="sym-212132"></a>

## FContextualAnimSceneBindings::FContextualAnimSceneBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 554 · prototype

```
UE_API FContextualAnimSceneBindings::FContextualAnimSceneBindings(const UContextualAnimSceneAsset & InSceneAsset)
```

[Разбор связанной реализации](symbols-0212.md#sym-211807)

<a id="sym-212133"></a>

## FContextualAnimSceneBindings::FindBindingByActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 556 · function

```
const FContextualAnimSceneBinding * FContextualAnimSceneBindings::FindBindingByActor(const AActor * Actor) const
```

AST · строки 556–559

```
558 Возвращает Actor ? Data.FindByPredicate([Actor](const FContextualAnimSceneBinding& Item) { return Item.GetActor() == Actor; }) : nullptr
```

<a id="sym-212134"></a>

## FContextualAnimSceneBindings::FindBindingByActor::__anon1d262d530102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 558 · function

```
FContextualAnimSceneBindings::FindBindingByActor::__anon1d262d530102(const FContextualAnimSceneBinding& Item)
```

Лямбда AST · строки 558–558

```
558 Захват лямбды — [Actor]
558 Возвращает Item.GetActor() == Actor
```

<a id="sym-212135"></a>

## FContextualAnimSceneBindings::FindBindingByActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 561 · function

```
FContextualAnimSceneBinding * FContextualAnimSceneBindings::FindBindingByActor(const AActor * Actor)
```

AST · строки 561–564

```
563 Возвращает Actor ? Data.FindByPredicate([Actor](const FContextualAnimSceneBinding& Item) { return Item.GetActor() == Actor; }) : nullptr
```

<a id="sym-212136"></a>

## FContextualAnimSceneBindings::FindBindingByActor::__anon1d262d530202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 563 · function

```
FContextualAnimSceneBindings::FindBindingByActor::__anon1d262d530202(const FContextualAnimSceneBinding& Item)
```

Лямбда AST · строки 563–563

```
563 Захват лямбды — [Actor]
563 Возвращает Item.GetActor() == Actor
```

<a id="sym-212137"></a>

## FContextualAnimSceneBindings::FindBindingByRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 566 · function

```
const FContextualAnimSceneBinding * FContextualAnimSceneBindings::FindBindingByRole(const FName & Role) const
```

AST · строки 566–569

```
568 Возвращает Role != NAME_None ? Data.FindByPredicate([this, &Role](const FContextualAnimSceneBinding& Item) { return GetAnimTrackFromBinding(Item).Role == Role; }) : nullptr
```

<a id="sym-212138"></a>

## FContextualAnimSceneBindings::FindBindingByRole::__anon1d262d530302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 568 · function

```
FContextualAnimSceneBindings::FindBindingByRole::__anon1d262d530302(const FContextualAnimSceneBinding& Item)
```

Лямбда AST · строки 568–568

```
568 Захват лямбды — [this, &Role]
568 Возвращает GetAnimTrackFromBinding(Item).Role == Role
```

<a id="sym-212139"></a>

## FContextualAnimSceneBindings::AddReferencedObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 571 · prototype

```
UE_API void FContextualAnimSceneBindings::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0212.md#sym-211809)

<a id="sym-212140"></a>

## FContextualAnimSceneBindings::GetID

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 573 · function

```
uint8 FContextualAnimSceneBindings::GetID() const
```

AST · строки 573–573

```
573 Возвращает Id
```

<a id="sym-212141"></a>

## FContextualAnimSceneBindings::GetSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 574 · function

```
const UContextualAnimSceneAsset * FContextualAnimSceneBindings::GetSceneAsset() const
```

AST · строки 574–574

```
574 Возвращает SceneAsset
```

<a id="sym-212142"></a>

## FContextualAnimSceneBindings::GetSectionIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 577 · function

```
int32 FContextualAnimSceneBindings::GetSectionIdx() const
```

AST · строки 577–577

```
577 Возвращает SectionIdx_DEPRECATED
```

<a id="sym-212143"></a>

## FContextualAnimSceneBindings::GetAnimSetIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 580 · function

```
int32 FContextualAnimSceneBindings::GetAnimSetIdx() const
```

AST · строки 580–580

```
580 Возвращает AnimSetIdx_DEPRECATED
```

<a id="sym-212144"></a>

## FContextualAnimSceneBindings::Num

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 582 · function

```
int32 FContextualAnimSceneBindings::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–582

```
582 Возвращает Data.Num()
```

<a id="sym-212145"></a>

## FContextualAnimSceneBindings::Add

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 583 · function

```
int32 FContextualAnimSceneBindings::Add(const FContextualAnimSceneBinding & NewData)
```

Возвращает результат Data.Add с аргументами NewData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–583

```
583 Возвращает Data.Add(NewData)
```

<a id="sym-212146"></a>

## FContextualAnimSceneBindings::GetBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 584 · function

```
const TArray<FContextualAnimSceneBinding> & FContextualAnimSceneBindings::GetBindings() const
```

Границы Ctags · строки 584–584

```
584 Возвращает Data
```

<a id="sym-212147"></a>

## FContextualAnimSceneBindings::begin

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 586 · function

```
TArray<FContextualAnimSceneBinding>::RangedForIteratorType FContextualAnimSceneBindings::begin()
```

Возвращает результат Data.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–586

```
586 Возвращает Data.begin()
```

<a id="sym-212148"></a>

## FContextualAnimSceneBindings::begin

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 587 · function

```
TArray<FContextualAnimSceneBinding>::RangedForConstIteratorType FContextualAnimSceneBindings::begin() const
```

Возвращает результат Data.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–587

```
587 Возвращает Data.begin()
```

<a id="sym-212149"></a>

## FContextualAnimSceneBindings::end

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 588 · function

```
TArray<FContextualAnimSceneBinding>::RangedForIteratorType FContextualAnimSceneBindings::end()
```

Возвращает результат Data.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–588

```
588 Возвращает Data.end()
```

<a id="sym-212150"></a>

## FContextualAnimSceneBindings::end

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 589 · function

```
TArray<FContextualAnimSceneBinding>::RangedForConstIteratorType FContextualAnimSceneBindings::end() const
```

Возвращает результат Data.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–589

```
589 Возвращает Data.end()
```

<a id="sym-212151"></a>

## FContextualAnimSceneBindings::CheckConditions

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 591 · prototype

```
UE_API bool FContextualAnimSceneBindings::CheckConditions(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,int32 AnimSetIdx,const TMap<FName,FContextualAnimSceneBindingContext> & Params)
```

[Разбор связанной реализации](symbols-0212.md#sym-211826)

<a id="sym-212152"></a>

## FContextualAnimSceneBindings::TryCreateBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 592 · prototype

```
UE_API bool FContextualAnimSceneBindings::TryCreateBindings(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,int32 AnimSetIdx,const TMap<FName,FContextualAnimSceneBindingContext> & Params,FContextualAnimSceneBindings & OutBindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211828)

<a id="sym-212153"></a>

## FContextualAnimSceneBindings::TryCreateBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 593 · prototype

```
UE_API bool FContextualAnimSceneBindings::TryCreateBindings(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,const TMap<FName,FContextualAnimSceneBindingContext> & Params,FContextualAnimSceneBindings & OutBindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211831)

<a id="sym-212154"></a>

## FContextualAnimSceneBindings::TryCreateBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 594 · prototype

```
UE_API bool FContextualAnimSceneBindings::TryCreateBindings(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,int32 AnimSetIdx,const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Secondary,FContextualAnimSceneBindings & OutBindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211829)

<a id="sym-212155"></a>

## FContextualAnimSceneBindings::TryCreateBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 595 · prototype

```
UE_API bool FContextualAnimSceneBindings::TryCreateBindings(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Secondary,FContextualAnimSceneBindings & OutBindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211833)

<a id="sym-212156"></a>

## FContextualAnimSceneBindings::FindAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 596 · prototype

```
UE_API int32 FContextualAnimSceneBindings::FindAnimSet(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,const TMap<FName,FContextualAnimSceneBindingContext> & Params)
```

[Разбор связанной реализации](symbols-0212.md#sym-211830)

<a id="sym-212157"></a>

## FContextualAnimSceneBindings::BindActorToRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 598 · prototype

```
UE_API bool FContextualAnimSceneBindings::BindActorToRole(AActor & ActorRef,FName Role,int32 SectionIdx,int32 AnimSetIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211820)

<a id="sym-212158"></a>

## FContextualAnimSceneBindings::SetRoleWarpTarget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 600 · prototype

```
UE_API bool FContextualAnimSceneBindings::SetRoleWarpTarget(const FName Role,const FName WarpTargetName,const FTransform & Transform)
```

Реализация для этой записи пока не установлена.

<a id="sym-212159"></a>

## FContextualAnimSceneBindings::CalculateWarpPoints

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 603 · prototype

```
UE_API void FContextualAnimSceneBindings::CalculateWarpPoints(TArray<FContextualAnimWarpPoint> & OutWarpPoints) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211834)

<a id="sym-212160"></a>

## FContextualAnimSceneBindings::CalculateWarpPoints

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 605 · prototype

```
UE_API void FContextualAnimSceneBindings::CalculateWarpPoints(TArray<FContextualAnimWarpPoint> & OutWarpPoints,int32 SectionIdx) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211835)

<a id="sym-212161"></a>

## FContextualAnimSceneBindings::CalculateWarpPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 607 · prototype

```
UE_API bool FContextualAnimSceneBindings::CalculateWarpPoint(const FContextualAnimWarpPointDefinition & WarpPointDef,FContextualAnimWarpPoint & OutWarpPoint) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211836)

<a id="sym-212162"></a>

## FContextualAnimSceneBindings::GetAnimTrackFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 609 · prototype

```
UE_API const FContextualAnimTrack & FContextualAnimSceneBindings::GetAnimTrackFromBinding(const FContextualAnimSceneBinding & Binding) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211821)

<a id="sym-212163"></a>

## FContextualAnimSceneBindings::GetRoleFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 610 · prototype

```
UE_API const FName & FContextualAnimSceneBindings::GetRoleFromBinding(const FContextualAnimSceneBinding & Binding) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211825)

<a id="sym-212164"></a>

## FContextualAnimSceneBindings::GetAlignmentTransformFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 611 · prototype

```
UE_API FTransform FContextualAnimSceneBindings::GetAlignmentTransformFromBinding(const FContextualAnimSceneBinding & Binding,const FName & TrackName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211824)

<a id="sym-212165"></a>

## FContextualAnimSceneBindings::GetIKTargetDefContainerFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 612 · prototype

```
UE_API const FContextualAnimIKTargetDefContainer & FContextualAnimSceneBindings::GetIKTargetDefContainerFromBinding(const FContextualAnimSceneBinding & Binding) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211822)

<a id="sym-212166"></a>

## FContextualAnimSceneBindings::GetIKTargetTransformFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 613 · prototype

```
UE_API FTransform FContextualAnimSceneBindings::GetIKTargetTransformFromBinding(const FContextualAnimSceneBinding & Binding,const FName & TrackName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211823)

<a id="sym-212167"></a>

## FContextualAnimSceneBindings::ShouldSyncAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 616 · prototype

```
UE_API bool FContextualAnimSceneBindings::ShouldSyncAnimation() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211813)

<a id="sym-212168"></a>

## FContextualAnimSceneBindings::ShouldBindingSyncAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 618 · prototype

```
UE_API bool FContextualAnimSceneBindings::ShouldBindingSyncAnimation(const FContextualAnimSceneBinding & Binding) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211814)

<a id="sym-212169"></a>

## FContextualAnimSceneBindings::GetSyncLeader

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 619 · prototype

```
UE_API const FContextualAnimSceneBinding * FContextualAnimSceneBindings::GetSyncLeader() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211816)

<a id="sym-212170"></a>

## FContextualAnimSceneBindings::GetPrimaryBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 620 · prototype

```
UE_API const FContextualAnimSceneBinding * FContextualAnimSceneBindings::GetPrimaryBinding() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211818)

<a id="sym-212171"></a>

## FContextualAnimSceneBindings::IsValid

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 622 · prototype

```
UE_API bool FContextualAnimSceneBindings::IsValid() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211810)

<a id="sym-212172"></a>

## FContextualAnimSceneBindings::Reset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 624 · prototype

```
UE_API void FContextualAnimSceneBindings::Reset()
```

[Разбор связанной реализации](symbols-0212.md#sym-211811)

<a id="sym-212173"></a>

## FContextualAnimSceneBindings::Clear

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 626 · prototype

```
UE_API void FContextualAnimSceneBindings::Clear()
```

[Разбор связанной реализации](symbols-0212.md#sym-211812)

<a id="sym-212174"></a>

## FContextualAnimSceneBindings::GenerateUniqueId

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 628 · prototype

```
UE_API void FContextualAnimSceneBindings::GenerateUniqueId()
```

[Разбор связанной реализации](symbols-0212.md#sym-211808)

<a id="sym-212175"></a>

## FContextualAnimSceneBindings::FindAnimSetForTransitionTo

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 630 · prototype

```
UE_API int32 FContextualAnimSceneBindings::FindAnimSetForTransitionTo(int32 NewSectionIdx) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211832)

<a id="sym-212176"></a>

## FContextualAnimSceneBindings::TransitionTo

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 631 · prototype

```
UE_API void FContextualAnimSceneBindings::TransitionTo(int32 NewSectionIdx,int32 NewAnimSetIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211837)

<a id="sym-212177"></a>

## FContextualAnimSceneBindings::RemoveActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 633 · prototype

```
UE_API bool FContextualAnimSceneBindings::RemoveActor(AActor & ActorRef)
```

[Разбор связанной реализации](symbols-0212.md#sym-211838)

<a id="sym-212178"></a>

## FContextualAnimSceneBindings::AreAllBindingsInTheSameSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 635 · prototype

```
UE_API bool FContextualAnimSceneBindings::AreAllBindingsInTheSameSection() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211815)

<a id="sym-212179"></a>

## FContextualAnimSceneBindings::SetOverrideProvider

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 637 · prototype

```
UE_API void FContextualAnimSceneBindings::SetOverrideProvider(const TScriptInterface<IContextualAnimOverrideInterface> & Provider)
```

[Разбор связанной реализации](symbols-0212.md#sym-211839)

<a id="sym-212180"></a>

## FContextualAnimSceneBindings::GetOverrideProvider

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 639 · function

```
const TScriptInterface<IContextualAnimOverrideInterface> & FContextualAnimSceneBindings::GetOverrideProvider() const
```

Границы Ctags · строки 639–639

```
639 Возвращает OverrideProviderInterface
```

<a id="sym-212181"></a>

## FContextualAnimSceneBindings::UpdateBindingOverridesIfNeeded

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 645 · prototype

```
UE_API bool FContextualAnimSceneBindings::UpdateBindingOverridesIfNeeded()
```

[Разбор связанной реализации](symbols-0212.md#sym-211840)

Комментарий исходника

```
Updates Each Bindings Overrides, Including Animation, Alignment IK, ETC 
Returns True is there is a valid Scene and Override Provider
```

<a id="sym-212182"></a>

## FContextualAnimStartSceneParams::Reset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 699 · function

```
void FContextualAnimStartSceneParams::Reset()
```

AST · строки 699–705

```
701 Вызывает RoleToActorMap.Reset()
702 Записывает в SectionIdx значение INDEX_NONE
703 Записывает в AnimSetIdx значение INDEX_NONE
704 Вызывает WarpPoints.Reset()
```

<a id="sym-212183"></a>

## FContextualAnimQueryResult::Reset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 734 · function

```
void FContextualAnimQueryResult::Reset()
```

AST · строки 734–740

```
736 Вызывает Animation.Reset()
737 Записывает в EntryTransform значение SyncTransform = FTransform::Identity
738 Записывает в AnimStartTime значение 0.f
739 Записывает в AnimSetIdx значение INDEX_NONE
```

<a id="sym-212184"></a>

## FContextualAnimQueryResult::IsValid

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 742 · function

```
bool FContextualAnimQueryResult::IsValid() const
```

Результат определяет оператор != для левого операнда AnimSetIdx и правого операнда INDEX_NONE.

AST · строки 742–742

```
742 Возвращает AnimSetIdx != INDEX_NONE
```

<a id="sym-212185"></a>

## FContextualAnimQueryParams::FContextualAnimQueryParams

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 766 · function

```
FContextualAnimQueryParams::FContextualAnimQueryParams()
```

AST · строки 766–766

```
766 Пустое тело функции.
```

<a id="sym-212186"></a>

## FContextualAnimQueryParams::FContextualAnimQueryParams

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 768 · function

```
FContextualAnimQueryParams::FContextualAnimQueryParams(const AActor * InQuerier,bool bInComplexQuery,bool bInFindAnimStartTime)
```

AST · строки 768–769

```
769 Инициализирует — : Querier(InQuerier), bComplexQuery(bInComplexQuery), bFindAnimStartTime(bInFindAnimStartTime)
769 Пустое тело функции.
```

<a id="sym-212187"></a>

## FContextualAnimQueryParams::FContextualAnimQueryParams

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimTypes.h, строка 771 · function

```
FContextualAnimQueryParams::FContextualAnimQueryParams(const FTransform & InQueryTransform,bool bInComplexQuery,bool bInFindAnimStartTime)
```

AST · строки 771–772

```
772 Инициализирует — : QueryTransform(InQueryTransform), bComplexQuery(bInComplexQuery), bFindAnimStartTime(bInFindAnimStartTime)
772 Пустое тело функции.
```

<a id="sym-212188"></a>

## UContextualAnimUtilities::ExtractLocalSpacePose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 38 · prototype

```
UE_API void UContextualAnimUtilities::ExtractLocalSpacePose(const UAnimSequenceBase * Animation,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCompactPose & OutPose)
```

[Разбор связанной реализации](symbols-0212.md#sym-211841)

Комментарий исходника

```
Helper function to extract local space pose from an animation at a given time.
If the supplied animation is a montage it will extract the pose from the first track
IMPORTANT: This function expects you to add a MemMark (FMemMark Mark(FMemStack::Get());) at the correct scope if you are using it from outside world's tick
```

<a id="sym-212189"></a>

## UContextualAnimUtilities::ExtractComponentSpacePose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 45 · prototype

```
UE_API void UContextualAnimUtilities::ExtractComponentSpacePose(const UAnimSequenceBase * Animation,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCSPose<FCompactPose> & OutPose)
```

[Разбор связанной реализации](symbols-0212.md#sym-211842)

Комментарий исходника

```
Helper function to extract component space pose from an animation at a given time
If the supplied animation is a montage it will extract the pose from the first track
IMPORTANT: This function expects you to add a MemMark (FMemMark Mark(FMemStack::Get());) at the correct scope if you are using it from outside world's tick
```

<a id="sym-212190"></a>

## UContextualAnimUtilities::ExtractRootMotionFromAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 48 · prototype

```
UE_API FTransform UContextualAnimUtilities::ExtractRootMotionFromAnimation(const UAnimSequenceBase * Animation,float StartTime,float EndTime)
```

[Разбор связанной реализации](symbols-0212.md#sym-211843)

Комментарий исходника

```
Extract Root Motion transform from a contiguous position range
```

<a id="sym-212191"></a>

## UContextualAnimUtilities::ExtractRootTransformFromAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 51 · prototype

```
UE_API FTransform UContextualAnimUtilities::ExtractRootTransformFromAnimation(const UAnimSequenceBase * Animation,float Time)
```

[Разбор связанной реализации](symbols-0212.md#sym-211844)

Комментарий исходника

```
Extract root bone transform at a given time
```

<a id="sym-212192"></a>

## UContextualAnimUtilities::BP_DrawDebugPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 54 · prototype

```
UE_API void UContextualAnimUtilities::BP_DrawDebugPose(const UObject * WorldContextObject,const UAnimSequenceBase * Animation,float Time,FTransform LocalToWorldTransform,FLinearColor Color,float LifeTime,float Thickness)
```

[Разбор связанной реализации](symbols-0212.md#sym-211845)

<a id="sym-212193"></a>

## UContextualAnimUtilities::DrawPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 57 · prototype

```
UE_API void UContextualAnimUtilities::DrawPose(const UWorld * World,const UAnimSequenceBase * Animation,float Time,FTransform LocalToWorldTransform,FLinearColor Color,float LifeTime,float Thickness)
```

[Разбор связанной реализации](symbols-0212.md#sym-211846)

<a id="sym-212194"></a>

## UContextualAnimUtilities::DrawPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 58 · prototype

```
UE_API void UContextualAnimUtilities::DrawPose(FPrimitiveDrawInterface * PDI,const UAnimSequenceBase * Animation,float Time,FTransform LocalToWorldTransform,FLinearColor Color,float Thickness)
```

[Разбор связанной реализации](symbols-0212.md#sym-211848)

<a id="sym-212195"></a>

## UContextualAnimUtilities::DrawPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 59 · prototype

```
UE_API void UContextualAnimUtilities::DrawPose(const UAnimSequenceBase * Animation,float Time,FTransform LocalToWorldTransform,FLinearColor Color,float LifeTime,float Thickness,FDrawLineFunction DrawFunction)
```

[Разбор связанной реализации](symbols-0212.md#sym-211850)

<a id="sym-212196"></a>

## UContextualAnimUtilities::DrawDebugAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 61 · prototype

```
UE_API void UContextualAnimUtilities::DrawDebugAnimSet(const UWorld * World,const UContextualAnimSceneAsset & SceneAsset,const FContextualAnimSet & AnimSet,float Time,const FTransform & ToWorldTransform,const FColor & Color,float LifeTime,float Thickness)
```

[Разбор связанной реализации](symbols-0212.md#sym-211851)

<a id="sym-212197"></a>

## UContextualAnimUtilities::FindFirstWarpingWindowForWarpTarget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 63 · prototype

```
UE_API const FAnimNotifyEvent * UContextualAnimUtilities::FindFirstWarpingWindowForWarpTarget(const UAnimSequenceBase * Animation,FName WarpTargetName)
```

[Разбор связанной реализации](symbols-0212.md#sym-211852)

<a id="sym-212198"></a>

## UContextualAnimUtilities::TryGetMeshComponentWithSocket

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 65 · prototype

```
UE_API UMeshComponent * UContextualAnimUtilities::TryGetMeshComponentWithSocket(const AActor * Actor,FName SocketName)
```

[Разбор связанной реализации](symbols-0212.md#sym-211854)

<a id="sym-212199"></a>

## UContextualAnimUtilities::TryGetSkeletalMeshComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 67 · prototype

```
UE_API USkeletalMeshComponent * UContextualAnimUtilities::TryGetSkeletalMeshComponent(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0212.md#sym-211855)

<a id="sym-212200"></a>

## UContextualAnimUtilities::TryGetAnimInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 69 · prototype

```
UE_API UAnimInstance * UContextualAnimUtilities::TryGetAnimInstance(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0212.md#sym-211856)

<a id="sym-212201"></a>

## UContextualAnimUtilities::TryGetActiveAnimMontageInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 71 · prototype

```
UE_API FAnimMontageInstance * UContextualAnimUtilities::TryGetActiveAnimMontageInstance(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0212.md#sym-211857)

<a id="sym-212202"></a>

## UContextualAnimUtilities::GetSyncTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 73 · prototype

```
UE_API float UContextualAnimUtilities::GetSyncTimeForWarpSection(const UAnimSequenceBase * Animation,const FName & WarpSectionName)
```

[Разбор связанной реализации](symbols-0212.md#sym-211858)

<a id="sym-212203"></a>

## UContextualAnimUtilities::GetStartAndEndTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 75 · prototype

```
UE_API void UContextualAnimUtilities::GetStartAndEndTimeForWarpSection(const UAnimSequenceBase * Animation,const FName & WarpSectionName,float & OutStartTime,float & OutEndTime)
```

[Разбор связанной реализации](symbols-0212.md#sym-211859)

<a id="sym-212204"></a>

## UContextualAnimUtilities::GetStartAndEndTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 78 · prototype

```
UE_API FName UContextualAnimUtilities::GetStartAndEndTimeForWarpSection(const UAnimSequenceBase * Animation,int32 DesiredWarpSectionOrdinal,float & OutStartTime,float & OutEndTime)
```

[Разбор связанной реализации](symbols-0212.md#sym-211860)

Комментарий исходника

```
Returns the start/end time and warp target name of the Nth distinct warp section found sequentially in the animation's motion warping notifies
```

<a id="sym-212205"></a>

## UContextualAnimUtilities::GenerateAlignmentTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 80 · prototype

```
UE_API void UContextualAnimUtilities::GenerateAlignmentTrack(const UContextualAnimSceneAsset & SceneAsset,const FContextualAnimSceneBinding & InBinding,const FContextualAnimSceneBindings & InBindings,FContextualAnimAlignmentTrackContainer & Container)
```

[Разбор связанной реализации](symbols-0212.md#sym-211861)

<a id="sym-212206"></a>

## UContextualAnimUtilities::GenerateIKTargetTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 81 · prototype

```
UE_API void UContextualAnimUtilities::GenerateIKTargetTrack(const UContextualAnimSceneAsset & SceneAsset,const FContextualAnimSceneBinding & InBinding,const FContextualAnimSceneBindings & InBindings,FContextualAnimAlignmentTrackContainer & Container)
```

[Разбор связанной реализации](symbols-0212.md#sym-211864)

<a id="sym-212207"></a>

## UContextualAnimUtilities::DrawSector

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 84 · prototype

```
UE_API void UContextualAnimUtilities::DrawSector(FPrimitiveDrawInterface & PDI,const FVector & Origin,const FVector & Direction,float MinDistance,float MaxDistance,float MinAngle,float MaxAngle,const FLinearColor & Color,uint8 DepthPriority,float Thickness,bool bDashedLine)
```

[Разбор связанной реализации](symbols-0212.md#sym-211868)

<a id="sym-212208"></a>

## UContextualAnimUtilities::BP_CreateContextualAnimSceneBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 87 · prototype

```
UE_API bool UContextualAnimUtilities::BP_CreateContextualAnimSceneBindings(const UContextualAnimSceneAsset * SceneAsset,const TMap<FName,FContextualAnimSceneBindingContext> & Params,FContextualAnimSceneBindings & OutBindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211869)

<a id="sym-212209"></a>

## UContextualAnimUtilities::BP_CreateContextualAnimSceneBindingsForTwoActors

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 90 · prototype

```
UE_API bool UContextualAnimUtilities::BP_CreateContextualAnimSceneBindingsForTwoActors(const UContextualAnimSceneAsset * SceneAsset,const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Secondary,FContextualAnimSceneBindings & OutBindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211870)

<a id="sym-212210"></a>

## UContextualAnimUtilities::BP_AddContextualAnimationOverrideProvider

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 93 · prototype

```
UE_API void UContextualAnimUtilities::BP_AddContextualAnimationOverrideProvider(FContextualAnimSceneBindings & InBindings,TScriptInterface<IContextualAnimOverrideInterface> & OverrideProvider,FContextualAnimSceneBindings & OutBindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211871)

<a id="sym-212211"></a>

## UContextualAnimUtilities::BP_Montage_GetSectionStartAndEndTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 99 · prototype

```
UE_API void UContextualAnimUtilities::BP_Montage_GetSectionStartAndEndTime(const UAnimMontage * Montage,int32 SectionIndex,float & OutStartTime,float & OutEndTime)
```

[Разбор связанной реализации](symbols-0212.md#sym-211865)

<a id="sym-212212"></a>

## UContextualAnimUtilities::BP_Montage_GetSectionTimeLeftFromPos

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 102 · prototype

```
UE_API float UContextualAnimUtilities::BP_Montage_GetSectionTimeLeftFromPos(const UAnimMontage * Montage,float Position)
```

[Разбор связанной реализации](symbols-0212.md#sym-211866)

<a id="sym-212213"></a>

## UContextualAnimUtilities::BP_Montage_GetSectionLength

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 105 · prototype

```
UE_API float UContextualAnimUtilities::BP_Montage_GetSectionLength(const UAnimMontage * Montage,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0212.md#sym-211867)

<a id="sym-212214"></a>

## UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPoints

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 112 · prototype

```
UE_API void UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPoints(const FContextualAnimSceneBindings & Bindings,TArray<FContextualAnimWarpPoint> & OutWarpPoints)
```

[Разбор связанной реализации](symbols-0212.md#sym-211876)

<a id="sym-212215"></a>

## UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPointsForSectionAtIndex

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 115 · prototype

```
UE_API void UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPointsForSectionAtIndex(const FContextualAnimSceneBindings & Bindings,int32 SectionIdx,TArray<FContextualAnimWarpPoint> & OutWarpPoints)
```

[Разбор связанной реализации](symbols-0212.md#sym-211877)

<a id="sym-212216"></a>

## UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 119 · prototype

```
UE_API void UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForBindings(const FContextualAnimSceneBindings & Bindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211878)

<a id="sym-212217"></a>

## UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForSectionAtIndex

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 122 · prototype

```
UE_API void UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForSectionAtIndex(const FContextualAnimSceneBindings & Bindings,int32 SectionIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211879)

<a id="sym-212218"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 125 · function

```
const TArray<FContextualAnimSceneBinding> & UContextualAnimUtilities::BP_SceneBindings_GetBindings(const FContextualAnimSceneBindings & Bindings)
```

Возвращает результат Bindings.GetBindings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–125

```
125 Возвращает Bindings.GetBindings()
```

<a id="sym-212219"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetBindingByRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 128 · prototype

```
UE_API const FContextualAnimSceneBinding & UContextualAnimUtilities::BP_SceneBindings_GetBindingByRole(const FContextualAnimSceneBindings & Bindings,FName Role)
```

[Разбор связанной реализации](symbols-0212.md#sym-211873)

<a id="sym-212220"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetBindingByActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 131 · prototype

```
UE_API const FContextualAnimSceneBinding & UContextualAnimUtilities::BP_SceneBindings_GetBindingByActor(const FContextualAnimSceneBindings & Bindings,const AActor * Actor)
```

[Разбор связанной реализации](symbols-0212.md#sym-211874)

<a id="sym-212221"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetPrimaryBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 134 · prototype

```
UE_API const FContextualAnimSceneBinding & UContextualAnimUtilities::BP_SceneBindings_GetPrimaryBinding(const FContextualAnimSceneBindings & Bindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211875)

<a id="sym-212222"></a>

## UContextualAnimUtilities::BP_SceneBinding_GetAnimationFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 137 · prototype

```
UE_API const UAnimSequenceBase * UContextualAnimUtilities::BP_SceneBinding_GetAnimationFromBinding(const FContextualAnimSceneBindings & Bindings,const FContextualAnimSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0212.md#sym-211882)

<a id="sym-212223"></a>

## UContextualAnimUtilities::BP_SceneBinding_GetRoleFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 140 · prototype

```
UE_API FName UContextualAnimUtilities::BP_SceneBinding_GetRoleFromBinding(const FContextualAnimSceneBindings & Bindings,const FContextualAnimSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0212.md#sym-211883)

<a id="sym-212224"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 143 · function

```
const UContextualAnimSceneAsset * UContextualAnimUtilities::BP_SceneBindings_GetSceneAsset(const FContextualAnimSceneBindings & Bindings)
```

Возвращает результат Bindings.GetSceneAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает Bindings.GetSceneAsset()
```

<a id="sym-212225"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetIndices

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 147 · prototype

```
UE_API void UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetIndices(const FContextualAnimSceneBindings & Bindings,int32 & SectionIdx,int32 & AnimSetIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211872)

<a id="sym-212226"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNames

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 151 · prototype

```
UE_API void UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNames(const FContextualAnimSceneBindings & Bindings,FName & SectionName,FName & AnimSetName)
```

[Разбор связанной реализации](symbols-0212.md#sym-211885)

<a id="sym-212227"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNamesFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 154 · prototype

```
UE_API void UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNamesFromBinding(const FContextualAnimSceneBindings & Bindings,const FContextualAnimSceneBinding & Binding,FName & SectionName,FName & AnimSetName)
```

[Разбор связанной реализации](symbols-0212.md#sym-211886)

<a id="sym-212228"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToOtherRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 157 · prototype

```
UE_API FTransform UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToOtherRole(const FContextualAnimSceneBindings & Bindings,FName Role,FName RelativeToRole,float Time)
```

[Разбор связанной реализации](symbols-0212.md#sym-211880)

<a id="sym-212229"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToWarpPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 160 · prototype

```
UE_API FTransform UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToWarpPoint(const FContextualAnimSceneBindings & Bindings,FName Role,const FContextualAnimWarpPoint & WarpPoint,float Time)
```

[Разбор связанной реализации](symbols-0212.md#sym-211881)

<a id="sym-212230"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 163 · prototype

```
UE_API FTransform UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformFromBinding(const FContextualAnimSceneBindings & Bindings,const FContextualAnimSceneBinding & Binding,const FContextualAnimWarpPoint & WarpPoint)
```

[Разбор связанной реализации](symbols-0212.md#sym-211884)

<a id="sym-212231"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_MakeFromActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 169 · function

```
FContextualAnimSceneBindingContext UContextualAnimUtilities::BP_SceneBindingContext_MakeFromActor(AActor * Actor)
```

Возвращает результат FContextualAnimSceneBindingContext с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает FContextualAnimSceneBindingContext(Actor)
```

<a id="sym-212232"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_MakeFromActorWithExternalTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 172 · function

```
FContextualAnimSceneBindingContext UContextualAnimUtilities::BP_SceneBindingContext_MakeFromActorWithExternalTransform(AActor * Actor,FTransform ExternalTransform)
```

Возвращает результат FContextualAnimSceneBindingContext с аргументами Actor, ExternalTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает FContextualAnimSceneBindingContext(Actor, ExternalTransform)
```

<a id="sym-212233"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_GetActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 175 · function

```
AActor * UContextualAnimUtilities::BP_SceneBindingContext_GetActor(const FContextualAnimSceneBindingContext & BindingContext)
```

Возвращает результат BindingContext.GetActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает BindingContext.GetActor()
```

<a id="sym-212234"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_GetTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 178 · function

```
FTransform UContextualAnimUtilities::BP_SceneBindingContext_GetTransform(const FContextualAnimSceneBindingContext & BindingContext)
```

Возвращает результат BindingContext.GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает BindingContext.GetTransform()
```

<a id="sym-212235"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_GetVelocity

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 181 · function

```
FVector UContextualAnimUtilities::BP_SceneBindingContext_GetVelocity(const FContextualAnimSceneBindingContext & BindingContext)
```

Возвращает результат BindingContext.GetVelocity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает BindingContext.GetVelocity()
```

<a id="sym-212236"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_GetGameplayTags

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 184 · function

```
const FGameplayTagContainer & UContextualAnimUtilities::BP_SceneBindingContext_GetGameplayTags(const FContextualAnimSceneBindingContext & BindingContext)
```

Возвращает результат BindingContext.GetGameplayTags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184–184

```
184 Возвращает BindingContext.GetGameplayTags()
```

<a id="sym-212237"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_HasMatchingGameplayTag

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 187 · function

```
bool UContextualAnimUtilities::BP_SceneBindingContext_HasMatchingGameplayTag(const FContextualAnimSceneBindingContext & BindingContext,const FGameplayTag & TagToCheck)
```

Возвращает результат BindingContext.HasMatchingGameplayTag с аргументами TagToCheck. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает BindingContext.HasMatchingGameplayTag(TagToCheck)
```

<a id="sym-212238"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_HasAllMatchingGameplayTags

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 190 · function

```
bool UContextualAnimUtilities::BP_SceneBindingContext_HasAllMatchingGameplayTags(const FContextualAnimSceneBindingContext & BindingContext,const FGameplayTagContainer & TagContainer)
```

Возвращает результат BindingContext.HasAllMatchingGameplayTags с аргументами TagContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает BindingContext.HasAllMatchingGameplayTags(TagContainer)
```

<a id="sym-212239"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_HasAnyMatchingGameplayTags

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 193 · function

```
bool UContextualAnimUtilities::BP_SceneBindingContext_HasAnyMatchingGameplayTags(const FContextualAnimSceneBindingContext & BindingContext,const FGameplayTagContainer & TagContainer)
```

Возвращает результат BindingContext.HasAnyMatchingGameplayTags с аргументами TagContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает BindingContext.HasAnyMatchingGameplayTags(TagContainer)
```

<a id="sym-212240"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_GetCurrentSectionAndAnimSetNames

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 196 · prototype

```
UE_API void UContextualAnimUtilities::BP_SceneBindingContext_GetCurrentSectionAndAnimSetNames(const FContextualAnimSceneBindingContext & BindingContext,FName & SectionName,FName & AnimSetName)
```

[Разбор связанной реализации](symbols-0212.md#sym-211887)

<a id="sym-212241"></a>

## UContextualAnimUtilities::BP_SceneBinding_GetActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 203 · function

```
AActor * UContextualAnimUtilities::BP_SceneBinding_GetActor(const FContextualAnimSceneBinding & Binding)
```

Возвращает результат Binding.GetActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает Binding.GetActor()
```

<a id="sym-212242"></a>

## UContextualAnimUtilities::BP_SceneBinding_GetSkeletalMesh

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 206 · function

```
USkeletalMeshComponent * UContextualAnimUtilities::BP_SceneBinding_GetSkeletalMesh(const FContextualAnimSceneBinding & Binding)
```

Возвращает результат Binding.GetSkeletalMeshComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает Binding.GetSkeletalMeshComponent()
```

<a id="sym-212243"></a>

## UContextualAnimUtilities::BP_SceneBinding_GetSectionAndAnimSetIndices

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 209 · prototype

```
UE_API void UContextualAnimUtilities::BP_SceneBinding_GetSectionAndAnimSetIndices(const FContextualAnimSceneBinding & Binding,int32 & SectionIdx,int32 & AnimSetIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211888)

<a id="sym-212244"></a>

## UContextualAnimUtilities::ExtractPoseIgnoringForceRootLock

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 211 · prototype

```
void UContextualAnimUtilities::ExtractPoseIgnoringForceRootLock(UAnimSequenceBase * AnimSequenceBase,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCSPose<FCompactPose> & OutPose)
```

[Разбор связанной реализации](symbols-0212.md#sym-211862)

<a id="sym-212245"></a>

## UContextualAnimUtilities::GetCompactPoseBoneIndexFromPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 212 · prototype

```
FCompactPoseBoneIndex UContextualAnimUtilities::GetCompactPoseBoneIndexFromPose(const FCSPose<FCompactPose> & Pose,const FName & BoneName)
```

[Разбор связанной реализации](symbols-0212.md#sym-211863)

<a id="sym-212246"></a>

## UContextualAnimUtilities::GenerateAlignmentTracksForBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 214 · prototype

```
UE_API void UContextualAnimUtilities::GenerateAlignmentTracksForBindings(UContextualAnimSceneAsset & SceneAsset,FContextualAnimSceneBindings & InBindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211889)

<a id="sym-212247"></a>

## UContextualAnimUtilities::GenerateAlignmentTrackForBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimUtilities.h, строка 215 · prototype

```
UE_API void UContextualAnimUtilities::GenerateAlignmentTrackForBinding(UContextualAnimSceneAsset & SceneAsset,const FName & Role,FContextualAnimSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0212.md#sym-211890)

<a id="sym-212248"></a>

## FContextualAnimationModule::StartupModule

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimation.h, строка 13 · prototype

```
void FContextualAnimationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0212.md#sym-211891)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-212249"></a>

## FContextualAnimationModule::ShutdownModule

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimation.h, строка 14 · prototype

```
void FContextualAnimationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0212.md#sym-211892)

<a id="sym-212250"></a>

## FContextualAnimAssetEditorCommands::RegisterCommands

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorCommands.cpp, строка 7 · function

```
void FContextualAnimAssetEditorCommands::RegisterCommands()
```

AST · строки 7–26

```
9 Вызывает UI_COMMAND(ResetPreviewScene, "Reset Scene", "Reset Scene.", EUserInterfaceActionType::Button, FInputChord())
10 Вызывает UI_COMMAND(NewAnimSet, "New AnimSet", "New AnimSet.", EUserInterfaceActionType::Button, FInputChord())
12 Вызывает UI_COMMAND(ShowIKTargetsDrawSelected, "Selected Actor Only", "Show IK Targets for the selected actor", EUserInterfaceActionType::RadioButton, FInputChord())
13 Вызывает UI_COMMAND(ShowIKTargetsDrawAll, "All Actors", "Show IK Targets for all the actors", EUserInterfaceActionType::RadioButton, FInputChord())
14 Вызывает UI_COMMAND(ShowIKTargetsDrawNone, "None", "Hide IK Targets", EUserInterfaceActionType::RadioButton, FInputChord())
16 Вызывает UI_COMMAND(ShowSelectionCriteriaActiveSet, "Active AnimSet", "Show selection criteria only for the active AnimSet", EUserInterfaceActionType::RadioButton, FInputChord())
17 Вызывает UI_COMMAND(ShowSelectionCriteriaAllSets, "All AnimSets", "Show selection criteria for all the AnimSets", EUserInterfaceActionType::RadioButton, FInputChord())
18 Вызывает UI_COMMAND(ShowSelectionCriteriaNone, "None", "Hide selection criteria", EUserInterfaceActionType::RadioButton, FInputChord())
20 Вызывает UI_COMMAND(ShowEntryPosesActiveSet, "Active AnimSet", "Show entry poses only for the active AnimSet", EUserInterfaceActionType::RadioButton, FInputChord())
21 Вызывает UI_COMMAND(ShowEntryPosesAllSets, "All AnimSets", "Show entry poses for all the AnimSets", EUserInterfaceActionType::RadioButton, FInputChord())
22 Вызывает UI_COMMAND(ShowEntryPosesNone, "None", "Hide Entry Poses", EUserInterfaceActionType::RadioButton, FInputChord())
24 Вызывает UI_COMMAND(Simulate, "Simulate", "Simulate Mode", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-212251"></a>

## FContextualAnimAssetEditorToolkit::FContextualAnimAssetEditorToolkit

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 40 · function

```
FContextualAnimAssetEditorToolkit::FContextualAnimAssetEditorToolkit()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-212252"></a>

## FContextualAnimAssetEditorToolkit::~FContextualAnimAssetEditorToolkit

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 44 · function

```
FContextualAnimAssetEditorToolkit::~FContextualAnimAssetEditorToolkit()
```

AST · строки 44–48

```
46 Вызывает check(ViewModel.IsValid())
47 Вызывает ViewModel->Shutdown()
```

<a id="sym-212253"></a>

## FContextualAnimAssetEditorToolkit::GetSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 50 · function

```
UContextualAnimSceneAsset * FContextualAnimAssetEditorToolkit::GetSceneAsset() const
```

AST · строки 50–53

```
52 Возвращает ViewModel.IsValid() ? ViewModel->GetSceneAsset() : nullptr
```

<a id="sym-212254"></a>

## FContextualAnimAssetEditorToolkit::ResetPreviewScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 55 · function

```
void FContextualAnimAssetEditorToolkit::ResetPreviewScene()
```

Передаёт управление ViewModel->SetDefaultMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает ViewModel->SetDefaultMode()
```

<a id="sym-212255"></a>

## FContextualAnimAssetEditorToolkit::InitAssetEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 60 · function

```
void FContextualAnimAssetEditorToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UContextualAnimSceneAsset * SceneAsset)
```

AST · строки 60–132

```
63 Вызывает BindCommands()
66 Если (!PreviewScene.IsValid())
68   Записывает в PreviewScene значение MakeShareable(new FContextualAnimPreviewScene(FPreviewScene::ConstructionValues().AllowAudioPlayback(true).ShouldSimulatePhysics(false).ForceUseMovementComponentInNonGameWorld(true), StaticCastSharedRef<FContextualAnimAssetEditorToolkit>(AsShared())))
73 Объявляет — FContextualAnimViewportRequiredArgs ViewportArgs(StaticCastSharedRef<FContextualAnimAssetEditorToolkit>(AsShared()), PreviewScene.ToSharedRef());
74 Записывает в ViewportWidget значение SNew(SContextualAnimViewport, ViewportArgs)
77 Записывает в AssetBrowserWidget значение SNew(SContextualAnimAssetBrowser)
79 Записывает в ViewModel значение MakeShared<FContextualAnimViewModel>()
80 Вызывает ViewModel->Initialize(SceneAsset, PreviewScene.ToSharedRef())
83 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_ContextualAnimAnimEditor_Layout_v0.13") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.65f) ->AddTab(FContextualAnimEditorTabs::ViewportID, ETabState::OpenedTab)->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(FContextualAnimEditorTabs::TimelineID, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(FContextualAnimEditorTabs::AssetDetailsID, ETabState::OpenedTab) ->AddTab(FContextualAnimEditorTabs::PreviewSettingsID, ETabState::OpenedTab) ) ) ) ) );
124 Объявляет — const bool bCreateDefaultStandaloneMenuParam = true;
125 Объявляет — const bool bCreateDefaultToolbarParam = true;
126 Объявляет — const bool bIsToolbarFocusableParam = false;
127 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, ContextualAnimEditorAppName, StandaloneDefaultLayout, bCreateDefaultStandaloneMenuParam, bCreateDefaultToolbarParam, SceneAsset, bIsToolbarFocusableParam)
129 Вызывает ExtendToolbar()
131 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-212256"></a>

## FContextualAnimAssetEditorToolkit::BindCommands

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 134 · function

```
void FContextualAnimAssetEditorToolkit::BindCommands()
```

AST · строки 134–155

```
136 Объявляет — const FContextualAnimAssetEditorCommands& Commands = FContextualAnimAssetEditorCommands::Get();
138 Вызывает ToolkitCommands->MapAction( Commands.ResetPreviewScene, FExecuteAction::CreateSP(this, &FContextualAnimAssetEditorToolkit::ResetPreviewScene), FCanExecuteAction::CreateSP(this, &FContextualAnimAssetEditorToolkit::CanMakeEdits), EUIActionRepeatMode::RepeatDisabled)
144 Вызывает ToolkitCommands->MapAction( Commands.NewAnimSet, FExecuteAction::CreateSP(this, &FContextualAnimAssetEditorToolkit::ShowNewAnimSetDialog), FCanExecuteAction::CreateSP(this, &FContextualAnimAssetEditorToolkit::CanMakeEdits), EUIActionRepeatMode::RepeatDisabled)
150 Вызывает ToolkitCommands->MapAction( Commands.Simulate, FExecuteAction::CreateSP(this, &FContextualAnimAssetEditorToolkit::ToggleSimulateMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FContextualAnimAssetEditorToolkit::IsSimulateModeActive))
```

<a id="sym-212257"></a>

## FContextualAnimAssetEditorToolkit::ToggleSimulateMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 157 · function

```
void FContextualAnimAssetEditorToolkit::ToggleSimulateMode()
```

AST · строки 157–163

```
159 Если (ViewModel.IsValid())
161   Вызывает ViewModel->ToggleSimulateMode()
```

<a id="sym-212258"></a>

## FContextualAnimAssetEditorToolkit::IsSimulateModeActive

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 165 · function

```
bool FContextualAnimAssetEditorToolkit::IsSimulateModeActive() const
```

AST · строки 165–168

```
167 Возвращает (ViewModel.IsValid() && !ViewModel->IsSimulateModeInactive())
```

<a id="sym-212259"></a>

## FContextualAnimAssetEditorToolkit::CanMakeEdits

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 170 · function

```
bool FContextualAnimAssetEditorToolkit::CanMakeEdits() const
```

AST · строки 170–173

```
172 Возвращает (ViewModel.IsValid() && ViewModel->CanMakeEdits())
```

<a id="sym-212260"></a>

## FContextualAnimAssetEditorToolkit::ExtendToolbar

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 175 · function

```
void FContextualAnimAssetEditorToolkit::ExtendToolbar()
```

AST · строки 175–187

```
177 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
179 Вызывает AddToolbarExtender(ToolbarExtender)
181 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FContextualAnimAssetEditorToolkit::FillToolbar) )
```

<a id="sym-212261"></a>

## FContextualAnimAssetEditorToolkit::FillToolbar

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 189 · function

```
void FContextualAnimAssetEditorToolkit::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 189–230

```
191 Вызывает ToolbarBuilder.AddToolBarButton( FContextualAnimAssetEditorCommands::Get().ResetPreviewScene, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh") )
199 Вызывает ToolbarBuilder.AddComboButton( FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(this, &FContextualAnimAssetEditorToolkit::CanMakeEdits), FIsActionChecked() ), FOnGetContent::CreateSP(this, &FContextualAnimAssetEditorToolkit::BuildSectionsMenu), LOCTEXT("Sections_Label", "Sections"), FText::GetEmpty(), FSlateIcon() )
211 Вызывает ToolbarBuilder.AddComboButton( FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(this, &FContextualAnimAssetEditorToolkit::CanMakeEdits), FIsActionChecked() ), FOnGetContent::CreateSP(this, &FContextualAnimAssetEditorToolkit::BuildAnimSetMenu), LOCTEXT("AnimSet_Label", "New AnimSet"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus") )
223 Вызывает ToolbarBuilder.AddToolBarButton( FContextualAnimAssetEditorCommands::Get().Simulate, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon() )
```

<a id="sym-212262"></a>

## FContextualAnimAssetEditorToolkit::BuildSectionsMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 232 · function

```
TSharedRef<SWidget> FContextualAnimAssetEditorToolkit::BuildSectionsMenu()
```

AST · строки 232–256

```
234 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
235 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, GetToolkitCommands());
237 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("Sections_Label", "Sections"))
239 Объявляет — const UContextualAnimSceneAsset* SceneAsset = GetSceneAsset();
241 Объявляет — TArray<FName> SectionNames = SceneAsset->GetSectionNames();
242 Цикл — for (int32 Idx = 0; Idx < SectionNames.Num(); Idx++)
244   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(SectionNames[Idx].ToString()), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, Idx]() { ViewModel->SetActiveSection(Idx); })))
253 Вызывает MenuBuilder.EndSection()
255 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-212263"></a>

## FContextualAnimAssetEditorToolkit::BuildSectionsMenu::__anon468d8a290102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 248 · function

```
FContextualAnimAssetEditorToolkit::BuildSectionsMenu::__anon468d8a290102()
```

Лямбда AST · строки 248–250

```
248 Захват лямбды — [this, Idx]
249 Вызывает ViewModel->SetActiveSection(Idx)
```

<a id="sym-212264"></a>

## FContextualAnimAssetEditorToolkit::BuildAnimSetMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 258 · function

```
TSharedRef<SWidget> FContextualAnimAssetEditorToolkit::BuildAnimSetMenu()
```

AST · строки 258–282

```
260 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
261 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, GetToolkitCommands());
263 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AnimSet_Label", "New AnimSet"))
265 Вызывает MenuBuilder.AddMenuEntry( FText::FromString("Add New AnimSet"), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { ShowNewAnimSetDialog(); })))
272 Вызывает MenuBuilder.AddMenuEntry( FText::FromString("Add Empty AnimSet to Active Section"), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() {AddAnimSetToActiveSection(); })))
280 Вызывает MenuBuilder.EndSection()
281 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-212265"></a>

## FContextualAnimAssetEditorToolkit::BuildAnimSetMenu::__anon468d8a290202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 269 · function

```
FContextualAnimAssetEditorToolkit::BuildAnimSetMenu::__anon468d8a290202()
```

Лямбда AST · строки 269–271

```
269 Захват лямбды — [this]
270 Вызывает ShowNewAnimSetDialog()
```

<a id="sym-212266"></a>

## FContextualAnimAssetEditorToolkit::BuildAnimSetMenu::__anon468d8a290302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 276 · function

```
FContextualAnimAssetEditorToolkit::BuildAnimSetMenu::__anon468d8a290302()
```

Лямбда AST · строки 276–277

```
276 Захват лямбды — [this]
276 Вызывает AddAnimSetToActiveSection()
```

<a id="sym-212267"></a>

## FContextualAnimAssetEditorToolkit::ShowNewAnimSetDialog

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 284 · function

```
void FContextualAnimAssetEditorToolkit::ShowNewAnimSetDialog()
```

AST · строки 284–298

```
286 Объявляет — const UContextualAnimSceneAsset* SceneAsset = GetSceneAsset();
287 Объявляет — const int32 NumRoles = SceneAsset ? SceneAsset->GetNumRoles() : 0;
289 Если (NumRoles == 0)
291   Объявляет — const FText DialogMsg = LOCTEXT("MissingRolesDialog", "Can't add new anim set. Roles asset hasn't been set or no roles has been defined.");
292   Вызывает FMessageDialog::Open(EAppMsgType::Ok, DialogMsg)
293   Завершает вызов без значения
296 Объявляет — TSharedRef<SContextualAnimNewAnimSetDialog> NewAnimSetDialog = SNew(SContextualAnimNewAnimSetDialog, ViewModel.ToSharedRef());
297 Вызывает NewAnimSetDialog->Show()
```

<a id="sym-212268"></a>

## FContextualAnimAssetEditorToolkit::AddAnimSetToActiveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 300 · function

```
void FContextualAnimAssetEditorToolkit::AddAnimSetToActiveSection()
```

AST · строки 300–326

```
302 Объявляет — const UContextualAnimSceneAsset* SceneAsset = GetSceneAsset();
303 Объявляет — const int32 NumRoles = SceneAsset ? SceneAsset->GetNumRoles() : 0;
306 Если (NumRoles == 0)
308   Объявляет — const FText DialogMsg = LOCTEXT("MissingRolesDialog", "Can't add new anim set. Roles asset hasn't been set or no roles has been defined.");
309   Вызывает FMessageDialog::Open(EAppMsgType::Ok, DialogMsg)
310   Завершает вызов без значения
313 Объявляет — FContextualAnimNewAnimSetParams Params = FContextualAnimNewAnimSetParams();
314 Объявляет — const TArray<FName> Roles = SceneAsset->GetRoles();
316 Перебор — for (FName RoleName: Roles)
318   Объявляет — FContextualAnimNewAnimSetData RoleData;
319   Записывает в RoleData.RoleName значение RoleName
320   Вызывает Params.Data.Add(RoleData)
323 Объявляет — const int32 ActiveSectionIdx = ViewModel->GetActiveSection();
324 Записывает в Params.SectionName значение SceneAsset->GetSection(ActiveSectionIdx)->GetName()
325 Вызывает ViewModel->AddNewAnimSet(Params)
```

<a id="sym-212269"></a>

## FContextualAnimAssetEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 328 · function

```
void FContextualAnimAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 328–357

```
330 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_CASEditor", "Contextual Animation Editor"))
331 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
333 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
335 Вызывает InTabManager->RegisterTabSpawner(FContextualAnimEditorTabs::ViewportID, FOnSpawnTab::CreateSP(this, &FContextualAnimAssetEditorToolkit::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
340 Вызывает InTabManager->RegisterTabSpawner(FContextualAnimEditorTabs::AssetDetailsID, FOnSpawnTab::CreateSP(this, &FContextualAnimAssetEditorToolkit::SpawnTab_AssetDetails)) .SetDisplayName(LOCTEXT("AssetDetailsTab", "AssetDetails")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
345 Вызывает InTabManager->RegisterTabSpawner(FContextualAnimEditorTabs::TimelineID, FOnSpawnTab::CreateSP(this, &FContextualAnimAssetEditorToolkit::SpawnTab_Timeline)) .SetDisplayName(LOCTEXT("TimelineTab", "Timeline")) .SetGroup(WorkspaceMenuCategoryRef)
349 Вызывает InTabManager->RegisterTabSpawner(FContextualAnimEditorTabs::AssetBrowserID, FOnSpawnTab::CreateSP(this, &FContextualAnimAssetEditorToolkit::SpawnTab_AssetBrowser)) .SetDisplayName(LOCTEXT("AssetBrowserTab", "AssetBrowser")) .SetGroup(WorkspaceMenuCategoryRef)
353 Вызывает InTabManager->RegisterTabSpawner(FContextualAnimEditorTabs::PreviewSettingsID, FOnSpawnTab::CreateSP(this, &FContextualAnimAssetEditorToolkit::SpawnTab_PreviewSettings)) .SetDisplayName(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-212270"></a>

## FContextualAnimAssetEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 359 · function

```
void FContextualAnimAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 359–368

```
361 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
363 Вызывает InTabManager->UnregisterTabSpawner(FContextualAnimEditorTabs::ViewportID)
364 Вызывает InTabManager->UnregisterTabSpawner(FContextualAnimEditorTabs::AssetDetailsID)
365 Вызывает InTabManager->UnregisterTabSpawner(FContextualAnimEditorTabs::TimelineID)
366 Вызывает InTabManager->UnregisterTabSpawner(FContextualAnimEditorTabs::AssetBrowserID)
367 Вызывает InTabManager->UnregisterTabSpawner(FContextualAnimEditorTabs::PreviewSettingsID)
```

<a id="sym-212271"></a>

## FContextualAnimAssetEditorToolkit::GetToolkitFName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 370 · function

```
FName FContextualAnimAssetEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "ContextualAnimEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает FName("ContextualAnimEditor")
```

<a id="sym-212272"></a>

## FContextualAnimAssetEditorToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 375 · function

```
FText FContextualAnimAssetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ContextualAnimEditorAppLabel", "Contextual Anim Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает LOCTEXT("ContextualAnimEditorAppLabel", "Contextual Anim Editor")
```

<a id="sym-212273"></a>

## FContextualAnimAssetEditorToolkit::GetToolkitName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 380 · function

```
FText FContextualAnimAssetEditorToolkit::GetToolkitName() const
```

AST · строки 380–385

```
382 Объявляет — FFormatNamedArguments Args;
383 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(GetSceneAsset()->GetName()))
384 Возвращает FText::Format(LOCTEXT("ContextualAnimEditorToolkitName", "{AssetName}"), Args)
```

<a id="sym-212274"></a>

## FContextualAnimAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 387 · function

```
FLinearColor FContextualAnimAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 387–390

```
389 Возвращает FLinearColor::White
```

<a id="sym-212275"></a>

## FContextualAnimAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 392 · function

```
FString FContextualAnimAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "ContextualAnimEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает TEXT("ContextualAnimEditor")
```

<a id="sym-212276"></a>

## FContextualAnimAssetEditorToolkit::SpawnTab_Viewport

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 397 · function

```
TSharedRef<SDockTab> FContextualAnimAssetEditorToolkit::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 397–409

```
399 Вызывает check(Args.GetTabId() == FContextualAnimEditorTabs::ViewportID)
401 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab).Label(LOCTEXT("ViewportTab_Title", "Viewport"));
403 Если (ViewportWidget.IsValid())
405   Вызывает SpawnedTab->SetContent(ViewportWidget.ToSharedRef())
408 Возвращает SpawnedTab
```

<a id="sym-212277"></a>

## FContextualAnimAssetEditorToolkit::SpawnTab_Timeline

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 411 · function

```
TSharedRef<SDockTab> FContextualAnimAssetEditorToolkit::SpawnTab_Timeline(const FSpawnTabArgs & Args)
```

AST · строки 411–424

```
413 Вызывает check(Args.GetTabId().TabType == FContextualAnimEditorTabs::TimelineID)
415 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab).Label(LOCTEXT("TimelineTab_Title", "Timeline"));
417 Объявляет — TSharedPtr<ISequencer> SequencerPtr = ViewModel ? ViewModel->GetSequencer() : nullptr;
418 Если (ViewModel && ViewModel->GetSequencer() != nullptr)
420   Вызывает SpawnedTab->SetContent(SequencerPtr->GetSequencerWidget())
423 Возвращает SpawnedTab
```

<a id="sym-212278"></a>

## FContextualAnimAssetEditorToolkit::SpawnTab_AssetDetails

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 426 · function

```
TSharedRef<SDockTab> FContextualAnimAssetEditorToolkit::SpawnTab_AssetDetails(const FSpawnTabArgs & Args)
```

AST · строки 426–435

```
428 Вызывает check(Args.GetTabId() == FContextualAnimEditorTabs::AssetDetailsID)
430 Возвращает SNew(SDockTab) .Label(LOCTEXT("AssetDetails_Title", "Asset Details")) [ ViewModel->GetDetailsView().ToSharedRef() ]
```

<a id="sym-212279"></a>

## FContextualAnimAssetEditorToolkit::SpawnTab_AssetBrowser

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 437 · function

```
TSharedRef<SDockTab> FContextualAnimAssetEditorToolkit::SpawnTab_AssetBrowser(const FSpawnTabArgs & Args)
```

AST · строки 437–449

```
439 Вызывает check(Args.GetTabId() == FContextualAnimEditorTabs::AssetBrowserID)
441 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab).Label(LOCTEXT("EditorAssetBrowser_Title", "Asset Browser"));
443 Если (AssetBrowserWidget.IsValid())
445   Вызывает SpawnedTab->SetContent(AssetBrowserWidget.ToSharedRef())
448 Возвращает SpawnedTab
```

<a id="sym-212280"></a>

## FContextualAnimAssetEditorToolkit::SpawnTab_PreviewSettings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimAssetEditorToolkit.cpp, строка 451 · function

```
TSharedRef<SDockTab> FContextualAnimAssetEditorToolkit::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 451–465

```
453 Вызывает check(Args.GetTabId() == FContextualAnimEditorTabs::PreviewSettingsID)
455 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
456 Объявляет — TSharedRef<SWidget> InWidget= AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(PreviewScene.ToSharedRef());
458 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) [ InWidget ];
464 Возвращает SpawnedTab
```

<a id="sym-212281"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 22 · prototype

```
IMPLEMENT_HIT_PROXY(HSelectionCriterionHitProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-212282"></a>

## FContextualAnimEdMode::FContextualAnimEdMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 24 · function

```
FContextualAnimEdMode::FContextualAnimEdMode()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-212283"></a>

## FContextualAnimEdMode::~FContextualAnimEdMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 28 · function

```
FContextualAnimEdMode::~FContextualAnimEdMode()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-212284"></a>

## FContextualAnimEdMode::Tick

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 32 · function

```
void FContextualAnimEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 32–40

```
34 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
36 Если (ViewModel)
38   Вызывает ViewModel->TickSimulateMode(DeltaTime)
```

<a id="sym-212285"></a>

## FContextualAnimEdMode::Render

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 42 · function

```
void FContextualAnimEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 42–250

```
44 Вызывает FEdMode::Render(View, Viewport, PDI)
47 Объявляет — FContextualAnimViewportClient* ViewportClient = static_cast<FContextualAnimViewportClient*>(Viewport->GetClient());
48 Если (!ViewModel)
50   Записывает в ViewModel значение ViewportClient->GetAssetEditorToolkit()->GetViewModel()
53 Если (ViewModel)
55   Если (const UContextualAnimSceneAsset* SceneAsset = ViewModel->GetSceneAsset())
57     Объявляет — const FContextualAnimSceneBindings& Bindings = ViewModel->SceneBindings;
61     Перебор — for (const FContextualAnimSceneBinding& Binding : Bindings)
63       Если (!Binding.GetActor())
65         Вызывает ViewModel->SetDefaultMode()
66         Завершает вызов без значения
70     Объявляет — const FName PrimaryRole = SceneAsset->GetPrimaryRole();
71     Объявляет — const FContextualAnimSceneBinding* PrimaryBinding = Bindings.FindBindingByRole(PrimaryRole);
73     Если (PrimaryBinding == nullptr)
75       Завершает вызов без значения
78     Объявляет — const FTransform PrimaryTransform = PrimaryBinding->GetContext().GetTransform();
79     Если (const FContextualAnimSceneSection* Section = SceneAsset->GetSection(PrimaryBinding->GetSectionIdx()))
82       Если (const FContextualAnimSet* AnimSet = Section->GetAnimSet(PrimaryBinding->GetAnimSetIdx()))
84         Перебор — for (const FContextualAnimWarpPointDefinition& WarpPointDef : Section->GetWarpPointDefinitions())
86           Объявляет — FContextualAnimWarpPoint WarpPoint;
87           Если (Bindings.CalculateWarpPoint(WarpPointDef, WarpPoint))
90             Объявляет — const float Thickness = 0.f;
91             Вызывает DrawCoordinateSystem(PDI, WarpPoint.Transform.GetLocation(), WarpPoint.Transform.Rotator(), 5.f, SDPG_Foreground, Thickness)
92             Вызывает DrawWireDiamond(PDI, WarpPoint.Transform.ToMatrixNoScale(), 3.f, FLinearColor::Green, 0, Thickness)
95             Перебор — for (const FContextualAnimSceneBinding& Binding : Bindings)
97               Объявляет — const UAnimSequenceBase* AnimationSequence = Binding.GetAnimation();
98               Если (AnimationSequence)
100                 Объявляет — const float Time = UContextualAnimUtilities::GetSyncTimeForWarpSection(AnimationSequence, WarpPointDef.WarpTargetName);
101                 Объявляет — const FTransform TransformRelativeToWarpPoint = SceneAsset->GetAlignmentTransform(Binding.GetSectionIdx(), Binding.GetAnimSetIdx(), Binding.GetAnimTrackIdx(), WarpPointDef.WarpTargetName, Time);
102                 Объявляет — const FTransform WarpTargetTransform = (TransformRelativeToWarpPoint * WarpPoint.Transform);
104                 Вызывает DrawCoordinateSystem(PDI, WarpTargetTransform.GetLocation(), WarpTargetTransform.Rotator(), 5.f, SDPG_Foreground, Thickness)
105                 Вызывает DrawWireDiamond(PDI, WarpTargetTransform.ToMatrixNoScale(), 3.f, FLinearColor::White, 0, Thickness)
113       Объявляет — const float PlaybackTime = ViewModel->GetPlaybackTime();
114       Если (PlaybackTime <= 0.f && !ViewModel->IsSimulateModePlaying())
116         Цикл — for (int32 AnimSetIdx = 0; AnimSetIdx < Section->GetNumAnimSets(); AnimSetIdx++)
118           Объявляет — const bool bIsActiveSet = AnimSetIdx == PrimaryBinding->GetAnimSetIdx();
120           Перебор — for (const FContextualAnimTrack& AnimTrack : Section->GetAnimSet(AnimSetIdx)->Tracks)
122             Объявляет — const FContextualAnimSceneBinding* Binding = Bindings.FindBindingByRole(AnimTrack.Role);
124             Если (Binding == nullptr)
126               Переходит к следующей итерации — continue;
129             Объявляет — bool bPassesSelectionCriteria = true;
130             Цикл — for (int32 CriterionIdx = 0; CriterionIdx < AnimTrack.SelectionCriteria.Num(); CriterionIdx++)
132               Если (const UContextualAnimSelectionCriterion* Criterion = AnimTrack.SelectionCriteria[CriterionIdx])
134                 Объявляет — const bool bPassesCurrentSelectionCriterion = Criterion->DoesQuerierPassCondition(PrimaryBinding->GetContext(), Binding->GetContext());
135                 Если (!bPassesCurrentSelectionCriterion && bPassesSelectionCriteria)
137                   Записывает в bPassesSelectionCriteria значение false
141                 Объявляет — const EMultiOptionDrawMode SelectionCriteriaDrawMode = ViewportClient->GetSelectionCriteriaDrawMode();
142                 Если (SelectionCriteriaDrawMode == EMultiOptionDrawMode::All || (SelectionCriteriaDrawMode == EMultiOptionDrawMode::Single && bIsActiveSet))
145                   Объявляет — const bool bUseDashedLines = !bIsActiveSet && ViewModel->IsSimulateModeInactive();
147                   Объявляет — FLinearColor DrawColor = FLinearColor::White;
148                   Объявляет — float Thickness = 1.f;
149                   Если (bPassesCurrentSelectionCriterion)
151                     Записывает в DrawColor значение FLinearColor::Green
152                     Записывает в Thickness значение 2.f
156                   Если (const UContextualAnimSelectionCriterion_TriggerArea* Spatial = Cast<UContextualAnimSelectionCriterion_TriggerArea>(Criterion))
158                     Объявляет — const int32 LastIndex = Spatial->PolygonPoints.Num() - 1;
159                     Цикл — for (int32 Idx = 0; Idx <= LastIndex; Idx++)
161                       Объявляет — const FVector P0 = PrimaryTransform.TransformPositionNoScale(Spatial->PolygonPoints[Idx]);
162                       Объявляет — const FVector P1 = PrimaryTransform.TransformPositionNoScale(Spatial->PolygonPoints[Idx == LastIndex ? 0 : Idx + 1]);
164                       Если (bUseDashedLines)
166                         Вызывает DrawDashedLine(PDI, P0, P1, DrawColor, 10.f, SDPG_Foreground)
167                         Вызывает DrawDashedLine(PDI, P0 + FVector::UpVector * Spatial->Height, P1 + FVector::UpVector * Spatial->Height, DrawColor, 10.f, SDPG_Foreground)
168                         Вызывает DrawDashedLine(PDI, P0, P0 + FVector::UpVector * Spatial->Height, DrawColor, 10.f, SDPG_Foreground)
170                       Иначе
172                         Вызывает PDI->DrawLine(P0, P1, DrawColor, SDPG_Foreground, Thickness)
173                         Вызывает PDI->DrawLine(P0 + FVector::UpVector * Spatial->Height, P1 + FVector::UpVector * Spatial->Height, DrawColor, SDPG_Foreground, Thickness)
174                         Вызывает PDI->DrawLine(P0, P0 + FVector::UpVector * Spatial->Height, DrawColor, SDPG_Foreground, Thickness)
178                       Если (ViewModel->IsSimulateModeInactive() && bIsActiveSet)
180                         Вызывает PDI->SetHitProxy(new HSelectionCriterionHitProxy(AnimTrack.Role, CriterionIdx, Idx))
181                         Вызывает PDI->DrawPoint(P0, FLinearColor::Black, 15.f, SDPG_Foreground)
182                         Вызывает PDI->SetHitProxy(nullptr)
184                         Вызывает PDI->SetHitProxy(new HSelectionCriterionHitProxy(AnimTrack.Role, CriterionIdx, Idx + 4))
185                         Вызывает PDI->DrawPoint(P0 + FVector::UpVector * Spatial->Height, FLinearColor::Black, 15.f, SDPG_Foreground)
186                         Вызывает PDI->SetHitProxy(nullptr)
190                   Иначе
190                     Если (const UContextualAnimSelectionCriterion_Cone* Cone = Cast<UContextualAnimSelectionCriterion_Cone>(Criterion))
192                       Объявляет — FVector Origin, Direction;
193                       Если (Cone->Mode == EContextualAnimCriterionConeMode::ToPrimary)
195                         Объявляет — const FTransform QuerierTransform = SceneAsset->GetAlignmentTransformForRoleRelativeToOtherRole(AnimTrack.SectionIdx, AnimTrack.AnimSetIdx, AnimTrack.Role, PrimaryRole, 0.f) * PrimaryTransform;
196                         Записывает в Origin значение QuerierTransform.GetLocation()
197                         Записывает в Direction значение QuerierTransform.GetRotation().GetForwardVector().RotateAngleAxis(Cone->Offset, FVector::UpVector)
199                       Иначе
199                         Если (Cone->Mode == EContextualAnimCriterionConeMode::FromPrimary)
201                           Записывает в Origin значение PrimaryTransform.GetLocation()
202                           Записывает в Direction значение PrimaryTransform.GetRotation().GetForwardVector().RotateAngleAxis(Cone->Offset, FVector::UpVector)
205                       Вызывает UContextualAnimUtilities::DrawSector(*PDI, Origin, Direction, 0.f, Cone->Distance, -Cone->HalfAngle, Cone->HalfAngle, DrawColor, SDPG_World, Thickness, bUseDashedLines)
212             Объявляет — const EMultiOptionDrawMode EntryPosesDrawMode = ViewportClient->GetEntryPosesDrawMode();
213             Если (EntryPosesDrawMode == EMultiOptionDrawMode::All || (EntryPosesDrawMode == EMultiOptionDrawMode::Single && bIsActiveSet))
215               Объявляет — const UAnimSequenceBase* TrackAnimationSequence = Binding->GetAnimation();
216               Если (AnimTrack.Role != PrimaryRole && TrackAnimationSequence)
218                 Объявляет — const float Time = 0.f;
219                 Объявляет — const FTransform RelativeToPrimary = SceneAsset->GetAlignmentTransformForRoleRelativeToOtherRole(AnimTrack.SectionIdx, AnimTrack.AnimSetIdx, AnimTrack.Role, PrimaryRole, Time);
220                 Объявляет — FTransform Transform = (FTransform(SceneAsset->GetMeshToComponentForRole(AnimTrack.Role).GetRotation()) * RelativeToPrimary) * PrimaryTransform;
222                 Если (ACharacter* PrimaryAsCharacter = Cast<ACharacter>(PrimaryBinding->GetActor()))
224                   Объявляет — const float CapsuleHalfHeight = PrimaryAsCharacter->GetCapsuleComponent()->GetScaledCapsuleHalfHeight();
225                   Вызывает Transform.SetLocation(Transform.GetLocation() - (FVector::UpVector * CapsuleHalfHeight))
228                 Вызывает UContextualAnimUtilities::DrawPose(PDI, TrackAnimationSequence, Time, Transform, bPassesSelectionCriteria ? FColor::Green : FColor::White, 1.f)
236       Объявляет — const EMultiOptionDrawMode IKTargetsDrawMode = ViewportClient->GetIKTargetsDrawMode();
237       Если (IKTargetsDrawMode != EMultiOptionDrawMode::None)
239         Перебор — for (const FContextualAnimSceneBinding& Binding : Bindings)
241           Если (IKTargetsDrawMode == EMultiOptionDrawMode::All || (IKTargetsDrawMode == EMultiOptionDrawMode::Single && Binding.GetActor() == ViewModel->GetSelectedActor()))
243             Вызывает DrawIKTargetsForBinding(*PDI, Binding)
```

<a id="sym-212286"></a>

## FContextualAnimEdMode::DrawHUD

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 252 · function

```
void FContextualAnimEdMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 252–279

```
254 Вызывает FEdMode::DrawHUD(ViewportClient, Viewport, View, Canvas)
256 Если (ViewModel)
258   Объявляет — const FText DebugText = ViewModel->GetSelectionDebugText();
259   Объявляет — const UFont* Font = GEngine->GetSmallFont();
260   Объявляет — const FVector2D TextPos(10.f, 10.f);
261   Объявляет — const float Padding = 6.f;
264   Объявляет — int32 TextWidth = 0;
265   Объявляет — int32 TextHeight = 0;
266   Вызывает StringSize(Font, TextWidth, TextHeight, *DebugText.ToString())
269   Объявляет — const FVector2D BackgroundPos(TextPos.X - Padding, TextPos.Y - Padding);
270   Объявляет — const FVector2D BackgroundSize(TextWidth + Padding * 2.f, TextHeight + Padding * 2.f);
271   Объявляет — FCanvasTileItem BackgroundTile(BackgroundPos, BackgroundSize, FLinearColor(0.f, 0.f, 0.f, 0.5f));
272   Записывает в BackgroundTile.BlendMode значение SE_BLEND_Translucent
273   Вызывает Canvas->DrawItem(BackgroundTile)
276   Объявляет — FCanvasTextItem TextItem(TextPos, DebugText, Font, FLinearColor::White);
277   Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-212287"></a>

## FContextualAnimEdMode::DrawIKTargetsForBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 281 · function

```
void FContextualAnimEdMode::DrawIKTargetsForBinding(FPrimitiveDrawInterface & PDI,const FContextualAnimSceneBinding & Binding) const
```

AST · строки 281–326

```
283 Объявляет — const USkeletalMeshComponent* BindingSkelMeshComp = Binding.GetSkeletalMeshComponent();
284 Если (!BindingSkelMeshComp)
286   Завершает вызов без значения
289 Объявляет — const TArray<FContextualAnimIKTargetDefinition>& IKTargetDefs = ViewModel->SceneBindings.GetIKTargetDefContainerFromBinding(Binding).IKTargetDefs;
291 Перебор — for (const FContextualAnimIKTargetDefinition& IKTargetDef : IKTargetDefs)
293   Если (const FContextualAnimSceneBinding* TargetBinding = ViewModel->SceneBindings.FindBindingByRole(IKTargetDef.TargetRoleName))
295     Если (UMeshComponent* TargetMeshComp = UContextualAnimUtilities::TryGetMeshComponentWithSocket(TargetBinding->GetActor(), IKTargetDef.TargetBoneName))
297       Объявляет — const float Radius = 1.f;
298       Объявляет — const float Alpha = UAnimNotifyState_IKWindow::GetIKAlphaValue(IKTargetDef.GoalName, Binding.GetAnimMontageInstance());
299       Объявляет — FLinearColor Color = Alpha > 0.f ? FLinearColor(FColor::MakeRedToGreenColorFromScalar(Alpha)) : FLinearColor::White;
301       Если (IKTargetDef.Provider == EContextualAnimIKTargetProvider::Bone)
303         Объявляет — const FTransform SourceTransform = BindingSkelMeshComp->GetBoneTransform(IKTargetDef.BoneName);
304         Объявляет — const FTransform TargetTransform = TargetMeshComp->GetSocketTransform(IKTargetDef.TargetBoneName);
306         Вызывает PDI.DrawLine(SourceTransform.GetLocation(), TargetTransform.GetLocation(), Color, SDPG_Foreground, 0.f)
307         Вызывает SkeletalDebugRendering::DrawAxes(&PDI, FTransform(TargetTransform.GetLocation()), SDPG_Foreground, 0.f, Radius)
309       Иначе
309         Если (IKTargetDef.Provider == EContextualAnimIKTargetProvider::Autogenerated)
311           Объявляет — const FTransform SourceTransform = BindingSkelMeshComp->GetBoneTransform(IKTargetDef.BoneName);
313           Объявляет — const FTransform ParentTransform = TargetMeshComp->GetSocketTransform(IKTargetDef.TargetBoneName);
314           Объявляет — const FTransform TargetTransform = ViewModel->SceneBindings.GetIKTargetTransformFromBinding(Binding, IKTargetDef.GoalName, Binding.GetAnimMontageTime()) * ParentTransform;
316           Объявляет — FVector Start = ParentTransform.GetLocation();
317           Объявляет — FVector End = TargetTransform.GetLocation();
319           Вызывает PDI.DrawLine(SourceTransform.GetLocation(), TargetTransform.GetLocation(), Color, SDPG_Foreground, 0.f)
320           Вызывает SkeletalDebugRendering::DrawWireBone(&PDI, Start, End, Color, SDPG_Foreground, Radius)
321           Вызывает SkeletalDebugRendering::DrawAxes(&PDI, FTransform(End), SDPG_Foreground, 0.f, Radius)
```

<a id="sym-212288"></a>

## FContextualAnimEdMode::HandleClick

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 328 · function

```
bool FContextualAnimEdMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 328–348

```
330 Если (HitProxy != nullptr)
332   Если (HitProxy->IsA(HActor::StaticGetType()))
334     Объявляет — HActor* ActorHitProxy = static_cast<HActor*>(HitProxy);
335     Вызывает ViewModel->UpdateSelection(ActorHitProxy->Actor)
336     Возвращает true
338   Иначе
338     Если (HitProxy->IsA(HSelectionCriterionHitProxy::StaticGetType()))
340       Объявляет — HSelectionCriterionHitProxy* CriterionHitProxy = static_cast<HSelectionCriterionHitProxy*>(HitProxy);
341       Вызывает ViewModel->UpdateSelection(CriterionHitProxy->Role, CriterionHitProxy->IndexPair.Key, CriterionHitProxy->IndexPair.Value)
342       Возвращает true
346 Вызывает ViewModel->ClearSelection()
347 Возвращает false
```

<a id="sym-212289"></a>

## FContextualAnimEdMode::GetHitResultUnderCursor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 350 · function

```
bool FContextualAnimEdMode::GetHitResultUnderCursor(FHitResult & OutHitResult,FEditorViewportClient * InViewportClient,const FViewportClick & Click) const
```

AST · строки 350–361

```
352 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(InViewportClient->Viewport, InViewportClient->GetScene(), InViewportClient->EngineShowFlags).SetRealtimeUpdate(InViewportClient->IsRealtime()));
353 Объявляет — FSceneView* View = InViewportClient->CalcSceneView(&ViewFamily);
354 Объявляет — FViewportCursorLocation Cursor(View, InViewportClient, Click.GetClickPos().X, Click.GetClickPos().Y);
355 Объявляет — const auto ViewportType = InViewportClient->GetViewportType();
357 Объявляет — const FVector RayStart = Cursor.GetOrigin();
358 Объявляет — const FVector RayEnd = RayStart + Cursor.GetDirection() * HALF_WORLD_MAX;
360 Возвращает InViewportClient->GetWorld()->LineTraceSingleByChannel(OutHitResult, RayStart, RayEnd, ECC_WorldStatic, FCollisionQueryParams::DefaultQueryParam)
```

<a id="sym-212290"></a>

## FContextualAnimEdMode::StartTracking

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 363 · function

```
bool FContextualAnimEdMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 363–371

```
365 Если (ViewModel)
367   Возвращает ViewModel->StartTracking()
370 Возвращает FEdMode::StartTracking(InViewportClient, InViewport)
```

<a id="sym-212291"></a>

## FContextualAnimEdMode::EndTracking

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 373 · function

```
bool FContextualAnimEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 373–381

```
375 Если (ViewModel)
377   Возвращает ViewModel->EndTracking()
380 Возвращает FEdMode::EndTracking(InViewportClient, InViewport)
```

<a id="sym-212292"></a>

## FContextualAnimEdMode::InputDelta

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 383 · function

```
bool FContextualAnimEdMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 383–396

```
385 Объявляет — EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
387 Если (CurrentAxis != EAxisList::None)
389   Если (ViewModel)
391     Возвращает ViewModel->ProcessInputDelta(InDrag, InRot, InScale)
395 Возвращает false
```

<a id="sym-212293"></a>

## FContextualAnimEdMode::InputKey

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 398 · function

```
bool FContextualAnimEdMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

Возвращает результат FEdMode::InputKey с аргументами ViewportClient, Viewport, Key, Event. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает FEdMode::InputKey(ViewportClient, Viewport, Key, Event)
```

<a id="sym-212294"></a>

## FContextualAnimEdMode::AllowWidgetMove

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 403 · function

```
bool FContextualAnimEdMode::AllowWidgetMove()
```

Возвращает результат ShouldDrawWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает ShouldDrawWidget()
```

<a id="sym-212295"></a>

## FContextualAnimEdMode::ShouldDrawWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 408 · function

```
bool FContextualAnimEdMode::ShouldDrawWidget() const
```

AST · строки 408–416

```
410 Если (ViewModel)
412   Возвращает ViewModel->ShouldPreviewSceneDrawWidget()
415 Возвращает false
```

<a id="sym-212296"></a>

## FContextualAnimEdMode::GetCustomDrawingCoordinateSystem

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 418 · function

```
bool FContextualAnimEdMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 418–426

```
420 Если (ViewModel)
422   Возвращает ViewModel->GetCustomDrawingCoordinateSystem(InMatrix, InData)
425 Возвращает false
```

<a id="sym-212297"></a>

## FContextualAnimEdMode::GetCustomInputCoordinateSystem

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 428 · function

```
bool FContextualAnimEdMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Возвращает результат GetCustomDrawingCoordinateSystem с аргументами InMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает GetCustomDrawingCoordinateSystem(InMatrix, InData)
```

<a id="sym-212298"></a>

## FContextualAnimEdMode::GetWidgetLocation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEdMode.cpp, строка 433 · function

```
FVector FContextualAnimEdMode::GetWidgetLocation() const
```

AST · строки 433–441

```
435 Если (ViewModel)
437   Возвращает ViewModel->GetWidgetLocationFromSelection()
440 Возвращает FVector::ZeroVector
```

<a id="sym-212299"></a>

## FContextualAnimEditorStyle::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorStyle.cpp, строка 18 · function

```
void FContextualAnimEditorStyle::Initialize()
```

AST · строки 18–25

```
20 Если (!StyleInstance.IsValid())
22   Записывает в StyleInstance значение Create()
23   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-212300"></a>

## FContextualAnimEditorStyle::Shutdown

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorStyle.cpp, строка 27 · function

```
void FContextualAnimEditorStyle::Shutdown()
```

AST · строки 27–32

```
29 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
30 Вызывает ensure(StyleInstance.IsUnique())
31 Вызывает StyleInstance.Reset()
```

<a id="sym-212301"></a>

## FContextualAnimEditorStyle::GetStyleSetName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorStyle.cpp, строка 34 · function

```
FName FContextualAnimEditorStyle::GetStyleSetName()
```

AST · строки 34–38

```
36 Объявляет — static FName StyleSetName(TEXT("ContextualAnimEditorStyle"));
37 Возвращает StyleSetName
```

<a id="sym-212302"></a>

## FContextualAnimEditorStyle::Create

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorStyle.cpp, строка 44 · function

```
TSharedRef<FSlateStyleSet> FContextualAnimEditorStyle::Create()
```

AST · строки 44–56

```
46 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("ContextualAnimEditorStyle"));
47 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("ContextualAnimation")->GetBaseDir() / TEXT("Content"))
49 Вызывает Style->Set("ContextualAnimEditor.Icon", new IMAGE_BRUSH(TEXT("ButtonIcon_40x"), Icon40x40))
51 Объявляет — const FString EngineEditorSlateDir = FPaths::EngineContentDir() / TEXT("Editor/Slate");
52 Вызывает Style->SetContentRoot(EngineEditorSlateDir)
53 Вызывает Style->Set("ContextualAnimEditor.Viewport.Border", new BOX_BRUSH("Old/Window/ViewportDebugBorder", 0.8f, FLinearColor(1.f, 1.f, 1.f, 1.f)))
55 Возвращает Style
```

<a id="sym-212303"></a>

## FContextualAnimEditorStyle::ReloadTextures

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorStyle.cpp, строка 60 · function

```
void FContextualAnimEditorStyle::ReloadTextures()
```

AST · строки 60–66

```
62 Если (FSlateApplication::IsInitialized())
64   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-212304"></a>

## FContextualAnimEditorStyle::Get

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorStyle.cpp, строка 68 · function

```
const ISlateStyle & FContextualAnimEditorStyle::Get()
```

Границы Ctags · строки 68–71

```
70 Возвращает *StyleInstance
```

<a id="sym-212305"></a>

## UContextualAnimNewIKTargetParams::Reset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorTypes.cpp, строка 12 · function

```
void UContextualAnimNewIKTargetParams::Reset(const UContextualAnimSceneAsset & InSceneAsset,const UAnimSequenceBase & InAnimation)
```

AST · строки 12–32

```
14 Объявляет — const FContextualAnimTrack* AnimTrack = InSceneAsset.FindAnimTrackByAnimation(&InAnimation);
15 Вызывает check(AnimTrack)
17 Записывает в CachedRoles значение InSceneAsset.GetRoles()
18 Вызывает check(CachedRoles.Contains(AnimTrack->Role))
20 Записывает в SceneAssetPtr значение &InSceneAsset
22 Записывает в SectionIdx значение AnimTrack->SectionIdx
23 Записывает в SourceRole значение AnimTrack->Role
24 Записывает в GoalName значение NAME_None
25 Записывает в TargetBone значение FBoneReference()
26 Записывает в SourceBone значение FBoneReference()
28 Если (CachedRoles.Num() > 1)
30   Записывает в TargetRole значение *CachedRoles.FindByPredicate([this](const FName& Role) { return Role != SourceRole; })
```

<a id="sym-212306"></a>

## UContextualAnimNewIKTargetParams::Reset::__anonbd8d82380102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorTypes.cpp, строка 30 · function

```
UContextualAnimNewIKTargetParams::Reset::__anonbd8d82380102(const FName& Role)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [this]
30 Возвращает Role != SourceRole
```

<a id="sym-212307"></a>

## UContextualAnimNewIKTargetParams::HasValidData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorTypes.cpp, строка 34 · function

```
bool UContextualAnimNewIKTargetParams::HasValidData() const
```

AST · строки 34–40

```
36 Возвращает GoalName != NAME_None && TargetBone.BoneName != NAME_None && SourceBone.BoneName != NAME_None && CachedRoles.Contains(TargetRole)
```

<a id="sym-212308"></a>

## UContextualAnimNewIKTargetParams::GetSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorTypes.cpp, строка 42 · function

```
const UContextualAnimSceneAsset & UContextualAnimNewIKTargetParams::GetSceneAsset() const
```

Границы Ctags · строки 42–46

```
44 Вызывает check(SceneAssetPtr.IsValid())
45 Возвращает *SceneAssetPtr.Get()
```

<a id="sym-212309"></a>

## UContextualAnimNewIKTargetParams::GetSkeleton

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorTypes.cpp, строка 48 · function

```
USkeleton * UContextualAnimNewIKTargetParams::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

AST · строки 48–82

```
50 Записывает в bInvalidSkeletonIsError значение false
52 Объявляет — FName Role = NAME_None;
53 Если (PropertyHandle)
55   Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UContextualAnimNewIKTargetParams, SourceBone))
57     Записывает в Role значение SourceRole
59   Иначе
59     Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UContextualAnimNewIKTargetParams, TargetBone))
61       Записывает в Role значение TargetRole
65 Объявляет — USkeleton* Skeleton = nullptr;
66 Если (Role != NAME_None)
69   Вызывает GetSceneAsset().ForEachAnimTrack([&Skeleton, Role](const FContextualAnimTrack& AnimTrack) { if (AnimTrack.Role == Role && AnimTrack.Animation) { Skeleton = AnimTrack.Animation->GetSkeleton(); return UE::ContextualAnim::EForEachResult::Break; } return UE::ContextualAnim::EForEachResult::Continue; })
81 Возвращает Skeleton
```

<a id="sym-212310"></a>

## UContextualAnimNewIKTargetParams::GetSkeleton::__anonbd8d82380202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorTypes.cpp, строка 70 · function

```
UContextualAnimNewIKTargetParams::GetSkeleton::__anonbd8d82380202(const FContextualAnimTrack& AnimTrack)
```

Лямбда AST · строки 70–78

```
69 Захват лямбды — [&Skeleton, Role]
71 Если (AnimTrack.Role == Role && AnimTrack.Animation)
73   Записывает в Skeleton значение AnimTrack.Animation->GetSkeleton()
74   Возвращает UE::ContextualAnim::EForEachResult::Break
77 Возвращает UE::ContextualAnim::EForEachResult::Continue
```

<a id="sym-212311"></a>

## UContextualAnimNewIKTargetParams::GetTargetRoleOptions

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimEditorTypes.cpp, строка 84 · function

```
TArray<FString> UContextualAnimNewIKTargetParams::GetTargetRoleOptions() const
```

AST · строки 84–97

```
86 Объявляет — TArray<FString> Options;
88 Перебор — for (const FName& Role : CachedRoles)
90   Если (Role != SourceRole)
92     Вызывает Options.Add(Role.ToString())
96 Возвращает Options
```

<a id="sym-212312"></a>

## UContextualAnimFactory::UContextualAnimFactory

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimFactory.cpp, строка 10 · function

```
UContextualAnimFactory::UContextualAnimFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в SupportedClass значение UContextualAnimSceneAsset::StaticClass()
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
```

<a id="sym-212313"></a>

## UContextualAnimFactory::CanCreateNew

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimFactory.cpp, строка 18 · function

```
bool UContextualAnimFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–21

```
20 Возвращает true
```

<a id="sym-212314"></a>

## UContextualAnimFactory::FactoryCreateNew

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimFactory.cpp, строка 23 · function

```
UObject * UContextualAnimFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–26

```
25 Возвращает NewObject<UObject>(InParent, Class, Name, Flags | RF_Transactional)
```

<a id="sym-212315"></a>

## UContextualAnimMovieSceneNotifySection::GetOwnerTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifySection.cpp, строка 10 · function

```
UContextualAnimMovieSceneNotifyTrack * UContextualAnimMovieSceneNotifySection::GetOwnerTrack() const
```

AST · строки 10–13

```
12 Возвращает GetTypedOuter<UContextualAnimMovieSceneNotifyTrack>()
```

<a id="sym-212316"></a>

## UContextualAnimMovieSceneNotifySection::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifySection.cpp, строка 15 · function

```
void UContextualAnimMovieSceneNotifySection::Initialize(const FAnimNotifyEvent & NotifyEvent)
```

AST · строки 15–38

```
17 Объявляет — const FFrameRate TickResolution = GetOwnerTrack()->GetTypedOuter<UMovieScene>()->GetTickResolution();
18 Объявляет — const FFrameNumber StartFrame = (NotifyEvent.GetTriggerTime() * TickResolution).RoundToFrame();
20 Объявляет — FFrameNumber EndFrame;
21 Если (NotifyEvent.NotifyStateClass)
23   Записывает в EndFrame значение (NotifyEvent.GetEndTriggerTime() * TickResolution).RoundToFrame()
26 Иначе
26   Если (NotifyEvent.Notify)
32     Записывает в EndFrame значение ((NotifyEvent.GetTriggerTime() + 1.f / 30.f) * TickResolution).RoundToFrame()
35 Вызывает SetRange(TRange<FFrameNumber>::Exclusive(StartFrame, EndFrame))
37 Записывает в AnimNotifyEventGuid значение NotifyEvent.Guid
```

<a id="sym-212317"></a>

## UContextualAnimMovieSceneNotifySection::GetAnimNotifyEvent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifySection.cpp, строка 40 · function

```
FAnimNotifyEvent * UContextualAnimMovieSceneNotifySection::GetAnimNotifyEvent() const
```

AST · строки 40–52

```
42 Объявляет — UAnimSequenceBase& Animation = GetOwnerTrack()->GetAnimation();
43 Перебор — for (FAnimNotifyEvent& NotifyEvent : Animation.Notifies)
45   Если (NotifyEvent.Guid == AnimNotifyEventGuid)
47     Возвращает &NotifyEvent
51 Возвращает nullptr
```

<a id="sym-212318"></a>

## UContextualAnimMovieSceneNotifySection::GetAnimNotifyState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifySection.cpp, строка 54 · function

```
UAnimNotifyState * UContextualAnimMovieSceneNotifySection::GetAnimNotifyState() const
```

AST · строки 54–63

```
56 Объявляет — UAnimSequenceBase& Animation = GetOwnerTrack()->GetAnimation();
57 Если (const FAnimNotifyEvent* NotifyEventPtr = GetAnimNotifyEvent())
59   Возвращает NotifyEventPtr->NotifyStateClass
62 Возвращает nullptr
```

<a id="sym-212319"></a>

## UContextualAnimMovieSceneNotifyTrack::GetViewModel

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 13 · function

```
FContextualAnimViewModel & UContextualAnimMovieSceneNotifyTrack::GetViewModel() const
```

Границы Ctags · строки 13–16

```
15 Возвращает GetTypedOuter<UMovieScene>()->GetTypedOuter<UContextualAnimMovieSceneSequence>()->GetViewModel()
```

<a id="sym-212320"></a>

## UContextualAnimMovieSceneNotifyTrack::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 18 · function

```
void UContextualAnimMovieSceneNotifyTrack::Initialize(UAnimSequenceBase & AnimationRef,const FAnimNotifyTrack & NotifyTrack)
```

AST · строки 18–36

```
21 Записывает в Animation значение &AnimationRef
23 Вызывает SetDisplayName(FText::FromName(NotifyTrack.TrackName))
25 Перебор — for (const FAnimNotifyEvent* NotifyEvent : NotifyTrack.Notifies)
28   Объявляет — UContextualAnimMovieSceneNotifySection* Section = CastChecked<UContextualAnimMovieSceneNotifySection>(CreateNewSection());
31   Вызывает Section->Initialize(*NotifyEvent)
34   Вызывает AddSection(*Section)
```

<a id="sym-212321"></a>

## UContextualAnimMovieSceneNotifyTrack::GetAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 38 · function

```
UAnimSequenceBase & UContextualAnimMovieSceneNotifyTrack::GetAnimation() const
```

Границы Ctags · строки 38–42

```
40 Вызывает check(Animation.IsValid())
41 Возвращает *Animation.Get()
```

<a id="sym-212322"></a>

## UContextualAnimMovieSceneNotifyTrack::CreateNewSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 44 · function

```
UMovieSceneSection * UContextualAnimMovieSceneNotifyTrack::CreateNewSection()
```

AST · строки 44–47

```
46 Возвращает NewObject<UContextualAnimMovieSceneNotifySection>(this, NAME_None, RF_Transactional)
```

<a id="sym-212323"></a>

## UContextualAnimMovieSceneNotifyTrack::AddSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 49 · function

```
void UContextualAnimMovieSceneNotifyTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Sections.Add(&Section)
```

<a id="sym-212324"></a>

## UContextualAnimMovieSceneNotifyTrack::SupportsType

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 54 · function

```
bool UContextualAnimMovieSceneNotifyTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 54–57

```
56 Возвращает SectionClass == UContextualAnimMovieSceneNotifySection::StaticClass()
56 Операция — ;
```

<a id="sym-212325"></a>

## UContextualAnimMovieSceneNotifyTrack::GetAllSections

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 59 · function

```
const TArray<UMovieSceneSection * > & UContextualAnimMovieSceneNotifyTrack::GetAllSections() const
```

Границы Ctags · строки 59–62

```
61 Возвращает Sections
```

<a id="sym-212326"></a>

## UContextualAnimMovieSceneNotifyTrack::HasSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 64 · function

```
bool UContextualAnimMovieSceneNotifyTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Sections.Contains(&Section)
```

<a id="sym-212327"></a>

## UContextualAnimMovieSceneNotifyTrack::IsEmpty

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 69 · function

```
bool UContextualAnimMovieSceneNotifyTrack::IsEmpty() const
```

AST · строки 69–72

```
71 Возвращает Sections.Num() != 0
```

<a id="sym-212328"></a>

## UContextualAnimMovieSceneNotifyTrack::RemoveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 74 · function

```
void UContextualAnimMovieSceneNotifyTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 74–95

```
77 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
78 Вызывает check(AssetEditorSubsystem)
79 Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(&GetAnimation())
82 Объявляет — UContextualAnimMovieSceneNotifySection* NotifySection = CastChecked<UContextualAnimMovieSceneNotifySection>(&Section);
84 Объявляет — UAnimSequenceBase& Anim = GetAnimation();
86 Объявляет — FGuid Guid = NotifySection->GetAnimNotifyEventGuid();
87 Объявляет — const int32 TotalRemoved = Anim.Notifies.RemoveAll([&Guid](const FAnimNotifyEvent& Event) { return Event.Guid == Guid; });
88 Если (TotalRemoved)
90   Вызывает GetViewModel().AnimationModified(Anim)
94 Вызывает Sections.Remove(&Section)
```

<a id="sym-212329"></a>

## UContextualAnimMovieSceneNotifyTrack::RemoveSection::__anone9ed83780102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 87 · function

```
UContextualAnimMovieSceneNotifyTrack::RemoveSection::__anone9ed83780102(const FAnimNotifyEvent& Event)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [&Guid]
87 Возвращает Event.Guid == Guid
```

<a id="sym-212330"></a>

## UContextualAnimMovieSceneNotifyTrack::RemoveSectionAt

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 97 · function

```
void UContextualAnimMovieSceneNotifyTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 97–101

```
99 Вызывает check(Sections.IsValidIndex(SectionIndex))
100 Вызывает RemoveSection(*Sections[SectionIndex])
```

<a id="sym-212331"></a>

## UContextualAnimMovieSceneNotifyTrack::OnSectionMoved

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrack.cpp, строка 104 · function

```
EMovieSceneSectionMovedResult UContextualAnimMovieSceneNotifyTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

AST · строки 104–138

```
106 Если (Params.MoveType == EPropertyChangeType::ValueSet)
108   Объявляет — UContextualAnimMovieSceneNotifySection* NotifySection = CastChecked<UContextualAnimMovieSceneNotifySection>(&Section);
110   Объявляет — FFrameRate TickResolution = GetTypedOuter<UMovieScene>()->GetTickResolution();
112   Если (FAnimNotifyEvent* NotifyEventPtr = NotifySection->GetAnimNotifyEvent())
114     Объявляет — UAnimSequenceBase* Anim = nullptr;
115     Если (NotifyEventPtr->NotifyStateClass)
117       Записывает в Anim значение NotifyEventPtr->NotifyStateClass->GetTypedOuter<UAnimSequenceBase>()
119     Иначе
119       Если (NotifyEventPtr->Notify)
121         Записывает в Anim значение NotifyEventPtr->Notify->GetTypedOuter<UAnimSequenceBase>()
124     Если (Anim)
126       Объявляет — const float SectionStartTime = (float)TickResolution.AsSeconds(NotifySection->GetInclusiveStartFrame());
127       Объявляет — const float SectionEndTime = (float)TickResolution.AsSeconds(NotifySection->GetExclusiveEndFrame());
129       Вызывает NotifyEventPtr->SetTime(SectionStartTime)
130       Вызывает NotifyEventPtr->SetDuration(SectionEndTime - SectionStartTime)
132       Вызывает GetViewModel().AnimationModified(*Anim)
137 Возвращает EMovieSceneSectionMovedResult::None
```

<a id="sym-212332"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::FContextualAnimMovieSceneNotifyTrackEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 33 · function

```
FContextualAnimMovieSceneNotifyTrackEditor::FContextualAnimMovieSceneNotifyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 33–37

```
34 Инициализирует — : FMovieSceneTrackEditor(InSequencer) , NewIKTargetParams(nullptr)
36 Пустое тело функции.
```

<a id="sym-212333"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::AddReferencedObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 39 · function

```
void FContextualAnimMovieSceneNotifyTrackEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 39–45

```
41 Если (NewIKTargetParams)
43   Вызывает Collector.AddReferencedObject(NewIKTargetParams)
```

<a id="sym-212334"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::GetMovieSceneSequence

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 47 · function

```
UContextualAnimMovieSceneSequence & FContextualAnimMovieSceneNotifyTrackEditor::GetMovieSceneSequence() const
```

Границы Ctags · строки 47–52

```
49 Объявляет — UContextualAnimMovieSceneSequence* Sequence = GetFocusedMovieScene()->GetTypedOuter<UContextualAnimMovieSceneSequence>();
50 Вызывает check(Sequence)
51 Возвращает *Sequence
```

<a id="sym-212335"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CreateTrackEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 54 · function

```
TSharedRef<ISequencerTrackEditor> FContextualAnimMovieSceneNotifyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 54–57

```
56 Возвращает MakeShareable(new FContextualAnimMovieSceneNotifyTrackEditor(InSequencer))
```

<a id="sym-212336"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::MakeSectionInterface

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 59 · function

```
TSharedRef<ISequencerSection> FContextualAnimMovieSceneNotifyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 59–63

```
61 Вызывает checkf(SectionObject.GetClass()->IsChildOf<UContextualAnimMovieSceneNotifySection>(), TEXT("Unsupported section."))
62 Возвращает MakeShared<FContextualAnimNotifySection>(SectionObject)
```

<a id="sym-212337"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::OnInitialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 65 · function

```
void FContextualAnimMovieSceneNotifyTrackEditor::OnInitialize()
```

AST · строки 65–81

```
67 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
69 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShareable(new FUICommandList);
72 Объявляет — TSharedPtr<FExtensibilityManager> ExtensionManager = SequencerModule.GetToolBarExtensibilityManager();
73 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
74 Объявляет — TSharedPtr<const FExtensionBase> ToolbarExtension = ToolbarExtender->AddToolBarExtension( "CurveEditor", EExtensionHook::After, CommandList, FToolBarExtensionDelegate::CreateSP(this, &FContextualAnimMovieSceneNotifyTrackEditor::CustomizeToolBar) );
80 Вызывает ExtensionManager->AddExtender(ToolbarExtender)
```

<a id="sym-212338"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CustomizeToolBar

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 83 · function

```
void FContextualAnimMovieSceneNotifyTrackEditor::CustomizeToolBar(FToolBarBuilder & ToolBarBuilder)
```

AST · строки 83–103

```
85 Вызывает ToolBarBuilder.BeginSection("Custom")
87 Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateLambda([this]() { GetMovieSceneSequence().GetViewModel().SetDefaultMode(); }));
91 Записывает в Action.IsActionVisibleDelegate значение FIsActionButtonVisible::CreateLambda([this]() { return (GetSequencer() != nullptr) ? (GetMovieSceneSequence().GetViewModel().GetTimelineMode() == FContextualAnimViewModel::ETimelineMode::Notifies) : false; })
95 Вызывает ToolBarBuilder.AddToolBarButton( Action, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowLeft"))
102 Вызывает ToolBarBuilder.EndSection()
```

<a id="sym-212339"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CustomizeToolBar::__anona4b24dff0102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 87 · function

```
FContextualAnimMovieSceneNotifyTrackEditor::CustomizeToolBar::__anona4b24dff0102()
```

Лямбда AST · строки 87–89

```
87 Захват лямбды — [this]
88 Вызывает GetMovieSceneSequence().GetViewModel().SetDefaultMode()
```

<a id="sym-212340"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CustomizeToolBar::__anona4b24dff0202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 91 · function

```
FContextualAnimMovieSceneNotifyTrackEditor::CustomizeToolBar::__anona4b24dff0202()
```

Лямбда AST · строки 91–93

```
91 Захват лямбды — [this]
92 Возвращает (GetSequencer() != nullptr) ? (GetMovieSceneSequence().GetViewModel().GetTimelineMode() == FContextualAnimViewModel::ETimelineMode::Notifies) : false
```

<a id="sym-212341"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::FillNewNotifyMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 105 · function

```
void FContextualAnimMovieSceneNotifyTrackEditor::FillNewNotifyMenu(FMenuBuilder & MenuBuilder,bool bIsAnimNotifyState,UContextualAnimMovieSceneNotifyTrack * Track,int32 RowIndex)
```

AST · строки 105–123

```
108 Если (MenuBuilder.GetMultiBox()->GetBlocks().Num() > 1)
110   Вызывает MenuBuilder.AddMenuSeparator()
113 Объявляет — FOnClassPicked OnPicked(FOnClassPicked::CreateLambda([this, Track, RowIndex](UClass* InClass) { //FSlateApplication::Get().DismissAllMenus(); CreateNewSection(Track, RowIndex, InClass); } ));
121 Объявляет — TSharedRef<SWidget> AnimNotifyStateClassPicker = bIsAnimNotifyState ? PersonaUtils::MakeAnimNotifyStatePicker(&Track->GetAnimation(), OnPicked) : PersonaUtils::MakeAnimNotifyPicker(&Track->GetAnimation(), OnPicked);
122 Вызывает MenuBuilder.AddWidget(AnimNotifyStateClassPicker, FText(), true, false)
```

<a id="sym-212342"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::FillNewNotifyMenu::__anona4b24dff0302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 114 · function

```
FContextualAnimMovieSceneNotifyTrackEditor::FillNewNotifyMenu::__anona4b24dff0302(UClass* InClass)
```

Лямбда AST · строки 114–118

```
113 Захват лямбды — [this, Track, RowIndex]
117 Вызывает CreateNewSection(Track, RowIndex, InClass)
```

<a id="sym-212343"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildAddTrackMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 125 · function

```
void FContextualAnimMovieSceneNotifyTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 125–139

```
129 Если (GetMovieSceneSequence().GetViewModel().GetTimelineMode() == FContextualAnimViewModel::ETimelineMode::Notifies)
131   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NotifyTrack", "Notify Track"), LOCTEXT("NotifyTrackTooltip", "Adds a notify track"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FContextualAnimMovieSceneNotifyTrackEditor::AddNewNotifyTrack) ) )
```

<a id="sym-212344"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildOutlinerEditWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 141 · function

```
TSharedPtr<SWidget> FContextualAnimMovieSceneNotifyTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 141–191

```
145 Вызывает check(Track)
147 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
148 Если (!SequencerPtr.IsValid())
150   Возвращает SNullWidget::NullWidget
153 Объявляет — TWeakObjectPtr<UContextualAnimMovieSceneNotifyTrack> WeakTrack = Cast<UContextualAnimMovieSceneNotifyTrack>(Track);
154 Объявляет — const int32 RowIndex = Params.TrackInsertRowIndex;
155 Объявляет — auto SubMenuCallback = [this, WeakTrack, RowIndex] { FMenuBuilder MenuBuilder(true, nullptr); UContextualAnimMovieSceneNotifyTrack* TrackPtr = WeakTrack.Get(); if (TrackPtr) { //@TODO: Add shortcut for Motion Warping window too and group these options in two sections MenuBuilder.AddSubMenu( LOCTEXT("AddIKWindow", "Add IK Window"), LOCTEXT("AddIKWindowTooltip", "Adds new IK Window"), FNewMenuDelegate::CreateRaw(this, &FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetSubMenu, TrackPtr, RowIndex)); MenuBuilder.AddSubMenu( LOCTEXT("AddNotify", "Add Notify"), LOCTEXT("AddNotifyToolTip", "Adds new AnimNotify"), FNewMenuDelegate::CreateRaw(this, &FContextualAnimMovieSceneNotifyTrackEditor::FillNewNotifyMenu, false /*bIsAnimNotifyState*/, TrackPtr, RowIndex)); MenuBuilder.AddSubMenu( LOCTEXT("AddNotifyState", "Add Notify State"), LOCTEXT("AddNotifyStateToolTip", "Adds new AnimNotifyState"), FNewMenuDelegate::CreateRaw(this, &FContextualAnimMovieSceneNotifyTrackEditor::FillNewNotifyMenu, true /*bIsAnimNotifyState*/, TrackPtr, RowIndex)); } else { MenuBuilder.AddWidget(SNew(STextBlock).Text(LOCTEXT("InvalidTrack", "Track is no longer valid")), FText(), true); } return MenuBuilder.MakeWidget(); };
187 Возвращает UE::Sequencer::MakeAddButton( LOCTEXT("Notify", "Notify"), FOnGetContent::CreateLambda(SubMenuCallback), Params.ViewModel)
```

<a id="sym-212345"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildOutlinerEditWidget::__anona4b24dff0402

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 156 · function

```
FContextualAnimMovieSceneNotifyTrackEditor::BuildOutlinerEditWidget::__anona4b24dff0402
```

Лямбда AST · строки 156–185

```
155 Захват лямбды — [this, WeakTrack, RowIndex]
157 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
159 Объявляет — UContextualAnimMovieSceneNotifyTrack* TrackPtr = WeakTrack.Get();
160 Если (TrackPtr)
164   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddIKWindow", "Add IK Window"), LOCTEXT("AddIKWindowTooltip", "Adds new IK Window"), FNewMenuDelegate::CreateRaw(this, &FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetSubMenu, TrackPtr, RowIndex))
169   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddNotify", "Add Notify"), LOCTEXT("AddNotifyToolTip", "Adds new AnimNotify"), FNewMenuDelegate::CreateRaw(this, &FContextualAnimMovieSceneNotifyTrackEditor::FillNewNotifyMenu, false /*bIsAnimNotifyState*/, TrackPtr, RowIndex))
174   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddNotifyState", "Add Notify State"), LOCTEXT("AddNotifyStateToolTip", "Adds new AnimNotifyState"), FNewMenuDelegate::CreateRaw(this, &FContextualAnimMovieSceneNotifyTrackEditor::FillNewNotifyMenu, true /*bIsAnimNotifyState*/, TrackPtr, RowIndex))
179 Иначе
181   Вызывает MenuBuilder.AddWidget(SNew(STextBlock).Text(LOCTEXT("InvalidTrack", "Track is no longer valid")), FText(), true)
184 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-212346"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetSubMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 193 · function

```
void FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetSubMenu(FMenuBuilder & MenuBuilder,UContextualAnimMovieSceneNotifyTrack * Track,int32 RowIndex)
```

AST · строки 193–233

```
197 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CreateNewIKTarget", "Create new IK Target"))
199 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("NewIKTarget", "New IK Target"), LOCTEXT("NewIKTargetTooltip", "Creates a new IK Target and adds an IK window for it"), FNewMenuDelegate::CreateRaw(this, &FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetWidget, Track, RowIndex), false, FSlateIcon() )
207 Вызывает MenuBuilder.EndSection()
212 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AvailableIKTargets", "Available IK Targets"))
214 Объявляет — const UContextualAnimSceneAsset* SceneAsset = GetMovieSceneSequence().GetViewModel().GetSceneAsset();
215 Объявляет — const FContextualAnimTrack* AnimTrack = SceneAsset->FindAnimTrackByAnimation(&Track->GetAnimation());
216 Вызывает check(AnimTrack)
218 Объявляет — const TArray<FContextualAnimIKTargetDefinition>& IKTargetDefs = SceneAsset->GetIKTargetDefsForRole(AnimTrack->Role).IKTargetDefs;
219 Перебор — for (const FContextualAnimIKTargetDefinition& IKTargetDef : IKTargetDefs)
221   Объявляет — const FName GoalName = IKTargetDef.GoalName;
222   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(GoalName), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, Track, RowIndex, GoalName]() { CreateNewIKSection(Track, RowIndex, GoalName); })))
231 Вызывает MenuBuilder.EndSection()
```

<a id="sym-212347"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetSubMenu::__anona4b24dff0502

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 226 · function

```
FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetSubMenu::__anona4b24dff0502()
```

Лямбда AST · строки 226–228

```
226 Захват лямбды — [this, Track, RowIndex, GoalName]
227 Вызывает CreateNewIKSection(Track, RowIndex, GoalName)
```

<a id="sym-212348"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CreateNewIKSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 235 · function

```
UContextualAnimMovieSceneNotifySection * FContextualAnimMovieSceneNotifyTrackEditor::CreateNewIKSection(UContextualAnimMovieSceneNotifyTrack * Track,int32 RowIndex,const FName & GoalName)
```

AST · строки 235–246

```
237 Объявляет — UContextualAnimMovieSceneNotifySection* NewSection = CreateNewSection(Track, RowIndex, UAnimNotifyState_IKWindow::StaticClass());
238 Вызывает check(NewSection)
240 Объявляет — UAnimNotifyState_IKWindow* AnimNotify = Cast<UAnimNotifyState_IKWindow>(NewSection->GetAnimNotifyState());
241 Вызывает check(AnimNotify)
243 Записывает в AnimNotify->GoalName значение GoalName
245 Возвращает NewSection
```

<a id="sym-212349"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 248 · function

```
void FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetWidget(FMenuBuilder & MenuBuilder,UContextualAnimMovieSceneNotifyTrack * Track,int32 RowIndex)
```

AST · строки 248–306

```
250 Если (NewIKTargetParams == nullptr)
252   Записывает в NewIKTargetParams значение NewObject<UContextualAnimNewIKTargetParams>(UContextualAnimNewIKTargetParams::StaticClass())
255 Вызывает check(NewIKTargetParams)
257 Вызывает NewIKTargetParams->Reset(*GetMovieSceneSequence().GetViewModel().GetSceneAsset(), Track->GetAnimation())
259 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
261 Объявляет — FDetailsViewArgs Args;
262 Записывает в Args.bHideSelectionTip значение true
263 Записывает в Args.bAllowSearch значение false
264 Записывает в Args.bAllowFavoriteSystem значение false
266 Объявляет — TSharedPtr<IDetailsView> Widget = PropertyModule.CreateDetailView(Args);
267 Вызывает Widget->SetObject(NewIKTargetParams)
269 Вызывает MenuBuilder.AddWidget( SNew(SBox) .MinDesiredWidth(500.0f) .MaxDesiredWidth(500.f) .MaxDesiredHeight(400.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ Widget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SButton) .ContentPadding(3) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .IsEnabled_Lambda([this](){ return NewIKTargetParams->HasValidData(); }) .OnClicked_Lambda([this, Track, RowIndex]() { GetMovieSceneSequence().GetViewModel().AddNewIKTarget(*NewIKTargetParams); // Create IK section for the newly created target CreateNewIKSection(Track, RowIndex, NewIKTargetParams->GoalName); FSlateApplication::Get().DismissAllMenus(); return FReply::Handled(); }) .Text(LOCTEXT("OK", "OK")) ] ], FText(), true, false)
```

<a id="sym-212350"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetWidget::__anona4b24dff0602

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 290 · function

```
FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetWidget::__anona4b24dff0602()
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [this]
290 Возвращает NewIKTargetParams->HasValidData()
```

<a id="sym-212351"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetWidget::__anona4b24dff0702

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 292 · function

```
FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetWidget::__anona4b24dff0702()
```

Лямбда AST · строки 292–301

```
291 Захват лямбды — [this, Track, RowIndex]
293 Вызывает GetMovieSceneSequence().GetViewModel().AddNewIKTarget(*NewIKTargetParams)
296 Вызывает CreateNewIKSection(Track, RowIndex, NewIKTargetParams->GoalName)
298 Вызывает FSlateApplication::Get().DismissAllMenus()
300 Возвращает FReply::Handled()
```

<a id="sym-212352"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 308 · function

```
void FContextualAnimMovieSceneNotifyTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 308–311

```
309 Пустое тело функции.
```

<a id="sym-212353"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::AddNewNotifyTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 313 · function

```
void FContextualAnimMovieSceneNotifyTrackEditor::AddNewNotifyTrack()
```

AST · строки 313–363

```
315 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
316 Если (!SequencerPtr.IsValid())
318   Завершает вызов без значения
322 Объявляет — auto GetNewTrackName = [](UAnimSequenceBase* InAnimSequenceBase) -> FName { TArray<FName> TrackNames; TrackNames.Reserve(50); for (const FAnimNotifyTrack& Track : InAnimSequenceBase->AnimNotifyTracks) { TrackNames.Add(Track.TrackName); } FName NameToTest; int32 TrackIndex = 1; do { NameToTest = *FString::FromInt(TrackIndex++); } while (TrackNames.Contains(NameToTest)); return NameToTest; };
343 Объявляет — UAnimSequenceBase* Animation = GetMovieSceneSequence().GetViewModel().GetEditingAnimation();
344 Вызывает check(Animation)
348 Объявляет — FAnimNotifyTrack NewNotifyTrack;
349 Записывает в NewNotifyTrack.TrackName значение GetNewTrackName(Animation)
350 Записывает в NewNotifyTrack.TrackColor значение FLinearColor::White
352 Вызывает Animation->AnimNotifyTracks.Add(NewNotifyTrack)
354 Вызывает GetMovieSceneSequence().GetViewModel().AnimationModified(*Animation)
357 Объявляет — UContextualAnimMovieSceneNotifyTrack* MovieSceneTrack = GetMovieSceneSequence().GetMovieScene()->AddTrack<UContextualAnimMovieSceneNotifyTrack>();
358 Вызывает check(MovieSceneTrack)
360 Вызывает MovieSceneTrack->Initialize(*Animation, NewNotifyTrack)
362 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-212354"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::AddNewNotifyTrack::__anona4b24dff0802

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 323 · function

```
FName FContextualAnimMovieSceneNotifyTrackEditor::AddNewNotifyTrack::__anona4b24dff0802(UAnimSequenceBase* InAnimSequenceBase)
```

Лямбда AST · строки 323–341

```
322 Захват лямбды — []
324 Объявляет — TArray<FName> TrackNames;
325 Вызывает TrackNames.Reserve(50)
327 Перебор — for (const FAnimNotifyTrack& Track : InAnimSequenceBase->AnimNotifyTracks)
329   Вызывает TrackNames.Add(Track.TrackName)
332 Объявляет — FName NameToTest;
333 Объявляет — int32 TrackIndex = 1;
335 Тело цикла — do
337   Записывает в NameToTest значение *FString::FromInt(TrackIndex++)
335 Условие продолжения — (TrackNames.Contains(NameToTest))
340 Возвращает NameToTest
```

<a id="sym-212355"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::SupportsType

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 365 · function

```
bool FContextualAnimMovieSceneNotifyTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 365–368

```
367 Возвращает (Type == UContextualAnimMovieSceneNotifyTrack::StaticClass())
```

<a id="sym-212356"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::SupportsSequence

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 370 · function

```
bool FContextualAnimMovieSceneNotifyTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 370–374

```
372 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UContextualAnimMovieSceneNotifyTrack::StaticClass()) : ETrackSupport::NotSupported;
373 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-212357"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CreateNewSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 376 · function

```
UContextualAnimMovieSceneNotifySection * FContextualAnimMovieSceneNotifyTrackEditor::CreateNewSection(UContextualAnimMovieSceneNotifyTrack * Track,int32 RowIndex,UClass * NotifyClass)
```

AST · строки 376–450

```
378 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
379 Если (SequencerPtr.IsValid())
381   Объявляет — UAnimSequenceBase& Animation = Track->GetAnimation();
383   Объявляет — const FName TrackName = FName(Track->GetDisplayName().ToString());
384   Объявляет — const int32 TrackIndex = Animation.AnimNotifyTracks.IndexOfByPredicate([TrackName](const FAnimNotifyTrack& AnimNotifyTrack) { return AnimNotifyTrack.TrackName == TrackName; });
385   Вызывает check(TrackIndex != INDEX_NONE)
388   Объявляет — FAnimNotifyEvent& NewEvent = Animation.Notifies.AddDefaulted_GetRef();
390   Записывает в NewEvent.Guid значение FGuid::NewGuid()
392   Объявляет — const float StartTime = 0.f;
393   Вызывает NewEvent.Link(&Animation, StartTime)
394   Записывает в NewEvent.TriggerTimeOffset значение GetTriggerTimeOffsetForType(Animation.CalculateOffsetForNotify(StartTime))
395   Записывает в NewEvent.TrackIndex значение TrackIndex
397   Если (NotifyClass)
399     Объявляет — UObject* AnimNotifyClass = NewObject<UObject>(&Animation, NotifyClass, NAME_None, RF_Transactional);
400     Записывает в NewEvent.NotifyStateClass значение Cast<UAnimNotifyState>(AnimNotifyClass)
401     Записывает в NewEvent.Notify значение Cast<UAnimNotify>(AnimNotifyClass)
403     Если (NewEvent.NotifyStateClass)
406       Вызывает NewEvent.SetDuration(1 / 30.f)
407       Вызывает NewEvent.EndLink.Link(&Animation, NewEvent.EndLink.GetTime())
408       Записывает в NewEvent.TriggerWeightThreshold значение NewEvent.NotifyStateClass->GetDefaultTriggerWeightThreshold()
409       Записывает в NewEvent.NotifyName значение FName(*NewEvent.NotifyStateClass->GetNotifyName())
411     Иначе
411       Если (NewEvent.Notify)
413         Записывает в NewEvent.TriggerWeightThreshold значение NewEvent.Notify->GetDefaultTriggerWeightThreshold()
414         Записывает в NewEvent.NotifyName значение FName(*NewEvent.Notify->GetNotifyName())
417   Иначе
419     Записывает в NewEvent.Notify значение nullptr
420     Записывает в NewEvent.NotifyStateClass значение nullptr
425   Объявляет — UContextualAnimMovieSceneNotifySection* NewSection = CastChecked<UContextualAnimMovieSceneNotifySection>(Track->CreateNewSection());
427   Вызывает NewSection->SetRowIndex(RowIndex)
430   Вызывает NewSection->Initialize(NewEvent)
432   Вызывает GetMovieSceneSequence().GetViewModel().AnimationModified(Animation)
435   Вызывает Track->AddSection(*NewSection)
436   Вызывает Track->UpdateEasing()
437   Вызывает Track->Modify()
440   Вызывает SequencerPtr->EmptySelection()
441   Вызывает SequencerPtr->SelectSection(NewSection)
442   Вызывает SequencerPtr->ThrobSectionSelection()
444   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
446   Возвращает NewSection
449 Возвращает nullptr
```

<a id="sym-212358"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CreateNewSection::__anona4b24dff0902

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 384 · function

```
FContextualAnimMovieSceneNotifyTrackEditor::CreateNewSection::__anona4b24dff0902(const FAnimNotifyTrack& AnimNotifyTrack)
```

Лямбда AST · строки 384–384

```
384 Захват лямбды — [TrackName]
384 Возвращает AnimNotifyTrack.TrackName == TrackName
```

<a id="sym-212359"></a>

## FContextualAnimNotifySection::GetNotifySection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 455 · function

```
UContextualAnimMovieSceneNotifySection * FContextualAnimNotifySection::GetNotifySection() const
```

AST · строки 455–463

```
457 Если (UContextualAnimMovieSceneNotifySection* NotifySection = Cast<UContextualAnimMovieSceneNotifySection>(WeakSection.Get()))
459   Возвращает NotifySection
462 Возвращает nullptr
```

<a id="sym-212360"></a>

## FContextualAnimNotifySection::PaintNotifyName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 465 · function

```
void FContextualAnimNotifySection::PaintNotifyName(FSequencerSectionPainter & Painter,int32 LayerId,const FString & InEventString,float PixelPos,bool bIsEventValid)
```

AST · строки 465–524

```
467 Объявляет — static const int32 FontSize = 10;
468 Объявляет — static const float BoxOffsetPx = 10.f;
469 Объявляет — static const TCHAR* WarningString = TEXT("\xf071");
471 Объявляет — const FSlateFontInfo FontAwesomeFont = FAppStyle::Get().GetFontStyle("FontAwesome.10");
472 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
473 Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
475 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
478 Объявляет — static FVector2D WarningSize = FontMeasureService->Measure(WarningString, FontAwesomeFont);
479 Объявляет — const FMargin WarningPadding = (bIsEventValid || InEventString.Len() == 0) ? FMargin(0.f) : FMargin(0.f, 0.f, 4.f, 0.f);
480 Объявляет — const FMargin BoxPadding = FMargin(4.0f, 2.0f);
482 Объявляет — const FVector2D TextSize = FontMeasureService->Measure(InEventString, SmallLayoutFont);
483 Объявляет — const FVector2D IconSize = bIsEventValid ? FVector2D::ZeroVector : WarningSize;
484 Объявляет — const FVector2D PaddedIconSize = IconSize + WarningPadding.GetDesiredSize();
485 Объявляет — const FVector2D BoxSize = FVector2D(TextSize.X + PaddedIconSize.X, FMath::Max(TextSize.Y, PaddedIconSize.Y)) + BoxPadding.GetDesiredSize();
487 Объявляет — FVector2D BoxOffset = FVector2D(PixelPos + BoxOffsetPx, Painter.SectionGeometry.Size.Y * .5f - BoxSize.Y * .5f);
488 Объявляет — FVector2D IconOffset = FVector2D(BoxPadding.Left, BoxSize.Y * .5f - IconSize.Y * .5f);
489 Объявляет — FVector2D TextOffset = FVector2D(IconOffset.X + PaddedIconSize.X, BoxSize.Y * .5f - TextSize.Y * .5f);
492 Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId + 1, Painter.SectionGeometry.ToPaintGeometry(BoxSize, FSlateLayoutTransform(BoxOffset)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
501 Если (!bIsEventValid)
504   Вызывает FSlateDrawElement::MakeText( Painter.DrawElements, LayerId + 2, Painter.SectionGeometry.ToPaintGeometry(IconSize, FSlateLayoutTransform(BoxOffset + IconOffset)), WarningString, FontAwesomeFont, Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FAppStyle::GetWidgetStyle<FTextBlockStyle>("Log.Warning").ColorAndOpacity.GetSpecifiedColor() )
515 Вызывает FSlateDrawElement::MakeText( Painter.DrawElements, LayerId + 2, Painter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(BoxOffset + TextOffset)), InEventString, SmallLayoutFont, Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, DrawColor )
```

<a id="sym-212361"></a>

## FContextualAnimNotifySection::OnPaintSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 526 · function

```
int32 FContextualAnimNotifySection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 526–544

```
528 Объявляет — int32 LayerId = InPainter.PaintSectionBackground();
531 Объявляет — TOptional<FSlateClippingState> PreviousClipState = InPainter.DrawElements.GetClippingState();
532 Вызывает InPainter.DrawElements.PopClip()
535 Вызывает FContextualAnimNotifySection::PaintNotifyName(InPainter, LayerId, GetNotifyName(), 0, true)
538 Если (PreviousClipState.IsSet())
540   Вызывает InPainter.DrawElements.GetClippingManager().PushClippingState(PreviousClipState.GetValue())
543 Возвращает LayerId
```

<a id="sym-212362"></a>

## FContextualAnimNotifySection::SectionIsResizable

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 546 · function

```
bool FContextualAnimNotifySection::SectionIsResizable() const
```

AST · строки 546–555

```
548 Если (UContextualAnimMovieSceneNotifySection* NotifySection = GetNotifySection())
550   Объявляет — const FAnimNotifyEvent* AnimNotifyEvent = NotifySection->GetAnimNotifyEvent();
551   Возвращает (AnimNotifyEvent && AnimNotifyEvent->NotifyStateClass)
554 Возвращает false
```

<a id="sym-212363"></a>

## FContextualAnimNotifySection::GetNotifyName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneNotifyTrackEditor.cpp, строка 557 · function

```
FString FContextualAnimNotifySection::GetNotifyName() const
```

AST · строки 557–576

```
559 Если (const UContextualAnimMovieSceneNotifySection* NotifySection = GetNotifySection())
561   Объявляет — const FAnimNotifyEvent* AnimNotifyEvent = NotifySection->GetAnimNotifyEvent();
562   Если (AnimNotifyEvent)
564     Если (AnimNotifyEvent->NotifyStateClass)
566       Возвращает AnimNotifyEvent->NotifyStateClass->GetNotifyName()
568     Иначе
568       Если (AnimNotifyEvent->Notify)
570         Возвращает AnimNotifyEvent->Notify->GetNotifyName()
575 Возвращает FString(TEXT("Invalid"))
```

<a id="sym-212364"></a>

## UContextualAnimMovieSceneSection::GetOwnerTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSection.cpp, строка 10 · function

```
UContextualAnimMovieSceneTrack & UContextualAnimMovieSceneSection::GetOwnerTrack() const
```

Границы Ctags · строки 10–16

```
12 Объявляет — UContextualAnimMovieSceneTrack* OwnerTrackPtr = GetTypedOuter<UContextualAnimMovieSceneTrack>();
13 Вызывает check(OwnerTrackPtr)
15 Возвращает *OwnerTrackPtr
```

<a id="sym-212365"></a>

## UContextualAnimMovieSceneSection::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSection.cpp, строка 18 · function

```
void UContextualAnimMovieSceneSection::Initialize(int32 InSectionIdx,int32 InAnimSetIdx,int32 InAnimTrackIdx,int32 InSegmentIdx)
```

AST · строки 18–24

```
20 Записывает в SectionIdx значение InSectionIdx
21 Записывает в AnimSetIdx значение InAnimSetIdx
22 Записывает в AnimTrackIdx значение InAnimTrackIdx
23 Записывает в SegmentIdx значение InSegmentIdx
```

<a id="sym-212366"></a>

## UContextualAnimMovieSceneSection::GetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSection.cpp, строка 26 · function

```
FContextualAnimTrack & UContextualAnimMovieSceneSection::GetAnimTrack() const
```

Границы Ctags · строки 26–32

```
28 Объявляет — const FContextualAnimTrack* AnimTrack = GetOwnerTrack().GetViewModel().GetSceneAsset()->GetAnimTrack(SectionIdx, AnimSetIdx, AnimTrackIdx);
29 Вызывает check(AnimTrack)
31 Возвращает *const_cast<FContextualAnimTrack*>(AnimTrack)
```

<a id="sym-212367"></a>

## UContextualAnimMovieSceneSequence::UContextualAnimMovieSceneSequence

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 10 · function

```
UContextualAnimMovieSceneSequence::UContextualAnimMovieSceneSequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-212368"></a>

## UContextualAnimMovieSceneSequence::IsTrackSupportedImpl

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 16 · function

```
ETrackSupport UContextualAnimMovieSceneSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

AST · строки 16–25

```
18 Если (InTrackClass == UContextualAnimMovieSceneNotifyTrack::StaticClass() || InTrackClass == UContextualAnimMovieSceneTrack::StaticClass())
21   Возвращает ETrackSupport::Supported
24 Возвращает Super::IsTrackSupportedImpl(InTrackClass)
```

<a id="sym-212369"></a>

## UContextualAnimMovieSceneSequence::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 27 · function

```
void UContextualAnimMovieSceneSequence::Initialize(const TSharedRef<FContextualAnimViewModel> & ViewModelRef)
```

Выполняет присваивание ViewModelPtr из ViewModelRef. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в ViewModelPtr значение ViewModelRef
```

<a id="sym-212370"></a>

## UContextualAnimMovieSceneSequence::BindPossessableObject

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 32 · function

```
void UContextualAnimMovieSceneSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 32–38

```
34 Если (AActor* Actor = Cast<AActor>(&PossessedObject))
36   Вызывает BoundActors.Add(ObjectId, Actor)
```

<a id="sym-212371"></a>

## UContextualAnimMovieSceneSequence::CanPossessObject

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 40 · function

```
bool UContextualAnimMovieSceneSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-212372"></a>

## UContextualAnimMovieSceneSequence::LocateBoundObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 45 · function

```
void UContextualAnimMovieSceneSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 45–52

```
47 Объявляет — const TWeakObjectPtr<AActor>* WeakActorPtr = BoundActors.Find(ObjectId);
48 Если (WeakActorPtr && WeakActorPtr->IsValid())
50   Вызывает OutObjects.Add(WeakActorPtr->Get())
```

<a id="sym-212373"></a>

## UContextualAnimMovieSceneSequence::GetParentObject

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 54 · function

```
UObject * UContextualAnimMovieSceneSequence::GetParentObject(UObject * Object) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 54–57

```
56 Возвращает nullptr
```

<a id="sym-212374"></a>

## UContextualAnimMovieSceneSequence::UnbindPossessableObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 59 · function

```
void UContextualAnimMovieSceneSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

Передаёт управление BoundActors.Remove с аргументами ObjectId. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает BoundActors.Remove(ObjectId)
```

<a id="sym-212375"></a>

## UContextualAnimMovieSceneSequence::UnbindObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 64 · function

```
void UContextualAnimMovieSceneSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * Context)
```

Передаёт управление BoundActors.Remove с аргументами ObjectId. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает BoundActors.Remove(ObjectId)
```

<a id="sym-212376"></a>

## UContextualAnimMovieSceneSequence::UnbindInvalidObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 69 · function

```
void UContextualAnimMovieSceneSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * Context)
```

Передаёт управление BoundActors.Remove с аргументами ObjectId. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает BoundActors.Remove(ObjectId)
```

<a id="sym-212377"></a>

## UContextualAnimMovieSceneSequence::GetMovieScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneSequence.cpp, строка 74 · function

```
UMovieScene * UContextualAnimMovieSceneSequence::GetMovieScene() const
```

AST · строки 74–79

```
76 Объявляет — UMovieScene* MovieScene = GetViewModel().GetMovieScene();
77 Вызывает checkf(MovieScene, TEXT("ContextualAnim sequence not initialized"))
78 Возвращает MovieScene
```

<a id="sym-212378"></a>

## UContextualAnimMovieSceneTrack::UContextualAnimMovieSceneTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 15 · function

```
UContextualAnimMovieSceneTrack::UContextualAnimMovieSceneTrack()
```

AST · строки 15–20

```
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Записывает в TrackTint значение FColor(110, 155, 57, 150)
```

<a id="sym-212379"></a>

## UContextualAnimMovieSceneTrack::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 22 · function

```
void UContextualAnimMovieSceneTrack::Initialize(const FName & InRole)
```

AST · строки 22–27

```
24 Записывает в Role значение InRole
26 Вызывает SetDisplayName(FText::FromString(FString::Printf(TEXT("Role: %s"), *Role.ToString())))
```

<a id="sym-212380"></a>

## UContextualAnimMovieSceneTrack::GetViewModel

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 29 · function

```
FContextualAnimViewModel & UContextualAnimMovieSceneTrack::GetViewModel() const
```

Границы Ctags · строки 29–32

```
31 Возвращает GetTypedOuter<UMovieScene>()->GetTypedOuter<UContextualAnimMovieSceneSequence>()->GetViewModel()
```

<a id="sym-212381"></a>

## UContextualAnimMovieSceneTrack::CreateNewSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 34 · function

```
UMovieSceneSection * UContextualAnimMovieSceneTrack::CreateNewSection()
```

AST · строки 34–37

```
36 Возвращает NewObject<UContextualAnimMovieSceneSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-212382"></a>

## UContextualAnimMovieSceneTrack::AddSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 39 · function

```
void UContextualAnimMovieSceneTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Sections.Add(&Section)
```

<a id="sym-212383"></a>

## UContextualAnimMovieSceneTrack::SupportsType

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 44 · function

```
bool UContextualAnimMovieSceneTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 44–47

```
46 Возвращает SectionClass == UContextualAnimMovieSceneSection::StaticClass()
46 Операция — ;
```

<a id="sym-212384"></a>

## UContextualAnimMovieSceneTrack::GetAllSections

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 49 · function

```
const TArray<UMovieSceneSection * > & UContextualAnimMovieSceneTrack::GetAllSections() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Sections
```

<a id="sym-212385"></a>

## UContextualAnimMovieSceneTrack::HasSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 54 · function

```
bool UContextualAnimMovieSceneTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Sections.Contains(&Section)
```

<a id="sym-212386"></a>

## UContextualAnimMovieSceneTrack::IsEmpty

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 59 · function

```
bool UContextualAnimMovieSceneTrack::IsEmpty() const
```

AST · строки 59–62

```
61 Возвращает Sections.Num() != 0
```

<a id="sym-212387"></a>

## UContextualAnimMovieSceneTrack::RemoveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 64 · function

```
void UContextualAnimMovieSceneTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 64–68

```
67 Вызывает Sections.Remove(&Section)
```

<a id="sym-212388"></a>

## UContextualAnimMovieSceneTrack::RemoveSectionAt

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 70 · function

```
void UContextualAnimMovieSceneTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 70–74

```
72 Вызывает check(Sections.IsValidIndex(SectionIndex))
73 Вызывает RemoveSection(*Sections[SectionIndex])
```

<a id="sym-212389"></a>

## UContextualAnimMovieSceneTrack::OnSectionMoved

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 77 · function

```
EMovieSceneSectionMovedResult UContextualAnimMovieSceneTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

AST · строки 77–93

```
79 Если (Params.MoveType == EPropertyChangeType::ValueSet)
81   Объявляет — UContextualAnimMovieSceneSection* NotifySection = CastChecked<UContextualAnimMovieSceneSection>(&Section);
83   Объявляет — const FContextualAnimTrack& AnimTrack = NotifySection->GetAnimTrack();
84   Если (AnimTrack.Animation)
86     Объявляет — const float AnimLength = AnimTrack.Animation->GetPlayLength();
87     Объявляет — const FFrameRate TickResolution = GetTypedOuter<UMovieScene>()->GetTickResolution();
88     Вызывает NotifySection->SetRange(TRange<FFrameNumber>::Inclusive(0, (AnimLength * TickResolution).RoundToFrame()))
92 Возвращает EMovieSceneSectionMovedResult::None
```

<a id="sym-212390"></a>

## UContextualAnimMovieSceneTrack::GetLabelColor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 95 · function

```
FSlateColor UContextualAnimMovieSceneTrack::GetLabelColor(const FMovieSceneLabelParams & LabelParams) const
```

AST · строки 95–110

```
97 Если (Role != NAME_None)
99   Если (const UContextualAnimSceneAsset* SceneAsset = GetViewModel().GetSceneAsset())
101     Объявляет — const TArray<FName> ValidRoles = SceneAsset->GetRoles();
102     Если (ValidRoles.Contains(Role) == false)
104       Возвращает FSlateColor(FColor::Red)
109 Возвращает Super::GetLabelColor(LabelParams)
```

<a id="sym-212391"></a>

## UContextualAnimMovieSceneTrack::GetDisplayNameToolTipText

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrack.cpp, строка 112 · function

```
FText UContextualAnimMovieSceneTrack::GetDisplayNameToolTipText(const FMovieSceneLabelParams & LabelParams) const
```

AST · строки 112–129

```
114 Если (Role != NAME_None)
116   Если (const UContextualAnimSceneAsset* SceneAsset = GetViewModel().GetSceneAsset())
118     Объявляет — const TArray<FName> ValidRoles = SceneAsset->GetRoles();
119     Если (ValidRoles.Contains(Role) == false)
121       Возвращает FText::Format(LOCTEXT("ContextualAnimMovieSceneTrack_MissingRole", "Role {0} is missing from Role Asset {1}. Add the role to the Roles Asset, or Update Roles in the details panel."), FText::FromName(Role), FText::FromString(GetNameSafe(SceneAsset)))
128 Возвращает Super::GetDisplayNameToolTipText(LabelParams)
```

<a id="sym-212392"></a>

## FContextualAnimMovieSceneTrackEditor::FContextualAnimMovieSceneTrackEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 16 · function

```
FContextualAnimMovieSceneTrackEditor::FContextualAnimMovieSceneTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 16–19

```
17 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
18 Пустое тело функции.
```

<a id="sym-212393"></a>

## FContextualAnimMovieSceneTrackEditor::CreateTrackEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 21 · function

```
TSharedRef<ISequencerTrackEditor> FContextualAnimMovieSceneTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 21–24

```
23 Возвращает MakeShareable(new FContextualAnimMovieSceneTrackEditor(InSequencer))
```

<a id="sym-212394"></a>

## FContextualAnimMovieSceneTrackEditor::MakeSectionInterface

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 26 · function

```
TSharedRef<ISequencerSection> FContextualAnimMovieSceneTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 26–30

```
28 Вызывает checkf(SectionObject.GetClass()->IsChildOf<UContextualAnimMovieSceneSection>(), TEXT("Unsupported section."))
29 Возвращает MakeShared<FContextualAnimSection>(SectionObject)
```

<a id="sym-212395"></a>

## FContextualAnimMovieSceneTrackEditor::BuildAddTrackMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 32 · function

```
void FContextualAnimMovieSceneTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 32–35

```
33 Пустое тело функции.
```

<a id="sym-212396"></a>

## FContextualAnimMovieSceneTrackEditor::BuildOutlinerEditWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 37 · function

```
TSharedPtr<SWidget> FContextualAnimMovieSceneTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 37–42

```
41 Возвращает SNullWidget::NullWidget
```

<a id="sym-212397"></a>

## FContextualAnimMovieSceneTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 44 · function

```
void FContextualAnimMovieSceneTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 44–47

```
45 Пустое тело функции.
```

<a id="sym-212398"></a>

## FContextualAnimMovieSceneTrackEditor::SupportsType

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 49 · function

```
bool FContextualAnimMovieSceneTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 49–52

```
51 Возвращает (Type == UContextualAnimMovieSceneTrack::StaticClass())
```

<a id="sym-212399"></a>

## FContextualAnimMovieSceneTrackEditor::SupportsSequence

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 54 · function

```
bool FContextualAnimMovieSceneTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 54–58

```
56 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UContextualAnimMovieSceneTrack::StaticClass()) : ETrackSupport::NotSupported;
57 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-212400"></a>

## FContextualAnimSection::OnPaintSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 63 · function

```
int32 FContextualAnimSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 63–93

```
65 Объявляет — int32 LayerId = FSequencerSection::OnPaintSection(InPainter);
67 Если (UContextualAnimMovieSceneSection* Section = Cast<UContextualAnimMovieSceneSection>(WeakSection.Get()))
69   Объявляет — const FContextualAnimViewModel& ViewModel = Section->GetOwnerTrack().GetViewModel();
71   Если (const FContextualAnimTrack* SelectedTrack = ViewModel.GetSelectedAnimTrack())
73     Если (Section->GetSectionIdx() == SelectedTrack->SectionIdx && Section->GetAnimSetIdx() == SelectedTrack->AnimSetIdx && Section->GetAnimTrackIdx() == SelectedTrack->AnimTrackIdx)
77       Объявляет — const ESlateDrawEffect DrawEffects = InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
79       Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, LayerId, InPainter.SectionGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("Sequencer.Section.LockedBorder")), DrawEffects, FStyleColors::AccentGreen.GetColor(FWidgetStyle()) )
87       Операция — ++LayerId
92 Возвращает LayerId
```

<a id="sym-212401"></a>

## FContextualAnimSection::GetSectionTitle

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 95 · function

```
FText FContextualAnimSection::GetSectionTitle() const
```

AST · строки 95–110

```
97 Если (UContextualAnimMovieSceneSection* Section = Cast<UContextualAnimMovieSceneSection>(WeakSection.Get()))
99   Если (Section->GetAnimTrack().Animation)
101     Возвращает FText::FromString(GetNameSafe(Section->GetAnimTrack().Animation))
103   Иначе
105     Возвращает FText::FromString(TEXT("No Animation"))
109 Возвращает FText::FromString(TEXT("Animation_Name"))
```

<a id="sym-212402"></a>

## FContextualAnimSection::OnSectionDoubleClicked

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 112 · function

```
FReply FContextualAnimSection::OnSectionDoubleClicked(const FGeometry & SectionGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 112–133

```
114 Если (UContextualAnimMovieSceneSection* Section = Cast<UContextualAnimMovieSceneSection>(WeakSection.Get()))
116   Если (Section->IsActive())
118     Объявляет — FContextualAnimTrack& AnimTrack = Section->GetAnimTrack();
119     Если (AnimTrack.Animation)
121       Вызывает Section->GetOwnerTrack().GetViewModel().SetNotifiesMode(Section->GetAnimTrack())
124   Иначе
126     Вызывает Section->GetOwnerTrack().GetViewModel().SetActiveAnimSetForSection(Section->GetSectionIdx(), Section->GetAnimSetIdx())
129   Возвращает FReply::Handled()
132 Возвращает FReply::Unhandled()
```

<a id="sym-212403"></a>

## FContextualAnimSection::GetSectionHeight

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimMovieSceneTrackEditor.cpp, строка 135 · function

```
float FContextualAnimSection::GetSectionHeight() const
```

AST · строки 135–138

```
137 Возвращает 28.f
```

<a id="sym-212404"></a>

## FContextualAnimPreviewScene::FContextualAnimPreviewScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimPreviewScene.cpp, строка 8 · function

```
FContextualAnimPreviewScene::FContextualAnimPreviewScene(ConstructionValues CVS,const TSharedRef<FContextualAnimAssetEditorToolkit> & EditorToolkit)
```

AST · строки 8–26

```
9 Инициализирует — : FAdvancedPreviewScene(CVS) , EditorToolkitPtr(EditorToolkit)
13 Объявляет — AWorldSettings* WorldSettings = GetWorld()->GetWorldSettings(true);
14 Записывает в WorldSettings->bEnableWorldBoundsChecks значение false
18 Объявляет — AActor* FloorActor = GetWorld()->SpawnActor<AActor>(AActor::StaticClass(), FTransform());
19 Вызывает check(FloorActor)
21 Объявляет — static const FString NewName = FString(TEXT("FloorComponent"));
22 Вызывает FloorMeshComponent->Rename(*NewName, FloorActor)
24 Вызывает FloorActor->SetRootComponent(FloorMeshComponent)
```

<a id="sym-212405"></a>

## FContextualAnimPreviewScene::Tick

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimPreviewScene.cpp, строка 28 · function

```
void FContextualAnimPreviewScene::Tick(float InDeltaTime)
```

AST · строки 28–33

```
30 Вызывает FAdvancedPreviewScene::Tick(InDeltaTime)
32 Вызывает GetWorld()->Tick(LEVELTICK_All, InDeltaTime)
```

<a id="sym-212406"></a>

## FContextualAnimTypeActions::GetName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimTypeActions.cpp, строка 9 · function

```
FText FContextualAnimTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "ContextualAnimTypeActionsName", "Contextual Anim Scene". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("ContextualAnimTypeActionsName", "Contextual Anim Scene")
```

<a id="sym-212407"></a>

## FContextualAnimTypeActions::GetTypeColor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimTypeActions.cpp, строка 14 · function

```
FColor FContextualAnimTypeActions::GetTypeColor() const
```

Возвращает результат FColor с аргументами 129, 196, 115. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FColor(129, 196, 115)
```

<a id="sym-212408"></a>

## FContextualAnimTypeActions::GetSupportedClass

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimTypeActions.cpp, строка 19 · function

```
UClass * FContextualAnimTypeActions::GetSupportedClass() const
```

Возвращает результат UContextualAnimSceneAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает UContextualAnimSceneAsset::StaticClass()
```

<a id="sym-212409"></a>

## FContextualAnimTypeActions::OpenAssetEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimTypeActions.cpp, строка 24 · function

```
void FContextualAnimTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 24–36

```
26 Объявляет — const EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
28 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
30   Если (UContextualAnimSceneAsset* Asset = Cast<UContextualAnimSceneAsset>(*ObjIt))
32     Объявляет — TSharedRef<FContextualAnimAssetEditorToolkit> NewEditor(new FContextualAnimAssetEditorToolkit());
33     Вызывает NewEditor->InitAssetEditor(Mode, EditWithinLevelEditor, Asset)
```

<a id="sym-212410"></a>

## FContextualAnimTypeActions::GetCategories

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimTypeActions.cpp, строка 38 · function

```
uint32 FContextualAnimTypeActions::GetCategories()
```

AST · строки 38–41

```
40 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-212411"></a>

## ShowMissingSceneActorComponentWarning

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 47 · function

```
void ShowMissingSceneActorComponentWarning(const FString & ClassName)
```

AST · строки 47–57

```
49 Объявляет — const FText WarningMsg = FText::Format( LOCTEXT("MissingSceneActorComponent", "The PreviewActorClass '{0}' does not contain a UContextualAnimSceneActorComponent. " "This component is required for the Contextual Animation editor to function correctly. " "The preview actor selection has been reverted."), FText::FromString(ClassName));
56 Вызывает FMessageDialog::Open(EAppMsgType::Ok, WarningMsg)
```

<a id="sym-212412"></a>

## HasForceRootLock

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 60 · function

```
bool HasForceRootLock(const UAnimSequenceBase * Animation,float Time)
```

AST · строки 60–77

```
62 Если (const UAnimMontage* Montage = Cast<UAnimMontage>(Animation))
64   Если (const FAnimSegment* Segment = Montage->SlotAnimTracks[0].AnimTrack.GetSegmentAtTime(Time))
66     Если (const UAnimSequence* AnimSequence = Cast<UAnimSequence>(Segment->GetAnimReference()))
68       Возвращает AnimSequence->bForceRootLock
72 Иначе
72   Если (const UAnimSequence* AnimSequence = Cast<UAnimSequence>(Animation))
74     Возвращает AnimSequence->bForceRootLock
76 Возвращает false
```

<a id="sym-212413"></a>

## FContextualAnimViewModel::FContextualAnimViewModel

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 79 · function

```
FContextualAnimViewModel::FContextualAnimViewModel()
```

AST · строки 79–84

```
80 Инициализирует — : SceneAsset(nullptr) , MovieSceneSequence(nullptr) , MovieScene(nullptr)
83 Пустое тело функции.
```

<a id="sym-212414"></a>

## FContextualAnimViewModel::~FContextualAnimViewModel

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 86 · function

```
FContextualAnimViewModel::~FContextualAnimViewModel()
```

Передаёт управление check с аргументами !bInitialized. Сам вызов записан как отдельная инструкция.

AST с фрагментами · строки 86–89

```
88 Вызывает check(!bInitialized)
```

<a id="sym-212415"></a>

## FContextualAnimViewModel::AddReferencedObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 91 · function

```
void FContextualAnimViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 91–96

```
93 Вызывает Collector.AddReferencedObject(SceneAsset)
94 Вызывает Collector.AddReferencedObject(MovieSceneSequence)
95 Вызывает Collector.AddReferencedObject(MovieScene)
```

<a id="sym-212416"></a>

## FContextualAnimViewModel::GetSequencer

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 98 · function

```
TSharedPtr<ISequencer> FContextualAnimViewModel::GetSequencer()
```

AST · строки 98–101

```
100 Возвращает Sequencer
```

<a id="sym-212417"></a>

## FContextualAnimViewModel::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 103 · function

```
void FContextualAnimViewModel::Initialize(UContextualAnimSceneAsset * InSceneAsset,const TSharedRef<FContextualAnimPreviewScene> & InPreviewScene)
```

AST · строки 103–117

```
105 Вызывает check(!bInitialized)
107 Записывает в SceneAsset значение InSceneAsset
108 Записывает в PreviewScenePtr значение InPreviewScene
110 Вызывает CreateSequencer()
112 Вызывает CreateDetailsView()
114 Вызывает SetDefaultMode()
116 Записывает в bInitialized значение true
```

<a id="sym-212418"></a>

## FContextualAnimViewModel::Shutdown

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 119 · function

```
void FContextualAnimViewModel::Shutdown()
```

AST с фрагментами · строки 119–133

```
121 Вызывает check(DetailsView.IsValid())
122 Вызывает DetailsView->UnregisterInstancedCustomPropertyLayout(UContextualAnimSceneAsset::StaticClass())
123 Вызывает DetailsView.Reset()
125 Вызывает check(Sequencer.IsValid())
126 Вызывает Sequencer->OnMovieSceneDataChanged().RemoveAll(this)
127 Вызывает Sequencer->OnGlobalTimeChanged().RemoveAll(this)
128 Вызывает Sequencer->OnPlayEvent().RemoveAll(this)
129 Вызывает Sequencer->OnStopEvent().RemoveAll(this)
130 Вызывает Sequencer.Reset()
132 Записывает в bInitialized значение false
```

<a id="sym-212419"></a>

## FContextualAnimViewModel::CanMakeEdits

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 135 · function

```
bool FContextualAnimViewModel::CanMakeEdits() const
```

Возвращает результат IsSimulateModeInactive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает IsSimulateModeInactive()
```

<a id="sym-212420"></a>

## FContextualAnimViewModel::CreateDetailsView

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 140 · function

```
void FContextualAnimViewModel::CreateDetailsView()
```

AST · строки 140–153

```
142 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
144 Объявляет — FDetailsViewArgs Args;
145 Записывает в Args.bHideSelectionTip значение true
147 Записывает в DetailsView значение PropertyModule.CreateDetailView(Args)
148 Вызывает DetailsView->SetObject(SceneAsset)
149 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FContextualAnimViewModel::OnFinishedChangingProperties)
150 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &FContextualAnimViewModel::CanMakeEdits))
151 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UContextualAnimSceneAsset::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FContextualAnimSceneAssetDetailCustom::MakeInstance, AsShared()))
```

<a id="sym-212421"></a>

## FContextualAnimViewModel::CreateSequencer

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 155 · function

```
void FContextualAnimViewModel::CreateSequencer()
```

AST · строки 155–187

```
157 Записывает в MovieSceneSequence значение NewObject<UContextualAnimMovieSceneSequence>(GetTransientPackage())
158 Вызывает MovieSceneSequence->Initialize(AsShared())
160 Записывает в MovieScene значение NewObject<UMovieScene>(MovieSceneSequence, FName("ContextualAnimMovieScene"), RF_Transactional)
161 Вызывает MovieScene->SetDisplayRate(FFrameRate(30, 1))
163 Объявляет — FSequencerViewParams ViewParams(TEXT("ContextualAnimSequenceSettings"));
165 Записывает в ViewParams.UniqueName значение "ContextualAnimSequenceEditor"
170 Объявляет — FSequencerInitParams SequencerInitParams;
172 Записывает в SequencerInitParams.ViewParams значение ViewParams
173 Записывает в SequencerInitParams.RootSequence значение MovieSceneSequence
174 Записывает в SequencerInitParams.bEditWithinLevelEditor значение false
175 Записывает в SequencerInitParams.ToolkitHost значение nullptr
176 Вызывает SequencerInitParams.PlaybackContext.Bind(this, &FContextualAnimViewModel::GetPlaybackContext)
179 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked< ISequencerModule >("Sequencer");
180 Записывает в Sequencer значение SequencerModule.CreateSequencer(SequencerInitParams)
181 Вызывает Sequencer->OnMovieSceneDataChanged().AddRaw(this, &FContextualAnimViewModel::SequencerDataChanged)
182 Вызывает Sequencer->OnGlobalTimeChanged().AddRaw(this, &FContextualAnimViewModel::SequencerTimeChanged)
183 Вызывает Sequencer->OnPlayEvent().AddRaw(this, &FContextualAnimViewModel::SequencerPlayEvent)
184 Вызывает Sequencer->OnStopEvent().AddRaw(this, &FContextualAnimViewModel::SequencerStopEvent)
185 Вызывает Sequencer->GetSelectionChangedSections().AddRaw(this, &FContextualAnimViewModel::OnSequencerSelectionChangedSections)
186 Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
```

<a id="sym-212422"></a>

## FContextualAnimViewModel::GetPlaybackTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 189 · function

```
float FContextualAnimViewModel::GetPlaybackTime() const
```

AST · строки 189–192

```
191 Возвращает Sequencer->GetGlobalTime().AsSeconds()
```

<a id="sym-212423"></a>

## FContextualAnimViewModel::SetActiveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 194 · function

```
void FContextualAnimViewModel::SetActiveSection(int32 SectionIdx)
```

AST · строки 194–201

```
196 Вызывает check(GetSceneAsset()->Sections.IsValidIndex(SectionIdx))
198 Записывает в ActiveSectionIdx значение SectionIdx
200 Вызывает SetDefaultMode()
```

<a id="sym-212424"></a>

## FContextualAnimViewModel::GetActiveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 203 · function

```
int32 FContextualAnimViewModel::GetActiveSection() const
```

AST · строки 203–206

```
205 Возвращает ActiveSectionIdx
```

<a id="sym-212425"></a>

## FContextualAnimViewModel::SetActiveAnimSetForSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 208 · function

```
void FContextualAnimViewModel::SetActiveAnimSetForSection(int32 SectionIdx,int32 AnimSetIdx)
```

AST · строки 208–217

```
210 Вызывает check(GetSceneAsset()->Sections.IsValidIndex(SectionIdx))
211 Вызывает check(GetSceneAsset()->Sections[SectionIdx].AnimSets.IsValidIndex(AnimSetIdx))
213 Объявляет — int32& ActiveSetIdx = ActiveAnimSetMap.FindOrAdd(SectionIdx);
214 Записывает в ActiveSetIdx значение AnimSetIdx
216 Вызывает SetDefaultMode()
```

<a id="sym-212426"></a>

## FContextualAnimViewModel::GetActiveAnimSetForSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 219 · function

```
int32 FContextualAnimViewModel::GetActiveAnimSetForSection(int32 SectionIdx) const
```

AST · строки 219–223

```
221 Объявляет — const int32* ActiveSetIdxPtr = ActiveAnimSetMap.Find(SectionIdx);
222 Возвращает ActiveSetIdxPtr ? *ActiveSetIdxPtr : INDEX_NONE
```

<a id="sym-212427"></a>

## FContextualAnimViewModel::GetDetailsSectionIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 225 · function

```
int32 FContextualAnimViewModel::GetDetailsSectionIdx() const
```

AST · строки 225–228

```
227 Возвращает SelectionInfo.SectionIdx != INDEX_NONE ? SelectionInfo.SectionIdx : GetActiveSection()
```

<a id="sym-212428"></a>

## FContextualAnimViewModel::GetDetailsAnimSetIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 230 · function

```
int32 FContextualAnimViewModel::GetDetailsAnimSetIdx() const
```

AST · строки 230–233

```
232 Возвращает SelectionInfo.AnimSetIdx != INDEX_NONE ? SelectionInfo.AnimSetIdx : GetActiveAnimSetForSection(GetDetailsSectionIdx())
```

<a id="sym-212429"></a>

## FContextualAnimViewModel::SpawnPreviewActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 235 · function

```
AActor * FContextualAnimViewModel::SpawnPreviewActor(const FContextualAnimTrack & AnimTrack)
```

AST · строки 235–450

```
237 Объявляет — AActor* PreviewActor = nullptr;
240 Объявляет — EContextualAnimActorPreviewType PreviewType = EContextualAnimActorPreviewType::None;
241 Объявляет — USkeletalMesh* PreviewSkeletalMesh = nullptr;
242 Объявляет — UStaticMesh* PreviewStaticMesh = nullptr;
243 Объявляет — UClass* PreviewActorClass = nullptr;
244 Объявляет — UClass* PreviewAnimInstanceClass = nullptr;
246 Объявляет — IContextualAnimOverrideInterface* OverrideInterface = SceneAsset->PreviewOverrideProvider ? Cast<IContextualAnimOverrideInterface>(SceneAsset->PreviewOverrideProvider->GetDefaultObject()) : nullptr;
247 Объявляет — bool bPreviewOveridden = false;
249 Перебор — for (FContextualAnimActorPreviewData PreviewData : GetSceneAsset()->OverridePreviewData)
252   Если (OverrideInterface && OverrideInterface->GetCASAnimActorPreviewDataOverrideForRole(AnimTrack.Role, PreviewData))
254     Записывает в bPreviewOveridden значение true
257   Если (PreviewData.Role == AnimTrack.Role)
259     Если (PreviewData.Type == EContextualAnimActorPreviewType::StaticMesh)
261       Если (UStaticMesh* StaticMesh = PreviewData.PreviewStaticMesh.LoadSynchronous())
263         Записывает в PreviewStaticMesh значение StaticMesh
264         Записывает в PreviewType значение PreviewData.Type
267     Иначе
267       Если (PreviewData.Type == EContextualAnimActorPreviewType::SkeletalMesh)
269         Если (USkeletalMesh* SkeletalMesh = PreviewData.PreviewSkeletalMesh.LoadSynchronous())
271           Записывает в PreviewSkeletalMesh значение SkeletalMesh
272           Записывает в PreviewType значение PreviewData.Type
275         Если (UClass* AnimInstanceClass = PreviewData.PreviewAnimInstance.LoadSynchronous())
277           Записывает в PreviewAnimInstanceClass значение AnimInstanceClass
280       Иначе
280         Если (PreviewData.Type == EContextualAnimActorPreviewType::Actor)
282           Если (UClass* ActorClass = PreviewData.PreviewActorClass.LoadSynchronous())
284             Записывает в PreviewActorClass значение ActorClass
285             Записывает в PreviewType значение PreviewData.Type
288     Выходит из ближайшего цикла или switch — break;
293 Если (PreviewType == EContextualAnimActorPreviewType::None && AnimTrack.Animation && AnimTrack.Animation->GetSkeleton())
295   Записывает в PreviewSkeletalMesh значение AnimTrack.Animation->GetSkeleton()->GetPreviewMesh(true)
297   Если (PreviewSkeletalMesh)
299     Записывает в PreviewType значение EContextualAnimActorPreviewType::SkeletalMesh
303 Объявляет — const FTransform SpawnTransform = AnimTrack.GetRootTransformAtTime(0.f);
305 Объявляет — FActorSpawnParameters Params;
306 Записывает в Params.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButAlwaysSpawn
308 Если (PreviewType != EContextualAnimActorPreviewType::None)
310   Объявляет — const FContextualAnimRoleDefinition* RoleDef = GetSceneAsset()->RolesAsset ? GetSceneAsset()->RolesAsset->FindRoleDefinitionByName(AnimTrack.Role) : nullptr;
311   Объявляет — const bool bIsCharacter = (RoleDef && RoleDef->bIsCharacter);
313   Если (bIsCharacter && !bPreviewOveridden)
315     Объявляет — ACharacter* PreviewCharacter = GetWorld()->SpawnActor<ACharacter>(ACharacter::StaticClass(), SpawnTransform, Params);
316     Вызывает PreviewCharacter->SetFlags(RF_Transient)
318     Вызывает PreviewCharacter->GetCapsuleComponent()->SetCapsuleSize(RoleDef->PreviewCapsuleRadius, RoleDef->PreviewCapsuleHalfHeight)
320     Объявляет — USkeletalMeshComponent* SkelMeshComp = PreviewCharacter->GetMesh();
321     Вызывает SkelMeshComp->SetRelativeTransform(RoleDef->MeshToComponent)
322     Вызывает SkelMeshComp->SetSkeletalMesh(PreviewSkeletalMesh)
323     Вызывает SkelMeshComp->SetAnimationMode(EAnimationMode::AnimationBlueprint)
325     Если (PreviewAnimInstanceClass)
327       Вызывает SkelMeshComp->SetAnimInstanceClass(PreviewAnimInstanceClass)
329     Иначе
331       Вызывает SkelMeshComp->SetAnimInstanceClass(UAnimPreviewInstance::StaticClass())
333       Если (UAnimPreviewInstance* AnimInstance = Cast<UAnimPreviewInstance>(SkelMeshComp->GetAnimInstance()))
335         Вызывает AnimInstance->SetAnimationAsset(AnimTrack.Animation, false, 0.f)
336         Вызывает AnimInstance->PlayAnim(false, 0.f)
340     Вызывает PreviewCharacter->CacheInitialMeshOffset(SkelMeshComp->GetRelativeLocation(), SkelMeshComp->GetRelativeRotation())
342     Если (UCharacterMovementComponent* CharacterMovementComp = PreviewCharacter->GetCharacterMovement())
344       Записывает в CharacterMovementComp->bOrientRotationToMovement значение true
345       Записывает в CharacterMovementComp->bUseControllerDesiredRotation значение false
346       Записывает в CharacterMovementComp->RotationRate значение FRotator(0.f, 540.0, 0.f)
347       Записывает в CharacterMovementComp->bRunPhysicsWithNoController значение true
348       Вызывает CharacterMovementComp->SetMovementMode(AnimTrack.MovementMode)
351     Объявляет — UMotionWarpingComponent* MotionWarpingComp = NewObject<UMotionWarpingComponent>(PreviewCharacter);
352     Вызывает MotionWarpingComp->RegisterComponentWithWorld(GetWorld())
353     Вызывает MotionWarpingComp->InitializeComponent()
355     Объявляет — UContextualAnimSceneActorComponent* SceneActorComp = NewObject<UContextualAnimSceneActorComponent>(PreviewCharacter);
356     Вызывает SceneActorComp->RegisterComponentWithWorld(GetWorld())
357     Вызывает SceneActorComp->InitializeComponent()
359     Записывает в PreviewActor значение PreviewCharacter
361   Иначе
363     Если (PreviewActorClass)
365       Записывает в PreviewActor значение GetWorld()->SpawnActor<AActor>(PreviewActorClass, SpawnTransform, Params)
366       Вызывает PreviewActor->SetFlags(RF_Transient)
369       Если (OverrideInterface)
371         Вызывает OverrideInterface->OnCASPreviewActorSpawned(AnimTrack.Role, PreviewActor)
374       Если (PreviewActor->GetClass()->ImplementsInterface(UContextualAnimActorInterface::StaticClass()))
376         Вызывает IContextualAnimActorInterface::Execute_RefreshEditorPreview(PreviewActor)
381       Если (!PreviewActor->FindComponentByClass<UContextualAnimSceneActorComponent>())
383         Вызывает ShowMissingSceneActorComponentWarning(PreviewActorClass->GetName())
385         Вызывает PreviewActor->Destroy()
386         Записывает в PreviewActor значение nullptr
389         Перебор — for (FContextualAnimActorPreviewData& Data : GetSceneAsset()->OverridePreviewData)
391           Если (Data.Role == AnimTrack.Role && Data.Type == EContextualAnimActorPreviewType::Actor)
393             Вызывает Data.PreviewActorClass.Reset()
394             Выходит из ближайшего цикла или switch — break;
397         Вызывает GetSceneAsset()->MarkPackageDirty()
400     Иначе
402       Записывает в PreviewActor значение GetWorld()->SpawnActor<AActor>(AActor::StaticClass(), SpawnTransform, Params)
403       Вызывает PreviewActor->SetFlags(RF_Transient)
405       Если (PreviewSkeletalMesh)
407         Объявляет — UDebugSkelMeshComponent* SkelMeshComp = NewObject<UDebugSkelMeshComponent>(PreviewActor);
408         Вызывает SkelMeshComp->SetSkeletalMesh(PreviewSkeletalMesh)
409         Вызывает SkelMeshComp->SetAnimationMode(EAnimationMode::AnimationBlueprint)
411         Если (PreviewAnimInstanceClass)
413           Вызывает SkelMeshComp->SetAnimInstanceClass(PreviewAnimInstanceClass)
415         Иначе
417           Вызывает SkelMeshComp->SetAnimInstanceClass(UAnimPreviewInstance::StaticClass())
419           Если (UAnimPreviewInstance* AnimInstance = Cast<UAnimPreviewInstance>(SkelMeshComp->GetAnimInstance()))
421             Вызывает AnimInstance->SetAnimationAsset(AnimTrack.Animation, false, 0.f)
422             Вызывает AnimInstance->PlayAnim(false, 0.f)
426         Вызывает SkelMeshComp->RegisterComponentWithWorld(GetWorld())
427         Вызывает PreviewActor->SetRootComponent(SkelMeshComp)
429       Иначе
429         Если (PreviewStaticMesh)
431           Объявляет — UStaticMeshComponent* StaticMeshComp = NewObject<UStaticMeshComponent>(PreviewActor);
432           Вызывает StaticMeshComp->SetStaticMesh(PreviewStaticMesh)
433           Вызывает StaticMeshComp->RegisterComponentWithWorld(GetWorld())
434           Вызывает PreviewActor->SetRootComponent(StaticMeshComp)
437       Объявляет — UContextualAnimSceneActorComponent* SceneActorComp = NewObject<UContextualAnimSceneActorComponent>(PreviewActor);
438       Вызывает SceneActorComp->RegisterComponentWithWorld(GetWorld())
439       Вызывает SceneActorComp->InitializeComponent()
443   Если (PreviewActor)
445     Вызывает PreviewActor->Tags.Add(PreviewActorTag)
449 Возвращает PreviewActor
```

<a id="sym-212430"></a>

## FContextualAnimViewModel::ResetTimeline

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 452 · function

```
void FContextualAnimViewModel::ResetTimeline()
```

AST · строки 452–461

```
454 Цикл — for (int32 TrackIdx = MovieScene->GetTracks().Num() - 1; TrackIdx >= 0; TrackIdx--)
456   Объявляет — UMovieSceneTrack& Track = *MovieScene->GetTracks()[TrackIdx];
457   Вызывает MovieScene->RemoveTrack(Track)
460 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-212431"></a>

## FContextualAnimViewModel::SetDefaultMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 463 · function

```
void FContextualAnimViewModel::SetDefaultMode()
```

AST · строки 463–609

```
465 Вызывает ClearSelection()
467 Если (EditingAnimation.IsValid())
469   Вызывает EditingAnimation->UnregisterOnNotifyChanged(this)
470   Вызывает EditingAnimation.Reset()
473 Записывает в TimelineMode значение ETimelineMode::Default
475 Вызывает ResetTimeline()
478 Объявляет — auto CreateMovieSceneTracksForRoles = [this]() { const TArray<FName> Roles = SceneAsset->GetRoles(); for (FName Role : Roles) { UContextualAnimMovieSceneTrack* MovieSceneAnimTrack = MovieSceneSequence->GetMovieScene()->AddTrack<UContextualAnimMovieSceneTrack>(); check(MovieSceneAnimTrack); MovieSceneAnimTrack->Initialize(Role); } };
490 Объявляет — TArray<FName, TInlineAllocator<5>> MissingRoles;
492 Объявляет — auto CreateMovieSceneSectionsForAnimSets = [this, &MissingRoles](const FContextualAnimSceneSection& Section, int32 SectionIdx, float StartTime, float FallbackDuration, int32 ActiveAnimSetIdx, int32 SegmentIdx = INDEX_NONE) { const FFrameRate TickResolution = MovieSceneSequence->GetMovieScene()->GetTickResolution(); for (int32 AnimSetIdx = 0; AnimSetIdx < Section.GetNumAnimSets(); AnimSetIdx++) { const FContextualAnimSet* AnimSet = Section.GetAnimSet(AnimSetIdx); check(AnimSet); for (int32 AnimTrackIdx = 0; AnimTrackIdx < AnimSet->Tracks.Num(); AnimTrackIdx++) { const FContextualAnimTrack& AnimTrack = AnimSet->Tracks[AnimTrackIdx]; // If the roles asset was edited, we may have tracks for roles that no longer exist in the roles asset. // Collect those and warn the user UContextualAnimMovieSceneTrack* MovieSceneTrack = FindTrackByRole(AnimTrack.Role); if (MovieSceneTrack == nullptr) { MissingRoles.AddUnique(AnimTrack.Role); continue; } UContextualAnimMovieSceneSection* NewSection = NewObject<UContextualAnimMovieSceneSection>(MovieSceneTrack, UContextualAnimMovieSceneSection::StaticClass(), NAME_None, RF_Transactional); check(NewSection); if (AnimTrack.Animation) { const float AnimLength = FMath::Min(AnimTrack.Animation->GetPlayLength(), FallbackDuration); const FFrameNumber StartFrame = (StartTime * TickResolution).RoundToFrame(); const FFrameNumber EndFrame = ((StartTime + AnimLength) * TickResolution).RoundToFrame(); NewSection->SetRange(TRange<FFrameNumber>::Inclusive(StartFrame, EndFrame)); NewSection->SetRowIndex(AnimSetIdx); NewSection->SetIsActive(AnimSetIdx == ActiveAnimSetIdx); } else { const FFrameNumber StartFrame = (StartTime * TickResolution).RoundToFrame(); const FFrameNumber EndFrame = ((StartTime + FallbackDuration) * TickResolution).RoundToFrame(); NewSection->SetRange(TRange<FFrameNumber>::Inclusive(StartFrame, EndFrame)); NewSection->SetRowIndex(AnimSetIdx); NewSection->SetIsActive(false); } NewSection->Initialize(SectionIdx, AnimSetIdx, AnimTrackIdx, SegmentIdx); MovieSceneTrack->AddSection(*NewSection); MovieSceneTrack->SetTrackRowDisplayName(FText::FromString(FString::Printf(TEXT("%d"), AnimSetIdx)), AnimSetIdx); } } };
543 Вызывает CreateMovieSceneTracksForRoles()
547 Объявляет — const bool bHasMultiSectionTimeline = TryBuildMultiSectionPreviewTimelineData();
548 Если (bHasMultiSectionTimeline)
550   Записывает в ActiveSectionIdx значение ComputedTimeline[0].SectionIdx
552   Цикл — for (int32 SegIdx = 0; SegIdx < ComputedTimeline.Num(); SegIdx++)
554     Объявляет — const FPreviewTimelineSegment& Segment = ComputedTimeline[SegIdx];
555     Объявляет — const FContextualAnimSceneSection& Section = SceneAsset->Sections[Segment.SectionIdx];
556     Вызывает CreateMovieSceneSectionsForAnimSets(Section, Segment.SectionIdx, Segment.GlobalStartTime, Segment.Duration, Segment.AnimSetIdx, SegIdx)
560 Иначе
560   Если (SceneAsset->Sections.IsValidIndex(ActiveSectionIdx))
562     Объявляет — const FContextualAnimSceneSection& ContextualAnimSection = SceneAsset->Sections[ActiveSectionIdx];
565     Объявляет — float FallbackDuration = 0.f;
566     Цикл — for (int32 AnimSetIdx = 0; AnimSetIdx < ContextualAnimSection.GetNumAnimSets(); AnimSetIdx++)
568       Если (const FContextualAnimSet* AnimSet = ContextualAnimSection.GetAnimSet(AnimSetIdx))
570         Перебор — for (const FContextualAnimTrack& AnimTrack : AnimSet->Tracks)
572           Если (AnimTrack.Animation)
574             Записывает в FallbackDuration значение FMath::Max(FallbackDuration, AnimTrack.Animation->GetPlayLength())
579     Записывает в FallbackDuration значение FMath::Max(1.f, FallbackDuration)
581     Объявляет — const int32 ActiveAnimSetIdx = ActiveAnimSetMap.FindOrAdd(ActiveSectionIdx);
582     Вызывает CreateMovieSceneSectionsForAnimSets(ContextualAnimSection, ActiveSectionIdx, 0.f, FallbackDuration, ActiveAnimSetIdx)
585 Если (MissingRoles.Num() > 0)
587   Объявляет — FString RoleList;
588   Перебор — for (const FName& Role : MissingRoles)
590     Если (!RoleList.IsEmpty())
592       Обновляет RoleList операцией += с TEXT(", ")
594     Обновляет RoleList операцией += с Role.ToString()
597   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT("MissingRolesWarning", "Scene Asset '{0}' has tracks for roles that no longer exist in Role Asset '{1}':\n\n{2}\n\n" "These tracks will be skipped. Use 'Update Roles' in the Details panel to clean up stale roles."), FText::FromString(GetNameSafe(SceneAsset)), FText::FromString(GetNameSafe(SceneAsset->GetRolesAsset())), FText::FromString(RoleList)))
606 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
608 Вызывает RefreshPreviewScene()
```

<a id="sym-212432"></a>

## FContextualAnimViewModel::SetDefaultMode::__anon946f68880102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 479 · function

```
FContextualAnimViewModel::SetDefaultMode::__anon946f68880102()
```

Лямбда AST · строки 479–487

```
478 Захват лямбды — [this]
480 Объявляет — const TArray<FName> Roles = SceneAsset->GetRoles();
481 Перебор — for (FName Role : Roles)
483   Объявляет — UContextualAnimMovieSceneTrack* MovieSceneAnimTrack = MovieSceneSequence->GetMovieScene()->AddTrack<UContextualAnimMovieSceneTrack>();
484   Вызывает check(MovieSceneAnimTrack)
485   Вызывает MovieSceneAnimTrack->Initialize(Role)
```

<a id="sym-212433"></a>

## FContextualAnimViewModel::SetDefaultMode::__anon946f68880202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 493 · function

```
FContextualAnimViewModel::SetDefaultMode::__anon946f68880202(const FContextualAnimSceneSection& Section, int32 SectionIdx, float StartTime, float FallbackDuration, int32 ActiveAnimSetIdx, int32 SegmentIdx = INDEX_NONE)
```

Лямбда AST · строки 493–541

```
492 Захват лямбды — [this, &MissingRoles]
494 Объявляет — const FFrameRate TickResolution = MovieSceneSequence->GetMovieScene()->GetTickResolution();
496 Цикл — for (int32 AnimSetIdx = 0; AnimSetIdx < Section.GetNumAnimSets(); AnimSetIdx++)
498   Объявляет — const FContextualAnimSet* AnimSet = Section.GetAnimSet(AnimSetIdx);
499   Вызывает check(AnimSet)
501   Цикл — for (int32 AnimTrackIdx = 0; AnimTrackIdx < AnimSet->Tracks.Num(); AnimTrackIdx++)
503     Объявляет — const FContextualAnimTrack& AnimTrack = AnimSet->Tracks[AnimTrackIdx];
507     Объявляет — UContextualAnimMovieSceneTrack* MovieSceneTrack = FindTrackByRole(AnimTrack.Role);
508     Если (MovieSceneTrack == nullptr)
510       Вызывает MissingRoles.AddUnique(AnimTrack.Role)
511       Переходит к следующей итерации — continue;
514     Объявляет — UContextualAnimMovieSceneSection* NewSection = NewObject<UContextualAnimMovieSceneSection>(MovieSceneTrack, UContextualAnimMovieSceneSection::StaticClass(), NAME_None, RF_Transactional);
515     Вызывает check(NewSection)
517     Если (AnimTrack.Animation)
519       Объявляет — const float AnimLength = FMath::Min(AnimTrack.Animation->GetPlayLength(), FallbackDuration);
520       Объявляет — const FFrameNumber StartFrame = (StartTime * TickResolution).RoundToFrame();
521       Объявляет — const FFrameNumber EndFrame = ((StartTime + AnimLength) * TickResolution).RoundToFrame();
522       Вызывает NewSection->SetRange(TRange<FFrameNumber>::Inclusive(StartFrame, EndFrame))
523       Вызывает NewSection->SetRowIndex(AnimSetIdx)
524       Вызывает NewSection->SetIsActive(AnimSetIdx == ActiveAnimSetIdx)
526     Иначе
528       Объявляет — const FFrameNumber StartFrame = (StartTime * TickResolution).RoundToFrame();
529       Объявляет — const FFrameNumber EndFrame = ((StartTime + FallbackDuration) * TickResolution).RoundToFrame();
530       Вызывает NewSection->SetRange(TRange<FFrameNumber>::Inclusive(StartFrame, EndFrame))
531       Вызывает NewSection->SetRowIndex(AnimSetIdx)
532       Вызывает NewSection->SetIsActive(false)
535     Вызывает NewSection->Initialize(SectionIdx, AnimSetIdx, AnimTrackIdx, SegmentIdx)
537     Вызывает MovieSceneTrack->AddSection(*NewSection)
538     Вызывает MovieSceneTrack->SetTrackRowDisplayName(FText::FromString(FString::Printf(TEXT("%d"), AnimSetIdx)), AnimSetIdx)
```

<a id="sym-212434"></a>

## FContextualAnimViewModel::SetNotifiesMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 611 · function

```
void FContextualAnimViewModel::SetNotifiesMode(const FContextualAnimTrack & AnimTrack)
```

AST · строки 611–659

```
613 Вызывает ResetTimeline()
615 Записывает в TimelineMode значение ETimelineMode::Notifies
617 Если (EditingAnimation.IsValid())
619   Вызывает EditingAnimation->UnregisterOnNotifyChanged(this)
622 Записывает в EditingAnimation значение AnimTrack.Animation
626 Объявляет — UContextualAnimMovieSceneTrack* MovieSceneAnimTrack = MovieSceneSequence->GetMovieScene()->AddTrack<UContextualAnimMovieSceneTrack>();
627 Вызывает check(MovieSceneAnimTrack)
629 Вызывает MovieSceneAnimTrack->SetDisplayName(FText::FromString(GetNameSafe(EditingAnimation.Get())))
631 Объявляет — UContextualAnimMovieSceneSection* NewSection = NewObject<UContextualAnimMovieSceneSection>(MovieSceneAnimTrack, UContextualAnimMovieSceneSection::StaticClass(), NAME_None, RF_Transactional);
632 Вызывает check(NewSection)
634 Вызывает NewSection->Initialize(AnimTrack.SectionIdx, AnimTrack.AnimSetIdx, AnimTrack.AnimTrackIdx)
636 Объявляет — FFrameRate TickResolution = MovieSceneSequence->GetMovieScene()->GetTickResolution();
637 Объявляет — FFrameNumber StartFrame(0);
638 Объявляет — FFrameNumber EndFrame = (EditingAnimation->GetPlayLength() * TickResolution).RoundToFrame();
639 Вызывает NewSection->SetRange(TRange<FFrameNumber>::Exclusive(StartFrame, EndFrame))
641 Вызывает MovieSceneAnimTrack->AddSection(*NewSection)
646 Перебор — for (const FAnimNotifyTrack& NotifyTrack : EditingAnimation->AnimNotifyTracks)
648   Объявляет — UContextualAnimMovieSceneNotifyTrack* Track = MovieSceneSequence->GetMovieScene()->AddTrack<UContextualAnimMovieSceneNotifyTrack>();
649   Вызывает check(Track)
651   Вызывает Track->Initialize(*EditingAnimation, NotifyTrack)
655 Вызывает AnimTrack.Animation->RegisterOnNotifyChanged(UAnimSequenceBase::FOnNotifyChanged::CreateSP(this, &FContextualAnimViewModel::OnAnimNotifyChanged, EditingAnimation.Get()))
658 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-212435"></a>

## FContextualAnimViewModel::RefreshPreviewScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 661 · function

```
void FContextualAnimViewModel::RefreshPreviewScene()
```

AST · строки 661–722

```
663 Вызывает SceneBindings.Reset()
667 Цикл — for (TActorIterator<AActor> It(GetWorld()); It; ++It)
669   Объявляет — AActor* Actor = *It;
670   Если (Actor && Actor->ActorHasTag(PreviewActorTag))
672     Вызывает Actor->Destroy()
676 Если (!SceneAsset->HasValidData())
678   Завершает вызов без значения
681 Если (!SceneAsset->Sections.IsValidIndex(ActiveSectionIdx))
683   Завершает вызов без значения
686 Объявляет — const FContextualAnimSceneSection& ContextualAnimSection = SceneAsset->Sections[ActiveSectionIdx];
687 Объявляет — const int32 ActiveAnimSetIdx = ActiveAnimSetMap.FindOrAdd(ActiveSectionIdx);
688 Если (!ContextualAnimSection.AnimSets.IsValidIndex(ActiveAnimSetIdx))
690   Завершает вызов без значения
693 Записывает в SceneBindings значение FContextualAnimSceneBindings(*SceneAsset)
695 Объявляет — const FContextualAnimSet& AnimSet = ContextualAnimSection.AnimSets[ActiveAnimSetIdx];
696 Перебор — for (const FContextualAnimTrack& AnimTrack : AnimSet.Tracks)
698   Если (AActor* PreviewActor = SpawnPreviewActor(AnimTrack))
700     Вызывает SceneBindings.BindActorToRole(*PreviewActor, AnimTrack.Role, ActiveSectionIdx, ActiveAnimSetIdx)
704 Если (SceneAsset->PreviewOverrideProvider)
706   Вызывает SceneBindings.SetOverrideProvider(TScriptInterface<IContextualAnimOverrideInterface>(SceneAsset->PreviewOverrideProvider->GetDefaultObject()))
710 Объявляет — const FContextualAnimSceneBinding* Leader = SceneBindings.GetSyncLeader();
711 Если (Leader && Leader->GetSceneActorComponent()->StartContextualAnimScene(SceneBindings, {}))
713   Перебор — for (const FContextualAnimSceneBinding& Binding : SceneBindings)
715     Если (FAnimMontageInstance* MontageInstance = Binding.GetAnimMontageInstance())
717       Вызывает MontageInstance->Pause()
718       Записывает в MontageInstance->bEnableAutoBlendOut значение false
```

<a id="sym-212436"></a>

## FContextualAnimViewModel::AddNewAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 724 · function

```
void FContextualAnimViewModel::AddNewAnimSet(const FContextualAnimNewAnimSetParams & Params)
```

AST · строки 724–786

```
726 Объявляет — FContextualAnimSet AnimSet;
727 Перебор — for (const FContextualAnimNewAnimSetData& Data : Params.Data)
729   Объявляет — FContextualAnimTrack AnimTrack;
730   Записывает в AnimTrack.Role значение Data.RoleName
731   Записывает в AnimTrack.Animation значение Data.Animation
732   Записывает в AnimTrack.MovementMode значение Data.MovementMode
733   Записывает в AnimTrack.CustomMovementMode значение Data.CustomMovementMode
734   Записывает в AnimTrack.bOptional значение Data.bOptional
735   Вызывает AnimSet.Tracks.Add(AnimTrack)
736   Записывает в AnimSet.RandomWeight значение Params.RandomWeight
739   Если (Data.Animation && AnimTrack.Animation->GetSkeleton())
741     Объявляет — const FName Role = Data.RoleName;
742     Если (!SceneAsset->OverridePreviewData.ContainsByPredicate([Role](const FContextualAnimActorPreviewData& Item) { return Item.Role == Role; }))
744       Если (USkeletalMesh* SkelMesh = AnimTrack.Animation->GetSkeleton()->GetPreviewMesh(true))
746         Объявляет — FContextualAnimActorPreviewData NewPreviewData;
747         Записывает в NewPreviewData.Role значение Role
748         Записывает в NewPreviewData.Type значение EContextualAnimActorPreviewType::SkeletalMesh
749         Записывает в NewPreviewData.PreviewSkeletalMesh значение SkelMesh
750         Вызывает SceneAsset->OverridePreviewData.Add(NewPreviewData)
756 Объявляет — int32 SectionIdx = INDEX_NONE;
757 Объявляет — int32 AnimSetIdx = INDEX_NONE;
758 Цикл — for(int32 Idx = 0; Idx < SceneAsset->Sections.Num(); Idx++)
760   Объявляет — FContextualAnimSceneSection& Section = SceneAsset->Sections[Idx];
761   Если (Section.Name == Params.SectionName)
763     Записывает в AnimSetIdx значение Section.AnimSets.Add(AnimSet)
764     Записывает в SectionIdx значение Idx
765     Выходит из ближайшего цикла или switch — break;
769 Если (SectionIdx == INDEX_NONE)
771   Объявляет — FContextualAnimSceneSection NewSection;
772   Записывает в NewSection.Name значение Params.SectionName
773   Записывает в AnimSetIdx значение NewSection.AnimSets.Add(AnimSet)
774   Записывает в SectionIdx значение SceneAsset->Sections.Add(NewSection)
777 Вызывает check(SectionIdx != INDEX_NONE)
778 Вызывает check(AnimSetIdx != INDEX_NONE)
780 Вызывает SceneAsset->PrecomputeData()
782 Вызывает SceneAsset->MarkPackageDirty()
785 Вызывает SetActiveAnimSetForSection(SectionIdx, AnimSetIdx)
```

<a id="sym-212437"></a>

## FContextualAnimViewModel::AddNewAnimSet::__anon946f68880302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 742 · function

```
FContextualAnimViewModel::AddNewAnimSet::__anon946f68880302(const FContextualAnimActorPreviewData& Item)
```

Лямбда AST · строки 742–742

```
742 Захват лямбды — [Role]
742 Возвращает Item.Role == Role
```

<a id="sym-212438"></a>

## FContextualAnimViewModel::RemoveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 788 · function

```
void FContextualAnimViewModel::RemoveSection(int32 SectionIdx)
```

AST · строки 788–808

```
790 Вызывает check(SceneAsset->Sections.IsValidIndex(SectionIdx))
792 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSection", "Remove Section"));
793 Вызывает SceneAsset->Modify()
795 Вызывает SceneAsset->Sections.RemoveAt(SectionIdx)
797 Если (SceneAsset->GetNumSections() > 0)
799   Вызывает SetActiveAnimSetForSection(0, 0)
801 Иначе
803   Записывает в ActiveSectionIdx значение INDEX_NONE
804   Вызывает ActiveAnimSetMap.Reset()
807 Вызывает SetDefaultMode()
```

<a id="sym-212439"></a>

## FContextualAnimViewModel::RemoveAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 810 · function

```
void FContextualAnimViewModel::RemoveAnimSet(int32 SectionIdx,int32 AnimSetIdx)
```

AST · строки 810–831

```
812 Вызывает check(SceneAsset->Sections.IsValidIndex(SectionIdx))
813 Вызывает check(SceneAsset->Sections[SectionIdx].AnimSets.IsValidIndex(AnimSetIdx))
815 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveAnimSet", "Remove Anim Set"));
816 Вызывает SceneAsset->Modify()
818 Вызывает SceneAsset->Sections[SectionIdx].AnimSets.RemoveAt(AnimSetIdx)
821 Если (SceneAsset->Sections[SectionIdx].GetNumAnimSets() > 0)
823   Вызывает SetActiveAnimSetForSection(SectionIdx, 0)
825   Вызывает SetDefaultMode()
827 Иначе
829   Вызывает RemoveSection(SectionIdx)
```

<a id="sym-212440"></a>

## FContextualAnimViewModel::AddNewIKTarget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 833 · function

```
void FContextualAnimViewModel::AddNewIKTarget(const UContextualAnimNewIKTargetParams & Params)
```

AST · строки 833–861

```
835 Вызывает check(SceneAsset->Sections.IsValidIndex(Params.SectionIdx))
838 Объявляет — FContextualAnimIKTargetDefinition IKTargetDef;
839 Записывает в IKTargetDef.GoalName значение Params.GoalName
840 Записывает в IKTargetDef.BoneName значение Params.SourceBone.BoneName
841 Записывает в IKTargetDef.Provider значение Params.Provider
842 Записывает в IKTargetDef.TargetRoleName значение Params.TargetRole
843 Записывает в IKTargetDef.TargetBoneName значение Params.TargetBone.BoneName
845 Объявляет — FName Role = Params.SourceRole;
846 Если (FContextualAnimIKTargetDefContainer* ContainerPtr = SceneAsset->IKTargetParams.IKTargetDefsForEachRole.FindByPredicate([Role](const FContextualAnimIKTargetDefContainer& Item) { return Item.Role == Role; }))
848   Вызывает ContainerPtr->IKTargetDefs.AddUnique(IKTargetDef)
850 Иначе
852   Объявляет — FContextualAnimIKTargetDefContainer Container;
853   Записывает в Container.Role значение Role
854   Вызывает Container.IKTargetDefs.Add(IKTargetDef)
855   Вызывает SceneAsset->IKTargetParams.IKTargetDefsForEachRole.Add(Container)
858 Вызывает SceneAsset->PrecomputeData()
860 Вызывает SceneAsset->MarkPackageDirty()
```

<a id="sym-212441"></a>

## FContextualAnimViewModel::AddNewIKTarget::__anon946f68880402

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 846 · function

```
FContextualAnimViewModel::AddNewIKTarget::__anon946f68880402(const FContextualAnimIKTargetDefContainer& Item)
```

Лямбда AST · строки 846–846

```
846 Захват лямбды — [Role]
846 Возвращает Item.Role == Role
```

<a id="sym-212442"></a>

## FContextualAnimViewModel::StartSimulateMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 863 · function

```
void FContextualAnimViewModel::StartSimulateMode()
```

AST · строки 863–880

```
865 Вызывает Sequencer->Pause()
866 Вызывает Sequencer->SetGlobalTime(0)
868 Вызывает MovieScene->SetReadOnly(true)
870 Записывает в SimulateModeState значение ESimulateModeState::Paused
873 Перебор — for (const FContextualAnimSceneBinding& Binding : SceneBindings)
875   Если (UAnimInstance* AnimInstance = Binding.GetAnimInstance())
877     Вызывает AnimInstance->StopAllMontages(0)
```

<a id="sym-212443"></a>

## FContextualAnimViewModel::StopSimulateMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 882 · function

```
void FContextualAnimViewModel::StopSimulateMode()
```

AST · строки 882–907

```
884 Записывает в SimulateModeState значение ESimulateModeState::Inactive
885 Записывает в CurrentSegmentIdx значение INDEX_NONE
887 Вызывает Sequencer->Pause()
888 Вызывает Sequencer->SetGlobalTime(0)
890 Вызывает MovieScene->SetReadOnly(false)
892 Перебор — for (auto& Binding : SceneBindings)
894   Если (UMotionWarpingComponent* MotionWarpComp = Binding.GetActor()->FindComponentByClass<UMotionWarpingComponent>())
896     Объявляет — const FContextualAnimSceneSection* Section = SceneAsset->GetSection(Binding.GetSectionIdx());
897     Вызывает check(Section)
899     Перебор — for (const FContextualAnimWarpPointDefinition& WarpPointDef : Section->GetWarpPointDefinitions())
901       Вызывает MotionWarpComp->RemoveWarpTarget(WarpPointDef.WarpTargetName)
906 Вызывает SetDefaultMode()
```

<a id="sym-212444"></a>

## FContextualAnimViewModel::ToggleSimulateMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 909 · function

```
void FContextualAnimViewModel::ToggleSimulateMode()
```

AST · строки 909–921

```
911 Если (SimulateModeState == ESimulateModeState::Inactive)
913   Вызывает StartSimulateMode()
915 Иначе
917   Вызывает StopSimulateMode()
920 Вызывает ClearSelection()
```

<a id="sym-212445"></a>

## FContextualAnimViewModel::StartSimulation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 923 · function

```
void FContextualAnimViewModel::StartSimulation()
```

AST · строки 923–960

```
926 Объявляет — const int32 StartSectionIdx = HasMultiSectionPreviewTimelineData() ? ComputedTimeline[0].SectionIdx : ActiveSectionIdx;
928 Объявляет — TMap<FName, FContextualAnimSceneBindingContext> RoleToActorMap;
929 Перебор — for (const FContextualAnimSceneBinding& Binding : SceneBindings)
931   Вызывает RoleToActorMap.Add(SceneBindings.GetRoleFromBinding(Binding), Binding.GetContext())
934 Объявляет — bool bStarted = false;
935 Если (FContextualAnimSceneBindings::TryCreateBindings(*GetSceneAsset(), StartSectionIdx, RoleToActorMap, SceneBindings))
937   Объявляет — const FContextualAnimSceneBinding* Leader = SceneBindings.GetSyncLeader();
938   Если (Leader && Leader->GetSceneActorComponent()->StartContextualAnimScene(SceneBindings, {}))
940     Записывает в SimulateModeState значение ESimulateModeState::Playing
941     Записывает в bStarted значение true
943     Если (HasMultiSectionPreviewTimelineData())
945       Записывает в CurrentSegmentIdx значение 0
952 Если (!bStarted)
954   Вызывает StopSimulateMode()
956   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ContextualAnimSceneStartFailed", "Contextual Anim Scene failed to start. Check the Output Log with 'LogContextualAnim' set to All for more details."))
```

<a id="sym-212446"></a>

## FContextualAnimViewModel::TickSimulateMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 962 · function

```
void FContextualAnimViewModel::TickSimulateMode(float DeltaTime)
```

AST · строки 962–1027

```
964 Если (SimulateModeState != ESimulateModeState::Playing || !HasMultiSectionPreviewTimelineData())
966   Завершает вызов без значения
969 Если (!ComputedTimeline.IsValidIndex(CurrentSegmentIdx))
971   Завершает вызов без значения
974 Объявляет — const FContextualAnimSceneBinding* Leader = SceneBindings.GetSyncLeader();
975 Если (!Leader)
977   Завершает вызов без значения
980 Объявляет — FAnimMontageInstance* MontageInstance = Leader->GetAnimMontageInstance();
981 Если (!MontageInstance || !MontageInstance->Montage)
984   Вызывает StopSimulateMode()
985   Завершает вызов без значения
988 Объявляет — const float Position = MontageInstance->GetPosition();
989 Объявляет — const float Length = MontageInstance->Montage->GetPlayLength();
990 Объявляет — const float BlendOutTime = MontageInstance->Montage->BlendOut.GetBlendTime();
993 Объявляет — const float TransitionPoint = Length - BlendOutTime;
995 Если (Position >= TransitionPoint - KINDA_SMALL_NUMBER)
997   Объявляет — const int32 NextSegmentIdx = CurrentSegmentIdx + 1;
998   Если (NextSegmentIdx < ComputedTimeline.Num())
1000     Объявляет — const FPreviewTimelineSegment& NextSegment = ComputedTimeline[NextSegmentIdx];
1001     Объявляет — const FContextualAnimSceneSection* Section = SceneAsset->GetSection(NextSegment.SectionIdx);
1002     Вызывает check(Section)
1004     Если (UContextualAnimSceneActorComponent* LeaderComp = Leader->GetSceneActorComponent())
1006       Если (!LeaderComp->TransitionContextualAnimSceneToSpecificSet(Section->GetName(), NextSegment.AnimSetIdx))
1008         Вызывает StopSimulateMode()
1010         Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT("TransitionFailedDuringSimulate", "Failed to transition to section '{0}' (AnimSet {1}) during simulation. " "Simulation has been stopped. Check the Output Log for more details."), FText::FromName(Section->GetName()), FText::AsNumber(NextSegment.AnimSetIdx)))
1016         Завершает вызов без значения
1020       Записывает в SceneBindings значение LeaderComp->GetBindings()
1023     Записывает в CurrentSegmentIdx значение NextSegmentIdx
```

<a id="sym-212447"></a>

## FContextualAnimViewModel::TryBuildMultiSectionPreviewTimelineData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1029 · function

```
bool FContextualAnimViewModel::TryBuildMultiSectionPreviewTimelineData()
```

AST · строки 1029–1095

```
1031 Вызывает ComputedTimeline.Reset()
1032 Записывает в TotalSequenceDuration значение 0.f
1033 Записывает в CurrentSegmentIdx значение INDEX_NONE
1035 Если (!SceneAsset || SceneAsset->MultiSectionPreviewSequence.Num() == 0)
1037   Возвращает false
1040 Перебор — for (const FContextualAnimPreviewSequenceEntry& Entry : SceneAsset->MultiSectionPreviewSequence)
1042   Объявляет — const int32 SectionIdx = SceneAsset->GetSectionIndex(Entry.SectionName);
1043   Если (SectionIdx == INDEX_NONE)
1045     Вызывает UE_LOGF(LogContextualAnim, Warning, "TryBuildMultiSectionPreviewTimelineData: Section '%ls' not found in asset, skipping.", *Entry.SectionName.ToString())
1046     Переходит к следующей итерации — continue;
1049   Объявляет — const FContextualAnimSceneSection* Section = SceneAsset->GetSection(SectionIdx);
1050   Вызывает check(Section)
1053   Объявляет — int32 ResolvedAnimSetIdx = Entry.AnimSetIdx;
1054   Если (ResolvedAnimSetIdx == INDEX_NONE)
1057     Объявляет — const int32* ActiveSetIdxPtr = ActiveAnimSetMap.Find(SectionIdx);
1058     Записывает в ResolvedAnimSetIdx значение ActiveSetIdxPtr ? *ActiveSetIdxPtr : 0
1061   Если (!Section->GetAnimSet(ResolvedAnimSetIdx))
1063     Вызывает UE_LOGF(LogContextualAnim, Warning, "TryBuildMultiSectionPreviewTimelineData: AnimSet %d not valid for section '%ls', skipping.", ResolvedAnimSetIdx, *Entry.SectionName.ToString())
1064     Переходит к следующей итерации — continue;
1068   Объявляет — const FContextualAnimSet* AnimSet = Section->GetAnimSet(ResolvedAnimSetIdx);
1069   Объявляет — float SegmentDuration = 0.f;
1070   Перебор — for (const FContextualAnimTrack& Track : AnimSet->Tracks)
1072     Если (Track.Animation)
1074       Записывает в SegmentDuration значение FMath::Max(SegmentDuration, Track.Animation->GetPlayLength())
1077   Записывает в SegmentDuration значение FMath::Max(SegmentDuration, KINDA_SMALL_NUMBER)
1080   Цикл — for (int32 Loop = 0; Loop < Entry.LoopCount; Loop++)
1082     Объявляет — FPreviewTimelineSegment Segment;
1083     Записывает в Segment.SectionIdx значение SectionIdx
1084     Записывает в Segment.AnimSetIdx значение ResolvedAnimSetIdx
1085     Записывает в Segment.LoopIteration значение Loop
1086     Записывает в Segment.GlobalStartTime значение TotalSequenceDuration
1087     Записывает в Segment.Duration значение SegmentDuration
1089     Вызывает ComputedTimeline.Add(Segment)
1090     Обновляет TotalSequenceDuration операцией += с SegmentDuration
1094 Возвращает ComputedTimeline.Num() > 0
```

<a id="sym-212448"></a>

## FContextualAnimViewModel::ResolveGlobalTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1097 · function

```
bool FContextualAnimViewModel::ResolveGlobalTime(float GlobalTime,int32 & OutSectionIdx,int32 & OutAnimSetIdx,float & OutLocalTime,int32 & OutSegmentIdx) const
```

AST · строки 1097–1124

```
1099 Если (ComputedTimeline.Num() == 0)
1101   Возвращает false
1105 Записывает в GlobalTime значение FMath::Clamp(GlobalTime, 0.f, TotalSequenceDuration - KINDA_SMALL_NUMBER)
1108 Цикл — for (int32 Idx = 0; Idx < ComputedTimeline.Num(); Idx++)
1110   Объявляет — const FPreviewTimelineSegment& Segment = ComputedTimeline[Idx];
1111   Объявляет — const float SegmentEndTime = Segment.GlobalStartTime + Segment.Duration;
1113   Если (GlobalTime < SegmentEndTime || Idx == ComputedTimeline.Num() - 1)
1115     Записывает в OutSectionIdx значение Segment.SectionIdx
1116     Записывает в OutAnimSetIdx значение Segment.AnimSetIdx
1117     Записывает в OutLocalTime значение FMath::Clamp(GlobalTime - Segment.GlobalStartTime, 0.f, Segment.Duration - KINDA_SMALL_NUMBER)
1118     Записывает в OutSegmentIdx значение Idx
1119     Возвращает true
1123 Возвращает false
```

<a id="sym-212449"></a>

## FContextualAnimViewModel::TransitionPreviewToSegment

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1126 · function

```
void FContextualAnimViewModel::TransitionPreviewToSegment(int32 SegmentIdx)
```

AST · строки 1126–1169

```
1128 Вызывает check(ComputedTimeline.IsValidIndex(SegmentIdx))
1130 Объявляет — const FPreviewTimelineSegment& Segment = ComputedTimeline[SegmentIdx];
1131 Объявляет — const FContextualAnimSceneSection* Section = SceneAsset->GetSection(Segment.SectionIdx);
1132 Вызывает check(Section)
1135 Объявляет — const FContextualAnimSceneBinding* Leader = SceneBindings.GetSyncLeader();
1136 Если (Leader)
1138   Если (UContextualAnimSceneActorComponent* LeaderComp = Leader->GetSceneActorComponent())
1140     Если (!LeaderComp->TransitionContextualAnimSceneToSpecificSet(Section->GetName(), Segment.AnimSetIdx))
1142       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT("TransitionFailedDuringScrub", "Failed to transition to section '{0}' (AnimSet {1}) while scrubbing. " "Check the Output Log for more details."), FText::FromName(Section->GetName()), FText::AsNumber(Segment.AnimSetIdx)))
1148       Завершает вызов без значения
1154     Записывает в SceneBindings значение LeaderComp->GetBindings()
1159 Перебор — for (const FContextualAnimSceneBinding& Binding : SceneBindings)
1161   Если (FAnimMontageInstance* MontageInstance = Binding.GetAnimMontageInstance())
1163     Вызывает MontageInstance->Pause()
1164     Записывает в MontageInstance->bEnableAutoBlendOut значение false
1168 Записывает в CurrentSegmentIdx значение SegmentIdx
```

<a id="sym-212450"></a>

## FContextualAnimViewModel::GetWorld

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1171 · function

```
UWorld * FContextualAnimViewModel::GetWorld() const
```

AST · строки 1171–1175

```
1173 Вызывает check(PreviewScenePtr.IsValid())
1174 Возвращает PreviewScenePtr.Pin()->GetWorld()
```

<a id="sym-212451"></a>

## FContextualAnimViewModel::GetPlaybackContext

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1177 · function

```
UObject * FContextualAnimViewModel::GetPlaybackContext() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1177–1180

```
1179 Возвращает GetWorld()
```

<a id="sym-212452"></a>

## FContextualAnimViewModel::UpdatePreviewActorTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1182 · function

```
void FContextualAnimViewModel::UpdatePreviewActorTransform(const FContextualAnimSceneBinding & Binding,float Time)
```

AST · строки 1182–1214

```
1184 Если (AActor* PreviewActor = Binding.GetActor())
1186   Объявляет — const FContextualAnimTrack& AnimTrack = SceneBindings.GetAnimTrackFromBinding(Binding);
1190   Если (HasForceRootLock(AnimTrack.Animation.Get(), Time))
1192     Завершает вызов без значения
1195   Объявляет — FTransform Transform = AnimTrack.GetRootTransformAtTime(Time);
1198   Если (ACharacter* PreviewCharacter = Cast<ACharacter>(PreviewActor))
1200     Если (UCharacterMovementComponent* MovementComp = Binding.GetActor()->FindComponentByClass<UCharacterMovementComponent>())
1202       Вызывает MovementComp->StopMovementImmediately()
1205     Объявляет — const float MIN_FLOOR_DIST = 1.9f;
1206     Объявляет — const float CapsuleHalfHeight = PreviewCharacter->GetCapsuleComponent()->GetScaledCapsuleHalfHeight();
1207     Вызывает Transform.SetLocation(Transform.GetLocation() + (PreviewCharacter->GetActorQuat().GetUpVector() * (CapsuleHalfHeight + MIN_FLOOR_DIST)))
1209     Вызывает Transform.SetRotation(PreviewCharacter->GetBaseRotationOffset().Inverse() * Transform.GetRotation())
1212   Вызывает PreviewActor->SetActorLocationAndRotation(Transform.GetLocation(), Transform.GetRotation())
```

<a id="sym-212453"></a>

## FContextualAnimViewModel::FindTrackByRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1216 · function

```
UContextualAnimMovieSceneTrack * FContextualAnimViewModel::FindTrackByRole(const FName & Role) const
```

AST · строки 1216–1231

```
1218 Объявляет — const TArray<UMovieSceneTrack*>& Tracks = MovieScene->GetTracks();
1219 Перебор — for (UMovieSceneTrack* Track : Tracks)
1221   Объявляет — UContextualAnimMovieSceneTrack* ContextualAnimTrack = Cast<UContextualAnimMovieSceneTrack>(Track);
1222   Вызывает check(ContextualAnimTrack)
1224   Если (ContextualAnimTrack->GetRole() == Role)
1226     Возвращает ContextualAnimTrack
1230 Возвращает nullptr
```

<a id="sym-212454"></a>

## FContextualAnimViewModel::SequencerPlayEvent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1233 · function

```
void FContextualAnimViewModel::SequencerPlayEvent()
```

AST · строки 1233–1239

```
1235 Если (SimulateModeState == ESimulateModeState::Paused)
1237   Вызывает StartSimulation()
```

<a id="sym-212455"></a>

## FContextualAnimViewModel::SequencerStopEvent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1241 · function

```
void FContextualAnimViewModel::SequencerStopEvent()
```

AST · строки 1241–1247

```
1243 Если (SimulateModeState != ESimulateModeState::Inactive)
1245   Вызывает StopSimulateMode()
```

<a id="sym-212456"></a>

## FContextualAnimViewModel::SequencerTimeChanged

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1249 · function

```
void FContextualAnimViewModel::SequencerTimeChanged()
```

AST · строки 1249–1305

```
1251 Если (!IsSimulateModeInactive())
1253   Записывает в PreviousSequencerStatus значение EMovieScenePlayerStatus::Stopped
1254   Записывает в PreviousSequencerTime значение 0.f
1255   Завершает вызов без значения
1258 Объявляет — EMovieScenePlayerStatus::Type CurrentStatus = Sequencer->GetPlaybackStatus();
1259 Объявляет — const float CurrentSequencerTime = Sequencer->GetGlobalTime().AsSeconds();
1261 Если (HasMultiSectionPreviewTimelineData())
1264   Объявляет — int32 SectionIdx, AnimSetIdx, SegmentIdx;
1265   Объявляет — float LocalTime;
1267   Если (ResolveGlobalTime(CurrentSequencerTime, SectionIdx, AnimSetIdx, LocalTime, SegmentIdx))
1270     Если (SegmentIdx != CurrentSegmentIdx)
1272       Вызывает TransitionPreviewToSegment(SegmentIdx)
1276     Перебор — for (const FContextualAnimSceneBinding& Binding : SceneBindings)
1278       Если (FAnimMontageInstance* MontageInstance = Binding.GetAnimMontageInstance())
1280         Объявляет — const float AnimPlayLength = MontageInstance->Montage->GetPlayLength();
1281         Объявляет — const float ClampedTime = FMath::Clamp(LocalTime, 0.f, AnimPlayLength - KINDA_SMALL_NUMBER);
1282         Вызывает MontageInstance->SetPosition(ClampedTime)
1283         Вызывает UpdatePreviewActorTransform(Binding, ClampedTime)
1288 Иначе
1291   Перебор — for (const FContextualAnimSceneBinding& Binding : SceneBindings)
1293     Если (FAnimMontageInstance* MontageInstance = Binding.GetAnimMontageInstance())
1295       Объявляет — const float AnimPlayLength = MontageInstance->Montage->GetPlayLength();
1296       Объявляет — const float CurrentTime = FMath::Clamp(CurrentSequencerTime, 0.f, AnimPlayLength - KINDA_SMALL_NUMBER);
1297       Вызывает MontageInstance->SetPosition(CurrentTime)
1298       Вызывает UpdatePreviewActorTransform(Binding, CurrentTime)
1303 Записывает в PreviousSequencerStatus значение CurrentStatus
1304 Записывает в PreviousSequencerTime значение CurrentSequencerTime
```

<a id="sym-212457"></a>

## FContextualAnimViewModel::SequencerDataChanged

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1307 · function

```
void FContextualAnimViewModel::SequencerDataChanged(EMovieSceneDataChangeType DataChangeType)
```

AST · строки 1307–1348

```
1309 Вызывает UE_LOGF(LogContextualAnim, Log, "FContextualAnimViewModel::OnMovieSceneDataChanged DataChangeType: %d", (int32)DataChangeType)
1313 Если (DataChangeType == EMovieSceneDataChangeType::Unknown && SimulateModeState != ESimulateModeState::Inactive && Sequencer->IsReadOnly() == false)
1315   Вызывает ToggleSimulateMode()
1316   Завершает вызов без значения
1319 Если (DataChangeType == EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-212458"></a>

## FContextualAnimViewModel::OnAnimNotifyChanged

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1350 · function

```
void FContextualAnimViewModel::OnAnimNotifyChanged(UAnimSequenceBase * Animation)
```

AST · строки 1350–1368

```
1353 Если (bUpdatingAnimationFromSequencer)
1355   Завершает вызов без значения
1358 Вызывает UE_LOGF(LogContextualAnim, Log, "FContextualAnimViewModel::OnAnimNotifyChanged Anim: %ls. Refreshing Sequencer Tracks", *GetNameSafe(Animation))
1361 Если (TimelineMode == ETimelineMode::Notifies && EditingAnimation.Get() == Animation)
1363   Если (const FContextualAnimTrack* AnimTrack = GetSceneAsset()->FindAnimTrackByAnimation(Animation))
1365     Вызывает SetNotifiesMode(*AnimTrack)
```

<a id="sym-212459"></a>

## FContextualAnimViewModel::AnimationModified

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1370 · function

```
void FContextualAnimViewModel::AnimationModified(UAnimSequenceBase & Animation)
```

AST · строки 1370–1377

```
1372 Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingAnimationFromSequencer, true);
1374 Вызывает Animation.RefreshCacheData()
1375 Вызывает Animation.PostEditChange()
1376 Вызывает Animation.MarkPackageDirty()
```

<a id="sym-212460"></a>

## FContextualAnimViewModel::RefreshDetailsView

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1379 · function

```
void FContextualAnimViewModel::RefreshDetailsView()
```

Передаёт управление DetailsView->ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1379–1382

```
1381 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-212461"></a>

## FContextualAnimViewModel::OnSequencerSelectionChangedSections

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1384 · function

```
void FContextualAnimViewModel::OnSequencerSelectionChangedSections(TArray<UMovieSceneSection * > Sections)
```

AST · строки 1384–1395

```
1386 Вызывает UE_LOGF(LogContextualAnim, Log, "OnSequencerSelectionChangedSections Sections.Num: %d", Sections.Num())
1388 Если (Sections.Num() > 0)
1390   Если (UContextualAnimMovieSceneSection* Section = Cast<UContextualAnimMovieSceneSection>(Sections[0]))
1392     Вызывает UpdateSelection(Section->GetSectionIdx(), Section->GetAnimSetIdx(), Section->GetAnimTrackIdx())
```

<a id="sym-212462"></a>

## FContextualAnimViewModel::UpdateSelection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1397 · function

```
void FContextualAnimViewModel::UpdateSelection(const AActor * SelectedActor)
```

AST · строки 1397–1408

```
1399 Объявляет — const FContextualAnimSceneBinding* Binding = SceneBindings.FindBindingByActor(SelectedActor);
1400 Если (Binding)
1402   Вызывает UpdateSelection(SceneBindings.GetRoleFromBinding(*Binding))
1404 Иначе
1406   Вызывает ClearSelection()
```

<a id="sym-212463"></a>

## FContextualAnimViewModel::UpdateSelection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1410 · function

```
void FContextualAnimViewModel::UpdateSelection(FName Role,int32 CriterionIdx,int32 CriterionDataIdx)
```

AST · строки 1410–1433

```
1412 Вызывает Sequencer->EmptySelection()
1414 Записывает в SelectionInfo.Role значение Role
1417 Если (HasMultiSectionPreviewTimelineData() && ComputedTimeline.IsValidIndex(CurrentSegmentIdx))
1419   Объявляет — const FPreviewTimelineSegment& Segment = ComputedTimeline[CurrentSegmentIdx];
1420   Записывает в SelectionInfo.SectionIdx значение Segment.SectionIdx
1421   Записывает в SelectionInfo.AnimSetIdx значение Segment.AnimSetIdx
1423 Иначе
1425   Записывает в SelectionInfo.SectionIdx значение ActiveSectionIdx
1426   Записывает в SelectionInfo.AnimSetIdx значение ActiveAnimSetMap.FindRef(ActiveSectionIdx)
1429 Записывает в SelectionInfo.Criterion.Key значение CriterionIdx
1430 Записывает в SelectionInfo.Criterion.Value значение CriterionDataIdx
1432 Вызывает RefreshDetailsView()
```

<a id="sym-212464"></a>

## FContextualAnimViewModel::UpdateSelection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1435 · function

```
void FContextualAnimViewModel::UpdateSelection(int32 SectionIdx,int32 AnimSetIdx,int32 AnimTrackIdx)
```

AST · строки 1435–1449

```
1437 Если (const FContextualAnimTrack* AnimTrack = SceneAsset->GetAnimTrack(SectionIdx, AnimSetIdx, AnimTrackIdx))
1439   Вызывает Sequencer->EmptySelection()
1441   Записывает в SelectionInfo.Role значение AnimTrack->Role
1442   Записывает в SelectionInfo.SectionIdx значение SectionIdx
1443   Записывает в SelectionInfo.AnimSetIdx значение AnimSetIdx
1444   Записывает в SelectionInfo.Criterion.Key значение INDEX_NONE
1445   Записывает в SelectionInfo.Criterion.Value значение INDEX_NONE
1447   Вызывает RefreshDetailsView()
```

<a id="sym-212465"></a>

## FContextualAnimViewModel::ClearSelection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1451 · function

```
void FContextualAnimViewModel::ClearSelection()
```

AST · строки 1451–1456

```
1453 Вызывает SelectionInfo.Reset()
1455 Вызывает RefreshDetailsView()
```

<a id="sym-212466"></a>

## FContextualAnimViewModel::GetSelectedBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1458 · function

```
FContextualAnimSceneBinding * FContextualAnimViewModel::GetSelectedBinding() const
```

AST · строки 1458–1461

```
1460 Возвращает const_cast<FContextualAnimSceneBinding*>(SceneBindings.FindBindingByRole(SelectionInfo.Role))
```

<a id="sym-212467"></a>

## FContextualAnimViewModel::GetSelectedActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1463 · function

```
AActor * FContextualAnimViewModel::GetSelectedActor() const
```

AST · строки 1463–1467

```
1465 Объявляет — const FContextualAnimSceneBinding* Binding = GetSelectedBinding();
1466 Возвращает Binding ? Binding->GetActor() : nullptr
```

<a id="sym-212468"></a>

## FContextualAnimViewModel::GetSelectedAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1469 · function

```
FContextualAnimTrack * FContextualAnimViewModel::GetSelectedAnimTrack() const
```

AST · строки 1469–1473

```
1471 Объявляет — const FContextualAnimTrack* AnimTrack = SceneAsset->GetAnimTrack(SelectionInfo.SectionIdx, SelectionInfo.AnimSetIdx, SelectionInfo.Role);
1472 Возвращает AnimTrack ? const_cast<FContextualAnimTrack*>(AnimTrack) : nullptr
```

<a id="sym-212469"></a>

## FContextualAnimViewModel::GetSelectedSelectionCriterion

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1475 · function

```
UContextualAnimSelectionCriterion * FContextualAnimViewModel::GetSelectedSelectionCriterion() const
```

AST · строки 1475–1487

```
1477 Если (SelectionInfo.Criterion.Key != INDEX_NONE && SelectionInfo.Criterion.Value != INDEX_NONE)
1479   Объявляет — FContextualAnimTrack* AnimTrack = GetSelectedAnimTrack();
1480   Если (AnimTrack && AnimTrack->SelectionCriteria.IsValidIndex(SelectionInfo.Criterion.Key))
1482     Возвращает AnimTrack->SelectionCriteria[SelectionInfo.Criterion.Key]
1486 Возвращает nullptr
```

<a id="sym-212470"></a>

## FContextualAnimViewModel::GetSelectionDebugText

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1489 · function

```
FText FContextualAnimViewModel::GetSelectionDebugText() const
```

AST · строки 1489–1521

```
1491 Объявляет — AActor* SelectedActor = GetSelectedActor();
1493 Объявляет — FString AttachmentText = "None";
1494 Если (SelectedActor)
1496   Если (const FContextualAnimAttachmentParams* Params = SceneAsset->GetAttachmentParamsForRole(SelectionInfo.Role))
1498     Если (const FContextualAnimSceneBinding* Primary = SceneBindings.GetPrimaryBinding())
1500       Если (const UMeshComponent* MeshComp = UContextualAnimUtilities::TryGetMeshComponentWithSocket(Primary->GetActor(), Params->SocketName))
1502         Объявляет — const FTransform SocketTransform = MeshComp->GetSocketTransform(Params->SocketName, ERelativeTransformSpace::RTS_World);
1503         Объявляет — const FTransform RelativeTransform = SelectedActor->GetTransform().GetRelativeTransform(SocketTransform);
1504         Объявляет — const FVector Loc = RelativeTransform.GetLocation();
1505         Объявляет — const FRotator Rot = RelativeTransform.Rotator();
1506         Записывает в AttachmentText значение FString::Printf(TEXT("\n    Location: X=%.3f, Y=%.3f, Z=%.3f\n    Rotation: P=%.3f, Y=%.3f, R=%.3f"), Loc.X, Loc.Y, Loc.Z, Rot.Pitch, Rot.Yaw, Rot.Roll)
1512 Объявляет — FString ActiveSectionText = TEXT("None");
1513 Объявляет — const int32 SectionIdx = GetActiveSection();
1514 Если (const FContextualAnimSceneSection* Section = SceneAsset->GetSection(SectionIdx))
1516   Записывает в ActiveSectionText значение FString::Printf(TEXT("[%d] %s"), SectionIdx, *Section->GetName().ToString())
1519 Возвращает FText::FromString(FString::Printf(TEXT("Active Section: %s\n\nSelection Info:\n Role: %s \n Attachment Relative Transform: %s \n Criterion: %d (%d)"), *ActiveSectionText, *SelectionInfo.Role.ToString(), *AttachmentText, SelectionInfo.Criterion.Key, SelectionInfo.Criterion.Value))
```

<a id="sym-212471"></a>

## FContextualAnimViewModel::ProcessInputDelta

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1523 · function

```
bool FContextualAnimViewModel::ProcessInputDelta(FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 1523–1586

```
1525 Если (IsSimulateModePaused())
1528   Если (AActor* SelectedActor = GetSelectedActor())
1530     Вызывает SelectedActor->SetActorLocationAndRotation(SelectedActor->GetActorLocation() + InDrag, SelectedActor->GetActorRotation() + InRot)
1531     Возвращает true
1534 Иначе
1534   Если (IsSimulateModeInactive())
1536     Если (UContextualAnimSelectionCriterion_TriggerArea* Spatial = Cast<UContextualAnimSelectionCriterion_TriggerArea>(GetSelectedSelectionCriterion()))
1538       Объявляет — FMatrix WidgetCoordSystem = FMatrix::Identity;
1539       Вызывает GetCustomDrawingCoordinateSystem(WidgetCoordSystem, nullptr)
1541       Записывает в InDrag значение WidgetCoordSystem.InverseTransformVector(InDrag)
1543       Объявляет — FVector& Point = Spatial->PolygonPoints[SelectionInfo.Criterion.Value >= 4 ? SelectionInfo.Criterion.Value - 4 : SelectionInfo.Criterion.Value];
1544       Обновляет Point.X операцией += с InDrag.X
1545       Обновляет Point.Y операцией += с InDrag.Y
1547       Если (InDrag.Z != 0.f)
1549         Если (SelectionInfo.Criterion.Value < 4)
1551           Цикл — for (int32 Idx = 0; Idx < Spatial->PolygonPoints.Num(); Idx++)
1553             Обновляет Spatial->PolygonPoints[Idx].Z операцией += с InDrag.Z
1556           Записывает в Spatial->Height значение FMath::Max(Spatial->Height - InDrag.Z, 0.f)
1558         Иначе
1560           Записывает в Spatial->Height значение FMath::Max(Spatial->Height + InDrag.Z, 0.f)
1564       Возвращает true
1566     Иначе
1566       Если (ModifyingActorTransformInSceneState != EModifyActorTransformInSceneState::Inactive)
1568         Если (WantsToModifyMeshToSceneForSelectedActor())
1570           Объявляет — AActor* SelectedActor = GetSelectedActor();
1571           Объявляет — FContextualAnimTrack* SelectedTrack = GetSelectedAnimTrack();
1572           Если (SelectedActor && SelectedTrack)
1574             Вызывает SelectedTrack->MeshToScene.SetLocation(SelectedTrack->MeshToScene.GetLocation() + InDrag)
1575             Вызывает SelectedTrack->MeshToScene.SetRotation(FQuat(InRot) * SelectedTrack->MeshToScene.GetRotation())
1577             Вызывает SelectedActor->SetActorLocationAndRotation(SelectedActor->GetActorLocation() + InDrag, SelectedActor->GetActorRotation() + InRot)
1581         Возвращает true
1585 Возвращает false
```

<a id="sym-212472"></a>

## FContextualAnimViewModel::GetCustomDrawingCoordinateSystem

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1588 · function

```
bool FContextualAnimViewModel::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 1588–1607

```
1590 Если (SelectionInfo.Criterion.Value != INDEX_NONE)
1592   Объявляет — FTransform PrimaryActorTransform = FTransform::Identity;
1593   Если (const FContextualAnimSceneBinding* Binding = SceneBindings.FindBindingByRole(GetSceneAsset()->GetPrimaryRole()))
1595     Записывает в PrimaryActorTransform значение Binding->GetTransform()
1596     Записывает в InMatrix значение PrimaryActorTransform.ToMatrixNoScale().RemoveTranslation()
1597     Возвращает true
1600 Иначе
1600   Если (AActor* SelectedActor = GetSelectedActor())
1602     Записывает в InMatrix значение SelectedActor->GetActorTransform().ToMatrixNoScale().RemoveTranslation()
1603     Возвращает true
1606 Возвращает false
```

<a id="sym-212473"></a>

## FContextualAnimViewModel::WantsToModifyMeshToSceneForSelectedActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1609 · function

```
bool FContextualAnimViewModel::WantsToModifyMeshToSceneForSelectedActor() const
```

AST · строки 1609–1613

```
1612 Возвращает FSlateApplication::Get().GetModifierKeys().IsShiftDown()
```

<a id="sym-212474"></a>

## FContextualAnimViewModel::ShouldPreviewSceneDrawWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1615 · function

```
bool FContextualAnimViewModel::ShouldPreviewSceneDrawWidget() const
```

AST · строки 1615–1632

```
1619 Если (IsSimulateModeInactive())
1621   Объявляет — const UContextualAnimSelectionCriterion* SelectionCriterion = GetSelectedSelectionCriterion();
1622   Возвращает ((SelectionCriterion && SelectionCriterion->GetClass()->IsChildOf<UContextualAnimSelectionCriterion_TriggerArea>()) || (WantsToModifyMeshToSceneForSelectedActor() && GetSelectedActor()))
1626 Иначе
1626   Если (IsSimulateModePaused())
1628     Возвращает GetSelectedActor() != nullptr
1631 Возвращает false
```

<a id="sym-212475"></a>

## FContextualAnimViewModel::GetWidgetLocationFromSelection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1634 · function

```
FVector FContextualAnimViewModel::GetWidgetLocationFromSelection() const
```

AST · строки 1634–1665

```
1636 Если (SelectionInfo.Criterion.Value != INDEX_NONE)
1638   Если (const UContextualAnimSelectionCriterion_TriggerArea* Spatial = Cast<UContextualAnimSelectionCriterion_TriggerArea>(GetSelectedSelectionCriterion()))
1640     Объявляет — FVector Location = FVector::ZeroVector;
1641     Если (SelectionInfo.Criterion.Value < 4)
1643       Записывает в Location значение Spatial->PolygonPoints[SelectionInfo.Criterion.Value]
1645     Иначе
1647       Записывает в Location значение Spatial->PolygonPoints[SelectionInfo.Criterion.Value - 4] + FVector::UpVector * Spatial->Height
1650     Объявляет — FTransform PrimaryActorTransform = FTransform::Identity;
1651     Если (const FContextualAnimSceneBinding* Binding = SceneBindings.FindBindingByRole(SceneAsset->GetPrimaryRole()))
1653       Записывает в PrimaryActorTransform значение Binding->GetTransform()
1656     Возвращает PrimaryActorTransform.TransformPositionNoScale(Location)
1659 Иначе
1659   Если (AActor* SelectedActor = GetSelectedActor())
1661     Возвращает SelectedActor->GetActorLocation()
1664 Возвращает FVector::ZeroVector
```

<a id="sym-212476"></a>

## FContextualAnimViewModel::StartTracking

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1667 · function

```
bool FContextualAnimViewModel::StartTracking()
```

AST · строки 1667–1687

```
1669 Если (IsSimulateModeInactive() && WantsToModifyMeshToSceneForSelectedActor())
1671   Если (const FContextualAnimSceneBinding* Binding = GetSelectedBinding())
1673     Если (ModifyingActorTransformInSceneState == EModifyActorTransformInSceneState::Inactive)
1675       Записывает в ModifyingActorTransformInSceneState значение EModifyActorTransformInSceneState::Modifying
1676       Записывает в ModifyingTransformInSceneCachedActor значение Binding->GetActor()
1678       Вызывает GEditor->BeginTransaction(LOCTEXT("ModifyMeshToSceneTransform", "Modify MeshToScene Transform"))
1679       Вызывает SceneAsset->Modify()
1682     Возвращает true
1686 Возвращает false
```

<a id="sym-212477"></a>

## FContextualAnimViewModel::EndTracking

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1689 · function

```
bool FContextualAnimViewModel::EndTracking()
```

AST · строки 1689–1702

```
1691 Если (ModifyingActorTransformInSceneState == EModifyActorTransformInSceneState::Modifying)
1693   Вызывает GEditor->EndTransaction()
1695   Записывает в ModifyingActorTransformInSceneState значение EModifyActorTransformInSceneState::Inactive
1696   Вызывает ModifyingTransformInSceneCachedActor.Reset()
1698   Возвращает true
1701 Возвращает false
```

<a id="sym-212478"></a>

## FContextualAnimViewModel::UpdateRoles

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1704 · function

```
void FContextualAnimViewModel::UpdateRoles()
```

AST · строки 1704–1727

```
1706 Объявляет — FScopedTransaction Transaction(LOCTEXT("CAS_UpdateRoles", "UpdateRoles"));
1707 Вызывает SceneAsset->Modify()
1709 Объявляет — TArray<FName> ValidRoles;
1710 Если (SceneAsset)
1712   Записывает в ValidRoles значение SceneAsset->GetRoles()
1715 Перебор — for(FContextualAnimSceneSection& Section : SceneAsset->Sections)
1717   Перебор — for (FContextualAnimSet& AnimSet : Section.AnimSets)
1719     Вызывает AnimSet.Tracks.RemoveAll([&ValidRoles](const FContextualAnimTrack& Track)->bool { return ValidRoles.Contains(Track.Role) == false; })
1726 Вызывает SetDefaultMode()
```

<a id="sym-212479"></a>

## FContextualAnimViewModel::UpdateRoles::__anon946f68880502

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1720 · function

```
bool FContextualAnimViewModel::UpdateRoles::__anon946f68880502(const FContextualAnimTrack& Track)
```

Лямбда AST · строки 1720–1722

```
1719 Захват лямбды — [&ValidRoles]
1721 Возвращает ValidRoles.Contains(Track.Role) == false
```

<a id="sym-212480"></a>

## FContextualAnimViewModel::CacheWarpPoints

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1729 · function

```
void FContextualAnimViewModel::CacheWarpPoints()
```

AST · строки 1729–1796

```
1731 Перебор — for(FContextualAnimSceneSection& Section : SceneAsset->Sections)
1733   Перебор — for (FContextualAnimSet& AnimSet : Section.AnimSets)
1735     Вызывает AnimSet.WarpPoints.Reset()
1737     Перебор — for (const FContextualAnimWarpPointDefinition& WarpPointDef : Section.WarpPointDefinitions)
1739       Если (WarpPointDef.Mode == EContextualAnimWarpPointDefinitionMode::PrimaryActor)
1741         Объявляет — const FName PrimaryRole = SceneAsset->GetPrimaryRole();
1742         Объявляет — const FContextualAnimTrack* AnimTrack = AnimSet.Tracks.FindByPredicate([PrimaryRole](const FContextualAnimTrack& AnimTrack) { return AnimTrack.Role == PrimaryRole; });
1743         Если (AnimTrack)
1745           Объявляет — const FTransform RootTransform = AnimTrack->Animation ? UContextualAnimUtilities::ExtractRootTransformFromAnimation(AnimTrack->Animation, 0.f) : FTransform::Identity;
1746           Объявляет — const FTransform WarpPointTransform = (FTransform(SceneAsset->GetMeshToComponentForRole(AnimTrack->Role).GetRotation()).Inverse() * (RootTransform * AnimTrack->MeshToScene));
1747           Вызывает AnimSet.WarpPoints.Add(WarpPointDef.WarpTargetName, WarpPointTransform)
1750       Иначе
1750         Если (WarpPointDef.Mode == EContextualAnimWarpPointDefinitionMode::Socket)
1752           Если (const FContextualAnimSceneBinding* Primary = SceneBindings.GetPrimaryBinding())
1754             Если (UMeshComponent* MeshComp = UContextualAnimUtilities::TryGetMeshComponentWithSocket(Primary->GetActor(), WarpPointDef.SocketName))
1756               Объявляет — const FTransform WarpPointTransform = MeshComp->GetSocketTransform(WarpPointDef.SocketName, ERelativeTransformSpace::RTS_Actor);
1757               Вызывает AnimSet.WarpPoints.Add(WarpPointDef.WarpTargetName, WarpPointTransform)
1761         Иначе
1761           Если (WarpPointDef.Mode == EContextualAnimWarpPointDefinitionMode::Custom)
1763             Объявляет — const FContextualAnimWarpPointCustomParams& Params = WarpPointDef.Params;
1765             Объявляет — FTransform WarpPointTransform = FTransform::Identity;
1766             Объявляет — FContextualAnimTrack* AnimTrack = AnimSet.Tracks.FindByPredicate([&Params](const FContextualAnimTrack& AnimTrack) { return AnimTrack.Role == Params.Origin; });
1767             Если (AnimTrack)
1769               Если (Params.bAlongClosestDistance)
1771                 Объявляет — FContextualAnimTrack* OtherAnimTrack = AnimSet.Tracks.FindByPredicate([&Params](const FContextualAnimTrack& AnimTrack) { return AnimTrack.Role == Params.OtherRole; });
1772                 Если (OtherAnimTrack)
1774                   Объявляет — FTransform T1 = AnimTrack->Animation ? UContextualAnimUtilities::ExtractRootTransformFromAnimation(AnimTrack->Animation, 0.f) : FTransform::Identity;
1775                   Записывает в T1 значение (FTransform(SceneAsset->GetMeshToComponentForRole(AnimTrack->Role).GetRotation()).Inverse() * (T1 * AnimTrack->MeshToScene))
1777                   Объявляет — FTransform T2 = OtherAnimTrack->Animation ? UContextualAnimUtilities::ExtractRootTransformFromAnimation(OtherAnimTrack->Animation, 0.f) : FTransform::Identity;
1778                   Записывает в T2 значение (FTransform(SceneAsset->GetMeshToComponentForRole(OtherAnimTrack->Role).GetRotation()).Inverse() * (T2 * OtherAnimTrack->MeshToScene))
1780                   Вызывает WarpPointTransform.SetLocation(FMath::Lerp<FVector>(T1.GetLocation(), T2.GetLocation(), Params.Weight))
1781                   Вызывает WarpPointTransform.SetRotation((T2.GetLocation() - T1.GetLocation()).GetSafeNormal2D().ToOrientationQuat())
1784               Иначе
1786                 Объявляет — const FTransform RootTransform = AnimTrack->Animation ? UContextualAnimUtilities::ExtractRootTransformFromAnimation(AnimTrack->Animation, 0.f) : FTransform::Identity;
1787                 Записывает в WarpPointTransform значение (FTransform(SceneAsset->GetMeshToComponentForRole(AnimTrack->Role).GetRotation()).Inverse() * (RootTransform * AnimTrack->MeshToScene))
1791             Вызывает AnimSet.WarpPoints.Add(WarpPointDef.WarpTargetName, WarpPointTransform)
```

<a id="sym-212481"></a>

## FContextualAnimViewModel::CacheWarpPoints::__anon946f68880602

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1742 · function

```
FContextualAnimViewModel::CacheWarpPoints::__anon946f68880602(const FContextualAnimTrack& AnimTrack)
```

Лямбда AST · строки 1742–1742

```
1742 Захват лямбды — [PrimaryRole]
1742 Возвращает AnimTrack.Role == PrimaryRole
```

<a id="sym-212482"></a>

## FContextualAnimViewModel::CacheWarpPoints::__anon946f68880702

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1766 · function

```
FContextualAnimViewModel::CacheWarpPoints::__anon946f68880702(const FContextualAnimTrack& AnimTrack)
```

Лямбда AST · строки 1766–1766

```
1766 Захват лямбды — [&Params]
1766 Возвращает AnimTrack.Role == Params.Origin
```

<a id="sym-212483"></a>

## FContextualAnimViewModel::CacheWarpPoints::__anon946f68880802

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1771 · function

```
FContextualAnimViewModel::CacheWarpPoints::__anon946f68880802(const FContextualAnimTrack& AnimTrack)
```

Лямбда AST · строки 1771–1771

```
1771 Захват лямбды — [&Params]
1771 Возвращает AnimTrack.Role == Params.OtherRole
```

<a id="sym-212484"></a>

## FContextualAnimViewModel::OnFinishedChangingProperties

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1798 · function

```
void FContextualAnimViewModel::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1798–1885

```
1800 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
1801 Объявляет — const FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != nullptr) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
1803 Вызывает UE_LOGF(LogContextualAnim, Verbose, "FContextualAnimViewModel::OnFinishedChangingProperties MemberPropertyName: %ls PropertyName: %ls", *MemberPropertyName.ToString(), *PropertyName.ToString())
1806 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UContextualAnimSceneAsset, OverridePreviewData) && PropertyName == GET_MEMBER_NAME_CHECKED(FContextualAnimActorPreviewData, PreviewActorClass))
1809   Объявляет — bool bReverted = false;
1810   Перебор — for (FContextualAnimActorPreviewData& PreviewData : SceneAsset->OverridePreviewData)
1812     Если (PreviewData.Type == EContextualAnimActorPreviewType::Actor)
1814       Если (UClass* ActorClass = PreviewData.PreviewActorClass.LoadSynchronous())
1817         Объявляет — bool bHasSceneActorComponent = false;
1818         Если (AActor* CDO = ActorClass->GetDefaultObject<AActor>())
1820           Записывает в bHasSceneActorComponent значение CDO->FindComponentByClass<UContextualAnimSceneActorComponent>() != nullptr
1824         Если (!bHasSceneActorComponent)
1826           Цикл — for (UClass* CurrentClass = ActorClass; CurrentClass && !bHasSceneActorComponent; CurrentClass = CurrentClass->GetSuperClass())
1828             Если (UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(CurrentClass))
1830               Если (USimpleConstructionScript* SCS = BPGC->SimpleConstructionScript)
1832                 Перебор — for (USCS_Node* Node : SCS->GetAllNodes())
1834                   Если (Node && Node->ComponentTemplate && Node->ComponentTemplate->IsA<UContextualAnimSceneActorComponent>())
1836                     Записывает в bHasSceneActorComponent значение true
1837                     Выходит из ближайшего цикла или switch — break;
1845         Если (!bHasSceneActorComponent)
1847           Вызывает ShowMissingSceneActorComponentWarning(ActorClass->GetName())
1849           Вызывает PreviewData.PreviewActorClass.Reset()
1850           Записывает в bReverted значение true
1856   Если (bReverted)
1858     Вызывает SceneAsset->MarkPackageDirty()
1859     Вызывает RefreshDetailsView()
1861   Иначе
1863     Вызывает SetDefaultMode()
1865   Завершает вызов без значения
1869 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UContextualAnimSceneAsset, OverridePreviewData) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UContextualAnimSceneAsset, MultiSectionPreviewSequence))
1872   Вызывает SetDefaultMode()
1873   Завершает вызов без значения
1877 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UContextualAnimSceneAsset, Sections) && (PropertyName == GET_MEMBER_NAME_CHECKED(UContextualAnimSceneAsset, Sections) || PropertyName == GET_MEMBER_NAME_CHECKED(FContextualAnimSceneSection, AnimSets) || PropertyName == GET_MEMBER_NAME_CHECKED(FContextualAnimTrack, Animation) || PropertyName == GET_MEMBER_NAME_CHECKED(FContextualAnimTrack, MeshToScene)))
1883   Вызывает SetDefaultMode()
```

<a id="sym-212485"></a>

## FContextualAnimViewModel::MatchesContext

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1887 · function

```
bool FContextualAnimViewModel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 1887–1908

```
1890 Если (SceneAsset)
1892   Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectPair : TransactionObjectContexts)
1894     Объявляет — UObject* Object = TransactionObjectPair.Key;
1895     Цикл с условием — while (Object != nullptr)
1897       Если (Object == SceneAsset)
1899         Возвращает true
1902       Записывает в Object значение Object->GetOuter()
1907 Возвращает false
```

<a id="sym-212486"></a>

## FContextualAnimViewModel::PostUndo

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1910 · function

```
void FContextualAnimViewModel::PostUndo(bool bSuccess)
```

Передаёт управление SetDefaultMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1910–1914

```
1913 Вызывает SetDefaultMode()
```

<a id="sym-212487"></a>

## FContextualAnimViewModel::PostRedo

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewModel.cpp, строка 1916 · function

```
void FContextualAnimViewModel::PostRedo(bool bSuccess)
```

Передаёт управление SetDefaultMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1916–1920

```
1919 Вызывает SetDefaultMode()
```

<a id="sym-212488"></a>

## FContextualAnimViewportClient::FContextualAnimViewportClient

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewportClient.cpp, строка 11 · function

```
FContextualAnimViewportClient::FContextualAnimViewportClient(const TSharedRef<FContextualAnimPreviewScene> & InPreviewScene,const TSharedRef<SContextualAnimViewport> & InViewport,const TSharedRef<FContextualAnimAssetEditorToolkit> & InAssetEditorToolkit)
```

AST · строки 11–24

```
12 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene.Get(), StaticCastSharedRef<SEditorViewport>(InViewport)) , PreviewScenePtr(InPreviewScene) , AssetEditorToolkitPtr(InAssetEditorToolkit)
16 Вызывает Widget->SetUsesEditorModeTools(ModeTools.Get())
17 Вызывает StaticCastSharedPtr<FAssetEditorModeManager>(ModeTools)->SetPreviewScene(&InPreviewScene.Get())
18 Вызывает ModeTools->SetDefaultMode(FContextualAnimEdMode::EdModeId)
20 Вызывает SetRealtime(true)
22 Вызывает SetWidgetCoordSystemSpace(COORD_Local)
23 Вызывает ModeTools->SetWidgetMode(UE::Widget::WM_Translate)
```

<a id="sym-212489"></a>

## FContextualAnimViewportClient::TrackingStarted

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewportClient.cpp, строка 26 · function

```
void FContextualAnimViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

Передаёт управление ModeTools->StartTracking с аргументами this, Viewport. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает ModeTools->StartTracking(this, Viewport)
```

<a id="sym-212490"></a>

## FContextualAnimViewportClient::TrackingStopped

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewportClient.cpp, строка 31 · function

```
void FContextualAnimViewportClient::TrackingStopped()
```

AST · строки 31–35

```
33 Вызывает ModeTools->EndTracking(this, Viewport)
34 Вызывает Invalidate()
```

<a id="sym-212491"></a>

## FContextualAnimViewportClient::Draw

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimViewportClient.cpp, строка 37 · function

```
void FContextualAnimViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

Передаёт управление FEditorViewportClient::Draw с аргументами View, PDI. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает FEditorViewportClient::Draw(View, PDI)
```

<a id="sym-212492"></a>

## FContextualAnimationEditorModule::StartupModule

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimationEditor.cpp, строка 17 · function

```
void FContextualAnimationEditorModule::StartupModule()
```

AST · строки 17–44

```
20 Вызывает FContextualAnimAssetEditorCommands::Register()
22 Вызывает FContextualAnimEditorStyle::Initialize()
25 Вызывает FEditorModeRegistry::Get().RegisterMode<FContextualAnimEdMode>(FContextualAnimEdMode::EdModeId, LOCTEXT("ContextualAnimEdModeEdModeName", "ContextualAnim"), FSlateIcon(FContextualAnimEditorStyle::GetStyleSetName(), "ContextualAnimEditor.Icon", "ContextualAnimEditor.Icon"), false, 9000)
32 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
33 Записывает в ContextualAnimAssetActions значение MakeShared<FContextualAnimTypeActions>()
34 Вызывает AssetTools.RegisterAssetTypeActions(ContextualAnimAssetActions.ToSharedRef())
37 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked< ISequencerModule >("Sequencer");
38 Записывает в MovieSceneAnimNotifyTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FContextualAnimMovieSceneNotifyTrackEditor::CreateTrackEditor))
39 Записывает в MovieSceneAnimNotifyTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FContextualAnimMovieSceneTrackEditor::CreateTrackEditor))
42 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
42 Операция — ;
43 Вызывает PropertyModule.RegisterCustomClassLayout("ContextualAnimMovieSceneNotifySection", FOnGetDetailCustomizationInstance::CreateStatic(&FContextualAnimNotifySectionDetailCustom::MakeInstance))
```

<a id="sym-212493"></a>

## FContextualAnimationEditorModule::ShutdownModule

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimationEditor.cpp, строка 46 · function

```
void FContextualAnimationEditorModule::ShutdownModule()
```

AST · строки 46–76

```
49 Вызывает FContextualAnimAssetEditorCommands::Unregister()
52 Если (FModuleManager::Get().IsModuleLoaded("Sequencer"))
54   Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().GetModuleChecked<ISequencerModule>("Sequencer");
55   Вызывает SequencerModule.UnRegisterTrackEditor(MovieSceneAnimNotifyTrackEditorHandle)
59 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
61   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
62   Вызывает AssetTools.UnregisterAssetTypeActions(ContextualAnimAssetActions.ToSharedRef())
66 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
68   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
69   Вызывает PropertyModule.UnregisterCustomClassLayout("ContextualAnimMovieSceneNotifySection")
73 Вызывает FEditorModeRegistry::Get().UnregisterMode(FContextualAnimEdMode::EdModeId)
75 Вызывает FContextualAnimEditorStyle::Shutdown()
```

<a id="sym-212494"></a>

## FContextualAnimationEditorModule::Get

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/ContextualAnimationEditor.cpp, строка 78 · function

```
FContextualAnimationEditorModule & FContextualAnimationEditorModule::Get()
```

Границы Ctags · строки 78–81

```
80 Возвращает FModuleManager::Get().GetModuleChecked<FContextualAnimationEditorModule>("ContextualAnimationEditor")
```

<a id="sym-212495"></a>

## FContextualAnimNotifySectionDetailCustom::MakeInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/DetailCustomizations/ContextualAnimNotifySectionDetailCustom.cpp, строка 12 · function

```
TSharedRef<IDetailCustomization> FContextualAnimNotifySectionDetailCustom::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FContextualAnimNotifySectionDetailCustom>()
```

<a id="sym-212496"></a>

## FContextualAnimNotifySectionDetailCustom::CustomizeDetails

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/DetailCustomizations/ContextualAnimNotifySectionDetailCustom.cpp, строка 17 · function

```
void FContextualAnimNotifySectionDetailCustom::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–48

```
19 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectList;
20 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectList)
21 Вызывает check(ObjectList.Num() > 0)
23 Записывает в Section значение Cast<UContextualAnimMovieSceneNotifySection>(ObjectList[0].Get())
24 Вызывает check(Section.IsValid())
27 Если (const FAnimNotifyEvent* NotifyEvent = Section->GetAnimNotifyEvent())
29   Объявляет — UObject* NotifyObject = nullptr;
30   Если (NotifyEvent->Notify)
32     Записывает в NotifyObject значение NotifyEvent->Notify
34   Иначе
36     Записывает в NotifyObject значение NotifyEvent->NotifyStateClass
39   Если (NotifyObject)
41     Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(TEXT("Notify"), FText::GetEmpty(), ECategoryPriority::Variable);
43     Объявляет — TArray<UObject*> ExternalObjects = { NotifyObject };
44     Объявляет — IDetailPropertyRow* PropertyRow = Category.AddExternalObjects(ExternalObjects);
45     Вызывает PropertyRow->ShouldAutoExpand(true)
```

<a id="sym-212497"></a>

## FContextualAnimSceneAssetDetailCustom::MakeInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/DetailCustomizations/ContextualAnimSceneAssetDetailCustom.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FContextualAnimSceneAssetDetailCustom::MakeInstance(TSharedRef<FContextualAnimViewModel> ViewModelRef)
```

AST · строки 13–16

```
15 Возвращает MakeShared<FContextualAnimSceneAssetDetailCustom>(ViewModelRef)
```

<a id="sym-212498"></a>

## FContextualAnimSceneAssetDetailCustom::FContextualAnimSceneAssetDetailCustom

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/DetailCustomizations/ContextualAnimSceneAssetDetailCustom.cpp, строка 18 · function

```
FContextualAnimSceneAssetDetailCustom::FContextualAnimSceneAssetDetailCustom(TSharedRef<FContextualAnimViewModel> ViewModelRef)
```

AST · строки 18–22

```
19 Инициализирует — : ViewModelPtr(ViewModelRef)
20 Пустое тело функции.
```

<a id="sym-212499"></a>

## FContextualAnimSceneAssetDetailCustom::CustomizeDetails

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/DetailCustomizations/ContextualAnimSceneAssetDetailCustom.cpp, строка 24 · function

```
void FContextualAnimSceneAssetDetailCustom::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 24–177

```
26 Вызывает check(ViewModelPtr.IsValid())
27 Объявляет — TSharedPtr<FContextualAnimViewModel> ViewModel = ViewModelPtr.Pin();
29 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectList;
30 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectList)
31 Вызывает check(ObjectList.Num() > 0)
33 Объявляет — const UContextualAnimSceneAsset* SceneAsset = Cast<const UContextualAnimSceneAsset>(ObjectList[0].Get());
34 Вызывает check(SceneAsset)
36 Объявляет — IDetailCategoryBuilder& SettingsCategory = DetailBuilder.EditCategory(TEXT("Settings"));
37 Вызывает SettingsCategory.SetSortOrder(0)
40 Операция — SettingsCategory.AddCustomRow(FText::GetEmpty()) .ValueContent() .VAlign(VAlign_Center) .MaxDesiredWidth(250) [ SNew(SButton).Text(LOCTEXT("UpdateRolesPointsLabel", "Update Roles")) .OnClicked_Lambda([ViewModel]() { const FText DialogMsg = LOCTEXT("UpdateRolesPointsDialog", "Updating the roles will remove any tracks for roles that don't exist in your Roles Asset. Are you sure you want to continue?"); if (FMessageDialog::Open(EAppMsgType::YesNo, DialogMsg) == EAppReturnType::Yes) { ViewModel->UpdateRoles(); } return FReply::Handled(); }) ]
58 Объявляет — IDetailCategoryBuilder& PreviewCategory = DetailBuilder.EditCategory(TEXT("Preview"));
59 Вызывает PreviewCategory.SetSortOrder(1)
61 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(TEXT("Defaults"));
62 Вызывает Category.SetCategoryVisibility(false)
64 Объявляет — const int32 SectionIdx = ViewModel->GetDetailsSectionIdx();
65 Если (const FContextualAnimSceneSection* Section = SceneAsset->GetSection(SectionIdx))
68   Объявляет — IDetailCategoryBuilder& CurrentSectionCategory = DetailBuilder.EditCategory(TEXT("Active Section"));
71   Объявляет — TSharedPtr<IPropertyHandle> SectionsPropertyHandle = DetailBuilder.GetProperty(FName(TEXT("Sections")));
72   Вызывает SectionsPropertyHandle->MarkHiddenByCustomization()
75   Объявляет — TSharedRef<IPropertyHandle> SectionPropertyHandle = SectionsPropertyHandle->GetChildHandle(SectionIdx).ToSharedRef();
78   Вызывает CurrentSectionCategory.AddProperty(SectionPropertyHandle->GetChildHandle(FName(TEXT("Name"))).ToSharedRef())
79   Вызывает CurrentSectionCategory.AddProperty(SectionPropertyHandle->GetChildHandle(FName(TEXT("WarpPointDefinitions"))).ToSharedRef())
80   Вызывает CurrentSectionCategory.AddProperty(SectionPropertyHandle->GetChildHandle(FName(TEXT("bSyncAnimations"))).ToSharedRef())
83   Операция — CurrentSectionCategory.AddCustomRow(FText::GetEmpty()) .ValueContent() .VAlign(VAlign_Center) .MaxDesiredWidth(250) [ SNew(SButton).Text(LOCTEXT("UpdateWarpPointsLabel", "Update Warp Points")) .OnClicked_Lambda([ViewModel]() { const FText DialogMsg = LOCTEXT("RefreshWarpPointsDialog", "Warp Points should be updated while previewing the scene with the meshes the animations where originally authored for. Are you sure you want to continue?"); if (FMessageDialog::Open(EAppMsgType::YesNo, DialogMsg) == EAppReturnType::Yes) { ViewModel->CacheWarpPoints(); } return FReply::Handled(); }) ]
102   Операция — CurrentSectionCategory.AddCustomRow(FText::GetEmpty()) .ValueContent() .VAlign(VAlign_Center) .MaxDesiredWidth(250) [ SNew(SButton).Text(LOCTEXT("RemoveSectionButtonLabel", "Remove Section")) .OnClicked_Lambda([ViewModel, SectionIdx]() { if (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveSectionDialog", "Are you sure you want to remove this Section?")) == EAppReturnType::Yes) { ViewModel->RemoveSection(SectionIdx); } return FReply::Handled(); }) ]
120   Объявляет — const int32 AnimSetIdx = ViewModel->GetDetailsAnimSetIdx();
121   Если (const FContextualAnimSet* AnimSet = Section->GetAnimSet(AnimSetIdx))
124     Объявляет — IDetailCategoryBuilder& CurrentAnimSetCategory = DetailBuilder.EditCategory(TEXT("Active AnimSet"));
127     Объявляет — TSharedPtr<IPropertyHandle> AnimSetArrayPropertyHandle = SectionPropertyHandle->GetChildHandle(FName(TEXT("AnimSets")));
130     Объявляет — TSharedRef<IPropertyHandle> AnimSetPropertyHandle = AnimSetArrayPropertyHandle->GetChildHandle(AnimSetIdx).ToSharedRef();
133     Вызывает CurrentAnimSetCategory.AddProperty(AnimSetPropertyHandle->GetChildHandle(FName(TEXT("Name"))).ToSharedRef())
134     Вызывает CurrentAnimSetCategory.AddProperty(AnimSetPropertyHandle->GetChildHandle(FName(TEXT("RandomWeight"))).ToSharedRef())
137     Операция — CurrentAnimSetCategory.AddCustomRow(FText::GetEmpty()) .ValueContent() .VAlign(VAlign_Center) .MaxDesiredWidth(250) [ SNew(SButton).Text(LOCTEXT("RemoveAnimSetButtonLabel", "Remove AnimSet")) .OnClicked_Lambda([ViewModel, SectionIdx, AnimSetIdx]() { if (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveAnimSetDialog", "Are you sure you want to remove this AnimSet?")) == EAppReturnType::Yes) { ViewModel->RemoveAnimSet(SectionIdx, AnimSetIdx); } return FReply::Handled(); }) ]
155     Если (const FContextualAnimTrack* SelectedAnimTrack = ViewModel->GetSelectedAnimTrack())
158       Объявляет — IDetailCategoryBuilder& AnimTrackCategory = DetailBuilder.EditCategory(TEXT("Selected AnimTrack"));
161       Объявляет — TSharedPtr<IPropertyHandle> TracksPropertyHandle = AnimSetPropertyHandle->GetChildHandle(FName(TEXT("Tracks")));
164       Объявляет — TSharedRef<IPropertyHandle> AnimTrackPropertyHandle = TracksPropertyHandle->GetChildHandle(SelectedAnimTrack->AnimTrackIdx).ToSharedRef();
165       Вызывает AnimTrackPropertyHandle->MarkHiddenByCustomization()
168       Объявляет — uint32 AnimTrackChildren = 0;
169       Вызывает AnimTrackPropertyHandle->GetNumChildren(AnimTrackChildren)
170       Цикл — for (uint32 Index = 0; Index < AnimTrackChildren; ++Index)
172         Вызывает AnimTrackCategory.AddProperty(AnimTrackPropertyHandle->GetChildHandle(Index).ToSharedRef())
```

<a id="sym-212500"></a>

## FContextualAnimSceneAssetDetailCustom::CustomizeDetails::__anonbac3e7c60102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/DetailCustomizations/ContextualAnimSceneAssetDetailCustom.cpp, строка 47 · function

```
FContextualAnimSceneAssetDetailCustom::CustomizeDetails::__anonbac3e7c60102()
```

Лямбда AST · строки 47–55

```
46 Захват лямбды — [ViewModel]
48 Объявляет — const FText DialogMsg = LOCTEXT("UpdateRolesPointsDialog", "Updating the roles will remove any tracks for roles that don't exist in your Roles Asset. Are you sure you want to continue?");
49 Если (FMessageDialog::Open(EAppMsgType::YesNo, DialogMsg) == EAppReturnType::Yes)
51   Вызывает ViewModel->UpdateRoles()
54 Возвращает FReply::Handled()
```

<a id="sym-212501"></a>

## FContextualAnimSceneAssetDetailCustom::CustomizeDetails::__anonbac3e7c60202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/DetailCustomizations/ContextualAnimSceneAssetDetailCustom.cpp, строка 90 · function

```
FContextualAnimSceneAssetDetailCustom::CustomizeDetails::__anonbac3e7c60202()
```

Лямбда AST · строки 90–98

```
89 Захват лямбды — [ViewModel]
91 Объявляет — const FText DialogMsg = LOCTEXT("RefreshWarpPointsDialog", "Warp Points should be updated while previewing the scene with the meshes the animations where originally authored for. Are you sure you want to continue?");
92 Если (FMessageDialog::Open(EAppMsgType::YesNo, DialogMsg) == EAppReturnType::Yes)
94   Вызывает ViewModel->CacheWarpPoints()
97 Возвращает FReply::Handled()
```

<a id="sym-212502"></a>

## FContextualAnimSceneAssetDetailCustom::CustomizeDetails::__anonbac3e7c60302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/DetailCustomizations/ContextualAnimSceneAssetDetailCustom.cpp, строка 109 · function

```
FContextualAnimSceneAssetDetailCustom::CustomizeDetails::__anonbac3e7c60302()
```

Лямбда AST · строки 109–116

```
108 Захват лямбды — [ViewModel, SectionIdx]
110 Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveSectionDialog", "Are you sure you want to remove this Section?")) == EAppReturnType::Yes)
112   Вызывает ViewModel->RemoveSection(SectionIdx)
115 Возвращает FReply::Handled()
```

<a id="sym-212503"></a>

## FContextualAnimSceneAssetDetailCustom::CustomizeDetails::__anonbac3e7c60402

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/DetailCustomizations/ContextualAnimSceneAssetDetailCustom.cpp, строка 144 · function

```
FContextualAnimSceneAssetDetailCustom::CustomizeDetails::__anonbac3e7c60402()
```

Лямбда AST · строки 144–151

```
143 Захват лямбды — [ViewModel, SectionIdx, AnimSetIdx]
145 Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveAnimSetDialog", "Are you sure you want to remove this AnimSet?")) == EAppReturnType::Yes)
147   Вызывает ViewModel->RemoveAnimSet(SectionIdx, AnimSetIdx)
150 Возвращает FReply::Handled()
```

<a id="sym-212504"></a>

## SContextualAnimAssetBrowser::Construct

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimAssetBrowser.cpp, строка 11 · function

```
void SContextualAnimAssetBrowser::Construct(const FArguments & InArgs)
```

AST · строки 11–46

```
13 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(AssetBrowserBox, SBox) ] ]
22 Объявляет — FAssetPickerConfig AssetPickerConfig;
23 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UAnimMontage::StaticClass()->GetClassPathName())
24 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetSelected::CreateSP(this, &SContextualAnimAssetBrowser::OnAssetDoubleClicked)
26 Записывает в AssetPickerConfig.bAllowNullSelection значение false
27 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
28 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SContextualAnimAssetBrowser::OnShouldFilterAsset)
29 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
30 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
33 Объявляет — UObject* AnimSequenceDefaultObject = UAnimSequence::StaticClass()->GetDefaultObject();
34 Объявляет — FAssetRegistryTagsContextData TagsContext(AnimSequenceDefaultObject, EAssetRegistryTagsCaller::Uncategorized);
35 Вызывает AnimSequenceDefaultObject->GetAssetRegistryTags(TagsContext)
36 Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
38   Вызывает AssetPickerConfig.HiddenColumnNames.Add(TagPair.Key.ToString())
42 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Class"))
44 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
45 Вызывает AssetBrowserBox->SetContent(ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig))
```

<a id="sym-212505"></a>

## SContextualAnimAssetBrowser::OnAssetDoubleClicked

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimAssetBrowser.cpp, строка 48 · function

```
void SContextualAnimAssetBrowser::OnAssetDoubleClicked(const FAssetData & AssetData)
```

AST · строки 48–57

```
50 Если (!AssetData.GetAsset())
52   Завершает вызов без значения
```

<a id="sym-212506"></a>

## SContextualAnimAssetBrowser::OnShouldFilterAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimAssetBrowser.cpp, строка 59 · function

```
bool SContextualAnimAssetBrowser::OnShouldFilterAsset(const FAssetData & AssetData)
```

AST · строки 59–67

```
61 Если (!AssetData.GetClass()->IsChildOf(UAnimMontage::StaticClass()))
63   Возвращает true
66 Возвращает false
```

<a id="sym-212507"></a>

## SContextualAnimNewAnimSetDialog::Construct

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimNewAnimSetDialog.cpp, строка 17 · function

```
void SContextualAnimNewAnimSetDialog::Construct(const FArguments & InArgs,const TSharedRef<FContextualAnimViewModel> & InViewModel)
```

AST · строки 17–81

```
19 Записывает в WeakViewModel значение InViewModel
21 Записывает в WidgetStruct значение MakeShared<FStructOnScope>(FContextualAnimNewAnimSetParams::StaticStruct())
22 Объявляет — FContextualAnimNewAnimSetParams* Params = (FContextualAnimNewAnimSetParams*)WidgetStruct->GetStructMemory();
24 Объявляет — const TArray<FName> Roles = InViewModel->GetSceneAsset()->GetRoles();
25 Перебор — for (FName Role : Roles)
27   Объявляет — FContextualAnimNewAnimSetData Entry;
28   Записывает в Entry.RoleName значение Role
29   Вызывает Params->Data.Add(Entry)
32 Объявляет — FDetailsViewArgs Args;
33 Записывает в Args.bHideSelectionTip значение true
34 Записывает в Args.bAllowSearch значение false
35 Записывает в Args.bAllowFavoriteSystem значение false
37 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
38 Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = PropertyModule.CreateStructureDetailView(Args, FStructureDetailsViewArgs(), WidgetStruct);
40 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("NewAnimSetTitle", "Add New AnimSet")) .SupportsMinimize(false) .SupportsMaximize(false) .ClientSize(FVector2D(500, 400)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) .Padding(3) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SContextualAnimNewAnimSetDialog::OnButtonClick, EAppReturnType::Ok) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SContextualAnimNewAnimSetDialog::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-212508"></a>

## SContextualAnimNewAnimSetDialog::OnButtonClick

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimNewAnimSetDialog.cpp, строка 84 · function

```
FReply SContextualAnimNewAnimSetDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 84–99

```
86 Записывает в UserResponse значение ButtonID
88 Если (ButtonID == EAppReturnType::Ok)
90   Объявляет — FContextualAnimNewAnimSetParams* Params = (FContextualAnimNewAnimSetParams*) WidgetStruct->GetStructMemory();
91   Вызывает check(Params)
93   Вызывает WeakViewModel.Pin()->AddNewAnimSet(*Params)
96 Вызывает RequestDestroyWindow()
98 Возвращает FReply::Handled()
```

<a id="sym-212509"></a>

## SContextualAnimNewAnimSetDialog::Show

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimNewAnimSetDialog.cpp, строка 101 · function

```
EAppReturnType::Type SContextualAnimNewAnimSetDialog::Show()
```

AST · строки 101–105

```
103 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
104 Возвращает UserResponse
```

<a id="sym-212510"></a>

## SContextualAnimViewport::Construct

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 20 · function

```
void SContextualAnimViewport::Construct(const FArguments & InArgs,const FContextualAnimViewportRequiredArgs & InRequiredArgs)
```

AST · строки 20–159

```
22 Записывает в PreviewScenePtr значение InRequiredArgs.PreviewScene
23 Записывает в AssetEditorToolkitPtr значение InRequiredArgs.AssetEditorToolkit
25 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .AddMetaData<FTagMetaData>(TEXT("AnimationTools.Viewport")) )
31 Объявляет — auto GetNotificationText = [this]() { return LOCTEXT("MeshToSceneChangeConfirmText", "Apply changes to the transform of the actor in the scene?"); };
36 Объявляет — auto GetNotificationVisibility = [this]() { return EVisibility::Hidden; };
41 Объявляет — auto ApplyChanges = [this]() { return FReply::Handled(); };
46 Объявляет — auto CancelChanges = [this]() { return FReply::Handled(); };
51 Операция — ViewportOverlay->AddSlot() [ SNew(SVerticalBox) .Visibility_Lambda(GetNotificationVisibility) + SVerticalBox::Slot() .FillHeight(1) [ SNew(SOverlay) + SOverlay::Slot() .Padding(8) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("AnimViewport.Notification.Warning")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) .ToolTipText_Lambda(GetNotificationText) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda(GetNotificationText) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ToolTipText_Lambda(GetNotificationText) .OnClicked_Lambda(ApplyChanges) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Pencil) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(LOCTEXT("ApplyButtonText", "Apply")) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "FlatButton.Danger") .ToolTipText(LOCTEXT("DiscardMeshToSceneChangeToolTip", "Discard changes to the transform of the actor in the scene.")) .OnClicked_Lambda(CancelChanges) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Times) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(LOCTEXT("CancelButtonText", "Cancel")) ] ] ] ] ] ] ]
```

<a id="sym-212511"></a>

## SContextualAnimViewport::Construct::__anon565289cf0102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 32 · function

```
SContextualAnimViewport::Construct::__anon565289cf0102()
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [this]
33 Возвращает LOCTEXT("MeshToSceneChangeConfirmText", "Apply changes to the transform of the actor in the scene?")
```

<a id="sym-212512"></a>

## SContextualAnimViewport::Construct::__anon565289cf0202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 37 · function

```
SContextualAnimViewport::Construct::__anon565289cf0202()
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [this]
38 Возвращает EVisibility::Hidden
```

<a id="sym-212513"></a>

## SContextualAnimViewport::Construct::__anon565289cf0302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 42 · function

```
SContextualAnimViewport::Construct::__anon565289cf0302()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [this]
43 Возвращает FReply::Handled()
```

<a id="sym-212514"></a>

## SContextualAnimViewport::Construct::__anon565289cf0402

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 47 · function

```
SContextualAnimViewport::Construct::__anon565289cf0402()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [this]
48 Возвращает FReply::Handled()
```

<a id="sym-212515"></a>

## SContextualAnimViewport::OnGetViewportBorderBrush

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 161 · function

```
const FSlateBrush * SContextualAnimViewport::OnGetViewportBorderBrush() const
```

AST · строки 161–170

```
164 Если (AssetEditorToolkitPtr.Pin()->IsSimulateModeActive())
166   Возвращает FContextualAnimEditorStyle::Get().GetBrush("ContextualAnimEditor.Viewport.Border")
169 Возвращает nullptr
```

<a id="sym-212516"></a>

## SContextualAnimViewport::OnGetViewportBorderColorAndOpacity

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 172 · function

```
FSlateColor SContextualAnimViewport::OnGetViewportBorderColorAndOpacity() const
```

AST · строки 172–175

```
174 Возвращает FLinearColor::Yellow
```

<a id="sym-212517"></a>

## SContextualAnimViewport::BindCommands

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 177 · function

```
void SContextualAnimViewport::BindCommands()
```

AST · строки 177–247

```
179 Вызывает SEditorViewport::BindCommands()
181 Объявляет — const FContextualAnimAssetEditorCommands& Commands = FContextualAnimAssetEditorCommands::Get();
183 Объявляет — TSharedRef<FContextualAnimViewportClient> ViewportClientRef = ViewportClient.ToSharedRef();
187 Вызывает CommandList->MapAction( Commands.ShowIKTargetsDrawAll, FExecuteAction::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::SetIKTargetsDrawMode, EMultiOptionDrawMode::All), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::IsIKTargetsDrawModeSet, EMultiOptionDrawMode::All))
193 Вызывает CommandList->MapAction( Commands.ShowIKTargetsDrawSelected, FExecuteAction::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::SetIKTargetsDrawMode, EMultiOptionDrawMode::Single), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::IsIKTargetsDrawModeSet, EMultiOptionDrawMode::Single))
199 Вызывает CommandList->MapAction( Commands.ShowIKTargetsDrawNone, FExecuteAction::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::SetIKTargetsDrawMode, EMultiOptionDrawMode::None), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::IsIKTargetsDrawModeSet, EMultiOptionDrawMode::None))
208 Вызывает CommandList->MapAction( Commands.ShowSelectionCriteriaAllSets, FExecuteAction::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::SetSelectionCriteriaDrawMode, EMultiOptionDrawMode::All), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::IsSelectionCriteriaDrawModeSet, EMultiOptionDrawMode::All))
214 Вызывает CommandList->MapAction( Commands.ShowSelectionCriteriaActiveSet, FExecuteAction::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::SetSelectionCriteriaDrawMode, EMultiOptionDrawMode::Single), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::IsSelectionCriteriaDrawModeSet, EMultiOptionDrawMode::Single))
220 Вызывает CommandList->MapAction( Commands.ShowSelectionCriteriaNone, FExecuteAction::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::SetSelectionCriteriaDrawMode, EMultiOptionDrawMode::None), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::IsSelectionCriteriaDrawModeSet, EMultiOptionDrawMode::None))
229 Вызывает CommandList->MapAction( Commands.ShowEntryPosesAllSets, FExecuteAction::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::SetEntryPosesDrawMode, EMultiOptionDrawMode::All), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::IsEntryPosesDrawModeSet, EMultiOptionDrawMode::All))
235 Вызывает CommandList->MapAction( Commands.ShowEntryPosesActiveSet, FExecuteAction::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::SetEntryPosesDrawMode, EMultiOptionDrawMode::Single), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::IsEntryPosesDrawModeSet, EMultiOptionDrawMode::Single))
241 Вызывает CommandList->MapAction( Commands.ShowEntryPosesNone, FExecuteAction::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::SetEntryPosesDrawMode, EMultiOptionDrawMode::None), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClientRef, &FContextualAnimViewportClient::IsEntryPosesDrawModeSet, EMultiOptionDrawMode::None))
```

<a id="sym-212518"></a>

## SContextualAnimViewport::MakeEditorViewportClient

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 249 · function

```
TSharedRef<FEditorViewportClient> SContextualAnimViewport::MakeEditorViewportClient()
```

AST · строки 249–258

```
251 Записывает в ViewportClient значение MakeShared<FContextualAnimViewportClient>(PreviewScenePtr.Pin().ToSharedRef(), SharedThis(this), AssetEditorToolkitPtr.Pin().ToSharedRef())
252 Записывает в ViewportClient->ViewportType значение LVT_Perspective
253 Записывает в ViewportClient->bSetListenerPosition значение false
254 Вызывает ViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
255 Вызывает ViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
257 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-212519"></a>

## SContextualAnimViewport::BuildViewportToolbar

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 260 · function

```
TSharedPtr<SWidget> SContextualAnimViewport::BuildViewportToolbar()
```

AST · строки 260–263

```
262 Возвращает SAssignNew(ViewportToolbar, SContextualAnimViewportToolBar, SharedThis(this))
```

<a id="sym-212520"></a>

## SContextualAnimViewport::GetViewportWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 265 · function

```
TSharedRef<SEditorViewport> SContextualAnimViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает SharedThis(this)
```

<a id="sym-212521"></a>

## SContextualAnimViewport::GetExtenders

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 270 · function

```
TSharedPtr<FExtender> SContextualAnimViewport::GetExtenders() const
```

AST · строки 270–274

```
272 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
273 Возвращает Result
```

<a id="sym-212522"></a>

## SContextualAnimViewport::OnFloatingButtonClicked

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewport.cpp, строка 276 · function

```
void SContextualAnimViewport::OnFloatingButtonClicked()
```

AST · строки 276–278

```
277 Пустое тело функции.
```

<a id="sym-212523"></a>

## SContextualAnimViewportToolBar::Construct

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewportToolbar.cpp, строка 11 · function

```
void SContextualAnimViewportToolBar::Construct(const FArguments & InArgs,TSharedPtr<SContextualAnimViewport> InViewport)
```

AST · строки 11–14

```
13 Вызывает SCommonEditorViewportToolbarBase::Construct(SCommonEditorViewportToolbarBase::FArguments().AddRealtimeButton(false).PreviewProfileController(MakeShared<FPreviewProfileController>()), InViewport)
```

<a id="sym-212524"></a>

## SContextualAnimViewportToolBar::GenerateShowMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewportToolbar.cpp, строка 16 · function

```
TSharedRef<SWidget> SContextualAnimViewportToolBar::GenerateShowMenu() const
```

AST · строки 16–78

```
18 Вызывает GetInfoProvider().OnFloatingButtonClicked()
20 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
22 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
23 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
25 Вызывает ShowMenuBuilder.AddSubMenu( LOCTEXT("ShowMenu_IKTargetsDrawSubMenu", "IK Targets"), LOCTEXT("ShowMenu_IKTargetsDrawSubMenuToolTip", "IK Targets Drawing Options"), FNewMenuDelegate::CreateLambda([](FMenuBuilder& SubMenuBuilder) { const FContextualAnimAssetEditorCommands& Commands = FContextualAnimAssetEditorCommands::Get(); SubMenuBuilder.BeginSection("IKTargets", LOCTEXT("ShowMenu_IKTargetsLabel", "IK Targets")); { SubMenuBuilder.AddMenuEntry(Commands.ShowIKTargetsDrawSelected); SubMenuBuilder.AddMenuEntry(Commands.ShowIKTargetsDrawAll); SubMenuBuilder.AddMenuEntry(Commands.ShowIKTargetsDrawNone); } SubMenuBuilder.EndSection(); }) )
42 Вызывает ShowMenuBuilder.AddSubMenu( LOCTEXT("ShowMenu_SelectionCriteriaDrawSubMenu", "Selection Criteria"), LOCTEXT("ShowMenu_SelectionCriteriaDrawSubMenuToolTip", "Selection Criteria Drawing Options"), FNewMenuDelegate::CreateLambda([](FMenuBuilder& SubMenuBuilder) { const FContextualAnimAssetEditorCommands& Commands = FContextualAnimAssetEditorCommands::Get(); SubMenuBuilder.BeginSection("Selection Criteria", LOCTEXT("ShowMenu_SelectionCriteriaLabel", "Selection Criteria")); { SubMenuBuilder.AddMenuEntry(Commands.ShowSelectionCriteriaActiveSet); SubMenuBuilder.AddMenuEntry(Commands.ShowSelectionCriteriaAllSets); SubMenuBuilder.AddMenuEntry(Commands.ShowSelectionCriteriaNone); } SubMenuBuilder.EndSection(); }) )
59 Вызывает ShowMenuBuilder.AddSubMenu( LOCTEXT("ShowMenu_EntryPosesDrawSubMenu", "Entry Poses"), LOCTEXT("ShowMenu_EntryPosesDrawSubMenuToolTip", "Entry Poses Drawing Options"), FNewMenuDelegate::CreateLambda([](FMenuBuilder& SubMenuBuilder) { const FContextualAnimAssetEditorCommands& Commands = FContextualAnimAssetEditorCommands::Get(); SubMenuBuilder.BeginSection("Entry Poses", LOCTEXT("ShowMenu_EntryPosesLabel", "Entry Poses")); { SubMenuBuilder.AddMenuEntry(Commands.ShowEntryPosesActiveSet); SubMenuBuilder.AddMenuEntry(Commands.ShowEntryPosesAllSets); SubMenuBuilder.AddMenuEntry(Commands.ShowEntryPosesNone); } SubMenuBuilder.EndSection(); }) )
77 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-212525"></a>

## SContextualAnimViewportToolBar::GenerateShowMenu::__anon4330f9620102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewportToolbar.cpp, строка 29 · function

```
SContextualAnimViewportToolBar::GenerateShowMenu::__anon4330f9620102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 29–39

```
28 Захват лямбды — []
30 Объявляет — const FContextualAnimAssetEditorCommands& Commands = FContextualAnimAssetEditorCommands::Get();
32 Вызывает SubMenuBuilder.BeginSection("IKTargets", LOCTEXT("ShowMenu_IKTargetsLabel", "IK Targets"))
34 Вызывает SubMenuBuilder.AddMenuEntry(Commands.ShowIKTargetsDrawSelected)
35 Вызывает SubMenuBuilder.AddMenuEntry(Commands.ShowIKTargetsDrawAll)
36 Вызывает SubMenuBuilder.AddMenuEntry(Commands.ShowIKTargetsDrawNone)
38 Вызывает SubMenuBuilder.EndSection()
```

<a id="sym-212526"></a>

## SContextualAnimViewportToolBar::GenerateShowMenu::__anon4330f9620202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewportToolbar.cpp, строка 46 · function

```
SContextualAnimViewportToolBar::GenerateShowMenu::__anon4330f9620202(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 46–56

```
45 Захват лямбды — []
47 Объявляет — const FContextualAnimAssetEditorCommands& Commands = FContextualAnimAssetEditorCommands::Get();
49 Вызывает SubMenuBuilder.BeginSection("Selection Criteria", LOCTEXT("ShowMenu_SelectionCriteriaLabel", "Selection Criteria"))
51 Вызывает SubMenuBuilder.AddMenuEntry(Commands.ShowSelectionCriteriaActiveSet)
52 Вызывает SubMenuBuilder.AddMenuEntry(Commands.ShowSelectionCriteriaAllSets)
53 Вызывает SubMenuBuilder.AddMenuEntry(Commands.ShowSelectionCriteriaNone)
55 Вызывает SubMenuBuilder.EndSection()
```

<a id="sym-212527"></a>

## SContextualAnimViewportToolBar::GenerateShowMenu::__anon4330f9620302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Private/SContextualAnimViewportToolbar.cpp, строка 63 · function

```
SContextualAnimViewportToolBar::GenerateShowMenu::__anon4330f9620302(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 63–73

```
62 Захват лямбды — []
64 Объявляет — const FContextualAnimAssetEditorCommands& Commands = FContextualAnimAssetEditorCommands::Get();
66 Вызывает SubMenuBuilder.BeginSection("Entry Poses", LOCTEXT("ShowMenu_EntryPosesLabel", "Entry Poses"))
68 Вызывает SubMenuBuilder.AddMenuEntry(Commands.ShowEntryPosesActiveSet)
69 Вызывает SubMenuBuilder.AddMenuEntry(Commands.ShowEntryPosesAllSets)
70 Вызывает SubMenuBuilder.AddMenuEntry(Commands.ShowEntryPosesNone)
72 Вызывает SubMenuBuilder.EndSection()
```

<a id="sym-212528"></a>

## FContextualAnimAssetEditorCommands::FContextualAnimAssetEditorCommands

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorCommands.h, строка 11 · function

```
FContextualAnimAssetEditorCommands::FContextualAnimAssetEditorCommands()
```

AST · строки 11–14

```
12 Инициализирует — : TCommands<FContextualAnimAssetEditorCommands>(TEXT("ContextualAnimAssetEditor"), NSLOCTEXT("Contexts", "ContextualAnim", "Contextual Anim"), NAME_None, FAppStyle::GetAppStyleSetName())
13 Пустое тело функции.
```

<a id="sym-212529"></a>

## FContextualAnimAssetEditorCommands::RegisterCommands

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorCommands.h, строка 16 · prototype

```
void FContextualAnimAssetEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0213.md#sym-212250)

<a id="sym-212530"></a>

## FContextualAnimAssetEditorToolkit::FContextualAnimAssetEditorToolkit

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 22 · prototype

```
FContextualAnimAssetEditorToolkit::FContextualAnimAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0213.md#sym-212251)

<a id="sym-212531"></a>

## FContextualAnimAssetEditorToolkit::~FContextualAnimAssetEditorToolkit

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 23 · prototype

```
FContextualAnimAssetEditorToolkit::~FContextualAnimAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0213.md#sym-212252)

<a id="sym-212532"></a>

## FContextualAnimAssetEditorToolkit::InitAssetEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 25 · prototype

```
void FContextualAnimAssetEditorToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UContextualAnimSceneAsset * SceneAsset)
```

[Разбор связанной реализации](symbols-0213.md#sym-212255)

<a id="sym-212533"></a>

## FContextualAnimAssetEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 27 · prototype

```
void FContextualAnimAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0213.md#sym-212269)

<a id="sym-212534"></a>

## FContextualAnimAssetEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 28 · prototype

```
void FContextualAnimAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0213.md#sym-212270)

<a id="sym-212535"></a>

## FContextualAnimAssetEditorToolkit::GetToolkitFName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 29 · prototype

```
FName FContextualAnimAssetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212271)

<a id="sym-212536"></a>

## FContextualAnimAssetEditorToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 30 · prototype

```
FText FContextualAnimAssetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212272)

<a id="sym-212537"></a>

## FContextualAnimAssetEditorToolkit::GetToolkitName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 31 · prototype

```
FText FContextualAnimAssetEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212273)

<a id="sym-212538"></a>

## FContextualAnimAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 32 · prototype

```
FLinearColor FContextualAnimAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212274)

<a id="sym-212539"></a>

## FContextualAnimAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 33 · prototype

```
FString FContextualAnimAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212275)

<a id="sym-212540"></a>

## FContextualAnimAssetEditorToolkit::GetSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 35 · prototype

```
UContextualAnimSceneAsset * FContextualAnimAssetEditorToolkit::GetSceneAsset() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212253)

<a id="sym-212541"></a>

## FContextualAnimAssetEditorToolkit::GetViewModel

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 36 · function

```
FContextualAnimViewModel * FContextualAnimAssetEditorToolkit::GetViewModel() const
```

Возвращает результат ViewModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает ViewModel.Get()
```

<a id="sym-212542"></a>

## FContextualAnimAssetEditorToolkit::ResetPreviewScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 38 · prototype

```
void FContextualAnimAssetEditorToolkit::ResetPreviewScene()
```

[Разбор связанной реализации](symbols-0213.md#sym-212254)

<a id="sym-212543"></a>

## FContextualAnimAssetEditorToolkit::ToggleSimulateMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 39 · prototype

```
void FContextualAnimAssetEditorToolkit::ToggleSimulateMode()
```

[Разбор связанной реализации](symbols-0213.md#sym-212257)

<a id="sym-212544"></a>

## FContextualAnimAssetEditorToolkit::IsSimulateModeActive

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 40 · prototype

```
bool FContextualAnimAssetEditorToolkit::IsSimulateModeActive() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212258)

<a id="sym-212545"></a>

## FContextualAnimAssetEditorToolkit::CanMakeEdits

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 45 · prototype

```
bool FContextualAnimAssetEditorToolkit::CanMakeEdits() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212259)

<a id="sym-212546"></a>

## FContextualAnimAssetEditorToolkit::SpawnTab_Viewport

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 47 · prototype

```
TSharedRef<SDockTab> FContextualAnimAssetEditorToolkit::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0213.md#sym-212276)

<a id="sym-212547"></a>

## FContextualAnimAssetEditorToolkit::SpawnTab_AssetDetails

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 48 · prototype

```
TSharedRef<SDockTab> FContextualAnimAssetEditorToolkit::SpawnTab_AssetDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0213.md#sym-212278)

<a id="sym-212548"></a>

## FContextualAnimAssetEditorToolkit::SpawnTab_Timeline

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 49 · prototype

```
TSharedRef<SDockTab> FContextualAnimAssetEditorToolkit::SpawnTab_Timeline(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0213.md#sym-212277)

<a id="sym-212549"></a>

## FContextualAnimAssetEditorToolkit::SpawnTab_AssetBrowser

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 50 · prototype

```
TSharedRef<SDockTab> FContextualAnimAssetEditorToolkit::SpawnTab_AssetBrowser(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0213.md#sym-212279)

<a id="sym-212550"></a>

## FContextualAnimAssetEditorToolkit::SpawnTab_PreviewSettings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 51 · prototype

```
TSharedRef<SDockTab> FContextualAnimAssetEditorToolkit::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0213.md#sym-212280)

<a id="sym-212551"></a>

## FContextualAnimAssetEditorToolkit::BindCommands

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 53 · prototype

```
void FContextualAnimAssetEditorToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0213.md#sym-212256)

<a id="sym-212552"></a>

## FContextualAnimAssetEditorToolkit::ExtendToolbar

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 54 · prototype

```
void FContextualAnimAssetEditorToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0213.md#sym-212260)

<a id="sym-212553"></a>

## FContextualAnimAssetEditorToolkit::FillToolbar

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 55 · prototype

```
void FContextualAnimAssetEditorToolkit::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0213.md#sym-212261)

<a id="sym-212554"></a>

## FContextualAnimAssetEditorToolkit::BuildSectionsMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 57 · prototype

```
TSharedRef<SWidget> FContextualAnimAssetEditorToolkit::BuildSectionsMenu()
```

[Разбор связанной реализации](symbols-0213.md#sym-212262)

<a id="sym-212555"></a>

## FContextualAnimAssetEditorToolkit::BuildAnimSetMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 58 · prototype

```
TSharedRef<SWidget> FContextualAnimAssetEditorToolkit::BuildAnimSetMenu()
```

[Разбор связанной реализации](symbols-0213.md#sym-212264)

<a id="sym-212556"></a>

## FContextualAnimAssetEditorToolkit::ShowNewAnimSetDialog

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 60 · prototype

```
void FContextualAnimAssetEditorToolkit::ShowNewAnimSetDialog()
```

[Разбор связанной реализации](symbols-0213.md#sym-212267)

<a id="sym-212557"></a>

## FContextualAnimAssetEditorToolkit::AddAnimSetToActiveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimAssetEditorToolkit.h, строка 61 · prototype

```
void FContextualAnimAssetEditorToolkit::AddAnimSetToActiveSection()
```

[Разбор связанной реализации](symbols-0213.md#sym-212268)

<a id="sym-212558"></a>

## HSelectionCriterionHitProxy::DECLARE_HIT_PROXY

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 14 · prototype

```
HSelectionCriterionHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-212559"></a>

## HSelectionCriterionHitProxy::HSelectionCriterionHitProxy

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 16 · function

```
HSelectionCriterionHitProxy::HSelectionCriterionHitProxy(FName InRole,int32 InCriterionIdx,int32 InDataIdx,EHitProxyPriority InPriority=HPP_Wireframe)
```

AST · строки 16–22

```
17 Инициализирует — : HHitProxy(InPriority)
19 Записывает в Role значение InRole
20 Записывает в IndexPair.Key значение InCriterionIdx
21 Записывает в IndexPair.Value значение InDataIdx
```

<a id="sym-212560"></a>

## HSelectionCriterionHitProxy::GetMouseCursor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 24 · function

```
EMouseCursor::Type HSelectionCriterionHitProxy::GetMouseCursor()
```

AST · строки 24–24

```
24 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-212561"></a>

## FContextualAnimEdMode::FContextualAnimEdMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 36 · prototype

```
FContextualAnimEdMode::FContextualAnimEdMode()
```

[Разбор связанной реализации](symbols-0213.md#sym-212282)

<a id="sym-212562"></a>

## FContextualAnimEdMode::~FContextualAnimEdMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 37 · prototype

```
FContextualAnimEdMode::~FContextualAnimEdMode()
```

[Разбор связанной реализации](symbols-0213.md#sym-212283)

<a id="sym-212563"></a>

## FContextualAnimEdMode::Tick

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 39 · prototype

```
void FContextualAnimEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0213.md#sym-212284)

<a id="sym-212564"></a>

## FContextualAnimEdMode::Render

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 40 · prototype

```
void FContextualAnimEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0213.md#sym-212285)

<a id="sym-212565"></a>

## FContextualAnimEdMode::DrawHUD

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 41 · prototype

```
void FContextualAnimEdMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0213.md#sym-212286)

<a id="sym-212566"></a>

## FContextualAnimEdMode::HandleClick

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 42 · prototype

```
bool FContextualAnimEdMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0213.md#sym-212288)

<a id="sym-212567"></a>

## FContextualAnimEdMode::StartTracking

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 43 · prototype

```
bool FContextualAnimEdMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0213.md#sym-212290)

<a id="sym-212568"></a>

## FContextualAnimEdMode::EndTracking

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 44 · prototype

```
bool FContextualAnimEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0213.md#sym-212291)

<a id="sym-212569"></a>

## FContextualAnimEdMode::InputDelta

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 45 · prototype

```
bool FContextualAnimEdMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0213.md#sym-212292)

<a id="sym-212570"></a>

## FContextualAnimEdMode::InputKey

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 46 · prototype

```
bool FContextualAnimEdMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0213.md#sym-212293)

<a id="sym-212571"></a>

## FContextualAnimEdMode::AllowWidgetMove

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 47 · prototype

```
bool FContextualAnimEdMode::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-0213.md#sym-212294)

<a id="sym-212572"></a>

## FContextualAnimEdMode::ShouldDrawWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 48 · prototype

```
bool FContextualAnimEdMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212295)

<a id="sym-212573"></a>

## FContextualAnimEdMode::GetWidgetLocation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 49 · prototype

```
FVector FContextualAnimEdMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212298)

<a id="sym-212574"></a>

## FContextualAnimEdMode::GetCustomDrawingCoordinateSystem

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 50 · prototype

```
bool FContextualAnimEdMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0213.md#sym-212296)

<a id="sym-212575"></a>

## FContextualAnimEdMode::GetCustomInputCoordinateSystem

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 51 · prototype

```
bool FContextualAnimEdMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0213.md#sym-212297)

<a id="sym-212576"></a>

## FContextualAnimEdMode::GetHitResultUnderCursor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 53 · prototype

```
bool FContextualAnimEdMode::GetHitResultUnderCursor(FHitResult & OutHitResult,FEditorViewportClient * InViewportClient,const FViewportClick & Click) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212289)

<a id="sym-212577"></a>

## FContextualAnimEdMode::DrawIKTargetsForBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEdMode.h, строка 55 · prototype

```
void FContextualAnimEdMode::DrawIKTargetsForBinding(class FPrimitiveDrawInterface & PDI,const struct FContextualAnimSceneBinding & Binding) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212287)

<a id="sym-212578"></a>

## FContextualAnimEditorStyle::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorStyle.h, строка 13 · prototype

```
void FContextualAnimEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0213.md#sym-212299)

<a id="sym-212579"></a>

## FContextualAnimEditorStyle::Shutdown

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorStyle.h, строка 15 · prototype

```
void FContextualAnimEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0213.md#sym-212300)

<a id="sym-212580"></a>

## FContextualAnimEditorStyle::ReloadTextures

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorStyle.h, строка 18 · prototype

```
void FContextualAnimEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0213.md#sym-212303)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-212581"></a>

## FContextualAnimEditorStyle::Get

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorStyle.h, строка 21 · prototype

```
const ISlateStyle & FContextualAnimEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0213.md#sym-212304)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-212582"></a>

## FContextualAnimEditorStyle::GetStyleSetName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorStyle.h, строка 23 · prototype

```
FName FContextualAnimEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0213.md#sym-212301)

<a id="sym-212583"></a>

## FContextualAnimEditorStyle::Create

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorStyle.h, строка 27 · prototype

```
TSharedRef<class FSlateStyleSet> FContextualAnimEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0213.md#sym-212302)

<a id="sym-212584"></a>

## UContextualAnimNewIKTargetParams::UContextualAnimNewIKTargetParams

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorTypes.h, строка 42 · function

```
UContextualAnimNewIKTargetParams::UContextualAnimNewIKTargetParams(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–42

```
42 Инициализирует — : Super(ObjectInitializer)
42 Пустое тело функции.
```

<a id="sym-212585"></a>

## UContextualAnimNewIKTargetParams::GetSkeleton

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorTypes.h, строка 45 · prototype

```
USkeleton * UContextualAnimNewIKTargetParams::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle=nullptr)
```

[Разбор связанной реализации](symbols-0213.md#sym-212309)

Комментарий исходника

```
~IBoneReferenceSkeletonProvider Interface
```

<a id="sym-212586"></a>

## UContextualAnimNewIKTargetParams::Reset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorTypes.h, строка 47 · prototype

```
void UContextualAnimNewIKTargetParams::Reset(const UContextualAnimSceneAsset & InSceneAsset,const UAnimSequenceBase & InAnimation)
```

[Разбор связанной реализации](symbols-0213.md#sym-212305)

<a id="sym-212587"></a>

## UContextualAnimNewIKTargetParams::HasValidData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorTypes.h, строка 49 · prototype

```
bool UContextualAnimNewIKTargetParams::HasValidData() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212307)

<a id="sym-212588"></a>

## UContextualAnimNewIKTargetParams::GetSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorTypes.h, строка 51 · prototype

```
const UContextualAnimSceneAsset & UContextualAnimNewIKTargetParams::GetSceneAsset() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212308)

<a id="sym-212589"></a>

## UContextualAnimNewIKTargetParams::GetSectionIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorTypes.h, строка 52 · function

```
int32 UContextualAnimNewIKTargetParams::GetSectionIdx() const
```

AST · строки 52–52

```
52 Возвращает SectionIdx
```

<a id="sym-212590"></a>

## UContextualAnimNewIKTargetParams::GetTargetRoleOptions

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimEditorTypes.h, строка 55 · prototype

```
TArray<FString> UContextualAnimNewIKTargetParams::GetTargetRoleOptions() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212311)

<a id="sym-212591"></a>

## UContextualAnimFactory::UContextualAnimFactory

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimFactory.h, строка 15 · prototype

```
UContextualAnimFactory::UContextualAnimFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0213.md#sym-212312)

<a id="sym-212592"></a>

## UContextualAnimFactory::FactoryCreateNew

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimFactory.h, строка 17 · prototype

```
UObject * UContextualAnimFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0213.md#sym-212314)

<a id="sym-212593"></a>

## UContextualAnimFactory::CanCreateNew

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimFactory.h, строка 18 · prototype

```
bool UContextualAnimFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212313)

<a id="sym-212594"></a>

## UContextualAnimMovieSceneNotifySection::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifySection.h, строка 27 · prototype

```
void UContextualAnimMovieSceneNotifySection::Initialize(const FAnimNotifyEvent & NotifyEvent)
```

[Разбор связанной реализации](symbols-0213.md#sym-212316)

Комментарий исходника

```
Initialize this section from the supplied FAnimNotifyEvent. 
Sets the range of the section to match the range of the anim notify and cache the FGuid
```

<a id="sym-212595"></a>

## UContextualAnimMovieSceneNotifySection::GetAnimNotifyEventGuid

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifySection.h, строка 30 · function

```
const FGuid & UContextualAnimMovieSceneNotifySection::GetAnimNotifyEventGuid() const
```

Границы Ctags · строки 30–30

```
30 Возвращает AnimNotifyEventGuid
```

<a id="sym-212596"></a>

## UContextualAnimMovieSceneNotifySection::GetOwnerTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifySection.h, строка 33 · prototype

```
UContextualAnimMovieSceneNotifyTrack * UContextualAnimMovieSceneNotifySection::GetOwnerTrack() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212315)

Комментарий исходника

```
Returns the track owner of this section
```

<a id="sym-212597"></a>

## UContextualAnimMovieSceneNotifySection::GetAnimNotifyState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifySection.h, строка 36 · prototype

```
UAnimNotifyState * UContextualAnimMovieSceneNotifySection::GetAnimNotifyState() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212318)

Комментарий исходника

```
Returns the actual AnimNotifyState this section is representing
```

<a id="sym-212598"></a>

## UContextualAnimMovieSceneNotifySection::GetAnimNotifyEvent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifySection.h, строка 39 · prototype

```
FAnimNotifyEvent * UContextualAnimMovieSceneNotifySection::GetAnimNotifyEvent() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212317)

Комментарий исходника

```
Returns the actual AnimNotifyEvent this section is representing
```

<a id="sym-212599"></a>

## UContextualAnimMovieSceneNotifyTrack::GetViewModel

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 24 · prototype

```
FContextualAnimViewModel & UContextualAnimMovieSceneNotifyTrack::GetViewModel() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212319)

<a id="sym-212600"></a>

## UContextualAnimMovieSceneNotifyTrack::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 30 · prototype

```
void UContextualAnimMovieSceneNotifyTrack::Initialize(UAnimSequenceBase & AnimationRef,const FAnimNotifyTrack & NotifyTrack)
```

[Разбор связанной реализации](symbols-0213.md#sym-212320)

Комментарий исходника

```
Initialize this track from a supplied animation and a notify track 
Adding all the FAnimNotifyEvents as sections in here and setting
```

<a id="sym-212601"></a>

## UContextualAnimMovieSceneNotifyTrack::CreateNewSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 33 · prototype

```
UMovieSceneSection * UContextualAnimMovieSceneNotifyTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0213.md#sym-212322)

Комментарий исходника

```
Creates a new section for this track
```

<a id="sym-212602"></a>

## UContextualAnimMovieSceneNotifyTrack::AddSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 36 · prototype

```
void UContextualAnimMovieSceneNotifyTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0213.md#sym-212323)

Комментарий исходника

```
Adds a new section to this track
```

<a id="sym-212603"></a>

## UContextualAnimMovieSceneNotifyTrack::SupportsType

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 39 · prototype

```
bool UContextualAnimMovieSceneNotifyTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212324)

Комментарий исходника

```
Returns whether this track supports the supplied section class
```

<a id="sym-212604"></a>

## UContextualAnimMovieSceneNotifyTrack::GetAllSections

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 42 · prototype

```
const TArray<UMovieSceneSection * > & UContextualAnimMovieSceneNotifyTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212325)

Комментарий исходника

```
Returns the list of all the sections in this track
```

<a id="sym-212605"></a>

## UContextualAnimMovieSceneNotifyTrack::HasSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 45 · prototype

```
bool UContextualAnimMovieSceneNotifyTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212326)

Комментарий исходника

```
Returns whether this track contains the supplied section
```

<a id="sym-212606"></a>

## UContextualAnimMovieSceneNotifyTrack::IsEmpty

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 48 · prototype

```
bool UContextualAnimMovieSceneNotifyTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212327)

Комментарий исходника

```
Returns whether this track is empty (doesn't have any section in it)
```

<a id="sym-212607"></a>

## UContextualAnimMovieSceneNotifyTrack::RemoveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 51 · prototype

```
void UContextualAnimMovieSceneNotifyTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0213.md#sym-212328)

Комментарий исходника

```
Called when the supplied section is removed from Sequencer. Removes the actual Notify the section is representing
```

<a id="sym-212608"></a>

## UContextualAnimMovieSceneNotifyTrack::RemoveSectionAt

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 54 · prototype

```
void UContextualAnimMovieSceneNotifyTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0213.md#sym-212330)

Комментарий исходника

```
Called when a section at the supplied index is removed from Sequencer. Removes the actual Notify the section is representing
```

<a id="sym-212609"></a>

## UContextualAnimMovieSceneNotifyTrack::OnSectionMoved

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 58 · prototype

```
EMovieSceneSectionMovedResult UContextualAnimMovieSceneNotifyTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

[Разбор связанной реализации](symbols-0213.md#sym-212331)

Комментарий исходника

```
Called when a section in this track is moved. Updates the actual Notify the section is representing
```

<a id="sym-212610"></a>

## UContextualAnimMovieSceneNotifyTrack::SupportsMultipleRows

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 61 · function

```
bool UContextualAnimMovieSceneNotifyTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-212611"></a>

## UContextualAnimMovieSceneNotifyTrack::GetAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrack.h, строка 64 · prototype

```
UAnimSequenceBase & UContextualAnimMovieSceneNotifyTrack::GetAnimation() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212321)

Комментарий исходника

```
Returns a reference to the animation this track was created from
```

<a id="sym-212612"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::FContextualAnimMovieSceneNotifyTrackEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 26 · prototype

```
FContextualAnimMovieSceneNotifyTrackEditor::FContextualAnimMovieSceneNotifyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0213.md#sym-212332)

<a id="sym-212613"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::AddReferencedObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 29 · prototype

```
void FContextualAnimMovieSceneNotifyTrackEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0213.md#sym-212333)

Комментарий исходника

```
~FGCObject Interface
```

<a id="sym-212614"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::GetReferencerName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 30 · function

```
FString FContextualAnimMovieSceneNotifyTrackEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FContextualAnimMovieSceneNotifyTrackEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("FContextualAnimMovieSceneNotifyTrackEditor")
```

<a id="sym-212615"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::OnInitialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 33 · prototype

```
void FContextualAnimMovieSceneNotifyTrackEditor::OnInitialize()
```

[Разбор связанной реализации](symbols-0213.md#sym-212337)

Комментарий исходника

```
~FMovieSceneTrackEditor Interface
```

<a id="sym-212616"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::MakeSectionInterface

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 34 · prototype

```
TSharedRef<ISequencerSection> FContextualAnimMovieSceneNotifyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0213.md#sym-212336)

<a id="sym-212617"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::SupportsType

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 35 · prototype

```
bool FContextualAnimMovieSceneNotifyTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212355)

<a id="sym-212618"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::SupportsSequence

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 36 · prototype

```
bool FContextualAnimMovieSceneNotifyTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212356)

<a id="sym-212619"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildOutlinerEditWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 37 · prototype

```
TSharedPtr<SWidget> FContextualAnimMovieSceneNotifyTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0213.md#sym-212344)

<a id="sym-212620"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildAddTrackMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 38 · prototype

```
void FContextualAnimMovieSceneNotifyTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0213.md#sym-212343)

<a id="sym-212621"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 39 · prototype

```
void FContextualAnimMovieSceneNotifyTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0213.md#sym-212352)

<a id="sym-212622"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CreateTrackEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 41 · prototype

```
TSharedRef<ISequencerTrackEditor> FContextualAnimMovieSceneNotifyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0213.md#sym-212335)

<a id="sym-212623"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::GetMovieSceneSequence

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 43 · prototype

```
UContextualAnimMovieSceneSequence & FContextualAnimMovieSceneNotifyTrackEditor::GetMovieSceneSequence() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212334)

<a id="sym-212624"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CreateNewSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 49 · prototype

```
UContextualAnimMovieSceneNotifySection * FContextualAnimMovieSceneNotifyTrackEditor::CreateNewSection(UContextualAnimMovieSceneNotifyTrack * Track,int32 RowIndex,UClass * NotifyClass)
```

[Разбор связанной реализации](symbols-0213.md#sym-212357)

<a id="sym-212625"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CreateNewIKSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 51 · prototype

```
UContextualAnimMovieSceneNotifySection * FContextualAnimMovieSceneNotifyTrackEditor::CreateNewIKSection(UContextualAnimMovieSceneNotifyTrack * Track,int32 RowIndex,const FName & GoalName)
```

[Разбор связанной реализации](symbols-0213.md#sym-212348)

<a id="sym-212626"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetSubMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 53 · prototype

```
void FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetSubMenu(FMenuBuilder & MenuBuilder,UContextualAnimMovieSceneNotifyTrack * Track,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0213.md#sym-212346)

<a id="sym-212627"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 55 · prototype

```
void FContextualAnimMovieSceneNotifyTrackEditor::BuildNewIKTargetWidget(FMenuBuilder & MenuBuilder,UContextualAnimMovieSceneNotifyTrack * Track,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0213.md#sym-212349)

<a id="sym-212628"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::AddNewNotifyTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 57 · prototype

```
void FContextualAnimMovieSceneNotifyTrackEditor::AddNewNotifyTrack()
```

[Разбор связанной реализации](symbols-0213.md#sym-212353)

<a id="sym-212629"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::FillNewNotifyMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 59 · prototype

```
void FContextualAnimMovieSceneNotifyTrackEditor::FillNewNotifyMenu(FMenuBuilder & MenuBuilder,bool bIsAnimNotifyState,UContextualAnimMovieSceneNotifyTrack * Track,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0213.md#sym-212341)

<a id="sym-212630"></a>

## FContextualAnimMovieSceneNotifyTrackEditor::CustomizeToolBar

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 61 · prototype

```
void FContextualAnimMovieSceneNotifyTrackEditor::CustomizeToolBar(FToolBarBuilder & ToolBarBuilder)
```

[Разбор связанной реализации](symbols-0213.md#sym-212338)

<a id="sym-212631"></a>

## FContextualAnimNotifySection::FContextualAnimNotifySection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 72 · function

```
FContextualAnimNotifySection::FContextualAnimNotifySection(UMovieSceneSection & InSectionObject)
```

AST · строки 72–74

```
73 Инициализирует — : FSequencerSection(InSectionObject)
74 Пустое тело функции.
```

<a id="sym-212632"></a>

## FContextualAnimNotifySection::OnPaintSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 76 · prototype

```
int32 FContextualAnimNotifySection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212361)

<a id="sym-212633"></a>

## FContextualAnimNotifySection::SectionIsResizable

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 77 · prototype

```
bool FContextualAnimNotifySection::SectionIsResizable() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212362)

<a id="sym-212634"></a>

## FContextualAnimNotifySection::GetNotifySection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 79 · prototype

```
UContextualAnimMovieSceneNotifySection * FContextualAnimNotifySection::GetNotifySection() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212359)

<a id="sym-212635"></a>

## FContextualAnimNotifySection::GetNotifyName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 80 · prototype

```
FString FContextualAnimNotifySection::GetNotifyName() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212363)

<a id="sym-212636"></a>

## FContextualAnimNotifySection::PaintNotifyName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneNotifyTrackEditor.h, строка 82 · prototype

```
void FContextualAnimNotifySection::PaintNotifyName(FSequencerSectionPainter & Painter,int32 LayerId,const FString & InEventString,float PixelPos,bool bIsEventValid)
```

[Разбор связанной реализации](symbols-0213.md#sym-212360)

<a id="sym-212637"></a>

## UContextualAnimMovieSceneSection::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSection.h, строка 18 · prototype

```
void UContextualAnimMovieSceneSection::Initialize(int32 InSectionIdx,int32 InAnimSetIdx,int32 InAnimTrackIdx,int32 InSegmentIdx=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0213.md#sym-212365)

<a id="sym-212638"></a>

## UContextualAnimMovieSceneSection::GetOwnerTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSection.h, строка 21 · prototype

```
UContextualAnimMovieSceneTrack & UContextualAnimMovieSceneSection::GetOwnerTrack() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212364)

Комментарий исходника

```
Returns the track owner of this section
```

<a id="sym-212639"></a>

## UContextualAnimMovieSceneSection::GetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSection.h, строка 23 · prototype

```
FContextualAnimTrack & UContextualAnimMovieSceneSection::GetAnimTrack() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212366)

<a id="sym-212640"></a>

## UContextualAnimMovieSceneSection::GetSectionIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSection.h, строка 25 · function

```
int32 UContextualAnimMovieSceneSection::GetSectionIdx() const
```

AST · строки 25–25

```
25 Возвращает SectionIdx
```

<a id="sym-212641"></a>

## UContextualAnimMovieSceneSection::GetAnimSetIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSection.h, строка 26 · function

```
int32 UContextualAnimMovieSceneSection::GetAnimSetIdx() const
```

AST · строки 26–26

```
26 Возвращает AnimSetIdx
```

<a id="sym-212642"></a>

## UContextualAnimMovieSceneSection::GetAnimTrackIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSection.h, строка 27 · function

```
int32 UContextualAnimMovieSceneSection::GetAnimTrackIdx() const
```

AST · строки 27–27

```
27 Возвращает AnimTrackIdx
```

<a id="sym-212643"></a>

## UContextualAnimMovieSceneSection::GetSegmentIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSection.h, строка 28 · function

```
int32 UContextualAnimMovieSceneSection::GetSegmentIdx() const
```

AST · строки 28–28

```
28 Возвращает SegmentIdx
```

<a id="sym-212644"></a>

## UContextualAnimMovieSceneSequence::UContextualAnimMovieSceneSequence

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 19 · prototype

```
UContextualAnimMovieSceneSequence::UContextualAnimMovieSceneSequence(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0213.md#sym-212367)

<a id="sym-212645"></a>

## UContextualAnimMovieSceneSequence::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 21 · prototype

```
void UContextualAnimMovieSceneSequence::Initialize(const TSharedRef<FContextualAnimViewModel> & ViewModelRef)
```

[Разбор связанной реализации](symbols-0213.md#sym-212369)

<a id="sym-212646"></a>

## UContextualAnimMovieSceneSequence::BindPossessableObject

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 23 · prototype

```
void UContextualAnimMovieSceneSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

[Разбор связанной реализации](symbols-0213.md#sym-212370)

<a id="sym-212647"></a>

## UContextualAnimMovieSceneSequence::CanPossessObject

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 24 · prototype

```
bool UContextualAnimMovieSceneSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212371)

<a id="sym-212648"></a>

## UContextualAnimMovieSceneSequence::LocateBoundObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 25 · prototype

```
void UContextualAnimMovieSceneSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212372)

<a id="sym-212649"></a>

## UContextualAnimMovieSceneSequence::GetMovieScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 26 · prototype

```
UMovieScene * UContextualAnimMovieSceneSequence::GetMovieScene() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212377)

<a id="sym-212650"></a>

## UContextualAnimMovieSceneSequence::GetParentObject

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 27 · prototype

```
UObject * UContextualAnimMovieSceneSequence::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212373)

<a id="sym-212651"></a>

## UContextualAnimMovieSceneSequence::UnbindPossessableObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 28 · prototype

```
void UContextualAnimMovieSceneSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0213.md#sym-212374)

<a id="sym-212652"></a>

## UContextualAnimMovieSceneSequence::UnbindObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 29 · prototype

```
void UContextualAnimMovieSceneSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * Context)
```

[Разбор связанной реализации](symbols-0213.md#sym-212375)

<a id="sym-212653"></a>

## UContextualAnimMovieSceneSequence::UnbindInvalidObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 30 · prototype

```
void UContextualAnimMovieSceneSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * Context)
```

[Разбор связанной реализации](symbols-0213.md#sym-212376)

<a id="sym-212654"></a>

## UContextualAnimMovieSceneSequence::IsTrackSupportedImpl

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 31 · prototype

```
ETrackSupport UContextualAnimMovieSceneSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212368)

<a id="sym-212655"></a>

## UContextualAnimMovieSceneSequence::GetViewModel

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneSequence.h, строка 33 · function

```
FContextualAnimViewModel & UContextualAnimMovieSceneSequence::GetViewModel() const
```

Границы Ctags · строки 33–33

```
33 Возвращает *ViewModelPtr.Pin().Get()
```

<a id="sym-212656"></a>

## UContextualAnimMovieSceneTrack::UContextualAnimMovieSceneTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 20 · prototype

```
UContextualAnimMovieSceneTrack::UContextualAnimMovieSceneTrack()
```

[Разбор связанной реализации](symbols-0213.md#sym-212378)

<a id="sym-212657"></a>

## UContextualAnimMovieSceneTrack::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 22 · prototype

```
void UContextualAnimMovieSceneTrack::Initialize(const FName & InRole)
```

[Разбор связанной реализации](symbols-0213.md#sym-212379)

<a id="sym-212658"></a>

## UContextualAnimMovieSceneTrack::GetRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 24 · function

```
FName UContextualAnimMovieSceneTrack::GetRole() const
```

AST · строки 24–24

```
24 Возвращает Role
```

<a id="sym-212659"></a>

## UContextualAnimMovieSceneTrack::GetViewModel

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 26 · prototype

```
FContextualAnimViewModel & UContextualAnimMovieSceneTrack::GetViewModel() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212380)

<a id="sym-212660"></a>

## UContextualAnimMovieSceneTrack::CreateNewSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 29 · prototype

```
UMovieSceneSection * UContextualAnimMovieSceneTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0213.md#sym-212381)

Комментарий исходника

```
Creates a new section for this track
```

<a id="sym-212661"></a>

## UContextualAnimMovieSceneTrack::AddSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 32 · prototype

```
void UContextualAnimMovieSceneTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0213.md#sym-212382)

Комментарий исходника

```
Adds a new section to this track
```

<a id="sym-212662"></a>

## UContextualAnimMovieSceneTrack::SupportsType

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 35 · prototype

```
bool UContextualAnimMovieSceneTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212383)

Комментарий исходника

```
Returns whether this track supports the supplied section class
```

<a id="sym-212663"></a>

## UContextualAnimMovieSceneTrack::GetAllSections

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 38 · prototype

```
const TArray<UMovieSceneSection * > & UContextualAnimMovieSceneTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212384)

Комментарий исходника

```
Returns the list of all the sections in this track
```

<a id="sym-212664"></a>

## UContextualAnimMovieSceneTrack::HasSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 41 · prototype

```
bool UContextualAnimMovieSceneTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212385)

Комментарий исходника

```
Returns whether this track contains the supplied section
```

<a id="sym-212665"></a>

## UContextualAnimMovieSceneTrack::IsEmpty

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 44 · prototype

```
bool UContextualAnimMovieSceneTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212386)

Комментарий исходника

```
Returns whether this track is empty (doesn't have any section in it)
```

<a id="sym-212666"></a>

## UContextualAnimMovieSceneTrack::RemoveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 47 · prototype

```
void UContextualAnimMovieSceneTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0213.md#sym-212387)

Комментарий исходника

```
Called when the supplied section is removed from Sequencer. Removes the actual Notify the section is representing
```

<a id="sym-212667"></a>

## UContextualAnimMovieSceneTrack::RemoveSectionAt

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 50 · prototype

```
void UContextualAnimMovieSceneTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0213.md#sym-212388)

Комментарий исходника

```
Called when a section at the supplied index is removed from Sequencer. Removes the actual Notify the section is representing
```

<a id="sym-212668"></a>

## UContextualAnimMovieSceneTrack::OnSectionMoved

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 54 · prototype

```
EMovieSceneSectionMovedResult UContextualAnimMovieSceneTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

[Разбор связанной реализации](symbols-0213.md#sym-212389)

Комментарий исходника

```
Called when a section in this track is moved. Updates the actual Notify the section is representing
```

<a id="sym-212669"></a>

## UContextualAnimMovieSceneTrack::GetLabelColor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 56 · prototype

```
FSlateColor UContextualAnimMovieSceneTrack::GetLabelColor(const FMovieSceneLabelParams & LabelParams) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212390)

<a id="sym-212670"></a>

## UContextualAnimMovieSceneTrack::GetDisplayNameToolTipText

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 57 · prototype

```
FText UContextualAnimMovieSceneTrack::GetDisplayNameToolTipText(const FMovieSceneLabelParams & LabelParams) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212391)

<a id="sym-212671"></a>

## UContextualAnimMovieSceneTrack::SupportsMultipleRows

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrack.h, строка 61 · function

```
bool UContextualAnimMovieSceneTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-212672"></a>

## FContextualAnimMovieSceneTrackEditor::FContextualAnimMovieSceneTrackEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 15 · prototype

```
FContextualAnimMovieSceneTrackEditor::FContextualAnimMovieSceneTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0213.md#sym-212392)

<a id="sym-212673"></a>

## FContextualAnimMovieSceneTrackEditor::MakeSectionInterface

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 18 · prototype

```
TSharedRef<ISequencerSection> FContextualAnimMovieSceneTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0213.md#sym-212394)

Комментарий исходника

```
~FMovieSceneTrackEditor Interface
```

<a id="sym-212674"></a>

## FContextualAnimMovieSceneTrackEditor::SupportsType

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 19 · prototype

```
bool FContextualAnimMovieSceneTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212398)

<a id="sym-212675"></a>

## FContextualAnimMovieSceneTrackEditor::SupportsSequence

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 20 · prototype

```
bool FContextualAnimMovieSceneTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212399)

<a id="sym-212676"></a>

## FContextualAnimMovieSceneTrackEditor::BuildOutlinerEditWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 21 · prototype

```
TSharedPtr<SWidget> FContextualAnimMovieSceneTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0213.md#sym-212396)

<a id="sym-212677"></a>

## FContextualAnimMovieSceneTrackEditor::BuildAddTrackMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 22 · prototype

```
void FContextualAnimMovieSceneTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0213.md#sym-212395)

<a id="sym-212678"></a>

## FContextualAnimMovieSceneTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 23 · prototype

```
void FContextualAnimMovieSceneTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0213.md#sym-212397)

<a id="sym-212679"></a>

## FContextualAnimMovieSceneTrackEditor::GetDefaultExpansionState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 24 · function

```
bool FContextualAnimMovieSceneTrackEditor::GetDefaultExpansionState(UMovieSceneTrack * InTrack) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-212680"></a>

## FContextualAnimMovieSceneTrackEditor::CreateTrackEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 26 · prototype

```
TSharedRef<ISequencerTrackEditor> FContextualAnimMovieSceneTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0213.md#sym-212393)

<a id="sym-212681"></a>

## FContextualAnimSection::FContextualAnimSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 37 · function

```
FContextualAnimSection::FContextualAnimSection(UMovieSceneSection & InSectionObject)
```

AST · строки 37–39

```
38 Инициализирует — : FSequencerSection(InSectionObject)
39 Пустое тело функции.
```

<a id="sym-212682"></a>

## FContextualAnimSection::OnPaintSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 41 · prototype

```
int32 FContextualAnimSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212400)

<a id="sym-212683"></a>

## FContextualAnimSection::OnSectionDoubleClicked

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 42 · prototype

```
FReply FContextualAnimSection::OnSectionDoubleClicked(const FGeometry & SectionGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0213.md#sym-212402)

<a id="sym-212684"></a>

## FContextualAnimSection::GetSectionTitle

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 43 · prototype

```
FText FContextualAnimSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212401)

<a id="sym-212685"></a>

## FContextualAnimSection::GetSectionHeight

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 44 · prototype

```
float FContextualAnimSection::GetSectionHeight() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212403)

<a id="sym-212686"></a>

## FContextualAnimSection::SectionIsResizable

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimMovieSceneTrackEditor.h, строка 45 · function

```
bool FContextualAnimSection::SectionIsResizable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-212687"></a>

## FContextualAnimPreviewScene::FContextualAnimPreviewScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimPreviewScene.h, строка 13 · prototype

```
FContextualAnimPreviewScene::FContextualAnimPreviewScene(ConstructionValues CVS,const TSharedRef<FContextualAnimAssetEditorToolkit> & EditorToolkit)
```

[Разбор связанной реализации](symbols-0213.md#sym-212404)

<a id="sym-212688"></a>

## FContextualAnimPreviewScene::~FContextualAnimPreviewScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimPreviewScene.h, строка 14 · prototype

```
FContextualAnimPreviewScene::~FContextualAnimPreviewScene()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-212689"></a>

## FContextualAnimPreviewScene::Tick

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimPreviewScene.h, строка 16 · prototype

```
void FContextualAnimPreviewScene::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0213.md#sym-212405)

<a id="sym-212690"></a>

## FContextualAnimPreviewScene::GetEditorToolkit

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimPreviewScene.h, строка 18 · function

```
TSharedRef<FContextualAnimAssetEditorToolkit> FContextualAnimPreviewScene::GetEditorToolkit() const
```

AST · строки 18–18

```
18 Возвращает EditorToolkitPtr.Pin().ToSharedRef()
```

<a id="sym-212691"></a>

## FContextualAnimTypeActions::FContextualAnimTypeActions

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimTypeActions.h, строка 11 · function

```
FContextualAnimTypeActions::FContextualAnimTypeActions()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-212692"></a>

## FContextualAnimTypeActions::GetName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimTypeActions.h, строка 12 · prototype

```
FText FContextualAnimTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212406)

<a id="sym-212693"></a>

## FContextualAnimTypeActions::GetTypeColor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimTypeActions.h, строка 13 · prototype

```
FColor FContextualAnimTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212407)

<a id="sym-212694"></a>

## FContextualAnimTypeActions::GetSupportedClass

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimTypeActions.h, строка 14 · prototype

```
UClass * FContextualAnimTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212408)

<a id="sym-212695"></a>

## FContextualAnimTypeActions::OpenAssetEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimTypeActions.h, строка 15 · prototype

```
void FContextualAnimTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0213.md#sym-212409)

<a id="sym-212696"></a>

## FContextualAnimTypeActions::GetCategories

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimTypeActions.h, строка 16 · prototype

```
uint32 FContextualAnimTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0213.md#sym-212410)

<a id="sym-212697"></a>

## FContextualAnimViewModel::FContextualAnimViewModel

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 63 · prototype

```
FContextualAnimViewModel::FContextualAnimViewModel()
```

[Разбор связанной реализации](symbols-0213.md#sym-212413)

<a id="sym-212698"></a>

## FContextualAnimViewModel::~FContextualAnimViewModel

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 64 · prototype

```
FContextualAnimViewModel::~FContextualAnimViewModel()
```

[Разбор связанной реализации](symbols-0213.md#sym-212414)

<a id="sym-212699"></a>

## FContextualAnimViewModel::AddReferencedObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 67 · prototype

```
void FContextualAnimViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0213.md#sym-212415)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-212700"></a>

## FContextualAnimViewModel::GetReferencerName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 68 · function

```
FString FContextualAnimViewModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FContextualAnimViewModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает TEXT("FContextualAnimViewModel")
```

<a id="sym-212701"></a>

## FContextualAnimViewModel::MatchesContext

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 71 · prototype

```
bool FContextualAnimViewModel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212485)

Комментарий исходника

```
~ FEditorUndoClient
```

<a id="sym-212702"></a>

## FContextualAnimViewModel::PostUndo

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 72 · prototype

```
void FContextualAnimViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0213.md#sym-212486)

<a id="sym-212703"></a>

## FContextualAnimViewModel::PostRedo

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 73 · prototype

```
void FContextualAnimViewModel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0213.md#sym-212487)

<a id="sym-212704"></a>

## FContextualAnimViewModel::OnFinishedChangingProperties

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 75 · prototype

```
void FContextualAnimViewModel::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0213.md#sym-212484)

<a id="sym-212705"></a>

## FContextualAnimViewModel::Initialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 77 · prototype

```
void FContextualAnimViewModel::Initialize(UContextualAnimSceneAsset * InSceneAsset,const TSharedRef<FContextualAnimPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-0213.md#sym-212417)

<a id="sym-212706"></a>

## FContextualAnimViewModel::Shutdown

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 78 · prototype

```
void FContextualAnimViewModel::Shutdown()
```

[Разбор связанной реализации](symbols-0213.md#sym-212418)

<a id="sym-212707"></a>

## FContextualAnimViewModel::SetDefaultMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 80 · prototype

```
void FContextualAnimViewModel::SetDefaultMode()
```

[Разбор связанной реализации](symbols-0213.md#sym-212431)

<a id="sym-212708"></a>

## FContextualAnimViewModel::SetNotifiesMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 81 · prototype

```
void FContextualAnimViewModel::SetNotifiesMode(const FContextualAnimTrack & AnimTrack)
```

[Разбор связанной реализации](symbols-0213.md#sym-212434)

<a id="sym-212709"></a>

## FContextualAnimViewModel::GetTimelineMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 82 · function

```
ETimelineMode FContextualAnimViewModel::GetTimelineMode() const
```

AST · строки 82–82

```
82 Возвращает TimelineMode
```

<a id="sym-212710"></a>

## FContextualAnimViewModel::GetEditingAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 83 · function

```
UAnimSequenceBase * FContextualAnimViewModel::GetEditingAnimation() const
```

Возвращает результат EditingAnimation.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает EditingAnimation.Get()
```

<a id="sym-212711"></a>

## FContextualAnimViewModel::RefreshPreviewScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 84 · prototype

```
void FContextualAnimViewModel::RefreshPreviewScene()
```

[Разбор связанной реализации](symbols-0213.md#sym-212435)

<a id="sym-212712"></a>

## FContextualAnimViewModel::ResetTimeline

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 85 · prototype

```
void FContextualAnimViewModel::ResetTimeline()
```

[Разбор связанной реализации](symbols-0213.md#sym-212430)

<a id="sym-212713"></a>

## FContextualAnimViewModel::GetSequencer

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 87 · prototype

```
TSharedPtr<ISequencer> FContextualAnimViewModel::GetSequencer()
```

[Разбор связанной реализации](symbols-0213.md#sym-212416)

<a id="sym-212714"></a>

## FContextualAnimViewModel::GetPreviewScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 88 · prototype

```
TSharedPtr<FContextualAnimPreviewScene> FContextualAnimViewModel::GetPreviewScene()
```

Реализация для этой записи пока не установлена.

<a id="sym-212715"></a>

## FContextualAnimViewModel::GetMovieScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 89 · function

```
UMovieScene * FContextualAnimViewModel::GetMovieScene() const
```

AST · строки 89–89

```
89 Возвращает MovieScene
```

<a id="sym-212716"></a>

## FContextualAnimViewModel::GetMovieSceneSequence

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 90 · function

```
UContextualAnimMovieSceneSequence * FContextualAnimViewModel::GetMovieSceneSequence() const
```

AST · строки 90–90

```
90 Возвращает MovieSceneSequence
```

<a id="sym-212717"></a>

## FContextualAnimViewModel::GetSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 91 · function

```
UContextualAnimSceneAsset * FContextualAnimViewModel::GetSceneAsset() const
```

AST · строки 91–91

```
91 Возвращает SceneAsset
```

<a id="sym-212718"></a>

## FContextualAnimViewModel::FindTrackByRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 92 · prototype

```
UContextualAnimMovieSceneTrack * FContextualAnimViewModel::FindTrackByRole(const FName & Role) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212453)

<a id="sym-212719"></a>

## FContextualAnimViewModel::GetDetailsView

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 93 · function

```
TSharedPtr<IDetailsView> FContextualAnimViewModel::GetDetailsView()
```

AST · строки 93–93

```
93 Возвращает DetailsView
```

<a id="sym-212720"></a>

## FContextualAnimViewModel::AddNewAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 95 · prototype

```
void FContextualAnimViewModel::AddNewAnimSet(const FContextualAnimNewAnimSetParams & Params)
```

[Разбор связанной реализации](symbols-0213.md#sym-212436)

<a id="sym-212721"></a>

## FContextualAnimViewModel::RemoveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 96 · prototype

```
void FContextualAnimViewModel::RemoveSection(int32 SectionIdx)
```

[Разбор связанной реализации](symbols-0213.md#sym-212438)

<a id="sym-212722"></a>

## FContextualAnimViewModel::RemoveAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 97 · prototype

```
void FContextualAnimViewModel::RemoveAnimSet(int32 SectionIdx,int32 AnimSetIdx)
```

[Разбор связанной реализации](symbols-0213.md#sym-212439)

<a id="sym-212723"></a>

## FContextualAnimViewModel::AddNewIKTarget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 99 · prototype

```
void FContextualAnimViewModel::AddNewIKTarget(const UContextualAnimNewIKTargetParams & Params)
```

[Разбор связанной реализации](symbols-0213.md#sym-212440)

<a id="sym-212724"></a>

## FContextualAnimViewModel::AnimationModified

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 101 · prototype

```
void FContextualAnimViewModel::AnimationModified(UAnimSequenceBase & Animation)
```

[Разбор связанной реализации](symbols-0213.md#sym-212459)

<a id="sym-212725"></a>

## FContextualAnimViewModel::SetActiveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 103 · prototype

```
void FContextualAnimViewModel::SetActiveSection(int32 SectionIdx)
```

[Разбор связанной реализации](symbols-0213.md#sym-212423)

<a id="sym-212726"></a>

## FContextualAnimViewModel::GetActiveSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 104 · prototype

```
int32 FContextualAnimViewModel::GetActiveSection() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212424)

<a id="sym-212727"></a>

## FContextualAnimViewModel::SetActiveAnimSetForSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 105 · prototype

```
void FContextualAnimViewModel::SetActiveAnimSetForSection(int32 SectionIdx,int32 AnimSetIdx)
```

[Разбор связанной реализации](symbols-0213.md#sym-212425)

<a id="sym-212728"></a>

## FContextualAnimViewModel::GetActiveAnimSetForSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 106 · prototype

```
int32 FContextualAnimViewModel::GetActiveAnimSetForSection(int32 SectionIdx) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212426)

<a id="sym-212729"></a>

## FContextualAnimViewModel::GetDetailsSectionIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 109 · prototype

```
int32 FContextualAnimViewModel::GetDetailsSectionIdx() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212427)

Комментарий исходника

```
Returns the section index from the current selection, or the active section if nothing is selected
```

<a id="sym-212730"></a>

## FContextualAnimViewModel::GetDetailsAnimSetIdx

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 111 · prototype

```
int32 FContextualAnimViewModel::GetDetailsAnimSetIdx() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212428)

Комментарий исходника

```
Returns the anim set index from the current selection, or the active anim set if nothing is selected
```

<a id="sym-212731"></a>

## FContextualAnimViewModel::StartSimulateMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 113 · prototype

```
void FContextualAnimViewModel::StartSimulateMode()
```

[Разбор связанной реализации](symbols-0213.md#sym-212442)

<a id="sym-212732"></a>

## FContextualAnimViewModel::StopSimulateMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 114 · prototype

```
void FContextualAnimViewModel::StopSimulateMode()
```

[Разбор связанной реализации](symbols-0213.md#sym-212443)

<a id="sym-212733"></a>

## FContextualAnimViewModel::ToggleSimulateMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 115 · prototype

```
void FContextualAnimViewModel::ToggleSimulateMode()
```

[Разбор связанной реализации](symbols-0213.md#sym-212444)

<a id="sym-212734"></a>

## FContextualAnimViewModel::IsSimulateModeInactive

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 116 · function

```
bool FContextualAnimViewModel::IsSimulateModeInactive() const
```

Результат определяет оператор == для левого операнда SimulateModeState и правого операнда ESimulateModeState::Inactive.

AST · строки 116–116

```
116 Возвращает SimulateModeState == ESimulateModeState::Inactive
```

<a id="sym-212735"></a>

## FContextualAnimViewModel::IsSimulateModePaused

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 117 · function

```
bool FContextualAnimViewModel::IsSimulateModePaused() const
```

Результат определяет оператор == для левого операнда SimulateModeState и правого операнда ESimulateModeState::Paused.

AST · строки 117–117

```
117 Возвращает SimulateModeState == ESimulateModeState::Paused
```

<a id="sym-212736"></a>

## FContextualAnimViewModel::IsSimulateModePlaying

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 118 · function

```
bool FContextualAnimViewModel::IsSimulateModePlaying() const
```

Результат определяет оператор == для левого операнда SimulateModeState и правого операнда ESimulateModeState::Playing.

AST · строки 118–118

```
118 Возвращает SimulateModeState == ESimulateModeState::Playing
```

<a id="sym-212737"></a>

## FContextualAnimViewModel::StartSimulation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 119 · prototype

```
void FContextualAnimViewModel::StartSimulation()
```

[Разбор связанной реализации](symbols-0213.md#sym-212445)

<a id="sym-212738"></a>

## FContextualAnimViewModel::TickSimulateMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 122 · prototype

```
void FContextualAnimViewModel::TickSimulateMode(float DeltaTime)
```

[Разбор связанной реализации](symbols-0213.md#sym-212446)

Комментарий исходника

```
Called from FContextualAnimEdMode::Tick to poll montage state during multi-section simulate mode
```

<a id="sym-212739"></a>

## FContextualAnimViewModel::TryBuildMultiSectionPreviewTimelineData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 125 · prototype

```
bool FContextualAnimViewModel::TryBuildMultiSectionPreviewTimelineData()
```

[Разбор связанной реализации](symbols-0213.md#sym-212447)

Комментарий исходника

```
Attempts to build the flattened multi-section preview timeline from the asset's PreviewSequence entries. Returns true if segments were created.
```

<a id="sym-212740"></a>

## FContextualAnimViewModel::ResolveGlobalTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 128 · prototype

```
bool FContextualAnimViewModel::ResolveGlobalTime(float GlobalTime,int32 & OutSectionIdx,int32 & OutAnimSetIdx,float & OutLocalTime,int32 & OutSegmentIdx) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212448)

Комментарий исходника

```
Maps a global timeline position to section-local coordinates. Returns false if GlobalTime is out of range.
```

<a id="sym-212741"></a>

## FContextualAnimViewModel::HasMultiSectionPreviewTimelineData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 131 · function

```
bool FContextualAnimViewModel::HasMultiSectionPreviewTimelineData() const
```

AST · строки 131–131

```
131 Возвращает ComputedTimeline.Num() > 0
```

<a id="sym-212742"></a>

## FContextualAnimViewModel::TransitionPreviewToSegment

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 134 · prototype

```
void FContextualAnimViewModel::TransitionPreviewToSegment(int32 SegmentIdx)
```

[Разбор связанной реализации](symbols-0213.md#sym-212449)

Комментарий исходника

```
Transitions preview to a different segment during scrubbing
```

<a id="sym-212743"></a>

## FContextualAnimViewModel::UpdatePreviewActorTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 136 · prototype

```
void FContextualAnimViewModel::UpdatePreviewActorTransform(const FContextualAnimSceneBinding & Binding,float Time)
```

[Разбор связанной реализации](symbols-0213.md#sym-212452)

<a id="sym-212744"></a>

## FContextualAnimViewModel::UpdateSelection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 138 · prototype

```
void FContextualAnimViewModel::UpdateSelection(const AActor * SelectedActor)
```

[Разбор связанной реализации](symbols-0213.md#sym-212462)

<a id="sym-212745"></a>

## FContextualAnimViewModel::UpdateSelection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 139 · prototype

```
void FContextualAnimViewModel::UpdateSelection(FName Role,int32 CriterionIdx=INDEX_NONE,int32 CriterionDataIdx=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0213.md#sym-212463)

<a id="sym-212746"></a>

## FContextualAnimViewModel::UpdateSelection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 140 · prototype

```
void FContextualAnimViewModel::UpdateSelection(int32 SectionIdx,int32 AnimSetIdx,int32 AnimTrackIdx)
```

[Разбор связанной реализации](symbols-0213.md#sym-212464)

<a id="sym-212747"></a>

## FContextualAnimViewModel::ClearSelection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 141 · prototype

```
void FContextualAnimViewModel::ClearSelection()
```

[Разбор связанной реализации](symbols-0213.md#sym-212465)

<a id="sym-212748"></a>

## FContextualAnimViewModel::GetSelectedBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 142 · prototype

```
FContextualAnimSceneBinding * FContextualAnimViewModel::GetSelectedBinding() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212466)

<a id="sym-212749"></a>

## FContextualAnimViewModel::GetSelectedAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 143 · prototype

```
FContextualAnimTrack * FContextualAnimViewModel::GetSelectedAnimTrack() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212468)

<a id="sym-212750"></a>

## FContextualAnimViewModel::GetSelectedActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 144 · prototype

```
AActor * FContextualAnimViewModel::GetSelectedActor() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212467)

<a id="sym-212751"></a>

## FContextualAnimViewModel::GetSelectedSelectionCriterion

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 145 · prototype

```
class:UContextualAnimSelectionCriterion * FContextualAnimViewModel::GetSelectedSelectionCriterion() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212469)

<a id="sym-212752"></a>

## FContextualAnimViewModel::GetSelectionDebugText

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 146 · prototype

```
FText FContextualAnimViewModel::GetSelectionDebugText() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212470)

<a id="sym-212753"></a>

## FContextualAnimViewModel::ProcessInputDelta

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 148 · prototype

```
bool FContextualAnimViewModel::ProcessInputDelta(FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0213.md#sym-212471)

<a id="sym-212754"></a>

## FContextualAnimViewModel::ShouldPreviewSceneDrawWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 149 · prototype

```
bool FContextualAnimViewModel::ShouldPreviewSceneDrawWidget() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212474)

<a id="sym-212755"></a>

## FContextualAnimViewModel::GetCustomDrawingCoordinateSystem

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 150 · prototype

```
bool FContextualAnimViewModel::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0213.md#sym-212472)

<a id="sym-212756"></a>

## FContextualAnimViewModel::GetWidgetLocationFromSelection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 151 · prototype

```
FVector FContextualAnimViewModel::GetWidgetLocationFromSelection() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212475)

<a id="sym-212757"></a>

## FContextualAnimViewModel::StartTracking

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 152 · prototype

```
bool FContextualAnimViewModel::StartTracking()
```

[Разбор связанной реализации](symbols-0213.md#sym-212476)

<a id="sym-212758"></a>

## FContextualAnimViewModel::EndTracking

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 153 · prototype

```
bool FContextualAnimViewModel::EndTracking()
```

[Разбор связанной реализации](symbols-0213.md#sym-212477)

<a id="sym-212759"></a>

## FContextualAnimViewModel::GetPlaybackTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 155 · prototype

```
float FContextualAnimViewModel::GetPlaybackTime() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212422)

<a id="sym-212760"></a>

## FContextualAnimViewModel::CanMakeEdits

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 157 · prototype

```
bool FContextualAnimViewModel::CanMakeEdits() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212419)

<a id="sym-212761"></a>

## FContextualAnimViewModel::CacheWarpPoints

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 159 · prototype

```
void FContextualAnimViewModel::CacheWarpPoints()
```

[Разбор связанной реализации](symbols-0213.md#sym-212480)

<a id="sym-212762"></a>

## FContextualAnimViewModel::UpdateRoles

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 160 · prototype

```
void FContextualAnimViewModel::UpdateRoles()
```

[Разбор связанной реализации](symbols-0213.md#sym-212478)

<a id="sym-212763"></a>

## FContextualAnimViewModel::FContextualAnimEdSelectionInfo::FContextualAnimEdSelectionInfo

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 179 · function

```
FContextualAnimViewModel::FContextualAnimEdSelectionInfo::FContextualAnimEdSelectionInfo()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает Reset()
```

<a id="sym-212764"></a>

## FContextualAnimViewModel::FContextualAnimEdSelectionInfo::Reset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 184 · function

```
void FContextualAnimViewModel::FContextualAnimEdSelectionInfo::Reset()
```

AST · строки 184–192

```
186 Записывает в Role значение NAME_None
187 Записывает в SectionIdx значение INDEX_NONE
188 Записывает в AnimSetIdx значение INDEX_NONE
189 Записывает в Criterion.Key значение INDEX_NONE
190 Записывает в Criterion.Value значение INDEX_NONE
191 Записывает в NotifyGuid значение FGuid()
```

<a id="sym-212765"></a>

## FContextualAnimViewModel::SpawnPreviewActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 253 · prototype

```
AActor * FContextualAnimViewModel::SpawnPreviewActor(const FContextualAnimTrack & AnimTrack)
```

[Разбор связанной реализации](symbols-0213.md#sym-212429)

<a id="sym-212766"></a>

## FContextualAnimViewModel::GetWorld

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 255 · prototype

```
UWorld * FContextualAnimViewModel::GetWorld() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212450)

<a id="sym-212767"></a>

## FContextualAnimViewModel::GetPlaybackContext

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 257 · prototype

```
UObject * FContextualAnimViewModel::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212451)

<a id="sym-212768"></a>

## FContextualAnimViewModel::SequencerTimeChanged

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 259 · prototype

```
void FContextualAnimViewModel::SequencerTimeChanged()
```

[Разбор связанной реализации](symbols-0213.md#sym-212456)

<a id="sym-212769"></a>

## FContextualAnimViewModel::SequencerDataChanged

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 261 · prototype

```
void FContextualAnimViewModel::SequencerDataChanged(EMovieSceneDataChangeType DataChangeType)
```

[Разбор связанной реализации](symbols-0213.md#sym-212457)

<a id="sym-212770"></a>

## FContextualAnimViewModel::SequencerPlayEvent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 263 · prototype

```
void FContextualAnimViewModel::SequencerPlayEvent()
```

[Разбор связанной реализации](symbols-0213.md#sym-212454)

<a id="sym-212771"></a>

## FContextualAnimViewModel::SequencerStopEvent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 265 · prototype

```
void FContextualAnimViewModel::SequencerStopEvent()
```

[Разбор связанной реализации](symbols-0213.md#sym-212455)

<a id="sym-212772"></a>

## FContextualAnimViewModel::OnSequencerSelectionChangedSections

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 267 · prototype

```
void FContextualAnimViewModel::OnSequencerSelectionChangedSections(TArray<UMovieSceneSection * > Sections)
```

[Разбор связанной реализации](symbols-0213.md#sym-212461)

<a id="sym-212773"></a>

## FContextualAnimViewModel::OnAnimNotifyChanged

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 269 · prototype

```
void FContextualAnimViewModel::OnAnimNotifyChanged(UAnimSequenceBase * Animation)
```

[Разбор связанной реализации](symbols-0213.md#sym-212458)

<a id="sym-212774"></a>

## FContextualAnimViewModel::CreateSequencer

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 271 · prototype

```
void FContextualAnimViewModel::CreateSequencer()
```

[Разбор связанной реализации](symbols-0213.md#sym-212421)

<a id="sym-212775"></a>

## FContextualAnimViewModel::CreateDetailsView

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 273 · prototype

```
void FContextualAnimViewModel::CreateDetailsView()
```

[Разбор связанной реализации](symbols-0213.md#sym-212420)

<a id="sym-212776"></a>

## FContextualAnimViewModel::RefreshDetailsView

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 275 · prototype

```
void FContextualAnimViewModel::RefreshDetailsView()
```

[Разбор связанной реализации](symbols-0213.md#sym-212460)

<a id="sym-212777"></a>

## FContextualAnimViewModel::WantsToModifyMeshToSceneForSelectedActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewModel.h, строка 277 · prototype

```
bool FContextualAnimViewModel::WantsToModifyMeshToSceneForSelectedActor() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212473)

<a id="sym-212778"></a>

## FContextualAnimViewportClient::FContextualAnimViewportClient

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 22 · prototype

```
FContextualAnimViewportClient::FContextualAnimViewportClient(const TSharedRef<FContextualAnimPreviewScene> & InPreviewScene,const TSharedRef<SContextualAnimViewport> & InViewport,const TSharedRef<FContextualAnimAssetEditorToolkit> & InAssetEditorToolkit)
```

[Разбор связанной реализации](symbols-0213.md#sym-212488)

<a id="sym-212779"></a>

## FContextualAnimViewportClient::~FContextualAnimViewportClient

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 23 · prototype

```
FContextualAnimViewportClient::~FContextualAnimViewportClient()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-212780"></a>

## FContextualAnimViewportClient::Draw

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 26 · prototype

```
void FContextualAnimViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0213.md#sym-212491)

Комментарий исходника

```
~FEditorViewportClient interface
```

<a id="sym-212781"></a>

## FContextualAnimViewportClient::TrackingStarted

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 27 · prototype

```
void FContextualAnimViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-0213.md#sym-212489)

<a id="sym-212782"></a>

## FContextualAnimViewportClient::TrackingStopped

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 28 · prototype

```
void FContextualAnimViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0213.md#sym-212490)

<a id="sym-212783"></a>

## FContextualAnimViewportClient::GetPreviewScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 32 · function

```
TSharedRef<FContextualAnimPreviewScene> FContextualAnimViewportClient::GetPreviewScene() const
```

AST · строки 32–32

```
32 Возвращает PreviewScenePtr.Pin().ToSharedRef()
```

<a id="sym-212784"></a>

## FContextualAnimViewportClient::GetAssetEditorToolkit

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 34 · function

```
TSharedRef<FContextualAnimAssetEditorToolkit> FContextualAnimViewportClient::GetAssetEditorToolkit() const
```

AST · строки 34–34

```
34 Возвращает AssetEditorToolkitPtr.Pin().ToSharedRef()
```

<a id="sym-212785"></a>

## FContextualAnimViewportClient::SetIKTargetsDrawMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 36 · function

```
void FContextualAnimViewportClient::SetIKTargetsDrawMode(EMultiOptionDrawMode Mode)
```

Выполняет присваивание IKTargetsDrawMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в IKTargetsDrawMode значение Mode
```

<a id="sym-212786"></a>

## FContextualAnimViewportClient::IsIKTargetsDrawModeSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 37 · function

```
bool FContextualAnimViewportClient::IsIKTargetsDrawModeSet(EMultiOptionDrawMode Mode) const
```

Результат определяет оператор == для левого операнда IKTargetsDrawMode и правого операнда Mode.

AST · строки 37–37

```
37 Возвращает IKTargetsDrawMode == Mode
```

<a id="sym-212787"></a>

## FContextualAnimViewportClient::GetIKTargetsDrawMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 38 · function

```
EMultiOptionDrawMode FContextualAnimViewportClient::GetIKTargetsDrawMode() const
```

AST · строки 38–38

```
38 Возвращает IKTargetsDrawMode
```

<a id="sym-212788"></a>

## FContextualAnimViewportClient::SetSelectionCriteriaDrawMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 40 · function

```
void FContextualAnimViewportClient::SetSelectionCriteriaDrawMode(EMultiOptionDrawMode Mode)
```

Выполняет присваивание SelectionCriteriaDrawMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в SelectionCriteriaDrawMode значение Mode
```

<a id="sym-212789"></a>

## FContextualAnimViewportClient::IsSelectionCriteriaDrawModeSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 41 · function

```
bool FContextualAnimViewportClient::IsSelectionCriteriaDrawModeSet(EMultiOptionDrawMode Mode) const
```

Результат определяет оператор == для левого операнда SelectionCriteriaDrawMode и правого операнда Mode.

AST · строки 41–41

```
41 Возвращает SelectionCriteriaDrawMode == Mode
```

<a id="sym-212790"></a>

## FContextualAnimViewportClient::GetSelectionCriteriaDrawMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 42 · function

```
EMultiOptionDrawMode FContextualAnimViewportClient::GetSelectionCriteriaDrawMode() const
```

AST · строки 42–42

```
42 Возвращает SelectionCriteriaDrawMode
```

<a id="sym-212791"></a>

## FContextualAnimViewportClient::SetEntryPosesDrawMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 44 · function

```
void FContextualAnimViewportClient::SetEntryPosesDrawMode(EMultiOptionDrawMode Mode)
```

Выполняет присваивание EntryPosesDrawMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в EntryPosesDrawMode значение Mode
```

<a id="sym-212792"></a>

## FContextualAnimViewportClient::IsEntryPosesDrawModeSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 45 · function

```
bool FContextualAnimViewportClient::IsEntryPosesDrawModeSet(EMultiOptionDrawMode Mode) const
```

Результат определяет оператор == для левого операнда EntryPosesDrawMode и правого операнда Mode.

AST · строки 45–45

```
45 Возвращает EntryPosesDrawMode == Mode
```

<a id="sym-212793"></a>

## FContextualAnimViewportClient::GetEntryPosesDrawMode

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimViewportClient.h, строка 46 · function

```
EMultiOptionDrawMode FContextualAnimViewportClient::GetEntryPosesDrawMode() const
```

AST · строки 46–46

```
46 Возвращает EntryPosesDrawMode
```

<a id="sym-212794"></a>

## FContextualAnimationEditorModule::StartupModule

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimationEditor.h, строка 16 · prototype

```
void FContextualAnimationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0213.md#sym-212492)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-212795"></a>

## FContextualAnimationEditorModule::ShutdownModule

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimationEditor.h, строка 17 · prototype

```
void FContextualAnimationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0213.md#sym-212493)

<a id="sym-212796"></a>

## FContextualAnimationEditorModule::Get

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/ContextualAnimationEditor.h, строка 19 · prototype

```
FContextualAnimationEditorModule & FContextualAnimationEditorModule::Get()
```

[Разбор связанной реализации](symbols-0213.md#sym-212494)

<a id="sym-212797"></a>

## FContextualAnimNotifySectionDetailCustom::MakeInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/DetailCustomizations/ContextualAnimNotifySectionDetailCustom.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FContextualAnimNotifySectionDetailCustom::MakeInstance()
```

[Разбор связанной реализации](symbols-0213.md#sym-212495)

<a id="sym-212798"></a>

## FContextualAnimNotifySectionDetailCustom::CustomizeDetails

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/DetailCustomizations/ContextualAnimNotifySectionDetailCustom.h, строка 19 · prototype

```
void FContextualAnimNotifySectionDetailCustom::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0213.md#sym-212496)

<a id="sym-212799"></a>

## FContextualAnimSceneAssetDetailCustom::MakeInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/DetailCustomizations/ContextualAnimSceneAssetDetailCustom.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FContextualAnimSceneAssetDetailCustom::MakeInstance(TSharedRef<FContextualAnimViewModel> ViewModelRef)
```

[Разбор связанной реализации](symbols-0213.md#sym-212497)

<a id="sym-212800"></a>

## FContextualAnimSceneAssetDetailCustom::FContextualAnimSceneAssetDetailCustom

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/DetailCustomizations/ContextualAnimSceneAssetDetailCustom.h, строка 18 · prototype

```
FContextualAnimSceneAssetDetailCustom::FContextualAnimSceneAssetDetailCustom(TSharedRef<FContextualAnimViewModel> ViewModelRef)
```

[Разбор связанной реализации](symbols-0213.md#sym-212498)

<a id="sym-212801"></a>

## FContextualAnimSceneAssetDetailCustom::CustomizeDetails

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/DetailCustomizations/ContextualAnimSceneAssetDetailCustom.h, строка 20 · prototype

```
void FContextualAnimSceneAssetDetailCustom::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0213.md#sym-212499)

<a id="sym-212802"></a>

## SContextualAnimAssetBrowser::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimAssetBrowser.h, строка 13 · function

```
SContextualAnimAssetBrowser::SLATE_BEGIN_ARGS(SContextualAnimAssetBrowser)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-212803"></a>

## SContextualAnimAssetBrowser::SLATE_END_ARGS

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimAssetBrowser.h, строка 14 · prototype

```
SContextualAnimAssetBrowser::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-212804"></a>

## SContextualAnimAssetBrowser::Construct

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimAssetBrowser.h, строка 16 · prototype

```
void SContextualAnimAssetBrowser::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0213.md#sym-212504)

<a id="sym-212805"></a>

## SContextualAnimAssetBrowser::~SContextualAnimAssetBrowser

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimAssetBrowser.h, строка 17 · prototype

```
SContextualAnimAssetBrowser::~SContextualAnimAssetBrowser()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-212806"></a>

## SContextualAnimAssetBrowser::OnAssetDoubleClicked

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimAssetBrowser.h, строка 22 · prototype

```
void SContextualAnimAssetBrowser::OnAssetDoubleClicked(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0213.md#sym-212505)

<a id="sym-212807"></a>

## SContextualAnimAssetBrowser::OnShouldFilterAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimAssetBrowser.h, строка 23 · prototype

```
bool SContextualAnimAssetBrowser::OnShouldFilterAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0213.md#sym-212506)

<a id="sym-212808"></a>

## SContextualAnimNewAnimSetDialog::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimNewAnimSetDialog.h, строка 15 · function

```
SContextualAnimNewAnimSetDialog::SLATE_BEGIN_ARGS(SContextualAnimNewAnimSetDialog)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-212809"></a>

## SContextualAnimNewAnimSetDialog::SContextualAnimNewAnimSetDialog

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimNewAnimSetDialog.h, строка 18 · function

```
SLATE_END_ARGS () SContextualAnimNewAnimSetDialog::SContextualAnimNewAnimSetDialog()
```

AST · строки 18–21

```
19 Инициализирует — : UserResponse(EAppReturnType::Cancel)
20 Пустое тело функции.
```

<a id="sym-212810"></a>

## SContextualAnimNewAnimSetDialog::Construct

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimNewAnimSetDialog.h, строка 23 · prototype

```
void SContextualAnimNewAnimSetDialog::Construct(const FArguments & InArgs,const TSharedRef<FContextualAnimViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-0213.md#sym-212507)

<a id="sym-212811"></a>

## SContextualAnimNewAnimSetDialog::Show

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimNewAnimSetDialog.h, строка 25 · prototype

```
EAppReturnType::Type SContextualAnimNewAnimSetDialog::Show()
```

[Разбор связанной реализации](symbols-0213.md#sym-212509)

<a id="sym-212812"></a>

## SContextualAnimNewAnimSetDialog::OnButtonClick

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimNewAnimSetDialog.h, строка 35 · prototype

```
FReply SContextualAnimNewAnimSetDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0213.md#sym-212508)

<a id="sym-212813"></a>

## FContextualAnimViewportRequiredArgs::FContextualAnimViewportRequiredArgs

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 15 · function

```
FContextualAnimViewportRequiredArgs::FContextualAnimViewportRequiredArgs(const TSharedRef<FContextualAnimAssetEditorToolkit> & InAssetEditorToolkit,const TSharedRef<FContextualAnimPreviewScene> & InPreviewScene)
```

AST · строки 15–18

```
16 Инициализирует — : AssetEditorToolkit(InAssetEditorToolkit) , PreviewScene(InPreviewScene)
18 Пустое тело функции.
```

<a id="sym-212814"></a>

## SContextualAnimViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 29 · function

```
SContextualAnimViewport::SLATE_BEGIN_ARGS(SContextualAnimViewport)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-212815"></a>

## SContextualAnimViewport::SLATE_END_ARGS

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 30 · prototype

```
SContextualAnimViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-212816"></a>

## SContextualAnimViewport::Construct

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 32 · prototype

```
void SContextualAnimViewport::Construct(const FArguments & InArgs,const FContextualAnimViewportRequiredArgs & InRequiredArgs)
```

[Разбор связанной реализации](symbols-0213.md#sym-212510)

<a id="sym-212817"></a>

## SContextualAnimViewport::~SContextualAnimViewport

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 33 · prototype

```
SContextualAnimViewport::~SContextualAnimViewport()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-212818"></a>

## SContextualAnimViewport::GetViewportWidget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 36 · prototype

```
TSharedRef<class SEditorViewport> SContextualAnimViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0213.md#sym-212520)

Комментарий исходника

```
~ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-212819"></a>

## SContextualAnimViewport::GetExtenders

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 37 · prototype

```
TSharedPtr<FExtender> SContextualAnimViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212521)

<a id="sym-212820"></a>

## SContextualAnimViewport::OnFloatingButtonClicked

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 38 · prototype

```
void SContextualAnimViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0213.md#sym-212522)

<a id="sym-212821"></a>

## SContextualAnimViewport::BindCommands

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 44 · prototype

```
void SContextualAnimViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0213.md#sym-212517)

Комментарий исходника

```
~SEditorViewport interface
```

<a id="sym-212822"></a>

## SContextualAnimViewport::MakeEditorViewportClient

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 45 · prototype

```
TSharedRef<FEditorViewportClient> SContextualAnimViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0213.md#sym-212518)

<a id="sym-212823"></a>

## SContextualAnimViewport::BuildViewportToolbar

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 46 · prototype

```
TSharedPtr<SWidget> SContextualAnimViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0213.md#sym-212519)

<a id="sym-212824"></a>

## SContextualAnimViewport::OnGetViewportBorderBrush

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 47 · prototype

```
const FSlateBrush * SContextualAnimViewport::OnGetViewportBorderBrush() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212515)

<a id="sym-212825"></a>

## SContextualAnimViewport::OnGetViewportBorderColorAndOpacity

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewport.h, строка 48 · prototype

```
FSlateColor SContextualAnimViewport::OnGetViewportBorderColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212516)

<a id="sym-212826"></a>

## SContextualAnimViewportToolBar::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewportToolbar.h, строка 12 · function

```
SContextualAnimViewportToolBar::SLATE_BEGIN_ARGS(SContextualAnimViewportToolBar)
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-212827"></a>

## SContextualAnimViewportToolBar::SLATE_END_ARGS

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewportToolbar.h, строка 15 · prototype

```
SContextualAnimViewportToolBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-212828"></a>

## SContextualAnimViewportToolBar::GenerateShowMenu

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/Public/SContextualAnimViewportToolbar.h, строка 20 · prototype

```
TSharedRef<SWidget> SContextualAnimViewportToolBar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212524)

Комментарий исходника

```
~SCommonEditorViewportToolbarBase interface
```

<a id="sym-212829"></a>

## UAnimGraphNode_RemapCurves::CanVerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 17 · function

```
bool UAnimGraphNode_RemapCurves::CanVerifyExpressions() const
```

AST · строки 17–24

```
19 Если (const FAnimNode_RemapCurves* DebuggedNode = GetDebuggedNode())
21   Возвращает DebuggedNode->CanVerifyExpressions()
23 Возвращает false
```

<a id="sym-212830"></a>

## UAnimGraphNode_RemapCurves::VerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 27 · function

```
void UAnimGraphNode_RemapCurves::VerifyExpressions()
```

AST · строки 27–53

```
29 Если (const FAnimNode_RemapCurves* DebuggedNode = GetDebuggedNode())
31   Объявляет — const USkeletalMeshComponent* Component = GetDebuggedComponent();
33   Объявляет — TArray<FString> Results;
34   Вызывает DebuggedNode->VerifyExpressions(Component, Component, [&Results](const FString& InMessage){ Results.Add(InMessage); })
39   Если (!Results.IsEmpty() && (!bHasCompilerMessage || ErrorType > EMessageSeverity::Warning))
41     Записывает в ErrorMsg значение FString::Join(Results, TEXT("\n"))
42     Записывает в ErrorType значение EMessageSeverity::Warning
43     Записывает в bHasCompilerMessage значение true
46     Объявляет — TSharedPtr<SGraphNode> Widget = DEPRECATED_NodeWidget.Pin();
47     Если (Widget)
49       Вызывает Widget->RefreshErrorInfo()
```

<a id="sym-212831"></a>

## UAnimGraphNode_RemapCurves::VerifyExpressions::__anon125d4c800102

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 34 · function

```
UAnimGraphNode_RemapCurves::VerifyExpressions::__anon125d4c800102(const FString& InMessage)
```

Лямбда AST · строки 34–36

```
34 Захват лямбды — [&Results]
35 Вызывает Results.Add(InMessage)
```

<a id="sym-212832"></a>

## UAnimGraphNode_RemapCurves::GetNodeTitle

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 56 · function

```
FText UAnimGraphNode_RemapCurves::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Remap Curves". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает LOCTEXT("NodeTitle", "Remap Curves")
```

<a id="sym-212833"></a>

## UAnimGraphNode_RemapCurves::GetTooltipText

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 61 · function

```
FText UAnimGraphNode_RemapCurves::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "The Remap Curves node allows applying mathematical expressions on the pose's curve.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает LOCTEXT("Tooltip", "The Remap Curves node allows applying mathematical expressions on the pose's curve.")
```

<a id="sym-212834"></a>

## UAnimGraphNode_RemapCurves::GetMenuCategory

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 67 · function

```
FText UAnimGraphNode_RemapCurves::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Animation|Curve Expression". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает LOCTEXT("NodeCategory", "Animation|Curve Expression")
```

<a id="sym-212835"></a>

## UAnimGraphNode_RemapCurves::GetOutputLinkAttributes

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 73 · function

```
void UAnimGraphNode_RemapCurves::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

Передаёт управление OutAttributes.Add с аргументами UE::Anim::FAttributes::Curves. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Curves)
```

<a id="sym-212836"></a>

## UAnimGraphNode_RemapCurves::CustomizePinData

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 79 · function

```
void UAnimGraphNode_RemapCurves::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 79–91

```
81 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
83 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RemapCurvesBase, CurveExpressionsDataAsset))
85   Записывает в Pin->bHidden значение (Node.ExpressionSource != ERemapCurvesExpressionSource::DataAsset)
87 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RemapCurvesBase, CurveExpressions))
89   Записывает в Pin->bHidden значение (Node.ExpressionSource != ERemapCurvesExpressionSource::ExpressionMap)
```

<a id="sym-212837"></a>

## UAnimGraphNode_RemapCurves::PostEditChangeProperty

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 94 · function

```
void UAnimGraphNode_RemapCurves::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 94–127

```
96 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
98 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
99 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FCurveExpressionList, AssignmentExpressions) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_RemapCurves, ExpressionSource))
102   Вызывает Node.ParseAndCacheExpressions()
104 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_RemapCurvesBase, ExpressionSource))
107   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeExpressionSource", "Change Expression Source"));
108   Вызывает Modify()
110   Перебор — for (UEdGraphPin* Pin: Pins)
112     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RemapCurvesBase, CurveExpressionsDataAsset) && Node.ExpressionSource != ERemapCurvesExpressionSource::DataAsset)
115       Вызывает Pin->BreakAllPinLinks()
117     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RemapCurvesBase, CurveExpressions) && Node.ExpressionSource != ERemapCurvesExpressionSource::ExpressionMap)
120       Вызывает Pin->BreakAllPinLinks()
124   Вызывает ReconstructNode()
125   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-212838"></a>

## UAnimGraphNode_RemapCurves::GetDebuggedComponent

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 130 · function

```
USkeletalMeshComponent * UAnimGraphNode_RemapCurves::GetDebuggedComponent() const
```

AST · строки 130–144

```
132 Если (const UObject* ObjectBeingDebugged = GetAnimBlueprint()->GetObjectBeingDebugged())
134   Если (const UAnimInstance* InstanceBeingDebugged = Cast<const UAnimInstance>(ObjectBeingDebugged))
136     Объявляет — USkeletalMeshComponent* Component = InstanceBeingDebugged->GetSkelMeshComponent();
137     Если (Component != nullptr && Component->GetAnimInstance() != nullptr)
139       Возвращает Component
143 Возвращает nullptr
```

<a id="sym-212839"></a>

## UAnimGraphNode_RemapCurves::GetDebuggedNode

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurves.cpp, строка 147 · function

```
FAnimNode_RemapCurves * UAnimGraphNode_RemapCurves::GetDebuggedNode() const
```

AST · строки 147–155

```
149 Если (USkeletalMeshComponent* Component = GetDebuggedComponent(); Component != nullptr)
151   Возвращает static_cast<FAnimNode_RemapCurves*>(FindDebugAnimNode(Component))
154 Возвращает nullptr
```

<a id="sym-212840"></a>

## UAnimGraphNode_RemapCurvesFromMesh::CanVerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 18 · function

```
bool UAnimGraphNode_RemapCurvesFromMesh::CanVerifyExpressions() const
```

AST · строки 18–25

```
20 Если (const FAnimNode_RemapCurvesFromMesh* DebuggedNode = GetDebuggedNode())
22   Возвращает DebuggedNode->CanVerifyExpressions()
24 Возвращает false
```

<a id="sym-212841"></a>

## UAnimGraphNode_RemapCurvesFromMesh::VerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 28 · function

```
void UAnimGraphNode_RemapCurvesFromMesh::VerifyExpressions()
```

AST · строки 28–63

```
30 Если (const FAnimNode_RemapCurvesFromMesh* DebuggedNode = GetDebuggedNode())
32   Объявляет — const USkeletalMeshComponent* TargetComponent = GetDebuggedComponent();
33   Объявляет — const USkeletalMeshComponent* SourceComponent = nullptr;
34   Если (Node.SourceMeshComponent.IsValid())
36     Записывает в SourceComponent значение Node.SourceMeshComponent.Get()
38   Иначе
38     Если (Node.bUseAttachedParent && TargetComponent)
40       Записывает в SourceComponent значение Cast<USkeletalMeshComponent>(TargetComponent->GetAttachParent())
43   Объявляет — TArray<FString> Results;
44   Вызывает DebuggedNode->VerifyExpressions(TargetComponent, SourceComponent, [&Results](const FString& InMessage){ Results.Add(InMessage); })
49   Если (!Results.IsEmpty() && (!bHasCompilerMessage || ErrorType > EMessageSeverity::Warning))
51     Записывает в ErrorMsg значение FString::Join(Results, TEXT("\n"))
52     Записывает в ErrorType значение EMessageSeverity::Warning
53     Записывает в bHasCompilerMessage значение true
56     Объявляет — TSharedPtr<SGraphNode> Widget = DEPRECATED_NodeWidget.Pin();
57     Если (Widget)
59       Вызывает Widget->RefreshErrorInfo()
```

<a id="sym-212842"></a>

## UAnimGraphNode_RemapCurvesFromMesh::VerifyExpressions::__anond71e6a410102

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 44 · function

```
UAnimGraphNode_RemapCurvesFromMesh::VerifyExpressions::__anond71e6a410102(const FString& InMessage)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — [&Results]
45 Вызывает Results.Add(InMessage)
```

<a id="sym-212843"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetNodeTitle

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 66 · function

```
FText UAnimGraphNode_RemapCurvesFromMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Remap Curves From Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает LOCTEXT("NodeTitle", "Remap Curves From Mesh")
```

<a id="sym-212844"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetTooltipText

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 71 · function

```
FText UAnimGraphNode_RemapCurvesFromMesh::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "The Remap Curves From Mesh node copies curves from another component to this. Can be used to map any curve to any and perform mathematical operations on them.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает LOCTEXT("Tooltip", "The Remap Curves From Mesh node copies curves from another component to this. Can be used to map any curve to any and perform mathematical operations on them.")
```

<a id="sym-212845"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetMenuCategory

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 77 · function

```
FText UAnimGraphNode_RemapCurvesFromMesh::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Animation|Curve Expression". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает LOCTEXT("NodeCategory", "Animation|Curve Expression")
```

<a id="sym-212846"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetOutputLinkAttributes

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 83 · function

```
void UAnimGraphNode_RemapCurvesFromMesh::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

Передаёт управление OutAttributes.Add с аргументами UE::Anim::FAttributes::Curves. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Curves)
```

<a id="sym-212847"></a>

## UAnimGraphNode_RemapCurvesFromMesh::CustomizePinData

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 89 · function

```
void UAnimGraphNode_RemapCurvesFromMesh::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 89–101

```
91 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
93 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RemapCurvesBase, CurveExpressionsDataAsset))
95   Записывает в Pin->bHidden значение (Node.ExpressionSource != ERemapCurvesExpressionSource::DataAsset)
97 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RemapCurvesBase, CurveExpressions))
99   Записывает в Pin->bHidden значение (Node.ExpressionSource != ERemapCurvesExpressionSource::ExpressionMap)
```

<a id="sym-212848"></a>

## UAnimGraphNode_RemapCurvesFromMesh::PostEditChangeProperty

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 104 · function

```
void UAnimGraphNode_RemapCurvesFromMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 104–137

```
106 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
108 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
109 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FCurveExpressionList, AssignmentExpressions) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_RemapCurvesFromMesh, ExpressionSource))
112   Вызывает Node.ParseAndCacheExpressions()
114 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_RemapCurvesBase, ExpressionSource))
117   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeExpressionSource", "Change Expression Source"));
118   Вызывает Modify()
120   Перебор — for (UEdGraphPin* Pin: Pins)
122     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RemapCurvesBase, CurveExpressionsDataAsset) && Node.ExpressionSource != ERemapCurvesExpressionSource::DataAsset)
125       Вызывает Pin->BreakAllPinLinks()
127     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RemapCurvesBase, CurveExpressions) && Node.ExpressionSource != ERemapCurvesExpressionSource::ExpressionMap)
130       Вызывает Pin->BreakAllPinLinks()
134   Вызывает ReconstructNode()
135   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-212849"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetDebuggedComponent

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 139 · function

```
USkeletalMeshComponent * UAnimGraphNode_RemapCurvesFromMesh::GetDebuggedComponent() const
```

AST · строки 139–153

```
141 Если (const UObject* ObjectBeingDebugged = GetAnimBlueprint()->GetObjectBeingDebugged())
143   Если (const UAnimInstance* InstanceBeingDebugged = Cast<const UAnimInstance>(ObjectBeingDebugged))
145     Объявляет — USkeletalMeshComponent* Component = InstanceBeingDebugged->GetSkelMeshComponent();
146     Если (Component != nullptr && Component->GetAnimInstance() != nullptr)
148       Возвращает Component
152 Возвращает nullptr
```

<a id="sym-212850"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetDebuggedNode

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AnimGraphNode_RemapCurvesFromMesh.cpp, строка 156 · function

```
FAnimNode_RemapCurvesFromMesh * UAnimGraphNode_RemapCurvesFromMesh::GetDebuggedNode() const
```

AST · строки 156–164

```
158 Если (USkeletalMeshComponent* Component = GetDebuggedComponent(); Component != nullptr)
160   Возвращает static_cast<FAnimNode_RemapCurvesFromMesh*>(FindDebugAnimNode(Component))
163 Возвращает nullptr
```

<a id="sym-212851"></a>

## UAssetDefinition_CurveExpressionsDataAsset::PerformAssetDiff

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.cpp, строка 11 · function

```
EAssetCommandResult UAssetDefinition_CurveExpressionsDataAsset::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 11–24

```
13 Если (DiffArgs.OldAsset == nullptr && DiffArgs.NewAsset == nullptr)
15   Возвращает EAssetCommandResult::Unhandled
17 Объявляет — const TSharedRef<SDetailsDiff> DetailsDiff = SDetailsDiff::CreateDiffWindow(DiffArgs.OldAsset, DiffArgs.NewAsset, DiffArgs.OldRevision, DiffArgs.NewRevision, UCurveExpressionsDataAsset::StaticClass());
19 Если (!FPackageName::IsTempPackage(DiffArgs.NewAsset->GetPackage()->GetName()))
21   Вызывает DetailsDiff->SetOutputObject(DiffArgs.NewAsset)
23 Возвращает EAssetCommandResult::Handled
```

<a id="sym-212852"></a>

## UAssetDefinition_CurveExpressionsDataAsset::CanMerge

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.cpp, строка 26 · function

```
bool UAssetDefinition_CurveExpressionsDataAsset::CanMerge() const
```

AST · строки 26–32

```
29 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(UDataAsset::StaticClass());
30 Вызывает check(AssetDefinition)
31 Возвращает AssetDefinition->CanMerge()
```

<a id="sym-212853"></a>

## UAssetDefinition_CurveExpressionsDataAsset::Merge

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.cpp, строка 34 · function

```
EAssetCommandResult UAssetDefinition_CurveExpressionsDataAsset::Merge(const FAssetAutomaticMergeArgs & MergeArgs) const
```

AST · строки 34–40

```
37 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(UDataAsset::StaticClass());
38 Вызывает check(AssetDefinition)
39 Возвращает AssetDefinition->Merge(MergeArgs)
```

<a id="sym-212854"></a>

## UAssetDefinition_CurveExpressionsDataAsset::Merge

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.cpp, строка 42 · function

```
EAssetCommandResult UAssetDefinition_CurveExpressionsDataAsset::Merge(const FAssetManualMergeArgs & MergeArgs) const
```

AST · строки 42–48

```
45 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(UDataAsset::StaticClass());
46 Вызывает check(AssetDefinition)
47 Возвращает AssetDefinition->Merge(MergeArgs)
```

<a id="sym-212855"></a>

## UAssetDefinition_CurveExpressionsDataAsset::GetAssetDisplayName

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.h, строка 18 · function

```
FText UAssetDefinition_CurveExpressionsDataAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "CurveExpressionEditor", "CurveExpressionDataAsset", "Curve Expression Data Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("CurveExpressionEditor", "CurveExpressionDataAsset", "Curve Expression Data Asset")
```

<a id="sym-212856"></a>

## UAssetDefinition_CurveExpressionsDataAsset::GetAssetColor

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.h, строка 19 · function

```
FLinearColor UAssetDefinition_CurveExpressionsDataAsset::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(201, 29, 85))
```

<a id="sym-212857"></a>

## UAssetDefinition_CurveExpressionsDataAsset::GetAssetClass

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CurveExpressionsDataAsset::GetAssetClass() const
```

Возвращает результат UCurveExpressionsDataAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UCurveExpressionsDataAsset::StaticClass()
```

<a id="sym-212858"></a>

## UAssetDefinition_CurveExpressionsDataAsset::GetAssetCategories

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CurveExpressionsDataAsset::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { EAssetCategoryPaths::Animation / NSLOCTEXT("CurveExpressionEditor", "CurveExpressionAssetMenu", "Curve Expressions") };
24 Возвращает Categories
```

<a id="sym-212859"></a>

## UAssetDefinition_CurveExpressionsDataAsset::PerformAssetDiff

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.h, строка 26 · prototype

```
EAssetCommandResult UAssetDefinition_CurveExpressionsDataAsset::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212851)

<a id="sym-212860"></a>

## UAssetDefinition_CurveExpressionsDataAsset::CanMerge

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.h, строка 27 · prototype

```
bool UAssetDefinition_CurveExpressionsDataAsset::CanMerge() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212852)

<a id="sym-212861"></a>

## UAssetDefinition_CurveExpressionsDataAsset::Merge

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.h, строка 28 · prototype

```
EAssetCommandResult UAssetDefinition_CurveExpressionsDataAsset::Merge(const FAssetAutomaticMergeArgs & MergeArgs) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212853)

<a id="sym-212862"></a>

## UAssetDefinition_CurveExpressionsDataAsset::Merge

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/AssetDefinition_CurveExpressionsDataAsset.h, строка 29 · prototype

```
EAssetCommandResult UAssetDefinition_CurveExpressionsDataAsset::Merge(const FAssetManualMergeArgs & MergeArgs) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212854)

<a id="sym-212863"></a>

## FAnimGraphNode_RemapCurvesDebuggingCustomization::MakeInstance

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FAnimGraphNode_RemapCurvesDebuggingCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FAnimGraphNode_RemapCurvesDebuggingCustomization>()
```

<a id="sym-212864"></a>

## FAnimGraphNode_RemapCurvesDebuggingCustomization::CustomizeDetails

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.cpp, строка 25 · function

```
void FAnimGraphNode_RemapCurvesDebuggingCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 25–77

```
29 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
30 Вызывает InDetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
32 Объявляет — TArray<TWeakObjectPtr<UObject>> RemapNodes;
33 Перебор — for (TWeakObjectPtr<UObject> Object: ObjectsBeingCustomized)
35   Если (Cast<IRemapCurvesDebuggingProvider>(Object.Get()))
37     Вызывает RemapNodes.Add(Object)
41 Объявляет — IDetailCategoryBuilder& DebuggingCategory = InDetailBuilder.EditCategory("Debugging");
42 Операция — DebuggingCategory.AddCustomRow(LOCTEXT("Debugging", "Debugging")) .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("VerifyExpressions", "Verify Expressions")) .ToolTipText(LOCTEXT("VerifyExpressions_Tooltip", "Verify all the expressions as applied to the currently debugged object. If debugging is not active, no verification is done. Verification output is sent to the output log.")) .OnClicked_Lambda([this, RemapNodes]() { for (TWeakObjectPtr<UObject> Object: RemapNodes) { if (IRemapCurvesDebuggingProvider* RemapNode = Cast<IRemapCurvesDebuggingProvider>(Object.Get())) { RemapNode->VerifyExpressions(); } } return FReply::Handled(); }) .IsEnabled_Lambda([this, RemapNodes]() { for (TWeakObjectPtr<UObject> Object: RemapNodes) { if (const IRemapCurvesDebuggingProvider* RemapNode = Cast<IRemapCurvesDebuggingProvider>(Object.Get())) { return RemapNode->CanVerifyExpressions(); } } return false; }) ] ]
```

<a id="sym-212865"></a>

## FAnimGraphNode_RemapCurvesDebuggingCustomization::CustomizeDetails::__anon851da2ab0102

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.cpp, строка 54 · function

```
FAnimGraphNode_RemapCurvesDebuggingCustomization::CustomizeDetails::__anon851da2ab0102()
```

Лямбда AST · строки 54–63

```
53 Захват лямбды — [this, RemapNodes]
55 Перебор — for (TWeakObjectPtr<UObject> Object: RemapNodes)
57   Если (IRemapCurvesDebuggingProvider* RemapNode = Cast<IRemapCurvesDebuggingProvider>(Object.Get()))
59     Вызывает RemapNode->VerifyExpressions()
62 Возвращает FReply::Handled()
```

<a id="sym-212866"></a>

## FAnimGraphNode_RemapCurvesDebuggingCustomization::CustomizeDetails::__anon851da2ab0202

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.cpp, строка 65 · function

```
FAnimGraphNode_RemapCurvesDebuggingCustomization::CustomizeDetails::__anon851da2ab0202()
```

Лямбда AST · строки 65–74

```
64 Захват лямбды — [this, RemapNodes]
66 Перебор — for (TWeakObjectPtr<UObject> Object: RemapNodes)
68   Если (const IRemapCurvesDebuggingProvider* RemapNode = Cast<IRemapCurvesDebuggingProvider>(Object.Get()))
70     Возвращает RemapNode->CanVerifyExpressions()
73 Возвращает false
```

<a id="sym-212867"></a>

## FCurveExpressionListCustomization::MakeInstance

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.cpp, строка 80 · function

```
TSharedRef<IPropertyTypeCustomization> FCurveExpressionListCustomization::MakeInstance()
```

AST · строки 80–83

```
82 Возвращает MakeShared<FCurveExpressionListCustomization>()
```

<a id="sym-212868"></a>

## FCurveExpressionListCustomization::CustomizeHeader

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.cpp, строка 86 · function

```
void FCurveExpressionListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 86–151

```
92 Записывает в AssignmentExpressionsProperty значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCurveExpressionList, AssignmentExpressions))
94 Объявляет — const FScrollBarStyle& ScrollBarStyle = FCurveExpressionEditorStyle::Get().GetWidgetStyle<FScrollBarStyle>("TextEditor.ScrollBar");
96 Записывает в HorizontalScrollbar значение SNew(SScrollBar) .Style(&ScrollBarStyle) .AlwaysShowScrollbar(true) .Orientation(Orient_Horizontal) .Thickness(FVector2D(6.0f, 6.0f))
103 Записывает в VerticalScrollbar значение SNew(SScrollBar) .Style(&ScrollBarStyle) .AlwaysShowScrollbar(true) .Orientation(Orient_Vertical) .Thickness(FVector2D(6.0f, 6.0f))
110 Объявляет — const FEditableTextBoxStyle &TextBoxStyle = FCurveExpressionEditorStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("TextEditor.EditableTextBox");
111 Объявляет — const FSlateFontInfo &Font = TextBoxStyle.TextStyle.Font;
113 Операция — InHeaderRow .WholeRowContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ InPropertyHandle->CreatePropertyNameWidget() ] + SVerticalBox::Slot() .MaxHeight(400.0f) [ SNew(SBorder) .BorderImage(FCurveExpressionEditorStyle::Get().GetBrush("TextEditor.Border")) .BorderBackgroundColor(FLinearColor::Black) [ SAssignNew(TextEditor, SMultiLineEditableTextBox) .Font(Font) .Style(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Text_Lambda([this]() { FString Text; AssignmentExpressionsProperty->GetValue(Text); return FText::FromString(Text); }) .OnTextChanged_Lambda([this](const FText& InText) { AssignmentExpressionsProperty->SetValue(InText.ToString()); }) // By default, the Tab key gets routed to "next widget". We want to disable that behaviour. .OnIsTypedCharValid_Lambda([](const TCHAR InChar) { return true; }) .AutoWrapText(false) .HScrollBar(HorizontalScrollbar) .VScrollBar(VerticalScrollbar) ] ] ]
```

<a id="sym-212869"></a>

## FCurveExpressionListCustomization::CustomizeHeader::__anon851da2ab0302

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.cpp, строка 134 · function

```
FCurveExpressionListCustomization::CustomizeHeader::__anon851da2ab0302()
```

Лямбда AST · строки 134–138

```
133 Захват лямбды — [this]
135 Объявляет — FString Text;
136 Вызывает AssignmentExpressionsProperty->GetValue(Text)
137 Возвращает FText::FromString(Text)
```

<a id="sym-212870"></a>

## FCurveExpressionListCustomization::CustomizeHeader::__anon851da2ab0402

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.cpp, строка 140 · function

```
FCurveExpressionListCustomization::CustomizeHeader::__anon851da2ab0402(const FText& InText)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [this]
141 Вызывает AssignmentExpressionsProperty->SetValue(InText.ToString())
```

<a id="sym-212871"></a>

## FCurveExpressionListCustomization::CustomizeHeader::__anon851da2ab0502

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.cpp, строка 144 · function

```
FCurveExpressionListCustomization::CustomizeHeader::__anon851da2ab0502(const TCHAR InChar)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — []
144 Возвращает true
```

<a id="sym-212872"></a>

## FAnimGraphNode_RemapCurvesDebuggingCustomization::MakeInstance

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FAnimGraphNode_RemapCurvesDebuggingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0213.md#sym-212863)

<a id="sym-212873"></a>

## FAnimGraphNode_RemapCurvesDebuggingCustomization::CustomizeDetails

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.h, строка 20 · prototype

```
void FAnimGraphNode_RemapCurvesDebuggingCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0213.md#sym-212864)

Комментарий исходника

```
IDetailCustomization overrides
```

<a id="sym-212874"></a>

## FCurveExpressionListCustomization::MakeInstance

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.h, строка 28 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCurveExpressionListCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0213.md#sym-212867)

<a id="sym-212875"></a>

## FCurveExpressionListCustomization::CustomizeHeader

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.h, строка 31 · prototype

```
void FCurveExpressionListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0213.md#sym-212868)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-212876"></a>

## FCurveExpressionListCustomization::CustomizeChildren

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionDetailsCustomization.h, строка 36 · function

```
void FCurveExpressionListCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 36–39

```
39 Пустое тело функции.
```

<a id="sym-212877"></a>

## UE::CurveExpressionEditor::FModule::StartupModule

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorModule.cpp, строка 17 · function

```
void UE::CurveExpressionEditor::FModule::StartupModule()
```

AST · строки 17–53

```
19 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
20 Объявляет — auto RegisterPropertyCustomization = [&](FName InStructName, auto InCustomizationFactory) { PropertyModule.RegisterCustomPropertyTypeLayout( InStructName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(InCustomizationFactory) ); CustomizedProperties.Add(InStructName); };
28 Объявляет — auto RegisterClassCustomization = [&](FName InClassName, auto InCustomizationFactory) { PropertyModule.RegisterCustomClassLayout( InClassName, FOnGetDetailCustomizationInstance::CreateStatic(InCustomizationFactory) ); CustomizedClasses.Add(InClassName); };
37 Вызывает FCurveExpressionEditorStyle::Register()
39 Вызывает RegisterPropertyCustomization( FCurveExpressionList::StaticStruct()->GetFName(), &FCurveExpressionListCustomization::MakeInstance )
44 Вызывает RegisterClassCustomization( UAnimGraphNode_RemapCurves::StaticClass()->GetFName(), &FAnimGraphNode_RemapCurvesDebuggingCustomization::MakeInstance )
49 Вызывает RegisterClassCustomization( UAnimGraphNode_RemapCurvesFromMesh::StaticClass()->GetFName(), &FAnimGraphNode_RemapCurvesDebuggingCustomization::MakeInstance )
```

<a id="sym-212878"></a>

## UE::CurveExpressionEditor::FModule::StartupModule::__anonb48708990102

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorModule.cpp, строка 21 · function

```
UE::CurveExpressionEditor::FModule::StartupModule::__anonb48708990102(FName InStructName, auto InCustomizationFactory)
```

Лямбда AST · строки 21–27

```
20 Захват лямбды — [&]
22 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( InStructName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(InCustomizationFactory) )
26 Вызывает CustomizedProperties.Add(InStructName)
```

<a id="sym-212879"></a>

## UE::CurveExpressionEditor::FModule::StartupModule::__anonb48708990202

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorModule.cpp, строка 29 · function

```
UE::CurveExpressionEditor::FModule::StartupModule::__anonb48708990202(FName InClassName, auto InCustomizationFactory)
```

Лямбда AST · строки 29–35

```
28 Захват лямбды — [&]
30 Вызывает PropertyModule.RegisterCustomClassLayout( InClassName, FOnGetDetailCustomizationInstance::CreateStatic(InCustomizationFactory) )
34 Вызывает CustomizedClasses.Add(InClassName)
```

<a id="sym-212880"></a>

## UE::CurveExpressionEditor::FModule::ShutdownModule

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorModule.cpp, строка 54 · function

```
void UE::CurveExpressionEditor::FModule::ShutdownModule()
```

AST · строки 54–69

```
56 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
58   Перебор — for (const FName& PropertyName: CustomizedProperties)
60     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(PropertyName)
62   Перебор — for (const FName& ClassName: CustomizedClasses)
64     Вызывает PropertyModule->UnregisterCustomClassLayout(ClassName)
68 Вызывает FCurveExpressionEditorStyle::Unregister()
```

<a id="sym-212881"></a>

## FCurveExpressionEditorStyle::Get

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorStyle.cpp, строка 15 · function

```
FCurveExpressionEditorStyle & FCurveExpressionEditorStyle::Get()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FCurveExpressionEditorStyle Instance;
18 Возвращает Instance
```

<a id="sym-212882"></a>

## FCurveExpressionEditorStyle::Register

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorStyle.cpp, строка 22 · function

```
void FCurveExpressionEditorStyle::Register()
```

AST · строки 22–25

```
24 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-212883"></a>

## FCurveExpressionEditorStyle::Unregister

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorStyle.cpp, строка 28 · function

```
void FCurveExpressionEditorStyle::Unregister()
```

AST · строки 28–31

```
30 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-212884"></a>

## FCurveExpressionEditorStyle::FCurveExpressionEditorStyle

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorStyle.cpp, строка 34 · function

```
FCurveExpressionEditorStyle::FCurveExpressionEditorStyle()
```

AST · строки 34–71

```
34 Инициализирует — : FSlateStyleSet("CurveExpressionEditorStyle")
37 Объявляет — static const FSlateColor DefaultForeground(FLinearColor(0.72f, 0.72f, 0.72f, 1.f));
39 Вызывает FSlateStyleSet::SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/Animation/CurveExpression/Resources"))
43 Объявляет — const FSlateFontInfo Consolas10 = FCoreStyle::GetDefaultFontStyle("Mono", 9);
45 Объявляет — const FTextBlockStyle NormalText = FTextBlockStyle() .SetFont(Consolas10) .SetColorAndOpacity(FLinearColor::White) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetHighlightColor(FLinearColor(0.02f, 0.3f, 0.0f)) .SetHighlightShape(BOX_BRUSH("Images/TextBlockHighlightShape", FMargin(3.f / 8.f)));
53 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
54 Объявляет — const FTextBlockStyle ErrorText = FTextBlockStyle(NormalText) .SetUnderlineBrush(IMAGE_BRUSH("Images/White", Icon8x8, FLinearColor::Red, ESlateBrushTileType::Both)) .SetColorAndOpacity(FLinearColor::Red);
58 Вызывает Set("TextEditor.NormalText", NormalText)
60 Вызывает Set("TextEditor.Border", new BOX_BRUSH("Images/TextEditorBorder", FMargin(4.0f/16.0f), FLinearColor(0.02f,0.02f,0.02f,1)))
62 Объявляет — const FEditableTextBoxStyle EditableTextBoxStyle = FEditableTextBoxStyle(FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .SetTextStyle(NormalText);
65 Вызывает Set("TextEditor.EditableTextBox", EditableTextBoxStyle)
67 Объявляет — const FScrollBarStyle ScrollBarStyle = FScrollBarStyle(FCoreStyle::Get().GetWidgetStyle<FScrollBarStyle>("ScrollBar")) .SetThickness(6.0f);
69 Вызывает Set("TextEditor.ScrollBar", ScrollBarStyle)
```

<a id="sym-212885"></a>

## FCurveExpressionEditorStyle::Get

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorStyle.h, строка 11 · prototype

```
FCurveExpressionEditorStyle & FCurveExpressionEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0213.md#sym-212881)

<a id="sym-212886"></a>

## FCurveExpressionEditorStyle::Register

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorStyle.h, строка 13 · prototype

```
void FCurveExpressionEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0213.md#sym-212882)

<a id="sym-212887"></a>

## FCurveExpressionEditorStyle::Unregister

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorStyle.h, строка 14 · prototype

```
void FCurveExpressionEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0213.md#sym-212883)

<a id="sym-212888"></a>

## FCurveExpressionEditorStyle::FCurveExpressionEditorStyle

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionEditorStyle.h, строка 17 · prototype

```
FCurveExpressionEditorStyle::FCurveExpressionEditorStyle()
```

[Разбор связанной реализации](symbols-0213.md#sym-212884)

<a id="sym-212889"></a>

## UCurveExpressionsDataAssetFactory::UCurveExpressionsDataAssetFactory

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionsDataAssetFactory.cpp, строка 9 · function

```
UCurveExpressionsDataAssetFactory::UCurveExpressionsDataAssetFactory()
```

AST · строки 9–14

```
11 Записывает в SupportedClass значение UCurveExpressionsDataAsset::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
```

<a id="sym-212890"></a>

## UCurveExpressionsDataAssetFactory::FactoryCreateNew

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionsDataAssetFactory.cpp, строка 16 · function

```
UObject * UCurveExpressionsDataAssetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 16–26

```
25 Возвращает NewObject<UCurveExpressionsDataAsset>(InParent, InClass, InName, InFlags)
```

<a id="sym-212891"></a>

## UCurveExpressionsDataAssetFactory::UCurveExpressionsDataAssetFactory

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionsDataAssetFactory.h, строка 15 · prototype

```
UCurveExpressionsDataAssetFactory::UCurveExpressionsDataAssetFactory()
```

[Разбор связанной реализации](symbols-0213.md#sym-212889)

<a id="sym-212892"></a>

## UCurveExpressionsDataAssetFactory::FactoryCreateNew

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/CurveExpressionsDataAssetFactory.h, строка 18 · prototype

```
UObject * UCurveExpressionsDataAssetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0213.md#sym-212890)

Комментарий исходника

```
UFactory overrides
```

<a id="sym-212893"></a>

## FNodeHandler_MakeCurveExpressionMap::FNodeHandler_MakeCurveExpressionMap

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 23 · function

```
FNodeHandler_MakeCurveExpressionMap::FNodeHandler_MakeCurveExpressionMap(FKismetCompilerContext & InCompilerContext)
```

AST · строки 23–27

```
23 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
25 Пустое тело функции.
```

<a id="sym-212894"></a>

## FNodeHandler_MakeCurveExpressionMap::RegisterNets

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 29 · function

```
void FNodeHandler_MakeCurveExpressionMap::RegisterNets(FKismetFunctionContext & InContext,UEdGraphNode * InNode)
```

AST · строки 29–39

```
31 Вызывает FNodeHandlingFunctor::RegisterNets(InContext, InNode)
33 Объявляет — UEdGraphPin* OutputPin = CastChecked<UK2Node_MakeCurveExpressionMap>(InNode)->GetOutputPin();
35 Объявляет — FBPTerminal* Terminal = InContext.CreateLocalTerminalFromPinAutoChooseScope(OutputPin, InContext.NetNameMap->MakeValidName(OutputPin));
36 Записывает в Terminal->bPassedByReference значение false
37 Записывает в Terminal->Source значение InNode
38 Вызывает InContext.NetMap.Add(OutputPin, Terminal)
```

<a id="sym-212895"></a>

## FNodeHandler_MakeCurveExpressionMap::Compile

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 41 · function

```
void FNodeHandler_MakeCurveExpressionMap::Compile(FKismetFunctionContext & InContext,UEdGraphNode * InNode)
```

AST · строки 41–80

```
43 Объявляет — const UK2Node_MakeCurveExpressionMap* MapNode = CastChecked<UK2Node_MakeCurveExpressionMap>(InNode);
44 Объявляет — const UEdGraphPin* OutputPin = MapNode->GetOutputPin();
46 Объявляет — FBPTerminal** ContainerTerm = InContext.NetMap.Find(OutputPin);
47 Если (!ensure(ContainerTerm))
49   Завершает вызов без значения
53 Объявляет — FBlueprintCompiledStatement& CreateMapStatement = InContext.AppendStatementForNode(InNode);
54 Записывает в CreateMapStatement.Type значение KCST_CreateMap
55 Записывает в CreateMapStatement.LHS значение *ContainerTerm
57 Объявляет — FEdGraphPinType KeyType, ValueType;
58 Записывает в KeyType.PinCategory значение UEdGraphSchema_K2::PC_Name
59 Записывает в ValueType.PinCategory значение UEdGraphSchema_K2::PC_String
61 Перебор — for(TTuple<FName, FString>& Item: MapNode->GetExpressionMap())
63   Объявляет — FBPTerminal* KeyTerminal = new FBPTerminal();
64   Записывает в KeyTerminal->Name значение Item.Key.ToString()
65   Записывает в KeyTerminal->Type значение KeyType
66   Записывает в KeyTerminal->Source значение InNode
67   Записывает в KeyTerminal->bIsLiteral значение true
68   Вызывает InContext.Literals.Add(KeyTerminal)
70   Объявляет — FBPTerminal* ValueTerminal = new FBPTerminal();
71   Записывает в ValueTerminal->Name значение MoveTemp(Item.Value)
72   Записывает в ValueTerminal->Type значение ValueType
73   Записывает в ValueTerminal->Source значение InNode
74   Записывает в ValueTerminal->bIsLiteral значение true
75   Вызывает InContext.Literals.Add(ValueTerminal)
77   Вызывает CreateMapStatement.RHS.Add(KeyTerminal)
78   Вызывает CreateMapStatement.RHS.Add(ValueTerminal)
```

<a id="sym-212896"></a>

## UK2Node_MakeCurveExpressionMap::UK2Node_MakeCurveExpressionMap

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 89 · function

```
UK2Node_MakeCurveExpressionMap::UK2Node_MakeCurveExpressionMap()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-212897"></a>

## UK2Node_MakeCurveExpressionMap::GetOutputPin

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 94 · function

```
UEdGraphPin * UK2Node_MakeCurveExpressionMap::GetOutputPin() const
```

Возвращает результат FindPin с аргументами OutputPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает FindPin(OutputPinName)
```

<a id="sym-212898"></a>

## UK2Node_MakeCurveExpressionMap::GetExpressionMap

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 100 · function

```
TMap<FName,FString> UK2Node_MakeCurveExpressionMap::GetExpressionMap() const
```

AST · строки 100–119

```
102 Объявляет — TMap<FName, FString> ExpressionMap;
103 Вызывает UE::String::ParseLines(Expressions.AssignmentExpressions, [&ExpressionMap](FStringView InLine) { int32 AssignmentPos; if (InLine.FindChar('=', AssignmentPos)) { FStringView TargetCurve = InLine.Left(AssignmentPos).TrimStartAndEnd(); FStringView SourceExpression = InLine.Mid(AssignmentPos + 1).TrimStartAndEnd(); if (!TargetCurve.IsEmpty() && !SourceExpression.IsEmpty()) { ExpressionMap.Add(FName(TargetCurve), FString(SourceExpression)); } } })
118 Возвращает ExpressionMap
```

<a id="sym-212899"></a>

## UK2Node_MakeCurveExpressionMap::GetExpressionMap::__anon64c96b4a0102

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 105 · function

```
UK2Node_MakeCurveExpressionMap::GetExpressionMap::__anon64c96b4a0102(FStringView InLine)
```

Лямбда AST · строки 105–116

```
104 Захват лямбды — [&ExpressionMap]
106 Объявляет — int32 AssignmentPos;
107 Если (InLine.FindChar('=', AssignmentPos))
109   Объявляет — FStringView TargetCurve = InLine.Left(AssignmentPos).TrimStartAndEnd();
110   Объявляет — FStringView SourceExpression = InLine.Mid(AssignmentPos + 1).TrimStartAndEnd();
111   Если (!TargetCurve.IsEmpty() && !SourceExpression.IsEmpty())
113     Вызывает ExpressionMap.Add(FName(TargetCurve), FString(SourceExpression))
```

<a id="sym-212900"></a>

## UK2Node_MakeCurveExpressionMap::AllocateDefaultPins

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 122 · function

```
void UK2Node_MakeCurveExpressionMap::AllocateDefaultPins()
```

AST · строки 122–129

```
124 Объявляет — FCreatePinParams PinParams;
125 Записывает в PinParams.ContainerType значение EPinContainerType::Map
126 Записывает в PinParams.ValueTerminalType.TerminalCategory значение UEdGraphSchema_K2::PC_String
128 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Name, OutputPinName, PinParams)
```

<a id="sym-212901"></a>

## UK2Node_MakeCurveExpressionMap::GetNodeTitle

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 132 · function

```
FText UK2Node_MakeCurveExpressionMap::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Make Expression Map". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает LOCTEXT("NodeTitle", "Make Expression Map")
```

<a id="sym-212902"></a>

## UK2Node_MakeCurveExpressionMap::GetTooltipText

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 138 · function

```
FText UK2Node_MakeCurveExpressionMap::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Create an expression map from a list of assignment expressions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает LOCTEXT("NodeTooltip", "Create an expression map from a list of assignment expressions")
```

<a id="sym-212903"></a>

## UK2Node_MakeCurveExpressionMap::GetIconAndTint

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 144 · function

```
FSlateIcon UK2Node_MakeCurveExpressionMap::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 144–148

```
146 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.MakeMap_16x");
147 Возвращает Icon
```

<a id="sym-212904"></a>

## UK2Node_MakeCurveExpressionMap::ValidateNodeDuringCompilation

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 151 · function

```
void UK2Node_MakeCurveExpressionMap::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 151–217

```
153 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
155 Объявляет — using namespace CurveExpression::Evaluator;
158 Объявляет — static FEngine Engine;
160 Объявляет — int32 LineNumber = 1;
161 Вызывает UE::String::ParseLines(Expressions.AssignmentExpressions, [&](FStringView InLine) { FFormatNamedArguments Args; Args.Add(TEXT("Line"), FText::AsNumber(LineNumber)); if (InLine.TrimStartAndEnd().IsEmpty()) { return; } int32 AssignmentPos; if (InLine.FindChar('=', AssignmentPos)) { FStringView Target = InLine.Left(AssignmentPos).TrimStartAndEnd(); FStringView SourceExpression = InLine.Mid(AssignmentPos + 1).TrimStartAndEnd(); if (Target.IsEmpty()) { MessageLog.Error( *FText::Format(LOCTEXT("Warning_NoTarget", "@@ has an error on line {Line}. Target curve not specified."), Args).ToString(), this ); } else if (SourceExpression.IsEmpty()) { MessageLog.Error( *FText::Format(LOCTEXT("Warning_NoSource", "@@ has an error on line {Line}. No source expression specified."), Args).ToString(), this ); } else { TOptional<FParseError> Error = Engine.Verify(SourceExpression); if (Error.IsSet()) { const int32 ExpressionColumn = SourceExpression.GetData() - InLine.GetData(); Args.Add(TEXT("Error"), FText::FromString(Error->Message)); Args.Add(TEXT("Column"), FText::AsNumber(Error->Location.Start + ExpressionColumn + 1)); MessageLog.Error( *FText::Format(LOCTEXT("Warning_BadExpression", "@@ has an error on line {Line}, column {Column}. {Error}"), Args).ToString(), this ); } } } else { MessageLog.Error( *FText::Format(LOCTEXT("Warning_NoAssignment", "@@ has an error on line {Line}. Not an assignment (e.g. 'TargetCurve = SourceCurve`)."), Args).ToString(), this ); } LineNumber++; })
```

<a id="sym-212905"></a>

## UK2Node_MakeCurveExpressionMap::ValidateNodeDuringCompilation::__anon64c96b4a0202

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 163 · function

```
UK2Node_MakeCurveExpressionMap::ValidateNodeDuringCompilation::__anon64c96b4a0202(FStringView InLine)
```

Лямбда AST · строки 163–216

```
162 Захват лямбды — [&]
164 Объявляет — FFormatNamedArguments Args;
165 Вызывает Args.Add(TEXT("Line"), FText::AsNumber(LineNumber))
167 Если (InLine.TrimStartAndEnd().IsEmpty())
169   Завершает вызов без значения
172 Объявляет — int32 AssignmentPos;
173 Если (InLine.FindChar('=', AssignmentPos))
175   Объявляет — FStringView Target = InLine.Left(AssignmentPos).TrimStartAndEnd();
176   Объявляет — FStringView SourceExpression = InLine.Mid(AssignmentPos + 1).TrimStartAndEnd();
178   Если (Target.IsEmpty())
180     Вызывает MessageLog.Error( *FText::Format(LOCTEXT("Warning_NoTarget", "@@ has an error on line {Line}. Target curve not specified."), Args).ToString(), this )
185   Иначе
185     Если (SourceExpression.IsEmpty())
187       Вызывает MessageLog.Error( *FText::Format(LOCTEXT("Warning_NoSource", "@@ has an error on line {Line}. No source expression specified."), Args).ToString(), this )
192     Иначе
194       Объявляет — TOptional<FParseError> Error = Engine.Verify(SourceExpression);
195       Если (Error.IsSet())
197         Объявляет — const int32 ExpressionColumn = SourceExpression.GetData() - InLine.GetData();
198         Вызывает Args.Add(TEXT("Error"), FText::FromString(Error->Message))
199         Вызывает Args.Add(TEXT("Column"), FText::AsNumber(Error->Location.Start + ExpressionColumn + 1))
201         Вызывает MessageLog.Error( *FText::Format(LOCTEXT("Warning_BadExpression", "@@ has an error on line {Line}, column {Column}. {Error}"), Args).ToString(), this )
208 Иначе
210   Вызывает MessageLog.Error( *FText::Format(LOCTEXT("Warning_NoAssignment", "@@ has an error on line {Line}. Not an assignment (e.g. 'TargetCurve = SourceCurve`)."), Args).ToString(), this )
215 Операция — LineNumber++
```

<a id="sym-212906"></a>

## UK2Node_MakeCurveExpressionMap::GetMenuActions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 220 · function

```
void UK2Node_MakeCurveExpressionMap::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 220–230

```
222 Объявляет — const UClass* ActionKey = GetClass();
223 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
225   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
226   Вызывает check(NodeSpawner != nullptr)
228   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-212907"></a>

## UK2Node_MakeCurveExpressionMap::CreateNodeHandler

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 233 · function

```
FNodeHandlingFunctor * UK2Node_MakeCurveExpressionMap::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 233–236

```
235 Возвращает new FNodeHandler_MakeCurveExpressionMap(CompilerContext)
```

<a id="sym-212908"></a>

## UK2Node_MakeCurveExpressionMap::GetMenuCategory

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Private/K2Node_MakeCurveExpressionMap.cpp, строка 239 · function

```
FText UK2Node_MakeCurveExpressionMap::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Animation|Curve Expression". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает LOCTEXT("NodeCategory", "Animation|Curve Expression")
```

<a id="sym-212909"></a>

## UAnimGraphNode_RemapCurves::CanVerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 27 · prototype

```
bool UAnimGraphNode_RemapCurves::CanVerifyExpressions() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212829)

<a id="sym-212910"></a>

## UAnimGraphNode_RemapCurves::VerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 28 · prototype

```
void UAnimGraphNode_RemapCurves::VerifyExpressions()
```

[Разбор связанной реализации](symbols-0213.md#sym-212830)

<a id="sym-212911"></a>

## UAnimGraphNode_RemapCurves::GetNodeTitle

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 31 · prototype

```
FText UAnimGraphNode_RemapCurves::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212832)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-212912"></a>

## UAnimGraphNode_RemapCurves::GetTooltipText

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 32 · prototype

```
FText UAnimGraphNode_RemapCurves::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212833)

<a id="sym-212913"></a>

## UAnimGraphNode_RemapCurves::GetMenuCategory

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 33 · prototype

```
FText UAnimGraphNode_RemapCurves::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212834)

<a id="sym-212914"></a>

## UAnimGraphNode_RemapCurves::UsingCopyPoseFromMesh

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 37 · function

```
bool UAnimGraphNode_RemapCurves::UsingCopyPoseFromMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-212915"></a>

## UAnimGraphNode_RemapCurves::GetOutputLinkAttributes

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 38 · prototype

```
void UAnimGraphNode_RemapCurves::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212835)

<a id="sym-212916"></a>

## UAnimGraphNode_RemapCurves::CustomizePinData

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 39 · prototype

```
void UAnimGraphNode_RemapCurves::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212836)

<a id="sym-212917"></a>

## UAnimGraphNode_RemapCurves::PostEditChangeProperty

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 43 · prototype

```
void UAnimGraphNode_RemapCurves::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0213.md#sym-212837)

Комментарий исходника

```
UObject override
```

<a id="sym-212918"></a>

## UAnimGraphNode_RemapCurves::GetDebuggedComponent

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 46 · prototype

```
USkeletalMeshComponent * UAnimGraphNode_RemapCurves::GetDebuggedComponent() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212838)

<a id="sym-212919"></a>

## UAnimGraphNode_RemapCurves::GetDebuggedNode

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurves.h, строка 47 · prototype

```
FAnimNode_RemapCurves * UAnimGraphNode_RemapCurves::GetDebuggedNode() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212839)

<a id="sym-212920"></a>

## UAnimGraphNode_RemapCurvesFromMesh::CanVerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 26 · prototype

```
bool UAnimGraphNode_RemapCurvesFromMesh::CanVerifyExpressions() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212840)

<a id="sym-212921"></a>

## UAnimGraphNode_RemapCurvesFromMesh::VerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 27 · prototype

```
void UAnimGraphNode_RemapCurvesFromMesh::VerifyExpressions()
```

[Разбор связанной реализации](symbols-0213.md#sym-212841)

<a id="sym-212922"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetNodeTitle

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 30 · prototype

```
FText UAnimGraphNode_RemapCurvesFromMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212843)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-212923"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetTooltipText

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 31 · prototype

```
FText UAnimGraphNode_RemapCurvesFromMesh::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212844)

<a id="sym-212924"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetMenuCategory

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 32 · prototype

```
FText UAnimGraphNode_RemapCurvesFromMesh::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212845)

<a id="sym-212925"></a>

## UAnimGraphNode_RemapCurvesFromMesh::UsingCopyPoseFromMesh

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 36 · function

```
bool UAnimGraphNode_RemapCurvesFromMesh::UsingCopyPoseFromMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-212926"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetOutputLinkAttributes

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 37 · prototype

```
void UAnimGraphNode_RemapCurvesFromMesh::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212846)

<a id="sym-212927"></a>

## UAnimGraphNode_RemapCurvesFromMesh::CustomizePinData

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 38 · prototype

```
void UAnimGraphNode_RemapCurvesFromMesh::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212847)

<a id="sym-212928"></a>

## UAnimGraphNode_RemapCurvesFromMesh::PostEditChangeProperty

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 42 · prototype

```
void UAnimGraphNode_RemapCurvesFromMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0213.md#sym-212848)

Комментарий исходника

```
UObject override
```

<a id="sym-212929"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetDebuggedComponent

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 45 · prototype

```
USkeletalMeshComponent * UAnimGraphNode_RemapCurvesFromMesh::GetDebuggedComponent() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212849)

<a id="sym-212930"></a>

## UAnimGraphNode_RemapCurvesFromMesh::GetDebuggedNode

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/AnimGraphNode_RemapCurvesFromMesh.h, строка 46 · prototype

```
FAnimNode_RemapCurvesFromMesh * UAnimGraphNode_RemapCurvesFromMesh::GetDebuggedNode() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212850)

<a id="sym-212931"></a>

## IRemapCurvesDebuggingProvider::CanVerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/IRemapCurvesDebuggingProvider.h, строка 25 · prototype

```
bool IRemapCurvesDebuggingProvider::CanVerifyExpressions() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-212932"></a>

## IRemapCurvesDebuggingProvider::VerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/IRemapCurvesDebuggingProvider.h, строка 28 · prototype

```
void IRemapCurvesDebuggingProvider::VerifyExpressions()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-212933"></a>

## UK2Node_MakeCurveExpressionMap::UK2Node_MakeCurveExpressionMap

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 25 · prototype

```
UE_API UK2Node_MakeCurveExpressionMap::UK2Node_MakeCurveExpressionMap()
```

[Разбор связанной реализации](symbols-0213.md#sym-212896)

<a id="sym-212934"></a>

## UK2Node_MakeCurveExpressionMap::GetOutputPin

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 27 · prototype

```
UE_API UEdGraphPin * UK2Node_MakeCurveExpressionMap::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212897)

<a id="sym-212935"></a>

## UK2Node_MakeCurveExpressionMap::GetExpressionMap

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 28 · prototype

```
UE_API TMap<FName,FString> UK2Node_MakeCurveExpressionMap::GetExpressionMap() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212898)

<a id="sym-212936"></a>

## UK2Node_MakeCurveExpressionMap::AllocateDefaultPins

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 31 · prototype

```
UE_API void UK2Node_MakeCurveExpressionMap::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0213.md#sym-212900)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-212937"></a>

## UK2Node_MakeCurveExpressionMap::GetNodeTitle

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 32 · prototype

```
UE_API FText UK2Node_MakeCurveExpressionMap::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212901)

<a id="sym-212938"></a>

## UK2Node_MakeCurveExpressionMap::GetTooltipText

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 33 · prototype

```
UE_API FText UK2Node_MakeCurveExpressionMap::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212902)

<a id="sym-212939"></a>

## UK2Node_MakeCurveExpressionMap::GetIconAndTint

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 34 · prototype

```
UE_API FSlateIcon UK2Node_MakeCurveExpressionMap::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212903)

<a id="sym-212940"></a>

## UK2Node_MakeCurveExpressionMap::ValidateNodeDuringCompilation

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 35 · prototype

```
UE_API void UK2Node_MakeCurveExpressionMap::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212904)

<a id="sym-212941"></a>

## UK2Node_MakeCurveExpressionMap::GetMenuActions

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 39 · prototype

```
UE_API void UK2Node_MakeCurveExpressionMap::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212906)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-212942"></a>

## UK2Node_MakeCurveExpressionMap::CreateNodeHandler

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 40 · prototype

```
UE_API FNodeHandlingFunctor * UK2Node_MakeCurveExpressionMap::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212907)

<a id="sym-212943"></a>

## UK2Node_MakeCurveExpressionMap::GetMenuCategory

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 41 · prototype

```
UE_API FText UK2Node_MakeCurveExpressionMap::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212908)

<a id="sym-212944"></a>

## UK2Node_MakeCurveExpressionMap::ShouldShowNodeProperties

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 42 · function

```
bool UK2Node_MakeCurveExpressionMap::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-212945"></a>

## UK2Node_MakeCurveExpressionMap::IsNodePure

Plugins/Experimental/Animation/CurveExpression/Source/Editor/Public/K2Node_MakeCurveExpressionMap.h, строка 43 · function

```
bool UK2Node_MakeCurveExpressionMap::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-212946"></a>

## FAnimNode_RemapCurves::Evaluate_AnyThread

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurves.cpp, строка 10 · function

```
void FAnimNode_RemapCurves::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 10–47

```
12 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
13 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(RemapCurves, !IsInGameThread())
15 Объявляет — using namespace CurveExpression::Evaluator;
17 Объявляет — FPoseContext SourceData(Output);
18 Вызывает SourcePose.Evaluate(SourceData)
20 Объявляет — FBlendedCurve Curve;
21 Вызывает Curve.CopyFrom(SourceData.Curve)
22 Вызывает Curve.Reserve(GetCompiledAssignments().Num())
24 Перебор — for (const TTuple<FName, FExpressionObject>& Assignment: GetCompiledAssignments())
26   Объявляет — const float Value = FEngine().Execute(Assignment.Value, [&SourceCurve = SourceData.Curve](const FName InName) -> TOptional<float> { return SourceCurve.Get(InName); } );
35   Если (!FMath::IsNaN(Value))
37     Вызывает Curve.Set(Assignment.Key, Value)
39   Иначе
41     Вызывает Curve.InvalidateCurveWeight(Assignment.Key)
45 Записывает в Output значение SourceData
46 Вызывает Output.Curve.MoveFrom(Curve)
```

<a id="sym-212947"></a>

## FAnimNode_RemapCurves::Evaluate_AnyThread::__anonea51c0ab0102

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurves.cpp, строка 28 · function

```
TOptional<float> FAnimNode_RemapCurves::Evaluate_AnyThread::__anonea51c0ab0102(const FName InName)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [&SourceCurve = SourceData.Curve]
29 Возвращает SourceCurve.Get(InName)
```

<a id="sym-212948"></a>

## FAnimNode_RemapCurves::Serialize

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurves.cpp, строка 49 · function

```
bool FAnimNode_RemapCurves::Serialize(FArchive & Ar)
```

AST · строки 49–53

```
51 Вызывает SerializeNode(Ar, this, StaticStruct())
52 Возвращает true
```

<a id="sym-212949"></a>

## GetTypeHash

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 16 · function

```
uint32 GetTypeHash(const TMap<FName,FString> & InMap)
```

AST · строки 16–25

```
18 Объявляет — uint32 Hash = GetTypeHash(InMap.Num());
19 Перебор — for (const TTuple<FName, FString>& Item: InMap)
21   Записывает в Hash значение HashCombine(GetTypeHash(Item.Key), Hash)
22   Записывает в Hash значение HashCombine(GetTypeHash(Item.Value), Hash)
24 Возвращает Hash
```

<a id="sym-212950"></a>

## FAnimNode_RemapCurvesBase::Initialize_AnyThread

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 28 · function

```
void FAnimNode_RemapCurvesBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 28–39

```
32 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
33 Вызывает Super::Initialize_AnyThread(Context)
34 Вызывает SourcePose.Initialize(Context)
35 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
38 Вызывает ParseAndCacheExpressions()
```

<a id="sym-212951"></a>

## FAnimNode_RemapCurvesBase::CacheBones_AnyThread

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 42 · function

```
void FAnimNode_RemapCurvesBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 42–49

```
46 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
47 Вызывает Super::CacheBones_AnyThread(Context)
48 Вызывает SourcePose.CacheBones(Context)
```

<a id="sym-212952"></a>

## FAnimNode_RemapCurvesBase::Update_AnyThread

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 52 · function

```
void FAnimNode_RemapCurvesBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 52–71

```
56 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
59 Вызывает SourcePose.Update(Context)
62 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
66 Если (ExpressionSource == ERemapCurvesExpressionSource::ExpressionMap && !bExpressionsImmutable && GetTypeHash(CurveExpressions) != ExpressionMapHash.GetValue())
69   Вызывает ParseAndCacheExpressions()
```

<a id="sym-212953"></a>

## FAnimNode_RemapCurvesBase::SerializeNode

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 74 · function

```
void FAnimNode_RemapCurvesBase::SerializeNode(FArchive & Ar,void * InNodeThisPtr,UScriptStruct * InNodeStruct)
```

AST · строки 74–92

```
80 Если (Ar.IsLoading() || Ar.IsSaving() || Ar.IsCountingMemory() || Ar.IsObjectReferenceCollector())
82   Вызывает Ar.UsingCustomVersion(FCurveExpressionCustomVersion::GUID)
84   Вызывает InNodeStruct->SerializeTaggedProperties(Ar, static_cast<uint8*>(InNodeThisPtr), InNodeStruct, nullptr)
86   Если (Ar.CustomVer(FCurveExpressionCustomVersion::GUID) >= FCurveExpressionCustomVersion::SerializedExpressions)
88     Операция — Ar << CachedExpressions
89     Операция — Ar << ExpressionMapHash
```

<a id="sym-212954"></a>

## FAnimNode_RemapCurvesBase::GetCompiledAssignments

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 95 · function

```
const TMap<FName,CurveExpression::Evaluator::FExpressionObject> & FAnimNode_RemapCurvesBase::GetCompiledAssignments() const
```

Границы Ctags · строки 95–119

```
97 Объявляет — static const TMap<FName, CurveExpression::Evaluator::FExpressionObject> EmptyMap;
99 Выбор ветви — switch(ExpressionSource)
101   Ветка ERemapCurvesExpressionSource::ExpressionList
102   Ветка ERemapCurvesExpressionSource::ExpressionMap
104     Возвращает CachedExpressions
106   Ветка ERemapCurvesExpressionSource::DataAsset
107     Если (CurveExpressionsDataAsset)
109       Записывает в CachedAssetExpressionData значение CurveExpressionsDataAsset->GetCompiledExpressionData()
111       Если (CachedAssetExpressionData)
113         Возвращает CachedAssetExpressionData->ExpressionMap
118 Возвращает EmptyMap
```

<a id="sym-212955"></a>

## FAnimNode_RemapCurvesBase::GetCompiledExpressionConstants

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 122 · function

```
const TArray<FName> & FAnimNode_RemapCurvesBase::GetCompiledExpressionConstants() const
```

Границы Ctags · строки 122–146

```
124 Объявляет — static const TArray<FName> EmptyArray;
126 Выбор ветви — switch(ExpressionSource)
128   Ветка ERemapCurvesExpressionSource::ExpressionList
129   Ветка ERemapCurvesExpressionSource::ExpressionMap
131     Возвращает CachedConstantNames
133   Ветка ERemapCurvesExpressionSource::DataAsset
134     Если (CurveExpressionsDataAsset)
136       Записывает в CachedAssetExpressionData значение CurveExpressionsDataAsset->GetCompiledExpressionData()
138       Если (CachedAssetExpressionData)
140         Возвращает CachedAssetExpressionData->NamedConstants
145 Возвращает EmptyArray
```

<a id="sym-212956"></a>

## FAnimNode_RemapCurvesBase::ParseAndCacheExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 149 · function

```
void FAnimNode_RemapCurvesBase::ParseAndCacheExpressions()
```

AST · строки 149–203

```
151 Объявляет — using namespace CurveExpression::Evaluator;
153 Вызывает CachedConstantNames.Reset()
154 Вызывает CachedExpressions.Reset()
155 Вызывает ExpressionMapHash.Reset()
157 Выбор ветви — switch(ExpressionSource)
159   Ветка ERemapCurvesExpressionSource::ExpressionList
161     Объявляет — TSet<FName> ConstantNames;
163     Перебор — for (FCurveExpressionParsedAssignment& Assignment: ExpressionList.GetParsedAssignments())
165       Если (!Assignment.TargetName.IsNone())
167         Если (FExpressionObject* Expression = Assignment.Result.TryGet<FExpressionObject>())
169           Вызывает ConstantNames.Append(Expression->GetUsedConstants())
170           Вызывает CachedExpressions.Add(Assignment.TargetName, MoveTemp(*Expression))
174     Записывает в CachedConstantNames значение ConstantNames.Array()
176     Выходит из ближайшего цикла или switch — break;
178   Ветка ERemapCurvesExpressionSource::DataAsset
179     Выходит из ближайшего цикла или switch — break;
181   Ветка ERemapCurvesExpressionSource::ExpressionMap
183     Объявляет — TSet<FName> ConstantNames;
184     Записывает в ExpressionMapHash значение GetTypeHash(CurveExpressions)
186     Перебор — for (const TPair<FName, FString>& Assignment: CurveExpressions)
188       Если (!Assignment.Key.IsNone())
190         Объявляет — TVariant<FExpressionObject, FParseError> Result = FEngine().Parse(Assignment.Value);
192         Если (FExpressionObject* Expression = Result.TryGet<FExpressionObject>())
194           Вызывает ConstantNames.Append(Expression->GetUsedConstants())
195           Вызывает CachedExpressions.Add(Assignment.Key, MoveTemp(*Expression))
199     Записывает в CachedConstantNames значение ConstantNames.Array()
201     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-212957"></a>

## FAnimNode_RemapCurvesBase::VerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 207 · function

```
void FAnimNode_RemapCurvesBase::VerifyExpressions(const USkeletalMeshComponent * InTargetComponent,const USkeletalMeshComponent * InSourceComponent,TFunction<void (FString)> InReportingFunc) const
```

AST с фрагментами · строки 207–287

```
213 Объявляет — using namespace CurveExpression::Evaluator;
215 Объявляет — auto ReportAndLog = [InReportingFunc](FString InMessage) { if (InReportingFunc) { InReportingFunc(InMessage); } UE_LOGF(LogCurveExpression, Warning, "%ls", *InMessage); };
224 Если (GetRawExpressions().IsEmpty())
226   Вызывает ReportAndLog(TEXT("No curve expressions set."))
227   Завершает вызов без значения
231 Объявляет — bool bFoundError = false;
258 Перебор — for (const TPair<FName, FStringView>& ExpressionPair: GetRawExpressions())
260   Объявляет — FEngine VerificationEngine;
272   Объявляет — TOptional<FParseError> Error = VerificationEngine.Verify(ExpressionPair.Value, [](FName InName) -> TOptional<float> { return 0.0; });
276   Если (Error.IsSet())
278     Вызывает ReportAndLog(FString::Printf(TEXT("Expression error in '%s': %s"), *FString(ExpressionPair.Value), *Error->Message))
279     Записывает в bFoundError значение true
283 Если (!bFoundError)
285   Вызывает UE_LOGF(LogCurveExpression, Display, "Curve expressions verified ok.")
```

<a id="sym-212958"></a>

## FAnimNode_RemapCurvesBase::VerifyExpressions::__anon2acba0060102

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 216 · function

```
FAnimNode_RemapCurvesBase::VerifyExpressions::__anon2acba0060102(FString InMessage)
```

Лямбда AST · строки 216–222

```
215 Захват лямбды — [InReportingFunc]
217 Если (InReportingFunc)
219   Вызывает InReportingFunc(InMessage)
221 Вызывает UE_LOGF(LogCurveExpression, Warning, "%ls", *InMessage)
```

<a id="sym-212959"></a>

## FAnimNode_RemapCurvesBase::VerifyExpressions::__anon2acba0060202

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 273 · function

```
TOptional<float> FAnimNode_RemapCurvesBase::VerifyExpressions::__anon2acba0060202(FName InName)
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — []
274 Возвращает 0.0
```

<a id="sym-212960"></a>

## FAnimNode_RemapCurvesBase::CanVerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 291 · function

```
bool FAnimNode_RemapCurvesBase::CanVerifyExpressions() const
```

AST · строки 291–294

```
293 Возвращает !GetRawExpressions().IsEmpty()
```

<a id="sym-212961"></a>

## FAnimNode_RemapCurvesBase::GetRawExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesBase.cpp, строка 297 · function

```
TMap<FName,FStringView> FAnimNode_RemapCurvesBase::GetRawExpressions() const
```

AST · строки 297–330

```
299 Объявляет — TMap<FName, FStringView> RawExpressions;
300 Выбор ветви — switch(ExpressionSource)
302   Ветка ERemapCurvesExpressionSource::ExpressionList
304     Перебор — for (const FCurveExpressionAssignment& Assignment: ExpressionList.GetAssignments())
306       Вызывает RawExpressions.Add(Assignment.TargetName, Assignment.Expression)
308     Выходит из ближайшего цикла или switch — break;
310   Ветка ERemapCurvesExpressionSource::DataAsset
311     Если (CurveExpressionsDataAsset)
313       Перебор — for (const FCurveExpressionAssignment& Assignment: CurveExpressionsDataAsset->Expressions.GetAssignments())
315         Вызывает RawExpressions.Add(Assignment.TargetName, Assignment.Expression)
318     Выходит из ближайшего цикла или switch — break;
319   Ветка ERemapCurvesExpressionSource::ExpressionMap
321     Перебор — for (const TPair<FName, FString>& Assignment: CurveExpressions)
323       Вызывает RawExpressions.Add(Assignment.Key, Assignment.Value)
326     Выходит из ближайшего цикла или switch — break;
329 Возвращает RawExpressions
```

<a id="sym-212962"></a>

## FAnimNode_RemapCurvesFromMesh::PreUpdate

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesFromMesh.cpp, строка 17 · function

```
void FAnimNode_RemapCurvesFromMesh::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST · строки 17–61

```
21 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(PreUpdate)
25 Вызывает RefreshMeshComponent(InAnimInstance->GetSkelMeshComponent())
27 Объявляет — const USkeletalMeshComponent* CurrentMeshComponent = CurrentlyUsedSourceMeshComponent.IsValid() ? CurrentlyUsedSourceMeshComponent.Get() : nullptr;
29 Если (CurrentMeshComponent && CurrentMeshComponent->GetSkeletalMeshAsset() && CurrentMeshComponent->IsRegistered())
32   Если (const USkeletalMeshComponent* LeaderPoseComponent = Cast<USkeletalMeshComponent>(CurrentMeshComponent->LeaderPoseComponent.Get()))
34     Записывает в CurrentMeshComponent значение LeaderPoseComponent
38   Если (CurrentMeshComponent->GetSkeletalMeshAsset() && CurrentMeshComponent->IsRegistered())
40     Если (const UAnimInstance* SourceAnimInstance = CurrentMeshComponent->GetAnimInstance())
43       Вызывает SourceCurveValues.Reset()
45       Объявляет — const TMap<FName, float>& CurveValues = SourceAnimInstance->GetAnimationCurveList(EAnimCurveType::AttributeCurve);
46       Перебор — for (FName ConstantName: GetCompiledExpressionConstants())
48         Если (const float* Value = CurveValues.Find(ConstantName))
50           Вызывает SourceCurveValues.Add(ConstantName, *Value)
55   Иначе
58     Вызывает SourceCurveValues.Reset()
```

<a id="sym-212963"></a>

## FAnimNode_RemapCurvesFromMesh::Evaluate_AnyThread

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesFromMesh.cpp, строка 64 · function

```
void FAnimNode_RemapCurvesFromMesh::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 64–101

```
68 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
69 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(RemapCurvesFromMesh, !IsInGameThread())
71 Объявляет — using namespace CurveExpression::Evaluator;
73 Объявляет — FPoseContext SourceData(Output);
74 Вызывает SourcePose.Evaluate(SourceData)
76 Записывает в Output значение SourceData
78 Перебор — for (const TTuple<FName, FExpressionObject>& Assignment: GetCompiledAssignments())
80   Объявляет — const float Value = FEngine().Execute(Assignment.Value, [&CurveValues = SourceCurveValues](const FName InName) -> TOptional<float> { if (const float* Value = CurveValues.Find(InName)) { return *Value; } return {}; });
92   Если (!FMath::IsNaN(Value))
94     Вызывает Output.Curve.Set(Assignment.Key, Value)
96   Иначе
98     Вызывает Output.Curve.InvalidateCurveWeight(Assignment.Key)
```

<a id="sym-212964"></a>

## FAnimNode_RemapCurvesFromMesh::Evaluate_AnyThread::__anon572dd96c0102

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesFromMesh.cpp, строка 82 · function

```
TOptional<float> FAnimNode_RemapCurvesFromMesh::Evaluate_AnyThread::__anon572dd96c0102(const FName InName)
```

Лямбда AST · строки 82–88

```
81 Захват лямбды — [&CurveValues = SourceCurveValues]
83 Если (const float* Value = CurveValues.Find(InName))
85   Возвращает *Value
87 Возвращает {}
```

<a id="sym-212965"></a>

## FAnimNode_RemapCurvesFromMesh::GatherDebugData

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesFromMesh.cpp, строка 104 · function

```
void FAnimNode_RemapCurvesFromMesh::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 104–113

```
108 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
109 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
111 Обновляет DebugLine операцией += с FString::Printf(TEXT("('%s')"), *GetNameSafe(CurrentlyUsedSourceMeshComponent.IsValid() ? CurrentlyUsedSourceMeshComponent.Get()->GetSkeletalMeshAsset() : nullptr))
112 Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-212966"></a>

## FAnimNode_RemapCurvesFromMesh::Serialize

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesFromMesh.cpp, строка 116 · function

```
bool FAnimNode_RemapCurvesFromMesh::Serialize(FArchive & Ar)
```

AST · строки 116–127

```
118 Вызывает SerializeNode(Ar, this, StaticStruct())
120 Если (Ar.IsLoading() && Ar.CustomVer(FCurveExpressionCustomVersion::GUID) < FCurveExpressionCustomVersion::SerializedExpressions)
123   Записывает в ExpressionSource значение ERemapCurvesExpressionSource::ExpressionMap
126 Возвращает true
```

<a id="sym-212967"></a>

## FAnimNode_RemapCurvesFromMesh::ReinitializeMeshComponent

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesFromMesh.cpp, строка 130 · function

```
void FAnimNode_RemapCurvesFromMesh::ReinitializeMeshComponent(USkeletalMeshComponent * InNewSkeletalMeshComponent,USkeletalMeshComponent * InTargetMeshComponent)
```

AST · строки 130–152

```
135 Вызывает CurrentlyUsedSourceMeshComponent.Reset()
136 Вызывает CurrentlyUsedSourceMesh.Reset()
137 Вызывает CurrentlyUsedTargetMesh.Reset()
139 Если (InTargetMeshComponent && IsValid(InNewSkeletalMeshComponent) && InNewSkeletalMeshComponent->GetSkeletalMeshAsset())
141   Объявляет — USkeletalMesh* SourceSkelMesh = InNewSkeletalMeshComponent->GetSkeletalMeshAsset();
142   Объявляет — USkeletalMesh* TargetSkelMesh = InTargetMeshComponent->GetSkeletalMeshAsset();
144   Если (IsValid(SourceSkelMesh) && !SourceSkelMesh->HasAnyFlags(RF_NeedPostLoad) && IsValid(TargetSkelMesh) && !TargetSkelMesh->HasAnyFlags(RF_NeedPostLoad))
147     Записывает в CurrentlyUsedSourceMeshComponent значение InNewSkeletalMeshComponent
148     Записывает в CurrentlyUsedSourceMesh значение SourceSkelMesh
149     Записывает в CurrentlyUsedTargetMesh значение TargetSkelMesh
```

<a id="sym-212968"></a>

## FAnimNode_RemapCurvesFromMesh::RefreshMeshComponent

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesFromMesh.cpp, строка 155 · function

```
void FAnimNode_RemapCurvesFromMesh::RefreshMeshComponent(USkeletalMeshComponent * InTargetMeshComponent)
```

AST · строки 155–216

```
159 Объявляет — auto ResetMeshComponent = [this](USkeletalMeshComponent* InMeshComponent, USkeletalMeshComponent* InTargetMeshComponent) { // if current mesh exists, but not same as input mesh if (const USkeletalMeshComponent* CurrentMeshComponent = CurrentlyUsedSourceMeshComponent.Get()) { // if component has been changed, reinitialize if (CurrentMeshComponent != InMeshComponent) { ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent); } // if component is still same but mesh has been changed, we have to reinitialize else if (CurrentMeshComponent->GetSkeletalMeshAsset() != CurrentlyUsedSourceMesh.Get()) { ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent); } else if (InTargetMeshComponent) { // see if target mesh has changed if (InTargetMeshComponent->GetSkeletalMeshAsset() != CurrentlyUsedTargetMesh.Get()) { ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent); } } } // if not valid, but input mesh is else if (!CurrentMeshComponent && InMeshComponent) { ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent); } };
190 Если (SourceMeshComponent.IsValid())
192   Вызывает ResetMeshComponent(SourceMeshComponent.Get(), InTargetMeshComponent)
194 Иначе
194   Если (bUseAttachedParent)
196     Если (InTargetMeshComponent)
198       Если (USkeletalMeshComponent* ParentComponent = Cast<USkeletalMeshComponent>(InTargetMeshComponent->GetAttachParent()))
200         Вызывает ResetMeshComponent(ParentComponent, InTargetMeshComponent)
202       Иначе
204         Вызывает CurrentlyUsedSourceMeshComponent.Reset()
207     Иначе
209       Вызывает CurrentlyUsedSourceMeshComponent.Reset()
212   Иначе
214     Вызывает CurrentlyUsedSourceMeshComponent.Reset()
```

<a id="sym-212969"></a>

## FAnimNode_RemapCurvesFromMesh::RefreshMeshComponent::__anon572dd96c0202

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/AnimNode_RemapCurvesFromMesh.cpp, строка 160 · function

```
FAnimNode_RemapCurvesFromMesh::RefreshMeshComponent::__anon572dd96c0202(USkeletalMeshComponent* InMeshComponent, USkeletalMeshComponent* InTargetMeshComponent)
```

Лямбда AST · строки 160–188

```
159 Захват лямбды — [this]
162 Если (const USkeletalMeshComponent* CurrentMeshComponent = CurrentlyUsedSourceMeshComponent.Get())
165   Если (CurrentMeshComponent != InMeshComponent)
167     Вызывает ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent)
170   Иначе
170     Если (CurrentMeshComponent->GetSkeletalMeshAsset() != CurrentlyUsedSourceMesh.Get())
172       Вызывает ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent)
174     Иначе
174       Если (InTargetMeshComponent)
177         Если (InTargetMeshComponent->GetSkeletalMeshAsset() != CurrentlyUsedTargetMesh.Get())
179           Вызывает ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent)
184 Иначе
184   Если (!CurrentMeshComponent && InMeshComponent)
186     Вызывает ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent)
```

<a id="sym-212970"></a>

## FCurveExpressionCustomVersion::FCurveExpressionCustomVersion

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/CurveExpressionCustomVersion.h, строка 9 · prototype

```
FCurveExpressionCustomVersion::FCurveExpressionCustomVersion()
```

Явное объявление · строки 9–9

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-212971"></a>

## UE::CurveExpression::FModule::StartupModule

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/CurveExpressionModule.cpp, строка 14 · function

```
void UE::CurveExpression::FModule::StartupModule()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-212972"></a>

## UE::CurveExpression::FModule::ShutdownModule

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/CurveExpressionModule.cpp, строка 15 · function

```
void UE::CurveExpression::FModule::ShutdownModule()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-212973"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/CurveExpressionModule.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogCurveExpression)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-212974"></a>

## FCurveExpressionList::GetAssignments

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/CurveExpressionsDataAsset.cpp, строка 15 · function

```
TArray<FCurveExpressionAssignment> FCurveExpressionList::GetAssignments() const
```

AST · строки 15–46

```
18 Объявляет — static FString UndefExpr(TEXT("undef()"));
20 Объявляет — TArray<FCurveExpressionAssignment> ExpressionAssignments;
21 Объявляет — int32 LineIndex = 0;
23 Вызывает UE::String::ParseLines(AssignmentExpressions, [&ExpressionAssignments, &LineIndex](FStringView InLine) { InLine.TrimStartAndEndInline(); int32 AssignmentPos; if (InLine.FindChar('=', AssignmentPos)) { const FStringView AssignmentTarget = InLine.Left(AssignmentPos).TrimStartAndEnd(); const FStringView SourceExpression = InLine.Mid(AssignmentPos + 1).TrimStartAndEnd(); if (!AssignmentTarget.IsEmpty() && !SourceExpression.IsEmpty()) { ExpressionAssignments.Add({LineIndex, FName(AssignmentTarget), SourceExpression}); } } else if (InLine.StartsWith('-')) { const FStringView AssignmentTarget = InLine.Mid(1).TrimStartAndEnd(); ExpressionAssignments.Add({LineIndex, FName(AssignmentTarget), UndefExpr}); } LineIndex++; })
45 Возвращает ExpressionAssignments
```

<a id="sym-212975"></a>

## FCurveExpressionList::GetAssignments::__anon89bd73f60102

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/CurveExpressionsDataAsset.cpp, строка 25 · function

```
FCurveExpressionList::GetAssignments::__anon89bd73f60102(FStringView InLine)
```

Лямбда AST · строки 25–44

```
24 Захват лямбды — [&ExpressionAssignments, &LineIndex]
26 Вызывает InLine.TrimStartAndEndInline()
28 Объявляет — int32 AssignmentPos;
29 Если (InLine.FindChar('=', AssignmentPos))
31   Объявляет — const FStringView AssignmentTarget = InLine.Left(AssignmentPos).TrimStartAndEnd();
32   Объявляет — const FStringView SourceExpression = InLine.Mid(AssignmentPos + 1).TrimStartAndEnd();
33   Если (!AssignmentTarget.IsEmpty() && !SourceExpression.IsEmpty())
35     Вызывает ExpressionAssignments.Add({LineIndex, FName(AssignmentTarget), SourceExpression})
38 Иначе
38   Если (InLine.StartsWith('-'))
40     Объявляет — const FStringView AssignmentTarget = InLine.Mid(1).TrimStartAndEnd();
41     Вызывает ExpressionAssignments.Add({LineIndex, FName(AssignmentTarget), UndefExpr})
43 Операция — LineIndex++
```

<a id="sym-212976"></a>

## FCurveExpressionList::GetParsedAssignments

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/CurveExpressionsDataAsset.cpp, строка 48 · function

```
TArray<FCurveExpressionParsedAssignment> FCurveExpressionList::GetParsedAssignments() const
```

AST · строки 48–62

```
50 Объявляет — using namespace CurveExpression::Evaluator;
52 Объявляет — TArray<FCurveExpressionParsedAssignment> ParsedAssignments;
53 Объявляет — FEngine ExpressionEngine;
55 Перебор — for (const FCurveExpressionAssignment& Assignment: GetAssignments())
57   Объявляет — TVariant<FExpressionObject, FParseError> Result = ExpressionEngine.Parse(Assignment.Expression);
58   Вызывает ParsedAssignments.Add({Assignment.LineIndex, Assignment.TargetName, MoveTemp(Result)})
61 Возвращает ParsedAssignments
```

<a id="sym-212977"></a>

## UCurveExpressionsDataAsset::Serialize

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/CurveExpressionsDataAsset.cpp, строка 64 · function

```
void UCurveExpressionsDataAsset::Serialize(FArchive & Ar)
```

AST · строки 64–94

```
66 Вызывает Ar.UsingCustomVersion(FCurveExpressionCustomVersion::GUID)
68 Вызывает UObject::Serialize(Ar)
70 Ветка препроцессора — #if WITH_EDITOR
71   Если (Ar.IsSaving())
74     Вызывает CompileExpressions()
78 Если (Ar.IsLoading() || !ExpressionData.IsValid())
80   Записывает в ExpressionData значение MakeShared<FExpressionData>()
83 Если (Ar.IsLoading() && Ar.CustomVer(FCurveExpressionCustomVersion::GUID) < FCurveExpressionCustomVersion::ExpressionDataInSharedObject)
85   Записывает в ExpressionData->NamedConstants значение NamedConstants_DEPRECATED
87 Иначе
89   Операция — Ar << ExpressionData->NamedConstants
93 Операция — Ar << ExpressionData->ExpressionMap
```

<a id="sym-212978"></a>

## UCurveExpressionsDataAsset::PostEditChangeProperty

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/CurveExpressionsDataAsset.cpp, строка 98 · function

```
void UCurveExpressionsDataAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 98–106

```
100 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
102 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FCurveExpressionList, AssignmentExpressions))
104   Вызывает CompileExpressions()
```

<a id="sym-212979"></a>

## UCurveExpressionsDataAsset::CompileExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/CurveExpressionsDataAsset.cpp, строка 109 · function

```
void UCurveExpressionsDataAsset::CompileExpressions()
```

AST · строки 109–131

```
111 Объявляет — using namespace CurveExpression::Evaluator;
113 Объявляет — TSharedPtr<FExpressionData> NewExpressionData(new FExpressionData);
115 Объявляет — TSet<FName> ConstantNames;
117 Перебор — for (const FCurveExpressionParsedAssignment& Assignment: Expressions.GetParsedAssignments())
119   Если (const FExpressionObject* Expression = Assignment.Result.TryGet<FExpressionObject>())
121     Вызывает ConstantNames.Append(Expression->GetUsedConstants())
122     Вызывает NewExpressionData->ExpressionMap.Add(Assignment.TargetName, *Expression)
126 Записывает в NewExpressionData->NamedConstants значение ConstantNames.Array()
130 Записывает в ExpressionData значение NewExpressionData
```

<a id="sym-212980"></a>

## CurveExpression::Evaluator::FBuiltinFunctions::FBuiltinFunctions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 20 · function

```
CurveExpression::Evaluator::FBuiltinFunctions::FBuiltinFunctions()
```

AST с фрагментами · строки 20–72

```
23 Вызывает CE_EXPR(clamp, 3, FMath::Clamp(V[0], V[1], V[2]))
25 Вызывает CE_EXPR(min, 2, FMath::Min(V[0], V[1]))
27 Вызывает CE_EXPR(max, 2, FMath::Max(V[0], V[1]))
30 Вызывает CE_EXPR(abs, 1, FMath::Abs(V[0]))
32 Вызывает CE_EXPR(round, 1, FMath::RoundToFloat(V[0]))
34 Вызывает CE_EXPR(ceil, 1, FMath::CeilToFloat(V[0]))
36 Вызывает CE_EXPR(floor, 1, FMath::FloorToFloat(V[0]))
39 Вызывает CE_EXPR(sin, 1, FMath::Sin(V[0]))
41 Вызывает CE_EXPR(cos, 1, FMath::Cos(V[0]))
43 Вызывает CE_EXPR(tan, 1, FMath::Tan(V[0]))
45 Вызывает CE_EXPR(asin, 1, FMath::Asin(V[0]))
47 Вызывает CE_EXPR(acos, 1, FMath::Acos(V[0]))
49 Вызывает CE_EXPR(atan, 1, FMath::Atan(V[0]))
52 Вызывает CE_EXPR(sqrt, 1, FMath::Sqrt(V[0]))
54 Вызывает CE_EXPR(isqrt, 1, FMath::InvSqrt(V[0]))
57 Вызывает CE_EXPR(log, 1, FMath::Loge(V[0]))
59 Вызывает CE_EXPR(exp, 1, FMath::Exp(V[0]))
62 Вызывает CE_EXPR(pi, 0, UE_PI)
65 Вызывает CE_EXPR(e, 0, UE_EULERS_NUMBER)
68 Вызывает CE_EXPR(undef, 0, std::numeric_limits<float>::signaling_NaN())
71 Вызывает CE_EXPR(remap, 5, FMath::GetMappedRangeValueClamped(FFloatRange(V[1], V[2]), FFloatRange(V[3], V[4]), V[0]) )
```

<a id="sym-212981"></a>

## CurveExpression::Evaluator::FBuiltinFunctions::FindByName

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 74 · function

```
int32 CurveExpression::Evaluator::FBuiltinFunctions::FindByName(const FName InName) const
```

AST · строки 74–81

```
76 Если (const int32* Index = FunctionNameIndex.Find(InName))
78   Возвращает *Index
80 Возвращает INDEX_NONE
```

<a id="sym-212982"></a>

## CurveExpression::Evaluator::FBuiltinFunctions::IsValidFunctionIndex

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 83 · function

```
bool CurveExpression::Evaluator::FBuiltinFunctions::IsValidFunctionIndex(const int32 InIndex) const
```

Возвращает результат Functions.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает Functions.IsValidIndex(InIndex)
```

<a id="sym-212983"></a>

## CurveExpression::Evaluator::FBuiltinFunctions::GetInfoByIndex

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 88 · function

```
const FEngine::FFunctionInfo & CurveExpression::Evaluator::FBuiltinFunctions::GetInfoByIndex(const int32 InIndex) const
```

Возвращает результат индексирования Functions значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Functions.

Границы Ctags · строки 88–91

```
90 Возвращает Functions[InIndex]
```

<a id="sym-212984"></a>

## CurveExpression::Evaluator::FExpressionObject::ToString

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 101 · function

```
FString CurveExpression::Evaluator::FExpressionObject::ToString() const
```

AST · строки 101–135

```
103 Объявляет — TArray<FString> Items;
104 Перебор — for (const OpElement& Element: Expression)
106   Если (const EOperator* Op = Element.TryGet<EOperator>())
108     Выбор ветви — switch(*Op)
110       Ветка EOperator::Negate
110         Вызывает Items.Add(TEXT("Op[Negate]"))
110         Выходит из ближайшего цикла или switch — break;
111       Ветка EOperator::Add
111         Вызывает Items.Add(TEXT("Op[Add]"))
111         Выходит из ближайшего цикла или switch — break;
112       Ветка EOperator::Subtract
112         Вызывает Items.Add(TEXT("Op[Subtract]"))
112         Выходит из ближайшего цикла или switch — break;
113       Ветка EOperator::Multiply
113         Вызывает Items.Add(TEXT("Op[Multiply]"))
113         Выходит из ближайшего цикла или switch — break;
114       Ветка EOperator::Divide
114         Вызывает Items.Add(TEXT("Op[Divide]"))
114         Выходит из ближайшего цикла или switch — break;
115       Ветка EOperator::Modulo
115         Вызывает Items.Add(TEXT("Op[Modulo]"))
115         Выходит из ближайшего цикла или switch — break;
116       Ветка EOperator::Power
116         Вызывает Items.Add(TEXT("Op[Power]"))
116         Выходит из ближайшего цикла или switch — break;
117       Ветка EOperator::FloorDivide
117         Вызывает Items.Add(TEXT("Op[FloorDivide]"))
117         Выходит из ближайшего цикла или switch — break;
120   Иначе
120     Если (const FName* Constant = Element.TryGet<FName>())
122       Вызывает Items.Add(FString::Printf(TEXT("C[%s]"), *Constant->ToString()))
124     Иначе
124       Если (const FFunctionRef *FuncRef = Element.TryGet<FFunctionRef>())
126         Вызывает Items.Add(FString::Printf(TEXT("F[%d]"), FuncRef->Index))
128       Иначе
128         Если (const float *Value = Element.TryGet<float>())
130           Вызывает Items.Add(FString::Printf(TEXT("V[%g]"), *Value))
134 Возвращает FString::Join(Items, TEXT("\n"))
```

<a id="sym-212985"></a>

## CurveExpression::Evaluator::FExpressionObject::GetUsedConstants

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 138 · function

```
TSet<FName> CurveExpression::Evaluator::FExpressionObject::GetUsedConstants() const
```

AST · строки 138–149

```
140 Объявляет — TSet<FName> UsedConstants;
141 Цикл — for (int32 Index = 0; Index < Expression.Num(); Index++)
143   Если (const FName* ConstantName = Expression[Index].TryGet<FName>())
145     Вызывает UsedConstants.Add(*ConstantName)
148 Возвращает UsedConstants
```

<a id="sym-212986"></a>

## CurveExpression::Evaluator::FExpressionObject::Load

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 152 · function

```
void CurveExpression::Evaluator::FExpressionObject::Load(FArchive & Ar)
```

AST · строки 152–199

```
154 Объявляет — int32 OperandCount = 0;
155 Операция — Ar << OperandCount
157 Вызывает Expression.Reset(OperandCount)
159 Цикл — for (int32 OperandIndex = 0; OperandIndex < OperandCount; OperandIndex++)
161   Объявляет — int32 OperandType = INDEX_NONE;
162   Операция — Ar << OperandType
163   Выбор ветви — switch(OperandType)
165     Ветка OpElement::IndexOfType<EOperator>()
167       Объявляет — int32 OperatorType = 0;
168       Операция — Ar << OperatorType
169       Вызывает Expression.Add(OpElement(TInPlaceType<EOperator>(), static_cast<EOperator>(OperatorType)))
171       Выходит из ближайшего цикла или switch — break;
172     Ветка OpElement::IndexOfType<FName>()
174       Объявляет — FName ConstantName;
175       Операция — Ar << ConstantName
176       Вызывает Expression.Add(OpElement(TInPlaceType<FName>(), ConstantName))
178       Выходит из ближайшего цикла или switch — break;
179     Ветка OpElement::IndexOfType<FFunctionRef>()
181       Объявляет — int32 FunctionIndex;
182       Операция — Ar << FunctionIndex
183       Вызывает Expression.Add(OpElement(TInPlaceType<FFunctionRef>(), FFunctionRef(FunctionIndex)))
185       Выходит из ближайшего цикла или switch — break;
186     Ветка OpElement::IndexOfType<float>()
188       Объявляет — float Value;
189       Операция — Ar << Value
190       Вызывает Expression.Add(OpElement(TInPlaceType<float>(), Value))
192       Выходит из ближайшего цикла или switch — break;
193     Ветка default
194       Вызывает UE_LOGF(LogCurveExpression, Error, "Invalid element type found in serialized expression")
195       Вызывает Ar.SetError()
196       Завершает вызов без значения
```

<a id="sym-212987"></a>

## CurveExpression::Evaluator::FExpressionObject::Save

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 202 · function

```
void CurveExpression::Evaluator::FExpressionObject::Save(FArchive & Ar) const
```

AST · строки 202–243

```
204 Объявляет — int32 OperandCount = Expression.Num();
205 Операция — Ar << OperandCount
207 Перебор — for (const OpElement& Operand: Expression)
209   Объявляет — int32 OperandType = Operand.GetIndex();
210   Операция — Ar << OperandType
212   Выбор ветви — switch(OperandType)
214     Ветка OpElement::IndexOfType<EOperator>()
216       Объявляет — int32 OperatorType = static_cast<int32>(Operand.Get<EOperator>());
217       Операция — Ar << OperatorType
219       Выходит из ближайшего цикла или switch — break;
220     Ветка OpElement::IndexOfType<FName>()
222       Объявляет — FName ConstantName = Operand.Get<FName>();
223       Операция — Ar << ConstantName
225       Выходит из ближайшего цикла или switch — break;
226     Ветка OpElement::IndexOfType<FFunctionRef>()
228       Объявляет — int32 FunctionIndex = Operand.Get<FFunctionRef>().Index;
229       Операция — Ar << FunctionIndex
231       Выходит из ближайшего цикла или switch — break;
232     Ветка OpElement::IndexOfType<float>()
234       Объявляет — float Value = Operand.Get<float>();
235       Операция — Ar << Value
237       Выходит из ближайшего цикла или switch — break;
238     Ветка default
239       Вызывает checkNoEntry()
240       Завершает вызов без значения
```

<a id="sym-212988"></a>

## CurveExpression::Evaluator::IsASCIIDigit

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 248 · function

```
bool CurveExpression::Evaluator::IsASCIIDigit(const TCHAR InCh)
```

AST · строки 248–251

```
250 Возвращает InCh >= '0' && InCh <= '9'
```

<a id="sym-212989"></a>

## CurveExpression::Evaluator::FEngine::TokenToString

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 254 · function

```
FString CurveExpression::Evaluator::FEngine::TokenToString(const FToken & InToken)
```

AST · строки 254–295

```
258 Объявляет — const TCHAR* TypeStr = TEXT("<unknown>");
259 Объявляет — FString ValueStr;
261 Если (const EOperatorToken* TokenKind = InToken.TryGet<EOperatorToken>())
263   Записывает в TypeStr значение TEXT("Token")
264   Выбор ветви — switch(*TokenKind)
266     Ветка EOperatorToken::Negate
266       Записывает в ValueStr значение TEXT("<->")
266       Выходит из ближайшего цикла или switch — break;
267     Ветка EOperatorToken::Add
267       Записывает в ValueStr значение TEXT("+")
267       Выходит из ближайшего цикла или switch — break;
268     Ветка EOperatorToken::Subtract
268       Записывает в ValueStr значение TEXT("-")
268       Выходит из ближайшего цикла или switch — break;
269     Ветка EOperatorToken::Multiply
269       Записывает в ValueStr значение TEXT("*")
269       Выходит из ближайшего цикла или switch — break;
270     Ветка EOperatorToken::Divide
270       Записывает в ValueStr значение TEXT("/")
270       Выходит из ближайшего цикла или switch — break;
271     Ветка EOperatorToken::Modulo
271       Записывает в ValueStr значение TEXT("%")
271       Выходит из ближайшего цикла или switch — break;
272     Ветка EOperatorToken::Power
272       Записывает в ValueStr значение TEXT("**")
272       Выходит из ближайшего цикла или switch — break;
273     Ветка EOperatorToken::FloorDivide
273       Записывает в ValueStr значение TEXT("//")
273       Выходит из ближайшего цикла или switch — break;
274     Ветка EOperatorToken::ParenOpen
274       Записывает в ValueStr значение TEXT("(")
274       Выходит из ближайшего цикла или switch — break;
275     Ветка EOperatorToken::ParenClose
275       Записывает в ValueStr значение TEXT(")")
275       Выходит из ближайшего цикла или switch — break;
276     Ветка EOperatorToken::Comma
276       Записывает в ValueStr значение TEXT(",")
276       Выходит из ближайшего цикла или switch — break;
278     Ветка EOperatorToken::Max
279       Вызывает checkNoEntry()
280       Выходит из ближайшего цикла или switch — break;
283 Иначе
283   Если (const FName* Identifier = InToken.TryGet<FName>())
285     Записывает в TypeStr значение TEXT("Identifier")
286     Записывает в ValueStr значение Identifier->ToString()
288   Иначе
288     Если (const float* Value = InToken.TryGet<float>())
290       Записывает в TypeStr значение TEXT("Value")
291       Записывает в ValueStr значение FString::Printf(TEXT("%g"), *Value)
294 Возвращает FString::Printf(TEXT("%s[%s]"), TypeStr, *ValueStr)
```

<a id="sym-212990"></a>

## CurveExpression::Evaluator::FEngine::ParseFloat

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 298 · function

```
FTokenParseResult CurveExpression::Evaluator::FEngine::ParseFloat(FStringView & InOutParseRange,FStringView InExpression)
```

AST · строки 298–479

```
306 Объявляет — constexpr int32 MaxPrecision = 11;
310 Объявляет — int32 DecimalPointPos = -1;
311 Объявляет — int32 MantissaLen = 0;
312 Объявляет — int32 SignificantDigitStart = -1;
313 Цикл — for (; MantissaLen < InOutParseRange.Len(); MantissaLen++)
315   Объявляет — const TCHAR Ch = InOutParseRange[MantissaLen];
316   Если (!IsASCIIDigit(Ch))
320     Если (Ch != '.' || DecimalPointPos >= 0)
322       Выходит из ближайшего цикла или switch — break;
324     Записывает в DecimalPointPos значение MantissaLen
326   Иначе
326     Если (Ch != '0' && SignificantDigitStart < 0)
328       Записывает в SignificantDigitStart значение MantissaLen
333 Объявляет — int32 LastPos = MantissaLen;
334 Объявляет — int32 SignificantDigitCount = SignificantDigitStart >= 0 ? MantissaLen - SignificantDigitStart : 0;
338 Если (DecimalPointPos < 0)
340   Записывает в DecimalPointPos значение MantissaLen
342 Иначе
344   Операция — MantissaLen--
348   Если (SignificantDigitStart < DecimalPointPos)
350     Операция — SignificantDigitCount--
354 Если (MantissaLen == 0)
357   Возвращает FTokenParseResult(TEXT("Invalid floating point value"), InOutParseRange.Left(1), InExpression.GetData())
363 Объявляет — int32 FractionExponent;
364 Если (SignificantDigitCount > MaxPrecision)
366   Записывает в FractionExponent значение DecimalPointPos - MaxPrecision
367   Записывает в SignificantDigitCount значение MaxPrecision
369 Иначе
371   Записывает в FractionExponent значение DecimalPointPos - MantissaLen
375 Объявляет — uint64 IntegerValue = 0;
376 Объявляет — const TCHAR *Digits = InOutParseRange.GetData() + SignificantDigitStart;
377 Цикл — for (int32 DigitIndex = 0; DigitIndex < SignificantDigitCount; DigitIndex++)
379   Объявляет — TCHAR Ch = *Digits++;
380   Если (Ch == '.')
382     Записывает в Ch значение *Digits++
384   Записывает в IntegerValue значение 10 * IntegerValue + (Ch - '0')
386 Объявляет — double Fraction = static_cast<double>(IntegerValue);
389 Объявляет — int32 Exponent = 0;
390 Объявляет — bool IsExponentNegative = false;
393 Если ((LastPos + 1) < InOutParseRange.Len() && (InOutParseRange[LastPos] == 'e' || InOutParseRange[LastPos] == 'E'))
396   Объявляет — int32 ExponentPos = LastPos + 1;
397   Если (InOutParseRange[ExponentPos] == '+')
399     Операция — ExponentPos++
401   Иначе
401     Если (InOutParseRange[ExponentPos] == '-')
403       Записывает в IsExponentNegative значение true
404       Операция — ExponentPos++
407   Объявляет — int32 DigitCount = 0;
408   Цикл с условием — while(ExponentPos < InOutParseRange.Len() && IsASCIIDigit(InOutParseRange[ExponentPos]))
411     Если (DigitCount < 2)
413       Записывает в Exponent значение Exponent * 10 + (InOutParseRange[ExponentPos] - '0')
415     Операция — ExponentPos++
416     Операция — DigitCount++
421   Если (DigitCount > 0)
423     Записывает в LastPos значение ExponentPos
428 Если (IsExponentNegative)
430   Записывает в Exponent значение FractionExponent - Exponent
432 Иначе
434   Записывает в Exponent значение FractionExponent + Exponent
438 Если (Exponent < 0)
440   Записывает в IsExponentNegative значение true
441   Записывает в Exponent значение -Exponent
443 Иначе
445   Записывает в IsExponentNegative значение false
448 Записывает в Exponent значение FMath::Min(Exponent, std::numeric_limits<float>::max_exponent10)
449 Объявляет — double DoubleExponent = 1.0;
451 Перебор — for(const double PowerOf2Exp: {1.0e1, 1.0e2, 1.0e4, 1.0e8, 1.0e16, 1.0e32})
453   Если (Exponent == 0)
455     Выходит из ближайшего цикла или switch — break;
457   Если (Exponent & 1)
459     Обновляет DoubleExponent операцией *= с PowerOf2Exp
461   Обновляет Exponent операцией >>= с 1
464 Если (IsExponentNegative)
466   Обновляет Fraction операцией /= с DoubleExponent
468 Иначе
470   Обновляет Fraction операцией *= с DoubleExponent
473 Объявляет — const FStringView TokenParseRange(InOutParseRange.Left(LastPos));
476 Записывает в InOutParseRange значение InOutParseRange.Mid(LastPos)
478 Возвращает FTokenParseResult(FToken(TInPlaceType<float>(), Fraction), TokenParseRange, InExpression.GetData())
```

<a id="sym-212991"></a>

## CurveExpression::Evaluator::FEngine::ParseIdentifier

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 482 · function

```
FTokenParseResult CurveExpression::Evaluator::FEngine::ParseIdentifier(FStringView & InOutParseRange,FStringView InExpression)
```

AST · строки 482–543

```
488 Объявляет — bool bStopAtSingleQuote = false;
489 Объявляет — int32 ParseIndex = 0;
490 Если (InOutParseRange[0] == '\'')
492   Записывает в bStopAtSingleQuote значение true
493   Операция — ParseIndex++
494   Если (ParseIndex >= InOutParseRange.Len())
496     Возвращает FTokenParseResult(TEXT("Missing end quote for constant"), InOutParseRange, InExpression.GetData())
500 Иначе
500   Если (!FChar::IsAlpha(InOutParseRange[0]) && InOutParseRange[0] != '_')
502     Возвращает FTokenParseResult(TEXT("Unexpected character"), InOutParseRange.Left(1), InExpression.GetData())
505 Объявляет — const int32 ConstantStart = ParseIndex;
506 Объявляет — int32 ConstantEnd;
508 Операция — ParseIndex++
510 Если (bStopAtSingleQuote)
512   Цикл с условием — while(ParseIndex < InOutParseRange.Len() && InOutParseRange[ParseIndex] != '\'')
514     Операция — ParseIndex++
517   Если (ParseIndex == InOutParseRange.Len())
519     Возвращает FTokenParseResult(TEXT("Missing end quote for constant"), InOutParseRange, InExpression.GetData())
522   Записывает в ConstantEnd значение ParseIndex
523   Операция — ParseIndex++
525 Иначе
527   Цикл с условием — while(ParseIndex < InOutParseRange.Len() && (FChar::IsAlnum(InOutParseRange[ParseIndex]) || InOutParseRange[ParseIndex] == '_'))
530     Операция — ParseIndex++
533   Записывает в ConstantEnd значение ParseIndex
536 Объявляет — const FStringView Identifier(InOutParseRange.SubStr(ConstantStart, ConstantEnd - ConstantStart));
537 Объявляет — const FName Name(Identifier.Len(), Identifier.GetData());
539 Объявляет — const FStringView TokenParseRange(InOutParseRange.Left(ParseIndex));
540 Записывает в InOutParseRange значение InOutParseRange.Mid(ParseIndex)
542 Возвращает FTokenParseResult(FToken(TInPlaceType<FName>(), Name), TokenParseRange, InExpression.GetData())
```

<a id="sym-212992"></a>

## CurveExpression::Evaluator::FEngine::ParseToken

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 546 · function

```
FTokenParseResult CurveExpression::Evaluator::FEngine::ParseToken(FStringView & InOutParseRange,FStringView InExpression)
```

AST · строки 546–599

```
551 Объявляет — auto TokenResult = [&InOutParseRange, Expression=InExpression.GetData()](EOperatorToken InTokenKind, int32 InTokenLength) { const FStringView TokenRange(InOutParseRange.Left(InTokenLength)); InOutParseRange = InOutParseRange.Mid(InTokenLength); return FTokenParseResult(FToken(TInPlaceType<EOperatorToken>(), InTokenKind), TokenRange, Expression); };
558 Выбор ветви — switch(InOutParseRange[0])
560   Ветка '+'
561     Возвращает TokenResult(EOperatorToken::Add, 1)
563   Ветка '-'
564     Возвращает TokenResult(EOperatorToken::Subtract, 1)
566   Ветка '*'
567     Если (InOutParseRange.Len() >= 2 && InOutParseRange[1] == '*')
569       Возвращает TokenResult(EOperatorToken::Power, 2)
571     Возвращает TokenResult(EOperatorToken::Multiply, 1)
573   Ветка '/'
574     Если (InOutParseRange.Len() >= 2 && InOutParseRange[1] == '/')
576       Возвращает TokenResult(EOperatorToken::FloorDivide, 2)
578     Возвращает TokenResult(EOperatorToken::Divide, 1)
580   Ветка '%'
581     Возвращает TokenResult(EOperatorToken::Modulo, 1)
583   Ветка '('
584     Возвращает TokenResult(EOperatorToken::ParenOpen, 1)
586   Ветка ')'
587     Возвращает TokenResult(EOperatorToken::ParenClose, 1)
589   Ветка ','
590     Возвращает TokenResult(EOperatorToken::Comma, 1)
592   Ветка default
593     Если (IsASCIIDigit(InOutParseRange[0]) || InOutParseRange[0] == '.')
595       Возвращает ParseFloat(InOutParseRange, InExpression)
597     Возвращает ParseIdentifier(InOutParseRange, InExpression)
```

<a id="sym-212993"></a>

## CurveExpression::Evaluator::FEngine::ParseToken::__anoncd7df0370102

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 552 · function

```
CurveExpression::Evaluator::FEngine::ParseToken::__anoncd7df0370102(EOperatorToken InTokenKind, int32 InTokenLength)
```

Лямбда AST · строки 552–556

```
551 Захват лямбды — [&InOutParseRange, Expression=InExpression.GetData()]
553 Объявляет — const FStringView TokenRange(InOutParseRange.Left(InTokenLength));
554 Записывает в InOutParseRange значение InOutParseRange.Mid(InTokenLength)
555 Возвращает FTokenParseResult(FToken(TInPlaceType<EOperatorToken>(), InTokenKind), TokenRange, Expression)
```

<a id="sym-212994"></a>

## CurveExpression::Evaluator::FEngine::Parse

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 602 · function

```
TVariant<FExpressionObject,FParseError> CurveExpression::Evaluator::FEngine::Parse(FStringView InExpression,TFunction<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

AST · строки 602–856

```
607 Операция — enum class EAssociativity { None, Left, Right }
613 Операция — struct FOperatorTokenInfo { EOperatorToken OperatorToken; int32 Precedence; EAssociativity Associativity; TOptional<FExpressionObject::EOperator> Operator; }
621 Объявляет — auto GetOperatorTokenInfo = [](EOperatorToken InOpToken) { static const FOperatorTokenInfo OperatorTokenInfo[] = { { EOperatorToken::Negate, 5, EAssociativity::Right, FExpressionObject::EOperator::Negate}, { EOperatorToken::Add, 1, EAssociativity::Left, FExpressionObject::EOperator::Add}, { EOperatorToken::Subtract, 1, EAssociativity::Left, FExpressionObject::EOperator::Subtract}, { EOperatorToken::Multiply, 2, EAssociativity::Left, FExpressionObject::EOperator::Multiply}, { EOperatorToken::Divide, 2, EAssociativity::Left, FExpressionObject::EOperator::Divide}, { EOperatorToken::Modulo, 3, EAssociativity::Left, FExpressionObject::EOperator::Modulo}, { EOperatorToken::Power, 4, EAssociativity::Right, FExpressionObject::EOperator::Power}, { EOperatorToken::FloorDivide, 3, EAssociativity::Left, FExpressionObject::EOperator::FloorDivide}, { EOperatorToken::ParenOpen, 0, EAssociativity::None}, { EOperatorToken::ParenClose, 0, EAssociativity::None}, { EOperatorToken::Comma, 0, EAssociativity::None}, }; static_assert(sizeof(OperatorTokenInfo) / sizeof(FOperatorTokenInfo) == (int32)EOperatorToken::Max); checkSlow(OperatorTokenInfo[static_cast<int32>(InOpToken)].OperatorToken == InOpToken); return OperatorTokenInfo[static_cast<int32>(InOpToken)]; };
641 Объявляет — static TVariant<FExpressionObject, FParseError> EmptyResult{TInPlaceType<FExpressionObject>()};
643 Объявляет — TStringView ParseRange = InExpression.TrimStartAndEnd();
644 Если (ParseRange.IsEmpty())
646   Возвращает EmptyResult
651 Объявляет — TArray<FExpressionObject::OpElement, TInlineAllocator<64>> Expression;
652 Объявляет — TArray<FParseLocation, TInlineAllocator<64>> Locations;
653 Объявляет — TArray<TTuple<EOperatorToken, FParseLocation>, TInlineAllocator<32>> OperatorStack;
655 Операция — struct FFunctionCallInfo { int32 FunctionIndex = INDEX_NONE; int32 CountedCommas = 0; int32 OpeningOpStackSize = 0; int32 ExpressionSize = 0; FParseLocation Location{}; }
663 Объявляет — TArray<FFunctionCallInfo, TInlineAllocator<32>> FunctionStack;
665 Объявляет — auto ParseError = [](FString&& InError, FParseLocation InLocation) { return TVariant<FExpressionObject, FParseError>(TInPlaceType<FParseError>(), MoveTemp(InError), InLocation); };
669 Объявляет — auto PushOperatorTokenToExpression = [GetOperatorTokenInfo, &Expression, &Locations](TTuple<EOperatorToken, FParseLocation> InTokenAndLocation) { Expression.Push(FExpressionObject::OpElement(TInPlaceType<FExpressionObject::EOperator>(), *GetOperatorTokenInfo(InTokenAndLocation.Get<0>()).Operator)); Locations.Push(InTokenAndLocation.Get<1>()); };
677 Объявляет — TOptional<FToken> LastToken;
679 Тело цикла — do
681   Объявляет — FTokenParseResult ParseResult = ParseToken(ParseRange, InExpression);
683   Если (ParseResult.IsError())
685     Возвращает TVariant<FExpressionObject, FParseError>(TInPlaceType<FParseError>(), ParseResult.GetParseError())
688   Объявляет — const FToken& Token = ParseResult.GetToken();
692   Если (const FName* Identifier = Token.TryGet<FName>())
694     Если (LastToken.IsSet() && (LastToken->IsType<FName>() || LastToken->IsType<float>()))
697       Возвращает ParseError(TEXT("Expected an operator"), ParseResult.Location)
699     Вызывает Expression.Push(FExpressionObject::OpElement(TInPlaceType<FName>(), *Identifier))
700     Вызывает Locations.Push(ParseResult.Location)
702   Иначе
702     Если (const float* Value = Token.TryGet<float>())
704       Если (LastToken.IsSet() && (LastToken->IsType<FName>() || LastToken->IsType<float>()))
707         Возвращает ParseError(TEXT("Expected an operator"), ParseResult.Location)
709       Вызывает Expression.Push(FExpressionObject::OpElement(TInPlaceType<float>(), *Value))
710       Вызывает Locations.Push(ParseResult.Location)
712     Иначе
714       Объявляет — EOperatorToken Op = Token.Get<EOperatorToken>();
715       Объявляет — const FOperatorTokenInfo& TokenInfo = GetOperatorTokenInfo(Op);
718       Если (LastToken.IsSet())
720         Если (const EOperatorToken* LastOp = LastToken->TryGet<EOperatorToken>())
722           Объявляет — const FOperatorTokenInfo& LastTokenInfo = GetOperatorTokenInfo(*LastOp);
723           Если (TokenInfo.Operator.IsSet() && LastTokenInfo.Operator.IsSet())
725             Возвращает ParseError(TEXT("Expected an expression"), ParseResult.Location)
727           Если (*LastOp == EOperatorToken::ParenClose && Op == EOperatorToken::ParenOpen)
729             Возвращает ParseError(TEXT("Expected an operator"), ParseResult.Location)
731           Если (*LastOp == EOperatorToken::ParenOpen && Op == EOperatorToken::ParenClose && (FunctionStack.IsEmpty() || FunctionStack.Top().OpeningOpStackSize != OperatorStack.Num()))
734             Возвращает ParseError(TEXT("Empty Parentheses"), ParseResult.Location)
740       Если (Op == EOperatorToken::Subtract && (!LastToken.IsSet() || (LastToken->IsType<EOperatorToken>() && LastToken->Get<EOperatorToken>() != EOperatorToken::ParenClose)))
743         Записывает в Op значение EOperatorToken::Negate
744         Вызывает OperatorStack.Push({Op, ParseResult.Location})
746       Иначе
746         Если (Op == EOperatorToken::ParenOpen)
748           Вызывает OperatorStack.Push({Op, ParseResult.Location})
752           Если (!Expression.IsEmpty() && Expression.Top().IsType<FName>())
754             Объявляет — FName ConstantName = Expression.Top().Get<FName>();
755             Объявляет — const int32 FunctionIndex = GBuiltinFunctions.FindByName(ConstantName);
756             Если (FunctionIndex == INDEX_NONE)
758               Возвращает ParseError(FString::Printf(TEXT("Unknown function '%s'"), *ConstantName.ToString()), Locations.Top())
761             Вызывает Expression.Pop()
762             Объявляет — const FParseLocation LastLocation = Locations.Pop();
763             Вызывает FunctionStack.Push({FunctionIndex, 0, OperatorStack.Num(), Expression.Num(), LastLocation})
766         Иначе
766           Если (Op == EOperatorToken::ParenClose)
768             Цикл с условием — while(OperatorStack.IsEmpty() || OperatorStack.Last().Key != EOperatorToken::ParenOpen)
770               Если (OperatorStack.IsEmpty())
772                 Возвращает ParseError(TEXT("Mismatched parentheses"), ParseResult.Location)
774               Вызывает PushOperatorTokenToExpression(OperatorStack.Pop(EAllowShrinking::No))
777             Если (!FunctionStack.IsEmpty() && FunctionStack.Top().OpeningOpStackSize == OperatorStack.Num())
780               Объявляет — const FFunctionCallInfo CallInfo = FunctionStack.Pop();
781               Объявляет — const FFunctionInfo& FunctionInfo = GBuiltinFunctions.GetInfoByIndex(CallInfo.FunctionIndex);
782               Объявляет — const int32 ArgumentCount = CallInfo.CountedCommas + (CallInfo.ExpressionSize != Expression.Num());
784               Если (ArgumentCount != FunctionInfo.ArgumentCount)
786                 Возвращает ParseError(FString::Printf(TEXT("Invalid argument count. Expected %d, got %d"), FunctionInfo.ArgumentCount, ArgumentCount), CallInfo.Location.Join(ParseResult.Location))
790               Вызывает Expression.Push(FExpressionObject::OpElement(TInPlaceType<FExpressionObject::FFunctionRef>(), CallInfo.FunctionIndex))
791               Вызывает Locations.Push(ParseResult.Location)
795             Вызывает OperatorStack.Pop(EAllowShrinking::No)
797           Иначе
797             Если (Op == EOperatorToken::Comma)
799               Если (FunctionStack.IsEmpty() || FunctionStack.Top().OpeningOpStackSize != OperatorStack.Num())
801                 Возвращает ParseError(TEXT("Unexpected comma"), ParseResult.Location)
803               Операция — FunctionStack.Top().CountedCommas++
805             Иначе
805               Если (GetOperatorTokenInfo(Op).Associativity == EAssociativity::Left)
808                 Цикл с условием — while (!OperatorStack.IsEmpty() && GetOperatorTokenInfo(OperatorStack.Last().Get<0>()).Precedence >= TokenInfo.Precedence)
810                   Вызывает PushOperatorTokenToExpression(OperatorStack.Pop(EAllowShrinking::No))
812                 Вызывает OperatorStack.Push({Op, ParseResult.Location})
814               Иначе
814                 Если (GetOperatorTokenInfo(Op).Associativity == EAssociativity::Right)
817                   Цикл с условием — while (!OperatorStack.IsEmpty() && GetOperatorTokenInfo(OperatorStack.Last().Get<0>()).Precedence > TokenInfo.Precedence)
819                     Вызывает PushOperatorTokenToExpression(OperatorStack.Pop(EAllowShrinking::No))
821                   Вызывает OperatorStack.Push({Op, ParseResult.Location})
825   Записывает в LastToken значение Token
826   Записывает в ParseRange значение ParseRange.TrimStart()
679 Условие продолжения — (!ParseRange.IsEmpty())
829 Цикл с условием — while (!OperatorStack.IsEmpty())
831   Если (!GetOperatorTokenInfo(OperatorStack.Last().Get<0>()).Operator.IsSet())
833     Возвращает ParseError(TEXT("Mismatched parentheses"), OperatorStack.Last().Get<1>())
835   Вызывает PushOperatorTokenToExpression(OperatorStack.Pop(EAllowShrinking::No))
839 Если (InConstantEvaluator)
841   Цикл — for (int32 Index = 0; Index < Expression.Num(); Index++)
843     Если (const FName* ConstantName = Expression[Index].TryGet<FName>())
845       Если (!InConstantEvaluator(*ConstantName).IsSet())
847         Возвращает ParseError(*FString::Printf(TEXT("Unknown identifier '%s'"), *ConstantName->ToString()), Locations[Index])
853 Объявляет — FExpressionObject S;
854 Записывает в S.Expression значение Expression
855 Возвращает TVariant<FExpressionObject, FParseError>(TInPlaceType<FExpressionObject>(), S)
```

<a id="sym-212995"></a>

## CurveExpression::Evaluator::FEngine::Parse::__anoncd7df0370202

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 622 · function

```
CurveExpression::Evaluator::FEngine::Parse::__anoncd7df0370202(EOperatorToken InOpToken)
```

Лямбда AST · строки 622–639

```
621 Захват лямбды — []
623 Объявляет — static const FOperatorTokenInfo OperatorTokenInfo[] = { { EOperatorToken::Negate, 5, EAssociativity::Right, FExpressionObject::EOperator::Negate}, { EOperatorToken::Add, 1, EAssociativity::Left, FExpressionObject::EOperator::Add}, { EOperatorToken::Subtract, 1, EAssociativity::Left, FExpressionObject::EOperator::Subtract}, { EOperatorToken::Multiply, 2, EAssociativity::Left, FExpressionObject::EOperator::Multiply}, { EOperatorToken::Divide, 2, EAssociativity::Left, FExpressionObject::EOperator::Divide}, { EOperatorToken::Modulo, 3, EAssociativity::Left, FExpressionObject::EOperator::Modulo}, { EOperatorToken::Power, 4, EAssociativity::Right, FExpressionObject::EOperator::Power}, { EOperatorToken::FloorDivide, 3, EAssociativity::Left, FExpressionObject::EOperator::FloorDivide}, { EOperatorToken::ParenOpen, 0, EAssociativity::None}, { EOperatorToken::ParenClose, 0, EAssociativity::None}, { EOperatorToken::Comma, 0, EAssociativity::None}, };
636 Операция — static_assert(sizeof(OperatorTokenInfo) / sizeof(FOperatorTokenInfo) == (int32)EOperatorToken::Max);
637 Вызывает checkSlow(OperatorTokenInfo[static_cast<int32>(InOpToken)].OperatorToken == InOpToken)
638 Возвращает OperatorTokenInfo[static_cast<int32>(InOpToken)]
```

<a id="sym-212996"></a>

## CurveExpression::Evaluator::FEngine::Parse::__anoncd7df0370302

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 666 · function

```
CurveExpression::Evaluator::FEngine::Parse::__anoncd7df0370302(FString&& InError, FParseLocation InLocation)
```

Лямбда AST · строки 666–668

```
665 Захват лямбды — []
667 Возвращает TVariant<FExpressionObject, FParseError>(TInPlaceType<FParseError>(), MoveTemp(InError), InLocation)
```

<a id="sym-212997"></a>

## CurveExpression::Evaluator::FEngine::Parse::__anoncd7df0370402

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 670 · function

```
CurveExpression::Evaluator::FEngine::Parse::__anoncd7df0370402(TTuple<EOperatorToken, FParseLocation> InTokenAndLocation)
```

Лямбда AST · строки 670–674

```
669 Захват лямбды — [GetOperatorTokenInfo, &Expression, &Locations]
671 Вызывает Expression.Push(FExpressionObject::OpElement(TInPlaceType<FExpressionObject::EOperator>(), *GetOperatorTokenInfo(InTokenAndLocation.Get<0>()).Operator))
673 Вызывает Locations.Push(InTokenAndLocation.Get<1>())
```

<a id="sym-212998"></a>

## CurveExpression::Evaluator::FEngine::Execute

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 859 · function

```
float CurveExpression::Evaluator::FEngine::Execute(const FExpressionObject & InExpressionObject,TFunctionRef<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

AST · строки 859–988

```
865 Если (InExpressionObject.Expression.IsEmpty())
867   Возвращает 0.0f
872 Объявляет — TArray<float, TInlineAllocator<32>> ValueStack;
874 Перебор — for (const FExpressionObject::OpElement& Token: InExpressionObject.Expression)
876   Если (const float* Value = Token.TryGet<float>())
878     Вызывает ValueStack.Push(*Value)
880   Иначе
880     Если (const FName* ConstantName = Token.TryGet<FName>())
882       Объявляет — TOptional<float> ConstantValue = InConstantEvaluator(*ConstantName);
883       Вызывает ValueStack.Push(ConstantValue.IsSet() ? ConstantValue.GetValue() : 0.0f)
885     Иначе
885       Если (const FExpressionObject::EOperator* Operator = Token.TryGet<FExpressionObject::EOperator>())
887         Выбор ветви — switch(*Operator)
889           Ветка FExpressionObject::EOperator::Negate
891             Записывает в ValueStack.Last() значение -ValueStack.Last()
893             Выходит из ближайшего цикла или switch — break;
895           Ветка FExpressionObject::EOperator::Add
897             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
898             Обновляет ValueStack.Last() операцией += с V
900             Выходит из ближайшего цикла или switch — break;
901           Ветка FExpressionObject::EOperator::Subtract
903             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
904             Обновляет ValueStack.Last() операцией -= с V
906             Выходит из ближайшего цикла или switch — break;
907           Ветка FExpressionObject::EOperator::Multiply
909             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
910             Обновляет ValueStack.Last() операцией *= с V
912             Выходит из ближайшего цикла или switch — break;
913           Ветка FExpressionObject::EOperator::Divide
915             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
916             Если (FMath::IsNearlyZero(V))
918               Записывает в ValueStack.Last() значение 0.0f
920             Иначе
922               Обновляет ValueStack.Last() операцией /= с V
925             Выходит из ближайшего цикла или switch — break;
926           Ветка FExpressionObject::EOperator::Modulo
928             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
929             Если (FMath::IsNearlyZero(V))
931               Записывает в ValueStack.Last() значение 0.0f
933             Иначе
935               Записывает в ValueStack.Last() значение FMath::Fmod(ValueStack.Last(), V)
938             Выходит из ближайшего цикла или switch — break;
939           Ветка FExpressionObject::EOperator::Power
941             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
942             Записывает в ValueStack.Last() значение FMath::Pow(ValueStack.Last(), V)
943             Если (!FMath::IsFinite(ValueStack.Last()))
945               Записывает в ValueStack.Last() значение 0.0f
948             Выходит из ближайшего цикла или switch — break;
949           Ветка FExpressionObject::EOperator::FloorDivide
951             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
952             Если (FMath::IsNearlyZero(V))
954               Записывает в ValueStack.Last() значение 0.0f
956             Иначе
958               Обновляет ValueStack.Last() операцией /= с V
960             Записывает в ValueStack.Last() значение FMath::Floor(ValueStack.Last())
962             Выходит из ближайшего цикла или switch — break;
965       Иначе
965         Если (const FExpressionObject::FFunctionRef* FuncRef = Token.TryGet<FExpressionObject::FFunctionRef>())
969           Если (!GBuiltinFunctions.IsValidFunctionIndex(FuncRef->Index))
971             Возвращает 0.0f
974           Объявляет — const FFunctionInfo& FunctionInfo = GBuiltinFunctions.GetInfoByIndex(FuncRef->Index);
975           Вызывает check(FunctionInfo.ArgumentCount <= ValueStack.Num())
977           Объявляет — TArrayView<float> ValueView(ValueStack.GetData() + ValueStack.Num() - FunctionInfo.ArgumentCount, FunctionInfo.ArgumentCount);
978           Объявляет — const float FuncValue = FunctionInfo.FunctionPtr(ValueView);
979           Цикл — for (int32 Index = 0; Index < FunctionInfo.ArgumentCount; Index++)
981             Вызывает ValueStack.Pop(EAllowShrinking::No)
983           Вызывает ValueStack.Push(FuncValue)
987 Возвращает ValueStack.Last()
```

<a id="sym-212999"></a>

## CurveExpression::Evaluator::FEngine::Evaluate

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 991 · function

```
TOptional<float> CurveExpression::Evaluator::FEngine::Evaluate(FStringView InExpression,TFunctionRef<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

AST · строки 991–1003

```
996 Объявляет — TVariant<FExpressionObject, FParseError> Result = Parse(InExpression);
997 Если (const FExpressionObject* ExpressionObject = Result.TryGet<FExpressionObject>())
999   Возвращает Execute(*ExpressionObject, InConstantEvaluator)
1002 Возвращает {}
```

<a id="sym-213000"></a>

## CurveExpression::Evaluator::FEngine::Verify

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Private/ExpressionEvaluator.cpp, строка 1006 · function

```
TOptional<FParseError> CurveExpression::Evaluator::FEngine::Verify(FStringView InExpression,TFunction<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

AST · строки 1006–1017

```
1011 Объявляет — TVariant<FExpressionObject, FParseError> Result = Parse(InExpression, InConstantEvaluator);
1012 Если (const FParseError* Error = Result.TryGet<FParseError>())
1014   Возвращает *Error
1016 Возвращает {}
```


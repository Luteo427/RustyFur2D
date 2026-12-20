# Записи 1288001–1289000

[По модулям](README.md) · [Предыдущий том](symbols-1288.md) · [Следующий том](symbols-1290.md)

<a id="sym-1288001"></a>

## USceneComponent::PreNetReceive

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 975 · prototype

```
void USceneComponent::PreNetReceive()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322253)

<a id="sym-1288002"></a>

## USceneComponent::PostNetReceive

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 976 · prototype

```
void USceneComponent::PostNetReceive()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322254)

<a id="sym-1288003"></a>

## USceneComponent::PostRepNotifies

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 977 · prototype

```
void USceneComponent::PostRepNotifies()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322255)

<a id="sym-1288004"></a>

## USceneComponent::Serialize

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 978 · prototype

```
void USceneComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322256)

<a id="sym-1288005"></a>

## USceneComponent::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 980 · prototype

```
void USceneComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322099)

<a id="sym-1288006"></a>

## USceneComponent::IsDataValid

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 984 · prototype

```
EDataValidationResult USceneComponent::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322111)

<a id="sym-1288007"></a>

## USceneComponent::NeedsLoadForTargetPlatform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 985 · prototype

```
bool USceneComponent::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322110)

<a id="sym-1288008"></a>

## USceneComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 986 · prototype

```
void USceneComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322112)

<a id="sym-1288009"></a>

## USceneComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 987 · prototype

```
void USceneComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322113)

<a id="sym-1288010"></a>

## USceneComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 988 · prototype

```
bool USceneComponent::CanEditChange(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322259)

<a id="sym-1288011"></a>

## USceneComponent::PostMigrate

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 992 · prototype

```
void USceneComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322260)

<a id="sym-1288012"></a>

## USceneComponent::InternalSetWorldLocationAndRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1001 · prototype

```
bool USceneComponent::InternalSetWorldLocationAndRotation(FVector NewLocation,const FQuat & NewQuat,bool bNoPhysics=false,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322229)

Комментарий исходника

```
Internal helper, for use from MoveComponent().  Special codepath since the normal setters call MoveComponent.
@return: true if location or rotation was changed.
```

<a id="sym-1288013"></a>

## USceneComponent::OnUpdateTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1004 · prototype

```
void USceneComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322115)

Комментарий исходника

```
Native callback when this component is moved
```

<a id="sym-1288014"></a>

## USceneComponent::CheckStaticMobilityAndWarn

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1007 · prototype

```
bool USceneComponent::CheckStaticMobilityAndWarn(const FText & ActionText) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322231)

Комментарий исходника

```
Check if mobility is set to non-static. If it's static we trigger a PIE warning and return true
```

<a id="sym-1288015"></a>

## USceneComponent::UpdateOverlapsImpl

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1010 · prototype

```
bool USceneComponent::UpdateOverlapsImpl(const TOverlapArrayView * PendingOverlaps=nullptr,bool bDoNotifies=true,const TOverlapArrayView * OverlapsAtEndLocation=nullptr)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322230)

Комментарий исходника

```
Internal helper for UpdateOverlaps
```

<a id="sym-1288016"></a>

## USceneComponent::PropagateTransformUpdate

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1013 · prototype

```
void USceneComponent::PropagateTransformUpdate(bool bTransformChanged,EUpdateTransformFlags UpdateTransformFlags=EUpdateTransformFlags::None,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322124)

<a id="sym-1288017"></a>

## USceneComponent::UpdateComponentToWorldWithParent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1014 · prototype

```
void USceneComponent::UpdateComponentToWorldWithParent(USceneComponent * Parent,FName SocketName,EUpdateTransformFlags UpdateTransformFlags,const FQuat & RelativeRotationQuat,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322116)

<a id="sym-1288018"></a>

## USceneComponent::UpdateOverlaps

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1019 · prototype

```
bool USceneComponent::UpdateOverlaps(const TOverlapArrayView * PendingOverlaps=nullptr,bool bDoNotifies=true,const TOverlapArrayView * OverlapsAtEndLocation=nullptr)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322127)

Комментарий исходника

```
Queries world and updates overlap tracking state for this component
```

<a id="sym-1288019"></a>

## USceneComponent::MoveComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1041 · prototype

```
bool USceneComponent::MoveComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * Hit=NULL,EMoveComponentFlags MoveFlags=MOVECOMP_NoFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1289.md#sym-1288124)

Комментарий исходника

```
Tries to move the component by a movement vector (Delta) and sets rotation to NewRotation.
Assumes that the component's current location is valid and that the component does fit in its current Location.
Dispatches blocking hit notifications (if bSweep is true), and calls UpdateOverlaps() after movement to update overlap state.

@note This simply calls the virtual MoveComponentImpl() which can be overridden to implement custom behavior.
@note The overload taking rotation as an FQuat is slightly faster than the version using FRotator (which will be converted to an FQuat)..
@param Delta			The desired location change in world space.
@param NewRotation	The new desired rotation in world space.
@param bSweep		Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
					Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param Teleport		Whether we teleport the physics state (if physics collision is enabled for this object).
					If TeleportPhysics, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
					If None, physics velocity is updated based on the change in position (affecting ragdoll parts).
					If CCD is on and not teleporting, this will affect objects along the entire swept volume.
@param Hit			Optional output describing the blocking hit that stopped the move, if any.
@param MoveFlags		Flags controlling behavior of the move. @see EMoveComponentFlags
@param Teleport      Determines whether to teleport the physics body or not. Teleporting will maintain constant velocity and avoid collisions along the path
@return				True if some movement occurred, false if no movement occurred.
```

<a id="sym-1288020"></a>

## USceneComponent::MoveComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1042 · prototype

```
bool USceneComponent::MoveComponent(const FVector & Delta,const FRotator & NewRotation,bool bSweep,FHitResult * Hit=NULL,EMoveComponentFlags MoveFlags=MOVECOMP_NoFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322232)

<a id="sym-1288021"></a>

## USceneComponent::MoveComponentImpl

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1046 · prototype

```
bool USceneComponent::MoveComponentImpl(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * Hit=NULL,EMoveComponentFlags MoveFlags=MOVECOMP_NoFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322233)

Комментарий исходника

```
Override this method for custom behavior for MoveComponent
```

<a id="sym-1288022"></a>

## USceneComponent::IsDeferringMovementUpdates

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1048 · prototype

```
bool USceneComponent::IsDeferringMovementUpdates(const FScopedMovementUpdate & ScopedUpdate) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322125)

<a id="sym-1288023"></a>

## USceneComponent::HasGroupedMovementUpdate

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1050 · prototype

```
bool USceneComponent::HasGroupedMovementUpdate(const FScopedMovementUpdate & ScopedUpdate) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322126)

<a id="sym-1288024"></a>

## USceneComponent::ConditionalUpdateComponentToWorld

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1054 · prototype

```
void USceneComponent::ConditionalUpdateComponentToWorld()
```

[Разбор связанной реализации](symbols-1289.md#sym-1288123)

Комментарий исходника

```
Call UpdateComponentToWorld if bComponentToWorldUpdated is false.
```

<a id="sym-1288025"></a>

## USceneComponent::IsDeferringMovementUpdates

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1057 · prototype

```
bool USceneComponent::IsDeferringMovementUpdates() const
```

[Разбор связанной реализации](symbols-1289.md#sym-1288143)

Комментарий исходника

```
Returns true if movement is currently within the scope of an FScopedMovementUpdate.
```

<a id="sym-1288026"></a>

## USceneComponent::HasGroupedMovementUpdates

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1060 · prototype

```
bool USceneComponent::HasGroupedMovementUpdates() const
```

[Разбор связанной реализации](symbols-1289.md#sym-1288144)

Комментарий исходника

```
Returns true if this component is part of a grouped movement update that will apply later
```

<a id="sym-1288027"></a>

## USceneComponent::OnAttachmentChanged

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1063 · function

```
void USceneComponent::OnAttachmentChanged()
```

AST · строки 1063–1063

```
1063 Пустое тело функции.
```

<a id="sym-1288028"></a>

## USceneComponent::GetComponentLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1066 · function

```
FVector USceneComponent::GetComponentLocation() const
```

AST · строки 1066–1069

```
1068 Возвращает GetComponentTransform().GetLocation()
```

<a id="sym-1288029"></a>

## USceneComponent::GetComponentRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1072 · function

```
FRotator USceneComponent::GetComponentRotation() const
```

AST · строки 1072–1075

```
1074 Возвращает WorldRotationCache.NormalizedQuatToRotator(GetComponentTransform().GetRotation())
```

<a id="sym-1288030"></a>

## USceneComponent::GetComponentQuat

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1078 · function

```
FQuat USceneComponent::GetComponentQuat() const
```

AST · строки 1078–1081

```
1080 Возвращает GetComponentTransform().GetRotation()
```

<a id="sym-1288031"></a>

## USceneComponent::GetComponentScale

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1084 · function

```
FVector USceneComponent::GetComponentScale() const
```

AST · строки 1084–1087

```
1086 Возвращает GetComponentTransform().GetScale3D()
```

<a id="sym-1288032"></a>

## USceneComponent::SetComponentToWorld

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1090 · function

```
void USceneComponent::SetComponentToWorld(const FTransform & NewComponentToWorld)
```

AST · строки 1090–1094

```
1092 Записывает в bComponentToWorldUpdated значение true
1093 Записывает в ComponentToWorld значение NewComponentToWorld
```

<a id="sym-1288033"></a>

## USceneComponent::GetComponentToWorld

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1100 · function

```
const FTransform & USceneComponent::GetComponentToWorld() const
```

Границы Ctags · строки 1100–1103

```
1102 Возвращает ComponentToWorld
```

<a id="sym-1288034"></a>

## USceneComponent::GetComponentTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1106 · function

```
const FTransform & USceneComponent::GetComponentTransform() const
```

Границы Ctags · строки 1106–1109

```
1108 Возвращает ComponentToWorld
```

<a id="sym-1288035"></a>

## USceneComponent::UpdateChildTransforms

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1112 · prototype

```
void USceneComponent::UpdateChildTransforms(EUpdateTransformFlags UpdateTransformFlags=EUpdateTransformFlags::None,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322203)

Комментарий исходника

```
Update transforms of any components attached to this one.
```

<a id="sym-1288036"></a>

## USceneComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1115 · prototype

```
FBoxSphereBounds USceneComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322137)

Комментарий исходника

```
Calculate the bounds of the component. Default behavior is a bounding box/sphere of zero size.
```

<a id="sym-1288037"></a>

## USceneComponent::CalcLocalBounds

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1118 · function

```
FBoxSphereBounds USceneComponent::CalcLocalBounds() const
```

Возвращает результат GetLocalBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1118–1121

```
1120 Возвращает GetLocalBounds()
```

<a id="sym-1288038"></a>

## USceneComponent::CalcBoundingCylinder

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1127 · prototype

```
void USceneComponent::CalcBoundingCylinder(float & CylinderRadius,float & CylinderHalfHeight) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322138)

Комментарий исходника

```
Calculate the axis-aligned bounding cylinder of the component (radius in X-Y, half-height along Z axis).
Default behavior is just a cylinder around the box of the cached BoxSphereBounds.
```

<a id="sym-1288039"></a>

## USceneComponent::UpdateBounds

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1130 · prototype

```
void USceneComponent::UpdateBounds()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322139)

Комментарий исходника

```
Update the Bounds of the component.
```

<a id="sym-1288040"></a>

## USceneComponent::ShouldCollideWhenPlacing

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1133 · function

```
bool USceneComponent::ShouldCollideWhenPlacing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1133–1136

```
1135 Возвращает false
```

<a id="sym-1288041"></a>

## USceneComponent::UpdatePhysicsVolume

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1143 · prototype

```
void USceneComponent::UpdatePhysicsVolume(bool bTriggerNotifiers)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322225)

Комментарий исходника

```
Updates the PhysicsVolume of this SceneComponent, if bShouldUpdatePhysicsVolume is true.

@param bTriggerNotifiers		if true, send zone/volume change events
```

<a id="sym-1288042"></a>

## USceneComponent::SetPhysicsVolume

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1151 · prototype

```
void USceneComponent::SetPhysicsVolume(APhysicsVolume * NewVolume,bool bTriggerNotifiers)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322226)

Комментарий исходника

```
Replace current PhysicsVolume to input NewVolume

@param NewVolume				NewVolume to replace
@param bTriggerNotifiers		if true, send zone/volume change events
```

<a id="sym-1288043"></a>

## USceneComponent::GetPhysicsVolume

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1157 · prototype

```
APhysicsVolume * USceneComponent::GetPhysicsVolume() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322224)

Комментарий исходника

```
Get the PhysicsVolume overlapping this component.
```

<a id="sym-1288044"></a>

## USceneComponent::GetCollisionResponseToChannels

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1160 · prototype

```
const FCollisionResponseContainer & USceneComponent::GetCollisionResponseToChannels() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322217)

Комментарий исходника

```
Return const reference to CollsionResponseContainer
```

<a id="sym-1288045"></a>

## USceneComponent::IsVisibleInEditor

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1163 · prototype

```
bool USceneComponent::IsVisibleInEditor() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322234)

Комментарий исходника

```
Return true if visible in editor *
```

<a id="sym-1288046"></a>

## USceneComponent::ShouldRender

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1166 · prototype

```
bool USceneComponent::ShouldRender() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322235)

Комментарий исходника

```
return true if it should render *
```

<a id="sym-1288047"></a>

## USceneComponent::CanEverRender

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1169 · prototype

```
bool USceneComponent::CanEverRender() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322236)

Комментарий исходника

```
return true if it can ever render *
```

<a id="sym-1288048"></a>

## USceneComponent::ShouldComponentAddToScene

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1176 · prototype

```
bool USceneComponent::ShouldComponentAddToScene() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322237)

Комментарий исходника

```
Looking at various values of the component, determines if this
 component should be added to the scene
@return true if the component is visible and should be added to the scene, false otherwise
```

<a id="sym-1288049"></a>

## USceneComponent::PostEditComponentMove

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1180 · prototype

```
void USceneComponent::PostEditComponentMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322258)

Комментарий исходника

```
Called when this component is moved in the editor
```

<a id="sym-1288050"></a>

## USceneComponent::GetNumUncachedStaticLightingInteractions

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1183 · prototype

```
const int32 USceneComponent::GetNumUncachedStaticLightingInteractions() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322266)

Комментарий исходника

```
Returns number of lighting interactions that need to be recalculated
```

<a id="sym-1288051"></a>

## USceneComponent::PreFeatureLevelChange

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1186 · function

```
void USceneComponent::PreFeatureLevelChange(ERHIFeatureLevel::Type PendingFeatureLevel)
```

AST · строки 1186–1186

```
1186 Пустое тело функции.
```

<a id="sym-1288052"></a>

## USceneComponent::CalcNewComponentToWorld

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1194 · function

```
FTransform USceneComponent::CalcNewComponentToWorld(const FTransform & NewRelativeTransform,const USceneComponent * Parent=nullptr,FName SocketName=NAME_None) const
```

AST · строки 1194–1212

```
1196 Записывает в SocketName значение Parent ? SocketName : GetAttachSocketName()
1197 Записывает в Parent значение Parent ? Parent : GetAttachParent()
1198 Если (Parent)
1200   Объявляет — const bool bGeneral = IsUsingAbsoluteLocation() || IsUsingAbsoluteRotation() || IsUsingAbsoluteScale();
1201   Если (!bGeneral)
1203     Возвращает NewRelativeTransform * Parent->GetSocketTransform(SocketName)
1206   Возвращает CalcNewComponentToWorld_GeneralCase(NewRelativeTransform, Parent, SocketName)
1208 Иначе
1210   Возвращает NewRelativeTransform
```

<a id="sym-1288053"></a>

## USceneComponent::CalcNewComponentToWorld_GeneralCase

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1215 · prototype

```
FTransform USceneComponent::CalcNewComponentToWorld_GeneralCase(const FTransform & NewRelativeTransform,const USceneComponent * Parent,FName SocketName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322114)

Комментарий исходника

```
Utility function to handle calculating transform with a parent
```

<a id="sym-1288054"></a>

## USceneComponent::K2_SetRelativeLocationAndRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1231 · prototype

```
void USceneComponent::K2_SetRelativeLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322269)

Комментарий исходника

```
Set the location and rotation of the component relative to its parent
@param NewLocation		New location of the component relative to its parent.
@param NewRotation		New rotation of the component relative to its parent.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1288055"></a>

## USceneComponent::SetRelativeLocationAndRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1232 · prototype

```
void USceneComponent::SetRelativeLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322141)

<a id="sym-1288056"></a>

## USceneComponent::SetRelativeLocationAndRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1233 · prototype

```
void USceneComponent::SetRelativeLocationAndRotation(FVector NewLocation,const FQuat & NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322140)

<a id="sym-1288057"></a>

## USceneComponent::SetAbsolute

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1237 · prototype

```
void USceneComponent::SetAbsolute(bool bNewAbsoluteLocation=false,bool bNewAbsoluteRotation=false,bool bNewAbsoluteScale=false)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322167)

Комментарий исходника

```
Set which parts of the relative transform should be relative to parent, and which should be relative to world
```

<a id="sym-1288058"></a>

## USceneComponent::K2_SetWorldLocationAndRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1252 · prototype

```
void USceneComponent::K2_SetWorldLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322270)

Комментарий исходника

```
Set the relative location and rotation of the component to put it at the supplied pose in world space.
@param NewLocation		New location in world space for the component.
@param NewRotation		New rotation in world space for the component.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1288059"></a>

## USceneComponent::SetWorldLocationAndRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1253 · prototype

```
void USceneComponent::SetWorldLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322164)

<a id="sym-1288060"></a>

## USceneComponent::SetWorldLocationAndRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1256 · prototype

```
void USceneComponent::SetWorldLocationAndRotation(FVector NewLocation,const FQuat & NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322165)

Комментарий исходника

```
Set the relative location and FQuat rotation of the component to put it at the supplied pose in world space.
```

<a id="sym-1288061"></a>

## USceneComponent::SetWorldLocationAndRotationNoPhysics

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1259 · prototype

```
void USceneComponent::SetWorldLocationAndRotationNoPhysics(const FVector & NewLocation,const FRotator & NewRotation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322166)

Комментарий исходника

```
Special version of SetWorldLocationAndRotation that does not affect physics.
```

<a id="sym-1288062"></a>

## USceneComponent::IsWorldGeometry

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1262 · prototype

```
bool USceneComponent::IsWorldGeometry() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322215)

Комментарий исходника

```
Is this component considered 'world' geometry, by default checks if this uses the WorldStatic collision channel
```

<a id="sym-1288063"></a>

## USceneComponent::GetCollisionEnabled

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1265 · prototype

```
ECollisionEnabled::Type USceneComponent::GetCollisionEnabled() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322216)

Комментарий исходника

```
Returns the form of collision for this component
```

<a id="sym-1288064"></a>

## USceneComponent::IsCollisionEnabled

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1268 · function

```
bool USceneComponent::IsCollisionEnabled() const
```

AST · строки 1268–1271

```
1270 Возвращает GetCollisionEnabled() != ECollisionEnabled::NoCollision
```

<a id="sym-1288065"></a>

## USceneComponent::IsQueryCollisionEnabled

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1274 · function

```
bool USceneComponent::IsQueryCollisionEnabled() const
```

AST · строки 1274–1277

```
1276 Возвращает CollisionEnabledHasQuery(GetCollisionEnabled())
```

<a id="sym-1288066"></a>

## USceneComponent::IsPhysicsCollisionEnabled

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1280 · function

```
bool USceneComponent::IsPhysicsCollisionEnabled() const
```

AST · строки 1280–1283

```
1282 Возвращает CollisionEnabledHasPhysics(GetCollisionEnabled())
```

<a id="sym-1288067"></a>

## USceneComponent::GetCollisionResponseToChannel

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1286 · prototype

```
ECollisionResponse USceneComponent::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322218)

Комментарий исходника

```
Returns the response that this component has to a specific collision channel.
```

<a id="sym-1288068"></a>

## USceneComponent::GetCollisionObjectType

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1289 · prototype

```
ECollisionChannel USceneComponent::GetCollisionObjectType() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322219)

Комментарий исходника

```
Returns the channel that this component belongs to when it moves.
```

<a id="sym-1288069"></a>

## USceneComponent::GetCollisionResponseToComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1292 · prototype

```
ECollisionResponse USceneComponent::GetCollisionResponseToComponent(USceneComponent * OtherComponent) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322220)

Комментарий исходника

```
Compares the CollisionObjectType of each component against the Response of the other, to see what kind of response we should generate
```

<a id="sym-1288070"></a>

## USceneComponent::SetMobility

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1296 · prototype

```
void USceneComponent::SetMobility(EComponentMobility::Type NewMobility)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322221)

Комментарий исходника

```
Set how often this component is allowed to move during runtime. Causes a component re-register if the component is already registered
```

<a id="sym-1288071"></a>

## USceneComponent::GetAttachmentRoot

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1299 · prototype

```
USceneComponent * USceneComponent::GetAttachmentRoot() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322189)

Комментарий исходника

```
Walks up the attachment chain from this SceneComponent and returns the SceneComponent at the top. If AttachParent is NULL, returns this.
```

<a id="sym-1288072"></a>

## USceneComponent::GetAttachmentRootActor

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1302 · prototype

```
AActor * USceneComponent::GetAttachmentRootActor() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322190)

Комментарий исходника

```
Walks up the attachment chain from this SceneComponent and returns the top-level actor it's attached to.  Returns Owner if unattached.
```

<a id="sym-1288073"></a>

## USceneComponent::GetActorPositionForRenderer

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1305 · prototype

```
FVector USceneComponent::GetActorPositionForRenderer() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322191)

Комментарий исходника

```
Returns the ActorPosition for use by rendering. This comes from walking the attachment chain to the top-level actor.
```

<a id="sym-1288074"></a>

## USceneComponent::GetAttachParentActor

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1308 · prototype

```
AActor * USceneComponent::GetAttachParentActor() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322192)

Комментарий исходника

```
Gets the owner of the attach parent
```

<a id="sym-1288075"></a>

## USceneComponent::IsAttachedTo

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1311 · prototype

```
bool USceneComponent::IsAttachedTo(const USceneComponent * TestComp) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322193)

Комментарий исходника

```
Walks up the attachment chain to see if this component is attached to the supplied component. If TestComp == this, returns false.
```

<a id="sym-1288076"></a>

## USceneComponent::GetSocketWorldLocationAndRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1321 · prototype

```
void USceneComponent::GetSocketWorldLocationAndRotation(FName InSocketName,FVector & OutLocation,FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322213)

Комментарий исходника

```
Find the world-space location and rotation of the given named socket.
If the socket is not found, then it returns the component's location and rotation in world space.
@param InSocketName the name of the socket to find
@param OutLocation (out) set to the world space location of the socket
@param OutRotation (out) set to the world space rotation of the socket
@return whether or not the socket was found
```

<a id="sym-1288077"></a>

## USceneComponent::GetSocketWorldLocationAndRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1322 · prototype

```
void USceneComponent::GetSocketWorldLocationAndRotation(FName InSocketName,FVector & OutLocation,FQuat & OutRotation) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322214)

<a id="sym-1288078"></a>

## USceneComponent::CanAttachAsChild

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1328 · function

```
bool USceneComponent::CanAttachAsChild(const USceneComponent * ChildComponent,FName SocketName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1328–1328

```
1328 Возвращает true
```

<a id="sym-1288079"></a>

## USceneComponent::GetPlacementExtent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1331 · prototype

```
FBoxSphereBounds USceneComponent::GetPlacementExtent() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322246)

Комментарий исходника

```
Get the extent used when placing this component in the editor, used for 'pulling back' hit.
```

<a id="sym-1288080"></a>

## USceneComponent::NotifyIsRootComponentChanged

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1336 · function

```
void USceneComponent::NotifyIsRootComponentChanged(bool bIsRootComponent)
```

Передаёт управление IsRootComponentChanged.Broadcast с аргументами this, bIsRootComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1336–1336

```
1336 Вызывает IsRootComponentChanged.Broadcast(this, bIsRootComponent)
```

<a id="sym-1288081"></a>

## USceneComponent::OnChildAttached

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1343 · function

```
void USceneComponent::OnChildAttached(USceneComponent * ChildComponent)
```

AST · строки 1343–1343

```
1343 Пустое тело функции.
```

<a id="sym-1288082"></a>

## USceneComponent::OnChildDetached

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1349 · function

```
void USceneComponent::OnChildDetached(USceneComponent * ChildComponent)
```

AST · строки 1349–1349

```
1349 Пустое тело функции.
```

<a id="sym-1288083"></a>

## USceneComponent::UpdateNavigationData

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1352 · prototype

```
void USceneComponent::UpdateNavigationData()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322267)

Комментарий исходника

```
Called after changing transform, tries to update navigation octree for this component
```

<a id="sym-1288084"></a>

## USceneComponent::PostUpdateNavigationData

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1355 · prototype

```
void USceneComponent::PostUpdateNavigationData()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322268)

Комментарий исходника

```
Called after changing transform, tries to update navigation octree for owner
```

<a id="sym-1288085"></a>

## USceneComponent::AreDynamicDataChangesAllowed

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1363 · function

```
bool USceneComponent::AreDynamicDataChangesAllowed(bool bIgnoreStationary=true) const
```

AST · строки 1363–1366

```
1365 Возвращает (IsOwnerRunningUserConstructionScript()) || !(IsRegistered() && (Mobility == EComponentMobility::Static || (!bIgnoreStationary && Mobility == EComponentMobility::Stationary)))
```

<a id="sym-1288086"></a>

## USceneComponent::CanHaveStaticMobility

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1370 · function

```
const bool USceneComponent::CanHaveStaticMobility() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1370–1370

```
1370 Возвращает true
```

<a id="sym-1288087"></a>

## USceneComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1373 · function

```
void USceneComponent::PropagateLightingScenarioChange()
```

AST · строки 1373–1373

```
1373 Пустое тело функции.
```

<a id="sym-1288088"></a>

## USceneComponent::IsPrecomputedLightingValid

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1376 · function

```
bool USceneComponent::IsPrecomputedLightingValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1376–1379

```
1378 Возвращает false
```

<a id="sym-1288089"></a>

## USceneComponent::SetAttachParent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1393 · prototype

```
void USceneComponent::SetAttachParent(USceneComponent * NewAttachParent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322296)

Комментарий исходника

```
Sets the value of AttachParent without causing other side effects to this instance.
Other systems may leverage this to get notifications for when the value is changed.
```

<a id="sym-1288090"></a>

## USceneComponent::SetAttachSocketName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1399 · prototype

```
void USceneComponent::SetAttachSocketName(FName NewSocketName)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322297)

Комментарий исходника

```
Sets the value of AttachSocketName without causing other side effects to this instance.
Other systems may leverage this to get notifications for when the value is changed.
```

<a id="sym-1288091"></a>

## USceneComponent::ModifiedAttachChildren

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1405 · prototype

```
void USceneComponent::ModifiedAttachChildren()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322298)

Комментарий исходника

```
Called when AttachChildren is modified.
Other systems may leverage this to get notifications for when the value is changed.
```

<a id="sym-1288092"></a>

## USceneComponent::OnReceiveReplicatedState

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1414 · function

```
void USceneComponent::OnReceiveReplicatedState(const FVector X,const FQuat R,const FVector V,const FVector W)
```

Границы Ctags · строки 1414–1414

```
1414 Пустое тело функции.
```

<a id="sym-1288093"></a>

## USceneComponent::GetRelativeLocationPropertyName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1422 · function

```
const FName USceneComponent::GetRelativeLocationPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneComponent, RelativeLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1422–1425

```
1424 Возвращает GET_MEMBER_NAME_CHECKED(USceneComponent, RelativeLocation)
```

<a id="sym-1288094"></a>

## USceneComponent::GetRelativeLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1435 · function

```
FVector USceneComponent::GetRelativeLocation() const
```

AST · строки 1435–1438

```
1437 Возвращает RelativeLocation
```

<a id="sym-1288095"></a>

## USceneComponent::GetRelativeLocation_DirectMutable

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1450 · prototype

```
FVector & USceneComponent::GetRelativeLocation_DirectMutable()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322287)

Комментарий исходника

```
Gets a refence to RelativeLocation with the expectation that it will be modified.
Note, this may be an absolute location if this is a root component (not attached to anything) or
when IsUsingAbsoluteLocation returns true.

This exists so subclasses don't need to have direct access to the RelativeLocation property so it
can be made private later.

You should not use this method. The standard SetRelativeLocation variants should be used.
```

<a id="sym-1288096"></a>

## USceneComponent::SetRelativeLocation_Direct

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1457 · prototype

```
void USceneComponent::SetRelativeLocation_Direct(const FVector NewRelativeLocation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322288)

Комментарий исходника

```
Sets the value of RelativeLocation without causing other side effects to this instance.

You should not use this method. The standard SetRelativeLocation variants should be used.
```

<a id="sym-1288097"></a>

## USceneComponent::GetRelativeRotationPropertyName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1465 · function

```
const FName USceneComponent::GetRelativeRotationPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneComponent, RelativeRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1465–1468

```
1467 Возвращает GET_MEMBER_NAME_CHECKED(USceneComponent, RelativeRotation)
```

<a id="sym-1288098"></a>

## USceneComponent::GetRelativeRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1478 · function

```
FRotator USceneComponent::GetRelativeRotation() const
```

AST · строки 1478–1481

```
1480 Возвращает RelativeRotation
```

<a id="sym-1288099"></a>

## USceneComponent::GetRelativeRotation_DirectMutable

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1493 · prototype

```
FRotator & USceneComponent::GetRelativeRotation_DirectMutable()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322289)

Комментарий исходника

```
Gets a refence to RelativeRotation with the expectation that it will be modified.
Note, this may be an absolute rotation if this is a root component (not attached to anything) or
when GetAbsoluteRotation returns true.

This exists so subclasses don't need to have direct access to the RelativeRotation property so it
can be made private later.

You should not use this method. The standard SetRelativeRotation variants should be used.
```

<a id="sym-1288100"></a>

## USceneComponent::SetRelativeRotation_Direct

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1500 · prototype

```
void USceneComponent::SetRelativeRotation_Direct(const FRotator NewRelativeRotation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322290)

Комментарий исходника

```
Sets the value of RelativeRotation without causing other side effects to this instance.

You should not use this method. The standard SetRelativeRotation variants should be used.
```

<a id="sym-1288101"></a>

## USceneComponent::GetRelativeScale3DPropertyName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1508 · function

```
const FName USceneComponent::GetRelativeScale3DPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneComponent, RelativeScale3D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1508–1511

```
1510 Возвращает GET_MEMBER_NAME_CHECKED(USceneComponent, RelativeScale3D)
```

<a id="sym-1288102"></a>

## USceneComponent::GetRelativeScale3D

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1521 · function

```
FVector USceneComponent::GetRelativeScale3D() const
```

AST · строки 1521–1524

```
1523 Возвращает RelativeScale3D
```

<a id="sym-1288103"></a>

## USceneComponent::GetRelativeScale3D_DirectMutable

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1536 · prototype

```
FVector & USceneComponent::GetRelativeScale3D_DirectMutable()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322291)

Комментарий исходника

```
Gets a refence to RelativeRotation with the expectation that it will be modified.
Note, this may be an absolute scale if this is a root component (not attached to anything) or
when GetAbsoluteScale3D returns true.

This exists so subclasses don't need to have direct access to the RelativeScale3D property so it
can be made private later.

You should not use this method. The standard SetRelativeScale3D variants should be used.
```

<a id="sym-1288104"></a>

## USceneComponent::SetRelativeScale3D_Direct

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1543 · prototype

```
void USceneComponent::SetRelativeScale3D_Direct(const FVector NewRelativeScale3D)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322292)

Комментарий исходника

```
Sets the value of RelativeScale3D without causing other side effects to this instance.

You should not use this method. The standard SetRelativeScale3D variants should be used.
```

<a id="sym-1288105"></a>

## USceneComponent::SetRelativeTransform_Direct

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1550 · function

```
void USceneComponent::SetRelativeTransform_Direct(const FTransform & NewRelativeTransform)
```

AST · строки 1550–1555

```
1552 Вызывает SetRelativeLocation_Direct(NewRelativeTransform.GetLocation())
1553 Вызывает SetRelativeRotation_Direct(NewRelativeTransform.Rotator())
1554 Вызывает SetRelativeScale3D_Direct(NewRelativeTransform.GetScale3D())
```

<a id="sym-1288106"></a>

## USceneComponent::GetAbsoluteLocationPropertyName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1563 · function

```
const FName USceneComponent::GetAbsoluteLocationPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneComponent, bAbsoluteLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1563–1566

```
1565 Возвращает GET_MEMBER_NAME_CHECKED(USceneComponent, bAbsoluteLocation)
```

<a id="sym-1288107"></a>

## USceneComponent::IsUsingAbsoluteLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1574 · function

```
bool USceneComponent::IsUsingAbsoluteLocation() const
```

AST · строки 1574–1577

```
1576 Возвращает bAbsoluteLocation
```

<a id="sym-1288108"></a>

## USceneComponent::SetUsingAbsoluteLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1580 · prototype

```
void USceneComponent::SetUsingAbsoluteLocation(const bool bInAbsoluteLocation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322293)

Комментарий исходника

```
Sets the value of bAbsoluteLocation without causing other side effects to this instance.
```

<a id="sym-1288109"></a>

## USceneComponent::GetAbsoluteRotationPropertyName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1588 · function

```
const FName USceneComponent::GetAbsoluteRotationPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneComponent, bAbsoluteRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1588–1591

```
1590 Возвращает GET_MEMBER_NAME_CHECKED(USceneComponent, bAbsoluteRotation)
```

<a id="sym-1288110"></a>

## USceneComponent::IsUsingAbsoluteRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1599 · function

```
bool USceneComponent::IsUsingAbsoluteRotation() const
```

AST · строки 1599–1602

```
1601 Возвращает bAbsoluteRotation
```

<a id="sym-1288111"></a>

## USceneComponent::SetUsingAbsoluteRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1605 · prototype

```
void USceneComponent::SetUsingAbsoluteRotation(const bool bInAbsoluteRotation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322294)

Комментарий исходника

```
Sets the value of bAbsoluteRotation without causing other side effects to this instance.
```

<a id="sym-1288112"></a>

## USceneComponent::GetAbsoluteScalePropertyName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1612 · function

```
const FName USceneComponent::GetAbsoluteScalePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneComponent, bAbsoluteScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1612–1615

```
1614 Возвращает GET_MEMBER_NAME_CHECKED(USceneComponent, bAbsoluteScale)
```

<a id="sym-1288113"></a>

## USceneComponent::IsUsingAbsoluteScale

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1623 · function

```
bool USceneComponent::IsUsingAbsoluteScale() const
```

AST · строки 1623–1626

```
1625 Возвращает bAbsoluteScale
```

<a id="sym-1288114"></a>

## USceneComponent::SetUsingAbsoluteScale

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1629 · prototype

```
void USceneComponent::SetUsingAbsoluteScale(const bool bInAbsoluteRotation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322295)

Комментарий исходника

```
Sets the value of bAbsoluteScale without causing other side effects to this instance.
```

<a id="sym-1288115"></a>

## USceneComponent::GetVisiblePropertyName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1636 · function

```
const FName USceneComponent::GetVisiblePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneComponent, bVisible. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1636–1639

```
1638 Возвращает GET_MEMBER_NAME_CHECKED(USceneComponent, bVisible)
```

<a id="sym-1288116"></a>

## USceneComponent::GetVisibleFlag

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1649 · function

```
bool USceneComponent::GetVisibleFlag() const
```

AST · строки 1649–1652

```
1651 Возвращает bVisible
```

<a id="sym-1288117"></a>

## USceneComponent::SetVisibleFlag

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1659 · prototype

```
void USceneComponent::SetVisibleFlag(const bool bInVisible)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322286)

Комментарий исходника

```
Sets the value of bVisible without causing other side effects to this instance.

ToggleVisible and SetVisibility are preferred in most cases because they respect virtual behavior and side effects.
```

<a id="sym-1288118"></a>

## USceneComponent::GetMobility

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1666 · function

```
EComponentMobility::Type USceneComponent::GetMobility() const
```

AST · строки 1666–1669

```
1668 Возвращает Mobility
```

<a id="sym-1288119"></a>

## FDirectAttachChildrenAccessor::Get

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1679 · function

```
TArray<TObjectPtr<USceneComponent>> & FDirectAttachChildrenAccessor::Get(USceneComponent * Component)
```

Границы Ctags · строки 1679–1682

```
1681 Возвращает Component->AttachChildren
```

<a id="sym-1288120"></a>

## USceneComponent::GetAttachChildren

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1696 · function

```
const TArray<TObjectPtr<USceneComponent>> & USceneComponent::GetAttachChildren() const
```

Границы Ctags · строки 1696–1699

```
1698 Возвращает AttachChildren
```

<a id="sym-1288121"></a>

## USceneComponent::GetAttachParent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1701 · function

```
USceneComponent * USceneComponent::GetAttachParent() const
```

AST · строки 1701–1704

```
1703 Возвращает AttachParent
```

<a id="sym-1288122"></a>

## USceneComponent::GetAttachSocketName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1706 · function

```
FName USceneComponent::GetAttachSocketName() const
```

AST · строки 1706–1709

```
1708 Возвращает AttachSocketName
```

<a id="sym-1288123"></a>

## USceneComponent::ConditionalUpdateComponentToWorld

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1711 · function

```
void USceneComponent::ConditionalUpdateComponentToWorld()
```

AST · строки 1711–1717

```
1713 Если (!bComponentToWorldUpdated)
1715   Вызывает UpdateComponentToWorld()
```

<a id="sym-1288124"></a>

## USceneComponent::MoveComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1719 · function

```
bool USceneComponent::MoveComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * Hit,EMoveComponentFlags MoveFlags,ETeleportType Teleport)
```

Возвращает результат MoveComponentImpl с аргументами Delta, NewRotation, bSweep, Hit, MoveFlags, Teleport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1719–1722

```
1721 Возвращает MoveComponentImpl(Delta, NewRotation, bSweep, Hit, MoveFlags, Teleport)
```

<a id="sym-1288125"></a>

## USceneComponent::SetRelativeLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1724 · function

```
void USceneComponent::SetRelativeLocation(FVector NewLocation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1724–1727

```
1726 Вызывает SetRelativeLocationAndRotation(NewLocation, RelativeRotationCache.RotatorToQuat(GetRelativeRotation()), bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1288126"></a>

## USceneComponent::SetRelativeRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1729 · function

```
void USceneComponent::SetRelativeRotation(const FQuat & NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1729–1732

```
1731 Вызывает SetRelativeLocationAndRotation(GetRelativeLocation(), NewRotation, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1288127"></a>

## USceneComponent::AddRelativeLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1734 · function

```
void USceneComponent::AddRelativeLocation(FVector DeltaLocation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1734–1737

```
1736 Вызывает SetRelativeLocationAndRotation(GetRelativeLocation() + DeltaLocation, RelativeRotationCache.RotatorToQuat(GetRelativeRotation()), bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1288128"></a>

## USceneComponent::AddRelativeRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1739 · function

```
void USceneComponent::AddRelativeRotation(FRotator DeltaRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 1739–1742

```
1741 Вызывает SetRelativeRotation(GetRelativeRotation() + DeltaRotation, bSweep, OutSweepHitResult, Teleport)
```

<a id="sym-1288129"></a>

## FSceneComponentInstanceData::FSceneComponentInstanceData

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1755 · prototype

```
FSceneComponentInstanceData::FSceneComponentInstanceData()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322194)

<a id="sym-1288130"></a>

## FSceneComponentInstanceData::FSceneComponentInstanceData

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1756 · prototype

```
FSceneComponentInstanceData::FSceneComponentInstanceData(const USceneComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322195)

<a id="sym-1288131"></a>

## FSceneComponentInstanceData::~FSceneComponentInstanceData

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1758 · prototype

```
FSceneComponentInstanceData::~FSceneComponentInstanceData()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322196)

<a id="sym-1288132"></a>

## FSceneComponentInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1760 · prototype

```
bool FSceneComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322197)

<a id="sym-1288133"></a>

## FSceneComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1762 · prototype

```
void FSceneComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322198)

<a id="sym-1288134"></a>

## FSceneComponentInstanceData::FindAndReplaceInstances

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1763 · prototype

```
void FSceneComponentInstanceData::FindAndReplaceInstances(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322200)

<a id="sym-1288135"></a>

## FSceneComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1764 · prototype

```
void FSceneComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322199)

<a id="sym-1288136"></a>

## FScopedPreventAttachedComponentMove::FScopedPreventAttachedComponentMove

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1784 · prototype

```
FScopedPreventAttachedComponentMove::FScopedPreventAttachedComponentMove(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322261)

Комментарий исходника

```
Init scoped behavior for a given Component.
Note that null is perfectly acceptable here (does nothing) as a simple way to toggle behavior at runtime without weird conditional compilation.
```

<a id="sym-1288137"></a>

## FScopedPreventAttachedComponentMove::~FScopedPreventAttachedComponentMove

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1785 · prototype

```
FScopedPreventAttachedComponentMove::~FScopedPreventAttachedComponentMove()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322262)

<a id="sym-1288138"></a>

## FScopedPreventAttachedComponentMove::operator new

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1797 · prototype

```
void * FScopedPreventAttachedComponentMove::operator new(size_t)
```

Явное объявление · строки 1797–1797

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1288139"></a>

## FScopedPreventAttachedComponentMove::operator new[] 

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1798 · prototype

```
void * FScopedPreventAttachedComponentMove::operator new[] (size_t)
```

Явное объявление · строки 1798–1798

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1288140"></a>

## FScopedPreventAttachedComponentMove::operator delete

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1799 · prototype

```
void FScopedPreventAttachedComponentMove::operator delete(void *)
```

Явное объявление · строки 1799–1799

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1288141"></a>

## FScopedPreventAttachedComponentMove::operator delete[] 

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1800 · prototype

```
void FScopedPreventAttachedComponentMove::operator delete[] (void *)
```

Явное объявление · строки 1800–1800

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1288142"></a>

## USceneComponent::GetCurrentScopedMovement

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1803 · function

```
FScopedMovementUpdate * USceneComponent::GetCurrentScopedMovement() const
```

AST · строки 1803–1810

```
1805 Если (ScopedMovementStack.Num() > 0)
1807   Возвращает ScopedMovementStack.Last()
1809 Возвращает nullptr
```

<a id="sym-1288143"></a>

## USceneComponent::IsDeferringMovementUpdates

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1812 · function

```
bool USceneComponent::IsDeferringMovementUpdates() const
```

AST · строки 1812–1820

```
1814 Если (ScopedMovementStack.Num() > 0)
1816   Вызывает checkSlow(IsDeferringMovementUpdates(*ScopedMovementStack.Last()))
1817   Возвращает true
1819 Возвращает false
```

<a id="sym-1288144"></a>

## USceneComponent::HasGroupedMovementUpdates

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1822 · function

```
bool USceneComponent::HasGroupedMovementUpdates() const
```

AST · строки 1822–1830

```
1824 Если (ScopedMovementStack.Num() > 0)
1826   Вызывает checkSlow(HasGroupedMovementUpdate(*ScopedMovementStack.Last()))
1827   Возвращает true
1829 Возвращает false
```

<a id="sym-1288145"></a>

## USceneComponent::GetShouldUpdatePhysicsVolume

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 1832 · function

```
bool USceneComponent::GetShouldUpdatePhysicsVolume() const
```

AST · строки 1832–1835

```
1834 Возвращает bShouldUpdatePhysicsVolume
```

<a id="sym-1288146"></a>

## UShapeComponent::PrepareSharedBodySetup

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 78 · function

```
bool UShapeComponent::PrepareSharedBodySetup()
```

AST · строки 78–88

```
80 Объявляет — bool bSuccess = bUseArchetypeBodySetup;
81 Если (bUseArchetypeBodySetup && ShapeBodySetup == nullptr)
83   Записывает в ShapeBodySetup значение CastChecked<ComponentType>(GetArchetype())->GetBodySetup()
84   Записывает в bSuccess значение ShapeBodySetup != nullptr
87 Возвращает bSuccess
```

<a id="sym-1288147"></a>

## UShapeComponent::AddShapeToGeomArray

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 90 · prototype

```
void UShapeComponent::AddShapeToGeomArray()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1323.md#sym-1322319) · [вариант 2](symbols-1323.md#sym-1322320) · [вариант 3](symbols-1323.md#sym-1322321)

<a id="sym-1288148"></a>

## UShapeComponent::SetShapeToNewGeom

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 91 · prototype

```
void UShapeComponent::SetShapeToNewGeom(const FPhysicsShapeHandle & Shape)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1323.md#sym-1322322) · [вариант 2](symbols-1323.md#sym-1322323) · [вариант 3](symbols-1323.md#sym-1322324)

<a id="sym-1288149"></a>

## UShapeComponent::CreateShapeBodySetupIfNeeded

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 92 · prototype

```
void UShapeComponent::CreateShapeBodySetupIfNeeded()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322325)

<a id="sym-1288150"></a>

## UShapeComponent::SetLineThickness

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 97 · prototype

```
void UShapeComponent::SetLineThickness(float Thickness)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322305)

Комментарий исходника

```
Set the LineThickness
```

<a id="sym-1288151"></a>

## UShapeComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 100 · prototype

```
FPrimitiveSceneProxy * UShapeComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322306)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1288152"></a>

## UShapeComponent::GetBodySetup

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 101 · prototype

```
class:UBodySetup * UShapeComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322309)

<a id="sym-1288153"></a>

## UShapeComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 102 · prototype

```
bool UShapeComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322313)

<a id="sym-1288154"></a>

## UShapeComponent::GetNavigationData

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 103 · prototype

```
void UShapeComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322314)

<a id="sym-1288155"></a>

## UShapeComponent::IsNavigationRelevant

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 107 · prototype

```
bool UShapeComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322315)

Комментарий исходника

```
~ Begin INavRelevantInterface Interface
```

<a id="sym-1288156"></a>

## UShapeComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 111 · prototype

```
FBoxSphereBounds UShapeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322307)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1288157"></a>

## UShapeComponent::ShouldCollideWhenPlacing

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 112 · function

```
bool UShapeComponent::ShouldCollideWhenPlacing() const
```

AST · строки 112–115

```
114 Возвращает bShouldCollideWhenPlacing || IsCollisionEnabled()
```

<a id="sym-1288158"></a>

## UShapeComponent::Serialize

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 119 · prototype

```
void UShapeComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322310)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1288159"></a>

## UShapeComponent::GetIgnoreBoundsForEditorFocus

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 120 · function

```
bool UShapeComponent::GetIgnoreBoundsForEditorFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–120

```
120 Возвращает true
```

<a id="sym-1288160"></a>

## UShapeComponent::DeclareConstructClasses

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 122 · prototype

```
void UShapeComponent::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322311)

<a id="sym-1288161"></a>

## UShapeComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 126 · prototype

```
void UShapeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322312)

<a id="sym-1288162"></a>

## UShapeComponent::UpdateBodySetup

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 131 · prototype

```
void UShapeComponent::UpdateBodySetup()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322308)

Комментарий исходника

```
Update the body setup parameters based on shape information
```

<a id="sym-1288163"></a>

## UShapeComponent::GetDesiredAreaClass

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 133 · prototype

```
TSubclassOf<class UNavAreaBase> UShapeComponent::GetDesiredAreaClass() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322316)

<a id="sym-1288164"></a>

## UShapeComponent::SetAreaClassOverride

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 134 · prototype

```
void UShapeComponent::SetAreaClassOverride(TSubclassOf<class UNavAreaBase> InAreaClassOverride)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322317)

<a id="sym-1288165"></a>

## UShapeComponent::SetUseSystemDefaultObstacleAreaClass

Source/Runtime/Engine/Classes/Components/ShapeComponent.h, строка 135 · prototype

```
void UShapeComponent::SetUseSystemDefaultObstacleAreaClass()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322318)

<a id="sym-1288166"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 60 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnSkelMeshPhysicsCreatedMultiCast)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSkelMeshPhysicsCreatedMultiCast). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1288167"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 63 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnAnimInitialized)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAnimInitialized). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1288168"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 65 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnSkelMeshTeleportedMultiCast)
```

Явное объявление · строки 65–65

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSkelMeshTeleportedMultiCast). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1288169"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 69 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnBoneTransformsFinalized)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBoneTransformsFinalized). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1288170"></a>

## DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 71 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnLODRequiredBonesUpdateMulticast,USkeletalMeshComponent *,int32,const TArray<FBoneIndexType> &)
```

[Одноимённые определения макроса](macros.md#macro-378)

<a id="sym-1288171"></a>

## FAnimationEvaluationContext::FAnimationEvaluationContext

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 130 · function

```
FAnimationEvaluationContext::FAnimationEvaluationContext()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает Clear()
```

<a id="sym-1288172"></a>

## FAnimationEvaluationContext::Copy

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 135 · function

```
void FAnimationEvaluationContext::Copy(const FAnimationEvaluationContext & Other)
```

AST · строки 135–160

```
137 Записывает в AnimInstance значение Other.AnimInstance
138 Записывает в PostProcessAnimInstance значение Other.PostProcessAnimInstance
139 Записывает в SkeletalMesh значение Other.SkeletalMesh
140 Вызывает ComponentSpaceTransforms.Reset()
141 Вызывает ComponentSpaceTransforms.Append(Other.ComponentSpaceTransforms)
142 Вызывает BoneSpaceTransforms.Reset()
143 Вызывает BoneSpaceTransforms.Append(Other.BoneSpaceTransforms)
144 Вызывает CachedComponentSpaceTransforms.Reset()
145 Вызывает CachedComponentSpaceTransforms.Append(Other.CachedComponentSpaceTransforms)
146 Вызывает CachedBoneSpaceTransforms.Reset()
147 Вызывает CachedBoneSpaceTransforms.Append(Other.CachedBoneSpaceTransforms)
148 Записывает в RootBoneTranslation значение Other.RootBoneTranslation
149 Вызывает Curve.CopyFrom(Other.Curve)
150 Вызывает CachedCurve.CopyFrom(Other.CachedCurve)
151 Записывает в bDoInterpolation значение Other.bDoInterpolation
152 Записывает в bDoEvaluation значение Other.bDoEvaluation
153 Записывает в bDuplicateToCacheBones значение Other.bDuplicateToCacheBones
154 Записывает в bDuplicateToCacheCurve значение Other.bDuplicateToCacheCurve
155 Записывает в bDuplicateToCachedAttributes значение Other.bDuplicateToCachedAttributes
156 Записывает в bForceRefPose значение Other.bForceRefPose
158 Вызывает CustomAttributes.CopyFrom(Other.CustomAttributes)
159 Вызывает CachedCustomAttributes.CopyFrom(Other.CachedCustomAttributes)
```

<a id="sym-1288173"></a>

## FAnimationEvaluationContext::Clear

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 162 · function

```
void FAnimationEvaluationContext::Clear()
```

AST · строки 162–167

```
164 Записывает в AnimInstance значение nullptr
165 Записывает в PostProcessAnimInstance значение nullptr
166 Записывает в SkeletalMesh значение nullptr
```

<a id="sym-1288174"></a>

## FSkeletalMeshComponentEndPhysicsTickFunction::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 221 · prototype

```
FSkeletalMeshComponentEndPhysicsTickFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1288175"></a>

## FSkeletalMeshComponentEndPhysicsTickFunction::ExecuteTick

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 232 · prototype

```
void FSkeletalMeshComponentEndPhysicsTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350914)

Комментарий исходника

```
Abstract function to execute the tick.
@param DeltaTime - frame time to advance, in seconds.
@param TickType - kind of tick for this frame.
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created.
@param MyCompletionGraphEvent - completion event for this task. Useful for holding the completetion of this task until certain child tasks are complete.
```

<a id="sym-1288176"></a>

## FSkeletalMeshComponentEndPhysicsTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 234 · prototype

```
FString FSkeletalMeshComponentEndPhysicsTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350916)

Комментарий исходника

```
Abstract function to describe this tick. Used to print messages about illegal cycles in the dependency graph.
```

<a id="sym-1288177"></a>

## FSkeletalMeshComponentEndPhysicsTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 236 · prototype

```
FName FSkeletalMeshComponentEndPhysicsTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350917)

Комментарий исходника

```
Function used to describe this tick for active tick reporting. *
```

<a id="sym-1288178"></a>

## FSkeletalMeshComponentClothTickFunction::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 255 · prototype

```
FSkeletalMeshComponentClothTickFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1288179"></a>

## FSkeletalMeshComponentClothTickFunction::ExecuteTick

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 266 · prototype

```
void FSkeletalMeshComponentClothTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350907)

Комментарий исходника

```
Abstract function to execute the tick.
@param DeltaTime - frame time to advance, in seconds.
@param TickType - kind of tick for this frame.
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created.
@param MyCompletionGraphEvent - completion event for this task. Useful for holding the completetion of this task until certain child tasks are complete.
```

<a id="sym-1288180"></a>

## FSkeletalMeshComponentClothTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 268 · prototype

```
FString FSkeletalMeshComponentClothTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350909)

Комментарий исходника

```
Abstract function to describe this tick. Used to print messages about illegal cycles in the dependency graph.
```

<a id="sym-1288181"></a>

## FSkeletalMeshComponentClothTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 270 · prototype

```
FName FSkeletalMeshComponentClothTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350910)

Комментарий исходника

```
Function used to describe this tick for active tick reporting. *
```

<a id="sym-1288182"></a>

## FSkeletalMeshComponentClothEndTickFunction::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 288 · prototype

```
FSkeletalMeshComponentClothEndTickFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1288183"></a>

## FSkeletalMeshComponentClothEndTickFunction::ExecuteTick

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 292 · prototype

```
void FSkeletalMeshComponentClothEndTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350911)

<a id="sym-1288184"></a>

## FSkeletalMeshComponentClothEndTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 293 · prototype

```
FString FSkeletalMeshComponentClothEndTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350912)

<a id="sym-1288185"></a>

## FSkeletalMeshComponentClothEndTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 294 · prototype

```
FName FSkeletalMeshComponentClothEndTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350913)

<a id="sym-1288186"></a>

## FClosestPointOnPhysicsAsset::FClosestPointOnPhysicsAsset

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 320 · function

```
FClosestPointOnPhysicsAsset::FClosestPointOnPhysicsAsset()
```

AST · строки 320–326

```
321 Инициализирует — : ClosestWorldPosition(FVector::ZeroVector) , Normal(FVector::ZeroVector) , BoneName(NAME_None) , Distance(-1.f)
325 Пустое тело функции.
```

<a id="sym-1288187"></a>

## USkeletalMeshComponent::SetSkeletalMeshAsset

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 369 · function

```
void USkeletalMeshComponent::SetSkeletalMeshAsset(USkeletalMesh * NewMesh)
```

Передаёт управление SetSkeletalMesh с аргументами NewMesh, false. Сам вызов записан как отдельная инструкция.

AST · строки 369–369

```
369 Вызывает SetSkeletalMesh(NewMesh, false)
```

<a id="sym-1288188"></a>

## USkeletalMeshComponent::GetSkeletalMeshAsset

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 375 · prototype

```
USkeletalMesh * USkeletalMeshComponent::GetSkeletalMeshAsset() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322356)

Комментарий исходника

```
Get the SkeletalMesh rendered for this mesh.
```

<a id="sym-1288189"></a>

## USkeletalMeshComponent::RefreshSkeletalMeshAsset

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 378 · prototype

```
void USkeletalMeshComponent::RefreshSkeletalMeshAsset()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322357)

Комментарий исходника

```
Sets the SkeletalMeshAsset to the current SkeletalMesh.
```

<a id="sym-1288190"></a>

## USkeletalMeshComponent::GetSharedRequiredBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 381 · prototype

```
TSharedPtr<struct FBoneContainer> USkeletalMeshComponent::GetSharedRequiredBones()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322358)

Комментарий исходника

```
Gets the shared bone container used between all owned anim instances. Creates it on the first call.
```

<a id="sym-1288191"></a>

## USkeletalMeshComponent::GetPostProcessAnimBPClassToBeUsed

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 417 · prototype

```
TSubclassOf<UAnimInstance> USkeletalMeshComponent::GetPostProcessAnimBPClassToBeUsed() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322561)

Комментарий исходника

```
Get the post-processing AnimBP to be used for this skeletal mesh component.
In case an override post-processing AnimBP is set, it will always return the AnimBP class of that.
Otherwise the one set in skeletal mesh asset will be returned.
```

<a id="sym-1288192"></a>

## USkeletalMeshComponent::SetOverridePostProcessAnimBP

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 433 · prototype

```
void USkeletalMeshComponent::SetOverridePostProcessAnimBP(TSubclassOf<UAnimInstance> InPostProcessAnimBlueprint,bool ReinitAnimInstances=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322560)

Комментарий исходника

```
Set the post-processing AnimBP to be used for this skeletal mesh component.
In case an override post-processing AnimBP is set, the one set in skeletal mesh asset will be ignored and not used.
@param ReinitAnimInstances Can be false when called e.g. from the construction script in a Blueprint. True when this is called while
						  the game is running and the anim instances need to be re-initialized.
```

<a id="sym-1288193"></a>

## USkeletalMeshComponent::ToggleDisablePostProcessBlueprint

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 437 · prototype

```
void USkeletalMeshComponent::ToggleDisablePostProcessBlueprint()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322468)

Комментарий исходника

```
Toggles whether the post process blueprint will run for this component
```

<a id="sym-1288194"></a>

## USkeletalMeshComponent::GetDisablePostProcessBlueprint

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 441 · prototype

```
bool USkeletalMeshComponent::GetDisablePostProcessBlueprint() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322469)

Комментарий исходника

```
Gets whether the post process blueprint is currently disabled for this component
```

<a id="sym-1288195"></a>

## USkeletalMeshComponent::SetDisablePostProcessBlueprint

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 447 · prototype

```
void USkeletalMeshComponent::SetDisablePostProcessBlueprint(bool bInDisablePostProcess)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322470)

Комментарий исходника

```
Sets whether the post process blueprint is currently running for this component.
 If it is not currently running, and is set to run, the instance will be reinitialized
```

<a id="sym-1288196"></a>

## USkeletalMeshComponent::GetBoneSpaceTransforms

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 455 · prototype

```
TArray<FTransform> USkeletalMeshComponent::GetBoneSpaceTransforms()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322609)

Комментарий исходника

```
Blocks on the evaluation task (if necessary) and then returns a copy of the bone space
transforms. A copy is returned because the original array can/will be modified during the
evaluation, which can be running in a parallel task.
```

<a id="sym-1288197"></a>

## USkeletalMeshComponent::GetBoneSpaceTransformsView

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 459 · prototype

```
TArrayView<const FTransform> USkeletalMeshComponent::GetBoneSpaceTransformsView()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322610)

Комментарий исходника

```
Blocks on the evaluation task (if necessary) and then returns bone space transforms as an
array view.
```

<a id="sym-1288198"></a>

## USkeletalMeshComponent::GetCachedComponentSpaceTransforms

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 474 · prototype

```
const TArray<FTransform> & USkeletalMeshComponent::GetCachedComponentSpaceTransforms() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322591)

Комментарий исходника

```
Access cached component space transforms
```

<a id="sym-1288199"></a>

## USkeletalMeshComponent::GetFloatAttribute_Ref

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 517 · prototype

```
bool USkeletalMeshComponent::GetFloatAttribute_Ref(const FName & BoneName,const FName & AttributeName,float & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322592)

Комментарий исходника

```
Get float type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param OutValue (reference) Retrieved attribute value if found
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288200"></a>

## USkeletalMeshComponent::GetVectorAttribute_Ref

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 529 · prototype

```
bool USkeletalMeshComponent::GetVectorAttribute_Ref(const FName & BoneName,const FName & AttributeName,FVector & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322593)

Комментарий исходника

```
Get vector type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param OutValue (reference) Retrieved attribute value if found
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288201"></a>

## USkeletalMeshComponent::GetQuaternionAttribute_Ref

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 541 · prototype

```
bool USkeletalMeshComponent::GetQuaternionAttribute_Ref(const FName & BoneName,const FName & AttributeName,FQuat & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322594)

Комментарий исходника

```
Get quaternion type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param OutValue (reference) Retrieved attribute value if found
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288202"></a>

## USkeletalMeshComponent::GetTransformAttribute_Ref

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 553 · prototype

```
bool USkeletalMeshComponent::GetTransformAttribute_Ref(const FName & BoneName,const FName & AttributeName,FTransform & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322595)

Комментарий исходника

```
Get FTransform type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param OutValue (reference) Retrieved attribute value if found
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288203"></a>

## USkeletalMeshComponent::GetIntegerAttribute_Ref

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 565 · prototype

```
bool USkeletalMeshComponent::GetIntegerAttribute_Ref(const FName & BoneName,const FName & AttributeName,int32 & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322596)

Комментарий исходника

```
Get integer type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param OutValue (reference) Retrieved attribute value if found
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288204"></a>

## USkeletalMeshComponent::GetStringAttribute_Ref

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 577 · prototype

```
bool USkeletalMeshComponent::GetStringAttribute_Ref(const FName & BoneName,const FName & AttributeName,FString & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322597)

Комментарий исходника

```
Get string type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param OutValue (reference) Retrieved attribute value if found
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288205"></a>

## USkeletalMeshComponent::GetFloatAttribute

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 590 · prototype

```
bool USkeletalMeshComponent::GetFloatAttribute(const FName & BoneName,const FName & AttributeName,float DefaultValue,float & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322598)

Комментарий исходника

```
Get float type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param DefaultValue In case the attribute could not be found
@param OutValue Retrieved attribute value if found, otherwise is set to DefaultValue
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288206"></a>

## USkeletalMeshComponent::GetVectorAttribute

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 603 · prototype

```
bool USkeletalMeshComponent::GetVectorAttribute(const FName & BoneName,const FName & AttributeName,FVector DefaultValue,FVector & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322599)

Комментарий исходника

```
Get vector type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param DefaultValue In case the attribute could not be found
@param OutValue Retrieved attribute value if found, otherwise is set to DefaultValue
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288207"></a>

## USkeletalMeshComponent::GetQuaternionAttribute

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 616 · prototype

```
bool USkeletalMeshComponent::GetQuaternionAttribute(const FName & BoneName,const FName & AttributeName,FQuat DefaultValue,FQuat & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322600)

Комментарий исходника

```
Get quaternion type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param DefaultValue In case the attribute could not be found
@param OutValue Retrieved attribute value if found, otherwise is set to DefaultValue
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288208"></a>

## USkeletalMeshComponent::GetTransformAttribute

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 628 · prototype

```
bool USkeletalMeshComponent::GetTransformAttribute(const FName & BoneName,const FName & AttributeName,FTransform DefaultValue,FTransform & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322601)

Комментарий исходника

```
Get FTransform type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param OutValue (reference) Retrieved attribute value if found, otherwise is set to DefaultValue
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288209"></a>

## USkeletalMeshComponent::GetIntegerAttribute

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 641 · prototype

```
bool USkeletalMeshComponent::GetIntegerAttribute(const FName & BoneName,const FName & AttributeName,int32 DefaultValue,int32 & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322602)

Комментарий исходника

```
Get integer type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param DefaultValue In case the attribute could not be found
@param OutValue Retrieved attribute value if found, otherwise is set to DefaultValue
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288210"></a>

## USkeletalMeshComponent::GetStringAttribute

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 654 · prototype

```
bool USkeletalMeshComponent::GetStringAttribute(const FName & BoneName,const FName & AttributeName,FString DefaultValue,FString & OutValue,ECustomBoneAttributeLookup LookupType=ECustomBoneAttributeLookup::BoneOnly)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322603)

Комментарий исходника

```
Get string type attribute value.

@param BoneName Name of the bone to retrieve try and retrieve the attribute from
@param AttributeName Name of the attribute to retrieve
@param DefaultValue In case the attribute could not be found
@param OutValue Retrieved attribute value if found, otherwise is set to DefaultValue
@param LookupType Determines how the attribute is retrieved from the specified BoneName (see ECustomBoneAttributeLookup)
@return Whether or not the atttribute was successfully retrieved
```

<a id="sym-1288211"></a>

## USkeletalMeshComponent::GetCurveValue

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 664 · prototype

```
bool USkeletalMeshComponent::GetCurveValue(FName CurveName,float DefaultValue,float & Value) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322605)

Комментарий исходника

```
Get curve value
@param CurveName Name of the curve to retrieve
@param DefaultValue In case the curve could not be found
@param Value Retrieved curve value if found, otherwise is set to DefaultValue
@return Whether the curve was successfully retrieved
```

<a id="sym-1288212"></a>

## USkeletalMeshComponent::GetAnimCurves

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 667 · prototype

```
const FBlendedHeapCurve & USkeletalMeshComponent::GetAnimCurves() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322606)

Комментарий исходника

```
Get the current set of curve values
```

<a id="sym-1288213"></a>

## USkeletalMeshComponent::FindAttributeChecked

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 672 · prototype

```
bool USkeletalMeshComponent::FindAttributeChecked(const FName & BoneName,const FName & AttributeName,DataType DefaultValue,DataType & OutValue,ECustomBoneAttributeLookup LookupType)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322604)

Комментарий исходника

```
Templated version to try and retrieve a typed bone attribute's value
```

<a id="sym-1288214"></a>

## USkeletalMeshComponent::GetAnimationModePropertyNameChecked

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 697 · prototype

```
const FName & USkeletalMeshComponent::GetAnimationModePropertyNameChecked()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322607)

Комментарий исходника

```
helper function to get the member name and verify it exists, without making it public
```

<a id="sym-1288215"></a>

## USkeletalMeshComponent::GetSkeletalMeshAssetPropertyNameChecked

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 701 · prototype

```
FName USkeletalMeshComponent::GetSkeletalMeshAssetPropertyNameChecked()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322608)

<a id="sym-1288216"></a>

## USkeletalMeshComponent::CreateBodySetup

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1002 · prototype

```
void USkeletalMeshComponent::CreateBodySetup()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350921)

<a id="sym-1288217"></a>

## USkeletalMeshComponent::SendRenderDebugPhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1005 · prototype

```
void USkeletalMeshComponent::SendRenderDebugPhysics(FPrimitiveSceneProxy * OverrideSceneProxy=nullptr)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351015)

<a id="sym-1288218"></a>

## USkeletalMeshComponent::FPendingRadialForces::FPendingRadialForces

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1061 · function

```
USkeletalMeshComponent::FPendingRadialForces::FPendingRadialForces(FVector InOrigin,float InRadius,float InStrength,ERadialImpulseFalloff InFalloff,bool InIgnoreMass,EType InType)
```

AST · строки 1061–1070

```
1062 Инициализирует — : Origin(InOrigin) , Radius(InRadius) , Strength(InStrength) , Falloff(InFalloff) , bIgnoreMass(InIgnoreMass) , Type(InType) , FrameNum(GFrameNumber)
1069 Пустое тело функции.
```

<a id="sym-1288219"></a>

## USkeletalMeshComponent::GetPendingRadialForces

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1073 · function

```
const TArray<FPendingRadialForces> & USkeletalMeshComponent::GetPendingRadialForces() const
```

Границы Ctags · строки 1073–1076

```
1075 Возвращает PendingRadialForces
```

<a id="sym-1288220"></a>

## USkeletalMeshComponent::K2_SetAnimInstanceClass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1081 · prototype

```
void USkeletalMeshComponent::K2_SetAnimInstanceClass(class UClass * NewClass)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322471)

<a id="sym-1288221"></a>

## USkeletalMeshComponent::SetAnimClass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1085 · prototype

```
void USkeletalMeshComponent::SetAnimClass(class UClass * NewClass)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322472)

Комментарий исходника

```
Set the anim instance class. Clears and re-initializes the anim instance with the new class and sets animation mode to 'AnimationBlueprint'
```

<a id="sym-1288222"></a>

## USkeletalMeshComponent::GetAnimClass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1089 · prototype

```
class:UClass * USkeletalMeshComponent::GetAnimClass()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322473)

Комментарий исходника

```
Get the anim instance class via getter callable by sequencer.
```

<a id="sym-1288223"></a>

## USkeletalMeshComponent::SetAnimInstanceClass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1096 · prototype

```
void USkeletalMeshComponent::SetAnimInstanceClass(class UClass * NewClass)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322474)

Комментарий исходника

```
Set the anim instance class. Clears and re-initializes the anim instance with the new class and sets animation mode to 'AnimationBlueprint'
This function will fail with a warning if it is called while the current anim instance is evaluating (e.g. from an anim notify).
```

<a id="sym-1288224"></a>

## USkeletalMeshComponent::SetEnableAnimation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1103 · prototype

```
void USkeletalMeshComponent::SetEnableAnimation(bool bNewEnableAnimation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322475)

Комментарий исходника

```
Whether the built-in animation of this component should run when the component ticks. See USkeletalMeshComponent::bEnableAnimation for more details.
Note that this call defers setting the flag to the end of the frame as the flag cannot change during world ticking (as other tasks may be in flight)
```

<a id="sym-1288225"></a>

## USkeletalMeshComponent::GetAnimInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1111 · prototype

```
class:UAnimInstance * USkeletalMeshComponent::GetAnimInstance() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322477)

Комментарий исходника

```
Returns the animation instance that is driving the class (if available). This is typically an instance of
the class set as AnimBlueprintGeneratedClass (generated by an animation blueprint)
Since this instance is transient, it is not safe to be used during construction script
```

<a id="sym-1288226"></a>

## USkeletalMeshComponent::SetAnimInstanceClass_Internal

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1115 · prototype

```
void USkeletalMeshComponent::SetAnimInstanceClass_Internal(const TSubclassOf<UAnimInstance> & InAnimClass)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322478)

Комментарий исходника

```
Setter function for anim instance class
```

<a id="sym-1288227"></a>

## USkeletalMeshComponent::GetPostProcessInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1124 · prototype

```
UAnimInstance * USkeletalMeshComponent::GetPostProcessInstance() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322479)

Комментарий исходника

```
Returns the active post process instance is one is available. This is set on the mesh that this
component is using, and is evaluated immediately after the main instance.
```

<a id="sym-1288228"></a>

## USkeletalMeshComponent::GetLinkedAnimInstances

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1128 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<UAnimInstance * > & USkeletalMeshComponent::GetLinkedAnimInstances() const
```

Границы Ctags · строки 1128–1128

```
1128 Возвращает LinkedInstances
```

<a id="sym-1288229"></a>

## USkeletalMeshComponent::AllowQueuedAnimEventsNextDispatch

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1135 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USkeletalMeshComponent::AllowQueuedAnimEventsNextDispatch()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322482)

Комментарий исходника

```
If true, next time that ConditionallyDispatchQueuedAnimEvents() is called it will trigger any 
queued anim notifies available. Only to be used when not performing a regular anim instance update.
```

<a id="sym-1288230"></a>

## USkeletalMeshComponent::GetLinkedAnimInstances

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1139 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<TObjectPtr<UAnimInstance>> & USkeletalMeshComponent::GetLinkedAnimInstances()
```

Границы Ctags · строки 1139–1139

```
1139 Возвращает LinkedInstances
```

<a id="sym-1288231"></a>

## USkeletalMeshComponent::ResetLinkedAnimInstances

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1143 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USkeletalMeshComponent::ResetLinkedAnimInstances()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322480)

Комментарий исходника

```
Clear the linked anim instances and mark them pending kill
```

<a id="sym-1288232"></a>

## USkeletalMeshComponent::ResetToRefPose

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1146 · prototype

```
void USkeletalMeshComponent::ResetToRefPose()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322481)

Комментарий исходника

```
Internal helper - copies the mesh's reference pose to the local space transforms and regenerates component space transforms accordingly
```

<a id="sym-1288233"></a>

## USkeletalMeshComponent::GetSubInstanceByName

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1150 · function

```
UAnimInstance * USkeletalMeshComponent::GetSubInstanceByName(FName InTag) const
```

Возвращает результат GetLinkedAnimGraphInstanceByTag с аргументами InTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1150–1150

```
1150 Возвращает GetLinkedAnimGraphInstanceByTag(InTag)
```

<a id="sym-1288234"></a>

## USkeletalMeshComponent::GetSubInstanceByTag

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1153 · function

```
UAnimInstance * USkeletalMeshComponent::GetSubInstanceByTag(FName InTag) const
```

Возвращает результат GetLinkedAnimGraphInstanceByTag с аргументами InTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1153–1153

```
1153 Возвращает GetLinkedAnimGraphInstanceByTag(InTag)
```

<a id="sym-1288235"></a>

## USkeletalMeshComponent::GetLinkedAnimGraphInstanceByTag

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1160 · prototype

```
UAnimInstance * USkeletalMeshComponent::GetLinkedAnimGraphInstanceByTag(FName InTag) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322483)

Комментарий исходника

```
Returns the a tagged linked instance node. If no linked instances are found or none are tagged with the
supplied name, this will return NULL.
```

<a id="sym-1288236"></a>

## USkeletalMeshComponent::GetSubInstancesByTag

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1163 · function

```
void USkeletalMeshComponent::GetSubInstancesByTag(FName InTag,TArray<UAnimInstance * > & OutSubInstances) const
```

AST с фрагментами · строки 1163–1168

```
1165 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GetLinkedAnimGraphInstancesByTag(InTag, OutSubInstances);
1167 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1288237"></a>

## USkeletalMeshComponent::GetLinkedAnimGraphInstancesByTag

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1175 · prototype

```
void USkeletalMeshComponent::GetLinkedAnimGraphInstancesByTag(FName InTag,TArray<UAnimInstance * > & OutLinkedInstances) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322484)

Комментарий исходника

```
Returns all tagged linked instance nodes that match the tag.
```

<a id="sym-1288238"></a>

## USkeletalMeshComponent::SetSubInstanceClassByTag

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1178 · function

```
void USkeletalMeshComponent::SetSubInstanceClassByTag(FName InTag,TSubclassOf<UAnimInstance> InClass)
```

Передаёт управление LinkAnimGraphByTag с аргументами InTag, InClass. Сам вызов записан как отдельная инструкция.

AST · строки 1178–1178

```
1178 Вызывает LinkAnimGraphByTag(InTag, InClass)
```

<a id="sym-1288239"></a>

## USkeletalMeshComponent::LinkAnimGraphByTag

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1182 · prototype

```
void USkeletalMeshComponent::LinkAnimGraphByTag(FName InTag,TSubclassOf<UAnimInstance> InClass)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322485)

Комментарий исходника

```
Runs through all nodes, attempting to find linked instance by name/tag, then sets the class of each node if the tag matches
```

<a id="sym-1288240"></a>

## USkeletalMeshComponent::SetLayerOverlay

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1185 · function

```
void USkeletalMeshComponent::SetLayerOverlay(TSubclassOf<UAnimInstance> InClass)
```

Передаёт управление LinkAnimClassLayers с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 1185–1185

```
1185 Вызывает LinkAnimClassLayers(InClass)
```

<a id="sym-1288241"></a>

## USkeletalMeshComponent::LinkAnimClassLayers

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1194 · prototype

```
void USkeletalMeshComponent::LinkAnimClassLayers(TSubclassOf<UAnimInstance> InClass)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322486)

Комментарий исходника

```
Runs through all layer nodes, attempting to find layer nodes that are implemented by the specified class, then sets up a linked instance of the class for each.
Allocates one linked instance to run each of the groups specified in the class, so state is shared. If a layer is not grouped (ie. NAME_None), then state is not shared
and a separate linked instance is allocated for each layer node.
If InClass is null, then all layers are reset to their defaults.
```

<a id="sym-1288242"></a>

## USkeletalMeshComponent::ClearLayerOverlay

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1197 · function

```
void USkeletalMeshComponent::ClearLayerOverlay(TSubclassOf<UAnimInstance> InClass)
```

Передаёт управление UnlinkAnimClassLayers с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 1197–1197

```
1197 Вызывает UnlinkAnimClassLayers(InClass)
```

<a id="sym-1288243"></a>

## USkeletalMeshComponent::UnlinkAnimClassLayers

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1205 · prototype

```
void USkeletalMeshComponent::UnlinkAnimClassLayers(TSubclassOf<UAnimInstance> InClass)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322487)

Комментарий исходника

```
Runs through all layer nodes, attempting to find layer nodes that are currently running the specified class, then resets each to its default value.
State sharing rules are as with SetLayerOverlay.
If InClass is null, does nothing.
```

<a id="sym-1288244"></a>

## USkeletalMeshComponent::GetLayerSubInstanceByGroup

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1208 · function

```
UAnimInstance * USkeletalMeshComponent::GetLayerSubInstanceByGroup(FName InGroup) const
```

Возвращает результат GetLinkedAnimLayerInstanceByGroup с аргументами InGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1208

```
1208 Возвращает GetLinkedAnimLayerInstanceByGroup(InGroup)
```

<a id="sym-1288245"></a>

## USkeletalMeshComponent::GetLinkedAnimLayerInstanceByGroup

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1212 · prototype

```
UAnimInstance * USkeletalMeshComponent::GetLinkedAnimLayerInstanceByGroup(FName InGroup) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322488)

Комментарий исходника

```
Gets the layer linked instance corresponding to the specified group
```

<a id="sym-1288246"></a>

## USkeletalMeshComponent::GetLayerSubInstanceByClass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1215 · function

```
UAnimInstance * USkeletalMeshComponent::GetLayerSubInstanceByClass(TSubclassOf<UAnimInstance> InClass) const
```

Возвращает результат GetLinkedAnimLayerInstanceByClass с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1215–1215

```
1215 Возвращает GetLinkedAnimLayerInstanceByClass(InClass)
```

<a id="sym-1288247"></a>

## USkeletalMeshComponent::GetLinkedAnimLayerInstanceByClass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1219 · prototype

```
UAnimInstance * USkeletalMeshComponent::GetLinkedAnimLayerInstanceByClass(TSubclassOf<UAnimInstance> InClass) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322489)

Комментарий исходника

```
Gets the first layer linked instance corresponding to the specified class
```

<a id="sym-1288248"></a>

## USkeletalMeshComponent::ForEachAnimInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1222 · prototype

```
void USkeletalMeshComponent::ForEachAnimInstance(TFunctionRef<void (UAnimInstance *)> InFunction)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322490)

Комментарий исходника

```
Calls a function on each of the anim instances that this mesh component hosts, including linked and post-process instances
```

<a id="sym-1288249"></a>

## USkeletalMeshComponent::HasValidAnimationInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1229 · prototype

```
bool USkeletalMeshComponent::HasValidAnimationInstance() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322491)

Комментарий исходника

```
Returns whether there are any valid instances to run, currently this means whether we have
have an animation instance or a post process instance available to process.
```

<a id="sym-1288250"></a>

## USkeletalMeshComponent::ResetAnimInstanceDynamics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1236 · prototype

```
void USkeletalMeshComponent::ResetAnimInstanceDynamics(ETeleportType InTeleportType=ETeleportType::ResetPhysics)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322492)

Комментарий исходника

```
Informs any active anim instances (main instance, linked instances, post instance) that a dynamics reset is required
for example if a teleport occurs.
```

<a id="sym-1288251"></a>

## USkeletalMeshComponent::SetAnimationMode

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1246 · prototype

```
void USkeletalMeshComponent::SetAnimationMode(EAnimationMode::Type InAnimationMode,bool bForceInitAnimScriptInstance=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322506)

Комментарий исходника

```
Set the Animation Mode
@param InAnimationMode : Requested AnimationMode
@param bForceInitAnimScriptInstance : Init AnimScriptInstance if the AnimationMode is AnimationBlueprint even if the new animation mode is the same as current (this allows to use BP construction script to do this)
```

<a id="sym-1288252"></a>

## USkeletalMeshComponent::GetAnimationMode

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1249 · prototype

```
EAnimationMode::Type USkeletalMeshComponent::GetAnimationMode() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322507)

<a id="sym-1288253"></a>

## USkeletalMeshComponent::PlayAnimation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1258 · prototype

```
void USkeletalMeshComponent::PlayAnimation(class UAnimationAsset * NewAnimToPlay,bool bLooping)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322508)

Комментарий исходника

```
Animation play functions

These changes status of animation instance, which is transient data, which means it won't serialize with this component
Because of that reason, it is not safe to be used during construction script
Please use OverrideAnimationData for construction script. That will override AnimationData to be serialized
```

<a id="sym-1288254"></a>

## USkeletalMeshComponent::SetAnimation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1267 · prototype

```
void USkeletalMeshComponent::SetAnimation(class UAnimationAsset * NewAnimToPlay)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322509)

Комментарий исходника

```
Animation play functions

These changes status of animation instance, which is transient data, which means it won't serialize with this component
Because of that reason, it is not safe to be used during construction script
Please use OverrideAnimationData for construction script. That will override AnimationData to be serialized
```

<a id="sym-1288255"></a>

## USkeletalMeshComponent::Play

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1276 · prototype

```
void USkeletalMeshComponent::Play(bool bLooping)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322510)

Комментарий исходника

```
Animation play functions

These changes status of animation instance, which is transient data, which means it won't serialize with this component
Because of that reason, it is not safe to be used during construction script
Please use OverrideAnimationData for construction script. That will override AnimationData to be serialized
```

<a id="sym-1288256"></a>

## USkeletalMeshComponent::Stop

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1285 · prototype

```
void USkeletalMeshComponent::Stop()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322511)

Комментарий исходника

```
Animation play functions

These changes status of animation instance, which is transient data, which means it won't serialize with this component
Because of that reason, it is not safe to be used during construction script
Please use OverrideAnimationData for construction script. That will override AnimationData to be serialized
```

<a id="sym-1288257"></a>

## USkeletalMeshComponent::IsPlaying

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1294 · prototype

```
bool USkeletalMeshComponent::IsPlaying() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322512)

Комментарий исходника

```
Animation play functions

These changes status of animation instance, which is transient data, which means it won't serialize with this component
Because of that reason, it is not safe to be used during construction script
Please use OverrideAnimationData for construction script. That will override AnimationData to be serialized
```

<a id="sym-1288258"></a>

## USkeletalMeshComponent::SetPosition

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1303 · prototype

```
void USkeletalMeshComponent::SetPosition(float InPos,bool bFireNotifies=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322513)

Комментарий исходника

```
Animation play functions

These changes status of animation instance, which is transient data, which means it won't serialize with this component
Because of that reason, it is not safe to be used during construction script
Please use OverrideAnimationData for construction script. That will override AnimationData to be serialized
```

<a id="sym-1288259"></a>

## USkeletalMeshComponent::GetPosition

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1312 · prototype

```
float USkeletalMeshComponent::GetPosition() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322514)

Комментарий исходника

```
Animation play functions

These changes status of animation instance, which is transient data, which means it won't serialize with this component
Because of that reason, it is not safe to be used during construction script
Please use OverrideAnimationData for construction script. That will override AnimationData to be serialized
```

<a id="sym-1288260"></a>

## USkeletalMeshComponent::SetPlayRate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1321 · prototype

```
void USkeletalMeshComponent::SetPlayRate(float Rate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322515)

Комментарий исходника

```
Animation play functions

These changes status of animation instance, which is transient data, which means it won't serialize with this component
Because of that reason, it is not safe to be used during construction script
Please use OverrideAnimationData for construction script. That will override AnimationData to be serialized
```

<a id="sym-1288261"></a>

## USkeletalMeshComponent::GetPlayRate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1330 · prototype

```
float USkeletalMeshComponent::GetPlayRate() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322516)

Комментарий исходника

```
Animation play functions

These changes status of animation instance, which is transient data, which means it won't serialize with this component
Because of that reason, it is not safe to be used during construction script
Please use OverrideAnimationData for construction script. That will override AnimationData to be serialized
```

<a id="sym-1288262"></a>

## USkeletalMeshComponent::OverrideAnimationData

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1339 · prototype

```
void USkeletalMeshComponent::OverrideAnimationData(UAnimationAsset * InAnimToPlay,bool bIsLooping=true,bool bIsPlaying=true,float Position=0.f,float PlayRate=1.f)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322517)

Комментарий исходника

```
This overrides current AnimationData parameter in the SkeletalMeshComponent. This will serialize when the component serialize
so it can be used during construction script. However note that this will override current existing data
This can be useful if you'd like to make a blueprint with custom default animation per component
This sets single player mode, which means you can't use AnimBlueprint with it
```

<a id="sym-1288263"></a>

## USkeletalMeshComponent::SetMorphTarget

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1347 · prototype

```
void USkeletalMeshComponent::SetMorphTarget(FName MorphTargetName,float Value,bool bRemoveZeroWeight=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322498)

Комментарий исходника

```
Set Morph Target with Name and Value(0-1)

@param bRemoveZeroWeight : Used by editor code when it should stay in the active list with zero weight
```

<a id="sym-1288264"></a>

## USkeletalMeshComponent::ClearMorphTargets

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1353 · prototype

```
void USkeletalMeshComponent::ClearMorphTargets()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322499)

Комментарий исходника

```
Clear all Morph Target that are set to this mesh
```

<a id="sym-1288265"></a>

## USkeletalMeshComponent::GetMorphTarget

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1359 · prototype

```
float USkeletalMeshComponent::GetMorphTarget(FName MorphTargetName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322500)

Комментарий исходника

```
Get Morph target with given name
```

<a id="sym-1288266"></a>

## USkeletalMeshComponent::SnapshotPose

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1367 · prototype

```
void USkeletalMeshComponent::SnapshotPose(FPoseSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322578)

Комментарий исходника

```
Takes a snapshot of this skeletal mesh component's pose and saves it to the specified snapshot.
The snapshot is taken at the current LOD, so if for example you took the snapshot at LOD1 
and then used it at LOD0 any bones not in LOD1 will use the reference pose
```

<a id="sym-1288267"></a>

## USkeletalMeshComponent::SetAllowClothActors

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1375 · prototype

```
void USkeletalMeshComponent::SetAllowClothActors(bool bInAllow)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322554)

Комментарий исходника

```
Sets whether cloth assets should be created/simulated in this component.
This will update the conditional flag and you will want to call RecreateClothingActors for it to take effect.
@param bInAllow Whether to allow the creation of cloth assets and simulation.
```

<a id="sym-1288268"></a>

## USkeletalMeshComponent::GetAllowClothActors

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1378 · function

```
bool USkeletalMeshComponent::GetAllowClothActors() const
```

AST · строки 1378–1378

```
1378 Возвращает bAllowClothActors
```

<a id="sym-1288269"></a>

## USkeletalMeshComponent::GetClothMaxDistanceScale

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1384 · prototype

```
float USkeletalMeshComponent::GetClothMaxDistanceScale() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351106)

Комментарий исходника

```
Get/Set the max distance scale of clothing mesh vertices
```

<a id="sym-1288270"></a>

## USkeletalMeshComponent::SetClothMaxDistanceScale

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1386 · prototype

```
void USkeletalMeshComponent::SetClothMaxDistanceScale(float Scale)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351107)

<a id="sym-1288271"></a>

## USkeletalMeshComponent::ForceClothNextUpdateTeleport

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1393 · prototype

```
void USkeletalMeshComponent::ForceClothNextUpdateTeleport()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351109)

Комментарий исходника

```
Used to indicate we should force 'teleport' during the next call to UpdateClothState, 
This will transform positions and velocities and thus keep the simulation state, just translate it to a new pose.
```

<a id="sym-1288272"></a>

## USkeletalMeshComponent::ForceClothNextUpdateTeleportAndReset

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1399 · prototype

```
void USkeletalMeshComponent::ForceClothNextUpdateTeleportAndReset()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351110)

Комментарий исходника

```
Used to indicate we should force 'teleport and reset' during the next call to UpdateClothState.
This can be used to reset it from a bad state or by a teleport where the old state is not important anymore.
```

<a id="sym-1288273"></a>

## USkeletalMeshComponent::SuspendClothingSimulation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1403 · prototype

```
void USkeletalMeshComponent::SuspendClothingSimulation()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322546)

Комментарий исходника

```
Stops simulating clothing, but does not show clothing ref pose. Keeps the last known simulation state
```

<a id="sym-1288274"></a>

## USkeletalMeshComponent::ResumeClothingSimulation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1407 · prototype

```
void USkeletalMeshComponent::ResumeClothingSimulation()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322547)

Комментарий исходника

```
Resumes a previously suspended clothing simulation, teleporting the clothing on the next tick
```

<a id="sym-1288275"></a>

## USkeletalMeshComponent::IsClothingSimulationSuspended

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1411 · prototype

```
bool USkeletalMeshComponent::IsClothingSimulationSuspended() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322548)

Комментарий исходника

```
Gets whether or not the clothing simulation is currently suspended
```

<a id="sym-1288276"></a>

## USkeletalMeshComponent::ResetClothTeleportMode

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1417 · prototype

```
void USkeletalMeshComponent::ResetClothTeleportMode()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351108)

Комментарий исходника

```
Reset the teleport mode of a next update to 'Continuous'
```

<a id="sym-1288277"></a>

## USkeletalMeshComponent::BindClothToLeaderPoseComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1426 · prototype

```
void USkeletalMeshComponent::BindClothToLeaderPoseComponent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322549)

Комментарий исходника

```
If this component has a valid LeaderPoseComponent then this function makes cloth items on the follower component
take the transforms of the cloth items on the leader component instead of simulating separately.
@Note This will FORCE any cloth actor on the leader component to simulate in local space. Also
The meshes used in the components must be identical for the cloth to bind correctly
```

<a id="sym-1288278"></a>

## USkeletalMeshComponent::BindClothToMasterPoseComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1429 · function

```
void USkeletalMeshComponent::BindClothToMasterPoseComponent()
```

Передаёт управление BindClothToLeaderPoseComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1429–1429

```
1429 Вызывает BindClothToLeaderPoseComponent()
```

<a id="sym-1288279"></a>

## USkeletalMeshComponent::UnbindClothFromLeaderPoseComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1439 · prototype

```
void USkeletalMeshComponent::UnbindClothFromLeaderPoseComponent(bool bRestoreSimulationSpace=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322550)

Комментарий исходника

```
If this component has a valid LeaderPoseComponent and has previously had its cloth bound to the
MCP, this function will unbind the cloth and resume simulation.
@param bRestoreSimulationSpace if true and the leader pose cloth was originally simulating in world
space, we will restore this setting. This will cause the leader component to reset which may be
undesirable.
```

<a id="sym-1288280"></a>

## USkeletalMeshComponent::UnbindClothFromMasterPoseComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1442 · function

```
void USkeletalMeshComponent::UnbindClothFromMasterPoseComponent(bool bRestoreSimulationSpace=true)
```

Передаёт управление UnbindClothFromLeaderPoseComponent с аргументами bRestoreSimulationSpace. Сам вызов записан как отдельная инструкция.

AST · строки 1442–1442

```
1442 Вызывает UnbindClothFromLeaderPoseComponent(bRestoreSimulationSpace)
```

<a id="sym-1288281"></a>

## USkeletalMeshComponent::SetAllowRigidBodyAnimNode

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1448 · prototype

```
void USkeletalMeshComponent::SetAllowRigidBodyAnimNode(bool bInAllow,bool bReinitAnim=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322552)

Комментарий исходника

```
Sets whether or not to allow rigid body animation nodes for this component
```

<a id="sym-1288282"></a>

## USkeletalMeshComponent::GetAllowRigidBodyAnimNode

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1451 · function

```
bool USkeletalMeshComponent::GetAllowRigidBodyAnimNode() const
```

Возвращает результат применения оператора ! к bDisableRigidBodyAnimNode.

AST · строки 1451–1451

```
1451 Возвращает !bDisableRigidBodyAnimNode
```

<a id="sym-1288283"></a>

## USkeletalMeshComponent::SetAllowAnimDynamicsAnimNode

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1457 · prototype

```
void USkeletalMeshComponent::SetAllowAnimDynamicsAnimNode(bool bInAllow,bool bReinitAnim=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322553)

Комментарий исходника

```
Sets whether or not to allow Anim Dynamics animation nodes for this component
```

<a id="sym-1288284"></a>

## USkeletalMeshComponent::GetAllowAnimDynamicsAnimNode

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1460 · function

```
bool USkeletalMeshComponent::GetAllowAnimDynamicsAnimNode() const
```

Возвращает результат применения оператора ! к bDisableAnimDynamicsAnimNode.

AST · строки 1460–1460

```
1460 Возвращает !bDisableAnimDynamicsAnimNode
```

<a id="sym-1288285"></a>

## USkeletalMeshComponent::ReinitializeAnimNodes

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1466 · prototype

```
void USkeletalMeshComponent::ReinitializeAnimNodes()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322551)

Комментарий исходника

```
Initialise animation nodes.
```

<a id="sym-1288286"></a>

## USkeletalMeshComponent::SetUpdateAnimationInEditor

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1473 · prototype

```
void USkeletalMeshComponent::SetUpdateAnimationInEditor(const bool NewUpdateState)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322579)

Комментарий исходника

```
Sets whether or not to force tick component in order to update animation and refresh transform for this component
This is supported only in the editor
```

<a id="sym-1288287"></a>

## USkeletalMeshComponent::SetUpdateClothInEditor

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1480 · prototype

```
void USkeletalMeshComponent::SetUpdateClothInEditor(const bool NewUpdateState)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322580)

Комментарий исходника

```
Sets whether or not to animate cloth in the editor. Requires Update Animation In Editor to also be true.
This is supported only in the editor
```

<a id="sym-1288288"></a>

## USkeletalMeshComponent::GetUpdateAnimationInEditor

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1487 · function

```
bool USkeletalMeshComponent::GetUpdateAnimationInEditor() const
```

AST · строки 1487–1490

```
1489 Возвращает bUpdateAnimationInEditor
```

<a id="sym-1288289"></a>

## USkeletalMeshComponent::GetUpdateClothInEditor

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1492 · function

```
bool USkeletalMeshComponent::GetUpdateClothInEditor() const
```

AST · строки 1492–1495

```
1494 Возвращает bUpdateClothInEditor
```

<a id="sym-1288290"></a>

## USkeletalMeshComponent::SetDisableAnimCurves

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1500 · prototype

```
void USkeletalMeshComponent::SetDisableAnimCurves(bool bInDisableAnimCurves)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322585)

<a id="sym-1288291"></a>

## USkeletalMeshComponent::GetDisableAnimCurves

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1504 · function

```
bool USkeletalMeshComponent::GetDisableAnimCurves() const
```

Возвращает результат применения оператора ! к bAllowAnimCurveEvaluation.

AST · строки 1504–1504

```
1504 Возвращает !bAllowAnimCurveEvaluation
```

<a id="sym-1288292"></a>

## USkeletalMeshComponent::SetAllowAnimCurveEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1507 · prototype

```
void USkeletalMeshComponent::SetAllowAnimCurveEvaluation(bool bInAllow)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322586)

<a id="sym-1288293"></a>

## USkeletalMeshComponent::GetAllowedAnimCurveEvaluate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1510 · function

```
bool USkeletalMeshComponent::GetAllowedAnimCurveEvaluate() const
```

AST · строки 1510–1510

```
1510 Возвращает bAllowAnimCurveEvaluation
```

<a id="sym-1288294"></a>

## USkeletalMeshComponent::AllowAnimCurveEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1513 · prototype

```
void USkeletalMeshComponent::AllowAnimCurveEvaluation(FName NameOfCurve,bool bAllow)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322587)

<a id="sym-1288295"></a>

## USkeletalMeshComponent::ResetAllowedAnimCurveEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1517 · prototype

```
void USkeletalMeshComponent::ResetAllowedAnimCurveEvaluation()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322588)

Комментарий исходника

```
By reset, it will allow all the curves to be evaluated
```

<a id="sym-1288296"></a>

## USkeletalMeshComponent::SetAllowedAnimCurvesEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1521 · prototype

```
void USkeletalMeshComponent::SetAllowedAnimCurvesEvaluation(const TArray<FName> & List,bool bAllow)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322589)

Комментарий исходника

```
resets, and then only allow the following list to be allowed/disallowed
```

<a id="sym-1288297"></a>

## USkeletalMeshComponent::GetDisallowedAnimCurvesEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1524 · function

```
const TArray<FName> & USkeletalMeshComponent::GetDisallowedAnimCurvesEvaluation() const
```

Границы Ctags · строки 1524–1524

```
1524 Возвращает FilteredAnimCurves
```

<a id="sym-1288298"></a>

## USkeletalMeshComponent::GetCurveFilterSettings

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1531 · prototype

```
UE::Anim::FCurveFilterSettings USkeletalMeshComponent::GetCurveFilterSettings(int32 InLODOverride=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322590)

Комментарий исходника

```
Get the curve settings that will be used for anim evaluation.
@param InLODOverride		Override the LOD that curves will be calculated for if not INDEX_NONE
@return the curve settings used for evaluation
```

<a id="sym-1288299"></a>

## USkeletalMeshComponent::SkelMeshCompOnParticleSystemFinished

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1537 · prototype

```
void USkeletalMeshComponent::SkelMeshCompOnParticleSystemFinished(class UParticleSystemComponent * PSC)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322494)

Комментарий исходника

```
We detach the Component once we are done playing it.

@param	ParticleSystemComponent that finished
```

<a id="sym-1288300"></a>

## USkeletalMeshComponent::GetSingleNodeInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1539 · prototype

```
class:UAnimSingleNodeInstance * USkeletalMeshComponent::GetSingleNodeInstance() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322518)

<a id="sym-1288301"></a>

## USkeletalMeshComponent::InitializeAnimScriptInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1540 · prototype

```
bool USkeletalMeshComponent::InitializeAnimScriptInstance(bool bForceReinit=true,bool bInDeferRootNodeInitialization=false)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322392)

<a id="sym-1288302"></a>

## USkeletalMeshComponent::IsWindEnabled

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1543 · prototype

```
bool USkeletalMeshComponent::IsWindEnabled() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322393)

Комментарий исходника

```
@return true if wind is enabled
```

<a id="sym-1288303"></a>

## USkeletalMeshComponent::ReportAnimNotifyError

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1550 · function

```
void USkeletalMeshComponent::ReportAnimNotifyError(const FText & Error,UObject * InSourceNotify)
```

AST · строки 1550–1550

```
1550 Пустое тело функции.
```

<a id="sym-1288304"></a>

## USkeletalMeshComponent::ClearAnimNotifyErrors

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1555 · function

```
void USkeletalMeshComponent::ClearAnimNotifyErrors(UObject * InSourceNotify)
```

AST · строки 1555–1555

```
1555 Пустое тело функции.
```

<a id="sym-1288305"></a>

## USkeletalMeshComponent::SetRootBodyIndex

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1571 · prototype

```
void USkeletalMeshComponent::SetRootBodyIndex(int32 InBodyIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322536)

Комментарий исходника

```
Set Root Body Index
```

<a id="sym-1288306"></a>

## USkeletalMeshComponent::ResetRootBodyIndex

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1573 · prototype

```
void USkeletalMeshComponent::ResetRootBodyIndex()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322535)

Комментарий исходника

```
Reset Root Body Index
```

<a id="sym-1288307"></a>

## USkeletalMeshComponent::GetTeleportRotationThreshold

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1596 · prototype

```
float USkeletalMeshComponent::GetTeleportRotationThreshold() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322581)

Комментарий исходника

```
Gets the teleportation rotation threshold.

@return Threshold in degrees.
```

<a id="sym-1288308"></a>

## USkeletalMeshComponent::SetTeleportRotationThreshold

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1604 · prototype

```
void USkeletalMeshComponent::SetTeleportRotationThreshold(float Threshold)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322582)

Комментарий исходника

```
Sets the teleportation rotation threshold.

@param threshold Threshold in degrees.
```

<a id="sym-1288309"></a>

## USkeletalMeshComponent::GetTeleportDistanceThreshold

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1612 · prototype

```
float USkeletalMeshComponent::GetTeleportDistanceThreshold() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322583)

Комментарий исходника

```
Gets the teleportation distance threshold.

@return Threshold value.
```

<a id="sym-1288310"></a>

## USkeletalMeshComponent::SetTeleportDistanceThreshold

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1620 · prototype

```
void USkeletalMeshComponent::SetTeleportDistanceThreshold(float Threshold)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322584)

Комментарий исходника

```
Sets the teleportation distance threshold.

@param threshold Threshold value.
```

<a id="sym-1288311"></a>

## USkeletalMeshComponent::PoseTickedThisFrame

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1647 · prototype

```
bool USkeletalMeshComponent::PoseTickedThisFrame() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322519)

Комментарий исходника

```
Checked whether we have already ticked the pose this frame
```

<a id="sym-1288312"></a>

## USkeletalMeshComponent::IsClothBoundToLeaderComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1649 · function

```
bool USkeletalMeshComponent::IsClothBoundToLeaderComponent() const
```

AST · строки 1649–1649

```
1649 Возвращает bBindClothToLeaderComponent
```

<a id="sym-1288313"></a>

## USkeletalMeshComponent::IsClothBoundToMasterComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1652 · function

```
bool USkeletalMeshComponent::IsClothBoundToMasterComponent() const
```

Возвращает результат IsClothBoundToLeaderComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1652–1652

```
1652 Возвращает IsClothBoundToLeaderComponent()
```

<a id="sym-1288314"></a>

## USkeletalMeshComponent::GetClothingSimulation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1656 · prototype

```
const class IClothingSimulation * USkeletalMeshComponent::GetClothingSimulation() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322442)

Комментарий исходника

```
Get the current clothing simulation (read only)
```

<a id="sym-1288315"></a>

## USkeletalMeshComponent::GetClothingSimulation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1660 · prototype

```
class:IClothingSimulation * USkeletalMeshComponent::GetClothingSimulation()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322443)

Комментарий исходника

```
Get the current clothing simulation (read/write)
```

<a id="sym-1288316"></a>

## USkeletalMeshComponent::GetClothingSimulationContext

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1664 · prototype

```
const class IClothingSimulationContext * USkeletalMeshComponent::GetClothingSimulationContext() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322444)

Комментарий исходника

```
Get the current clothing simulation context (read only)
```

<a id="sym-1288317"></a>

## USkeletalMeshComponent::GetClothingSimulationContext

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1667 · prototype

```
class:IClothingSimulationContext * USkeletalMeshComponent::GetClothingSimulationContext()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322445)

Комментарий исходника

```
Get the current clothing simulation context (read/write)
```

<a id="sym-1288318"></a>

## USkeletalMeshComponent::GetClothingSimulationInstances

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1670 · function

```
const TArray<FClothingSimulationInstance> & USkeletalMeshComponent::GetClothingSimulationInstances() const
```

Границы Ctags · строки 1670–1673

```
1672 Возвращает ClothingSimulationInstances
```

<a id="sym-1288319"></a>

## USkeletalMeshComponent::GetClothingSimulationInstances

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1676 · function

```
TArray<FClothingSimulationInstance> & USkeletalMeshComponent::GetClothingSimulationInstances()
```

Границы Ctags · строки 1676–1679

```
1678 Возвращает ClothingSimulationInstances
```

<a id="sym-1288320"></a>

## USkeletalMeshComponent::GetClothingSimulationInteractor

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1687 · prototype

```
UClothingSimulationInteractor * USkeletalMeshComponent::GetClothingSimulationInteractor(const FName ClothingAssetName=NAME_None) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322446)

Комментарий исходника

```
Get the interactor for a clothing simulation, if that simulation supports runtime interaction.
@param ClothingDataName the name of a clothing data that determines the simulation, or NAME_None to get the interactor of the first registered simulation if any.
@note Using NAME_None when there are clothing data of different types on the Skeletal Mesh asset will cause a warning.
```

<a id="sym-1288321"></a>

## USkeletalMeshComponent::CompleteParallelClothSimulation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1690 · prototype

```
void USkeletalMeshComponent::CompleteParallelClothSimulation()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322447)

Комментарий исходника

```
Callback when the parallel clothing task finishes, copies needed data back to component for gamethread
```

<a id="sym-1288322"></a>

## USkeletalMeshComponent::GetCurrentClothingData_GameThread

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1693 · prototype

```
const TMap<int32,FClothSimulData> & USkeletalMeshComponent::GetCurrentClothingData_GameThread() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351092)

Комментарий исходника

```
Get the current simulation data map for the clothing on this component. For use on the game thread and only valid if bWaitForParallelClothTask is true.
```

<a id="sym-1288323"></a>

## USkeletalMeshComponent::GetCurrentClothingData_AnyThread

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1696 · prototype

```
const TMap<int32,FClothSimulData> & USkeletalMeshComponent::GetCurrentClothingData_AnyThread() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351093)

Комментарий исходника

```
Get the current simulation data map for the clothing on this component. This will stall until the cloth simulation is complete.
```

<a id="sym-1288324"></a>

## USkeletalMeshComponent::WaitForExistingParallelClothSimulation_GameThread

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1699 · prototype

```
void USkeletalMeshComponent::WaitForExistingParallelClothSimulation_GameThread()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351098)

Комментарий исходника

```
Stalls on any currently running clothing simulations.
```

<a id="sym-1288325"></a>

## USkeletalMeshComponent::UpdateClothSimulationContext

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1712 · prototype

```
void USkeletalMeshComponent::UpdateClothSimulationContext(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322448)

Комментарий исходника

```
Copies the data from the external cloth simulation context. We copy instead of flipping because the API has to return the full struct to make backwards compat easy
```

<a id="sym-1288326"></a>

## USkeletalMeshComponent::ShouldWaitForClothInTickFunction

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1734 · prototype

```
bool USkeletalMeshComponent::ShouldWaitForClothInTickFunction() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351090)

Комментарий исходника

```
Whether we should stall the Cloth tick task until the cloth simulation is complete. This is required if we want up-to-date
cloth data on the game thread, for example if we want to generate particles at cloth vertices. When the data is not required
except for rendering, we can set this to false to eliminate a potential game thread stall while we wait for the cloth sim
```

<a id="sym-1288327"></a>

## USkeletalMeshComponent::ShouldUseClothEndTickWait

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1737 · prototype

```
bool USkeletalMeshComponent::ShouldUseClothEndTickWait() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351091)

Комментарий исходника

```
Whether the parallel cloth task wait is owned by the TG_LastDemotable end tick. Returns false to fall back to the legacy OnPreEndOfFrameSync wait.
```

<a id="sym-1288328"></a>

## USkeletalMeshComponent::HandleExistingParallelClothSimulation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1740 · prototype

```
void USkeletalMeshComponent::HandleExistingParallelClothSimulation()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322449)

Комментарий исходника

```
Stalls on any currently running clothing simulations, needed when changing core sim state, or to access the clothing data
```

<a id="sym-1288329"></a>

## USkeletalMeshComponent::WritebackClothingSimulationData

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1746 · prototype

```
void USkeletalMeshComponent::WritebackClothingSimulationData()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322450)

Комментарий исходника

```
Called by the clothing completion event to perform a writeback of the simulation data 
to the game thread, the task is friended to gain access to this and not allow any
external callers to trigger writebacks
```

<a id="sym-1288330"></a>

## USkeletalMeshComponent::InitializeBeforeRegister

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1760 · prototype

```
void USkeletalMeshComponent::InitializeBeforeRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322385)

Комментарий исходника

```
Called by OnRegister/OnPreRegister before calling Super.
```

<a id="sym-1288331"></a>

## USkeletalMeshComponent::InitializeOnRegister

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1763 · prototype

```
void USkeletalMeshComponent::InitializeOnRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322386)

Комментарий исходника

```
Called by OnRegister/OnPreRegister after calling Super.
```

<a id="sym-1288332"></a>

## USkeletalMeshComponent::DestroyPhysicsStateInternal

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1766 · prototype

```
void USkeletalMeshComponent::DestroyPhysicsStateInternal()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351014)

Комментарий исходника

```
Shared code between synchronous and asynchronous phyiscs destruction.
```

<a id="sym-1288333"></a>

## USkeletalMeshComponent::OnConstraintBrokenWrapper

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1769 · prototype

```
void USkeletalMeshComponent::OnConstraintBrokenWrapper(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350940)

Комментарий исходника

```
Wrapper that calls our constraint broken delegate
```

<a id="sym-1288334"></a>

## USkeletalMeshComponent::OnPlasticDeformationWrapper

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1772 · prototype

```
void USkeletalMeshComponent::OnPlasticDeformationWrapper(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350941)

Комментарий исходника

```
Wrapper that calls our constraint plasticity delegate
```

<a id="sym-1288335"></a>

## USkeletalMeshComponent::GetMorphTargetCurves

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1782 · function

```
const TMap<FName,float> & USkeletalMeshComponent::GetMorphTargetCurves() const
```

Границы Ctags · строки 1782–1782

```
1782 Возвращает MorphTargetCurves
```

<a id="sym-1288336"></a>

## USkeletalMeshComponent::InitAnim

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1786 · prototype

```
void USkeletalMeshComponent::InitAnim(bool bForceReinit)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322390)

Комментарий исходника

```

Animation
```

<a id="sym-1288337"></a>

## USkeletalMeshComponent::ShouldOnlyTickMontages

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1796 · prototype

```
bool USkeletalMeshComponent::ShouldOnlyTickMontages(const float DeltaTime) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322406)

Комментарий исходника

```
If VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::OnlyTickMontagesWhenNotRendered
Should we tick Montages only?
```

<a id="sym-1288338"></a>

## USkeletalMeshComponent::ShouldOnlyTickMontagesAndRefreshBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1798 · prototype

```
bool USkeletalMeshComponent::ShouldOnlyTickMontagesAndRefreshBones(const float DeltaTime) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322407)

<a id="sym-1288339"></a>

## USkeletalMeshComponent::ShouldTickAnimation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1801 · prototype

```
bool USkeletalMeshComponent::ShouldTickAnimation() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322416)

Комментарий исходника

```
@return whether we should tick animation (we may want to skip it due to URO)
```

<a id="sym-1288340"></a>

## USkeletalMeshComponent::TickAnimation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1804 · prototype

```
void USkeletalMeshComponent::TickAnimation(float DeltaTime,bool bNeedsValidRootMotion)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322408)

Комментарий исходника

```
Tick Animation system
```

<a id="sym-1288341"></a>

## USkeletalMeshComponent::TickAnimInstances

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1807 · prototype

```
void USkeletalMeshComponent::TickAnimInstances(float DeltaTime,bool bNeedsValidRootMotion)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322410)

Комментарий исходника

```
Tick all of our anim instances (linked instances, main instance and post process)
```

<a id="sym-1288342"></a>

## USkeletalMeshComponent::TickClothing

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1810 · prototype

```
void USkeletalMeshComponent::TickClothing(float DeltaTime,FTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351096)

Комментарий исходника

```
Tick Clothing Animation , basically this is called inside TickComponent
```

<a id="sym-1288343"></a>

## USkeletalMeshComponent::TickMontagesOnly

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1813 · prototype

```
void USkeletalMeshComponent::TickMontagesOnly(float DeltaTime,bool bNeedsValidRootMotion)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322411)

Комментарий исходника

```
Tick only montages on the main anim instance to support legacy montages in UAF
```

<a id="sym-1288344"></a>

## USkeletalMeshComponent::GetUpdateClothSimulationData_AnyThread

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1816 · prototype

```
void USkeletalMeshComponent::GetUpdateClothSimulationData_AnyThread(TMap<int32,FClothSimulData> & OutClothSimulData,FMatrix & OutLocalToWorld,float & OutClothBlendWeight) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351097)

Комментарий исходника

```
Store cloth simulation data into OutClothSimulData. Override USkinnedMeshComponent.
```

<a id="sym-1288345"></a>

## USkeletalMeshComponent::RemoveAllClothingActors

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1819 · prototype

```
void USkeletalMeshComponent::RemoveAllClothingActors()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351060)

<a id="sym-1288346"></a>

## USkeletalMeshComponent::ReleaseAllClothingResources

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1822 · prototype

```
void USkeletalMeshComponent::ReleaseAllClothingResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351061)

Комментарий исходника

```
Remove all clothing actors from their simulation and clear any other necessary clothing data to leave the simulations in a clean state
```

<a id="sym-1288347"></a>

## USkeletalMeshComponent::DebugDrawClothing

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1828 · prototype

```
void USkeletalMeshComponent::DebugDrawClothing(FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351099)

Комментарий исходника

```
Draw the currently clothing state, using the editor extender interface
@param PDI The draw interface to use
```

<a id="sym-1288348"></a>

## USkeletalMeshComponent::DebugDrawClothingTexts

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1835 · prototype

```
void USkeletalMeshComponent::DebugDrawClothingTexts(FCanvas * Canvas,const FSceneView * SceneView)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351100)

Комментарий исходника

```
Draw the currently clothing state, using the editor extender interface
@param Canvas The canvas to draw the text on
@param SceneView The view to project the text with
```

<a id="sym-1288349"></a>

## USkeletalMeshComponent::UpdatePoseWatches

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1838 · prototype

```
void USkeletalMeshComponent::UpdatePoseWatches()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322611)

<a id="sym-1288350"></a>

## USkeletalMeshComponent::SetNotifyRigidBodyCollision

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1845 · prototype

```
void USkeletalMeshComponent::SetNotifyRigidBodyCollision(bool bNewNotifyRigidBodyCollision)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351024)

Комментарий исходника

```
Changes the value of bNotifyRigidBodyCollision
@param bNewNotifyRigidBodyCollision - The value to assign to bNotifyRigidBodyCollision
```

<a id="sym-1288351"></a>

## USkeletalMeshComponent::SetBodyNotifyRigidBodyCollision

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1852 · prototype

```
void USkeletalMeshComponent::SetBodyNotifyRigidBodyCollision(bool bNewNotifyRigidBodyCollision,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351025)

Комментарий исходника

```
Changes the value of bNotifyRigidBodyCollision for a given body
@param bNewNotifyRigidBodyCollision	The value to assign to bNotifyRigidBodyCollision
@param BoneName						Name of the body to turn hit notifies on/off. None implies root body
```

<a id="sym-1288352"></a>

## USkeletalMeshComponent::SetNotifyRigidBodyCollisionBelow

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1860 · prototype

```
void USkeletalMeshComponent::SetNotifyRigidBodyCollisionBelow(bool bNewNotifyRigidBodyCollision,FName BoneName=NAME_None,bool bIncludeSelf=true)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351026)

Комментарий исходника

```
Changes the value of bNotifyRigidBodyCollision on all bodies below a given bone
@param bNewNotifyRigidBodyCollision	The value to assign to bNotifyRigidBodyCollision
@param BoneName						Name of the body to turn hit notifies on (and below)
@param bIncludeSelf					Whether to modify the given body (useful for roots with multiple children)
```

<a id="sym-1288353"></a>

## USkeletalMeshComponent::RecalcRequiredBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1868 · prototype

```
void USkeletalMeshComponent::RecalcRequiredBones(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322430)

Комментарий исходника

```
Recalculates the RequiredBones array in this SkeletalMeshComponent based on current SkeletalMesh, LOD and PhysicsAsset.
Is called when bRequiredBonesUpToDate = false

@param	LODIndex	Index of LOD [0-(MaxLOD-1)]
```

<a id="sym-1288354"></a>

## USkeletalMeshComponent::ComputeRequiredBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1873 · prototype

```
void USkeletalMeshComponent::ComputeRequiredBones(TArray<FBoneIndexType> & OutRequiredBones,TArray<FBoneIndexType> & OutFillComponentSpaceTransformsRequiredBones,int32 LODIndex,bool bIgnorePhysicsAsset) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322424)

Комментарий исходника

```
Computes the required bones in this SkeletalMeshComponent based on current SkeletalMesh, LOD and PhysicsAsset
@param	LODIndex	Index of LOD [0-(MaxLOD-1)]
```

<a id="sym-1288355"></a>

## USkeletalMeshComponent::ComputeValidMeshPoseTransforms

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1879 · prototype

```
void USkeletalMeshComponent::ComputeValidMeshPoseTransforms(TArray<FBoneIndexType> & InRequiredBones,TBitArray<> & OutValidTransforms) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322425)

Комментарий исходника

```
Computes a dense bit array of valid bone transforms, based on a list of required bones.
The bit array is sized to the full number of bones of our RefSkeleton.
This can be used to check our component space bone transforms for validity, without iterating over the full required bones list.
```

<a id="sym-1288356"></a>

## USkeletalMeshComponent::GetRequiredVirtualBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1882 · prototype

```
void USkeletalMeshComponent::GetRequiredVirtualBones(const USkeletalMesh * SkeletalMesh,TArray<FBoneIndexType> & OutRequiredBones)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322426)

Комментарий исходника

```
Get the required virtual bones from the SkeletalMesh Reference Skeleton
```

<a id="sym-1288357"></a>

## USkeletalMeshComponent::ExcludeHiddenBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1885 · prototype

```
void USkeletalMeshComponent::ExcludeHiddenBones(const USkeletalMeshComponent * SkeletalMeshComponent,const USkeletalMesh * SkeletalMesh,TArray<FBoneIndexType> & OutRequiredBones)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322427)

Комментарий исходника

```
Removes the bones expicitly hidden or hiden by parent
```

<a id="sym-1288358"></a>

## USkeletalMeshComponent::GetMirroringRequiredBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1889 · prototype

```
void USkeletalMeshComponent::GetMirroringRequiredBones(const USkeletalMesh * SkeletalMesh,TArray<FBoneIndexType> & OutRequiredBones)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322428)

Комментарий исходника

```
Get the bones used for mirroring in the skeletal mesh asset (if any)
```

<a id="sym-1288359"></a>

## USkeletalMeshComponent::GetShadowShapeRequiredBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1892 · prototype

```
void USkeletalMeshComponent::GetShadowShapeRequiredBones(const USkeletalMeshComponent * SkeletalMeshComponent,TArray<FBoneIndexType> & OutRequiredBones)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322429)

Комментарий исходника

```
Get the bones required for shadow shapes
```

<a id="sym-1288360"></a>

## USkeletalMeshComponent::RecalcRequiredCurves

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1898 · prototype

```
void USkeletalMeshComponent::RecalcRequiredCurves()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322423)

Комментарий исходника

```
Recalculates the AnimCurveUids array in RequiredBone of this SkeletalMeshComponent based on current required bone set
Is called when Skeleton->IsRequiredCurvesUpToDate() = false
```

<a id="sym-1288361"></a>

## USkeletalMeshComponent::Serialize

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1902 · prototype

```
void USkeletalMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322359)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1288362"></a>

## USkeletalMeshComponent::PostDuplicate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1903 · prototype

```
void USkeletalMeshComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322360)

<a id="sym-1288363"></a>

## USkeletalMeshComponent::PostLoad

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1904 · prototype

```
void USkeletalMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322361)

<a id="sym-1288364"></a>

## USkeletalMeshComponent::PostInitProperties

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1905 · prototype

```
void USkeletalMeshComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322362)

<a id="sym-1288365"></a>

## USkeletalMeshComponent::PostEditImport

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1908 · prototype

```
void USkeletalMeshComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322363)

<a id="sym-1288366"></a>

## USkeletalMeshComponent::PostMigrate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1912 · prototype

```
void USkeletalMeshComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322364)

<a id="sym-1288367"></a>

## USkeletalMeshComponent::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1915 · prototype

```
USkeletalMeshComponent::DECLARE_MULTICAST_DELEGATE(FOnSkeletalMeshPropertyChangedMulticaster)
```

Явное объявление · строки 1915–1915

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSkeletalMeshPropertyChangedMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1288368"></a>

## USkeletalMeshComponent::RegisterOnSkeletalMeshPropertyChanged

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1920 · prototype

```
FDelegateHandle USkeletalMeshComponent::RegisterOnSkeletalMeshPropertyChanged(const FOnSkeletalMeshPropertyChanged & Delegate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322529)

Комментарий исходника

```
Register / Unregister delegates called when the skeletal mesh property is changed
```

<a id="sym-1288369"></a>

## USkeletalMeshComponent::UnregisterOnSkeletalMeshPropertyChanged

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1921 · prototype

```
void USkeletalMeshComponent::UnregisterOnSkeletalMeshPropertyChanged(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322530)

<a id="sym-1288370"></a>

## USkeletalMeshComponent::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1923 · prototype

```
USkeletalMeshComponent::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSkeletalMeshUnregisterd,const USkeletalMeshComponent *)
```

Явное объявление · строки 1923–1923

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSkeletalMeshUnregisterd,const USkeletalMeshComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1288371"></a>

## USkeletalMeshComponent::RegisterOnSkeletalMeshUnregistered

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1928 · prototype

```
FDelegateHandle USkeletalMeshComponent::RegisterOnSkeletalMeshUnregistered(const FOnSkeletalMeshUnregisteredDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322399)

Комментарий исходника

```
Register / Unregister delegates called when the mesh component is unregistered.
```

<a id="sym-1288372"></a>

## USkeletalMeshComponent::UnregisterOnSkeletalMeshUnregistered

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1929 · prototype

```
void USkeletalMeshComponent::UnregisterOnSkeletalMeshUnregistered(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322400)

<a id="sym-1288373"></a>

## USkeletalMeshComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1931 · prototype

```
void USkeletalMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322401)

<a id="sym-1288374"></a>

## USkeletalMeshComponent::ValidateAnimation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1934 · prototype

```
void USkeletalMeshComponent::ValidateAnimation()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322531)

Комментарий исходника

```
Validates the animation asset or blueprint, making sure it is compatible with the current skeleton
```

<a id="sym-1288375"></a>

## USkeletalMeshComponent::LoadedFromAnotherClass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1936 · prototype

```
void USkeletalMeshComponent::LoadedFromAnotherClass(const FName & OldClassName)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322402)

<a id="sym-1288376"></a>

## USkeletalMeshComponent::UpdateCollisionProfile

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1937 · prototype

```
void USkeletalMeshComponent::UpdateCollisionProfile()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322528)

<a id="sym-1288377"></a>

## USkeletalMeshComponent::GetResourceSizeEx

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1939 · prototype

```
void USkeletalMeshComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322502)

<a id="sym-1288378"></a>

## USkeletalMeshComponent::HasValidPhysicsState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1943 · prototype

```
bool USkeletalMeshComponent::HasValidPhysicsState() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351011)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1288379"></a>

## USkeletalMeshComponent::OnPreRegister

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1946 · prototype

```
void USkeletalMeshComponent::OnPreRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322388)

<a id="sym-1288380"></a>

## USkeletalMeshComponent::OnRegister

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1947 · prototype

```
void USkeletalMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322387)

<a id="sym-1288381"></a>

## USkeletalMeshComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1948 · prototype

```
void USkeletalMeshComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322389)

<a id="sym-1288382"></a>

## USkeletalMeshComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1949 · prototype

```
bool USkeletalMeshComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351010)

<a id="sym-1288383"></a>

## USkeletalMeshComponent::OnCreatePhysicsState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1950 · prototype

```
void USkeletalMeshComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351012)

<a id="sym-1288384"></a>

## USkeletalMeshComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1951 · prototype

```
void USkeletalMeshComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351013)

<a id="sym-1288385"></a>

## USkeletalMeshComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1952 · prototype

```
void USkeletalMeshComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322538)

<a id="sym-1288386"></a>

## USkeletalMeshComponent::RegisterComponentTickFunctions

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1953 · prototype

```
void USkeletalMeshComponent::RegisterComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322366)

<a id="sym-1288387"></a>

## USkeletalMeshComponent::AllowsAsyncPhysicsStateCreation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1955 · prototype

```
bool USkeletalMeshComponent::AllowsAsyncPhysicsStateCreation() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350964)

<a id="sym-1288388"></a>

## USkeletalMeshComponent::AllowsAsyncPhysicsStateDestruction

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1956 · prototype

```
bool USkeletalMeshComponent::AllowsAsyncPhysicsStateDestruction() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350965)

<a id="sym-1288389"></a>

## USkeletalMeshComponent::OnAsyncCreatePhysicsStateBegin_GameThread

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1957 · prototype

```
void USkeletalMeshComponent::OnAsyncCreatePhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350966)

<a id="sym-1288390"></a>

## USkeletalMeshComponent::OnAsyncCreatePhysicsState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1958 · prototype

```
bool USkeletalMeshComponent::OnAsyncCreatePhysicsState(const UE::FTimeout & TimeOut)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350967)

<a id="sym-1288391"></a>

## USkeletalMeshComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1959 · prototype

```
void USkeletalMeshComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350968)

<a id="sym-1288392"></a>

## USkeletalMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1960 · prototype

```
void USkeletalMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350969)

<a id="sym-1288393"></a>

## USkeletalMeshComponent::OnAsyncDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1961 · prototype

```
bool USkeletalMeshComponent::OnAsyncDestroyPhysicsState(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350970)

<a id="sym-1288394"></a>

## USkeletalMeshComponent::InitializeComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1963 · prototype

```
void USkeletalMeshComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322396)

<a id="sym-1288395"></a>

## USkeletalMeshComponent::TickComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1964 · prototype

```
void USkeletalMeshComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322420)

<a id="sym-1288396"></a>

## USkeletalMeshComponent::BeginPlay

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1965 · prototype

```
void USkeletalMeshComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322397)

<a id="sym-1288397"></a>

## USkeletalMeshComponent::SetComponentTickEnabled

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1966 · prototype

```
void USkeletalMeshComponent::SetComponentTickEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322367)

<a id="sym-1288398"></a>

## USkeletalMeshComponent::OnComponentDestroyed

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1967 · prototype

```
void USkeletalMeshComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322368)

<a id="sym-1288399"></a>

## USkeletalMeshComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1970 · prototype

```
TStructOnScope<FActorComponentInstanceData> USkeletalMeshComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322369)

<a id="sym-1288400"></a>

## USkeletalMeshComponent::RegisterEndPhysicsTick

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1974 · prototype

```
void USkeletalMeshComponent::RegisterEndPhysicsTick(bool bRegister)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322370)

Комментарий исходника

```
Handle registering our end physics tick function
```

<a id="sym-1288401"></a>

## USkeletalMeshComponent::RequiresPreEndOfFrameSync

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1976 · prototype

```
bool USkeletalMeshComponent::RequiresPreEndOfFrameSync() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351088)

<a id="sym-1288402"></a>

## USkeletalMeshComponent::OnPreEndOfFrameSync

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1977 · prototype

```
void USkeletalMeshComponent::OnPreEndOfFrameSync()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351089)

<a id="sym-1288403"></a>

## USkeletalMeshComponent::RegisterClothTick

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1980 · prototype

```
void USkeletalMeshComponent::RegisterClothTick(bool bRegister)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322371)

Комментарий исходника

```
Handle registering our pre cloth tick function
```

<a id="sym-1288404"></a>

## USkeletalMeshComponent::RegisterClothEndTick

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1983 · prototype

```
void USkeletalMeshComponent::RegisterClothEndTick(bool bRegister)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322372)

Комментарий исходника

```
Handle registering our post cloth wait tick function (TG_LastDemotable)
```

<a id="sym-1288405"></a>

## USkeletalMeshComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1988 · prototype

```
FBoxSphereBounds USkeletalMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322461)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-1288406"></a>

## USkeletalMeshComponent::IsAnySimulatingPhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1989 · prototype

```
bool USkeletalMeshComponent::IsAnySimulatingPhysics() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322497)

<a id="sym-1288407"></a>

## USkeletalMeshComponent::OnUpdateTransform

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1990 · prototype

```
void USkeletalMeshComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351008)

<a id="sym-1288408"></a>

## USkeletalMeshComponent::UpdateOverlapsImpl

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 1991 · prototype

```
bool USkeletalMeshComponent::UpdateOverlapsImpl(const TOverlapArrayView * PendingOverlaps=NULL,bool bDoNotifies=true,const TOverlapArrayView * OverlapsAtEndLocation=NULL)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351009)

<a id="sym-1288409"></a>

## USkeletalMeshComponent::ComponentOverlapMultiImpl

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2006 · prototype

```
bool USkeletalMeshComponent::ComponentOverlapMultiImpl(TArray<struct FOverlapResult> & OutOverlaps,const class UWorld * InWorld,const FVector & Pos,const FQuat & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351056)

Комментарий исходника

```
Test the collision of the supplied component at the supplied location/rotation, and determine the set of components that it overlaps
 @param  OutOverlaps     Array of overlaps found between this component in specified pose and the world
 @param  World			World to use for overlap test
 @param  Pos             Location of the component's geometry for the test against the world
 @param  Rot             Rotation of the component's geometry for the test against the world
 @param  TestChannel		The 'channel' that this ray is in, used to determine which components to hit
@param	ObjectQueryParams	List of object types it's looking for. When this enters, we do object query with component shape
 @return TRUE if OutOverlaps contains any blocking results
```

<a id="sym-1288410"></a>

## USkeletalMeshComponent::ComponentOverlapComponentImpl

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2008 · prototype

```
bool USkeletalMeshComponent::ComponentOverlapComponentImpl(class UPrimitiveComponent * PrimComp,const FVector Pos,const FQuat & Quat,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351054)

<a id="sym-1288411"></a>

## USkeletalMeshComponent::MoveComponentImpl

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2010 · prototype

```
bool USkeletalMeshComponent::MoveComponentImpl(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * OutHit=NULL,EMoveComponentFlags MoveFlags=MOVECOMP_NoFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322575)

<a id="sym-1288412"></a>

## USkeletalMeshComponent::GetBodySetup

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2014 · prototype

```
class:UBodySetup * USkeletalMeshComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350922)

<a id="sym-1288413"></a>

## USkeletalMeshComponent::CanEditSimulatePhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2015 · prototype

```
bool USkeletalMeshComponent::CanEditSimulatePhysics()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350923)

<a id="sym-1288414"></a>

## USkeletalMeshComponent::IsSimulatingPhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2016 · prototype

```
bool USkeletalMeshComponent::IsSimulatingPhysics(FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351020)

<a id="sym-1288415"></a>

## USkeletalMeshComponent::GetBodyInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2017 · prototype

```
FBodyInstance * USkeletalMeshComponent::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351021)

<a id="sym-1288416"></a>

## USkeletalMeshComponent::UpdatePhysicsToRBChannels

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2018 · prototype

```
void USkeletalMeshComponent::UpdatePhysicsToRBChannels()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351037)

<a id="sym-1288417"></a>

## USkeletalMeshComponent::SetAllPhysicsAngularVelocityInRadians

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2019 · prototype

```
void USkeletalMeshComponent::SetAllPhysicsAngularVelocityInRadians(FVector const & NewVel,bool bAddToCurrent=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350932)

<a id="sym-1288418"></a>

## USkeletalMeshComponent::SetAllPhysicsPosition

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2020 · prototype

```
void USkeletalMeshComponent::SetAllPhysicsPosition(FVector NewPos)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350933)

<a id="sym-1288419"></a>

## USkeletalMeshComponent::SetAllPhysicsRotation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2021 · prototype

```
void USkeletalMeshComponent::SetAllPhysicsRotation(FRotator NewRot)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350934)

<a id="sym-1288420"></a>

## USkeletalMeshComponent::SetAllPhysicsRotation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2022 · prototype

```
void USkeletalMeshComponent::SetAllPhysicsRotation(const FQuat & NewRot)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350935)

<a id="sym-1288421"></a>

## USkeletalMeshComponent::WakeAllRigidBodies

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2023 · prototype

```
void USkeletalMeshComponent::WakeAllRigidBodies()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350928)

<a id="sym-1288422"></a>

## USkeletalMeshComponent::PutAllRigidBodiesToSleep

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2024 · prototype

```
void USkeletalMeshComponent::PutAllRigidBodiesToSleep()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350929)

<a id="sym-1288423"></a>

## USkeletalMeshComponent::IsAnyRigidBodyAwake

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2025 · prototype

```
bool USkeletalMeshComponent::IsAnyRigidBodyAwake()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350930)

<a id="sym-1288424"></a>

## USkeletalMeshComponent::SetEnableGravity

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2026 · prototype

```
void USkeletalMeshComponent::SetEnableGravity(bool bGravityEnabled)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350938)

<a id="sym-1288425"></a>

## USkeletalMeshComponent::IsGravityEnabled

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2027 · prototype

```
bool USkeletalMeshComponent::IsGravityEnabled() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350939)

<a id="sym-1288426"></a>

## USkeletalMeshComponent::OnComponentCollisionSettingsChanged

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2028 · prototype

```
void USkeletalMeshComponent::OnComponentCollisionSettingsChanged(bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350925)

<a id="sym-1288427"></a>

## USkeletalMeshComponent::SetPhysMaterialOverride

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2029 · prototype

```
void USkeletalMeshComponent::SetPhysMaterialOverride(UPhysicalMaterial * NewPhysMaterial)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350937)

<a id="sym-1288428"></a>

## USkeletalMeshComponent::GetSquaredDistanceToCollision

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2030 · prototype

```
bool USkeletalMeshComponent::GetSquaredDistanceToCollision(const FVector & Point,float & OutSquaredDistance,FVector & OutClosestPointOnCollision) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351049)

<a id="sym-1288429"></a>

## USkeletalMeshComponent::SetEnablePerPolyCollision

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2038 · prototype

```
void USkeletalMeshComponent::SetEnablePerPolyCollision(bool bInEnablePerPolyCollision)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351044)

Комментарий исходника

```
Enables or disables per poly collision. This will recreate the physics state.

@param bEnablePerPolyCollision	Whether per poly collision should be enabled or disabled.
```

<a id="sym-1288430"></a>

## USkeletalMeshComponent::SetEnableBodyGravity

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2049 · prototype

```
void USkeletalMeshComponent::SetEnableBodyGravity(bool bEnableGravity,FName BoneName)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351045)

Комментарий исходника

```
Enables or disables gravity for the given bone.
NAME_None indicates the root body will be edited.
If the bone name given is otherwise invalid, nothing happens.

@param bEnableGravity	Whether gravity should be enabled or disabled.
@param BoneName			The name of the bone to modify.
```

<a id="sym-1288431"></a>

## USkeletalMeshComponent::IsBodyGravityEnabled

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2060 · prototype

```
bool USkeletalMeshComponent::IsBodyGravityEnabled(FName BoneName)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351046)

Комментарий исходника

```
Checks whether or not gravity is enabled on the given bone.
NAME_None indicates the root body should be queried.
If the bone name given is otherwise invalid, false is returned.

@param BoneName	The name of the bone to check.
@return True if gravity is enabled on the bone.
```

<a id="sym-1288432"></a>

## USkeletalMeshComponent::SetEnableGravityOnAllBodiesBelow

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2072 · prototype

```
void USkeletalMeshComponent::SetEnableGravityOnAllBodiesBelow(bool bEnableGravity,FName BoneName,bool bIncludeSelf=true)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351047)

Комментарий исходника

```
Enables or disables gravity to all bodies below the given bone.
  NAME_None indicates all bodies will be edited.
In that case, consider using UPrimitiveComponent::EnableGravity.

@param bEnableGravity	Whether gravity should be enabled or disabled.
@param BoneName			The name of the top most bone.
@param bIncludeSelf		Whether the bone specified should be edited.
```

<a id="sym-1288433"></a>

## USkeletalMeshComponent::GetClosestPointOnPhysicsAsset

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2081 · prototype

```
bool USkeletalMeshComponent::GetClosestPointOnPhysicsAsset(const FVector & WorldPosition,FClosestPointOnPhysicsAsset & ClosestPointOnPhysicsAsset,bool bApproximate) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351050)

Комментарий исходника

```
Given a world position, find the closest point on the physics asset. Note that this is independent of collision and welding. This is based purely on animation position
 @param	WorldPosition				The point we want the closest point to (i.e. for all bodies in the physics asset, find the one that has a point closest to WorldPosition)
 @param	ClosestPointOnPhysicsAsset	The data associated with the closest point (position, normal, etc...)
 @param	bApproximate				The closest body is found using bone transform distance instead of body distance. This approximation means the final point is the closest point on a potentially not closest body. This approximation gets worse as the size of Bodies gets bigger.
 @return	true if we found a closest point
```

<a id="sym-1288434"></a>

## USkeletalMeshComponent::K2_GetClosestPointOnPhysicsAsset

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2090 · prototype

```
bool USkeletalMeshComponent::K2_GetClosestPointOnPhysicsAsset(const FVector & WorldPosition,FVector & ClosestWorldPosition,FVector & Normal,FName & BoneName,float & Distance) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351051)

Комментарий исходника

```
Given a world position, find the closest point on the physics asset. Note that this is independent of collision and welding. This is based purely on animation position
 @param	WorldPosition				The point we want the closest point to (i.e. for all bodies in the physics asset, find the one that has a point closest to WorldPosition)
 @param	ClosestPointOnPhysicsAsset	The data associated with the closest point (position, normal, etc...)
 @return	true if we found a closest point
```

<a id="sym-1288435"></a>

## USkeletalMeshComponent::LineTraceComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2092 · prototype

```
bool USkeletalMeshComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351052)

<a id="sym-1288436"></a>

## USkeletalMeshComponent::SweepComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2104 · prototype

```
bool USkeletalMeshComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapRotation,const FCollisionShape & CollisionShape,bool bTraceComplex=false)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351053)

Комментарий исходника

```
Trace a shape against just this component. Will trace against each body, returning as soon as any collision is found. Note that this collision may not be the closest.
 @param  OutHit          	Information about hit against this component, if true is returned
 @param  Start           	Start location of the trace
 @param  End             	End location of the trace
 @param  ShapeWorldRotation  The rotation applied to the collision shape in world space
 @param  CollisionShape  	Collision Shape
@param	bTraceComplex	Whether or not to trace complex
 @return true if a hit is found
```

<a id="sym-1288437"></a>

## USkeletalMeshComponent::OverlapComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2106 · prototype

```
bool USkeletalMeshComponent::OverlapComponent(const FVector & Pos,const FQuat & Rot,const FCollisionShape & CollisionShape) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351055)

<a id="sym-1288438"></a>

## USkeletalMeshComponent::SetSimulatePhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2107 · prototype

```
void USkeletalMeshComponent::SetSimulatePhysics(bool bEnabled)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350924)

<a id="sym-1288439"></a>

## USkeletalMeshComponent::AddRadialImpulse

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2108 · prototype

```
void USkeletalMeshComponent::AddRadialImpulse(FVector Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff,bool bVelChange=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350926)

<a id="sym-1288440"></a>

## USkeletalMeshComponent::AddRadialForce

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2109 · prototype

```
void USkeletalMeshComponent::AddRadialForce(FVector Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff,bool bAccelChange=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350927)

<a id="sym-1288441"></a>

## USkeletalMeshComponent::SetAllPhysicsLinearVelocity

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2110 · prototype

```
void USkeletalMeshComponent::SetAllPhysicsLinearVelocity(FVector NewVel,bool bAddToCurrent=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350931)

<a id="sym-1288442"></a>

## USkeletalMeshComponent::SetAllMassScale

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2111 · prototype

```
void USkeletalMeshComponent::SetAllMassScale(float InMassScale=1.f)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351101)

<a id="sym-1288443"></a>

## USkeletalMeshComponent::GetMass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2112 · prototype

```
float USkeletalMeshComponent::GetMass() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351102)

<a id="sym-1288444"></a>

## USkeletalMeshComponent::SetAllUseCCD

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2113 · prototype

```
void USkeletalMeshComponent::SetAllUseCCD(bool InUseCCD)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351105)

<a id="sym-1288445"></a>

## USkeletalMeshComponent::GetBoneMass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2122 · prototype

```
float USkeletalMeshComponent::GetBoneMass(FName BoneName=NAME_None,bool bScaleMass=true) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351103)

Комментарий исходника

```
Returns the mass (in kg) of the given bone

@param BoneName		Name of the body to return. 'None' indicates root body.
@param bScaleMass	If true, the mass is scaled by the bone's MassScale.
```

<a id="sym-1288446"></a>

## USkeletalMeshComponent::GetSkeletalCenterOfMass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2128 · prototype

```
FVector USkeletalMeshComponent::GetSkeletalCenterOfMass() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351104)

Комментарий исходника

```
Returns the center of mass of the skeletal mesh, instead of the root body's location
```

<a id="sym-1288447"></a>

## USkeletalMeshComponent::CalculateMass

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2131 · prototype

```
float USkeletalMeshComponent::CalculateMass(FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322524)

<a id="sym-1288448"></a>

## USkeletalMeshComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2132 · prototype

```
bool USkeletalMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322555)

<a id="sym-1288449"></a>

## USkeletalMeshComponent::AddForceToAllBodiesBelow

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2144 · prototype

```
void USkeletalMeshComponent::AddForceToAllBodiesBelow(FVector Force,FName BoneName=NAME_None,bool bAccelChange=false,bool bIncludeSelf=true)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351004)

Комментарий исходника

```
Add a force to all rigid bodies below.
  This is like a 'thruster'. Good for adding a burst over some (non zero) time. Should be called every frame for the duration of the force.

@param	Force		 Force vector to apply. Magnitude indicates strength of force.
@param	BoneName	 If a SkeletalMeshComponent, name of body to apply force to. 'None' indicates root body.
  @param  bAccelChange If true, Force is taken as a change in acceleration instead of a physical force (i.e. mass will have no effect).
  @param  bIncludeSelf If false, Force is only applied to bodies below but not given bone name.
```

<a id="sym-1288450"></a>

## USkeletalMeshComponent::AddImpulseToAllBodiesBelow

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2155 · prototype

```
void USkeletalMeshComponent::AddImpulseToAllBodiesBelow(FVector Impulse,FName BoneName=NAME_None,bool bVelChange=false,bool bIncludeSelf=true)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351006)

Комментарий исходника

```
Add impulse to all single rigid bodies below. Good for one time instant burst.

@param	Impulse		Magnitude and direction of impulse to apply.
@param	BoneName	If a SkeletalMeshComponent, name of body to apply impulse to. 'None' indicates root body.
@param	bVelChange	If true, the Strength is taken as a change in velocity instead of an impulse (ie. mass will have no effect).
@param bIncludeSelf If false, Force is only applied to bodies below but not given bone name.
```

<a id="sym-1288451"></a>

## USkeletalMeshComponent::IsShown

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2157 · prototype

```
bool USkeletalMeshComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322525)

<a id="sym-1288452"></a>

## USkeletalMeshComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2159 · prototype

```
bool USkeletalMeshComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322526)

<a id="sym-1288453"></a>

## USkeletalMeshComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2160 · prototype

```
bool USkeletalMeshComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322527)

<a id="sym-1288454"></a>

## USkeletalMeshComponent::GetComponentTransformFromBodyInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2168 · prototype

```
FTransform USkeletalMeshComponent::GetComponentTransformFromBodyInstance(FBodyInstance * UseBI)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351111)

Комментарий исходника

```
If PhysicsTransformUpdateMode is set to SimulationUpdatesComponentTransform, this returns the 
world-space transform of the body passed in (assumed to be the root body), after applying the 
TransformToRoot offset. Otherwise, it returns the component transform.
```

<a id="sym-1288455"></a>

## USkeletalMeshComponent::MigratePhysicsState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2171 · prototype

```
void USkeletalMeshComponent::MigratePhysicsState(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322503)

<a id="sym-1288456"></a>

## USkeletalMeshComponent::ApplyMigratedPhysicsState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2172 · prototype

```
void USkeletalMeshComponent::ApplyMigratedPhysicsState(Chaos::FSerializedDataBufferPtr MigratedStateData=nullptr)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322504)

<a id="sym-1288457"></a>

## USkeletalMeshComponent::UpdateLODStatus

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2179 · prototype

```
bool USkeletalMeshComponent::UpdateLODStatus()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322412)

Комментарий исходника

```
~ Begin USkinnedMeshComponent Interface
```

<a id="sym-1288458"></a>

## USkeletalMeshComponent::SetPredictedLODLevel

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2180 · prototype

```
void USkeletalMeshComponent::SetPredictedLODLevel(int32 InPredictedLODLevel)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322409)

<a id="sym-1288459"></a>

## USkeletalMeshComponent::UpdateVisualizeLODString

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2181 · prototype

```
void USkeletalMeshComponent::UpdateVisualizeLODString(FString & DebugString)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322413)

<a id="sym-1288460"></a>

## USkeletalMeshComponent::RefreshBoneTransforms

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2182 · prototype

```
void USkeletalMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction=NULL)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322454)

<a id="sym-1288461"></a>

## USkeletalMeshComponent::AreBoneTransformsValid

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2184 · prototype

```
bool USkeletalMeshComponent::AreBoneTransformsValid() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322384)

<a id="sym-1288462"></a>

## USkeletalMeshComponent::DispatchParallelTickPose

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2185 · prototype

```
void USkeletalMeshComponent::DispatchParallelTickPose(FActorComponentTickFunction * TickFunction)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322458)

<a id="sym-1288463"></a>

## USkeletalMeshComponent::TickPose

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2187 · prototype

```
void USkeletalMeshComponent::TickPose(float DeltaTime,bool bNeedsValidRootMotion)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322417)

<a id="sym-1288464"></a>

## USkeletalMeshComponent::UpdateFollowerComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2188 · prototype

```
void USkeletalMeshComponent::UpdateFollowerComponent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322435)

<a id="sym-1288465"></a>

## USkeletalMeshComponent::UpdateSlaveComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2190 · function

```
void USkeletalMeshComponent::UpdateSlaveComponent()
```

Передаёт управление UpdateFollowerComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2190–2190

```
2190 Вызывает UpdateFollowerComponent()
```

<a id="sym-1288466"></a>

## USkeletalMeshComponent::ShouldUpdateTransform

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2191 · prototype

```
bool USkeletalMeshComponent::ShouldUpdateTransform(bool bLODHasChanged) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322414)

<a id="sym-1288467"></a>

## USkeletalMeshComponent::ShouldTickPose

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2192 · prototype

```
bool USkeletalMeshComponent::ShouldTickPose() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322415)

<a id="sym-1288468"></a>

## USkeletalMeshComponent::AllocateTransformData

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2193 · prototype

```
bool USkeletalMeshComponent::AllocateTransformData()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322465)

<a id="sym-1288469"></a>

## USkeletalMeshComponent::DeallocateTransformData

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2194 · prototype

```
void USkeletalMeshComponent::DeallocateTransformData()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322466)

<a id="sym-1288470"></a>

## USkeletalMeshComponent::HideBone

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2195 · prototype

```
void USkeletalMeshComponent::HideBone(int32 BoneIndex,EPhysBodyOp PhysBodyOption)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322495)

<a id="sym-1288471"></a>

## USkeletalMeshComponent::UnHideBone

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2196 · prototype

```
void USkeletalMeshComponent::UnHideBone(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322496)

<a id="sym-1288472"></a>

## USkeletalMeshComponent::SetPhysicsAsset

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2197 · prototype

```
void USkeletalMeshComponent::SetPhysicsAsset(class UPhysicsAsset * NewPhysicsAsset,bool bForceReInit=false)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351034)

<a id="sym-1288473"></a>

## USkeletalMeshComponent::SetSkeletalMesh

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2198 · prototype

```
void USkeletalMeshComponent::SetSkeletalMesh(class USkeletalMesh * NewMesh,bool bReinitPose=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322462)

<a id="sym-1288474"></a>

## USkeletalMeshComponent::SetSkinnedAssetAndUpdate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2207 · prototype

```
void USkeletalMeshComponent::SetSkinnedAssetAndUpdate(class USkinnedAsset * InSkinnedAsset,bool bReinitPose=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322463)

Комментарий исходника

```
Set the new asset to render and update this component (this function is identical to SetSkeletalMesh).
 The USkinnedAsset pointer is first cast to a USkeletalMesh, therefore this function will only set assets of type USkeletalMesh.

 @param InSkinnedAsset The new asset.
 @param bReinitPose    Whether to re-initialize the animation.
```

<a id="sym-1288475"></a>

## USkeletalMeshComponent::GetSkinnedVertexPosition

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2209 · prototype

```
FVector3f USkeletalMeshComponent::GetSkinnedVertexPosition(USkeletalMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & Model,const FSkinWeightVertexBuffer & SkinWeightBuffer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351039)

<a id="sym-1288476"></a>

## USkeletalMeshComponent::GetSkinnedVertexPosition

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2210 · prototype

```
FVector3f USkeletalMeshComponent::GetSkinnedVertexPosition(USkeletalMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & Model,const FSkinWeightVertexBuffer & SkinWeightBuffer,TArray<FMatrix44f> & CachedRefToLocals)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351040)

<a id="sym-1288477"></a>

## USkeletalMeshComponent::ComputeSkinnedPositions

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2211 · prototype

```
void USkeletalMeshComponent::ComputeSkinnedPositions(USkeletalMeshComponent * Component,TArray<FVector3f> & OutPositions,TArray<FMatrix44f> & CachedRefToLocals,const FSkeletalMeshLODRenderData & Model,const FSkinWeightVertexBuffer & SkinWeightBuffer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351041)

<a id="sym-1288478"></a>

## USkeletalMeshComponent::GetSkinnedTangentBasis

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2213 · prototype

```
void USkeletalMeshComponent::GetSkinnedTangentBasis(USkeletalMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & Model,const FSkinWeightVertexBuffer & SkinWeightBuffer,TArray<FMatrix44f> & CachedRefToLocals,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351042)

<a id="sym-1288479"></a>

## USkeletalMeshComponent::ComputeSkinnedTangentBasis

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2214 · prototype

```
void USkeletalMeshComponent::ComputeSkinnedTangentBasis(USkeletalMeshComponent * Component,TArray<FVector3f> & OutTangenXYZ,TArray<FMatrix44f> & CachedRefToLocals,const FSkeletalMeshLODRenderData & Model,const FSkinWeightVertexBuffer & SkinWeightBuffer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351043)

<a id="sym-1288480"></a>

## USkeletalMeshComponent::SetSkeletalMeshWithoutResettingAnimation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2217 · prototype

```
void USkeletalMeshComponent::SetSkeletalMeshWithoutResettingAnimation(class USkeletalMesh * NewMesh)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322464)

<a id="sym-1288481"></a>

## USkeletalMeshComponent::IsPlayingRootMotion

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2219 · prototype

```
bool USkeletalMeshComponent::IsPlayingRootMotion() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322532)

<a id="sym-1288482"></a>

## USkeletalMeshComponent::IsPlayingNetworkedRootMotionMontage

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2220 · prototype

```
bool USkeletalMeshComponent::IsPlayingNetworkedRootMotionMontage() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322533)

<a id="sym-1288483"></a>

## USkeletalMeshComponent::IsPlayingRootMotionFromEverything

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2221 · prototype

```
bool USkeletalMeshComponent::IsPlayingRootMotionFromEverything() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322534)

<a id="sym-1288484"></a>

## USkeletalMeshComponent::FinalizeBoneTransform

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2222 · prototype

```
void USkeletalMeshComponent::FinalizeBoneTransform()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322556)

<a id="sym-1288485"></a>

## USkeletalMeshComponent::SetRefPoseOverride

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2223 · prototype

```
void USkeletalMeshComponent::SetRefPoseOverride(const TArray<FTransform> & NewRefPoseTransforms)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322563)

<a id="sym-1288486"></a>

## USkeletalMeshComponent::ClearRefPoseOverride

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2224 · prototype

```
void USkeletalMeshComponent::ClearRefPoseOverride()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322564)

<a id="sym-1288487"></a>

## USkeletalMeshComponent::ShouldEvaluatePostProcessAnimBP

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2228 · prototype

```
bool USkeletalMeshComponent::ShouldEvaluatePostProcessAnimBP() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322557)

Комментарий исходника

```
Conditions used to gate when post process events happen
```

<a id="sym-1288488"></a>

## USkeletalMeshComponent::ShouldUpdatePostProcessInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2229 · prototype

```
bool USkeletalMeshComponent::ShouldUpdatePostProcessInstance() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322558)

<a id="sym-1288489"></a>

## USkeletalMeshComponent::ShouldPostUpdatePostProcessInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2230 · prototype

```
bool USkeletalMeshComponent::ShouldPostUpdatePostProcessInstance() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322559)

<a id="sym-1288490"></a>

## USkeletalMeshComponent::ShouldEvaluatePostProcessInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2231 · prototype

```
bool USkeletalMeshComponent::ShouldEvaluatePostProcessInstance() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322562)

<a id="sym-1288491"></a>

## USkeletalMeshComponent::UpdateRBJointMotors

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2236 · prototype

```
void USkeletalMeshComponent::UpdateRBJointMotors()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345438)

Комментарий исходника

```
Iterate over each joint in the physics for this mesh, setting its AngularPositionTarget based on the animation information.
```

<a id="sym-1288492"></a>

## USkeletalMeshComponent::PerformAnimationEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2252 · prototype

```
void USkeletalMeshComponent::PerformAnimationEvaluation(const USkeletalMesh * InSkeletalMesh,UAnimInstance * InAnimInstance,TArray<FTransform> & OutSpaceBases,TArray<FTransform> & OutBoneSpaceTransforms,FVector & OutRootBoneTranslation,FBlendedHeapCurve & OutCurve,UE::Anim::FMeshAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322436)

<a id="sym-1288493"></a>

## USkeletalMeshComponent::PerformAnimationEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2255 · prototype

```
void USkeletalMeshComponent::PerformAnimationEvaluation(const USkeletalMesh * InSkeletalMesh,UAnimInstance * InAnimInstance,TArray<FTransform> & OutSpaceBases,TArray<FTransform> & OutBoneSpaceTransforms,FVector & OutRootBoneTranslation,FBlendedHeapCurve & OutCurve)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322437)

<a id="sym-1288494"></a>

## USkeletalMeshComponent::PerformAnimationProcessing

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2258 · prototype

```
void USkeletalMeshComponent::PerformAnimationProcessing(const USkeletalMesh * InSkeletalMesh,UAnimInstance * InAnimInstance,bool bInDoEvaluation,bool bInForceRefPose,TArray<FTransform> & OutSpaceBases,TArray<FTransform> & OutBoneSpaceTransforms,FVector & OutRootBoneTranslation,FBlendedHeapCurve & OutCurve,UE::Anim::FMeshAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322438)

<a id="sym-1288495"></a>

## USkeletalMeshComponent::PerformAnimationProcessing

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2261 · prototype

```
void USkeletalMeshComponent::PerformAnimationProcessing(const USkeletalMesh * InSkeletalMesh,UAnimInstance * InAnimInstance,bool bInDoEvaluation,TArray<FTransform> & OutSpaceBases,TArray<FTransform> & OutBoneSpaceTransforms,FVector & OutRootBoneTranslation,FBlendedHeapCurve & OutCurve,UE::Anim::FMeshAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322439)

<a id="sym-1288496"></a>

## USkeletalMeshComponent::EvaluatePostProcessMeshInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2266 · prototype

```
void USkeletalMeshComponent::EvaluatePostProcessMeshInstance(TArray<FTransform> & OutBoneSpaceTransforms,FCompactPose & InOutPose,FBlendedHeapCurve & OutCurve,const USkeletalMesh * InSkeletalMesh,FVector & OutRootBoneTranslation,UE::Anim::FHeapAttributeContainer & OutAttributes,bool bInForceRefPose) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322441)

Комментарий исходника

```
Evaluates the post process instance from the skeletal mesh this component is using.
```

<a id="sym-1288497"></a>

## USkeletalMeshComponent::EvaluatePostProcessMeshInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2269 · prototype

```
void USkeletalMeshComponent::EvaluatePostProcessMeshInstance(TArray<FTransform> & OutBoneSpaceTransforms,FCompactPose & InOutPose,FBlendedHeapCurve & OutCurve,const USkeletalMesh * InSkeletalMesh,FVector & OutRootBoneTranslation,UE::Anim::FHeapAttributeContainer & OutAttributes) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322440)

<a id="sym-1288498"></a>

## USkeletalMeshComponent::PostAnimEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2271 · prototype

```
void USkeletalMeshComponent::PostAnimEvaluation(FAnimationEvaluationContext & EvaluationContext)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322459)

<a id="sym-1288499"></a>

## USkeletalMeshComponent::InitCollisionRelationships

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2274 · prototype

```
void USkeletalMeshComponent::InitCollisionRelationships()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350942)

<a id="sym-1288500"></a>

## USkeletalMeshComponent::TermCollisionRelationships

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2277 · prototype

```
void USkeletalMeshComponent::TermCollisionRelationships()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350944)

<a id="sym-1288501"></a>

## USkeletalMeshComponent::BlendPhysicsBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2285 · function

```
void USkeletalMeshComponent::BlendPhysicsBones(TArray<FBoneIndexType> & Bones)
```

Передаёт управление PerformBlendPhysicsBones с аргументами Bones, AnimEvaluationContext.BoneSpaceTransforms, AnimEvaluationContext.BoneSpaceTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 2285–2288

```
2287 Вызывает PerformBlendPhysicsBones(Bones, AnimEvaluationContext.BoneSpaceTransforms, AnimEvaluationContext.BoneSpaceTransforms)
```

<a id="sym-1288502"></a>

## USkeletalMeshComponent::BlendInPhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2293 · function

```
void USkeletalMeshComponent::BlendInPhysics(FTickFunction & ThisTickFunction)
```

Передаёт управление BlendInPhysicsInternal с аргументами ThisTickFunction. Сам вызов записан как отдельная инструкция.

AST · строки 2293–2293

```
2293 Вызывает BlendInPhysicsInternal(ThisTickFunction)
```

<a id="sym-1288503"></a>

## USkeletalMeshComponent::InitArticulated

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2300 · prototype

```
void USkeletalMeshComponent::InitArticulated(FPhysScene * PhysScene)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350947)

Комментарий исходника

```
Initialize PhysicsAssetInstance for the physicsAsset 

@param	PhysScene	Physics Scene
```

<a id="sym-1288504"></a>

## USkeletalMeshComponent::InstantiatePhysicsAsset

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2303 · prototype

```
void USkeletalMeshComponent::InstantiatePhysicsAsset(const UPhysicsAsset & PhysAsset,const FVector & Scale3D,TArray<FBodyInstance * > & OutBodies,TArray<FConstraintInstance * > & OutConstraints,FPhysScene * PhysScene=nullptr,USkeletalMeshComponent * OwningComponent=nullptr,int32 UseRootBodyIndex=INDEX_NONE,const FPhysicsAggregateHandle & UseAggregate=FPhysicsAggregateHandle ()) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350948)

Комментарий исходника

```
Instantiates bodies given a physics asset. Typically you should call InitArticulated unless you are planning to do something special with the bodies. The Created bodies and constraints are owned by the calling code and must be freed when necessary.
```

<a id="sym-1288505"></a>

## USkeletalMeshComponent::InstantiatePhysicsAssetBodies

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2306 · prototype

```
void USkeletalMeshComponent::InstantiatePhysicsAssetBodies(const UPhysicsAsset & PhysAsset,TArray<FBodyInstance * > & OutBodies,FPhysScene * PhysScene=nullptr,USkeletalMeshComponent * OwningComponent=nullptr,int32 UseRootBodyIndex=INDEX_NONE,const FPhysicsAggregateHandle & UseAggregate=FPhysicsAggregateHandle ()) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350950)

Комментарий исходника

```
Instantiates only the bodies given a physics asset, not the constraints. The Created bodies are owned by the calling code and must be freed when necessary.
```

<a id="sym-1288506"></a>

## USkeletalMeshComponent::InstantiatePhysicsAssetBodiesRefPose

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2309 · prototype

```
void USkeletalMeshComponent::InstantiatePhysicsAssetBodiesRefPose(const UPhysicsAsset & PhysAsset,TArray<FBodyInstance * > & OutBodies,FPhysScene * PhysScene=nullptr,USkeletalMeshComponent * OwningComponent=nullptr,int32 UseRootBodyIndex=INDEX_NONE,const FPhysicsAggregateHandle & UseAggregate=FPhysicsAggregateHandle ()) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350952)

Комментарий исходника

```
Instantiates only the bodies given a physics asset, not the constraints. Instead of reading the current component state, this reads the ref-pose from the reference skeleton of the mesh. Useful if trying to create bodies to be used during any evaluation work. The Created bodies are owned by the calling code and must be freed when necessary.
```

<a id="sym-1288507"></a>

## USkeletalMeshComponent::InstantiatePhysicsAssetRefPose

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2312 · prototype

```
void USkeletalMeshComponent::InstantiatePhysicsAssetRefPose(const UPhysicsAsset & PhysAsset,const FVector & Scale3D,TArray<FBodyInstance * > & OutBodies,TArray<FConstraintInstance * > & OutConstraints,FPhysScene * PhysScene=nullptr,USkeletalMeshComponent * OwningComponent=nullptr,int32 UseRootBodyIndex=INDEX_NONE,const FPhysicsAggregateHandle & UseAggregate=FPhysicsAggregateHandle (),bool bCreateBodiesInRefPose=false) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350954)

Комментарий исходника

```
Instantiates bodies given a physics asset like InstantiatePhysicsAsset but instead of reading the current component state, this reads the ref-pose from the reference skeleton of the mesh. Useful if trying to create bodies to be used during any evaluation work
```

<a id="sym-1288508"></a>

## USkeletalMeshComponent::TermArticulated

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2315 · prototype

```
void USkeletalMeshComponent::TermArticulated()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350961)

Комментарий исходника

```
Turn off all physics and remove the instance.
```

<a id="sym-1288509"></a>

## USkeletalMeshComponent::FindRootBodyIndex

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2318 · prototype

```
int32 USkeletalMeshComponent::FindRootBodyIndex() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350946)

Комментарий исходника

```
Find the root body index
```

<a id="sym-1288510"></a>

## USkeletalMeshComponent::TermBodiesBelow

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2322 · prototype

```
void USkeletalMeshComponent::TermBodiesBelow(FName ParentBoneName)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350971)

Комментарий исходника

```
Terminate physics on all bodies below the named bone, effectively disabling collision forever. If you terminate, you won't be able to re-init later.
```

<a id="sym-1288511"></a>

## USkeletalMeshComponent::FindConstraintInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2325 · prototype

```
FConstraintInstance * USkeletalMeshComponent::FindConstraintInstance(FName ConName)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351002)

Комментарий исходника

```
Find instance of the constraint that matches the name supplied.
```

<a id="sym-1288512"></a>

## USkeletalMeshComponent::GetConstraintInstanceByIndex

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2328 · prototype

```
FConstraintInstance * USkeletalMeshComponent::GetConstraintInstanceByIndex(uint32 Index)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351003)

Комментарий исходника

```
get instance of the constraint that matches the index .
```

<a id="sym-1288513"></a>

## USkeletalMeshComponent::GetTotalMassBelowBone

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2331 · prototype

```
float USkeletalMeshComponent::GetTotalMassBelowBone(FName InBoneName)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350972)

Комментарий исходника

```
Utility which returns total mass of all bones below the supplied one in the hierarchy (including this one).
```

<a id="sym-1288514"></a>

## USkeletalMeshComponent::SetCollisionObjectType

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2334 · prototype

```
void USkeletalMeshComponent::SetCollisionObjectType(ECollisionChannel Channel)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350975)

Комментарий исходника

```
Set the collision object type on the skeletal mesh
```

<a id="sym-1288515"></a>

## USkeletalMeshComponent::SetAllBodiesCollisionObjectType

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2337 · prototype

```
void USkeletalMeshComponent::SetAllBodiesCollisionObjectType(ECollisionChannel NewChannel)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350976)

Комментарий исходника

```
Set the movement channel of all bodies
```

<a id="sym-1288516"></a>

## USkeletalMeshComponent::SetAllBodiesNotifyRigidBodyCollision

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2340 · prototype

```
void USkeletalMeshComponent::SetAllBodiesNotifyRigidBodyCollision(bool bNewNotifyRigidBodyCollision)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350977)

Комментарий исходника

```
Set the rigid body notification state for all bodies.
```

<a id="sym-1288517"></a>

## USkeletalMeshComponent::SetAllBodiesSimulatePhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2344 · prototype

```
void USkeletalMeshComponent::SetAllBodiesSimulatePhysics(bool bNewSimulate)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350974)

Комментарий исходника

```
Set bSimulatePhysics to true for all bone bodies. Does not change the component bSimulatePhysics flag.
```

<a id="sym-1288518"></a>

## USkeletalMeshComponent::SetPhysicsBlendWeight

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2353 · prototype

```
void USkeletalMeshComponent::SetPhysicsBlendWeight(float PhysicsBlendWeight)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350996)

Комментарий исходника

```
This is global set up for setting physics blend weight
This does multiple things automatically
If PhysicsBlendWeight == 1.f, it will enable Simulation, and if PhysicsBlendWeight == 0.f, it will disable Simulation. 
Also it will respect each body's setup, so if the body is fixed, it won't simulate. Vice versa
So if you'd like all bodies to change manually, do not use this function, but SetAllBodiesPhysicsBlendWeight
```

<a id="sym-1288519"></a>

## USkeletalMeshComponent::SetEnablePhysicsBlending

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2357 · prototype

```
void USkeletalMeshComponent::SetEnablePhysicsBlending(bool bNewBlendPhysics)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350995)

Комментарий исходника

```
Disable physics blending of bones *
```

<a id="sym-1288520"></a>

## USkeletalMeshComponent::SetAllBodiesBelowPhysicsDisabled

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2365 · prototype

```
void USkeletalMeshComponent::SetAllBodiesBelowPhysicsDisabled(const FName & InBoneName,bool bDisabled,bool bIncludeSelf=true)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350978)

Комментарий исходника

```
[WARNING: Chaos Only] 
Set all of the bones below passed in bone to be disabled or not for the associated physics solver 
Bodies will not be colliding or be part of the physics simulation. 
This is different from SetAllBodiesBelowSimulatePhysics that changes bodies to Kinematic/simulated
```

<a id="sym-1288521"></a>

## USkeletalMeshComponent::SetAllBodiesBelowLinearVelocity

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2369 · prototype

```
void USkeletalMeshComponent::SetAllBodiesBelowLinearVelocity(const FName & InBoneName,const FVector & LinearVelocity,bool bIncludeSelf=true)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350980)

Комментарий исходника

```
set the linear velocity of the child bodies to match that of the given parent bone
```

<a id="sym-1288522"></a>

## USkeletalMeshComponent::GetBoneLinearVelocity

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2372 · prototype

```
FVector USkeletalMeshComponent::GetBoneLinearVelocity(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350982)

<a id="sym-1288523"></a>

## USkeletalMeshComponent::SetAllBodiesBelowSimulatePhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2376 · prototype

```
void USkeletalMeshComponent::SetAllBodiesBelowSimulatePhysics(const FName & InBoneName,bool bNewSimulate,bool bIncludeSelf=true)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350983)

Комментарий исходника

```
Set all of the bones below passed in bone to be simulated
```

<a id="sym-1288524"></a>

## USkeletalMeshComponent::SetBodySimulatePhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2380 · prototype

```
void USkeletalMeshComponent::SetBodySimulatePhysics(const FName & InBoneName,bool bSimulate)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350985)

Комментарий исходника

```
Set a single bone to be simulated (or not)
```

<a id="sym-1288525"></a>

## USkeletalMeshComponent::ResetAllBodiesSimulatePhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2384 · prototype

```
void USkeletalMeshComponent::ResetAllBodiesSimulatePhysics()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350994)

Комментарий исходника

```
Allows you to reset bodies Simulate state based on where bUsePhysics is set to true in the BodySetup.
```

<a id="sym-1288526"></a>

## USkeletalMeshComponent::SetAllBodiesPhysicsBlendWeight

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2387 · prototype

```
void USkeletalMeshComponent::SetAllBodiesPhysicsBlendWeight(float PhysicsBlendWeight,bool bSkipCustomPhysicsType=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350997)

<a id="sym-1288527"></a>

## USkeletalMeshComponent::SetAllBodiesBelowPhysicsBlendWeight

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2391 · prototype

```
void USkeletalMeshComponent::SetAllBodiesBelowPhysicsBlendWeight(const FName & InBoneName,float PhysicsBlendWeight,bool bSkipCustomPhysicsType=false,bool bIncludeSelf=true)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350998)

Комментарий исходника

```
Set all of the bones below passed in bone to be simulated
```

<a id="sym-1288528"></a>

## USkeletalMeshComponent::AccumulateAllBodiesBelowPhysicsBlendWeight

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2395 · prototype

```
void USkeletalMeshComponent::AccumulateAllBodiesBelowPhysicsBlendWeight(const FName & InBoneName,float AddPhysicsBlendWeight,bool bSkipCustomPhysicsType=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1351000)

Комментарий исходника

```
Accumulate AddPhysicsBlendWeight to physics blendweight for all of the bones below passed in bone to be simulated
```

<a id="sym-1288529"></a>

## USkeletalMeshComponent::SetAllMotorsAngularPositionDrive

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2399 · prototype

```
void USkeletalMeshComponent::SetAllMotorsAngularPositionDrive(bool bEnableSwingDrive,bool bEnableTwistDrive,bool bSkipCustomPhysicsType=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350986)

Комментарий исходника

```
Enable or Disable AngularPositionDrive. If motor is in SLERP mode it will be turned on if either bEnableSwingDrive OR bEnableTwistDrive are enabled. In Twist and Swing mode the twist and the swing can be controlled individually.
```

<a id="sym-1288530"></a>

## USkeletalMeshComponent::SetAllMotorsAngularVelocityDrive

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2403 · prototype

```
void USkeletalMeshComponent::SetAllMotorsAngularVelocityDrive(bool bEnableSwingDrive,bool bEnableTwistDrive,bool bSkipCustomPhysicsType=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350989)

Комментарий исходника

```
Enable or Disable AngularVelocityDrive. If motor is in SLERP mode it will be turned on if either bEnableSwingDrive OR bEnableTwistDrive are enabled. In Twist and Swing mode the twist and the swing can be controlled individually.
```

<a id="sym-1288531"></a>

## USkeletalMeshComponent::SetAllMotorsAngularDriveParams

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2407 · prototype

```
void USkeletalMeshComponent::SetAllMotorsAngularDriveParams(float InSpring,float InDamping,float InForceLimit,bool bSkipCustomPhysicsType=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350993)

Комментарий исходника

```
Set Angular Drive motors params for all constraint instances
```

<a id="sym-1288532"></a>

## USkeletalMeshComponent::SetConstraintProfile

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2411 · prototype

```
void USkeletalMeshComponent::SetConstraintProfile(FName JointName,FName ProfileName,bool bDefaultIfNotFound=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350990)

Комментарий исходника

```
Sets the constraint profile properties (limits, motors, etc...) to match the constraint profile as defined in the physics asset. If profile name is not found the joint is set to use the default constraint profile.
```

<a id="sym-1288533"></a>

## USkeletalMeshComponent::SetConstraintProfileForAll

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2415 · prototype

```
void USkeletalMeshComponent::SetConstraintProfileForAll(FName ProfileName,bool bDefaultIfNotFound=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350991)

Комментарий исходника

```
Sets the constraint profile properties (limits, motors, etc...) to match the constraint profile as defined in the physics asset for all constraints. If profile name is not found the joint is set to use the default constraint profile.
```

<a id="sym-1288534"></a>

## USkeletalMeshComponent::GetConstraintProfilePropertiesOrDefault

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2422 · prototype

```
bool USkeletalMeshComponent::GetConstraintProfilePropertiesOrDefault(FConstraintProfileProperties & OutProperties,FName JointName,FName ProfileName)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350992)

Комментарий исходника

```
Gets the constraint profile properties that a joint drive would adopt if it were set to 
the given constraint profile. The default will be returned if an empty or invalid profile name 
is passed in. Returns true if the successful, or false if the joint can't be found.
```

<a id="sym-1288535"></a>

## USkeletalMeshComponent::SetNamedMotorsAngularPositionDrive

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2425 · prototype

```
void USkeletalMeshComponent::SetNamedMotorsAngularPositionDrive(bool bEnableSwingDrive,bool bEnableTwistDrive,const TArray<FName> & BoneNames,bool bSetOtherBodiesToComplement=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350987)

Комментарий исходника

```
Enable or Disable AngularPositionDrive based on a list of bone names. If motor is in SLERP mode it will be turned on/off if either bEnableSwingDrive OR bEnableTwistDrive are enabled.
```

<a id="sym-1288536"></a>

## USkeletalMeshComponent::SetNamedMotorsAngularVelocityDrive

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2428 · prototype

```
void USkeletalMeshComponent::SetNamedMotorsAngularVelocityDrive(bool bEnableSwingDrive,bool bEnableTwistDrive,const TArray<FName> & BoneNames,bool bSetOtherBodiesToComplement=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350988)

Комментарий исходника

```
Enable or Disable AngularVelocityDrive based on a list of bone names. If motor is in SLERP mode it will be turned on/off if either bEnableSwingDrive OR bEnableTwistDrive are enabled.
```

<a id="sym-1288537"></a>

## USkeletalMeshComponent::GetWeldedBodies

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2430 · prototype

```
void USkeletalMeshComponent::GetWeldedBodies(TArray<FBodyInstance * > & OutWeldedBodies,TArray<FName> & OutChildrenLabels,bool bIncludingAutoWeld=false)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351022)

<a id="sym-1288538"></a>

## USkeletalMeshComponent::ForEachBodyBelow

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2433 · prototype

```
int32 USkeletalMeshComponent::ForEachBodyBelow(FName BoneName,bool bIncludeSelf,bool bSkipCustomType,TFunctionRef<void (FBodyInstance *)> Func)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351023)

Комментарий исходника

```
Iterates over all bodies below and executes Func. Returns number of bodies found
```

<a id="sym-1288539"></a>

## USkeletalMeshComponent::SetForceRefPose

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2440 · prototype

```
void USkeletalMeshComponent::SetForceRefPose(bool bNewForceRefPose)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322467)

Комментарий исходника

```
Change whether to force mesh into ref pose (and use cheaper vertex shader) 

@param	bNewForceRefPose	true if it would like to force ref pose
```

<a id="sym-1288540"></a>

## USkeletalMeshComponent::UpdateHasValidBodies

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2443 · prototype

```
void USkeletalMeshComponent::UpdateHasValidBodies()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351035)

Комментарий исходника

```
Update bHasValidBodies flag
```

<a id="sym-1288541"></a>

## USkeletalMeshComponent::UpdateBoneBodyMapping

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2446 · prototype

```
void USkeletalMeshComponent::UpdateBoneBodyMapping()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351036)

Комментарий исходника

```
Update the bone mapping on each body instance. This is useful when changing skeletal mesh without recreating bodies
```

<a id="sym-1288542"></a>

## USkeletalMeshComponent::InitSkelControls

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2451 · prototype

```
void USkeletalMeshComponent::InitSkelControls()
```

Комментарий исходника

```
Initialize SkelControls
```

<a id="sym-1288543"></a>

## USkeletalMeshComponent::FindConstraintIndex

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2459 · prototype

```
int32 USkeletalMeshComponent::FindConstraintIndex(FName ConstraintName)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351018)

Комментарий исходника

```
Find Constraint Index from the name

@param	ConstraintName	Joint Name of constraint to look for
@return	Constraint Index
```

<a id="sym-1288544"></a>

## USkeletalMeshComponent::FindConstraintBoneName

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2468 · prototype

```
FName USkeletalMeshComponent::FindConstraintBoneName(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351019)

Комментарий исходника

```
Find Constraint Name from index

@param	ConstraintIndex	Index of constraint to look for
@return	Constraint Joint Name
```

<a id="sym-1288545"></a>

## USkeletalMeshComponent::UpdateKinematicBonesToAnim

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2478 · prototype

```
void USkeletalMeshComponent::UpdateKinematicBonesToAnim(const TArray<FTransform> & InComponentSpaceTransforms,ETeleportType Teleport,bool bNeedsSkinning,EAllowKinematicDeferral DeferralAllowed=EAllowKinematicDeferral::AllowDeferral)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345436)

Комментарий исходника

```
Iterate over each physics body in the physics for this mesh, and for each 'kinematic' (ie fixed or default if owner isn't simulating) one, update its
transform based on the animated transform. This update is also done for simulating bodies if a teleport is being requested. 
@param	InComponentSpaceTransforms	Array of bone transforms in component space
@param	Teleport					Whether movement is a 'teleport' (ie infers no physics velocity, but moves simulating bodies) or not
@param	bNeedsSkinning				Whether we may need  to send new triangle data for per-poly skeletal mesh collision
@param	AllowDeferral				Whether we can defer actual update of bodies (if 'physics only' collision)
```

<a id="sym-1288546"></a>

## USkeletalMeshComponent::UpdateMeshForBrokenConstraints

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2484 · prototype

```
void USkeletalMeshComponent::UpdateMeshForBrokenConstraints()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351017)

Комментарий исходника

```
Look up all bodies for broken constraints.
Makes sure child bodies of a broken constraints are not fixed and using bone springs, and child joints not motorized.
```

<a id="sym-1288547"></a>

## USkeletalMeshComponent::NotifySkelControlBeyondLimit

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2489 · prototype

```
void USkeletalMeshComponent::NotifySkelControlBeyondLimit(class USkelControlLookAt * LookAt)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322493)

Комментарий исходника

```
Notifier when look at control goes beyond of limit - candidate for delegate
```

<a id="sym-1288548"></a>

## USkeletalMeshComponent::BreakConstraint

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2499 · prototype

```
void USkeletalMeshComponent::BreakConstraint(FVector Impulse,FVector HitLocation,FName InBoneName)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351031)

Комментарий исходника

```
Break a constraint off a Gore mesh. 

@param	Impulse	vector of impulse
@param	HitLocation	location of the hit
@param	InBoneName	Name of bone to break constraint for
```

<a id="sym-1288549"></a>

## USkeletalMeshComponent::GetConstraintByName

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2506 · prototype

```
FConstraintInstanceAccessor USkeletalMeshComponent::GetConstraintByName(FName ConstraintName,bool bIncludesTerminated)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351028)

Комментарий исходника

```
Gets a constraint by its name 
@param ConstraintName		name of the constraint
@param IncludesTerminated whether or not to return a terminated constraint
```

<a id="sym-1288550"></a>

## USkeletalMeshComponent::GetConstraints

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2513 · prototype

```
void USkeletalMeshComponent::GetConstraints(bool bIncludesTerminated,TArray<FConstraintInstanceAccessor> & OutConstraints)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351029)

Комментарий исходника

```
Gets all the constraints
@param IncludesTerminated whether or not to return terminated constraints
@param OutConstraints returned list of constraints matching the parameters
```

<a id="sym-1288551"></a>

## USkeletalMeshComponent::GetConstraintsFromBody

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2524 · prototype

```
void USkeletalMeshComponent::GetConstraintsFromBody(FName BodyName,bool bParentConstraints,bool bChildConstraints,bool bIncludesTerminated,TArray<FConstraintInstanceAccessor> & OutConstraints)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351030)

Комментарий исходника

```
Gets all the constraints attached to a body 
@param BodyName name of the body to get the attached constraints from 
@param bParentConstraints return constraints where BodyName is the child of the constraint
@param bChildConstraints return constraints where BodyName is the parent of the constraint
@param bParentConstraints return constraints attached to the parent of the body 
@param IncludesTerminated whether or not to return terminated constraints
@param OutConstraints returned list of constraints matching the parameters
```

<a id="sym-1288552"></a>

## USkeletalMeshComponent::SetAngularLimits

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2533 · prototype

```
void USkeletalMeshComponent::SetAngularLimits(FName InBoneName,float Swing1LimitAngle,float TwistLimitAngle,float Swing2LimitAngle)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351032)

Комментарий исходника

```
Sets the Angular Motion Ranges for a named constraint
 @param InBoneName  Name of bone to adjust constraint ranges for
 @param Swing1LimitAngle	 Size of limit in degrees, 0 means locked, 180 means free
 @param TwistLimitAngle	 Size of limit in degrees, 0 means locked, 180 means free
 @param Swing2LimitAngle	 Size of limit in degrees, 0 means locked, 180 means free
```

<a id="sym-1288553"></a>

## USkeletalMeshComponent::GetCurrentJointAngles

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2542 · prototype

```
void USkeletalMeshComponent::GetCurrentJointAngles(FName InBoneName,float & Swing1Angle,float & TwistAngle,float & Swing2Angle)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351033)

Комментарий исходника

```
Gets the current Angular state for a named bone constraint 
 @param InBoneName  Name of bone to get constraint ranges for
 @param Swing1Angle current angular state of the constraint
 @param TwistAngle  current angular state of the constraint
 @param Swing2Angle current angular state of the constraint
```

<a id="sym-1288554"></a>

## USkeletalMeshComponent::GetClosestCollidingRigidBodyLocation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2550 · prototype

```
FVector USkeletalMeshComponent::GetClosestCollidingRigidBodyLocation(const FVector & TestLocation) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322501)

Комментарий исходника

```
iterates through all bodies in our PhysicsAsset and returns the location of the closest bone associated
with a body that has collision enabled.
@param TestLocation - location to check against
@return location of closest colliding rigidbody, or TestLocation if there were no bodies to test
```

<a id="sym-1288555"></a>

## USkeletalMeshComponent::ApplyDeltaToAllPhysicsTransforms

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2553 · prototype

```
void USkeletalMeshComponent::ApplyDeltaToAllPhysicsTransforms(const FVector & DeltaLocation,const FQuat & DeltaRotation)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350936)

Комментарий исходника

```
Set physics transforms for all bodies
```

<a id="sym-1288556"></a>

## USkeletalMeshComponent::RecreateClothingActors

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2557 · prototype

```
void USkeletalMeshComponent::RecreateClothingActors()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351058)

Комментарий исходника

```
Destroys and recreates the clothing actors in the current simulation
```

<a id="sym-1288557"></a>

## USkeletalMeshComponent::AddClothingBounds

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2560 · prototype

```
void USkeletalMeshComponent::AddClothingBounds(FBoxSphereBounds & InOutBounds,const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351057)

Комментарий исходника

```
Given bounds InOutBounds, expand them to also enclose the clothing simulation mesh
```

<a id="sym-1288558"></a>

## USkeletalMeshComponent::CheckClothTeleport

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2563 · prototype

```
void USkeletalMeshComponent::CheckClothTeleport()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351077)

Комментарий исходника

```
Check linear and angular thresholds for clothing teleport
```

<a id="sym-1288559"></a>

## USkeletalMeshComponent::UpdateClothStateAndSimulate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2566 · prototype

```
void USkeletalMeshComponent::UpdateClothStateAndSimulate(float DeltaTime,FTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351094)

Комментарий исходника

```
Update the clothing simulation state and trigger the simulation task
```

<a id="sym-1288560"></a>

## USkeletalMeshComponent::UpdateClothTransform

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2572 · prototype

```
void USkeletalMeshComponent::UpdateClothTransform(ETeleportType TeleportType)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351075)

Комментарий исходника

```
Updates cloth collision outside the cloth asset (environment collision, child collision, etc...)
Should be called when scene changes or world position changes
```

<a id="sym-1288561"></a>

## USkeletalMeshComponent::UpdateRigidBodyScaling

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2575 · prototype

```
void USkeletalMeshComponent::UpdateRigidBodyScaling(ETeleportType TeleportType)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351076)

Комментарий исходника

```
Update rigid body scaling when the actor is set with a new uniform scale.
```

<a id="sym-1288562"></a>

## USkeletalMeshComponent::UpdateClothTransform

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2578 · function

```
void USkeletalMeshComponent::UpdateClothTransform()
```

Передаёт управление UpdateClothTransform с аргументами ETeleportType::None. Сам вызов записан как отдельная инструкция.

AST · строки 2578–2578

```
2578 Вызывает UpdateClothTransform(ETeleportType::None)
```

<a id="sym-1288563"></a>

## USkeletalMeshComponent::UpdateClothCollision

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2584 · prototype

```
void USkeletalMeshComponent::UpdateClothCollision()
```

Комментарий исходника

```
Updates cloth collision inside the cloth asset (from a physics asset).
Should be called when the physics asset changes and the effects are needed straight away.
```

<a id="sym-1288564"></a>

## USkeletalMeshComponent::GetClothSimulatedPosition_GameThread

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2587 · prototype

```
bool USkeletalMeshComponent::GetClothSimulatedPosition_GameThread(const FGuid & AssetGuid,int32 VertexIndex,FVector & OutSimulPos) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351095)

Комментарий исходника

```
if the vertex index is valid for simulated vertices, returns the position in world space
```

<a id="sym-1288565"></a>

## USkeletalMeshComponent::GetClothCollisionSources

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2589 · function

```
const TArray<FClothCollisionSource> & USkeletalMeshComponent::GetClothCollisionSources() const
```

Границы Ctags · строки 2589–2589

```
2589 Возвращает ClothCollisionSources
```

<a id="sym-1288566"></a>

## USkeletalMeshComponent::AddClothCollisionSource

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2599 · prototype

```
void USkeletalMeshComponent::AddClothCollisionSource(USkeletalMeshComponent * InSourceComponent,UPhysicsAsset * InSourcePhysicsAsset)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351066)

Комментарий исходника

```
Add a collision source for the cloth on this component.
Each cloth tick, the collision defined by the physics asset, transformed by the bones in the source
component, will be applied to cloth.
@param	InSourceComponent		The component to extract collision transforms from
@param	InSourcePhysicsAsset	The physics asset that defines the collision primitives (that will be transformed by InSourceComponent's bones)
```

<a id="sym-1288567"></a>

## USkeletalMeshComponent::RemoveClothCollisionSources

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2603 · prototype

```
void USkeletalMeshComponent::RemoveClothCollisionSources(USkeletalMeshComponent * InSourceComponent)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351068)

Комментарий исходника

```
Remove a cloth collision source defined by a component
```

<a id="sym-1288568"></a>

## USkeletalMeshComponent::RemoveClothCollisionSource

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2607 · function

```
void USkeletalMeshComponent::RemoveClothCollisionSource(USkeletalMeshComponent * InSourceComponent)
```

Передаёт управление RemoveClothCollisionSources с аргументами InSourceComponent. Сам вызов записан как отдельная инструкция.

AST · строки 2607–2610

```
2609 Вызывает RemoveClothCollisionSources(InSourceComponent)
```

<a id="sym-1288569"></a>

## USkeletalMeshComponent::RemoveClothCollisionSource

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2614 · prototype

```
void USkeletalMeshComponent::RemoveClothCollisionSource(USkeletalMeshComponent * InSourceComponent,UPhysicsAsset * InSourcePhysicsAsset)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351070)

Комментарий исходника

```
Remove a cloth collision source defined by both a component and a physics asset
```

<a id="sym-1288570"></a>

## USkeletalMeshComponent::ResetClothCollisionSources

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2618 · prototype

```
void USkeletalMeshComponent::ResetClothCollisionSources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351072)

Комментарий исходника

```
Remove all cloth collision sources
```

<a id="sym-1288571"></a>

## USkeletalMeshComponent::CopyClothCollisionSources

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2624 · prototype

```
void USkeletalMeshComponent::CopyClothCollisionSources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351064)

Комментарий исходника

```
copy cloth collision sources to this, where parent means components above it in the hierarchy
```

<a id="sym-1288572"></a>

## USkeletalMeshComponent::ProcessClothCollisionWithEnvironment

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2626 · prototype

```
void USkeletalMeshComponent::ProcessClothCollisionWithEnvironment()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351065)

<a id="sym-1288573"></a>

## USkeletalMeshComponent::CopyClothCollisionsToChildren

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2630 · function

```
void USkeletalMeshComponent::CopyClothCollisionsToChildren()
```

AST · строки 2630–2630

```
2630 Пустое тело функции.
```

<a id="sym-1288574"></a>

## USkeletalMeshComponent::CopyChildrenClothCollisionsToParent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2634 · function

```
void USkeletalMeshComponent::CopyChildrenClothCollisionsToParent()
```

AST · строки 2634–2634

```
2634 Пустое тело функции.
```

<a id="sym-1288575"></a>

## USkeletalMeshComponent::FindClothCollisions

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2638 · function

```
void USkeletalMeshComponent::FindClothCollisions(FClothCollisionData & OutCollisions) const
```

AST · строки 2638–2638

```
2638 Пустое тело функции.
```

<a id="sym-1288576"></a>

## USkeletalMeshComponent::IsAnimBlueprintInstanced

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2643 · prototype

```
bool USkeletalMeshComponent::IsAnimBlueprintInstanced() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322383)

<a id="sym-1288577"></a>

## USkeletalMeshComponent::ClearAnimScriptInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2644 · prototype

```
void USkeletalMeshComponent::ClearAnimScriptInstance()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322394)

<a id="sym-1288578"></a>

## USkeletalMeshComponent::ClearCachedAnimProperties

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2647 · prototype

```
void USkeletalMeshComponent::ClearCachedAnimProperties()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322395)

Комментарий исходника

```
Clear cached animation data generated for URO during evaluation
```

<a id="sym-1288579"></a>

## USkeletalMeshComponent::NeedToSpawnAnimScriptInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2650 · prototype

```
bool USkeletalMeshComponent::NeedToSpawnAnimScriptInstance() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322381)

<a id="sym-1288580"></a>

## USkeletalMeshComponent::NeedToSpawnPostPhysicsInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2651 · prototype

```
bool USkeletalMeshComponent::NeedToSpawnPostPhysicsInstance(bool bForceReinit) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322382)

<a id="sym-1288581"></a>

## USkeletalMeshComponent::ShouldBlendPhysicsBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2653 · prototype

```
bool USkeletalMeshComponent::ShouldBlendPhysicsBones() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345431)

<a id="sym-1288582"></a>

## USkeletalMeshComponent::ExtractCollisionsForCloth

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2656 · prototype

```
void USkeletalMeshComponent::ExtractCollisionsForCloth(USkeletalMeshComponent * SourceComponent,UPhysicsAsset * PhysicsAsset,USkeletalMeshComponent * DestClothComponent,FClothCollisionData & OutCollisions,FClothCollisionSource & ClothCollisionSource)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351063)

<a id="sym-1288583"></a>

## USkeletalMeshComponent::OnSyncComponentToRBPhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2659 · function

```
void USkeletalMeshComponent::OnSyncComponentToRBPhysics()
```

AST · строки 2659–2659

```
2659 Пустое тело функции.
```

<a id="sym-1288584"></a>

## USkeletalMeshComponent::OnClearAnimScriptInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2665 · function

```
void USkeletalMeshComponent::OnClearAnimScriptInstance()
```

Границы Ctags · строки 2665–2665

```
2665 Пустое тело функции.
```

<a id="sym-1288585"></a>

## USkeletalMeshComponent::EndPhysicsTickComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2670 · prototype

```
void USkeletalMeshComponent::EndPhysicsTickComponent(FSkeletalMeshComponentEndPhysicsTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351073)

Комментарий исходника

```
Update systems after physics sim is done
```

<a id="sym-1288586"></a>

## USkeletalMeshComponent::EvaluateAnimation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2673 · prototype

```
void USkeletalMeshComponent::EvaluateAnimation(const USkeletalMesh * InSkeletalMesh,UAnimInstance * InAnimInstance,bool bInForceRefPose,FVector & OutRootBoneTranslation,FBlendedHeapCurve & OutCurve,FCompactPose & OutPose,UE::Anim::FHeapAttributeContainer & OutAttributes) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322433)

Комментарий исходника

```
Evaluate Anim System *
```

<a id="sym-1288587"></a>

## USkeletalMeshComponent::DispatchParallelEvaluationTasks

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2676 · prototype

```
void USkeletalMeshComponent::DispatchParallelEvaluationTasks(FActorComponentTickFunction * TickFunction)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322456)

Комментарий исходника

```
Queues up tasks for parallel update/evaluation, as well as the chained game thread completion task
```

<a id="sym-1288588"></a>

## USkeletalMeshComponent::DoParallelEvaluationTasks_OnGameThread

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2679 · prototype

```
void USkeletalMeshComponent::DoParallelEvaluationTasks_OnGameThread()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322457)

Комментарий исходника

```
Performs parallel eval/update work, but on the game thread
```

<a id="sym-1288589"></a>

## USkeletalMeshComponent::SwapEvaluationContextBuffers

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2682 · prototype

```
void USkeletalMeshComponent::SwapEvaluationContextBuffers()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322455)

Комментарий исходника

```
Swaps buffers into the evaluation context before and after task dispatch
```

<a id="sym-1288590"></a>

## USkeletalMeshComponent::ParallelDuplicateAndInterpolate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2685 · prototype

```
void USkeletalMeshComponent::ParallelDuplicateAndInterpolate(FAnimationEvaluationContext & InAnimEvaluationContext)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322541)

Комментарий исходника

```
Duplicates cached transforms/curves and performs interpolation
```

<a id="sym-1288591"></a>

## USkeletalMeshComponent::DoAnyPhysicsBodiesHaveWeight

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2687 · prototype

```
bool USkeletalMeshComponent::DoAnyPhysicsBodiesHaveWeight() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345432)

<a id="sym-1288592"></a>

## USkeletalMeshComponent::RefreshMorphTargets

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2689 · prototype

```
void USkeletalMeshComponent::RefreshMorphTargets()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322537)

<a id="sym-1288593"></a>

## USkeletalMeshComponent::GetWindForCloth_GameThread

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2691 · prototype

```
void USkeletalMeshComponent::GetWindForCloth_GameThread(FVector & WindVector,float & WindAdaption) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351062)

<a id="sym-1288594"></a>

## USkeletalMeshComponent::InstantiatePhysicsAsset_Internal

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2693 · prototype

```
void USkeletalMeshComponent::InstantiatePhysicsAsset_Internal(const UPhysicsAsset & PhysAsset,const FVector & Scale3D,TArray<FBodyInstance * > & OutBodies,TArray<FConstraintInstance * > & OutConstraints,TFunctionRef<FTransform (int32)> BoneTransformGetter,FPhysScene * PhysScene=nullptr,USkeletalMeshComponent * OwningComponent=nullptr,int32 UseRootBodyIndex=INDEX_NONE,const FPhysicsAggregateHandle & UseAggregate=FPhysicsAggregateHandle ()) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350958)

<a id="sym-1288595"></a>

## USkeletalMeshComponent::InstantiatePhysicsAssetBodies_Internal

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2694 · prototype

```
void USkeletalMeshComponent::InstantiatePhysicsAssetBodies_Internal(const UPhysicsAsset & PhysAsset,TArray<FBodyInstance * > & OutBodies,TFunctionRef<FTransform (int32)> BoneTransformGetter,TMap<FName,FBodyInstance * > * OutNameToBodyMap=nullptr,FPhysScene * PhysScene=nullptr,USkeletalMeshComponent * OwningComponent=nullptr,int32 UseRootBodyIndex=INDEX_NONE,const FPhysicsAggregateHandle & UseAggregate=FPhysicsAggregateHandle ()) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350957)

<a id="sym-1288596"></a>

## USkeletalMeshComponent::ParallelAnimationEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2707 · prototype

```
void USkeletalMeshComponent::ParallelAnimationEvaluation()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322540)

Комментарий исходника

```
Parallel evaluation wrappers
```

<a id="sym-1288597"></a>

## USkeletalMeshComponent::CompleteParallelAnimationEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2708 · prototype

```
void USkeletalMeshComponent::CompleteParallelAnimationEvaluation(bool bDoPostAnimEvaluation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322542)

<a id="sym-1288598"></a>

## USkeletalMeshComponent::IsRunningParallelEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2712 · function

```
bool USkeletalMeshComponent::IsRunningParallelEvaluation() const
```

Возвращает результат IsValidRef с аргументами ParallelAnimationEvaluationTask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2712–2712

```
2712 Возвращает IsValidRef(ParallelAnimationEvaluationTask)
```

<a id="sym-1288599"></a>

## USkeletalMeshComponent::HandleExistingParallelEvaluationTask

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2718 · prototype

```
bool USkeletalMeshComponent::HandleExistingParallelEvaluationTask(bool bBlockOnTask,bool bPerformPostAnimEvaluation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322543)

Комментарий исходника

```
Management function for if we want to do an evaluation but may already be running one
bBlockOnTask - if true and we are currently performing parallel eval we wait for it to finish
bPerformPostAnimEvaluation - if true and we are currently performing parallel eval we call PostAnimEvaluation too
return true if parallel task was running.
```

<a id="sym-1288600"></a>

## USkeletalMeshComponent::ApplyAnimationCurvesToComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2723 · prototype

```
void USkeletalMeshComponent::ApplyAnimationCurvesToComponent(const TMap<FName,float> * InMaterialParameterCurves,const TMap<FName,float> * InAnimationMorphCurves)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322460)

Комментарий исходника

```
Apply animation curves to this component
```

<a id="sym-1288601"></a>

## USkeletalMeshComponent::CanSimulateClothing

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2726 · prototype

```
bool USkeletalMeshComponent::CanSimulateClothing() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322376)

Комментарий исходника

```
Returns whether we're able to run a simulation (ignoring the suspend flag)
```

<a id="sym-1288602"></a>

## USkeletalMeshComponent::DoInstancePreEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2731 · prototype

```
void USkeletalMeshComponent::DoInstancePreEvaluation()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322451)

Комментарий исходника

```
Prep anim instances for evaluation
```

<a id="sym-1288603"></a>

## USkeletalMeshComponent::DoInstancePostEvaluation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2734 · prototype

```
void USkeletalMeshComponent::DoInstancePostEvaluation()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322452)

Комментарий исходника

```
Handle post evaluation on all anim instances
```

<a id="sym-1288604"></a>

## USkeletalMeshComponent::DoInstanceFinalizeAnimation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2737 · prototype

```
void USkeletalMeshComponent::DoInstanceFinalizeAnimation(bool bWasEvaluated)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322453)

Комментарий исходника

```
Handle post animation on all anim instances, whether or not an evaluation took place
```

<a id="sym-1288605"></a>

## USkeletalMeshComponent::ShouldRunClothTick

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2740 · prototype

```
bool USkeletalMeshComponent::ShouldRunClothTick() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322375)

Комментарий исходника

```
Returns whether we need to run the Cloth Tick or not
```

<a id="sym-1288606"></a>

## USkeletalMeshComponent::AddFollowerPoseComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2744 · prototype

```
void USkeletalMeshComponent::AddFollowerPoseComponent(USkinnedMeshComponent * SkinnedMeshComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322576)

Комментарий исходника

```
Override USkinnedMeshComponent
```

<a id="sym-1288607"></a>

## USkeletalMeshComponent::RemoveFollowerPoseComponent

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2745 · prototype

```
void USkeletalMeshComponent::RemoveFollowerPoseComponent(USkinnedMeshComponent * SkinnedMeshComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322577)

<a id="sym-1288608"></a>

## USkeletalMeshComponent::ShouldRunEndPhysicsTick

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2748 · prototype

```
bool USkeletalMeshComponent::ShouldRunEndPhysicsTick() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322373)

Комментарий исходника

```
Returns whether we need to run the Pre Cloth Tick or not
```

<a id="sym-1288609"></a>

## USkeletalMeshComponent::UpdateEndPhysicsTickRegisteredState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2751 · prototype

```
void USkeletalMeshComponent::UpdateEndPhysicsTickRegisteredState()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322374)

Комментарий исходника

```
Handles registering/unregistering the pre cloth tick as it is needed
```

<a id="sym-1288610"></a>

## USkeletalMeshComponent::UpdateClothTickRegisteredState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2754 · prototype

```
void USkeletalMeshComponent::UpdateClothTickRegisteredState()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322377)

Комментарий исходника

```
Handles registering/unregistering the cloth tick as it is needed
```

<a id="sym-1288611"></a>

## USkeletalMeshComponent::UpdateDuringAnimationTickRegisteredState

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2757 · prototype

```
void USkeletalMeshComponent::UpdateDuringAnimationTickRegisteredState()
```

Комментарий исходника

```
Handles registering/unregistering the 'during animation' tick as it is needed
```

<a id="sym-1288612"></a>

## USkeletalMeshComponent::FinalizePoseEvaluationResult

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2760 · prototype

```
void USkeletalMeshComponent::FinalizePoseEvaluationResult(const USkeletalMesh * InMesh,TArray<FTransform> & OutBoneSpaceTransforms,FVector & OutRootBoneTranslation,FCompactPose & InFinalPose) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322378)

Комментарий исходника

```
Finalizes pose to OutBoneSpaceTransforms
```

<a id="sym-1288613"></a>

## USkeletalMeshComponent::FinalizeAttributeEvaluationResults

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2763 · prototype

```
void USkeletalMeshComponent::FinalizeAttributeEvaluationResults(const FBoneContainer & BoneContainer,const UE::Anim::FHeapAttributeContainer & FinalContainer,UE::Anim::FMeshAttributeContainer & OutContainer) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322380)

Комментарий исходника

```
Finalizes attributes (remapping from compact to mesh bone-indices)
```

<a id="sym-1288614"></a>

## USkeletalMeshComponent::BlendInPhysicsInternal

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2767 · prototype

```
void USkeletalMeshComponent::BlendInPhysicsInternal(FTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345433)

<a id="sym-1288615"></a>

## USkeletalMeshComponent::ParallelBlendPhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2771 · function

```
void USkeletalMeshComponent::ParallelBlendPhysics()
```

Передаёт управление PerformBlendPhysicsBones с аргументами RequiredBones, AnimEvaluationContext.ComponentSpaceTransforms, AnimEvaluationContext.BoneSpaceTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 2771–2771

```
2771 Вызывает PerformBlendPhysicsBones(RequiredBones, AnimEvaluationContext.ComponentSpaceTransforms, AnimEvaluationContext.BoneSpaceTransforms)
```

<a id="sym-1288616"></a>

## USkeletalMeshComponent::PerformBlendPhysicsBones

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2774 · prototype

```
void USkeletalMeshComponent::PerformBlendPhysicsBones(const TArray<FBoneIndexType> & InRequiredBones,TArray<FTransform> & InOutComponentSpaceTransforms,TArray<FTransform> & InOutBoneSpaceTransforms)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345429)

Комментарий исходника

```
Blends the simulation output with the component and bone space transforms coming from animation
```

<a id="sym-1288617"></a>

## USkeletalMeshComponent::CompleteParallelBlendPhysics

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2781 · prototype

```
void USkeletalMeshComponent::CompleteParallelBlendPhysics()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345435)

<a id="sym-1288618"></a>

## USkeletalMeshComponent::FinalizeAnimationUpdate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2782 · prototype

```
void USkeletalMeshComponent::FinalizeAnimationUpdate()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345434)

<a id="sym-1288619"></a>

## USkeletalMeshComponent::UpdateClothTransformImp

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2785 · prototype

```
void USkeletalMeshComponent::UpdateClothTransformImp()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351074)

Комментарий исходника

```
See UpdateClothTransform for documentation.
```

<a id="sym-1288620"></a>

## USkeletalMeshComponent::UpdateMorphTargetOverrideCurves

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2822 · prototype

```
void USkeletalMeshComponent::UpdateMorphTargetOverrideCurves()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322419)

Комментарий исходника

```
Update MorphTargetCurves from mesh - these are not animation curves, but SetMorphTarget and similar functions that can set to this mesh component
```

<a id="sym-1288621"></a>

## USkeletalMeshComponent::ResetMorphTargetCurves

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2827 · prototype

```
void USkeletalMeshComponent::ResetMorphTargetCurves()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322418)

Комментарий исходника

```
Reset MorphTarget Curves - Reset all morphtarget curves
```

<a id="sym-1288622"></a>

## USkeletalMeshComponent::ConvertLocalRootMotionToWorld

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2831 · prototype

```
FTransform USkeletalMeshComponent::ConvertLocalRootMotionToWorld(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322520)

Комментарий исходника

```
Take extracted RootMotion and convert it from local space to world space.
```

<a id="sym-1288623"></a>

## USkeletalMeshComponent::ConsumeRootMotion

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2834 · prototype

```
FRootMotionMovementParams USkeletalMeshComponent::ConsumeRootMotion()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322521)

Комментарий исходника

```
Consume and return pending root motion from our internal anim instances (main, sub and post)
```

<a id="sym-1288624"></a>

## USkeletalMeshComponent::ApplyEditedComponentSpaceTransforms

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2838 · prototype

```
void USkeletalMeshComponent::ApplyEditedComponentSpaceTransforms()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322391)

Комментарий исходника

```
Called after modifying Component Space Transforms externally
```

<a id="sym-1288625"></a>

## USkeletalMeshComponent::ConsumeRootMotion_Internal

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2844 · prototype

```
FRootMotionMovementParams USkeletalMeshComponent::ConsumeRootMotion_Internal(float InAlpha)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322523)

Комментарий исходника

```
Consume and return pending root motion from our internal anim instances (main, sub and post)
```

<a id="sym-1288626"></a>

## USkeletalMeshComponent::GetAnimationCurves

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2854 · function

```
const FBlendedHeapCurve & USkeletalMeshComponent::GetAnimationCurves() const
```

Возвращает результат индексирования CurvesArray значением CurrentReadComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа CurvesArray.

Границы Ctags · строки 2854–2854

```
2854 Возвращает CurvesArray[CurrentReadComponentTransforms]
```

<a id="sym-1288627"></a>

## USkeletalMeshComponent::GetEditableAnimationCurves

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2857 · function

```
FBlendedHeapCurve & USkeletalMeshComponent::GetEditableAnimationCurves()
```

Возвращает результат индексирования CurvesArray значением CurrentEditableComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа CurvesArray.

Границы Ctags · строки 2857–2857

```
2857 Возвращает CurvesArray[CurrentEditableComponentTransforms]
```

<a id="sym-1288628"></a>

## USkeletalMeshComponent::GetEditableAnimationCurves

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2858 · function

```
const FBlendedHeapCurve & USkeletalMeshComponent::GetEditableAnimationCurves() const
```

Возвращает результат индексирования CurvesArray значением CurrentEditableComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа CurvesArray.

Границы Ctags · строки 2858–2858

```
2858 Возвращает CurvesArray[CurrentEditableComponentTransforms]
```

<a id="sym-1288629"></a>

## USkeletalMeshComponent::GetEditableCustomAttributes

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2866 · function

```
UE::Anim::FMeshAttributeContainer & USkeletalMeshComponent::GetEditableCustomAttributes()
```

Возвращает результат индексирования AttributesArray значением CurrentEditableComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа AttributesArray.

Границы Ctags · строки 2866–2866

```
2866 Возвращает AttributesArray[CurrentEditableComponentTransforms]
```

<a id="sym-1288630"></a>

## USkeletalMeshComponent::GetCustomAttributes

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2869 · function

```
const UE::Anim::FMeshAttributeContainer & USkeletalMeshComponent::GetCustomAttributes() const
```

Возвращает результат индексирования AttributesArray значением CurrentReadComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа AttributesArray.

Границы Ctags · строки 2869–2869

```
2869 Возвращает AttributesArray[CurrentReadComponentTransforms]
```

<a id="sym-1288631"></a>

## USkeletalMeshComponent::CanHaveStaticMobility

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2872 · function

```
const bool USkeletalMeshComponent::CanHaveStaticMobility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2872–2872

```
2872 Возвращает false
```

<a id="sym-1288632"></a>

## USkeletalMeshComponent::RegisterOnPhysicsCreatedDelegate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2876 · prototype

```
FDelegateHandle USkeletalMeshComponent::RegisterOnPhysicsCreatedDelegate(const FOnSkelMeshPhysicsCreated & Delegate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322565)

Комментарий исходника

```
Register/Unregister for physics state creation callback
```

<a id="sym-1288633"></a>

## USkeletalMeshComponent::UnregisterOnPhysicsCreatedDelegate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2877 · prototype

```
void USkeletalMeshComponent::UnregisterOnPhysicsCreatedDelegate(const FDelegateHandle & DelegateHandle)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322566)

<a id="sym-1288634"></a>

## USkeletalMeshComponent::RegisterOnTeleportDelegate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2880 · prototype

```
FDelegateHandle USkeletalMeshComponent::RegisterOnTeleportDelegate(const FOnSkelMeshTeleported & Delegate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322567)

Комментарий исходника

```
Register/Unregister for teleport callback
```

<a id="sym-1288635"></a>

## USkeletalMeshComponent::UnregisterOnTeleportDelegate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2881 · prototype

```
void USkeletalMeshComponent::UnregisterOnTeleportDelegate(const FDelegateHandle & DelegateHandle)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322568)

<a id="sym-1288636"></a>

## USkeletalMeshComponent::RegisterOnBoneTransformsFinalizedDelegate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2884 · prototype

```
FDelegateHandle USkeletalMeshComponent::RegisterOnBoneTransformsFinalizedDelegate(const FOnBoneTransformsFinalizedMultiCast::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322569)

Комментарий исходника

```
Register/Unregister for OnBoneTransformsFinalized callback
```

<a id="sym-1288637"></a>

## USkeletalMeshComponent::UnregisterOnBoneTransformsFinalizedDelegate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2885 · prototype

```
void USkeletalMeshComponent::UnregisterOnBoneTransformsFinalizedDelegate(const FDelegateHandle & DelegateHandle)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322570)

<a id="sym-1288638"></a>

## USkeletalMeshComponent::RegisterOnLODRequiredBonesUpdate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2889 · prototype

```
FDelegateHandle USkeletalMeshComponent::RegisterOnLODRequiredBonesUpdate(const FOnLODRequiredBonesUpdate & Delegate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322571)

Комментарий исходника

```
Register/Unregister for OnLODRequiredBonesUpdate callback
```

<a id="sym-1288639"></a>

## USkeletalMeshComponent::UnregisterOnLODRequiredBonesUpdate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2892 · prototype

```
void USkeletalMeshComponent::UnregisterOnLODRequiredBonesUpdate(const FDelegateHandle & DelegateHandle)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322572)

<a id="sym-1288640"></a>

## USkeletalMeshComponent::RegisterOnLODRequiredBonesUpdate_Member

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2897 · prototype

```
FDelegateHandle USkeletalMeshComponent::RegisterOnLODRequiredBonesUpdate_Member(const FOnLODRequiredBonesUpdate & Delegate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322573)

Комментарий исходника

```
Register/Unregister for OnLODRequiredBonesUpdate callback
```

<a id="sym-1288641"></a>

## USkeletalMeshComponent::UnregisterOnLODRequiredBonesUpdate_Member

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2898 · prototype

```
void USkeletalMeshComponent::UnregisterOnLODRequiredBonesUpdate_Member(const FDelegateHandle & DelegateHandle)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322574)

<a id="sym-1288642"></a>

## USkeletalMeshComponent::SetDefaultAnimatingRigOverride

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2915 · prototype

```
void USkeletalMeshComponent::SetDefaultAnimatingRigOverride(TSoftObjectPtr<UObject> InAnimatingRig)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322404)

<a id="sym-1288643"></a>

## USkeletalMeshComponent::GetDefaultAnimatingRigOverride

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2918 · prototype

```
TSoftObjectPtr<UObject> USkeletalMeshComponent::GetDefaultAnimatingRigOverride() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322405)

<a id="sym-1288644"></a>

## USkeletalMeshComponent::GetDefaultAnimatingRig

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2921 · prototype

```
TSoftObjectPtr<UObject> USkeletalMeshComponent::GetDefaultAnimatingRig() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322403)

<a id="sym-1288645"></a>

## USkeletalMeshComponent::MarkRequiredCurveUpToDate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2941 · prototype

```
void USkeletalMeshComponent::MarkRequiredCurveUpToDate()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322431)

Комментарий исходника

```
Mark current anim UID version to up-to-date. Called when it's recalculated
```

<a id="sym-1288646"></a>

## USkeletalMeshComponent::AreRequiredCurvesUpToDate

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2949 · prototype

```
bool USkeletalMeshComponent::AreRequiredCurvesUpToDate() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322432)

Комментарий исходника

```
This will check if the required curves are up-to-date by checking version number with skeleton. 
Skeleton's curve list changes whenever newer is added or deleted. 
This still has to happen in editor as well as in game as 
There is no guarantee of Skeleton having all curves as we've seen over and over again. 
Cooking does not guarantee skeleton containing all names
```

<a id="sym-1288647"></a>

## USkeletalMeshComponent::ConditionallyDispatchQueuedAnimEvents

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2965 · prototype

```
void USkeletalMeshComponent::ConditionallyDispatchQueuedAnimEvents()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322421)

<a id="sym-1288648"></a>

## USkeletalMeshComponent::IsPostEvaluatingAnimation

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2968 · function

```
bool USkeletalMeshComponent::IsPostEvaluatingAnimation() const
```

AST · строки 2968–2968

```
2968 Возвращает bPostEvaluatingAnimation
```

<a id="sym-1288649"></a>

## USkeletalMeshComponent::GetPhysicsObjectById

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2971 · prototype

```
Chaos::FPhysicsObject * USkeletalMeshComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351112)

Комментарий исходника

```
~ Begin IPhysicsComponent Interface.
```

<a id="sym-1288650"></a>

## USkeletalMeshComponent::GetPhysicsObjectByName

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2972 · prototype

```
Chaos::FPhysicsObject * USkeletalMeshComponent::GetPhysicsObjectByName(const FName & Name) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351113)

<a id="sym-1288651"></a>

## USkeletalMeshComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2973 · prototype

```
TArray<Chaos::FPhysicsObject * > USkeletalMeshComponent::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351114)

<a id="sym-1288652"></a>

## FPoseWatchDynamicData::FPoseWatchDynamicData

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2985 · prototype

```
FPoseWatchDynamicData::FPoseWatchDynamicData(USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322522)

<a id="sym-1288653"></a>

## FLinkedInstancesAdapter::AddLinkedInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 2993 · function

```
void FLinkedInstancesAdapter::AddLinkedInstance(USkeletalMeshComponent * InComponent,UAnimInstance * InAnimInstance)
```

AST · строки 2993–2999

```
2995 Если (InComponent && InAnimInstance)
2997   Вызывает InComponent->LinkedInstances.AddUnique(InAnimInstance)
```

<a id="sym-1288654"></a>

## FLinkedInstancesAdapter::RemoveLinkedInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 3001 · function

```
void FLinkedInstancesAdapter::RemoveLinkedInstance(USkeletalMeshComponent * InComponent,UAnimInstance * InAnimInstance)
```

AST · строки 3001–3007

```
3003 Если (InComponent && InAnimInstance)
3005   Вызывает InComponent->LinkedInstances.Remove(InAnimInstance)
```

<a id="sym-1288655"></a>

## FLinkedInstancesAdapter::ResetLinkedInstance

Source/Runtime/Engine/Classes/Components/SkeletalMeshComponent.h, строка 3009 · function

```
void FLinkedInstancesAdapter::ResetLinkedInstance(USkeletalMeshComponent * InComponent)
```

AST · строки 3009–3015

```
3011 Если (InComponent)
3013   Вызывает InComponent->LinkedInstances.Reset()
```

<a id="sym-1288656"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 62 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAnimUpdateRateParamsCreated,FAnimUpdateRateParameters *)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAnimUpdateRateParamsCreated,FAnimUpdateRateParameters *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1288657"></a>

## FSkelMeshSkinWeightInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 165 · prototype

```
FSkelMeshSkinWeightInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1288658"></a>

## FSkelMeshComponentLODInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 179 · prototype

```
FSkelMeshComponentLODInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1288659"></a>

## FSkelMeshComponentLODInfo::FSkelMeshComponentLODInfo

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 194 · prototype

```
FSkelMeshComponentLODInfo::FSkelMeshComponentLODInfo()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322854)

<a id="sym-1288660"></a>

## FSkelMeshComponentLODInfo::~FSkelMeshComponentLODInfo

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 195 · prototype

```
FSkelMeshComponentLODInfo::~FSkelMeshComponentLODInfo()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322855)

<a id="sym-1288661"></a>

## FSkelMeshComponentLODInfo::SetActiveSkinWeightProfileStack

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 197 · prototype

```
void FSkelMeshComponentLODInfo::SetActiveSkinWeightProfileStack(const FSkinWeightProfileStack & InProfileStack)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322856)

<a id="sym-1288662"></a>

## FSkelMeshComponentLODInfo::GetActiveSkinWeightProfileStack

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 198 · prototype

```
bool FSkelMeshComponentLODInfo::GetActiveSkinWeightProfileStack(FSkinWeightProfileStack & OutProfileStack) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322857)

<a id="sym-1288663"></a>

## FSkelMeshComponentLODInfo::ReleaseOverrideVertexColorsAndBlock

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 200 · prototype

```
void FSkelMeshComponentLODInfo::ReleaseOverrideVertexColorsAndBlock()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322858)

<a id="sym-1288664"></a>

## FSkelMeshComponentLODInfo::BeginReleaseOverrideVertexColors

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 201 · prototype

```
bool FSkelMeshComponentLODInfo::BeginReleaseOverrideVertexColors()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322859)

<a id="sym-1288665"></a>

## FSkelMeshComponentLODInfo::EndReleaseOverrideVertexColors

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 202 · prototype

```
void FSkelMeshComponentLODInfo::EndReleaseOverrideVertexColors()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322860)

<a id="sym-1288666"></a>

## FSkelMeshComponentLODInfo::CleanUpOverrideVertexColors

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 205 · prototype

```
void FSkelMeshComponentLODInfo::CleanUpOverrideVertexColors()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322861)

<a id="sym-1288667"></a>

## FSkelMeshComponentLODInfo::ReleaseOverrideSkinWeightsAndBlock

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 208 · prototype

```
void FSkelMeshComponentLODInfo::ReleaseOverrideSkinWeightsAndBlock()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322862)

<a id="sym-1288668"></a>

## FSkelMeshComponentLODInfo::BeginReleaseOverrideSkinWeights

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 209 · prototype

```
bool FSkelMeshComponentLODInfo::BeginReleaseOverrideSkinWeights()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322863)

<a id="sym-1288669"></a>

## FSkelMeshComponentLODInfo::EndReleaseOverrideSkinWeights

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 210 · prototype

```
void FSkelMeshComponentLODInfo::EndReleaseOverrideSkinWeights()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322864)

<a id="sym-1288670"></a>

## FSkelMeshComponentLODInfo::CleanUpOverrideSkinWeights

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 213 · prototype

```
void FSkelMeshComponentLODInfo::CleanUpOverrideSkinWeights()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322865)

<a id="sym-1288671"></a>

## USkinnedMeshComponent::OutdatedKnownSkinnedAssetDetected

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 294 · prototype

```
void USkinnedMeshComponent::OutdatedKnownSkinnedAssetDetected() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322895)

Комментарий исходника

```
Called when the SkinnedAsset property gets overwritten without us knowing about it
```

<a id="sym-1288672"></a>

## USkinnedMeshComponent::NotifyIfSkinnedAssetChanged

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 298 · prototype

```
void USkinnedMeshComponent::NotifyIfSkinnedAssetChanged()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322894)

<a id="sym-1288673"></a>

## USkinnedMeshComponent::USkinnedMeshComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 301 · prototype

```
USkinnedMeshComponent::USkinnedMeshComponent(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322639)

<a id="sym-1288674"></a>

## USkinnedMeshComponent::~USkinnedMeshComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 302 · prototype

```
USkinnedMeshComponent::~USkinnedMeshComponent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322640)

<a id="sym-1288675"></a>

## USkinnedMeshComponent::SetMeshDeformer

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 341 · prototype

```
void USkinnedMeshComponent::SetMeshDeformer(bool bInSetMeshDeformer,UMeshDeformer * InMeshDeformer)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322744)

Комментарий исходника

```
Set the MeshDeformer and update the internal MeshDeformerInstance.
```

<a id="sym-1288676"></a>

## USkinnedMeshComponent::GetActiveMeshDeformers

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 344 · prototype

```
FMeshDeformerSet USkinnedMeshComponent::GetActiveMeshDeformers() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322738)

Комментарий исходника

```
Get the currently active MeshDeformer. This may come from the SkeletalMesh default or the Component override.
```

<a id="sym-1288677"></a>

## USkinnedMeshComponent::GetMeshDeformerInstances

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 360 · function

```
const FMeshDeformerInstanceSet & USkinnedMeshComponent::GetMeshDeformerInstances() const
```

Границы Ctags · строки 360–360

```
360 Возвращает MeshDeformerInstances
```

<a id="sym-1288678"></a>

## USkinnedMeshComponent::GetComponentMeshDeformer

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 362 · function

```
TObjectPtr<UMeshDeformer> USkinnedMeshComponent::GetComponentMeshDeformer() const
```

AST · строки 362–362

```
362 Возвращает MeshDeformer
```

<a id="sym-1288679"></a>

## USkinnedMeshComponent::CreateMeshDeformerInstances

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 365 · prototype

```
void USkinnedMeshComponent::CreateMeshDeformerInstances(const FMeshDeformerSet & DeformerSet)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322739)

Комментарий исходника

```
Initializes the MeshDeformerInstances property
```

<a id="sym-1288680"></a>

## USkinnedMeshComponent::ReleaseMeshDeformerInstances

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 367 · prototype

```
void USkinnedMeshComponent::ReleaseMeshDeformerInstances()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322740)

Комментарий исходника

```
Release resource contents of MeshDeformerInstances
```

<a id="sym-1288681"></a>

## USkinnedMeshComponent::GetMeshDeformerInstance

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 371 · prototype

```
UMeshDeformerInstance * USkinnedMeshComponent::GetMeshDeformerInstance() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322741)

<a id="sym-1288682"></a>

## USkinnedMeshComponent::GetMeshDeformerInstanceSettings

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 374 · prototype

```
UMeshDeformerInstanceSettings * USkinnedMeshComponent::GetMeshDeformerInstanceSettings() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322742)

Комментарий исходника

```
Returns the MeshDeformerInstanceSettings pointer. (can be nullptr)
```

<a id="sym-1288683"></a>

## USkinnedMeshComponent::GetMeshDeformerInstanceForLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 383 · prototype

```
UMeshDeformerInstance * USkinnedMeshComponent::GetMeshDeformerInstanceForLOD(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322743)

Комментарий исходника

```
Gets the MeshDeformer for the given LOD.

Returns null if the LOD doesn't use a deformer or if the index is out of range.

This function takes GetMeshDeformerMaxLOD() into account, so there's no need to call both.
```

<a id="sym-1288684"></a>

## USkinnedMeshComponent::GetMeshDeformerMaxLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 386 · prototype

```
int32 USkinnedMeshComponent::GetMeshDeformerMaxLOD() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322749)

Комментарий исходника

```
Max LOD at which to update or apply the MeshDeformer.
```

<a id="sym-1288685"></a>

## USkinnedMeshComponent::RequestReadbackRenderGeometry

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 396 · prototype

```
bool USkinnedMeshComponent::RequestReadbackRenderGeometry(TUniquePtr<FMeshDeformerGeometryReadbackRequest> InRequest)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322750)

Комментарий исходника

```
Readback the render geometry async, a FMeshDescription will be generated on a background thread for additional operation
Note: currently it only supports mesh deformed by a MeshDeformer
```

<a id="sym-1288686"></a>

## USkinnedMeshComponent::GetPreviousBoneVisibilityStates

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 402 · function

```
const TArray<uint8> & USkinnedMeshComponent::GetPreviousBoneVisibilityStates() const
```

Границы Ctags · строки 402–405

```
404 Возвращает bDoubleBufferedComponentSpaceTransforms ? GetEditableBoneVisibilityStates() : PreviousBoneVisibilityStates
```

<a id="sym-1288687"></a>

## USkinnedMeshComponent::GetPreviousComponentTransformsArray

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 407 · function

```
const TArray<FTransform> & USkinnedMeshComponent::GetPreviousComponentTransformsArray() const
```

Границы Ctags · строки 407–410

```
409 Возвращает bDoubleBufferedComponentSpaceTransforms ? GetEditableComponentSpaceTransforms() : PreviousComponentSpaceTransformsArray
```

<a id="sym-1288688"></a>

## USkinnedMeshComponent::GetBoneTransformRevisionNumber

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 412 · function

```
uint32 USkinnedMeshComponent::GetBoneTransformRevisionNumber() const
```

AST · строки 412–416

```
414 Объявляет — const USkinnedMeshComponent* LeaderPoseComponentPtr = LeaderPoseComponent.Get();
415 Возвращает (LeaderPoseComponentPtr ? LeaderPoseComponentPtr->CurrentBoneTransformRevisionNumber : CurrentBoneTransformRevisionNumber)
```

<a id="sym-1288689"></a>

## USkinnedMeshComponent::GetPreviousBoneTransformRevisionNumber

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 418 · function

```
uint32 USkinnedMeshComponent::GetPreviousBoneTransformRevisionNumber() const
```

AST · строки 418–422

```
420 Объявляет — const USkinnedMeshComponent* LeaderPoseComponentPtr = LeaderPoseComponent.Get();
421 Возвращает (LeaderPoseComponentPtr ? LeaderPoseComponentPtr->PreviousBoneTransformRevisionNumber : PreviousBoneTransformRevisionNumber)
```

<a id="sym-1288690"></a>

## USkinnedMeshComponent::GetCurrentBoneTransformFrame

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 424 · function

```
uint32 USkinnedMeshComponent::GetCurrentBoneTransformFrame() const
```

AST · строки 424–428

```
426 Объявляет — const USkinnedMeshComponent* LeaderPoseComponentPtr = LeaderPoseComponent.Get();
427 Возвращает (LeaderPoseComponentPtr ? LeaderPoseComponentPtr->CurrentBoneTransformFrame : CurrentBoneTransformFrame)
```

<a id="sym-1288691"></a>

## USkinnedMeshComponent::ClearMotionVector

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 431 · prototype

```
void USkinnedMeshComponent::ClearMotionVector()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322677)

Комментарий исходника

```
this update renderer with new revision number twice so to clear bone velocity for motion blur or temporal AA
```

<a id="sym-1288692"></a>

## USkinnedMeshComponent::ForceMotionVector

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 434 · prototype

```
void USkinnedMeshComponent::ForceMotionVector()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322678)

Комментарий исходника

```
Forcibly update the renderer with a new revision number to assign the current bone velocity for motion blur or temporal AA
```

<a id="sym-1288693"></a>

## USkinnedMeshComponent::UpdateSkinWeightProfileReadbackIfNeeded

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 437 · prototype

```
void USkinnedMeshComponent::UpdateSkinWeightProfileReadbackIfNeeded(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322674)

<a id="sym-1288694"></a>

## USkinnedMeshComponent::UpdateBoneTransformRevisionNumber

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 438 · prototype

```
void USkinnedMeshComponent::UpdateBoneTransformRevisionNumber()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322668)

<a id="sym-1288695"></a>

## USkinnedMeshComponent::GetPreviousBoneTransformUpdateMode

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 439 · prototype

```
EPreviousBoneTransformUpdateMode USkinnedMeshComponent::GetPreviousBoneTransformUpdateMode()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322669)

<a id="sym-1288696"></a>

## USkinnedMeshComponent::FMissingLeaderBoneCacheEntry::FMissingLeaderBoneCacheEntry

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 508 · function

```
USkinnedMeshComponent::FMissingLeaderBoneCacheEntry::FMissingLeaderBoneCacheEntry()
```

AST · строки 508–511

```
509 Инициализирует — : RelativeTransform(FTransform::Identity) , CommonAncestorBoneIndex(INDEX_NONE)
511 Пустое тело функции.
```

<a id="sym-1288697"></a>

## USkinnedMeshComponent::FMissingLeaderBoneCacheEntry::FMissingLeaderBoneCacheEntry

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 513 · function

```
USkinnedMeshComponent::FMissingLeaderBoneCacheEntry::FMissingLeaderBoneCacheEntry(const FTransform & InRelativeTransform,int32 InCommonAncestorBoneIndex)
```

AST · строки 513–516

```
514 Инициализирует — : RelativeTransform(InRelativeTransform) , CommonAncestorBoneIndex(InCommonAncestorBoneIndex)
516 Пустое тело функции.
```

<a id="sym-1288698"></a>

## USkinnedMeshComponent::GetLeaderBoneMap

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 558 · function

```
const TArray<int32> & USkinnedMeshComponent::GetLeaderBoneMap() const
```

Границы Ctags · строки 558–558

```
558 Возвращает LeaderBoneMap
```

<a id="sym-1288699"></a>

## USkinnedMeshComponent::GetMutableLeaderBoneMap

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 559 · function

```
TArray<int32> & USkinnedMeshComponent::GetMutableLeaderBoneMap()
```

Границы Ctags · строки 559–559

```
559 Возвращает LeaderBoneMap
```

<a id="sym-1288700"></a>

## USkinnedMeshComponent::GetMasterBoneMap

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 562 · function

```
const TArray<int32> & USkinnedMeshComponent::GetMasterBoneMap() const
```

Возвращает результат GetLeaderBoneMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 562–562

```
562 Возвращает GetLeaderBoneMap()
```

<a id="sym-1288701"></a>

## USkinnedMeshComponent::GetExternalMorphWeights

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 565 · prototype

```
const FExternalMorphWeightData & USkinnedMeshComponent::GetExternalMorphWeights(int32 LOD) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322659)

Комментарий исходника

```
Get the weights in read-only mode for a given external morph target set at a specific LOD.
```

<a id="sym-1288702"></a>

## USkinnedMeshComponent::GetExternalMorphWeights

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 568 · prototype

```
FExternalMorphWeightData & USkinnedMeshComponent::GetExternalMorphWeights(int32 LOD)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322660)

Комментарий исходника

```
Get the weights for a given external morph target set at a specific LOD.
```

<a id="sym-1288703"></a>

## USkinnedMeshComponent::AddExternalMorphSet

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 578 · prototype

```
void USkinnedMeshComponent::AddExternalMorphSet(int32 LOD,int32 ID,TSharedPtr<FExternalMorphSet> MorphSet)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322662)

Комментарий исходника

```
Register an external set of GPU compressed morph targets.
These compressed morph targets are GPU only morph targets that will not appear inside the UI and are owned by external systems.
Every set of these morph targets has some unique ID.
@param LOD The LOD index.
@param ID The unique ID for this set of morph targets.
@param MorphSet A shared pointer to a morph set, which basically contains a GPU friendly morph buffer. This buffer should be owned by an external system that calls this method.
```

<a id="sym-1288704"></a>

## USkinnedMeshComponent::RemoveExternalMorphSet

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 581 · prototype

```
void USkinnedMeshComponent::RemoveExternalMorphSet(int32 LOD,int32 ID)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322663)

Комментарий исходника

```
Remove a given set of external GPU based morph targets.
```

<a id="sym-1288705"></a>

## USkinnedMeshComponent::ClearExternalMorphSets

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 584 · prototype

```
void USkinnedMeshComponent::ClearExternalMorphSets(int32 LOD)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322665)

Комментарий исходника

```
Clear all externally registered morph target buffers.
```

<a id="sym-1288706"></a>

## USkinnedMeshComponent::HasExternalMorphSet

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 587 · prototype

```
bool USkinnedMeshComponent::HasExternalMorphSet(int32 LOD,int32 ID) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322664)

Комментарий исходника

```
Do we have a given set of external morph targets?
```

<a id="sym-1288707"></a>

## USkinnedMeshComponent::IsValidExternalMorphSetLODIndex

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 590 · prototype

```
bool USkinnedMeshComponent::IsValidExternalMorphSetLODIndex(int32 LOD) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322661)

Комментарий исходника

```
Check whether a given LOD index is valid for the external morph sets.
```

<a id="sym-1288708"></a>

## USkinnedMeshComponent::GetExternalMorphSets

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 593 · function

```
const FExternalMorphSets & USkinnedMeshComponent::GetExternalMorphSets(int32 LOD) const
```

Возвращает результат индексирования ExternalMorphSets значением LOD. Проверка допустимости индекса внутри оператора [] зависит от типа ExternalMorphSets.

Границы Ctags · строки 593–593

```
593 Возвращает ExternalMorphSets[LOD]
```

<a id="sym-1288709"></a>

## USkinnedMeshComponent::GetExternalMorphSets

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 594 · function

```
FExternalMorphSets & USkinnedMeshComponent::GetExternalMorphSets(int32 LOD)
```

Возвращает результат индексирования ExternalMorphSets значением LOD. Проверка допустимости индекса внутри оператора [] зависит от типа ExternalMorphSets.

Границы Ctags · строки 594–594

```
594 Возвращает ExternalMorphSets[LOD]
```

<a id="sym-1288710"></a>

## USkinnedMeshComponent::GetExternalMorphSetsArray

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 597 · function

```
const TArray<FExternalMorphSets> & USkinnedMeshComponent::GetExternalMorphSetsArray() const
```

Границы Ctags · строки 597–597

```
597 Возвращает ExternalMorphSets
```

<a id="sym-1288711"></a>

## USkinnedMeshComponent::GetCPUSkinnedVertices

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 605 · prototype

```
void USkinnedMeshComponent::GetCPUSkinnedVertices(TArray<struct FFinalSkinVertex> & OutVertices,int32 InLODIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322845)

Комментарий исходника

```
Get CPU skinned vertices for the specified LOD level. Includes morph targets if they are enabled.
Note: This function is very SLOW as it needs to flush the render thread.
@param	OutVertices		The skinned vertices
@param	InLODIndex		The LOD we want to export
```

<a id="sym-1288712"></a>

## USkinnedMeshComponent::GetCPUSkinnedCachedFinalVertices

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 607 · prototype

```
void USkinnedMeshComponent::GetCPUSkinnedCachedFinalVertices(TArray<FFinalSkinVertex> & OutVertices) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322846)

<a id="sym-1288713"></a>

## USkinnedMeshComponent::GetNaniteResources

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 609 · prototype

```
const Nanite::FResources * USkinnedMeshComponent::GetNaniteResources() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322847)

<a id="sym-1288714"></a>

## USkinnedMeshComponent::HasValidNaniteData

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 614 · prototype

```
bool USkinnedMeshComponent::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322848)

Комментарий исходника

```
Returns true if the component has valid Nanite render data.
```

<a id="sym-1288715"></a>

## USkinnedMeshComponent::PostAssetCompilation

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 621 · function

```
void USkinnedMeshComponent::PostAssetCompilation()
```

Границы Ctags · строки 621–621

```
621 Пустое тело функции.
```

<a id="sym-1288716"></a>

## USkinnedMeshComponent::ShouldDrawDebugSkeleton

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 626 · function

```
bool USkinnedMeshComponent::ShouldDrawDebugSkeleton() const
```

AST с фрагментами · строки 626–633

```
628 Возвращает bDrawDebugSkeleton #if WITH_EDITORONLY_DATA || bDisplayBones #endif
```

<a id="sym-1288717"></a>

## USkinnedMeshComponent::SetDrawDebugSkeleton

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 636 · function

```
void USkinnedMeshComponent::SetDrawDebugSkeleton(bool bInDraw)
```

Выполняет присваивание bDrawDebugSkeleton из bInDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 636–636

```
636 Записывает в bDrawDebugSkeleton значение bInDraw
```

<a id="sym-1288718"></a>

## USkinnedMeshComponent::GetDebugDrawColor

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 639 · function

```
const TOptional<FLinearColor> & USkinnedMeshComponent::GetDebugDrawColor() const
```

Границы Ctags · строки 639–639

```
639 Возвращает DebugDrawColor
```

<a id="sym-1288719"></a>

## USkinnedMeshComponent::SetDebugDrawColor

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 642 · function

```
void USkinnedMeshComponent::SetDebugDrawColor(const FLinearColor & InColor)
```

Выполняет присваивание DebugDrawColor из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 642–642

```
642 Записывает в DebugDrawColor значение InColor
```

<a id="sym-1288720"></a>

## USkinnedMeshComponent::IsDisallowNanite

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 763 · function

```
bool USkinnedMeshComponent::IsDisallowNanite() const
```

AST · строки 763–763

```
763 Возвращает bDisallowNanite
```

<a id="sym-1288721"></a>

## USkinnedMeshComponent::IsForceDisableNanite

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 764 · function

```
bool USkinnedMeshComponent::IsForceDisableNanite() const
```

AST · строки 764–764

```
764 Возвращает bForceDisableNanite
```

<a id="sym-1288722"></a>

## USkinnedMeshComponent::GetWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 765 · function

```
int32 USkinnedMeshComponent::GetWorldPositionOffsetDisableDistance() const
```

AST · строки 765–765

```
765 Возвращает WorldPositionOffsetDisableDistance
```

<a id="sym-1288723"></a>

## USkinnedMeshComponent::EvaluateWorldPositionOffset

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 766 · function

```
bool USkinnedMeshComponent::EvaluateWorldPositionOffset() const
```

AST · строки 766–766

```
766 Возвращает bEvaluateWorldPositionOffset
```

<a id="sym-1288724"></a>

## USkinnedMeshComponent::EnableExternalTickRateControl

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1012 · function

```
void USkinnedMeshComponent::EnableExternalTickRateControl(bool bInEnable)
```

Выполняет присваивание bExternalTickRateControlled из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1012–1012

```
1012 Записывает в bExternalTickRateControlled значение bInEnable
```

<a id="sym-1288725"></a>

## USkinnedMeshComponent::IsUsingExternalTickRateControl

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1015 · function

```
bool USkinnedMeshComponent::IsUsingExternalTickRateControl() const
```

AST · строки 1015–1015

```
1015 Возвращает bExternalTickRateControlled
```

<a id="sym-1288726"></a>

## USkinnedMeshComponent::SetExternalTickRate

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1018 · function

```
void USkinnedMeshComponent::SetExternalTickRate(uint8 InTickRate)
```

Выполняет присваивание ExternalTickRate из InTickRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1018–1018

```
1018 Записывает в ExternalTickRate значение InTickRate
```

<a id="sym-1288727"></a>

## USkinnedMeshComponent::GetExternalTickRate

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1021 · function

```
uint8 USkinnedMeshComponent::GetExternalTickRate() const
```

AST · строки 1021–1021

```
1021 Возвращает ExternalTickRate
```

<a id="sym-1288728"></a>

## USkinnedMeshComponent::EnableExternalInterpolation

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1024 · function

```
void USkinnedMeshComponent::EnableExternalInterpolation(bool bInEnable)
```

Выполняет присваивание bExternalInterpolate из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1024–1024

```
1024 Записывает в bExternalInterpolate значение bInEnable
```

<a id="sym-1288729"></a>

## USkinnedMeshComponent::IsUsingExternalInterpolation

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1027 · function

```
bool USkinnedMeshComponent::IsUsingExternalInterpolation() const
```

AST · строки 1027–1027

```
1027 Возвращает bExternalInterpolate && bExternalEvaluationRateLimited
```

<a id="sym-1288730"></a>

## USkinnedMeshComponent::EnableExternalUpdate

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1030 · function

```
void USkinnedMeshComponent::EnableExternalUpdate(bool bInEnable)
```

Выполняет присваивание bExternalUpdate из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1030–1030

```
1030 Записывает в bExternalUpdate значение bInEnable
```

<a id="sym-1288731"></a>

## USkinnedMeshComponent::SetExternalInterpolationAlpha

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1033 · function

```
void USkinnedMeshComponent::SetExternalInterpolationAlpha(float InAlpha)
```

Выполняет присваивание ExternalInterpolationAlpha из InAlpha. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1033–1033

```
1033 Записывает в ExternalInterpolationAlpha значение InAlpha
```

<a id="sym-1288732"></a>

## USkinnedMeshComponent::SetExternalDeltaTime

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1036 · function

```
void USkinnedMeshComponent::SetExternalDeltaTime(float InDeltaTime)
```

Выполняет присваивание ExternalDeltaTime из InDeltaTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1036–1036

```
1036 Записывает в ExternalDeltaTime значение InDeltaTime
```

<a id="sym-1288733"></a>

## USkinnedMeshComponent::EnableExternalEvaluationRateLimiting

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1039 · function

```
void USkinnedMeshComponent::EnableExternalEvaluationRateLimiting(bool bInEnable)
```

Выполняет присваивание bExternalEvaluationRateLimited из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1039–1039

```
1039 Записывает в bExternalEvaluationRateLimited значение bInEnable
```

<a id="sym-1288734"></a>

## USkinnedMeshComponent::GetMeshObject

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1042 · function

```
const FSkeletalMeshObject * USkinnedMeshComponent::GetMeshObject() const
```

AST · строки 1042–1042

```
1042 Возвращает MeshObject
```

<a id="sym-1288735"></a>

## USkinnedMeshComponent::GetSkeletalMeshRenderData

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1063 · prototype

```
FSkeletalMeshRenderData * USkinnedMeshComponent::GetSkeletalMeshRenderData() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322751)

Комментарий исходника

```
Gets the skeletal mesh resource used for rendering the component.
```

<a id="sym-1288736"></a>

## USkinnedMeshComponent::GetUpdateClothSimulationData_AnyThread

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1066 · prototype

```
void USkinnedMeshComponent::GetUpdateClothSimulationData_AnyThread(TMap<int32,FClothSimulData> & OutClothSimulData,FMatrix & OutLocalToWorld,float & OutClothBlendWeight) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322752)

Комментарий исходника

```
Override this function to pass on cloth simulation data (or any deformable using the cloth pipeline) to the skeletal renderer.
```

<a id="sym-1288737"></a>

## USkinnedMeshComponent::SetPhysicsAsset

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1075 · prototype

```
void USkinnedMeshComponent::SetPhysicsAsset(class UPhysicsAsset * NewPhysicsAsset,bool bForceReInit=false)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322755)

Комментарий исходника

```
Override the Physics Asset of the mesh. It uses SkeletalMesh.PhysicsAsset, but if you'd like to override use this function

@param	NewPhysicsAsset	New PhysicsAsset
@param	bForceReInit	Force reinitialize
```

<a id="sym-1288738"></a>

## USkinnedMeshComponent::GetNumLODs

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1079 · prototype

```
int32 USkinnedMeshComponent::GetNumLODs() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322820)

Комментарий исходника

```
Get the number of LODs on this component
```

<a id="sym-1288739"></a>

## USkinnedMeshComponent::SetMinLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1088 · prototype

```
void USkinnedMeshComponent::SetMinLOD(int32 InNewMinLOD)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322821)

Комментарий исходника

```
Set MinLodModel of the mesh component

@param	InNewMinLOD	Set new MinLodModel that make sure the LOD does not go below of this value. Range from [0, Max Number of LOD - 1]. This will affect in the next tick update.
```

<a id="sym-1288740"></a>

## USkinnedMeshComponent::OverrideMinLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1096 · prototype

```
void USkinnedMeshComponent::OverrideMinLOD(int32 InNewMinLOD)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322822)

Комментарий исходника

```
Override the Min LOD of the mesh component

@param	InNewMinLOD	Override new MinLodModel that make sure the LOD does not go below of this value. Range from [0, Max Number of LOD - 1]. This will affect in the next tick update.
```

<a id="sym-1288741"></a>

## USkinnedMeshComponent::SetForcedLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1104 · prototype

```
void USkinnedMeshComponent::SetForcedLOD(int32 InNewForcedLOD)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322818)

Комментарий исходника

```
Set ForcedLodModel of the mesh component

@param	InNewForcedLOD	Set new ForcedLODModel that forces to set the incoming LOD. Range from [1, Max Number of LOD]. This will affect in the next tick update.
```

<a id="sym-1288742"></a>

## USkinnedMeshComponent::GetForcedLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1108 · prototype

```
int32 USkinnedMeshComponent::GetForcedLOD() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322819)

Комментарий исходника

```
Get ForcedLodModel of the mesh component. Note that the actual forced LOD level is the return value minus one and zero means no forced LOD
```

<a id="sym-1288743"></a>

## USkinnedMeshComponent::GetLODBias

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1116 · prototype

```
int32 USkinnedMeshComponent::GetLODBias() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322825)

Комментарий исходника

```
Get the LOD Bias of this component

@return	The LOD bias of this component. Derived classes can override this to ignore or override LOD bias settings.
```

<a id="sym-1288744"></a>

## USkinnedMeshComponent::SetCastCapsuleDirectShadow

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1120 · prototype

```
void USkinnedMeshComponent::SetCastCapsuleDirectShadow(bool bNewValue)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322826)

<a id="sym-1288745"></a>

## USkinnedMeshComponent::SetCastCapsuleIndirectShadow

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1123 · prototype

```
void USkinnedMeshComponent::SetCastCapsuleIndirectShadow(bool bNewValue)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322827)

<a id="sym-1288746"></a>

## USkinnedMeshComponent::SetCapsuleIndirectShadowMinVisibility

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1126 · prototype

```
void USkinnedMeshComponent::SetCapsuleIndirectShadowMinVisibility(float NewValue)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322828)

<a id="sym-1288747"></a>

## USkinnedMeshComponent::SetEvaluateWorldPositionOffset

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1130 · prototype

```
void USkinnedMeshComponent::SetEvaluateWorldPositionOffset(bool bNewValue)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322829)

Комментарий исходника

```
Set whether World Position Offset is evaluated for this component. Toggles WPO on/off without rebuilding the proxy.
```

<a id="sym-1288748"></a>

## USkinnedMeshComponent::SetWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1134 · prototype

```
void USkinnedMeshComponent::SetWorldPositionOffsetDisableDistance(int32 NewValue)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322830)

Комментарий исходника

```
Set the distance beyond which World Position Offset is suppressed for this component (0 disables).
```

<a id="sym-1288749"></a>

## USkinnedMeshComponent::SetForceDisableNanite

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1138 · prototype

```
void USkinnedMeshComponent::SetForceDisableNanite(bool bInForceDisableNanite)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322831)

Комментарий исходника

```
Force disable Nanite for this component at runtime. When true, the component renders via the classic skinned path.
```

<a id="sym-1288750"></a>

## USkinnedMeshComponent::GetNumBones

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1144 · prototype

```
int32 USkinnedMeshComponent::GetNumBones() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322718)

Комментарий исходника

```
Returns the number of bones in the skeleton.
```

<a id="sym-1288751"></a>

## USkinnedMeshComponent::GetBoneIndex

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1156 · prototype

```
int32 USkinnedMeshComponent::GetBoneIndex(FName BoneName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322719)

Комментарий исходника

```
Find the index of bone by name. Looks in the current SkeletalMesh being used by this SkeletalMeshComponent.

@param BoneName Name of bone to look up

@return Index of the named bone in the current SkeletalMesh. Will return INDEX_NONE if bone not found.

@see USkeletalMesh::GetBoneIndex.
```

<a id="sym-1288752"></a>

## USkinnedMeshComponent::GetBoneName

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1165 · prototype

```
FName USkinnedMeshComponent::GetBoneName(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322720)

Комментарий исходника

```
Get Bone Name from index
@param BoneIndex Index of the bone

@return the name of the bone at the specified index
```

<a id="sym-1288753"></a>

## USkinnedMeshComponent::GetSocketBoneName

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1176 · prototype

```
FName USkinnedMeshComponent::GetSocketBoneName(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322784)

Комментарий исходника

```
Returns bone name linked to a given named socket on the skeletal mesh component.
If you're unsure to deal with sockets or bones names, you can use this function to filter through, and always return the bone name.

@param	bone name or socket name

@return	bone name
```

<a id="sym-1288754"></a>

## USkinnedMeshComponent::SetSkeletalMesh

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1185 · prototype

```
void USkinnedMeshComponent::SetSkeletalMesh(class USkeletalMesh * NewMesh,bool bReinitPose=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322732)

Комментарий исходника

```
Change the SkeletalMesh that is rendered for this Component. Will re-initialize the animation tree etc. 

@param NewMesh New mesh to set for this component
@param bReinitPose Whether we should keep current pose or reinitialize.
```

<a id="sym-1288755"></a>

## USkinnedMeshComponent::GetSkeletalMesh_DEPRECATED

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1196 · prototype

```
class:USkeletalMesh * USkinnedMeshComponent::GetSkeletalMesh_DEPRECATED() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322733)

Комментарий исходника

```
Get the SkeletalMesh rendered for this mesh.
This function is not technically deprecated but shouldn't be used other than for Blueprint backward compatibility purposes.
It is used to access the correct SkinnedAsset pointer value through the deprecated SkeletalMesh property in blueprints.

@return the SkeletalMesh set to this mesh.
```

<a id="sym-1288756"></a>

## USkinnedMeshComponent::SetSkeletalMesh_DEPRECATED

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1199 · prototype

```
void USkinnedMeshComponent::SetSkeletalMesh_DEPRECATED(USkeletalMesh * NewMesh)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322734)

<a id="sym-1288757"></a>

## USkinnedMeshComponent::SetSkinnedAssetAndUpdate

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1208 · prototype

```
void USkinnedMeshComponent::SetSkinnedAssetAndUpdate(class USkinnedAsset * NewMesh,bool bReinitPose=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322735)

Комментарий исходника

```
Change the SkinnedAsset that is rendered for this Component. Will re-initialize the animation tree etc.

@param NewMesh New mesh to set for this component
@param bReinitPose Whether we should keep current pose or reinitialize.
```

<a id="sym-1288758"></a>

## USkinnedMeshComponent::SetSkinnedAsset

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1215 · prototype

```
void USkinnedMeshComponent::SetSkinnedAsset(class USkinnedAsset * InSkinnedAsset)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322736)

Комментарий исходника

```
Change the SkinnedAsset that is rendered without reinitializing this Component.

@param InSkinnedAsset New mesh to set for this component
```

<a id="sym-1288759"></a>

## USkinnedMeshComponent::GetSkinnedAsset

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1223 · prototype

```
USkinnedAsset * USkinnedMeshComponent::GetSkinnedAsset() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322737)

Комментарий исходника

```
Get the SkinnedAsset rendered for this mesh.

@return the SkinnedAsset set to this mesh.
```

<a id="sym-1288760"></a>

## USkinnedMeshComponent::SetMeshDeformer

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1231 · prototype

```
void USkinnedMeshComponent::SetMeshDeformer(UMeshDeformer * InMeshDeformer)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322745)

Комментарий исходника

```
Change the MeshDeformer that is used for this Component.

@param InMeshDeformer New mesh deformer to set for this component
```

<a id="sym-1288761"></a>

## USkinnedMeshComponent::UnsetMeshDeformer

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1239 · prototype

```
void USkinnedMeshComponent::UnsetMeshDeformer()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322746)

Комментарий исходника

```
Unset any MeshDeformer applied to this Component.

@param InMeshDeformer New mesh deformer to set for this component
```

<a id="sym-1288762"></a>

## USkinnedMeshComponent::SetAlwaysUseMeshDeformer

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1247 · prototype

```
void USkinnedMeshComponent::SetAlwaysUseMeshDeformer(bool bShouldAlwaysUseMeshDeformer)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322747)

Комментарий исходника

```
Always use a MeshDeformer as long as one can be found in the project settings

@param bShouldAlwaysUseMeshDeformer Always use mesh deformer for this component
```

<a id="sym-1288763"></a>

## USkinnedMeshComponent::GetAlwaysUseMeshDeformer

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1253 · prototype

```
bool USkinnedMeshComponent::GetAlwaysUseMeshDeformer() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322748)

Комментарий исходника

```
Returns whether the component is set to always use a mesh deformer if one can be found in the project settings
```

<a id="sym-1288764"></a>

## USkinnedMeshComponent::GetParentBone

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1263 · prototype

```
FName USkinnedMeshComponent::GetParentBone(FName BoneName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322721)

Комментарий исходника

```
Get Parent Bone of the input bone

@param BoneName Name of the bone

@return the name of the parent bone for the specified bone. Returns 'None' if the bone does not exist or it is the root bone
```

<a id="sym-1288765"></a>

## USkinnedMeshComponent::GetDeltaTransformFromRefPose

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1275 · prototype

```
FTransform USkinnedMeshComponent::GetDeltaTransformFromRefPose(FName BoneName,FName BaseName=NAME_None) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322722)

Комментарий исходника

```
Get delta transform from reference pose based on BaseNode.
This uses last frame up-to-date transform, so it will have a frame delay if you use this info in the AnimGraph

@param BoneName Name of the bone
@param BaseName Name of the base bone - if none, it will use parent as a base

@return the delta transform from refpose in that given space (BaseName)
```

<a id="sym-1288766"></a>

## USkinnedMeshComponent::GetTwistAndSwingAngleOfDeltaRotationFromRefPose

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1290 · prototype

```
bool USkinnedMeshComponent::GetTwistAndSwingAngleOfDeltaRotationFromRefPose(FName BoneName,float & OutTwistAngle,float & OutSwingAngle) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322723)

Комментарий исходника

```
Get Twist and Swing Angle in Degree of Delta Rotation from Reference Pose in Local space 

First this function gets rotation of current, and rotation of ref pose in local space, and 
And gets twist/swing angle value from refpose aligned. 

@param BoneName Name of the bone
@param OutTwistAngle TwistAngle in degree
@param OutSwingAngle SwingAngle in degree

@return true if succeed. False otherwise. Often due to incorrect bone name.
```

<a id="sym-1288767"></a>

## USkinnedMeshComponent::IsSkinCacheAllowed

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1292 · prototype

```
bool USkinnedMeshComponent::IsSkinCacheAllowed(int32 LodIdx) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322724)

<a id="sym-1288768"></a>

## USkinnedMeshComponent::IsSkinCacheAllowed

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1293 · prototype

```
bool USkinnedMeshComponent::IsSkinCacheAllowed(int32 LodIdx,ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322725)

<a id="sym-1288769"></a>

## USkinnedMeshComponent::HasMeshDeformer

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1295 · prototype

```
bool USkinnedMeshComponent::HasMeshDeformer() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322726)

<a id="sym-1288770"></a>

## USkinnedMeshComponent::HasMeshDeformer

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1296 · prototype

```
bool USkinnedMeshComponent::HasMeshDeformer(int32 LodIdx) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322727)

<a id="sym-1288771"></a>

## USkinnedMeshComponent::GetForceUpdateDynamicDataImmediately

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1299 · function

```
bool USkinnedMeshComponent::GetForceUpdateDynamicDataImmediately() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1299–1299

```
1299 Возвращает true
```

<a id="sym-1288772"></a>

## USkinnedMeshComponent::SetForceUpdateDynamicDataImmediately

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1302 · function

```
void USkinnedMeshComponent::SetForceUpdateDynamicDataImmediately(bool bForceUpdateImmediately)
```

AST · строки 1302–1302

```
1302 Пустое тело функции.
```

<a id="sym-1288773"></a>

## USkinnedMeshComponent::ComputeMinLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1307 · prototype

```
int32 USkinnedMeshComponent::ComputeMinLOD() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322823)

Комментарий исходника

```
Compute SkeletalMesh MinLOD that will be used by this component
```

<a id="sym-1288774"></a>

## USkinnedMeshComponent::GetValidMinLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1314 · prototype

```
int32 USkinnedMeshComponent::GetValidMinLOD(const int32 InMinLODIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322824)

Комментарий исходника

```
Validate the min LOD value of the mesh component by iterating over render data to make sure we get something usable.

@param	InMinLOD	The starting LOD index to iterate from to make sure the render data is valid. Range from [0, Max Number of LOD - 1].
```

<a id="sym-1288775"></a>

## USkinnedMeshComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1318 · prototype

```
void USkinnedMeshComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322853)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1288776"></a>

## USkinnedMeshComponent::Serialize

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1319 · prototype

```
void USkinnedMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322645)

<a id="sym-1288777"></a>

## USkinnedMeshComponent::PostLoad

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1320 · prototype

```
void USkinnedMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322646)

<a id="sym-1288778"></a>

## USkinnedMeshComponent::PostApplyToComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1321 · prototype

```
void USkinnedMeshComponent::PostApplyToComponent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322647)

<a id="sym-1288779"></a>

## USkinnedMeshComponent::PostReinitProperties

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1322 · prototype

```
void USkinnedMeshComponent::PostReinitProperties()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322648)

<a id="sym-1288780"></a>

## USkinnedMeshComponent::PostInitProperties

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1323 · prototype

```
void USkinnedMeshComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322649)

<a id="sym-1288781"></a>

## USkinnedMeshComponent::PostMigrate

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1325 · prototype

```
void USkinnedMeshComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322650)

<a id="sym-1288782"></a>

## USkinnedMeshComponent::GetResourceSizeEx

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1327 · prototype

```
void USkinnedMeshComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322642)

<a id="sym-1288783"></a>

## USkinnedMeshComponent::GetDetailedInfoInternal

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1328 · prototype

```
FString USkinnedMeshComponent::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322673)

<a id="sym-1288784"></a>

## USkinnedMeshComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1330 · prototype

```
bool USkinnedMeshComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322679)

<a id="sym-1288785"></a>

## USkinnedMeshComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1331 · prototype

```
void USkinnedMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322680)

<a id="sym-1288786"></a>

## USkinnedMeshComponent::PostEditUndo

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1332 · prototype

```
void USkinnedMeshComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322681)

<a id="sym-1288787"></a>

## USkinnedMeshComponent::PostDuplicate

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1333 · prototype

```
void USkinnedMeshComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322682)

<a id="sym-1288788"></a>

## USkinnedMeshComponent::PostEditImport

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1334 · prototype

```
void USkinnedMeshComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322683)

<a id="sym-1288789"></a>

## USkinnedMeshComponent::IsDataValid

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1335 · prototype

```
EDataValidationResult USkinnedMeshComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322684)

<a id="sym-1288790"></a>

## USkinnedMeshComponent::InitializeComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1340 · prototype

```
void USkinnedMeshComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322652)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1288791"></a>

## USkinnedMeshComponent::OnPreRegister

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1341 · prototype

```
void USkinnedMeshComponent::OnPreRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322655)

<a id="sym-1288792"></a>

## USkinnedMeshComponent::OnRegister

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1342 · prototype

```
void USkinnedMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322656)

<a id="sym-1288793"></a>

## USkinnedMeshComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1343 · prototype

```
void USkinnedMeshComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322657)

<a id="sym-1288794"></a>

## USkinnedMeshComponent::BeginPlay

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1344 · prototype

```
void USkinnedMeshComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322658)

<a id="sym-1288795"></a>

## USkinnedMeshComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1345 · prototype

```
void USkinnedMeshComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322670)

<a id="sym-1288796"></a>

## USkinnedMeshComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1346 · prototype

```
void USkinnedMeshComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322675)

<a id="sym-1288797"></a>

## USkinnedMeshComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1347 · prototype

```
void USkinnedMeshComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322671)

<a id="sym-1288798"></a>

## USkinnedMeshComponent::RequiresGameThreadEndOfFrameRecreate

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1348 · prototype

```
bool USkinnedMeshComponent::RequiresGameThreadEndOfFrameRecreate() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322672)

<a id="sym-1288799"></a>

## USkinnedMeshComponent::TickComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1349 · prototype

```
void USkinnedMeshComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322691)

<a id="sym-1288800"></a>

## USkinnedMeshComponent::AdditionalStatObject

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1350 · prototype

```
UObject const * USkinnedMeshComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322692)

<a id="sym-1288801"></a>

## USkinnedMeshComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1356 · prototype

```
bool USkinnedMeshComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322791)

<a id="sym-1288802"></a>

## USkinnedMeshComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1358 · prototype

```
FBoxSphereBounds USkinnedMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322709)

<a id="sym-1288803"></a>

## USkinnedMeshComponent::UpdateBounds

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1359 · prototype

```
void USkinnedMeshComponent::UpdateBounds()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322710)

<a id="sym-1288804"></a>

## USkinnedMeshComponent::GetSocketTransform

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1360 · prototype

```
FTransform USkinnedMeshComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322773)

<a id="sym-1288805"></a>

## USkinnedMeshComponent::DoesSocketExist

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1361 · prototype

```
bool USkinnedMeshComponent::DoesSocketExist(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322783)

<a id="sym-1288806"></a>

## USkinnedMeshComponent::HasAnySockets

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1362 · prototype

```
bool USkinnedMeshComponent::HasAnySockets() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322788)

<a id="sym-1288807"></a>

## USkinnedMeshComponent::QuerySupportedSockets

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1363 · prototype

```
void USkinnedMeshComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322789)

<a id="sym-1288808"></a>

## USkinnedMeshComponent::UpdateOverlapsImpl

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1364 · prototype

```
bool USkinnedMeshComponent::UpdateOverlapsImpl(const TOverlapArrayView * PendingOverlaps=nullptr,bool bDoNotifies=true,const TOverlapArrayView * OverlapsAtEndLocation=nullptr)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322790)

<a id="sym-1288809"></a>

## USkinnedMeshComponent::OnChildAttached

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1365 · prototype

```
void USkinnedMeshComponent::OnChildAttached(USceneComponent * ChildComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322779)

<a id="sym-1288810"></a>

## USkinnedMeshComponent::OnChildDetached

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1366 · prototype

```
void USkinnedMeshComponent::OnChildDetached(USceneComponent * ChildComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322780)

<a id="sym-1288811"></a>

## USkinnedMeshComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1370 · prototype

```
UMaterialInterface * USkinnedMeshComponent::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322696)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-1288812"></a>

## USkinnedMeshComponent::GetMaterialIndex

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1371 · prototype

```
int32 USkinnedMeshComponent::GetMaterialIndex(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322697)

<a id="sym-1288813"></a>

## USkinnedMeshComponent::GetMaterialSlotNames

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1372 · prototype

```
TArray<FName> USkinnedMeshComponent::GetMaterialSlotNames() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322698)

<a id="sym-1288814"></a>

## USkinnedMeshComponent::IsMaterialSlotNameValid

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1373 · prototype

```
bool USkinnedMeshComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322699)

<a id="sym-1288815"></a>

## USkinnedMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1374 · prototype

```
FPrimitiveSceneProxy * USkinnedMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322643)

<a id="sym-1288816"></a>

## USkinnedMeshComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1375 · prototype

```
void USkinnedMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322801)

<a id="sym-1288817"></a>

## USkinnedMeshComponent::GetMaterialStreamingData

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1376 · prototype

```
bool USkinnedMeshComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322704)

<a id="sym-1288818"></a>

## USkinnedMeshComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1377 · prototype

```
void USkinnedMeshComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322705)

<a id="sym-1288819"></a>

## USkinnedMeshComponent::OnRenderAssetFirstLodChange

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1378 · prototype

```
void USkinnedMeshComponent::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322706)

<a id="sym-1288820"></a>

## USkinnedMeshComponent::GetNumMaterials

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1379 · prototype

```
int32 USkinnedMeshComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322694)

<a id="sym-1288821"></a>

## USkinnedMeshComponent::GetStreamingScale

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1380 · function

```
float USkinnedMeshComponent::GetStreamingScale() const
```

AST · строки 1380–1380

```
1380 Возвращает GetComponentTransform().GetMaximumAxisScale()
```

<a id="sym-1288822"></a>

## USkinnedMeshComponent::GetPrimitiveStats

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1381 · prototype

```
void USkinnedMeshComponent::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322695)

<a id="sym-1288823"></a>

## USkinnedMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1385 · prototype

```
void USkinnedMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && Callback,int32 LODIdx,float TimeoutSecs,bool bOnStreamIn)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322850)

Комментарий исходника

```
~ Begin UMeshComponent Interface
```

<a id="sym-1288824"></a>

## USkinnedMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1386 · prototype

```
void USkinnedMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && CallbackStreamingStart,FLODStreamingCallback && CallbackStreamingDone,float TimeoutStartSecs,float TimeoutDoneSecs)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322851)

<a id="sym-1288825"></a>

## USkinnedMeshComponent::PrestreamMeshLODs

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1387 · prototype

```
bool USkinnedMeshComponent::PrestreamMeshLODs(float Seconds)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322852)

<a id="sym-1288826"></a>

## USkinnedMeshComponent::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1391 · prototype

```
void USkinnedMeshComponent::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322713)

Комментарий исходника

```
Get the pre-skinning local space bounds for this component.
```

<a id="sym-1288827"></a>

## USkinnedMeshComponent::ResizeExternalMorphTargetSets

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1394 · prototype

```
void USkinnedMeshComponent::ResizeExternalMorphTargetSets()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322666)

Комментарий исходника

```
Resize the morph target sets array to the number of LODs.
```

<a id="sym-1288828"></a>

## USkinnedMeshComponent::RefreshExternalMorphTargetWeights

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1397 · prototype

```
void USkinnedMeshComponent::RefreshExternalMorphTargetWeights(bool bZeroOldWeights=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322667)

Комментарий исходника

```
Refresh the external morph target weight buffers. This makes sure the amount of morph sets and number of weights are valid.
```

<a id="sym-1288829"></a>

## USkinnedMeshComponent::SetForceWireframe

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1404 · prototype

```
void USkinnedMeshComponent::SetForceWireframe(bool InForceWireframe)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322762)

Комментарий исходника

```
Sets the value of the bForceWireframe flag and reattaches the component as necessary.

@param	InForceWireframe		New value of bForceWireframe.
```

<a id="sym-1288830"></a>

## USkinnedMeshComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1407 · prototype

```
void USkinnedMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322651)

Комментарий исходника

```
Precache all PSOs which can be used by the component
```

<a id="sym-1288831"></a>

## USkinnedMeshComponent::GetSectionPreview

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1411 · function

```
int32 USkinnedMeshComponent::GetSectionPreview() const
```

AST · строки 1411–1411

```
1411 Возвращает SectionIndexPreview
```

<a id="sym-1288832"></a>

## USkinnedMeshComponent::SetSectionPreview

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1413 · prototype

```
void USkinnedMeshComponent::SetSectionPreview(int32 InSectionIndexPreview)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322766)

Комментарий исходника

```
Sets the value of the SectionIndexPreview option.
```

<a id="sym-1288833"></a>

## USkinnedMeshComponent::GetMaterialPreview

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1416 · function

```
int32 USkinnedMeshComponent::GetMaterialPreview() const
```

AST · строки 1416–1416

```
1416 Возвращает MaterialIndexPreview
```

<a id="sym-1288834"></a>

## USkinnedMeshComponent::SetMaterialPreview

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1418 · prototype

```
void USkinnedMeshComponent::SetMaterialPreview(int32 InMaterialIndexPreview)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322767)

Комментарий исходника

```
Sets the value of the MaterialIndexPreview option.
```

<a id="sym-1288835"></a>

## USkinnedMeshComponent::GetSelectedEditorSection

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1421 · function

```
int32 USkinnedMeshComponent::GetSelectedEditorSection() const
```

AST · строки 1421–1421

```
1421 Возвращает SelectedEditorSection
```

<a id="sym-1288836"></a>

## USkinnedMeshComponent::SetSelectedEditorSection

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1423 · prototype

```
void USkinnedMeshComponent::SetSelectedEditorSection(int32 NewSelectedEditorSection)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322768)

Комментарий исходника

```
Sets the value of the SelectedEditorSection option.
```

<a id="sym-1288837"></a>

## USkinnedMeshComponent::GetSelectedEditorMaterial

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1426 · function

```
int32 USkinnedMeshComponent::GetSelectedEditorMaterial() const
```

AST · строки 1426–1426

```
1426 Возвращает SelectedEditorMaterial
```

<a id="sym-1288838"></a>

## USkinnedMeshComponent::SetSelectedEditorMaterial

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1428 · prototype

```
void USkinnedMeshComponent::SetSelectedEditorMaterial(int32 NewSelectedEditorMaterial)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322769)

Комментарий исходника

```
Sets the value of the SelectedEditorMaterial option.
```

<a id="sym-1288839"></a>

## USkinnedMeshComponent::ShouldRenderNaniteSkinnedMeshes

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1433 · prototype

```
bool USkinnedMeshComponent::ShouldRenderNaniteSkinnedMeshes()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322622)

Комментарий исходника

```
Returns true if skinned meshes are allowed to be rendered as Nanite when enabled on the mesh.
```

<a id="sym-1288840"></a>

## USkinnedMeshComponent::ShouldNaniteSkin

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1436 · prototype

```
bool USkinnedMeshComponent::ShouldNaniteSkin()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322700)

Комментарий исходника

```
Function returns whether Nanite should be used to render and skin this mesh.
```

<a id="sym-1288841"></a>

## USkinnedMeshComponent::ShouldCPUSkin

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1444 · prototype

```
bool USkinnedMeshComponent::ShouldCPUSkin() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322701)

Комментарий исходника

```
Function returns whether or not CPU skinning should be applied
Allows the editor to override the skinning state for editor tools

@return true if should CPU skin. false otherwise
```

<a id="sym-1288842"></a>

## USkinnedMeshComponent::GetCPUSkinningEnabled

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1450 · prototype

```
bool USkinnedMeshComponent::GetCPUSkinningEnabled() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322702)

Комментарий исходника

```
Getter for bCPUSkinning member variable
May return a different value from ShouldCPUSkin()
```

<a id="sym-1288843"></a>

## USkinnedMeshComponent::SetCPUSkinningEnabled

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1459 · prototype

```
void USkinnedMeshComponent::SetCPUSkinningEnabled(bool bEnable,bool bRecreateRenderStateImmediately=false)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322703)

Комментарий исходника

```
Set whether this component uses CPU skinning
Notes:
- If enabled, skeletal mesh referenced by this component will be removed from streaming manager
- Streaming cannot be (re)enabled as long as any component uses CPU skinning
- This function is expensive
```

<a id="sym-1288844"></a>

## USkinnedMeshComponent::PostInitMeshObject

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1467 · function

```
void USkinnedMeshComponent::PostInitMeshObject(FSkeletalMeshObject *)
```

AST · строки 1467–1467

```
1467 Пустое тело функции.
```

<a id="sym-1288845"></a>

## USkinnedMeshComponent::GetSkinnedVertexPosition

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1477 · prototype

```
FVector3f USkinnedMeshComponent::GetSkinnedVertexPosition(USkinnedMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & LODDatal,FSkinWeightVertexBuffer & SkinWeightBuffer)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322803)

Комментарий исходника

```
Simple, CPU evaluation of a vertex's skinned position (returned in component space)

@param VertexIndex Vertex Index. If compressed, this will be slow.
@param Model The Model to use.
@param SkinWeightBuffer The SkinWeightBuffer to use.
@param CachedRefToLocals Cached RefToLocal matrices.
```

<a id="sym-1288846"></a>

## USkinnedMeshComponent::GetSkinnedVertexPosition

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1487 · prototype

```
FVector3f USkinnedMeshComponent::GetSkinnedVertexPosition(USkinnedMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & LODData,FSkinWeightVertexBuffer & SkinWeightBuffer,TArray<FMatrix44f> & CachedRefToLocals)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322804)

Комментарий исходника

```
Simple, CPU evaluation of a vertex's skinned position (returned in component space)

@param VertexIndex Vertex Index. If compressed, this will be slow.
@param Model The Model to use.
@param SkinWeightBuffer The SkinWeightBuffer to use.
@param CachedRefToLocals Cached RefToLocal matrices.
```

<a id="sym-1288847"></a>

## USkinnedMeshComponent::ComputeSkinnedPositions

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1497 · prototype

```
void USkinnedMeshComponent::ComputeSkinnedPositions(USkinnedMeshComponent * Component,TArray<FVector3f> & OutPositions,TArray<FMatrix44f> & CachedRefToLocals,const FSkeletalMeshLODRenderData & LODData,const FSkinWeightVertexBuffer & SkinWeightBuffer)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322809)

Комментарий исходника

```
CPU evaluation of the positions of all vertices (returned in component space)

@param OutPositions buffer to place positions into
@param CachedRefToLocals Cached RefToLocal matrices.
@param Model The Model to use.
@param SkinWeightBuffer The SkinWeightBuffer to use.
```

<a id="sym-1288848"></a>

## USkinnedMeshComponent::CacheRefToLocalMatrices

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1500 · prototype

```
void USkinnedMeshComponent::CacheRefToLocalMatrices(TArray<FMatrix44f> & OutRefToLocal) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322807)

Комментарий исходника

```
Caches the RefToLocal matrices.
```

<a id="sym-1288849"></a>

## USkinnedMeshComponent::GetCurrentRefToLocalMatrices

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1503 · prototype

```
void USkinnedMeshComponent::GetCurrentRefToLocalMatrices(TArray<FMatrix44f> & OutRefToLocals,int32 InLodIdx,const TArray<FBoneIndexType> * ExtraRequiredBoneIndices=nullptr) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322808)

Комментарий исходника

```
Return the skinning matrices used for rendering.
```

<a id="sym-1288850"></a>

## USkinnedMeshComponent::GetBaseComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1505 · function

```
const USkinnedMeshComponent * USkinnedMeshComponent::GetBaseComponent() const
```

AST · строки 1505–1508

```
1507 Возвращает LeaderPoseComponent.IsValid() ? LeaderPoseComponent.Get() : this
```

<a id="sym-1288851"></a>

## USkinnedMeshComponent::GetBoneTransform

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1516 · function

```
FTransform USkinnedMeshComponent::GetBoneTransform(FName InBoneName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

Возвращает результат GetSocketTransform с аргументами InBoneName, TransformSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1516–1516

```
1516 Возвращает GetSocketTransform(InBoneName, TransformSpace)
```

<a id="sym-1288852"></a>

## USkinnedMeshComponent::GetVertexColor

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1523 · prototype

```
FColor USkinnedMeshComponent::GetVertexColor(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322810)

Комментарий исходника

```
Returns color of the vertex.

@param VertexIndex Vertex Index. If compressed, this will be slow.
```

<a id="sym-1288853"></a>

## USkinnedMeshComponent::SetVertexColorOverride

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1526 · prototype

```
void USkinnedMeshComponent::SetVertexColorOverride(int32 LODIndex,const TArray<FColor> & VertexColors)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322867)

Комментарий исходника

```
Allow override of vertex colors on a per-component basis.
```

<a id="sym-1288854"></a>

## USkinnedMeshComponent::SetVertexColorOverride_LinearColor

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1530 · prototype

```
void USkinnedMeshComponent::SetVertexColorOverride_LinearColor(int32 LODIndex,const TArray<FLinearColor> & VertexColors)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322866)

Комментарий исходника

```
Allow override of vertex colors on a per-component basis, taking array of Blueprint-friendly LinearColors.
```

<a id="sym-1288855"></a>

## USkinnedMeshComponent::ClearVertexColorOverride

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1534 · prototype

```
void USkinnedMeshComponent::ClearVertexColorOverride(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322868)

Комментарий исходника

```
Clear any applied vertex color override
```

<a id="sym-1288856"></a>

## USkinnedMeshComponent::GetVertexUV

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1541 · prototype

```
FVector2D USkinnedMeshComponent::GetVertexUV(int32 VertexIndex,uint32 UVChannel) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322811)

Комментарий исходника

```
Returns texture coordinates of the vertex.

@param VertexIndex		Vertex Index. If compressed, this will be slow.
@param TexCoordChannel	Texture coordinate channel Index.
```

<a id="sym-1288857"></a>

## USkinnedMeshComponent::SetSkinWeightOverride

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1545 · prototype

```
void USkinnedMeshComponent::SetSkinWeightOverride(int32 LODIndex,const TArray<FSkelMeshSkinWeightInfo> & SkinWeights)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322871)

Комментарий исходника

```
Allow override of skin weights on a per-component basis.
```

<a id="sym-1288858"></a>

## USkinnedMeshComponent::ClearSkinWeightOverride

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1549 · prototype

```
void USkinnedMeshComponent::ClearSkinWeightOverride(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322872)

Комментарий исходника

```
Clear any applied skin weight override
```

<a id="sym-1288859"></a>

## USkinnedMeshComponent::SetSkinWeightProfile

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1557 · prototype

```
bool USkinnedMeshComponent::SetSkinWeightProfile(FName InProfileName,ESkinWeightProfileLayer InLayer=ESkinWeightProfileLayer::Primary)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322873)

Комментарий исходника

```
Set up an override skin weight profile for this component on the given layer.
 The values from the secondary layer (if set to have a profile) are applied first, followed by the values from the primary layer.
 Since skin weight profiles are stored as sparse data, where only weight values different from the base are kept in storage, it's
 possible to set up layers such that they don't interfere with one another.
```

<a id="sym-1288860"></a>

## USkinnedMeshComponent::ClearSkinWeightProfile

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1562 · prototype

```
void USkinnedMeshComponent::ClearSkinWeightProfile(ESkinWeightProfileLayer InLayer=ESkinWeightProfileLayer::Primary)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322874)

Комментарий исходника

```
Clear the skin weight profile from the given layer on this component, in case it is set. If no profile is set for the layer,
 then this call does nothing.
```

<a id="sym-1288861"></a>

## USkinnedMeshComponent::ClearAllSkinWeightProfiles

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1566 · prototype

```
void USkinnedMeshComponent::ClearAllSkinWeightProfiles()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322875)

Комментарий исходника

```
Clear the skin Weight Profile from all layers on this component. If no profiles are set for any layer, then this call does nothing.
```

<a id="sym-1288862"></a>

## USkinnedMeshComponent::UnloadSkinWeightProfile

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1570 · prototype

```
void USkinnedMeshComponent::UnloadSkinWeightProfile(FName InProfileName)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322876)

Комментарий исходника

```
Unload a Skin Weight Profile's skin weight buffer (if created)
```

<a id="sym-1288863"></a>

## USkinnedMeshComponent::GetCurrentSkinWeightProfileName

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1574 · prototype

```
FName USkinnedMeshComponent::GetCurrentSkinWeightProfileName(ESkinWeightProfileLayer InLayer=ESkinWeightProfileLayer::Primary) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322878)

Комментарий исходника

```
Return the name of the skin weight profile that is currently set on the given layer, otherwise returns 'None'
```

<a id="sym-1288864"></a>

## USkinnedMeshComponent::GetCurrentSkinWeightProfileLayerNames

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1578 · prototype

```
TArray<FName> USkinnedMeshComponent::GetCurrentSkinWeightProfileLayerNames() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322879)

Комментарий исходника

```
Return the names of the skin weight profiles for all the layers
```

<a id="sym-1288865"></a>

## USkinnedMeshComponent::IsUsingSkinWeightProfile

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1582 · prototype

```
bool USkinnedMeshComponent::IsUsingSkinWeightProfile() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322877)

Комментарий исходника

```
Check whether a skin weight profile is currently set on any layer.
```

<a id="sym-1288866"></a>

## USkinnedMeshComponent::IsSkinWeightProfilePending

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1585 · function

```
bool USkinnedMeshComponent::IsSkinWeightProfilePending() const
```

AST · строки 1585–1585

```
1585 Возвращает bSkinWeightProfilePending
```

<a id="sym-1288867"></a>

## USkinnedMeshComponent::IsSkinWeightProfileManagementOnRenderThread

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1587 · prototype

```
bool USkinnedMeshComponent::IsSkinWeightProfileManagementOnRenderThread() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322880)

<a id="sym-1288868"></a>

## USkinnedMeshComponent::UpdateSkinWeightOverrideBuffer

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1590 · prototype

```
void USkinnedMeshComponent::UpdateSkinWeightOverrideBuffer()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322881)

Комментарий исходника

```
Queues an update of the Skin Weight Buffer used by the current MeshObject
```

<a id="sym-1288869"></a>

## USkinnedMeshComponent::SetSkinWeightProfileStack

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1595 · prototype

```
bool USkinnedMeshComponent::SetSkinWeightProfileStack(const FSkinWeightProfileStack & InProfileStack)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322882)

Комментарий исходника

```
Set the currently active skin weight profile stack to the given stack. If the stack is empty, then the skin weight profile buffer
will be set to the base buffer for this mesh.
```

<a id="sym-1288870"></a>

## USkinnedMeshComponent::GetSkinWeightBuffer

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1601 · prototype

```
FSkinWeightVertexBuffer * USkinnedMeshComponent::GetSkinWeightBuffer(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322802)

Комментарий исходника

```
Returns skin weight vertex buffer to use for specific LOD (will look at override)
```

<a id="sym-1288871"></a>

## USkinnedMeshComponent::SetRefPoseOverride

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1604 · prototype

```
void USkinnedMeshComponent::SetRefPoseOverride(const TArray<FTransform> & NewRefPoseTransforms)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322805)

Комментарий исходника

```
Apply an override for the current mesh ref pose
```

<a id="sym-1288872"></a>

## USkinnedMeshComponent::GetRefPoseOverride

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1607 · function

```
const TSharedPtr<FSkelMeshRefPoseOverride> & USkinnedMeshComponent::GetRefPoseOverride() const
```

Границы Ctags · строки 1607–1607

```
1607 Возвращает RefPoseOverride
```

<a id="sym-1288873"></a>

## USkinnedMeshComponent::ClearRefPoseOverride

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1610 · prototype

```
void USkinnedMeshComponent::ClearRefPoseOverride()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322806)

Комментарий исходника

```
Clear any applied ref pose override
```

<a id="sym-1288874"></a>

## USkinnedMeshComponent::RefreshBoneTransforms

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1624 · prototype

```
void USkinnedMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction=nullptr)
```

Явное объявление · строки 1624–1624

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1288875"></a>

## USkinnedMeshComponent::DispatchParallelTickPose

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1635 · function

```
void USkinnedMeshComponent::DispatchParallelTickPose(FActorComponentTickFunction * TickFunction)
```

AST · строки 1635–1635

```
1635 Пустое тело функции.
```

<a id="sym-1288876"></a>

## USkinnedMeshComponent::UpdateLODStatus_Internal

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1638 · prototype

```
bool USkinnedMeshComponent::UpdateLODStatus_Internal(int32 InLeaderPoseComponentPredictedLODLevel,bool bRequestedByLeaderPoseComponent=false)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322840)

Комментарий исходника

```
Helper function for UpdateLODStatus, called with a valid index for InLeaderPoseComponentPredictedLODLevel when updating LOD status for follower components
```

<a id="sym-1288877"></a>

## USkinnedMeshComponent::ComputeMaxFirstLODIdxInAttachmentTree

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1641 · prototype

```
uint8 USkinnedMeshComponent::ComputeMaxFirstLODIdxInAttachmentTree() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322841)

Комментарий исходника

```
Traverse the attachment tree and compute the highest streaming LOD index clamp among components with SyncAttachParentLOD enabled
```

<a id="sym-1288878"></a>

## USkinnedMeshComponent::InitializeBeforeRegister

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1646 · prototype

```
void USkinnedMeshComponent::InitializeBeforeRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322653)

Комментарий исходника

```
Called by OnRegister/OnPreRegister before calling Super.
```

<a id="sym-1288879"></a>

## USkinnedMeshComponent::InitializeOnRegister

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1649 · prototype

```
void USkinnedMeshComponent::InitializeOnRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322654)

Комментарий исходника

```
Called by OnRegister/OnPreRegister after calling Super.
```

<a id="sym-1288880"></a>

## USkinnedMeshComponent::TickPose

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1660 · prototype

```
void USkinnedMeshComponent::TickPose(float DeltaTime,bool bNeedsValidRootMotion)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322689)

Комментарий исходника

```
Tick Pose, this function ticks and do whatever it needs to do in this frame, should be called before RefreshBoneTransforms

@param DeltaTime DeltaTime

@return	Return true if anything modified. Return false otherwise
@param bNeedsValidRootMotion - Networked games care more about this, but if false we can do less calculations
```

<a id="sym-1288881"></a>

## USkinnedMeshComponent::UpdateFollowerComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1671 · prototype

```
void USkinnedMeshComponent::UpdateFollowerComponent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322693)

Комментарий исходника

```
Update Follower Component. This gets called when LeaderPoseComponent!=nullptr
```

<a id="sym-1288882"></a>

## USkinnedMeshComponent::UpdateSlaveComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1674 · function

```
void USkinnedMeshComponent::UpdateSlaveComponent()
```

Передаёт управление UpdateFollowerComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1674–1674

```
1674 Вызывает UpdateFollowerComponent()
```

<a id="sym-1288883"></a>

## USkinnedMeshComponent::UpdateLODStatus

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1681 · prototype

```
bool USkinnedMeshComponent::UpdateLODStatus()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322839)

Комментарий исходника

```
Update the PredictedLODLevel and MaxDistanceFactor in the component from its MeshObject. 

@return true if LOD has been changed. false otherwise.
```

<a id="sym-1288884"></a>

## USkinnedMeshComponent::GetPredictedLODLevel

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1685 · function

```
int32 USkinnedMeshComponent::GetPredictedLODLevel() const
```

AST с фрагментами · строки 1685–1690

```
1687 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PredictedLODLevel;
1689 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1288885"></a>

## USkinnedMeshComponent::SetPredictedLODLevel

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1693 · function

```
void USkinnedMeshComponent::SetPredictedLODLevel(int32 InPredictedLODLevel)
```

AST с фрагментами · строки 1693–1698

```
1695 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PredictedLODLevel = InPredictedLODLevel;
1697 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1288886"></a>

## USkinnedMeshComponent::GetMutableValidMeshPoseTransforms

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1703 · function

```
TBitArray<> & USkinnedMeshComponent::GetMutableValidMeshPoseTransforms()
```

Границы Ctags · строки 1703–1703

```
1703 Возвращает ValidMeshPoseTransforms
```

<a id="sym-1288887"></a>

## USkinnedMeshComponent::UpdateVisualizeLODString

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1706 · function

```
void USkinnedMeshComponent::UpdateVisualizeLODString(FString & DebugString)
```

AST · строки 1706–1706

```
1706 Пустое тело функции.
```

<a id="sym-1288888"></a>

## USkinnedMeshComponent::FinalizeBoneTransform

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1712 · prototype

```
void USkinnedMeshComponent::FinalizeBoneTransform()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322842)

Комментарий исходника

```
Finalize bone transform of this current tick
After this function, any query to bone transform should be latest of the data
```

<a id="sym-1288889"></a>

## USkinnedMeshComponent::InitLODInfos

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1715 · prototype

```
void USkinnedMeshComponent::InitLODInfos()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322685)

Комментарий исходника

```
Initialize the LOD entries for the component
```

<a id="sym-1288890"></a>

## USkinnedMeshComponent::RebuildVisibilityArray

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1720 · prototype

```
void USkinnedMeshComponent::RebuildVisibilityArray()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322708)

Комментарий исходника

```
Rebuild BoneVisibilityStates array. Mostly refresh information of bones for BVS_HiddenByParent
```

<a id="sym-1288891"></a>

## USkinnedMeshComponent::UpdateMorphMaterialUsageOnProxy

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1725 · prototype

```
void USkinnedMeshComponent::UpdateMorphMaterialUsageOnProxy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322641)

Комментарий исходника

```
Checks/updates material usage on proxy based on current morph target usage
```

<a id="sym-1288892"></a>

## USkinnedMeshComponent::AllowDuplicateTransformUpdates

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1731 · prototype

```
void USkinnedMeshComponent::AllowDuplicateTransformUpdates(bool bAllow)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322644)

Комментарий исходника

```
Toggles whether this skinned mesh component can issue duplicate transform updates
```

<a id="sym-1288893"></a>

## USkinnedMeshComponent::GetComponentSpaceTransforms

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1734 · function

```
const TArray<FTransform> & USkinnedMeshComponent::GetComponentSpaceTransforms() const
```

Возвращает результат индексирования ComponentSpaceTransformsArray значением CurrentReadComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа ComponentSpaceTransformsArray.

Границы Ctags · строки 1734–1737

```
1736 Возвращает ComponentSpaceTransformsArray[CurrentReadComponentTransforms]
```

<a id="sym-1288894"></a>

## USkinnedMeshComponent::GetEditableComponentSpaceTransforms

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1740 · function

```
TArray<FTransform> & USkinnedMeshComponent::GetEditableComponentSpaceTransforms()
```

Возвращает результат индексирования ComponentSpaceTransformsArray значением CurrentEditableComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа ComponentSpaceTransformsArray.

Границы Ctags · строки 1740–1743

```
1742 Возвращает ComponentSpaceTransformsArray[CurrentEditableComponentTransforms]
```

<a id="sym-1288895"></a>

## USkinnedMeshComponent::GetEditableComponentSpaceTransforms

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1744 · function

```
const TArray<FTransform> & USkinnedMeshComponent::GetEditableComponentSpaceTransforms() const
```

Возвращает результат индексирования ComponentSpaceTransformsArray значением CurrentEditableComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа ComponentSpaceTransformsArray.

Границы Ctags · строки 1744–1747

```
1746 Возвращает ComponentSpaceTransformsArray[CurrentEditableComponentTransforms]
```

<a id="sym-1288896"></a>

## USkinnedMeshComponent::GetNumComponentSpaceTransforms

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1751 · function

```
int32 USkinnedMeshComponent::GetNumComponentSpaceTransforms() const
```

AST · строки 1751–1754

```
1753 Возвращает GetComponentSpaceTransforms().Num()
```

<a id="sym-1288897"></a>

## USkinnedMeshComponent::GetValidMeshPoseTransforms

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1756 · function

```
const TBitArray<> & USkinnedMeshComponent::GetValidMeshPoseTransforms() const
```

Границы Ctags · строки 1756–1756

```
1756 Возвращает ValidMeshPoseTransforms
```

<a id="sym-1288898"></a>

## USkinnedMeshComponent::GetBoneVisibilityStates

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1759 · function

```
const TArray<uint8> & USkinnedMeshComponent::GetBoneVisibilityStates() const
```

Возвращает результат индексирования BoneVisibilityStates значением CurrentReadComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа BoneVisibilityStates.

Границы Ctags · строки 1759–1762

```
1761 Возвращает BoneVisibilityStates[CurrentReadComponentTransforms]
```

<a id="sym-1288899"></a>

## USkinnedMeshComponent::GetEditableBoneVisibilityStates

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1765 · function

```
TArray<uint8> & USkinnedMeshComponent::GetEditableBoneVisibilityStates()
```

Возвращает результат индексирования BoneVisibilityStates значением CurrentEditableComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа BoneVisibilityStates.

Границы Ctags · строки 1765–1768

```
1767 Возвращает BoneVisibilityStates[CurrentEditableComponentTransforms]
```

<a id="sym-1288900"></a>

## USkinnedMeshComponent::GetEditableBoneVisibilityStates

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1769 · function

```
const TArray<uint8> & USkinnedMeshComponent::GetEditableBoneVisibilityStates() const
```

Возвращает результат индексирования BoneVisibilityStates значением CurrentEditableComponentTransforms. Проверка допустимости индекса внутри оператора [] зависит от типа BoneVisibilityStates.

Границы Ctags · строки 1769–1772

```
1771 Возвращает BoneVisibilityStates[CurrentEditableComponentTransforms]
```

<a id="sym-1288901"></a>

## USkinnedMeshComponent::SetComponentSpaceTransformsDoubleBuffering

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1774 · prototype

```
void USkinnedMeshComponent::SetComponentSpaceTransformsDoubleBuffering(bool bInDoubleBufferedComponentSpaceTransforms)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322844)

<a id="sym-1288902"></a>

## USkinnedMeshComponent::GetCachedLocalBounds

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1776 · function

```
FBoxSphereBounds USkinnedMeshComponent::GetCachedLocalBounds() const
```

AST · строки 1776–1787

```
1778 Вызывает ensure(bCachedLocalBoundsUpToDate || bCachedWorldSpaceBoundsUpToDate)
1779 Если (bCachedWorldSpaceBoundsUpToDate)
1781   Возвращает CachedWorldOrLocalSpaceBounds.TransformBy(CachedWorldToLocalTransform)
1783 Иначе
1785   Возвращает CachedWorldOrLocalSpaceBounds
```

<a id="sym-1288903"></a>

## USkinnedMeshComponent::ShouldUpdateTransform

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1796 · prototype

```
bool USkinnedMeshComponent::ShouldUpdateTransform(bool bLODHasChanged) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322687)

Комментарий исходника

```
Should update transform in Tick

@param bLODHasChanged	: Has LOD been changed since last time?

@return : return true if need transform update. false otherwise.
```

<a id="sym-1288904"></a>

## USkinnedMeshComponent::FRenderStateLockScope::FRenderStateLockScope

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1801 · function

```
USkinnedMeshComponent::FRenderStateLockScope::FRenderStateLockScope(USkinnedMeshComponent * InComponent)
```

AST · строки 1801–1803

```
1802 Инициализирует — : Lock(InComponent->RenderStateLock)
1803 Пустое тело функции.
```

<a id="sym-1288905"></a>

## USkinnedMeshComponent::FlipEditableSpaceBases

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1814 · prototype

```
void USkinnedMeshComponent::FlipEditableSpaceBases()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322843)

Комментарий исходника

```
Flip the editable space base buffer
```

<a id="sym-1288906"></a>

## USkinnedMeshComponent::ShouldTickPose

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1822 · prototype

```
bool USkinnedMeshComponent::ShouldTickPose() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322686)

Комментарий исходника

```
Should tick  pose (by calling TickPose) in Tick

@return : return true if should Tick. false otherwise.
```

<a id="sym-1288907"></a>

## USkinnedMeshComponent::AllocateTransformData

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1829 · prototype

```
bool USkinnedMeshComponent::AllocateTransformData()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322753)

Комментарий исходника

```
Allocate Transform Data array including SpaceBases, BoneVisibilityStates
```

<a id="sym-1288908"></a>

## USkinnedMeshComponent::DeallocateTransformData

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1830 · prototype

```
void USkinnedMeshComponent::DeallocateTransformData()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322754)

<a id="sym-1288909"></a>

## USkinnedMeshComponent::IsCompiling

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1841 · prototype

```
bool USkinnedMeshComponent::IsCompiling() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322887)

Комментарий исходника

```
~ Begin IInterface_AsyncCompilation Interface.
```

<a id="sym-1288910"></a>

## USkinnedMeshComponent::InvalidateCachedBounds

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1846 · prototype

```
void USkinnedMeshComponent::InvalidateCachedBounds()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322760)

Комментарий исходника

```
Invalidate Cached Bounds, when Mesh Component has been updated.
```

<a id="sym-1288911"></a>

## USkinnedMeshComponent::CalcMeshBound

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1856 · prototype

```
FBoxSphereBounds USkinnedMeshComponent::CalcMeshBound(const FVector3f & RootOffset,bool UsePhysicsAsset,const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322712)

Комментарий исходника

```
Update Mesh Bound information based on input

@param RootOffset	: Root Bone offset from mesh location
					  If LeaderPoseComponent exists, it will applied to LeaderPoseComponent's bound
@param UsePhysicsAsset	: Whether or not to use PhysicsAsset for calculating bound of mesh
```

<a id="sym-1288912"></a>

## USkinnedMeshComponent::ShouldUpdateBoneVisibility

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1861 · prototype

```
bool USkinnedMeshComponent::ShouldUpdateBoneVisibility() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322707)

Комментарий исходника

```
return true if it needs update. Return false if not
```

<a id="sym-1288913"></a>

## USkinnedMeshComponent::ReleaseUpdateRateParams

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1866 · prototype

```
void USkinnedMeshComponent::ReleaseUpdateRateParams()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322884)

Комментарий исходника

```
Removes update rate params and internal tracker data
```

<a id="sym-1288914"></a>

## USkinnedMeshComponent::RefreshUpdateRateParams

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1869 · prototype

```
void USkinnedMeshComponent::RefreshUpdateRateParams()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322885)

Комментарий исходника

```
Recreates update rate params and internal tracker data
```

<a id="sym-1288915"></a>

## USkinnedMeshComponent::TickUpdateRate

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1873 · prototype

```
void USkinnedMeshComponent::TickUpdateRate(float DeltaTime,bool bNeedsValidRootMotion)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322690)

Комментарий исходника

```
Update Rate Optimization ticking.
```

<a id="sym-1288916"></a>

## USkinnedMeshComponent::SetLeaderPoseComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1884 · prototype

```
void USkinnedMeshComponent::SetLeaderPoseComponent(USkinnedMeshComponent * NewLeaderBoneComponent,bool bForceUpdate=false,bool bInFollowerShouldTickPose=false)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322756)

Комментарий исходника

```
Set LeaderPoseComponent for this component

@param NewLeaderBoneComponent New LeaderPoseComponent
@param bForceUpdate If false, the function will be skipped if NewLeaderBoneComponent is the same as currently setup (default)
@param bInFollowerShouldTickPose If false, Follower components will not execute TickPose (default)
```

<a id="sym-1288917"></a>

## USkinnedMeshComponent::SetMasterPoseComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1887 · function

```
void USkinnedMeshComponent::SetMasterPoseComponent(USkinnedMeshComponent * NewMasterBoneComponent,bool bForceUpdate=false)
```

Передаёт управление SetLeaderPoseComponent с аргументами NewMasterBoneComponent, bForceUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 1887–1887

```
1887 Вызывает SetLeaderPoseComponent(NewMasterBoneComponent, bForceUpdate)
```

<a id="sym-1288918"></a>

## USkinnedMeshComponent::GetFollowerPoseComponents

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1890 · prototype

```
const TArray<TWeakObjectPtr<USkinnedMeshComponent>> & USkinnedMeshComponent::GetFollowerPoseComponents() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322757)

Комментарий исходника

```
Return current active list of follower components
```

<a id="sym-1288919"></a>

## USkinnedMeshComponent::GetSlavePoseComponents

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1893 · function

```
const TArray<TWeakObjectPtr<USkinnedMeshComponent>> & USkinnedMeshComponent::GetSlavePoseComponents() const
```

Возвращает результат GetFollowerPoseComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1893–1893

```
1893 Возвращает GetFollowerPoseComponents()
```

<a id="sym-1288920"></a>

## USkinnedMeshComponent::AddFollowerPoseComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1897 · prototype

```
void USkinnedMeshComponent::AddFollowerPoseComponent(USkinnedMeshComponent * SkinnedMeshComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322758)

Комментарий исходника

```
Add a follower component to the FollowerPoseComponents array
```

<a id="sym-1288921"></a>

## USkinnedMeshComponent::AddSlavePoseComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1900 · function

```
void USkinnedMeshComponent::AddSlavePoseComponent(USkinnedMeshComponent * SkinnedMeshComponent)
```

Передаёт управление AddFollowerPoseComponent с аргументами SkinnedMeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1900–1900

```
1900 Вызывает AddFollowerPoseComponent(SkinnedMeshComponent)
```

<a id="sym-1288922"></a>

## USkinnedMeshComponent::RemoveFollowerPoseComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1903 · prototype

```
void USkinnedMeshComponent::RemoveFollowerPoseComponent(USkinnedMeshComponent * SkinnedMeshComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322759)

Комментарий исходника

```
Remove a follower component from the FollowerPoseComponents array
```

<a id="sym-1288923"></a>

## USkinnedMeshComponent::RemoveSlavePoseComponent

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1906 · function

```
void USkinnedMeshComponent::RemoveSlavePoseComponent(USkinnedMeshComponent * SkinnedMeshComponent)
```

Передаёт управление RemoveFollowerPoseComponent с аргументами SkinnedMeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1906–1906

```
1906 Вызывает RemoveFollowerPoseComponent(SkinnedMeshComponent)
```

<a id="sym-1288924"></a>

## USkinnedMeshComponent::GetDefaultOverlayMaterial

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1910 · prototype

```
UMaterialInterface * USkinnedMeshComponent::GetDefaultOverlayMaterial() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322763)

Комментарий исходника

```
Get the default overlay material used by a mesh
```

<a id="sym-1288925"></a>

## USkinnedMeshComponent::GetDefaultOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1913 · prototype

```
float USkinnedMeshComponent::GetDefaultOverlayMaterialMaxDrawDistance() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322764)

Комментарий исходника

```
Get the default overlay material max draw distance
```

<a id="sym-1288926"></a>

## USkinnedMeshComponent::GetDefaultMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1920 · prototype

```
void USkinnedMeshComponent::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322765)

Комментарий исходника

```
Get all default LOD sections overlay materials used by a mesh.
The implementer must add all LOD sections and set them to null if there is no value.
We need all sections in case they are all active we wont add the global mesh MaterialOverlay in GetUseMaterials or GetMaterialRelevance.
```

<a id="sym-1288927"></a>

## USkinnedMeshComponent::UpdateCachedSocketAttachmentFlag

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1922 · prototype

```
void USkinnedMeshComponent::UpdateCachedSocketAttachmentFlag()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322781)

<a id="sym-1288928"></a>

## USkinnedMeshComponent::RefreshFollowerComponents

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1930 · prototype

```
void USkinnedMeshComponent::RefreshFollowerComponents()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322761)

Комментарий исходника

```
Refresh Follower Components if exists

This isn't necessary in any other case except in editor where you need to mark them as dirty for rendering
```

<a id="sym-1288929"></a>

## USkinnedMeshComponent::RefreshSlaveComponents

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1933 · function

```
void USkinnedMeshComponent::RefreshSlaveComponents()
```

Передаёт управление RefreshFollowerComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1933–1933

```
1933 Вызывает RefreshFollowerComponents()
```

<a id="sym-1288930"></a>

## USkinnedMeshComponent::UpdateLeaderBoneMap

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1938 · prototype

```
void USkinnedMeshComponent::UpdateLeaderBoneMap()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322772)

Комментарий исходника

```
Update LeaderBoneMap for LeaderPoseComponent and this component
```

<a id="sym-1288931"></a>

## USkinnedMeshComponent::UpdateMasterBoneMap

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1941 · function

```
void USkinnedMeshComponent::UpdateMasterBoneMap()
```

Передаёт управление UpdateLeaderBoneMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1941–1941

```
1941 Вызывает UpdateLeaderBoneMap()
```

<a id="sym-1288932"></a>

## USkinnedMeshComponent::GetSocketInfoByName

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1949 · prototype

```
class:USkeletalMeshSocket const * USkinnedMeshComponent::GetSocketInfoByName(FName InSocketName,FTransform & OutTransform,int32 & OutBoneIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322774)

Комментарий исходника

```
@param InSocketName	The name of the socket to find
@param OutBoneIndex	The socket bone index in this skeletal mesh, or INDEX_NONE if the socket is not found or not a bone-relative socket
@param OutTransform	The socket local transform, or identity if the socket is not found.
@return SkeletalMeshSocket of named socket on the skeletal mesh component, or nullptr if not found.
```

<a id="sym-1288933"></a>

## USkinnedMeshComponent::GetSocketByName

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1955 · prototype

```
class:USkeletalMeshSocket const * USkinnedMeshComponent::GetSocketByName(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322775)

Комментарий исходника

```
@param InSocketName	The name of the socket to find
@return SkeletalMeshSocket of named socket on the skeletal mesh component, or nullptr if not found.
```

<a id="sym-1288934"></a>

## USkinnedMeshComponent::AddSocketOverride

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1957 · prototype

```
void USkinnedMeshComponent::AddSocketOverride(FName SourceSocketName,FName OverrideSocketName,bool bWarnHasOverrided=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322776)

<a id="sym-1288935"></a>

## USkinnedMeshComponent::RemoveSocketOverrides

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1958 · prototype

```
void USkinnedMeshComponent::RemoveSocketOverrides(FName SourceSocketName)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322777)

<a id="sym-1288936"></a>

## USkinnedMeshComponent::RemoveAllSocketOverrides

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1959 · prototype

```
void USkinnedMeshComponent::RemoveAllSocketOverrides()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322778)

<a id="sym-1288937"></a>

## USkinnedMeshComponent::HasAnyAttachedSockets

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1962 · prototype

```
bool USkinnedMeshComponent::HasAnyAttachedSockets() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322782)

Комментарий исходника

```
@return true if this component has any attach children that are attached via sockets
```

<a id="sym-1288938"></a>

## USkinnedMeshComponent::AreBoneTransformsValid

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1968 · prototype

```
bool USkinnedMeshComponent::AreBoneTransformsValid() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322714)

Комментарий исходника

```
Returns whether the bone transforms are valid.
```

<a id="sym-1288939"></a>

## USkinnedMeshComponent::GetBoneMatrix

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1978 · prototype

```
FMatrix USkinnedMeshComponent::GetBoneMatrix(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322715)

Комментарий исходника

```
Get Bone Matrix from index

@param BoneIndex Index of the bone

@return the matrix of the bone at the specified index
```

<a id="sym-1288940"></a>

## USkinnedMeshComponent::GetBoneTransform

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1987 · prototype

```
FTransform USkinnedMeshComponent::GetBoneTransform(int32 BoneIndex,const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322717)

Комментарий исходника

```
Get world space bone transform from bone index, also specifying the component transform to use

@param BoneIndex Index of the bone

@return the transform of the bone at the specified index
```

<a id="sym-1288941"></a>

## USkinnedMeshComponent::GetBoneTransform

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 1996 · prototype

```
FTransform USkinnedMeshComponent::GetBoneTransform(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322716)

Комментарий исходника

```
Get Bone Transform from index

@param BoneIndex Index of the bone

@return the transform of the bone at the specified index
```

<a id="sym-1288942"></a>

## USkinnedMeshComponent::GetBoneQuaternion

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2005 · prototype

```
FQuat USkinnedMeshComponent::GetBoneQuaternion(FName BoneName,EBoneSpaces::Type Space=EBoneSpaces::WorldSpace) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322785)

Комментарий исходника

```
Get Bone Rotation in Quaternion

@param BoneName Name of the bone
@param Space	0 == World, 1 == Local (Component)

@return Quaternion of the bone
```

<a id="sym-1288943"></a>

## USkinnedMeshComponent::GetBoneLocation

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2014 · prototype

```
FVector USkinnedMeshComponent::GetBoneLocation(FName BoneName,EBoneSpaces::Type Space=EBoneSpaces::WorldSpace) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322786)

Комментарий исходника

```
Get Bone Location

@param BoneName Name of the bone
@param Space	0 == World, 1 == Local (Component)

@return Vector of the bone
```

<a id="sym-1288944"></a>

## USkinnedMeshComponent::GetBoneNames

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2021 · prototype

```
void USkinnedMeshComponent::GetBoneNames(TArray<FName> & BoneNames)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322728)

Комментарий исходника

```
Fills the given array with the names of all the bones in this component's current SkeletalMesh 

@param (out) Array to fill the names of the bones
```

<a id="sym-1288945"></a>

## USkinnedMeshComponent::BoneIsChildOf

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2033 · prototype

```
bool USkinnedMeshComponent::BoneIsChildOf(FName BoneName,FName ParentBoneName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322729)

Комментарий исходника

```
Tests if BoneName is child of ParentBoneName.

@param BoneName Name of the bone
@param ParentBone Name to check

@return true if child (strictly, not same). false otherwise
Note - will return false if ChildBoneIndex is the same as ParentBoneIndex i.e. must be strictly a child.
```

<a id="sym-1288946"></a>

## USkinnedMeshComponent::GetRefPosePosition

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2043 · prototype

```
FVector USkinnedMeshComponent::GetRefPosePosition(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322730)

Комментарий исходника

```
Gets the local-space position of a bone in the reference pose. 

@param BoneIndex Index of the bone

@return Local space reference position
```

<a id="sym-1288947"></a>

## USkinnedMeshComponent::GetRefPoseTransform

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2053 · prototype

```
FTransform USkinnedMeshComponent::GetRefPoseTransform(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322731)

Комментарий исходника

```
Gets the local-space transform of a bone in the reference pose. 

@param BoneIndex Index of the bone

@return Local space reference transform
```

<a id="sym-1288948"></a>

## USkinnedMeshComponent::GetBoneAxis

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2062 · prototype

```
FVector USkinnedMeshComponent::GetBoneAxis(FName BoneName,EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322787)

Комментарий исходника

```
finds a vector pointing along the given axis of the given bone

@param BoneName the name of the bone to find
@param Axis the axis of that bone to return

@return the direction of the specified axis, or (0,0,0) if the specified bone was not found
```

<a id="sym-1288949"></a>

## USkinnedMeshComponent::TransformToBoneSpace

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2075 · prototype

```
void USkinnedMeshComponent::TransformToBoneSpace(FName BoneName,FVector InPosition,FRotator InRotation,FVector & OutPosition,FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322792)

Комментарий исходника

```
Transform a location/rotation from world space to bone relative space.
This is handy if you know the location in world space for a bone attachment, as AttachComponent takes location/rotation in bone-relative space.

@param BoneName Name of bone
@param InPosition Input position
@param InRotation Input rotation
@param OutPosition (out) Transformed position
@param OutRotation (out) Transformed rotation
```

<a id="sym-1288950"></a>

## USkinnedMeshComponent::TransformFromBoneSpace

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2087 · prototype

```
void USkinnedMeshComponent::TransformFromBoneSpace(FName BoneName,FVector InPosition,FRotator InRotation,FVector & OutPosition,FRotator & OutRotation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322793)

Комментарий исходника

```
Transform a location/rotation in bone relative space to world space.

@param BoneName Name of bone
@param InPosition Input position
@param InRotation Input rotation
@param OutPosition (out) Transformed position
@param OutRotation (out) Transformed rotation
```

<a id="sym-1288951"></a>

## USkinnedMeshComponent::FindClosestBone

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2098 · prototype

```
FName USkinnedMeshComponent::FindClosestBone(FVector TestLocation,FVector * BoneLocation=nullptr,float IgnoreScale=0.f,bool bRequirePhysicsAsset=false) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322794)

Комментарий исходника

```
finds the closest bone to the given location

@param TestLocation the location to test against
@param BoneLocation (optional, out) if specified, set to the world space location of the bone that was found, or (0,0,0) if no bone was found
@param IgnoreScale (optional) if specified, only bones with scaling larger than the specified factor are considered
@param bRequirePhysicsAsset (optional) if true, only bones with physics will be considered

@return the name of the bone that was found, or 'None' if no bone was found
```

<a id="sym-1288952"></a>

## USkinnedMeshComponent::FindClosestBone_K2

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2110 · prototype

```
FName USkinnedMeshComponent::FindClosestBone_K2(FVector TestLocation,FVector & BoneLocation,float IgnoreScale=0.f,bool bRequirePhysicsAsset=false) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322795)

Комментарий исходника

```
finds the closest bone to the given location

@param TestLocation the location to test against
@param BoneLocation (optional, out) if specified, set to the world space location of the bone that was found, or (0,0,0) if no bone was found
@param IgnoreScale (optional) if specified, only bones with scaling larger than the specified factor are considered
@param bRequirePhysicsAsset (optional) if true, only bones with physics will be considered

@return the name of the bone that was found, or 'None' if no bone was found
```

<a id="sym-1288953"></a>

## USkinnedMeshComponent::FindMorphTarget

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2119 · prototype

```
class:UMorphTarget * USkinnedMeshComponent::FindMorphTarget(FName MorphTargetName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322770)

Комментарий исходника

```
Find a named MorphTarget from the current SkeletalMesh

@param MorphTargetName Name of MorphTarget to look for.

@return Pointer to found MorphTarget. Returns nullptr if could not find target with that name.
```

<a id="sym-1288954"></a>

## USkinnedMeshComponent::HideBone

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2127 · prototype

```
void USkinnedMeshComponent::HideBone(int32 BoneIndex,EPhysBodyOp PhysBodyOption)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322812)

Комментарий исходника

```
Hides the specified bone. You can also set option for physics body.

@param	BoneIndex			Index of the bone
@param	PhysBodyOption		Option for physics bodies that attach to the bones to be hidden
```

<a id="sym-1288955"></a>

## USkinnedMeshComponent::UnHideBone

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2134 · prototype

```
void USkinnedMeshComponent::UnHideBone(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322813)

Комментарий исходника

```
Unhides the specified bone.  

@param	BoneIndex			Index of the bone
```

<a id="sym-1288956"></a>

## USkinnedMeshComponent::IsBoneHidden

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2143 · prototype

```
bool USkinnedMeshComponent::IsBoneHidden(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322814)

Комментарий исходника

```
Determines if the specified bone is hidden. 

@param	BoneIndex			Index of the bone

@return true if hidden
```

<a id="sym-1288957"></a>

## USkinnedMeshComponent::HideBoneByName

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2153 · prototype

```
void USkinnedMeshComponent::HideBoneByName(FName BoneName,EPhysBodyOp PhysBodyOption)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322816)

Комментарий исходника

```
Hides the specified bone with name.  Currently this just enforces a scale of 0 for the hidden bones.
Compared to HideBone By Index - This keeps track of list of bones and update when LOD changes

@param  BoneName            Name of bone to hide
@param	PhysBodyOption		Option for physics bodies that attach to the bones to be hidden
```

<a id="sym-1288958"></a>

## USkinnedMeshComponent::UnHideBoneByName

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2161 · prototype

```
void USkinnedMeshComponent::UnHideBoneByName(FName BoneName)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322817)

Комментарий исходника

```
UnHide the specified bone with name.  Currently this just enforces a scale of 0 for the hidden bones.
Compared to HideBone By Index - This keeps track of list of bones and update when LOD changes
@param  BoneName            Name of bone to unhide
```

<a id="sym-1288959"></a>

## USkinnedMeshComponent::IsBoneHiddenByName

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2171 · prototype

```
bool USkinnedMeshComponent::IsBoneHiddenByName(FName BoneName)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322815)

Комментарий исходника

```
Determines if the specified bone is hidden. 

@param  BoneName            Name of bone to check

@return true if hidden
```

<a id="sym-1288960"></a>

## USkinnedMeshComponent::ShowMaterialSection

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2181 · prototype

```
void USkinnedMeshComponent::ShowMaterialSection(int32 MaterialID,int32 SectionIndex,bool bShow,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322796)

Комментарий исходника

```
Allows hiding of a particular material (by ID) on this instance of a SkeletalMesh.

@param MaterialID - Index of the material show/hide
@param bShow - True to show the material, false to hide it
@param LODIndex - Index of the LOD to modify material visibility within
```

<a id="sym-1288961"></a>

## USkinnedMeshComponent::ShowAllMaterialSections

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2185 · prototype

```
void USkinnedMeshComponent::ShowAllMaterialSections(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322798)

Комментарий исходника

```
Clear any material visibility modifications made by ShowMaterialSection
```

<a id="sym-1288962"></a>

## USkinnedMeshComponent::IsMaterialSectionShown

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2189 · prototype

```
bool USkinnedMeshComponent::IsMaterialSectionShown(int32 MaterialID,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322800)

Комментарий исходника

```
Returns whether a specific material section is currently hidden on this component (by using ShowMaterialSection)
```

<a id="sym-1288963"></a>

## USkinnedMeshComponent::SetRenderStatic

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2197 · prototype

```
void USkinnedMeshComponent::SetRenderStatic(bool bNewValue)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322886)

Комментарий исходника

```
Set whether this skinned mesh should be rendered as static mesh in a reference pose

@param	whether this skinned mesh should be rendered as static
```

<a id="sym-1288964"></a>

## USkinnedMeshComponent::GetPhysicsAsset

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2205 · prototype

```
class:UPhysicsAsset * USkinnedMeshComponent::GetPhysicsAsset() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322711)

Комментарий исходника

```
Return PhysicsAsset for this SkeletalMeshComponent
It will return SkeletalMesh's PhysicsAsset unless PhysicsAssetOverride is set for this component

@return : PhysicsAsset that's used by this component
```

<a id="sym-1288965"></a>

## USkinnedMeshComponent::RefreshMorphTargets

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2211 · function

```
void USkinnedMeshComponent::RefreshMorphTargets()
```

Границы Ctags · строки 2211–2211

```
2211 Пустое тело функции.
```

<a id="sym-1288966"></a>

## USkinnedMeshComponent::GetMissingLeaderBoneRelativeTransform

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2217 · prototype

```
bool USkinnedMeshComponent::GetMissingLeaderBoneRelativeTransform(int32 InBoneIndex,FMissingLeaderBoneCacheEntry & OutInfo) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322771)

Комментарий исходника

```
When bones are not resent in a leader mesh when using leader-pose, we call this to evaluate 
relative transforms.
```

<a id="sym-1288967"></a>

## USkinnedMeshComponent::GetDesiredSyncLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2220 · prototype

```
int32 USkinnedMeshComponent::GetDesiredSyncLOD() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322832)

Комментарий исходника

```
BEGIN ILODSyncComponent
```

<a id="sym-1288968"></a>

## USkinnedMeshComponent::GetBestAvailableLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2221 · prototype

```
int32 USkinnedMeshComponent::GetBestAvailableLOD() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322833)

<a id="sym-1288969"></a>

## USkinnedMeshComponent::SetForceStreamedLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2222 · prototype

```
void USkinnedMeshComponent::SetForceStreamedLOD(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322834)

<a id="sym-1288970"></a>

## USkinnedMeshComponent::SetForceRenderedLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2223 · prototype

```
void USkinnedMeshComponent::SetForceRenderedLOD(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322835)

<a id="sym-1288971"></a>

## USkinnedMeshComponent::GetNumSyncLODs

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2224 · prototype

```
int32 USkinnedMeshComponent::GetNumSyncLODs() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322837)

<a id="sym-1288972"></a>

## USkinnedMeshComponent::GetForceStreamedLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2225 · prototype

```
int32 USkinnedMeshComponent::GetForceStreamedLOD() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322838)

<a id="sym-1288973"></a>

## USkinnedMeshComponent::GetForceRenderedLOD

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2226 · prototype

```
int32 USkinnedMeshComponent::GetForceRenderedLOD() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322836)

<a id="sym-1288974"></a>

## USkinnedMeshComponent::IsPlayingRootMotion

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2237 · function

```
bool USkinnedMeshComponent::IsPlayingRootMotion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2237–2237

```
2237 Возвращает false
```

<a id="sym-1288975"></a>

## USkinnedMeshComponent::IsPlayingNetworkedRootMotionMontage

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2238 · function

```
bool USkinnedMeshComponent::IsPlayingNetworkedRootMotionMontage() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2238–2238

```
2238 Возвращает false
```

<a id="sym-1288976"></a>

## USkinnedMeshComponent::IsPlayingRootMotionFromEverything

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2239 · function

```
bool USkinnedMeshComponent::IsPlayingRootMotionFromEverything() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2239–2239

```
2239 Возвращает false
```

<a id="sym-1288977"></a>

## USkinnedMeshComponent::ShouldUseUpdateRateOptimizations

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2241 · prototype

```
bool USkinnedMeshComponent::ShouldUseUpdateRateOptimizations() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322688)

<a id="sym-1288978"></a>

## USkinnedMeshComponent::ReleaseResources

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2244 · prototype

```
void USkinnedMeshComponent::ReleaseResources()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322849)

Комментарий исходника

```
Release any rendering resources owned by this component
```

<a id="sym-1288979"></a>

## USkinnedMeshComponent::BindWorldDelegates

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2248 · prototype

```
void USkinnedMeshComponent::BindWorldDelegates()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322888)

Комментарий исходника

```
Helpers allowing us to cache feature level
```

<a id="sym-1288980"></a>

## USkinnedMeshComponent::HandlePostWorldCreation

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2249 · prototype

```
void USkinnedMeshComponent::HandlePostWorldCreation(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322889)

<a id="sym-1288981"></a>

## USkinnedMeshComponent::HandleFeatureLevelChanged

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2250 · prototype

```
void USkinnedMeshComponent::HandleFeatureLevelChanged(ERHIFeatureLevel::Type InFeatureLevel,TWeakObjectPtr<UWorld> InWorld)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322890)

<a id="sym-1288982"></a>

## USkinnedMeshComponent::GetPhysicsRequiredBones

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2263 · prototype

```
void USkinnedMeshComponent::GetPhysicsRequiredBones(const USkinnedAsset * SkinnedAsset,const UPhysicsAsset * PhysicsAsset,TArray<FBoneIndexType> & OutRequiredBones)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322892)

Комментарий исходника

```
Get the bones used by the physics asset (if any), as these have to be updated even if LODed out.
```

<a id="sym-1288983"></a>

## USkinnedMeshComponent::GetSocketRequiredBones

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2270 · prototype

```
void USkinnedMeshComponent::GetSocketRequiredBones(const USkinnedAsset * SkinnedAsset,TArray<FBoneIndexType> & OutRequiredBones,TArray<FBoneIndexType> & NeededBonesForFillComponentSpaceTransforms)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322893)

Комментарий исходника

```
Get the bones that are used by sockets.
@param OutRequiredBones - the bones used by sockets that are set as always animate
@param NeededBonesForFillComponentSpaceTransforms - the rest of bones used by sockets (that are not set to always animate)
```

<a id="sym-1288984"></a>

## USkinnedMeshComponent::MergeInBoneIndexArrays

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2276 · prototype

```
void USkinnedMeshComponent::MergeInBoneIndexArrays(TArray<FBoneIndexType> & BaseArray,const TArray<FBoneIndexType> & InsertArray)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322891)

Комментарий исходника

```
Takes sorted array Base and then adds any elements from sorted array Insert which is missing from it, preserving order.
This assumes both arrays are sorted and contain unique bone indices.
```

<a id="sym-1288985"></a>

## USkinnedMeshComponent::GetAdditionalRequiredBonesForLeader

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2284 · function

```
void USkinnedMeshComponent::GetAdditionalRequiredBonesForLeader(int32 LODIndex,TArray<FBoneIndexType> & InOutRequiredBones) const
```

AST · строки 2284–2284

```
2284 Пустое тело функции.
```

<a id="sym-1288986"></a>

## USkinnedMeshComponent::RegisterOnBoneTransformsFinalizedDelegate

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2291 · function

```
FDelegateHandle USkinnedMeshComponent::RegisterOnBoneTransformsFinalizedDelegate(const FOnBoneTransformsFinalizedMultiCast::FDelegate &)
```

Возвращает результат FDelegateHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2291–2291

```
2291 Возвращает FDelegateHandle()
```

<a id="sym-1288987"></a>

## USkinnedMeshComponent::UnregisterOnBoneTransformsFinalizedDelegate

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2297 · function

```
void USkinnedMeshComponent::UnregisterOnBoneTransformsFinalizedDelegate(const FDelegateHandle &)
```

AST · строки 2297–2297

```
2297 Пустое тело функции.
```

<a id="sym-1288988"></a>

## FRenderStateRecreator::FRenderStateRecreator

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2308 · function

```
FRenderStateRecreator::FRenderStateRecreator(USkinnedMeshComponent * InActorComponent)
```

AST · строки 2308–2322

```
2308 Инициализирует — : Component(InActorComponent), bWasInitiallyRegistered(Component->IsRegistered()), bWasRenderStateCreated(Component->IsRenderStateCreated())
2313 Если (bWasRenderStateCreated)
2315   Если (!bWasInitiallyRegistered)
2317     Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Created a FRenderStateRecreator with an unregistered component: %ls", *Component->GetPathName())
2320   Вызывает Component->DestroyRenderState_Concurrent()
```

<a id="sym-1288989"></a>

## FRenderStateRecreator::~FRenderStateRecreator

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2324 · function

```
FRenderStateRecreator::~FRenderStateRecreator()
```

AST · строки 2324–2339

```
2326 Объявляет — const bool bIsRegistered = Component->IsRegistered();
2328 Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
2330 Вызывает ensureMsgf(bWasInitiallyRegistered == bIsRegistered, TEXT("Component Registered state changed from %s to %s within FRenderStateRecreator scope."), *((bWasInitiallyRegistered ? CoreTexts.True : CoreTexts.False).ToString()), *((bIsRegistered ? CoreTexts.True : CoreTexts.False).ToString()))
2335 Если (bWasRenderStateCreated && bIsRegistered)
2337   Вызывает Component->CreateRenderState_Concurrent(nullptr)
```

<a id="sym-1288990"></a>

## GetTypedSkinnedTangentBasis

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2343 · prototype

```
void GetTypedSkinnedTangentBasis(const USkinnedMeshComponent * SkinnedComp,const FSkelMeshRenderSection & Section,const FStaticMeshVertexBuffers & StaticVertexBuffers,const FSkinWeightVertexBuffer & SkinWeightVertexBuffer,const int32 VertIndex,const TArray<FMatrix44f> & RefToLocals,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322900)

Комментарий исходника

```
Simple, CPU evaluation of a vertex's skinned tangent basis
```

<a id="sym-1288991"></a>

## GetTypedSkinnedVertexPosition

Source/Runtime/Engine/Classes/Components/SkinnedMeshComponent.h, строка 2357 · prototype

```
FVector3f GetTypedSkinnedVertexPosition(const USkinnedMeshComponent * SkinnedComp,const FSkelMeshRenderSection & Section,const FPositionVertexBuffer & PositionVertexBuffer,const FSkinWeightVertexBuffer & SkinWeightVertexBuffer,const int32 VertIndex,const TArray<FMatrix44f> & RefToLocals=TArray<FMatrix44f> ())
```

[Разбор связанной реализации](symbols-1323.md#sym-1322901)

Комментарий исходника

```
Simple, CPU evaluation of a vertex's skinned position helper function
```

<a id="sym-1288992"></a>

## FTentDistribution::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 24 · prototype

```
FTentDistribution::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1288993"></a>

## USkyAtmosphereComponent::~USkyAtmosphereComponent

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 53 · prototype

```
USkyAtmosphereComponent::~USkyAtmosphereComponent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322906)

<a id="sym-1288994"></a>

## USkyAtmosphereComponent::OverrideAtmosphereLightDirection

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 180 · prototype

```
void USkyAtmosphereComponent::OverrideAtmosphereLightDirection(int32 AtmosphereLightIndex,const FVector & LightDirection)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322920)

<a id="sym-1288995"></a>

## USkyAtmosphereComponent::IsAtmosphereLightDirectionOverriden

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 182 · prototype

```
bool USkyAtmosphereComponent::IsAtmosphereLightDirectionOverriden(int32 AtmosphereLightIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322921)

<a id="sym-1288996"></a>

## USkyAtmosphereComponent::GetOverridenAtmosphereLightDirection

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 184 · prototype

```
FVector USkyAtmosphereComponent::GetOverridenAtmosphereLightDirection(int32 AtmosphereLightIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322922)

<a id="sym-1288997"></a>

## USkyAtmosphereComponent::ResetAtmosphereLightDirectionOverride

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 186 · prototype

```
void USkyAtmosphereComponent::ResetAtmosphereLightDirectionOverride(int32 AtmosphereLightIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322923)

<a id="sym-1288998"></a>

## USkyAtmosphereComponent::SetBottomRadius

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 189 · prototype

```
void USkyAtmosphereComponent::SetBottomRadius(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:58 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , BottomRadius)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от BottomRadius. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1288999"></a>

## USkyAtmosphereComponent::SetGroundAlbedo

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 191 · prototype

```
void USkyAtmosphereComponent::SetGroundAlbedo(const FColor & NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:59 Элемент списка — USKYATMOSPHERE_VARIABLE(const FColor&, , , , GroundAlbedo)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от GroundAlbedo. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1289000"></a>

## USkyAtmosphereComponent::SetAtmosphereHeight

Source/Runtime/Engine/Classes/Components/SkyAtmosphereComponent.h, строка 194 · prototype

```
void USkyAtmosphereComponent::SetAtmosphereHeight(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp, строки 461–470

```
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:60 Элемент списка — USKYATMOSPHERE_VARIABLE(float, , , , AtmosphereHeight)
Source/Runtime/Engine/Private/Components/SkyAtmosphereComponent.cpp:461–470 Проверяет, отличается ли новое значение от AtmosphereHeight. Изменение требует AreDynamicDataChangesAllowed(). При выполнении проверки обновляет поле. Шаблон SkyAtmosphereGetClamped для этого типа возвращает переданное значение. В сборке WITH_STATE_STREAM_ACTOR при включённом UseSkyAtmosphereStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```


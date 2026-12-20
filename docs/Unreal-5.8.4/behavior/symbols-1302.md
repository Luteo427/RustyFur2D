# Записи 1301001–1302000

[По модулям](README.md) · [Предыдущий том](symbols-1301.md) · [Следующий том](symbols-1303.md)

<a id="sym-1301001"></a>

## UCharacterMovementComponent::GetCharacterOwner

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1267 · prototype

```
ACharacter * UCharacterMovementComponent::GetCharacterOwner() const
```

[Разбор связанной реализации](symbols-1302.md#sym-1301337)

Комментарий исходника

```
Get the Character that owns UpdatedComponent.
```

<a id="sym-1301002"></a>

## UCharacterMovementComponent::SetMovementMode

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1276 · prototype

```
void UCharacterMovementComponent::SetMovementMode(EMovementMode NewMovementMode,uint8 NewCustomMode=0)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320292)

Комментарий исходника

```
Change movement mode.

@param NewMovementMode	The new movement mode
@param NewCustomMode		The new custom sub-mode, only applicable if NewMovementMode is Custom.
```

<a id="sym-1301003"></a>

## UCharacterMovementComponent::SetGroundMovementMode

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1286 · prototype

```
void UCharacterMovementComponent::SetGroundMovementMode(EMovementMode NewGroundMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320291)

Комментарий исходника

```
Set movement mode to use when returning to walking movement (either MOVE_Walking or MOVE_NavWalking).
If movement mode is currently one of Walking or NavWalking, this will also change the current movement mode (via SetMovementMode())
if the new mode is not the current ground mode.

@param  NewGroundMovementMode New ground movement mode. Must be either MOVE_Walking or MOVE_NavWalking, other values are ignored.
@see GroundMovementMode
```

<a id="sym-1301004"></a>

## UCharacterMovementComponent::GetGroundMovementMode

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1293 · function

```
EMovementMode UCharacterMovementComponent::GetGroundMovementMode() const
```

AST · строки 1293–1293

```
1293 Возвращает GroundMovementMode
```

<a id="sym-1301005"></a>

## UCharacterMovementComponent::OnMovementModeChanged

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1298 · prototype

```
void UCharacterMovementComponent::OnMovementModeChanged(EMovementMode PreviousMovementMode,uint8 PreviousCustomMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320293)

Комментарий исходника

```
Called after MovementMode has changed. Base implementation does special handling for starting certain modes, then notifies the CharacterOwner.
```

<a id="sym-1301006"></a>

## UCharacterMovementComponent::PackNetworkMovementMode

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1302 · prototype

```
uint8 UCharacterMovementComponent::PackNetworkMovementMode() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320294)

<a id="sym-1301007"></a>

## UCharacterMovementComponent::UnpackNetworkMovementMode

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1303 · prototype

```
void UCharacterMovementComponent::UnpackNetworkMovementMode(const uint8 ReceivedMode,TEnumAsByte<EMovementMode> & OutMode,uint8 & OutCustomMode,TEnumAsByte<EMovementMode> & OutGroundMode) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320295)

<a id="sym-1301008"></a>

## UCharacterMovementComponent::ApplyNetworkMovementMode

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1304 · prototype

```
void UCharacterMovementComponent::ApplyNetworkMovementMode(const uint8 ReceivedMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320296)

<a id="sym-1301009"></a>

## UCharacterMovementComponent::Serialize

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1307 · prototype

```
void UCharacterMovementComponent::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320298)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-1301010"></a>

## UCharacterMovementComponent::AddReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1308 · prototype

```
void UCharacterMovementComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320299)

<a id="sym-1301011"></a>

## UCharacterMovementComponent::TickComponent

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1312 · prototype

```
void UCharacterMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320300)

Комментарий исходника

```
Begin UActorComponent Interface
```

<a id="sym-1301012"></a>

## UCharacterMovementComponent::OnRegister

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1313 · prototype

```
void UCharacterMovementComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320272)

<a id="sym-1301013"></a>

## UCharacterMovementComponent::BeginDestroy

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1314 · prototype

```
void UCharacterMovementComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320273)

<a id="sym-1301014"></a>

## UCharacterMovementComponent::BeginPlay

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1315 · prototype

```
void UCharacterMovementComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320269)

<a id="sym-1301015"></a>

## UCharacterMovementComponent::PostLoad

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1316 · prototype

```
void UCharacterMovementComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320270)

<a id="sym-1301016"></a>

## UCharacterMovementComponent::Activate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1317 · prototype

```
void UCharacterMovementComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320274)

<a id="sym-1301017"></a>

## UCharacterMovementComponent::Deactivate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1318 · prototype

```
void UCharacterMovementComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320275)

<a id="sym-1301018"></a>

## UCharacterMovementComponent::RegisterComponentTickFunctions

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1319 · prototype

```
void UCharacterMovementComponent::RegisterComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320578)

<a id="sym-1301019"></a>

## UCharacterMovementComponent::ApplyWorldOffset

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1320 · prototype

```
void UCharacterMovementComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320579)

<a id="sym-1301020"></a>

## UCharacterMovementComponent::GetMaxSpeed

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1324 · prototype

```
float UCharacterMovementComponent::GetMaxSpeed() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320337)

Комментарий исходника

```
BEGIN UMovementComponent Interface
```

<a id="sym-1301021"></a>

## UCharacterMovementComponent::StopActiveMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1325 · prototype

```
void UCharacterMovementComponent::StopActiveMovement()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320430)

<a id="sym-1301022"></a>

## UCharacterMovementComponent::IsCrouching

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1326 · prototype

```
bool UCharacterMovementComponent::IsCrouching() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320351)

<a id="sym-1301023"></a>

## UCharacterMovementComponent::IsFalling

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1327 · prototype

```
bool UCharacterMovementComponent::IsFalling() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320349)

<a id="sym-1301024"></a>

## UCharacterMovementComponent::IsMovingOnGround

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1328 · prototype

```
bool UCharacterMovementComponent::IsMovingOnGround() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320348)

<a id="sym-1301025"></a>

## UCharacterMovementComponent::IsSwimming

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1329 · prototype

```
bool UCharacterMovementComponent::IsSwimming() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320350)

<a id="sym-1301026"></a>

## UCharacterMovementComponent::IsFlying

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1330 · prototype

```
bool UCharacterMovementComponent::IsFlying() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320347)

<a id="sym-1301027"></a>

## UCharacterMovementComponent::GetGravityZ

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1331 · prototype

```
float UCharacterMovementComponent::GetGravityZ() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320336)

<a id="sym-1301028"></a>

## UCharacterMovementComponent::AddRadialForce

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1332 · prototype

```
void UCharacterMovementComponent::AddRadialForce(const FVector & Origin,float Radius,float Strength,enum ERadialImpulseFalloff Falloff)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320576)

<a id="sym-1301029"></a>

## UCharacterMovementComponent::AddRadialImpulse

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1333 · prototype

```
void UCharacterMovementComponent::AddRadialImpulse(const FVector & Origin,float Radius,float Strength,enum ERadialImpulseFalloff Falloff,bool bVelChange)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320577)

<a id="sym-1301030"></a>

## UCharacterMovementComponent::IsWalking

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1338 · prototype

```
bool UCharacterMovementComponent::IsWalking() const
```

[Разбор связанной реализации](symbols-1302.md#sym-1301338)

Комментарий исходника

```
Returns true if the character is in the 'Walking' movement mode.
```

<a id="sym-1301031"></a>

## UCharacterMovementComponent::IsMovementInProgress

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1344 · function

```
bool UCharacterMovementComponent::IsMovementInProgress() const
```

AST · строки 1344–1344

```
1344 Возвращает bMovementInProgress
```

<a id="sym-1301032"></a>

## UCharacterMovementComponent::GetActorFeetLocation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1347 · prototype

```
FVector UCharacterMovementComponent::GetActorFeetLocation() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320355)

Комментарий исходника

```
BEGIN UNavMovementComponent Interface
```

<a id="sym-1301033"></a>

## UCharacterMovementComponent::RequestDirectMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1348 · prototype

```
void UCharacterMovementComponent::RequestDirectMove(const FVector & MoveVelocity,bool bForceMaxSpeed)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1321.md#sym-1320356)

<a id="sym-1301034"></a>

## UCharacterMovementComponent::RequestPathMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1349 · prototype

```
void UCharacterMovementComponent::RequestPathMove(const FVector & MoveInput)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320358)

<a id="sym-1301035"></a>

## UCharacterMovementComponent::CanStartPathFollowing

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1350 · prototype

```
bool UCharacterMovementComponent::CanStartPathFollowing() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320359)

<a id="sym-1301036"></a>

## UCharacterMovementComponent::CanStopPathFollowing

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1351 · prototype

```
bool UCharacterMovementComponent::CanStopPathFollowing() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320360)

<a id="sym-1301037"></a>

## UCharacterMovementComponent::GetPathFollowingBrakingDistance

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1352 · prototype

```
float UCharacterMovementComponent::GetPathFollowingBrakingDistance(float MaxSpeed) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320361)

<a id="sym-1301038"></a>

## UCharacterMovementComponent::NotifyBumpedPawn

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1356 · prototype

```
void UCharacterMovementComponent::NotifyBumpedPawn(APawn * BumpedPawn)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320381)

Комментарий исходника

```
Begin UPawnMovementComponent Interface
```

<a id="sym-1301039"></a>

## UCharacterMovementComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1360 · prototype

```
void UCharacterMovementComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320271)

<a id="sym-1301040"></a>

## UCharacterMovementComponent::DisableMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1365 · prototype

```
void UCharacterMovementComponent::DisableMovement()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320322)

Комментарий исходника

```
Make movement impossible (sets movement mode to MOVE_None).
```

<a id="sym-1301041"></a>

## UCharacterMovementComponent::HasValidData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1368 · prototype

```
bool UCharacterMovementComponent::HasValidData() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320277)

Комментарий исходника

```
Return true if we have a valid CharacterOwner and UpdatedComponent.
```

<a id="sym-1301042"></a>

## UCharacterMovementComponent::PerformAirControlForPathFollowing

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1376 · prototype

```
void UCharacterMovementComponent::PerformAirControlForPathFollowing(FVector Direction,float ZDiff)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320297)

Комментарий исходника

```
If ShouldPerformAirControlForPathFollowing() returns true, it will update Velocity and Acceleration to air control in the desired Direction for character using path following.
@param Direction is the desired direction of movement
@param ZDiff is the height difference between the destination and the Pawn's current position
@see RequestDirectMove()
```

<a id="sym-1301043"></a>

## UCharacterMovementComponent::ShouldPerformAirControlForPathFollowing

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1382 · prototype

```
bool UCharacterMovementComponent::ShouldPerformAirControlForPathFollowing() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320357)

Комментарий исходника

```
Whether Character should perform air control via PerformAirControlForPathFollowing when falling and following a path at the same time
Default implementation always returns true during MOVE_Falling.
```

<a id="sym-1301044"></a>

## UCharacterMovementComponent::StartFalling

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1385 · prototype

```
void UCharacterMovementComponent::StartFalling(int32 Iterations,float remainingTime,float timeTick,const FVector & Delta,const FVector & subLoc)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320410)

Комментарий исходника

```
Transition from walking to falling
```

<a id="sym-1301045"></a>

## UCharacterMovementComponent::ShouldCatchAir

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1392 · prototype

```
bool UCharacterMovementComponent::ShouldCatchAir(const FFindFloorResult & OldFloor,const FFindFloorResult & NewFloor)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320427)

Комментарий исходника

```
Whether Character should go into falling mode when walking and changing position, based on an old and new floor result (both of which are considered walkable).
Default implementation always returns false.
@return true if Character should start falling
```

<a id="sym-1301046"></a>

## UCharacterMovementComponent::HandleWalkingOffLedge

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1397 · prototype

```
void UCharacterMovementComponent::HandleWalkingOffLedge(const FVector & PreviousFloorImpactNormal,const FVector & PreviousFloorContactNormal,const FVector & PreviousLocation,float TimeDelta)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320428)

Комментарий исходника

```
Trigger OnWalkingOffLedge event on CharacterOwner.
```

<a id="sym-1301047"></a>

## UCharacterMovementComponent::AdjustFloorHeight

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1400 · prototype

```
void UCharacterMovementComponent::AdjustFloorHeight()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320429)

Комментарий исходника

```
Adjust distance from floor, trying to maintain a slight offset from the floor when walking (based on CurrentFloor).
```

<a id="sym-1301048"></a>

## UCharacterMovementComponent::GetMovementBase

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1405 · prototype

```
UPrimitiveComponent * UCharacterMovementComponent::GetMovementBase() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320310)

Комментарий исходника

```
Return PrimitiveComponent we are based on (standing and walking on).
```

<a id="sym-1301049"></a>

## UCharacterMovementComponent::GetMovementBaseObject

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1409 · prototype

```
UObject * UCharacterMovementComponent::GetMovementBaseObject() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320311)

Комментарий исходника

```
Return Uobject we are based on (standing and walking on).
```

<a id="sym-1301050"></a>

## UCharacterMovementComponent::GetMovementBaseInterfaceData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1412 · prototype

```
const FMovementBaseInterfaceData * UCharacterMovementComponent::GetMovementBaseInterfaceData() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320312)

Комментарий исходника

```
Returns struct containing references and functionality for UObject we're using as a MovementBase. Uses CharacterOwner to get relevant movement base data
```

<a id="sym-1301051"></a>

## UCharacterMovementComponent::GetMovementBaseInterfaceData_Mutable

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1415 · prototype

```
FMovementBaseInterfaceData * UCharacterMovementComponent::GetMovementBaseInterfaceData_Mutable()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320313)

Комментарий исходника

```
Returns mutable struct containing references and functionality for UObject we're using as a MovementBase. Uses CharacterOwner to get relevant movement base data
```

<a id="sym-1301052"></a>

## UCharacterMovementComponent::MaybeUpdateBasedMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1418 · prototype

```
void UCharacterMovementComponent::MaybeUpdateBasedMovement(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320316)

Комментарий исходника

```
Update or defer updating of position based on Base movement
```

<a id="sym-1301053"></a>

## UCharacterMovementComponent::UpdateBasedMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1421 · prototype

```
void UCharacterMovementComponent::UpdateBasedMovement(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320318)

Комментарий исходника

```
Update position based on Base movement
```

<a id="sym-1301054"></a>

## UCharacterMovementComponent::UpdateBasedRotation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1424 · prototype

```
void UCharacterMovementComponent::UpdateBasedRotation(FRotator & FinalRotation,const FRotator & ReducedRotation)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320320)

Комментарий исходника

```
Update controller's view rotation as pawn's base rotates
```

<a id="sym-1301055"></a>

## UCharacterMovementComponent::MaybeSaveBaseLocation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1427 · prototype

```
void UCharacterMovementComponent::MaybeSaveBaseLocation()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320317)

Комментарий исходника

```
Call SaveBaseLocation() if not deferring updates (bDeferUpdateBasedMovement is false).
```

<a id="sym-1301056"></a>

## UCharacterMovementComponent::SaveBaseLocation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1430 · prototype

```
void UCharacterMovementComponent::SaveBaseLocation()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320327)

Комментарий исходника

```
Update OldBaseLocation and OldBaseQuat if there is a valid movement base, and store the relative location/rotation if necessary. Ignores bDeferUpdateBasedMovement and forces the update.
```

<a id="sym-1301057"></a>

## UCharacterMovementComponent::ApplyImpartedMovementBaseVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1433 · prototype

```
void UCharacterMovementComponent::ApplyImpartedMovementBaseVelocity()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320321)

Комментарий исходника

```
Apply inherited velocity when leaving base, for example from jumping off it
```

<a id="sym-1301058"></a>

## UCharacterMovementComponent::StartNewPhysics

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1453 · prototype

```
void UCharacterMovementComponent::StartNewPhysics(float deltaTime,int32 Iterations)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320335)

Комментарий исходника

```
changes physics based on MovementMode
```

<a id="sym-1301059"></a>

## UCharacterMovementComponent::DoJump

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1459 · prototype

```
UE_DEPRECATED_FORGAME (5.5,"This function has been deprecated. Please call DoJump(bool bReplayingMoves, float DeltaTime)")bool UCharacterMovementComponent::DoJump(bool bReplayingMoves)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

Комментарий исходника

```
NOTE: THIS FUNCTION IS DEPRECATED, PLEASE CALL DoJump(bool bReplayingMoves, float DeltaTime) ...
```

<a id="sym-1301060"></a>

## UCharacterMovementComponent::DoJump

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1468 · prototype

```
bool UCharacterMovementComponent::DoJump(bool bReplayingMoves,float DeltaTime)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1321.md#sym-1320282)

Комментарий исходника

```
Perform jump. Called by Character when a jump has been detected because Character->bPressedJump was true. Checks Character->CanJump().
Note that you should usually trigger a jump through Character::Jump() instead.
@param	bReplayingMoves: true if this is being done as part of replaying moves on a locally controlled client after a server correction.
@param	DeltaTime: time slice for this jump move
@return	True if the jump was triggered successfully.
```

<a id="sym-1301061"></a>

## UCharacterMovementComponent::CanAttemptJump

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1473 · prototype

```
bool UCharacterMovementComponent::CanAttemptJump() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320283)

Комментарий исходника

```
Returns true if current movement state allows an attempt at jumping. Used by Character::CanJump().
```

<a id="sym-1301062"></a>

## UCharacterMovementComponent::Launch

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1476 · prototype

```
void UCharacterMovementComponent::Launch(FVector const & LaunchVel)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1321.md#sym-1320285)

Комментарий исходника

```
Queue a pending launch with velocity LaunchVel.
```

<a id="sym-1301063"></a>

## UCharacterMovementComponent::HandlePendingLaunch

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1479 · prototype

```
bool UCharacterMovementComponent::HandlePendingLaunch()
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1321.md#sym-1320286)

Комментарий исходника

```
Handle a pending launch during an update. Returns true if the launch was triggered.
```

<a id="sym-1301064"></a>

## UCharacterMovementComponent::GetImpartedMovementBaseVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1486 · prototype

```
FVector UCharacterMovementComponent::GetImpartedMovementBaseVelocity() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320284)

Комментарий исходника

```
If we have a movement base, get the velocity that should be imparted by that base, usually when jumping off of it.
Only applies the components of the velocity enabled by bImpartBaseVelocityX, bImpartBaseVelocityY, bImpartBaseVelocityZ.
```

<a id="sym-1301065"></a>

## UCharacterMovementComponent::JumpOff

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1489 · prototype

```
void UCharacterMovementComponent::JumpOff(AActor * MovementBaseActor)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320287)

Комментарий исходника

```
Force this pawn to bounce off its current base, which isn't an acceptable base for it.
```

<a id="sym-1301066"></a>

## UCharacterMovementComponent::GetBestDirectionOffActor

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1492 · prototype

```
FVector UCharacterMovementComponent::GetBestDirectionOffActor(AActor * BaseActor) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320288)

Комментарий исходника

```
Can be overridden to choose to jump based on character velocity, base actor dimensions, etc.
```

<a id="sym-1301067"></a>

## UCharacterMovementComponent::ShouldJumpOutOfWater

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1499 · prototype

```
bool UCharacterMovementComponent::ShouldJumpOutOfWater(FVector & JumpDir)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320443)

Комментарий исходника

```
Determine whether the Character should jump when exiting water.
@param	JumpDir is the desired direction to jump out of water
@return	true if Pawn should jump out of water
```

<a id="sym-1301068"></a>

## UCharacterMovementComponent::JumpOutOfWater

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1502 · prototype

```
void UCharacterMovementComponent::JumpOutOfWater(FVector WallNormal)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320444)

Комментарий исходника

```
Jump onto shore from water
```

<a id="sym-1301069"></a>

## UCharacterMovementComponent::GetDeltaRotation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1505 · prototype

```
FRotator UCharacterMovementComponent::GetDeltaRotation(float DeltaTime) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320438)

Комментарий исходника

```
Returns how far to rotate character during the time interval DeltaTime.
```

<a id="sym-1301070"></a>

## UCharacterMovementComponent::ComputeOrientToMovementRotation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1517 · prototype

```
FRotator UCharacterMovementComponent::ComputeOrientToMovementRotation(const FRotator & CurrentRotation,float DeltaTime,FRotator & DeltaRotation) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320439)

Комментарий исходника

```
Compute a target rotation based on current movement. Used by PhysicsRotation() when bOrientRotationToMovement is true.
Default implementation targets a rotation based on Acceleration.

@param CurrentRotation	- Current rotation of the Character
@param DeltaTime		- Time slice for this movement
@param DeltaRotation	- Proposed rotation change based simply on DeltaTime * RotationRate

@return The target rotation given current movement.
```

<a id="sym-1301071"></a>

## UCharacterMovementComponent::ApplyRequestedMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1533 · prototype

```
bool UCharacterMovementComponent::ApplyRequestedMove(float DeltaTime,float MaxAccel,float MaxSpeed,float Friction,float BrakingDeceleration,FVector & OutAcceleration,float & OutRequestedSpeed)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320354)

Комментарий исходника

```
Use velocity requested by path following to compute a requested acceleration and speed.
This does not affect the Acceleration member variable, as that is used to indicate input acceleration.
This may directly affect current Velocity.

@param DeltaTime				Time slice for this operation
@param MaxAccel				Max acceleration allowed in OutAcceleration result.
@param MaxSpeed				Max speed allowed when computing OutRequestedSpeed.
@param Friction				Current friction.
@param BrakingDeceleration	Current braking deceleration.
@param OutAcceleration		Acceleration computed based on requested velocity.
@param OutRequestedSpeed		Speed of resulting velocity request, which can affect the max speed allowed by movement.
@return Whether there is a requested velocity and acceleration, resulting in valid OutAcceleration and OutRequestedSpeed values.
```

<a id="sym-1301072"></a>

## UCharacterMovementComponent::NotifyJumpApex

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1536 · prototype

```
void UCharacterMovementComponent::NotifyJumpApex()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320397)

Комментарий исходника

```
Called if bNotifyApex is true and character has just passed the apex of its jump.
```

<a id="sym-1301073"></a>

## UCharacterMovementComponent::NewFallVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1541 · prototype

```
FVector UCharacterMovementComponent::NewFallVelocity(const FVector & InitialVelocity,const FVector & Gravity,float DeltaTime) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320345)

Комментарий исходника

```
Compute new falling velocity from given velocity and gravity. Applies the limits of the current Physics Volume's TerminalVelocity.
```

<a id="sym-1301074"></a>

## UCharacterMovementComponent::ImmersionDepth

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1546 · prototype

```
float UCharacterMovementComponent::ImmersionDepth() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320346)

Комментарий исходника

```
Determine how deep in water the character is immersed.
@return float in range 0.0 = not in water, 1.0 = fully immersed
```

<a id="sym-1301075"></a>

## UCharacterMovementComponent::CalcVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1558 · prototype

```
void UCharacterMovementComponent::CalcVelocity(float DeltaTime,float Friction,bool bFluid,float BrakingDeceleration)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320352)

Комментарий исходника

```
Updates Velocity and Acceleration based on the current state, applying the effects of friction and acceleration or deceleration. Does not apply gravity.
This is used internally during movement updates. Normally you don't need to call this from outside code, but you might want to use it for custom movement modes.

@param	DeltaTime						time elapsed since last frame.
@param	Friction						coefficient of friction when not accelerating, or in the direction opposite acceleration.
@param	bFluid							true if moving through a fluid, causing Friction to always be applied regardless of acceleration.
@param	BrakingDeceleration				deceleration applied when not accelerating, or when exceeding max velocity.
```

<a id="sym-1301076"></a>

## UCharacterMovementComponent::GetMaxJumpHeight

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1565 · prototype

```
float UCharacterMovementComponent::GetMaxJumpHeight() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320382)

Комментарий исходника

```
Compute the max jump height based on the JumpZVelocity velocity and gravity.
This does not take into account the CharacterOwner's MaxJumpHoldTime.
```

<a id="sym-1301077"></a>

## UCharacterMovementComponent::GetMaxJumpHeightWithJumpTime

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1572 · prototype

```
float UCharacterMovementComponent::GetMaxJumpHeightWithJumpTime() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320383)

Комментарий исходника

```
Compute the max jump height based on the JumpZVelocity velocity and gravity.
This does take into account the CharacterOwner's MaxJumpHoldTime.
```

<a id="sym-1301078"></a>

## UCharacterMovementComponent::GetMinAnalogSpeed

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1576 · prototype

```
float UCharacterMovementComponent::GetMinAnalogSpeed() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320338)

Комментарий исходника

```
Returns maximum acceleration for the current state.
```

<a id="sym-1301079"></a>

## UCharacterMovementComponent::GetMaxAcceleration

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1580 · prototype

```
float UCharacterMovementComponent::GetMaxAcceleration() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320384)

Комментарий исходника

```
Returns maximum acceleration for the current state.
```

<a id="sym-1301080"></a>

## UCharacterMovementComponent::GetMaxBrakingDeceleration

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1584 · prototype

```
float UCharacterMovementComponent::GetMaxBrakingDeceleration() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320385)

Комментарий исходника

```
Returns maximum deceleration for the current state when braking (ie when there is no acceleration).
```

<a id="sym-1301081"></a>

## UCharacterMovementComponent::GetCurrentAcceleration

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1588 · prototype

```
FVector UCharacterMovementComponent::GetCurrentAcceleration() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320386)

Комментарий исходника

```
Returns current acceleration, computed from input vector each update.
```

<a id="sym-1301082"></a>

## UCharacterMovementComponent::GetAnalogInputModifier

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1592 · prototype

```
float UCharacterMovementComponent::GetAnalogInputModifier() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320481)

Комментарий исходника

```
Returns modifier [0..1] based on the magnitude of the last input vector, which is used to modify the acceleration and max speed during movement.
```

<a id="sym-1301083"></a>

## UCharacterMovementComponent::CanStepUp

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1595 · prototype

```
bool UCharacterMovementComponent::CanStepUp(const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320467)

Комментарий исходника

```
Returns true if we can step up on the actor in the given FHitResult.
```

<a id="sym-1301084"></a>

## UCharacterMovementComponent::StepUp

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1606 · prototype

```
bool UCharacterMovementComponent::StepUp(const FVector & GravDir,const FVector & Delta,const FHitResult & Hit,FStepDownResult * OutStepDownResult=NULL)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320468)

Комментарий исходника

```
Move up steps or slope. Does nothing and returns false if CanStepUp(Hit) returns false.

@param GravDir			Gravity vector direction (assumed normalized or zero)
@param Delta				Requested move
@param Hit				[In] The hit before the step up.
@param OutStepDownResult	[Out] If non-null, a floor check will be performed if possible as part of the final step down, and it will be updated to reflect this result.
@return true if the step up was successful.
```

<a id="sym-1301085"></a>

## UCharacterMovementComponent::SetBase

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1610 · prototype

```
void UCharacterMovementComponent::SetBase(UPrimitiveComponent * NewBase,const FName BoneName=NAME_None,bool bNotifyActor=true)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320469)

Комментарий исходника

```
Update the base of the character, which is the PrimitiveComponent we are standing on.
```

<a id="sym-1301086"></a>

## UCharacterMovementComponent::SetBase

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1614 · prototype

```
void UCharacterMovementComponent::SetBase(FMovementBaseInterfaceData * MovementBaseInterfaceData,const FName BoneName=NAME_None,bool bNotifyActor=true)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320314)

Комментарий исходника

```
Update the base of the character, which is the Object we are standing on.
```

<a id="sym-1301087"></a>

## UCharacterMovementComponent::SetBaseFromFloor

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1619 · prototype

```
void UCharacterMovementComponent::SetBaseFromFloor(const FFindFloorResult & FloorResult)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320315)

Комментарий исходника

```
Update the base of the character, using the given floor result if it is walkable, or null if not. Calls SetBase().
```

<a id="sym-1301088"></a>

## UCharacterMovementComponent::ApplyDownwardForce

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1625 · prototype

```
void UCharacterMovementComponent::ApplyDownwardForce(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320572)

Комментарий исходника

```
Applies downward force when walking on top of physics objects.
@param DeltaSeconds Time elapsed since last frame.
```

<a id="sym-1301089"></a>

## UCharacterMovementComponent::ApplyRepulsionForce

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1628 · prototype

```
void UCharacterMovementComponent::ApplyRepulsionForce(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320573)

Комментарий исходника

```
Applies repulsion force to all touched components.
```

<a id="sym-1301090"></a>

## UCharacterMovementComponent::ApplyAccumulatedForces

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1631 · prototype

```
void UCharacterMovementComponent::ApplyAccumulatedForces(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320574)

Комментарий исходника

```
Applies momentum accumulated through AddImpulse() and AddForce(), then clears those forces. Does *not* use ClearAccumulatedForces() since that would clear pending launch velocity as well.
```

<a id="sym-1301091"></a>

## UCharacterMovementComponent::ClearAccumulatedForces

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1635 · prototype

```
void UCharacterMovementComponent::ClearAccumulatedForces()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320575)

Комментарий исходника

```
Clears forces accumulated through AddImpulse() and AddForce(), and also pending launch velocity.
```

<a id="sym-1301092"></a>

## UCharacterMovementComponent::UpdateCharacterStateBeforeMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1638 · prototype

```
void UCharacterMovementComponent::UpdateCharacterStateBeforeMovement(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320333)

Комментарий исходника

```
Update the character state in PerformMovement right before doing the actual position change
```

<a id="sym-1301093"></a>

## UCharacterMovementComponent::UpdateCharacterStateAfterMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1641 · prototype

```
void UCharacterMovementComponent::UpdateCharacterStateAfterMovement(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320334)

Комментарий исходника

```
Update the character state in PerformMovement after the position change. Some rotation updates happen after this.
```

<a id="sym-1301094"></a>

## UCharacterMovementComponent::UpdateVelocityBeforeMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1644 · function

```
void UCharacterMovementComponent::UpdateVelocityBeforeMovement(float DeltaSeconds)
```

AST · строки 1644–1644

```
1644 Пустое тело функции.
```

<a id="sym-1301095"></a>

## UCharacterMovementComponent::StartSwimming

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1654 · prototype

```
void UCharacterMovementComponent::StartSwimming(FVector OldLocation,FVector OldVelocity,float timeTick,float remainingTime,int32 Iterations)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320394)

Комментарий исходника

```
Handle start swimming functionality
@param OldLocation - Location on last tick
@param OldVelocity - velocity at last tick
@param timeTick - time since at OldLocation
@param remainingTime - DeltaTime to complete transition to swimming
@param Iterations - physics iteration count
```

<a id="sym-1301096"></a>

## UCharacterMovementComponent::Swim

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1657 · prototype

```
float UCharacterMovementComponent::Swim(FVector Delta,FHitResult & Hit)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320395)

Комментарий исходника

```
Swimming uses gravity - but scaled by (1.f - buoyancy)
```

<a id="sym-1301097"></a>

## UCharacterMovementComponent::FindWaterLine

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1660 · prototype

```
FVector UCharacterMovementComponent::FindWaterLine(FVector Start,FVector End)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320396)

Комментарий исходника

```
Get as close to waterline as possible, staying on same side as currently.
```

<a id="sym-1301098"></a>

## UCharacterMovementComponent::PhysFalling

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1663 · prototype

```
void UCharacterMovementComponent::PhysFalling(float deltaTime,int32 Iterations)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320403)

Комментарий исходника

```
Handle falling movement.
```

<a id="sym-1301099"></a>

## UCharacterMovementComponent::GetFallingLateralAcceleration

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1676 · prototype

```
FVector UCharacterMovementComponent::GetFallingLateralAcceleration(float DeltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320398)

Комментарий исходника

```
Get the lateral acceleration to use during falling movement. The Z component of the result is ignored.
Default implementation returns current Acceleration value modified by GetAirControl(), with Z component removed,
with magnitude clamped to GetMaxAcceleration().
This function is used internally by PhysFalling().

@param DeltaTime Time step for the current update.
@return Acceleration to use during falling movement.
```

<a id="sym-1301100"></a>

## UCharacterMovementComponent::ShouldLimitAirControl

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1684 · prototype

```
bool UCharacterMovementComponent::ShouldLimitAirControl(float DeltaTime,const FVector & FallAcceleration) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320399)

Комментарий исходника

```
Returns true if falling movement should limit air control. Limiting air control prevents input acceleration during falling movement
from allowing velocity to redirect forces upwards while falling, which could result in slower falling or even upward boosting.

@see GetFallingLateralAcceleration(), BoostAirControl(), GetAirControl(), LimitAirControl()
```

<a id="sym-1301101"></a>

## UCharacterMovementComponent::GetAirControl

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1697 · prototype

```
FVector UCharacterMovementComponent::GetAirControl(float DeltaTime,float TickAirControl,const FVector & FallAcceleration)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320400)

Комментарий исходника

```
Get the air control to use during falling movement.
Given an initial air control (TickAirControl), applies the result of BoostAirControl().
This function is used internally by GetFallingLateralAcceleration().

@param DeltaTime			Time step for the current update.
@param TickAirControl	Current air control value.
@param FallAcceleration	Acceleration used during movement.
@return Air control to use during falling movement.
@see AirControl, BoostAirControl(), LimitAirControl(), GetFallingLateralAcceleration()
```

<a id="sym-1301102"></a>

## UCharacterMovementComponent::SetGravityDirection

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1711 · prototype

```
void UCharacterMovementComponent::SetGravityDirection(const FVector & GravityDir)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320401)

Комментарий исходника

```
Set a custom, local gravity direction to use during movement simulation.
The gravity direction must be synchronized by external systems between the autonomous
and authority processes. The gravity direction will be corrected as part of movement
corrections should the movement state diverge.
SetGravityDirection is responsible for initializing cached values used to tranform to
from gravity relative space.
@param GravityDir		A non-zero vector representing the new gravity direction. The vector will be normalized.
```

<a id="sym-1301103"></a>

## UCharacterMovementComponent::HasCustomGravity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1715 · function

```
bool UCharacterMovementComponent::HasCustomGravity() const
```

AST · строки 1715–1715

```
1715 Возвращает bHasCustomGravity
```

<a id="sym-1301104"></a>

## UCharacterMovementComponent::GetGravityDirection

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1719 · function

```
FVector UCharacterMovementComponent::GetGravityDirection() const
```

AST · строки 1719–1719

```
1719 Возвращает GravityDirection
```

<a id="sym-1301105"></a>

## UCharacterMovementComponent::GetWorldToGravityTransform

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1722 · function

```
FQuat UCharacterMovementComponent::GetWorldToGravityTransform() const
```

AST · строки 1722–1722

```
1722 Возвращает WorldToGravityTransform
```

<a id="sym-1301106"></a>

## UCharacterMovementComponent::GetGravityToWorldTransform

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1725 · function

```
FQuat UCharacterMovementComponent::GetGravityToWorldTransform() const
```

AST · строки 1725–1725

```
1725 Возвращает GravityToWorldTransform
```

<a id="sym-1301107"></a>

## UCharacterMovementComponent::RotateGravityToWorld

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1728 · function

```
FVector UCharacterMovementComponent::RotateGravityToWorld(const FVector & World) const
```

Возвращает результат WorldToGravityTransform.RotateVector с аргументами World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1728–1728

```
1728 Возвращает WorldToGravityTransform.RotateVector(World)
```

<a id="sym-1301108"></a>

## UCharacterMovementComponent::RotateWorldToGravity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1731 · function

```
FVector UCharacterMovementComponent::RotateWorldToGravity(const FVector & Gravity) const
```

Возвращает результат GravityToWorldTransform.RotateVector с аргументами Gravity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1731–1731

```
1731 Возвращает GravityToWorldTransform.RotateVector(Gravity)
```

<a id="sym-1301109"></a>

## UCharacterMovementComponent::ProjectToGravityFloor

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1734 · function

```
FVector UCharacterMovementComponent::ProjectToGravityFloor(const FVector & Vector) const
```

AST · строки 1734–1734

```
1734 Возвращает FVector::VectorPlaneProject(Vector, GetGravityDirection())
```

<a id="sym-1301110"></a>

## UCharacterMovementComponent::GetGravitySpaceZ

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1737 · function

```
FVector::FReal UCharacterMovementComponent::GetGravitySpaceZ(const FVector & Vector) const
```

AST · строки 1737–1737

```
1737 Возвращает Vector.Dot(-GetGravityDirection())
```

<a id="sym-1301111"></a>

## UCharacterMovementComponent::GetGravitySpaceComponentZ

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1740 · function

```
FVector UCharacterMovementComponent::GetGravitySpaceComponentZ(const FVector & Vector) const
```

AST · строки 1740–1740

```
1740 Возвращает Vector.Dot(GetGravityDirection()) * GetGravityDirection()
```

<a id="sym-1301112"></a>

## UCharacterMovementComponent::SetGravitySpaceZ

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1743 · function

```
void UCharacterMovementComponent::SetGravitySpaceZ(FVector & Vector,const FVector::FReal Z) const
```

AST · строки 1743–1743

```
1743 Записывает в Vector значение ProjectToGravityFloor(Vector) - Z * GetGravityDirection()
```

<a id="sym-1301113"></a>

## UCharacterMovementComponent::BoostAirControl

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1757 · prototype

```
float UCharacterMovementComponent::BoostAirControl(float DeltaTime,float TickAirControl,const FVector & FallAcceleration)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320402)

Комментарий исходника

```
Increase air control if conditions of AirControlBoostMultiplier and AirControlBoostVelocityThreshold are met.
This function is used internally by GetAirControl().

@param DeltaTime			Time step for the current update.
@param TickAirControl	Current air control value.
@param FallAcceleration	Acceleration used during movement.
@return Modified air control to use during falling movement
@see GetAirControl()
```

<a id="sym-1301114"></a>

## UCharacterMovementComponent::LimitAirControl

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1770 · prototype

```
FVector UCharacterMovementComponent::LimitAirControl(float DeltaTime,const FVector & FallAcceleration,const FHitResult & HitResult,bool bCheckForValidLandingSpot)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320404)

Комментарий исходника

```
Limits the air control to use during falling movement, given an impact while falling.
This function is used internally by PhysFalling().

@param DeltaTime			Time step for the current update.
@param FallAcceleration	Acceleration used during movement.
@param HitResult			Result of impact.
@param bCheckForValidLandingSpot If true, will use IsValidLandingSpot() to determine if HitResult is a walkable surface. If false, this check is skipped.
@return Modified air control acceleration to use during falling movement.
@see PhysFalling()
```

<a id="sym-1301115"></a>

## UCharacterMovementComponent::ProcessLanded

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1774 · prototype

```
void UCharacterMovementComponent::ProcessLanded(const FHitResult & Hit,float remainingTime,int32 Iterations)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320431)

Комментарий исходника

```
Handle landing against Hit surface over remaingTime and iterations, calling SetPostLandedPhysics() and starting the new movement mode.
```

<a id="sym-1301116"></a>

## UCharacterMovementComponent::SetPostLandedPhysics

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1777 · prototype

```
void UCharacterMovementComponent::SetPostLandedPhysics(const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320432)

Комментарий исходника

```
Use new physics after landing. Defaults to swimming if in water, walking otherwise.
```

<a id="sym-1301117"></a>

## UCharacterMovementComponent::ControlledCharacterMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1782 · prototype

```
void UCharacterMovementComponent::ControlledCharacterMove(const FVector & InputVector,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320433)

Комментарий исходника

```
Updates acceleration and perform movement, called from the TickComponent on the authoritative side for controlled characters, 
or on the client for characters without a controller when either playing root motion or bRunPhysicsWithNoController is true.
```

<a id="sym-1301118"></a>

## UCharacterMovementComponent::SetNavWalkingPhysics

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1785 · prototype

```
void UCharacterMovementComponent::SetNavWalkingPhysics(bool bEnable)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320434)

Комментарий исходника

```
Switch collision settings for NavWalking mode (ignore world collisions)
```

<a id="sym-1301119"></a>

## UCharacterMovementComponent::GetNavData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1788 · prototype

```
const class INavigationDataInterface * UCharacterMovementComponent::GetNavData() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320425)

Комментарий исходника

```
Get Navigation data for the Character. Returns null if there is no associated nav data.
```

<a id="sym-1301120"></a>

## UCharacterMovementComponent::TryToLeaveNavWalking

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1796 · prototype

```
bool UCharacterMovementComponent::TryToLeaveNavWalking()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320435)

Комментарий исходника

```
Checks to see if the current location is not encroaching blocking geometry so the character can leave NavWalking.
Restores collision settings and adjusts character location to avoid getting stuck in geometry.
If it's not possible, MovementMode change will be delayed until character reach collision free spot.
@return True if movement mode was successfully changed
```

<a id="sym-1301121"></a>

## UCharacterMovementComponent::ProjectLocationFromNavMesh

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1803 · prototype

```
FVector UCharacterMovementComponent::ProjectLocationFromNavMesh(float DeltaSeconds,const FVector & CurrentFeetLocation,const FVector & TargetNavLocation,float UpOffset,float DownOffset)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320419)

Комментарий исходника

```
Attempts to better align navmesh walking characters with underlying geometry (sometimes 
navmesh can differ quite significantly from geometry).
Updates CachedProjectedNavMeshHitResult, access this for more info about hits.
```

<a id="sym-1301122"></a>

## UCharacterMovementComponent::FindBestNavMeshLocation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1806 · prototype

```
void UCharacterMovementComponent::FindBestNavMeshLocation(const FVector & TraceStart,const FVector & TraceEnd,const FVector & CurrentFeetLocation,const FVector & TargetNavLocation,FHitResult & OutHitResult) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320420)

Комментарий исходника

```
Performs trace for ProjectLocationFromNavMesh
```

<a id="sym-1301123"></a>

## UCharacterMovementComponent::ShouldComputeAccelerationToReachRequestedVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1812 · prototype

```
bool UCharacterMovementComponent::ShouldComputeAccelerationToReachRequestedVelocity(const float RequestedSpeed) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320353)

Комментарий исходника

```
When a character requests a velocity (like when following a path), this method returns true if when we should compute the 
acceleration toward requested velocity (including friction). If it returns false, it will snap instantly to requested velocity.
```

<a id="sym-1301124"></a>

## UCharacterMovementComponent::OnTeleported

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1816 · prototype

```
void UCharacterMovementComponent::OnTeleported()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320436)

Комментарий исходника

```
Called by owning Character upon successful teleport from AActor::TeleportTo().
```

<a id="sym-1301125"></a>

## UCharacterMovementComponent::Crouch

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1823 · prototype

```
void UCharacterMovementComponent::Crouch(bool bClientSimulation=false)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320331)

Комментарий исходника

```
Checks if new capsule size fits (no encroachment), and call CharacterOwner->OnStartCrouch() if successful.
In general you should set bWantsToCrouch instead to have the crouch persist during movement, or just use the crouch functions on the owning Character.
@param	bClientSimulation	true when called when bIsCrouched is replicated to non owned clients, to update collision cylinder and offset.
```

<a id="sym-1301126"></a>

## UCharacterMovementComponent::UnCrouch

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1829 · prototype

```
void UCharacterMovementComponent::UnCrouch(bool bClientSimulation=false)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320332)

Комментарий исходника

```
Checks if default capsule size fits (no encroachment), and trigger OnEndCrouch() on the owner if successful.
@param	bClientSimulation	true when called when bIsCrouched is replicated to non owned clients, to update collision cylinder and offset.
```

<a id="sym-1301127"></a>

## UCharacterMovementComponent::CanCrouchInCurrentState

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1832 · prototype

```
bool UCharacterMovementComponent::CanCrouchInCurrentState() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320328)

Комментарий исходника

```
Returns true if the character is allowed to crouch in the current state. By default it is allowed when walking or falling, if CanEverCrouch() is true.
```

<a id="sym-1301128"></a>

## UCharacterMovementComponent::SetCrouchedHalfHeight

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1836 · prototype

```
void UCharacterMovementComponent::SetCrouchedHalfHeight(const float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320329)

Комментарий исходника

```
Sets collision half-height when crouching and updates dependent computations
```

<a id="sym-1301129"></a>

## UCharacterMovementComponent::GetCrouchedHalfHeight

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1840 · prototype

```
float UCharacterMovementComponent::GetCrouchedHalfHeight() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320330)

Комментарий исходника

```
Returns the collision half-height when crouching (component scale is applied separately)
```

<a id="sym-1301130"></a>

## UCharacterMovementComponent::CheckLedgeDirection

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1843 · prototype

```
bool UCharacterMovementComponent::CheckLedgeDirection(const FVector & OldLocation,const FVector & SideStep,const FFindFloorResult & OldFloor) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320405)

Комментарий исходника

```
Returns true if there is a suitable floor SideStep from current position.
```

<a id="sym-1301131"></a>

## UCharacterMovementComponent::GetLedgeMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1849 · prototype

```
FVector UCharacterMovementComponent::GetLedgeMove(const FVector & OldLocation,const FVector & Delta,const FFindFloorResult & OldFloor) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320406)

Комментарий исходника

```
@param Delta is the current move delta (which ended up going over a ledge).
@return new delta which moves along the ledge
```

<a id="sym-1301132"></a>

## UCharacterMovementComponent::CheckFall

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1852 · prototype

```
bool UCharacterMovementComponent::CheckFall(const FFindFloorResult & OldFloor,const FHitResult & Hit,const FVector & Delta,const FVector & OldLocation,float remainingTime,float timeTick,int32 Iterations,bool bMustJump)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320408)

Комментарий исходника

```
Check if pawn is falling
```

<a id="sym-1301133"></a>

## UCharacterMovementComponent::RevertMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1855 · prototype

```
void UCharacterMovementComponent::RevertMove(const FVector & OldLocation,UPrimitiveComponent * OldBase,const FVector & InOldBaseLocation,const FFindFloorResult & OldFloor,bool bFailMove)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320409)

<a id="sym-1301134"></a>

## UCharacterMovementComponent::RevertMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1861 · prototype

```
void UCharacterMovementComponent::RevertMove(const FVector & OldLocation,FMovementBaseInterfaceData * OldMovementBaseInterfaceData,const FVector & InOldBaseLocation,const FFindFloorResult & OldFloor,bool bFailMove)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320411)

Комментарий исходника

```
Revert to previous position OldLocation, return to being based on OldBase.
 if bFailMove, stop movement and notify controller
```

<a id="sym-1301135"></a>

## UCharacterMovementComponent::PhysicsRotation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1864 · prototype

```
void UCharacterMovementComponent::PhysicsRotation(float DeltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320441)

Комментарий исходника

```
Perform rotation over deltaTime
```

<a id="sym-1301136"></a>

## UCharacterMovementComponent::ShouldRemainVertical

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1867 · prototype

```
bool UCharacterMovementComponent::ShouldRemainVertical() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320440)

Комментарий исходника

```
if true, DesiredRotation will be restricted to only Yaw component in PhysicsRotation()
```

<a id="sym-1301137"></a>

## UCharacterMovementComponent::PhysicsVolumeChanged

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1870 · prototype

```
void UCharacterMovementComponent::PhysicsVolumeChanged(class APhysicsVolume * NewVolume)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320442)

Комментарий исходника

```
Delegate when PhysicsVolume of UpdatedComponent has been changed *
```

<a id="sym-1301138"></a>

## UCharacterMovementComponent::SetDefaultMovementMode

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1873 · prototype

```
void UCharacterMovementComponent::SetDefaultMovementMode()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320290)

Комментарий исходника

```
Set movement mode to the default based on the current physics volume.
```

<a id="sym-1301139"></a>

## UCharacterMovementComponent::MoveSmooth

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1882 · prototype

```
void UCharacterMovementComponent::MoveSmooth(const FVector & InVelocity,const float DeltaSeconds,FStepDownResult * OutStepDownResult=NULL)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320448)

Комментарий исходника

```
Moves along the given movement direction using simple movement rules based on the current movement mode (usually used by simulated proxies).

@param InVelocity:			Velocity of movement
@param DeltaSeconds:			Time over which movement occurs
@param OutStepDownResult:	[Out] If non-null, and a floor check is performed, this will be updated to reflect that result.
```

<a id="sym-1301140"></a>

## UCharacterMovementComponent::UpdateProxyAcceleration

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1889 · prototype

```
void UCharacterMovementComponent::UpdateProxyAcceleration()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320449)

Комментарий исходника

```
Used during SimulateMovement for proxies, this computes a new value for Acceleration before running proxy simulation.
The base implementation simply derives a value from the normalized Velocity value, which may help animations that want some indication of the direction of movement.
Proxies don't implement predictive acceleration by default so this value is not used for the actual simulation.
```

<a id="sym-1301141"></a>

## UCharacterMovementComponent::SetUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1891 · prototype

```
void UCharacterMovementComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320276)

<a id="sym-1301142"></a>

## UCharacterMovementComponent::GetMovementName

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1894 · prototype

```
FString UCharacterMovementComponent::GetMovementName() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320472)

Комментарий исходника

```
Returns MovementMode string
```

<a id="sym-1301143"></a>

## UCharacterMovementComponent::AddImpulse

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1907 · prototype

```
void UCharacterMovementComponent::AddImpulse(FVector Impulse,bool bVelocityChange=false)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320446)

Комментарий исходника

```
Add impulse to character. Impulses are accumulated each tick and applied together
so multiple calls to this function will accumulate.
An impulse is an instantaneous force, usually applied once. If you want to continually apply
forces each frame, use AddForce().
Note that changing the momentum of characters like this can change the movement mode.

@param	Impulse				Impulse to apply.
@param	bVelocityChange		Whether or not the impulse is relative to mass.
```

<a id="sym-1301144"></a>

## UCharacterMovementComponent::AddForce

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1920 · prototype

```
void UCharacterMovementComponent::AddForce(FVector Force)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320447)

Комментарий исходника

```
Add force to character. Forces are accumulated each tick and applied together
so multiple calls to this function will accumulate.
Forces are scaled depending on timestep, so they can be applied each frame. If you want an
instantaneous force, use AddImpulse.
Adding a force always takes the actor's mass into account.
Note that changing the momentum of characters like this can change the movement mode.

@param	Force			Force to apply.
```

<a id="sym-1301145"></a>

## UCharacterMovementComponent::DisplayDebug

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1930 · prototype

```
void UCharacterMovementComponent::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320473)

Комментарий исходника

```
Draw important variables on canvas.  Character will call DisplayDebug() on the current ViewTarget when the ShowDebug exec is used

@param Canvas - Canvas to draw on
@param DebugDisplay - Contains information about what debug data to display
@param YL - Height of the current font
@param YPos - Y position on Canvas. YPos += YL, gives position to draw text for next debug line.
```

<a id="sym-1301146"></a>

## UCharacterMovementComponent::VisualizeMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1935 · prototype

```
float UCharacterMovementComponent::VisualizeMovement() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320474)

Комментарий исходника

```
Draw in-world debug information for character movement (called with p.VisualizeMovement > 0).
```

<a id="sym-1301147"></a>

## UCharacterMovementComponent::CheckWaterJump

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1938 · prototype

```
bool UCharacterMovementComponent::CheckWaterJump(FVector CheckPoint,FVector & WallNormal)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320445)

Комментарий исходника

```
Check if swimming pawn just ran into edge of the pool and should jump out.
```

<a id="sym-1301148"></a>

## UCharacterMovementComponent::CanWalkOffLedges

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1941 · prototype

```
bool UCharacterMovementComponent::CanWalkOffLedges() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320407)

Комментарий исходника

```
Returns whether this pawn is currently allowed to walk off ledges
```

<a id="sym-1301149"></a>

## UCharacterMovementComponent::GetPerchRadiusThreshold

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1945 · prototype

```
float UCharacterMovementComponent::GetPerchRadiusThreshold() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320463)

Комментарий исходника

```
Returns The distance from the edge of the capsule within which we don't allow the character to perch on the edge of a surface.
```

<a id="sym-1301150"></a>

## UCharacterMovementComponent::GetValidPerchRadius

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1952 · prototype

```
float UCharacterMovementComponent::GetValidPerchRadius() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320464)

Комментарий исходника

```
Returns the radius within which we can stand on the edge of a surface without falling (if this is a walkable surface).
Simply computed as the capsule radius minus the result of GetPerchRadiusThreshold().
```

<a id="sym-1301151"></a>

## UCharacterMovementComponent::IsWalkable

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1956 · prototype

```
bool UCharacterMovementComponent::IsWalkable(const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320450)

Комментарий исходника

```
Return true if the hit result should be considered a walkable surface for the character.
```

<a id="sym-1301152"></a>

## UCharacterMovementComponent::GetWalkableFloorAngle

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1959 · function

```
float UCharacterMovementComponent::GetWalkableFloorAngle() const
```

AST · строки 1959–1959

```
1959 Возвращает WalkableFloorAngle
```

<a id="sym-1301153"></a>

## UCharacterMovementComponent::K2_GetWalkableFloorAngle

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1963 · prototype

```
float UCharacterMovementComponent::K2_GetWalkableFloorAngle() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320453)

Комментарий исходника

```
Get the max angle in degrees of a walkable surface for the character.
```

<a id="sym-1301154"></a>

## UCharacterMovementComponent::SetWalkableFloorAngle

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1967 · prototype

```
void UCharacterMovementComponent::SetWalkableFloorAngle(float InWalkableFloorAngle)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320451)

Комментарий исходника

```
Set the max angle in degrees of a walkable surface for the character. Also computes WalkableFloorZ.
```

<a id="sym-1301155"></a>

## UCharacterMovementComponent::GetWalkableFloorZ

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1970 · function

```
float UCharacterMovementComponent::GetWalkableFloorZ() const
```

AST · строки 1970–1970

```
1970 Возвращает WalkableFloorZ
```

<a id="sym-1301156"></a>

## UCharacterMovementComponent::K2_GetWalkableFloorZ

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1974 · prototype

```
float UCharacterMovementComponent::K2_GetWalkableFloorZ() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320454)

Комментарий исходника

```
Get the Z component of the normal of the steepest walkable surface for the character. Any lower than this and it is not walkable.
```

<a id="sym-1301157"></a>

## UCharacterMovementComponent::SetWalkableFloorZ

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1978 · prototype

```
void UCharacterMovementComponent::SetWalkableFloorZ(float InWalkableFloorZ)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320452)

Комментарий исходника

```
Set the Z component of the normal of the steepest walkable surface for the character. Also computes WalkableFloorAngle.
```

<a id="sym-1301158"></a>

## UCharacterMovementComponent::PrePhysicsTickComponent

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1984 · prototype

```
void UCharacterMovementComponent::PrePhysicsTickComponent(float DeltaTime,FCharacterMovementComponentPrePhysicsTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320301)

Комментарий исходника

```
Tick function called before physics
```

<a id="sym-1301159"></a>

## UCharacterMovementComponent::PostPhysicsTickComponent

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1991 · prototype

```
void UCharacterMovementComponent::PostPhysicsTickComponent(float DeltaTime,FCharacterMovementComponentPostPhysicsTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320302)

Комментарий исходника

```
Tick function called after physics (sync scene) has finished simulation, before cloth
```

<a id="sym-1301160"></a>

## UCharacterMovementComponent::PhysWalking

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1995 · prototype

```
void UCharacterMovementComponent::PhysWalking(float deltaTime,int32 Iterations)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320416)

Комментарий исходника

```
@note Movement update functions should only be called through StartNewPhysics()
```

<a id="sym-1301161"></a>

## UCharacterMovementComponent::PhysNavWalking

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1998 · prototype

```
void UCharacterMovementComponent::PhysNavWalking(float deltaTime,int32 Iterations)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320417)

Комментарий исходника

```
@note Movement update functions should only be called through StartNewPhysics()
```

<a id="sym-1301162"></a>

## UCharacterMovementComponent::PhysFlying

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2001 · prototype

```
void UCharacterMovementComponent::PhysFlying(float deltaTime,int32 Iterations)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320388)

Комментарий исходника

```
@note Movement update functions should only be called through StartNewPhysics()
```

<a id="sym-1301163"></a>

## UCharacterMovementComponent::PhysSwimming

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2004 · prototype

```
void UCharacterMovementComponent::PhysSwimming(float deltaTime,int32 Iterations)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320393)

Комментарий исходника

```
@note Movement update functions should only be called through StartNewPhysics()
```

<a id="sym-1301164"></a>

## UCharacterMovementComponent::PhysCustom

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2007 · prototype

```
void UCharacterMovementComponent::PhysCustom(float deltaTime,int32 Iterations)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320426)

Комментарий исходника

```
@note Movement update functions should only be called through StartNewPhysics()
```

<a id="sym-1301165"></a>

## UCharacterMovementComponent::HandleSwimmingWallHit

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2010 · prototype

```
void UCharacterMovementComponent::HandleSwimmingWallHit(const FHitResult & Hit,float DeltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320392)

Комментарий исходника

```
Allow custom handling when character hits a wall while swimming.
```

<a id="sym-1301166"></a>

## UCharacterMovementComponent::ComputeGroundMovementDelta

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2022 · prototype

```
FVector UCharacterMovementComponent::ComputeGroundMovementDelta(const FVector & Delta,const FHitResult & RampHit,const bool bHitFromLineTrace) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320412)

Комментарий исходника

```
Compute a vector of movement, given a delta and a hit result of the surface we are on.

@param Delta:				Attempted movement direction
@param RampHit:				Hit result of sweep that found the ramp below the capsule
@param bHitFromLineTrace:	Whether the floor trace came from a line trace

@return If on a walkable surface, this returns a vector that moves parallel to the surface. The magnitude may be scaled if bMaintainHorizontalGroundVelocity is true.
If a ramp vector can't be computed, this will just return Delta.
```

<a id="sym-1301167"></a>

## UCharacterMovementComponent::MoveAlongFloor

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2032 · prototype

```
void UCharacterMovementComponent::MoveAlongFloor(const FVector & InVelocity,float DeltaSeconds,FStepDownResult * OutStepDownResult=NULL)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320414)

Комментарий исходника

```
Move along the floor, using CurrentFloor and ComputeGroundMovementDelta() to get a movement direction.
If a second walkable surface is hit, it will also be moved along using the same approach.

@param InVelocity:			Velocity of movement
@param DeltaSeconds:			Time over which movement occurs
@param OutStepDownResult:	[Out] If non-null, and a floor check is performed, this will be updated to reflect that result.
```

<a id="sym-1301168"></a>

## UCharacterMovementComponent::OnCharacterStuckInGeometry

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2035 · prototype

```
void UCharacterMovementComponent::OnCharacterStuckInGeometry(const FHitResult * Hit)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320413)

Комментарий исходника

```
Notification that the character is stuck in geometry.  Only called during walking movement.
```

<a id="sym-1301169"></a>

## UCharacterMovementComponent::MaintainHorizontalGroundVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2041 · prototype

```
void UCharacterMovementComponent::MaintainHorizontalGroundVelocity()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320415)

Комментарий исходника

```
Adjusts velocity when walking so that Z velocity is zero.
When bMaintainHorizontalGroundVelocity is false, also rescales the velocity vector to maintain the original magnitude, but in the horizontal direction.
```

<a id="sym-1301170"></a>

## UCharacterMovementComponent::GetPenetrationAdjustment

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2044 · prototype

```
FVector UCharacterMovementComponent::GetPenetrationAdjustment(const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320339)

Комментарий исходника

```
Overridden to enforce max distances based on hit geometry.
```

<a id="sym-1301171"></a>

## UCharacterMovementComponent::ResolvePenetrationImpl

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2047 · prototype

```
bool UCharacterMovementComponent::ResolvePenetrationImpl(const FVector & Adjustment,const FHitResult & Hit,const FQuat & NewRotation)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320340)

Комментарий исходника

```
Overridden to set bJustTeleported to true, so we don't make incorrect velocity calculations based on adjusted movement.
```

<a id="sym-1301172"></a>

## UCharacterMovementComponent::HandleImpact

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2050 · prototype

```
void UCharacterMovementComponent::HandleImpact(const FHitResult & Hit,float TimeSlice=0.f,const FVector & MoveDelta=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320470)

Комментарий исходника

```
Handle a blocking impact. Calls ApplyImpactPhysicsForces for the hit, if bEnablePhysicsInteraction is true.
```

<a id="sym-1301173"></a>

## UCharacterMovementComponent::ApplyImpactPhysicsForces

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2058 · prototype

```
void UCharacterMovementComponent::ApplyImpactPhysicsForces(const FHitResult & Impact,const FVector & ImpactAcceleration,const FVector & ImpactVelocity)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320471)

Комментарий исходника

```
Apply physics forces to the impacted component, if bEnablePhysicsInteraction is true.
@param Impact				HitResult that resulted in the impact
@param ImpactAcceleration	Acceleration of the character at the time of impact
@param ImpactVelocity		Velocity of the character at the time of impact
```

<a id="sym-1301174"></a>

## UCharacterMovementComponent::SlideAlongSurface

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2061 · prototype

```
float UCharacterMovementComponent::SlideAlongSurface(const FVector & Delta,float Time,const FVector & Normal,FHitResult & Hit,bool bHandleImpact)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320341)

Комментарий исходника

```
Custom version of SlideAlongSurface that handles different movement modes separately; namely during walking physics we might not want to slide up slopes.
```

<a id="sym-1301175"></a>

## UCharacterMovementComponent::TwoWallAdjust

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2064 · prototype

```
void UCharacterMovementComponent::TwoWallAdjust(FVector & WorldSpaceDelta,const FHitResult & Hit,const FVector & OldHitNormal) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320342)

Комментарий исходника

```
Custom version that allows upwards slides when walking if the surface is walkable.
```

<a id="sym-1301176"></a>

## UCharacterMovementComponent::ComputeSlideVector

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2076 · prototype

```
FVector UCharacterMovementComponent::ComputeSlideVector(const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320343)

Комментарий исходника

```
Calculate slide vector along a surface.
Has special treatment when falling, to avoid boosting up slopes (calling HandleSlopeBoosting() in this case).

@param Delta:	Attempted move.
@param Time:		Amount of move to apply (between 0 and 1).
@param Normal:	Normal opposed to movement. Not necessarily equal to Hit.Normal (but usually is).
@param Hit:		HitResult of the move that resulted in the slide.
@return			New deflected vector of movement.
```

<a id="sym-1301177"></a>

## UCharacterMovementComponent::HandleSlopeBoosting

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2087 · prototype

```
FVector UCharacterMovementComponent::HandleSlopeBoosting(const FVector & SlideResult,const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320344)

Комментарий исходника

```
Limit the slide vector when falling if the resulting slide might boost the character faster upwards.
@param SlideResult:	Vector of movement for the slide (usually the result of ComputeSlideVector)
@param Delta:		Original attempted move
@param Time:			Amount of move to apply (between 0 and 1).
@param Normal:		Normal opposed to movement. Not necessarily equal to Hit.Normal (but usually is).
@param Hit:			HitResult of the move that resulted in the slide.
@return:				New slide result.
```

<a id="sym-1301178"></a>

## UCharacterMovementComponent::ApplyVelocityBraking

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2090 · prototype

```
void UCharacterMovementComponent::ApplyVelocityBraking(float DeltaTime,float Friction,float BrakingDeceleration)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320387)

Комментарий исходника

```
Slows towards stop.
```

<a id="sym-1301179"></a>

## UCharacterMovementComponent::IsWithinEdgeTolerance

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2099 · prototype

```
bool UCharacterMovementComponent::IsWithinEdgeTolerance(const FVector & CapsuleLocation,const FVector & TestImpactPoint,const float CapsuleRadius) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320455)

Комментарий исходника

```
Return true if the 2D distance to the impact point is inside the edge tolerance (CapsuleRadius minus a small rejection threshold).
Useful for rejecting adjacent hits when finding a floor or landing spot.
```

<a id="sym-1301180"></a>

## UCharacterMovementComponent::FindFloor

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2110 · prototype

```
void UCharacterMovementComponent::FindFloor(const FVector & CapsuleLocation,FFindFloorResult & OutFloorResult,bool bCanUseCachedLocation,const FHitResult * DownwardSweepResult=NULL) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320457)

Комментарий исходника

```
Sweeps a vertical trace to find the floor for the capsule at the given location. Will attempt to perch if ShouldComputePerchResult() returns true for the downward sweep result.
No floor will be found if collision is disabled on the capsule!

@param CapsuleLocation		Location where the capsule sweep should originate
@param OutFloorResult		[Out] Contains the result of the floor check. The HitResult will contain the valid sweep or line test upon success, or the result of the sweep upon failure.
@param bCanUseCachedLocation If true, may use a cached value (can be used to avoid unnecessary floor tests, if for example the capsule was not moving since the last test).
@param DownwardSweepResult	If non-null and it contains valid blocking hit info, this will be used as the result of a downward sweep test instead of doing it as part of the update.
```

<a id="sym-1301181"></a>

## UCharacterMovementComponent::K2_FindFloor

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2120 · prototype

```
void UCharacterMovementComponent::K2_FindFloor(FVector CapsuleLocation,FFindFloorResult & FloorResult) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320458)

Комментарий исходника

```
Sweeps a vertical trace to find the floor for the capsule at the given location. Will attempt to perch if ShouldComputePerchResult() returns true for the downward sweep result.
No floor will be found if collision is disabled on the capsule!

@param CapsuleLocation		Location where the capsule sweep should originate
@param FloorResult			Result of the floor check
```

<a id="sym-1301182"></a>

## UCharacterMovementComponent::ComputeFloorDist

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2135 · prototype

```
void UCharacterMovementComponent::ComputeFloorDist(const FVector & CapsuleLocation,float LineDistance,float SweepDistance,FFindFloorResult & OutFloorResult,float SweepRadius,const FHitResult * DownwardSweepResult=NULL) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320456)

Комментарий исходника

```
Compute distance to the floor from bottom sphere of capsule and store the result in OutFloorResult.
This distance is the swept distance of the capsule to the first point impacted by the lower hemisphere, or distance from the bottom of the capsule in the case of a line trace.
This function does not care if collision is disabled on the capsule (unlike FindFloor).
@see FindFloor

@param CapsuleLocation:	Location of the capsule used for the query
@param LineDistance:		If non-zero, max distance to test for a simple line check from the capsule base. Used only if the sweep test fails to find a walkable floor, and only returns a valid result if the impact normal is a walkable normal.
@param SweepDistance:	If non-zero, max distance to use when sweeping a capsule downwards for the test. MUST be greater than or equal to the line distance.
@param OutFloorResult:	Result of the floor check. The HitResult will contain the valid sweep or line test upon success, or the result of the sweep upon failure.
@param SweepRadius:		The radius to use for sweep tests. Should be <= capsule radius.
@param DownwardSweepResult:	If non-null and it contains valid blocking hit info, this will be used as the result of a downward sweep test instead of doing it as part of the update.
```

<a id="sym-1301183"></a>

## UCharacterMovementComponent::K2_ComputeFloorDist

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2149 · prototype

```
void UCharacterMovementComponent::K2_ComputeFloorDist(FVector CapsuleLocation,float LineDistance,float SweepDistance,float SweepRadius,FFindFloorResult & FloorResult) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320459)

Комментарий исходника

```
Compute distance to the floor from bottom sphere of capsule and store the result in FloorResult.
This distance is the swept distance of the capsule to the first point impacted by the lower hemisphere, or distance from the bottom of the capsule in the case of a line trace.
This function does not care if collision is disabled on the capsule (unlike FindFloor).

@param CapsuleLocation		Location where the capsule sweep should originate
@param LineDistance			If non-zero, max distance to test for a simple line check from the capsule base. Used only if the sweep test fails to find a walkable floor, and only returns a valid result if the impact normal is a walkable normal.
@param SweepDistance			If non-zero, max distance to use when sweeping a capsule downwards for the test. MUST be greater than or equal to the line distance.
@param SweepRadius			The radius to use for sweep tests. Should be <= capsule radius.
@param FloorResult			Result of the floor check
```

<a id="sym-1301184"></a>

## UCharacterMovementComponent::FloorSweepTest

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2164 · prototype

```
bool UCharacterMovementComponent::FloorSweepTest(struct FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParam) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320460)

Комментарий исходника

```
Sweep against the world and return the first blocking hit.
Intended for tests against the floor, because it may change the result of impacts on the lower area of the test (especially if bUseFlatBaseForFloorChecks is true).

@param OutHit			First blocking hit found.
@param Start				Start location of the capsule.
@param End				End location of the capsule.
@param TraceChannel		The 'channel' that this trace is in, used to determine which components to hit.
@param CollisionShape	Capsule collision shape.
@param Params			Additional parameters used for the trace.
@param ResponseParam		ResponseContainer to be used for this trace.
@return True if OutHit contains a blocking hit entry.
```

<a id="sym-1301185"></a>

## UCharacterMovementComponent::IsValidLandingSpot

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2175 · prototype

```
bool UCharacterMovementComponent::IsValidLandingSpot(const FVector & CapsuleLocation,const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320461)

Комментарий исходника

```
Verify that the supplied hit result is a valid landing spot when falling.
```

<a id="sym-1301186"></a>

## UCharacterMovementComponent::ShouldCheckForValidLandingSpot

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2181 · prototype

```
bool UCharacterMovementComponent::ShouldCheckForValidLandingSpot(float DeltaTime,const FVector & Delta,const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320462)

Комментарий исходника

```
Determine whether we should try to find a valid landing spot after an impact with an invalid one (based on the Hit result).
For example, landing on the lower portion of the capsule on the edge of geometry may be a walkable surface, but could have reported an unwalkable impact normal.
```

<a id="sym-1301187"></a>

## UCharacterMovementComponent::ShouldComputePerchResult

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2190 · prototype

```
bool UCharacterMovementComponent::ShouldComputePerchResult(const FHitResult & InHit,bool bCheckRadius=true) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320465)

Комментарий исходника

```
Check if the result of a sweep test (passed in InHit) might be a valid location to perch, in which case we should use ComputePerchResult to validate the location.
@see ComputePerchResult
@param InHit:			Result of the last sweep test before this query.
@param bCheckRadius:		If true, only allow the perch test if the impact point is outside the radius returned by GetValidPerchRadius().
@return Whether perching may be possible, such that ComputePerchResult can return a valid result.
```

<a id="sym-1301188"></a>

## UCharacterMovementComponent::ComputePerchResult

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2204 · prototype

```
bool UCharacterMovementComponent::ComputePerchResult(const float TestRadius,const FHitResult & InHit,const float InMaxFloorDist,FFindFloorResult & OutPerchFloorResult) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320466)

Комментарий исходника

```
Compute the sweep result of the smaller capsule with radius specified by GetValidPerchRadius(),
and return true if the sweep contacts a valid walkable normal within InMaxFloorDist of InHit.ImpactPoint.
This may be used to determine if the capsule can or cannot stay at the current location if perched on the edge of a small ledge or unwalkable surface.
Note: Only returns a valid result if ShouldComputePerchResult returned true for the supplied hit value.

@param TestRadius:			Radius to use for the sweep, usually GetValidPerchRadius().
@param InHit:				Result of the last sweep test before the query.
@param InMaxFloorDist:		Max distance to floor allowed by perching, from the supplied contact point (InHit.ImpactPoint).
@param OutPerchFloorResult:	Contains the result of the perch floor test.
@return True if the current location is a valid spot at which to perch.
```

<a id="sym-1301189"></a>

## UCharacterMovementComponent::CapsuleTouched

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2211 · prototype

```
void UCharacterMovementComponent::CapsuleTouched(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320563)

Комментарий исходника

```
Called when the collision capsule touches another primitive component
```

<a id="sym-1301190"></a>

## UCharacterMovementComponent::GetPawnCapsuleExtent

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2219 · prototype

```
FVector UCharacterMovementComponent::GetPawnCapsuleExtent(const EShrinkCapsuleExtent ShrinkMode,const float CustomShrinkAmount=0.f) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320280)

Комментарий исходника

```
Get the capsule extent for the Pawn owner, possibly reduced in size depending on ShrinkMode.
@param ShrinkMode			Controls the way the capsule is resized.
@param CustomShrinkAmount	The amount to shrink the capsule, used only for ShrinkModes that specify custom.
@return The capsule extent of the Pawn owner, possibly reduced in size depending on ShrinkMode.
```

<a id="sym-1301191"></a>

## UCharacterMovementComponent::GetPawnCapsuleCollisionShape

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2226 · prototype

```
FCollisionShape UCharacterMovementComponent::GetPawnCapsuleCollisionShape(const EShrinkCapsuleExtent ShrinkMode,const float CustomShrinkAmount=0.f) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320279)

Комментарий исходника

```
Get the collision shape for the Pawn owner, possibly reduced in size depending on ShrinkMode.
@param ShrinkMode			Controls the way the capsule is resized.
@param CustomShrinkAmount	The amount to shrink the capsule, used only for ShrinkModes that specify custom.
@return The capsule extent of the Pawn owner, possibly reduced in size depending on ShrinkMode.
```

<a id="sym-1301192"></a>

## UCharacterMovementComponent::AdjustProxyCapsuleSize

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2231 · prototype

```
void UCharacterMovementComponent::AdjustProxyCapsuleSize()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320303)

Комментарий исходника

```
Adjust the size of the capsule on simulated proxies, to avoid overlaps due to replication rounding.
Changes to the capsule size on the proxy should set bShrinkProxyCapsule=true and possibly call AdjustProxyCapsuleSize() immediately if applicable.
```

<a id="sym-1301193"></a>

## UCharacterMovementComponent::ConstrainInputAcceleration

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2234 · prototype

```
FVector UCharacterMovementComponent::ConstrainInputAcceleration(const FVector & InputAcceleration) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320477)

Комментарий исходника

```
Enforce constraints on input given current state. For instance, don't move upwards if walking and looking up.
```

<a id="sym-1301194"></a>

## UCharacterMovementComponent::ScaleInputAcceleration

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2237 · prototype

```
FVector UCharacterMovementComponent::ScaleInputAcceleration(const FVector & InputAcceleration) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320478)

Комментарий исходника

```
Scale input acceleration, based on movement acceleration rate.
```

<a id="sym-1301195"></a>

## UCharacterMovementComponent::OnMovementUpdated

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2243 · prototype

```
void UCharacterMovementComponent::OnMovementUpdated(float DeltaSeconds,const FVector & OldLocation,const FVector & OldVelocity)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320326)

Комментарий исходника

```
Event triggered at the end of a movement update. If scoped movement updates are enabled (bEnableScopedMovementUpdates), this is within such a scope.
If that is not desired, bind to the CharacterOwner's OnMovementUpdated event instead, as that is triggered after the scoped movement update.
```

<a id="sym-1301196"></a>

## UCharacterMovementComponent::CallMovementUpdateDelegate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2246 · prototype

```
void UCharacterMovementComponent::CallMovementUpdateDelegate(float DeltaSeconds,const FVector & OldLocation,const FVector & OldVelocity)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320325)

Комментарий исходника

```
Internal function to call OnMovementUpdated delegate on CharacterOwner.
```

<a id="sym-1301197"></a>

## UCharacterMovementComponent::OnUnableToFollowBaseMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2255 · prototype

```
void UCharacterMovementComponent::OnUnableToFollowBaseMove(const FVector & DeltaPosition,const FVector & OldLocation,const FHitResult & MoveOnBaseHit)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320319)

Комментарий исходника

```
Event triggered when we are moving on a base but we are not able to move the full DeltaPosition because something has blocked us.
Note: MoveComponentFlags includes the flag to ignore the movement base while this event is fired.
@param DeltaPosition		How far we tried to move with the base.
@param OldLocation		Location before we tried to move with the base.
@param MoveOnBaseHit		Hit result for the object we hit when trying to move with the base.
```

<a id="sym-1301198"></a>

## UCharacterMovementComponent::AccumulateRootMotionForAsync

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2260 · prototype

```
void UCharacterMovementComponent::AccumulateRootMotionForAsync(float DeltaSeconds,FRootMotionAsyncData & RootMotion)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320623)

Комментарий исходника

```
Prepare root motion to be passed on to physics thread
```

<a id="sym-1301199"></a>

## UCharacterMovementComponent::FillAsyncInput

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2262 · prototype

```
void UCharacterMovementComponent::FillAsyncInput(const FVector & InputVector,FCharacterMovementComponentAsyncInput & AsyncInput)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320624)

Комментарий исходника

```
Prepare inputs for asynchronous simulation on physics thread
```

<a id="sym-1301200"></a>

## UCharacterMovementComponent::BuildAsyncInput

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2263 · prototype

```
void UCharacterMovementComponent::BuildAsyncInput()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320625)

<a id="sym-1301201"></a>

## UCharacterMovementComponent::PostBuildAsyncInput

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2264 · prototype

```
void UCharacterMovementComponent::PostBuildAsyncInput()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320626)

<a id="sym-1301202"></a>

## UCharacterMovementComponent::ApplyAsyncOutput

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2266 · prototype

```
void UCharacterMovementComponent::ApplyAsyncOutput(FCharacterMovementComponentAsyncOutput & Output)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320627)

Комментарий исходника

```
Apply outputs from async sim.
```

<a id="sym-1301203"></a>

## UCharacterMovementComponent::ProcessAsyncOutput

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2267 · prototype

```
void UCharacterMovementComponent::ProcessAsyncOutput()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320628)

<a id="sym-1301204"></a>

## UCharacterMovementComponent::RegisterAsyncCallback

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2270 · prototype

```
void UCharacterMovementComponent::RegisterAsyncCallback()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320629)

Комментарий исходника

```
Register async callback with physics system.
```

<a id="sym-1301205"></a>

## UCharacterMovementComponent::IsAsyncCallbackRegistered

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2271 · prototype

```
bool UCharacterMovementComponent::IsAsyncCallbackRegistered() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320630)

<a id="sym-1301206"></a>

## UCharacterMovementComponent::FindNavFloor

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2281 · prototype

```
bool UCharacterMovementComponent::FindNavFloor(const FVector & TestLocation,FNavLocation & NavFloorLocation) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320418)

Комментарий исходника

```
Project a location to navmesh to find adjusted height.
@param TestLocation		Location to project
@param NavFloorLocation	Location on navmesh
@return True if projection was performed (successfully or not)
```

<a id="sym-1301207"></a>

## UCharacterMovementComponent::PerformMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2291 · prototype

```
void UCharacterMovementComponent::PerformMovement(float DeltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320323)

Комментарий исходника

```
Perform movement on an autonomous client
```

<a id="sym-1301208"></a>

## UCharacterMovementComponent::SimulatedTick

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2294 · prototype

```
void UCharacterMovementComponent::SimulatedTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320304)

Комментарий исходника

```
Special Tick for Simulated Proxies
```

<a id="sym-1301209"></a>

## UCharacterMovementComponent::SimulateMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2297 · prototype

```
void UCharacterMovementComponent::SimulateMovement(float DeltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320309)

Комментарий исходника

```
Simulate movement on a non-owning client. Called by SimulatedTick().
```

<a id="sym-1301210"></a>

## UCharacterMovementComponent::ServerAutonomousProxyTick

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2303 · function

```
void UCharacterMovementComponent::ServerAutonomousProxyTick(float DeltaSeconds)
```

AST · строки 2303–2303

```
2303 Пустое тело функции.
```

<a id="sym-1301211"></a>

## UCharacterMovementComponent::ForceReplicationUpdate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2308 · prototype

```
void UCharacterMovementComponent::ForceReplicationUpdate()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320475)

Комментарий исходника

```
Force a client update by making it appear on the server that the client hasn't updated in a long time.
```

<a id="sym-1301212"></a>

## UCharacterMovementComponent::ForceClientAdjustment

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2311 · prototype

```
void UCharacterMovementComponent::ForceClientAdjustment()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320476)

Комментарий исходника

```
Force a client adjustment. Resets ServerLastClientAdjustmentTime.
```

<a id="sym-1301213"></a>

## UCharacterMovementComponent::GetNetworkSafeRandomAngleDegrees

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2318 · prototype

```
float UCharacterMovementComponent::GetNetworkSafeRandomAngleDegrees() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320289)

Комментарий исходника

```
Generate a random angle in degrees that is approximately equal between client and server.
Note that in networked games this result changes with low frequency and has a low period,
so should not be used for frequent randomization.
```

<a id="sym-1301214"></a>

## UCharacterMovementComponent::RoundAcceleration

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2321 · prototype

```
FVector UCharacterMovementComponent::RoundAcceleration(FVector InAccel) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320479)

Комментарий исходника

```
Round acceleration, for better consistency and lower bandwidth in networked games.
```

<a id="sym-1301215"></a>

## UCharacterMovementComponent::SendClientAdjustment

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2329 · prototype

```
void UCharacterMovementComponent::SendClientAdjustment()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320546)

Комментарий исходника

```
--------------------------------
Server hook
--------------------------------
```

<a id="sym-1301216"></a>

## UCharacterMovementComponent::ForcePositionUpdate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2330 · prototype

```
bool UCharacterMovementComponent::ForcePositionUpdate(float DeltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320488)

<a id="sym-1301217"></a>

## UCharacterMovementComponent::SmoothCorrection

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2340 · prototype

```
void UCharacterMovementComponent::SmoothCorrection(const FVector & OldLocation,const FQuat & OldRotation,const FVector & NewLocation,const FQuat & NewRotation)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320483)

Комментарий исходника

```
React to new transform from network update. Sets bNetworkSmoothingComplete to false to ensure future smoothing updates.
IMPORTANT: It is expected that this function triggers any movement/transform updates to match the network update if desired.
```

<a id="sym-1301218"></a>

## UCharacterMovementComponent::GetPredictionData_Client

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2343 · prototype

```
class:FNetworkPredictionData_Client * UCharacterMovementComponent::GetPredictionData_Client() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320489)

Комментарий исходника

```
Get prediction data for a client game. Should not be used if not running as a client. Allocates the data on demand and can be overridden to allocate a custom override if desired. Result must be a FNetworkPredictionData_Client_Character.
```

<a id="sym-1301219"></a>

## UCharacterMovementComponent::GetPredictionData_Server

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2345 · prototype

```
class:FNetworkPredictionData_Server * UCharacterMovementComponent::GetPredictionData_Server() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320490)

Комментарий исходника

```
Get prediction data for a server game. Should not be used if not running as a server. Allocates the data on demand and can be overridden to allocate a custom override if desired. Result must be a FNetworkPredictionData_Server_Character.
```

<a id="sym-1301220"></a>

## UCharacterMovementComponent::GetPredictionData_Client_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2347 · prototype

```
class:FNetworkPredictionData_Client_Character * UCharacterMovementComponent::GetPredictionData_Client_Character() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320491)

<a id="sym-1301221"></a>

## UCharacterMovementComponent::GetPredictionData_Server_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2348 · prototype

```
class:FNetworkPredictionData_Server_Character * UCharacterMovementComponent::GetPredictionData_Server_Character() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320492)

<a id="sym-1301222"></a>

## UCharacterMovementComponent::HasPredictionData_Client

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2350 · prototype

```
bool UCharacterMovementComponent::HasPredictionData_Client() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320493)

<a id="sym-1301223"></a>

## UCharacterMovementComponent::HasPredictionData_Server

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2351 · prototype

```
bool UCharacterMovementComponent::HasPredictionData_Server() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320494)

<a id="sym-1301224"></a>

## UCharacterMovementComponent::ResetPredictionData_Client

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2353 · prototype

```
void UCharacterMovementComponent::ResetPredictionData_Client()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320495)

<a id="sym-1301225"></a>

## UCharacterMovementComponent::ResetPredictionData_Server

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2354 · prototype

```
void UCharacterMovementComponent::ResetPredictionData_Server()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320496)

<a id="sym-1301226"></a>

## UCharacterMovementComponent::PackYawAndPitchTo32

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2356 · prototype

```
uint32 UCharacterMovementComponent::PackYawAndPitchTo32(const float Yaw,const float Pitch)
```

[Разбор связанной реализации](symbols-1302.md#sym-1301339)

<a id="sym-1301227"></a>

## UCharacterMovementComponent::SmoothClientPosition

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2370 · prototype

```
void UCharacterMovementComponent::SmoothClientPosition(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320484)

Комментарий исходника

```
Smooth mesh location for network interpolation, based on values set up by SmoothCorrection.
Internally this simply calls SmoothClientPosition_Interpolate() then SmoothClientPosition_UpdateVisuals().
This function is not called when bNetworkSmoothingComplete is true.
@param DeltaSeconds Time since last update.
```

<a id="sym-1301228"></a>

## UCharacterMovementComponent::SmoothClientPosition_Interpolate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2376 · prototype

```
void UCharacterMovementComponent::SmoothClientPosition_Interpolate(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320485)

Комментарий исходника

```
Update interpolation values for client smoothing. Does not change actual mesh location.
Sets bNetworkSmoothingComplete to true when the interpolation reaches the target.
```

<a id="sym-1301229"></a>

## UCharacterMovementComponent::SmoothClientPosition_UpdateVisuals

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2379 · prototype

```
void UCharacterMovementComponent::SmoothClientPosition_UpdateVisuals()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320486)

Комментарий исходника

```
Update mesh location based on interpolated values.
```

<a id="sym-1301230"></a>

## UCharacterMovementComponent::ReplicateMoveToServer

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2405 · prototype

```
void UCharacterMovementComponent::ReplicateMoveToServer(float DeltaTime,const FVector & NewAcceleration)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320498)

Комментарий исходника

```
Perform local movement and send the move to the server.
```

<a id="sym-1301231"></a>

## UCharacterMovementComponent::ClientUpdatePositionAfterServerUpdate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2408 · prototype

```
bool UCharacterMovementComponent::ClientUpdatePositionAfterServerUpdate()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320487)

Комментарий исходника

```
If bUpdatePosition is true, then replay any unacked moves. Returns whether any moves were actually replayed.
```

<a id="sym-1301232"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2411 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(CallServerMove,CallServerMovePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Call the appropriate replicated ServerMove() function to send a client player move to the server.
```

<a id="sym-1301233"></a>

## UCharacterMovementComponent::CallServerMovePacked

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2418 · prototype

```
void UCharacterMovementComponent::CallServerMovePacked(const FSavedMove_Character * NewMove,const FSavedMove_Character * PendingMove,const FSavedMove_Character * OldMove)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320501)

Комментарий исходника

```
On the client, calls the ServerMovePacked_ClientSend() function with packed movement data.
First the FCharacterNetworkMoveDataContainer from GetNetworkMoveDataContainer() is updated with ClientFillNetworkMoveData(), then serialized into a data stream to send client player moves to the server.
```

<a id="sym-1301234"></a>

## UCharacterMovementComponent::ServerMoveHandleClientError

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2421 · prototype

```
void UCharacterMovementComponent::ServerMoveHandleClientError(float ClientTimeStamp,float DeltaTime,const FVector & Accel,const FVector & RelativeClientLocation,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320522)

<a id="sym-1301235"></a>

## UCharacterMovementComponent::ServerMoveHandleClientError

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2429 · prototype

```
void UCharacterMovementComponent::ServerMoveHandleClientError(float ClientTimeStamp,float DeltaTime,const FVector & Accel,const FVector & RelativeClientLocation,FMovementBaseInterfaceData * ClientMovementBaseInterfaceData,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320523)

Комментарий исходника

```
Have the server check if the client is outside an error tolerance, and queue a client adjustment if so.
If either GetPredictionData_Server_Character()->bForceClientUpdate or ServerCheckClientError() are true, the client adjustment will be sent.
RelativeClientLocation will be a relative location if MovementBaseUtility::UseRelativePosition(ClientMovementBase) is true, or a world location if false.
@see ServerCheckClientError()
```

<a id="sym-1301236"></a>

## UCharacterMovementComponent::ServerCheckClientError

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2433 · prototype

```
bool UCharacterMovementComponent::ServerCheckClientError(float ClientTimeStamp,float DeltaTime,const FVector & Accel,const FVector & ClientWorldLocation,const FVector & RelativeClientLocation,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320524)

<a id="sym-1301237"></a>

## UCharacterMovementComponent::ServerCheckClientError

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2439 · prototype

```
bool UCharacterMovementComponent::ServerCheckClientError(float ClientTimeStamp,float DeltaTime,const FVector & Accel,const FVector & ClientWorldLocation,const FVector & RelativeClientLocation,FMovementBaseInterfaceData * ClientMovementBaseInterfaceData,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320525)

Комментарий исходника

```
Check for Server-Client disagreement in position or other movement state important enough to trigger a client correction.
@see ServerMoveHandleClientError()
```

<a id="sym-1301238"></a>

## UCharacterMovementComponent::ServerExceedsAllowablePositionError

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2443 · prototype

```
bool UCharacterMovementComponent::ServerExceedsAllowablePositionError(float ClientTimeStamp,float DeltaTime,const FVector & Accel,const FVector & ClientWorldLocation,const FVector & RelativeClientLocation,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320526)

<a id="sym-1301239"></a>

## UCharacterMovementComponent::ServerExceedsAllowablePositionError

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2448 · prototype

```
bool UCharacterMovementComponent::ServerExceedsAllowablePositionError(float ClientTimeStamp,float DeltaTime,const FVector & Accel,const FVector & ClientWorldLocation,const FVector & RelativeClientLocation,FMovementBaseInterfaceData * ClientMovementBaseInterfaceData,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320527)

Комментарий исходника

```
Check position error within ServerCheckClientError(). Set bNetworkLargeClientCorrection to true if the correction should be prioritized (delayed less in SendClientAdjustment).
```

<a id="sym-1301240"></a>

## UCharacterMovementComponent::ServerShouldUseAuthoritativePosition

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2451 · prototype

```
bool UCharacterMovementComponent::ServerShouldUseAuthoritativePosition(float ClientTimeStamp,float DeltaTime,const FVector & Accel,const FVector & ClientWorldLocation,const FVector & RelativeClientLocation,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320528)

<a id="sym-1301241"></a>

## UCharacterMovementComponent::ServerShouldUseAuthoritativePosition

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2456 · prototype

```
bool UCharacterMovementComponent::ServerShouldUseAuthoritativePosition(float ClientTimeStamp,float DeltaTime,const FVector & Accel,const FVector & ClientWorldLocation,const FVector & RelativeClientLocation,FMovementBaseInterfaceData * ClientMovementBaseInterfaceData,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320529)

Комментарий исходника

```
If ServerCheckClientError() does not find an error, this determines if the server should also copy the client's movement params rather than keep the server sim result.
```

<a id="sym-1301242"></a>

## UCharacterMovementComponent::MoveAutonomous

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2459 · prototype

```
void UCharacterMovementComponent::MoveAutonomous(float ClientTimeStamp,float DeltaTime,uint8 CompressedFlags,const FVector & NewAccel)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320537)

Комментарий исходника

```
Process a move at the given time stamp, given the compressed flags representing various events that occurred (ie jump).
```

<a id="sym-1301243"></a>

## UCharacterMovementComponent::UpdateFromCompressedFlags

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2462 · prototype

```
void UCharacterMovementComponent::UpdateFromCompressedFlags(uint8 Flags)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320620)

Комментарий исходника

```
Unpack compressed flags from a saved move and set state accordingly. See FSavedMove_Character.
```

<a id="sym-1301244"></a>

## UCharacterMovementComponent::CanDelaySendingMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2465 · prototype

```
bool UCharacterMovementComponent::CanDelaySendingMove(const FSavedMovePtr & NewMove)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320611)

Комментарий исходника

```
Return true if it is OK to delay sending this player movement to the server, in order to conserve bandwidth.
```

<a id="sym-1301245"></a>

## UCharacterMovementComponent::GetClientNetSendDeltaTime

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2468 · prototype

```
float UCharacterMovementComponent::GetClientNetSendDeltaTime(const APlayerController * PC,const FNetworkPredictionData_Client_Character * ClientData,const FSavedMovePtr & NewMove) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320612)

Комментарий исходника

```
Determine minimum delay between sending client updates to the server. If updates occur more frequently this than this time, moves may be combined delayed.
```

<a id="sym-1301246"></a>

## UCharacterMovementComponent::TickCharacterPose

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2471 · prototype

```
void UCharacterMovementComponent::TickCharacterPose(float DeltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320580)

Комментарий исходника

```
Ticks the characters pose and accumulates root motion
```

<a id="sym-1301247"></a>

## UCharacterMovementComponent::ShouldCancelAdaptiveReplication

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2474 · prototype

```
bool UCharacterMovementComponent::ShouldCancelAdaptiveReplication() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320324)

Комментарий исходника

```
On the server if we know we are having our replication rate throttled, this method checks if important replicated properties have changed that should cause us to return to the normal replication rate.
```

<a id="sym-1301248"></a>

## UCharacterMovementComponent::UpdateFloorFromAdjustment

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2479 · prototype

```
void UCharacterMovementComponent::UpdateFloorFromAdjustment()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320538)

Комментарий исходника

```
React to instantaneous change in position. Invalidates cached floor recomputes it if possible if there is a current movement base.
```

<a id="sym-1301249"></a>

## UCharacterMovementComponent::VerifyClientTimeStamp

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2493 · prototype

```
bool UCharacterMovementComponent::VerifyClientTimeStamp(float TimeStamp,FNetworkPredictionData_Server_Character & ServerData)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320506)

Комментарий исходника

```
On the Server, verify that an incoming client TimeStamp is valid and has not yet expired.
It will also handle TimeStamp resets if it detects a gap larger than MinTimeBetweenTimeStampResets / 2.f
!! ServerData.CurrentClientTimeStamp can be reset !!
@returns true if TimeStamp is valid, or false if it has expired.
```

<a id="sym-1301250"></a>

## UCharacterMovementComponent::IsClientTimeStampValid

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2502 · prototype

```
bool UCharacterMovementComponent::IsClientTimeStampValid(float TimeStamp,const FNetworkPredictionData_Server_Character & ServerData,bool & bTimeStampResetDetected) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320508)

Комментарий исходника

```
Internal const check for client timestamp validity without side-effects. 
@see VerifyClientTimeStamp
```

<a id="sym-1301251"></a>

## UCharacterMovementComponent::OnClientTimeStampResetDetected

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2505 · prototype

```
void UCharacterMovementComponent::OnClientTimeStampResetDetected()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320509)

Комментарий исходника

```
Called by UCharacterMovementComponent::VerifyClientTimeStamp() when a client timestamp reset has been detected and is valid.
```

<a id="sym-1301252"></a>

## UCharacterMovementComponent::ProcessClientTimeStampForTimeDiscrepancy

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2511 · prototype

```
void UCharacterMovementComponent::ProcessClientTimeStampForTimeDiscrepancy(float ClientTimeStamp,FNetworkPredictionData_Server_Character & ServerData)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320507)

Комментарий исходника

```
Processes client timestamps from ServerMoves, detects and protects against time discrepancy between client-reported times and server time
Called by UCharacterMovementComponent::VerifyClientTimeStamp() for valid timestamps.
```

<a id="sym-1301253"></a>

## UCharacterMovementComponent::OnTimeDiscrepancyDetected

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2531 · prototype

```
void UCharacterMovementComponent::OnTimeDiscrepancyDetected(float CurrentTimeDiscrepancy,float LifetimeRawTimeDiscrepancy,float Lifetime,float CurrentMoveError)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320510)

Комментарий исходника

```
Called by UCharacterMovementComponent::ProcessClientTimeStampForTimeDiscrepancy() (on server) when the time from client moves 
significantly differs from the server time, indicating potential time manipulation by clients (speed hacks, significant network 
issues, client performance problems) 
@param CurrentTimeDiscrepancy		Accumulated time difference between client ServerMove and server time - this is bounded
									by MovementTimeDiscrepancy config variables in AGameNetworkManager, and is the value with which
									we test against to trigger this function. This is reset when MovementTimeDiscrepancy resolution
									is enabled
@param LifetimeRawTimeDiscrepancy	Accumulated time difference between client ServerMove and server time - this is unbounded
									and does NOT get affected by MovementTimeDiscrepancy resolution, and is useful as a longer-term
									view of how the given client is performing. High magnitude unbounded error points to
									intentional tampering by a client vs. occasional "naturally caused" spikes in error due to
									burst packet loss/performance hitches
@param Lifetime						Game time over which LifetimeRawTimeDiscrepancy has accrued (useful for determining severity
									of LifetimeUnboundedError)
@param CurrentMoveError				Time difference between client ServerMove and how much time has passed on the server for the
									current move that has caused TimeDiscrepancy to accumulate enough to trigger detection.
```

<a id="sym-1301254"></a>

## UCharacterMovementComponent::ServerMovePacked_ClientSend

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2550 · prototype

```
void UCharacterMovementComponent::ServerMovePacked_ClientSend(const FCharacterServerMovePackedBits & PackedBits)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320516)

Комментарий исходника

```
Wrapper to send packed move data to the server, through the Character.
@see CallServerMovePacked()
```

<a id="sym-1301255"></a>

## UCharacterMovementComponent::ServerMovePacked_ServerReceive

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2556 · prototype

```
void UCharacterMovementComponent::ServerMovePacked_ServerReceive(const FCharacterServerMovePackedBits & PackedBits)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320517)

Комментарий исходника

```
On the server, receives packed move data from the Character RPC, unpacks them into the FCharacterNetworkMoveDataContainer returned from GetNetworkMoveDataContainer(),
and passes the data container to ServerMove_HandleMoveData().
```

<a id="sym-1301256"></a>

## UCharacterMovementComponent::ShouldUsePackedMovementRPCs

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2562 · prototype

```
bool UCharacterMovementComponent::ShouldUsePackedMovementRPCs() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320278)

Комментарий исходника

```
Determines whether to use packed movement RPCs with variable length payloads, or legacy code which has multiple functions required for different situations.
The default implementation checks the console variable "p.NetUsePackedMovementRPCs" and returns true if it is non-zero.
```

<a id="sym-1301257"></a>

## UCharacterMovementComponent::MoveResponsePacked_ServerSend

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2565 · prototype

```
void UCharacterMovementComponent::MoveResponsePacked_ServerSend(const FCharacterMoveResponsePackedBits & PackedBits)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320539)

Комментарий исходника

```
Sends a move response from the server to the client (through character to avoid component RPC overhead), eventually calling MoveResponsePacked_ClientReceive() on the client.
```

<a id="sym-1301258"></a>

## UCharacterMovementComponent::MoveResponsePacked_ClientReceive

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2568 · prototype

```
void UCharacterMovementComponent::MoveResponsePacked_ClientReceive(const FCharacterMoveResponsePackedBits & PackedBits)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320540)

Комментарий исходника

```
On the client, receives a packed move response from the server, unpacks it by serializing into the MoveResponseContainer from GetMoveResponseDataContainer(), and passes the data container to ClientHandleMoveResponse().
```

<a id="sym-1301259"></a>

## UCharacterMovementComponent::ClientAckGoodMove_Implementation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2571 · prototype

```
void UCharacterMovementComponent::ClientAckGoodMove_Implementation(float TimeStamp)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320562)

Комментарий исходника

```
If no client adjustment is needed after processing received ServerMove(), ack the good move so client can remove it from SavedMoves
```

<a id="sym-1301260"></a>

## UCharacterMovementComponent::ClientAdjustPosition_Implementation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2574 · prototype

```
void UCharacterMovementComponent::ClientAdjustPosition_Implementation(float TimeStamp,FVector NewLoc,FVector NewVel,UPrimitiveComponent * NewBase,FName NewBaseBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode,TOptional<FRotator> OptionalRotation=TOptional<FRotator> ())
```

[Разбор связанной реализации](symbols-1321.md#sym-1320551)

<a id="sym-1301261"></a>

## UCharacterMovementComponent::ClientAdjustPosition_Implementation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2577 · prototype

```
void UCharacterMovementComponent::ClientAdjustPosition_Implementation(float TimeStamp,FVector NewLoc,FVector NewVel,FMovementBaseInterfaceData * NewMovementBaseInterfaceData,FName NewBaseBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode,TOptional<FRotator> OptionalRotation=TOptional<FRotator> ())
```

[Разбор связанной реализации](symbols-1321.md#sym-1320552)

Комментарий исходника

```
Replicate position correction to client, associated with a timestamped servermove.  Client will replay subsequent moves after applying adjustment.
```

<a id="sym-1301262"></a>

## UCharacterMovementComponent::ClientVeryShortAdjustPosition_Implementation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2580 · prototype

```
void UCharacterMovementComponent::ClientVeryShortAdjustPosition_Implementation(float TimeStamp,FVector NewLoc,UPrimitiveComponent * NewBase,FName NewBaseBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320548)

<a id="sym-1301263"></a>

## UCharacterMovementComponent::ClientVeryShortAdjustPosition_Implementation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2583 · prototype

```
void UCharacterMovementComponent::ClientVeryShortAdjustPosition_Implementation(float TimeStamp,FVector NewLoc,FMovementBaseInterfaceData * NewMovementBaseInterfaceData,FName NewBaseBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320549)

Комментарий исходника

```
Bandwidth saving version, when velocity is zeroed
```

<a id="sym-1301264"></a>

## UCharacterMovementComponent::ClientAdjustRootMotionPosition_Implementation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2586 · prototype

```
void UCharacterMovementComponent::ClientAdjustRootMotionPosition_Implementation(float TimeStamp,float ServerMontageTrackPosition,FVector ServerLoc,FVector_NetQuantizeNormal ServerRotation,float ServerVelZ,UPrimitiveComponent * ServerBase,FName ServerBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320556)

<a id="sym-1301265"></a>

## UCharacterMovementComponent::ClientAdjustRootMotionPosition_Implementation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2589 · prototype

```
void UCharacterMovementComponent::ClientAdjustRootMotionPosition_Implementation(float TimeStamp,float ServerMontageTrackPosition,FVector ServerLoc,FVector_NetQuantizeNormal ServerRotation,float ServerVelZ,FMovementBaseInterfaceData * ServerMovementBaseInterfaceData,FName ServerBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320557)

Комментарий исходника

```
Replicate position correction to client when using root motion for movement. (animation root motion specific)
```

<a id="sym-1301266"></a>

## UCharacterMovementComponent::ClientAdjustRootMotionSourcePosition_Implementation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2592 · prototype

```
void UCharacterMovementComponent::ClientAdjustRootMotionSourcePosition_Implementation(float TimeStamp,FRootMotionSourceGroup ServerRootMotion,bool bHasAnimRootMotion,float ServerMontageTrackPosition,FVector ServerLoc,FVector_NetQuantizeNormal ServerRotation,float ServerVelZ,UPrimitiveComponent * ServerBase,FName ServerBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320559)

<a id="sym-1301267"></a>

## UCharacterMovementComponent::ClientAdjustRootMotionSourcePosition_Implementation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2595 · prototype

```
void UCharacterMovementComponent::ClientAdjustRootMotionSourcePosition_Implementation(float TimeStamp,FRootMotionSourceGroup ServerRootMotion,bool bHasAnimRootMotion,float ServerMontageTrackPosition,FVector ServerLoc,FVector_NetQuantizeNormal ServerRotation,float ServerVelZ,FMovementBaseInterfaceData * ServerMovementBaseInterfaceData,FName ServerBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320560)

Комментарий исходника

```
Replicate root motion source correction to client when using root motion for movement.
```

<a id="sym-1301268"></a>

## UCharacterMovementComponent::ServerMove_HandleMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2601 · prototype

```
void UCharacterMovementComponent::ServerMove_HandleMoveData(const FCharacterNetworkMoveDataContainer & MoveDataContainer)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320518)

Комментарий исходника

```
Handle movement data after it's unpacked from the ServerMovePacked_ServerReceive() call.
Default implementation passes through to ServerMove_PerformMovement(), which may be called twice in the case of a "dual move", and one additional time for an "old important move".
```

<a id="sym-1301269"></a>

## UCharacterMovementComponent::ServerMove_PerformMovement

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2608 · prototype

```
void UCharacterMovementComponent::ServerMove_PerformMovement(const FCharacterNetworkMoveData & MoveData)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320519)

Комментарий исходника

```
Check timestamps, generate a delta time, and pass through movement params to MoveAutonomous. Error checking is optionally done on the final location, compared to 'ClientLoc'.
The FCharacterNetworkMoveData parameter to this function is also the same returned by GetCurrentNetworkMoveData(), to assist in migration of code that may want to access the data without changing function signatures.
(Note: this is similar to "ServerMove_Implementation" in legacy versions).
```

<a id="sym-1301270"></a>

## UCharacterMovementComponent::ServerSendMoveResponse

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2614 · prototype

```
void UCharacterMovementComponent::ServerSendMoveResponse(const FClientAdjustment & PendingAdjustment)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320541)

Комментарий исходника

```
On the server, sends a packed move response to the client. First the FCharacterMoveResponseDataContainer from GetMoveResponseDataContainer() is filled in with ServerFillResponseData().
Then this data is serialized to a bit stream that is sent to the client via MoveResponsePacked_ServerSend().
```

<a id="sym-1301271"></a>

## UCharacterMovementComponent::ClientHandleMoveResponse

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2622 · prototype

```
void UCharacterMovementComponent::ClientHandleMoveResponse(const FCharacterMoveResponseDataContainer & MoveResponse)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320544)

Комментарий исходника

```
On the client, handles the move response from the server after it has been received and unpacked in MoveResponsePacked_ClientReceive.
Based on the data in the response, dispatches a call to ClientAckGoodMove_Implementation if there was no error from the server.
Otherwise dispatches a call to one of ClientAdjustRootMotionSourcePosition_Implementation, ClientAdjustRootMotionPosition_Implementation,
or ClientAdjustPosition_Implementation depending on the payload.
```

<a id="sym-1301272"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2635 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMove,ServerMovePacked_ClientSend)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicated function sent by client to server - contains client movement and view info.
Calls either CharacterOwner->ServerMove() or CharacterOwner->ServerMoveNoBase() depending on whehter ClientMovementBase is null.
```

<a id="sym-1301273"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2637 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMove_Implementation,ServerMove_PerformMovement)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1301274"></a>

## UCharacterMovementComponent::ServerMove_Validate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2639 · prototype

```
bool UCharacterMovementComponent::ServerMove_Validate(float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 CompressedMoveFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320530)

<a id="sym-1301275"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2645 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveDual,ServerMovePacked_ClientSend)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicated function sent by client to server - contains client movement and view info for two moves.
Calls either CharacterOwner->ServerMoveDual() or CharacterOwner->ServerMoveDualNoBase() depending on whehter ClientMovementBase is null.
```

<a id="sym-1301276"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2647 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveDual_Implementation,ServerMove_PerformMovement)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1301277"></a>

## UCharacterMovementComponent::ServerMoveDual_Validate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2649 · prototype

```
bool UCharacterMovementComponent::ServerMoveDual_Validate(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320532)

<a id="sym-1301278"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2652 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveDualHybridRootMotion,ServerMovePacked_ClientSend)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicated function sent by client to server - contains client movement and view info for two moves. First move is non root motion, second is root motion.
```

<a id="sym-1301279"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2654 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveDualHybridRootMotion_Implementation,ServerMove_PerformMovement)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1301280"></a>

## UCharacterMovementComponent::ServerMoveDualHybridRootMotion_Validate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2656 · prototype

```
bool UCharacterMovementComponent::ServerMoveDualHybridRootMotion_Validate(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320534)

<a id="sym-1301281"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2659 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveOld,ServerMovePacked_ClientSend)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Resending an (important) old move. Process it if not already processed.
```

<a id="sym-1301282"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2661 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveOld_Implementation,ServerMove_PerformMovement)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1301283"></a>

## UCharacterMovementComponent::ServerMoveOld_Validate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2663 · prototype

```
bool UCharacterMovementComponent::ServerMoveOld_Validate(float OldTimeStamp,FVector_NetQuantize10 OldAccel,uint8 OldMoveFlags)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320536)

<a id="sym-1301284"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2666 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAckGoodMove,ClientHandleMoveResponse)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
If no client adjustment is needed after processing received ServerMove(), ack the good move so client can remove it from SavedMoves
```

<a id="sym-1301285"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2670 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAdjustPosition,ClientHandleMoveResponse)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicate position correction to client, associated with a timestamped servermove.  Client will replay subsequent moves after applying adjustment.
```

<a id="sym-1301286"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2674 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientVeryShortAdjustPosition,ClientHandleMoveResponse)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Bandwidth saving version, when velocity is zeroed
```

<a id="sym-1301287"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2678 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAdjustRootMotionPosition,ClientHandleMoveResponse)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicate position correction to client when using root motion for movement. (animation root motion specific)
```

<a id="sym-1301288"></a>

## UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2682 · prototype

```
UCharacterMovementComponent::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAdjustRootMotionSourcePosition,ClientHandleMoveResponse)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicate root motion source correction to client when using root motion for movement.
```

<a id="sym-1301289"></a>

## UCharacterMovementComponent::OnClientCorrectionReceived

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2692 · prototype

```
void UCharacterMovementComponent::OnClientCorrectionReceived(class FNetworkPredictionData_Client_Character & ClientData,float TimeStamp,FVector NewLocation,FVector NewVelocity,UPrimitiveComponent * NewBase,FName NewBaseBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode,FVector ServerGravityDirection)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320554)

<a id="sym-1301290"></a>

## UCharacterMovementComponent::OnClientCorrectionReceived

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2695 · prototype

```
void UCharacterMovementComponent::OnClientCorrectionReceived(class FNetworkPredictionData_Client_Character & ClientData,float TimeStamp,FVector NewLocation,FVector NewVelocity,FMovementBaseInterfaceData * NewMovementBaseInterfaceData,FName NewBaseBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode,FVector ServerGravityDirection)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320555)

Комментарий исходника

```
Event notification when client receives correction data from the server, before applying the data. Base implementation logs relevant data and draws debug info if "p.NetShowCorrections" is not equal to 0.
```

<a id="sym-1301291"></a>

## UCharacterMovementComponent::SetNetworkMoveDataContainer

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2702 · function

```
void UCharacterMovementComponent::SetNetworkMoveDataContainer(FCharacterNetworkMoveDataContainer & PersistentDataStorage)
```

AST · строки 2702–2702

```
2702 Записывает в NetworkMoveDataContainerPtr значение &PersistentDataStorage
```

<a id="sym-1301292"></a>

## UCharacterMovementComponent::GetNetworkMoveDataContainer

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2708 · function

```
FCharacterNetworkMoveDataContainer & UCharacterMovementComponent::GetNetworkMoveDataContainer() const
```

Границы Ctags · строки 2708–2708

```
2708 Возвращает *NetworkMoveDataContainerPtr
```

<a id="sym-1301293"></a>

## UCharacterMovementComponent::GetCurrentNetworkMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2715 · function

```
FCharacterNetworkMoveData * UCharacterMovementComponent::GetCurrentNetworkMoveData() const
```

AST · строки 2715–2715

```
2715 Возвращает CurrentNetworkMoveData
```

<a id="sym-1301294"></a>

## UCharacterMovementComponent::SetCurrentNetworkMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2721 · function

```
void UCharacterMovementComponent::SetCurrentNetworkMoveData(FCharacterNetworkMoveData * CurrentData)
```

Выполняет присваивание CurrentNetworkMoveData из CurrentData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2721–2721

```
2721 Записывает в CurrentNetworkMoveData значение CurrentData
```

<a id="sym-1301295"></a>

## UCharacterMovementComponent::SetMoveResponseDataContainer

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2728 · function

```
void UCharacterMovementComponent::SetMoveResponseDataContainer(FCharacterMoveResponseDataContainer & PersistentDataStorage)
```

AST · строки 2728–2728

```
2728 Записывает в MoveResponseDataContainerPtr значение &PersistentDataStorage
```

<a id="sym-1301296"></a>

## UCharacterMovementComponent::GetMoveResponseDataContainer

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2734 · function

```
FCharacterMoveResponseDataContainer & UCharacterMovementComponent::GetMoveResponseDataContainer() const
```

Границы Ctags · строки 2734–2734

```
2734 Возвращает *MoveResponseDataContainerPtr
```

<a id="sym-1301297"></a>

## UCharacterMovementComponent::SetCurrentReplayedSavedMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2740 · function

```
void UCharacterMovementComponent::SetCurrentReplayedSavedMove(FSavedMove_Character * SavedMove)
```

Выполняет присваивание CurrentReplayedSavedMove из SavedMove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2740–2740

```
2740 Записывает в CurrentReplayedSavedMove значение SavedMove
```

<a id="sym-1301298"></a>

## UCharacterMovementComponent::GetCurrentReplayedSavedMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2748 · function

```
const FSavedMove_Character * UCharacterMovementComponent::GetCurrentReplayedSavedMove() const
```

AST · строки 2748–2748

```
2748 Возвращает CurrentReplayedSavedMove
```

<a id="sym-1301299"></a>

## UCharacterMovementComponent::HasRootMotionSources

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2803 · prototype

```
bool UCharacterMovementComponent::HasRootMotionSources() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320582)

Комментарий исходника

```
Returns true if we have Root Motion from any source to use in PerformMovement() physics.
```

<a id="sym-1301300"></a>

## UCharacterMovementComponent::ApplyRootMotionSource

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2807 · prototype

```
uint16 UCharacterMovementComponent::ApplyRootMotionSource(TSharedPtr<FRootMotionSource> SourcePtr)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320583)

Комментарий исходника

```
Apply a RootMotionSource to current root motion 
 @return LocalID for this Root Motion Source
```

<a id="sym-1301301"></a>

## UCharacterMovementComponent::OnRootMotionSourceBeingApplied

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2810 · prototype

```
void UCharacterMovementComponent::OnRootMotionSourceBeingApplied(const FRootMotionSource * Source)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320584)

Комментарий исходника

```
Called during ApplyRootMotionSource call, useful for project-specific alerts for "something is about to be altering our movement"
```

<a id="sym-1301302"></a>

## UCharacterMovementComponent::GetRootMotionSource

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2813 · prototype

```
TSharedPtr<FRootMotionSource> UCharacterMovementComponent::GetRootMotionSource(FName InstanceName)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320585)

Комментарий исходника

```
Get a RootMotionSource from current root motion by name
```

<a id="sym-1301303"></a>

## UCharacterMovementComponent::GetRootMotionSourceByID

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2816 · prototype

```
TSharedPtr<FRootMotionSource> UCharacterMovementComponent::GetRootMotionSourceByID(uint16 RootMotionSourceID)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320586)

Комментарий исходника

```
Get a RootMotionSource from current root motion by ID
```

<a id="sym-1301304"></a>

## UCharacterMovementComponent::RemoveRootMotionSource

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2819 · prototype

```
void UCharacterMovementComponent::RemoveRootMotionSource(FName InstanceName)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320587)

Комментарий исходника

```
Remove a RootMotionSource from current root motion by name
```

<a id="sym-1301305"></a>

## UCharacterMovementComponent::RemoveRootMotionSourceByID

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2822 · prototype

```
void UCharacterMovementComponent::RemoveRootMotionSourceByID(uint16 RootMotionSourceID)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320588)

Комментарий исходника

```
Remove a RootMotionSource from current root motion by ID
```

<a id="sym-1301306"></a>

## UCharacterMovementComponent::ConvertRootMotionServerIDsToLocalIDs

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2825 · prototype

```
void UCharacterMovementComponent::ConvertRootMotionServerIDsToLocalIDs(const FRootMotionSourceGroup & LocalRootMotionToMatchWith,FRootMotionSourceGroup & InOutServerRootMotion,float TimeStamp)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320589)

Комментарий исходника

```
Converts received server IDs in a root motion group to local IDs
```

<a id="sym-1301307"></a>

## UCharacterMovementComponent::RestorePreAdditiveRootMotionVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2833 · prototype

```
void UCharacterMovementComponent::RestorePreAdditiveRootMotionVelocity()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320389)

Комментарий исходника

```
Restores Velocity to LastPreAdditiveVelocity during Root Motion Phys*() function calls
```

<a id="sym-1301308"></a>

## UCharacterMovementComponent::ApplyRootMotionToVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2836 · prototype

```
void UCharacterMovementComponent::ApplyRootMotionToVelocity(float deltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320390)

Комментарий исходника

```
Applies root motion from root motion sources to velocity (override and additive)
```

<a id="sym-1301309"></a>

## UCharacterMovementComponent::DecayFormerBaseVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2839 · prototype

```
void UCharacterMovementComponent::DecayFormerBaseVelocity(float deltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320391)

Комментарий исходника

```
Reduces former base velocity according to FormerBaseVelocityDecayHalfLife
```

<a id="sym-1301310"></a>

## UCharacterMovementComponent::HasAnimRootMotion

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2858 · function

```
bool UCharacterMovementComponent::HasAnimRootMotion() const
```

AST · строки 2858–2861

```
2860 Возвращает RootMotionParams.bHasRootMotion
```

<a id="sym-1301311"></a>

## UCharacterMovementComponent::ConvertLocalRootMotionToWorld

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2864 · prototype

```
FTransform UCharacterMovementComponent::ConvertLocalRootMotionToWorld(const FTransform & InLocalRootMotion,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320305)

Комментарий исходника

```
Takes component space root motion and converts it to world space
```

<a id="sym-1301312"></a>

## UCharacterMovementComponent::SimulateRootMotion

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2873 · prototype

```
void UCharacterMovementComponent::SimulateRootMotion(float DeltaSeconds,const FTransform & LocalRootMotionTransform)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320306)

Комментарий исходника

```
Simulate Root Motion physics on Simulated Proxies
```

<a id="sym-1301313"></a>

## UCharacterMovementComponent::CalcAnimRootMotionVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2882 · prototype

```
FVector UCharacterMovementComponent::CalcAnimRootMotionVelocity(const FVector & RootMotionDeltaMove,float DeltaSeconds,const FVector & CurrentVelocity) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320307)

Комментарий исходника

```
Calculate velocity from anim root motion.
@param RootMotionDeltaMove	Change in location from root motion.
@param DeltaSeconds			Elapsed time
@param CurrentVelocity		Non-root motion velocity at current time, used for components of result that may ignore root motion.
@see ConstrainAnimRootMotionVelocity
```

<a id="sym-1301314"></a>

## UCharacterMovementComponent::ConstrainAnimRootMotionVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2887 · prototype

```
FVector UCharacterMovementComponent::ConstrainAnimRootMotionVelocity(const FVector & RootMotionVelocity,const FVector & CurrentVelocity) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320308)

Комментарий исходника

```
Constrain components of root motion velocity that may not be appropriate given the current movement mode (e.g. when falling Z may be ignored).
```

<a id="sym-1301315"></a>

## UCharacterMovementComponent::CalcAvoidanceVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2892 · prototype

```
void UCharacterMovementComponent::CalcAvoidanceVelocity(float DeltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320362)

Комментарий исходника

```
calculate RVO avoidance and apply it to current velocity
```

<a id="sym-1301316"></a>

## UCharacterMovementComponent::PostProcessAvoidanceVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2895 · prototype

```
void UCharacterMovementComponent::PostProcessAvoidanceVelocity(FVector & NewVelocity)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320363)

Комментарий исходника

```
allows modifing avoidance velocity, called when bUseRVOPostProcess is set
```

<a id="sym-1301317"></a>

## UCharacterMovementComponent::FlushServerMoves

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2897 · prototype

```
void UCharacterMovementComponent::FlushServerMoves()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320621)

<a id="sym-1301318"></a>

## UCharacterMovementComponent::GetTeleportType

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2903 · prototype

```
ETeleportType UCharacterMovementComponent::GetTeleportType() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320622)

Комментарий исходника

```
When moving the character, we should inform physics as to whether we are teleporting.
This allows physics to avoid injecting forces into simulations from client corrections (etc.)
```

<a id="sym-1301319"></a>

## UCharacterMovementComponent::UpdateDefaultAvoidance

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2908 · prototype

```
void UCharacterMovementComponent::UpdateDefaultAvoidance()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320364)

Комментарий исходника

```
called in Tick to update data in RVO avoidance manager
```

<a id="sym-1301320"></a>

## UCharacterMovementComponent::SetAvoidanceVelocityLock

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2912 · prototype

```
void UCharacterMovementComponent::SetAvoidanceVelocityLock(class UAvoidanceManager * Avoidance,float Duration)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320380)

Комментарий исходника

```
lock avoidance velocity
```

<a id="sym-1301321"></a>

## UCharacterMovementComponent::SetRVOAvoidanceUID

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2915 · prototype

```
void UCharacterMovementComponent::SetRVOAvoidanceUID(int32 UID)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320365)

Комментарий исходника

```
BEGIN IRVOAvoidanceInterface
```

<a id="sym-1301322"></a>

## UCharacterMovementComponent::GetRVOAvoidanceUID

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2916 · prototype

```
int32 UCharacterMovementComponent::GetRVOAvoidanceUID()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320366)

<a id="sym-1301323"></a>

## UCharacterMovementComponent::SetRVOAvoidanceWeight

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2917 · prototype

```
void UCharacterMovementComponent::SetRVOAvoidanceWeight(float Weight)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320367)

<a id="sym-1301324"></a>

## UCharacterMovementComponent::GetRVOAvoidanceWeight

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2918 · prototype

```
float UCharacterMovementComponent::GetRVOAvoidanceWeight()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320368)

<a id="sym-1301325"></a>

## UCharacterMovementComponent::GetRVOAvoidanceOrigin

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2919 · prototype

```
FVector UCharacterMovementComponent::GetRVOAvoidanceOrigin()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320369)

<a id="sym-1301326"></a>

## UCharacterMovementComponent::GetRVOAvoidanceRadius

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2920 · prototype

```
float UCharacterMovementComponent::GetRVOAvoidanceRadius()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320370)

<a id="sym-1301327"></a>

## UCharacterMovementComponent::GetRVOAvoidanceHeight

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2921 · prototype

```
float UCharacterMovementComponent::GetRVOAvoidanceHeight()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320372)

<a id="sym-1301328"></a>

## UCharacterMovementComponent::GetRVOAvoidanceConsiderationRadius

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2922 · prototype

```
float UCharacterMovementComponent::GetRVOAvoidanceConsiderationRadius()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320371)

<a id="sym-1301329"></a>

## UCharacterMovementComponent::GetVelocityForRVOConsideration

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2923 · prototype

```
FVector UCharacterMovementComponent::GetVelocityForRVOConsideration()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320373)

<a id="sym-1301330"></a>

## UCharacterMovementComponent::SetAvoidanceGroupMask

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2924 · prototype

```
void UCharacterMovementComponent::SetAvoidanceGroupMask(int32 GroupFlags)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320374)

<a id="sym-1301331"></a>

## UCharacterMovementComponent::GetAvoidanceGroupMask

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2925 · prototype

```
int32 UCharacterMovementComponent::GetAvoidanceGroupMask()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320375)

<a id="sym-1301332"></a>

## UCharacterMovementComponent::SetGroupsToAvoidMask

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2926 · prototype

```
void UCharacterMovementComponent::SetGroupsToAvoidMask(int32 GroupFlags)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320376)

<a id="sym-1301333"></a>

## UCharacterMovementComponent::GetGroupsToAvoidMask

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2927 · prototype

```
int32 UCharacterMovementComponent::GetGroupsToAvoidMask()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320377)

<a id="sym-1301334"></a>

## UCharacterMovementComponent::SetGroupsToIgnoreMask

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2928 · prototype

```
void UCharacterMovementComponent::SetGroupsToIgnoreMask(int32 GroupFlags)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320378)

<a id="sym-1301335"></a>

## UCharacterMovementComponent::GetGroupsToIgnoreMask

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2929 · prototype

```
int32 UCharacterMovementComponent::GetGroupsToIgnoreMask()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320379)

<a id="sym-1301336"></a>

## UCharacterMovementComponent::GetRVOAvoidanceUIDFast

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2934 · function

```
int32 UCharacterMovementComponent::GetRVOAvoidanceUIDFast() const
```

AST · строки 2934–2934

```
2934 Возвращает AvoidanceUID
```

<a id="sym-1301337"></a>

## UCharacterMovementComponent::GetCharacterOwner

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2955 · function

```
ACharacter * UCharacterMovementComponent::GetCharacterOwner() const
```

AST · строки 2955–2958

```
2957 Возвращает CharacterOwner
```

<a id="sym-1301338"></a>

## UCharacterMovementComponent::IsWalking

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2960 · function

```
bool UCharacterMovementComponent::IsWalking() const
```

Возвращает результат IsMovingOnGround без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2960–2963

```
2962 Возвращает IsMovingOnGround()
```

<a id="sym-1301339"></a>

## UCharacterMovementComponent::PackYawAndPitchTo32

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2965 · function

```
uint32 UCharacterMovementComponent::PackYawAndPitchTo32(const float Yaw,const float Pitch)
```

AST · строки 2965–2971

```
2967 Объявляет — const uint32 YawShort = FRotator::CompressAxisToShort(Yaw);
2968 Объявляет — const uint32 PitchShort = FRotator::CompressAxisToShort(Pitch);
2969 Объявляет — const uint32 Rotation32 = (YawShort << 16) | PitchShort;
2970 Возвращает Rotation32
```

<a id="sym-1301340"></a>

## FSavedMove_Character_FixLayout::~FSavedMove_Character_FixLayout

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2976 · prototype

```
FSavedMove_Character_FixLayout::~FSavedMove_Character_FixLayout()
```

Явное объявление · строки 2976–2976

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301341"></a>

## FSavedMove_Character::FSavedMove_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2983 · prototype

```
FSavedMove_Character::FSavedMove_Character()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320603)

<a id="sym-1301342"></a>

## FSavedMove_Character::~FSavedMove_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2984 · prototype

```
FSavedMove_Character::~FSavedMove_Character()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320604)

<a id="sym-1301343"></a>

## FSavedMove_Character::FSavedMove_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2987 · prototype

```
FSavedMove_Character::FSavedMove_Character(const FSavedMove_Character &)
```

Комментарий исходника

```
UE_DEPRECATED_FORGAME(4.20)
```

<a id="sym-1301344"></a>

## FSavedMove_Character::FSavedMove_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2988 · prototype

```
FSavedMove_Character::FSavedMove_Character(FSavedMove_Character &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1301345"></a>

## FSavedMove_Character::operator =

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2989 · prototype

```
FSavedMove_Character & FSavedMove_Character::operator =(const FSavedMove_Character &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1301346"></a>

## FSavedMove_Character::operator =

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 2990 · prototype

```
FSavedMove_Character & FSavedMove_Character::operator =(FSavedMove_Character &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1301347"></a>

## FSavedMove_Character::Clear

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3084 · prototype

```
void FSavedMove_Character::Clear()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320605)

Комментарий исходника

```
Clear saved move properties, so it can be re-used.
```

<a id="sym-1301348"></a>

## FSavedMove_Character::SetMoveFor

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3087 · prototype

```
void FSavedMove_Character::SetMoveFor(ACharacter * C,float InDeltaTime,FVector const & NewAccel,class FNetworkPredictionData_Client_Character & ClientData)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320606)

Комментарий исходника

```
Called to set up this saved move (when initially created) to make a predictive correction.
```

<a id="sym-1301349"></a>

## FSavedMove_Character::SetInitialPosition

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3090 · prototype

```
void FSavedMove_Character::SetInitialPosition(ACharacter * C)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320607)

Комментарий исходника

```
Set the properties describing the position, etc. of the moved pawn at the start of the move.
```

<a id="sym-1301350"></a>

## FSavedMove_Character::IsImportantMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3093 · prototype

```
bool FSavedMove_Character::IsImportantMove(const FSavedMovePtr & LastAckedMove) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320609)

Комментарий исходника

```
Returns true if this move is an "important" move that should be sent again if not acked by the server
```

<a id="sym-1301351"></a>

## FSavedMove_Character::GetRevertedLocation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3096 · prototype

```
FVector FSavedMove_Character::GetRevertedLocation() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320610)

Комментарий исходника

```
Returns starting position if we were to revert the move, either absolute StartLocation, or StartRelativeLocation offset from MovementBase's current location (since we want to try to move forward at this time).
```

<a id="sym-1301352"></a>

## FSavedMove_Character::PostUpdate

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3105 · prototype

```
void FSavedMove_Character::PostUpdate(ACharacter * C,EPostUpdateMode PostUpdateMode)
```

Комментарий исходника

```
Set the properties describing the final position, etc. of the moved pawn.
```

<a id="sym-1301353"></a>

## FSavedMove_Character::CanCombineWith

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3108 · prototype

```
bool FSavedMove_Character::CanCombineWith(const FSavedMovePtr & NewMove,ACharacter * InCharacter,float MaxDelta) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320615)

Комментарий исходника

```
Returns true if this move can be combined with NewMove for replication without changing any behavior
```

<a id="sym-1301354"></a>

## FSavedMove_Character::CombineWith

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3111 · prototype

```
void FSavedMove_Character::CombineWith(const FSavedMove_Character * OldMove,ACharacter * InCharacter,APlayerController * PC,const FVector & OldStartLocation)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320616)

Комментарий исходника

```
Combine this move with an older move and update relevant state.
```

<a id="sym-1301355"></a>

## FSavedMove_Character::PrepMoveFor

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3114 · prototype

```
void FSavedMove_Character::PrepMoveFor(ACharacter * C)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320617)

Комментарий исходника

```
Called before ClientUpdatePosition uses this SavedMove to make a predictive correction
```

<a id="sym-1301356"></a>

## FSavedMove_Character::GetCompressedFlags

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3117 · prototype

```
uint8 FSavedMove_Character::GetCompressedFlags() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320618)

Комментарий исходника

```
Returns a byte containing encoded special movement information (jumping, crouching, etc.)
```

<a id="sym-1301357"></a>

## FSavedMove_Character::IsMatchingStartControlRotation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3120 · prototype

```
bool FSavedMove_Character::IsMatchingStartControlRotation(const APlayerController * PC) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320613)

Комментарий исходника

```
Compare current control rotation with stored starting data
```

<a id="sym-1301358"></a>

## FSavedMove_Character::GetPackedAngles

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3123 · prototype

```
void FSavedMove_Character::GetPackedAngles(uint32 & YawAndPitchPack,uint8 & RollPack) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320614)

Комментарий исходника

```
Packs control rotation for network transport
```

<a id="sym-1301359"></a>

## FSavedMove_Character::AddStructReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3126 · prototype

```
void FSavedMove_Character::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320619)

Комментарий исходника

```
Allows references to be considered during GC
```

<a id="sym-1301360"></a>

## FSavedMove_Character::FSavedMove_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3145 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSavedMove_Character::FSavedMove_Character(const FSavedMove_Character &)
```

Явное объявление · строки 3145–3145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301361"></a>

## FSavedMove_Character::FSavedMove_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3146 · prototype

```
FSavedMove_Character::FSavedMove_Character(FSavedMove_Character &&)
```

Явное объявление · строки 3146–3146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301362"></a>

## FSavedMove_Character::operator =

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3147 · prototype

```
FSavedMove_Character & FSavedMove_Character::operator =(const FSavedMove_Character &)
```

Явное объявление · строки 3147–3147

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1301363"></a>

## FSavedMove_Character::operator =

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3148 · prototype

```
FSavedMove_Character & FSavedMove_Character::operator =(FSavedMove_Character &&)
```

Явное объявление · строки 3148–3148

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1301364"></a>

## FNetworkPredictionData_Client_Character::FNetworkPredictionData_Client_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3158 · prototype

```
FNetworkPredictionData_Client_Character::FNetworkPredictionData_Client_Character(const UCharacterMovementComponent & ClientMovement)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320590)

<a id="sym-1301365"></a>

## FNetworkPredictionData_Client_Character::~FNetworkPredictionData_Client_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3159 · prototype

```
FNetworkPredictionData_Client_Character::~FNetworkPredictionData_Client_Character()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320591)

<a id="sym-1301366"></a>

## FNetworkPredictionData_Client_Character::AddStructReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3162 · prototype

```
void FNetworkPredictionData_Client_Character::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320592)

Комментарий исходника

```
Allows references to be considered during GC
```

<a id="sym-1301367"></a>

## FNetworkPredictionData_Client_Character::GetSavedMoveIndex

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3251 · prototype

```
int32 FNetworkPredictionData_Client_Character::GetSavedMoveIndex(float TimeStamp) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320596)

Комментарий исходника

```
Finds SavedMove index for given TimeStamp. Returns INDEX_NONE if not found (move has been already Acked or cleared).
```

<a id="sym-1301368"></a>

## FNetworkPredictionData_Client_Character::AckMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3254 · prototype

```
void FNetworkPredictionData_Client_Character::AckMove(int32 AckedMoveIndex,UCharacterMovementComponent & CharacterMovementComponent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320597)

Комментарий исходника

```
Ack a given move. This move will become LastAckedMove, SavedMoves will be adjusted to only contain unAcked moves.
```

<a id="sym-1301369"></a>

## FNetworkPredictionData_Client_Character::AllocateNewMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3257 · prototype

```
FSavedMovePtr FNetworkPredictionData_Client_Character::AllocateNewMove()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320594)

Комментарий исходника

```
Allocate a new saved move. Subclasses should override this if they want to use a custom move class.
```

<a id="sym-1301370"></a>

## FNetworkPredictionData_Client_Character::FreeMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3260 · prototype

```
void FNetworkPredictionData_Client_Character::FreeMove(const FSavedMovePtr & Move)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320595)

Комментарий исходника

```
Return a move to the free move pool. Assumes that 'Move' will no longer be referenced by anything but possibly the FreeMoves list. Clears PendingMove if 'Move' is PendingMove.
```

<a id="sym-1301371"></a>

## FNetworkPredictionData_Client_Character::CreateSavedMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3263 · prototype

```
FSavedMovePtr FNetworkPredictionData_Client_Character::CreateSavedMove()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320593)

Комментарий исходника

```
Tries to pull a pooled move off the free move list, otherwise allocates a new move. Returns NULL if the limit on saves moves is hit.
```

<a id="sym-1301372"></a>

## FNetworkPredictionData_Client_Character::UpdateTimeStampAndDeltaTime

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3269 · prototype

```
float FNetworkPredictionData_Client_Character::UpdateTimeStampAndDeltaTime(float DeltaTime,ACharacter & CharacterOwner,class UCharacterMovementComponent & CharacterMovementComponent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320497)

Комментарий исходника

```
Update CurentTimeStamp from passed in DeltaTime.
It will measure the accuracy between passed in DeltaTime and how Server will calculate its DeltaTime.
If inaccuracy is too high, it will reset CurrentTimeStamp to maintain a high level of accuracy.
@return DeltaTime to use for Client's physics simulation prior to replicate move to server.
```

<a id="sym-1301373"></a>

## FNetworkPredictionData_Server_Character::FNetworkPredictionData_Server_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3280 · prototype

```
FNetworkPredictionData_Server_Character::FNetworkPredictionData_Server_Character(const UCharacterMovementComponent & ServerMovement)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320598)

<a id="sym-1301374"></a>

## FNetworkPredictionData_Server_Character::~FNetworkPredictionData_Server_Character

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3281 · prototype

```
FNetworkPredictionData_Server_Character::~FNetworkPredictionData_Server_Character()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320599)

<a id="sym-1301375"></a>

## FNetworkPredictionData_Server_Character::GetServerMoveDeltaTime

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3343 · prototype

```
float FNetworkPredictionData_Server_Character::GetServerMoveDeltaTime(float ClientTimeStamp,float ActorTimeDilation) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320600)

Комментарий исходника

```
Returns time delta to use for the current ServerMove(). Takes into account time discrepancy resolution if active.
```

<a id="sym-1301376"></a>

## FNetworkPredictionData_Server_Character::GetBaseServerMoveDeltaTime

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3346 · prototype

```
float FNetworkPredictionData_Server_Character::GetBaseServerMoveDeltaTime(float ClientTimeStamp,float ActorTimeDilation) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320601)

Комментарий исходника

```
Returns base time delta to use for a ServerMove, default calculation (no time discrepancy resolution)
```

<a id="sym-1301377"></a>

## FNetworkPredictionData_Server_Character::Serialize

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 3348 · prototype

```
void FNetworkPredictionData_Server_Character::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320602)

<a id="sym-1301378"></a>

## FCharacterNetworkSerializationPackedBits::FCharacterNetworkSerializationPackedBits

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 47 · function

```
GENERATED_USTRUCT_BODY () FCharacterNetworkSerializationPackedBits::FCharacterNetworkSerializationPackedBits()
```

AST · строки 47–50

```
48 Инициализирует — : SavedPackageMap(nullptr)
49 Пустое тело функции.
```

<a id="sym-1301379"></a>

## FCharacterNetworkSerializationPackedBits::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 52 · prototype

```
bool FCharacterNetworkSerializationPackedBits::NetSerialize(FArchive & Ar,UPackageMap * PackageMap,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320511)

<a id="sym-1301380"></a>

## FCharacterNetworkSerializationPackedBits::GetPackageMap

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 53 · function

```
UPackageMap * FCharacterNetworkSerializationPackedBits::GetPackageMap() const
```

AST · строки 53–53

```
53 Возвращает SavedPackageMap
```

<a id="sym-1301381"></a>

## FCharacterNetworkMoveData::FCharacterNetworkMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 107 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCharacterNetworkMoveData::FCharacterNetworkMoveData()
```

AST · строки 107–119

```
108 Инициализирует — : NetworkMoveType(ENetworkMoveType::NewMove) , TimeStamp(0.f) , Acceleration(ForceInitToZero) , Location(ForceInitToZero) , ControlRotation(ForceInitToZero) , CompressedMoveFlags(0) , MovementMode(0) , MovementBase(nullptr) , MovementBasePhysicsObjectOwner(nullptr) , MovementBaseBoneName(NAME_None)
118 Пустое тело функции.
```

<a id="sym-1301382"></a>

## FCharacterNetworkMoveData::~FCharacterNetworkMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 121 · prototype

```
FCharacterNetworkMoveData::~FCharacterNetworkMoveData()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301383"></a>

## FCharacterNetworkMoveData::FCharacterNetworkMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 122 · prototype

```
FCharacterNetworkMoveData::FCharacterNetworkMoveData(const FCharacterNetworkMoveData &)
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301384"></a>

## FCharacterNetworkMoveData::FCharacterNetworkMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 123 · prototype

```
FCharacterNetworkMoveData::FCharacterNetworkMoveData(FCharacterNetworkMoveData &&)
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301385"></a>

## FCharacterNetworkMoveData::operator =

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 124 · prototype

```
FCharacterNetworkMoveData & FCharacterNetworkMoveData::operator =(const FCharacterNetworkMoveData &)
```

Явное объявление · строки 124–124

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1301386"></a>

## FCharacterNetworkMoveData::operator =

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 125 · prototype

```
FCharacterNetworkMoveData & FCharacterNetworkMoveData::operator =(FCharacterNetworkMoveData &&)
```

Явное объявление · строки 125–125

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1301387"></a>

## FCharacterNetworkMoveData::ClientFillNetworkMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 133 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FCharacterNetworkMoveData::ClientFillNetworkMoveData(const FSavedMove_Character & ClientMove,ENetworkMoveType MoveType)
```

Комментарий исходника

```
Given a FSavedMove_Character from UCharacterMovementComponent, fill in data in this struct with relevant movement data.
Note that the instance of the FSavedMove_Character is likely a custom struct of a derived struct of your own, if you have added your own saved move data.
@see UCharacterMovementComponent::AllocateNewMove()
```

<a id="sym-1301388"></a>

## FCharacterNetworkMoveData::Serialize

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 140 · prototype

```
bool FCharacterNetworkMoveData::Serialize(UCharacterMovementComponent & CharacterMovement,FArchive & Ar,UPackageMap * PackageMap,ENetworkMoveType MoveType)
```

Комментарий исходника

```
Serialize the data in this struct to or from the given FArchive. This packs or unpacks the data in to a variable-sized data stream that is sent over the
network from client to server.
@see UCharacterMovementComponent::CallServerMovePacked
```

<a id="sym-1301389"></a>

## FCharacterNetworkMoveDataContainer::FCharacterNetworkMoveDataContainer

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 181 · function

```
FCharacterNetworkMoveDataContainer::FCharacterNetworkMoveDataContainer()
```

AST · строки 181–190

```
182 Инициализирует — : bHasPendingMove(false) , bIsDualHybridRootMotionMove(false) , bHasOldMove(false) , bDisableCombinedScopedMove(false)
187 Записывает в NewMoveData значение &BaseDefaultMoveData[0]
188 Записывает в PendingMoveData значение &BaseDefaultMoveData[1]
189 Записывает в OldMoveData значение &BaseDefaultMoveData[2]
```

<a id="sym-1301390"></a>

## FCharacterNetworkMoveDataContainer::~FCharacterNetworkMoveDataContainer

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 192 · prototype

```
FCharacterNetworkMoveDataContainer::~FCharacterNetworkMoveDataContainer()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301391"></a>

## FCharacterNetworkMoveDataContainer::ClientFillNetworkMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 197 · prototype

```
void FCharacterNetworkMoveDataContainer::ClientFillNetworkMoveData(const FSavedMove_Character * ClientNewMove,const FSavedMove_Character * ClientPendingMove,const FSavedMove_Character * ClientOldMove)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320512)

Комментарий исходника

```
Passes through calls to ClientFillNetworkMoveData on each FCharacterNetworkMoveData matching the client moves. Note that ClientNewMove will never be null, but others may be.
```

<a id="sym-1301392"></a>

## FCharacterNetworkMoveDataContainer::Serialize

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 202 · prototype

```
bool FCharacterNetworkMoveDataContainer::Serialize(UCharacterMovementComponent & CharacterMovement,FArchive & Ar,UPackageMap * PackageMap)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320513)

Комментарий исходника

```
Serialize movement data. Passes Serialize calls to each FCharacterNetworkMoveData as applicable, based on bHasPendingMove and bHasOldMove.
```

<a id="sym-1301393"></a>

## FCharacterNetworkMoveDataContainer::GetNewMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 207 · function

```
FCharacterNetworkMoveData * FCharacterNetworkMoveDataContainer::GetNewMoveData() const
```

AST · строки 207–207

```
207 Возвращает NewMoveData
```

<a id="sym-1301394"></a>

## FCharacterNetworkMoveDataContainer::GetPendingMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 208 · function

```
FCharacterNetworkMoveData * FCharacterNetworkMoveDataContainer::GetPendingMoveData() const
```

AST · строки 208–208

```
208 Возвращает PendingMoveData
```

<a id="sym-1301395"></a>

## FCharacterNetworkMoveDataContainer::GetOldMoveData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 209 · function

```
FCharacterNetworkMoveData * FCharacterNetworkMoveDataContainer::GetOldMoveData() const
```

AST · строки 209–209

```
209 Возвращает OldMoveData
```

<a id="sym-1301396"></a>

## FCharacterServerMovePackedBits::FCharacterServerMovePackedBits

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 242 · function

```
GENERATED_USTRUCT_BODY () FCharacterServerMovePackedBits::FCharacterServerMovePackedBits()
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-1301397"></a>

## FClientAdjustment::FClientAdjustment

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 265 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FClientAdjustment::FClientAdjustment()
```

AST · строки 265–280

```
266 Инициализирует — : TimeStamp(0.f) , DeltaTime(0.f) , NewLoc(ForceInitToZero) , NewVel(ForceInitToZero) , NewRot(ForceInitToZero) , GravityDirection(FVector::DownVector) , NewBase(NULL) , NewMovementBasePhysicsObjectOwner(nullptr) , NewBaseBoneName(NAME_None) , bAckGoodMove(false) , bBaseRelativePosition(false) , bBaseRelativeVelocity(false) , MovementMode(0)
279 Пустое тело функции.
```

<a id="sym-1301398"></a>

## FClientAdjustment::~FClientAdjustment

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 282 · prototype

```
FClientAdjustment::~FClientAdjustment()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301399"></a>

## FClientAdjustment::FClientAdjustment

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 283 · prototype

```
FClientAdjustment::FClientAdjustment(const FClientAdjustment &)
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301400"></a>

## FClientAdjustment::FClientAdjustment

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 284 · prototype

```
FClientAdjustment::FClientAdjustment(FClientAdjustment &&)
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301401"></a>

## FClientAdjustment::operator =

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 285 · prototype

```
FClientAdjustment & FClientAdjustment::operator =(const FClientAdjustment &)
```

Явное объявление · строки 285–285

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1301402"></a>

## FClientAdjustment::operator =

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 286 · prototype

```
FClientAdjustment & FClientAdjustment::operator =(FClientAdjustment &&)
```

Явное объявление · строки 286–286

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1301403"></a>

## FClientAdjustment::Serialize

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 312 · function

```
void FClientAdjustment::Serialize(FArchive & Archive)
```

AST с фрагментами · строки 312–332

```
314 Если (Archive.IsMigratingRemoteObjects())
316   Операция — Archive << TimeStamp
317   Операция — Archive << DeltaTime
318   Операция — Archive << NewLoc
319   Операция — Archive << NewVel
320   Операция — Archive << NewRot
321   Операция — Archive << GravityDirection
322   Операция — Archive << NewMovementBasePhysicsObjectOwner
323   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NewBase = Cast<UPrimitiveComponent>(NewMovementBasePhysicsObjectOwner.Get());
325   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Archive << NewBaseBoneName;
327   Вызывает Archive.SerializeBits(&bAckGoodMove, 1)
328   Вызывает Archive.SerializeBits(&bBaseRelativePosition, 1)
329   Вызывает Archive.SerializeBits(&bBaseRelativeVelocity, 1)
330   Операция — Archive << MovementMode
```

<a id="sym-1301404"></a>

## FCharacterMoveResponseDataContainer::FCharacterMoveResponseDataContainer

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 347 · function

```
FCharacterMoveResponseDataContainer::FCharacterMoveResponseDataContainer()
```

AST · строки 347–355

```
348 Инициализирует — : bHasBase(false) , bHasRotation(false) , bRootMotionMontageCorrection(false) , bRootMotionSourceCorrection(false) , RootMotionTrackPosition(-1.0f) , RootMotionRotation(ForceInitToZero)
354 Пустое тело функции.
```

<a id="sym-1301405"></a>

## FCharacterMoveResponseDataContainer::~FCharacterMoveResponseDataContainer

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 357 · prototype

```
FCharacterMoveResponseDataContainer::~FCharacterMoveResponseDataContainer()
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1301406"></a>

## FCharacterMoveResponseDataContainer::ServerFillResponseData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 362 · prototype

```
void FCharacterMoveResponseDataContainer::ServerFillResponseData(const UCharacterMovementComponent & CharacterMovement,const FClientAdjustment & PendingAdjustment)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320542)

Комментарий исходника

```
Copy the FClientAdjustment and set a few flags relevant to that data.
```

<a id="sym-1301407"></a>

## FCharacterMoveResponseDataContainer::Serialize

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 367 · prototype

```
bool FCharacterMoveResponseDataContainer::Serialize(UCharacterMovementComponent & CharacterMovement,FArchive & Ar,UPackageMap * PackageMap)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320543)

Комментарий исходника

```
Serialize the FClientAdjustment data and other internal flags.
```

<a id="sym-1301408"></a>

## FCharacterMoveResponseDataContainer::IsGoodMove

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 369 · function

```
bool FCharacterMoveResponseDataContainer::IsGoodMove() const
```

AST · строки 369–369

```
369 Возвращает ClientAdjustment.bAckGoodMove
```

<a id="sym-1301409"></a>

## FCharacterMoveResponseDataContainer::IsCorrection

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 370 · function

```
bool FCharacterMoveResponseDataContainer::IsCorrection() const
```

AST · строки 370–370

```
370 Возвращает !IsGoodMove()
```

<a id="sym-1301410"></a>

## FCharacterMoveResponseDataContainer::GetRootMotionSourceGroup

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 372 · prototype

```
FRootMotionSourceGroup * FCharacterMoveResponseDataContainer::GetRootMotionSourceGroup(UCharacterMovementComponent & CharacterMovement) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320545)

<a id="sym-1301411"></a>

## FCharacterMoveResponsePackedBits::FCharacterMoveResponsePackedBits

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementReplication.h, строка 394 · function

```
GENERATED_USTRUCT_BODY () FCharacterMoveResponsePackedBits::FCharacterMoveResponsePackedBits()
```

AST · строки 394–394

```
394 Пустое тело функции.
```

<a id="sym-1301412"></a>

## FDebugTraceInfo::FDebugTraceInfo

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 53 · function

```
FDebugTraceInfo::FDebugTraceInfo()
```

AST · строки 53–63

```
54 Инициализирует — : LineTraceStart(ForceInit) , LineTraceEnd(ForceInit) , HitNormalStart(ForceInit) , HitNormalEnd(ForceInit) , HitLocation(ForceInit) , CapsuleHalfHeight(0) , CapsuleRadius(0) , bInsideOfObject(false)
62 Пустое тело функции.
```

<a id="sym-1301413"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 66 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnCheatManagerCreated,UCheatManager *)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCheatManagerCreated,UCheatManager *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1301414"></a>

## UCheatManagerExtension::GetWorld

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 77 · prototype

```
UWorld * UCheatManagerExtension::GetWorld() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319157)

Комментарий исходника

```
Use the outer cheat manager to get a World.
```

<a id="sym-1301415"></a>

## UCheatManagerExtension::GetPlayerController

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 80 · prototype

```
APlayerController * UCheatManagerExtension::GetPlayerController() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319158)

<a id="sym-1301416"></a>

## UCheatManagerExtension::AddedToCheatManager

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 83 · prototype

```
void UCheatManagerExtension::AddedToCheatManager()
```

Явное объявление · строки 83–83

```
83 Событие UCheatManagerExtension::AddedToCheatManager допускает переопределение в Blueprint. Нативная точка реализации — AddedToCheatManager_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1320.md#sym-1319159)

<a id="sym-1301417"></a>

## UCheatManagerExtension::AddedToCheatManager_Implementation

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 84 · prototype

```
void UCheatManagerExtension::AddedToCheatManager_Implementation()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319159)

<a id="sym-1301418"></a>

## UCheatManagerExtension::RemovedFromCheatManager

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 87 · prototype

```
void UCheatManagerExtension::RemovedFromCheatManager()
```

Явное объявление · строки 87–87

```
87 Событие UCheatManagerExtension::RemovedFromCheatManager допускает переопределение в Blueprint. Нативная точка реализации — RemovedFromCheatManager_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1320.md#sym-1319160)

<a id="sym-1301419"></a>

## UCheatManagerExtension::RemovedFromCheatManager_Implementation

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 88 · prototype

```
void UCheatManagerExtension::RemovedFromCheatManager_Implementation()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319160)

<a id="sym-1301420"></a>

## UCheatManagerExtension::DoExtensionSpecificBugItLog

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 90 · prototype

```
void UCheatManagerExtension::DoExtensionSpecificBugItLog(FOutputDevice & OutputFile)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319161)

<a id="sym-1301421"></a>

## UCheatManager::ProcessConsoleExec

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 103 · prototype

```
bool UCheatManager::ProcessConsoleExec(const TCHAR * Cmd,FOutputDevice & Ar,UObject * Executor)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319164)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1301422"></a>

## UCheatManager::IsDebugCapsuleSweepPawnEnabled

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 129 · function

```
bool UCheatManager::IsDebugCapsuleSweepPawnEnabled()
```

AST · строки 129–129

```
129 Возвращает bDebugCapsuleSweepPawn
```

<a id="sym-1301423"></a>

## UCheatManager::FreezeFrame

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 160 · prototype

```
void UCheatManager::FreezeFrame(float Delay)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319165)

Комментарий исходника

```
Pause the game for Delay seconds.
```

<a id="sym-1301424"></a>

## UCheatManager::Teleport

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 164 · prototype

```
void UCheatManager::Teleport()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319166)

Комментарий исходника

```
Teleport to surface player is looking at.
```

<a id="sym-1301425"></a>

## UCheatManager::ChangeSize

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 168 · prototype

```
void UCheatManager::ChangeSize(float F)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319167)

Комментарий исходника

```
Scale the player's size to be F * default size.
```

<a id="sym-1301426"></a>

## UCheatManager::Fly

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 172 · prototype

```
void UCheatManager::Fly()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319168)

Комментарий исходника

```
Pawn can fly.
```

<a id="sym-1301427"></a>

## UCheatManager::Walk

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 176 · prototype

```
void UCheatManager::Walk()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319169)

Комментарий исходника

```
Return to walking movement mode from Fly or Ghost cheat.
```

<a id="sym-1301428"></a>

## UCheatManager::Ghost

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 180 · prototype

```
void UCheatManager::Ghost()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319170)

Комментарий исходника

```
Pawn no longer collides with the world, and can fly
```

<a id="sym-1301429"></a>

## UCheatManager::God

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 184 · prototype

```
void UCheatManager::God()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319171)

Комментарий исходника

```
Invulnerability cheat.
```

<a id="sym-1301430"></a>

## UCheatManager::Slomo

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 188 · prototype

```
void UCheatManager::Slomo(float NewTimeDilation)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319172)

Комментарий исходника

```
Modify time dilation to change apparent speed of passage of time. e.g. "Slomo 0.1" makes everything move very slowly, while "Slomo 10" makes everything move very fast.
```

<a id="sym-1301431"></a>

## UCheatManager::DamageTarget

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 192 · prototype

```
void UCheatManager::DamageTarget(float DamageAmount)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319173)

Комментарий исходника

```
Damage the actor you're looking at (sourced from the player).
```

<a id="sym-1301432"></a>

## UCheatManager::DestroyTarget

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 196 · prototype

```
void UCheatManager::DestroyTarget()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319174)

Комментарий исходника

```
Destroy the actor you're looking at.
```

<a id="sym-1301433"></a>

## UCheatManager::DestroyAll

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 200 · prototype

```
void UCheatManager::DestroyAll(TSubclassOf<class AActor> aClass)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319175)

Комментарий исходника

```
Destroy all actors of class aClass
```

<a id="sym-1301434"></a>

## UCheatManager::DestroyAllPawnsExceptTarget

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 204 · prototype

```
void UCheatManager::DestroyAllPawnsExceptTarget()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319176)

Комментарий исходника

```
Destroy all pawns except for the (pawn) target.  If no (pawn) target is found we don't destroy anything.
```

<a id="sym-1301435"></a>

## UCheatManager::DestroyPawns

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 208 · prototype

```
void UCheatManager::DestroyPawns(TSubclassOf<class APawn> aClass)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319177)

Комментарий исходника

```
Destroys (by calling destroy directly) all non-player pawns of class aClass in the level
```

<a id="sym-1301436"></a>

## UCheatManager::Summon

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 212 · prototype

```
void UCheatManager::Summon(const FString & ClassName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319178)

Комментарий исходника

```
Load Classname and spawn an actor of that class
```

<a id="sym-1301437"></a>

## UCheatManager::PlayersOnly

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 216 · prototype

```
void UCheatManager::PlayersOnly()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319179)

Комментарий исходника

```
Freeze everything in the level except for players.
```

<a id="sym-1301438"></a>

## UCheatManager::ViewSelf

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 220 · prototype

```
void UCheatManager::ViewSelf()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319180)

Комментарий исходника

```
Make controlled pawn the viewtarget again.
```

<a id="sym-1301439"></a>

## UCheatManager::ViewPlayer

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 224 · prototype

```
void UCheatManager::ViewPlayer(const FString & S)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319181)

Комментарий исходника

```
View from the point of view of player with PlayerName S.
```

<a id="sym-1301440"></a>

## UCheatManager::ViewActor

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 228 · prototype

```
void UCheatManager::ViewActor(FName ActorName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319182)

Комментарий исходника

```
View from the point of view of AActor with Name ActorName.
```

<a id="sym-1301441"></a>

## UCheatManager::ViewClass

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 232 · prototype

```
void UCheatManager::ViewClass(TSubclassOf<class AActor> DesiredClass)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319183)

Комментарий исходника

```
View from the point of view of an AActor of class DesiredClass.  Each subsequent ViewClass cycles through the list of actors of that class.
```

<a id="sym-1301442"></a>

## UCheatManager::StreamLevelIn

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 236 · prototype

```
void UCheatManager::StreamLevelIn(FName PackageName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319185)

Комментарий исходника

```
Stream in the given level.
```

<a id="sym-1301443"></a>

## UCheatManager::OnlyLoadLevel

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 240 · prototype

```
void UCheatManager::OnlyLoadLevel(FName PackageName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319186)

Комментарий исходника

```
Load the given level.
```

<a id="sym-1301444"></a>

## UCheatManager::StreamLevelOut

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 244 · prototype

```
void UCheatManager::StreamLevelOut(FName PackageName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319187)

Комментарий исходника

```
Stream out the given level.
```

<a id="sym-1301445"></a>

## UCheatManager::ToggleDebugCamera

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 248 · prototype

```
void UCheatManager::ToggleDebugCamera()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319188)

Комментарий исходника

```
Toggle between debug camera/player camera without locking gameplay and with locking local player controller input.
```

<a id="sym-1301446"></a>

## UCheatManager::IsDebugCameraActive

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 251 · prototype

```
bool UCheatManager::IsDebugCameraActive() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319189)

Комментарий исходника

```
Returns true if the player currently has a debug camera
```

<a id="sym-1301447"></a>

## UCheatManager::ToggleAILogging

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 255 · prototype

```
void UCheatManager::ToggleAILogging()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319196)

Комментарий исходника

```
toggles AI logging
```

<a id="sym-1301448"></a>

## UCheatManager::ServerToggleAILogging

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 258 · prototype

```
void UCheatManager::ServerToggleAILogging()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 755](symbols-1320.md#sym-1319196)

<a id="sym-1301449"></a>

## UCheatManager::DebugCapsuleSweep

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 262 · prototype

```
void UCheatManager::DebugCapsuleSweep()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319199)

Комментарий исходника

```
Toggle capsule trace debugging. Will trace a capsule from current view point and show where it hits the world
```

<a id="sym-1301450"></a>

## UCheatManager::DebugCapsuleSweepSize

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 266 · prototype

```
void UCheatManager::DebugCapsuleSweepSize(float HalfHeight,float Radius)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319200)

Комментарий исходника

```
Change Trace capsule size *
```

<a id="sym-1301451"></a>

## UCheatManager::DebugCapsuleSweepChannel

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 270 · prototype

```
void UCheatManager::DebugCapsuleSweepChannel(enum ECollisionChannel Channel)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319201)

Комментарий исходника

```
Change Trace Channel *
```

<a id="sym-1301452"></a>

## UCheatManager::DebugCapsuleSweepComplex

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 274 · prototype

```
void UCheatManager::DebugCapsuleSweepComplex(bool bTraceComplex)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319202)

Комментарий исходника

```
Change Trace Complex setting *
```

<a id="sym-1301453"></a>

## UCheatManager::DebugCapsuleSweepCapture

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 278 · prototype

```
void UCheatManager::DebugCapsuleSweepCapture()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319203)

Комментарий исходника

```
Capture current trace and add to persistent list *
```

<a id="sym-1301454"></a>

## UCheatManager::DebugCapsuleSweepPawn

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 282 · prototype

```
void UCheatManager::DebugCapsuleSweepPawn()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319204)

Комментарий исходника

```
Capture current local PC's pawn's location and add to persistent list *
```

<a id="sym-1301455"></a>

## UCheatManager::DebugCapsuleSweepClear

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 286 · prototype

```
void UCheatManager::DebugCapsuleSweepClear()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319205)

Комментарий исходника

```
Clear persistent list for trace capture *
```

<a id="sym-1301456"></a>

## UCheatManager::TestCollisionDistance

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 290 · prototype

```
void UCheatManager::TestCollisionDistance()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319206)

Комментарий исходника

```
Test all volumes in the world to the player controller's view location*
```

<a id="sym-1301457"></a>

## UCheatManager::DumpOnlineSessionState

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 294 · prototype

```
void UCheatManager::DumpOnlineSessionState()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319207)

Комментарий исходника

```
Dump online session information
```

<a id="sym-1301458"></a>

## UCheatManager::DumpPartyState

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 298 · prototype

```
void UCheatManager::DumpPartyState()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319208)

Комментарий исходника

```
Dump known party information
```

<a id="sym-1301459"></a>

## UCheatManager::DumpChatState

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 302 · prototype

```
void UCheatManager::DumpChatState()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319209)

Комментарий исходника

```
Dump known chat information
```

<a id="sym-1301460"></a>

## UCheatManager::DumpVoiceMutingState

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 306 · prototype

```
void UCheatManager::DumpVoiceMutingState()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319210)

Комментарий исходника

```
Dump current state of voice chat
```

<a id="sym-1301461"></a>

## UCheatManager::BugItGo

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 313 · prototype

```
void UCheatManager::BugItGo(float X,float Y,float Z,float Pitch,float Yaw,float Roll)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319212)

Комментарий исходника

```
This will move the player and set their rotation to the passed in values.
We have this version of the BugIt family as it is easier to type in just raw numbers in the console.
```

<a id="sym-1301462"></a>

## UCheatManager::BugItGoString

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 319 · prototype

```
void UCheatManager::BugItGoString(const FString & TheLocation,const FString & TheRotation)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319213)

Комментарий исходника

```
This will move the player and set their rotation to the passed in values.
We have this version of the BugIt family strings can be passed in from the game ?options easily
```

<a id="sym-1301463"></a>

## UCheatManager::BugIt

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 328 · prototype

```
void UCheatManager::BugIt(const FString & ScreenShotDescription=TEXT (""))
```

[Разбор связанной реализации](symbols-1320.md#sym-1319215)

Комментарий исходника

```
This function is used to print out the BugIt location.  It prints out copy and paste versions for both IMing someone to type in
and also a gameinfo ?options version so that you can append it to your launching url and be taken to the correct place.
Additionally, it will take a screen shot so reporting bugs is a one command action!
```

<a id="sym-1301464"></a>

## UCheatManager::BugItStringCreator

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 332 · prototype

```
void UCheatManager::BugItStringCreator(FVector ViewLocation,FRotator ViewRotation,FString & GoString,FString & LocString)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319216)

Комментарий исходника

```
This will create a BugItGo string for us.  Nice for calling form c++ where you just want the string and no Screenshots *
```

<a id="sym-1301465"></a>

## UCheatManager::FlushLog

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 336 · prototype

```
void UCheatManager::FlushLog()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319217)

Комментарий исходника

```
This will force a flush of the output log to file
```

<a id="sym-1301466"></a>

## UCheatManager::LogLoc

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 340 · prototype

```
void UCheatManager::LogLoc()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319218)

Комментарий исходника

```
Logs the current location in bugit format without taking screenshot and further routing.
```

<a id="sym-1301467"></a>

## UCheatManager::SetWorldOrigin

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 344 · prototype

```
void UCheatManager::SetWorldOrigin()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319219)

Комментарий исходника

```
Translate world origin to this player position
```

<a id="sym-1301468"></a>

## UCheatManager::SetMouseSensitivityToDefault

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 348 · prototype

```
void UCheatManager::SetMouseSensitivityToDefault()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319220)

Комментарий исходника

```
Exec function to return the mouse sensitivity to its default value
```

<a id="sym-1301469"></a>

## UCheatManager::InvertMouse

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 352 · prototype

```
void UCheatManager::InvertMouse()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319221)

Комментарий исходника

```
Backwards compatibility exec function for people used to it instead of using InvertAxisKey
```

<a id="sym-1301470"></a>

## UCheatManager::CheatScript

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 356 · prototype

```
void UCheatManager::CheatScript(FString ScriptName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319222)

Комментарий исходника

```
Executes commands listed in CheatScript.ScriptName ini section of DefaultGame.ini
```

<a id="sym-1301471"></a>

## UCheatManager::SpawnServerStatReplicator

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 359 · prototype

```
void UCheatManager::SpawnServerStatReplicator()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319226)

<a id="sym-1301472"></a>

## UCheatManager::DestroyServerStatReplicator

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 362 · prototype

```
void UCheatManager::DestroyServerStatReplicator()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319227)

<a id="sym-1301473"></a>

## UCheatManager::ToggleServerStatReplicatorClientOverwrite

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 365 · prototype

```
void UCheatManager::ToggleServerStatReplicatorClientOverwrite()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319228)

<a id="sym-1301474"></a>

## UCheatManager::ToggleServerStatReplicatorUpdateStatNet

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 368 · prototype

```
void UCheatManager::ToggleServerStatReplicatorUpdateStatNet()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319229)

<a id="sym-1301475"></a>

## UCheatManager::UpdateSafeArea

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 371 · prototype

```
void UCheatManager::UpdateSafeArea()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319230)

<a id="sym-1301476"></a>

## UCheatManager::OnPlayerEndPlayed

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 374 · prototype

```
void UCheatManager::OnPlayerEndPlayed(AActor * Player,EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319163)

<a id="sym-1301477"></a>

## UCheatManager::BugItWorker

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 381 · prototype

```
void UCheatManager::BugItWorker(FVector TheLocation,FRotator TheRotation)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319214)

Комментарий исходника

```
This will move the player and set their rotation to the passed in values.
This actually does the location / rotation setting.  Additionally it will set you as ghost as the level may have
changed since the last time you were here.  And the bug may actually be inside of something.
```

<a id="sym-1301478"></a>

## UCheatManager::LogOutBugItGoToLogFile

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 384 · prototype

```
void UCheatManager::LogOutBugItGoToLogFile(const FString & InScreenShotDesc,const FString & InScreenShotPath,const FString & InGoString,const FString & InLocString)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319223)

Комментарий исходника

```
Bug it log to file
```

<a id="sym-1301479"></a>

## UCheatManager::TickCollisionDebug

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 388 · prototype

```
void UCheatManager::TickCollisionDebug()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319197)

Комментарий исходника

```
Do any trace debugging that is currently enabled
```

<a id="sym-1301480"></a>

## UCheatManager::AddCapsuleSweepDebugInfo

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 391 · prototype

```
void UCheatManager::AddCapsuleSweepDebugInfo(const FVector & LineTraceStart,const FVector & LineTraceEnd,const FVector & HitImpactLocation,const FVector & HitNormal,const FVector & HitImpactNormal,const FVector & HitLocation,float CapsuleHalfheight,float CapsuleRadius,bool bTracePawn,bool bInsideOfObject)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319198)

Комментарий исходника

```
Add Debug Trace info into current index - used when DebugCapsuleSweepPawn is on*
```

<a id="sym-1301481"></a>

## UCheatManager::SetLevelStreamingStatus

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 406 · prototype

```
void UCheatManager::SetLevelStreamingStatus(FName PackageName,bool bShouldBeLoaded,bool bShouldBeVisible)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319184)

Комментарий исходника

```
streaming level debugging
```

<a id="sym-1301482"></a>

## UCheatManager::ReceiveInitCheatManager

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 412 · prototype

```
void UCheatManager::ReceiveInitCheatManager()
```

Явное объявление · строки 412–412

```
412 Объявляет событие UCheatManager::ReceiveInitCheatManager для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301483"></a>

## UCheatManager::InitCheatManager

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 417 · prototype

```
void UCheatManager::InitCheatManager()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319192)

Комментарий исходника

```
Called when CheatManager is created to allow any needed initialization.
```

<a id="sym-1301484"></a>

## UCheatManager::ReceiveEndPlay

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 423 · prototype

```
void UCheatManager::ReceiveEndPlay()
```

Явное объявление · строки 423–423

```
423 Объявляет событие UCheatManager::ReceiveEndPlay для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301485"></a>

## UCheatManager::BeginDestroy

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 429 · prototype

```
void UCheatManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319193)

Комментарий исходника

```
Called before destroying the object.  This is called immediately upon deciding to destroy the object, to allow the object to begin an
asynchronous cleanup process.
```

<a id="sym-1301486"></a>

## UCheatManager::GetWorld

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 432 · prototype

```
UWorld * UCheatManager::GetWorld() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319211)

Комментарий исходника

```
Use the Outer Player Controller to get a World.
```

<a id="sym-1301487"></a>

## UCheatManager::AddCheatManagerExtension

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 436 · prototype

```
void UCheatManager::AddCheatManagerExtension(UCheatManagerExtension * CheatObject)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319231)

Комментарий исходника

```
Registers a cheat manager extension with this cheat manager
```

<a id="sym-1301488"></a>

## UCheatManager::RemoveCheatManagerExtension

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 439 · prototype

```
void UCheatManager::RemoveCheatManagerExtension(UCheatManagerExtension * CheatObject)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319232)

Комментарий исходника

```
Removes a cheat manager extension from this cheat manager
```

<a id="sym-1301489"></a>

## UCheatManager::FindCheatManagerExtension

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 442 · prototype

```
UCheatManagerExtension * UCheatManager::FindCheatManagerExtension(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319233)

Комментарий исходника

```
Finds a previously registered cheat manager extension of the specified class
```

<a id="sym-1301490"></a>

## UCheatManager::FindCheatManagerExtension

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 446 · function

```
T * UCheatManager::FindCheatManagerExtension() const
```

AST · строки 446–449

```
448 Возвращает CastChecked<T>(FindCheatManagerExtension(T::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-1301491"></a>

## UCheatManager::FindCheatManagerExtensionInterface

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 452 · prototype

```
UCheatManagerExtension * UCheatManager::FindCheatManagerExtensionInterface(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319234)

Комментарий исходника

```
Finds a previously registered cheat manager extension that implements the specified interface
```

<a id="sym-1301492"></a>

## UCheatManager::FindCheatManagerExtensionInterface

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 456 · function

```
T * UCheatManager::FindCheatManagerExtensionInterface() const
```

AST · строки 456–459

```
458 Возвращает CastChecked<T>(FindCheatManagerExtensionInterface(T::UClassType::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-1301493"></a>

## UCheatManager::RegisterForOnCheatManagerCreated

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 462 · prototype

```
FDelegateHandle UCheatManager::RegisterForOnCheatManagerCreated(FOnCheatManagerCreated::FDelegate && Delegate)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319235)

Комментарий исходника

```
Register a delegate to call whenever a cheat manager is spawned; it will also be called immediately for cheat managers that already exist at this point
```

<a id="sym-1301494"></a>

## UCheatManager::UnregisterFromOnCheatManagerCreated

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 465 · prototype

```
void UCheatManager::UnregisterFromOnCheatManagerCreated(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319236)

Комментарий исходника

```
Unregister a delegate previously registered with CallOrRegister_OnCheatManagerCreated
```

<a id="sym-1301495"></a>

## UCheatManager::DoGameSpecificBugItLog

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 468 · prototype

```
bool UCheatManager::DoGameSpecificBugItLog(FOutputDevice & OutputFile)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319224)

Комментарий исходника

```
Do game specific bugIt
```

<a id="sym-1301496"></a>

## UCheatManager::EnableDebugCamera

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 482 · prototype

```
void UCheatManager::EnableDebugCamera()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319190)

Комментарий исходника

```
Switch controller to debug camera without locking gameplay and with locking local player controller input
```

<a id="sym-1301497"></a>

## UCheatManager::DisableDebugCamera

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 486 · prototype

```
void UCheatManager::DisableDebugCamera()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319191)

Комментарий исходника

```
Switch controller from debug camera back to normal controller
```

<a id="sym-1301498"></a>

## UCheatManager::GetTarget

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 489 · prototype

```
AActor * UCheatManager::GetTarget(APlayerController * PlayerController,struct FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319225)

Комментарий исходника

```
Retrieve the given PlayerContoller's current "target" AActor.
```

<a id="sym-1301499"></a>

## UCheatManager::GetPlayerController

Source/Runtime/Engine/Classes/GameFramework/CheatManager.h, строка 493 · prototype

```
APlayerController * UCheatManager::GetPlayerController() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319237)

<a id="sym-1301500"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 18 · prototype

```
BlueprintAuthorityOnly DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams(FInstigatedAnyDamageSignature,float,Damage,const UDamageType *,DamageType,AActor *,DamagedActor,AActor *,DamageCauser)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstigatedAnyDamageSignature,float,Damage,const UDamageType *,DamageType,AActor *,DamagedActor,AActor *,DamageCauser). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:80  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-1301501"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPawnChangedSignature,APawn *)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FPawnChangedSignature,APawn *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1301502"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPossessedPawnChanged,APawn *,OldPawn,APawn *,NewPawn)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPossessedPawnChanged,APawn *,OldPawn,APawn *,NewPawn). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1301503"></a>

## AController::AController

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 46 · prototype

```
AController::AController(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1324.md#sym-1323796)

Комментарий исходника

```
Default Constructor
```

<a id="sym-1301504"></a>

## AController::SetPlayerState

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 51 · prototype

```
void AController::SetPlayerState(APlayerState * InPlayerState)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323833)

<a id="sym-1301505"></a>

## AController::SetPawn_Direct

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 72 · prototype

```
void AController::SetPawn_Direct(APawn * InPawn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323829)

<a id="sym-1301506"></a>

## AController::IsValidControlRotation

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 97 · prototype

```
bool AController::IsValidControlRotation(FRotator CheckRotation) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323803)

Комментарий исходника

```
Return false if rotation contains NaN or extremely large values (usually resulting from uninitialized values).
```

<a id="sym-1301507"></a>

## AController::AttachToPawn

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 125 · prototype

```
void AController::AttachToPawn(APawn * InPawn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323811)

Комментарий исходника

```
Physically attach the Controller to the specified Pawn, so that our position reflects theirs.
The attachment persists during possession of the pawn. The Controller's rotation continues to match the ControlRotation.
Attempting to attach to a nullptr Pawn will call DetachFromPawn() instead.
```

<a id="sym-1301508"></a>

## AController::DetachFromPawn

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 128 · prototype

```
void AController::DetachFromPawn()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323812)

Комментарий исходника

```
Detach the RootComponent from its parent, but only if bAttachToPawn is true and it was attached to a Pawn.
```

<a id="sym-1301509"></a>

## AController::AddPawnTickDependency

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 131 · prototype

```
void AController::AddPawnTickDependency(APawn * NewPawn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323828)

Комментарий исходника

```
Add dependency that makes us tick before the given Pawn. This minimizes latency between input processing and Pawn movement.
```

<a id="sym-1301510"></a>

## AController::RemovePawnTickDependency

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 134 · prototype

```
void AController::RemovePawnTickDependency(APawn * InOldPawn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323827)

Комментарий исходника

```
Remove dependency that makes us tick before the given Pawn.
```

<a id="sym-1301511"></a>

## AController::GetTransformComponent

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 137 · function

```
class:USceneComponent * AController::GetTransformComponent() const
```

AST · строки 137–137

```
137 Возвращает TransformComponent
```

<a id="sym-1301512"></a>

## AController::ChangeState

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 142 · prototype

```
void AController::ChangeState(FName NewState)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323846)

Комментарий исходника

```
Change the current state to named state
```

<a id="sym-1301513"></a>

## AController::IsInState

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 149 · prototype

```
bool AController::IsInState(FName InStateName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323848)

Комментарий исходника

```
States (uses FNames for replication, correlated to state flags) 
@param StateName the name of the state to test against
@return true if current state is StateName
```

<a id="sym-1301514"></a>

## AController::GetStateName

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 152 · prototype

```
FName AController::GetStateName() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323847)

Комментарий исходника

```
@return the name of the current state
```

<a id="sym-1301515"></a>

## AController::GetControlRotation

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 159 · prototype

```
FRotator AController::GetControlRotation() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323801)

Комментарий исходника

```
Get the control rotation. This is the full aim rotation, which may be different than a camera orientation (for example in a third person view),
and may differ from the rotation of the controlled Pawn (which may choose not to visually pitch or roll, for example).
```

<a id="sym-1301516"></a>

## AController::SetControlRotation

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 163 · prototype

```
void AController::SetControlRotation(const FRotator & NewRotation)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323802)

Комментарий исходника

```
Set the control rotation. The RootComponent's rotation will also be updated to match it if RootComponent->bAbsoluteRotation is true.
```

<a id="sym-1301517"></a>

## AController::SetInitialLocationAndRotation

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 167 · prototype

```
void AController::SetInitialLocationAndRotation(const FVector & NewLocation,const FRotator & NewRotation)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323800)

Комментарий исходника

```
Set the initial location and rotation of the controller, as well as the control rotation. Typically used when the controller is first created.
```

<a id="sym-1301518"></a>

## AController::LineOfSightTo

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 178 · prototype

```
bool AController::LineOfSightTo(const class AActor * Other,FVector ViewPoint=FVector (ForceInit),bool bAlternateChecks=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323815)

Комментарий исходника

```
Checks line to center and top of other actor
@param Other is the actor whose visibility is being checked.
@param ViewPoint is eye position visibility is being checked from.  If vect(0,0,0) passed in, uses current viewtarget's eye position.
@param bAlternateChecks used only in AIController implementation
@return true if controller's pawn can see Other actor.
```

<a id="sym-1301519"></a>

## AController::OnRep_Pawn

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 182 · prototype

```
void AController::OnRep_Pawn()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323832)

Комментарий исходника

```
Replication Notification Callbacks
```

<a id="sym-1301520"></a>

## AController::OnRep_PlayerState

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 185 · prototype

```
void AController::OnRep_PlayerState()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323834)

<a id="sym-1301521"></a>

## AController::GetPlayerState

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 192 · function

```
T * AController::GetPlayerState() const
```

AST · строки 192–195

```
194 Возвращает Cast<T>(PlayerState)
```

<a id="sym-1301522"></a>

## AController::ClientSetLocation

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 199 · prototype

```
void AController::ClientSetLocation(FVector NewLocation,FRotator NewRotation)
```

Явное объявление · строки 199–199

```
199 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetLocation_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1324.md#sym-1323824)

<a id="sym-1301523"></a>

## AController::ClientSetRotation

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 203 · prototype

```
void AController::ClientSetRotation(FRotator NewRotation,bool bResetCamera=false)
```

Явное объявление · строки 203–203

```
203 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetRotation_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1324.md#sym-1323826)

<a id="sym-1301524"></a>

## AController::K2_GetPawn

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 207 · prototype

```
APawn * AController::K2_GetPawn() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323851)

Комментарий исходника

```
Return the Pawn that is currently 'controlled' by this PlayerController
```

<a id="sym-1301525"></a>

## AController::GetOnNewPawnNotifier

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 209 · function

```
FPawnChangedSignature & AController::GetOnNewPawnNotifier()
```

Границы Ctags · строки 209–209

```
209 Возвращает OnNewPawn
```

<a id="sym-1301526"></a>

## AController::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 213 · prototype

```
void AController::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323859)

<a id="sym-1301527"></a>

## AController::TickActor

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 216 · prototype

```
void AController::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332104)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1301528"></a>

## AController::K2_DestroyActor

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 217 · prototype

```
void AController::K2_DestroyActor()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323797)

<a id="sym-1301529"></a>

## AController::DisplayDebug

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 218 · prototype

```
void AController::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323843)

<a id="sym-1301530"></a>

## AController::GetActorEyesViewPoint

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 219 · prototype

```
void AController::GetActorEyesViewPoint(FVector & out_Location,FRotator & out_Rotation) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323842)

<a id="sym-1301531"></a>

## AController::GetHumanReadableName

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 220 · prototype

```
FString AController::GetHumanReadableName() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323844)

<a id="sym-1301532"></a>

## AController::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 223 · prototype

```
void AController::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323816)

Комментарий исходника

```
Overridden to create the player replication info and perform other mundane initialization tasks.
```

<a id="sym-1301533"></a>

## AController::Reset

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 225 · prototype

```
void AController::Reset()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323822)

<a id="sym-1301534"></a>

## AController::Destroyed

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 226 · prototype

```
void AController::Destroyed()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323835)

<a id="sym-1301535"></a>

## AController::GetPreferredRemoteServer

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 228 · prototype

```
FRemoteServerId AController::GetPreferredRemoteServer() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323836)

<a id="sym-1301536"></a>

## AController::GetPawn

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 233 · function

```
TObjectPtr<APawn> AController::GetPawn() const
```

AST · строки 233–233

```
233 Возвращает Pawn
```

<a id="sym-1301537"></a>

## AController::GetPawn

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 237 · function

```
T * AController::GetPawn() const
```

AST · строки 237–240

```
239 Возвращает Cast<T>(Pawn)
```

<a id="sym-1301538"></a>

## AController::GetCharacter

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 243 · function

```
ACharacter * AController::GetCharacter() const
```

AST · строки 243–243

```
243 Возвращает Character
```

<a id="sym-1301539"></a>

## AController::SetPawn

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 246 · prototype

```
void AController::SetPawn(APawn * InPawn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323830)

Комментарий исходника

```
Setter for Pawn. Normally should only be used internally when possessing/unpossessing a Pawn.
```

<a id="sym-1301540"></a>

## AController::SetPawnFromRep

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 249 · prototype

```
void AController::SetPawnFromRep(APawn * InPawn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323831)

Комментарий исходника

```
Calls SetPawn and RepNotify locally
```

<a id="sym-1301541"></a>

## AController::GetViewTarget

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 253 · prototype

```
AActor * AController::GetViewTarget() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323813)

Комментарий исходника

```
Get the actor the controller is looking at
```

<a id="sym-1301542"></a>

## AController::GetDesiredRotation

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 257 · prototype

```
FRotator AController::GetDesiredRotation() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323841)

Комментарий исходника

```
Get the desired pawn target rotation
```

<a id="sym-1301543"></a>

## AController::IsPlayerController

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 261 · prototype

```
bool AController::IsPlayerController() const
```

[Разбор связанной реализации](symbols-1302.md#sym-1301579)

Комментарий исходника

```
Returns whether this Controller is a PlayerController.
```

<a id="sym-1301544"></a>

## AController::IsLocalPlayerController

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 265 · prototype

```
bool AController::IsLocalPlayerController() const
```

[Разбор связанной реализации](symbols-1302.md#sym-1301580)

Комментарий исходника

```
Returns whether this Controller is a locally controlled PlayerController.
```

<a id="sym-1301545"></a>

## AController::IsLocalController

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 269 · prototype

```
bool AController::IsLocalController() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323798)

Комментарий исходника

```
Returns whether this Controller is a local controller.
```

<a id="sym-1301546"></a>

## AController::CleanupPlayerState

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 272 · prototype

```
void AController::CleanupPlayerState()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323837)

Комментарий исходника

```
Called from Destroyed().  Cleans up PlayerState.
```

<a id="sym-1301547"></a>

## AController::Possess

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 284 · prototype

```
void AController::Possess(APawn * InPawn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323817)

Комментарий исходника

```
Handles attaching this controller to the specified pawn.
Only runs on the network authority (where HasAuthority() returns true).
Derived native classes can override OnPossess to filter the specified pawn.
When possessed pawn changed, blueprint class gets notified by ReceivePossess
and OnNewPawn delegate is broadcasted.
@param InPawn The Pawn to be possessed.
@see HasAuthority, OnPossess, ReceivePossess
```

<a id="sym-1301548"></a>

## AController::UnPossess

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 288 · prototype

```
void AController::UnPossess()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323819)

Комментарий исходника

```
Called to unpossess our pawn for any reason that is not the pawn being destroyed (destruction handled by PawnDestroyed()).
```

<a id="sym-1301549"></a>

## AController::ReceivePossess

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 293 · prototype

```
void AController::ReceivePossess(APawn * PossessedPawn)
```

Явное объявление · строки 293–293

```
293 Объявляет событие AController::ReceivePossess для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301550"></a>

## AController::OnPossess

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 299 · prototype

```
void AController::OnPossess(APawn * InPawn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323818)

Комментарий исходника

```
Overridable native function for when this controller is asked to possess a pawn.
@param InPawn The Pawn to be possessed
```

<a id="sym-1301551"></a>

## AController::ReceiveUnPossess

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 303 · prototype

```
void AController::ReceiveUnPossess(APawn * UnpossessedPawn)
```

Явное объявление · строки 303–303

```
303 Объявляет событие AController::ReceiveUnPossess для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301552"></a>

## AController::OnUnPossess

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 306 · prototype

```
void AController::OnUnPossess()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323820)

Комментарий исходника

```
Overridable native function for when this controller unpossesses its pawn.
```

<a id="sym-1301553"></a>

## AController::PawnPendingDestroy

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 313 · prototype

```
void AController::PawnPendingDestroy(APawn * inPawn)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323821)

Комментарий исходника

```
Called to unpossess our pawn because it is going to be destroyed.
(other unpossession handled by UnPossess())
```

<a id="sym-1301554"></a>

## AController::InstigatedAnyDamage

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 316 · prototype

```
void AController::InstigatedAnyDamage(float Damage,const class UDamageType * DamageType,class AActor * DamagedActor,class AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323838)

Комментарий исходника

```
Called when this controller instigates ANY damage
```

<a id="sym-1301555"></a>

## AController::InitPlayerState

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 319 · prototype

```
void AController::InitPlayerState()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323839)

Комментарий исходника

```
spawns and initializes the PlayerState for this Controller
```

<a id="sym-1301556"></a>

## AController::GameHasEnded

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 326 · prototype

```
void AController::GameHasEnded(class AActor * EndGameFocus=nullptr,bool bIsWinner=false)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323840)

Комментарий исходника

```
Called from game mode upon end of the game, used to transition to proper state. 
@param EndGameFocus Actor to set as the view target on end game
@param bIsWinner true if this controller is on winning team
```

<a id="sym-1301557"></a>

## AController::GetPlayerViewPoint

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 337 · prototype

```
void AController::GetPlayerViewPoint(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323814)

Комментарий исходника

```
Returns Player's Point of View
For the AI this means the Pawn's 'Eyes' ViewPoint
For a Human player, this means the Camera's ViewPoint

@output	out_Location, view location of player
@output	out_rotation, view rotation of player
```

<a id="sym-1301558"></a>

## AController::FailedToSpawnPawn

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 340 · prototype

```
void AController::FailedToSpawnPawn()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323799)

Комментарий исходника

```
GameMode failed to spawn pawn for me.
```

<a id="sym-1301559"></a>

## AController::GetNavAgentPropertiesRef

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 343 · prototype

```
const struct FNavAgentProperties & AController::GetNavAgentPropertiesRef() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323852)

Комментарий исходника

```
~ Begin INavAgentInterface Interface
```

<a id="sym-1301560"></a>

## AController::GetNavAgentLocation

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 344 · prototype

```
FVector AController::GetNavAgentLocation() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323853)

<a id="sym-1301561"></a>

## AController::GetMoveGoalReachTest

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 345 · prototype

```
void AController::GetMoveGoalReachTest(const AActor * MovingActor,const FVector & MoveOffset,FVector & GoalOffset,float & GoalRadius,float & GoalHalfHeight) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323854)

<a id="sym-1301562"></a>

## AController::ShouldPostponePathUpdates

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 346 · prototype

```
bool AController::ShouldPostponePathUpdates() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323855)

<a id="sym-1301563"></a>

## AController::IsFollowingAPath

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 347 · prototype

```
bool AController::IsFollowingAPath() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323856)

<a id="sym-1301564"></a>

## AController::GetPathFollowingAgent

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 348 · prototype

```
IPathFollowingAgentInterface * AController::GetPathFollowingAgent() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323857)

<a id="sym-1301565"></a>

## AController::StopMovement

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 353 · prototype

```
void AController::StopMovement()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323858)

Комментарий исходника

```
Aborts the move the controller is currently performing
```

<a id="sym-1301566"></a>

## AController::SetIgnoreMoveInput

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 360 · prototype

```
void AController::SetIgnoreMoveInput(bool bNewMoveInput)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323804)

Комментарий исходника

```
Locks or unlocks movement input, consecutive calls stack up and require the same amount of calls to undo, or can all be undone using ResetIgnoreMoveInput.
@param bNewMoveInput	If true, move input is ignored. If false, input is not ignored.
```

<a id="sym-1301567"></a>

## AController::ResetIgnoreMoveInput

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 364 · prototype

```
void AController::ResetIgnoreMoveInput()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323805)

Комментарий исходника

```
Stops ignoring move input by resetting the ignore move input state.
```

<a id="sym-1301568"></a>

## AController::IsMoveInputIgnored

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 368 · prototype

```
bool AController::IsMoveInputIgnored() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323806)

Комментарий исходника

```
Returns true if movement input is ignored.
```

<a id="sym-1301569"></a>

## AController::SetIgnoreLookInput

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 375 · prototype

```
void AController::SetIgnoreLookInput(bool bNewLookInput)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323807)

Комментарий исходника

```
Locks or unlocks look input, consecutive calls stack up and require the same amount of calls to undo, or can all be undone using ResetIgnoreLookInput.
@param bNewLookInput	If true, look input is ignored. If false, input is not ignored.
```

<a id="sym-1301570"></a>

## AController::ResetIgnoreLookInput

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 379 · prototype

```
void AController::ResetIgnoreLookInput()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323808)

Комментарий исходника

```
Stops ignoring look input by resetting the ignore look input state.
```

<a id="sym-1301571"></a>

## AController::IsLookInputIgnored

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 383 · prototype

```
bool AController::IsLookInputIgnored() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323809)

Комментарий исходника

```
Returns true if look input is ignored.
```

<a id="sym-1301572"></a>

## AController::ResetIgnoreInputFlags

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 387 · prototype

```
void AController::ResetIgnoreInputFlags()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323810)

Комментарий исходника

```
Reset move and look input ignore flags.
```

<a id="sym-1301573"></a>

## AController::CurrentLevelUnloaded

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 390 · prototype

```
void AController::CurrentLevelUnloaded()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323845)

Комментарий исходника

```
Called when the level this controller is in is unloaded via streaming.
```

<a id="sym-1301574"></a>

## AController::ShouldParticipateInSeamlessTravel

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 393 · prototype

```
bool AController::ShouldParticipateInSeamlessTravel() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323860)

Комментарий исходника

```
Returns whether this controller should persist through seamless travel
```

<a id="sym-1301575"></a>

## AController::BeginInactiveState

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 397 · prototype

```
void AController::BeginInactiveState()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323849)

Комментарий исходника

```
State entered when inactive (no possessed pawn, not spectating, etc).
```

<a id="sym-1301576"></a>

## AController::EndInactiveState

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 400 · prototype

```
void AController::EndInactiveState()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323850)

Комментарий исходника

```
Called when leaving the inactive state
```

<a id="sym-1301577"></a>

## AController::ReceiveInstigatedAnyDamage

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 404 · prototype

```
void AController::ReceiveInstigatedAnyDamage(float Damage,const class UDamageType * DamageType,class AActor * DamagedActor,class AActor * DamageCauser)
```

Явное объявление · строки 404–404

```
404 Объявляет событие AController::ReceiveInstigatedAnyDamage для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301578"></a>

## AController::HIDE_ACTOR_TRANSFORM_FUNCTIONS

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 408 · prototype

```
AController::HIDE_ACTOR_TRANSFORM_FUNCTIONS()
```

[Одноимённые определения макроса](macros.md#macro-622)

Комментарий исходника

```
Hidden functions that don't make sense to use on this class.
```

<a id="sym-1301579"></a>

## AController::IsPlayerController

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 415 · function

```
bool AController::IsPlayerController() const
```

AST · строки 415–418

```
417 Возвращает bIsPlayerController
```

<a id="sym-1301580"></a>

## AController::IsLocalPlayerController

Source/Runtime/Engine/Classes/GameFramework/Controller.h, строка 420 · function

```
bool AController::IsLocalPlayerController() const
```

AST · строки 420–423

```
422 Возвращает IsPlayerController() && IsLocalController()
```

<a id="sym-1301581"></a>

## FDebugTextInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/DebugTextInfo.h, строка 21 · prototype

```
FDebugTextInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1301582"></a>

## FDebugTextInfo::FDebugTextInfo

Source/Runtime/Engine/Classes/GameFramework/DebugTextInfo.h, строка 75 · function

```
FDebugTextInfo::FDebugTextInfo()
```

AST · строки 75–89

```
76 Инициализирует — : SrcActor(NULL) , SrcActorOffset(ForceInit) , SrcActorDesiredOffset(ForceInit) , TimeRemaining(0) , Duration(0) , TextColor(ForceInit) , bAbsoluteLocation(false) , bKeepAttachedToActor(false) , bDrawShadow(false) , OrigActorLocation(ForceInit) , Font(NULL) , FontScale(1.0f)
88 Пустое тело функции.
```

<a id="sym-1301583"></a>

## ADefaultPawn::GetMovementComponent

Source/Runtime/Engine/Classes/GameFramework/DefaultPawn.h, строка 30 · prototype

```
UPawnMovementComponent * ADefaultPawn::GetMovementComponent() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325023)

Комментарий исходника

```
Begin Pawn overrides
```

<a id="sym-1301584"></a>

## ADefaultPawn::SetupPlayerInputComponent

Source/Runtime/Engine/Classes/GameFramework/DefaultPawn.h, строка 31 · prototype

```
void ADefaultPawn::SetupPlayerInputComponent(UInputComponent * InInputComponent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325016)

<a id="sym-1301585"></a>

## ADefaultPawn::UpdateNavigationRelevance

Source/Runtime/Engine/Classes/GameFramework/DefaultPawn.h, строка 32 · prototype

```
void ADefaultPawn::UpdateNavigationRelevance()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325017)

<a id="sym-1301586"></a>

## ADefaultPawn::MoveForward

Source/Runtime/Engine/Classes/GameFramework/DefaultPawn.h, строка 41 · prototype

```
void ADefaultPawn::MoveForward(float Val)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325019)

Комментарий исходника

```
Input callback to move forward in local space (or backward if Val is negative).
@param Val Amount of movement in the forward direction (or backward if negative).
@see APawn::AddMovementInput()
```

<a id="sym-1301587"></a>

## ADefaultPawn::MoveRight

Source/Runtime/Engine/Classes/GameFramework/DefaultPawn.h, строка 49 · prototype

```
void ADefaultPawn::MoveRight(float Val)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325018)

Комментарий исходника

```
Input callback to strafe right in local space (or left if Val is negative).
@param Val Amount of movement in the right direction (or left if negative).
@see APawn::AddMovementInput()
```

<a id="sym-1301588"></a>

## ADefaultPawn::MoveUp_World

Source/Runtime/Engine/Classes/GameFramework/DefaultPawn.h, строка 57 · prototype

```
void ADefaultPawn::MoveUp_World(float Val)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325020)

Комментарий исходника

```
Input callback to move up in world space (or down if Val is negative).
@param Val Amount of movement in the world up direction (or down if negative).
@see APawn::AddMovementInput()
```

<a id="sym-1301589"></a>

## ADefaultPawn::TurnAtRate

Source/Runtime/Engine/Classes/GameFramework/DefaultPawn.h, строка 64 · prototype

```
void ADefaultPawn::TurnAtRate(float Rate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325021)

Комментарий исходника

```
Called via input to turn at a given rate.
@param Rate	This is a normalized rate, i.e. 1.0 means 100% of desired turn rate
```

<a id="sym-1301590"></a>

## ADefaultPawn::LookUpAtRate

Source/Runtime/Engine/Classes/GameFramework/DefaultPawn.h, строка 71 · prototype

```
void ADefaultPawn::LookUpAtRate(float Rate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325022)

Комментарий исходника

```
Called via input to look up at a given rate (or down if Rate is negative).
@param Rate	This is a normalized rate, i.e. 1.0 means 100% of desired turn rate
```

<a id="sym-1301591"></a>

## ADefaultPawn::GetCollisionComponent

Source/Runtime/Engine/Classes/GameFramework/DefaultPawn.h, строка 114 · function

```
USphereComponent * ADefaultPawn::GetCollisionComponent() const
```

AST · строки 114–114

```
114 Возвращает CollisionComponent
```

<a id="sym-1301592"></a>

## ADefaultPawn::GetMeshComponent

Source/Runtime/Engine/Classes/GameFramework/DefaultPawn.h, строка 116 · function

```
UStaticMeshComponent * ADefaultPawn::GetMeshComponent() const
```

AST · строки 116–116

```
116 Возвращает MeshComponent
```

<a id="sym-1301593"></a>

## ADefaultPhysicsVolume::ShouldCheckCollisionComponentForErrors

Source/Runtime/Engine/Classes/GameFramework/DefaultPhysicsVolume.h, строка 26 · function

```
bool ADefaultPhysicsVolume::ShouldCheckCollisionComponentForErrors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1301594"></a>

## UEngineMessage::ClientReceive

Source/Runtime/Engine/Classes/GameFramework/EngineMessage.h, строка 48 · prototype

```
void UEngineMessage::ClientReceive(const FClientReceiveData & ClientData) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326815)

Комментарий исходника

```
~ Begin ULocalMessage Interface
```

<a id="sym-1301595"></a>

## UFloatingPawnMovement::TickComponent

Source/Runtime/Engine/Classes/GameFramework/FloatingPawnMovement.h, строка 27 · prototype

```
void UFloatingPawnMovement::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326932)

Комментарий исходника

```
Begin UActorComponent Interface
```

<a id="sym-1301596"></a>

## UFloatingPawnMovement::GetMaxSpeed

Source/Runtime/Engine/Classes/GameFramework/FloatingPawnMovement.h, строка 31 · function

```
float UFloatingPawnMovement::GetMaxSpeed() const
```

AST · строки 31–31

```
31 Возвращает MaxSpeed
```

<a id="sym-1301597"></a>

## UFloatingPawnMovement::ResolvePenetrationImpl

Source/Runtime/Engine/Classes/GameFramework/FloatingPawnMovement.h, строка 34 · prototype

```
bool UFloatingPawnMovement::ResolvePenetrationImpl(const FVector & Adjustment,const FHitResult & Hit,const FQuat & NewRotation)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326935)

<a id="sym-1301598"></a>

## UFloatingPawnMovement::ApplyControlInputToVelocity

Source/Runtime/Engine/Classes/GameFramework/FloatingPawnMovement.h, строка 61 · prototype

```
void UFloatingPawnMovement::ApplyControlInputToVelocity(float DeltaTime)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326934)

Комментарий исходника

```
Update Velocity based on input. Also applies gravity.
```

<a id="sym-1301599"></a>

## UFloatingPawnMovement::LimitWorldBounds

Source/Runtime/Engine/Classes/GameFramework/FloatingPawnMovement.h, строка 64 · prototype

```
bool UFloatingPawnMovement::LimitWorldBounds()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326933)

Комментарий исходника

```
Prevent Pawn from leaving the world bounds (if that restriction is enabled in WorldSettings)
```

<a id="sym-1301600"></a>

## FForceFeedbackChannelDetails::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 19 · prototype

```
FForceFeedbackChannelDetails::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1301601"></a>

## FForceFeedbackChannelDetails::FForceFeedbackChannelDetails

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 40 · function

```
FForceFeedbackChannelDetails::FForceFeedbackChannelDetails()
```

AST · строки 40–46

```
41 Инициализирует — : bAffectsLeftLarge(true) , bAffectsLeftSmall(true) , bAffectsRightLarge(true) , bAffectsRightSmall(true)
45 Пустое тело функции.
```

<a id="sym-1301602"></a>

## FActiveForceFeedbackEffect::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 52 · prototype

```
FActiveForceFeedbackEffect::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1301603"></a>

## FActiveForceFeedbackEffect::FActiveForceFeedbackEffect

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 70 · function

```
FActiveForceFeedbackEffect::FActiveForceFeedbackEffect()
```

AST · строки 70–76

```
71 Инициализирует — : ForceFeedbackEffect(nullptr) , PlayTime(0.f) , PlatformUser(PLATFORMUSERID_NONE) , bActivatedDeviceProperties(false)
75 Пустое тело функции.
```

<a id="sym-1301604"></a>

## FActiveForceFeedbackEffect::FActiveForceFeedbackEffect

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 78 · function

```
FActiveForceFeedbackEffect::FActiveForceFeedbackEffect(UForceFeedbackEffect * InEffect,FForceFeedbackParameters InParameters,FPlatformUserId InPlatformUser)
```

AST · строки 78–85

```
79 Инициализирует — : ForceFeedbackEffect(InEffect) , Parameters(InParameters) , PlayTime(0.f) , PlatformUser(InPlatformUser) , bActivatedDeviceProperties(false)
84 Пустое тело функции.
```

<a id="sym-1301605"></a>

## FActiveForceFeedbackEffect::~FActiveForceFeedbackEffect

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 87 · prototype

```
FActiveForceFeedbackEffect::~FActiveForceFeedbackEffect()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327466)

<a id="sym-1301606"></a>

## FActiveForceFeedbackEffect::Update

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 90 · prototype

```
bool FActiveForceFeedbackEffect::Update(float DeltaTime,FForceFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327468)

Комментарий исходника

```
Updates the final force feedback values based on this effect.  Returns true if the effect should continue playing, false if it is finished.
```

<a id="sym-1301607"></a>

## FActiveForceFeedbackEffect::ActivateDeviceProperties

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 93 · prototype

```
void FActiveForceFeedbackEffect::ActivateDeviceProperties()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327469)

Комментарий исходника

```
Activates all the device properties with the input device subsystem
```

<a id="sym-1301608"></a>

## FActiveForceFeedbackEffect::ResetDeviceProperties

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 96 · prototype

```
void FActiveForceFeedbackEffect::ResetDeviceProperties()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327470)

Комментарий исходника

```
Reset any device properties that may need to be after the duration of this effect has ended.
```

<a id="sym-1301609"></a>

## FActiveForceFeedbackEffect::GetValues

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 99 · prototype

```
void FActiveForceFeedbackEffect::GetValues(FForceFeedbackValues & Values) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327467)

Комментарий исходника

```
Gets the current values at the stored play time
```

<a id="sym-1301610"></a>

## FForceFeedbackEffectOverridenChannelDetails::FForceFeedbackEffectOverridenChannelDetails

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 108 · prototype

```
FForceFeedbackEffectOverridenChannelDetails::FForceFeedbackEffectOverridenChannelDetails()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327460)

<a id="sym-1301611"></a>

## UForceFeedbackEffect::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 138 · prototype

```
void UForceFeedbackEffect::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327461)

<a id="sym-1301612"></a>

## UForceFeedbackEffect::GetDuration

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 141 · prototype

```
float UForceFeedbackEffect::GetDuration()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327462)

<a id="sym-1301613"></a>

## UForceFeedbackEffect::GetTotalDevicePropertyDuration

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 144 · prototype

```
float UForceFeedbackEffect::GetTotalDevicePropertyDuration()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327463)

Комментарий исходника

```
Returns the longest duration of any active UInputDeviceProperty's that this effect has on it.
```

<a id="sym-1301614"></a>

## UForceFeedbackEffect::GetValues

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 146 · prototype

```
void UForceFeedbackEffect::GetValues(const float EvalTime,FForceFeedbackValues & Values,const FPlatformUserId PlatformUser,float ValueMultiplier=1.f) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327464)

<a id="sym-1301615"></a>

## UForceFeedbackEffect::GetCurrentChannelDetails

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackEffect.h, строка 153 · prototype

```
const TArray<FForceFeedbackChannelDetails> & UForceFeedbackEffect::GetCurrentChannelDetails(const FPlatformUserId PlatformUser) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327465)

Комментарий исходника

```
Returns the channel details that should currently be used for the given platform.
This will return one of the OverridenDetails if the current platform has one specified.
If there isn't an override specified, then it will return the generic "ChannelDetails" array.
```

<a id="sym-1301616"></a>

## FForceFeedbackParameters::FForceFeedbackParameters

Source/Runtime/Engine/Classes/GameFramework/ForceFeedbackParameters.h, строка 12 · function

```
FForceFeedbackParameters::FForceFeedbackParameters()
```

AST · строки 12–16

```
13 Инициализирует — : bLooping(false) , bIgnoreTimeDilation(false) , bPlayWhilePaused(false)
16 Пустое тело функции.
```

<a id="sym-1301617"></a>

## AGameMode::GetMatchState

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 43 · function

```
FName AGameMode::GetMatchState() const
```

AST · строки 43–43

```
43 Возвращает MatchState
```

<a id="sym-1301618"></a>

## AGameMode::IsMatchInProgress

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 47 · prototype

```
bool AGameMode::IsMatchInProgress() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327978)

Комментарий исходника

```
Returns true if the match state is InProgress or other gameplay state
```

<a id="sym-1301619"></a>

## AGameMode::StartMatch

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 51 · prototype

```
void AGameMode::StartMatch()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327968)

Комментарий исходника

```
Transition from WaitingToStart to InProgress. You can call this manually, will also get called if ReadyToStartMatch returns true
```

<a id="sym-1301620"></a>

## AGameMode::EndMatch

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 55 · prototype

```
void AGameMode::EndMatch()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327971)

Комментарий исходника

```
Transition from InProgress to WaitingPostMatch. You can call this manually, will also get called if ReadyToEndMatch returns true
```

<a id="sym-1301621"></a>

## AGameMode::RestartGame

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 59 · prototype

```
void AGameMode::RestartGame()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327962)

Комментарий исходника

```
Restart the game, by default travel to the current map
```

<a id="sym-1301622"></a>

## AGameMode::AbortMatch

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 63 · prototype

```
void AGameMode::AbortMatch()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327975)

Комментарий исходника

```
Report that a match has failed due to unrecoverable error
```

<a id="sym-1301623"></a>

## AGameMode::SetMatchState

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 72 · prototype

```
void AGameMode::SetMatchState(FName NewState)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327980)

Комментарий исходника

```
Updates the match state and calls the appropriate transition functions
```

<a id="sym-1301624"></a>

## AGameMode::OnMatchStateSet

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 75 · prototype

```
void AGameMode::OnMatchStateSet()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327981)

Комментарий исходника

```
Overridable virtual function to dispatch the appropriate transition functions before GameState and Blueprints get SetMatchState calls.
```

<a id="sym-1301625"></a>

## AGameMode::K2_OnSetMatchState

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 79 · prototype

```
void AGameMode::K2_OnSetMatchState(FName NewState)
```

Явное объявление · строки 79–79

```
79 Объявляет событие AGameMode::K2_OnSetMatchState для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301626"></a>

## AGameMode::HandleMatchIsWaitingToStart

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 84 · prototype

```
void AGameMode::HandleMatchIsWaitingToStart()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327966)

Комментарий исходника

```
Called when the state transitions to WaitingToStart
```

<a id="sym-1301627"></a>

## AGameMode::ReadyToStartMatch

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 88 · prototype

```
bool AGameMode::ReadyToStartMatch()
```

Явное объявление · строки 88–88

```
88 Событие AGameMode::ReadyToStartMatch допускает переопределение в Blueprint. Нативная точка реализации — ReadyToStartMatch_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1328.md#sym-1327967)

<a id="sym-1301628"></a>

## AGameMode::HandleMatchHasStarted

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 91 · prototype

```
void AGameMode::HandleMatchHasStarted()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327969)

Комментарий исходника

```
Called when the state transitions to InProgress
```

<a id="sym-1301629"></a>

## AGameMode::ReadyToEndMatch

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 95 · prototype

```
bool AGameMode::ReadyToEndMatch()
```

Явное объявление · строки 95–95

```
95 Событие AGameMode::ReadyToEndMatch допускает переопределение в Blueprint. Нативная точка реализации — ReadyToEndMatch_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1328.md#sym-1327970)

<a id="sym-1301630"></a>

## AGameMode::HandleMatchHasEnded

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 98 · prototype

```
void AGameMode::HandleMatchHasEnded()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327972)

Комментарий исходника

```
Called when the map transitions to WaitingPostMatch
```

<a id="sym-1301631"></a>

## AGameMode::HandleLeavingMap

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 101 · prototype

```
void AGameMode::HandleLeavingMap()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327974)

Комментарий исходника

```
Called when the match transitions to LeavingMap
```

<a id="sym-1301632"></a>

## AGameMode::HandleMatchAborted

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 104 · prototype

```
void AGameMode::HandleMatchAborted()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327976)

Комментарий исходника

```
Called when the match transitions to Aborted
```

<a id="sym-1301633"></a>

## AGameMode::GetNetworkNumber

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 157 · prototype

```
FString AGameMode::GetNetworkNumber()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327960)

Комментарий исходника

```
Get local address
```

<a id="sym-1301634"></a>

## AGameMode::PlayerSwitchedToSpectatorOnly

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 160 · prototype

```
void AGameMode::PlayerSwitchedToSpectatorOnly(APlayerController * PC)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327986)

Комментарий исходника

```
Will remove the controller from the correct count then add them to the spectator count. *
```

<a id="sym-1301635"></a>

## AGameMode::RemovePlayerControllerFromPlayerCount

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 163 · prototype

```
void AGameMode::RemovePlayerControllerFromPlayerCount(APlayerController * PC)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327987)

Комментарий исходника

```
Removes the passed in player controller from the correct count for player/spectator/tranistioning *
```

<a id="sym-1301636"></a>

## AGameMode::GetTravelType

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 166 · prototype

```
bool AGameMode::GetTravelType()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327992)

Комментарий исходника

```
Return true if we want to travel_absolute, used by RestartGame by default
```

<a id="sym-1301637"></a>

## AGameMode::Say

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 170 · prototype

```
void AGameMode::Say(const FString & Msg)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327993)

Комментарий исходника

```
Exec command to broadcast a string to all players
```

<a id="sym-1301638"></a>

## AGameMode::Broadcast

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 173 · prototype

```
void AGameMode::Broadcast(AActor * Sender,const FString & Msg,FName Type=NAME_None)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327994)

Комментарий исходника

```
Broadcast a string to all players.
```

<a id="sym-1301639"></a>

## AGameMode::BroadcastLocalized

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 180 · prototype

```
void AGameMode::BroadcastLocalized(AActor * Sender,TSubclassOf<ULocalMessage> Message,int32 Switch=0,APlayerState * RelatedPlayerState_1=NULL,APlayerState * RelatedPlayerState_2=NULL,UObject * OptionalObject=NULL)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327995)

Комментарий исходника

```
Broadcast a localized message to all players.
Most message deal with 0 to 2 related PlayerStates.
The LocalMessage class defines how the PlayerState's and optional actor are used.
```

<a id="sym-1301640"></a>

## AGameMode::AddInactivePlayer

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 183 · prototype

```
void AGameMode::AddInactivePlayer(APlayerState * PlayerState,APlayerController * PC)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327996)

Комментарий исходника

```
Add PlayerState to the inactive list, remove from the active list
```

<a id="sym-1301641"></a>

## AGameMode::FindInactivePlayer

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 187 · prototype

```
bool AGameMode::FindInactivePlayer(APlayerController * PC)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327997)

Комментарий исходника

```
Attempt to find and associate an inactive PlayerState with entering PC.  
@Returns true if a PlayerState was found and associated with PC.
```

<a id="sym-1301642"></a>

## AGameMode::OverridePlayerState

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 190 · prototype

```
void AGameMode::OverridePlayerState(APlayerController * PC,APlayerState * OldPlayerState)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327999)

Комментарий исходника

```
Override PC's PlayerState with the values in OldPlayerState as part of the inactive player handling
```

<a id="sym-1301643"></a>

## AGameMode::SetSeamlessTravelViewTarget

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 193 · prototype

```
void AGameMode::SetSeamlessTravelViewTarget(APlayerController * PC)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327985)

Комментарий исходника

```
SetViewTarget of player control on server change
```

<a id="sym-1301644"></a>

## AGameMode::PreCommitMapChange

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 200 · prototype

```
void AGameMode::PreCommitMapChange(const FString & PreviousMapName,const FString & NextMapName)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328003)

Комментарий исходника

```
Called from CommitMapChange before unloading previous level. Used for asynchronous level streaming
@param PreviousMapName - Name of the previous persistent level
@param NextMapName - Name of the persistent level being streamed to
```

<a id="sym-1301645"></a>

## AGameMode::PostCommitMapChange

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 203 · prototype

```
void AGameMode::PostCommitMapChange()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328004)

Комментарий исходника

```
Called from CommitMapChange after unloading previous level and loading new level+sublevels. Used for asynchronous level streaming
```

<a id="sym-1301646"></a>

## AGameMode::NotifyPendingConnectionLost

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 210 · prototype

```
void AGameMode::NotifyPendingConnectionLost(const FUniqueNetIdRepl & ConnectionUniqueId)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328005)

Комментарий исходника

```
Called when a connection closes before getting to PostLogin() 

@param ConnectionUniqueId the unique id on the connection, if known (may be very early and impossible to know)
```

<a id="sym-1301647"></a>

## AGameMode::HandleDisconnect

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 213 · prototype

```
void AGameMode::HandleDisconnect(UWorld * InWorld,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328006)

Комментарий исходника

```
Handles when a player is disconnected, before the session does
```

<a id="sym-1301648"></a>

## AGameMode::Tick

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 216 · prototype

```
void AGameMode::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327982)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1301649"></a>

## AGameMode::InitGame

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 220 · prototype

```
void AGameMode::InitGame(const FString & MapName,const FString & Options,FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327961)

Комментарий исходника

```
~ Begin AGameModeBase Interface
```

<a id="sym-1301650"></a>

## AGameMode::StartPlay

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 221 · prototype

```
void AGameMode::StartPlay()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327965)

<a id="sym-1301651"></a>

## AGameMode::HasMatchStarted

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 222 · prototype

```
bool AGameMode::HasMatchStarted() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327977)

<a id="sym-1301652"></a>

## AGameMode::HasMatchEnded

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 224 · prototype

```
bool AGameMode::HasMatchEnded() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327979)

Комментарий исходника

```
Returns true if the match state is WaitingPostMatch or later
```

<a id="sym-1301653"></a>

## AGameMode::PostLogin

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 225 · prototype

```
void AGameMode::PostLogin(APlayerController * NewPlayer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327963)

<a id="sym-1301654"></a>

## AGameMode::Logout

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 226 · prototype

```
void AGameMode::Logout(AController * Exiting)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327964)

<a id="sym-1301655"></a>

## AGameMode::GetNumPlayers

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 227 · prototype

```
int32 AGameMode::GetNumPlayers()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327988)

<a id="sym-1301656"></a>

## AGameMode::GetNumSpectators

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 228 · prototype

```
int32 AGameMode::GetNumSpectators()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327989)

<a id="sym-1301657"></a>

## AGameMode::IsHandlingReplays

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 229 · prototype

```
bool AGameMode::IsHandlingReplays()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328002)

<a id="sym-1301658"></a>

## AGameMode::HandleStartingNewPlayer_Implementation

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 230 · prototype

```
void AGameMode::HandleStartingNewPlayer_Implementation(APlayerController * NewPlayer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327990)

<a id="sym-1301659"></a>

## AGameMode::PlayerCanRestart_Implementation

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 231 · prototype

```
bool AGameMode::PlayerCanRestart_Implementation(APlayerController * Player)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327991)

<a id="sym-1301660"></a>

## AGameMode::PostSeamlessTravel

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 232 · prototype

```
void AGameMode::PostSeamlessTravel()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328001)

<a id="sym-1301661"></a>

## AGameMode::HandleSeamlessTravelPlayer

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 233 · prototype

```
void AGameMode::HandleSeamlessTravelPlayer(AController * & C)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327983)

<a id="sym-1301662"></a>

## AGameMode::InitSeamlessTravelPlayer

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 234 · prototype

```
void AGameMode::InitSeamlessTravelPlayer(AController * NewController)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327984)

<a id="sym-1301663"></a>

## AGameMode::CanServerTravel

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 235 · prototype

```
bool AGameMode::CanServerTravel(const FString & URL,bool bAbsolute)
```

[Разбор связанной реализации](symbols-1328.md#sym-1328000)

<a id="sym-1301664"></a>

## AGameMode::StartToLeaveMap

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 236 · prototype

```
void AGameMode::StartToLeaveMap()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327973)

<a id="sym-1301665"></a>

## AGameMode::SpawnPlayerFromSimulate

Source/Runtime/Engine/Classes/GameFramework/GameMode.h, строка 237 · prototype

```
bool AGameMode::SpawnPlayerFromSimulate(const FVector & NewLocation,const FRotator & NewRotation)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328007)

<a id="sym-1301666"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameMode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1301667"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 29 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FCanUnpause)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanUnpause). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1301668"></a>

## AGameModeBase::InitGame

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 62 · prototype

```
void AGameModeBase::InitGame(const FString & MapName,const FString & Options,FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328010)

Комментарий исходника

```
Initialize the game.
The GameMode's InitGame() event is called before any other functions (including PreInitializeComponents() )
and is used by the GameMode to initialize parameters and spawn its helper classes.
@warning: this is called before actors' PreInitializeComponents.
```

<a id="sym-1301669"></a>

## AGameModeBase::InitGameState

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 69 · prototype

```
void AGameModeBase::InitGameState()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328011)

Комментарий исходника

```
Initialize the GameState actor with default settings
called during PreInitializeComponents() of the GameMode after a GameState has been spawned
as well as during Reset()
```

<a id="sym-1301670"></a>

## AGameModeBase::GetGameSessionClass

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 80 · prototype

```
TSubclassOf<AGameSession> AGameModeBase::GetGameSessionClass() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328013)

Комментарий исходника

```
Return GameSession class to use for this game
```

<a id="sym-1301671"></a>

## AGameModeBase::GetDefaultPawnClassForController

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 84 · prototype

```
UClass * AGameModeBase::GetDefaultPawnClassForController(AController * InController)
```

Явное объявление · строки 84–84

```
84 Событие AGameModeBase::GetDefaultPawnClassForController допускает переопределение в Blueprint. Нативная точка реализации — GetDefaultPawnClassForController_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328014)

<a id="sym-1301672"></a>

## AGameModeBase::GetGameNetDriverReplicationSystem

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 122 · function

```
EReplicationSystem AGameModeBase::GetGameNetDriverReplicationSystem() const
```

AST · строки 122–122

```
122 Возвращает GameNetDriverReplicationSystem
```

<a id="sym-1301673"></a>

## AGameModeBase::GetGameState

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 137 · function

```
T * AGameModeBase::GetGameState() const
```

AST · строки 137–140

```
139 Возвращает Cast<T>(GameState)
```

<a id="sym-1301674"></a>

## AGameModeBase::GetNumPlayers

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 147 · prototype

```
int32 AGameModeBase::GetNumPlayers()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328015)

Комментарий исходника

```
Returns number of active human players, excluding spectators
```

<a id="sym-1301675"></a>

## AGameModeBase::GetNumSpectators

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 151 · prototype

```
int32 AGameModeBase::GetNumSpectators()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328016)

Комментарий исходника

```
Returns number of human players currently spectating
```

<a id="sym-1301676"></a>

## AGameModeBase::StartPlay

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 159 · prototype

```
void AGameModeBase::StartPlay()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328017)

Комментарий исходника

```
Transitions to calls BeginPlay on actors.
```

<a id="sym-1301677"></a>

## AGameModeBase::HasMatchStarted

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 163 · prototype

```
bool AGameModeBase::HasMatchStarted() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328018)

Комментарий исходника

```
Returns true if the match start callbacks have been called
```

<a id="sym-1301678"></a>

## AGameModeBase::HasMatchEnded

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 167 · prototype

```
bool AGameModeBase::HasMatchEnded() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328019)

Комментарий исходника

```
Returns true if the match can be considered ended
```

<a id="sym-1301679"></a>

## AGameModeBase::SetPause

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 176 · prototype

```
bool AGameModeBase::SetPause(APlayerController * PC,FCanUnpause CanUnpauseDelegate=FCanUnpause ())
```

[Разбор связанной реализации](symbols-1329.md#sym-1328020)

Комментарий исходника

```
Adds the delegate to the list if the player Controller has the right to pause
the game. The delegate is called to see if it is ok to unpause the game, e.g.
the reason the game was paused has been cleared.
@param PC the player Controller to check for admin privs
@param CanUnpauseDelegate the delegate to query when checking for unpause
```

<a id="sym-1301680"></a>

## AGameModeBase::ClearPause

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 184 · prototype

```
bool AGameModeBase::ClearPause()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328021)

Комментарий исходника

```
Checks the list of delegates to determine if the pausing can be cleared. If
the delegate says it's ok to unpause, that delegate is removed from the list
and the rest are checked. The game is considered unpaused when the list is
empty.
```

<a id="sym-1301681"></a>

## AGameModeBase::ForceClearUnpauseDelegates

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 193 · prototype

```
void AGameModeBase::ForceClearUnpauseDelegates(AActor * PauseActor)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328022)

Комментарий исходника

```
Forcibly removes an object's CanUnpause delegates from the list of pausers.  If any of the object's CanUnpause delegate
handlers were in the list, triggers a call to ClearPause().

Called when the player controller is being destroyed to prevent the game from being stuck in a paused state when a PC that
paused the game is destroyed before the game is unpaused.
```

<a id="sym-1301682"></a>

## AGameModeBase::AllowPausing

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 196 · prototype

```
bool AGameModeBase::AllowPausing(APlayerController * PC=nullptr)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328023)

Комментарий исходника

```
Returns true if the player is allowed to pause the game
```

<a id="sym-1301683"></a>

## AGameModeBase::IsPaused

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 199 · prototype

```
bool AGameModeBase::IsPaused() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328024)

Комментарий исходника

```
Returns true if the game is paused
```

<a id="sym-1301684"></a>

## AGameModeBase::ShouldReset

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 209 · prototype

```
bool AGameModeBase::ShouldReset(AActor * ActorToReset)
```

Явное объявление · строки 209–209

```
209 Событие AGameModeBase::ShouldReset допускает переопределение в Blueprint. Нативная точка реализации — ShouldReset_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328026)

<a id="sym-1301685"></a>

## AGameModeBase::ResetLevel

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 216 · prototype

```
void AGameModeBase::ResetLevel()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328027)

Комментарий исходника

```
Overridable function called when resetting level. This is used to reset the game state while staying in the same map
Default implementation calls Reset() on all actors except GameMode and Controllers
```

<a id="sym-1301686"></a>

## AGameModeBase::ReturnToMainMenuHost

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 220 · prototype

```
void AGameModeBase::ReturnToMainMenuHost()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328028)

Комментарий исходника

```
Return to main menu, and disconnect any players
```

<a id="sym-1301687"></a>

## AGameModeBase::CanServerTravel

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 223 · prototype

```
bool AGameModeBase::CanServerTravel(const FString & URL,bool bAbsolute)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328030)

Комментарий исходника

```
Returns true if allowed to server travel
```

<a id="sym-1301688"></a>

## AGameModeBase::ProcessServerTravel

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 226 · prototype

```
void AGameModeBase::ProcessServerTravel(const FString & URL,bool bAbsolute=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328031)

Комментарий исходника

```
Handles request for server to travel to a new URL, with all players
```

<a id="sym-1301689"></a>

## AGameModeBase::GetSeamlessTravelActorList

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 239 · prototype

```
void AGameModeBase::GetSeamlessTravelActorList(bool bToTransition,TArray<AActor * > & ActorList)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328032)

Комментарий исходника

```
called on server during seamless level transitions to get the list of Actors that should be moved into the new level
PlayerControllers, Role < ROLE_Authority Actors, and any non-Actors that are inside an Actor that is in the list
(i.e. Object.Outer == Actor in the list)
are all automatically moved regardless of whether they're included here
only dynamic actors in the PersistentLevel may be moved (this includes all actors spawned during gameplay)
this is called for both parts of the transition because actors might change while in the middle (e.g. players might join or leave the game)
@see also PlayerController::GetSeamlessTravelActorList() (the function that's called on clients)
@param bToTransition true if we are going from old level to transition map, false if we are going from transition map to new level
@param ActorList (out) list of actors to maintain
```

<a id="sym-1301690"></a>

## AGameModeBase::SwapPlayerControllers

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 248 · prototype

```
void AGameModeBase::SwapPlayerControllers(APlayerController * OldPC,APlayerController * NewPC)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328033)

Комментарий исходника

```
Used to swap a viewport/connection's PlayerControllers when seamless traveling and the new GameMode's
controller class is different than the previous
includes network handling
@param OldPC - the old PC that should be discarded
@param NewPC - the new PC that should be used for the player
```

<a id="sym-1301691"></a>

## AGameModeBase::GetPlayerControllerClassToSpawnForSeamlessTravel

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 255 · prototype

```
TSubclassOf<APlayerController> AGameModeBase::GetPlayerControllerClassToSpawnForSeamlessTravel(APlayerController * PreviousPlayerController)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328034)

Комментарий исходника

```
Gets the class that should be used for spawning a player controller during seamless travel
@param PreviousPlayerController The player controller from the prior level
@return The class that should be used for spawning the player controller
```

<a id="sym-1301692"></a>

## AGameModeBase::HandleSeamlessTravelPlayer

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 262 · prototype

```
void AGameModeBase::HandleSeamlessTravelPlayer(AController * & C)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328035)

Комментарий исходника

```
Handles reinitializing players that remained through a seamless level transition
called from C++ for players that finished loading after the server
@param C the Controller to handle
```

<a id="sym-1301693"></a>

## AGameModeBase::PostSeamlessTravel

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 268 · prototype

```
void AGameModeBase::PostSeamlessTravel()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328036)

Комментарий исходника

```
Called after a seamless level transition has been completed on the *new* GameMode.
Used to reinitialize players already in the game as they won't have *Login() called on them
```

<a id="sym-1301694"></a>

## AGameModeBase::StartToLeaveMap

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 271 · prototype

```
void AGameModeBase::StartToLeaveMap()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328037)

Комментарий исходника

```
Start the transition out of the current map. Called at start of seamless travel, or right before map change for hard travel.
```

<a id="sym-1301695"></a>

## AGameModeBase::GameWelcomePlayer

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 282 · prototype

```
void AGameModeBase::GameWelcomePlayer(UNetConnection * Connection,FString & RedirectURL)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328038)

Комментарий исходника

```
Allows game to send network messages to provide more information to the client joining the game via NMT_GameSpecific
(for example required DLC)
the out string RedirectURL is built in and send automatically if only a simple URL is needed
```

<a id="sym-1301696"></a>

## AGameModeBase::PreLogin

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 293 · prototype

```
void AGameModeBase::PreLogin(const FString & Options,const FString & Address,const FUniqueNetIdRepl & UniqueId,FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328039)

Комментарий исходника

```
Accept or reject a player attempting to join the server.  Fails login if you set the ErrorMessage to a non-empty string.
PreLogin is called before Login.  Significant game time may pass before Login is called

@param	Options					The URL options (e.g. name/spectator) the player has passed
@param	Address					The network address of the player
@param	UniqueId				The unique id the player has passed to the server
@param	ErrorMessage			When set to a non-empty value, the player will be rejected using the error message set
```

<a id="sym-1301697"></a>

## AGameModeBase::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 295 · prototype

```
AGameModeBase::DECLARE_DELEGATE_OneParam(FOnPreLoginCompleteDelegate,const FString &)
```

Явное объявление · строки 295–295

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPreLoginCompleteDelegate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1301698"></a>

## AGameModeBase::PreLoginAsync

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 303 · prototype

```
void AGameModeBase::PreLoginAsync(const FString & Options,const FString & Address,const FUniqueNetIdRepl & UniqueId,const FOnPreLoginCompleteDelegate & OnComplete)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328040)

Комментарий исходника

```
Async version of PreLogin that MUST call OnComplete when done, otherwise incoming client connections will hang or timeout.
This allows servers to make requests to other services for verification of login credentials without blocking the game thread.
By default, this calls PreLogin() and OnComplete immediately to not break backwards compatibility. When overriding this, be sure
checks in PreLogin are also run, and that the GameModePreLoginEvent is broadcast.
```

<a id="sym-1301699"></a>

## AGameModeBase::Login

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 323 · prototype

```
APlayerController * AGameModeBase::Login(UPlayer * NewPlayer,ENetRole InRemoteRole,const FString & Portal,const FString & Options,const FUniqueNetIdRepl & UniqueId,FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328041)

Комментарий исходника

```
Called to login new players by creating a player controller, overridable by the game

Sets up basic properties of the player (name, unique id, registers with backend, etc) and should not be used to do
more complicated game logic.  The player controller is not fully initialized within this function as far as networking is concerned.
Save "game logic" for PostLogin which is called shortly afterward.

@param NewPlayer pointer to the UPlayer object that represents this player (either local or remote)
@param RemoteRole the remote role this controller has
@param Portal desired portal location specified by the client
@param Options game options passed in by the client at login
@param UniqueId platform specific unique identifier for the logging in player
@param ErrorMessage [out] error message, if any, why this login will be failing

If login is successful, returns a new PlayerController to associate with this player. Login fails if ErrorMessage string is set.

@return a new player controller for the logged in player, NULL if login failed for any reason
```

<a id="sym-1301700"></a>

## AGameModeBase::PostLogin

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 326 · prototype

```
void AGameModeBase::PostLogin(APlayerController * NewPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328052)

Комментарий исходника

```
Called after a successful login.  This is the first place it is safe to call replicated functions on the PlayerController.
```

<a id="sym-1301701"></a>

## AGameModeBase::DispatchPostLogin

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 330 · prototype

```
void AGameModeBase::DispatchPostLogin(AController * NewPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328053)

Комментарий исходника

```
Called as part of the PostLogin process.  This is the last step before we spawn a new player.
```

<a id="sym-1301702"></a>

## AGameModeBase::OnPostLogin

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 334 · prototype

```
void AGameModeBase::OnPostLogin(AController * NewPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328054)

Комментарий исходника

```
Called as part of the PostLogin process.  This is the last step before we spawn a new player.
```

<a id="sym-1301703"></a>

## AGameModeBase::K2_PostLogin

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 339 · prototype

```
void AGameModeBase::K2_PostLogin(APlayerController * NewPlayer)
```

Явное объявление · строки 339–339

```
339 Объявляет событие AGameModeBase::K2_PostLogin для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301704"></a>

## AGameModeBase::Logout

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 342 · prototype

```
void AGameModeBase::Logout(AController * Exiting)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328055)

Комментарий исходника

```
Called when a Controller with a PlayerState leaves the game or is destroyed
```

<a id="sym-1301705"></a>

## AGameModeBase::K2_OnLogout

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 346 · prototype

```
void AGameModeBase::K2_OnLogout(AController * ExitingController)
```

Явное объявление · строки 346–346

```
346 Объявляет событие AGameModeBase::K2_OnLogout для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301706"></a>

## AGameModeBase::SpawnPlayerController

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 357 · prototype

```
APlayerController * AGameModeBase::SpawnPlayerController(ENetRole InRemoteRole,const FString & Options)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328042)

Комментарий исходника

```
Spawns the appropriate PlayerController for the given options; split out from Login() for easier overriding.
Override this to conditionally spawn specialized PlayerControllers, for instance.

@param RemoteRole the role this controller will play remotely
@param Options the options string from the new player's URL

@return PlayerController for the player, NULL if there is any reason this player shouldn't exist or due to some error
```

<a id="sym-1301707"></a>

## AGameModeBase::HandleStartingNewPlayer

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 361 · prototype

```
void AGameModeBase::HandleStartingNewPlayer(APlayerController * NewPlayer)
```

Явное объявление · строки 361–361

```
361 Событие AGameModeBase::HandleStartingNewPlayer допускает переопределение в Blueprint. Нативная точка реализации — HandleStartingNewPlayer_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328056)

<a id="sym-1301708"></a>

## AGameModeBase::MustSpectate

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 365 · prototype

```
bool AGameModeBase::MustSpectate(APlayerController * NewPlayerController) const
```

Явное объявление · строки 365–365

```
365 Событие AGameModeBase::MustSpectate допускает переопределение в Blueprint. Нативная точка реализации — MustSpectate_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328057)

<a id="sym-1301709"></a>

## AGameModeBase::CanSpectate

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 369 · prototype

```
bool AGameModeBase::CanSpectate(APlayerController * Viewer,APlayerState * ViewTarget)
```

Явное объявление · строки 369–369

```
369 Событие AGameModeBase::CanSpectate допускает переопределение в Blueprint. Нативная точка реализации — CanSpectate_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328058)

<a id="sym-1301710"></a>

## AGameModeBase::ChangeName

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 382 · prototype

```
void AGameModeBase::ChangeName(AController * Controller,const FString & NewName,bool bNameChange)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328073)

Комментарий исходника

```
Sets the name for a controller 
@param Controller	The controller of the player to change the name of
@param NewName		The name to set the player to
@param bNameChange	Whether the name is changing or if this is the first time it has been set
```

<a id="sym-1301711"></a>

## AGameModeBase::K2_OnChangeName

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 391 · prototype

```
void AGameModeBase::K2_OnChangeName(AController * Other,const FString & NewName,bool bNameChange)
```

Явное объявление · строки 391–391

```
391 Объявляет событие AGameModeBase::K2_OnChangeName для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301712"></a>

## AGameModeBase::ChoosePlayerStart

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 405 · prototype

```
AActor * AGameModeBase::ChoosePlayerStart(AController * Player)
```

Явное объявление · строки 405–405

```
405 Событие AGameModeBase::ChoosePlayerStart допускает переопределение в Blueprint. Нативная точка реализации — ChoosePlayerStart_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328059)

<a id="sym-1301713"></a>

## AGameModeBase::FindPlayerStart

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 416 · prototype

```
AActor * AGameModeBase::FindPlayerStart(AController * Player,const FString & IncomingName=TEXT (""))
```

Явное объявление · строки 416–416

```
416 Событие AGameModeBase::FindPlayerStart допускает переопределение в Blueprint. Нативная точка реализации — FindPlayerStart_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328061)

<a id="sym-1301714"></a>

## AGameModeBase::K2_FindPlayerStart

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 427 · prototype

```
AActor * AGameModeBase::K2_FindPlayerStart(AController * Player,const FString & IncomingName=TEXT (""))
```

[Разбор связанной реализации](symbols-1329.md#sym-1328062)

Комментарий исходника

```
Return the specific player start actor that should be used for the next spawn
This will either use a previously saved startactor, or calls ChoosePlayerStart

@param Player The AController for whom we are choosing a Player Start
@param IncomingName Specifies the tag of a Player Start to use
@returns Actor chosen as player start (usually a PlayerStart)
```

<a id="sym-1301715"></a>

## AGameModeBase::PlayerCanRestart

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 431 · prototype

```
bool AGameModeBase::PlayerCanRestart(APlayerController * Player)
```

Явное объявление · строки 431–431

```
431 Событие AGameModeBase::PlayerCanRestart допускает переопределение в Blueprint. Нативная точка реализации — PlayerCanRestart_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328063)

<a id="sym-1301716"></a>

## AGameModeBase::RestartPlayer

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 435 · prototype

```
void AGameModeBase::RestartPlayer(AController * NewPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328066)

Комментарий исходника

```
Tries to spawn the player's pawn, at the location returned by FindPlayerStart
```

<a id="sym-1301717"></a>

## AGameModeBase::RestartPlayerAtPlayerStart

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 439 · prototype

```
void AGameModeBase::RestartPlayerAtPlayerStart(AController * NewPlayer,AActor * StartSpot)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328067)

Комментарий исходника

```
Tries to spawn the player's pawn at the specified actor's location
```

<a id="sym-1301718"></a>

## AGameModeBase::RestartPlayerAtTransform

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 443 · prototype

```
void AGameModeBase::RestartPlayerAtTransform(AController * NewPlayer,const FTransform & SpawnTransform)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328068)

Комментарий исходника

```
Tries to spawn the player's pawn at a specific location
```

<a id="sym-1301719"></a>

## AGameModeBase::SpawnDefaultPawnFor

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 452 · prototype

```
APawn * AGameModeBase::SpawnDefaultPawnFor(AController * NewPlayer,AActor * StartSpot)
```

Явное объявление · строки 452–452

```
452 Событие AGameModeBase::SpawnDefaultPawnFor допускает переопределение в Blueprint. Нативная точка реализации — SpawnDefaultPawnFor_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328064)

<a id="sym-1301720"></a>

## AGameModeBase::SpawnDefaultPawnAtTransform

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 461 · prototype

```
APawn * AGameModeBase::SpawnDefaultPawnAtTransform(AController * NewPlayer,const FTransform & SpawnTransform)
```

Явное объявление · строки 461–461

```
461 Событие AGameModeBase::SpawnDefaultPawnAtTransform допускает переопределение в Blueprint. Нативная точка реализации — SpawnDefaultPawnAtTransform_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328065)

<a id="sym-1301721"></a>

## AGameModeBase::InitStartSpot

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 465 · prototype

```
void AGameModeBase::InitStartSpot(AActor * StartSpot,AController * NewPlayer)
```

Явное объявление · строки 465–465

```
465 Событие AGameModeBase::InitStartSpot допускает переопределение в Blueprint. Нативная точка реализации — InitStartSpot_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328071)

<a id="sym-1301722"></a>

## AGameModeBase::K2_OnRestartPlayer

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 469 · prototype

```
void AGameModeBase::K2_OnRestartPlayer(AController * NewPlayer)
```

Явное объявление · строки 469–469

```
469 Объявляет событие AGameModeBase::K2_OnRestartPlayer для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301723"></a>

## AGameModeBase::SetPlayerDefaults

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 472 · prototype

```
void AGameModeBase::SetPlayerDefaults(APawn * PlayerPawn)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328072)

Комментарий исходника

```
Initializes player pawn back to starting values, called from RestartPlayer
```

<a id="sym-1301724"></a>

## AGameModeBase::AllowCheats

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 479 · prototype

```
bool AGameModeBase::AllowCheats(APlayerController * P)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328074)

Комментарий исходника

```
Return true if player should be allowed to use cheats by default
```

<a id="sym-1301725"></a>

## AGameModeBase::IsHandlingReplays

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 482 · prototype

```
bool AGameModeBase::IsHandlingReplays()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328075)

Комментарий исходника

```
Returns true if replays will start/stop during gameplay starting/stopping
```

<a id="sym-1301726"></a>

## AGameModeBase::SpawnPlayerFromSimulate

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 485 · prototype

```
bool AGameModeBase::SpawnPlayerFromSimulate(const FVector & NewLocation,const FRotator & NewRotation)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328076)

Комментарий исходника

```
Used in the editor to spawn a PIE player after the game has already started
```

<a id="sym-1301727"></a>

## AGameModeBase::PreInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 488 · prototype

```
void AGameModeBase::PreInitializeComponents()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328012)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1301728"></a>

## AGameModeBase::Reset

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 489 · prototype

```
void AGameModeBase::Reset()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328025)

<a id="sym-1301729"></a>

## AGameModeBase::UpdatePlayerStartSpot

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 499 · prototype

```
bool AGameModeBase::UpdatePlayerStartSpot(AController * Player,const FString & Portal,FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328046)

Комментарий исходника

```
Attempts to initialize the 'StartSpot' of the Player.
	@param	Player				The controller for the player.
@param	OutErrorMessage		Any error messages.
@return	bool	true if we updated the start spot, otherwise false.
```

<a id="sym-1301730"></a>

## AGameModeBase::ShouldStartInCinematicMode

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 510 · prototype

```
bool AGameModeBase::ShouldStartInCinematicMode(APlayerController * Player,bool & OutHidePlayer,bool & OutHideHud,bool & OutDisableMovement,bool & OutDisableTurning)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328047)

Комментарий исходника

```
Check to see if we should start in cinematic mode 
	@param	OutHidePlayer		Whether to hide the player
@param	OutHideHud			Whether to hide the HUD		
@param	OutDisableMovement	Whether to disable movement
	@param	OutDisableTurning	Whether to disable turning
@return	bool			true if we should turn on cinematic mode, 
						false if if we should not.
```

<a id="sym-1301731"></a>

## AGameModeBase::UpdateGameplayMuteList

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 520 · prototype

```
void AGameModeBase::UpdateGameplayMuteList(APlayerController * aPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328049)

Комментарий исходника

```
Used to notify the game type that it is ok to update a player's gameplay
specific muting information now. The playercontroller needs to notify
the server when it is possible to do so or the unique net id will be
incorrect and the muting not work.

@param aPlayer the playercontroller that is ready for updates
```

<a id="sym-1301732"></a>

## AGameModeBase::InitNewPlayer

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 530 · prototype

```
FString AGameModeBase::InitNewPlayer(APlayerController * NewPlayerController,const FUniqueNetIdRepl & UniqueId,const FString & Options,const FString & Portal=TEXT (""))
```

[Разбор связанной реализации](symbols-1329.md#sym-1328044)

Комментарий исходника

```
Customize incoming player based on URL options

@param NewPlayerController player logging in
@param UniqueId unique id for this player
@param Options URL options that came at login
```

<a id="sym-1301733"></a>

## AGameModeBase::InitializeHUDForPlayer

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 534 · prototype

```
void AGameModeBase::InitializeHUDForPlayer(APlayerController * NewPlayer)
```

Явное объявление · строки 534–534

```
534 Событие AGameModeBase::InitializeHUDForPlayer допускает переопределение в Blueprint. Нативная точка реализации — InitializeHUDForPlayer_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1329.md#sym-1328048)

<a id="sym-1301734"></a>

## AGameModeBase::GenericPlayerInitialization

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 540 · prototype

```
void AGameModeBase::GenericPlayerInitialization(AController * C)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328051)

Комментарий исходника

```
Handles all player initialization that is shared between the travel methods
(i.e. called from both PostLogin() and HandleSeamlessTravelPlayer())
```

<a id="sym-1301735"></a>

## AGameModeBase::ReplicateStreamingStatus

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 543 · prototype

```
void AGameModeBase::ReplicateStreamingStatus(APlayerController * PC)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328050)

Комментарий исходника

```
Replicates the current level streaming status to the given PlayerController
```

<a id="sym-1301736"></a>

## AGameModeBase::ShouldSpawnAtStartSpot

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 546 · prototype

```
bool AGameModeBase::ShouldSpawnAtStartSpot(AController * Player)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328060)

Комментарий исходника

```
Return true if FindPlayerStart should use the StartSpot stored on Player instead of calling ChoosePlayerStart
```

<a id="sym-1301737"></a>

## AGameModeBase::FinishRestartPlayer

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 549 · prototype

```
void AGameModeBase::FinishRestartPlayer(AController * NewPlayer,const FRotator & StartRotation)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328070)

Комментарий исходника

```
Handles second half of RestartPlayer
```

<a id="sym-1301738"></a>

## AGameModeBase::FailedToRestartPlayer

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 555 · prototype

```
void AGameModeBase::FailedToRestartPlayer(AController * NewPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328069)

Комментарий исходника

```
Called in the event that we fail to spawn a controller's pawn, which maybe it didn't have one or maybe it tried
to spawn and was destroyed due to collision.
```

<a id="sym-1301739"></a>

## AGameModeBase::ProcessClientTravel

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 564 · prototype

```
APlayerController * AGameModeBase::ProcessClientTravel(FString & URL,bool bSeamless,bool bAbsolute)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328029)

Комментарий исходника

```
Notifies all clients to travel to the specified URL.

@param	URL				a string containing the mapname (or IP address) to travel to, along with option key/value pairs
@param	bSeamless		indicates whether the travel should use seamless travel or not.
@param	bAbsolute		indicates which type of travel the server will perform (i.e. TRAVEL_Relative or TRAVEL_Absolute)
```

<a id="sym-1301740"></a>

## AGameModeBase::InitSeamlessTravelPlayer

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 567 · prototype

```
void AGameModeBase::InitSeamlessTravelPlayer(AController * NewController)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328045)

Комментарий исходника

```
Handles initializing a seamless travel player, handles logic similar to InitNewPlayer
```

<a id="sym-1301741"></a>

## AGameModeBase::K2_OnSwapPlayerControllers

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 571 · prototype

```
void AGameModeBase::K2_OnSwapPlayerControllers(APlayerController * OldPC,APlayerController * NewPC)
```

Явное объявление · строки 571–571

```
571 Объявляет событие AGameModeBase::K2_OnSwapPlayerControllers для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301742"></a>

## AGameModeBase::SpawnPlayerControllerCommon

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 574 · prototype

```
APlayerController * AGameModeBase::SpawnPlayerControllerCommon(ENetRole InRemoteRole,FVector const & SpawnLocation,FRotator const & SpawnRotation,TSubclassOf<APlayerController> InPlayerControllerClass)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328043)

Комментарий исходника

```
Does the work of spawning a player controller of the given class at the given transform.
```

<a id="sym-1301743"></a>

## AGameModeBase::HIDE_ACTOR_TRANSFORM_FUNCTIONS

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 603 · prototype

```
AGameModeBase::HIDE_ACTOR_TRANSFORM_FUNCTIONS()
```

[Одноимённые определения макроса](macros.md#macro-622)

Комментарий исходника

```
Hidden functions that don't make sense to use on this class.
```

<a id="sym-1301744"></a>

## FGameModeEvents::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 619 · prototype

```
FGameModeEvents::DECLARE_EVENT_OneParam(AGameModeBase,FGameModeInitializedEvent,AGameModeBase *)
```

Явное объявление · строки 619–619

```
Объявляет событие. Аргументы объявления — (AGameModeBase,FGameModeInitializedEvent,AGameModeBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1301745"></a>

## FGameModeEvents::DECLARE_EVENT_ThreeParams

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 628 · prototype

```
FGameModeEvents::DECLARE_EVENT_ThreeParams(AGameModeBase,FGameModePreLoginEvent,AGameModeBase *,const FUniqueNetIdRepl &,FString &)
```

Явное объявление · строки 628–628

```
Объявляет событие. Аргументы объявления — (AGameModeBase,FGameModePreLoginEvent,AGameModeBase *,const FUniqueNetIdRepl &,FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1301746"></a>

## FGameModeEvents::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 635 · prototype

```
FGameModeEvents::DECLARE_EVENT_TwoParams(AGameModeBase,FGameModePostLoginEvent,AGameModeBase *,APlayerController *)
```

Явное объявление · строки 635–635

```
Объявляет событие. Аргументы объявления — (AGameModeBase,FGameModePostLoginEvent,AGameModeBase *,APlayerController *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1301747"></a>

## FGameModeEvents::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 642 · prototype

```
FGameModeEvents::DECLARE_EVENT_TwoParams(AGameModeBase,FGameModeLogoutEvent,AGameModeBase *,AController *)
```

Явное объявление · строки 642–642

```
Объявляет событие. Аргументы объявления — (AGameModeBase,FGameModeLogoutEvent,AGameModeBase *,AController *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1301748"></a>

## FGameModeEvents::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 649 · prototype

```
FGameModeEvents::DECLARE_EVENT_OneParam(AGameModeBase,FGameModeMatchStateSetEvent,FName)
```

Явное объявление · строки 649–649

```
Объявляет событие. Аргументы объявления — (AGameModeBase,FGameModeMatchStateSetEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1301749"></a>

## FGameModeEvents::OnGameModeInitializedEvent

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 653 · function

```
FGameModeInitializedEvent & FGameModeEvents::OnGameModeInitializedEvent()
```

Границы Ctags · строки 653–653

```
653 Возвращает GameModeInitializedEvent
```

<a id="sym-1301750"></a>

## FGameModeEvents::OnGameModePreLoginEvent

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 654 · function

```
FGameModePreLoginEvent & FGameModeEvents::OnGameModePreLoginEvent()
```

Границы Ctags · строки 654–654

```
654 Возвращает GameModePreLoginEvent
```

<a id="sym-1301751"></a>

## FGameModeEvents::OnGameModePostLoginEvent

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 655 · function

```
FGameModePostLoginEvent & FGameModeEvents::OnGameModePostLoginEvent()
```

Границы Ctags · строки 655–655

```
655 Возвращает GameModePostLoginEvent
```

<a id="sym-1301752"></a>

## FGameModeEvents::OnGameModeLogoutEvent

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 656 · function

```
FGameModeLogoutEvent & FGameModeEvents::OnGameModeLogoutEvent()
```

Границы Ctags · строки 656–656

```
656 Возвращает GameModeLogoutEvent
```

<a id="sym-1301753"></a>

## FGameModeEvents::OnGameModeMatchStateSetEvent

Source/Runtime/Engine/Classes/GameFramework/GameModeBase.h, строка 657 · function

```
FGameModeMatchStateSetEvent & FGameModeEvents::OnGameModeMatchStateSetEvent()
```

Границы Ctags · строки 657–657

```
657 Возвращает GameModeMatchStateSetEvent
```

<a id="sym-1301754"></a>

## AGameNetworkManager::UpdateNetSpeeds

Source/Runtime/Engine/Classes/GameFramework/GameNetworkManager.h, строка 248 · prototype

```
void AGameNetworkManager::UpdateNetSpeeds(bool bIsLanMatch)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328083)

Комментарий исходника

```
Update network speeds for listen servers based on number of connected players.
```

<a id="sym-1301755"></a>

## AGameNetworkManager::UpdateNetSpeedsTimer

Source/Runtime/Engine/Classes/GameFramework/GameNetworkManager.h, строка 251 · prototype

```
void AGameNetworkManager::UpdateNetSpeedsTimer()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328081)

Комментарий исходника

```
Timer which calls UpdateNetSpeeds() once a second.
```

<a id="sym-1301756"></a>

## AGameNetworkManager::IsInLowBandwidthMode

Source/Runtime/Engine/Classes/GameFramework/GameNetworkManager.h, строка 254 · prototype

```
bool AGameNetworkManager::IsInLowBandwidthMode()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328082)

Комментарий исходника

```
Returns true if we should be in low bandwidth mode
```

<a id="sym-1301757"></a>

## AGameNetworkManager::WithinUpdateDelayBounds

Source/Runtime/Engine/Classes/GameFramework/GameNetworkManager.h, строка 260 · prototype

```
bool AGameNetworkManager::WithinUpdateDelayBounds(class APlayerController * PC,float LastUpdateTime) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328086)

Комментарий исходника

```
@return true if last player client to server update was sufficiently recent.  Used to limit frequency of corrections if connection speed is limited.
```

<a id="sym-1301758"></a>

## AGameNetworkManager::ExceedsAllowablePositionError

Source/Runtime/Engine/Classes/GameFramework/GameNetworkManager.h, строка 263 · prototype

```
bool AGameNetworkManager::ExceedsAllowablePositionError(FVector LocDiff) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328087)

Комментарий исходника

```
@return true if position error exceeds max allowable amount
```

<a id="sym-1301759"></a>

## AGameNetworkManager::NetworkVelocityNearZero

Source/Runtime/Engine/Classes/GameFramework/GameNetworkManager.h, строка 266 · prototype

```
bool AGameNetworkManager::NetworkVelocityNearZero(FVector InVelocity) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328088)

Комментарий исходника

```
@return true if velocity vector passed in is considered near zero for networking purposes
```

<a id="sym-1301760"></a>

## AGameNetworkManager::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/GameNetworkManager.h, строка 267 · prototype

```
void AGameNetworkManager::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328080)

<a id="sym-1301761"></a>

## AGameNetworkManager::CalculatedNetSpeed

Source/Runtime/Engine/Classes/GameFramework/GameNetworkManager.h, строка 270 · prototype

```
int32 AGameNetworkManager::CalculatedNetSpeed()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328084)

Комментарий исходника

```
@RETURN new per/client bandwidth given number of players in the game
```

<a id="sym-1301762"></a>

## AGameNetworkManager::EnableStandbyCheatDetection

Source/Runtime/Engine/Classes/GameFramework/GameNetworkManager.h, строка 278 · prototype

```
void AGameNetworkManager::EnableStandbyCheatDetection(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328079)

Комментарий исходника

```
Turns standby detection on/off
@param bIsEnabled true to turn it on, false to disable it
```

<a id="sym-1301763"></a>

## AGameNetworkManager::StandbyCheatDetected

Source/Runtime/Engine/Classes/GameFramework/GameNetworkManager.h, строка 284 · prototype

```
void AGameNetworkManager::StandbyCheatDetected(EStandbyType StandbyType)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328085)

Комментарий исходника

```
Notifies the game code that a standby cheat was detected
@param StandbyType the type of cheat detected
```

<a id="sym-1301764"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameSession,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1301765"></a>

## AGameSession::InitOptions

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 56 · prototype

```
void AGameSession::InitOptions(const FString & Options)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328100)

Комментарий исходника

```
Initialize options based on passed in options string
```

<a id="sym-1301766"></a>

## AGameSession::GetNextPlayerID

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 59 · prototype

```
int32 AGameSession::GetNextPlayerID()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328107)

Комментарий исходника

```
@return A new unique player ID
```

<a id="sym-1301767"></a>

## AGameSession::ProcessAutoLogin

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 68 · prototype

```
bool AGameSession::ProcessAutoLogin()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328101)

Комментарий исходника

```
Allow an online service to process a login if specified on the commandline with -auth_login/-auth_password
@return true if login is in progress, false otherwise
```

<a id="sym-1301768"></a>

## AGameSession::OnAutoLoginComplete

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 71 · prototype

```
void AGameSession::OnAutoLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & Error)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328102)

Комментарий исходника

```
Delegate triggered on auto login completion
```

<a id="sym-1301769"></a>

## AGameSession::ApproveLogin

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 78 · prototype

```
FString AGameSession::ApproveLogin(const FString & Options)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328105)

Комментарий исходника

```
Called from GameMode.PreLogin() and Login().
@param	Options	The URL options (e.g. name/spectator) the player has passed
@return	Non-empty Error String if player not approved
```

<a id="sym-1301770"></a>

## AGameSession::RegisterPlayer

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 86 · prototype

```
void AGameSession::RegisterPlayer(APlayerController * NewPlayer,const FUniqueNetIdRepl & UniqueId,bool bWasFromInvite)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328108)

Комментарий исходника

```
Register a player with the online service session
@param NewPlayer player to register
@param UniqueId uniqueId they sent over on Login
@param bWasFromInvite was this from an invite
```

<a id="sym-1301771"></a>

## AGameSession::PostLogin

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 93 · prototype

```
void AGameSession::PostLogin(APlayerController * NewPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328106)

Комментарий исходника

```
Called by GameMode::PostLogin to give session code chance to do work after PostLogin

@param NewPlayer player logging in
```

<a id="sym-1301772"></a>

## AGameSession::AtCapacity

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 96 · prototype

```
bool AGameSession::AtCapacity(bool bSpectator)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328112)

Комментарий исходника

```
@return true if there is no room on the server for an additional player
```

<a id="sym-1301773"></a>

## AGameSession::NotifyLogout

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 106 · prototype

```
void AGameSession::NotifyLogout(const APlayerController * PC)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328114)

Комментарий исходника

```
Called when a PlayerController logs out of game.

@param PC player controller currently logging out
```

<a id="sym-1301774"></a>

## AGameSession::NotifyLogout

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 114 · prototype

```
void AGameSession::NotifyLogout(FName InSessionName,const FUniqueNetIdRepl & UniqueId)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328113)

Комментарий исходника

```
Called when a player logs out of game.

@param SessionName session related to the log out
@param UniqueId unique id of the player logging out
```

<a id="sym-1301775"></a>

## AGameSession::UnregisterPlayer

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 122 · prototype

```
void AGameSession::UnregisterPlayer(FName InSessionName,const FUniqueNetIdRepl & UniqueId)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328109)

Комментарий исходника

```
Unregister a player from the online service session

@param SessionName name of session to unregister from
@param UniqueId id of the player to unregister
```

<a id="sym-1301776"></a>

## AGameSession::UnregisterPlayers

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 124 · prototype

```
void AGameSession::UnregisterPlayers(FName InSessionName,const TArray<FUniqueNetIdRepl> & Players)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328110)

<a id="sym-1301777"></a>

## AGameSession::UnregisterPlayer

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 131 · prototype

```
void AGameSession::UnregisterPlayer(const APlayerController * ExitingPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328111)

Комментарий исходника

```
Unregister a player from the online service session

@param ExitingPlayer the player to unregister
```

<a id="sym-1301778"></a>

## AGameSession::AddAdmin

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 138 · prototype

```
void AGameSession::AddAdmin(APlayerController * AdminPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328115)

Комментарий исходника

```
Add a player to the admin list of this session

@param AdminPlayer player to add to the list
```

<a id="sym-1301779"></a>

## AGameSession::RemoveAdmin

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 145 · prototype

```
void AGameSession::RemoveAdmin(APlayerController * AdminPlayer)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328116)

Комментарий исходника

```
Remove a player from the admin list of this session

@param AdminPlayer player to remove from the list
```

<a id="sym-1301780"></a>

## AGameSession::KickPlayer

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 155 · prototype

```
bool AGameSession::KickPlayer(APlayerController * KickedPlayer,const FText & KickReason)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328117)

Комментарий исходника

```
Forcibly remove player from the server

@param KickedPlayer player to kick
@param KickReason text reason to display to player

@return true if player was able to be kicked, false otherwise
```

<a id="sym-1301781"></a>

## AGameSession::BanPlayer

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 165 · prototype

```
bool AGameSession::BanPlayer(APlayerController * BannedPlayer,const FText & BanReason)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328118)

Комментарий исходника

```
Forcibly remove player from the server and ban them permanently

@param BannedPlayer player to ban
@param KickReason text reason to display to player

@return true if player was able to be banned, false otherwise
```

<a id="sym-1301782"></a>

## AGameSession::ReturnToMainMenuHost

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 168 · prototype

```
void AGameSession::ReturnToMainMenuHost()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328119)

Комментарий исходника

```
Gracefully tell all clients then local players to return to lobby
```

<a id="sym-1301783"></a>

## AGameSession::PostSeamlessTravel

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 174 · prototype

```
void AGameSession::PostSeamlessTravel()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328120)

Комментарий исходника

```
called after a seamless level transition has been completed on the *new* GameMode
used to reinitialize players already in the game as they won't have *Login() called on them
```

<a id="sym-1301784"></a>

## AGameSession::Restart

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 180 · function

```
void AGameSession::Restart()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1301785"></a>

## AGameSession::RegisterServer

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 183 · prototype

```
void AGameSession::RegisterServer()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328103)

Комментарий исходника

```
Allow a dedicated server a chance to register itself with an online service
```

<a id="sym-1301786"></a>

## AGameSession::RegisterServerFailed

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 186 · prototype

```
void AGameSession::RegisterServerFailed()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328104)

Комментарий исходника

```
Callback when autologin was expected but failed
```

<a id="sym-1301787"></a>

## AGameSession::GetSessionJoinability

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 196 · prototype

```
bool AGameSession::GetSessionJoinability(FName InSessionName,FJoinabilitySettings & OutSettings)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328123)

Комментарий исходника

```
Get the current joinability settings for a given session

@param session to query
@param OutSettings [out] struct that will be filled in with current settings

@return true if session exists and data is valid, false otherwise
```

<a id="sym-1301788"></a>

## AGameSession::UpdateSessionJoinability

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 207 · prototype

```
void AGameSession::UpdateSessionJoinability(FName InSessionName,bool bPublicSearchable,bool bAllowInvites,bool bJoinViaPresence,bool bJoinViaPresenceFriendsOnly)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328124)

Комментарий исходника

```
Update session join parameters

@param SessionName name of session to update
@param bPublicSearchable can the game be found via matchmaking
@param bAllowInvites can you invite friends
@param bJoinViaPresence anyone who can see you can join the game
@param bJoinViaPresenceFriendsOnly can only friends actively join your game
```

<a id="sym-1301789"></a>

## AGameSession::RequiresPushToTalk

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 213 · function

```
bool AGameSession::RequiresPushToTalk() const
```

AST · строки 213–213

```
213 Возвращает bRequiresPushToTalk
```

<a id="sym-1301790"></a>

## AGameSession::DumpSessionState

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 216 · prototype

```
void AGameSession::DumpSessionState()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328121)

Комментарий исходника

```
Dump session info to log for debugging.
```

<a id="sym-1301791"></a>

## AGameSession::HandleStartMatchRequest

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 222 · prototype

```
bool AGameSession::HandleStartMatchRequest()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328099)

Комментарий исходника

```
@RETURNS true if GameSession handled the request, in case it wants to stall for some reason. Otherwise, game mode will start immediately
```

<a id="sym-1301792"></a>

## AGameSession::HandleMatchIsWaitingToStart

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 225 · prototype

```
void AGameSession::HandleMatchIsWaitingToStart()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328093)

Комментарий исходника

```
Handle when the match enters waiting to start
```

<a id="sym-1301793"></a>

## AGameSession::HandleMatchHasStarted

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 228 · prototype

```
void AGameSession::HandleMatchHasStarted()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328094)

Комментарий исходника

```
Handle when the match has started
```

<a id="sym-1301794"></a>

## AGameSession::HandleMatchHasEnded

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 231 · prototype

```
void AGameSession::HandleMatchHasEnded()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328096)

Комментарий исходника

```
Handle when the match has completed
```

<a id="sym-1301795"></a>

## AGameSession::CanRestartGame

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 234 · prototype

```
bool AGameSession::CanRestartGame()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328122)

Комментарий исходника

```
Called from GameMode.RestartGame().
```

<a id="sym-1301796"></a>

## AGameSession::HIDE_ACTOR_TRANSFORM_FUNCTIONS

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 238 · prototype

```
AGameSession::HIDE_ACTOR_TRANSFORM_FUNCTIONS()
```

[Одноимённые определения макроса](macros.md#macro-622)

Комментарий исходника

```
Hidden functions that don't make sense to use on this class.
```

<a id="sym-1301797"></a>

## AGameSession::OnStartSessionComplete

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 247 · prototype

```
void AGameSession::OnStartSessionComplete(FName InSessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328095)

Комментарий исходника

```
Delegate called when StartSession has completed

@param InSessionName name of session involved
@param bWasSuccessful true if the call was successful, false otherwise
```

<a id="sym-1301798"></a>

## AGameSession::OnEndSessionComplete

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 255 · prototype

```
void AGameSession::OnEndSessionComplete(FName InSessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328097)

Комментарий исходника

```
Delegate called when EndSession has completed

@param InSessionName name of session involved
@param bWasSuccessful true if the call was successful, false otherwise
```

<a id="sym-1301799"></a>

## AGameSession::PostReloadConfig

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 260 · prototype

```
void AGameSession::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328098)

Комментарий исходника

```
PostReloadConfig override to reapply config property overrides.
```

<a id="sym-1301800"></a>

## GetPlayerControllerFromNetId

Source/Runtime/Engine/Classes/GameFramework/GameSession.h, строка 276 · prototype

```
APlayerController * GetPlayerControllerFromNetId(UWorld * World,const FUniqueNetIdRepl & PlayerNetId)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328091)

Комментарий исходника

```
Returns the player controller associated with this net id
@param PlayerNetId the id to search for
@return the player controller if found, otherwise NULL
```

<a id="sym-1301801"></a>

## AGameState::GetMatchState

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 23 · function

```
FName AGameState::GetMatchState() const
```

AST · строки 23–23

```
23 Возвращает MatchState
```

<a id="sym-1301802"></a>

## AGameState::IsMatchInProgress

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 26 · prototype

```
bool AGameState::IsMatchInProgress() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328135)

Комментарий исходника

```
Returns true if we're in progress
```

<a id="sym-1301803"></a>

## AGameState::SetMatchState

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 29 · prototype

```
void AGameState::SetMatchState(FName NewState)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328137)

Комментарий исходника

```
Updates the match state and calls the appropriate transition functions, only valid on server
```

<a id="sym-1301804"></a>

## AGameState::HandleMatchIsWaitingToStart

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 42 · prototype

```
void AGameState::HandleMatchIsWaitingToStart()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328129)

Комментарий исходника

```
Called when the state transitions to WaitingToStart
```

<a id="sym-1301805"></a>

## AGameState::HandleMatchHasStarted

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 45 · prototype

```
void AGameState::HandleMatchHasStarted()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328130)

Комментарий исходника

```
Called when the state transitions to InProgress
```

<a id="sym-1301806"></a>

## AGameState::HandleMatchHasEnded

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 48 · prototype

```
void AGameState::HandleMatchHasEnded()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328131)

Комментарий исходника

```
Called when the map transitions to WaitingPostMatch
```

<a id="sym-1301807"></a>

## AGameState::HandleLeavingMap

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 51 · prototype

```
void AGameState::HandleLeavingMap()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328132)

Комментарий исходника

```
Called when the match transitions to LeavingMap
```

<a id="sym-1301808"></a>

## AGameState::OnRep_MatchState

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 61 · prototype

```
void AGameState::OnRep_MatchState()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328138)

Комментарий исходника

```
Match state has changed
```

<a id="sym-1301809"></a>

## AGameState::OnRep_ElapsedTime

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 65 · prototype

```
void AGameState::OnRep_ElapsedTime()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328139)

Комментарий исходника

```
Gives clients the chance to do something when time gets updates
```

<a id="sym-1301810"></a>

## AGameState::DefaultTimer

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 68 · prototype

```
void AGameState::DefaultTimer()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328127)

Комментарий исходника

```
Called periodically, overridden by subclasses
```

<a id="sym-1301811"></a>

## AGameState::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 71 · prototype

```
void AGameState::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328128)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1301812"></a>

## AGameState::ReceivedGameModeClass

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 75 · prototype

```
void AGameState::ReceivedGameModeClass()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328126)

Комментарий исходника

```
~ Begin AGameStateBase Interface
```

<a id="sym-1301813"></a>

## AGameState::HasMatchStarted

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 76 · prototype

```
bool AGameState::HasMatchStarted() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328133)

<a id="sym-1301814"></a>

## AGameState::HasMatchEnded

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 78 · prototype

```
bool AGameState::HasMatchEnded() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328136)

Комментарий исходника

```
Returns true if match is WaitingPostMatch or later
```

<a id="sym-1301815"></a>

## AGameState::HandleBeginPlay

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 79 · prototype

```
void AGameState::HandleBeginPlay()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328134)

<a id="sym-1301816"></a>

## AGameState::GetPlayerStartTime

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 80 · prototype

```
float AGameState::GetPlayerStartTime(class AController * Controller) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328140)

<a id="sym-1301817"></a>

## AGameState::GetPlayerRespawnDelay

Source/Runtime/Engine/Classes/GameFramework/GameState.h, строка 81 · prototype

```
float AGameState::GetPlayerRespawnDelay(class AController * Controller) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328141)

<a id="sym-1301818"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameState,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1301819"></a>

## AGameStateBase::AsyncPackageLoaded

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 58 · function

```
void AGameStateBase::AsyncPackageLoaded(UObject * Package)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1301820"></a>

## AGameStateBase::GetDefaultGameMode

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 61 · prototype

```
const AGameModeBase * AGameStateBase::GetDefaultGameMode() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328146)

Комментарий исходника

```
Helper to return the default object of the GameModeBase class corresponding to this GameState. This object is not safe to modify.
```

<a id="sym-1301821"></a>

## AGameStateBase::GetDefaultGameMode

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 65 · function

```
const T * AGameStateBase::GetDefaultGameMode() const
```

AST · строки 65–68

```
67 Возвращает Cast<T>(GetDefaultGameMode())
```

<a id="sym-1301822"></a>

## AGameStateBase::GetServerWorldTimeSeconds

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 72 · prototype

```
double AGameStateBase::GetServerWorldTimeSeconds() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328155)

Комментарий исходника

```
Returns the simulated TimeSeconds on the server, will be synchronized on client and server
```

<a id="sym-1301823"></a>

## AGameStateBase::HasBegunPlay

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 76 · prototype

```
bool AGameStateBase::HasBegunPlay() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328160)

Комментарий исходника

```
Returns true if the world has started play (called BeginPlay on actors)
```

<a id="sym-1301824"></a>

## AGameStateBase::HasMatchStarted

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 80 · prototype

```
bool AGameStateBase::HasMatchStarted() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328161)

Комментарий исходника

```
Returns true if the world has started match (called MatchStarted callbacks)
```

<a id="sym-1301825"></a>

## AGameStateBase::HasMatchEnded

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 84 · prototype

```
bool AGameStateBase::HasMatchEnded() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328162)

Комментарий исходника

```
Returns true if the match can be considered ended. Defaults to false.
```

<a id="sym-1301826"></a>

## AGameStateBase::GetPlayerStartTime

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 88 · prototype

```
float AGameStateBase::GetPlayerStartTime(AController * Controller) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328163)

Комментарий исходника

```
Returns the time that should be used as when a player started
```

<a id="sym-1301827"></a>

## AGameStateBase::GetPlayerRespawnDelay

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 92 · prototype

```
float AGameStateBase::GetPlayerRespawnDelay(AController * Controller) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328164)

Комментарий исходника

```
Returns how much time needs to be spent before a player can respawn
```

<a id="sym-1301828"></a>

## AGameStateBase::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 94 · prototype

```
void AGameStateBase::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328165)

<a id="sym-1301829"></a>

## AGameStateBase::GetPlayerStateFromUniqueNetId

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 97 · prototype

```
APlayerState * AGameStateBase::GetPlayerStateFromUniqueNetId(const FUniqueNetIdWrapper & InPlayerId) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328166)

Комментарий исходника

```
Returns the player state for a specified unique player Id
```

<a id="sym-1301830"></a>

## AGameStateBase::ReceivedGameModeClass

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 103 · prototype

```
void AGameStateBase::ReceivedGameModeClass()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328150)

Комментарий исходника

```
Called when the GameClass property is set (at startup for the server, after the variable has been replicated on clients)
```

<a id="sym-1301831"></a>

## AGameStateBase::ReceivedSpectatorClass

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 106 · prototype

```
void AGameStateBase::ReceivedSpectatorClass()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328151)

Комментарий исходника

```
Called when the SpectatorClass property is set (at startup for the server, after the variable has been replicated on clients)
```

<a id="sym-1301832"></a>

## AGameStateBase::SeamlessTravelTransitionCheckpoint

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 109 · prototype

```
void AGameStateBase::SeamlessTravelTransitionCheckpoint(bool bToTransitionMap)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328152)

Комментарий исходника

```
Called during seamless travel transition twice (once when the transition map is loaded, once when destination map is loaded)
```

<a id="sym-1301833"></a>

## AGameStateBase::AddPlayerState

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 112 · prototype

```
void AGameStateBase::AddPlayerState(APlayerState * PlayerState)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328153)

Комментарий исходника

```
Add PlayerState to the PlayerArray
```

<a id="sym-1301834"></a>

## AGameStateBase::RemovePlayerState

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 115 · prototype

```
void AGameStateBase::RemovePlayerState(APlayerState * PlayerState)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328154)

Комментарий исходника

```
Remove PlayerState from the PlayerArray.
```

<a id="sym-1301835"></a>

## AGameStateBase::HandleBeginPlay

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 118 · prototype

```
void AGameStateBase::HandleBeginPlay()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328159)

Комментарий исходника

```
Called by game mode to set the started play bool
```

<a id="sym-1301836"></a>

## AGameStateBase::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 121 · prototype

```
void AGameStateBase::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328147)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1301837"></a>

## AGameStateBase::OnRep_GameModeClass

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 128 · prototype

```
void AGameStateBase::OnRep_GameModeClass()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328148)

Комментарий исходника

```
GameModeBase class notification callback.
```

<a id="sym-1301838"></a>

## AGameStateBase::OnRep_SpectatorClass

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 132 · prototype

```
void AGameStateBase::OnRep_SpectatorClass()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328149)

Комментарий исходника

```
Callback when we receive the spectator class
```

<a id="sym-1301839"></a>

## AGameStateBase::OnRep_ReplicatedHasBegunPlay

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 136 · prototype

```
void AGameStateBase::OnRep_ReplicatedHasBegunPlay()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328158)

Комментарий исходника

```
By default calls BeginPlay and StartMatch
```

<a id="sym-1301840"></a>

## AGameStateBase::UpdateServerTimeSeconds

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 143 · prototype

```
void AGameStateBase::UpdateServerTimeSeconds()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328156)

Комментарий исходника

```
Called periodically to update ReplicatedWorldTimeSecondsDouble
```

<a id="sym-1301841"></a>

## AGameStateBase::OnRep_ReplicatedWorldTimeSecondsDouble

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 147 · prototype

```
void AGameStateBase::OnRep_ReplicatedWorldTimeSecondsDouble()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328157)

Комментарий исходника

```
Allows clients to calculate ServerWorldTimeSecondsDelta
```

<a id="sym-1301842"></a>

## AGameStateBase::HIDE_ACTOR_TRANSFORM_FUNCTIONS

Source/Runtime/Engine/Classes/GameFramework/GameStateBase.h, строка 171 · prototype

```
AGameStateBase::HIDE_ACTOR_TRANSFORM_FUNCTIONS()
```

[Одноимённые определения макроса](macros.md#macro-622)

Комментарий исходника

```
Hidden functions that don't make sense to use on this class.
```

<a id="sym-1301843"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 32 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnGameUserSettingsUINeedsUpdate)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameUserSettingsUINeedsUpdate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1301844"></a>

## UGameUserSettings::GetConfigDir

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 45 · prototype

```
FString UGameUserSettings::GetConfigDir()
```

Комментарий исходника

```
@return the location where GGameUserSettingsIni will be found
```

<a id="sym-1301845"></a>

## UGameUserSettings::ApplySettings

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 49 · prototype

```
void UGameUserSettings::ApplySettings(bool bCheckForCommandLineOverrides)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328211)

Комментарий исходника

```
Applies all current user settings to the game and saves to permanent storage (e.g. file), optionally checking for command line overrides.
```

<a id="sym-1301846"></a>

## UGameUserSettings::ApplyNonResolutionSettings

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 52 · prototype

```
void UGameUserSettings::ApplyNonResolutionSettings()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328209)

<a id="sym-1301847"></a>

## UGameUserSettings::ApplyResolutionSettings

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 55 · prototype

```
void UGameUserSettings::ApplyResolutionSettings(bool bCheckForCommandLineOverrides)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328210)

<a id="sym-1301848"></a>

## UGameUserSettings::GetScreenResolution

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 59 · prototype

```
FIntPoint UGameUserSettings::GetScreenResolution() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328170)

Комментарий исходника

```
Returns the user setting for game screen resolution, in pixels.
```

<a id="sym-1301849"></a>

## UGameUserSettings::GetLastConfirmedScreenResolution

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 63 · prototype

```
FIntPoint UGameUserSettings::GetLastConfirmedScreenResolution() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328171)

Комментарий исходника

```
Returns the last confirmed user setting for game screen resolution, in pixels.
```

<a id="sym-1301850"></a>

## UGameUserSettings::GetDesktopResolution

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 67 · prototype

```
FIntPoint UGameUserSettings::GetDesktopResolution() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328172)

Комментарий исходника

```
Returns user's desktop resolution, in pixels.
```

<a id="sym-1301851"></a>

## UGameUserSettings::SetScreenResolution

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 71 · prototype

```
void UGameUserSettings::SetScreenResolution(FIntPoint Resolution)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328173)

Комментарий исходника

```
Sets the user setting for game screen resolution, in pixels.
```

<a id="sym-1301852"></a>

## UGameUserSettings::GetFullscreenMode

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 75 · prototype

```
EWindowMode::Type UGameUserSettings::GetFullscreenMode() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328175)

Комментарий исходника

```
Returns the user setting for game window fullscreen mode.
```

<a id="sym-1301853"></a>

## UGameUserSettings::GetLastConfirmedFullscreenMode

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 79 · prototype

```
EWindowMode::Type UGameUserSettings::GetLastConfirmedFullscreenMode() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328176)

Комментарий исходника

```
Returns the last confirmed user setting for game window fullscreen mode.
```

<a id="sym-1301854"></a>

## UGameUserSettings::SetFullscreenMode

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 83 · prototype

```
void UGameUserSettings::SetFullscreenMode(EWindowMode::Type InFullscreenMode)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328177)

Комментарий исходника

```
Sets the user setting for the game window fullscreen mode. See UGameUserSettings::FullscreenMode.
```

<a id="sym-1301855"></a>

## UGameUserSettings::GetPreferredFullscreenMode

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 87 · prototype

```
EWindowMode::Type UGameUserSettings::GetPreferredFullscreenMode() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328178)

Комментарий исходника

```
Returns the user setting for game window fullscreen mode.
```

<a id="sym-1301856"></a>

## UGameUserSettings::GetDisplayID

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 91 · prototype

```
FString UGameUserSettings::GetDisplayID() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328179)

Комментарий исходника

```
Returns the user setting for game window display ID. See UGameUserSettings::DisplayID.
```

<a id="sym-1301857"></a>

## UGameUserSettings::GetLastConfirmedDisplayID

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 95 · prototype

```
FString UGameUserSettings::GetLastConfirmedDisplayID() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328180)

Комментарий исходника

```
Returns the last confirmed user setting for game window display ID.
```

<a id="sym-1301858"></a>

## UGameUserSettings::GetDisplayIndex

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 99 · prototype

```
int32 UGameUserSettings::GetDisplayIndex() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328181)

Комментарий исходника

```
Returns the user setting for game window display index. See UGameUserSettings::DisplayIndex.
```

<a id="sym-1301859"></a>

## UGameUserSettings::GetLastConfirmedDisplayIndex

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 103 · prototype

```
int32 UGameUserSettings::GetLastConfirmedDisplayIndex() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328182)

Комментарий исходника

```
Returns the last confirmed user setting for game window display index.
```

<a id="sym-1301860"></a>

## UGameUserSettings::GetClosestMonitorIndex

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 107 · prototype

```
int32 UGameUserSettings::GetClosestMonitorIndex() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328184)

Комментарий исходника

```
Returns the closest monitor index based on display ID and display index.
```

<a id="sym-1301861"></a>

## UGameUserSettings::SetDisplayProperties

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 111 · prototype

```
void UGameUserSettings::SetDisplayProperties(const FString & ID,int32 Index)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328185)

Комментарий исходника

```
Sets the user setting for the game window display.
```

<a id="sym-1301862"></a>

## UGameUserSettings::SetVSyncEnabled

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 115 · prototype

```
void UGameUserSettings::SetVSyncEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328186)

Комментарий исходника

```
Sets the user setting for vsync. See UGameUserSettings::bUseVSync.
```

<a id="sym-1301863"></a>

## UGameUserSettings::IsVSyncEnabled

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 119 · prototype

```
bool UGameUserSettings::IsVSyncEnabled() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328187)

Комментарий исходника

```
Returns the user setting for vsync.
```

<a id="sym-1301864"></a>

## UGameUserSettings::SetDynamicResolutionEnabled

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 123 · prototype

```
void UGameUserSettings::SetDynamicResolutionEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328188)

Комментарий исходника

```
Sets the user setting for dynamic resolution. See UGameUserSettings::bUseDynamicResolution.
```

<a id="sym-1301865"></a>

## UGameUserSettings::IsDynamicResolutionEnabled

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 127 · prototype

```
bool UGameUserSettings::IsDynamicResolutionEnabled() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328189)

Комментарий исходника

```
Returns the user setting for dynamic resolution.
```

<a id="sym-1301866"></a>

## UGameUserSettings::IsScreenResolutionDirty

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 131 · prototype

```
bool UGameUserSettings::IsScreenResolutionDirty() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328190)

Комментарий исходника

```
Checks if the Screen Resolution user setting is different from current
```

<a id="sym-1301867"></a>

## UGameUserSettings::IsFullscreenModeDirty

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 135 · prototype

```
bool UGameUserSettings::IsFullscreenModeDirty() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328191)

Комментарий исходника

```
Checks if the FullscreenMode user setting is different from current
```

<a id="sym-1301868"></a>

## UGameUserSettings::IsVSyncDirty

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 139 · prototype

```
bool UGameUserSettings::IsVSyncDirty() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328192)

Комментарий исходника

```
Checks if the vsync user setting is different from current system setting
```

<a id="sym-1301869"></a>

## UGameUserSettings::IsDynamicResolutionDirty

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 143 · prototype

```
bool UGameUserSettings::IsDynamicResolutionDirty() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328193)

Комментарий исходника

```
Checks if the dynamic resolution user setting is different from current system setting
```

<a id="sym-1301870"></a>

## UGameUserSettings::ConfirmVideoMode

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 147 · prototype

```
void UGameUserSettings::ConfirmVideoMode()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328195)

Комментарий исходника

```
Mark current video mode settings (fullscreenmode/resolution) as being confirmed by the user
```

<a id="sym-1301871"></a>

## UGameUserSettings::RevertVideoMode

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 151 · prototype

```
void UGameUserSettings::RevertVideoMode()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328196)

Комментарий исходника

```
Revert video mode (fullscreenmode/resolution) back to the last user confirmed values
```

<a id="sym-1301872"></a>

## UGameUserSettings::SetBenchmarkFallbackValues

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 155 · prototype

```
void UGameUserSettings::SetBenchmarkFallbackValues()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328229)

Комментарий исходника

```
Set scalability settings to sensible fallback values, for use when the benchmark fails or potentially causes a crash
```

<a id="sym-1301873"></a>

## UGameUserSettings::SetAudioQualityLevel

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 159 · prototype

```
void UGameUserSettings::SetAudioQualityLevel(int32 QualityLevel)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328230)

Комментарий исходника

```
Sets the user's audio quality level setting
```

<a id="sym-1301874"></a>

## UGameUserSettings::GetAudioQualityLevel

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 163 · function

```
int32 UGameUserSettings::GetAudioQualityLevel() const
```

AST · строки 163–163

```
163 Возвращает AudioQualityLevel
```

<a id="sym-1301875"></a>

## UGameUserSettings::SetFrameRateLimit

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 167 · prototype

```
void UGameUserSettings::SetFrameRateLimit(float NewLimit)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328231)

Комментарий исходника

```
Sets the user's frame rate limit (0 will disable frame rate limiting)
```

<a id="sym-1301876"></a>

## UGameUserSettings::GetFrameRateLimit

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 171 · prototype

```
float UGameUserSettings::GetFrameRateLimit() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328232)

Комментарий исходника

```
Gets the user's frame rate limit (0 indiciates the frame rate limit is disabled)
```

<a id="sym-1301877"></a>

## UGameUserSettings::SetOverallScalabilityLevel

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 176 · prototype

```
void UGameUserSettings::SetOverallScalabilityLevel(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328233)

Комментарий исходника

```
Changes all scalability settings at once based on a single overall quality level
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic
```

<a id="sym-1301878"></a>

## UGameUserSettings::GetOverallScalabilityLevel

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 180 · prototype

```
int32 UGameUserSettings::GetOverallScalabilityLevel() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328234)

Комментарий исходника

```
Returns the overall scalability level (can return -1 if the settings are custom)
```

<a id="sym-1301879"></a>

## UGameUserSettings::GetResolutionScaleInformationEx

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 184 · prototype

```
void UGameUserSettings::GetResolutionScaleInformationEx(float & CurrentScaleNormalized,float & CurrentScaleValue,float & MinScaleValue,float & MaxScaleValue) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328235)

Комментарий исходника

```
Returns the current resolution scale and the range
```

<a id="sym-1301880"></a>

## UGameUserSettings::GetResolutionScaleNormalized

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 188 · prototype

```
float UGameUserSettings::GetResolutionScaleNormalized() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328236)

Комментарий исходника

```
Gets the current resolution scale as a normalized 0..1 value between MinScaleValue and MaxScaleValue
```

<a id="sym-1301881"></a>

## UGameUserSettings::SetResolutionScaleValueEx

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 192 · prototype

```
void UGameUserSettings::SetResolutionScaleValueEx(float NewScaleValue)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328237)

Комментарий исходника

```
Sets the current resolution scale
```

<a id="sym-1301882"></a>

## UGameUserSettings::SetResolutionScaleNormalized

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 196 · prototype

```
void UGameUserSettings::SetResolutionScaleNormalized(float NewScaleNormalized)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328238)

Комментарий исходника

```
Sets the current resolution scale as a normalized 0..1 value between MinScaleValue and MaxScaleValue
```

<a id="sym-1301883"></a>

## UGameUserSettings::SetViewDistanceQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 201 · prototype

```
void UGameUserSettings::SetViewDistanceQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328239)

Комментарий исходника

```
Sets the view distance quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1301884"></a>

## UGameUserSettings::GetViewDistanceQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 205 · prototype

```
int32 UGameUserSettings::GetViewDistanceQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328240)

Комментарий исходника

```
Returns the view distance quality (0..4, higher is better)
```

<a id="sym-1301885"></a>

## UGameUserSettings::SetShadowQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 210 · prototype

```
void UGameUserSettings::SetShadowQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328241)

Комментарий исходника

```
Sets the shadow quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1301886"></a>

## UGameUserSettings::GetShadowQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 214 · prototype

```
int32 UGameUserSettings::GetShadowQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328242)

Комментарий исходника

```
Returns the shadow quality (0..4, higher is better)
```

<a id="sym-1301887"></a>

## UGameUserSettings::SetGlobalIlluminationQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 219 · prototype

```
void UGameUserSettings::SetGlobalIlluminationQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328243)

Комментарий исходника

```
Sets the global illumination quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1301888"></a>

## UGameUserSettings::GetGlobalIlluminationQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 223 · prototype

```
int32 UGameUserSettings::GetGlobalIlluminationQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328244)

Комментарий исходника

```
Returns the global illumination quality (0..4, higher is better)
```

<a id="sym-1301889"></a>

## UGameUserSettings::SetReflectionQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 228 · prototype

```
void UGameUserSettings::SetReflectionQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328245)

Комментарий исходника

```
Sets the reflection quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1301890"></a>

## UGameUserSettings::GetReflectionQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 232 · prototype

```
int32 UGameUserSettings::GetReflectionQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328246)

Комментарий исходника

```
Returns the reflection quality (0..4, higher is better)
```

<a id="sym-1301891"></a>

## UGameUserSettings::SetAntiAliasingQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 237 · prototype

```
void UGameUserSettings::SetAntiAliasingQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328247)

Комментарий исходника

```
Sets the anti-aliasing quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1301892"></a>

## UGameUserSettings::GetAntiAliasingQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 241 · prototype

```
int32 UGameUserSettings::GetAntiAliasingQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328248)

Комментарий исходника

```
Returns the anti-aliasing quality (0..4, higher is better)
```

<a id="sym-1301893"></a>

## UGameUserSettings::SetTextureQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 246 · prototype

```
void UGameUserSettings::SetTextureQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328249)

Комментарий исходника

```
Sets the texture quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic  (gets clamped if needed)
```

<a id="sym-1301894"></a>

## UGameUserSettings::GetTextureQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 250 · prototype

```
int32 UGameUserSettings::GetTextureQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328250)

Комментарий исходника

```
Returns the texture quality (0..4, higher is better)
```

<a id="sym-1301895"></a>

## UGameUserSettings::SetVisualEffectQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 255 · prototype

```
void UGameUserSettings::SetVisualEffectQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328251)

Комментарий исходника

```
Sets the visual effects quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1301896"></a>

## UGameUserSettings::GetVisualEffectQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 259 · prototype

```
int32 UGameUserSettings::GetVisualEffectQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328252)

Комментарий исходника

```
Returns the visual effects quality (0..4, higher is better)
```

<a id="sym-1301897"></a>

## UGameUserSettings::SetPostProcessingQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 264 · prototype

```
void UGameUserSettings::SetPostProcessingQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328253)

Комментарий исходника

```
Sets the post-processing quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1301898"></a>

## UGameUserSettings::GetPostProcessingQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 268 · prototype

```
int32 UGameUserSettings::GetPostProcessingQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328254)

Комментарий исходника

```
Returns the post-processing quality (0..4, higher is better)
```

<a id="sym-1301899"></a>

## UGameUserSettings::SetFoliageQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 273 · prototype

```
void UGameUserSettings::SetFoliageQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328255)

Комментарий исходника

```
Sets the foliage quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1301900"></a>

## UGameUserSettings::GetFoliageQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 277 · prototype

```
int32 UGameUserSettings::GetFoliageQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328256)

Комментарий исходника

```
Returns the foliage quality (0..4, higher is better)
```

<a id="sym-1301901"></a>

## UGameUserSettings::SetShadingQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 282 · prototype

```
void UGameUserSettings::SetShadingQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328257)

Комментарий исходника

```
Sets the shading quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1301902"></a>

## UGameUserSettings::GetShadingQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 286 · prototype

```
int32 UGameUserSettings::GetShadingQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328258)

Комментарий исходника

```
Returns the shading quality (0..4, higher is better)
```

<a id="sym-1301903"></a>

## UGameUserSettings::SetLandscapeQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 291 · prototype

```
void UGameUserSettings::SetLandscapeQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328259)

Комментарий исходника

```
Sets the landscape quality (0..4, higher is better)
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1301904"></a>

## UGameUserSettings::GetLandscapeQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 295 · prototype

```
int32 UGameUserSettings::GetLandscapeQuality() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328260)

Комментарий исходника

```
Returns the landscape quality (0..4, higher is better)
```

<a id="sym-1301905"></a>

## UGameUserSettings::IsDirty

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 299 · prototype

```
bool UGameUserSettings::IsDirty() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328194)

Комментарий исходника

```
Checks if any user settings is different from current
```

<a id="sym-1301906"></a>

## UGameUserSettings::ValidateSettings

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 303 · prototype

```
void UGameUserSettings::ValidateSettings()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328208)

Комментарий исходника

```
Validates and resets bad user settings to default. Deletes stale user settings file if necessary.
```

<a id="sym-1301907"></a>

## UGameUserSettings::LoadSettings

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 307 · prototype

```
void UGameUserSettings::LoadSettings(bool bForceReload=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328212)

Комментарий исходника

```
Loads the user settings from persistent storage
```

<a id="sym-1301908"></a>

## UGameUserSettings::SaveSettings

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 311 · prototype

```
void UGameUserSettings::SaveSettings()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328214)

Комментарий исходника

```
Save the user settings to persistent storage (automatically happens as part of ApplySettings)
```

<a id="sym-1301909"></a>

## UGameUserSettings::ResetToCurrentSettings

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 315 · prototype

```
void UGameUserSettings::ResetToCurrentSettings()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328222)

Комментарий исходника

```
This function resets all settings to the current system settings
```

<a id="sym-1301910"></a>

## UGameUserSettings::SetWindowPosition

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 318 · prototype

```
void UGameUserSettings::SetWindowPosition(int32 WindowPosX,int32 WindowPosY)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328224)

Комментарий исходника

```
Sets the window position in save slot index 0.
```

<a id="sym-1301911"></a>

## UGameUserSettings::SetWindowPosition

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 321 · prototype

```
void UGameUserSettings::SetWindowPosition(int32 WindowPosX,int32 WindowPosY,int32 SaveSlotIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328223)

Комментарий исходника

```
Sets the window position in the given index, which must be less than GetMaxNumWindowPositionSaveSlots().
```

<a id="sym-1301912"></a>

## UGameUserSettings::GetWindowPosition

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 324 · prototype

```
FIntPoint UGameUserSettings::GetWindowPosition()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328226)

Комментарий исходника

```
Returns the window position in save slot index 0.
```

<a id="sym-1301913"></a>

## UGameUserSettings::GetWindowPosition

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 327 · prototype

```
FIntPoint UGameUserSettings::GetWindowPosition(int32 SaveSlotIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328225)

Комментарий исходника

```
Returns the window position in the given index, or the default if the index is invalid.
```

<a id="sym-1301914"></a>

## UGameUserSettings::ReloadWindowPositions

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 330 · prototype

```
void UGameUserSettings::ReloadWindowPositions()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328227)

Комментарий исходника

```
Reloads the WindowPositions array from config files. Use before SaveConfig to avoid clobbering other processes' window positions.
```

<a id="sym-1301915"></a>

## UGameUserSettings::SetToDefaults

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 333 · prototype

```
void UGameUserSettings::SetToDefaults()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328197)

<a id="sym-1301916"></a>

## UGameUserSettings::GetDefaultResolutionScale

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 337 · prototype

```
float UGameUserSettings::GetDefaultResolutionScale()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328201)

Комментарий исходника

```
Gets the desired resolution quality based on DesiredScreenWidth/Height and the current screen resolution
```

<a id="sym-1301917"></a>

## UGameUserSettings::GetRecommendedResolutionScale

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 341 · prototype

```
float UGameUserSettings::GetRecommendedResolutionScale()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328202)

Комментарий исходника

```
Gets the recommended resolution quality based on LastRecommendedScreenWidth/Height and the current screen resolution
```

<a id="sym-1301918"></a>

## UGameUserSettings::PreloadResolutionSettings

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 344 · prototype

```
void UGameUserSettings::PreloadResolutionSettings(bool bAllowCmdLineOverrides=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328216)

Комментарий исходника

```
Loads the resolution settings before is object is available
```

<a id="sym-1301919"></a>

## UGameUserSettings::GetDefaultResolution

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 348 · prototype

```
FIntPoint UGameUserSettings::GetDefaultResolution()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328217)

Комментарий исходника

```
Returns the default resolution when no resolution is set
```

<a id="sym-1301920"></a>

## UGameUserSettings::GetDefaultWindowPosition

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 352 · prototype

```
FIntPoint UGameUserSettings::GetDefaultWindowPosition()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328218)

Комментарий исходника

```
Returns the default window position when no position is set
```

<a id="sym-1301921"></a>

## UGameUserSettings::GetDefaultWindowMode

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 356 · prototype

```
EWindowMode::Type UGameUserSettings::GetDefaultWindowMode()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328219)

Комментарий исходника

```
Returns the default window mode when no mode is set
```

<a id="sym-1301922"></a>

## UGameUserSettings::GetSyncInterval

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 361 · prototype

```
int32 UGameUserSettings::GetSyncInterval()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328220)

Комментарий исходника

```
Gets the current vsync interval setting
```

<a id="sym-1301923"></a>

## UGameUserSettings::GetFramePace

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 365 · prototype

```
int32 UGameUserSettings::GetFramePace()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328221)

Комментарий исходника

```
Gets the current frame pacing frame rate in fps, or 0 if none
```

<a id="sym-1301924"></a>

## UGameUserSettings::LoadConfigIni

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 368 · prototype

```
void UGameUserSettings::LoadConfigIni(bool bForceReload=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328215)

Комментарий исходника

```
Loads the user .ini settings into GConfig
```

<a id="sym-1301925"></a>

## UGameUserSettings::RequestResolutionChange

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 371 · prototype

```
void UGameUserSettings::RequestResolutionChange(int32 InResolutionX,int32 InResolutionY,EWindowMode::Type InWindowMode,bool bInDoOverrides=true,int32 MonitorIndex=-1)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328213)

Комментарий исходника

```
Request a change to the specified resolution and window mode. Optionally apply cmd line overrides.
```

<a id="sym-1301926"></a>

## UGameUserSettings::GetGameUserSettings

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 375 · prototype

```
UGameUserSettings * UGameUserSettings::GetGameUserSettings()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328261)

Комментарий исходника

```
Returns the game local machine settings (resolution, windowing mode, scalability settings, etc...)
```

<a id="sym-1301927"></a>

## UGameUserSettings::RunHardwareBenchmark

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 379 · prototype

```
void UGameUserSettings::RunHardwareBenchmark(int32 WorkScale=10,float CPUMultiplier=1.0f,float GPUMultiplier=1.0f)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328262)

Комментарий исходника

```
Runs the hardware benchmark and populates ScalabilityQuality as well as the last benchmark results config members, but does not apply the settings it determines. Designed to be called in conjunction with ApplyHardwareBenchmarkResults
```

<a id="sym-1301928"></a>

## UGameUserSettings::ApplyHardwareBenchmarkResults

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 383 · prototype

```
void UGameUserSettings::ApplyHardwareBenchmarkResults()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328263)

Комментарий исходника

```
Applies the settings stored in ScalabilityQuality and saves settings
```

<a id="sym-1301929"></a>

## UGameUserSettings::SupportsHDRDisplayOutput

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 387 · prototype

```
bool UGameUserSettings::SupportsHDRDisplayOutput() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328264)

Комментарий исходника

```
Whether the curently running system supports HDR display output
```

<a id="sym-1301930"></a>

## UGameUserSettings::EnableHDRDisplayOutput

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 391 · prototype

```
void UGameUserSettings::EnableHDRDisplayOutput(bool bEnable,int32 DisplayNits=1000)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328265)

Комментарий исходника

```
Enables or disables HDR display output. Can be called again to change the desired nit level
```

<a id="sym-1301931"></a>

## UGameUserSettings::GetCurrentHDRDisplayNits

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 395 · prototype

```
int32 UGameUserSettings::GetCurrentHDRDisplayNits() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328267)

Комментарий исходника

```
Returns 0 if HDR isn't supported or is turned off
```

<a id="sym-1301932"></a>

## UGameUserSettings::SetMaximumHDRDisplayNits

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 399 · prototype

```
void UGameUserSettings::SetMaximumHDRDisplayNits(int32 DisplayNits)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328268)

Комментарий исходника

```
Sets the maximum luminance that we want to display.
```

<a id="sym-1301933"></a>

## UGameUserSettings::GetMaximumHDRDisplayNits

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 403 · prototype

```
int32 UGameUserSettings::GetMaximumHDRDisplayNits() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328269)

Комментарий исходника

```
Gets the maximum luminance that we want to display.
```

<a id="sym-1301934"></a>

## UGameUserSettings::SetHDRCalibrationUsed

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 407 · prototype

```
void UGameUserSettings::SetHDRCalibrationUsed(bool bUseCalibration)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328270)

Комментарий исходника

```
Sets if HDR calibration is used (only used for platforms without system HDR calibration)
```

<a id="sym-1301935"></a>

## UGameUserSettings::IsHDRCalibrationUsed

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 411 · prototype

```
bool UGameUserSettings::IsHDRCalibrationUsed() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328271)

Комментарий исходника

```
Gets if HDR calibration is used (only used for platforms without system HDR calibration)
```

<a id="sym-1301936"></a>

## UGameUserSettings::SetHDRPaperWhiteNits

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 415 · prototype

```
void UGameUserSettings::SetHDRPaperWhiteNits(float Nits)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328272)

Комментарий исходника

```
Sets HDR paper white to control scene brightness, also UI unless bIsHDRUILuminanceSeparate is true
```

<a id="sym-1301937"></a>

## UGameUserSettings::GetHDRPaperWhiteNits

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 419 · prototype

```
float UGameUserSettings::GetHDRPaperWhiteNits() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328273)

Комментарий исходника

```
Gets HDR paper white to control scene brightness, also UI unless bIsHDRUILuminanceSeparate is true
```

<a id="sym-1301938"></a>

## UGameUserSettings::SetHDRUILuminanceNits

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 423 · prototype

```
void UGameUserSettings::SetHDRUILuminanceNits(float Nits)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328274)

Комментарий исходника

```
Sets the HDR UI luminance value that is used if luminance is separate
```

<a id="sym-1301939"></a>

## UGameUserSettings::GetHDRUILuminanceNits

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 427 · prototype

```
float UGameUserSettings::GetHDRUILuminanceNits() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328275)

Комментарий исходника

```
Gets the HDR UI luminance value that is used if luminance is separate
```

<a id="sym-1301940"></a>

## UGameUserSettings::SetHDRUILuminanceSeparate

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 431 · prototype

```
void UGameUserSettings::SetHDRUILuminanceSeparate(bool bIndependent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328276)

Комментарий исходника

```
Sets whether HDR UI should use its own value or use paper white
```

<a id="sym-1301941"></a>

## UGameUserSettings::IsHDRUILuminanceSeparate

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 435 · prototype

```
bool UGameUserSettings::IsHDRUILuminanceSeparate() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328277)

Комментарий исходника

```
Gets whether HDR UI should use its own value or use paper white
```

<a id="sym-1301942"></a>

## UGameUserSettings::SetHDREnabled

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 439 · prototype

```
void UGameUserSettings::SetHDREnabled(bool bEnableHDR)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328278)

Комментарий исходника

```
Sets if HDR is enabled (ignored if support is unavailable)
```

<a id="sym-1301943"></a>

## UGameUserSettings::IsHDREnabled

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 442 · prototype

```
bool UGameUserSettings::IsHDREnabled() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328279)

<a id="sym-1301944"></a>

## UGameUserSettings::IsGlobalIlluminationAllowed

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 449 · prototype

```
bool UGameUserSettings::IsGlobalIlluminationAllowed(UObject * WorldContextObject) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328280)

Комментарий исходника

```
@return True if Lumen Global Illumination is allowed by scalability and supported by the device. This does not take into account whether Lumen is enabled in the project settings, or a Post Process Volume.
This is useful for the game to setup exposure depending on whether interiors can be darkened by skylight shadowing or not.
```

<a id="sym-1301945"></a>

## UGameUserSettings::GetLastCPUBenchmarkResult

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 629 · function

```
float UGameUserSettings::GetLastCPUBenchmarkResult() const
```

AST · строки 629–632

```
631 Возвращает LastCPUBenchmarkResult
```

<a id="sym-1301946"></a>

## UGameUserSettings::GetLastGPUBenchmarkResult

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 635 · function

```
float UGameUserSettings::GetLastGPUBenchmarkResult() const
```

AST · строки 635–638

```
637 Возвращает LastGPUBenchmarkResult
```

<a id="sym-1301947"></a>

## UGameUserSettings::GetLastCPUBenchmarkSteps

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 641 · function

```
TArray<float> UGameUserSettings::GetLastCPUBenchmarkSteps() const
```

AST · строки 641–644

```
643 Возвращает LastCPUBenchmarkSteps
```

<a id="sym-1301948"></a>

## UGameUserSettings::GetLastGPUBenchmarkSteps

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 647 · function

```
TArray<float> UGameUserSettings::GetLastGPUBenchmarkSteps() const
```

AST · строки 647–650

```
649 Возвращает LastGPUBenchmarkSteps
```

<a id="sym-1301949"></a>

## UGameUserSettings::RequestUIUpdate

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 652 · function

```
void UGameUserSettings::RequestUIUpdate()
```

Передаёт управление OnGameUserSettingsUINeedsUpdate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 652–655

```
654 Вызывает OnGameUserSettingsUINeedsUpdate.Broadcast()
```

<a id="sym-1301950"></a>

## UGameUserSettings::GetMaxNumWindowPositionSaveSlots

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 658 · prototype

```
int32 UGameUserSettings::GetMaxNumWindowPositionSaveSlots() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328228)

Комментарий исходника

```
Returns the maximum supported number save slots for window positions.
```

<a id="sym-1301951"></a>

## UGameUserSettings::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 663 · prototype

```
UGameUserSettings::DECLARE_DELEGATE_RetVal_OneParam(bool,FUpdateGameUserSettingsFileFromCloud,const FString &)
```

Явное объявление · строки 663–663

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FUpdateGameUserSettingsFileFromCloud,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1301952"></a>

## UGameUserSettings::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 669 · prototype

```
UGameUserSettings::DECLARE_DELEGATE_RetVal_OneParam(bool,FUpdateCloudDataFromGameUserSettings,const FString &)
```

Явное объявление · строки 669–669

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FUpdateCloudDataFromGameUserSettings,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1301953"></a>

## UGameUserSettings::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 675 · prototype

```
UGameUserSettings::DECLARE_MULTICAST_DELEGATE(FOnGameUserSettingsVideoRevert)
```

Явное объявление · строки 675–675

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameUserSettingsVideoRevert). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1301954"></a>

## UGameUserSettings::IsVersionValid

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 683 · prototype

```
bool UGameUserSettings::IsVersionValid()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328198)

Комментарий исходника

```
Check if the current version of the game user settings is valid. Sub-classes can override this to provide game-specific versioning as necessary.
@return True if the current version is valid, false if it is not
```

<a id="sym-1301955"></a>

## UGameUserSettings::UpdateVersion

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 686 · prototype

```
void UGameUserSettings::UpdateVersion()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328199)

Комментарий исходника

```
Update the version of the game user settings to the current version
```

<a id="sym-1301956"></a>

## UGameUserSettings::FindResolutionQualityForScreenSize

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 689 · prototype

```
float UGameUserSettings::FindResolutionQualityForScreenSize(float Width,float Height)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328203)

Комментарий исходника

```
Picks the best resolution quality for a given screen size
```

<a id="sym-1301957"></a>

## UGameUserSettings::SetFrameRateLimitCVar

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 692 · prototype

```
void UGameUserSettings::SetFrameRateLimitCVar(float InLimit)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328204)

Комментарий исходника

```
Sets the frame rate limit CVar to the passed in value, 0.0 indicates no limit
```

<a id="sym-1301958"></a>

## UGameUserSettings::SetSyncTypeCVar

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 695 · prototype

```
void UGameUserSettings::SetSyncTypeCVar(int32 InInterval)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328205)

Комментарий исходника

```
Sets the input latency mode 0 and 2
```

<a id="sym-1301959"></a>

## UGameUserSettings::GetEffectiveFrameRateLimit

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 698 · prototype

```
float UGameUserSettings::GetEffectiveFrameRateLimit()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328206)

Комментарий исходника

```
Returns the effective frame rate limit (by default it returns the FrameRateLimit member)
```

<a id="sym-1301960"></a>

## UGameUserSettings::UpdateResolutionQuality

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 700 · prototype

```
void UGameUserSettings::UpdateResolutionQuality()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328200)

<a id="sym-1301961"></a>

## UGameUserSettings::EnableHDRDisplayOutputInternal

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 702 · prototype

```
void UGameUserSettings::EnableHDRDisplayOutputInternal(bool bEnable,int32 DisplayNits,bool bFromUserSettings)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328266)

<a id="sym-1301962"></a>

## UGameUserSettings::SetPreferredFullscreenMode

Source/Runtime/Engine/Classes/GameFramework/GameUserSettings.h, строка 709 · prototype

```
void UGameUserSettings::SetPreferredFullscreenMode(int32 Mode)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328207)

<a id="sym-1301963"></a>

## DECLARE_TS_MULTICAST_DELEGATE_FiveParams

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 23 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_FiveParams(FOnShowDebugInfo,AHUD *,UCanvas *,const FDebugDisplayInfo &,float &,float &)
```

[Одноимённые определения макроса](macros.md#macro-375)

<a id="sym-1301964"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnHUDPostRender,AHUD *,UCanvas *)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHUDPostRender,AHUD *,UCanvas *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1301965"></a>

## AHUD::ShowHUD

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 114 · prototype

```
void AHUD::ShowHUD()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328835)

Комментарий исходника

```
hides or shows HUD
```

<a id="sym-1301966"></a>

## AHUD::ShowDebug

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 121 · prototype

```
void AHUD::ShowDebug(FName DebugType=NAME_None)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328836)

Комментарий исходника

```
Toggles displaying properties of player's current ViewTarget
DebugType input values supported by base engine include "AI", "physics", "net", "camera", and "collision"
```

<a id="sym-1301967"></a>

## AHUD::ShowDebugToggleSubCategory

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 127 · prototype

```
void AHUD::ShowDebugToggleSubCategory(FName Category)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328837)

Комментарий исходника

```
Toggles sub categories of show debug to customize display
```

<a id="sym-1301968"></a>

## AHUD::ShowDebugForReticleTargetToggle

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 131 · prototype

```
void AHUD::ShowDebugForReticleTargetToggle(TSubclassOf<AActor> DesiredClass)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328838)

Комментарий исходника

```
Toggles 'ShowDebug' from showing debug info between reticle target actor (of subclass <DesiredClass>) and camera view target
```

<a id="sym-1301969"></a>

## AHUD::AddDebugText

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 161 · prototype

```
void AHUD::AddDebugText(const FString & DebugText,AActor * SrcActor=NULL,float Duration=0,FVector Offset=FVector (ForceInit),FVector DesiredOffset=FVector (ForceInit),FColor TextColor=FColor (ForceInit),bool bSkipOverwriteCheck=false,bool bAbsoluteLocation=false,bool bKeepAttachedToActor=false,UFont * InFont=NULL,float FontScale=1.0,bool bDrawShadow=false)
```

Комментарий исходника

```
Add debug text for a specific actor to be displayed via DrawDebugTextList().  If the debug text is invalid then it will
attempt to remove any previous entries via RemoveDebugText().

@param DebugText				Text to draw
@param SrcActor				Actor to which this relates
@param Duration				Duration to display the string
@param Offset 				Initial offset to render text
@param DesiredOffset 		Desired offset to render text - the text will move to this location over the given duration
@param TextColor 			Color of text to render
@param bSkipOverwriteCheck 	skips the check to see if there is already debug text for the given actor
@param bAbsoluteLocation 	use an absolute world location
@param bKeepAttachedToActor 	if this is true the text will follow the actor, otherwise it will be drawn at the location when the call was made
@param InFont 				font to use
@param FontScale 			scale
@param bDrawShadow 			Draw shadow on this string
```

<a id="sym-1301970"></a>

## AHUD::RemoveAllDebugStrings

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 167 · prototype

```
void AHUD::RemoveAllDebugStrings()
```

Комментарий исходника

```
Remove all debug strings added via AddDebugText
```

<a id="sym-1301971"></a>

## AHUD::RemoveDebugText

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 176 · prototype

```
void AHUD::RemoveDebugText(AActor * SrcActor,bool bLeaveDurationText=false)
```

Комментарий исходника

```
Remove debug strings for the given actor

@param	SrcActor			Actor whose string you wish to remove
@param	bLeaveDurationText	when true text that has a finite duration will be removed, otherwise all will be removed for given actor
```

<a id="sym-1301972"></a>

## AHUD::ReceiveDrawHUD

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 183 · prototype

```
void AHUD::ReceiveDrawHUD(int32 SizeX,int32 SizeY)
```

Явное объявление · строки 183–183

```
183 Объявляет событие AHUD::ReceiveDrawHUD для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301973"></a>

## AHUD::ReceiveHitBoxClick

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 187 · prototype

```
void AHUD::ReceiveHitBoxClick(const FName BoxName)
```

Явное объявление · строки 187–187

```
187 Объявляет событие AHUD::ReceiveHitBoxClick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301974"></a>

## AHUD::NotifyHitBoxClick

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 189 · prototype

```
void AHUD::NotifyHitBoxClick(FName BoxName)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328856)

Комментарий исходника

```
Native handler, called when a hit box is clicked on. Provides the name associated with that box.
```

<a id="sym-1301975"></a>

## AHUD::ReceiveHitBoxRelease

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 193 · prototype

```
void AHUD::ReceiveHitBoxRelease(const FName BoxName)
```

Явное объявление · строки 193–193

```
193 Объявляет событие AHUD::ReceiveHitBoxRelease для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301976"></a>

## AHUD::NotifyHitBoxRelease

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 195 · prototype

```
void AHUD::NotifyHitBoxRelease(FName BoxName)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328857)

Комментарий исходника

```
Native handler, called when a hit box is unclicked. Provides the name associated with that box.
```

<a id="sym-1301977"></a>

## AHUD::ReceiveHitBoxBeginCursorOver

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 199 · prototype

```
void AHUD::ReceiveHitBoxBeginCursorOver(const FName BoxName)
```

Явное объявление · строки 199–199

```
199 Объявляет событие AHUD::ReceiveHitBoxBeginCursorOver для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301978"></a>

## AHUD::NotifyHitBoxBeginCursorOver

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 201 · prototype

```
void AHUD::NotifyHitBoxBeginCursorOver(FName BoxName)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328858)

Комментарий исходника

```
Native handler, called when a hit box is moused over.
```

<a id="sym-1301979"></a>

## AHUD::ReceiveHitBoxEndCursorOver

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 205 · prototype

```
void AHUD::ReceiveHitBoxEndCursorOver(const FName BoxName)
```

Явное объявление · строки 205–205

```
205 Объявляет событие AHUD::ReceiveHitBoxEndCursorOver для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1301980"></a>

## AHUD::NotifyHitBoxEndCursorOver

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 207 · prototype

```
void AHUD::NotifyHitBoxEndCursorOver(FName BoxName)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328859)

Комментарий исходника

```
Native handler, called when a hit box no longer has the mouse over it.
```

<a id="sym-1301981"></a>

## AHUD::GetTextSize

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 221 · prototype

```
void AHUD::GetTextSize(const FString & Text,float & OutWidth,float & OutHeight,UFont * Font=NULL,float Scale=1.f) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328860)

Комментарий исходника

```
Returns the width and height of a string.
@param Text				String to draw
@param OutWidth			Returns the width in pixels of the string.
@param OutHeight			Returns the height in pixels of the string.
@param Font				Font to draw text.  If NULL, default font is chosen.
@param Scale				Scale multiplier to control size of the text.
```

<a id="sym-1301982"></a>

## AHUD::DrawText

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 234 · prototype

```
void AHUD::DrawText(const FString & Text,FLinearColor TextColor,float ScreenX,float ScreenY,UFont * Font=NULL,float Scale=1.f,bool bScalePosition=false)
```

Комментарий исходника

```
Draws a string on the HUD.
@param Text				String to draw
@param TextColor			Color to draw string
@param ScreenX			Screen-space X coordinate of upper left corner of the string.
@param ScreenY			Screen-space Y coordinate of upper left corner of the string.
@param Font				Font to draw text.  If NULL, default font is chosen.
@param Scale				Scale multiplier to control size of the text.
@param bScalePosition	Whether the "Scale" parameter should also scale the position of this draw call.
```

<a id="sym-1301983"></a>

## AHUD::DrawLine

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 246 · prototype

```
void AHUD::DrawLine(float StartScreenX,float StartScreenY,float EndScreenX,float EndScreenY,FLinearColor LineColor,float LineThickness=0.f)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328871)

Комментарий исходника

```
Draws a 2D line on the HUD.
@param StartScreenX		Screen-space X coordinate of start of the line.
@param StartScreenY		Screen-space Y coordinate of start of the line.
@param EndScreenX		Screen-space X coordinate of end of the line.
@param EndScreenY		Screen-space Y coordinate of end of the line.
@param LineColor			Color to draw line
@param LineThickness		Thickness of the line to draw
```

<a id="sym-1301984"></a>

## AHUD::DrawRect

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 257 · prototype

```
void AHUD::DrawRect(FLinearColor RectColor,float ScreenX,float ScreenY,float ScreenW,float ScreenH)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328870)

Комментарий исходника

```
Draws a colored untextured quad on the HUD.
@param RectColor			Color of the rect. Can be translucent.
@param ScreenX			Screen-space X coordinate of upper left corner of the quad.
@param ScreenY			Screen-space Y coordinate of upper left corner of the quad.
@param ScreenW			Screen-space width of the quad (in pixels).
@param ScreenH			Screen-space height of the quad (in pixels).
```

<a id="sym-1301985"></a>

## AHUD::DrawTexture

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 278 · prototype

```
void AHUD::DrawTexture(UTexture * Texture,float ScreenX,float ScreenY,float ScreenW,float ScreenH,float TextureU,float TextureV,float TextureUWidth,float TextureVHeight,FLinearColor TintColor=FLinearColor::White,EBlendMode BlendMode=BLEND_Translucent,float Scale=1.f,bool bScalePosition=false,float Rotation=0.f,FVector2D RotPivot=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328864)

Комментарий исходника

```
Draws a textured quad on the HUD.
@param Texture			Texture to draw.
@param ScreenX			Screen-space X coordinate of upper left corner of the quad.
@param ScreenY			Screen-space Y coordinate of upper left corner of the quad.
@param ScreenW			Screen-space width of the quad (in pixels).
@param ScreenH			Screen-space height of the quad (in pixels).
@param TextureU			Texture-space U coordinate of upper left corner of the quad
@param TextureV			Texture-space V coordinate of upper left corner of the quad.
@param TextureUWidth		Texture-space width of the quad (in normalized UV distance).
@param TextureVHeight	Texture-space height of the quad (in normalized UV distance).
@param TintColor			Vertex color for the quad.
@param BlendMode			Controls how to blend this quad with the scene. Translucent by default.
@param Scale				Amount to scale the entire texture (horizontally and vertically)
@param bScalePosition	Whether the "Scale" parameter should also scale the position of this draw call.
@param Rotation			Amount to rotate this quad
@param RotPivot			Location (as proportion of quad, 0-1) to rotate about
```

<a id="sym-1301986"></a>

## AHUD::DrawTextureSimple

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 289 · prototype

```
void AHUD::DrawTextureSimple(UTexture * Texture,float ScreenX,float ScreenY,float Scale=1.f,bool bScalePosition=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328865)

Комментарий исходника

```
Draws a textured quad on the HUD. Assumes 1:1 texel density.
@param Texture			Texture to draw.
@param ScreenX			Screen-space X coordinate of upper left corner of the quad.
@param ScreenY			Screen-space Y coordinate of upper left corner of the quad.
@param Scale				Scale multiplier to control size of the text.
@param bScalePosition	Whether the "Scale" parameter should also scale the position of this draw call.
```

<a id="sym-1301987"></a>

## AHUD::DrawMaterial

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 308 · prototype

```
void AHUD::DrawMaterial(UMaterialInterface * Material,float ScreenX,float ScreenY,float ScreenW,float ScreenH,float MaterialU,float MaterialV,float MaterialUWidth,float MaterialVHeight,float Scale=1.f,bool bScalePosition=false,float Rotation=0.f,FVector2D RotPivot=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328862)

Комментарий исходника

```
Draws a material-textured quad on the HUD.
@param Material			Material to use
@param ScreenX			Screen-space X coordinate of upper left corner of the quad.
@param ScreenY			Screen-space Y coordinate of upper left corner of the quad.
@param ScreenW			Screen-space width of the quad (in pixels).
@param ScreenH			Screen-space height of the quad (in pixels).
@param MaterialU			Texture-space U coordinate of upper left corner of the quad
@param MaterialV			Texture-space V coordinate of upper left corner of the quad.
@param MaterialUWidth	Texture-space width of the quad (in normalized UV distance).
@param MaterialVHeight	Texture-space height of the quad (in normalized UV distance).
@param Scale				Amount to scale the entire texture (horizontally and vertically)
@param bScalePosition	Whether the "Scale" parameter should also scale the position of this draw call.
@param Rotation			Amount to rotate this quad
@param RotPivot			Location (as proportion of quad, 0-1) to rotate about
```

<a id="sym-1301988"></a>

## AHUD::DrawMaterialSimple

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 321 · prototype

```
void AHUD::DrawMaterialSimple(UMaterialInterface * Material,float ScreenX,float ScreenY,float ScreenW,float ScreenH,float Scale=1.f,bool bScalePosition=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328863)

Комментарий исходника

```
Draws a material-textured quad on the HUD.  Assumes UVs such that the entire material is shown.
@param Material			Material to use
@param ScreenX			Screen-space X coordinate of upper left corner of the quad.
@param ScreenY			Screen-space Y coordinate of upper left corner of the quad.
@param ScreenW			Screen-space width of the quad (in pixels).
@param ScreenH			Screen-space height of the quad (in pixels).
@param Scale				Amount to scale the entire texture (horizontally and vertically)
@param bScalePosition	Whether the "Scale" parameter should also scale the position of this draw call.
```

<a id="sym-1301989"></a>

## AHUD::DrawMaterialTriangle

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 324 · prototype

```
void AHUD::DrawMaterialTriangle(UMaterialInterface * Material,FVector2D V0_Pos,FVector2D V1_Pos,FVector2D V2_Pos,FVector2D V0_UV,FVector2D V1_UV,FVector2D V2_UV,FLinearColor V0_Color=FLinearColor::White,FLinearColor V1_Color=FLinearColor::White,FLinearColor V2_Color=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328866)

<a id="sym-1301990"></a>

## AHUD::Project

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 332 · prototype

```
FVector AHUD::Project(FVector Location,bool bClampToZeroPlane=true) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328867)

Комментарий исходника

```
Transforms a 3D world-space vector into 2D screen coordinates
@param Location			The world-space position to transform
@param bClampToZeroPlane	If true, 2D screen coordinates behind the viewing plane (-Z) will have Z set to 0 (leaving X and Y alone)
@return The transformed vector
```

<a id="sym-1301991"></a>

## AHUD::Deproject

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 336 · prototype

```
void AHUD::Deproject(float ScreenX,float ScreenY,FVector & WorldPosition,FVector & WorldDirection) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328868)

Комментарий исходника

```
Transforms a 2D screen location into a 3D location and direction
```

<a id="sym-1301992"></a>

## AHUD::GetActorsInSelectionRectangle

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 356 · function

```
bool AHUD::GetActorsInSelectionRectangle(const FVector2D & FirstPoint,const FVector2D & SecondPoint,TArray<ClassFilter * > & OutActors,bool bIncludeNonCollidingComponents=true,bool bActorMustBeFullyEnclosed=false)
```

AST · строки 356–375

```
359 Если (!ClassFilter::StaticClass()->IsChildOf(AActor::StaticClass()))
361   Возвращает false
365 Объявляет — TArray<AActor*> OutActorsBaseArray;
366 Вызывает GetActorsInSelectionRectangle(ClassFilter::StaticClass(), FirstPoint, SecondPoint, OutActorsBaseArray, bIncludeNonCollidingComponents, bActorMustBeFullyEnclosed)
369 Перебор — for (AActor* EachActor : OutActorsBaseArray)
371   Вызывает OutActors.Add(CastChecked<ClassFilter>(EachActor))
374 Возвращает true
```

<a id="sym-1301993"></a>

## AHUD::GetActorsInSelectionRectangle

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 394 · prototype

```
void AHUD::GetActorsInSelectionRectangle(TSubclassOf<AActor> ClassFilter,const FVector2D & FirstPoint,const FVector2D & SecondPoint,TArray<AActor * > & OutActors,bool bIncludeNonCollidingComponents=true,bool bActorMustBeFullyEnclosed=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328869)

Комментарий исходника

```
Returns the array of actors inside a selection rectangle, with a class filter.

Sample usage:

      TArray<AStaticMeshActor*> ActorsInSelectionRect;
		Canvas->GetActorsInSelectionRectangle<AStaticMeshActor>(FirstPoint,SecondPoint,ActorsInSelectionRect);


@param FirstPoint					The first point, or anchor of the marquee box. Where the dragging of the marquee started in screen space.
@param SecondPoint					The second point, where the mouse cursor currently is / the other point of the box selection, in screen space.
@return OutActors					The actors that are within the selection box according to selection rule
@param bIncludeNonCollidingComponents 	Whether to include even non-colliding components of the actor when determining its bounds
@param bActorMustBeFullyEnclosed  	The Selection rule: whether the selection box can partially intersect Actor, or must fully enclose the Actor.
```

<a id="sym-1301994"></a>

## AHUD::AddHitBox

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 405 · prototype

```
void AHUD::AddHitBox(FVector2D Position,FVector2D Size,FName InName,bool bConsumesInput,int32 Priority=0)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328881)

Комментарий исходника

```
Add a hitbox to the hud
@param Position			Coordinates of the top left of the hit box.
@param Size				Size of the hit box.
@param Name				Name of the hit box.
@param bConsumesInput	Whether click processing should continue if this hit box is clicked.
@param Priority			The priority of the box used for layering. Larger values are considered first.  Equal values are considered in the order they were added.
```

<a id="sym-1301995"></a>

## AHUD::GetOwningPlayerController

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 409 · prototype

```
APlayerController * AHUD::GetOwningPlayerController() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328872)

Комментарий исходника

```
Returns the PlayerController for this HUD's player.
```

<a id="sym-1301996"></a>

## AHUD::GetOwningPawn

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 413 · prototype

```
APawn * AHUD::GetOwningPawn() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328873)

Комментарий исходника

```
Returns the Pawn for this HUD's player.
```

<a id="sym-1301997"></a>

## AHUD::Draw3DLine

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 421 · prototype

```
void AHUD::Draw3DLine(FVector Start,FVector End,FColor LineColor)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328825)

Комментарий исходника

```
Draws a colored line between two points
@param Start - start of line
@param End - end if line
@param LineColor
```

<a id="sym-1301998"></a>

## AHUD::Draw2DLine

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 431 · prototype

```
void AHUD::Draw2DLine(int32 X1,int32 Y1,int32 X2,int32 Y2,FColor LineColor)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328826)

Комментарий исходника

```
Draws a colored line between two points
@param X1 - start of line x
@param Y1 - start of line y
@param X2 - end of line x
@param Y3 - end of line y
@param LineColor
```

<a id="sym-1301999"></a>

## AHUD::SetCanvas

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 434 · prototype

```
void AHUD::SetCanvas(UCanvas * InCanvas,UCanvas * InDebugCanvas)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328824)

Комментарий исходника

```
Set the canvas and debug canvas to use during drawing
```

<a id="sym-1302000"></a>

## AHUD::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 436 · prototype

```
void AHUD::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328827)


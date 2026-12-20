# Записи 1302001–1303000

[По модулям](README.md) · [Предыдущий том](symbols-1302.md) · [Следующий том](symbols-1304.md)

<a id="sym-1302001"></a>

## AHUD::DrawActorOverlays

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 439 · prototype

```
void AHUD::DrawActorOverlays(FVector Viewpoint,FRotator ViewRotation)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328831)

Комментарий исходника

```
draw overlays for actors that were rendered this tick and have added themselves to the PostRenderedActors array
```

<a id="sym-1302002"></a>

## AHUD::DrawSafeZoneOverlay

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 442 · prototype

```
void AHUD::DrawSafeZoneOverlay()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328832)

Комментарий исходника

```
Draw the safe zone debugging overlay when enabled
```

<a id="sym-1302003"></a>

## AHUD::NotifyBindPostProcessEffects

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 445 · prototype

```
void AHUD::NotifyBindPostProcessEffects()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328828)

Комментарий исходника

```
Called in PostInitializeComponents or postprocessing chain has changed (happens because of the worldproperties can define it's own chain and this one is set late).
```

<a id="sym-1302004"></a>

## AHUD::RemovePostRenderedActor

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 453 · prototype

```
void AHUD::RemovePostRenderedActor(AActor * A)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328833)

Комментарий исходника

```
remove an actor from the PostRenderedActors array
```

<a id="sym-1302005"></a>

## AHUD::AddPostRenderedActor

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 456 · prototype

```
void AHUD::AddPostRenderedActor(AActor * A)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328834)

Комментарий исходника

```
add an actor to the PostRenderedActors array
```

<a id="sym-1302006"></a>

## AHUD::ShouldDisplayDebug

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 463 · prototype

```
bool AHUD::ShouldDisplayDebug(const FName & DebugType) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328839)

Комментарий исходника

```
check if we should be display debug information for particular types of debug messages.
@param DebugType - type of debug message.
@return true if it should be displayed, false otherwise.
```

<a id="sym-1302007"></a>

## AHUD::ShowDebugInfo

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 469 · prototype

```
void AHUD::ShowDebugInfo(float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328840)

Комментарий исходника

```
Entry point for basic debug rendering on the HUD.  Activated and controlled via the "showdebug" console command.  
Can be overridden to display custom debug per-game.
```

<a id="sym-1302008"></a>

## AHUD::GetCurrentDebugTargetActor

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 472 · prototype

```
AActor * AHUD::GetCurrentDebugTargetActor()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328841)

Комментарий исходника

```
Get Target to view 'showdebug' on
```

<a id="sym-1302009"></a>

## AHUD::AddActorToDebugList

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 476 · prototype

```
void AHUD::AddActorToDebugList(AActor * InActor,TArray<AActor * > & InOutList,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328842)

Комментарий исходника

```
Utility function to add an actor to our consideration list for 'showdebug' 
Only consider visible, non destroyed Actors in the same world the player is in.
```

<a id="sym-1302010"></a>

## AHUD::AddComponentOwnerToDebugList

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 479 · prototype

```
void AHUD::AddComponentOwnerToDebugList(UActorComponent * InComponent,TArray<AActor * > & InOutList,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328843)

Комментарий исходника

```
Utility function to add a component's owner to our consideration list for 'showdebug'
```

<a id="sym-1302011"></a>

## AHUD::GetDebugActorList

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 483 · prototype

```
void AHUD::GetDebugActorList(TArray<AActor * > & InOutList)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328844)

Комментарий исходника

```
Get list of considered targets for 'showdebug'
This list is built contextually based on which 'showdebug' flags have been enabled.
```

<a id="sym-1302012"></a>

## AHUD::NextDebugTarget

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 487 · prototype

```
void AHUD::NextDebugTarget()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328845)

Комментарий исходника

```
Cycle to next target in our considered targets list for 'showdebug'
```

<a id="sym-1302013"></a>

## AHUD::PreviousDebugTarget

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 491 · prototype

```
void AHUD::PreviousDebugTarget()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328846)

Комментарий исходника

```
Cycle to previous target in our considered targets list for 'showdebug'
```

<a id="sym-1302014"></a>

## AHUD::PostRender

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 500 · prototype

```
void AHUD::PostRender()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328830)

Комментарий исходника

```
PostRender is the main draw loop.
```

<a id="sym-1302015"></a>

## AHUD::DrawHUD

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 503 · prototype

```
void AHUD::DrawHUD()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328847)

Комментарий исходника

```
The Main Draw loop for the hud.  Gets called before any messaging.  Should be subclassed
```

<a id="sym-1302016"></a>

## AHUD::GetFontFromSizeIndex

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 510 · prototype

```
UFont * AHUD::GetFontFromSizeIndex(int32 FontSizeIndex) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328848)

Комментарий исходника

```
@return UFont* from given FontSize index
```

<a id="sym-1302017"></a>

## AHUD::OnLostFocusPause

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 516 · prototype

```
void AHUD::OnLostFocusPause(bool bEnable)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328849)

Комментарий исходника

```
Pauses or unpauses the game due to main window's focus being lost.
@param Enable - tells whether to enable or disable the pause state
```

<a id="sym-1302018"></a>

## AHUD::DrawDebugTextList

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 522 · prototype

```
void AHUD::DrawDebugTextList()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328850)

Комментарий исходника

```
Iterate through list of debug text and draw it over the associated actors in world space.
Also handles culling null entries, and reducing the duration for timed debug text.
```

<a id="sym-1302019"></a>

## AHUD::HandleBugScreenShot

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 525 · function

```
void AHUD::HandleBugScreenShot()
```

AST · строки 525–525

```
525 Пустое тело функции.
```

<a id="sym-1302020"></a>

## AHUD::RenderHitBoxes

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 540 · prototype

```
void AHUD::RenderHitBoxes(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328874)

Комментарий исходника

```
Debug renderer for this frames hitboxes.
@param	Canvas	Canvas on which to render debug boxes.
```

<a id="sym-1302021"></a>

## AHUD::UpdateAndDispatchHitBoxClickEvents

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 547 · prototype

```
bool AHUD::UpdateAndDispatchHitBoxClickEvents(const FVector2D ClickLocation,const EInputEvent InEventType)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328880)

Комментарий исходника

```
Update the list of hitboxes and dispatch events for any hits.
@param   ClickLocation	Location of the click event
@param	InEventType		Type of input event that triggered the call.
```

<a id="sym-1302022"></a>

## AHUD::UpdateHitBoxCandidates

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 553 · prototype

```
void AHUD::UpdateHitBoxCandidates(TArray<FVector2D> InContactPoints)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328875)

Комментарий исходника

```
Update a the list of hitboxes that have been hit this frame.
@param	Canvas	Canvas on which to render debug boxes.
```

<a id="sym-1302023"></a>

## AHUD::AnyCurrentHitBoxHits

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 556 · prototype

```
bool AHUD::AnyCurrentHitBoxHits() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328879)

Комментарий исходника

```
Have any hitboxes been hit this frame.
```

<a id="sym-1302024"></a>

## AHUD::GetHitBoxAtCoordinates

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 564 · prototype

```
const FHUDHitBox * AHUD::GetHitBoxAtCoordinates(FVector2D InHitLocation,bool bConsumingInput=false) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328876)

Комментарий исходника

```
Find the first hitbox containing the given coordinates.
@param	InHitLocation		Coordinates to check
@param	bConsumingInput		If true will return the first hitbox that would consume input at this coordinate
@return	returns the hitbox at the given coordinates or NULL if none match.
```

<a id="sym-1302025"></a>

## AHUD::GetHitBoxesAtCoordinates

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 571 · prototype

```
void AHUD::GetHitBoxesAtCoordinates(FVector2D InHitLocation,TArray<const FHUDHitBox * > & OutHitBoxes) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328877)

Комментарий исходника

```
Finds all the hitboxes containing the given coordinates.
@param	InHitLocation		Coordinates to check
@param	OutHitBoxes			Reference parameter with hit box references at the coordinates
```

<a id="sym-1302026"></a>

## AHUD::GetHitBoxWithName

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 578 · prototype

```
const FHUDHitBox * AHUD::GetHitBoxWithName(const FName InName) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328878)

Комментарий исходника

```
Return the hitbox with the given name
@param	InName	Name of required hitbox
@return returns the hitbox with the given name NULL if none match.
```

<a id="sym-1302027"></a>

## AHUD::IsCanvasValid_WarnIfNot

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 581 · prototype

```
bool AHUD::IsCanvasValid_WarnIfNot() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328882)

<a id="sym-1302028"></a>

## AHUD::GetCoordinateOffset

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 585 · prototype

```
FVector2D AHUD::GetCoordinateOffset() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328829)

Комментарий исходника

```
Helper function to deal with screen offset and splitscreen mapping of coordinates to HUD
```

<a id="sym-1302029"></a>

## AHUD::FindDebugTextListIntervalForActor

Source/Runtime/Engine/Classes/GameFramework/HUD.h, строка 590 · prototype

```
int32 AHUD::FindDebugTextListIntervalForActor(AActor * InSrcActor,int32 & OutFirstIdx,int32 & OutLastIdx) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328851)

Комментарий исходника

```
Helper function to find the first and last index (if any) of elements from DebugTextList with the matching actor : 
@return number of elements found.
```

<a id="sym-1302030"></a>

## FHUDHitBox::FHUDHitBox

Source/Runtime/Engine/Classes/GameFramework/HUDHitBox.h, строка 23 · prototype

```
FHUDHitBox::FHUDHitBox(FVector2D InCoords,FVector2D InSize,const FName & InName,bool bInConsumesInput,int32 InPriority)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327471)

Комментарий исходника

```
Constructor for a hitbox.
@param	InCoords		Coordinates of top left of hitbox.
@param	InSize			Size of the box.
```

<a id="sym-1302031"></a>

## FHUDHitBox::Contains

Source/Runtime/Engine/Classes/GameFramework/HUDHitBox.h, строка 30 · prototype

```
bool FHUDHitBox::Contains(FVector2D InCoords) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327472)

Комментарий исходника

```
Are the given coordinates within this hitbox.
@param	InCoords		Coordinates to check.
@returns true if coordinates are within this hitbox.
```

<a id="sym-1302032"></a>

## FHUDHitBox::Draw

Source/Runtime/Engine/Classes/GameFramework/HUDHitBox.h, строка 37 · prototype

```
void FHUDHitBox::Draw(class FCanvas * InCanvas,const FLinearColor & InColor) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327473)

Комментарий исходника

```
Debug render for this hitbox.
@param	InCanvas		Canvas on which to render.
@param	InColor			Color to render the box.
```

<a id="sym-1302033"></a>

## FHUDHitBox::GetName

Source/Runtime/Engine/Classes/GameFramework/HUDHitBox.h, строка 40 · function

```
const FName & FHUDHitBox::GetName() const
```

Границы Ctags · строки 40–40

```
40 Возвращает Name
```

<a id="sym-1302034"></a>

## FHUDHitBox::ConsumesInput

Source/Runtime/Engine/Classes/GameFramework/HUDHitBox.h, строка 43 · function

```
const bool FHUDHitBox::ConsumesInput() const
```

AST · строки 43–43

```
43 Возвращает bConsumesInput
```

<a id="sym-1302035"></a>

## FHUDHitBox::GetPriority

Source/Runtime/Engine/Classes/GameFramework/HUDHitBox.h, строка 46 · function

```
const int32 FHUDHitBox::GetPriority() const
```

AST · строки 46–46

```
46 Возвращает Priority
```

<a id="sym-1302036"></a>

## AInfo::AInfo

Source/Runtime/Engine/Classes/GameFramework/Info.h, строка 25 · prototype

```
AInfo::AInfo(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1330.md#sym-1329209)

<a id="sym-1302037"></a>

## AInfo::PostLoad

Source/Runtime/Engine/Classes/GameFramework/Info.h, строка 28 · prototype

```
void AInfo::PostLoad()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329212)

<a id="sym-1302038"></a>

## AInfo::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Classes/GameFramework/Info.h, строка 33 · function

```
bool AInfo::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-1302039"></a>

## AInfo::IsLevelBoundsRelevant

Source/Runtime/Engine/Classes/GameFramework/Info.h, строка 45 · function

```
bool AInfo::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1302040"></a>

## AInfo::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Classes/GameFramework/Info.h, строка 48 · function

```
bool AInfo::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1302041"></a>

## AInfo::GetSpriteComponent

Source/Runtime/Engine/Classes/GameFramework/Info.h, строка 54 · prototype

```
class:UBillboardComponent * AInfo::GetSpriteComponent() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329211)

Комментарий исходника

```
Returns SpriteComponent subobject *
```

<a id="sym-1302042"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInputDevices,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1302043"></a>

## UInputDeviceLibrary::GetPlayerControllerFromPlatformUser

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 31 · prototype

```
APlayerController * UInputDeviceLibrary::GetPlayerControllerFromPlatformUser(const FPlatformUserId UserId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329252)

Комментарий исходника

```
Get the player controller who has the given Platform User ID.
```

<a id="sym-1302044"></a>

## UInputDeviceLibrary::GetPlayerControllerFromInputDevice

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 35 · prototype

```
APlayerController * UInputDeviceLibrary::GetPlayerControllerFromInputDevice(const FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329253)

Комментарий исходника

```
Get the player controller who owns the given input device id
```

<a id="sym-1302045"></a>

## UInputDeviceLibrary::IsDevicePropertyHandleValid

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 39 · prototype

```
bool UInputDeviceLibrary::IsDevicePropertyHandleValid(const FInputDevicePropertyHandle & InHandle)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329254)

Комментарий исходника

```
Returns true if the given handle is valid
```

<a id="sym-1302046"></a>

## UInputDeviceLibrary::GetAllInputDevicesForUser

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 49 · prototype

```
int32 UInputDeviceLibrary::GetAllInputDevicesForUser(const FPlatformUserId UserId,TArray<FInputDeviceId> & OutInputDevices)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329255)

Комментарий исходника

```
Populates the OutInputDevices array with any InputDeviceID's that are mapped to the given platform user

@param UserId				The Platform User to gather the input devices of.
@param OutInputDevices		Array of input device ID's that will be populated with the mapped devices.
@return						The number of mapped devices, INDEX_NONE if the user was not found.
```

<a id="sym-1302047"></a>

## UInputDeviceLibrary::GetAllInputDevices

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 58 · prototype

```
int32 UInputDeviceLibrary::GetAllInputDevices(TArray<FInputDeviceId> & OutInputDevices)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329256)

Комментарий исходника

```
Get all mapped input devices on this platform regardless of their connection state.

@param OutInputDevices	Array of input devices to populate
@return					The number of connected input devices
```

<a id="sym-1302048"></a>

## UInputDeviceLibrary::GetAllConnectedInputDevices

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 67 · prototype

```
int32 UInputDeviceLibrary::GetAllConnectedInputDevices(TArray<FInputDeviceId> & OutInputDevices)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329257)

Комментарий исходника

```
Gather all currently connected input devices

@param OutInputDevices	Array of input devices to populate
@return					The number of connected input devices
```

<a id="sym-1302049"></a>

## UInputDeviceLibrary::GetAllActiveUsers

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 76 · prototype

```
int32 UInputDeviceLibrary::GetAllActiveUsers(TArray<FPlatformUserId> & OutUsers)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329258)

Комментарий исходника

```
Get all currently active platform ids, anyone who has a mapped input device

@param OutUsers		Array that will be populated with the platform users.
@return				The number of active platform users
```

<a id="sym-1302050"></a>

## UInputDeviceLibrary::GetUserForUnpairedInputDevices

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 83 · prototype

```
FPlatformUserId UInputDeviceLibrary::GetUserForUnpairedInputDevices()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329259)

Комментарий исходника

```
Returns the platform user id that is being used for unmapped input devices.
Will be PLATFORMUSERID_NONE if platform does not support this (this is the default behavior)
```

<a id="sym-1302051"></a>

## UInputDeviceLibrary::GetPrimaryPlatformUser

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 92 · prototype

```
FPlatformUserId UInputDeviceLibrary::GetPrimaryPlatformUser()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329260)

Комментарий исходника

```
Returns the 'Primary' Platform user for this platform.
This typically has an internal ID of '0' and is used as the default platform user to
map devices such as the keyboard and mouse that don't get assigned unique ID's from their
owning platform code.
```

<a id="sym-1302052"></a>

## UInputDeviceLibrary::IsUnpairedUserId

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 96 · prototype

```
bool UInputDeviceLibrary::IsUnpairedUserId(const FPlatformUserId PlatformId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329261)

Комментарий исходника

```
Returns true if the given Platform User Id is the user for unpaired input devices on this platform.
```

<a id="sym-1302053"></a>

## UInputDeviceLibrary::IsInputDeviceMappedToUnpairedUser

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 100 · prototype

```
bool UInputDeviceLibrary::IsInputDeviceMappedToUnpairedUser(const FInputDeviceId InputDevice)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329262)

Комментарий исходника

```
Returns true if the given input device is mapped to the unpaired platform user id.
```

<a id="sym-1302054"></a>

## UInputDeviceLibrary::GetDefaultInputDevice

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 104 · prototype

```
FInputDeviceId UInputDeviceLibrary::GetDefaultInputDevice()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329263)

Комментарий исходника

```
Returns the default device id used for things like keyboard/mouse input
```

<a id="sym-1302055"></a>

## UInputDeviceLibrary::GetUserForInputDevice

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 108 · prototype

```
FPlatformUserId UInputDeviceLibrary::GetUserForInputDevice(FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329264)

Комментарий исходника

```
Returns the platform user attached to this input device, or PLATFORMUSERID_NONE if invalid
```

<a id="sym-1302056"></a>

## UInputDeviceLibrary::GetPrimaryInputDeviceForUser

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 112 · prototype

```
FInputDeviceId UInputDeviceLibrary::GetPrimaryInputDeviceForUser(FPlatformUserId UserId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329265)

Комментарий исходника

```
Returns the primary input device used by a specific player, or INPUTDEVICEID_NONE if invalid
```

<a id="sym-1302057"></a>

## UInputDeviceLibrary::GetInputDeviceConnectionState

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 121 · prototype

```
EInputDeviceConnectionState UInputDeviceLibrary::GetInputDeviceConnectionState(const FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329266)

Комментарий исходника

```
Gets the connection state of the given input device.

@param DeviceId		The device to get the connection state of
@return				The connection state of the given device. EInputDeviceConnectionState::Unknown if the device is not mapped
```

<a id="sym-1302058"></a>

## UInputDeviceLibrary::IsValidInputDevice

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 129 · prototype

```
bool UInputDeviceLibrary::IsValidInputDevice(FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329267)

Комментарий исходника

```
Check if the given input device is valid

@return	True if the given input device is valid (it has been assigned an ID by the PlatformInputDeviceMapper)
```

<a id="sym-1302059"></a>

## UInputDeviceLibrary::IsValidPlatformId

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 137 · prototype

```
bool UInputDeviceLibrary::IsValidPlatformId(FPlatformUserId UserId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329268)

Комментарий исходника

```
Check if the given platform ID is valid

@return	True if the platform ID is valid (it has been assigned by the PlatformInputDeviceMapper)
```

<a id="sym-1302060"></a>

## UInputDeviceLibrary::PlatformUserId_None

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 141 · prototype

```
FPlatformUserId UInputDeviceLibrary::PlatformUserId_None()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329269)

Комментарий исходника

```
Static invalid platform user
```

<a id="sym-1302061"></a>

## UInputDeviceLibrary::InputDeviceId_None

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 145 · prototype

```
FInputDeviceId UInputDeviceLibrary::InputDeviceId_None()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329270)

Комментарий исходника

```
Static invalid input device
```

<a id="sym-1302062"></a>

## UInputDeviceLibrary::EqualEqual_PlatformUserId

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 149 · prototype

```
bool UInputDeviceLibrary::EqualEqual_PlatformUserId(FPlatformUserId A,FPlatformUserId B)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329271)

Комментарий исходника

```
Returns true if PlatformUserId A is equal to PlatformUserId B (A == B)
```

<a id="sym-1302063"></a>

## UInputDeviceLibrary::NotEqual_PlatformUserId

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 153 · prototype

```
bool UInputDeviceLibrary::NotEqual_PlatformUserId(FPlatformUserId A,FPlatformUserId B)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329272)

Комментарий исходника

```
Returns true if PlatformUserId A is not equal to PlatformUserId B (A != B)
```

<a id="sym-1302064"></a>

## UInputDeviceLibrary::EqualEqual_InputDeviceId

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 157 · prototype

```
bool UInputDeviceLibrary::EqualEqual_InputDeviceId(FInputDeviceId A,FInputDeviceId B)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329273)

Комментарий исходника

```
Returns true if InputDeviceId A is equal to InputDeviceId B (A == B)
```

<a id="sym-1302065"></a>

## UInputDeviceLibrary::NotEqual_InputDeviceId

Source/Runtime/Engine/Classes/GameFramework/InputDeviceLibrary.h, строка 161 · prototype

```
bool UInputDeviceLibrary::NotEqual_InputDeviceId(FInputDeviceId A,FInputDeviceId B)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329274)

Комментарий исходника

```
Returns true if InputDeviceId A is not equal to InputDeviceId B (A != B)
```

<a id="sym-1302066"></a>

## UInputDeviceProperty::UInputDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 39 · prototype

```
UInputDeviceProperty::UInputDeviceProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1328.md#sym-1327495)

<a id="sym-1302067"></a>

## UInputDeviceProperty::EvaluateDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 53 · prototype

```
void UInputDeviceProperty::EvaluateDeviceProperty(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

Явное объявление · строки 53–53

```
53 Событие UInputDeviceProperty::EvaluateDeviceProperty допускает переопределение в Blueprint. Нативная точка реализации — EvaluateDeviceProperty_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1328.md#sym-1327501)

<a id="sym-1302068"></a>

## UInputDeviceProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 61 · prototype

```
void UInputDeviceProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327501)

Комментарий исходника

```
Native C++ implementation of EvaluateDeviceProperty.

Override this to alter your device property in native code.
@see UInputDeviceProperty::EvaluateDeviceProperty
```

<a id="sym-1302069"></a>

## UInputDeviceProperty::ResetDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 70 · prototype

```
void UInputDeviceProperty::ResetDeviceProperty(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,bool bForceReset=false)
```

Явное объявление · строки 70–70

```
70 Событие UInputDeviceProperty::ResetDeviceProperty допускает переопределение в Blueprint. Нативная точка реализации — ResetDeviceProperty_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1328.md#sym-1327502)

<a id="sym-1302070"></a>

## UInputDeviceProperty::ResetDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 78 · prototype

```
void UInputDeviceProperty::ResetDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,bool bForceReset=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327502)

Комментарий исходника

```
Native C++ implementation of ResetDeviceProperty
Override this in C++ to alter the device property behavior in native code. 

@see ResetDeviceProperty
```

<a id="sym-1302071"></a>

## UInputDeviceProperty::ApplyDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 87 · prototype

```
void UInputDeviceProperty::ApplyDeviceProperty(const FPlatformUserId UserId,const FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327496)

Комментарий исходника

```
Apply the device property from GetInternalDeviceProperty to the given platform user. 
Note: To remove any applied affects of this device property, call ResetDeviceProperty.

@param UserId		The owning Platform User whose input device this property should be applied to.
```

<a id="sym-1302072"></a>

## UInputDeviceProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 90 · function

```
FInputDeviceProperty * UInputDeviceProperty::GetInternalDeviceProperty()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 90–90

```
90 Возвращает nullptr
```

<a id="sym-1302073"></a>

## UInputDeviceProperty::GetDuration

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 98 · prototype

```
float UInputDeviceProperty::GetDuration() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327498)

Комментарий исходника

```
The duration that this device property should last. Override this if your property has any dynamic curves 
to be the max time range.
```

<a id="sym-1302074"></a>

## UInputDeviceProperty::RecalculateDuration

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 104 · prototype

```
float UInputDeviceProperty::RecalculateDuration()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327499)

Комментарий исходника

```
Recalculates this device property's duration. This should be called whenever there are changes made
to things like curves, or other time sensitive properties.
```

<a id="sym-1302075"></a>

## UInputDeviceProperty::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 108 · prototype

```
void UInputDeviceProperty::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327500)

<a id="sym-1302076"></a>

## UInputDeviceProperty::ApplyDeviceProperty_Internal

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 119 · prototype

```
void UInputDeviceProperty::ApplyDeviceProperty_Internal(const FPlatformUserId UserId,const FInputDeviceId DeviceId,FInputDeviceProperty * RawProperty)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327497)

Комментарий исходника

```
Apply the given device property

@param UserId			The owning Platform User whose input device this property should be applied to.
@param RawProperty	The internal input device property to apply.
```

<a id="sym-1302077"></a>

## UInputDeviceProperty::GetDeviceSpecificData

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 123 · prototype

```
const TDataLayout * UInputDeviceProperty::GetDeviceSpecificData(const FPlatformUserId UserId,const FInputDeviceId DeviceId,const TMap<FName,TDataLayout> & InMap) const
```

[Разбор связанной реализации](symbols-1303.md#sym-1302079)

Комментарий исходника

```
Returns the device specific data for the given platform user. Returns the default data if none are given
```

<a id="sym-1302078"></a>

## UInputDeviceProperty::GetDeviceSpecificDataMutable

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 126 · function

```
TDataLayout * UInputDeviceProperty::GetDeviceSpecificDataMutable(const FPlatformUserId UserId,const FInputDeviceId DeviceId,TMap<FName,TDataLayout> & InMap)
```

AST · строки 126–129

```
128 Возвращает GetDeviceSpecificData<TDataLayout>(UserId, DeviceId, InMap)
```

<a id="sym-1302079"></a>

## UInputDeviceProperty::GetDeviceSpecificData

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 143 · function

```
const TDataLayout * UInputDeviceProperty::GetDeviceSpecificData(const FPlatformUserId UserId,const FInputDeviceId DeviceId,const TMap<FName,TDataLayout> & InDeviceData) const
```

AST · строки 143–158

```
145 Если (const UInputDeviceSubsystem* SubSystem = UInputDeviceSubsystem::Get())
148   Объявляет — const FHardwareDeviceIdentifier Hardware = DeviceId.IsValid() ? SubSystem->GetInputDeviceHardwareIdentifier(DeviceId) : SubSystem->GetMostRecentlyUsedHardwareDevice(UserId);
151   Если (const TDataLayout* DeviceDetails = InDeviceData.Find(Hardware.HardwareDeviceIdentifier))
153     Возвращает DeviceDetails
157 Возвращает nullptr
```

<a id="sym-1302080"></a>

## UColorInputDeviceProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 196 · prototype

```
void UColorInputDeviceProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327503)

<a id="sym-1302081"></a>

## UColorInputDeviceProperty::ResetDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 197 · prototype

```
void UColorInputDeviceProperty::ResetDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,bool bForceReset=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327504)

<a id="sym-1302082"></a>

## UColorInputDeviceProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 198 · prototype

```
FInputDeviceProperty * UColorInputDeviceProperty::GetInternalDeviceProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327505)

<a id="sym-1302083"></a>

## UColorInputDeviceCurveProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 250 · prototype

```
void UColorInputDeviceCurveProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327506)

<a id="sym-1302084"></a>

## UColorInputDeviceCurveProperty::ResetDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 251 · prototype

```
void UColorInputDeviceCurveProperty::ResetDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,bool bForceReset=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327507)

<a id="sym-1302085"></a>

## UColorInputDeviceCurveProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 252 · prototype

```
FInputDeviceProperty * UColorInputDeviceCurveProperty::GetInternalDeviceProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327508)

<a id="sym-1302086"></a>

## UColorInputDeviceCurveProperty::RecalculateDuration

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 253 · prototype

```
float UColorInputDeviceCurveProperty::RecalculateDuration()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327509)

<a id="sym-1302087"></a>

## UInputDeviceTriggerEffect::GetInternalDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 296 · prototype

```
FInputDeviceProperty * UInputDeviceTriggerEffect::GetInternalDeviceProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327510)

<a id="sym-1302088"></a>

## UInputDeviceTriggerEffect::ResetDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 297 · prototype

```
void UInputDeviceTriggerEffect::ResetDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,bool bForceReset=false)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327511)

<a id="sym-1302089"></a>

## UInputDeviceTriggerEffect::ApplyDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 298 · prototype

```
void UInputDeviceTriggerEffect::ApplyDeviceProperty(const FPlatformUserId UserId,const FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327512)

<a id="sym-1302090"></a>

## UInputDeviceTriggerFeedbackProperty::UInputDeviceTriggerFeedbackProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 339 · prototype

```
UInputDeviceTriggerFeedbackProperty::UInputDeviceTriggerFeedbackProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327513)

<a id="sym-1302091"></a>

## UInputDeviceTriggerFeedbackProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 341 · prototype

```
void UInputDeviceTriggerFeedbackProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327516)

<a id="sym-1302092"></a>

## UInputDeviceTriggerFeedbackProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 342 · prototype

```
FInputDeviceProperty * UInputDeviceTriggerFeedbackProperty::GetInternalDeviceProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327517)

<a id="sym-1302093"></a>

## UInputDeviceTriggerFeedbackProperty::RecalculateDuration

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 343 · prototype

```
float UInputDeviceTriggerFeedbackProperty::RecalculateDuration()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327518)

<a id="sym-1302094"></a>

## UInputDeviceTriggerFeedbackProperty::GetPositionValue

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 355 · prototype

```
int32 UInputDeviceTriggerFeedbackProperty::GetPositionValue(const FDeviceTriggerFeedbackData * Data,const float Duration) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327514)

<a id="sym-1302095"></a>

## UInputDeviceTriggerFeedbackProperty::GetStrengthValue

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 356 · prototype

```
int32 UInputDeviceTriggerFeedbackProperty::GetStrengthValue(const FDeviceTriggerFeedbackData * Data,const float Duration) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327515)

<a id="sym-1302096"></a>

## UInputDeviceTriggerResistanceProperty::UInputDeviceTriggerResistanceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 398 · prototype

```
UInputDeviceTriggerResistanceProperty::UInputDeviceTriggerResistanceProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327519)

<a id="sym-1302097"></a>

## UInputDeviceTriggerResistanceProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 400 · prototype

```
void UInputDeviceTriggerResistanceProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327520)

<a id="sym-1302098"></a>

## UInputDeviceTriggerResistanceProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 401 · prototype

```
FInputDeviceProperty * UInputDeviceTriggerResistanceProperty::GetInternalDeviceProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327521)

<a id="sym-1302099"></a>

## UInputDeviceTriggerVibrationProperty::UInputDeviceTriggerVibrationProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 455 · prototype

```
UInputDeviceTriggerVibrationProperty::UInputDeviceTriggerVibrationProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327522)

<a id="sym-1302100"></a>

## UInputDeviceTriggerVibrationProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 457 · prototype

```
void UInputDeviceTriggerVibrationProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327523)

<a id="sym-1302101"></a>

## UInputDeviceTriggerVibrationProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 458 · prototype

```
FInputDeviceProperty * UInputDeviceTriggerVibrationProperty::GetInternalDeviceProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327524)

<a id="sym-1302102"></a>

## UInputDeviceTriggerVibrationProperty::RecalculateDuration

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 459 · prototype

```
float UInputDeviceTriggerVibrationProperty::RecalculateDuration()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327525)

<a id="sym-1302103"></a>

## UInputDeviceTriggerVibrationProperty::GetTriggerPositionValue

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 470 · prototype

```
int32 UInputDeviceTriggerVibrationProperty::GetTriggerPositionValue(const FDeviceTriggerTriggerVibrationData * Data,const float Duration) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327527)

<a id="sym-1302104"></a>

## UInputDeviceTriggerVibrationProperty::GetVibrationFrequencyValue

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 471 · prototype

```
int32 UInputDeviceTriggerVibrationProperty::GetVibrationFrequencyValue(const FDeviceTriggerTriggerVibrationData * Data,const float Duration) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327528)

<a id="sym-1302105"></a>

## UInputDeviceTriggerVibrationProperty::GetVibrationAmplitudeValue

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 472 · prototype

```
int32 UInputDeviceTriggerVibrationProperty::GetVibrationAmplitudeValue(const FDeviceTriggerTriggerVibrationData * Data,const float Duration) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327529)

<a id="sym-1302106"></a>

## FAudioBasedVibrationData::FAudioBasedVibrationData

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 489 · prototype

```
FAudioBasedVibrationData::FAudioBasedVibrationData()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327530)

<a id="sym-1302107"></a>

## UInputDeviceAudioBasedVibrationProperty::EvaluateDeviceProperty_Implementation

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 507 · prototype

```
void UInputDeviceAudioBasedVibrationProperty::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327531)

<a id="sym-1302108"></a>

## UInputDeviceAudioBasedVibrationProperty::ApplyDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 508 · prototype

```
void UInputDeviceAudioBasedVibrationProperty::ApplyDeviceProperty(const FPlatformUserId UserId,const FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327532)

<a id="sym-1302109"></a>

## UInputDeviceAudioBasedVibrationProperty::GetInternalDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 509 · prototype

```
FInputDeviceProperty * UInputDeviceAudioBasedVibrationProperty::GetInternalDeviceProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327533)

<a id="sym-1302110"></a>

## UInputDeviceAudioBasedVibrationProperty::RecalculateDuration

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 510 · prototype

```
float UInputDeviceAudioBasedVibrationProperty::RecalculateDuration()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327534)

<a id="sym-1302111"></a>

## UInputDeviceAudioBasedVibrationProperty::GetRelevantData

Source/Runtime/Engine/Classes/GameFramework/InputDeviceProperties.h, строка 522 · prototype

```
const FAudioBasedVibrationData * UInputDeviceAudioBasedVibrationProperty::GetRelevantData(const FPlatformUserId UserId,const FInputDeviceId DeviceId) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327535)

Комментарий исходника

```
Returns the data that is relevant to the current input device
```

<a id="sym-1302112"></a>

## FInputDevicePropertyHandle::FInputDevicePropertyHandle

Source/Runtime/Engine/Classes/GameFramework/InputDevicePropertyHandle.h, строка 15 · prototype

```
FInputDevicePropertyHandle::FInputDevicePropertyHandle()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327536)

<a id="sym-1302113"></a>

## FInputDevicePropertyHandle::~FInputDevicePropertyHandle

Source/Runtime/Engine/Classes/GameFramework/InputDevicePropertyHandle.h, строка 16 · prototype

```
FInputDevicePropertyHandle::~FInputDevicePropertyHandle()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1302114"></a>

## FInputDevicePropertyHandle::IsValid

Source/Runtime/Engine/Classes/GameFramework/InputDevicePropertyHandle.h, строка 19 · prototype

```
bool FInputDevicePropertyHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327543)

Комментарий исходника

```
Returns true if this handle is valid
```

<a id="sym-1302115"></a>

## FInputDevicePropertyHandle::GetTypeHash

Source/Runtime/Engine/Classes/GameFramework/InputDevicePropertyHandle.h, строка 24 · prototype

```
uint32 FInputDevicePropertyHandle::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327540)

<a id="sym-1302116"></a>

## FInputDevicePropertyHandle::operator ==

Source/Runtime/Engine/Classes/GameFramework/InputDevicePropertyHandle.h, строка 28 · prototype

```
bool FInputDevicePropertyHandle::operator ==(const FInputDevicePropertyHandle & Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327538)

<a id="sym-1302117"></a>

## FInputDevicePropertyHandle::operator !=

Source/Runtime/Engine/Classes/GameFramework/InputDevicePropertyHandle.h, строка 29 · prototype

```
bool FInputDevicePropertyHandle::operator !=(const FInputDevicePropertyHandle & Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327539)

<a id="sym-1302118"></a>

## FInputDevicePropertyHandle::ToString

Source/Runtime/Engine/Classes/GameFramework/InputDevicePropertyHandle.h, строка 31 · prototype

```
FString FInputDevicePropertyHandle::ToString() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327542)

<a id="sym-1302119"></a>

## FInputDevicePropertyHandle::FInputDevicePropertyHandle

Source/Runtime/Engine/Classes/GameFramework/InputDevicePropertyHandle.h, строка 36 · prototype

```
FInputDevicePropertyHandle::FInputDevicePropertyHandle(uint32 InternalID)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327537)

Комментарий исходника

```
Private constructor because we don't want any other users to make a valid device property handle.
```

<a id="sym-1302120"></a>

## FInputDevicePropertyHandle::AcquireValidHandle

Source/Runtime/Engine/Classes/GameFramework/InputDevicePropertyHandle.h, строка 39 · prototype

```
FInputDevicePropertyHandle FInputDevicePropertyHandle::AcquireValidHandle()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327544)

Комментарий исходника

```
Static function to get a unique device handle.
```

<a id="sym-1302121"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInputDeviceProperties,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1302122"></a>

## FActivateDevicePropertyParams::FActivateDevicePropertyParams

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 22 · prototype

```
FActivateDevicePropertyParams::FActivateDevicePropertyParams()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327560)

<a id="sym-1302123"></a>

## FActiveDeviceProperty::FActiveDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 59 · prototype

```
FActiveDeviceProperty::FActiveDeviceProperty()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327554)

<a id="sym-1302124"></a>

## FActiveDeviceProperty::operator ==

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 66 · prototype

```
bool FActiveDeviceProperty::operator ==(const FActiveDeviceProperty & Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327558)

<a id="sym-1302125"></a>

## FActiveDeviceProperty::operator !=

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 67 · prototype

```
bool FActiveDeviceProperty::operator !=(const FActiveDeviceProperty & Other) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327559)

<a id="sym-1302126"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 112 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FHardwareInputDeviceChanged,const FPlatformUserId,UserId,const FInputDeviceId,DeviceId)
```

Явное объявление · строки 112–112

```
Объявляет многоадресный делегат. Аргументы объявления — (FHardwareInputDeviceChanged,const FPlatformUserId,UserId,const FInputDeviceId,DeviceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1302127"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 115 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FHardwareInputDeviceChangedNative,FPlatformUserId,FInputDeviceId)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FHardwareInputDeviceChangedNative,FPlatformUserId,FInputDeviceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1302128"></a>

## UInputDeviceSubsystem::Get

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 133 · prototype

```
UInputDeviceSubsystem * UInputDeviceSubsystem::Get()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327561)

Комментарий исходника

```
Returns a pointer to the Input Device Engine Subsystem if it is available.
```

<a id="sym-1302129"></a>

## UInputDeviceSubsystem::Initialize

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 136 · prototype

```
void UInputDeviceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327562)

Комментарий исходника

```
~ Begin UEngineSubsystem interface
```

<a id="sym-1302130"></a>

## UInputDeviceSubsystem::Deinitialize

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 137 · prototype

```
void UInputDeviceSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327563)

<a id="sym-1302131"></a>

## UInputDeviceSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 138 · prototype

```
bool UInputDeviceSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327564)

<a id="sym-1302132"></a>

## UInputDeviceSubsystem::GetTickableGameObjectWorld

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 142 · prototype

```
UWorld * UInputDeviceSubsystem::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327565)

Комментарий исходника

```
~ Begin FTickableGameObject interface
```

<a id="sym-1302133"></a>

## UInputDeviceSubsystem::GetTickableTickType

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 143 · prototype

```
ETickableTickType UInputDeviceSubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327566)

<a id="sym-1302134"></a>

## UInputDeviceSubsystem::IsTickable

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 144 · prototype

```
bool UInputDeviceSubsystem::IsTickable() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327567)

<a id="sym-1302135"></a>

## UInputDeviceSubsystem::IsTickableInEditor

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 145 · prototype

```
bool UInputDeviceSubsystem::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327568)

<a id="sym-1302136"></a>

## UInputDeviceSubsystem::GetStatId

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 146 · prototype

```
TStatId UInputDeviceSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327569)

<a id="sym-1302137"></a>

## UInputDeviceSubsystem::Tick

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 147 · prototype

```
void UInputDeviceSubsystem::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327570)

<a id="sym-1302138"></a>

## UInputDeviceSubsystem::ActivateDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 156 · prototype

```
FInputDevicePropertyHandle UInputDeviceSubsystem::ActivateDeviceProperty(UInputDeviceProperty * Property,const FActivateDevicePropertyParams & Params)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327571)

Комментарий исходника

```
Starts tracking the given device property as an "Active" property. This means that the property will be evaluted and applied to its platform user

NOTE: This does NOT make a new instance of the given property. If you pass in the same object before it is completely
evaluated, then you see undesired effects.
```

<a id="sym-1302139"></a>

## UInputDeviceSubsystem::ActivateDevicePropertyOfClass

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 160 · prototype

```
FInputDevicePropertyHandle UInputDeviceSubsystem::ActivateDevicePropertyOfClass(TSubclassOf<UInputDeviceProperty> PropertyClass,const FActivateDevicePropertyParams & Params)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327573)

Комментарий исходника

```
Spawn a new instance of the given device property class and activate it.
```

<a id="sym-1302140"></a>

## UInputDeviceSubsystem::GetActiveDeviceProperty

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 164 · prototype

```
UInputDeviceProperty * UInputDeviceSubsystem::GetActiveDeviceProperty(const FInputDevicePropertyHandle Handle) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327574)

Комментарий исходника

```
Returns a pointer to the active input device property with the given handle. Returns null if the property doesn't exist
```

<a id="sym-1302141"></a>

## UInputDeviceSubsystem::IsPropertyActive

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 168 · prototype

```
bool UInputDeviceSubsystem::IsPropertyActive(const FInputDevicePropertyHandle Handle) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327575)

Комментарий исходника

```
Returns true if the property associated with the given handle is currently active, and it is not pending removal
```

<a id="sym-1302142"></a>

## UInputDeviceSubsystem::RemoveDevicePropertyByHandle

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 178 · prototype

```
void UInputDeviceSubsystem::RemoveDevicePropertyByHandle(const FInputDevicePropertyHandle HandleToRemove)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327576)

Комментарий исходника

```
Remove a single device property based on it's handle

@param FInputDevicePropertyHandle		Device property handle to be removed	

@return								The number of removed device properties.
```

<a id="sym-1302143"></a>

## UInputDeviceSubsystem::RemoveDevicePropertyHandles

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 188 · prototype

```
void UInputDeviceSubsystem::RemoveDevicePropertyHandles(const TSet<FInputDevicePropertyHandle> & HandlesToRemove)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327577)

Комментарий исходника

```
Remove a set of device properties based on their handles. 

@param HandlesToRemove	The set of device property handles to remove

@return					The number of removed device properties
```

<a id="sym-1302144"></a>

## UInputDeviceSubsystem::RemoveAllDeviceProperties

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 192 · prototype

```
void UInputDeviceSubsystem::RemoveAllDeviceProperties()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327578)

Комментарий исходника

```
Removes all the current Input Device Properties that are active, regardless of the Platform User
```

<a id="sym-1302145"></a>

## UInputDeviceSubsystem::GetMostRecentlyUsedHardwareDevice

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 196 · prototype

```
FHardwareDeviceIdentifier UInputDeviceSubsystem::GetMostRecentlyUsedHardwareDevice(const FPlatformUserId InUserId) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327579)

Комментарий исходника

```
Gets the most recently used hardware input device for the given platform user
```

<a id="sym-1302146"></a>

## UInputDeviceSubsystem::GetMostRecentlyUsedInputDeviceId

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 207 · prototype

```
FInputDeviceId UInputDeviceSubsystem::GetMostRecentlyUsedInputDeviceId(const FPlatformUserId InUserId,const EHardwareDevicePrimaryType OfType=EHardwareDevicePrimaryType::Unspecified) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327580)

Комментарий исходника

```
Returns the most recently used FInputDeviceId for the given platform user id.

This will be INPUTDEVICEID_NONE if there is no known device for the given user.

@param InUserId	The platform user to find the most recent device for
@param OfType	The type of input device to filter by. If unspecified, then the latest device regardless of its type will be returned.
```

<a id="sym-1302147"></a>

## UInputDeviceSubsystem::GetInputDeviceHardwareIdentifier

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 210 · prototype

```
FHardwareDeviceIdentifier UInputDeviceSubsystem::GetInputDeviceHardwareIdentifier(const FInputDeviceId InputDevice) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327582)

<a id="sym-1302148"></a>

## UInputDeviceSubsystem::GetLatestDeviceOfType

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 215 · prototype

```
FInputDeviceId UInputDeviceSubsystem::GetLatestDeviceOfType(const FPlatformUserId InUserId,const EHardwareDevicePrimaryType OfType) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327581)

Комментарий исходника

```
Returns the latest used input device for a specific type of hardware
```

<a id="sym-1302149"></a>

## UInputDeviceSubsystem::HandleDeviceConnectionChange

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 226 · prototype

```
void UInputDeviceSubsystem::HandleDeviceConnectionChange(EInputDeviceConnectionState NewState,FPlatformUserId User,FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327583)

<a id="sym-1302150"></a>

## UInputDeviceSubsystem::HandleInputDeviceDescriptorChanged

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 234 · prototype

```
void UInputDeviceSubsystem::HandleInputDeviceDescriptorChanged(const struct FInputDeviceDescriptor & Descriptor)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327584)

Комментарий исходника

```
Handler subscribed to FInputDeviceRegistry::OnInputDeviceDescriptorChanged. Routes a descriptor
change into SetMostRecentlyUsedHardwareDevice so OnInputHardwareDeviceChanged becomes the single
delegate gameplay code needs to subscribe to in order to be notified of device-identity changes
(initial connect, descriptor refresh as the platform layer finalizes hardware metadata, etc).
```

<a id="sym-1302151"></a>

## UInputDeviceSubsystem::SetMostRecentlyUsedHardwareDevice

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 237 · prototype

```
void UInputDeviceSubsystem::SetMostRecentlyUsedHardwareDevice(const FInputDeviceId InDeviceId,const FHardwareDeviceIdentifier & InHardwareId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327585)

Комментарий исходника

```
Set the most recently used hardware device from the input processor
```

<a id="sym-1302152"></a>

## UInputDeviceSubsystem::OnPrePIEStarted

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 242 · prototype

```
void UInputDeviceSubsystem::OnPrePIEStarted(bool bSimulating)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327586)

<a id="sym-1302153"></a>

## UInputDeviceSubsystem::OnPIEPaused

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 243 · prototype

```
void UInputDeviceSubsystem::OnPIEPaused(bool bSimulating)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327587)

<a id="sym-1302154"></a>

## UInputDeviceSubsystem::OnPIEResumed

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 244 · prototype

```
void UInputDeviceSubsystem::OnPIEResumed(bool bSimulating)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327588)

<a id="sym-1302155"></a>

## UInputDeviceSubsystem::OnPIEStopped

Source/Runtime/Engine/Classes/GameFramework/InputDeviceSubsystem.h, строка 245 · prototype

```
void UInputDeviceSubsystem::OnPIEStopped(bool bSimulating)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327589)

<a id="sym-1302156"></a>

## UInputSettings::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 236 · prototype

```
void UInputSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359601)

<a id="sym-1302157"></a>

## UInputSettings::PostReloadConfig

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 239 · prototype

```
void UInputSettings::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359600)

<a id="sym-1302158"></a>

## UInputSettings::RemoveInvalidKeys

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 241 · prototype

```
void UInputSettings::RemoveInvalidKeys()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359596)

<a id="sym-1302159"></a>

## UInputSettings::PostInitProperties

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 243 · prototype

```
void UInputSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359597)

<a id="sym-1302160"></a>

## UInputSettings::GetInputSettings

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 248 · prototype

```
UInputSettings * UInputSettings::GetInputSettings()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359603)

Комментарий исходника

```
Returns the game local input settings (action mappings, axis mappings, etc...)
```

<a id="sym-1302161"></a>

## UInputSettings::AddActionMapping

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 252 · prototype

```
void UInputSettings::AddActionMapping(const FInputActionKeyMapping & KeyMapping,bool bForceRebuildKeymaps=true)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359604)

Комментарий исходника

```
Programmatically add an action mapping to the project defaults
```

<a id="sym-1302162"></a>

## UInputSettings::GetActionMappingByName

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 255 · prototype

```
void UInputSettings::GetActionMappingByName(const FName InActionName,TArray<FInputActionKeyMapping> & OutMappings) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359605)

<a id="sym-1302163"></a>

## UInputSettings::RemoveActionMapping

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 259 · prototype

```
void UInputSettings::RemoveActionMapping(const FInputActionKeyMapping & KeyMapping,bool bForceRebuildKeymaps=true)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359606)

Комментарий исходника

```
Programmatically remove an action mapping to the project defaults
```

<a id="sym-1302164"></a>

## UInputSettings::AddAxisMapping

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 263 · prototype

```
void UInputSettings::AddAxisMapping(const FInputAxisKeyMapping & KeyMapping,bool bForceRebuildKeymaps=true)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359607)

Комментарий исходника

```
Programmatically add an axis mapping to the project defaults
```

<a id="sym-1302165"></a>

## UInputSettings::GetAxisMappingByName

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 267 · prototype

```
void UInputSettings::GetAxisMappingByName(const FName InAxisName,TArray<FInputAxisKeyMapping> & OutMappings) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359608)

Комментарий исходника

```
Retrieve all axis mappings by a certain name.
```

<a id="sym-1302166"></a>

## UInputSettings::RemoveAxisMapping

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 271 · prototype

```
void UInputSettings::RemoveAxisMapping(const FInputAxisKeyMapping & KeyMapping,bool bForceRebuildKeymaps=true)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359609)

Комментарий исходника

```
Programmatically remove an axis mapping to the project defaults
```

<a id="sym-1302167"></a>

## UInputSettings::GetAllActionAndAxisNames

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 283 · prototype

```
const TArray<FName> & UInputSettings::GetAllActionAndAxisNames()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359614)

Комментарий исходника

```
Returns all known legacy action and axis names that is useful for
properties that you want a drop down selection of the available names
on a UPROPERTY
i.e.

meta=(GetOptions="Engine.InputSettings.GetAllActionAndAxisNames")
```

<a id="sym-1302168"></a>

## UInputSettings::SaveKeyMappings

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 288 · prototype

```
void UInputSettings::SaveKeyMappings()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359602)

Комментарий исходника

```
Flush the current mapping values to the config file
```

<a id="sym-1302169"></a>

## UInputSettings::GetActionNames

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 292 · prototype

```
void UInputSettings::GetActionNames(TArray<FName> & ActionNames) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359610)

Комментарий исходника

```
Populate a list of all defined action names
```

<a id="sym-1302170"></a>

## UInputSettings::IsActionMappingDeprecated

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 294 · prototype

```
bool UInputSettings::IsActionMappingDeprecated(const FName ActionName) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359611)

<a id="sym-1302171"></a>

## UInputSettings::SetActionMappingDeprecated

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 295 · prototype

```
void UInputSettings::SetActionMappingDeprecated(const FName ActionName,const bool bIsDeprecated)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359612)

<a id="sym-1302172"></a>

## UInputSettings::GetAxisNames

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 299 · prototype

```
void UInputSettings::GetAxisNames(TArray<FName> & AxisNames) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359613)

Комментарий исходника

```
Populate a list of all defined axis names
```

<a id="sym-1302173"></a>

## UInputSettings::ForceRebuildKeymaps

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 303 · prototype

```
void UInputSettings::ForceRebuildKeymaps()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359615)

Комментарий исходника

```
When changes are made to the default mappings, push those changes out to PlayerInput key maps
```

<a id="sym-1302174"></a>

## UInputSettings::GetUniqueActionName

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 306 · prototype

```
FName UInputSettings::GetUniqueActionName(const FName BaseActionMappingName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359616)

Комментарий исходника

```
Finds unique action name based on existing action names
```

<a id="sym-1302175"></a>

## UInputSettings::GetUniqueAxisName

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 308 · prototype

```
FName UInputSettings::GetUniqueAxisName(const FName BaseAxisMappingName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359617)

Комментарий исходника

```
Finds unique axis name based on existing action names
```

<a id="sym-1302176"></a>

## UInputSettings::AddActionMapping

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 311 · prototype

```
void UInputSettings::AddActionMapping(FInputActionKeyMapping & NewMapping)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359618)

Комментарий исходника

```
Append new mapping to existing list
```

<a id="sym-1302177"></a>

## UInputSettings::AddAxisMapping

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 313 · prototype

```
void UInputSettings::AddAxisMapping(FInputAxisKeyMapping & NewMapping)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359619)

Комментарий исходника

```
Append new mapping to existing list
```

<a id="sym-1302178"></a>

## UInputSettings::GetActionMappings

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 316 · prototype

```
const TArray<FInputActionKeyMapping> & UInputSettings::GetActionMappings() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359620)

Комментарий исходника

```
Ask for all the action mappings
```

<a id="sym-1302179"></a>

## UInputSettings::GetAxisMappings

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 318 · prototype

```
const TArray<FInputAxisKeyMapping> & UInputSettings::GetAxisMappings() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359621)

Комментарий исходника

```
Ask for all the axis mappings
```

<a id="sym-1302180"></a>

## UInputSettings::GetSpeechMappings

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 323 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FInputActionSpeechMapping> & UInputSettings::GetSpeechMappings() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359622)

<a id="sym-1302181"></a>

## UInputSettings::DoesActionExist

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 327 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UInputSettings::DoesActionExist(const FName InActionName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359627)

Комментарий исходника

```
Finds unique action name based on existing action names
```

<a id="sym-1302182"></a>

## UInputSettings::DoesAxisExist

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 329 · prototype

```
bool UInputSettings::DoesAxisExist(const FName InAxisName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359628)

Комментарий исходника

```
Finds unique axis name based on existing action names
```

<a id="sym-1302183"></a>

## UInputSettings::DoesSpeechExist

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 333 · prototype

```
bool UInputSettings::DoesSpeechExist(const FName InSpeechName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359629)

Комментарий исходника

```
Finds unique speech name based on existing speech names
```

<a id="sym-1302184"></a>

## UInputSettings::GetActionMappingsPropertyName

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 337 · prototype

```
const FName UInputSettings::GetActionMappingsPropertyName()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359630)

Комментарий исходника

```
Get the member name for the details panel
```

<a id="sym-1302185"></a>

## UInputSettings::GetAxisMappingsPropertyName

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 339 · prototype

```
const FName UInputSettings::GetAxisMappingsPropertyName()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359631)

Комментарий исходника

```
Get the member name for the details panel
```

<a id="sym-1302186"></a>

## UInputSettings::GetDefaultPlayerInputClass

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 342 · prototype

```
UClass * UInputSettings::GetDefaultPlayerInputClass()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359632)

Комментарий исходника

```
Class accessors
```

<a id="sym-1302187"></a>

## UInputSettings::GetDefaultInputComponentClass

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 343 · prototype

```
UClass * UInputSettings::GetDefaultInputComponentClass()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359633)

<a id="sym-1302188"></a>

## UInputSettings::SetDefaultPlayerInputClass

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 350 · prototype

```
void UInputSettings::SetDefaultPlayerInputClass(TSubclassOf<UPlayerInput> NewDefaultPlayerInputClass)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359634)

Комментарий исходника

```
Set the default player input class.

@param NewDefaultPlayerInputClass The new class to use.
```

<a id="sym-1302189"></a>

## UInputSettings::SetDefaultInputComponentClass

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 357 · prototype

```
void UInputSettings::SetDefaultInputComponentClass(TSubclassOf<UInputComponent> NewDefaultInputComponentClass)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359635)

Комментарий исходника

```
Set the default input component class.

@param NewDefaultInputComponentClass The new class to use.
```

<a id="sym-1302190"></a>

## UInputSettings::PopulateAxisConfigs

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 360 · prototype

```
void UInputSettings::PopulateAxisConfigs()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359598)

<a id="sym-1302191"></a>

## UInputSettings::AddInternationalConsoleKey

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 361 · prototype

```
void UInputSettings::AddInternationalConsoleKey()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359599)

<a id="sym-1302192"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 435 · prototype

```
ENUM_CLASS_FLAGS(EHardwareDeviceSupportedFeatures::Type)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1302193"></a>

## FHardwareDeviceIdentifier::FHardwareDeviceIdentifier

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 470 · prototype

```
FHardwareDeviceIdentifier::FHardwareDeviceIdentifier()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359636)

<a id="sym-1302194"></a>

## FHardwareDeviceIdentifier::FHardwareDeviceIdentifier

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 472 · prototype

```
FHardwareDeviceIdentifier::FHardwareDeviceIdentifier(const FName InClassName,const FName InHardwareDeviceIdentifier,EHardwareDevicePrimaryType InPrimaryType=EHardwareDevicePrimaryType::Unspecified,EHardwareDeviceSupportedFeatures::Type Flags=EHardwareDeviceSupportedFeatures::Unspecified)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359637)

<a id="sym-1302195"></a>

## FHardwareDeviceIdentifier::HasAnySupportedFeatures

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 501 · prototype

```
bool FHardwareDeviceIdentifier::HasAnySupportedFeatures(const EHardwareDeviceSupportedFeatures::Type FlagsToCheck) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359640)

Комментарий исходника

```
Returns true if this hardware device has ANY of the given supported feature flags
```

<a id="sym-1302196"></a>

## FHardwareDeviceIdentifier::HasAllSupportedFeatures

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 504 · prototype

```
bool FHardwareDeviceIdentifier::HasAllSupportedFeatures(const EHardwareDeviceSupportedFeatures::Type FlagsToCheck) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359641)

Комментарий исходника

```
Returns true if this hardware device has ALL of the given supported feature flags
```

<a id="sym-1302197"></a>

## FHardwareDeviceIdentifier::IsValid

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 507 · prototype

```
bool FHardwareDeviceIdentifier::IsValid() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359642)

Комментарий исходника

```
Returns true if this hardware device Identifier has valid names
```

<a id="sym-1302198"></a>

## FHardwareDeviceIdentifier::ToString

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 513 · prototype

```
FString FHardwareDeviceIdentifier::ToString() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359643)

Комментарий исходника

```
Returns a string containing the Input Class Name and HardwareDeviceIdentifier properties
concatenated together.
```

<a id="sym-1302199"></a>

## FHardwareDeviceIdentifier::operator ==

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 527 · prototype

```
bool FHardwareDeviceIdentifier::operator ==(const FHardwareDeviceIdentifier & Other) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359644)

<a id="sym-1302200"></a>

## FHardwareDeviceIdentifier::operator !=

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 528 · prototype

```
bool FHardwareDeviceIdentifier::operator !=(const FHardwareDeviceIdentifier & Other) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359645)

<a id="sym-1302201"></a>

## UInputPlatformSettings::UInputPlatformSettings

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 542 · prototype

```
UInputPlatformSettings::UInputPlatformSettings()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359646)

<a id="sym-1302202"></a>

## UInputPlatformSettings::Get

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 544 · prototype

```
UInputPlatformSettings * UInputPlatformSettings::Get()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359647)

<a id="sym-1302203"></a>

## UInputPlatformSettings::GetAllHardwareDeviceNames

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 559 · prototype

```
const TArray<FName> & UInputPlatformSettings::GetAllHardwareDeviceNames()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359653)

Комментарий исходника

```
Returns an array of Hardware device names from every registered platform ini.
For use in the editor so that you can get a list of all known input devices and 
make device-specific options. For example, you can map any data type to a specific input 
device

UPROPERTY(EditAnywhere, BlueprintReadOnly, meta=(GetOptions="Engine.InputPlatformSettings.GetAllHardwareDeviceNames"))
TMap<FString, UFooData> DeviceSpecificMap;

and the editor will make a nice drop down for you with all the current options that are in the settings.
```

<a id="sym-1302204"></a>

## UInputPlatformSettings::GetAllHardwareDeviceIdentifiers

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 566 · prototype

```
TArray<FHardwareDeviceIdentifier> UInputPlatformSettings::GetAllHardwareDeviceIdentifiers()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359654)

Комментарий исходника

```
Returns all FHardwareDeviceIdentifier types known across all platform configurations.
Unlike GetAllHardwareDeviceNames, this returns the full structs (including InputClassName
and PrimaryDeviceType) so callers can build descriptors for device simulation.
```

<a id="sym-1302205"></a>

## UInputPlatformSettings::GetHardwareDeviceForClassName

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 571 · prototype

```
const FHardwareDeviceIdentifier * UInputPlatformSettings::GetHardwareDeviceForClassName(const FName InHardwareDeviceIdentifier) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359648)

Комментарий исходника

```
Returns the first matching FHardwareDeviceIdentifier that has the given HardwareDeviceIdentifier.
```

<a id="sym-1302206"></a>

## UInputPlatformSettings::AddHardwareDeviceIdentifier

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 574 · prototype

```
void UInputPlatformSettings::AddHardwareDeviceIdentifier(const FHardwareDeviceIdentifier & InHardwareDevice)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359650)

Комментарий исходника

```
Add the given hardware device identifier to this platform's settings.
```

<a id="sym-1302207"></a>

## UInputPlatformSettings::GetHardwareDevices

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 577 · prototype

```
const TArray<FHardwareDeviceIdentifier> & UInputPlatformSettings::GetHardwareDevices() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359651)

Комментарий исходника

```
Returns an array of all Hardware Device Identifiers known to this platform
```

<a id="sym-1302208"></a>

## UInputPlatformSettings::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/GameFramework/InputSettings.h, строка 650 · prototype

```
void UInputPlatformSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359652)

<a id="sym-1302209"></a>

## AKillZVolume::ActorEnteredVolume

Source/Runtime/Engine/Classes/GameFramework/KillZVolume.h, строка 22 · prototype

```
void AKillZVolume::ActorEnteredVolume(class AActor * Other)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330006)

Комментарий исходника

```
Begin PhysicsVolume Interface
```

<a id="sym-1302210"></a>

## UDEPRECATED_LightWeightInstanceBlueprintFunctionLibrary::CreateNewLightWeightInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceBlueprintFunctionLibrary.h, строка 19 · prototype

```
FActorInstanceHandle UDEPRECATED_LightWeightInstanceBlueprintFunctionLibrary::CreateNewLightWeightInstance(UClass * ActorClass,FTransform Transform,UDataLayerInstance * Layer,UWorld * World)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332330)

Комментарий исходника

```
Returns a handle to a new light weight instance that represents an object of type ActorClass
```

<a id="sym-1302211"></a>

## UDEPRECATED_LightWeightInstanceBlueprintFunctionLibrary::ConvertActorToLightWeightInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceBlueprintFunctionLibrary.h, строка 23 · prototype

```
FActorInstanceHandle UDEPRECATED_LightWeightInstanceBlueprintFunctionLibrary::ConvertActorToLightWeightInstance(AActor * Actor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332331)

Комментарий исходника

```
Returns a handle to the light weight representation and destroys Actor if successful; Returns a handle to Actor otherwise
```

<a id="sym-1302212"></a>

## ADEPRECATED_LightWeightInstanceManager::~ADEPRECATED_LightWeightInstanceManager

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 40 · prototype

```
ADEPRECATED_LightWeightInstanceManager::~ADEPRECATED_LightWeightInstanceManager()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332333)

<a id="sym-1302213"></a>

## ADEPRECATED_LightWeightInstanceManager::Tick

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 42 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332335)

<a id="sym-1302214"></a>

## ADEPRECATED_LightWeightInstanceManager::GetLocation

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 45 · prototype

```
FVector ADEPRECATED_LightWeightInstanceManager::GetLocation(const FActorInstanceHandle & Handle) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332356)

Комментарий исходника

```
Returns the location of the instance specified by Handle
```

<a id="sym-1302215"></a>

## ADEPRECATED_LightWeightInstanceManager::GetRotation

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 48 · prototype

```
FRotator ADEPRECATED_LightWeightInstanceManager::GetRotation(const FActorInstanceHandle & Handle) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332357)

Комментарий исходника

```
Returns the rotation of the instance specified by Handle
```

<a id="sym-1302216"></a>

## ADEPRECATED_LightWeightInstanceManager::GetName

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 51 · prototype

```
FString ADEPRECATED_LightWeightInstanceManager::GetName(const FActorInstanceHandle & Handle) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332359)

Комментарий исходника

```
Returns the name of the instance specified by Handle
```

<a id="sym-1302217"></a>

## ADEPRECATED_LightWeightInstanceManager::DoesRepresentClass

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 54 · prototype

```
bool ADEPRECATED_LightWeightInstanceManager::DoesRepresentClass(const UClass * OtherClass) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332360)

Комментарий исходника

```
Returns true if this manager stores instances that can be turned into full weight objects of class OtherClass
```

<a id="sym-1302218"></a>

## ADEPRECATED_LightWeightInstanceManager::DoesAcceptClass

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 57 · prototype

```
bool ADEPRECATED_LightWeightInstanceManager::DoesAcceptClass(const UClass * OtherClass) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332361)

Комментарий исходника

```
Returns true if this manager is capable of representing objects of type OtherClass
```

<a id="sym-1302219"></a>

## ADEPRECATED_LightWeightInstanceManager::GetAcceptedClass

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 60 · prototype

```
UClass * ADEPRECATED_LightWeightInstanceManager::GetAcceptedClass() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332363)

Комментарий исходника

```
Returns the base class of types that this can manage
```

<a id="sym-1302220"></a>

## ADEPRECATED_LightWeightInstanceManager::SetRepresentedClass

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 63 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::SetRepresentedClass(UClass * ActorClass)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332334)

Комментарий исходника

```
Sets the specific class that this manages
```

<a id="sym-1302221"></a>

## ADEPRECATED_LightWeightInstanceManager::FindIndexForActor

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 66 · prototype

```
int32 ADEPRECATED_LightWeightInstanceManager::FindIndexForActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332342)

Комментарий исходника

```
Returns the index of the light weight instance associated with InActor if one exists; otherwise we return INDEX_NONE
```

<a id="sym-1302222"></a>

## ADEPRECATED_LightWeightInstanceManager::ConvertActorToLightWeightInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 69 · prototype

```
FActorInstanceHandle ADEPRECATED_LightWeightInstanceManager::ConvertActorToLightWeightInstance(AActor * InActor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332343)

Комментарий исходника

```
Returns a handle to a light weight instance representing the same object as InActor and calls destroy on InActor if successful.
```

<a id="sym-1302223"></a>

## ADEPRECATED_LightWeightInstanceManager::GetGridSize

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 72 · prototype

```
int32 ADEPRECATED_LightWeightInstanceManager::GetGridSize() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332347)

Комментарий исходника

```
LWI grid size to use for this manager.
```

<a id="sym-1302224"></a>

## ADEPRECATED_LightWeightInstanceManager::ConvertPositionToCoord

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 75 · prototype

```
FInt32Vector3 ADEPRECATED_LightWeightInstanceManager::ConvertPositionToCoord(const FVector & InPosition) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332348)

Комментарий исходника

```
Helper that converts a position (world space) into a coordinate for the LWI grid.
```

<a id="sym-1302225"></a>

## ADEPRECATED_LightWeightInstanceManager::ConvertPositionToGridBounds

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 78 · prototype

```
FBox ADEPRECATED_LightWeightInstanceManager::ConvertPositionToGridBounds(const FVector & InPosition) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332349)

Комментарий исходника

```
Helper that retrieve the world space bounds of the LWI grid cell encompassing the provided coordinate.
```

<a id="sym-1302226"></a>

## ADEPRECATED_LightWeightInstanceManager::HasAnyValidInstancesOrManagedActors

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 80 · prototype

```
bool ADEPRECATED_LightWeightInstanceManager::HasAnyValidInstancesOrManagedActors() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332369)

<a id="sym-1302227"></a>

## ADEPRECATED_LightWeightInstanceManager::ConvertCollisionIndexToInstanceIndex

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 83 · prototype

```
int32 ADEPRECATED_LightWeightInstanceManager::ConvertCollisionIndexToInstanceIndex(int32 InIndex,const UPrimitiveComponent * RelevantComponent) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332346)

Комментарий исходника

```
IActorInstanceManagerInterface begin
```

<a id="sym-1302228"></a>

## ADEPRECATED_LightWeightInstanceManager::FindActor

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 84 · prototype

```
AActor * ADEPRECATED_LightWeightInstanceManager::FindActor(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332336)

<a id="sym-1302229"></a>

## ADEPRECATED_LightWeightInstanceManager::FindOrCreateActor

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 85 · prototype

```
AActor * ADEPRECATED_LightWeightInstanceManager::FindOrCreateActor(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332337)

<a id="sym-1302230"></a>

## ADEPRECATED_LightWeightInstanceManager::GetRepresentedClass

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 86 · function

```
UClass * ADEPRECATED_LightWeightInstanceManager::GetRepresentedClass(const int32 InstanceIndex) const
```

Возвращает результат GetRepresentedClassInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает GetRepresentedClassInternal()
```

<a id="sym-1302231"></a>

## ADEPRECATED_LightWeightInstanceManager::GetLevelForInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 87 · function

```
ULevel * ADEPRECATED_LightWeightInstanceManager::GetLevelForInstance(const int32 InstanceIndex) const
```

Возвращает результат GetLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает GetLevel()
```

<a id="sym-1302232"></a>

## ADEPRECATED_LightWeightInstanceManager::GetTransform

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 88 · prototype

```
FTransform ADEPRECATED_LightWeightInstanceManager::GetTransform(const FActorInstanceHandle & Handle) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332358)

<a id="sym-1302233"></a>

## ADEPRECATED_LightWeightInstanceManager::GetRepresentedClassInternal

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 92 · prototype

```
UClass * ADEPRECATED_LightWeightInstanceManager::GetRepresentedClassInternal() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332362)

<a id="sym-1302234"></a>

## ADEPRECATED_LightWeightInstanceManager::ConvertInstanceToActor

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 95 · prototype

```
AActor * ADEPRECATED_LightWeightInstanceManager::ConvertInstanceToActor(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332338)

Комментарий исходника

```
Creates an actor to replace the instance specified by Handle
```

<a id="sym-1302235"></a>

## ADEPRECATED_LightWeightInstanceManager::AddNewInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 97 · prototype

```
int32 ADEPRECATED_LightWeightInstanceManager::AddNewInstance(FLWIData * InitData)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332364)

<a id="sym-1302236"></a>

## ADEPRECATED_LightWeightInstanceManager::AddNewInstanceAt

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 101 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::AddNewInstanceAt(FLWIData * InitData,int32 Index)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332365)

Комментарий исходника

```
Adds a new instance at the specified index. This function should only be called by AddNewInstance.
Provided to allow subclasses to update their per instance data
```

<a id="sym-1302237"></a>

## ADEPRECATED_LightWeightInstanceManager::RemoveInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 104 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::RemoveInstance(int32 Index)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332368)

Комментарий исходника

```
Removes the instance
```

<a id="sym-1302238"></a>

## ADEPRECATED_LightWeightInstanceManager::IsIndexValid

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 107 · prototype

```
bool ADEPRECATED_LightWeightInstanceManager::IsIndexValid(int32 Index) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332354)

Комментарий исходника

```
Returns true if we have current information for an instance at Index
```

<a id="sym-1302239"></a>

## ADEPRECATED_LightWeightInstanceManager::FindActorForHandle

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 110 · prototype

```
bool ADEPRECATED_LightWeightInstanceManager::FindActorForHandle(const FActorInstanceHandle & Handle) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332355)

Комментарий исходника

```
Checks if we already have an actor for this handle. If an actor already exists we set the Actor variable on Handle and return true.
```

<a id="sym-1302240"></a>

## ADEPRECATED_LightWeightInstanceManager::SetSpawnParameters

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 113 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::SetSpawnParameters(FActorSpawnParameters & SpawnParams)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332350)

Комментарий исходника

```
Sets the parameters for actor spawning.
```

<a id="sym-1302241"></a>

## ADEPRECATED_LightWeightInstanceManager::GetActorClassToSpawn

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 116 · prototype

```
UClass * ADEPRECATED_LightWeightInstanceManager::GetActorClassToSpawn(const FActorInstanceHandle & Handle) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332351)

Комментарий исходника

```
Returns the class to use when spawning a new actor
```

<a id="sym-1302242"></a>

## ADEPRECATED_LightWeightInstanceManager::PreSpawnInitialization

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 119 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::PreSpawnInitialization(const FActorInstanceHandle & Handle,AActor * SpawnedActor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332352)

Комментарий исходника

```
Called after actor construction but before other systems see this actor spawn
```

<a id="sym-1302243"></a>

## ADEPRECATED_LightWeightInstanceManager::PostActorSpawn

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 122 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::PostActorSpawn(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332353)

Комментарий исходника

```
Called after spawning a new actor from a light weight instance
```

<a id="sym-1302244"></a>

## ADEPRECATED_LightWeightInstanceManager::OnSpawnedActorDestroyed

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 125 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::OnSpawnedActorDestroyed(AActor * DestroyedActor,const int32 DestroyedActorInstanceIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332341)

Комментарий исходника

```
Called after a spawned actor is destroyed
```

<a id="sym-1302245"></a>

## ADEPRECATED_LightWeightInstanceManager::ConvertInternalIndexToHandleIndex

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 128 · function

```
int32 ADEPRECATED_LightWeightInstanceManager::ConvertInternalIndexToHandleIndex(int32 InInternalIndex) const
```

AST · строки 128–128

```
128 Возвращает InInternalIndex
```

<a id="sym-1302246"></a>

## ADEPRECATED_LightWeightInstanceManager::ConvertHandleIndexToInternalIndex

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 129 · function

```
int32 ADEPRECATED_LightWeightInstanceManager::ConvertHandleIndexToInternalIndex(int32 InHandleIndex) const
```

AST · строки 129–129

```
129 Возвращает InHandleIndex
```

<a id="sym-1302247"></a>

## ADEPRECATED_LightWeightInstanceManager::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 137 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332370)

<a id="sym-1302248"></a>

## ADEPRECATED_LightWeightInstanceManager::OnSpawnedActorDestroyed

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 141 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::OnSpawnedActorDestroyed(AActor * DestroyedActor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332340)

<a id="sym-1302249"></a>

## ADEPRECATED_LightWeightInstanceManager::OnRep_Transforms

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 162 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::OnRep_Transforms()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332371)

<a id="sym-1302250"></a>

## ADEPRECATED_LightWeightInstanceManager::GrowDataArrays

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 169 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::GrowDataArrays()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332366)

Комментарий исходника

```
Increases the size of all of our data arrays to NewSize
```

<a id="sym-1302251"></a>

## ADEPRECATED_LightWeightInstanceManager::UpdateDataAtIndex

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 172 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::UpdateDataAtIndex(FLWIData * InData,int32 Index)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332367)

Комментарий исходника

```
Populates the data array entries at Index with the data stored in InData;
```

<a id="sym-1302252"></a>

## ADEPRECATED_LightWeightInstanceManager::AllocateInitData

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 175 · prototype

```
FLWIData * ADEPRECATED_LightWeightInstanceManager::AllocateInitData() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332344)

Комментарий исходника

```
Allocates the appropriate subclass of FLWIData to initialize instances for this manager. The caller is responsible for freeing the memory when they are finished.
```

<a id="sym-1302253"></a>

## ADEPRECATED_LightWeightInstanceManager::SetDataFromActor

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 178 · prototype

```
bool ADEPRECATED_LightWeightInstanceManager::SetDataFromActor(FLWIData * InData,AActor * InActor) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332345)

Комментарий исходника

```
Gathers info from InActor and stores it in InData. Returns true if the relevant data was successfully copied.
```

<a id="sym-1302254"></a>

## ADEPRECATED_LightWeightInstanceManager::PostEditChangeProperty

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceManager.h, строка 202 · prototype

```
void ADEPRECATED_LightWeightInstanceManager::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332372)

<a id="sym-1302255"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 12 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(FActorInstanceHandle,FOnActorReady,FActorInstanceHandle,InHandle)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FActorInstanceHandle,FOnActorReady,FActorInstanceHandle,InHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-1302256"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::SetRepresentedClass

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 19 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::SetRepresentedClass(UClass * ActorClass)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332375)

<a id="sym-1302257"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::SetStaticMeshFromActor

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 22 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::SetStaticMeshFromActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332387)

Комментарий исходника

```
Sets the static mesh to use based on the info contained in InActor
```

<a id="sym-1302258"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::ClearStaticMesh

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 25 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::ClearStaticMesh()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332389)

Комментарий исходника

```
Clears the static mesh used for rendering instances
```

<a id="sym-1302259"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::ConvertCollisionIndexToInstanceIndex

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 27 · prototype

```
int32 ADEPRECATED_LightWeightInstanceStaticMeshManager::ConvertCollisionIndexToInstanceIndex(int32 InIndex,const UPrimitiveComponent * RelevantComponent) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332376)

<a id="sym-1302260"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::AddNewInstanceAt

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 30 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::AddNewInstanceAt(FLWIData * InitData,int32 Index)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332377)

<a id="sym-1302261"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::RemoveInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 31 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::RemoveInstance(int32 Index)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332378)

<a id="sym-1302262"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::AddInstanceToRendering

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 33 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::AddInstanceToRendering(int32 DataIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332379)

<a id="sym-1302263"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::RemoveInstanceFromRendering

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 34 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::RemoveInstanceFromRendering(int32 DataIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332380)

<a id="sym-1302264"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::PostRemoveInstanceFromRendering

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 36 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::PostRemoveInstanceFromRendering()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332381)

<a id="sym-1302265"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::SetInstancedStaticMeshParams

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 39 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::SetInstancedStaticMeshParams()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332386)

Комментарий исходника

```
sets the parameters on the instanced static mesh component
```

<a id="sym-1302266"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::OnStaticMeshSet

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 42 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::OnStaticMeshSet()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332388)

Комментарий исходника

```
Called when we set the static mesh
```

<a id="sym-1302267"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::OnRep_Transforms

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 44 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::OnRep_Transforms()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332384)

<a id="sym-1302268"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::PostActorSpawn

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 46 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::PostActorSpawn(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332385)

<a id="sym-1302269"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 50 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332382)

<a id="sym-1302270"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::PostLoad

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 53 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::PostLoad()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332374)

<a id="sym-1302271"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::GetSMInstanceDisplayName

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 59 · prototype

```
FText ADEPRECATED_LightWeightInstanceStaticMeshManager::GetSMInstanceDisplayName(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332390)

Комментарий исходника

```
~ ISMInstanceManager interface
```

<a id="sym-1302272"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::GetSMInstanceTooltip

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 60 · prototype

```
FText ADEPRECATED_LightWeightInstanceStaticMeshManager::GetSMInstanceTooltip(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332391)

<a id="sym-1302273"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::CanEditSMInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 61 · prototype

```
bool ADEPRECATED_LightWeightInstanceStaticMeshManager::CanEditSMInstance(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332392)

<a id="sym-1302274"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::CanMoveSMInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 62 · prototype

```
bool ADEPRECATED_LightWeightInstanceStaticMeshManager::CanMoveSMInstance(const FSMInstanceId & InstanceId,const ETypedElementWorldType InWorldType) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332393)

<a id="sym-1302275"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::GetSMInstanceTransform

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 63 · prototype

```
bool ADEPRECATED_LightWeightInstanceStaticMeshManager::GetSMInstanceTransform(const FSMInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332394)

<a id="sym-1302276"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::SetSMInstanceTransform

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 64 · prototype

```
bool ADEPRECATED_LightWeightInstanceStaticMeshManager::SetSMInstanceTransform(const FSMInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332395)

<a id="sym-1302277"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::NotifySMInstanceMovementStarted

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 65 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::NotifySMInstanceMovementStarted(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332396)

<a id="sym-1302278"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::NotifySMInstanceMovementOngoing

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 66 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::NotifySMInstanceMovementOngoing(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332397)

<a id="sym-1302279"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::NotifySMInstanceMovementEnded

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 67 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::NotifySMInstanceMovementEnded(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332398)

<a id="sym-1302280"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::NotifySMInstanceSelectionChanged

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 68 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::NotifySMInstanceSelectionChanged(const FSMInstanceId & InstanceId,const bool bIsSelected)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332399)

<a id="sym-1302281"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::DeleteSMInstances

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 69 · prototype

```
bool ADEPRECATED_LightWeightInstanceStaticMeshManager::DeleteSMInstances(TArrayView<const FSMInstanceId> InstanceIds)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332400)

<a id="sym-1302282"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::DuplicateSMInstances

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 70 · prototype

```
bool ADEPRECATED_LightWeightInstanceStaticMeshManager::DuplicateSMInstances(TArrayView<const FSMInstanceId> InstanceIds,TArray<FSMInstanceId> & OutNewInstanceIds)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332401)

<a id="sym-1302283"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::DuplicateLWIInstances

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 72 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::DuplicateLWIInstances(TArrayView<const int32> DataIndices,TArray<int32> & OutNewDataIndices)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332402)

<a id="sym-1302284"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::GetLWIDataIndices

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 73 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::GetLWIDataIndices(TArrayView<const FSMInstanceId> InstanceIds,TArray<int32> & OutDataIndices) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332403)

<a id="sym-1302285"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::ConvertInternalIndexToHandleIndex

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 75 · prototype

```
int32 ADEPRECATED_LightWeightInstanceStaticMeshManager::ConvertInternalIndexToHandleIndex(int32 InternalIndex) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332404)

<a id="sym-1302286"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::ConvertHandleIndexToInternalIndex

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 76 · prototype

```
int32 ADEPRECATED_LightWeightInstanceStaticMeshManager::ConvertHandleIndexToInternalIndex(int32 HandleIndex) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332405)

<a id="sym-1302287"></a>

## ADEPRECATED_LightWeightInstanceStaticMeshManager::OnRep_StaticMesh

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceStaticMeshManager.h, строка 83 · prototype

```
void ADEPRECATED_LightWeightInstanceStaticMeshManager::OnRep_StaticMesh()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332383)

<a id="sym-1302288"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLightWeightInstance,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1302289"></a>

## FLightWeightInstanceSubsystem::Get

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 17 · function

```
FLightWeightInstanceSubsystem & FLightWeightInstanceSubsystem::Get()
```

Границы Ctags · строки 17–24

```
19 Объявляет — static TSharedPtr<FLightWeightInstanceSubsystem, ESPMode::ThreadSafe> LWISubsystemSingleton = [] { return MakeShareable(new FLightWeightInstanceSubsystem()); }();
23 Возвращает *LWISubsystemSingleton
```

<a id="sym-1302290"></a>

## FLightWeightInstanceSubsystem::Get::__anon9df7ac6b0102

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 20 · function

```
FLightWeightInstanceSubsystem::Get::__anon9df7ac6b0102
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — []
21 Возвращает MakeShareable(new FLightWeightInstanceSubsystem())
```

<a id="sym-1302291"></a>

## FLightWeightInstanceSubsystem::FLightWeightInstanceSubsystem

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 26 · prototype

```
FLightWeightInstanceSubsystem::FLightWeightInstanceSubsystem()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332407)

<a id="sym-1302292"></a>

## FLightWeightInstanceSubsystem::~FLightWeightInstanceSubsystem

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 27 · prototype

```
FLightWeightInstanceSubsystem::~FLightWeightInstanceSubsystem()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332410)

<a id="sym-1302293"></a>

## FLightWeightInstanceSubsystem::FindLightWeightInstanceManager

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 30 · prototype

```
ADEPRECATED_LightWeightInstanceManager * FLightWeightInstanceSubsystem::FindLightWeightInstanceManager(const FActorInstanceHandle & Handle) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332415)

Комментарий исходника

```
Returns the instance manager that handles the given handle
```

<a id="sym-1302294"></a>

## FLightWeightInstanceSubsystem::FindLightWeightInstanceManager

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 33 · prototype

```
ADEPRECATED_LightWeightInstanceManager * FLightWeightInstanceSubsystem::FindLightWeightInstanceManager(UClass & ActorClass,UWorld & World,const FVector & InPos,const UDataLayerInstance * DataLayer=nullptr) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332416)

Комментарий исходника

```
Returns the instance manager that handles actors of type ActorClass in level Level
```

<a id="sym-1302295"></a>

## FLightWeightInstanceSubsystem::FindOrAddLightWeightInstanceManager

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 36 · prototype

```
ADEPRECATED_LightWeightInstanceManager * FLightWeightInstanceSubsystem::FindOrAddLightWeightInstanceManager(UClass & ActorClass,UWorld & World,const FVector & InPos,const UDataLayerInstance * DataLayer=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332417)

Комментарий исходника

```
Returns the instance manager that handles instances of type Class that live in Level
```

<a id="sym-1302296"></a>

## FLightWeightInstanceSubsystem::GetActor_NoCreate

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 39 · prototype

```
AActor * FLightWeightInstanceSubsystem::GetActor_NoCreate(const FActorInstanceHandle & Handle) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332419)

Комментарий исходника

```
Returns the actor specified by Handle if it exists. Returns nullptr if it doesn't
```

<a id="sym-1302297"></a>

## FLightWeightInstanceSubsystem::GetActorClass

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 42 · prototype

```
UClass * FLightWeightInstanceSubsystem::GetActorClass(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332420)

Комментарий исходника

```
Returns the class of the actor specified by Handle.
```

<a id="sym-1302298"></a>

## FLightWeightInstanceSubsystem::GetLocation

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 44 · prototype

```
FVector FLightWeightInstanceSubsystem::GetLocation(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332421)

<a id="sym-1302299"></a>

## FLightWeightInstanceSubsystem::GetName

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 46 · prototype

```
FString FLightWeightInstanceSubsystem::GetName(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332422)

<a id="sym-1302300"></a>

## FLightWeightInstanceSubsystem::GetLevel

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 48 · prototype

```
ULevel * FLightWeightInstanceSubsystem::GetLevel(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332423)

<a id="sym-1302301"></a>

## FLightWeightInstanceSubsystem::IsInLevel

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 51 · prototype

```
bool FLightWeightInstanceSubsystem::IsInLevel(const FActorInstanceHandle & Handle,const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332424)

Комментарий исходника

```
Returns true if the object represented by Handle is in InLevel
```

<a id="sym-1302302"></a>

## FLightWeightInstanceSubsystem::CreateNewLightWeightInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 54 · prototype

```
FActorInstanceHandle FLightWeightInstanceSubsystem::CreateNewLightWeightInstance(UClass * ActorClass,FLWIData * InitData,UDataLayerInstance * Layer,UWorld * World)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332425)

Комментарий исходника

```
Returns a handle to a new light weight instance that represents an object of type ActorClass
```

<a id="sym-1302303"></a>

## FLightWeightInstanceSubsystem::DeleteInstance

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 57 · prototype

```
void FLightWeightInstanceSubsystem::DeleteInstance(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332426)

Комментарий исходника

```
deletes the instance identified by Handle
```

<a id="sym-1302304"></a>

## FLightWeightInstanceSubsystem::AddManager

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 60 · prototype

```
bool FLightWeightInstanceSubsystem::AddManager(ADEPRECATED_LightWeightInstanceManager * Manager)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332413)

Комментарий исходника

```
Add a manager to the subsystem, thread safe.
```

<a id="sym-1302305"></a>

## FLightWeightInstanceSubsystem::RemoveManager

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 63 · prototype

```
bool FLightWeightInstanceSubsystem::RemoveManager(ADEPRECATED_LightWeightInstanceManager * Manager)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332414)

Комментарий исходника

```
Remove a manager from the subsystem, thread safe.
```

<a id="sym-1302306"></a>

## FLightWeightInstanceSubsystem::FindBestInstanceManagerClass

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 67 · prototype

```
UClass * FLightWeightInstanceSubsystem::FindBestInstanceManagerClass(const UClass * ActorClass)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332418)

Комментарий исходника

```
Returns the class of the instance manager best suited to support instances of type ActorClass
```

<a id="sym-1302307"></a>

## FLightWeightInstanceSubsystem::GetManagerIndex

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 70 · prototype

```
int32 FLightWeightInstanceSubsystem::GetManagerIndex(const ADEPRECATED_LightWeightInstanceManager * Manager) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332411)

Комментарий исходника

```
Returns the index associated with Manager
```

<a id="sym-1302308"></a>

## FLightWeightInstanceSubsystem::GetManagerAt

Source/Runtime/Engine/Classes/GameFramework/LightWeightInstanceSubsystem.h, строка 73 · prototype

```
const ADEPRECATED_LightWeightInstanceManager * FLightWeightInstanceSubsystem::GetManagerAt(int32 Index) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332412)

Комментарий исходника

```
Returns the light weight instance manager at index Index
```

<a id="sym-1302309"></a>

## FClientReceiveData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/LocalMessage.h, строка 30 · prototype

```
FClientReceiveData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

Комментарий исходника

```
always need to be here
```

<a id="sym-1302310"></a>

## FClientReceiveData::FClientReceiveData

Source/Runtime/Engine/Classes/GameFramework/LocalMessage.h, строка 53 · prototype

```
FClientReceiveData::FClientReceiveData()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332457)

<a id="sym-1302311"></a>

## ULocalMessage::ClientReceive

Source/Runtime/Engine/Classes/GameFramework/LocalMessage.h, строка 61 · prototype

```
void ULocalMessage::ClientReceive(const FClientReceiveData & ClientData) const
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1302312"></a>

## UMovementComponent::GetPlaneConstraintNormalFromAxisSetting

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 123 · prototype

```
FVector UMovementComponent::GetPlaneConstraintNormalFromAxisSetting(EPlaneConstraintAxisSetting AxisSetting) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321416)

Комментарий исходника

```
Helper to compute the plane constraint axis from the current setting.

@param  AxisSetting Setting to use when computing the axis.
@return Plane constraint axis/normal.
```

<a id="sym-1302313"></a>

## UMovementComponent::TickComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 199 · prototype

```
void UMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321400)

Комментарий исходника

```
~ Begin ActorComponent Interface
```

<a id="sym-1302314"></a>

## UMovementComponent::RegisterComponentTickFunctions

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 200 · prototype

```
void UMovementComponent::RegisterComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321398)

<a id="sym-1302315"></a>

## UMovementComponent::PostLoad

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 201 · prototype

```
void UMovementComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321402)

<a id="sym-1302316"></a>

## UMovementComponent::Deactivate

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 202 · prototype

```
void UMovementComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321403)

<a id="sym-1302317"></a>

## UMovementComponent::Serialize

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 203 · prototype

```
void UMovementComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321401)

<a id="sym-1302318"></a>

## UMovementComponent::InitializeComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 206 · prototype

```
void UMovementComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321396)

Комментарий исходника

```
Overridden to auto-register the updated component if it starts NULL, and we can find a root component on our owner.
```

<a id="sym-1302319"></a>

## UMovementComponent::OnRegister

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 209 · prototype

```
void UMovementComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321397)

Комментарий исходника

```
Overridden to update component properties that should be updated while being edited.
```

<a id="sym-1302320"></a>

## UMovementComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 213 · prototype

```
void UMovementComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321404)

<a id="sym-1302321"></a>

## UMovementComponent::PhysicsLockedAxisSettingChanged

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 214 · prototype

```
void UMovementComponent::PhysicsLockedAxisSettingChanged()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321405)

<a id="sym-1302322"></a>

## UMovementComponent::GetGravityZ

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 221 · prototype

```
float UMovementComponent::GetGravityZ() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321410)

Комментарий исходника

```
Returns gravity that affects this component
```

<a id="sym-1302323"></a>

## UMovementComponent::GetMaxSpeed

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 225 · prototype

```
float UMovementComponent::GetMaxSpeed() const
```

[Разбор связанной реализации](symbols-1303.md#sym-1302364)

Комментарий исходника

```
Returns maximum speed of component in current movement mode.
```

<a id="sym-1302324"></a>

## UMovementComponent::IsExceedingMaxSpeed

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 233 · prototype

```
bool UMovementComponent::IsExceedingMaxSpeed(float MaxSpeed) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321415)

Комментарий исходника

```
Returns true if the current velocity is exceeding the given max speed (usually the result of GetMaxSpeed()), within a small error tolerance.
Note that under normal circumstances updates cause by acceleration will not cause this to be true, however external forces or changes in the max speed limit
can cause the max speed to be violated.
```

<a id="sym-1302325"></a>

## UMovementComponent::StopMovementImmediately

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 237 · prototype

```
void UMovementComponent::StopMovementImmediately()
```

[Разбор связанной реализации](symbols-1303.md#sym-1302365)

Комментарий исходника

```
Stops movement immediately (zeroes velocity, usually zeros acceleration for components with acceleration).
```

<a id="sym-1302326"></a>

## UMovementComponent::ShouldSkipUpdate

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 244 · prototype

```
bool UMovementComponent::ShouldSkipUpdate(float DeltaTime) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321409)

Комментарий исходника

```
Possibly skip update if moved component is not rendered or can't move.
@param DeltaTime @todo this parameter is not used in the function.
@return true if component movement update should be skipped
```

<a id="sym-1302327"></a>

## UMovementComponent::GetPhysicsVolume

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 248 · prototype

```
APhysicsVolume * UMovementComponent::GetPhysicsVolume() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321407)

Комментарий исходника

```
Returns the PhysicsVolume this MovementComponent is using, or the world's default physics volume if none. *
```

<a id="sym-1302328"></a>

## UMovementComponent::PhysicsVolumeChanged

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 252 · prototype

```
void UMovementComponent::PhysicsVolumeChanged(class APhysicsVolume * NewVolume)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321406)

Комментарий исходника

```
Delegate when PhysicsVolume of UpdatedComponent has been changed *
```

<a id="sym-1302329"></a>

## UMovementComponent::SetUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 256 · prototype

```
void UMovementComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321395)

Комментарий исходника

```
Assign the component we move and update.
```

<a id="sym-1302330"></a>

## UMovementComponent::IsInWater

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 259 · prototype

```
bool UMovementComponent::IsInWater() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321408)

Комментарий исходника

```
Returns true if it's in PhysicsVolume with water flag *
```

<a id="sym-1302331"></a>

## UMovementComponent::UpdateTickRegistration

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 262 · prototype

```
void UMovementComponent::UpdateTickRegistration()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321399)

Комментарий исходника

```
Update tick registration state, determined by bAutoUpdateTickRegistration. Called by SetUpdatedComponent.
```

<a id="sym-1302332"></a>

## UMovementComponent::HandleImpact

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 272 · prototype

```
void UMovementComponent::HandleImpact(const FHitResult & Hit,float TimeSlice=0.f,const FVector & MoveDelta=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321411)

Комментарий исходника

```
Called for Blocking impact
@param Hit: Describes the collision.
@param TimeSlice: Time period for the simulation that produced this hit.  Useful for
	  putting Hit.Time in context.  Can be zero in certain situations where it's not appropriate, 
	  be sure to handle that.
@param MoveDelta: Attempted move that resulted in the hit.
```

<a id="sym-1302333"></a>

## UMovementComponent::UpdateComponentVelocity

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 275 · prototype

```
void UMovementComponent::UpdateComponentVelocity()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321412)

Комментарий исходника

```
Update ComponentVelocity of UpdatedComponent. This needs to be called by derived classes at the end of an update whenever Velocity has changed.
```

<a id="sym-1302334"></a>

## UMovementComponent::InitCollisionParams

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 278 · prototype

```
void UMovementComponent::InitCollisionParams(FCollisionQueryParams & OutParams,FCollisionResponseParams & OutResponseParam) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321413)

Комментарий исходника

```
Initialize collision params appropriately based on our collision settings. Use this before any Line, Overlap, or Sweep tests.
```

<a id="sym-1302335"></a>

## UMovementComponent::OverlapTest

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 281 · prototype

```
bool UMovementComponent::OverlapTest(const FVector & Location,const FQuat & RotationQuat,const ECollisionChannel CollisionChannel,const FCollisionShape & CollisionShape,const AActor * IgnoreActor) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321414)

Комментарий исходника

```
Return true if the given collision shape overlaps other geometry at the given location and rotation. The collision params are set by InitCollisionParams().
```

<a id="sym-1302336"></a>

## UMovementComponent::MoveUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 290 · prototype

```
bool UMovementComponent::MoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * OutHit=NULL,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1303.md#sym-1302368)

Комментарий исходника

```
Moves our UpdatedComponent by the given Delta, and sets rotation to NewRotation. Respects the plane constraint, if enabled.
@note This simply calls the virtual MoveUpdatedComponentImpl() which can be overridden to implement custom behavior.
@note The overload taking rotation as an FQuat is slightly faster than the version using FRotator (which will be converted to an FQuat).
@note The 'Teleport' flag is currently always treated as 'None' (not teleporting) when used in an active FScopedMovementUpdate.
@return True if some movement occurred, false if no movement occurred. Result of any impact will be stored in OutHit.
```

<a id="sym-1302337"></a>

## UMovementComponent::MoveUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 291 · prototype

```
bool UMovementComponent::MoveUpdatedComponent(const FVector & Delta,const FRotator & NewRotation,bool bSweep,FHitResult * OutHit=NULL,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1303.md#sym-1302369)

<a id="sym-1302338"></a>

## UMovementComponent::MoveUpdatedComponentImpl

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 295 · prototype

```
bool UMovementComponent::MoveUpdatedComponentImpl(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * OutHit=NULL,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321428)

<a id="sym-1302339"></a>

## UMovementComponent::K2_MoveUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 305 · prototype

```
bool UMovementComponent::K2_MoveUpdatedComponent(FVector Delta,FRotator NewRotation,FHitResult & OutHit,bool bSweep=true,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321429)

Комментарий исходника

```
Moves our UpdatedComponent by the given Delta, and sets rotation to NewRotation.
Respects the plane constraint, if enabled.
@return True if some movement occurred, false if no movement occurred. Result of any impact will be stored in OutHit.
```

<a id="sym-1302340"></a>

## UMovementComponent::SafeMoveUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 316 · prototype

```
bool UMovementComponent::SafeMoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321430)

Комментарий исходника

```
Calls MoveUpdatedComponent(), handling initial penetrations by calling ResolvePenetration().
If this adjustment succeeds, the original movement will be attempted again.
@note The overload taking rotation as an FQuat is slightly faster than the version using FRotator (which will be converted to an FQuat).
@note The 'Teleport' flag is currently always treated as 'None' (not teleporting) when used in an active FScopedMovementUpdate.
@note When overriding, it is recommended to either call super or at least maintain the intended operation that includes resolving initial penetration.
@note Also when overriding, make sure to include `using UMovementComponent::SafeMoveUpdatedComponent` next to the declaration. The FRotator version will be hidden otherwise and cause compilation issues when invoked.
@return result of the final MoveUpdatedComponent() call.
```

<a id="sym-1302341"></a>

## UMovementComponent::SafeMoveUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 317 · prototype

```
bool UMovementComponent::SafeMoveUpdatedComponent(const FVector & Delta,const FRotator & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1303.md#sym-1302367)

<a id="sym-1302342"></a>

## UMovementComponent::GetPenetrationAdjustment

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 324 · prototype

```
FVector UMovementComponent::GetPenetrationAdjustment(const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321431)

Комментарий исходника

```
Calculate a movement adjustment to try to move out of a penetration from a failed move.
@param Hit the result of the failed move
@return The adjustment to use after a failed move, or a zero vector if no attempt should be made.
```

<a id="sym-1302343"></a>

## UMovementComponent::ResolvePenetration

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 334 · prototype

```
bool UMovementComponent::ResolvePenetration(const FVector & Adjustment,const FHitResult & Hit,const FQuat & NewRotation)
```

[Разбор связанной реализации](symbols-1303.md#sym-1302370)

Комментарий исходника

```
Try to move out of penetration in an object after a failed move. This function should respect the plane constraint if applicable.
@note This simply calls the virtual ResolvePenetrationImpl() which can be overridden to implement custom behavior.
@note The overload taking rotation as an FQuat is slightly faster than the version using FRotator (which will be converted to an FQuat)..
@param Adjustment	The requested adjustment, usually from GetPenetrationAdjustment()
@param Hit			The result of the failed move
@return True if the adjustment was successful and the original move should be retried, or false if no repeated attempt should be made.
```

<a id="sym-1302344"></a>

## UMovementComponent::ResolvePenetration

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 335 · prototype

```
bool UMovementComponent::ResolvePenetration(const FVector & Adjustment,const FHitResult & Hit,const FRotator & NewRotation)
```

[Разбор связанной реализации](symbols-1303.md#sym-1302371)

<a id="sym-1302345"></a>

## UMovementComponent::ResolvePenetrationImpl

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 339 · prototype

```
bool UMovementComponent::ResolvePenetrationImpl(const FVector & Adjustment,const FHitResult & Hit,const FQuat & NewRotation)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321432)

<a id="sym-1302346"></a>

## UMovementComponent::ComputeSlideVector

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 350 · prototype

```
FVector UMovementComponent::ComputeSlideVector(const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321433)

Комментарий исходника

```
Compute a vector to slide along a surface, given an attempted move, time, and normal.
@param Delta:	Attempted move.
@param Time:		Amount of move to apply (between 0 and 1).
@param Normal:	Normal opposed to movement. Not necessarily equal to Hit.Normal.
@param Hit:		HitResult of the move that resulted in the slide.
```

<a id="sym-1302347"></a>

## UMovementComponent::SlideAlongSurface

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 362 · prototype

```
float UMovementComponent::SlideAlongSurface(const FVector & Delta,float Time,const FVector & Normal,FHitResult & Hit,bool bHandleImpact=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321434)

Комментарий исходника

```
Slide smoothly along a surface, and slide away from multiple impacts using TwoWallAdjust if necessary. Calls HandleImpact for each surface hit, if requested.
Uses SafeMoveUpdatedComponent() for movement, and ComputeSlideVector() to determine the slide direction.
@param Delta:	Attempted movement vector.
@param Time:		Percent of Delta to apply (between 0 and 1). Usually equal to the remaining time after a collision: (1.0 - Hit.Time).
@param Normal:	Normal opposing movement, along which we will slide.
@param Hit:		[In] HitResult of the attempted move that resulted in the impact triggering the slide. [Out] HitResult of last attempted move.
@param bHandleImpact:	Whether to call HandleImpact on each hit.
@return The percentage of requested distance (Delta * Percent) actually applied (between 0 and 1). 0 if no movement occurred, non-zero if movement occurred.
```

<a id="sym-1302348"></a>

## UMovementComponent::TwoWallAdjust

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 371 · prototype

```
void UMovementComponent::TwoWallAdjust(FVector & Delta,const FHitResult & Hit,const FVector & OldHitNormal) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321435)

Комментарий исходника

```
Compute a movement direction when contacting two surfaces.
@param Delta:		[In] Amount of move attempted before impact. [Out] Computed adjustment based on impacts.
@param Hit:			Impact from last attempted move
@param OldHitNormal:	Normal of impact before last attempted move
@return Result in Delta that is the direction to move when contacting two surfaces.
```

<a id="sym-1302349"></a>

## UMovementComponent::AddRadialForce

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 381 · prototype

```
void UMovementComponent::AddRadialForce(const FVector & Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321436)

Комментарий исходника

```
Adds force from radial force components.
Intended to be overridden by subclasses; default implementation does nothing.
@param	Origin		The origin of the force
@param	Radius		The radius in which the force will be applied
@param	Strength	The strength of the force
@param	Falloff		The falloff from the force's origin
```

<a id="sym-1302350"></a>

## UMovementComponent::AddRadialImpulse

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 392 · prototype

```
void UMovementComponent::AddRadialImpulse(const FVector & Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff,bool bVelChange)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321437)

Комментарий исходника

```
Adds impulse from radial force components.
Intended to be overridden by subclasses; default implementation does nothing.
@param	Origin		The origin of the force
@param	Radius		The radius in which the force will be applied
@param	Strength	The strength of the force
@param	Falloff		The falloff from the force's origin
@param	bVelChange	If true, the Strength is taken as a change in velocity instead of an impulse (ie. mass will have no effect).
```

<a id="sym-1302351"></a>

## UMovementComponent::SetPlaneConstraintAxisSetting

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 401 · prototype

```
void UMovementComponent::SetPlaneConstraintAxisSetting(EPlaneConstraintAxisSetting NewAxisSetting)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321417)

Комментарий исходника

```
Set the plane constraint axis setting.
Changing this setting will modify the current value of PlaneConstraintNormal.

@param  NewAxisSetting New plane constraint axis setting.
```

<a id="sym-1302352"></a>

## UMovementComponent::GetPlaneConstraintAxisSetting

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 407 · prototype

```
EPlaneConstraintAxisSetting UMovementComponent::GetPlaneConstraintAxisSetting() const
```

[Разбор связанной реализации](symbols-1303.md#sym-1302366)

Комментарий исходника

```
Get the plane constraint axis setting.
```

<a id="sym-1302353"></a>

## UMovementComponent::SetPlaneConstraintNormal

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 416 · prototype

```
void UMovementComponent::SetPlaneConstraintNormal(FVector PlaneNormal)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321418)

Комментарий исходника

```
Sets the normal of the plane that constrains movement, enforced if the plane constraint is enabled.
Changing the normal automatically sets PlaneConstraintAxisSetting to "Custom".

@param PlaneNormal	The normal of the plane. If non-zero in length, it will be normalized.
```

<a id="sym-1302354"></a>

## UMovementComponent::SetPlaneConstraintFromVectors

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 420 · prototype

```
void UMovementComponent::SetPlaneConstraintFromVectors(FVector Forward,FVector Up)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321419)

Комментарий исходника

```
Uses the Forward and Up vectors to compute the plane that constrains movement, enforced if the plane constraint is enabled.
```

<a id="sym-1302355"></a>

## UMovementComponent::SetPlaneConstraintOrigin

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 424 · prototype

```
void UMovementComponent::SetPlaneConstraintOrigin(FVector PlaneOrigin)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321420)

Комментарий исходника

```
Sets the origin of the plane that constrains movement, enforced if the plane constraint is enabled.
```

<a id="sym-1302356"></a>

## UMovementComponent::SetPlaneConstraintEnabled

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 428 · prototype

```
void UMovementComponent::SetPlaneConstraintEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321421)

Комментарий исходника

```
Sets whether or not the plane constraint is enabled.
```

<a id="sym-1302357"></a>

## UMovementComponent::GetPlaneConstraintNormal

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 432 · prototype

```
const FVector & UMovementComponent::GetPlaneConstraintNormal() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321423)

Комментарий исходника

```
Returns the normal of the plane that constrains movement, enforced if the plane constraint is enabled.
```

<a id="sym-1302358"></a>

## UMovementComponent::GetPlaneConstraintOrigin

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 439 · prototype

```
const FVector & UMovementComponent::GetPlaneConstraintOrigin() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321422)

Комментарий исходника

```
Get the plane constraint origin. This defines the behavior of snapping a position to the plane, such as by SnapUpdatedComponentToPlane().
@return The origin of the plane that constrains movement, if the plane constraint is enabled.
```

<a id="sym-1302359"></a>

## UMovementComponent::ConstrainDirectionToPlane

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 446 · prototype

```
FVector UMovementComponent::ConstrainDirectionToPlane(FVector Direction) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321424)

Комментарий исходника

```
Constrain a direction vector to the plane constraint, if enabled.
@see SetPlaneConstraint
```

<a id="sym-1302360"></a>

## UMovementComponent::ConstrainLocationToPlane

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 450 · prototype

```
FVector UMovementComponent::ConstrainLocationToPlane(FVector Location) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321425)

Комментарий исходника

```
Constrain a position vector to the plane constraint, if enabled.
```

<a id="sym-1302361"></a>

## UMovementComponent::ConstrainNormalToPlane

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 454 · prototype

```
FVector UMovementComponent::ConstrainNormalToPlane(FVector Normal) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321426)

Комментарий исходника

```
Constrain a normal vector (of unit length) to the plane constraint, if enabled.
```

<a id="sym-1302362"></a>

## UMovementComponent::SnapUpdatedComponentToPlane

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 458 · prototype

```
void UMovementComponent::SnapUpdatedComponentToPlane()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321427)

Комментарий исходника

```
Snap the updated component to the plane constraint, if enabled.
```

<a id="sym-1302363"></a>

## UMovementComponent::OnTeleported

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 461 · function

```
void UMovementComponent::OnTeleported()
```

Границы Ctags · строки 461–461

```
461 Пустое тело функции.
```

<a id="sym-1302364"></a>

## UMovementComponent::GetMaxSpeed

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 468 · function

```
float UMovementComponent::GetMaxSpeed() const
```

AST · строки 468–471

```
470 Возвращает 0.f
```

<a id="sym-1302365"></a>

## UMovementComponent::StopMovementImmediately

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 473 · function

```
void UMovementComponent::StopMovementImmediately()
```

AST · строки 473–477

```
475 Записывает в Velocity значение FVector::ZeroVector
476 Вызывает UpdateComponentVelocity()
```

<a id="sym-1302366"></a>

## UMovementComponent::GetPlaneConstraintAxisSetting

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 479 · function

```
EPlaneConstraintAxisSetting UMovementComponent::GetPlaneConstraintAxisSetting() const
```

AST · строки 479–482

```
481 Возвращает PlaneConstraintAxisSetting
```

<a id="sym-1302367"></a>

## UMovementComponent::SafeMoveUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 484 · function

```
bool UMovementComponent::SafeMoveUpdatedComponent(const FVector & Delta,const FRotator & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport)
```

AST · строки 484–487

```
486 Возвращает SafeMoveUpdatedComponent(Delta, NewRotation.Quaternion(), bSweep, OutHit, Teleport)
```

<a id="sym-1302368"></a>

## UMovementComponent::MoveUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 489 · function

```
bool UMovementComponent::MoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * OutHit,ETeleportType Teleport)
```

Возвращает результат MoveUpdatedComponentImpl с аргументами Delta, NewRotation, bSweep, OutHit, Teleport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает MoveUpdatedComponentImpl(Delta, NewRotation, bSweep, OutHit, Teleport)
```

<a id="sym-1302369"></a>

## UMovementComponent::MoveUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 494 · function

```
bool UMovementComponent::MoveUpdatedComponent(const FVector & Delta,const FRotator & NewRotation,bool bSweep,FHitResult * OutHit,ETeleportType Teleport)
```

AST · строки 494–497

```
496 Возвращает MoveUpdatedComponentImpl(Delta, NewRotation.Quaternion(), bSweep, OutHit, Teleport)
```

<a id="sym-1302370"></a>

## UMovementComponent::ResolvePenetration

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 499 · function

```
bool UMovementComponent::ResolvePenetration(const FVector & Adjustment,const FHitResult & Hit,const FQuat & NewRotation)
```

Возвращает результат ResolvePenetrationImpl с аргументами Adjustment, Hit, NewRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает ResolvePenetrationImpl(Adjustment, Hit, NewRotation)
```

<a id="sym-1302371"></a>

## UMovementComponent::ResolvePenetration

Source/Runtime/Engine/Classes/GameFramework/MovementComponent.h, строка 504 · function

```
bool UMovementComponent::ResolvePenetration(const FVector & Adjustment,const FHitResult & Hit,const FRotator & NewRotation)
```

AST · строки 504–507

```
506 Возвращает ResolvePenetrationImpl(Adjustment, Hit, NewRotation.Quaternion())
```

<a id="sym-1302372"></a>

## IMovementInterface::GetMovementOwner

Source/Runtime/Engine/Classes/GameFramework/MovementInterface.h, строка 31 · prototype

```
UObject * IMovementInterface::GetMovementOwner() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302373"></a>

## IMovementInterface::GetUpdatedObject

Source/Runtime/Engine/Classes/GameFramework/MovementInterface.h, строка 38 · prototype

```
UObject * IMovementInterface::GetUpdatedObject() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302374"></a>

## IMovementInterface::GetVelocity

Source/Runtime/Engine/Classes/GameFramework/MovementInterface.h, строка 42 · prototype

```
FVector IMovementInterface::GetVelocity() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302375"></a>

## IMovementInterface::GetTransform

Source/Runtime/Engine/Classes/GameFramework/MovementInterface.h, строка 46 · prototype

```
FTransform IMovementInterface::GetTransform() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302376"></a>

## IMovementInterface::RequestStopMovement

Source/Runtime/Engine/Classes/GameFramework/MovementInterface.h, строка 52 · prototype

```
void IMovementInterface::RequestStopMovement()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302377"></a>

## UNavMovementComponent::GetOwnerAsObject

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 75 · function

```
UObject * UNavMovementComponent::GetOwnerAsObject() const
```

Возвращает результат GetOwner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает GetOwner()
```

<a id="sym-1302378"></a>

## UNavMovementComponent::GetUpdatedObject

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 78 · function

```
TObjectPtr<UObject> UNavMovementComponent::GetUpdatedObject() const
```

AST · строки 78–78

```
78 Возвращает UpdatedComponent
```

<a id="sym-1302379"></a>

## UNavMovementComponent::GetSimpleCollisionCylinder

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 81 · prototype

```
void UNavMovementComponent::GetSimpleCollisionCylinder(float & CollisionRadius,float & CollisionHalfHeight) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321447)

Комментарий исходника

```
Get axis-aligned cylinder around this actor, used for simple collision checks in nav movement
```

<a id="sym-1302380"></a>

## UNavMovementComponent::GetSimpleCollisionCylinderExtent

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 84 · prototype

```
FVector UNavMovementComponent::GetSimpleCollisionCylinderExtent() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321448)

Комментарий исходника

```
Returns collision extents vector for this object, based on GetSimpleCollisionCylinder.
```

<a id="sym-1302381"></a>

## UNavMovementComponent::GetForwardVector

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 87 · prototype

```
FVector UNavMovementComponent::GetForwardVector() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321449)

Комментарий исходника

```
Get forward vector of the object being driven by nav movement
```

<a id="sym-1302382"></a>

## UNavMovementComponent::GetVelocityForNavMovement

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 91 · function

```
FVector UNavMovementComponent::GetVelocityForNavMovement() const
```

AST · строки 91–91

```
91 Возвращает Velocity
```

<a id="sym-1302383"></a>

## UNavMovementComponent::GetMaxSpeedForNavMovement

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 93 · function

```
float UNavMovementComponent::GetMaxSpeedForNavMovement() const
```

Возвращает результат GetMaxSpeed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает GetMaxSpeed()
```

<a id="sym-1302384"></a>

## UNavMovementComponent::StopMovementImmediately

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 96 · prototype

```
void UNavMovementComponent::StopMovementImmediately()
```

[Разбор связанной реализации](symbols-1303.md#sym-1302423)

Комментарий исходника

```
Overridden to also call StopActiveMovement().
```

<a id="sym-1302385"></a>

## UNavMovementComponent::SetUpdateNavAgentWithOwnersCollisions

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 98 · prototype

```
void UNavMovementComponent::SetUpdateNavAgentWithOwnersCollisions(bool bUpdateWithOwner)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321450)

<a id="sym-1302386"></a>

## UNavMovementComponent::ShouldUpdateNavAgentWithOwnersCollision

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 99 · function

```
bool UNavMovementComponent::ShouldUpdateNavAgentWithOwnersCollision() const
```

Результат определяет оператор != для левого операнда NavMovementProperties.bUpdateNavAgentWithOwnersCollision и правого операнда 0.

AST · строки 99–99

```
99 Возвращает NavMovementProperties.bUpdateNavAgentWithOwnersCollision != 0
```

<a id="sym-1302387"></a>

## UNavMovementComponent::GetActorLocation

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 102 · function

```
FVector UNavMovementComponent::GetActorLocation() const
```

AST · строки 102–102

```
102 Возвращает UpdatedComponent ? UpdatedComponent->GetComponentLocation() : FVector(FLT_MAX)
```

<a id="sym-1302388"></a>

## UNavMovementComponent::GetActorFeetLocation

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 104 · function

```
FVector UNavMovementComponent::GetActorFeetLocation() const
```

AST · строки 104–104

```
104 Возвращает UpdatedComponent ? (UpdatedComponent->GetComponentLocation() - FVector(0,0,UpdatedComponent->Bounds.BoxExtent.Z)) : FNavigationSystem::InvalidLocation
```

<a id="sym-1302389"></a>

## UNavMovementComponent::GetActorFeetLocationBased

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 106 · prototype

```
FBasedPosition UNavMovementComponent::GetActorFeetLocationBased() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321439)

Комментарий исходника

```
Returns based location of controlled actor
```

<a id="sym-1302390"></a>

## UNavMovementComponent::GetActorNavLocation

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 108 · function

```
FVector UNavMovementComponent::GetActorNavLocation() const
```

AST · строки 108–108

```
108 Объявляет — INavAgentInterface* MyOwner = Cast<INavAgentInterface>(GetOwner());
108 Возвращает MyOwner ? MyOwner->GetNavAgentLocation() : FNavigationSystem::InvalidLocation
```

<a id="sym-1302391"></a>

## UNavMovementComponent::GetActorTransform

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 110 · function

```
FTransform UNavMovementComponent::GetActorTransform() const
```

AST · строки 110–110

```
110 Возвращает UpdatedComponent ? UpdatedComponent->GetComponentTransform() : FTransform()
```

<a id="sym-1302392"></a>

## UNavMovementComponent::GetLocation

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 113 · function

```
FVector UNavMovementComponent::GetLocation() const
```

Возвращает результат GetActorLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает GetActorLocation()
```

<a id="sym-1302393"></a>

## UNavMovementComponent::GetFeetLocation

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 115 · function

```
FVector UNavMovementComponent::GetFeetLocation() const
```

Возвращает результат GetActorFeetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает GetActorFeetLocation()
```

<a id="sym-1302394"></a>

## UNavMovementComponent::GetFeetLocationBased

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 117 · function

```
FBasedPosition UNavMovementComponent::GetFeetLocationBased() const
```

Возвращает результат GetActorFeetLocationBased без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает GetActorFeetLocationBased()
```

<a id="sym-1302395"></a>

## UNavMovementComponent::Serialize

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 119 · prototype

```
void UNavMovementComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321440)

<a id="sym-1302396"></a>

## UNavMovementComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 122 · prototype

```
void UNavMovementComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321441)

<a id="sym-1302397"></a>

## UNavMovementComponent::UpdateNavAgent

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 126 · prototype

```
void UNavMovementComponent::UpdateNavAgent(const UObject & ObjectToUpdateFrom)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321442)

Комментарий исходника

```
Set nav agent properties from an object
```

<a id="sym-1302398"></a>

## UNavMovementComponent::RequestDirectMove

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 129 · prototype

```
void UNavMovementComponent::RequestDirectMove(const FVector & MoveVelocity,bool bForceMaxSpeed)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321443)

Комментарий исходника

```
path following: request new velocity
```

<a id="sym-1302399"></a>

## UNavMovementComponent::RequestPathMove

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 132 · prototype

```
void UNavMovementComponent::RequestPathMove(const FVector & MoveInput)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321444)

Комментарий исходника

```
path following: request new move input (normal vector = full strength)
```

<a id="sym-1302400"></a>

## UNavMovementComponent::CanStopPathFollowing

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 136 · prototype

```
bool UNavMovementComponent::CanStopPathFollowing() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321445)

Комментарий исходника

```
check if current move target can be reached right now if positions are matching
 (e.g. performing scripted move and can't stop)
```

<a id="sym-1302401"></a>

## UNavMovementComponent::GetNavMovementProperties

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 139 · function

```
FNavMovementProperties * UNavMovementComponent::GetNavMovementProperties()
```

Применяет унарный оператор & к NavMovementProperties и возвращает результат.

AST · строки 139–139

```
139 Возвращает &NavMovementProperties
```

<a id="sym-1302402"></a>

## UNavMovementComponent::GetNavMovementProperties

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 141 · function

```
const FNavMovementProperties & UNavMovementComponent::GetNavMovementProperties() const
```

Границы Ctags · строки 141–141

```
141 Возвращает NavMovementProperties
```

<a id="sym-1302403"></a>

## UNavMovementComponent::ClearFixedBrakingDistance

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 144 · prototype

```
void UNavMovementComponent::ClearFixedBrakingDistance()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321446)

Комментарий исходника

```
clears fixed braking distance
```

<a id="sym-1302404"></a>

## UNavMovementComponent::SetPathFollowingAgent

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 146 · function

```
void UNavMovementComponent::SetPathFollowingAgent(IPathFollowingAgentInterface * InPathFollowingAgent)
```

AST · строки 146–146

```
146 Записывает в PathFollowingComp значение Cast<UObject>(InPathFollowingAgent)
```

<a id="sym-1302405"></a>

## UNavMovementComponent::GetPathFollowingAgent

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 147 · function

```
IPathFollowingAgentInterface * UNavMovementComponent::GetPathFollowingAgent()
```

AST · строки 147–147

```
147 Возвращает Cast<IPathFollowingAgentInterface>(PathFollowingComp)
```

<a id="sym-1302406"></a>

## UNavMovementComponent::GetPathFollowingAgent

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 148 · function

```
const IPathFollowingAgentInterface * UNavMovementComponent::GetPathFollowingAgent() const
```

AST · строки 148–148

```
148 Возвращает Cast<const IPathFollowingAgentInterface>(PathFollowingComp)
```

<a id="sym-1302407"></a>

## UNavMovementComponent::GetNavAgentPropertiesRef

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 151 · function

```
const FNavAgentProperties & UNavMovementComponent::GetNavAgentPropertiesRef() const
```

Границы Ctags · строки 151–151

```
151 Возвращает NavAgentProps
```

<a id="sym-1302408"></a>

## UNavMovementComponent::GetNavAgentPropertiesRef

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 153 · function

```
FNavAgentProperties & UNavMovementComponent::GetNavAgentPropertiesRef()
```

Границы Ctags · строки 153–153

```
153 Возвращает NavAgentProps
```

<a id="sym-1302409"></a>

## UNavMovementComponent::ResetMoveState

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 156 · function

```
void UNavMovementComponent::ResetMoveState()
```

Выполняет присваивание MovementState из NavAgentProps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–156

```
156 Записывает в MovementState значение NavAgentProps
```

<a id="sym-1302410"></a>

## UNavMovementComponent::CanStartPathFollowing

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 159 · function

```
bool UNavMovementComponent::CanStartPathFollowing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–159

```
159 Возвращает true
```

<a id="sym-1302411"></a>

## UNavMovementComponent::IsJumpAllowed

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 162 · function

```
bool UNavMovementComponent::IsJumpAllowed() const
```

AST · строки 162–162

```
162 Возвращает CanEverJump() && MovementState.bCanJump
```

<a id="sym-1302412"></a>

## UNavMovementComponent::SetJumpAllowed

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 165 · function

```
void UNavMovementComponent::SetJumpAllowed(bool bAllowed)
```

Выполняет присваивание MovementState.bCanJump из bAllowed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в MovementState.bCanJump значение bAllowed
```

<a id="sym-1302413"></a>

## UNavMovementComponent::IsCrouching

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 169 · prototype

```
bool UNavMovementComponent::IsCrouching() const
```

[Разбор связанной реализации](symbols-1303.md#sym-1302418)

Комментарий исходника

```
Returns true if currently crouching
```

<a id="sym-1302414"></a>

## UNavMovementComponent::IsFalling

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 173 · prototype

```
bool UNavMovementComponent::IsFalling() const
```

[Разбор связанной реализации](symbols-1303.md#sym-1302419)

Комментарий исходника

```
Returns true if currently falling (not flying, in a non-fluid volume, and not on the ground)
```

<a id="sym-1302415"></a>

## UNavMovementComponent::IsMovingOnGround

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 177 · prototype

```
bool UNavMovementComponent::IsMovingOnGround() const
```

[Разбор связанной реализации](symbols-1303.md#sym-1302420)

Комментарий исходника

```
Returns true if currently moving on the ground (e.g. walking or driving)
```

<a id="sym-1302416"></a>

## UNavMovementComponent::IsSwimming

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 181 · prototype

```
bool UNavMovementComponent::IsSwimming() const
```

[Разбор связанной реализации](symbols-1303.md#sym-1302421)

Комментарий исходника

```
Returns true if currently swimming (moving through a fluid volume)
```

<a id="sym-1302417"></a>

## UNavMovementComponent::IsFlying

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 185 · prototype

```
bool UNavMovementComponent::IsFlying() const
```

[Разбор связанной реализации](symbols-1303.md#sym-1302422)

Комментарий исходника

```
Returns true if currently flying (moving through a non-fluid volume without resting on the ground)
```

<a id="sym-1302418"></a>

## UNavMovementComponent::IsCrouching

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 189 · function

```
bool UNavMovementComponent::IsCrouching() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 189–192

```
191 Возвращает false
```

<a id="sym-1302419"></a>

## UNavMovementComponent::IsFalling

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 194 · function

```
bool UNavMovementComponent::IsFalling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–197

```
196 Возвращает false
```

<a id="sym-1302420"></a>

## UNavMovementComponent::IsMovingOnGround

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 199 · function

```
bool UNavMovementComponent::IsMovingOnGround() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 199–202

```
201 Возвращает false
```

<a id="sym-1302421"></a>

## UNavMovementComponent::IsSwimming

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 204 · function

```
bool UNavMovementComponent::IsSwimming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–207

```
206 Возвращает false
```

<a id="sym-1302422"></a>

## UNavMovementComponent::IsFlying

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 209 · function

```
bool UNavMovementComponent::IsFlying() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–212

```
211 Возвращает false
```

<a id="sym-1302423"></a>

## UNavMovementComponent::StopMovementImmediately

Source/Runtime/Engine/Classes/GameFramework/NavMovementComponent.h, строка 214 · function

```
void UNavMovementComponent::StopMovementImmediately()
```

AST · строки 214–218

```
216 Вызывает Super::StopMovementImmediately()
217 Вызывает StopActiveMovement()
```

<a id="sym-1302424"></a>

## INavMovementInterface::CanStartPathFollowing

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 32 · prototype

```
bool INavMovementInterface::CanStartPathFollowing() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302425"></a>

## INavMovementInterface::CanStopPathFollowing

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 36 · prototype

```
bool INavMovementInterface::CanStopPathFollowing() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302426"></a>

## INavMovementInterface::GetNavMovementProperties

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 39 · prototype

```
FNavMovementProperties * INavMovementInterface::GetNavMovementProperties()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302427"></a>

## INavMovementInterface::GetNavMovementProperties

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 41 · prototype

```
const FNavMovementProperties & INavMovementInterface::GetNavMovementProperties() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302428"></a>

## INavMovementInterface::GetNavAgentPropertiesRef

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 44 · prototype

```
FNavAgentProperties & INavMovementInterface::GetNavAgentPropertiesRef()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302429"></a>

## INavMovementInterface::GetNavAgentPropertiesRef

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 46 · prototype

```
const FNavAgentProperties & INavMovementInterface::GetNavAgentPropertiesRef() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302430"></a>

## INavMovementInterface::SetPathFollowingAgent

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 49 · prototype

```
void INavMovementInterface::SetPathFollowingAgent(IPathFollowingAgentInterface * InPathFollowingAgent)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302431"></a>

## INavMovementInterface::GetPathFollowingAgent

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 51 · prototype

```
IPathFollowingAgentInterface * INavMovementInterface::GetPathFollowingAgent()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302432"></a>

## INavMovementInterface::GetPathFollowingAgent

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 53 · prototype

```
const IPathFollowingAgentInterface * INavMovementInterface::GetPathFollowingAgent() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302433"></a>

## INavMovementInterface::RequestDirectMove

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 57 · prototype

```
void INavMovementInterface::RequestDirectMove(const FVector & MoveVelocity,bool bForceMaxSpeed)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302434"></a>

## INavMovementInterface::RequestPathMove

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 61 · prototype

```
void INavMovementInterface::RequestPathMove(const FVector & MoveInput)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302435"></a>

## INavMovementInterface::StopMovementImmediately

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 64 · prototype

```
void INavMovementInterface::StopMovementImmediately()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302436"></a>

## INavMovementInterface::ResetMoveState

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 67 · prototype

```
void INavMovementInterface::ResetMoveState()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302437"></a>

## INavMovementInterface::GetLocation

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 71 · prototype

```
FVector INavMovementInterface::GetLocation() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302438"></a>

## INavMovementInterface::GetFeetLocation

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 74 · prototype

```
FVector INavMovementInterface::GetFeetLocation() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302439"></a>

## INavMovementInterface::GetFeetLocationBased

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 77 · prototype

```
FBasedPosition INavMovementInterface::GetFeetLocationBased() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302440"></a>

## INavMovementInterface::GetOwnerAsObject

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 80 · prototype

```
UObject * INavMovementInterface::GetOwnerAsObject() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302441"></a>

## INavMovementInterface::GetUpdatedObject

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 83 · prototype

```
TObjectPtr<UObject> INavMovementInterface::GetUpdatedObject() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302442"></a>

## INavMovementInterface::GetSimpleCollisionCylinder

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 86 · prototype

```
void INavMovementInterface::GetSimpleCollisionCylinder(float & CollisionRadius,float & CollisionHalfHeight) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302443"></a>

## INavMovementInterface::GetSimpleCollisionCylinderExtent

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 89 · prototype

```
FVector INavMovementInterface::GetSimpleCollisionCylinderExtent() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302444"></a>

## INavMovementInterface::GetForwardVector

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 92 · prototype

```
FVector INavMovementInterface::GetForwardVector() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302445"></a>

## INavMovementInterface::UpdateNavAgent

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 95 · prototype

```
void INavMovementInterface::UpdateNavAgent(const UObject & ObjectToUpdateFrom)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302446"></a>

## INavMovementInterface::GetVelocityForNavMovement

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 99 · prototype

```
FVector INavMovementInterface::GetVelocityForNavMovement() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302447"></a>

## INavMovementInterface::GetMaxSpeedForNavMovement

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 103 · prototype

```
float INavMovementInterface::GetMaxSpeedForNavMovement() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302448"></a>

## INavMovementInterface::IsCrouching

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 107 · prototype

```
bool INavMovementInterface::IsCrouching() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302449"></a>

## INavMovementInterface::IsFalling

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 111 · prototype

```
bool INavMovementInterface::IsFalling() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302450"></a>

## INavMovementInterface::IsMovingOnGround

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 115 · prototype

```
bool INavMovementInterface::IsMovingOnGround() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302451"></a>

## INavMovementInterface::IsSwimming

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 119 · prototype

```
bool INavMovementInterface::IsSwimming() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302452"></a>

## INavMovementInterface::IsFlying

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 123 · prototype

```
bool INavMovementInterface::IsFlying() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302453"></a>

## INavMovementInterface::StopActiveMovement

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 130 · prototype

```
UE_API void INavMovementInterface::StopActiveMovement()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339441)

Комментарий исходника

```
Stops applying further movement (usually zeros acceleration).
```

<a id="sym-1302454"></a>

## INavMovementInterface::StopMovementKeepPathing

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 134 · prototype

```
UE_API void INavMovementInterface::StopMovementKeepPathing()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339442)

Комментарий исходника

```
Stops movement immediately (reset velocity) but keeps following current path
```

<a id="sym-1302455"></a>

## INavMovementInterface::GetNavLocation

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 137 · prototype

```
UE_API FVector INavMovementInterface::GetNavLocation() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339443)

Комментарий исходника

```
Returns navigation location of controlled agent
```

<a id="sym-1302456"></a>

## INavMovementInterface::GetPathFollowingBrakingDistance

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 140 · prototype

```
UE_API float INavMovementInterface::GetPathFollowingBrakingDistance(float MaxSpeed) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339444)

Комментарий исходника

```
Returns braking distance for acceleration driven path following
```

<a id="sym-1302457"></a>

## INavMovementInterface::SetFixedBrakingDistance

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 143 · prototype

```
UE_API void INavMovementInterface::SetFixedBrakingDistance(float DistanceToEndOfPath)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339445)

Комментарий исходника

```
Set fixed braking distance
```

<a id="sym-1302458"></a>

## INavMovementInterface::UseAccelerationForPathFollowing

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 146 · prototype

```
UE_API bool INavMovementInterface::UseAccelerationForPathFollowing() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339446)

Комментарий исходника

```
Returns true if acceleration should be used for path following
```

<a id="sym-1302459"></a>

## INavMovementInterface::CanEverCrouch

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 149 · function

```
bool INavMovementInterface::CanEverCrouch() const
```

AST · строки 149–149

```
149 Возвращает GetNavAgentPropertiesRef().bCanCrouch
```

<a id="sym-1302460"></a>

## INavMovementInterface::CanEverJump

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 152 · function

```
bool INavMovementInterface::CanEverJump() const
```

AST · строки 152–152

```
152 Возвращает GetNavAgentPropertiesRef().bCanJump
```

<a id="sym-1302461"></a>

## INavMovementInterface::CanEverMoveOnGround

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 155 · function

```
bool INavMovementInterface::CanEverMoveOnGround() const
```

AST · строки 155–155

```
155 Возвращает GetNavAgentPropertiesRef().bCanWalk
```

<a id="sym-1302462"></a>

## INavMovementInterface::CanEverSwim

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 158 · function

```
bool INavMovementInterface::CanEverSwim() const
```

AST · строки 158–158

```
158 Возвращает GetNavAgentPropertiesRef().bCanSwim
```

<a id="sym-1302463"></a>

## INavMovementInterface::CanEverFly

Source/Runtime/Engine/Classes/GameFramework/NavMovementInterface.h, строка 161 · function

```
bool INavMovementInterface::CanEverFly() const
```

AST · строки 161–161

```
161 Возвращает GetNavAgentPropertiesRef().bCanFly
```

<a id="sym-1302464"></a>

## FUniqueNetIdRepl::FUniqueNetIdRepl

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 29 · function

```
GENERATED_USTRUCT_BODY () FUniqueNetIdRepl::FUniqueNetIdRepl()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-1302465"></a>

## FUniqueNetIdRepl::FUniqueNetIdRepl

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 33 · function

```
FUniqueNetIdRepl::FUniqueNetIdRepl(TYPE_OF_NULLPTR)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1302466"></a>

## FUniqueNetIdRepl::FUniqueNetIdRepl

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 37 · function

```
FUniqueNetIdRepl::FUniqueNetIdRepl(const FUniqueNetIdRepl & InWrapper)
```

AST · строки 37–40

```
38 Инициализирует — : FUniqueNetIdWrapper(InWrapper.Variant)
39 Пустое тело функции.
```

<a id="sym-1302467"></a>

## FUniqueNetIdRepl::FUniqueNetIdRepl

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 42 · function

```
FUniqueNetIdRepl::FUniqueNetIdRepl(const FUniqueNetIdWrapper & InWrapper)
```

AST · строки 42–45

```
43 Инициализирует — : FUniqueNetIdWrapper(InWrapper)
44 Пустое тело функции.
```

<a id="sym-1302468"></a>

## FUniqueNetIdRepl::FUniqueNetIdRepl

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 47 · function

```
FUniqueNetIdRepl::FUniqueNetIdRepl(const FUniqueNetIdRef & InUniqueNetId)
```

AST · строки 47–50

```
48 Инициализирует — : FUniqueNetIdWrapper(InUniqueNetId)
49 Пустое тело функции.
```

<a id="sym-1302469"></a>

## FUniqueNetIdRepl::FUniqueNetIdRepl

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 52 · function

```
FUniqueNetIdRepl::FUniqueNetIdRepl(const FUniqueNetIdPtr & InUniqueNetId)
```

AST · строки 52–55

```
53 Инициализирует — : FUniqueNetIdWrapper(InUniqueNetId)
54 Пустое тело функции.
```

<a id="sym-1302470"></a>

## FUniqueNetIdRepl::FUniqueNetIdRepl

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 57 · function

```
FUniqueNetIdRepl::FUniqueNetIdRepl(const FUniqueNetId & InUniqueNetId)
```

AST · строки 57–60

```
58 Инициализирует — : FUniqueNetIdWrapper(InUniqueNetId)
59 Пустое тело функции.
```

<a id="sym-1302471"></a>

## FUniqueNetIdRepl::~FUniqueNetIdRepl

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 62 · prototype

```
FUniqueNetIdRepl::~FUniqueNetIdRepl()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1302472"></a>

## FUniqueNetIdRepl::SetUniqueNetId

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 64 · function

```
void FUniqueNetIdRepl::SetUniqueNetId(const FUniqueNetIdPtr & UniqueNetId)
```

AST · строки 64–68

```
66 Вызывает ReplicationBytes.Empty()
67 Вызывает FUniqueNetIdWrapper::SetUniqueNetId(UniqueNetId)
```

<a id="sym-1302473"></a>

## FUniqueNetIdRepl::SetAccountId

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 70 · function

```
void FUniqueNetIdRepl::SetAccountId(const UE::Online::FAccountId & AccountId)
```

AST · строки 70–74

```
72 Вызывает ReplicationBytes.Empty()
73 Вызывает FUniqueNetIdWrapper::SetAccountId(AccountId)
```

<a id="sym-1302474"></a>

## FUniqueNetIdRepl::ExportTextItem

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 77 · prototype

```
bool FUniqueNetIdRepl::ExportTextItem(FString & ValueStr,FUniqueNetIdRepl const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340926)

Комментарий исходника

```
Export contents of this struct as a string
```

<a id="sym-1302475"></a>

## FUniqueNetIdRepl::ImportTextItem

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 80 · prototype

```
bool FUniqueNetIdRepl::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340927)

Комментарий исходника

```
Import string contexts and try to map them into a unique id
```

<a id="sym-1302476"></a>

## FUniqueNetIdRepl::NetSerialize

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 83 · prototype

```
bool FUniqueNetIdRepl::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340920)

Комментарий исходника

```
Network serialization
```

<a id="sym-1302477"></a>

## FUniqueNetIdRepl::NetSerializeLoadV1Encoded

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 85 · prototype

```
void FUniqueNetIdRepl::NetSerializeLoadV1Encoded(FArchive & Ar,const EUniqueIdEncodingFlags EncodingFlags,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340921)

<a id="sym-1302478"></a>

## FUniqueNetIdRepl::NetSerializeLoadV1Unencoded

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 86 · prototype

```
void FUniqueNetIdRepl::NetSerializeLoadV1Unencoded(FArchive & Ar,const EUniqueIdEncodingFlags EncodingFlags,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340922)

<a id="sym-1302479"></a>

## FUniqueNetIdRepl::NetSerializeLoadV2

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 87 · prototype

```
void FUniqueNetIdRepl::NetSerializeLoadV2(FArchive & Ar,const EUniqueIdEncodingFlags EncodingFlags,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340923)

<a id="sym-1302480"></a>

## FUniqueNetIdRepl::Serialize

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 93 · prototype

```
bool FUniqueNetIdRepl::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340924)

Комментарий исходника

```
Serialization to any FArchive
```

<a id="sym-1302481"></a>

## FUniqueNetIdRepl::ToJson

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 96 · prototype

```
TSharedRef<FJsonValue> FUniqueNetIdRepl::ToJson() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340928)

Комментарий исходника

```
Convert this unique id to a json value
```

<a id="sym-1302482"></a>

## FUniqueNetIdRepl::FromJson

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 98 · prototype

```
void FUniqueNetIdRepl::FromJson(const FString & InValue)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340929)

Комментарий исходника

```
Create a unique id from a json string
```

<a id="sym-1302483"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 103 · function

```
uint32 GetTypeHash(FUniqueNetIdRepl const & Value)
```

AST · строки 103–114

```
105 Если (Value.IsValid())
107   Возвращает GetTypeHash(*Value)
109 Иначе
112   Возвращает INDEX_NONE
```

<a id="sym-1302484"></a>

## FUniqueNetIdRepl::UniqueIdFromString

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 119 · prototype

```
void FUniqueNetIdRepl::UniqueIdFromString(FName Type,const FString & Contents)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340919)

Комментарий исходника

```
Helper to create an FUniqueNetId from a string and its type
```

<a id="sym-1302485"></a>

## FUniqueNetIdRepl::MakeReplicationData

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 121 · prototype

```
void FUniqueNetIdRepl::MakeReplicationData()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340916)

Комментарий исходника

```
Helper to make network serializable representation
```

<a id="sym-1302486"></a>

## FUniqueNetIdRepl::MakeReplicationDataV1

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 122 · prototype

```
void FUniqueNetIdRepl::MakeReplicationDataV1()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340917)

<a id="sym-1302487"></a>

## FUniqueNetIdRepl::MakeReplicationDataV2

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 123 · prototype

```
void FUniqueNetIdRepl::MakeReplicationDataV2()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340918)

<a id="sym-1302488"></a>

## FUniqueNetIdRepl::ShouldExportTextItemAsQuotedString

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 128 · prototype

```
bool FUniqueNetIdRepl::ShouldExportTextItemAsQuotedString(const FString & NetIdStr)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340925)

<a id="sym-1302489"></a>

## TestUniqueIdRepl

Source/Runtime/Engine/Classes/GameFramework/OnlineReplStructs.h, строка 156 · prototype

```
void TestUniqueIdRepl(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340930)

Комментарий исходника

```
Test harness for Unique Id replication
```

<a id="sym-1302490"></a>

## UOnlineSession::RegisterOnlineDelegates

Source/Runtime/Engine/Classes/GameFramework/OnlineSession.h, строка 25 · function

```
void UOnlineSession::RegisterOnlineDelegates()
```

Границы Ctags · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1302491"></a>

## UOnlineSession::ClearOnlineDelegates

Source/Runtime/Engine/Classes/GameFramework/OnlineSession.h, строка 28 · function

```
void UOnlineSession::ClearOnlineDelegates()
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1302492"></a>

## UOnlineSession::HandleDisconnect

Source/Runtime/Engine/Classes/GameFramework/OnlineSession.h, строка 31 · prototype

```
void UOnlineSession::HandleDisconnect(UWorld * World,class UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340932)

Комментарий исходника

```
Called to tear down any online sessions and return to main menu
```

<a id="sym-1302493"></a>

## UOnlineSession::StartOnlineSession

Source/Runtime/Engine/Classes/GameFramework/OnlineSession.h, строка 34 · function

```
void UOnlineSession::StartOnlineSession(FName SessionName)
```

Границы Ctags · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1302494"></a>

## UOnlineSession::EndOnlineSession

Source/Runtime/Engine/Classes/GameFramework/OnlineSession.h, строка 37 · function

```
void UOnlineSession::EndOnlineSession(FName SessionName)
```

Границы Ctags · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1302495"></a>

## UOnlineSession::OnSessionUserInviteAccepted

Source/Runtime/Engine/Classes/GameFramework/OnlineSession.h, строка 40 · function

```
void UOnlineSession::OnSessionUserInviteAccepted(const bool bWasSuccess,const int32 ControllerId,FUniqueNetIdPtr UserId,const FOnlineSessionSearchResult & InviteResult)
```

Границы Ctags · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1302496"></a>

## APainCausingVolume::PainTimer

Source/Runtime/Engine/Classes/GameFramework/PainCausingVolume.h, строка 55 · prototype

```
void APainCausingVolume::PainTimer()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341388)

Комментарий исходника

```
Damage overlapping actors if pain-causing.
```

<a id="sym-1302497"></a>

## APainCausingVolume::CheckForErrors

Source/Runtime/Engine/Classes/GameFramework/PainCausingVolume.h, строка 59 · prototype

```
void APainCausingVolume::CheckForErrors()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326873)

Комментарий исходника

```
Begin AVolume Interface
```

<a id="sym-1302498"></a>

## APainCausingVolume::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/PainCausingVolume.h, строка 64 · prototype

```
void APainCausingVolume::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341384)

Комментарий исходника

```
Begin AActor Interface
```

<a id="sym-1302499"></a>

## APainCausingVolume::EndPlay

Source/Runtime/Engine/Classes/GameFramework/PainCausingVolume.h, строка 65 · prototype

```
void APainCausingVolume::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341385)

<a id="sym-1302500"></a>

## APainCausingVolume::Reset

Source/Runtime/Engine/Classes/GameFramework/PainCausingVolume.h, строка 68 · prototype

```
void APainCausingVolume::Reset()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341386)

Комментарий исходника

```
reset actor to initial state - used when restarting level without reloading.
```

<a id="sym-1302501"></a>

## APainCausingVolume::ActorEnteredVolume

Source/Runtime/Engine/Classes/GameFramework/PainCausingVolume.h, строка 73 · prototype

```
void APainCausingVolume::ActorEnteredVolume(class AActor * Other)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341387)

Комментарий исходника

```
If bEntryPain is true, call CausePainTo() on entering actor.
```

<a id="sym-1302502"></a>

## APainCausingVolume::CausePainTo

Source/Runtime/Engine/Classes/GameFramework/PainCausingVolume.h, строка 77 · prototype

```
void APainCausingVolume::CausePainTo(class AActor * Other)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341389)

Комментарий исходника

```
damage overlapping actors if pain causing.
```

<a id="sym-1302503"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 30 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDamage,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1302504"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 32 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FPawnRestartedSignature,APawn,ReceiveRestartedDelegate,APawn *,Pawn)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-1302505"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 33 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_ThreeParams(FPawnControllerChangedSignature,APawn,ReceiveControllerChangedDelegate,APawn *,Pawn,AController *,OldController,AController *,NewController)
```

[Одноимённые определения макроса](macros.md#macro-299)

<a id="sym-1302506"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 34 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPawnBeginPlay,APawn *)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPawnBeginPlay,APawn *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1302507"></a>

## APawn::APawn

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 49 · prototype

```
APawn::APawn(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1344.md#sym-1343600)

Комментарий исходника

```
Default UObject constructor.
```

<a id="sym-1302508"></a>

## APawn::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 51 · prototype

```
void APawn::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343691)

<a id="sym-1302509"></a>

## APawn::PreReplication

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 52 · prototype

```
void APawn::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343693)

<a id="sym-1302510"></a>

## APawn::GetMovementComponent

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 56 · prototype

```
UPawnMovementComponent * APawn::GetMovementComponent() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343606)

Комментарий исходника

```
Return our PawnMovementComponent, if we have one. By default, returns the first PawnMovementComponent found. Native classes that create their own movement component should override this method for more efficiency.
```

<a id="sym-1302511"></a>

## APawn::GetMovementBase

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 60 · function

```
UPrimitiveComponent * APawn::GetMovementBase() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 60–60

```
60 Возвращает nullptr
```

<a id="sym-1302512"></a>

## APawn::GetMovementBaseObject

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 63 · function

```
UObject * APawn::GetMovementBaseObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–63

```
63 Возвращает nullptr
```

<a id="sym-1302513"></a>

## APawn::GetMovementBaseInterfaceData

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 66 · function

```
const FMovementBaseInterfaceData * APawn::GetMovementBaseInterfaceData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–66

```
66 Возвращает nullptr
```

<a id="sym-1302514"></a>

## APawn::GetMovementBaseInterfaceData_Mutable

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 69 · function

```
FMovementBaseInterfaceData * APawn::GetMovementBaseInterfaceData_Mutable()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 69–69

```
69 Возвращает nullptr
```

<a id="sym-1302515"></a>

## APawn::GetPawnNoiseEmitterComponent

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 146 · prototype

```
UPawnNoiseEmitterComponent * APawn::GetPawnNoiseEmitterComponent() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343621)

Комментарий исходника

```
Return our PawnNoiseEmitterComponent, if any. Default implementation returns the first PawnNoiseEmitterComponent found in the components array.
If one isn't found, then it tries to find one on the Pawn's current Controller.
```

<a id="sym-1302516"></a>

## APawn::PawnMakeNoise

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 158 · prototype

```
void APawn::PawnMakeNoise(float Loudness,FVector NoiseLocation,bool bUseNoiseMakerLocation=true,AActor * NoiseMaker=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343696)

Комментарий исходника

```
Inform AIControllers that you've made a noise they might hear (they are sent a HearNoise message if they have bHearNoises==true)
The instigator of this sound is the pawn which is used to call MakeNoise.

@param Loudness - is the relative loudness of this noise (range 0.0 to 1.0).  Directly affects the hearing range specified by the AI's HearingThreshold.
@param NoiseLocation - Position of noise source.  If zero vector, use the actor's location.
@param bUseNoiseMakerLocation - If true, use the location of the NoiseMaker rather than NoiseLocation.  If false, use NoiseLocation.
@param NoiseMaker - Which actor is the source of the noise.  Not to be confused with the Noise Instigator, which is responsible for the noise (and is the pawn on which this function is called).  If not specified, the pawn instigating the noise will be used as the NoiseMaker
```

<a id="sym-1302517"></a>

## APawn::GetLocalViewingPlayerController

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 162 · prototype

```
APlayerController * APawn::GetLocalViewingPlayerController() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343633)

Комментарий исходника

```
Returns local Player Controller viewing this pawn, whether it is controlling or spectating
```

<a id="sym-1302518"></a>

## APawn::IsLocallyViewed

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 169 · prototype

```
bool APawn::IsLocallyViewed() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343631)

Комментарий исходника

```
Is this pawn the ViewTarget of a local PlayerController?  Helpful for determining whether the pawn is
visible/critical for any VFX.  NOTE: Technically there may be some cases where locally controlled pawns return
false for this, such as if you are using a remote camera view of some sort.  But generally it will be true for
locally controlled pawns, and it will always be true for pawns that are being spectated in-game or in Replays.
```

<a id="sym-1302519"></a>

## APawn::IsLocalPlayerControllerViewingAPawn

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 171 · prototype

```
bool APawn::IsLocalPlayerControllerViewingAPawn() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343632)

<a id="sym-1302520"></a>

## APawn::SetPlayerState

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 184 · prototype

```
void APawn::SetPlayerState(APlayerState * NewPlayerState)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343646)

Комментарий исходника

```
Set the Pawn's Player State. Keeps bi-directional reference of Pawn to Player State and back in sync.
```

<a id="sym-1302521"></a>

## APawn::GetPlayerState

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 187 · function

```
APlayerState * APawn::GetPlayerState() const
```

AST · строки 187–187

```
187 Возвращает PlayerState
```

<a id="sym-1302522"></a>

## APawn::GetPlayerStateObjPtr

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 189 · function

```
TObjectPtr<APlayerState> APawn::GetPlayerStateObjPtr() const
```

AST · строки 189–189

```
189 Возвращает PlayerState
```

<a id="sym-1302523"></a>

## APawn::GetPlayerState

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 193 · function

```
T * APawn::GetPlayerState() const
```

AST · строки 193–193

```
193 Возвращает Cast<T>(PlayerState)
```

<a id="sym-1302524"></a>

## APawn::GetPlayerStateChecked

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 197 · function

```
T * APawn::GetPlayerStateChecked() const
```

AST · строки 197–197

```
197 Возвращает CastChecked<T>(PlayerState)
```

<a id="sym-1302525"></a>

## APawn::OnPlayerStateChanged

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 201 · function

```
void APawn::OnPlayerStateChanged(APlayerState * NewPlayerState,APlayerState * OldPlayerState)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1302526"></a>

## APawn::TurnOff

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 221 · prototype

```
void APawn::TurnOff()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343628)

Комментарий исходника

```
Freeze pawn - stop sounds, animations, physics, weapon firing
```

<a id="sym-1302527"></a>

## APawn::PawnStartFire

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 224 · prototype

```
void APawn::PawnStartFire(uint8 FireModeNum=0)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343609)

Комментарий исходника

```
Handle StartFire() passed from PlayerController
```

<a id="sym-1302528"></a>

## APawn::GetRemoteViewPitch

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 227 · function

```
uint16 APawn::GetRemoteViewPitch() const
```

AST · строки 227–227

```
227 Возвращает RemoteViewPitch16
```

<a id="sym-1302529"></a>

## APawn::SetRemoteViewPitch

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 234 · prototype

```
void APawn::SetRemoteViewPitch(double NewRemoteViewPitch)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343620)

Комментарий исходника

```
Set Pawn ViewPitch, so we can see where remote clients are looking.
Maps 360.0 degrees into 16 bits
@param	NewRemoteViewPitch	Pitch component to replicate to remote (non owned) clients.
```

<a id="sym-1302530"></a>

## APawn::GetPhysicsVolume

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 237 · prototype

```
APhysicsVolume * APawn::GetPhysicsVolume() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343668)

Комментарий исходника

```
Return Physics Volume for this Pawn
```

<a id="sym-1302531"></a>

## APawn::GetMovementBaseActor

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 241 · prototype

```
AActor * APawn::GetMovementBaseActor(const APawn * Pawn)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343610)

Комментарий исходника

```
Gets the owning actor of the Movement Base Component on which the pawn is standing.
```

<a id="sym-1302532"></a>

## APawn::GetMovementBaseOwner

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 245 · prototype

```
UObject * APawn::GetMovementBaseOwner(const APawn * Pawn)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343611)

Комментарий исходника

```
Gets the owning UObject of the Movement Base object on which the pawn is standing.
```

<a id="sym-1302533"></a>

## APawn::ReachedDesiredRotation

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 248 · prototype

```
bool APawn::ReachedDesiredRotation()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343618)

Комментарий исходника

```
Return true if yaw is within AllowedYawError of desired yaw
```

<a id="sym-1302534"></a>

## APawn::GetDefaultHalfHeight

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 251 · prototype

```
float APawn::GetDefaultHalfHeight() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343619)

Комментарий исходника

```
Returns The half-height of the default Pawn, scaled by the component scale. By default returns the half-height of the RootComponent, regardless of whether it is registered or collidable.
```

<a id="sym-1302535"></a>

## APawn::IsControlled

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 256 · prototype

```
bool APawn::IsControlled() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343641)

Комментарий исходника

```
See if this actor is currently being controlled
```

<a id="sym-1302536"></a>

## APawn::IsPawnControlled

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 260 · prototype

```
bool APawn::IsPawnControlled() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343642)

Комментарий исходника

```
Check if this actor is currently being controlled at all (the actor has a valid Controller, which will be false for remote clients)
```

<a id="sym-1302537"></a>

## APawn::GetController

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 264 · prototype

```
AController * APawn::GetController() const
```

[Разбор связанной реализации](symbols-1303.md#sym-1302627)

Комментарий исходника

```
Returns controller for this actor.
```

<a id="sym-1302538"></a>

## APawn::GetController

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 268 · function

```
T * APawn::GetController() const
```

AST · строки 268–271

```
270 Возвращает Cast<T>(GetController())
```

<a id="sym-1302539"></a>

## APawn::SetController

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 274 · prototype

```
void APawn::SetController(AController * InController)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343692)

Комментарий исходника

```
Sets controller for this actor
```

<a id="sym-1302540"></a>

## APawn::GetControlRotation

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 278 · prototype

```
FRotator APawn::GetControlRotation() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343643)

Комментарий исходника

```
Get the rotation of the Controller, often the 'view' rotation of this Pawn.
```

<a id="sym-1302541"></a>

## APawn::OnRep_Controller

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 282 · prototype

```
void APawn::OnRep_Controller()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343644)

Комментарий исходника

```
Called when Controller is replicated
```

<a id="sym-1302542"></a>

## APawn::OnRep_PlayerState

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 286 · prototype

```
void APawn::OnRep_PlayerState()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343645)

Комментарий исходника

```
PlayerState Replication Notification Callback
```

<a id="sym-1302543"></a>

## APawn::GetVelocity

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 289 · prototype

```
FVector APawn::GetVelocity() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343613)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1302544"></a>

## APawn::Reset

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 290 · prototype

```
void APawn::Reset()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343671)

<a id="sym-1302545"></a>

## APawn::GetHumanReadableName

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 291 · prototype

```
FString APawn::GetHumanReadableName() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343672)

<a id="sym-1302546"></a>

## APawn::ShouldTickIfViewportsOnly

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 292 · prototype

```
bool APawn::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343624)

<a id="sym-1302547"></a>

## APawn::IsNetRelevantFor

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 293 · prototype

```
bool APawn::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343690)

<a id="sym-1302548"></a>

## APawn::PostNetReceiveLocationAndRotation

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 294 · prototype

```
void APawn::PostNetReceiveLocationAndRotation()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343688)

<a id="sym-1302549"></a>

## APawn::PostNetReceiveVelocity

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 295 · prototype

```
void APawn::PostNetReceiveVelocity(const FVector & NewVelocity)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343687)

<a id="sym-1302550"></a>

## APawn::DisplayDebug

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 296 · prototype

```
void APawn::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343673)

<a id="sym-1302551"></a>

## APawn::GetActorEyesViewPoint

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 297 · prototype

```
void APawn::GetActorEyesViewPoint(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343674)

<a id="sym-1302552"></a>

## APawn::OutsideWorldBounds

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 298 · prototype

```
void APawn::OutsideWorldBounds()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343677)

<a id="sym-1302553"></a>

## APawn::BeginPlay

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 299 · prototype

```
void APawn::BeginPlay()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343605)

<a id="sym-1302554"></a>

## APawn::Destroyed

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 300 · prototype

```
void APawn::Destroyed()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343637)

<a id="sym-1302555"></a>

## APawn::EndPlay

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 301 · prototype

```
void APawn::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343638)

<a id="sym-1302556"></a>

## APawn::PreInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 302 · prototype

```
void APawn::PreInitializeComponents()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343601)

<a id="sym-1302557"></a>

## APawn::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 303 · prototype

```
void APawn::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343602)

<a id="sym-1302558"></a>

## APawn::GetNetOwner

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 304 · prototype

```
const AActor * APawn::GetNetOwner() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343651)

<a id="sym-1302559"></a>

## APawn::GetNetOwningPlayer

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 305 · prototype

```
UPlayer * APawn::GetNetOwningPlayer()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343652)

<a id="sym-1302560"></a>

## APawn::GetNetOwningPlayerAnyRole

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 306 · prototype

```
UPlayer * APawn::GetNetOwningPlayerAnyRole()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343653)

<a id="sym-1302561"></a>

## APawn::GetNetConnection

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 307 · prototype

```
class:UNetConnection * APawn::GetNetConnection() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343650)

<a id="sym-1302562"></a>

## APawn::PostLoad

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 308 · prototype

```
void APawn::PostLoad()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343603)

<a id="sym-1302563"></a>

## APawn::PostRegisterAllComponents

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 309 · prototype

```
void APawn::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343604)

<a id="sym-1302564"></a>

## APawn::TakeDamage

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 310 · prototype

```
float APawn::TakeDamage(float Damage,struct FDamageEvent const & DamageEvent,AController * EventInstigator,AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343640)

<a id="sym-1302565"></a>

## APawn::BecomeViewTarget

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 311 · prototype

```
void APawn::BecomeViewTarget(APlayerController * PC)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343629)

<a id="sym-1302566"></a>

## APawn::EndViewTarget

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 312 · prototype

```
void APawn::EndViewTarget(APlayerController * PC)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343630)

<a id="sym-1302567"></a>

## APawn::EnableInput

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 313 · prototype

```
void APawn::EnableInput(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343683)

<a id="sym-1302568"></a>

## APawn::DisableInput

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 314 · prototype

```
void APawn::DisableInput(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343684)

<a id="sym-1302569"></a>

## APawn::TeleportSucceeded

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 315 · prototype

```
void APawn::TeleportSucceeded(bool bIsATest)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343685)

<a id="sym-1302570"></a>

## APawn::IsBasedOnActor

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 316 · prototype

```
bool APawn::IsBasedOnActor(const AActor * Other) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343689)

<a id="sym-1302571"></a>

## APawn::CanBeBaseForCharacter

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 319 · prototype

```
bool APawn::CanBeBaseForCharacter(APawn * APawn) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343612)

Комментарий исходника

```
Overridden to defer to the RootComponent's CanCharacterStepUpOn setting if it is explicitly Yes or No. If set to Owner, will return Super::CanBeBaseForCharacter().
```

<a id="sym-1302572"></a>

## APawn::SetCanAffectNavigationGeneration

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 327 · prototype

```
void APawn::SetCanAffectNavigationGeneration(bool bNewValue,bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343608)

Комментарий исходника

```
Use SetCanAffectNavigationGeneration to change this value at runtime.
Note that calling this function at runtime will result in any navigation change only if runtime navigation generation is enabled.
```

<a id="sym-1302573"></a>

## APawn::UpdateNavigationRelevance

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 330 · function

```
void APawn::UpdateNavigationRelevance()
```

AST · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-1302574"></a>

## APawn::GetNavAgentPropertiesRef

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 333 · prototype

```
const FNavAgentProperties & APawn::GetNavAgentPropertiesRef() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343697)

Комментарий исходника

```
~ Begin INavAgentInterface Interface
```

<a id="sym-1302575"></a>

## APawn::GetNavAgentLocation

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 336 · function

```
FVector APawn::GetNavAgentLocation() const
```

AST · строки 336–336

```
336 Возвращает GetActorLocation() - FVector(0.f, 0.f, BaseEyeHeight)
```

<a id="sym-1302576"></a>

## APawn::GetMoveGoalReachTest

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 337 · prototype

```
void APawn::GetMoveGoalReachTest(const AActor * MovingActor,const FVector & MoveOffset,FVector & GoalOffset,float & GoalRadius,float & GoalHalfHeight) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343686)

<a id="sym-1302577"></a>

## APawn::UpdateNavAgent

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 341 · prototype

```
void APawn::UpdateNavAgent()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343607)

Комментарий исходника

```
Updates MovementComponent's parameters used by navigation system
```

<a id="sym-1302578"></a>

## APawn::ShouldTakeDamage

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 347 · prototype

```
bool APawn::ShouldTakeDamage(float Damage,FDamageEvent const & DamageEvent,AController * EventInstigator,AActor * DamageCauser) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343639)

Комментарий исходника

```
Return true if we are in a state to take damage (checked at the start of TakeDamage.
Subclasses may check this as well if they override TakeDamage and don't want to potentially trigger TakeDamage actions by checking if it returns zero in the super class.
```

<a id="sym-1302579"></a>

## APawn::EditorApplyRotation

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 350 · prototype

```
void APawn::EditorApplyRotation(const FRotator & DeltaRotation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343681)

<a id="sym-1302580"></a>

## APawn::PostEditChangeProperty

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 351 · prototype

```
void APawn::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343682)

<a id="sym-1302581"></a>

## APawn::GetGravityDirection

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 355 · prototype

```
FVector APawn::GetGravityDirection() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343622)

Комментарий исходника

```
Returns vector direction of gravity
```

<a id="sym-1302582"></a>

## APawn::GetGravityTransform

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 358 · prototype

```
FQuat APawn::GetGravityTransform() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343623)

Комментарий исходника

```
Returns a quaternion transforming from world space into gravity relative space
```

<a id="sym-1302583"></a>

## APawn::SetPlayerDefaults

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 361 · prototype

```
void APawn::SetPlayerDefaults()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343669)

Комментарий исходника

```
Make sure pawn properties are back to default.
```

<a id="sym-1302584"></a>

## APawn::RecalculateBaseEyeHeight

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 364 · prototype

```
void APawn::RecalculateBaseEyeHeight()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343670)

Комментарий исходника

```
Set BaseEyeHeight based on current state.
```

<a id="sym-1302585"></a>

## APawn::InputEnabled

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 367 · function

```
bool APawn::InputEnabled() const
```

AST · строки 367–367

```
367 Возвращает bInputEnabled
```

<a id="sym-1302586"></a>

## APawn::PossessedBy

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 374 · prototype

```
void APawn::PossessedBy(AController * NewController)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343647)

Комментарий исходника

```
Called when this Pawn is possessed. Only called on the server (or in standalone).
@param NewController The controller possessing this pawn
```

<a id="sym-1302587"></a>

## APawn::ReceivePossessed

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 378 · prototype

```
void APawn::ReceivePossessed(AController * NewController)
```

Явное объявление · строки 378–378

```
378 Объявляет событие APawn::ReceivePossessed для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1302588"></a>

## APawn::UnPossessed

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 381 · prototype

```
void APawn::UnPossessed()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343648)

Комментарий исходника

```
Called when our Controller no longer possesses us. Only called on the server (or in standalone).
```

<a id="sym-1302589"></a>

## APawn::ReceiveUnpossessed

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 385 · prototype

```
void APawn::ReceiveUnpossessed(AController * OldController)
```

Явное объявление · строки 385–385

```
385 Объявляет событие APawn::ReceiveUnpossessed для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1302590"></a>

## APawn::ReceiveControllerChanged

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 390 · prototype

```
void APawn::ReceiveControllerChanged(AController * OldController,AController * NewController)
```

Явное объявление · строки 390–390

```
390 Объявляет событие APawn::ReceiveControllerChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1302591"></a>

## APawn::NotifyControllerChanged

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 397 · prototype

```
void APawn::NotifyControllerChanged()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343649)

Комментарий исходника

```
Call to notify about a change in controller, on both the server and owning client. This calls the above event and delegate
```

<a id="sym-1302592"></a>

## APawn::ReceiveRestarted

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 402 · prototype

```
void APawn::ReceiveRestarted()
```

Явное объявление · строки 402–402

```
402 Объявляет событие APawn::ReceiveRestarted для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1302593"></a>

## APawn::NotifyRestarted

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 412 · prototype

```
void APawn::NotifyRestarted()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343635)

Комментарий исходника

```
Notifies other systems that a pawn has been restarted. By default this is called on the server for all pawns and the owning client for player pawns.
This can be overridden by subclasses to delay the notification of restart until data has loaded/replicated
```

<a id="sym-1302594"></a>

## APawn::Restart

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 415 · prototype

```
void APawn::Restart()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343667)

Комментарий исходника

```
Called when the Pawn is being restarted (usually by being possessed by a Controller). This is called on the server for all pawns and the owning client for player pawns
```

<a id="sym-1302595"></a>

## APawn::PawnClientRestart

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 418 · prototype

```
void APawn::PawnClientRestart()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343634)

Комментарий исходника

```
Called on the owning client of a player-controlled Pawn when it is restarted, this calls Restart()
```

<a id="sym-1302596"></a>

## APawn::DispatchRestart

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 421 · prototype

```
void APawn::DispatchRestart(bool bCallClientRestart)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343636)

Комментарий исходника

```
Wrapper function to call correct restart functions, enable bCallClientRestart if this is a locally owned player pawn or equivalent
```

<a id="sym-1302597"></a>

## APawn::IsLocallyControlled

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 426 · prototype

```
bool APawn::IsLocallyControlled() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343614)

Комментарий исходника

```
Returns true if controlled by a local (not network) Controller.
```

<a id="sym-1302598"></a>

## APawn::GetPlatformUserId

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 434 · prototype

```
FPlatformUserId APawn::GetPlatformUserId() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343615)

Комментарий исходника

```
Returns the Platform User ID of the PlayerController that is controlling this character.

Returns an invalid Platform User ID if this character is not controlled by a local player.
```

<a id="sym-1302599"></a>

## APawn::IsPlayerControlled

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 438 · prototype

```
bool APawn::IsPlayerControlled() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343616)

Комментарий исходника

```
Returns true if controlled by a human player (possessed by a PlayerController).	This returns true for players controlled by remote clients
```

<a id="sym-1302600"></a>

## APawn::IsBotControlled

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 442 · prototype

```
bool APawn::IsBotControlled() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343617)

Комментарий исходника

```
Returns true if controlled by a bot.
```

<a id="sym-1302601"></a>

## APawn::GetViewRotation

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 448 · prototype

```
FRotator APawn::GetViewRotation() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343626)

Комментарий исходника

```
Get the view rotation of the Pawn (direction they are looking, normally Controller->ControlRotation).
@return The view rotation of the Pawn.
```

<a id="sym-1302602"></a>

## APawn::GetPawnViewLocation

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 451 · prototype

```
FVector APawn::GetPawnViewLocation() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343625)

Комментарий исходника

```
Returns	Pawn's eye location
```

<a id="sym-1302603"></a>

## APawn::GetBaseAimRotation

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 459 · prototype

```
FRotator APawn::GetBaseAimRotation() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343675)

Комментарий исходника

```
Return the aim rotation for the Pawn.
If we have a controller, by default we aim at the player's 'eyes' direction
that is by default the Pawn rotation for AI, and camera (crosshair) rotation for human players.
```

<a id="sym-1302604"></a>

## APawn::InFreeCam

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 462 · prototype

```
bool APawn::InFreeCam() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343676)

Комментарий исходника

```
Returns true if player is viewing this Pawn in FreeCam
```

<a id="sym-1302605"></a>

## APawn::FaceRotation

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 465 · prototype

```
void APawn::FaceRotation(FRotator NewControlRotation,float DeltaTime=0.f)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343678)

Комментарий исходника

```
Updates Pawn's rotation to the given rotation, assumed to be the Controller's ControlRotation. Respects the bUseControllerRotation* settings.
```

<a id="sym-1302606"></a>

## APawn::DetachFromControllerPendingDestroy

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 469 · prototype

```
void APawn::DetachFromControllerPendingDestroy()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343679)

Комментарий исходника

```
Call this function to detach safely pawn from its controller, knowing that we will be destroyed soon.
```

<a id="sym-1302607"></a>

## APawn::SpawnDefaultController

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 473 · prototype

```
void APawn::SpawnDefaultController()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343627)

Комментарий исходника

```
Spawn default controller for this Pawn, and get possessed by it.
```

<a id="sym-1302608"></a>

## APawn::GetDamageInstigator

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 477 · prototype

```
AController * APawn::GetDamageInstigator(AController * InstigatedBy,const UDamageType & DamageType) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343680)

Комментарий исходника

```
Get the controller instigating the damage. If the damage is caused by the world and the supplied controller is nullptr or is this pawn's controller, uses LastHitBy as the instigator.
```

<a id="sym-1302609"></a>

## APawn::CreatePlayerInputComponent

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 480 · prototype

```
UInputComponent * APawn::CreatePlayerInputComponent()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343654)

Комментарий исходника

```
Creates an InputComponent that can be used for custom input bindings. Called upon possession by a PlayerController. Return null if you don't want one.
```

<a id="sym-1302610"></a>

## APawn::DestroyPlayerInputComponent

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 483 · prototype

```
void APawn::DestroyPlayerInputComponent()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343655)

Комментарий исходника

```
Destroys the player input component and removes any references to it.
```

<a id="sym-1302611"></a>

## APawn::SetupPlayerInputComponent

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 486 · function

```
void APawn::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

AST · строки 486–486

```
486 Пустое тело функции.
```

<a id="sym-1302612"></a>

## APawn::AddMovementInput

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 499 · prototype

```
void APawn::AddMovementInput(FVector WorldDirection,float ScaleValue=1.0f,bool bForce=false)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1344.md#sym-1343658)

Комментарий исходника

```
Add movement input along the given world direction vector (usually normalized) scaled by 'ScaleValue'. If ScaleValue < 0, movement will be in the opposite direction.
Base Pawn classes won't automatically apply movement, it's up to the user to do so in a Tick event. Subclasses such as Character and DefaultPawn automatically handle this input and move.

@param WorldDirection	Direction in world space to apply input
@param ScaleValue		Scale to apply to input. This can be used for analog input, ie a value of 0.5 applies half the normal value, while -1.0 would reverse the direction.
@param bForce			If true always add the input, ignoring the result of IsMoveInputIgnored().
@see GetPendingMovementInputVector(), GetLastMovementInputVector(), ConsumeMovementInputVector()
```

<a id="sym-1302613"></a>

## APawn::GetPendingMovementInputVector

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 509 · prototype

```
FVector APawn::GetPendingMovementInputVector() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343659)

Комментарий исходника

```
Return the pending input vector in world space. This is the most up-to-date value of the input vector, pending ConsumeMovementInputVector() which clears it,
Usually only a PawnMovementComponent will want to read this value, or the Pawn itself if it is responsible for movement.

@return The pending input vector in world space.
@see AddMovementInput(), GetLastMovementInputVector(), ConsumeMovementInputVector()
```

<a id="sym-1302614"></a>

## APawn::GetLastMovementInputVector

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 521 · prototype

```
FVector APawn::GetLastMovementInputVector() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343660)

Комментарий исходника

```
Return the last input vector in world space that was processed by ConsumeMovementInputVector(), which is usually done by the Pawn or PawnMovementComponent.
Any user that needs to know about the input that last affected movement should use this function.
For example an animation update would want to use this, since by default the order of updates in a frame is:
PlayerController (device input) -> MovementComponent -> Pawn -> Mesh (animations)

@return The last input vector in world space that was processed by ConsumeMovementInputVector().
@see AddMovementInput(), GetPendingMovementInputVector(), ConsumeMovementInputVector()
```

<a id="sym-1302615"></a>

## APawn::ConsumeMovementInputVector

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 530 · prototype

```
FVector APawn::ConsumeMovementInputVector()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343661)

Комментарий исходника

```
Returns the pending input vector and resets it to zero.
This should be used during a movement update (by the Pawn or PawnMovementComponent) to prevent accumulation of control input between frames.
Copies the pending input vector to the saved input vector (GetLastMovementInputVector()).
@return The pending input vector.
```

<a id="sym-1302616"></a>

## APawn::AddControllerPitchInput

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 539 · prototype

```
void APawn::AddControllerPitchInput(float Val)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343664)

Комментарий исходника

```
Add input (affecting Pitch) to the Controller's ControlRotation, if it is a local PlayerController.
This value is multiplied by the PlayerController's InputPitchScale value.
@param Val Amount to add to Pitch. This value is multiplied by the PlayerController's InputPitchScale value.
@see PlayerController::InputPitchScale
```

<a id="sym-1302617"></a>

## APawn::AddControllerYawInput

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 548 · prototype

```
void APawn::AddControllerYawInput(float Val)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343665)

Комментарий исходника

```
Add input (affecting Yaw) to the Controller's ControlRotation, if it is a local PlayerController.
This value is multiplied by the PlayerController's InputYawScale value.
@param Val Amount to add to Yaw. This value is multiplied by the PlayerController's InputYawScale value.
@see PlayerController::InputYawScale
```

<a id="sym-1302618"></a>

## APawn::AddControllerRollInput

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 557 · prototype

```
void APawn::AddControllerRollInput(float Val)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343666)

Комментарий исходника

```
Add input (affecting Roll) to the Controller's ControlRotation, if it is a local PlayerController.
This value is multiplied by the PlayerController's InputRollScale value.
@param Val Amount to add to Roll. This value is multiplied by the PlayerController's InputRollScale value.
@see PlayerController::InputRollScale
```

<a id="sym-1302619"></a>

## APawn::IsMoveInputIgnored

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 561 · prototype

```
bool APawn::IsMoveInputIgnored() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343656)

Комментарий исходника

```
Helper to see if move input is ignored. If our controller is a PlayerController, checks Controller->IsMoveInputIgnored().
```

<a id="sym-1302620"></a>

## APawn::GetOverrideInputComponentClass

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 564 · prototype

```
TSubclassOf<UInputComponent> APawn::GetOverrideInputComponentClass() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343657)

<a id="sym-1302621"></a>

## APawn::Internal_AddMovementInput

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 587 · prototype

```
void APawn::Internal_AddMovementInput(FVector WorldAccel,bool bForce=false)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1344.md#sym-1343662)

Комментарий исходника

```
Internal function meant for use only within Pawn or by a PawnMovementComponent. Adds movement input if not ignored, or if forced.
```

<a id="sym-1302622"></a>

## APawn::Internal_GetPendingMovementInputVector

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 590 · function

```
FVector APawn::Internal_GetPendingMovementInputVector() const
```

AST · строки 590–590

```
590 Возвращает ControlInputVector
```

<a id="sym-1302623"></a>

## APawn::Internal_GetLastMovementInputVector

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 593 · function

```
FVector APawn::Internal_GetLastMovementInputVector() const
```

AST · строки 593–593

```
593 Возвращает LastControlInputVector
```

<a id="sym-1302624"></a>

## APawn::Internal_ConsumeMovementInputVector

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 596 · prototype

```
FVector APawn::Internal_ConsumeMovementInputVector()
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1344.md#sym-1343663)

Комментарий исходника

```
Internal function meant for use only within Pawn or by a PawnMovementComponent. LastControlInputVector is updated with initial value of ControlInputVector. Returns ControlInputVector and resets it to zero.
```

<a id="sym-1302625"></a>

## APawn::MoveIgnoreActorAdd

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 599 · prototype

```
void APawn::MoveIgnoreActorAdd(AActor * ActorToIgnore)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343694)

Комментарий исходника

```
Add an Actor to ignore by Pawn's movement collision
```

<a id="sym-1302626"></a>

## APawn::MoveIgnoreActorRemove

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 602 · prototype

```
void APawn::MoveIgnoreActorRemove(AActor * ActorToIgnore)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343695)

Комментарий исходника

```
Remove an Actor to ignore by Pawn's movement collision
```

<a id="sym-1302627"></a>

## APawn::GetController

Source/Runtime/Engine/Classes/GameFramework/Pawn.h, строка 610 · function

```
AController * APawn::GetController() const
```

AST · строки 610–613

```
612 Возвращает Controller
```

<a id="sym-1302628"></a>

## UPawnMovementComponent::SetUpdatedComponent

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 49 · prototype

```
void UPawnMovementComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321452)

Комментарий исходника

```
Overridden to only allow registration with components owned by a Pawn.
```

<a id="sym-1302629"></a>

## UPawnMovementComponent::AddInputVector

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 60 · prototype

```
void UPawnMovementComponent::AddInputVector(FVector WorldVector,bool bForce=false)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1322.md#sym-1321456)

Комментарий исходника

```
Adds the given vector to the accumulated input in world space. Input vectors are usually between 0 and 1 in magnitude. 
They are accumulated during a frame then applied as acceleration during the movement update.

@param WorldVector		Direction in world space to apply input
@param bForce			If true always add the input, ignoring the result of IsMoveInputIgnored().
@see APawn::AddMovementInput()
```

<a id="sym-1302630"></a>

## UPawnMovementComponent::GetPendingInputVector

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 69 · prototype

```
FVector UPawnMovementComponent::GetPendingInputVector() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321457)

Комментарий исходника

```
Return the pending input vector in world space. This is the most up-to-date value of the input vector, pending ConsumeMovementInputVector() which clears it.
PawnMovementComponents implementing movement usually want to use either this or ConsumeInputVector() as these functions represent the most recent state of input.
@return The pending input vector in world space.
@see AddInputVector(), ConsumeInputVector(), GetLastInputVector()
```

<a id="sym-1302631"></a>

## UPawnMovementComponent::GetLastInputVector

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 78 · prototype

```
FVector UPawnMovementComponent::GetLastInputVector() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321458)

Комментарий исходника

```
Return the last input vector in world space that was processed by ConsumeInputVector(), which is usually done by the Pawn or PawnMovementComponent.
Any user that needs to know about the input that last affected movement should use this function.
@return The last input vector in world space that was processed by ConsumeInputVector().
@see AddInputVector(), ConsumeInputVector(), GetPendingInputVector()
```

<a id="sym-1302632"></a>

## UPawnMovementComponent::ConsumeInputVector

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 86 · prototype

```
FVector UPawnMovementComponent::ConsumeInputVector()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321459)

Комментарий исходника

```
Returns the pending input vector and resets it to zero.
This should be used during a movement update (by the Pawn or PawnMovementComponent) to prevent accumulation of control input between frames.
Copies the pending input vector to the saved input vector (GetLastMovementInputVector()).
@return The pending input vector.
```

<a id="sym-1302633"></a>

## UPawnMovementComponent::IsMoveInputIgnored

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 90 · prototype

```
bool UPawnMovementComponent::IsMoveInputIgnored() const
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1322.md#sym-1321455)

Комментарий исходника

```
Helper to see if move input is ignored. If there is no Pawn or UpdatedComponent, returns true, otherwise defers to the Pawn's implementation of IsMoveInputIgnored().
```

<a id="sym-1302634"></a>

## UPawnMovementComponent::GetPawnOwner

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 94 · prototype

```
class:APawn * UPawnMovementComponent::GetPawnOwner() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321454)

Комментарий исходника

```
Return the Pawn that owns UpdatedComponent.
```

<a id="sym-1302635"></a>

## UPawnMovementComponent::NotifyBumpedPawn

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 97 · function

```
void UPawnMovementComponent::NotifyBumpedPawn(APawn * BumpedPawn)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1302636"></a>

## UPawnMovementComponent::RequestPathMove

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 100 · prototype

```
void UPawnMovementComponent::RequestPathMove(const FVector & MoveInput)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321460)

Комментарий исходника

```
UNavMovementComponent override for input operations
```

<a id="sym-1302637"></a>

## UPawnMovementComponent::OnTeleported

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 102 · prototype

```
void UPawnMovementComponent::OnTeleported()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321461)

<a id="sym-1302638"></a>

## UPawnMovementComponent::ApplyAsyncPhysicsStateAction

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 105 · prototype

```
void UPawnMovementComponent::ApplyAsyncPhysicsStateAction(const UPrimitiveComponent * ActionComponent,const FName & BoneName,const EPhysicsStateAction ActionType,const FVector & ActionDatas,const FVector & ActionPosition=FVector::Zero ())
```

[Разбор связанной реализации](symbols-1322.md#sym-1321464)

Комментарий исходника

```
Apply the async physics state action onto the solver
```

<a id="sym-1302639"></a>

## UPawnMovementComponent::GetController

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 115 · prototype

```
AController * UPawnMovementComponent::GetController() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321462)

Комментарий исходника

```
Returns this component's associated controller, typically from the owning Pawn. May be null. May be overridden for special handling when the controller isn't paired with the Pawn that owns this component.
```

<a id="sym-1302640"></a>

## UPawnMovementComponent::MarkForClientCameraUpdate

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 121 · prototype

```
void UPawnMovementComponent::MarkForClientCameraUpdate()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321463)

Комментарий исходника

```
Attempts to mark the PlayerCameraManager as dirty, if the controller has one.
This will have no effect if called from the server.
```

<a id="sym-1302641"></a>

## UPawnMovementComponent::Serialize

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 125 · prototype

```
void UPawnMovementComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321453)

<a id="sym-1302642"></a>

## UPawnMovementComponent::ServerAsyncPhysicsStateAction

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 131 · prototype

```
void UPawnMovementComponent::ServerAsyncPhysicsStateAction(const UPrimitiveComponent * ActionComponent,const FName BoneName,const FAsyncPhysicsTimestamp Timestamp,const EPhysicsStateAction ActionType,const FVector ActionDatas,const FVector ActionPosition=FVector::Zero ())
```

Явное объявление · строки 131–131

```
131 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerAsyncPhysicsStateAction_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1322.md#sym-1321465)

<a id="sym-1302643"></a>

## UPawnMovementComponent::MulticastAsyncPhysicsStateAction

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 136 · prototype

```
void UPawnMovementComponent::MulticastAsyncPhysicsStateAction(const UPrimitiveComponent * ActionComponent,const FName BoneName,const FAsyncPhysicsTimestamp Timestamp,const EPhysicsStateAction ActionType,const FVector ActionDatas,const FVector ActionPosition=FVector::Zero ())
```

Явное объявление · строки 136–136

```
136 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется MulticastAsyncPhysicsStateAction_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1322.md#sym-1321466)

<a id="sym-1302644"></a>

## UPawnMovementComponent::ExecuteAsyncPhysicsStateAction

Source/Runtime/Engine/Classes/GameFramework/PawnMovementComponent.h, строка 140 · prototype

```
void UPawnMovementComponent::ExecuteAsyncPhysicsStateAction(const UPrimitiveComponent * ActionComponent,const FName & BoneName,const FAsyncPhysicsTimestamp & Timestamp,const EPhysicsStateAction ActionType,const FVector & ActionDatas,const FVector & ActionPosition=FVector::Zero ())
```

[Разбор связанной реализации](symbols-1322.md#sym-1321467)

Комментарий исходника

```
Execute the async physics state action at a given timestamp
```

<a id="sym-1302645"></a>

## APhysicsVolume::LoadedFromAnotherClass

Source/Runtime/Engine/Classes/GameFramework/PhysicsVolume.h, строка 22 · prototype

```
void APhysicsVolume::LoadedFromAnotherClass(const FName & OldClassName)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346219)

<a id="sym-1302646"></a>

## APhysicsVolume::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/PhysicsVolume.h, строка 26 · prototype

```
void APhysicsVolume::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346220)

<a id="sym-1302647"></a>

## APhysicsVolume::Destroyed

Source/Runtime/Engine/Classes/GameFramework/PhysicsVolume.h, строка 27 · prototype

```
void APhysicsVolume::Destroyed()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346221)

<a id="sym-1302648"></a>

## APhysicsVolume::EndPlay

Source/Runtime/Engine/Classes/GameFramework/PhysicsVolume.h, строка 28 · prototype

```
void APhysicsVolume::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346222)

<a id="sym-1302649"></a>

## APhysicsVolume::GetGravityZ

Source/Runtime/Engine/Classes/GameFramework/PhysicsVolume.h, строка 58 · prototype

```
float APhysicsVolume::GetGravityZ() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346224)

Комментарий исходника

```
@Returns the Z component of the current world gravity.
```

<a id="sym-1302650"></a>

## APhysicsVolume::ActorEnteredVolume

Source/Runtime/Engine/Classes/GameFramework/PhysicsVolume.h, строка 61 · prototype

```
void APhysicsVolume::ActorEnteredVolume(class AActor * Other)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346225)

Комментарий исходника

```
Called when actor enters a volume
```

<a id="sym-1302651"></a>

## APhysicsVolume::ActorLeavingVolume

Source/Runtime/Engine/Classes/GameFramework/PhysicsVolume.h, строка 64 · prototype

```
void APhysicsVolume::ActorLeavingVolume(class AActor * Other)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346226)

Комментарий исходника

```
Called when actor leaves a volume, Other can be NULL
```

<a id="sym-1302652"></a>

## APhysicsVolume::IsOverlapInVolume

Source/Runtime/Engine/Classes/GameFramework/PhysicsVolume.h, строка 67 · prototype

```
bool APhysicsVolume::IsOverlapInVolume(const class USceneComponent & TestComponent) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346223)

Комментарий исходника

```
Given a known overlap with the given component, validate that it meets the rules imposed by bPhysicsOnContact.
```

<a id="sym-1302653"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 60 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FCanUnpause)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanUnpause). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1302654"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 63 · prototype

```
DECLARE_DELEGATE_ThreeParams(FGetAudioListenerPos,FVector &,FVector &,FVector &)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetAudioListenerPos,FVector &,FVector &,FVector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1302655"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 65 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlayerController,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1302656"></a>

## FDynamicForceFeedbackDetails::FDynamicForceFeedbackDetails

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 90 · function

```
FDynamicForceFeedbackDetails::FDynamicForceFeedbackDetails()
```

AST · строки 90–96

```
91 Инициализирует — : bAffectsLeftLarge(true) , bAffectsLeftSmall(true) , bAffectsRightLarge(true) , bAffectsRightSmall(true) , Intensity(0.f)
96 Пустое тело функции.
```

<a id="sym-1302657"></a>

## FDynamicForceFeedbackDetails::Update

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 98 · prototype

```
void FDynamicForceFeedbackDetails::Update(FForceFeedbackValues & Values) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346723)

<a id="sym-1302658"></a>

## FInputModeDataBase::~FInputModeDataBase

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 105 · prototype

```
FInputModeDataBase::~FInputModeDataBase()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1302659"></a>

## FInputModeDataBase::ApplyInputMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 108 · prototype

```
void FInputModeDataBase::ApplyInputMode(class FReply & SlateOperations,class UGameViewportClient & GameViewportClient) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1302660"></a>

## FInputModeDataBase::ShouldFlushInputOnViewportFocus

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 110 · function

```
bool FInputModeDataBase::ShouldFlushInputOnViewportFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–110

```
110 Возвращает true
```

<a id="sym-1302661"></a>

## FInputModeDataBase::SetFocusAndLocking

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 113 · prototype

```
void FInputModeDataBase::SetFocusAndLocking(FReply & SlateOperations,TSharedPtr<class SWidget> InWidgetToFocus,bool bLockMouseToViewport,TSharedRef<class SViewport> InViewportWidget) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346702)

Комментарий исходника

```
Utility functions for derived classes.
```

<a id="sym-1302662"></a>

## FInputModeDataBase::GetDebugDisplayName

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 121 · prototype

```
const FString & FInputModeDataBase::GetDebugDisplayName() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346703)

Комментарий исходника

```
Returns the name of this input mode for debug display when you call the "showdebug input" command.
```

<a id="sym-1302663"></a>

## FInputModeUIOnly::FInputModeUIOnly

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 128 · prototype

```
FInputModeUIOnly::FInputModeUIOnly()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346706)

<a id="sym-1302664"></a>

## FInputModeUIOnly::~FInputModeUIOnly

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 130 · prototype

```
FInputModeUIOnly::~FInputModeUIOnly()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346704)

<a id="sym-1302665"></a>

## FInputModeUIOnly::SetWidgetToFocus

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 133 · prototype

```
FInputModeUIOnly & FInputModeUIOnly::SetWidgetToFocus(TSharedPtr<SWidget> InWidgetToFocus)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346705)

Комментарий исходника

```
Widget to focus
```

<a id="sym-1302666"></a>

## FInputModeUIOnly::SetLockMouseToViewportBehavior

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 136 · prototype

```
FInputModeUIOnly & FInputModeUIOnly::SetLockMouseToViewportBehavior(EMouseLockMode InMouseLockMode)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346707)

Комментарий исходника

```
Sets the mouse locking behavior of the viewport
```

<a id="sym-1302667"></a>

## FInputModeUIOnly::GetDebugDisplayName

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 139 · prototype

```
const FString & FInputModeUIOnly::GetDebugDisplayName() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346708)

<a id="sym-1302668"></a>

## FInputModeUIOnly::ApplyInputMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 146 · prototype

```
void FInputModeUIOnly::ApplyInputMode(FReply & SlateOperations,class UGameViewportClient & GameViewportClient) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346709)

<a id="sym-1302669"></a>

## FInputModeGameAndUI::FInputModeGameAndUI

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 183 · prototype

```
FInputModeGameAndUI::FInputModeGameAndUI()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346710)

<a id="sym-1302670"></a>

## FInputModeGameAndUI::~FInputModeGameAndUI

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 185 · prototype

```
FInputModeGameAndUI::~FInputModeGameAndUI()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346711)

<a id="sym-1302671"></a>

## FInputModeGameAndUI::SetWidgetToFocus

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 188 · function

```
FInputModeGameAndUI & FInputModeGameAndUI::SetWidgetToFocus(TSharedPtr<SWidget> InWidgetToFocus)
```

Границы Ctags · строки 188–188

```
188 Записывает в WidgetToFocus значение InWidgetToFocus
188 Возвращает *this
```

<a id="sym-1302672"></a>

## FInputModeGameAndUI::SetLockMouseToViewportBehavior

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 191 · function

```
FInputModeGameAndUI & FInputModeGameAndUI::SetLockMouseToViewportBehavior(EMouseLockMode InMouseLockMode)
```

Границы Ctags · строки 191–191

```
191 Записывает в MouseLockMode значение InMouseLockMode
191 Возвращает *this
```

<a id="sym-1302673"></a>

## FInputModeGameAndUI::SetHideCursorDuringCapture

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 194 · function

```
FInputModeGameAndUI & FInputModeGameAndUI::SetHideCursorDuringCapture(bool InHideCursorDuringCapture)
```

Границы Ctags · строки 194–194

```
194 Записывает в bHideCursorDuringCapture значение InHideCursorDuringCapture
194 Возвращает *this
```

<a id="sym-1302674"></a>

## FInputModeGameAndUI::ShouldFlushInputOnViewportFocus

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 196 · function

```
bool FInputModeGameAndUI::ShouldFlushInputOnViewportFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 196–196

```
196 Возвращает false
```

<a id="sym-1302675"></a>

## FInputModeGameAndUI::GetDebugDisplayName

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 199 · prototype

```
const FString & FInputModeGameAndUI::GetDebugDisplayName() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346713)

<a id="sym-1302676"></a>

## FInputModeGameAndUI::ApplyInputMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 208 · prototype

```
void FInputModeGameAndUI::ApplyInputMode(FReply & SlateOperations,class UGameViewportClient & GameViewportClient) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346712)

<a id="sym-1302677"></a>

## FInputModeGameOnly::FInputModeGameOnly

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 214 · prototype

```
FInputModeGameOnly::FInputModeGameOnly()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346714)

<a id="sym-1302678"></a>

## FInputModeGameOnly::~FInputModeGameOnly

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 216 · prototype

```
FInputModeGameOnly::~FInputModeGameOnly()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346715)

<a id="sym-1302679"></a>

## FInputModeGameOnly::SetConsumeCaptureMouseDown

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 219 · function

```
FInputModeGameOnly & FInputModeGameOnly::SetConsumeCaptureMouseDown(bool InConsumeCaptureMouseDown)
```

Границы Ctags · строки 219–219

```
219 Записывает в bConsumeCaptureMouseDown значение InConsumeCaptureMouseDown
219 Возвращает *this
```

<a id="sym-1302680"></a>

## FInputModeGameOnly::GetDebugDisplayName

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 222 · prototype

```
const FString & FInputModeGameOnly::GetDebugDisplayName() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346716)

<a id="sym-1302681"></a>

## FInputModeGameOnly::ApplyInputMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 228 · prototype

```
void FInputModeGameOnly::ApplyInputMode(FReply & SlateOperations,class UGameViewportClient & GameViewportClient) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346717)

<a id="sym-1302682"></a>

## FAsyncPhysicsTimestamp::IsValid

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 237 · function

```
bool FAsyncPhysicsTimestamp::IsValid() const
```

AST · строки 237–240

```
239 Возвращает ServerFrame != INDEX_NONE && LocalFrame != INDEX_NONE
```

<a id="sym-1302683"></a>

## APlayerController::APlayerController

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 268 · prototype

```
APlayerController::APlayerController(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1347.md#sym-1346350)

Комментарий исходника

```
Default Constructor
```

<a id="sym-1302684"></a>

## APlayerController::SetTargetViewRotation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 306 · prototype

```
void APlayerController::SetTargetViewRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346648)

Комментарий исходника

```
Setter for TargetViewRotation. Marks it dirty if APlayerController is configured to use push-based dirtiness.
```

<a id="sym-1302685"></a>

## APlayerController::OnReplicationStartedForIris

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 381 · prototype

```
void APlayerController::OnReplicationStartedForIris(const FOnReplicationStartedParams &)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346728)

<a id="sym-1302686"></a>

## APlayerController::FDynamicForceFeedbackAction::Update

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 404 · prototype

```
bool APlayerController::FDynamicForceFeedbackAction::Update(const float DeltaTime,FForceFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346609)

Комментарий исходника

```
Updates Values with this action's details.
@param DeltaTime	Time since last update
@param Values	Values structure to update
@return Returns false if the elapsed time has exceeded the total time.
```

<a id="sym-1302687"></a>

## APlayerController::ServerSetSpectatorWaiting

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 450 · prototype

```
void APlayerController::ServerSetSpectatorWaiting(bool bWaiting)
```

Комментарий исходника

```
Indicate that the Spectator is waiting to join/respawn.
```

<a id="sym-1302688"></a>

## APlayerController::ClientSetSpectatorWaiting

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 454 · prototype

```
void APlayerController::ClientSetSpectatorWaiting(bool bWaiting)
```

Комментарий исходника

```
Indicate that the Spectator is waiting to join/respawn.
```

<a id="sym-1302689"></a>

## APlayerController::GetDeprecatedInputYawScale

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 498 · prototype

```
float APlayerController::GetDeprecatedInputYawScale() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346531)

Комментарий исходника

```
A getter for the deprecated InputYawScale property. This should only be used if UInputSettings::bEnableLegacyInputScales is turned on.
```

<a id="sym-1302690"></a>

## APlayerController::GetDeprecatedInputPitchScale

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 503 · prototype

```
float APlayerController::GetDeprecatedInputPitchScale() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346532)

Комментарий исходника

```
A getter for the deprecated InputPitchScale property. This should only be used if UInputSettings::bEnableLegacyInputScales is turned on.
```

<a id="sym-1302691"></a>

## APlayerController::GetDeprecatedInputRollScale

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 508 · prototype

```
float APlayerController::GetDeprecatedInputRollScale() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346533)

Комментарий исходника

```
A getter for the deprecated InputRollScale property. This should only be used if UInputSettings::bEnableLegacyInputScales is turned on.
```

<a id="sym-1302692"></a>

## APlayerController::SetDeprecatedInputYawScale

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 513 · prototype

```
void APlayerController::SetDeprecatedInputYawScale(float NewValue)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346534)

Комментарий исходника

```
A getter for the deprecated InputYawScale property. This should only be used if UInputSettings::bEnableLegacyInputScales is turned on.
```

<a id="sym-1302693"></a>

## APlayerController::SetDeprecatedInputPitchScale

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 518 · prototype

```
void APlayerController::SetDeprecatedInputPitchScale(float NewValue)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346535)

Комментарий исходника

```
A getter for the deprecated InputPitchScale property. This should only be used if UInputSettings::bEnableLegacyInputScales is turned on.
```

<a id="sym-1302694"></a>

## APlayerController::SetDeprecatedInputRollScale

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 523 · prototype

```
void APlayerController::SetDeprecatedInputRollScale(float NewValue)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346536)

Комментарий исходника

```
A getter for the deprecated InputRollScale property. This should only be used if UInputSettings::bEnableLegacyInputScales is turned on.
```

<a id="sym-1302695"></a>

## APlayerController::SetMotionControlsEnabled

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 553 · prototype

```
void APlayerController::SetMotionControlsEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346497)

<a id="sym-1302696"></a>

## APlayerController::EnableCheats

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 618 · prototype

```
void APlayerController::EnableCheats()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346402)

Комментарий исходника

```
Run from the console to try and manually enable cheats which are disabled by default in multiplayer, games can override this
```

<a id="sym-1302697"></a>

## APlayerController::UnFreeze

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 621 · prototype

```
void APlayerController::UnFreeze()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346413)

Комментарий исходника

```
Timer used by RoundEnded and Inactive states to accept player input again
```

<a id="sym-1302698"></a>

## APlayerController::GetMinRespawnDelay

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 624 · prototype

```
float APlayerController::GetMinRespawnDelay()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346674)

Комментарий исходника

```
Calculate minimal respawn delay
```

<a id="sym-1302699"></a>

## APlayerController::FOV

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 628 · prototype

```
void APlayerController::FOV(float NewFOV)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346435)

Комментарий исходника

```
Set the field of view to NewFOV
```

<a id="sym-1302700"></a>

## APlayerController::RestartLevel

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 632 · prototype

```
void APlayerController::RestartLevel()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346454)

Комментарий исходника

```
Restarts the current level
```

<a id="sym-1302701"></a>

## APlayerController::LocalTravel

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 636 · prototype

```
void APlayerController::LocalTravel(const FString & URL)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346455)

Комментарий исходника

```
Causes the client to travel to the given URL
```

<a id="sym-1302702"></a>

## APlayerController::ServerExecRPC

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 640 · prototype

```
void APlayerController::ServerExecRPC(const FString & Msg)
```

Явное объявление · строки 640–640

```
640 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerExecRPC_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346452)

<a id="sym-1302703"></a>

## APlayerController::ServerExec

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 644 · prototype

```
void APlayerController::ServerExec(const FString & Msg)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346453)

Комментарий исходника

```
Executes command on server (non shipping builds only)
```

<a id="sym-1302704"></a>

## APlayerController::ClientReturnToMainMenuWithTextReason

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 648 · prototype

```
void APlayerController::ClientReturnToMainMenuWithTextReason(const FText & ReturnReason)
```

Явное объявление · строки 648–648

```
648 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientReturnToMainMenuWithTextReason_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346456)

<a id="sym-1302705"></a>

## APlayerController::ClientRepObjRef

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 652 · prototype

```
void APlayerController::ClientRepObjRef(UObject * Object)
```

Явное объявление · строки 652–652

```
652 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientRepObjRef_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346722)

<a id="sym-1302706"></a>

## APlayerController::SetPause

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 658 · prototype

```
bool APlayerController::SetPause(bool bPause,FCanUnpause CanUnpauseDelegate=FCanUnpause ())
```

[Разбор связанной реализации](symbols-1347.md#sym-1346457)

Комментарий исходника

```
Locally try to pause game (call serverpause to pause network game); returns success indicator.  Calls GameModeBase's SetPause().
@return true if succeeded to pause
```

<a id="sym-1302707"></a>

## APlayerController::Pause

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 662 · prototype

```
void APlayerController::Pause()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346459)

Комментарий исходника

```
Command to try to pause the game.
```

<a id="sym-1302708"></a>

## APlayerController::SetName

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 666 · prototype

```
void APlayerController::SetName(const FString & S)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346462)

Комментарий исходника

```
Tries to set the player's name to the given name.
```

<a id="sym-1302709"></a>

## APlayerController::SwitchLevel

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 670 · prototype

```
void APlayerController::SwitchLevel(const FString & URL)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346465)

Комментарий исходника

```
SwitchLevel to the given MapURL.
```

<a id="sym-1302710"></a>

## APlayerController::NotifyLoadedWorld

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 677 · prototype

```
void APlayerController::NotifyLoadedWorld(FName WorldPackageName,bool bFinalDest)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346466)

Комментарий исходника

```
Called to notify the server when the client has loaded a new world via seamless traveling
@param WorldPackageName the name of the world package that was loaded
@param bFinalDest whether this world is the destination map for the travel (i.e. not the transition level)
```

<a id="sym-1302711"></a>

## APlayerController::PlayerTick

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 683 · prototype

```
void APlayerController::PlayerTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346485)

Комментарий исходника

```
Processes player input (immediately after PlayerInput gets ticked) and calls UpdateRotation().
PlayerTick is only called if the PlayerController has a PlayerInput object. Therefore, it will only be called for locally controlled PlayerControllers.
```

<a id="sym-1302712"></a>

## APlayerController::PreProcessInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 686 · prototype

```
void APlayerController::PreProcessInput(const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346505)

Комментарий исходника

```
Method called prior to processing input
```

<a id="sym-1302713"></a>

## APlayerController::PostProcessInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 689 · prototype

```
void APlayerController::PostProcessInput(const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346506)

Комментарий исходника

```
Method called after processing input
```

<a id="sym-1302714"></a>

## APlayerController::SetCinematicMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 696 · prototype

```
void APlayerController::SetCinematicMode(bool bInCinematicMode,bool bAffectsMovement,bool bAffectsTurning)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346508)

Комментарий исходника

```
Adjust input based on cinematic mode 
@param	bInCinematicMode	specify true if the player is entering cinematic mode; false if the player is leaving cinematic mode.
@param	bAffectsMovement	specify true to disable movement in cinematic mode, enable it when leaving
@param	bAffectsTurning		specify true to disable turning in cinematic mode or enable it when leaving
```

<a id="sym-1302715"></a>

## APlayerController::ResetIgnoreInputFlags

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 699 · prototype

```
void APlayerController::ResetIgnoreInputFlags()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346507)

Комментарий исходника

```
Reset move and look input ignore flags to defaults
```

<a id="sym-1302716"></a>

## APlayerController::GetHitResultAtScreenPosition

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 702 · prototype

```
bool APlayerController::GetHitResultAtScreenPosition(const FVector2D ScreenPosition,const ECollisionChannel TraceChannel,const FCollisionQueryParams & CollisionQueryParams,FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346480)

Комментарий исходника

```
Returns hit results from doing a collision query at a certain location on the screen
```

<a id="sym-1302717"></a>

## APlayerController::GetHitResultAtScreenPosition

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 703 · prototype

```
bool APlayerController::GetHitResultAtScreenPosition(const FVector2D ScreenPosition,const ECollisionChannel TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346481)

<a id="sym-1302718"></a>

## APlayerController::GetHitResultAtScreenPosition

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 704 · prototype

```
bool APlayerController::GetHitResultAtScreenPosition(const FVector2D ScreenPosition,const ETraceTypeQuery TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346482)

<a id="sym-1302719"></a>

## APlayerController::GetHitResultAtScreenPosition

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 705 · prototype

```
bool APlayerController::GetHitResultAtScreenPosition(const FVector2D ScreenPosition,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346483)

<a id="sym-1302720"></a>

## APlayerController::GetHitResultUnderCursor

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 708 · prototype

```
bool APlayerController::GetHitResultUnderCursor(ECollisionChannel TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346469)

<a id="sym-1302721"></a>

## APlayerController::GetHitResultUnderCursorByChannel

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 712 · prototype

```
bool APlayerController::GetHitResultUnderCursorByChannel(ETraceTypeQuery TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346470)

Комментарий исходника

```
Performs a collision query under the mouse cursor, looking on a trace channel
```

<a id="sym-1302722"></a>

## APlayerController::GetHitResultUnderCursorForObjects

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 716 · prototype

```
bool APlayerController::GetHitResultUnderCursorForObjects(const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346471)

Комментарий исходника

```
Performs a collision query under the mouse cursor, looking for object types
```

<a id="sym-1302723"></a>

## APlayerController::GetHitResultUnderFinger

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 719 · prototype

```
bool APlayerController::GetHitResultUnderFinger(ETouchIndex::Type FingerIndex,ECollisionChannel TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346472)

<a id="sym-1302724"></a>

## APlayerController::GetHitResultUnderFingerByChannel

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 723 · prototype

```
bool APlayerController::GetHitResultUnderFingerByChannel(ETouchIndex::Type FingerIndex,ETraceTypeQuery TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346473)

Комментарий исходника

```
Performs a collision query under the finger, looking on a trace channel
```

<a id="sym-1302725"></a>

## APlayerController::GetHitResultUnderFingerForObjects

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 727 · prototype

```
bool APlayerController::GetHitResultUnderFingerForObjects(ETouchIndex::Type FingerIndex,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346474)

Комментарий исходника

```
Performs a collision query under the finger, looking for object types
```

<a id="sym-1302726"></a>

## APlayerController::DeprojectMousePositionToWorld

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 731 · prototype

```
bool APlayerController::DeprojectMousePositionToWorld(FVector & WorldLocation,FVector & WorldDirection) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346475)

Комментарий исходника

```
Convert current mouse 2D position to World Space 3D position and direction. Returns false if unable to determine value. *
```

<a id="sym-1302727"></a>

## APlayerController::DeprojectScreenPositionToWorld

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 735 · prototype

```
bool APlayerController::DeprojectScreenPositionToWorld(float ScreenX,float ScreenY,FVector & WorldLocation,FVector & WorldDirection) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346476)

Комментарий исходника

```
Convert 2D screen position to World Space 3D position and direction. Returns false if unable to determine value. *
```

<a id="sym-1302728"></a>

## APlayerController::ProjectWorldLocationToScreen

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 742 · prototype

```
bool APlayerController::ProjectWorldLocationToScreen(FVector WorldLocation,FVector2D & ScreenLocation,bool bPlayerViewportRelative=false) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346477)

Комментарий исходника

```
Convert a World Space 3D position into a 2D Screen Space position.
@return true if the world coordinate was successfully projected to the screen.
```

<a id="sym-1302729"></a>

## APlayerController::ProjectWorldLocationToScreenWithDistance

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 748 · prototype

```
bool APlayerController::ProjectWorldLocationToScreenWithDistance(FVector WorldLocation,FVector & ScreenLocation,bool bPlayerViewportRelative=false) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346478)

Комментарий исходника

```
Convert a World Space 3D position into a 3D Screen Space position.
@return true if the world coordinate was successfully projected to the screen.
```

<a id="sym-1302730"></a>

## APlayerController::PostProcessWorldToScreen

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 754 · prototype

```
bool APlayerController::PostProcessWorldToScreen(FVector WorldLocation,FVector2D & ScreenLocation,bool bPlayerViewportRelative) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346479)

Комментарий исходника

```
After successful world to screen projection, allows custom post-processing of the resulting ScreenLocation.
@return Whether projected location remains valid.
```

<a id="sym-1302731"></a>

## APlayerController::SetMouseLocation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 758 · prototype

```
void APlayerController::SetMouseLocation(const int X,const int Y)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346484)

Комментарий исходника

```
Positions the mouse cursor in screen space, in pixels.
```

<a id="sym-1302732"></a>

## APlayerController::UpdateRotation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 764 · prototype

```
void APlayerController::UpdateRotation(float DeltaTime)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346395)

Комментарий исходника

```
Updates the rotation of player, based on ControlRotation after RotationInput has been applied.
This may then be modified by the PlayerCamera, and is passed to Pawn->FaceRotation().
```

<a id="sym-1302733"></a>

## APlayerController::IsStreamingSourceEnabled

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 772 · function

```
bool APlayerController::IsStreamingSourceEnabled() const
```

AST · строки 772–772

```
772 Возвращает bEnableStreamingSource
```

<a id="sym-1302734"></a>

## APlayerController::StreamingSourceShouldActivate

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 780 · function

```
bool APlayerController::StreamingSourceShouldActivate() const
```

AST · строки 780–780

```
780 Возвращает bEnableStreamingSource && bStreamingSourceShouldActivate
```

<a id="sym-1302735"></a>

## APlayerController::StreamingSourceShouldBlockOnSlowStreaming

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 788 · function

```
bool APlayerController::StreamingSourceShouldBlockOnSlowStreaming() const
```

AST · строки 788–788

```
788 Возвращает bEnableStreamingSource && bStreamingSourceShouldBlockOnSlowStreaming
```

<a id="sym-1302736"></a>

## APlayerController::GetStreamingSourcePriority

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 796 · function

```
EStreamingSourcePriority APlayerController::GetStreamingSourcePriority() const
```

AST · строки 796–796

```
796 Возвращает StreamingSourcePriority
```

<a id="sym-1302737"></a>

## APlayerController::GetStreamingSourceLocationAndRotation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 803 · prototype

```
void APlayerController::GetStreamingSourceLocationAndRotation(FVector & OutLocation,FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346569)

Комментарий исходника

```
Gets the streaming source location and rotation.
Default implementation returns APlayerController::GetPlayerViewPoint but can be overriden in child classes.
```

<a id="sym-1302738"></a>

## APlayerController::GetStreamingSourceShapes

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 811 · prototype

```
void APlayerController::GetStreamingSourceShapes(TArray<FStreamingSourceShape> & OutShapes) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346570)

Комментарий исходника

```
Gets the streaming source priority.
Default implementation returns StreamingSourceShapes but can be overriden in child classes.
@return the streaming source priority.
```

<a id="sym-1302739"></a>

## APlayerController::GetStreamingSources

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 817 · prototype

```
bool APlayerController::GetStreamingSources(TArray<FWorldPartitionStreamingSource> & OutStreamingSources) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346572)

Комментарий исходника

```
Gets the PlayerController's streaming sources
@return the streaming sources.
```

<a id="sym-1302740"></a>

## APlayerController::GetStreamingSourcesInternal

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 820 · prototype

```
bool APlayerController::GetStreamingSourcesInternal(TArray<FWorldPartitionStreamingSource> & OutStreamingSources) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346573)

<a id="sym-1302741"></a>

## APlayerController::GetStreamingSource

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 821 · prototype

```
bool APlayerController::GetStreamingSource(FWorldPartitionStreamingSource & OutStreamingSource) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346571)

<a id="sym-1302742"></a>

## APlayerController::GetStreamingSourceOwner

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 822 · function

```
const UObject * APlayerController::GetStreamingSourceOwner() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 822–822

```
822 Возвращает this
```

<a id="sym-1302743"></a>

## APlayerController::BeginPlayingState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 825 · prototype

```
void APlayerController::BeginPlayingState()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346671)

Комментарий исходника

```
Pawn has been possessed, so changing state to NAME_Playing. Start it walking and begin playing with it.
```

<a id="sym-1302744"></a>

## APlayerController::EndPlayingState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 828 · prototype

```
void APlayerController::EndPlayingState()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346663)

Комментарий исходника

```
Leave playing state.
```

<a id="sym-1302745"></a>

## APlayerController::HasNetOwner

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 831 · prototype

```
bool APlayerController::HasNetOwner() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346355)

Комментарий исходника

```
Overridden to return that player controllers are capable of RPCs
```

<a id="sym-1302746"></a>

## APlayerController::StartFire

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 836 · prototype

```
void APlayerController::StartFire(uint8 FireModeNum=0)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346545)

Комментарий исходника

```
Fire the player's currently selected weapon with the optional firemode.
```

<a id="sym-1302747"></a>

## APlayerController::LevelStreamingStatusChanged

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 839 · prototype

```
void APlayerController::LevelStreamingStatusChanged(class ULevelStreaming * LevelObject,bool bNewShouldBeLoaded,bool bNewShouldBeVisible,bool bNewShouldBlockOnLoad,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346556)

Комментарий исходника

```
Notify player of change to level
```

<a id="sym-1302748"></a>

## APlayerController::LevelStreamingStatusChanged

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 840 · prototype

```
void APlayerController::LevelStreamingStatusChanged(class ULevelStreaming * LevelObject,bool bNewShouldBeLoaded,bool bNewShouldBeVisible,bool bNewShouldBlockOnLoad,bool bNewShouldBlockOnUnload,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346557)

<a id="sym-1302749"></a>

## APlayerController::DelayedPrepareMapChange

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 843 · prototype

```
void APlayerController::DelayedPrepareMapChange()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346559)

Комментарий исходника

```
Used to wait until a map change can be prepared when one was already in progress
```

<a id="sym-1302750"></a>

## APlayerController::GetSeamlessTravelActorList

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 856 · prototype

```
void APlayerController::GetSeamlessTravelActorList(bool bToEntry,TArray<class AActor * > & ActorList)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346563)

Комментарий исходника

```
Called on client during seamless level transitions to get the list of Actors that should be moved into the new level
PlayerControllers, Role < ROLE_Authority Actors, and any non-Actors that are inside an Actor that is in the list
(i.e. Object.Outer == Actor in the list)
are all automatically moved regardless of whether they're included here
only dynamic actors in the PersistentLevel may be moved (this includes all actors spawned during gameplay)
this is called for both parts of the transition because actors might change while in the middle (e.g. players might join or leave the game)
@see also GameModeBase::GetSeamlessTravelActorList() (the function that's called on servers)
@param bToEntry true if we are going from old level -> entry, false if we are going from entry -> new level
@param ActorList (out) list of actors to maintain
```

<a id="sym-1302751"></a>

## APlayerController::SeamlessTravelTo

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 863 · prototype

```
void APlayerController::SeamlessTravelTo(class APlayerController * NewPC)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346564)

Комментарий исходника

```
Called when seamless traveling and we are being replaced by the specified PC
clean up any persistent state (post process chains on LocalPlayers, for example)
(not called if PlayerController is the same for the from and to GameModes)
```

<a id="sym-1302752"></a>

## APlayerController::SeamlessTravelFrom

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 870 · prototype

```
void APlayerController::SeamlessTravelFrom(class APlayerController * OldPC)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346565)

Комментарий исходника

```
Called when seamless traveling and the specified PC is being replaced by this one
copy over data that should persist
(not called if PlayerController is the same for the from and to GameModes)
```

<a id="sym-1302753"></a>

## APlayerController::PostSeamlessTravel

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 876 · prototype

```
void APlayerController::PostSeamlessTravel()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346566)

Комментарий исходника

```
Called after this player controller has transitioned through seamless travel, but before that player is initialized
This is called both when a new player controller is created, and when it is maintained
```

<a id="sym-1302754"></a>

## APlayerController::OnAddedToPlayerControllerList

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 881 · prototype

```
void APlayerController::OnAddedToPlayerControllerList()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346567)

Комментарий исходника

```
Called when player controller gets added to its owning world player controller list.
```

<a id="sym-1302755"></a>

## APlayerController::OnRemovedFromPlayerControllerList

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 886 · prototype

```
void APlayerController::OnRemovedFromPlayerControllerList()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346568)

Комментарий исходника

```
Called when player controller gets removed from its owning world player controller list.
```

<a id="sym-1302756"></a>

## APlayerController::ClientEnableNetworkVoice

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 893 · prototype

```
void APlayerController::ClientEnableNetworkVoice(bool bEnable)
```

Явное объявление · строки 893–893

```
893 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientEnableNetworkVoice_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346574)

<a id="sym-1302757"></a>

## APlayerController::ClientAckUpdateLevelVisibility

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 901 · prototype

```
void APlayerController::ClientAckUpdateLevelVisibility(FName PackageName,FNetLevelVisibilityTransactionId TransactionId,bool bClientAckCanMakeVisible)
```

Явное объявление · строки 901–901

```
901 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientAckUpdateLevelVisibility_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346363)

<a id="sym-1302758"></a>

## APlayerController::StartTalking

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 904 · prototype

```
void APlayerController::StartTalking()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346575)

Комментарий исходника

```
Enable voice chat transmission
```

<a id="sym-1302759"></a>

## APlayerController::StopTalking

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 907 · prototype

```
void APlayerController::StopTalking()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346576)

Комментарий исходника

```
Disable voice chat transmission
```

<a id="sym-1302760"></a>

## APlayerController::ToggleSpeaking

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 914 · prototype

```
void APlayerController::ToggleSpeaking(bool bInSpeaking)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346577)

Комментарий исходника

```
Toggle voice chat on and off
@param bSpeaking enable or disable voice chat
```

<a id="sym-1302761"></a>

## APlayerController::ClientVoiceHandshakeComplete

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 924 · prototype

```
void APlayerController::ClientVoiceHandshakeComplete()
```

Явное объявление · строки 924–924

```
924 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientVoiceHandshakeComplete_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346578)

<a id="sym-1302762"></a>

## APlayerController::ServerMutePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 931 · prototype

```
void APlayerController::ServerMutePlayer(FUniqueNetIdRepl PlayerId)
```

Комментарий исходника

```
Tell the server to mute a player for this controller
@param PlayerId player id to mute
```

<a id="sym-1302763"></a>

## APlayerController::ServerUnmutePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 938 · prototype

```
void APlayerController::ServerUnmutePlayer(FUniqueNetIdRepl PlayerId)
```

Комментарий исходника

```
Tell the server to unmute a player for this controller
@param PlayerId player id to unmute
```

<a id="sym-1302764"></a>

## APlayerController::ClientMutePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 945 · prototype

```
void APlayerController::ClientMutePlayer(FUniqueNetIdRepl PlayerId)
```

Явное объявление · строки 945–945

```
945 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientMutePlayer_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346586)

<a id="sym-1302765"></a>

## APlayerController::ClientUnmutePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 952 · prototype

```
void APlayerController::ClientUnmutePlayer(FUniqueNetIdRepl PlayerId)
```

Явное объявление · строки 952–952

```
952 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUnmutePlayer_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346587)

<a id="sym-1302766"></a>

## APlayerController::ServerBlockPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 959 · prototype

```
void APlayerController::ServerBlockPlayer(FUniqueNetIdRepl PlayerId)
```

Комментарий исходника

```
Tell the client to block a player for this controller
@param PlayerId player id to block
```

<a id="sym-1302767"></a>

## APlayerController::ServerUnblockPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 966 · prototype

```
void APlayerController::ServerUnblockPlayer(FUniqueNetIdRepl PlayerId)
```

Комментарий исходника

```
Tell the client to unblock a player for this controller
@param PlayerId player id to unblock
```

<a id="sym-1302768"></a>

## APlayerController::ClientUnmutePlayers

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 973 · prototype

```
void APlayerController::ClientUnmutePlayers(const TArray<FUniqueNetIdRepl> & PlayerIds)
```

Явное объявление · строки 973–973

```
973 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUnmutePlayers_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346588)

<a id="sym-1302769"></a>

## APlayerController::GameplayMutePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 980 · prototype

```
void APlayerController::GameplayMutePlayer(const FUniqueNetIdRepl & PlayerNetId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346579)

Комментарий исходника

```
Mutes a remote player on the server and then tells the client to mute

@param PlayerNetId the remote player to mute
```

<a id="sym-1302770"></a>

## APlayerController::GameplayUnmutePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 987 · prototype

```
void APlayerController::GameplayUnmutePlayer(const FUniqueNetIdRepl & PlayerNetId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346580)

Комментарий исходника

```
Unmutes a remote player on the server and then tells the client to unmute

@param PlayerNetId the remote player to unmute
```

<a id="sym-1302771"></a>

## APlayerController::GameplayUnmuteAllPlayers

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 992 · prototype

```
void APlayerController::GameplayUnmuteAllPlayers()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346581)

Комментарий исходника

```
Unmutes all remote players muted due to gameplay rules on the server and then tells the client to unmute
```

<a id="sym-1302772"></a>

## APlayerController::GetPlayerControllerForMuting

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 999 · prototype

```
class:APlayerController * APlayerController::GetPlayerControllerForMuting(const FUniqueNetIdRepl & PlayerNetId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346593)

Комментарий исходника

```
Get a remote player controller on the server for muting

@param PlayerNetId the remote player to find
```

<a id="sym-1302773"></a>

## APlayerController::IsPlayerMuted

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1008 · prototype

```
bool APlayerController::IsPlayerMuted(const class FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346594)

Комментарий исходника

```
Is the specified player muted by this controlling player
for any reason (gameplay, system, etc), check voice interface IsMuted() for system mutes

@param PlayerId potentially muted player
@return true if player is muted, false otherwise
```

<a id="sym-1302774"></a>

## APlayerController::ConsoleKey

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1013 · prototype

```
void APlayerController::ConsoleKey(FKey Key)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346598)

Комментарий исходника

```
Console control commands, useful when remote debugging so you can't touch the console the normal way
```

<a id="sym-1302775"></a>

## APlayerController::SendToConsole

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1017 · prototype

```
void APlayerController::SendToConsole(const FString & Command)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346599)

Комментарий исходника

```
Sends a command to the console to execute if not shipping version
```

<a id="sym-1302776"></a>

## APlayerController::ClientAddTextureStreamingLoc

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1021 · prototype

```
void APlayerController::ClientAddTextureStreamingLoc(FVector InLoc,float Duration,bool bOverrideLocation)
```

Комментарий исходника

```
Adds a location to the texture streaming system for the specified duration.
```

<a id="sym-1302777"></a>

## APlayerController::ClientCancelPendingMapChange

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1025 · prototype

```
void APlayerController::ClientCancelPendingMapChange()
```

Явное объявление · строки 1025–1025

```
1025 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientCancelPendingMapChange_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346561)

<a id="sym-1302778"></a>

## APlayerController::ClientCapBandwidth

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1029 · prototype

```
void APlayerController::ClientCapBandwidth(int32 Cap)
```

Явное объявление · строки 1029–1029

```
1029 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientCapBandwidth_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346445)

<a id="sym-1302779"></a>

## APlayerController::ClientCommitMapChange

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1033 · prototype

```
void APlayerController::ClientCommitMapChange()
```

Явное объявление · строки 1033–1033

```
1033 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientCommitMapChange_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346560)

<a id="sym-1302780"></a>

## APlayerController::ClientFlushLevelStreaming

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1041 · prototype

```
void APlayerController::ClientFlushLevelStreaming()
```

Комментарий исходника

```
Tells the client to block until all pending level streaming actions are complete
happens at the end of the tick
primarily used to force update the client ASAP at join time
```

<a id="sym-1302781"></a>

## APlayerController::ClientForceGarbageCollection

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1045 · prototype

```
void APlayerController::ClientForceGarbageCollection()
```

Явное объявление · строки 1045–1045

```
1045 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientForceGarbageCollection_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346555)

<a id="sym-1302782"></a>

## APlayerController::ClientGameEnded

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1053 · prototype

```
void APlayerController::ClientGameEnded(class AActor * EndGameFocus,bool bIsWinner)
```

Явное объявление · строки 1053–1053

```
1053 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientGameEnded_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346468)

<a id="sym-1302783"></a>

## APlayerController::ClientGotoState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1060 · prototype

```
void APlayerController::ClientGotoState(FName NewState)
```

Явное объявление · строки 1060–1060

```
1060 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientGotoState_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346412)

<a id="sym-1302784"></a>

## APlayerController::ClientIgnoreLookInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1064 · prototype

```
void APlayerController::ClientIgnoreLookInput(bool bIgnore)
```

Явное объявление · строки 1064–1064

```
1064 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientIgnoreLookInput_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346551)

<a id="sym-1302785"></a>

## APlayerController::ClientIgnoreMoveInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1068 · prototype

```
void APlayerController::ClientIgnoreMoveInput(bool bIgnore)
```

Явное объявление · строки 1068–1068

```
1068 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientIgnoreMoveInput_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346550)

<a id="sym-1302786"></a>

## APlayerController::ClientMessage

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1077 · prototype

```
void APlayerController::ClientMessage(const FString & S,FName Type=NAME_None,float MsgLifeTime=0.f)
```

Явное объявление · строки 1077–1077

```
1077 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientMessage_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346427)

<a id="sym-1302787"></a>

## APlayerController::ClientStartCameraShake

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1087 · prototype

```
void APlayerController::ClientStartCameraShake(TSubclassOf<class UCameraShakeBase> Shake,float Scale=1.f,ECameraShakePlaySpace PlaySpace=ECameraShakePlaySpace::CameraLocal,FRotator UserPlaySpaceRot=FRotator::ZeroRotator)
```

Комментарий исходника

```
Play Camera Shake 
@param Shake - Camera shake animation to play
@param Scale - Scalar defining how "intense" to play the anim
@param PlaySpace - Which coordinate system to play the shake in (used for CameraAnims within the shake).
@param UserPlaySpaceRot - Matrix used when PlaySpace = CAPS_UserDefined
```

<a id="sym-1302788"></a>

## APlayerController::ClientStartCameraShakeFromSource

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1095 · prototype

```
void APlayerController::ClientStartCameraShakeFromSource(TSubclassOf<class UCameraShakeBase> Shake,class UCameraShakeSourceComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346633)

Комментарий исходника

```
Play Camera Shake localized to a given source
@param Shake - Camera shake animation to play
@param SourceComponent - The source from which the camera shakes originates
```

<a id="sym-1302789"></a>

## APlayerController::ClientPlaySound

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1104 · prototype

```
void APlayerController::ClientPlaySound(class USoundBase * Sound,float VolumeMultiplier=1.f,float PitchMultiplier=1.f)
```

Комментарий исходника

```
Play sound client-side (so only the client will hear it)
@param Sound	- Sound to play
@param VolumeMultiplier - Volume multiplier to apply to the sound
@param PitchMultiplier - Pitch multiplier to apply to the sound
```

<a id="sym-1302790"></a>

## APlayerController::ClientPlaySoundAtLocation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1114 · prototype

```
void APlayerController::ClientPlaySoundAtLocation(class USoundBase * Sound,FVector Location,float VolumeMultiplier=1.f,float PitchMultiplier=1.f)
```

Комментарий исходника

```
Play sound client-side at the specified location
@param Sound	- Sound to play
@param Location - Location to play the sound at
@param VolumeMultiplier - Volume multiplier to apply to the sound
@param PitchMultiplier - Pitch multiplier to apply to the sound
```

<a id="sym-1302791"></a>

## APlayerController::ClientPrepareMapChange

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1123 · prototype

```
void APlayerController::ClientPrepareMapChange(FName LevelName,bool bFirst,bool bLast)
```

Явное объявление · строки 1123–1123

```
1123 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientPrepareMapChange_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346558)

<a id="sym-1302792"></a>

## APlayerController::ClientPrestreamTextures

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1134 · prototype

```
void APlayerController::ClientPrestreamTextures(class AActor * ForcedActor,float ForceDuration,bool bEnableStreaming,int32 CinematicTextureGroups=0)
```

Явное объявление · строки 1134–1134

```
1134 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientPrestreamTextures_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346605)

<a id="sym-1302793"></a>

## APlayerController::ClientReset

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1138 · prototype

```
void APlayerController::ClientReset()
```

Явное объявление · строки 1138–1138

```
1138 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientReset_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346411)

<a id="sym-1302794"></a>

## APlayerController::ClientRestart

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1142 · prototype

```
void APlayerController::ClientRestart(class APawn * NewPawn)
```

Явное объявление · строки 1142–1142

```
1142 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientRestart_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346386)

<a id="sym-1302795"></a>

## APlayerController::ClientSetBlockOnAsyncLoading

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1149 · prototype

```
void APlayerController::ClientSetBlockOnAsyncLoading()
```

Явное объявление · строки 1149–1149

```
1149 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetBlockOnAsyncLoading_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346562)

<a id="sym-1302796"></a>

## APlayerController::ClientSetCameraFade

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1161 · prototype

```
void APlayerController::ClientSetCameraFade(bool bEnableFading,FColor FadeColor=FColor (ForceInit),FVector2D FadeAlpha=FVector2D (-1.0f,0.0f),float FadeTime=0,bool bFadeAudio=false,bool bHoldWhenFinished=false)
```

Явное объявление · строки 1161–1161

```
1161 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetCameraFade_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346443)

<a id="sym-1302797"></a>

## APlayerController::ClientSetCameraMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1168 · prototype

```
void APlayerController::ClientSetCameraMode(FName NewCamMode)
```

Явное объявление · строки 1168–1168

```
1168 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetCameraMode_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346440)

<a id="sym-1302798"></a>

## APlayerController::ClientSetCinematicMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1172 · prototype

```
void APlayerController::ClientSetCinematicMode(bool bInCinematicMode,bool bAffectsMovement,bool bAffectsTurning,bool bAffectsHUD)
```

Явное объявление · строки 1172–1172

```
1172 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetCinematicMode_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346554)

<a id="sym-1302799"></a>

## APlayerController::ClientSetForceMipLevelsToBeResident

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1183 · prototype

```
void APlayerController::ClientSetForceMipLevelsToBeResident(class UMaterialInterface * Material,float ForceDuration,int32 CinematicTextureGroups=0)
```

Явное объявление · строки 1183–1183

```
1183 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetForceMipLevelsToBeResident_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346604)

<a id="sym-1302800"></a>

## APlayerController::ClientSetHUD

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1187 · prototype

```
void APlayerController::ClientSetHUD(TSubclassOf<AHUD> NewHUDClass)
```

Явное объявление · строки 1187–1187

```
1187 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetHUD_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346418)

<a id="sym-1302801"></a>

## APlayerController::GetViewportSize

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1191 · prototype

```
void APlayerController::GetViewportSize(int32 & SizeX,int32 & SizeY) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346409)

Комментарий исходника

```
Helper to get the size of the HUD canvas for this player controller.  Returns 0 if there is no HUD
```

<a id="sym-1302802"></a>

## APlayerController::GetHUD

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1195 · prototype

```
AHUD * APlayerController::GetHUD() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346407)

Комментарий исходника

```
Gets the HUD currently being used by this player controller
```

<a id="sym-1302803"></a>

## APlayerController::GetHUD

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1199 · function

```
T * APlayerController::GetHUD() const
```

AST · строки 1199–1202

```
1201 Возвращает Cast<T>(MyHUD)
```

<a id="sym-1302804"></a>

## APlayerController::SetMouseCursorWidget

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1210 · prototype

```
void APlayerController::SetMouseCursorWidget(EMouseCursor::Type Cursor,class UUserWidget * CursorWidget)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346408)

Комментарий исходника

```
Sets the Widget for the Mouse Cursor to display 
@param Cursor - the cursor to set the widget for
@param CursorWidget - the widget to set the cursor to
```

<a id="sym-1302805"></a>

## APlayerController::ClientSetViewTarget

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1217 · prototype

```
void APlayerController::ClientSetViewTarget(class AActor * A,struct FViewTargetTransitionParams TransitionParams=FViewTargetTransitionParams ())
```

Явное объявление · строки 1217–1217

```
1217 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetViewTarget_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346510)

<a id="sym-1302806"></a>

## APlayerController::ClientSpawnGenericCameraLensEffect

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1221 · prototype

```
void APlayerController::ClientSpawnGenericCameraLensEffect(TSubclassOf<class AActor> LensEffectEmitterClass)
```

Комментарий исходника

```
Spawn a camera lens effect (e.g. blood).
```

<a id="sym-1302807"></a>

## APlayerController::ClientSpawnCameraLensEffect

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1224 · prototype

```
void APlayerController::ClientSpawnCameraLensEffect(TSubclassOf<class AEmitterCameraLensEffectBase> LensEffectEmitterClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1302808"></a>

## APlayerController::ClientClearCameraLensEffects

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1228 · prototype

```
void APlayerController::ClientClearCameraLensEffects()
```

Комментарий исходника

```
Removes all Camera Lens Effects.
```

<a id="sym-1302809"></a>

## APlayerController::ClientStopCameraShake

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1232 · prototype

```
void APlayerController::ClientStopCameraShake(TSubclassOf<class UCameraShakeBase> Shake,bool bImmediately=true)
```

Комментарий исходника

```
Stop camera shake on client.
```

<a id="sym-1302810"></a>

## APlayerController::ClientStopCameraShakesFromSource

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1236 · prototype

```
void APlayerController::ClientStopCameraShakesFromSource(class UCameraShakeSourceComponent * SourceComponent,bool bImmediately=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346634)

Комментарий исходника

```
Stop camera shake on client.
```

<a id="sym-1302811"></a>

## APlayerController::K2_ClientPlayForceFeedback

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1247 · prototype

```
void APlayerController::K2_ClientPlayForceFeedback(class UForceFeedbackEffect * ForceFeedbackEffect,FName Tag,bool bLooping,bool bIgnoreTimeDilation,bool bPlayWhilePaused)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346607)

Комментарий исходника

```
Play a force feedback pattern on the player's controller
@param	ForceFeedbackEffect		The force feedback pattern to play
@param	bLooping				Whether the pattern should be played repeatedly or be a single one shot
@param	bIgnoreTimeDilation		Whether the pattern should ignore time dilation
@param	bPlayWhilePaused		Whether the pattern should continue to play while the game is paused
@param	Tag						A tag that allows stopping of an effect.  If another effect with this Tag is playing, it will be stopped and replaced
```

<a id="sym-1302812"></a>

## APlayerController::ClientPlayForceFeedback_Internal

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1255 · prototype

```
void APlayerController::ClientPlayForceFeedback_Internal(class UForceFeedbackEffect * ForceFeedbackEffect,FForceFeedbackParameters Params=FForceFeedbackParameters ())
```

Комментарий исходника

```
Internal replicated version of client play force feedback event. 
Cannot be named ClientPlayForceFeedback as redirector for blueprint function version to K2_... does not work in that case
```

<a id="sym-1302813"></a>

## APlayerController::ClientPlayForceFeedback

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1264 · function

```
void APlayerController::ClientPlayForceFeedback(class UForceFeedbackEffect * ForceFeedbackEffect,FForceFeedbackParameters Params=FForceFeedbackParameters ())
```

Передаёт управление ClientPlayForceFeedback_Internal с аргументами ForceFeedbackEffect, Params. Сам вызов записан как отдельная инструкция.

AST · строки 1264–1267

```
1266 Вызывает ClientPlayForceFeedback_Internal(ForceFeedbackEffect, Params)
```

<a id="sym-1302814"></a>

## APlayerController::ClientStopForceFeedback

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1275 · prototype

```
void APlayerController::ClientStopForceFeedback(class UForceFeedbackEffect * ForceFeedbackEffect,FName Tag)
```

Комментарий исходника

```
Stops a playing force feedback pattern
@param	ForceFeedbackEffect		If set only patterns from that effect will be stopped
@param	Tag						If not none only the pattern with this tag will be stopped
```

<a id="sym-1302815"></a>

## APlayerController::PlayDynamicForceFeedback

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1291 · prototype

```
void APlayerController::PlayDynamicForceFeedback(float Intensity,float Duration,bool bAffectsLeftLarge,bool bAffectsLeftSmall,bool bAffectsRightLarge,bool bAffectsRightSmall,TEnumAsByte<EDynamicForceFeedbackAction::Type> Action,FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346615)

Комментарий исходника

```
Latent action that controls the playing of force feedback 
Begins playing when Start is called.  Calling Update or Stop if the feedback is not active will have no effect.
Completed will execute when Stop is called or the duration ends.
When Update is called the Intensity, Duration, and affect values will be updated with the current inputs
@param	Intensity				How strong the feedback should be.  Valid values are between 0.0 and 1.0
@param	Duration				How long the feedback should play for.  If the value is negative it will play until stopped
@param   bAffectsLeftLarge		Whether the intensity should be applied to the large left servo
@param   bAffectsLeftSmall		Whether the intensity should be applied to the small left servo
@param   bAffectsRightLarge		Whether the intensity should be applied to the large right servo
@param   bAffectsRightSmall		Whether the intensity should be applied to the small right servo
```

<a id="sym-1302816"></a>

## APlayerController::TestServerLevelVisibilityChange

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1297 · prototype

```
void APlayerController::TestServerLevelVisibilityChange(const FName PackageName,const FName FileName)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346616)

Комментарий исходника

```
~ This method is purely for debugging purposes.
~ It will trigger a ServerUpdateLevelVisibilityCall with the provided package name.
```

<a id="sym-1302817"></a>

## APlayerController::PlayDynamicForceFeedback

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1315 · prototype

```
FDynamicForceFeedbackHandle APlayerController::PlayDynamicForceFeedback(float Intensity,float Duration,bool bAffectsLeftLarge,bool bAffectsLeftSmall,bool bAffectsRightLarge,bool bAffectsRightSmall,EDynamicForceFeedbackAction::Type Action=EDynamicForceFeedbackAction::Start,FDynamicForceFeedbackHandle ActionHandle=0)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346617)

Комментарий исходника

```
Allows playing of a dynamic force feedback event from native code
Begins playing when Start is called.  Calling with Action set to Update or Stop if the feedback is not active will have no effect.
When Update is called the Intensity, Duration, and affect values will be updated
@param	Intensity				How strong the feedback should be.  Valid values are between 0.0 and 1.0
@param	Duration				How long the feedback should play for.  If the value is negative it will play until stopped
@param   bAffectsLeftLarge		Whether the intensity should be applied to the large left servo
@param   bAffectsLeftSmall		Whether the intensity should be applied to the small left servo
@param   bAffectsRightLarge		Whether the intensity should be applied to the large right servo
@param   bAffectsRightSmall		Whether the intensity should be applied to the small right servo
@param   Action					Whether to (re)start, update, or stop the action
@param	UniqueID				The ID returned by the start action when wanting to restart, update, or stop the action
@return  The index to pass in to the function to update the latent action in the future if needed. Returns 0 if the feedback was stopped
         or the specified UniqueID did not map to an action that can be started/updated.
```

<a id="sym-1302818"></a>

## APlayerController::PlayHapticEffect

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1324 · prototype

```
void APlayerController::PlayHapticEffect(class UHapticFeedbackEffect_Base * HapticEffect,EControllerHand Hand,float Scale=1.f,bool bLoop=false)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346618)

Комментарий исходника

```
Play a haptic feedback curve on the player's controller
@param	HapticEffect			The haptic effect to play
@param	Hand					Which hand to play the effect on
@param	Scale					Scale between 0.0 and 1.0 on the intensity of playback
```

<a id="sym-1302819"></a>

## APlayerController::StopHapticEffect

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1332 · prototype

```
void APlayerController::StopHapticEffect(EControllerHand Hand)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346619)

Комментарий исходника

```
Stops a playing haptic feedback curve
@param	HapticEffect			The haptic effect to stop
@param	Hand					Which hand to stop the effect for
```

<a id="sym-1302820"></a>

## APlayerController::SetHapticsByValue

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1343 · prototype

```
void APlayerController::SetHapticsByValue(const float Frequency,const float Amplitude,EControllerHand Hand)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346621)

Комментарий исходника

```
Sets the value of the haptics for the specified hand directly, using frequency and amplitude.  NOTE:  If a curve is already
playing for this hand, it will be cancelled in favour of the specified values.

@param	Frequency				The normalized frequency [0.0, 1.0] to play through the haptics system
@param	Amplitude				The normalized amplitude [0.0, 1.0] to set the haptic feedback to
@param	Hand					Which hand to play the effect on
```

<a id="sym-1302821"></a>

## APlayerController::SetDisableHaptics

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1351 · prototype

```
void APlayerController::SetDisableHaptics(bool bNewDisabled)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346620)

Комментарий исходника

```
Allows the player controller to disable all haptic requests from being fired, e.g. in the case of a level loading

@param	bNewDisabled	If TRUE, the haptics will stop and prevented from being enabled again until set to FALSE
```

<a id="sym-1302822"></a>

## APlayerController::SetControllerLightColor

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1358 · prototype

```
void APlayerController::SetControllerLightColor(FColor Color)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346622)

Комментарий исходника

```
Sets the light color of the player's controller
@param	Color					The color for the light to be
```

<a id="sym-1302823"></a>

## APlayerController::ResetControllerLightColor

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1364 · prototype

```
void APlayerController::ResetControllerLightColor()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346623)

Комментарий исходника

```
Resets the light color of the player's controller to default
```

<a id="sym-1302824"></a>

## APlayerController::SetControllerDeadZones

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1372 · prototype

```
void APlayerController::SetControllerDeadZones(const float LeftDeadZone,const float RightDeadZone)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346624)

Комментарий исходника

```
Sets the deadzones of the player's controller
@param	LeftDeadZone 	Inner DeadZone for the left analog stick
@param	RightDeadZone	Inner DeadZone for the right analog stick
```

<a id="sym-1302825"></a>

## APlayerController::ResetControllerDeadZones

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1378 · prototype

```
void APlayerController::ResetControllerDeadZones()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346625)

Комментарий исходника

```
Resets the player's controller deadzones to default
```

<a id="sym-1302826"></a>

## APlayerController::SetControllerTriggerReleaseThresholds

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1386 · prototype

```
void APlayerController::SetControllerTriggerReleaseThresholds(const float LeftThreshold,const float RightThreshold)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346626)

Комментарий исходника

```
Sets the trigger release thresholds of the player's controller
@param	LeftThreshold 	Release Threshold for the left trigger
@param	RightThreshold	Release Threshold for the right trigger
```

<a id="sym-1302827"></a>

## APlayerController::ResetControllerTriggerReleaseThresholds

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1392 · prototype

```
void APlayerController::ResetControllerTriggerReleaseThresholds()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346627)

Комментарий исходника

```
Resets the player's controller trigger release thresholds to default
```

<a id="sym-1302828"></a>

## APlayerController::SetControllerGyroAutoCalibration

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1399 · prototype

```
void APlayerController::SetControllerGyroAutoCalibration(bool bEnabled)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346628)

Комментарий исходника

```
Sets whether the player's controller's gyro auto calibration is enabled
@param	bEnabled	 	Whether gyro auto calibration should be enabled
```

<a id="sym-1302829"></a>

## APlayerController::ClientTravel

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1413 · prototype

```
void APlayerController::ClientTravel(const FString & URL,enum ETravelType TravelType,bool bSeamless=false,FGuid MapPackageGuid=FGuid ())
```

[Разбор связанной реализации](symbols-1347.md#sym-1346657)

Комментарий исходника

```
Travel to a different map or IP address. Calls the PreClientTravel event before doing anything.
NOTE: This is implemented as a locally executed wrapper for ClientTravelInternal, to avoid API compatability breakage

@param URL				A string containing the mapname (or IP address) to travel to, along with option key/value pairs
@param TravelType 		specifies whether the client should append URL options used in previous travels; if true is specified
						for the bSeamlesss parameter, this value must be TRAVEL_Relative.
@param bSeamless			Indicates whether to use seamless travel (requires TravelType of TRAVEL_Relative)
@param MapPackageGuid	The GUID of the map package to travel to - this is used to find the file when it has been autodownloaded,
							so it is only needed for clients
```

<a id="sym-1302830"></a>

## APlayerController::ClientTravelInternal

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1426 · prototype

```
void APlayerController::ClientTravelInternal(const FString & URL,enum ETravelType TravelType,bool bSeamless=false,FGuid MapPackageGuid=FGuid ())
```

Явное объявление · строки 1426–1426

```
1426 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientTravelInternal_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346658)

<a id="sym-1302831"></a>

## APlayerController::ClientUpdateLevelStreamingStatus

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1439 · prototype

```
void APlayerController::ClientUpdateLevelStreamingStatus(FName PackageName,bool bNewShouldBeLoaded,bool bNewShouldBeVisible,bool bNewShouldBlockOnLoad,int32 LODIndex,FNetLevelVisibilityTransactionId TransactionId=FNetLevelVisibilityTransactionId (),bool bNewShouldBlockOnUnload=false)
```

Явное объявление · строки 1439–1439

```
1439 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUpdateLevelStreamingStatus_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346361)

<a id="sym-1302832"></a>

## APlayerController::ClientUpdateMultipleLevelsStreamingStatus

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1446 · prototype

```
void APlayerController::ClientUpdateMultipleLevelsStreamingStatus(const TArray<FUpdateLevelStreamingLevelStatus> & LevelStatuses)
```

Явное объявление · строки 1446–1446

```
1446 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUpdateMultipleLevelsStreamingStatus_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346362)

<a id="sym-1302833"></a>

## APlayerController::ClientWasKicked

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1450 · prototype

```
void APlayerController::ClientWasKicked(const FText & KickReason)
```

Явное объявление · строки 1450–1450

```
1450 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientWasKicked_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346595)

<a id="sym-1302834"></a>

## APlayerController::ClientStartOnlineSession

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1454 · prototype

```
void APlayerController::ClientStartOnlineSession()
```

Явное объявление · строки 1454–1454

```
1454 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientStartOnlineSession_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346596)

<a id="sym-1302835"></a>

## APlayerController::ClientEndOnlineSession

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1458 · prototype

```
void APlayerController::ClientEndOnlineSession()
```

Явное объявление · строки 1458–1458

```
1458 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientEndOnlineSession_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346597)

<a id="sym-1302836"></a>

## APlayerController::ClientRetryClientRestart

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1462 · prototype

```
void APlayerController::ClientRetryClientRestart(class APawn * NewPawn)
```

Явное объявление · строки 1462–1462

```
1462 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientRetryClientRestart_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346385)

<a id="sym-1302837"></a>

## APlayerController::SafeRetryClientRestart

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1465 · prototype

```
void APlayerController::SafeRetryClientRestart()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346384)

Комментарий исходника

```
Call ClientRetryClientRestart, but only if the current pawn is not the currently acknowledged pawn (and throttled to avoid saturating the network).
```

<a id="sym-1302838"></a>

## APlayerController::ClientReceiveLocalizedMessage

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1469 · prototype

```
void APlayerController::ClientReceiveLocalizedMessage(TSubclassOf<ULocalMessage> Message,int32 Switch=0,class APlayerState * RelatedPlayerState_1=nullptr,class APlayerState * RelatedPlayerState_2=nullptr,class UObject * OptionalObject=nullptr)
```

Явное объявление · строки 1469–1469

```
1469 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientReceiveLocalizedMessage_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346424)

<a id="sym-1302839"></a>

## APlayerController::ServerAcknowledgePossession

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1473 · prototype

```
void APlayerController::ServerAcknowledgePossession(class APawn * P)
```

Комментарий исходника

```
acknowledge possession of pawn
```

<a id="sym-1302840"></a>

## APlayerController::ServerCamera

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1477 · prototype

```
void APlayerController::ServerCamera(FName NewMode)
```

Комментарий исходника

```
change mode of camera
```

<a id="sym-1302841"></a>

## APlayerController::ServerChangeName

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1481 · prototype

```
void APlayerController::ServerChangeName(const FString & S)
```

Комментарий исходника

```
Change name of server
```

<a id="sym-1302842"></a>

## APlayerController::ServerNotifyLoadedWorld

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1488 · prototype

```
void APlayerController::ServerNotifyLoadedWorld(FName WorldPackageName)
```

Комментарий исходника

```
Called to notify the server when the client has loaded a new world via seamless traveling
@param WorldPackageName the name of the world package that was loaded
```

<a id="sym-1302843"></a>

## APlayerController::ServerPause

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1492 · prototype

```
void APlayerController::ServerPause()
```

Комментарий исходника

```
Replicate pause request to the server
```

<a id="sym-1302844"></a>

## APlayerController::ServerRestartPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1496 · prototype

```
void APlayerController::ServerRestartPlayer()
```

Комментарий исходника

```
Attempts to restart this player, generally called from the client upon respawn request.
```

<a id="sym-1302845"></a>

## APlayerController::ServerSetSpectatorLocation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1500 · prototype

```
void APlayerController::ServerSetSpectatorLocation(FVector NewLoc,FRotator NewRot)
```

Комментарий исходника

```
When spectating, updates spectator location/rotation and pings the server to make sure spectating should continue.
```

<a id="sym-1302846"></a>

## APlayerController::SafeServerUpdateSpectatorState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1503 · prototype

```
void APlayerController::SafeServerUpdateSpectatorState()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346525)

Комментарий исходника

```
Calls ServerSetSpectatorLocation but throttles it to reduce bandwidth and only calls it when necessary.
```

<a id="sym-1302847"></a>

## APlayerController::ServerCheckClientPossession

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1507 · prototype

```
void APlayerController::ServerCheckClientPossession()
```

Комментарий исходника

```
Tells the server to make sure the possessed pawn is in sync with the client.
```

<a id="sym-1302848"></a>

## APlayerController::ServerCheckClientPossessionReliable

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1511 · prototype

```
void APlayerController::ServerCheckClientPossessionReliable()
```

Комментарий исходника

```
Reliable version of ServerCheckClientPossession to be used when there is no likely danger of spamming the network.
```

<a id="sym-1302849"></a>

## APlayerController::SafeServerCheckClientPossession

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1514 · prototype

```
void APlayerController::SafeServerCheckClientPossession()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346524)

Комментарий исходника

```
Call ServerCheckClientPossession on the server, but only if the current pawn is not the acknowledged pawn (and throttled to avoid saturating the network).
```

<a id="sym-1302850"></a>

## APlayerController::ServerShortTimeout

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1518 · prototype

```
void APlayerController::ServerShortTimeout()
```

Комментарий исходника

```
Notifies the server that the client has ticked gameplay code, and should no longer get the extended "still loading" timeout grace period
```

<a id="sym-1302851"></a>

## APlayerController::ServerUpdateCamera

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1523 · prototype

```
void APlayerController::ServerUpdateCamera(FVector_NetQuantize CamLoc,int32 CamPitchAndYaw)
```

Комментарий исходника

```
@TODO - combine pitch/yaw into one int, maybe also send location compressed
```

<a id="sym-1302852"></a>

## APlayerController::ServerUpdateLevelVisibility

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1533 · prototype

```
void APlayerController::ServerUpdateLevelVisibility(const FUpdateLevelVisibilityLevelInfo & LevelVisibility)
```

Комментарий исходника

```
Called when the client adds/removes a streamed level.
The server will only replicate references to Actors in visible levels so that it's impossible to send references to
Actors the client has not initialized.

@param LevelVisibility	Visibility state for the level whose state changed.
```

<a id="sym-1302853"></a>

## APlayerController::ServerUpdateMultipleLevelsVisibility

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1542 · prototype

```
void APlayerController::ServerUpdateMultipleLevelsVisibility(const TArray<FUpdateLevelVisibilityLevelInfo> & LevelVisibilities)
```

Комментарий исходника

```
Called when the client adds/removes a streamed level.  This version of the function allows you to pass the state of 
multiple levels at once, to reduce the number of RPC events that will be sent.

@param	LevelVisibilities	Visibility state for each level whose state has changed
```

<a id="sym-1302854"></a>

## APlayerController::ServerUpdateContainerVisibility

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1545 · prototype

```
void APlayerController::ServerUpdateContainerVisibility(UObject * Container,bool bVisible)
```

Явное объявление · строки 1545–1545

```
1545 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdateContainerVisibility_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346367)

<a id="sym-1302855"></a>

## APlayerController::ServerVerifyViewTarget

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1549 · prototype

```
void APlayerController::ServerVerifyViewTarget()
```

Комментарий исходника

```
Used by client to request server to confirm current viewtarget (server will respond with ClientSetViewTarget() ).
```

<a id="sym-1302856"></a>

## APlayerController::ServerViewNextPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1553 · prototype

```
void APlayerController::ServerViewNextPlayer()
```

Комментарий исходника

```
Move camera to next player on round ended or spectating
```

<a id="sym-1302857"></a>

## APlayerController::ServerViewPrevPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1557 · prototype

```
void APlayerController::ServerViewPrevPlayer()
```

Комментарий исходника

```
Move camera to previous player on round ended or spectating
```

<a id="sym-1302858"></a>

## APlayerController::ServerViewSelf

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1561 · prototype

```
void APlayerController::ServerViewSelf(struct FViewTargetTransitionParams TransitionParams=FViewTargetTransitionParams ())
```

Комментарий исходника

```
Move camera to current user
```

<a id="sym-1302859"></a>

## APlayerController::ClientTeamMessage

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1565 · prototype

```
void APlayerController::ClientTeamMessage(class APlayerState * SenderPlayerState,const FString & S,FName Type,float MsgLifeTime=0)
```

Явное объявление · строки 1565–1565

```
1565 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientTeamMessage_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1347.md#sym-1346428)

<a id="sym-1302860"></a>

## APlayerController::ServerToggleAILogging

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1569 · prototype

```
void APlayerController::ServerToggleAILogging()
```

Комментарий исходника

```
Used by UGameplayDebuggingControllerComponent to replicate messages for AI debugging in network games.
```

<a id="sym-1302861"></a>

## APlayerController::AddPitchInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1576 · prototype

```
void APlayerController::AddPitchInput(float Val)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346680)

Комментарий исходника

```
Add Pitch (look up) input. This value is multiplied by InputPitchScale.
@param Val Amount to add to Pitch. This value is multiplied by InputPitchScale.
```

<a id="sym-1302862"></a>

## APlayerController::AddYawInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1583 · prototype

```
void APlayerController::AddYawInput(float Val)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346681)

Комментарий исходника

```
Add Yaw (turn) input. This value is multiplied by InputYawScale.
@param Val Amount to add to Yaw. This value is multiplied by InputYawScale.
```

<a id="sym-1302863"></a>

## APlayerController::AddRollInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1590 · prototype

```
void APlayerController::AddRollInput(float Val)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346682)

Комментарий исходника

```
Add Roll input. This value is multiplied by InputRollScale.
@param Val Amount to add to Roll. This value is multiplied by InputRollScale.
```

<a id="sym-1302864"></a>

## APlayerController::IsInputKeyDown

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1594 · prototype

```
bool APlayerController::IsInputKeyDown(FKey Key) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346683)

Комментарий исходника

```
Returns true if the given key/button is pressed on the input of the controller (if present)
```

<a id="sym-1302865"></a>

## APlayerController::WasInputKeyJustPressed

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1598 · prototype

```
bool APlayerController::WasInputKeyJustPressed(FKey Key) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346684)

Комментарий исходника

```
Returns true if the given key/button was up last frame and down this frame.
```

<a id="sym-1302866"></a>

## APlayerController::WasInputKeyJustReleased

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1602 · prototype

```
bool APlayerController::WasInputKeyJustReleased(FKey Key) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346685)

Комментарий исходника

```
Returns true if the given key/button was down last frame and up this frame.
```

<a id="sym-1302867"></a>

## APlayerController::GetInputAnalogKeyState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1606 · prototype

```
float APlayerController::GetInputAnalogKeyState(FKey Key) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346686)

Комментарий исходника

```
Returns the analog value for the given key/button.  If analog isn't supported, returns 1 for down and 0 for up.
```

<a id="sym-1302868"></a>

## APlayerController::GetInputVectorKeyState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1610 · prototype

```
FVector APlayerController::GetInputVectorKeyState(FKey Key) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346687)

Комментарий исходника

```
Returns the vector value for the given key/button.
```

<a id="sym-1302869"></a>

## APlayerController::GetInputTouchState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1614 · prototype

```
void APlayerController::GetInputTouchState(ETouchIndex::Type FingerIndex,float & LocationX,float & LocationY,bool & bIsCurrentlyPressed) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346688)

Комментарий исходника

```
Retrieves the X and Y screen coordinates of the specified touch key. Returns false if the touch index is not down
```

<a id="sym-1302870"></a>

## APlayerController::GetInputTouchState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1615 · prototype

```
void APlayerController::GetInputTouchState(ETouchIndex::Type FingerIndex,double & LocationX,double & LocationY,bool & bIsCurrentlyPressed) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346689)

<a id="sym-1302871"></a>

## APlayerController::GetInputMotionState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1619 · prototype

```
void APlayerController::GetInputMotionState(FVector & Tilt,FVector & RotationRate,FVector & Gravity,FVector & Acceleration) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346690)

Комментарий исходника

```
Retrieves the current motion state of the player's input device
```

<a id="sym-1302872"></a>

## APlayerController::GetMousePosition

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1623 · prototype

```
bool APlayerController::GetMousePosition(float & LocationX,float & LocationY) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346692)

Комментарий исходника

```
Retrieves the X and Y screen coordinates of the mouse cursor. Returns false if there is no associated mouse device
```

<a id="sym-1302873"></a>

## APlayerController::GetMousePosition

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1624 · prototype

```
bool APlayerController::GetMousePosition(double & LocationX,double & LocationY) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346693)

<a id="sym-1302874"></a>

## APlayerController::GetInputKeyTimeDown

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1628 · prototype

```
float APlayerController::GetInputKeyTimeDown(FKey Key) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346691)

Комментарий исходника

```
Returns how long the given key/button has been down.  Returns 0 if it's up or it just went down this frame.
```

<a id="sym-1302875"></a>

## APlayerController::GetInputMouseDelta

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1632 · prototype

```
void APlayerController::GetInputMouseDelta(float & DeltaX,float & DeltaY) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346694)

Комментарий исходника

```
Retrieves how far the mouse moved this frame.
```

<a id="sym-1302876"></a>

## APlayerController::GetInputMouseDelta

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1633 · prototype

```
void APlayerController::GetInputMouseDelta(double & DeltaX,double & DeltaY) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346695)

<a id="sym-1302877"></a>

## APlayerController::GetInputAnalogStickState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1637 · prototype

```
void APlayerController::GetInputAnalogStickState(EControllerAnalogStick::Type WhichStick,float & StickX,float & StickY) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346696)

Комментарий исходника

```
Retrieves the X and Y displacement of the given analog stick.
```

<a id="sym-1302878"></a>

## APlayerController::GetInputAnalogStickState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1638 · prototype

```
void APlayerController::GetInputAnalogStickState(EControllerAnalogStick::Type WhichStick,double & StickX,double & StickY) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346697)

<a id="sym-1302879"></a>

## APlayerController::ActivateTouchInterface

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1642 · prototype

```
void APlayerController::ActivateTouchInterface(class UTouchInterface * NewTouchInterface)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346700)

Комментарий исходника

```
Activates a new touch interface for this player controller
```

<a id="sym-1302880"></a>

## APlayerController::SetVirtualJoystickVisibility

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1646 · prototype

```
void APlayerController::SetVirtualJoystickVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346701)

Комментарий исходника

```
Set the virtual joystick visibility.
```

<a id="sym-1302881"></a>

## APlayerController::SetInputMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1649 · prototype

```
void APlayerController::SetInputMode(const FInputModeDataBase & InData)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346718)

Комментарий исходника

```
Setup an input mode.
```

<a id="sym-1302882"></a>

## APlayerController::Camera

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1656 · prototype

```
void APlayerController::Camera(FName NewMode)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346437)

Комментарий исходника

```
Change Camera mode
@param	New camera mode to set
```

<a id="sym-1302883"></a>

## APlayerController::SetViewTargetWithBlend

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1667 · prototype

```
void APlayerController::SetViewTargetWithBlend(class AActor * NewViewTarget,float BlendTime=0,enum EViewTargetBlendFunction BlendFunc=VTBlend_Linear,float BlendExp=0,bool bLockOutgoing=false)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346509)

Комментарий исходника

```
Set the view target blending with variable control
@param NewViewTarget - new actor to set as view target
@param BlendTime - time taken to blend
@param BlendFunc - Cubic, Linear etc functions for blending
@param BlendExp -  Exponent, used by certain blend functions to control the shape of the curve. 
@param bLockOutgoing - If true, lock outgoing viewtarget to last frame's camera position for the remainder of the blend.
```

<a id="sym-1302884"></a>

## APlayerController::IncludeInNetConditionGroup

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1673 · prototype

```
void APlayerController::IncludeInNetConditionGroup(FName NetGroup)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346726)

Комментарий исходника

```
Make this player a member of a netcondition group. 
Any subobject registered in the group may now be replicated to this player's connection.
```

<a id="sym-1302885"></a>

## APlayerController::RemoveFromNetConditionGroup

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1676 · prototype

```
void APlayerController::RemoveFromNetConditionGroup(FName NetGroup)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346727)

Комментарий исходника

```
Remove this player from a netcondition group.
```

<a id="sym-1302886"></a>

## APlayerController::IsMemberOfNetConditionGroup

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1679 · function

```
bool APlayerController::IsMemberOfNetConditionGroup(FName NetGroup) const
```

AST · строки 1679–1682

```
1681 Возвращает NetConditionGroups.Find(NetGroup) != INDEX_NONE
```

<a id="sym-1302887"></a>

## APlayerController::GetNetConditionGroups

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1685 · function

```
const TArray<FName> & APlayerController::GetNetConditionGroups() const
```

Границы Ctags · строки 1685–1685

```
1685 Возвращает NetConditionGroups
```

<a id="sym-1302888"></a>

## APlayerController::Debug_GetMostRecentInputStack

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1691 · function

```
TConstArrayView<TWeakObjectPtr<const UInputComponent>> APlayerController::Debug_GetMostRecentInputStack() const
```

AST · строки 1691–1691

```
1691 Возвращает { LastUsedInputStack }
```

<a id="sym-1302889"></a>

## APlayerController::SetupInactiveStateInputComponent

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1719 · prototype

```
void APlayerController::SetupInactiveStateInputComponent(UInputComponent * InComponent)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346676)

Комментарий исходника

```
Sets up input bindings for the input component pushed on the stack in the inactive state.
```

<a id="sym-1302890"></a>

## APlayerController::UpdateStateInputComponents

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1722 · prototype

```
void APlayerController::UpdateStateInputComponents()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346669)

Комментарий исходника

```
Refresh state specific input components
```

<a id="sym-1302891"></a>

## APlayerController::CreateVirtualJoystick

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1742 · prototype

```
TSharedPtr<class SVirtualJoystick> APlayerController::CreateVirtualJoystick()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346405)

Комментарий исходника

```
Create virtual touch interface
```

<a id="sym-1302892"></a>

## APlayerController::PushInputComponent

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1764 · prototype

```
void APlayerController::PushInputComponent(UInputComponent * Input)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346677)

Комментарий исходника

```
Adds an inputcomponent to the top of the input stack.
```

<a id="sym-1302893"></a>

## APlayerController::PopInputComponent

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1767 · prototype

```
bool APlayerController::PopInputComponent(UInputComponent * Input)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346678)

Комментарий исходника

```
Removes given inputcomponent from the input stack (regardless of if it's the top, actually).
```

<a id="sym-1302894"></a>

## APlayerController::IsInputComponentInStack

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1770 · prototype

```
bool APlayerController::IsInputComponentInStack(const UInputComponent * Input) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346679)

Комментарий исходника

```
Returns true if the given input component is in this PlayerController's CurrentInputStack
```

<a id="sym-1302895"></a>

## APlayerController::FlushPressedKeys

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1773 · prototype

```
void APlayerController::FlushPressedKeys()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346486)

Комментарий исходника

```
Flushes the current key state.
```

<a id="sym-1302896"></a>

## APlayerController::ShouldFlushKeysWhenViewportFocusChanges

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1779 · function

```
bool APlayerController::ShouldFlushKeysWhenViewportFocusChanges() const
```

AST · строки 1779–1779

```
1779 Возвращает bShouldFlushInputWhenViewportFocusChanges
```

<a id="sym-1302897"></a>

## APlayerController::GetOverridePlayerInputClass

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1782 · prototype

```
TSubclassOf<UPlayerInput> APlayerController::GetOverridePlayerInputClass() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346487)

<a id="sym-1302898"></a>

## APlayerController::InputKey

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1787 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool APlayerController::InputKey(const FInputKeyParams & Params)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346488)

<a id="sym-1302899"></a>

## APlayerController::InputKey

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1791 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool APlayerController::InputKey(const FInputKeyEventArgs & Params)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346489)

Комментарий исходника

```
Handles a key press
```

<a id="sym-1302900"></a>

## APlayerController::InputTouch

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1795 · prototype

```
bool APlayerController::InputTouch(const FInputDeviceId DeviceId,const uint32 Handle,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint32 TouchpadIndex,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346490)

Комментарий исходника

```
Handles a touch screen action
```

<a id="sym-1302901"></a>

## APlayerController::InputTouch

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1816 · prototype

```
bool APlayerController::InputTouch(const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346491)

Комментарий исходника

```
Allow the player-controller to process a touch event received by the viewport-client.
If the player-controller uses the event, it should return true.  If true is returned, the viewport-client will not offer it to the next
candidate.

@param	TouchId - Identifier unique to this ongoing touch (i.e. device + finger).
@param	Type - What kind of touch event this is (see ETouchType).
@param	TouchLocation - Viewport-relative position of the touch.
@param	Force - How hard the touch is.
@param	Timestamp - The timestamp of when this input event was originally polled in the form of CPU cycles.
@return	True to consume the event, false to pass it on.
```

<a id="sym-1302902"></a>

## APlayerController::InputMotion

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1825 · prototype

```
bool APlayerController::InputMotion(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346494)

Комментарий исходника

```
Handles motion control
```

<a id="sym-1302903"></a>

## APlayerController::InputMotion

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1828 · prototype

```
bool APlayerController::InputMotion(const FInputDeviceId DeviceId,const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346495)

Комментарий исходника

```
Handles motion control
```

<a id="sym-1302904"></a>

## APlayerController::InputGesture

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1831 · prototype

```
bool APlayerController::InputGesture(const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346496)

Комментарий исходника

```
Handles a gesture input event, maps EGestureEvent to FKey and forwards to PlayerInput
```

<a id="sym-1302905"></a>

## APlayerController::SetPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1834 · prototype

```
void APlayerController::SetPlayer(UPlayer * InPlayer)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346649)

Комментарий исходника

```
Associate a new UPlayer with this PlayerController.
```

<a id="sym-1302906"></a>

## APlayerController::GetLocalPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1837 · prototype

```
class:ULocalPlayer * APlayerController::GetLocalPlayer() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346650)

Комментарий исходника

```
Returns the ULocalPlayer for this controller if it exists, or null otherwise
```

<a id="sym-1302907"></a>

## APlayerController::GetPlatformUserId

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1844 · prototype

```
FPlatformUserId APlayerController::GetPlatformUserId() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346651)

Комментарий исходника

```
Returns the platform user that is assigned to this Player Controller's Local Player.
If there is no local player, then this will return PLATFORMUSERID_NONE
```

<a id="sym-1302908"></a>

## APlayerController::SmoothTargetViewRotation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1851 · prototype

```
void APlayerController::SmoothTargetViewRotation(APawn * TargetPawn,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346382)

Комментарий исходника

```
Called client-side to smoothly interpolate received TargetViewRotation (result is in BlendedTargetViewRotation)
@param TargetPawn   is the pawn which is the current ViewTarget
@param DeltaSeconds is the time interval since the last smoothing update
```

<a id="sym-1302909"></a>

## APlayerController::ConsoleCommand

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1859 · prototype

```
FString APlayerController::ConsoleCommand(const FString & Command,bool bWriteToLog=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346372)

Комментарий исходника

```
Executes the Exec() command on the UPlayer object

@param Command command to execute (string of commands optionally separated by a | (pipe))
@param bWriteToLog write out to the log
```

<a id="sym-1302910"></a>

## APlayerController::PostLoad

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1862 · prototype

```
void APlayerController::PostLoad()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346391)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1302911"></a>

## APlayerController::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1863 · prototype

```
void APlayerController::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346641)

<a id="sym-1302912"></a>

## APlayerController::PostMigrate

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1865 · prototype

```
void APlayerController::PostMigrate(const FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346643)

<a id="sym-1302913"></a>

## APlayerController::GetActorEyesViewPoint

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1870 · prototype

```
void APlayerController::GetActorEyesViewPoint(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346392)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1302914"></a>

## APlayerController::CalcCamera

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1871 · prototype

```
void APlayerController::CalcCamera(float DeltaTime,struct FMinimalViewInfo & OutResult)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346393)

<a id="sym-1302915"></a>

## APlayerController::TickActor

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1872 · prototype

```
void APlayerController::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346655)

<a id="sym-1302916"></a>

## APlayerController::IsNetRelevantFor

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1873 · prototype

```
bool APlayerController::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346656)

<a id="sym-1302917"></a>

## APlayerController::FellOutOfWorld

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1874 · prototype

```
void APlayerController::FellOutOfWorld(const class UDamageType & dmgType)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346396)

<a id="sym-1302918"></a>

## APlayerController::Reset

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1875 · prototype

```
void APlayerController::Reset()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346410)

<a id="sym-1302919"></a>

## APlayerController::OnPossess

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1877 · prototype

```
void APlayerController::OnPossess(APawn * aPawn)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346387)

<a id="sym-1302920"></a>

## APlayerController::OnUnPossess

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1878 · prototype

```
void APlayerController::OnUnPossess()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346417)

<a id="sym-1302921"></a>

## APlayerController::CleanupPlayerState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1880 · prototype

```
void APlayerController::CleanupPlayerState()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346419)

<a id="sym-1302922"></a>

## APlayerController::EndPlay

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1881 · prototype

```
void APlayerController::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346433)

<a id="sym-1302923"></a>

## APlayerController::Destroyed

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1882 · prototype

```
void APlayerController::Destroyed()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346434)

<a id="sym-1302924"></a>

## APlayerController::OnActorChannelOpen

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1883 · prototype

```
void APlayerController::OnActorChannelOpen(class FInBunch & InBunch,class UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346420)

<a id="sym-1302925"></a>

## APlayerController::UseShortConnectTimeout

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1884 · prototype

```
bool APlayerController::UseShortConnectTimeout() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346421)

<a id="sym-1302926"></a>

## APlayerController::OnSerializeNewActor

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1885 · prototype

```
void APlayerController::OnSerializeNewActor(class FOutBunch & OutBunch)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346422)

<a id="sym-1302927"></a>

## APlayerController::OnNetCleanup

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1886 · prototype

```
void APlayerController::OnNetCleanup(class UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346423)

<a id="sym-1302928"></a>

## APlayerController::GetNetPriority

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1887 · prototype

```
float APlayerController::GetNetPriority(const FVector & ViewPos,const FVector & ViewDir,AActor * Viewer,AActor * ViewTarget,UActorChannel * InChannel,float Time,bool bLowBandwidth)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346351)

<a id="sym-1302929"></a>

## APlayerController::GetNetOwner

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1888 · prototype

```
const AActor * APlayerController::GetNetOwner() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346352)

<a id="sym-1302930"></a>

## APlayerController::GetNetOwningPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1889 · prototype

```
class:UPlayer * APlayerController::GetNetOwningPlayer()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346353)

<a id="sym-1302931"></a>

## APlayerController::GetNetOwningPlayerAnyRole

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1890 · prototype

```
class:UPlayer * APlayerController::GetNetOwningPlayerAnyRole()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346354)

<a id="sym-1302932"></a>

## APlayerController::GetNetConnection

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1891 · prototype

```
class:UNetConnection * APlayerController::GetNetConnection() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346356)

<a id="sym-1302933"></a>

## APlayerController::DestroyNetworkActorHandled

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1892 · prototype

```
bool APlayerController::DestroyNetworkActorHandled()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346357)

<a id="sym-1302934"></a>

## APlayerController::DisplayDebug

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1893 · prototype

```
void APlayerController::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346552)

<a id="sym-1302935"></a>

## APlayerController::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1894 · prototype

```
void APlayerController::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346397)

<a id="sym-1302936"></a>

## APlayerController::EnableInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1895 · prototype

```
void APlayerController::EnableInput(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346698)

<a id="sym-1302937"></a>

## APlayerController::DisableInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1896 · prototype

```
void APlayerController::DisableInput(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346699)

<a id="sym-1302938"></a>

## APlayerController::Serialize

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1898 · prototype

```
void APlayerController::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346647)

<a id="sym-1302939"></a>

## APlayerController::BeginPlay

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1901 · prototype

```
void APlayerController::BeginPlay()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346432)

<a id="sym-1302940"></a>

## APlayerController::GameHasEnded

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1906 · prototype

```
void APlayerController::GameHasEnded(class AActor * EndGameFocus=nullptr,bool bIsWinner=false)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346467)

Комментарий исходника

```
~ Begin AController Interface
```

<a id="sym-1302941"></a>

## APlayerController::IsLocalController

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1907 · prototype

```
bool APlayerController::IsLocalController() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346358)

<a id="sym-1302942"></a>

## APlayerController::GetPlayerViewPoint

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1908 · prototype

```
void APlayerController::GetPlayerViewPoint(FVector & out_Location,FRotator & out_Rotation) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346394)

<a id="sym-1302943"></a>

## APlayerController::SetInitialLocationAndRotation

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1909 · prototype

```
void APlayerController::SetInitialLocationAndRotation(const FVector & NewLocation,const FRotator & NewRotation)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346448)

<a id="sym-1302944"></a>

## APlayerController::ChangeState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1910 · prototype

```
void APlayerController::ChangeState(FName NewState)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346670)

<a id="sym-1302945"></a>

## APlayerController::GetViewTarget

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1911 · prototype

```
class:AActor * APlayerController::GetViewTarget() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346375)

<a id="sym-1302946"></a>

## APlayerController::BeginInactiveState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1912 · prototype

```
void APlayerController::BeginInactiveState()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346673)

<a id="sym-1302947"></a>

## APlayerController::EndInactiveState

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1913 · prototype

```
void APlayerController::EndInactiveState()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346675)

<a id="sym-1302948"></a>

## APlayerController::FailedToSpawnPawn

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1914 · prototype

```
void APlayerController::FailedToSpawnPawn()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346359)

<a id="sym-1302949"></a>

## APlayerController::SetPawn

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1915 · prototype

```
void APlayerController::SetPawn(APawn * InPawn)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346640)

<a id="sym-1302950"></a>

## APlayerController::NotifyActorChannelFailure

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1924 · function

```
void APlayerController::NotifyActorChannelFailure(UActorChannel * ActorChan)
```

AST · строки 1924–1924

```
1924 Пустое тело функции.
```

<a id="sym-1302951"></a>

## APlayerController::UpdateHiddenActors

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1930 · function

```
void APlayerController::UpdateHiddenActors(const FVector & ViewLocation)
```

AST · строки 1930–1930

```
1930 Пустое тело функции.
```

<a id="sym-1302952"></a>

## APlayerController::UpdateHiddenComponents

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1937 · function

```
void APlayerController::UpdateHiddenComponents(const FVector & ViewLocation,TSet<FPrimitiveComponentId> &)
```

AST · строки 1937–1937

```
1937 Пустое тело функции.
```

<a id="sym-1302953"></a>

## APlayerController::BuildHiddenComponentList

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1945 · prototype

```
void APlayerController::BuildHiddenComponentList(const FVector & ViewLocation,TSet<FPrimitiveComponentId> & HiddenComponentsOut)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346721)

Комментарий исходника

```
Builds a list of components that are hidden based upon gameplay.
This calls both UpdateHiddenActors and UpdateHiddenComponents, merging the two lists.
@param ViewLocation the view point to hide/unhide from
@param HiddenComponents this list will have all components that should be hidden added to it
```

<a id="sym-1302954"></a>

## APlayerController::SpawnPlayerCameraManager

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1948 · prototype

```
void APlayerController::SpawnPlayerCameraManager()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346513)

Комментарий исходника

```
spawn cameras for servers and owning players
```

<a id="sym-1302955"></a>

## APlayerController::GetAudioListenerPosition

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1951 · prototype

```
void APlayerController::GetAudioListenerPosition(FVector & OutLocation,FVector & OutFrontDir,FVector & OutRightDir) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346514)

Комментарий исходника

```
get audio listener position and orientation
```

<a id="sym-1302956"></a>

## APlayerController::GetAudioListenerAttenuationOverridePosition

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1954 · prototype

```
bool APlayerController::GetAudioListenerAttenuationOverridePosition(FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346515)

Комментарий исходника

```
Gets the attenuation position override.
```

<a id="sym-1302957"></a>

## APlayerController::SetAudioListenerOverride

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1964 · prototype

```
void APlayerController::SetAudioListenerOverride(USceneComponent * AttachToComponent,FVector Location,FRotator Rotation)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346516)

Комментарий исходника

```
Used to override the default positioning of the audio listener

@param AttachToComponent Optional component to attach the audio listener to
@param Location Depending on whether Component is attached this is either an offset from its location or an absolute position
@param Rotation Depending on whether Component is attached this is either an offset from its rotation or an absolute rotation
```

<a id="sym-1302958"></a>

## APlayerController::ClearAudioListenerOverride

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1970 · prototype

```
void APlayerController::ClearAudioListenerOverride()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346517)

Комментарий исходника

```
Clear any overrides that have been applied to audio listener
```

<a id="sym-1302959"></a>

## APlayerController::SetAudioListenerAttenuationOverride

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1973 · prototype

```
void APlayerController::SetAudioListenerAttenuationOverride(USceneComponent * AttachToComponent,FVector AttenuationLocationOVerride)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346518)

<a id="sym-1302960"></a>

## APlayerController::ClearAudioListenerAttenuationOverride

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1976 · prototype

```
void APlayerController::ClearAudioListenerAttenuationOverride()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346519)

<a id="sym-1302961"></a>

## APlayerController::TickPlayerInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1996 · prototype

```
void APlayerController::TickPlayerInput(const float DeltaSeconds,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346654)

Комментарий исходника

```
Internal.
```

<a id="sym-1302962"></a>

## APlayerController::ProcessPlayerInput

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1997 · prototype

```
void APlayerController::ProcessPlayerInput(const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346504)

<a id="sym-1302963"></a>

## APlayerController::BuildInputStack

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1998 · prototype

```
void APlayerController::BuildInputStack(TArray<UInputComponent * > & InputStack)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346502)

<a id="sym-1302964"></a>

## APlayerController::ProcessForceFeedbackAndHaptics

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 1999 · prototype

```
void APlayerController::ProcessForceFeedbackAndHaptics(const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346629)

<a id="sym-1302965"></a>

## APlayerController::UpdateForceFeedback

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2000 · prototype

```
void APlayerController::UpdateForceFeedback(IInputInterface * InputInterface,const int32 ControllerId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346630)

<a id="sym-1302966"></a>

## APlayerController::IsInViewportClient

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2001 · prototype

```
bool APlayerController::IsInViewportClient(UGameViewportClient * ViewportClient) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346652)

<a id="sym-1302967"></a>

## APlayerController::GetInputIndex

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2002 · prototype

```
int32 APlayerController::GetInputIndex() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346653)

<a id="sym-1302968"></a>

## APlayerController::GetAutoActivateCameraForPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2003 · prototype

```
ACameraActor * APlayerController::GetAutoActivateCameraForPlayer() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346378)

<a id="sym-1302969"></a>

## APlayerController::ProcessTouchHitResult

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2006 · prototype

```
void APlayerController::ProcessTouchHitResult(const FInputDeviceId DeviceId,uint32 Handle,ETouchType::Type Type,const FVector2D & TouchLocation,const FHitResult & HitResult,bool bHit)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346492)

<a id="sym-1302970"></a>

## APlayerController::ProcessTouchHitResult

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2008 · prototype

```
void APlayerController::ProcessTouchHitResult(const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const FHitResult & HitResult,bool bHit)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346493)

<a id="sym-1302971"></a>

## APlayerController::SetupInputComponent

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2011 · prototype

```
void APlayerController::SetupInputComponent()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346501)

Комментарий исходника

```
Allows the PlayerController to set up custom input bindings.
```

<a id="sym-1302972"></a>

## APlayerController::SetNetSpeed

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2018 · prototype

```
void APlayerController::SetNetSpeed(int32 NewSpeed)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346371)

Комментарий исходника

```
Store the net speed 
@param NewSpeed current speed of network
```

<a id="sym-1302973"></a>

## APlayerController::GetPlayerNetworkAddress

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2024 · prototype

```
FString APlayerController::GetPlayerNetworkAddress()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346659)

Комментарий исходника

```
Get the local players network address
@return the address
```

<a id="sym-1302974"></a>

## APlayerController::GetServerNetworkAddress

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2030 · prototype

```
FString APlayerController::GetServerNetworkAddress()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346660)

Комментарий исходника

```
Get the server network address
@return the address
```

<a id="sym-1302975"></a>

## APlayerController::NetworkRemapPath

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2033 · prototype

```
FName APlayerController::NetworkRemapPath(FName InPackageName,bool bReading)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346360)

Комментарий исходника

```
Handles remapping a package name for networking, call on both the client and server when sending package names manually for RPCs
```

<a id="sym-1302976"></a>

## APlayerController::CleanUpAudioComponents

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2036 · prototype

```
void APlayerController::CleanUpAudioComponents()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346374)

Комментарий исходника

```
Clears out 'left-over' audio components.
```

<a id="sym-1302977"></a>

## APlayerController::AddCheats

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2039 · prototype

```
void APlayerController::AddCheats(bool bForce=false)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346401)

Комментарий исходника

```
Called to try and enable cheats for this player, happens during initialization or from AllowCheats command
```

<a id="sym-1302978"></a>

## APlayerController::SpawnDefaultHUD

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2042 · prototype

```
void APlayerController::SpawnDefaultHUD()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346403)

Комментарий исходника

```
Spawn a HUD (make sure that PlayerController always has valid HUD, even if ClientSetHUD() hasn't been called
```

<a id="sym-1302979"></a>

## APlayerController::CreateTouchInterface

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2045 · prototype

```
void APlayerController::CreateTouchInterface()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346404)

Комментарий исходника

```
Create the touch interface, and activate an initial touch interface (if touch interface is desired)
```

<a id="sym-1302980"></a>

## APlayerController::CleanupGameViewport

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2048 · prototype

```
void APlayerController::CleanupGameViewport()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346406)

Комментарий исходника

```
Gives the PlayerController an opportunity to cleanup any changes it applied to the game viewport, primarily for the touch interface
```

<a id="sym-1302981"></a>

## APlayerController::AcknowledgePossession

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2051 · prototype

```
void APlayerController::AcknowledgePossession(class APawn * P)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346388)

Комментарий исходника

```
Called on the client to do local pawn setup after possession, before calling ServerAcknowledgePossession
```

<a id="sym-1302982"></a>

## APlayerController::PawnLeavingGame

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2054 · prototype

```
void APlayerController::PawnLeavingGame()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346431)

Комментарий исходника

```
Clean up when a Pawn's player is leaving a game. Base implementation destroys the pawn.
```

<a id="sym-1302983"></a>

## APlayerController::UpdatePing

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2057 · prototype

```
void APlayerController::UpdatePing(float InPing)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346446)

Комментарий исходника

```
Takes ping updates from the net driver (both clientside and serverside), and passes them on to PlayerState::UpdatePing
```

<a id="sym-1302984"></a>

## APlayerController::GetNextViewablePlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2063 · prototype

```
class:APlayerState * APlayerController::GetNextViewablePlayer(int32 dir)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346541)

Комментарий исходника

```
Get next active viewable player in PlayerArray.
@param dir is the direction to go in the array
```

<a id="sym-1302985"></a>

## APlayerController::ViewAPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2069 · prototype

```
void APlayerController::ViewAPlayer(int32 dir)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346542)

Комментарий исходника

```
View next active player in PlayerArray.
@param dir is the direction to go in the array
```

<a id="sym-1302986"></a>

## APlayerController::CanRestartPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2073 · prototype

```
bool APlayerController::CanRestartPlayer()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346549)

Комментарий исходника

```
Returns true if this controller thinks it's able to restart. Called from GameModeBase::PlayerCanRestart
```

<a id="sym-1302987"></a>

## APlayerController::SetCinematicMode

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2085 · prototype

```
void APlayerController::SetCinematicMode(bool bInCinematicMode,bool bHidePlayer,bool bAffectsHUD,bool bAffectsMovement,bool bAffectsTurning)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346553)

Комментарий исходника

```
Server/SP only function for changing whether the player is in cinematic mode.  Updates values of various state variables, then replicates the call to the client
to sync the current cinematic mode.
@param	bInCinematicMode	specify true if the player is entering cinematic mode; false if the player is leaving cinematic mode.
@param	bHidePlayer			specify true to hide the player's pawn (only relevant if bInCinematicMode is true)
@param	bAffectsHUD			specify true if we should show/hide the HUD to match the value of bCinematicMode
@param	bAffectsMovement	specify true to disable movement in cinematic mode, enable it when leaving
@param	bAffectsTurning		specify true to disable turning in cinematic mode or enable it when leaving
```

<a id="sym-1302988"></a>

## APlayerController::IsSplitscreenPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2092 · prototype

```
bool APlayerController::IsSplitscreenPlayer(int32 * OutSplitscreenPlayerIndex=nullptr) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346601)

Комментарий исходника

```
Determines whether this player is playing split-screen.
@param	OutSplitscreenPlayerIndex	receives the index [into the player's local GamePlayers array] for this player, if playing splitscreen.
@return	true if this player is playing splitscreen.
```

<a id="sym-1302989"></a>

## APlayerController::IsPrimaryPlayer

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2099 · prototype

```
bool APlayerController::IsPrimaryPlayer() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346600)

Комментарий исходника

```
Wrapper for determining whether this player is the first player on their console.
@return	true if this player is not using splitscreen, or is the first player in the split-screen layout.
```

<a id="sym-1302990"></a>

## APlayerController::GetSplitscreenPlayerByIndex

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2107 · prototype

```
class:APlayerState * APlayerController::GetSplitscreenPlayerByIndex(int32 PlayerIndex=1) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346602)

Комментарий исходника

```
Returns the PlayerState associated with the player at the specified index.
@param	PlayerIndex		the index [into the local player's GamePlayers array] for the player PlayerState to find
@return	the PlayerState associated with the player at the specified index, or None if the player is not a split-screen player or
		the index was out of range.
```

<a id="sym-1302991"></a>

## APlayerController::GetSplitscreenPlayerCount

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2113 · prototype

```
int32 APlayerController::GetSplitscreenPlayerCount() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346603)

Комментарий исходника

```
Returns the number of split-screen players playing on this player's machine.
@return	the total number of players on the player's local machine, or 0 if this player isn't playing split-screen.
```

<a id="sym-1302992"></a>

## APlayerController::UpdateCameraManager

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2116 · prototype

```
void APlayerController::UpdateCameraManager(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346720)

Комментарий исходника

```
Update the camera manager; this is called after all actors have been ticked.
```

<a id="sym-1302993"></a>

## APlayerController::ReceivedGameModeClass

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2124 · prototype

```
void APlayerController::ReceivedGameModeClass(TSubclassOf<class AGameModeBase> GameModeClass)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346638)

Комментарий исходника

```
This function will be called to notify the player controller that the world has received its game class. In the case of a client
we need to initialize the Input System here.

@Param GameModeClass - The Class of the game that was replicated
```

<a id="sym-1302994"></a>

## APlayerController::NotifyServerReceivedClientData

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2128 · prototype

```
bool APlayerController::NotifyServerReceivedClientData(APawn * InPawn,float TimeStamp)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346546)

Комментарий исходника

```
Notify the server that client data was received on the Pawn.
@return true if InPawn is acknowledged on the server, false otherwise.
```

<a id="sym-1302995"></a>

## APlayerController::StartSpectatingOnly

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2131 · prototype

```
void APlayerController::StartSpectatingOnly()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346662)

Комментарий исходника

```
Start spectating mode, as the only mode allowed.
```

<a id="sym-1302996"></a>

## APlayerController::DefaultCanUnpause

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2137 · prototype

```
bool APlayerController::DefaultCanUnpause()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346661)

Комментарий исходника

```
Default implementation of pausing check for 'CanUnpause' delegates
@return True if pausing is allowed
```

<a id="sym-1302997"></a>

## APlayerController::IsPaused

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2140 · prototype

```
bool APlayerController::IsPaused() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346458)

Комментарий исходника

```
Returns true if game is currently paused.
```

<a id="sym-1302998"></a>

## APlayerController::InputEnabled

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2142 · function

```
bool APlayerController::InputEnabled() const
```

AST · строки 2142–2142

```
2142 Возвращает bInputEnabled
```

<a id="sym-1302999"></a>

## APlayerController::ShouldPerformFullTickWhenPaused

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2145 · prototype

```
bool APlayerController::ShouldPerformFullTickWhenPaused() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346725)

Комментарий исходника

```
Returns true if we fully tick when paused (and if our tick function is enabled when paused).
```

<a id="sym-1303000"></a>

## APlayerController::HasClientLoadedCurrentWorld

Source/Runtime/Engine/Classes/GameFramework/PlayerController.h, строка 2148 · prototype

```
bool APlayerController::HasClientLoadedCurrentWorld()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346381)

Комментарий исходника

```
returns whether the client has completely loaded the server's current world (valid on server only)
```

